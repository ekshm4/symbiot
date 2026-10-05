// status-bar behaviours 1, 2 and 7.

import { describe, it, expect, vi, beforeEach, afterEach } from "vitest";
import { render, screen, act } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { StatusBar } from "./StatusBar";
import type { AgentStatus } from "../../contracts/types";

const base: AgentStatus = {
  capture: "capturing",
  latency: { net_ms: 3, proc_ms: 1 },
  modules: [],
  dropped: 0,
  kill_switch: "off",
  active_profile: "balanced",
  version: "0.1.0",
  remote_operator_enabled: false,
  cloud_sources_enabled: false,
  deep_inspection: { enabled: false, apps: 0 },
  route_probes_enabled: false,
};

describe("the capture pill (behaviour 1)", () => {
  it("shows CAPTURING while capturing", () => {
    render(<StatusBar status={base} />);
    expect(screen.getByText("CAPTURING")).toBeInTheDocument();
  });

  it("shows PAUSED while paused", () => {
    render(<StatusBar status={{ ...base, capture: "paused" }} />);
    expect(screen.getByText("PAUSED")).toBeInTheDocument();
  });

  it("OFFERS pause when clicked, rather than performing it", async () => {
    // The App proposes; it never calls the tool itself. A test that asserted a
    // tool call would be asserting the wrong architecture.
    const onPropose = vi.fn();
    render(<StatusBar status={base} onProposeCapture={onPropose} />);
    await userEvent.click(screen.getByRole("button", { name: /Pause capture/ }));
    expect(onPropose).toHaveBeenCalledWith("pause");
  });

  it("offers resume while paused", async () => {
    const onPropose = vi.fn();
    render(<StatusBar status={{ ...base, capture: "paused" }} onProposeCapture={onPropose} />);
    await userEvent.click(screen.getByRole("button", { name: /Resume capture/ }));
    expect(onPropose).toHaveBeenCalledWith("resume");
  });

  it("is not clickable with no Agent", () => {
    render(<StatusBar status={null} onProposeCapture={vi.fn()} />);
    expect(screen.queryByRole("button")).toBeNull();
  });
});

describe("latency (behaviour 2)", () => {
  beforeEach(() => vi.useFakeTimers());
  afterEach(() => vi.useRealTimers());

  it("reads 'net <x> ms · proc <y> ms'", () => {
    render(<StatusBar status={base} />);
    expect(screen.getByTestId("latency").textContent).toBe("net 3 ms · proc 1 ms");
  });

  it("updates at most once per second however often status arrives", () => {
    const { rerender } = render(<StatusBar status={base} />);
    expect(screen.getByTestId("latency").textContent).toBe("net 3 ms · proc 1 ms");

    // Six status pushes inside one second must not move the display.
    for (const n of [10, 20, 30, 40, 50, 60]) {
      rerender(<StatusBar status={{ ...base, latency: { net_ms: n, proc_ms: 2 } }} />);
    }
    expect(screen.getByTestId("latency").textContent).toBe("net 3 ms · proc 1 ms");

    act(() => { vi.advanceTimersByTime(1000); });
    expect(screen.getByTestId("latency").textContent).toBe("net 60 ms · proc 2 ms");
  });
});

describe("offline (behaviour 7)", () => {
  it("shows OFFLINE and the reconnect status, not the latency", () => {
    render(<StatusBar status={null} reconnect="reconnecting in 4 s" />);
    expect(screen.getByText("OFFLINE")).toBeInTheDocument();
    expect(screen.getByTestId("reconnect").textContent).toBe("reconnecting in 4 s");
    expect(screen.queryByTestId("latency")).toBeNull();
  });

  it("says something useful even with no reconnect detail", () => {
    render(<StatusBar status={null} />);
    expect(screen.getByTestId("reconnect").textContent).toBe("not connected");
  });
});
