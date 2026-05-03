<script lang="ts">
  import type { HotCue } from "$lib/types";
  import { onMount, onDestroy } from "svelte";

  export let waveformData: number[] = [];
  export let beats: number[] = [];
  export let duration: number = 0;
  export let hotCues: HotCue[] = [];
  export let playhead: number = 0;   // 0-1 ratio
  export let zoom: number = 1;        // 1 = full, >1 = zoomed in
  export let scrollRatio: number = 0; // left edge of visible window (0-1)
  export let onSeek: (ratio: number) => void = () => {};

  const C_BG       = "#181c24";
  const C_WAVE_DIM = "#1db97a44";
  const C_WAVE_LIT = "#1db97acc";
  const C_BEAT     = "#1db97a33";
  const C_BAR      = "#1db97a77";
  const C_PLAYHEAD = "#e24b4a";
  const C_TEXT     = "#4e5568";

  let canvas: HTMLCanvasElement;
  let raf: number;
  let dirty = true;

  $: { waveformData; beats; duration; hotCues; playhead; zoom; scrollRatio; dirty = true; }

  function draw() {
    if (!canvas) { raf = requestAnimationFrame(draw); return; }
    if (!dirty)  { raf = requestAnimationFrame(draw); return; }
    dirty = false;

    const ctx = canvas.getContext("2d")!;
    const W = canvas.clientWidth;
    const H = canvas.clientHeight;
    canvas.width  = W * devicePixelRatio;
    canvas.height = H * devicePixelRatio;
    ctx.scale(devicePixelRatio, devicePixelRatio);

    ctx.fillStyle = C_BG;
    ctx.fillRect(0, 0, W, H);

    if (waveformData.length === 0) {
      ctx.fillStyle = C_TEXT;
      ctx.font = "11px sans-serif";
      ctx.textAlign = "center";
      ctx.fillText("No waveform — click Analyse", W / 2, H / 2);
      raf = requestAnimationFrame(draw);
      return;
    }

    const windowSize = 1 / zoom;
    const visStart   = scrollRatio;
    const visEnd     = scrollRatio + windowSize;
    const toX = (r: number) => ((r - visStart) / windowSize) * W;

    // Beat grid
    if (beats.length > 1 && duration > 0) {
      beats.forEach((b, i) => {
        const r = b / duration;
        if (r < visStart || r > visEnd) return;
        const x = toX(r);
        const isBar = i % 4 === 0;
        ctx.strokeStyle = isBar ? C_BAR : C_BEAT;
        ctx.lineWidth   = isBar ? 1 : 0.5;
        ctx.beginPath(); ctx.moveTo(x, 0); ctx.lineTo(x, H); ctx.stroke();
        if (isBar) {
          ctx.fillStyle = C_TEXT;
          ctx.font = "9px monospace";
          ctx.textAlign = "center";
          ctx.fillText(String(i + 1), x, H - 3);
        }
      });
    }

    // Waveform
    const n = waveformData.length;
    const barW = W / (n * windowSize);
    for (let i = 0; i < n; i++) {
      const r = i / n;
      if (r < visStart - 1/n || r > visEnd + 1/n) continue;
      const x = toX(r);
      if (x < -barW || x > W + barW) continue;
      const amp = waveformData[i];
      const bh  = Math.max(1, amp * (H - 20));
      const by  = (H - bh) / 2;
      ctx.fillStyle = r < playhead ? C_WAVE_LIT : C_WAVE_DIM;
      ctx.fillRect(x, by, Math.max(1, barW - 0.5), bh);
    }

    // Hot cues
    hotCues.forEach(cue => {
      if (!duration) return;
      const r = cue.position_secs / duration;
      if (r < visStart || r > visEnd) return;
      const x = toX(r);
      ctx.strokeStyle = cue.color;
      ctx.lineWidth = 1.5;
      ctx.beginPath(); ctx.moveTo(x, 0); ctx.lineTo(x, H); ctx.stroke();
      ctx.fillStyle = cue.color;
      const label = cue.label.slice(0, 4);
      const lw = ctx.measureText(label).width + 8;
      ctx.beginPath();
      if (ctx.roundRect) ctx.roundRect(x, 0, lw, 14, 3);
      else ctx.rect(x, 0, lw, 14);
      ctx.fill();
      ctx.fillStyle = "#111318";
      ctx.font = "bold 8px monospace";
      ctx.textAlign = "left";
      ctx.fillText(label, x + 3, 10);
    });

    // Playhead
    const px = toX(playhead);
    ctx.strokeStyle = C_PLAYHEAD;
    ctx.lineWidth = 1.5;
    ctx.beginPath(); ctx.moveTo(px, 0); ctx.lineTo(px, H); ctx.stroke();
    ctx.fillStyle = C_PLAYHEAD;
    ctx.beginPath();
    ctx.moveTo(px - 4, 0); ctx.lineTo(px + 4, 0); ctx.lineTo(px, 7);
    ctx.fill();

    raf = requestAnimationFrame(draw);
  }

  function handleClick(e: MouseEvent) {
    if (!canvas) return;
    const rect = canvas.getBoundingClientRect();
    const clickX = (e.clientX - rect.left) / rect.width;
    const windowSize = 1 / zoom;
    onSeek(Math.max(0, Math.min(1, scrollRatio + clickX * windowSize)));
  }

  onMount(() => { raf = requestAnimationFrame(draw); });
  onDestroy(() => { cancelAnimationFrame(raf); });
</script>

<canvas
  bind:this={canvas}
  class="w-full h-24 block cursor-pointer rounded bg-bg-2"
  on:click={handleClick}
></canvas>
