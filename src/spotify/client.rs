use super::models::{
    Device, DeviceResponse, PlaybackState, Playlist, PlaylistsResponse, RepeatMode,
};
use crate::http;
use crate::http::read_body;
use anyhow::{Context, Ok};
use esp_idf_svc::http::Method;

const HTTP_OK: u16 = 200;
const HTTP_NO_CONTENT: u16 = 204;

struct ApiResponse {
    status: u16,
    body: Vec<u8>,
}

fn request(
    method: Method,
    url: &str,
    access_token: &str,
    body: Option<&[u8]>,
) -> anyhow::Result<ApiResponse> {
    let bearer_token = format!("Bearer {access_token}");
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
    let body = read_body(&mut http_client)?;

    Ok(ApiResponse { status, body })
}

pub(crate) fn get_playback_state(access_token: &str) -> anyhow::Result<Option<PlaybackState>> {
    let response = request(
        Method::Get,
        "https://api.spotify.com/v1/me/player",
        access_token,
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

pub(crate) fn pause(access_token: &str) -> anyhow::Result<()> {
    let response = request(
        Method::Put,
        "https://api.spotify.com/v1/me/player/pause",
        access_token,
        None,
    )?;

    if response.status == HTTP_NO_CONTENT {
        return Ok(());
    }

    anyhow::bail!("Spotify pause request failed (HTTP {})", response.status);
}

pub(crate) fn play(access_token: &str) -> anyhow::Result<()> {
    let response = request(
        Method::Put,
        "https://api.spotify.com/v1/me/player/play",
        access_token,
        None,
    )?;

    if response.status == HTTP_NO_CONTENT {
        return Ok(());
    }

    anyhow::bail!("Spotify play request failed (HTTP {})", response.status);
}

pub(crate) fn next_track(access_token: &str) -> anyhow::Result<()> {
    let response = request(
        Method::Post,
        "https://api.spotify.com/v1/me/player/next",
        access_token,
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

pub(crate) fn previous_track(access_token: &str) -> anyhow::Result<()> {
    let response = request(
        Method::Post,
        "https://api.spotify.com/v1/me/player/previous",
        access_token,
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

pub(crate) fn set_volume(access_token: &str, volume_percent: u8) -> anyhow::Result<()> {
    if volume_percent > 100 {
        anyhow::bail!("Volume must be between 0 and 100");
    }

    let url =
        format!("https://api.spotify.com/v1/me/player/volume?volume_percent={volume_percent}");

    let response = request(Method::Put, &url, access_token, None)?;

    if response.status == HTTP_NO_CONTENT {
        return Ok(());
    }

    anyhow::bail!(
        "Spotify set-volume request failed (HTTP {})",
        response.status
    );
}

pub(crate) fn set_shuffle(access_token: &str, enabled: bool) -> anyhow::Result<()> {
    let url = format!("https://api.spotify.com/v1/me/player/shuffle?state={enabled}");
    let response = request(Method::Put, &url, access_token, None)?;

    if response.status == HTTP_NO_CONTENT {
        return Ok(());
    }

    anyhow::bail!(
        "Spotify set-shuffle request failed (HTTP {})",
        response.status
    );
}

pub(crate) fn set_repeat(access_token: &str, mode: RepeatMode) -> anyhow::Result<()> {
    let state = match mode {
        RepeatMode::Off => "off",
        RepeatMode::Context => "context",
        RepeatMode::Track => "track",
    };

    let url = format!("https://api.spotify.com/v1/me/player/repeat?state={state}");
    let response = request(Method::Put, &url, access_token, None)?;

    if response.status == HTTP_NO_CONTENT {
        return Ok(());
    }

    anyhow::bail!(
        "Spotify set-repeat request failed (HTTP {})",
        response.status
    );
}

pub(crate) fn get_devices(access_token: &str) -> anyhow::Result<Vec<Device>> {
    let response = request(
        Method::Get,
        "https://api.spotify.com/v1/me/player/devices",
        access_token,
        None,
    )?;

    if response.status != HTTP_OK {
        anyhow::bail!("Spotify devices request failed (HTTP {})", response.status);
    }

    let device_response = serde_json::from_slice::<DeviceResponse>(&response.body)?;
    Ok(device_response.devices)
}

pub(crate) fn play_playlist(access_token: &str, playlist_uri: &str) -> anyhow::Result<()> {
    let payload = serde_json::json!({
        "context_uri": playlist_uri
    });

    let body = serde_json::to_vec(&payload)?;

    let response = request(
        Method::Put,
        "https://api.spotify.com/v1/me/player/play",
        access_token,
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

pub(crate) fn get_playlists(access_token: &str) -> anyhow::Result<Vec<Playlist>> {
    const MAX_PLAYLISTS: usize = 100;
    let mut playlists: Vec<Playlist> = Vec::new();
    let mut next_url = Some(String::from("https://api.spotify.com/v1/me/playlists"));

    while let Some(url) = next_url {
        let response = request(Method::Get, &url, access_token, None)?;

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
