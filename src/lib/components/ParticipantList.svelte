<script lang="ts">
  import {
    getSession,
    addParticipant,
    removeParticipant,
    getError,
  } from "$lib/state.svelte";

  let name = $state("");
  let emoji = $state("🦕");

  const EMOJIS = ["🦕", "🦖", "🐊", "🐢", "🦎", "🐉", "🦴", "🌋", "🪨", "🌿"];

  async function handleAdd() {
    if (!name.trim()) return;
    await addParticipant(name.trim(), emoji);
    name = "";
  }
</script>

<section class="space-y-4">
  <h2 class="text-lg font-semibold">Participants</h2>

  <!-- Add form -->
  <div class="flex gap-2">
    <div class="flex gap-1">
      {#each EMOJIS as e}
        <button
          class="text-xl p-1 rounded {emoji === e ? 'ring-2 ring-blue-500' : 'opacity-50'}"
          onclick={() => (emoji = e)}
        >{e}</button>
      {/each}
    </div>
  </div>

  <div class="flex gap-2">
    <input
      class="flex-1 border rounded px-3 py-1.5 text-sm"
      placeholder="Name"
      bind:value={name}
      onkeydown={(e) => e.key === "Enter" && handleAdd()}
    />
    <button
      class="px-3 py-1.5 bg-blue-600 text-white text-sm rounded disabled:opacity-40"
      onclick={handleAdd}
      disabled={!name.trim()}
    >Add</button>
  </div>

  {#if getError()}
    <p class="text-red-500 text-sm">{getError()}</p>
  {/if}

  <!-- List -->
  <ul class="space-y-2">
    {#each getSession().participants as participant, i}
      <li class="flex items-center justify-between rounded border px-3 py-2 {i === getSession().current_index ? 'border-blue-500 bg-blue-50' : ''}">
        <span class="flex items-center gap-2">
          <span class="text-xl">{participant.emoji}</span>
          <span class="text-sm font-medium">{participant.name}</span>
          {#if i === getSession().current_index}
            <span class="text-xs text-blue-600 font-semibold">driving</span>
          {/if}
        </span>
        <button
          class="text-xs text-red-500 hover:text-red-700"
          onclick={() => removeParticipant(participant.id)}
        >Remove</button>
      </li>
    {/each}

    {#if getSession().participants.length === 0}
      <li class="text-sm text-gray-400 text-center py-4">No participants yet</li>
    {/if}
  </ul>
</section>
