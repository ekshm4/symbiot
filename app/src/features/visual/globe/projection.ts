// Orthographic projection and GENERATED globe geometry — globe behaviours 1,
// 3 and 10.
//
// Behaviour 10 and principle P1 (local-first) together make this file the
// reason the Globe is allowed to exist at all: the view must perform NO
// network request, so there is no map service, no tile server and no font
// fetch. The tech spec names d3-geo and a bundled `world-110m.json`; neither
// is available here (no new npm dependencies, and a Natural Earth file cannot
// be obtained without the network this view is forbidden to use), so the
// geometry is COMPUTED instead of loaded: the sphere, the graticule and the
// arcs are all generated from the numbers below. Nothing in this file reads a
// file, a URL or a global. If someone later swaps in Natural Earth outlines
// they must be bundled into the build, never fetched — the `no_network` test
// is what holds that line.
//
// The projection is the standard orthographic one (a sphere seen from
// infinitely far away), which needs no library: roughly fifteen lines of
// trigonometry. Getting the visibility test wrong would draw destinations on
// the far side of the Earth as though they were in front, which would put a
// flagged endpoint in the wrong hemisphere — a correctness bug, not a cosmetic
// one, so `visible` is computed and honoured everywhere.

/** A point to project. Degrees, as the GeoIP database reports them. */
export interface LatLon {
  lat: number;
  lon: number;
}

/** Where the globe sits in the SVG viewBox. */
export interface Viewport {
  cx: number;
  cy: number;
  /** Radius in viewBox units. */
  r: number;
}

/** Which part of the sphere faces the viewer. */
export interface Rotation {
  /** Longitude at the centre of the disc. */
  lon: number;
  /** Latitude at the centre of the disc. */
  lat: number;
}

export interface Projected {
  x: number;
  y: number;
  /** False when the point is on the hemisphere facing away from the viewer. */
  visible: boolean;
}

const RAD = Math.PI / 180;

/**
 * Project a lat/lon onto the disc. `visible` is the sign of the cosine of the
 * angular distance from the centre of the disc: zero at the limb, negative
 * behind it.
 */
export function orthographic(p: LatLon, vp: Viewport, rot: Rotation): Projected {
  const phi = p.lat * RAD;
  const lam = (p.lon - rot.lon) * RAD;
  const phi0 = rot.lat * RAD;
  const cosC =
    Math.sin(phi0) * Math.sin(phi) + Math.cos(phi0) * Math.cos(phi) * Math.cos(lam);
  return {
    x: vp.cx + vp.r * Math.cos(phi) * Math.sin(lam),
    y:
      vp.cy -
      vp.r * (Math.cos(phi0) * Math.sin(phi) - Math.sin(phi0) * Math.cos(phi) * Math.cos(lam)),
    visible: cosC >= 0,
  };
}

/** Round to a fixed number of decimals, so path strings are stable in tests. */
function f(n: number): string {
  return (Math.round(n * 100) / 100).toString();
}

/**
 * Meridians and parallels as SVG path strings, generated at `stepDeg`
 * intervals. This is the whole "basemap": a graticule reads as a globe without
 * any coastline data, which is exactly what a view that may not fetch anything
 * needs. Segments that cross the limb are broken, never drawn straight across
 * the disc.
 */
export function graticulePaths(vp: Viewport, rot: Rotation, stepDeg = 30): string[] {
  const paths: string[] = [];
  const sample = 4; // degrees between sampled points along each line

  const emit = (points: LatLon[]) => {
    let d = "";
    let pen = false;
    for (const p of points) {
      const q = orthographic(p, vp, rot);
      if (!q.visible) {
        pen = false;
        continue;
      }
      d += `${pen ? "L" : "M"}${f(q.x)} ${f(q.y)}`;
      pen = true;
    }
    if (d.includes("L")) paths.push(d);
  };

  for (let lon = -180; lon < 180; lon += stepDeg) {
    const points: LatLon[] = [];
    for (let lat = -90; lat <= 90; lat += sample) points.push({ lat, lon });
    emit(points);
  }
  for (let lat = -60; lat <= 60; lat += stepDeg) {
    const points: LatLon[] = [];
    for (let lon = -180; lon <= 180; lon += sample) points.push({ lat, lon });
    emit(points);
  }
  return paths;
}

/**
 * A quadratic arc from `from` to `to`, bowed away from the centre of the disc
 * so it reads as leaving the surface. Returns null when either end faces away
 * from the viewer: globe behaviour 3 draws an arc per destination, but an arc
 * to a point behind the Earth would be a lie about where that endpoint is.
 */
export function arcPath(
  from: LatLon,
  to: LatLon,
  vp: Viewport,
  rot: Rotation,
  lift = 0.3,
): string | null {
  const a = orthographic(from, vp, rot);
  const b = orthographic(to, vp, rot);
  if (!a.visible || !b.visible) return null;
  const mx = (a.x + b.x) / 2;
  const my = (a.y + b.y) / 2;
  // Push the control point radially outward from the globe's centre by a
  // fraction of the chord length, so long hops bow more than short ones.
  const dx = mx - vp.cx;
  const dy = my - vp.cy;
  const len = Math.hypot(dx, dy) || 1;
  const chord = Math.hypot(b.x - a.x, b.y - a.y);
  const push = chord * lift;
  return (
    `M${f(a.x)} ${f(a.y)}` +
    `Q${f(mx + (dx / len) * push)} ${f(my + (dy / len) * push)} ${f(b.x)} ${f(b.y)}`
  );
}

/**
 * Compass bearing in degrees from `from` to `to`, used to decide which arcs
 * are "nearby" for bundling (globe behaviour 7). A bearing is the right key
 * because bundling is about arcs that leave home in the same direction.
 */
export function bearingDeg(from: LatLon, to: LatLon): number {
  const phi1 = from.lat * RAD;
  const phi2 = to.lat * RAD;
  const dLon = (to.lon - from.lon) * RAD;
  const y = Math.sin(dLon) * Math.cos(phi2);
  const x =
    Math.cos(phi1) * Math.sin(phi2) - Math.sin(phi1) * Math.cos(phi2) * Math.cos(dLon);
  return (Math.atan2(y, x) / RAD + 360) % 360;
}
