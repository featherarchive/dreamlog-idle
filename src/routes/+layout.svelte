<script lang="ts">
  import '../app.css';
  import { onMount, onDestroy } from 'svelte';
  import { page } from '$app/stores';
  import { loadGlobalState, todayStr, settings } from '$lib/stores';
  import { api, type EntryFull } from '$lib/api';
  import { goto } from '$app/navigation';

  let { children } = $props();

  let streak        = $state(0);
  let searchOpen    = $state(false);
  let searchQuery   = $state('');
  let searchResults = $state<EntryFull[]>([]);
  let searchTimeout: ReturnType<typeof setTimeout>;

  // Profile (read from settings store — updates reactively)
  const profileName        = $derived($settings['profile_name']         ?? '');
  const profileAvatar      = $derived($settings['profile_avatar']       ?? '🌙');
  const profileAvatarColor = $derived($settings['profile_avatar_color'] ?? '#7c3aed');

  onMount(async () => {
    await loadGlobalState();
    const stats = await api.getStats();
    streak = stats.streak;
  });

  // Sun & Moon first — journal second
  const navItems = [
    { href: '/sunmoon',  icon: '☽',  label: 'Sun & Moon', special: true  },
    { href: '/',         icon: '✦',  label: 'Journal',    special: false },
    { href: '/calendar', icon: '⬡',  label: 'Calendar',   special: false },
    { href: '/patterns', icon: '⌇',  label: 'Patterns',   special: false },
    { href: '/settings', icon: '⊙',  label: 'Settings',   special: false },
  ];

  function isActive(href: string) {
    if (href === '/') return $page.url.pathname === '/';
    return $page.url.pathname.startsWith(href);
  }

  function openSearch()  { searchOpen = true; searchQuery = ''; searchResults = []; }
  function closeSearch() { searchOpen = false; }

  async function handleSearch(e: Event) {
    const q = (e.target as HTMLInputElement).value;
    searchQuery = q;
    clearTimeout(searchTimeout);
    if (q.trim().length < 2) { searchResults = []; return; }
    searchTimeout = setTimeout(async () => {
      searchResults = await api.searchEntries(q.trim());
    }, 250);
  }

  function goToEntry(date: string) { closeSearch(); goto(`/?date=${date}`); }
  function handleSearchKey(e: KeyboardEvent) { if (e.key === 'Escape') closeSearch(); }

  onDestroy(() => clearTimeout(searchTimeout));

  function handleKeydown(e: KeyboardEvent) {
    if ((e.metaKey || e.ctrlKey) && e.key === 'k') { e.preventDefault(); openSearch(); }
    if (e.key === 'Escape') closeSearch();
  }
</script>

<svelte:window onkeydown={handleKeydown} />

<div class="app-shell">
  <nav class="sidebar">
    <div class="nav-brand">
      <span>◈</span> DreamLog
    </div>

    <!-- Profile card -->
    <a href="/profile" class="profile-card" class:active={isActive('/profile')}>
      <div class="profile-avatar" style="background: {profileAvatarColor};">
        {profileAvatar}
      </div>
      <div class="profile-info">
        <div class="profile-name">{profileName || 'Set your name'}</div>
        <div class="profile-link">View profile →</div>
      </div>
    </a>

    <div class="nav-items">
      {#each navItems as item}
        <a
          href={item.href}
          class="nav-item"
          class:active={isActive(item.href)}
          class:nav-sunmoon={item.special}
        >
          <span class="nav-icon">{item.icon}</span>
          {item.label}
          {#if item.special}
            <span class="sunmoon-pip"></span>
          {/if}
        </a>
      {/each}

      <button class="nav-item" onclick={openSearch}>
        <span class="nav-icon">⌕</span>
        Search
        <span style="margin-left: auto; font-size: 10px; color: var(--text3)">⌘K</span>
      </button>
    </div>

    <div class="nav-bottom">
      {#if streak > 0}
        <div class="streak-badge">🔥 {streak} day streak</div>
      {:else}
        <div class="streak-badge" style="color: var(--text3); background: var(--bg3);">
          Write today to start a streak
        </div>
      {/if}
    </div>
  </nav>

  <main class="main-content">
    {@render children()}
  </main>
</div>

{#if searchOpen}
  <!-- svelte-ignore a11y_click_events_have_key_events -->
  <!-- svelte-ignore a11y_no_static_element_interactions -->
  <div class="search-overlay" onclick={closeSearch}>
    <div class="search-box" onclick={(e) => e.stopPropagation()}>
      <div style="padding: 12px 16px; border-bottom: 1px solid var(--border);">
        <input
          class="input"
          style="border: none; background: transparent; font-size: 15px; padding: 4px 0;"
          placeholder="Search dreams and notes…"
          value={searchQuery}
          oninput={handleSearch}
          onkeydown={handleSearchKey}
          autofocus
        />
      </div>
      <div class="search-results">
        {#if searchResults.length === 0 && searchQuery.length >= 2}
          <div class="empty-state" style="padding: 24px;">
            <p>No entries found for "{searchQuery}"</p>
          </div>
        {:else}
          {#each searchResults as entry (entry.id)}
            <button class="search-result-item w-full" style="text-align:left; background:none; border:none; cursor:pointer;" onclick={() => goToEntry(entry.date)}>
              <div style="font-size: 12px; color: var(--text2); margin-bottom: 4px;">{entry.date}</div>
              <div style="font-size: 13px; color: var(--text); white-space: nowrap; overflow: hidden; text-overflow: ellipsis;">
                {entry.dream_text.slice(0, 120) || entry.notes.slice(0, 120) || '(empty)'}
              </div>
            </button>
          {/each}
        {/if}
      </div>
    </div>
  </div>
{/if}

<style>
/* Profile card */
.profile-card {
  display: flex;
  align-items: center;
  gap: 10px;
  margin: 6px 8px 4px;
  padding: 9px 10px;
  background: var(--bg3);
  border: 1px solid var(--border);
  border-radius: var(--radius-sm);
  text-decoration: none;
  transition: all 150ms;
  cursor: pointer;
}
.profile-card:hover, .profile-card.active {
  background: var(--bg4);
  border-color: var(--accent);
}
.profile-avatar {
  width: 32px; height: 32px;
  border-radius: 50%;
  display: flex; align-items: center; justify-content: center;
  font-size: 16px;
  flex-shrink: 0;
  box-shadow: 0 2px 8px rgba(0,0,0,0.3);
}
.profile-info { overflow: hidden; }
.profile-name {
  font-size: 12px; font-weight: 600;
  color: var(--text);
  white-space: nowrap; overflow: hidden; text-overflow: ellipsis;
}
.profile-link { font-size: 10px; color: var(--text3); margin-top: 1px; }

/* Sun & Moon special nav item */
.nav-sunmoon {
  background: linear-gradient(135deg,
    color-mix(in srgb, var(--accent) 20%, transparent),
    color-mix(in srgb, var(--accent2, var(--accent)) 10%, transparent)
  ) !important;
  border: 1px solid color-mix(in srgb, var(--accent) 35%, transparent) !important;
  color: var(--accent) !important;
  font-weight: 700 !important;
  position: relative;
  margin-bottom: 4px;
}
.nav-sunmoon:hover {
  background: linear-gradient(135deg,
    color-mix(in srgb, var(--accent) 30%, transparent),
    color-mix(in srgb, var(--accent2, var(--accent)) 18%, transparent)
  ) !important;
  border-color: var(--accent) !important;
}
.nav-sunmoon.active {
  background: linear-gradient(135deg,
    color-mix(in srgb, var(--accent) 40%, transparent),
    color-mix(in srgb, var(--accent2, var(--accent)) 25%, transparent)
  ) !important;
}

.sunmoon-pip {
  margin-left: auto;
  width: 6px; height: 6px;
  border-radius: 50%;
  background: var(--accent);
  box-shadow: 0 0 6px 2px var(--accent);
  animation: pip-pulse 2s ease-in-out infinite;
}
@keyframes pip-pulse {
  0%,100% { opacity: 1; box-shadow: 0 0 6px 2px var(--accent); }
  50%      { opacity: 0.5; box-shadow: 0 0 2px 1px var(--accent); }
}
</style>
