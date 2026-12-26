import { Minus, Square, X } from "lucide-react";
import { APP_NAME } from "../app/appName";
import { useBackend } from "../backend/BackendContext";
import type { Language } from "../backend/types";
import { SegmentedControl } from "../components/SegmentedControl";
import { useTranslation } from "../i18n/TranslationContext";

interface TitleBarProps {
  language: Language;
  onLanguageChange(language: Language): void;
}

/** Eigene Titelleiste: verschieben, Sprache wechseln, Fensterknöpfe. */
export function TitleBar({ language, onLanguageChange }: TitleBarProps) {
  const text = useTranslation();
  const backend = useBackend();
  return (
    <header className="title-bar" data-tauri-drag-region>
      <div className="title-bar__brand" data-tauri-drag-region>
        <span aria-hidden="true" className="record-mark" data-tauri-drag-region />
        <span className="title-bar__name" data-tauri-drag-region>
          {APP_NAME}
        </span>
      </div>
      <SegmentedControl
        label={text.settings.language}
        size="small"
        selected={language}
        onSelect={onLanguageChange}
        options={[
          { value: "en", label: "EN", accessibleLabel: "EN – English" },
          { value: "de", label: "DE", accessibleLabel: "DE – Deutsch" },
        ]}
      />
      <div className="title-bar__window-buttons">
        <button
          type="button"
          aria-label={text.window.minimize}
          onClick={() => void backend.minimizeWindow()}
        >
          <Minus aria-hidden="true" />
        </button>
        <button
          type="button"
          aria-label={text.window.maximize}
          onClick={() => void backend.toggleMaximizeWindow()}
        >
          <Square aria-hidden="true" className="title-bar__maximize-icon" />
        </button>
        <button
          type="button"
          className="title-bar__close"
          aria-label={text.window.close}
          onClick={() => void backend.closeWindow()}
        >
          <X aria-hidden="true" />
        </button>
      </div>
    </header>
  );
}
