import type { DownloadProgress, LibrarySnapshot, QueueEntry } from "../backend/types";

/** Trägt den Fortschritt ein. Unbekannte Einträge ändern nichts. */
export function applyProgress(
  library: LibrarySnapshot,
  progress: DownloadProgress,
): LibrarySnapshot {
  return {
    ...library,
    queue: library.queue.map((entry) =>
      entry.id === progress.id
        ? { ...entry, percent: progress.percent, isFinishing: progress.isFinishing }
        : entry,
    ),
  };
}

/** Durchschnitt aller Einträge für den Ring in der Seitenleiste. */
export function averagePercent(queue: QueueEntry[]): number {
  if (queue.length === 0) return 0;
  return queue.reduce((sum, entry) => sum + entry.percent, 0) / queue.length;
}

/** Läuft oder wartet mindestens ein Download? */
export function hasActiveDownloads(queue: QueueEntry[]): boolean {
  return queue.some(({ status }) => status === "downloading" || status === "waiting");
}
