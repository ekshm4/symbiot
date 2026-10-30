// The live alert mapping, against the Agent's own answers.
//
// The fixture below is copied VERBATIM out of `symbiotd --dev` on this
// machine, `evidence.primary` trimmed for length. Note `technical.detail:
// null` and `group.count: 68` — both are real, and both are shapes an
// invented fixture would not have had.

import { describe, expect, it } from "vitest";
import { queryAlerts, toAlert } from "./live";

const REAL_ALERT = {
  agent: { id: "7c0e9f1c-0000-4000-8000-00000000c0de" },
  alert: {
    category: "persistence",
    confidence: "low",
    created: "2026-10-14T10:09:50.164061Z",
    id: "alert-000003",
    risk_label: "WATCH",
    severity: 2,
    status: "open",
    updated: "2026-10-14T10:11:09.485716Z",
  },
  detector: {
    id: "program-ran-from-a-hidden-system-directory",
    type: "rule",
    version: "0.1.0",
  },
  entities: {
    "process.executable": "/opt/.hidden/node",
    "process.name": "npm",
    "process.pid": 89683,
    "user.id": 1000,
  },
  evidence: {
    event_ids: ["01M4WY7GJM00000PABVKXSZKH7", "01M4WY7GVD000006PCKXP0ZXXQ"],
    primary: { event: { id: "01M4WY7GJM00000PABVKXSZKH7" } },
  },
  group: { count: 68, key: "hidden-exec:/opt/.hidden/node" },
  schema: { version: "1.0" },
  suggested_actions: [],
  summary: {
    todo: "Check what /opt/.hidden/node is before you keep it.",
    what: "npm ran from a hidden folder in a system directory.",
    why: "System folders have no reason to hide anything. Malware does.",
  },
  technical: {
    detail: null,
    title: "exec from a dot-directory outside $HOME: /opt/.hidden/node",
  },
};

describe("toAlert", () => {
  it("reads a real alert without losing a field the cards render", () => {
    const a = toAlert(REAL_ALERT)!;
    expect(a).not.toBeNull();
    expect(a.alert.id).toBe("alert-000003");
    expect(a.alert.severity).toBe(2);
    expect(a.alert.risk_label).toBe("WATCH");
    expect(a.alert.category).toBe("persistence");
    expect(a.alert.confidence).toBe("low");
    expect(a.alert.status).toBe("open");
    expect(a.detector.id).toBe("program-ran-from-a-hidden-system-directory");
    expect(a.summary.what).toBe("npm ran from a hidden folder in a system directory.");
    expect(a.summary.todo).toContain("/opt/.hidden/node");
    expect(a.technical.title).toContain("dot-directory");
    expect(a.evidence.event_ids).toHaveLength(2);
    expect(a.group?.count).toBe(68);
    expect(a.agent.id).toBe("7c0e9f1c-0000-4000-8000-00000000c0de");

    // `detail: null` must be ABSENT, not null: the panel renders a detail
    // block when the field is present, and a null one would draw an empty
    // box under the title.
    expect("detail" in a.technical).toBe(false);
  });

  it("an alert with no id is dropped, not repaired", () => {
    // An alert with no id cannot be acknowledged, deduped or opened, so a
    // card for it is a row that does nothing when clicked. Dropping it shows
    // up in the count; inventing an id does not.
    expect(toAlert({ alert: { severity: 5 }, summary: { what: "x" } })).toBeNull();
    expect(toAlert({})).toBeNull();
    expect(toAlert(null)).toBeNull();
  });

  it("an out-of-range severity reads as the MIDDLE, not the safest", () => {
    // A mis-parsed critical alert shown as "FYI" is the one failure mode
    // that gets someone hurt. 3 is the honest "something, unclassified".
    for (const bad of [0, 9, -1, Number.NaN, "high", null, undefined]) {
      const a = toAlert({ alert: { id: "a1", severity: bad } })!;
      expect(a.alert.severity).toBe(3);
      expect(a.alert.risk_label).toBe("WATCH");
    }
  });

  it("an unknown category or confidence falls back inside the contract", () => {
    const a = toAlert({
      alert: { id: "a1", severity: 4, category: "sorcery", confidence: "certain" },
    })!;
    expect(a.alert.category).toBe("other");
    // `low`, because an unrecognised confidence is not evidence of a high one.
    expect(a.alert.confidence).toBe("low");
    expect(a.alert.risk_label).toBe("ACT NOW");
  });

  it("a label that disagrees with its severity does not survive", () => {
    // The card colours by label and the inbox sorts by severity. Letting the
    // two disagree would paint a critical alert green in a list that still
    // puts it first.
    const a = toAlert({ alert: { id: "a1", severity: 5, risk_label: "FYI" } })!;
    expect(a.alert.severity).toBe(5);
    // The Agent's own label is kept when it is a valid one.
    expect(a.alert.risk_label).toBe("FYI");
    // …but an invalid one is derived rather than passed through.
    const b = toAlert({ alert: { id: "a2", severity: 5, risk_label: "GREEN" } })!;
    expect(b.alert.risk_label).toBe("ACT NOW");
  });

  it("a suggested action with no label gets the tool name, never a blank button", () => {
    const a = toAlert({
      alert: { id: "a1", severity: 3 },
      suggested_actions: [
        { tool: "response.block_ip", args: { ip: "9.9.9.9" } },
        { label: "no tool here" },
      ],
    })!;
    const acts = a.suggested_actions ?? [];
    expect(acts).toHaveLength(1);
    expect(acts[0].label).toBe("response.block_ip");
    expect(acts[0].args).toEqual({ ip: "9.9.9.9" });
  });
});

describe("queryAlerts", () => {
  it("asks for OPEN alerts only", async () => {
    // The inbox is a list of things to deal with. One that also holds
    // everything ever resolved is one nobody reads.
    const calls: unknown[][] = [];
    const rpc = async (m: string, p: object) => {
      calls.push([m, p]);
      return { items: [REAL_ALERT], total_held: 3 };
    };
    const got = await queryAlerts(rpc, 25);
    expect(calls[0]).toEqual(["alerts.query", { status: "open", limit: 25 }]);
    expect(got).toHaveLength(1);
    expect(got[0].alert.id).toBe("alert-000003");
  });

  it("drops the unusable rows and keeps the rest", async () => {
    const rpc = async () => ({ items: [REAL_ALERT, {}, { alert: {} }, REAL_ALERT] });
    expect(await queryAlerts(rpc)).toHaveLength(2);
  });

  it("a reply with no items is an empty list, not a throw", async () => {
    expect(await queryAlerts(async () => ({}))).toEqual([]);
    expect(await queryAlerts(async () => null)).toEqual([]);
  });
});
