<script lang="ts">
  // The decorative canvas. It receives the presentation mode, the public
  // chapter number and the motion preference, and nothing about the session.
  // The form never waits for it: a local still fills the rectangle until the
  // first frame is ready, and stays if no WebGL canvas ever appears.

  import { onMount, untrack } from 'svelte';

  import type { Atrium } from '$lib/scene/atrium';
  import { drawStill } from '$lib/scene/still';
  import type { ArtLayout, Motion, Quality, SceneKey } from '$lib/scene/types';

  interface Props {
    scene: SceneKey;
    layout: ArtLayout;
    chapter: number;
    motion: Motion;
    quality: Quality;
    /** Incremented to replay the entrance. */
    replay: number;
    /** WebGL could not start or was lost (`lost`), or could not keep up (`slow`). */
    onunavailable: (reason: 'lost' | 'slow') => void;
  }

  let { scene, layout, chapter, motion, quality, replay, onunavailable }: Props = $props();

  let host = $state<HTMLDivElement>();
  let stillCanvas = $state<HTMLCanvasElement>();
  let glCanvas = $state<HTMLCanvasElement>();
  /** The first 3D frame has been drawn. */
  let live = $state(false);

  let atrium: Atrium | null = null;
  let generation = 0;
  let size = { width: 0, height: 0 };
  let seenReplay = 0;

  function paintStill() {
    if (stillCanvas && size.width > 1 && size.height > 1 && !live) {
      drawStill(stillCanvas, size.width, size.height, window.devicePixelRatio || 1);
    }
  }

  function teardown() {
    generation += 1;
    atrium?.dispose();
    atrium = null;
    live = false;
  }

  async function start(enhanced: boolean) {
    teardown();
    const token = generation;
    try {
      const { createAtrium } = await import('$lib/scene/atrium');
      // A late load must not attach to a newer generation or a destroyed component.
      if (token !== generation || !glCanvas) return;
      atrium = createAtrium({
        canvas: glCanvas,
        enhanced,
        onReady: () => {
          if (token === generation) live = true;
        },
        onUnavailable: (reason) => {
          if (token === generation) onunavailable(reason);
        },
      });
      atrium.set({ scene, chapter, motion });
      atrium.resize(size.width, size.height);
    } catch {
      if (token === generation) onunavailable('lost');
    }
  }

  onMount(() => {
    const observer = new ResizeObserver((entries) => {
      const box = entries[0]?.contentRect;
      if (!box) return;
      size = { width: box.width, height: box.height };
      atrium?.resize(size.width, size.height);
      paintStill();
    });
    if (host) observer.observe(host);
    return () => {
      observer.disconnect();
      teardown();
    };
  });

  // Rebuild only when the quality tier changes. Navigation reuses the renderer.
  $effect(() => {
    const tier = quality;
    const canvas = glCanvas;
    untrack(() => {
      if (!canvas) return;
      if (tier === 'still') {
        teardown();
        paintStill();
      } else {
        void start(tier === 'enhanced');
      }
    });
  });

  $effect(() => {
    const input = { scene, chapter, motion };
    untrack(() => atrium?.set(input));
  });

  $effect(() => {
    if (replay !== seenReplay) {
      seenReplay = replay;
      atrium?.replay();
    }
  });
</script>

<div class="atrium" data-layout={layout} bind:this={host} aria-hidden="true">
  <canvas class="still" class:hidden={live} bind:this={stillCanvas}></canvas>
  <canvas class="live" class:hidden={!live} bind:this={glCanvas}></canvas>
</div>

<style>
  .atrium {
    position: absolute;
    z-index: 0;
    pointer-events: none;
    user-select: none;
    background: radial-gradient(closest-side, rgba(30, 66, 86, 0.5), rgba(14, 34, 48, 0.22) 55%, rgba(9, 20, 30, 0) 100%);
  }

  .atrium[data-layout='hero'] {
    top: 0;
    right: calc(var(--gutter) * -0.35);
    width: 57%;
    height: min(100%, 820px);
  }

  .atrium[data-layout='aside'] {
    top: 0;
    right: calc(var(--gutter) * -0.35);
    width: 45%;
    height: min(100%, 760px);
  }

  .atrium[data-layout='side'] {
    top: 30px;
    left: 0;
    width: 33.5%;
    height: clamp(260px, 44vh, 440px);
  }

  .atrium[data-layout='corner'] {
    top: 6px;
    right: 0;
    width: 31%;
    height: clamp(260px, 38vh, 350px);
  }

  .atrium[data-layout='none'] {
    display: none;
  }

  canvas {
    position: absolute;
    inset: 0;
    width: 100%;
    height: 100%;
    display: block;
  }

  /* Set pieces fade out toward the edge of the rectangle instead of ending in a line. */
  .live {
    mask-image: radial-gradient(ellipse 72% 78% at 50% 52%, #000 66%, transparent 100%);
  }

  .hidden {
    visibility: hidden;
  }

  /* A narrow window crops the artwork to a shallow frieze above the title. */
  @media (max-width: 960px) {
    .atrium[data-layout='hero'],
    .atrium[data-layout='aside'],
    .atrium[data-layout='side'],
    .atrium[data-layout='corner'] {
      position: relative;
      inset: auto;
      width: 100%;
      height: clamp(150px, 26vh, 220px);
      margin-top: 10px;
    }
  }

  /* Under heavy zoom or in a very small window it collapses entirely. */
  @media (max-width: 480px), (max-height: 520px) {
    .atrium {
      display: none !important;
    }
  }

  @media (forced-colors: active) {
    .atrium {
      display: none !important;
    }
  }
</style>
