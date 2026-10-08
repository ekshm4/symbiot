// `audit-viewer` behaviours 1-5.
//
// Two of these are security properties rather than UI preferences, and both
// have been shipped vacuously elsewhere in this project, so they are tested
// for the failing case first:
//
// `read_only` — an audit log a user can edit is not an audit log. The test
//   operates EVERY control the view renders and asserts the fake Agent
//   recorded zero write calls, then scans the source for the method names a
//   mutation would have to use. "No edit button is visible" is not the
//   property; "there is no path" is.
// `verify_chain` — a verifier whose only answer is ✓ is worse than none: it is
//   a false assurance about the one log that was supposed to be evidence. So
//   the test tampers with a record and asserts verification names THAT record,
//   and asserts a ✓ is NOT shown over an empty log.

import { describe, expect, it, vi } from "vitest";
import { render, screen, waitFor, within } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { readFileSync, readdirSync, statSync } from "node:fs";
import { join } from "node:path";
import {
  AuditView, ChainResult, EMPTY_AUDIT_TEXT, EXPORT_FILENAME, EXPORT_LABEL,
  FROM_LABEL, NEXT_PAGE, PREV_PAGE, TEXT_FILTER_LABEL, TO_LABEL, VERIFY_LABEL,
  brokenReasonText, pagingText,
} from "./AuditView";
import {
  AUDIT_PAGE_SIZE, CHAIN_BROKEN, CHAIN_EMPTY, CHAIN_OK, auditRowText, auditWho,
} from "./format";
import { GENESIS_HASH, hashRecord, sealChain, verifyChain } from "./chain";
import { bigAuditLog, fakeActionsAgent } from "./testAgent";
import { COPILOT, auditLog, mkAudit } from "./fixtures";
import type { AuditRecord, SaveDialog } from "./types";

function recordingSave(): SaveDialog & { saved: { name: string; body: string }[] } {
  const saved: { name: string; body: string }[] = [];
  return {
    saved,
    save: async (name, body) => {
      saved.push({ name, body });
    },
  };
}

/** Every source file of this feature (not its tests). */
function actionsSourceFiles(dir = __dirname, out: string[] = []): string[] {
  for (const name of readdirSync(dir)) {
    const p = join(dir, name);
    if (statSync(p).isDirectory()) actionsSourceFiles(p, out);
    else if (/\.tsx?$/.test(p) && !/\.test\./.test(p)) out.push(p);
  }
  return out;
}

function codeOf(file: string): string {
  return readFileSync(file, "utf8")
    .replace(/\/\*[\s\S]*?\*\//g, "")
    .replace(/^[^\n]*?\/\/.*$/gm, (line) => line.slice(0, line.indexOf("//")));
}

const mounted = async () => {
  await waitFor(() => expect(screen.getByTestId("audit-view")).toBeInTheDocument());
};

// ---------------------------------------------------------------------------
describe("row_format", () => {
  it("reads '<time> · <who> · <what> · <result>'", async () => {
    const agent = fakeActionsAgent({ audit: auditLog() });
    render(<AuditView agent={agent} />);
    await mounted();

    const rows = await screen.findAllByTestId("audit-row");
    expect(rows).toHaveLength(4);
    const first = rows[0];
    expect(within(first).getByTestId("row-time").textContent)
      .toBe("2026-10-05T12:00:00.000000Z");
    expect(within(first).getByTestId("row-who").textContent).toBe("Ek");
    expect(within(first).getByTestId("row-what").textContent)
      .toBe("container_watch.list_images");
    expect(within(first).getByTestId("row-result").textContent).toBe("ok");
    // The order, not just the presence of the four parts.
    expect(first.textContent).toContain(auditRowText(auditLog()[0]));
  });

  it("names the model for an AI actor and not for a human one", async () => {
    const agent = fakeActionsAgent({ audit: auditLog() });
    render(<AuditView agent={agent} />);
    const rows = await screen.findAllByTestId("audit-row");

    const ai = rows.find((r) => r.getAttribute("data-actor-type") === "operator");
    expect(within(ai!).getByTestId("row-who").textContent)
      .toBe("Operator · anthropic/claude-sonnet-4");
    expect(auditWho(COPILOT)).toBe("Copilot · ollama/llama3.1:8b");

    // Non-vacuity: the human row carries no model, and is not "You" either —
    // the log is evidence read later, so it names the actor.
    const human = rows.find((r) => r.getAttribute("data-actor-type") === "human");
    const who = within(human!).getByTestId("row-who").textContent ?? "";
    expect(who).toBe("Ek");
    expect(who).not.toContain("/");
    expect(who).not.toBe("You");
  });

  it("shows a denial with its code, in hot", async () => {
    const agent = fakeActionsAgent({ audit: auditLog() });
    render(<AuditView agent={agent} />);
    const rows = await screen.findAllByTestId("audit-row");
    const denied = rows[3];
    const result = within(denied).getByTestId("row-result");
    expect(result.textContent).toBe("denied — DENIED_BY_ACTOR");
    expect(result.getAttribute("style")).toContain("var(--hot)");
    // Non-vacuity: an ok row is not hot.
    expect(within(rows[0]).getByTestId("row-result").getAttribute("style"))
      .toContain("var(--ok)");
  });

  it("shows the record id and hash only in Pro", async () => {
    const agent = fakeActionsAgent({ audit: auditLog() });
    const { unmount } = render(<AuditView agent={agent} mode="pro" />);
    expect((await screen.findAllByTestId("row-hash"))[0].textContent)
      .toContain("01J3A1");
    unmount();

    render(<AuditView agent={fakeActionsAgent({ audit: auditLog() })} mode="simple" />);
    await screen.findAllByTestId("audit-row");
    expect(screen.queryAllByTestId("row-hash")).toEqual([]);
  });

  it("renders a hostile subject as text (P5)", async () => {
    // A record's subject is a tool name, a path or a DNS question — text an
    // attacker may have chosen, quoted into the one view a person reads when
    // they already suspect something.
    const hostile = `<img src=x onerror="alert(1)">`;
    const agent = fakeActionsAgent({
      audit: sealChain([mkAudit("01J3X1", { subject: hostile })]),
    });
    render(<AuditView agent={agent} />);
    expect((await screen.findByTestId("row-what")).textContent).toBe(hostile);
    expect(document.querySelector("img")).toBeNull();
  });

  it("says so when nothing matches, rather than showing an empty list", async () => {
    const agent = fakeActionsAgent({ audit: [] });
    render(<AuditView agent={agent} />);
    expect(await screen.findByText(EMPTY_AUDIT_TEXT)).toBeInTheDocument();
    expect(screen.queryByTestId("audit-rows")).toBeNull();
  });
});

// ---------------------------------------------------------------------------
describe("filters_paging", () => {
  it("filters by actor type and sends it to audit.query", async () => {
    const agent = fakeActionsAgent({ audit: auditLog() });
    render(<AuditView agent={agent} />);
    expect(await screen.findAllByTestId("audit-row")).toHaveLength(4);

    await userEvent.click(screen.getByRole("button", { name: "operator" }));
    await waitFor(() =>
      expect(screen.getAllByTestId("audit-row")).toHaveLength(1),
    );
    expect(screen.getByTestId("audit-row").getAttribute("data-actor-type"))
      .toBe("operator");

    // And it clears: a filter that cannot be removed is a filter that hides
    // the record somebody came to find.
    await userEvent.click(screen.getByRole("button", { name: "operator" }));
    await waitFor(() => expect(screen.getAllByTestId("audit-row")).toHaveLength(4));
  });

  it("filters by kind", async () => {
    const agent = fakeActionsAgent({ audit: auditLog() });
    render(<AuditView agent={agent} />);
    await screen.findAllByTestId("audit-row");

    await userEvent.click(screen.getByRole("button", { name: "Confirm" }));
    await waitFor(() => expect(screen.getAllByTestId("audit-row")).toHaveLength(1));
    expect(screen.getByTestId("audit-row").getAttribute("data-kind")).toBe("Confirm");
  });

  it("filters by text", async () => {
    const agent = fakeActionsAgent({ audit: auditLog() });
    render(<AuditView agent={agent} />);
    await screen.findAllByTestId("audit-row");

    await userEvent.type(screen.getByLabelText(TEXT_FILTER_LABEL), "firewall");
    await waitFor(() => expect(screen.getAllByTestId("audit-row")).toHaveLength(1));
    expect(screen.getByTestId("row-what").textContent).toBe("firewall.block_ip");

    // Non-vacuity: a term that matches nothing shows the empty state, so the
    // single row above is a match and not simply the first record.
    await userEvent.clear(screen.getByLabelText(TEXT_FILTER_LABEL));
    await userEvent.type(screen.getByLabelText(TEXT_FILTER_LABEL), "zzzznothing");
    await waitFor(() => expect(screen.getByText(EMPTY_AUDIT_TEXT)).toBeInTheDocument());
  });

  it("filters by time range", async () => {
    const agent = fakeActionsAgent({ audit: auditLog() });
    render(<AuditView agent={agent} />);
    await screen.findAllByTestId("audit-row");

    await userEvent.type(screen.getByLabelText(FROM_LABEL), "2026-10-05T12:00:20Z");
    await userEvent.type(screen.getByLabelText(TO_LABEL), "2026-10-05T12:00:40Z");
    await waitFor(() => expect(screen.getAllByTestId("audit-row")).toHaveLength(1));
    expect(screen.getByTestId("audit-row").getAttribute("data-record-id")).toBe("01J3A3");
  });

  it("pages 100 records at a time", async () => {
    const agent = fakeActionsAgent({ audit: bigAuditLog(250) });
    render(<AuditView agent={agent} />);
    await waitFor(() =>
      expect(screen.getAllByTestId("audit-row")).toHaveLength(AUDIT_PAGE_SIZE),
    );
    expect(screen.getByTestId("audit-paging").textContent)
      .toBe(`1–100 of 250 · ${AUDIT_PAGE_SIZE} per page`);
    expect(screen.getByRole("button", { name: PREV_PAGE })).toBeDisabled();

    await userEvent.click(screen.getByRole("button", { name: NEXT_PAGE }));
    await waitFor(() =>
      expect(screen.getByTestId("audit-paging").textContent).toContain("101–200"),
    );
    // Different records, not the same page again.
    expect(screen.getAllByTestId("audit-row")[0].getAttribute("data-record-id"))
      .toBe("01J3B0100");

    await userEvent.click(screen.getByRole("button", { name: NEXT_PAGE }));
    await waitFor(() =>
      expect(screen.getAllByTestId("audit-row")).toHaveLength(50),
    );
    // The last page: there is no next.
    expect(screen.getByRole("button", { name: NEXT_PAGE })).toBeDisabled();
    expect(screen.getByRole("button", { name: PREV_PAGE })).toBeEnabled();
  });

  it("goes back to page 1 when a filter changes", async () => {
    // Keeping the page number would show an empty page over a filtered set,
    // which reads as "nothing happened".
    const agent = fakeActionsAgent({ audit: bigAuditLog(250) });
    render(<AuditView agent={agent} />);
    await waitFor(() => expect(screen.getAllByTestId("audit-row")).toHaveLength(100));
    await userEvent.click(screen.getByRole("button", { name: NEXT_PAGE }));
    await waitFor(() =>
      expect(screen.getByTestId("audit-paging").textContent).toContain("101–200"),
    );

    await userEvent.click(screen.getByRole("button", { name: "human" }));
    await waitFor(() =>
      expect(screen.getByTestId("audit-paging").textContent).toContain("1–100"),
    );
  });

  it("the paging line counts nothing as nothing", () => {
    // The `[ "$lines" -le 15 ]` failure mode: a range that reads "1–0 of 0"
    // would look like a page of results.
    expect(pagingText(0, 0, 0)).toBe(`0–0 of 0 · ${AUDIT_PAGE_SIZE} per page`);
    expect(pagingText(0, 3, 3)).toBe(`1–3 of 3 · ${AUDIT_PAGE_SIZE} per page`);
  });
});

// ---------------------------------------------------------------------------
// The audit records' integrity chain. A verifier that only ever says ✓ is the
// vacuous case, so every assertion here is paired with a tampered log.
describe("verify_chain", () => {
  it("verifies an intact chain and says how many records it checked", () => {
    const log = auditLog();
    const status = verifyChain(log);
    expect(status).toEqual({ ok: true, checked: 4 });
  });

  it("a TAMPERED record fails verification, and is named", () => {
    // The attack: somebody edits the record of the one thing they did.
    const log = auditLog();
    const tampered = [...log];
    tampered[2] = { ...log[2], subject: "step s2 of plan — nothing happened" };

    const status = verifyChain(tampered);
    expect(status.ok).toBe(false);
    if (status.ok) throw new Error("a rewritten record must not verify");
    // THE record, not the first one and not the last one.
    expect(status.broken_id).toBe("01J3A3");
    expect(status.reason).toBe("content");
    // It stopped at the third record, which is where the break is.
    expect(status.checked).toBe(3);
  });

  it("detects a tampered FIRST record and a tampered LAST record too", () => {
    // Without these, a verifier that only ever reports index 2 would pass the
    // test above.
    const log = auditLog();
    const firstBad = [{ ...log[0], outcome: { kind: "ok" as const } , detail: { changed: true } }, ...log.slice(1)];
    const s1 = verifyChain(firstBad);
    expect(s1.ok).toBe(false);
    if (!s1.ok) expect(s1.broken_id).toBe("01J3A1");

    const lastBad = [...log.slice(0, 3), { ...log[3], subject: "nothing" }];
    const s2 = verifyChain(lastBad);
    expect(s2.ok).toBe(false);
    if (!s2.ok) expect(s2.broken_id).toBe("01J3A4");
  });

  it("detects a removed record as a broken back-link", () => {
    // Deleting the inconvenient record leaves every later record's `prev_hash`
    // pointing at something that is no longer there.
    const log = auditLog();
    const spliced = [log[0], log[2], log[3]];
    const status = verifyChain(spliced);
    expect(status.ok).toBe(false);
    if (status.ok) throw new Error("a spliced chain must not verify");
    expect(status.broken_id).toBe("01J3A3");
    expect(status.reason).toBe("link");
  });

  it("detects a reordered chain", () => {
    const log = auditLog();
    const status = verifyChain([log[0], log[2], log[1], log[3]]);
    expect(status.ok).toBe(false);
  });

  it("detects a record whose prev_hash was re-pointed, hash and all", () => {
    // The sophisticated version: the attacker recomputes the hash after
    // changing the link. It still fails, because `prev_hash` is covered by
    // the hash AND checked against the actual predecessor.
    const log = auditLog();
    const relinked: AuditRecord = { ...log[3], prev_hash: log[0].hash, hash: "" };
    relinked.hash = hashRecord(relinked);
    expect(hashRecord(relinked)).toBe(relinked.hash);   // self-consistent
    const status = verifyChain([...log.slice(0, 3), relinked]);
    expect(status.ok).toBe(false);
    if (!status.ok) expect(status.reason).toBe("link");
  });

  it("the hash covers the record's contents, not just its id", () => {
    const base = sealChain([mkAudit("01J3Z1", { subject: "a" })])[0];
    const changed = { ...base, subject: "b" };
    expect(hashRecord(changed)).not.toBe(base.hash);
    expect(hashRecord({ ...base })).toBe(base.hash);
    expect(base.prev_hash).toBe(GENESIS_HASH);
    expect(base.hash).toHaveLength(64);
  });

  it("the view shows ✓ with the count, and no broken row", async () => {
    const agent = fakeActionsAgent({ audit: auditLog() });
    render(<AuditView agent={agent} />);
    await screen.findAllByTestId("audit-row");
    expect(screen.queryByTestId("chain-result")).toBeNull();

    await userEvent.click(screen.getByRole("button", { name: VERIFY_LABEL }));
    const result = await screen.findByTestId("chain-result");
    expect(result.getAttribute("data-chain")).toBe("ok");
    expect(result.textContent).toBe(`${CHAIN_OK} · 4 records`);
    expect(screen.queryAllByTestId("audit-row").filter(
      (r) => r.getAttribute("data-broken") !== "",
    )).toEqual([]);
  });

  it("the view names the broken record in hot, and does NOT show ✓", async () => {
    const log = auditLog();
    const tampered = [...log];
    tampered[2] = { ...log[2], detail: { channel: "cli" } };
    const agent = fakeActionsAgent({ audit: tampered });

    render(<AuditView agent={agent} />);
    await screen.findAllByTestId("audit-row");
    await userEvent.click(screen.getByRole("button", { name: VERIFY_LABEL }));

    const result = await screen.findByTestId("chain-result");
    expect(result.getAttribute("data-chain")).toBe("broken");
    expect(result.getAttribute("data-broken-id")).toBe("01J3A3");
    expect(result.getAttribute("data-broken-reason")).toBe("content");
    expect(result.textContent).toContain(`${CHAIN_BROKEN} 01J3A3`);
    expect(result.textContent).toContain(brokenReasonText("content"));
    expect(result.getAttribute("style")).toContain("var(--hot)");
    // The ✓ must be gone, not merely accompanied by a warning.
    expect(result.textContent).not.toContain(CHAIN_OK);
    expect(result.textContent).not.toContain("✓");

    // And the row itself is marked, so the reader can see which record.
    const marked = screen.getAllByTestId("audit-row")
      .filter((r) => r.getAttribute("data-broken") !== "");
    expect(marked).toHaveLength(1);
    expect(marked[0].getAttribute("data-record-id")).toBe("01J3A3");
  });

  it("shows 'nothing to verify' over an empty log, never a ✓", () => {
    // This is the vacuous pass in its purest form: success reported having
    // observed nothing. A tick here would tell someone whose log was wiped
    // that their history is intact.
    render(<ChainResult status={{ ok: true, checked: 0 }} />);
    const result = screen.getByTestId("chain-result");
    expect(result.getAttribute("data-chain")).toBe("empty");
    expect(result.textContent).toBe(CHAIN_EMPTY);
    expect(result.textContent).not.toContain("✓");
    expect(result.textContent).not.toContain(CHAIN_OK);
  });

  it("the two break reasons read differently, because they mean different things", () => {
    expect(brokenReasonText("content")).toContain("altered");
    expect(brokenReasonText("link")).toContain("removed or reordered");
    expect(brokenReasonText("content")).not.toBe(brokenReasonText("link"));
  });
});

// ---------------------------------------------------------------------------
// READ-ONLY IS A SECURITY PROPERTY. An audit log a user can edit is not an
// audit log.
describe("read_only", () => {
  it("operating every control in the view sends the Agent no write at all", async () => {
    const agent = fakeActionsAgent({ audit: bigAuditLog(250) });
    const save = recordingSave();
    render(<AuditView agent={agent} save={save} />);
    await waitFor(() => expect(screen.getAllByTestId("audit-row")).toHaveLength(100));

    // Every button, including the paging and the filter chips.
    for (const button of screen.getAllByRole("button")) {
      if (!(button as HTMLButtonElement).disabled) {
        await userEvent.click(button);
      }
    }
    // Every text field.
    for (const box of screen.getAllByRole("textbox")) {
      await userEvent.type(box, "x");
    }
    // Every row, clicked and double-clicked, in case one grew a handler.
    // `queryAll`, not `getAll`: the loop above clicked every filter chip, and
    // a filter that matches nothing leaves no rows — demanding rows here made
    // this test fail for the filtering working, not for a write escaping.
    for (const row of screen.queryAllByTestId("audit-row").slice(0, 5)) {
      await userEvent.click(row);
      await userEvent.dblClick(row);
    }

    // `writes` is every method on the fake that is not on its read allowlist,
    // so a mutating method added later counts as a write until somebody looks
    // at it — and fails this test rather than slipping past it.
    expect(agent.writes).toEqual([]);
    // Non-vacuity: the view DID talk to the Agent, so the empty list above is
    // about what it said, not about a component that never ran.
    expect(agent.calls).toContain("auditQuery");
    expect(agent.calls).toContain("auditVerify");
  });

  it("no row contains anything interactive", async () => {
    const agent = fakeActionsAgent({ audit: auditLog() });
    render(<AuditView agent={agent} />);
    const rows = await screen.findAllByTestId("audit-row");
    for (const row of rows) {
      expect(within(row).queryAllByRole("button")).toEqual([]);
      expect(within(row).queryAllByRole("textbox")).toEqual([]);
      expect(within(row).queryAllByRole("checkbox")).toEqual([]);
      expect(within(row).queryAllByRole("link")).toEqual([]);
      expect(row.querySelectorAll("input, textarea, select, [contenteditable]"))
        .toHaveLength(0);
    }
  });

  it("the view offers no control whose name suggests a mutation", async () => {
    const agent = fakeActionsAgent({ audit: auditLog() });
    render(<AuditView agent={agent} save={recordingSave()} />);
    await screen.findAllByTestId("audit-row");

    const mutating = /\b(edit|delete|remove|redact|clear|purge|hide|amend|modify|archive|rewrite)\b/i;
    const named = screen.getAllByRole("button")
      .map((b) => b.textContent ?? "")
      .filter((name) => mutating.test(name));
    expect(named).toEqual([]);
    // Non-vacuity: the regex does match, so the empty list is about the
    // buttons and not about a pattern that never fires.
    expect(mutating.test("Delete this record")).toBe(true);
  });

  it("the ActionsAgent type has no method that could write to the log", () => {
    // Enforcement 2 of 3 (see this file's header). `tool-api.md` §1 says of
    // `audit.query`: "read-only; no delete/edit method exists", and
    // `storage-api.md` says the table is "append-only". The App's own
    // interface must not be wider than the protocol it speaks.
    const types = codeOf(join(__dirname, "types.ts"));
    const iface = types.slice(types.indexOf("export interface ActionsAgent"));
    const body = iface.slice(0, iface.indexOf("\n}"));
    for (const forbidden of ["auditAppend", "auditDelete", "auditUpdate",
                             "auditSet", "auditRedact", "auditWrite"]) {
      expect(body).not.toContain(forbidden);
    }
    // Non-vacuity: the two read methods ARE on it, so the slice is the
    // interface and not an empty string.
    expect(body).toContain("auditQuery");
    expect(body).toContain("auditVerify");
  });

  it("no file in this feature calls a mutating audit method", () => {
    // Enforcement 3 of 3: whatever the types allow, nothing is written.
    const offenders: string[] = [];
    for (const file of actionsSourceFiles()) {
      const code = codeOf(file);
      for (const bad of [/audit\s*\.\s*(append|delete|update|set|redact)/,
                         /auditAppend/, /auditDelete/, /auditUpdate/,
                         /\.append\s*\(/]) {
        if (bad.test(code)) offenders.push(`${file}: ${bad.source}`);
      }
    }
    expect(offenders).toEqual([]);

    // Non-vacuity: the stripper left the code behind.
    const view = codeOf(join(__dirname, "AuditView.tsx"));
    expect(view).toContain("auditQuery");
    expect(view.length).toBeGreaterThan(2000);
  });

  it("AuditViewProps carries no callback that could change a record", () => {
    const code = codeOf(join(__dirname, "AuditView.tsx"));
    const props = code.slice(code.indexOf("export interface AuditViewProps"));
    const body = props.slice(0, props.indexOf("\n}"));
    for (const forbidden of ["onEdit", "onDelete", "onRedact", "onChange",
                             "onUpdate", "onSetStatus"]) {
      expect(body).not.toContain(forbidden);
    }
    // `save` and `onError` are the whole surface besides `agent` and `mode`.
    expect(body).toContain("save?: SaveDialog");
    expect(body).toContain("onError");
  });
});

// ---------------------------------------------------------------------------
describe("export_json", () => {
  it("saves the FILTERED records as JSON through the save dialog", async () => {
    const agent = fakeActionsAgent({ audit: auditLog() });
    const save = recordingSave();
    render(<AuditView agent={agent} save={save} />);
    await screen.findAllByTestId("audit-row");

    await userEvent.click(screen.getByRole("button", { name: "operator" }));
    await waitFor(() => expect(screen.getAllByTestId("audit-row")).toHaveLength(1));
    await userEvent.click(screen.getByRole("button", { name: EXPORT_LABEL }));

    await waitFor(() => expect(save.saved).toHaveLength(1));
    expect(save.saved[0].name).toBe(EXPORT_FILENAME);
    const parsed = JSON.parse(save.saved[0].body) as AuditRecord[];
    // The filtered set, not the whole log: exporting everything from a
    // filtered view hands somebody a file that is not what they were reading.
    expect(parsed).toHaveLength(1);
    expect(parsed[0].id).toBe("01J3A2");
    // The hashes travel with it, so the export can be re-verified elsewhere.
    expect(parsed[0].hash).toHaveLength(64);
    expect(verifyChain(parsed, parsed[0].prev_hash)).toEqual({ ok: true, checked: 1 });
  });

  it("exports the whole visible page when nothing is filtered", async () => {
    const agent = fakeActionsAgent({ audit: auditLog() });
    const save = recordingSave();
    render(<AuditView agent={agent} save={save} />);
    await screen.findAllByTestId("audit-row");
    await userEvent.click(screen.getByRole("button", { name: EXPORT_LABEL }));

    await waitFor(() => expect(save.saved).toHaveLength(1));
    expect((JSON.parse(save.saved[0].body) as AuditRecord[])).toHaveLength(4);
  });

  it("offers no Export button when the host has no save dialog", async () => {
    // A button that cannot save is a button that teaches people the export
    // does not work.
    const agent = fakeActionsAgent({ audit: auditLog() });
    render(<AuditView agent={agent} />);
    await screen.findAllByTestId("audit-row");
    expect(screen.queryByRole("button", { name: EXPORT_LABEL })).toBeNull();
  });

  it("export is a read: it sends the Agent nothing", async () => {
    const agent = fakeActionsAgent({ audit: auditLog() });
    const save = recordingSave();
    render(<AuditView agent={agent} save={save} />);
    await screen.findAllByTestId("audit-row");
    await userEvent.click(screen.getByRole("button", { name: EXPORT_LABEL }));
    await waitFor(() => expect(save.saved).toHaveLength(1));
    expect(agent.writes).toEqual([]);
  });

  it("reports a failed save instead of pretending it worked", async () => {
    const agent = fakeActionsAgent({ audit: auditLog() });
    const onError = vi.fn();
    const failing: SaveDialog = {
      save: () => Promise.reject(new Error("permission denied")),
    };
    render(<AuditView agent={agent} save={failing} onError={onError} />);
    await screen.findAllByTestId("audit-row");
    await userEvent.click(screen.getByRole("button", { name: EXPORT_LABEL }));
    await waitFor(() => expect(onError).toHaveBeenCalledTimes(1));
  });
});
