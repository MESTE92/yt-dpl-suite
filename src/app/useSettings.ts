import { useCallback, useState } from "react";
import { useBackend } from "../backend/BackendContext";
import type { Settings } from "../backend/types";

/** Trennt die sofort sichtbare Vorschau von den gespeicherten Einstellungen. */
export function useSettings(initialSettings: Settings) {
  const backend = useBackend();
  const [settings, setSettings] = useState(initialSettings);
  const [savedSettings, setSavedSettings] = useState(initialSettings);

  const changeSettings = useCallback((changes: Partial<Settings>) => {
    setSettings((current) => ({ ...current, ...changes }));
  }, []);

  const saveSettings = useCallback(
    async (settingsToSave: Settings) => {
      await backend.saveSettings(settingsToSave);
      setSavedSettings(settingsToSave);
    },
    [backend],
  );

  return {
    settings,
    hasUnsavedChanges: !areSettingsEqual(settings, savedSettings),
    changeSettings,
    saveSettings,
  };
}

/** Vergleicht alle Felder, unabhängig von ihrer Reihenfolge. */
export function areSettingsEqual(left: Settings, right: Settings): boolean {
  const normalize = (settings: Settings) =>
    JSON.stringify(
      Object.entries({
        ...settings,
        presets: [settings.presets.video, settings.presets.audio],
      }).sort(([a], [b]) => a.localeCompare(b)),
    );
  return normalize(left) === normalize(right);
}
