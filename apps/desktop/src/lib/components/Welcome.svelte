<script lang="ts">
  interface Props {
    pending: boolean;
    /** The session engine could not start. The paper route still works. */
    unavailable: boolean;
    stillArt: boolean;
    enhanced: boolean;
    onbegin: () => void;
    onprivacy: () => void;
    onforms: () => void;
    onreplay: () => void;
    onenhanced: () => void;
  }

  let { pending, unavailable, stillArt, enhanced, onbegin, onprivacy, onforms, onreplay, onenhanced }: Props =
    $props();
</script>

<section class="welcome" aria-labelledby="welcome-title">
  <div class="copy">
    <p class="kicker">Two perspectives <span class="slash" aria-hidden="true">/</span> Four weeks</p>
    <h1 id="welcome-title" data-heading tabindex="-1">
      What does feeling close mean to <em>each of you?</em>
    </h1>
    <p class="lead">Two private turns. Twelve topics. You decide together whether to compare.</p>

    <div class="actions">
      <button type="button" class="btn btn-primary begin" disabled={pending || unavailable} onclick={onbegin}>
        Begin
      </button>
      <button type="button" class="btn btn-secondary" onclick={onprivacy}>How privacy works</button>
    </div>

    <p class="paper">
      <button type="button" class="btn-text" onclick={onforms}>
        Prefer paper?&ensp;Open the manual forms
      </button>
    </p>

    {#if unavailable}
      <p class="notice" role="alert">
        The exercise could not start on this device. The manual forms above still work.
      </p>
    {/if}

    <p class="scope">
      This exercise describes your experience. It cannot assess safety or diagnose your relationship. You
      share one device and take separate turns. Either of you can leave any question blank or end the
      session at any time.
    </p>

    <p class="fineprint">
      Research prototype <span class="slash" aria-hidden="true">/</span> No clinical interpretation or rankings
    </p>
  </div>

  {#if !stillArt}
    <div class="art-controls">
      <button type="button" class="btn-text quiet" onclick={onreplay}>Replay entrance</button>
      <span class="slash" aria-hidden="true">/</span>
      <button type="button" class="btn-text quiet" aria-pressed={enhanced} onclick={onenhanced}>
        {enhanced ? '✓ ' : ''}Finer detail
      </button>
    </div>
  {/if}
</section>

<style>
  .welcome {
    position: relative;
    z-index: 1;
    min-height: min(790px, calc(100vh - 110px));
    display: flex;
    flex-direction: column;
    justify-content: center;
    padding: clamp(28px, 6vh, 72px) 0 12px;
  }

  .copy {
    width: min(100%, 640px);
    padding-left: 6px;
  }

  h1 {
    margin-top: clamp(18px, 3.2vh, 34px);
    font-size: clamp(2.5rem, 4.45vw, 4.3rem);
    line-height: 1.19;
    max-width: 9.3em;
    text-wrap: balance;
  }

  h1 em {
    display: block;
    color: var(--teal);
    font-style: italic;
  }

  .lead {
    margin-top: clamp(20px, 3.6vh, 38px);
    max-width: 23em;
    font-size: clamp(1.15rem, 1.5vw, 1.42rem);
    line-height: 1.45;
  }

  .actions {
    margin-top: clamp(24px, 4.2vh, 44px);
  }

  .begin {
    min-width: 212px;
  }

  .paper {
    margin-top: clamp(16px, 2.6vh, 28px);
    font-size: 1.16rem;
  }

  .scope {
    margin-top: clamp(14px, 2.2vh, 24px);
    max-width: 58ch;
    font-size: 0.95rem;
    color: var(--muted);
  }

  .notice {
    margin-top: 14px;
  }

  .fineprint {
    margin-top: clamp(18px, 3vh, 30px);
    font-size: 1rem;
    color: var(--dim);
  }

  .art-controls {
    position: absolute;
    right: 0;
    bottom: 6px;
    display: flex;
    align-items: center;
    font-size: 0.9rem;
    color: var(--dim);
  }

  .art-controls .slash {
    margin: 0 0.9em;
  }

  @media (max-width: 960px) {
    .welcome {
      min-height: 0;
      padding-top: 24px;
    }

    .art-controls {
      position: static;
      margin-top: 18px;
    }
  }

  @media (max-width: 480px) {
    .art-controls {
      display: none;
    }

    .actions :global(.btn) {
      width: 100%;
    }
  }
</style>
