import type { CompletedEntry, QueueEntry, ToolStatus } from "../../src/backend/types";

/** Baut einen Eintrag der Warteschlange, einzelne Felder lassen sich ersetzen. */
export function queueEntry(changes: Partial<QueueEntry> = {}): QueueEntry {
  return {
    id: "queue-1",
    title: "Lofi Coding Session",
    format: { mode: "video", preset: "1080p" },
    status: "downloading",
    percent: 42,
    isFinishing: false,
    failure: null,
    ...changes,
  };
}

/** Baut einen fertigen Download, einzelne Felder lassen sich ersetzen. */
export function completedEntry(changes: Partial<CompletedEntry> = {}): CompletedEntry {
  return {
    id: "completed-1",
    title: "Synthwave Mix",
    format: { mode: "audio", preset: "mp3" },
    sizeBytes: 142_000_000,
    ...changes,
  };
}

/** Baut einen Programmstatus, einzelne Felder lassen sich ersetzen. */
export function toolStatus(
  tool: ToolStatus["tool"],
  changes: Partial<ToolStatus> = {},
): ToolStatus {
  return {
    tool,
    phase: "ready",
    version: "1.0",
    origin: "managed",
    percent: null,
    updateState: "upToDate",
    failure: null,
    ...changes,
  };
}

export const EXAMPLE_QUEUE: QueueEntry[] = [
  queueEntry({ id: "a", title: "Ocean Waves at Night", percent: 63 }),
  queueEntry({
    id: "b",
    title: "Synthwave Mix for Long Drives",
    format: { mode: "audio", preset: "mp3" },
    percent: 28,
  }),
  queueEntry({ id: "c", title: "Mountain Cabin Ambience", status: "waiting", percent: 0 }),
  queueEntry({
    id: "d",
    title: "City Rain Walk",
    status: "failed",
    percent: 37,
    failure: "connectionLost",
  }),
];

export const EXAMPLE_COMPLETED: CompletedEntry[] = [
  completedEntry({
    id: "e",
    title: "Forest Morning in Slow Motion",
    format: { mode: "video", preset: "best" },
    sizeBytes: 1_420_000_000,
  }),
  completedEntry({ id: "f", title: "Piano Sketches", sizeBytes: 86_000_000 }),
  completedEntry({
    id: "g",
    title: "Campfire Stories",
    format: { mode: "audio", preset: "opus" },
    sizeBytes: 41_300_000,
  }),
];
