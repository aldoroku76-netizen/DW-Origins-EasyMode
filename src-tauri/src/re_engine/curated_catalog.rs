// DWOrigins Super — Created by Timotius | Copyright (c) 2026 Timotius. All Rights Reserved.

use crate::re_engine::ct_parser::{
    classify_script, CategorySummary, CheatEntry, CheatTable, ScriptCompat, TableStats,
};
use std::collections::HashMap;
use std::time::Instant;

struct StaticCuratedEntry {
    id: &'static str,
    description: &'static str,
    variable_type: Option<&'static str>,
    address: Option<&'static str>,
    offsets: &'static [&'static str],
    assembler_script: Option<&'static str>,
    show_as_hex: bool,
    show_as_signed: bool,
    byte_length: Option<usize>,
}

const CURATED_ENTRIES: &[StaticCuratedEntry] = &[
    StaticCuratedEntry {
        id: "45903",
        description: r##"Infinite Health / Musou / Battle Qi"##,
        variable_type: Some(r##"Auto Assembler Script"##),
        address: None,
        offsets: &[],
        assembler_script: Some(r##"define(address,"DWORIGINS.exe"+10D6F2)
define(bytes,F3 0F 10 80 58 12 00 00)

[ENABLE]

assert(address,bytes)
alloc(newmem,$1000,"DWORIGINS.exe"+10D6F2)

label(code)
label(return)

newmem:
  push rax
  cmp byte ptr[DWORIGINS.exe+28],01
  je code1
  mov eax,[rcx+34]
  mov [rcx+38],eax
code1:
  cmp byte ptr[DWORIGINS.exe+29],01
  je code2
  mov eax,[rcx+40]
  mov [rcx+44],eax
code2:
  cmp byte ptr[DWORIGINS.exe+2A],01
  je code3
  mov eax,[rcx+6C]
  mov [rcx+70],eax
code3:
  pop rax
code:
  movss xmm0,[rax+00001258]
  jmp return

address:
  jmp newmem
  nop 3
return:

[DISABLE]

address:
  db bytes
  // movss xmm0,[rax+00001258]

dealloc(newmem)

{
// ORIGINAL CODE - INJECTION POINT: DWORIGINS.exe+10D6F2

DWORIGINS.exe+10D6CF: CC                       - int 3 
DWORIGINS.exe+10D6D0: 48 8B 05 91 F1 8F 03     - mov rax,[DWORIGINS.exe+3A0C868]
DWORIGINS.exe+10D6D7: 48 85 C0                 - test rax,rax
DWORIGINS.exe+10D6DA: 74 50                    - je DWORIGINS.exe+10D72C
DWORIGINS.exe+10D6DC: 48 8B 40 10              - mov rax,[rax+10]
DWORIGINS.exe+10D6E0: 48 85 C0                 - test rax,rax
DWORIGINS.exe+10D6E3: 74 32                    - je DWORIGINS.exe+10D717
DWORIGINS.exe+10D6E5: 81 78 30 4B 02 00 00     - cmp [rax+30],0000024B
DWORIGINS.exe+10D6EC: 76 19                    - jna DWORIGINS.exe+10D707
DWORIGINS.exe+10D6EE: 48 8B 40 28              - mov rax,[rax+28]
// ---------- INJECTING HERE ----------
DWORIGINS.exe+10D6F2: F3 0F 10 80 58 12 00 00  - movss xmm0,[rax+00001258]
// ---------- DONE INJECTING  ----------
DWORIGINS.exe+10D6FA: F3 0F 59 41 34           - mulss xmm0,[rcx+34]
DWORIGINS.exe+10D6FF: 0F 2F 41 38              - comiss xmm0,[rcx+38]
DWORIGINS.exe+10D703: 0F 97 C0                 - seta al
DWORIGINS.exe+10D706: C3                       - ret 
DWORIGINS.exe+10D707: 0F 57 C0                 - xorps xmm0,xmm0
DWORIGINS.exe+10D70A: F3 0F 59 41 34           - mulss xmm0,[rcx+34]
DWORIGINS.exe+10D70F: 0F 2F 41 38              - comiss xmm0,[rcx+38]
DWORIGINS.exe+10D713: 0F 97 C0                 - seta al
DWORIGINS.exe+10D716: C3                       - ret 
DWORIGINS.exe+10D717: F3 0F 10 05 F5 CA 90 03  - movss xmm0,[DWORIGINS.exe+3A1A214]
}
"##),
        show_as_hex: false,
        show_as_signed: false,
        byte_length: None,
    },
    StaticCuratedEntry {
        id: "38766",
        description: r##"Exclude Health Lock"##,
        variable_type: Some(r##"Auto Assembler Script"##),
        address: None,
        offsets: &[],
        assembler_script: Some(r##"[ENABLE]
//code from here to '[DISABLE]' will be used to enable the cheat
DWORIGINS.exe+28:
db 01
 
 
[DISABLE]
//code from here till the end of the code will be used to disable the cheat
DWORIGINS.exe+28:
db 00
"##),
        show_as_hex: false,
        show_as_signed: false,
        byte_length: None,
    },
    StaticCuratedEntry {
        id: "38767",
        description: r##"Exclude Musou Lock"##,
        variable_type: Some(r##"Auto Assembler Script"##),
        address: None,
        offsets: &[],
        assembler_script: Some(r##"[ENABLE]
//code from here to '[DISABLE]' will be used to enable the cheat
DWORIGINS.exe+29:
db 01
 
 
[DISABLE]
//code from here till the end of the code will be used to disable the cheat
DWORIGINS.exe+29:
db 00
"##),
        show_as_hex: false,
        show_as_signed: false,
        byte_length: None,
    },
    StaticCuratedEntry {
        id: "38768",
        description: r##"Exclude Battle Qi Lock"##,
        variable_type: Some(r##"Auto Assembler Script"##),
        address: None,
        offsets: &[],
        assembler_script: Some(r##"[ENABLE]
//code from here to '[DISABLE]' will be used to enable the cheat
DWORIGINS.exe+2A:
db 01
 
 
[DISABLE]
//code from here till the end of the code will be used to disable the cheat
DWORIGINS.exe+2A:
db 00
"##),
        show_as_hex: false,
        show_as_signed: false,
        byte_length: None,
    },
    StaticCuratedEntry {
        id: "46029",
        description: r##"Awakening Invincibility"##,
        variable_type: Some(r##"Auto Assembler Script"##),
        address: None,
        offsets: &[],
        assembler_script: Some(r##"define(address,"DWORIGINS.exe"+11BCE1)
define(bytes,F6 40 18 10 76 1B)

[ENABLE]

assert(address,bytes)
alloc(newmem,$1000,"DWORIGINS.exe"+11BCE1)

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
  jna DWORIGINS.exe+11BD02
  jmp return

address:
  jmp newmem
  nop
return:

[DISABLE]

address:
  db bytes
  // test byte ptr [rax+18],10
  // jna DWORIGINS.exe+11BD02

dealloc(newmem)

{
// ORIGINAL CODE - INJECTION POINT: DWORIGINS.exe+11BCE1

DWORIGINS.exe+11BCB4: B8 04 00 00 00        - mov eax,00000004
DWORIGINS.exe+11BCB9: E9 F3 0C 00 00        - jmp DWORIGINS.exe+11C9B1
DWORIGINS.exe+11BCBE: 41 F6 C4 20           - test r12b,20
DWORIGINS.exe+11BCC2: 74 0A                 - je DWORIGINS.exe+11BCCE
DWORIGINS.exe+11BCC4: B8 05 00 00 00        - mov eax,00000005
DWORIGINS.exe+11BCC9: E9 E3 0C 00 00        - jmp DWORIGINS.exe+11C9B1
DWORIGINS.exe+11BCCE: 4C 8B AB 38 03 00 00  - mov r13,[rbx+00000338]
DWORIGINS.exe+11BCD5: 48 8B 87 00 03 00 00  - mov rax,[rdi+00000300]
DWORIGINS.exe+11BCDC: 48 85 C0              - test rax,rax
DWORIGINS.exe+11BCDF: 74 21                 - je DWORIGINS.exe+11BD02
// ---------- INJECTING HERE ----------
DWORIGINS.exe+11BCE1: F6 40 18 10           - test byte ptr [rax+18],10
// ---------- DONE INJECTING  ----------
DWORIGINS.exe+11BCE5: 76 1B                 - jna DWORIGINS.exe+11BD02
DWORIGINS.exe+11BCE7: 4D 85 ED              - test r13,r13
DWORIGINS.exe+11BCEA: 74 0C                 - je DWORIGINS.exe+11BCF8
DWORIGINS.exe+11BCEC: 49 8B 45 68           - mov rax,[r13+68]
DWORIGINS.exe+11BCF0: 48 C1 E8 21           - shr rax,21
DWORIGINS.exe+11BCF4: A8 01                 - test al,01
DWORIGINS.exe+11BCF6: 75 0A                 - jne DWORIGINS.exe+11BD02
DWORIGINS.exe+11BCF8: B8 06 00 00 00        - mov eax,00000006
DWORIGINS.exe+11BCFD: E9 AF 0C 00 00        - jmp DWORIGINS.exe+11C9B1
DWORIGINS.exe+11BD02: 48 8B 47 20           - mov rax,[rdi+20]
}
"##),
        show_as_hex: false,
        show_as_signed: false,
        byte_length: None,
    },
    StaticCuratedEntry {
        id: "46034",
        description: r##"Companion Infinite Musou"##,
        variable_type: Some(r##"Auto Assembler Script"##),
        address: None,
        offsets: &[],
        assembler_script: Some(r##"define(address,"DWORIGINS.exe"+10D150)
define(bytes,8B C0 0F 57 D2)

[ENABLE]

assert(address,bytes)
alloc(newmem,$1000,"DWORIGINS.exe"+10D150)

label(code)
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
  mov eax,eax
  xorps xmm2,xmm2
  jmp return

address:
  jmp newmem
return:

[DISABLE]

address:
  db bytes
  // mov eax,eax
  // xorps xmm2,xmm2

dealloc(newmem)

{
// ORIGINAL CODE - INJECTION POINT: DWORIGINS.exe+10D150

DWORIGINS.exe+10D12E: EB 20                    - jmp DWORIGINS.exe+10D150
DWORIGINS.exe+10D130: 85 C9                    - test ecx,ecx
DWORIGINS.exe+10D132: 74 2E                    - je DWORIGINS.exe+10D162
DWORIGINS.exe+10D134: E8 C7 C7 97 00           - call DWORIGINS.exe+A89900
DWORIGINS.exe+10D139: 8B C0                    - mov eax,eax
DWORIGINS.exe+10D13B: 0F 57 C0                 - xorps xmm0,xmm0
DWORIGINS.exe+10D13E: F3 48 0F 2A C0           - cvtsi2ss xmm0,rax
DWORIGINS.exe+10D143: E9 B8 2E E9 FF           - jmp 7FF7B0350000
DWORIGINS.exe+10D148: 0F 1F 00                 - nop dword ptr [rax]
DWORIGINS.exe+10D14B: E8 00 C9 97 00           - call DWORIGINS.exe+A89A50
// ---------- INJECTING HERE ----------
DWORIGINS.exe+10D150: 8B C0                    - mov eax,eax
// ---------- DONE INJECTING  ----------
DWORIGINS.exe+10D152: 0F 57 D2                 - xorps xmm2,xmm2
DWORIGINS.exe+10D155: F3 48 0F 2A D0           - cvtsi2ss xmm2,rax
DWORIGINS.exe+10D15A: E9 A1 2E EA FF           - jmp 7FF7B0360000
DWORIGINS.exe+10D15F: 0F 1F 00                 - nop dword ptr [rax]
DWORIGINS.exe+10D162: 4C 8B 47 08              - mov r8,[rdi+08]
DWORIGINS.exe+10D166: F3 0F 10 35 CE 29 2E 03  - movss xmm6,[DWORIGINS.exe+33EFB3C]
DWORIGINS.exe+10D16E: 49 8B C8                 - mov rcx,r8
DWORIGINS.exe+10D171: 49 8B 80 E0 02 00 00     - mov rax,[r8+000002E0]
DWORIGINS.exe+10D178: 48 85 C0                 - test rax,rax
DWORIGINS.exe+10D17B: 74 41                    - je DWORIGINS.exe+10D1BE
}
"##),
        show_as_hex: false,
        show_as_signed: false,
        byte_length: None,
    },
    StaticCuratedEntry {
        id: "46044",
        description: r##"One-Hit Shield Break"##,
        variable_type: Some(r##"Auto Assembler Script"##),
        address: None,
        offsets: &[],
        assembler_script: Some(r##"define(address,"DWORIGINS.exe"+10C9AE)
define(bytes,B9 8A 00 00 00)

[ENABLE]

assert(address,bytes)
alloc(newmem,$1000,"DWORIGINS.exe"+10C9AE)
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
  // mov ecx,0000008A

dealloc(newmem)
dealloc(podun)
unregistersymbol(podun)
{
// ORIGINAL CODE - INJECTION POINT: DWORIGINS.exe+10C9AE

DWORIGINS.exe+10C98C: 44 0F B6 C1           - movzx r8d,cl
DWORIGINS.exe+10C990: 4D 85 C9              - test r9,r9
DWORIGINS.exe+10C993: 74 13                 - je DWORIGINS.exe+10C9A8
DWORIGINS.exe+10C995: 41 8B 41 68           - mov eax,[r9+68]
DWORIGINS.exe+10C999: 48 C1 E8 11           - shr rax,11
DWORIGINS.exe+10C99D: 41 84 C7              - test r15b,al
DWORIGINS.exe+10C9A0: 44 0F B6 C1           - movzx r8d,cl
DWORIGINS.exe+10C9A4: 45 0F 45 C7           - cmovne r8d,r15d
DWORIGINS.exe+10C9A8: 80 7F 39 00           - cmp byte ptr [rdi+39],00
DWORIGINS.exe+10C9AC: 74 12                 - je DWORIGINS.exe+10C9C0
// ---------- INJECTING HERE ----------
DWORIGINS.exe+10C9AE: B9 8A 00 00 00        - mov ecx,0000008A
// ---------- DONE INJECTING  ----------
DWORIGINS.exe+10C9B3: E8 08 40 FA FF        - call DWORIGINS.exe+B09C0
DWORIGINS.exe+10C9B8: F3 0F 59 F0           - mulss xmm6,xmm0
DWORIGINS.exe+10C9BC: 45 0F B6 C7           - movzx r8d,r15b
DWORIGINS.exe+10C9C0: 4D 85 D2              - test r10,r10
DWORIGINS.exe+10C9C3: 74 3D                 - je DWORIGINS.exe+10CA02
DWORIGINS.exe+10C9C5: 49 8B 82 00 03 00 00  - mov rax,[r10+00000300]
DWORIGINS.exe+10C9CC: F6 40 18 10           - test byte ptr [rax+18],10
DWORIGINS.exe+10C9D0: 76 30                 - jna DWORIGINS.exe+10CA02
DWORIGINS.exe+10C9D2: 49 8B 82 E0 02 00 00  - mov rax,[r10+000002E0]
DWORIGINS.exe+10C9D9: 48 85 C0              - test rax,rax
}
"##),
        show_as_hex: false,
        show_as_signed: false,
        byte_length: None,
    },
    StaticCuratedEntry {
        id: "45909",
        description: r##"Custom Attack & Defense Override"##,
        variable_type: Some(r##"Auto Assembler Script"##),
        address: None,
        offsets: &[],
        assembler_script: Some(r##"define(address,"DWORIGINS.exe"+10D15A)
define(bytes,F3 0F 11 93 1C 01 00 00)

define(address2,"DWORIGINS.exe"+10D143)
define(bytes2,F3 0F 11 83 18 01 00 00)

define(address3,"DWORIGINS.exe"+10D121)
define(bytes3,F3 0F 11 83 18 01 00 00)

[ENABLE]

assert(address,bytes)
alloc(newmem,$1000,"DWORIGINS.exe"+10D15A)
alloc(atk,100)
registersymbol(atk)
label(code)
label(return)
atk:
db 80 4F C3 47 00 9C AD 47 80 E8 97 47 00 35 82 47

newmem:
  cmp ebx,[atk+10]
  jne code4
  push eax
  mov eax,[atk+08]
  mov [rbx+0000011C],eax
  movss [atk+20],xmm2
  pop eax
  jmp return
code4:
  cmp ebx,[atk+14]
  jne code5
  push eax
  mov eax,[atk+0C]
  mov [rbx+0000011C],eax
  movss [atk+24],xmm2
  pop eax
  jmp return
code5:
code:
  movss [rbx+0000011C],xmm2
  jmp return

address:
  jmp newmem
  nop 3
return:

assert(address2,bytes2)
alloc(newmem2,$1000,"DWORIGINS.exe"+10D143)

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
alloc(newmem3,$1000,"DWORIGINS.exe"+10D121)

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
  // movss [rbx+0000011C],xmm2

dealloc(newmem)
dealloc(atk)
unregistersymbol(atk)
{
// ORIGINAL CODE - INJECTION POINT: DWORIGINS.exe+10D15A

DWORIGINS.exe+10D132: 74 2E                    - je DWORIGINS.exe+10D162
DWORIGINS.exe+10D134: E8 C7 C7 97 00           - call DWORIGINS.exe+A89900
DWORIGINS.exe+10D139: 8B C0                    - mov eax,eax
DWORIGINS.exe+10D13B: 0F 57 C0                 - xorps xmm0,xmm0
DWORIGINS.exe+10D13E: F3 48 0F 2A C0           - cvtsi2ss xmm0,rax
DWORIGINS.exe+10D143: F3 0F 11 83 18 01 00 00  - movss [rbx+00000118],xmm0
DWORIGINS.exe+10D14B: E8 00 C9 97 00           - call DWORIGINS.exe+A89A50
DWORIGINS.exe+10D150: 8B C0                    - mov eax,eax
DWORIGINS.exe+10D152: 0F 57 D2                 - xorps xmm2,xmm2
DWORIGINS.exe+10D155: F3 48 0F 2A D0           - cvtsi2ss xmm2,rax
// ---------- INJECTING HERE ----------
DWORIGINS.exe+10D15A: F3 0F 11 93 1C 01 00 00  - movss [rbx+0000011C],xmm2
// ---------- DONE INJECTING  ----------
DWORIGINS.exe+10D162: 4C 8B 47 08              - mov r8,[rdi+08]
DWORIGINS.exe+10D166: F3 0F 10 35 CE 29 2E 03  - movss xmm6,[DWORIGINS.exe+33EFB3C]
DWORIGINS.exe+10D16E: 49 8B C8                 - mov rcx,r8
DWORIGINS.exe+10D171: 49 8B 80 E0 02 00 00     - mov rax,[r8+000002E0]
DWORIGINS.exe+10D178: 48 85 C0                 - test rax,rax
DWORIGINS.exe+10D17B: 74 41                    - je DWORIGINS.exe+10D1BE
DWORIGINS.exe+10D17D: 48 8B 40 20              - mov rax,[rax+20]
DWORIGINS.exe+10D181: 48 85 C0                 - test rax,rax
DWORIGINS.exe+10D184: 74 38                    - je DWORIGINS.exe+10D1BE
DWORIGINS.exe+10D186: 8B 80 80 00 00 00        - mov eax,[rax+00000080]
}
address2:
  db bytes2
  // movss [rbx+00000118],xmm0

dealloc(newmem2)

{
// ORIGINAL CODE - INJECTION POINT: DWORIGINS.exe+10D143

DWORIGINS.exe+10D11C: F3 48 0F 2A C0           - cvtsi2ss xmm0,rax
DWORIGINS.exe+10D121: F3 0F 11 83 18 01 00 00  - movss [rbx+00000118],xmm0
DWORIGINS.exe+10D129: E8 92 C6 97 00           - call DWORIGINS.exe+A897C0
DWORIGINS.exe+10D12E: EB 20                    - jmp DWORIGINS.exe+10D150
DWORIGINS.exe+10D130: 85 C9                    - test ecx,ecx
DWORIGINS.exe+10D132: 74 2E                    - je DWORIGINS.exe+10D162
DWORIGINS.exe+10D134: E8 C7 C7 97 00           - call DWORIGINS.exe+A89900
DWORIGINS.exe+10D139: 8B C0                    - mov eax,eax
DWORIGINS.exe+10D13B: 0F 57 C0                 - xorps xmm0,xmm0
DWORIGINS.exe+10D13E: F3 48 0F 2A C0           - cvtsi2ss xmm0,rax
// ---------- INJECTING HERE ----------
DWORIGINS.exe+10D143: F3 0F 11 83 18 01 00 00  - movss [rbx+00000118],xmm0
// ---------- DONE INJECTING  ----------
DWORIGINS.exe+10D14B: E8 00 C9 97 00           - call DWORIGINS.exe+A89A50
DWORIGINS.exe+10D150: 8B C0                    - mov eax,eax
DWORIGINS.exe+10D152: 0F 57 D2                 - xorps xmm2,xmm2
DWORIGINS.exe+10D155: F3 48 0F 2A D0           - cvtsi2ss xmm2,rax
DWORIGINS.exe+10D15A: F3 0F 11 93 1C 01 00 00  - movss [rbx+0000011C],xmm2
DWORIGINS.exe+10D162: 4C 8B 47 08              - mov r8,[rdi+08]
DWORIGINS.exe+10D166: F3 0F 10 35 CE 29 2E 03  - movss xmm6,[DWORIGINS.exe+33EFB3C]
DWORIGINS.exe+10D16E: 49 8B C8                 - mov rcx,r8
DWORIGINS.exe+10D171: 49 8B 80 E0 02 00 00     - mov rax,[r8+000002E0]
DWORIGINS.exe+10D178: 48 85 C0                 - test rax,rax
}
address3:
  db bytes3
  // movss [rbx+00000118],xmm0

dealloc(newmem3)

{
// ORIGINAL CODE - INJECTION POINT: DWORIGINS.exe+10D121

DWORIGINS.exe+10D102: 85 C9                    - test ecx,ecx
DWORIGINS.exe+10D104: 0F 84 1F 01 00 00        - je DWORIGINS.exe+10D229
DWORIGINS.exe+10D10A: 85 C0                    - test eax,eax
DWORIGINS.exe+10D10C: 74 22                    - je DWORIGINS.exe+10D130
DWORIGINS.exe+10D10E: 33 C9                    - xor ecx,ecx
DWORIGINS.exe+10D110: E8 FB C5 97 00           - call DWORIGINS.exe+A89710
DWORIGINS.exe+10D115: 8B C0                    - mov eax,eax
DWORIGINS.exe+10D117: 0F 57 C0                 - xorps xmm0,xmm0
DWORIGINS.exe+10D11A: 33 C9                    - xor ecx,ecx
DWORIGINS.exe+10D11C: F3 48 0F 2A C0           - cvtsi2ss xmm0,rax
// ---------- INJECTING HERE ----------
DWORIGINS.exe+10D121: F3 0F 11 83 18 01 00 00  - movss [rbx+00000118],xmm0
// ---------- DONE INJECTING  ----------
DWORIGINS.exe+10D129: E8 92 C6 97 00           - call DWORIGINS.exe+A897C0
DWORIGINS.exe+10D12E: EB 20                    - jmp DWORIGINS.exe+10D150
DWORIGINS.exe+10D130: 85 C9                    - test ecx,ecx
DWORIGINS.exe+10D132: 74 2E                    - je DWORIGINS.exe+10D162
DWORIGINS.exe+10D134: E8 C7 C7 97 00           - call DWORIGINS.exe+A89900
DWORIGINS.exe+10D139: 8B C0                    - mov eax,eax
DWORIGINS.exe+10D13B: 0F 57 C0                 - xorps xmm0,xmm0
DWORIGINS.exe+10D13E: F3 48 0F 2A C0           - cvtsi2ss xmm0,rax
DWORIGINS.exe+10D143: F3 0F 11 83 18 01 00 00  - movss [rbx+00000118],xmm0
DWORIGINS.exe+10D14B: E8 00 C9 97 00           - call DWORIGINS.exe+A89A50
}
"##),
        show_as_hex: false,
        show_as_signed: false,
        byte_length: None,
    },
    StaticCuratedEntry {
        id: "38771",
        description: r##"Player Attack Power"##,
        variable_type: Some(r##"Float"##),
        address: Some(r##"atk"##),
        offsets: &[],
        assembler_script: None,
        show_as_hex: false,
        show_as_signed: false,
        byte_length: None,
    },
    StaticCuratedEntry {
        id: "38772",
        description: r##"Player Defense Power"##,
        variable_type: Some(r##"Float"##),
        address: Some(r##"atk+08"##),
        offsets: &[],
        assembler_script: None,
        show_as_hex: false,
        show_as_signed: false,
        byte_length: None,
    },
    StaticCuratedEntry {
        id: "38773",
        description: r##"Companion Attack Power"##,
        variable_type: Some(r##"Float"##),
        address: Some(r##"atk+04"##),
        offsets: &[],
        assembler_script: None,
        show_as_hex: false,
        show_as_signed: false,
        byte_length: None,
    },
    StaticCuratedEntry {
        id: "38774",
        description: r##"Companion Defense Power"##,
        variable_type: Some(r##"Float"##),
        address: Some(r##"atk+0C"##),
        offsets: &[],
        assembler_script: None,
        show_as_hex: false,
        show_as_signed: false,
        byte_length: None,
    },
    StaticCuratedEntry {
        id: "38784",
        description: r##"Instant Full Horse Dash Charges"##,
        variable_type: Some(r##"Auto Assembler Script"##),
        address: None,
        offsets: &[],
        assembler_script: Some(r##"[ENABLE]

aobscanmodule(INJECT,DWORIGINS.exe,F3 0F 11 87 80 02 00 00 48) // should be unique
alloc(newmem,$100,INJECT)

label(code)
label(return)

newmem:
  movss xmm0,[rdi+0000027C]
  movss [rdi+00000280],xmm0
  jmp return
code:
  movss [rdi+00000280],xmm0
  jmp return

INJECT:
  jmp newmem
  nop 3
return:
registersymbol(INJECT)

[DISABLE]

INJECT:
  db F3 0F 11 87 80 02 00 00

unregistersymbol(INJECT)
dealloc(newmem)

{
// ORIGINAL CODE - INJECTION POINT: DWORIGINS.exe+F0019

DWORIGINS.exe+EFFEC: 89 47 28                 - mov [rdi+28],eax
DWORIGINS.exe+EFFEF: 8B 83 24 10 00 00        - mov eax,[rbx+00001024]
DWORIGINS.exe+EFFF5: 89 47 2C                 - mov [rdi+2C],eax
DWORIGINS.exe+EFFF8: F3 0F 10 8B D4 0F 00 00  - movss xmm1,[rbx+00000FD4]
DWORIGINS.exe+F0000: F3 0F 10 87 7C 02 00 00  - movss xmm0,[rdi+0000027C]
DWORIGINS.exe+F0008: 0F 2F C8                 - comiss xmm1,xmm0
DWORIGINS.exe+F000B: 73 07                    - jae DWORIGINS.exe+F0014
DWORIGINS.exe+F000D: 0F 57 C0                 - xorps xmm0,xmm0
DWORIGINS.exe+F0010: F3 0F 5F C1              - maxss xmm0,xmm1
DWORIGINS.exe+F0014: 0F 28 7C 24 40           - movaps xmm7,[rsp+40]
// ---------- INJECTING HERE ----------
DWORIGINS.exe+F0019: F3 0F 11 87 80 02 00 00  - movss [rdi+00000280],xmm0
// ---------- DONE INJECTING  ----------
DWORIGINS.exe+F0021: 48 8B 7C 24 78           - mov rdi,[rsp+78]
DWORIGINS.exe+F0026: 48 8B 9C 24 88 00 00 00  - mov rbx,[rsp+00000088]
DWORIGINS.exe+F002E: 48 83 C4 60              - add rsp,60
DWORIGINS.exe+F0032: 5E                       - pop rsi
DWORIGINS.exe+F0033: C3                       - ret 
DWORIGINS.exe+F0034: CC                       - int 3 
DWORIGINS.exe+F0035: CC                       - int 3 
DWORIGINS.exe+F0036: CC                       - int 3 
DWORIGINS.exe+F0037: CC                       - int 3 
DWORIGINS.exe+F0038: CC                       - int 3 
}
"##),
        show_as_hex: false,
        show_as_signed: false,
        byte_length: None,
    },
    StaticCuratedEntry {
        id: "45974",
        description: r##"Infinite Horse Sprint Duration"##,
        variable_type: Some(r##"Auto Assembler Script"##),
        address: None,
        offsets: &[],
        assembler_script: Some(r##"define(address,"DWORIGINS.exe"+18310A)
define(bytes,F3 41 0F 5C 06)

[ENABLE]

assert(address,bytes)
alloc(newmem,$1000,"DWORIGINS.exe"+18310A)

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
  // subss xmm0,[r14]

dealloc(newmem)

{
// ORIGINAL CODE - INJECTION POINT: DWORIGINS.exe+18310A

DWORIGINS.exe+1830CC: 0F 85 3C 05 00 00        - jne DWORIGINS.exe+18360E
DWORIGINS.exe+1830D2: F3 0F 10 86 90 02 00 00  - movss xmm0,[rsi+00000290]
DWORIGINS.exe+1830DA: 48 89 9C 24 E0 00 00 00  - mov [rsp+000000E0],rbx
DWORIGINS.exe+1830E2: 48 89 AC 24 E8 00 00 00  - mov [rsp+000000E8],rbp
DWORIGINS.exe+1830EA: 48 89 BC 24 F0 00 00 00  - mov [rsp+000000F0],rdi
DWORIGINS.exe+1830F2: 0F 29 B4 24 B0 00 00 00  - movaps [rsp+000000B0],xmm6
DWORIGINS.exe+1830FA: 0F 29 BC 24 A0 00 00 00  - movaps [rsp+000000A0],xmm7
DWORIGINS.exe+183102: 0F 57 FF                 - xorps xmm7,xmm7
DWORIGINS.exe+183105: 0F 2F C7                 - comiss xmm0,xmm7
DWORIGINS.exe+183108: 76 0D                    - jna DWORIGINS.exe+183117
// ---------- INJECTING HERE ----------
DWORIGINS.exe+18310A: F3 41 0F 5C 06           - subss xmm0,[r14]
// ---------- DONE INJECTING  ----------
DWORIGINS.exe+18310F: F3 0F 11 86 90 02 00 00  - movss [rsi+00000290],xmm0
DWORIGINS.exe+183117: F3 0F 10 86 8C 02 00 00  - movss xmm0,[rsi+0000028C]
DWORIGINS.exe+18311F: 0F 2F C7                 - comiss xmm0,xmm7
DWORIGINS.exe+183122: 76 11                    - jna DWORIGINS.exe+183135
DWORIGINS.exe+183124: F3 41 0F 5C 06           - subss xmm0,[r14]
DWORIGINS.exe+183129: F3 0F 5F C7              - maxss xmm0,xmm7
DWORIGINS.exe+18312D: F3 0F 11 86 8C 02 00 00  - movss [rsi+0000028C],xmm0
DWORIGINS.exe+183135: F3 0F 10 86 88 02 00 00  - movss xmm0,[rsi+00000288]
DWORIGINS.exe+18313D: 33 FF                    - xor edi,edi
DWORIGINS.exe+18313F: 0F 2F C7                 - comiss xmm0,xmm7
}
"##),
        show_as_hex: false,
        show_as_signed: false,
        byte_length: None,
    },
    StaticCuratedEntry {
        id: "38786",
        description: r##"Infinite Meat Buns"##,
        variable_type: Some(r##"Auto Assembler Script"##),
        address: None,
        offsets: &[],
        assembler_script: Some(r##"[ENABLE]

aobscanmodule(INJECT,DWORIGINS.exe,89 81 98 09 00 00 C6) // should be unique
alloc(newmem,$1000,INJECT)

label(code)
label(return)

newmem:
  jmp return
code:
  mov [rcx+00000998],eax
  jmp return

INJECT:
  jmp newmem
  nop
return:
registersymbol(INJECT)

[DISABLE]

INJECT:
  db 89 81 98 09 00 00

unregistersymbol(INJECT)
dealloc(newmem)

{
// ORIGINAL CODE - INJECTION POINT: DWORIGINS.exe+1877CA

DWORIGINS.exe+1877B0: FF CA                 - dec edx
DWORIGINS.exe+1877B2: 83 FA 09              - cmp edx,09
DWORIGINS.exe+1877B5: 72 04                 - jb DWORIGINS.exe+1877BB
DWORIGINS.exe+1877B7: B0 09                 - mov al,09
DWORIGINS.exe+1877B9: EB 0C                 - jmp DWORIGINS.exe+1877C7
DWORIGINS.exe+1877BB: 45 33 C0              - xor r8d,r8d
DWORIGINS.exe+1877BE: 0F B6 C2              - movzx eax,dl
DWORIGINS.exe+1877C1: 85 D2                 - test edx,edx
DWORIGINS.exe+1877C3: 41 0F 44 C0           - cmove eax,r8d
DWORIGINS.exe+1877C7: 0F B6 C0              - movzx eax,al
// ---------- INJECTING HERE ----------
DWORIGINS.exe+1877CA: 89 81 98 09 00 00     - mov [rcx+00000998],eax
// ---------- DONE INJECTING  ----------
DWORIGINS.exe+1877D0: C6 81 A0 22 00 00 01  - mov byte ptr [rcx+000022A0],01
DWORIGINS.exe+1877D7: 48 8B 05 B2 F5 84 03  - mov rax,[DWORIGINS.exe+39D6D90]
DWORIGINS.exe+1877DE: 48 8B 48 10           - mov rcx,[rax+10]
DWORIGINS.exe+1877E2: 48 8B 41 30           - mov rax,[rcx+30]
DWORIGINS.exe+1877E6: 48 85 C0              - test rax,rax
DWORIGINS.exe+1877E9: 74 0C                 - je DWORIGINS.exe+1877F7
DWORIGINS.exe+1877EB: 83 79 38 01           - cmp dword ptr [rcx+38],01
DWORIGINS.exe+1877EF: 76 06                 - jna DWORIGINS.exe+1877F7
DWORIGINS.exe+1877F1: 48 83 C0 0C           - add rax,0C
DWORIGINS.exe+1877F5: EB 07                 - jmp DWORIGINS.exe+1877FE
}
"##),
        show_as_hex: false,
        show_as_signed: false,
        byte_length: None,
    },
    StaticCuratedEntry {
        id: "38787",
        description: r##"Infinite Portable Items"##,
        variable_type: Some(r##"Auto Assembler Script"##),
        address: None,
        offsets: &[],
        assembler_script: Some(r##"[ENABLE]

aobscanmodule(INJECT,DWORIGINS.exe,C7 84 BE 9C 09 00 00 FF FF FF FF) // should be unique
alloc(newmem,$1000,INJECT)

label(code)
label(return)

newmem:
  jmp return
code:
  mov [rsi+rdi*4+0000099C],FFFFFFFF
  jmp return

INJECT:
  jmp newmem
  nop 6
return:
registersymbol(INJECT)

[DISABLE]

INJECT:
  db C7 84 BE 9C 09 00 00 FF FF FF FF

unregistersymbol(INJECT)
dealloc(newmem)

{
// ORIGINAL CODE - INJECTION POINT: DWORIGINS.exe+182BDA

DWORIGINS.exe+182BAE: F3 0F 10 15 6A BA 23 03           - movss xmm2,[DWORIGINS.exe+33BE620]
DWORIGINS.exe+182BB6: 89 5C 24 20                       - mov [rsp+20],ebx
DWORIGINS.exe+182BBA: 8B 91 00 02 00 00                 - mov edx,[rcx+00000200]
DWORIGINS.exe+182BC0: 83 E2 04                          - and edx,04
DWORIGINS.exe+182BC3: 84 C0                             - test al,al
DWORIGINS.exe+182BC5: 0F 84 19 02 00 00                 - je DWORIGINS.exe+182DE4
DWORIGINS.exe+182BCB: 85 D2                             - test edx,edx
DWORIGINS.exe+182BCD: B9 31 00 00 00                    - mov ecx,00000031
DWORIGINS.exe+182BD2: 0F 95 C2                          - setne dl
DWORIGINS.exe+182BD5: E8 66 4E D2 00                    - call DWORIGINS.exe+EA7A40
// ---------- INJECTING HERE ----------
DWORIGINS.exe+182BDA: C7 84 BE 9C 09 00 00 FF FF FF FF  - mov [rsi+rdi*4+0000099C],FFFFFFFF
// ---------- DONE INJECTING  ----------
DWORIGINS.exe+182BE5: E9 D2 01 00 00                    - jmp DWORIGINS.exe+182DBC
DWORIGINS.exe+182BEA: 48 85 ED                          - test rbp,rbp
DWORIGINS.exe+182BED: 0F 84 00 02 00 00                 - je DWORIGINS.exe+182DF3
DWORIGINS.exe+182BF3: 48 8B 85 A8 00 00 00              - mov rax,[rbp+000000A8]
DWORIGINS.exe+182BFA: 48 85 C0                          - test rax,rax
DWORIGINS.exe+182BFD: 0F 84 F0 01 00 00                 - je DWORIGINS.exe+182DF3
DWORIGINS.exe+182C03: 4C 8B 88 20 01 00 00              - mov r9,[rax+00000120]
DWORIGINS.exe+182C0A: 4D 85 C9                          - test r9,r9
DWORIGINS.exe+182C0D: 74 10                             - je DWORIGINS.exe+182C1F
DWORIGINS.exe+182C0F: 41 8B 41 18                       - mov eax,[r9+18]
}
"##),
        show_as_hex: false,
        show_as_signed: false,
        byte_length: None,
    },
    StaticCuratedEntry {
        id: "45975",
        description: r##"No Tactics Cooldown"##,
        variable_type: Some(r##"Auto Assembler Script"##),
        address: None,
        offsets: &[],
        assembler_script: Some(r##"define(address,"DWORIGINS.exe"+194CEC)
define(bytes,F3 41 0F 11 44 DE 24)

[ENABLE]

assert(address,bytes)
alloc(newmem,$1000,"DWORIGINS.exe"+194CEC)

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
  // movss [r14+rbx*8+24],xmm0

dealloc(newmem)

{
// ORIGINAL CODE - INJECTION POINT: DWORIGINS.exe+194CEC

DWORIGINS.exe+194CC0: F3 0F 59 C8                          - mulss xmm1,xmm0
DWORIGINS.exe+194CC4: E8 77 28 8D 00                       - call DWORIGINS.exe+A67540
DWORIGINS.exe+194CC9: 3D F4 01 00 00                       - cmp eax,000001F4
DWORIGINS.exe+194CCE: 75 0E                                - jne DWORIGINS.exe+194CDE
DWORIGINS.exe+194CD0: B9 7D 02 00 00                       - mov ecx,0000027D
DWORIGINS.exe+194CD5: E8 E6 BC F1 FF                       - call DWORIGINS.exe+B09C0
DWORIGINS.exe+194CDA: F3 0F 59 C8                          - mulss xmm1,xmm0
DWORIGINS.exe+194CDE: F3 41 0F 10 44 DE 24                 - movss xmm0,[r14+rbx*8+24]
DWORIGINS.exe+194CE5: F3 0F 5C C1                          - subss xmm0,xmm1
DWORIGINS.exe+194CE9: 0F 2F C6                             - comiss xmm0,xmm6
// ---------- INJECTING HERE ----------
DWORIGINS.exe+194CEC: F3 41 0F 11 44 DE 24                 - movss [r14+rbx*8+24],xmm0
// ---------- DONE INJECTING  ----------
DWORIGINS.exe+194CF3: 73 22                                - jae DWORIGINS.exe+194D17
DWORIGINS.exe+194CF5: 4D 89 64 DE 20                       - mov [r14+rbx*8+20],r12
DWORIGINS.exe+194CFA: 4D 85 ED                             - test r13,r13
DWORIGINS.exe+194CFD: 74 18                                - je DWORIGINS.exe+194D17
DWORIGINS.exe+194CFF: B8 02 00 00 00                       - mov eax,00000002
DWORIGINS.exe+194D04: 48 3B F8                             - cmp rdi,rax
DWORIGINS.exe+194D07: 48 0F 46 C7                          - cmovbe rax,rdi
DWORIGINS.exe+194D0B: 41 C7 84 85 40 01 00 00 00 00 80 BF  - mov [r13+rax*4+00000140],BF800000
DWORIGINS.exe+194D17: B2 01                                - mov dl,01
DWORIGINS.exe+194D19: 41 8B CF                             - mov ecx,r15d
}
"##),
        show_as_hex: false,
        show_as_signed: false,
        byte_length: None,
    },
    StaticCuratedEntry {
        id: "38782",
        description: r##"Infinite Companion Switch"##,
        variable_type: Some(r##"Auto Assembler Script"##),
        address: None,
        offsets: &[],
        assembler_script: Some(r##"[ENABLE]

aobscanmodule(INJECT,DWORIGINS.exe,F3 0F 11 83 78 01 00 00 F3) // should be unique
alloc(newmem,$100,INJECT)

label(code)
label(return)

newmem:
  jmp return
code:
  movss [rbx+00000178],xmm0
  jmp return

INJECT:
  jmp newmem
  nop 3
return:
registersymbol(INJECT)

[DISABLE]

INJECT:
  db F3 0F 11 83 78 01 00 00

unregistersymbol(INJECT)
dealloc(newmem)

{
// ORIGINAL CODE - INJECTION POINT: DWORIGINS.exe+1800A4

DWORIGINS.exe+180077: 48 8D 42 08              - lea rax,[rdx+08]
DWORIGINS.exe+18007B: 48 39 82 F8 00 00 00     - cmp [rdx+000000F8],rax
DWORIGINS.exe+180082: 75 28                    - jne DWORIGINS.exe+1800AC
DWORIGINS.exe+180084: F3 0F 10 83 74 01 00 00  - movss xmm0,[rbx+00000174]
DWORIGINS.exe+18008C: 41 0F 2F C1              - comiss xmm0,xmm9
DWORIGINS.exe+180090: 76 1A                    - jna DWORIGINS.exe+1800AC
DWORIGINS.exe+180092: F3 0F 10 83 78 01 00 00  - movss xmm0,[rbx+00000178]
DWORIGINS.exe+18009A: 41 0F 2F C1              - comiss xmm0,xmm9
DWORIGINS.exe+18009E: 72 0C                    - jb DWORIGINS.exe+1800AC
DWORIGINS.exe+1800A0: F3 0F 5C 07              - subss xmm0,[rdi]
// ---------- INJECTING HERE ----------
DWORIGINS.exe+1800A4: F3 0F 11 83 78 01 00 00  - movss [rbx+00000178],xmm0
// ---------- DONE INJECTING  ----------
DWORIGINS.exe+1800AC: F3 0F 10 43 78           - movss xmm0,[rbx+78]
DWORIGINS.exe+1800B1: 41 0F 2F C1              - comiss xmm0,xmm9
DWORIGINS.exe+1800B5: 76 14                    - jna DWORIGINS.exe+1800CB
DWORIGINS.exe+1800B7: F3 0F 10 43 7C           - movss xmm0,[rbx+7C]
DWORIGINS.exe+1800BC: 41 0F 2F C1              - comiss xmm0,xmm9
DWORIGINS.exe+1800C0: 72 09                    - jb DWORIGINS.exe+1800CB
DWORIGINS.exe+1800C2: F3 0F 5C 07              - subss xmm0,[rdi]
DWORIGINS.exe+1800C6: F3 0F 11 43 7C           - movss [rbx+7C],xmm0
DWORIGINS.exe+1800CB: 48 8B D7                 - mov rdx,rdi
DWORIGINS.exe+1800CE: 48 8B CB                 - mov rcx,rbx
}
"##),
        show_as_hex: false,
        show_as_signed: false,
        byte_length: None,
    },
    StaticCuratedEntry {
        id: "38806",
        description: r##"Kill Multiplier 5x"##,
        variable_type: Some(r##"Auto Assembler Script"##),
        address: None,
        offsets: &[],
        assembler_script: Some(r##"[ENABLE]

aobscanmodule(INJECT,DWORIGINS.exe,42 8D 04 39 3D 9F 86 01 00) // should be unique
alloc(newmem,$1000,INJECT)

label(code)
label(return)

newmem:
  lea eax,[rcx+r15]
  lea eax,[eax+r15]
  lea eax,[eax+r15]
  lea eax,[eax+r15]
  lea eax,[eax+r15]
  cmp eax,0001869F
  jmp return
code:
  lea eax,[rcx+r15]
  cmp eax,0001869F
  jmp return

INJECT:
  jmp newmem
  nop 4
return:
registersymbol(INJECT)

[DISABLE]

INJECT:
  db 42 8D 04 39 3D 9F 86 01 00

unregistersymbol(INJECT)
dealloc(newmem)

{
// ORIGINAL CODE - INJECTION POINT: DWORIGINS.exe+22AAD8

DWORIGINS.exe+22AAB3: 4C 89 70 E8           - mov [rax-18],r14
DWORIGINS.exe+22AAB7: E8 F4 AF 04 00        - call DWORIGINS.exe+275AB0
DWORIGINS.exe+22AABC: 45 33 E4              - xor r12d,r12d
DWORIGINS.exe+22AABF: 48 85 C0              - test rax,rax
DWORIGINS.exe+22AAC2: 74 09                 - je DWORIGINS.exe+22AACD
DWORIGINS.exe+22AAC4: 44 8B B0 D0 01 00 00  - mov r14d,[rax+000001D0]
DWORIGINS.exe+22AACB: EB 03                 - jmp DWORIGINS.exe+22AAD0
DWORIGINS.exe+22AACD: 45 8B F4              - mov r14d,r12d
DWORIGINS.exe+22AAD0: 8B 8B D0 01 00 00     - mov ecx,[rbx+000001D0]
DWORIGINS.exe+22AAD6: 8B F9                 - mov edi,ecx
// ---------- INJECTING HERE ----------
DWORIGINS.exe+22AAD8: 42 8D 04 39           - lea eax,[rcx+r15]
// ---------- DONE INJECTING  ----------
DWORIGINS.exe+22AADC: 3D 9F 86 01 00        - cmp eax,0001869F
DWORIGINS.exe+22AAE1: 77 08                 - ja DWORIGINS.exe+22AAEB
DWORIGINS.exe+22AAE3: 89 83 D0 01 00 00     - mov [rbx+000001D0],eax
DWORIGINS.exe+22AAE9: 8B F8                 - mov edi,eax
DWORIGINS.exe+22AAEB: 2B F9                 - sub edi,ecx
DWORIGINS.exe+22AAED: 48 8B 8B A0 3D 00 00  - mov rcx,[rbx+00003DA0]
DWORIGINS.exe+22AAF4: E8 B7 AF 04 00        - call DWORIGINS.exe+275AB0
DWORIGINS.exe+22AAF9: 48 85 C0              - test rax,rax
DWORIGINS.exe+22AAFC: 74 08                 - je DWORIGINS.exe+22AB06
DWORIGINS.exe+22AAFE: 8B B0 D0 01 00 00     - mov esi,[rax+000001D0]
}
"##),
        show_as_hex: false,
        show_as_signed: false,
        byte_length: None,
    },
    StaticCuratedEntry {
        id: "38807",
        description: r##"Kill Multiplier 10x"##,
        variable_type: Some(r##"Auto Assembler Script"##),
        address: None,
        offsets: &[],
        assembler_script: Some(r##"[ENABLE]

aobscanmodule(INJECT,DWORIGINS.exe,42 8D 04 39 3D 9F 86 01 00) // should be unique
alloc(newmem,$1000,INJECT)

label(code)
label(return)

newmem:
  lea eax,[rcx+r15]
  lea eax,[eax+r15]
  lea eax,[eax+r15]
  lea eax,[eax+r15]
  lea eax,[eax+r15]
  lea eax,[eax+r15]
  lea eax,[eax+r15]
  lea eax,[eax+r15]
  lea eax,[eax+r15]
  lea eax,[eax+r15]
  cmp eax,0001869F
  jmp return
code:
  lea eax,[rcx+r15]
  cmp eax,0001869F
  jmp return

INJECT:
  jmp newmem
  nop 4
return:
registersymbol(INJECT)

[DISABLE]

INJECT:
  db 42 8D 04 39 3D 9F 86 01 00

unregistersymbol(INJECT)
dealloc(newmem)

{
// ORIGINAL CODE - INJECTION POINT: DWORIGINS.exe+22AAD8

DWORIGINS.exe+22AAB3: 4C 89 70 E8           - mov [rax-18],r14
DWORIGINS.exe+22AAB7: E8 F4 AF 04 00        - call DWORIGINS.exe+275AB0
DWORIGINS.exe+22AABC: 45 33 E4              - xor r12d,r12d
DWORIGINS.exe+22AABF: 48 85 C0              - test rax,rax
DWORIGINS.exe+22AAC2: 74 09                 - je DWORIGINS.exe+22AACD
DWORIGINS.exe+22AAC4: 44 8B B0 D0 01 00 00  - mov r14d,[rax+000001D0]
DWORIGINS.exe+22AACB: EB 03                 - jmp DWORIGINS.exe+22AAD0
DWORIGINS.exe+22AACD: 45 8B F4              - mov r14d,r12d
DWORIGINS.exe+22AAD0: 8B 8B D0 01 00 00     - mov ecx,[rbx+000001D0]
DWORIGINS.exe+22AAD6: 8B F9                 - mov edi,ecx
// ---------- INJECTING HERE ----------
DWORIGINS.exe+22AAD8: 42 8D 04 39           - lea eax,[rcx+r15]
// ---------- DONE INJECTING  ----------
DWORIGINS.exe+22AADC: 3D 9F 86 01 00        - cmp eax,0001869F
DWORIGINS.exe+22AAE1: 77 08                 - ja DWORIGINS.exe+22AAEB
DWORIGINS.exe+22AAE3: 89 83 D0 01 00 00     - mov [rbx+000001D0],eax
DWORIGINS.exe+22AAE9: 8B F8                 - mov edi,eax
DWORIGINS.exe+22AAEB: 2B F9                 - sub edi,ecx
DWORIGINS.exe+22AAED: 48 8B 8B A0 3D 00 00  - mov rcx,[rbx+00003DA0]
DWORIGINS.exe+22AAF4: E8 B7 AF 04 00        - call DWORIGINS.exe+275AB0
DWORIGINS.exe+22AAF9: 48 85 C0              - test rax,rax
DWORIGINS.exe+22AAFC: 74 08                 - je DWORIGINS.exe+22AB06
DWORIGINS.exe+22AAFE: 8B B0 D0 01 00 00     - mov esi,[rax+000001D0]
}
"##),
        show_as_hex: false,
        show_as_signed: false,
        byte_length: None,
    },
    StaticCuratedEntry {
        id: "38808",
        description: r##"Kill Multiplier 32x"##,
        variable_type: Some(r##"Auto Assembler Script"##),
        address: None,
        offsets: &[],
        assembler_script: Some(r##"[ENABLE]

aobscanmodule(INJECT,DWORIGINS.exe,42 8D 04 39 3D 9F 86 01 00) // should be unique
alloc(newmem,$1000,INJECT)

label(code)
label(return)

newmem:
  shl r15d,05  //2^5=32
code:
  lea eax,[rcx+r15]
  cmp eax,0001869F
  jmp return

INJECT:
  jmp newmem
  nop 4
return:
registersymbol(INJECT)

[DISABLE]

INJECT:
  db 42 8D 04 39 3D 9F 86 01 00

unregistersymbol(INJECT)
dealloc(newmem)

{
// ORIGINAL CODE - INJECTION POINT: DWORIGINS.exe+22AAD8

DWORIGINS.exe+22AAB3: 4C 89 70 E8           - mov [rax-18],r14
DWORIGINS.exe+22AAB7: E8 F4 AF 04 00        - call DWORIGINS.exe+275AB0
DWORIGINS.exe+22AABC: 45 33 E4              - xor r12d,r12d
DWORIGINS.exe+22AABF: 48 85 C0              - test rax,rax
DWORIGINS.exe+22AAC2: 74 09                 - je DWORIGINS.exe+22AACD
DWORIGINS.exe+22AAC4: 44 8B B0 D0 01 00 00  - mov r14d,[rax+000001D0]
DWORIGINS.exe+22AACB: EB 03                 - jmp DWORIGINS.exe+22AAD0
DWORIGINS.exe+22AACD: 45 8B F4              - mov r14d,r12d
DWORIGINS.exe+22AAD0: 8B 8B D0 01 00 00     - mov ecx,[rbx+000001D0]
DWORIGINS.exe+22AAD6: 8B F9                 - mov edi,ecx
// ---------- INJECTING HERE ----------
DWORIGINS.exe+22AAD8: 42 8D 04 39           - lea eax,[rcx+r15]
// ---------- DONE INJECTING  ----------
DWORIGINS.exe+22AADC: 3D 9F 86 01 00        - cmp eax,0001869F
DWORIGINS.exe+22AAE1: 77 08                 - ja DWORIGINS.exe+22AAEB
DWORIGINS.exe+22AAE3: 89 83 D0 01 00 00     - mov [rbx+000001D0],eax
DWORIGINS.exe+22AAE9: 8B F8                 - mov edi,eax
DWORIGINS.exe+22AAEB: 2B F9                 - sub edi,ecx
DWORIGINS.exe+22AAED: 48 8B 8B A0 3D 00 00  - mov rcx,[rbx+00003DA0]
DWORIGINS.exe+22AAF4: E8 B7 AF 04 00        - call DWORIGINS.exe+275AB0
DWORIGINS.exe+22AAF9: 48 85 C0              - test rax,rax
DWORIGINS.exe+22AAFC: 74 08                 - je DWORIGINS.exe+22AB06
DWORIGINS.exe+22AAFE: 8B B0 D0 01 00 00     - mov esi,[rax+000001D0]
}
"##),
        show_as_hex: false,
        show_as_signed: false,
        byte_length: None,
    },
    StaticCuratedEntry {
        id: "38809",
        description: r##"Proficiency Multiplier 32x"##,
        variable_type: Some(r##"Auto Assembler Script"##),
        address: None,
        offsets: &[],
        assembler_script: Some(r##"[ENABLE]

aobscanmodule(INJECT,DWORIGINS.exe,44 03 C1 83 F8 31) // should be unique
alloc(newmem,$1000,INJECT)

label(code)
label(return)

newmem:
  cmp ecx,000F423F
  je code
  shl r8d,05  //2^5=32
code:
  add r8d,ecx
  cmp eax,31
  jmp return

INJECT:
  jmp newmem
  nop
return:
registersymbol(INJECT)

[DISABLE]

INJECT:
  db 44 03 C1 83 F8 31

unregistersymbol(INJECT)
dealloc(newmem)

{
// ORIGINAL CODE - INJECTION POINT: DWORIGINS.exe+38A1BC

DWORIGINS.exe+38A1A2: 8B 09                 - mov ecx,[rcx]
DWORIGINS.exe+38A1A4: 41 3B CF              - cmp ecx,r15d
DWORIGINS.exe+38A1A7: 72 05                 - jb DWORIGINS.exe+38A1AE
DWORIGINS.exe+38A1A9: 41 8B CF              - mov ecx,r15d
DWORIGINS.exe+38A1AC: EB 09                 - jmp DWORIGINS.exe+38A1B7
DWORIGINS.exe+38A1AE: 85 C9                 - test ecx,ecx
DWORIGINS.exe+38A1B0: 0F 44 CD              - cmove ecx,ebp
DWORIGINS.exe+38A1B3: EB 02                 - jmp DWORIGINS.exe+38A1B7
DWORIGINS.exe+38A1B5: 8B CD                 - mov ecx,ebp
DWORIGINS.exe+38A1B7: F3 4C 0F 2C 03        - cvttss2si r8,[rbx]
// ---------- INJECTING HERE ----------
DWORIGINS.exe+38A1BC: 44 03 C1              - add r8d,ecx
// ---------- DONE INJECTING  ----------
DWORIGINS.exe+38A1BF: 83 F8 31              - cmp eax,31
DWORIGINS.exe+38A1C2: 77 61                 - ja DWORIGINS.exe+38A225
DWORIGINS.exe+38A1C4: 41 3B C4              - cmp eax,r12d
DWORIGINS.exe+38A1C7: 74 5C                 - je DWORIGINS.exe+38A225
DWORIGINS.exe+38A1C9: 48 8B 0D 20 B8 63 03  - mov rcx,[DWORIGINS.exe+39C59F0]
DWORIGINS.exe+38A1D0: 48 8B 51 28           - mov rdx,[rcx+28]
DWORIGINS.exe+38A1D4: 48 8B 4A 08           - mov rcx,[rdx+08]
DWORIGINS.exe+38A1D8: 48 85 C9              - test rcx,rcx
DWORIGINS.exe+38A1DB: 74 48                 - je DWORIGINS.exe+38A225
DWORIGINS.exe+38A1DD: 4C 8B 49 08           - mov r9,[rcx+08]
}
"##),
        show_as_hex: false,
        show_as_signed: false,
        byte_length: None,
    },
    StaticCuratedEntry {
        id: "38810",
        description: r##"Proficiency Multiplier 1024x"##,
        variable_type: Some(r##"Auto Assembler Script"##),
        address: None,
        offsets: &[],
        assembler_script: Some(r##"[ENABLE]

aobscanmodule(INJECT,DWORIGINS.exe,44 03 C1 83 F8 31) // should be unique
alloc(newmem,$1000,INJECT)

label(code)
label(return)

newmem:
  cmp ecx,000F423F
  je code
  shl r8d,0A  //2^10=1024
code:
  add r8d,ecx
  cmp eax,31
  jmp return

INJECT:
  jmp newmem
  nop
return:
registersymbol(INJECT)

[DISABLE]

INJECT:
  db 44 03 C1 83 F8 31

unregistersymbol(INJECT)
dealloc(newmem)

{
// ORIGINAL CODE - INJECTION POINT: DWORIGINS.exe+38A1BC

DWORIGINS.exe+38A1A2: 8B 09                 - mov ecx,[rcx]
DWORIGINS.exe+38A1A4: 41 3B CF              - cmp ecx,r15d
DWORIGINS.exe+38A1A7: 72 05                 - jb DWORIGINS.exe+38A1AE
DWORIGINS.exe+38A1A9: 41 8B CF              - mov ecx,r15d
DWORIGINS.exe+38A1AC: EB 09                 - jmp DWORIGINS.exe+38A1B7
DWORIGINS.exe+38A1AE: 85 C9                 - test ecx,ecx
DWORIGINS.exe+38A1B0: 0F 44 CD              - cmove ecx,ebp
DWORIGINS.exe+38A1B3: EB 02                 - jmp DWORIGINS.exe+38A1B7
DWORIGINS.exe+38A1B5: 8B CD                 - mov ecx,ebp
DWORIGINS.exe+38A1B7: F3 4C 0F 2C 03        - cvttss2si r8,[rbx]
// ---------- INJECTING HERE ----------
DWORIGINS.exe+38A1BC: 44 03 C1              - add r8d,ecx
// ---------- DONE INJECTING  ----------
DWORIGINS.exe+38A1BF: 83 F8 31              - cmp eax,31
DWORIGINS.exe+38A1C2: 77 61                 - ja DWORIGINS.exe+38A225
DWORIGINS.exe+38A1C4: 41 3B C4              - cmp eax,r12d
DWORIGINS.exe+38A1C7: 74 5C                 - je DWORIGINS.exe+38A225
DWORIGINS.exe+38A1C9: 48 8B 0D 20 B8 63 03  - mov rcx,[DWORIGINS.exe+39C59F0]
DWORIGINS.exe+38A1D0: 48 8B 51 28           - mov rdx,[rcx+28]
DWORIGINS.exe+38A1D4: 48 8B 4A 08           - mov rcx,[rdx+08]
DWORIGINS.exe+38A1D8: 48 85 C9              - test rcx,rcx
DWORIGINS.exe+38A1DB: 74 48                 - je DWORIGINS.exe+38A225
DWORIGINS.exe+38A1DD: 4C 8B 49 08           - mov r9,[rcx+08]
}
"##),
        show_as_hex: false,
        show_as_signed: false,
        byte_length: None,
    },
    StaticCuratedEntry {
        id: "38855",
        description: r##"Live Currency Pointer Hook"##,
        variable_type: Some(r##"Auto Assembler Script"##),
        address: None,
        offsets: &[],
        assembler_script: Some(r##"[ENABLE]

aobscanmodule(INJECT,DWORIGINS.exe,0F B7 89 58 04 00 00 66 3B CE) // should be unique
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
  movzx ecx,word ptr [rcx+00000458]
  jmp return

INJECT:
  jmp newmem
  nop 2
return:
registersymbol(INJECT)

[DISABLE]

INJECT:
  db 0F B7 89 58 04 00 00

unregistersymbol(INJECT)
dealloc(newmem)
dealloc(qbd)
unregistersymbol(qbd)
{
// ORIGINAL CODE - INJECTION POINT: DWORIGINS.exe+13D8624

DWORIGINS.exe+13D8605: BE E7 03 00 00        - mov esi,000003E7
DWORIGINS.exe+13D860A: 48 8B 40 08           - mov rax,[rax+08]
DWORIGINS.exe+13D860E: 48 85 C0              - test rax,rax
DWORIGINS.exe+13D8611: 74 2D                 - je DWORIGINS.exe+13D8640
DWORIGINS.exe+13D8613: 48 39 78 08           - cmp [rax+08],rdi
DWORIGINS.exe+13D8617: 76 27                 - jna DWORIGINS.exe+13D8640
DWORIGINS.exe+13D8619: 48 8B 00              - mov rax,[rax]
DWORIGINS.exe+13D861C: 48 8B 08              - mov rcx,[rax]
DWORIGINS.exe+13D861F: 48 85 C9              - test rcx,rcx
DWORIGINS.exe+13D8622: 74 1C                 - je DWORIGINS.exe+13D8640
// ---------- INJECTING HERE ----------
DWORIGINS.exe+13D8624: 0F B7 89 58 04 00 00  - movzx ecx,word ptr [rcx+00000458]
// ---------- DONE INJECTING  ----------
DWORIGINS.exe+13D862B: 66 3B CE              - cmp cx,si
DWORIGINS.exe+13D862E: 72 05                 - jb DWORIGINS.exe+13D8635
DWORIGINS.exe+13D8630: 0F B7 C6              - movzx eax,si
DWORIGINS.exe+13D8633: EB 0E                 - jmp DWORIGINS.exe+13D8643
DWORIGINS.exe+13D8635: 66 85 C9              - test cx,cx
DWORIGINS.exe+13D8638: 8B C7                 - mov eax,edi
DWORIGINS.exe+13D863A: 66 0F 45 C1           - cmovne ax,cx
DWORIGINS.exe+13D863E: EB 03                 - jmp DWORIGINS.exe+13D8643
DWORIGINS.exe+13D8640: 0F B7 C7              - movzx eax,di
DWORIGINS.exe+13D8643: 0F B7 C8              - movzx ecx,ax
}
"##),
        show_as_hex: false,
        show_as_signed: false,
        byte_length: None,
    },
    StaticCuratedEntry {
        id: "38856",
        description: r##"Coins"##,
        variable_type: Some(r##"4 Bytes"##),
        address: Some(r##"qbd"##),
        offsets: &[r##"384"##],
        assembler_script: None,
        show_as_hex: false,
        show_as_signed: false,
        byte_length: None,
    },
    StaticCuratedEntry {
        id: "38857",
        description: r##"Battle Merits"##,
        variable_type: Some(r##"2 Bytes"##),
        address: Some(r##"qbd"##),
        offsets: &[r##"458"##],
        assembler_script: None,
        show_as_hex: false,
        show_as_signed: false,
        byte_length: None,
    },
    StaticCuratedEntry {
        id: "38859",
        description: r##"Pyroxene"##,
        variable_type: Some(r##"2 Bytes"##),
        address: Some(r##"qbd"##),
        offsets: &[r##"4BE"##],
        assembler_script: None,
        show_as_hex: false,
        show_as_signed: false,
        byte_length: None,
    },
    StaticCuratedEntry {
        id: "38860",
        description: r##"Old Coins"##,
        variable_type: Some(r##"2 Bytes"##),
        address: Some(r##"qbd"##),
        offsets: &[r##"45A"##],
        assembler_script: None,
        show_as_hex: false,
        show_as_signed: false,
        byte_length: None,
    },
    StaticCuratedEntry {
        id: "38814",
        description: r##"Instant Win Duel"##,
        variable_type: Some(r##"Auto Assembler Script"##),
        address: None,
        offsets: &[],
        assembler_script: Some(r##"[ENABLE]

aobscanmodule(INJECT,DWORIGINS.exe,F3 41 0F 58 85 28 80 00 00) // should be unique
alloc(newmem,$1000,INJECT)

label(code)
label(return)

newmem:
  mov [r13+00008020],3F800000
  mov [r13+0000801C],461C3C00
code:
  addss xmm0,[r13+00008028]
  jmp return

INJECT:
  jmp newmem
  nop 4
return:
registersymbol(INJECT)

[DISABLE]

INJECT:
  db F3 41 0F 58 85 28 80 00 00

unregistersymbol(INJECT)
dealloc(newmem)

{
// ORIGINAL CODE - INJECTION POINT: DWORIGINS.exe+37CF7A

DWORIGINS.exe+37CF50: 0F 1F 40 00                 - nop dword ptr [rax+00]
DWORIGINS.exe+37CF54: 0F 57 C9                    - xorps xmm1,xmm1
DWORIGINS.exe+37CF57: 0F 2F F4                    - comiss xmm6,xmm4
DWORIGINS.exe+37CF5A: 72 05                       - jb DWORIGINS.exe+37CF61
DWORIGINS.exe+37CF5C: 0F 28 D8                    - movaps xmm3,xmm0
DWORIGINS.exe+37CF5F: EB 07                       - jmp DWORIGINS.exe+37CF68
DWORIGINS.exe+37CF61: 0F 57 DB                    - xorps xmm3,xmm3
DWORIGINS.exe+37CF64: F3 0F 5F DE                 - maxss xmm3,xmm6
DWORIGINS.exe+37CF68: F3 41 0F 11 9D 2C 80 00 00  - movss [r13+0000802C],xmm3
DWORIGINS.exe+37CF71: F3 41 0F 10 85 1C 80 00 00  - movss xmm0,[r13+0000801C]
// ---------- INJECTING HERE ----------
DWORIGINS.exe+37CF7A: F3 41 0F 58 85 28 80 00 00  - addss xmm0,[r13+00008028]
// ---------- DONE INJECTING  ----------
DWORIGINS.exe+37CF83: F3 41 0F 10 95 20 80 00 00  - movss xmm2,[r13+00008020]
DWORIGINS.exe+37CF8C: 0F 2F C2                    - comiss xmm0,xmm2
DWORIGINS.exe+37CF8F: 72 05                       - jb DWORIGINS.exe+37CF96
DWORIGINS.exe+37CF91: 0F 28 CA                    - movaps xmm1,xmm2
DWORIGINS.exe+37CF94: EB 04                       - jmp DWORIGINS.exe+37CF9A
DWORIGINS.exe+37CF96: F3 0F 5F C8                 - maxss xmm1,xmm0
DWORIGINS.exe+37CF9A: F3 41 0F 11 8D 1C 80 00 00  - movss [r13+0000801C],xmm1
DWORIGINS.exe+37CFA3: 41 89 B5 28 80 00 00        - mov [r13+00008028],esi
DWORIGINS.exe+37CFAA: 4C 8B B7 F8 02 00 00        - mov r14,[rdi+000002F8]
DWORIGINS.exe+37CFB1: 0F 2F CA                    - comiss xmm1,xmm2
}
"##),
        show_as_hex: false,
        show_as_signed: false,
        byte_length: None,
    },
    StaticCuratedEntry {
        id: "38812",
        description: r##"Freeze Duel Timer"##,
        variable_type: Some(r##"Auto Assembler Script"##),
        address: None,
        offsets: &[],
        assembler_script: Some(r##"[ENABLE]

aobscanmodule(INJECT,DWORIGINS.exe,F3 41 0F 58 B5 2C 80 00 00) // should be unique
alloc(newmem,$1000,INJECT)

label(code)
label(return)

newmem:
  mov [r13+0000802C],00000000
code:
  addss xmm6,[r13+0000802C]
  jmp return

INJECT:
  jmp newmem
  nop 4
return:
registersymbol(INJECT)

[DISABLE]

INJECT:
  db F3 41 0F 58 B5 2C 80 00 00

unregistersymbol(INJECT)
dealloc(newmem)

{
// ORIGINAL CODE - INJECTION POINT: DWORIGINS.exe+37CF4B

DWORIGINS.exe+37CF2C: EB 03                       - jmp DWORIGINS.exe+37CF31
DWORIGINS.exe+37CF2E: 48 8B D6                    - mov rdx,rsi
DWORIGINS.exe+37CF31: 48 85 C9                    - test rcx,rcx
DWORIGINS.exe+37CF34: 74 0D                       - je DWORIGINS.exe+37CF43
DWORIGINS.exe+37CF36: 48 85 D2                    - test rdx,rdx
DWORIGINS.exe+37CF39: 74 08                       - je DWORIGINS.exe+37CF43
DWORIGINS.exe+37CF3B: 41 B0 01                    - mov r8b,01
DWORIGINS.exe+37CF3E: E8 2D A0 F4 FF              - call DWORIGINS.exe+2C6F70
DWORIGINS.exe+37CF43: E8 A8 A0 FF FF              - call DWORIGINS.exe+376FF0
DWORIGINS.exe+37CF48: 0F 28 E0                    - movaps xmm4,xmm0
// ---------- INJECTING HERE ----------
DWORIGINS.exe+37CF4B: F3 41 0F 58 B5 2C 80 00 00  - addss xmm6,[r13+0000802C]
// ---------- DONE INJECTING  ----------
DWORIGINS.exe+37CF54: 0F 57 C9                    - xorps xmm1,xmm1
DWORIGINS.exe+37CF57: 0F 2F F4                    - comiss xmm6,xmm4
DWORIGINS.exe+37CF5A: 72 05                       - jb DWORIGINS.exe+37CF61
DWORIGINS.exe+37CF5C: 0F 28 D8                    - movaps xmm3,xmm0
DWORIGINS.exe+37CF5F: EB 07                       - jmp DWORIGINS.exe+37CF68
DWORIGINS.exe+37CF61: 0F 57 DB                    - xorps xmm3,xmm3
DWORIGINS.exe+37CF64: F3 0F 5F DE                 - maxss xmm3,xmm6
DWORIGINS.exe+37CF68: F3 41 0F 11 9D 2C 80 00 00  - movss [r13+0000802C],xmm3
DWORIGINS.exe+37CF71: F3 41 0F 10 85 1C 80 00 00  - movss xmm0,[r13+0000801C]
DWORIGINS.exe+37CF7A: F3 41 0F 58 85 28 80 00 00  - addss xmm0,[r13+00008028]
}
"##),
        show_as_hex: false,
        show_as_signed: false,
        byte_length: None,
    },
];

/// Builds the 100% self-contained curated cheat catalog compiled directly into DWOrigins Super.
pub fn build_embedded_catalog() -> CheatTable {
    let started = Instant::now();
    let mut entries_in_order = Vec::with_capacity(CURATED_ENTRIES.len());
    let mut entry_index = HashMap::with_capacity(CURATED_ENTRIES.len());

    let mut script_count = 0usize;
    let mut value_count = 0usize;
    let mut aob_scripts = 0usize;
    let mut static_rva_scripts = 0usize;
    let mut mixed_scripts = 0usize;

    for (idx, item) in CURATED_ENTRIES.iter().enumerate() {
        let (compat, hook_count) = match item.assembler_script {
            Some(script) => {
                script_count += 1;
                let (c, h) = classify_script(script);
                match c {
                    ScriptCompat::Aob => aob_scripts += 1,
                    ScriptCompat::StaticRva => static_rva_scripts += 1,
                    ScriptCompat::Mixed => mixed_scripts += 1,
                    ScriptCompat::DataOnly => {}
                }
                (c, h)
            }
            None => {
                if item.variable_type.is_some() {
                    value_count += 1;
                }
                (ScriptCompat::DataOnly, 0)
            }
        };

        entry_index.insert(item.id.to_string(), idx);
        entries_in_order.push(CheatEntry {
            id: item.id.to_string(),
            description: item.description.to_string(),
            group_header: false,
            color_bgr: None,
            color_rgb: None,
            writes_save_warning: false,
            variable_type: item.variable_type.map(str::to_string),
            assembler_script: item.assembler_script.map(str::to_string),
            address: item.address.map(str::to_string),
            offsets: item.offsets.iter().map(|s| (*s).to_string()).collect(),
            byte_length: item.byte_length,
            show_as_hex: item.show_as_hex,
            show_as_signed: item.show_as_signed,
            depth: 0,
            parent_id: None,
            root_group_id: "curated".to_string(),
            child_ids: Vec::new(),
            compat,
            hook_count,
        });
    }

    let total_entries = entries_in_order.len();
    let parse_ms = started.elapsed().as_secs_f64() * 1000.0;

    CheatTable {
        source_path: "embedded://curated-v1.0.0".to_string(),
        entries_in_order,
        entry_index,
        root_ids: vec!["curated".to_string()],
        categories: vec![CategorySummary {
            id: "curated".to_string(),
            name: "Curated Trainer".to_string(),
            total_descendants: total_entries,
            script_count,
            color_rgb: None,
        }],
        cheat_codes: Vec::new(),
        stats: TableStats {
            total_entries,
            group_count: 1,
            script_count,
            value_count,
            aob_scripts,
            static_rva_scripts,
            mixed_scripts,
            save_warning_entries: 0,
            parse_ms,
            table_version: Some("1.0.0".to_string()),
        },
    }
}
