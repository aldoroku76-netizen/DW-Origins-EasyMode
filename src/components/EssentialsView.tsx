// DWOrigins Super — Created by Timotius | Copyright (c) 2026 Timotius. All Rights Reserved.

import { Lock, RefreshCw, ShieldAlert, ShieldCheck, Unlock } from "lucide-react";
import { useCallback, useEffect, useMemo, useRef, useState } from "react";
import {
  ESSENTIALS_CARDS,
  ESSENTIALS_TABS,
  type EssentialsCardDef,
  type FeatureIconKey,
  type LiveFieldDef,
} from "../data/essentials";
import { useLenisScroll } from "../hooks/useLenisScroll";
import { useLauncherStore } from "../store/useLauncherStore";
import {
  AwakeningFlameIcon,
  BladeStatsIcon,
  BrandEmblem,
  ChronoFreezeIcon,
  CompanionBannerIcon,
  CrossedBladesDuelIcon,
  EconomyCoinsIcon,
  EmergencyRestoreIcon,
  MemoryCaveIcon,
  ProficiencyCrestIcon,
  ShieldBreakIcon,
  SupplyPackIcon,
  type TacticalIconProps,
  TacticsScrollIcon,
  VitalsCrestIcon,
  WarhorseDashIcon,
} from "./icons/TacticalIcons";

const FEATURE_ICONS: Record<
  FeatureIconKey,
  (props: TacticalIconProps) => React.JSX.Element
> = {
  vitals: VitalsCrestIcon,
  awakening: AwakeningFlameIcon,
  companion: CompanionBannerIcon,
  shield_break: ShieldBreakIcon,
  blade_stats: BladeStatsIcon,
  warhorse: WarhorseDashIcon,
  supply: SupplyPackIcon,
  tactics: TacticsScrollIcon,
  proficiency: ProficiencyCrestIcon,
  economy: EconomyCoinsIcon,
  duel: CrossedBladesDuelIcon,
  chrono: ChronoFreezeIcon,
};

function formatHex64(val: number): string {
  if (!val) return "0x000000000000";
  return `0x${val.toString(16).toUpperCase().padStart(12, "0")}`;
}

function LiveFieldRow({ field }: { field: LiveFieldDef }) {
  const entry = useLauncherStore((s) => s.entryMap[field.id]);
  const readout = useLauncherStore((s) => s.liveValues[field.id]);
  const processState = useLauncherStore((s) => s.processStatus.state);
  const writeEntryValue = useLauncherStore((s) => s.writeEntryValue);
  const toggleEntryFreeze = useLauncherStore((s) => s.toggleEntryFreeze);

  const [editing, setEditing] = useState(false);
  const [draft, setDraft] = useState("");

  const displayVal = useMemo(() => {
    if (processState !== "attached") return "—";
    if (!readout) return "...";
    if (readout.error) return "Waiting";
    return readout.value ?? "Waiting";
  }, [processState, readout]);

  const commit = async () => {
    setEditing(false);
    const t = draft.trim();
    if (!t) return;
    await writeEntryValue(field.id, t, false);
  };

  const applyPreset = async (mode: "add" | "max") => {
    if (!field.presets || processState !== "attached" || !entry) return;
    if (mode === "max") {
      await writeEntryValue(field.id, String(field.presets.maxValue), false);
      return;
    }
    const parsed = Number(displayVal);
    const current = Number.isFinite(parsed) ? parsed : 0;
    const next = Math.min(current + field.presets.addStep, field.presets.maxValue);
    await writeEntryValue(field.id, String(Math.round(next)), false);
  };

  const canInteract = processState === "attached" && !!entry;

  return (
    <div
      className="px-3 py-2 rounded-[8px] border flex items-center justify-between gap-2"
      style={{
        backgroundColor: "var(--surface-rail)",
        borderColor: "var(--border-hairline)",
      }}
    >
      <div className="min-w-0">
        <div
          className="text-[13px] font-medium truncate"
          style={{ color: "var(--text-primary)" }}
        >
          {field.label}
        </div>
        {field.unitHint && (
          <div
            className="text-[11px] font-mono-tabular"
            style={{ color: "var(--text-muted)" }}
          >
            {field.unitHint}
          </div>
        )}
      </div>

      <div className="flex items-center gap-1.5 shrink-0">
        {editing ? (
          <input
            autoFocus
            value={draft}
            onChange={(e) => setDraft(e.target.value)}
            onBlur={() => void commit()}
            onKeyDown={(e) => {
              if (e.key === "Enter") void commit();
              if (e.key === "Escape") setEditing(false);
            }}
            className="w-20 h-7 px-2 rounded-[4px] border text-right text-[12px] font-mono-tabular outline-none"
            style={{
              backgroundColor: "var(--surface-base)",
              borderColor: "var(--accent-crimson)",
              color: "var(--text-primary)",
            }}
          />
        ) : (
          <button
            type="button"
            disabled={!canInteract}
            onClick={() => {
              setDraft(
                displayVal === "—" || displayVal === "..." || displayVal === "Waiting"
                  ? ""
                  : displayVal
              );
              setEditing(true);
            }}
            title={
              readout?.resolved_address
                ? `0x${readout.resolved_address.toString(16).toUpperCase()} — Click to edit`
                : "Enable hook and refresh in-game to edit"
            }
            className="w-20 h-7 px-2 rounded-[4px] border text-right text-[12px] font-mono-tabular truncate transition-colors duration-[140ms] cursor-pointer disabled:opacity-50 disabled:cursor-default"
            style={{
              backgroundColor: "var(--surface-base)",
              borderColor: "var(--border-hairline)",
              color:
                displayVal === "—" || displayVal === "Waiting"
                  ? "var(--text-muted)"
                  : "var(--text-primary)",
            }}
          >
            {displayVal}
          </button>
        )}

        {field.presets && (
          <>
            <button
              type="button"
              disabled={!canInteract}
              onClick={() => void applyPreset("add")}
              className="h-7 px-2 rounded-[4px] border text-[11px] font-mono-tabular font-medium transition-colors duration-[140ms] cursor-pointer hover:bg-[#1D2532] disabled:opacity-40 disabled:cursor-default"
              style={{
                backgroundColor: "var(--surface-elevated)",
                borderColor: "var(--border-hairline)",
                color: "var(--accent-gold)",
              }}
            >
              +10K
            </button>
            <button
              type="button"
              disabled={!canInteract}
              onClick={() => void applyPreset("max")}
              className="h-7 px-2 rounded-[4px] border text-[11px] font-mono-tabular font-medium transition-colors duration-[140ms] cursor-pointer hover:bg-[#1D2532] disabled:opacity-40 disabled:cursor-default"
              style={{
                backgroundColor: "var(--surface-elevated)",
                borderColor: "var(--border-hairline)",
                color: "var(--status-emerald)",
              }}
            >
              Max
            </button>
          </>
        )}

        <button
          type="button"
          aria-label={readout?.frozen ? "Unfreeze value" : "Freeze value"}
          disabled={!canInteract}
          onClick={() =>
            void toggleEntryFreeze(
              field.id,
              displayVal === "—" || displayVal === "..." || displayVal === "Waiting"
                ? undefined
                : displayVal
            )
          }
          className="w-7 h-7 rounded-[4px] border flex items-center justify-center transition-colors duration-[140ms] cursor-pointer disabled:opacity-40 disabled:cursor-default"
          style={{
            backgroundColor: readout?.frozen
              ? "var(--accent-crimson-dim)"
              : "var(--surface-base)",
            borderColor: readout?.frozen
              ? "rgba(225, 29, 72, 0.4)"
              : "var(--border-hairline)",
            color: readout?.frozen ? "var(--accent-crimson)" : "var(--text-muted)",
          }}
        >
          {readout?.frozen ? (
            <Lock size={12} strokeWidth={1.5} />
          ) : (
            <Unlock size={12} strokeWidth={1.5} />
          )}
        </button>
      </div>
    </div>
  );
}

function EssentialsCard({ card }: { card: EssentialsCardDef }) {
  const activeEntryIds = useLauncherStore((s) => s.activeEntryIds);
  const pendingEntryIds = useLauncherStore((s) => s.pendingEntryIds);
  const toggleScript = useLauncherStore((s) => s.toggleScript);
  const toggleScriptBundle = useLauncherStore((s) => s.toggleScriptBundle);
  const selectExclusiveScript = useLauncherStore((s) => s.selectExclusiveScript);
  const inspectEntry = useLauncherStore((s) => s.inspectEntry);

  const isToggleActive = card.entryId ? !!activeEntryIds[card.entryId] : false;
  const isTogglePending = card.entryId ? !!pendingEntryIds[card.entryId] : false;

  const isBundleActive =
    card.bundleIds && card.bundleIds.length > 0
      ? card.bundleIds.every((id) => !!activeEntryIds[id])
      : false;
  const isBundlePending =
    card.bundleIds?.some((id) => !!pendingEntryIds[id]) ?? false;

  const optionIds =
    card.options?.map((o) => o.id).filter((x): x is string => x !== null) ?? [];
  const activeOptionId = optionIds.find((id) => !!activeEntryIds[id]) ?? null;
  const isGroupPending = optionIds.some((id) => !!pendingEntryIds[id]);

  const inspectTargetId =
    card.entryId ?? card.bundleIds?.[0] ?? activeOptionId ?? optionIds[0] ?? null;

  const cardActive =
    card.kind === "toggle"
      ? isToggleActive
      : card.kind === "bundle"
      ? isBundleActive
      : activeOptionId !== null;

  const FeatureIcon = FEATURE_ICONS[card.iconKey];

  return (
    <article
      className={`group relative p-4 rounded-[12px] border flex flex-col justify-between gap-3.5 transition-colors duration-[140ms] ${
        card.featured ? "lg:col-span-2" : ""
      }`}
      style={{
        backgroundColor: cardActive
          ? "var(--surface-raised)"
          : "var(--surface-elevated)",
        borderColor: cardActive
          ? "rgba(225, 29, 72, 0.42)"
          : "var(--border-hairline)",
      }}
    >
      {/* Active left-border energy rail */}
      {cardActive && (
        <span
          className="absolute left-0 top-3 bottom-3 w-[3px] rounded-r-[2px]"
          style={{ backgroundColor: "var(--accent-crimson)" }}
        />
      )}

      <div className="flex items-start justify-between gap-3">
        <div className="flex items-start gap-3 min-w-0">
          <div
            className="w-9 h-9 rounded-[8px] border shrink-0 flex items-center justify-center mt-0.5 transition-colors duration-[140ms]"
            style={{
              backgroundColor: cardActive
                ? "var(--accent-crimson-dim)"
                : "var(--surface-rail)",
              borderColor: cardActive
                ? "rgba(225, 29, 72, 0.35)"
                : "var(--border-hairline)",
              color: cardActive ? "var(--accent-crimson)" : "var(--text-secondary)",
            }}
          >
            <FeatureIcon size={18} />
          </div>

          <div className="min-w-0">
            <div className="flex items-center gap-2 flex-wrap">
              <h3
                className="text-[14px] font-semibold leading-snug"
                style={{ color: "var(--text-primary)" }}
              >
                {card.title}
              </h3>
              {card.featured && (
                <span
                  className="text-[10px] font-mono-tabular uppercase tracking-[0.06em] px-1.5 py-0.5 rounded-[4px] border"
                  style={{
                    backgroundColor: cardActive
                      ? "var(--status-emerald-dim)"
                      : "var(--surface-rail)",
                    borderColor: cardActive
                      ? "rgba(16, 185, 129, 0.35)"
                      : "var(--border-hairline)",
                    color: cardActive
                      ? "var(--status-emerald)"
                      : "var(--text-muted)",
                  }}
                >
                  {cardActive ? "Active" : "Flagship"}
                </span>
              )}
            </div>
            <p
              className="mt-1 text-[12px] leading-relaxed"
              style={{ color: "var(--text-secondary)" }}
            >
              {card.subtitle}
            </p>
          </div>
        </div>

        <div className="flex items-center gap-2 shrink-0">
          {inspectTargetId && (
            <button
              type="button"
              title="Inspect Auto Assembler & Hook Rig"
              onClick={() => void inspectEntry(inspectTargetId)}
              className="w-7 h-7 rounded-[6px] border flex items-center justify-center opacity-50 group-hover:opacity-100 hover:bg-[#10141C] transition-opacity duration-[140ms] cursor-pointer"
              style={{
                backgroundColor: "var(--surface-rail)",
                borderColor: "var(--border-hairline)",
                color: "var(--text-muted)",
              }}
            >
              <MemoryCaveIcon size={14} />
            </button>
          )}

          {(card.kind === "toggle" && card.entryId) ||
          (card.kind === "bundle" && card.bundleIds) ? (
            <button
              type="button"
              role="switch"
              aria-checked={card.kind === "bundle" ? isBundleActive : isToggleActive}
              aria-label={`Toggle ${card.title}`}
              disabled={card.kind === "bundle" ? isBundlePending : isTogglePending}
              onClick={() => {
                if (card.kind === "bundle" && card.bundleIds) {
                  void toggleScriptBundle(card.bundleIds);
                } else if (card.entryId) {
                  void toggleScript(card.entryId);
                }
              }}
              className="w-10 h-5 shrink-0 rounded-full p-0.5 border transition-colors duration-[140ms] cursor-pointer disabled:opacity-50 flex items-center"
              style={{
                backgroundColor:
                  (card.kind === "bundle" ? isBundleActive : isToggleActive)
                    ? "var(--accent-crimson)"
                    : "var(--surface-rail)",
                borderColor:
                  (card.kind === "bundle" ? isBundleActive : isToggleActive)
                    ? "var(--accent-crimson)"
                    : "var(--border-strong)",
              }}
            >
              <span
                className="block w-3.5 h-3.5 rounded-full transition-transform duration-[140ms]"
                style={{
                  backgroundColor: "#F1F5F9",
                  transform:
                    (card.kind === "bundle" ? isBundleActive : isToggleActive)
                      ? "translateX(19px)"
                      : "translateX(0px)",
                }}
              />
            </button>
          ) : null}
        </div>
      </div>

      {/* Bundle Status Indicators (e.g. Dash Charges + Sprint Timer) */}
      {card.bundleBadges && card.bundleBadges.length > 0 && (
        <div
          className="pt-3 border-t flex flex-wrap items-center gap-2"
          style={{ borderColor: "var(--border-hairline)" }}
        >
          {card.bundleBadges.map((b) => {
            const bActive = !!activeEntryIds[b.id];
            return (
              <div
                key={b.id}
                className="h-7 px-2.5 rounded-[6px] border flex items-center gap-2 text-[12px]"
                style={{
                  backgroundColor: bActive
                    ? "var(--status-emerald-dim)"
                    : "var(--surface-rail)",
                  borderColor: bActive
                    ? "rgba(16, 185, 129, 0.35)"
                    : "var(--border-hairline)",
                  color: bActive ? "var(--text-primary)" : "var(--text-secondary)",
                }}
              >
                <span
                  className="w-1.5 h-1.5 rounded-full"
                  style={{
                    backgroundColor: bActive
                      ? "var(--status-emerald)"
                      : "var(--text-muted)",
                  }}
                />
                <span className="font-medium">{b.label}</span>
                <span
                  className="text-[11px] font-mono-tabular"
                  style={{
                    color: bActive ? "var(--status-emerald)" : "var(--text-muted)",
                  }}
                >
                  {bActive ? "ON" : "OFF"}
                </span>
              </div>
            );
          })}
        </div>
      )}

      {/* Sub-toggles (Positive ON/OFF locks for Health / Musou / Battle Qi) */}
      {card.subToggles && card.subToggles.length > 0 && (
        <div
          className="pt-3 border-t flex flex-wrap items-center gap-2"
          style={{ borderColor: "var(--border-hairline)" }}
        >
          {card.subToggles.map((sub) => {
            const rawActive = !!activeEntryIds[sub.id];
            const lockedOn = card.invertSubToggles ? !rawActive : rawActive;
            const subPending = !!pendingEntryIds[sub.id];
            return (
              <button
                key={sub.id}
                type="button"
                disabled={subPending}
                onClick={() => void toggleScript(sub.id)}
                className="h-7 px-3 rounded-[6px] border flex items-center gap-2 text-[12px] transition-colors duration-[140ms] cursor-pointer disabled:opacity-50"
                style={{
                  backgroundColor: lockedOn
                    ? "var(--status-emerald-dim)"
                    : "var(--surface-rail)",
                  borderColor: lockedOn
                    ? "rgba(16, 185, 129, 0.38)"
                    : "var(--border-hairline)",
                  color: lockedOn ? "var(--text-primary)" : "var(--text-muted)",
                }}
              >
                <span
                  className="w-1.5 h-1.5 rounded-full"
                  style={{
                    backgroundColor: lockedOn
                      ? "var(--status-emerald)"
                      : "var(--text-muted)",
                  }}
                />
                <span className="font-medium">{sub.label}</span>
                <span
                  className="text-[11px] font-mono-tabular"
                  style={{
                    color: lockedOn ? "var(--status-emerald)" : "var(--text-muted)",
                  }}
                >
                  {lockedOn ? "ON" : "OFF"}
                </span>
              </button>
            );
          })}
        </div>
      )}

      {/* Exclusive Multiplier Selector Pills */}
      {card.kind === "exclusive_group" && card.options && (
        <div
          className="p-1 rounded-[8px] border grid gap-1"
          style={{
            backgroundColor: "var(--surface-rail)",
            borderColor: "var(--border-hairline)",
            gridTemplateColumns: `repeat(${card.options.length}, minmax(0, 1fr))`,
          }}
        >
          {card.options.map((opt) => {
            const selected = opt.id === activeOptionId;
            return (
              <button
                key={opt.label}
                type="button"
                disabled={isGroupPending}
                onClick={() => void selectExclusiveScript(optionIds, opt.id)}
                className="h-7 rounded-[6px] text-[12px] font-medium font-mono-tabular transition-colors duration-[140ms] cursor-pointer disabled:opacity-50"
                style={{
                  backgroundColor: selected
                    ? opt.id === null
                      ? "var(--surface-raised)"
                      : "var(--accent-crimson)"
                    : "transparent",
                  color: selected ? "#F1F5F9" : "var(--text-secondary)",
                }}
              >
                {opt.label}
              </button>
            );
          })}
        </div>
      )}

      {/* Inline Live Value & Currency Dashboard */}
      {card.liveFields && card.liveFields.length > 0 && (
        <div
          className="pt-3 border-t grid grid-cols-1 md:grid-cols-2 gap-2.5"
          style={{ borderColor: "var(--border-hairline)" }}
        >
          {card.liveFields.map((f) => (
            <LiveFieldRow key={f.id} field={f} />
          ))}
        </div>
      )}
    </article>
  );
}

export function EssentialsView() {
  const essentialsTab = useLauncherStore((s) => s.essentialsTab);
  const setEssentialsTab = useLauncherStore((s) => s.setEssentialsTab);
  const activeEntryIds = useLauncherStore((s) => s.activeEntryIds);
  const processStatus = useLauncherStore((s) => s.processStatus);
  const safeMode = useLauncherStore((s) => s.safeMode);
  const attachProcess = useLauncherStore((s) => s.attachProcess);
  const emergencyRestoreAll = useLauncherStore((s) => s.emergencyRestoreAll);
  const pollVisibleValues = useLauncherStore((s) => s.pollVisibleValues);
  const loadingTable = useLauncherStore((s) => s.loadingTable);
  const tableError = useLauncherStore((s) => s.tableError);

  const { wrapperRef, contentRef } = useLenisScroll<HTMLDivElement>();

  // Animated sliding indicator for non-clipping category tab bar
  const tabBarRef = useRef<HTMLDivElement | null>(null);
  const tabButtonRefs = useRef<Record<string, HTMLButtonElement | null>>({});
  const [indicator, setIndicator] = useState<{ left: number; width: number }>({
    left: 0,
    width: 0,
  });

  const syncIndicator = useCallback(() => {
    const activeBtn = tabButtonRefs.current[essentialsTab];
    const bar = tabBarRef.current;
    if (!activeBtn || !bar) return;
    setIndicator({
      left: activeBtn.offsetLeft,
      width: activeBtn.offsetWidth,
    });
  }, [essentialsTab]);

  useEffect(() => {
    syncIndicator();
    const bar = tabBarRef.current;
    if (!bar || typeof ResizeObserver === "undefined") return;
    const ro = new ResizeObserver(() => syncIndicator());
    ro.observe(bar);
    return () => ro.disconnect();
  }, [syncIndicator]);

  const cardsInTab = useMemo(
    () => ESSENTIALS_CARDS.filter((c) => c.tab === essentialsTab),
    [essentialsTab]
  );

  // Live poll only visible fields in the active tab
  useEffect(() => {
    if (processStatus.state !== "attached") return;
    const ids = cardsInTab.flatMap((c) => c.liveFields?.map((f) => f.id) ?? []);
    if (ids.length === 0) return;
    const poll = () => void pollVisibleValues(ids);
    poll();
    const timer = setInterval(poll, 700);
    return () => clearInterval(timer);
  }, [processStatus.state, cardsInTab, pollVisibleValues]);

  const activeCount = Object.keys(activeEntryIds).length;

  const statusDotColor =
    processStatus.state === "attached"
      ? "var(--status-emerald)"
      : processStatus.state === "detached"
      ? "var(--status-danger)"
      : "var(--status-amber)";

  const statusLabel =
    processStatus.state === "attached"
      ? `DWORIGINS.exe · PID ${processStatus.pid} · ${formatHex64(processStatus.base_address)}`
      : processStatus.state === "detached"
      ? "DWORIGINS.exe detached"
      : "Waiting for DWORIGINS.exe";

  return (
    <main
      className="flex-1 min-w-0 flex flex-col h-full"
      style={{ backgroundColor: "var(--surface-base)" }}
    >
      {/* Top Command Hero Header */}
      <section
        className="relative shrink-0 px-6 py-4 border-b overflow-hidden"
        style={{
          backgroundColor: "#0C1018",
          borderColor: "var(--border-hairline)",
        }}
      >
        {/* Subtle Architectural Grid & Tactical Diagonal Slash Motif */}
        <svg
          className="absolute inset-0 w-full h-full pointer-events-none opacity-[0.05]"
          aria-hidden="true"
        >
          <defs>
            <pattern
              id="dwo-tactical-grid"
              width="24"
              height="24"
              patternUnits="userSpaceOnUse"
            >
              <path
                d="M 24 0 L 0 0 0 24"
                fill="none"
                stroke="#F1F5F9"
                strokeWidth="0.7"
              />
            </pattern>
          </defs>
          <rect width="100%" height="100%" fill="url(#dwo-tactical-grid)" />
          <path d="M 620 -20 L 760 160" stroke="#E11D48" strokeWidth="2" />
          <path d="M 650 -20 L 790 160" stroke="#D4AF6A" strokeWidth="1" />
        </svg>

        <div className="relative flex flex-wrap items-center justify-between gap-4">
          {/* Identity & Target */}
          <div className="flex items-center gap-3.5 min-w-0">
            <BrandEmblem size={40} className="shrink-0" />
            <div className="min-w-0">
              <div className="flex items-center gap-2">
                <h1
                  className="text-[18px] font-semibold tracking-tight leading-none"
                  style={{ color: "var(--text-primary)" }}
                >
                  DWOrigins Super
                </h1>
                <span
                  className="text-[11px] font-mono-tabular px-1.5 py-0.5 rounded-[4px] border"
                  style={{
                    backgroundColor: "var(--surface-elevated)",
                    borderColor: "var(--border-hairline)",
                    color: "var(--accent-gold)",
                  }}
                >
                  x64 Engine
                </span>
              </div>
              <p
                className="mt-1 text-[12px] truncate"
                style={{ color: "var(--text-secondary)" }}
              >
                Dynasty Warriors: Origins · Real-Time Tactical Trainer
              </p>
            </div>
          </div>

          {/* Live Game Telemetry & Panic Restore Strip */}
          <div className="flex flex-wrap items-center gap-2">
            {/* Process Status Pill */}
            <button
              type="button"
              onClick={() => void attachProcess()}
              title="Re-scan for DWORIGINS.exe"
              className="h-8 px-3 rounded-[8px] border flex items-center gap-2 text-[12px] font-mono-tabular transition-colors duration-[140ms] cursor-pointer hover:bg-[#1D2532]"
              style={{
                backgroundColor: "var(--surface-elevated)",
                borderColor:
                  processStatus.state === "attached"
                    ? "rgba(16, 185, 129, 0.35)"
                    : "var(--border-hairline)",
                color: "var(--text-primary)",
              }}
            >
              <span
                className="w-2 h-2 rounded-full shrink-0"
                style={{ backgroundColor: statusDotColor }}
              />
              <span className="whitespace-nowrap">{statusLabel}</span>
              <RefreshCw
                size={12}
                strokeWidth={1.5}
                style={{ color: "var(--text-muted)" }}
              />
            </button>

            {/* Active Mods Counter */}
            <div
              className="h-8 px-2.5 rounded-[8px] border flex items-center gap-1.5 text-[12px] font-mono-tabular"
              style={{
                backgroundColor: "var(--surface-elevated)",
                borderColor: "var(--border-hairline)",
                color:
                  activeCount > 0
                    ? "var(--status-emerald)"
                    : "var(--text-secondary)",
              }}
            >
              <span className="font-semibold">{activeCount}</span>
              <span>Active</span>
            </div>

            {/* Protection / Elevation Badge */}
            <div
              className="h-8 px-2.5 rounded-[8px] border flex items-center gap-1.5 text-[12px]"
              style={{
                backgroundColor: "var(--surface-elevated)",
                borderColor: "var(--border-hairline)",
                color: processStatus.is_elevated
                  ? "var(--status-emerald)"
                  : "var(--status-amber)",
              }}
            >
              {processStatus.is_elevated ? (
                <ShieldCheck size={14} strokeWidth={1.5} />
              ) : (
                <ShieldAlert size={14} strokeWidth={1.5} />
              )}
              <span className="whitespace-nowrap font-medium">
                {processStatus.is_elevated ? "Admin" : "Standard"}
                {processStatus.debug_privilege ? " · SeDebug" : ""}
                {safeMode ? " · Safe" : ""}
              </span>
            </div>

            {/* Prominent Emergency Restore All Button */}
            <button
              type="button"
              onClick={() => void emergencyRestoreAll()}
              title="Immediately restore all patched memory and free caves (Ctrl+Shift+R)"
              className="h-8 px-3 rounded-[8px] border flex items-center gap-2 text-[12px] font-semibold transition-colors duration-[140ms] cursor-pointer hover:bg-[#EF4444]/20"
              style={{
                backgroundColor:
                  activeCount > 0
                    ? "var(--status-danger-dim)"
                    : "var(--surface-elevated)",
                borderColor:
                  activeCount > 0
                    ? "rgba(239, 68, 68, 0.45)"
                    : "var(--border-hairline)",
                color:
                  activeCount > 0
                    ? "var(--status-danger)"
                    : "var(--text-secondary)",
              }}
            >
              <EmergencyRestoreIcon size={14} />
              <span className="whitespace-nowrap">Emergency Restore All</span>
            </button>
          </div>
        </div>
      </section>

      {/* Non-Clipping Horizontal Segmented Category Navigation */}
      <nav
        aria-label="Trainer Categories"
        className="shrink-0 px-6 py-2.5 border-b"
        style={{
          backgroundColor: "var(--surface-base)",
          borderColor: "var(--border-hairline)",
        }}
      >
        <div
          ref={tabBarRef}
          className="relative inline-flex items-center p-1 rounded-[10px] border gap-1"
          style={{
            backgroundColor: "var(--surface-rail)",
            borderColor: "var(--border-hairline)",
          }}
        >
          {/* Animated Active Segmented Indicator */}
          {indicator.width > 0 && (
            <div
              aria-hidden="true"
              className="absolute top-1 bottom-1 rounded-[8px] border transition-transform duration-[220ms]"
              style={{
                left: 0,
                width: `${indicator.width}px`,
                transform: `translateX(${indicator.left}px)`,
                transitionTimingFunction: "var(--ease-tactical)",
                backgroundColor: "var(--surface-raised)",
                borderColor: "rgba(225, 29, 72, 0.35)",
              }}
            />
          )}

          {ESSENTIALS_TABS.map((t) => {
            const active = essentialsTab === t.id;
            const tabActiveCount = ESSENTIALS_CARDS.filter((c) => c.tab === t.id).reduce(
              (acc, c) => {
                if (c.entryId && activeEntryIds[c.entryId]) return acc + 1;
                if (c.bundleIds && c.bundleIds.every((id) => !!activeEntryIds[id]))
                  return acc + 1;
                if (c.options?.some((o) => o.id && activeEntryIds[o.id]))
                  return acc + 1;
                return acc;
              },
              0
            );
            return (
              <button
                key={t.id}
                ref={(el) => {
                  tabButtonRefs.current[t.id] = el;
                }}
                type="button"
                onClick={() => setEssentialsTab(t.id)}
                className="relative z-10 h-8 px-3.5 rounded-[8px] flex items-center gap-2 text-[13px] font-medium whitespace-nowrap shrink-0 transition-colors duration-[140ms] cursor-pointer"
                style={{
                  color: active ? "var(--text-primary)" : "var(--text-secondary)",
                }}
              >
                <span>{t.label}</span>
                {tabActiveCount > 0 && (
                  <span
                    className="text-[11px] font-mono-tabular px-1.5 py-0.5 rounded-[4px]"
                    style={{
                      backgroundColor: "var(--accent-crimson-dim)",
                      color: "var(--accent-crimson)",
                    }}
                  >
                    {tabActiveCount}
                  </span>
                )}
              </button>
            );
          })}
        </div>
      </nav>

      {loadingTable && (
        <div
          className="p-8 text-center text-[13px]"
          style={{ color: "var(--text-secondary)" }}
        >
          Indexing Cheat Table...
        </div>
      )}

      {tableError && (
        <div
          className="m-6 p-3 rounded-[8px] border text-[13px]"
          style={{
            backgroundColor: "var(--status-danger-dim)",
            borderColor: "rgba(239, 68, 68, 0.35)",
            color: "var(--status-danger)",
          }}
        >
          {tableError}
        </div>
      )}

      {!loadingTable && (
        <div ref={wrapperRef} className="flex-1 overflow-y-auto p-6">
          <div ref={contentRef} className="max-w-5xl">
            <div className="grid grid-cols-1 lg:grid-cols-2 gap-3.5">
              {cardsInTab.map((card) => (
                <EssentialsCard key={card.key} card={card} />
              ))}
            </div>
          </div>
        </div>
      )}
    </main>
  );
}
