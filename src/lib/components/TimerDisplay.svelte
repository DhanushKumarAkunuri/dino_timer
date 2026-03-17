<script lang="ts">
  import { getSession, getCurrentDriver, isSessionComplete } from "$lib/state.svelte";

  function formatTime(secs: number): string {
    const m = Math.floor(secs / 60).toString().padStart(2, "0");
    const s = (secs % 60).toString().padStart(2, "0");
    return `${m}:${s}`;
  }

  const session = $derived(getSession());
  const driver = $derived(getCurrentDriver());
  const pct = $derived(
    session.settings.session_duration_secs > 0
      ? Math.min(100, (session.elapsed_session_secs / session.settings.session_duration_secs) * 100)
      : 0
  );
</script>

<section class="flex flex-col items-center gap-4 py-6" aria-label="Timer">

  <!-- Phase badge -->
  <span
    class="text-xs font-semibold uppercase tracking-widest px-3 py-1 rounded-full
      {session.phase === 'turn' ? 'bg-green-100 text-green-700' : 'bg-yellow-100 text-yellow-700'}"
    aria-live="polite"
  >
    {session.phase === "turn" ? "Turn" : "Break"}
  </span>

  <!-- Countdown -->
  <div
    class="text-7xl font-mono font-bold tabular-nums"
    role="timer"
    aria-label="{formatTime(session.remaining_phase_secs)} remaining"
  >
    {formatTime(session.remaining_phase_secs)}
  </div>

  <!-- Current driver -->
  {#if session.participants.length === 0}
    <p class="text-gray-400 text-sm">Add participants to get started</p>
  {:else if session.phase === "turn" && driver}
    <div class="flex items-center gap-2 text-lg">
      <span class="text-3xl" aria-hidden="true">{driver.emoji}</span>
      <span class="font-medium">{driver.name}</span>
    </div>
  {:else if session.phase === "break"}
    <p class="text-gray-500 text-sm">Take a break</p>
  {/if}

  <!-- Session progress -->
  <div class="w-full max-w-sm" role="progressbar" aria-valuenow={pct} aria-valuemin={0} aria-valuemax={100}>
    <div class="flex justify-between text-xs text-gray-400 mb-1">
      <span>Session</span>
      <span>{formatTime(session.elapsed_session_secs)} / {formatTime(session.settings.session_duration_secs)}</span>
    </div>
    <div class="h-1.5 bg-gray-200 rounded-full overflow-hidden">
      <div class="h-full bg-blue-500 rounded-full transition-all" style="width: {pct}%"></div>
    </div>
  </div>

  {#if isSessionComplete()}
    <div class="mt-2 px-4 py-2 bg-green-100 text-green-800 text-sm rounded-lg font-medium" role="alert">
      Session complete!
    </div>
  {/if}

</section>
