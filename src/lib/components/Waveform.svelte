<script lang="ts">
  import type { HotCue } from "$lib/types";

  export let waveformData: number[] = [];
  export let duration: number = 0;
  export let hotCues: HotCue[] = [];
  export let playhead: number = 0;
  export let onSeek: (ratio: number) => void = () => {};

  const W = 900;
  const H = 80;

  $: bars = waveformData.length > 0
    ? waveformData
    : Array.from({ length: 200 }, (_, i) =>
        0.3 + 0.5 * Math.abs(Math.sin(i * 0.18) * Math.cos(i * 0.07))
      );

  $: barWidth = W / bars.length;

  function cueX(pos: number) {
    return duration > 0 ? (pos / duration) * W : 0;
  }

  function handleClick(e: MouseEvent) {
    const rect = (e.currentTarget as SVGElement).getBoundingClientRect();
    onSeek((e.clientX - rect.left) / rect.width);
  }
</script>

<svg
  viewBox="0 0 {W} {H}"
  preserveAspectRatio="none"
  class="w-full h-20 block cursor-pointer rounded"
  on:click={handleClick}
  role="slider"
  aria-label="Waveform"
  tabindex="0"
>
  <rect width={W} height={H} fill="#181c24" rx="4" />

  {#each bars as amp, i}
    {@const bh = Math.max(2, amp * (H - 4))}
    {@const by = (H - bh) / 2}
    {@const bx = i * barWidth + barWidth * 0.15}
    {@const bw = barWidth * 0.7}
    <rect x={bx} y={by} width={bw} height={bh} fill="#1db97a" opacity={bx / W < playhead ? 0.9 : 0.35} rx="1" />
  {/each}

  {#each hotCues as cue}
    {@const cx = cueX(cue.position_secs)}
    <rect x={cx - 1} y={0} width={2} height={H} fill={cue.color} opacity="0.8" />
    <rect x={cx - 1} y={0} width={14} height={14} fill={cue.color} rx="2" />
    <text x={cx + 6} y={10} font-size="8" fill="white" text-anchor="middle" dominant-baseline="middle" font-family="monospace" font-weight="600">{cue.label.slice(0, 2)}</text>
  {/each}

  <line x1={playhead * W} y1={0} x2={playhead * W} y2={H} stroke="#e24b4a" stroke-width="1.5" />
  <polygon points="{playhead * W - 4},{0} {playhead * W + 4},{0} {playhead * W},{7}" fill="#e24b4a" />
</svg>