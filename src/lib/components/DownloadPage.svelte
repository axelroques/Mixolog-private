<script lang="ts">
  import { onMount, onDestroy } from "svelte";
  import { listen, type UnlistenFn } from "@tauri-apps/api/event";
  import { open } from "@tauri-apps/plugin-dialog";
  import type { Library, YoutubeResult, Track } from "$lib/types";
  import { db } from "$lib/db";

  export let libraries: Library[] = [];
  export let onTrackDownloaded: (track: Track, libraryId: number) => void = () => {};

  // ── State ─────────────────────────────────────────────────────────────────
  let query = "";
  let results: YoutubeResult[] = [];
  let searching = false;
  let searchError: string | null = null;
  let selectedLibraryId: number | null = null;
  let outputDir = "";
  let searchTimer: ReturnType<typeof setTimeout>;

  // Per-video download state
  type DlStatus = "idle" | "downloading" | "converting" | "done" | "error";
  let dlState: Record<string, { status: DlStatus; pct: number; error?: string }> = {};

  let unlisten: UnlistenFn | null = null;

  onMount(async () => {
    if (libraries.length > 0) selectedLibraryId = libraries[0].id;
    const saved = await db.getSetting("download_dir");
    outputDir = saved ?? await db.getDownloadDir();

    // Listen for progress events from Rust
    unlisten = await listen<{ video_id: string; pct: number; status: string }>(
      "download-progress",
      (event) => {
        const { video_id, pct, status } = event.payload;
        dlState[video_id] = {
          status: status === "converting" ? "converting" : "downloading",
          pct,
        };
        dlState = dlState;
      }
    );
  });

  onDestroy(() => { unlisten?.(); });

  // ── Search with debounce ──────────────────────────────────────────────────
  function onQueryInput() {
    clearTimeout(searchTimer);
    if (!query.trim()) { results = []; return; }
    searchTimer = setTimeout(doSearch, 1000);
  }

  async function doSearch() {
    searching = true;
    searchError = null;
    try {
      results = await db.searchYoutube(query.trim());
    } catch(e) {
      console.error("[search] error:", e);
      searchError = String(e);
    } finally {
      searching = false;
    }
  }

  // ── Download ──────────────────────────────────────────────────────────────
  async function pickFolder() {
    const selected = await open({
      directory: true,
      defaultPath: outputDir,
      title: "Choose download folder",
    });
    if (selected && typeof selected === "string") {
      outputDir = selected;
      await db.setSetting("download_dir", outputDir);
    }
  }

  async function handleDownload(result: YoutubeResult) {
    if (!selectedLibraryId) { alert("Select a library first"); return; }
    if (dlState[result.id]?.status === "done") return;

    dlState[result.id] = { status: "downloading", pct: 0 };
    dlState = dlState;

    try {
      const track = await db.downloadTrackYt({
        videoId: result.id,
        libraryId: selectedLibraryId,
        outputDir,
      });
      dlState[result.id] = { status: "done", pct: 100 };
      dlState = dlState;
      onTrackDownloaded(track, selectedLibraryId);
    } catch (e) {
      dlState[result.id] = { status: "error", pct: 0, error: String(e) };
      dlState = dlState;
    }
  }

  function formatDuration(secs: number): string {
    const m = Math.floor(secs / 60);
    const s = Math.floor(secs % 60);
    return `${m}:${s.toString().padStart(2, "0")}`;
  }

  function formatViews(n: number): string {
    if (n >= 1_000_000) return `${(n / 1_000_000).toFixed(1)}M views`;
    if (n >= 1_000)     return `${(n / 1_000).toFixed(0)}K views`;
    return `${n} views`;
  }

  $: downloading = Object.values(dlState).filter(d => d.status === "downloading" || d.status === "converting");
</script>

<div class="flex flex-col flex-1 overflow-hidden bg-bg-1">

  <!-- Search zone -->
  <div class="px-6 pt-5 pb-4 border-b border-border bg-bg-2 flex-shrink-0">
    <div class="flex gap-3 items-center">
      <div class="relative flex-1">
        <input
          class="w-full px-4 py-2.5 bg-bg-1 border border-border rounded-lg text-text-1 text-base outline-none focus:border-accent transition-colors placeholder:text-text-3"
          placeholder="Search YouTube — artist, track title, mix…"
          bind:value={query}
          on:input={onQueryInput}
          on:keydown={(e) => e.key === 'Enter' && doSearch()}
        />
        {#if searching}
          <div class="absolute right-3 top-1/2 -translate-y-1/2">
            <svg class="animate-spin w-4 h-4 text-accent" fill="none" viewBox="0 0 24 24">
              <circle class="opacity-25" cx="12" cy="12" r="10" stroke="currentColor" stroke-width="4"/>
              <path class="opacity-75" fill="currentColor" d="M4 12a8 8 0 018-8v8z"/>
            </svg>
          </div>
        {/if}
      </div>
    </div>

    <!-- Save folder row -->
    <div class="mt-3 flex items-center gap-2">
      <span class="text-2xs text-text-3">Save folder</span>
      <button
        class="flex items-center gap-1.5 text-2xs text-text-2 hover:text-text-1 bg-transparent border border-border hover:border-accent rounded px-2 py-1 cursor-pointer transition-colors font-mono"
        on:click={pickFolder}
        title="Change download folder"
      >
        <span>📁</span>
        <span class="truncate max-w-[340px]">{outputDir}</span>
        <span class="text-text-3">✎</span>
      </button>
    </div>

    <!-- Add to library row -->
    <div class="mt-2 flex items-center gap-2 flex-wrap">
      <span class="text-2xs text-text-3">Add to library</span>
      <div class="flex gap-1.5 flex-wrap">
        {#each libraries as lib}
          <button
            class="px-2.5 py-1 rounded-md text-xs border cursor-pointer transition-colors
              {selectedLibraryId === lib.id
                ? 'bg-accent border-accent text-white'
                : 'bg-transparent border-border text-text-2 hover:border-accent hover:text-accent'}"
            on:click={() => (selectedLibraryId = lib.id)}
          >{lib.name}</button>
        {/each}
      </div>
    </div>

    {#if searchError}
      <p class="mt-1.5 text-xs text-red">{searchError}</p>
    {/if}
  </div>

  <!-- Results list -->
  <div class="flex-1 overflow-y-auto">
    {#if results.length === 0 && !searching}
      <div class="flex flex-col items-center justify-center h-full gap-3 text-text-3">
        <span class="text-4xl">⬇</span>
        {#if query.trim() && !searchError}
          <p class="text-base">No results found for "{query}"</p>
        {:else}
          <p class="text-base">Search for a track above</p>
          <p class="text-sm">YouTube results will appear here</p>
        {/if}
      </div>
    {:else}
      {#each results as result (result.id)}
        {@const state = dlState[result.id]}
        <div class="flex items-center gap-3 px-6 py-3 border-b border-border-subtle hover:bg-bg-2 transition-colors group">

          <!-- Thumbnail -->
          <div class="w-14 h-10 rounded bg-bg-3 flex-shrink-0 overflow-hidden">
            {#if result.thumbnail_url}
              <img src={result.thumbnail_url} alt="" class="w-full h-full object-cover" referrerpolicy="no-referrer" />
            {:else}
              <div class="w-full h-full flex items-center justify-center">
                <span class="text-text-3 text-xs">▶</span>
              </div>
            {/if}
          </div>

          <!-- Meta -->
          <div class="flex-1 overflow-hidden">
            <p class="text-sm font-medium text-text-1 truncate">{result.title}</p>
            <div class="flex items-center gap-2 mt-0.5">
              <span class="text-2xs text-text-3">{result.channel}</span>
              {#if result.view_count > 0}
                <span class="text-2xs text-text-3">·</span>
                <span class="text-2xs text-text-3">{formatViews(result.view_count)}</span>
              {/if}
            </div>
            <!-- Progress bar -->
            {#if state?.status === "downloading" || state?.status === "converting"}
              <div class="mt-1.5 h-0.5 bg-border rounded-full overflow-hidden">
                <div
                  class="h-full bg-accent rounded-full transition-all duration-300"
                  style="width: {state.pct}%"
                ></div>
              </div>
              <p class="text-2xs text-accent mt-0.5">
                {state.status === "converting" ? "Converting to MP3…" : `Downloading ${state.pct.toFixed(0)}%`}
              </p>
            {/if}
            {#if state?.status === "error"}
              <p class="text-2xs text-red mt-0.5">{state.error}</p>
            {/if}
          </div>

          <!-- Duration -->
          <span class="text-xs text-text-3 tabular-nums flex-shrink-0">
            {formatDuration(result.duration_secs)}
          </span>

          <!-- Download button -->
          <button
            class="flex-shrink-0 px-3 py-1.5 rounded-md text-xs font-medium border transition-all cursor-pointer
              {state?.status === 'done'
                ? 'bg-accent-dim border-accent text-accent cursor-default'
                : state?.status === 'downloading' || state?.status === 'converting'
                  ? 'bg-accent-dim border-accent text-accent cursor-wait'
                  : state?.status === 'error'
                    ? 'bg-transparent border-red text-red hover:bg-red hover:text-white'
                    : 'bg-transparent border-border text-text-2 hover:border-accent hover:text-accent'}"
            disabled={state?.status === "done" || state?.status === "downloading" || state?.status === "converting"}
            on:click={() => handleDownload(result)}
          >
            {#if state?.status === "done"}
              ✓ Done
            {:else if state?.status === "downloading"}
              ↓ {state.pct.toFixed(0)}%
            {:else if state?.status === "converting"}
              ⟳ MP3
            {:else if state?.status === "error"}
              ↺ Retry
            {:else}
              ↓ MP3
            {/if}
          </button>
        </div>
      {/each}
    {/if}
  </div>

  <!-- Queue bar -->
  {#if downloading.length > 0}
    <div class="flex items-center gap-3 px-6 py-2.5 border-t border-border bg-bg-2 flex-shrink-0">
      <svg class="animate-spin w-3.5 h-3.5 text-accent flex-shrink-0" fill="none" viewBox="0 0 24 24">
        <circle class="opacity-25" cx="12" cy="12" r="10" stroke="currentColor" stroke-width="4"/>
        <path class="opacity-75" fill="currentColor" d="M4 12a8 8 0 018-8v8z"/>
      </svg>
      <span class="text-xs text-text-3">
        Downloading <span class="text-accent">{downloading.length}</span> track{downloading.length > 1 ? "s" : ""}
      </span>
    </div>
  {/if}

</div>