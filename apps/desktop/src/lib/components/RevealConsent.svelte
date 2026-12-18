<script lang="ts">
  import type { Partner } from '$lib/ipc';

  interface Props {
    partner: Partner;
    pending: boolean;
    onvote: (approve: boolean) => void;
  }

  let { partner, pending, onvote }: Props = $props();
</script>

<!-- Two separate controls of equal weight and no default. Enter is not bound
     to either choice. The choice is submitted once and never kept here. -->
<section class="reveal" aria-labelledby="reveal-title">
  <div class="panel">
    <p class="kicker">Partner {partner} <span class="slash" aria-hidden="true">/</span> A private decision</p>
    <h1 id="reveal-title" data-heading tabindex="-1">
      May we show both people the summary described below?
    </h1>
    <p class="lead">
      Decide on your own. The next screen looks the same whichever you choose, and your partner is not told
      what you picked. They may still work it out from what happens next.
    </p>

    <div class="columns">
      <div>
        <h2>Shown to both of you</h2>
        <ul>
          <li>Each person’s own average and how many topics it covers</li>
          <li>Both people’s average on each topic, and the gap between them</li>
          <li>Which topics either of you left incomplete</li>
          <li>The comparison on the topics you both completed</li>
          <li>Overall summaries of wishes and guesses</li>
        </ul>
      </div>
      <div>
        <h2>Never shown</h2>
        <ul>
          <li>Your answer to any single statement</li>
          <li>Your wish or your guess on any single topic</li>
          <li>Why a question was left blank</li>
        </ul>
      </div>
    </div>

    <p class="callout">
      A summary can still hint at answers. A missing topic shows that something was left blank. A very high
      or very low average narrows what the three answers were. Anyone who knows their own average on a
      topic can work out their partner’s from the midpoint.
    </p>

    <div class="actions">
      <button type="button" class="btn btn-secondary" disabled={pending} onclick={() => onvote(true)}>
        Yes, show the summary
      </button>
      <button type="button" class="btn btn-secondary" disabled={pending} onclick={() => onvote(false)}>
        No, do not show it
      </button>
    </div>
    <p class="fineprint">
      If either of you says no, the session ends and no reason is given. A shared device cannot verify who is
      holding it or guarantee privacy.
    </p>
  </div>
</section>

<style>
  .reveal {
    position: relative;
    z-index: 1;
    padding-top: 30px;
  }

  .panel {
    width: min(100%, 940px);
    margin: 0 auto;
  }

  h1 {
    margin-top: 12px;
    font-size: clamp(1.8rem, 2.9vw, 2.45rem);
    line-height: 1.2;
    text-wrap: balance;
  }

  .lead {
    margin-top: 14px;
    max-width: 64ch;
    color: var(--muted);
  }

  .columns {
    display: grid;
    grid-template-columns: minmax(0, 1.25fr) minmax(0, 1fr);
    gap: 18px 40px;
    margin-top: 26px;
  }

  h2 {
    font-family: var(--sans);
    font-size: 0.95rem;
    font-weight: 700;
    letter-spacing: 0.02em;
    text-transform: uppercase;
    color: var(--teal);
  }

  ul {
    display: grid;
    gap: 8px;
    margin-top: 12px;
  }

  li {
    position: relative;
    padding-left: 1.15em;
  }

  li::before {
    content: '';
    position: absolute;
    left: 0;
    top: 0.62em;
    width: 6px;
    height: 6px;
    border-radius: 50%;
    background: var(--dim);
  }

  .callout {
    margin-top: 24px;
  }

  .actions {
    margin-top: 26px;
  }

  .actions .btn {
    flex: 1 1 250px;
  }

  .fineprint {
    margin-top: 16px;
    font-size: 0.925rem;
    color: var(--dim);
  }

  @media (max-width: 720px) {
    .columns {
      grid-template-columns: minmax(0, 1fr);
    }
  }
</style>
