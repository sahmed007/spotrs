use std::time::{Duration, Instant};

use anyhow::Context;
use esp_idf_svc::http::Method;

use super::{ApiResponse, Client, HTTP_TOO_MANY_REQUESTS, HTTP_UNAUTHORIZED};
use crate::http::{self, read_body};

impl Client {
    pub(super) fn request(
        &mut self,
        method: Method,
        url: &str,
        body: Option<&[u8]>,
    ) -> anyhow::Result<ApiResponse> {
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

        let body = if (200..300).contains(&status) {
            read_body(&mut http_client)?
        } else {
            Vec::new()
        };

        Ok(ApiResponse { status, body })
    }
}
