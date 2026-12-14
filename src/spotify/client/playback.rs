use esp_idf_svc::http::Method;

use super::{Client, HTTP_NO_CONTENT, HTTP_OK};
use crate::spotify::models::PlaybackState;

impl Client {
    pub(crate) fn get_playback_state(&mut self) -> anyhow::Result<Option<PlaybackState>> {
        let response = self.request(
            Method::Get,
            "https://api.spotify.com/v1/me/player?additional_types=track,episode",
            None,
        )?;

        if response.status == HTTP_NO_CONTENT {
            return Ok(None);
        }

        if response.status != HTTP_OK {
            anyhow::bail!("Spotify playback request failed (HTTP {})", response.status);
        }

        let state = serde_json::from_slice::<PlaybackState>(&response.body)?;
        Ok(Some(state))
    }

    pub(crate) fn pause(&mut self) -> anyhow::Result<()> {
        let response = self.request(
            Method::Put,
            "https://api.spotify.com/v1/me/player/pause",
            None,
        )?;

        if (200..300).contains(&response.status) {
            return Ok(());
        }

        anyhow::bail!("Spotify pause request failed (HTTP {})", response.status);
    }

    pub(crate) fn play(&mut self) -> anyhow::Result<()> {
        let response = self.request(
            Method::Put,
            "https://api.spotify.com/v1/me/player/play",
            None,
        )?;

        if (200..300).contains(&response.status) {
            return Ok(());
        }

        anyhow::bail!("Spotify play request failed (HTTP {})", response.status);
    }

    pub(crate) fn next_track(&mut self) -> anyhow::Result<()> {
        let response = self.request(
            Method::Post,
            "https://api.spotify.com/v1/me/player/next",
            None,
        )?;

        if (200..300).contains(&response.status) {
            return Ok(());
        }

        anyhow::bail!(
            "Spotify next-track request failed (HTTP {})",
            response.status
        );
    }

    pub(crate) fn previous_track(&mut self) -> anyhow::Result<()> {
        let response = self.request(
            Method::Post,
            "https://api.spotify.com/v1/me/player/previous",
            None,
        )?;

        if (200..300).contains(&response.status) {
            return Ok(());
        }

        anyhow::bail!(
            "Spotify previous-track request failed (HTTP {})",
            response.status
        );
    }

    pub(crate) fn set_volume(&mut self, volume_percent: u8) -> anyhow::Result<()> {
        if volume_percent > 100 {
            anyhow::bail!("Volume must be between 0 and 100");
        }

        let url =
            format!("https://api.spotify.com/v1/me/player/volume?volume_percent={volume_percent}");

        let response = self.request(Method::Put, &url, None)?;

        if (200..300).contains(&response.status) {
            return Ok(());
        }

        anyhow::bail!(
            "Spotify set-volume request failed (HTTP {})",
            response.status
        );
    }
}
