<script lang="ts">
  interface Props {
    oncontinue: () => void;
    onend: () => void;
  }

  let { oncontinue, onend }: Props = $props();
</script>

<!-- Shown in place of the active view. The view's controls are removed from
     the document, so nothing is reachable by keyboard or assistive technology. -->
<section class="cover" aria-labelledby="cover-title">
  <h1 id="cover-title" data-heading tabindex="-1">The screen is covered.</h1>
  <p>
    This window lost focus, so what was on screen has been hidden. Continue only if you are the person whose
    turn it is. The cover cannot check who you are.
  </p>
  <div class="actions">
    <button type="button" class="btn btn-secondary" onclick={oncontinue}>Continue as current participant</button>
    <button type="button" class="btn btn-secondary" onclick={onend}>End session</button>
  </div>
</section>

<style>
  .cover {
    position: relative;
    z-index: 1;
    display: flex;
    flex-direction: column;
    align-items: center;
    gap: 18px;
    padding: clamp(40px, 12vh, 140px) 0 24px;
    text-align: center;
  }

  h1 {
    font-size: clamp(1.8rem, 3vw, 2.4rem);
  }

  p {
    max-width: 52ch;
    color: var(--muted);
  }

  .actions {
    justify-content: center;
    margin-top: 10px;
  }
</style>
