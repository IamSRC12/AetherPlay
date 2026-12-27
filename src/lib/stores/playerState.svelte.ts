import { bridge, cloneConfig, DEFAULT_CONFIG, EQ_PRESETS, isTauriRuntime } from '$lib/stores/tauriBridge';
import type {
  AmbientCornerColors,
  AppConfig,
  DlnaDevice,
  PinnedFolder,
  PlaybackSnapshot,
  RecentMediaItem,
  SettingsTabId
} from '$lib/types/player';

const AUDIO_EXT_RE = /\.(aac|ac3|aif|aiff|alac|amr|ape|au|awb|caf|dss|dts|flac|gsm|m4a|m4b|m4p|m4r|mid|midi|mka|mp2|mp3|mpa|mpc|oga|ogg|opus|ra|ram|raw|rf64|sln|tta|voc|vox|wav|wma|wv|dsf)(\?.*)?$/i;

export function isAudioPath(path: string | null | undefined): boolean {
  if (!path) return false;
  return AUDIO_EXT_RE.test(path.trim());
}

export function formatTimecode(sec: number): string {
  if (!Number.isFinite(sec) || sec < 0) return '00:00';
  const total = Math.floor(sec);
  const h = Math.floor(total / 3600);
  const m = Math.floor((total % 3600) / 60);
  const s = total % 60;
  const pad = (n: number) => String(n).padStart(2, '0');
  return h > 0 ? `${h}:${pad(m)}:${pad(s)}` : `${pad(m)}:${pad(s)}`;
}

export function formatRemaining(positionSec: number, durationSec: number): string {
  const left = Math.max(0, durationSec - positionSec);
  return `${formatTimecode(left)} left`;
}

class AetherPlayerStore {
  config = $state<AppConfig>(cloneConfig(DEFAULT_CONFIG));
  snapshot = $state<PlaybackSnapshot>({
    activePath: null,
    title: '',
    folder: '',
    mediaType: 'video',
    artist: '',
    album: '',
    coverDataUrl: '',
    sampleRateHz: 0,
    channels: 0,
    paused: true,
    positionSec: 0,
    durationSec: 0,
    bufferedEndSec: 0,
    volumePct: 100,
    muted: false,
    speed: 1.0,
    audioDelayMs: 0,
    subDelayMs: 0,
    chapters: [],
    tracks: [],
    telemetry: {
      videoCodec: '',
      audioCodec: '',
      hwdecCurrent: 'd3d11va',
      width: 0,
      height: 0,
      fps: 0,
      estimatedFps: 0,
      droppedFrames: 0,
      videoBitrateKbps: 0,
      audioBitrateKbps: 0,
      pixelFormat: ''
    },
    backendStatus: isTauriRuntime() ? 'Initializing D3D11VA...' : 'Browser Preview Engine',
    mpvAvailable: false
  });

  recents = $state<RecentMediaItem[]>([]);
  folders = $state<PinnedFolder[]>([]);
  dlnaDevices = $state<DlnaDevice[]>([]);
  ambientGlow = $state<AmbientCornerColors>({
    topLeft: 'rgba(99, 102, 241, 0.14)',
    topRight: 'rgba(59, 130, 246, 0.10)',
    bottomLeft: 'rgba(17, 17, 22, 0.18)',
    bottomRight: 'rgba(99, 102, 241, 0.12)'
  });

  // UI view & overlay states
  viewMode = $state<'home' | 'player'>('home');
  osdVisible = $state(true);
  isFullscreen = $state(false);
  isPip = $state(false);
  theaterMode = $state(false);
  screenLocked = $state(false);
  geekHudVisible = $state(false);

  commandPaletteOpen = $state(false);
  settingsOpen = $state(false);
  settingsTab = $state<SettingsTabId>('playback');
  quickPopoverOpen = $state(false);
  castPopoverOpen = $state(false);
  mediaInfoItem = $state<RecentMediaItem | null>(null);

  // Toast OSD feedback
  toastMessage = $state<string | null>(null);
  loopA = $state<number | null>(null);
  loopB = $state<number | null>(null);
  trackLoop = $state(false);
  nextEpisodePath = $state<string | null>(null);
  prevEpisodePath = $state<string | null>(null);
  sleepRemainingSec = $state<number>(0);

  isScrubbing = $state(false);
  isAdjustingVolume = $state(false);
  isRecordingShortcut = $state(false);
  private spaceDownOwned = false;

  // Space-hold 2x boost tracking
  private spaceHeldTimer: number | null = null;
  private spaceBoostActive = $state(false);
  private speedBeforeBoost = 1.0;

  private osdTimer: number | null = null;
  private toastTimer: number | null = null;
  private ambientInterval: number | null = null;
  private sleepInterval: number | null = null;
  private initialized = false;

  // Browser HTML5 fallback elements for standalone testing
  private htmlVideoEl: HTMLVideoElement | null = null;
  private audioCtx: AudioContext | null = null;
  private gainNode: GainNode | null = null;
  private biquadNodes: BiquadFilterNode[] = [];
  private compressorNode: DynamicsCompressorNode | null = null;

  // Derived counters enforcing <= 2 active backdrop-filter: blur(20px) surfaces simultaneously
  blurBudgetSlots = $derived.by(() => {
    const activeOverlays =
      (this.commandPaletteOpen ? 1 : 0) +
      (this.settingsOpen ? 1 : 0) +
      (this.quickPopoverOpen ? 1 : 0) +
      (this.castPopoverOpen ? 1 : 0);
    return {
      allowModalBlur: true,
      allowDockBlur: activeOverlays < 2 && this.osdVisible && this.viewMode === 'player',
      allowTopBarBlur: activeOverlays === 0 && this.osdVisible && this.viewMode === 'player'
    };
  });

  heroRecent = $derived(this.recents.length > 0 ? this.recents[0] : null);
  isAudioMode = $derived(
    this.snapshot.mediaType === 'audio' || isAudioPath(this.snapshot.activePath)
  );

  async init(): Promise<void> {
    if (this.initialized) return;
    this.initialized = true;

    this.config = await bridge.getConfig();
    this.applyThemeVars();
    await this.refreshLibrary();

    if (isTauriRuntime()) {
      const { listen } = await import('@tauri-apps/api/event');
      const snap = await bridge.getSnapshot();
      if (snap) this.snapshot = snap;

      await listen<PlaybackSnapshot>('playback:snapshot', (ev) => {
        const incoming = ev.payload;
        this.snapshot = {
          ...incoming,
          positionSec: this.isScrubbing ? this.snapshot.positionSec : incoming.positionSec,
          volumePct: this.isAdjustingVolume ? this.snapshot.volumePct : incoming.volumePct
        };
        if (
          !this.isScrubbing &&
          !this.snapshot.mpvAvailable &&
          this.loopA !== null &&
          this.loopB !== null &&
          this.snapshot.positionSec >= this.loopB
        ) {
          void bridge.seekAbsolute(this.loopA);
        }
      });

      await listen('playback:ended', async () => {
        if (this.trackLoop && this.snapshot.activePath) {
          await this.openMedia(this.snapshot.activePath, false);
          return;
        }
        if (this.config.playback.autoShutdownAfterPlayback) {
          this.showToast('Playback ended — shutting down in 15s');
          await bridge.triggerSleepShutdown().catch(() => {});
          return;
        }
        if (this.config.playback.autoPlayNextInFolder && this.nextEpisodePath) {
          const next = this.nextEpisodePath;
          this.showToast(this.isAudioMode ? 'Playing next track' : 'Playing next episode');
          await this.openMedia(next, false);
        }
      });

      await listen('playback:stopped', async () => {
        this.viewMode = 'home';
        await this.refreshLibrary();
      });

      const { getCurrentWindow } = await import('@tauri-apps/api/window');
      await getCurrentWindow().onDragDropEvent(async (event) => {
        if (event.payload.type === 'drop' && event.payload.paths.length > 0) {
          await this.openMedia(event.payload.paths[0], true);
        }
      });

      const launchFile = await bridge.takeLaunchMediaPath();
      if (launchFile) {
        await this.openMedia(launchFile, true);
      }
    }

    this.startAmbientLoop();
  }

  attachHtmlVideo(el: HTMLVideoElement | null): void {
    this.htmlVideoEl = el;
    if (!el || isTauriRuntime()) return;
    this.ensureWebAudioGraph(el);
  }

  private ensureWebAudioGraph(el: HTMLVideoElement): void {
    if (this.audioCtx) return;
    try {
      const ctx = new AudioContext();
      const source = ctx.createMediaElementSource(el);
      const filters = this.config.audioEq.eqBands.map((b) => {
        const f = ctx.createBiquadFilter();
        f.type = b.filterType;
        f.frequency.value = b.freqHz;
        f.Q.value = b.q;
        f.gain.value = this.config.audioEq.eqEnabled ? b.gainDb : 0;
        return f;
      });
      const gain = ctx.createGain();
      gain.gain.value = this.snapshot.volumePct / 100;
      const comp = ctx.createDynamicsCompressor();
      comp.threshold.value = -4;
      comp.ratio.value = 12;

      let chain: AudioNode = source;
      for (const f of filters) {
        chain.connect(f);
        chain = f;
      }
      chain.connect(gain);
      gain.connect(comp);
      comp.connect(ctx.destination);

      this.audioCtx = ctx;
      this.biquadNodes = filters;
      this.gainNode = gain;
      this.compressorNode = comp;
    } catch {
      // Browser autoplay/cross-origin fallback
    }
  }

  applyThemeVars(): void {
    if (typeof document === 'undefined') return;
    const root = document.documentElement;
    const hex = this.config.appearance.accentColor || '#6366F1';
    root.style.setProperty('--accent', hex);
    root.style.setProperty('--accent-glow', `${hex}61`);
  }

  async saveConfig(next: AppConfig): Promise<void> {
    this.config = await bridge.updateConfig(next);
    this.applyThemeVars();
    this.syncWebAudioDsp();
    if (isTauriRuntime()) {
      const onTop =
        this.config.appearance.alwaysOnTop === 'always' ||
        (this.config.appearance.alwaysOnTop === 'playing' &&
          this.viewMode === 'player' &&
          !this.snapshot.paused);
      await bridge.setWindowAlwaysOnTop(onTop);
    }
  }

  private syncWebAudioDsp(): void {
    if (!this.audioCtx || isTauriRuntime()) return;
    this.config.audioEq.eqBands.forEach((b, idx) => {
      const node = this.biquadNodes[idx];
      if (node) {
        node.frequency.value = b.freqHz;
        node.Q.value = b.q;
        node.gain.value = this.config.audioEq.eqEnabled ? b.gainDb : 0;
      }
    });
    if (this.gainNode) {
      this.gainNode.gain.value = this.snapshot.muted ? 0 : this.snapshot.volumePct / 100;
    }
    if (this.compressorNode) {
      this.compressorNode.threshold.value = this.config.audioEq.nightModeCompressor ? -20 : -3;
    }
  }

  async refreshLibrary(): Promise<void> {
    this.recents = await bridge.listRecents();
    this.folders = await bridge.listLibraryFolders();
  }

  async openMedia(path: string, resume = this.config.playback.autoResume): Promise<void> {
    const audioGuess = isAudioPath(path);
    const hadLoop = this.loopA !== null || this.loopB !== null;
    this.viewMode = 'player';
    this.loopA = null;
    this.loopB = null;
    if (hadLoop) {
      void bridge.setAbLoop(null, null);
    }
    this.commandPaletteOpen = false;
    this.snapshot.mediaType = audioGuess ? 'audio' : 'video';
    this.wakeOsd();

    if (isTauriRuntime()) {
      await bridge.openMedia(path, resume);
      this.nextEpisodePath = await bridge.getNextEpisode(path);
      this.prevEpisodePath = await bridge.getPrevEpisode(path);
      if (this.isPip) {
        await bridge.setMiniPlayer(true, audioGuess ? 'audio' : 'video');
      } else if (this.config.appearance.alwaysOnTop === 'playing') {
        await bridge.setWindowAlwaysOnTop(true);
      }
    } else {
      const cleanTitle = path.split(/[\\/]/).pop() || path;
      this.snapshot = {
        ...this.snapshot,
        activePath: path,
        title: cleanTitle.replace(/\.[^.]+$/, ''),
        folder: 'Local Preview',
        mediaType: audioGuess ? 'audio' : 'video',
        artist: '',
        album: '',
        coverDataUrl: '',
        paused: false,
        positionSec: 0
      };
      if (this.htmlVideoEl) {
        this.htmlVideoEl.src = path;
        await this.audioCtx?.resume().catch(() => {});
        await this.htmlVideoEl.play().catch(() => {});
      }
      if (!this.config.networkSystem.incognitoMode) {
        const existing = this.recents.filter((r) => r.path !== path);
        const ext = (cleanTitle.split('.').pop() || '').toUpperCase();
        const item: RecentMediaItem = {
          path,
          title: this.snapshot.title,
          folder: 'Local Preview',
          positionSec: 0,
          durationSec: this.snapshot.durationSec || 0,
          lastPlayedTs: Math.floor(Date.now() / 1000),
          resolutionLabel: audioGuess ? 'Audio' : '1080p',
          codecLabel: audioGuess ? (ext || 'AUDIO') : 'HEVC',
          hdrLabel: audioGuess ? 'Studio' : '10-bit',
          thumbnailDataUrl: '',
          pinned: false
        };
        this.recents = [item, ...existing].slice(0, 40);
        await bridge.saveRecentsLocal(this.recents);
      }
    }
  }

  async playNextTrack(): Promise<void> {
    if (this.nextEpisodePath) {
      await this.openMedia(this.nextEpisodePath, false);
    } else {
      this.showToast('End of folder queue');
    }
  }

  async playPrevTrack(): Promise<void> {
    if (this.prevEpisodePath) {
      await this.openMedia(this.prevEpisodePath, false);
    } else {
      await this.seekTo(0);
    }
  }

  async openLocalFileObject(file: File): Promise<void> {
    const url = URL.createObjectURL(file);
    const audio = file.type.startsWith('audio/') || isAudioPath(file.name);
    await this.openMedia(url, false);
    this.snapshot.title = file.name.replace(/\.[^.]+$/, '');
    this.snapshot.mediaType = audio ? 'audio' : 'video';
  }

  async goHome(): Promise<void> {
    this.quickPopoverOpen = false;
    this.castPopoverOpen = false;
    this.screenLocked = false;
    this.handleWindowBlur();
    if (this.loopA !== null || this.loopB !== null) {
      this.loopA = null;
      this.loopB = null;
      void bridge.setAbLoop(null, null);
    }
    if (this.isPip) {
      this.isPip = false;
      await bridge.setMiniPlayer(false, this.isAudioMode ? 'audio' : 'video');
    }
    if (this.isFullscreen) {
      this.isFullscreen = false;
      await bridge.setWindowFullscreen(false);
    }
    this.viewMode = 'home';
    await bridge.stopPlayback();
    if (this.htmlVideoEl) {
      this.htmlVideoEl.pause();
    }
    if (isTauriRuntime() && this.config.appearance.alwaysOnTop === 'playing') {
      await bridge.setWindowAlwaysOnTop(false);
    }
    await this.refreshLibrary();
  }

  wakeOsd(): void {
    if (!this.osdVisible) {
      this.osdVisible = true;
      void bridge.setOsdVisible(true);
    }
    if (this.osdTimer !== null) window.clearTimeout(this.osdTimer);
    if (
      this.viewMode === 'player' &&
      !this.snapshot.paused &&
      !this.quickPopoverOpen &&
      !this.settingsOpen &&
      !this.commandPaletteOpen &&
      !this.castPopoverOpen
    ) {
      this.osdTimer = window.setTimeout(() => {
        this.osdVisible = false;
        void bridge.setOsdVisible(false);
      }, this.config.appearance.osdTimeoutSec * 1000);
    }
  }

  showToast(msg: string): void {
    this.toastMessage = msg;
    if (this.toastTimer !== null) window.clearTimeout(this.toastTimer);
    this.toastTimer = window.setTimeout(() => {
      this.toastMessage = null;
    }, 1800);
  }

  async togglePause(): Promise<void> {
    const nextPaused = !this.snapshot.paused;
    this.snapshot.paused = nextPaused;
    this.wakeOsd();
    if (isTauriRuntime()) {
      await bridge.setPaused(nextPaused);
    } else if (this.htmlVideoEl) {
      if (!nextPaused) {
        await this.audioCtx?.resume().catch(() => {});
        await this.htmlVideoEl.play().catch(() => {});
      } else {
        this.htmlVideoEl.pause();
      }
    }
    this.showToast(nextPaused ? 'Paused' : 'Playing');
  }

  async toggleSubtitles(): Promise<void> {
    const subs = this.snapshot.tracks.filter((t) => t.trackType === 'sub');
    const active = subs.some((t) => t.selected);
    if (active) {
      await bridge.setTrack('sub', 0);
      this.showToast('Subtitles Off');
    } else if (subs.length > 0) {
      await bridge.setTrack('sub', subs[0].id);
      this.showToast(`Subtitles: ${subs[0].title || 'Track 1'}`);
    } else {
      this.showToast('No subtitle tracks detected');
    }
  }

  async cycleAudioTrack(): Promise<void> {
    const audios = this.snapshot.tracks.filter((t) => t.trackType === 'audio');
    if (audios.length === 0) {
      this.showToast('No audio tracks detected');
      return;
    }
    const idx = audios.findIndex((t) => t.selected);
    const next = audios[(idx + 1) % audios.length];
    await bridge.setTrack('audio', next.id);
    this.showToast(`Audio: ${next.title || next.lang || `Track #${next.id}`}`);
  }

  async seekTo(sec: number): Promise<void> {
    const clamped = Math.max(0, Math.min(sec, this.snapshot.durationSec || sec));
    this.snapshot.positionSec = clamped;
    this.wakeOsd();
    if (isTauriRuntime()) {
      await bridge.seekAbsolute(clamped);
    } else if (this.htmlVideoEl) {
      this.htmlVideoEl.currentTime = clamped;
    }
  }

  async seekBy(delta: number): Promise<void> {
    this.wakeOsd();
    if (isTauriRuntime()) {
      await bridge.seekRelative(delta);
    } else if (this.htmlVideoEl) {
      const next = Math.max(0, Math.min(this.htmlVideoEl.currentTime + delta, this.snapshot.durationSec));
      this.htmlVideoEl.currentTime = next;
      this.snapshot.positionSec = next;
    }
    this.showToast(`${delta > 0 ? '+' : ''}${delta}s`);
  }

  async setVolume(pct: number): Promise<void> {
    const max = this.config.audioEq.maxVolumeBoostPct;
    const clamped = Math.max(0, Math.min(max, Math.round(pct)));
    this.snapshot.volumePct = clamped;
    if (clamped > 0 && this.snapshot.muted) this.snapshot.muted = false;
    this.wakeOsd();
    if (isTauriRuntime()) {
      await bridge.setVolume(clamped);
    } else {
      this.syncWebAudioDsp();
    }
    this.showToast(`Volume ${clamped}%`);
  }

  async toggleMute(): Promise<void> {
    this.snapshot.muted = !this.snapshot.muted;
    this.wakeOsd();
    if (isTauriRuntime()) {
      await bridge.toggleMute();
    } else {
      this.syncWebAudioDsp();
    }
    this.showToast(this.snapshot.muted ? 'Muted' : `Volume ${Math.round(this.snapshot.volumePct)}%`);
  }

  async setSpeed(speed: number): Promise<void> {
    const clamped = Math.round(Math.max(0.25, Math.min(4.0, speed)) * 20) / 20;
    this.snapshot.speed = clamped;
    this.config.playback.playbackSpeed = clamped;
    this.wakeOsd();
    if (isTauriRuntime()) {
      await bridge.setSpeed(clamped);
    } else if (this.htmlVideoEl) {
      this.htmlVideoEl.playbackRate = clamped;
    }
    this.showToast(`Speed ${clamped.toFixed(2)}x`);
  }

  async setSubDelay(ms: number): Promise<void> {
    this.snapshot.subDelayMs = ms;
    this.config.subtitles.syncOffsetMs = ms;
    await bridge.setSubDelayMs(ms);
    this.showToast(`Subtitle sync ${ms >= 0 ? '+' : ''}${ms} ms`);
  }

  async setAudioDelay(ms: number): Promise<void> {
    this.snapshot.audioDelayMs = ms;
    this.config.audioEq.audioSyncOffsetMs = ms;
    await bridge.setAudioDelayMs(ms);
    this.showToast(`Audio sync ${ms >= 0 ? '+' : ''}${ms} ms`);
  }

  async toggleFullscreen(): Promise<void> {
    if (this.isPip) {
      this.isPip = false;
      await bridge.setMiniPlayer(false, this.isAudioMode ? 'audio' : 'video');
    }
    this.isFullscreen = !this.isFullscreen;
    await bridge.setWindowFullscreen(this.isFullscreen);
    this.wakeOsd();
  }

  async togglePip(): Promise<void> {
    if (!isTauriRuntime() && !this.isAudioMode && this.htmlVideoEl && document.pictureInPictureEnabled) {
      if (document.pictureInPictureElement) {
        await document.exitPictureInPicture().catch(() => {});
        this.isPip = false;
      } else {
        await this.htmlVideoEl.requestPictureInPicture().catch(() => {});
        this.isPip = true;
      }
      return;
    }
    const nextPip = !this.isPip;
    this.isPip = nextPip;
    if (nextPip && this.isFullscreen) {
      this.isFullscreen = false;
    }
    await bridge.setMiniPlayer(nextPip, this.isAudioMode ? 'audio' : 'video');
    this.wakeOsd();
    this.showToast(nextPip ? 'Mini Player Active' : 'Full Window Restored');
  }

  async takeSnapshot(): Promise<void> {
    const saved = await bridge.captureScreenshot();
    this.showToast(`Snapshot saved: ${saved.split(/[\\/]/).pop()}`);
  }

  async applyEqPreset(presetName: string): Promise<void> {
    const gains = EQ_PRESETS[presetName];
    if (!gains) return;
    const next = cloneConfig(this.config);
    next.audioEq.eqEnabled = presetName !== 'Flat';
    next.audioEq.eqPreset = presetName;
    next.audioEq.eqBands.forEach((b, i) => {
      b.gainDb = gains[i] ?? 0;
    });
    await this.saveConfig(next);
    this.showToast(`EQ: ${presetName}`);
  }

  async cycleAbLoop(): Promise<void> {
    if (this.loopA === null) {
      this.loopA = this.snapshot.positionSec;
      this.loopB = null;
      await bridge.setAbLoop(this.loopA, null);
      this.showToast(`Loop A set at ${formatTimecode(this.loopA)}`);
    } else if (this.loopB === null) {
      this.loopB = Math.max(this.loopA + 0.5, this.snapshot.positionSec);
      await bridge.setAbLoop(this.loopA, this.loopB);
      this.showToast(`A-B Loop: ${formatTimecode(this.loopA)} → ${formatTimecode(this.loopB)}`);
    } else {
      this.loopA = null;
      this.loopB = null;
      await bridge.setAbLoop(null, null);
      this.showToast('A-B Loop cleared');
    }
  }

  setSleepTimer(minutes: number): void {
    this.config.playback.sleepTimerMinutes = minutes;
    if (this.sleepInterval !== null) window.clearInterval(this.sleepInterval);
    if (minutes <= 0) {
      this.sleepRemainingSec = 0;
      return;
    }
    this.sleepRemainingSec = minutes * 60;
    this.sleepInterval = window.setInterval(async () => {
      this.sleepRemainingSec -= 1;
      if (this.sleepRemainingSec <= 0) {
        if (this.sleepInterval !== null) window.clearInterval(this.sleepInterval);
        await bridge.setPaused(true);
        if (this.config.playback.autoShutdownAfterPlayback) {
          await bridge.triggerSleepShutdown().catch(() => {});
        } else {
          this.showToast('Sleep timer paused playback');
        }
      }
    }, 1000);
  }

  async refreshDlna(): Promise<void> {
    if (!this.config.networkSystem.dlnaDiscovery) {
      this.dlnaDevices = [];
      return;
    }
    this.dlnaDevices = await bridge.scanDlnaDevices();
  }

  private startAmbientLoop(): void {
    if (this.ambientInterval !== null) window.clearInterval(this.ambientInterval);
    this.ambientInterval = window.setInterval(async () => {
      if (
        !this.config.appearance.ambientGlow ||
        this.viewMode !== 'player' ||
        this.snapshot.paused ||
        !this.snapshot.activePath
      ) {
        return;
      }
      if (isTauriRuntime()) {
        const res = await bridge
          .sampleAmbientGlow(this.snapshot.activePath, this.snapshot.positionSec)
          .catch(() => null);
        if (res) this.ambientGlow = res;
      }
    }, 2000); // 0.5 Hz ambient glow budget to limit ffmpeg subprocess spawns
  }

  private formatEventCombo(e: KeyboardEvent): string {
    const parts: string[] = [];
    if (e.ctrlKey || e.metaKey) parts.push('Ctrl');
    if (e.shiftKey && e.key.length > 1) parts.push('Shift');
    if (e.altKey) parts.push('Alt');
    const k = e.key === ' ' ? 'Space' : e.key.length === 1 ? e.key.toUpperCase() : e.key;
    parts.push(k);
    return parts.join('+');
  }

  private findBoundAction(e: KeyboardEvent): string | null {
    const combo = this.formatEventCombo(e).toLowerCase();
    const rawKey = (e.key === ' ' ? 'Space' : e.key).toLowerCase();
    for (const [action, binding] of Object.entries(this.config.shortcuts.bindings)) {
      const b = binding.toLowerCase();
      if (b === combo || (!e.ctrlKey && !e.metaKey && !e.altKey && b === rawKey)) {
        return action;
      }
    }
    return null;
  }

  handleKeyDown(e: KeyboardEvent): void {
    if (this.isRecordingShortcut) return;

    const target = e.target as HTMLElement | null;
    const isInput =
      target?.tagName === 'INPUT' || target?.tagName === 'TEXTAREA' || target?.isContentEditable;

    const action = this.findBoundAction(e);

    if (action === 'commandPalette') {
      e.preventDefault();
      this.commandPaletteOpen = !this.commandPaletteOpen;
      this.settingsOpen = false;
      return;
    }
    if (action === 'openSettings') {
      e.preventDefault();
      this.settingsOpen = !this.settingsOpen;
      this.commandPaletteOpen = false;
      return;
    }
    if (isInput) return;

    if (e.key === 'Escape') {
      if (this.commandPaletteOpen) {
        this.commandPaletteOpen = false;
        return;
      }
      if (this.settingsOpen) {
        this.settingsOpen = false;
        return;
      }
      if (this.quickPopoverOpen) {
        this.quickPopoverOpen = false;
        return;
      }
      if (this.castPopoverOpen) {
        this.castPopoverOpen = false;
        return;
      }
      if (this.mediaInfoItem) {
        this.mediaInfoItem = null;
        return;
      }
      if (this.isPip) {
        void this.togglePip();
        return;
      }
      if (this.isFullscreen) {
        void this.toggleFullscreen();
        return;
      }
      if (this.viewMode === 'player' && !this.screenLocked) {
        void this.goHome();
        return;
      }
    }

    if (this.viewMode !== 'player' || this.screenLocked || !action) return;

    if (action === 'playPause') {
      e.preventDefault();
      if (!e.repeat && this.spaceHeldTimer === null) {
        this.spaceDownOwned = true;
        this.speedBeforeBoost = this.snapshot.speed;
        this.spaceHeldTimer = window.setTimeout(() => {
          this.spaceBoostActive = true;
          void this.setSpeed(this.config.playback.holdSpaceBoostSpeed);
          this.showToast(`Boost ${this.config.playback.holdSpaceBoostSpeed.toFixed(1)}x`);
        }, 260);
      }
      return;
    }

    switch (action) {
      case 'seekBack':
        e.preventDefault();
        void this.seekBy(-this.config.playback.defaultSeekStepSec);
        break;
      case 'seekForward':
        e.preventDefault();
        void this.seekBy(this.config.playback.defaultSeekStepSec);
        break;
      case 'volumeUp':
        e.preventDefault();
        void this.setVolume(this.snapshot.volumePct + 5);
        break;
      case 'volumeDown':
        e.preventDefault();
        void this.setVolume(this.snapshot.volumePct - 5);
        break;
      case 'mute':
        void this.toggleMute();
        break;
      case 'fullscreen':
        void this.toggleFullscreen();
        break;
      case 'frameStepForward':
        void bridge.frameStep(1);
        this.showToast('Frame +1');
        break;
      case 'frameStepBackward':
        void bridge.frameStep(-1);
        this.showToast('Frame -1');
        break;
      case 'speedDecrease':
        void this.setSpeed(this.snapshot.speed - 0.1);
        break;
      case 'speedIncrease':
        void this.setSpeed(this.snapshot.speed + 0.1);
        break;
      case 'speedReset':
        void this.setSpeed(1.0);
        break;
      case 'cycleAspect': {
        const modes: AppConfig['videoGpu']['aspectRatio'][] = ['fit', 'fill', '16:9', '21:9', '4:3'];
        const idx = modes.indexOf(this.config.videoGpu.aspectRatio);
        const nextAspect = modes[(idx + 1) % modes.length];
        const nextCfg = cloneConfig(this.config);
        nextCfg.videoGpu.aspectRatio = nextAspect;
        void this.saveConfig(nextCfg);
        this.showToast(`Aspect: ${nextAspect.toUpperCase()}`);
        break;
      }
      case 'screenshot':
        void this.takeSnapshot();
        break;
      case 'toggleGeekHud':
        e.preventDefault();
        this.geekHudVisible = !this.geekHudVisible;
        break;
      case 'subSyncEarlier':
        void this.setSubDelay(this.snapshot.subDelayMs - 50);
        break;
      case 'subSyncLater':
        void this.setSubDelay(this.snapshot.subDelayMs + 50);
        break;
      case 'toggleSubtitles':
        void this.toggleSubtitles();
        break;
      case 'cycleAudioTrack':
        void this.cycleAudioTrack();
        break;
      case 'abLoop':
        void this.cycleAbLoop();
        break;
      case 'goHome':
        void this.goHome();
        break;
    }
  }

  handleKeyUp(e: KeyboardEvent): void {
    if (!this.spaceDownOwned) return;
    const action = this.findBoundAction(e);
    if (action === 'playPause' || e.key === ' ') {
      e.preventDefault();
      this.spaceDownOwned = false;
      if (this.spaceHeldTimer !== null) {
        window.clearTimeout(this.spaceHeldTimer);
        this.spaceHeldTimer = null;
      }
      if (this.spaceBoostActive) {
        this.spaceBoostActive = false;
        void this.setSpeed(this.speedBeforeBoost);
      } else if (this.viewMode === 'player' && !this.screenLocked) {
        void this.togglePause();
      }
    }
  }

  handleWindowBlur(): void {
    if (this.spaceHeldTimer !== null) {
      window.clearTimeout(this.spaceHeldTimer);
      this.spaceHeldTimer = null;
    }
    this.spaceDownOwned = false;
    if (this.spaceBoostActive) {
      this.spaceBoostActive = false;
      void this.setSpeed(this.speedBeforeBoost);
    }
  }
}

export const playerState = new AetherPlayerStore();
