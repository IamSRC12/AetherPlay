<script lang="ts">
  import EqCurveEditor from '$lib/components/settings/EqCurveEditor.svelte';
  import { playerState } from '$lib/stores/playerState.svelte';
  import { cloneConfig, EQ_PRESETS } from '$lib/stores/tauriBridge';
  import type { AppConfig } from '$lib/types/player';

  let {
    draft,
    onCommit
  }: {
    draft: AppConfig;
    onCommit: (next: AppConfig) => void;
  } = $props();

  function update<K extends keyof AppConfig['audioEq']>(key: K, val: AppConfig['audioEq'][K]) {
    const next = cloneConfig(draft);
    next.audioEq[key] = val;
    onCommit(next);
  }

  function handleBandChange(index: number, gainDb: number, q: number) {
    const next = cloneConfig(draft);
    next.audioEq.eqEnabled = true;
    next.audioEq.eqPreset = 'Custom';
    next.audioEq.eqBands[index].gainDb = gainDb;
    next.audioEq.eqBands[index].q = q;
    onCommit(next);
  }
</script>

<div class="space-y-5">
  <div>
    <h3 class="text-sm font-semibold text-white">Audio & 5-Band Parametric EQ</h3>
    <p class="text-xs text-zinc-400">Float32 RBJ biquad filter bank, 200% software boost, and soft-knee tanh anti-clip limiter.</p>
  </div>

  <div class="grid grid-cols-1 md:grid-cols-2 gap-3">
    <div class="rounded-xl bg-white/[0.03] hairline-border p-3.5">
      <div class="text-[11px] font-medium text-zinc-400 mb-2">WASAPI Output Mode</div>
      <select
        value={draft.audioEq.outputMode}
        onchange={(e) =>
          update('outputMode', (e.currentTarget as HTMLSelectElement).value as AppConfig['audioEq']['outputMode'])}
        class="w-full rounded-lg bg-[#09090B] hairline-border px-2.5 py-1.5 text-xs text-zinc-100 outline-none"
      >
        <option value="wasapi-shared">WASAPI Shared (Default)</option>
        <option value="wasapi-exclusive">WASAPI Exclusive (Bit-Exact)</option>
      </select>
    </div>

    <div class="rounded-xl bg-white/[0.03] hairline-border p-3.5">
      <div class="text-[11px] font-medium text-zinc-400 mb-2">Channel Downmix</div>
      <select
        value={draft.audioEq.channelDownmix}
        onchange={(e) =>
          update('channelDownmix', (e.currentTarget as HTMLSelectElement).value as AppConfig['audioEq']['channelDownmix'])}
        class="w-full rounded-lg bg-[#09090B] hairline-border px-2.5 py-1.5 text-xs text-zinc-100 outline-none"
      >
        <option value="auto">Auto (Preserve Layout)</option>
        <option value="stereo">Stereo 2.0</option>
        <option value="mono">Mono 1.0</option>
        <option value="5.1">Surround 5.1</option>
      </select>
    </div>
  </div>

  <!-- Max Volume Boost & Limiter / Night Mode / Pitch -->
  <div class="rounded-xl bg-white/[0.03] hairline-border p-4 space-y-3">
    <div class="flex items-center justify-between">
      <div>
        <div class="text-xs font-medium text-zinc-100">Max Software Volume Boost Cap</div>
        <div class="text-[11px] text-zinc-400">Amplifies quiet dialogue up to 200% in float32 DSP</div>
      </div>
      <span class="font-mono-tabular text-xs text-indigo-300">{draft.audioEq.maxVolumeBoostPct}%</span>
    </div>
    <input
      type="range"
      min="100"
      max="200"
      step="10"
      value={draft.audioEq.maxVolumeBoostPct}
      oninput={(e) => update('maxVolumeBoostPct', Number((e.currentTarget as HTMLInputElement).value))}
      class="aether-range w-full"
    />

    <div class="grid grid-cols-1 sm:grid-cols-3 gap-2.5 pt-2 border-t border-white/[0.06]">
      <label class="flex items-center gap-2 text-xs text-zinc-200 cursor-pointer">
        <input
          type="checkbox"
          checked={draft.audioEq.softLimiter}
          onchange={(e) => update('softLimiter', (e.currentTarget as HTMLInputElement).checked)}
          class="accent-[var(--accent)]"
        />
        Soft-Knee Limiter
      </label>
      <label class="flex items-center gap-2 text-xs text-zinc-200 cursor-pointer">
        <input
          type="checkbox"
          checked={draft.audioEq.nightModeCompressor}
          onchange={(e) => update('nightModeCompressor', (e.currentTarget as HTMLInputElement).checked)}
          class="accent-[var(--accent)]"
        />
        Night Compressor
      </label>
      <label class="flex items-center gap-2 text-xs text-zinc-200 cursor-pointer">
        <input
          type="checkbox"
          checked={draft.audioEq.pitchCorrection}
          onchange={(e) => update('pitchCorrection', (e.currentTarget as HTMLInputElement).checked)}
          class="accent-[var(--accent)]"
        />
        Pitch Correction
      </label>
    </div>
  </div>

  <!-- Interactive 5-Band Parametric EQ -->
  <div class="space-y-3">
    <div class="flex flex-wrap items-center justify-between gap-2">
      <label class="flex items-center gap-2 text-xs font-semibold text-zinc-100 cursor-pointer">
        <input
          type="checkbox"
          checked={draft.audioEq.eqEnabled}
          onchange={(e) => update('eqEnabled', (e.currentTarget as HTMLInputElement).checked)}
          class="accent-[var(--accent)]"
        />
        Enable 5-Band Parametric EQ
      </label>

      <div class="flex flex-wrap gap-1.5">
        {#each Object.keys(EQ_PRESETS) as presetName}
          <button
            class="rounded-lg px-2.5 py-1 text-[11px] hairline-border {draft.audioEq.eqPreset === presetName
              ? 'bg-[var(--accent)] text-white border-transparent'
              : 'bg-white/[0.04] text-zinc-300 hover:bg-white/[0.08]'}"
            onclick={() => playerState.applyEqPreset(presetName)}
          >
            {presetName}
          </button>
        {/each}
      </div>
    </div>

    <EqCurveEditor
      bands={draft.audioEq.eqBands}
      enabled={draft.audioEq.eqEnabled}
      onBandChange={handleBandChange}
    />
  </div>

  <!-- Audio Sync Offset -->
  <div class="rounded-xl bg-white/[0.03] hairline-border p-4 space-y-2">
    <div class="flex items-center justify-between">
      <span class="text-xs font-medium text-zinc-100">Audio Sync Offset (25 ms steps)</span>
      <span class="font-mono-tabular text-xs text-indigo-300">
        {draft.audioEq.audioSyncOffsetMs >= 0 ? '+' : ''}{draft.audioEq.audioSyncOffsetMs} ms
      </span>
    </div>
    <input
      type="range"
      min="-5000"
      max="5000"
      step="25"
      value={draft.audioEq.audioSyncOffsetMs}
      oninput={(e) => {
        const ms = Number((e.currentTarget as HTMLInputElement).value);
        void playerState.setAudioDelay(ms);
      }}
      onchange={(e) => {
        const ms = Number((e.currentTarget as HTMLInputElement).value);
        update('audioSyncOffsetMs', ms);
      }}
      class="aether-range w-full"
    />
  </div>
</div>
