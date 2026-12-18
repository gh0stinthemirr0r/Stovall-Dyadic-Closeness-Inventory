<script lang="ts">
  import { topic as topicOf, twoDigits } from '$lib/bank';
  import type { ExportView, ExportVote, Paper } from '$lib/ipc';

  import ReportPreview from './ReportPreview.svelte';

  interface Props {
    /** Any step except the neutral handoff, which has its own screen. */
    step: Exclude<ExportView, { step: 'pass' }>;
    pending: boolean;
    onscope: (partnerAverages: boolean, domains: number[], paper: Paper) => void;
    onchoose: () => void;
    onfreeze: () => void;
    onvote: (vote: ExportVote) => void;
    oncancel: () => void;
    onsave: () => void;
  }

  let { step, pending, onscope, onchoose, onfreeze, onvote, oncancel, onsave }: Props = $props();

  const proposal = $derived('proposal' in step ? step.proposal : null);

  // Proposing: extras start off and there is no "include everything" action.
  let choosing = $state(false);

  function setPartner(checked: boolean) {
    if (proposal) onscope(checked, proposal.domains, proposal.paper);
  }

  function setChoosing(checked: boolean) {
    choosing = checked;
    if (!checked && proposal && proposal.domains.length > 0) onscope(proposal.partnerAverages, [], proposal.paper);
  }

  function toggleDomain(id: number, checked: boolean) {
    if (!proposal) return;
    const next = checked ? [...proposal.domains, id] : proposal.domains.filter((d) => d !== id);
    onscope(proposal.partnerAverages, next.sort((x, y) => x - y), proposal.paper);
  }

  function setPaper(paper: Paper) {
    if (proposal) onscope(proposal.partnerAverages, proposal.domains, paper);
  }

  // Deciding: nothing is prefilled, least of all from the other person.
  let agree = $state(false);
  let ackPartner = $state(false);
  let ackDomains = $state<number[]>([]);
  let reminder = $state(false);

  const complete = $derived(
    proposal !== null &&
      agree &&
      ackPartner === proposal.partnerAverages &&
      proposal.domains.every((d) => ackDomains.includes(d)),
  );

  function ackDomain(id: number, checked: boolean) {
    ackDomains = checked ? [...ackDomains, id] : ackDomains.filter((d) => d !== id);
  }

  function approve() {
    if (!complete) {
      reminder = true;
      return;
    }
    onvote({ agree: true, ackPartnerAverages: ackPartner, ackDomains: [...ackDomains].sort((x, y) => x - y) });
  }

  function declineVote() {
    onvote({ agree: false, ackPartnerAverages: false, ackDomains: [] });
  }

  const PAPERS: { value: Paper; label: string }[] = [
    { value: 'Letter', label: 'US Letter' },
    { value: 'A4', label: 'A4' },
  ];
</script>

{#snippet warning()}
  <blockquote class="warning">
    Saving is optional. The PDF is a readable, unencrypted private record. If someone knows their own score,
    doubling a shared average and subtracting their score can reveal the other score, subject to rounding. A
    shared or synced folder, a backup or a printed copy may expose it. Either of you can cancel until you
    choose Save PDF. After that, this app cannot recall copies.
  </blockquote>
{/snippet}

{#snippet destination()}
  {#if proposal?.destination}
    <dl class="where">
      <div>
        <dt>Folder</dt>
        <dd class="path">{proposal.destination.displayPath}</dd>
      </div>
      <div>
        <dt>File name</dt>
        <dd class="path">{proposal.destination.fileName}</dd>
      </div>
      <div>
        <dt>Paper</dt>
        <dd>{proposal.paper === 'A4' ? 'A4' : 'US Letter'}, portrait</dd>
      </div>
    </dl>
  {/if}
{/snippet}

<section class="export" aria-labelledby="export-title">
  {#if step.step === 'saving'}
    <div class="column">
      <h1 id="export-title" data-heading tabindex="-1">Saving the PDF.</h1>
      <p class="lead" role="status">One copy is being written to the folder you both approved.</p>
      {#if step.cancellable}
        <div class="actions">
          <button type="button" class="btn btn-secondary" onclick={oncancel}>Cancel PDF</button>
        </div>
      {/if}
    </div>
  {:else if step.step === 'propose'}
    <div class="column">
      <h1 id="export-title" data-heading tabindex="-1">Keep a copy?</h1>
      <p class="lead">Saving is optional. You can finish without it.</p>

      <fieldset class="scope">
        <legend class="sr-only">What the PDF contains</legend>
        <p class="always">
          <span class="box" aria-hidden="true"></span>
          <span>Pair summary only <span class="muted">· always included</span></span>
        </p>
        <label class="check">
          <input
            type="checkbox"
            checked={step.proposal.partnerAverages}
            disabled={pending}
            onchange={(event) => setPartner(event.currentTarget.checked)}
          />
          <span>Add both personal and matched averages</span>
        </label>
        <label class="check">
          <input
            type="checkbox"
            checked={choosing || step.proposal.domains.length > 0}
            disabled={pending}
            onchange={(event) => setChoosing(event.currentTarget.checked)}
          />
          <span>Choose individual topic comparisons</span>
        </label>

        {#if choosing || step.proposal.domains.length > 0}
          <div class="rows">
            <p class="muted small">
              Each row shows both people’s average for that topic. An average of 10 or 0 reveals all three
              answers behind it. Only topics you both completed are listed.
            </p>
            <ul>
              {#each step.eligibleDomains as id (id)}
                <li>
                  <label class="check">
                    <input
                      type="checkbox"
                      checked={step.proposal.domains.includes(id)}
                      disabled={pending}
                      onchange={(event) => toggleDomain(id, event.currentTarget.checked)}
                    />
                    <span><span class="num muted">{twoDigits(id)}</span>&ensp;{topicOf(id).name}</span>
                  </label>
                </li>
              {/each}
            </ul>
          </div>
        {/if}
      </fieldset>

      <fieldset class="paper">
        <legend>Paper size</legend>
        {#each PAPERS as option (option.value)}
          <label class="check">
            <input
              type="radio"
              name="paper"
              value={option.value}
              checked={step.proposal.paper === option.value}
              disabled={pending}
              onchange={() => setPaper(option.value)}
            />
            <span>{option.label}</span>
          </label>
        {/each}
      </fieldset>

      {@render warning()}

      {#if step.proposal.destination}
        {@render destination()}
        <p class="muted small">
          Pick a private folder stored on this device. A folder that looks local can still be synced by other
          software. This app does not remember the folder.
        </p>
        <div class="actions">
          <button type="button" class="btn btn-secondary" disabled={pending} onclick={onfreeze}>
            Continue to private approvals
          </button>
          <button type="button" class="btn btn-secondary" disabled={pending} onclick={oncancel}>Cancel PDF</button>
        </div>
        <p>
          <button type="button" class="btn-text" disabled={pending} onclick={onchoose}>
            Choose a different folder
          </button>
        </p>
      {:else}
        <div class="actions">
          <button type="button" class="btn btn-primary" disabled={pending} onclick={onchoose}>
            Choose a folder
          </button>
          <button type="button" class="btn btn-secondary" disabled={pending} onclick={oncancel}>Cancel PDF</button>
        </div>
      {/if}
    </div>
    <ReportPreview report={step.preview} paper={step.proposal.paper} />
  {:else if step.step === 'decide'}
    <div class="column">
      <p class="kicker">
        Partner {step.partner} <span class="slash" aria-hidden="true">/</span> A private decision
      </p>
      <h1 id="export-title" data-heading tabindex="-1">Look over this report on your own.</h1>
      <p class="lead">
        This is the exact content, paper size and place you are both asked to approve. The next screen looks
        the same whichever you choose.
      </p>

      {@render destination()}
      {@render warning()}

      <div class="acks">
        <label class="check">
          <input type="checkbox" bind:checked={agree} />
          <span>I agree to save this exact report here</span>
        </label>
        {#if step.proposal.partnerAverages}
          <label class="check">
            <input type="checkbox" bind:checked={ackPartner} />
            <span>I agree that it shows each person’s averages</span>
          </label>
        {/if}
        {#each step.proposal.domains as id (id)}
          <label class="check">
            <input
              type="checkbox"
              checked={ackDomains.includes(id)}
              onchange={(event) => ackDomain(id, event.currentTarget.checked)}
            />
            <span>I agree that it shows the row for {topicOf(id).name}</span>
          </label>
        {/each}
      </div>

      {#if reminder && !complete}
        <p class="notice" role="alert">Tick every box to approve, or choose Do not save.</p>
      {/if}

      <div class="actions">
        <button type="button" class="btn btn-secondary" disabled={pending} onclick={approve}>
          Approve this report
        </button>
        <button type="button" class="btn btn-secondary" disabled={pending} onclick={declineVote}>
          Do not save
        </button>
      </div>
      <p class="muted small">
        If you would rather it showed less, choose Do not save. Nobody is told who declined. A shared device
        cannot verify who is holding it.
      </p>
    </div>
    <ReportPreview report={step.preview} paper={step.proposal.paper} />
  {:else}
    <div class="column">
      <h1 id="export-title" data-heading tabindex="-1">You both approved this report.</h1>
      <p class="lead">One copy can be saved now. Nothing has been written yet.</p>
      {@render destination()}
      {@render warning()}
      <div class="actions">
        <button type="button" class="btn btn-secondary" disabled={pending} onclick={onsave}>Save PDF</button>
        <button type="button" class="btn btn-secondary" disabled={pending} onclick={oncancel}>Cancel PDF</button>
      </div>
    </div>
    <ReportPreview report={step.preview} paper={step.proposal.paper} />
  {/if}
</section>

<style>
  .export {
    position: relative;
    z-index: 1;
    display: grid;
    grid-template-columns: minmax(0, 1fr) minmax(0, 520px);
    gap: clamp(24px, 6vw, 96px);
    align-items: start;
    padding-top: clamp(22px, 4.5vh, 46px);
  }

  .column {
    max-width: 560px;
  }

  h1 {
    margin-top: 6px;
    font-size: clamp(2rem, 3.3vw, 2.8rem);
    line-height: 1.15;
    text-wrap: balance;
  }

  .lead {
    margin-top: 12px;
    font-size: 1.15rem;
    color: var(--muted);
  }

  .scope,
  .paper,
  .acks {
    margin-top: 24px;
  }

  .always {
    display: grid;
    grid-template-columns: auto 1fr;
    gap: 14px;
    align-items: center;
    padding: 10px 0;
  }

  .box {
    position: relative;
    width: 24px;
    height: 24px;
    border-radius: 6px;
    background: var(--teal);
  }

  .box::after {
    content: '';
    position: absolute;
    inset: 7px;
    border-radius: 2px;
    background: var(--teal-ink);
  }

  .rows {
    margin: 4px 0 6px 38px;
    padding: 12px 16px;
    border-left: 2px solid var(--rule);
  }

  .rows ul {
    margin-top: 6px;
    columns: 2;
    column-gap: 22px;
  }

  .rows li {
    break-inside: avoid;
  }

  .paper legend {
    font-weight: 700;
    font-size: 0.95rem;
    padding-bottom: 2px;
  }

  .paper {
    display: flex;
    flex-wrap: wrap;
    gap: 0 28px;
    align-items: center;
  }

  .paper legend {
    float: left;
    width: 100%;
  }

  .warning {
    margin-top: 24px;
    padding: 14px 18px;
    border-left: 3px solid var(--copper);
    background: rgba(22, 41, 58, 0.6);
    border-radius: 0 10px 10px 0;
    color: var(--muted);
    font-size: 0.975rem;
  }

  .where {
    display: grid;
    gap: 8px;
    margin-top: 22px;
  }

  .where div {
    display: grid;
    grid-template-columns: 6.5em minmax(0, 1fr);
    gap: 12px;
  }

  .where dt {
    color: var(--dim);
    font-size: 0.9rem;
  }

  .path {
    overflow-wrap: anywhere;
    font-weight: 500;
  }

  .actions {
    margin-top: 24px;
  }

  .small {
    margin-top: 12px;
    font-size: 0.925rem;
  }

  .notice {
    margin-top: 10px;
  }

  @media (max-width: 980px) {
    .export {
      grid-template-columns: minmax(0, 1fr);
    }

    .column {
      max-width: none;
    }
  }

  @media (max-width: 560px) {
    .rows {
      margin-left: 0;
    }

    .rows ul {
      columns: 1;
    }

    .actions :global(.btn) {
      width: 100%;
    }
  }
</style>
