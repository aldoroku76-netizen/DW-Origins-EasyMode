# Changelog

All notable changes to **DWOrigins Super** are documented in this file.

## [1.0.0] — 2026-12-02

### Added
- **100% Standalone Curated Engine (`curated_catalog.rs`):** Embedded all 22 x86-64 Auto Assembler hooks and 8 live memory value editors directly inside the compiled executable with zero external `.CT` file dependencies.
- **Combat & God Mode Module:** Infinite Health / Musou / Battle Qi (`ON`/`OFF` per-vital controls + one-shot `VITALS_PROBE` offset verification), Awakening Invincibility, Companion Infinite Musou, One-Hit Shield Break, and Custom Attack & Defense live float overrides.
- **Items & Cooldowns Module:** Combined atomic **Unlimited Horse Stamina & Rush/Dash** dual-hook toggle (instant dash refill + dual sprint drain removal), Infinite Meat Buns, Infinite Portable Items, No Tactics Cooldown, and Infinite Companion Switch.
- **Grinding & Economy Module:** Segmented Kill Multiplier (`5x` / `10x` / `32x`), Proficiency Multiplier (`32x` / `1024x`), and Live Currency Dashboard (Coins, Battle Merits, Pyroxene, Old Coins with `+10K` / `Max` presets and freeze locks).
- **Duel Module:** Instant Win Duel and Freeze Duel Timer.
- **Native x86-64 Auto Assembler (`re_engine`):** `iced-x86` assembler backend with RIP-relative relocation fixups, `±2 GB` near-memory code cave allocation (`E9 rel32`), cross-version RVA-to-AOB adaptation, RW PE-header flag cave redirection (`__dwo_pe_flags`), two-phase atomic commit/rollback, RAII + panic cleanup hooks, and `Ctrl+Shift+R` Emergency Restore All.
- **Windows PE & IP Provenance:** UAC `requireAdministrator` + Common Controls v6 manifest, full PE `VERSIONINFO` (`CompanyName: Timotius`), immutable `.rdata` binary signature (`DWORIGINS_SUPER_IP_SIGNATURE`), session audit log watermarks, custom vector brand emblem (`assets/brand-emblem.svg`), geometric icon suite, and About & License modal.

---
*DWOrigins Super — Engineered & Created by **Timotius**. Copyright © 2026 Timotius. All Rights Reserved.*
