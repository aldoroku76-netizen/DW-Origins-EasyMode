// DWOrigins Super — Created by Timotius | Copyright (c) 2026 Timotius. All Rights Reserved.

use crate::re_engine::aa_engine::{eval_address_expr, SymbolRegistry};
use crate::re_engine::ct_parser::{parse_ce_hex_expr, CheatEntry};
use crate::re_engine::process::ProcessManager;
use crate::re_engine::{EngineError, EngineResult};
use parking_lot::RwLock;
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::sync::Arc;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct EntryValueReadout {
    pub entry_id: String,
    pub resolved_address: Option<u64>,
    pub value: Option<String>,
    pub raw_hex: Option<String>,
    pub frozen: bool,
    pub error: Option<String>,
}

#[allow(dead_code)]
#[derive(Debug, Clone)]
pub struct FrozenEntry {
    pub entry_id: String,
    pub variable_type: String,
    pub address_expr: String,
    pub offsets: Vec<String>,
    pub byte_length: usize,
    pub value_bytes: Vec<u8>,
}

pub struct FreezeManager {
    frozen: RwLock<HashMap<String, FrozenEntry>>,
}

impl FreezeManager {
    pub fn new() -> Arc<Self> {
        Arc::new(Self {
            frozen: RwLock::new(HashMap::new()),
        })
    }

    pub fn set_frozen(&self, entry_id: &str, item: Option<FrozenEntry>) {
        let mut guard = self.frozen.write();
        if let Some(f) = item {
            guard.insert(entry_id.to_string(), f);
        } else {
            guard.remove(entry_id);
        }
    }

    pub fn is_frozen(&self, entry_id: &str) -> bool {
        self.frozen.read().contains_key(entry_id)
    }

    pub fn clear_all(&self) {
        self.frozen.write().clear();
    }

    pub fn snapshot(&self) -> Vec<FrozenEntry> {
        self.frozen.read().values().cloned().collect()
    }
}

/// Resolve a Cheat Engine `<Address>` + `<Offsets>` chain.
/// Cheat Engine stores `<Offsets>` bottom-to-top in XML, so we walk `offsets.iter().rev()`.
pub fn resolve_pointer_chain<F>(
    address_expr: &str,
    offsets: &[String],
    base_address: u64,
    symbols: &HashMap<String, u64>,
    mut read_u64_fn: F,
) -> EngineResult<u64>
where
    F: FnMut(u64) -> EngineResult<u64>,
{
    let initial_addr = eval_address_expr(address_expr, base_address, symbols).ok_or_else(|| {
        EngineError::PointerChain {
            address: address_expr.to_string(),
            reason: "symbol or base address not yet registered".to_string(),
        }
    })?;

    if offsets.is_empty() {
        return Ok(initial_addr);
    }

    let mut ptr_addr = initial_addr;
    let total = offsets.len();
    for (idx, off_str) in offsets.iter().rev().enumerate() {
        let ptr_val = read_u64_fn(ptr_addr)?;
        if ptr_val == 0 {
            return Err(EngineError::PointerChain {
                address: address_expr.to_string(),
                reason: format!("null pointer encountered at hop {} (0x{:X})", idx, ptr_addr),
            });
        }
        let off = parse_ce_hex_expr(off_str).ok_or_else(|| EngineError::PointerChain {
            address: address_expr.to_string(),
            reason: format!("invalid offset expression '{off_str}'"),
        })?;
        let next = if off >= 0 {
            ptr_val.wrapping_add(off as u64)
        } else {
            ptr_val.wrapping_sub((-off) as u64)
        };
        if idx + 1 == total {
            return Ok(next);
        }
        ptr_addr = next;
    }

    Ok(ptr_addr)
}

pub fn encode_value_bytes(
    var_type: &str,
    value_str: &str,
    as_hex: bool,
    byte_length: Option<usize>,
) -> EngineResult<Vec<u8>> {
    let trimmed = value_str.trim();
    match var_type {
        "Byte" => {
            let v: u8 = if as_hex {
                let s = trimmed.trim_start_matches("0x").trim_start_matches("0X");
                u8::from_str_radix(s, 16)
            } else if trimmed.starts_with('-') {
                let i: i8 = trimmed.parse().map_err(|_| EngineError::PointerChain {
                    address: var_type.to_string(),
                    reason: format!("invalid Byte value '{trimmed}'"),
                })?;
                Ok(i as u8)
            } else {
                trimmed.parse::<u8>()
            }
            .map_err(|_| EngineError::PointerChain {
                address: var_type.to_string(),
                reason: format!("invalid Byte value '{trimmed}'"),
            })?;
            Ok(vec![v])
        }
        "2 Bytes" => {
            let v: u16 = if as_hex {
                let s = trimmed.trim_start_matches("0x").trim_start_matches("0X");
                u16::from_str_radix(s, 16).map_err(|_| EngineError::PointerChain {
                    address: var_type.to_string(),
                    reason: format!("invalid hex 2 Bytes value '{trimmed}'"),
                })?
            } else if trimmed.starts_with('-') {
                let i: i16 = trimmed.parse().map_err(|_| EngineError::PointerChain {
                    address: var_type.to_string(),
                    reason: format!("invalid signed 2 Bytes value '{trimmed}'"),
                })?;
                i as u16
            } else {
                trimmed.parse::<u16>().map_err(|_| EngineError::PointerChain {
                    address: var_type.to_string(),
                    reason: format!("invalid 2 Bytes value '{trimmed}'"),
                })?
            };
            Ok(v.to_le_bytes().to_vec())
        }
        "4 Bytes" => {
            let v: u32 = if as_hex {
                let s = trimmed.trim_start_matches("0x").trim_start_matches("0X");
                u32::from_str_radix(s, 16).map_err(|_| EngineError::PointerChain {
                    address: var_type.to_string(),
                    reason: format!("invalid hex 4 Bytes value '{trimmed}'"),
                })?
            } else if trimmed.starts_with('-') {
                let i: i32 = trimmed.parse().map_err(|_| EngineError::PointerChain {
                    address: var_type.to_string(),
                    reason: format!("invalid signed 4 Bytes value '{trimmed}'"),
                })?;
                i as u32
            } else {
                trimmed.parse::<u32>().map_err(|_| EngineError::PointerChain {
                    address: var_type.to_string(),
                    reason: format!("invalid 4 Bytes value '{trimmed}'"),
                })?
            };
            Ok(v.to_le_bytes().to_vec())
        }
        "8 Bytes" => {
            let v: u64 = if as_hex {
                let s = trimmed.trim_start_matches("0x").trim_start_matches("0X");
                u64::from_str_radix(s, 16).map_err(|_| EngineError::PointerChain {
                    address: var_type.to_string(),
                    reason: format!("invalid hex 8 Bytes value '{trimmed}'"),
                })?
            } else if trimmed.starts_with('-') {
                let i: i64 = trimmed.parse().map_err(|_| EngineError::PointerChain {
                    address: var_type.to_string(),
                    reason: format!("invalid signed 8 Bytes value '{trimmed}'"),
                })?;
                i as u64
            } else {
                trimmed.parse::<u64>().map_err(|_| EngineError::PointerChain {
                    address: var_type.to_string(),
                    reason: format!("invalid 8 Bytes value '{trimmed}'"),
                })?
            };
            Ok(v.to_le_bytes().to_vec())
        }
        "Float" => {
            let f: f32 = if as_hex {
                let s = trimmed.trim_start_matches("0x").trim_start_matches("0X");
                let bits = u32::from_str_radix(s, 16).map_err(|_| EngineError::PointerChain {
                    address: var_type.to_string(),
                    reason: format!("invalid hex Float bits '{trimmed}'"),
                })?;
                f32::from_bits(bits)
            } else {
                trimmed.parse::<f32>().map_err(|_| EngineError::PointerChain {
                    address: var_type.to_string(),
                    reason: format!("invalid Float value '{trimmed}'"),
                })?
            };
            Ok(f.to_le_bytes().to_vec())
        }
        "Array of byte" => {
            let mut bytes = Vec::new();
            for tok in trimmed.split_whitespace() {
                let b = u8::from_str_radix(tok.trim_start_matches("0x"), 16).map_err(|_| {
                    EngineError::PointerChain {
                        address: var_type.to_string(),
                        reason: format!("invalid AOB byte '{tok}'"),
                    }
                })?;
                bytes.push(b);
            }
            if let Some(expected_len) = byte_length {
                if bytes.len() > expected_len {
                    bytes.truncate(expected_len);
                }
            }
            if bytes.is_empty() {
                return Err(EngineError::PointerChain {
                    address: var_type.to_string(),
                    reason: "empty Array of byte input".to_string(),
                });
            }
            Ok(bytes)
        }
        other => Err(EngineError::PointerChain {
            address: other.to_string(),
            reason: format!("unsupported VariableType '{other}'"),
        }),
    }
}

pub fn format_value_bytes(
    var_type: &str,
    bytes: &[u8],
    show_as_hex: bool,
    show_as_signed: bool,
) -> (String, String) {
    let raw_hex = bytes
        .iter()
        .map(|b| format!("{b:02X}"))
        .collect::<Vec<_>>()
        .join(" ");

    let formatted = match var_type {
        "Byte" if !bytes.is_empty() => {
            if show_as_hex {
                format!("{:02X}", bytes[0])
            } else if show_as_signed {
                format!("{}", bytes[0] as i8)
            } else {
                format!("{}", bytes[0])
            }
        }
        "2 Bytes" if bytes.len() >= 2 => {
            let v = u16::from_le_bytes([bytes[0], bytes[1]]);
            if show_as_hex {
                format!("{v:04X}")
            } else if show_as_signed {
                format!("{}", v as i16)
            } else {
                format!("{v}")
            }
        }
        "4 Bytes" if bytes.len() >= 4 => {
            let v = u32::from_le_bytes([bytes[0], bytes[1], bytes[2], bytes[3]]);
            if show_as_hex {
                format!("{v:08X}")
            } else if show_as_signed {
                format!("{}", v as i32)
            } else {
                format!("{v}")
            }
        }
        "8 Bytes" if bytes.len() >= 8 => {
            let v = u64::from_le_bytes(bytes[0..8].try_into().unwrap());
            if show_as_hex {
                format!("{v:016X}")
            } else if show_as_signed {
                format!("{}", v as i64)
            } else {
                format!("{v}")
            }
        }
        "Float" if bytes.len() >= 4 => {
            let f = f32::from_le_bytes([bytes[0], bytes[1], bytes[2], bytes[3]]);
            if show_as_hex {
                format!("{:08X}", f.to_bits())
            } else {
                format!("{f:.4}")
                    .trim_end_matches('0')
                    .trim_end_matches('.')
                    .to_string()
            }
        }
        "Array of byte" => raw_hex.clone(),
        _ => raw_hex.clone(),
    };

    (formatted, raw_hex)
}

pub fn var_type_byte_len(var_type: &str, byte_length: Option<usize>) -> usize {
    match var_type {
        "Byte" => 1,
        "2 Bytes" => 2,
        "4 Bytes" => 4,
        "8 Bytes" => 8,
        "Float" => 4,
        "Array of byte" => byte_length.unwrap_or(4).clamp(1, 256),
        _ => 4,
    }
}

pub fn read_entry_live(
    entry: &CheatEntry,
    proc: &ProcessManager,
    symbols: &SymbolRegistry,
    freeze_mgr: &FreezeManager,
) -> EntryValueReadout {
    let frozen = freeze_mgr.is_frozen(&entry.id);
    let Some(var_type) = entry.variable_type.as_deref() else {
        return EntryValueReadout {
            entry_id: entry.id.clone(),
            resolved_address: None,
            value: None,
            raw_hex: None,
            frozen,
            error: None,
        };
    };
    let Some(addr_expr) = entry.address.as_deref() else {
        return EntryValueReadout {
            entry_id: entry.id.clone(),
            resolved_address: None,
            value: None,
            raw_hex: None,
            frozen,
            error: None,
        };
    };

    if !proc.is_attached() {
        return EntryValueReadout {
            entry_id: entry.id.clone(),
            resolved_address: None,
            value: None,
            raw_hex: None,
            frozen,
            error: Some("Detached".to_string()),
        };
    }

    let sym_map = symbols.snapshot();
    let base = proc.base_address();
    let resolved = match resolve_pointer_chain(addr_expr, &entry.offsets, base, &sym_map, |a| {
        proc.read_u64(a)
    }) {
        Ok(addr) => addr,
        Err(err) => {
            return EntryValueReadout {
                entry_id: entry.id.clone(),
                resolved_address: None,
                value: None,
                raw_hex: None,
                frozen,
                error: Some(err.to_string()),
            };
        }
    };

    let len = var_type_byte_len(var_type, entry.byte_length);
    match proc.read_bytes(resolved, len) {
        Ok(bytes) => {
            let (formatted, raw_hex) =
                format_value_bytes(var_type, &bytes, entry.show_as_hex, entry.show_as_signed);
            EntryValueReadout {
                entry_id: entry.id.clone(),
                resolved_address: Some(resolved),
                value: Some(formatted),
                raw_hex: Some(raw_hex),
                frozen,
                error: None,
            }
        }
        Err(err) => EntryValueReadout {
            entry_id: entry.id.clone(),
            resolved_address: Some(resolved),
            value: None,
            raw_hex: None,
            frozen,
            error: Some(err.to_string()),
        },
    }
}

pub fn write_entry_live(
    entry: &CheatEntry,
    value_str: &str,
    as_hex: bool,
    proc: &ProcessManager,
    symbols: &SymbolRegistry,
) -> EngineResult<(u64, Vec<u8>)> {
    let var_type = entry
        .variable_type
        .as_deref()
        .ok_or_else(|| EngineError::EntryNotFound(entry.id.clone()))?;
    let addr_expr = entry
        .address
        .as_deref()
        .ok_or_else(|| EngineError::PointerChain {
            address: entry.id.clone(),
            reason: "entry has no Address".to_string(),
        })?;
    if !proc.is_attached() {
        return Err(EngineError::NotAttached);
    }

    let bytes = encode_value_bytes(var_type, value_str, as_hex, entry.byte_length)?;
    let sym_map = symbols.snapshot();
    let base = proc.base_address();
    let resolved = resolve_pointer_chain(addr_expr, &entry.offsets, base, &sym_map, |a| {
        proc.read_u64(a)
    })?;
    proc.write_bytes_protected(resolved, &bytes)?;
    Ok((resolved, bytes))
}

pub fn tick_frozen_entries(
    proc: &ProcessManager,
    symbols: &SymbolRegistry,
    freeze_mgr: &FreezeManager,
) {
    if !proc.is_attached() {
        return;
    }
    let items = freeze_mgr.snapshot();
    if items.is_empty() {
        return;
    }
    let sym_map = symbols.snapshot();
    let base = proc.base_address();
    for item in items {
        if let Ok(resolved) =
            resolve_pointer_chain(&item.address_expr, &item.offsets, base, &sym_map, |a| {
                proc.read_u64(a)
            })
        {
            let _ = proc.write_bytes_protected(resolved, &item.value_bytes);
        }
    }
}
