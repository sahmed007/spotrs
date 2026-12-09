mod devices;
mod playback;
mod playlists;
mod request;
mod settings;

use std::time::Instant;

use super::auth::{self, Credentials, TokenState};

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
}
