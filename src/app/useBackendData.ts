import { useEffect, useState } from "react";
import { useBackend } from "../backend/BackendContext";
import type { AppSnapshot, BackendEventHandlers } from "../backend/types";
import { applyProgress } from "./libraryState";

/** Meldungen, die nur einen Hinweis auslösen. */
export type BackendNotifications = Pick<
  BackendEventHandlers,
  "onDownloadFinished" | "onToolUpdated"
>;

/** Lädt den Anfangszustand und hält Listen und Programme danach aktuell. */
export function useBackendData(notificationsRef: React.RefObject<BackendNotifications>) {
  const backend = useBackend();
  const [snapshot, setSnapshot] = useState<AppSnapshot | null>(null);

  useEffect(() => {
    let isActive = true;
    let stopListening: (() => void) | undefined;
    const changeSnapshot = (change: (current: AppSnapshot) => AppSnapshot) =>
      setSnapshot((current) => current && change(current));

    async function connect() {
      // Erst zuhören, dann laden, damit dazwischen nichts verloren geht.
      const stop = await backend.subscribe({
        onLibraryChanged: (library) => changeSnapshot((current) => ({ ...current, library })),
        onToolsChanged: (tools) => changeSnapshot((current) => ({ ...current, tools })),
        onDownloadProgressed: (progress) =>
          changeSnapshot((current) => ({
            ...current,
            library: applyProgress(current.library, progress),
          })),
        onDownloadFinished: (title) => notificationsRef.current.onDownloadFinished(title),
        onToolUpdated: (tool) => notificationsRef.current.onToolUpdated(tool),
      });
      if (!isActive) return stop();
      stopListening = stop;
      const initialSnapshot = await backend.loadSnapshot();
      if (isActive) setSnapshot(initialSnapshot);
    }
    void connect();

    return () => {
      isActive = false;
      stopListening?.();
    };
  }, [backend, notificationsRef]);

  return snapshot;
}
