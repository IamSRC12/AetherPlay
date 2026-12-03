<script lang="ts">
  import { formatTimecode } from '$lib/stores/playerState.svelte';
  import type { RecentMediaItem } from '$lib/types/player';

  let {
    item,
    onClose
  }: {
    item: RecentMediaItem;
    onClose: () => void;
  } = $props();
</script>

<div
  class="fixed inset-0 z-50 flex items-center justify-center bg-black/60"
  onclick={onClose}
  onkeydown={(e) => e.key === 'Escape' && onClose()}
  role="dialog"
  aria-modal="true"
  tabindex="-1"
>
  <div
    class="w-full max-w-lg rounded-2xl bg-[#111116]/95 aether-blur hairline-border-strong p-6 text-zinc-100 shadow-2xl"
    onclick={(e) => e.stopPropagation()}
    role="presentation"
  >
    <div class="flex items-start justify-between gap-4 pb-4 border-b border-white/[0.07]">
      <div>
        <h3 class="text-base font-semibold tracking-tight text-white">{item.title}</h3>
        <p class="mt-1 text-xs text-zinc-400 break-all font-mono-tabular">{item.path}</p>
      </div>
      <button
        class="rounded-lg px-2.5 py-1 text-xs text-zinc-400 hover:text-white hover:bg-white/[0.06]"
        onclick={onClose}
      >
        Close
      </button>
    </div>

    <div class="mt-4 grid grid-cols-2 gap-3 text-xs">
      <div class="rounded-xl bg-white/[0.03] hairline-border p-3">
        <div class="text-zinc-500">Resolution & Depth</div>
        <div class="mt-1 font-mono-tabular text-zinc-100">
          {item.resolutionLabel || 'Auto'} • {item.hdrLabel || '8-bit'}
        </div>
      </div>
      <div class="rounded-xl bg-white/[0.03] hairline-border p-3">
        <div class="text-zinc-500">Video Codec</div>
        <div class="mt-1 font-mono-tabular text-zinc-100">{item.codecLabel || 'D3D11VA Hardware'}</div>
      </div>
      <div class="rounded-xl bg-white/[0.03] hairline-border p-3">
        <div class="text-zinc-500">Resume Position</div>
        <div class="mt-1 font-mono-tabular text-zinc-100">
          {formatTimecode(item.positionSec)} / {formatTimecode(item.durationSec)}
        </div>
      </div>
      <div class="rounded-xl bg-white/[0.03] hairline-border p-3">
        <div class="text-zinc-500">Source Container</div>
        <div class="mt-1 font-mono-tabular text-zinc-100 truncate">{item.folder}</div>
      </div>
    </div>
  </div>
</div>
