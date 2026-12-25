<script lang="ts">
  import { playerState } from '$lib/stores/playerState.svelte';
  import { bridge, cloneConfig } from '$lib/stores/tauriBridge';
  import type { AppConfig } from '$lib/types/player';

  let {
    draft,
    onCommit
  }: {
    draft: AppConfig;
    onCommit: (next: AppConfig) => void;
  } = $props();

  let cacheStats = $state<[number, number]>([0, 0]);
  let statusNotice = $state<{ message: string; isError: boolean } | null>(null);
  let importInputEl: HTMLInputElement | undefined = $state();

  $effect(() => {
    void bridge.getThumbCacheStats().then((s) => (cacheStats = s));
  });

  function update<K extends keyof AppConfig['networkSystem']>(
    key: K,
    val: AppConfig['networkSystem'][K]
  ) {
    const next = cloneConfig(draft);
    next.networkSystem[key] = val;
    onCommit(next);
  }

  async function handleExportConfig() {
    const json = await bridge.exportConfigJson();
    const blob = new Blob([json], { type: 'application/json' });
    const url = URL.createObjectURL(blob);
    const a = document.createElement('a');
    a.href = url;
    a.download = 'aetherplay-config.json';
    a.click();
    URL.revokeObjectURL(url);
    statusNotice = { message: 'Exported config.json', isError: false };
  }

  async function handleImportFile(e: Event) {
    const input = e.currentTarget as HTMLInputElement;
    const file = input.files?.[0];
    if (!file) return;
    try {
      const text = await file.text();
      const imported = await bridge.importConfigJson(text);
      playerState.config = imported;
      playerState.applyThemeVars();
      statusNotice = { message: 'Imported configuration successfully', isError: false };
    } catch (err) {
      statusNotice = {
        message: `Failed to import config: ${err instanceof Error ? err.message : String(err)}`,
        isError: true
      };
    } finally {
      input.value = '';
    }
  }
</script>

<input
  bind:this={importInputEl}
  type="file"
  accept=".json,application/json"
  class="hidden"
  onchange={handleImportFile}
/>

<div class="space-y-5">
  <div>
    <h3 class="text-sm font-semibold text-white">Network, Privacy & System</h3>
    <p class="text-xs text-zinc-400">LAN/SMB stream cache, DLNA discovery, incognito mode, and portable config backup.</p>
  </div>

  <!-- LAN / SMB Buffer Size -->
  <div class="rounded-xl bg-white/[0.03] hairline-border p-4 space-y-2">
    <div class="flex items-center justify-between">
      <div>
        <div class="text-xs font-medium text-zinc-100">LAN / SMB Stream Read-Ahead Buffer</div>
        <div class="text-[11px] text-zinc-400">Prevents stutters over Wi-Fi or SMB network shares</div>
      </div>
      <span class="font-mono-tabular text-xs text-indigo-300">{draft.networkSystem.lanBufferMb} MB</span>
    </div>
    <input
      type="range"
      min="8"
      max="512"
      step="8"
      value={draft.networkSystem.lanBufferMb}
      oninput={(e) => update('lanBufferMb', Number((e.currentTarget as HTMLInputElement).value))}
      class="aether-range w-full"
    />
  </div>

  <!-- Toggles -->
  <div class="space-y-2.5">
    <label class="flex items-center justify-between rounded-xl bg-white/[0.03] hairline-border px-4 py-3 cursor-pointer">
      <div>
        <div class="text-xs font-medium text-zinc-100">DLNA / Local Receiver Discovery (SSDP)</div>
        <div class="text-[11px] text-zinc-400">Scan local network renderers when opening the Cast menu</div>
      </div>
      <input
        type="checkbox"
        checked={draft.networkSystem.dlnaDiscovery}
        onchange={(e) => update('dlnaDiscovery', (e.currentTarget as HTMLInputElement).checked)}
        class="accent-[var(--accent)] h-4 w-4"
      />
    </label>

    <label class="flex items-center justify-between rounded-xl bg-white/[0.03] hairline-border px-4 py-3 cursor-pointer">
      <div>
        <div class="text-xs font-medium text-zinc-100">Incognito / Private Playback</div>
        <div class="text-[11px] text-zinc-400">Pause watch-history and resume-position recording to SQLite</div>
      </div>
      <input
        type="checkbox"
        checked={draft.networkSystem.incognitoMode}
        onchange={(e) => update('incognitoMode', (e.currentTarget as HTMLInputElement).checked)}
        class="accent-[var(--accent)] h-4 w-4"
      />
    </label>
  </div>

  <!-- Cache & Recents Maintenance -->
  <div class="rounded-xl bg-white/[0.03] hairline-border p-4 flex items-center justify-between">
    <div>
      <div class="text-xs font-medium text-zinc-100">Recents & Keyframe Thumbnail Cache</div>
      <div class="font-mono-tabular text-[11px] text-zinc-400">
        {cacheStats[0]} / {draft.networkSystem.maxThumbCacheEntries} entries • {(cacheStats[1] / (1024 * 1024)).toFixed(2)} MB RAM
      </div>
    </div>
    <button
      class="rounded-xl bg-rose-500/15 hover:bg-rose-500/25 hairline-border border-rose-500/30 px-3.5 py-1.5 text-xs text-rose-300"
      onclick={async () => {
        await bridge.clearRecentsAndCache();
        await playerState.refreshLibrary();
        cacheStats = await bridge.getThumbCacheStats();
        statusNotice = { message: 'Cleared recents and thumbnail cache', isError: false };
      }}
    >
      Clear History & Cache
    </button>
  </div>

  <!-- Portable config.json Import / Export -->
  <div class="rounded-xl bg-white/[0.03] hairline-border p-4 flex items-center justify-between">
    <div>
      <div class="text-xs font-medium text-zinc-100">Portable Configuration (`config.json`)</div>
      <div class="text-[11px] text-zinc-400">Backup or restore all 7 settings tabs, EQ curves, and hotkeys</div>
    </div>
    <div class="flex gap-2">
      <button
        class="rounded-xl bg-white/[0.06] hover:bg-white/[0.11] hairline-border px-3 py-1.5 text-xs text-zinc-200"
        onclick={() => importInputEl?.click()}
      >
        Import
      </button>
      <button
        class="rounded-xl bg-[var(--accent)] px-3.5 py-1.5 text-xs font-semibold text-white hover:opacity-90"
        onclick={handleExportConfig}
      >
        Export
      </button>
    </div>
  </div>

  {#if statusNotice}
    <div class="text-xs {statusNotice.isError ? 'text-rose-400' : 'text-emerald-400'}">
      {statusNotice.message}
    </div>
  {/if}
</div>
