// The composed shell. The parts are tested individually; this checks they add
// up to a window a user can actually use, including with no Agent at all.

import { describe, it, expect } from "vitest";
import { render, screen, act } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { App } from "./App";
import { FakeAgentClient } from "./testkit/fakeAgent";
import { createFakeWindowApi } from "./shell/windowApi";

describe("the increment 0 shell", () => {
  it("renders title bar, one tab, the stream and the status bar", () => {
    const agent = new FakeAgentClient("a", { hostname: "h" });
    render(<App agent={agent} windowApi={createFakeWindowApi()} />);
    expect(screen.getByTestId("titlebar")).toBeInTheDocument();
    expect(screen.getByRole("tab", { name: "STREAM" })).toHaveAttribute("aria-selected", "true");
    expect(screen.getByText("EVENT STREAM — CAPTURED TO SQLITE (REDACTED FIRST)")).toBeInTheDocument();
    expect(screen.getByTestId("statusbar")).toBeInTheDocument();
    expect(screen.getByText("CAPTURING")).toBeInTheDocument();
    agent.dispose();
  });

  it("is usable with no Agent: OFFLINE, an empty state, and no crash", () => {
    render(<App agent={null} windowApi={createFakeWindowApi()} />);
    expect(screen.getByText("OFFLINE")).toBeInTheDocument();
    expect(screen.getByTestId("reconnect").textContent).toBe("no Agent configured");
    expect(screen.getByText("No Agent connected")).toBeInTheDocument();
  });

  it("proposes a capture change rather than performing one", async () => {
    const agent = new FakeAgentClient("a", {});
    render(<App agent={agent} windowApi={createFakeWindowApi()} />);
    await userEvent.click(screen.getByRole("button", { name: "Pause capture" }));
    // Shown, not silently dropped, and not executed.
    expect(screen.getByTestId("proposal").textContent).toContain("capture.pause");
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
  it("puts every section's main views in the tab bar, in spec order", () => {
    render(<App agent={null} />);
    const names = screen.getAllByRole("tab").map((t) => t.textContent);
    expect(names).toEqual(["STREAM", "ALERTS", "GLOBE", "SERVICES"]);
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
    await userEvent.click(screen.getByRole("tab", { name: "ALERTS" }));
    expect(screen.getByTestId("user-layer")).toBeTruthy();
    // "stream" is the id EventStreamView actually uses. I first wrote
    // "event-stream", which no element carries, so the assertion passed
    // whatever the tab rendered.
    expect(screen.queryByTestId("stream")).toBeNull();

    // The control: the STREAM tab DOES have one, or this test would pass for
    // an App that had lost the stream altogether.
    await userEvent.click(screen.getByRole("tab", { name: "STREAM" }));
    expect(screen.getByTestId("stream")).toBeTruthy();
    expect(screen.queryByTestId("user-layer")).toBeNull();
  });

  it("renders a section's view when its tab is chosen, rather than a blank panel", async () => {
    render(<App agent={null} />);
    await userEvent.click(screen.getByRole("tab", { name: "GLOBE" }));
    // With no Agent the Globe has no traffic, so its own empty state is the
    // correct content. Asserting *something* rendered is what distinguishes a
    // wired view from a registered id with nothing behind it.
    expect(screen.getByTestId("globe-local-note")).toBeTruthy();
  });
});
