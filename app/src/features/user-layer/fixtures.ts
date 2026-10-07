// Alert and event builders for this section's tests.
//
// They exist because every spec in the section needs the SAME alert: the
// `sysupd_exfil` one from alert-schema §3, which `SECTION.md` makes an
// acceptance criterion ("renders exactly the plain text from alert-schema
// §3"). Re-typing it per test file is how one of the copies ends up subtly
// different from the contract and a test starts proving nothing.
//
// `app/src/testkit` holds the shared fakes; this is section-local fixture
// DATA, so it lives with the section that owns the shape.

import type { SymbiotEvent } from "../../contracts/types";
import type { Alert, AlertSeverity, AlertStatus } from "./types";

export interface EventOverrides extends Partial<SymbiotEvent> {}

/** A process-exec event, shaped as event-schema §1 requires. */
export function mkEvent(id: string, over: EventOverrides = {}): SymbiotEvent {
  return {
    schema: { version: "1.0" },
    "@timestamp": "2026-10-05T11:58:00.000000Z",
    event: {
      id, ingested: "2026-10-05T11:58:00.002000Z", kind: "event",
      category: "process", type: "start", action: "exec", outcome: "success",
      module: "capture.process", sequence: 1,
    },
    agent: { id: "7c0e", version: "0.1.0" },
    host: { hostname: "ek-laptop" },
    symbiot: { redactions: [] },
    process: {
      pid: 3990, ppid: 812, name: ".sysupd", executable: "/tmp/.sysupd",
      args: ["/tmp/.sysupd", "--quiet"],
    },
    ...over,
  };
}

/**
 * The alert-schema §3 example, which is also `mock-agent`'s `sysupd_exfil`
 * scenario. Overrides are shallow per top-level key on purpose: a test that
 * wants a different severity should say so and inherit everything else.
 */
export function mkAlert(
  id: string,
  over: {
    severity?: AlertSeverity;
    status?: AlertStatus;
    updated?: string;
    what?: string;
    groupCount?: number;
    detector?: Alert["detector"];
    ml?: Alert["ml"];
    mitre?: Alert["mitre"];
    primary?: SymbiotEvent;
    eventIds?: string[];
    suggested?: Alert["suggested_actions"];
    agentId?: string;
  } = {},
): Alert {
  const severity = over.severity ?? 4;
  return {
    schema: { version: "1.0" },
    alert: {
      id,
      created: "2026-10-05T11:58:03.600000Z",
      updated: over.updated ?? "2026-10-05T11:58:03.600000Z",
      status: over.status ?? "open",
      severity,
      risk_label: severity === 1 ? "FYI" : severity <= 3 ? "WATCH" : "ACT NOW",
      category: "exfiltration",
      confidence: "medium",
    },
    detector: over.detector ?? { type: "ml", id: "isolation_forest", version: "v3" },
    // `"ml" in over` rather than `??`: a test that asks for a RULE detector
    // passes `ml: undefined` deliberately, and `??` would hand it the ML
    // fixture's score anyway — the test would then pass while proving the
    // opposite of what it says.
    ml: "ml" in over ? over.ml : { score: -0.62, threshold: -0.5 },
    summary: {
      what:
        over.what ??
        "A hidden program started by cron is sending data to a server in Bulgaria.",
      why: "This could be someone taking data from your machine.",
      todo: "Block the connection, then isolate the program.",
    },
    technical: {
      title:
        "Outbound tcp/4242 → 91.207.4.18 from unsigned /tmp/.sysupd (child of cron)",
    },
    evidence: {
      event_ids: over.eventIds ?? ["01J2Z7Q9M3K8X4R2T6V0B5N1CH"],
      primary: over.primary ?? mkEvent("01J2Z7Q9M3K8X4R2T6V0B5N1CH"),
    },
    entities: {
      process: { pid: 3990, name: ".sysupd" },
      destination: { ip: "91.207.4.18" },
    },
    mitre: over.mitre ?? { tactics: ["TA0010"], techniques: ["T1041"] },
    suggested_actions:
      over.suggested ?? [
        { tool: "response.block_ip", args: { ip: "91.207.4.18" }, label: "Block it" },
        { tool: "quarantine.isolate_process", args: { pid: 3990 }, label: "Isolate program" },
      ],
    ...(over.groupCount === undefined
      ? {}
      : { group: { key: "SYM-NET-0004:/tmp/.sysupd", count: over.groupCount } }),
    agent: { id: over.agentId ?? "7c0e" },
  };
}
