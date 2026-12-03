<script lang="ts">
  import { cloneConfig } from '$lib/stores/tauriBridge';
  import type { AppConfig } from '$lib/types/player';

  let {
    draft,
    onCommit
  }: {
    draft: AppConfig;
    onCommit: (next: AppConfig) => void;
  } = $props();

  function update<K extends keyof AppConfig['videoGpu']>(key: K, val: AppConfig['videoGpu'][K]) {
    const next = cloneConfig(draft);
    next.videoGpu[key] = val;
    onCommit(next);
  }

  function resetShaders() {
    const next = cloneConfig(draft);
    next.videoGpu.brightness = 0;
    next.videoGpu.contrast = 0;
    next.videoGpu.saturation = 0;
    next.videoGpu.gamma = 0;
    next.videoGpu.hue = 0;
    next.videoGpu.zoomPercent = 100;
    next.videoGpu.panX = 0;
    next.videoGpu.panY = 0;
    onCommit(next);
  }
</script>

<div class="space-y-5">
  <div>
    <h3 class="text-sm font-semibold text-white">Video & Hardware GPU</h3>
    <p class="text-xs text-zinc-400">Zero-copy D3D11VA decoding, swapchain scalers, HDR tonemapping, and real-time color shaders.</p>
  </div>

  <div class="grid grid-cols-1 md:grid-cols-2 gap-3">
    <div class="rounded-xl bg-white/[0.03] hairline-border p-3.5">
      <div class="text-[11px] font-medium text-zinc-400 mb-2">Hardware Decoder</div>
      <select
        value={draft.videoGpu.hwDecoder}
        onchange={(e) => update('hwDecoder', (e.currentTarget as HTMLSelectElement).value as AppConfig['videoGpu']['hwDecoder'])}
        class="w-full rounded-lg bg-[#09090B] hairline-border px-2.5 py-1.5 text-xs text-zinc-100 outline-none"
      >
        <option value="d3d11va">D3D11VA Native (Zero-Copy)</option>
        <option value="qsv">Intel QuickSync (QSV)</option>
        <option value="dxva2">DXVA2 (D3D9)</option>
        <option value="sw">Software CPU Decode</option>
      </select>
    </div>

    <div class="rounded-xl bg-white/[0.03] hairline-border p-3.5">
      <div class="text-[11px] font-medium text-zinc-400 mb-2">Scaling Shader</div>
      <select
        value={draft.videoGpu.scaler}
        onchange={(e) => update('scaler', (e.currentTarget as HTMLSelectElement).value as AppConfig['videoGpu']['scaler'])}
        class="w-full rounded-lg bg-[#09090B] hairline-border px-2.5 py-1.5 text-xs text-zinc-100 outline-none"
      >
        <option value="bilinear">Bilinear (Fastest)</option>
        <option value="bicubic">Bicubic</option>
        <option value="lanczos">Lanczos</option>
        <option value="spline36">Spline36 (Sharpest)</option>
      </select>
    </div>

    <div class="rounded-xl bg-white/[0.03] hairline-border p-3.5">
      <div class="text-[11px] font-medium text-zinc-400 mb-2">HDR-to-SDR Tonemapping</div>
      <select
        value={draft.videoGpu.hdrTonemap}
        onchange={(e) => update('hdrTonemap', (e.currentTarget as HTMLSelectElement).value as AppConfig['videoGpu']['hdrTonemap'])}
        class="w-full rounded-lg bg-[#09090B] hairline-border px-2.5 py-1.5 text-xs text-zinc-100 outline-none"
      >
        <option value="bt.2390">BT.2390 (Reference EETF)</option>
        <option value="hable">Hable Filmic</option>
        <option value="reinhard">Reinhard</option>
      </select>
    </div>

    <div class="rounded-xl bg-white/[0.03] hairline-border p-3.5">
      <div class="text-[11px] font-medium text-zinc-400 mb-2">Aspect Ratio</div>
      <select
        value={draft.videoGpu.aspectRatio}
        onchange={(e) => update('aspectRatio', (e.currentTarget as HTMLSelectElement).value as AppConfig['videoGpu']['aspectRatio'])}
        class="w-full rounded-lg bg-[#09090B] hairline-border px-2.5 py-1.5 text-xs text-zinc-100 outline-none"
      >
        <option value="fit">Fit (Preserve AR)</option>
        <option value="fill">Fill / Crop</option>
        <option value="16:9">Force 16:9</option>
        <option value="21:9">Force 21:9 Ultrawide</option>
        <option value="4:3">Force 4:3</option>
      </select>
    </div>
  </div>

  <!-- Geometry: Rotation, Mirror, Deinterlace, Pan & Zoom -->
  <div class="rounded-xl bg-white/[0.03] hairline-border p-4 space-y-3">
    <div class="flex flex-wrap items-center justify-between gap-3">
      <div class="flex items-center gap-2">
        <span class="text-xs font-medium text-zinc-200">Rotation</span>
        {#each [0, 90, 180, 270] as deg}
          <button
            class="rounded-lg px-2.5 py-1 font-mono-tabular text-xs hairline-border {draft.videoGpu.rotationDeg === deg
              ? 'bg-[var(--accent)] text-white border-transparent'
              : 'bg-white/[0.04] text-zinc-300'}"
            onclick={() => update('rotationDeg', deg as 0 | 90 | 180 | 270)}
          >
            {deg}°
          </button>
        {/each}
      </div>

      <div class="flex items-center gap-4">
        <label class="flex items-center gap-2 text-xs text-zinc-200 cursor-pointer">
          <input
            type="checkbox"
            checked={draft.videoGpu.mirrorHorizontal}
            onchange={(e) => update('mirrorHorizontal', (e.currentTarget as HTMLInputElement).checked)}
            class="accent-[var(--accent)]"
          />
          Mirror Horizontal
        </label>
        <label class="flex items-center gap-2 text-xs text-zinc-200 cursor-pointer">
          <input
            type="checkbox"
            checked={draft.videoGpu.deinterlace}
            onchange={(e) => update('deinterlace', (e.currentTarget as HTMLInputElement).checked)}
            class="accent-[var(--accent)]"
          />
          Deinterlace
        </label>
      </div>
    </div>

    <div class="grid grid-cols-3 gap-3 pt-2 border-t border-white/[0.06]">
      <div>
        <div class="flex justify-between text-[11px] text-zinc-400 mb-1">
          <span>Zoom</span>
          <span class="font-mono-tabular">{draft.videoGpu.zoomPercent}%</span>
        </div>
        <input
          type="range"
          min="50"
          max="300"
          step="5"
          value={draft.videoGpu.zoomPercent}
          oninput={(e) => update('zoomPercent', Number((e.currentTarget as HTMLInputElement).value))}
          class="aether-range w-full"
        />
      </div>
      <div>
        <div class="flex justify-between text-[11px] text-zinc-400 mb-1">
          <span>Pan X</span>
          <span class="font-mono-tabular">{draft.videoGpu.panX.toFixed(2)}</span>
        </div>
        <input
          type="range"
          min="-1"
          max="1"
          step="0.05"
          value={draft.videoGpu.panX}
          oninput={(e) => update('panX', Number((e.currentTarget as HTMLInputElement).value))}
          class="aether-range w-full"
        />
      </div>
      <div>
        <div class="flex justify-between text-[11px] text-zinc-400 mb-1">
          <span>Pan Y</span>
          <span class="font-mono-tabular">{draft.videoGpu.panY.toFixed(2)}</span>
        </div>
        <input
          type="range"
          min="-1"
          max="1"
          step="0.05"
          value={draft.videoGpu.panY}
          oninput={(e) => update('panY', Number((e.currentTarget as HTMLInputElement).value))}
          class="aether-range w-full"
        />
      </div>
    </div>
  </div>

  <!-- Real-Time GPU Color Shader Adjustments -->
  <div class="rounded-xl bg-white/[0.03] hairline-border p-4 space-y-3">
    <div class="flex items-center justify-between">
      <span class="text-xs font-semibold text-zinc-100">Real-Time GPU Color Shaders</span>
      <button
        class="rounded-lg bg-white/[0.05] hover:bg-white/[0.1] hairline-border px-2.5 py-1 text-[11px] text-zinc-300"
        onclick={resetShaders}
      >
        Reset All
      </button>
    </div>
    <div class="grid grid-cols-1 sm:grid-cols-2 gap-3">
      {#each [
        { key: 'brightness', label: 'Brightness' },
        { key: 'contrast', label: 'Contrast' },
        { key: 'saturation', label: 'Saturation' },
        { key: 'gamma', label: 'Gamma' },
        { key: 'hue', label: 'Hue' }
      ] as item}
        {@const k = item.key as 'brightness' | 'contrast' | 'saturation' | 'gamma' | 'hue'}
        <div>
          <div class="flex justify-between text-[11px] text-zinc-400 mb-1">
            <span>{item.label}</span>
            <span class="font-mono-tabular">{draft.videoGpu[k]}</span>
          </div>
          <input
            type="range"
            min="-100"
            max="100"
            step="1"
            value={draft.videoGpu[k]}
            oninput={(e) => update(k, Number((e.currentTarget as HTMLInputElement).value))}
            class="aether-range w-full"
          />
        </div>
      {/each}
    </div>
  </div>
</div>
