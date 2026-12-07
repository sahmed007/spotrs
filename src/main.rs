mod clock;
mod http;
mod wifi;
use esp_idf_svc::eventloop::EspSystemEventLoop;
use esp_idf_svc::hal::peripherals::Peripherals;
use esp_idf_svc::nvs::EspDefaultNvsPartition;
use std::thread;
use std::time::Duration;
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

    let _driver = match connect(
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
    if let Err(error) = http::get("https://example.com/") {
        log::error!("{:#}", error);
    }

    // keep main alive so WIFI driver isn't dropped
    loop {
        thread::sleep(Duration::from_secs(1));
    }

    // let log::info!("Hello, world!");
}
