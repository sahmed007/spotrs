use esp_idf_svc::http::Method;

use super::{Client, HTTP_NO_CONTENT};
use crate::spotify::models::RepeatMode;

impl Client {
    pub(crate) fn set_shuffle(&mut self, enabled: bool) -> anyhow::Result<()> {
        let url = format!("https://api.spotify.com/v1/me/player/shuffle?state={enabled}");
        let response = self.request(Method::Put, &url, None)?;

        if response.status == HTTP_NO_CONTENT {
            return Ok(());
        }

        anyhow::bail!(
            "Spotify set-shuffle request failed (HTTP {})",
            response.status
        );
    }

    pub(crate) fn set_repeat(&mut self, mode: RepeatMode) -> anyhow::Result<()> {
        let state = match mode {
            RepeatMode::Off => "off",
            RepeatMode::Context => "context",
            RepeatMode::Track => "track",
        };

        let url = format!("https://api.spotify.com/v1/me/player/repeat?state={state}");
        let response = self.request(Method::Put, &url, None)?;

        if response.status == HTTP_NO_CONTENT {
            return Ok(());
        }

        anyhow::bail!(
            "Spotify set-repeat request failed (HTTP {})",
            response.status
        );
    }
}
