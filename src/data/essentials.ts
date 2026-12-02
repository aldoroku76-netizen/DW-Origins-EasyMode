// DWOrigins Super — Created by Timotius | Copyright (c) 2026 Timotius. All Rights Reserved.

export type EssentialsTabId = "combat" | "items" | "economy" | "duel";

export type FeatureIconKey =
  | "vitals"
  | "awakening"
  | "companion"
  | "shield_break"
  | "blade_stats"
  | "warhorse"
  | "supply"
  | "tactics"
  | "proficiency"
  | "economy"
  | "duel"
  | "chrono";

export interface SubToggleDef {
  id: string;
  label: string;
}

export interface LiveFieldPreset {
  addStep: number;
  maxValue: number;
}

export interface LiveFieldDef {
  id: string;
  label: string;
  unitHint?: string;
  presets?: LiveFieldPreset;
}

export interface EssentialsCardDef {
  key: string;
  tab: EssentialsTabId;
  iconKey: FeatureIconKey;
  title: string;
  subtitle: string;
  kind: "toggle" | "bundle" | "exclusive_group";
  featured?: boolean;
  entryId?: string;
  bundleIds?: string[];
  bundleBadges?: { id: string; label: string }[];
  subToggles?: SubToggleDef[];
  invertSubToggles?: boolean;
  options?: { id: string | null; label: string }[];
  liveFields?: LiveFieldDef[];
}

export const ESSENTIALS_TABS: { id: EssentialsTabId; label: string }[] = [
  { id: "combat", label: "Combat & God Mode" },
  { id: "items", label: "Items & Cooldowns" },
  { id: "economy", label: "Grinding & Economy" },
  { id: "duel", label: "Duel" },
];

export const ESSENTIALS_CARDS: EssentialsCardDef[] = [
  // 1. Combat & God Mode
  {
    key: "god_mode",
    tab: "combat",
    iconKey: "vitals",
    title: "Infinite Health / Musou / Battle Qi",
    subtitle: "Keep vitality, Musou gauge, and Battle Qi locked at maximum during combat.",
    kind: "toggle",
    featured: true,
    entryId: "45903",
    invertSubToggles: true,
    subToggles: [
      { id: "38766", label: "Health" },
      { id: "38767", label: "Musou" },
      { id: "38768", label: "Battle Qi" },
    ],
  },
  {
    key: "awakening_invincibility",
    tab: "combat",
    iconKey: "awakening",
    title: "Awakening Invincibility",
    subtitle: "Prevents damage interruption while Rage or Awakening mode is active.",
    kind: "toggle",
    entryId: "46029",
  },
  {
    key: "companion_musou",
    tab: "combat",
    iconKey: "companion",
    title: "Companion Infinite Musou",
    subtitle: "Keeps your accompanying officer's Musou gauge completely full.",
    kind: "toggle",
    entryId: "46034",
  },
  {
    key: "one_hit_shield",
    tab: "combat",
    iconKey: "shield_break",
    title: "One-Hit Shield Break",
    subtitle: "Shatters officer fortitude gauges in a single heavy strike.",
    kind: "toggle",
    entryId: "46044",
  },
  {
    key: "custom_atk_def",
    tab: "combat",
    iconKey: "blade_stats",
    title: "Custom Attack & Defense",
    subtitle: "Overrides player and companion combat stats live after activating.",
    kind: "toggle",
    featured: true,
    entryId: "45909",
    liveFields: [
      { id: "38771", label: "Player Attack", unitHint: "Float" },
      { id: "38772", label: "Player Defense", unitHint: "Float" },
      { id: "38773", label: "Companion Attack", unitHint: "Float" },
      { id: "38774", label: "Companion Defense", unitHint: "Float" },
    ],
  },

  // 2. Items & Cooldowns
  {
    key: "horse_stamina_combo",
    tab: "items",
    iconKey: "warhorse",
    title: "Unlimited Horse Stamina & Rush/Dash",
    subtitle: "Refills mount dash charges immediately and removes sprint duration drain while riding.",
    kind: "bundle",
    featured: true,
    bundleIds: ["38784", "45974"],
    bundleBadges: [
      { id: "38784", label: "Dash Charges" },
      { id: "45974", label: "Sprint Timer" },
    ],
  },
  {
    key: "meat_buns",
    tab: "items",
    iconKey: "supply",
    title: "Infinite Meat Buns",
    subtitle: "Prevents healing meat buns from decreasing when used in battle.",
    kind: "toggle",
    entryId: "38786",
  },
  {
    key: "portable_items",
    tab: "items",
    iconKey: "supply",
    title: "Infinite Portable Items",
    subtitle: "Keeps equipped battle consumables available without consumption.",
    kind: "toggle",
    entryId: "38787",
  },
  {
    key: "tactics_cd",
    tab: "items",
    iconKey: "tactics",
    title: "No Tactics Cooldown",
    subtitle: "Resets Battle Arts and squad tactics recharge timers immediately.",
    kind: "toggle",
    entryId: "45975",
  },
  {
    key: "companion_switch",
    tab: "items",
    iconKey: "companion",
    title: "Infinite Companion Switch",
    subtitle: "Eliminates the duration countdown when playing as your companion officer.",
    kind: "toggle",
    entryId: "38782",
  },

  // 3. Grinding & Economy
  {
    key: "kill_multiplier",
    tab: "economy",
    iconKey: "proficiency",
    title: "Kill Multiplier",
    subtitle: "Multiplies KO counter gains per defeated enemy soldier.",
    kind: "exclusive_group",
    options: [
      { id: null, label: "Off" },
      { id: "38806", label: "5x" },
      { id: "38807", label: "10x" },
      { id: "38808", label: "32x" },
    ],
  },
  {
    key: "proficiency_multiplier",
    tab: "economy",
    iconKey: "proficiency",
    title: "Proficiency Multiplier",
    subtitle: "Accelerates weapon proficiency rank XP earned in combat.",
    kind: "exclusive_group",
    options: [
      { id: null, label: "Off" },
      { id: "38809", label: "32x" },
      { id: "38810", label: "1024x" },
    ],
  },
  {
    key: "currency_editor",
    tab: "economy",
    iconKey: "economy",
    title: "Live Currency Dashboard",
    subtitle: "Enable once and open your inventory or shop to unlock live editing for all currencies.",
    kind: "toggle",
    featured: true,
    entryId: "38855",
    liveFields: [
      {
        id: "38856",
        label: "Coins",
        unitHint: "Max 999,999",
        presets: { addStep: 10000, maxValue: 999999 },
      },
      {
        id: "38857",
        label: "Battle Merits",
        unitHint: "Max 999",
        presets: { addStep: 10000, maxValue: 999 },
      },
      {
        id: "38859",
        label: "Pyroxene",
        unitHint: "Max 999",
        presets: { addStep: 10000, maxValue: 999 },
      },
      {
        id: "38860",
        label: "Old Coins",
        unitHint: "Max 999",
        presets: { addStep: 10000, maxValue: 999 },
      },
    ],
  },

  // 4. Duel
  {
    key: "instant_win_duel",
    tab: "duel",
    iconKey: "duel",
    title: "Instant Win Duel",
    subtitle: "Fills the duel advantage bar for an immediate victory.",
    kind: "toggle",
    entryId: "38814",
  },
  {
    key: "freeze_duel_timer",
    tab: "duel",
    iconKey: "chrono",
    title: "Freeze Duel Timer",
    subtitle: "Stops the duel clock from advancing during officer duels.",
    kind: "toggle",
    entryId: "38812",
  },
];

export const ALL_ESSENTIAL_ENTRY_IDS = Array.from(
  new Set(
    ESSENTIALS_CARDS.flatMap((c) => [
      ...(c.entryId ? [c.entryId] : []),
      ...(c.bundleIds ?? []),
      ...(c.subToggles?.map((s) => s.id) ?? []),
      ...(c.options?.map((o) => o.id).filter((x): x is string => x !== null) ?? []),
    ])
  )
);
