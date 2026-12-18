// The sculpture is a pure function of its side and detail level. These checks
// guard the properties the artwork depends on.

import { describe, expect, it } from 'vitest';

import { buildProfile, buildRibbonMesh, buildRings, centerline, fitDistance, RIBBON } from '../src/lib/scene/ribbon';

const TAU = Math.PI * 2;

describe('ribbon geometry', () => {
  it('is deterministic', () => {
    const first = buildRibbonMesh(-1, 128, 2, 2);
    const second = buildRibbonMesh(-1, 128, 2, 2);
    expect(Array.from(first.positions)).toEqual(Array.from(second.positions));
    expect(Array.from(first.indices)).toEqual(Array.from(second.indices));
  });

  it('closes on itself', () => {
    for (const side of [-1, 1] as const) {
      const start = centerline(side, 0);
      const end = centerline(side, TAU);
      start.forEach((value, axis) => expect(end[axis]).toBeCloseTo(value, 10));

      const mesh = buildRibbonMesh(side, 128, 2, 2);
      const columns = buildProfile(2, 2).length + 1;
      const last = 128 * columns * 3;
      for (let k = 0; k < columns * 3; k += 1) {
        expect(mesh.positions[last + k]).toBeCloseTo(mesh.positions[k]!, 6);
        expect(mesh.normals[last + k]).toBeCloseTo(mesh.normals[k]!, 6);
      }
    }
  });

  it('keeps unit, mutually perpendicular frames', () => {
    for (const ring of buildRings(1, 64)) {
      const dot = (a: number[], b: number[]) => a[0]! * b[0]! + a[1]! * b[1]! + a[2]! * b[2]!;
      expect(Math.hypot(...ring.w)).toBeCloseTo(1, 6);
      expect(Math.hypot(...ring.d)).toBeCloseTo(1, 6);
      expect(dot(ring.w, ring.t)).toBeCloseTo(0, 6);
      expect(dot(ring.d, ring.t)).toBeCloseTo(0, 6);
      expect(dot(ring.w, ring.d)).toBeCloseTo(0, 6);
    }
  });

  it('keeps the two ribbons clear of each other', () => {
    let closest = Infinity;
    for (let i = 0; i < 720; i += 1) {
      const t = (i / 720) * TAU;
      closest = Math.min(closest, centerline(1, t)[0] - centerline(-1, t)[0]);
    }
    // The centerlines stay at least 0.56 apart along x, so the gap survives the full band width.
    expect(closest).toBeGreaterThan(0.56);
    expect(closest - RIBBON.width).toBeGreaterThan(0.3);
  });

  it('gives both ribbons the same height and the same share of the frame', () => {
    const extent = (side: -1 | 1) => {
      const mesh = buildRibbonMesh(side, 128, 2, 2);
      let [minY, maxY, minX, maxX] = [Infinity, -Infinity, Infinity, -Infinity];
      for (let i = 0; i < mesh.positions.length; i += 3) {
        minX = Math.min(minX, mesh.positions[i]!);
        maxX = Math.max(maxX, mesh.positions[i]!);
        minY = Math.min(minY, mesh.positions[i + 1]!);
        maxY = Math.max(maxY, mesh.positions[i + 1]!);
      }
      return { height: maxY - minY, width: maxX - minX, floor: minY };
    };
    const [left, right] = [extent(-1), extent(1)];
    expect(left.height).toBeCloseTo(right.height, 1);
    expect(left.width).toBeCloseTo(right.width, 1);
    expect(left.floor).toBeGreaterThan(0);
    expect(right.floor).toBeGreaterThan(0);
  });

  it('stays inside the triangle budgets', () => {
    const standard = buildRibbonMesh(1, 128, 2, 2).triangles * 2;
    const enhanced = buildRibbonMesh(1, 256, 3, 3).triangles * 2;
    expect(standard).toBeLessThan(60_000);
    expect(enhanced).toBeLessThan(150_000);
  });

  it('moves the camera back for a narrow frame', () => {
    expect(fitDistance(0.5)).toBeGreaterThan(fitDistance(1.6));
    expect(fitDistance(4)).toBe(fitDistance(8));
  });
});
