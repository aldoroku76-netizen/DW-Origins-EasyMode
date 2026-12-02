// DWOrigins Super — Created by Timotius | Copyright (c) 2026 Timotius. All Rights Reserved.

use crate::re_engine::aa_engine::{dry_run_inspect, DryRunReport, SymbolRegistry};
use crate::re_engine::ct_parser::{CheatTable, ParsedTablePayload, ScriptCompat};
use crate::re_engine::memory_rw::{
    encode_value_bytes, read_entry_live, var_type_byte_len, write_entry_live, EntryValueReadout,
    FreezeManager, FrozenEntry,
};
use crate::re_engine::process::{ProcessManager, ProcessStatus};
use crate::re_engine::transaction::{
    ActiveStateSnapshot, AuditLogEvent, ScriptToggleResult, TransactionManager,
};
use chrono::Utc;
use parking_lot::RwLock;
use serde::Serialize;
use std::sync::Arc;
use tauri::State;

pub struct AppState {
    pub table: RwLock<Option<CheatTable>>,
    pub proc: Arc<ProcessManager>,
    pub symbols: Arc<SymbolRegistry>,
    pub freeze_mgr: Arc<FreezeManager>,
    pub tx_mgr: Arc<TransactionManager>,
}

#[derive(Debug, Clone, Serialize)]
pub struct ScriptInspectionPayload {
    pub entry_id: String,
    pub description: String,
    pub compat: ScriptCompat,
    pub hook_count: usize,
    pub writes_save_warning: bool,
    pub raw_script: String,
    pub dry_run: DryRunReport,
}

#[tauri::command]
pub fn load_embedded_catalog(state: State<'_, Arc<AppState>>) -> Result<ParsedTablePayload, String> {
    let guard = state.table.read();
    let table = guard
        .as_ref()
        .ok_or_else(|| "Embedded curated catalog unavailable".to_string())?;
    let payload = table.to_payload();
    state.tx_mgr.emit_audit(AuditLogEvent {
        timestamp: Utc::now().to_rfc3339(),
        level: "INFO".to_string(),
        action: "CATALOG_READY".to_string(),
        entry_id: None,
        description: None,
        resolved_addr: None,
        cave_addr: None,
        status: "READY".to_string(),
        detail: format!(
            "Loaded standalone catalog ({} scripts, {} live fields) in {:.2} ms",
            payload.stats.script_count, payload.stats.value_count, payload.stats.parse_ms
        ),
    });
    Ok(payload)
}

#[tauri::command]
pub fn get_process_status(state: State<'_, Arc<AppState>>) -> ProcessStatus {
    state.proc.status()
}

#[tauri::command]
pub fn attach_process(state: State<'_, Arc<AppState>>) -> Result<ProcessStatus, String> {
    state.proc.try_attach().map_err(|e| e.to_string())
}

#[tauri::command]
pub fn toggle_script(
    state: State<'_, Arc<AppState>>,
    entry_id: String,
    enable: bool,
    safe_mode: bool,
) -> Result<ScriptToggleResult, String> {
    if !enable {
        return state
            .tx_mgr
            .deactivate_script_entry(&entry_id)
            .map_err(|e| e.to_string());
    }

    let entry = {
        let guard = state.table.read();
        let table = guard
            .as_ref()
            .ok_or_else(|| "No Cheat Table loaded".to_string())?;
        table
            .get_entry(&entry_id)
            .cloned()
            .ok_or_else(|| format!("Entry '{entry_id}' not found"))?
    };

    state
        .tx_mgr
        .activate_script_entry(&entry, safe_mode)
        .map_err(|e| e.to_string())
}

#[tauri::command]
pub fn toggle_script_bundle(
    state: State<'_, Arc<AppState>>,
    entry_ids: Vec<String>,
    enable: bool,
    safe_mode: bool,
) -> Result<Vec<ScriptToggleResult>, String> {
    if !enable {
        return state
            .tx_mgr
            .deactivate_script_bundle(&entry_ids)
            .map_err(|e| e.to_string());
    }

    let entries = {
        let guard = state.table.read();
        let table = guard
            .as_ref()
            .ok_or_else(|| "No Cheat Table loaded".to_string())?;
        let mut out = Vec::with_capacity(entry_ids.len());
        for id in &entry_ids {
            let entry = table
                .get_entry(id)
                .cloned()
                .ok_or_else(|| format!("Entry '{id}' not found"))?;
            out.push(entry);
        }
        out
    };

    state
        .tx_mgr
        .activate_script_bundle(&entries, safe_mode)
        .map_err(|e| e.to_string())
}

#[tauri::command]
pub fn inspect_script(
    state: State<'_, Arc<AppState>>,
    entry_id: String,
) -> Result<ScriptInspectionPayload, String> {
    let entry = {
        let guard = state.table.read();
        let table = guard
            .as_ref()
            .ok_or_else(|| "No Cheat Table loaded".to_string())?;
        table
            .get_entry(&entry_id)
            .cloned()
            .ok_or_else(|| format!("Entry '{entry_id}' not found"))?
    };

    let raw_script = entry.assembler_script.clone().unwrap_or_default();
    let dry_run = if raw_script.is_empty() {
        DryRunReport {
            success: false,
            error: Some("Entry is not an Auto Assembler Script".to_string()),
            aobs: vec![],
            asserts: vec![],
            caves: vec![],
            blocks: vec![],
            registered_symbols: vec![],
        }
    } else {
        dry_run_inspect(&raw_script)
    };

    Ok(ScriptInspectionPayload {
        entry_id: entry.id,
        description: entry.description,
        compat: entry.compat,
        hook_count: entry.hook_count,
        writes_save_warning: entry.writes_save_warning,
        raw_script,
        dry_run,
    })
}

#[tauri::command]
pub fn read_entry_values(
    state: State<'_, Arc<AppState>>,
    entry_ids: Vec<String>,
) -> Vec<EntryValueReadout> {
    let guard = state.table.read();
    let Some(table) = guard.as_ref() else {
        return Vec::new();
    };
    entry_ids
        .iter()
        .filter_map(|id| table.get_entry(id))
        .map(|entry| read_entry_live(entry, &state.proc, &state.symbols, &state.freeze_mgr))
        .collect()
}

#[tauri::command]
pub fn write_entry_value(
    state: State<'_, Arc<AppState>>,
    entry_id: String,
    value: String,
    as_hex: bool,
    safe_mode: bool,
) -> Result<EntryValueReadout, String> {
    let entry = {
        let guard = state.table.read();
        let table = guard
            .as_ref()
            .ok_or_else(|| "No Cheat Table loaded".to_string())?;
        table
            .get_entry(&entry_id)
            .cloned()
            .ok_or_else(|| format!("Entry '{entry_id}' not found"))?
    };

    if safe_mode && entry.writes_save_warning {
        return Err(format!(
            "Safe Mode blocked writing '{}' (marked as save-modifying in .CT)",
            entry.description
        ));
    }

    let (addr, written) = write_entry_live(&entry, &value, as_hex, &state.proc, &state.symbols)
        .map_err(|e| e.to_string())?;

    if state.freeze_mgr.is_frozen(&entry_id) {
        if let (Some(vt), Some(addr_expr)) = (entry.variable_type.as_deref(), entry.address.as_deref()) {
            state.freeze_mgr.set_frozen(
                &entry_id,
                Some(FrozenEntry {
                    entry_id: entry_id.clone(),
                    variable_type: vt.to_string(),
                    address_expr: addr_expr.to_string(),
                    offsets: entry.offsets.clone(),
                    byte_length: written.len(),
                    value_bytes: written.clone(),
                }),
            );
        }
    }

    state.tx_mgr.emit_audit(AuditLogEvent {
        timestamp: Utc::now().to_rfc3339(),
        level: "INFO".to_string(),
        action: "VALUE_WRITE".to_string(),
        entry_id: Some(entry.id.clone()),
        description: Some(entry.description.clone()),
        resolved_addr: Some(format!("0x{addr:X}")),
        cave_addr: None,
        status: "WRITTEN".to_string(),
        detail: format!("Wrote '{value}' ({} bytes) to 0x{addr:X}", written.len()),
    });

    Ok(read_entry_live(
        &entry,
        &state.proc,
        &state.symbols,
        &state.freeze_mgr,
    ))
}

#[tauri::command]
pub fn set_entry_freeze(
    state: State<'_, Arc<AppState>>,
    entry_id: String,
    frozen: bool,
    value: Option<String>,
    as_hex: Option<bool>,
) -> Result<bool, String> {
    if !frozen {
        state.freeze_mgr.set_frozen(&entry_id, None);
        return Ok(false);
    }

    let entry = {
        let guard = state.table.read();
        let table = guard
            .as_ref()
            .ok_or_else(|| "No Cheat Table loaded".to_string())?;
        table
            .get_entry(&entry_id)
            .cloned()
            .ok_or_else(|| format!("Entry '{entry_id}' not found"))?
    };

    let var_type = entry
        .variable_type
        .as_deref()
        .ok_or_else(|| "Entry has no VariableType".to_string())?;
    let addr_expr = entry
        .address
        .as_deref()
        .ok_or_else(|| "Entry has no Address".to_string())?;

    let bytes = if let Some(val_str) = value {
        encode_value_bytes(var_type, &val_str, as_hex.unwrap_or(entry.show_as_hex), entry.byte_length)
            .map_err(|e| e.to_string())?
    } else {
        let readout = read_entry_live(&entry, &state.proc, &state.symbols, &state.freeze_mgr);
        let addr = readout
            .resolved_address
            .ok_or_else(|| readout.error.unwrap_or_else(|| "Cannot read current value to freeze".to_string()))?;
        let len = var_type_byte_len(var_type, entry.byte_length);
        state.proc.read_bytes(addr, len).map_err(|e| e.to_string())?
    };

    state.freeze_mgr.set_frozen(
        &entry_id,
        Some(FrozenEntry {
            entry_id: entry_id.clone(),
            variable_type: var_type.to_string(),
            address_expr: addr_expr.to_string(),
            offsets: entry.offsets,
            byte_length: bytes.len(),
            value_bytes: bytes,
        }),
    );

    Ok(true)
}

#[tauri::command]
pub fn get_active_caves_and_symbols(state: State<'_, Arc<AppState>>) -> ActiveStateSnapshot {
    state.tx_mgr.get_active_snapshot()
}

#[tauri::command]
pub fn get_audit_logs(state: State<'_, Arc<AppState>>) -> Vec<AuditLogEvent> {
    state.tx_mgr.get_audit_logs()
}

#[tauri::command]
pub fn emergency_restore_all(state: State<'_, Arc<AppState>>) -> usize {
    state.tx_mgr.emergency_restore_all()
}

#[tauri::command]
pub fn get_app_ownership_meta() -> crate::branding::AppOwnershipMeta {
    crate::branding::get_ownership_meta()
}
