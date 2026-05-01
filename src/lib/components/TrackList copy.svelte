<script lang="ts">
  import type { Track } from "$lib/types";
  import { formatDuration, CAMELOT } from "$lib/types";
  import { db } from "$lib/db";

  export let tracks: Track[] = [];
  export let activeTrack: Track | null = null;
  export let libraryId: number | null = null;
  export let onSelect: (t: Track) => void;
  export let onRefresh: () => void;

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
  ];
  $: visibleCols = columns.filter(c => c.visible);

  // Column resize
  let resizing: { index: number; startX: number; startWidth: number } | null = null;
  let thElements: HTMLTableCellElement[] = [];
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
      await db.addTrack({ library_id: libraryId, title: name, artist: "", album: "", file_path: path, favorite: false });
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
    {#if libraryId}
      <button
        class="px-3.5 py-1.5 bg-accent border-none rounded-md text-white text-sm cursor-pointer whitespace-nowrap hover:opacity-85 transition-opacity"
        on:click={handleAddTracks}
      >+ Add tracks</button>
    {/if}
  </div>

  <!-- Table -->
  <div class="flex-1 overflow-y-auto">
    <table 
      class="border-collapse text-base table-fixed"
      style="min-width: 100%; width: auto"
    >
      <thead class="sticky top-0 bg-bg-2 z-10">
        <tr on:contextmenu={onHeaderRightClick}>
          {#each visibleCols as col}
            <th
              bind:this={thElements[visibleCols.indexOf(col)]}
              class="relative px-3 py-2 text-left text-2xs font-semibold tracking-[0.08em] uppercase text-text-3 border-b border-border whitespace-nowrap cursor-pointer hover:text-text-1 select-none transition-colors overflow-hidden"
              style="width: {col.width}; min-width: {col.width}"
              on:click={() => toggleSort(col.key)}
              on:contextmenu={onHeaderRightClick}
            >
              <span class="flex items-center gap-1">
                {col.label}
                {#if sortKey === col.key}
                  <span class="text-accent">{sortDir === "asc" ? "↑" : "↓"}</span>
                {/if}
              </span>
              <!-- Resize handle -->
              <button
                aria-label="Resize column"
                tabindex="-1"
                class="absolute right-0 top-0 h-full w-[4px] cursor-col-resize hover:bg-accent transition-colors {resizing?.index === visibleCols.indexOf(col) ? 'bg-accent' : ''}"
                on:mousedown|stopPropagation={(e) => onResizeStart(e, visibleCols.indexOf(col))}
              ></button>
            </th>
          {/each}
          <!-- Favorite -->
          <th class="w-8 border-b border-border"></th>
        </tr>
      </thead>
      <tbody>
        {#if sorted.length === 0}
          <tr>
            <td colspan={visibleCols.length + 1} class="text-center text-text-3 py-10 text-base">
              {libraryId ? "No tracks yet. Click \"+ Add tracks\" to import files." : "Select a library."}
            </td>
          </tr>
        {:else}
          {#each sorted as track (track.id)}
            <tr
              class="group cursor-pointer transition-colors duration-100 {activeTrack?.id === track.id ? 'bg-accent-dim' : 'hover:bg-bg-2'}"
              on:click={() => onSelect(track)}
              on:contextmenu={(e) => onRowRightClick(e, track)}
            >
              {#each visibleCols as col}
                <td class="px-3 py-[9px] border-b border-border-subtle text-text-2 text-sm truncate max-w-0">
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
                  {/if}
                </td>
              {/each}
              <!-- Favorite star -->
              <td class="px-2 py-[9px] border-b border-border-subtle text-center truncate max-w-0">
                <button
                  title={track.favorite ? "Remove from favorites" : "Add to favorites"}
                  class="bg-transparent border-none cursor-pointer transition-colors p-0 leading-none
                    {track.favorite ? 'text-accent' : 'text-text-3'}"
                  on:click={(e) => handleToggleFavorite(e, track)}
                >★</button>
              </td>
            </tr>
          {/each}
        {/if}
      </tbody>
    </table>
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
        on:click|stopPropagation={() => { col.visible = !col.visible; columns = columns; }}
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
    on:keydown={(e) => {
      if (e.key === 'Enter' || e.key === ' ') { e.preventDefault(); }
    }}
  >
    <button
      class="w-full flex items-center gap-2 px-3 py-2 text-sm text-text-2 hover:bg-bg-2 hover:text-text-1 bg-transparent border-none cursor-pointer text-left"
      on:click={() => { /* open edit modal — wire up later */ closeMenus(); }}
    >
      ✎ Edit track
    </button>
    <button
      class="w-full flex items-center gap-2 px-3 py-2 text-sm text-red hover:bg-bg-2 bg-transparent border-none cursor-pointer text-left"
      on:click={async () => { await db.deleteTrack(trackMenuTarget!.id); closeMenus(); onRefresh(); }}
    >
      ✕ Delete
    </button>
  </div>
{/if}
