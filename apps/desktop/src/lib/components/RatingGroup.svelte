<script lang="ts">
  import type { Rating } from '$lib/ipc';

  interface Props {
    /** The statement or question, shown as the group's legend. */
    legend: string;
    /** Unique radio group name on the page. */
    name: string;
    value: Rating;
    onchange: (value: Rating) => void;
  }

  let { legend, name, value, onchange }: Props = $props();

  const OPTIONS = [0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10] as const;
  const ANCHORS: Partial<Record<number, string>> = {
    0: 'not at all true',
    5: 'partly true',
    10: 'completely true',
  };
</script>

<!-- Native radios keep native behavior: Tab moves between groups, arrow keys
     change the selection, Space selects. Choosing a number never moves on. -->
<fieldset class="rating">
  <legend>{legend}</legend>
  <div class="row">
    <div class="scale">
      {#each OPTIONS as option (option)}
        <label class="pill">
          <input
            type="radio"
            {name}
            value={option}
            checked={value === option}
            onchange={() => onchange(option)}
          />
          <span class="face">
            {option}{#if ANCHORS[option]}<span class="sr-only">, {ANCHORS[option]}</span>{/if}
          </span>
        </label>
      {/each}
    </div>
    <button
      type="button"
      class="btn-text clear"
      disabled={value === null}
      onclick={() => onchange(null)}
    >
      Clear<span class="sr-only"> answer: {legend}</span>
    </button>
  </div>
  <p class="state num" aria-live="off">{value === null ? 'No answer' : `Answer ${value}`}</p>
</fieldset>

<style>
  .rating {
    margin-top: 22px;
  }

  legend {
    font-size: 1.0625rem;
    line-height: 1.4;
  }

  .row {
    display: flex;
    align-items: center;
    gap: 6px 22px;
    margin-top: 12px;
  }

  .scale {
    display: grid;
    grid-template-columns: repeat(11, minmax(0, 1fr));
    gap: 8px;
    flex: 1 1 auto;
    max-width: 596px;
  }

  .pill {
    position: relative;
    display: block;
    cursor: pointer;
  }

  .pill input {
    position: absolute;
    inset: 0;
    width: 100%;
    height: 100%;
    margin: 0;
    opacity: 0;
    cursor: pointer;
  }

  .face {
    display: grid;
    place-items: center;
    min-height: 44px;
    border-radius: var(--radius);
    background: var(--pill);
    border: 2px solid transparent;
    font-weight: 700;
    font-size: 0.975rem;
    font-variant-numeric: tabular-nums;
  }

  .pill:hover .face {
    background: #25425a;
  }

  /* Selection is shown by fill, by a heavier outline shape and by the text below. */
  .pill input:checked + .face {
    background: var(--teal);
    color: var(--teal-ink);
    border-color: var(--teal);
    box-shadow: inset 0 -4px 0 rgba(8, 34, 42, 0.55);
  }

  .pill input:focus-visible + .face {
    outline: 3px solid var(--ivory);
    outline-offset: 3px;
  }

  .clear {
    flex: 0 0 auto;
    padding: 0 4px;
  }

  .state {
    margin-top: 6px;
    font-size: 0.85rem;
    color: var(--dim);
  }

  /* At narrow widths the scale wraps into rows of six and five, in numeric order. */
  @media (max-width: 620px) {
    .row {
      flex-wrap: wrap;
    }

    .scale {
      grid-template-columns: repeat(6, minmax(0, 1fr));
      flex-basis: 100%;
    }
  }

  @media (forced-colors: active) {
    .face {
      border-color: ButtonText;
    }

    .pill input:checked + .face {
      background: Highlight;
      color: HighlightText;
      outline: 3px solid Highlight;
      outline-offset: 2px;
    }
  }
</style>
