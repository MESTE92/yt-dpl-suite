//! Liest und vergleicht Versionsnummern der Hilfsprogramme.

use std::cmp::Ordering;

use super::catalog::ToolId;

const MAX_VERSION_LENGTH: usize = 40;

/// Holt die Version aus der Ausgabe des Versionsbefehls.
pub fn parse_version_output(tool: ToolId, program: &str, output: &str) -> Option<String> {
    let first_line = output.lines().next()?.trim();
    let raw_version = match tool {
        ToolId::YtDlp => first_line,
        ToolId::Ffmpeg => first_line
            .strip_prefix(program)?
            .trim_start()
            .strip_prefix("version ")?,
        ToolId::Deno => first_line.strip_prefix("deno ")?,
    };
    let version = raw_version.split_whitespace().next()?;
    // Manche Builds hängen ihre Webadresse an, zum Beispiel „9.1-https://…“.
    let version = version.split("-http").next()?;
    let is_plausible = version.chars().any(|character| character.is_ascii_digit())
        && version.len() <= MAX_VERSION_LENGTH;
    is_plausible.then(|| version.to_owned())
}

/// Vergleicht Zahlen Stück für Stück, `2.10` ist also neuer als `2.9`.
pub fn compare_versions(left: &str, right: &str) -> Ordering {
    let (left_numbers, right_numbers) = (numbers_of(left), numbers_of(right));
    let longest = left_numbers.len().max(right_numbers.len());
    (0..longest)
        .map(|index| {
            let number_at = |numbers: &[u64]| numbers.get(index).copied().unwrap_or(0);
            number_at(&left_numbers).cmp(&number_at(&right_numbers))
        })
        .find(|ordering| ordering.is_ne())
        .unwrap_or(Ordering::Equal)
}

fn numbers_of(version: &str) -> Vec<u64> {
    version
        .trim_start_matches('v')
        .split('.')
        .map(|part| {
            let digits: String = part.chars().take_while(char::is_ascii_digit).collect();
            digits.parse().unwrap_or(0)
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reads_real_version_outputs() {
        for (tool, program, output, expected) in [
            (ToolId::YtDlp, "yt-dlp", "2026.12.12\n", "2026.12.12"),
            (
                ToolId::Ffmpeg,
                "ffmpeg",
                "ffmpeg version 9.1-https://www.martin-riedl.de Copyright (c)",
                "9.1",
            ),
            (
                ToolId::Ffmpeg,
                "ffprobe",
                "ffprobe version N-130785-g19653953bc-20261225 Copyright",
                "N-130785-g19653953bc-20261225",
            ),
            (
                ToolId::Deno,
                "deno",
                "deno 2.9.10 (stable, release, aarch64-apple-darwin)\nv8 14",
                "2.9.10",
            ),
        ] {
            assert_eq!(
                parse_version_output(tool, program, output).as_deref(),
                Some(expected)
            );
        }
    }

    #[test]
    fn rejects_output_of_other_programs() {
        assert_eq!(
            parse_version_output(ToolId::Deno, "deno", "node 22.1"),
            None
        );
        assert_eq!(
            parse_version_output(ToolId::Ffmpeg, "ffprobe", "ffmpeg version 9.1"),
            None
        );
        assert_eq!(parse_version_output(ToolId::YtDlp, "yt-dlp", ""), None);
        assert_eq!(
            parse_version_output(ToolId::YtDlp, "yt-dlp", "Fehler"),
            None
        );
    }

    #[test]
    fn compares_versions_numerically() {
        assert_eq!(compare_versions("2.10.0", "2.9.10"), Ordering::Greater);
        assert_eq!(
            compare_versions("2026.12.12", "2026.12.12"),
            Ordering::Equal
        );
        assert_eq!(compare_versions("2026.11.04", "2026.12.12"), Ordering::Less);
        assert_eq!(
            compare_versions("2026.12.12.1", "2026.12.12"),
            Ordering::Greater
        );
        assert_eq!(compare_versions("v2.3", "2.3.0"), Ordering::Equal);
    }
}
