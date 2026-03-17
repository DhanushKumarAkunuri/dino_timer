<script lang="ts">
  import "../app.css";
  import { init } from "$lib/state.svelte";
  import TimerDisplay from "$lib/components/TimerDisplay.svelte";
  import SessionControls from "$lib/components/SessionControls.svelte";
  import ParticipantList from "$lib/components/ParticipantList.svelte";
  import SettingsPanel from "$lib/components/SettingsPanel.svelte";

  $effect(() => {
    let cleanup: (() => void) | undefined;
    init().then((fn) => { cleanup = fn; });
    return () => cleanup?.();
  });
</script>

<div class="min-h-screen bg-gray-50 text-gray-900 flex flex-col">

  <header class="px-6 py-4 border-b bg-white">
    <h1 class="text-xl font-bold tracking-tight">dino_timer</h1>
  </header>

  <main class="flex flex-1 overflow-hidden">

    <aside class="w-72 border-r bg-white px-5 py-5 overflow-y-auto space-y-8">
      <ParticipantList />
      <SettingsPanel />
    </aside>

    <div class="flex-1 flex flex-col items-center justify-center gap-8 px-8">
      <TimerDisplay />
      <SessionControls />
    </div>

  </main>

</div>
