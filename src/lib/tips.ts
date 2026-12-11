import { invoke } from "@tauri-apps/api/core";
import type { TourId } from "./tours";

/** Features whose use is remembered so tips do not repeat what the user already does. */
export type Feature = "preview" | "backup" | "library";

interface TipsState {
  disabled: boolean;
  /** First dismissal: during the first month tips come weekly, then monthly. */
  firstDismissedAt: number | null;
  lastDismissedAt: number | null;
  seen: TourId[];
}

/** Facts about the user's setup that decide whether a tip is relevant. */
export interface TipContext {
  ttsEnabled: boolean;
  historyEnabled: boolean;
  documents: number;
  minutes: number;
  recommendationPending: boolean;
  autoCheck: boolean;
}

const STATE_KEY = "glagol.tips";
const FEATURES_KEY = "glagol.usedFeatures";
const DAY = 24 * 60 * 60 * 1000;

// Each eligible topic has an equal chance of being shown.
const TIPS: { id: TourId; relevant: (c: TipContext) => boolean }[] = [
  { id: "dictate", relevant: c => c.minutes === 0 },
  { id: "speed", relevant: c => c.recommendationPending },
  { id: "history", relevant: c => !c.historyEnabled && c.minutes > 0 },
  { id: "synthesize", relevant: c => c.ttsEnabled && c.documents === 0 },
  { id: "voice", relevant: c => c.ttsEnabled && !isFeatureUsed("preview") },
  { id: "library", relevant: c => c.documents > 0 && !isFeatureUsed("library") },
  { id: "tts_off", relevant: c => c.ttsEnabled && c.documents === 0 && c.minutes >= 10 },
  { id: "backup", relevant: c => c.documents >= 3 && !isFeatureUsed("backup") },
  { id: "updates", relevant: c => !c.autoCheck },
  { id: "insert_mode", relevant: c => c.minutes >= 5 },
];

// Browser storage is a per-user convenience here; it may be unavailable.
function read<T>(key: string, fallback: T): T {
  try {
    return { ...fallback, ...JSON.parse(localStorage.getItem(key) ?? "null") };
  } catch {
    return fallback;
  }
}

function write(key: string, value: unknown): void {
  try {
    localStorage.setItem(key, JSON.stringify(value));
  } catch {
    // Feature usage is best effort.
  }
}

// Older versions kept ISO dates and acknowledged tour IDs in the WebView.
function legacyState(): TipsState | null {
  try {
    const value = JSON.parse(localStorage.getItem(STATE_KEY) ?? "null");
    if (!value || typeof value !== "object") return null;
    const timestamp = (date: unknown) => {
      const millis = typeof date === "string" ? Date.parse(date) : NaN;
      return Number.isFinite(millis) ? millis : null;
    };
    return {
      disabled: value.disabled === true,
      seen: TIPS.map(tip => tip.id).filter(id => Array.isArray(value.seen) && value.seen.includes(id)),
      firstDismissedAt: timestamp(value.firstDismissedAt),
      lastDismissedAt: timestamp(value.lastDismissedAt),
    };
  } catch {
    return null;
  }
}

type TipAction = { kind: "dismiss"; id: TourId; disable: boolean } | { kind: "setEnabled"; enabled: boolean };

async function helpTips(action?: TipAction): Promise<TipsState> {
  const legacy = legacyState();
  const state = await invoke<TipsState>("help_tips", { legacy, action });
  if (legacy) {
    try { localStorage.removeItem(STATE_KEY); } catch { /* SQLite already has the state. */ }
  }
  return state;
}

export const getTipsState = () => helpTips();
export const dismissTip = (id: TourId, disable: boolean) => helpTips({ kind: "dismiss", id, disable });
export const setTipsEnabled = (enabled: boolean) => helpTips({ kind: "setEnabled", enabled });

export function markFeatureUsed(feature: Feature): void {
  write(FEATURES_KEY, { ...read<Record<string, boolean>>(FEATURES_KEY, {}), [feature]: true });
}

export function isFeatureUsed(feature: Feature): boolean {
  return Boolean(read<Record<string, boolean>>(FEATURES_KEY, {})[feature]);
}

/** The tip to show now, or null (disabled, too early, or nothing new to tell). */
export function pickTip(context: TipContext, state: TipsState, now = Date.now()): TourId | null {
  if (state.disabled) return null;
  if (state.lastDismissedAt !== null) {
    const firstMonth = state.firstDismissedAt === null || now - state.firstDismissedAt < 30 * DAY;
    const interval = (firstMonth ? 7 : 30) * DAY;
    if (now - state.lastDismissedAt < interval) return null;
  }
  const eligible = TIPS.filter(tip => !state.seen.includes(tip.id) && tip.relevant(context));
  if (eligible.length === 0) return null;
  return eligible[Math.floor(Math.random() * eligible.length)].id;
}
