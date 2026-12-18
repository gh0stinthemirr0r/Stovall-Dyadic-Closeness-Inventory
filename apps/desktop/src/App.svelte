<script lang="ts">
  // AppShell. Renders the one view the Rust session permits, manages focus,
  // pending actions, the privacy cover and shutdown. It holds no scoring
  // logic and no answer history: only the six-slot draft of the open topic.

  import { onMount, tick } from 'svelte';

  import AtriumScene from '$lib/components/AtriumScene.svelte';
  import ConsentPanel from '$lib/components/ConsentPanel.svelte';
  import EndScreen from '$lib/components/EndScreen.svelte';
  import ExportPanel from '$lib/components/ExportPanel.svelte';
  import Header from '$lib/components/Header.svelte';
  import ManualFormsPanel from '$lib/components/ManualFormsPanel.svelte';
  import PassDevice from '$lib/components/PassDevice.svelte';
  import PrivacyCover from '$lib/components/PrivacyCover.svelte';
  import PrivacyPanel from '$lib/components/PrivacyPanel.svelte';
  import PrivateReview from '$lib/components/PrivateReview.svelte';
  import RevealConsent from '$lib/components/RevealConsent.svelte';
  import SharedReport from '$lib/components/SharedReport.svelte';
  import TopicEntry from '$lib/components/TopicEntry.svelte';
  import Welcome from '$lib/components/Welcome.svelte';
  import {
    type Command,
    createEngine,
    type Engine,
    EngineError,
    type EntryTarget,
    type ExportVote,
    isEntry,
    type Paper,
    type Row,
    type ViewDto,
  } from '$lib/ipc';
  import type { ArtLayout, Quality, SceneKey } from '$lib/scene/types';

  const blank = (): Row => [null, null, null, null, null, null];

  let engine = $state.raw<Engine | null>(null);
  let ready: Promise<Engine | null> = Promise.resolve(null);

  let view = $state<ViewDto | null>(null);
  let unavailable = $state(false);
  let pending = $state(false);
  let failed = $state(false);
  /** The window lost focus during a private phase. Controls are removed until someone continues. */
  let covered = $state(false);
  /** End session was pressed. The view is hidden at once, before the engine answers. */
  let obscured = $state(false);
  /** A dialog this app opened took the focus. That is not a reason to cover the screen. */
  let dialogOpen = false;
  /** The unsent edit of the topic on screen. Never stored anywhere else. */
  let draft = $state<Row>(blank());
  let panel = $state<'privacy' | 'forms' | null>(null);
  let announcement = $state('');
  let main = $state<HTMLElement>();

  // Artwork preferences. Presentation only, never tied to an answer.
  let stillArt = $state(false);
  let enhanced = $state(false);
  let reducedMotion = $state(false);
  let replay = $state(0);
  /** A topic the pair chose to look at on the results screen. A navigation choice, not a result. */
  let galleryTopic = $state<number | null>(null);

  function keyOf(v: ViewDto): string {
    switch (v.phase) {
      case 'EntryA':
      case 'EntryB':
        return `${v.phase}:${v.domain}`;
      case 'RevealConsent':
        return `Reveal:${v.step}:${v.partner}`;
      case 'ExportConsent':
        return `Export:${v.export.step}:${'partner' in v.export ? v.export.partner : ''}`;
      default:
        return v.phase;
    }
  }

  const viewKey = $derived(view ? keyOf(view) : 'Welcome');
  const active = $derived(view !== null && view.phase !== 'Welcome' && view.phase !== 'Ended');

  const art = $derived.by((): { scene: SceneKey; layout: ArtLayout; chapter: number } => {
    if (covered || obscured) return { scene: 'neutral', layout: 'none', chapter: 0 };
    switch (view?.phase ?? 'Welcome') {
      case 'Welcome':
        return { scene: 'arrival', layout: 'hero', chapter: 0 };
      case 'ConsentA':
      case 'ConsentB':
        return { scene: 'consent', layout: 'aside', chapter: 0 };
      case 'EntryA':
      case 'EntryB':
        return { scene: 'chapter', layout: 'side', chapter: view && isEntry(view) ? view.domain : 0 };
      case 'Results':
        return galleryTopic
          ? { scene: 'gallery', layout: 'corner', chapter: galleryTopic }
          : { scene: 'reveal', layout: 'corner', chapter: 0 };
      default:
        return { scene: 'neutral', layout: 'none', chapter: 0 };
    }
  });
  const quality = $derived<Quality>(stillArt ? 'still' : enhanced ? 'enhanced' : 'standard');

  async function focusHeading() {
    await tick();
    main?.querySelector<HTMLElement>('[data-heading]')?.focus({ preventScroll: false });
    window.scrollTo({ top: 0 });
  }

  function announce(message: string) {
    announcement = '';
    void tick().then(() => (announcement = message));
  }

  /** Replaces the view. A reply from an older revision is ignored. */
  function accept(next: ViewDto, force = false) {
    if (!force && view && next.revision <= view.revision) return;
    const previous = view ? keyOf(view) : null;
    view = next;
    draft = isEntry(next) ? ([...next.ratings] as Row) : blank();
    if (next.phase !== 'Results') galleryTopic = null;
    failed = false;
    if (keyOf(next) !== previous) void focusHeading();
  }

  async function run(action: (engine: Engine, revision: number) => Promise<ViewDto>, dialog = false) {
    if (pending) return;
    pending = true;
    failed = false;
    dialogOpen = dialog;
    try {
      const current = engine ?? (await ready);
      if (!current || !view) throw new EngineError('Unavailable');
      accept(await action(current, view.revision));
    } catch (error) {
      // A cancelled picker is a choice, not a failure. Anything else gets one
      // fixed sentence. Payloads and exception text are never echoed.
      if (!(error instanceof EngineError && error.code === 'Cancelled')) {
        failed = true;
        announce('Couldn’t continue. Try again or end the session.');
      }
    } finally {
      pending = false;
      dialogOpen = false;
    }
  }

  const send = (command: (revision: number) => Command) => run((e, revision) => e.send(command(revision)));

  /** Immediate stop. Hides the view first, then asks the engine to discard everything. */
  async function endSession() {
    obscured = true;
    covered = false;
    panel = null;
    draft = blank();
    try {
      const current = engine ?? (await ready);
      if (current) accept(await current.send({ cmd: 'end' }), true);
    } catch {
      // The engine could not confirm. Start over from an empty session.
      try {
        if (engine) accept(await engine.boot(), true);
      } catch {
        unavailable = true;
      }
    } finally {
      obscured = false;
      pending = false;
      void focusHeading();
    }
  }

  function cover() {
    if (!active || dialogOpen || obscured) return;
    covered = true;
    panel = null;
    void focusHeading();
  }

  function uncover() {
    covered = false;
    void focusHeading();
  }

  function move(target: EntryTarget, ratings: Row) {
    if (!view || !isEntry(view)) return;
    const fromDomain = view.domain;
    void send((expectedRevision) => ({
      cmd: 'move_entry',
      request: { expectedRevision, fromDomain, ratings, destination: target },
    }));
  }

  onMount(() => {
    const motion = window.matchMedia('(prefers-reduced-motion: reduce)');
    reducedMotion = motion.matches;
    const onMotion = () => (reducedMotion = motion.matches);
    motion.addEventListener('change', onMotion);

    ready = createEngine()
      .then(async (created) => {
        engine = created;
        // Every start is a fresh session. A reload never restores a turn.
        accept(await created.boot(), true);
        return created;
      })
      .catch(() => {
        unavailable = true;
        return null;
      });

    const onVisibility = () => {
      if (document.hidden) cover();
    };
    const onKeydown = (event: KeyboardEvent) => {
      // No print path during the exercise. Reports come from approved data only.
      if ((event.ctrlKey || event.metaKey) && event.key.toLowerCase() === 'p') event.preventDefault();
    };
    window.addEventListener('blur', cover);
    document.addEventListener('visibilitychange', onVisibility);
    window.addEventListener('keydown', onKeydown);
    window.addEventListener('beforeprint', cover);

    return () => {
      motion.removeEventListener('change', onMotion);
      window.removeEventListener('blur', cover);
      document.removeEventListener('visibilitychange', onVisibility);
      window.removeEventListener('keydown', onKeydown);
      window.removeEventListener('beforeprint', cover);
    };
  });
</script>

<div class="shell" data-layout={art.layout}>
  <Header
    {active}
    {stillArt}
    ontogglestill={() => (stillArt = !stillArt)}
    onprivacy={() => (panel = 'privacy')}
    onend={endSession}
  />

  <main bind:this={main}>
    <AtriumScene
      scene={art.scene}
      layout={art.layout}
      chapter={art.chapter}
      motion={reducedMotion ? 'reduced' : 'full'}
      {quality}
      {replay}
      onunavailable={(reason) => {
        // Drop one tier when frames run slow. Otherwise show the local still.
        if (reason === 'slow' && enhanced) enhanced = false;
        else stillArt = true;
      }}
    />

    {#if obscured}
      <section class="hold">
        <h1 data-heading tabindex="-1">Ending the session.</h1>
      </section>
    {:else if covered}
      <PrivacyCover oncontinue={uncover} onend={endSession} />
    {:else}
      {#key viewKey}
        {#if !view || view.phase === 'Welcome'}
          <Welcome
            {pending}
            {unavailable}
            {stillArt}
            {enhanced}
            onbegin={() => send((expectedRevision) => ({ cmd: 'begin', expectedRevision }))}
            onprivacy={() => (panel = 'privacy')}
            onforms={() => (panel = 'forms')}
            onreplay={() => (replay += 1)}
            onenhanced={() => (enhanced = !enhanced)}
          />
        {:else if view.phase === 'ConsentA' || view.phase === 'ConsentB'}
          <ConsentPanel
            partner={view.phase === 'ConsentA' ? 'A' : 'B'}
            {pending}
            onagree={(adult, voluntary) =>
              send((expectedRevision) => ({ cmd: 'participate', expectedRevision, adult, voluntary }))}
            ondecline={() => send((expectedRevision) => ({ cmd: 'decline', expectedRevision }))}
          />
        {:else if view.phase === 'EntryA' || view.phase === 'EntryB'}
          <TopicEntry {view} bind:draft {pending} onmove={move} />
        {:else if view.phase === 'ReviewA' || view.phase === 'ReviewB'}
          <PrivateReview
            {view}
            {pending}
            onedit={(domain) => send((expectedRevision) => ({ cmd: 'reopen_domain', expectedRevision, domain }))}
            onfinish={() => send((expectedRevision) => ({ cmd: 'finalize', expectedRevision }))}
          />
        {:else if view.phase === 'Handoff'}
          <PassDevice
            partner="B"
            {pending}
            onaccept={() => send((expectedRevision) => ({ cmd: 'accept_handoff', expectedRevision }))}
            onend={endSession}
          />
        {:else if view.phase === 'RevealConsent'}
          {#if view.step === 'pass'}
            <PassDevice
              partner={view.partner}
              {pending}
              onaccept={() => send((expectedRevision) => ({ cmd: 'accept_handoff', expectedRevision }))}
              onend={endSession}
            />
          {:else}
            <RevealConsent
              partner={view.partner}
              {pending}
              onvote={(approve) => send((expectedRevision) => ({ cmd: 'submit_reveal', expectedRevision, approve }))}
            />
          {/if}
        {:else if view.phase === 'Results'}
          <SharedReport
            {view}
            {pending}
            topic={galleryTopic}
            ontopic={(id) => (galleryTopic = id)}
            onfinish={endSession}
            onexport={() => send((expectedRevision) => ({ cmd: 'propose_export', expectedRevision }))}
          />
        {:else if view.phase === 'ExportConsent'}
          {#if view.export.step === 'pass'}
            <PassDevice
              partner={view.export.partner}
              {pending}
              onaccept={() => send((expectedRevision) => ({ cmd: 'accept_handoff', expectedRevision }))}
              onend={endSession}
            />
          {:else}
            <ExportPanel
              step={view.export}
              {pending}
              onscope={(partnerAverages: boolean, domains: number[], paper: Paper) =>
                send((expectedRevision) => ({
                  cmd: 'set_export_scope',
                  expectedRevision,
                  partnerAverages,
                  domains,
                  paper,
                }))}
              onchoose={() => run((e, revision) => e.chooseDestination(revision), true)}
              onfreeze={() => send((expectedRevision) => ({ cmd: 'freeze_proposal', expectedRevision }))}
              onvote={(vote: ExportVote) =>
                send((expectedRevision) => ({ cmd: 'submit_export_vote', expectedRevision, vote }))}
              oncancel={() => send((expectedRevision) => ({ cmd: 'cancel_export', expectedRevision }))}
              onsave={() => run((e, revision) => e.saveReport(revision), true)}
            />
          {/if}
        {:else}
          <EndScreen
            {pending}
            onrestart={() => send((expectedRevision) => ({ cmd: 'restart', expectedRevision }))}
            onclose={engine?.close}
          />
        {/if}
      {/key}
    {/if}

    {#if failed}
      <p class="failure" role="alert">Couldn’t continue. Try again or end the session.</p>
    {/if}
  </main>

  <p class="sr-only" role="status" aria-live="polite">{announcement}</p>
</div>

{#if panel === 'privacy'}
  <PrivacyPanel onclose={() => (panel = null)} />
{:else if panel === 'forms'}
  <ManualFormsPanel
    onclose={() => (panel = null)}
    ondialog={(open) => (dialogOpen = open)}
  />
{/if}

<style>
  .shell {
    position: relative;
    display: grid;
    grid-template-rows: auto 1fr;
    min-height: 100vh;
    max-width: 1520px;
    margin: 0 auto;
    padding: 0 var(--gutter);
  }

  main {
    position: relative;
    display: flow-root;
    padding-bottom: 56px;
  }

  .hold {
    display: grid;
    place-items: center;
    min-height: 50vh;
    text-align: center;
  }

  .hold h1 {
    font-size: clamp(1.75rem, 3vw, 2.4rem);
  }

  .failure {
    position: sticky;
    bottom: 18px;
    z-index: 5;
    width: fit-content;
    max-width: 100%;
    margin: 28px 0 0;
    padding: 0.8rem 1.1rem;
    border-radius: 10px;
    border: 1px solid var(--copper);
    background: #1b2a35;
    color: var(--ivory);
  }
</style>
