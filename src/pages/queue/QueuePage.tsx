import { hasActiveDownloads } from "../../app/libraryState";
import type { QueueEntry } from "../../backend/types";
import { Button } from "../../components/Button";
import { useTranslation } from "../../i18n/TranslationContext";
import { QueueItem, type QueueActions } from "./QueueItem";

interface QueuePageProps extends QueueActions {
  queue: QueueEntry[];
  onPauseAll(): void;
  onResumeAll(): void;
}

/** Alle Downloads, die noch nicht fertig sind. */
export function QueuePage({ queue, onPauseAll, onResumeAll, ...actions }: QueuePageProps) {
  const text = useTranslation();
  const canPauseAll = hasActiveDownloads(queue);
  const canResumeAll = !canPauseAll && queue.some(({ status }) => status === "paused");
  return (
    <div className="page">
      <div className="page__header">
        <h1 tabIndex={-1}>{text.navigation.queue}</h1>
        {(canPauseAll || canResumeAll) && (
          <Button onClick={canResumeAll ? onResumeAll : onPauseAll} className="page__action">
            {canResumeAll ? text.queue.resumeAll : text.queue.pauseAll}
          </Button>
        )}
      </div>
      {queue.length === 0 ? (
        <div className="empty-list">{text.queue.empty}</div>
      ) : (
        <ul className="entry-list">
          {queue.map((entry) => (
            <QueueItem key={entry.id} entry={entry} {...actions} />
          ))}
        </ul>
      )}
    </div>
  );
}
