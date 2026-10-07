// `01-frontend/09-visual-views/globe`, behaviours 1-10.
//
// LIVE TRAFFIC — GEOLOCATED BY IP / DNS. The home ring, an arc to every public
// destination this session coloured by Symbiot's verdict, counters, the local
// network group, the flood fallback and the no-GeoIP state.
//
// WHY INLINE SVG RATHER THAN CANVAS. The tech spec allows either. SVG was
// chosen for three reasons that each cost something to get wrong:
//   - every mark can carry its verdict as a CLASS bound to a design token, so
//     the tokens-only lint still has teeth here (a canvas needs resolved
//     colour strings, which means either literals or reading computed styles
//     at runtime, and the first breaks theming while the second breaks in
//     tests);
//   - behaviours 4 and 9 are then pure CSS, so ui/tokens.css's existing
//     reduced-motion switch governs the Globe with no extra code; and
//   - behaviour 6's click targets are real focusable nodes, so keyboard-only
//     selection works without hit-testing pixels.
//
// WHY THERE IS NO DATA FETCHING IN HERE. Like StatusBar, this view takes its
// data as props. The Agent channels it is specified against
// (`events.subscribe (network)`, `geo.status`, `destinations.list`) are not in
// the testkit yet, and a component that called them would have to be tested
// against a fake that invents results — which is how a screen learns to depend
// on something that was never built. The parent wires the real channels in.
//
// P1 / behaviour 10: this file performs NO network request. It imports no URL,
// builds none, and touches no fetching API. All geometry comes from
// `projection.ts`, which computes it. The `no_network` test enforces that.
//
// P5: domains, programs and cities are OBSERVED DATA. They are passed as JSX
// children and `aria-label` strings only — never as HTML, never evaluated.
// There is no `dangerouslySetInnerHTML` in this feature, and the panels test
// asserts a hostile hostname renders as text.

import { useMemo, type KeyboardEvent } from "react";
import { Pill } from "../../../ui/components";
import {
  VERDICT_LABEL,
  type DestinationRecord,
  type GeoStatus,
  type Verdict,
} from "../types";
import {
  arcMarks,
  bundleArcs,
  counters,
  countersText,
  localGroup,
  shouldBundle,
  unplaced,
  type ArcMark,
} from "./arcs";
import { arcPath, graticulePaths, orthographic, type Rotation, type Viewport } from "./projection";
import "./globe.css";

/** behaviour 1's promise, in the plain-language layer's exact words. */
export const LOCAL_GEOIP_NOTE =
  "geoip is computed locally, no lookup leaves the machine";
/** behaviour 8's banner, verbatim. */
export const GEO_MISSING_BANNER =
  "Add a GeoIP database in Settings to see locations";
/** The no-traffic state's line, from the plain-language layer. */
export const WAITING_LINE = "Waiting for the first connection…";

const VP: Viewport = { cx: 200, cy: 200, r: 150 };

export interface GlobeProps {
  destinations: readonly DestinationRecord[];
  geo: GeoStatus;
  /** behaviour 6: the currently selected destination, shared with globe-panels. */
  selectedId?: string | null;
  /** behaviour 6: clicking a dot or an arc selects that destination. */
  onSelect?: (id: string) => void;
}

function verdictClass(v: Verdict): string {
  return `gl-v-${v}`;
}

/** behaviour 4's class per phase. The animation itself lives in globe.css. */
function arcClass(m: ArcMark): string {
  const phase =
    m.phase === "appearing" ? "gl-arc-flow" : m.phase === "closing" ? "gl-arc-out" : "";
  return ["gl-arc", verdictClass(m.dest.verdict), phase].filter(Boolean).join(" ");
}

function arcAnim(m: ArcMark): "flow" | "fade-out" | "none" {
  if (m.phase === "appearing") return "flow";
  if (m.phase === "closing") return "fade-out";
  return "none";
}

/** A short, human label for a mark; also its accessible name. */
function markLabel(d: DestinationRecord): string {
  const where = d.geo ? `${d.geo.city} ${d.geo.country}` : "unknown location";
  return `${d.domain ?? d.ip} · ${VERDICT_LABEL[d.verdict]} · ${where}`;
}

export function Globe({ destinations, geo, selectedId, onSelect }: GlobeProps) {
  const home = geo.home;
  // The disc is turned so home faces the viewer; without that, a European home
  // point can sit behind the limb and behaviour 1's ring would not be drawn.
  const rot: Rotation = useMemo(
    () => (home ? { lon: home.lon, lat: home.lat / 2 } : { lon: 0, lat: 20 }),
    [home],
  );

  const graticule = useMemo(() => graticulePaths(VP, rot), [rot]);
  const marks = useMemo(() => arcMarks(destinations, geo), [destinations, geo]);
  const local = useMemo(() => localGroup(destinations), [destinations]);
  const notPlaced = useMemo(() => unplaced(destinations, geo), [destinations, geo]);
  const strip = useMemo(() => countersText(counters(destinations)), [destinations]);

  const flooded = shouldBundle(marks.length);
  const bundles = useMemo(
    () => (flooded && home ? bundleArcs(marks, home) : []),
    [flooded, home, marks],
  );

  const homeAt = home ? orthographic(home, VP, rot) : null;

  const select = (id: string) => () => onSelect?.(id);
  // Keyboard equivalent of the click, so behaviour 6 works without a mouse.
  const selectOnKey = (id: string) => (e: KeyboardEvent) => {
    if (e.key === "Enter" || e.key === " ") {
      e.preventDefault();
      onSelect?.(id);
    }
  };

  return (
    <section
      data-testid="globe"
      style={{ display: "grid", gap: "var(--sp-3)", padding: "var(--sp-4)" }}
    >
      <header style={{ display: "grid", gap: "var(--sp-2)" }}>
        <h2 className="t-label" style={{ color: "var(--ink)", margin: 0 }}>
          LIVE TRAFFIC — GEOLOCATED BY IP / DNS
        </h2>
        {/* behaviour 2: the counters strip, above the globe. */}
        <div
          className="t-meta"
          data-testid="globe-counters"
          style={{ color: "var(--mut)" }}
        >
          {strip}
        </div>
        {/* behaviour 1: the promise that geolocation is local. */}
        <div
          className="t-meta"
          data-testid="globe-local-note"
          style={{ color: "var(--dim)" }}
        >
          {LOCAL_GEOIP_NOTE}
        </div>
        {/* behaviour 8: no GeoIP database. The panels keep working. */}
        {geo.databasePresent ? null : (
          <div
            role="status"
            className="t-body"
            data-testid="geo-banner"
            style={{
              color: "var(--warn)",
              background: "var(--warn-bg)",
              border: "1px solid var(--ln)",
              borderRadius: "var(--r-md)",
              padding: "var(--sp-2) var(--sp-3)",
            }}
          >
            {GEO_MISSING_BANNER}
          </div>
        )}
      </header>

      <svg
        data-testid="globe-svg"
        viewBox="0 0 400 400"
        role="img"
        aria-label="Live traffic globe"
        style={{ width: "100%", maxWidth: 400, height: "auto" }}
      >
        {/* The sphere and graticule ARE the basemap, generated in
            projection.ts. Nothing here is loaded from anywhere. */}
        <circle className="gl-sphere" cx={VP.cx} cy={VP.cy} r={VP.r} />
        <g data-testid="graticule">
          {graticule.map((d, i) => (
            <path className="gl-graticule" d={d} key={i} />
          ))}
        </g>

        {/* behaviour 7: the density ring replaces single arcs under flood. */}
        {flooded && homeAt ? (
          <circle
            className="gl-density"
            data-testid="density-ring"
            data-arcs={marks.length}
            cx={homeAt.x}
            cy={homeAt.y}
            r={34}
          />
        ) : null}

        {/* behaviour 7: one bundled line per direction while flooded. */}
        {flooded && home
          ? bundles.map((b) => {
              const d = arcPath(home, b.at, VP, rot);
              if (!d) return null;
              return (
                <path
                  key={`bundle-${b.sector}`}
                  data-testid="bundle"
                  data-count={b.count}
                  data-verdict={b.verdict}
                  className={`gl-bundle ${verdictClass(b.verdict)}`}
                  d={d}
                />
              );
            })
          : null}

        {/* behaviours 3, 4 and 6: one arc and one dot per public destination. */}
        {!flooded && home
          ? marks.map((m) => {
              const d = arcPath(home, m.at, VP, rot);
              if (!d) return null;
              return (
                <g
                  key={`arc-${m.dest.id}`}
                  role="button"
                  tabIndex={0}
                  aria-label={markLabel(m.dest)}
                  aria-pressed={selectedId === m.dest.id}
                  onClick={select(m.dest.id)}
                  onKeyDown={selectOnKey(m.dest.id)}
                >
                  {/* A thin arc is hard to hit; the fat transparent twin is the
                      pointer target so behaviour 6 is usable at 1.5 px. */}
                  <path className="gl-hit" d={d} />
                  <path
                    data-testid="arc"
                    data-dest={m.dest.id}
                    data-verdict={m.dest.verdict}
                    data-anim={arcAnim(m)}
                    data-phase={m.phase}
                    className={arcClass(m)}
                    d={d}
                  />
                </g>
              );
            })
          : null}

        {/* Dots stay even under flood: behaviour 7 replaces single ARCS, and a
            dot per destination is still legible at 500 endpoints while 500
            arcs are not. Hiding the dots would lose the locations entirely. */}
        {marks.map((m) => {
              const p = orthographic(m.at, VP, rot);
              if (!p.visible) return null;
              return (
                <g
                  key={`dot-${m.dest.id}`}
                  role="button"
                  tabIndex={0}
                  aria-label={markLabel(m.dest)}
                  aria-pressed={selectedId === m.dest.id}
                  onClick={select(m.dest.id)}
                  onKeyDown={selectOnKey(m.dest.id)}
                >
                  <circle
                    data-testid="dot"
                    data-dest={m.dest.id}
                    data-verdict={m.dest.verdict}
                    // behaviour 4: a connection new today fades in; one already
                    // seen today does not, it gets the tick below instead.
                    data-anim={m.seenBefore ? "none" : "fade-in"}
                    className={[
                      "gl-dot",
                      verdictClass(m.dest.verdict),
                      m.seenBefore ? "" : "gl-dot-in",
                    ]
                      .filter(Boolean)
                      .join(" ")}
                    cx={p.x}
                    cy={p.y}
                    r={selectedId === m.dest.id ? 6 : 4}
                  />
                  {/* behaviour 4's "seen before" tick: a small mark that says
                      this destination is routine, shown INSTEAD of the fade. */}
                  {m.seenBefore ? (
                    <path
                      data-testid="seen-tick"
                      data-dest={m.dest.id}
                      className={`gl-arc ${verdictClass(m.dest.verdict)}`}
                      d={`M${p.x - 5} ${p.y - 7}L${p.x + 5} ${p.y - 7}`}
                    />
                  ) : null}
                </g>
              );
            })}

        {/* behaviour 1: home is a PULSING RING, not a dot — hence fill:none and
            two concentric strokes rather than a filled circle. */}
        {homeAt && homeAt.visible ? (
          <g data-testid="home" aria-label={`home ${home?.city ?? ""}`}>
            <circle
              className="gl-home"
              data-testid="home-ring"
              cx={homeAt.x}
              cy={homeAt.y}
              r={11}
            />
            <circle className="gl-home" cx={homeAt.x} cy={homeAt.y} r={6} />
          </g>
        ) : null}
      </svg>

      <footer
        style={{
          display: "flex",
          flexWrap: "wrap",
          alignItems: "center",
          gap: "var(--sp-2)",
        }}
      >
        {/* behaviour 5: private destinations are grouped, not drawn. */}
        {local.length > 0 ? (
          <span data-testid="local-group">
            <Pill tone="neutral">local network · {local.length}</Pill>
          </span>
        ) : null}
        {/* behaviour 8: unplaced destinations are still counted, because the
            panels can still show them by IP and ASN. */}
        {notPlaced.length > 0 ? (
          <span data-testid="unplaced-group">
            <Pill tone="info">not located · {notPlaced.length}</Pill>
          </span>
        ) : null}
        {destinations.length === 0 ? (
          <span className="t-body" data-testid="globe-empty" style={{ color: "var(--mut)" }}>
            {WAITING_LINE}
          </span>
        ) : null}
      </footer>
    </section>
  );
}
