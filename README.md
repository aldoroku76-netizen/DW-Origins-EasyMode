<div align="center">

<img src="assets/brand-emblem.svg" width="84" alt="DWOrigins Super Emblem" />

# DWOrigins Super

**Standalone x64 Memory Patching Engine & Real-Time Tactical Client for *Dynasty Warriors: Origins***

![Created by Timotius](https://img.shields.io/badge/Created%20by-Timotius-E11D48?style=for-the-badge)
![Version v1.0.0](https://img.shields.io/badge/Version-v1.0.0-1D2532?style=for-the-badge)
![Rust + Tauri v2](https://img.shields.io/badge/Engine-Rust%20%2B%20Tauri%20v2-D97706?style=for-the-badge)
![Windows x64](https://img.shields.io/badge/Platform-Windows%20x64-10141C?style=for-the-badge)
![Proprietary License](https://img.shields.io/badge/License-Proprietary-161C26?style=for-the-badge)

**[Download Latest Release (v1.0.0)](https://github.com/aldoroku76-netizen/DW-Origins-EasyMode/releases/latest)**

</div>

---

## Overview

**DWOrigins Super** is a zero-dependency, UAC-elevated (`SeDebugPrivilege`) desktop memory instrumentation workbench targeting `DWORIGINS.exe` on Windows x64. All curated hooks, pattern scanners, and live pointer schemas are compiled directly into the executable—requiring no external scripts, tables, or runtime configuration files.

Unlike brittle static-offset trainers that break immediately after minor game hotfixes, the Rust backend combines wildcarded AOB signature scanning, multi-pass `iced-x86` assembly with RIP-relative relocation, `±2 GB` near-memory code cave allocation, and two-phase transactional rollback so target memory remains consistent at all times.

---

## Feature Matrix

| Module | Feature | Implementation Details |
| :--- | :--- | :--- |
| **Combat & God Mode** | **Infinite Health / Musou / Battle Qi** | RW cave flag routing (`__dwo_pe_flags`) with individual `Health`, `Musou`, and `Battle Qi` locks + live combat `VITALS_PROBE` telemetry |
| **Combat & God Mode** | **Awakening Invincibility** | Relocates `jna` control flow across Rage / Awakening checks to eliminate damage interruption |
| **Combat & God Mode** | **Companion Infinite Musou** | Synchronizes accompanying officer Musou capacity and current reserve |
| **Combat & God Mode** | **One-Hit Shield Break** | Overrides fortitude break scaling during white-glint stagger windows |
| **Combat & God Mode** | **Custom Attack & Defense** | Three-site coordinated hook exporting `atk` symbols for live Float editing of Player & Companion stats |
| **Items & Cooldowns** | **Unlimited Horse Stamina & Rush/Dash** | Atomic dual-module bundle (`38784` + dual-site `45974`) refilling mount dash charges and neutralizing both sprint decay timers |
| **Items & Cooldowns** | **Infinite Meat Buns** | Prevents healing bun stack decrement on consumption |
| **Items & Cooldowns** | **Infinite Portable Items** | Preserves equipped battle consumable charges during engagements |
| **Items & Cooldowns** | **No Tactics Cooldown** | Clears Battle Arts and squad tactics recharge timers immediately |
| **Items & Cooldowns** | **Infinite Companion Switch** | Removes duration countdown while controlling companion officers |
| **Grinding & Economy** | **Kill Multiplier (`5x` / `10x` / `32x`)** | Exclusive segmented KO scaling across combat encounters |
| **Grinding & Economy** | **Proficiency Multiplier (`32x` / `1024x`)** | Accelerated weapon proficiency rank XP gain |
| **Grinding & Economy** | **Live Currency Dashboard** | Pointer hook exporting `qbd` offsets for live editing, freeze locks, `+10K`, and `Max` presets across Coins, Battle Merits, Pyroxene, and Old Coins |
| **Duel** | **Instant Win Duel** | Forces maximum duel advantage gauge for immediate victory |
| **Duel** | **Freeze Duel Timer** | Locks elapsed duel clock at zero |

---

## System Architecture

DWOrigins Super enforces strict separation between its **React / TypeScript presentation layer** and its **elevated Rust Win32 core (`re_engine`)**.

```mermaid
flowchart TD
    UI["Frontend Client (React 19 + TypeScript + Zustand)"] -->|"Tauri v2 IPC Commands"| CMD["Command Router (commands.rs)"]
    CMD --> CAT["Embedded Curated Catalog (curated_catalog.rs)"]
    CMD --> TX["Transaction Manager (transaction.rs)"]
    CMD --> RW["Live Pointer & Freeze Loop (memory_rw.rs)"]
    TX -->|"AOB Adaptation & RW Flag Redirection"| HOOKS["Hook Adapter (curated_hooks.rs)"]
    HOOKS --> AA["x86-64 Auto Assembler (aa_engine.rs + iced-x86)"]
    AA -->|"VirtualAllocEx / WriteProcessMemory / FlushInstructionCache"| PROC["DWORIGINS.exe (x64 Process Memory)"]
    TX -->|"Structured Events"| AUDIT["Audit Stream & launcher-audit.jsonl"]
```

### 1. Dynamic AOB Signature Scanning & Pre-Patch Integrity Verification (`assert`)
Every script pass executes `assert` verification before touching target pages. If a static RVA fails on a newer `DWORIGINS.exe` build, `curated_hooks.rs` transparently resolves the true injection site across executable sections via wildcarded byte signatures (`??`) and re-encodes relative displacements automatically:

```mermaid
flowchart LR
    REQ["Activation Request"] --> TRY_RVA["Verify Static RVA + assert(bytes)"]
    TRY_RVA -->|"Match"| ASSEMBLE["Proceed to Code Cave Assembly"]
    TRY_RVA -->|"Mismatch (Game Updated)"| AOB["Scan DWORIGINS.exe via Wildcard AOB"]
    AOB -->|"Unique Match Found"| RELOC["Rewrite Target Address & Adapt Operands"]
    RELOC --> ASSERT2["Re-Verify assert(actual_bytes)"]
    ASSERT2 --> ASSEMBLE
    AOB -->|"0 Matches"| ABORT["Abort Cleanly with Diagnostic Event"]
```

### 2. x86-64 ±2 GB Near-Memory Code Cave Allocator
On x86-64, a 5-byte relative jump (`E9 rel32`) reaches at most `±2 GB` from the hook site. `ProcessManager::alloc_near` queries virtual memory regions outward from the module base using `VirtualQueryEx` and reserves `MEM_COMMIT | MEM_RESERVE` `PAGE_EXECUTE_READWRITE` pages strictly within signed 32-bit reach, padding remaining original instruction bytes with `NOP` (`0x90`):

```mermaid
flowchart TD
    HOOK["Hook Site (.text) — 5B E9 rel32 + NOP Alignment"] -->|"Signed rel32 within +-2 GB"| CAVE["Allocated Near-Cave (RWX Trampoline)"]
    CAVE -->|"mov [__dwo_pe_flags+08], rcx"| RWDATA["Zero-Initialized RW Data Cave (__dwo_pe_flags)"]
    CAVE -->|"Execute Patched Logic + Stolen Bytes"| RETURN["JMP return (Hook Site + Instruction Length)"]
```

### 3. Two-Phase Atomic Commit & LIFO Rollback Engine
Multi-hook scripts and dual-module bundles (*Unlimited Horse Stamina & Rush/Dash*) never commit partially. Original bytes are snapshotted beforehand, caves are written before hook sites, and any write or assembly error triggers deterministic **LIFO reverse rollback** alongside an RAII drop guard, Rust panic hook, and manual `Ctrl+Shift+R` **Emergency Restore All**:

```mermaid
sequenceDiagram
    participant UI as Launcher UI
    participant TX as TransactionManager
    participant MEM as DWORIGINS.exe (Win32)
    UI->>TX: toggle_script_bundle(["38784", "45974"])
    TX->>TX: Compile All Hooks + Verify Asserts
    TX->>MEM: Alloc Caves & Snapshot Original Bytes
    TX->>MEM: Write Hook #1 (38784)
    alt Hook #2 Fails
        TX->>MEM: LIFO Restore Hook #1 Original Bytes
        TX->>MEM: VirtualFreeEx All Allocated Caves
        TX-->>UI: ATOMIC_BUNDLE_ROLLBACK + Error
    else All Hooks Committed
        TX->>MEM: FlushInstructionCache
        TX-->>UI: ACTIVE (2 Modules Committed)
    end
```

For full module-by-module engineering details, see **[docs/ARCHITECTURE.md](./docs/ARCHITECTURE.md)**.

---

## How to Use

1. **Download & Verify:** Download `DWOrigins-Super-v1.0.0-win64-portable.zip` (or setup installer) from the **[Releases](https://github.com/aldoroku76-netizen/DW-Origins-EasyMode/releases/latest)** page and verify its checksum against `SHA256SUMS.txt`:
   ```powershell
   Get-FileHash .\DWOrigins-Super-v1.0.0-win64-portable.zip -Algorithm SHA256
   ```
2. **Run as Administrator:** Extract the archive and launch `DWOrigins Super.exe`. Approve the Windows UAC elevation prompt so the process acquires `SeDebugPrivilege`.
3. **Attach to Target:** Launch *Dynasty Warriors: Origins* (`DWORIGINS.exe`). The telemetry bar in the top command header automatically transitions from `Waiting for DWORIGINS.exe` to `Attached` with live PID and base address.
4. **Activate & Restore:** Toggle any module across *Combat & God Mode*, *Items & Cooldowns*, *Grinding & Economy*, or *Duel*. Press **`Ctrl+Shift+R`** (or click **Emergency Restore All**) at any time to revert every patch and free all memory caves immediately.

> **Windows SmartScreen & Antivirus Note:** Because **DWOrigins Super** performs external Win32 virtual memory allocation and code patching without a commercial EV Authenticode certificate, Windows Defender or SmartScreen may raise heuristic alerts on unsigned builds. Inspect the source code directly or verify `SHA256SUMS.txt` before execution.

---

## Build from Source

### Prerequisites
- **Windows 10 / 11 (x64)**
- **Rust Toolchain (stable `x86_64-pc-windows-msvc`)**
- **MSVC Build Tools / Windows 10–11 SDK** (or `clang-cl` + `lld-link` + `llvm-rc`)
- **Node.js 20+** and **npm**

### Commands
```powershell
# 1. Install frontend dependencies
npm install

# 2. Run standalone Rust engine & compiler tests
cd src-tauri
$env:DWO_NO_UAC_MANIFEST = "1"
cargo test
Remove-Item Env:DWO_NO_UAC_MANIFEST -ErrorAction SilentlyContinue
cd ..

# 3. Build optimized Windows release binary & installer
npm run tauri build
```

---

## Intellectual Property & License

**DWOrigins Super** is proprietary software created and owned exclusively by **Timotius** (`Copyright (c) 2026 Timotius. All Rights Reserved.`).

- Full license terms: **[LICENSE](./LICENSE)** (**Proprietary — All Rights Reserved**)
- Third-party dependency attribution: **[NOTICE](./NOTICE)**
- Security & verification guidance: **[SECURITY.md](./SECURITY.md)**

Unauthorized redistribution, commercial exploitation, debranding, or removal of copyright notices, Windows PE metadata, or embedded binary signatures without written consent from Timotius is strictly prohibited.

> **Disclaimer:** Designed strictly for offline, single-player game research and memory instrumentation testing. Never use memory modification tooling in online or competitive environments.

---
*DWOrigins Super — Engineered & Created by **Timotius**. Copyright © 2026 Timotius. All Rights Reserved.*
