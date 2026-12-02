// DWOrigins Super — Created by Timotius | Copyright (c) 2026 Timotius. All Rights Reserved.

export type ScriptCompat = "aob" | "static_rva" | "mixed" | "data_only";
export type AttachState = "attached" | "waiting" | "detached";

export interface CheatEntrySummary {
  id: string;
  description: string;
  group_header: boolean;
  color_rgb: string | null;
  writes_save_warning: boolean;
  variable_type: string | null;
  has_script: boolean;
  address: string | null;
  offsets: string[];
  byte_length: number | null;
  show_as_hex: boolean;
  show_as_signed: boolean;
  depth: number;
  parent_id: string | null;
  root_group_id: string;
  child_ids: string[];
  compat: ScriptCompat;
  hook_count: number;
}

export interface CategorySummary {
  id: string;
  name: string;
  total_descendants: number;
  script_count: number;
  color_rgb: string | null;
}

export interface TableStats {
  total_entries: number;
  group_count: number;
  script_count: number;
  value_count: number;
  aob_scripts: number;
  static_rva_scripts: number;
  mixed_scripts: number;
  save_warning_entries: number;
  parse_ms: number;
  table_version: string | null;
}

export interface ParsedTablePayload {
  source_path: string;
  entries: CheatEntrySummary[];
  root_ids: string[];
  categories: CategorySummary[];
  stats: TableStats;
}

export interface ProcessStatus {
  state: AttachState;
  process_name: string;
  pid: number | null;
  base_address: number;
  module_size: number;
  architecture: string;
  working_set_bytes: number;
  is_elevated: boolean;
  debug_privilege: boolean;
  last_error: string | null;
}

export interface EntryValueReadout {
  entry_id: string;
  resolved_address: number | null;
  value: string | null;
  raw_hex: string | null;
  frozen: boolean;
  error: string | null;
}

export interface AllocatedCave {
  name: string;
  address: number;
  size: number;
  near_addr: number;
}

export interface ActiveStateSnapshot {
  active_entry_ids: string[];
  caves: AllocatedCave[];
  symbols: [string, number][];
}

export interface AuditLogEvent {
  timestamp: string;
  level: string;
  action: string;
  entry_id: string | null;
  description: string | null;
  resolved_addr: string | null;
  cave_addr: string | null;
  status: string;
  detail: string;
}

export interface AobRequest {
  symbol: string;
  module: string;
  pattern: string;
}

export interface AssertRequest {
  addr_expr: string;
  expected_hex: string;
}

export interface DisasmLine {
  address: string;
  bytes_hex: string;
  mnemonic: string;
}

export interface DryRunBlockPreview {
  label: string;
  address: string;
  is_cave: boolean;
  byte_count: number;
  raw_hex: string;
  disassembly: DisasmLine[];
}

export interface DryRunReport {
  success: boolean;
  error: string | null;
  aobs: AobRequest[];
  asserts: AssertRequest[];
  caves: AllocatedCave[];
  blocks: DryRunBlockPreview[];
  registered_symbols: string[];
}

export interface ScriptInspectionPayload {
  entry_id: string;
  description: string;
  compat: ScriptCompat;
  hook_count: number;
  writes_save_warning: boolean;
  raw_script: string;
  dry_run: DryRunReport;
}

export interface ScriptToggleResult {
  entry_id: string;
  active: boolean;
  hooks_applied: number;
  caves_allocated: number;
  registered_symbols: string[];
}

export interface AppOwnershipMeta {
  app_name: string;
  created_by: string;
  copyright: string;
  trademark: string;
  license_type: string;
  version: string;
  binary_signature: string;
  signature_sha256: string;
  license_text: string;
  notice_text: string;
}
