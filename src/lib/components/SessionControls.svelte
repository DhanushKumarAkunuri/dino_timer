<script lang="ts">
  import {
    getSession,
    startSession,
    pauseSession,
    stopSession,
    nextTurn,
  } from "$lib/state.svelte";

  const session = $derived(getSession());
  const canStart = $derived(!session.running && session.participants.length > 0);
  const hasParticipants = $derived(session.participants.length > 0);
</script>

<div class="flex items-center justify-center gap-3" role="group" aria-label="Session controls">

  {#if !session.running}
    <button
      class="px-6 py-2 bg-green-600 text-white font-medium rounded-lg disabled:opacity-40 hover:bg-green-500"
      onclick={startSession}
      disabled={!canStart}
      aria-label="Start session"
    >Start</button>
  {:else}
    <button
      class="px-6 py-2 bg-yellow-500 text-white font-medium rounded-lg hover:bg-yellow-400"
      onclick={pauseSession}
      aria-label="Pause session"
    >Pause</button>
  {/if}

  <button
    class="px-6 py-2 bg-blue-600 text-white font-medium rounded-lg disabled:opacity-40 hover:bg-blue-500"
    onclick={nextTurn}
    disabled={!hasParticipants}
    aria-label="Skip to next turn"
  >Next</button>

  <button
    class="px-6 py-2 bg-gray-200 text-gray-800 font-medium rounded-lg hover:bg-gray-300"
    onclick={stopSession}
    aria-label="Stop session"
  >Stop</button>

</div>
