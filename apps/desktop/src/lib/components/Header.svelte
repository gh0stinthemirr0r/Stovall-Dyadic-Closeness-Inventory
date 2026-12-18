<script lang="ts">
  interface Props {
    /** A session is open. The last control becomes End session. */
    active: boolean;
    stillArt: boolean;
    ontogglestill: () => void;
    onprivacy: () => void;
    onend: () => void;
  }

  let { active, stillArt, ontogglestill, onprivacy, onend }: Props = $props();
</script>

<header class="masthead">
  <p class="brand">
    <span class="mark" aria-hidden="true">SDCI</span>
    <span class="name">Stovall Dyadic Closeness Inventory</span>
  </p>
  <nav aria-label="App">
    <span class="item" title="This app makes no network requests.">Offline</span>
    <span class="slash" aria-hidden="true">/</span>
    <button type="button" class="item" aria-pressed={stillArt} onclick={ontogglestill}>
      <span class="tick" aria-hidden="true">{stillArt ? '✓' : ''}</span>Still art
    </button>
    <span class="slash" aria-hidden="true">/</span>
    {#if active}
      <button type="button" class="item" onclick={onend}>End session</button>
    {:else}
      <button type="button" class="item" onclick={onprivacy}>Privacy</button>
    {/if}
  </nav>
</header>

<style>
  .masthead {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    justify-content: space-between;
    gap: 10px 32px;
    padding: clamp(22px, 3.3vw, 44px) 0 clamp(16px, 1.9vw, 26px);
    border-bottom: 1px solid var(--rule);
    font-size: 1rem;
    color: var(--muted);
  }

  .brand {
    display: flex;
    align-items: baseline;
    gap: clamp(16px, 3vw, 46px);
    min-width: 0;
  }

  .mark {
    color: var(--ivory);
    font-weight: 700;
    letter-spacing: 0.34em;
  }

  .name {
    white-space: nowrap;
    overflow: hidden;
    text-overflow: ellipsis;
  }

  nav {
    display: flex;
    align-items: center;
    flex-wrap: wrap;
  }

  .item {
    display: inline-flex;
    align-items: center;
    min-height: 44px;
    padding: 0 2px;
    border: 0;
    background: none;
    color: var(--muted);
  }

  button.item:hover {
    color: var(--ivory);
    text-decoration: underline;
    text-underline-offset: 0.3em;
  }

  button.item[aria-pressed='true'] {
    color: var(--ivory);
  }

  .tick:not(:empty) {
    margin-right: 0.35em;
    color: var(--teal);
  }

  .slash {
    margin: 0 clamp(10px, 1.5vw, 22px);
  }

  @media (max-width: 620px) {
    .name {
      display: none;
    }
  }
</style>
