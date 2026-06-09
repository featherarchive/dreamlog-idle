<script lang="ts">
  import { onMount, onDestroy } from 'svelte';
  import { page } from '$app/stores';
  import { goto } from '$app/navigation';
  import { api, type EntryFull } from '$lib/api';
  import { dimensions, tags } from '$lib/stores';
  import { todayStr, formatDate, prevDay, nextDay } from '$lib/stores';
  import MoodSlider from '$lib/components/MoodSlider.svelte';
  import TagPicker from '$lib/components/TagPicker.svelte';

  let currentDate = $state(todayStr());
  let entry = $state<EntryFull | null>(null);
  let dreamText = $state('');
  let notes = $state('');
  let moodValues = $state<Record<number, number>>({});
  let selectedTagIds = $state<number[]>([]);
  let saving = $state(false);
  let saved = $state(false);
  let saveTimeout: ReturnType<typeof setTimeout>;
  let textTimeout: ReturnType<typeof setTimeout>;
  let deleteConfirm = $state(false);

  const isToday = $derived(currentDate === todayStr());
  const isFuture = $derived(currentDate > todayStr());

  onMount(async () => {
    const dateParam = new URLSearchParams(window.location.search).get('date');
    if (dateParam) currentDate = dateParam;
    await loadEntry();
  });

  // React to URL changes
  $effect(() => {
    const dateParam = $page.url.searchParams.get('date');
    const d = dateParam ?? todayStr();
    if (d !== currentDate) {
      currentDate = d;
      loadEntry();
    }
  });

  async function loadEntry() {
    entry = await api.getEntry(currentDate);
    dreamText = entry?.dream_text ?? '';
    notes = entry?.notes ?? '';
    selectedTagIds = entry?.tags.map(t => t.id) ?? [];
    moodValues = {};
    for (const mv of (entry?.mood_values ?? [])) {
      moodValues[mv.dimension_id] = mv.value;
    }
    // Default unset dims to 5
    for (const d of $dimensions) {
      if (!(d.id in moodValues)) moodValues[d.id] = 5;
    }
  }

  function scheduleTextSave() {
    saved = false;
    clearTimeout(textTimeout);
    textTimeout = setTimeout(saveText, 800);
  }

  async function saveText() {
    if (isFuture) return;
    saving = true;
    await api.saveEntryText(currentDate, dreamText, notes);
    saving = false;
    saved = true;
    clearTimeout(saveTimeout);
    saveTimeout = setTimeout(() => { saved = false; }, 2000);
  }

  async function handleMoodChange(dimId: number, value: number) {
    if (isFuture) return;
    moodValues[dimId] = value;
    await api.setMoodValue(currentDate, dimId, value);
  }

  async function handleTagChange(ids: number[]) {
    if (isFuture) return;
    selectedTagIds = ids;
    await api.setEntryTags(currentDate, ids);
  }

  onDestroy(() => { clearTimeout(textTimeout); clearTimeout(saveTimeout); });

  function goDate(d: string) {
    currentDate = d;
    goto(`/?date=${d}`, { replaceState: true });
    loadEntry();
  }

  async function handleDelete() {
    if (!deleteConfirm) { deleteConfirm = true; return; }
    await api.deleteEntry(currentDate);
    deleteConfirm = false;
    await loadEntry();
  }
</script>

<div class="page-header">
  <div>
    <div class="page-title">
      {#if isToday}Today{:else if isFuture}Future{:else}Past Entry{/if}
    </div>
    <div class="page-subtitle">{formatDate(currentDate)}</div>
  </div>

  <div style="display: flex; align-items: center; gap: 8px;">
    {#if saving}
      <span style="font-size: 12px; color: var(--text3);">Saving…</span>
    {:else if saved}
      <span style="font-size: 12px; color: var(--green);">✓ Saved</span>
    {/if}

    <div class="date-nav">
      <button class="btn btn-ghost btn-icon" onclick={() => goDate(prevDay(currentDate))} title="Previous day">‹</button>
      {#if !isToday}
        <button class="btn btn-ghost btn-sm" onclick={() => goDate(todayStr())}>Today</button>
      {/if}
      <button
        class="btn btn-ghost btn-icon"
        onclick={() => goDate(nextDay(currentDate))}
        disabled={isToday}
        title="Next day"
      >›</button>
    </div>

    {#if entry && (entry.dream_text || entry.notes)}
      <button
        class="btn btn-sm"
        class:btn-danger={deleteConfirm}
        class:btn-ghost={!deleteConfirm}
        onclick={handleDelete}
        onblur={() => { deleteConfirm = false; }}
      >
        {deleteConfirm ? 'Confirm delete' : 'Delete'}
      </button>
    {/if}
  </div>
</div>

<div style="padding: var(--gap-lg); display: flex; flex-direction: column; gap: var(--gap-lg); max-width: 860px;">

  {#if isFuture}
    <div class="empty-state card">
      <div class="icon">🔮</div>
      <p>Can't log future entries. Come back then.</p>
    </div>
  {:else}

    <!-- Dream section -->
    <div class="card" style="display: flex; flex-direction: column; gap: var(--gap-sm);">
      <div class="section-label">Dream</div>
      <textarea
        class="input"
        style="min-height: 200px; font-family: var(--font); line-height: 1.7; font-size: 14px;"
        placeholder="Describe your dream… What happened? Who was there? How did it feel?"
        bind:value={dreamText}
        oninput={scheduleTextSave}
      ></textarea>
    </div>

    <!-- Mood dimensions -->
    <div class="card" style="display: flex; flex-direction: column; gap: var(--gap);">
      <div class="section-label">Mood & Feelings</div>
      {#if $dimensions.length === 0}
        <p style="color: var(--text3); font-size: 13px;">No dimensions configured. Add some in Settings.</p>
      {:else}
        {#each $dimensions as dim (dim.id)}
          <MoodSlider
            dimension={dim}
            value={moodValues[dim.id] ?? 5}
            onchange={(v) => handleMoodChange(dim.id, v)}
          />
        {/each}
      {/if}
    </div>

    <!-- Tags -->
    <div class="card" style="display: flex; flex-direction: column; gap: var(--gap-sm);">
      <div class="section-label">Tags</div>
      <TagPicker
        allTags={$tags}
        selectedIds={selectedTagIds}
        onchange={handleTagChange}
      />
    </div>

    <!-- Notes -->
    <div class="card" style="display: flex; flex-direction: column; gap: var(--gap-sm);">
      <div class="section-label">Notes & Reflections</div>
      <textarea
        class="input"
        style="min-height: 120px; font-family: var(--font); line-height: 1.7; font-size: 14px;"
        placeholder="Any additional thoughts, patterns you noticed, things to reflect on…"
        bind:value={notes}
        oninput={scheduleTextSave}
      ></textarea>
    </div>

    <!-- Accept entry -->
    <div style="display:flex; align-items:center; gap:12px;">
      <button
        class="btn btn-primary"
        style="padding: 10px 24px; font-size: 14px;"
        onclick={saveText}
        disabled={saving}
      >
        {saving ? 'Saving…' : '✓ Accept Entry'}
      </button>
      {#if saved}
        <span style="font-size: 13px; color: var(--green);">Entry saved — streak updated!</span>
      {/if}
    </div>

  {/if}
</div>
