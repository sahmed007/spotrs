use anyhow::Context;
use esp_idf_svc::http::client::{Configuration, EspHttpConnection};
use esp_idf_svc::http::Method;

const MAX_BODY_BYTES: usize = 4096;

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

    // configure and create HTTP client
    let http_client_configuration = Configuration {
        crt_bundle_attach: Some(esp_idf_svc::sys::esp_crt_bundle_attach),
        ..Default::default()
    };

    let mut http_client = EspHttpConnection::new(&http_client_configuration)?;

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

    let mut buffer = [0u8; 512];
    let mut body: Vec<u8> = Vec::new();

    loop {
        let bytes_read = http_client.read(&mut buffer)?;

        // signifies that there is nothing else to be read
        if bytes_read == 0 {
            break;
        }

        // enforce the total response body limit
        if body.len() + bytes_read > MAX_BODY_BYTES {
            anyhow::bail!("Response body exceeds {} bytes", MAX_BODY_BYTES);
        }

        body.extend_from_slice(&buffer[..bytes_read]);
    }

    let token_response = serde_json::from_slice::<TokenResponse>(&body)?;
    Ok(token_response)
}
