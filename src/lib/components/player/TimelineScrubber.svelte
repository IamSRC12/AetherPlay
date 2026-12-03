<script lang="ts">
  import { formatTimecode, playerState } from '$lib/stores/playerState.svelte';
  import { bridge, isTauriRuntime } from '$lib/stores/tauriBridge';
  import type { ThumbnailResult } from '$lib/types/player';

  let trackEl: HTMLDivElement | undefined = $state();
  let hoverRatio = $state<number | null>(null);
  let hoverThumbUrl = $state<string | null>(null);
  let dragging = $state(false);
  let scrubRatio = $state(0);
  let lastThumbDebounce = 0;
  let lastSeekAt = 0;

  $effect(() => {
    if (!isTauriRuntime()) return;
    let unlisten: (() => void) | undefined;
    void import('@tauri-apps/api/event').then(async ({ listen }) => {
      unlisten = await listen<ThumbnailResult>('thumbnail:ready', (ev) => {
        if (ev.payload.path === playerState.snapshot.activePath && ev.payload.dataUrl) {
          hoverThumbUrl = ev.payload.dataUrl;
        }
      });
    });
    return () => unlisten?.();
  });

  const duration = $derived(Math.max(0.001, playerState.snapshot.durationSec));
  const progressRatio = $derived(
    dragging
      ? scrubRatio
      : Math.min(1, Math.max(0, playerState.snapshot.positionSec / duration))
  );
  const bufferedRatio = $derived(
    Math.min(1, Math.max(progressRatio, playerState.snapshot.bufferedEndSec / duration))
  );

  const hoverTimeSec = $derived(hoverRatio !== null ? hoverRatio * duration : 0);

  const hoverChapterTitle = $derived.by(() => {
    if (hoverRatio === null || playerState.snapshot.chapters.length === 0) return '';
    const t = hoverTimeSec;
    let active = '';
    for (const ch of playerState.snapshot.chapters) {
      if (ch.timeSec <= t) active = ch.title;
    }
    return active;
  });

  function ratioFromPointer(clientX: number): number {
    if (!trackEl) return 0;
    const rect = trackEl.getBoundingClientRect();
    return Math.min(1, Math.max(0, (clientX - rect.left) / Math.max(1, rect.width)));
  }

  async function requestThumbnailForTime(sec: number) {
    const path = playerState.snapshot.activePath;
    if (!path || !isTauriRuntime()) return;
    const now = performance.now();
    if (now - lastThumbDebounce < 40) return;
    lastThumbDebounce = now;

    const res = await bridge.requestHoverThumbnail(path, sec, duration);
    if (res?.dataUrl) {
      hoverThumbUrl = res.dataUrl;
    }
  }

  function handlePointerMove(e: PointerEvent) {
    const r = ratioFromPointer(e.clientX);
    hoverRatio = r;
    const t = r * duration;
    void requestThumbnailForTime(t);
    if (dragging) {
      scrubRatio = r;
      playerState.snapshot.positionSec = t;
      const now = performance.now();
      if (now - lastSeekAt >= 90) {
        lastSeekAt = now;
        void playerState.seekTo(t);
      }
    }
  }

  function handlePointerDown(e: PointerEvent) {
    e.stopPropagation();
    dragging = true;
    playerState.isScrubbing = true;
    (e.currentTarget as HTMLElement).setPointerCapture(e.pointerId);
    const r = ratioFromPointer(e.clientX);
    hoverRatio = r;
    scrubRatio = r;
    lastSeekAt = performance.now();
    void playerState.seekTo(r * duration);
  }

  function finishDrag(e: PointerEvent) {
    if (!dragging) return;
    dragging = false;
    playerState.isScrubbing = false;
    try {
      (e.currentTarget as HTMLElement).releasePointerCapture(e.pointerId);
    } catch {
      // Ignore if pointer capture already released
    }
    void playerState.seekTo(scrubRatio * duration);
  }

  const tooltipLeftPct = $derived(
    hoverRatio !== null ? Math.min(92, Math.max(8, hoverRatio * 100)) : 50
  );
</script>

<div class="relative w-full py-2">
  <!-- Floating 16:9 Keyframe Thumbnail Preview Card -->
  {#if hoverRatio !== null && playerState.snapshot.durationSec > 0}
    <div
      class="pointer-events-none absolute bottom-8 -translate-x-1/2 z-30 flex flex-col items-center aether-transition"
      style="left: {tooltipLeftPct}%;"
    >
      <div class="overflow-hidden rounded-xl bg-[#09090B]/95 hairline-border-strong shadow-2xl w-[224px]">
        <div class="relative aspect-video w-full bg-zinc-950 flex items-center justify-center">
          {#if hoverThumbUrl}
            <img src={hoverThumbUrl} alt="Preview" class="h-full w-full object-cover" />
          {:else}
            <div class="flex flex-col items-center gap-1 text-zinc-600">
              <svg viewBox="0 0 24 24" class="h-5 w-5" fill="none" stroke="currentColor" stroke-width="1.75">
                <rect x="3" y="5" width="18" height="14" rx="2" />
                <path d="m10 9 5 3-5 3V9z" />
              </svg>
              <span class="text-[10px] font-mono-tabular">Keyframe</span>
            </div>
          {/if}
        </div>
        <div class="px-2.5 py-1.5 text-center bg-[#09090B]/90 border-t border-white/[0.07]">
          <div class="font-mono-tabular text-xs font-semibold text-white">
            {formatTimecode(hoverTimeSec)}
          </div>
          {#if hoverChapterTitle}
            <div class="text-[10px] text-zinc-400 truncate mt-0.5">{hoverChapterTitle}</div>
          {/if}
        </div>
      </div>
    </div>
  {/if}

  <!-- Scrubber Hit Track -->
  <div
    bind:this={trackEl}
    class="group relative flex h-5 w-full cursor-pointer items-center"
    onpointermove={handlePointerMove}
    onpointerdown={handlePointerDown}
    onpointerup={finishDrag}
    onpointercancel={finishDrag}
    onpointerleave={() => {
      if (!dragging) hoverRatio = null;
    }}
    role="slider"
    aria-label="Timeline Scrubber"
    aria-valuemin={0}
    aria-valuemax={Math.round(duration)}
    aria-valuenow={Math.round(playerState.snapshot.positionSec)}
    tabindex="0"
  >
    <div class="relative h-1 group-hover:h-1.5 w-full rounded-full bg-white/15 overflow-visible transition-all duration-150">
      <!-- Buffered range -->
      <div
        class="absolute inset-y-0 left-0 w-full origin-left rounded-full bg-white/25"
        style="transform: scaleX({bufferedRatio});"
      ></div>

      <!-- GPU-accelerated Electric-Indigo Progress Fill -->
      <div
        class="absolute inset-y-0 left-0 w-full origin-left rounded-full bg-[var(--accent)]"
        style="transform: scaleX({progressRatio});"
      ></div>

      <!-- Chapter Ticks (white vertical markers) -->
      {#each playerState.snapshot.chapters as ch (ch.index)}
        {@const pct = (ch.timeSec / duration) * 100}
        {#if pct > 0.5 && pct < 99.5}
          <div
            class="absolute top-1/2 -translate-y-1/2 h-2.5 w-[2px] rounded-full bg-white/85 pointer-events-none"
            style="left: {pct}%;"
            title={ch.title}
          ></div>
        {/if}
      {/each}

      <!-- A-B Loop Markers -->
      {#if playerState.loopA !== null}
        <div
          class="absolute top-1/2 -translate-y-1/2 h-3 w-[2px] bg-emerald-400"
          style="left: {(playerState.loopA / duration) * 100}%;"
        ></div>
      {/if}
      {#if playerState.loopB !== null}
        <div
          class="absolute top-1/2 -translate-y-1/2 h-3 w-[2px] bg-emerald-400"
          style="left: {(playerState.loopB / duration) * 100}%;"
        ></div>
      {/if}

      <!-- Glowing Playhead Dot -->
      <div
        class="absolute top-1/2 -translate-x-1/2 -translate-y-1/2 h-3.5 w-3.5 rounded-full bg-white ring-2 ring-[var(--accent)] scale-75 group-hover:scale-100 aether-transition"
        style="left: {progressRatio * 100}%; box-shadow: 0 0 14px var(--accent-glow);"
      ></div>
    </div>
  </div>
</div>
