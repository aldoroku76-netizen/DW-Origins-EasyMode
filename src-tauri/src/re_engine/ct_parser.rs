// DWOrigins Super — Created by Timotius | Copyright (c) 2026 Timotius. All Rights Reserved.

use serde::{Deserialize, Serialize};
use std::collections::HashMap;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ScriptCompat {
    Aob,
    StaticRva,
    Mixed,
    DataOnly,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CheatEntry {
    pub id: String,
    pub description: String,
    pub group_header: bool,
    pub color_bgr: Option<String>,
    pub color_rgb: Option<String>,
    pub writes_save_warning: bool,
    pub variable_type: Option<String>,
    pub assembler_script: Option<String>,
    pub address: Option<String>,
    pub offsets: Vec<String>,
    pub byte_length: Option<usize>,
    pub show_as_hex: bool,
    pub show_as_signed: bool,
    pub depth: usize,
    pub parent_id: Option<String>,
    pub root_group_id: String,
    pub child_ids: Vec<String>,
    pub compat: ScriptCompat,
    pub hook_count: usize,
}

#[allow(dead_code)]
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CheatCode {
    pub description: String,
    pub address_string: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CategorySummary {
    pub id: String,
    pub name: String,
    pub total_descendants: usize,
    pub script_count: usize,
    pub color_rgb: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TableStats {
    pub total_entries: usize,
    pub group_count: usize,
    pub script_count: usize,
    pub value_count: usize,
    pub aob_scripts: usize,
    pub static_rva_scripts: usize,
    pub mixed_scripts: usize,
    pub save_warning_entries: usize,
    pub parse_ms: f64,
    pub table_version: Option<String>,
}

#[allow(dead_code)]
#[derive(Debug, Clone)]
pub struct CheatTable {
    pub source_path: String,
    pub entries_in_order: Vec<CheatEntry>,
    pub entry_index: HashMap<String, usize>,
    pub root_ids: Vec<String>,
    pub categories: Vec<CategorySummary>,
    pub cheat_codes: Vec<CheatCode>,
    pub stats: TableStats,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CheatEntrySummary {
    pub id: String,
    pub description: String,
    pub group_header: bool,
    pub color_rgb: Option<String>,
    pub writes_save_warning: bool,
    pub variable_type: Option<String>,
    pub has_script: bool,
    pub address: Option<String>,
    pub offsets: Vec<String>,
    pub byte_length: Option<usize>,
    pub show_as_hex: bool,
    pub show_as_signed: bool,
    pub depth: usize,
    pub parent_id: Option<String>,
    pub root_group_id: String,
    pub child_ids: Vec<String>,
    pub compat: ScriptCompat,
    pub hook_count: usize,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ParsedTablePayload {
    pub source_path: String,
    pub entries: Vec<CheatEntrySummary>,
    pub root_ids: Vec<String>,
    pub categories: Vec<CategorySummary>,
    pub stats: TableStats,
}

impl CheatTable {
    pub fn to_payload(&self) -> ParsedTablePayload {
        let entries = self
            .entries_in_order
            .iter()
            .map(|e| CheatEntrySummary {
                id: e.id.clone(),
                description: e.description.clone(),
                group_header: e.group_header,
                color_rgb: e.color_rgb.clone(),
                writes_save_warning: e.writes_save_warning,
                variable_type: e.variable_type.clone(),
                has_script: e.assembler_script.is_some(),
                address: e.address.clone(),
                offsets: e.offsets.clone(),
                byte_length: e.byte_length,
                show_as_hex: e.show_as_hex,
                show_as_signed: e.show_as_signed,
                depth: e.depth,
                parent_id: e.parent_id.clone(),
                root_group_id: e.root_group_id.clone(),
                child_ids: e.child_ids.clone(),
                compat: e.compat,
                hook_count: e.hook_count,
            })
            .collect();

        ParsedTablePayload {
            source_path: self.source_path.clone(),
            entries,
            root_ids: self.root_ids.clone(),
            categories: self.categories.clone(),
            stats: self.stats.clone(),
        }
    }

    pub fn get_entry(&self, id: &str) -> Option<&CheatEntry> {
        self.entry_index
            .get(id)
            .and_then(|&idx| self.entries_in_order.get(idx))
    }
}

fn starts_with_ignore_ascii_case(hay: &str, prefix: &str) -> bool {
    hay.get(..prefix.len())
        .map(|s| s.eq_ignore_ascii_case(prefix))
        .unwrap_or(false)
}

pub fn classify_script(script: &str) -> (ScriptCompat, usize) {
    let mut has_aob = false;
    let mut has_assert = false;
    let mut alloc_count = 0usize;

    for raw_line in script.lines() {
        let trimmed = raw_line.trim();
        if trimmed.is_empty() || trimmed.starts_with("//") {
            continue;
        }
        if starts_with_ignore_ascii_case(trimmed, "aobscanmodule(")
            || starts_with_ignore_ascii_case(trimmed, "aobscan(")
        {
            has_aob = true;
        } else if starts_with_ignore_ascii_case(trimmed, "assert(") {
            has_assert = true;
        } else if starts_with_ignore_ascii_case(trimmed, "alloc(") {
            alloc_count += 1;
        }
    }

    let compat = match (has_aob, has_assert) {
        (true, true) => ScriptCompat::Mixed,
        (true, false) => ScriptCompat::Aob,
        (false, _) => ScriptCompat::StaticRva,
    };
    (compat, alloc_count.max(1))
}

/// Evaluates an offset arithmetic expression such as `12B0+A0`, `+254`, `450`, or `-10`.
pub fn parse_ce_hex_expr(expr: &str) -> Option<i64> {
    let clean: String = expr.chars().filter(|c| !c.is_whitespace()).collect();
    if clean.is_empty() {
        return None;
    }

    let mut total: i64 = 0;
    let mut sign: i64 = 1;
    let mut i = 0;
    let bytes = clean.as_bytes();

    while i < bytes.len() {
        if bytes[i] == b'+' {
            sign = 1;
            i += 1;
            continue;
        } else if bytes[i] == b'-' {
            sign = -1;
            i += 1;
            continue;
        }
        let start = i;
        while i < bytes.len() && bytes[i] != b'+' && bytes[i] != b'-' {
            i += 1;
        }
        let token = &clean[start..i];
        let hex_token = token
            .strip_prefix("0x")
            .or_else(|| token.strip_prefix("0X"))
            .or_else(|| token.strip_prefix('$'))
            .unwrap_or(token);
        let val = i64::from_str_radix(hex_token, 16).ok()?;
        total = total.wrapping_add(sign * val);
    }

    Some(total)
}
