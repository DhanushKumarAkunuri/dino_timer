<script lang="ts">
  import {
    getSession,
    addParticipant,
    removeParticipant,
    getError,
  } from "$lib/state.svelte";
  import { AVATARS, DEFAULT_AVATAR_ID, renderAvatar } from "$lib/avatars";

  const MAX_NAME_LENGTH = 32;

  let name = $state("");
  let avatarId = $state(DEFAULT_AVATAR_ID);

  const nameError = $derived(
    name.length > MAX_NAME_LENGTH ? `Max ${MAX_NAME_LENGTH} characters` : null
  );
  const canAdd = $derived(name.trim().length > 0 && !nameError);

  async function handleAdd() {
    if (!canAdd) return;
    const ok = await addParticipant(name.trim(), avatarId);
    if (ok) name = "";
  }
</script>

<div class="space-y-4">
  <h2 class="wow-heading text-sm">Party Roster</h2>

  <!-- Avatar picker -->
  <div class="flex flex-wrap gap-1">
    {#each AVATARS as avatar (avatar.id)}
      <button
        class="text-lg p-1 rounded transition-all {avatarId === avatar.id
          ? 'wow-driver-ring bg-wow-panel-mid'
          : 'opacity-40 hover:opacity-80'}"
        onclick={() => (avatarId = avatar.id)}
        aria-label="Select {avatar.label}"
        aria-pressed={avatarId === avatar.id}
        title={avatar.label}
      >{avatar.render}</button>
    {/each}
  </div>

  <!-- Name input -->
  <div class="flex gap-2">
    <input
      class="wow-input flex-1 rounded px-3 py-1.5 {nameError ? 'border-red-700' : ''}"
      placeholder="Enter name..."
      maxlength={MAX_NAME_LENGTH}
      bind:value={name}
      onkeydown={(e) => e.key === "Enter" && handleAdd()}
      aria-label="Participant name"
    />
    <button
      class="wow-btn rounded px-3 py-1.5 text-sm"
      onclick={handleAdd}
      disabled={!canAdd}
    >Add</button>
  </div>

  {#if nameError}
    <p class="text-red-500 text-xs font-wow">{nameError}</p>
  {/if}
  {#if getError()}
    <p class="text-red-500 text-xs font-wow">{getError()}</p>
  {/if}

  <!-- List -->
  <ul class="space-y-1.5" role="list">
    {#each getSession().participants as p, i (p.id)}
      {@const isDriver = i === getSession().current_index}
      <li
        class="flex items-center justify-between rounded px-3 py-2 wow-panel-inset
          {isDriver ? 'wow-driver-ring border-wow-gold' : 'border-wow-border'}"
        aria-current={isDriver ? "true" : undefined}
      >
        <span class="flex items-center gap-2">
          <span class="text-lg" aria-hidden="true">{renderAvatar(p.emoji)}</span>
          <span class="text-sm text-wow-text font-wow">{p.name}</span>
          {#if isDriver}
            <span class="text-xs text-wow-gold font-wow tracking-widest">⚔ DRIVING</span>
          {/if}
        </span>
        <button
          class="text-xs text-wow-muted hover:text-red-400 font-wow uppercase tracking-wider transition-colors"
          onclick={() => removeParticipant(p.id)}
          aria-label="Remove {p.name}"
        >×</button>
      </li>
    {/each}

    {#if getSession().participants.length === 0}
      <li class="text-center py-6 text-wow-muted text-xs font-wow uppercase tracking-widest">
        No members yet
      </li>
    {/if}
  </ul>
</div>
