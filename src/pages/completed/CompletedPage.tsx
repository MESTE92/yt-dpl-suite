import { Check, Play } from "lucide-react";
import { useState } from "react";
import type { CompletedEntry, Language } from "../../backend/types";
import { Button } from "../../components/Button";
import { ConfirmDialog } from "../../components/ConfirmDialog";
import { formatDownloadFormat, formatFileSize } from "../../i18n/format";
import { useTranslation } from "../../i18n/TranslationContext";

interface CompletedPageProps {
  completed: CompletedEntry[];
  language: Language;
  onPlay(id: string): void;
  onReveal(id: string): void;
  onRemove(id: string): void;
  onClear(): void;
}

/** Fertige Downloads. Entfernen löscht nur den Eintrag, nie die Datei. */
export function CompletedPage(props: CompletedPageProps) {
  const text = useTranslation();
  const [isConfirming, setIsConfirming] = useState(false);
  const labelFor = (action: string, entry: CompletedEntry) => `${action}: ${entry.title}`;

  function clearList() {
    setIsConfirming(false);
    props.onClear();
  }

  return (
    <div className="page">
      <div className="page__header">
        <h1 tabIndex={-1}>{text.navigation.completed}</h1>
        {props.completed.length > 0 && (
          <Button className="page__action" onClick={() => setIsConfirming(true)}>
            {text.completed.clearList}
          </Button>
        )}
      </div>
      {props.completed.length === 0 ? (
        <div className="empty-list">{text.completed.empty}</div>
      ) : (
        <ul className="entry-list">
          {props.completed.map((entry) => (
            <li key={entry.id} className="card completed-item">
              <span aria-hidden="true" className="completed-item__check">
                <Check />
              </span>
              <div className="completed-item__text">
                <div className="entry-title">{entry.title}</div>
                <div className="entry-meta">
                  {formatDownloadFormat(entry.format, text)} ·{" "}
                  {formatFileSize(entry.sizeBytes, props.language)}
                </div>
              </div>
              <div className="entry-actions">
                <Button
                  variant="subtle"
                  size="small"
                  icon={<Play aria-hidden="true" />}
                  aria-label={labelFor(text.completed.play, entry)}
                  onClick={() => props.onPlay(entry.id)}
                >
                  {text.completed.play}
                </Button>
                <Button
                  variant="subtle"
                  size="small"
                  aria-label={labelFor(text.completed.reveal, entry)}
                  onClick={() => props.onReveal(entry.id)}
                >
                  {text.completed.reveal}
                </Button>
                <Button
                  size="small"
                  aria-label={labelFor(text.completed.remove, entry)}
                  onClick={() => props.onRemove(entry.id)}
                >
                  {text.completed.remove}
                </Button>
              </div>
            </li>
          ))}
        </ul>
      )}
      {isConfirming && (
        <ConfirmDialog
          title={text.completed.confirmTitle}
          body={text.completed.confirmBody}
          confirmLabel={text.completed.confirmClear}
          cancelLabel={text.completed.keepList}
          onConfirm={clearList}
          onCancel={() => setIsConfirming(false)}
        />
      )}
    </div>
  );
}
