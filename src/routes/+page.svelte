<script lang="ts">
  import { onMount } from "svelte";
  import type { Library, Track } from "$lib/types";
  import { db } from "$lib/db";
  import Sidebar from "$lib/components/Sidebar.svelte";
  import TrackList from "$lib/components/TrackList.svelte";
  import StudyPanel from "$lib/components/StudyPanel.svelte";

  type Tab = "library" | "download";

  let tab: Tab = "library";
  let libraries: Library[] = [];
  let activeLibraryId: number | null = null;
  let tracks: Track[] = [];
  let activeTrack: Track | null = null;

  onMount(async () => {
    await loadLibraries();
  });

  async function loadLibraries() {
    libraries = await db.getLibraries();
    if (libraries.length > 0 && !activeLibraryId) {
      await selectLibrary(libraries[0].id);
    }
  }

  async function selectLibrary(id: number) {
    activeLibraryId = id;
    activeTrack = null;
    await loadTracks();
  }

  async function loadTracks() {
    if (!activeLibraryId) return;
    tracks = await db.getTracks(activeLibraryId);
  }

  async function handleCreateLibrary(name: string) {
    await db.createLibrary(name);
    await loadLibraries();
  }

  async function handleRenameLibrary(id: number, name: string) {
    await db.renameLibrary(id, name);
    await loadLibraries();
  }

  async function handleDeleteLibrary(id: number) {
    if (!confirm("Delete this library and all its tracks?")) return;
    await db.deleteLibrary(id);
    if (activeLibraryId === id) { activeLibraryId = null; tracks = []; activeTrack = null; }
    await loadLibraries();
  }

  async function handleRefresh() {
    await loadLibraries();
    await loadTracks();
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
        activeId={activeLibraryId}
        onSelect={selectLibrary}
        onCreate={handleCreateLibrary}
        onRename={handleRenameLibrary}
        onDelete={handleDeleteLibrary}
      />
      <div class="flex flex-col flex-1 overflow-hidden">
        <TrackList
          {tracks}
          {activeTrack}
          libraryId={activeLibraryId}
          onSelect={(t) => (activeTrack = t)}
          onRefresh={handleRefresh}
        />
        <StudyPanel track={activeTrack} allTracks={tracks} />
      </div>
    </div>
  {:else}
    <div class="flex-1 flex items-center justify-center">
      <div class="text-center">
        <span class="text-5xl text-text-3">⬇</span>
        <p class="font-display text-2xl text-text-2 mt-3 mb-1.5">Download</p>
        <p class="text-base text-text-3 leading-relaxed">Search YouTube and download MP3s directly into your library.<br>Coming soon.</p>
      </div>
    </div>
  {/if}
</div>