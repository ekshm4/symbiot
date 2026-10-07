// alert-cards behaviours 1, 2, 4, 6 and 7.
//
// (Behaviour 3's `primary_action_via_actionui` and behaviour 5's
// `false_positive_with_undo` need `ActionUI` and `Toast` from
// 01-frontend/04 and 01-ui-shell; they are not in increment 1's pull.)

import { describe, it, expect, vi } from "vitest";
import { render, screen } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { Inbox, LiveInbox, EMPTY_INBOX_TEXT } from "./Inbox";
import { NO_MODEL_TEXT } from "./Card";
import { mkAlert } from "../fixtures";
import { controllableAgent } from "../testAgent";
import type { AiChunk, AiExplainer, Alert, DesktopNotifier } from "../types";

const NOW = Date.parse("2026-10-05T12:00:00.000000Z");

/** An AI service that streams the chunks it is given, a chunk at a time. */
function fakeAi(chunks: AiChunk[], available = true): AiExplainer {
  return {
    available: () => available,
    explain: async function* () {
      for (const c of chunks) yield c;
    },
  };
}

const NO_AI: AiExplainer = {
  available: () => false,
  explain: () => {
    // §5 says callers check `available()` first. If one ever does not, failing
    // loudly beats streaming a plausible explanation from nowhere.
    throw new Error("explain() called with no model configured");
  },
};

function fakeNotifier(permitted = true): DesktopNotifier & {
  sent: { title: string; body: string }[];
} {
  const sent: { title: string; body: string }[] = [];
  return { sent, permitted: () => permitted, notify: (n) => void sent.push(n) };
}

describe("inbox_sort", () => {
  it("sorts by severity, then by when it was last updated", () => {
    const alerts: Alert[] = [
      mkAlert("w-old", { severity: 2, updated: "2026-10-05T09:00:00.000000Z" }),
      mkAlert("act-old", { severity: 5, updated: "2026-10-05T08:00:00.000000Z" }),
      mkAlert("w-new", { severity: 2, updated: "2026-10-05T11:00:00.000000Z" }),
      mkAlert("act-new", { severity: 5, updated: "2026-10-05T11:30:00.000000Z" }),
      mkAlert("fyi", { severity: 1, updated: "2026-10-05T11:59:00.000000Z" }),
    ];
    render(<Inbox alerts={alerts} nowMs={NOW} ai={NO_AI} />);
    expect(
      screen.getAllByTestId("alert-card").map((c) => c.getAttribute("data-alert-id")),
    ).toEqual(["act-new", "act-old", "w-new", "w-old", "fyi"]);
  });

  it("does not fall back to the order it was handed", () => {
    // The guard against a sort that silently does nothing: the input order is
    // the exact reverse of the expected output.
    const alerts = [
      mkAlert("low", { severity: 1 }),
      mkAlert("mid", { severity: 3 }),
      mkAlert("high", { severity: 5 }),
    ];
    render(<Inbox alerts={alerts} nowMs={NOW} ai={NO_AI} />);
    expect(
      screen.getAllByTestId("alert-card").map((c) => c.getAttribute("data-alert-id")),
    ).toEqual(["high", "mid", "low"]);
  });

  it("leaves closed alerts out of the inbox", () => {
    render(
      <Inbox
        alerts={[
          mkAlert("open", { severity: 5 }),
          mkAlert("fp", { severity: 5, status: "false_positive" }),
          mkAlert("done", { severity: 5, status: "resolved" }),
        ]}
        nowMs={NOW}
        ai={NO_AI}
      />,
    );
    const ids = screen.getAllByTestId("alert-card").map((c) => c.getAttribute("data-alert-id"));
    expect(ids).toEqual(["open"]);
  });

  it("tags each card by machine only in aggregated mode", () => {
    const alerts = [mkAlert("a", { agentId: "7c0e" })];
    const names = { "7c0e": "ek-laptop" };
    const { unmount } = render(
      <Inbox alerts={alerts} nowMs={NOW} ai={NO_AI} machineNames={names} />,
    );
    // Single-machine mode: the machine name is noise on every card.
    expect(screen.queryByTestId("machine-name")).toBeNull();
    unmount();

    render(<Inbox alerts={alerts} nowMs={NOW} ai={NO_AI} machineNames={names} aggregated />);
    expect(screen.getByTestId("machine-name").textContent).toBe("ek-laptop");
  });
});

describe("card_content", () => {
  it("shows the badge, the three questions, the machine and the time", () => {
    render(
      <Inbox
        alerts={[mkAlert("a")]}
        nowMs={NOW}
        ai={NO_AI}
        aggregated
        machineNames={{ "7c0e": "ek-laptop" }}
      />,
    );
    // The alert-schema §3 text, which SECTION.md makes an acceptance criterion.
    expect(screen.getByTestId("risk-badge").textContent).toBe("ACT NOW");
    expect(screen.getByTestId("summary-what").textContent).toBe(
      "A hidden program started by cron is sending data to a server in Bulgaria.",
    );
    expect(screen.getByTestId("summary-why").textContent).toBe(
      "This could be someone taking data from your machine.",
    );
    expect(screen.getByTestId("summary-todo").textContent).toBe(
      "Block the connection, then isolate the program.",
    );
    expect(screen.getByTestId("machine-name").textContent).toBe("ek-laptop");
    expect(screen.getByTestId("alert-time").textContent).toBe("2 min ago");
  });

  it("renders the three buttons alert-cards names", () => {
    render(
      <Inbox
        alerts={[mkAlert("a")]}
        nowMs={NOW}
        ai={NO_AI}
        onProposeAction={() => {}}
        onNotAProblem={() => {}}
      />,
    );
    expect(screen.getByRole("button", { name: "Block it" })).toBeInTheDocument();
    expect(screen.getByRole("button", { name: "Explain" })).toBeInTheDocument();
    expect(screen.getByRole("button", { name: "Not a problem" })).toBeInTheDocument();
  });

  it("shows ×<count> for a repeat and nothing at all for a single", () => {
    const { unmount } = render(
      <Inbox alerts={[mkAlert("a", { groupCount: 14 })]} nowMs={NOW} ai={NO_AI} />,
    );
    expect(screen.getByTestId("group-count").textContent).toBe("×14");
    unmount();

    render(<Inbox alerts={[mkAlert("a")]} nowMs={NOW} ai={NO_AI} />);
    // "×1" on every card makes a repeat indistinguishable at a glance.
    expect(screen.queryByTestId("group-count")).toBeNull();
    unmount();
  });

  it("keeps the technical line out of Simple view and in Pro", () => {
    const { unmount } = render(<Inbox alerts={[mkAlert("a")]} nowMs={NOW} ai={NO_AI} />);
    expect(screen.queryByTestId("technical-title")).toBeNull();
    unmount();

    render(<Inbox alerts={[mkAlert("a")]} nowMs={NOW} ai={NO_AI} view="pro" />);
    expect(screen.getByTestId("technical-title").textContent).toContain(
      "Outbound tcp/4242 → 91.207.4.18",
    );
  });

  it("renders a filled template as text, never as markup (P5)", () => {
    const { container } = render(
      <Inbox
        alerts={[mkAlert("a", { what: "<img src=x onerror=alert(1)> ran." })]}
        nowMs={NOW}
        ai={NO_AI}
      />,
    );
    // `summary.what` is a template filled with captured entity names.
    expect(container.querySelector("img")).toBeNull();
    expect(screen.getByTestId("summary-what").textContent).toBe(
      "<img src=x onerror=alert(1)> ran.",
    );
  });
});

describe("explain_button", () => {
  it("streams the model's words into the card", async () => {
    const ai = fakeAi([
      { type: "text", text: "This program " },
      { type: "text", text: "is not signed." },
      { type: "done" },
    ]);
    render(<Inbox alerts={[mkAlert("a")]} nowMs={NOW} ai={ai} />);

    // Nothing before the click: an explanation that is always on screen is not
    // an explanation anyone asked for, and it would also mean the assertion
    // below holds for a card that never called the model.
    expect(screen.queryByTestId("explanation")).toBeNull();

    await userEvent.click(screen.getByRole("button", { name: "Explain" }));
    expect(screen.getByTestId("explanation").textContent).toBe(
      "This program is not signed.",
    );
  });

  it("shows the no-model empty state instead, and never calls the model", async () => {
    const explain = vi.fn();
    const unavailable: AiExplainer = { available: () => false, explain };
    render(<Inbox alerts={[mkAlert("a")]} nowMs={NOW} ai={unavailable} onOpenAiSettings={() => {}} />);

    expect(screen.queryByTestId("no-model")).toBeNull();
    await userEvent.click(screen.getByRole("button", { name: "Explain" }));

    expect(screen.getByTestId("no-model").textContent).toContain(NO_MODEL_TEXT);
    expect(screen.getByRole("button", { name: "Add a model" })).toBeInTheDocument();
    expect(explain).not.toHaveBeenCalled();
    // And no explanation appeared from somewhere else.
    expect(screen.queryByTestId("explanation")).toBeNull();
  });

  it("renders model output as text, never as markup (P5)", async () => {
    const ai = fakeAi([
      { type: "text", text: "<img src=x onerror=alert(1)>" },
      { type: "done" },
    ]);
    const { container } = render(<Inbox alerts={[mkAlert("a")]} nowMs={NOW} ai={ai} />);
    await userEvent.click(screen.getByRole("button", { name: "Explain" }));

    // A model that has just read captured event content is the last thing whose
    // output should be able to become an element in the webview.
    expect(container.querySelector("img")).toBeNull();
    expect(screen.getByTestId("explanation").textContent).toBe("<img src=x onerror=alert(1)>");
  });

  it("keeps the card and its actions when Explain fails", async () => {
    const ai = fakeAi([{ type: "error", code: "NO_MODEL", message: "model unreachable" }]);
    render(
      <Inbox alerts={[mkAlert("a")]} nowMs={NOW} ai={ai} onProposeAction={() => {}} />,
    );
    await userEvent.click(screen.getByRole("button", { name: "Explain" }));

    expect(screen.getByTestId("explain-error").textContent).toContain("model unreachable");
    expect(screen.getByTestId("summary-what")).toBeInTheDocument();
    expect(screen.getByRole("button", { name: "Block it" })).toBeInTheDocument();
  });
});

describe("desktop_notification", () => {
  it("notifies for a new ACT NOW alert, with summary.what and nothing else", () => {
    const notifier = fakeNotifier();
    const agent = controllableAgent();
    render(<LiveInbox agent={agent} nowMs={NOW} ai={NO_AI} notifier={notifier} />);

    const alert = mkAlert("a1", { severity: 5 });
    agent.pushAlerts([alert]);

    expect(notifier.sent).toHaveLength(1);
    expect(notifier.sent[0].body).toBe(alert.summary.what);
    // "summary.what only" is a privacy rule: a notification body is rendered
    // on a lock screen, and `why` and `technical.title` name paths and IPs.
    const everything = JSON.stringify(notifier.sent);
    expect(everything).not.toContain(alert.summary.why);
    expect(everything).not.toContain(alert.summary.todo);
    expect(everything).not.toContain("91.207.4.18");
    expect(everything).not.toContain("/tmp/.sysupd");
  });

  it("stays silent for WATCH and FYI", () => {
    const notifier = fakeNotifier();
    const agent = controllableAgent();
    render(<LiveInbox agent={agent} nowMs={NOW} ai={NO_AI} notifier={notifier} />);
    agent.pushAlerts([mkAlert("w", { severity: 3 }), mkAlert("f", { severity: 1 })]);
    expect(notifier.sent).toEqual([]);
    // The alerts did arrive — this is not a silent no-op.
    expect(screen.getAllByTestId("alert-card")).toHaveLength(2);
  });

  it("stays silent when notifications are not permitted", () => {
    const notifier = fakeNotifier(false);
    const agent = controllableAgent();
    render(<LiveInbox agent={agent} nowMs={NOW} ai={NO_AI} notifier={notifier} />);
    agent.pushAlerts([mkAlert("a1", { severity: 5 })]);
    expect(notifier.sent).toEqual([]);
    expect(screen.getAllByTestId("alert-card")).toHaveLength(1);
  });

  it("does not notify again for an alert it has already seen", () => {
    const notifier = fakeNotifier();
    const agent = controllableAgent();
    render(<LiveInbox agent={agent} nowMs={NOW} ai={NO_AI} notifier={notifier} />);
    agent.pushAlerts([mkAlert("a1", { severity: 5, groupCount: 1 })]);
    // A `group.count` bump is the same alert the user already decided about.
    agent.pushAlerts([mkAlert("a1", { severity: 5, groupCount: 2 })]);
    expect(notifier.sent).toHaveLength(1);
    expect(screen.getByTestId("group-count").textContent).toBe("×2");
  });

  it("does not notify for alerts that were already open at startup", () => {
    const notifier = fakeNotifier();
    const agent = controllableAgent();
    // Otherwise every restart would fire a notification per open alert, which
    // is how an App teaches someone to switch its notifications off.
    render(
      <LiveInbox
        agent={agent}
        nowMs={NOW}
        ai={NO_AI}
        notifier={notifier}
        initial={[mkAlert("old", { severity: 5 })]}
      />,
    );
    expect(notifier.sent).toEqual([]);
    expect(screen.getAllByTestId("alert-card")).toHaveLength(1);

    agent.pushAlerts([mkAlert("new", { severity: 5 })]);
    expect(notifier.sent).toHaveLength(1);
  });

  it("notifies nothing when the shell provides no notifier", () => {
    const agent = controllableAgent();
    // The App must work without one, and must not pretend it notified.
    expect(() => {
      render(<LiveInbox agent={agent} nowMs={NOW} ai={NO_AI} />);
      agent.pushAlerts([mkAlert("a1", { severity: 5 })]);
    }).not.toThrow();
    expect(screen.getAllByTestId("alert-card")).toHaveLength(1);
  });
});

describe("empty_state", () => {
  it("reads exactly what the spec says when nothing is open", () => {
    render(<Inbox alerts={[]} nowMs={NOW} ai={NO_AI} />);
    expect(screen.getByText(EMPTY_INBOX_TEXT)).toBeInTheDocument();
    expect(EMPTY_INBOX_TEXT).toBe(
      "All clear. Symbiot is watching — nothing needs you right now.",
    );
    expect(screen.queryByTestId("inbox")).toBeNull();
  });

  it("shows it when every alert is closed, not only when there are none", () => {
    render(
      <Inbox
        alerts={[mkAlert("fp", { severity: 5, status: "false_positive" })]}
        nowMs={NOW}
        ai={NO_AI}
      />,
    );
    expect(screen.getByTestId("inbox-empty")).toBeInTheDocument();
    expect(screen.queryByTestId("alert-card")).toBeNull();
  });

  it("is gone as soon as an alert arrives", () => {
    const agent = controllableAgent();
    render(<LiveInbox agent={agent} nowMs={NOW} ai={NO_AI} />);
    expect(screen.getByTestId("inbox-empty")).toBeInTheDocument();
    agent.pushAlerts([mkAlert("a1", { severity: 2 })]);
    expect(screen.queryByTestId("inbox-empty")).toBeNull();
    expect(screen.getByTestId("alert-card")).toBeInTheDocument();
  });
});
