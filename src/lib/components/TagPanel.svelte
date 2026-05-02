<script lang="ts">
  import type { TagDimension, Tag } from "$lib/types";
  import { db } from "$lib/db";
  import { onMount } from "svelte";

  export let activeTrackId: number | null = null;
  export let onChange: () => void = () => {};
  export let onTrackTagChange: () => void = () => {};

  let dimensions: TagDimension[] = [];
  let activeTagIds: Set<number> = new Set();

  let addingDimension = false;
  let newDimensionName = "";
  let addingTagForDim: number | null = null;
  let newTagName = "";
  let newTagColor = "#1db97a";

  const PRESET_COLORS = [
    "#1db97a", "#4a9eff", "#f5a623", "#e24b4a",
    "#b66eff", "#ff6ec7", "#00d4ff", "#ffd700",
  ];

  onMount(loadAll);

  $: if (activeTrackId !== null) loadTrackTags();
  $: if (activeTrackId === null) activeTagIds = new Set();

  async function loadAll() {
    dimensions = await db.getDimensions();
    if (activeTrackId) await loadTrackTags();
  }

  async function loadTrackTags() {
    if (!activeTrackId) return;
    const ids = await db.getTrackTags(activeTrackId);
    activeTagIds = new Set(ids);
  }

  async function handleToggleTag(tagId: number) {
    if (!activeTrackId) return;
    await db.toggleTrackTag(activeTrackId, tagId);
    await loadTrackTags();
    onChange();
    onTrackTagChange();
  }

  async function handleCreateDimension() {
    if (!newDimensionName.trim()) return;
    const dim = await db.createDimension(newDimensionName.trim());
    dimensions = [...dimensions, dim];
    newDimensionName = "";
    addingDimension = false;
    onChange();
  }

  async function handleDeleteDimension(id: number) {
    await db.deleteDimension(id);
    dimensions = dimensions.filter(d => d.id !== id);
    onChange();
  }

  async function handleCreateTag(dimId: number) {
    if (!newTagName.trim()) return;
    const tag = await db.createTag(dimId, newTagName.trim(), newTagColor);
    dimensions = dimensions.map(d =>
      d.id === dimId ? { ...d, tags: [...d.tags, tag] } : d
    );
    newTagName = "";
    newTagColor = PRESET_COLORS[0];
    addingTagForDim = null;
    onChange();
  }

  async function handleDeleteTag(dimId: number, tagId: number) {
    await db.deleteTag(tagId);
    dimensions = dimensions.map(d =>
      d.id === dimId ? { ...d, tags: d.tags.filter(t => t.id !== tagId) } : d
    );
    activeTagIds.delete(tagId);
    activeTagIds = activeTagIds;
    onChange();
  }

  function focusOnMount(node: HTMLElement) { node.focus(); }
</script>

<div class="flex flex-col gap-3 px-3 py-3 overflow-y-auto flex-1">

  {#each dimensions as dim (dim.id)}
    <div>
      <!-- Dimension header -->
      <div class="flex items-center justify-between mb-1.5">
        <span class="text-2xs font-semibold tracking-widest uppercase text-text-3">{dim.name}</span>
        <div class="flex gap-1">
          <button
            title="Add tag"
            class="bg-transparent border-none text-text-3 hover:text-accent cursor-pointer text-base leading-none p-0"
            on:click={() => { addingTagForDim = dim.id; newTagName = ""; newTagColor = PRESET_COLORS[0]; }}
          >+</button>
          <button
            title="Delete dimension"
            class="bg-transparent border-none text-text-3 hover:text-red cursor-pointer text-base leading-none p-0"
            on:click={() => handleDeleteDimension(dim.id)}
          >×</button>
        </div>
      </div>

      <!-- Tags -->
      <div class="flex flex-wrap gap-1.5">
        {#each dim.tags as tag (tag.id)}
          <div class="group/tag relative">
            <button
              class="px-2.5 py-0.5 rounded-full text-xs font-medium border transition-all cursor-pointer"
              style={activeTagIds.has(tag.id)
                ? `background:${tag.color}; border-color:${tag.color}; color: #111318`
                : `background:transparent; border-color:${tag.color}; color:${tag.color}`}
              on:click={() => handleToggleTag(tag.id)}
              title={activeTrackId ? undefined : "Select a track first"}
              disabled={!activeTrackId}
            >{tag.name}</button>
            <button
              title="Delete tag"
              class="absolute -top-1 -right-1 w-3.5 h-3.5 rounded-full bg-bg-3 border border-border text-text-3 hover:text-red text-[9px] leading-none cursor-pointer hidden group-hover/tag:flex items-center justify-center"
              on:click={() => handleDeleteTag(dim.id, tag.id)}
            >×</button>
          </div>
        {/each}

        {#if dim.tags.length === 0 && addingTagForDim !== dim.id}
          <span class="text-2xs text-text-3 italic">No tags yet</span>
        {/if}
      </div>

      <!-- Add tag form -->
      {#if addingTagForDim === dim.id}
        <form class="flex items-center gap-1.5 mt-2 flex-wrap" on:submit|preventDefault={() => handleCreateTag(dim.id)}>
          <input
            class="flex-1 min-w-[80px] px-2 py-0.5 bg-bg-1 border border-accent rounded text-text-1 text-xs outline-none"
            bind:value={newTagName}
            placeholder="Tag name"
            use:focusOnMount
          />
          <div class="flex gap-1">
            {#each PRESET_COLORS as c}
              <button
                title="Tag color"
                type="button"
                class="w-3.5 h-3.5 rounded-full border-2 cursor-pointer p-0 transition-all {newTagColor === c ? 'border-text-1 scale-110' : 'border-transparent'}"
                style="background:{c}"
                on:click={() => (newTagColor = c)}
              ></button>
            {/each}
          </div>
          <button type="submit" class="px-2 py-0.5 bg-accent text-white border-none rounded text-xs cursor-pointer">Add</button>
          <button type="button" class="px-2 py-0.5 bg-transparent text-text-3 border border-border rounded text-xs cursor-pointer" on:click={() => (addingTagForDim = null)}>Cancel</button>
        </form>
      {/if}
    </div>
  {/each}

  <!-- Add dimension -->
  {#if addingDimension}
    <form class="flex items-center gap-1" on:submit|preventDefault={handleCreateDimension}>
      <input
        class="flex-1 px-2 py-1 bg-bg-1 border border-accent rounded text-text-1 text-xs outline-none"
        bind:value={newDimensionName}
        placeholder="Dimension name (e.g. Genre)"
        use:focusOnMount
      />
      <button type="submit" class="bg-transparent border-none text-accent cursor-pointer text-sm px-1">✓</button>
      <button type="button" class="bg-transparent border-none text-text-3 cursor-pointer text-sm px-1" on:click={() => (addingDimension = false)}>×</button>
    </form>
  {:else}
    <button
      class="w-full py-1.5 bg-transparent border border-dashed border-border rounded-md text-text-3 text-xs cursor-pointer transition-colors hover:border-accent hover:text-accent mt-1"
      on:click={() => (addingDimension = true)}
    >+ New dimension</button>
  {/if}

</div>