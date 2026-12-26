import { applyProgress } from "../app/libraryState";
import type {
  AppSnapshot,
  Backend,
  BackendEventHandlers,
  DownloadFormat,
  LibrarySnapshot,
  QueueEntry,
  Settings,
  ToolStatus,
  VideoInfo,
} from "./types";

export interface DemoOptions {
  settings?: Partial<Settings>;
  library?: LibrarySnapshot;
  tools?: ToolStatus[];
  videoInfo?: Partial<VideoInfo>;
  /** Prozent pro Schritt. Bei 0 stehen alle Balken still. */
  progressPerTick?: number;
  responseDelay?: number;
}

const TICK_MILLISECONDS = 500;
const MAX_PARALLEL_DOWNLOADS = 2;
const HOME_FOLDER = "/Users/demo";

const DEFAULT_SETTINGS: Settings = {
  language: "en",
  downloadMode: "video",
  presets: { video: "best", audio: "mp3" },
  textSize: "medium",
  accentColor: "coral",
  highContrast: false,
  reducedMotion: false,
  downloadFolder: `${HOME_FOLDER}/Downloads/yt-dpl-suite`,
};

/** Baut einen fertigen Programmstatus, einzelne Felder lassen sich ersetzen. */
export function readyTool(tool: ToolStatus["tool"], changes: Partial<ToolStatus> = {}): ToolStatus {
  const versions = { ytDlp: "2026.12.12", ffmpeg: "9.1", deno: "2.9.10" };
  return {
    tool,
    phase: "ready",
    version: versions[tool],
    origin: "managed",
    percent: null,
    updateState: "upToDate",
    failure: null,
    ...changes,
  };
}

/** Ersatz für den Rust-Teil: im Browser beim Entwickeln und in Tests. */
export class DemoBackend implements Backend {
  readonly calls: string[] = [];
  private handlers: BackendEventHandlers | null = null;
  private settings: Settings;
  private library: LibrarySnapshot;
  private tools: ToolStatus[];
  private nextId = 1;
  private timer: ReturnType<typeof setInterval> | undefined;

  constructor(private readonly options: DemoOptions = {}) {
    this.settings = { ...DEFAULT_SETTINGS, ...options.settings };
    this.library = options.library ?? { queue: [], completed: [] };
    this.tools = options.tools ?? [readyTool("ytDlp"), readyTool("ffmpeg"), readyTool("deno")];
  }

  async loadSnapshot(): Promise<AppSnapshot> {
    return {
      settings: this.settings,
      defaultSettings: DEFAULT_SETTINGS,
      library: this.library,
      tools: this.tools,
      homeFolder: HOME_FOLDER,
    };
  }

  async subscribe(handlers: BackendEventHandlers) {
    clearInterval(this.timer);
    this.handlers = handlers;
    const timer = setInterval(() => this.advanceDownloads(), TICK_MILLISECONDS);
    this.timer = timer;
    return () => {
      clearInterval(timer);
      if (this.handlers === handlers) this.handlers = null;
    };
  }

  /** Der Text im Link bestimmt, welcher Fehler gezeigt wird. */
  async fetchVideoInfo(link: string): Promise<VideoInfo> {
    this.calls.push(`fetchVideoInfo ${link}`);
    await this.wait();
    if (!/^https?:\/\/\S+\.\S+/.test(link)) throw "invalidLink";
    if (link.includes("unavailable")) throw "videoUnavailable";
    if (link.includes("offline")) throw "connectionLost";
    return {
      link,
      title: "Lofi Coding Session — Two Hours of Calm",
      channel: "Quiet Hours",
      durationSeconds: 7457,
      thumbnailUrl: null,
      suggestedFileName: "Lofi Coding Session — Two Hours of Calm",
      ...this.options.videoInfo,
    };
  }

  async enqueueDownload(request: { link: string; fileName: string; format: DownloadFormat }) {
    const extension = request.format.mode === "video" ? "mp4" : request.format.preset;
    const title = `${request.fileName.trim() || "download"}.${extension}`;
    this.calls.push(`enqueueDownload ${title}`);
    const entry: QueueEntry = {
      id: `demo-${this.nextId++}`,
      title,
      format: request.format,
      status: "waiting",
      percent: 0,
      isFinishing: false,
      failure: null,
    };
    this.updateQueue([...this.library.queue, entry]);
    return title;
  }

  async pauseDownload(id: string) {
    this.calls.push(`pauseDownload ${id}`);
    this.changeEntry(id, { status: "paused" });
  }

  async restartDownload(id: string) {
    this.calls.push(`restartDownload ${id}`);
    this.changeEntry(id, { status: "waiting", failure: null });
  }

  async cancelDownload(id: string) {
    this.calls.push(`cancelDownload ${id}`);
    this.updateQueue(this.library.queue.filter((entry) => entry.id !== id));
  }

  async pauseAllDownloads() {
    this.calls.push("pauseAllDownloads");
    this.updateQueue(
      this.library.queue.map((entry) =>
        entry.status === "failed" ? entry : { ...entry, status: "paused" },
      ),
    );
  }

  async resumeAllDownloads() {
    this.calls.push("resumeAllDownloads");
    this.updateQueue(
      this.library.queue.map((entry) =>
        entry.status === "paused" ? { ...entry, status: "waiting" } : entry,
      ),
    );
  }

  async playCompleted(id: string) {
    this.calls.push(`playCompleted ${id}`);
    if (id.includes("missing")) throw "fileMissing";
  }

  async revealCompleted(id: string) {
    this.calls.push(`revealCompleted ${id}`);
  }

  async removeCompleted(id: string) {
    this.calls.push(`removeCompleted ${id}`);
    this.library = {
      ...this.library,
      completed: this.library.completed.filter((entry) => entry.id !== id),
    };
    this.handlers?.onLibraryChanged(this.library);
  }

  async clearCompleted() {
    this.calls.push("clearCompleted");
    this.library = { ...this.library, completed: [] };
    this.handlers?.onLibraryChanged(this.library);
  }

  async saveSettings(settings: Settings) {
    this.calls.push(`saveSettings ${JSON.stringify(settings)}`);
    this.settings = settings;
  }

  async chooseDownloadFolder(): Promise<string | null> {
    this.calls.push("chooseDownloadFolder");
    return `${HOME_FOLDER}/Movies`;
  }

  async checkForUpdates() {
    this.calls.push("checkForUpdates");
    this.showTools(this.tools.map((status) => ({ ...status, updateState: "checking" })));
    await this.wait();
    this.showTools(this.tools.map((status) => readyTool(status.tool, { origin: status.origin })));
  }

  async openToolWebsite(tool: string) {
    this.calls.push(`openToolWebsite ${tool}`);
  }

  async minimizeWindow() {
    this.calls.push("minimizeWindow");
  }

  async toggleMaximizeWindow() {
    this.calls.push("toggleMaximizeWindow");
  }

  async closeWindow() {
    this.calls.push("closeWindow");
  }

  /** Zeigt einen anderen Programmstand, als käme er vom Rust-Teil. */
  showTools(tools: ToolStatus[]) {
    this.tools = tools;
    this.handlers?.onToolsChanged(tools);
  }

  /** Meldet ein fertiges Update. */
  announceToolUpdate(tool: ToolStatus["tool"]) {
    this.handlers?.onToolUpdated(tool);
  }

  private wait() {
    return new Promise((resolve) => setTimeout(resolve, this.options.responseDelay ?? 900));
  }

  private changeEntry(id: string, changes: Partial<QueueEntry>) {
    this.updateQueue(
      this.library.queue.map((entry) => (entry.id === id ? { ...entry, ...changes } : entry)),
    );
  }

  /** Übernimmt die Liste und füllt freie Plätze mit wartenden Downloads. */
  private updateQueue(queue: QueueEntry[]) {
    let runningCount = queue.filter((entry) => entry.status === "downloading").length;
    const startedQueue = queue.map((entry): QueueEntry => {
      if (entry.status !== "waiting" || runningCount >= MAX_PARALLEL_DOWNLOADS) return entry;
      runningCount += 1;
      return { ...entry, status: "downloading" };
    });
    this.library = { ...this.library, queue: startedQueue };
    this.handlers?.onLibraryChanged(this.library);
  }

  /** Simuliert den Fortschritt aller laufenden Downloads. */
  private advanceDownloads() {
    const step = this.options.progressPerTick ?? 2.5;
    if (step === 0) return;
    for (const entry of this.library.queue.filter(({ status }) => status === "downloading")) {
      const percent = Math.min(100, entry.percent + step);
      if (percent < 100) {
        const progress = { id: entry.id, percent, isFinishing: percent > 95 };
        this.library = applyProgress(this.library, progress);
        this.handlers?.onDownloadProgressed(progress);
      } else {
        this.finishDownload(entry);
      }
    }
  }

  private finishDownload(entry: QueueEntry) {
    const finished = {
      id: entry.id,
      title: entry.title,
      format: entry.format,
      sizeBytes: 184_000_000,
    };
    this.library = { ...this.library, completed: [finished, ...this.library.completed] };
    this.updateQueue(this.library.queue.filter(({ id }) => id !== entry.id));
    this.handlers?.onDownloadFinished(entry.title);
  }
}
