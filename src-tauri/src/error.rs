//! Fehlerarten, die der Rust-Teil an die Oberfläche meldet.

use serde::{Deserialize, Serialize, Serializer};

/// Grund, warum eine Vorschau oder ein Download nicht geklappt hat.
/// Die Oberfläche übersetzt den Code in einen Satz.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum FailureReason {
    ConnectionLost,
    VideoUnavailable,
    AccessDenied,
    SiteNotSupported,
    LiveStream,
    DiskFull,
    FolderNotWritable,
    ToolProblem,
    Unknown,
}

/// Alle Fehler, die ein Befehl der Oberfläche liefern kann.
#[derive(Debug, thiserror::Error)]
pub enum AppError {
    #[error("Der Link ist ungültig")]
    InvalidLink,
    #[error("yt-dlp meldet einen Fehler: {0:?}")]
    Failure(FailureReason),
    #[error("Es fehlen Hilfsprogramme")]
    ToolsMissing,
    #[error("Der Eintrag wurde nicht gefunden")]
    EntryNotFound,
    #[error("Die Datei ist nicht mehr vorhanden")]
    FileMissing,
    #[error("Dieser Ordner wurde nicht über den Auswahldialog gewählt")]
    FolderNotApproved,
    #[error("Die Datei konnte nicht geöffnet werden: {0}")]
    OpenFailed(String),
    #[error("Speichern fehlgeschlagen: {0}")]
    Storage(#[from] std::io::Error),
}

impl AppError {
    /// Liefert den stabilen Code, den die Oberfläche übersetzt.
    pub fn code(&self) -> String {
        match self {
            Self::InvalidLink => "invalidLink".into(),
            Self::Failure(reason) => serde_json::to_value(reason)
                .ok()
                .and_then(|value| value.as_str().map(str::to_owned))
                .unwrap_or_else(|| "unknown".into()),
            Self::ToolsMissing => "toolsMissing".into(),
            Self::EntryNotFound => "entryNotFound".into(),
            Self::FileMissing => "fileMissing".into(),
            Self::FolderNotApproved => "folderNotApproved".into(),
            Self::OpenFailed(_) => "openFailed".into(),
            Self::Storage(_) => "storage".into(),
        }
    }
}

/// Zur Oberfläche geht nur der Code, keine internen Details oder Pfade.
impl Serialize for AppError {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        serializer.serialize_str(&self.code())
    }
}

pub type AppResult<T> = Result<T, AppError>;

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn failure_is_serialized_as_plain_code() {
        let error = AppError::Failure(FailureReason::VideoUnavailable);
        assert_eq!(
            serde_json::to_string(&error).unwrap(),
            "\"videoUnavailable\""
        );
    }

    #[test]
    fn storage_error_does_not_leak_details() {
        let error = AppError::Storage(std::io::Error::other("/Users/geheim/datei"));
        assert_eq!(serde_json::to_string(&error).unwrap(), "\"storage\"");
    }
}
