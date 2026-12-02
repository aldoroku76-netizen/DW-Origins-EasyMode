// DWOrigins Super — Created by Timotius | Copyright (c) 2026 Timotius. All Rights Reserved.

import { ChevronDown, ChevronUp } from "lucide-react";
import { useLenisScroll } from "../hooks/useLenisScroll";
import { useLauncherStore } from "../store/useLauncherStore";
import { MemoryCaveIcon, TerminalAuditIcon } from "./icons/TacticalIcons";

function formatHex(addr: number): string {
  return `0x${addr.toString(16).toUpperCase().padStart(12, "0")}`;
}

function formatDelta(caveAddr: number, nearAddr: number): string {
  const diff = caveAddr - nearAddr;
  const mb = (Math.abs(diff) / (1024 * 1024)).toFixed(1);
  return `${diff >= 0 ? "+" : "-"}${mb} MB`;
}

export function TelemetryDrawer() {
  const telemetryOpen = useLauncherStore((s) => s.telemetryOpen);
  const telemetryTab = useLauncherStore((s) => s.telemetryTab);
  const auditLogs = useLauncherStore((s) => s.auditLogs);
  const caves = useLauncherStore((s) => s.caves);
  const symbols = useLauncherStore((s) => s.symbols);

  const setTelemetryOpen = useLauncherStore((s) => s.setTelemetryOpen);
  const setTelemetryTab = useLauncherStore((s) => s.setTelemetryTab);
  const setAboutModalOpen = useLauncherStore((s) => s.setAboutModalOpen);

  const { wrapperRef, contentRef } = useLenisScroll<HTMLDivElement>();
  const latestEvent = auditLogs.length > 0 ? auditLogs[auditLogs.length - 1] : null;

  const latestStatusColor =
    !latestEvent
      ? "var(--text-muted)"
      : latestEvent.status === "ACTIVE" ||
        latestEvent.status === "READY" ||
        latestEvent.status === "WRITTEN" ||
        latestEvent.status === "VERIFIED"
      ? "var(--status-emerald)"
      : latestEvent.status === "FAILED" || latestEvent.status === "ROLLED_BACK"
      ? "var(--status-danger)"
      : "var(--status-amber)";

  return (
    <section
      className="shrink-0 border-t flex flex-col transition-[height] duration-[220ms] overflow-hidden"
      style={{
        backgroundColor: "var(--surface-rail)",
        borderColor: "var(--border-hairline)",
        transitionTimingFunction: "var(--ease-tactical)",
        height: telemetryOpen ? "216px" : "36px",
      }}
    >
      {/* Sleek 36px Status Bar / Expanded Toolbar */}
      <div
        className="h-9 shrink-0 px-4 flex items-center justify-between gap-3 border-b"
        style={{ borderColor: telemetryOpen ? "var(--border-hairline)" : "transparent" }}
      >
        {!telemetryOpen ? (
          <button
            type="button"
            onClick={() => setTelemetryOpen(true)}
            className="flex-1 min-w-0 flex items-center gap-3 text-left cursor-pointer"
          >
            <span
              className="flex items-center gap-1.5 text-[11px] font-medium shrink-0"
              style={{ color: "var(--text-secondary)" }}
            >
              <TerminalAuditIcon size={14} />
              <span>Audit</span>
              <span
                className="font-mono-tabular"
                style={{ color: "var(--text-muted)" }}
              >
                {auditLogs.length}
              </span>
            </span>

            <span
              className="w-px h-3.5 shrink-0"
              style={{ backgroundColor: "var(--border-hairline)" }}
            />

            {latestEvent ? (
              <span className="flex items-center gap-2 min-w-0 font-mono-tabular text-[11px]">
                <span style={{ color: "var(--text-muted)" }}>
                  {latestEvent.timestamp.slice(11, 19)}
                </span>
                <span style={{ color: latestStatusColor }}>
                  {latestEvent.status}
                </span>
                <span
                  className="truncate"
                  style={{ color: "var(--text-secondary)" }}
                >
                  {latestEvent.detail}
                </span>
              </span>
            ) : (
              <span
                className="text-[11px] font-mono-tabular truncate"
                style={{ color: "var(--text-muted)" }}
              >
                Engine standing by
              </span>
            )}
          </button>
        ) : (
          <div className="flex items-center gap-2">
            <button
              type="button"
              onClick={() => setTelemetryTab("audit")}
              className="h-7 px-2.5 rounded-[6px] flex items-center gap-1.5 text-[12px] font-medium transition-colors duration-[140ms] cursor-pointer"
              style={{
                backgroundColor:
                  telemetryTab === "audit" ? "var(--surface-raised)" : "transparent",
                color:
                  telemetryTab === "audit"
                    ? "var(--text-primary)"
                    : "var(--text-secondary)",
              }}
            >
              <TerminalAuditIcon size={14} />
              <span>Audit stream</span>
              <span
                className="font-mono-tabular text-[11px]"
                style={{ color: "var(--text-muted)" }}
              >
                {auditLogs.length}
              </span>
            </button>

            <button
              type="button"
              onClick={() => setTelemetryTab("caves")}
              className="h-7 px-2.5 rounded-[6px] flex items-center gap-1.5 text-[12px] font-medium transition-colors duration-[140ms] cursor-pointer"
              style={{
                backgroundColor:
                  telemetryTab === "caves" ? "var(--surface-raised)" : "transparent",
                color:
                  telemetryTab === "caves"
                    ? "var(--text-primary)"
                    : "var(--text-secondary)",
              }}
            >
              <MemoryCaveIcon size={14} />
              <span>Caves & symbols</span>
              <span
                className="font-mono-tabular text-[11px]"
                style={{ color: "var(--text-muted)" }}
              >
                {caves.length}/{symbols.length}
              </span>
            </button>
          </div>
        )}

        <div className="flex items-center gap-2 shrink-0">
          <span
            className="hidden sm:inline text-[11px] font-mono-tabular whitespace-nowrap"
            style={{ color: "var(--text-muted)" }}
          >
            © 2026 Timotius · All Rights Reserved
          </span>

          <button
            type="button"
            onClick={() => setAboutModalOpen(true)}
            className="h-6 px-2 rounded-[4px] border text-[11px] font-medium whitespace-nowrap transition-colors duration-[140ms] hover:bg-[#1D2532] cursor-pointer"
            style={{
              backgroundColor: "var(--surface-elevated)",
              borderColor: "var(--border-hairline)",
              color: "#D4AF6A",
            }}
          >
            License & IP
          </button>

          {!telemetryOpen && (
            <button
              type="button"
              onClick={() => setTelemetryTab("caves")}
              className="h-6 px-2 rounded-[4px] flex items-center gap-1.5 text-[11px] font-mono-tabular hover:bg-[#1D2532] cursor-pointer"
              style={{ color: "var(--text-muted)" }}
            >
              <MemoryCaveIcon size={12} />
              <span>
                {caves.length}/{symbols.length} caves
              </span>
            </button>
          )}

          <button
            type="button"
            aria-label={telemetryOpen ? "Collapse telemetry" : "Expand telemetry"}
            onClick={() => setTelemetryOpen(!telemetryOpen)}
            className="w-6 h-6 rounded-[4px] flex items-center justify-center hover:bg-[#1D2532] cursor-pointer"
            style={{ color: "var(--text-secondary)" }}
          >
            {telemetryOpen ? (
              <ChevronDown size={14} strokeWidth={1.5} />
            ) : (
              <ChevronUp size={14} strokeWidth={1.5} />
            )}
          </button>
        </div>
      </div>

      {/* Expanded Body */}
      {telemetryOpen && (
        <div ref={wrapperRef} className="flex-1 overflow-y-auto px-4 py-2">
          <div ref={contentRef}>
            {telemetryTab === "audit" ? (
              auditLogs.length === 0 ? (
                <div
                  className="text-[12px] py-6 text-center"
                  style={{ color: "var(--text-muted)" }}
                >
                  No audit events recorded yet
                </div>
              ) : (
                <div className="space-y-1 font-mono-tabular text-[12px]">
                  {[...auditLogs].reverse().map((ev, idx) => {
                    const statusColor =
                      ev.status === "ACTIVE" ||
                      ev.status === "READY" ||
                      ev.status === "WRITTEN" ||
                      ev.status === "VERIFIED"
                        ? "var(--status-emerald)"
                        : ev.status === "FAILED" || ev.status === "ROLLED_BACK"
                        ? "var(--status-danger)"
                        : "var(--status-amber)";
                    return (
                      <div
                        key={idx}
                        className="flex items-center gap-3 py-1 border-b"
                        style={{ borderColor: "rgba(236,241,248,0.04)" }}
                      >
                        <span
                          className="w-20 shrink-0"
                          style={{ color: "var(--text-muted)" }}
                        >
                          {ev.timestamp.slice(11, 19)}
                        </span>
                        <span
                          className="w-24 shrink-0"
                          style={{ color: statusColor }}
                        >
                          {ev.status}
                        </span>
                        <span
                          className="w-36 shrink-0 truncate"
                          style={{ color: "var(--text-secondary)" }}
                        >
                          {ev.action}
                        </span>
                        {ev.resolved_addr && (
                          <span
                            className="w-28 shrink-0"
                            style={{ color: "var(--text-muted)" }}
                          >
                            {ev.resolved_addr}
                          </span>
                        )}
                        <span
                          className="truncate"
                          style={{ color: "var(--text-primary)" }}
                        >
                          {ev.description ? `[${ev.description}] ` : ""}
                          {ev.detail}
                        </span>
                      </div>
                    );
                  })}
                </div>
              )
            ) : (
              <div className="grid grid-cols-2 gap-4 text-[12px] font-mono-tabular py-1">
                <div>
                  <div
                    className="pb-1.5 mb-1.5 border-b font-sans font-medium"
                    style={{
                      borderColor: "var(--border-hairline)",
                      color: "var(--text-secondary)",
                    }}
                  >
                    Allocated near-memory caves ({caves.length})
                  </div>
                  {caves.length === 0 ? (
                    <div style={{ color: "var(--text-muted)" }}>
                      No active caves allocated
                    </div>
                  ) : (
                    <div className="space-y-1">
                      {caves.map((c, i) => (
                        <div
                          key={i}
                          className="flex items-center justify-between py-0.5"
                        >
                          <span style={{ color: "var(--text-primary)" }}>
                            {c.name}
                          </span>
                          <span style={{ color: "var(--status-emerald)" }}>
                            {formatHex(c.address)} ({c.size}B ·{" "}
                            {formatDelta(c.address, c.near_addr)})
                          </span>
                        </div>
                      ))}
                    </div>
                  )}
                </div>

                <div>
                  <div
                    className="pb-1.5 mb-1.5 border-b font-sans font-medium"
                    style={{
                      borderColor: "var(--border-hairline)",
                      color: "var(--text-secondary)",
                    }}
                  >
                    Registered symbols ({symbols.length})
                  </div>
                  {symbols.length === 0 ? (
                    <div style={{ color: "var(--text-muted)" }}>
                      No registered pointer symbols
                    </div>
                  ) : (
                    <div className="space-y-1">
                      {symbols.map(([sym, addr]) => (
                        <div
                          key={sym}
                          className="flex items-center justify-between py-0.5"
                        >
                          <span style={{ color: "var(--text-primary)" }}>
                            {sym}
                          </span>
                          <span style={{ color: "var(--text-secondary)" }}>
                            {formatHex(addr)}
                          </span>
                        </div>
                      ))}
                    </div>
                  )}
                </div>
              </div>
            )}
          </div>
        </div>
      )}
    </section>
  );
}
