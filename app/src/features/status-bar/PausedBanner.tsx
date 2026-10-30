// `01-frontend/01-ui-shell/status-bar`, behaviour 5: "While capture is paused,
// the prototype banner 'CAPTURE PAUSED — nothing is being recorded · resume
// from the indicator above' shows in data views."
//
// It is a separate component because every data view renders it, not only the
// status bar. The wording is fixed by the spec and by
// `design/motion-and-states.md` §1, so it is a constant here rather than a
// string each view retypes slightly differently.

import type { CaptureState } from "../../contracts/types";

export const PAUSED_BANNER_TEXT =
  "CAPTURE PAUSED — nothing is being recorded · resume from the indicator above";

export interface PausedBannerProps {
  capture: CaptureState;
}

export function PausedBanner({ capture }: PausedBannerProps) {
  // Only "paused" gets the banner. "offline" is a different state with its own
  // message (behaviour 7): telling a user capture is paused when the Agent is
  // simply not there sends them to a resume control that will not help.
  if (capture !== "paused") return null;
  return (
    <div
      role="status"
      data-testid="paused-banner"
      className="t-label"
      style={{
        display: "flex", alignItems: "center", gap: "var(--sp-2)",
        padding: "var(--sp-2) var(--sp-3)",
        background: "var(--warn-bg)", color: "var(--warn)",
        borderBottom: "1px solid var(--warn)",
      }}
    >
      {PAUSED_BANNER_TEXT}
    </div>
  );
}
