# DWOrigins Super — Technical System Architecture

> Exclusive Proprietary Software — Engineered & Created by **Timotius**.

---

## 1. Standalone Subsystem Architecture

**DWOrigins Super** compiles its entire curated hook catalog, x86-64 Auto Assembler, AOB pattern matcher, transaction manager, and diagnostic telemetry directly into a single standalone Windows executable:

```text
+-----------------------------------------------------------------------+
|  Frontend Layer (React 19 + TypeScript + Zustand + Tailwind CSS v4)   |
|  - Titlebar (DWOrigins Super · by Timotius)                           |
|  - Top Command Header (DWORIGINS.exe Status, Active Count, Restore)   |
|  - EssentialsView (Combat, Items & Stamina Bundle, Economy, Duel)     |
|  - ScriptInspectorDrawer (Disassembly + Isometric Memory Hook Rig)    |
|  - TelemetryDrawer (36px Compact Bar / Audit & Caves Inspector)       |
|  - AboutLicenseModal (Embedded Signature + Full License Viewer)       |
+-----------------------------------+-----------------------------------+
                                    | Tauri v2 IPC
+-----------------------------------v-----------------------------------+
|  Rust Core Engine (src-tauri/src/)                                    |
|  - branding.rs         : Non-stripped .rdata IP signature + SHA-256   |
|  - process.rs          : Poller, SeDebugPrivilege, alloc_near (+-2GB) |
|  - curated_catalog.rs  : Self-contained 30-entry compiled catalog     |
|  - curated_hooks.rs    : RVA->AOB fallback & __dwo_pe_flags rewrite    |
|  - aa_engine.rs        : Multi-pass iced-x86 x64 Auto Assembler       |
|  - transaction.rs      : Atomic single/bundle commit, LIFO rollback   |
|  - memory_rw.rs        : Pointer chain resolution & 50ms freeze loop  |
+-----------------------------------------------------------------------+
```

---

## 2. Native x86-64 Memory Engine Internals

### A. Cross-Version AOB Adaptation (`curated_hooks.rs`)
Scripts originally targeting specific static RVAs pass through `prepare_script_for_target`:
1. If all static `assert(...)` checks match the attached `DWORIGINS.exe`, the original offsets execute directly.
2. On mismatch, `adapt_curated_script` scans executable memory with wildcarded AOB signatures (`??`), reads actual surrounding instruction bytes, adjusts shifted `xmm` registers or struct displacements (`cur_off`, `add_off`, `max_off`, `timer_off`), and re-anchors `rel8`/`rel32` targets.
3. For **Unlimited Horse Stamina & Rush/Dash**, module `38784` locks mount dash charge replenishment while dual-site hook `45974` neutralizes both sprint decay instructions (`[rsi+0x290]` via near-cave jump and `[rsi+0x28C]` via `NOP` alignment).

### B. Read-Write Flag Redirection (`__dwo_pe_flags`)
Legacy trainer logic for **Infinite Health / Musou / Battle Qi** (`45903` + sub-locks `38766`–`38768`) toggled flags directly against read-only PE header offsets (`DWORIGINS.exe+28/+29/+2A`), causing `STATUS_ACCESS_VIOLATION` on standard protected images.

`ensure_pe_flags_cave` reserves a zero-initialized `0x1000`-byte RW near-cave (`__dwo_pe_flags`) within `±2 GB` of the module base:
- `__dwo_pe_flags + 0x00`: Health exclude byte (`0x00` = locked ON by default)
- `__dwo_pe_flags + 0x01`: Musou exclude byte (`0x00` = locked ON by default)
- `__dwo_pe_flags + 0x02`: Battle Qi exclude byte (`0x00` = locked ON by default)
- `__dwo_pe_flags + 0x08`: 8-byte `rcx` struct capture slot instrumented via `mov [__dwo_pe_flags+08],rcx` for one-shot `VITALS_PROBE` offset verification (`+0x34/+0x38`, `+0x40/+0x44`, `+0x6C/+0x70`).

### C. Two-Phase Atomic Transactions & Cleanup (`transaction.rs`)
- **Single Script Commit:** Resolves AOBs, verifies all `assert` guards, assembles every block to completion with fixed-point multi-pass `iced-x86` branch stabilization, snapshots target bytes, writes caves before hook `E9` jumps, calls `FlushInstructionCache`, and reverts all written hooks + frees caves in reverse order on any fault.
- **Bundle Commit (`activate_bundle_with_backend`):** Commits paired modules sequentially and invokes `rollback_bundle_ids` in reverse order (`ATOMIC_BUNDLE_ROLLBACK`) if any subsequent module fails.
- **Process Exit & Panic Safety:** `EngineCleanupGuard` drop implementation, a custom Rust `std::panic::set_hook`, `RunEvent::Exit`, and **`Ctrl+Shift+R`** all invoke `emergency_restore_all()`.

---

## 3. Executable Provenance & Verification

- **Manifest (`app.manifest`):** Embeds `requireAdministrator`, `Microsoft.Windows.Common-Controls` `6.0.0.0`, and `PerMonitorV2` DPI awareness.
- **PE `VERSIONINFO` (`build.rs` + `Cargo.toml`):** Embeds UTF-8 (`code_page 65001`) `CompanyName`, `FileDescription`, `ProductName`, `LegalCopyright`, `LegalTrademarks`, `OriginalFilename`, and `Comments`.
- **Immutable `.rdata` Signature (`branding.rs`):** Retains `DWORIGINS_SUPER_IP_SIGNATURE::CREATED_BY_TIMOTIUS::COPYRIGHT_2026_TIMOTIUS::ALL_RIGHTS_RESERVED` via `#[used] #[no_mangle]` and exposes its runtime SHA-256 digest via `get_app_ownership_meta`.
- **Session Audit Stamp:** Writes an ownership JSON record on initialization to `./logs/launcher-audit.jsonl`.

---
*DWOrigins Super — Engineered & Created by **Timotius**. Copyright © 2026 Timotius. All Rights Reserved.*
