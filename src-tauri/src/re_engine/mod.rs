// DWOrigins Super — Created by Timotius | Copyright (c) 2026 Timotius. All Rights Reserved.

pub mod aa_engine;
pub mod ct_parser;
pub mod curated_catalog;
pub mod curated_hooks;
pub mod memory_rw;
pub mod process;
pub mod transaction;

#[cfg(test)]
mod tests;

use thiserror::Error;

#[derive(Debug, Error)]
pub enum EngineError {
    #[error("I/O error: {0}")]
    Io(#[from] std::io::Error),

    #[error("Target process DWORIGINS.exe is not attached")]
    NotAttached,

    #[error("Win32 API error ({op}): {message}")]
    Win32 { op: &'static str, message: String },

    #[error("AOB pattern not found for symbol '{symbol}': {pattern}")]
    AobNotFound { symbol: String, pattern: String },

    #[error("Assert mismatch at {target} (0x{address:X}): expected [{expected}], found [{actual}] — game version may mismatch")]
    AssertMismatch {
        target: String,
        address: u64,
        expected: String,
        actual: String,
    },

    #[error("Near-memory allocation failed within +/-2GB of 0x{near_addr:X} (size 0x{size:X})")]
    NearAllocFailed { near_addr: u64, size: usize },

    #[error("Auto Assembler error in '{context}': {message}")]
    Assembler { context: String, message: String },

    #[error("Pointer chain resolution failed for '{address}': {reason}")]
    PointerChain { address: String, reason: String },

    #[error("Entry not found: {0}")]
    EntryNotFound(String),

    #[error("Safe Mode blocked entry '{description}' because it writes to save data (CE red flag)")]
    SafeModeBlocked { description: String },
}

pub type EngineResult<T> = Result<T, EngineError>;
