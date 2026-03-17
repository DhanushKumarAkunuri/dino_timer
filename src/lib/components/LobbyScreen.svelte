<script lang="ts">
  import { getSession, startSession } from "$lib/state.svelte";
  import ParticipantList from "./ParticipantList.svelte";
  import SettingsPanel from "./SettingsPanel.svelte";

  const { onBegin }: { onBegin: () => void } = $props();

  const canBegin = $derived(getSession().participants.length > 0);

  async function handleBegin() {
    await startSession();
    onBegin();
  }
</script>

<div class="min-h-screen bg-wow-bg flex flex-col items-center justify-center p-8">

  <!-- Title -->
  <div class="text-center mb-10">
    <div class="text-6xl mb-4">🦕</div>
    <h1 class="wow-heading wow-glow-text text-4xl font-black mb-2">Dino Timer</h1>
    <p class="wow-label">Mob Programming Companion</p>
  </div>

  <!-- Main panel -->
  <div class="wow-panel rounded-lg w-full max-w-3xl">

    <!-- Panel header -->
    <div class="px-6 py-3 border-b border-wow-border">
      <p class="wow-label text-center tracking-[0.2em]">⚔ Prepare Your Party ⚔</p>
    </div>

    <!-- Two-column content -->
    <div class="grid grid-cols-2 divide-x divide-wow-border p-0">

      <!-- Left: Party roster -->
      <div class="p-6">
        <ParticipantList />
      </div>

      <!-- Right: Settings -->
      <div class="p-6">
        <SettingsPanel />
      </div>

    </div>

    <!-- Panel footer: Begin button -->
    <div class="px-6 py-5 border-t border-wow-border flex justify-center">
      <button
        class="wow-btn wow-btn-primary rounded px-12 py-3 text-sm tracking-[0.2em]"
        onclick={handleBegin}
        disabled={!canBegin}
      >
        ⚔&nbsp; Embark on Session &nbsp;⚔
      </button>
    </div>

  </div>

  {#if !canBegin}
    <p class="wow-label mt-4">Add at least one party member to begin</p>
  {/if}

</div>
