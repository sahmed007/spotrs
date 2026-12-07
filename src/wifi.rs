use esp_idf_svc::nvs::EspDefaultNvsPartition;
use esp_idf_svc::wifi::{BlockingWifi, ClientConfiguration, Configuration, EspWifi};
use esp_idf_svc::{
    eventloop::{EspEventLoop, System},
    hal::modem::Modem,
};

pub(crate) fn connect<'a>(
    modem: Modem<'a>,
    event_loop: EspEventLoop<System>,
    ssid: &str,
    password: &str,
    nvs: EspDefaultNvsPartition,
) -> anyhow::Result<BlockingWifi<EspWifi<'a>>> {
    let wifi = EspWifi::new(modem, event_loop.clone(), Some(nvs))?;
    let mut wifi_driver = BlockingWifi::wrap(wifi, event_loop)?;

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

    // Wait for DHCP using the wrapper's bounded network-readiness wait.
    wifi_driver.wait_netif_up()?;
    log::info!("Connected");
    let esp_ip_address = wifi_driver.wifi().sta_netif().get_ip_info()?;
    log::info!("ESP IP Address: {}", esp_ip_address.ip);

    Ok(wifi_driver)
}
