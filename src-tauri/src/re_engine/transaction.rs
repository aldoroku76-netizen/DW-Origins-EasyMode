// DWOrigins Super — Created by Timotius | Copyright (c) 2026 Timotius. All Rights Reserved.

use crate::re_engine::aa_engine::{
    compile_section, parse_script_sections, CompiledBlock, LiveProcessBackend, MemoryBackend,
    ScriptSections, SymbolRegistry,
};
use crate::re_engine::ct_parser::CheatEntry;
use crate::re_engine::curated_hooks::{
    prepare_script_for_target, PE_FLAGS_PROBE_RCX_OFFSET, PE_FLAGS_SYMBOL,
};
use crate::re_engine::memory_rw::FreezeManager;
use crate::re_engine::process::ProcessManager;
use crate::re_engine::{EngineError, EngineResult};
use chrono::Utc;
use parking_lot::Mutex;
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::fs::{create_dir_all, OpenOptions};
use std::io::Write;
use std::path::PathBuf;
use std::sync::Arc;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AppliedPatch {
    pub address: u64,
    pub label: String,
    pub original_bytes: Vec<u8>,
    pub patched_bytes: Vec<u8>,
    pub is_cave: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AllocatedCave {
    pub name: String,
    pub address: u64,
    pub size: usize,
    pub near_addr: u64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ActiveScriptTransaction {
    pub entry_id: String,
    pub description: String,
    pub patches: Vec<AppliedPatch>,
    pub caves: Vec<AllocatedCave>,
    pub registered_symbols: Vec<String>,
    pub activated_at: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AuditLogEvent {
    pub timestamp: String,
    pub level: String,
    pub action: String,
    pub entry_id: Option<String>,
    pub description: Option<String>,
    pub resolved_addr: Option<String>,
    pub cave_addr: Option<String>,
    pub status: String,
    pub detail: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ActiveStateSnapshot {
    pub active_entry_ids: Vec<String>,
    pub caves: Vec<AllocatedCave>,
    pub symbols: Vec<(String, u64)>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ScriptToggleResult {
    pub entry_id: String,
    pub active: bool,
    pub hooks_applied: usize,
    pub caves_allocated: usize,
    pub registered_symbols: Vec<String>,
}

/// Abstract read/write/alloc/free adapter so atomic transactions can also be unit-tested on mock memory.
pub trait TransactionMemoryOps: MemoryBackend {
    fn write_bytes_protected(&self, addr: u64, bytes: &[u8]) -> EngineResult<()>;
    fn free_memory(&self, addr: u64) -> EngineResult<()>;
}

impl TransactionMemoryOps for LiveProcessBackend {
    fn write_bytes_protected(&self, addr: u64, bytes: &[u8]) -> EngineResult<()> {
        self.proc().write_bytes_protected(addr, bytes)
    }
    fn free_memory(&self, addr: u64) -> EngineResult<()> {
        self.proc().free_memory(addr)
    }
}

pub struct TransactionManager {
    proc: Arc<ProcessManager>,
    symbols: Arc<SymbolRegistry>,
    freeze_mgr: Arc<FreezeManager>,
    active: Mutex<HashMap<String, ActiveScriptTransaction>>,
    pe_flags_cave: Mutex<Option<u64>>,
    audit_log_path: PathBuf,
    audit_buffer: Mutex<Vec<AuditLogEvent>>,
    event_sink: Mutex<Option<Arc<dyn Fn(AuditLogEvent) + Send + Sync>>>,
}

impl TransactionManager {
    pub fn new(
        proc: Arc<ProcessManager>,
        symbols: Arc<SymbolRegistry>,
        freeze_mgr: Arc<FreezeManager>,
        audit_log_path: PathBuf,
    ) -> Arc<Self> {
        if let Some(parent) = audit_log_path.parent() {
            let _ = create_dir_all(parent);
        }
        Arc::new(Self {
            proc,
            symbols,
            freeze_mgr,
            active: Mutex::new(HashMap::new()),
            pe_flags_cave: Mutex::new(None),
            audit_log_path,
            audit_buffer: Mutex::new(Vec::with_capacity(256)),
            event_sink: Mutex::new(None),
        })
    }

    pub fn set_event_sink(&self, sink: Arc<dyn Fn(AuditLogEvent) + Send + Sync>) {
        *self.event_sink.lock() = Some(sink);
    }

    pub fn emit_audit(&self, event: AuditLogEvent) {
        tracing::info!(
            action = %event.action,
            status = %event.status,
            entry_id = ?event.entry_id,
            detail = %event.detail,
            "audit_event"
        );

        if let Ok(mut f) = OpenOptions::new()
            .create(true)
            .append(true)
            .open(&self.audit_log_path)
        {
            if let Ok(line) = serde_json::to_string(&event) {
                let _ = writeln!(f, "{line}");
            }
        }

        {
            let mut buf = self.audit_buffer.lock();
            buf.push(event.clone());
            if buf.len() > 500 {
                let excess = buf.len() - 500;
                buf.drain(0..excess);
            }
        }

        if let Some(sink) = self.event_sink.lock().as_ref().cloned() {
            sink(event);
        }
    }

    pub fn get_audit_logs(&self) -> Vec<AuditLogEvent> {
        self.audit_buffer.lock().clone()
    }

    pub fn get_active_snapshot(&self) -> ActiveStateSnapshot {
        let guard = self.active.lock();
        let active_entry_ids = guard.keys().cloned().collect();
        let mut caves = Vec::new();
        for tx in guard.values() {
            caves.extend(tx.caves.clone());
        }
        let mut symbols: Vec<(String, u64)> = self.symbols.snapshot().into_iter().collect();
        symbols.sort_by(|a, b| a.0.cmp(&b.0));
        ActiveStateSnapshot {
            active_entry_ids,
            caves,
            symbols,
        }
    }

    pub fn is_active(&self, entry_id: &str) -> bool {
        self.active.lock().contains_key(entry_id)
    }

    pub fn activate_script_entry(
        self: &Arc<Self>,
        entry: &CheatEntry,
        safe_mode: bool,
    ) -> EngineResult<ScriptToggleResult> {
        if safe_mode && entry.writes_save_warning {
            let err = EngineError::SafeModeBlocked {
                description: entry.description.clone(),
            };
            self.emit_audit(AuditLogEvent {
                timestamp: Utc::now().to_rfc3339(),
                level: "WARN".to_string(),
                action: "SAFE_MODE_BLOCK".to_string(),
                entry_id: Some(entry.id.clone()),
                description: Some(entry.description.clone()),
                resolved_addr: None,
                cave_addr: None,
                status: "BLOCKED".to_string(),
                detail: err.to_string(),
            });
            return Err(err);
        }

        if !self.proc.is_attached() {
            let err = EngineError::NotAttached;
            self.emit_audit(AuditLogEvent {
                timestamp: Utc::now().to_rfc3339(),
                level: "ERROR".to_string(),
                action: "PROCESS_NOT_ATTACHED".to_string(),
                entry_id: Some(entry.id.clone()),
                description: Some(entry.description.clone()),
                resolved_addr: None,
                cave_addr: None,
                status: "FAILED".to_string(),
                detail: err.to_string(),
            });
            return Err(err);
        }

        let script = entry
            .assembler_script
            .as_deref()
            .ok_or_else(|| EngineError::Assembler {
                context: entry.id.clone(),
                message: "entry has no AssemblerScript".to_string(),
            })?;

        let backend = LiveProcessBackend::new(self.proc.clone());
        let res = self.activate_with_backend(entry, script, &backend)?;
        if entry.id == "45903" && res.active {
            self.spawn_vitals_diagnostic_probe();
        }
        Ok(res)
    }

    pub fn activate_script_bundle(
        self: &Arc<Self>,
        entries: &[CheatEntry],
        safe_mode: bool,
    ) -> EngineResult<Vec<ScriptToggleResult>> {
        if safe_mode {
            for entry in entries {
                if entry.writes_save_warning {
                    let err = EngineError::SafeModeBlocked {
                        description: entry.description.clone(),
                    };
                    self.emit_audit(AuditLogEvent {
                        timestamp: Utc::now().to_rfc3339(),
                        level: "WARN".to_string(),
                        action: "SAFE_MODE_BLOCK".to_string(),
                        entry_id: Some(entry.id.clone()),
                        description: Some(entry.description.clone()),
                        resolved_addr: None,
                        cave_addr: None,
                        status: "BLOCKED".to_string(),
                        detail: err.to_string(),
                    });
                    return Err(err);
                }
            }
        }

        if !self.proc.is_attached() {
            let err = EngineError::NotAttached;
            self.emit_audit(AuditLogEvent {
                timestamp: Utc::now().to_rfc3339(),
                level: "ERROR".to_string(),
                action: "PROCESS_NOT_ATTACHED".to_string(),
                entry_id: entries.first().map(|e| e.id.clone()),
                description: entries.first().map(|e| e.description.clone()),
                resolved_addr: None,
                cave_addr: None,
                status: "FAILED".to_string(),
                detail: err.to_string(),
            });
            return Err(err);
        }

        let backend = LiveProcessBackend::new(self.proc.clone());
        self.activate_bundle_with_backend(entries, &backend)
    }

    pub fn deactivate_script_bundle(&self, entry_ids: &[String]) -> EngineResult<Vec<ScriptToggleResult>> {
        let backend = LiveProcessBackend::new(self.proc.clone());
        self.deactivate_bundle_with_backend(entry_ids, &backend)
    }

    pub fn activate_bundle_with_backend<B: TransactionMemoryOps>(
        &self,
        entries: &[CheatEntry],
        backend: &B,
    ) -> EngineResult<Vec<ScriptToggleResult>> {
        let mut results = Vec::with_capacity(entries.len());
        let mut newly_activated: Vec<String> = Vec::with_capacity(entries.len());

        for entry in entries {
            let was_active = self.is_active(&entry.id);
            let script = match entry.assembler_script.as_deref() {
                Some(s) => s,
                None => {
                    let err = EngineError::Assembler {
                        context: entry.id.clone(),
                        message: "entry has no AssemblerScript".to_string(),
                    };
                    self.rollback_bundle_ids(&newly_activated, backend, &err);
                    return Err(err);
                }
            };
            match self.activate_with_backend(entry, script, backend) {
                Ok(res) => {
                    if !was_active && res.active {
                        newly_activated.push(entry.id.clone());
                    }
                    results.push(res);
                }
                Err(err) => {
                    self.rollback_bundle_ids(&newly_activated, backend, &err);
                    return Err(err);
                }
            }
        }

        Ok(results)
    }

    fn rollback_bundle_ids<B: TransactionMemoryOps>(
        &self,
        newly_activated: &[String],
        backend: &B,
        err: &EngineError,
    ) {
        for id in newly_activated.iter().rev() {
            let _ = self.deactivate_with_backend(id, backend);
        }
        if !newly_activated.is_empty() {
            self.emit_audit(AuditLogEvent {
                timestamp: Utc::now().to_rfc3339(),
                level: "ERROR".to_string(),
                action: "ATOMIC_BUNDLE_ROLLBACK".to_string(),
                entry_id: newly_activated.last().cloned(),
                description: None,
                resolved_addr: None,
                cave_addr: None,
                status: "ROLLED_BACK".to_string(),
                detail: format!(
                    "Rolled back {} bundle entry(ies) [{}] after failure: {err}",
                    newly_activated.len(),
                    newly_activated.join(", ")
                ),
            });
        }
    }

    pub fn deactivate_bundle_with_backend<B: TransactionMemoryOps>(
        &self,
        entry_ids: &[String],
        backend: &B,
    ) -> EngineResult<Vec<ScriptToggleResult>> {
        let mut results = Vec::with_capacity(entry_ids.len());
        for id in entry_ids.iter().rev() {
            results.push(self.deactivate_with_backend(id, backend)?);
        }
        results.reverse();
        Ok(results)
    }

    pub fn pe_flags_cave_addr(&self) -> Option<u64> {
        *self.pe_flags_cave.lock()
    }

    /// One-shot background diagnostic probe triggered when ID `45903` activates on a live process.
    /// Reads the captured `[rcx]` vitals pointer and verifies health/musou/battle-qi float offsets.
    pub fn spawn_vitals_diagnostic_probe(self: &Arc<Self>) {
        let Ok(handle) = tokio::runtime::Handle::try_current() else {
            return;
        };
        let Some(pe_addr) = self.pe_flags_cave_addr() else {
            return;
        };
        let tx = Arc::clone(self);
        handle.spawn(async move {
            for _ in 0..20 {
                if !tx.proc.is_attached() || !tx.is_active("45903") {
                    return;
                }
                let flags = tx.proc.read_bytes(pe_addr, 3).unwrap_or_else(|_| vec![0, 0, 0]);
                if let Ok(rcx_ptr) = tx.proc.read_u64(pe_addr + PE_FLAGS_PROBE_RCX_OFFSET) {
                    if rcx_ptr >= 0x10000 && rcx_ptr <= 0x7FFF_FFFF_FFFF {
                        if let Ok(buf) = tx.proc.read_bytes(rcx_ptr, 0x78) {
                            let f = |off: usize| -> f32 {
                                f32::from_le_bytes(buf[off..off + 4].try_into().unwrap())
                            };
                            let hp_max = f(0x34);
                            let hp_cur = f(0x38);
                            let musou_max = f(0x40);
                            let musou_cur = f(0x44);
                            let qi_max = f(0x6C);
                            let qi_cur = f(0x70);
                            tx.emit_audit(AuditLogEvent {
                                timestamp: Utc::now().to_rfc3339(),
                                level: "INFO".to_string(),
                                action: "VITALS_PROBE".to_string(),
                                entry_id: Some("45903".to_string()),
                                description: Some("Infinite Health / Musou / Battle Qi".to_string()),
                                resolved_addr: Some(format!("0x{rcx_ptr:X}")),
                                cave_addr: Some(format!("0x{pe_addr:X}")),
                                status: "VERIFIED".to_string(),
                                detail: format!(
                                    "flags=[HP_excl={}, Musou_excl={}, Qi_excl={}] | HP(+38/+34)={:.1}/{:.1} | Musou(+44/+40)={:.1}/{:.1} | BattleQi(+70/+6C)={:.1}/{:.1}",
                                    flags[0], flags[1], flags[2],
                                    hp_cur, hp_max, musou_cur, musou_max, qi_cur, qi_max
                                ),
                            });
                            return;
                        }
                    }
                }
                tokio::time::sleep(std::time::Duration::from_millis(150)).await;
            }
            if tx.proc.is_attached() && tx.is_active("45903") {
                let flags = tx.proc.read_bytes(pe_addr, 3).unwrap_or_else(|_| vec![0, 0, 0]);
                tx.emit_audit(AuditLogEvent {
                    timestamp: Utc::now().to_rfc3339(),
                    level: "INFO".to_string(),
                    action: "VITALS_PROBE".to_string(),
                    entry_id: Some("45903".to_string()),
                    description: Some("Infinite Health / Musou / Battle Qi".to_string()),
                    resolved_addr: Some("0x0".to_string()),
                    cave_addr: Some(format!("0x{pe_addr:X}")),
                    status: "WAITING".to_string(),
                    detail: format!(
                        "flags=[HP_excl={}, Musou_excl={}, Qi_excl={}] | rcx=0x0 (enter active combat to populate player vitals pointer)",
                        flags[0], flags[1], flags[2]
                    ),
                });
            }
        });
    }

    fn ensure_pe_flags_cave<B: TransactionMemoryOps>(&self, backend: &B) -> EngineResult<u64> {
        let mut guard = self.pe_flags_cave.lock();
        if let Some(addr) = *guard {
            self.symbols.insert(PE_FLAGS_SYMBOL.to_string(), addr);
            return Ok(addr);
        }
        let base = backend.module_base("DWORIGINS.exe")?;
        let addr = backend.alloc_near(base, 0x1000)?;
        backend.write_bytes_protected(addr, &[0u8; 32])?;
        self.symbols.insert(PE_FLAGS_SYMBOL.to_string(), addr);
        *guard = Some(addr);
        self.emit_audit(AuditLogEvent {
            timestamp: Utc::now().to_rfc3339(),
            level: "INFO".to_string(),
            action: "PE_FLAG_CAVE_ALLOCATED".to_string(),
            entry_id: None,
            description: Some("Redirected PE-header flags (+28/+29/+2A)".to_string()),
            resolved_addr: Some(format!("0x{base:X}")),
            cave_addr: Some(format!("0x{addr:X}")),
            status: "READY".to_string(),
            detail: format!("Allocated zero-initialized RW PE-flag cave {PE_FLAGS_SYMBOL} at 0x{addr:X}"),
        });
        Ok(addr)
    }

    /// Core atomic activation algorithm parameterized over `TransactionMemoryOps` so unit tests
    /// can prove exact mid-hook rollback semantics without needing a live game process.
    pub fn activate_with_backend<B: TransactionMemoryOps>(
        &self,
        entry: &CheatEntry,
        script: &str,
        backend: &B,
    ) -> EngineResult<ScriptToggleResult> {
        if self.active.lock().contains_key(&entry.id) {
            return Ok(ScriptToggleResult {
                entry_id: entry.id.clone(),
                active: true,
                hooks_applied: 0,
                caves_allocated: 0,
                registered_symbols: vec![],
            });
        }

        let initial_syms = self.symbols.snapshot();
        let (prepared_script, adapt_note) =
            match prepare_script_for_target(&entry.id, script, backend, &initial_syms) {
                Ok(pair) => pair,
                Err(err) => {
                    self.emit_audit(AuditLogEvent {
                        timestamp: Utc::now().to_rfc3339(),
                        level: "ERROR".to_string(),
                        action: classify_error_action(&err).to_string(),
                        entry_id: Some(entry.id.clone()),
                        description: Some(entry.description.clone()),
                        resolved_addr: None,
                        cave_addr: None,
                        status: "FAILED".to_string(),
                        detail: err.to_string(),
                    });
                    return Err(err);
                }
            };

        if prepared_script.contains(PE_FLAGS_SYMBOL) {
            let pe_addr = self.ensure_pe_flags_cave(backend)?;
            if entry.id == "45903" {
                let flags = [
                    u8::from(self.is_active("38766")),
                    u8::from(self.is_active("38767")),
                    u8::from(self.is_active("38768")),
                ];
                backend.write_bytes_protected(pe_addr, &flags)?;
                backend.write_bytes_protected(pe_addr + PE_FLAGS_PROBE_RCX_OFFSET, &[0u8; 8])?;
            }
        }

        if let Some(note) = adapt_note {
            self.emit_audit(AuditLogEvent {
                timestamp: Utc::now().to_rfc3339(),
                level: "INFO".to_string(),
                action: "AOB_ADAPTED".to_string(),
                entry_id: Some(entry.id.clone()),
                description: Some(entry.description.clone()),
                resolved_addr: None,
                cave_addr: None,
                status: "ADAPTED".to_string(),
                detail: note,
            });
        }

        let sections: ScriptSections = parse_script_sections(&prepared_script)?;
        let global_syms = self.symbols.snapshot();

        // Phase 1-3 (AOB scan + ALL assert checks + alloc_near + x86_64 assembly)
        let compiled = match compile_section(&sections.enable, &sections.global_defines, &global_syms, backend) {
            Ok(c) => c,
            Err(err) => {
                self.emit_audit(AuditLogEvent {
                    timestamp: Utc::now().to_rfc3339(),
                    level: "ERROR".to_string(),
                    action: classify_error_action(&err).to_string(),
                    entry_id: Some(entry.id.clone()),
                    description: Some(entry.description.clone()),
                    resolved_addr: None,
                    cave_addr: None,
                    status: "FAILED".to_string(),
                    detail: err.to_string(),
                });
                return Err(err);
            }
        };

        let mut allocated_caves: Vec<AllocatedCave> = compiled
            .caves
            .iter()
            .map(|c| AllocatedCave {
                name: c.name.clone(),
                address: c.address,
                size: c.size,
                near_addr: c.near_addr,
            })
            .collect();

        let rollback_caves = |caves: &[AllocatedCave]| {
            for c in caves.iter().rev() {
                let _ = backend.free_memory(c.address);
            }
        };

        // Snapshot original bytes for every non-cave block BEFORE touching target memory
        let mut prepared_blocks: Vec<(&CompiledBlock, Vec<u8>)> =
            Vec::with_capacity(compiled.blocks.len());
        for blk in &compiled.blocks {
            if blk.bytes.is_empty() {
                continue;
            }
            if blk.is_cave {
                prepared_blocks.push((blk, Vec::new()));
            } else {
                match backend.read_bytes(blk.address, blk.bytes.len()) {
                    Ok(orig) => prepared_blocks.push((blk, orig)),
                    Err(err) => {
                        rollback_caves(&allocated_caves);
                        self.emit_audit(AuditLogEvent {
                            timestamp: Utc::now().to_rfc3339(),
                            level: "ERROR".to_string(),
                            action: "SNAPSHOT_ROLLBACK".to_string(),
                            entry_id: Some(entry.id.clone()),
                            description: Some(entry.description.clone()),
                            resolved_addr: Some(format!("0x{:X}", blk.address)),
                            cave_addr: None,
                            status: "ROLLED_BACK".to_string(),
                            detail: format!(
                                "Failed reading original bytes at {}: {err}",
                                blk.label
                            ),
                        });
                        return Err(err);
                    }
                }
            }
        }

        // Write caves FIRST, then hook sites — rollback everything on ANY write failure
        let mut applied_patches: Vec<AppliedPatch> = Vec::with_capacity(prepared_blocks.len());
        // Order: caves first so hook JMPs never jump into uninitialized memory
        let ordered_iter = prepared_blocks
            .iter()
            .filter(|(b, _)| b.is_cave)
            .chain(prepared_blocks.iter().filter(|(b, _)| !b.is_cave));

        for (blk, orig) in ordered_iter {
            if let Err(err) = backend.write_bytes_protected(blk.address, &blk.bytes) {
                // Atomic reverse rollback of all already-applied patches
                for patch in applied_patches.iter().rev() {
                    if !patch.is_cave {
                        let _ = backend.write_bytes_protected(patch.address, &patch.original_bytes);
                    }
                }
                rollback_caves(&allocated_caves);
                self.emit_audit(AuditLogEvent {
                    timestamp: Utc::now().to_rfc3339(),
                    level: "ERROR".to_string(),
                    action: "ATOMIC_ROLLBACK".to_string(),
                    entry_id: Some(entry.id.clone()),
                    description: Some(entry.description.clone()),
                    resolved_addr: Some(format!("0x{:X}", blk.address)),
                    cave_addr: allocated_caves.first().map(|c| format!("0x{:X}", c.address)),
                    status: "ROLLED_BACK".to_string(),
                    detail: format!(
                        "Write failed on hook '{}' ({}); rolled back {} patch(es) and freed {} cave(s): {}",
                        blk.label,
                        format!("0x{:X}", blk.address),
                        applied_patches.len(),
                        allocated_caves.len(),
                        err
                    ),
                });
                return Err(err);
            }

            applied_patches.push(AppliedPatch {
                address: blk.address,
                label: blk.label.clone(),
                original_bytes: orig.clone(),
                patched_bytes: blk.bytes.clone(),
                is_cave: blk.is_cave,
            });
        }

        // Register exported symbols globally
        let mut reg_syms = Vec::new();
        for sym in &compiled.registered_symbols {
            if let Some(&addr) = compiled.resolved_symbols.get(sym) {
                self.symbols.insert(sym.clone(), addr);
                reg_syms.push(sym.clone());
            }
        }

        let hook_count = applied_patches.iter().filter(|p| !p.is_cave).count();
        let cave_count = allocated_caves.len();
        let first_hook_addr = applied_patches
            .iter()
            .find(|p| !p.is_cave)
            .map(|p| format!("0x{:X}", p.address));
        let first_cave_addr = allocated_caves.first().map(|c| format!("0x{:X}", c.address));

        let tx = ActiveScriptTransaction {
            entry_id: entry.id.clone(),
            description: entry.description.clone(),
            patches: applied_patches,
            caves: std::mem::take(&mut allocated_caves),
            registered_symbols: reg_syms.clone(),
            activated_at: Utc::now().to_rfc3339(),
        };
        self.active.lock().insert(entry.id.clone(), tx);

        self.emit_audit(AuditLogEvent {
            timestamp: Utc::now().to_rfc3339(),
            level: "INFO".to_string(),
            action: "SCRIPT_ENABLED".to_string(),
            entry_id: Some(entry.id.clone()),
            description: Some(entry.description.clone()),
            resolved_addr: first_hook_addr,
            cave_addr: first_cave_addr,
            status: "ACTIVE".to_string(),
            detail: format!(
                "Committed {hook_count} patch(es), {cave_count} near-cave(s), {} symbol(s)",
                reg_syms.len()
            ),
        });

        Ok(ScriptToggleResult {
            entry_id: entry.id.clone(),
            active: true,
            hooks_applied: hook_count,
            caves_allocated: cave_count,
            registered_symbols: reg_syms,
        })
    }

    pub fn deactivate_script_entry(&self, entry_id: &str) -> EngineResult<ScriptToggleResult> {
        let backend = LiveProcessBackend::new(self.proc.clone());
        self.deactivate_with_backend(entry_id, &backend)
    }

    pub fn deactivate_with_backend<B: TransactionMemoryOps>(
        &self,
        entry_id: &str,
        backend: &B,
    ) -> EngineResult<ScriptToggleResult> {
        let tx = {
            let mut guard = self.active.lock();
            guard.remove(entry_id)
        };
        let Some(tx) = tx else {
            return Ok(ScriptToggleResult {
                entry_id: entry_id.to_string(),
                active: false,
                hooks_applied: 0,
                caves_allocated: 0,
                registered_symbols: vec![],
            });
        };

        let mut restored = 0usize;
        for patch in tx.patches.iter().rev() {
            if !patch.is_cave {
                let _ = backend.write_bytes_protected(patch.address, &patch.original_bytes);
                restored += 1;
            }
        }
        for sym in &tx.registered_symbols {
            self.symbols.remove(sym);
        }
        for cave in tx.caves.iter().rev() {
            let _ = backend.free_memory(cave.address);
        }

        self.emit_audit(AuditLogEvent {
            timestamp: Utc::now().to_rfc3339(),
            level: "INFO".to_string(),
            action: "SCRIPT_DISABLED".to_string(),
            entry_id: Some(tx.entry_id.clone()),
            description: Some(tx.description.clone()),
            resolved_addr: tx
                .patches
                .iter()
                .find(|p| !p.is_cave)
                .map(|p| format!("0x{:X}", p.address)),
            cave_addr: tx.caves.first().map(|c| format!("0x{:X}", c.address)),
            status: "RESTORED".to_string(),
            detail: format!(
                "Restored {restored} original patch(es) and freed {} cave(s)",
                tx.caves.len()
            ),
        });

        Ok(ScriptToggleResult {
            entry_id: entry_id.to_string(),
            active: false,
            hooks_applied: restored,
            caves_allocated: tx.caves.len(),
            registered_symbols: tx.registered_symbols,
        })
    }

    pub fn emergency_restore_all(&self) -> usize {
        self.freeze_mgr.clear_all();
        let backend = LiveProcessBackend::new(self.proc.clone());
        let ids: Vec<String> = self.active.lock().keys().cloned().collect();
        let count = ids.len();
        for id in ids {
            let _ = self.deactivate_with_backend(&id, &backend);
        }
        if let Some(pe_addr) = self.pe_flags_cave.lock().take() {
            let _ = backend.free_memory(pe_addr);
            self.symbols.remove(PE_FLAGS_SYMBOL);
        }
        if count > 0 {
            self.emit_audit(AuditLogEvent {
                timestamp: Utc::now().to_rfc3339(),
                level: "WARN".to_string(),
                action: "EMERGENCY_RESTORE_ALL".to_string(),
                entry_id: None,
                description: None,
                resolved_addr: None,
                cave_addr: None,
                status: "RESTORED_ALL".to_string(),
                detail: format!("Restored {count} active script transaction(s) and cleared all freezes"),
            });
        }
        count
    }

    pub fn on_process_detach(&self) {
        self.freeze_mgr.clear_all();
        *self.pe_flags_cave.lock() = None;
        self.symbols.remove(PE_FLAGS_SYMBOL);
        let mut guard = self.active.lock();
        if guard.is_empty() {
            return;
        }
        let count = guard.len();
        for (_, tx) in guard.drain() {
            for sym in &tx.registered_symbols {
                self.symbols.remove(sym);
            }
        }
        self.emit_audit(AuditLogEvent {
            timestamp: Utc::now().to_rfc3339(),
            level: "WARN".to_string(),
            action: "TARGET_DETACHED".to_string(),
            entry_id: None,
            description: None,
            resolved_addr: None,
            cave_addr: None,
            status: "CLEARED".to_string(),
            detail: format!("DWORIGINS.exe detached; cleared {count} transaction record(s) and symbols"),
        });
    }
}

fn classify_error_action(err: &EngineError) -> &'static str {
    match err {
        EngineError::NotAttached => "PROCESS_NOT_ATTACHED",
        EngineError::AobNotFound { .. } => "AOB_NOT_FOUND",
        EngineError::AssertMismatch { .. } => "ASSERT_MISMATCH",
        EngineError::NearAllocFailed { .. } => "VIRTUAL_ALLOC_FAILED",
        EngineError::Assembler { .. } => "ASSEMBLY_SYNTAX_ERROR",
        EngineError::Win32 { .. } => "WIN32_API_ERROR",
        _ => "ENABLE_ABORTED",
    }
}

/// RAII Guard ensuring all patches & code caves are restored when the engine drops.
pub struct EngineCleanupGuard {
    pub tx_mgr: Arc<TransactionManager>,
}

impl Drop for EngineCleanupGuard {
    fn drop(&mut self) {
        let _ = self.tx_mgr.emergency_restore_all();
    }
}
