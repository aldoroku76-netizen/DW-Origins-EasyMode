// DWOrigins Super — Created by Timotius | Copyright (c) 2026 Timotius. All Rights Reserved.

#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod branding;
mod commands;
mod re_engine;

use commands::AppState;
use once_cell::sync::OnceCell;
use parking_lot::RwLock;
use re_engine::aa_engine::SymbolRegistry;
use re_engine::memory_rw::{tick_frozen_entries, FreezeManager};
use re_engine::process::{AttachState, ProcessManager};
use re_engine::transaction::{EngineCleanupGuard, TransactionManager};
use std::fs::OpenOptions;
use std::path::PathBuf;
use std::sync::{Arc, Weak};
use std::time::Duration;
use tauri::{Emitter, RunEvent};
use tracing_subscriber::layer::SubscriberExt;
use tracing_subscriber::util::SubscriberInitExt;

static PANIC_CLEANUP_TX: OnceCell<Weak<TransactionManager>> = OnceCell::new();

fn init_tracing(log_dir: &PathBuf) {
    let _ = std::fs::create_dir_all(log_dir);
    let log_file = log_dir.join("engine-trace.jsonl");
    if let Ok(file) = OpenOptions::new().create(true).append(true).open(log_file) {
        let json_layer = tracing_subscriber::fmt::layer()
            .json()
            .with_writer(std::sync::Mutex::new(file));
        let _ = tracing_subscriber::registry().with(json_layer).try_init();
    }
}

fn main() {
    let base_dir = std::env::current_dir().unwrap_or_else(|_| PathBuf::from("."));
    let log_dir = base_dir.join("logs");
    init_tracing(&log_dir);

    let _ = std::hint::black_box(&branding::DWORIGINS_SUPER_IP_SIGNATURE);
    let audit_log_path = log_dir.join("launcher-audit.jsonl");
    branding::write_audit_session_watermark(&audit_log_path);

    let proc_mgr = ProcessManager::new();
    let symbols = SymbolRegistry::new();
    let freeze_mgr = FreezeManager::new();
    let tx_mgr = TransactionManager::new(
        proc_mgr.clone(),
        symbols.clone(),
        freeze_mgr.clone(),
        audit_log_path,
    );

    let _ = PANIC_CLEANUP_TX.set(Arc::downgrade(&tx_mgr));

    // Install panic hook to guarantee patch restoration and cave release on unexpected panic
    let prev_hook = std::panic::take_hook();
    std::panic::set_hook(Box::new(move |info| {
        if let Some(weak_tx) = PANIC_CLEANUP_TX.get() {
            if let Some(tx) = weak_tx.upgrade() {
                let _ = tx.emergency_restore_all();
            }
        }
        prev_hook(info);
    }));

    let _cleanup_guard = EngineCleanupGuard {
        tx_mgr: tx_mgr.clone(),
    };

    let embedded_catalog = re_engine::curated_catalog::build_embedded_catalog();
    let state = Arc::new(AppState {
        table: RwLock::new(Some(embedded_catalog)),
        proc: proc_mgr.clone(),
        symbols: symbols.clone(),
        freeze_mgr: freeze_mgr.clone(),
        tx_mgr: tx_mgr.clone(),
    });

    let app = tauri::Builder::default()
        .manage(state.clone())
        .setup(move |app| {
            let handle_for_audit = app.handle().clone();
            tx_mgr.set_event_sink(Arc::new(move |evt| {
                let _ = handle_for_audit.emit("audit-log", evt);
            }));

            // Background process watcher (non-blocking 1s interval)
            let proc_watch = proc_mgr.clone();
            let tx_watch = tx_mgr.clone();
            let app_handle = app.handle().clone();
            tauri::async_runtime::spawn(async move {
                let mut last_err_logged: Option<String> = None;
                loop {
                    let (prev, next) = proc_watch.poll();
                    let st = proc_watch.status();
                    if prev != AttachState::Attached && next == AttachState::Attached {
                        last_err_logged = None;
                        tx_watch.emit_audit(re_engine::transaction::AuditLogEvent {
                            timestamp: chrono::Utc::now().to_rfc3339(),
                            level: "INFO".to_string(),
                            action: "PROCESS_ATTACHED".to_string(),
                            entry_id: None,
                            description: Some(st.process_name.clone()),
                            resolved_addr: Some(format!("0x{:X}", st.base_address)),
                            cave_addr: None,
                            status: "READY".to_string(),
                            detail: format!(
                                "Attached PID {:?}, Base 0x{:X}, Size 0x{:X}, Admin={}, SeDebug={}",
                                st.pid.unwrap_or(0),
                                st.base_address,
                                st.module_size,
                                st.is_elevated,
                                st.debug_privilege
                            ),
                        });
                    } else if let Some(ref err_msg) = st.last_error {
                        if last_err_logged.as_ref() != Some(err_msg) {
                            last_err_logged = Some(err_msg.clone());
                            tx_watch.emit_audit(re_engine::transaction::AuditLogEvent {
                                timestamp: chrono::Utc::now().to_rfc3339(),
                                level: "ERROR".to_string(),
                                action: "PROCESS_ERROR".to_string(),
                                entry_id: None,
                                description: Some(st.process_name.clone()),
                                resolved_addr: None,
                                cave_addr: None,
                                status: "FAILED".to_string(),
                                detail: err_msg.clone(),
                            });
                        }
                    }
                    if prev == AttachState::Attached && next != AttachState::Attached {
                        tx_watch.on_process_detach();
                    }
                    let _ = app_handle.emit("process-status", st);
                    tokio::time::sleep(Duration::from_millis(900)).await;
                }
            });

            // Background value freeze ticker (50ms interval)
            let proc_freeze = proc_mgr.clone();
            let sym_freeze = symbols.clone();
            let mgr_freeze = freeze_mgr.clone();
            tauri::async_runtime::spawn(async move {
                loop {
                    tick_frozen_entries(&proc_freeze, &sym_freeze, &mgr_freeze);
                    tokio::time::sleep(Duration::from_millis(50)).await;
                }
            });

            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            commands::load_embedded_catalog,
            commands::get_process_status,
            commands::attach_process,
            commands::toggle_script,
            commands::toggle_script_bundle,
            commands::inspect_script,
            commands::read_entry_values,
            commands::write_entry_value,
            commands::set_entry_freeze,
            commands::get_active_caves_and_symbols,
            commands::get_audit_logs,
            commands::emergency_restore_all,
            commands::get_app_ownership_meta
        ])
        .build(tauri::generate_context!())
        .expect("error while building tauri application");

    let tx_on_exit = state.tx_mgr.clone();
    app.run(move |_app_handle, event| {
        if matches!(event, RunEvent::ExitRequested { .. } | RunEvent::Exit) {
            let _ = tx_on_exit.emergency_restore_all();
        }
    });
}
