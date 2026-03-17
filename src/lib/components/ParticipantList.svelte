<script lang="ts">
  import {
    getSession,
    addParticipant,
    removeParticipant,
    getError,
  } from "$lib/state.svelte";

  const EMOJIS = ["🦕", "🦖", "🐊", "🐢", "🦎", "🐉", "🦴", "🌋", "🪨", "🌿"];
  const MAX_NAME_LENGTH = 32;

  let name = $state("");
  let emoji = $state(EMOJIS[0]);

  const nameError = $derived(
    name.length > MAX_NAME_LENGTH ? `Max ${MAX_NAME_LENGTH} characters` : null
  );

  const canAdd = $derived(name.trim().length > 0 && !nameError);

  async function handleAdd() {
    if (!canAdd) return;
    const ok = await addParticipant(name.trim(), emoji);
    if (ok) name = "";
  }
</script>

<section class="space-y-4">
  <h2 class="text-lg font-semibold">Participants</h2>

  <!-- Emoji picker -->
  <div class="flex flex-wrap gap-1">
    {#each EMOJIS as e (e)}
      <button
        class="text-xl p-1 rounded {emoji === e ? 'ring-2 ring-blue-500' : 'opacity-50 hover:opacity-75'}"
        onclick={() => (emoji = e)}
        aria-label="Select {e} emoji"
        aria-pressed={emoji === e}
      >{e}</button>
    {/each}
  </div>

  <!-- Name input -->
  <div class="flex gap-2">
    <input
      class="flex-1 border rounded px-3 py-1.5 text-sm {nameError ? 'border-red-400' : ''}"
      placeholder="Name"
      maxlength={MAX_NAME_LENGTH}
      bind:value={name}
      onkeydown={(e) => e.key === "Enter" && handleAdd()}
      aria-label="Participant name"
      aria-invalid={!!nameError}
    />
    <button
      class="px-3 py-1.5 bg-blue-600 text-white text-sm rounded disabled:opacity-40 hover:bg-blue-500"
      onclick={handleAdd}
      disabled={!canAdd}
    >Add</button>
  </div>

  {#if nameError}
    <p class="text-red-500 text-xs">{nameError}</p>
  {/if}

  {#if getError()}
    <p class="text-red-500 text-sm">{getError()}</p>
  {/if}

  <!-- Participant list -->
  <ul class="space-y-2" role="list">
    {#each getSession().participants as participant, i (participant.id)}
      {@const isDriver = i === getSession().current_index}
      <li
        class="flex items-center justify-between rounded border px-3 py-2 {isDriver ? 'border-blue-500 bg-blue-50' : ''}"
        aria-current={isDriver ? "true" : undefined}
      >
        <span class="flex items-center gap-2">
          <span class="text-xl" aria-hidden="true">{participant.emoji}</span>
          <span class="text-sm font-medium">{participant.name}</span>
          {#if isDriver}
            <span class="text-xs text-blue-600 font-semibold">driving</span>
          {/if}
        </span>
        <button
          class="text-xs text-red-500 hover:text-red-700"
          onclick={() => removeParticipant(participant.id)}
          aria-label="Remove {participant.name}"
        >Remove</button>
      </li>
    {/each}

    {#if getSession().participants.length === 0}
      <li class="text-sm text-gray-400 text-center py-4">No participants yet</li>
    {/if}
  </ul>
</section>
