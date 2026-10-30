// The Globe screen and the map it draws.

import { describe, expect, it, vi } from "vitest";
import { render, screen } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { GlobeView } from "./GlobeView";
import { WorldMap } from "./WorldMap";
import { COUNTRY_NAMES, arcPath, getWorld } from "./world";
import type { DestinationRecord, GeoStatus } from "../types";

function dest(over: Partial<DestinationRecord> & { id: string; ip: string }): DestinationRecord {
  return {
    domain: null, port: null, verdict: "ok", isPrivate: false, geo: null,
    asn: null, asOwner: null, program: null, pid: null, connections: 1,
    firstSeenToday: false, seenCount: 1, lastSeenAgo: "now", active: false,
    closedMsAgo: null, whyFlagged: null, ...over,
  } as DestinationRecord;
}

const NO_GEO: GeoStatus = { databasePresent: false, home: null };

describe("world", () => {
  it("projects the real atlas, offline", () => {
    // 175 countries from the bundled 110m file. Nothing is fetched: the test
    // runs with no network and the map still has land.
    const w = getWorld();
    expect(w.countries.length).toBeGreaterThan(150);
    expect(w.borders.length).toBeGreaterThan(1000);
    expect(w.graticule.length).toBeGreaterThan(100);
    // Antarctica is dropped — a third of the ink and no machine talks to it.
    expect(w.countries.some((c) => c.name === "Antarctica")).toBe(false);
  });

  it("is memoised, because projecting 175 countries per render is the slowest thing on screen", () => {
    expect(getWorld()).toBe(getWorld());
  });

  it("places a known point where it belongs", () => {
    const w = getWorld();
    const kigali = w.project(-1.95, 30.06);
    const anchorage = w.project(61.2, -149.9);
    // Equal Earth: east is right, north is up. Kigali is east of Anchorage
    // and below it.
    expect(kigali.x).toBeGreaterThan(anchorage.x);
    expect(kigali.y).toBeGreaterThan(anchorage.y);
  });

  it("bows an arc perpendicular to the line, so a short hop is not a straight stub", () => {
    const d = arcPath({ x: 0, y: 0 }, { x: 100, y: 0 });
    expect(d).toMatch(/^M0 0Q/);
    // The control point is off the line.
    const [, cy] = /Q[\d.-]+ ([\d.-]+)/.exec(d)!;
    expect(Math.abs(Number(cy))).toBeGreaterThan(0);
  });

  it("maps country codes to the atlas's own names", () => {
    expect(COUNTRY_NAMES.US).toBe("United States of America");
    expect(COUNTRY_NAMES.RW).toBe("Rwanda");
    // An unknown code tints nothing rather than guessing a neighbour.
    expect(COUNTRY_NAMES.ZZ).toBeUndefined();
  });
});

describe("WorldMap", () => {
  it("draws the world even when nothing can be placed", () => {
    render(<WorldMap destinations={[dest({ id: "d1", ip: "1.2.3.4" })]} home={null} />);
    const svg = screen.getByTestId("world-map");
    expect(svg).toBeInTheDocument();
    expect(svg.querySelectorAll("path").length).toBeGreaterThan(150);
    // Nothing placed, so no dot — NOT a dot at 0,0, which would put every
    // unplaceable address in the Gulf of Guinea and read as traffic.
    expect(screen.queryByTestId("map-dot-d1")).toBeNull();
    expect(svg.getAttribute("aria-label")).toContain("No destination has a location");
  });

  it("places what it can, and says how many", () => {
    render(
      <WorldMap
        destinations={[
          dest({ id: "d1", ip: "1.2.3.4", geo: { lat: 48.9, lon: 2.3, city: "Paris", country: "FR" } }),
          dest({ id: "d2", ip: "5.6.7.8" }),
        ]}
        home={{ lat: -1.95, lon: 30.06 }}
      />,
    );
    expect(screen.getByTestId("map-dot-d1")).toBeInTheDocument();
    expect(screen.queryByTestId("map-dot-d2")).toBeNull();
    expect(screen.getByTestId("map-home")).toBeInTheDocument();
    expect(screen.getByTestId("world-map").getAttribute("aria-label")).toContain("1 destinations");
  });
});

describe("GlobeView", () => {
  const DESTS = [
    dest({ id: "d1", ip: "1.2.3.4", domain: "updates.example.net", program: "/usr/bin/apt", connections: 24 }),
    dest({ id: "d2", ip: "5.6.7.8", verdict: "flagged", connections: 2 }),
  ];

  it("lists every endpoint beside the map", () => {
    render(<GlobeView destinations={DESTS} rollups={[]} geo={NO_GEO} />);
    expect(screen.getByTestId("endpoint-d1").textContent).toContain("updates.example.net");
    expect(screen.getByTestId("endpoint-d2").textContent).toContain("Flagged");
    expect(screen.getByTestId("globe-counters").textContent)
      .toBe("2 endpoints this session · 1 flagged");
  });

  it("says plainly what is NOT on the map, and why", () => {
    // The alternative is a map that looks empty for no stated reason, which
    // reads as a broken map rather than as a missing database.
    render(<GlobeView destinations={DESTS} rollups={[]} geo={NO_GEO} />);
    expect(screen.getByTestId("unplaced-note").textContent)
      .toContain("2 of 2 not on the map");
    expect(screen.getByTestId("unplaced-note").textContent)
      .toContain("no GeoIP database");
  });

  it("drops the note entirely when everything is placed", () => {
    render(
      <GlobeView
        destinations={[dest({ id: "d1", ip: "1.2.3.4", geo: { lat: 1, lon: 1, city: "X", country: "FR" } })]}
        rollups={[]}
        geo={{ databasePresent: true, home: null }}
      />,
    );
    expect(screen.queryByTestId("unplaced-note")).toBeNull();
  });

  it("keeps the promise that geolocation is local", () => {
    render(<GlobeView destinations={DESTS} rollups={[]} geo={NO_GEO} />);
    expect(screen.getByTestId("globe-local-note").textContent)
      .toContain("no lookup leaves the machine");
  });

  it("switches between the map and the 3D globe", async () => {
    render(<GlobeView destinations={DESTS} rollups={[]} geo={NO_GEO} />);
    expect(screen.getByTestId("world-map")).toBeInTheDocument();
    await userEvent.click(screen.getByTestId("mode-globe"));
    expect(screen.queryByTestId("world-map")).toBeNull();
    expect(screen.getByTestId("globe-svg")).toBeInTheDocument();
    await userEvent.click(screen.getByTestId("mode-map"));
    expect(screen.getByTestId("world-map")).toBeInTheDocument();
  });

  it("filters the list, and switches to programs", async () => {
    render(
      <GlobeView
        destinations={DESTS}
        rollups={[{ program: "curl", pid: 9, connections: 3, byVerdict: { ok: 3, watch: 0, flagged: 0 } }]}
        geo={NO_GEO}
      />,
    );
    await userEvent.type(screen.getByRole("searchbox", { name: "Search endpoints" }), "updates");
    expect(screen.getByTestId("endpoint-d1")).toBeInTheDocument();
    expect(screen.queryByTestId("endpoint-d2")).toBeNull();

    await userEvent.click(screen.getByTestId("tab-procs"));
    expect(screen.getByTestId("program-list")).toBeInTheDocument();
  });

  it("selects an endpoint", async () => {
    const onSelect = vi.fn();
    render(<GlobeView destinations={DESTS} rollups={[]} geo={NO_GEO} onSelect={onSelect} />);
    await userEvent.click(screen.getByTestId("endpoint-d2"));
    expect(onSelect).toHaveBeenCalledWith("d2");
  });

  it("an endpoint with no location says so rather than guessing a city", () => {
    render(<GlobeView destinations={DESTS} rollups={[]} geo={NO_GEO} />);
    expect(screen.getByTestId("endpoint-d1").textContent).toContain("raw IP · no location");
  });
});
