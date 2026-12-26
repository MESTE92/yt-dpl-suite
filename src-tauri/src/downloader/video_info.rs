//! Lädt Titel, Kanal, Dauer und Vorschaubild eines Links.

use std::time::Duration;

use serde::Serialize;
use serde_json::Value;

use super::arguments::build_info_arguments;
use super::failure::{classify_failure, is_missing_youtube_scripts};
use super::file_name::sanitize_file_name;
use super::link::VideoLink;
use crate::error::FailureReason;
use crate::process::{ProcessRequest, ProcessSupervisor};
use crate::tools::Toolbox;

const INFO_TIMEOUT: Duration = Duration::from_secs(120);
const MAX_PLAYLIST_DEPTH: usize = 5;

/// Daten für die Vorschau-Karte.
#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct VideoInfo {
    pub link: VideoLink,
    pub title: String,
    pub channel: Option<String>,
    pub duration_seconds: Option<u64>,
    pub thumbnail_url: Option<String>,
    pub suggested_file_name: String,
}

/// Fehler beim Laden der Vorschau, samt Hinweis auf ein unvollständiges yt-dlp.
#[derive(Debug, PartialEq, Eq)]
pub struct InfoFailure {
    pub reason: FailureReason,
    pub needs_own_yt_dlp: bool,
}

/// Fragt yt-dlp nach den Infos zu einem Link.
pub fn fetch_video_info(
    supervisor: &ProcessSupervisor,
    toolbox: &Toolbox,
    environment: &[(std::ffi::OsString, std::ffi::OsString)],
    link: &VideoLink,
) -> Result<VideoInfo, InfoFailure> {
    let request = ProcessRequest {
        program: toolbox.yt_dlp.clone(),
        arguments: build_info_arguments(toolbox, link),
        environment: environment.to_vec(),
        ..Default::default()
    };
    let failure = |reason| InfoFailure {
        reason,
        needs_own_yt_dlp: false,
    };
    let output = supervisor
        .run(&request, INFO_TIMEOUT)
        .map_err(|error| match error.kind() {
            std::io::ErrorKind::TimedOut => failure(FailureReason::ConnectionLost),
            _ => failure(FailureReason::ToolProblem),
        })?;
    if !output.is_success {
        return Err(InfoFailure {
            reason: classify_failure(&output.error_output),
            needs_own_yt_dlp: is_missing_youtube_scripts(&output.error_output),
        });
    }
    parse_video_info(&output.standard_output, link).map_err(failure)
}

/// Liest das JSON von yt-dlp. Fehlende Felder sind erlaubt, nur ein Video muss da sein.
fn parse_video_info(json: &str, link: &VideoLink) -> Result<VideoInfo, FailureReason> {
    let root: Value = serde_json::from_str(json).map_err(|_| FailureReason::Unknown)?;
    let video = find_first_video(&root).ok_or(FailureReason::VideoUnavailable)?;
    if video["is_live"] == true || video["live_status"] == "is_upcoming" {
        return Err(FailureReason::LiveStream);
    }
    let text_field = |name: &str| {
        video[name]
            .as_str()
            .map(str::trim)
            .filter(|text| !text.is_empty())
            .map(str::to_owned)
    };
    let title = text_field("title").unwrap_or_else(|| "Download".to_owned());
    Ok(VideoInfo {
        link: link.clone(),
        suggested_file_name: sanitize_file_name(&title),
        channel: text_field("channel").or_else(|| text_field("uploader")),
        duration_seconds: video["duration"]
            .as_f64()
            .map(|seconds| seconds.round() as u64),
        thumbnail_url: text_field("thumbnail").filter(|url| url.starts_with("https://")),
        title,
    })
}

/// Playlists und Kanäle sind verschachtelt, gesucht ist das erste echte Video.
fn find_first_video(root: &Value) -> Option<&Value> {
    let mut current = root;
    for _ in 0..MAX_PLAYLIST_DEPTH {
        if !current.is_object() {
            return None;
        }
        match current["entries"].as_array() {
            Some(entries) => current = entries.iter().find(|entry| !entry.is_null())?,
            None => return Some(current),
        }
    }
    None
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    fn parse(value: Value) -> Result<VideoInfo, FailureReason> {
        let link = VideoLink::parse("https://example.com/v").unwrap();
        parse_video_info(&value.to_string(), &link)
    }

    #[test]
    fn reads_all_preview_fields() {
        let info = parse(json!({
            "title": "AC/DC – Live", "channel": "Bühne", "duration": 7457.4,
            "thumbnail": "https://img.example/bild.jpg"
        }))
        .unwrap();
        assert_eq!(info.title, "AC/DC – Live");
        assert_eq!(info.suggested_file_name, "AC DC – Live");
        assert_eq!(info.channel.as_deref(), Some("Bühne"));
        assert_eq!(info.duration_seconds, Some(7457));
        assert_eq!(
            info.thumbnail_url.as_deref(),
            Some("https://img.example/bild.jpg")
        );
    }

    #[test]
    fn missing_fields_are_allowed() {
        let info = parse(json!({"title": "Nur Titel", "uploader": "Jemand"})).unwrap();
        assert_eq!(info.channel.as_deref(), Some("Jemand"));
        assert_eq!(info.duration_seconds, None);
        assert_eq!(info.thumbnail_url, None);
    }

    #[test]
    fn insecure_thumbnails_are_dropped() {
        for url in [
            "http://img.example/a.jpg",
            "javascript:alert(1)",
            "file:///etc/passwd",
        ] {
            let info = parse(json!({"title": "x", "thumbnail": url})).unwrap();
            assert_eq!(info.thumbnail_url, None);
        }
    }

    #[test]
    fn first_video_of_nested_playlists_is_used() {
        let info = parse(json!({
            "_type": "playlist", "title": "Kanal",
            "entries": [{"_type": "playlist", "entries": [null, {"title": "Erstes"}]}]
        }))
        .unwrap();
        assert_eq!(info.title, "Erstes");
    }

    #[test]
    fn empty_results_and_live_streams_are_reported() {
        assert_eq!(
            parse(json!({"entries": []})),
            Err(FailureReason::VideoUnavailable)
        );
        assert_eq!(parse(json!(null)), Err(FailureReason::VideoUnavailable));
        assert_eq!(
            parse(json!({"title": "x", "is_live": true})),
            Err(FailureReason::LiveStream)
        );
    }
}
