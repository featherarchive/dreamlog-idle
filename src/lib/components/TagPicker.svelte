<script lang="ts">
  import type { Tag } from '$lib/api';

  let {
    allTags,
    selectedIds = $bindable([]),
    onchange,
  }: {
    allTags: Tag[];
    selectedIds?: number[];
    onchange?: (ids: number[]) => void;
  } = $props();

  function toggle(id: number) {
    if (selectedIds.includes(id)) {
      selectedIds = selectedIds.filter(x => x !== id);
    } else {
      selectedIds = [...selectedIds, id];
    }
    onchange?.(selectedIds);
  }

  const isSelected = $derived((id: number) => selectedIds.includes(id));
</script>

<div class="tag-picker">
  {#each allTags as tag (tag.id)}
    <button
      class="tag"
      class:selected={selectedIds.includes(tag.id)}
      style="--tag-color: {tag.color}"
      onclick={() => toggle(tag.id)}
    >
      {tag.name}
    </button>
  {/each}
  {#if allTags.length === 0}
    <span style="color: var(--text3); font-size: 12px;">No tags yet. Create some in Settings.</span>
  {/if}
</div>

<style>
.tag-picker {
  display: flex;
  flex-wrap: wrap;
  gap: 6px;
}
</style>
