//! Beschreibt die drei Hilfsprogramme und ihre Regeln.

use std::time::Duration;

use serde::{Deserialize, Serialize};

const ONE_DAY: Duration = Duration::from_secs(24 * 60 * 60);

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum ToolId {
    YtDlp,
    Ffmpeg,
    Deno,
}

impl ToolId {
    pub const ALL: [Self; 3] = [Self::YtDlp, Self::Ffmpeg, Self::Deno];

    /// Alle Programmdateien, die zusammengehören.
    pub fn programs(self) -> &'static [&'static str] {
        match self {
            Self::YtDlp => &["yt-dlp"],
            Self::Ffmpeg => &["ffmpeg", "ffprobe"],
            Self::Deno => &["deno"],
        }
    }

    /// Zusatzordner, den manche Ausgaben neben dem Programm brauchen.
    pub fn companion_folder(self) -> Option<&'static str> {
        match self {
            Self::YtDlp => Some("_internal"),
            Self::Ffmpeg | Self::Deno => None,
        }
    }

    pub fn version_argument(self) -> &'static str {
        match self {
            Self::Ffmpeg => "-version",
            Self::YtDlp | Self::Deno => "--version",
        }
    }

    /// Älteste Version, die auf dem System akzeptiert wird.
    pub fn minimum_version(self) -> Option<&'static str> {
        match self {
            Self::Deno => Some("2.3.0"),
            Self::YtDlp | Self::Ffmpeg => None,
        }
    }

    /// yt-dlp muss immer die neueste stabile Version sein.
    pub fn must_be_latest(self) -> bool {
        self == Self::YtDlp
    }

    /// ffmpeg erscheint fast täglich neu, deshalb höchstens alle 30 Tage tauschen.
    pub fn minimum_replace_interval(self) -> Duration {
        match self {
            Self::Ffmpeg => 30 * ONE_DAY,
            Self::YtDlp | Self::Deno => Duration::ZERO,
        }
    }

    /// Feste Projektseite für den Bereich „Über“.
    pub fn website(self) -> &'static str {
        match self {
            Self::YtDlp => "https://github.com/yt-dlp/yt-dlp",
            Self::Ffmpeg => "https://ffmpeg.org",
            Self::Deno => "https://deno.com",
        }
    }
}
