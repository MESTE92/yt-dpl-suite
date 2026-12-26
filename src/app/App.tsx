import { useMemo, useRef } from "react";
import { MainWindow } from "./MainWindow";
import { useBackendData, type BackendNotifications } from "./useBackendData";

/** Lädt die Daten und zeigt danach das eigentliche Fenster. */
export function App() {
  const notificationsRef = useRef<BackendNotifications>({
    onDownloadFinished: () => {},
    onToolUpdated: () => {},
  });
  const snapshot = useBackendData(notificationsRef);
  const windowClass = useMemo(
    () => (navigator.userAgent.includes("Mac") ? "window window--rounded" : "window"),
    [],
  );

  return (
    <div className={windowClass}>
      {snapshot && <MainWindow snapshot={snapshot} notificationsRef={notificationsRef} />}
    </div>
  );
}
