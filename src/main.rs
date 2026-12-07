mod clock;
mod http;
mod wifi;
use esp_idf_svc::eventloop::EspSystemEventLoop;
use esp_idf_svc::hal::peripherals::Peripherals;
use esp_idf_svc::nvs::EspDefaultNvsPartition;
use std::thread;
use std::time::{Duration, Instant};
use wifi::connect;

use crate::clock::synchronize;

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
    const CONNECTION_ATTEMPT_LIMIT: u8 = 5;
    let mut connection_retry_counter = 0;
    let mut retry_delay = Duration::from_secs(2);
    let max_retry_delay = Duration::from_secs(30);
    let mut next_retry_at = Instant::now();

    loop {
        thread::sleep(Duration::from_secs(1));

        let is_connected = match driver.is_connected() {
            Ok(true) => {
                log::info!("Wifi is connected");
                connection_retry_counter = 0;
                retry_delay = Duration::from_secs(2);
                next_retry_at = Instant::now();
                true
            }
            Ok(false) => {
                log::info!("Wifi is disconnected");
                false
            }
            Err(error) => {
                log::error!("{}", error);
                return;
            }
        };

        if !is_connected && Instant::now() >= next_retry_at {
            if connection_retry_counter >= CONNECTION_ATTEMPT_LIMIT {
                log::error!(
                    "Wi-Fi reconnection failed after {} attempts",
                    CONNECTION_ATTEMPT_LIMIT
                );
                return;
            }

            connection_retry_counter += 1;
            if let Err(error) = driver.connect() {
                log::error!("Wi-Fi reconnection request failed: {}", error);
            }

            next_retry_at = Instant::now() + retry_delay;
            retry_delay = (retry_delay * 2).min(max_retry_delay);
        }
    }

    // let log::info!("Hello, world!");
}
