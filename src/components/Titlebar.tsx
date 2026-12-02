// DWOrigins Super — Created by Timotius | Copyright (c) 2026 Timotius. All Rights Reserved.

import { getCurrentWindow } from "@tauri-apps/api/window";
import { Minus, Square, X } from "lucide-react";
import { useLauncherStore } from "../store/useLauncherStore";
import { BrandEmblem } from "./icons/TacticalIcons";

export function Titlebar() {
  const ownershipMeta = useLauncherStore((s) => s.ownershipMeta);
  const version = ownershipMeta?.version ?? "1.0.0";
  const appWindow = getCurrentWindow();

  return (
    <header
      data-tauri-drag-region
      className="h-11 shrink-0 flex items-center justify-between px-4 border-b select-none"
      style={{
        backgroundColor: "var(--surface-void)",
        borderColor: "var(--border-hairline)",
      }}
    >
      {/* Left: Brand Monogram + Author Lockup */}
      <div className="flex items-center gap-2.5 pointer-events-none">
        <BrandEmblem size={22} className="shrink-0" />
        <span
          className="text-[14px] font-semibold tracking-tight"
          style={{ color: "var(--text-primary)" }}
        >
          DWOrigins Super
        </span>
        <span
          className="text-[11px] font-medium px-1.5 py-0.5 rounded-[4px] border"
          style={{
            backgroundColor: "var(--surface-elevated)",
            borderColor: "var(--border-hairline)",
            color: "#D4AF6A",
          }}
        >
          by Timotius
        </span>
        <span
          className="text-[11px] font-mono-tabular px-1.5 py-0.5 rounded-[4px] border"
          style={{
            backgroundColor: "var(--surface-elevated)",
            borderColor: "var(--border-hairline)",
            color: "var(--text-muted)",
          }}
        >
          v{version}
        </span>
      </div>

      {/* Right: Native Window Controls */}
      <div className="flex items-center gap-1">
        <button
          type="button"
          aria-label="Minimize window"
          onClick={() => void appWindow.minimize()}
          className="w-7 h-7 flex items-center justify-center rounded-[6px] transition-colors duration-[140ms] hover:bg-[#1D2532] cursor-pointer"
          style={{ color: "var(--text-secondary)" }}
        >
          <Minus size={14} strokeWidth={1.5} />
        </button>
        <button
          type="button"
          aria-label="Maximize window"
          onClick={() => void appWindow.toggleMaximize()}
          className="w-7 h-7 flex items-center justify-center rounded-[6px] transition-colors duration-[140ms] hover:bg-[#1D2532] cursor-pointer"
          style={{ color: "var(--text-secondary)" }}
        >
          <Square size={12} strokeWidth={1.5} />
        </button>
        <button
          type="button"
          aria-label="Close window"
          onClick={() => void appWindow.close()}
          className="w-7 h-7 flex items-center justify-center rounded-[6px] transition-colors duration-[140ms] hover:bg-[#E11D48] hover:text-white cursor-pointer"
          style={{ color: "var(--text-secondary)" }}
        >
          <X size={14} strokeWidth={1.5} />
        </button>
      </div>
    </header>
  );
}
