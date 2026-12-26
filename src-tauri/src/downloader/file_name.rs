//! Macht aus Titeln sichere Dateinamen und findet einen freien Platz im Ordner.

use std::fs::{self, OpenOptions};
use std::io;
use std::path::{Path, PathBuf};

const FALLBACK_NAME: &str = "download";
/// Dateisysteme erlauben 255 Bytes. Der Rest bleibt für Nummer und Endung.
const MAX_NAME_BYTES: usize = 200;
const MAX_NAME_ATTEMPTS: u32 = 10_000;

/// Entfernt verbotene Zeichen, reservierte Windows-Namen und Überlänge.
pub fn sanitize_file_name(raw_name: &str) -> String {
    let replaced: String = raw_name
        .chars()
        .filter(|character| !character.is_control() && !is_invisible_direction_mark(*character))
        .map(|character| match character {
            '/' | '\\' | ':' | '*' | '?' | '"' | '<' | '>' | '|' => ' ',
            other => other,
        })
        .collect();
    let single_spaced = replaced.split_whitespace().collect::<Vec<_>>().join(" ");
    let without_edges = trim_name_edges(&single_spaced);
    let shortened = trim_name_edges(shorten_to_bytes(without_edges, MAX_NAME_BYTES));

    if shortened.is_empty() {
        FALLBACK_NAME.to_owned()
    } else if is_reserved_on_windows(shortened) {
        format!("_{shortened}")
    } else {
        shortened.to_owned()
    }
}

/// Verschiebt eine fertige Datei in den Zielordner, ohne etwas zu überschreiben.
pub fn move_to_free_path(
    source: &Path,
    folder: &Path,
    name: &str,
    extension: &str,
) -> io::Result<PathBuf> {
    let target = reserve_free_path(folder, name, extension)?;
    let move_result = fs::rename(source, &target).or_else(|_| {
        // Umbenennen klappt nicht über Laufwerke hinweg, dann wird kopiert.
        fs::copy(source, &target).and_then(|_| fs::remove_file(source))
    });
    match move_result {
        Ok(()) => Ok(target),
        Err(error) => {
            let _ = fs::remove_file(&target);
            Err(error)
        }
    }
}

/// Legt eine leere Datei unter dem ersten freien Namen an, notfalls mit Nummer.
fn reserve_free_path(folder: &Path, name: &str, extension: &str) -> io::Result<PathBuf> {
    for number in 1..=MAX_NAME_ATTEMPTS {
        let file_name = match number {
            1 => format!("{name}.{extension}"),
            _ => format!("{name} ({number}).{extension}"),
        };
        let candidate = folder.join(file_name);
        match OpenOptions::new()
            .write(true)
            .create_new(true)
            .open(&candidate)
        {
            Ok(_) => return Ok(candidate),
            Err(error) if error.kind() == io::ErrorKind::AlreadyExists => {}
            Err(error) => return Err(error),
        }
    }
    Err(io::Error::other("Kein freier Dateiname gefunden"))
}

/// Punkte und Leerzeichen am Rand machen unter Windows oder als versteckte Datei Ärger.
fn trim_name_edges(name: &str) -> &str {
    name.trim_matches(|character: char| character == '.' || character.is_whitespace())
}

/// Kürzt auf eine Byte-Länge, ohne ein Zeichen zu zerschneiden.
fn shorten_to_bytes(name: &str, max_bytes: usize) -> &str {
    &name[..name.floor_char_boundary(max_bytes)]
}

/// Unsichtbare Zeichen, mit denen sich eine Dateiendung vortäuschen lässt.
fn is_invisible_direction_mark(character: char) -> bool {
    matches!(character, '\u{200E}' | '\u{200F}' | '\u{202A}'..='\u{202E}' | '\u{2066}'..='\u{2069}' | '\u{FEFF}')
}

/// Prüft auf Gerätenamen wie `CON` oder `LPT1`, auch mit Endung.
fn is_reserved_on_windows(name: &str) -> bool {
    let base_name = name
        .split('.')
        .next()
        .unwrap_or_default()
        .trim_end()
        .to_ascii_uppercase();
    let is_numbered_port = |prefix: &str| {
        base_name
            .strip_prefix(prefix)
            .is_some_and(|rest| matches!(rest, "1" | "2" | "3" | "4" | "5" | "6" | "7" | "8" | "9"))
    };
    matches!(base_name.as_str(), "CON" | "PRN" | "AUX" | "NUL")
        || is_numbered_port("COM")
        || is_numbered_port("LPT")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn keeps_umlauts_emojis_and_percent_signs() {
        assert_eq!(sanitize_file_name("Größe 100% 🎵"), "Größe 100% 🎵");
    }

    #[test]
    fn replaces_forbidden_characters() {
        assert_eq!(sanitize_file_name("AC/DC: Live? <2024>"), "AC DC Live 2024");
        assert_eq!(sanitize_file_name("Zeile\nzwei\u{0}"), "Zeilezwei");
    }

    #[test]
    fn cannot_escape_the_folder() {
        assert_eq!(sanitize_file_name("../../etc/passwd"), "etc passwd");
        assert_eq!(sanitize_file_name("C:\\Windows\\x"), "C Windows x");
        assert_eq!(sanitize_file_name(".versteckt"), "versteckt");
    }

    #[test]
    fn empty_names_get_a_fallback() {
        for name in ["", "   ", "...", "///", ". . ."] {
            assert_eq!(sanitize_file_name(name), "download", "Eingabe: {name:?}");
        }
    }

    #[test]
    fn reserved_windows_names_are_changed() {
        assert_eq!(sanitize_file_name("con"), "_con");
        assert_eq!(sanitize_file_name("LPT1.txt"), "_LPT1.txt");
        assert_eq!(sanitize_file_name("Concert"), "Concert");
        assert_eq!(sanitize_file_name("COM10"), "COM10");
    }

    #[test]
    fn long_names_are_cut_between_characters() {
        let shortened = sanitize_file_name(&"🎵ä".repeat(200));
        assert!(shortened.len() <= MAX_NAME_BYTES);
        assert!(shortened.starts_with("🎵ä"));
    }

    #[test]
    fn text_direction_tricks_are_removed() {
        assert_eq!(sanitize_file_name("lied\u{202E}3pm.exe"), "lied3pm.exe");
    }

    #[test]
    fn existing_files_are_never_overwritten() {
        let folder = tempfile::tempdir().unwrap();
        fs::write(folder.path().join("Lied.mp3"), "alt").unwrap();
        fs::write(folder.path().join("Lied (2).mp3"), "auch alt").unwrap();
        let source = folder.path().join("quelle");
        fs::write(&source, "neu").unwrap();

        let target = move_to_free_path(&source, folder.path(), "Lied", "mp3").unwrap();
        assert_eq!(target, folder.path().join("Lied (3).mp3"));
        assert_eq!(fs::read_to_string(target).unwrap(), "neu");
        assert_eq!(
            fs::read_to_string(folder.path().join("Lied.mp3")).unwrap(),
            "alt"
        );
        assert!(!source.exists());
    }

    #[test]
    fn failed_move_leaves_no_empty_file() {
        let folder = tempfile::tempdir().unwrap();
        let missing_source = folder.path().join("fehlt");
        assert!(move_to_free_path(&missing_source, folder.path(), "Lied", "mp3").is_err());
        assert_eq!(fs::read_dir(folder.path()).unwrap().count(), 0);
    }

    #[test]
    fn dots_in_titles_are_kept() {
        let folder = tempfile::tempdir().unwrap();
        let source = folder.path().join("quelle");
        fs::write(&source, "x").unwrap();
        let target = move_to_free_path(&source, folder.path(), "Vol. 2.5", "mp4").unwrap();
        assert_eq!(target.file_name().unwrap(), "Vol. 2.5.mp4");
    }
}
