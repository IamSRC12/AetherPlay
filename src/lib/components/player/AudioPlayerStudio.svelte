<script lang="ts">
  import TimelineScrubber from '$lib/components/player/TimelineScrubber.svelte';
  import { formatTimecode, playerState } from '$lib/stores/playerState.svelte';
  import { bridge, EQ_PRESETS } from '$lib/stores/tauriBridge';

  let canvasEl: HTMLCanvasElement | undefined = $state();
  let volumeExpanded = $state(false);

  const presetNames = Object.keys(EQ_PRESETS);

  const audioFormatLabel = $derived.by(() => {
    const parts: string[] = [];
    const codec = playerState.snapshot.telemetry.audioCodec;
    if (codec) parts.push(codec.toUpperCase());
    if (playerState.snapshot.sampleRateHz > 0) {
      parts.push(`${(playerState.snapshot.sampleRateHz / 1000).toFixed(1)} kHz`);
    }
    if (playerState.snapshot.channels > 0) {
      parts.push(
        playerState.snapshot.channels === 2
          ? 'Stereo'
          : playerState.snapshot.channels === 1
            ? 'Mono'
            : `${playerState.snapshot.channels}ch`
      );
    }
    if (playerState.snapshot.telemetry.audioBitrateKbps > 0) {
      parts.push(`${Math.round(playerState.snapshot.telemetry.audioBitrateKbps)} kbps`);
    }
    return parts.join(' • ') || 'Studio Audio';
  });

  // Smooth 60fps canvas spectrum bars driven by playback state, speed, volume & active 5-band EQ curve
  $effect(() => {
    const canvas = canvasEl;
    if (!canvas) return;
    const ctx = canvas.getContext('2d');
    if (!ctx) return;

    let rafId = 0;
    const barCount = 40;
    const heights = new Float32Array(barCount);

    const draw = (ts: number) => {
      const w = canvas.width;
      const h = canvas.height;
      ctx.clearRect(0, 0, w, h);

      const paused = playerState.snapshot.paused;
      const muted = playerState.snapshot.muted || playerState.snapshot.volumePct === 0;
      const volScale = muted ? 0.08 : Math.min(1.4, Math.max(0.25, playerState.snapshot.volumePct / 100));
      const speed = playerState.snapshot.speed || 1;
      const bands = playerState.config.audioEq.eqBands;
      const eqActive = playerState.config.audioEq.eqEnabled;
      const accent = playerState.config.appearance.accentColor || '#6366F1';
      const t = (ts / 1000) * speed;

      const gap = 4;
      const barW = Math.max(3, (w - gap * (barCount - 1)) / barCount);

      for (let i = 0; i < barCount; i++) {
        const norm = i / (barCount - 1);
        const bandIdx = Math.min(bands.length - 1, Math.floor(norm * bands.length));
        const eqBoost = eqActive ? 1 + (bands[bandIdx]?.gainDb ?? 0) * 0.05 : 1;

        let target = 0.08;
        if (!paused) {
          const wave1 = Math.sin(t * 4.2 + i * 0.45) * 0.5 + 0.5;
          const wave2 = Math.cos(t * 6.8 - i * 0.72) * 0.5 + 0.5;
          const wave3 = Math.sin(t * 2.5 + i * 1.15) * 0.5 + 0.5;
          const envelope = 1 - Math.abs(norm - 0.38) * 0.55;
          target = (0.14 + (wave1 * 0.42 + wave2 * 0.34 + wave3 * 0.24) * 0.82 * envelope) * volScale * eqBoost;
        }
        target = Math.max(0.06, Math.min(1, target));
        heights[i] += (target - heights[i]) * (paused ? 0.12 : 0.24);

        const bh = Math.max(4, heights[i] * (h - 6));
        const x = i * (barW + gap);
        const y = h - bh;

        const grad = ctx.createLinearGradient(0, y, 0, h);
        grad.addColorStop(0, accent);
        grad.addColorStop(1, 'rgba(255, 255, 255, 0.25)');
        ctx.fillStyle = grad;

        ctx.beginPath();
        ctx.roundRect(x, y, barW, bh, 3);
        ctx.fill();
      }

      rafId = requestAnimationFrame(draw);
    };

    rafId = requestAnimationFrame(draw);
    return () => cancelAnimationFrame(rafId);
  });
</script>

{#if playerState.isPip}
  <!-- Compact Audio Mini Player Mode (420x160) -->
  <div class="relative flex h-full w-full flex-col justify-between bg-[#0B0B10]/95 px-4 py-3 overflow-hidden">
    <div
      class="pointer-events-none absolute inset-0 opacity-50"
      style="background: radial-gradient(circle at 15% 20%, var(--accent-glow), transparent 60%);"
    ></div>

    <!-- Top Drag & Meta Row -->
    <div data-tauri-drag-region class="relative z-10 flex items-center justify-between gap-2.5">
      <div class="flex items-center gap-2.5 min-w-0">
        <div class="h-10 w-10 shrink-0 overflow-hidden rounded-xl bg-white/[0.06] hairline-border flex items-center justify-center">
          {#if playerState.snapshot.coverDataUrl}
            <img src={playerState.snapshot.coverDataUrl} alt="Cover" class="h-full w-full object-cover" />
          {:else}
            <svg viewBox="0 0 24 24" class="h-5 w-5 text-[var(--accent)]" fill="none" stroke="currentColor" stroke-width="1.75">
              <path d="M9 18V5l12-2v13" />
              <circle cx="6" cy="18" r="3" />
              <circle cx="18" cy="16" r="3" />
            </svg>
          {/if}
        </div>
        <div class="min-w-0">
          <div class="text-xs font-semibold text-white truncate">
            {playerState.snapshot.title || 'Audio Track'}
          </div>
          <div class="text-[10px] text-zinc-400 truncate">
            {playerState.snapshot.artist || audioFormatLabel}
          </div>
        </div>
      </div>

      <div class="flex items-center gap-1 shrink-0">
        <button
          class="flex h-7 w-7 items-center justify-center rounded-lg text-zinc-400 hover:text-white hover:bg-white/[0.08]"
          onclick={() => playerState.togglePip()}
          title="Expand to Studio"
        >
          <svg viewBox="0 0 24 24" class="h-3.5 w-3.5" fill="none" stroke="currentColor" stroke-width="1.75">
            <path d="M15 3h6v6M9 21H3v-6M21 3l-7 7M3 21l7-7" />
          </svg>
        </button>
        <button
          class="flex h-7 w-7 items-center justify-center rounded-lg text-zinc-400 hover:text-rose-400 hover:bg-rose-500/10"
          onclick={() => bridge.closeWindow()}
          title="Close"
        >
          <svg viewBox="0 0 24 24" class="h-3.5 w-3.5" fill="none" stroke="currentColor" stroke-width="1.75">
            <path d="M6 6l12 12M18 6L6 18" />
          </svg>
        </button>
      </div>
    </div>

    <div class="relative z-10 -my-1">
      <TimelineScrubber />
    </div>

    <!-- Bottom Compact Controls -->
    <div class="relative z-10 flex items-center justify-between gap-2">
      <div class="flex items-center gap-1.5">
        <button
          class="flex h-7 w-7 items-center justify-center rounded-lg text-zinc-300 hover:text-white hover:bg-white/[0.08]"
          onclick={() => playerState.playPrevTrack()}
          title="Previous Track"
        >
          <svg viewBox="0 0 24 24" class="h-3.5 w-3.5" fill="currentColor">
            <path d="M6 6h2v12H6zm3.5 6 8.5 6V6z" />
          </svg>
        </button>
        <button
          class="flex h-8 w-8 items-center justify-center rounded-xl bg-[var(--accent)] text-white hover:opacity-90"
          onclick={() => playerState.togglePause()}
          title="Play / Pause"
        >
          {#if playerState.snapshot.paused}
            <svg viewBox="0 0 24 24" class="h-4 w-4" fill="currentColor"><path d="M8 5v14l11-7z" /></svg>
          {:else}
            <svg viewBox="0 0 24 24" class="h-4 w-4" fill="currentColor">
              <rect x="6" y="5" width="4" height="14" rx="1" />
              <rect x="14" y="5" width="4" height="14" rx="1" />
            </svg>
          {/if}
        </button>
        <button
          class="flex h-7 w-7 items-center justify-center rounded-lg text-zinc-300 hover:text-white hover:bg-white/[0.08]"
          onclick={() => playerState.playNextTrack()}
          title="Next Track"
        >
          <svg viewBox="0 0 24 24" class="h-3.5 w-3.5" fill="currentColor">
            <path d="M16 6h2v12h-2zM6 18l8.5-6L6 6z" />
          </svg>
        </button>
      </div>

      <span class="font-mono-tabular text-[11px] text-zinc-300">
        {formatTimecode(playerState.snapshot.positionSec)} / {formatTimecode(playerState.snapshot.durationSec)}
      </span>

      <div class="flex items-center gap-1">
        <button
          class="flex h-7 w-7 items-center justify-center rounded-lg text-zinc-300 hover:text-white hover:bg-white/[0.08]"
          onclick={() => playerState.toggleMute()}
          title="Mute"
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
        <button
          class="flex h-7 w-7 items-center justify-center rounded-lg text-zinc-300 hover:text-white hover:bg-white/[0.08]"
          onclick={() => playerState.goHome()}
          title="Back to Home"
        >
          <svg viewBox="0 0 24 24" class="h-3.5 w-3.5" fill="none" stroke="currentColor" stroke-width="1.75">
            <path d="M3 10.5L12 3l9 7.5V21a1 1 0 0 1-1 1h-5v-6h-6v6H4a1 1 0 0 1-1-1z" />
          </svg>
        </button>
      </div>
    </div>
  </div>
{:else}
  <!-- Full Audio Player Studio -->
  <div class="relative flex h-full w-full flex-col overflow-hidden bg-[#09090B]">
    <!-- Atmospheric Studio Glow & Optional Blurred Album Backdrop -->
    {#if playerState.snapshot.coverDataUrl}
      <img
        src={playerState.snapshot.coverDataUrl}
        alt=""
        class="pointer-events-none absolute inset-0 h-full w-full object-cover opacity-20 blur-3xl scale-110"
      />
    {/if}
    <div
      class="pointer-events-none absolute inset-0"
      style="background:
        radial-gradient(ellipse 65% 55% at 50% 35%, var(--accent-glow), transparent 70%),
        linear-gradient(180deg, rgba(9,9,11,0.55) 0%, rgba(9,9,11,0.92) 100%);"
    ></div>

    <!-- Top Chrome with Window Controls -->
    <header
      data-tauri-drag-region
      class="relative z-20 flex h-14 shrink-0 items-center justify-between px-6 border-b border-white/[0.06]"
    >
      <div class="flex items-center gap-3 min-w-0">
        <button
          class="flex h-8 w-8 shrink-0 items-center justify-center rounded-full bg-white/[0.07] hover:bg-white/[0.14] hairline-border text-zinc-100"
          title="Back to Homescreen (Esc)"
          onclick={() => playerState.goHome()}
        >
          <svg viewBox="0 0 24 24" class="h-4 w-4" fill="none" stroke="currentColor" stroke-width="1.75">
            <path d="M15 18l-6-6 6-6" />
          </svg>
        </button>
        <div class="min-w-0">
          <div class="flex items-center gap-2">
            <span class="rounded-md bg-[var(--accent)]/20 border border-[var(--accent)]/40 px-2 py-0.5 text-[10px] font-semibold text-indigo-200">
              AUDIO STUDIO
            </span>
            <span class="font-mono-tabular text-[11px] text-zinc-400 truncate">{audioFormatLabel}</span>
          </div>
        </div>
      </div>

      <div class="flex items-center gap-2 shrink-0">
        <button
          class="rounded-lg bg-white/[0.05] hover:bg-white/[0.1] hairline-border px-3 py-1.5 text-xs text-zinc-200"
          onclick={() => {
            playerState.settingsTab = 'audio';
            playerState.settingsOpen = true;
          }}
        >
          5-Band EQ
        </button>
        <button
          class="rounded-lg bg-white/[0.05] hover:bg-white/[0.1] hairline-border px-3 py-1.5 text-xs text-zinc-200"
          onclick={() => playerState.togglePip()}
          title="Switch to Mini Audio Bar"
        >
          Mini Player
        </button>

        <div class="ml-1 flex items-center gap-1 pl-2 border-l border-white/[0.08]">
          <button
            class="h-7 w-7 rounded-md flex items-center justify-center text-zinc-400 hover:text-white hover:bg-white/[0.08]"
            onclick={() => bridge.minimizeWindow()}
            title="Minimize"
          >
            <svg viewBox="0 0 24 24" class="h-3.5 w-3.5" stroke="currentColor" stroke-width="1.75" fill="none">
              <path d="M5 12h14" />
            </svg>
          </button>
          <button
            class="h-7 w-7 rounded-md flex items-center justify-center text-zinc-400 hover:text-white hover:bg-white/[0.08]"
            onclick={() => bridge.toggleMaximizeWindow()}
            title="Maximize"
          >
            <svg viewBox="0 0 24 24" class="h-3 w-3" stroke="currentColor" stroke-width="1.75" fill="none">
              <rect x="4" y="4" width="16" height="16" rx="2" />
            </svg>
          </button>
          <button
            class="h-7 w-7 rounded-md flex items-center justify-center text-zinc-400 hover:text-rose-400 hover:bg-rose-500/15"
            onclick={() => bridge.closeWindow()}
            title="Close"
          >
            <svg viewBox="0 0 24 24" class="h-3.5 w-3.5" stroke="currentColor" stroke-width="1.75" fill="none">
              <path d="M6 6l12 12M18 6L6 18" />
            </svg>
          </button>
        </div>
      </div>
    </header>

    <!-- Center Stage: Album Art + Track Metadata + Live Visualizer + EQ Presets -->
    <main class="relative z-10 flex-1 flex flex-col items-center justify-center px-8 py-4 min-h-0">
      <div class="relative group">
        <div
          class="absolute -inset-3 rounded-[28px] opacity-60 blur-2xl transition-opacity duration-500 {playerState.snapshot.paused ? 'opacity-20' : 'opacity-65'}"
          style="background: radial-gradient(circle, var(--accent-glow), transparent 70%);"
        ></div>
        <div class="relative h-52 w-52 sm:h-60 sm:w-60 overflow-hidden rounded-3xl bg-[#121218] hairline-border-strong shadow-2xl flex items-center justify-center">
          {#if playerState.snapshot.coverDataUrl}
            <img
              src={playerState.snapshot.coverDataUrl}
              alt={playerState.snapshot.title}
              class="h-full w-full object-cover"
            />
          {:else}
            <div class="flex flex-col items-center justify-center gap-3 text-center p-6">
              <div class="flex h-24 w-24 items-center justify-center rounded-full bg-white/[0.04] hairline-border-strong shadow-inner">
                <svg viewBox="0 0 24 24" class="h-11 w-11 text-[var(--accent)]" fill="none" stroke="currentColor" stroke-width="1.5">
                  <path d="M9 18V5l12-2v13" />
                  <circle cx="6" cy="18" r="3" />
                  <circle cx="18" cy="16" r="3" />
                </svg>
              </div>
              <span class="font-mono-tabular text-[11px] uppercase tracking-widest text-zinc-400">
                {playerState.snapshot.telemetry.audioCodec || 'Hi-Fi Audio'}
              </span>
            </div>
          {/if}
        </div>
      </div>

      <div class="mt-6 text-center max-w-xl">
        <h1 class="text-2xl font-semibold tracking-tight text-white truncate">
          {playerState.snapshot.title || 'Untitled Audio'}
        </h1>
        <p class="mt-1 text-sm text-zinc-400 truncate">
          {#if playerState.snapshot.artist || playerState.snapshot.album}
            {[playerState.snapshot.artist, playerState.snapshot.album].filter(Boolean).join(' — ')}
          {:else}
            {playerState.snapshot.folder || 'Local Library'}
          {/if}
        </p>
      </div>

      <!-- Live 40-bar Spectrum Visualizer -->
      <div class="mt-5 w-full max-w-lg rounded-2xl bg-white/[0.03] hairline-border px-4 py-2.5">
        <canvas bind:this={canvasEl} width="460" height="56" class="w-full h-14 block"></canvas>
      </div>

      <!-- Instant EQ Preset Strip -->
      <div class="mt-4 flex flex-wrap items-center justify-center gap-1.5">
        {#each presetNames as preset}
          <button
            class="rounded-full px-3 py-1 text-[11px] hairline-border aether-transition {playerState.config.audioEq.eqPreset === preset
              ? 'bg-[var(--accent)] text-white border-transparent font-medium'
              : 'bg-white/[0.04] text-zinc-400 hover:text-zinc-100 hover:bg-white/[0.08]'}"
            onclick={() => playerState.applyEqPreset(preset)}
          >
            {preset}
          </button>
        {/each}
      </div>
    </main>

    <!-- Bottom Studio Transport Dock -->
    <footer class="relative z-20 mx-auto mb-5 w-[calc(100%-2rem)] max-w-5xl rounded-2xl bg-[#111116]/90 aether-blur hairline-border-strong px-5 pt-2.5 pb-3.5 shadow-2xl">
      <TimelineScrubber />

      <div class="mt-2 flex items-center justify-between gap-4">
        <div class="flex items-center gap-3 min-w-[140px] font-mono-tabular text-xs text-zinc-200">
          <span>{formatTimecode(playerState.snapshot.positionSec)}</span>
          <span class="text-zinc-500">/ {formatTimecode(playerState.snapshot.durationSec)}</span>
        </div>

        <!-- Center Transport -->
        <div class="flex items-center gap-2.5">
          <button
            class="flex h-8 w-8 items-center justify-center rounded-full bg-white/[0.05] hover:bg-white/[0.12] text-zinc-200 disabled:opacity-40"
            onclick={() => playerState.playPrevTrack()}
            title="Previous Track"
          >
            <svg viewBox="0 0 24 24" class="h-4 w-4" fill="currentColor">
              <path d="M6 6h2v12H6zm3.5 6 8.5 6V6z" />
            </svg>
          </button>
          <button
            class="flex h-8 w-8 items-center justify-center rounded-full bg-white/[0.05] hover:bg-white/[0.12] text-[11px] font-mono-tabular text-zinc-200"
            onclick={() => playerState.seekBy(-10)}
            title="Rewind 10s"
          >
            -10
          </button>
          <button
            class="flex h-11 w-11 items-center justify-center rounded-2xl bg-[var(--accent)] text-white shadow-lg hover:opacity-90 aether-transition"
            onclick={(e) => {
              (e.currentTarget as HTMLElement).blur();
              void playerState.togglePause();
            }}
            title="Play / Pause (Space)"
          >
            {#if playerState.snapshot.paused}
              <svg viewBox="0 0 24 24" class="h-5 w-5" fill="currentColor"><path d="M8 5v14l11-7z" /></svg>
            {:else}
              <svg viewBox="0 0 24 24" class="h-5 w-5" fill="currentColor">
                <rect x="6" y="5" width="4" height="14" rx="1" />
                <rect x="14" y="5" width="4" height="14" rx="1" />
              </svg>
            {/if}
          </button>
          <button
            class="flex h-8 w-8 items-center justify-center rounded-full bg-white/[0.05] hover:bg-white/[0.12] text-[11px] font-mono-tabular text-zinc-200"
            onclick={() => playerState.seekBy(10)}
            title="Forward 10s"
          >
            +10
          </button>
          <button
            class="flex h-8 w-8 items-center justify-center rounded-full bg-white/[0.05] hover:bg-white/[0.12] text-zinc-200"
            onclick={() => playerState.playNextTrack()}
            title="Next Track"
          >
            <svg viewBox="0 0 24 24" class="h-4 w-4" fill="currentColor">
              <path d="M16 6h2v12h-2zM6 18l8.5-6L6 6z" />
            </svg>
          </button>
        </div>

        <!-- Right Studio Controls: Repeat, Volume (200% Boost), Speed, Settings -->
        <div class="flex items-center gap-2">
          <button
            class="flex h-8 w-8 items-center justify-center rounded-lg hairline-border aether-transition {playerState.trackLoop
              ? 'bg-[var(--accent)]/20 text-indigo-300 border-[var(--accent)]/50'
              : 'bg-white/[0.04] text-zinc-400 hover:text-white'}"
            onclick={() => {
              playerState.trackLoop = !playerState.trackLoop;
              playerState.showToast(playerState.trackLoop ? 'Track Repeat On' : 'Track Repeat Off');
            }}
            title="Repeat Current Track"
          >
            <svg viewBox="0 0 24 24" class="h-4 w-4" fill="none" stroke="currentColor" stroke-width="1.75">
              <path d="M17 1l4 4-4 4" />
              <path d="M3 11V9a4 4 0 0 1 4-4h14" />
              <path d="M7 23l-4-4 4-4" />
              <path d="M21 13v2a4 4 0 0 1-4 4H3" />
            </svg>
          </button>

          <div
            class="flex items-center gap-1.5"
            onmouseenter={() => (volumeExpanded = true)}
            onmouseleave={() => (volumeExpanded = false)}
            role="group"
            aria-label="Audio Volume"
          >
            <button
              class="flex h-8 w-8 items-center justify-center rounded-lg text-zinc-300 hover:text-white hover:bg-white/[0.08]"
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
        </div>
      </div>
    </footer>
  </div>
{/if}
