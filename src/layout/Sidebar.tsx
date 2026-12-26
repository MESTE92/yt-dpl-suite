import { ArrowDownToLine, Check, ListVideo, Settings as SettingsIcon } from "lucide-react";
import type { ReactNode } from "react";
import { averagePercent } from "../app/libraryState";
import type { LibrarySnapshot } from "../backend/types";
import { Button } from "../components/Button";
import { ProgressRing } from "../components/ProgressRing";
import { fillText } from "../i18n/format";
import { useTranslation } from "../i18n/TranslationContext";

export type PageId = "download" | "queue" | "completed" | "settings";

interface SidebarProps {
  currentPage: PageId;
  library: LibrarySnapshot;
  displayFolder: string;
  onNavigate(page: PageId): void;
  onChangeFolder(): void;
}

const PAGE_ICONS: [PageId, ReactNode][] = [
  ["download", <ArrowDownToLine key="download" />],
  ["queue", <ListVideo key="queue" />],
  ["completed", <Check key="completed" />],
  ["settings", <SettingsIcon key="settings" />],
];

/** Navigation mit Fortschrittsring, Zähler und Zielordner. */
export function Sidebar(props: SidebarProps) {
  const text = useTranslation();
  const { queue, completed } = props.library;
  const queuePercent = averagePercent(queue);

  /** Zusatzanzeige rechts neben dem Namen einer Seite. */
  function renderIndicator(page: PageId) {
    if (page === "queue" && queue.length > 0) {
      const label = fillText(text.navigation.queueProgress, {
        count: queue.length,
        percent: Math.round(queuePercent),
      });
      return <ProgressRing count={queue.length} percent={queuePercent} label={label} />;
    }
    if (page === "completed" && completed.length > 0) {
      const label = fillText(text.navigation.completedCount, { count: completed.length });
      return (
        <span role="img" className="badge" aria-label={label}>
          {completed.length}
        </span>
      );
    }
    return null;
  }

  return (
    <nav aria-label={text.navigation.label} className="sidebar">
      {PAGE_ICONS.map(([page, icon]) => (
        <button
          key={page}
          type="button"
          className="nav-item"
          aria-current={props.currentPage === page ? "page" : undefined}
          onClick={() => props.onNavigate(page)}
        >
          <span aria-hidden="true" className="nav-item__icon">
            {icon}
          </span>
          <span className="nav-item__label">{text.navigation[page]}</span>
          {renderIndicator(page)}
        </button>
      ))}
      <div className="folder-card">
        <div className="folder-card__heading">
          <span aria-hidden="true" className="folder-icon" />
          {text.navigation.saveTo}
        </div>
        <div className="folder-card__path">{props.displayFolder}</div>
        <Button size="small" className="folder-card__button" onClick={props.onChangeFolder}>
          {text.navigation.changeFolder}
        </Button>
      </div>
    </nav>
  );
}
