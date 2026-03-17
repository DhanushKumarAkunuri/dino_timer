<script lang="ts">
  import { getSession } from "$lib/state.svelte";
  import { renderAvatar } from "$lib/avatars";

  const session = $derived(getSession());
</script>

<div class="flex flex-wrap justify-center gap-3" role="list" aria-label="Party members">
  {#each session.participants as p, i (p.id)}
    {@const isDriver = i === session.current_index}
    <div
      class="wow-panel rounded flex flex-col items-center gap-1 px-4 py-2 min-w-20
        transition-all duration-300 {isDriver ? 'wow-driver-ring' : ''}"
      role="listitem"
      aria-current={isDriver ? "true" : undefined}
    >
      <span class="text-2xl">{renderAvatar(p.emoji)}</span>
      <span class="text-xs font-wow {isDriver ? 'text-wow-gold wow-glow-text' : 'text-wow-muted'} truncate max-w-20 text-center">
        {p.name}
      </span>
      {#if isDriver}
        <span class="text-[9px] font-wow text-wow-gold tracking-widest uppercase">driver</span>
      {/if}
    </div>
  {/each}
</div>
