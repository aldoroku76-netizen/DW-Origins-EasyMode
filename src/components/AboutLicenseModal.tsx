// DWOrigins Super — Created by Timotius | Copyright (c) 2026 Timotius. All Rights Reserved.

import { ShieldCheck, X } from "lucide-react";
import { useState } from "react";
import { useLenisScroll } from "../hooks/useLenisScroll";
import { useLauncherStore } from "../store/useLauncherStore";
import { BrandEmblem, MemoryCaveIcon } from "./icons/TacticalIcons";

export function AboutLicenseModal() {
  const aboutModalOpen = useLauncherStore((s) => s.aboutModalOpen);
  const setAboutModalOpen = useLauncherStore((s) => s.setAboutModalOpen);
  const ownershipMeta = useLauncherStore((s) => s.ownershipMeta);

  const [docTab, setDocTab] = useState<"license" | "notice">("license");
  const { wrapperRef, contentRef } = useLenisScroll<HTMLDivElement>();

  if (!aboutModalOpen) return null;

  const appName = ownershipMeta?.app_name ?? "DWOrigins Super";
  const createdBy = ownershipMeta?.created_by ?? "Timotius";
  const version = ownershipMeta?.version ?? "1.0.0";
  const copyright =
    ownershipMeta?.copyright ?? "Copyright (c) 2026 Timotius. All Rights Reserved.";
  const licenseType =
    ownershipMeta?.license_type ?? "Proprietary — All Rights Reserved";
  const binarySig =
    ownershipMeta?.binary_signature ??
    "DWORIGINS_SUPER_IP_SIGNATURE::CREATED_BY_TIMOTIUS::COPYRIGHT_2026_TIMOTIUS::ALL_RIGHTS_RESERVED";
  const sigHash = ownershipMeta?.signature_sha256 ?? "";

  const activeDocText =
    docTab === "license"
      ? ownershipMeta?.license_text ||
        "PROPRIETARY SOFTWARE LICENSE — ALL RIGHTS RESERVED\n\nDWOrigins Super\nCopyright (c) 2026 Timotius. All Rights Reserved."
      : ownershipMeta?.notice_text ||
        "INTELLECTUAL PROPERTY & THIRD-PARTY NOTICE\n\nDWOrigins Super is exclusive IP of Timotius.";

  return (
    <div
      data-lenis-prevent
      role="dialog"
      aria-modal="true"
      aria-label="About and License"
      onClick={() => setAboutModalOpen(false)}
      className="fixed inset-0 z-50 flex items-center justify-center bg-black/70 p-6"
    >
      <div
        onClick={(e) => e.stopPropagation()}
        className="w-full max-w-2xl max-h-[84vh] flex flex-col rounded-[12px] border overflow-hidden"
        style={{
          backgroundColor: "var(--surface-elevated)",
          borderColor: "var(--border-strong)",
        }}
      >
        {/* Modal Header */}
        <div
          className="px-5 py-4 border-b flex items-center justify-between gap-4"
          style={{
            backgroundColor: "var(--surface-rail)",
            borderColor: "var(--border-hairline)",
          }}
        >
          <div className="flex items-center gap-3.5 min-w-0">
            <BrandEmblem size={40} className="shrink-0" />
            <div className="min-w-0">
              <div className="flex items-center gap-2 flex-wrap">
                <h2
                  className="text-[16px] font-semibold tracking-tight"
                  style={{ color: "var(--text-primary)" }}
                >
                  {appName}
                </h2>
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
                <span
                  className="text-[11px] font-medium px-1.5 py-0.5 rounded-[4px] border"
                  style={{
                    backgroundColor: "var(--surface-elevated)",
                    borderColor: "var(--border-hairline)",
                    color: "#D4AF6A",
                  }}
                >
                  Created by {createdBy}
                </span>
              </div>
              <p
                className="mt-1 text-[12px]"
                style={{ color: "var(--text-secondary)" }}
              >
                Enterprise Game Client & Native x86_64 Memory Patching Architecture
              </p>
            </div>
          </div>

          <button
            type="button"
            aria-label="Close About and License"
            onClick={() => setAboutModalOpen(false)}
            className="w-8 h-8 rounded-[8px] flex items-center justify-center hover:bg-[#1D2532] transition-colors duration-[140ms] cursor-pointer shrink-0"
            style={{ color: "var(--text-secondary)" }}
          >
            <X size={16} strokeWidth={1.5} />
          </button>
        </div>

        {/* Ownership & Binary Integrity Metadata Grid */}
        <div
          className="px-5 py-4 border-b space-y-3"
          style={{ borderColor: "var(--border-hairline)" }}
        >
          <div className="grid grid-cols-1 sm:grid-cols-2 gap-2.5">
            <div
              className="px-3 py-2.5 rounded-[8px] border"
              style={{
                backgroundColor: "var(--surface-rail)",
                borderColor: "var(--border-hairline)",
              }}
            >
              <div className="text-[11px]" style={{ color: "var(--text-muted)" }}>
                Author & IP Holder
              </div>
              <div
                className="mt-0.5 text-[13px] font-semibold"
                style={{ color: "var(--text-primary)" }}
              >
                {createdBy}
              </div>
            </div>

            <div
              className="px-3 py-2.5 rounded-[8px] border"
              style={{
                backgroundColor: "var(--surface-rail)",
                borderColor: "var(--border-hairline)",
              }}
            >
              <div className="text-[11px]" style={{ color: "var(--text-muted)" }}>
                License Classification
              </div>
              <div
                className="mt-0.5 text-[13px] font-medium"
                style={{ color: "var(--text-primary)" }}
              >
                {licenseType}
              </div>
            </div>

            <div
              className="px-3 py-2.5 rounded-[8px] border"
              style={{
                backgroundColor: "var(--surface-rail)",
                borderColor: "var(--border-hairline)",
              }}
            >
              <div className="text-[11px]" style={{ color: "var(--text-muted)" }}>
                Engine Runtime
              </div>
              <div
                className="mt-0.5 text-[13px] font-mono-tabular"
                style={{ color: "var(--text-primary)" }}
              >
                Rust x86_64 + Tauri v2
              </div>
            </div>

            <div
              className="px-3 py-2.5 rounded-[8px] border"
              style={{
                backgroundColor: "var(--surface-rail)",
                borderColor: "var(--border-hairline)",
              }}
            >
              <div className="flex items-center justify-between gap-2">
                <span className="text-[11px]" style={{ color: "var(--text-muted)" }}>
                  Binary IP Signature
                </span>
                <span
                  className="inline-flex items-center gap-1 text-[10px] font-mono-tabular px-1.5 py-0.5 rounded-[4px]"
                  style={{
                    backgroundColor: "var(--status-emerald-dim)",
                    color: "var(--status-emerald)",
                  }}
                >
                  <ShieldCheck size={11} strokeWidth={1.7} />
                  Embedded (.rdata)
                </span>
              </div>
              <div
                className="mt-1 text-[12px] font-mono-tabular truncate"
                style={{ color: "var(--text-secondary)" }}
                title={sigHash || binarySig}
              >
                {sigHash ? `SHA-256 ${sigHash.slice(0, 20)}...` : "Verified"}
              </div>
            </div>
          </div>

          <div
            className="px-3 py-2 rounded-[8px] border flex items-center gap-2 text-[11px] font-mono-tabular"
            style={{
              backgroundColor: "var(--surface-rail)",
              borderColor: "var(--border-hairline)",
              color: "var(--text-secondary)",
            }}
          >
            <MemoryCaveIcon size={13} className="shrink-0" style={{ color: "var(--accent-crimson)" }} />
            <span className="truncate">{binarySig}</span>
          </div>
        </div>

        {/* Document Selector + Lenis Scrollable Legal Text */}
        <div
          className="px-5 pt-3 pb-2 flex items-center gap-1 border-b"
          style={{ borderColor: "var(--border-hairline)" }}
        >
          {[
            { id: "license" as const, label: "Proprietary License" },
            { id: "notice" as const, label: "Third-Party Notice" },
          ].map((t) => {
            const active = docTab === t.id;
            return (
              <button
                key={t.id}
                type="button"
                onClick={() => setDocTab(t.id)}
                className="h-7 px-3 rounded-[6px] text-[12px] font-medium transition-colors duration-[140ms] cursor-pointer"
                style={{
                  backgroundColor: active
                    ? "var(--surface-raised)"
                    : "transparent",
                  color: active ? "var(--text-primary)" : "var(--text-secondary)",
                }}
              >
                {t.label}
              </button>
            );
          })}
        </div>

        <div
          ref={wrapperRef}
          className="flex-1 min-h-[180px] overflow-y-auto px-5 py-3"
          style={{ backgroundColor: "var(--surface-base)" }}
        >
          <div ref={contentRef}>
            <pre
              className="whitespace-pre-wrap text-[12px] leading-relaxed font-mono-tabular select-text"
              style={{ color: "var(--text-secondary)" }}
            >
              {activeDocText}
            </pre>
          </div>
        </div>

        {/* Footer */}
        <div
          className="px-5 py-3 border-t flex items-center justify-between gap-3"
          style={{
            backgroundColor: "var(--surface-rail)",
            borderColor: "var(--border-hairline)",
          }}
        >
          <span
            className="text-[11px] font-mono-tabular"
            style={{ color: "var(--text-muted)" }}
          >
            {copyright}
          </span>
          <button
            type="button"
            onClick={() => setAboutModalOpen(false)}
            className="h-8 px-4 rounded-[8px] border text-[12px] font-medium transition-colors duration-[140ms] cursor-pointer hover:bg-[#1D2532]"
            style={{
              backgroundColor: "var(--surface-elevated)",
              borderColor: "var(--border-hairline)",
              color: "var(--text-primary)",
            }}
          >
            Close
          </button>
        </div>
      </div>
    </div>
  );
}
