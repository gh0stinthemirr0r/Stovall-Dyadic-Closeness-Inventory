<script lang="ts">
  import { TOPIC_COUNT, TOPICS, twoDigits } from '$lib/bank';
  import type { ReviewView, TopicStatus } from '$lib/ipc';

  interface Props {
    view: ReviewView;
    pending: boolean;
    onedit: (domain: number) => void;
    onfinish: () => void;
  }

  let { view, pending, onedit, onfinish }: Props = $props();

  const partner = $derived(view.phase === 'ReviewA' ? 'A' : 'B');
  const summary = $derived(view.summary);

  const STATUS: Record<TopicStatus, string> = {
    complete: 'All three experience ratings present',
    partial: 'Some left blank',
    blank: 'Left blank',
  };
</script>

<section class="review" aria-labelledby="review-title">
  <div class="panel">
    <p class="kicker">Partner {partner} <span class="slash" aria-hidden="true">/</span> Only you see this</p>
    <h1 id="review-title" data-heading tabindex="-1">Your private summary.</h1>

    <div class="figures">
      <div class="figure">
        <p class="label">Your personal average</p>
        {#if summary.average}
          <p class="value serif num">{summary.average}</p>
          <p class="caption">Out of 10, across your {summary.completeCount} complete topics.</p>
        {:else}
          <p class="value withheld serif">Not shown</p>
          <p class="caption">
            An average appears when {summary.minimumForAverage} topics have all three experience ratings. You
            have {summary.completeCount}. Leaving topics blank is always fine.
          </p>
        {/if}
      </div>
      <div class="figure">
        <p class="label">Coverage</p>
        <p class="value serif num">{summary.completeCount} <span class="of">of {TOPIC_COUNT}</span></p>
        <p class="caption">Topics with all three experience ratings. Optional answers do not count here.</p>
      </div>
    </div>

    <h2 class="list-title">Your topics</h2>
    <ol class="topics">
      {#each TOPICS as entry (entry.id)}
        {@const status = summary.topics[entry.id - 1] ?? 'blank'}
        <li>
          <span class="index num" aria-hidden="true">{twoDigits(entry.id)}</span>
          <span class="name">{entry.name}</span>
          <span class="status" data-status={status}>
            <span class="glyph" aria-hidden="true"></span>{STATUS[status]}
          </span>
          <button type="button" class="btn-text edit" disabled={pending} onclick={() => onedit(entry.id)}>
            Edit<span class="sr-only"> topic {entry.id}, {entry.name}</span>
          </button>
        </li>
      {/each}
    </ol>

    <div class="close">
      {#if partner === 'A'}
        <p class="warning">After handoff, you cannot reopen your answers.</p>
        <button type="button" class="btn btn-primary" disabled={pending} onclick={onfinish}>
          Confirm handoff
        </button>
      {:else}
        <p class="warning">
          Finish your turn to decide separately about sharing. After that, you cannot reopen your answers.
        </p>
        <button type="button" class="btn btn-primary" disabled={pending} onclick={onfinish}>
          Finish my turn
        </button>
      {/if}
    </div>
  </div>

  <!-- A static detail of the atrium stone. Identical for either person. -->
  <div class="stone" aria-hidden="true"></div>
</section>

<style>
  .review {
    position: relative;
    z-index: 1;
    display: grid;
    grid-template-columns: minmax(0, 880px) minmax(0, 1fr);
    gap: clamp(20px, 4vw, 56px);
    padding-top: 30px;
  }

  h1 {
    margin-top: 12px;
    font-size: clamp(1.9rem, 3vw, 2.5rem);
  }

  .figures {
    display: grid;
    grid-template-columns: repeat(2, minmax(0, 1fr));
    gap: 18px;
    margin-top: 26px;
  }

  .figure {
    padding: 18px 20px;
    border-radius: 12px;
    background: rgba(9, 20, 30, 0.5);
    border: 1px solid var(--rule-soft);
  }

  .label {
    font-weight: 700;
    font-size: 0.95rem;
  }

  .value {
    margin-top: 4px;
    font-variant-numeric: lining-nums;
    font-size: 2.6rem;
    line-height: 1.15;
    color: var(--teal);
  }

  .value.withheld {
    font-size: 1.6rem;
    line-height: 1.9;
    color: var(--ivory);
  }

  .of {
    font-size: 1.2rem;
    color: var(--muted);
  }

  .caption {
    margin-top: 4px;
    font-size: 0.925rem;
    color: var(--muted);
  }

  .list-title {
    margin-top: 30px;
    font-size: 1.35rem;
  }

  .topics {
    margin-top: 10px;
    border-top: 1px solid var(--rule-soft);
  }

  .topics li {
    display: grid;
    grid-template-columns: 2.4em minmax(0, 1.25fr) minmax(0, 1.35fr) auto;
    gap: 4px 14px;
    align-items: center;
    min-height: 48px;
    border-bottom: 1px solid var(--rule-soft);
  }

  .index {
    color: var(--dim);
    font-size: 0.9rem;
  }

  .status {
    display: inline-flex;
    align-items: center;
    gap: 9px;
    color: var(--muted);
    font-size: 0.95rem;
  }

  /* Shape as well as color: filled, half and open. */
  .glyph {
    flex: none;
    width: 11px;
    height: 11px;
    border-radius: 50%;
    border: 2px solid var(--dim);
  }

  [data-status='complete'] .glyph {
    background: var(--teal);
    border-color: var(--teal);
  }

  [data-status='partial'] .glyph {
    background: linear-gradient(90deg, var(--dim) 50%, transparent 50%);
  }

  .edit {
    padding: 0 6px;
  }

  .close {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    justify-content: space-between;
    gap: 16px 28px;
    margin-top: 28px;
  }

  .warning {
    flex: 1 1 280px;
    color: var(--ivory);
    font-weight: 500;
  }

  .stone {
    min-height: 320px;
    border-radius: var(--radius-panel);
    background:
      radial-gradient(90% 60% at 30% 20%, rgba(98, 214, 199, 0.07), transparent 70%),
      radial-gradient(80% 70% at 75% 85%, rgba(242, 163, 120, 0.06), transparent 70%),
      repeating-linear-gradient(104deg, rgba(160, 196, 206, 0.035) 0 1px, transparent 1px 13px),
      linear-gradient(160deg, #0d1c28, #08121b);
    border: 1px solid var(--rule-soft);
  }

  @media (max-width: 1080px) {
    .review {
      grid-template-columns: minmax(0, 1fr);
    }

    .stone {
      display: none;
    }
  }

  @media (max-width: 640px) {
    .figures {
      grid-template-columns: minmax(0, 1fr);
    }

    .topics li {
      grid-template-columns: 2.2em minmax(0, 1fr) auto;
      padding: 8px 0;
    }

    .status {
      grid-column: 2 / 3;
      grid-row: 2;
    }

    .edit {
      grid-row: 1 / 3;
      grid-column: 3;
    }
  }
</style>
