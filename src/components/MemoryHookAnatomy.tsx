// DWOrigins Super — Created by Timotius | Copyright (c) 2026 Timotius. All Rights Reserved.

import { useState } from "react";
import type { DryRunReport } from "../types/engine";

interface MemoryHookAnatomyProps {
  entryId: string;
  description: string;
  dryRun: DryRunReport;
  isActive: boolean;
}

type StageId = "module" | "jump" | "cave" | "symbols";

/**
 * Interactive isometric SVG hook-rig diagram illustrating 5-byte E9 rel32 near-memory cave routing
 * with 4-tone isometric shading, physical memory ports, and live telemetry readout.
 */
export function MemoryHookAnatomy({
  entryId,
  description,
  dryRun,
  isActive,
}: MemoryHookAnatomyProps) {
  const [focused, setFocused] = useState<StageId>("jump");

  const firstCave = dryRun.caves[0];
  const hookBlock = dryRun.blocks.find((b) => !b.is_cave);
  const hookCount = dryRun.blocks.filter((b) => !b.is_cave).length;
  const caveCount = dryRun.caves.length;

  const cableStroke = isActive
    ? "#4CC38A"
    : dryRun.success
    ? "#C83E4D"
    : "#E5484D";

  const stageMeta: Record<StageId, { label: string; detail: string }> = {
    module: {
      label: "DWORIGINS.exe .text port",
      detail: hookBlock
        ? `${hookCount} hook site(s) · ${hookBlock.address} (${hookBlock.byte_count}B)`
        : `${dryRun.aobs.length} AOB scan / ${dryRun.asserts.length} assert check(s)`,
    },
    jump: {
      label: "E9 rel32 ±2GB jump bridge",
      detail: isActive
        ? "Committed RWX patch · original bytes backed up"
        : "Staged 5-byte relative branch · atomic rollback armed",
    },
    cave: {
      label: "Near-allocated code cave",
      detail: firstCave
        ? `${caveCount} cave(s) · 0x${firstCave.address.toString(16).toUpperCase()} (${firstCave.size}B)`
        : "Direct byte patch (no cave required)",
    },
    symbols: {
      label: "Global symbol register",
      detail:
        dryRun.registered_symbols.length > 0
          ? dryRun.registered_symbols.join(", ")
          : "No exported pointer symbols",
    },
  };

  const activeInfo = stageMeta[focused];

  return (
    <div
      className="rounded-[12px] border overflow-hidden"
      style={{
        backgroundColor: "var(--surface-rail)",
        borderColor: "var(--border-hairline)",
      }}
    >
      {/* Framed Anatomy Header */}
      <div
        className="flex items-center justify-between px-4 py-2.5 border-b text-[12px]"
        style={{ borderColor: "var(--border-hairline)" }}
      >
        <span
          className="font-mono-tabular"
          style={{ color: "var(--text-muted)" }}
        >
          Fig 01 · #{entryId}
        </span>
        <span
          className="truncate max-w-[260px]"
          style={{ color: "var(--text-secondary)" }}
        >
          {description}
        </span>
      </div>

      {/* Isometric Bench SVG */}
      <div className="px-3 py-3">
        <svg
          viewBox="0 0 560 280"
          className="w-full h-auto block"
          role="img"
          aria-label="Isometric x86_64 memory hook and near code cave instrument"
        >
          {/* Baseplate Bench Slab (4-tone isometric shading) */}
          <polygon
            points="280,256 44,148 44,136 280,244"
            fill="#111113"
            stroke="rgba(237,237,237,0.10)"
            strokeWidth="0.8"
          />
          <polygon
            points="280,256 516,148 516,136 280,244"
            fill="#0C0C0E"
            stroke="rgba(237,237,237,0.10)"
            strokeWidth="0.8"
          />
          <polygon
            points="280,28 516,136 280,244 44,136"
            fill="#18181B"
            stroke="rgba(237,237,237,0.14)"
            strokeWidth="0.9"
          />
          {/* Engraved inset groove on baseplate */}
          <polygon
            points="280,38 500,136 280,234 60,136"
            fill="none"
            stroke="rgba(237,237,237,0.06)"
            strokeWidth="0.8"
          />
          {/* Corner precision screws */}
          {[
            [280, 44],
            [490, 136],
            [280, 228],
            [70, 136],
          ].map(([cx, cy], idx) => (
            <g key={idx}>
              <circle
                cx={cx}
                cy={cy}
                r="2.4"
                fill="#111113"
                stroke="rgba(237,237,237,0.22)"
                strokeWidth="0.7"
              />
              <line
                x1={cx - 1.3}
                y1={cy}
                x2={cx + 1.3}
                y2={cy}
                stroke="rgba(237,237,237,0.3)"
                strokeWidth="0.6"
              />
            </g>
          ))}

          {/* Left Assembly: DWORIGINS.exe .text Module Block */}
          <g
            onClick={() => setFocused("module")}
            onMouseEnter={() => setFocused("module")}
            className="cursor-pointer"
          >
            {/* Left wall */}
            <polygon
              points="160,174 88,141 88,108 160,141"
              fill="#1E1E22"
              stroke="rgba(237,237,237,0.14)"
              strokeWidth="0.8"
            />
            {/* Right wall */}
            <polygon
              points="160,174 226,144 226,111 160,141"
              fill="#141417"
              stroke="rgba(237,237,237,0.14)"
              strokeWidth="0.8"
            />
            {/* Top face */}
            <polygon
              points="154,78 226,111 160,141 88,108"
              fill={focused === "module" ? "#2A2A2F" : "#242428"}
              stroke={
                focused === "module"
                  ? "rgba(237,237,237,0.42)"
                  : "rgba(237,237,237,0.18)"
              }
              strokeWidth="1"
            />
            {/* Assert / AOB probe pins on module top */}
            {[0, 1, 2, 3].map((i) => (
              <ellipse
                key={i}
                cx={128 + i * 14}
                cy={102 + i * 6.5}
                rx="3.2"
                ry="1.8"
                fill={dryRun.aobs.length > 0 ? "#4CC38A" : "#E5A93B"}
                opacity="0.9"
              />
            ))}
            {/* Injection port collar on right wall */}
            <ellipse
              cx="196"
              cy="141"
              rx="6"
              ry="4"
              fill="#0F0F10"
              stroke="rgba(237,237,237,0.28)"
              strokeWidth="1"
            />
          </g>

          {/* Center Bridge: ±2GB Rail & E9 rel32 Cable */}
          <g
            onClick={() => setFocused("jump")}
            onMouseEnter={() => setFocused("jump")}
            className="cursor-pointer"
          >
            {/* Tick ruler rail along center */}
            <line
              x1="196"
              y1="158"
              x2="342"
              y2="92"
              stroke="rgba(237,237,237,0.12)"
              strokeWidth="3"
            />
            {[0, 1, 2, 3, 4, 5, 6].map((t) => {
              const x = 208 + t * 20;
              const y = 152 - t * 9;
              return (
                <line
                  key={t}
                  x1={x}
                  y1={y - 3}
                  x2={x + 4}
                  y2={y + 2}
                  stroke="rgba(237,237,237,0.24)"
                  strokeWidth="0.9"
                />
              );
            })}
            {/* Primary E9 rel32 jump cable */}
            <path
              d="M 196 141 C 236 120, 290 130, 336 108"
              fill="none"
              stroke="#0A0A0B"
              strokeWidth="6"
              strokeLinecap="round"
            />
            <path
              d="M 196 141 C 236 120, 290 130, 336 108"
              fill="none"
              stroke={cableStroke}
              strokeWidth={focused === "jump" ? "3.2" : "2.4"}
              strokeLinecap="round"
            />
            {/* Terminal dots */}
            <circle cx="196" cy="141" r="2.8" fill={cableStroke} />
            <circle cx="336" cy="108" r="2.8" fill={cableStroke} />
          </g>

          {/* Right Assembly: ±2GB Near Code Cave Block */}
          <g
            onClick={() => setFocused("cave")}
            onMouseEnter={() => setFocused("cave")}
            className="cursor-pointer"
          >
            {/* Left wall */}
            <polygon
              points="388,136 322,106 322,74 388,104"
              fill="#1E1E22"
              stroke="rgba(237,237,237,0.14)"
              strokeWidth="0.8"
            />
            {/* Right wall */}
            <polygon
              points="388,136 458,104 458,72 388,104"
              fill="#141417"
              stroke="rgba(237,237,237,0.14)"
              strokeWidth="0.8"
            />
            {/* Top face */}
            <polygon
              points="392,42 458,72 388,104 322,74"
              fill={focused === "cave" ? "#2A2A2F" : "#242428"}
              stroke={
                focused === "cave"
                  ? "rgba(237,237,237,0.42)"
                  : "rgba(237,237,237,0.18)"
              }
              strokeWidth="1"
            />
            {/* Cave entry socket */}
            <ellipse
              cx="336"
              cy="108"
              rx="5.5"
              ry="3.6"
              fill="#0F0F10"
              stroke="rgba(237,237,237,0.28)"
              strokeWidth="1"
            />
            {/* Cave byte-bank fins */}
            {[0, 1, 2].map((i) => (
              <polygon
                key={i}
                points={`${360 + i * 16},${70 + i * 7} ${382 + i * 16},${60 + i * 7} ${388 + i * 16},${63 + i * 7} ${366 + i * 16},${73 + i * 7}`}
                fill={firstCave ? "#EDEDED" : "#52525B"}
                opacity={firstCave ? 0.72 : 0.35}
              />
            ))}
          </g>

          {/* Front-Right Assembly: Symbol Register Dial */}
          <g
            onClick={() => setFocused("symbols")}
            onMouseEnter={() => setFocused("symbols")}
            className="cursor-pointer"
          >
            <ellipse
              cx="350"
              cy="176"
              rx="34"
              ry="16"
              fill="#141417"
              stroke="rgba(237,237,237,0.16)"
              strokeWidth="0.9"
            />
            <ellipse
              cx="350"
              cy="170"
              rx="34"
              ry="16"
              fill={focused === "symbols" ? "#29292E" : "#222226"}
              stroke={
                focused === "symbols"
                  ? "rgba(237,237,237,0.42)"
                  : "rgba(237,237,237,0.18)"
              }
              strokeWidth="0.9"
            />
            {/* Dial needle */}
            <line
              x1="350"
              y1="170"
              x2={dryRun.registered_symbols.length > 0 ? "372" : "332"}
              y2={dryRun.registered_symbols.length > 0 ? "163" : "174"}
              stroke={
                dryRun.registered_symbols.length > 0 ? "#4CC38A" : "#85858B"
              }
              strokeWidth="2"
              strokeLinecap="round"
            />
            <circle cx="350" cy="170" r="3" fill="#EDEDED" />
          </g>

          {/* Subtle engraved label plate on front bench */}
          <polygon
            points="232,198 286,222 266,231 212,207"
            fill="#141417"
            stroke="rgba(237,237,237,0.14)"
            strokeWidth="0.7"
          />
          <line
            x1="226"
            y1="208"
            x2="266"
            y2="226"
            stroke="rgba(237,237,237,0.22)"
            strokeWidth="0.8"
          />
        </svg>
      </div>

      {/* Framed Anatomy Footer: Hint + Live Readout */}
      <div
        className="flex items-center justify-between gap-3 px-4 py-2.5 border-t text-[12px]"
        style={{
          backgroundColor: "var(--surface-elevated)",
          borderColor: "var(--border-hairline)",
        }}
      >
        <span style={{ color: "var(--text-muted)" }}>
          Hover or click rig stage
        </span>
        <div className="text-right min-w-0">
          <div
            className="font-medium truncate"
            style={{ color: "var(--text-primary)" }}
          >
            {activeInfo.label}
          </div>
          <div
            className="font-mono-tabular truncate"
            style={{ color: "var(--text-secondary)" }}
          >
            {activeInfo.detail}
          </div>
        </div>
      </div>
    </div>
  );
}
