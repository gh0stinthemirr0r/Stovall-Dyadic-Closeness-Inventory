<script lang="ts">
  interface Props {
    pending: boolean;
    onrestart: () => void;
    /** Present only where the shell can close its own window. */
    onclose?: () => Promise<void>;
  }

  let { pending, onrestart, onclose }: Props = $props();
</script>

<!-- Reached only after the engine confirmed the session was discarded.
     The same words whatever the reason, including a declined decision. -->
<section class="ended" aria-labelledby="ended-title">
  <h1 id="ended-title" data-heading tabindex="-1">Session ended.</h1>
  <p>Answers from this session are no longer available here.</p>
  <div class="actions">
    <button type="button" class="btn btn-secondary" disabled={pending} onclick={onrestart}>Start again</button>
    {#if onclose}
      <button type="button" class="btn btn-secondary" onclick={() => void onclose()}>Close</button>
    {/if}
  </div>
  {#if !onclose}
    <p class="hint">You can close this tab.</p>
  {/if}
</section>

<style>
  .ended {
    position: relative;
    z-index: 1;
    display: flex;
    flex-direction: column;
    align-items: center;
    gap: 16px;
    padding: clamp(48px, 14vh, 160px) 0 24px;
    text-align: center;
  }

  h1 {
    font-size: clamp(2rem, 3.4vw, 2.8rem);
  }

  p {
    color: var(--muted);
    max-width: 48ch;
  }

  .actions {
    justify-content: center;
    margin-top: 14px;
  }

  .hint {
    font-size: 0.925rem;
    color: var(--dim);
  }
</style>
