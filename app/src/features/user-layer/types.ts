// Types the user layer consumes that `app/src/contracts/types.ts` does not
// carry yet.
//
// `app-feature-interface.md` §3 says the contract types are GENERATED into
// `app/src/contracts/types.ts`. Increment 0 hand-wrote the event / tool /
// status subset of that file and this section does not own it, so the alert
// shape (alert-schema@1.0.0 §1) and the narrow slices of the shell services
// this section consumes live here instead.
//
// When the generator catches up, DELETE the alert types below and import them
// from `contracts/types` — two copies of one contract type is exactly how the
// App ends up accepting an alert the Agent can no longer produce.

import type { SymbiotEvent } from "../../contracts/types";

// ---------------------------------------------------------------- alert-schema.md §1

export type AlertStatus =
  | "open" | "acknowledged" | "resolved" | "false_positive" | "suppressed";

/** 1 info · 2 low · 3 medium · 4 high · 5 critical. */
export type AlertSeverity = 1 | 2 | 3 | 4 | 5;

/** Derived from severity by `risk/risk.ts`; the Agent sends it too. */
export type RiskLabel = "FYI" | "WATCH" | "ACT NOW";

/**
 * The frozen category list. Exported as a VALUE as well as a type because
 * plain-summaries behaviour 5 demands a test "covering every alert category",
 * and a test cannot enumerate a type.
 */
export const ALERT_CATEGORIES = [
  "malware", "exfiltration", "c2", "persistence", "privilege",
  "credential_exposure", "vulnerability", "misconfiguration", "integrity",
  "privacy", "device", "anomaly", "policy", "other",
] as const;

export type AlertCategory = (typeof ALERT_CATEGORIES)[number];

export type AlertConfidence = "low" | "medium" | "high";

/**
 * A PROPOSAL (alert-schema §2.2, D-017). Nothing here executes from a card:
 * the App turns it into a plan through `ActionUI`.
 */
export interface SuggestedAction {
  tool: string;
  args: object;
  label: string;
}

export interface Alert {
  schema: { version: string };
  alert: {
    id: string;
    created: string;
    updated: string;
    status: AlertStatus;
    severity: AlertSeverity;
    risk_label: RiskLabel;
    category: AlertCategory;
    confidence: AlertConfidence;
  };
  detector: { type: "rule" | "ml" | "module"; id: string; version: string };
  /** ml detectors only. */
  ml?: { score: number; threshold: number };
  summary: { what: string; why: string; todo: string };
  technical: { title: string; detail?: string };
  evidence: {
    event_ids: string[];
    /** A copy of the single most relevant event — already redacted (P6). */
    primary: SymbiotEvent;
  };
  entities?: {
    process?: { pid?: number; name?: string };
    destination?: { ip?: string };
    file?: { path?: string };
    user?: { name?: string };
    device?: { serial?: string };
  };
  mitre?: { tactics?: string[]; techniques?: string[] };
  suggested_actions?: SuggestedAction[];
  group?: { key?: string; count?: number };
  resolution?: { by?: unknown; note?: string };
  agent: { id: string };
}

// ---------------------------------------------------------------- services

/**
 * The part of `AiService` (app-feature-interface.md §5) that alert-cards
 * behaviour 4 needs. Deliberately NARROWER than the contract interface: this
 * section consumes `available` and `explain` and nothing else, and a narrow
 * structural type cannot quietly start depending on `ask` or `draft`.
 */
export interface AiExplainer {
  /** False when no model is configured; callers must not throw (§5). */
  available(role?: string): boolean;
  explain(target: { alert: Alert }): AsyncIterable<AiChunk>;
}

/** app-feature-interface.md §5. The chunk kinds this section renders. */
export type AiChunk =
  | { type: "text"; text: string }
  | { type: "model"; model: string; locality: "local" | "cloud" }
  | { type: "tool"; name: string; status: string }
  | { type: "done" }
  | { type: "error"; code: string; message: string };

/**
 * The slice of the shell's `Notifier` that alert-cards behaviour 6 needs.
 * `permitted()` is separate from `notify()` because the behaviour is gated on
 * "(if permitted)" — asking the OS from inside notify() would make the gate
 * invisible to a test, and an un-tested gate is how an App starts shouting at
 * someone who never granted it permission.
 */
export interface DesktopNotifier {
  permitted(): boolean;
  notify(n: { title: string; body: string }): void;
}

/** The slice of the shell's `SettingsStore` that onboarding behaviour 5 needs. */
export interface SettingsLike {
  get<T>(key: string): T | undefined;
  set(key: string, value: unknown): void;
}

/**
 * Simple vs Pro. Several behaviours differ only by this (plain-summaries 1 and
 * 3, details-view 4 and 6), so it is one named type rather than a bare boolean
 * repeated in six prop lists.
 */
export type ViewMode = "simple" | "pro";
