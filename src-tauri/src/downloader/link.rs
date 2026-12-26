//! Prüft Links, bevor sie an yt-dlp gehen.

use serde::{Deserialize, Serialize};
use url::{Host, Url};

use crate::error::AppError;

const MAX_LINK_LENGTH: usize = 4096;

/// Ein geprüfter Link. Er beginnt immer mit `http://` oder `https://`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(try_from = "String", into = "String")]
pub struct VideoLink(String);

impl VideoLink {
    /// Nimmt nur echte Weblinks an und lehnt alles andere ab.
    pub fn parse(input: &str) -> Result<Self, AppError> {
        let trimmed = input.trim();
        let has_forbidden_characters = trimmed
            .chars()
            .any(|character| character.is_whitespace() || character.is_control());
        if trimmed.len() > MAX_LINK_LENGTH || has_forbidden_characters {
            return Err(AppError::InvalidLink);
        }
        let url = Url::parse(trimmed).map_err(|_| AppError::InvalidLink)?;
        let is_web_link = matches!(url.scheme(), "http" | "https");
        let has_plausible_host = match url.host() {
            Some(Host::Domain(domain)) => domain.contains('.') || domain == "localhost",
            Some(Host::Ipv4(_) | Host::Ipv6(_)) => true,
            None => false,
        };
        if is_web_link && has_plausible_host {
            Ok(Self(url.into()))
        } else {
            Err(AppError::InvalidLink)
        }
    }

    pub fn as_str(&self) -> &str {
        &self.0
    }
}

impl TryFrom<String> for VideoLink {
    type Error = AppError;

    fn try_from(value: String) -> Result<Self, AppError> {
        Self::parse(&value)
    }
}

impl From<VideoLink> for String {
    fn from(link: VideoLink) -> Self {
        link.0
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn accepts_web_links_and_trims_spaces() {
        let link = VideoLink::parse("  https://www.youtube.com/watch?v=abc&t=5 \n").unwrap();
        assert_eq!(link.as_str(), "https://www.youtube.com/watch?v=abc&t=5");
        assert!(VideoLink::parse("http://example.com/video").is_ok());
    }

    #[test]
    fn rejects_everything_that_is_not_a_web_link() {
        let long_link = format!("https://example.com/{}", "a".repeat(5000));
        for input in [
            "",
            "hallo",
            "example.com/video",
            "https://",
            "https://ohnepunkt/video",
            "file:///etc/passwd",
            "ftp://example.com/video",
            "javascript:alert(1)",
            "--exec=rm",
            "ytsearch:katzen",
            "https://example.com/a b",
            "https://example.com/a\n--exec=rm",
            long_link.as_str(),
        ] {
            assert!(VideoLink::parse(input).is_err(), "angenommen: {input:?}");
        }
    }

    #[test]
    fn stored_links_are_checked_when_loading() {
        assert!(serde_json::from_str::<VideoLink>("\"https://example.com/v\"").is_ok());
        assert!(serde_json::from_str::<VideoLink>("\"file:///etc/passwd\"").is_err());
    }
}
