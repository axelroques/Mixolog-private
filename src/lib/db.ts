import { invoke } from "@tauri-apps/api/core";
import type { Library, Track, TagDimension, Tag, AnalysisResult, AnalysisBatchItem, HotCue, YoutubeResult } from "./types";

export const db = {

  // Layout settings
  getSetting: (key: string) => invoke<string | null>("get_setting", { key }),
  setSetting: (key: string, value: string) => invoke<void>("set_setting", { key, value }),
  reorderPlaylistTracks: (playlistId: number, trackIds: number[]) => invoke<void>("reorder_playlist_tracks", { playlistId, trackIds }),

  // Libraries
  getLibraries: () => invoke<Library[]>("get_libraries"),
  createLibrary: (name: string) => invoke<Library>("create_library", { payload: { name } }),
  renameLibrary: (id: number, name: string) => invoke<void>("rename_library", { id, name }),
  deleteLibrary: (id: number) => invoke<void>("delete_library", { id }),
  
  // Playlists
  getPlaylists: () => invoke<Library[]>("get_playlists"),
  createPlaylist: (name: string) => invoke<Library>("create_playlist", { payload: { name } }),
  renamePlaylist: (id: number, name: string) => invoke<void>("rename_playlist", { id, name }),
  deletePlaylist: (id: number) => invoke<void>("delete_playlist", { id }),

  // Tracks
  pickAudioFiles: () => invoke<string[]>("pick_audio_files"),
  getLibraryTracks: (libraryId: number) => invoke<Track[]>("get_tracks_from_library", { libraryId }),
  getPlaylistTracks: (playlistId: number) => invoke<Track[]>("get_tracks_from_playlist", { playlistId }),
  addTrackToLibrary: (payload: {
    library_id: number;
    title: string;
    artist: string;
    album: string;
    file_path: string;
    bpm?: number;
    key_note?: string;
    duration_secs?: number;
    favorite: boolean;
  }) => invoke<Track>("add_track_to_library", { payload }),
  addTrackToPlaylist: (playlistId: number, trackId: number) => invoke<void>("add_track_to_playlist", { playlistId, trackId }),
  deleteTrack: (id: number) => invoke<void>("delete_track", { id }),
  removeTrackFromPlaylist: (playlistId: number, trackId: number) => invoke<void>("remove_track_from_playlist", { playlistId, trackId }),
  toggleFavorite: (id: number) => invoke<boolean>("toggle_favorite", { id }),

  // Dimensions & tags
  getDimensions: () => invoke<TagDimension[]>("get_dimensions"),
  createDimension: (name: string) => invoke<TagDimension>("create_dimension", { name }),
  deleteDimension: (id: number) => invoke<void>("delete_dimension", { id }),
  createTag: (dimensionId: number, name: string, color: string) =>
    invoke<Tag>("create_tag", { dimensionId, name, color }),
  deleteTag: (id: number) => invoke<void>("delete_tag", { id }),
  getTrackTags: (trackId: number) => invoke<number[]>("get_track_tags", { trackId }),
  toggleTrackTag: (trackId: number, tagId: number) =>
    invoke<boolean>("toggle_track_tag", { trackId, tagId }),

  // Analysis
  analyseTrack: (trackId: number) => invoke<AnalysisResult>("analyse_track", { trackId }),
  analyseBatch: (trackIds: number[]) => invoke<AnalysisBatchItem[]>("analyse_batch", { trackIds }),
  sidecarPing: () => invoke<boolean>("sidecar_ping"),

  // Hot cues
  getHotCues: (trackId: number) => invoke<HotCue[]>("get_hot_cues", { trackId }),
  addHotCue: (payload: {
    track_id: number;
    label: string;
    position_secs: number;
    color: string;
  }) => invoke<HotCue>("add_hot_cue", { payload }),
  deleteHotCue: (id: number) => invoke<void>("delete_hot_cue", { id }),

  // Download
  searchYoutube: (query: string) => invoke<YoutubeResult[]>("search_youtube", { query }),
  downloadTrackYt: (payload: {
videoId: string;
    libraryId: number;
    outputDir: string;
  }) => invoke<Track>("download_track_yt", {
    videoId: payload.videoId,
    libraryId: payload.libraryId,
    outputDir: payload.outputDir,
  }),
  getDownloadDir: () => invoke<string>("get_download_dir"),
 
};