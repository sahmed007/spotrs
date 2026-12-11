mod clock;
mod display;
mod http;
mod input;
mod spotify;
mod state;
mod status_led;
mod wifi;

use std::thread;
use std::time::{Duration, Instant};

use anyhow::Context;
use esp_idf_svc::eventloop::EspSystemEventLoop;
use esp_idf_svc::hal::peripherals::Peripherals;
use esp_idf_svc::nvs::EspDefaultNvsPartition;

use crate::display::Display;
use crate::input::{ButtonEvent, Inputs};
use crate::spotify::auth::{refresh, Credentials, TokenState};
use crate::spotify::client::Client;
use crate::state::UiState;
use crate::status_led::{LedStatus, StatusLed};

fn main() {
    // link the ESP-IDF runtime patches and initialize logging before startup
    esp_idf_svc::sys::link_patches();
    esp_idf_svc::log::EspLogger::initialize_default();

    if let Err(error) = run() {
        log::error!("SpotRS stopped: {:#}", error);
    }
}

fn run() -> anyhow::Result<()> {
    // load embedded configuration without logging credential contents
    let mut wifi_secrets = include_str!("../secrets/wifi.txt").lines();
    let wifi_ssid = wifi_secrets.next().context("Wi-Fi SSID line is missing")?;

    let wifi_password = wifi_secrets
        .next()
        .context("Wi-Fi password line is missing")?;

    let mut spotify_credentials =
        serde_json::from_str::<Credentials>(include_str!("../secrets/spotify.json"))
            .map_err(|_| anyhow::anyhow!("Could not parse Spotify credentials"))?;

    let peripherals = Peripherals::take().context("Taking peripherals failed")?;
    let system_event_loop = EspSystemEventLoop::take().context("The system event loop failed")?;
    let nonvolatile_storage = EspDefaultNvsPartition::take().context("Initializing NVS failed")?;
    let pins = peripherals.pins;

    let mut status_led = StatusLed::new(pins.gpio32).context("Status LED initialization failed")?;
    status_led.update(LedStatus::Disconnected)?;

    let mut inputs = Inputs::new(pins.gpio25, pins.gpio26, pins.gpio27, pins.gpio33)
        .context("Button initialization failed")?;

    // render the initial screen before connecting to the network
    let mut display = Display::init(
        peripherals.spi2,
        pins.gpio18,
        pins.gpio23,
        pins.gpio16,
        pins.gpio17,
        pins.gpio19,
    )
    .context("Display initialization failed")?;

    let mut ui_state = UiState::new();

    display
        .render(&ui_state)
        .context("Rendering the initial screen failed")?;

    let mut wifi_driver = wifi::connect(
        peripherals.modem,
        system_event_loop,
        wifi_ssid,
        wifi_password,
        nonvolatile_storage,
    )
    .context("Wi-Fi connection failed")?;

    // keep the SNTP service alive for ongoing clock synchronization
    let _clock = clock::synchronize().context("Clock synchronization failed")?;

    let token_response =
        refresh(&spotify_credentials).context("Obtaining a Spotify access token failed")?;

    let token_state = TokenState::new(&mut spotify_credentials, token_response);
    let mut spotify_client = Client::new(spotify_credentials, token_state);

    // keep hardware and services alive while maintaining connectivity and tokens
    let mut reconnect_state = wifi::ReconnectState::new(true);
    let poll_interval = Duration::from_secs(3);
    let mut last_poll: Option<Instant> = None;

    loop {
        for event in inputs.poll().into_iter().flatten() {
            if let ButtonEvent::Pressed(button) = event {
                if let Some(command) = ui_state.handle_button(button) {
                    log::info!("Mock command: {:?}", command);
                }
            }
        }

        // show navigation changes before starting any network requests
        display.render(&ui_state)?;

        wifi::maintain_connection(&mut wifi_driver, &mut reconnect_state)
            .context("Wi-Fi recovery failed")?;

        ui_state.connected = wifi_driver
            .is_up()
            .context("Checking network readiness failed")?;

        if ui_state.connected {
            spotify_client
                .refresh_if_needed()
                .context("Spotify token renewal failed")?;

            if last_poll.map_or(true, |last| last.elapsed() >= poll_interval) {
                match spotify_client.get_playback_state() {
                    Ok(playback) => {
                        ui_state.update_playback(playback);
                        ui_state.error_message = None;
                    }
                    Err(error) => {
                        // keep the last screen and try again on the next poll
                        log::warn!("Updating Spotify playback failed: {:#}", error);
                        ui_state.error_message = Some("Spotify request error".to_owned());
                    }
                }
                // space requests from completion, including failed requests
                last_poll = Some(Instant::now());
            }
        }

        let led_status = if !ui_state.connected {
            LedStatus::Disconnected
        } else if ui_state.error_message.is_some() {
            LedStatus::Error
        } else {
            LedStatus::Connected
        };
        status_led
            .update(led_status)
            .context("Updating status LED failed")?;

        // animate text locally between Spotify requests
        display.render(&ui_state)?;

        thread::sleep(Duration::from_millis(5));
    }
}
