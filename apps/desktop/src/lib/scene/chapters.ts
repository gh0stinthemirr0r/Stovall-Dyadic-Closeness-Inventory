// Twelve chapter studies.
//
// Each study changes only the surrounding architecture or a fixed light
// pattern. The two ribbons, their distance and the shared camera rig stay as
// they are. A study is a pure function of its chapter number: every pattern
// here is deterministic and nothing depends on a rating, the date or the
// time. `pose(1)` is the finished still pose and carries the whole idea.

import * as THREE from 'three';

export interface ChapterContext {
  stone: THREE.Material;
  ceramic: THREE.Material;
  /** A soft radial falloff, white in the middle. */
  glow: THREE.Texture;
  /** An opaque stipple for woven and perforated surfaces. */
  stipple: THREE.Texture;
}

export interface ChapterSet {
  group: THREE.Group;
  /** `p` runs from 0 to 1 over the transition. */
  pose(p: number): void;
  /** An immediate cut, with no camera move. */
  cut: boolean;
  /** How far the camera rises at the end of the transition, in world units. */
  lift: number;
  dispose(): void;
}

const DEG = Math.PI / 180;
const clamp01 = (value: number) => Math.min(1, Math.max(0, value));

/** Deterministic pseudo-random numbers, so a pattern never changes between runs. */
function mulberry(seed: number): () => number {
  let state = seed >>> 0;
  return () => {
    state = (state + 0x6d2b79f5) >>> 0;
    let t = state;
    t = Math.imul(t ^ (t >>> 15), t | 1);
    t ^= t + Math.imul(t ^ (t >>> 7), t | 61);
    return ((t ^ (t >>> 14)) >>> 0) / 4294967296;
  };
}

class Builder {
  readonly group = new THREE.Group();
  private readonly owned: { dispose(): void }[] = [];
  cut = false;
  lift = 0;
  private poser: (p: number) => void = () => {};

  constructor(readonly context: ChapterContext) {}

  own<T extends { dispose(): void }>(resource: T): T {
    this.owned.push(resource);
    return resource;
  }

  mesh(geometry: THREE.BufferGeometry, material: THREE.Material, x = 0, y = 0, z = 0): THREE.Mesh {
    const mesh = new THREE.Mesh(geometry, material);
    mesh.position.set(x, y, z);
    this.group.add(mesh);
    return mesh;
  }

  /** A flat additive patch of light. Lies on the floor unless `upright`. */
  light(width: number, height: number, color: number, upright = false): THREE.Mesh<THREE.PlaneGeometry, THREE.MeshBasicMaterial> {
    const material = this.own(
      new THREE.MeshBasicMaterial({
        map: this.context.glow,
        color,
        transparent: true,
        opacity: 0,
        blending: THREE.AdditiveBlending,
        depthWrite: false,
      }),
    );
    const mesh = new THREE.Mesh(this.own(new THREE.PlaneGeometry(width, height)), material);
    if (!upright) mesh.rotation.x = -Math.PI / 2;
    this.group.add(mesh);
    return mesh;
  }

  flat(color: number, opacity = 1): THREE.MeshBasicMaterial {
    return this.own(new THREE.MeshBasicMaterial({ color, transparent: opacity < 1, opacity, depthWrite: opacity >= 1 }));
  }

  matte(color: number, roughness = 0.9, metalness = 0): THREE.MeshStandardMaterial {
    return this.own(new THREE.MeshStandardMaterial({ color, roughness, metalness }));
  }

  onPose(poser: (p: number) => void): void {
    this.poser = poser;
  }

  finish(): ChapterSet {
    const { group, owned, cut, lift, poser } = this;
    poser(1);
    return {
      group,
      cut,
      lift,
      pose: poser,
      dispose: () => {
        group.removeFromParent();
        for (const resource of owned) resource.dispose();
      },
    };
  }
}

type Study = (b: Builder) => void;

/** 01 · A matte stone disc under each ribbon. A shutter opens on the central strip of floor. */
const feltCloseness: Study = (b) => {
  const disc = b.own(new THREE.CylinderGeometry(0.94, 0.94, 0.035, 64));
  for (const side of [-1, 1]) b.mesh(disc, b.context.stone, side * 0.95, 0.0175, 0);
  const strip = b.light(0.62, 6.4, 0xb9d6e4);
  strip.position.set(0, 0.006, -0.4);
  b.onPose((p) => {
    strip.material.opacity = 0.2 * p;
    strip.scale.x = 0.2 + 0.8 * p;
  });
};

/** 02 · Two fans of thin ceramic fins turn through seven degrees. */
const intellectualConnection: Study = (b) => {
  const fins = new THREE.InstancedMesh(b.own(new THREE.BoxGeometry(0.018, 2.7, 0.46)), b.context.ceramic, 18);
  b.group.add(fins);
  b.own(fins);
  const matrix = new THREE.Matrix4();
  const position = new THREE.Vector3();
  const quaternion = new THREE.Quaternion();
  const unit = new THREE.Vector3(1, 1, 1);
  const axis = new THREE.Vector3(0, 1, 0);
  b.onPose((p) => {
    let index = 0;
    for (const side of [-1, 1]) {
      for (let k = 0; k < 9; k += 1) {
        position.set(side * (1.02 + k * 0.17), 1.3, -1.25 - k * 0.07);
        quaternion.setFromAxisAngle(axis, side * (0.42 + k * 0.07 + (1 - p) * 7 * DEG));
        fins.setMatrixAt(index, matrix.compose(position, quaternion, unit));
        index += 1;
      }
    }
    fins.instanceMatrix.needsUpdate = true;
  });
};

/** 03 · A broad open-sided canopy and a soft wash. Both side passages stay visible. A cut. */
const emotionalSafety: Study = (b) => {
  b.cut = true;
  b.mesh(b.own(new THREE.BoxGeometry(5.6, 0.1, 2.6)), b.context.stone, 0, 2.84, -0.5);
  const wash = b.light(5.2, 3, 0xb8d0dc, true);
  wash.position.set(0, 1.45, -1.7);
  b.onPose(() => {
    wash.material.opacity = 0.09;
  });
};

/** 04 · Concentric grooves on two separate stone panels, revealed from the edges inward. */
const feelingUnderstood: Study = (b) => {
  const panel = b.own(new THREE.BoxGeometry(1.62, 2.6, 0.06));
  const rings: THREE.MeshBasicMaterial[] = [];
  for (let k = 1; k <= 7; k += 1) {
    const material = b.flat(0x7fa6b4, 0);
    rings.push(material);
    const ring = b.own(new THREE.RingGeometry(k * 0.105 - 0.005, k * 0.105 + 0.005, 72));
    for (const side of [-1, 1]) b.mesh(ring, material, side * 1.02, 1.32, -1.265);
  }
  for (const side of [-1, 1]) b.mesh(panel, b.context.stone, side * 1.02, 1.32, -1.3);
  b.onPose((p) => {
    rings.forEach((material, index) => {
      // The outermost groove appears first.
      material.opacity = 0.5 * clamp01(p * 7 - (6 - index));
    });
  });
};

/** 05 · Low shelves with small porcelain forms. A shadow travels one shelf width. */
const sharedEverydayLife: Study = (b) => {
  const shelf = b.own(new THREE.BoxGeometry(4.9, 0.035, 0.28));
  b.mesh(shelf, b.context.stone, 0, 0.44, -1.5);
  b.mesh(shelf, b.context.stone, 0, 0.84, -1.5);
  const porcelain = b.matte(0xc3ccce, 0.55);
  const forms = new THREE.InstancedMesh(b.own(new THREE.CylinderGeometry(0.5, 0.42, 1, 20)), porcelain, 13);
  b.own(forms);
  b.group.add(forms);
  const random = mulberry(5);
  const matrix = new THREE.Matrix4();
  let x = -2.25;
  for (let index = 0; index < 13; index += 1) {
    x += 0.2 + random() * 0.26;
    const height = 0.08 + random() * 0.13;
    const width = 0.07 + random() * 0.08;
    const level = index % 3 === 0 ? 0.84 : 0.44;
    matrix.compose(
      new THREE.Vector3(x, level + 0.018 + height / 2, -1.5),
      new THREE.Quaternion(),
      new THREE.Vector3(width, height, width),
    );
    forms.setMatrixAt(index, matrix);
  }
  const shadow = b.mesh(b.own(new THREE.PlaneGeometry(1.6, 0.95)), b.flat(0x060d14, 0.5), 0, 0.66, -1.34);
  b.onPose((p) => {
    shadow.position.x = -2.4 + 1.6 * p;
  });
};

/** 06 · Two curved screens of woven brass face the room, with clear space between them. */
const romanticAndPhysical: Study = (b) => {
  const brass = b.own(
    new THREE.MeshStandardMaterial({
      color: 0x8a7248,
      map: b.context.stipple,
      metalness: 0.55,
      roughness: 0.55,
      emissive: 0x3a2a12,
      emissiveIntensity: 0,
      side: THREE.DoubleSide,
    }),
  );
  const arc = 1.25;
  const screen = b.own(new THREE.CylinderGeometry(1.2, 1.2, 2.6, 56, 1, true, Math.PI - arc / 2, arc));
  for (const side of [-1, 1]) b.mesh(screen, brass, side * 1.05, 1.3, -0.2);
  b.onPose((p) => {
    brass.emissiveIntensity = 0.55 * p;
  });
};

/** 07 · A floor of precisely fitted slabs. Slender seams show as the light turns. All pieces intact. */
const conflictRepair: Study = (b) => {
  const seam = b.flat(0x16252f);
  const rows = [1.6, 0.8, 0, -0.8, -1.6, -2.4];
  const count = rows.length + rows.length * 7;
  const seams = new THREE.InstancedMesh(b.own(new THREE.BoxGeometry(1, 0.004, 0.014)), seam, count);
  b.own(seams);
  b.group.add(seams);
  const matrix = new THREE.Matrix4();
  const quarter = new THREE.Quaternion().setFromAxisAngle(new THREE.Vector3(0, 1, 0), Math.PI / 2);
  let index = 0;
  rows.forEach((z, row) => {
    matrix.compose(new THREE.Vector3(0, 0.003, z), new THREE.Quaternion(), new THREE.Vector3(8.4, 1, 1));
    seams.setMatrixAt(index, matrix);
    index += 1;
    for (let k = 0; k < 7; k += 1) {
      const x = -3.6 + k * 1.2 + (row % 2 === 0 ? 0 : 0.6);
      matrix.compose(new THREE.Vector3(x, 0.003, z - 0.4), quarter, new THREE.Vector3(0.8, 1, 1));
      seams.setMatrixAt(index, matrix);
      index += 1;
    }
  });
  const dim = new THREE.Color(0x15242e);
  const lit = new THREE.Color(0x4b7887);
  b.onPose((p) => {
    seam.color.lerpColors(dim, lit, p);
  });
};

/** 08 · Two equal banks of tilted reflectors turn together. Neither moves first. */
const reciprocity: Study = (b) => {
  const steel = b.matte(0x93a8b1, 0.32, 0.85);
  const bank = new THREE.InstancedMesh(b.own(new THREE.BoxGeometry(0.3, 0.44, 0.02)), steel, 24);
  b.own(bank);
  b.group.add(bank);
  const streaks = [-1, 1].map((side) => {
    const streak = b.light(2.3, 0.16, 0xd4e6ee, true);
    streak.position.set(side * 0.95, 2.5, -2.3);
    return streak;
  });
  const matrix = new THREE.Matrix4();
  const position = new THREE.Vector3();
  const quaternion = new THREE.Quaternion();
  const euler = new THREE.Euler();
  const unit = new THREE.Vector3(1, 1, 1);
  b.onPose((p) => {
    let index = 0;
    for (const side of [-1, 1]) {
      for (let row = 0; row < 3; row += 1) {
        for (let column = 0; column < 4; column += 1) {
          position.set(side * 2.2, 0.72 + row * 0.56, -0.25 - column * 0.5);
          euler.set(-0.16, side * (-1.05 + (1 - p) * 0.36), 0);
          bank.setMatrixAt(index, matrix.compose(position, quaternion.setFromEuler(euler), unit));
          index += 1;
        }
      }
    }
    bank.instanceMatrix.needsUpdate = true;
    for (const streak of streaks) streak.material.opacity = 0.34 * p;
  });
};

/** 09 · Two generous side courts open. An oculus casts a separate ellipse around each sculpture. */
const autonomy: Study = (b) => {
  b.mesh(b.own(new THREE.BoxGeometry(1.5, 3.6, 0.12)), b.context.stone, 0, 1.8, -2.5);
  const ring = b.own(new THREE.RingGeometry(0.985, 1, 96));
  const material = b.flat(0xa5cbd8, 0.42);
  const ellipses = [-1, 1].map((side) => {
    const mesh = b.mesh(ring, material, side * 0.95, 0.005, 0.05);
    mesh.rotation.x = -Math.PI / 2;
    return mesh;
  });
  const courts = [-1, 1].map((side) => {
    const court = b.light(2.6, 3.4, 0x9fc0cf);
    court.position.set(side * 3.1, 0.004, -1.2);
    return court;
  });
  b.onPose((p) => {
    // The visual field expands. The sculptures keep their size and distance.
    const reach = 0.66 + 0.24 * p;
    for (const mesh of ellipses) mesh.scale.set(reach, reach * 0.62, 1);
    for (const court of courts) court.material.opacity = 0.1 * p;
  });
};

/** 10 · Long inlaid lines run toward two equally bright openings. The camera rises a little. */
const sharedDirection: Study = (b) => {
  b.lift = 0.32;
  const inlay = b.flat(0x4f8292);
  const lines = new THREE.InstancedMesh(b.own(new THREE.BoxGeometry(0.014, 0.004, 15)), inlay, 6);
  b.own(lines);
  b.group.add(lines);
  const matrix = new THREE.Matrix4();
  [-1.35, -0.95, -0.55, 0.55, 0.95, 1.35].forEach((x, index) => {
    lines.setMatrixAt(index, matrix.makeTranslation(x, 0.003, -5));
  });
  const opening = b.own(new THREE.PlaneGeometry(0.92, 2.3));
  const bright = b.flat(0xb4ced8, 0.75);
  for (const side of [-1, 1]) b.mesh(opening, bright, side * 0.95, 1.15, -12.5);
  const halos = [-1, 1].map((side) => {
    const halo = b.light(3, 4.4, 0xbfdbe6, true);
    halo.position.set(side * 0.95, 1.3, -12.4);
    return halo;
  });
  b.onPose((p) => {
    bright.opacity = 0.25 + 0.5 * p;
    for (const halo of halos) halo.material.opacity = 0.3 * p;
  });
};

/** 11 · Thin ceiling baffles in a shallow wave. One raking light shows the curvature. */
const adaptingToStrain: Study = (b) => {
  const baffle = b.matte(0x1b2c38, 0.85);
  const baffles = new THREE.InstancedMesh(b.own(new THREE.BoxGeometry(0.036, 0.34, 3.4)), baffle, 17);
  b.own(baffles);
  b.group.add(baffles);
  const matrix = new THREE.Matrix4();
  for (let k = 0; k < 17; k += 1) {
    baffles.setMatrixAt(k, matrix.makeTranslation(-3.2 + k * 0.4, 2.76 + 0.15 * Math.sin(k * 0.74), -0.5));
  }
  const dark = new THREE.Color(0x1b2c38);
  const raked = new THREE.Color(0x5a7c8b);
  b.onPose((p) => {
    baffle.color.lerpColors(dark, raked, p);
  });
};

/** 12 · Two perforated ceramic shells throw distinct constellations on the far wall. */
const sharingMyInnerLife: Study = (b) => {
  const shellMaterial = b.own(
    new THREE.MeshStandardMaterial({ color: 0xaab4b8, map: b.context.stipple, roughness: 0.6 }),
  );
  const shell = b.own(new THREE.SphereGeometry(0.46, 32, 18, 0, Math.PI * 2, 0, Math.PI / 2));
  const interiors = [-1, 1].map((side) => {
    b.mesh(shell, shellMaterial, side * 2.02, 0, -1.25);
    const interior = b.light(1.5, 1.5, side < 0 ? 0xbdeee6 : 0xffdcc4);
    interior.position.set(side * 2.02, 0.01, -1.25);
    return interior;
  });
  const stars = [-1, 1].map((side) => {
    const random = mulberry(side < 0 ? 121 : 122);
    const points = new Float32Array(64 * 3);
    for (let k = 0; k < 64; k += 1) {
      const radius = 0.25 + Math.sqrt(random()) * 0.85;
      const angle = random() * Math.PI * 2;
      points.set([side * 1.05 + Math.cos(angle) * radius, 1.72 + Math.sin(angle) * radius * 0.8, -2.7], k * 3);
    }
    const geometry = b.own(new THREE.BufferGeometry());
    geometry.setAttribute('position', new THREE.BufferAttribute(points, 3));
    const material = b.own(
      new THREE.PointsMaterial({
        color: side < 0 ? 0xbdeee6 : 0xffdcc4,
        size: 0.034,
        transparent: true,
        opacity: 0,
        depthWrite: false,
      }),
    );
    b.group.add(new THREE.Points(geometry, material));
    return material;
  });
  b.onPose((p) => {
    for (const material of stars) material.opacity = 0.85 * p;
    for (const interior of interiors) interior.material.opacity = 0.3 * p;
  });
};

const STUDIES: readonly Study[] = [
  feltCloseness,
  intellectualConnection,
  emotionalSafety,
  feelingUnderstood,
  sharedEverydayLife,
  romanticAndPhysical,
  conflictRepair,
  reciprocity,
  autonomy,
  sharedDirection,
  adaptingToStrain,
  sharingMyInnerLife,
];

/** Builds the set for a public chapter number, 1 through 12. */
export function buildChapter(chapter: number, context: ChapterContext): ChapterSet | null {
  const study = STUDIES[chapter - 1];
  if (!study) return null;
  const builder = new Builder(context);
  study(builder);
  return builder.finish();
}
