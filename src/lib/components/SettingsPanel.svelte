<script lang="ts">
  import { getSession, updateSettings } from "$lib/state.svelte";
  import type { Settings } from "$lib/types";

  // Local editable copy — only committed when user saves
  let draft = $state<Settings>({ ...getSession().settings });

  async function handleSave() {
    await updateSettings(draft);
  }

  function minsToSecs(mins: number): number {
    return mins * 60;
  }

  function secsToMins(secs: number): number {
    return Math.round(secs / 60);
  }
</script>

<section class="space-y-4">
  <h2 class="text-lg font-semibold">Settings</h2>

  <div class="space-y-3">
    <label class="block">
      <span class="text-sm text-gray-600">Turn duration (mins)</span>
      <input
        type="number"
        min="1"
        class="mt-1 block w-full border rounded px-3 py-1.5 text-sm"
        value={secsToMins(draft.turn_duration_secs)}
        oninput={(e) => (draft.turn_duration_secs = minsToSecs(Number(e.currentTarget.value)))}
      />
    </label>

    <label class="block">
      <span class="text-sm text-gray-600">Session duration (mins)</span>
      <input
        type="number"
        min="1"
        class="mt-1 block w-full border rounded px-3 py-1.5 text-sm"
        value={secsToMins(draft.session_duration_secs)}
        oninput={(e) => (draft.session_duration_secs = minsToSecs(Number(e.currentTarget.value)))}
      />
    </label>

    <label class="block">
      <span class="text-sm text-gray-600">Break every (mins)</span>
      <input
        type="number"
        min="1"
        class="mt-1 block w-full border rounded px-3 py-1.5 text-sm"
        value={secsToMins(draft.break_interval_secs)}
        oninput={(e) => (draft.break_interval_secs = minsToSecs(Number(e.currentTarget.value)))}
      />
    </label>

    <label class="block">
      <span class="text-sm text-gray-600">Break duration (mins)</span>
      <input
        type="number"
        min="1"
        class="mt-1 block w-full border rounded px-3 py-1.5 text-sm"
        value={secsToMins(draft.break_duration_secs)}
        oninput={(e) => (draft.break_duration_secs = minsToSecs(Number(e.currentTarget.value)))}
      />
    </label>
  </div>

  <button
    class="w-full py-1.5 bg-gray-800 text-white text-sm rounded hover:bg-gray-700"
    onclick={handleSave}
  >Save settings</button>
</section>
