<script lang="ts">
  import { onMount } from 'svelte';
  import { goto } from '$app/navigation';
  import { api, type CalendarDay } from '$lib/api';
  import { moodColor } from '$lib/stores';

  let year = $state(new Date().getFullYear());
  let month = $state(new Date().getMonth() + 1);
  let calData = $state<CalendarDay[]>([]);
  let loading = $state(true);

  const MONTHS = ['January','February','March','April','May','June',
                  'July','August','September','October','November','December'];
  const DAYS   = ['Sun','Mon','Tue','Wed','Thu','Fri','Sat'];

  onMount(() => loadMonth());

  async function loadMonth() {
    loading = true;
    calData = await api.getCalendarData(year, month);
    loading = false;
  }

  function prevMonth() {
    if (month === 1) { month = 12; year--; } else month--;
    loadMonth();
  }
  function nextMonth() {
    const now = new Date();
    if (year === now.getFullYear() && month === now.getMonth() + 1) return;
    if (month === 12) { month = 1; year++; } else month++;
    loadMonth();
  }

  // Build full grid: pad start of month
  const grid = $derived.by(() => {
    const firstDay = new Date(year, month - 1, 1).getDay();
    const daysInMonth = new Date(year, month, 0).getDate();
    const byDate: Record<string, CalendarDay> = {};
    for (const d of calData) byDate[d.date] = d;

    const cells: Array<{ date: string | null; day: CalendarDay | null }> = [];
    for (let i = 0; i < firstDay; i++) cells.push({ date: null, day: null });
    for (let d = 1; d <= daysInMonth; d++) {
      const iso = `${year}-${String(month).padStart(2,'0')}-${String(d).padStart(2,'0')}`;
      cells.push({ date: iso, day: byDate[iso] ?? null });
    }
    return cells;
  });

  const today = new Date().toISOString().slice(0, 10);
  const isCurrentMonth = $derived(
    year === new Date().getFullYear() && month === new Date().getMonth() + 1
  );

  function goToEntry(date: string) {
    goto(`/?date=${date}`);
  }
</script>

<div class="page-header">
  <div>
    <div class="page-title">Calendar</div>
    <div class="page-subtitle">Browse and navigate your entries</div>
  </div>
  <div class="date-nav">
    <button class="btn btn-ghost btn-icon" onclick={prevMonth}>‹</button>
    <span class="date-label">{MONTHS[month - 1]} {year}</span>
    <button class="btn btn-ghost btn-icon" onclick={nextMonth} disabled={isCurrentMonth}>›</button>
  </div>
</div>

<div style="padding: var(--gap-lg);">
  <div class="cal-legend">
    <div class="legend-item"><div class="legend-swatch" style="background: {moodColor(2)}"></div> Low</div>
    <div class="legend-item"><div class="legend-swatch" style="background: {moodColor(5)}"></div> Mid</div>
    <div class="legend-item"><div class="legend-swatch" style="background: {moodColor(9)}"></div> High</div>
    <div class="legend-item"><div class="legend-swatch has-dream"></div> Has entry</div>
  </div>

  <div class="cal-grid">
    {#each DAYS as d}
      <div class="day-header">{d}</div>
    {/each}

    {#each grid as cell (cell.date ?? 'empty-' + grid.indexOf(cell))}
      {#if !cell.date}
        <div class="cal-cell empty"></div>
      {:else}
        <button
          class="cal-cell day"
          class:today={cell.date === today}
          class:has-entry={!!cell.day}
          onclick={() => goToEntry(cell.date!)}
          style="--mood-bg: {cell.day ? moodColor(cell.day.avg_mood) : 'transparent'}"
          title={cell.day ? `Avg mood: ${cell.day.avg_mood?.toFixed(1) ?? 'N/A'}` : ''}
        >
          <span class="day-num">{parseInt(cell.date.slice(8))}</span>
          {#if cell.day?.has_dream}
            <div class="dream-dot"></div>
          {/if}
        </button>
      {/if}
    {/each}
  </div>
</div>

<style>
.cal-legend {
  display: flex;
  gap: 16px;
  margin-bottom: 16px;
  font-size: 12px;
  color: var(--text2);
}
.legend-item { display: flex; align-items: center; gap: 6px; }
.legend-swatch { width: 14px; height: 14px; border-radius: 3px; border: 1px solid var(--border); }
.legend-swatch.has-dream { background: var(--accent); opacity: 0.6; }

.cal-grid {
  display: grid;
  grid-template-columns: repeat(7, 1fr);
  gap: 6px;
}
.day-header {
  text-align: center;
  font-size: 11px;
  font-weight: 700;
  color: var(--text3);
  text-transform: uppercase;
  letter-spacing: 0.5px;
  padding: 4px 0 8px;
}
.cal-cell {
  aspect-ratio: 1;
  border-radius: var(--radius-sm);
  display: flex;
  flex-direction: column;
  align-items: center;
  justify-content: center;
  gap: 3px;
  position: relative;
  font-size: 13px;
  background: var(--bg2);
  border: 1px solid var(--border);
  cursor: default;
}
.cal-cell.empty { background: transparent; border-color: transparent; }
.cal-cell.day { cursor: pointer; transition: all 150ms ease; }
.cal-cell.day:hover { border-color: var(--accent); transform: scale(1.04); }
.cal-cell.day.has-entry { background: var(--mood-bg); border-color: transparent; }
.cal-cell.today { border-color: var(--accent) !important; box-shadow: 0 0 0 1px var(--accent); }
.day-num { font-weight: 600; color: var(--text); }
.cal-cell.today .day-num { color: var(--accent); }
.dream-dot {
  width: 5px; height: 5px;
  border-radius: 50%;
  background: var(--text2);
}
</style>
