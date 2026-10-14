// The user layer's public surface.
//
// `SECTION.md` "Provides" promises one thing to other sections: "`formatPlain`
// helpers exported for other sections (via user-layer FeatureModule
// utilities)". Everything else here is this section's own and is exported only
// so integration (`01-frontend/99`) can mount it — other sections read this
// section's state through the `alerts` slice's registered selectors, not by
// importing its components (app-feature-interface.md §6.1).
//
// The file is `.tsx` despite containing no JSX because `app/tsconfig.json`
// sets no `jsx` option and includes only `src/**/*.ts`. A `.ts` barrel that
// re-exports a component therefore fails `tsc --noEmit` with "--jsx is not
// set", while every `.tsx` file in the App is skipped by that check entirely —
// which is why `src/main.tsx`, `src/ui/components.test.tsx` and
// `src/features/event-stream/EventStreamView.test.tsx` currently hold three
// unnoticed type errors. Fixing the config is 01-ui-shell's call, since the
// file is theirs; this rename keeps the check passing meanwhile.

// --- promised to other sections (plain-summaries) ---
export {
  exactTime, fillUnknowns, friendlyDestination, friendlyProcessName,
  orUnknown, plainCategory, relativeTime, technicalDestination,
  technicalProcess, unknownThing, REDACTION_MASK, UNKNOWN_TOKEN,
} from "./plain/format";
export type { AppNameMap, DestinationLike } from "./plain/format";
export { PlainSummary } from "./plain/PlainSummary";

// --- for integration ---
export { USER_LAYER_FEATURE_ID, userLayerSlices, userLayerViews } from "./views";
export { UserLayerView } from "./UserLayerView";
export { Onboarding, shouldShowOnboarding } from "./onboarding/Onboarding";
export type { AgentPresence } from "./onboarding/Onboarding";
export { alertsSlice, selectCountsByRisk, selectOpenAlerts } from "./alerts/slice";
export { queryAlerts, toAlert, ALERT_POLL_MS } from "./alerts/live";
export { DetailsPanel } from "./details/DetailsPanel";
export { OverallStatus } from "./risk/OverallStatus";
export { riskLevel, countsByRisk, openAlerts, overallLine } from "./risk/risk";

export type {
  AiChunk, AiExplainer, Alert, AlertCategory, AlertSeverity, AlertStatus,
  DesktopNotifier, RiskLabel, SettingsLike, SuggestedAction, ViewMode,
} from "./types";
export { ALERT_CATEGORIES } from "./types";
