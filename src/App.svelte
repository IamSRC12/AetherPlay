<script lang="ts">
  import HomescreenHub from '$lib/components/homescreen/HomescreenHub.svelte';
  import CommandPalette from '$lib/components/palette/CommandPalette.svelte';
  import MediaInfoModal from '$lib/components/player/MediaInfoModal.svelte';
  import PlayerViewport from '$lib/components/player/PlayerViewport.svelte';
  import SettingsDrawer from '$lib/components/settings/SettingsDrawer.svelte';
  import { playerState } from '$lib/stores/playerState.svelte';
  import { isTauriRuntime } from '$lib/stores/tauriBridge';

  $effect(() => {
    void playerState.init();
  });

  function handleDrop(e: DragEvent) {
    e.preventDefault();
    if (isTauriRuntime()) return;
    const file = e.dataTransfer?.files?.[0];
    if (file) {
      void playerState.openLocalFileObject(file);
    }
  }
</script>

<svelte:window
  onkeydown={(e) => playerState.handleKeyDown(e)}
  onkeyup={(e) => playerState.handleKeyUp(e)}
  onblur={() => playerState.handleWindowBlur()}
  ondragover={(e) => e.preventDefault()}
  ondrop={handleDrop}
/>

<div class="relative h-screen w-screen overflow-hidden">
  {#if playerState.viewMode === 'home'}
    <HomescreenHub />
  {:else}
    <PlayerViewport />
  {/if}

  {#if playerState.commandPaletteOpen}
    <CommandPalette />
  {/if}

  {#if playerState.settingsOpen}
    <SettingsDrawer />
  {/if}

  {#if playerState.mediaInfoItem}
    <MediaInfoModal
      item={playerState.mediaInfoItem}
      onClose={() => (playerState.mediaInfoItem = null)}
    />
  {/if}
</div>
