<script lang="ts">
  import {
    getSession,
    startSession,
    pauseSession,
    stopSession,
    nextTurn,
  } from "$lib/state.svelte";

  const canStart = $derived(
    !getSession().running && getSession().participants.length > 0
  );
</script>

<div class="flex items-center justify-center gap-3">

  {#if !getSession().running}
    <button
      class="px-6 py-2 bg-green-600 text-white font-medium rounded-lg disabled:opacity-40 hover:bg-green-500"
      onclick={startSession}
      disabled={!canStart}
    >Start</button>
  {:else}
    <button
      class="px-6 py-2 bg-yellow-500 text-white font-medium rounded-lg hover:bg-yellow-400"
      onclick={pauseSession}
    >Pause</button>
  {/if}

  <button
    class="px-6 py-2 bg-blue-600 text-white font-medium rounded-lg disabled:opacity-40 hover:bg-blue-500"
    onclick={nextTurn}
    disabled={getSession().participants.length === 0}
  >Next</button>

  <button
    class="px-6 py-2 bg-gray-200 text-gray-800 font-medium rounded-lg hover:bg-gray-300"
    onclick={stopSession}
  >Stop</button>

</div>
