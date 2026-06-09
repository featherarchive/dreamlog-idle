<script lang="ts">
  import { onMount } from 'svelte';
  import { api, type MoodDimension, type Tag } from '$lib/api';
  import { dimensions, tags, settings, loadGlobalState, applyTheme } from '$lib/stores';

  // ── Appearance ────────────────────────────────────────────────────────────
  const THEMES = [
    { id:'dark',      label:'Dark'      },
    { id:'light',     label:'Light'     },
    { id:'amoled',    label:'AMOLED'    },
    { id:'vaporwave', label:'Vaporwave' },
    { id:'cyberpunk', label:'Cyberpunk' },
    { id:'midnight',  label:'Midnight'  },
    { id:'forest',    label:'Forest'    },
    { id:'sunset',    label:'Sunset'    },
    { id:'sakura',    label:'Sakura'    },
    { id:'nord',      label:'Nord'      },
    { id:'ocean',     label:'Ocean'     },
    { id:'rose',      label:'Rose'      },
  ];
  const FONTS   = [
    { value: 'system',  label: 'System UI' },
    { value: 'serif',   label: 'Serif' },
    { value: 'mono',    label: 'Monospace' },
    { value: 'rounded', label: 'Rounded' },
  ];
  const DENSITIES = ['compact','comfortable','cozy'];

  let localSettings = $state<Record<string, string>>({});

  // ── Mood Dimensions ───────────────────────────────────────────────────────
  let editingDim = $state<Partial<MoodDimension> | null>(null);
  let dimModal = $state(false);

  // ── Tags ──────────────────────────────────────────────────────────────────
  let editingTag = $state<Partial<Tag> | null>(null);
  let tagModal = $state(false);

  onMount(async () => {
    await loadGlobalState();
    localSettings = { ...$settings };
  });

  async function saveSetting(key: string, value: string) {
    localSettings[key] = value;
    await api.setSetting(key, value);
    settings.set({ ...localSettings });
    applyTheme(localSettings);
  }

  // ── Dimension CRUD ────────────────────────────────────────────────────────
  function openNewDim() {
    editingDim = { name: '', emoji: '😊', color: '#7c3aed', min_label: 'Low', max_label: 'High', order_index: 0 };
    dimModal = true;
  }
  function openEditDim(d: MoodDimension) {
    editingDim = { ...d };
    dimModal = true;
  }
  async function saveDim() {
    if (!editingDim?.name?.trim()) return;
    const saved = await api.saveMoodDimension({
      id: editingDim.id,
      name: editingDim.name!,
      emoji: editingDim.emoji!,
      color: editingDim.color!,
      min_label: editingDim.min_label!,
      max_label: editingDim.max_label!,
      order_index: editingDim.order_index ?? 0,
    });
    const current = $dimensions;
    if (editingDim.id) {
      dimensions.set(current.map(d => d.id === saved.id ? saved : d));
    } else {
      dimensions.set([...current, saved]);
    }
    dimModal = false;
  }
  async function deleteDim(id: number) {
    await api.deleteMoodDimension(id);
    dimensions.set($dimensions.filter(d => d.id !== id));
  }
  async function moveDim(id: number, dir: -1 | 1) {
    const dims = [...$dimensions];
    const i = dims.findIndex(d => d.id === id);
    const j = i + dir;
    if (j < 0 || j >= dims.length) return;
    [dims[i], dims[j]] = [dims[j], dims[i]];
    const ids = dims.map(d => d.id);
    await api.reorderMoodDimensions(ids);
    dims.forEach((d, idx) => { d.order_index = idx; });
    dimensions.set(dims);
  }

  // ── Tag CRUD ──────────────────────────────────────────────────────────────
  function openNewTag() {
    editingTag = { name: '', color: '#6366f1' };
    tagModal = true;
  }
  function openEditTag(t: Tag) {
    editingTag = { ...t };
    tagModal = true;
  }
  async function saveTag() {
    if (!editingTag?.name?.trim()) return;
    const saved = await api.saveTag({
      id: editingTag.id,
      name: editingTag.name!,
      color: editingTag.color!,
    });
    const current = $tags;
    if (editingTag.id) {
      tags.set(current.map(t => t.id === saved.id ? saved : t));
    } else {
      tags.set([...current, saved].sort((a,b) => a.name.localeCompare(b.name)));
    }
    tagModal = false;
  }
  async function deleteTag(id: number) {
    await api.deleteTag(id);
    tags.set($tags.filter(t => t.id !== id));
  }

  let hardResetConfirm = $state(false);
  async function hardReset() {
    if (!hardResetConfirm) { hardResetConfirm = true; return; }
    await api.setSetting('sunmoon_state', '');
    hardResetConfirm = false;
    window.location.reload();
  }
</script>

<div class="page-header">
  <div>
    <div class="page-title">Settings</div>
    <div class="page-subtitle">Customize your experience</div>
  </div>
</div>

<div style="padding: var(--gap-lg); display: flex; flex-direction: column; gap: var(--gap-lg); max-width: 720px;">

  <!-- ── Appearance ─────────────────────────────────────────────────────── -->
  <div class="card" style="display: flex; flex-direction: column; gap: var(--gap);">
    <div class="section-label">Appearance</div>

    <div class="setting-row">
      <div class="setting-label">Theme</div>
      <div style="display: flex; gap: 6px; flex-wrap: wrap;">
        {#each THEMES as t}
          <button
            class="btn btn-sm"
            class:btn-primary={localSettings.theme === t.id}
            class:btn-ghost={localSettings.theme !== t.id}
            onclick={() => saveSetting('theme', t.id)}
          >{t.label}</button>
        {/each}
      </div>
    </div>

    <hr class="divider" />

    <div class="setting-row">
      <div class="setting-label">Accent color</div>
      <div style="display: flex; align-items: center; gap: 10px;">
        <input
          type="color"
          value={localSettings.accent ?? '#7c3aed'}
          oninput={(e) => saveSetting('accent', (e.target as HTMLInputElement).value)}
        />
        <span style="font-size: 13px; color: var(--text2); font-family: var(--font-mono);">
          {localSettings.accent ?? '#7c3aed'}
        </span>
        <div style="display: flex; gap: 6px; flex-wrap: wrap;">
          {#each ['#7c3aed','#3b82f6','#10b981','#f59e0b','#ef4444','#ec4899','#06b6d4'] as c}
            <button
              class="swatch"
              style="background: {c}; border-color: {localSettings.accent === c ? '#fff' : 'transparent'}"
              onclick={() => saveSetting('accent', c)}
              title={c}
            ></button>
          {/each}
        </div>
      </div>
    </div>

    <hr class="divider" />

    <div class="setting-row">
      <div class="setting-label">Font</div>
      <select class="input" style="width: 180px;"
        value={localSettings.font ?? 'system'}
        onchange={(e) => saveSetting('font', (e.target as HTMLSelectElement).value)}
      >
        {#each FONTS as f}
          <option value={f.value}>{f.label}</option>
        {/each}
      </select>
    </div>

    <hr class="divider" />

    <div class="setting-row">
      <div class="setting-label">Border radius</div>
      <div style="display: flex; align-items: center; gap: 10px; width: 200px;">
        <input
          type="range" min="0" max="24" step="2"
          value={localSettings.radius ?? '12'}
          oninput={(e) => saveSetting('radius', (e.target as HTMLInputElement).value)}
        />
        <span style="font-size: 12px; color: var(--text2); width: 32px; text-align: right; font-variant-numeric: tabular-nums;">
          {localSettings.radius ?? '12'}px
        </span>
      </div>
    </div>

    <hr class="divider" />

    <div class="setting-row">
      <div class="setting-label">Density</div>
      <div style="display: flex; gap: 6px;">
        {#each DENSITIES as d}
          <button
            class="btn btn-sm"
            class:btn-primary={localSettings.density === d}
            class:btn-ghost={localSettings.density !== d}
            onclick={() => saveSetting('density', d)}
          >{d}</button>
        {/each}
      </div>
    </div>
  </div>

  <!-- ── Mood Dimensions ────────────────────────────────────────────────── -->
  <div class="card" style="display: flex; flex-direction: column; gap: var(--gap);">
    <div style="display: flex; align-items: center; justify-content: space-between;">
      <div class="section-label" style="margin: 0;">Mood Dimensions</div>
      <button class="btn btn-primary btn-sm" onclick={openNewDim}>+ Add</button>
    </div>

    {#each $dimensions as dim, i (dim.id)}
      <div class="list-item">
        <div style="display: flex; align-items: center; gap: 8px; flex: 1;">
          <span style="font-size: 20px;">{dim.emoji}</span>
          <div>
            <div style="font-size: 13px; font-weight: 600;">{dim.name}</div>
            <div style="font-size: 11px; color: var(--text3);">{dim.min_label} → {dim.max_label}</div>
          </div>
          <div class="color-dot" style="background: {dim.color}; margin-left: auto;"></div>
        </div>
        <div style="display: flex; gap: 4px;">
          <button class="btn btn-ghost btn-icon btn-sm" onclick={() => moveDim(dim.id, -1)} disabled={i === 0}>↑</button>
          <button class="btn btn-ghost btn-icon btn-sm" onclick={() => moveDim(dim.id, 1)} disabled={i === $dimensions.length - 1}>↓</button>
          <button class="btn btn-ghost btn-sm" onclick={() => openEditDim(dim)}>Edit</button>
          <button class="btn btn-danger btn-sm" onclick={() => deleteDim(dim.id)}>✕</button>
        </div>
      </div>
    {/each}
  </div>

  <!-- ── Tags ───────────────────────────────────────────────────────────── -->
  <div class="card" style="display: flex; flex-direction: column; gap: var(--gap);">
    <div style="display: flex; align-items: center; justify-content: space-between;">
      <div class="section-label" style="margin: 0;">Tags</div>
      <button class="btn btn-primary btn-sm" onclick={openNewTag}>+ Add</button>
    </div>

    <div style="display: flex; flex-wrap: wrap; gap: 6px;">
      {#each $tags as tag (tag.id)}
        <div class="tag-manage" style="--tag-color: {tag.color}">
          <span class="tag selected" style="--tag-color: {tag.color}; cursor: default;">{tag.name}</span>
          <button class="btn btn-ghost btn-sm" style="padding: 2px 8px;" onclick={() => openEditTag(tag)}>Edit</button>
          <button class="btn btn-danger btn-sm" style="padding: 2px 8px;" onclick={() => deleteTag(tag.id)}>✕</button>
        </div>
      {/each}
      {#if $tags.length === 0}
        <p style="color: var(--text3); font-size: 13px;">No tags yet. Create one above.</p>
      {/if}
    </div>
  </div>

  <!-- ── Danger Zone ──────────────────────────────────────────────────────── -->
  <div class="card" style="display: flex; flex-direction: column; gap: var(--gap); border-color: color-mix(in srgb, var(--red) 30%, transparent);">
    <div class="section-label" style="color: var(--red);">Danger Zone</div>
    <p style="font-size: 13px; color: var(--text2);">
      Hard reset wipes all Sun &amp; Moon game progress. Journal entries, profile, and settings are kept.
    </p>
    <button
      class="btn"
      class:btn-danger={!hardResetConfirm}
      style={hardResetConfirm ? 'background:#ef4444;color:#fff;border-color:#ef4444;' : ''}
      onclick={hardReset}
      onblur={() => { hardResetConfirm = false; }}
    >
      {hardResetConfirm ? '⚠️ Click again to confirm — this cannot be undone' : 'Hard Reset Everything'}
    </button>
  </div>

</div>

<!-- ── Dimension Modal ──────────────────────────────────────────────────── -->
{#if dimModal && editingDim}
  <!-- svelte-ignore a11y_click_events_have_key_events -->
  <!-- svelte-ignore a11y_no_static_element_interactions -->
  <div class="modal-overlay" onclick={() => { dimModal = false; }}>
    <div class="modal" onclick={(e) => e.stopPropagation()}>
      <div class="modal-title">{editingDim.id ? 'Edit' : 'New'} Mood Dimension</div>

      <div style="display: flex; flex-direction: column; gap: 12px;">
        <div>
          <div class="section-label">Name</div>
          <input class="input" bind:value={editingDim.name} placeholder="e.g. Gratitude" />
        </div>
        <div>
          <div class="section-label">Emoji</div>
          <input class="input" bind:value={editingDim.emoji} placeholder="😊" style="width: 80px;" />
        </div>
        <div>
          <div class="section-label">Color</div>
          <input type="color" bind:value={editingDim.color} />
        </div>
        <div class="grid-2">
          <div>
            <div class="section-label">Min label</div>
            <input class="input" bind:value={editingDim.min_label} placeholder="Low" />
          </div>
          <div>
            <div class="section-label">Max label</div>
            <input class="input" bind:value={editingDim.max_label} placeholder="High" />
          </div>
        </div>
      </div>

      <div class="modal-actions">
        <button class="btn btn-ghost" onclick={() => { dimModal = false; }}>Cancel</button>
        <button class="btn btn-primary" onclick={saveDim}>Save</button>
      </div>
    </div>
  </div>
{/if}

<!-- ── Tag Modal ────────────────────────────────────────────────────────── -->
{#if tagModal && editingTag}
  <!-- svelte-ignore a11y_click_events_have_key_events -->
  <!-- svelte-ignore a11y_no_static_element_interactions -->
  <div class="modal-overlay" onclick={() => { tagModal = false; }}>
    <div class="modal" style="width: 360px;" onclick={(e) => e.stopPropagation()}>
      <div class="modal-title">{editingTag.id ? 'Edit' : 'New'} Tag</div>

      <div style="display: flex; flex-direction: column; gap: 12px;">
        <div>
          <div class="section-label">Name</div>
          <input class="input" bind:value={editingTag.name} placeholder="e.g. lucid, nightmare, recurring" />
        </div>
        <div>
          <div class="section-label">Color</div>
          <div style="display: flex; align-items: center; gap: 10px;">
            <input type="color" bind:value={editingTag.color} />
            <div style="display: flex; gap: 6px; flex-wrap: wrap;">
              {#each ['#6366f1','#f59e0b','#ef4444','#10b981','#3b82f6','#ec4899','#8b5cf6'] as c}
                <button
                  class="swatch"
                  aria-label="Select color {c}"
                  style="background: {c}; border-color: {editingTag.color === c ? '#fff' : 'transparent'}"
                  onclick={() => { editingTag!.color = c; }}
                ></button>
              {/each}
            </div>
          </div>
        </div>
      </div>

      <div class="modal-actions">
        <button class="btn btn-ghost" onclick={() => { tagModal = false; }}>Cancel</button>
        <button class="btn btn-primary" onclick={saveTag}>Save</button>
      </div>
    </div>
  </div>
{/if}

<style>
.setting-row {
  display: flex;
  align-items: center;
  gap: var(--gap);
  flex-wrap: wrap;
}
.setting-label {
  font-size: 13px;
  font-weight: 500;
  color: var(--text);
  min-width: 120px;
}
.swatch {
  width: 22px;
  height: 22px;
  border-radius: 50%;
  border: 2px solid transparent;
  cursor: pointer;
  padding: 0;
  transition: transform 150ms;
}
.swatch:hover { transform: scale(1.2); }
.color-dot {
  width: 12px; height: 12px;
  border-radius: 50%;
  flex-shrink: 0;
}
.list-item {
  display: flex;
  align-items: center;
  gap: 8px;
  padding: 10px 12px;
  background: var(--bg3);
  border-radius: var(--radius-sm);
  border: 1px solid var(--border);
}
.tag-manage {
  display: flex;
  align-items: center;
  gap: 4px;
}
</style>
