use std::time::{Duration, Instant};

use anyhow::Context;
use esp_idf_svc::eventloop::EspSystemEventLoop;
use esp_idf_svc::hal::modem::Modem;
use esp_idf_svc::nvs::EspDefaultNvsPartition;
use esp_idf_svc::sntp::EspSntp;
use esp_idf_svc::wifi::{BlockingWifi, EspWifi};

use super::config::Config;
use crate::clock;
use crate::spotify::auth::{refresh, TokenState};
use crate::spotify::client::Client;
use crate::state::UiState;
use crate::wifi::{self, ReconnectState};

const POLL_INTERVAL: Duration = Duration::from_secs(3);

pub(super) struct Network<'a> {
    wifi: BlockingWifi<EspWifi<'a>>,
    client: Client,
    reconnect: ReconnectState,
    last_poll: Option<Instant>,
    // keep the service alive for ongoing clock synchronization
    _clock: EspSntp<'static>,
}

impl<'a> Network<'a> {
    pub(super) fn connect(
        modem: Modem<'a>,
        event_loop: EspSystemEventLoop,
        nvs: EspDefaultNvsPartition,
        config: Config,
    ) -> anyhow::Result<Self> {
        let wifi = wifi::connect(
            modem,
            event_loop,
            config.wifi_ssid,
            config.wifi_password,
            nvs,
        )
        .context("Wi-Fi connection failed")?;
        let clock = clock::synchronize().context("Clock synchronization failed")?;
        let mut credentials = config.spotify;
        let token = refresh(&credentials).context("Obtaining a Spotify access token failed")?;
        let token_state = TokenState::new(&mut credentials, token);

        Ok(Self {
            wifi,
            client: Client::new(credentials, token_state),
            reconnect: ReconnectState::new(true),
            last_poll: None,
            _clock: clock,
        })
    }

    pub(super) fn update(&mut self, state: &mut UiState) -> anyhow::Result<()> {
        wifi::maintain_connection(&mut self.wifi, &mut self.reconnect)
            .context("Wi-Fi recovery failed")?;
        state.connected = self
            .wifi
            .is_up()
            .context("Checking network readiness failed")?;
        if !state.connected {
            return Ok(());
        }

        self.client
            .refresh_if_needed()
            .context("Spotify token renewal failed")?;
        if self
            .last_poll
            .map_or(true, |last| last.elapsed() >= POLL_INTERVAL)
        {
            self.poll_playback(state);
        }
        Ok(())
    }

    fn poll_playback(&mut self, state: &mut UiState) {
        match self.client.get_playback_state() {
            Ok(playback) => {
                state.update_playback(playback);
                state.error_message = None;
            }
            Err(error) => {
                // keep the last screen and try again on the next poll
                log::warn!("Updating Spotify playback failed: {:#}", error);
                state.error_message = Some("Spotify request error".to_owned());
            }
        }
        // space requests from completion, including failed requests
        self.last_poll = Some(Instant::now());
    }
}
