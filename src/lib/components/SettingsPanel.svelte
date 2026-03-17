<script lang="ts">
  import { getSession, updateSettings } from "$lib/state.svelte";
  import type { Settings } from "$lib/types";

  let draft = $state<Settings>({ ...getSession().settings });
  let dirty = $state(false);
  let saveError = $state<string | null>(null);

  // Keep draft in sync with backend when not actively editing
  $effect(() => {
    if (!dirty) {
      draft = { ...getSession().settings };
    }
  });

  const validationError = $derived((() => {
    if (draft.turn_duration_secs < 60) return "Turn must be at least 1 minute";
    if (draft.session_duration_secs < draft.turn_duration_secs) return "Session must be longer than a turn";
    if (draft.break_interval_secs < draft.turn_duration_secs) return "Break interval must be longer than a turn";
    if (draft.break_duration_secs < 60) return "Break must be at least 1 minute";
    return null;
  })());

  async function handleSave() {
    if (validationError) return;
    const ok = await updateSettings(draft);
    if (ok) {
      dirty = false;
      saveError = null;
    } else {
      saveError = "Failed to save settings";
    }
  }

  function markDirty() {
    dirty = true;
    saveError = null;
  }

  function secsToMins(secs: number): number {
    return Math.floor(secs / 60);
  }

  function minsToSecs(mins: number): number {
    return Math.max(1, Math.floor(mins)) * 60;
  }
</script>

<section class="space-y-4">
  <h2 class="text-lg font-semibold">Settings</h2>

  <fieldset class="space-y-3" disabled={getSession().running}>

    <label class="block">
      <span class="text-sm text-gray-600">Turn duration (mins)</span>
      <input
        type="number" min="1" max="60"
        class="mt-1 block w-full border rounded px-3 py-1.5 text-sm"
        value={secsToMins(draft.turn_duration_secs)}
        oninput={(e) => { draft.turn_duration_secs = minsToSecs(Number(e.currentTarget.value)); markDirty(); }}
      />
    </label>

    <label class="block">
      <span class="text-sm text-gray-600">Session duration (mins)</span>
      <input
        type="number" min="1" max="480"
        class="mt-1 block w-full border rounded px-3 py-1.5 text-sm"
        value={secsToMins(draft.session_duration_secs)}
        oninput={(e) => { draft.session_duration_secs = minsToSecs(Number(e.currentTarget.value)); markDirty(); }}
      />
    </label>

    <label class="block">
      <span class="text-sm text-gray-600">Break every (mins)</span>
      <input
        type="number" min="1" max="240"
        class="mt-1 block w-full border rounded px-3 py-1.5 text-sm"
        value={secsToMins(draft.break_interval_secs)}
        oninput={(e) => { draft.break_interval_secs = minsToSecs(Number(e.currentTarget.value)); markDirty(); }}
      />
    </label>

    <label class="block">
      <span class="text-sm text-gray-600">Break duration (mins)</span>
      <input
        type="number" min="1" max="60"
        class="mt-1 block w-full border rounded px-3 py-1.5 text-sm"
        value={secsToMins(draft.break_duration_secs)}
        oninput={(e) => { draft.break_duration_secs = minsToSecs(Number(e.currentTarget.value)); markDirty(); }}
      />
    </label>

  </fieldset>

  {#if getSession().running}
    <p class="text-xs text-gray-400">Stop the session to edit settings</p>
  {/if}

  {#if validationError}
    <p class="text-red-500 text-xs">{validationError}</p>
  {/if}

  {#if saveError}
    <p class="text-red-500 text-xs">{saveError}</p>
  {/if}

  <button
    class="w-full py-1.5 bg-gray-800 text-white text-sm rounded hover:bg-gray-700 disabled:opacity-40"
    onclick={handleSave}
    disabled={!!validationError || getSession().running || !dirty}
  >Save settings</button>

</section>
