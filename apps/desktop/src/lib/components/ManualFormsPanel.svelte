<script lang="ts">
  import { onMount } from 'svelte';

  import { type BlankFormAccess, blankForms } from '$lib/forms';
  import type { BlankForm, BlankFormResult } from '$lib/ipc';

  import Dialog from './Dialog.svelte';

  interface Props {
    onclose: () => void;
    /** Tells the shell that a native dialog is open, so losing focus is expected. */
    ondialog: (open: boolean) => void;
  }

  let { onclose, ondialog }: Props = $props();

  let access = $state<Record<BlankForm, BlankFormAccess> | null>(null);
  let failed = $state(false);
  let busy = $state(false);
  let message = $state('');

  const FORMS: { id: BlankForm; title: string; detail: string }[] = [
    {
      id: 'questionnaire',
      title: 'Personal questionnaire',
      detail: 'Five pages. One private set for each person. You can print it or type into it.',
    },
    {
      id: 'guide',
      title: 'Paper scoring and conversation guide',
      detail: 'Five pages. Instructions, private scoring, a shared page and conversation starters.',
    },
  ];

  const RESULTS: Record<BlankFormResult, string> = {
    saved: 'A blank copy was saved.',
    cancelled: '',
    exists: 'A file with that name is already there. Nothing was replaced. Choose another name or folder.',
    failed: 'The blank copy could not be saved.',
  };

  onMount(() => {
    blankForms()
      .then((forms) => (access = forms))
      .catch(() => (failed = true));
  });

  async function save(run: () => Promise<BlankFormResult>) {
    busy = true;
    message = '';
    ondialog(true);
    try {
      message = RESULTS[await run()];
    } finally {
      ondialog(false);
      busy = false;
    }
  }
</script>

<!-- The manual route. No name, no sharing permission, no graphics and no
     digital session are needed to reach a blank form. -->
<Dialog title="The manual forms" {onclose}>
  <p class="lead">
    The paper route is complete on its own. You need the two blank forms, a pencil and a calculator. Nothing
    you write on paper is entered here, and opening a form does not start a session.
  </p>

  <ul class="forms">
    {#each FORMS as form (form.id)}
      {@const entry = access?.[form.id]}
      <li>
        <div>
          <h3>{form.title}</h3>
          <p>{form.detail}</p>
        </div>
        {#if entry?.kind === 'link'}
          <a class="btn btn-secondary" href={entry.href} download={entry.download}>
            Get a blank copy<span class="sr-only">: {form.title}, PDF</span>
          </a>
        {:else if entry?.kind === 'save'}
          <button type="button" class="btn btn-secondary" disabled={busy} onclick={() => save(entry.save)}>
            Save a blank copy<span class="sr-only">: {form.title}, PDF</span>
          </button>
        {:else if failed}
          <p class="muted">Not available here. Both forms are in the 02_Forms folder.</p>
        {/if}
      </li>
    {/each}
  </ul>
  <p class="result" role="status">{message}</p>

  <h3 class="order-title">What to print</h3>
  <table>
    <caption class="sr-only">Print order for the two forms</caption>
    <thead>
      <tr>
        <th scope="col">Sheet</th>
        <th scope="col">Copies</th>
        <th scope="col">Who uses it</th>
      </tr>
    </thead>
    <tbody>
      <tr>
        <th scope="row">Questionnaire, pages 1–5</th>
        <td>2 sets</td>
        <td>One per person. Keep these private.</td>
      </tr>
      <tr>
        <th scope="row">Guide, page 1</th>
        <td>1</td>
        <td>Read the instructions before starting.</td>
      </tr>
      <tr>
        <th scope="row">Guide, page 2</th>
        <td>2</td>
        <td>One private scoring page per person.</td>
      </tr>
      <tr>
        <th scope="row">Guide, page 3</th>
        <td>1</td>
        <td>Together, only for sections both want to share.</td>
      </tr>
      <tr>
        <th scope="row">Guide, page 4</th>
        <td>1, optional</td>
        <td>Together, only if both want to compare wishes and predictions.</td>
      </tr>
      <tr>
        <th scope="row">Guide, page 5</th>
        <td>1, optional</td>
        <td>Choose a conversation starter together.</td>
      </tr>
    </tbody>
  </table>

  <p class="fineprint">
    A filled form is a private record. Keep it somewhere only you can reach. A shared print queue, synced
    folder or backup may keep a copy. Anyone can decline to share or stop at any time.
  </p>
</Dialog>

<style>
  .lead {
    margin-top: 16px;
    color: var(--muted);
  }

  .forms {
    display: grid;
    gap: 14px;
    margin-top: 22px;
  }

  .forms li {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    justify-content: space-between;
    gap: 14px 24px;
    padding: 16px 18px;
    border: 1px solid var(--rule-soft);
    border-radius: 12px;
    background: rgba(9, 20, 30, 0.45);
  }

  .forms li > div {
    flex: 1 1 260px;
  }

  h3 {
    margin: 0;
    font-family: var(--sans);
    font-size: 1.0625rem;
    font-weight: 700;
  }

  .forms p {
    margin-top: 2px;
    font-size: 0.95rem;
    color: var(--muted);
  }

  .result {
    min-height: 1.5em;
    margin-top: 10px;
    font-size: 0.95rem;
    color: var(--ivory);
  }

  .order-title {
    margin-top: 18px;
    color: var(--teal);
  }

  table {
    width: 100%;
    margin-top: 10px;
    border-collapse: collapse;
    font-size: 0.95rem;
  }

  th,
  td {
    padding: 9px 12px 9px 0;
    border-top: 1px solid var(--rule-soft);
    text-align: left;
    vertical-align: top;
  }

  thead th {
    border: 0;
    font-size: 0.82rem;
    letter-spacing: 0.03em;
    text-transform: uppercase;
    color: var(--dim);
  }

  tbody th {
    font-weight: 500;
    white-space: nowrap;
  }

  td {
    color: var(--muted);
  }

  td:nth-child(2) {
    white-space: nowrap;
  }

  .fineprint {
    margin-top: 18px;
    font-size: 0.925rem;
    color: var(--dim);
  }

  @media (max-width: 560px) {
    tbody th {
      white-space: normal;
    }
  }
</style>
