<script lang="ts">
  import { getSession, getCurrentDriver } from "$lib/state.svelte";
  import { renderAvatar } from "$lib/avatars";

  const session = $derived(getSession());
  const driver = $derived(getCurrentDriver());
</script>

<div class="flex flex-col items-center gap-2">
  {#if session.phase === "break"}
    <div class="wow-panel wow-driver-ring rounded-lg px-10 py-5 text-center">
      <div class="text-5xl mb-2">🌿</div>
      <p class="wow-heading text-wow-gold text-lg wow-glow-text">Break Time</p>
      <p class="wow-label mt-1">Rest, stretch, hydrate</p>
    </div>
  {:else if driver}
    <div class="wow-panel wow-driver-ring rounded-lg px-10 py-5 text-center">
      <div class="text-5xl mb-2">{renderAvatar(driver.emoji)}</div>
      <p class="wow-heading text-wow-gold text-xl wow-glow-text">{driver.name}</p>
      <p class="wow-label mt-1 text-wow-gold tracking-[0.25em]">⚔ Driver ⚔</p>
    </div>
  {:else}
    <div class="wow-panel rounded-lg px-10 py-5 text-center">
      <p class="wow-label">Awaiting party...</p>
    </div>
  {/if}
</div>
