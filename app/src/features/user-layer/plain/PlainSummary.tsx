// plain-summaries behaviours 1-4, as the component the rest of the section
// renders event and alert text through.
//
// Having ONE component for this is the whole point of the spec: "render alert
// and event text for humans consistently". If each view formatted its own
// line, a process would be "Chrome" on one screen and "/usr/lib/chromium/chrome"
// on the next, and the Pro/Simple split would be re-decided per screen.

import type { SymbiotEvent } from "../../../contracts/types";
import type { ViewMode } from "../types";
import {
  exactTime, fillUnknowns, friendlyDestination, friendlyProcessName,
  relativeTime, technicalDestination, technicalProcess, type AppNameMap,
} from "./format";

export interface PlainSummaryProps {
  /** Already redacted by the Agent (P6); this component only renders it. */
  event: SymbiotEvent;
  /** Desktop-entry names, from the Rust side. Empty is a valid state. */
  apps?: AppNameMap;
  /** Required: the helpers take a clock rather than reading one. */
  nowMs: number;
  /** Behaviours 1 and 3 show the raw name and the exact time only in Pro. */
  view?: ViewMode;
  /**
   * A template-filled sentence from the rule (`summary.what`). When present it
   * is rendered through behaviour 4 instead of the generated line, because the
   * rule author's wording beats anything assembled here.
   */
  sentence?: string;
  /** What a missing subject should be called in behaviour 4's wording. */
  unknownThingName?: string;
}

export function PlainSummary({
  event, apps = {}, nowMs, view = "simple", sentence, unknownThingName = "program",
}: PlainSummaryProps) {
  const program = friendlyProcessName(event.process?.name, apps);
  const place = friendlyDestination(event.destination);
  const technical = [
    technicalProcess(event.process),
    technicalDestination(event.destination),
    exactTime(event["@timestamp"]),
  ].filter((part) => part !== "");

  return (
    <div style={{ display: "grid", gap: "var(--sp-1)" }}>
      {/* P5: every string below goes in as a text child. React escapes it, so
          captured content cannot become markup however it is shaped. */}
      {sentence !== undefined ? (
        <p className="t-body-lg" data-testid="plain-sentence"
           style={{ color: "var(--ink)", margin: 0 }}>
          {fillUnknowns(sentence, unknownThingName)}
        </p>
      ) : null}

      <p className="t-body" style={{ color: "var(--mut)", margin: 0 }}>
        <span data-testid="plain-program">{program}</span>
        {event.destination ? (
          <>
            {" → "}
            <span data-testid="plain-destination">{place}</span>
          </>
        ) : null}
        {" · "}
        {/* Behaviour 3: relative text, exact time on hover. `title` is what
            gives a mouse user the exact time without a Pro switch. */}
        <span
          data-testid="plain-time"
          title={exactTime(event["@timestamp"])}
        >
          {relativeTime(event["@timestamp"], nowMs)}
        </span>
      </p>

      {/* Behaviours 1 and 2: the raw name and the IP live in the technical
          line, which Simple view does not render at all. */}
      {view === "pro" ? (
        <p className="t-code" data-testid="plain-technical"
           style={{ color: "var(--dim)", margin: 0 }}>
          {technical.join(" · ")}
        </p>
      ) : null}
    </div>
  );
}
