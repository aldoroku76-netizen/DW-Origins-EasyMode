// DWOrigins Super — Created by Timotius | Copyright (c) 2026 Timotius. All Rights Reserved.

import { Shield, ShieldOff } from "lucide-react";
import {
  ESSENTIALS_CARDS,
  ESSENTIALS_TABS,
  type EssentialsTabId,
} from "../data/essentials";
import { useLenisScroll } from "../hooks/useLenisScroll";
import { useLauncherStore } from "../store/useLauncherStore";
import {
  CrossedBladesDuelIcon,
  EconomyCoinsIcon,
  SupplyPackIcon,
  type TacticalIconProps,
  VitalsCrestIcon,
} from "./icons/TacticalIcons";

const TAB_ICONS: Record<
  EssentialsTabId,
  (props: TacticalIconProps) => React.JSX.Element
> = {
  combat: VitalsCrestIcon,
  items: SupplyPackIcon,
  economy: EconomyCoinsIcon,
  duel: CrossedBladesDuelIcon,
};

export function CategoryRail() {
  const essentialsTab = useLauncherStore((s) => s.essentialsTab);
  const activeEntryIds = useLauncherStore((s) => s.activeEntryIds);
  const safeMode = useLauncherStore((s) => s.safeMode);
  const stats = useLauncherStore((s) => s.stats);

  const setEssentialsTab = useLauncherStore((s) => s.setEssentialsTab);
  const setSafeMode = useLauncherStore((s) => s.setSafeMode);

  const { wrapperRef, contentRef } = useLenisScroll<HTMLDivElement>();

  const activeCount = Object.keys(activeEntryIds).length;

  const getTabActiveCount = (tabId: EssentialsTabId): number => {
    let count = 0;
    for (const card of ESSENTIALS_CARDS) {
      if (card.tab !== tabId) continue;
      if (card.kind === "toggle" && card.entryId && activeEntryIds[card.entryId]) {
        count += 1;
      } else if (
        card.kind === "bundle" &&
        card.bundleIds &&
        card.bundleIds.every((id) => !!activeEntryIds[id])
      ) {
        count += 1;
      } else if (card.kind === "exclusive_group" && card.options) {
        if (card.options.some((o) => o.id && activeEntryIds[o.id])) {
          count += 1;
        }
      }
    }
    return count;
  };

  return (
    <aside
      className="w-56 shrink-0 flex flex-col border-r h-full"
      style={{
        backgroundColor: "var(--surface-rail)",
        borderColor: "var(--border-hairline)",
      }}
    >
      {/* Scrollable Category Rail */}
      <div ref={wrapperRef} className="flex-1 overflow-y-auto px-3 py-4">
        <div ref={contentRef}>
          <div>
            <div
              className="px-2 pb-2 text-[11px] font-semibold uppercase tracking-[0.06em]"
              style={{ color: "var(--text-muted)" }}
            >
              Trainer Modules
            </div>
            <div className="flex flex-col gap-1">
              {ESSENTIALS_TABS.map((tab) => {
                const Icon = TAB_ICONS[tab.id];
                const isSelected = essentialsTab === tab.id;
                const tabActive = getTabActiveCount(tab.id);
                const tabTotal = ESSENTIALS_CARDS.filter(
                  (c) => c.tab === tab.id
                ).length;

                return (
                  <button
                    key={tab.id}
                    type="button"
                    onClick={() => setEssentialsTab(tab.id)}
                    className="relative h-9 px-2.5 rounded-[8px] flex items-center justify-between text-[13px] transition-colors duration-[140ms] cursor-pointer hover:bg-[#161C26]"
                    style={{
                      backgroundColor: isSelected
                        ? "var(--surface-raised)"
                        : "transparent",
                      color: isSelected
                        ? "var(--text-primary)"
                        : "var(--text-secondary)",
                    }}
                  >
                    {isSelected && (
                      <span
                        className="absolute left-0 top-1.5 bottom-1.5 w-[3px] rounded-r-[2px]"
                        style={{ backgroundColor: "var(--accent-crimson)" }}
                      />
                    )}
                    <span className="flex items-center gap-2.5 min-w-0">
                      <Icon
                        size={16}
                        style={{
                          color: isSelected
                            ? "var(--accent-crimson)"
                            : "var(--text-muted)",
                        }}
                      />
                      <span className="truncate font-medium">{tab.label}</span>
                    </span>
                    <span
                      className="text-[11px] font-mono-tabular shrink-0 pl-2"
                      style={{
                        color:
                          tabActive > 0
                            ? "var(--status-emerald)"
                            : "var(--text-muted)",
                      }}
                    >
                      {tabActive > 0 ? `${tabActive}/${tabTotal}` : tabTotal}
                    </span>
                  </button>
                );
              })}
            </div>
          </div>
        </div>
      </div>

      {/* Standalone Engine Summary */}
      <div
        className="px-3 py-3 border-t space-y-1.5"
        style={{ borderColor: "var(--border-hairline)" }}
      >
        <div className="flex items-center justify-between text-[11px]">
          <span style={{ color: "var(--text-muted)" }}>Runtime</span>
          <span
            className="font-mono-tabular"
            style={{ color: "var(--text-secondary)" }}
          >
            Standalone x64
          </span>
        </div>
        <div className="flex items-center justify-between text-[11px]">
          <span style={{ color: "var(--text-muted)" }}>Engine hooks</span>
          <span
            className="font-mono-tabular"
            style={{ color: "var(--text-secondary)" }}
          >
            {stats?.script_count ?? 22} · {stats?.value_count ?? 8} fields
          </span>
        </div>
        <div className="flex items-center justify-between text-[11px]">
          <span style={{ color: "var(--text-muted)" }}>Active patches</span>
          <span
            className="font-mono-tabular font-semibold"
            style={{
              color:
                activeCount > 0 ? "var(--status-emerald)" : "var(--text-muted)",
            }}
          >
            {activeCount}
          </span>
        </div>
      </div>

      {/* Safe Mode Guard */}
      <div
        className="px-3 py-3 border-t"
        style={{ borderColor: "var(--border-hairline)" }}
      >
        <button
          type="button"
          onClick={() => setSafeMode(!safeMode)}
          className="w-full flex items-center justify-between px-2.5 py-2 rounded-[8px] border text-[12px] transition-colors duration-[140ms] cursor-pointer"
          style={{
            backgroundColor: safeMode
              ? "var(--surface-elevated)"
              : "var(--accent-crimson-dim)",
            borderColor: safeMode
              ? "var(--border-hairline)"
              : "rgba(225, 29, 72, 0.38)",
            color: "var(--text-primary)",
          }}
        >
          <span className="flex items-center gap-2">
            {safeMode ? (
              <Shield
                size={15}
                strokeWidth={1.5}
                style={{ color: "var(--status-emerald)" }}
              />
            ) : (
              <ShieldOff
                size={15}
                strokeWidth={1.5}
                style={{ color: "var(--accent-crimson)" }}
              />
            )}
            <span className="font-medium">Safe mode</span>
          </span>
          <span
            className="text-[11px] font-mono-tabular"
            style={{
              color: safeMode
                ? "var(--status-emerald)"
                : "var(--accent-crimson)",
            }}
          >
            {safeMode ? "Guarded" : "Unlocked"}
          </span>
        </button>
      </div>
    </aside>
  );
}
