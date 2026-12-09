use std::time::{Duration, Instant};

use anyhow::Context;
use esp_idf_svc::http::Method;

use crate::http;

#[derive(serde::Deserialize)]
pub(crate) struct Credentials {
    client_id: String,
    refresh_token: String,
}

#[derive(serde::Deserialize)]
pub(crate) struct TokenResponse {
    access_token: String,
    expires_in: u64,
    refresh_token: Option<String>,
}

pub(crate) struct TokenState {
    token_response: TokenResponse,
    renewal_deadline: Instant,
}

impl TokenState {
    pub(crate) fn new(credentials: &mut Credentials, token: TokenResponse) -> Self {
        if let Some(new_refresh_token) = &token.refresh_token {
            credentials.refresh_token = new_refresh_token.clone();
        }

        let refresh_at = Instant::now() + Duration::from_secs(token.expires_in.saturating_sub(60));

        Self {
            token_response: token,
            renewal_deadline: refresh_at,
        }
    }

    pub(crate) fn access_token(&self) -> &str {
        &self.token_response.access_token
    }

    pub(crate) fn needs_refresh(&self) -> bool {
        Instant::now() >= self.renewal_deadline
    }

    pub(crate) fn update(&mut self, credentials: &mut Credentials, token: TokenResponse) {
        *self = Self::new(credentials, token);
    }
}

pub(crate) fn refresh(credentials: &Credentials) -> anyhow::Result<TokenResponse> {
    let form_fields = [
        ("grant_type", "refresh_token"),
        ("refresh_token", credentials.refresh_token.as_str()),
        ("client_id", credentials.client_id.as_str()),
    ];

    let request_body = serde_urlencoded::to_string(&form_fields)?;
    let content_length = request_body.len().to_string();

    let headers = [
        ("Content-Type", "application/x-www-form-urlencoded"),
        ("Content-Length", content_length.as_str()),
    ];

    let mut http_client = http::new_connection()?;

    // initiate a HTTP request
    http_client
        .initiate_request(
            Method::Post,
            "https://accounts.spotify.com/api/token",
            &headers,
        )
        .context("Preparing HTTP request initiation failed")?;

    http_client.write_all(request_body.as_bytes())?;

    // initiate HTTP response
    http_client
        .initiate_response()
        .context("Preparing HTTP response capture failed")?;

    let response_status = http_client.status();
    log::info!("Status: {}", response_status);

    if response_status != 200 {
        anyhow::bail!("Spotify token refresh failed (HTTP {})", response_status);
    }

    let body = http::read_body(&mut http_client)?;

    let token_response = serde_json::from_slice::<TokenResponse>(&body)?;
    Ok(token_response)
}
