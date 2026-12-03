<script lang="ts">
  import TabAppearance from '$lib/components/settings/tabs/TabAppearance.svelte';
  import TabAudioEq from '$lib/components/settings/tabs/TabAudioEq.svelte';
  import TabNetworkSystem from '$lib/components/settings/tabs/TabNetworkSystem.svelte';
  import TabPlayback from '$lib/components/settings/tabs/TabPlayback.svelte';
  import TabShortcuts from '$lib/components/settings/tabs/TabShortcuts.svelte';
  import TabSubtitles from '$lib/components/settings/tabs/TabSubtitles.svelte';
  import TabVideoGpu from '$lib/components/settings/tabs/TabVideoGpu.svelte';
  import { playerState } from '$lib/stores/playerState.svelte';
  import type { AppConfig, SettingsTabId } from '$lib/types/player';

  let searchQuery = $state('');

  const tabs: { id: SettingsTabId; label: string; keywords: string }[] = [
    { id: 'playback', label: 'Playback & Behavior', keywords: 'resume next episode seek speed boost loop sleep shutdown' },
    { id: 'video', label: 'Video & Hardware GPU', keywords: 'd3d11va qsv dxva2 scaler hdr tonemap aspect rotate mirror zoom brightness contrast' },
    { id: 'audio', label: 'Audio & 5-Band EQ', keywords: 'wasapi shared exclusive volume boost 200 limiter night compressor eq preset pitch sync' },
    { id: 'subtitles', label: 'Subtitles & Styling', keywords: 'dual subtitle libass font size weight color outline shadow box margin sync srt ass' },
    { id: 'appearance', label: 'Appearance & Theme', keywords: 'oled obsidian mica accent glow osd timeout always on top snap screenshot' },
    { id: 'shortcuts', label: 'Shortcuts & Gestures', keywords: 'hotkey bind wheel double click screen lock tab frame step' },
    { id: 'network', label: 'Network & System', keywords: 'lan smb buffer dlna cache incognito export import config' }
  ];

  const matchingTabs = $derived.by(() => {
    const q = searchQuery.trim().toLowerCase();
    if (!q) return tabs;
    return tabs.filter((t) => t.label.toLowerCase().includes(q) || t.keywords.includes(q));
  });

  $effect(() => {
    if (searchQuery.trim() && matchingTabs.length > 0 && !matchingTabs.some((t) => t.id === playerState.settingsTab)) {
      playerState.settingsTab = matchingTabs[0].id;
    }
  });

  function commit(next: AppConfig) {
    void playerState.saveConfig(next);
  }
</script>

<div
  class="fixed inset-0 z-50 flex items-center justify-center bg-black/60 p-4 md:p-8"
  onclick={() => (playerState.settingsOpen = false)}
  onkeydown={(e) => e.key === 'Escape' && (playerState.settingsOpen = false)}
  role="dialog"
  aria-modal="true"
  tabindex="-1"
>
  <div
    class="flex h-[84vh] w-full max-w-5xl overflow-hidden rounded-2xl bg-[#111116]/95 aether-blur hairline-border-strong shadow-2xl aether-transition"
    onclick={(e) => e.stopPropagation()}
    role="presentation"
  >
    <!-- Left Navigation Rail -->
    <aside class="w-64 shrink-0 border-r border-white/[0.07] bg-black/30 p-4 flex flex-col">
      <div class="flex items-center justify-between pb-3">
        <span class="text-sm font-semibold tracking-tight text-white">Settings</span>
        <kbd class="rounded px-1.5 py-0.5 font-mono-tabular text-[10px] text-zinc-400 bg-white/[0.05] hairline-border">
          Ctrl+,
        </kbd>
      </div>

      <input
        bind:value={searchQuery}
        type="text"
        placeholder="Search all settings…"
        class="mb-3 w-full rounded-xl bg-white/[0.04] hairline-border px-3 py-1.5 text-xs text-zinc-100 placeholder:text-zinc-500 outline-none focus:border-indigo-500"
      />

      <nav class="flex-1 space-y-1 overflow-y-auto aether-scroll">
        {#each matchingTabs as tab (tab.id)}
          <button
            class="w-full text-left rounded-xl px-3 py-2 text-xs font-medium aether-transition {playerState.settingsTab === tab.id
              ? 'bg-[var(--accent)] text-white'
              : 'text-zinc-300 hover:bg-white/[0.06] hover:text-white'}"
            onclick={() => (playerState.settingsTab = tab.id)}
          >
            {tab.label}
          </button>
        {/each}
      </nav>

      <div class="pt-3 border-t border-white/[0.07] text-[11px] font-mono-tabular text-zinc-500">
        AetherPlay v1.0 • D3D11VA
      </div>
    </aside>

    <!-- Right Tab Body -->
    <section class="flex-1 flex flex-col min-w-0">
      <div class="flex items-center justify-end px-6 pt-4 pb-2 border-b border-white/[0.05]">
        <button
          class="rounded-lg px-2.5 py-1 text-xs text-zinc-400 hover:text-white hover:bg-white/[0.06]"
          onclick={() => (playerState.settingsOpen = false)}
        >
          Done (Esc)
        </button>
      </div>

      <div class="flex-1 overflow-y-auto aether-scroll p-6">
        {#if playerState.settingsTab === 'playback'}
          <TabPlayback draft={playerState.config} onCommit={commit} />
        {:else if playerState.settingsTab === 'video'}
          <TabVideoGpu draft={playerState.config} onCommit={commit} />
        {:else if playerState.settingsTab === 'audio'}
          <TabAudioEq draft={playerState.config} onCommit={commit} />
        {:else if playerState.settingsTab === 'subtitles'}
          <TabSubtitles draft={playerState.config} onCommit={commit} />
        {:else if playerState.settingsTab === 'appearance'}
          <TabAppearance draft={playerState.config} onCommit={commit} />
        {:else if playerState.settingsTab === 'shortcuts'}
          <TabShortcuts draft={playerState.config} onCommit={commit} />
        {:else if playerState.settingsTab === 'network'}
          <TabNetworkSystem draft={playerState.config} onCommit={commit} />
        {/if}
      </div>
    </section>
  </div>
</div>
