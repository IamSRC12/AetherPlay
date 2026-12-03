<script lang="ts">
  import { bridge, cloneConfig, isTauriRuntime } from '$lib/stores/tauriBridge';
  import type { AppConfig } from '$lib/types/player';

  let {
    draft,
    onCommit
  }: {
    draft: AppConfig;
    onCommit: (next: AppConfig) => void;
  } = $props();

  const swatches = ['#6366F1', '#818CF8', '#38BDF8', '#10B981', '#F59E0B', '#F43F5E'];

  function update<K extends keyof AppConfig['appearance']>(key: K, val: AppConfig['appearance'][K]) {
    const next = cloneConfig(draft);
    next.appearance[key] = val;
    onCommit(next);
  }
</script>

<div class="space-y-5">
  <div>
    <h3 class="text-sm font-semibold text-white">Minimalist Appearance & Background</h3>
    <p class="text-xs text-zinc-400">Canvas surface material, adaptive glow, OSD behavior, and screenshot capture.</p>
  </div>

  <!-- Theme Surface -->
  <div class="rounded-xl bg-white/[0.03] hairline-border p-4 space-y-2.5">
    <div class="text-xs font-medium text-zinc-100">Window Surface Theme</div>
    <div class="grid grid-cols-3 gap-2">
      {#each [
        { id: 'oled', label: 'Pure OLED Black', hex: '#000000' },
        { id: 'obsidian', label: 'Obsidian Matte', hex: '#09090B' },
        { id: 'mica', label: 'Windows 11 Mica', hex: 'DWM Mica' }
      ] as t}
        <button
          class="rounded-xl p-3 text-left hairline-border aether-transition {draft.appearance.theme === t.id
            ? 'bg-indigo-500/20 border-indigo-500/50 text-white'
            : 'bg-white/[0.03] text-zinc-300 hover:bg-white/[0.07]'}"
          onclick={() => update('theme', t.id as AppConfig['appearance']['theme'])}
        >
          <div class="text-xs font-medium">{t.label}</div>
          <div class="mt-0.5 font-mono-tabular text-[10px] text-zinc-400">{t.hex}</div>
        </button>
      {/each}
    </div>
  </div>

  <!-- Accent Color Picker -->
  <div class="rounded-xl bg-white/[0.03] hairline-border p-4 flex items-center justify-between">
    <div>
      <div class="text-xs font-medium text-zinc-100">Accent Color</div>
      <div class="text-[11px] text-zinc-400">Scrubber bar, active toggles, and EQ curve stroke</div>
    </div>
    <div class="flex items-center gap-2">
      {#each swatches as hex}
        <button
          class="h-6 w-6 rounded-full border-2 transition-transform hover:scale-110 {draft.appearance.accentColor.toLowerCase() === hex.toLowerCase()
            ? 'border-white'
            : 'border-transparent'}"
          style="background: {hex};"
          onclick={() => update('accentColor', hex)}
          aria-label="Accent {hex}"
        ></button>
      {/each}
      <input
        type="color"
        value={draft.appearance.accentColor}
        oninput={(e) => update('accentColor', (e.currentTarget as HTMLInputElement).value)}
        class="h-7 w-7 rounded bg-transparent border-0 cursor-pointer"
      />
    </div>
  </div>

  <!-- Ambient Glow + Borderless Snapping -->
  <div class="space-y-2.5">
    <label class="flex items-center justify-between rounded-xl bg-white/[0.03] hairline-border px-4 py-3 cursor-pointer">
      <div>
        <div class="text-xs font-medium text-zinc-100">Adaptive Ambient Cinema Glow (2 Hz)</div>
        <div class="text-[11px] text-zinc-400">Disable for zero GPU corner-sampling cost on battery</div>
      </div>
      <input
        type="checkbox"
        checked={draft.appearance.ambientGlow}
        onchange={(e) => update('ambientGlow', (e.currentTarget as HTMLInputElement).checked)}
        class="accent-[var(--accent)] h-4 w-4"
      />
    </label>

    <label class="flex items-center justify-between rounded-xl bg-white/[0.03] hairline-border px-4 py-3 cursor-pointer">
      <div>
        <div class="text-xs font-medium text-zinc-100">Windows 11 Borderless Snapping</div>
        <div class="text-[11px] text-zinc-400">Preserve Aero Snap & FancyZones edge snapping on frameless window</div>
      </div>
      <input
        type="checkbox"
        checked={draft.appearance.borderlessSnapping}
        onchange={(e) => update('borderlessSnapping', (e.currentTarget as HTMLInputElement).checked)}
        class="accent-[var(--accent)] h-4 w-4"
      />
    </label>
  </div>

  <!-- OSD Timeout & Always-on-Top -->
  <div class="grid grid-cols-1 md:grid-cols-2 gap-3">
    <div class="rounded-xl bg-white/[0.03] hairline-border p-3.5 space-y-2">
      <div class="flex justify-between text-xs">
        <span class="font-medium text-zinc-100">OSD Auto-Hide Timeout</span>
        <span class="font-mono-tabular text-indigo-300">{draft.appearance.osdTimeoutSec}s</span>
      </div>
      <input
        type="range"
        min="1"
        max="5"
        step="1"
        value={draft.appearance.osdTimeoutSec}
        oninput={(e) => update('osdTimeoutSec', Number((e.currentTarget as HTMLInputElement).value))}
        class="aether-range w-full"
      />
    </div>

    <div class="rounded-xl bg-white/[0.03] hairline-border p-3.5">
      <div class="text-[11px] font-medium text-zinc-400 mb-2">Window Always-on-Top</div>
      <select
        value={draft.appearance.alwaysOnTop}
        onchange={(e) =>
          update('alwaysOnTop', (e.currentTarget as HTMLSelectElement).value as AppConfig['appearance']['alwaysOnTop'])}
        class="w-full rounded-lg bg-[#09090B] hairline-border px-2.5 py-1.5 text-xs text-zinc-100 outline-none"
      >
        <option value="never">Never</option>
        <option value="playing">While Playing</option>
        <option value="always">Always</option>
      </select>
    </div>
  </div>

  <!-- Screenshot Format & Directory -->
  <div class="rounded-xl bg-white/[0.03] hairline-border p-4 space-y-3">
    <div class="flex items-center justify-between">
      <span class="text-xs font-medium text-zinc-100">Clean Frame Screenshot Format</span>
      <div class="flex gap-1.5">
        {#each ['png', 'webp'] as fmt}
          <button
            class="rounded-lg px-3 py-1 font-mono-tabular text-xs uppercase hairline-border {draft.appearance.screenshotFormat === fmt
              ? 'bg-[var(--accent)] text-white border-transparent'
              : 'bg-white/[0.04] text-zinc-300'}"
            onclick={() => update('screenshotFormat', fmt as 'png' | 'webp')}
          >
            {fmt}
          </button>
        {/each}
      </div>
    </div>

    <div class="flex items-center gap-2">
      <input
        type="text"
        value={draft.appearance.screenshotDir}
        onchange={(e) => update('screenshotDir', (e.currentTarget as HTMLInputElement).value)}
        class="flex-1 rounded-lg bg-[#09090B] hairline-border px-3 py-1.5 font-mono-tabular text-xs text-zinc-200 outline-none"
      />
      {#if isTauriRuntime()}
        <button
          class="rounded-lg bg-white/[0.06] hover:bg-white/[0.1] hairline-border px-3 py-1.5 text-xs text-zinc-200"
          onclick={async () => {
            const folder = await bridge.pickFolder();
            if (folder) update('screenshotDir', folder);
          }}
        >
          Browse
        </button>
      {/if}
    </div>
  </div>
</div>
