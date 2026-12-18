<script lang="ts">
  import type { Partner } from '$lib/ipc';

  interface Props {
    partner: Partner;
    pending: boolean;
    onagree: (adult: boolean, voluntary: boolean) => void;
    ondecline: () => void;
  }

  let { partner, pending, onagree, ondecline }: Props = $props();

  // Nothing is preselected. Each person confirms for themselves.
  let adult = $state(false);
  let voluntary = $state(false);
  let reminder = $state(false);

  function start() {
    if (!adult || !voluntary) {
      reminder = true;
      return;
    }
    onagree(adult, voluntary);
  }
</script>

<section class="consent" aria-labelledby="consent-title">
  <div class="panel">
    <p class="kicker">Partner {partner} <span class="slash" aria-hidden="true">/</span> Before you begin</p>
    <h1 id="consent-title" data-heading tabindex="-1">
      {#if partner === 'A'}
        Partner A, can you answer freely and privately?
      {:else}
        Partner B, the choice to participate is yours.
      {/if}
    </h1>
    <p class="lead">You can leave any question blank.</p>

    <ul class="terms">
      <li>
        <strong>Held in memory only.</strong> Your answers stay in this app on this device. Nothing is sent
        anywhere and nothing is kept once the session ends.
      </li>
      <li>
        <strong>Your turn is yours.</strong> Only you see your answers and your own average. After you hand
        over the device, your answers cannot be reopened by anyone.
      </li>
      <li>
        <strong>Sharing comes later, and separately.</strong> After both turns, each of you decides alone
        whether to look at a shared summary. It never shows a single answer. Saving a PDF is a further,
        separate choice.
      </li>
      <li>
        <strong>What this cannot do.</strong> A shared device cannot check who is holding it or stop
        someone looking at the screen. This experimental exercise cannot assess safety or diagnose a
        relationship. If you fear a reaction, end the session now.
      </li>
    </ul>

    <div class="confirm">
      <label class="check">
        <input type="checkbox" bind:checked={adult} />
        <span>I am an adult.</span>
      </label>
      <label class="check">
        <input type="checkbox" bind:checked={voluntary} />
        <span>I am taking part by my own choice. Nobody is pressing me to answer.</span>
      </label>
    </div>

    {#if reminder && !(adult && voluntary)}
      <p class="notice" role="alert">Confirm both statements to start, or end the session instead.</p>
    {/if}

    <div class="actions">
      <button type="button" class="btn btn-secondary" disabled={pending} onclick={start}>
        Start my private turn
      </button>
      <button type="button" class="btn btn-secondary" disabled={pending} onclick={ondecline}>
        Not now. End the session
      </button>
    </div>
  </div>
</section>

<style>
  .consent {
    position: relative;
    z-index: 1;
    padding-top: clamp(24px, 4vh, 44px);
  }

  .panel {
    width: min(100%, 730px);
  }

  h1 {
    margin-top: 14px;
    font-size: clamp(1.9rem, 3vw, 2.6rem);
    line-height: 1.2;
    text-wrap: balance;
  }

  .lead {
    margin-top: 12px;
    font-size: 1.2rem;
  }

  .terms {
    display: grid;
    gap: 14px;
    margin-top: 26px;
    color: var(--muted);
  }

  .terms strong {
    color: var(--ivory);
    font-weight: 700;
  }

  .confirm {
    margin-top: 24px;
    padding-top: 14px;
    border-top: 1px solid var(--rule-soft);
  }

  .notice {
    margin-top: 10px;
  }

  .actions {
    margin-top: 22px;
  }

  @media (max-width: 560px) {
    .actions :global(.btn) {
      width: 100%;
    }
  }
</style>
