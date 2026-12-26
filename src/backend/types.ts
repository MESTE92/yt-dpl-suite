/** Datentypen, die Oberfläche und Rust-Teil gemeinsam nutzen. */

export type Language = "de" | "en";
export type DownloadMode = "video" | "audio";
export type VideoPreset = "best" | "1080p" | "720p";
export type AudioPreset = "mp3" | "opus" | "m4a";
export type TextSize = "small" | "medium" | "large";
export type AccentColor = "coral" | "amber" | "sky" | "lavender" | "rose" | "mint" | "pink";

export interface Settings {
  language: Language;
  downloadMode: DownloadMode;
  presets: { video: VideoPreset; audio: AudioPreset };
  textSize: TextSize;
  accentColor: AccentColor;
  highContrast: boolean;
  reducedMotion: boolean;
  downloadFolder: string;
}

export type DownloadFormat =
  { mode: "video"; preset: VideoPreset } | { mode: "audio"; preset: AudioPreset };

export type FailureReason =
  | "connectionLost"
  | "videoUnavailable"
  | "accessDenied"
  | "siteNotSupported"
  | "liveStream"
  | "diskFull"
  | "folderNotWritable"
  | "toolProblem"
  | "unknown";

/** Alle Fehlercodes, die ein Befehl liefern kann. */
export type ErrorCode =
  | FailureReason
  | "invalidLink"
  | "toolsMissing"
  | "entryNotFound"
  | "fileMissing"
  | "folderNotApproved"
  | "openFailed"
  | "storage";

export interface VideoInfo {
  link: string;
  title: string;
  channel: string | null;
  durationSeconds: number | null;
  thumbnailUrl: string | null;
  suggestedFileName: string;
}

export type DownloadStatus = "waiting" | "downloading" | "paused" | "failed";

export interface QueueEntry {
  id: string;
  title: string;
  format: DownloadFormat;
  status: DownloadStatus;
  percent: number;
  isFinishing: boolean;
  failure: FailureReason | null;
}

export interface CompletedEntry {
  id: string;
  title: string;
  format: DownloadFormat;
  sizeBytes: number;
}

export interface LibrarySnapshot {
  queue: QueueEntry[];
  completed: CompletedEntry[];
}

export type ToolId = "ytDlp" | "ffmpeg" | "deno";

export interface ToolStatus {
  tool: ToolId;
  phase: "checking" | "downloading" | "ready" | "failed";
  version: string | null;
  origin: "managed" | "system" | null;
  percent: number | null;
  updateState:
    | "notChecked"
    | "checking"
    | "upToDate"
    | "sufficient"
    | "downloading"
    | "waiting"
    | "unreachable"
    | "failed";
  failure: "noConnection" | "installFailed" | null;
}

export interface AppSnapshot {
  settings: Settings;
  defaultSettings: Settings;
  library: LibrarySnapshot;
  tools: ToolStatus[];
  homeFolder: string;
}

export interface DownloadRequest {
  link: string;
  fileName: string;
  format: DownloadFormat;
}

export interface DownloadProgress {
  id: string;
  percent: number;
  isFinishing: boolean;
}

/** Reaktionen auf Nachrichten des Rust-Teils. */
export interface BackendEventHandlers {
  onLibraryChanged(library: LibrarySnapshot): void;
  onDownloadProgressed(progress: DownloadProgress): void;
  onDownloadFinished(title: string): void;
  onToolsChanged(tools: ToolStatus[]): void;
  onToolUpdated(tool: ToolId): void;
}

/** Alles, was die Oberfläche vom Rest der App braucht. */
export interface Backend {
  loadSnapshot(): Promise<AppSnapshot>;
  subscribe(handlers: BackendEventHandlers): Promise<() => void>;
  fetchVideoInfo(link: string): Promise<VideoInfo>;
  enqueueDownload(request: DownloadRequest): Promise<string>;
  pauseDownload(id: string): Promise<void>;
  restartDownload(id: string): Promise<void>;
  cancelDownload(id: string): Promise<void>;
  pauseAllDownloads(): Promise<void>;
  resumeAllDownloads(): Promise<void>;
  playCompleted(id: string): Promise<void>;
  revealCompleted(id: string): Promise<void>;
  removeCompleted(id: string): Promise<void>;
  clearCompleted(): Promise<void>;
  saveSettings(settings: Settings): Promise<void>;
  chooseDownloadFolder(): Promise<string | null>;
  checkForUpdates(): Promise<void>;
  openToolWebsite(tool: ToolId): Promise<void>;
  minimizeWindow(): Promise<void>;
  toggleMaximizeWindow(): Promise<void>;
  closeWindow(): Promise<void>;
}
