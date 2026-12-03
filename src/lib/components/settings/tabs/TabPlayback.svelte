<script lang="ts">
  import { formatTimecode, playerState } from '$lib/stores/playerState.svelte';
  import { cloneConfig } from '$lib/stores/tauriBridge';
  import type { AppConfig } from '$lib/types/player';

  let {
    draft,
    onCommit
  }: {
    draft: AppConfig;
    onCommit: (next: AppConfig) => void;
  } = $props();

  function update<K extends keyof AppConfig['playback']>(key: K, val: AppConfig['playback'][K]) {
    const next = cloneConfig(draft);
    next.playback[key] = val;
    onCommit(next);
  }
</script>

<div class="space-y-5">
  <div>
    <h3 class="text-sm font-semibold text-white">Playback & Behavior</h3>
    <p class="text-xs text-zinc-400">Resume rules, speed steps, A-B looping, and sleep automation.</p>
  </div>

  <div class="space-y-3">
    <label class="flex items-center justify-between rounded-xl bg-white/[0.03] hairline-border px-4 py-3 cursor-pointer">
      <div>
        <div class="text-xs font-medium text-zinc-100">Auto-Resume Last Position</div>
        <div class="text-[11px] text-zinc-400">Continue local videos from saved timestamp automatically</div>
      </div>
      <input
        type="checkbox"
        checked={draft.playback.autoResume}
        onchange={(e) => update('autoResume', (e.currentTarget as HTMLInputElement).checked)}
        class="accent-[var(--accent)] h-4 w-4"
      />
    </label>

    <label class="flex items-center justify-between rounded-xl bg-white/[0.03] hairline-border px-4 py-3 cursor-pointer">
      <div>
        <div class="text-xs font-medium text-zinc-100">Auto-Play Next Episode in Folder</div>
        <div class="text-[11px] text-zinc-400">Automatically queue sequential filenames when playback ends</div>
      </div>
      <input
        type="checkbox"
        checked={draft.playback.autoPlayNextInFolder}
        onchange={(e) => update('autoPlayNextInFolder', (e.currentTarget as HTMLInputElement).checked)}
        class="accent-[var(--accent)] h-4 w-4"
      />
    </label>

    <div class="rounded-xl bg-white/[0.03] hairline-border px-4 py-3 flex items-center justify-between">
      <div>
        <div class="text-xs font-medium text-zinc-100">Default Seek Step</div>
        <div class="text-[11px] text-zinc-400">Arrow key & skip button interval</div>
      </div>
      <div class="flex gap-1.5">
        {#each [5, 10, 30] as sec}
          <button
            class="rounded-lg px-3 py-1 font-mono-tabular text-xs hairline-border {draft.playback.defaultSeekStepSec === sec
              ? 'bg-[var(--accent)] text-white border-transparent'
              : 'bg-white/[0.04] text-zinc-300'}"
            onclick={() => update('defaultSeekStepSec', sec as 5 | 10 | 30)}
          >
            {sec}s
          </button>
        {/each}
      </div>
    </div>

    <div class="rounded-xl bg-white/[0.03] hairline-border px-4 py-3 space-y-2">
      <div class="flex items-center justify-between">
        <span class="text-xs font-medium text-zinc-100">Fine Playback Speed (0.25x – 4.00x)</span>
        <span class="font-mono-tabular text-xs text-indigo-300">{draft.playback.playbackSpeed.toFixed(2)}x</span>
      </div>
      <input
        type="range"
        min="0.25"
        max="4.0"
        step="0.05"
        value={draft.playback.playbackSpeed}
        oninput={(e) => {
          const v = Number((e.currentTarget as HTMLInputElement).value);
          update('playbackSpeed', v);
          void playerState.setSpeed(v);
        }}
        class="aether-range w-full"
      />
    </div>

    <div class="rounded-xl bg-white/[0.03] hairline-border px-4 py-3 space-y-2">
      <div class="flex items-center justify-between">
        <span class="text-xs font-medium text-zinc-100">Hold-Space Boost Speed</span>
        <span class="font-mono-tabular text-xs text-indigo-300">{draft.playback.holdSpaceBoostSpeed.toFixed(2)}x</span>
      </div>
      <input
        type="range"
        min="1.25"
        max="4.0"
        step="0.25"
        value={draft.playback.holdSpaceBoostSpeed}
        oninput={(e) => update('holdSpaceBoostSpeed', Number((e.currentTarget as HTMLInputElement).value))}
        class="aether-range w-full"
      />
    </div>

    <!-- A-B Loop Controls -->
    <div class="rounded-xl bg-white/[0.03] hairline-border px-4 py-3 flex items-center justify-between">
      <div>
        <div class="text-xs font-medium text-zinc-100">A-B Loop Segment</div>
        <div class="font-mono-tabular text-[11px] text-zinc-400">
          A: {playerState.loopA !== null ? formatTimecode(playerState.loopA) : 'Unset'} •
          B: {playerState.loopB !== null ? formatTimecode(playerState.loopB) : 'Unset'}
        </div>
      </div>
      <button
        class="rounded-lg bg-white/[0.06] hover:bg-white/[0.11] hairline-border px-3 py-1.5 text-xs text-zinc-100"
        onclick={() => playerState.cycleAbLoop()}
      >
        Cycle A / B / Clear (L)
      </button>
    </div>

    <!-- Sleep Timer & Auto-Shutdown -->
    <div class="rounded-xl bg-white/[0.03] hairline-border px-4 py-3 space-y-3">
      <div class="flex items-center justify-between">
        <div>
          <div class="text-xs font-medium text-zinc-100">Sleep Timer</div>
          <div class="text-[11px] text-zinc-400">
            {playerState.sleepRemainingSec > 0
              ? `Active: ${formatTimecode(playerState.sleepRemainingSec)} remaining`
              : 'Disabled'}
          </div>
        </div>
        <div class="flex gap-1.5">
          {#each [0, 15, 30, 60, 90] as mins}
            <button
              class="rounded-lg px-2.5 py-1 font-mono-tabular text-xs hairline-border {draft.playback.sleepTimerMinutes === mins
                ? 'bg-[var(--accent)] text-white border-transparent'
                : 'bg-white/[0.04] text-zinc-300'}"
              onclick={() => {
                update('sleepTimerMinutes', mins);
                playerState.setSleepTimer(mins);
              }}
            >
              {mins === 0 ? 'Off' : `${mins}m`}
            </button>
          {/each}
        </div>
      </div>

      <label class="flex items-center justify-between pt-2 border-t border-white/[0.06] cursor-pointer">
        <span class="text-xs text-zinc-300">Auto-Shutdown Windows PC when Sleep Timer / Playback ends</span>
        <input
          type="checkbox"
          checked={draft.playback.autoShutdownAfterPlayback}
          onchange={(e) =>
            update('autoShutdownAfterPlayback', (e.currentTarget as HTMLInputElement).checked)}
          class="accent-[var(--accent)] h-4 w-4"
        />
      </label>
    </div>
  </div>
</div>
