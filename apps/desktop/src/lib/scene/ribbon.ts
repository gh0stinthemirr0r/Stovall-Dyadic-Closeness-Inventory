// The two folded metal ribbons, as pure geometry.
//
// This module has no renderer dependency. The WebGL scene and the motion-free
// still both build from it, so the two always show the same sculpture. The
// geometry depends only on the side (A or B) and the detail level. No answer,
// score or timing can reach it.

export type Side = -1 | 1;

/** One world unit is roughly one meter. The floor is y = 0. */
export const RIBBON = {
  width: 0.25,
  depth: 0.036,
  /** How far the wide face is turned out of the loop's plane, before the periodic roll. */
  lean: 0.62,
  /** Periodic roll amplitude in radians. */
  roll: 0.42,
  centerY: 1.3,
} as const;

export const CAMERA = {
  fov: 34,
  eye: [0, 1.44, 6.5] as const,
  target: [0, 1.3, 0] as const,
  near: 0.1,
  far: 40,
  /** Half extents the frame must contain at z = 0. */
  halfWidth: 1.9,
  minDistance: 5.4,
} as const;

type Vec = [number, number, number];

const TAU = Math.PI * 2;

/** The closed centerline. `s` is −1 for the left ribbon and +1 for the right. */
export function centerline(s: Side, t: number): Vec {
  return [
    s * (0.95 + 0.58 * Math.cos(t) + 0.09 * Math.sin(3 * t)),
    RIBBON.centerY + 1.04 * Math.sin(t),
    0.28 * Math.sin(2 * t) + s * 0.15 * Math.cos(t),
  ];
}

function derivative(s: Side, t: number): Vec {
  return [
    s * (-0.58 * Math.sin(t) + 0.27 * Math.cos(3 * t)),
    1.04 * Math.cos(t),
    0.56 * Math.cos(2 * t) - s * 0.15 * Math.sin(t),
  ];
}

const sub = (a: Vec, b: Vec): Vec => [a[0] - b[0], a[1] - b[1], a[2] - b[2]];
const dot = (a: Vec, b: Vec) => a[0] * b[0] + a[1] * b[1] + a[2] * b[2];
const cross = (a: Vec, b: Vec): Vec => [
  a[1] * b[2] - a[2] * b[1],
  a[2] * b[0] - a[0] * b[2],
  a[0] * b[1] - a[1] * b[0],
];
const scale = (a: Vec, k: number): Vec => [a[0] * k, a[1] * k, a[2] * k];
const add = (a: Vec, b: Vec): Vec => [a[0] + b[0], a[1] + b[1], a[2] + b[2]];
function normalize(a: Vec): Vec {
  const length = Math.hypot(a[0], a[1], a[2]) || 1;
  return [a[0] / length, a[1] / length, a[2] / length];
}

/** A ring of the sweep: position, tangent, width axis and depth axis. */
export interface Ring {
  p: Vec;
  t: Vec;
  w: Vec;
  d: Vec;
}

/**
 * Rings at equal arc-length intervals around the closed curve.
 *
 * Each frame is anchored to the loop's own radial direction, which closes on
 * itself exactly, then turned by a smooth periodic roll.
 */
export function buildRings(s: Side, count: number): Ring[] {
  const DENSE = 2048;
  const lengths = new Float64Array(DENSE + 1);
  let previous = centerline(s, 0);
  let centroid: Vec = [0, 0, 0];
  for (let i = 1; i <= DENSE; i += 1) {
    const point = centerline(s, (i / DENSE) * TAU);
    const step = sub(point, previous);
    lengths[i] = lengths[i - 1]! + Math.hypot(step[0], step[1], step[2]);
    centroid = add(centroid, point);
    previous = point;
  }
  centroid = scale(centroid, 1 / DENSE);
  const total = lengths[DENSE]!;

  const rings: Ring[] = [];
  let cursor = 0;
  for (let i = 0; i < count; i += 1) {
    const wanted = (i / count) * total;
    while (cursor < DENSE - 1 && lengths[cursor + 1]! < wanted) cursor += 1;
    const span = lengths[cursor + 1]! - lengths[cursor]! || 1;
    const t = ((cursor + (wanted - lengths[cursor]!) / span) / DENSE) * TAU;

    const p = centerline(s, t);
    const tangent = normalize(derivative(s, t));
    const outward = sub(p, centroid);
    const radial = normalize(sub(outward, scale(tangent, dot(outward, tangent))));
    // Toward the viewer for both ribbons, so the pair reads as mirror images.
    const front = scale(cross(tangent, radial), -s);
    const angle = RIBBON.lean + RIBBON.roll * Math.sin(2 * t + s * 0.4);
    const w = normalize(add(scale(radial, Math.cos(angle)), scale(front, Math.sin(angle))));
    const d = normalize(add(scale(radial, -Math.sin(angle)), scale(front, Math.cos(angle))));
    rings.push({ p, t: tangent, w, d });
  }
  return rings;
}

/** A point of the rounded-rectangle profile in (width, depth) coordinates, with its normal. */
export interface ProfilePoint {
  x: number;
  y: number;
  nx: number;
  ny: number;
  /** Position around the perimeter, 0 to 1. */
  v: number;
}

/** A stadium cross-section, counter-clockwise, with `2 × (face + cap)` points. */
export function buildProfile(face: number, cap: number): ProfilePoint[] {
  const r = RIBBON.depth / 2;
  const a = RIBBON.width / 2 - r;
  const points: Omit<ProfilePoint, 'v'>[] = [];
  const capPoints = (center: number, start: number) => {
    for (let k = 0; k < cap; k += 1) {
      const phi = start + (Math.PI * (k + 0.5)) / cap;
      points.push({ x: center + r * Math.cos(phi), y: r * Math.sin(phi), nx: Math.cos(phi), ny: Math.sin(phi) });
    }
  };
  const facePoints = (from: number, to: number, y: number) => {
    for (let k = 0; k < face; k += 1) {
      const f = face === 1 ? 0.5 : k / (face - 1);
      points.push({ x: from + (to - from) * f, y, nx: 0, ny: Math.sign(y) });
    }
  };
  capPoints(a, -Math.PI / 2);
  facePoints(a, -a, r);
  capPoints(-a, Math.PI / 2);
  facePoints(-a, a, -r);

  let travelled = 0;
  const distances = points.map((point, index) => {
    if (index > 0) {
      const before = points[index - 1]!;
      travelled += Math.hypot(point.x - before.x, point.y - before.y);
    }
    return travelled;
  });
  const first = points[0]!;
  const last = points[points.length - 1]!;
  const perimeter = travelled + Math.hypot(first.x - last.x, first.y - last.y);
  return points.map((point, index) => ({ ...point, v: distances[index]! / perimeter }));
}

export interface RibbonMesh {
  positions: Float32Array;
  normals: Float32Array;
  uvs: Float32Array;
  indices: Uint32Array;
  triangles: number;
}

/**
 * Sweeps the profile along the rings into an indexed mesh.
 *
 * The closing ring and the closing profile point are duplicated for the UV
 * seam and reuse the first normals, so the seam is invisible.
 */
export function buildRibbonMesh(s: Side, ringCount: number, face: number, cap: number): RibbonMesh {
  const rings = buildRings(s, ringCount);
  const profile = buildProfile(face, cap);
  const around = profile.length;
  const columns = around + 1;
  const rows = ringCount + 1;
  const positions = new Float32Array(rows * columns * 3);
  const normals = new Float32Array(rows * columns * 3);
  const uvs = new Float32Array(rows * columns * 2);

  for (let i = 0; i < rows; i += 1) {
    const ring = rings[i % ringCount]!;
    for (let j = 0; j < columns; j += 1) {
      const point = profile[j % around]!;
      const offset = (i * columns + j) * 3;
      for (let axis = 0; axis < 3; axis += 1) {
        positions[offset + axis] = ring.p[axis]! + ring.w[axis]! * point.x + ring.d[axis]! * point.y;
        normals[offset + axis] = ring.w[axis]! * point.nx + ring.d[axis]! * point.ny;
      }
      const uv = (i * columns + j) * 2;
      uvs[uv] = i / ringCount;
      uvs[uv + 1] = j === around ? 1 : point.v;
    }
  }

  // Decide the winding from one triangle so the faces point the way the
  // analytic normals do, whichever way the curve is traversed.
  const at = (index: number): Vec => [positions[index * 3]!, positions[index * 3 + 1]!, positions[index * 3 + 2]!];
  const geometric = cross(sub(at(columns), at(0)), sub(at(1), at(0)));
  const analytic: Vec = [normals[0]!, normals[1]!, normals[2]!];
  const flip = dot(geometric, analytic) < 0;

  const indices = new Uint32Array(ringCount * around * 6);
  let cursor = 0;
  for (let i = 0; i < ringCount; i += 1) {
    for (let j = 0; j < around; j += 1) {
      const a = i * columns + j;
      const b = a + columns;
      const c = b + 1;
      const e = a + 1;
      if (flip) {
        indices.set([a, e, b, b, e, c], cursor);
      } else {
        indices.set([a, b, e, b, c, e], cursor);
      }
      cursor += 6;
    }
  }
  return { positions, normals, uvs, indices, triangles: indices.length / 3 };
}

/** Camera distance that keeps both sculptures inside a frame of the given aspect. */
export function fitDistance(aspect: number): number {
  const half = Math.tan(((CAMERA.fov / 2) * Math.PI) / 180);
  return Math.max(CAMERA.minDistance, CAMERA.halfWidth / (half * Math.max(aspect, 0.2)));
}
