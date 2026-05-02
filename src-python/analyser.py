"""
Audio analysis using essentia.
Returns BPM, key, beat grid, and waveform envelope.
"""

import numpy as np
import essentia.standard as es


# Camelot wheel mapping for key output normalisation
KEY_TO_CAMELOT = {
    ("C",  "major"): "8B",  ("G",  "major"): "9B",  ("D",  "major"): "10B",
    ("A",  "major"): "11B", ("E",  "major"): "12B",  ("B",  "major"): "1B",
    ("F#", "major"): "2B",  ("Db", "major"): "3B",  ("Ab", "major"): "4B",
    ("Eb", "major"): "5B",  ("Bb", "major"): "6B",  ("F",  "major"): "7B",
    ("A",  "minor"): "8A",  ("E",  "minor"): "9A",  ("B",  "minor"): "10A",
    ("F#", "minor"): "11A", ("C#", "minor"): "12A", ("G#", "minor"): "1A",
    ("Eb", "minor"): "2A",  ("Bb", "minor"): "3A",  ("F",  "minor"): "4A",
    ("C",  "minor"): "5A",  ("G",  "minor"): "6A",  ("D",  "minor"): "7A",
}

# Normalise essentia key names to our format
KEY_NAME_MAP = {
    "C": "C", "C#": "C#", "Db": "Db", "D": "D", "D#": "D#", "Eb": "Eb",
    "E": "E", "F": "F", "F#": "F#", "Gb": "F#", "G": "G", "G#": "G#",
    "Ab": "Ab", "A": "A", "A#": "Bb", "Bb": "Bb", "B": "B",
}


def compute_waveform_envelope(audio: np.ndarray, num_samples: int = 1000) -> list[float]:
    """Downsample audio to a fixed number of amplitude peaks for waveform display."""
    total = len(audio)
    if total == 0:
        return [0.0] * num_samples
    chunk_size = max(1, total // num_samples)
    envelope = []
    for i in range(num_samples):
        start = i * chunk_size
        end = min(start + chunk_size, total)
        chunk = np.abs(audio[start:end])
        envelope.append(float(np.max(chunk)) if len(chunk) > 0 else 0.0)
    # Normalise to 0-1
    max_val = max(envelope) if max(envelope) > 0 else 1.0
    return [v / max_val for v in envelope]


def analyse_file(path: str, waveform_samples: int = 1000) -> dict:
    """
    Analyse an audio file and return:
    - bpm: float
    - key_note: str (e.g. "Am", "C#")
    - camelot: str (e.g. "8A", "12B")
    - key_scale: str ("major" or "minor")
    - key_confidence: float (0-1)
    - bpm_confidence: float (0-1)
    - duration_secs: float
    - beats: list[float] (beat timestamps in seconds)
    - waveform: list[float] (normalised amplitude envelope)
    """

    # Load audio as mono, 44100 Hz
    loader = es.MonoLoader(filename=path, sampleRate=44100)
    audio = loader()

    duration_secs = float(len(audio)) / 44100.0

    # ── BPM & beat tracking ───────────────────────────────────────────────────
    rhythm_extractor = es.RhythmExtractor2013(method="multifeature")
    bpm, beats, bpm_confidence, _, beats_loudness = rhythm_extractor(audio)

    # ── Key detection ─────────────────────────────────────────────────────────
    key_extractor = es.KeyExtractor(profileType="temperley")
    key, scale, key_confidence = key_extractor(audio)

    # Normalise key name
    key_normalised = KEY_NAME_MAP.get(key, key)

    # Build key_note string (e.g. "Am", "C#", "Gm")
    if scale == "minor":
        key_note = key_normalised + "m"
    else:
        key_note = key_normalised

    camelot = KEY_TO_CAMELOT.get((key_normalised, scale), "")

    # ── Waveform envelope ─────────────────────────────────────────────────────
    waveform = compute_waveform_envelope(audio, waveform_samples)

    return {
        "bpm": round(float(bpm), 2),
        "key_note": key_note,
        "key_scale": scale,
        "camelot": camelot,
        "key_confidence": round(float(key_confidence), 3),
        "bpm_confidence": round(float(bpm_confidence), 3),
        "duration_secs": round(duration_secs, 3),
        "beats": [round(float(b), 4) for b in beats.tolist()],
        "waveform": waveform,
    }