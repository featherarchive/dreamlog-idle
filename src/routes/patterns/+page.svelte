<script lang="ts">
  import { onMount } from 'svelte';
  import { Chart, registerables } from 'chart.js';
  import { api, type DimHistory, type TagFrequency, type Stats } from '$lib/api';

  Chart.register(...registerables);

  let days = $state(30);
  let history = $state<DimHistory[]>([]);
  let tagFreqs = $state<TagFrequency[]>([]);
  let stats = $state<Stats>({ total_entries: 0, streak: 0, total_words: 0, avg_mood: null });
  let loading = $state(true);
  let charts: Chart[] = [];

  onMount(async () => {
    await load();
  });

  async function load() {
    loading = true;
    destroyCharts();
    [history, tagFreqs, stats] = await Promise.all([
      api.getMoodHistory(days),
      api.getTagFrequencies(days),
      api.getStats(),
    ]);
    loading = false;
    // Wait for DOM
    setTimeout(renderCharts, 50);
  }

  function destroyCharts() {
    charts.forEach(c => c.destroy());
    charts = [];
  }

  function renderCharts() {
    destroyCharts();

    // One line chart per mood dimension
    for (const h of history) {
      if (h.points.length < 2) continue;
      const canvas = document.getElementById(`chart-${h.dimension.id}`) as HTMLCanvasElement;
      if (!canvas) continue;
      const c = new Chart(canvas, {
        type: 'line',
        data: {
          labels: h.points.map(p => p.date.slice(5)), // MM-DD
          datasets: [{
            label: h.dimension.name,
            data: h.points.map(p => p.value),
            borderColor: h.dimension.color,
            backgroundColor: h.dimension.color + '20',
            fill: true,
            tension: 0.4,
            pointRadius: 3,
            pointHoverRadius: 6,
          }],
        },
        options: {
          responsive: true,
          maintainAspectRatio: false,
          plugins: { legend: { display: false } },
          scales: {
            y: {
              min: 0, max: 10,
              grid: { color: '#ffffff0a' },
              ticks: { color: '#9090a8', font: { size: 10 } },
            },
            x: {
              grid: { display: false },
              ticks: {
                color: '#9090a8',
                font: { size: 10 },
                maxTicksLimit: 10,
              },
            },
          },
        },
      });
      charts.push(c);
    }

    // Tag frequency bar chart
    if (tagFreqs.length > 0) {
      const canvas = document.getElementById('chart-tags') as HTMLCanvasElement;
      if (canvas) {
        const c = new Chart(canvas, {
          type: 'bar',
          data: {
            labels: tagFreqs.map(f => f.tag.name),
            datasets: [{
              label: 'Times used',
              data: tagFreqs.map(f => f.count),
              backgroundColor: tagFreqs.map(f => f.tag.color + 'cc'),
              borderColor: tagFreqs.map(f => f.tag.color),
              borderWidth: 1,
              borderRadius: 6,
            }],
          },
          options: {
            responsive: true,
            maintainAspectRatio: false,
            plugins: { legend: { display: false } },
            scales: {
              y: {
                beginAtZero: true,
                grid: { color: '#ffffff0a' },
                ticks: { color: '#9090a8', font: { size: 10 } },
              },
              x: {
                grid: { display: false },
                ticks: { color: '#9090a8', font: { size: 10 } },
              },
            },
          },
        });
        charts.push(c);
      }
    }
  }
</script>

<div class="page-header">
  <div>
    <div class="page-title">Patterns</div>
    <div class="page-subtitle">Mood trends and correlations over time</div>
  </div>
  <div style="display: flex; gap: 6px;">
    {#each [7, 30, 90, 365] as d}
      <button
        class="btn btn-sm"
        class:btn-primary={days === d}
        class:btn-ghost={days !== d}
        onclick={() => { days = d; load(); }}
      >{d}d</button>
    {/each}
  </div>
</div>

<div style="padding: var(--gap-lg); display: flex; flex-direction: column; gap: var(--gap-lg);">

  <!-- Stats row -->
  <div class="grid-3">
    <div class="stat-card">
      <div class="stat-value">{stats.total_entries}</div>
      <div class="stat-label">Total Entries</div>
    </div>
    <div class="stat-card">
      <div class="stat-value" style="color: var(--yellow);">{stats.streak}</div>
      <div class="stat-label">Day Streak 🔥</div>
    </div>
    <div class="stat-card">
      <div class="stat-value" style="color: var(--green);">
        {stats.avg_mood !== null ? stats.avg_mood.toFixed(1) : '—'}
      </div>
      <div class="stat-label">Avg Mood (all time)</div>
    </div>
  </div>

  <div class="stat-card" style="text-align: left;">
    <div style="font-size: 11px; color: var(--text2); margin-bottom: 4px;">Total words written</div>
    <div style="font-size: 24px; font-weight: 800; color: var(--blue);">{stats.total_words.toLocaleString()}</div>
  </div>

  {#if loading}
    <div class="empty-state">
      <div class="icon">⌇</div>
      <p>Loading patterns…</p>
    </div>
  {:else}

    <!-- Mood dimension charts -->
    {#each history as h (h.dimension.id)}
      <div class="card">
        <div style="display: flex; align-items: center; gap: 8px; margin-bottom: var(--gap);">
          <span style="font-size: 20px;">{h.dimension.emoji}</span>
          <div>
            <div style="font-weight: 700;">{h.dimension.name}</div>
            <div style="font-size: 11px; color: var(--text3);">
              {h.dimension.min_label} → {h.dimension.max_label}
            </div>
          </div>
          {#if h.points.length > 0}
            <span style="margin-left: auto; font-size: 13px; color: {h.dimension.color}; font-weight: 700;">
              avg {(h.points.reduce((a,p) => a + p.value, 0) / h.points.length).toFixed(1)}
            </span>
          {/if}
        </div>
        {#if h.points.length < 2}
          <div style="text-align: center; color: var(--text3); font-size: 13px; padding: 16px 0;">
            Not enough data for this period. Keep logging!
          </div>
        {:else}
          <div style="height: 160px; position: relative;">
            <canvas id="chart-{h.dimension.id}"></canvas>
          </div>
        {/if}
      </div>
    {/each}

    <!-- Tag frequency -->
    {#if tagFreqs.length > 0}
      <div class="card">
        <div class="section-label">Tag frequency (last {days} days)</div>
        <div style="height: 200px; position: relative; margin-top: var(--gap);">
          <canvas id="chart-tags"></canvas>
        </div>
      </div>
    {/if}

    {#if history.every(h => h.points.length === 0)}
      <div class="empty-state card">
        <div class="icon">✦</div>
        <p>No data for this period yet. Start logging to see patterns.</p>
      </div>
    {/if}

  {/if}
</div>
