// DWOrigins Super — Created by Timotius | Copyright (c) 2026 Timotius. All Rights Reserved.

use crate::re_engine::aa_engine::{
    eval_address_expr, expand_defines, parse_aob_pattern, parse_hex_byte_list,
    parse_script_sections, MemoryBackend,
};
use crate::re_engine::{EngineError, EngineResult};
use std::collections::HashMap;

pub const PE_FLAGS_SYMBOL: &str = "__dwo_pe_flags";
pub const PE_FLAGS_PROBE_RCX_OFFSET: u64 = 0x08;

/// Redirect writes/reads against the read-only PE header (`DWORIGINS.exe+28/29/2A`)
/// used by God Mode (`45903`) and its sub-toggles (`38766`, `38767`, `38768`)
/// into a dedicated RW data cave (`__dwo_pe_flags`) so Windows never throws STATUS_ACCESS_VIOLATION.
pub fn redirect_pe_header_flags(script: &str) -> (String, bool) {
    let mut out = script.to_string();
    let mut changed = false;
    let replacements = [
        ("\"DWORIGINS.exe\"+0x2A", "__dwo_pe_flags+02"),
        ("\"DWORIGINS.exe\"+0x29", "__dwo_pe_flags+01"),
        ("\"DWORIGINS.exe\"+0x28", "__dwo_pe_flags+00"),
        ("DWORIGINS.exe+0x2A", "__dwo_pe_flags+02"),
        ("DWORIGINS.exe+0x29", "__dwo_pe_flags+01"),
        ("DWORIGINS.exe+0x28", "__dwo_pe_flags+00"),
        ("\"DWORIGINS.exe\"+2A", "__dwo_pe_flags+02"),
        ("\"DWORIGINS.exe\"+29", "__dwo_pe_flags+01"),
        ("\"DWORIGINS.exe\"+28", "__dwo_pe_flags+00"),
        ("DWORIGINS.exe+2A", "__dwo_pe_flags+02"),
        ("DWORIGINS.exe+29", "__dwo_pe_flags+01"),
        ("DWORIGINS.exe+28", "__dwo_pe_flags+00"),
    ];
    for (pat, rep) in replacements {
        let next = replace_ignore_ascii_case(&out, pat, rep);
        if next != out {
            out = next;
            changed = true;
        }
    }
    (out, changed)
}

fn replace_ignore_ascii_case(haystack: &str, needle: &str, replacement: &str) -> String {
    let h_lower = haystack.to_ascii_lowercase();
    let n_lower = needle.to_ascii_lowercase();
    if !h_lower.contains(&n_lower) {
        return haystack.to_string();
    }
    let mut out = String::with_capacity(haystack.len());
    let mut idx = 0usize;
    while let Some(pos) = h_lower[idx..].find(&n_lower) {
        out.push_str(&haystack[idx..idx + pos]);
        out.push_str(replacement);
        idx += pos + needle.len();
    }
    out.push_str(&haystack[idx..]);
    out
}

fn inject_45903_vitals_probe(script: &str) -> String {
    if script.contains("__dwo_pe_flags+08") {
        return script.to_string();
    }
    let mut out = String::with_capacity(script.len() + 48);
    let mut injected = false;
    for line in script.lines() {
        out.push_str(line);
        out.push('\n');
        if !injected && line.trim().eq_ignore_ascii_case("push rax") {
            out.push_str("  mov [__dwo_pe_flags+08],rcx\n");
            injected = true;
        }
    }
    out
}

fn format_hex_bytes(bytes: &[u8]) -> String {
    bytes
        .iter()
        .map(|b| format!("{b:02X}"))
        .collect::<Vec<_>>()
        .join(" ")
}

fn scan_with_offset<B: MemoryBackend>(
    backend: &B,
    aob_pat: &str,
    inject_offset: usize,
) -> EngineResult<u64> {
    let pat = parse_aob_pattern(aob_pat)?;
    let match_addr = backend.scan_aob("DWORIGINS.exe", &pat)?;
    Ok(match_addr + inject_offset as u64)
}

/// Checks whether ALL `assert(...)` and `aobscanmodule(...)` checks in a script already pass as-is.
fn original_script_matches_target<B: MemoryBackend>(
    script: &str,
    backend: &B,
    symbols: &HashMap<String, u64>,
) -> bool {
    let Ok(base) = backend.module_base("DWORIGINS.exe") else {
        return false;
    };
    let Ok(sections) = parse_script_sections(script) else {
        return false;
    };

    let mut defines = HashMap::new();
    for (k, v) in &sections.global_defines {
        defines.insert(k.clone(), v.clone());
    }
    for (k, v) in &sections.enable.local_defines {
        defines.insert(k.clone(), v.clone());
    }

    let mut syms = symbols.clone();
    for aob in &sections.enable.aobs {
        let pat_str = expand_defines(&aob.pattern, &defines);
        let Ok(pat) = parse_aob_pattern(&pat_str) else {
            return false;
        };
        let Ok(addr) = backend.scan_aob(&aob.module, &pat) else {
            return false;
        };
        syms.insert(aob.symbol.clone(), addr);
    }

    for req in &sections.enable.asserts {
        let addr_str = expand_defines(&req.addr_expr, &defines);
        let bytes_str = expand_defines(&req.expected_hex, &defines);
        let Some(addr) = eval_address_expr(&addr_str, base, &syms) else {
            return false;
        };
        let Ok(expected) = parse_hex_byte_list(&bytes_str) else {
            return false;
        };
        let Ok(actual) = backend.read_bytes(addr, expected.len()) else {
            return false;
        };
        if actual != expected {
            return false;
        }
    }

    true
}

/// Adapts a script dynamically for newer `DWORIGINS.exe` builds when static RVAs or older AOBs fail.
/// Also redirects PE-header flags (`DWORIGINS.exe+28/29/2A`) into the RW `__dwo_pe_flags` cave.
pub fn prepare_script_for_target<B: MemoryBackend>(
    entry_id: &str,
    raw_script: &str,
    backend: &B,
    symbols: &HashMap<String, u64>,
) -> EngineResult<(String, Option<String>)> {
    let (script_pe_safe, pe_redirected) = redirect_pe_header_flags(raw_script);
    let mut note = if pe_redirected {
        Some("Redirected PE-header flags (+28/29/2A) to RW cave __dwo_pe_flags".to_string())
    } else {
        None
    };

    if backend.is_dry_run() || original_script_matches_target(&script_pe_safe, backend, symbols) {
        if entry_id == "45903" && !backend.is_dry_run() {
            let instrumented = inject_45903_vitals_probe(&script_pe_safe);
            return Ok((instrumented, note));
        }
        return Ok((script_pe_safe, note));
    }

    // Curated cross-version AOB adaptation for popular trainer scripts (e.g. Jan 2026 DWORIGINS.exe)
    if let Some(adapted) = adapt_curated_script(entry_id, backend)? {
        let fallback_note = format!(
            "Auto-adapted entry #{entry_id} via cross-version AOB scanner{}",
            if pe_redirected {
                " + PE-flag RW redirection"
            } else {
                ""
            }
        );
        return Ok((adapted, Some(fallback_note)));
    }

    // Generic fallback: extract AOB from `{ // ORIGINAL CODE - INJECTION POINT: ... }` block
    if let Some(generic_adapted) = try_generic_original_code_fallback(&script_pe_safe, backend)? {
        note = Some(format!(
            "Static RVA mismatched; auto-located via ORIGINAL CODE AOB fallback"
        ));
        return Ok((generic_adapted, note));
    }

    Ok((script_pe_safe, note))
}

fn adapt_curated_script<B: MemoryBackend>(
    entry_id: &str,
    backend: &B,
) -> EngineResult<Option<String>> {
    let adapted = match entry_id {
        "45903" => {
            let addr = scan_with_offset(
                backend,
                "48 8B 40 10 48 85 C0 74 32 81 78 30 ?? 02 00 00 76 19 48 8B 40 28 F3 0F 10 80 ?? 12 00 00 F3 0F 59 41 34 0F 2F 41 38",
                22,
            )?;
            let orig = backend.read_bytes(addr, 8)?;
            let orig_hex = format_hex_bytes(&orig);
            Some(format!(
                r#"define(address,0x{addr:X})
define(bytes,{orig_hex})

[ENABLE]
assert(address,bytes)
alloc(newmem,$1000,address)
label(code)
label(code1)
label(code2)
label(code3)
label(return)

newmem:
  push rax
  mov [__dwo_pe_flags+08],rcx
  cmp byte ptr[__dwo_pe_flags+00],01
  je code1
  mov eax,[rcx+34]
  mov [rcx+38],eax
code1:
  cmp byte ptr[__dwo_pe_flags+01],01
  je code2
  mov eax,[rcx+40]
  mov [rcx+44],eax
code2:
  cmp byte ptr[__dwo_pe_flags+02],01
  je code3
  mov eax,[rcx+6C]
  mov [rcx+70],eax
code3:
  pop rax
code:
  db {orig_hex}
  jmp return

address:
  jmp newmem
  nop 3
return:

[DISABLE]
address:
  db bytes
dealloc(newmem)
"#
            ))
        }
        "46029" => {
            let addr = scan_with_offset(
                backend,
                "F6 40 18 10 76 1B 4D 85 ED 74 0C 49 8B 45 68",
                0,
            )?;
            let orig = backend.read_bytes(addr, 6)?;
            let orig_hex = format_hex_bytes(&orig);
            let rel8 = orig[5] as i8;
            let jna_target = addr.wrapping_add_signed(6 + rel8 as i64);
            Some(format!(
                r#"define(address,0x{addr:X})
define(bytes,{orig_hex})

[ENABLE]
assert(address,bytes)
alloc(newmem,$1000,address)
label(code)
label(return)

newmem:
  push rbx
  mov rbx,[rax+10]
  cmp word ptr[rbx+34],08F2
  pop rbx
  jne code
  test byte ptr [rax+18],10
  jmp return
code:
  test byte ptr [rax+18],10
  jna 0x{jna_target:X}
  jmp return

address:
  jmp newmem
  nop
return:

[DISABLE]
address:
  db bytes
dealloc(newmem)
"#
            ))
        }
        "46034" => {
            let addr = scan_with_offset(
                backend,
                "E8 ?? ?? ?? ?? 8B C0 0F 57 ?? F3 48 0F 2A ?? ?? ?? ?? ?? ?? ?? ?? ?? 4C 8B 47 08",
                5,
            )?;
            let orig = backend.read_bytes(addr, 5)?;
            let orig_hex = format_hex_bytes(&orig);
            Some(format!(
                r#"define(address,0x{addr:X})
define(bytes,{orig_hex})

[ENABLE]
assert(address,bytes)
alloc(newmem,$1000,address)
label(code)
label(code1)
label(return)

newmem:
  push rcx
  mov rcx,[rbx+10]
  cmp word ptr[rcx+34],08F3
  jne code1
  mov ecx,[rbx+40]
  mov [rbx+44],ecx
code1:
  pop rcx
code:
  db {orig_hex}
  jmp return

address:
  jmp newmem
return:

[DISABLE]
address:
  db bytes
dealloc(newmem)
"#
            ))
        }
        "46044" => {
            let addr = scan_with_offset(
                backend,
                "B9 8A 00 00 00 E8 ?? ?? ?? ?? F3 0F 59 F0",
                0,
            )?;
            let orig = backend.read_bytes(addr, 5)?;
            let orig_hex = format_hex_bytes(&orig);
            Some(format!(
                r#"define(address,0x{addr:X})
define(bytes,{orig_hex})

[ENABLE]
assert(address,bytes)
alloc(newmem,$1000,address)
alloc(podun,100)
registersymbol(podun)
label(code)
label(return)
podun:
  db 00 00 7A 44

newmem:
  movss xmm6,[podun]
  mov ecx,0000008A
  jmp return
code:
  mov ecx,0000008A
  jmp return

address:
  jmp newmem
return:

[DISABLE]
address:
  db bytes
dealloc(newmem)
dealloc(podun)
unregistersymbol(podun)
"#
            ))
        }
        "45909" => {
            let addr1 = scan_with_offset(backend, "F3 0F 11 ?? 1C 01 00 00 4C 8B 47 08", 0)?;
            let orig1 = backend.read_bytes(addr1, 8)?;
            let h1_xmm = if orig1[3] == 0x83 { "xmm0" } else { "xmm2" };

            let addr2 = scan_with_offset(
                backend,
                "F3 0F 11 83 18 01 00 00 E8 ?? ?? ?? ?? ?? ?? ?? ?? ?? F3 48 0F 2A ?? F3 0F 11 ?? 1C 01 00 00 4C 8B 47 08",
                0,
            )?;
            let orig2 = backend.read_bytes(addr2, 8)?;

            let addr3 = scan_with_offset(
                backend,
                "F3 0F 11 83 18 01 00 00 E8 ?? ?? ?? ?? EB 20",
                0,
            )?;
            let orig3 = backend.read_bytes(addr3, 8)?;

            let hex1 = format_hex_bytes(&orig1);
            let hex2 = format_hex_bytes(&orig2);
            let hex3 = format_hex_bytes(&orig3);

            Some(format!(
                r#"define(address,0x{addr1:X})
define(bytes,{hex1})
define(address2,0x{addr2:X})
define(bytes2,{hex2})
define(address3,0x{addr3:X})
define(bytes3,{hex3})

[ENABLE]
assert(address,bytes)
alloc(newmem,$1000,address)
alloc(atk,100)
registersymbol(atk)
label(code)
label(code4)
label(code5)
label(return)
atk:
  db 80 4F C3 47 00 9C AD 47 80 E8 97 47 00 35 82 47

newmem:
  cmp ebx,[atk+10]
  jne code4
  push eax
  mov eax,[atk+08]
  mov [rbx+0000011C],eax
  movss [atk+20],{h1_xmm}
  pop eax
  jmp return
code4:
  cmp ebx,[atk+14]
  jne code5
  push eax
  mov eax,[atk+0C]
  mov [rbx+0000011C],eax
  movss [atk+24],{h1_xmm}
  pop eax
  jmp return
code5:
code:
  movss [rbx+0000011C],{h1_xmm}
  jmp return

address:
  jmp newmem
  nop 3
return:

assert(address2,bytes2)
alloc(newmem2,$1000,address2)
label(code2)
label(return2)

newmem2:
  push eax
  mov eax,[atk+04]
  mov [rbx+00000118],eax
  mov [atk+14],ebx
  movss [atk+1C],xmm0
  pop eax
  jmp return2
code2:
  movss [rbx+00000118],xmm0
  jmp return2

address2:
  jmp newmem2
  nop 3
return2:

assert(address3,bytes3)
alloc(newmem3,$1000,address3)
label(code3)
label(return3)

newmem3:
  push eax
  mov eax,[atk]
  mov [rbx+00000118],eax
  mov [atk+10],ebx
  movss [atk+18],xmm0
  pop eax
  jmp return3
code3:
  movss [rbx+00000118],xmm0
  jmp return3

address3:
  jmp newmem3
  nop 3
return3:

[DISABLE]
address:
  db bytes
address2:
  db bytes2
address3:
  db bytes3
dealloc(newmem)
dealloc(newmem2)
dealloc(newmem3)
dealloc(atk)
unregistersymbol(atk)
"#
            ))
        }
        "45975" => {
            let addr = scan_with_offset(
                backend,
                "F3 41 0F 11 44 DE 24 73 ?? 4D 89 64 DE 20",
                0,
            )?;
            let orig = backend.read_bytes(addr, 7)?;
            let orig_hex = format_hex_bytes(&orig);
            Some(format!(
                r#"define(address,0x{addr:X})
define(bytes,{orig_hex})

[ENABLE]
assert(address,bytes)
alloc(newmem,$1000,address)
label(code)
label(return)

newmem:
  mov [r14+rbx*8+24],ebx
  jmp return
code:
  movss [r14+rbx*8+24],xmm0
  jmp return

address:
  jmp newmem
  nop 2
return:

[DISABLE]
address:
  db bytes
dealloc(newmem)
"#
            ))
        }
        "45974" => {
            // Prefer dual-timer sprint hook covering both [rsi+0x290] and [rsi+0x28C]
            let dual_pat = parse_aob_pattern(
                "0F 2F C7 76 0D F3 41 0F 5C 06 F3 0F 11 86 90 02 00 00 F3 0F 10 86 8C 02 00 00 0F 2F C7 76 11 F3 41 0F 5C 06",
            )?;
            if let Ok(match_addr) = backend.scan_aob("DWORIGINS.exe", &dual_pat) {
                let addr1 = match_addr + 5;
                let addr2 = match_addr + 31;
                let orig1 = backend.read_bytes(addr1, 5)?;
                let orig2 = backend.read_bytes(addr2, 5)?;
                let hex1 = format_hex_bytes(&orig1);
                let hex2 = format_hex_bytes(&orig2);
                Some(format!(
                    r#"define(address,0x{addr1:X})
define(bytes,{hex1})
define(address2,0x{addr2:X})
define(bytes2,{hex2})

[ENABLE]
assert(address,bytes)
assert(address2,bytes2)
alloc(newmem,$1000,address)
label(code)
label(return)

newmem:
  jmp return
code:
  subss xmm0,[r14]
  jmp return

address:
  jmp newmem
return:

address2:
  nop 5

[DISABLE]
address:
  db bytes
address2:
  db bytes2
dealloc(newmem)
"#
                ))
            } else {
                let addr = scan_with_offset(
                    backend,
                    "0F 2F C7 76 0D F3 41 0F 5C 06 F3 0F 11 86 90 02 00 00",
                    5,
                )?;
                let orig = backend.read_bytes(addr, 5)?;
                let orig_hex = format_hex_bytes(&orig);
                Some(format!(
                    r#"define(address,0x{addr:X})
define(bytes,{orig_hex})

[ENABLE]
assert(address,bytes)
alloc(newmem,$1000,address)
label(code)
label(return)

newmem:
  jmp return
code:
  subss xmm0,[r14]
  jmp return

address:
  jmp newmem
return:

[DISABLE]
address:
  db bytes
dealloc(newmem)
"#
                ))
            }
        }
        "38786" => {
            let addr = scan_with_offset(
                backend,
                "41 0F 44 C0 0F B6 C0 89 81 ?? 09 00 00 C6 81",
                7,
            )?;
            let orig = backend.read_bytes(addr, 6)?;
            let orig_hex = format_hex_bytes(&orig);
            Some(format!(
                r#"define(INJECT,0x{addr:X})
[ENABLE]
assert(INJECT,{orig_hex})
alloc(newmem,$1000,INJECT)
label(code)
label(return)

newmem:
  jmp return
code:
  db {orig_hex}
  jmp return

INJECT:
  jmp newmem
  nop
return:
registersymbol(INJECT)

[DISABLE]
INJECT:
  db {orig_hex}
unregistersymbol(INJECT)
dealloc(newmem)
"#
            ))
        }
        "38787" => {
            let addr = scan_with_offset(
                backend,
                "C7 84 BE ?? 09 00 00 FF FF FF FF",
                0,
            )?;
            let orig = backend.read_bytes(addr, 11)?;
            let orig_hex = format_hex_bytes(&orig);
            Some(format!(
                r#"define(INJECT,0x{addr:X})
[ENABLE]
assert(INJECT,{orig_hex})
alloc(newmem,$1000,INJECT)
label(code)
label(return)

newmem:
  jmp return
code:
  db {orig_hex}
  jmp return

INJECT:
  jmp newmem
  nop 6
return:
registersymbol(INJECT)

[DISABLE]
INJECT:
  db {orig_hex}
unregistersymbol(INJECT)
dealloc(newmem)
"#
            ))
        }
        "38855" => {
            let addr = scan_with_offset(
                backend,
                "48 8B 00 48 8B 08 48 85 C9 74 ?? 0F B7 89 58 04 00 00 66 3B",
                11,
            )?;
            let orig = backend.read_bytes(addr, 7)?;
            let orig_hex = format_hex_bytes(&orig);
            Some(format!(
                r#"define(INJECT,0x{addr:X})
[ENABLE]
assert(INJECT,{orig_hex})
alloc(newmem,$1000,INJECT)
alloc(qbd,100)
registersymbol(qbd)
label(code)
label(return)

newmem:
  cmp [qbd],ecx
  je code
  mov [qbd],rcx
code:
  db {orig_hex}
  jmp return

INJECT:
  jmp newmem
  nop 2
return:
registersymbol(INJECT)

[DISABLE]
INJECT:
  db {orig_hex}
unregistersymbol(INJECT)
dealloc(newmem)
dealloc(qbd)
unregistersymbol(qbd)
"#
            ))
        }
        "38814" => {
            let pat = parse_aob_pattern(
                "F3 41 0F 10 85 ?? ?? 00 00 F3 41 0F 58 85 ?? ?? 00 00 F3 41 0F 10 95 ?? ?? 00 00 0F 2F C2",
            )?;
            let match_addr = backend.scan_aob("DWORIGINS.exe", &pat)?;
            let seq = backend.read_bytes(match_addr, 28)?;
            let cur_off = u32::from_le_bytes(seq[5..9].try_into().unwrap());
            let add_off = u32::from_le_bytes(seq[14..18].try_into().unwrap());
            let max_off = u32::from_le_bytes(seq[23..27].try_into().unwrap());
            let inject_addr = match_addr + 9;
            let orig = &seq[9..18];
            let orig_hex = format_hex_bytes(orig);
            Some(format!(
                r#"define(INJECT,0x{inject_addr:X})
[ENABLE]
assert(INJECT,{orig_hex})
alloc(newmem,$1000,INJECT)
label(code)
label(return)

newmem:
  mov [r13+{max_off:08X}],3F800000
  mov [r13+{cur_off:08X}],461C3C00
code:
  addss xmm0,[r13+{add_off:08X}]
  jmp return

INJECT:
  jmp newmem
  nop 4
return:
registersymbol(INJECT)

[DISABLE]
INJECT:
  db {orig_hex}
unregistersymbol(INJECT)
dealloc(newmem)
"#
            ))
        }
        "38812" => {
            let pat = parse_aob_pattern(
                "0F 28 E0 F3 41 0F 58 B5 ?? ?? 00 00 0F 57 C9 0F 2F F4",
            )?;
            let match_addr = backend.scan_aob("DWORIGINS.exe", &pat)?;
            let seq = backend.read_bytes(match_addr, 12)?;
            let timer_off = u32::from_le_bytes(seq[8..12].try_into().unwrap());
            let inject_addr = match_addr + 3;
            let orig = &seq[3..12];
            let orig_hex = format_hex_bytes(orig);
            Some(format!(
                r#"define(INJECT,0x{inject_addr:X})
[ENABLE]
assert(INJECT,{orig_hex})
alloc(newmem,$1000,INJECT)
label(code)
label(return)

newmem:
  mov [r13+{timer_off:08X}],00000000
code:
  addss xmm6,[r13+{timer_off:08X}]
  jmp return

INJECT:
  jmp newmem
  nop 4
return:
registersymbol(INJECT)

[DISABLE]
INJECT:
  db {orig_hex}
unregistersymbol(INJECT)
dealloc(newmem)
"#
            ))
        }
        _ => None,
    };

    Ok(adapted)
}

/// Generic fallback for static-RVA scripts:
/// Parses the `{ // ORIGINAL CODE - INJECTION POINT: ... }` comment block, builds a wildcarded
/// AOB pattern starting at `// ---------- INJECTING HERE ----------` (or the preceding lines),
/// locates the matching site in `DWORIGINS.exe`, and rewrites `define(address,...)`.
pub fn try_generic_original_code_fallback<B: MemoryBackend>(
    raw_script: &str,
    backend: &B,
) -> EngineResult<Option<String>> {
    let Some(inj_marker) = raw_script.find("// ---------- INJECTING HERE ----------") else {
        return Ok(None);
    };
    let tail = &raw_script[inj_marker..];
    let mut aob_tokens: Vec<String> = Vec::new();

    for line in tail.lines().skip(1) {
        let t = line.trim();
        if t.starts_with('}') || t.starts_with("// ---------- DONE") {
            if t.starts_with('}') {
                break;
            }
            continue;
        }
        let Some((_, rest)) = t.split_once(':') else {
            continue;
        };
        let Some((hex_part, mnem_part)) = rest.split_once(" - ") else {
            continue;
        };
        let mnem_lower = mnem_part.trim().to_ascii_lowercase();
        let bytes: Vec<&str> = hex_part.split_whitespace().collect();
        if bytes.is_empty() {
            continue;
        }

        // Wildcard relative branches/calls (`E8/E9 rel32`) and RIP-relative displacements (`[DWORIGINS.exe+...]`)
        if (mnem_lower.starts_with("call ") || mnem_lower.starts_with("jmp ")) && bytes.len() == 5 {
            aob_tokens.push(bytes[0].to_string());
            aob_tokens.extend(["??", "??", "??", "??"].into_iter().map(String::from));
        } else if mnem_lower.contains("dworigins.exe+") && bytes.len() >= 6 {
            let keep = bytes.len() - 4;
            for b in &bytes[..keep] {
                aob_tokens.push((*b).to_string());
            }
            aob_tokens.extend(["??", "??", "??", "??"].into_iter().map(String::from));
        } else {
            for b in bytes {
                aob_tokens.push(b.to_string());
            }
        }

        if aob_tokens.len() >= 18 {
            break;
        }
    }

    if aob_tokens.len() < 8 {
        return Ok(None);
    }

    let pat_str = aob_tokens.join(" ");
    let pat = parse_aob_pattern(&pat_str)?;
    let Ok(resolved_addr) = backend.scan_aob("DWORIGINS.exe", &pat) else {
        return Ok(None);
    };

    // Replace first `define(address,...)` with resolved absolute address
    let mut rewritten = String::with_capacity(raw_script.len());
    let mut replaced = false;
    for line in raw_script.lines() {
        let t = line.trim();
        if !replaced && t.to_ascii_lowercase().starts_with("define(address,") {
            rewritten.push_str(&format!("define(address,0x{resolved_addr:X})\n"));
            replaced = true;
        } else {
            rewritten.push_str(line);
            rewritten.push('\n');
        }
    }

    if replaced {
        Ok(Some(rewritten))
    } else {
        Err(EngineError::Assembler {
            context: "generic_aob_fallback".to_string(),
            message: "no define(address,...) found to rewrite".to_string(),
        })
    }
}
