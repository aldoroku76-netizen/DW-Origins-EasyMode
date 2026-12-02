// DWOrigins Super — Created by Timotius | Copyright (c) 2026 Timotius. All Rights Reserved.

import { X } from "lucide-react";
import { useEffect } from "react";
import { AboutLicenseModal } from "./components/AboutLicenseModal";
import { CategoryRail } from "./components/CategoryRail";
import { EssentialsView } from "./components/EssentialsView";
import { ScriptInspectorDrawer } from "./components/ScriptInspectorDrawer";
import { TelemetryDrawer } from "./components/TelemetryDrawer";
import { Titlebar } from "./components/Titlebar";
import { useLauncherStore } from "./store/useLauncherStore";

export default function App() {
  const init = useLauncherStore((s) => s.init);
  const statusBanner = useLauncherStore((s) => s.statusBanner);
  const dismissBanner = useLauncherStore((s) => s.dismissBanner);
  const setAboutModalOpen = useLauncherStore((s) => s.setAboutModalOpen);
  const emergencyRestoreAll = useLauncherStore((s) => s.emergencyRestoreAll);
  const inspectEntry = useLauncherStore((s) => s.inspectEntry);

  useEffect(() => {
    void init();
  }, [init]);

  useEffect(() => {
    const onKeyDown = (e: KeyboardEvent) => {
      if (
        (e.ctrlKey || e.metaKey) &&
        e.shiftKey &&
        e.key.toLowerCase() === "r"
      ) {
        e.preventDefault();
        void emergencyRestoreAll();
      } else if (e.key === "Escape") {
        setAboutModalOpen(false);
        void inspectEntry(null);
      }
    };
    window.addEventListener("keydown", onKeyDown);
    return () => window.removeEventListener("keydown", onKeyDown);
  }, [setAboutModalOpen, emergencyRestoreAll, inspectEntry]);

  return (
    <div
      className="h-screen w-screen flex flex-col overflow-hidden"
      style={{
        backgroundColor: "var(--surface-rail)",
        color: "var(--text-primary)",
      }}
    >
      <Titlebar />

      {statusBanner && (
        <div
          className="px-4 py-2 border-b flex items-center justify-between text-[12px] shrink-0"
          style={{
            backgroundColor:
              statusBanner.kind === "error"
                ? "var(--status-danger-dim)"
                : statusBanner.kind === "success"
                ? "var(--status-emerald-dim)"
                : "var(--surface-elevated)",
            borderColor: "var(--border-hairline)",
            color:
              statusBanner.kind === "error"
                ? "var(--status-danger)"
                : statusBanner.kind === "success"
                ? "var(--status-emerald)"
                : "var(--text-primary)",
          }}
        >
          <span className="font-mono-tabular truncate">{statusBanner.text}</span>
          <button
            type="button"
            aria-label="Dismiss notification"
            onClick={dismissBanner}
            className="cursor-pointer ml-3"
          >
            <X size={14} strokeWidth={1.5} />
          </button>
        </div>
      )}

      {/* Main 3-Pane Workspace */}
      <div className="flex-1 min-h-0 flex overflow-hidden">
        <CategoryRail />
        <div className="relative flex-1 min-w-0 flex flex-col overflow-hidden">
          <div className="flex-1 min-h-0 flex overflow-hidden">
            <EssentialsView />
            <ScriptInspectorDrawer />
          </div>

          {/* Ambient Canvas Micro-Watermark */}
          <div
            aria-hidden="true"
            className="pointer-events-none select-none absolute bottom-11 right-5 z-10 opacity-[0.055] font-mono-tabular text-[10px] tracking-[0.18em] uppercase"
            style={{ color: "var(--text-primary)" }}
          >
            CREATED BY TIMOTIUS · IP PROTECTED
          </div>

          <TelemetryDrawer />
        </div>
      </div>

      <AboutLicenseModal />
    </div>
  );
}
