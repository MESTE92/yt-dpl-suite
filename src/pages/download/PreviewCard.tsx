import { ArrowDownToLine } from "lucide-react";
import { useState } from "react";
import type { Settings, VideoInfo } from "../../backend/types";
import { Button } from "../../components/Button";
import {
  changePreset,
  fileExtension,
  presetsForMode,
  selectedFormat,
} from "../../components/presetOptions";
import { formatDuration } from "../../i18n/format";
import { useTranslation } from "../../i18n/TranslationContext";

interface PreviewCardProps {
  info: VideoInfo;
  fileName: string;
  settings: Settings;
  isStarting: boolean;
  onFileNameChange(fileName: string): void;
  onSettingsChange(changes: Partial<Settings>): void;
  onDiscard(): void;
  onStart(): void;
}

/** Vorschau mit Dateiname, Qualität und Start-Knopf. */
export function PreviewCard(props: PreviewCardProps) {
  const text = useTranslation();
  const { info, settings } = props;
  const format = selectedFormat(settings);
  const details = [
    info.channel,
    info.durationSeconds === null ? null : formatDuration(info.durationSeconds),
  ].filter(Boolean);
  const presetLabel =
    settings.downloadMode === "video" ? text.download.videoQuality : text.download.audioFormat;

  return (
    <section aria-label={text.download.preview} className="card card--raised preview">
      <div className="preview__header">
        <Thumbnail key={info.thumbnailUrl} url={info.thumbnailUrl} />
        <div className="preview__details">
          <div className="preview__title">{info.title}</div>
          <div className="preview__meta">{details.join(" · ")}</div>
        </div>
      </div>
      <div className="field">
        <label htmlFor="file-name" className="field__label">
          {text.download.fileName}
        </label>
        <div className="field__box">
          <input
            id="file-name"
            type="text"
            autoComplete="off"
            className="field__input"
            value={props.fileName}
            onChange={(event) => props.onFileNameChange(event.target.value)}
          />
          <span className="field__suffix">{fileExtension(format)}</span>
        </div>
      </div>
      <div className="field">
        <div className="field__label">{presetLabel}</div>
        <div role="group" aria-label={presetLabel} className="preset-grid">
          {presetsForMode(settings).map((preset) => (
            <button
              key={preset}
              type="button"
              className="preset"
              aria-pressed={preset === format.preset}
              onClick={() => props.onSettingsChange(changePreset(settings, preset))}
            >
              <span className="preset__label">{text.presets[preset].label}</span>
              <span className="preset__hint">{text.presets[preset].hint}</span>
            </button>
          ))}
        </div>
      </div>
      <div className="preview__actions">
        <Button onClick={props.onDiscard}>{text.download.discard}</Button>
        <Button
          variant="primary"
          icon={<ArrowDownToLine aria-hidden="true" />}
          disabled={props.isStarting}
          onClick={props.onStart}
        >
          {text.download.start}
        </Button>
      </div>
    </section>
  );
}

/** Vorschaubild. Fehlt es oder lädt es nicht, bleibt das Streifenmuster. */
function Thumbnail({ url }: { url: string | null }) {
  const [hasFailed, setHasFailed] = useState(false);
  return (
    <div className="preview__thumbnail">
      {url && !hasFailed && (
        <img src={url} alt="" referrerPolicy="no-referrer" onError={() => setHasFailed(true)} />
      )}
    </div>
  );
}
