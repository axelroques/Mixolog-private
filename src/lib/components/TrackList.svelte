<script lang="ts">
  import type { Track, TagDimension } from "$lib/types";
  import { formatDuration, CAMELOT } from "$lib/types";
  import { onMount } from "svelte";
  import { db } from "$lib/db";

  export let tracks: Track[] = [];
  export let activeTrack: Track | null = null;
  export let libraryId: number | null = null;
  export let activePlaylistId: number | null = null;
  export let dimensions: TagDimension[] = [];
  export let onSelect: (t: Track) => void;
  export let onRefresh: () => void;
  export let onAddToPlaylist: ((t: Track) => void) | null = null;
  export let onRemoveFromPlaylist: ((t: Track) => void) | null = null;
  export let onAnalyse: (trackId: number) => Promise<void> = async () => {};

  onMount(loadLayout);
  

  // Column config
  type Col = { key: string; label: string; visible: boolean, width: string };
  let columns: Col[] = [
    { key: "title", label: "Title", visible: true, width: "220px" },
    { key: "artist", label: "Artist", visible: true, width: "160px" },
    { key: "key", label: "Key", visible: true, width: "80px" },
    { key: "bpm", label: "BPM", visible: true, width: "70px" },
    { key: "duration", label: "Duration", visible: true, width: "80px" },
    { key: "album", label: "Album", visible: true, width: "140px" },
    { key: "added", label: "Added", visible: true, width: "100px" },
    { key: "tags", label: "Tags", visible: true, width: "160px" },
  ];
  $: visibleCols = columns.filter(c => c.visible);
  $: gridTemplate = visibleCols.map(c => c.width).join(" ") + " 32px" + (onAddToPlaylist ? " 36px" : "");

  // Column resize
  let resizing: { index: number; startX: number; startWidth: number } | null = null;
  let thElements: HTMLElement[] = [];
  function onResizeStart(e: MouseEvent, index: number) {
    e.preventDefault();
    e.stopPropagation();
    const th = thElements[index];
    if (!th) return;
    resizing = { index, startX: e.clientX, startWidth: th.offsetWidth };
  }
  function onResizeMove(e: MouseEvent) {
    if (!resizing) return;
    const delta = e.clientX - resizing.startX;
    const newWidth = Math.max(60, resizing.startWidth + delta);
    columns = columns.map((col, i) => {
      if (i === resizing!.index) return { ...col, width: `${newWidth}px` };
      return col;
    });
    saveLayout()
  }
  function onResizeEnd() {
    resizing = null;
  }

  let search = "";
  let headerMenuOpen = false;
  let headerMenuX = 0;
  let headerMenuY = 0;
  let trackMenuOpen = false;
  let trackMenuX = 0;
  let trackMenuY = 0;
  let trackMenuTarget: Track | null = null;

  $: filtered = tracks.filter(t => {
    const q = search.toLowerCase();
    return !q || t.title.toLowerCase().includes(q) || t.artist.toLowerCase().includes(q);
  });

  // Column sort
  let sortKey: string | null = null;
  let sortDir: "asc" | "desc" = "asc";
  function toggleSort(key: string) {
    if (sortKey === key) {
      sortDir = sortDir === "asc" ? "desc" : "asc";
    } else {
      sortKey = key;
      sortDir = "asc";
    }
  }

  $: sorted = [...filtered].sort((a, b) => {
    if (!sortKey) return 0;
    let av: any, bv: any;
    if (sortKey === "title")    { av = a.title;        bv = b.title; }
    if (sortKey === "artist")   { av = a.artist;       bv = b.artist; }
    if (sortKey === "key")      { av = a.key_note;     bv = b.key_note; }
    if (sortKey === "bpm")      { av = a.bpm;          bv = b.bpm; }
    if (sortKey === "duration") { av = a.duration_secs;bv = b.duration_secs; }
    if (sortKey === "album")    { av = a.album;        bv = b.album; }
    if (sortKey === "added")    { av = a.added_at;     bv = b.added_at; }
    if (av == null) return 1;
    if (bv == null) return -1;
    const cmp = av < bv ? -1 : av > bv ? 1 : 0;
    return sortDir === "asc" ? cmp : -cmp;
  });

  // Column reordering
  function moveColumn(index: number, dir: -1 | 1) {
    const visibleIndexes = columns
      .map((c, i) => ({ c, i }))
      .filter(x => x.c.visible)
      .map(x => x.i);

    const pos = visibleIndexes.indexOf(
      columns.indexOf(visibleCols[index])
    );
    const swapPos = pos + dir;
    if (swapPos < 0 || swapPos >= visibleIndexes.length) return;

    const fromI = visibleIndexes[pos];
    const toI = visibleIndexes[swapPos];
    const copy = [...columns];
    [copy[fromI], copy[toI]] = [copy[toI], copy[fromI]];
    columns = copy;
    saveLayout();
  }

  // Column layout save
  const LAYOUT_KEY = "tracklist_layout";

  async function saveLayout() {
    const layout = columns.map(({ key, visible, width }) => ({ key, visible, width }));
    await db.setSetting(LAYOUT_KEY, JSON.stringify(layout));
  }

  async function loadLayout() {
    const raw = await db.getSetting(LAYOUT_KEY);
    if (!raw) return;
    try {
      const saved: { key: string; visible: boolean; width: string }[] = JSON.parse(raw);
      const savedMap = Object.fromEntries(saved.map((s, i) => [s.key, { ...s, order: i }]));
      columns = [...columns]
        .map(c => savedMap[c.key]
          ? { ...c, visible: savedMap[c.key].visible, width: savedMap[c.key].width }
          : c)
        .sort((a, b) => (savedMap[a.key]?.order ?? 999) - (savedMap[b.key]?.order ?? 999));
    } catch {}
  }

  // Context menus
  function onHeaderRightClick(e: MouseEvent) {
    e.preventDefault();
    headerMenuX = e.clientX;
    headerMenuY = e.clientY;
    headerMenuOpen = true;
    trackMenuOpen = false;
  }

  function onRowRightClick(e: MouseEvent, track: Track) {
    e.preventDefault();
    trackMenuTarget = track;
    trackMenuX = e.clientX;
    trackMenuY = e.clientY;
    trackMenuOpen = true;
    headerMenuOpen = false;
  }

  function closeMenus() {
    headerMenuOpen = false;
    trackMenuOpen = false;
  }

  async function handleAddTracks() {
    if (!libraryId) return;
    const paths = await db.pickAudioFiles();
    for (const path of paths) {
      const name = path.split("/").pop()?.replace(/\.[^.]+$/, "") ?? path;
      const track = await db.addTrackToLibrary({ library_id: libraryId, title: name, artist: "", album: "", file_path: path, favorite: false });
      // Fire analysis in background
      onAnalyse(track.id);
    }
    if (paths.length > 0) onRefresh();
  }

  async function handleToggleFavorite(e: MouseEvent, track: Track) {
    e.stopPropagation();
    await db.toggleFavorite(track.id);
    onRefresh();
  }

  function formatAdded(dateStr: string) {
    return dateStr.slice(0, 10);
  }
</script>


<svelte:window 
  on:click={closeMenus}
  on:mousemove={onResizeMove}
  on:mouseup={onResizeEnd}
/>

<div class="flex flex-col flex-1 overflow-hidden">
  <!-- Toolbar -->
  <div class="flex items-center gap-2 px-4 py-2.5 border-b border-border bg-bg-1">
    <input
      class="flex-1 px-3 py-1.5 bg-bg-2 border border-border rounded-md text-text-1 text-base outline-none focus:border-accent transition-colors"
      bind:value={search}
      placeholder="Search tracks, artists…"
    />
    {#if onRemoveFromPlaylist}
      <!-- playlist pane — no add button -->
    {:else if libraryId}
      <button
        class="px-3.5 py-1.5 bg-accent border-none rounded-md text-white text-sm cursor-pointer whitespace-nowrap hover:opacity-85 transition-opacity"
        on:click={handleAddTracks}
      >+ Add tracks</button>
    {/if}
  </div>

  <!-- Table -->
  <div class="flex-1 overflow-auto">
    <div style="min-width: max-content; width: 100%">

      <!-- Header row -->
      <div
        role="rowgroup"
        class="sticky top-0 z-10 bg-bg-2 border-b border-border grid"
        style="grid-template-columns: {gridTemplate}"
        on:contextmenu={onHeaderRightClick}
      >
        {#each visibleCols as col, i}
          <div
            bind:this={thElements[i]}
            class="relative px-3 py-2 text-left text-2xs font-semibold tracking-[0.08em] uppercase text-text-3 whitespace-nowrap select-none overflow-hidden flex items-center gap-1 group/th"
            style="width: {col.width}; min-width: 60px"
            role="columnheader"
            tabindex="0"
            aria-sort={sortKey === col.key ? (sortDir === 'asc' ? 'ascending' : 'descending') : 'none'}
            on:contextmenu={onHeaderRightClick}
          >
            <!-- Left arrow -->
            {#if i > 0}
              <button
                title="Move column left"
                class="opacity-0 group-hover/th:opacity-100 bg-transparent border-none text-text-3 hover:text-text-1 cursor-pointer p-0 text-xs leading-none transition-opacity"
                on:click|stopPropagation={() => moveColumn(i, -1)}
              >◀</button>
            {:else}
              <span class="w-3"></span>
            {/if}

            <!-- Label + sort -->
            <span
              class="flex-1 flex items-center gap-1 cursor-pointer hover:text-text-1 transition-colors"
              role="button"
              tabindex="0"
              on:click={() => toggleSort(col.key)}
              on:keydown={(e) => e.key === 'Enter' && toggleSort(col.key)}
            >
              {col.label}
              {#if sortKey === col.key}
                <span class="text-accent">{sortDir === "asc" ? "↑" : "↓"}</span>
              {/if}
            </span>

            <!-- Right arrow -->
            {#if i < visibleCols.length - 1}
              <button
                title="Move column right"
                class="opacity-0 group-hover/th:opacity-100 bg-transparent border-none text-text-3 hover:text-text-1 cursor-pointer p-0 text-xs leading-none transition-opacity"
                on:click|stopPropagation={() => moveColumn(i, 1)}
              >▶</button>
            {:else}
              <span class="w-3"></span>
            {/if}

            <!-- Resize handle -->
            <button
              tabindex="-1"
              aria-label="Resize column"
              class="absolute right-0 top-0 h-full w-[4px] cursor-col-resize hover:bg-accent transition-colors border-none p-0 {resizing?.index === i ? 'bg-accent' : 'bg-transparent'}"
              on:mousedown|stopPropagation={(e) => onResizeStart(e, i)}
            ></button>
          </div>
        {/each}
        <!-- Star column header -->
        <div class="px-2 py-2 border-b border-border"></div>
      </div>

      <!-- Body rows -->
      {#if sorted.length === 0}
        <div class="text-center text-text-3 py-10 text-base">
          {libraryId ? 'No tracks yet. Click "+ Add tracks" to import files.' : "Select a library."}
        </div>
      {:else}
        {#each sorted as track (track.id)}
          <div
            class="grid border-b border-border-subtle cursor-pointer transition-colors duration-100 group
              {activeTrack?.id === track.id ? 'bg-accent-dim' : 'hover:bg-bg-2'}"
            style="grid-template-columns: {gridTemplate}"
            on:click={() => onSelect(track)}
            on:contextmenu={(e) => onRowRightClick(e, track)}
            on:keydown={(e) => e.key === 'Enter' && onSelect(track)}
            role="row"
            tabindex="0"
          >
            {#each visibleCols as col}
              <div class="px-3 py-[9px] text-text-2 text-sm overflow-hidden text-ellipsis whitespace-nowrap">
                {#if col.key === "title"}
                  <span class="font-medium {activeTrack?.id === track.id ? 'text-accent' : 'text-text-1'}">{track.title}</span>
                {:else if col.key === "artist"}
                  {track.artist || "—"}
                {:else if col.key === "key"}
                  {#if track.key_note}
                    <span class="inline-block px-1.5 py-0.5 rounded-full text-xs font-medium bg-accent-dim text-accent">{track.key_note}</span>
                    {#if CAMELOT[track.key_note]}
                      <span class="text-2xs text-text-3 ml-1 font-mono">{CAMELOT[track.key_note].label}</span>
                    {/if}
                  {:else}—{/if}
                {:else if col.key === "bpm"}
                  <span class="tabular-nums">{track.bpm?.toFixed(1) ?? "—"}</span>
                {:else if col.key === "duration"}
                  <span class="tabular-nums">{formatDuration(track.duration_secs)}</span>
                {:else if col.key === "album"}
                  {track.album ?? "—"}
                {:else if col.key === "added"}
                  {formatAdded(track.added_at)}
                {:else if col.key === "tags"}
                  <div class="flex flex-wrap gap-1">
                    {#each (track.tags ?? []) as tagId}
                      {#each dimensions as dim}
                        {#each dim.tags as tag}
                          {#if tag.id === tagId}
                            <span
                              class="px-1.5 py-0.5 rounded-full text-[10px] font-medium border"
                              style="background:{tag.color}; border-color:{tag.color}; color:#111318"
                            >{tag.name}</span>
                          {/if}
                        {/each}
                      {/each}
                    {/each}
                  </div>
                {/if}
              </div>
            {/each}

            <!-- Favorite star -->
            <div class="px-2 py-[9px] flex items-center justify-center">
              <button
                title={track.favorite ? "Remove from favorites" : "Add to favorites"}
                class="bg-transparent border-none cursor-pointer transition-colors p-0 leading-none
                  {track.favorite ? 'text-accent' : 'text-text-3 opacity-0 group-hover:opacity-100'}"
                on:click={(e) => handleToggleFavorite(e, track)}
              >★</button>
            </div>

            <!-- Quick send to playlist -->
            {#if onAddToPlaylist}
              <div class="px-2 py-[9px] flex items-center justify-center">
                <button
                  title="Add to playlist"
                  class="opacity-0 group-hover:opacity-100 bg-transparent border border-border rounded px-1.5 py-0.5 text-2xs text-text-3 hover:text-accent hover:border-accent cursor-pointer transition-all"
                  on:click|stopPropagation={() => onAddToPlaylist?.(track)}
                >→</button>
              </div>
            {/if}
          </div>
        {/each}
      {/if}
    </div>
  </div>

</div>

<!-- Header context menu -->
{#if headerMenuOpen}
  <div
    role="menu"
    tabindex="0"
    class="fixed z-50 bg-bg-3 border border-border rounded-lg shadow-lg py-1 min-w-[160px]"
    style="left:{headerMenuX}px; top:{headerMenuY}px"
    on:click|stopPropagation={() => {}}
    on:keydown={(e) => {
      if (e.key === 'Enter' || e.key === ' ') { e.preventDefault(); }
    }}
  >
    <p class="px-3 py-1 text-2xs text-text-3 uppercase tracking-widest">Columns</p>
    {#each columns as col}
      <button
        class="w-full flex items-center gap-2 px-3 py-2 text-sm bg-transparent border-none cursor-pointer text-left transition-colors
          {col.visible ? 'text-text-1' : 'text-text-3'} hover:bg-bg-2"
        on:click|stopPropagation={() => { col.visible = !col.visible; columns = columns; saveLayout(); }}
      >
        <span class="w-4 text-accent">{col.visible ? "✓" : ""}</span>
        {col.label}
      </button>
    {/each}
  </div>
{/if}

<!-- Row context menu -->
{#if trackMenuOpen && trackMenuTarget}
  <div
    role="menu"
    tabindex="0"
    class="fixed z-50 bg-bg-3 border border-border rounded-lg shadow-lg py-1 min-w-[140px]"
    style="left:{trackMenuX}px; top:{trackMenuY}px"
    on:click|stopPropagation={() => {}}
    on:keydown={(e) => { if (e.key === 'Enter' || e.key === ' ') { e.preventDefault(); }}}
  >

    <!-- Edit -->
    <button
      class="w-full flex items-center gap-2 px-3 py-2 text-sm text-text-2 hover:bg-bg-2 hover:text-text-1 bg-transparent border-none cursor-pointer text-left"
      on:click={() => { /* open edit modal — wire up later */ closeMenus(); }}
    >
      ✎ Edit track
    </button>

    <!-- Playlist actions -->
    {#if activePlaylistId && onAddToPlaylist}
      <button
        class="w-full flex items-center gap-2 px-3 py-2 text-sm text-accent hover:bg-bg-2 bg-transparent border-none cursor-pointer text-left"
        on:click={() => { if (trackMenuTarget) onAddToPlaylist?.(trackMenuTarget); closeMenus(); }}
      >
        → Add to playlist
      </button>
    {/if}
    {#if onRemoveFromPlaylist}
      <button
        class="w-full flex items-center gap-2 px-3 py-2 text-sm text-red hover:bg-bg-2 bg-transparent border-none cursor-pointer text-left"
        on:click={() => { if (trackMenuTarget) onRemoveFromPlaylist?.(trackMenuTarget); closeMenus(); }}
      >
        ✕ Remove from playlist
      </button>
    {/if}

    <!-- Delete -->
    <button
      class="w-full flex items-center gap-2 px-3 py-2 text-sm text-red hover:bg-bg-2 bg-transparent border-none cursor-pointer text-left"
      on:click={async () => { await db.deleteTrack(trackMenuTarget!.id); closeMenus(); onRefresh(); }}
    >
      ✕ Delete
    </button>
  </div>
{/if}
