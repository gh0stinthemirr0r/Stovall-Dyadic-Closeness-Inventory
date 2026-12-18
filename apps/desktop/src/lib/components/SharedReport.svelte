<script lang="ts">
  import { TOPIC_COUNT, topic as topicOf, twoDigits } from '$lib/bank';
  import type { Notice, ResultsView } from '$lib/ipc';

  import ComparisonDetails from './ComparisonDetails.svelte';
  import TopicTable from './TopicTable.svelte';

  interface Props {
    view: ResultsView;
    pending: boolean;
    /** The topic the pair chose to look at, if any. */
    topic: number | null;
    ontopic: (id: number | null) => void;
    onfinish: () => void;
    onexport: () => void;
  }

  let { view, pending, topic, ontopic, onfinish, onexport }: Props = $props();

  const results = $derived(view.results);
  const profile = $derived(results.profile);
  const chosen = $derived(topic ? topicOf(topic) : null);
  let exploring = $state(false);

  const NOTICES: Record<Notice, string> = {
    pdfSaved: 'The PDF was saved. This app cannot recall or delete that copy.',
    noPdfSaved: 'No PDF was saved.',
    saveFailed: 'The PDF could not be saved. Nothing was written.',
    saveMayBePartial: 'The PDF could not be saved completely. A partial file may remain in the folder you chose.',
  };

  // Withheld values are stated in words. A missing measure is never shown as zero.
  const NA = 'Not available';
</script>

{#snippet figure(value: string | null, who?: 'a' | 'b')}
  {#if value}
    <span class="num value" class:a={who === 'a'} class:b={who === 'b'}>{value}</span>
  {:else}
    <span class="na">{NA}</span>
  {/if}
{/snippet}

<section class="results" aria-labelledby="results-title">
  <header>
    <h1 id="results-title" data-heading tabindex="-1">Your two perspectives</h1>
    <p class="sub num">
      Four weeks <span class="slash" aria-hidden="true">/</span>
      {profile.n} shared {profile.n === 1 ? 'topic' : 'topics'}
      <span class="slash" aria-hidden="true">/</span> Scores out of 10
    </p>
    <!-- A solid line for A and a paired line for B, always with the letters. -->
    <ul class="legend" aria-label="Legend">
      <li><span class="line solid" aria-hidden="true"></span>Partner A</li>
      <li><span class="line paired" aria-hidden="true"></span>Partner B</li>
    </ul>
  </header>

  {#if view.notice}
    <p class="notice" role="status">{NOTICES[view.notice]}</p>
  {/if}

  <div class="summary-wrap">
    <table class="summary">
      <caption class="sr-only">Summary of both perspectives</caption>
      <thead>
        <tr>
          <th scope="col">Measure</th>
          <th scope="col">A</th>
          <th scope="col">B</th>
          <th scope="col">Pair</th>
        </tr>
      </thead>
      <tbody>
        <tr>
          <th scope="row">
            Felt emotional closeness
            <span class="detail">Topic 1 on its own, three statements each</span>
          </th>
          <td data-label="A">{@render figure(results.feltCloseness.a, 'a')}</td>
          <td data-label="B">{@render figure(results.feltCloseness.b, 'b')}</td>
          <td data-label="Pair">{@render figure(results.feltCloseness.pair)}</td>
        </tr>
        <tr>
          <th scope="row">
            Individual averages
            <span class="detail num">
              A across {results.individual.a.n} of {TOPIC_COUNT} topics, B across {results.individual.b.n}
            </span>
          </th>
          <td data-label="A">{@render figure(results.individual.a.mean, 'a')}</td>
          <td data-label="B">{@render figure(results.individual.b.mean, 'b')}</td>
          <td data-label="Pair"><span aria-hidden="true">—</span><span class="sr-only">Does not apply</span></td>
        </tr>
        <tr>
          <th scope="row">
            Matched profile averages
            <span class="detail num">On the {profile.n} topics you both completed</span>
          </th>
          <td data-label="A">{@render figure(profile.a, 'a')}</td>
          <td data-label="B">{@render figure(profile.b, 'b')}</td>
          <td data-label="Pair">{@render figure(profile.pair)}</td>
        </tr>
      </tbody>
    </table>

    {#if profile.pair}
      <p class="gaps num">
        <span>Average gap within topics <b>{profile.meanDomainGap}</b></span>
        <span class="slash" aria-hidden="true">/</span>
        <span>Difference between matched means <b>{profile.differenceOfMeans}</b></span>
      </p>
    {:else}
      <p class="gaps withheld">
        The matched comparison is not shown. It needs {results.minimumMatched} topics completed by both of
        you, and this session has {profile.n}.
      </p>
    {/if}
  </div>

  <div class="explain">
    <p>
      <strong>Feeling close</strong> is the first topic alone. <strong>The profile</strong> averages every
      topic, and the matched row uses only the topics you both completed, so the two of you are compared on
      the same ground. An individual average needs {results.minimumMatched} complete topics of your own.
    </p>
    <p>
      The gap within topics is the typical distance between you on one topic. The difference between matched
      means compares your two overall averages, where gaps in opposite directions can cancel.
    </p>
  </div>

  <div class="prompt panel">
    <div class="prompt-text">
      {#if chosen}
        <p class="kicker num">
          {twoDigits(chosen.id)} <span class="slash" aria-hidden="true">/</span> {chosen.name}
        </p>
        <p class="serif question">{chosen.prompt}</p>
      {:else}
        <p class="kicker">A place to start</p>
        <p class="serif question">Choose a topic that matters to either of you to see a question to ask.</p>
      {/if}
    </div>
    {#if chosen}
      <div class="step">
        <button
          type="button"
          class="btn-text"
          disabled={chosen.id <= 1}
          onclick={() => ontopic(chosen.id - 1)}
        >
          Previous<span class="sr-only"> topic</span>
        </button>
        <button
          type="button"
          class="btn-text"
          disabled={chosen.id >= TOPIC_COUNT}
          onclick={() => ontopic(chosen.id + 1)}
        >
          Next<span class="sr-only"> topic</span>
        </button>
      </div>
    {/if}
    <button
      type="button"
      class="btn btn-secondary"
      aria-expanded={exploring}
      aria-controls="all-topics"
      onclick={() => (exploring = !exploring)}
    >
      {exploring ? 'Hide topics' : 'Explore all topics'}
    </button>
  </div>

  <div id="all-topics" hidden={!exploring}>
    {#if exploring}
      <TopicTable domains={results.domains} selected={topic} onselect={ontopic} />
      <ComparisonDetails auxiliary={results.auxiliary} minimum={results.minimumMatched} />
    {/if}
  </div>

  <footer class="finish">
    <div class="actions">
      <button type="button" class="btn btn-primary" onclick={onfinish}>
        {view.notice === 'pdfSaved' ? 'Finish' : 'Finish without saving'}
      </button>
      {#if view.canExport}
        <button type="button" class="btn btn-secondary" disabled={pending} onclick={onexport}>
          Review PDF options
        </button>
      {/if}
    </div>
    <p class="safety">No score can establish safety.</p>
  </footer>
  {#if !view.canExport}
    <p class="fineprint">
      A PDF is not offered because neither shared summary value is available in this session.
    </p>
  {/if}
</section>

<style>
  .results {
    position: relative;
    z-index: 1;
    padding-top: clamp(22px, 4.5vh, 46px);
  }

  header,
  .summary-wrap,
  .explain {
    width: min(100%, 66%);
  }

  h1 {
    font-size: clamp(2.1rem, 3.5vw, 3rem);
    line-height: 1.15;
  }

  .sub {
    margin-top: 10px;
    color: var(--muted);
  }

  .legend {
    display: flex;
    flex-wrap: wrap;
    gap: 6px 26px;
    margin-top: 14px;
    font-size: 0.925rem;
    color: var(--muted);
  }

  .legend li {
    display: inline-flex;
    align-items: center;
    gap: 10px;
  }

  .line {
    width: 30px;
    height: 8px;
  }

  .line.solid {
    border-top: 3px solid var(--teal);
    margin-top: 5px;
  }

  .line.paired {
    border-top: 2px solid var(--copper);
    border-bottom: 2px solid var(--copper);
    height: 8px;
  }

  .notice {
    margin-top: 20px;
    color: var(--ivory);
  }

  .summary-wrap {
    margin-top: clamp(20px, 3.4vh, 34px);
  }

  table {
    width: 100%;
    border-collapse: collapse;
  }

  thead th {
    padding: 0 12px 12px;
    font-size: 0.85rem;
    font-weight: 700;
    letter-spacing: 0.03em;
    text-transform: uppercase;
    color: var(--muted);
    text-align: left;
  }

  tbody th,
  tbody td {
    padding: 15px 12px;
    border-top: 1px solid var(--rule);
    text-align: left;
    vertical-align: middle;
  }

  tbody th {
    font-weight: 400;
    font-size: 1.0625rem;
    width: 56%;
  }

  .detail {
    display: block;
    margin-top: 2px;
    font-size: 0.85rem;
    color: var(--dim);
  }

  .value {
    font-size: 1.3rem;
    font-weight: 700;
    color: var(--ivory);
  }

  .value.a {
    color: var(--teal);
  }

  .value.b {
    color: var(--copper);
  }

  .na {
    font-size: 0.925rem;
    color: var(--muted);
  }

  .gaps {
    margin-top: 6px;
    padding: 12px 12px 0;
    border-top: 1px solid var(--rule);
    font-size: 0.95rem;
    font-weight: 700;
    color: var(--muted);
  }

  .gaps b {
    margin-left: 0.5em;
    color: var(--ivory);
  }

  .gaps.withheld {
    font-weight: 400;
  }

  .explain {
    display: grid;
    gap: 8px;
    margin-top: 20px;
    padding: 0 12px;
    font-size: 0.95rem;
    color: var(--muted);
  }

  .explain strong {
    color: var(--ivory);
    font-weight: 700;
  }

  .prompt {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    justify-content: space-between;
    gap: 18px 30px;
    margin-top: clamp(22px, 3.6vh, 34px);
    padding: 26px clamp(20px, 2.6vw, 34px);
    border-radius: 12px;
  }

  .prompt-text {
    flex: 1 1 320px;
  }

  .prompt .kicker {
    font-size: 0.85rem;
  }

  .question {
    margin-top: 8px;
    font-size: clamp(1.25rem, 1.9vw, 1.55rem);
    line-height: 1.35;
  }

  .step {
    display: flex;
    gap: 22px;
  }

  .finish {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    justify-content: space-between;
    gap: 16px 30px;
    margin-top: clamp(24px, 4vh, 40px);
  }

  .safety,
  .fineprint {
    color: var(--muted);
    font-size: 0.975rem;
  }

  .fineprint {
    margin-top: 14px;
  }

  @media (max-width: 960px) {
    header,
    .summary-wrap,
    .explain {
      width: 100%;
    }
  }

  /* Compact widths: each row becomes a labeled block. */
  @media (max-width: 620px) {
    .summary thead {
      display: none;
    }

    .summary tbody tr {
      display: grid;
      grid-template-columns: repeat(3, minmax(0, 1fr));
      border-top: 1px solid var(--rule);
      padding: 12px 0;
    }

    .summary tbody th {
      grid-column: 1 / -1;
      width: auto;
      border: 0;
      padding: 0 0 8px;
    }

    .summary tbody td {
      border: 0;
      padding: 0;
    }

    .summary tbody td::before {
      content: attr(data-label);
      display: block;
      font-size: 0.8rem;
      font-weight: 700;
      letter-spacing: 0.03em;
      text-transform: uppercase;
      color: var(--dim);
    }

    .gaps,
    .explain {
      padding-left: 0;
      padding-right: 0;
    }

    .finish .actions,
    .finish .actions :global(.btn) {
      width: 100%;
    }
  }
</style>
