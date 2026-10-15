// The Globe's MAP mode — the flat world the design shows beside the 3D one.
//
// Ported from `design/prototype.js` (`mapSvg`): graticule, land, a tint on
// every country this machine has talked to, the border mesh over the top, a
// flagged country outlined in `--hot`, then the arcs, the dots and home.
//
// `Globe.tsx` is the 3D mode and stays as it is — an orthographic sphere is
// what it already draws, and its behaviours (arc colour by verdict, the
// density ring under flood, reduced motion) are the same in both modes. This
// file is only the basemap and the marks laid on it.
//
// WHAT IT CANNOT DO, said on screen rather than hidden: without a GeoIP
// database a destination has no location, so it cannot be placed. The map
// still draws — the world, this machine, and anything that does have a
// position — and the panel says how many are missing and why. An address
// dropped at 0,0 would put every unplaceable destination in the Gulf of
// Guinea, which reads as traffic rather than as absence.

import { useMemo } from "react";
import type { DestinationRecord } from "../types";
import { COUNTRY_NAMES, MAP_H, MAP_W, arcPath, getWorld } from "./world";

export interface WorldMapProps {
  destinations: readonly DestinationRecord[];
  /** Where this machine is, when it is known. */
  home?: { lat: number; lon: number } | null;
  selectedId?: string | null;
  onSelect?: (id: string) => void;
}

interface Placed {
  d: DestinationRecord;
  at: { x: number; y: number };
}

export function WorldMap({ destinations, home, selectedId, onSelect }: WorldMapProps) {
  const world = useMemo(() => getWorld(), []);

  const placed = useMemo<Placed[]>(
    () =>
      destinations
        .filter((d) => d.geo !== null)
        .map((d) => ({
          d,
          at: world.project(d.geo!.lat, d.geo!.lon),
        })),
    [destinations, world],
  );

  // Which countries to tint, and which to outline. Keyed by Natural Earth's
  // own name, which is what the paths carry.
  const { contacted, flagged } = useMemo(() => {
    const c = new Set<string>();
    const f = new Set<string>();
    for (const d of destinations) {
      const name = d.geo?.country ? COUNTRY_NAMES[d.geo.country] ?? d.geo.country : null;
      if (!name) continue;
      c.add(name);
      if (d.verdict === "flagged") f.add(name);
    }
    return { contacted: c, flagged: f };
  }, [destinations]);

  const homeAt = home ? world.project(home.lat, home.lon) : null;

  return (
    <svg
      data-testid="world-map"
      viewBox={`0 0 ${MAP_W} ${MAP_H}`}
      role="img"
      aria-label={
        placed.length === 0
          ? "World map. No destination has a location, so none is placed."
          : `World map with ${placed.length} destinations placed.`
      }
      style={{ width: "100%", height: "auto", display: "block" }}
    >
      <defs>
        {/* The hatch the design fills a flagged country with. */}
        <pattern
          id="symHatch"
          width="5"
          height="5"
          patternUnits="userSpaceOnUse"
          patternTransform="rotate(45)"
        >
          <rect width="2" height="5" fill="var(--hot)" fillOpacity="0.6" />
        </pattern>
      </defs>

      <path d={world.graticule} fill="none" stroke="var(--graticule)" strokeWidth={1} />

      {world.countries.map((c, i) => (
        <path key={`l${i}`} d={c.d} fill="var(--land)" stroke="none" />
      ))}

      {/* A country this machine has talked to, tinted. */}
      {world.countries.map((c, i) =>
        contacted.has(c.name) ? (
          <path key={`t${i}`} d={c.d} fill="var(--brand-tint)" stroke="none" />
        ) : null,
      )}

      <path
        d={world.borders}
        fill="none"
        stroke="var(--map-border)"
        strokeWidth={0.75}
        vectorEffect="non-scaling-stroke"
        strokeLinejoin="round"
      />

      {/* A flagged country is outlined AND hatched: the outline reads at a
          glance, the hatch survives being one country among many. */}
      {world.countries.map((c, i) =>
        flagged.has(c.name) ? (
          <g key={`f${i}`}>
            <path d={c.d} fill="url(#symHatch)" stroke="none" />
            <path
              d={c.d}
              fill="none"
              stroke="var(--hot)"
              strokeWidth={1.5}
              vectorEffect="non-scaling-stroke"
              strokeLinejoin="round"
            />
          </g>
        ) : null,
      )}

      {/* Arcs from home to each placed destination. */}
      {homeAt
        ? placed.map(({ d, at }) => (
            <path
              key={`a${d.id}`}
              className={`gl-arc gl-v-${d.verdict}`}
              d={arcPath(homeAt, at)}
              fill="none"
              vectorEffect="non-scaling-stroke"
            />
          ))
        : null}

      {placed.map(({ d, at }) => (
        <circle
          key={`d${d.id}`}
          className={`gl-dot gl-v-${d.verdict}`}
          data-testid={`map-dot-${d.id}`}
          cx={at.x}
          cy={at.y}
          r={d.id === selectedId ? 6 : 4}
          onClick={onSelect ? () => onSelect(d.id) : undefined}
          style={{ cursor: onSelect ? "pointer" : undefined }}
        >
          <title>{d.domain ?? d.ip}</title>
        </circle>
      ))}

      {homeAt ? (
        <circle
          className="gl-home"
          data-testid="map-home"
          cx={homeAt.x}
          cy={homeAt.y}
          r={7}
        />
      ) : null}
    </svg>
  );
}
