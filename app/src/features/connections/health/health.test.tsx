// connection-health behaviours 1, 3, 4 and 5 — the `keepalive`,
// `stale_overlay`, `rtt_exposed` and `transition_toasts` tests `tech.md` names
// (type: component).
//
// Timers are faked and the clock is injected separately, because the two have
// to move together: `vi.advanceTimersByTimeAsync` fires the interval but does
// not move `Date.now`, and a health view whose samples all carry the same
// timestamp cannot be asked anything about a one-minute window.

import { describe, it, expect, vi, beforeEach, afterEach } from "vitest";
import { act, render, screen, within } from "@testing-library/react";
import { EXIT_MS } from "../../../ui/motion";
import { ConnectionHealthView } from "./ConnectionHealthView";
import { StaleOverlay, staleSentence } from "./StaleOverlay";
import { MAX_MISSES, PING_INTERVAL_MS, rttP50 } from "./keepalive";
import { mkMachine } from "../fixtures";
import { HOSTILE_NAME } from "../fixtures";

const START = Date.parse("2026-10-08T20:14:00.000Z");

/** A clock the test moves by hand, in step with the fake timers. */
function clock(startMs = START) {
  let t = startMs;
  return {
    now: () => t,
    async advance(ms: number) {
      // Move the clock FIRST so that a callback firing at the end of the
      // interval reads the time it actually fired at.
      await act(async () => {
        t += ms;
        await vi.advanceTimersByTimeAsync(ms);
      });
    },
  };
}

const PI = mkMachine({ id: "pi-1", name: "raspberry pi", projectId: "p-pi" });
const LOCAL = mkMachine({ id: "local", name: "this machine", projectId: "p-local" });

beforeEach(() => {
  vi.useFakeTimers();
});
afterEach(() => {
  vi.useRealTimers();
});

describe("keepalive", () => {
  it("sends system.ping every 15 s", async () => {
    const c = clock();
    const ping = vi.fn(async () => 12);
    render(<ConnectionHealthView machines={[PI]} ping={ping} nowMs={START} now={c.now} />);

    // One immediate ping, so the cockpit does not open with no measurement.
    await c.advance(0);
    expect(ping).toHaveBeenCalledTimes(1);

    // Nothing extra arrives before the interval is up. Without this, a hook
    // that pinged on every render would pass the next assertion too.
    await c.advance(PING_INTERVAL_MS - 1);
    expect(ping).toHaveBeenCalledTimes(1);

    await c.advance(1);
    expect(ping).toHaveBeenCalledTimes(2);
    await c.advance(PING_INTERVAL_MS);
    expect(ping).toHaveBeenCalledTimes(3);
    expect(ping).toHaveBeenCalledWith("pi-1");
  });

  it("marks the connection offline after 3 misses and not before", async () => {
    const c = clock();
    const ping = vi.fn(async (): Promise<number | null> => {
      throw new Error("no route to host");
    });
    render(<ConnectionHealthView machines={[PI]} ping={ping} nowMs={START} now={c.now}
                                rand={() => 0.5} />);

    await c.advance(0);
    expect(ping).toHaveBeenCalledTimes(1);
    expect(screen.getByTestId("health-pi-1")).toHaveAttribute("data-state", "reconnecting");

    await c.advance(PING_INTERVAL_MS);
    expect(ping).toHaveBeenCalledTimes(MAX_MISSES - 1);
    // Two misses is NOT offline. A view that went offline on the first miss
    // would pass a test that only checked the third.
    expect(screen.getByTestId("health-pi-1")).toHaveAttribute("data-state", "reconnecting");
    expect(screen.queryByText(/is offline/)).toBeNull();

    await c.advance(PING_INTERVAL_MS);
    expect(ping).toHaveBeenCalledTimes(MAX_MISSES);
    expect(screen.getByTestId("health-pi-1")).toHaveAttribute("data-state", "offline");
  });

  it("retries an offline link on the backoff schedule, not the 15 s interval", async () => {
    const c = clock();
    const ping = vi.fn(async (): Promise<number | null> => null);
    render(<ConnectionHealthView machines={[PI]} ping={ping} nowMs={START} now={c.now}
                                rand={() => 0.5} />);

    // Three misses to get offline: at 0, 15 s and 30 s.
    await c.advance(0);
    await c.advance(PING_INTERVAL_MS);
    await c.advance(PING_INTERVAL_MS);
    expect(screen.getByTestId("health-pi-1")).toHaveAttribute("data-state", "offline");
    expect(ping).toHaveBeenCalledTimes(3);

    // The first reconnect attempt waits 1 s, not 15. With rand at 0.5 the
    // jitter is exactly 1, so the boundary is assertable.
    await c.advance(999);
    expect(ping).toHaveBeenCalledTimes(3);
    await c.advance(1);
    expect(ping).toHaveBeenCalledTimes(4);

    // The second waits 2 s.
    await c.advance(1_999);
    expect(ping).toHaveBeenCalledTimes(4);
    await c.advance(1);
    expect(ping).toHaveBeenCalledTimes(5);
  });

  it("recovers to online on the next successful ping", async () => {
    const c = clock();
    let up = false;
    const ping = vi.fn(async () => (up ? 9 : null));
    render(<ConnectionHealthView machines={[PI]} ping={ping} nowMs={START} now={c.now}
                                rand={() => 0.5} />);

    await c.advance(0);
    await c.advance(PING_INTERVAL_MS);
    await c.advance(PING_INTERVAL_MS);
    expect(screen.getByTestId("health-pi-1")).toHaveAttribute("data-state", "offline");

    up = true;
    await c.advance(1_000);
    expect(screen.getByTestId("health-pi-1")).toHaveAttribute("data-state", "online");
  });

  it("stops pinging once unmounted", async () => {
    const c = clock();
    const ping = vi.fn(async () => 5);
    const { unmount } = render(
      <ConnectionHealthView machines={[PI]} ping={ping} nowMs={START} now={c.now} />,
    );
    await c.advance(0);
    const after = ping.mock.calls.length;
    unmount();
    await c.advance(PING_INTERVAL_MS * 4);
    // A timer that outlives its view keeps a dead socket alive and logs pings
    // against a machine nobody is looking at.
    expect(ping).toHaveBeenCalledTimes(after);
  });
});

describe("stale_overlay", () => {
  it("says the data is old and when it was last refreshed", () => {
    render(
      <StaleOverlay state="offline" machineName="raspberry pi"
                    lastUpdateMs={START} nowMs={START + 4 * 3_600_000}>
        <p>14 processes</p>
      </StaleOverlay>,
    );

    const banner = screen.getByTestId("stale-banner");
    expect(banner).toHaveTextContent("raspberry pi is offline");
    // Behaviour 3's "last-updated time", as a clock time AND in words. "20:14"
    // alone does not tell anyone the data is four hours old.
    expect(banner).toHaveTextContent("2026-10-08 20:14:00 UTC");
    expect(banner).toHaveTextContent("4 hours ago");
    // The content is still there — last-known data is what you diagnose with —
    // but it is marked, so no sibling view can present it as current.
    expect(screen.getByText("14 processes")).toBeInTheDocument();
    expect(screen.getByTestId("agent-data")).toHaveAttribute("data-stale", "true");
  });

  it("renders no overlay and no stale marker while the link is up", () => {
    render(
      <StaleOverlay state="online" machineName="raspberry pi"
                    lastUpdateMs={START} nowMs={START + 1_000}>
        <p>14 processes</p>
      </StaleOverlay>,
    );

    // The absence half. Without it, an overlay that was always on would pass
    // the test above, and every screen in the App would read "offline".
    expect(screen.queryByTestId("stale-overlay")).toBeNull();
    expect(screen.queryByTestId("stale-banner")).toBeNull();
    expect(screen.getByTestId("agent-data")).toHaveAttribute("data-stale", "false");
    expect(screen.getByText("14 processes")).toBeInTheDocument();
    expect(staleSentence("online", "raspberry pi", START, START)).toBeNull();
  });

  it("does not claim a last-updated time it never had", () => {
    render(
      <StaleOverlay state="offline" machineName="raspberry pi"
                    lastUpdateMs={null} nowMs={START}>
        <p>nothing</p>
      </StaleOverlay>,
    );
    // A machine that never answered has no last-update time. Printing the
    // epoch, or "just now", is the exact failure this spec is about.
    expect(screen.getByTestId("stale-banner")).toHaveTextContent("no data received yet");
    expect(screen.getByTestId("stale-banner")).not.toHaveTextContent("1970");
    expect(screen.getByTestId("stale-banner")).not.toHaveTextContent("just now");
  });

  it("appears on the health view when its Agent goes offline", async () => {
    const c = clock();
    const ping = vi.fn(async (): Promise<number | null> => null);
    render(<ConnectionHealthView machines={[PI]} ping={ping} nowMs={START} now={c.now}
                                rand={() => 0.5} />);

    await c.advance(0);
    await c.advance(PING_INTERVAL_MS);
    await c.advance(PING_INTERVAL_MS);

    expect(screen.getByTestId("stale-overlay")).toHaveAttribute("data-state", "offline");
    expect(screen.getByTestId("agent-data")).toHaveAttribute("data-stale", "true");
  });

  it("renders a hostile machine name in the overlay as text (P5)", () => {
    const { container } = render(
      <StaleOverlay state="offline" machineName={HOSTILE_NAME}
                    lastUpdateMs={START} nowMs={START}>
        <p>nothing</p>
      </StaleOverlay>,
    );
    expect(container.querySelector("img")).toBeNull();
    expect(container.querySelector("[onerror]")).toBeNull();
    expect(container.innerHTML).toContain("&lt;img src=x onerror=");
  });
});

describe("rtt_exposed", () => {
  it("shows the p50 round trip over the last minute, per Agent", async () => {
    const c = clock();
    // 10, 90, 20, 80, 30 ms in order: the p50 is 30 and the mean is 46.
    const rtts = [10, 90, 20, 80, 30];
    let i = 0;
    const ping = vi.fn(async () => rtts[i++] ?? 30);
    render(<ConnectionHealthView machines={[PI]} ping={ping} nowMs={START} now={c.now} />);

    // Before any ping answers, there is no number to show. Not "0 ms".
    expect(screen.getByTestId("rtt-pi-1")).toHaveTextContent("latency —");

    for (let n = 0; n < rtts.length; n += 1) {
      await c.advance(n === 0 ? 0 : PING_INTERVAL_MS);
    }
    // All five samples are inside the one-minute window: sorted they are
    // [10, 20, 30, 80, 90], so the p50 is 30. The mean is 46, which is what a
    // view that averaged its samples would show.
    expect(screen.getByTestId("rtt-pi-1")).toHaveTextContent("latency p50 30 ms");
    expect(screen.getByTestId("rtt-pi-1")).not.toHaveTextContent("46");
  });

  it("is a median, not a mean, and only over the last minute", () => {
    const now = START + 60_000;
    const samples = [
      { atMs: now - 70_000, rttMs: 5_000 },   // aged out
      { atMs: now - 50_000, rttMs: 10 },
      { atMs: now - 30_000, rttMs: 20 },
      { atMs: now - 10_000, rttMs: 900 },
    ];
    // Median of [10, 20, 900] is 20. The mean is 310, and the mean WITH the
    // aged-out sample is 1482. Only one of those three numbers is right.
    expect(rttP50(samples, now)).toBe(20);
    expect(rttP50(samples, now)).not.toBe(310);
    expect(rttP50(samples, now)).not.toBe(1_482);
  });

  it("reports nothing rather than zero when no sample is in the window", () => {
    expect(rttP50([], START)).toBeNull();
    // Every sample aged out: still null. "0 ms" for a machine that has never
    // answered is the most reassuring possible lie.
    expect(rttP50([{ atMs: START - 120_000, rttMs: 7 }], START)).toBeNull();
    expect(rttP50([{ atMs: START - 120_000, rttMs: 7 }], START)).not.toBe(0);
  });

  it("keeps each Agent's latency separate", async () => {
    const c = clock();
    const ping = vi.fn(async (id: string) => (id === "pi-1" ? 11 : 22));
    render(<ConnectionHealthView machines={[PI, LOCAL]} ping={ping} nowMs={START}
                                now={c.now} localMachineId="local" />);
    await c.advance(0);

    expect(screen.getByTestId("rtt-pi-1")).toHaveTextContent("latency p50 11 ms");
    expect(screen.getByTestId("rtt-local")).toHaveTextContent("latency p50 22 ms");
  });
});

/** The toast region, so a query cannot pick up the stale overlay's banner. */
const toasts = () => within(screen.getByTestId("toasts"));

describe("transition_toasts", () => {
  it("announces a remote Agent going offline, once", async () => {
    const c = clock();
    const ping = vi.fn(async (): Promise<number | null> => null);
    render(<ConnectionHealthView machines={[PI]} ping={ping} nowMs={START} now={c.now}
                                localMachineId="local" rand={() => 0.5} />);

    await c.advance(0);
    await c.advance(PING_INTERVAL_MS);
    // Not yet: two misses is reconnecting, which is not an announced state.
    // The query is scoped to the toast region because the stale overlay's own
    // banner says "Lost connection to …" too, and an unscoped query would
    // report that overlay as a toast.
    expect(toasts().queryByText(/Lost connection/)).toBeNull();

    await c.advance(PING_INTERVAL_MS);
    expect(toasts().getAllByText("Lost connection to raspberry pi. Reconnecting…"))
      .toHaveLength(1);

    // Four more failed retries on the backoff schedule. "Once per transition"
    // means still one notice, not five.
    await c.advance(1_000);
    await c.advance(2_000);
    await c.advance(4_000);
    await c.advance(8_000);
    expect(toasts().getAllByText("Lost connection to raspberry pi. Reconnecting…"))
      .toHaveLength(1);
  });

  it("announces the Agent coming back, once", async () => {
    const c = clock();
    let up = false;
    const ping = vi.fn(async () => (up ? 8 : null));
    render(<ConnectionHealthView machines={[PI]} ping={ping} nowMs={START} now={c.now}
                                localMachineId="local" rand={() => 0.5} />);

    await c.advance(0);
    await c.advance(PING_INTERVAL_MS);
    await c.advance(PING_INTERVAL_MS);
    up = true;
    await c.advance(1_000);

    expect(toasts().getAllByText("raspberry pi is back online.")).toHaveLength(1);
    await c.advance(PING_INTERVAL_MS * 3);
    expect(toasts().getAllByText("raspberry pi is back online.")).toHaveLength(1);
  });

  it("says nothing at all for a healthy launch", async () => {
    const c = clock();
    const ping = vi.fn(async () => 7);
    render(<ConnectionHealthView machines={[PI]} ping={ping} nowMs={START} now={c.now}
                                localMachineId="local" />);

    await c.advance(0);
    await c.advance(PING_INTERVAL_MS * 4);
    // Every connection starts in `reconnecting`, so its first successful ping
    // is a transition. Announcing it would greet the user with a toast per
    // machine at every launch, which teaches them to ignore the notices.
    expect(screen.getByTestId("toasts")).toBeEmptyDOMElement();
  });

  it("says nothing for the local machine", async () => {
    const c = clock();
    const ping = vi.fn(async (): Promise<number | null> => null);
    render(<ConnectionHealthView machines={[LOCAL]} ping={ping} nowMs={START} now={c.now}
                                localMachineId="local" rand={() => 0.5} />);

    await c.advance(0);
    await c.advance(PING_INTERVAL_MS);
    await c.advance(PING_INTERVAL_MS);

    // The link state is still shown — the strip is not suppressed, only the
    // toast is. A toast saying the machine you are typing on went offline is
    // noise, because the App would not be running to show it.
    expect(screen.getByTestId("health-local")).toHaveAttribute("data-state", "offline");
    expect(screen.getByTestId("toasts")).toBeEmptyDOMElement();
  });

  it("can be dismissed", async () => {
    const c = clock();
    const ping = vi.fn(async (): Promise<number | null> => null);
    render(<ConnectionHealthView machines={[PI]} ping={ping} nowMs={START} now={c.now}
                                localMachineId="local" rand={() => 0.5} />);
    await c.advance(0);
    await c.advance(PING_INTERVAL_MS);
    await c.advance(PING_INTERVAL_MS);
    expect(toasts().getByText(/Lost connection/)).toBeInTheDocument();

    await act(async () => {
      screen.getByRole("button", { name: "Dismiss notice" }).click();
    });
    // The toast leaves the way it came (apple-design §7), so it is still
    // mounted for `EXIT_MS` while the exit plays. The surface is gone once
    // that has run — not the instant the pointer went down.
    await c.advance(EXIT_MS);
    expect(toasts().queryByText(/Lost connection/)).toBeNull();
    // The overlay stays. Dismissing a notice must not dismiss the fact that
    // the data on screen is old.
    expect(screen.getByTestId("stale-banner")).toBeInTheDocument();
  });
});
