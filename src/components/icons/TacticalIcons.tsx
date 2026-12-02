// DWOrigins Super — Created by Timotius | Copyright (c) 2026 Timotius. All Rights Reserved.

import type { SVGProps } from "react";

export interface TacticalIconProps extends SVGProps<SVGSVGElement> {
  size?: number;
}

/** Bespoke Halberd/Blade & Imperial Seal Monogram brand emblem for DWOrigins Super. */
export function BrandEmblem({ size = 24, className, ...props }: TacticalIconProps) {
  return (
    <svg
      width={size}
      height={size}
      viewBox="0 0 64 64"
      fill="none"
      aria-hidden="true"
      className={className}
      {...props}
    >
      <polygon
        points="18,4 46,4 60,18 60,46 46,60 18,60 4,46 4,18"
        fill="#0B0E14"
        stroke="#253042"
        strokeWidth="2"
      />
      <polygon
        points="20,7.5 44,7.5 56.5,20 56.5,44 44,56.5 20,56.5 7.5,44 7.5,20"
        fill="none"
        stroke="#D4AF6A"
        strokeOpacity="0.32"
        strokeWidth="1.2"
      />
      {/* Left & Right Crescent Halberd Blades */}
      <path d="M30 27.5 L12.5 16.5 C15 24.5 18.5 30 24.5 34.5 L30 31.5 Z" fill="#BE123C" />
      <path d="M30 27.5 L12.5 16.5 L22.5 28.5 L30 30 Z" fill="#F43F5E" />
      <path d="M34 27.5 L51.5 16.5 C49 24.5 45.5 30 39.5 34.5 L34 31.5 Z" fill="#9F1239" />
      <path d="M34 27.5 L51.5 16.5 L41.5 28.5 L34 30 Z" fill="#E11D48" />
      {/* Vertical Spear Spine */}
      <polygon points="32,7.5 34.6,23.5 32,56.5" fill="#9F1239" />
      <polygon points="32,7.5 29.4,23.5 32,56.5" fill="#F43F5E" />
      {/* Imperial Gold Crossguard Diamond */}
      <polygon
        points="32,23.5 39.5,31 32,38.5 24.5,31"
        fill="#0B0E14"
        stroke="#D4AF6A"
        strokeWidth="2.2"
      />
      <polygon points="32,27 35.8,31 32,35 28.2,31" fill="#EED49B" />
      <rect x="29.5" y="45" width="5" height="2.2" rx="0.8" fill="#D4AF6A" />
    </svg>
  );
}

/** Chamfered Vitals Crest — Health / Musou / Battle Qi & Combat Tab */
export function VitalsCrestIcon({ size = 18, ...props }: TacticalIconProps) {
  return (
    <svg width={size} height={size} viewBox="0 0 24 24" fill="none" stroke="currentColor" strokeWidth={2} strokeLinecap="square" strokeLinejoin="miter" {...props}>
      <polygon points="5,3 19,3 21,5 21,13 12,21 3,13 3,5" />
      <path d="M12 7v8" />
      <path d="M8.5 10.5H15.5" />
    </svg>
  );
}

/** Awakening Flame — Fury / Rage Invincibility */
export function AwakeningFlameIcon({ size = 18, ...props }: TacticalIconProps) {
  return (
    <svg width={size} height={size} viewBox="0 0 24 24" fill="none" stroke="currentColor" strokeWidth={2} strokeLinecap="square" strokeLinejoin="miter" {...props}>
      <polygon points="12,2 17,9 15,12 19,14 15,21 9,21 5,14 9,10 9,6" />
      <polygon points="12,12 14,15.5 12,18.5 10,15.5" />
    </svg>
  );
}

/** Companion Imperial Banner */
export function CompanionBannerIcon({ size = 18, ...props }: TacticalIconProps) {
  return (
    <svg width={size} height={size} viewBox="0 0 24 24" fill="none" stroke="currentColor" strokeWidth={2} strokeLinecap="square" strokeLinejoin="miter" {...props}>
      <path d="M5 3v18" />
      <polygon points="5,4 19,4 16,9 19,14 5,14" />
      <path d="M9.5 9h3" />
    </svg>
  );
}

/** Shattered Officer Fortitude Shield */
export function ShieldBreakIcon({ size = 18, ...props }: TacticalIconProps) {
  return (
    <svg width={size} height={size} viewBox="0 0 24 24" fill="none" stroke="currentColor" strokeWidth={2} strokeLinecap="square" strokeLinejoin="miter" {...props}>
      <polygon points="4,4 20,4 20,12 12,21 4,12" />
      <path d="M14 4l-4 6 3 2-3 6" />
    </svg>
  );
}

/** Twin Honed Combat Blades / Attack & Defense Override */
export function BladeStatsIcon({ size = 18, ...props }: TacticalIconProps) {
  return (
    <svg width={size} height={size} viewBox="0 0 24 24" fill="none" stroke="currentColor" strokeWidth={2} strokeLinecap="square" strokeLinejoin="miter" {...props}>
      <path d="M14 3l7 0 0 7-9.5 9.5-7-7L14 3z" />
      <path d="M7.5 13.5l3 3" />
      <path d="M3 21l3.5-3.5" />
    </svg>
  );
}

/** Warhorse Dash — Chamfered Steed & Twin Speed Chevrons */
export function WarhorseDashIcon({ size = 18, ...props }: TacticalIconProps) {
  return (
    <svg width={size} height={size} viewBox="0 0 24 24" fill="none" stroke="currentColor" strokeWidth={2} strokeLinecap="square" strokeLinejoin="miter" {...props}>
      <path d="M3 10l4-4h6l4 3 3-1v4l-3 2-2 6H8l2-5H4" />
      <path d="M2 15h4" />
      <path d="M3 19h5" />
    </svg>
  );
}

/** Supply Case — Items & Cooldowns */
export function SupplyPackIcon({ size = 18, ...props }: TacticalIconProps) {
  return (
    <svg width={size} height={size} viewBox="0 0 24 24" fill="none" stroke="currentColor" strokeWidth={2} strokeLinecap="square" strokeLinejoin="miter" {...props}>
      <polygon points="5,7 19,7 21,9 21,20 3,20 3,9" />
      <path d="M8 7V4h8v3" />
      <path d="M12 11v5" />
      <path d="M9.5 13.5h5" />
    </svg>
  );
}

/** Tactics Command Scroll */
export function TacticsScrollIcon({ size = 18, ...props }: TacticalIconProps) {
  return (
    <svg width={size} height={size} viewBox="0 0 24 24" fill="none" stroke="currentColor" strokeWidth={2} strokeLinecap="square" strokeLinejoin="miter" {...props}>
      <rect x="5" y="3" width="14" height="18" />
      <path d="M9 8h6" />
      <path d="M9 12h6" />
      <path d="M9 16h3.5" />
    </svg>
  );
}

/** Imperial Coin & Ingot Hex — Grinding & Economy */
export function EconomyCoinsIcon({ size = 18, ...props }: TacticalIconProps) {
  return (
    <svg width={size} height={size} viewBox="0 0 24 24" fill="none" stroke="currentColor" strokeWidth={2} strokeLinecap="square" strokeLinejoin="miter" {...props}>
      <polygon points="12,3 20,7.5 20,16.5 12,21 4,16.5 4,7.5" />
      <rect x="9.5" y="9.5" width="5" height="5" />
    </svg>
  );
}

/** Rising Tactical Chevrons — Kill & Proficiency Multipliers */
export function ProficiencyCrestIcon({ size = 18, ...props }: TacticalIconProps) {
  return (
    <svg width={size} height={size} viewBox="0 0 24 24" fill="none" stroke="currentColor" strokeWidth={2} strokeLinecap="square" strokeLinejoin="miter" {...props}>
      <path d="M5 17l7-6 7 6" />
      <path d="M5 11l7-6 7 6" />
      <path d="M8 20h8" />
    </svg>
  );
}

/** Crossed Blades — Duel Tab & Instant Win Duel */
export function CrossedBladesDuelIcon({ size = 18, ...props }: TacticalIconProps) {
  return (
    <svg width={size} height={size} viewBox="0 0 24 24" fill="none" stroke="currentColor" strokeWidth={2} strokeLinecap="square" strokeLinejoin="miter" {...props}>
      <path d="M4 4l15 15" />
      <path d="M16 19l4 0 0-4" />
      <path d="M20 4L5 19" />
      <path d="M4 15l0 4 4 0" />
      <path d="M7 13l4 4" />
      <path d="M17 13l-4 4" />
    </svg>
  );
}

/** Chrono Octagon Lock — Freeze Duel Timer */
export function ChronoFreezeIcon({ size = 18, ...props }: TacticalIconProps) {
  return (
    <svg width={size} height={size} viewBox="0 0 24 24" fill="none" stroke="currentColor" strokeWidth={2} strokeLinecap="square" strokeLinejoin="miter" {...props}>
      <polygon points="8,3 16,3 21,8 21,16 16,21 8,21 3,16 3,8" />
      <path d="M12 7v5l3.5 2" />
    </svg>
  );
}

/** Terminal Audit Icon */
export function TerminalAuditIcon({ size = 16, ...props }: TacticalIconProps) {
  return (
    <svg width={size} height={size} viewBox="0 0 24 24" fill="none" stroke="currentColor" strokeWidth={2} strokeLinecap="square" strokeLinejoin="miter" {...props}>
      <rect x="3" y="4" width="18" height="16" />
      <path d="M7 9l3.5 3L7 15" />
      <path d="M13 15h4" />
    </svg>
  );
}

/** Memory Cave / Code Inspector Chip */
export function MemoryCaveIcon({ size = 16, ...props }: TacticalIconProps) {
  return (
    <svg width={size} height={size} viewBox="0 0 24 24" fill="none" stroke="currentColor" strokeWidth={2} strokeLinecap="square" strokeLinejoin="miter" {...props}>
      <rect x="6" y="6" width="12" height="12" />
      <path d="M9 3v3M15 3v3M9 18v3M15 18v3M3 9h3M3 15h3M18 9h3M18 15h3" />
    </svg>
  );
}

/** Emergency Restore Tactical Reset */
export function EmergencyRestoreIcon({ size = 16, ...props }: TacticalIconProps) {
  return (
    <svg width={size} height={size} viewBox="0 0 24 24" fill="none" stroke="currentColor" strokeWidth={2} strokeLinecap="square" strokeLinejoin="miter" {...props}>
      <path d="M4 12a8 8 0 1 0 3-6.2L4 8" />
      <path d="M4 4v4h4" />
      <path d="M12 8v5" />
      <path d="M12 16h.01" />
    </svg>
  );
}
