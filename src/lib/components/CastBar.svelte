<script lang="ts">
  import { getSession } from "$lib/state.svelte";

  const session = $derived(getSession());

  const remaining = $derived(session.remaining_phase_secs);
  const total = $derived(
    session.phase === "turn"
      ? session.settings.turn_duration_secs
      : session.settings.break_duration_secs
  );
  const fillPct = $derived(
    total > 0 ? Math.min(100, ((total - remaining) / total) * 100) : 0
  );

  function fmt(secs: number): string {
    const m = Math.floor(secs / 60).toString().padStart(2, "0");
    const s = (secs % 60).toString().padStart(2, "0");
    return `${m}:${s}`;
  }
</script>

<div class="flex flex-col items-center gap-3 w-full max-w-sm">

  <!-- Countdown number -->
  <div
    class="font-wow text-7xl font-black wow-glow-text tabular-nums
      {session.phase === 'turn' ? 'text-wow-gold' : 'text-green-400'}"
    role="timer"
    aria-label="{fmt(remaining)} remaining"
  >
    {fmt(remaining)}
  </div>

  <!-- Cast bar track -->
  <div
    class="w-full h-3 wow-panel-inset rounded-full overflow-hidden"
    role="progressbar"
    aria-valuenow={fillPct}
    aria-valuemin={0}
    aria-valuemax={100}
  >
    <div
      class="h-full rounded-full {session.phase === 'turn' ? 'wow-bar-turn' : 'wow-bar-break'}"
      style="width: {fillPct}%"
    ></div>
  </div>

  <!-- Phase label -->
  <span class="wow-label tracking-[0.3em] {session.phase === 'turn' ? 'text-wow-gold' : 'text-green-400'}">
    {session.phase === "turn" ? "⚔ Turn" : "🌿 Break"}
  </span>

</div>
