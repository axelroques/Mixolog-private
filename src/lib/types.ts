export interface Library {
  id: number;
  name: string;
  track_count: number;
}

export interface Playlist {
  id: number;
  name: string;
  track_count: number;
}

export interface Track {
  id: number;
  library_id: number;
  title: string;
  artist: string;
  album: string | null;
  file_path: string;
  bpm: number | null;
  key_note: string | null;
  duration_secs: number | null;
  favorite: boolean;
  waveform_data: string | null;
  beats_data: string | null;
  added_at: string;
  tags?: number[];
}

export interface Tag {
  id: number;
  dimension_id: number;
  name: string;
  color: string;
}

export interface TagDimension {
  id: number;
  name: string;
  tags: Tag[];
}

export interface AnalysisResult {
  bpm: number;
  key_note: string;
  camelot: string;
  key_confidence: number;
  bpm_confidence: number;
  duration_secs: number;
  beats: number[];
  waveform: number[];
}

export interface AnalysisBatchItem {
  path: string;
  ok: boolean;
  data?: AnalysisResult;
  error?: string;
}

export interface HotCue {
  id: number;
  track_id: number;
  label: string;
  position_secs: number;
  color: string;
}

export interface YoutubeResult {
  id: string;
  title: string;
  channel: string;
  duration_secs: number;
  view_count: number;
  thumbnail_url: string;
  url: string;
}

// Camelot wheel — key compatibility for harmonic mixing
export const CAMELOT: Record<string, { adjacent: string[]; label: string }> = {
  Am:  { label: "8A",  adjacent: ["Em", "Dm", "C"]    },
  Em:  { label: "9A",  adjacent: ["Bm", "Am", "G"]    },
  Bm:  { label: "10A", adjacent: ["F#m","Em", "D"]    },
  "F#m":{ label: "11A", adjacent: ["C#m","Bm", "A"]   },
  "C#m":{ label: "12A", adjacent: ["G#m","F#m","E"]   },
  "G#m":{ label: "1A",  adjacent: ["Ebm","C#m","B"]   },
  Ebm: { label: "2A",  adjacent: ["Bbm","G#m","F#"]   },
  Bbm: { label: "3A",  adjacent: ["Fm", "Ebm","Db"]   },
  Fm:  { label: "4A",  adjacent: ["Cm", "Bbm","Ab"]   },
  Cm:  { label: "5A",  adjacent: ["Gm", "Fm", "Eb"]   },
  Gm:  { label: "6A",  adjacent: ["Dm", "Cm", "Bb"]   },
  Dm:  { label: "7A",  adjacent: ["Am", "Gm", "F"]    },
  C:   { label: "8B",  adjacent: ["G",  "F",  "Am"]   },
  G:   { label: "9B",  adjacent: ["D",  "C",  "Em"]   },
  D:   { label: "10B", adjacent: ["A",  "G",  "Bm"]   },
  A:   { label: "11B", adjacent: ["E",  "D",  "F#m"]  },
  E:   { label: "12B", adjacent: ["B",  "A",  "C#m"]  },
  B:   { label: "1B",  adjacent: ["F#", "E",  "G#m"]  },
  "F#":{ label: "2B",  adjacent: ["Db", "B",  "Ebm"]  },
  Db:  { label: "3B",  adjacent: ["Ab", "F#", "Bbm"]  },
  Ab:  { label: "4B",  adjacent: ["Eb", "Db", "Fm"]   },
  Eb:  { label: "5B",  adjacent: ["Bb", "Ab", "Cm"]   },
  Bb:  { label: "6B",  adjacent: ["F",  "Eb", "Gm"]   },
  F:   { label: "7B",  adjacent: ["C",  "Bb", "Dm"]   },
};

export function formatDuration(secs: number | null): string {
  if (!secs) return "--:--";
  const m = Math.floor(secs / 60);
  const s = Math.floor(secs % 60);
  return `${m}:${s.toString().padStart(2, "0")}`;
}

export function relatedTracks(current: Track, all: Track[]): Track[] {
  if (!current.key_note) return [];
  const compatible = CAMELOT[current.key_note]?.adjacent ?? [];
  const keys = new Set([current.key_note, ...compatible]);
  return all
    .filter((t) => t.id !== current.id && t.key_note && keys.has(t.key_note))
    .sort((a, b) => {
      const da = Math.abs((a.bpm ?? 0) - (current.bpm ?? 0));
      const db = Math.abs((b.bpm ?? 0) - (current.bpm ?? 0));
      return da - db;
    })
    .slice(0, 8);
}

export const CUE_COLORS = [
  "#4A9EFF", "#1DB97A", "#F5A623", "#E24B4A",
  "#B66EFF", "#FF6EC7", "#00D4FF", "#FFD700",
];