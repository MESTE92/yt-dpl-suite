//! Kennt die offiziellen Quellen und findet dort die neueste Version.

use std::io;

use super::catalog::ToolId;
use super::checksum::find_checksum;
use super::http::HttpClient;
use super::platform::{Architecture, OperatingSystem, Platform};

const GITHUB_URL: &str = "https://github.com";
const FFMPEG_MACOS_URL: &str = "https://ffmpeg.martin-riedl.de";

/// So ist eine Datei verpackt.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Packaging {
    PlainProgram,
    Zip,
    TarXz,
    /// Programm mit Zusatzordner. Startet auf dem Mac viel schneller als eine Einzeldatei.
    ProgramFolder {
        archive_program: &'static str,
        companion_folder: &'static str,
    },
}

/// Eine Datei zum Herunterladen samt erwarteter Prüfsumme.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ReleaseFile {
    pub download_url: String,
    pub sha256: String,
    pub packaging: Packaging,
    pub programs: &'static [&'static str],
}

/// Die neueste Version eines Programms beim Anbieter.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Release {
    /// Fehlt bei ffmpeg, dort zählt nur der Fingerabdruck.
    pub version: Option<String>,
    pub files: Vec<ReleaseFile>,
}

impl Release {
    /// Ändert sich, sobald der Anbieter eine andere Datei ausliefert.
    pub fn fingerprint(&self) -> String {
        self.files
            .iter()
            .map(|file| file.sha256.as_str())
            .collect::<Vec<_>>()
            .join("+")
    }
}

/// Fragt die Download-Server ab.
pub struct ReleaseSource {
    pub http: HttpClient,
    github_url: String,
    ffmpeg_macos_url: String,
    platform: Platform,
}

impl ReleaseSource {
    /// Die echten, fest eingebauten Adressen.
    pub fn official(platform: Platform) -> Self {
        Self {
            http: HttpClient::secure(),
            github_url: GITHUB_URL.into(),
            ffmpeg_macos_url: FFMPEG_MACOS_URL.into(),
            platform,
        }
    }

    /// Nur für Tests: alle Anfragen gehen an einen lokalen Server.
    #[cfg(test)]
    pub fn for_local_tests(server_url: &str, platform: Platform) -> Self {
        Self {
            http: HttpClient::for_local_tests(),
            github_url: server_url.into(),
            ffmpeg_macos_url: server_url.into(),
            platform,
        }
    }

    /// Ermittelt Version, Adressen und Prüfsummen der neuesten Ausgabe.
    pub fn find_latest(&self, tool: ToolId) -> io::Result<Release> {
        match (tool, self.platform.system) {
            (ToolId::YtDlp, _) => self.find_yt_dlp(),
            (ToolId::Deno, _) => self.find_deno(),
            (ToolId::Ffmpeg, OperatingSystem::MacOs) => self.find_ffmpeg_for_macos(),
            (ToolId::Ffmpeg, _) => self.find_ffmpeg_build(),
        }
    }

    fn find_yt_dlp(&self) -> io::Result<Release> {
        let (file_name, packaging) = yt_dlp_file(self.platform);
        let repository = "yt-dlp/yt-dlp";
        let tag = self.latest_github_tag(repository)?;
        let folder_url = self.github_folder(repository, &tag);
        let file = self.release_file(
            format!("{folder_url}/{file_name}"),
            &format!("{folder_url}/SHA2-256SUMS"),
            file_name,
            packaging,
            &["yt-dlp"],
        )?;
        Ok(Release {
            version: Some(tag),
            files: vec![file],
        })
    }

    fn find_deno(&self) -> io::Result<Release> {
        let file_name = deno_file_name(self.platform);
        let repository = "denoland/deno";
        let tag = self.latest_github_tag(repository)?;
        let url = format!("{}/{file_name}", self.github_folder(repository, &tag));
        let file = self.release_file(
            url.clone(),
            &format!("{url}.sha256sum"),
            file_name,
            Packaging::Zip,
            &["deno"],
        )?;
        Ok(Release {
            version: Some(tag.trim_start_matches('v').to_owned()),
            files: vec![file],
        })
    }

    /// Windows und Linux nutzen die Builds des yt-dlp-Projekts.
    fn find_ffmpeg_build(&self) -> io::Result<Release> {
        let (file_name, packaging) = ffmpeg_build_file(self.platform);
        let folder_url = self.github_folder("yt-dlp/FFmpeg-Builds", "latest");
        let file = self.release_file(
            format!("{folder_url}/{file_name}"),
            &format!("{folder_url}/checksums.sha256"),
            file_name,
            packaging,
            &["ffmpeg", "ffprobe"],
        )?;
        Ok(Release {
            version: None,
            files: vec![file],
        })
    }

    /// Für macOS kommen ffmpeg und ffprobe in zwei getrennten Dateien.
    fn find_ffmpeg_for_macos(&self) -> io::Result<Release> {
        let architecture = match self.platform.architecture {
            Architecture::Arm64 => "arm64",
            Architecture::X64 => "amd64",
        };
        let find_program = |file_name: &str, programs| {
            let base_url = &self.ffmpeg_macos_url;
            let location = self.http.resolve_redirect(&format!(
                "{base_url}/redirect/latest/macos/{architecture}/release/{file_name}"
            ))?;
            let url = match location.strip_prefix('/') {
                Some(path) => format!("{base_url}/{path}"),
                None => location,
            };
            // Die Weiterleitung darf nicht zu einem anderen Server führen.
            if !url.starts_with(&format!("{base_url}/")) {
                return Err(io::Error::other("Unerwartete Download-Adresse"));
            }
            self.release_file(
                url.clone(),
                &format!("{url}.sha256"),
                file_name,
                Packaging::Zip,
                programs,
            )
        };
        Ok(Release {
            version: None,
            files: vec![
                find_program("ffmpeg.zip", &["ffmpeg"])?,
                find_program("ffprobe.zip", &["ffprobe"])?,
            ],
        })
    }

    /// Lädt die Prüfsumme und verbindet sie mit der Download-Adresse.
    fn release_file(
        &self,
        download_url: String,
        checksum_url: &str,
        file_name: &str,
        packaging: Packaging,
        programs: &'static [&'static str],
    ) -> io::Result<ReleaseFile> {
        let checksum_text = self.http.fetch_text(checksum_url)?;
        let sha256 = find_checksum(&checksum_text, file_name)
            .ok_or_else(|| io::Error::other("Keine Prüfsumme gefunden"))?;
        Ok(ReleaseFile {
            download_url,
            sha256,
            packaging,
            programs,
        })
    }

    /// Liest die neueste Version aus der Weiterleitung, ohne das Limit der GitHub-API.
    fn latest_github_tag(&self, repository: &str) -> io::Result<String> {
        let url = format!("{}/{repository}/releases/latest", self.github_url);
        let location = self.http.resolve_redirect(&url)?;
        location
            .rsplit_once("/releases/tag/")
            .map(|(_, tag)| tag)
            .filter(|tag| is_safe_tag(tag))
            .map(str::to_owned)
            .ok_or_else(|| io::Error::other("Unerwartete Antwort von GitHub"))
    }

    fn github_folder(&self, repository: &str, tag: &str) -> String {
        format!("{}/{repository}/releases/download/{tag}", self.github_url)
    }
}

/// Der Tag landet in einer Adresse, deshalb sind nur harmlose Zeichen erlaubt.
fn is_safe_tag(tag: &str) -> bool {
    !tag.is_empty()
        && !tag.contains("..")
        && tag.chars().all(|character| {
            character.is_ascii_alphanumeric() || matches!(character, '.' | '-' | '_')
        })
}

fn yt_dlp_file(platform: Platform) -> (&'static str, Packaging) {
    let file_name = match (platform.system, platform.architecture) {
        (OperatingSystem::Windows, Architecture::X64) => "yt-dlp.exe",
        (OperatingSystem::Windows, Architecture::Arm64) => "yt-dlp_arm64.exe",
        (OperatingSystem::Linux, Architecture::X64) => "yt-dlp_linux",
        (OperatingSystem::Linux, Architecture::Arm64) => "yt-dlp_linux_aarch64",
        (OperatingSystem::MacOs, _) => {
            let packaging = Packaging::ProgramFolder {
                archive_program: "yt-dlp_macos",
                companion_folder: "_internal",
            };
            return ("yt-dlp_macos.zip", packaging);
        }
    };
    (file_name, Packaging::PlainProgram)
}

fn deno_file_name(platform: Platform) -> &'static str {
    match (platform.system, platform.architecture) {
        (OperatingSystem::Windows, Architecture::X64) => "deno-x86_64-pc-windows-msvc.zip",
        (OperatingSystem::Windows, Architecture::Arm64) => "deno-aarch64-pc-windows-msvc.zip",
        (OperatingSystem::MacOs, Architecture::X64) => "deno-x86_64-apple-darwin.zip",
        (OperatingSystem::MacOs, Architecture::Arm64) => "deno-aarch64-apple-darwin.zip",
        (OperatingSystem::Linux, Architecture::X64) => "deno-x86_64-unknown-linux-gnu.zip",
        (OperatingSystem::Linux, Architecture::Arm64) => "deno-aarch64-unknown-linux-gnu.zip",
    }
}

fn ffmpeg_build_file(platform: Platform) -> (&'static str, Packaging) {
    match (platform.system, platform.architecture) {
        (OperatingSystem::Windows, Architecture::Arm64) => {
            ("ffmpeg-master-latest-winarm64-gpl.zip", Packaging::Zip)
        }
        (OperatingSystem::Windows, Architecture::X64) => {
            ("ffmpeg-master-latest-win64-gpl.zip", Packaging::Zip)
        }
        (_, Architecture::Arm64) => (
            "ffmpeg-master-latest-linuxarm64-gpl.tar.xz",
            Packaging::TarXz,
        ),
        (_, Architecture::X64) => ("ffmpeg-master-latest-linux64-gpl.tar.xz", Packaging::TarXz),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::test_support::TestServer;

    const CHECKSUM: &str = "1f5896e8d8f6a29c97ce1b9831923284cbe852d086a52b9d7286065e5bbed619";

    fn platform(system: OperatingSystem, architecture: Architecture) -> Platform {
        Platform {
            system,
            architecture,
        }
    }

    #[test]
    fn finds_latest_yt_dlp_with_checksum() {
        let server = TestServer::start([(
            "/yt-dlp/yt-dlp/releases/download/2026.12.12/SHA2-256SUMS",
            format!("{CHECKSUM}  yt-dlp_linux\n").into_bytes(),
        )]);
        server.add_redirect(
            "/yt-dlp/yt-dlp/releases/latest",
            "https://github.com/yt-dlp/yt-dlp/releases/tag/2026.12.12",
        );
        let linux = platform(OperatingSystem::Linux, Architecture::X64);
        let release = ReleaseSource::for_local_tests(&server.url(""), linux)
            .find_latest(ToolId::YtDlp)
            .unwrap();
        assert_eq!(release.version.as_deref(), Some("2026.12.12"));
        assert_eq!(release.fingerprint(), CHECKSUM);
        assert!(
            release.files[0]
                .download_url
                .ends_with("/2026.12.12/yt-dlp_linux")
        );
    }

    #[test]
    fn ffmpeg_redirect_to_a_foreign_server_is_rejected() {
        let server = TestServer::start([]);
        server.add_redirect(
            "/redirect/latest/macos/arm64/release/ffmpeg.zip",
            "https://boese.example/ffmpeg.zip",
        );
        let mac = platform(OperatingSystem::MacOs, Architecture::Arm64);
        let error = ReleaseSource::for_local_tests(&server.url(""), mac)
            .find_latest(ToolId::Ffmpeg)
            .unwrap_err();
        assert!(error.to_string().contains("Unerwartete"));
    }

    #[test]
    fn manipulated_tags_are_rejected() {
        assert!(is_safe_tag("v2.9.10"));
        for tag in ["", "../../evil", "a/b", "1.0?x=1", "1..2"] {
            assert!(!is_safe_tag(tag), "angenommen: {tag:?}");
        }
    }

    #[test]
    fn every_platform_has_matching_files() {
        let windows = platform(OperatingSystem::Windows, Architecture::X64);
        assert_eq!(
            yt_dlp_file(windows),
            ("yt-dlp.exe", Packaging::PlainProgram)
        );
        assert_eq!(ffmpeg_build_file(windows).1, Packaging::Zip);
        let linux = platform(OperatingSystem::Linux, Architecture::Arm64);
        assert_eq!(yt_dlp_file(linux).0, "yt-dlp_linux_aarch64");
        let mac = platform(OperatingSystem::MacOs, Architecture::Arm64);
        assert_eq!(yt_dlp_file(mac).0, "yt-dlp_macos.zip");
        assert_eq!(ffmpeg_build_file(linux).1, Packaging::TarXz);
        assert_eq!(deno_file_name(linux), "deno-aarch64-unknown-linux-gnu.zip");
    }

    /// Fragt die echten Server. Start: `cargo test -- --ignored`
    #[test]
    #[ignore = "braucht Internet"]
    fn official_sources_deliver_checksums_for_every_platform() {
        for system in [
            OperatingSystem::Windows,
            OperatingSystem::MacOs,
            OperatingSystem::Linux,
        ] {
            for architecture in [Architecture::X64, Architecture::Arm64] {
                let source = ReleaseSource::official(platform(system, architecture));
                for tool in ToolId::ALL {
                    let release = source.find_latest(tool);
                    assert!(
                        release.is_ok(),
                        "{system:?} {architecture:?} {tool:?}: {release:?}"
                    );
                }
            }
        }
    }
}
