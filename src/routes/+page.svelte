<script lang="ts">
  import "../app.css";
  import { init, stopSession } from "$lib/state.svelte";
  import LobbyScreen from "$lib/components/LobbyScreen.svelte";
  import SessionHud from "$lib/components/SessionHud.svelte";

  let uiView = $state<"lobby" | "session">("lobby");
  let gameMenuOpen = $state(false);

  // Bootstrap state + event listeners
  $effect(() => {
    let cleanup: (() => void) | undefined;
    init().then((fn) => { cleanup = fn; });
    return () => cleanup?.();
  });

  // ESC key → toggle game menu during session
  $effect(() => {
    function onKey(e: KeyboardEvent) {
      if (e.key === "Escape" && uiView === "session") {
        gameMenuOpen = !gameMenuOpen;
      }
    }
    window.addEventListener("keydown", onKey);
    return () => window.removeEventListener("keydown", onKey);
  });

  function handleBegin() {
    uiView = "session";
  }

  async function handleStop() {
    await stopSession();
    gameMenuOpen = false;
    uiView = "lobby";
  }
</script>

{#if uiView === "lobby"}
  <LobbyScreen onBegin={handleBegin} />
{:else}
  <SessionHud
    {gameMenuOpen}
    onCloseMenu={() => (gameMenuOpen = false)}
    onStop={handleStop}
  />
{/if}
