use std::time::{Duration, Instant};

use anyhow::Context;
use esp_idf_svc::http::Method;

use super::auth::{self, Credentials, TokenState};
use super::models::{
    Device, DeviceResponse, PlaybackState, Playlist, PlaylistsResponse, RepeatMode,
};
use crate::http;
use crate::http::read_body;

const HTTP_OK: u16 = 200;
const HTTP_NO_CONTENT: u16 = 204;
const HTTP_UNAUTHORIZED: u16 = 401;
const HTTP_TOO_MANY_REQUESTS: u16 = 429;

struct ApiResponse {
    status: u16,
    body: Vec<u8>,
}

pub(crate) struct Client {
    credentials: Credentials,
    token_state: TokenState,
    retry_at: Option<Instant>,
}

impl Client {
    pub(crate) fn new(credentials: Credentials, token_state: TokenState) -> Self {
        Self {
            credentials,
            token_state,
            retry_at: None,
        }
    }

    pub(crate) fn refresh_if_needed(&mut self) -> anyhow::Result<()> {
        if self.token_state.needs_refresh() {
            self.refresh_token()?;
        }
        Ok(())
    }

    fn refresh_token(&mut self) -> anyhow::Result<()> {
        let token = auth::refresh(&self.credentials)?;
        self.token_state.update(&mut self.credentials, token);
        log::info!("Spotify access token renewed");
        Ok(())
    }

    fn request(
        &mut self,
        method: Method,
        url: &str,
        body: Option<&[u8]>,
    ) -> anyhow::Result<ApiResponse> {
        // Reject requests during the cooldown without blocking the main loop.
        if let Some(deadline) = self.retry_at {
            if Instant::now() < deadline {
                anyhow::bail!("Spotify rate-limit cooldown is still active");
            }
            self.retry_at = None;
        }

        self.refresh_if_needed()?;
        let response = self.request_once(method, url, body)?;
        if response.status == HTTP_UNAUTHORIZED {
            self.refresh_token()?;
            // Exactly one retry, only after an explicit 401 response.
            return self.request_once(method, url, body);
        }
        Ok(response)
    }

    fn request_once(
        &mut self,
        method: Method,
        url: &str,
        body: Option<&[u8]>,
    ) -> anyhow::Result<ApiResponse> {
        let bearer_token = format!("Bearer {}", self.token_state.access_token());
        let mut headers = vec![("Authorization", bearer_token.as_str())];
        let mut http_client = http::new_connection()?;

        let body_length = match body {
            Some(bytes) => bytes.len(),
            None => 0,
        };

        let content_length = body_length.to_string();

        if body.is_some() {
            headers.push(("Content-Length", content_length.as_str()));
            headers.push(("Content-Type", "application/json"));
        }

        http_client
            .initiate_request(method, url, &headers)
            .context("Preparing HTTP request initiation failed")?;

        if let Some(bytes) = body {
            http_client.write_all(bytes)?;
        }

        http_client
            .initiate_response()
            .context("Receiving Spotify response failed")?;

        let status = http_client.status();
        if status == HTTP_TOO_MANY_REQUESTS {
            let seconds = http_client
                .header("Retry-After")
                .and_then(|value| value.trim().parse::<u64>().ok())
                .unwrap_or(30);
            self.retry_at = Some(
                Instant::now()
                    .checked_add(Duration::from_secs(seconds))
                    .context("Spotify Retry-After is too large")?,
            );
            anyhow::bail!("Spotify rate limited (HTTP 429); wait {} seconds", seconds);
        }

        // Error bodies are not needed for status handling or a 401 retry.
        let body = if (200..300).contains(&status) {
            read_body(&mut http_client)?
        } else {
            Vec::new()
        };

        Ok(ApiResponse { status, body })
    }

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

        if response.status == HTTP_NO_CONTENT {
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

        if response.status == HTTP_NO_CONTENT {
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

        if response.status == HTTP_NO_CONTENT {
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

        if response.status == HTTP_NO_CONTENT {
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

        if response.status == HTTP_NO_CONTENT {
            return Ok(());
        }

        anyhow::bail!(
            "Spotify set-volume request failed (HTTP {})",
            response.status
        );
    }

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

    pub(crate) fn get_devices(&mut self) -> anyhow::Result<Vec<Device>> {
        let response = self.request(
            Method::Get,
            "https://api.spotify.com/v1/me/player/devices",
            None,
        )?;

        if response.status != HTTP_OK {
            anyhow::bail!("Spotify devices request failed (HTTP {})", response.status);
        }

        let device_response = serde_json::from_slice::<DeviceResponse>(&response.body)?;
        Ok(device_response.devices)
    }

    pub(crate) fn play_playlist(&mut self, playlist_uri: &str) -> anyhow::Result<()> {
        let payload = serde_json::json!({
            "context_uri": playlist_uri
        });

        let body = serde_json::to_vec(&payload)?;

        let response = self.request(
            Method::Put,
            "https://api.spotify.com/v1/me/player/play",
            Some(&body),
        )?;

        if response.status != HTTP_NO_CONTENT {
            anyhow::bail!(
                "Spotify play-playlist request failed (HTTP {})",
                response.status
            );
        }

        Ok(())
    }

    pub(crate) fn get_playlists(&mut self) -> anyhow::Result<Vec<Playlist>> {
        const MAX_PLAYLISTS: usize = 100;
        let mut playlists: Vec<Playlist> = Vec::new();
        let mut next_url = Some(String::from("https://api.spotify.com/v1/me/playlists"));

        while let Some(url) = next_url {
            let response = self.request(Method::Get, &url, None)?;

            if response.status != HTTP_OK {
                anyhow::bail!(
                    "Spotify playlists request failed (HTTP {})",
                    response.status
                );
            }

            let page = serde_json::from_slice::<PlaylistsResponse>(&response.body)?;
            let remaining = MAX_PLAYLISTS - playlists.len();
            playlists.extend(page.items.into_iter().take(remaining));

            if playlists.len() == MAX_PLAYLISTS {
                break;
            }

            next_url = page.next;
        }

        Ok(playlists)
    }

    pub(crate) fn get_active_device(&mut self) -> anyhow::Result<Device> {
        let devices = self.get_devices()?;

        let device = devices
            .into_iter()
            .find(|device| device.is_active)
            .context("No active Spotify device; open Spotify and start playback")?;

        if device.is_restricted {
            anyhow::bail!("The active Spotify device does not allow playback controls");
        }

        Ok(device)
    }
}
