// The audit log screen.
//
// The chain status is the thing: a log nobody can verify is a list of claims,
// and the two ways to get that wrong are showing a tick over an unchecked
// log and showing a break without saying where.

import { describe, expect, it } from "vitest";
import { render, screen } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { AuditView, actorKind, actorLabel, clockOf } from "./AuditView";
import type { AuditRecord } from "../actions/types";

function rec(over: Partial<AuditRecord> = {}): AuditRecord {
  return {
    id: "a1",
    at: "2026-10-14T20:03:40.000Z",
    actor: { type: "human", id: "human:ek", display: "ek" },
    kind: "Confirm",
    subject: "plan-0001",
    input: {},
    outcome: { kind: "ok" },
    detail: {},
    prev_hash: "0".repeat(64),
    hash: "ab".repeat(32),
    ...over,
  } as AuditRecord;
}

describe("helpers", () => {
  it("reads the actor TYPE, which is what the record stores before the colon", () => {
    expect(actorKind({ type: "human", id: "human:ek", display: "ek" })).toBe("human");
    expect(actorKind("operator:dev-bridge" as never)).toBe("operator");
  });

  it("names the actor, and never renders an empty name", () => {
    expect(actorLabel({ type: "human", id: "human:ek", display: "ek" })).toBe("ek");
    expect(actorLabel({ type: "rule", id: "rule:r1" } as never)).toBe("rule:r1");
  });

  it("shows the clock, because the date is on every row and the time is not", () => {
    expect(clockOf("2026-10-14T20:03:40.000Z")).toBe("20:03:40");
    // Anything it cannot parse comes through whole rather than empty.
    expect(clockOf("not a timestamp")).toBe("not a timestamp");
  });
});

describe("AuditView", () => {
  it("puts the chain verdict in the title, with how much was checked", () => {
    // A tick over an EMPTY log proves nothing, so the count is in the words.
    render(
      <AuditView records={[rec()]} chain={{ ok: true, checked: 12 }} />,
    );
    expect(screen.getByText(/hash chain verified · 12 entries/)).toBeInTheDocument();
  });

  it("an empty but sound chain says so rather than claiming a verification", () => {
    render(<AuditView records={[]} chain={{ ok: true, checked: 0 }} />);
    expect(screen.getByText("nothing to verify yet")).toBeInTheDocument();
  });

  it("a broken chain names WHERE and WHICH HALF", () => {
    // "The chain is broken" without a record id leaves a reader a whole log
    // to search, and without the half they cannot tell an altered record from
    // a cut chain — different incidents, different responses.
    render(
      <AuditView
        records={[rec()]}
        chain={{ ok: false, checked: 6, broken_id: "a7", reason: "link" }}
      />,
    );
    expect(screen.getByText(/chain broken at a7 \(link\) · 6 verified/)).toBeInTheDocument();
  });

  it("an unchecked chain is not reported as a sound one", () => {
    render(<AuditView records={[]} chain={null} />);
    expect(screen.getByText("chain not checked")).toBeInTheDocument();
  });

  it("filters by tab, by actor chip and by text", async () => {
    const records = [
      rec({ id: "a1", kind: "Confirm", subject: "plan-1" }),
      rec({ id: "a2", kind: "AiActivity", subject: "ask-1",
            actor: { type: "operator", id: "operator:llama", display: "llama" } }),
      rec({ id: "a3", kind: "ToolCall", subject: "block-1",
            outcome: { kind: "denied", code: "DENIED_BY_PROFILE" } }),
    ];
    render(<AuditView records={records} chain={{ ok: true, checked: 3 }} />);

    expect(screen.getByTestId("tab-all").textContent).toContain("3");
    expect(screen.getByTestId("tab-confirmations").textContent).toContain("1");
    expect(screen.getByTestId("tab-denied").textContent).toContain("1");

    await userEvent.click(screen.getByTestId("tab-confirmations"));
    expect(screen.getByText("plan-1")).toBeInTheDocument();
    expect(screen.queryByText("ask-1")).toBeNull();

    await userEvent.click(screen.getByTestId("tab-all"));
    await userEvent.click(screen.getByTestId("chip-operator"));
    expect(screen.getByText("ask-1")).toBeInTheDocument();
    expect(screen.queryByText("plan-1")).toBeNull();
  });

  it("no chip selected means NO filter, not none of them", async () => {
    // A row of toggles that hides everything until one is pressed reads as an
    // empty log.
    render(<AuditView records={[rec()]} chain={{ ok: true, checked: 1 }} />);
    expect(screen.getByText("plan-0001")).toBeInTheDocument();
  });

  it("a denied outcome carries its CODE, not just the word", async () => {
    // "denied" alone tells a reader nothing they can act on; the code says
    // which setting to change.
    render(
      <AuditView
        records={[rec({ outcome: { kind: "denied", code: "DENIED_BY_PROFILE" } })]}
        chain={{ ok: true, checked: 1 }}
      />,
    );
    expect(screen.getByText(/denied · DENIED_BY_PROFILE/)).toBeInTheDocument();
  });

  it("reports a read failure instead of showing an empty log", () => {
    // An audit log that silently renders empty is the most alarming thing it
    // could do.
    render(<AuditView records={[]} chain={null} error="No Agent is connected." />);
    expect(screen.getByTestId("audit-error").textContent).toContain("No Agent");
  });
});
