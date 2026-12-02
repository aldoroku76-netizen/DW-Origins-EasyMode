// DWOrigins Super — Created by Timotius | Copyright (c) 2026 Timotius. All Rights Reserved.

use crate::re_engine::aa_engine::{
    compile_section, dry_run_inspect, parse_script_sections, DryRunMemoryBackend, MemoryBackend,
    SymbolRegistry,
};
use crate::re_engine::ct_parser::{CheatEntry, ScriptCompat};
use crate::re_engine::curated_catalog::build_embedded_catalog;
use crate::re_engine::curated_hooks::PE_FLAGS_PROBE_RCX_OFFSET;
use crate::re_engine::memory_rw::{resolve_pointer_chain, FreezeManager};
use crate::re_engine::process::ProcessManager;
use crate::re_engine::transaction::{TransactionManager, TransactionMemoryOps};
use crate::re_engine::{EngineError, EngineResult};
use parking_lot::Mutex;
use std::collections::HashMap;
use std::sync::atomic::{AtomicU64, AtomicUsize, Ordering};

const ALL_CURATED_SCRIPT_IDS: &[&str] = &[
    "45903", "38766", "38767", "38768", "46029", "46034", "46044", "45909",
    "38784", "45974", "38786", "38787", "45975", "38782",
    "38806", "38807", "38808", "38809", "38810", "38855",
    "38814", "38812",
];

const ALL_LIVE_POINTER_IDS: &[&str] = &[
    "38771", "38772", "38773", "38774",
    "38856", "38857", "38859", "38860",
];

#[test]
fn test_embedded_catalog_integrity() {
    let table = build_embedded_catalog();
    assert_eq!(table.stats.total_entries, 30);
    assert_eq!(table.stats.script_count, 22);
    assert_eq!(table.stats.value_count, 8);
    assert!(
        table.stats.parse_ms < 50.0,
        "Expected instant embedded catalog construction (< 50 ms), got {:.2} ms",
        table.stats.parse_ms
    );

    for id in ALL_CURATED_SCRIPT_IDS {
        let entry = table
            .get_entry(id)
            .unwrap_or_else(|| panic!("Missing embedded script {id}"));
        assert!(entry.assembler_script.is_some());
    }
    for id in ALL_LIVE_POINTER_IDS {
        let entry = table
            .get_entry(id)
            .unwrap_or_else(|| panic!("Missing embedded value field {id}"));
        assert!(entry.variable_type.is_some());
        assert!(entry.address.is_some());
    }
}

#[test]
fn test_all_22_embedded_scripts_compile_enable_and_disable() {
    let table = build_embedded_catalog();
    let backend = DryRunMemoryBackend::default();

    let mut total = 0usize;
    let mut enable_ok = 0usize;
    let mut disable_ok = 0usize;

    for id in ALL_CURATED_SCRIPT_IDS {
        let entry = table.get_entry(id).unwrap();
        let script = entry.assembler_script.as_deref().unwrap();
        total += 1;

        let report = dry_run_inspect(script);
        assert!(
            report.success,
            "[ENABLE] ID={id} ({}) failed dry-run compilation: {:?}",
            entry.description, report.error
        );
        enable_ok += 1;

        let sections = parse_script_sections(script).unwrap();
        let en_compiled = compile_section(
            &sections.enable,
            &sections.global_defines,
            &HashMap::new(),
            &backend,
        )
        .unwrap();
        compile_section(
            &sections.disable,
            &sections.global_defines,
            &en_compiled.resolved_symbols,
            &backend,
        )
        .unwrap_or_else(|e| panic!("[DISABLE] ID={id} ({}) failed: {e}", entry.description));
        disable_ok += 1;
    }

    assert_eq!(enable_ok, 22);
    assert_eq!(disable_ok, 22);
    assert_eq!(total, 22);
}

struct FailingHookBackend {
    base: u64,
    memory: Mutex<HashMap<u64, Vec<u8>>>,
    freed_caves: Mutex<Vec<u64>>,
    allocated_caves: Mutex<Vec<u64>>,
    write_attempts: AtomicUsize,
    fail_on_write_index: usize,
}

impl FailingHookBackend {
    fn new(fail_on_write_index: usize) -> Self {
        let mut mem = HashMap::new();
        for i in 0..5u64 {
            mem.insert(0x7FF6_0001_0000 + i * 0x100, vec![0x90, 0x90, 0x90, 0x90, 0x90]);
        }
        Self {
            base: 0x7FF6_0000_0000,
            memory: Mutex::new(mem),
            freed_caves: Mutex::new(Vec::new()),
            allocated_caves: Mutex::new(Vec::new()),
            write_attempts: AtomicUsize::new(0),
            fail_on_write_index,
        }
    }
}

impl MemoryBackend for FailingHookBackend {
    fn module_base(&self, _module: &str) -> EngineResult<u64> {
        Ok(self.base)
    }
    fn read_bytes(&self, addr: u64, len: usize) -> EngineResult<Vec<u8>> {
        let guard = self.memory.lock();
        if let Some(buf) = guard.get(&addr) {
            return Ok(buf[..len.min(buf.len())].to_vec());
        }
        Ok(vec![0x90; len])
    }
    fn scan_aob(&self, _module: &str, _pattern: &[Option<u8>]) -> EngineResult<u64> {
        Ok(self.base + 0x10000)
    }
    fn alloc_near(&self, near_addr: u64, size: usize) -> EngineResult<u64> {
        let idx = self.allocated_caves.lock().len() as u64;
        let addr = near_addr + 0x1000_0000 + idx * (size.max(0x1000) as u64);
        self.allocated_caves.lock().push(addr);
        Ok(addr)
    }
}

impl TransactionMemoryOps for FailingHookBackend {
    fn write_bytes_protected(&self, addr: u64, bytes: &[u8]) -> EngineResult<()> {
        let attempt = self.write_attempts.fetch_add(1, Ordering::SeqCst);
        if attempt == self.fail_on_write_index {
            return Err(EngineError::Win32 {
                op: "SimulatedMidHookFailure",
                message: format!("injected write fault at 0x{addr:X}"),
            });
        }
        self.memory.lock().insert(addr, bytes.to_vec());
        Ok(())
    }

    fn free_memory(&self, addr: u64) -> EngineResult<()> {
        self.freed_caves.lock().push(addr);
        Ok(())
    }
}

#[test]
fn test_atomic_rollback_on_mid_hook_failure() {
    let proc_mgr = ProcessManager::new();
    let symbols = SymbolRegistry::new();
    let freeze_mgr = FreezeManager::new();
    let log_path = std::env::temp_dir().join("dwo-test-audit.jsonl");
    let tx_mgr = TransactionManager::new(proc_mgr, symbols.clone(), freeze_mgr, log_path);

    let multi_hook_script = r#"
[ENABLE]
alloc(cave1,$1000,"DWORIGINS.exe"+10000)
alloc(cave2,$1000,"DWORIGINS.exe"+10100)
alloc(symdata,100)
registersymbol(symdata)
label(return1)
label(return2)

cave1:
  nop
  jmp return1

cave2:
  nop
  jmp return2

"DWORIGINS.exe"+10000:
  jmp cave1
return1:

"DWORIGINS.exe"+10100:
  jmp cave2
return2:

"DWORIGINS.exe"+10200:
  db 90 90 90 90 90

"DWORIGINS.exe"+10300:
  db 90 90 90 90 90

[DISABLE]
dealloc(cave1)
dealloc(cave2)
dealloc(symdata)
unregistersymbol(symdata)
"#;

    let entry = CheatEntry {
        id: "99999".to_string(),
        description: "MultiHook Rollback Test".to_string(),
        group_header: false,
        color_bgr: None,
        color_rgb: None,
        writes_save_warning: false,
        variable_type: Some("Auto Assembler Script".to_string()),
        assembler_script: Some(multi_hook_script.to_string()),
        address: None,
        offsets: vec![],
        byte_length: None,
        show_as_hex: false,
        show_as_signed: false,
        depth: 0,
        parent_id: None,
        root_group_id: "99999".to_string(),
        child_ids: vec![],
        compat: ScriptCompat::StaticRva,
        hook_count: 4,
    };

    // Writes: 0=cave1, 1=cave2, 2=hook1(10000), 3=hook2(10100), 4=hook3(10200)->FAIL!
    let backend = FailingHookBackend::new(4);
    let res = tx_mgr.activate_with_backend(&entry, multi_hook_script, &backend);
    assert!(res.is_err(), "Activation must fail when hook #3 fails");

    assert_eq!(
        backend.read_bytes(0x7FF6_0001_0000, 5).unwrap(),
        vec![0x90, 0x90, 0x90, 0x90, 0x90]
    );
    assert_eq!(
        backend.read_bytes(0x7FF6_0001_0100, 5).unwrap(),
        vec![0x90, 0x90, 0x90, 0x90, 0x90]
    );
    assert_eq!(backend.freed_caves.lock().len(), 3);
    assert!(symbols.snapshot().is_empty());
    assert!(!tx_mgr.is_active("99999"));
}

#[test]
fn test_pointer_chain_reverse_offset_resolution() {
    let mut symbols = HashMap::new();
    symbols.insert("dycs".to_string(), 0x7FF6_8000_0000u64);

    let mut fake_mem = HashMap::new();
    fake_mem.insert(0x7FF6_8000_0000u64, 0x0000_01AA_0000_0000u64);
    fake_mem.insert(0x0000_01AA_0000_0010u64, 0x0000_01BB_0000_0000u64);
    fake_mem.insert(0x0000_01BB_0000_0028u64, 0x0000_01CC_0000_0000u64);

    let offsets = vec!["450".to_string(), "28".to_string(), "10".to_string()];
    let resolved = resolve_pointer_chain("dycs", &offsets, 0x7FF6_0000_0000, &symbols, |addr| {
        fake_mem
            .get(&addr)
            .copied()
            .ok_or(EngineError::NotAttached)
    })
    .unwrap();

    assert_eq!(resolved, 0x0000_01CC_0000_0450u64);

    let mut mem2 = HashMap::new();
    mem2.insert(0x7FF6_8000_0000u64, 0x0000_0200_0000_0000u64);
    mem2.insert(0x0000_0200_0000_0254u64, 0x0000_0300_0000_0000u64);
    let expr_offsets = vec!["12B0+A0".to_string(), "+254".to_string()];
    let resolved2 =
        resolve_pointer_chain("dycs", &expr_offsets, 0x7FF6_0000_0000, &symbols, |addr| {
            mem2.get(&addr).copied().ok_or(EngineError::NotAttached)
        })
        .unwrap();
    assert_eq!(resolved2, 0x0000_0300_0000_1350u64);
}

#[test]
fn test_assert_mismatch_aborts_before_alloc() {
    let proc_mgr = ProcessManager::new();
    let symbols = SymbolRegistry::new();
    let freeze_mgr = FreezeManager::new();
    let log_path = std::env::temp_dir().join("dwo-test-assert-audit.jsonl");
    let tx_mgr = TransactionManager::new(proc_mgr, symbols, freeze_mgr, log_path);

    let script = r#"
[ENABLE]
assert("DWORIGINS.exe"+10000, 48 89 5C 24 08)
alloc(cave,$1000,"DWORIGINS.exe"+10000)
cave:
  nop
[DISABLE]
dealloc(cave)
"#;

    let entry = CheatEntry {
        id: "99998".to_string(),
        description: "Assert Mismatch Guard".to_string(),
        group_header: false,
        color_bgr: None,
        color_rgb: None,
        writes_save_warning: false,
        variable_type: Some("Auto Assembler Script".to_string()),
        assembler_script: Some(script.to_string()),
        address: None,
        offsets: vec![],
        byte_length: None,
        show_as_hex: false,
        show_as_signed: false,
        depth: 0,
        parent_id: None,
        root_group_id: "99998".to_string(),
        child_ids: vec![],
        compat: ScriptCompat::StaticRva,
        hook_count: 1,
    };

    let backend = FailingHookBackend::new(99);
    let res = tx_mgr.activate_with_backend(&entry, script, &backend);
    assert!(
        matches!(res, Err(EngineError::AssertMismatch { .. })),
        "Expected AssertMismatch error, got {:?}",
        res
    );
    assert!(backend.allocated_caves.lock().is_empty());
    assert_eq!(backend.write_attempts.load(Ordering::SeqCst), 0);
}

/// Self-contained synthetic memory image with PE-header write protection for offline AOB + cave tests.
struct SyntheticImageBackend {
    base: u64,
    image: Mutex<Vec<u8>>,
    next_cave: AtomicU64,
    caves: Mutex<Vec<(u64, Vec<u8>)>>,
    freed_caves: Mutex<Vec<u64>>,
}

impl SyntheticImageBackend {
    fn new(size: usize) -> Self {
        Self {
            base: 0x7FF6_0000_0000,
            image: Mutex::new(vec![0xCCu8; size]),
            next_cave: AtomicU64::new(0x7FF6_1000_0000),
            caves: Mutex::new(Vec::new()),
            freed_caves: Mutex::new(Vec::new()),
        }
    }

    fn write_code_segment(&self, rva: usize, bytes: &[u8]) {
        let mut img = self.image.lock();
        img[rva..rva + bytes.len()].copy_from_slice(bytes);
    }
}

impl MemoryBackend for SyntheticImageBackend {
    fn module_base(&self, _module: &str) -> EngineResult<u64> {
        Ok(self.base)
    }

    fn read_bytes(&self, addr: u64, len: usize) -> EngineResult<Vec<u8>> {
        for (cbase, cbuf) in self.caves.lock().iter() {
            if addr >= *cbase && addr + len as u64 <= *cbase + cbuf.len() as u64 {
                let start = (addr - *cbase) as usize;
                return Ok(cbuf[start..start + len].to_vec());
            }
        }
        let img = self.image.lock();
        let off = addr.checked_sub(self.base).ok_or(EngineError::NotAttached)? as usize;
        if off + len > img.len() {
            return Err(EngineError::NotAttached);
        }
        Ok(img[off..off + len].to_vec())
    }

    fn scan_aob(&self, _module: &str, pattern: &[Option<u8>]) -> EngineResult<u64> {
        let img = self.image.lock();
        let anchor_idx = pattern.iter().position(|b| b.is_some()).unwrap();
        let anchor = pattern[anchor_idx].unwrap();
        let limit = img.len().saturating_sub(pattern.len());
        for i in 0..=limit {
            if img[i + anchor_idx] == anchor {
                let mut ok = true;
                for (k, p) in pattern.iter().enumerate() {
                    if let Some(exp) = p {
                        if img[i + k] != *exp {
                            ok = false;
                            break;
                        }
                    }
                }
                if ok {
                    return Ok(self.base + i as u64);
                }
            }
        }
        Err(EngineError::AobNotFound {
            symbol: "DWORIGINS.exe".to_string(),
            pattern: format!("len {}", pattern.len()),
        })
    }

    fn alloc_near(&self, _near_addr: u64, size: usize) -> EngineResult<u64> {
        let alloc_len = size.max(0x1000);
        let step = ((alloc_len + 0xFFFF) & !0xFFFF) as u64;
        let addr = self.next_cave.fetch_add(step, Ordering::Relaxed);
        self.caves.lock().push((addr, vec![0u8; alloc_len]));
        Ok(addr)
    }
}

impl TransactionMemoryOps for SyntheticImageBackend {
    fn write_bytes_protected(&self, addr: u64, bytes: &[u8]) -> EngineResult<()> {
        if addr >= self.base && addr < self.base + 0x1000 {
            return Err(EngineError::Win32 {
                op: "PeHeaderProtectionGuard",
                message: format!("refused write to read-only PE header at 0x{addr:X}"),
            });
        }
        for (cbase, cbuf) in self.caves.lock().iter_mut() {
            if addr >= *cbase && addr + bytes.len() as u64 <= *cbase + cbuf.len() as u64 {
                let start = (addr - *cbase) as usize;
                cbuf[start..start + bytes.len()].copy_from_slice(bytes);
                return Ok(());
            }
        }
        let mut img = self.image.lock();
        let off = addr.checked_sub(self.base).ok_or(EngineError::NotAttached)? as usize;
        if off + bytes.len() > img.len() {
            return Err(EngineError::NotAttached);
        }
        img[off..off + bytes.len()].copy_from_slice(bytes);
        Ok(())
    }

    fn free_memory(&self, addr: u64) -> EngineResult<()> {
        self.freed_caves.lock().push(addr);
        Ok(())
    }
}

#[test]
fn test_45903_flag_redirection_and_rip_relative_encoding() {
    let table = build_embedded_catalog();
    let entry_45903 = table.get_entry("45903").expect("45903 missing");
    let script_45903 = entry_45903.assembler_script.as_deref().unwrap();

    // Place synthetic 45903 target sequence at shifted RVA 0x11B2E2 (non-v1.0.0.7 site)
    let backend = SyntheticImageBackend::new(0x20_0000);
    let seq_45903: [u8; 39] = [
        0x48, 0x8B, 0x40, 0x10, 0x48, 0x85, 0xC0, 0x74, 0x32, 0x81, 0x78, 0x30, 0x55, 0x02, 0x00,
        0x00, 0x76, 0x19, 0x48, 0x8B, 0x40, 0x28, 0xF3, 0x0F, 0x10, 0x80, 0xA8, 0x12, 0x00, 0x00,
        0xF3, 0x0F, 0x59, 0x41, 0x34, 0x0F, 0x2F, 0x41, 0x38,
    ];
    backend.write_code_segment(0x11B2CC, &seq_45903);

    let proc_mgr = ProcessManager::new();
    let symbols = SymbolRegistry::new();
    let freeze_mgr = FreezeManager::new();
    let log_path = std::env::temp_dir().join("dwo-test-45903-rip.jsonl");
    let tx_mgr = TransactionManager::new(proc_mgr, symbols.clone(), freeze_mgr, log_path);

    let res = tx_mgr
        .activate_with_backend(entry_45903, script_45903, &backend)
        .expect("45903 activation failed");
    assert!(res.active);

    let pe_flags = *symbols
        .snapshot()
        .get("__dwo_pe_flags")
        .expect("__dwo_pe_flags missing");

    let flag_bytes = backend.read_bytes(pe_flags, 3).unwrap();
    assert_eq!(flag_bytes, vec![0x00, 0x00, 0x00]);

    let (cave_addr, cave_bytes) = {
        let caves = backend.caves.lock();
        caves
            .iter()
            .filter(|(a, _)| *a != pe_flags)
            .find(|(_, b)| b.iter().any(|&v| v != 0))
            .map(|(a, b)| (*a, b.clone()))
            .expect("newmem cave not found")
    };

    let mut decoder =
        iced_x86::Decoder::with_ip(64, &cave_bytes, cave_addr, iced_x86::DecoderOptions::NONE);
    let mut cmp_targets = Vec::new();
    let mut probe_write_targets = Vec::new();
    let mut instr = iced_x86::Instruction::default();

    while decoder.can_decode() {
        decoder.decode_out(&mut instr);
        if instr.is_invalid()
            || (instr.mnemonic() == iced_x86::Mnemonic::Add
                && instr.op0_kind() == iced_x86::OpKind::Memory
                && cave_bytes[(instr.ip() - cave_addr) as usize] == 0)
        {
            break;
        }
        if instr.is_ip_rel_memory_operand() {
            let target = instr.ip_rel_memory_address();
            if instr.mnemonic() == iced_x86::Mnemonic::Cmp {
                cmp_targets.push(target);
            } else if instr.mnemonic() == iced_x86::Mnemonic::Mov {
                probe_write_targets.push(target);
            }
        }
    }

    assert_eq!(
        cmp_targets,
        vec![pe_flags, pe_flags + 1, pe_flags + 2],
        "45903 cmp byte ptr targets must map cleanly to __dwo_pe_flags +0, +1, +2"
    );
    assert_eq!(
        probe_write_targets,
        vec![pe_flags + PE_FLAGS_PROBE_RCX_OFFSET],
        "45903 diagnostic probe must write rcx to __dwo_pe_flags + 0x08"
    );
}

#[test]
fn test_horse_stamina_bundle_atomic_enable_disable_and_rollback() {
    let table = build_embedded_catalog();
    let e_dash = table.get_entry("38784").expect("38784 missing").clone();
    let e_sprint = table.get_entry("45974").expect("45974 missing").clone();

    let backend = SyntheticImageBackend::new(0x20_0000);
    // 38784 pattern at RVA 0x0FBA23
    let seq_dash: [u8; 9] = [0xF3, 0x0F, 0x11, 0x87, 0x80, 0x02, 0x00, 0x00, 0x48];
    // 45974 dual-timer pattern at RVA 0x193077
    let seq_sprint: [u8; 36] = [
        0x0F, 0x2F, 0xC7, 0x76, 0x0D, 0xF3, 0x41, 0x0F, 0x5C, 0x06, 0xF3, 0x0F, 0x11, 0x86, 0x90,
        0x02, 0x00, 0x00, 0xF3, 0x0F, 0x10, 0x86, 0x8C, 0x02, 0x00, 0x00, 0x0F, 0x2F, 0xC7, 0x76,
        0x11, 0xF3, 0x41, 0x0F, 0x5C, 0x06,
    ];
    backend.write_code_segment(0x0FBA23, &seq_dash);
    backend.write_code_segment(0x193077, &seq_sprint);

    let tx_mgr = TransactionManager::new(
        ProcessManager::new(),
        SymbolRegistry::new(),
        FreezeManager::new(),
        std::env::temp_dir().join("dwo-test-horse-bundle.jsonl"),
    );

    let enabled = tx_mgr
        .activate_bundle_with_backend(&[e_dash.clone(), e_sprint.clone()], &backend)
        .expect("Horse stamina bundle activation failed");
    assert_eq!(enabled.len(), 2);
    assert!(tx_mgr.is_active("38784"));
    assert!(tx_mgr.is_active("45974"));
    assert_eq!(enabled[1].hooks_applied, 2);

    let ids = vec!["38784".to_string(), "45974".to_string()];
    let disabled = tx_mgr
        .deactivate_bundle_with_backend(&ids, &backend)
        .expect("Horse stamina bundle deactivation failed");
    assert_eq!(disabled.len(), 2);
    assert!(!tx_mgr.is_active("38784"));
    assert!(!tx_mgr.is_active("45974"));
    assert_eq!(
        backend.read_bytes(backend.base + 0x0FBA23, 9).unwrap(),
        seq_dash
    );
    assert_eq!(
        backend.read_bytes(backend.base + 0x193077, 36).unwrap(),
        seq_sprint
    );

    // Atomic rollback when 2nd entry (45974) is absent from target image
    let partial_backend = SyntheticImageBackend::new(0x20_0000);
    partial_backend.write_code_segment(0x0FBA23, &seq_dash);
    let tx_mgr2 = TransactionManager::new(
        ProcessManager::new(),
        SymbolRegistry::new(),
        FreezeManager::new(),
        std::env::temp_dir().join("dwo-test-horse-rollback.jsonl"),
    );
    let err = tx_mgr2.activate_bundle_with_backend(&[e_dash, e_sprint], &partial_backend);
    assert!(err.is_err(), "Bundle should fail when second entry fails");
    assert!(!tx_mgr2.is_active("38784"));
    assert!(!tx_mgr2.is_active("45974"));
    assert_eq!(
        partial_backend
            .read_bytes(partial_backend.base + 0x0FBA23, 9)
            .unwrap(),
        seq_dash
    );
    assert_eq!(partial_backend.freed_caves.lock().len(), 1);
}

#[test]
fn test_branding_signature_and_ownership_meta() {
    use crate::branding::{
        get_ownership_meta, write_audit_session_watermark, BINARY_IP_SIGNATURE_STR,
        DWORIGINS_SUPER_IP_SIGNATURE,
    };

    assert_eq!(
        &DWORIGINS_SUPER_IP_SIGNATURE[..],
        BINARY_IP_SIGNATURE_STR.as_bytes()
    );
    let meta = get_ownership_meta();
    assert_eq!(meta.app_name, "DWOrigins Super");
    assert_eq!(meta.created_by, "Timotius");
    assert_eq!(meta.signature_sha256.len(), 64);
    assert!(meta
        .signature_sha256
        .bytes()
        .all(|b| matches!(b, b'0'..=b'9' | b'a'..=b'f')));
    assert!(meta
        .license_text
        .contains("Copyright (c) 2026 Timotius. All Rights Reserved."));
    assert!(meta.notice_text.contains("Timotius"));

    let test_log = std::env::temp_dir().join("dwo-test-watermark-audit.jsonl");
    let _ = std::fs::remove_file(&test_log);
    write_audit_session_watermark(&test_log);
    let content = std::fs::read_to_string(&test_log).expect("failed reading audit watermark log");
    assert!(content.contains(r#""app":"DWOrigins Super""#));
    assert!(content.contains(r#""created_by":"Timotius""#));
    let _ = std::fs::remove_file(&test_log);
}
