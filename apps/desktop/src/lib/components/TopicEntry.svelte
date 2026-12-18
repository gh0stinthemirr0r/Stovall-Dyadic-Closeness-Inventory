<script lang="ts">
  import { TOPIC_COUNT, topic, twoDigits } from '$lib/bank';
  import type { EntryTarget, EntryView, Rating, Row } from '$lib/ipc';

  import RatingGroup from './RatingGroup.svelte';

  interface Props {
    view: EntryView;
    /** The unsent six-slot edit. Owned by the shell so a privacy cover can restore it. */
    draft: Row;
    pending: boolean;
    onmove: (target: EntryTarget, ratings: Row) => void;
  }

  let { view, draft = $bindable(), pending, onmove }: Props = $props();

  const partner = $derived(view.phase === 'EntryA' ? 'A' : 'B');
  const current = $derived(topic(view.domain));
  const hasAny = $derived(draft.some((value) => value !== null));
  let confirmSkip = $state(false);

  const WISHES = [
    'How true do you wish this had been for you?',
    'How would your partner rate their own experience?',
    'How true would your partner wish this had been for them?',
  ] as const;

  function set(index: number, value: Rating) {
    const next = [...draft] as Row;
    next[index] = value;
    draft = next;
    confirmSkip = false;
  }

  const onward = $derived<EntryTarget>(
    view.returnToReview || view.domain >= TOPIC_COUNT
      ? { kind: 'review' }
      : { kind: 'domain', id: view.domain + 1 },
  );

  function next() {
    onmove(onward, [...draft] as Row);
  }

  function previous() {
    if (view.domain > 1) onmove({ kind: 'domain', id: view.domain - 1 }, [...draft] as Row);
  }

  /** Skipping moves on with six blanks. Existing values are cleared only after a confirmation. */
  function skip() {
    if (hasAny && !confirmSkip) {
      confirmSkip = true;
      return;
    }
    onmove(onward, [null, null, null, null, null, null]);
  }
</script>

<section class="entry">
  <aside class="context">
    <div class="art-space" aria-hidden="true"></div>
    <p class="kicker num">
      Partner {partner} <span class="slash" aria-hidden="true">/</span>
      {twoDigits(view.domain)} of {TOPIC_COUNT}
    </p>
    <p class="window serif">Last four weeks</p>
    <div class="progress" aria-hidden="true">
      <span style:width={`${(view.domain / TOPIC_COUNT) * 100}%`}></span>
    </div>
  </aside>

  <div class="panel">
    <h1 data-heading tabindex="-1">
      <span class="sr-only">Partner {partner}, topic {view.domain} of {TOPIC_COUNT}.{' '}</span>{current.name}
    </h1>
    <!-- Topics that may not have occurred say so here. Skipping them is expected. -->
    <p class="note" class:occasion={current.note.includes('skip this whole section')}>{current.note}</p>

    <p class="question">How true was this for you over the last four weeks?</p>
    <ul class="anchors num" aria-label="Scale">
      <li><b>0</b> Not at all true</li>
      <li><b>5</b> Partly true</li>
      <li><b>10</b> Completely true</li>
    </ul>

    {#each current.items as item, index (index)}
      <RatingGroup
        legend={item}
        name={`experience-${view.domain}-${index}`}
        value={draft[index] ?? null}
        onchange={(value) => set(index, value)}
      />
    {/each}

    <section class="optional" aria-labelledby="optional-title">
      <h2 id="optional-title" class="kicker">
        Optional <span class="slash" aria-hidden="true">/</span> About the first statement only
      </h2>
      <blockquote>“{current.items[0]}”</blockquote>
      <p class="hint">
        Leave any of these blank. For the last two, answer as your partner would about their own
        experience. For example, if you think they would say 6 for themselves, choose 6.
      </p>
      {#each WISHES as wish, index (index)}
        <RatingGroup
          legend={wish}
          name={`first-${view.domain}-${index}`}
          value={draft[index + 3] ?? null}
          onchange={(value) => set(index + 3, value)}
        />
      {/each}
    </section>

    <footer class="controls">
      {#if confirmSkip}
        <div class="confirm" role="alertdialog" aria-labelledby="skip-question">
          <p id="skip-question">Skip this topic and clear the answers on this screen?</p>
          <div class="actions">
            <button type="button" class="btn btn-secondary" disabled={pending} onclick={skip}>
              Clear and skip
            </button>
            <button type="button" class="btn btn-secondary" onclick={() => (confirmSkip = false)}>
              Keep my answers
            </button>
          </div>
        </div>
      {:else}
        <button type="button" class="btn-text quiet" disabled={pending} onclick={skip}>Skip topic</button>
        <div class="forward">
          {#if !view.returnToReview && view.domain > 1}
            <button type="button" class="btn btn-secondary" disabled={pending} onclick={previous}>
              Previous
            </button>
          {/if}
          <button type="button" class="btn btn-primary next" disabled={pending} onclick={next}>
            {#if view.returnToReview}
              Save and return to review
            {:else if view.domain >= TOPIC_COUNT}
              Review my answers
            {:else}
              Next
            {/if}
          </button>
        </div>
      {/if}
    </footer>
  </div>
</section>

<style>
  .entry {
    position: relative;
    z-index: 1;
    display: grid;
    grid-template-columns: minmax(0, 34fr) minmax(0, 63fr);
    gap: clamp(20px, 3.6vw, 48px);
    align-items: start;
    padding-top: 30px;
  }

  .context {
    position: sticky;
    top: 24px;
  }

  /* The artwork rectangle sits here. See the shell's art layer. */
  .art-space {
    height: clamp(260px, 44vh, 440px);
  }

  .kicker {
    margin-top: 26px;
    font-size: 0.875rem;
  }

  .window {
    margin-top: 10px;
    font-size: 1.75rem;
  }

  .progress {
    margin-top: 18px;
    height: 4px;
    border-radius: 2px;
    background: rgba(160, 196, 206, 0.22);
    overflow: hidden;
  }

  .progress span {
    display: block;
    height: 100%;
    background: var(--teal);
  }

  .panel {
    padding-bottom: 0;
  }

  h1 {
    font-size: clamp(1.9rem, 2.9vw, 2.45rem);
    line-height: 1.2;
  }

  .note {
    margin-top: 10px;
    color: var(--muted);
    font-size: 0.975rem;
  }

  .note.occasion {
    padding: 10px 14px;
    border-left: 3px solid var(--teal);
    border-radius: 0 8px 8px 0;
    background: rgba(98, 214, 199, 0.08);
    color: var(--ivory);
  }

  .question {
    margin-top: 26px;
    font-weight: 500;
  }

  .anchors {
    display: flex;
    justify-content: space-between;
    gap: 6px 18px;
    flex-wrap: wrap;
    max-width: 596px;
    margin-top: 12px;
    color: var(--teal);
    font-size: 0.875rem;
    font-weight: 700;
  }

  .anchors b {
    margin-right: 0.4em;
  }

  .optional {
    margin-top: 34px;
    padding-top: 24px;
    border-top: 1px solid var(--rule-soft);
  }

  .optional .kicker {
    margin: 0;
    font-size: 0.95rem;
    text-transform: none;
    letter-spacing: 0;
  }

  blockquote {
    margin-top: 14px;
    font-family: var(--serif);
    font-size: 1.2rem;
  }

  .hint {
    margin-top: 10px;
    color: var(--muted);
    font-size: 0.95rem;
    max-width: 60ch;
  }

  /* The actions stay in reach while the optional questions scroll behind them. */
  .controls {
    position: sticky;
    bottom: 0;
    z-index: 2;
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    justify-content: space-between;
    gap: 14px 24px;
    margin: 30px calc(-1 * clamp(22px, 3vw, 40px)) 0;
    padding: 18px clamp(22px, 3vw, 40px) 22px;
    background: linear-gradient(180deg, rgba(15, 34, 48, 0) 0, var(--panel) 16px);
    border-radius: 0 0 var(--radius-panel) var(--radius-panel);
  }

  .forward {
    display: flex;
    flex-wrap: wrap;
    gap: 14px;
    margin-left: auto;
  }

  .next {
    min-width: 178px;
  }

  .confirm {
    width: 100%;
  }

  .confirm .actions {
    margin-top: 12px;
  }

  @media (max-width: 960px) {
    .entry {
      grid-template-columns: minmax(0, 1fr);
      padding-top: 8px;
    }

    .context {
      position: static;
    }

    .art-space {
      display: none;
    }

    .kicker {
      margin-top: 12px;
    }

    .window {
      font-size: 1.35rem;
    }
  }

  /* At high zoom or in short windows the actions return to document flow. */
  @media (max-height: 620px), (max-width: 620px) {
    .controls {
      position: static;
    }

    .forward {
      width: 100%;
    }

    .forward :global(.btn) {
      flex: 1 1 auto;
    }
  }
</style>
