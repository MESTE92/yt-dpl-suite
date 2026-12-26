//! Einstellungen der App: Felder, Standardwerte und Speichern.

use std::collections::HashSet;
use std::path::{Path, PathBuf};
use std::sync::Mutex;

use serde::{Deserialize, Serialize};

use crate::downloader::format::{AudioPreset, DownloadMode, VideoPreset};
use crate::error::{AppError, AppResult};
use crate::storage::{load_json, save_json};
use crate::sync::lock;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum Language {
    De,
    En,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum TextSize {
    Small,
    Medium,
    Large,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum AccentColor {
    Coral,
    Amber,
    Sky,
    Lavender,
    Rose,
    Mint,
    Pink,
}

/// Zuletzt gewählte Qualität, getrennt für Video und Audio.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct SelectedPresets {
    pub video: VideoPreset,
    pub audio: AudioPreset,
}

/// Alle Einstellungen, die einen Neustart überdauern.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct Settings {
    pub language: Language,
    pub download_mode: DownloadMode,
    pub presets: SelectedPresets,
    pub text_size: TextSize,
    pub accent_color: AccentColor,
    pub high_contrast: bool,
    pub reduced_motion: bool,
    pub download_folder: PathBuf,
}

impl Settings {
    /// Standardwerte. Die Sprache richtet sich nach dem Betriebssystem.
    pub fn defaults(download_folder: PathBuf, system_locale: Option<&str>) -> Self {
        let is_german = system_locale.is_some_and(|locale| locale.to_lowercase().starts_with("de"));
        Self {
            language: if is_german {
                Language::De
            } else {
                Language::En
            },
            download_mode: DownloadMode::Video,
            presets: SelectedPresets {
                video: VideoPreset::Best,
                audio: AudioPreset::Mp3,
            },
            text_size: TextSize::Medium,
            accent_color: AccentColor::Coral,
            high_contrast: false,
            reduced_motion: false,
            download_folder,
        }
    }
}

/// Hält die Einstellungen und merkt sich, welche Ordner der Nutzer freigegeben hat.
pub struct SettingsStore {
    file_path: PathBuf,
    current: Mutex<Settings>,
    approved_folders: Mutex<HashSet<PathBuf>>,
}

impl SettingsStore {
    /// Lädt gespeicherte Einstellungen oder beginnt mit den Standardwerten.
    pub fn open(file_path: PathBuf, defaults: Settings) -> Self {
        let mut approved_folders = HashSet::from([defaults.download_folder.clone()]);
        let current: Settings = load_json(&file_path).unwrap_or(defaults);
        approved_folders.insert(current.download_folder.clone());
        Self {
            file_path,
            current: Mutex::new(current),
            approved_folders: Mutex::new(approved_folders),
        }
    }

    /// Liefert eine Kopie der aktuellen Einstellungen.
    pub fn current(&self) -> Settings {
        lock(&self.current).clone()
    }

    /// Gibt einen Ordner frei, den der Nutzer im Systemdialog gewählt hat.
    pub fn approve_folder(&self, folder: &Path) {
        lock(&self.approved_folders).insert(folder.to_path_buf());
    }

    /// Speichert neue Einstellungen. Nicht freigegebene Ordner werden abgelehnt.
    pub fn save(&self, new_settings: Settings) -> AppResult<()> {
        if !lock(&self.approved_folders).contains(&new_settings.download_folder) {
            return Err(AppError::FolderNotApproved);
        }
        let mut current = lock(&self.current);
        save_json(&self.file_path, &new_settings)?;
        *current = new_settings;
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn default_settings() -> Settings {
        Settings::defaults(PathBuf::from("/musik/standard"), Some("de-DE"))
    }

    fn open_store(folder: &Path) -> SettingsStore {
        SettingsStore::open(folder.join("settings.json"), default_settings())
    }

    #[test]
    fn language_follows_the_operating_system() {
        let language_for = |locale| Settings::defaults(PathBuf::new(), locale).language;
        assert_eq!(language_for(Some("de-AT")), Language::De);
        assert_eq!(language_for(Some("fr-FR")), Language::En);
        assert_eq!(language_for(None), Language::En);
    }

    #[test]
    fn saved_settings_survive_a_restart() {
        let folder = tempfile::tempdir().unwrap();
        let mut changed = default_settings();
        changed.accent_color = AccentColor::Mint;
        changed.high_contrast = true;
        open_store(folder.path()).save(changed.clone()).unwrap();
        assert_eq!(open_store(folder.path()).current(), changed);
    }

    #[test]
    fn unapproved_folder_is_rejected() {
        let folder = tempfile::tempdir().unwrap();
        let store = open_store(folder.path());
        let mut changed = default_settings();
        changed.download_folder = "/etc".into();
        assert!(matches!(
            store.save(changed.clone()),
            Err(AppError::FolderNotApproved)
        ));
        assert_eq!(store.current(), default_settings());

        store.approve_folder(Path::new("/etc"));
        assert!(store.save(changed).is_ok());
    }

    #[test]
    fn broken_file_falls_back_to_defaults() {
        let folder = tempfile::tempdir().unwrap();
        std::fs::write(folder.path().join("settings.json"), "???").unwrap();
        assert_eq!(open_store(folder.path()).current(), default_settings());
    }

    #[test]
    fn unknown_values_from_the_interface_are_rejected() {
        let mut json = serde_json::to_value(default_settings()).unwrap();
        json["accentColor"] = "url(javascript:alert(1))".into();
        assert!(serde_json::from_value::<Settings>(json).is_err());
    }
}
