<script lang="ts">
  import Dialog from './Dialog.svelte';

  interface Props {
    onclose: () => void;
  }

  let { onclose }: Props = $props();
</script>

<Dialog title="How privacy works" {onclose}>
  <dl class="points">
    <div>
      <dt>It stays on this device</dt>
      <dd>
        Everything runs here. There is no account, no upload and no history. Answers are held in memory for
        one session and are discarded when it ends or the app closes.
      </dd>
    </div>
    <div>
      <dt>Two private turns</dt>
      <dd>
        Each person answers alone and sees only their own average. Before the device changes hands, the first
        person’s answers leave the screen and cannot be reopened by either of you.
      </dd>
    </div>
    <div>
      <dt>Comparing needs two separate yeses</dt>
      <dd>
        After both turns, each of you decides alone whether to look at a shared summary. If either says no,
        the session ends and nothing says who declined.
      </dd>
    </div>
    <div>
      <dt>What a shared summary contains</dt>
      <dd>
        Averages, topic scores, gaps and overall comparisons. Never the answer to a single statement, and
        never a wish or guess for a single topic.
      </dd>
    </div>
    <div>
      <dt>A PDF is a separate choice</dt>
      <dd>
        Finishing without saving is the default. A PDF is created only if you both approve the exact content
        and folder. It is an ordinary, readable file that this app cannot take back.
      </dd>
    </div>
    <div>
      <dt>What this cannot promise</dt>
      <dd>
        A shared device cannot check who is holding it, and it cannot stop someone watching the screen or
        photographing it. A midpoint can reveal a partner’s score to someone who knows their own. Your
        operating system may keep screenshots or memory traces that this app cannot remove. If you fear a
        reaction, do not use the shared exercise.
      </dd>
    </div>
  </dl>
  <p class="status">
    Research prototype. No score here can establish safety, diagnose a relationship or rank it.
  </p>
</Dialog>

<style>
  .points {
    display: grid;
    gap: 18px;
    margin-top: 22px;
  }

  dt {
    font-weight: 700;
    color: var(--teal);
  }

  dd {
    margin-top: 2px;
    color: var(--muted);
  }

  .status {
    margin-top: 24px;
    padding-top: 16px;
    border-top: 1px solid var(--rule-soft);
    font-size: 0.95rem;
    color: var(--dim);
  }
</style>
