import { invoke } from "@tauri-apps/api/core";
import type { Library, Track, HotCue } from "./types";

export const db = {
  // Libraries
  getLibraries: () => invoke<Library[]>("get_libraries"),
  createLibrary: (name: string) => invoke<Library>("create_library", { payload: { name } }),
  renameLibrary: (id: number, name: string) => invoke<void>("rename_library", { id, name }),
  deleteLibrary: (id: number) => invoke<void>("delete_library", { id }),

  // Tracks
  pickAudioFiles: () => invoke<string[]>("pick_audio_files"),
  getTracks: (libraryId: number) => invoke<Track[]>("get_tracks", { libraryId }),
  addTrack: (payload: {
    library_id: number;
    title: string;
    artist: string;
    album: string;
    file_path: string;
    bpm?: number;
    key_note?: string;
    duration_secs?: number;
    favorite: boolean;
  }) => invoke<Track>("add_track", { payload }),
  toggleFavorite: (id: number) => invoke<boolean>("toggle_favorite", { id }),
  deleteTrack: (id: number) => invoke<void>("delete_track", { id }),

  // Hot cues
  getHotCues: (trackId: number) => invoke<HotCue[]>("get_hot_cues", { trackId }),
  addHotCue: (payload: {
    track_id: number;
    label: string;
    position_secs: number;
    color: string;
  }) => invoke<HotCue>("add_hot_cue", { payload }),
  deleteHotCue: (id: number) => invoke<void>("delete_hot_cue", { id }),
};