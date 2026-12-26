//! Holt Dateien aus dem Internet, nur über HTTPS und mit Größenlimit.

use std::fs::File;
use std::io::{self, Read, Write};
use std::path::Path;
use std::time::Duration;

use sha2::{Digest, Sha256};
use ureq::Agent;

const CONNECT_TIMEOUT: Duration = Duration::from_secs(15);
const RESPONSE_TIMEOUT: Duration = Duration::from_secs(30);
const STALL_TIMEOUT: Duration = Duration::from_secs(30);
const MAX_TEXT_BYTES: u64 = 1024 * 1024;
const BUFFER_BYTES: usize = 64 * 1024;

/// Netzwerkzugriff für die Hilfsprogramme.
pub struct HttpClient {
    agent: Agent,
}

impl HttpClient {
    /// Für die App: unverschlüsselte Adressen und Weiterleitungen werden abgelehnt.
    pub fn secure() -> Self {
        Self::with_https_only(true)
    }

    /// Nur für Tests mit einem Server auf dem eigenen Rechner.
    #[cfg(test)]
    pub fn for_local_tests() -> Self {
        Self::with_https_only(false)
    }

    fn with_https_only(https_only: bool) -> Self {
        let configuration = Agent::config_builder()
            .https_only(https_only)
            .timeout_connect(Some(CONNECT_TIMEOUT))
            .timeout_recv_response(Some(RESPONSE_TIMEOUT))
            .timeout_per_read(Some(STALL_TIMEOUT))
            .user_agent("yt-dpl-suite")
            .build();
        Self {
            agent: configuration.new_agent(),
        }
    }

    /// Lädt einen kurzen Text, zum Beispiel eine Prüfsummen-Liste.
    pub fn fetch_text(&self, url: &str) -> io::Result<String> {
        let mut response = self.agent.get(url).call().map_err(io::Error::other)?;
        response
            .body_mut()
            .with_config()
            .limit(MAX_TEXT_BYTES)
            .read_to_string()
            .map_err(io::Error::other)
    }

    /// Liefert das Ziel einer Weiterleitung, ohne ihr zu folgen.
    pub fn resolve_redirect(&self, url: &str) -> io::Result<String> {
        let response = self
            .agent
            .get(url)
            .config()
            .max_redirects(0)
            .max_redirects_will_error(false)
            .build()
            .call()
            .map_err(io::Error::other)?;
        response
            .headers()
            .get("location")
            .and_then(|location| location.to_str().ok())
            .map(str::to_owned)
            .ok_or_else(|| io::Error::other("Keine Weiterleitung erhalten"))
    }

    /// Lädt eine Datei und liefert ihre SHA-256-Prüfsumme.
    pub fn download(
        &self,
        url: &str,
        target: &Path,
        max_bytes: u64,
        mut on_progress: impl FnMut(u64, Option<u64>),
    ) -> io::Result<String> {
        let response = self.agent.get(url).call().map_err(io::Error::other)?;
        let total_bytes = response.body().content_length();
        // Ein Byte mehr als erlaubt lesen, damit zu große Dateien auffallen.
        let mut reader = response.into_body().into_reader().take(max_bytes + 1);
        let mut file = File::create(target)?;
        let mut hasher = Sha256::new();
        let mut buffer = vec![0; BUFFER_BYTES];
        let mut received_bytes = 0;
        loop {
            let count = reader.read(&mut buffer)?;
            if count == 0 {
                break;
            }
            received_bytes += count as u64;
            if received_bytes > max_bytes {
                return Err(io::Error::other("Die Datei ist größer als erlaubt"));
            }
            file.write_all(&buffer[..count])?;
            hasher.update(&buffer[..count]);
            on_progress(received_bytes, total_bytes);
        }
        file.sync_all()?;
        Ok(to_hex(&hasher.finalize()))
    }
}

fn to_hex(bytes: &[u8]) -> String {
    bytes.iter().map(|byte| format!("{byte:02x}")).collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::test_support::TestServer;

    #[test]
    fn unencrypted_addresses_are_rejected() {
        let server = TestServer::start([("/datei", b"inhalt".to_vec())]);
        let error = HttpClient::secure()
            .fetch_text(&server.url("/datei"))
            .unwrap_err();
        assert!(error.to_string().contains("https"), "{error}");
        assert_eq!(server.request_count(), 0);
    }

    #[test]
    fn download_returns_checksum_and_progress() {
        let folder = tempfile::tempdir().unwrap();
        let target = folder.path().join("datei");
        let server = TestServer::start([("/datei", b"abc".to_vec())]);
        let mut last_progress = (0, None);
        let checksum = HttpClient::for_local_tests()
            .download(&server.url("/datei"), &target, 100, |received, total| {
                last_progress = (received, total);
            })
            .unwrap();
        assert_eq!(
            checksum,
            "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad"
        );
        assert_eq!(last_progress, (3, Some(3)));
        assert_eq!(std::fs::read(target).unwrap(), b"abc");
    }

    #[test]
    fn oversized_and_missing_files_fail() {
        let folder = tempfile::tempdir().unwrap();
        let target = folder.path().join("datei");
        let server = TestServer::start([("/datei", vec![0; 1000])]);
        let client = HttpClient::for_local_tests();
        assert!(
            client
                .download(&server.url("/datei"), &target, 999, |_, _| {})
                .is_err()
        );
        assert!(
            client
                .download(&server.url("/fehlt"), &target, 999, |_, _| {})
                .is_err()
        );
    }

    #[test]
    fn redirect_target_is_returned_without_following() {
        let server = TestServer::start([]);
        server.add_redirect("/neueste", "/version/1");
        let location = HttpClient::for_local_tests()
            .resolve_redirect(&server.url("/neueste"))
            .unwrap();
        assert_eq!(location, "/version/1");
        assert_eq!(server.request_count(), 1);
    }
}
