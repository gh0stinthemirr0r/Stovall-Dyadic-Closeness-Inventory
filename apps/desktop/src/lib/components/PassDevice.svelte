<script lang="ts">
  import { onMount } from 'svelte';

  import type { Partner } from '$lib/ipc';

  interface Props {
    /** Who should hold the device next. The only thing this screen knows. */
    partner: Partner;
    pending: boolean;
    onaccept: () => void;
    onend: () => void;
  }

  let { partner, pending, onaccept, onend }: Props = $props();

  // The invitation is armed only after this neutral screen has painted, so a
  // key or click still held from the previous screen cannot carry over.
  let armed = $state(false);

  onMount(() => {
    window.getSelection()?.removeAllRanges();
    const timer = setTimeout(() => (armed = true), 700);
    return () => clearTimeout(timer);
  });
</script>

<!-- Neutral by construction: no answers, completion hints, counts or earlier decisions. -->
<section class="pass" aria-labelledby="pass-title">
  <h1 id="pass-title" data-heading tabindex="-1">Please pass the device to Partner {partner}.</h1>

  <svg class="doorway" viewBox="0 0 250 310" aria-hidden="true" focusable="false">
    {#each Array.from({ length: 12 }, (_, i) => i) as step (step)}
      <rect
        x={4 + step * 6.2}
        y={4 + step * 6.6}
        width={242 - step * 12.4}
        height={302 - step * 6.6}
        rx="6"
        fill="none"
        stroke="currentColor"
        stroke-opacity={0.1 + step * 0.045}
      />
    {/each}
    <rect x="80" y="86" width="90" height="220" rx="5" class="door" />
  </svg>

  <button type="button" class="btn btn-primary" disabled={pending || !armed} onclick={onaccept}>
    I’m Partner {partner}
  </button>
  <button type="button" class="btn-text quiet" onclick={onend}>End session</button>
</section>

<style>
  .pass {
    position: relative;
    z-index: 1;
    display: flex;
    flex-direction: column;
    align-items: center;
    gap: 26px;
    padding: clamp(36px, 8vh, 96px) 0 24px;
    text-align: center;
  }

  h1 {
    font-size: clamp(1.8rem, 3.1vw, 2.5rem);
    text-wrap: balance;
  }

  .doorway {
    width: min(250px, 60vw);
    height: auto;
    margin: 6px 0 10px;
    color: var(--teal);
  }

  .door {
    fill: rgba(98, 214, 199, 0.05);
    stroke: rgba(98, 214, 199, 0.75);
  }

  .btn {
    min-width: 236px;
  }

  @media (max-height: 640px) {
    .doorway {
      display: none;
    }
  }
</style>
