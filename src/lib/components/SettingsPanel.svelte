<script lang="ts">
  import { getSession, updateSettings } from "$lib/state.svelte";
  import type { Settings } from "$lib/types";

  let draft = $state<Settings>({ ...getSession().settings });
  let dirty = $state(false);
  let saveError = $state<string | null>(null);

  $effect(() => {
    if (!dirty) draft = { ...getSession().settings };
  });

  const validationError = $derived((() => {
    if (draft.turn_duration_secs < 60) return "Turn must be at least 1 minute";
    if (draft.session_duration_secs <= draft.turn_duration_secs) return "Session must be longer than a turn";
    if (draft.break_interval_secs < draft.turn_duration_secs) return "Break interval must be longer than a turn";
    if (draft.break_duration_secs < 60) return "Break must be at least 1 minute";
    return null;
  })());

  async function handleSave() {
    if (validationError) return;
    const ok = await updateSettings(draft);
    if (ok) { dirty = false; saveError = null; }
    else saveError = "Failed to save";
  }

  function markDirty() { dirty = true; saveError = null; }
  const secsToMins = (s: number) => Math.floor(s / 60);
  const minsToSecs = (m: number) => Math.max(1, Math.floor(m)) * 60;
</script>

<div class="space-y-4">
  <h2 class="wow-heading text-sm">Session Config</h2>

  <fieldset class="space-y-3 disabled:opacity-50" disabled={getSession().running}>

    {#each [
      { label: "Turn Duration", key: "turn_duration_secs", min: 1, max: 60 },
      { label: "Session Duration", key: "session_duration_secs", min: 5, max: 480 },
      { label: "Break Every", key: "break_interval_secs", min: 1, max: 240 },
      { label: "Break Duration", key: "break_duration_secs", min: 1, max: 60 },
    ] as field (field.key)}
      <label class="block">
        <span class="wow-label block mb-1">{field.label} (mins)</span>
        <input
          type="number"
          min={field.min}
          max={field.max}
          class="wow-input w-full rounded px-3 py-1.5"
          value={secsToMins(draft[field.key as keyof Settings])}
          oninput={(e) => {
            (draft as unknown as Record<string, number>)[field.key] = minsToSecs(Number(e.currentTarget.value));
            markDirty();
          }}
        />
      </label>
    {/each}

  </fieldset>

  {#if getSession().running}
    <p class="wow-label text-center">Stop session to edit</p>
  {/if}
  {#if validationError}
    <p class="text-red-500 text-xs font-wow">{validationError}</p>
  {/if}
  {#if saveError}
    <p class="text-red-500 text-xs font-wow">{saveError}</p>
  {/if}

  <button
    class="wow-btn w-full py-1.5 text-sm rounded"
    onclick={handleSave}
    disabled={!!validationError || getSession().running || !dirty}
  >Save Settings</button>
</div>
