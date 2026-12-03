<script lang="ts">
  import type { RecentMediaItem } from '$lib/types/player';

  let {
    item,
    x,
    y,
    onClose,
    onResume,
    onTogglePin,
    onOpenLocation,
    onMediaInfo,
    onRemove
  }: {
    item: RecentMediaItem;
    x: number;
    y: number;
    onClose: () => void;
    onResume: () => void;
    onTogglePin: () => void;
    onOpenLocation: () => void;
    onMediaInfo: () => void;
    onRemove: () => void;
  } = $props();

  const clampedX = $derived(typeof window !== 'undefined' ? Math.min(x, window.innerWidth - 220) : x);
  const clampedY = $derived(typeof window !== 'undefined' ? Math.min(y, window.innerHeight - 210) : y);
</script>

<svelte:window onclick={onClose} />

<div
  class="fixed z-50 w-52 rounded-xl bg-[#111116]/95 aether-blur hairline-border-strong p-1.5 shadow-2xl aether-transition"
  style="left: {clampedX}px; top: {clampedY}px;"
  onclick={(e) => e.stopPropagation()}
  onkeydown={(e) => e.key === 'Escape' && onClose()}
  role="menu"
  tabindex="-1"
>
  <button
    class="w-full text-left px-3 py-1.5 rounded-lg text-[13px] text-zinc-100 hover:bg-white/[0.07] flex items-center justify-between"
    onclick={() => {
      onResume();
      onClose();
    }}
  >
    <span>Resume Playback</span>
    <span class="font-mono-tabular text-[11px] text-indigo-400">Enter</span>
  </button>

  <button
    class="w-full text-left px-3 py-1.5 rounded-lg text-[13px] text-zinc-200 hover:bg-white/[0.07]"
    onclick={() => {
      onTogglePin();
      onClose();
    }}
  >
    {item.pinned ? 'Unpin from Top' : 'Pin to Top'}
  </button>

  <button
    class="w-full text-left px-3 py-1.5 rounded-lg text-[13px] text-zinc-200 hover:bg-white/[0.07]"
    onclick={() => {
      onOpenLocation();
      onClose();
    }}
  >
    Open File Location
  </button>

  <button
    class="w-full text-left px-3 py-1.5 rounded-lg text-[13px] text-zinc-200 hover:bg-white/[0.07]"
    onclick={() => {
      onMediaInfo();
      onClose();
    }}
  >
    Media Info
  </button>

  <div class="my-1 border-t border-white/[0.07]"></div>

  <button
    class="w-full text-left px-3 py-1.5 rounded-lg text-[13px] text-rose-400 hover:bg-rose-500/10"
    onclick={() => {
      onRemove();
      onClose();
    }}
  >
    Remove from Recents
  </button>
</div>
