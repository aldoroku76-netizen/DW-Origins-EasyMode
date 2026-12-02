// DWOrigins Super — Created by Timotius | Copyright (c) 2026 Timotius. All Rights Reserved.

use crate::re_engine::{EngineError, EngineResult};
use parking_lot::RwLock;
use serde::{Deserialize, Serialize};
use std::ffi::OsString;
use std::mem::{size_of, zeroed};
use std::os::windows::ffi::OsStringExt;
use std::sync::Arc;
use windows::Win32::Foundation::{
    CloseHandle, GetLastError, HANDLE, INVALID_HANDLE_VALUE, LUID, STILL_ACTIVE,
};
use windows::Win32::Security::{
    AdjustTokenPrivileges, GetTokenInformation, LookupPrivilegeValueW, TokenElevation,
    LUID_AND_ATTRIBUTES, SE_DEBUG_NAME, SE_PRIVILEGE_ENABLED, TOKEN_ADJUST_PRIVILEGES,
    TOKEN_ELEVATION, TOKEN_PRIVILEGES, TOKEN_QUERY,
};
use windows::Win32::System::Diagnostics::Debug::{
    FlushInstructionCache, ReadProcessMemory, WriteProcessMemory,
};
use windows::Win32::System::Diagnostics::ToolHelp::{
    CreateToolhelp32Snapshot, Module32FirstW, Module32NextW, Process32FirstW, Process32NextW,
    MODULEENTRY32W, PROCESSENTRY32W, TH32CS_SNAPMODULE, TH32CS_SNAPMODULE32, TH32CS_SNAPPROCESS,
};
use windows::Win32::System::Memory::{
    VirtualAllocEx, VirtualFreeEx, VirtualProtectEx, VirtualQueryEx, MEMORY_BASIC_INFORMATION,
    MEM_COMMIT, MEM_FREE, MEM_RELEASE, MEM_RESERVE, PAGE_EXECUTE, PAGE_EXECUTE_READ,
    PAGE_EXECUTE_READWRITE, PAGE_EXECUTE_WRITECOPY, PAGE_GUARD, PAGE_NOACCESS,
    PAGE_PROTECTION_FLAGS, PAGE_READONLY, PAGE_READWRITE, PAGE_WRITECOPY,
};
use windows::Win32::System::ProcessStatus::{GetProcessMemoryInfo, PROCESS_MEMORY_COUNTERS};
use windows::Win32::System::SystemInformation::{GetSystemInfo, SYSTEM_INFO};
use windows::Win32::System::Threading::{
    GetCurrentProcess, GetExitCodeProcess, OpenProcess, OpenProcessToken, PROCESS_ALL_ACCESS,
    PROCESS_QUERY_INFORMATION, PROCESS_VM_OPERATION, PROCESS_VM_READ, PROCESS_VM_WRITE,
};

pub const TARGET_PROCESS_NAME: &str = "DWORIGINS.exe";
const TWO_GB_BOUND: u64 = 0x7FFF_0000;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum AttachState {
    Attached,
    Waiting,
    Detached,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ProcessStatus {
    pub state: AttachState,
    pub process_name: String,
    pub pid: Option<u32>,
    pub base_address: u64,
    pub module_size: u64,
    pub architecture: String,
    pub working_set_bytes: u64,
    pub is_elevated: bool,
    pub debug_privilege: bool,
    pub last_error: Option<String>,
}

impl Default for ProcessStatus {
    fn default() -> Self {
        Self {
            state: AttachState::Waiting,
            process_name: TARGET_PROCESS_NAME.to_string(),
            pid: None,
            base_address: 0,
            module_size: 0,
            architecture: "x64".to_string(),
            working_set_bytes: 0,
            is_elevated: false,
            debug_privilege: false,
            last_error: None,
        }
    }
}

#[derive(Debug, Clone, Copy)]
pub struct PrivilegeInfo {
    pub is_elevated: bool,
    pub debug_privilege: bool,
}

pub fn acquire_debug_privilege() -> PrivilegeInfo {
    let mut info = PrivilegeInfo {
        is_elevated: false,
        debug_privilege: false,
    };

    unsafe {
        let mut token = HANDLE::default();
        if OpenProcessToken(
            GetCurrentProcess(),
            TOKEN_ADJUST_PRIVILEGES | TOKEN_QUERY,
            &mut token,
        )
        .is_ok()
        {
            let mut elevation: TOKEN_ELEVATION = zeroed();
            let mut ret_len = 0u32;
            if GetTokenInformation(
                token,
                TokenElevation,
                Some(&mut elevation as *mut _ as *mut _),
                size_of::<TOKEN_ELEVATION>() as u32,
                &mut ret_len,
            )
            .is_ok()
            {
                info.is_elevated = elevation.TokenIsElevated != 0;
            }

            let mut luid: LUID = zeroed();
            if LookupPrivilegeValueW(None, SE_DEBUG_NAME, &mut luid).is_ok() {
                let tp = TOKEN_PRIVILEGES {
                    PrivilegeCount: 1,
                    Privileges: [LUID_AND_ATTRIBUTES {
                        Luid: luid,
                        Attributes: SE_PRIVILEGE_ENABLED,
                    }],
                };
                if AdjustTokenPrivileges(token, false, Some(&tp), 0, None, None).is_ok() {
                    info.debug_privilege = GetLastError().0 == 0;
                }
            }
            let _ = CloseHandle(token);
        }
    }

    info
}

struct HandleWrapper(HANDLE);

unsafe impl Send for HandleWrapper {}
unsafe impl Sync for HandleWrapper {}

impl Drop for HandleWrapper {
    fn drop(&mut self) {
        if !self.0.is_invalid() && self.0 .0 != std::ptr::null_mut() {
            unsafe {
                let _ = CloseHandle(self.0);
            }
        }
    }
}

pub struct ProcessManager {
    handle: RwLock<Option<HandleWrapper>>,
    status: RwLock<ProcessStatus>,
    privileges: PrivilegeInfo,
}

impl ProcessManager {
    pub fn new() -> Arc<Self> {
        let privileges = acquire_debug_privilege();
        let initial = ProcessStatus {
            is_elevated: privileges.is_elevated,
            debug_privilege: privileges.debug_privilege,
            ..ProcessStatus::default()
        };
        Arc::new(Self {
            handle: RwLock::new(None),
            status: RwLock::new(initial),
            privileges,
        })
    }

    pub fn status(&self) -> ProcessStatus {
        self.status.read().clone()
    }

    pub fn is_attached(&self) -> bool {
        self.status.read().state == AttachState::Attached && self.handle.read().is_some()
    }

    pub fn base_address(&self) -> u64 {
        self.status.read().base_address
    }

    /// Poll target process state. Returns `(prev_state, new_state)`.
    pub fn poll(&self) -> (AttachState, AttachState) {
        let prev = self.status.read().state;

        // Check if existing handle is still alive
        let alive = {
            let guard = self.handle.read();
            if let Some(hw) = guard.as_ref() {
                unsafe {
                    let mut exit_code = 0u32;
                    GetExitCodeProcess(hw.0, &mut exit_code).is_ok()
                        && exit_code == STILL_ACTIVE.0 as u32
                }
            } else {
                false
            }
        };

        if alive {
            if let Some(hw) = self.handle.read().as_ref() {
                let ws = query_working_set(hw.0);
                let mut st = self.status.write();
                st.working_set_bytes = ws;
                st.state = AttachState::Attached;
            }
            return (prev, AttachState::Attached);
        }

        // Handle dead or absent -> drop old handle first
        if self.handle.read().is_some() {
            *self.handle.write() = None;
        }

        match self.try_attach_internal() {
            Ok(true) => (prev, AttachState::Attached),
            Ok(false) => {
                let next = if prev == AttachState::Attached {
                    AttachState::Detached
                } else {
                    AttachState::Waiting
                };
                let mut st = self.status.write();
                st.state = next;
                st.pid = None;
                st.base_address = 0;
                st.module_size = 0;
                st.working_set_bytes = 0;
                st.last_error = None;
                (prev, next)
            }
            Err(err) => {
                let next = if prev == AttachState::Attached {
                    AttachState::Detached
                } else {
                    AttachState::Waiting
                };
                let mut st = self.status.write();
                st.state = next;
                st.pid = None;
                st.base_address = 0;
                st.module_size = 0;
                st.working_set_bytes = 0;
                st.last_error = Some(err.to_string());
                (prev, next)
            }
        }
    }

    pub fn try_attach(&self) -> EngineResult<ProcessStatus> {
        let _ = self.poll();
        Ok(self.status())
    }

    fn try_attach_internal(&self) -> EngineResult<bool> {
        let Some(pid) = find_pid_by_name(TARGET_PROCESS_NAME)? else {
            return Ok(false);
        };

        let (base_addr, mod_size) = find_module_info(pid, TARGET_PROCESS_NAME)?;

        let handle = unsafe {
            OpenProcess(PROCESS_ALL_ACCESS, false, pid).or_else(|_| {
                OpenProcess(
                    PROCESS_VM_READ
                        | PROCESS_VM_WRITE
                        | PROCESS_VM_OPERATION
                        | PROCESS_QUERY_INFORMATION,
                    false,
                    pid,
                )
            })
        }
        .map_err(|e| {
            let code = unsafe { GetLastError().0 };
            EngineError::Win32 {
                op: "OpenProcess",
                message: format!("PID {pid} Win32Error={code}: {e}"),
            }
        })?;

        let ws = query_working_set(handle);
        *self.handle.write() = Some(HandleWrapper(handle));
        *self.status.write() = ProcessStatus {
            state: AttachState::Attached,
            process_name: TARGET_PROCESS_NAME.to_string(),
            pid: Some(pid),
            base_address: base_addr,
            module_size: mod_size,
            architecture: "x64".to_string(),
            working_set_bytes: ws,
            is_elevated: self.privileges.is_elevated,
            debug_privilege: self.privileges.debug_privilege,
            last_error: None,
        };

        Ok(true)
    }

    fn with_handle<F, R>(&self, f: F) -> EngineResult<R>
    where
        F: FnOnce(HANDLE) -> EngineResult<R>,
    {
        let guard = self.handle.read();
        let hw = guard.as_ref().ok_or(EngineError::NotAttached)?;
        f(hw.0)
    }

    pub fn read_bytes(&self, address: u64, len: usize) -> EngineResult<Vec<u8>> {
        self.with_handle(|h| {
            let mut buf = vec![0u8; len];
            let mut bytes_read = 0usize;
            unsafe {
                ReadProcessMemory(
                    h,
                    address as *const _,
                    buf.as_mut_ptr() as *mut _,
                    len,
                    Some(&mut bytes_read),
                )
            }
            .map_err(|e| EngineError::Win32 {
                op: "ReadProcessMemory",
                message: format!("at 0x{address:X} ({len} bytes): {e}"),
            })?;
            if bytes_read != len {
                return Err(EngineError::Win32 {
                    op: "ReadProcessMemory",
                    message: format!("short read at 0x{address:X}: {bytes_read}/{len}"),
                });
            }
            Ok(buf)
        })
    }

    pub fn read_u64(&self, address: u64) -> EngineResult<u64> {
        let bytes = self.read_bytes(address, 8)?;
        Ok(u64::from_le_bytes(bytes.try_into().unwrap()))
    }

    pub fn write_bytes_protected(&self, address: u64, data: &[u8]) -> EngineResult<()> {
        if data.is_empty() {
            return Ok(());
        }
        self.with_handle(|h| unsafe {
            let mut old_protect = PAGE_PROTECTION_FLAGS(0);
            VirtualProtectEx(
                h,
                address as *const _,
                data.len(),
                PAGE_EXECUTE_READWRITE,
                &mut old_protect,
            )
            .map_err(|e| EngineError::Win32 {
                op: "VirtualProtectEx(RWX)",
                message: format!("at 0x{address:X}: {e}"),
            })?;

            let mut written = 0usize;
            let write_res = WriteProcessMemory(
                h,
                address as *const _,
                data.as_ptr() as *const _,
                data.len(),
                Some(&mut written),
            );

            let mut dummy = PAGE_PROTECTION_FLAGS(0);
            let _ = VirtualProtectEx(h, address as *const _, data.len(), old_protect, &mut dummy);

            write_res.map_err(|e| EngineError::Win32 {
                op: "WriteProcessMemory",
                message: format!("at 0x{address:X}: {e}"),
            })?;

            if written != data.len() {
                return Err(EngineError::Win32 {
                    op: "WriteProcessMemory",
                    message: format!("short write at 0x{address:X}: {written}/{}", data.len()),
                });
            }

            let _ = FlushInstructionCache(h, Some(address as *const _), data.len());
            Ok(())
        })
    }

    /// Allocate RWX memory strictly within +/-2GB of `near_addr` so E9 rel32 & RIP-relative operands never overflow.
    pub fn alloc_near(&self, near_addr: u64, size: usize) -> EngineResult<u64> {
        let alloc_size = size.max(0x1000);
        self.with_handle(|h| unsafe {
            let mut sys_info: SYSTEM_INFO = zeroed();
            GetSystemInfo(&mut sys_info);
            let granularity = (sys_info.dwAllocationGranularity as u64).max(0x10000);

            let min_bound = near_addr
                .saturating_sub(TWO_GB_BOUND)
                .max(sys_info.lpMinimumApplicationAddress as u64);
            let max_bound = near_addr
                .saturating_add(TWO_GB_BOUND)
                .min(sys_info.lpMaximumApplicationAddress as u64);

            // Search upward from near_addr, then downward from near_addr
            if let Some(addr) = scan_free_region(h, near_addr, max_bound, alloc_size, granularity, true) {
                return Ok(addr);
            }
            if let Some(addr) = scan_free_region(h, near_addr, min_bound, alloc_size, granularity, false) {
                return Ok(addr);
            }

            Err(EngineError::NearAllocFailed {
                near_addr,
                size: alloc_size,
            })
        })
    }

    pub fn free_memory(&self, address: u64) -> EngineResult<()> {
        if address == 0 {
            return Ok(());
        }
        self.with_handle(|h| unsafe {
            VirtualFreeEx(h, address as *mut _, 0, MEM_RELEASE).map_err(|e| EngineError::Win32 {
                op: "VirtualFreeEx",
                message: format!("at 0x{address:X}: {e}"),
            })
        })
    }

    pub fn scan_aob_in_module(
        &self,
        module_name: &str,
        pattern: &[Option<u8>],
    ) -> EngineResult<u64> {
        if pattern.is_empty() {
            return Err(EngineError::AobNotFound {
                symbol: module_name.to_string(),
                pattern: String::new(),
            });
        }
        let st = self.status();
        if st.state != AttachState::Attached {
            return Err(EngineError::NotAttached);
        }
        let pid = st.pid.ok_or(EngineError::NotAttached)?;
        let (mod_base, mod_size) = if module_name.eq_ignore_ascii_case(&st.process_name) {
            (st.base_address, st.module_size)
        } else {
            find_module_info(pid, module_name)?
        };

        let anchor_idx = pattern
            .iter()
            .position(|b| b.is_some())
            .ok_or_else(|| EngineError::AobNotFound {
                symbol: module_name.to_string(),
                pattern: "all wildcards".to_string(),
            })?;
        let anchor_byte = pattern[anchor_idx].unwrap();

        self.with_handle(|h| unsafe {
            let mut cursor = mod_base;
            let end_addr = mod_base.saturating_add(mod_size);
            let mut mbi: MEMORY_BASIC_INFORMATION = zeroed();

            while cursor < end_addr {
                let ret = VirtualQueryEx(
                    h,
                    Some(cursor as *const _),
                    &mut mbi,
                    size_of::<MEMORY_BASIC_INFORMATION>(),
                );
                if ret == 0 {
                    break;
                }
                let region_base = mbi.BaseAddress as u64;
                let region_size = mbi.RegionSize as u64;
                let next_cursor = region_base.saturating_add(region_size);

                let readable = mbi.State == MEM_COMMIT
                    && (mbi.Protect.0 & PAGE_GUARD.0) == 0
                    && (mbi.Protect.0 & PAGE_NOACCESS.0) == 0
                    && matches!(
                        mbi.Protect,
                        PAGE_READONLY
                            | PAGE_READWRITE
                            | PAGE_WRITECOPY
                            | PAGE_EXECUTE
                            | PAGE_EXECUTE_READ
                            | PAGE_EXECUTE_READWRITE
                            | PAGE_EXECUTE_WRITECOPY
                    );

                if readable && region_size > 0 {
                    let read_len = region_size.min(end_addr.saturating_sub(region_base)) as usize;
                    let mut buf = vec![0u8; read_len];
                    let mut bytes_read = 0usize;
                    if ReadProcessMemory(
                        h,
                        region_base as *const _,
                        buf.as_mut_ptr() as *mut _,
                        read_len,
                        Some(&mut bytes_read),
                    )
                    .is_ok()
                        && bytes_read >= pattern.len()
                    {
                        let slice = &buf[..bytes_read];
                        let limit = slice.len() - pattern.len();
                        let mut i = 0usize;
                        while i <= limit {
                            if slice[i + anchor_idx] == anchor_byte {
                                let mut matched = true;
                                for (k, pat_b) in pattern.iter().enumerate() {
                                    if let Some(expected) = pat_b {
                                        if slice[i + k] != *expected {
                                            matched = false;
                                            break;
                                        }
                                    }
                                }
                                if matched {
                                    return Ok(region_base + i as u64);
                                }
                            }
                            i += 1;
                        }
                    }
                }

                if next_cursor <= cursor {
                    break;
                }
                cursor = next_cursor;
            }

            Err(EngineError::AobNotFound {
                symbol: module_name.to_string(),
                pattern: format!("len {}", pattern.len()),
            })
        })
    }
}

unsafe fn scan_free_region(
    h: HANDLE,
    start: u64,
    limit: u64,
    alloc_size: usize,
    granularity: u64,
    upward: bool,
) -> Option<u64> {
    let mut mbi: MEMORY_BASIC_INFORMATION = zeroed();
    if upward {
        let mut cursor = align_up(start, granularity);
        while cursor < limit {
            if VirtualQueryEx(
                h,
                Some(cursor as *const _),
                &mut mbi,
                size_of::<MEMORY_BASIC_INFORMATION>(),
            ) == 0
            {
                break;
            }
            let base = mbi.BaseAddress as u64;
            let end = base.saturating_add(mbi.RegionSize as u64);
            if mbi.State == MEM_FREE {
                let candidate = align_up(base.max(cursor), granularity);
                if candidate.saturating_add(alloc_size as u64) <= end.min(limit) {
                    let ptr = VirtualAllocEx(
                        h,
                        Some(candidate as *const _),
                        alloc_size,
                        MEM_COMMIT | MEM_RESERVE,
                        PAGE_EXECUTE_READWRITE,
                    );
                    if !ptr.is_null() {
                        return Some(ptr as u64);
                    }
                }
            }
            if end <= cursor {
                break;
            }
            cursor = align_up(end, granularity);
        }
    } else {
        let mut cursor = align_down(start, granularity);
        while cursor > limit {
            if VirtualQueryEx(
                h,
                Some(cursor as *const _),
                &mut mbi,
                size_of::<MEMORY_BASIC_INFORMATION>(),
            ) == 0
            {
                break;
            }
            let base = mbi.BaseAddress as u64;
            let end = base.saturating_add(mbi.RegionSize as u64);
            if mbi.State == MEM_FREE {
                let top = end.min(cursor + granularity);
                if top >= (alloc_size as u64) + base.max(limit) {
                    let candidate = align_down(top - alloc_size as u64, granularity);
                    if candidate >= base.max(limit) {
                        let ptr = VirtualAllocEx(
                            h,
                            Some(candidate as *const _),
                            alloc_size,
                            MEM_COMMIT | MEM_RESERVE,
                            PAGE_EXECUTE_READWRITE,
                        );
                        if !ptr.is_null() {
                            return Some(ptr as u64);
                        }
                    }
                }
            }
            if base <= limit || base == 0 {
                break;
            }
            cursor = align_down(base.saturating_sub(granularity), granularity);
        }
    }
    None
}

fn align_up(v: u64, align: u64) -> u64 {
    (v + align - 1) & !(align - 1)
}

fn align_down(v: u64, align: u64) -> u64 {
    v & !(align - 1)
}

fn utf16_z_to_string(buf: &[u16]) -> String {
    let end = buf.iter().position(|&c| c == 0).unwrap_or(buf.len());
    OsString::from_wide(&buf[..end])
        .to_string_lossy()
        .into_owned()
}

fn find_pid_by_name(target_name: &str) -> EngineResult<Option<u32>> {
    unsafe {
        let snap = CreateToolhelp32Snapshot(TH32CS_SNAPPROCESS, 0).map_err(|e| EngineError::Win32 {
            op: "CreateToolhelp32Snapshot(PROCESS)",
            message: e.to_string(),
        })?;
        if snap == INVALID_HANDLE_VALUE {
            return Err(EngineError::Win32 {
                op: "CreateToolhelp32Snapshot(PROCESS)",
                message: "INVALID_HANDLE_VALUE".to_string(),
            });
        }
        let _guard = HandleWrapper(snap);

        let mut pe: PROCESSENTRY32W = zeroed();
        pe.dwSize = size_of::<PROCESSENTRY32W>() as u32;

        if Process32FirstW(snap, &mut pe).is_ok() {
            loop {
                let exe = utf16_z_to_string(&pe.szExeFile);
                if exe.eq_ignore_ascii_case(target_name) {
                    return Ok(Some(pe.th32ProcessID));
                }
                if Process32NextW(snap, &mut pe).is_err() {
                    break;
                }
            }
        }
        Ok(None)
    }
}

fn find_module_info(pid: u32, module_name: &str) -> EngineResult<(u64, u64)> {
    unsafe {
        let snap = CreateToolhelp32Snapshot(TH32CS_SNAPMODULE | TH32CS_SNAPMODULE32, pid).map_err(
            |e| EngineError::Win32 {
                op: "CreateToolhelp32Snapshot(MODULE)",
                message: e.to_string(),
            },
        )?;
        if snap == INVALID_HANDLE_VALUE {
            return Err(EngineError::Win32 {
                op: "CreateToolhelp32Snapshot(MODULE)",
                message: "INVALID_HANDLE_VALUE".to_string(),
            });
        }
        let _guard = HandleWrapper(snap);

        let mut me: MODULEENTRY32W = zeroed();
        me.dwSize = size_of::<MODULEENTRY32W>() as u32;

        if Module32FirstW(snap, &mut me).is_ok() {
            loop {
                let name = utf16_z_to_string(&me.szModule);
                if name.eq_ignore_ascii_case(module_name) {
                    return Ok((me.modBaseAddr as u64, me.modBaseSize as u64));
                }
                if Module32NextW(snap, &mut me).is_err() {
                    break;
                }
            }
        }

        Err(EngineError::Win32 {
            op: "Module32FirstW/NextW",
            message: format!("module '{module_name}' not found in PID {pid}"),
        })
    }
}

fn query_working_set(handle: HANDLE) -> u64 {
    unsafe {
        let mut pmc: PROCESS_MEMORY_COUNTERS = zeroed();
        pmc.cb = size_of::<PROCESS_MEMORY_COUNTERS>() as u32;
        if GetProcessMemoryInfo(handle, &mut pmc, pmc.cb).is_ok() {
            pmc.WorkingSetSize as u64
        } else {
            0
        }
    }
}
