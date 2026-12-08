mod clock;
mod http;
mod spotify;
mod wifi;
use clock::synchronize;
use esp_idf_svc::eventloop::EspSystemEventLoop;
use esp_idf_svc::hal::peripherals::Peripherals;
use esp_idf_svc::nvs::EspDefaultNvsPartition;
use wifi::{connect, maintain_connection};

use crate::spotify::auth::refresh;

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
    let spotify_credentials = match serde_json::from_str::<spotify::auth::Credentials>(
        include_str!("../secrets/spotify.json"),
    ) {
        Ok(credentials) => credentials,
        Err(_) => {
            log::error!("Could not parse Spotify credentials");
            return;
        }
    };

    // obtain peripherals and attempt to use WIFI driver for connection
    let peripherals = Peripherals::take().unwrap();
    let system_event_loop = EspSystemEventLoop::take().unwrap();
    let nonvolatile_storage = EspDefaultNvsPartition::take().unwrap();

    let mut driver = match connect(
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
    let _token_response = match refresh(&spotify_credentials) {
        Ok(response) => {
            log::info!("Spotify access token obtained");
            response
        }
        Err(error) => {
            log::error!("{}", error);
            return;
        }
    };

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
    if let Err(error) = maintain_connection(&mut driver) {
        log::error!("{:#}", error);
        return;
    }
}
