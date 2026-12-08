// The composed shell. The parts are tested individually; this checks they add
// up to a window a user can actually use, including with no Agent at all.

import { describe, it, expect } from "vitest";
import { render, screen, act } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { App } from "./App";
import { FakeAgentClient } from "./testkit/fakeAgent";
import { createFakeWindowApi } from "./shell/windowApi";

describe("the increment 0 shell", () => {
  it("renders the top bar, the sidebar, Home and the status bar", () => {
    // The redesign moved navigation out of the title bar and into a sidebar,
    // and the window now opens on Home rather than on the event stream: the
    // first question is "is this machine all right", not "what happened".
    const agent = new FakeAgentClient("a", { hostname: "h" });
    render(<App agent={agent} windowApi={createFakeWindowApi()} />);
    expect(screen.getByTestId("titlebar")).toBeInTheDocument();
    expect(screen.getByTestId("sidebar")).toBeInTheDocument();
    expect(screen.getByTestId("nav-home")).toHaveAttribute("aria-current", "page");
    expect(screen.getByTestId("home")).toBeInTheDocument();
    expect(screen.getByTestId("statusbar")).toBeInTheDocument();
    expect(screen.getByText("CAPTURING")).toBeInTheDocument();
    agent.dispose();
  });

  it("is usable with no Agent: OFFLINE, an honest Home, and no crash", () => {
    render(<App agent={null} windowApi={createFakeWindowApi()} />);
    expect(screen.getByText("OFFLINE")).toBeInTheDocument();
    expect(screen.getByTestId("reconnect").textContent).toBe("no Agent configured");

    // Home leads with the worst thing that is TRUE, and with no Agent that is
    // "not connected" — never "protected". A dashboard that reassures while
    // nothing is watching is the one failure mode that matters here.
    expect(screen.getByTestId("home-headline").textContent)
      .toContain("Not connected to an Agent");

    // And its figures are em dashes, not zeros: "0 places this machine talks
    // to" is a claim, and it cannot be made without an Agent.
    expect(screen.getAllByText("—").length).toBeGreaterThan(0);
  });

  it("proposes a capture change rather than performing one", async () => {
    // The proposal now goes through the real confirm flow, so what the user
    // sees is the flow's own answer instead of a placeholder line. With no
    // `actions` client there is nothing to plan WITH, and the runner says so
    // — which is the honest outcome and is still, importantly, not an
    // execution: nothing was asked of the Agent.
    const agent = new FakeAgentClient("a", {});
    render(<App agent={agent} windowApi={createFakeWindowApi()} />);
    await userEvent.click(screen.getByRole("button", { name: "Pause capture" }));
    expect(screen.getByTestId("action-error").textContent).toContain(
      "No Agent is connected",
    );
    agent.dispose();
  });

  it("with an actions client, pausing opens the confirm dialog", async () => {
    // The same click, with the write path present. The point of the test is
    // the ORDER: a dialog, not a pause.
    const agent = new FakeAgentClient("a", {});
    let planned: unknown = null;
    const actions = {
      id: "a",
      info: { hostname: "h", role: "owner" as const },
      plan: async (draft: unknown) => {
        planned = draft;
        return {
          ok: true as const,
          plan: {
            id: "plan-1", title: "Pause recording", goal: "",
            created: "2026-10-14T10:00:00Z",
            requested_by: { type: "human" as const, id: "human:ek", display: "ek" },
            source: "user_request" as const, profile: "full-control",
            state: "proposed" as const, agent_id: "a",
            steps: [{
              id: "s1", index: 1, tool: "capture.pause", args: {},
              description: "stop recording what this machine does",
              technical: "capture.pause {}",
              category: "capture_change" as const, effect: "write" as const,
              reversible: true, gate: "confirm" as const,
              state: "awaiting_confirm" as const,
            }],
          },
        };
      },
      confirm: async () => { throw new Error("not reached"); },
      cancel: async () => { throw new Error("x"); },
      pause: async () => { throw new Error("x"); },
      resume: async () => { throw new Error("x"); },
      retryStep: async () => { throw new Error("x"); },
      skipStep: async () => { throw new Error("x"); },
      get: async () => null,
      list: async () => [],
      subscribePlans: () => () => {},
      dryRun: async () => ({ ok: false as const,
        error: { code: "CONFLICT" as const, message: "x", retryable: false } }),
      auditQuery: async () => ({ items: [], cursor: null }),
      auditVerify: async () => ({ ok: true as const, checked: 0 }),
    };
    render(
      <App agent={agent} actions={actions} windowApi={createFakeWindowApi()} />,
    );
    await userEvent.click(screen.getByRole("button", { name: "Pause capture" }));

    expect(screen.getByRole("dialog")).toBeTruthy();
    expect(screen.getByText(/stop recording/)).toBeTruthy();
    expect((planned as { steps: { tool: string }[] }).steps[0].tool).toBe(
      "capture.pause",
    );
    // The pill still says CAPTURING: nothing has been paused.
    expect(screen.getByText("CAPTURING")).toBeInTheDocument();
    agent.dispose();
  });

  it("reflects a status push in the pill", () => {
    const agent = new FakeAgentClient("a", {});
    render(<App agent={agent} windowApi={createFakeWindowApi()} />);
    expect(screen.getByText("CAPTURING")).toBeInTheDocument();
    // A push originates outside React, so it has to be wrapped for the
    // re-render to be flushed before the assertion.
    act(() => { agent.setStatus({ capture: "paused" }); });
    expect(screen.getByText("PAUSED")).toBeInTheDocument();
    agent.dispose();
  });

  it("closes to tray or quits according to the setting", async () => {
    const api = createFakeWindowApi();
    render(<App agent={null} windowApi={api} closeToTray />);
    await userEvent.click(screen.getByRole("button", { name: "Close" }));
    expect(api.calls).toEqual(["hide-to-tray"]);
  });
});

describe("the registered sections", () => {
  // The wiring itself, which nothing else covers: each section exports its own
  // view list and App is the single place they are registered. A section whose
  // views were never registered still passes all of its own tests — its
  // screens are simply unreachable, which is the one failure its tests cannot
  // see.
  it("puts every section's main views in the sidebar, grouped and in order", () => {
    render(<App agent={null} />);
    // Every registered view is reachable. The bug this guards is a section
    // that registers a view the shell never mounts — the screens are then
    // simply unreachable, which is the one failure its own tests cannot see.
    for (const id of ["home", "globe", "services", "stream", "alerts"]) {
      expect(screen.getByTestId(`nav-${id}`), `${id} is not in the sidebar`)
        .toBeInTheDocument();
    }
    // Grouped under the design's headings rather than one flat list.
    for (const section of ["Overview", "See", "Act"]) {
      expect(screen.getByText(section)).toBeInTheDocument();
    }
  });

  it("the ALERTS tab shows alerts, not the event stream", async () => {
    // The bug: UserLayerView renders a stream below the inbox, and it was on
    // by default. With no Agent serving alerts the notice is one line and the
    // stream filled the rest, so the tab read as the wrong page — and the
    // shell already has its own STREAM tab, so it was there twice.
    // A real fake, not `null`: with no Agent the STREAM tab shows "No Agent
    // connected" and the control below would assert against an empty state
    // rather than against a stream.
    render(<App agent={new FakeAgentClient("a", {})} />);
    await userEvent.click(screen.getByTestId("nav-alerts"));
    expect(screen.getByTestId("user-layer")).toBeTruthy();
    // "stream" is the id EventStreamView actually uses. I first wrote
    // "event-stream", which no element carries, so the assertion passed
    // whatever the tab rendered.
    expect(screen.queryByTestId("stream")).toBeNull();

    // The control: the STREAM tab DOES have one, or this test would pass for
    // an App that had lost the stream altogether.
    await userEvent.click(screen.getByTestId("nav-stream"));
    expect(screen.getByTestId("stream")).toBeTruthy();
    expect(screen.queryByTestId("user-layer")).toBeNull();
  });

  it("renders a section's view when it is chosen, rather than a blank panel", async () => {
    render(<App agent={null} />);
    await userEvent.click(screen.getByTestId("nav-globe"));
    // With no Agent the Globe has no traffic, so its own empty state is the
    // correct content. Asserting *something* rendered is what distinguishes a
    // wired view from a registered id with nothing behind it.
    expect(screen.getByTestId("globe-local-note")).toBeTruthy();
  });
});
