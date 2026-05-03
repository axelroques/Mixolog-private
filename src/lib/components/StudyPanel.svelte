<script lang="ts">
  import type { Track, HotCue } from "$lib/types";
  import { formatDuration, relatedTracks, CAMELOT, CUE_COLORS } from "$lib/types";
  import { db } from "$lib/db";
  import Waveform from "./Waveform.svelte";

  export let track: Track | null = null;
  export let allTracks: Track[] = [];
  export let onTrackUpdated: () => void = () => {};

  let hotCues: HotCue[] = [];
  let playhead = 0;
  let addingCue = false;
  let newCueLabel = "";
  let newCueSecs = "";
  let newCueColor = CUE_COLORS[0];
  let analysing = false;
  let analysisError: string | null = null;

  $: if (track) loadCues(track.id);
  $: waveform = track?.waveform_data ? JSON.parse(track.waveform_data) : [];
  $: related = track ? relatedTracks(track, allTracks) : [];
  $: camelot = track?.key_note ? CAMELOT[track.key_note]?.label : null;
  $: needsAnalysis = track && !track.bpm && !track.key_note;

  async function handleAnalyse() {
    if (!track) return;
    analysing = true;
    analysisError = null;
    try {
      await db.analyseTrack(track.id);
      onTrackUpdated();
    } catch (e) {
      analysisError = String(e);
    } finally {
      analysing = false;
    }
  }

  async function loadCues(id: number) {
    hotCues = await db.getHotCues(id);
    addingCue = false;
  }

  async function handleAddCue() {
    if (!track || !newCueLabel.trim()) return;
    await db.addHotCue({
      track_id: track.id,
      label: newCueLabel.trim(),
      position_secs: parseFloat(newCueSecs) || 0,
      color: newCueColor,
    });
    newCueLabel = ""; newCueSecs = ""; newCueColor = CUE_COLORS[0];
    addingCue = false;
    await loadCues(track.id);
  }

  async function handleDeleteCue(id: number) {
    await db.deleteHotCue(id);
    if (track) await loadCues(track.id);
  }

  function onSeek(ratio: number) {
    playhead = Math.max(0, Math.min(1, ratio));
  }
</script>

<div class="border-t border-border bg-bg-1 flex flex-col min-h-[220px] max-h-[320px] {!track ? 'items-center justify-center' : ''}">

  {#if !track}
    <p class="text-text-3 text-base">Select a track to analyse</p>
  {:else}

    <!-- Header -->
    <div class="flex items-center justify-between px-4 py-2.5 border-b border-border-subtle">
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
        {#if needsAnalysis || analysing}
          <button
            class="px-3 py-1 bg-accent border-none rounded-md text-white text-sm cursor-pointer hover:opacity-85 transition-opacity disabled:opacity-50"
            on:click={handleAnalyse}
            disabled={analysing}
          >
            {analysing ? "Analysing…" : "Analyse"}
          </button>
        {:else if track.bpm}
          <button
            class="px-3 py-1 bg-transparent border border-border rounded-md text-text-3 text-sm cursor-pointer hover:border-accent hover:text-accent transition-colors"
            on:click={handleAnalyse}
            disabled={analysing}
            title="Re-run analysis"
          >↻ Re-analyse</button>
        {/if}
        <button
          class="px-3 py-1 bg-transparent border border-border rounded-md text-text-2 text-sm cursor-pointer hover:border-accent hover:text-accent transition-colors duration-100"
          on:click={() => (addingCue = !addingCue)}
        >+ Hot cue</button>
      </div>
    </div>

    <!-- Waveform -->
    <div class="px-4 py-2">
      <Waveform waveformData={waveform} duration={track.duration_secs ?? 0} {hotCues} {playhead} {onSeek} />
    </div>

    <!-- Add cue form -->
    {#if addingCue}
      <form class="flex items-center gap-1.5 px-4 py-1.5 border-t border-border-subtle bg-bg-2" on:submit|preventDefault={handleAddCue}>
        <input class="flex-1 px-2 py-1 bg-bg-1 border border-border rounded text-text-1 text-sm outline-none focus:border-accent" bind:value={newCueLabel} placeholder="Label" required />
        <input class="w-16 px-2 py-1 bg-bg-1 border border-border rounded text-text-1 text-sm outline-none focus:border-accent" bind:value={newCueSecs} placeholder="Sec" type="number" step="0.1" />
        <div class="flex gap-1">
          {#each CUE_COLORS as c}
            <button
              title="Cue color"
              type="button"
              class="w-3.5 h-3.5 rounded-full border-2 cursor-pointer p-0 transition-all {newCueColor === c ? 'border-text-1 scale-110' : 'border-transparent'}"
              style="background:{c}"
              on:click={() => (newCueColor = c)}
            ></button>
          {/each}
        </div>
        <button type="submit" class="px-2.5 py-1 bg-accent text-white border-none rounded text-sm cursor-pointer">Add</button>
        <button type="button" class="px-2.5 py-1 bg-transparent text-text-3 border border-border rounded text-sm cursor-pointer" on:click={() => (addingCue = false)}>Cancel</button>
      </form>
    {/if}

    <!-- Hot cues strip -->
    <div class="flex items-center gap-2 px-4 py-1.5 border-t border-border-subtle overflow-x-auto">
      <span class="text-2xs font-semibold tracking-widest uppercase text-text-3 whitespace-nowrap">Cues</span>
      {#if hotCues.length === 0}
        <span class="text-sm text-text-3">No hot cues yet</span>
      {:else}
        {#each hotCues as cue (cue.id)}
          <div
            class="flex items-center gap-1.5 px-2.5 py-1 rounded-md border text-sm font-medium cursor-pointer whitespace-nowrap transition-opacity"
            style="background:{cue.color}22; border-color:{cue.color}66; color:{cue.color}"
            role="button"
            tabindex="0"
            on:click={() => { if (track?.duration_secs) onSeek(cue.position_secs / track.duration_secs); }}
            on:keydown={(e) => e.key === 'Enter' && track?.duration_secs && onSeek(cue.position_secs / track.duration_secs)}
          >
            <span>{cue.label}</span>
            <span class="text-2xs opacity-80 font-mono">{formatDuration(cue.position_secs)}</span>
            <button
              class="bg-transparent border-none cursor-pointer text-sm opacity-50 hover:opacity-100 p-0 leading-none"
              style="color:{cue.color}"
              on:click|stopPropagation={() => handleDeleteCue(cue.id)}
            >×</button>
          </div>
        {/each}
      {/if}
    </div>

    <!-- Related tracks -->
    {#if related.length > 0}
      <div class="flex items-center gap-2 px-4 py-1.5 border-t border-border-subtle overflow-x-auto">
        <span class="text-2xs font-semibold tracking-widest uppercase text-text-3 whitespace-nowrap">Pairs well with</span>
        <div class="flex gap-1.5">
          {#each related as r}
            <div class="flex flex-col px-2.5 py-1.5 bg-bg-2 border border-border rounded-md min-w-[100px] cursor-pointer hover:border-accent transition-colors duration-100">
              <span class="text-xs font-medium text-text-1 whitespace-nowrap overflow-hidden text-ellipsis max-w-[120px]">{r.title}</span>
              <span class="text-2xs text-text-3 mt-0.5">
                {#if r.key_note}<span class="text-accent">{r.key_note}</span>{/if}
                {#if r.bpm}&nbsp;· {r.bpm.toFixed(0)}{/if}
              </span>
            </div>
          {/each}
        </div>
      </div>
    {/if}
  {/if}
</div>