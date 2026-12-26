//! Liest und schreibt kleine JSON-Dateien im Datenordner der App.

use std::fs;
use std::io::{self, Write};
use std::path::Path;

use serde::Serialize;
use serde::de::DeserializeOwned;
use uuid::Uuid;

/// Lädt eine JSON-Datei. Eine beschädigte Datei wird beiseitegelegt statt gelöscht.
pub fn load_json<T: DeserializeOwned>(path: &Path) -> Option<T> {
    let content = fs::read(path).ok()?;
    match serde_json::from_slice(&content) {
        Ok(value) => Some(value),
        Err(_) => {
            let _ = fs::rename(path, path.with_extension("broken.json"));
            None
        }
    }
}

/// Speichert über eine Zwischendatei, damit nie eine halbe Datei entsteht.
pub fn save_json<T: Serialize>(path: &Path, value: &T) -> io::Result<()> {
    let parent_folder = path
        .parent()
        .ok_or_else(|| io::Error::other("Pfad ohne Ordner"))?;
    fs::create_dir_all(parent_folder)?;

    let temporary_path = path.with_extension(format!("{}.tmp", Uuid::new_v4()));
    let write_result = write_and_sync(&temporary_path, &serde_json::to_vec_pretty(value)?)
        .and_then(|()| fs::rename(&temporary_path, path));
    if write_result.is_err() {
        let _ = fs::remove_file(&temporary_path);
    }
    write_result
}

/// Schreibt alle Bytes und wartet, bis sie wirklich auf der Platte sind.
fn write_and_sync(path: &Path, content: &[u8]) -> io::Result<()> {
    let mut file = fs::File::create(path)?;
    file.write_all(content)?;
    file.sync_all()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn saved_value_can_be_loaded_again() {
        let folder = tempfile::tempdir().unwrap();
        let path = folder.path().join("daten").join("liste.json");
        save_json(&path, &vec!["Ä", "🎵"]).unwrap();
        assert_eq!(load_json::<Vec<String>>(&path).unwrap(), vec!["Ä", "🎵"]);
    }

    #[test]
    fn saving_leaves_no_temporary_files() {
        let folder = tempfile::tempdir().unwrap();
        let path = folder.path().join("liste.json");
        save_json(&path, &1).unwrap();
        save_json(&path, &2).unwrap();
        assert_eq!(fs::read_dir(folder.path()).unwrap().count(), 1);
        assert_eq!(load_json::<i32>(&path), Some(2));
    }

    #[test]
    fn broken_file_is_kept_as_backup() {
        let folder = tempfile::tempdir().unwrap();
        let path = folder.path().join("liste.json");
        fs::write(&path, "{kaputt").unwrap();
        assert_eq!(load_json::<i32>(&path), None);
        let backup = folder.path().join("liste.broken.json");
        assert_eq!(fs::read_to_string(backup).unwrap(), "{kaputt");
    }

    #[test]
    fn missing_file_loads_as_none() {
        let folder = tempfile::tempdir().unwrap();
        assert_eq!(load_json::<i32>(&folder.path().join("fehlt.json")), None);
    }
}
