export interface EqBandConfig {
  id: string;
  label: string;
  filterType: 'lowshelf' | 'peaking' | 'highshelf';
  freqHz: number;
  q: number;
  gainDb: number;
}

export interface PlaybackSettings {
  autoResume: boolean;
  autoPlayNextInFolder: boolean;
  defaultSeekStepSec: 5 | 10 | 30;
  playbackSpeed: number;
  holdSpaceBoostSpeed: number;
  sleepTimerMinutes: number;
  autoShutdownAfterPlayback: boolean;
}

export interface VideoGpuSettings {
  hwDecoder: 'd3d11va' | 'qsv' | 'dxva2' | 'sw';
  scaler: 'bilinear' | 'bicubic' | 'lanczos' | 'spline36';
  hdrTonemap: 'hable' | 'bt.2390' | 'reinhard';
  deinterlace: boolean;
  aspectRatio: 'fit' | 'fill' | '16:9' | '21:9' | '4:3';
  rotationDeg: 0 | 90 | 180 | 270;
  mirrorHorizontal: boolean;
  zoomPercent: number;
  panX: number;
  panY: number;
  brightness: number;
  contrast: number;
  saturation: number;
  gamma: number;
  hue: number;
}

export interface AudioEqSettings {
  outputMode: 'wasapi-shared' | 'wasapi-exclusive';
  outputDeviceId: string;
  maxVolumeBoostPct: number;
  softLimiter: boolean;
  nightModeCompressor: boolean;
  eqEnabled: boolean;
  eqPreset: string;
  eqBands: EqBandConfig[];
  pitchCorrection: boolean;
  channelDownmix: 'auto' | 'stereo' | 'mono' | '5.1';
  audioSyncOffsetMs: number;
}

export interface SubtitleSettings {
  primaryTrack: number;
  secondaryTrack: number;
  libassOverride: boolean;
  fontFamily: string;
  fontSize: number;
  fontWeight: number;
  textColor: string;
  outlineThickness: number;
  shadowDepth: number;
  boxOpacity: number;
  verticalMarginPx: number;
  syncOffsetMs: number;
}

export interface AppearanceSettings {
  theme: 'obsidian' | 'oled' | 'mica';
  accentColor: string;
  ambientGlow: boolean;
  osdTimeoutSec: number;
  alwaysOnTop: 'never' | 'always' | 'playing';
  borderlessSnapping: boolean;
  screenshotFormat: 'png' | 'webp';
  screenshotDir: string;
}

export interface ShortcutSettings {
  bindings: Record<string, string>;
  mouseWheelAction: 'volume' | 'seek';
  doubleClickAction: 'fullscreen' | 'play_pause';
  screenLockEnabled: boolean;
}

export interface NetworkSystemSettings {
  lanBufferMb: number;
  dlnaDiscovery: boolean;
  incognitoMode: boolean;
  maxThumbCacheEntries: number;
}

export interface AppConfig {
  playback: PlaybackSettings;
  videoGpu: VideoGpuSettings;
  audioEq: AudioEqSettings;
  subtitles: SubtitleSettings;
  appearance: AppearanceSettings;
  shortcuts: ShortcutSettings;
  networkSystem: NetworkSystemSettings;
}

export interface MediaTrackInfo {
  id: number;
  trackType: 'video' | 'audio' | 'sub' | string;
  title: string;
  lang: string;
  codec: string;
  selected: boolean;
  external: boolean;
}

export interface ChapterMarker {
  index: number;
  title: string;
  timeSec: number;
}

export interface GeekTelemetry {
  videoCodec: string;
  audioCodec: string;
  hwdecCurrent: string;
  width: number;
  height: number;
  fps: number;
  estimatedFps: number;
  droppedFrames: number;
  videoBitrateKbps: number;
  audioBitrateKbps: number;
  pixelFormat: string;
}

export interface PlaybackSnapshot {
  activePath: string | null;
  title: string;
  folder: string;
  mediaType: 'video' | 'audio' | string;
  artist: string;
  album: string;
  coverDataUrl: string;
  sampleRateHz: number;
  channels: number;
  paused: boolean;
  positionSec: number;
  durationSec: number;
  bufferedEndSec: number;
  volumePct: number;
  muted: boolean;
  speed: number;
  audioDelayMs: number;
  subDelayMs: number;
  chapters: ChapterMarker[];
  tracks: MediaTrackInfo[];
  telemetry: GeekTelemetry;
  backendStatus: string;
  mpvAvailable: boolean;
}

export interface RecentMediaItem {
  path: string;
  title: string;
  folder: string;
  positionSec: number;
  durationSec: number;
  lastPlayedTs: number;
  resolutionLabel: string;
  codecLabel: string;
  hdrLabel: string;
  thumbnailDataUrl: string;
  pinned: boolean;
}

export interface LibraryEntry {
  path: string;
  title: string;
  extension: string;
  sizeBytes: number;
  nextEpisodePath: string | null;
}

export interface PinnedFolder {
  path: string;
  label: string;
  fileCount: number;
  files: LibraryEntry[];
}

export interface ThumbnailResult {
  path: string;
  bucketSec: number;
  dataUrl: string;
  width: number;
  height: number;
}

export interface AmbientCornerColors {
  topLeft: string;
  topRight: string;
  bottomLeft: string;
  bottomRight: string;
}

export interface DlnaDevice {
  id: string;
  friendlyName: string;
  location: string;
  server: string;
}

export type SettingsTabId =
  | 'playback'
  | 'video'
  | 'audio'
  | 'subtitles'
  | 'appearance'
  | 'shortcuts'
  | 'network';
