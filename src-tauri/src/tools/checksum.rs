//! Sucht SHA-256-Prüfsummen in den Dateien der Anbieter.

const SHA256_HEX_LENGTH: usize = 64;

/// Findet die Prüfsumme zu einer Datei, egal ob Liste, Einzelwert oder Windows-Format.
pub fn find_checksum(checksum_text: &str, file_name: &str) -> Option<String> {
    let line_of_file = checksum_text.lines().find(|line| {
        line.split_whitespace()
            .last()
            .is_some_and(|name| name.trim_start_matches('*') == file_name)
            && first_checksum_in(line).is_some()
    });
    if let Some(line) = line_of_file {
        return first_checksum_in(line);
    }
    // Einzeldateien enthalten genau eine Prüfsumme, Listen dagegen mehrere.
    let mut checksums = checksum_text.lines().filter_map(first_checksum_in);
    let only_checksum = checksums.next()?;
    let names_other_file = checksum_text.lines().any(|line| {
        first_checksum_in(line).is_some()
            && line.split_whitespace().count() == 2
            && !line.contains(':')
    });
    (checksums.next().is_none() && !names_other_file).then_some(only_checksum)
}

fn first_checksum_in(line: &str) -> Option<String> {
    line.split_whitespace()
        .find(|word| {
            word.len() == SHA256_HEX_LENGTH
                && word.chars().all(|character| character.is_ascii_hexdigit())
        })
        .map(str::to_ascii_lowercase)
}

#[cfg(test)]
mod tests {
    use super::*;

    const FIRST: &str = "1f5896e8d8f6a29c97ce1b9831923284cbe852d086a52b9d7286065e5bbed619";
    const SECOND: &str = "57fb976d662123be366065e364f0f4a8924007c2988c7b1ca3b309201333cc7a";

    #[test]
    fn finds_the_right_line_in_a_list() {
        let list = format!("{SECOND}  yt-dlp_macos.zip\n{FIRST}  yt-dlp_macos\n");
        assert_eq!(find_checksum(&list, "yt-dlp_macos").as_deref(), Some(FIRST));
        assert_eq!(find_checksum(&list, "yt-dlp"), None);
    }

    #[test]
    fn reads_single_values_and_the_windows_format() {
        assert_eq!(find_checksum(FIRST, "ffmpeg.zip").as_deref(), Some(FIRST));
        let windows_format = format!(
            "\r\nAlgorithm : SHA256\r\nHash      : {}\r\nPath      : D:\\a\\deno.zip\r\n",
            FIRST.to_uppercase()
        );
        assert_eq!(
            find_checksum(&windows_format, "deno-x86_64-pc-windows-msvc.zip").as_deref(),
            Some(FIRST)
        );
    }

    #[test]
    fn rejects_checksums_of_other_files() {
        assert_eq!(
            find_checksum(&format!("{FIRST}  andere.zip"), "deno.zip"),
            None
        );
        assert_eq!(find_checksum("<html>Fehler</html>", "deno.zip"), None);
        assert_eq!(find_checksum("", "deno.zip"), None);
    }
}
