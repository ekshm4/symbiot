// globe behaviours 1-10. The test names are the contract in
// `09-visual-views/globe/tech.md`.
//
// Every describe below pairs a POSITIVE assertion with the case where the mark
// must be ABSENT. That is not padding: this project has three times shipped a
// check that passed while proving nothing, and "an arc is drawn" is exactly
// the kind of assertion that also holds when nothing is drawn at all (because
// `getAllByTestId` on a globe with one arc and a globe with the wrong arc both
// return something). The negative half is what gives each test teeth.
//
// Two of them are load-bearing rather than cosmetic:
//  - `no_network` stubs every network entry point the view could reach, ARMS
//    each stub to prove the stub itself works, and then asserts none was
//    touched. Principle P1 is the product, not a nicety.
//  - `reduced_motion` asserts the Globe leans on ui/tokens.css's existing
//    switch and adds no second opinion of its own, and that no mark starts
//    invisible — with animation off, a mark whose static opacity were 0 would
//    simply never appear, which turns a calm setting into hidden evidence.

import { describe, it, expect, vi, afterEach } from "vitest";
import { render, screen, fireEvent } from "@testing-library/react";
import { readFileSync, readdirSync, statSync } from "node:fs";
import { join } from "node:path";
import { Globe, GEO_MISSING_BANNER, LOCAL_GEOIP_NOTE, WAITING_LINE } from "./Globe";
import { ARC_LINGER_MS, FLOOD_ARC_LIMIT } from "./arcs";
import { FLAGGED_NEW, HOME, PRIVATE, SEEN_BEFORE, WATCHED, dest } from "../fixtures";
import { VERDICT_TONE, type DestinationRecord, type GeoStatus } from "../types";

const GEO: GeoStatus = { databasePresent: true, home: HOME };
const NO_DB: GeoStatus = { databasePresent: false, home: HOME };
const NO_HOME: GeoStatus = { databasePresent: true, home: null };

// ---------------------------------------------------------------- CSS reading
// The verdict colours and every animation live in globe.css, so the only place
// those two behaviours are decidable is the stylesheet — the same technique
// ui/components.test.tsx uses for the tokens-only lint.
const HERE = __dirname;
const SRC = join(HERE, "..", "..", "..");
const globeCss = readFileSync(join(HERE, "globe.css"), "utf8");
const tokensCss = readFileSync(join(SRC, "ui", "tokens.css"), "utf8");

function stripComments(css: string): string {
  return css.replace(/\/\*[\s\S]*?\*\//g, "");
}

function stripKeyframes(css: string): string {
  return stripComments(css).replace(
    /@keyframes\s+[\w-]+\s*\{(?:[^{}]*\{[^{}]*\})*[^{}]*\}/g,
    "",
  );
}

/** The declarations of a top-level rule, with keyframe steps excluded. */
function ruleBody(css: string, selector: string): string {
  const esc = selector.replace(/[.*+?^${}()|[\]\\]/g, "\\$&");
  const m = new RegExp(`(?:^|})\\s*${esc}\\s*\\{([^}]*)\\}`).exec(stripKeyframes(css));
  return m ? m[1] : "";
}

function keyframesBody(css: string, name: string): string {
  const m = new RegExp(
    `@keyframes\\s+${name}\\s*\\{((?:[^{}]*\\{[^{}]*\\})*[^{}]*)\\}`,
  ).exec(stripComments(css));
  return m ? m[1] : "";
}

// A grid of placed, active destinations inside the hemisphere that faces the
// viewer, so every one of them really is drawn and the flood counts are exact
// rather than "however many happened to be in front".
function grid(n: number, over: Partial<DestinationRecord> = {}): DestinationRecord[] {
  const out: DestinationRecord[] = [];
  for (let i = 0; i < n; i += 1) {
    const lat = -30 + ((i % 10) * 9);
    const lon = -30 + (Math.floor(i / 10) * 5.5);
    out.push(
      dest(`d-${i}`, `198.51.100.${i % 256}`, {
        domain: `host-${i}.example.net`,
        geo: { lat, lon, city: `City ${i}`, country: "XX" },
        program: "chrome",
        pid: 2201,
        active: true,
        ...over,
      }),
    );
  }
  return out;
}

const dests = (ids: string[]) => screen.queryAllByTestId("arc").map((a) => a.getAttribute("data-dest")).filter((d) => ids.includes(d ?? ""));

// ---------------------------------------------------------------- behaviour 1
describe("home_point", () => {
  it("draws home as a pulsing ring, not a dot, and promises local geolocation", () => {
    render(<Globe destinations={[]} geo={GEO} />);

    const ring = screen.getByTestId("home-ring");
    expect(ring.tagName.toLowerCase()).toBe("circle");
    expect(ring.getAttribute("class")).toContain("gl-home");

    // "a pulsing ring (not a dot)": a ring is unfilled and stroked. A filled
    // circle would read as a destination dot, which is the one thing home must
    // not look like.
    const home = ruleBody(globeCss, ".gl-home");
    expect(home).toMatch(/fill:\s*none/);
    expect(home).toMatch(/stroke:\s*var\(--/);
    expect(home).toMatch(/animation:\s*ckPulse/);

    expect(screen.getByTestId("globe-local-note").textContent).toBe(LOCAL_GEOIP_NOTE);
  });

  it("draws no home ring at all before the Agent reports a home city", () => {
    // Without this the test above would pass on a component that drew a ring
    // at a hardcoded position regardless of the data.
    render(<Globe destinations={[]} geo={NO_HOME} />);
    expect(screen.queryByTestId("home-ring")).toBeNull();
    expect(screen.getByTestId("globe-local-note").textContent).toBe(LOCAL_GEOIP_NOTE);
  });
});

// ---------------------------------------------------------------- behaviour 2
describe("counters_strip", () => {
  it("reads '<n> active connections · <n> unique destinations today · <n> flagged'", () => {
    // 45 + 1 + 3 + 2 open connections across four destinations, one flagged.
    render(
      <Globe destinations={[SEEN_BEFORE, FLAGGED_NEW, WATCHED, PRIVATE]} geo={GEO} />,
    );
    expect(screen.getByTestId("globe-counters").textContent).toBe(
      "51 active connections · 4 unique destinations today · 1 flagged",
    );
  });

  it("counts a different set differently, and reads zero with no traffic", () => {
    // Two guards in one: the strip is computed, not a fixed string, and the
    // no-traffic state says so instead of showing yesterday's numbers.
    const { unmount } = render(<Globe destinations={[WATCHED]} geo={GEO} />);
    expect(screen.getByTestId("globe-counters").textContent).toBe(
      "3 active connections · 1 unique destinations today · 0 flagged",
    );
    unmount();

    render(<Globe destinations={[]} geo={GEO} />);
    expect(screen.getByTestId("globe-counters").textContent).toBe(
      "0 active connections · 0 unique destinations today · 0 flagged",
    );
    expect(screen.getByTestId("globe-empty").textContent).toBe(WAITING_LINE);
  });

  it("does not count a closed connection as active", () => {
    const closed = dest("d-closed", "198.51.100.9", {
      geo: { lat: 10, lon: 10, city: "Nowhere", country: "XX" },
      active: false,
      closedMsAgo: 500,
      connections: 7,
    });
    render(<Globe destinations={[closed]} geo={GEO} />);
    expect(screen.getByTestId("globe-counters").textContent).toBe(
      "0 active connections · 1 unique destinations today · 0 flagged",
    );
  });
});

// ---------------------------------------------------------------- behaviour 3
describe("arcs_colored_by_verdict", () => {
  it("gives every public destination a dot and an arc in its verdict's colour", () => {
    render(<Globe destinations={[SEEN_BEFORE, WATCHED, FLAGGED_NEW]} geo={GEO} />);

    const arcs = screen.getAllByTestId("arc");
    const dots = screen.getAllByTestId("dot");
    expect(arcs).toHaveLength(3);
    expect(dots).toHaveLength(3);

    const classOf = (testid: string, id: string) =>
      screen
        .getAllByTestId(testid)
        .find((e) => e.getAttribute("data-dest") === id)!
        .getAttribute("class") ?? "";

    expect(classOf("arc", "d-cdn")).toContain("gl-v-ok");
    expect(classOf("arc", "d-watch")).toContain("gl-v-watch");
    expect(classOf("arc", "d-exfil")).toContain("gl-v-flagged");
    expect(classOf("dot", "d-exfil")).toContain("gl-v-flagged");

    // And those classes really are the RiskBadge palette. Without this the
    // assertions above would only prove a class name was spelled right.
    expect(ruleBody(globeCss, ".gl-v-ok")).toMatch(/stroke:\s*var\(--ok\)/);
    expect(ruleBody(globeCss, ".gl-v-watch")).toMatch(/stroke:\s*var\(--warn\)/);
    expect(ruleBody(globeCss, ".gl-v-flagged")).toMatch(/stroke:\s*var\(--hot\)/);
  });

  it("maps every verdict to a tone that tokens.css actually defines", () => {
    // `types.ts` restates the design system's `Tone` union rather than
    // importing it (see the comment there: a .ts file cannot import a .tsx one
    // under this tsconfig). This is what keeps the restatement honest — a tone
    // that no longer exists would otherwise render a mark with no colour at
    // all, which on this view means a flagged endpoint looking like nothing.
    const tones = Object.values(VERDICT_TONE);
    expect(tones).toEqual(["ok", "warn", "hot"]);
    for (const tone of tones) {
      expect(tokensCss, `--${tone} must be a token`).toMatch(
        new RegExp(`\\s--${tone}:\\s*\\S`),
      );
    }
  });

  it("draws no arc and no dot when there is no traffic", () => {
    render(<Globe destinations={[]} geo={GEO} />);
    expect(screen.queryAllByTestId("arc")).toHaveLength(0);
    expect(screen.queryAllByTestId("dot")).toHaveLength(0);
  });
});

// ---------------------------------------------------------------- behaviour 4
describe("new_vs_seen_animation", () => {
  it("fades in a connection new today and gives a repeat one a tick instead", () => {
    render(<Globe destinations={[FLAGGED_NEW, SEEN_BEFORE]} geo={GEO} />);

    const pick = (testid: string, id: string) =>
      screen.getAllByTestId(testid).find((e) => e.getAttribute("data-dest") === id)!;

    // New today: the dot fades in and the arc is drawn with the flow.
    expect(pick("dot", "d-exfil").getAttribute("data-anim")).toBe("fade-in");
    expect(pick("dot", "d-exfil").getAttribute("class")).toContain("gl-dot-in");
    expect(pick("arc", "d-exfil").getAttribute("data-anim")).toBe("flow");
    expect(pick("arc", "d-exfil").getAttribute("class")).toContain("gl-arc-flow");

    // Already seen today: a tick, and NO fade-in. Both halves matter — a
    // component that showed the tick and also faded in would still be wrong,
    // because then repeat traffic would not stay calm.
    const tick = screen.getAllByTestId("seen-tick");
    expect(tick).toHaveLength(1);
    expect(tick[0].getAttribute("data-dest")).toBe("d-cdn");
    expect(pick("dot", "d-cdn").getAttribute("data-anim")).toBe("none");
    expect(pick("dot", "d-cdn").getAttribute("class")).not.toContain("gl-dot-in");
    expect(pick("arc", "d-cdn").getAttribute("data-anim")).toBe("none");
  });

  it("settles an open arc, fades a closed one, and drops it once the linger passes", () => {
    const at = { lat: 20, lon: 20, city: "Somewhere", country: "XX" };
    const open = dest("d-open", "198.51.100.1", { geo: at, active: true });
    const closing = dest("d-closing", "198.51.100.2", {
      geo: at,
      active: false,
      closedMsAgo: ARC_LINGER_MS - 1000,
    });
    const gone = dest("d-gone", "198.51.100.3", {
      geo: at,
      active: false,
      closedMsAgo: ARC_LINGER_MS + 1000,
    });

    render(<Globe destinations={[open, closing, gone]} geo={GEO} />);

    expect(dests(["d-open"])).toEqual(["d-open"]);
    expect(dests(["d-closing"])).toEqual(["d-closing"]);
    // Past the linger window the arc is GONE, not merely faint. A dead
    // connection that kept its mark would make the machine look busier than
    // it is, which is the whole reason this view is trusted.
    expect(dests(["d-gone"])).toEqual([]);

    const phaseOf = (id: string) =>
      screen
        .getAllByTestId("arc")
        .find((e) => e.getAttribute("data-dest") === id)!
        .getAttribute("data-phase");
    expect(phaseOf("d-open")).toBe("open");
    expect(phaseOf("d-closing")).toBe("closing");

    // "the arc settles to a faint line": the flow animation must END at the
    // faint opacity the static rule declares, or every new arc would stay
    // bright forever and nothing would look calm.
    const faint = /opacity:\s*([0-9.]+)/.exec(ruleBody(globeCss, ".gl-arc"))?.[1];
    expect(faint).toBeTruthy();
    expect(Number(faint)).toBeLessThan(1);
    const flow = keyframesBody(globeCss, "glArcFlow");
    const to = /to\s*\{([^}]*)\}/.exec(flow)?.[1] ?? "";
    expect(to).toContain(`opacity: ${faint}`);
  });
});

// ---------------------------------------------------------------- behaviour 5
describe("private_grouped", () => {
  it("groups private destinations as 'local network' and draws no arc for them", () => {
    // `d-nas` is private AND has coordinates. That combination is the whole
    // point of this fixture: a private destination with no coordinates would
    // be skipped by behaviour 8's rule anyway, so a test using only that case
    // would still pass on a component that had never heard of behaviour 5.
    const locatedPrivate = dest("d-nas", "10.0.0.5", {
      domain: "nas.lan",
      isPrivate: true,
      geo: { lat: 52.5, lon: 13.4, city: "Berlin", country: "DE" },
      program: "smbd",
      pid: 820,
    });
    render(<Globe destinations={[PRIVATE, locatedPrivate, SEEN_BEFORE]} geo={GEO} />);

    expect(screen.getByTestId("local-group").textContent).toContain("local network · 2");
    // The public destination in the same render DOES get an arc, so this
    // cannot pass by drawing nothing at all.
    expect(dests(["d-cdn"])).toEqual(["d-cdn"]);
    expect(dests(["d-router", "d-nas"])).toEqual([]);
    const dotIds = screen.getAllByTestId("dot").map((d) => d.getAttribute("data-dest"));
    expect(dotIds).toEqual(["d-cdn"]);
  });

  it("shows no local network group when every destination is public", () => {
    render(<Globe destinations={[SEEN_BEFORE, WATCHED]} geo={GEO} />);
    expect(screen.queryByTestId("local-group")).toBeNull();
  });

  it("counts a private destination in the strip even though it has no arc", () => {
    // behaviour 5 removes the ARC, not the destination: it is still traffic.
    render(<Globe destinations={[PRIVATE]} geo={GEO} />);
    expect(screen.getByTestId("globe-counters").textContent).toBe(
      "2 active connections · 1 unique destinations today · 0 flagged",
    );
  });
});

// ---------------------------------------------------------------- behaviour 6
describe("click_selects", () => {
  it("selects that destination when its dot is clicked", () => {
    const onSelect = vi.fn();
    render(<Globe destinations={[SEEN_BEFORE, FLAGGED_NEW]} geo={GEO} onSelect={onSelect} />);
    const dot = screen
      .getAllByTestId("dot")
      .find((e) => e.getAttribute("data-dest") === "d-exfil")!;
    fireEvent.click(dot);
    expect(onSelect).toHaveBeenCalledTimes(1);
    expect(onSelect).toHaveBeenCalledWith("d-exfil");
  });

  it("selects that destination when its arc is clicked", () => {
    const onSelect = vi.fn();
    render(<Globe destinations={[SEEN_BEFORE, FLAGGED_NEW]} geo={GEO} onSelect={onSelect} />);
    const arc = screen
      .getAllByTestId("arc")
      .find((e) => e.getAttribute("data-dest") === "d-cdn")!;
    fireEvent.click(arc);
    expect(onSelect).toHaveBeenCalledWith("d-cdn");
  });

  it("is reachable from the keyboard, so selection does not need a mouse", () => {
    const onSelect = vi.fn();
    render(<Globe destinations={[FLAGGED_NEW]} geo={GEO} onSelect={onSelect} />);
    const target = screen.getAllByRole("button", { name: /91\.207\.4\.18|Sofia/ })[0];
    fireEvent.keyDown(target, { key: "Enter" });
    expect(onSelect).toHaveBeenCalledWith("d-exfil");
  });

  it("selects nothing when the globe itself is clicked", () => {
    // Without this, a component that called onSelect on every click inside the
    // svg would pass all three tests above.
    const onSelect = vi.fn();
    render(<Globe destinations={[SEEN_BEFORE]} geo={GEO} onSelect={onSelect} />);
    fireEvent.click(screen.getByTestId("globe-svg"));
    fireEvent.click(screen.getByTestId("graticule"));
    expect(onSelect).not.toHaveBeenCalled();
  });
});

// ---------------------------------------------------------------- behaviour 7
describe("flood_bundling", () => {
  it("bundles nearby arcs behind a density ring above 150 simultaneous arcs", () => {
    const many = grid(FLOOD_ARC_LIMIT + 10);
    render(<Globe destinations={many} geo={GEO} />);

    const ring = screen.getByTestId("density-ring");
    expect(ring.getAttribute("data-arcs")).toBe(String(FLOOD_ARC_LIMIT + 10));

    // "a density ring around home REPLACES single arcs".
    expect(screen.queryAllByTestId("arc")).toHaveLength(0);

    const bundles = screen.getAllByTestId("bundle");
    expect(bundles.length).toBeGreaterThan(0);
    expect(bundles.length).toBeLessThan(FLOOD_ARC_LIMIT);
    // Nothing is silently dropped by bundling: every arc is still represented.
    const represented = bundles.reduce(
      (n, b) => n + Number(b.getAttribute("data-count")),
      0,
    );
    expect(represented).toBe(FLOOD_ARC_LIMIT + 10);
    // The dots stay, so the locations are not lost with the arcs.
    expect(screen.getAllByTestId("dot")).toHaveLength(FLOOD_ARC_LIMIT + 10);
  });

  it("draws single arcs and no density ring at the threshold", () => {
    render(<Globe destinations={grid(FLOOD_ARC_LIMIT)} geo={GEO} />);
    expect(screen.queryByTestId("density-ring")).toBeNull();
    expect(screen.queryAllByTestId("bundle")).toHaveLength(0);
    expect(screen.getAllByTestId("arc")).toHaveLength(FLOOD_ARC_LIMIT);
  });

  it("keeps a flagged destination flagged inside a bundle", () => {
    // A bundle painted with the COMMONEST verdict would hide one flagged
    // destination inside a flood of routine traffic — the exact failure this
    // view exists to prevent. All but one here are ok.
    const many = grid(FLOOD_ARC_LIMIT + 10);
    many[0] = { ...many[0], verdict: "flagged" };
    render(<Globe destinations={many} geo={GEO} />);
    const verdicts = screen
      .getAllByTestId("bundle")
      .map((b) => b.getAttribute("data-verdict"));
    expect(verdicts).toContain("flagged");
  });
});

// ---------------------------------------------------------------- behaviour 8
describe("geo_missing_state", () => {
  it("shows only home and the banner when there is no GeoIP database", () => {
    render(<Globe destinations={[SEEN_BEFORE, FLAGGED_NEW]} geo={NO_DB} />);

    expect(screen.getByTestId("geo-banner").textContent).toBe(GEO_MISSING_BANNER);
    expect(screen.queryAllByTestId("arc")).toHaveLength(0);
    expect(screen.queryAllByTestId("dot")).toHaveLength(0);
    expect(screen.getByTestId("home-ring")).toBeInTheDocument();
    // The destinations are not forgotten: the panels still work from IP and
    // ASN, so the Globe has to keep counting them.
    expect(screen.getByTestId("unplaced-group").textContent).toContain("not located · 2");
    expect(screen.getByTestId("globe-counters").textContent).toBe(
      "46 active connections · 2 unique destinations today · 1 flagged",
    );
  });

  it("shows no banner and draws the arcs once a GeoIP database is present", () => {
    render(<Globe destinations={[SEEN_BEFORE, FLAGGED_NEW]} geo={GEO} />);
    expect(screen.queryByTestId("geo-banner")).toBeNull();
    expect(screen.queryByTestId("unplaced-group")).toBeNull();
    expect(screen.getAllByTestId("arc")).toHaveLength(2);
  });

  it("does not draw a destination the database could not place", () => {
    const unplaceable = dest("d-nowhere", "198.51.100.77", { geo: null });
    render(<Globe destinations={[unplaceable, SEEN_BEFORE]} geo={GEO} />);
    expect(dests(["d-nowhere"])).toEqual([]);
    expect(dests(["d-cdn"])).toEqual(["d-cdn"]);
    expect(screen.getByTestId("unplaced-group").textContent).toContain("not located · 1");
  });
});

// ---------------------------------------------------------------- behaviour 9
describe("reduced_motion", () => {
  const flat = stripKeyframes(globeCss);

  it("relies on tokens.css's switch, which really does cover both ways to ask", () => {
    // The Globe's whole reduced-motion story is "tokens.css already does it".
    // If either of these rules disappeared, the Globe would animate for a user
    // who asked it not to and no other test would notice.
    const motionOff = /:root\[data-motion="off"\][\s\S]*?\{[^}]*animation:\s*none\s*!important/;
    const osPref =
      /@media\s*\(prefers-reduced-motion:\s*reduce\)\s*\{[\s\S]*?animation:\s*none\s*!important/;
    expect(tokensCss).toMatch(motionOff);
    expect(tokensCss).toMatch(osPref);
  });

  it("adds no second mechanism of its own", () => {
    // Two mechanisms drift apart, and the one that drifts is always the one
    // the user is actually using. Comments are stripped first, so the files
    // may still EXPLAIN the mechanism they defer to — only code counts.
    const sources = ["Globe.tsx", "arcs.ts", "projection.ts"].map((f) =>
      stripComments(readFileSync(join(HERE, f), "utf8")).replace(/^\s*\/\/.*$/gm, ""),
    );
    for (const src of sources) {
      expect(src).not.toMatch(/matchMedia/);
      expect(src).not.toMatch(/prefers-reduced-motion/);
      expect(src).not.toMatch(/data-motion/);
      // A JS animation loop would also escape tokens.css entirely.
      expect(src).not.toMatch(/requestAnimationFrame/);
    }
    const css = stripComments(globeCss);
    expect(css).not.toMatch(/prefers-reduced-motion/);
    expect(css).not.toMatch(/data-motion/);
  });

  it("gives every animated mark its FINAL appearance as its static value", () => {
    // behaviour 9: "marks appear at their final opacity". With
    // `animation: none !important` an element renders at its static values, so
    // any rule outside a @keyframes block that set opacity to 0 would hide the
    // mark forever under reduced motion. The starting value belongs only in
    // the keyframes.
    // `stroke-opacity` is excluded on purpose: .gl-hit is an intentionally
    // invisible pointer target, not a mark, and it is never animated.
    expect(flat).not.toMatch(/(?:^|[{;\s])opacity:\s*0(?:\.0+)?\s*[;}]/);
    expect(flat).not.toMatch(/visibility:\s*hidden/);
    expect(flat).not.toMatch(/display:\s*none/);
    expect(flat).not.toMatch(/stroke-dasharray/);
    // The fade-in's start value is where it should be, so the rule above is
    // checking something that exists rather than nothing.
    expect(keyframesBody(globeCss, "glDotIn")).toMatch(/opacity:\s*0/);
    expect(keyframesBody(globeCss, "glArcFlow")).toMatch(/stroke-dasharray/);
  });

  it("holds the last frame of every one-shot animation", () => {
    // Without `forwards` the mark would snap back to the keyframes' start and
    // flicker, which is motion nobody asked for.
    const oneShots = [...flat.matchAll(/animation:\s*(gl[\w-]+)[^;]*;/g)];
    expect(oneShots.length).toBeGreaterThan(0);
    for (const [decl, name] of oneShots) {
      expect(decl, `${name} must hold its final frame`).toContain("forwards");
      // And the animation it names must exist, or it silently never runs.
      expect(keyframesBody(globeCss, name), `@keyframes ${name}`).not.toBe("");
    }
  });

  it("renders exactly the same marks with motion off as with motion on", () => {
    const fixture = [SEEN_BEFORE, FLAGGED_NEW, WATCHED];
    const ids = () => screen.getAllByTestId("dot").map((d) => d.getAttribute("data-dest"));

    const { unmount } = render(<Globe destinations={fixture} geo={GEO} />);
    const withMotion = ids();
    unmount();

    document.documentElement.setAttribute("data-motion", "off");
    try {
      render(<Globe destinations={fixture} geo={GEO} />);
      // Turning motion off must calm the view, never hide data from it.
      expect(ids()).toEqual(withMotion);
      expect(screen.getAllByTestId("arc")).toHaveLength(3);
    } finally {
      document.documentElement.removeAttribute("data-motion");
    }
  });
});

// ---------------------------------------------------------------- behaviour 10
describe("no_network", () => {
  // P1 local-first. The tech spec types this test as e2e; there is no
  // Playwright harness yet, so it runs here, where it can do something an
  // end-to-end screenshot cannot: replace every network entry point with a spy
  // and prove none of them was touched.
  //
  // Each stub is ARMED first — called once on purpose to show the spy records
  // calls — and only then is the "never called" assertion meaningful. An
  // unarmed spy that reports zero calls is indistinguishable from a spy that
  // was installed on the wrong object, which is precisely the "passed while
  // proving nothing" failure this project has already shipped three times.

  const saved: Record<string, unknown> = {};
  const g = globalThis as unknown as Record<string, unknown>;

  afterEach(() => {
    for (const [k, v] of Object.entries(saved)) {
      if (v === undefined) delete g[k];
      else g[k] = v;
    }
    vi.restoreAllMocks();
  });

  it("makes no network call of any kind, in any of its states", () => {
    const fetchSpy = vi.fn(() => Promise.resolve(new Response("")));
    const beaconSpy = vi.fn(() => true);
    const xhrOpen = vi.fn();
    const xhrSend = vi.fn();
    const wsSpy = vi.fn();
    const esSpy = vi.fn();

    for (const k of ["fetch", "WebSocket", "EventSource", "XMLHttpRequest"]) {
      saved[k] = g[k];
    }
    g.fetch = fetchSpy;
    g.WebSocket = wsSpy;
    g.EventSource = esSpy;
    class FakeXhr {
      open(...a: unknown[]) { xhrOpen(...a); }
      send(...a: unknown[]) { xhrSend(...a); }
    }
    g.XMLHttpRequest = FakeXhr;
    const realBeacon = navigator.sendBeacon;
    Object.defineProperty(navigator, "sendBeacon", {
      value: beaconSpy, configurable: true, writable: true,
    });

    // --- arm every trap, so a zero below means "not called", not "not wired".
    void (g.fetch as typeof fetchSpy)();
    new (g.WebSocket as unknown as new () => unknown)();
    new (g.EventSource as unknown as new () => unknown)();
    const probe = new FakeXhr();
    probe.open("GET", "about:blank");
    probe.send();
    navigator.sendBeacon("about:blank");
    expect(fetchSpy).toHaveBeenCalledTimes(1);
    expect(wsSpy).toHaveBeenCalledTimes(1);
    expect(esSpy).toHaveBeenCalledTimes(1);
    expect(xhrOpen).toHaveBeenCalledTimes(1);
    expect(xhrSend).toHaveBeenCalledTimes(1);
    expect(beaconSpy).toHaveBeenCalledTimes(1);

    fetchSpy.mockClear();
    wsSpy.mockClear();
    esSpy.mockClear();
    xhrOpen.mockClear();
    xhrSend.mockClear();
    beaconSpy.mockClear();

    // --- now exercise the view in every state it has: live traffic, the
    // flood fallback, the no-GeoIP state and the no-traffic state. A map
    // library typically fetches on first paint, on projection change and on
    // zoom, so one render would not be enough to clear the view.
    for (const props of [
      { destinations: [SEEN_BEFORE, FLAGGED_NEW, WATCHED, PRIVATE], geo: GEO },
      { destinations: grid(FLOOD_ARC_LIMIT + 10), geo: GEO },
      { destinations: [SEEN_BEFORE], geo: NO_DB },
      { destinations: [], geo: NO_HOME },
    ]) {
      const { unmount } = render(<Globe {...props} />);
      unmount();
    }

    expect(fetchSpy).not.toHaveBeenCalled();
    expect(wsSpy).not.toHaveBeenCalled();
    expect(esSpy).not.toHaveBeenCalled();
    expect(xhrOpen).not.toHaveBeenCalled();
    expect(xhrSend).not.toHaveBeenCalled();
    expect(beaconSpy).not.toHaveBeenCalled();

    Object.defineProperty(navigator, "sendBeacon", {
      value: realBeacon, configurable: true, writable: true,
    });
  });

  it("renders no element that would make the browser fetch something itself", () => {
    // A spy on `fetch` cannot see a tile loaded by an <image href>, a webfont
    // pulled by a <link>, or a `url(...)` in a style attribute. Those are the
    // ways a map view leaks without ever calling a JS API.
    const { container } = render(
      <Globe destinations={[SEEN_BEFORE, FLAGGED_NEW, WATCHED]} geo={GEO} />,
    );
    const fetchers = container.querySelectorAll(
      "img, image, use, link, script, iframe, object, embed, video, audio, source",
    );
    expect([...fetchers].map((e) => e.tagName)).toEqual([]);
    // The marks ARE there, so this is not passing on an empty render.
    expect(screen.getAllByTestId("arc")).toHaveLength(3);
    for (const el of container.querySelectorAll("[style]")) {
      expect(el.getAttribute("style")).not.toContain("url(");
    }
  });

  it("names no URL and no fetching API anywhere in the section's source", () => {
    // The two tests above cover what this build does. This one covers the next
    // change: the moment someone adds a tile server or a Google Font the
    // string appears here, long before anyone notices a request.
    const feature = join(SRC, "features", "visual");
    const files: string[] = [];
    const walk = (dir: string) => {
      for (const name of readdirSync(dir)) {
        const p = join(dir, name);
        if (statSync(p).isDirectory()) walk(p);
        else if (/\.(tsx?|css)$/.test(p) && !/\.test\./.test(p)) files.push(p);
      }
    };
    walk(feature);
    // Guard against the check passing because it looked at nothing — this
    // project has shipped that bug once already.
    expect(files.length).toBeGreaterThanOrEqual(7);

    const banned = [
      /https?:\/\//,
      /\bfetch\s*\(/,
      /XMLHttpRequest/,
      /\bWebSocket\b/,
      /EventSource/,
      /sendBeacon/,
      // `url(` that is NOT a same-document fragment. `url(#symHatch)` points
      // at a `<pattern>` in the very same SVG and fetches nothing; `url(http…)`
      // or `url(/tiles/…)` is the thing this guard exists for. The rule was
      // `/\burl\(/` and it failed on the hatch the design fills a flagged
      // country with — a false positive that would have been "fixed" by
      // deleting the check.
      /\burl\((?!#)/,
      /@import/,
      /import\s*\(/,
      /new\s+URL\s*\(/,
    ];
    const offenders: string[] = [];
    for (const file of files) {
      const text = readFileSync(file, "utf8");
      for (const re of banned) {
        if (re.test(text)) offenders.push(`${file.slice(feature.length + 1)}: ${re}`);
      }
    }
    expect(offenders).toEqual([]);
  });
});
