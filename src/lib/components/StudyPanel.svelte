<script lang="ts">
  import { convertFileSrc } from "@tauri-apps/api/core";
  import { onMount, onDestroy } from "svelte";
  import type { Track, HotCue } from "$lib/types";
  import { formatDuration, relatedTracks, CAMELOT, CUE_COLORS } from "$lib/types";
  import { db } from "$lib/db";
  import Waveform from "./Waveform.svelte";

  export let track: Track | null = null;
  export let allTracks: Track[] = [];
  export let onTrackUpdated: () => void = () => {};
  export let isAnalysing: boolean = false;

  // ── Analysis state ────────────────────────────────────────────────────────
  let analysisError: string | null = null;

  // ── Audio engine ──────────────────────────────────────────────────────────
  let audio: HTMLAudioElement | null = null;
  let playing = false;
  let currentTime = 0;  // seconds

  // ── Waveform / view state ─────────────────────────────────────────────────
  let zoom = 1;
  let scrollRatio = 0;

  // ── Hot cues ──────────────────────────────────────────────────────────────
  let hotCues: HotCue[] = [];
  let addingCue = false;
  let newCueLabel = "";
  let newCueColor = CUE_COLORS[0];

  // ── Derived ───────────────────────────────────────────────────────────────
  $: waveform = track?.waveform_data ? JSON.parse(track.waveform_data) : [];
  $: beats    = track?.beats_data    ? JSON.parse(track.beats_data)    : [];
  $: related  = track ? relatedTracks(track, allTracks) : [];
  $: camelot  = track?.key_note ? CAMELOT[track.key_note]?.label : null;
  $: playheadRatio = (track?.duration_secs && track.duration_secs > 0)
    ? currentTime / track.duration_secs : 0;

  // Keep scroll centred on playhead while playing
  $: if (playing) keepPlayheadVisible();

  // Reload everything when track changes
  $: if (track) onTrackChange(track);

  function onTrackChange(t: Track) {
    stopAudio();
    analysisError = null;
    zoom = 1;
    scrollRatio = 0;
    loadCues(t.id);
    if (t.file_path) loadAudio(t.file_path);
  }

  // ── Audio ─────────────────────────────────────────────────────────────────
  function loadAudio(path: string) {
    if (audio) { audio.pause(); audio.src = ""; audio = null; }
    const src = convertFileSrc(path);
    console.log("[audio] loading:", src);
    audio = new Audio(src);
    audio.preload = "auto";
    audio.addEventListener("ended", () => { playing = false; });
    audio.addEventListener("error", () => {
      if (!audio) return; // ignore errors from cleanup
      console.error("[audio] error code:", audio.error?.code, "src:", audio.src);
    });
    currentTime = 0;
    playing = false;
  }

  function togglePlay() {
    if (!audio) return;
    if (playing) {
      audio.pause();
      playing = false;
    } else {
      audio.play().then(() => {
        playing = true;
      }).catch((e) => {
        console.error("Playback failed:", e);
        playing = false;
      });
    }
  }

  function seekTo(ratio: number) {
    if (!audio || !track?.duration_secs) return;
    const t = ratio * track.duration_secs;
    audio.currentTime = t;
    currentTime = t;
  }

  function skipBeats(n: number) {
    if (!audio || !track?.duration_secs || beats.length === 0) return;
    const now = audio.currentTime;
    // Find current beat index
    let idx = beats.findIndex((b: number) => b > now) - 1;
    idx = Math.max(0, idx);
    const target = beats[Math.min(Math.max(0, idx + n), beats.length - 1)];
    audio.currentTime = target;
    currentTime = target;
  }

  function keepPlayheadVisible() {
    if (!track?.duration_secs) return;
    const windowSize = 1 / zoom;
    const visEnd = scrollRatio + windowSize;
    // If playhead is near the right edge, scroll forward
    if (playheadRatio > visEnd - windowSize * 0.1) {
      scrollRatio = Math.min(1 - windowSize, playheadRatio - windowSize * 0.1);
    }
    // If playhead is behind the left edge, scroll back
    if (playheadRatio < scrollRatio) {
      scrollRatio = Math.max(0, playheadRatio - windowSize * 0.05);
    }
  }

  function stopAudio() {
    if (audio) { audio.pause(); audio.src = ""; audio = null; }
    playing = false;
    currentTime = 0;
  }

  // Efficient audio visualization
  let rafId: number;
  function startPolling() {
    cancelAnimationFrame(rafId);
    function tick() {
      if (audio) currentTime = audio.currentTime;
      rafId = requestAnimationFrame(tick);
    }
    rafId = requestAnimationFrame(tick);
  }

  onMount(() => startPolling());
  onDestroy(() => {
    cancelAnimationFrame(rafId);
    stopAudio();
  });

  // ── Zoom ──────────────────────────────────────────────────────────────────
  function setZoom(z: number) {
    const newZoom = Math.max(1, Math.min(32, z));
    // Keep playhead centred when zooming
    const windowSize = 1 / newZoom;
    scrollRatio = Math.max(0, Math.min(1 - windowSize, playheadRatio - windowSize / 2));
    zoom = newZoom;
  }

  function onWheelZoom(e: WheelEvent) {
    e.preventDefault();
    const delta = e.deltaY > 0 ? -0.5 : 0.5;
    setZoom(zoom + delta * zoom * 0.2);
  }

  // ── Hot cues ──────────────────────────────────────────────────────────────
  async function loadCues(id: number) {
    hotCues = await db.getHotCues(id);
  }

  async function handleAddCueAtPlayhead() {
    if (!track || !newCueLabel.trim()) return;
    await db.addHotCue({
      track_id: track.id,
      label: newCueLabel.trim(),
      position_secs: currentTime,
      color: newCueColor,
    });
    newCueLabel = "";
    newCueColor = CUE_COLORS[hotCues.length % CUE_COLORS.length];
    addingCue = false;
    await loadCues(track.id);
  }

  async function handleDeleteCue(id: number) {
    await db.deleteHotCue(id);
    if (track) await loadCues(track.id);
  }

  function jumpToCue(cue: HotCue) {
    if (!audio || !track?.duration_secs) return;
    audio.currentTime = cue.position_secs;
    currentTime = cue.position_secs;
    if (!playing) {
      audio.play().then(() => { playing = true; }).catch(console.error);
    }
  }

  // ── Analysis ──────────────────────────────────────────────────────────────
  async function handleAnalyse() {
    if (!track) return;
    analysisError = null;
    try {
      await db.analyseTrack(track.id);
      onTrackUpdated();
    } catch (e) {
      analysisError = String(e);
    }
  }

  function formatTime(secs: number): string {
    const m = Math.floor(secs / 60);
    const s = Math.floor(secs % 60);
    const ms = Math.floor((secs % 1) * 10);
    return `${m}:${s.toString().padStart(2, "0")}.${ms}`;
  }

  // ── Misc. ──────────────────────────────────────────────────────────────
  function focusOnMount(node: HTMLElement) {
   node.focus();
  }
</script>

<div class="border-t border-border bg-bg-1 flex flex-col min-h-[220px] max-h-[320px] {!track ? 'items-center justify-center' : ''}">

  {#if !track}
    <p class="text-text-3 text-base">Select a track to analyse</p>
  {:else}

    <!-- Header -->
    <div class="flex items-center justify-between px-4 py-2 border-b border-border-subtle flex-shrink-0">
      <div>
        <span class="font-display text-md font-semibold text-text-1">{track.title}</span>
        <span class="block text-sm text-text-3 mt-0.5">
          {track.artist || "Unknown"}
          {#if track.key_note}&nbsp;·&nbsp;<span class="text-accent">{track.key_note}</span>{/if}
          {#if camelot}&nbsp;<span class="inline-block px-1 py-0.5 bg-accent-dim text-accent rounded text-2xs font-mono">{camelot}</span>{/if}
          {#if track.bpm}&nbsp;·&nbsp;<span class="text-accent">{track.bpm.toFixed(1)} BPM</span>{/if}
          &nbsp;·&nbsp;{formatDuration(track.duration_secs)}
        </span>
        {#if analysisError}
          <span class="text-2xs text-red mt-0.5 block">{analysisError}</span>
        {/if}
      </div>
      <div class="flex items-center gap-2">
        {#if isAnalysing}
          <div class="flex items-center gap-2 text-text-3 text-xs">
            <svg class="animate-spin w-3.5 h-3.5 text-accent" fill="none" viewBox="0 0 24 24">
              <circle class="opacity-25" cx="12" cy="12" r="10" stroke="currentColor" stroke-width="4"/>
              <path class="opacity-75" fill="currentColor" d="M4 12a8 8 0 018-8v8z"/>
            </svg>
            Analysing…
          </div>
        {:else if track.bpm}
          <button
            class="px-2 py-1 bg-transparent border border-border rounded text-text-3 text-xs cursor-pointer hover:border-accent hover:text-accent transition-colors"
            on:click={handleAnalyse}
            title="Re-run analysis"
          >↻ Re-analyse</button>
        {:else}
          <button
            class="px-3 py-1 bg-accent border-none rounded-md text-white text-sm cursor-pointer hover:opacity-85 transition-opacity"
            on:click={handleAnalyse}
          >Analyse</button>
        {/if}
      </div>
    </div>

    <!-- ── Transport bar ──────────────────────────────────────────────────── -->
    <div class="flex items-center gap-2 px-4 py-1.5 border-b border-border-subtle flex-shrink-0">

      <!-- Skip back 8 beats -->
      <button
        title="Back 8 beats"
        class="bg-transparent border-none text-text-2 hover:text-text-1 cursor-pointer text-base px-1 disabled:opacity-30 transition-colors"
        disabled={beats.length === 0}
        on:click={() => skipBeats(-8)}
      >⏮</button>

      <!-- Skip back 1 beat -->
      <button
        title="Back 1 beat"
        class="bg-transparent border-none text-text-2 hover:text-text-1 cursor-pointer text-sm px-1 disabled:opacity-30 transition-colors"
        disabled={beats.length === 0}
        on:click={() => skipBeats(-1)}
      >◀</button>

      <!-- Play / Pause -->
      <button
        title={playing ? "Pause" : "Play"}
        class="w-8 h-8 flex items-center justify-center bg-accent border-none rounded-full text-white cursor-pointer hover:opacity-85 transition-opacity text-sm"
        on:click={togglePlay}
      >{playing ? "⏸" : "▶"}</button>

      <!-- Skip forward 1 beat -->
      <button
        title="Forward 1 beat"
        class="bg-transparent border-none text-text-2 hover:text-text-1 cursor-pointer text-sm px-1 disabled:opacity-30 transition-colors"
        disabled={beats.length === 0}
        on:click={() => skipBeats(1)}
      >▶</button>

      <!-- Skip forward 8 beats -->
      <button
        title="Forward 8 beats"
        class="bg-transparent border-none text-text-2 hover:text-text-1 cursor-pointer text-base px-1 disabled:opacity-30 transition-colors"
        disabled={beats.length === 0}
        on:click={() => skipBeats(8)}
      >⏭</button>

      <!-- Time display -->
      <span class="text-xs font-mono text-text-2 tabular-nums ml-1">
        {formatTime(currentTime)} / {formatDuration(track.duration_secs)}
      </span>

      <div class="flex-1"></div>

      <!-- Zoom controls -->
      <span class="text-2xs text-text-3">Zoom</span>
      <button
        class="bg-transparent border border-border rounded px-1.5 py-0.5 text-xs text-text-2 cursor-pointer hover:border-accent hover:text-accent transition-colors"
        on:click={() => setZoom(zoom / 1.5)}
        disabled={zoom <= 1}
        title="Zoom out"
      >−</button>
      <span class="text-xs text-text-2 tabular-nums w-8 text-center">{zoom.toFixed(1)}×</span>
      <button
        class="bg-transparent border border-border rounded px-1.5 py-0.5 text-xs text-text-2 cursor-pointer hover:border-accent hover:text-accent transition-colors"
        on:click={() => setZoom(zoom * 1.5)}
        title="Zoom in"
      >+</button>
      <button
        class="bg-transparent border border-border rounded px-1.5 py-0.5 text-xs text-text-2 cursor-pointer hover:border-accent hover:text-accent transition-colors ml-1"
        on:click={() => { zoom = 1; scrollRatio = 0; }}
        title="Reset zoom"
      >fit</button>

      <!-- Add hot cue at playhead -->
      <button
        class="ml-2 px-3 py-1 bg-transparent border border-border rounded-md text-text-2 text-xs cursor-pointer hover:border-accent hover:text-accent transition-colors"
        on:click={() => (addingCue = !addingCue)}
      >+ Cue</button>
    </div>

    <!-- ── Waveform ────────────────────────────────────────────────────────── -->
    <div
      class="px-4 py-2 flex-shrink-0"
      on:wheel={onWheelZoom}
    >
      <Waveform
        waveformData={waveform}
        {beats}
        duration={track.duration_secs ?? 0}
        {hotCues}
        playhead={playheadRatio}
        {zoom}
        {scrollRatio}
        onSeek={seekTo}
      />
    </div>

    <!-- Scroll bar (only when zoomed) -->
    {#if zoom > 1}
      <div class="px-4 pb-1 flex-shrink-0">
        <input
          type="range"
          min="0"
          max="1"
          step="0.001"
          bind:value={scrollRatio}
          class="w-full h-1 accent-accent cursor-pointer"
          on:input={(e) => {
            const windowSize = 1 / zoom;
            scrollRatio = Math.max(0, Math.min(1 - windowSize, parseFloat((e.target as HTMLInputElement).value)));
          }}
        />
      </div>
    {/if}

    <!-- ── Add cue form ────────────────────────────────────────────────────── -->
    {#if addingCue}
      <form
        class="flex items-center gap-2 px-4 py-1.5 border-t border-border-subtle bg-bg-2 flex-shrink-0"
        on:submit|preventDefault={handleAddCueAtPlayhead}
      >
        <span class="text-2xs text-text-3">At {formatTime(currentTime)}</span>
        <input
          class="flex-1 px-2 py-1 bg-bg-1 border border-accent rounded text-text-1 text-xs outline-none"
          bind:value={newCueLabel}
          placeholder="Cue label"
          use:focusOnMount
        />
        <div class="flex gap-1">
          {#each CUE_COLORS as c}
            <button
              title="Cue color"
              type="button"
              class="w-3.5 h-3.5 rounded-full border-2 cursor-pointer p-0 {newCueColor === c ? 'border-text-1 scale-110' : 'border-transparent'}"
              style="background:{c}"
              on:click={() => (newCueColor = c)}
            ></button>
          {/each}
        </div>
        <button type="submit" class="px-2 py-1 bg-accent text-white border-none rounded text-xs cursor-pointer">Add</button>
        <button type="button" class="px-2 py-1 bg-transparent text-text-3 border border-border rounded text-xs cursor-pointer" on:click={() => (addingCue = false)}>Cancel</button>
      </form>
    {/if}

    <!-- ── Hot cues strip ─────────────────────────────────────────────────── -->
    <div class="flex items-center gap-2 px-4 py-1.5 border-t border-border-subtle overflow-x-auto flex-shrink-0">
      <span class="text-2xs font-semibold tracking-widest uppercase text-text-3 whitespace-nowrap">Cues</span>
      {#if hotCues.length === 0}
        <span class="text-xs text-text-3">No hot cues — add one above</span>
      {:else}
        {#each hotCues as cue (cue.id)}
          <div
            class="flex items-center gap-1.5 px-2.5 py-1 rounded-md border text-xs font-medium cursor-pointer whitespace-nowrap transition-opacity"
            style="background:{cue.color}22; border-color:{cue.color}66; color:{cue.color}"
            role="button"
            tabindex="0"
            on:click={() => jumpToCue(cue)}
            on:keydown={(e) => e.key === 'Enter' && jumpToCue(cue)}
          >
            <span>▶</span>
            <span>{cue.label}</span>
            <span class="font-mono text-2xs opacity-70">{formatTime(cue.position_secs)}</span>
            <button
              class="bg-transparent border-none cursor-pointer text-xs opacity-50 hover:opacity-100 p-0 leading-none"
              style="color:{cue.color}"
              on:click|stopPropagation={() => handleDeleteCue(cue.id)}
            >×</button>
          </div>
        {/each}
      {/if}
    </div>

    <!-- ── Related tracks ─────────────────────────────────────────────────── -->
    {#if related.length > 0}
      <div class="flex items-center gap-2 px-4 py-1.5 border-t border-border-subtle overflow-x-auto flex-shrink-0">
        <span class="text-2xs font-semibold tracking-widest uppercase text-text-3 whitespace-nowrap">Pairs well with</span>
        {#each related as r}
          <div class="flex flex-col px-2.5 py-1.5 bg-bg-2 border border-border rounded-md min-w-[100px] cursor-pointer hover:border-accent transition-colors">
            <span class="text-xs font-medium text-text-1 whitespace-nowrap overflow-hidden text-ellipsis max-w-[130px]">{r.title}</span>
            <span class="text-2xs text-text-3 mt-0.5">
              {#if r.key_note}<span class="text-accent">{r.key_note}</span>{/if}
              {#if r.bpm}&nbsp;· {r.bpm.toFixed(0)}{/if}
            </span>
          </div>
        {/each}
      </div>
    {/if}

  {/if}
</div>