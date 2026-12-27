<script lang="ts">
  import { playerState } from '$lib/stores/playerState.svelte';
  import { bridge, cloneConfig } from '$lib/stores/tauriBridge';

  let {
    onClose,
    onOpenAllSettings
  }: {
    onClose: () => void;
    onOpenAllSettings: () => void;
  } = $props();

  const audioTracks = $derived(
    playerState.snapshot.tracks.filter((t) => t.trackType === 'audio')
  );
  const subTracks = $derived(
    playerState.snapshot.tracks.filter((t) => t.trackType === 'sub')
  );

  const speedChoices = [0.5, 0.75, 1.0, 1.25, 1.5, 2.0];
  const decoders: { id: 'd3d11va' | 'qsv' | 'dxva2' | 'sw'; label: string }[] = [
    { id: 'd3d11va', label: 'D3D11VA Native (Zero-Copy)' },
    { id: 'qsv', label: 'Intel QuickSync' },
    { id: 'dxva2', label: 'DXVA2' },
    { id: 'sw', label: 'Software CPU' }
  ];

  async function selectDecoder(id: 'd3d11va' | 'qsv' | 'dxva2' | 'sw') {
    const next = cloneConfig(playerState.config);
    next.videoGpu.hwDecoder = id;
    await playerState.saveConfig(next);
    playerState.showToast(`Decoder: ${id.toUpperCase()}`);
  }
</script>

<div
  class="absolute bottom-20 right-5 z-40 w-80 rounded-2xl bg-[#111116]/95 aether-blur hairline-border-strong p-3.5 shadow-2xl aether-transition"
  onclick={(e) => e.stopPropagation()}
  onkeydown={(e) => e.key === 'Escape' && onClose()}
  role="dialog"
  tabindex="-1"
>
  <div class="flex items-center justify-between pb-2.5 border-b border-white/[0.07]">
    <span class="text-xs font-semibold text-zinc-100">Quick Playback Controls</span>
    <button class="text-[11px] text-zinc-400 hover:text-white" onclick={onClose}>Close</button>
  </div>

  <div class="mt-3 space-y-3.5 max-h-[60vh] overflow-y-auto aether-scroll pr-0.5">
    <!-- Quality / Hardware Decoder -->
    <div>
      <div class="text-[11px] font-medium text-zinc-400 mb-1.5">Quality / Decoder</div>
      <div class="grid grid-cols-2 gap-1.5">
        {#each decoders as dec}
          <button
            class="rounded-lg px-2.5 py-1.5 text-left text-[11px] hairline-border aether-transition {playerState.config.videoGpu.hwDecoder === dec.id
              ? 'bg-[var(--accent)] text-white border-transparent'
              : 'bg-white/[0.03] text-zinc-300 hover:bg-white/[0.07]'}"
            onclick={() => selectDecoder(dec.id)}
          >
            {dec.label}
          </button>
        {/each}
      </div>
    </div>

    <!-- Playback Speed -->
    <div>
      <div class="flex items-center justify-between text-[11px] font-medium text-zinc-400 mb-1.5">
        <span>Speed</span>
        <span class="font-mono-tabular text-zinc-200">{playerState.snapshot.speed.toFixed(2)}x</span>
      </div>
      <div class="grid grid-cols-6 gap-1">
        {#each speedChoices as sp}
          <button
            class="rounded-lg py-1 font-mono-tabular text-[11px] hairline-border {Math.abs(playerState.snapshot.speed - sp) < 0.02
              ? 'bg-[var(--accent)] text-white border-transparent'
              : 'bg-white/[0.03] text-zinc-300 hover:bg-white/[0.07]'}"
            onclick={() => playerState.setSpeed(sp)}
          >
            {sp}x
          </button>
        {/each}
      </div>
    </div>

    <!-- Audio Track -->
    <div>
      <div class="text-[11px] font-medium text-zinc-400 mb-1.5">Audio Track</div>
      {#if audioTracks.length === 0}
        <div class="text-[11px] text-zinc-500">Default stream audio</div>
      {:else}
        <div class="space-y-1">
          {#each audioTracks as tr}
            <button
              class="w-full flex items-center justify-between rounded-lg px-2.5 py-1.5 text-[11px] hairline-border {tr.selected
                ? 'bg-indigo-500/20 text-indigo-200 border-indigo-500/40'
                : 'bg-white/[0.03] text-zinc-300 hover:bg-white/[0.07]'}"
              onclick={() => {
                void bridge.setTrack('audio', tr.id);
                playerState.showToast(`Audio: ${tr.title || tr.lang || `Track #${tr.id}`}`);
              }}
            >
              <span class="truncate">{tr.title || `Audio #${tr.id}`}</span>
              <span class="font-mono-tabular text-[10px] text-zinc-400 uppercase">{tr.lang || tr.codec}</span>
            </button>
          {/each}
        </div>
      {/if}
    </div>

    <!-- Subtitles / CC -->
    <div>
      <div class="flex items-center justify-between text-[11px] font-medium text-zinc-400 mb-1.5">
        <span>Subtitles / CC</span>
        <button
          class="text-indigo-400 hover:text-indigo-300"
          onclick={async () => {
            const p = await bridge.pickSubtitleFile();
            if (p) await bridge.loadExternalSubtitle(p);
          }}
        >
          + Load File
        </button>
      </div>
      <div class="space-y-1">
        <button
          class="w-full flex items-center justify-between rounded-lg px-2.5 py-1.5 text-[11px] hairline-border {!subTracks.some((t) => t.selected)
            ? 'bg-indigo-500/20 text-indigo-200 border-indigo-500/40'
            : 'bg-white/[0.03] text-zinc-300 hover:bg-white/[0.07]'}"
          onclick={() => {
            void bridge.setTrack('sub', 0);
            playerState.showToast('Subtitles Off');
          }}
        >
          <span>Off</span>
        </button>
        {#each subTracks as sub}
          <button
            class="w-full flex items-center justify-between rounded-lg px-2.5 py-1.5 text-[11px] hairline-border {sub.selected
              ? 'bg-indigo-500/20 text-indigo-200 border-indigo-500/40'
              : 'bg-white/[0.03] text-zinc-300 hover:bg-white/[0.07]'}"
            onclick={() => {
              void bridge.setTrack('sub', sub.id);
              playerState.showToast(`Subtitles: ${sub.title || sub.lang || `Track #${sub.id}`}`);
            }}
          >
            <span class="truncate">{sub.title || `Subtitle #${sub.id}`}</span>
            <span class="font-mono-tabular text-[10px] text-zinc-400 uppercase">{sub.lang || sub.codec}</span>
          </button>
        {/each}
      </div>
    </div>
  </div>

  <div class="mt-3 pt-2.5 border-t border-white/[0.07]">
    <button
      class="w-full flex items-center justify-between rounded-xl bg-white/[0.06] hover:bg-white/[0.11] hairline-border px-3 py-2 text-xs font-medium text-zinc-100 aether-transition"
      onclick={() => {
        onClose();
        onOpenAllSettings();
      }}
    >
      <span>All Settings…</span>
      <kbd class="font-mono-tabular text-[10px] text-zinc-400">Ctrl+,</kbd>
    </button>
  </div>
</div>
