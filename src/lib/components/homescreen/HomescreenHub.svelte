<script lang="ts">
  import ContextMenu from '$lib/components/homescreen/ContextMenu.svelte';
  import { formatRemaining, formatTimecode, isAudioPath, playerState } from '$lib/stores/playerState.svelte';
  import { bridge, isTauriRuntime } from '$lib/stores/tauriBridge';
  import type { RecentMediaItem } from '$lib/types/player';

  let fileInputEl: HTMLInputElement | undefined = $state();
  let menuState = $state<{ item: RecentMediaItem; x: number; y: number } | null>(null);
  let hoverScrub = $state<{ path: string; pct: number } | null>(null);
  let mediaFilter = $state<'all' | 'video' | 'audio'>('all');
  let searchQuery = $state('');
  let dragOverActive = $state(false);

  const themeBg = $derived.by(() => {
    switch (playerState.config.appearance.theme) {
      case 'oled':
        return 'bg-black';
      case 'mica':
        return 'bg-[#09090B]/78';
      default:
        return 'bg-[#09090B]';
    }
  });

  function isAudioRecent(item: RecentMediaItem): boolean {
    return item.resolutionLabel === 'Audio' || isAudioPath(item.path);
  }

  const filteredRecents = $derived.by(() => {
    const q = searchQuery.trim().toLowerCase();
    return playerState.recents.filter((item) => {
      if (mediaFilter === 'audio' && !isAudioRecent(item)) return false;
      if (mediaFilter === 'video' && isAudioRecent(item)) return false;
      if (q && !item.title.toLowerCase().includes(q) && !item.folder.toLowerCase().includes(q)) {
        return false;
      }
      return true;
    });
  });

  const groupedRecents = $derived.by(() => {
    const now = Math.floor(Date.now() / 1000);
    const today: RecentMediaItem[] = [];
    const thisWeek: RecentMediaItem[] = [];
    const earlier: RecentMediaItem[] = [];

    for (const item of filteredRecents) {
      const age = now - item.lastPlayedTs;
      if (age < 86400) today.push(item);
      else if (age < 86400 * 7) thisWeek.push(item);
      else earlier.push(item);
    }
    return [
      { label: 'Today', items: today },
      { label: 'Earlier This Week', items: thisWeek },
      { label: 'Earlier', items: earlier }
    ].filter((g) => g.items.length > 0);
  });

  async function handleOpenFileClick(audioOnly = false) {
    if (isTauriRuntime()) {
      const p = audioOnly ? await bridge.pickAudioFile() : await bridge.pickVideoFile();
      if (p) await playerState.openMedia(p);
    } else {
      fileInputEl?.click();
    }
  }

  async function handlePinFolder() {
    if (isTauriRuntime()) {
      const folder = await bridge.pickFolder();
      if (folder) {
        await bridge.pinLibraryFolder(folder);
        await playerState.refreshLibrary();
      }
    } else {
      playerState.commandPaletteOpen = true;
    }
  }

  function handleFileInputChange(ev: Event) {
    const input = ev.currentTarget as HTMLInputElement;
    const f = input.files?.[0];
    if (f) void playerState.openLocalFileObject(f);
  }

  function watchedPct(item: RecentMediaItem): number {
    if (!item.durationSec || item.durationSec <= 0) return 0;
    return Math.min(100, Math.max(0, Math.round((item.positionSec / item.durationSec) * 100)));
  }
</script>

<div
  class="relative flex h-full w-full flex-col overflow-hidden {themeBg}"
  ondragenter={() => (dragOverActive = true)}
  ondragleave={() => (dragOverActive = false)}
  ondrop={() => (dragOverActive = false)}
  role="presentation"
>
  <!-- Ambient studio mesh background -->
  <div
    class="pointer-events-none fixed inset-0"
    style="background:
      radial-gradient(ellipse 75% 50% at 20% -5%, var(--accent-glow), transparent 65%),
      radial-gradient(ellipse 60% 45% at 85% 0%, rgba(56, 189, 248, 0.08), transparent 60%);"
  ></div>

  {#if dragOverActive}
    <div class="pointer-events-none fixed inset-3 z-40 rounded-3xl border-2 border-dashed border-[var(--accent)] bg-black/55 aether-blur flex items-center justify-center">
      <div class="text-center">
        <div class="text-base font-semibold text-white">Drop Video or Audio File to Play</div>
        <p class="mt-1 text-xs text-zinc-400">Instant hardware D3D11VA playback or Audio Studio</p>
      </div>
    </div>
  {/if}

  <!-- Hidden file input for standalone browser preview -->
  <input
    bind:this={fileInputEl}
    type="file"
    accept="video/*,audio/*,.3g2,.3gp,.3gpp,.amv,.apng,.asf,.avc,.avi,.bik,.dat,.dif,.divx,.drc,.dv,.dvr-ms,.f4p,.f4v,.flv,.gifv,.h264,.h265,.hevc,.ifo,.ivf,.m1v,.m2p,.m2t,.m2ts,.m2v,.m4p,.m4v,.mj2,.mjpeg,.mjpg,.mk3d,.mkv,.mng,.mod,.mov,.mp2,.mp4,.mpe,.mpeg,.mpg,.mpv,.mts,.mxf,.nsv,.ogg,.ogv,.qt,.rm,.rmvb,.roq,.svi,.swf,.tod,.tp,.trp,.ts,.vc1,.viv,.vob,.webm,.wmv,.wtv,.xvid,.yuv,.yuv10,.aac,.ac3,.aif,.aiff,.alac,.amr,.ape,.au,.awb,.caf,.dss,.dts,.flac,.gsm,.m4a,.m4b,.m4p,.m4r,.mid,.midi,.mka,.mp2,.mp3,.mpa,.mpc,.oga,.ogg,.opus,.ra,.ram,.raw,.rf64,.sln,.tta,.voc,.vox,.wav,.wma,.wv,.dsf"
    class="hidden"
    onchange={handleFileInputChange}
  />

  <!-- Top Minimalist Chrome & Window Controls -->
  <header
    data-tauri-drag-region
    class="relative z-10 flex h-14 shrink-0 items-center justify-between px-6 border-b border-white/[0.07] bg-black/20"
  >
    <div data-tauri-drag-region class="flex items-center gap-3">
      <div
        class="flex h-8 w-8 items-center justify-center rounded-xl bg-gradient-to-br from-[var(--accent)]/30 to-white/[0.04] hairline-border-strong shadow-inner"
      >
        <svg viewBox="0 0 24 24" class="h-4 w-4" fill="var(--accent)">
          <path d="M7 5.25v13.5l11-6.75L7 5.25z" />
        </svg>
      </div>
      <div>
        <div class="flex items-center gap-2">
          <span class="text-sm font-semibold tracking-tight text-white">AetherPlay</span>
          <span class="rounded-md px-1.5 py-0.5 text-[10px] font-mono-tabular text-indigo-300 bg-indigo-500/10 border border-indigo-500/25">
            {playerState.snapshot.mpvAvailable ? 'D3D11VA' : 'STANDBY'}
          </span>
          {#if playerState.config.networkSystem.incognitoMode}
            <span class="rounded-md px-2 py-0.5 text-[10px] text-amber-300 bg-amber-500/10 hairline-border">
              Private
            </span>
          {/if}
        </div>
      </div>
    </div>

    <div class="flex items-center gap-2">
      <button
        class="flex items-center gap-3 rounded-xl bg-white/[0.04] hover:bg-white/[0.08] hairline-border px-3.5 py-1.5 text-xs text-zinc-400 hover:text-zinc-100 aether-transition"
        onclick={() => (playerState.commandPaletteOpen = true)}
      >
        <svg viewBox="0 0 24 24" class="h-3.5 w-3.5 text-zinc-500" fill="none" stroke="currentColor" stroke-width="1.75">
          <circle cx="11" cy="11" r="7" />
          <path d="m20 20-3.5-3.5" />
        </svg>
        <span>Open stream, URL, or search…</span>
        <kbd class="font-mono-tabular text-[10px] px-1.5 py-0.5 rounded bg-black/45 hairline-border text-zinc-300">
          Ctrl+K
        </kbd>
      </button>

      <button
        class="rounded-xl bg-[var(--accent)] hover:opacity-90 px-3.5 py-1.5 text-xs font-semibold text-white shadow-sm aether-transition"
        onclick={() => handleOpenFileClick(false)}
      >
        + Open Media
      </button>

      <button
        class="rounded-xl p-2 text-zinc-400 hover:text-white hover:bg-white/[0.07] hairline-border aether-transition"
        title="Settings (Ctrl+,)"
        onclick={() => (playerState.settingsOpen = true)}
      >
        <svg viewBox="0 0 24 24" class="h-4 w-4" fill="none" stroke="currentColor" stroke-width="1.75">
          <path d="M12 15a3 3 0 1 0 0-6 3 3 0 0 0 0 6Z" />
          <path d="M19.4 15a1.65 1.65 0 0 0 .33 1.82l.06.06a2 2 0 1 1-2.83 2.83l-.06-.06a1.65 1.65 0 0 0-1.82-.33 1.65 1.65 0 0 0-1 1.51V21a2 2 0 1 1-4 0v-.09A1.65 1.65 0 0 0 9 19.4a1.65 1.65 0 0 0-1.82.33l-.06.06a2 2 0 1 1-2.83-2.83l.06-.06a1.65 1.65 0 0 0 .33-1.82 1.65 1.65 0 0 0-1.51-1H3a2 2 0 1 1 0-4h.09A1.65 1.65 0 0 0 4.6 9a1.65 1.65 0 0 0-.33-1.82l-.06-.06a2 2 0 1 1 2.83-2.83l.06.06a1.65 1.65 0 0 0 1.82.33H9a1.65 1.65 0 0 0 1-1.51V3a2 2 0 1 1 4 0v.09a1.65 1.65 0 0 0 1 1.51 1.65 1.65 0 0 0 1.82-.33l.06-.06a2 2 0 1 1 2.83 2.83l-.06.06a1.65 1.65 0 0 0-.33 1.82V9c.26.604.852.997 1.51 1H21a2 2 0 1 1 0 4h-.09a1.65 1.65 0 0 0-1.51 1Z" />
        </svg>
      </button>

      <!-- Window Controls -->
      <div class="ml-1.5 flex items-center gap-1 pl-2 border-l border-white/[0.08]">
        <button
          class="h-7 w-7 rounded-lg flex items-center justify-center text-zinc-400 hover:text-white hover:bg-white/[0.07]"
          onclick={() => bridge.minimizeWindow()}
          title="Minimize"
        >
          <svg viewBox="0 0 24 24" class="h-3.5 w-3.5" stroke="currentColor" stroke-width="1.75" fill="none">
            <path d="M5 12h14" />
          </svg>
        </button>
        <button
          class="h-7 w-7 rounded-lg flex items-center justify-center text-zinc-400 hover:text-white hover:bg-white/[0.07]"
          onclick={() => bridge.toggleMaximizeWindow()}
          title="Maximize"
        >
          <svg viewBox="0 0 24 24" class="h-3 w-3" stroke="currentColor" stroke-width="1.75" fill="none">
            <rect x="4" y="4" width="16" height="16" rx="2" />
          </svg>
        </button>
        <button
          class="h-7 w-7 rounded-lg flex items-center justify-center text-zinc-400 hover:text-rose-400 hover:bg-rose-500/15"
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

  <!-- Main Scrollable Hub Content -->
  <main class="relative z-10 flex-1 overflow-y-auto aether-scroll px-8 py-6">
    <div class="mx-auto max-w-6xl space-y-7">
      <!-- 1. Hero Section + Quick Launch Action Row -->
      {#if playerState.heroRecent}
        {@const hero = playerState.heroRecent}
        {@const heroAudio = isAudioRecent(hero)}
        <section class="relative overflow-hidden rounded-3xl bg-[#111118]/90 hairline-border-strong shadow-2xl">
          {#if hero.thumbnailDataUrl}
            <img
              src={hero.thumbnailDataUrl}
              alt=""
              class="pointer-events-none absolute inset-0 h-full w-full object-cover opacity-20 blur-2xl scale-110"
            />
          {/if}
          <div class="relative grid grid-cols-1 md:grid-cols-[380px_1fr] bg-gradient-to-r from-black/55 via-[#0F0F16]/85 to-[#0F0F16]/95">
            <button
              class="group relative aspect-video bg-zinc-950 overflow-hidden text-left"
              onclick={() => playerState.openMedia(hero.path, true)}
            >
              {#if hero.thumbnailDataUrl}
                <img
                  src={hero.thumbnailDataUrl}
                  alt={hero.title}
                  class="h-full w-full object-cover group-hover:scale-[1.03] aether-transition"
                />
              {:else}
                <div class="flex h-full w-full items-center justify-center bg-gradient-to-br from-indigo-950/45 via-zinc-950 to-zinc-900">
                  {#if heroAudio}
                    <svg viewBox="0 0 24 24" class="h-12 w-12 text-indigo-400" fill="none" stroke="currentColor" stroke-width="1.5">
                      <path d="M9 18V5l12-2v13" />
                      <circle cx="6" cy="18" r="3" />
                      <circle cx="18" cy="16" r="3" />
                    </svg>
                  {:else}
                    <svg viewBox="0 0 24 24" class="h-12 w-12 text-zinc-500" fill="currentColor">
                      <path d="M8 5v14l11-7z" />
                    </svg>
                  {/if}
                </div>
              {/if}
              <div class="absolute inset-0 bg-black/25 opacity-0 group-hover:opacity-100 aether-transition flex items-center justify-center">
                <span class="flex h-12 w-12 items-center justify-center rounded-full bg-[var(--accent)] text-white shadow-xl">
                  <svg viewBox="0 0 24 24" class="h-5 w-5" fill="currentColor"><path d="M8 5v14l11-7z" /></svg>
                </span>
              </div>
              <div class="absolute inset-x-0 bottom-0 h-1.5 bg-white/15">
                <div class="h-full bg-[var(--accent)]" style="width: {watchedPct(hero)}%;"></div>
              </div>
            </button>

            <div class="flex flex-col justify-between p-6 md:p-7">
              <div>
                <div class="flex flex-wrap items-center justify-between gap-2">
                  <div class="flex flex-wrap items-center gap-2 text-[11px] font-mono-tabular">
                    <span class="rounded-md px-2 py-0.5 bg-[var(--accent)]/20 border border-[var(--accent)]/40 text-indigo-200 font-semibold">
                      {heroAudio ? 'CONTINUE LISTENING' : 'CONTINUE WATCHING'}
                    </span>
                    <span class="rounded-md px-2 py-0.5 bg-white/[0.06] hairline-border text-zinc-200">
                      {hero.resolutionLabel || 'HD'} • {hero.codecLabel || 'AUTO'} • {hero.hdrLabel || '8-bit'}
                    </span>
                  </div>
                  <span class="font-mono-tabular text-[11px] text-zinc-400">
                    {formatRemaining(hero.positionSec, hero.durationSec)}
                  </span>
                </div>

                <h1 class="mt-3.5 text-2xl font-semibold tracking-tight text-white line-clamp-1">
                  {hero.title}
                </h1>
                <p class="mt-1 text-xs text-zinc-400 truncate">{hero.folder}</p>
              </div>

              <div class="mt-5 flex flex-wrap items-center justify-between gap-3">
                <div class="flex items-center gap-2.5">
                  <button
                    class="inline-flex items-center gap-2 rounded-xl bg-[var(--accent)] px-4 py-2 text-xs font-semibold text-white hover:opacity-90 shadow-lg aether-transition"
                    onclick={() => playerState.openMedia(hero.path, true)}
                  >
                    <svg viewBox="0 0 24 24" class="h-3.5 w-3.5" fill="currentColor">
                      <path d="M8 5v14l11-7z" />
                    </svg>
                    <span>Resume ({formatTimecode(hero.positionSec)})</span>
                  </button>
                  <button
                    class="rounded-xl bg-white/[0.06] hover:bg-white/[0.11] hairline-border px-3.5 py-2 text-xs text-zinc-200 aether-transition"
                    onclick={() => playerState.openMedia(hero.path, false)}
                  >
                    Start Over
                  </button>
                  <button
                    class="rounded-xl bg-white/[0.04] hover:bg-white/[0.09] hairline-border px-3 py-2 text-xs text-zinc-300 aether-transition"
                    onclick={() => (playerState.mediaInfoItem = hero)}
                  >
                    Info
                  </button>
                </div>

                <div class="font-mono-tabular text-xs text-zinc-400">
                  {formatTimecode(hero.positionSec)} <span class="text-zinc-600">/</span> {formatTimecode(hero.durationSec)}
                </div>
              </div>
            </div>
          </div>
        </section>
      {/if}

      <!-- 2. Studio Quick Launch Strip (Always visible, prominent when empty) -->
      <section class="grid grid-cols-1 sm:grid-cols-2 lg:grid-cols-4 gap-3.5">
        <button
          class="group flex items-center gap-3.5 rounded-2xl bg-[#111118]/85 hover:bg-[#171722] hairline-border hover:border-indigo-500/40 p-4 text-left aether-transition"
          onclick={() => handleOpenFileClick(false)}
        >
          <div class="flex h-10 w-10 shrink-0 items-center justify-center rounded-xl bg-indigo-500/15 text-indigo-300 border border-indigo-500/25">
            <svg viewBox="0 0 24 24" class="h-5 w-5" fill="none" stroke="currentColor" stroke-width="1.75">
              <rect x="2" y="4" width="20" height="16" rx="3" />
              <path d="m10 9 5 3-5 3V9z" fill="currentColor" />
            </svg>
          </div>
          <div class="min-w-0">
            <div class="text-xs font-semibold text-zinc-100 group-hover:text-white">Open Video</div>
            <div class="text-[11px] text-zinc-400 truncate">MKV, MP4, 4K HDR • D3D11VA</div>
          </div>
        </button>

        <button
          class="group flex items-center gap-3.5 rounded-2xl bg-[#111118]/85 hover:bg-[#171722] hairline-border hover:border-emerald-500/40 p-4 text-left aether-transition"
          onclick={() => handleOpenFileClick(true)}
        >
          <div class="flex h-10 w-10 shrink-0 items-center justify-center rounded-xl bg-emerald-500/15 text-emerald-300 border border-emerald-500/25">
            <svg viewBox="0 0 24 24" class="h-5 w-5" fill="none" stroke="currentColor" stroke-width="1.75">
              <path d="M9 18V5l12-2v13" />
              <circle cx="6" cy="18" r="3" />
              <circle cx="18" cy="16" r="3" />
            </svg>
          </div>
          <div class="min-w-0">
            <div class="text-xs font-semibold text-zinc-100 group-hover:text-white">Audio Studio</div>
            <div class="text-[11px] text-zinc-400 truncate">FLAC, MP3, WAV • 5-Band EQ</div>
          </div>
        </button>

        <button
          class="group flex items-center gap-3.5 rounded-2xl bg-[#111118]/85 hover:bg-[#171722] hairline-border hover:border-sky-500/40 p-4 text-left aether-transition"
          onclick={() => (playerState.commandPaletteOpen = true)}
        >
          <div class="flex h-10 w-10 shrink-0 items-center justify-center rounded-xl bg-sky-500/15 text-sky-300 border border-sky-500/25">
            <svg viewBox="0 0 24 24" class="h-5 w-5" fill="none" stroke="currentColor" stroke-width="1.75">
              <circle cx="12" cy="12" r="9" />
              <path d="M3.6 9h16.8M3.6 15h16.8M12 3a14 14 0 0 1 0 18M12 3a14 14 0 0 0 0 18" />
            </svg>
          </div>
          <div class="min-w-0">
            <div class="text-xs font-semibold text-zinc-100 group-hover:text-white">Network Stream</div>
            <div class="text-[11px] text-zinc-400 truncate">HTTP, HLS (M3U8), SMB, DLNA</div>
          </div>
        </button>

        <button
          class="group flex items-center gap-3.5 rounded-2xl bg-[#111118]/85 hover:bg-[#171722] hairline-border hover:border-amber-500/40 p-4 text-left aether-transition"
          onclick={handlePinFolder}
        >
          <div class="flex h-10 w-10 shrink-0 items-center justify-center rounded-xl bg-amber-500/15 text-amber-300 border border-amber-500/25">
            <svg viewBox="0 0 24 24" class="h-5 w-5" fill="none" stroke="currentColor" stroke-width="1.75">
              <path d="M3 7a2 2 0 0 1 2-2h4l2 2h8a2 2 0 0 1 2 2v8a2 2 0 0 1-2 2H5a2 2 0 0 1-2-2V7z" />
              <path d="M12 11v6M9 14h6" />
            </svg>
          </div>
          <div class="min-w-0">
            <div class="text-xs font-semibold text-zinc-100 group-hover:text-white">Pin Folder</div>
            <div class="text-[11px] text-zinc-400 truncate">Auto-Next episodes & albums</div>
          </div>
        </button>
      </section>

      <!-- 3. Recent Media Section (or Helpful Drop Hint when empty) -->
      {#if playerState.recents.length === 0}
        <section class="rounded-3xl border border-dashed border-white/[0.12] bg-white/[0.02] p-10 text-center">
          <div class="text-sm font-medium text-zinc-200">
            Drag & drop any video or music file anywhere onto this window
          </div>
          <p class="mt-1.5 text-xs text-zinc-500">
            Shortcuts: <span class="font-mono-tabular text-zinc-300">Space</span> Play/Pause •
            <span class="font-mono-tabular text-zinc-300">Hold Space</span> 2x Speed •
            <span class="font-mono-tabular text-zinc-300">Tab</span> Telemetry HUD •
            <span class="font-mono-tabular text-zinc-300">Ctrl+K</span> Stream Launcher
          </p>
        </section>
      {:else}
        <div class="flex flex-wrap items-center justify-between gap-3 pt-1">
          <div class="flex items-center gap-1.5 rounded-xl bg-white/[0.04] p-1 hairline-border">
            {#each [['all', 'All Media'], ['video', 'Videos'], ['audio', 'Audio']] as [key, label]}
              <button
                class="rounded-lg px-3 py-1 text-xs aether-transition {mediaFilter === key
                  ? 'bg-[var(--accent)] text-white font-medium'
                  : 'text-zinc-400 hover:text-zinc-200'}"
                onclick={() => (mediaFilter = key as 'all' | 'video' | 'audio')}
              >
                {label}
              </button>
            {/each}
          </div>

          <div class="flex items-center gap-2">
            <input
              bind:value={searchQuery}
              type="text"
              placeholder="Filter recents…"
              class="w-48 rounded-xl bg-white/[0.04] hairline-border px-3 py-1.5 text-xs text-zinc-100 placeholder:text-zinc-500 outline-none focus:border-indigo-500"
            />
          </div>
        </div>

        {#each groupedRecents as group}
          <section>
            <h2 class="mb-3 text-xs font-medium tracking-wide text-zinc-400">{group.label}</h2>
            <div class="grid grid-cols-1 sm:grid-cols-2 lg:grid-cols-4 gap-4">
              {#each group.items as item (item.path)}
                {@const itemAudio = isAudioRecent(item)}
                <div
                  class="group relative flex flex-col overflow-hidden rounded-2xl bg-[#111118]/90 hairline-border hover:border-white/[0.2] hover:-translate-y-0.5 cursor-pointer aether-transition shadow-lg"
                  onclick={() => playerState.openMedia(item.path, true)}
                  oncontextmenu={(e) => {
                    e.preventDefault();
                    menuState = { item, x: e.clientX, y: e.clientY };
                  }}
                  onmousemove={(e) => {
                    const rect = e.currentTarget.getBoundingClientRect();
                    const pct = Math.max(0, Math.min(100, ((e.clientX - rect.left) / rect.width) * 100));
                    hoverScrub = { path: item.path, pct };
                  }}
                  onmouseleave={() => (hoverScrub = null)}
                  role="button"
                  tabindex="0"
                  onkeydown={(e) => e.key === 'Enter' && playerState.openMedia(item.path, true)}
                >
                  <div class="relative aspect-video bg-zinc-950 overflow-hidden">
                    {#if item.thumbnailDataUrl}
                      <img
                        src={item.thumbnailDataUrl}
                        alt={item.title}
                        class="h-full w-full object-cover group-hover:scale-[1.03] aether-transition"
                      />
                    {:else}
                      <div class="flex h-full w-full items-center justify-center bg-gradient-to-br {itemAudio ? 'from-emerald-950/40 via-zinc-950 to-indigo-950/30' : 'from-zinc-900 to-zinc-950'}">
                        {#if itemAudio}
                          <svg viewBox="0 0 24 24" class="h-8 w-8 text-emerald-400/80" fill="none" stroke="currentColor" stroke-width="1.5">
                            <path d="M9 18V5l12-2v13" />
                            <circle cx="6" cy="18" r="3" />
                            <circle cx="18" cy="16" r="3" />
                          </svg>
                        {:else}
                          <svg viewBox="0 0 24 24" class="h-8 w-8 text-zinc-700" fill="currentColor">
                            <path d="M8 5v14l11-7z" />
                          </svg>
                        {/if}
                      </div>
                    {/if}

                    <div class="absolute inset-0 bg-black/25 opacity-0 group-hover:opacity-100 aether-transition flex items-center justify-center">
                      <span class="flex h-9 w-9 items-center justify-center rounded-full bg-black/75 hairline-border-strong text-white">
                        <svg viewBox="0 0 24 24" class="h-4 w-4" fill="currentColor"><path d="M8 5v14l11-7z" /></svg>
                      </span>
                    </div>

                    <div class="absolute top-2 left-2 flex items-center gap-1">
                      <span class="rounded-md px-1.5 py-0.5 text-[10px] font-mono-tabular backdrop-blur-md {itemAudio
                        ? 'bg-emerald-500/20 text-emerald-200 border border-emerald-500/35'
                        : 'bg-black/65 text-zinc-200 hairline-border'}">
                        {item.resolutionLabel || (itemAudio ? 'Audio' : 'Video')}
                      </span>
                    </div>

                    <div class="absolute top-2 right-2 flex items-center gap-1.5">
                      {#if item.pinned}
                        <span class="rounded-md bg-indigo-500/25 px-1.5 py-0.5 text-[10px] text-indigo-200 border border-indigo-400/35">
                          Pinned
                        </span>
                      {/if}
                      <span class="rounded-md bg-black/70 px-1.5 py-0.5 font-mono-tabular text-[10px] text-zinc-200 hairline-border">
                        {watchedPct(item)}%
                      </span>
                    </div>

                    <!-- Progress Bar -->
                    <div class="absolute inset-x-0 bottom-0 h-1 bg-white/15">
                      <div
                        class="h-full bg-[var(--accent)]"
                        style="width: {hoverScrub?.path === item.path ? hoverScrub.pct : watchedPct(item)}%;"
                      ></div>
                    </div>
                  </div>

                  <div class="p-3.5">
                    <div class="text-[13px] font-medium text-zinc-100 truncate">{item.title}</div>
                    <div class="mt-1 flex items-center justify-between text-[11px] font-mono-tabular text-zinc-500">
                      <span class="truncate">{item.codecLabel || (itemAudio ? 'Audio' : 'Video')}</span>
                      <span>{formatRemaining(item.positionSec, item.durationSec)}</span>
                    </div>
                  </div>
                </div>
              {/each}
            </div>
          </section>
        {/each}
      {/if}

      <!-- 4. Smart Local Library & Folder Watchlist -->
      <section class="pb-4">
        <div class="mb-3 flex items-center justify-between">
          <h2 class="text-xs font-medium tracking-wide text-zinc-400">
            Smart Local Library & Folder Watchlist
          </h2>
          <button
            class="rounded-lg bg-white/[0.05] hover:bg-white/[0.09] hairline-border px-2.5 py-1 text-[11px] text-zinc-200"
            onclick={handlePinFolder}
          >
            + Pin Folder
          </button>
        </div>

        {#if playerState.folders.length === 0}
          <div class="rounded-2xl bg-[#111118]/70 hairline-border p-5 flex items-center justify-between gap-4">
            <div class="text-xs text-zinc-400">
              Pin folders like Movies, Anime, Courses, or Music Albums for one-click browsing and automatic next-track playback.
            </div>
            <button
              class="shrink-0 rounded-xl bg-white/[0.07] hover:bg-white/[0.12] hairline-border px-3.5 py-1.5 text-xs text-zinc-200"
              onclick={handlePinFolder}
            >
              Add Folder
            </button>
          </div>
        {:else}
          <div class="grid grid-cols-1 md:grid-cols-2 gap-4">
            {#each playerState.folders as folder (folder.path)}
              <div class="rounded-2xl bg-[#111118]/85 hairline-border p-4">
                <div class="flex items-center justify-between pb-3 border-b border-white/[0.07]">
                  <div class="min-w-0">
                    <div class="text-sm font-medium text-zinc-100 truncate">{folder.label}</div>
                    <div class="text-[11px] font-mono-tabular text-zinc-500 truncate max-w-xs">
                      {folder.path} • {folder.fileCount} items
                    </div>
                  </div>
                  <button
                    class="shrink-0 text-[11px] text-zinc-500 hover:text-rose-400"
                    onclick={async () => {
                      await bridge.unpinLibraryFolder(folder.path);
                      await playerState.refreshLibrary();
                    }}
                  >
                    Unpin
                  </button>
                </div>

                <div class="mt-2.5 max-h-44 overflow-y-auto aether-scroll space-y-1">
                  {#each folder.files.slice(0, 16) as file}
                    {@const fileAudio = isAudioPath(file.path)}
                    <button
                      class="w-full flex items-center justify-between rounded-lg px-2.5 py-1.5 text-left text-xs hover:bg-white/[0.07] text-zinc-200"
                      onclick={() => playerState.openMedia(file.path, true)}
                    >
                      <span class="flex items-center gap-2 truncate pr-2">
                        <span class="h-1.5 w-1.5 rounded-full shrink-0 {fileAudio ? 'bg-emerald-400' : 'bg-indigo-400'}"></span>
                        <span class="truncate">{file.title}</span>
                      </span>
                      <span class="shrink-0 flex items-center gap-2 font-mono-tabular text-[10px] text-zinc-500">
                        {#if file.nextEpisodePath}
                          <span class="text-indigo-400">Auto-Next</span>
                        {/if}
                        <span>{file.extension}</span>
                      </span>
                    </button>
                  {/each}
                </div>
              </div>
            {/each}
          </div>
        {/if}
      </section>
    </div>
  </main>

  {#if menuState}
    {@const activeItem = menuState.item}
    <ContextMenu
      item={activeItem}
      x={menuState.x}
      y={menuState.y}
      onClose={() => (menuState = null)}
      onResume={() => playerState.openMedia(activeItem.path, true)}
      onTogglePin={async () => {
        await bridge.togglePinRecent(activeItem.path);
        await playerState.refreshLibrary();
      }}
      onOpenLocation={() => bridge.openFileLocation(activeItem.path)}
      onMediaInfo={() => (playerState.mediaInfoItem = activeItem)}
      onRemove={async () => {
        await bridge.removeRecent(activeItem.path);
        await playerState.refreshLibrary();
      }}
    />
  {/if}
</div>
