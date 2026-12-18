// The midnight atrium: one lifecycle-managed WebGL renderer.
//
// It draws on change and stops at rest. It receives a public scene key, a
// chapter number and a motion preference, and nothing else. Rating, skipping,
// revising or leaving a question blank cannot reach this module, so they
// produce exactly the same lighting and geometry.

import * as THREE from 'three';

import { buildChapter, type ChapterContext, type ChapterSet } from './chapters';
import { buildRibbonMesh, CAMERA, fitDistance, type Side } from './ribbon';
import type { Motion, SceneKey } from './types';

export interface AtriumInput {
  scene: SceneKey;
  chapter: number;
  motion: Motion;
}

export interface AtriumOptions {
  canvas: HTMLCanvasElement;
  enhanced: boolean;
  /** The first frame has been drawn. The local still can step aside. */
  onReady: () => void;
  /** The context was lost, or this tier kept missing its frame budget. */
  onUnavailable: (reason: 'lost' | 'slow') => void;
}

export interface Atrium {
  set(input: AtriumInput): void;
  resize(width: number, height: number): void;
  replay(): void;
  dispose(): void;
}

const TEAL = 0x62d6c7;
const COPPER = 0xf2a378;
const DEG = Math.PI / 180;

interface Tier {
  rings: number;
  face: number;
  cap: number;
  pixelRatio: number;
  /** Frame budget in milliseconds during transitions. */
  budget: number;
}

const STANDARD: Tier = { rings: 128, face: 2, cap: 2, pixelRatio: 1, budget: 1000 / 30 };
const ENHANCED: Tier = { rings: 256, face: 3, cap: 3, pixelRatio: 1.5, budget: 1000 / 60 };

function canvasTexture(size: [number, number], paint: (context: CanvasRenderingContext2D, w: number, h: number) => void) {
  const canvas = document.createElement('canvas');
  [canvas.width, canvas.height] = size;
  const context = canvas.getContext('2d');
  if (context) paint(context, size[0], size[1]);
  return new THREE.CanvasTexture(canvas);
}

const easeOut = (p: number) => 1 - (1 - p) ** 3;
const easeInOut = (p: number) => (p < 0.5 ? 4 * p ** 3 : 1 - (-2 * p + 2) ** 3 / 2);

interface Tween {
  start: number;
  duration: number;
  ease: (p: number) => number;
  update: (p: number) => void;
}

export function createAtrium(options: AtriumOptions): Atrium {
  const { canvas } = options;
  const tier = options.enhanced ? ENHANCED : STANDARD;

  const renderer = new THREE.WebGLRenderer({
    canvas,
    antialias: true,
    alpha: true,
    powerPreference: 'default',
    preserveDrawingBuffer: false,
  });
  if (!renderer.capabilities.isWebGL2) {
    renderer.dispose();
    throw new Error('WebGL 2 is required');
  }
  renderer.setClearColor(0x000000, 0);
  renderer.outputColorSpace = THREE.SRGBColorSpace;
  renderer.toneMapping = THREE.ACESFilmicToneMapping;
  renderer.toneMappingExposure = 1.05;
  renderer.info.autoReset = false;

  const disposables: { dispose(): void }[] = [];
  const own = <T extends { dispose(): void }>(resource: T): T => {
    disposables.push(resource);
    return resource;
  };

  const scene = new THREE.Scene();
  const camera = new THREE.PerspectiveCamera(CAMERA.fov, 1, CAMERA.near, CAMERA.far);

  // ----- room reflection, generated once from a simple studio proxy --------
  const studio = new THREE.Scene();
  studio.background = new THREE.Color(0x03070b);
  const proxy = (color: THREE.Color, w: number, h: number, position: [number, number, number]) => {
    const mesh = new THREE.Mesh(
      own(new THREE.PlaneGeometry(w, h)),
      own(new THREE.MeshBasicMaterial({ color, side: THREE.DoubleSide })),
    );
    mesh.position.set(...position);
    mesh.lookAt(0, 1.5, 0);
    studio.add(mesh);
  };
  proxy(new THREE.Color(7.5, 7.9, 8.2), 3.2, 3.2, [0, 7, 0.6]); // the oculus
  proxy(new THREE.Color(5.2, 5.2, 5.0), 9, 0.34, [0, 3.4, 6]); // a narrow band of light
  proxy(new THREE.Color(0.5, 1.15, 1.25), 2.2, 5, [-6.5, 2.2, 1.5]);
  proxy(new THREE.Color(1.3, 0.85, 0.62), 2.2, 5, [6.5, 2.2, 1.5]);
  proxy(new THREE.Color(0.55, 0.62, 0.7), 7, 2.2, [0, 2.4, -7]);
  proxy(new THREE.Color(0.05, 0.08, 0.1), 16, 16, [0, -3, 0]);
  const pmrem = new THREE.PMREMGenerator(renderer);
  const reflection = pmrem.fromScene(studio, 0.035);
  pmrem.dispose();
  scene.environment = reflection.texture;
  scene.environmentIntensity = 1.0;

  // ----- light: a dim fill, a broad neutral key, two matched rim accents ----
  scene.add(new THREE.HemisphereLight(0xa9c8da, 0x091118, 0.42));
  const key = new THREE.DirectionalLight(0xffffff, 1.9);
  key.position.set(-2.4, 5.2, 4.6);
  scene.add(key);
  for (const side of [-1, 1]) {
    const rim = new THREE.DirectionalLight(0xdcefff, 1.15);
    rim.position.set(side * 4.2, 2.8, -3.4);
    scene.add(rim);
  }

  // ----- shared surfaces -----------------------------------------------------
  const glow = own(
    canvasTexture([128, 128], (context, w, h) => {
      const gradient = context.createRadialGradient(w / 2, h / 2, 0, w / 2, h / 2, w / 2);
      gradient.addColorStop(0, 'rgba(255,255,255,1)');
      gradient.addColorStop(0.45, 'rgba(255,255,255,0.42)');
      gradient.addColorStop(1, 'rgba(255,255,255,0)');
      context.fillStyle = gradient;
      context.fillRect(0, 0, w, h);
    }),
  );
  glow.colorSpace = THREE.SRGBColorSpace;

  const stipple = own(
    canvasTexture([64, 64], (context, w, h) => {
      context.fillStyle = '#3a3a3a';
      context.fillRect(0, 0, w, h);
      context.fillStyle = '#ffffff';
      for (let y = 0; y < 8; y += 1) {
        for (let x = 0; x < 8; x += 1) {
          context.beginPath();
          context.arc(x * 8 + (y % 2 ? 6 : 2), y * 8 + 4, 2.1, 0, Math.PI * 2);
          context.fill();
        }
      }
    }),
  );
  stipple.colorSpace = THREE.SRGBColorSpace;
  stipple.wrapS = stipple.wrapT = THREE.RepeatWrapping;
  stipple.repeat.set(10, 10);

  // A fine longitudinal groove for the teal ribbon: relief that runs along its length.
  const groove = own(
    canvasTexture([4, 64], (context, w, h) => {
      for (let y = 0; y < h; y += 1) {
        const value = Math.round(128 + 110 * Math.cos((y / h) * Math.PI * 2));
        context.fillStyle = `rgb(${value},${value},${value})`;
        context.fillRect(0, y, w, 1);
      }
    }),
  );
  groove.wrapS = groove.wrapT = THREE.RepeatWrapping;
  groove.repeat.set(1, 10);

  // A subtle crossgrain for the copper ribbon: fine lines across its width.
  const crossgrain = own(
    canvasTexture([256, 4], (context, w, h) => {
      let state = 9;
      for (let x = 0; x < w; x += 1) {
        state = (state * 1103515245 + 12345) & 0x7fffffff;
        const value = 96 + (state % 96);
        context.fillStyle = `rgb(${value},${value},${value})`;
        context.fillRect(x, 0, 1, h);
      }
    }),
  );
  crossgrain.wrapS = crossgrain.wrapT = THREE.RepeatWrapping;
  crossgrain.repeat.set(70, 1);

  const stone = own(new THREE.MeshStandardMaterial({ color: 0x14222e, roughness: 0.94, metalness: 0 }));
  const ceramic = own(new THREE.MeshStandardMaterial({ color: 0x2c3e4a, roughness: 0.8, metalness: 0 }));
  const chapterContext: ChapterContext = { stone, ceramic, glow, stipple };

  // ----- the two permanent ribbons ------------------------------------------
  const ribbons = new THREE.Group();
  scene.add(ribbons);
  let triangles = 0;
  const ribbon = (side: Side, color: number, bumpMap: THREE.Texture, bumpScale: number) => {
    const data = buildRibbonMesh(side, tier.rings, tier.face, tier.cap);
    triangles += data.triangles;
    const geometry = own(new THREE.BufferGeometry());
    geometry.setAttribute('position', new THREE.BufferAttribute(data.positions, 3));
    geometry.setAttribute('normal', new THREE.BufferAttribute(data.normals, 3));
    geometry.setAttribute('uv', new THREE.BufferAttribute(data.uvs, 2));
    geometry.setIndex(new THREE.BufferAttribute(data.indices, 1));
    const material = own(
      new THREE.MeshStandardMaterial({ color, metalness: 0.68, roughness: 0.32, bumpMap, bumpScale }),
    );
    ribbons.add(new THREE.Mesh(geometry, material));
  };
  ribbon(-1, TEAL, groove, 0.9);
  ribbon(1, COPPER, crossgrain, 0.5);

  // Two equal pools of reflected light. Their brightness follows the scene, never a result.
  const poolGeometry = own(new THREE.PlaneGeometry(2.9, 2.9));
  const pools = ([-1, 1] as const).map((side) => {
    const material = own(
      new THREE.MeshBasicMaterial({
        map: glow,
        color: side < 0 ? TEAL : COPPER,
        transparent: true,
        opacity: 0.26,
        blending: THREE.AdditiveBlending,
        depthWrite: false,
        toneMapped: false,
      }),
    );
    const mesh = new THREE.Mesh(poolGeometry, material);
    mesh.rotation.x = -Math.PI / 2;
    mesh.position.set(side * 0.95, 0.008, 0.05);
    scene.add(mesh);
    return material;
  });

  // ----- state ---------------------------------------------------------------
  let disposed = false;
  let ready = false;
  let width = 0;
  let height = 0;
  let frame = 0;
  let needsRender = false;
  let tweens: Tween[] = [];
  let current: AtriumInput | null = null;
  let chapterSet: ChapterSet | null = null;
  let chapterNumber = 0;
  let arrived = false;
  let lastTick = 0;
  let slowFrames = 0;
  let overBudget = 0;

  // The shared camera rig. Offsets are driven by the public scene only.
  const rig = { azimuth: 0, lift: 0, chapterLift: 0 };

  function placeCamera() {
    const distance = fitDistance(width / Math.max(height, 1));
    const y = CAMERA.eye[1] + rig.lift + rig.chapterLift;
    camera.position.set(Math.sin(rig.azimuth) * distance, y, Math.cos(rig.azimuth) * distance);
    camera.lookAt(CAMERA.target[0], CAMERA.target[1] + rig.chapterLift * 0.35, CAMERA.target[2]);
  }

  function render() {
    if (disposed || width < 2 || height < 2) return;
    placeCamera();
    renderer.info.reset();
    renderer.render(scene, camera);
    if (!ready) {
      ready = true;
      options.onReady();
    }
  }

  function tick(now: number) {
    frame = 0;
    if (disposed) return;
    if (tweens.length > 0) {
      if (lastTick > 0 && now - lastTick > tier.budget * 1.6) slowFrames += 1;
      lastTick = now;
      tweens = tweens.filter((tween) => {
        const p = Math.min(1, (now - tween.start) / tween.duration);
        tween.update(tween.ease(p));
        return p < 1;
      });
      needsRender = true;
      if (tweens.length === 0) {
        // A tier that keeps missing its budget hands over to a lighter one.
        overBudget = slowFrames > 8 ? overBudget + 1 : 0;
        slowFrames = 0;
        lastTick = 0;
        if (overBudget >= 3) options.onUnavailable('slow');
      }
    }
    if (needsRender) {
      needsRender = false;
      render();
    }
    if (tweens.length > 0) schedule();
  }

  function schedule() {
    // Draw on change, stop at rest. Nothing runs while the page is hidden.
    if (!frame && !disposed && !document.hidden) frame = requestAnimationFrame(tick);
  }

  function invalidate() {
    needsRender = true;
    schedule();
  }

  function animate(duration: number, ease: (p: number) => number, update: (p: number) => void) {
    if (current?.motion === 'reduced' || duration <= 0) {
      update(1);
      invalidate();
      return;
    }
    update(0);
    tweens.push({ start: performance.now(), duration, ease, update });
    schedule();
  }

  function entrance() {
    // From six degrees left of center to the frontal view, then hold.
    animate(1800, easeInOut, (p) => {
      rig.azimuth = -6 * DEG * (1 - p);
    });
  }

  function showChapter(chapter: number, nudge: boolean) {
    if (chapter === chapterNumber) return;
    const direction = chapter > chapterNumber ? 1 : -1;
    const jump = Math.abs(chapter - chapterNumber);
    chapterSet?.dispose();
    chapterSet = chapter > 0 ? buildChapter(chapter, chapterContext) : null;
    chapterNumber = chapter;
    rig.chapterLift = 0;
    if (!chapterSet) {
      invalidate();
      return;
    }
    scene.add(chapterSet.group);
    const set = chapterSet;
    if (set.cut) {
      set.pose(1);
      invalidate();
    } else {
      animate(700, easeOut, (p) => {
        if (chapterSet !== set) return;
        set.pose(p);
        rig.chapterLift = set.lift * p;
      });
    }
    // In the gallery a neighbouring alcove nudges the view by a few degrees.
    // A long jump is a cut.
    if (nudge && jump === 1 && !set.cut) {
      animate(320, easeOut, (p) => {
        rig.azimuth = direction * 5 * DEG * (1 - p);
      });
    }
  }

  function set(input: AtriumInput) {
    const previous = current;
    current = input;
    if (disposed) return;
    tweens = [];
    rig.azimuth = 0;
    rig.lift = 0;

    const poolLevel = input.scene === 'consent' ? 0.36 : 0.26;
    for (const pool of pools) pool.opacity = poolLevel;

    switch (input.scene) {
      case 'arrival':
        showChapter(0, false);
        if (!arrived) {
          arrived = true;
          entrance();
        }
        break;
      case 'chapter':
        showChapter(input.chapter, false);
        break;
      case 'gallery':
        showChapter(input.chapter, previous?.scene === 'gallery');
        break;
      case 'reveal':
        showChapter(0, false);
        // The same 900 ms lift for every pair of results, including thin coverage.
        if (previous?.scene !== 'reveal' && previous?.scene !== 'gallery') {
          animate(900, easeInOut, (p) => {
            rig.lift = -0.42 * (1 - p);
          });
        }
        break;
      default:
        showChapter(0, false);
    }
    if (chapterSet && tweens.length === 0) chapterSet.pose(1);
    invalidate();
  }

  function resize(nextWidth: number, nextHeight: number) {
    if (disposed) return;
    width = Math.floor(nextWidth);
    height = Math.floor(nextHeight);
    if (width < 2 || height < 2) return;
    renderer.setPixelRatio(Math.min(window.devicePixelRatio || 1, tier.pixelRatio));
    renderer.setSize(width, height, false);
    camera.aspect = width / height;
    camera.updateProjectionMatrix();
    // Resize clears the drawing buffer, so draw in the same task.
    render();
  }

  const onLost = (event: Event) => {
    event.preventDefault();
    options.onUnavailable('lost');
  };
  const onVisible = () => {
    if (!document.hidden && (tweens.length > 0 || needsRender)) schedule();
  };
  canvas.addEventListener('webglcontextlost', onLost);
  document.addEventListener('visibilitychange', onVisible);

  void triangles;

  return {
    set,
    resize,
    replay() {
      if (disposed || current?.scene !== 'arrival') return;
      tweens = [];
      entrance();
    },
    dispose() {
      if (disposed) return;
      disposed = true;
      cancelAnimationFrame(frame);
      tweens = [];
      canvas.removeEventListener('webglcontextlost', onLost);
      document.removeEventListener('visibilitychange', onVisible);
      chapterSet?.dispose();
      chapterSet = null;
      scene.clear();
      studio.clear();
      for (const resource of disposables) resource.dispose();
      reflection.dispose();
      renderer.dispose();
    },
  };
}
