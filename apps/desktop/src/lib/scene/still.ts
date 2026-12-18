// Still mode. A local 2D drawing of the same two ribbons: no WebGL, no
// continuous frames, nothing to load. It also fills the artwork rectangle
// until the first 3D frame is ready.

import { buildRings, CAMERA, fitDistance, RIBBON, type Ring, type Side } from './ribbon';

type Vec = [number, number, number];
type Rgb = [number, number, number];

const TEAL: Rgb = [98, 214, 199];
const COPPER: Rgb = [242, 163, 120];
const RINGS = 220;
const STRIPS = 6;

interface Quad {
  depth: number;
  path: [number, number][];
  color: string;
}

const dot = (a: Vec, b: Vec) => a[0] * b[0] + a[1] * b[1] + a[2] * b[2];
const sub = (a: Vec, b: Vec): Vec => [a[0] - b[0], a[1] - b[1], a[2] - b[2]];
function normalize(a: Vec): Vec {
  const length = Math.hypot(a[0], a[1], a[2]) || 1;
  return [a[0] / length, a[1] / length, a[2] / length];
}
const cross = (a: Vec, b: Vec): Vec => [
  a[1] * b[2] - a[2] * b[1],
  a[2] * b[0] - a[0] * b[2],
  a[0] * b[1] - a[1] * b[0],
];

let cache: { rings: Record<string, Ring[]> } | null = null;

function ringsFor(side: Side): Ring[] {
  cache ??= { rings: {} };
  return (cache.rings[side] ??= buildRings(side, RINGS));
}

/** Draws the still into a canvas sized in CSS pixels. Safe to call again on resize. */
export function drawStill(canvas: HTMLCanvasElement, width: number, height: number, pixelRatio: number): void {
  const context = canvas.getContext('2d');
  if (!context || width < 2 || height < 2) return;
  const ratio = Math.min(Math.max(pixelRatio, 1), 2);
  canvas.width = Math.round(width * ratio);
  canvas.height = Math.round(height * ratio);
  context.setTransform(ratio, 0, 0, ratio, 0, 0);
  context.clearRect(0, 0, width, height);

  const distance = fitDistance(width / height);
  const eye: Vec = [CAMERA.eye[0], CAMERA.eye[1], distance];
  const forward = normalize(sub([...CAMERA.target], eye));
  const right = normalize(cross(forward, [0, 1, 0]));
  const up = cross(right, forward);
  const focal = height / 2 / Math.tan(((CAMERA.fov / 2) * Math.PI) / 180);

  const project = (p: Vec): [number, number, number] => {
    const rel = sub(p, eye);
    const z = dot(rel, forward);
    return [width / 2 + (dot(rel, right) / z) * focal, height / 2 - (dot(rel, up) / z) * focal, z];
  };

  // Two equal pools of reflected light on the floor.
  for (const [side, tint] of [
    [-1, TEAL],
    [1, COPPER],
  ] as [Side, Rgb][]) {
    const [x, y, z] = project([side * 0.95, 0, 0.05]);
    const rx = (1.35 / z) * focal;
    const ry = rx * 0.24;
    context.save();
    context.translate(x, y);
    context.scale(1, ry / rx);
    const glow = context.createRadialGradient(0, 0, 0, 0, 0, rx);
    glow.addColorStop(0, `rgba(${tint.join(',')},0.2)`);
    glow.addColorStop(0.55, `rgba(${tint.join(',')},0.07)`);
    glow.addColorStop(1, `rgba(${tint.join(',')},0)`);
    context.fillStyle = glow;
    context.beginPath();
    context.arc(0, 0, rx, 0, Math.PI * 2);
    context.fill();
    context.restore();
  }

  const light = normalize([-0.42, 0.78, 0.6]);
  const quads: Quad[] = [];
  const halfWidth = RIBBON.width / 2;
  const halfDepth = RIBBON.depth / 2;

  for (const [side, base] of [
    [-1, TEAL],
    [1, COPPER],
  ] as [Side, Rgb][]) {
    const rings = ringsFor(side);
    const corner = (ring: Ring, x: number, y: number): Vec => [
      ring.p[0] + ring.w[0] * x + ring.d[0] * y,
      ring.p[1] + ring.w[1] * x + ring.d[1] * y,
      ring.p[2] + ring.w[2] * x + ring.d[2] * y,
    ];

    for (let i = 0; i < RINGS; i += 1) {
      const a = rings[i]!;
      const b = rings[(i + 1) % RINGS]!;
      const center: Vec = [(a.p[0] + b.p[0]) / 2, (a.p[1] + b.p[1]) / 2, (a.p[2] + b.p[2]) / 2];
      const view = normalize(sub(eye, center));

      const shade = (normal: Vec, groove: number): string | null => {
        const facing = dot(normal, view);
        if (facing <= 0) return null;
        const half = normalize([light[0] + view[0], light[1] + view[1], light[2] + view[2]]);
        const diffuse = Math.max(0, dot(normal, light));
        const gloss = Math.max(0, dot(normal, half)) ** 34;
        const rim = (1 - facing) ** 3;
        const body = (0.17 + 0.6 * diffuse) * groove;
        const channel = (value: number) =>
          Math.round(Math.min(255, value * body + 255 * 0.5 * gloss + value * 0.42 * rim));
        return `rgb(${channel(base[0])},${channel(base[1])},${channel(base[2])})`;
      };

      const push = (corners: Vec[], color: string | null) => {
        if (!color) return;
        const projected = corners.map(project);
        quads.push({
          depth: projected.reduce((sum, point) => sum + point[2], 0) / projected.length,
          path: projected.map((point) => [point[0], point[1]]),
          color,
        });
      };

      // The two wide faces, split into strips. The teal ribbon carries a fine
      // longitudinal groove and the copper one a subtle crossgrain.
      for (const sign of [1, -1]) {
        const normal: Vec = [
          ((a.d[0] + b.d[0]) / 2) * sign,
          ((a.d[1] + b.d[1]) / 2) * sign,
          ((a.d[2] + b.d[2]) / 2) * sign,
        ];
        for (let k = 0; k < STRIPS; k += 1) {
          const x0 = -halfWidth + (RIBBON.width * k) / STRIPS;
          const x1 = x0 + RIBBON.width / STRIPS;
          const groove = side === -1 ? 1 + (k % 2 === 0 ? 0.09 : -0.07) : 1 + 0.035 * Math.sin(i * 2.4);
          push(
            [corner(a, x0, halfDepth * sign), corner(a, x1, halfDepth * sign), corner(b, x1, halfDepth * sign), corner(b, x0, halfDepth * sign)],
            shade(normalize(normal), groove),
          );
        }
      }
      // The two thin edges, which catch the narrow highlight.
      for (const sign of [1, -1]) {
        const normal: Vec = [
          ((a.w[0] + b.w[0]) / 2) * sign,
          ((a.w[1] + b.w[1]) / 2) * sign,
          ((a.w[2] + b.w[2]) / 2) * sign,
        ];
        push(
          [corner(a, halfWidth * sign, halfDepth), corner(a, halfWidth * sign, -halfDepth), corner(b, halfWidth * sign, -halfDepth), corner(b, halfWidth * sign, halfDepth)],
          shade(normalize(normal), 1.35),
        );
      }
    }
  }

  quads.sort((p, q) => q.depth - p.depth);
  context.lineJoin = 'round';
  context.lineWidth = 0.7;
  for (const quad of quads) {
    context.beginPath();
    quad.path.forEach(([x, y], index) => (index === 0 ? context.moveTo(x, y) : context.lineTo(x, y)));
    context.closePath();
    context.fillStyle = quad.color;
    context.strokeStyle = quad.color;
    context.fill();
    context.stroke();
  }
}
