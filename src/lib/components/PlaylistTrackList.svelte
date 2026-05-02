<script lang="ts">
  import type { Track, TagDimension } from "$lib/types";
  import { formatDuration, CAMELOT } from "$lib/types";
  import { db } from "$lib/db";
  import { onMount } from "svelte";

  export let tracks: Track[] = [];
  export let activeTrack: Track | null = null;
  export let playlistId: number | null = null;
  export let dimensions: TagDimension[] = [];
  export let onSelect: (t: Track) => void;
  export let onRefresh: () => void;
  export let onRemoveFromPlaylist: (t: Track) => void;

  const LAYOUT_KEY = "playlist_tracklist_layout";

  type Col = { key: string; label: string; width: string };
  let columns: Col[] = [
    { key: "position", label: "#",        width: "40px"  },
    { key: "track",    label: "Track",    width: "260px" },
    { key: "bpm",      label: "BPM",      width: "80px"  },
    { key: "key",      label: "Key",      width: "80px"  },
    { key: "duration", label: "Dur.",     width: "70px"  },
    { key: "tags",     label: "Tags",     width: "160px" },
  ];

  let search = "";
  let draggedIdx: number | null = null;
  let dragOverIdx: number | null = null;
  let resizing: { index: number; startX: number; startWidth: number } | null = null;
  let thElements: HTMLDivElement[] = [];
  let trackMenuOpen = false;
  let trackMenuX = 0;
  let trackMenuY = 0;
  let trackMenuTarget: Track | null = null;

  $: filtered = tracks.filter(t => {
    const q = search.toLowerCase();
    return !q || t.title.toLowerCase().includes(q) || t.artist.toLowerCase().includes(q);
  });

  $: gridTemplate = columns.map(c => c.width).join(" ") + " 32px";

  $: totalDuration = tracks.reduce((s, t) => s + (t.duration_secs ?? 0), 0);

  // Key compatibility and BPM delta relative to previous track
  function keyCompat(idx: number): "same" | "compatible" | "incompatible" | null {
    if (idx === 0) return null;
    const prev = filtered[idx - 1];
    const curr = filtered[idx];
    if (!prev.key_note || !curr.key_note) return null;
    if (prev.key_note === curr.key_note) return "same";
    if (CAMELOT[prev.key_note]?.adjacent.includes(curr.key_note)) return "compatible";
    return "incompatible";
  }

  function bpmDelta(idx: number): number | null {
    if (idx === 0) return null;
    const prev = filtered[idx - 1];
    const curr = filtered[idx];
    if (!prev.bpm || !curr.bpm) return null;
    return curr.bpm - prev.bpm;
  }

  function bpmDeltaColor(delta: number): string {
    const abs = Math.abs(delta);
    if (abs <= 3) return "text-accent";
    if (abs <= 8) return "text-[#f5a623]";
    return "text-red";
  }

  function keyCompatColor(compat: string): string {
    if (compat === "same") return "text-[#4a9eff]";
    if (compat === "compatible") return "text-accent";
    return "text-red";
  }

  function keyCompatSymbol(compat: string): string {
    if (compat === "same") return "=";
    if (compat === "compatible") return "✓";
    return "✗";
  }

  function formatTotalDuration(secs: number): string {
    const h = Math.floor(secs / 3600);
    const m = Math.floor((secs % 3600) / 60);
    const s = Math.floor(secs % 60);
    if (h > 0) return `${h}h ${m}m`;
    return `${m}m ${s.toString().padStart(2, "0")}s`;
  }

  // Drag to reorder
  function onDragStart(e: DragEvent, idx: number) {
    draggedIdx = idx;
    e.dataTransfer!.effectAllowed = "move";
  }

  function onDragOver(e: DragEvent, idx: number) {
    e.preventDefault();
    dragOverIdx = idx;
  }

  async function onDrop(e: DragEvent, idx: number) {
    e.preventDefault();
    if (draggedIdx === null || draggedIdx === idx || !playlistId) return;
    const reordered = [...tracks];
    const [item] = reordered.splice(draggedIdx, 1);
    reordered.splice(idx, 0, item);
    await db.reorderPlaylistTracks(playlistId, reordered.map(t => t.id));
    draggedIdx = null;
    dragOverIdx = null;
    onRefresh();
  }

  function onDragEnd() {
    draggedIdx = null;
    dragOverIdx = null;
  }

  async function moveTrack(idx: number, dir: -1 | 1) {
    if (!playlistId) return;
    const newIdx = idx + dir;
    if (newIdx < 0 || newIdx >= tracks.length) return;
    const reordered = [...tracks];
    [reordered[idx], reordered[newIdx]] = [reordered[newIdx], reordered[idx]];
    await db.reorderPlaylistTracks(playlistId, reordered.map(t => t.id));
    onRefresh();
  }

  // Column resize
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
    const newWidth = Math.max(40, resizing.startWidth + delta);
    columns = columns.map((c, i) =>
      i === resizing!.index ? { ...c, width: `${newWidth}px` } : c
    );
    saveLayout();
  }

  function onResizeEnd() { resizing = null; }

  function closeMenus() { trackMenuOpen = false; }

  function onRowRightClick(e: MouseEvent, track: Track) {
    e.preventDefault();
    trackMenuTarget = track;
    trackMenuX = e.clientX;
    trackMenuY = e.clientY;
    trackMenuOpen = true;
  }

  async function saveLayout() {
    await db.setSetting(LAYOUT_KEY, JSON.stringify(columns.map(({ key, width }) => ({ key, width }))));
  }

  onMount(async () => {
    const raw = await db.getSetting(LAYOUT_KEY);
    if (raw) {
      try {
        const saved: { key: string; width: string }[] = JSON.parse(raw);
        const savedMap = Object.fromEntries(saved.map(s => [s.key, s.width]));
        columns = columns.map(c => savedMap[c.key] ? { ...c, width: savedMap[c.key] } : c);
      } catch {}
    }
  });
</script>

<svelte:window
  on:click={closeMenus}
  on:mousemove={onResizeMove}
  on:mouseup={onResizeEnd}
/>

<div class="flex flex-col flex-1 overflow-hidden">

  <!-- Toolbar -->
  <div class="flex items-center gap-2 px-4 py-2.5 border-b border-border bg-bg-1 flex-shrink-0">
    <input
      class="flex-1 px-3 py-1.5 bg-bg-2 border border-border rounded-md text-text-1 text-base outline-none focus:border-accent transition-colors"
      bind:value={search}
      placeholder="Search playlist…"
    />
  </div>

  <!-- Grid -->
  <div class="flex-1 overflow-auto">
    <div style="min-width: max-content; width: 100%">

      <!-- Header -->
      <div
        class="sticky top-0 z-10 bg-bg-2 border-b border-border grid"
        style="grid-template-columns: {gridTemplate}"
      >
        {#each columns as col, i}
          <div
            bind:this={thElements[i]}
            class="relative px-3 py-2 text-left text-2xs font-semibold tracking-[0.08em] uppercase text-text-3 whitespace-nowrap select-none overflow-hidden flex items-center"
            style="width:{col.width}; min-width:40px"
          >
            {col.label}
            <button
              tabindex="-1"
              aria-label="Resize column"
              class="absolute right-0 top-0 h-full w-[4px] cursor-col-resize hover:bg-accent transition-colors border-none p-0 {resizing?.index === i ? 'bg-accent' : 'bg-transparent'}"
              on:mousedown|stopPropagation={(e) => onResizeStart(e, i)}
            ></button>
          </div>
        {/each}
        <div class="px-2 py-2 text-2xs text-text-3 border-b border-border"></div><!-- star -->
      </div>

      <!-- Rows -->
      {#if filtered.length === 0}
        <div class="text-center text-text-3 py-10 text-base">
          {search ? "No matching tracks." : "No tracks in this playlist yet."}
        </div>
      {:else}
        {#each filtered as track, idx (track.id)}
          {@const compat = keyCompat(idx)}
          {@const delta = bpmDelta(idx)}
          <div
            draggable="true"
            on:dragstart={(e) => onDragStart(e, idx)}
            on:dragover={(e) => onDragOver(e, idx)}
            on:drop={(e) => onDrop(e, idx)}
            on:dragend={onDragEnd}
            on:click={() => onSelect(track)}
            on:contextmenu={(e) => onRowRightClick(e, track)}
            role="row"
            tabindex="0"
            on:keydown={(e) => e.key === 'Enter' && onSelect(track)}
            class="group grid border-b border-border-subtle cursor-pointer transition-colors duration-100
              {activeTrack?.id === track.id ? 'bg-accent-dim' : 'hover:bg-bg-2'}
              {dragOverIdx === idx && draggedIdx !== idx ? 'border-t-2 border-t-accent' : ''}
              {draggedIdx === idx ? 'opacity-40' : ''}"
            style="grid-template-columns: {gridTemplate}"
          >
            <!-- Position + move arrows -->
            <div class="px-2 py-[9px] flex items-center gap-1 group/pos">
              <div class="flex flex-col opacity-0 group-hover:opacity-100 transition-opacity">
                <button
                  title="Move up"
                  class="bg-transparent border-none text-text-3 hover:text-text-1 cursor-pointer text-[9px] leading-none p-0 {idx === 0 ? 'invisible' : ''}"
                  on:click|stopPropagation={() => moveTrack(idx, -1)}
                >▲</button>
                <button
                  title="Move down"
                  class="bg-transparent border-none text-text-3 hover:text-text-1 cursor-pointer text-[9px] leading-none p-0 {idx === filtered.length - 1 ? 'invisible' : ''}"
                  on:click|stopPropagation={() => moveTrack(idx, 1)}
                >▼</button>
              </div>
              <span class="text-text-3 text-sm tabular-nums">{idx + 1}</span>
            </div>

            <!-- Track: Artist — Title -->
            <div class="px-3 py-[9px] overflow-hidden">
              <div class="flex items-center gap-1.5">
                {#if compat}
                  <span class="text-xs font-bold {keyCompatColor(compat)}" title="Key compatibility">{keyCompatSymbol(compat)}</span>
                {/if}
                <span class="text-sm font-medium {activeTrack?.id === track.id ? 'text-accent' : 'text-text-1'} whitespace-nowrap overflow-hidden text-ellipsis">
                  {track.artist ? `${track.artist} — ${track.title}` : track.title}
                </span>
              </div>
            </div>

            <!-- BPM -->
            <div class="px-3 py-[9px] text-sm text-text-2 tabular-nums flex flex-col justify-center">
              <span>{track.bpm?.toFixed(1) ?? "—"}</span>
              {#if delta !== null}
                <span class="text-2xs {bpmDeltaColor(delta)}">{delta > 0 ? `+${delta.toFixed(1)}` : delta.toFixed(1)}</span>
              {/if}
            </div>

            <!-- Key -->
            <div class="px-3 py-[9px] flex items-center">
              {#if track.key_note}
                <span class="inline-block px-1.5 py-0.5 rounded-full text-xs font-medium bg-accent-dim text-accent">{track.key_note}</span>
              {:else}
                <span class="text-text-3">—</span>
              {/if}
            </div>

            <!-- Duration -->
            <div class="px-3 py-[9px] text-sm text-text-2 tabular-nums flex items-center">{formatDuration(track.duration_secs)}</div>

            <!-- Tags -->
            <div class="px-3 py-[9px] flex flex-wrap gap-1 items-center">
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

            <!-- Favorite star -->
            <div class="px-2 py-[9px] flex items-center justify-center">
              <button
                title={track.favorite ? "Remove from favorites" : "Add to favorites"}
                class="bg-transparent border-none cursor-pointer transition-colors p-0 leading-none
                  {track.favorite ? 'text-accent' : 'text-text-3 opacity-0 group-hover:opacity-100'}"
                on:click|stopPropagation={async () => { await db.toggleFavorite(track.id); onRefresh(); }}
              >★</button>
            </div>

          </div>
        {/each}
      {/if}
    </div>
  </div>

  <!-- Footer: total duration -->
  <div class="flex items-center justify-between px-4 py-2 border-t border-border bg-bg-2 flex-shrink-0">
    <span class="text-2xs text-text-3">{filtered.length} track{filtered.length !== 1 ? 's' : ''}</span>
    <span class="text-2xs text-text-3">Total: <span class="text-text-2">{formatTotalDuration(totalDuration)}</span></span>
  </div>

</div>

<!-- Row context menu -->
{#if trackMenuOpen && trackMenuTarget}
  <div
    role="menu"
    tabindex="0"
    class="fixed z-50 bg-bg-3 border border-border rounded-lg shadow-lg py-1 min-w-[160px]"
    style="left:{trackMenuX}px; top:{trackMenuY}px"
    on:click|stopPropagation={() => {}}
    on:keydown={(e) => { if (e.key === 'Enter' || e.key === ' ') { e.preventDefault(); }}}
  >
    <button
      class="w-full flex items-center gap-2 px-3 py-2 text-sm text-red hover:bg-bg-2 bg-transparent border-none cursor-pointer text-left"
      on:click={() => { if (trackMenuTarget) onRemoveFromPlaylist(trackMenuTarget); closeMenus(); }}
    >✕ Remove from playlist</button>
  </div>
{/if}