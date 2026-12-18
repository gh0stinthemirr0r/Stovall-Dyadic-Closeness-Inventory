<script lang="ts">
  import type { Paper, ReportData, ReportTable } from '$lib/ipc';

  interface Props {
    /** The narrow report object from Rust. The PDF is laid out from this same data. */
    report: ReportData;
    paper: Paper;
  }

  let { report, paper }: Props = $props();
</script>

{#snippet section(table: ReportTable)}
  <h3>{table.heading}</h3>
  <table>
    <thead>
      <tr>
        {#each table.columns as column, index (index)}
          <th scope="col">{column}</th>
        {/each}
      </tr>
    </thead>
    <tbody>
      {#each table.rows as row, rowIndex (rowIndex)}
        <tr>
          {#each row as cell, index (index)}
            {#if index === 0}
              <th scope="row">{cell}</th>
            {:else}
              <td class="num">{cell}</td>
            {/if}
          {/each}
        </tr>
      {/each}
    </tbody>
  </table>
  <p class="note">{table.note}</p>
{/snippet}

<!-- Dark text on ivory, with explicit A and B labels. Semantic, keyboard
     reachable and built from approved report data. Never a capture of the
     window or the artwork. The sheet scrolls, so it takes keyboard focus. -->
<!-- svelte-ignore a11y_no_noninteractive_tabindex -->
<article class="sheet" class:a4={paper === 'A4'} aria-label="Preview of the PDF content" tabindex="0">
  <p class="top">
    <span class="kicker">{report.kicker}</span>
    <span class="status">{report.status}</span>
  </p>
  <h2>{report.title}</h2>
  <p class="subtitle">{report.subtitle}</p>

  <dl class="cards">
    {#each report.cards as card (card.label)}
      <div>
        <dt>{card.label}</dt>
        <dd>
          <span class="figure num" class:withheld={!card.value}>{card.value ?? 'Not shown'}</span>
          <span class="caption">{card.caption}</span>
        </dd>
      </div>
    {/each}
  </dl>

  {#if report.partner}{@render section(report.partner)}{/if}
  {#if report.comparisons}{@render section(report.comparisons)}{/if}

  <p class="closing">{report.closing}</p>
  <p class="foot">
    <span>{report.footer}</span>
    <span>{paper === 'A4' ? 'A4' : 'US Letter'}</span>
  </p>
</article>

<style>
  .sheet {
    container-type: inline-size;
    width: 100%;
    max-width: 520px;
    aspect-ratio: 8.5 / 11;
    overflow: auto;
    padding: 7.2% 7.6%;
    border-radius: 4px;
    background: var(--paper);
    color: var(--ink);
    font-size: 0.8rem;
    line-height: 1.45;
    box-shadow: 0 24px 60px rgba(0, 0, 0, 0.45);
  }

  .sheet.a4 {
    aspect-ratio: 210 / 297;
  }

  .sheet:focus-visible {
    outline: 3px solid var(--teal);
    outline-offset: 4px;
  }

  .top {
    display: flex;
    justify-content: space-between;
    gap: 12px;
    padding-bottom: 0.9em;
    border-bottom: 1px solid #cfdcdc;
    font-size: 0.72em;
    font-weight: 700;
    letter-spacing: 0.22em;
    text-transform: uppercase;
  }

  .kicker {
    color: var(--ink-teal);
    font-size: inherit;
    letter-spacing: inherit;
  }

  .status {
    color: var(--ink-soft);
  }

  h2 {
    margin-top: 0.75em;
    font-size: 2.1em;
    line-height: 1.15;
    color: var(--ink);
  }

  .subtitle {
    margin-top: 0.35em;
    color: var(--ink-soft);
    font-size: 0.95em;
  }

  .cards {
    display: grid;
    grid-template-columns: repeat(2, minmax(0, 1fr));
    gap: 1em;
    margin-top: 1.3em;
    padding: 1.1em 1.2em;
    background: #e6f2ee;
  }

  dt {
    font-weight: 700;
  }

  .figure {
    display: block;
    font-family: var(--serif);
    font-variant-numeric: lining-nums;
    font-size: 2.1em;
    line-height: 1.25;
    color: var(--ink-teal);
  }

  .figure.withheld {
    font-size: 1.3em;
    line-height: 2;
    color: var(--ink);
  }

  .caption {
    display: block;
    color: var(--ink-soft);
    font-size: 0.92em;
  }

  h3 {
    margin: 1.5em 0 0;
    font-family: var(--serif);
    font-weight: 400;
    font-size: 1.4em;
    color: var(--ink);
  }

  table {
    width: 100%;
    margin-top: 0.7em;
    border-collapse: collapse;
  }

  thead th {
    padding: 0.5em 0.7em;
    background: var(--ink);
    color: #fff;
    font-weight: 700;
    text-align: right;
  }

  thead th:first-child,
  tbody th {
    text-align: left;
  }

  tbody th,
  tbody td {
    padding: 0.5em 0.7em;
    border-bottom: 1px solid #d3dcdc;
    font-weight: 400;
  }

  tbody td {
    text-align: right;
  }

  tbody tr:nth-child(even) {
    background: #f1f4f1;
  }

  .note,
  .closing {
    margin-top: 0.9em;
  }

  .closing {
    padding-top: 1.1em;
    border-top: 1px solid #cfdcdc;
    margin-top: 1.6em;
  }

  .foot {
    display: flex;
    justify-content: space-between;
    gap: 12px;
    margin-top: 1.6em;
    font-size: 0.85em;
    font-weight: 700;
    color: var(--ink-soft);
  }

  @container (max-width: 380px) {
    .cards {
      grid-template-columns: minmax(0, 1fr);
    }
  }

  @media (forced-colors: active) {
    .sheet {
      border: 1px solid CanvasText;
    }
  }
</style>
