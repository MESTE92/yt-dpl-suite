import { RotateCcw } from "lucide-react";
import type { Settings, ToolId, ToolStatus } from "../../backend/types";
import { Button } from "../../components/Button";
import { changePreset, presetsForMode, selectedFormat } from "../../components/presetOptions";
import { SegmentedControl } from "../../components/SegmentedControl";
import { Switch } from "../../components/Switch";
import { useTranslation } from "../../i18n/TranslationContext";
import { AccentColorPicker } from "./AccentColorPicker";
import { ToolsSection } from "./ToolsSection";

interface SettingsPageProps {
  settings: Settings;
  displayFolder: string;
  hasUnsavedChanges: boolean;
  tools: ToolStatus[];
  onChange(changes: Partial<Settings>): void;
  onChangeFolder(): void;
  onSave(): void;
  onReset(): void;
  onCheckForUpdates(): void;
  onOpenWebsite(tool: ToolId): void;
}

/** Änderungen wirken sofort, gespeichert wird per Knopf oder beim Verlassen. */
export function SettingsPage(props: SettingsPageProps) {
  const text = useTranslation();
  const { settings, onChange, hasUnsavedChanges } = props;
  const presetGroupLabel =
    settings.downloadMode === "video" ? text.download.videoQuality : text.download.audioFormat;

  return (
    <div className="page page--settings">
      <h1 tabIndex={-1}>{text.navigation.settings}</h1>
      <section aria-label={text.navigation.settings} className="card settings-card">
        <div className="setting-row">
          <div className="setting-row__text setting-row__title">{text.settings.language}</div>
          <SegmentedControl
            label={text.settings.language}
            selected={settings.language}
            onSelect={(language) => onChange({ language })}
            options={[
              { value: "en", label: "English" },
              { value: "de", label: "Deutsch" },
            ]}
          />
        </div>
        <div className="setting-row">
          <div className="setting-row__text">
            <div className="setting-row__title">{text.settings.folder}</div>
            <div className="setting-row__path">{props.displayFolder}</div>
          </div>
          <Button variant="subtle" size="small" onClick={props.onChangeFolder}>
            {text.settings.chooseFolder}
          </Button>
        </div>
        <div className="setting-row">
          <div className="setting-row__text">
            <div className="setting-row__title">{text.settings.accentColor}</div>
            <div className="setting-row__hint">{text.accentColors[settings.accentColor]}</div>
          </div>
          <AccentColorPicker selected={settings.accentColor} onChange={onChange} />
        </div>
        <div className="setting-row setting-row--stacked">
          <div className="setting-row__title">{text.settings.defaultPreset}</div>
          <div className="setting-row__controls">
            <SegmentedControl
              label={text.settings.defaultPreset}
              selected={settings.downloadMode}
              onSelect={(downloadMode) => onChange({ downloadMode })}
              options={[
                { value: "video", label: text.download.video },
                { value: "audio", label: text.download.audio },
              ]}
            />
            <SegmentedControl
              label={presetGroupLabel}
              selected={selectedFormat(settings).preset}
              onSelect={(preset) => onChange(changePreset(settings, preset))}
              options={presetsForMode(settings).map((preset) => ({
                value: preset,
                label: text.presets[preset].label,
              }))}
            />
          </div>
        </div>
      </section>

      <h2 id="accessibility-title">{text.settings.accessibility}</h2>
      <section aria-labelledby="accessibility-title" className="card settings-card">
        <div className="setting-row">
          <div className="setting-row__text setting-row__title">{text.settings.textSize}</div>
          <SegmentedControl
            label={text.settings.textSize}
            selected={settings.textSize}
            onSelect={(textSize) => onChange({ textSize })}
            options={(["small", "medium", "large"] as const).map((size) => ({
              value: size,
              label: text.settings.textSizes[size],
            }))}
          />
        </div>
        <Switch
          label={text.settings.highContrast}
          hint={text.settings.highContrastHint}
          isOn={settings.highContrast}
          onToggle={(highContrast) => onChange({ highContrast })}
        />
        <Switch
          label={text.settings.reducedMotion}
          hint={text.settings.reducedMotionHint}
          isOn={settings.reducedMotion}
          onToggle={(reducedMotion) => onChange({ reducedMotion })}
        />
      </section>

      <ToolsSection
        tools={props.tools}
        onCheckForUpdates={props.onCheckForUpdates}
        onOpenWebsite={props.onOpenWebsite}
      />

      <div className="settings-footer">
        <Button icon={<RotateCcw aria-hidden="true" />} onClick={props.onReset}>
          {text.settings.reset}
        </Button>
        <div aria-live="polite" className="settings-footer__status">
          {hasUnsavedChanges ? text.settings.unsaved : text.settings.allSaved}
        </div>
        <Button
          variant={hasUnsavedChanges ? "primary" : "secondary"}
          className="settings-footer__save"
          aria-disabled={!hasUnsavedChanges}
          onClick={() => hasUnsavedChanges && props.onSave()}
        >
          {text.settings.save}
        </Button>
      </div>
    </div>
  );
}
