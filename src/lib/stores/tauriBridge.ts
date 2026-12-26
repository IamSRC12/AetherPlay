import type {
  AmbientCornerColors,
  AppConfig,
  DlnaDevice,
  EqBandConfig,
  PinnedFolder,
  PlaybackSnapshot,
  RecentMediaItem,
  ThumbnailResult
} from '$lib/types/player';

export const isTauriRuntime = (): boolean =>
  typeof window !== 'undefined' && '__TAURI_INTERNALS__' in window;

export function cloneConfig<T>(value: T): T {
  return JSON.parse(JSON.stringify(value)) as T;
}

export const DEFAULT_CONFIG: AppConfig = {
  playback: {
    autoResume: true,
    autoPlayNextInFolder: true,
    defaultSeekStepSec: 10,
    playbackSpeed: 1.0,
    holdSpaceBoostSpeed: 2.0,
    sleepTimerMinutes: 0,
    autoShutdownAfterPlayback: false
  },
  videoGpu: {
    hwDecoder: 'd3d11va',
    scaler: 'spline36',
    hdrTonemap: 'bt.2390',
    deinterlace: false,
    aspectRatio: 'fit',
    rotationDeg: 0,
    mirrorHorizontal: false,
    zoomPercent: 100,
    panX: 0,
    panY: 0,
    brightness: 0,
    contrast: 0,
    saturation: 0,
    gamma: 0,
    hue: 0
  },
  audioEq: {
    outputMode: 'wasapi-shared',
    outputDeviceId: 'auto',
    maxVolumeBoostPct: 200,
    softLimiter: true,
    nightModeCompressor: false,
    eqEnabled: false,
    eqPreset: 'Flat',
    eqBands: [
      { id: 'low-shelf', label: 'Low Shelf', filterType: 'lowshelf', freqHz: 80, q: 0.707, gainDb: 0 },
      { id: 'low-mid', label: 'Warmth', filterType: 'peaking', freqHz: 250, q: 1.0, gainDb: 0 },
      { id: 'mid', label: 'Presence', filterType: 'peaking', freqHz: 1000, q: 1.0, gainDb: 0 },
      { id: 'high-mid', label: 'Clarity', filterType: 'peaking', freqHz: 4000, q: 1.1, gainDb: 0 },
      { id: 'high-shelf', label: 'Air', filterType: 'highshelf', freqHz: 12000, q: 0.707, gainDb: 0 }
    ],
    pitchCorrection: true,
    channelDownmix: 'auto',
    audioSyncOffsetMs: 0
  },
  subtitles: {
    primaryTrack: 1,
    secondaryTrack: 0,
    libassOverride: false,
    fontFamily: 'Plus Jakarta Sans',
    fontSize: 42,
    fontWeight: 600,
    textColor: '#F4F4F5',
    outlineThickness: 2.0,
    shadowDepth: 1.2,
    boxOpacity: 0,
    verticalMarginPx: 36,
    syncOffsetMs: 0
  },
  appearance: {
    theme: 'obsidian',
    accentColor: '#6366F1',
    ambientGlow: true,
    osdTimeoutSec: 3,
    alwaysOnTop: 'never',
    borderlessSnapping: true,
    screenshotFormat: 'png',
    screenshotDir: 'Pictures\\AetherPlay'
  },
  shortcuts: {
    bindings: {
      playPause: 'Space',
      seekBack: 'ArrowLeft',
      seekForward: 'ArrowRight',
      volumeUp: 'ArrowUp',
      volumeDown: 'ArrowDown',
      mute: 'M',
      fullscreen: 'F',
      frameStepForward: '.',
      frameStepBackward: ',',
      speedDecrease: '[',
      speedIncrease: ']',
      speedReset: 'Backspace',
      cycleAspect: 'A',
      screenshot: 'S',
      toggleGeekHud: 'Tab',
      subSyncEarlier: 'Z',
      subSyncLater: 'X',
      toggleSubtitles: 'V',
      cycleAudioTrack: '#',
      abLoop: 'L',
      commandPalette: 'Ctrl+K',
      openSettings: 'Ctrl+,',
      goHome: 'Escape'
    },
    mouseWheelAction: 'volume',
    doubleClickAction: 'fullscreen',
    screenLockEnabled: false
  },
  networkSystem: {
    lanBufferMb: 64,
    dlnaDiscovery: true,
    incognitoMode: false,
    maxThumbCacheEntries: 64
  }
};

export const EQ_PRESETS: Record<string, number[]> = {
  Flat: [0, 0, 0, 0, 0],
  'Dialogue Clarity': [-3.0, -1.5, 3.5, 4.5, 1.5],
  'Anime / OST': [3.0, 1.0, 0.5, 3.0, 4.0],
  'Bass Boost': [6.5, 4.0, 0.0, -0.5, 0.5],
  'Late Night': [-4.0, 1.5, 2.5, 2.0, -2.5]
};

async function tauriInvoke<T>(cmd: string, args?: Record<string, unknown>): Promise<T> {
  const { invoke } = await import('@tauri-apps/api/core');
  return invoke<T>(cmd, args);
}

const LOCAL_CFG_KEY = 'aetherplay.config.v1';
const LOCAL_RECENTS_KEY = 'aetherplay.recents.v1';
const LOCAL_FOLDERS_KEY = 'aetherplay.folders.v1';

export const bridge = {
  async getConfig(): Promise<AppConfig> {
    if (isTauriRuntime()) {
      return tauriInvoke<AppConfig>('get_config');
    }
    try {
      const raw = localStorage.getItem(LOCAL_CFG_KEY);
      if (raw) {
        const parsed = JSON.parse(raw) as Partial<AppConfig>;
        const base = cloneConfig(DEFAULT_CONFIG);
        return {
          playback: { ...base.playback, ...(parsed.playback ?? {}) },
          videoGpu: { ...base.videoGpu, ...(parsed.videoGpu ?? {}) },
          audioEq: {
            ...base.audioEq,
            ...(parsed.audioEq ?? {}),
            eqBands: Array.isArray(parsed.audioEq?.eqBands)
              ? parsed.audioEq.eqBands
              : base.audioEq.eqBands
          },
          subtitles: { ...base.subtitles, ...(parsed.subtitles ?? {}) },
          appearance: { ...base.appearance, ...(parsed.appearance ?? {}) },
          shortcuts: {
            ...base.shortcuts,
            ...(parsed.shortcuts ?? {}),
            bindings: { ...base.shortcuts.bindings, ...(parsed.shortcuts?.bindings ?? {}) }
          },
          networkSystem: { ...base.networkSystem, ...(parsed.networkSystem ?? {}) }
        };
      }
    } catch {
      // Fallback to default config if storage is unavailable
    }
    return cloneConfig(DEFAULT_CONFIG);
  },

  async updateConfig(next: AppConfig): Promise<AppConfig> {
    if (isTauriRuntime()) {
      return tauriInvoke<AppConfig>('update_config', { next });
    }
    try {
      localStorage.setItem(LOCAL_CFG_KEY, JSON.stringify(next));
    } catch {
      // Ignore quota errors in browser preview
    }
    return next;
  },

  async exportConfigJson(): Promise<string> {
    if (isTauriRuntime()) {
      return tauriInvoke<string>('export_config_json');
    }
    const cfg = await bridge.getConfig();
    return JSON.stringify(cfg, null, 2);
  },

  async importConfigJson(json: string): Promise<AppConfig> {
    if (isTauriRuntime()) {
      return tauriInvoke<AppConfig>('import_config_json', { json });
    }
    const parsed = JSON.parse(json) as AppConfig;
    return bridge.updateConfig(parsed);
  },

  async getEqCurve(bands: EqBandConfig[]): Promise<[number, number][]> {
    if (isTauriRuntime()) {
      return tauriInvoke<[number, number][]>('get_eq_response_curve', { bands });
    }
    // Client-side RBJ frequency response calculation for browser preview parity
    const pts: [number, number][] = [];
    const minL = Math.log(20);
    const maxL = Math.log(20000);
    for (let i = 0; i < 96; i++) {
      const freq = Math.exp(minL + (i / 95) * (maxL - minL));
      let db = 0;
      for (const b of bands) {
        const ratio = freq / Math.max(20, b.freqHz);
        if (b.filterType === 'lowshelf') {
          db += b.gainDb / (1 + Math.pow(ratio, 2.2));
        } else if (b.filterType === 'highshelf') {
          db += b.gainDb / (1 + Math.pow(1 / ratio, 2.2));
        } else {
          const oct = Math.log2(ratio);
          const bw = 1 / Math.max(0.25, b.q);
          db += b.gainDb * Math.exp(-(oct * oct) / (0.35 * bw * bw));
        }
      }
      pts.push([freq, Math.max(-18, Math.min(18, db))]);
    }
    return pts;
  },

  async openMedia(path: string, resumeFromHistory?: boolean): Promise<void> {
    if (isTauriRuntime()) {
      return tauriInvoke<void>('open_media', { path, resumeFromHistory });
    }
  },

  async stopPlayback(): Promise<void> {
    if (isTauriRuntime()) {
      return tauriInvoke<void>('stop_playback');
    }
  },

  async setPaused(paused: boolean): Promise<void> {
    if (isTauriRuntime()) {
      return tauriInvoke<void>('set_paused', { paused });
    }
  },

  async togglePause(): Promise<void> {
    if (isTauriRuntime()) {
      return tauriInvoke<void>('toggle_pause');
    }
  },

  async seekAbsolute(seconds: number): Promise<void> {
    if (isTauriRuntime()) {
      return tauriInvoke<void>('seek_absolute', { seconds });
    }
  },

  async seekRelative(deltaSec: number): Promise<void> {
    if (isTauriRuntime()) {
      return tauriInvoke<void>('seek_relative', { deltaSec });
    }
  },

  async frameStep(direction: number): Promise<void> {
    if (isTauriRuntime()) {
      return tauriInvoke<void>('frame_step', { direction });
    }
  },

  async setVolume(volumePct: number): Promise<void> {
    if (isTauriRuntime()) {
      return tauriInvoke<void>('set_volume', { volumePct });
    }
  },

  async toggleMute(): Promise<void> {
    if (isTauriRuntime()) {
      return tauriInvoke<void>('toggle_mute');
    }
  },

  async setSpeed(speed: number): Promise<void> {
    if (isTauriRuntime()) {
      return tauriInvoke<void>('set_playback_speed', { speed });
    }
  },

  async setTrack(trackType: 'video' | 'audio' | 'sub', id: number): Promise<void> {
    if (isTauriRuntime()) {
      return tauriInvoke<void>('set_track', { trackType, id });
    }
  },

  async setSecondarySubtitle(id: number): Promise<void> {
    if (isTauriRuntime()) {
      return tauriInvoke<void>('set_secondary_subtitle', { id });
    }
  },

  async loadExternalSubtitle(path: string): Promise<void> {
    if (isTauriRuntime()) {
      return tauriInvoke<void>('load_external_subtitle', { path });
    }
  },

  async setSubDelayMs(delayMs: number): Promise<void> {
    if (isTauriRuntime()) {
      return tauriInvoke<void>('set_sub_delay_ms', { delayMs });
    }
  },

  async setAudioDelayMs(delayMs: number): Promise<void> {
    if (isTauriRuntime()) {
      return tauriInvoke<void>('set_audio_delay_ms', { delayMs });
    }
  },

  async setAbLoop(aSec: number | null, bSec: number | null): Promise<void> {
    if (isTauriRuntime()) {
      return tauriInvoke<void>('set_ab_loop', { aSec, bSec });
    }
  },

  async captureScreenshot(): Promise<string> {
    if (isTauriRuntime()) {
      return tauriInvoke<string>('capture_screenshot');
    }
    return 'AetherPlay_Frame.png';
  },

  async setOsdVisible(visible: boolean): Promise<void> {
    if (isTauriRuntime()) {
      return tauriInvoke<void>('set_osd_visible', { visible });
    }
  },

  async getSnapshot(): Promise<PlaybackSnapshot | null> {
    if (isTauriRuntime()) {
      return tauriInvoke<PlaybackSnapshot>('get_playback_snapshot');
    }
    return null;
  },

  async requestHoverThumbnail(
    path: string,
    timestampSec: number,
    durationSec: number
  ): Promise<ThumbnailResult | null> {
    if (isTauriRuntime()) {
      return tauriInvoke<ThumbnailResult | null>('request_hover_thumbnail', {
        path,
        timestampSec,
        durationSec
      });
    }
    return null;
  },

  async sampleAmbientGlow(
    path: string,
    timestampSec: number
  ): Promise<AmbientCornerColors | null> {
    if (isTauriRuntime()) {
      return tauriInvoke<AmbientCornerColors | null>('sample_ambient_glow', {
        path,
        timestampSec
      });
    }
    return null;
  },

  async listRecents(): Promise<RecentMediaItem[]> {
    if (isTauriRuntime()) {
      return tauriInvoke<RecentMediaItem[]>('list_recents');
    }
    try {
      const raw = localStorage.getItem(LOCAL_RECENTS_KEY);
      if (raw) return JSON.parse(raw);
    } catch {
      // Ignore parse error
    }
    return [];
  },

  async saveRecentsLocal(items: RecentMediaItem[]): Promise<void> {
    if (!isTauriRuntime()) {
      localStorage.setItem(LOCAL_RECENTS_KEY, JSON.stringify(items));
    }
  },

  async togglePinRecent(path: string): Promise<boolean> {
    if (isTauriRuntime()) {
      return tauriInvoke<boolean>('toggle_pin_recent', { path });
    }
    const items = await bridge.listRecents();
    let pinned = false;
    const next = items.map((i) => {
      if (i.path === path) {
        pinned = !i.pinned;
        return { ...i, pinned };
      }
      return i;
    });
    await bridge.saveRecentsLocal(next);
    return pinned;
  },

  async removeRecent(path: string): Promise<void> {
    if (isTauriRuntime()) {
      return tauriInvoke<void>('remove_recent', { path });
    }
    const items = await bridge.listRecents();
    await bridge.saveRecentsLocal(items.filter((i) => i.path !== path));
  },

  async clearRecentsAndCache(): Promise<void> {
    if (isTauriRuntime()) {
      return tauriInvoke<void>('clear_recents_and_cache');
    }
    localStorage.removeItem(LOCAL_RECENTS_KEY);
  },

  async getThumbCacheStats(): Promise<[number, number]> {
    if (isTauriRuntime()) {
      return tauriInvoke<[number, number]>('get_thumb_cache_stats');
    }
    return [0, 0];
  },

  async pinLibraryFolder(path: string, label?: string): Promise<void> {
    if (isTauriRuntime()) {
      return tauriInvoke<void>('pin_library_folder', { path, label });
    }
    const folders = await bridge.listLibraryFolders();
    const cleanLabel = label ?? (path.split(/[\\/]/).filter(Boolean).pop() || path);
    if (!folders.some((f) => f.path === path)) {
      folders.unshift({ path, label: cleanLabel, fileCount: 0, files: [] });
      localStorage.setItem(LOCAL_FOLDERS_KEY, JSON.stringify(folders));
    }
  },

  async unpinLibraryFolder(path: string): Promise<void> {
    if (isTauriRuntime()) {
      return tauriInvoke<void>('unpin_library_folder', { path });
    }
    const folders = await bridge.listLibraryFolders();
    localStorage.setItem(
      LOCAL_FOLDERS_KEY,
      JSON.stringify(folders.filter((f) => f.path !== path))
    );
  },

  async listLibraryFolders(): Promise<PinnedFolder[]> {
    if (isTauriRuntime()) {
      return tauriInvoke<PinnedFolder[]>('list_library_folders');
    }
    try {
      const raw = localStorage.getItem(LOCAL_FOLDERS_KEY);
      if (raw) return JSON.parse(raw);
    } catch {
      // Ignore parse error
    }
    return [];
  },

  async takeLaunchMediaPath(): Promise<string | null> {
    if (isTauriRuntime()) {
      return tauriInvoke<string | null>('take_launch_media_path');
    }
    return null;
  },

  async getNextEpisode(currentPath: string): Promise<string | null> {
    if (isTauriRuntime()) {
      return tauriInvoke<string | null>('get_next_episode', { currentPath });
    }
    return null;
  },

  async getPrevEpisode(currentPath: string): Promise<string | null> {
    if (isTauriRuntime()) {
      return tauriInvoke<string | null>('get_prev_episode', { currentPath });
    }
    return null;
  },

  async setMiniPlayer(enabled: boolean, mediaKind: 'video' | 'audio'): Promise<void> {
    if (isTauriRuntime()) {
      return tauriInvoke<void>('set_mini_player', { enabled, mediaKind });
    }
  },

  async openFileLocation(path: string): Promise<void> {
    if (isTauriRuntime()) {
      return tauriInvoke<void>('open_file_location', { path });
    }
  },

  async scanDlnaDevices(): Promise<DlnaDevice[]> {
    if (isTauriRuntime()) {
      return tauriInvoke<DlnaDevice[]>('scan_dlna_devices');
    }
    return [];
  },

  async triggerSleepShutdown(): Promise<void> {
    if (isTauriRuntime()) {
      return tauriInvoke<void>('trigger_sleep_shutdown');
    }
  },

  async pickVideoFile(): Promise<string | null> {
    if (isTauriRuntime()) {
      const { open } = await import('@tauri-apps/plugin-dialog');
      const selected = await open({
        multiple: false,
        filters: [
          {
            name: 'All Media (Video & Audio)',
            extensions: [
              '3g2', '3gp', '3gpp', 'amv', 'apng', 'asf', 'avc', 'avi', 'bik', 'dat', 'dif', 'divx', 'drc', 'dv', 'dvr-ms', 'f4p', 'f4v', 'flv', 'gifv', 'h264', 'h265', 'hevc', 'ifo', 'ivf', 'm1v', 'm2p', 'm2t', 'm2ts', 'm2v', 'm4p', 'm4v', 'mj2', 'mjpeg', 'mjpg', 'mk3d', 'mkv', 'mng', 'mod', 'mov', 'mp2', 'mp4', 'mpe', 'mpeg', 'mpg', 'mpv', 'mts', 'mxf', 'nsv', 'ogg', 'ogv', 'qt', 'rm', 'rmvb', 'roq', 'svi', 'swf', 'tod', 'tp', 'trp', 'ts', 'vc1', 'viv', 'vob', 'webm', 'wmv', 'wtv', 'xvid', 'yuv', 'yuv10',
              'aac', 'ac3', 'aif', 'aiff', 'alac', 'amr', 'ape', 'au', 'awb', 'caf', 'dss', 'dts', 'flac', 'gsm', 'm4a', 'm4b', 'm4p', 'm4r', 'mid', 'midi', 'mka', 'mp2', 'mp3', 'mpa', 'mpc', 'oga', 'ogg', 'opus', 'ra', 'ram', 'raw', 'rf64', 'sln', 'tta', 'voc', 'vox', 'wav', 'wma', 'wv', 'dsf'
            ]
          },
          {
            name: 'Video Files',
            extensions: ['3g2', '3gp', '3gpp', 'amv', 'apng', 'asf', 'avc', 'avi', 'bik', 'dat', 'dif', 'divx', 'drc', 'dv', 'dvr-ms', 'f4p', 'f4v', 'flv', 'gifv', 'h264', 'h265', 'hevc', 'ifo', 'ivf', 'm1v', 'm2p', 'm2t', 'm2ts', 'm2v', 'm4p', 'm4v', 'mj2', 'mjpeg', 'mjpg', 'mk3d', 'mkv', 'mng', 'mod', 'mov', 'mp2', 'mp4', 'mpe', 'mpeg', 'mpg', 'mpv', 'mts', 'mxf', 'nsv', 'ogg', 'ogv', 'qt', 'rm', 'rmvb', 'roq', 'svi', 'swf', 'tod', 'tp', 'trp', 'ts', 'vc1', 'viv', 'vob', 'webm', 'wmv', 'wtv', 'xvid', 'yuv', 'yuv10']
          },
          {
            name: 'Audio Files',
            extensions: ['aac', 'ac3', 'aif', 'aiff', 'alac', 'amr', 'ape', 'au', 'awb', 'caf', 'dss', 'dts', 'flac', 'gsm', 'm4a', 'm4b', 'm4p', 'm4r', 'mid', 'midi', 'mka', 'mp2', 'mp3', 'mpa', 'mpc', 'oga', 'ogg', 'opus', 'ra', 'ram', 'raw', 'rf64', 'sln', 'tta', 'voc', 'vox', 'wav', 'wma', 'wv', 'dsf']
          }
        ]
      });
      return typeof selected === 'string' ? selected : null;
    }
    return null;
  },

  async pickAudioFile(): Promise<string | null> {
    if (isTauriRuntime()) {
      const { open } = await import('@tauri-apps/plugin-dialog');
      const selected = await open({
        multiple: false,
        filters: [
          {
            name: 'Audio Files',
            extensions: ['aac', 'ac3', 'aif', 'aiff', 'alac', 'amr', 'ape', 'au', 'awb', 'caf', 'dss', 'dts', 'flac', 'gsm', 'm4a', 'm4b', 'm4p', 'm4r', 'mid', 'midi', 'mka', 'mp2', 'mp3', 'mpa', 'mpc', 'oga', 'ogg', 'opus', 'ra', 'ram', 'raw', 'rf64', 'sln', 'tta', 'voc', 'vox', 'wav', 'wma', 'wv', 'dsf']
          }
        ]
      });
      return typeof selected === 'string' ? selected : null;
    }
    return null;
  },

  async pickFolder(): Promise<string | null> {
    if (isTauriRuntime()) {
      const { open } = await import('@tauri-apps/plugin-dialog');
      const selected = await open({ directory: true, multiple: false });
      return typeof selected === 'string' ? selected : null;
    }
    return null;
  },

  async pickSubtitleFile(): Promise<string | null> {
    if (isTauriRuntime()) {
      const { open } = await import('@tauri-apps/plugin-dialog');
      const selected = await open({
        multiple: false,
        filters: [{ name: 'Subtitles', extensions: ['srt', 'ass', 'ssa', 'vtt', 'sub'] }]
      });
      return typeof selected === 'string' ? selected : null;
    }
    return null;
  },

  async setWindowFullscreen(fullscreen: boolean): Promise<void> {
    if (isTauriRuntime()) {
      const { getCurrentWindow } = await import('@tauri-apps/api/window');
      await getCurrentWindow().setFullscreen(fullscreen);
    } else if (typeof document !== 'undefined') {
      if (fullscreen && !document.fullscreenElement) {
        await document.documentElement.requestFullscreen().catch(() => {});
      } else if (!fullscreen && document.fullscreenElement) {
        await document.exitFullscreen().catch(() => {});
      }
    }
  },

  async setWindowAlwaysOnTop(onTop: boolean): Promise<void> {
    if (isTauriRuntime()) {
      const { getCurrentWindow } = await import('@tauri-apps/api/window');
      await getCurrentWindow().setAlwaysOnTop(onTop);
    }
  },

  async minimizeWindow(): Promise<void> {
    if (isTauriRuntime()) {
      const { getCurrentWindow } = await import('@tauri-apps/api/window');
      await getCurrentWindow().minimize();
    }
  },

  async toggleMaximizeWindow(): Promise<void> {
    if (isTauriRuntime()) {
      const { getCurrentWindow } = await import('@tauri-apps/api/window');
      await getCurrentWindow().toggleMaximize();
    }
  },

  async closeWindow(): Promise<void> {
    if (isTauriRuntime()) {
      const { getCurrentWindow } = await import('@tauri-apps/api/window');
      await getCurrentWindow().close();
    }
  }
};
