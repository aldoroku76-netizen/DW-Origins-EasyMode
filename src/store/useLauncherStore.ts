// DWOrigins Super — Created by Timotius | Copyright (c) 2026 Timotius. All Rights Reserved.

import { invoke } from "@tauri-apps/api/core";
import { listen } from "@tauri-apps/api/event";
import { create } from "zustand";
import type { EssentialsTabId } from "../data/essentials";
import type {
  ActiveStateSnapshot,
  AllocatedCave,
  AppOwnershipMeta,
  AuditLogEvent,
  CheatEntrySummary,
  EntryValueReadout,
  ParsedTablePayload,
  ProcessStatus,
  ScriptInspectionPayload,
  ScriptToggleResult,
  TableStats,
} from "../types/engine";

interface LauncherState {
  entries: CheatEntrySummary[];
  entryMap: Record<string, CheatEntrySummary>;
  stats: TableStats | null;
  loadingTable: boolean;
  tableError: string | null;

  essentialsTab: EssentialsTabId;
  safeMode: boolean;

  processStatus: ProcessStatus;
  activeEntryIds: Record<string, boolean>;
  pendingEntryIds: Record<string, boolean>;
  caves: AllocatedCave[];
  symbols: [string, number][];
  liveValues: Record<string, EntryValueReadout>;

  auditLogs: AuditLogEvent[];
  telemetryOpen: boolean;
  telemetryTab: "audit" | "caves";
  inspectorEntryId: string | null;
  inspectionData: ScriptInspectionPayload | null;
  inspectionLoading: boolean;
  aboutModalOpen: boolean;
  ownershipMeta: AppOwnershipMeta | null;
  statusBanner: { kind: "info" | "error" | "success"; text: string } | null;

  init: () => Promise<void>;
  loadCatalog: () => Promise<void>;
  attachProcess: () => Promise<void>;
  setEssentialsTab: (tab: EssentialsTabId) => void;
  selectExclusiveScript: (groupIds: string[], targetId: string | null) => Promise<void>;
  setSafeMode: (enabled: boolean) => void;
  toggleScript: (id: string) => Promise<void>;
  toggleScriptBundle: (ids: string[]) => Promise<void>;
  inspectEntry: (id: string | null) => Promise<void>;
  pollVisibleValues: (visibleIds: string[]) => Promise<void>;
  writeEntryValue: (id: string, value: string, asHex: boolean) => Promise<void>;
  toggleEntryFreeze: (id: string, currentValue?: string) => Promise<void>;
  emergencyRestoreAll: () => Promise<void>;
  setTelemetryOpen: (open: boolean) => void;
  setTelemetryTab: (tab: "audit" | "caves") => void;
  setAboutModalOpen: (open: boolean) => void;
  dismissBanner: () => void;
}

function ingestCatalogPayload(payload: ParsedTablePayload) {
  const entryMap: Record<string, CheatEntrySummary> = {};
  for (const e of payload.entries) {
    entryMap[e.id] = e;
  }
  return {
    entries: payload.entries,
    entryMap,
    stats: payload.stats,
  };
}

let listenersBound = false;

export const useLauncherStore = create<LauncherState>((set, get) => ({
  entries: [],
  entryMap: {},
  stats: null,
  loadingTable: false,
  tableError: null,

  essentialsTab: "combat",
  safeMode: true,

  processStatus: {
    state: "waiting",
    process_name: "DWORIGINS.exe",
    pid: null,
    base_address: 0,
    module_size: 0,
    architecture: "x64",
    working_set_bytes: 0,
    is_elevated: false,
    debug_privilege: false,
    last_error: null,
  },
  activeEntryIds: {},
  pendingEntryIds: {},
  caves: [],
  symbols: [],
  liveValues: {},

  auditLogs: [],
  telemetryOpen: false,
  telemetryTab: "audit",
  inspectorEntryId: null,
  inspectionData: null,
  inspectionLoading: false,
  aboutModalOpen: false,
  ownershipMeta: null,
  statusBanner: null,

  init: async () => {
    if (!listenersBound) {
      listenersBound = true;
      await listen<ProcessStatus>("process-status", (ev) => {
        set({ processStatus: ev.payload });
      });
      await listen<AuditLogEvent>("audit-log", (ev) => {
        set((s) => ({
          auditLogs: [...s.auditLogs.slice(-399), ev.payload],
        }));
      });
    }

    try {
      const [status, logs, snapshot, ownershipMeta] = await Promise.all([
        invoke<ProcessStatus>("get_process_status"),
        invoke<AuditLogEvent[]>("get_audit_logs"),
        invoke<ActiveStateSnapshot>("get_active_caves_and_symbols"),
        invoke<AppOwnershipMeta>("get_app_ownership_meta"),
      ]);
      const activeMap: Record<string, boolean> = {};
      for (const id of snapshot.active_entry_ids) activeMap[id] = true;
      set({
        processStatus: status,
        auditLogs: logs,
        activeEntryIds: activeMap,
        caves: snapshot.caves,
        symbols: snapshot.symbols,
        ownershipMeta,
      });
    } catch {
      // ignore during initial boot
    }

    await get().loadCatalog();
  },

  loadCatalog: async () => {
    set({ loadingTable: true, tableError: null });
    try {
      const payload = await invoke<ParsedTablePayload>("load_embedded_catalog");
      set({ ...ingestCatalogPayload(payload), loadingTable: false });
    } catch (err) {
      set({ loadingTable: false, tableError: String(err) });
    }
  },

  attachProcess: async () => {
    try {
      const st = await invoke<ProcessStatus>("attach_process");
      set({ processStatus: st });
    } catch (err) {
      set({
        statusBanner: { kind: "error", text: String(err) },
      });
    }
  },

  setEssentialsTab: (essentialsTab) => set({ essentialsTab }),

  selectExclusiveScript: async (groupIds, targetId) => {
    const activeIds = get().activeEntryIds;
    for (const gid of groupIds) {
      if (gid !== targetId && activeIds[gid]) {
        await get().toggleScript(gid);
      }
    }
    if (targetId && !get().activeEntryIds[targetId]) {
      await get().toggleScript(targetId);
    }
  },

  setSafeMode: (safeMode) => set({ safeMode }),

  toggleScript: async (id) => {
    const state = get();
    const currentlyActive = !!state.activeEntryIds[id];
    set((s) => ({
      pendingEntryIds: { ...s.pendingEntryIds, [id]: true },
      statusBanner: null,
    }));

    try {
      const res = await invoke<ScriptToggleResult>("toggle_script", {
        entryId: id,
        enable: !currentlyActive,
        safeMode: state.safeMode,
      });
      const snapshot = await invoke<ActiveStateSnapshot>("get_active_caves_and_symbols");
      const activeMap: Record<string, boolean> = {};
      for (const aid of snapshot.active_entry_ids) activeMap[aid] = true;

      set((s) => {
        const nextPending = { ...s.pendingEntryIds };
        delete nextPending[id];
        return {
          activeEntryIds: activeMap,
          caves: snapshot.caves,
          symbols: snapshot.symbols,
          pendingEntryIds: nextPending,
          statusBanner: {
            kind: "success",
            text: res.active
              ? `Activated script (${res.hooks_applied} hook, ${res.caves_allocated} cave)`
              : `Restored original bytes (${res.hooks_applied} hook)`,
          },
        };
      });
    } catch (err) {
      set((s) => {
        const nextPending = { ...s.pendingEntryIds };
        delete nextPending[id];
        return {
          pendingEntryIds: nextPending,
          telemetryOpen: true,
          statusBanner: { kind: "error", text: String(err) },
        };
      });
    }
  },

  toggleScriptBundle: async (ids) => {
    if (ids.length === 0) return;
    const state = get();
    const allActive = ids.every((id) => !!state.activeEntryIds[id]);
    const enable = !allActive;

    set((s) => {
      const nextPending = { ...s.pendingEntryIds };
      for (const id of ids) nextPending[id] = true;
      return { pendingEntryIds: nextPending, statusBanner: null };
    });

    try {
      const results = await invoke<ScriptToggleResult[]>("toggle_script_bundle", {
        entryIds: ids,
        enable,
        safeMode: state.safeMode,
      });
      const snapshot = await invoke<ActiveStateSnapshot>("get_active_caves_and_symbols");
      const activeMap: Record<string, boolean> = {};
      for (const aid of snapshot.active_entry_ids) activeMap[aid] = true;

      const totalHooks = results.reduce((acc, r) => acc + r.hooks_applied, 0);
      const totalCaves = results.reduce((acc, r) => acc + r.caves_allocated, 0);

      set((s) => {
        const nextPending = { ...s.pendingEntryIds };
        for (const id of ids) delete nextPending[id];
        return {
          activeEntryIds: activeMap,
          caves: snapshot.caves,
          symbols: snapshot.symbols,
          pendingEntryIds: nextPending,
          statusBanner: {
            kind: "success",
            text: enable
              ? `Activated combined bundle (${results.length} modules, ${totalHooks} hooks, ${totalCaves} caves)`
              : `Restored combined bundle (${results.length} modules reverted)`,
          },
        };
      });
    } catch (err) {
      set((s) => {
        const nextPending = { ...s.pendingEntryIds };
        for (const id of ids) delete nextPending[id];
        return {
          pendingEntryIds: nextPending,
          telemetryOpen: true,
          statusBanner: { kind: "error", text: String(err) },
        };
      });
    }
  },

  inspectEntry: async (id) => {
    if (!id) {
      set({ inspectorEntryId: null, inspectionData: null, inspectionLoading: false });
      return;
    }
    set({ inspectorEntryId: id, inspectionLoading: true });
    try {
      const data = await invoke<ScriptInspectionPayload>("inspect_script", {
        entryId: id,
      });
      set({ inspectionData: data, inspectionLoading: false });
    } catch (err) {
      set({
        inspectionLoading: false,
        statusBanner: { kind: "error", text: String(err) },
      });
    }
  },

  pollVisibleValues: async (visibleIds) => {
    if (visibleIds.length === 0) return;
    const state = get();
    if (state.processStatus.state !== "attached") return;
    try {
      const readouts = await invoke<EntryValueReadout[]>("read_entry_values", {
        entryIds: visibleIds,
      });
      if (readouts.length === 0) return;
      set((s) => {
        const next = { ...s.liveValues };
        for (const r of readouts) {
          next[r.entry_id] = r;
        }
        return { liveValues: next };
      });
    } catch {
      // ignore transient poll errors
    }
  },

  writeEntryValue: async (id, value, asHex) => {
    const safeMode = get().safeMode;
    try {
      const readout = await invoke<EntryValueReadout>("write_entry_value", {
        entryId: id,
        value,
        asHex,
        safeMode,
      });
      set((s) => ({
        liveValues: { ...s.liveValues, [id]: readout },
      }));
    } catch (err) {
      set({ statusBanner: { kind: "error", text: String(err) } });
    }
  },

  toggleEntryFreeze: async (id, currentValue) => {
    const state = get();
    const isFrozen = !!state.liveValues[id]?.frozen;
    const entry = state.entryMap[id];
    const asHex = entry ? entry.show_as_hex : false;
    try {
      const nextFrozen = await invoke<boolean>("set_entry_freeze", {
        entryId: id,
        frozen: !isFrozen,
        value: !isFrozen ? currentValue ?? null : null,
        asHex,
      });
      set((s) => ({
        liveValues: {
          ...s.liveValues,
          [id]: {
            ...(s.liveValues[id] ?? {
              entry_id: id,
              resolved_address: null,
              value: currentValue ?? null,
              raw_hex: null,
              error: null,
            }),
            frozen: nextFrozen,
          },
        },
      }));
    } catch (err) {
      set({ statusBanner: { kind: "error", text: String(err) } });
    }
  },

  emergencyRestoreAll: async () => {
    try {
      const restoredCount = await invoke<number>("emergency_restore_all");
      const snapshot = await invoke<ActiveStateSnapshot>("get_active_caves_and_symbols");
      set({
        activeEntryIds: {},
        caves: snapshot.caves,
        symbols: snapshot.symbols,
        statusBanner: {
          kind: "info",
          text:
            restoredCount > 0
              ? `Emergency restore completed: reverted ${restoredCount} active script(s)`
              : "No active patches to restore",
        },
      });
    } catch (err) {
      set({ statusBanner: { kind: "error", text: String(err) } });
    }
  },

  setTelemetryOpen: (telemetryOpen) => set({ telemetryOpen }),
  setTelemetryTab: (telemetryTab) => set({ telemetryTab, telemetryOpen: true }),
  setAboutModalOpen: (aboutModalOpen) => set({ aboutModalOpen }),

  dismissBanner: () => set({ statusBanner: null }),
}));
