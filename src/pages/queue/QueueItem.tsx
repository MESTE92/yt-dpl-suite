import { RotateCw } from "lucide-react";
import type { QueueEntry } from "../../backend/types";
import { Button } from "../../components/Button";
import { ProgressBar } from "../../components/ProgressBar";
import type { Translation } from "../../i18n/en";
import { fillText, formatDownloadFormat } from "../../i18n/format";
import { useTranslation } from "../../i18n/TranslationContext";

export interface QueueActions {
  onPause(id: string): void;
  onRestart(id: string): void;
  onCancel(id: string): void;
}

interface QueueItemProps extends QueueActions {
  entry: QueueEntry;
}

const BAR_STATES = {
  waiting: "paused",
  downloading: "active",
  paused: "paused",
  failed: "failed",
} as const;

/** Ein Download mit Status, Balken und passenden Aktionen. */
export function QueueItem({ entry, onPause, onRestart, onCancel }: QueueItemProps) {
  const text = useTranslation();
  const labelFor = (action: string) => `${action}: ${entry.title}`;
  const canPause = entry.status === "downloading" || entry.status === "waiting";

  return (
    <li className="card queue-item" data-status={entry.status}>
      <div className="queue-item__header">
        <div className="queue-item__text">
          <div className="entry-title">{entry.title}</div>
          <div className="queue-item__status">
            {formatDownloadFormat(entry.format, text)} · {describeStatus(entry, text)}
          </div>
        </div>
        <div className="entry-actions">
          {canPause && (
            <Button
              variant="subtle"
              size="small"
              aria-label={labelFor(text.queue.pause)}
              onClick={() => onPause(entry.id)}
            >
              {text.queue.pause}
            </Button>
          )}
          {entry.status === "paused" && (
            <Button
              variant="subtle"
              size="small"
              aria-label={labelFor(text.queue.resume)}
              onClick={() => onRestart(entry.id)}
            >
              {text.queue.resume}
            </Button>
          )}
          {entry.status === "failed" && (
            <Button
              variant="primary"
              size="small"
              icon={<RotateCw aria-hidden="true" />}
              aria-label={labelFor(text.queue.retry)}
              onClick={() => onRestart(entry.id)}
            >
              {text.queue.retry}
            </Button>
          )}
          <Button
            size="small"
            aria-label={labelFor(text.queue.cancel)}
            onClick={() => onCancel(entry.id)}
          >
            {text.queue.cancel}
          </Button>
        </div>
      </div>
      <div className="queue-item__progress">
        <ProgressBar label={entry.title} percent={entry.percent} state={BAR_STATES[entry.status]} />
        <div className="queue-item__percent">{Math.round(entry.percent)}%</div>
      </div>
    </li>
  );
}

/** Kurzer Statustext, bei Fehlern mit Grund. */
function describeStatus(entry: QueueEntry, text: Translation): string {
  if (entry.status === "failed") {
    const reason = text.failureReasons[entry.failure ?? "unknown"];
    return fillText(text.queue.failed, { reason });
  }
  return entry.status === "downloading" && entry.isFinishing
    ? text.queue.finishing
    : text.queue[entry.status];
}
