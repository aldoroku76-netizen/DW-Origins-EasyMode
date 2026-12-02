// DWOrigins Super — Created by Timotius | Copyright (c) 2026 Timotius. All Rights Reserved.

import { CheckCircle2, Code2, Cpu, Layers, X, XCircle } from "lucide-react";
import { useState } from "react";
import { useLauncherStore } from "../store/useLauncherStore";
import { MemoryHookAnatomy } from "./MemoryHookAnatomy";

export function ScriptInspectorDrawer() {
  const inspectorEntryId = useLauncherStore((s) => s.inspectorEntryId);
  const inspectionData = useLauncherStore((s) => s.inspectionData);
  const inspectionLoading = useLauncherStore((s) => s.inspectionLoading);
  const activeEntryIds = useLauncherStore((s) => s.activeEntryIds);
  const inspectEntry = useLauncherStore((s) => s.inspectEntry);

  const [tab, setTab] = useState<"disasm" | "source" | "anatomy">("disasm");

  if (!inspectorEntryId) return null;

  const isActive = !!activeEntryIds[inspectorEntryId];

  return (
    <aside
      data-lenis-prevent
      className="w-[480px] shrink-0 border-l flex flex-col h-full"
      style={{
        backgroundColor: "var(--surface-elevated)",
        borderColor: "var(--border-hairline)",
      }}
    >
      {/* Header */}
      <div
        className="px-4 py-3 border-b flex items-center justify-between gap-3"
        style={{ borderColor: "var(--border-hairline)" }}
      >
        <div className="min-w-0">
          <div className="flex items-center gap-2">
            <span
              className="text-[12px] font-mono-tabular"
              style={{ color: "var(--text-muted)" }}
            >
              #{inspectorEntryId}
            </span>
            {inspectionData && (
              <span
                className="text-[11px] font-mono-tabular px-1.5 py-0.5 rounded-[4px]"
                style={{
                  backgroundColor: "var(--surface-raised)",
                  color:
                    inspectionData.compat === "aob"
                      ? "var(--status-emerald)"
                      : "var(--status-amber)",
                }}
              >
                {inspectionData.compat === "aob"
                  ? "AOB"
                  : inspectionData.compat === "mixed"
                  ? "AOB + Assert"
                  : "Static RVA"}
              </span>
            )}
          </div>
          <h2
            className="text-[14px] font-medium truncate mt-0.5"
            style={{ color: "var(--text-primary)" }}
          >
            {inspectionData?.description ?? "Loading script..."}
          </h2>
        </div>

        <button
          type="button"
          aria-label="Close inspector"
          onClick={() => void inspectEntry(null)}
          className="w-8 h-8 rounded-[8px] flex items-center justify-center hover:bg-[#232325] cursor-pointer"
          style={{ color: "var(--text-secondary)" }}
        >
          <X size={16} strokeWidth={1.5} />
        </button>
      </div>

      {/* Tabs */}
      <div
        className="px-4 py-2 border-b flex items-center gap-1"
        style={{ borderColor: "var(--border-hairline)" }}
      >
        {[
          { id: "disasm" as const, label: "Dry-run assembly", icon: Cpu },
          { id: "source" as const, label: "AA source", icon: Code2 },
          { id: "anatomy" as const, label: "Hook rig", icon: Layers },
        ].map((t) => {
          const Icon = t.icon;
          const active = tab === t.id;
          return (
            <button
              key={t.id}
              type="button"
              onClick={() => setTab(t.id)}
              className="h-8 px-3 rounded-[8px] flex items-center gap-2 text-[12px] font-medium transition-colors duration-[140ms] cursor-pointer"
              style={{
                backgroundColor: active
                  ? "var(--surface-raised)"
                  : "transparent",
                color: active ? "var(--text-primary)" : "var(--text-secondary)",
              }}
            >
              <Icon size={15} strokeWidth={1.5} />
              <span>{t.label}</span>
            </button>
          );
        })}
      </div>

      {/* Body */}
      <div className="flex-1 overflow-y-auto p-4 space-y-4">
        {inspectionLoading && (
          <div
            className="text-[13px] py-8 text-center"
            style={{ color: "var(--text-muted)" }}
          >
            Running iced-x86 dry-run assembly...
          </div>
        )}

        {!inspectionLoading && inspectionData && tab === "disasm" && (
          <div className="space-y-4">
            {/* Dry-run compilation banner */}
            <div
              className="p-3 rounded-[8px] border flex items-start gap-2.5 text-[12px]"
              style={{
                backgroundColor: inspectionData.dry_run.success
                  ? "var(--status-emerald-dim)"
                  : "var(--status-danger-dim)",
                borderColor: inspectionData.dry_run.success
                  ? "rgba(76, 195, 138, 0.28)"
                  : "rgba(229, 72, 77, 0.28)",
                color: "var(--text-primary)",
              }}
            >
              {inspectionData.dry_run.success ? (
                <CheckCircle2
                  size={16}
                  strokeWidth={1.5}
                  className="shrink-0 mt-0.5"
                  style={{ color: "var(--status-emerald)" }}
                />
              ) : (
                <XCircle
                  size={16}
                  strokeWidth={1.5}
                  className="shrink-0 mt-0.5"
                  style={{ color: "var(--status-danger)" }}
                />
              )}
              <div className="min-w-0">
                <div className="font-medium">
                  {inspectionData.dry_run.success
                    ? `Compiled ${inspectionData.dry_run.blocks.length} placement block(s) cleanly`
                    : "Compilation error"}
                </div>
                {inspectionData.dry_run.error && (
                  <div
                    className="font-mono-tabular mt-1 break-all"
                    style={{ color: "var(--status-danger)" }}
                  >
                    {inspectionData.dry_run.error}
                  </div>
                )}
              </div>
            </div>

            {/* Directives Summary */}
            {(inspectionData.dry_run.aobs.length > 0 ||
              inspectionData.dry_run.asserts.length > 0) && (
              <div
                className="rounded-[8px] border p-3 space-y-2 text-[12px]"
                style={{
                  backgroundColor: "var(--surface-base)",
                  borderColor: "var(--border-hairline)",
                }}
              >
                <div
                  className="font-medium"
                  style={{ color: "var(--text-secondary)" }}
                >
                  Pre-patch checks ({inspectionData.dry_run.aobs.length} AOB ·{" "}
                  {inspectionData.dry_run.asserts.length} assert)
                </div>
                {inspectionData.dry_run.aobs.map((a, i) => (
                  <div
                    key={i}
                    className="font-mono-tabular truncate"
                    style={{ color: "var(--text-muted)" }}
                  >
                    aob {a.symbol} → {a.pattern}
                  </div>
                ))}
                {inspectionData.dry_run.asserts.map((a, i) => (
                  <div
                    key={i}
                    className="font-mono-tabular truncate"
                    style={{ color: "var(--text-muted)" }}
                  >
                    assert {a.addr_expr} == [{a.expected_hex}]
                  </div>
                ))}
              </div>
            )}

            {/* Disassembled Blocks */}
            {inspectionData.dry_run.blocks.map((blk, i) => (
              <div
                key={i}
                className="rounded-[8px] border overflow-hidden"
                style={{
                  backgroundColor: "var(--surface-base)",
                  borderColor: "var(--border-hairline)",
                }}
              >
                <div
                  className="px-3 py-2 border-b flex items-center justify-between text-[12px] font-mono-tabular"
                  style={{
                    backgroundColor: "var(--surface-rail)",
                    borderColor: "var(--border-hairline)",
                  }}
                >
                  <span style={{ color: "var(--text-primary)" }}>
                    {blk.label}
                  </span>
                  <span style={{ color: "var(--text-muted)" }}>
                    {blk.is_cave ? "Cave" : "Hook"} · {blk.address} ·{" "}
                    {blk.byte_count}B
                  </span>
                </div>
                <div className="p-2.5 space-y-1 font-mono-tabular text-[12px] overflow-x-auto">
                  {blk.disassembly.map((line, li) => (
                    <div key={li} className="flex items-center gap-3 whitespace-nowrap">
                      <span
                        className="w-28 shrink-0"
                        style={{ color: "var(--text-muted)" }}
                      >
                        {line.address}
                      </span>
                      <span
                        className="w-36 shrink-0 truncate"
                        style={{ color: "var(--text-secondary)" }}
                      >
                        {line.bytes_hex}
                      </span>
                      <span style={{ color: "var(--text-primary)" }}>
                        {line.mnemonic}
                      </span>
                    </div>
                  ))}
                </div>
              </div>
            ))}
          </div>
        )}

        {!inspectionLoading && inspectionData && tab === "source" && (
          <pre
            className="p-3 rounded-[8px] border text-[12px] font-mono-tabular overflow-x-auto whitespace-pre leading-relaxed select-text"
            style={{
              backgroundColor: "var(--surface-base)",
              borderColor: "var(--border-hairline)",
              color: "var(--text-primary)",
            }}
          >
            {inspectionData.raw_script || "// No AssemblerScript"}
          </pre>
        )}

        {!inspectionLoading && inspectionData && tab === "anatomy" && (
          <MemoryHookAnatomy
            entryId={inspectionData.entry_id}
            description={inspectionData.description}
            dryRun={inspectionData.dry_run}
            isActive={isActive}
          />
        )}
      </div>
    </aside>
  );
}
