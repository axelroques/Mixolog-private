<script lang="ts">
  import { onMount } from "svelte";
  import { confirm } from "@tauri-apps/plugin-dialog"; 
  import type { Library, Playlist, Track, TagDimension } from "$lib/types";
  import { db } from "$lib/db";
  import PlaylistTrackList from "$lib/components/PlaylistTrackList.svelte";
  import DownloadPage from "$lib/components/DownloadPage.svelte";
  import StudyPanel from "$lib/components/StudyPanel.svelte";
  import TrackList from "$lib/components/TrackList.svelte";
  import Sidebar from "$lib/components/Sidebar.svelte";

  type Tab = "library" | "download";

  let tab: Tab = "library";
  let libraries: Library[] = [];
  let playlists: Playlist[] = []; 
  let activeLibraryId: number | null = null;
  let activePlaylistId: number | null = null;
  let libraryTracks: Track[] = [];
  let playlistTracks: Track[] = [];
  let activeTrack: Track | null = null;
  let analysingIds = new Set<number>();
  let dimensions: TagDimension[] = [];
  let splitPos = 0.6;
  let draggingSplit = false;
  let mainEl: HTMLDivElement;

  onMount(async () => {
    await loadLibraries();
    await loadPlaylists();
    dimensions = await db.getDimensions();
  });

  async function loadLibraries() {
    libraries = await db.getLibraries();
    if (libraries.length > 0 && !activeLibraryId) {
      await selectLibrary(libraries[0].id);
    }
  }
  async function loadPlaylists() {
    playlists = await db.getPlaylists();
  }

  async function selectLibrary(id: number) {
    activeLibraryId = id;
    activeTrack = null;
    await loadLibraryTracks();
  } 
  async function selectPlaylist(id: number) {
    if (activePlaylistId === id) {
      activePlaylistId = null;
      playlistTracks = [];
      return;
    }
    activePlaylistId = id;
    await loadPlaylistTracks();
  }

  async function loadLibraryTracks() {
    if (!activeLibraryId) return;
    libraryTracks = await db.getLibraryTracks(activeLibraryId);
  }
  async function loadPlaylistTracks() {
    if (!activePlaylistId) return;
    playlistTracks = await db.getPlaylistTracks(activePlaylistId);
  }

  // CRUD
  async function handleCreateLibrary(name: string) {
    await db.createLibrary(name);
    await loadLibraries();
  }
  async function handleRenameLibrary(id: number, name: string) {
    await db.renameLibrary(id, name);
    await loadLibraries();
  }
  async function handleDeleteLibrary(id: number) {
    const ok = await confirm("Delete this library?");
    if (!ok) return;
    await db.deleteLibrary(id);
    if (activeLibraryId === id) {
      activeLibraryId = null;
      libraryTracks = [];
      activeTrack = null;
    }
    await loadLibraries();
  }
  async function handleRefreshLibrary() {
    await loadLibraries();
    await loadLibraryTracks();
    if (activeTrack) {
      activeTrack = libraryTracks.find(t => t.id === activeTrack!.id) ?? activeTrack;
    }
  }

  async function handleCreatePlaylist(name: string) {
    await db.createPlaylist(name);
    await loadPlaylists();
  }
  async function handleRenamePlaylist(id: number, name: string) {
    await db.renamePlaylist(id, name);
    await loadPlaylists();
  }
  async function handleDeletePlaylist(id: number) {
    const ok = await confirm("Delete this playlist?");
    if (!ok) return;
    await db.deletePlaylist(id);
    if (activePlaylistId === id) {
      activePlaylistId = null;
      playlistTracks = [];
      activeTrack = null;
    }
    await loadPlaylists();
  }
  async function handleRefreshPlaylist() {
    await loadPlaylists();
    await loadPlaylistTracks();
  }

  // Playlist actions
  async function handleAddToPlaylist(track: Track) {
    if (!activePlaylistId) return;
    await db.addTrackToPlaylist(activePlaylistId, track.id);
    await loadPlaylistTracks();
    await loadPlaylists();
  }

  async function handleRemoveFromPlaylist(track: Track) {
    if (!activePlaylistId) return;
    await db.removeTrackFromPlaylist(activePlaylistId, track.id);
    await loadPlaylistTracks();
    await loadPlaylists();
  }

  // Split pane drag handlers
  function onSplitMouseDown(e: MouseEvent) {
    draggingSplit = true;
    e.preventDefault();
  }

  function onMouseMove(e: MouseEvent) {
    if (!draggingSplit || !mainEl) return;
    const rect = mainEl.getBoundingClientRect();
    splitPos = Math.min(0.8, Math.max(0.2, (e.clientX - rect.left) / rect.width));
  }

  function onMouseUp() {
    draggingSplit = false;
  }

  // Track analysis
  async function handleTrackAnalysis(trackId: number) {
    analysingIds = new Set(analysingIds.add(trackId));
    try {
      await db.analyseTrack(trackId);
      await handleRefreshLibrary();
    } finally {
      analysingIds.delete(trackId);
      analysingIds = new Set(analysingIds);
    }
  }
</script>

<div class="flex flex-col h-screen bg-bg-1 text-text-1 font-body overflow-hidden">

  <!-- Top bar -->
  <header class="flex items-center px-5 h-12 bg-bg-2 border-b border-border flex-shrink-0">
    <div class="flex items-center gap-2 w-[200px]">
      <span class="text-lg text-accent">◈</span>
      <span class="font-display text-xl font-bold text-text-1 tracking-wide">Mixolog</span>
    </div>

    <nav class="flex-1 flex justify-center gap-1">
      <button
        class="px-5 py-1.5 rounded-md border-none text-sm cursor-pointer transition-colors duration-100
          {tab === 'library' ? 'bg-bg-3 text-text-1 font-medium' : 'bg-transparent text-text-3 hover:text-text-2'}"
        on:click={() => (tab = "library")}
      >Library</button>
      <button
        class="px-5 py-1.5 rounded-md border-none text-sm cursor-pointer transition-colors duration-100
          {tab === 'download' ? 'bg-bg-3 text-text-1 font-medium' : 'bg-transparent text-text-3 hover:text-text-2'}"
        on:click={() => (tab = "download")}
      >Download</button>
    </nav>
  </header>

  {#if tab === "library"}

    <div class="flex flex-1 overflow-hidden">
      <Sidebar
        {libraries}
        {playlists}
        activeLibraryId={activeLibraryId}
        activePlaylistId={activePlaylistId}
        activeTrackId={activeTrack?.id ?? null}
        onSelectLibrary={selectLibrary}
        onCreateLibrary={handleCreateLibrary}
        onRenameLibrary={handleRenameLibrary}
        onDeleteLibrary={handleDeleteLibrary}
        onSelectPlaylist={selectPlaylist}
        onCreatePlaylist={handleCreatePlaylist}
        onRenamePlaylist={handleRenamePlaylist}
        onDeletePlaylist={handleDeletePlaylist}
        onTagChange={async () => { dimensions = await db.getDimensions(); }}
        onTrackTagChange={loadLibraryTracks}
      />

      <div class="flex flex-col flex-1 overflow-hidden">

        <div
          role="button"
          tabindex="-1"
          class="flex flex-1 overflow-hidden"
          bind:this={mainEl}
          on:mousemove={onMouseMove}
          on:mouseup={onMouseUp}
        >

          <!-- Library pane -->
          <div class="flex flex-col overflow-hidden" style="width: {activePlaylistId ? splitPos * 100 + '%' : '100%'}">
            <div class="flex items-center justify-between px-4 py-1.5 bg-bg-2 border-b border-border flex-shrink-0">
              <span class="text-2xs font-semibold tracking-widest uppercase text-text-3">
                {libraries.find(l => l.id === activeLibraryId)?.name ?? "Library"}
              </span>
              <span class="text-2xs px-2 py-0.5 rounded-full bg-accent-dim text-accent">
                {libraryTracks.length} tracks
              </span>
            </div>
            <TrackList
              tracks={libraryTracks}
              {activeTrack}
              {dimensions}
              libraryId={activeLibraryId}
              activePlaylistId={activePlaylistId}
              onSelect={(t) => (activeTrack = t)}
              onRefresh={handleRefreshLibrary}
              onAddToPlaylist={handleAddToPlaylist}
              onAnalyse={handleTrackAnalysis}
            />
          </div>

          {#if activePlaylistId}
            <!-- Divider -->
            <div
              role="button"
              aria-label="Resize panes"
              tabindex="0"
              class="w-1 bg-bg-3 border-x border-border cursor-col-resize flex-shrink-0 flex flex-col items-center justify-center gap-1 hover:bg-accent transition-colors duration-150"
              on:mousedown={onSplitMouseDown}
              on:keydown={(e) => e.key === 'Enter' && onSplitMouseDown(e as any)}
            >
              <div class="w-0.5 h-0.5 rounded-full bg-text-3"></div>
              <div class="w-0.5 h-0.5 rounded-full bg-text-3"></div>
              <div class="w-0.5 h-0.5 rounded-full bg-text-3"></div>
            </div>

            <!-- Playlist pane -->
            <div class="flex flex-col overflow-hidden" style="width: {(1 - splitPos) * 100}%">
              <div class="flex items-center justify-between px-4 py-1.5 bg-bg-2 border-b border-border flex-shrink-0">
                <span class="text-2xs font-semibold tracking-widest uppercase text-text-3">
                  {playlists.find(p => p.id === activePlaylistId)?.name ?? "Playlist"}
                </span>
                <span class="text-2xs px-2 py-0.5 rounded-full bg-accent-dim text-accent">
                  {playlistTracks.length} tracks
                </span>
              </div>
              <PlaylistTrackList
                tracks={playlistTracks}
                {activeTrack}
                {dimensions}
                playlistId={activePlaylistId}
                onSelect={(t) => (activeTrack = t)}
                onRefresh={loadPlaylistTracks}
                onRemoveFromPlaylist={handleRemoveFromPlaylist}
              />
            </div>
          {/if}
        </div>

        <StudyPanel 
          track={activeTrack} 
          allTracks={libraryTracks} 
          onTrackUpdated={handleRefreshLibrary}
          isAnalysing={activeTrack ? analysingIds.has(activeTrack.id) : false}
        />

      </div>
    </div>

  {:else}

    <DownloadPage
      {libraries}
      onTrackDownloaded={async (track, libraryId) => {
        // Refresh the library that received the track
        await loadLibraries();
        if (activeLibraryId === libraryId) await loadLibraryTracks();
        // Auto-analyse
        analysingIds = new Set(analysingIds.add(track.id));
        try {
          await db.analyseTrack(track.id);
          if (activeLibraryId === libraryId) await handleRefreshLibrary();
        } finally {
          analysingIds.delete(track.id);
          analysingIds = new Set(analysingIds);
        }
      }}
    />
    
  {/if}
</div>