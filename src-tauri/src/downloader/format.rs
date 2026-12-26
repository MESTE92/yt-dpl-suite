//! Auswahl zwischen Video und Audio samt Qualität.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum DownloadMode {
    Video,
    Audio,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum VideoPreset {
    #[serde(rename = "best")]
    Best,
    #[serde(rename = "1080p")]
    FullHd,
    #[serde(rename = "720p")]
    Hd,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum AudioPreset {
    Mp3,
    Opus,
    M4a,
}

/// Ein vollständig gewähltes Format, zum Beispiel Video in 1080p.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "mode", content = "preset", rename_all = "camelCase")]
pub enum DownloadFormat {
    Video(VideoPreset),
    Audio(AudioPreset),
}

impl DownloadFormat {
    /// Dateiendung, die am Ende im Ordner liegt.
    pub fn file_extension(self) -> &'static str {
        match self {
            Self::Video(_) => "mp4",
            Self::Audio(AudioPreset::Mp3) => "mp3",
            Self::Audio(AudioPreset::Opus) => "opus",
            Self::Audio(AudioPreset::M4a) => "m4a",
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn format_uses_the_names_known_to_the_interface() {
        let video = serde_json::json!({"mode": "video", "preset": "1080p"});
        assert_eq!(
            serde_json::from_value::<DownloadFormat>(video.clone()).unwrap(),
            DownloadFormat::Video(VideoPreset::FullHd)
        );
        assert_eq!(
            serde_json::to_value(DownloadFormat::Video(VideoPreset::FullHd)).unwrap(),
            video
        );
    }

    #[test]
    fn audio_preset_cannot_be_combined_with_video() {
        let mixed = serde_json::json!({"mode": "video", "preset": "mp3"});
        assert!(serde_json::from_value::<DownloadFormat>(mixed).is_err());
    }
}
