<script lang="ts">
  import { onMount } from "svelte";
  import { listen } from "@tauri-apps/api/event";
  import { invoke } from "@tauri-apps/api/core";
  import { renderAvatar } from "$lib/avatars";
  import type { SessionState } from "$lib/types";

  let session = $state<SessionState | null>(null);

  const driver = $derived(
    session ? (session.participants[session.current_index] ?? null) : null
  );

  const mins = $derived(
    session ? String(Math.floor(session.remaining_phase_secs / 60)).padStart(2, "0") : "--"
  );
  const secs = $derived(
    session ? String(session.remaining_phase_secs % 60).padStart(2, "0") : "--"
  );

  const isBreak = $derived(session?.phase === "break");

  async function restore() {
    await invoke("restore_main");
  }

  onMount(() => {
    let unlisten: (() => void) | undefined;

    (async () => {
      try {
        session = await invoke<SessionState>("get_session_state");
      } catch {
        // state may not be ready yet — overlay will catch up on first tick
      }
      unlisten = await listen<SessionState>("session_tick", (e) => {
        session = e.payload;
      });
    })();

    return () => unlisten?.();
  });
</script>

<!-- Full-window drag region, clicking restores main -->
<div
  class="overlay-root"
  data-tauri-drag-region
  role="button"
  tabindex="0"
  aria-label="Click to restore dino_timer"
  onkeydown={(e) => e.key === "Enter" && restore()}
  onclick={restore}
>
  {#if isBreak}
    <span class="avatar">🌿</span>
    <div class="info">
      <span class="name">Break</span>
      <span class="timer">{mins}:{secs}</span>
    </div>
  {:else if driver}
    <span class="avatar">{renderAvatar(driver.emoji)}</span>
    <div class="info">
      <span class="name">{driver.name}</span>
      <span class="timer">{mins}:{secs}</span>
    </div>
  {:else}
    <span class="avatar">🦕</span>
    <div class="info">
      <span class="name">dino_timer</span>
      <span class="timer">Paused</span>
    </div>
  {/if}
</div>

<style>
  :global(html, body) {
    margin: 0;
    padding: 0;
    background: transparent;
    overflow: hidden;
    user-select: none;
  }

  .overlay-root {
    display: flex;
    flex-direction: column;
    align-items: center;
    justify-content: center;
    gap: 6px;
    width: 100%;
    height: 100%;
    box-sizing: border-box;
    background: rgba(10, 8, 6, 0.88);
    border: 1px solid rgba(180, 140, 60, 0.55);
    border-radius: 12px;
    backdrop-filter: blur(6px);
    cursor: pointer;
    transition: background 0.15s;
  }

  .overlay-root:hover {
    background: rgba(20, 16, 10, 0.95);
    border-color: rgba(212, 175, 55, 0.85);
  }

  .avatar {
    font-size: 2.5rem;
    line-height: 1;
  }

  .info {
    display: flex;
    flex-direction: column;
    align-items: center;
    gap: 2px;
    width: 100%;
    padding: 0 10px;
    box-sizing: border-box;
  }

  .name {
    font-family: "Cinzel", serif;
    font-size: 0.7rem;
    color: #d4af37;
    white-space: nowrap;
    overflow: hidden;
    text-overflow: ellipsis;
    max-width: 100%;
    text-shadow: 0 0 6px rgba(212, 175, 55, 0.7);
    letter-spacing: 0.05em;
  }

  .timer {
    font-family: "Cinzel", serif;
    font-size: 1.25rem;
    font-weight: 700;
    color: #f0e6b2;
    letter-spacing: 0.08em;
  }
</style>
