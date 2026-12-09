mod clock;
mod display;
mod http;
mod spotify;
mod state;
mod wifi;
use crate::{display::Display, spotify::auth::refresh};
use clock::synchronize;
use esp_idf_svc::eventloop::EspSystemEventLoop;
use esp_idf_svc::hal::peripherals::Peripherals;
use esp_idf_svc::nvs::EspDefaultNvsPartition;
use wifi::{connect, maintain_connection};

fn main() {
    // It is necessary to call this function once. Otherwise, some patches to the runtime
    // implemented by esp-idf-sys might not link properly. See https://github.com/esp-rs/esp-idf-template/issues/71
    esp_idf_svc::sys::link_patches();

    // Bind the log crate to the ESP Logging facilities
    esp_idf_svc::log::EspLogger::initialize_default();

    // get secrets
    let mut wifi_secrets = include_str!("../secrets/wifi.txt").lines();
    let wifi_ssid = wifi_secrets.next().unwrap();
    let wifi_password = wifi_secrets.next().unwrap();

    // get spotify creds
    let mut spotify_credentials = match serde_json::from_str::<spotify::auth::Credentials>(
        include_str!("../secrets/spotify.json"),
    ) {
        Ok(credentials) => credentials,
        Err(_) => {
            log::error!("Could not parse Spotify credentials");
            return;
        }
    };

    // obtain peripherals and attempt to use WIFI driver for connection along with SPI for OLED
    let peripherals = Peripherals::take().unwrap();
    let system_event_loop = EspSystemEventLoop::take().unwrap();
    let nonvolatile_storage = EspDefaultNvsPartition::take().unwrap();
    let pins = peripherals.pins;

    let mut display = match Display::init(
        peripherals.spi2,
        pins.gpio18,
        pins.gpio23,
        pins.gpio16,
        pins.gpio17,
        pins.gpio19,
    ) {
        Ok(display) => display,
        Err(error) => {
            log::error!("Display initialization failed: {:#}", error);
            return;
        }
    };

    if let Err(error) = display.show_text("Hello, SpotRS!") {
        log::error!("Displaying text failed: {:#}", error);
        return;
    }

    let ui_state = state::UiState::new();

    if let Err(error) = display.render(&ui_state) {
        log::error!("Rendering screen failed: {:#}", error);
        return;
    }

    let mut wifi_driver = match connect(
        peripherals.modem,
        system_event_loop,
        wifi_ssid,
        wifi_password,
        nonvolatile_storage,
    ) {
        Ok(driver) => driver,
        Err(error) => {
            log::error!("{}", error);
            return;
        }
    };

    // attempt clock synchronization
    let _clock = match synchronize() {
        Ok(clock) => clock,
        Err(error) => {
            log::error!("{}", error);
            return;
        }
    };

    // obtain a Spotify access token using the saved refresh token
    let token_response = match refresh(&spotify_credentials) {
        Ok(response) => {
            log::info!("Spotify access token obtained");
            response
        }
        Err(error) => {
            log::error!("{}", error);
            return;
        }
    };

    let token_state = spotify::auth::TokenState::new(&mut spotify_credentials, token_response);
    let mut spotify_client = spotify::client::Client::new(spotify_credentials, token_state);

    // attempt a GET request
    let body = match http::get("https://httpbin.org/json") {
        Ok(response) => response,
        Err(error) => {
            log::error!("{:#}", error);
            return;
        }
    };

    let _parsed_json = match serde_json::from_slice::<serde_json::Value>(&body) {
        Ok(json) => {
            log::info!("{}", json);
            json
        }
        Err(error) => {
            log::error!("{}", error);
            return;
        }
    };

    // keep the Wi-Fi driver alive and attempt recovery after disconnection
    let mut reconnect_state = wifi::ReconnectState::new(true);
    loop {
        if let Err(error) = maintain_connection(&mut wifi_driver, &mut reconnect_state) {
            log::error!("{:#}", error);
            return;
        }

        if wifi_driver.is_up().unwrap_or(false) {
            if let Err(error) = spotify_client.refresh_if_needed() {
                log::error!("Spotify token renewal failed: {:#}", error);
                return;
            }
        }

        std::thread::sleep(std::time::Duration::from_secs(1));
    }
}
