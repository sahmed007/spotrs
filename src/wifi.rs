use esp_idf_svc::wifi::{ClientConfiguration, Configuration, EspWifi};
use esp_idf_svc::{
    eventloop::{EspEventLoop, System},
    hal::modem::Modem,
};
use std::time::Duration;
use std::{thread, time};

pub(crate) fn connect<'a>(
    modem: Modem<'a>,
    event_loop: EspEventLoop<System>,
    ssid: &str,
    password: &str,
) -> Result<EspWifi<'a>, &'static str> {
    let mut wifi_driver = EspWifi::new(modem, event_loop, None).unwrap();

    // configure WIFI driver in station mode, allowing it to join a router
    let client_configuration = ClientConfiguration {
        ssid: ssid.try_into().unwrap(),
        password: password.try_into().unwrap(),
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
            return Err("Timed out waiting for network");
        }
        thread::sleep(time::Duration::from_millis(100));
    }

    Ok(wifi_driver)
}
