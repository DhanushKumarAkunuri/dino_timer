<script lang="ts">
  import { stopSession } from "$lib/state.svelte";
  import SettingsPanel from "./SettingsPanel.svelte";

  const {
    onClose,
    onStop,
  }: {
    onClose: () => void;
    onStop: () => void;
  } = $props();

  let confirmStop = $state(false);

  async function handleStop() {
    await stopSession();
    onStop();
  }

  let firstButton: HTMLButtonElement | undefined = $state();
  $effect(() => { firstButton?.focus(); });
</script>

<!-- Backdrop -->
<div
  class="fixed inset-0 bg-black/75 flex items-center justify-center z-50"
  role="dialog"
  aria-modal="true"
  aria-label="Game Menu"
  tabindex="-1"
  onpointerdown={(e) => { if (e.target === e.currentTarget) onClose(); }}
>
  <!-- Panel -->
  <div class="wow-panel rounded-lg w-96" role="document" onpointerdown={(e) => e.stopPropagation()}>

    <!-- Header -->
    <div class="px-6 py-4 border-b border-wow-border text-center">
      <h2 class="wow-heading text-lg wow-glow-text">Game Menu</h2>
    </div>

    <!-- Menu options -->
    <div class="px-6 py-5 space-y-3">

      <button
        bind:this={firstButton}
        class="wow-btn wow-btn-primary w-full py-2.5 rounded text-sm"
        onclick={onClose}
      >▶ Resume Session</button>

      <!-- Settings accordion -->
      <hr class="wow-divider" />
      <SettingsPanel />
      <hr class="wow-divider" />

      <!-- Stop confirm -->
      {#if !confirmStop}
        <button
          class="wow-btn wow-btn-danger w-full py-2.5 rounded text-sm"
          onclick={() => (confirmStop = true)}
        >■ Stop Session</button>
      {:else}
        <div class="wow-panel-inset rounded p-3 space-y-2">
          <p class="wow-label text-center">End this session?</p>
          <div class="flex gap-2">
            <button
              class="wow-btn wow-btn-danger flex-1 py-2 rounded text-sm"
              onclick={handleStop}
            >Confirm</button>
            <button
              class="wow-btn flex-1 py-2 rounded text-sm"
              onclick={() => (confirmStop = false)}
            >Cancel</button>
          </div>
        </div>
      {/if}

    </div>

    <!-- Footer hint -->
    <div class="px-6 py-3 border-t border-wow-border text-center">
      <p class="wow-label text-[10px] tracking-widest">Press ESC to close</p>
    </div>

  </div>
</div>
