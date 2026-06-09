<script lang="ts">
  import { onMount } from 'svelte';
  import { api } from '$lib/api';

  // Profile fields stored as settings keys
  let name        = $state('');
  let bio         = $state('');
  let avatarEmoji = $state('🌙');
  let avatarColor = $state('#7c3aed');
  let accentColor = $state('#7c3aed');
  let timezone    = $state('');
  let journalGoal = $state(1); // days per week goal
  let loaded      = $state(false);
  let saved       = $state(false);
  let saveTimeout: ReturnType<typeof setTimeout>;

  const AVATAR_EMOJIS = [
    '🌙','☀️','⭐','🌌','🌠','🌊','🔮','🦋','🌸','🌿',
    '🦅','🐉','🌺','🍃','💫','🔥','❄️','🌀','🎭','🧿',
    '🌈','🦄','🐺','🦁','🎇','🌙','🏔️','🗝️','📖','✨'
  ];

  const ACCENT_PRESETS = [
    '#7c3aed','#3b82f6','#10b981','#f59e0b',
    '#ef4444','#ec4899','#06b6d4','#8b5cf6',
  ];

  const AVATAR_COLOR_PRESETS = [
    '#1a0535','#0d1b2a','#0f172a','#14532d',
    '#450a0a','#1e1b4b','#0c4a6e','#431407',
  ];

  onMount(async () => {
    const s = await api.getSettings();
    name        = s['profile_name']        ?? '';
    bio         = s['profile_bio']         ?? '';
    avatarEmoji = s['profile_avatar']      ?? '🌙';
    avatarColor = s['profile_avatar_color']?? '#7c3aed';
    accentColor = s['accent']              ?? '#7c3aed';
    timezone    = s['profile_timezone']    ?? Intl.DateTimeFormat().resolvedOptions().timeZone;
    journalGoal = parseInt(s['profile_goal'] ?? '1');
    loaded = true;
  });

  async function save() {
    await Promise.all([
      api.setSetting('profile_name',        name),
      api.setSetting('profile_bio',         bio),
      api.setSetting('profile_avatar',      avatarEmoji),
      api.setSetting('profile_avatar_color',avatarColor),
      api.setSetting('profile_timezone',    timezone),
      api.setSetting('profile_goal',        String(journalGoal)),
    ]);
    saved = true;
    clearTimeout(saveTimeout);
    saveTimeout = setTimeout(() => { saved = false; }, 2000);
  }

  function scheduleAutoSave() {
    clearTimeout(saveTimeout);
    saved = false;
    saveTimeout = setTimeout(save, 1000);
  }
</script>

<div class="page-header">
  <div>
    <div class="page-title">Profile</div>
    <div class="page-subtitle">Your personal identity</div>
  </div>
  {#if saved}
    <span style="font-size: 12px; color: var(--green);">✓ Saved</span>
  {/if}
</div>

{#if loaded}
<div style="padding: var(--gap-lg); display: flex; flex-direction: column; gap: var(--gap-lg); max-width: 640px;">

  <!-- Avatar preview -->
  <div class="card" style="display: flex; align-items: center; gap: var(--gap-lg);">
    <div class="avatar-preview" style="background: {avatarColor};">
      <span class="avatar-emoji">{avatarEmoji}</span>
    </div>
    <div>
      <div style="font-size: 20px; font-weight: 800;">{name || 'Your Name'}</div>
      <div style="font-size: 13px; color: var(--text2); margin-top: 4px;">{bio || 'No bio yet'}</div>
    </div>
  </div>

  <!-- Name & Bio -->
  <div class="card" style="display: flex; flex-direction: column; gap: var(--gap);">
    <div class="section-label">Identity</div>
    <div>
      <div style="font-size: 12px; color: var(--text2); margin-bottom: 6px;">Display name</div>
      <input
        class="input"
        placeholder="What should we call you?"
        bind:value={name}
        oninput={scheduleAutoSave}
        maxlength="32"
      />
    </div>
    <div>
      <div style="font-size: 12px; color: var(--text2); margin-bottom: 6px;">Bio</div>
      <textarea
        class="input"
        style="min-height: 80px; resize: none;"
        placeholder="A few words about yourself…"
        bind:value={bio}
        oninput={scheduleAutoSave}
        maxlength="200"
      ></textarea>
      <div style="font-size: 11px; color: var(--text3); text-align: right; margin-top: 4px;">{bio.length}/200</div>
    </div>
  </div>

  <!-- Avatar -->
  <div class="card" style="display: flex; flex-direction: column; gap: var(--gap);">
    <div class="section-label">Avatar</div>

    <div>
      <div style="font-size: 12px; color: var(--text2); margin-bottom: 8px;">Emoji</div>
      <div class="emoji-grid">
        {#each AVATAR_EMOJIS as emoji}
          <button
            class="emoji-btn"
            class:selected={avatarEmoji === emoji}
            onclick={() => { avatarEmoji = emoji; scheduleAutoSave(); }}
            title={emoji}
          >{emoji}</button>
        {/each}
      </div>
    </div>

    <div>
      <div style="font-size: 12px; color: var(--text2); margin-bottom: 8px;">Background color</div>
      <div style="display: flex; align-items: center; gap: 10px; flex-wrap: wrap;">
        <input
          type="color"
          bind:value={avatarColor}
          oninput={scheduleAutoSave}
        />
        {#each AVATAR_COLOR_PRESETS as c}
          <button
            class="swatch-lg"
            style="background: {c}; outline-color: {avatarColor === c ? 'var(--text)' : 'transparent'}"
            onclick={() => { avatarColor = c; scheduleAutoSave(); }}
            aria-label="Select background color {c}"
          ></button>
        {/each}
      </div>
    </div>
  </div>

  <!-- Journal preferences -->
  <div class="card" style="display: flex; flex-direction: column; gap: var(--gap);">
    <div class="section-label">Journal Preferences</div>

    <div>
      <div style="font-size: 12px; color: var(--text2); margin-bottom: 6px;">Timezone</div>
      <input
        class="input"
        bind:value={timezone}
        oninput={scheduleAutoSave}
        placeholder="e.g. Europe/London"
      />
      <div style="font-size: 11px; color: var(--text3); margin-top: 4px;">
        Detected: {Intl.DateTimeFormat().resolvedOptions().timeZone}
      </div>
    </div>

    <div>
      <div style="font-size: 12px; color: var(--text2); margin-bottom: 8px;">
        Weekly writing goal — {journalGoal} day{journalGoal !== 1 ? 's' : ''}/week
      </div>
      <input
        type="range" min="1" max="7" step="1"
        style="--accent: var(--accent);"
        bind:value={journalGoal}
        oninput={scheduleAutoSave}
      />
      <div style="display: flex; justify-content: space-between; font-size: 11px; color: var(--text3); margin-top: 4px;">
        <span>1 day</span>
        <span>Every day</span>
      </div>
    </div>
  </div>

  <button class="btn btn-primary" onclick={save} style="align-self: flex-start;">
    Save Profile
  </button>

</div>
{/if}

<style>
.avatar-preview {
  width: 80px;
  height: 80px;
  border-radius: 50%;
  display: flex;
  align-items: center;
  justify-content: center;
  flex-shrink: 0;
  box-shadow: 0 4px 24px rgba(0,0,0,0.4);
}
.avatar-emoji { font-size: 38px; }

.emoji-grid {
  display: flex;
  flex-wrap: wrap;
  gap: 6px;
}
.emoji-btn {
  width: 38px;
  height: 38px;
  border-radius: 8px;
  border: 2px solid transparent;
  background: var(--bg3);
  font-size: 20px;
  cursor: pointer;
  transition: all 150ms;
  display: flex;
  align-items: center;
  justify-content: center;
}
.emoji-btn:hover   { background: var(--bg4); transform: scale(1.1); }
.emoji-btn.selected {
  border-color: var(--accent);
  background: color-mix(in srgb, var(--accent) 15%, transparent);
}

.swatch-lg {
  width: 28px;
  height: 28px;
  border-radius: 8px;
  border: none;
  cursor: pointer;
  outline: 2px solid transparent;
  outline-offset: 2px;
  transition: transform 150ms, outline-color 150ms;
}
.swatch-lg:hover { transform: scale(1.15); }
</style>
