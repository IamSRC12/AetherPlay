<script lang="ts">
  import ContextMenu from '$lib/components/homescreen/ContextMenu.svelte';
  import { formatRemaining, formatTimecode, playerState } from '$lib/stores/playerState.svelte';
  import { bridge, isTauriRuntime } from '$lib/stores/tauriBridge';
  import type { RecentMediaItem } from '$lib/types/player';

  let fileInputEl: HTMLInputElement | undefined = $state();
  let menuState = $state<{ item: RecentMediaItem; x: number; y: number } | null>(null);
  let hoverScrub = $state<{ path: string; pct: number } | null>(null);

  const themeBg = $derived.by(() => {
    switch (playerState.config.appearance.theme) {
      case 'oled':
        return 'bg-black';
      case 'mica':
        return 'bg-[#09090B]/70';
      default:
        return 'bg-[#09090B]';
    }
  });

  const groupedRecents = $derived.by(() => {
    const now = Math.floor(Date.now() / 1000);
    const today: RecentMediaItem[] = [];
    const thisWeek: RecentMediaItem[] = [];
    const earlier: RecentMediaItem[] = [];

    for (const item of playerState.recents) {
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

  async function handleOpenFileClick() {
    if (isTauriRuntime()) {
      const p = await bridge.pickVideoFile();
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

<div class="relative flex h-full w-full flex-col overflow-hidden {themeBg}">
  <!-- Ultra-subtle radial ambient vignette -->
  <div
    class="pointer-events-none fixed inset-0"
    style="background: radial-gradient(ellipse 80% 55% at 50% 0%, #111116 0%, transparent 70%);"
  ></div>

  <!-- Hidden file input for standalone browser preview -->
  <input
    bind:this={fileInputEl}
    type="file"
    accept="video/*,.mkv,.webm,.mp4,.mov,.avi"
    class="hidden"
    onchange={handleFileInputChange}
  />

  <!-- Top Minimalist Chrome & Quick Launch Trigger -->
  <header
    data-tauri-drag-region
    class="relative z-10 flex h-13 shrink-0 items-center justify-between px-6 border-b border-white/[0.07]"
  >
    <div data-tauri-drag-region class="flex items-center gap-3">
      <div
        class="flex h-7 w-7 items-center justify-center rounded-lg hairline-border bg-white/[0.04]"
      >
        <svg viewBox="0 0 24 24" class="h-3.5 w-3.5" fill="var(--accent)">
          <path d="M7 5.25v13.5l11-6.75L7 5.25z" />
        </svg>
      </div>
      <span class="text-sm font-semibold tracking-tight text-zinc-100">AetherPlay</span>
      <span class="rounded-md px-1.5 py-0.5 text-[10px] font-mono-tabular text-zinc-400 bg-white/[0.04] hairline-border">
        {playerState.snapshot.mpvAvailable ? 'D3D11VA' : 'STANDBY'}
      </span>
      {#if playerState.config.networkSystem.incognitoMode}
        <span class="rounded-md px-2 py-0.5 text-[10px] text-amber-300 bg-amber-500/10 hairline-border">
          Private Mode
        </span>
      {/if}
    </div>

    <div class="flex items-center gap-2">
      <button
        class="flex items-center gap-3 rounded-lg bg-white/[0.04] hover:bg-white/[0.07] hairline-border px-3 py-1.5 text-xs text-zinc-400 hover:text-zinc-100 aether-transition"
        onclick={() => (playerState.commandPaletteOpen = true)}
      >
        <span>Open file, LAN URL, or search…</span>
        <kbd class="font-mono-tabular text-[10px] px-1.5 py-0.5 rounded bg-black/40 hairline-border text-zinc-300">
          Ctrl+K
        </kbd>
      </button>

      <button
        class="rounded-lg bg-white/[0.04] hover:bg-white/[0.08] hairline-border px-3 py-1.5 text-xs text-zinc-200 aether-transition"
        onclick={handleOpenFileClick}
      >
        Open Media
      </button>

      <button
        class="rounded-lg p-1.5 text-zinc-400 hover:text-white hover:bg-white/[0.06] hairline-border aether-transition"
        title="Settings (Ctrl+,)"
        onclick={() => (playerState.settingsOpen = true)}
      >
        <svg viewBox="0 0 24 24" class="h-4 w-4" fill="none" stroke="currentColor" stroke-width="1.75">
          <path d="M12 15a3 3 0 1 0 0-6 3 3 0 0 0 0 6Z" />
          <path d="M19.4 15a1.65 1.65 0 0 0 .33 1.82l.06.06a2 2 0 1 1-2.83 2.83l-.06-.06a1.65 1.65 0 0 0-1.82-.33 1.65 1.65 0 0 0-1 1.51V21a2 2 0 1 1-4 0v-.09A1.65 1.65 0 0 0 9 19.4a1.65 1.65 0 0 0-1.82.33l-.06.06a2 2 0 1 1-2.83-2.83l.06-.06a1.65 1.65 0 0 0 .33-1.82 1.65 1.65 0 0 0-1.51-1H3a2 2 0 1 1 0-4h.09A1.65 1.65 0 0 0 4.6 9a1.65 1.65 0 0 0-.33-1.82l-.06-.06a2 2 0 1 1 2.83-2.83l.06.06a1.65 1.65 0 0 0 1.82.33H9a1.65 1.65 0 0 0 1-1.51V3a2 2 0 1 1 4 0v.09a1.65 1.65 0 0 0 1 1.51 1.65 1.65 0 0 0 1.82-.33l.06-.06a2 2 0 1 1 2.83 2.83l-.06.06a1.65 1.65 0 0 0-.33 1.82V9c.26.604.852.997 1.51 1H21a2 2 0 1 1 0 4h-.09a1.65 1.65 0 0 0-1.51 1Z" />
        </svg>
      </button>

      <!-- Window Controls -->
      <div class="ml-2 flex items-center gap-1">
        <button
          class="h-7 w-7 rounded-md flex items-center justify-center text-zinc-400 hover:text-white hover:bg-white/[0.06]"
          onclick={() => bridge.minimizeWindow()}
          title="Minimize"
        >
          <svg viewBox="0 0 24 24" class="h-3.5 w-3.5" stroke="currentColor" stroke-width="1.75" fill="none">
            <path d="M5 12h14" />
          </svg>
        </button>
        <button
          class="h-7 w-7 rounded-md flex items-center justify-center text-zinc-400 hover:text-white hover:bg-white/[0.06]"
          onclick={() => bridge.toggleMaximizeWindow()}
          title="Maximize"
        >
          <svg viewBox="0 0 24 24" class="h-3 w-3" stroke="currentColor" stroke-width="1.75" fill="none">
            <rect x="4" y="4" width="16" height="16" rx="2" />
          </svg>
        </button>
        <button
          class="h-7 w-7 rounded-md flex items-center justify-center text-zinc-400 hover:text-rose-400 hover:bg-rose-500/10"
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

  <!-- Main Scrollable Homescreen Content -->
  <main class="relative z-10 flex-1 overflow-y-auto aether-scroll px-8 py-7">
    <div class="mx-auto max-w-6xl space-y-9">
      <!-- 1. Hero "Continue Watching" Strip -->
      {#if playerState.heroRecent}
        {@const hero = playerState.heroRecent}
        <section>
          <div class="mb-3 flex items-center justify-between">
            <h2 class="text-xs font-medium tracking-wide text-zinc-400">Continue Watching</h2>
            <span class="font-mono-tabular text-[11px] text-zinc-500">
              {formatRemaining(hero.positionSec, hero.durationSec)}
            </span>
          </div>

          <div
            class="group relative grid grid-cols-1 md:grid-cols-[360px_1fr] overflow-hidden rounded-2xl bg-[#111116]/90 hairline-border hover:border-white/[0.15] aether-transition"
          >
            <div class="relative aspect-video bg-zinc-950 overflow-hidden">
              {#if hero.thumbnailDataUrl}
                <img
                  src={hero.thumbnailDataUrl}
                  alt={hero.title}
                  class="h-full w-full object-cover group-hover:scale-[1.02] aether-transition"
                />
              {:else}
                <div class="flex h-full w-full items-center justify-center bg-gradient-to-br from-indigo-950/30 to-zinc-950">
                  <svg viewBox="0 0 24 24" class="h-10 w-10 text-zinc-600" fill="currentColor">
                    <path d="M8 5v14l11-7z" />
                  </svg>
                </div>
              {/if}
              <div class="absolute inset-x-0 bottom-0 h-1 bg-white/10">
                <div
                  class="h-full origin-left bg-[var(--accent)]"
                  style="width: {watchedPct(hero)}%;"
                ></div>
              </div>
            </div>

            <div class="flex flex-col justify-between p-6">
              <div>
                <div class="flex flex-wrap items-center gap-2 text-[11px] font-mono-tabular text-zinc-400">
                  <span class="rounded px-2 py-0.5 bg-white/[0.05] hairline-border text-zinc-200">
                    {hero.resolutionLabel || '4K'} • {hero.codecLabel || 'HEVC'} • {hero.hdrLabel || '10-bit'}
                  </span>
                  <span>{hero.folder}</span>
                </div>
                <h1 class="mt-3 text-xl font-semibold tracking-tight text-white line-clamp-1">
                  {hero.title}
                </h1>
                <p class="mt-1 font-mono-tabular text-xs text-zinc-400">
                  {formatTimecode(hero.positionSec)} / {formatTimecode(hero.durationSec)} ({watchedPct(hero)}%)
                </p>
              </div>

              <div class="mt-5 flex items-center gap-3">
                <button
                  class="inline-flex items-center gap-2 rounded-xl bg-[var(--accent)] px-4 py-2 text-xs font-semibold text-white hover:opacity-90 aether-transition"
                  onclick={() => playerState.openMedia(hero.path, true)}
                >
                  <svg viewBox="0 0 24 24" class="h-3.5 w-3.5" fill="currentColor">
                    <path d="M8 5v14l11-7z" />
                  </svg>
                  <span>Resume Playback</span>
                </button>
                <button
                  class="rounded-xl bg-white/[0.05] hover:bg-white/[0.09] hairline-border px-3.5 py-2 text-xs text-zinc-200 aether-transition"
                  onclick={() => (playerState.mediaInfoItem = hero)}
                >
                  Media Info
                </button>
              </div>
            </div>
          </div>
        </section>
      {:else}
        <!-- Clean Drag & Drop Empty Hero -->
        <section
          class="rounded-2xl bg-[#111116]/80 hairline-border p-10 text-center"
        >
          <div class="mx-auto flex h-12 w-12 items-center justify-center rounded-xl bg-indigo-500/15 hairline-border text-indigo-400">
            <svg viewBox="0 0 24 24" class="h-6 w-6" fill="none" stroke="currentColor" stroke-width="1.75">
              <path d="M21 15v4a2 2 0 0 1-2 2H5a2 2 0 0 1-2-2v-4M17 8l-5-5-5 5M12 3v12" />
            </svg>
          </div>
          <h1 class="mt-4 text-lg font-semibold tracking-tight text-zinc-100">
            Drop any video file here to start hardware-accelerated playback
          </h1>
          <p class="mt-1.5 text-xs text-zinc-400">
            Zero-copy D3D11VA pipeline • Keyframe hover thumbnails • Float32 5-band parametric EQ
          </p>
          <div class="mt-5 flex items-center justify-center gap-3">
            <button
              class="rounded-xl bg-[var(--accent)] px-4 py-2 text-xs font-semibold text-white hover:opacity-90"
              onclick={handleOpenFileClick}
            >
              Choose Local File
            </button>
            <button
              class="rounded-xl bg-white/[0.05] hover:bg-white/[0.09] hairline-border px-4 py-2 text-xs text-zinc-200"
              onclick={() => (playerState.commandPaletteOpen = true)}
            >
              Open LAN / Stream URL
            </button>
          </div>
        </section>
      {/if}

      <!-- 2. Time-Grouped Recents Grid -->
      {#each groupedRecents as group}
        <section>
          <h2 class="mb-3 text-xs font-medium tracking-wide text-zinc-400">{group.label}</h2>
          <div class="grid grid-cols-1 sm:grid-cols-2 lg:grid-cols-4 gap-4">
            {#each group.items as item (item.path)}
              <div
                class="group relative flex flex-col overflow-hidden rounded-xl bg-[#111116]/80 hairline-border hover:border-white/[0.16] cursor-pointer aether-transition"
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
                      class="h-full w-full object-cover group-hover:scale-[1.02] aether-transition"
                    />
                  {:else}
                    <div class="flex h-full w-full items-center justify-center text-zinc-700">
                      <svg viewBox="0 0 24 24" class="h-7 w-7" fill="currentColor">
                        <path d="M8 5v14l11-7z" />
                      </svg>
                    </div>
                  {/if}

                  <div class="absolute top-2 right-2 flex items-center gap-1.5">
                    {#if item.pinned}
                      <span class="rounded-md bg-black/70 px-1.5 py-0.5 text-[10px] text-indigo-300 hairline-border">
                        Pinned
                      </span>
                    {/if}
                    <span class="rounded-md bg-black/70 px-1.5 py-0.5 font-mono-tabular text-[10px] text-zinc-200 hairline-border">
                      {watchedPct(item)}%
                    </span>
                  </div>

                  <!-- Hover Progress Scrubber Bar -->
                  <div class="absolute inset-x-0 bottom-0 h-1 bg-white/15">
                    <div
                      class="h-full bg-[var(--accent)]"
                      style="width: {hoverScrub?.path === item.path ? hoverScrub.pct : watchedPct(item)}%;"
                    ></div>
                  </div>
                </div>

                <div class="p-3">
                  <div class="text-[13px] font-medium text-zinc-100 truncate">{item.title}</div>
                  <div class="mt-1 flex items-center justify-between text-[11px] font-mono-tabular text-zinc-500">
                    <span class="truncate">{item.codecLabel || 'Video'}</span>
                    <span>{formatRemaining(item.positionSec, item.durationSec)}</span>
                  </div>
                </div>
              </div>
            {/each}
          </div>
        </section>
      {/each}

      <!-- 3. Smart Local Library & Folder Watchlist -->
      <section>
        <div class="mb-3 flex items-center justify-between">
          <h2 class="text-xs font-medium tracking-wide text-zinc-400">
            Smart Local Library & Folder Watchlist
          </h2>
          <button
            class="rounded-lg bg-white/[0.04] hover:bg-white/[0.08] hairline-border px-2.5 py-1 text-[11px] text-zinc-200"
            onclick={handlePinFolder}
          >
            + Pin Folder
          </button>
        </div>

        {#if playerState.folders.length === 0}
          <div class="rounded-xl bg-[#111116]/60 hairline-border p-5 flex items-center justify-between">
            <div class="text-xs text-zinc-400">
              Pin folders like Movies, Anime, or Lectures for automatic sequential episode detection.
            </div>
            <button
              class="rounded-lg bg-white/[0.06] hover:bg-white/[0.1] px-3 py-1.5 text-xs text-zinc-200"
              onclick={handlePinFolder}
            >
              Add Folder
            </button>
          </div>
        {:else}
          <div class="grid grid-cols-1 md:grid-cols-2 gap-4">
            {#each playerState.folders as folder (folder.path)}
              <div class="rounded-xl bg-[#111116]/80 hairline-border p-4">
                <div class="flex items-center justify-between pb-3 border-b border-white/[0.07]">
                  <div>
                    <div class="text-sm font-medium text-zinc-100">{folder.label}</div>
                    <div class="text-[11px] font-mono-tabular text-zinc-500 truncate max-w-xs">
                      {folder.path} • {folder.fileCount} files
                    </div>
                  </div>
                  <button
                    class="text-[11px] text-zinc-500 hover:text-rose-400"
                    onclick={async () => {
                      await bridge.unpinLibraryFolder(folder.path);
                      await playerState.refreshLibrary();
                    }}
                  >
                    Unpin
                  </button>
                </div>

                <div class="mt-2.5 max-h-40 overflow-y-auto aether-scroll space-y-1">
                  {#each folder.files.slice(0, 12) as file}
                    <button
                      class="w-full flex items-center justify-between rounded-lg px-2.5 py-1.5 text-left text-xs hover:bg-white/[0.06] text-zinc-200"
                      onclick={() => playerState.openMedia(file.path, true)}
                    >
                      <span class="truncate pr-2">{file.title}</span>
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
