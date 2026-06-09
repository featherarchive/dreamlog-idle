<script lang="ts">
  import type { MoodDimension } from '$lib/api';

  let {
    dimension,
    value = $bindable(5),
    onchange,
  }: {
    dimension: MoodDimension;
    value?: number;
    onchange?: (value: number) => void;
  } = $props();

  function handleInput(e: Event) {
    value = parseFloat((e.target as HTMLInputElement).value);
    onchange?.(value);
  }

  const pct = $derived(((value - 0) / 10) * 100);
</script>

<div class="mood-slider">
  <div class="slider-header">
    <div class="dim-info">
      <span class="dim-emoji">{dimension.emoji}</span>
      <span class="dim-name">{dimension.name}</span>
    </div>
    <span class="dim-value" style="color: {dimension.color}">{value.toFixed(1)}</span>
  </div>
  <div class="slider-track" style="--color: {dimension.color}">
    <input
      type="range"
      min="0"
      max="10"
      step="0.1"
      {value}
      oninput={handleInput}
      style="--accent: {dimension.color}"
    />
    <div class="track-fill" style="width: {pct}%; background: {dimension.color}"></div>
  </div>
  <div class="slider-labels">
    <span>{dimension.min_label}</span>
    <span>{dimension.max_label}</span>
  </div>
</div>

<style>
.mood-slider {
  display: flex;
  flex-direction: column;
  gap: 6px;
}
.slider-header {
  display: flex;
  align-items: center;
  justify-content: space-between;
}
.dim-info {
  display: flex;
  align-items: center;
  gap: 6px;
}
.dim-emoji { font-size: 16px; }
.dim-name  { font-size: 13px; font-weight: 500; }
.dim-value { font-size: 14px; font-weight: 700; font-variant-numeric: tabular-nums; }

.slider-track {
  position: relative;
  height: 6px;
}
.track-fill {
  position: absolute;
  left: 0;
  top: 0;
  height: 100%;
  border-radius: 3px;
  opacity: 0.35;
  pointer-events: none;
}
input[type="range"] {
  position: relative;
  z-index: 1;
}

.slider-labels {
  display: flex;
  justify-content: space-between;
  font-size: 11px;
  color: var(--text3);
}
</style>
