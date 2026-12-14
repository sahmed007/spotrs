use std::sync::mpsc::SyncSender;
use std::time::{Duration, Instant};

use anyhow::Context;
use esp_idf_svc::eventloop::EspSystemEventLoop;
use esp_idf_svc::hal::modem::Modem;
use esp_idf_svc::nvs::EspDefaultNvsPartition;
use esp_idf_svc::sntp::EspSntp;
use esp_idf_svc::wifi::{BlockingWifi, EspWifi};

use super::config::Config;
use crate::clock;
use crate::input::Command;
use crate::spotify::auth::{refresh, TokenState};
use crate::spotify::client::Client;
use crate::spotify::models::{PlaybackState, Playlist};
use crate::wifi::{self, ReconnectState};

const POLL_INTERVAL: Duration = Duration::from_secs(3);
const PLAYLIST_RETRY_INTERVAL: Duration = Duration::from_secs(30);

pub(super) enum NetworkEvent {
    Connected(bool),
    Playback(Option<PlaybackState>),
    Playlists(Vec<Playlist>),
    Error(String),
}

pub(super) struct Network<'a> {
    wifi: BlockingWifi<EspWifi<'a>>,
    client: Client,
    reconnect: ReconnectState,
    last_poll: Option<Instant>,
    last_connected: Option<bool>,
    playlists_loaded: bool,
    last_playlist_attempt: Option<Instant>,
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
            last_connected: None,
            playlists_loaded: false,
            last_playlist_attempt: None,
            _clock: clock,
        })
    }

    pub(super) fn execute(&mut self, command: Command) -> anyhow::Result<()> {
        match command {
            Command::PreviousTrack => self.client.previous_track(),
            Command::NextTrack => self.client.next_track(),
            Command::SetVolume(percent) => self.client.set_volume(percent),
            Command::SetShuffle(enabled) => self.client.set_shuffle(enabled),
            Command::SetRepeat(mode) => self.client.set_repeat(mode),
            Command::PlayPlaylist(uri) => self.client.play_playlist(&uri),
            Command::TogglePlayback => {
                let playback = self.client.get_playback_state()?;
                let Some(playback) = playback else {
                    anyhow::bail!("No active playback");
                };

                if playback.is_playing {
                    self.client.pause()
                } else {
                    self.client.play()
                }
            }
        }
    }

    pub(super) fn update(&mut self, events: &SyncSender<NetworkEvent>) -> anyhow::Result<()> {
        wifi::maintain_connection(&mut self.wifi, &mut self.reconnect)
            .context("Wi-Fi recovery failed")?;

        let connected = self
            .wifi
            .is_up()
            .context("Checking network readiness failed")?;

        if self.last_connected != Some(connected) {
            events
                .send(NetworkEvent::Connected(connected))
                .map_err(|_| anyhow::anyhow!("UI event receiver disconnected"))?;
            self.last_connected = Some(connected);
        }

        if !connected {
            return Ok(());
        }

        self.client
            .refresh_if_needed()
            .context("Spotify token renewal failed")?;

        if self
            .last_poll
            .map_or(true, |last| last.elapsed() >= POLL_INTERVAL)
        {
            let event = self.poll_playback();
            events
                .send(event)
                .map_err(|_| anyhow::anyhow!("UI event receiver disconnected"))?;
        }

        if !self.playlists_loaded
            && self
                .last_playlist_attempt
                .map_or(true, |last| last.elapsed() >= PLAYLIST_RETRY_INTERVAL)
        {
            let event = self.load_playlists();
            self.last_playlist_attempt = Some(Instant::now());
            self.playlists_loaded = matches!(&event, NetworkEvent::Playlists(_));
            events
                .send(event)
                .map_err(|_| anyhow::anyhow!("UI event receiver disconnected"))?;
        }
        Ok(())
    }

    fn load_playlists(&mut self) -> NetworkEvent {
        match self.client.get_playlists() {
            Ok(playlists) => NetworkEvent::Playlists(playlists),
            Err(error) => {
                log::warn!("Loading Spotify playlists failed: {:#}", error);
                NetworkEvent::Error("Playlist load failed".to_owned())
            }
        }
    }

    fn poll_playback(&mut self) -> NetworkEvent {
        let event = match self.client.get_playback_state() {
            Ok(playback) => NetworkEvent::Playback(playback),
            Err(error) => {
                // keep the last screen and try again on the next poll
                log::warn!("Updating Spotify playback failed: {:#}", error);
                NetworkEvent::Error("Spotify request error".to_owned())
            }
        };
        // space requests from completion, including failed requests
        self.last_poll = Some(Instant::now());
        event
    }
}
