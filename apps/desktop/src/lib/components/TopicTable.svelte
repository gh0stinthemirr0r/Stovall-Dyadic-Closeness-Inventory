<script lang="ts">
  import { TOPICS, twoDigits } from '$lib/bank';
  import type { ComparisonView } from '$lib/ipc';

  interface Props {
    /** Twelve entries in instrument order. The order never depends on the ratings. */
    domains: ComparisonView[];
    selected: number | null;
    onselect: (id: number | null) => void;
  }

  let { domains, selected, onselect }: Props = $props();

  const NA = 'Not available';
  const SAFETY_TOPIC = 3;
</script>

<section class="topics" aria-labelledby="topics-title">
  <h2 id="topics-title">All twelve topics</h2>
  <p class="lead">
    Choose any topic to see its question. The order is the order of the questionnaire. A smaller gap is not
    a better result, and a difference can be welcome.
  </p>

  <table>
    <caption class="sr-only">Topic averages for both people, with midpoint and gap</caption>
    <thead>
      <tr>
        <th scope="col">Topic</th>
        <th scope="col">A</th>
        <th scope="col">B</th>
        <th scope="col">Midpoint</th>
        <th scope="col">Gap</th>
      </tr>
    </thead>
    <tbody>
      {#each TOPICS as entry (entry.id)}
        {@const row = domains[entry.id - 1]}
        <tr class:selected={selected === entry.id}>
          <th scope="row">
            <button
              type="button"
              class="choose"
              aria-pressed={selected === entry.id}
              onclick={() => onselect(selected === entry.id ? null : entry.id)}
            >
              <span class="index num" aria-hidden="true">{twoDigits(entry.id)}</span>
              <span>{entry.name}</span>
            </button>
            {#if entry.id === SAFETY_TOPIC}
              <span class="aside">Read on its own. No average can stand in for it.</span>
            {/if}
          </th>
          {#each [['A', row?.a], ['B', row?.b], ['Midpoint', row?.pair], ['Gap', row?.gap]] as [label, value] (label)}
            <td data-label={label}>
              {#if value}<span class="num">{value}</span>{:else}<span class="na">{NA}</span>{/if}
            </td>
          {/each}
        </tr>
      {/each}
    </tbody>
  </table>
</section>

<style>
  .topics {
    margin-top: 34px;
  }

  h2 {
    font-size: 1.7rem;
  }

  .lead {
    margin-top: 8px;
    max-width: 68ch;
    color: var(--muted);
    font-size: 0.975rem;
  }

  table {
    width: 100%;
    margin-top: 18px;
    border-collapse: collapse;
  }

  thead th {
    padding: 0 12px 10px;
    font-size: 0.85rem;
    font-weight: 700;
    letter-spacing: 0.03em;
    text-transform: uppercase;
    color: var(--muted);
    text-align: right;
  }

  thead th:first-child {
    text-align: left;
  }

  tbody th,
  tbody td {
    padding: 6px 12px;
    border-top: 1px solid var(--rule-soft);
    vertical-align: middle;
  }

  tbody td {
    text-align: right;
    font-size: 1.05rem;
  }

  tbody th {
    text-align: left;
    font-weight: 400;
  }

  tr.selected {
    background: rgba(98, 214, 199, 0.07);
  }

  .choose {
    display: inline-flex;
    align-items: center;
    gap: 14px;
    min-height: 44px;
    padding: 0;
    border: 0;
    background: none;
    text-align: left;
  }

  .choose:hover {
    color: var(--teal);
  }

  .choose[aria-pressed='true'] {
    color: var(--teal);
    font-weight: 700;
    text-decoration: underline;
    text-underline-offset: 0.3em;
  }

  .index {
    color: var(--dim);
    font-size: 0.9rem;
  }

  .aside {
    display: block;
    margin: -6px 0 6px 2.35em;
    font-size: 0.85rem;
    color: var(--dim);
  }

  .na {
    font-size: 0.9rem;
    color: var(--muted);
  }

  /* Compact widths: each wide row becomes a labeled topic block. */
  @media (max-width: 720px) {
    thead {
      display: none;
    }

    tbody tr {
      display: grid;
      grid-template-columns: repeat(4, minmax(0, 1fr));
      padding: 8px 0 12px;
      border-top: 1px solid var(--rule-soft);
    }

    tbody th {
      grid-column: 1 / -1;
      border: 0;
      padding: 0;
    }

    tbody td {
      border: 0;
      padding: 0;
      text-align: left;
    }

    tbody td::before {
      content: attr(data-label);
      display: block;
      font-size: 0.78rem;
      font-weight: 700;
      letter-spacing: 0.03em;
      text-transform: uppercase;
      color: var(--dim);
    }
  }
</style>
