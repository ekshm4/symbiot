// The world the Globe draws on.
//
// Ported from `design/prototype.js` (`bindMap`, `PM`, `mapSvg`): an Equal
// Earth projection of the Natural Earth 110m countries, with a 30° graticule,
// the country mesh for borders, and one path per country so a country this
// machine has talked to can be tinted and a flagged one outlined.
//
// The atlas is BUNDLED, not fetched. The prototype loads
// `vendor/countries-110m.json` over HTTP and d3 + topojson from a CDN, which
// cannot work here: the App ships offline inside Tauri and P1 says nothing
// leaves the machine — including a request for a map. `world-atlas`'s 110m
// file is 108 KB and goes in the bundle; `d3-geo` and `topojson-client` are
// ISC and ~290 KB together.
//
// Antarctica and the French Southern Territories are dropped, as the
// prototype drops them: they are a third of the ink and no machine has ever
// talked to them.

import { geoEqualEarth, geoGraticule, geoPath, type GeoProjection } from "d3-geo";
import { feature, mesh } from "topojson-client";
import type { Topology, GeometryCollection } from "topojson-specification";
import atlas from "world-atlas/countries-110m.json";

/** The viewBox the projection is fitted to — the prototype's own numbers. */
export const MAP_W = 1000;
export const MAP_H = 430;

const DROPPED = new Set(["Antarctica", "Fr. S. Antarctic Lands"]);

export interface CountryPath {
  /** Natural Earth's own name, which is what the country lookup keys on. */
  name: string;
  d: string;
}

export interface World {
  /** One path per country, for the land fill and the per-country tints. */
  countries: readonly CountryPath[];
  /** Every border as one path, drawn over the fill. */
  borders: string;
  /** The 30° graticule. */
  graticule: string;
  /** Project a lat/lon to viewBox coordinates. */
  project: (lat: number, lon: number) => { x: number; y: number };
}

let cached: World | null = null;

/**
 * Build the world once.
 *
 * Memoised because projecting 177 countries is ~20 ms and the Globe
 * re-renders on every poll — doing it per render would make the map the
 * slowest thing on the screen for no change in what it shows.
 */
export function getWorld(): World {
  if (cached) return cached;

  const topo = atlas as unknown as Topology<{ countries: GeometryCollection }>;
  const fc = feature(topo, topo.objects.countries) as unknown as {
    features: { properties?: { name?: string } }[];
  };
  const features = fc.features.filter(
    (f) => !DROPPED.has(f.properties?.name ?? ""),
  );

  const projection: GeoProjection = geoEqualEarth().fitSize(
    [MAP_W, MAP_H],
    { type: "FeatureCollection", features } as never,
  );
  const path = geoPath(projection);

  cached = {
    countries: features.map((f) => ({
      name: f.properties?.name ?? "",
      d: path(f as never) ?? "",
    })),
    borders: path(mesh(topo, topo.objects.countries, (a, b) => a !== b) as never) ?? "",
    graticule:
      path(
        geoGraticule()
          .step([30, 30])
          // The prototype's extent: no graticule below 60°S or above 85°N,
          // where Equal Earth stretches it into noise.
          .extent([[-180, -60], [180, 85]])() as never,
      ) ?? "",
    project: (lat, lon) => {
      const p = projection([lon, lat]);
      return p ? { x: p[0], y: p[1] } : { x: 0, y: 0 };
    },
  };
  return cached;
}

/**
 * A great-circle-ish arc between two points, as the prototype draws it: a
 * quadratic curve bowed perpendicular to the line.
 *
 * Not an actual great circle. On an Equal Earth map a true geodesic bends the
 * wrong way near the edges and crosses the antimeridian as a line straight
 * across the whole map, which reads as a connection to everywhere. The bow is
 * what a reader understands as "from here to there".
 */
export function arcPath(
  from: { x: number; y: number },
  to: { x: number; y: number },
  bow = 0.22,
): string {
  const mx = (from.x + to.x) / 2;
  const my = (from.y + to.y) / 2;
  const dx = to.x - from.x;
  const dy = to.y - from.y;
  // Perpendicular, scaled by the distance, so a short hop bows a little and a
  // long one bows a lot — the alternative is a fixed offset that looks like a
  // mistake at both ends of the range.
  const cx = mx - dy * bow;
  const cy = my + dx * bow;
  return `M${from.x} ${from.y}Q${cx} ${cy} ${to.x} ${to.y}`;
}

/**
 * ISO-3166 alpha-2 → the name Natural Earth uses.
 *
 * Only the entries a destination can realistically resolve to; an unknown
 * code tints nothing rather than guessing a neighbour. The prototype carries
 * the same table as `CNAME`.
 */
export const COUNTRY_NAMES: Readonly<Record<string, string>> = {
  AE: "United Arab Emirates", AR: "Argentina", AT: "Austria", AU: "Australia",
  BE: "Belgium", BG: "Bulgaria", BR: "Brazil", CA: "Canada", CH: "Switzerland",
  CL: "Chile", CN: "China", CO: "Colombia", CZ: "Czechia", DE: "Germany",
  DK: "Denmark", EE: "Estonia", EG: "Egypt", ES: "Spain", FI: "Finland",
  FR: "France", GB: "United Kingdom", GR: "Greece", HK: "Hong Kong",
  HU: "Hungary", ID: "Indonesia", IE: "Ireland", IL: "Israel", IN: "India",
  IR: "Iran", IS: "Iceland", IT: "Italy", JP: "Japan", KE: "Kenya",
  KR: "South Korea", LT: "Lithuania", LU: "Luxembourg", LV: "Latvia",
  MA: "Morocco", MD: "Moldova", MX: "Mexico", MY: "Malaysia", NG: "Nigeria",
  NL: "Netherlands", NO: "Norway", NZ: "New Zealand", PH: "Philippines",
  PK: "Pakistan", PL: "Poland", PT: "Portugal", RO: "Romania", RS: "Serbia",
  RU: "Russia", RW: "Rwanda", SA: "Saudi Arabia", SE: "Sweden",
  SG: "Singapore", SK: "Slovakia", TH: "Thailand", TR: "Turkey", TW: "Taiwan",
  UA: "Ukraine", US: "United States of America", VN: "Vietnam",
  ZA: "South Africa",
};
