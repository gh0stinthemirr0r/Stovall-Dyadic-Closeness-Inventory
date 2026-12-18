<script lang="ts">
  import type { AuxiliaryView, Partner, PredictionView } from '$lib/ipc';

  interface Props {
    auxiliary: { a: AuxiliaryView; b: AuxiliaryView };
    /** Usable pairs each comparison needs on its own. */
    minimum: number;
  }

  let { auxiliary, minimum }: Props = $props();

  const people: { who: Partner; other: Partner; data: AuxiliaryView }[] = $derived([
    { who: 'A', other: 'B', data: auxiliary.a },
    { who: 'B', other: 'A', data: auxiliary.b },
  ]);
</script>

{#snippet value(text: string | null, n: number)}
  {#if text}
    <span class="num">{text}</span>
  {:else}
    <span class="na">Not shown. {n} of the {minimum} pairs needed.</span>
  {/if}
{/snippet}

{#snippet guesses(label: string, prediction: PredictionView)}
  <tr>
    <th scope="row">{label}<span class="n num">{prediction.n} pairs</span></th>
    <td data-label="Average error">{@render value(prediction.mae, prediction.n)}</td>
    <td data-label="Match out of 10">{@render value(prediction.tenMinusMae, prediction.n)}</td>
  </tr>
{/snippet}

<!-- Optional comparisons. Closed until someone chooses to open them. Each
     direction is separate and carries its own coverage. Overall summaries
     only: no wish or guess for any single topic reaches this component. -->
<details class="comparisons">
  <summary>Wishes and guesses, on the first statement of each topic</summary>

  <p class="lead">
    These compare overall patterns across topics. A match describes numerical agreement only. It cannot show
    that a wish was met, and a guess about a partner does not establish what they want or consent to.
  </p>

  <div class="grid">
    {#each people as person (person.who)}
      <section aria-label={`Partner ${person.who}`}>
        <h3>Partner {person.who}</h3>

        <table>
          <caption>Own experience and wish <span class="n num">{person.data.own.n} pairs</span></caption>
          <tbody>
            <tr>
              <th scope="row">Experienced, on average</th>
              <td>{@render value(person.data.own.actual, person.data.own.n)}</td>
            </tr>
            <tr>
              <th scope="row">Wished for, on average</th>
              <td>{@render value(person.data.own.ideal, person.data.own.n)}</td>
            </tr>
            <tr>
              <th scope="row">
                Wish gap
                <span class="n">Desired minus experienced. Above zero means wanting more.</span>
              </th>
              <td>{@render value(person.data.own.signed, person.data.own.n)}</td>
            </tr>
            <tr>
              <th scope="row">Typical distance between the two</th>
              <td>{@render value(person.data.own.mismatch, person.data.own.n)}</td>
            </tr>
            <tr>
              <th scope="row">Match out of 10</th>
              <td>{@render value(person.data.own.fit, person.data.own.n)}</td>
            </tr>
          </tbody>
        </table>

        <table class="guess">
          <caption>Partner {person.who}’s guesses about Partner {person.other}</caption>
          <thead>
            <tr>
              <th scope="col"><span class="sr-only">Guess</span></th>
              <th scope="col">Average error</th>
              <th scope="col">Match out of 10</th>
            </tr>
          </thead>
          <tbody>
            {@render guesses(`About ${person.other}’s experience`, person.data.predictNow)}
            {@render guesses(`About ${person.other}’s wishes`, person.data.predictIdeal)}
          </tbody>
        </table>
      </section>
    {/each}
  </div>
</details>

<style>
  .comparisons {
    margin-top: 30px;
    border-top: 1px solid var(--rule);
    border-bottom: 1px solid var(--rule);
  }

  summary {
    display: flex;
    align-items: center;
    min-height: 56px;
    cursor: pointer;
    font-weight: 700;
    color: var(--teal);
  }

  .lead {
    max-width: 70ch;
    color: var(--muted);
    font-size: 0.975rem;
  }

  .grid {
    display: grid;
    grid-template-columns: repeat(2, minmax(0, 1fr));
    gap: 20px clamp(24px, 4vw, 60px);
    margin: 20px 0 26px;
  }

  h3 {
    font-family: var(--serif);
    font-weight: 400;
    font-size: 1.35rem;
    margin: 0;
  }

  table {
    width: 100%;
    margin-top: 14px;
    border-collapse: collapse;
  }

  caption {
    padding-bottom: 6px;
    text-align: left;
    font-size: 0.85rem;
    font-weight: 700;
    letter-spacing: 0.03em;
    text-transform: uppercase;
    color: var(--muted);
  }

  th,
  td {
    padding: 9px 0;
    border-top: 1px solid var(--rule-soft);
    vertical-align: top;
  }

  tbody th {
    text-align: left;
    font-weight: 400;
    padding-right: 14px;
  }

  td {
    text-align: right;
    font-size: 1.05rem;
  }

  thead th {
    border: 0;
    padding: 0 0 4px 12px;
    text-align: right;
    font-size: 0.8rem;
    font-weight: 500;
    color: var(--dim);
  }

  .n {
    display: block;
    font-size: 0.82rem;
    font-weight: 400;
    letter-spacing: 0;
    text-transform: none;
    color: var(--dim);
  }

  caption .n {
    display: inline;
    margin-left: 0.6em;
  }

  .na {
    font-size: 0.875rem;
    color: var(--muted);
  }

  @media (max-width: 860px) {
    .grid {
      grid-template-columns: minmax(0, 1fr);
    }
  }
</style>
