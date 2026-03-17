<script lang="ts">
  import { getSession, getCurrentDriver, isSessionComplete } from "$lib/state.svelte";

  function formatTime(secs: number): string {
    const m = Math.floor(secs / 60).toString().padStart(2, "0");
    const s = (secs % 60).toString().padStart(2, "0");
    return `${m}:${s}`;
  }
</script>

<section class="flex flex-col items-center gap-4 py-6">

  <!-- Phase badge -->
  <span class="text-xs font-semibold uppercase tracking-widest px-3 py-1 rounded-full
    {getSession().phase === 'turn' ? 'bg-green-100 text-green-700' : 'bg-yellow-100 text-yellow-700'}">
    {getSession().phase === "turn" ? "Turn" : "Break"}
  </span>

  <!-- Countdown -->
  <div class="text-7xl font-mono font-bold tabular-nums">
    {formatTime(getSession().remaining_phase_secs)}
  </div>

  <!-- Current driver -->
  {#if getCurrentDriver() && getSession().phase === "turn"}
    <div class="flex items-center gap-2 text-lg">
      <span class="text-3xl">{getCurrentDriver()?.emoji}</span>
      <span class="font-medium">{getCurrentDriver()?.name}</span>
    </div>
  {:else if getSession().phase === "break"}
    <p class="text-gray-500 text-sm">Take a break</p>
  {:else if getSession().participants.length === 0}
    <p class="text-gray-400 text-sm">Add participants to get started</p>
  {/if}

  <!-- Session progress bar -->
  {#if getSession().settings.session_duration_secs > 0}
    {@const pct = Math.min(
      100,
      (getSession().elapsed_session_secs / getSession().settings.session_duration_secs) * 100
    )}
    <div class="w-full max-w-sm">
      <div class="flex justify-between text-xs text-gray-400 mb-1">
        <span>Session</span>
        <span>{formatTime(getSession().elapsed_session_secs)} / {formatTime(getSession().settings.session_duration_secs)}</span>
      </div>
      <div class="h-1.5 bg-gray-200 rounded-full overflow-hidden">
        <div class="h-full bg-blue-500 rounded-full transition-all" style="width: {pct}%"></div>
      </div>
    </div>
  {/if}

  <!-- Session complete banner -->
  {#if isSessionComplete()}
    <div class="mt-2 px-4 py-2 bg-green-100 text-green-800 text-sm rounded-lg font-medium">
      Session complete!
    </div>
  {/if}

</section>
