# Security Policy — DWOrigins Super

## Reporting a Vulnerability

If you discover a security vulnerability, memory-safety defect, or unintended behavior in **DWOrigins Super**, please report it privately rather than opening a public issue:

- **Owner:** Timotius
- **Repository Security Advisory:** Use GitHub Security Advisories on `aldoroku76-netizen/DW-Origins-EasyMode`

Please include reproduction steps, affected version (`v1.0.0`), and diagnostic log excerpts (with personal machine identifiers redacted).

---

## Windows SmartScreen & Antivirus Notice

**DWOrigins Super** operates strictly locally using documented Windows Win32 debugging and virtual memory APIs (`OpenProcess`, `VirtualAllocEx`, `VirtualProtectEx`, `WriteProcessMemory`, `FlushInstructionCache`) against single-player offline `DWORIGINS.exe` sessions, requiring UAC Administrator elevation (`SeDebugPrivilege`).

Because binary code-cave injection and unsigned executables exhibit heuristic traits flagged by **Windows Defender** or **SmartScreen**, unsigned community builds may trigger false-positive warnings. Always inspect the source code yourself or verify official release binaries before execution.

---

## Verifying Binary Integrity (SHA-256)

Every official release publishes a `SHA256SUMS.txt` manifest. Verify your download in PowerShell before running:

```powershell
Get-FileHash .\DWOrigins-Super-v1.0.0-win64-portable.zip -Algorithm SHA256
Get-Content .\SHA256SUMS.txt
```

Confirm the printed hash matches `SHA256SUMS.txt` verbatim. Also verify embedded Windows PE details (**Properties -> Details**) show:
- **Company:** `Timotius`
- **Product Name:** `DWOrigins Super`
- **Copyright:** `Copyright (c) 2026 Timotius. All Rights Reserved.`

---
*DWOrigins Super — Engineered & Created by **Timotius**. Copyright © 2026 Timotius. All Rights Reserved.*
