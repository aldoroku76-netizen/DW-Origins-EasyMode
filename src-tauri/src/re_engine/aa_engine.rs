// DWOrigins Super — Created by Timotius | Copyright (c) 2026 Timotius. All Rights Reserved.

use crate::re_engine::ct_parser::parse_ce_hex_expr;
use crate::re_engine::process::ProcessManager;
use crate::re_engine::{EngineError, EngineResult};
use iced_x86::code_asm::registers::gpr16::*;
use iced_x86::code_asm::registers::gpr32::*;
use iced_x86::code_asm::registers::gpr64::*;
use iced_x86::code_asm::registers::gpr8::*;
use iced_x86::code_asm::registers::xmm::*;
use iced_x86::code_asm::{
    byte_ptr, dword_ptr, ptr, qword_ptr, word_ptr, xmmword_ptr, AsmMemoryOperand, AsmRegister16,
    AsmRegister32, AsmRegister64, AsmRegister8, AsmRegisterXmm, CodeAssembler,
};
use iced_x86::{Decoder, DecoderOptions, Formatter, IntelFormatter};
use parking_lot::RwLock;
use serde::{Deserialize, Serialize};
use std::collections::{HashMap, HashSet};
use std::sync::Arc;

pub struct SymbolRegistry {
    symbols: RwLock<HashMap<String, u64>>,
}

impl SymbolRegistry {
    pub fn new() -> Arc<Self> {
        Arc::new(Self {
            symbols: RwLock::new(HashMap::new()),
        })
    }

    pub fn insert(&self, name: String, addr: u64) {
        self.symbols.write().insert(name, addr);
    }

    pub fn remove(&self, name: &str) {
        self.symbols.write().remove(name);
    }

    pub fn snapshot(&self) -> HashMap<String, u64> {
        self.symbols.read().clone()
    }
}

pub trait MemoryBackend {
    fn module_base(&self, module: &str) -> EngineResult<u64>;
    fn read_bytes(&self, addr: u64, len: usize) -> EngineResult<Vec<u8>>;
    fn scan_aob(&self, module: &str, pattern: &[Option<u8>]) -> EngineResult<u64>;
    fn alloc_near(&self, near_addr: u64, size: usize) -> EngineResult<u64>;
    fn is_dry_run(&self) -> bool {
        false
    }
}

pub struct LiveProcessBackend {
    proc: Arc<ProcessManager>,
}

impl LiveProcessBackend {
    pub fn new(proc: Arc<ProcessManager>) -> Self {
        Self { proc }
    }
    pub fn proc(&self) -> &ProcessManager {
        &self.proc
    }
}

impl MemoryBackend for LiveProcessBackend {
    fn module_base(&self, module: &str) -> EngineResult<u64> {
        let st = self.proc.status();
        if st.base_address == 0 {
            return Err(EngineError::NotAttached);
        }
        if module.eq_ignore_ascii_case(&st.process_name) {
            Ok(st.base_address)
        } else {
            Err(EngineError::Win32 {
                op: "module_base",
                message: format!("unknown module '{module}'"),
            })
        }
    }

    fn read_bytes(&self, addr: u64, len: usize) -> EngineResult<Vec<u8>> {
        self.proc.read_bytes(addr, len)
    }

    fn scan_aob(&self, module: &str, pattern: &[Option<u8>]) -> EngineResult<u64> {
        self.proc.scan_aob_in_module(module, pattern)
    }

    fn alloc_near(&self, near_addr: u64, size: usize) -> EngineResult<u64> {
        self.proc.alloc_near(near_addr, size)
    }
}

/// Deterministic mock memory backend used for Dry-Run AA compilation, Inspector Disassembly,
/// and automated unit tests over all 254 scripts in the .CT table.
pub struct DryRunMemoryBackend {
    pub base: u64,
    next_aob: std::sync::atomic::AtomicU64,
    next_cave: std::sync::atomic::AtomicU64,
}

impl Default for DryRunMemoryBackend {
    fn default() -> Self {
        Self {
            base: 0x7FF6_0000_0000,
            next_aob: std::sync::atomic::AtomicU64::new(0x7FF6_0100_0000),
            next_cave: std::sync::atomic::AtomicU64::new(0x7FF6_1000_0000),
        }
    }
}

impl MemoryBackend for DryRunMemoryBackend {
    fn module_base(&self, _module: &str) -> EngineResult<u64> {
        Ok(self.base)
    }

    fn read_bytes(&self, _addr: u64, len: usize) -> EngineResult<Vec<u8>> {
        Ok(vec![0x90; len])
    }

    fn scan_aob(&self, _module: &str, _pattern: &[Option<u8>]) -> EngineResult<u64> {
        Ok(self
            .next_aob
            .fetch_add(0x100, std::sync::atomic::Ordering::Relaxed))
    }

    fn alloc_near(&self, _near_addr: u64, size: usize) -> EngineResult<u64> {
        let step = ((size.max(0x1000) + 0xFFFF) & !0xFFFF) as u64;
        Ok(self
            .next_cave
            .fetch_add(step, std::sync::atomic::Ordering::Relaxed))
    }

    fn is_dry_run(&self) -> bool {
        true
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CaveRequest {
    pub name: String,
    pub size: usize,
    pub near_addr_expr: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AobRequest {
    pub symbol: String,
    pub module: String,
    pub pattern: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AssertRequest {
    pub addr_expr: String,
    pub expected_hex: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SectionAst {
    pub local_defines: Vec<(String, String)>,
    pub aobs: Vec<AobRequest>,
    pub asserts: Vec<AssertRequest>,
    pub allocs: Vec<CaveRequest>,
    pub deallocs: Vec<String>,
    pub labels: Vec<String>,
    pub register_symbols: Vec<String>,
    pub unregister_symbols: Vec<String>,
    pub lines: Vec<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ScriptSections {
    pub global_defines: Vec<(String, String)>,
    pub enable: SectionAst,
    pub disable: SectionAst,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AllocatedCaveInfo {
    pub name: String,
    pub address: u64,
    pub size: usize,
    pub near_addr: u64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CompiledBlock {
    pub label: String,
    pub address: u64,
    pub bytes: Vec<u8>,
    pub is_cave: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CompiledSection {
    pub caves: Vec<AllocatedCaveInfo>,
    pub blocks: Vec<CompiledBlock>,
    pub resolved_symbols: HashMap<String, u64>,
    pub registered_symbols: Vec<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DisasmLine {
    pub address: String,
    pub bytes_hex: String,
    pub mnemonic: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DryRunBlockPreview {
    pub label: String,
    pub address: String,
    pub is_cave: bool,
    pub byte_count: usize,
    pub raw_hex: String,
    pub disassembly: Vec<DisasmLine>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DryRunReport {
    pub success: bool,
    pub error: Option<String>,
    pub aobs: Vec<AobRequest>,
    pub asserts: Vec<AssertRequest>,
    pub caves: Vec<AllocatedCaveInfo>,
    pub blocks: Vec<DryRunBlockPreview>,
    pub registered_symbols: Vec<String>,
}

pub fn strip_comments(script: &str) -> String {
    let mut out = String::with_capacity(script.len());
    let chars: Vec<char> = script.chars().collect();
    let n = chars.len();
    let mut i = 0usize;

    while i < n {
        if chars[i] == '{' {
            i += 1;
            while i < n && chars[i] != '}' {
                if chars[i] == '\n' {
                    out.push('\n');
                }
                i += 1;
            }
            if i < n {
                i += 1;
            }
            continue;
        }
        if chars[i] == '/' && i + 1 < n && chars[i + 1] == '*' {
            i += 2;
            while i + 1 < n && !(chars[i] == '*' && chars[i + 1] == '/') {
                if chars[i] == '\n' {
                    out.push('\n');
                }
                i += 1;
            }
            if i + 1 < n {
                i += 2;
            } else {
                i = n;
            }
            continue;
        }
        if chars[i] == '/' && i + 1 < n && chars[i + 1] == '/' {
            while i < n && chars[i] != '\n' {
                i += 1;
            }
            continue;
        }
        out.push(chars[i]);
        i += 1;
    }

    out
}

pub fn parse_script_sections(script: &str) -> EngineResult<ScriptSections> {
    let cleaned = strip_comments(script);

    #[derive(Copy, Clone, PartialEq, Eq)]
    enum Mode {
        Global,
        Enable,
        Disable,
    }

    let mut mode = Mode::Global;
    let mut global_defines = Vec::new();
    let mut enable_lines = Vec::new();
    let mut disable_lines = Vec::new();

    for raw_line in cleaned.lines() {
        let line = raw_line.trim();
        if line.is_empty() {
            continue;
        }
        if line.eq_ignore_ascii_case("[ENABLE]") {
            mode = Mode::Enable;
            continue;
        }
        if line.eq_ignore_ascii_case("[DISABLE]") {
            mode = Mode::Disable;
            continue;
        }

        match mode {
            Mode::Global => {
                if let Some((name, args)) = parse_directive_call(line) {
                    if name.eq_ignore_ascii_case("define") && args.len() >= 2 {
                        global_defines.push((args[0].clone(), args[1..].join(",")));
                    }
                }
            }
            Mode::Enable => enable_lines.push(line.to_string()),
            Mode::Disable => disable_lines.push(line.to_string()),
        }
    }

    Ok(ScriptSections {
        global_defines,
        enable: parse_section_ast(&enable_lines),
        disable: parse_section_ast(&disable_lines),
    })
}

fn parse_directive_call(line: &str) -> Option<(String, Vec<String>)> {
    let open = line.find('(')?;
    let name = line[..open].trim();
    if name.is_empty() || !name.chars().all(|c| c.is_ascii_alphanumeric() || c == '_') {
        return None;
    }
    let inner = if line.ends_with(')') {
        &line[open + 1..line.len() - 1]
    } else if matches!(
        name.to_ascii_lowercase().as_str(),
        "dealloc" | "unregistersymbol" | "registersymbol" | "label"
    ) {
        // Tolerate missing trailing ')' typo present in CT entry ID=44843 ("dealloc(txwjth")
        &line[open + 1..]
    } else {
        return None;
    };
    let args = split_args_respecting_quotes(inner);
    Some((name.to_string(), args))
}

fn split_args_respecting_quotes(s: &str) -> Vec<String> {
    let mut out = Vec::new();
    let mut cur = String::new();
    let mut in_quotes = false;
    for c in s.chars() {
        if c == '"' {
            in_quotes = !in_quotes;
            cur.push(c);
        } else if c == ',' && !in_quotes {
            out.push(cur.trim().to_string());
            cur.clear();
        } else {
            cur.push(c);
        }
    }
    if !cur.trim().is_empty() || !out.is_empty() {
        out.push(cur.trim().to_string());
    }
    out
}

fn parse_section_ast(lines: &[String]) -> SectionAst {
    let mut ast = SectionAst {
        local_defines: Vec::new(),
        aobs: Vec::new(),
        asserts: Vec::new(),
        allocs: Vec::new(),
        deallocs: Vec::new(),
        labels: Vec::new(),
        register_symbols: Vec::new(),
        unregister_symbols: Vec::new(),
        lines: Vec::new(),
    };

    for line in lines {
        if let Some((name, args)) = parse_directive_call(line) {
            match name.to_ascii_lowercase().as_str() {
                "define" if args.len() >= 2 => {
                    ast.local_defines
                        .push((args[0].clone(), args[1..].join(",")));
                    continue;
                }
                "aobscanmodule" if args.len() >= 3 => {
                    ast.aobs.push(AobRequest {
                        symbol: args[0].clone(),
                        module: strip_quotes(&args[1]).to_string(),
                        pattern: args[2].clone(),
                    });
                    continue;
                }
                "assert" if args.len() >= 2 => {
                    ast.asserts.push(AssertRequest {
                        addr_expr: args[0].clone(),
                        expected_hex: args[1].clone(),
                    });
                    continue;
                }
                "alloc" if args.len() >= 2 => {
                    let size = parse_ce_size(&args[1]).unwrap_or(0x1000);
                    let near_addr_expr = args.get(2).cloned();
                    ast.allocs.push(CaveRequest {
                        name: args[0].clone(),
                        size,
                        near_addr_expr,
                    });
                    continue;
                }
                "dealloc" if !args.is_empty() => {
                    ast.deallocs.push(args[0].clone());
                    continue;
                }
                "label" if !args.is_empty() => {
                    ast.labels.push(args[0].clone());
                    continue;
                }
                "registersymbol" if !args.is_empty() => {
                    ast.register_symbols.push(args[0].clone());
                    continue;
                }
                "unregistersymbol" if !args.is_empty() => {
                    ast.unregister_symbols.push(args[0].clone());
                    continue;
                }
                _ => {}
            }
        }
        ast.lines.push(line.clone());
    }

    ast
}

fn strip_quotes(s: &str) -> &str {
    let t = s.trim();
    if t.len() >= 2 && t.starts_with('"') && t.ends_with('"') {
        &t[1..t.len() - 1]
    } else {
        t
    }
}

fn parse_ce_size(s: &str) -> Option<usize> {
    let t = s.trim();
    if let Some(hex) = t.strip_prefix('$') {
        usize::from_str_radix(hex, 16).ok()
    } else if let Some(hex) = t.strip_prefix("0x").or_else(|| t.strip_prefix("0X")) {
        usize::from_str_radix(hex, 16).ok()
    } else {
        // CE alloc sizes like 100 or 1000 or 4096: CE treats bare numbers as hex or decimal;
        // 4096 isn't hex-only, 1000 = 0x1000 = 4096. Using decimal if it contains non-hex or parse hex?
        // Actually in CE alloc(x, 100) is 256 bytes (hex 0x100) or 100 bytes; allocating >= 0x1000 handles all safely.
        usize::from_str_radix(t, 16)
            .ok()
            .or_else(|| t.parse::<usize>().ok())
    }
}

pub fn expand_defines(input: &str, defines: &HashMap<String, String>) -> String {
    if defines.is_empty() {
        return input.to_string();
    }
    let mut keys: Vec<&String> = defines.keys().collect();
    keys.sort_by(|a, b| b.len().cmp(&a.len()));

    let mut cur = input.to_string();
    for _ in 0..6 {
        let mut changed = false;
        for k in &keys {
            if let Some(val) = defines.get(*k) {
                let next = replace_whole_word(&cur, k, val);
                if next != cur {
                    cur = next;
                    changed = true;
                }
            }
        }
        if !changed {
            break;
        }
    }
    cur
}

fn is_ident_char(b: u8) -> bool {
    b.is_ascii_alphanumeric() || b == b'_'
}

fn replace_whole_word(text: &str, needle: &str, replacement: &str) -> String {
    if needle.is_empty() || !text.contains(needle) {
        return text.to_string();
    }
    let tb = text.as_bytes();
    let nb = needle.as_bytes();
    let mut out = String::with_capacity(text.len());
    let mut i = 0usize;
    let mut in_quotes = false;

    while i < tb.len() {
        if tb[i] == b'"' {
            in_quotes = !in_quotes;
            out.push('"');
            i += 1;
            continue;
        }
        if !in_quotes && i + nb.len() <= tb.len() && &tb[i..i + nb.len()] == nb {
            let left_ok = i == 0 || !is_ident_char(tb[i - 1]);
            let right_ok = i + nb.len() == tb.len() || !is_ident_char(tb[i + nb.len()]);
            if left_ok && right_ok {
                out.push_str(replacement);
                i += nb.len();
                continue;
            }
        }
        let c = text[i..].chars().next().unwrap();
        out.push(c);
        i += c.len_utf8();
    }
    out
}

pub fn parse_aob_pattern(pat: &str) -> EngineResult<Vec<Option<u8>>> {
    let mut out = Vec::new();
    for tok in pat.split_whitespace() {
        if tok == "?" || tok == "??" || tok == "*" || tok == "**" {
            out.push(None);
        } else {
            let b = u8::from_str_radix(tok, 16).map_err(|_| EngineError::Assembler {
                context: "aobscanmodule".to_string(),
                message: format!("invalid AOB token '{tok}' in '{pat}'"),
            })?;
            out.push(Some(b));
        }
    }
    if out.is_empty() {
        return Err(EngineError::Assembler {
            context: "aobscanmodule".to_string(),
            message: "empty AOB pattern".to_string(),
        });
    }
    Ok(out)
}

pub fn parse_hex_byte_list(hex_str: &str) -> EngineResult<Vec<u8>> {
    let mut out = Vec::new();
    for tok in hex_str.split_whitespace() {
        let b = u8::from_str_radix(tok.trim_start_matches("0x"), 16).map_err(|_| {
            EngineError::Assembler {
                context: "hex_bytes".to_string(),
                message: format!("invalid hex byte '{tok}'"),
            }
        })?;
        out.push(b);
    }
    Ok(out)
}

/// Evaluate an address expression such as `"DWORIGINS.exe"+8D910`, `change+04`, `INJECT`, or `7FF600000000`.
pub fn eval_address_expr(
    expr: &str,
    module_base: u64,
    symbols: &HashMap<String, u64>,
) -> Option<u64> {
    let trimmed = expr.trim();
    if trimmed.is_empty() {
        return None;
    }

    // Split on '+' and '-' outside quotes
    let mut tokens: Vec<(i64, String)> = Vec::new();
    let mut cur = String::new();
    let mut sign: i64 = 1;
    let mut in_quotes = false;

    for c in trimmed.chars() {
        if c == '"' {
            in_quotes = !in_quotes;
            cur.push(c);
        } else if !in_quotes && (c == '+' || c == '-') {
            if !cur.trim().is_empty() {
                tokens.push((sign, cur.trim().to_string()));
                cur.clear();
            }
            sign = if c == '+' { 1 } else { -1 };
        } else {
            cur.push(c);
        }
    }
    if !cur.trim().is_empty() {
        tokens.push((sign, cur.trim().to_string()));
    }

    if tokens.is_empty() {
        return None;
    }

    let mut total: i128 = 0;
    for (s, raw_tok) in tokens {
        let tok = strip_quotes(&raw_tok);
        let val: u64 = if tok.eq_ignore_ascii_case("DWORIGINS.exe") {
            if module_base == 0 {
                return None;
            }
            module_base
        } else if let Some(&v) = symbols.get(tok) {
            v
        } else if let Some((_, &v)) = symbols.iter().find(|(k, _)| k.eq_ignore_ascii_case(tok)) {
            v
        } else if let Some(hex) = tok.strip_prefix("0x").or_else(|| tok.strip_prefix("0X")).or_else(|| tok.strip_prefix('$')) {
            u64::from_str_radix(hex, 16).ok()?
        } else if let Some(v) = parse_ce_hex_expr(tok) {
            if v >= 0 { v as u64 } else { return None; }
        } else {
            return None;
        };

        total += (s as i128) * (val as i128);
    }

    if total < 0 {
        None
    } else {
        Some(total as u64)
    }
}

pub fn compile_section<B: MemoryBackend>(
    ast: &SectionAst,
    global_defines: &[(String, String)],
    existing_symbols: &HashMap<String, u64>,
    backend: &B,
) -> EngineResult<CompiledSection> {
    let module_base = backend.module_base("DWORIGINS.exe")?;

    let mut defines: HashMap<String, String> = HashMap::new();
    for (k, v) in global_defines {
        defines.insert(k.clone(), v.clone());
    }
    for (k, v) in &ast.local_defines {
        defines.insert(k.clone(), v.clone());
    }

    let mut symbols = existing_symbols.clone();

    // 1. Resolve all AOB scans
    for aob in &ast.aobs {
        let expanded_pat = expand_defines(&aob.pattern, &defines);
        let pat_bytes = parse_aob_pattern(&expanded_pat)?;
        let found_addr = backend.scan_aob(&aob.module, &pat_bytes)?;
        symbols.insert(aob.symbol.clone(), found_addr);
    }

    // 2. Verify ALL assert(...) checks BEFORE allocating caves or patching anything
    for req in &ast.asserts {
        let addr_str = expand_defines(&req.addr_expr, &defines);
        let bytes_str = expand_defines(&req.expected_hex, &defines);
        let target_addr =
            eval_address_expr(&addr_str, module_base, &symbols).ok_or_else(|| {
                EngineError::Assembler {
                    context: "assert".to_string(),
                    message: format!("unable to resolve assert target '{addr_str}'"),
                }
            })?;
        let expected = parse_hex_byte_list(&bytes_str)?;
        if !backend.is_dry_run() && !expected.is_empty() {
            let actual = backend.read_bytes(target_addr, expected.len())?;
            if actual != expected {
                return Err(EngineError::AssertMismatch {
                    target: addr_str,
                    address: target_addr,
                    expected: format_hex(&expected),
                    actual: format_hex(&actual),
                });
            }
        }
    }

    // 3. Allocate all requested code/data caves within +/-2GB of near_addr (default DWORIGINS.exe base)
    let mut caves = Vec::with_capacity(ast.allocs.len());
    let mut cave_names: HashSet<String> = HashSet::new();
    for req in &ast.allocs {
        let near_addr = if let Some(ref expr) = req.near_addr_expr {
            let expanded = expand_defines(expr, &defines);
            eval_address_expr(&expanded, module_base, &symbols).unwrap_or(module_base)
        } else {
            module_base
        };
        let addr = backend.alloc_near(near_addr, req.size)?;
        symbols.insert(req.name.clone(), addr);
        cave_names.insert(req.name.clone());
        caves.push(AllocatedCaveInfo {
            name: req.name.clone(),
            address: addr,
            size: req.size,
            near_addr,
        });
    }

    // 4. Expand lines and group into placement blocks
    let declared_labels: HashSet<String> = ast.labels.iter().cloned().collect();

    #[derive(Clone)]
    enum RawStmt {
        Label(String),
        Instr(String),
    }

    struct RawBlock {
        label: String,
        base_addr: u64,
        is_cave: bool,
        stmts: Vec<RawStmt>,
    }

    let mut raw_blocks: Vec<RawBlock> = Vec::new();
    for raw_line in &ast.lines {
        let expanded = expand_defines(raw_line, &defines);
        let line = expanded.trim();
        if line.is_empty() {
            continue;
        }
        if let Some(lbl_raw) = line.strip_suffix(':') {
            let lbl = lbl_raw.trim();
            let is_declared_local = declared_labels.contains(lbl)
                && !cave_names.contains(lbl)
                && !ast.aobs.iter().any(|a| a.symbol == lbl);
            if !is_declared_local {
                if let Some(addr) = eval_address_expr(lbl, module_base, &symbols) {
                    let root_name = lbl.split(['+', '-']).next().unwrap_or(lbl).trim();
                    let is_cave = cave_names.contains(root_name)
                        || caves.iter().any(|c| addr >= c.address && addr < c.address + c.size as u64);
                    raw_blocks.push(RawBlock {
                        label: lbl.to_string(),
                        base_addr: addr,
                        is_cave,
                        stmts: Vec::new(),
                    });
                    continue;
                }
            }
            if let Some(cur) = raw_blocks.last_mut() {
                cur.stmts.push(RawStmt::Label(lbl.to_string()));
                continue;
            }
            return Err(EngineError::Assembler {
                context: lbl.to_string(),
                message: format!("label '{lbl}:' appeared outside any placement block"),
            });
        } else {
            let cur = raw_blocks.last_mut().ok_or_else(|| EngineError::Assembler {
                context: line.to_string(),
                message: format!("instruction '{line}' appeared before any placement address:"),
            })?;
            cur.stmts.push(RawStmt::Instr(line.to_string()));
        }
    }

    // 5. Multi-pass fixed-point assembly (up to 4 passes for rel8/rel32 stabilization)
    let mut label_addrs: HashMap<String, u64> = HashMap::new();
    let mut compiled_blocks: Vec<CompiledBlock> = Vec::new();

    for pass in 0..4 {
        let prev_labels = label_addrs.clone();
        compiled_blocks.clear();

        for blk in &raw_blocks {
            let mut asm = CodeAssembler::new(64).map_err(|e| EngineError::Assembler {
                context: blk.label.clone(),
                message: e.to_string(),
            })?;

            let mut label_instr_indices: Vec<(String, usize)> = Vec::new();
            let mut rip_fixups: Vec<(usize, u64)> = Vec::new();
            let mut instr_count = 0usize;

            for stmt in &blk.stmts {
                match stmt {
                    RawStmt::Label(lbl) => {
                        label_instr_indices.push((lbl.clone(), instr_count));
                    }
                    RawStmt::Instr(line) => {
                        emit_instruction(
                            &mut asm,
                            line,
                            blk.base_addr,
                            module_base,
                            &symbols,
                            &label_addrs,
                            pass == 0,
                            &mut rip_fixups,
                        )
                        .map_err(|msg| EngineError::Assembler {
                            context: format!("{} -> {}", blk.label, line),
                            message: msg,
                        })?;
                        instr_count = asm.instructions().len();
                    }
                }
            }

            let mut instrs = asm.take_instructions();
            for &(idx, abs_addr) in &rip_fixups {
                if let Some(ins) = instrs.get_mut(idx) {
                    ins.set_memory_base(iced_x86::Register::RIP);
                    ins.set_memory_index(iced_x86::Register::None);
                    ins.set_memory_displ_size(1);
                    ins.set_memory_displacement64(abs_addr);
                }
            }

            let encoded = iced_x86::BlockEncoder::encode(
                64,
                iced_x86::InstructionBlock::new(&instrs, blk.base_addr),
                iced_x86::BlockEncoderOptions::NONE,
            )
            .map_err(|e| EngineError::Assembler {
                context: blk.label.clone(),
                message: format!("iced-x86 encode failed at 0x{:X}: {e}", blk.base_addr),
            })?;
            let bytes = encoded.code_buffer;

            if !label_instr_indices.is_empty() {
                let mut cursor = 0usize;
                let mut idx_to_offset = Vec::with_capacity(instrs.len() + 1);
                for ins in &instrs {
                    idx_to_offset.push(cursor);
                    if ins.code() == iced_x86::Code::DeclareByte {
                        cursor += ins.declare_data_len();
                    } else if cursor < bytes.len() {
                        let mut dec = Decoder::with_ip(
                            64,
                            &bytes[cursor..],
                            blk.base_addr + cursor as u64,
                            DecoderOptions::NONE,
                        );
                        let d = dec.decode();
                        cursor += d.len().max(1);
                    }
                }
                idx_to_offset.push(bytes.len());

                for (lbl, idx) in &label_instr_indices {
                    let off = idx_to_offset.get(*idx).copied().unwrap_or(bytes.len());
                    label_addrs.insert(lbl.clone(), blk.base_addr + off as u64);
                }
            }

            compiled_blocks.push(CompiledBlock {
                label: blk.label.clone(),
                address: blk.base_addr,
                bytes,
                is_cave: blk.is_cave,
            });
        }

        if pass >= 1 && label_addrs == prev_labels {
            break;
        }
    }

    // Export symbols
    let mut resolved_symbols = symbols;
    for (k, v) in label_addrs {
        resolved_symbols.insert(k, v);
    }

    Ok(CompiledSection {
        caves,
        blocks: compiled_blocks,
        resolved_symbols,
        registered_symbols: ast.register_symbols.clone(),
    })
}

fn format_hex(bytes: &[u8]) -> String {
    bytes
        .iter()
        .map(|b| format!("{b:02X}"))
        .collect::<Vec<_>>()
        .join(" ")
}

pub fn dry_run_inspect(script: &str) -> DryRunReport {
    let backend = DryRunMemoryBackend::default();
    let (prepared, _) = crate::re_engine::curated_hooks::redirect_pe_header_flags(script);
    let sections = match parse_script_sections(&prepared) {
        Ok(s) => s,
        Err(e) => {
            return DryRunReport {
                success: false,
                error: Some(e.to_string()),
                aobs: vec![],
                asserts: vec![],
                caves: vec![],
                blocks: vec![],
                registered_symbols: vec![],
            };
        }
    };

    let mut syms = HashMap::new();
    syms.insert(
        crate::re_engine::curated_hooks::PE_FLAGS_SYMBOL.to_string(),
        backend.base + 0x1000_0000,
    );
    match compile_section(&sections.enable, &sections.global_defines, &syms, &backend) {
        Ok(compiled) => {
            let blocks = compiled
                .blocks
                .into_iter()
                .map(|b| {
                    let disassembly = disassemble_bytes(b.address, &b.bytes);
                    DryRunBlockPreview {
                        label: b.label,
                        address: format!("0x{:012X}", b.address),
                        is_cave: b.is_cave,
                        byte_count: b.bytes.len(),
                        raw_hex: format_hex(&b.bytes),
                        disassembly,
                    }
                })
                .collect();

            DryRunReport {
                success: true,
                error: None,
                aobs: sections.enable.aobs,
                asserts: sections.enable.asserts,
                caves: compiled.caves,
                blocks,
                registered_symbols: compiled.registered_symbols,
            }
        }
        Err(e) => DryRunReport {
            success: false,
            error: Some(e.to_string()),
            aobs: sections.enable.aobs,
            asserts: sections.enable.asserts,
            caves: vec![],
            blocks: vec![],
            registered_symbols: vec![],
        },
    }
}

pub fn disassemble_bytes(base_ip: u64, bytes: &[u8]) -> Vec<DisasmLine> {
    if bytes.is_empty() {
        return Vec::new();
    }
    let mut decoder = Decoder::with_ip(64, bytes, base_ip, DecoderOptions::NONE);
    let mut formatter = IntelFormatter::new();
    formatter.options_mut().set_uppercase_hex(true);
    formatter.options_mut().set_space_after_operand_separator(false);

    let mut out = Vec::new();
    let mut output = String::new();
    let mut instr = iced_x86::Instruction::default();

    while decoder.can_decode() {
        decoder.decode_out(&mut instr);
        output.clear();
        formatter.format(&instr, &mut output);
        let start = (instr.ip() - base_ip) as usize;
        let end = (start + instr.len()).min(bytes.len());
        out.push(DisasmLine {
            address: format!("0x{:X}", instr.ip()),
            bytes_hex: format_hex(&bytes[start..end]),
            mnemonic: output.clone(),
        });
    }
    out
}

#[derive(Copy, Clone, PartialEq, Eq)]
enum MemSize {
    Unspecified,
    Byte,
    Word,
    Dword,
    Qword,
    Xmmword,
}

enum Operand {
    Reg64(AsmRegister64),
    Reg32(AsmRegister32),
    Reg16(AsmRegister16),
    Reg8(AsmRegister8),
    Xmm(AsmRegisterXmm),
    Mem(MemSize, AsmMemoryOperand, Option<u64>),
    Imm(i64, usize),
    Sym,
}

fn emit_instruction(
    asm: &mut CodeAssembler,
    line: &str,
    block_base: u64,
    module_base: u64,
    symbols: &HashMap<String, u64>,
    label_addrs: &HashMap<String, u64>,
    first_pass: bool,
    rip_fixups: &mut Vec<(usize, u64)>,
) -> Result<(), String> {
    let trimmed = line.trim();
    let (mn_raw, ops_str) = match trimmed.split_once(char::is_whitespace) {
        Some((m, rest)) => (m.trim(), rest.trim()),
        None => (trimmed, ""),
    };
    let mn = mn_raw.to_ascii_lowercase();

    if mn == "db" {
        let bytes = parse_hex_byte_list(ops_str).map_err(|e| e.to_string())?;
        asm.db(&bytes).map_err(|e| e.to_string())?;
        return Ok(());
    }

    if mn == "nop" {
        if ops_str.is_empty() {
            asm.nop().map_err(|e| e.to_string())?;
            return Ok(());
        }
        if ops_str.to_ascii_lowercase().contains("dword") {
            // nop dword ptr [rax+rax+00] -> 0F 1F 44 00 00
            asm.db(&[0x0F, 0x1F, 0x44, 0x00, 0x00])
                .map_err(|e| e.to_string())?;
            return Ok(());
        }
        let count = ops_str
            .parse::<usize>()
            .map_err(|_| format!("invalid nop count '{ops_str}'"))?;
        for _ in 0..count {
            asm.nop().map_err(|e| e.to_string())?;
        }
        return Ok(());
    }

    let op_strs = if ops_str.is_empty() {
        Vec::new()
    } else {
        split_args_respecting_quotes(ops_str)
    };

    // Branch / Call instructions
    if matches!(
        mn.as_str(),
        "jmp" | "je" | "jne" | "ja" | "jna" | "jb" | "jbe" | "jae" | "jg" | "jge" | "jl" | "jle" | "call"
    ) {
        if op_strs.len() != 1 {
            return Err(format!("{mn} expects 1 operand, got {}", op_strs.len()));
        }
        let target_str = op_strs[0].trim();
        let target_ip = resolve_jump_target(
            target_str,
            block_base,
            module_base,
            symbols,
            label_addrs,
            first_pass,
        )?;
        match mn.as_str() {
            "jmp" => asm.jmp(target_ip).map_err(|e| e.to_string())?,
            "je" => asm.je(target_ip).map_err(|e| e.to_string())?,
            "jne" => asm.jne(target_ip).map_err(|e| e.to_string())?,
            "ja" => asm.ja(target_ip).map_err(|e| e.to_string())?,
            "jna" => asm.jna(target_ip).map_err(|e| e.to_string())?,
            "jb" => asm.jb(target_ip).map_err(|e| e.to_string())?,
            "jbe" => asm.jbe(target_ip).map_err(|e| e.to_string())?,
            "jae" => asm.jae(target_ip).map_err(|e| e.to_string())?,
            "jg" => asm.jg(target_ip).map_err(|e| e.to_string())?,
            "jge" => asm.jge(target_ip).map_err(|e| e.to_string())?,
            "jl" => asm.jl(target_ip).map_err(|e| e.to_string())?,
            "jle" => asm.jle(target_ip).map_err(|e| e.to_string())?,
            "call" => asm.call(target_ip).map_err(|e| e.to_string())?,
            _ => unreachable!(),
        }
        return Ok(());
    }

    let mut ops = Vec::with_capacity(op_strs.len());
    let instr_idx = asm.instructions().len();
    for s in &op_strs {
        let op = parse_operand(asm, s, module_base, symbols)?;
        if let Operand::Mem(_, _, Some(rip_target)) = op {
            rip_fixups.push((instr_idx, rip_target));
        }
        ops.push(op);
    }

    match (mn.as_str(), ops.as_slice()) {
        // PUSH / POP (promote 32-bit push/pop eax -> rax for x86_64)
        ("push", [Operand::Reg64(r)]) => asm.push(*r).map_err(|e| e.to_string()),
        ("push", [Operand::Reg32(r)]) => {
            let r64 = promote_r32_to_r64(*r);
            asm.push(r64).map_err(|e| e.to_string())
        }
        ("pop", [Operand::Reg64(r)]) => asm.pop(*r).map_err(|e| e.to_string()),
        ("pop", [Operand::Reg32(r)]) => {
            let r64 = promote_r32_to_r64(*r);
            asm.pop(r64).map_err(|e| e.to_string())
        }

        // MOV
        ("mov", [Operand::Reg64(d), Operand::Reg64(s)]) => asm.mov(*d, *s).map_err(|e| e.to_string()),
        ("mov", [Operand::Reg32(d), Operand::Reg32(s)]) => asm.mov(*d, *s).map_err(|e| e.to_string()),
        ("mov", [Operand::Reg16(d), Operand::Reg16(s)]) => asm.mov(*d, *s).map_err(|e| e.to_string()),
        ("mov", [Operand::Reg8(d), Operand::Reg8(s)]) => asm.mov(*d, *s).map_err(|e| e.to_string()),
        ("mov", [Operand::Reg64(d), Operand::Mem(_, m, _)]) => {
            asm.mov(*d, qword_ptr(*m)).map_err(|e| e.to_string())
        }
        ("mov", [Operand::Reg32(d), Operand::Mem(_, m, _)]) => {
            asm.mov(*d, dword_ptr(*m)).map_err(|e| e.to_string())
        }
        ("mov", [Operand::Reg16(d), Operand::Mem(_, m, _)]) => {
            asm.mov(*d, word_ptr(*m)).map_err(|e| e.to_string())
        }
        ("mov", [Operand::Reg8(d), Operand::Mem(_, m, _)]) => {
            asm.mov(*d, byte_ptr(*m)).map_err(|e| e.to_string())
        }
        ("mov", [Operand::Mem(_, m, _), Operand::Reg64(s)]) => {
            asm.mov(qword_ptr(*m), *s).map_err(|e| e.to_string())
        }
        ("mov", [Operand::Mem(_, m, _), Operand::Reg32(s)]) => {
            asm.mov(dword_ptr(*m), *s).map_err(|e| e.to_string())
        }
        ("mov", [Operand::Mem(_, m, _), Operand::Reg16(s)]) => {
            asm.mov(word_ptr(*m), *s).map_err(|e| e.to_string())
        }
        ("mov", [Operand::Mem(_, m, _), Operand::Reg8(s)]) => {
            asm.mov(byte_ptr(*m), *s).map_err(|e| e.to_string())
        }
        ("mov", [Operand::Reg64(d), Operand::Imm(v, _)]) => {
            asm.mov(*d, *v as u64).map_err(|e| e.to_string())
        }
        ("mov", [Operand::Reg32(d), Operand::Imm(v, _)]) => {
            asm.mov(*d, *v as u32).map_err(|e| e.to_string())
        }
        ("mov", [Operand::Reg16(d), Operand::Imm(v, _)]) => {
            asm.mov(*d, (*v as u16) as u32).map_err(|e| e.to_string())
        }
        ("mov", [Operand::Reg8(d), Operand::Imm(v, _)]) => {
            asm.mov(*d, (*v as u8) as u32).map_err(|e| e.to_string())
        }
        ("mov", [Operand::Mem(sz, m, _), Operand::Imm(v, _)]) => match sz {
            MemSize::Byte => asm.mov(byte_ptr(*m), *v as i32).map_err(|e| e.to_string()),
            MemSize::Word => asm.mov(word_ptr(*m), *v as i32).map_err(|e| e.to_string()),
            MemSize::Qword => asm.mov(qword_ptr(*m), *v as i32).map_err(|e| e.to_string()),
            MemSize::Dword | MemSize::Unspecified => {
                asm.mov(dword_ptr(*m), *v as i32).map_err(|e| e.to_string())
            }
            MemSize::Xmmword => Err("cannot mov immediate into xmmword".to_string()),
        },

        // MOVSX / MOVSXD / MOVZX
        ("movsx", [Operand::Reg32(d), Operand::Mem(sz, m, _)]) => match sz {
            MemSize::Byte => asm.movsx(*d, byte_ptr(*m)).map_err(|e| e.to_string()),
            MemSize::Word | MemSize::Unspecified => {
                asm.movsx(*d, word_ptr(*m)).map_err(|e| e.to_string())
            }
            _ => Err("unsupported movsx source size".to_string()),
        },
        ("movsx", [Operand::Reg64(d), Operand::Mem(sz, m, _)]) => match sz {
            MemSize::Byte => asm.movsx(*d, byte_ptr(*m)).map_err(|e| e.to_string()),
            MemSize::Word => asm.movsx(*d, word_ptr(*m)).map_err(|e| e.to_string()),
            MemSize::Dword | MemSize::Unspecified => {
                asm.movsxd(*d, dword_ptr(*m)).map_err(|e| e.to_string())
            }
            _ => Err("unsupported movsx source size".to_string()),
        },
        ("movsxd", [Operand::Reg64(d), Operand::Reg32(s)]) => {
            asm.movsxd(*d, *s).map_err(|e| e.to_string())
        }
        ("movsxd", [Operand::Reg64(d), Operand::Mem(_, m, _)]) => {
            asm.movsxd(*d, dword_ptr(*m)).map_err(|e| e.to_string())
        }
        ("movzx", [Operand::Reg32(d), Operand::Mem(sz, m, _)]) => match sz {
            MemSize::Byte => asm.movzx(*d, byte_ptr(*m)).map_err(|e| e.to_string()),
            MemSize::Word | MemSize::Unspecified => {
                asm.movzx(*d, word_ptr(*m)).map_err(|e| e.to_string())
            }
            _ => Err("unsupported movzx source size".to_string()),
        },
        ("movzx", [Operand::Reg64(d), Operand::Mem(sz, m, _)]) => match sz {
            MemSize::Byte => asm.movzx(*d, byte_ptr(*m)).map_err(|e| e.to_string()),
            MemSize::Word | MemSize::Unspecified => {
                asm.movzx(*d, word_ptr(*m)).map_err(|e| e.to_string())
            }
            _ => Err("unsupported movzx source size".to_string()),
        },

        // CMP
        ("cmp", [Operand::Reg64(a), Operand::Reg64(b)]) => asm.cmp(*a, *b).map_err(|e| e.to_string()),
        ("cmp", [Operand::Reg32(a), Operand::Reg32(b)]) => asm.cmp(*a, *b).map_err(|e| e.to_string()),
        ("cmp", [Operand::Reg64(a), Operand::Imm(v, _)]) => {
            asm.cmp(*a, *v as i32).map_err(|e| e.to_string())
        }
        ("cmp", [Operand::Reg32(a), Operand::Imm(v, _)]) => {
            asm.cmp(*a, *v as i32).map_err(|e| e.to_string())
        }
        ("cmp", [Operand::Reg16(a), Operand::Imm(v, _)]) => {
            asm.cmp(*a, *v as i32).map_err(|e| e.to_string())
        }
        ("cmp", [Operand::Reg8(a), Operand::Imm(v, _)]) => {
            asm.cmp(*a, *v as i32).map_err(|e| e.to_string())
        }
        ("cmp", [Operand::Reg32(a), Operand::Mem(_, m, _)]) => {
            asm.cmp(*a, dword_ptr(*m)).map_err(|e| e.to_string())
        }
        ("cmp", [Operand::Reg64(a), Operand::Mem(_, m, _)]) => {
            asm.cmp(*a, qword_ptr(*m)).map_err(|e| e.to_string())
        }
        ("cmp", [Operand::Mem(_, m, _), Operand::Reg64(b)]) => {
            asm.cmp(qword_ptr(*m), *b).map_err(|e| e.to_string())
        }
        ("cmp", [Operand::Mem(_, m, _), Operand::Reg32(b)]) => {
            asm.cmp(dword_ptr(*m), *b).map_err(|e| e.to_string())
        }
        ("cmp", [Operand::Mem(_, m, _), Operand::Reg16(b)]) => {
            asm.cmp(word_ptr(*m), *b).map_err(|e| e.to_string())
        }
        ("cmp", [Operand::Mem(_, m, _), Operand::Reg8(b)]) => {
            asm.cmp(byte_ptr(*m), *b).map_err(|e| e.to_string())
        }
        ("cmp", [Operand::Mem(sz, m, _), Operand::Imm(v, hex_len)]) => match sz {
            MemSize::Byte => asm.cmp(byte_ptr(*m), *v as i32).map_err(|e| e.to_string()),
            MemSize::Word => asm.cmp(word_ptr(*m), *v as i32).map_err(|e| e.to_string()),
            MemSize::Qword => asm.cmp(qword_ptr(*m), *v as i32).map_err(|e| e.to_string()),
            MemSize::Dword => asm.cmp(dword_ptr(*m), *v as i32).map_err(|e| e.to_string()),
            MemSize::Unspecified => {
                let _ = hex_len;
                asm.cmp(dword_ptr(*m), *v as i32).map_err(|e| e.to_string())
            }
            MemSize::Xmmword => Err("cannot cmp xmmword with immediate".to_string()),
        },

        // TEST
        ("test", [Operand::Reg64(a), Operand::Reg64(b)]) => asm.test(*a, *b).map_err(|e| e.to_string()),
        ("test", [Operand::Reg32(a), Operand::Reg32(b)]) => asm.test(*a, *b).map_err(|e| e.to_string()),
        ("test", [Operand::Reg32(a), Operand::Imm(v, _)]) => {
            asm.test(*a, *v as u32).map_err(|e| e.to_string())
        }
        ("test", [Operand::Mem(sz, m, _), Operand::Imm(v, _)]) => match sz {
            MemSize::Byte => asm.test(byte_ptr(*m), *v as i32).map_err(|e| e.to_string()),
            MemSize::Word => asm.test(word_ptr(*m), *v as i32).map_err(|e| e.to_string()),
            MemSize::Qword => asm.test(qword_ptr(*m), *v as i32).map_err(|e| e.to_string()),
            _ => asm.test(dword_ptr(*m), *v as i32).map_err(|e| e.to_string()),
        },

        // LEA
        ("lea", [Operand::Reg64(d), Operand::Mem(_, m, _)]) => {
            asm.lea(*d, ptr(*m)).map_err(|e| e.to_string())
        }
        ("lea", [Operand::Reg32(d), Operand::Mem(_, m, _)]) => {
            asm.lea(*d, ptr(*m)).map_err(|e| e.to_string())
        }

        // ADD / XOR / SHL / IMUL / CMOVBE
        ("add", [Operand::Reg64(a), Operand::Reg64(b)]) => asm.add(*a, *b).map_err(|e| e.to_string()),
        ("add", [Operand::Reg32(a), Operand::Reg32(b)]) => asm.add(*a, *b).map_err(|e| e.to_string()),
        ("add", [Operand::Reg64(a), Operand::Imm(v, _)]) => {
            asm.add(*a, *v as i32).map_err(|e| e.to_string())
        }
        ("add", [Operand::Reg32(a), Operand::Imm(v, _)]) => {
            asm.add(*a, *v as i32).map_err(|e| e.to_string())
        }
        ("xor", [Operand::Reg64(a), Operand::Reg64(b)]) => asm.xor(*a, *b).map_err(|e| e.to_string()),
        ("xor", [Operand::Reg32(a), Operand::Reg32(b)]) => asm.xor(*a, *b).map_err(|e| e.to_string()),
        ("shl", [Operand::Reg32(a), Operand::Imm(v, _)]) => {
            asm.shl(*a, *v as u32).map_err(|e| e.to_string())
        }
        ("shl", [Operand::Reg64(a), Operand::Imm(v, _)]) => {
            asm.shl(*a, *v as u32).map_err(|e| e.to_string())
        }
        ("imul", [Operand::Reg64(d), Operand::Reg64(s), Operand::Imm(v, _)]) => {
            asm.imul_3(*d, *s, *v as i32).map_err(|e| e.to_string())
        }
        ("imul", [Operand::Reg32(d), Operand::Reg32(s), Operand::Imm(v, _)]) => {
            asm.imul_3(*d, *s, *v as i32).map_err(|e| e.to_string())
        }
        ("cmovbe", [Operand::Reg64(d), Operand::Reg64(s)]) => {
            asm.cmovbe(*d, *s).map_err(|e| e.to_string())
        }
        ("cmovbe", [Operand::Reg32(d), Operand::Reg32(s)]) => {
            asm.cmovbe(*d, *s).map_err(|e| e.to_string())
        }

        // SSE / XMM instructions
        ("movss", [Operand::Xmm(d), Operand::Mem(_, m, _)]) => {
            asm.movss(*d, dword_ptr(*m)).map_err(|e| e.to_string())
        }
        ("movss", [Operand::Mem(_, m, _), Operand::Xmm(s)]) => {
            asm.movss(dword_ptr(*m), *s).map_err(|e| e.to_string())
        }
        ("movss", [Operand::Xmm(d), Operand::Xmm(s)]) => {
            asm.movss(*d, *s).map_err(|e| e.to_string())
        }
        ("movsd", [Operand::Xmm(d), Operand::Mem(_, m, _)]) => {
            asm.movsd_2(*d, qword_ptr(*m)).map_err(|e| e.to_string())
        }
        ("movsd", [Operand::Mem(_, m, _), Operand::Xmm(s)]) => {
            asm.movsd_2(qword_ptr(*m), *s).map_err(|e| e.to_string())
        }
        ("movaps", [Operand::Xmm(d), Operand::Mem(_, m, _)]) => {
            asm.movaps(*d, xmmword_ptr(*m)).map_err(|e| e.to_string())
        }
        ("movaps", [Operand::Mem(_, m, _), Operand::Xmm(s)]) => {
            asm.movaps(xmmword_ptr(*m), *s).map_err(|e| e.to_string())
        }
        ("movaps", [Operand::Xmm(d), Operand::Xmm(s)]) => {
            asm.movaps(*d, *s).map_err(|e| e.to_string())
        }
        ("movd", [Operand::Xmm(d), Operand::Mem(_, m, _)]) => {
            asm.movd(*d, dword_ptr(*m)).map_err(|e| e.to_string())
        }
        ("movd", [Operand::Xmm(d), Operand::Reg32(s)]) => {
            asm.movd(*d, *s).map_err(|e| e.to_string())
        }
        ("addss", [Operand::Xmm(d), Operand::Mem(_, m, _)]) => {
            asm.addss(*d, dword_ptr(*m)).map_err(|e| e.to_string())
        }
        ("addss", [Operand::Xmm(d), Operand::Xmm(s)]) => {
            asm.addss(*d, *s).map_err(|e| e.to_string())
        }
        ("subss", [Operand::Xmm(d), Operand::Mem(_, m, _)]) => {
            asm.subss(*d, dword_ptr(*m)).map_err(|e| e.to_string())
        }
        ("subss", [Operand::Xmm(d), Operand::Xmm(s)]) => {
            asm.subss(*d, *s).map_err(|e| e.to_string())
        }
        ("mulss", [Operand::Xmm(d), Operand::Mem(_, m, _)]) => {
            asm.mulss(*d, dword_ptr(*m)).map_err(|e| e.to_string())
        }
        ("mulss", [Operand::Xmm(d), Operand::Xmm(s)]) => {
            asm.mulss(*d, *s).map_err(|e| e.to_string())
        }
        ("comiss", [Operand::Xmm(d), Operand::Mem(_, m, _)]) => {
            asm.comiss(*d, dword_ptr(*m)).map_err(|e| e.to_string())
        }
        ("comiss", [Operand::Xmm(d), Operand::Xmm(s)]) => {
            asm.comiss(*d, *s).map_err(|e| e.to_string())
        }
        ("xorps", [Operand::Xmm(d), Operand::Xmm(s)]) => {
            asm.xorps(*d, *s).map_err(|e| e.to_string())
        }

        _ => Err(format!("unsupported instruction form: {trimmed}")),
    }
}

fn resolve_jump_target(
    target: &str,
    block_base: u64,
    module_base: u64,
    symbols: &HashMap<String, u64>,
    label_addrs: &HashMap<String, u64>,
    first_pass: bool,
) -> Result<u64, String> {
    if let Some(&addr) = label_addrs.get(target) {
        return Ok(addr);
    }
    if let Some((_, &addr)) = label_addrs
        .iter()
        .find(|(k, _)| k.eq_ignore_ascii_case(target))
    {
        return Ok(addr);
    }
    if let Some(addr) = eval_address_expr(target, module_base, symbols) {
        return Ok(addr);
    }
    if first_pass {
        // Placeholder within +/-2GB during pass 1 before forward local/cross-block label resolves
        return Ok(block_base.saturating_add(0x400));
    }
    Err(format!("unresolved branch target '{target}'"))
}

fn parse_operand(
    asm: &mut CodeAssembler,
    raw: &str,
    module_base: u64,
    symbols: &HashMap<String, u64>,
) -> Result<Operand, String> {
    let t = raw.trim();
    let tl = t.to_ascii_lowercase();

    if let Some(r) = parse_r64(&tl) {
        return Ok(Operand::Reg64(r));
    }
    if let Some(r) = parse_r32(&tl) {
        return Ok(Operand::Reg32(r));
    }
    if let Some(r) = parse_r16(&tl) {
        return Ok(Operand::Reg16(r));
    }
    if let Some(r) = parse_r8(&tl) {
        return Ok(Operand::Reg8(r));
    }
    if let Some(r) = parse_xmm(&tl) {
        return Ok(Operand::Xmm(r));
    }

    if let Some(bracket_start) = t.find('[') {
        let bracket_end = t
            .rfind(']')
            .ok_or_else(|| format!("unclosed '[' in operand '{t}'"))?;
        let prefix = t[..bracket_start].trim().to_ascii_lowercase();
        let mem_size = if prefix.is_empty() {
            MemSize::Unspecified
        } else if prefix.starts_with("byte") {
            MemSize::Byte
        } else if prefix.starts_with("word") {
            MemSize::Word
        } else if prefix.starts_with("dword") {
            MemSize::Dword
        } else if prefix.starts_with("qword") {
            MemSize::Qword
        } else if prefix.starts_with("xmmword") || prefix.starts_with("oword") {
            MemSize::Xmmword
        } else {
            return Err(format!("unknown memory size prefix '{prefix}' in '{t}'"));
        };

        let inner = &t[bracket_start + 1..bracket_end];
        let (mem_op, rip_target) = parse_mem_inner(asm, inner, module_base, symbols)?;
        return Ok(Operand::Mem(mem_size, mem_op, rip_target));
    }

    // Immediate hex (CE defaults bare numbers in AA to hex)
    let clean_imm = t
        .strip_prefix("0x")
        .or_else(|| t.strip_prefix("0X"))
        .or_else(|| t.strip_prefix('$'))
        .unwrap_or(t);
    if let Some(hex_body) = clean_imm.strip_prefix('-') {
        if let Ok(v) = u64::from_str_radix(hex_body, 16) {
            return Ok(Operand::Imm(-(v as i64), hex_body.len()));
        }
    } else if !clean_imm.is_empty() && clean_imm.bytes().all(|b| b.is_ascii_hexdigit()) {
        if let Ok(v) = u64::from_str_radix(clean_imm, 16) {
            return Ok(Operand::Imm(v as i64, clean_imm.len()));
        }
    }

    if let Some(addr) = eval_address_expr(t, module_base, symbols) {
        return Ok(Operand::Imm(addr as i64, 16));
    }

    Ok(Operand::Sym)
}

fn parse_mem_inner(
    asm: &mut CodeAssembler,
    inner: &str,
    module_base: u64,
    symbols: &HashMap<String, u64>,
) -> Result<(AsmMemoryOperand, Option<u64>), String> {
    let trimmed = inner.trim();

    // First check if entire `[...]` resolves to an absolute address / symbol expression (e.g. [mxfs], [atk+20], [DWORIGINS.exe+28]).
    // Use a synthetic RIP-base CodeLabel so CodeAssembler selects ModRM [rip+rel32] instead of x86 moffs (A0..A3) for al/ax/eax/rax.
    if let Some(abs_addr) = eval_address_expr(trimmed, module_base, symbols) {
        let rip_lbl = asm.create_label();
        return Ok((ptr(rip_lbl).into(), Some(abs_addr)));
    }

    // Parse register-based SIB + displacement: [base + index*scale + disp]
    let mut parts: Vec<(i64, String)> = Vec::new();
    let mut cur = String::new();
    let mut sign: i64 = 1;
    for c in trimmed.chars() {
        if c == '+' || c == '-' {
            if !cur.trim().is_empty() {
                parts.push((sign, cur.trim().to_string()));
                cur.clear();
            }
            sign = if c == '+' { 1 } else { -1 };
        } else {
            cur.push(c);
        }
    }
    if !cur.trim().is_empty() {
        parts.push((sign, cur.trim().to_string()));
    }

    let mut base_reg: Option<AsmRegister64> = None;
    let mut index_reg: Option<(AsmRegister64, i32)> = None;
    let mut disp: i64 = 0;

    for (s, term) in parts {
        if let Some((reg_str, scale_str)) = term.split_once('*') {
            if s < 0 {
                return Err(format!("negative scaled index in '[{trimmed}]'"));
            }
            let r = parse_any_gpr_promoted_64(reg_str.trim())
                .ok_or_else(|| format!("unknown index register '{reg_str}' in '[{trimmed}]'"))?;
            let scale = scale_str
                .trim()
                .parse::<i32>()
                .map_err(|_| format!("invalid SIB scale '{scale_str}'"))?;
            index_reg = Some((r, scale));
            continue;
        }

        if let Some(r) = parse_any_gpr_promoted_64(&term.to_ascii_lowercase()) {
            if s < 0 {
                return Err(format!("subtracted register in '[{trimmed}]'"));
            }
            if base_reg.is_none() {
                base_reg = Some(r);
            } else if index_reg.is_none() {
                index_reg = Some((r, 1));
            } else {
                return Err(format!("more than two registers in '[{trimmed}]'"));
            }
            continue;
        }

        // Hex displacement
        let hex_tok = term
            .strip_prefix("0x")
            .or_else(|| term.strip_prefix("0X"))
            .or_else(|| term.strip_prefix('$'))
            .unwrap_or(&term);
        let v = i64::from_str_radix(hex_tok, 16)
            .map_err(|_| format!("invalid memory term '{term}' in '[{trimmed}]'"))?;
        disp = disp.wrapping_add(s * v);
    }

    let mut mem: AsmMemoryOperand = match (base_reg, index_reg) {
        (Some(b), Some((idx, scale))) => match scale {
            1 => b + idx,
            2 => b + idx * 2,
            4 => b + idx * 4,
            8 => b + idx * 8,
            _ => return Err(format!("invalid SIB scale {scale} in '[{trimmed}]'")),
        },
        (Some(b), None) => b.into(),
        (None, Some((idx, scale))) => match scale {
            1 => idx.into(),
            2 => idx * 2,
            4 => idx * 4,
            8 => idx * 8,
            _ => return Err(format!("invalid SIB scale {scale} in '[{trimmed}]'")),
        },
        (None, None) => {
            let rip_lbl = asm.create_label();
            return Ok((ptr(rip_lbl).into(), Some(disp as u64)));
        }
    };

    if disp != 0 {
        let disp_i32 = i32::try_from(disp)
            .map_err(|_| format!("displacement 0x{disp:X} exceeds i32 in '[{trimmed}]'"))?;
        mem = mem + disp_i32;
    }
    Ok((mem, None))
}

fn parse_any_gpr_promoted_64(s: &str) -> Option<AsmRegister64> {
    let lower = s.trim().to_ascii_lowercase();
    if let Some(r) = parse_r64(&lower) {
        return Some(r);
    }
    parse_r32(&lower).map(promote_r32_to_r64)
}

fn promote_r32_to_r64(r: AsmRegister32) -> AsmRegister64 {
    if r == eax { rax }
    else if r == ebx { rbx }
    else if r == ecx { rcx }
    else if r == edx { rdx }
    else if r == esi { rsi }
    else if r == edi { rdi }
    else if r == ebp { rbp }
    else if r == esp { rsp }
    else if r == r8d { r8 }
    else if r == r9d { r9 }
    else if r == r10d { r10 }
    else if r == r11d { r11 }
    else if r == r12d { r12 }
    else if r == r13d { r13 }
    else if r == r14d { r14 }
    else { r15 }
}

fn parse_r64(s: &str) -> Option<AsmRegister64> {
    Some(match s {
        "rax" => rax,
        "rbx" => rbx,
        "rcx" => rcx,
        "rdx" => rdx,
        "rsi" => rsi,
        "rdi" => rdi,
        "rbp" => rbp,
        "rsp" => rsp,
        "r8" => r8,
        "r9" => r9,
        "r10" => r10,
        "r11" => r11,
        "r12" => r12,
        "r13" => r13,
        "r14" => r14,
        "r15" => r15,
        _ => return None,
    })
}

fn parse_r32(s: &str) -> Option<AsmRegister32> {
    Some(match s {
        "eax" => eax,
        "ebx" => ebx,
        "ecx" => ecx,
        "edx" => edx,
        "esi" => esi,
        "edi" => edi,
        "ebp" => ebp,
        "esp" => esp,
        "r8d" => r8d,
        "r9d" => r9d,
        "r10d" => r10d,
        "r11d" => r11d,
        "r12d" => r12d,
        "r13d" => r13d,
        "r14d" => r14d,
        "r15d" => r15d,
        _ => return None,
    })
}

fn parse_r16(s: &str) -> Option<AsmRegister16> {
    Some(match s {
        "ax" => ax,
        "bx" => bx,
        "cx" => cx,
        "dx" => dx,
        "si" => si,
        "di" => di,
        "bp" => bp,
        "sp" => sp,
        "r8w" => r8w,
        "r9w" => r9w,
        "r10w" => r10w,
        "r11w" => r11w,
        "r12w" => r12w,
        "r13w" => r13w,
        "r14w" => r14w,
        "r15w" => r15w,
        _ => return None,
    })
}

fn parse_r8(s: &str) -> Option<AsmRegister8> {
    Some(match s {
        "al" => al,
        "bl" => bl,
        "cl" => cl,
        "dl" => dl,
        "sil" => sil,
        "dil" => dil,
        "bpl" => bpl,
        "spl" => spl,
        "ah" => ah,
        "bh" => bh,
        "ch" => ch,
        "dh" => dh,
        "r8b" => r8b,
        "r9b" => r9b,
        "r10b" => r10b,
        "r11b" => r11b,
        "r12b" => r12b,
        "r13b" => r13b,
        "r14b" => r14b,
        "r15b" => r15b,
        _ => return None,
    })
}

fn parse_xmm(s: &str) -> Option<AsmRegisterXmm> {
    Some(match s {
        "xmm0" => xmm0,
        "xmm1" => xmm1,
        "xmm2" => xmm2,
        "xmm3" => xmm3,
        "xmm4" => xmm4,
        "xmm5" => xmm5,
        "xmm6" => xmm6,
        "xmm7" => xmm7,
        "xmm8" => xmm8,
        "xmm9" => xmm9,
        "xmm10" => xmm10,
        "xmm11" => xmm11,
        "xmm12" => xmm12,
        "xmm13" => xmm13,
        "xmm14" => xmm14,
        "xmm15" => xmm15,
        _ => return None,
    })
}
