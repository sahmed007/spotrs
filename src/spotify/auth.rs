use crate::http;
use anyhow::Context;
use esp_idf_svc::http::Method;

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
