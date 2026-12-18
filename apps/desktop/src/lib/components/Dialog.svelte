<script lang="ts">
  import type { Snippet } from 'svelte';
  import { onMount } from 'svelte';

  interface Props {
    title: string;
    onclose: () => void;
    children: Snippet;
  }

  let { title, onclose, children }: Props = $props();
  let dialog = $state<HTMLDialogElement>();

  // A native modal dialog: focus stays inside, Escape closes, and the page
  // behind is inert without any extra bookkeeping.
  onMount(() => {
    dialog?.showModal();
  });
</script>

<dialog
  bind:this={dialog}
  aria-labelledby="dialog-title"
  onclose={onclose}
  onclick={(event) => {
    if (event.target === dialog) dialog?.close();
  }}
>
  <div class="inner">
    <header>
      <h2 id="dialog-title">{title}</h2>
      <button type="button" class="btn-text close" onclick={() => dialog?.close()}>Close</button>
    </header>
    {@render children()}
  </div>
</dialog>

<style>
  dialog {
    width: min(760px, calc(100vw - 32px));
    max-height: min(820px, calc(100vh - 32px));
    padding: 0;
    border: 1px solid var(--rule);
    border-radius: var(--radius-panel);
    background: var(--panel);
    color: var(--ivory);
    box-shadow: 0 30px 90px rgba(0, 0, 0, 0.6);
  }

  dialog::backdrop {
    background: rgba(4, 9, 14, 0.78);
  }

  .inner {
    padding: clamp(22px, 3vw, 38px);
  }

  header {
    display: flex;
    align-items: flex-start;
    justify-content: space-between;
    gap: 20px;
  }

  h2 {
    font-size: clamp(1.6rem, 2.6vw, 2.1rem);
    line-height: 1.2;
  }

  .close {
    flex: none;
    margin-top: -6px;
  }
</style>
