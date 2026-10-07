// details-view behaviours 1-6.

import { describe, it, expect, vi } from "vitest";
import { render, screen, waitFor } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { DetailsPanel } from "./DetailsPanel";
import { LINEAGE_SEPARATOR } from "./lineage";
import { REDACTION_MASK } from "../plain/format";
import { mkAlert, mkEvent } from "../fixtures";
import { controllableAgent } from "../testAgent";
import type { SymbiotEvent } from "../../../contracts/types";

/** The secret the Agent masked. It must never appear in the webview at all. */
const SECRET = "AKIAIOSFODNN7EXAMPLE";

const MITRE_OK = {
  ok: true as const,
  output: { entries: [{ id: "T1041", name: "Exfiltration Over C2 Channel", tactics: ["TA0010"] }] },
  duration_ms: 1,
  redactions: [],
};

function agentWithMitre() {
  return controllableAgent({ results: { "mitre.lookup": MITRE_OK } });
}

describe("detector_and_mitre", () => {
  it("names the technical title, the ML detector and its score against its threshold", async () => {
    const agent = agentWithMitre();
    render(<DetailsPanel alert={mkAlert("a")} agent={agent} />);

    expect(screen.getByTestId("technical-title").textContent).toBe(
      "Outbound tcp/4242 → 91.207.4.18 from unsigned /tmp/.sysupd (child of cron)",
    );
    expect(screen.getByTestId("detector-id").textContent).toBe("ml · isolation_forest v3");
    // A score with no threshold is unverifiable, which defeats the point.
    expect(screen.getByTestId("detector-score").textContent).toBe("score -0.62 · threshold -0.5");
  });

  it("shows a rule's id and version, and no score at all", () => {
    render(
      <DetailsPanel
        alert={mkAlert("a", {
          detector: { type: "rule", id: "SYM-NET-0004", version: "3" },
          ml: undefined,
        })}
        agent={null}
      />,
    );
    expect(screen.getByTestId("detector-id").textContent).toBe("rule · SYM-NET-0004 3");
    // A rule has no score; showing a 0 would read as a confident zero.
    expect(screen.queryByTestId("detector-score")).toBeNull();
  });

  it("resolves technique names through mitre.lookup", async () => {
    const agent = agentWithMitre();
    render(<DetailsPanel alert={mkAlert("a")} agent={agent} />);

    // Before the lookup resolves the id is shown bare, never a guessed name.
    expect(screen.getByTestId("mitre-technique").textContent).toBe("T1041");
    await waitFor(() =>
      expect(screen.getByTestId("mitre-technique").textContent).toBe(
        "T1041 — Exfiltration Over C2 Channel",
      ),
    );
    expect(agent.calls).toEqual([{ tool: "mitre.lookup", args: { ids: ["T1041"] } }]);
    expect(screen.getByTestId("mitre-tactics").textContent).toBe("tactics: TA0010");
  });

  it("keeps showing the bare id when the Agent does not know the technique", async () => {
    const agent = controllableAgent({
      results: {
        // mitre-tagging behaviour 3: "unknown IDs return `null` entries".
        "mitre.lookup": { ok: true, output: { entries: [null] }, duration_ms: 1, redactions: [] },
      },
    });
    render(<DetailsPanel alert={mkAlert("a")} agent={agent} />);
    await waitFor(() => expect(agent.calls).toHaveLength(1));
    // Inventing a name here would be the details view fabricating evidence.
    expect(screen.getByTestId("mitre-technique").textContent).toBe("T1041");
  });

  it("shows no MITRE section for an alert that carries no techniques", () => {
    render(<DetailsPanel alert={mkAlert("a", { mitre: {} })} agent={null} />);
    expect(screen.queryByTestId("mitre")).toBeNull();
    expect(screen.getByTestId("detector-id")).toBeInTheDocument();
  });
});

describe("field_tree_with_redactions", () => {
  /** An event whose env secret the Agent already masked before writing (P6). */
  function redactedEvent(): SymbiotEvent {
    return mkEvent("ev-1", {
      process: {
        pid: 3990, name: ".sysupd", executable: "/tmp/.sysupd",
        args: ["/tmp/.sysupd", `--key=${REDACTION_MASK}`],
        command_line: `/tmp/.sysupd --key=${REDACTION_MASK}`,
      } as unknown as SymbiotEvent["process"],
      symbiot: {
        redactions: [
          { field: "process.args[1]", reason: "aws_access_key_id" },
          { field: "process.command_line", reason: "aws_access_key_id" },
        ],
      },
    });
  }

  it("marks a redacted field, names the reason, and says REDACTED BEFORE WRITE", () => {
    render(
      <DetailsPanel
        alert={mkAlert("a", { primary: redactedEvent() })}
        agent={null}
        view="pro"
      />,
    );
    const marks = screen.getAllByTestId("redacted-value");
    expect(marks.length).toBeGreaterThan(0);
    expect(marks[0].textContent).toContain("REDACTED BEFORE WRITE");
    expect(marks[0].textContent).toContain("aws_access_key_id");
    expect(marks[0].textContent).toContain(REDACTION_MASK);
  });

  it("still shows the fields that were not redacted", () => {
    render(
      <DetailsPanel
        alert={mkAlert("a", { primary: redactedEvent() })}
        agent={null}
        view="pro"
      />,
    );
    // Masking everything would also pass a "redaction is shown" assertion, and
    // would destroy the view's whole purpose.
    const values = screen.getAllByTestId("field-value").map((n) => n.textContent);
    expect(values).toContain("/tmp/.sysupd");
    expect(values).toContain("3990");
    expect(values).toContain("capture.process");
  });

  it("never renders a secret value, because the Agent never sent one", () => {
    const event = redactedEvent();
    const { container } = render(
      <DetailsPanel alert={mkAlert("a", { primary: event })} agent={null} view="pro" />,
    );
    expect(JSON.stringify(event)).not.toContain(SECRET);
    expect(container.textContent).not.toContain(SECRET);
  });

  it("says a collapsed branch contains a redaction rather than hiding it", async () => {
    render(
      <DetailsPanel alert={mkAlert("a", { primary: redactedEvent() })} agent={null} />,
    );
    // Simple view starts collapsed (behaviour 6). Collapsing must not be a way
    // to make the fact that something was masked disappear.
    const processBranch = screen
      .getAllByTestId("field-branch")
      .find((b) => b.getAttribute("data-path") === "process");
    expect(processBranch).toBeDefined();
    expect(processBranch?.textContent).toContain("CONTAINS REDACTED");
    expect(screen.queryByTestId("redacted-value")).toBeNull();

    await userEvent.click(processBranch!);
    expect(screen.getAllByTestId("redacted-value").length).toBeGreaterThan(0);
    expect(processBranch?.textContent).not.toContain("CONTAINS REDACTED");
  });

  it("marks nothing when the event carries no redactions", () => {
    render(<DetailsPanel alert={mkAlert("a")} agent={null} view="pro" />);
    // The fixture has `redactions: []`. A tree that marked a field anyway
    // would be crying wolf about P6.
    expect(screen.queryByTestId("redacted-value")).toBeNull();
    expect(screen.queryByTestId("redacted-inside")).toBeNull();
    expect(screen.getAllByTestId("field-value").length).toBeGreaterThan(0);
  });

  it("renders a captured field value as text, never as markup (P5)", () => {
    const { container } = render(
      <DetailsPanel
        alert={mkAlert("a", {
          primary: mkEvent("ev-x", {
            process: { pid: 1, name: "<img src=x onerror=alert(1)>" },
          }),
        })}
        agent={null}
        view="pro"
      />,
    );
    expect(container.querySelector("img")).toBeNull();
    expect(screen.getAllByTestId("field-value").map((n) => n.textContent))
      .toContain("<img src=x onerror=alert(1)>");
  });
});

describe("evidence_list", () => {
  const events = [
    mkEvent("e-mid", { "@timestamp": "2026-10-05T11:30:00.000000Z" }),
    mkEvent("e-new", { "@timestamp": "2026-10-05T11:58:00.000000Z" }),
    mkEvent("e-old", { "@timestamp": "2026-10-05T10:00:00.000000Z" }),
  ];

  it("lists the evidence newest first, whatever order it arrived in", () => {
    render(
      <DetailsPanel
        alert={mkAlert("a", { eventIds: ["e-mid", "e-new", "e-old"] })}
        agent={null}
        evidence={events}
      />,
    );
    expect(
      screen.getAllByTestId("evidence-row").map((r) => r.getAttribute("data-event-id")),
    ).toEqual(["e-new", "e-mid", "e-old"]);
  });

  it("opens the event that was clicked", async () => {
    const onOpenEvent = vi.fn();
    render(
      <DetailsPanel alert={mkAlert("a")} agent={null} evidence={events} onOpenEvent={onOpenEvent} />,
    );
    await userEvent.click(
      screen.getAllByTestId("evidence-row").find((r) => r.getAttribute("data-event-id") === "e-old")!,
    );
    expect(onOpenEvent).toHaveBeenCalledTimes(1);
    expect(onOpenEvent.mock.calls[0][0].event.id).toBe("e-old");
  });

  it("tells loading apart from nothing in storage", () => {
    const { unmount } = render(<DetailsPanel alert={mkAlert("a")} agent={null} />);
    expect(screen.getByTestId("evidence-loading")).toBeInTheDocument();
    expect(screen.queryByTestId("evidence-missing")).toBeNull();
    unmount();

    render(<DetailsPanel alert={mkAlert("a")} agent={null} evidence={[]} />);
    // An empty list that reads as "loading" is how someone concludes the
    // retention window is a broken query.
    expect(screen.getByTestId("evidence-missing").textContent).toContain("retention window");
    expect(screen.queryByTestId("evidence-loading")).toBeNull();
    expect(screen.queryByTestId("evidence-row")).toBeNull();
  });
});

describe("lineage_chain", () => {
  function lineageAlert() {
    return mkAlert("a", {
      primary: mkEvent("ev-1", {
        process: {
          pid: 3990, ppid: 812, name: ".sysupd", executable: "/tmp/.sysupd",
          lineage: ["systemd", "cron", ".sysupd"],
          parent: { pid: 812, name: "cron" },
        } as unknown as SymbiotEvent["process"],
      }),
    });
  }

  it("renders the chain in root-to-self order", () => {
    render(<DetailsPanel alert={lineageAlert()} agent={null} />);
    expect(screen.getByTestId("lineage-chain").textContent).toBe(
      ["systemd", "cron", ".sysupd"].join(LINEAGE_SEPARATOR),
    );
  });

  it("adds pids in Pro, and only the ones the event actually carries", () => {
    render(<DetailsPanel alert={lineageAlert()} agent={null} view="pro" />);
    const chain = screen.getByTestId("lineage-chain").textContent ?? "";
    expect(chain).toBe("systemd → cron (812) → .sysupd (3990)");
    // event-schema gives pids for self and parent only. A plausible pid next to
    // `systemd` would be the details view inventing evidence.
    expect(chain).not.toMatch(/systemd \(\d+\)/);
  });

  it("keeps pids out of Simple view", () => {
    render(<DetailsPanel alert={lineageAlert()} agent={null} />);
    expect(screen.getByTestId("lineage-chain").textContent).not.toContain("3990");
  });

  it("falls back to parent-to-self when no lineage was captured", () => {
    render(
      <DetailsPanel
        alert={mkAlert("a", {
          primary: mkEvent("ev", {
            process: {
              pid: 3990, name: ".sysupd", parent: { pid: 812, name: "cron" },
            } as unknown as SymbiotEvent["process"],
          }),
        })}
        agent={null}
      />,
    );
    expect(screen.getByTestId("lineage-chain").textContent).toBe("cron → .sysupd");
  });

  it("renders no lineage section when the event has no process at all", () => {
    render(
      <DetailsPanel
        alert={mkAlert("a", { primary: mkEvent("ev", { process: undefined }) })}
        agent={null}
      />,
    );
    expect(screen.queryByTestId("lineage")).toBeNull();
  });
});

describe("copy_json", () => {
  it("copies the alert and the primary event together", async () => {
    const onCopy = vi.fn();
    const alert = mkAlert("a");
    render(<DetailsPanel alert={alert} agent={null} onCopy={onCopy} />);
    await userEvent.click(screen.getByRole("button", { name: "Copy JSON" }));

    expect(onCopy).toHaveBeenCalledTimes(1);
    const copied = JSON.parse(onCopy.mock.calls[0][0] as string);
    expect(copied.alert.alert.id).toBe("a");
    expect(copied.event.event.id).toBe(alert.evidence.primary.event.id);
    expect(copied.alert.technical.title).toBe(alert.technical.title);
  });

  it("copies what the Agent redacted, including the markers", async () => {
    const onCopy = vi.fn();
    const alert = mkAlert("a", {
      primary: mkEvent("ev-1", {
        process: { pid: 3990, name: ".sysupd", args: ["/tmp/.sysupd", `--key=${REDACTION_MASK}`] },
        symbiot: { redactions: [{ field: "process.args[1]", reason: "aws_access_key_id" }] },
      }),
    });
    render(<DetailsPanel alert={alert} agent={null} onCopy={onCopy} />);
    await userEvent.click(screen.getByRole("button", { name: "Copy JSON" }));

    const text = onCopy.mock.calls[0][0] as string;
    // Behaviour 5 says "already redacted". The copy must carry the mask and the
    // redaction record, not a re-fetched payload — someone pasting this into a
    // ticket must not be pasting a secret, and must be able to see that a
    // field was masked rather than missing.
    expect(text).not.toContain(SECRET);
    expect(text).toContain(REDACTION_MASK);
    expect(text).toContain("aws_access_key_id");
  });

  it("renders no Copy JSON button when the shell gives it nowhere to copy to", () => {
    render(<DetailsPanel alert={mkAlert("a")} agent={null} />);
    // A copy button that silently does nothing is worse than no button.
    expect(screen.queryByRole("button", { name: "Copy JSON" })).toBeNull();
  });
});

describe("pro_default_expanded", () => {
  it("opens the field tree expanded in Pro", () => {
    render(<DetailsPanel alert={mkAlert("a")} agent={null} view="pro" />);
    const branches = screen.getAllByTestId("field-branch");
    expect(branches.length).toBeGreaterThan(0);
    for (const b of branches) expect(b).toHaveAttribute("aria-expanded", "true");
    // Expanded means the nested values are actually on screen.
    expect(screen.getAllByTestId("field-value").map((n) => n.textContent)).toContain("/tmp/.sysupd");
  });

  it("starts collapsed in Simple, and expands on click", async () => {
    render(<DetailsPanel alert={mkAlert("a")} agent={null} />);
    const branch = screen
      .getAllByTestId("field-branch")
      .find((b) => b.getAttribute("data-path") === "process")!;
    expect(branch).toHaveAttribute("aria-expanded", "false");
    expect(screen.getAllByTestId("field-value").map((n) => n.textContent))
      .not.toContain("/tmp/.sysupd");

    await userEvent.click(branch);
    expect(branch).toHaveAttribute("aria-expanded", "true");
    expect(screen.getAllByTestId("field-value").map((n) => n.textContent))
      .toContain("/tmp/.sysupd");
  });
});
