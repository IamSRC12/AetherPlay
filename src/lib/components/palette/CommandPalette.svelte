<script lang="ts">
  import { playerState } from '$lib/stores/playerState.svelte';
  import { bridge, isTauriRuntime } from '$lib/stores/tauriBridge';
  import type { SettingsTabId } from '$lib/types/player';

  let query = $state('');
  let streamInput = $state('');
  let errorMsg = $state<string | null>(null);
  let searchEl: HTMLInputElement | undefined = $state();

  $effect(() => {
    searchEl?.focus();
  });

  const settingsEntries: { label: string; tab: SettingsTabId; keywords: string }[] = [
    { label: 'Playback, Speed & Sleep Timer', tab: 'playback', keywords: 'speed resume boost loop sleep shutdown' },
    { label: 'Video & Hardware GPU (D3D11VA / HDR)', tab: 'video', keywords: 'd3d11va qsv dxva2 scaler tonemap shader brightness contrast' },
    { label: 'Audio & 5-Band Parametric EQ (200% Boost)', tab: 'audio', keywords: 'wasapi volume boost 200 eq equalizer limiter sync' },
    { label: 'Subtitles, Dual Sub & libass Styling', tab: 'subtitles', keywords: 'subtitle font outline sync delay srt ass' },
    { label: 'Appearance, Mica, Theme & Screenshots', tab: 'appearance', keywords: 'oled obsidian mica accent glow osd screenshot' },
    { label: 'Shortcuts, Mouse Wheel & Screen Lock', tab: 'shortcuts', keywords: 'hotkey keybind gesture wheel lock tab' },
    { label: 'Network Buffer, DLNA & Config Export', tab: 'network', keywords: 'lan smb dlna cache incognito export import' }
  ];

  const filteredSettings = $derived(
    settingsEntries.filter((s) => {
      const q = query.trim().toLowerCase();
      if (!q) return true;
      return s.label.toLowerCase().includes(q) || s.keywords.includes(q);
    })
  );

  const filteredRecents = $derived(
    playerState.recents
      .filter((r) => !query.trim() || r.title.toLowerCase().includes(query.trim().toLowerCase()))
      .slice(0, 5)
  );

  async function launchUrl(raw: string) {
    const clean = raw.trim();
    if (!clean) {
      errorMsg = 'Enter a file path or HTTP/SMB/HLS/DLNA URL.';
      return;
    }
    try {
      errorMsg = null;
      await playerState.openMedia(clean, false);
      playerState.commandPaletteOpen = false;
    } catch (err) {
      errorMsg = String(err);
    }
  }

  async function pasteClipboardUrl() {
    try {
      const clip = await navigator.clipboard.readText();
      streamInput = clip.trim();
      if (streamInput) await launchUrl(streamInput);
    } catch {
      errorMsg = 'Clipboard permission unavailable; paste directly into the field.';
    }
  }

  async function pickLocalFile() {
    if (isTauriRuntime()) {
      const path = await bridge.pickVideoFile();
      if (path) {
        await playerState.openMedia(path, true);
        playerState.commandPaletteOpen = false;
      }
    }
  }
</script>

<div
  class="fixed inset-0 z-50 flex items-start justify-center pt-[12vh] bg-black/55"
  onclick={() => (playerState.commandPaletteOpen = false)}
  onkeydown={(e) => e.key === 'Escape' && (playerState.commandPaletteOpen = false)}
  role="dialog"
  aria-modal="true"
  tabindex="-1"
>
  <div
    class="w-full max-w-2xl overflow-hidden rounded-2xl bg-[#111116]/95 aether-blur hairline-border-strong shadow-2xl aether-transition"
    onclick={(e) => e.stopPropagation()}
    role="presentation"
  >
    <div class="flex items-center gap-3 border-b border-white/[0.07] px-4 py-3.5">
      <svg viewBox="0 0 24 24" class="h-4 w-4 text-indigo-400 shrink-0" fill="none" stroke="currentColor" stroke-width="1.75">
        <circle cx="11" cy="11" r="7" />
        <path d="m20 20-3.5-3.5" />
      </svg>
      <input
        bind:this={searchEl}
        bind:value={query}
        type="text"
        placeholder="Search settings, recent files, or type a network stream URL…"
        class="w-full bg-transparent text-sm text-zinc-100 placeholder:text-zinc-500 outline-none"
      />
      <kbd class="rounded px-1.5 py-0.5 text-[10px] font-mono-tabular text-zinc-400 bg-white/[0.05] hairline-border">
        ESC
      </kbd>
    </div>

    <!-- Direct Stream / URL / Clipboard Launcher -->
    <div class="border-b border-white/[0.07] p-4 bg-white/[0.02]">
      <div class="text-[11px] font-medium text-zinc-400 mb-2">
        Open Network Stream / Local LAN / SMB / DLNA / HLS (M3U8)
      </div>
      <div class="flex items-center gap-2">
        <input
          bind:value={streamInput}
          type="text"
          placeholder="https://…/stream.m3u8 or \\server\media\film.mkv or smb://…"
          class="flex-1 rounded-xl bg-black/45 hairline-border px-3 py-2 text-xs font-mono-tabular text-zinc-100 placeholder:text-zinc-600 outline-none focus:border-indigo-500"
          onkeydown={(e) => e.key === 'Enter' && launchUrl(streamInput)}
        />
        <button
          class="rounded-xl bg-white/[0.06] hover:bg-white/[0.1] hairline-border px-3 py-2 text-xs text-zinc-200"
          onclick={pasteClipboardUrl}
        >
          Paste URL
        </button>
        <button
          class="rounded-xl bg-[var(--accent)] px-3.5 py-2 text-xs font-semibold text-white hover:opacity-90"
          onclick={() => launchUrl(streamInput)}
        >
          Play Stream
        </button>
      </div>
      {#if errorMsg}
        <p class="mt-2 text-[11px] text-rose-400">{errorMsg}</p>
      {/if}
    </div>

    <div class="max-h-80 overflow-y-auto aether-scroll p-2 space-y-3">
      <!-- Quick Actions -->
      <div>
        <div class="px-2.5 py-1 text-[11px] font-medium text-zinc-500">Quick Actions</div>
        <button
          class="w-full flex items-center justify-between rounded-xl px-3 py-2 text-xs text-zinc-200 hover:bg-white/[0.06]"
          onclick={pickLocalFile}
        >
          <span>Browse Local Video or Audio File…</span>
          <span class="font-mono-tabular text-[11px] text-zinc-500">D3D11VA / Studio</span>
        </button>
        <button
          class="w-full flex items-center justify-between rounded-xl px-3 py-2 text-xs text-zinc-200 hover:bg-white/[0.06]"
          onclick={async () => {
            const folder = await bridge.pickFolder();
            if (folder) {
              await bridge.pinLibraryFolder(folder);
              await playerState.refreshLibrary();
              playerState.commandPaletteOpen = false;
            }
          }}
        >
          <span>Pin Local Media Folder to Library</span>
          <span class="font-mono-tabular text-[11px] text-zinc-500">Watchlist</span>
        </button>
      </div>

      {#if filteredRecents.length > 0}
        <div>
          <div class="px-2.5 py-1 text-[11px] font-medium text-zinc-500">Recent Media</div>
          {#each filteredRecents as item}
            <button
              class="w-full flex items-center justify-between rounded-xl px-3 py-2 text-xs text-zinc-200 hover:bg-white/[0.06]"
              onclick={() => playerState.openMedia(item.path, true)}
            >
              <span class="truncate pr-3">{item.title}</span>
              <span class="font-mono-tabular text-[11px] text-zinc-500">{item.codecLabel || 'Resume'}</span>
            </button>
          {/each}
        </div>
      {/if}

      <div>
        <div class="px-2.5 py-1 text-[11px] font-medium text-zinc-500">Jump to Settings</div>
        {#each filteredSettings as entry}
          <button
            class="w-full flex items-center justify-between rounded-xl px-3 py-2 text-xs text-zinc-200 hover:bg-white/[0.06]"
            onclick={() => {
              playerState.commandPaletteOpen = false;
              playerState.settingsTab = entry.tab;
              playerState.settingsOpen = true;
            }}
          >
            <span>{entry.label}</span>
            <span class="font-mono-tabular text-[11px] text-indigo-400">Open Tab</span>
          </button>
        {/each}
      </div>
    </div>
  </div>
</div>
