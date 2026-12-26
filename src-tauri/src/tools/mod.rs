//! Hilfsprogramme finden, laden, prüfen und aktuell halten.

pub mod archive;
pub mod catalog;
pub mod checksum;
pub mod http;
pub mod installation;
pub mod locate;
pub mod manager;
pub mod platform;
pub mod release;
pub mod usage_gate;
pub mod version;

use std::path::PathBuf;

/// Pfade zu allen Programmen, die ein yt-dlp-Aufruf braucht.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Toolbox {
    pub yt_dlp: PathBuf,
    pub ffmpeg_folder: PathBuf,
    pub deno: PathBuf,
}
