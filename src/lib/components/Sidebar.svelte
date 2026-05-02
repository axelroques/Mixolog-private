<script lang="ts">
  import SidebarSection from "./SidebarSection.svelte";
  import TagPanel from "./TagPanel.svelte";
  import type { Library, Playlist } from "$lib/types";

  export let libraries: Library[] = [];
  export let playlists: Playlist[] = [];
  export let activeLibraryId: number | null = null;
  export let activePlaylistId: number | null = null;
  export let activeTrackId: number | null = null;
  export let onSelectLibrary: (id: number) => void;
  export let onCreateLibrary: (name: string) => void;
  export let onRenameLibrary: (id: number, name: string) => void;
  export let onDeleteLibrary: (id: number) => void;
  export let onSelectPlaylist: (id: number) => void;
  export let onCreatePlaylist: (name: string) => void;
  export let onRenamePlaylist: (id: number, name: string) => void;
  export let onDeletePlaylist: (id: number) => void;
  export let onTagChange: () => void = () => {};
  export let onTrackTagChange: () => void = () => {};
</script>

<aside class="w-[200px] min-w-[200px] h-full bg-bg-2 border-r border-border flex flex-col overflow-hidden">
  <nav class="py-3 flex-1 overflow-y-auto">

    <SidebarSection
      title="Libraries"
      items={libraries}
      activeId={activeLibraryId}
      onSelect={onSelectLibrary}
      onCreate={onCreateLibrary}
      onRename={onRenameLibrary}
      onDelete={onDeleteLibrary}
    />

    <!-- Separator -->
    <div class="my-3 border-t border-border mx-3"></div>

    <SidebarSection
      title="Playlists"
      items={playlists}
      activeId={activePlaylistId}
      onSelect={onSelectPlaylist}
      onCreate={onCreatePlaylist}
      onRename={onRenamePlaylist}
      onDelete={onDeletePlaylist}
    />

    <!-- Separator -->
    <div class="my-3 border-t border-border mx-3"></div>
    <p class="text-2xs font-semibold tracking-widest uppercase text-text-3 px-4 pb-2">Tags</p>
    <TagPanel 
      activeTrackId={activeTrackId} 
      onChange={onTagChange}
      onTrackTagChange={onTrackTagChange}
    />

  </nav>
</aside>