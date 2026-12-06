use esp_idf_svc::nvs::EspDefaultNvsPartition;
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
    nvs: EspDefaultNvsPartition,
) -> anyhow::Result<EspWifi<'a>> {
    let mut wifi_driver = EspWifi::new(modem, event_loop, Some(nvs))?;

    // configure WIFI driver in station mode, allowing it to join a router
    let client_configuration = ClientConfiguration {
        ssid: ssid.try_into()?,
        password: password.try_into()?,
        ..Default::default()
    };
    let wifi_configuration = Configuration::Client(client_configuration);
    wifi_driver.set_configuration(&wifi_configuration)?;

    // attempt to start wifi driver and establish a connection
    wifi_driver.start()?;
    wifi_driver.connect()?;

    // ensure ESP device has assigned an IP address via its DHCP client
    let instant = time::Instant::now();
    let timeout = Duration::from_secs(15);

    loop {
        let has_connection = wifi_driver.is_up()?;
        if has_connection {
            log::info!("Connected");
            let station_network_interface = wifi_driver.sta_netif();
            let esp_ip_address = station_network_interface.get_ip_info()?;
            log::info!("ESP IP Address: {}", esp_ip_address.ip);
            break;
        };
        // timeout if router unavailable
        if instant.elapsed() > timeout {
            anyhow::bail!("Timed out waiting for network");
        }
        thread::sleep(time::Duration::from_millis(100));
    }

    Ok(wifi_driver)
}
