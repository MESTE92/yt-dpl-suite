import { invoke } from "@tauri-apps/api/core";
import { listen } from "@tauri-apps/api/event";
import { getCurrentWindow } from "@tauri-apps/api/window";
import type { Backend } from "./types";

/** Verbindung zum Rust-Teil in der echten App. */
export const tauriBackend: Backend = {
  loadSnapshot: () => invoke("load_app_snapshot"),
  fetchVideoInfo: (link) => invoke("fetch_video_info", { link }),
  enqueueDownload: (request) => invoke("enqueue_download", { request }),
  pauseDownload: (id) => invoke("pause_download", { id }),
  restartDownload: (id) => invoke("restart_download", { id }),
  cancelDownload: (id) => invoke("cancel_download", { id }),
  pauseAllDownloads: () => invoke("pause_all_downloads"),
  resumeAllDownloads: () => invoke("resume_all_downloads"),
  playCompleted: (id) => invoke("play_completed", { id }),
  revealCompleted: (id) => invoke("reveal_completed", { id }),
  removeCompleted: (id) => invoke("remove_completed", { id }),
  clearCompleted: () => invoke("clear_completed"),
  saveSettings: (settings) => invoke("save_settings", { settings }),
  chooseDownloadFolder: () => invoke("choose_download_folder"),
  checkForUpdates: () => invoke("check_for_updates"),
  openToolWebsite: (tool) => invoke("open_tool_website", { tool }),
  minimizeWindow: () => getCurrentWindow().minimize(),
  toggleMaximizeWindow: () => getCurrentWindow().toggleMaximize(),
  closeWindow: () => getCurrentWindow().close(),

  async subscribe(handlers) {
    const stopListeners = await Promise.all([
      listen("library-changed", (event) => handlers.onLibraryChanged(event.payload as never)),
      listen("download-progressed", (event) =>
        handlers.onDownloadProgressed(event.payload as never),
      ),
      listen("download-finished", (event) => handlers.onDownloadFinished(event.payload as never)),
      listen("tools-changed", (event) => handlers.onToolsChanged(event.payload as never)),
      listen("tool-updated", (event) => handlers.onToolUpdated(event.payload as never)),
    ]);
    return () => stopListeners.forEach((stopListener) => stopListener());
  },
};
