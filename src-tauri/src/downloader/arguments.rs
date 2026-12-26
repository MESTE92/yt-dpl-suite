//! Baut die Aufrufe für yt-dlp. Jedes Argument bleibt ein eigener Eintrag.

use std::ffi::OsString;

use super::format::{AudioPreset, DownloadFormat, VideoPreset};
use super::link::VideoLink;
use super::progress::{FINISHED_PREFIX, PASSES_PREFIX, POSTPROCESS_PREFIX, PROGRESS_PREFIX};
use crate::tools::Toolbox;

/// Fester Name im Arbeitsordner. So gelangt nie ein Titel in die Vorlagen von yt-dlp.
pub const WORKING_FILE_STEM: &str = "media";

/// Argumente für die Vorschau: nur Infos als JSON, kein Download.
pub fn build_info_arguments(toolbox: &Toolbox, link: &VideoLink) -> Vec<OsString> {
    let mut arguments = base_arguments(toolbox);
    arguments.push("-J".into());
    append_link(&mut arguments, link);
    arguments
}

/// Argumente für den Download im gewählten Format.
pub fn build_download_arguments(
    toolbox: &Toolbox,
    link: &VideoLink,
    format: DownloadFormat,
) -> Vec<OsString> {
    let mut arguments = base_arguments(toolbox);
    arguments.extend(format_arguments(format).iter().map(OsString::from));
    arguments.extend(
        [
            "--continue".to_owned(),
            "--no-simulate".to_owned(),
            "--newline".to_owned(),
            "--progress".to_owned(),
            "--progress-template".to_owned(),
            format!(
                "download:{PROGRESS_PREFIX}%(progress.status)s|%(progress.downloaded_bytes)s|\
                 %(progress.total_bytes)s|%(progress.total_bytes_estimate)s|%(info.format_id)s"
            ),
            "--progress-template".to_owned(),
            format!("postprocess:{POSTPROCESS_PREFIX}%(progress.status)s"),
            "--print".to_owned(),
            format!(
                "before_dl:{PASSES_PREFIX}\
                 %(requested_formats.:.{{format_id,filesize,filesize_approx}})j"
            ),
            "--print".to_owned(),
            format!("after_move:{FINISHED_PREFIX}%(filepath)s"),
            "--output".to_owned(),
            format!("{WORKING_FILE_STEM}.%(ext)s"),
        ]
        .map(OsString::from),
    );
    append_link(&mut arguments, link);
    arguments
}

/// Grundoptionen für jeden Aufruf. Bei Playlists zählt nur der erste Eintrag.
fn base_arguments(toolbox: &Toolbox) -> Vec<OsString> {
    let mut deno_runtime = OsString::from("deno:");
    deno_runtime.push(&toolbox.deno);
    vec![
        "--ignore-config".into(),
        "--no-playlist".into(),
        "--playlist-items".into(),
        "1".into(),
        "--encoding".into(),
        "utf-8".into(),
        "--js-runtimes".into(),
        deno_runtime,
        "--ffmpeg-location".into(),
        toolbox.ffmpeg_folder.clone().into(),
    ]
}

/// Format-Optionen pro Preset. H.264 und AAC werden bei gleicher Auflösung bevorzugt.
/// Passt keine Höhe, wird die kleinste Fassung geladen. `?` erlaubt unbekannte Höhen.
fn format_arguments(format: DownloadFormat) -> &'static [&'static str] {
    macro_rules! video_arguments {
        ($selector:literal) => {
            &[
                "--format",
                $selector,
                "--format-sort",
                "res,fps,vcodec:h264,acodec:aac",
                "--merge-output-format",
                "mp4",
                "--remux-video",
                "mp4",
            ]
        };
    }
    match format {
        DownloadFormat::Video(VideoPreset::Best) => video_arguments!("bv*+ba/b"),
        DownloadFormat::Video(VideoPreset::FullHd) => {
            video_arguments!("bv*[height<=?1080]+ba/b[height<=?1080]/wv*+ba/w")
        }
        DownloadFormat::Video(VideoPreset::Hd) => {
            video_arguments!("bv*[height<=?720]+ba/b[height<=?720]/wv*+ba/w")
        }
        DownloadFormat::Audio(AudioPreset::Mp3) => &["--extract-audio", "--audio-format", "mp3"],
        DownloadFormat::Audio(AudioPreset::Opus) => &["--extract-audio", "--audio-format", "opus"],
        DownloadFormat::Audio(AudioPreset::M4a) => &["--extract-audio", "--audio-format", "m4a"],
    }
}

/// Nach `--` behandelt yt-dlp den Link nie als Option.
fn append_link(arguments: &mut Vec<OsString>, link: &VideoLink) {
    arguments.push("--".into());
    arguments.push(link.as_str().into());
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sample_toolbox() -> Toolbox {
        Toolbox {
            yt_dlp: "/bin dir/yt-dlp".into(),
            ffmpeg_folder: "/bin dir".into(),
            deno: "/bin dir/deno".into(),
        }
    }

    fn sample_link() -> VideoLink {
        VideoLink::parse("https://example.com/v").unwrap()
    }

    /// Prüft, ob Option und Wert direkt hintereinander stehen.
    fn has_option(arguments: &[OsString], option: &str, value: &str) -> bool {
        arguments
            .windows(2)
            .any(|pair| pair[0] == option && pair[1] == value)
    }

    #[test]
    fn every_call_contains_the_base_options() {
        let format = DownloadFormat::Audio(AudioPreset::Mp3);
        for arguments in [
            build_info_arguments(&sample_toolbox(), &sample_link()),
            build_download_arguments(&sample_toolbox(), &sample_link(), format),
        ] {
            assert_eq!(arguments[0], "--ignore-config");
            assert!(arguments.contains(&"--no-playlist".into()));
            assert!(has_option(
                &arguments,
                "--js-runtimes",
                "deno:/bin dir/deno"
            ));
            assert!(has_option(&arguments, "--ffmpeg-location", "/bin dir"));
        }
    }

    #[test]
    fn link_is_last_and_follows_the_separator() {
        let arguments = build_info_arguments(&sample_toolbox(), &sample_link());
        assert_eq!(
            arguments[arguments.len() - 2..],
            ["--", "https://example.com/v"]
        );
    }

    #[test]
    fn presets_select_the_documented_formats() {
        let arguments_for =
            |format| build_download_arguments(&sample_toolbox(), &sample_link(), format);
        let best = arguments_for(DownloadFormat::Video(VideoPreset::Best));
        assert!(has_option(&best, "--format", "bv*+ba/b"));
        let full_hd = arguments_for(DownloadFormat::Video(VideoPreset::FullHd));
        assert!(has_option(
            &full_hd,
            "--format",
            "bv*[height<=?1080]+ba/b[height<=?1080]/wv*+ba/w"
        ));
        let hd = arguments_for(DownloadFormat::Video(VideoPreset::Hd));
        assert!(has_option(
            &hd,
            "--format",
            "bv*[height<=?720]+ba/b[height<=?720]/wv*+ba/w"
        ));
        assert!(has_option(&hd, "--merge-output-format", "mp4"));
        for (preset, name) in [
            (AudioPreset::Mp3, "mp3"),
            (AudioPreset::Opus, "opus"),
            (AudioPreset::M4a, "m4a"),
        ] {
            let audio = arguments_for(DownloadFormat::Audio(preset));
            assert!(has_option(&audio, "--audio-format", name));
            assert!(!audio.contains(&"--merge-output-format".into()));
        }
    }
}
