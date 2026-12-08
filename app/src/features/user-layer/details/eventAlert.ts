// details-view behaviour 1 opens "from any alert OR event", and the panel is
// written against an `Alert`. An event on its own has no detector, no
// severity and no summary, so opening one needs a wrapper.
//
// The wrapper states what it is instead of filling the gaps with plausible
// values. A fabricated `severity: 1` would put an FYI badge on an event nobody
// assessed; a fabricated `summary.what` would read as a detection. So the
// detector is named `none`, the summaries say plainly that this is an event
// rather than a finding, and the panel's own sections (MITRE, score) render
// nothing because there is nothing to render.

import type { SymbiotEvent } from "../../../contracts/types";
import type { Alert } from "../types";

/** Wrap a single event so the shared details panel can show it. */
export function mkEventOnlyAlert(event: SymbiotEvent): Alert {
  return {
    schema: { version: "1.0" },
    alert: {
      id: `event:${event.event.id}`,
      created: event["@timestamp"],
      updated: event["@timestamp"],
      status: "open",
      // 1 = info. This is not an assessment; it is the lowest thing the
      // contract lets a wrapper say, and `detector.type: "none"` is what tells
      // a reader no detector looked at it.
      severity: 1,
      risk_label: "FYI",
      category: "other",
      confidence: "low",
    },
    detector: { type: "module", id: "none", version: "0" },
    summary: {
      what: "This is a captured event, not a detection.",
      why: "Nothing flagged it — you opened it from the stream.",
      todo: "Read the fields below.",
    },
    technical: { title: `${event.event.category}/${event.event.action} — ${event.event.id}` },
    evidence: { event_ids: [event.event.id], primary: event },
    agent: { id: event.agent.id },
  };
}
