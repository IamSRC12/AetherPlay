<script lang="ts">
  import { playerState } from '$lib/stores/playerState.svelte';
  import { cloneConfig } from '$lib/stores/tauriBridge';
  import type { AppConfig } from '$lib/types/player';

  let {
    draft,
    onCommit
  }: {
    draft: AppConfig;
    onCommit: (next: AppConfig) => void;
  } = $props();

  let filterText = $state('');
  let recordingAction = $state<string | null>(null);

  $effect(() => {
    playerState.isRecordingShortcut = recordingAction !== null;
    return () => {
      playerState.isRecordingShortcut = false;
    };
  });

  const labels: Record<string, string> = {
    playPause: 'Play / Pause (Hold for 2x Boost)',
    seekBack: 'Seek Backward',
    seekForward: 'Seek Forward',
    volumeUp: 'Volume Up (+5%)',
    volumeDown: 'Volume Down (-5%)',
    mute: 'Toggle Mute',
    fullscreen: 'Toggle Fullscreen',
    frameStepForward: 'Frame Step Forward',
    frameStepBackward: 'Frame Step Backward',
    speedDecrease: 'Decrease Speed (-0.1x)',
    speedIncrease: 'Increase Speed (+0.1x)',
    speedReset: 'Reset Speed (1.0x)',
    cycleAspect: 'Cycle Aspect Ratio',
    screenshot: 'Clean Frame Snapshot',
    toggleGeekHud: 'Toggle Geek Codec/FPS HUD',
    subSyncEarlier: 'Subtitle Sync -50 ms',
    subSyncLater: 'Subtitle Sync +50 ms',
    toggleSubtitles: 'Toggle Subtitles',
    cycleAudioTrack: 'Cycle Audio Track',
    abLoop: 'Cycle A-B Loop',
    commandPalette: 'Open Command Palette',
    openSettings: 'Open All Settings',
    goHome: 'Return to Homescreen'
  };

  const filteredBindings = $derived(
    Object.entries(draft.shortcuts.bindings).filter(([action, key]) => {
      const q = filterText.trim().toLowerCase();
      if (!q) return true;
      const lbl = (labels[action] ?? action).toLowerCase();
      return lbl.includes(q) || key.toLowerCase().includes(q) || action.toLowerCase().includes(q);
    })
  );

  function handleKeyCapture(e: KeyboardEvent) {
    if (!recordingAction) return;
    e.preventDefault();
    e.stopPropagation();
    if (e.key === 'Escape') {
      recordingAction = null;
      return;
    }
    const parts: string[] = [];
    if (e.ctrlKey) parts.push('Ctrl');
    if (e.shiftKey) parts.push('Shift');
    if (e.altKey) parts.push('Alt');
    const k = e.key === ' ' ? 'Space' : e.key.length === 1 ? e.key.toUpperCase() : e.key;
    if (!['Control', 'Shift', 'Alt'].includes(e.key)) {
      parts.push(k);
      const next = cloneConfig(draft);
      next.shortcuts.bindings[recordingAction] = parts.join('+');
      recordingAction = null;
      onCommit(next);
    }
  }
</script>

<svelte:window onkeydown={handleKeyCapture} />

<div class="space-y-5">
  <div>
    <h3 class="text-sm font-semibold text-white">Shortcuts, Mouse & Touch Gestures</h3>
    <p class="text-xs text-zinc-400">MPV + PotPlayer defaults. Click any binding to rebind, or lock playback inputs.</p>
  </div>

  <div class="grid grid-cols-1 md:grid-cols-2 gap-3">
    <div class="rounded-xl bg-white/[0.03] hairline-border p-3.5">
      <div class="text-[11px] font-medium text-zinc-400 mb-2">Mouse Wheel Action</div>
      <select
        value={draft.shortcuts.mouseWheelAction}
        onchange={(e) => {
          const next = cloneConfig(draft);
          next.shortcuts.mouseWheelAction = (e.currentTarget as HTMLSelectElement).value as 'volume' | 'seek';
          onCommit(next);
        }}
        class="w-full rounded-lg bg-[#09090B] hairline-border px-2.5 py-1.5 text-xs text-zinc-100 outline-none"
      >
        <option value="volume">Adjust Volume (0–200%)</option>
        <option value="seek">Seek Timeline</option>
      </select>
    </div>

    <div class="rounded-xl bg-white/[0.03] hairline-border p-3.5">
      <div class="text-[11px] font-medium text-zinc-400 mb-2">Double-Click Viewport</div>
      <select
        value={draft.shortcuts.doubleClickAction}
        onchange={(e) => {
          const next = cloneConfig(draft);
          next.shortcuts.doubleClickAction = (e.currentTarget as HTMLSelectElement).value as 'fullscreen' | 'play_pause';
          onCommit(next);
        }}
        class="w-full rounded-lg bg-[#09090B] hairline-border px-2.5 py-1.5 text-xs text-zinc-100 outline-none"
      >
        <option value="fullscreen">Toggle Fullscreen</option>
        <option value="play_pause">Play / Pause</option>
      </select>
    </div>
  </div>

  <label class="flex items-center justify-between rounded-xl bg-white/[0.03] hairline-border px-4 py-3 cursor-pointer">
    <div>
      <div class="text-xs font-medium text-zinc-100">Screen Lock Mode</div>
      <div class="text-[11px] text-zinc-400">Disable accidental clicks/keys on playback viewport until unlocked</div>
    </div>
    <input
      type="checkbox"
      checked={playerState.screenLocked}
      onchange={(e) => {
        const locked = (e.currentTarget as HTMLInputElement).checked;
        playerState.screenLocked = locked;
        const next = cloneConfig(draft);
        next.shortcuts.screenLockEnabled = locked;
        onCommit(next);
      }}
      class="accent-[var(--accent)] h-4 w-4"
    />
  </label>

  <!-- Searchable Hotkey Table -->
  <div class="space-y-2.5">
    <input
      bind:value={filterText}
      type="text"
      placeholder="Filter shortcuts (e.g. screenshot, tab, sync, speed)…"
      class="w-full rounded-xl bg-black/45 hairline-border px-3 py-2 text-xs text-zinc-100 placeholder:text-zinc-500 outline-none focus:border-indigo-500"
    />

    <div class="rounded-xl bg-white/[0.02] hairline-border divide-y divide-white/[0.06] max-h-64 overflow-y-auto aether-scroll">
      {#each filteredBindings as [action, key]}
        <div class="flex items-center justify-between px-3.5 py-2 text-xs">
          <span class="text-zinc-200">{labels[action] ?? action}</span>
          <button
            class="rounded-lg px-2.5 py-1 font-mono-tabular text-[11px] hairline-border {recordingAction === action
              ? 'bg-[var(--accent)] text-white border-transparent'
              : 'bg-white/[0.05] text-zinc-200 hover:bg-white/[0.1]'}"
            onclick={() => (recordingAction = recordingAction === action ? null : action)}
          >
            {recordingAction === action ? 'Press Key…' : key}
          </button>
        </div>
      {/each}
    </div>
  </div>
</div>
