//! Übersetzt Fehlermeldungen von yt-dlp in verständliche Gründe.

use crate::error::FailureReason;

/// Reihenfolge ist wichtig: Der erste passende Eintrag gewinnt.
const KNOWN_MESSAGES: &[(FailureReason, &[&str])] = &[
    (
        FailureReason::DiskFull,
        &["no space left", "errno 28", "not enough space on the disk"],
    ),
    (
        FailureReason::FolderNotWritable,
        &[
            "permission denied",
            "read-only file system",
            "access is denied",
        ],
    ),
    (
        FailureReason::VideoUnavailable,
        &["private video", "video is private"],
    ),
    (
        FailureReason::AccessDenied,
        &[
            "not a bot",
            "sign in",
            "log in",
            "login required",
            "use --cookies",
            "http error 401",
            "http error 403",
            "http error 429",
            "members-only",
        ],
    ),
    (FailureReason::SiteNotSupported, &["unsupported url"]),
    (
        FailureReason::VideoUnavailable,
        &[
            "video unavailable",
            "is unavailable",
            "not available",
            "no longer available",
            "has been removed",
            "been deleted",
            "does not exist",
            "blocked it in your country",
            "geo restrict",
            "georestrict",
            "http error 404",
            "http error 410",
            "no video could be found",
        ],
    ),
    (
        FailureReason::ConnectionLost,
        &[
            "failed to resolve",
            "getaddrinfo",
            "unable to download webpage",
            "unable to download video data",
            "unable to download api page",
            "connection",
            "timed out",
            "network is unreachable",
            "temporary failure",
            "incompleteread",
            "more expected",
            "http error 5",
        ],
    ),
    (
        FailureReason::ToolProblem,
        &[
            "ffmpeg not found",
            "ffprobe and ffmpeg not found",
            "postprocessing",
            "conversion failed",
        ],
    ),
];

/// Sucht in den Fehlerzeilen nach bekannten Meldungen.
pub fn classify_failure(error_output: &str) -> FailureReason {
    let error_lines: String = error_output
        .lines()
        .filter(|line| line.contains("ERROR"))
        .collect::<Vec<_>>()
        .join("\n");
    let relevant_text = if error_lines.is_empty() {
        error_output
    } else {
        &error_lines
    }
    .to_lowercase();

    KNOWN_MESSAGES
        .iter()
        .find(|(_, messages)| {
            messages
                .iter()
                .any(|message| relevant_text.contains(message))
        })
        .map_or(FailureReason::Unknown, |(reason, _)| *reason)
}

/// Erkennt, dass einem selbst installierten yt-dlp die YouTube-Skripte fehlen.
pub fn is_missing_youtube_scripts(error_output: &str) -> bool {
    let text = error_output.to_lowercase();
    text.contains("yt-dlp-ejs")
        || (text.contains("challenge solver")
            && (text.contains("skipped") || text.contains("not available")))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn recognizes_real_yt_dlp_messages() {
        for (message, expected) in [
            (
                "ERROR: [youtube] BaW_jenozKc: This video is unavailable",
                FailureReason::VideoUnavailable,
            ),
            (
                "ERROR: [youtube] x: Private video. Sign in if you've been granted access to this video",
                FailureReason::VideoUnavailable,
            ),
            (
                "ERROR: [generic] a: Unable to download webpage: Failed to resolve 'x.invalid'",
                FailureReason::ConnectionLost,
            ),
            (
                "ERROR: [generic] a: Unable to download webpage: HTTP Error 404: Not Found",
                FailureReason::VideoUnavailable,
            ),
            (
                "ERROR: Unsupported URL: https://example.com/",
                FailureReason::SiteNotSupported,
            ),
            (
                "ERROR: unable to write data: [Errno 28] No space left on device",
                FailureReason::DiskFull,
            ),
            (
                "ERROR: [youtube] x: Sign in to confirm you’re not a bot",
                FailureReason::AccessDenied,
            ),
            ("ERROR: etwas ganz Neues", FailureReason::Unknown),
            ("", FailureReason::Unknown),
        ] {
            assert_eq!(classify_failure(message), expected, "Meldung: {message}");
        }
    }

    #[test]
    fn warnings_do_not_hide_the_real_error() {
        let output = "WARNING: connection is slow\nERROR: [x] y: Video unavailable";
        assert_eq!(classify_failure(output), FailureReason::VideoUnavailable);
    }

    #[test]
    fn detects_missing_youtube_scripts() {
        let warning = "WARNING: [youtube] [jsc] Remote components challenge solver script (deno) \
                       and NPM package (deno) were skipped.";
        assert!(is_missing_youtube_scripts(warning));
        assert!(!is_missing_youtube_scripts(
            "ERROR: [youtube] x: Video unavailable"
        ));
    }
}
