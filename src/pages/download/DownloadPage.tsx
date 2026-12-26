import { useState, type FormEvent } from "react";
import type { VideoPreview } from "../../app/useVideoPreview";
import type { DownloadRequest, Settings } from "../../backend/types";
import { Alert } from "../../components/Alert";
import { Button } from "../../components/Button";
import { selectedFormat } from "../../components/presetOptions";
import { SegmentedControl } from "../../components/SegmentedControl";
import { useTranslation } from "../../i18n/TranslationContext";
import { HeroObject } from "./HeroObject";
import { PreviewCard } from "./PreviewCard";

interface DownloadPageProps {
  videoPreview: VideoPreview;
  settings: Settings;
  isDownloading: boolean;
  onSettingsChange(changes: Partial<Settings>): void;
  onStartDownload(request: DownloadRequest): Promise<void>;
}

/** Link einfügen, Vorschau ansehen, Format wählen und starten. */
export function DownloadPage(props: DownloadPageProps) {
  const text = useTranslation();
  const { videoPreview, settings } = props;
  const { preview } = videoPreview;
  const [isStarting, setIsStarting] = useState(false);
  const isLoading = preview.step === "loading";

  function handleSubmit(event: FormEvent) {
    event.preventDefault();
    if (!isLoading) void videoPreview.loadPreview();
  }

  /** Sperrt den Knopf, damit ein Doppelklick nicht zwei Downloads startet. */
  async function startDownload(link: string) {
    setIsStarting(true);
    try {
      await props.onStartDownload({
        link,
        fileName: videoPreview.fileName,
        format: selectedFormat(settings),
      });
    } finally {
      setIsStarting(false);
    }
  }

  return (
    <div className="page page--download">
      <h1 tabIndex={-1}>{text.download.title}</h1>
      <form className="link-form" onSubmit={handleSubmit} noValidate>
        <label htmlFor="video-link" className="visually-hidden">
          {text.download.linkLabel}
        </label>
        <input
          id="video-link"
          type="text"
          inputMode="url"
          autoComplete="off"
          autoCapitalize="off"
          autoCorrect="off"
          spellCheck={false}
          className="link-form__input"
          placeholder={text.download.linkPlaceholder}
          value={videoPreview.link}
          aria-invalid={preview.step === "error"}
          aria-describedby="link-error"
          onChange={(event) => videoPreview.changeLink(event.target.value)}
        />
        <Button type="submit" variant="primary" aria-disabled={isLoading}>
          {isLoading ? text.download.fetching : text.download.fetchInfo}
        </Button>
      </form>
      <div id="link-error" role="alert">
        {preview.step === "error" && <Alert {...text.errors[preview.code]} />}
      </div>
      <div className="mode-switch">
        <span aria-hidden="true" className="field__label">
          {text.download.modeLabel}
        </span>
        <SegmentedControl
          label={text.download.modeLabel}
          size="large"
          selected={settings.downloadMode}
          onSelect={(downloadMode) => props.onSettingsChange({ downloadMode })}
          options={[
            { value: "video", label: text.download.video },
            { value: "audio", label: text.download.audio },
          ]}
        />
      </div>
      {preview.step === "ready" ? (
        <PreviewCard
          info={preview.info}
          fileName={videoPreview.fileName}
          settings={settings}
          isStarting={isStarting}
          onFileNameChange={videoPreview.setFileName}
          onSettingsChange={props.onSettingsChange}
          onDiscard={videoPreview.discardPreview}
          onStart={() => void startDownload(preview.info.link)}
        />
      ) : (
        <div className="empty-download">
          <HeroObject mode={settings.downloadMode} isDownloading={props.isDownloading} />
          <div className="empty-download__title">
            {settings.downloadMode === "video"
              ? text.download.emptyVideoTitle
              : text.download.emptyAudioTitle}
          </div>
          <div className="empty-download__hint">{text.download.emptyHint}</div>
        </div>
      )}
    </div>
  );
}
