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

  const subTracks = $derived(playerState.snapshot.tracks.filter((t) => t.trackType === 'sub'));

  function update<K extends keyof AppConfig['subtitles']>(key: K, val: AppConfig['subtitles'][K]) {
    const next = cloneConfig(draft);
    next.subtitles[key] = val;
    onCommit(next);
  }
</script>

<div class="space-y-5">
  <div class="flex items-start justify-between gap-4">
    <div>
      <h3 class="text-sm font-semibold text-white">Subtitles & Styling</h3>
      <p class="text-xs text-zinc-400">Dual-subtitle tracks, libass override, typography, and real-time sync.</p>
    </div>
    <button
      class="rounded-xl bg-white/[0.06] hover:bg-white/[0.11] hairline-border px-3 py-1.5 text-xs text-zinc-100"
      onclick={async () => {
        const p = await bridge.pickSubtitleFile();
        if (p) await bridge.loadExternalSubtitle(p);
      }}
    >
      Load .SRT / .ASS / .VTT
    </button>
  </div>

  <!-- Primary + Dual Secondary Subtitle Tracks -->
  <div class="grid grid-cols-1 md:grid-cols-2 gap-3">
    <div class="rounded-xl bg-white/[0.03] hairline-border p-3.5">
      <div class="text-[11px] font-medium text-zinc-400 mb-2">Primary Subtitle Track</div>
      <select
        value={draft.subtitles.primaryTrack}
        onchange={(e) => {
          const id = Number((e.currentTarget as HTMLSelectElement).value);
          update('primaryTrack', id);
          void bridge.setTrack('sub', id);
        }}
        class="w-full rounded-lg bg-[#09090B] hairline-border px-2.5 py-1.5 text-xs text-zinc-100 outline-none"
      >
        <option value={0}>Disabled</option>
        {#each subTracks as tr}
          <option value={tr.id}>{tr.title || `Track #${tr.id}`} ({tr.lang || tr.codec})</option>
        {/each}
      </select>
    </div>

    <div class="rounded-xl bg-white/[0.03] hairline-border p-3.5">
      <div class="text-[11px] font-medium text-zinc-400 mb-2">Dual-Subtitle Secondary Track</div>
      <select
        value={draft.subtitles.secondaryTrack}
        onchange={(e) => {
          const id = Number((e.currentTarget as HTMLSelectElement).value);
          update('secondaryTrack', id);
          void bridge.setSecondarySubtitle(id);
        }}
        class="w-full rounded-lg bg-[#09090B] hairline-border px-2.5 py-1.5 text-xs text-zinc-100 outline-none"
      >
        <option value={0}>None (Single Subtitle)</option>
        {#each subTracks as tr}
          <option value={tr.id}>{tr.title || `Track #${tr.id}`} ({tr.lang || tr.codec})</option>
        {/each}
      </select>
    </div>
  </div>

  <label class="flex items-center justify-between rounded-xl bg-white/[0.03] hairline-border px-4 py-3 cursor-pointer">
    <div>
      <div class="text-xs font-medium text-zinc-100">Override ASS/SSA Styling (`libass` Force)</div>
      <div class="text-[11px] text-zinc-400">Apply AetherPlay typography & colors to styled anime/ASS subtitles</div>
    </div>
    <input
      type="checkbox"
      checked={draft.subtitles.libassOverride}
      onchange={(e) => update('libassOverride', (e.currentTarget as HTMLInputElement).checked)}
      class="accent-[var(--accent)] h-4 w-4"
    />
  </label>

  <!-- Typography & Colors -->
  <div class="rounded-xl bg-white/[0.03] hairline-border p-4 grid grid-cols-1 sm:grid-cols-2 gap-3.5">
    <div>
      <div class="text-[11px] text-zinc-400 mb-1">Font Family</div>
      <select
        value={draft.subtitles.fontFamily}
        onchange={(e) => update('fontFamily', (e.currentTarget as HTMLSelectElement).value)}
        class="w-full rounded-lg bg-[#09090B] hairline-border px-2.5 py-1.5 text-xs text-zinc-100 outline-none"
      >
        <option value="Plus Jakarta Sans">Plus Jakarta Sans</option>
        <option value="Geist">Geist</option>
        <option value="Segoe UI">Segoe UI</option>
        <option value="Arial">Arial</option>
      </select>
    </div>

    <div>
      <div class="text-[11px] text-zinc-400 mb-1">Text Color</div>
      <div class="flex items-center gap-2">
        <input
          type="color"
          value={draft.subtitles.textColor}
          oninput={(e) => update('textColor', (e.currentTarget as HTMLInputElement).value)}
          class="h-8 w-10 rounded bg-transparent border-0 cursor-pointer"
        />
        <span class="font-mono-tabular text-xs text-zinc-300">{draft.subtitles.textColor}</span>
      </div>
    </div>

    <div>
      <div class="flex justify-between text-[11px] text-zinc-400 mb-1">
        <span>Font Size</span>
        <span class="font-mono-tabular">{draft.subtitles.fontSize} px</span>
      </div>
      <input
        type="range"
        min="20"
        max="72"
        step="2"
        value={draft.subtitles.fontSize}
        oninput={(e) => update('fontSize', Number((e.currentTarget as HTMLInputElement).value))}
        class="aether-range w-full"
      />
    </div>

    <div>
      <div class="flex justify-between text-[11px] text-zinc-400 mb-1">
        <span>Font Weight</span>
        <span class="font-mono-tabular">{draft.subtitles.fontWeight}</span>
      </div>
      <input
        type="range"
        min="400"
        max="800"
        step="100"
        value={draft.subtitles.fontWeight}
        oninput={(e) => update('fontWeight', Number((e.currentTarget as HTMLInputElement).value))}
        class="aether-range w-full"
      />
    </div>

    <div>
      <div class="flex justify-between text-[11px] text-zinc-400 mb-1">
        <span>Outline Thickness</span>
        <span class="font-mono-tabular">{draft.subtitles.outlineThickness.toFixed(1)} px</span>
      </div>
      <input
        type="range"
        min="0"
        max="5"
        step="0.2"
        value={draft.subtitles.outlineThickness}
        oninput={(e) => update('outlineThickness', Number((e.currentTarget as HTMLInputElement).value))}
        class="aether-range w-full"
      />
    </div>

    <div>
      <div class="flex justify-between text-[11px] text-zinc-400 mb-1">
        <span>Drop Shadow Depth</span>
        <span class="font-mono-tabular">{draft.subtitles.shadowDepth.toFixed(1)} px</span>
      </div>
      <input
        type="range"
        min="0"
        max="5"
        step="0.2"
        value={draft.subtitles.shadowDepth}
        oninput={(e) => update('shadowDepth', Number((e.currentTarget as HTMLInputElement).value))}
        class="aether-range w-full"
      />
    </div>

    <div>
      <div class="flex justify-between text-[11px] text-zinc-400 mb-1">
        <span>Background Box Opacity</span>
        <span class="font-mono-tabular">{Math.round(draft.subtitles.boxOpacity * 100)}%</span>
      </div>
      <input
        type="range"
        min="0"
        max="1"
        step="0.05"
        value={draft.subtitles.boxOpacity}
        oninput={(e) => update('boxOpacity', Number((e.currentTarget as HTMLInputElement).value))}
        class="aether-range w-full"
      />
    </div>

    <div>
      <div class="flex justify-between text-[11px] text-zinc-400 mb-1">
        <span>Vertical Margin</span>
        <span class="font-mono-tabular">{draft.subtitles.verticalMarginPx} px</span>
      </div>
      <input
        type="range"
        min="0"
        max="160"
        step="4"
        value={draft.subtitles.verticalMarginPx}
        oninput={(e) => update('verticalMarginPx', Number((e.currentTarget as HTMLInputElement).value))}
        class="aether-range w-full"
      />
    </div>
  </div>

  <!-- Subtitle Sync Offset (Z/X ±50ms) -->
  <div class="rounded-xl bg-white/[0.03] hairline-border p-4 space-y-2.5">
    <div class="flex items-center justify-between">
      <div>
        <div class="text-xs font-medium text-zinc-100">Subtitle Sync Offset (Hotkeys: Z / X)</div>
        <div class="text-[11px] text-zinc-400">Adjust in-flight without re-demuxing subtitle track</div>
      </div>
      <span class="font-mono-tabular text-xs text-indigo-300">
        {draft.subtitles.syncOffsetMs >= 0 ? '+' : ''}{draft.subtitles.syncOffsetMs} ms
      </span>
    </div>
    <div class="flex items-center gap-2">
      <button
        class="rounded-lg bg-white/[0.05] hover:bg-white/[0.1] hairline-border px-2.5 py-1 font-mono-tabular text-xs"
        onclick={() => {
          const nextMs = draft.subtitles.syncOffsetMs - 50;
          update('syncOffsetMs', nextMs);
          void playerState.setSubDelay(nextMs);
        }}
      >
        -50 ms (Z)
      </button>
      <input
        type="range"
        min="-5000"
        max="5000"
        step="50"
        value={draft.subtitles.syncOffsetMs}
        oninput={(e) => {
          const ms = Number((e.currentTarget as HTMLInputElement).value);
          update('syncOffsetMs', ms);
          void playerState.setSubDelay(ms);
        }}
        class="aether-range flex-1"
      />
      <button
        class="rounded-lg bg-white/[0.05] hover:bg-white/[0.1] hairline-border px-2.5 py-1 font-mono-tabular text-xs"
        onclick={() => {
          const nextMs = draft.subtitles.syncOffsetMs + 50;
          update('syncOffsetMs', nextMs);
          void playerState.setSubDelay(nextMs);
        }}
      >
        +50 ms (X)
      </button>
    </div>
  </div>
</div>
