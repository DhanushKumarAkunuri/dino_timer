<script lang="ts">
  import { getSession, isSessionComplete, nextTurn, pauseSession, startSession } from "$lib/state.svelte";
  import DriverNameplate from "./DriverNameplate.svelte";
  import CastBar from "./CastBar.svelte";
  import PartyFrames from "./PartyFrames.svelte";
  import GameMenu from "./GameMenu.svelte";

  const {
    gameMenuOpen,
    onCloseMenu,
    onStop,
  }: {
    gameMenuOpen: boolean;
    onCloseMenu: () => void;
    onStop: () => void;
  } = $props();

  const session = $derived(getSession());

  const sessionPct = $derived(
    session.settings.session_duration_secs > 0
      ? Math.min(100, (session.elapsed_session_secs / session.settings.session_duration_secs) * 100)
      : 0
  );

  function fmt(s: number): string {
    return `${Math.floor(s / 60).toString().padStart(2, "0")}:${(s % 60).toString().padStart(2, "0")}`;
  }
</script>

<div class="min-h-screen bg-wow-bg flex flex-col select-none">

  <!-- Session progress bar (top) -->
  <div class="flex items-center gap-3 px-6 py-2 border-b border-wow-border bg-wow-panel">
    <span class="wow-label text-[10px] shrink-0">Session</span>
    <div class="flex-1 h-1.5 wow-panel-inset rounded-full overflow-hidden">
      <div class="h-full rounded-full wow-bar-session" style="width: {sessionPct}%"></div>
    </div>
    <span class="wow-label text-[10px] shrink-0 tabular-nums">
      {fmt(session.elapsed_session_secs)} / {fmt(session.settings.session_duration_secs)}
    </span>
  </div>

  <!-- Main HUD area -->
  <div class="flex-1 flex flex-col items-center justify-center gap-8 py-8 px-6">

    <!-- Driver nameplate -->
    <DriverNameplate />

    <!-- Countdown + cast bar -->
    <CastBar />

    <!-- Controls -->
    <div class="flex items-center gap-4">
      {#if session.running}
        <button class="wow-btn rounded px-6 py-2 text-sm" onclick={pauseSession}>
          ⏸ Pause
        </button>
      {:else}
        <button class="wow-btn wow-btn-primary rounded px-6 py-2 text-sm" onclick={startSession}>
          ▶ Resume
        </button>
      {/if}
      <button class="wow-btn rounded px-6 py-2 text-sm" onclick={nextTurn}>
        ⏭ Next
      </button>
    </div>

    <!-- Party frames -->
    <PartyFrames />

  </div>

  <!-- ESC hint (bottom right) -->
  <div class="flex justify-end px-6 py-3 border-t border-wow-border">
    <span class="wow-label text-[10px] tracking-widest">
      Press <kbd class="px-1 py-0.5 rounded border border-wow-border text-wow-text font-mono">ESC</kbd> for Game Menu
    </span>
  </div>

  <!-- Session complete overlay -->
  {#if isSessionComplete()}
    <div class="fixed inset-0 bg-black/80 flex items-center justify-center z-40" role="alert">
      <div class="wow-panel wow-driver-ring rounded-lg px-12 py-10 text-center space-y-4">
        <div class="text-6xl">🏆</div>
        <h2 class="wow-heading text-2xl wow-glow-text">Session Complete!</h2>
        <p class="wow-label tracking-widest">Well adventured, party</p>
        <button class="wow-btn wow-btn-primary rounded px-8 py-2.5 text-sm mt-4" onclick={onStop}>
          Return to Lobby
        </button>
      </div>
    </div>
  {/if}

  <!-- Game Menu modal -->
  {#if gameMenuOpen}
    <GameMenu onClose={onCloseMenu} {onStop} />
  {/if}

</div>
