<script lang="ts">
  import { bridge } from '$lib/stores/tauriBridge';
  import type { EqBandConfig } from '$lib/types/player';

  let {
    bands,
    enabled,
    onBandChange
  }: {
    bands: EqBandConfig[];
    enabled: boolean;
    onBandChange: (index: number, gainDb: number, q: number) => void;
  } = $props();

  let curvePoints = $state<[number, number][]>([]);

  $effect(() => {
    const snapshotBands = bands.map((b) => ({ ...b }));
    void bridge.getEqCurve(snapshotBands).then((pts) => {
      curvePoints = pts;
    });
  });

  const width = 520;
  const height = 150;
  const minLog = Math.log10(20);
  const maxLog = Math.log10(20000);

  function xForFreq(freq: number): number {
    const t = (Math.log10(Math.max(20, Math.min(20000, freq))) - minLog) / (maxLog - minLog);
    return 14 + t * (width - 28);
  }

  function yForDb(db: number): number {
    const clamped = Math.max(-12, Math.min(12, db));
    return height / 2 - (clamped / 12) * (height / 2 - 14);
  }

  const svgPath = $derived.by(() => {
    if (curvePoints.length === 0) return `M 14 ${height / 2} L ${width - 14} ${height / 2}`;
    return curvePoints
      .map(([f, db], i) => `${i === 0 ? 'M' : 'L'} ${xForFreq(f).toFixed(1)} ${yForDb(enabled ? db : 0).toFixed(1)}`)
      .join(' ');
  });

  const areaPath = $derived.by(() => {
    const base = yForDb(0).toFixed(1);
    return `${svgPath} L ${width - 14} ${base} L 14 ${base} Z`;
  });
</script>

<div class="rounded-xl bg-black/40 hairline-border p-3">
  <svg viewBox="0 0 {width} {height}" class="w-full h-36 overflow-visible">
    <!-- Frequency Grid -->
    {#each [50, 100, 250, 1000, 4000, 12000] as gf}
      {@const gx = xForFreq(gf)}
      <line x1={gx} y1="10" x2={gx} y2={height - 14} stroke="rgba(255,255,255,0.06)" stroke-width="1" />
      <text x={gx} y={height - 2} text-anchor="middle" fill="#71717A" font-size="9" font-family="JetBrains Mono">
        {gf >= 1000 ? `${gf / 1000}k` : gf}
      </text>
    {/each}

    <!-- 0 dB center axis -->
    <line x1="14" y1={yForDb(0)} x2={width - 14} y2={yForDb(0)} stroke="rgba(255,255,255,0.12)" stroke-dasharray="3 3" />

    <!-- Fill & Response Curve -->
    <path d={areaPath} fill={enabled ? 'rgba(99, 102, 241, 0.14)' : 'rgba(255,255,255,0.03)'} />
    <path
      d={svgPath}
      fill="none"
      stroke={enabled ? 'var(--accent)' : '#52525B'}
      stroke-width="2"
      stroke-linecap="round"
    />

    <!-- Band Control Handles -->
    {#each bands as band (band.id)}
      {@const bx = xForFreq(band.freqHz)}
      {@const by = yForDb(enabled ? band.gainDb : 0)}
      <circle
        cx={bx}
        cy={by}
        r="5"
        fill="#FFFFFF"
        stroke={enabled ? 'var(--accent)' : '#52525B'}
        stroke-width="2"
      />
      <text
        x={bx}
        y={by - 9}
        text-anchor="middle"
        fill="#D4D4D8"
        font-size="9"
        font-family="JetBrains Mono"
      >
        {band.gainDb >= 0 ? `+${band.gainDb.toFixed(1)}` : band.gainDb.toFixed(1)}
      </text>
      <title>{band.label} ({band.freqHz} Hz)</title>
    {/each}
  </svg>

  <!-- 5-Band Sliders + Q Factors -->
  <div class="mt-3 grid grid-cols-5 gap-2.5">
    {#each bands as band, i (band.id)}
      <div class="rounded-lg bg-white/[0.03] hairline-border p-2 flex flex-col items-center gap-1.5">
        <span class="text-[10px] font-medium text-zinc-300 truncate max-w-full">{band.label}</span>
        <span class="font-mono-tabular text-[10px] text-zinc-500">
          {band.freqHz >= 1000 ? `${band.freqHz / 1000} kHz` : `${band.freqHz} Hz`}
        </span>
        <input
          type="range"
          min="-12"
          max="12"
          step="0.5"
          value={band.gainDb}
          oninput={(e) => onBandChange(i, Number((e.currentTarget as HTMLInputElement).value), band.q)}
          class="aether-range w-full"
        />
        <span class="font-mono-tabular text-[10px] text-indigo-300">
          {band.gainDb >= 0 ? '+' : ''}{band.gainDb.toFixed(1)} dB
        </span>
        <div class="flex items-center gap-1 w-full">
          <span class="text-[9px] text-zinc-500">Q</span>
          <input
            type="range"
            min="0.3"
            max="4.0"
            step="0.1"
            value={band.q}
            oninput={(e) => onBandChange(i, band.gainDb, Number((e.currentTarget as HTMLInputElement).value))}
            class="aether-range w-full"
          />
        </div>
      </div>
    {/each}
  </div>
</div>
