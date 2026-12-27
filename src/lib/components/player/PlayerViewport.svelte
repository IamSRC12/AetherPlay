<script lang="ts">
  import AudioPlayerStudio from '$lib/components/player/AudioPlayerStudio.svelte';
  import QuickSettingsPopover from '$lib/components/player/QuickSettingsPopover.svelte';
  import TimelineScrubber from '$lib/components/player/TimelineScrubber.svelte';
  import { formatTimecode, playerState } from '$lib/stores/playerState.svelte';
  import { bridge, cloneConfig, isTauriRuntime } from '$lib/stores/tauriBridge';

  let videoEl: HTMLVideoElement | undefined = $state();
  let volumeExpanded = $state(false);
  let clickTimer: number | null = null;

  $effect(() => {
    playerState.attachHtmlVideo(videoEl ?? null);
  });

  const seekStep = $derived(playerState.config.playback.defaultSeekStepSec);
  const subTracks = $derived(playerState.snapshot.tracks.filter((t) => t.trackType === 'sub'));
  const ccActive = $derived(subTracks.some((t) => t.selected));

  function handleVideoClick() {
    if (playerState.screenLocked) return;
    if (playerState.quickPopoverOpen) {
      playerState.quickPopoverOpen = false;
      return;
    }
    if (playerState.castPopoverOpen) {
      playerState.castPopoverOpen = false;
      return;
    }
    if (clickTimer !== null) window.clearTimeout(clickTimer);
    clickTimer = window.setTimeout(() => {
      clickTimer = null;
      void playerState.togglePause();
    }, 180);
  }

  function handleVideoDblClick() {
    if (clickTimer !== null) {
      window.clearTimeout(clickTimer);
      clickTimer = null;
    }
    if (playerState.screenLocked) return;
    if (playerState.config.shortcuts.doubleClickAction === 'fullscreen') {
      void playerState.toggleFullscreen();
    } else {
      void playerState.togglePause();
    }
  }

  function handleWheel(e: WheelEvent) {
    if (playerState.screenLocked) return;
    e.preventDefault();
    const dir = e.deltaY < 0 ? 1 : -1;
    if (playerState.config.shortcuts.mouseWheelAction === 'volume') {
      void playerState.setVolume(playerState.snapshot.volumePct + dir * 5);
    } else {
      void playerState.seekBy(dir * seekStep);
    }
  }

  async function toggleCc() {
    await playerState.toggleSubtitles();
  }

  function cycleAspect() {
    const order: ('fit' | 'fill' | '16:9' | '21:9' | '4:3')[] = ['fit', 'fill', '16:9', '21:9', '4:3'];
    const idx = order.indexOf(playerState.config.videoGpu.aspectRatio);
    const next = cloneConfig(playerState.config);
    next.videoGpu.aspectRatio = order[(idx + 1) % order.length];
    playerState.theaterMode = next.videoGpu.aspectRatio === 'fill';
    void playerState.saveConfig(next);
    playerState.showToast(`Aspect: ${next.videoGpu.aspectRatio.toUpperCase()}`);
  }
</script>

<div
  class="relative h-full w-full overflow-hidden {playerState.isAudioMode ? 'bg-[#09090B]' : isTauriRuntime() ? 'bg-transparent' : 'bg-black'}"
  onmousemove={() => !playerState.screenLocked && playerState.wakeOsd()}
  onwheel={handleWheel}
  role="region"
  aria-label="Media Player Viewport"
>
  <!-- Browser Preview Video/Audio Element (In Tauri v2, libmpv renders directly to synchronized backdrop HWND) -->
  {#if !isTauriRuntime()}
    <video
      bind:this={videoEl}
      class="{playerState.isAudioMode ? 'hidden' : 'h-full w-full'} {playerState.config.videoGpu.aspectRatio === 'fill' ? 'object-cover' : 'object-contain'}"
      style="filter: brightness({1 + playerState.config.videoGpu.brightness / 100}) contrast({1 + playerState.config.videoGpu.contrast / 100}) saturate({1 + playerState.config.videoGpu.saturation / 100}) hue-rotate({playerState.config.videoGpu.hue * 1.8}deg);"
      ontimeupdate={() => {
        if (!videoEl) return;
        playerState.snapshot.positionSec = videoEl.currentTime;
        if (
          !playerState.isScrubbing &&
          playerState.loopA !== null &&
          playerState.loopB !== null &&
          videoEl.currentTime >= playerState.loopB
        ) {
          videoEl.currentTime = playerState.loopA;
          playerState.snapshot.positionSec = playerState.loopA;
        }
      }}
      ondurationchange={() => {
        if (videoEl && Number.isFinite(videoEl.duration)) {
          playerState.snapshot.durationSec = videoEl.duration;
        }
      }}
      onended={() => {
        playerState.snapshot.paused = true;
      }}
    >
      <track kind="captions" />
    </video>
  {/if}

  {#if playerState.isAudioMode}
    <AudioPlayerStudio />
  {:else}
    <!-- Adaptive Ambient Cinema Glow (2 Hz corner averages) -->
    {#if playerState.config.appearance.ambientGlow}
      <div
        class="pointer-events-none absolute inset-0 aether-transition"
        style="background:
          radial-gradient(circle at 0% 0%, {playerState.ambientGlow.topLeft}, transparent 42%),
          radial-gradient(circle at 100% 0%, {playerState.ambientGlow.topRight}, transparent 42%),
          radial-gradient(circle at 0% 100%, {playerState.ambientGlow.bottomLeft}, transparent 42%),
          radial-gradient(circle at 100% 100%, {playerState.ambientGlow.bottomRight}, transparent 42%);"
      ></div>
    {/if}

    {#if isTauriRuntime() && !playerState.snapshot.mpvAvailable}
      <!-- Diagnostic notice only when libmpv-2.dll is missing from binary folder -->
      <div class="pointer-events-none absolute inset-0 flex items-center justify-center">
        <div class="rounded-2xl bg-[#09090B]/90 hairline-border-strong px-6 py-4 text-center max-w-md">
          <div class="text-xs font-semibold text-amber-300">libmpv-2.dll Not Loaded</div>
          <p class="mt-1.5 text-[11px] text-zinc-400">{playerState.snapshot.backendStatus}</p>
        </div>
      </div>
    {/if}

  <!-- Click / Double-Click Interactive Hit Surface -->
  <div
    class="absolute inset-0 z-10"
    onclick={handleVideoClick}
    ondblclick={handleVideoDblClick}
    role="presentation"
  ></div>

  <!-- Screen Lock Unlock Pill -->
  {#if playerState.screenLocked}
    <button
      class="absolute top-5 right-5 z-40 rounded-full bg-[#111116]/90 aether-blur hairline-border-strong px-3.5 py-1.5 text-xs text-zinc-200 hover:text-white"
      onclick={() => {
        playerState.screenLocked = false;
        playerState.wakeOsd();
      }}
    >
      Screen Locked • Click to Unlock
    </button>
  {/if}

  <!-- Top Gradient Bar -->
  <header
    data-tauri-drag-region
    class="absolute inset-x-0 top-0 z-20 flex items-start justify-between {playerState.isPip ? 'px-3 pt-2.5 pb-6' : 'px-5 pt-4 pb-12'} bg-gradient-to-b from-black/85 via-black/40 to-transparent aether-transition {playerState.osdVisible && !playerState.screenLocked
      ? 'opacity-100 translate-y-0'
      : 'opacity-0 -translate-y-2 pointer-events-none'}"
  >
    <div data-tauri-drag-region class="flex items-center gap-2.5 min-w-0">
      <button
        class="flex {playerState.isPip ? 'h-7 w-7' : 'h-8 w-8'} shrink-0 items-center justify-center rounded-full bg-white/[0.08] hover:bg-white/[0.15] hairline-border text-zinc-100 {playerState.blurBudgetSlots.allowTopBarBlur ? 'aether-blur' : ''}"
        title="Back to Homescreen (Esc)"
        onclick={(e) => {
          e.stopPropagation();
          void playerState.goHome();
        }}
      >
        <svg viewBox="0 0 24 24" class="h-4 w-4" fill="none" stroke="currentColor" stroke-width="1.75">
          <path d="M15 18l-6-6 6-6" />
        </svg>
      </button>

      <div data-tauri-drag-region class="min-w-0">
        <h1 class="{playerState.isPip ? 'text-xs' : 'text-sm'} font-semibold tracking-tight text-white truncate">
          {playerState.snapshot.title || 'Untitled Media'}
        </h1>
        {#if !playerState.isPip}
          <p class="text-[11px] text-zinc-400 truncate">
            {playerState.snapshot.folder || 'Local Playback'}
          </p>
        {/if}
      </div>
    </div>

    <!-- Top-Right Frosted Pills & Native Window Controls -->
    <div class="flex items-center gap-1.5 shrink-0">
      {#if !playerState.isPip}
        <button
          class="inline-flex items-center gap-1.5 rounded-full bg-white/[0.08] hover:bg-white/[0.15] hairline-border px-3 py-1.5 text-xs text-zinc-100 {playerState.blurBudgetSlots.allowTopBarBlur ? 'aether-blur' : ''}"
          onclick={async (e) => {
            e.stopPropagation();
            playerState.castPopoverOpen = !playerState.castPopoverOpen;
            playerState.quickPopoverOpen = false;
            if (playerState.castPopoverOpen) await playerState.refreshDlna();
          }}
        >
          <svg viewBox="0 0 24 24" class="h-3.5 w-3.5" fill="none" stroke="currentColor" stroke-width="1.75">
            <path d="M2 16.1A5 5 0 0 1 5.9 20M2 12.05A9 9 0 0 1 9.95 20M2 8V6a2 2 0 0 1 2-2h16a2 2 0 0 1 2 2v12a2 2 0 0 1-2 2h-6" />
            <line x1="2" y1="20" x2="2.01" y2="20" />
          </svg>
          <span>Cast</span>
        </button>

        <button
          class="inline-flex items-center gap-1.5 rounded-full bg-white/[0.08] hover:bg-white/[0.15] hairline-border px-3 py-1.5 text-xs text-zinc-100 {playerState.blurBudgetSlots.allowTopBarBlur ? 'aether-blur' : ''}"
          onclick={(e) => {
            e.stopPropagation();
            void playerState.takeSnapshot();
          }}
          title="Clean Frame Snapshot (S)"
        >
          <svg viewBox="0 0 24 24" class="h-3.5 w-3.5" fill="none" stroke="currentColor" stroke-width="1.75">
            <path d="M23 19a2 2 0 0 1-2 2H3a2 2 0 0 1-2-2V8a2 2 0 0 1 2-2h4l2-3h6l2 3h4a2 2 0 0 1 2 2z" />
            <circle cx="12" cy="13" r="4" />
          </svg>
          <span>Snapshot</span>
        </button>
      {:else}
        <button
          class="flex h-7 w-7 items-center justify-center rounded-lg bg-white/[0.1] hover:bg-white/[0.2] text-zinc-100"
          onclick={(e) => {
            e.stopPropagation();
            void playerState.togglePip();
          }}
          title="Expand to Full Window"
        >
          <svg viewBox="0 0 24 24" class="h-3.5 w-3.5" fill="none" stroke="currentColor" stroke-width="1.75">
            <path d="M15 3h6v6M9 21H3v-6M21 3l-7 7M3 21l7-7" />
          </svg>
        </button>
      {/if}

      <!-- Window Minimize / Maximize / Close Buttons -->
      <div class="ml-1 flex items-center gap-1 pl-1.5 border-l border-white/[0.12]">
        <button
          class="h-7 w-7 rounded-lg flex items-center justify-center bg-white/[0.06] text-zinc-300 hover:text-white hover:bg-white/[0.14]"
          onclick={(e) => {
            e.stopPropagation();
            void bridge.minimizeWindow();
          }}
          title="Minimize"
        >
          <svg viewBox="0 0 24 24" class="h-3.5 w-3.5" stroke="currentColor" stroke-width="1.75" fill="none">
            <path d="M5 12h14" />
          </svg>
        </button>
        {#if !playerState.isPip}
          <button
            class="h-7 w-7 rounded-lg flex items-center justify-center bg-white/[0.06] text-zinc-300 hover:text-white hover:bg-white/[0.14]"
            onclick={(e) => {
              e.stopPropagation();
              void bridge.toggleMaximizeWindow();
            }}
            title="Maximize / Restore"
          >
            <svg viewBox="0 0 24 24" class="h-3 w-3" stroke="currentColor" stroke-width="1.75" fill="none">
              <rect x="4" y="4" width="16" height="16" rx="2" />
            </svg>
          </button>
        {/if}
        <button
          class="h-7 w-7 rounded-lg flex items-center justify-center bg-white/[0.06] text-zinc-300 hover:text-rose-400 hover:bg-rose-500/20"
          onclick={(e) => {
            e.stopPropagation();
            void bridge.closeWindow();
          }}
          title="Close"
        >
          <svg viewBox="0 0 24 24" class="h-3.5 w-3.5" stroke="currentColor" stroke-width="1.75" fill="none">
            <path d="M6 6l12 12M18 6L6 18" />
          </svg>
        </button>
      </div>
    </div>
  </header>

  <!-- Cast / DLNA Receiver Popover -->
  {#if playerState.castPopoverOpen}
    <div
      class="absolute top-16 right-6 z-40 w-72 rounded-2xl bg-[#111116]/95 aether-blur hairline-border-strong p-3.5 shadow-2xl"
      onclick={(e) => e.stopPropagation()}
      onkeydown={(e) => e.key === 'Escape' && (playerState.castPopoverOpen = false)}
      role="dialog"
      tabindex="-1"
    >
      <div class="flex items-center justify-between pb-2 border-b border-white/[0.07]">
        <span class="text-xs font-semibold text-zinc-100">DLNA / Local Receivers</span>
        <button
          class="text-[11px] text-indigo-400 hover:text-indigo-300"
          onclick={() => playerState.refreshDlna()}
        >
          Rescan
        </button>
      </div>
      <div class="mt-2.5 space-y-1.5 max-h-48 overflow-y-auto aether-scroll">
        {#if playerState.dlnaDevices.length === 0}
          <div class="text-[11px] text-zinc-400 py-3 text-center">
            No active DLNA MediaRenderers responded on LAN.
          </div>
        {:else}
          {#each playerState.dlnaDevices as dev}
            <button
              class="w-full text-left rounded-xl bg-white/[0.04] hover:bg-white/[0.09] hairline-border px-3 py-2 text-xs text-zinc-200"
              onclick={() => {
                playerState.showToast(`Targeting ${dev.friendlyName}`);
                playerState.castPopoverOpen = false;
              }}
            >
              <div class="font-medium truncate">{dev.friendlyName}</div>
              <div class="font-mono-tabular text-[10px] text-zinc-500 truncate">{dev.location}</div>
            </button>
          {/each}
        {/if}
      </div>
    </div>
  {/if}

  <!-- Geek Telemetry HUD (Tab) -->
  {#if playerState.geekHudVisible}
    {@const tel = playerState.snapshot.telemetry}
    <div class="pointer-events-none absolute top-16 left-6 z-30 w-80 rounded-xl bg-[#09090B]/88 hairline-border-strong p-3.5 font-mono-tabular text-[11px] text-zinc-200">
      <div class="text-indigo-400 font-semibold mb-2">AetherPlay Geek Telemetry</div>
      <div class="grid grid-cols-2 gap-y-1 text-zinc-400">
        <span>Decoder:</span><span class="text-zinc-100">{tel.hwdecCurrent || playerState.config.videoGpu.hwDecoder}</span>
        <span>Video Codec:</span><span class="text-zinc-100">{tel.videoCodec || '—'}</span>
        <span>Audio Codec:</span><span class="text-zinc-100">{tel.audioCodec || '—'}</span>
        <span>Resolution:</span><span class="text-zinc-100">{tel.width}x{tel.height} ({tel.pixelFormat || 'nv12'})</span>
        <span>Frame Rate:</span><span class="text-zinc-100">{tel.estimatedFps.toFixed(2)} / {tel.fps.toFixed(2)} fps</span>
        <span>Dropped:</span><span class="text-zinc-100">{tel.droppedFrames} frames</span>
        <span>Bitrate:</span><span class="text-zinc-100">{Math.round(tel.videoBitrateKbps)} kbps</span>
        <span>DSP Boost:</span><span class="text-zinc-100">{Math.round(playerState.snapshot.volumePct)}% {playerState.config.audioEq.eqEnabled ? '+ 5-Band EQ' : ''}</span>
      </div>
    </div>
  {/if}

  <!-- Center OSD Toast -->
  {#if playerState.toastMessage}
    <div class="pointer-events-none absolute top-1/2 left-1/2 -translate-x-1/2 -translate-y-1/2 z-30 rounded-xl bg-black/75 hairline-border-strong px-4 py-2 text-xs font-medium text-white aether-transition">
      {playerState.toastMessage}
    </div>
  {/if}

  <!-- Floating Bottom Control Dock -->
  <footer
    class="absolute {playerState.isPip ? 'inset-x-2.5 bottom-2.5 rounded-xl px-3 pt-1.5 pb-2' : 'inset-x-4 bottom-4 rounded-2xl px-4 pt-2 pb-3'} z-20 mx-auto max-w-6xl bg-[#09090B]/85 hairline-border-strong shadow-2xl aether-transition {playerState.blurBudgetSlots.allowDockBlur
      ? 'aether-blur'
      : ''} {playerState.osdVisible && !playerState.screenLocked
      ? 'opacity-100 translate-y-0'
      : 'opacity-0 translate-y-3 pointer-events-none'}"
  >
    <div onclick={(e) => e.stopPropagation()} role="presentation">
    <!-- Timeline Scrubber -->
    <TimelineScrubber />

    <!-- Controls Row -->
    <div class="mt-1 flex items-center justify-between gap-2">
      <!-- Left Controls -->
      <div class="flex items-center gap-1.5">
        <button
          class="flex {playerState.isPip ? 'h-7 w-7 rounded-lg' : 'h-9 w-9 rounded-xl'} items-center justify-center bg-white/[0.08] hover:bg-white/[0.15] text-white aether-transition"
          onclick={(e) => {
            (e.currentTarget as HTMLElement).blur();
            void playerState.togglePause();
          }}
          title="Play / Pause (Space)"
        >
          {#if playerState.snapshot.paused}
            <svg viewBox="0 0 24 24" class="h-4 w-4" fill="currentColor">
              <path d="M8 5v14l11-7z" />
            </svg>
          {:else}
            <svg viewBox="0 0 24 24" class="h-4 w-4" fill="currentColor">
              <rect x="6" y="5" width="4" height="14" rx="1" />
              <rect x="14" y="5" width="4" height="14" rx="1" />
            </svg>
          {/if}
        </button>

        <button
          class="flex {playerState.isPip ? 'h-7 w-7 text-[10px]' : 'h-8 w-8 text-[11px]'} items-center justify-center rounded-full bg-white/[0.05] hover:bg-white/[0.12] font-mono-tabular text-zinc-200"
          onclick={() => playerState.seekBy(-seekStep)}
          title="Back {seekStep}s"
        >
          -{seekStep}
        </button>
        <button
          class="flex {playerState.isPip ? 'h-7 w-7 text-[10px]' : 'h-8 w-8 text-[11px]'} items-center justify-center rounded-full bg-white/[0.05] hover:bg-white/[0.12] font-mono-tabular text-zinc-200"
          onclick={() => playerState.seekBy(seekStep)}
          title="Forward {seekStep}s"
        >
          +{seekStep}
        </button>

        {#if !playerState.isPip}
          <!-- Volume + 0-200% Smooth Indigo Slider with 100% Detent -->
          <div
            class="flex items-center gap-2 pl-1"
            onmouseenter={() => (volumeExpanded = true)}
            onmouseleave={() => (volumeExpanded = false)}
            role="group"
            aria-label="Volume Control"
          >
            <button
              class="flex h-8 w-8 items-center justify-center rounded-lg text-zinc-300 hover:text-white hover:bg-white/[0.07]"
              onclick={() => playerState.toggleMute()}
              title="Mute (M)"
            >
              {#if playerState.snapshot.muted || playerState.snapshot.volumePct === 0}
                <svg viewBox="0 0 24 24" class="h-4 w-4" fill="none" stroke="currentColor" stroke-width="1.75">
                  <path d="M11 5L6 9H2v6h4l5 4V5zM23 9l-6 6M17 9l6 6" />
                </svg>
              {:else}
                <svg viewBox="0 0 24 24" class="h-4 w-4" fill="none" stroke="currentColor" stroke-width="1.75">
                  <path d="M11 5L6 9H2v6h4l5 4V5z" />
                  <path d="M15.54 8.46a5 5 0 0 1 0 7.07" />
                </svg>
              {/if}
            </button>

            <div class="relative flex items-center {volumeExpanded ? 'w-28' : 'w-20'} transition-all duration-150">
              {#if playerState.config.audioEq.maxVolumeBoostPct > 100}
                <div
                  class="pointer-events-none absolute top-1/2 -translate-y-1/2 h-2.5 w-[2px] bg-white/50"
                  style="left: {(100 / playerState.config.audioEq.maxVolumeBoostPct) * 100}%;"
                ></div>
              {/if}
              <input
                type="range"
                min="0"
                max={playerState.config.audioEq.maxVolumeBoostPct}
                step="1"
                value={playerState.snapshot.volumePct}
                onpointerdown={() => (playerState.isAdjustingVolume = true)}
                onpointerup={() => (playerState.isAdjustingVolume = false)}
                onpointercancel={() => (playerState.isAdjustingVolume = false)}
                oninput={(e) => playerState.setVolume(Number((e.currentTarget as HTMLInputElement).value))}
                class="aether-range w-full"
              />
            </div>

            <span class="font-mono-tabular text-[11px] text-zinc-400 w-9">
              {Math.round(playerState.snapshot.volumePct)}%
            </span>
          </div>
        {/if}

        <!-- Monospace Timecode -->
        <div class="ml-1 font-mono-tabular {playerState.isPip ? 'text-[11px]' : 'text-xs'} text-zinc-200">
          {formatTimecode(playerState.snapshot.positionSec)}
          <span class="text-zinc-500">/ {formatTimecode(playerState.snapshot.durationSec)}</span>
        </div>
      </div>

      <!-- Right Controls -->
      <div class="flex items-center gap-1.5">
        {#if !playerState.isPip}
          <button
            class="rounded-lg px-2 py-1 text-[11px] font-mono-tabular hairline-border {ccActive
              ? 'bg-indigo-500/20 text-indigo-300 border-indigo-500/40'
              : 'bg-white/[0.04] text-zinc-400 hover:text-zinc-100'}"
            onclick={toggleCc}
            title="Toggle Subtitles"
          >
            CC
          </button>

          <button
            class="rounded-lg px-2 py-1 text-[11px] font-mono-tabular bg-white/[0.04] hover:bg-white/[0.1] hairline-border text-zinc-200"
            onclick={() => {
              const next = playerState.snapshot.speed >= 2.0 ? 1.0 : playerState.snapshot.speed + 0.25;
              void playerState.setSpeed(next);
            }}
            title="Playback Speed"
          >
            {playerState.snapshot.speed.toFixed(1)}x
          </button>

          <button
            class="flex h-8 w-8 items-center justify-center rounded-lg text-zinc-300 hover:text-white hover:bg-white/[0.08] {playerState.quickPopoverOpen ? 'bg-white/[0.12] text-white' : ''}"
            onclick={() => {
              playerState.quickPopoverOpen = !playerState.quickPopoverOpen;
              playerState.castPopoverOpen = false;
              playerState.wakeOsd();
            }}
            title="Quick Settings"
          >
            <svg viewBox="0 0 24 24" class="h-4 w-4" fill="none" stroke="currentColor" stroke-width="1.75">
              <circle cx="12" cy="12" r="3" />
              <path d="M19.4 15a1.65 1.65 0 0 0 .33 1.82l.06.06a2 2 0 1 1-2.83 2.83l-.06-.06a1.65 1.65 0 0 0-1.82-.33 1.65 1.65 0 0 0-1 1.51V21a2 2 0 1 1-4 0v-.09A1.65 1.65 0 0 0 9 19.4a1.65 1.65 0 0 0-1.82.33l-.06.06a2 2 0 1 1-2.83-2.83l.06-.06a1.65 1.65 0 0 0 .33-1.82 1.65 1.65 0 0 0-1.51-1H3a2 2 0 1 1 0-4h.09A1.65 1.65 0 0 0 4.6 9a1.65 1.65 0 0 0-.33-1.82l-.06-.06a2 2 0 1 1 2.83-2.83l.06.06a1.65 1.65 0 0 0 1.82.33H9a1.65 1.65 0 0 0 1-1.51V3a2 2 0 1 1 4 0v.09a1.65 1.65 0 0 0 1 1.51 1.65 1.65 0 0 0 1.82-.33l.06-.06a2 2 0 1 1 2.83 2.83l-.06.06a1.65 1.65 0 0 0-.33 1.82V9c.26.604.852.997 1.51 1H21a2 2 0 1 1 0 4h-.09a1.65 1.65 0 0 0-1.51 1Z" />
            </svg>
          </button>

          <button
            class="flex h-8 w-8 items-center justify-center rounded-lg text-zinc-300 hover:text-white hover:bg-white/[0.08]"
            onclick={cycleAspect}
            title="Aspect / Theater (A)"
          >
            <svg viewBox="0 0 24 24" class="h-4 w-4" fill="none" stroke="currentColor" stroke-width="1.75">
              <rect x="3" y="6" width="18" height="12" rx="2" />
            </svg>
          </button>
        {:else}
          <button
            class="flex h-7 w-7 items-center justify-center rounded-lg text-zinc-300 hover:text-white hover:bg-white/[0.08]"
            onclick={() => playerState.toggleMute()}
            title="Mute (M)"
          >
            {#if playerState.snapshot.muted || playerState.snapshot.volumePct === 0}
              <svg viewBox="0 0 24 24" class="h-3.5 w-3.5" fill="none" stroke="currentColor" stroke-width="1.75">
                <path d="M11 5L6 9H2v6h4l5 4V5zM23 9l-6 6M17 9l6 6" />
              </svg>
            {:else}
              <svg viewBox="0 0 24 24" class="h-3.5 w-3.5" fill="none" stroke="currentColor" stroke-width="1.75">
                <path d="M11 5L6 9H2v6h4l5 4V5z" />
                <path d="M15.54 8.46a5 5 0 0 1 0 7.07" />
              </svg>
            {/if}
          </button>
        {/if}

        <button
          class="flex {playerState.isPip ? 'h-7 w-7 bg-[var(--accent)]/25 text-indigo-200' : 'h-8 w-8 text-zinc-300 hover:text-white hover:bg-white/[0.08]'} items-center justify-center rounded-lg"
          onclick={() => playerState.togglePip()}
          title={playerState.isPip ? 'Restore Full Window' : 'Mini Player (Always on Top)'}
        >
          <svg viewBox="0 0 24 24" class="h-4 w-4" fill="none" stroke="currentColor" stroke-width="1.75">
            <rect x="3" y="4" width="18" height="14" rx="2" />
            <rect x="12" y="11" width="7" height="5" rx="1" fill="currentColor" />
          </svg>
        </button>

        <button
          class="flex {playerState.isPip ? 'h-7 w-7' : 'h-8 w-8'} items-center justify-center rounded-lg text-zinc-300 hover:text-white hover:bg-white/[0.08]"
          onclick={() => playerState.toggleFullscreen()}
          title="Fullscreen (F)"
        >
          <svg viewBox="0 0 24 24" class="h-4 w-4" fill="none" stroke="currentColor" stroke-width="1.75">
            <path d="M8 3H5a2 2 0 0 0-2 2v3m18 0V5a2 2 0 0 0-2-2h-3m0 18h3a2 2 0 0 0 2-2v-3M3 16v3a2 2 0 0 0 2 2h3" />
          </svg>
        </button>
      </div>
    </div>
    </div>
  </footer>

  <!-- Anchored Quick Settings Popover -->
  {#if playerState.quickPopoverOpen}
    <QuickSettingsPopover
      onClose={() => (playerState.quickPopoverOpen = false)}
      onOpenAllSettings={() => (playerState.settingsOpen = true)}
    />
  {/if}
  {/if}
</div>
