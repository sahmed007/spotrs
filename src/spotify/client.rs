use super::models::PlaybackState;
use crate::http;
use crate::http::read_body;
use anyhow::Context;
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

pub(crate) fn playback_state(access_token: &str) -> anyhow::Result<Option<PlaybackState>> {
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
