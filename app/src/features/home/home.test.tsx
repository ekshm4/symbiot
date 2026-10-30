// Home — the screen the window opens on.
//
// Its whole job is to be believed, so the tests are about the two ways a
// dashboard loses that: leading with reassurance that is not true, and
// printing a zero for a number nobody measured.

import { describe, expect, it, vi } from "vitest";
import { render, renderHook, screen } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { HomeView } from "./HomeView";
import { headlineFor, useHomeData, type HomeData } from "./useHomeData";

function data(over: Partial<HomeData> = {}): HomeData {
  const base: HomeData = {
    alerts: [],
  topPrograms: [],
  topCountries: [],
  unplaced: 0,
  health: [],
    needYou: 0,
    actNow: 0,
    watch: 0,
    destinations: 12,
    flagged: 0,
    programs: 4,
    capture: "capturing",
    badges: {},
    connected: true,
    headline: { text: "This machine is protected", tone: "ok" },
  };
  const next = { ...base, ...over };
  // The headline is derived, so a test that sets the counts gets the matching
  // sentence rather than one it had to remember to update.
  return {
    ...next,
    headline:
      over.headline ??
      headlineFor(next.connected, next.capture, next.actNow, next.watch),
  };
}

describe("headlineFor", () => {
  it("states the WORST thing that is true, in that order", () => {
    // A dashboard that leads with "protected" while four things need the user
    // is one nobody believes twice.
    expect(headlineFor(false, "capturing", 0, 0).text).toBe("Not connected to an Agent");
    expect(headlineFor(true, "offline", 0, 0).text).toBe("Nothing is being recorded");
    expect(headlineFor(true, "paused", 0, 0).text).toBe("Recording is paused");
    expect(headlineFor(true, "capturing", 2, 5).text).toBe("2 things need you now");
    expect(headlineFor(true, "capturing", 0, 3).text).toBe("3 things to watch");
    expect(headlineFor(true, "capturing", 0, 0).text).toBe("This machine is protected");
  });

  it("not connected outranks everything, including a clean count", () => {
    // Zero alerts from an Agent that is not there is not good news.
    expect(headlineFor(false, "capturing", 0, 0).tone).not.toBe("ok");
  });

  it("counts of one read as one", () => {
    expect(headlineFor(true, "capturing", 1, 0).text).toBe("1 thing needs you now");
    expect(headlineFor(true, "capturing", 0, 1).text).toBe("1 thing to watch");
  });

  it("the tone escalates with the finding", () => {
    expect(headlineFor(true, "capturing", 0, 0).tone).toBe("ok");
    expect(headlineFor(true, "capturing", 0, 1).tone).toBe("warn");
    expect(headlineFor(true, "capturing", 1, 0).tone).toBe("hot");
  });
});

describe("HomeView", () => {
  it("shows the headline and the counts", () => {
    render(<HomeView data={data({ needYou: 4, actNow: 2, watch: 2 })} onOpen={vi.fn()} />);
    expect(screen.getByTestId("home-headline").textContent).toContain("2 things need you now");
    // Scoped to the card: "4" also appears as the programs count, and a bare
    // `getByText("4")` matched both — which would have passed for a Home that
    // printed the right number in the wrong place.
    const needYou = screen.getByRole("button", { name: "Open alerts" });
    expect(needYou.textContent).toContain("4");
    expect(needYou.textContent).toContain("2 act now · 2 to watch");
  });

  it("an unknown figure is an em dash, never a zero", () => {
    // "0 places this machine talks to" is a CLAIM, and it cannot be made
    // without an Agent. The two look identical as a number and mean opposite
    // things, and only one of them is reassuring.
    render(
      <HomeView
        data={data({ connected: false, destinations: null, programs: null })}
        onOpen={vi.fn()}
      />,
    );
    expect(screen.getAllByText("—").length).toBeGreaterThanOrEqual(2);
    expect(screen.getAllByText("no Agent connected").length).toBe(2);
  });

  it("every card that has a screen behind it opens that screen", () => {
    // A figure with no way to check it is one people either over-trust or
    // ignore, and both are worse than a number you can click.
    const onOpen = vi.fn();
    render(<HomeView data={data({ needYou: 1, actNow: 1 })} onOpen={onOpen} />);
    return (async () => {
      await userEvent.click(screen.getByRole("button", { name: "Open alerts" }));
      expect(onOpen).toHaveBeenCalledWith("alerts");
      await userEvent.click(screen.getByRole("button", { name: "Open the globe" }));
      expect(onOpen).toHaveBeenCalledWith("globe");
      await userEvent.click(screen.getByRole("button", { name: "Open the services tree" }));
      expect(onOpen).toHaveBeenCalledWith("services");
    })();
  });

  it("a card with no screen behind it is not a button", () => {
    // "Sent off this machine" has nowhere to go. Rendering it as a button
    // would be a control that swallows a click.
    render(<HomeView data={data()} onOpen={vi.fn()} />);
    expect(screen.queryByRole("button", { name: /sent off/i })).toBeNull();
    expect(screen.getByText("127.0.0.1 only · no cloud model configured"))
      .toBeInTheDocument();
  });

  it("says plainly when an Agent is connected but recording nothing", () => {
    render(<HomeView data={data({ capture: "paused" })} onOpen={vi.fn()} />);
    expect(screen.getByTestId("home-headline").textContent).toContain("Recording is paused");
    expect(screen.getByText(/nothing is being recorded right now/i)).toBeInTheDocument();
  });

  it("names the flagged destinations rather than only counting them", () => {
    render(<HomeView data={data({ destinations: 9, flagged: 2 })} onOpen={vi.fn()} />);
    expect(screen.getByText("2 marked worth a look")).toBeInTheDocument();
  });
});

// ---------------------------------------------------------------- the panels

describe("the lower half", () => {
  const visual = {
    destinations: [
      { id: "d1", ip: "203.0.113.4", domain: null, port: 443, verdict: "ok" as const,
        isPrivate: false, geo: { lat: 0, lon: 0, city: "", country: "DE" },
        asn: null, asOwner: null, program: "chrome", pid: 1,
        connections: 5, firstSeen: "", lastSeen: "" },
      { id: "d2", ip: "198.51.100.9", domain: null, port: 443, verdict: "flagged" as const,
        isPrivate: false, geo: null, asn: null, asOwner: null, program: "node", pid: 2,
        connections: 2, firstSeen: "", lastSeen: "" },
      { id: "d3", ip: "192.168.1.5", domain: null, port: 53, verdict: "ok" as const,
        isPrivate: true, geo: null, asn: null, asOwner: null, program: "resolved", pid: 3,
        connections: 9, firstSeen: "", lastSeen: "" },
    ],
    rollups: [
      { program: "chrome", pid: 1, connections: 45,
        byVerdict: { ok: 40, watch: 3, flagged: 2 } },
      { program: "node", pid: 2, connections: 3, byVerdict: { ok: 3, watch: 0, flagged: 0 } },
    ],
    tree: [],
    geo: { databasePresent: false, home: null },
  } as never;

  it("ranks programs by connections, and counts what is worth a look", () => {
    const d = renderHook(() => useHomeData({}, { status: null, visual })).result.current;
    expect(d.topPrograms.map((p) => p.program)).toEqual(["chrome", "node"]);
    expect(d.topPrograms[0].flagged).toBe(5);
  });

  it("counts countries, and counts what it could not place rather than guessing", () => {
    // A destination with no country is a gap in the GeoIP database. Putting
    // it anywhere would invent the one fact this screen is asked for.
    const d = renderHook(() => useHomeData({}, { status: null, visual })).result.current;
    expect(d.topCountries).toEqual([{ code: "DE", name: "Germany", connections: 5 }]);
    expect(d.unplaced).toBe(1);
  });

  it("never counts the local network as somewhere it talks to", () => {
    const d = renderHook(() => useHomeData({}, { status: null, visual })).result.current;
    expect(d.topCountries.some((c) => c.connections === 9)).toBe(false);
  });

  it("a health figure that was not read is an em dash, not a zero", () => {
    const d = renderHook(() => useHomeData({}, { status: null, visual })).result.current;
    expect(d.health.find((h) => h.id === "rules")?.value).toBe("—");
    expect(d.health.find((h) => h.id === "modules")?.note).toBe("no Agent connected");
  });
});
