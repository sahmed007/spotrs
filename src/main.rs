use esp_idf_svc::hal::peripherals::Peripherals;
use esp_idf_svc::{
    eventloop::EspSystemEventLoop,
    wifi::{ClientConfiguration, Configuration, EspWifi},
};
use std::time::Duration;
use std::{thread, time};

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

    // obtain peripherals and WIFI driver
    let peripherals = Peripherals::take().unwrap();
    let system_event_loop = EspSystemEventLoop::take().unwrap();
    let mut wifi_driver = EspWifi::new(peripherals.modem, system_event_loop, None).unwrap();

    // configure WIFI driver in station mode, allowing it to join a router
    let client_configuration = ClientConfiguration {
        ssid: wifi_ssid.try_into().unwrap(),
        password: wifi_password.try_into().unwrap(),
        ..Default::default()
    };
    let wifi_configuration = Configuration::Client(client_configuration);
    wifi_driver.set_configuration(&wifi_configuration).unwrap();

    // attempt to start wifi driver and establish a connection
    wifi_driver.start().unwrap();
    wifi_driver.connect().unwrap();

    // ensure ESP device has assigned an IP address via its DHCP client
    let instant = time::Instant::now();
    let timeout = Duration::from_secs(15);

    loop {
        let has_connection = wifi_driver.is_up().unwrap();
        if has_connection {
            log::info!("Connected");
            let station_network_interface = wifi_driver.sta_netif();
            let esp_ip_address = station_network_interface.get_ip_info().unwrap();
            log::info!("ESP IP Address: {}", esp_ip_address.ip);
            break;
        };
        // timeout if router unavailable
        if instant.elapsed() > timeout {
            log::error!("Timed out waiting for network");
            break;
        }
        thread::sleep(time::Duration::from_millis(100));
    }

    // keep main alive so WIFI driver isn't dropped
    loop {
        thread::sleep(Duration::from_secs(1));
    }

    // let log::info!("Hello, world!");
}
