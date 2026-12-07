use esp_idf_svc::nvs::EspDefaultNvsPartition;
use esp_idf_svc::wifi::{BlockingWifi, ClientConfiguration, Configuration, EspWifi};
use esp_idf_svc::{
    eventloop::{EspEventLoop, System},
    hal::modem::Modem,
};
use std::thread;
use std::time::{Duration, Instant};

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

    // wait for DHCP using the wrapper's bounded network-readiness wait
    wifi_driver.wait_netif_up()?;
    log::info!("Connected");
    let esp_ip_address = wifi_driver.wifi().sta_netif().get_ip_info()?;
    log::info!("ESP IP Address: {}", esp_ip_address.ip);

    Ok(wifi_driver)
}

pub(crate) fn maintain_connection(driver: &mut BlockingWifi<EspWifi<'_>>) -> anyhow::Result<()> {
    const CONNECTION_ATTEMPT_LIMIT: u8 = 5;
    let mut connection_retry_counter = 0;
    let mut retry_delay = Duration::from_secs(2);
    let max_retry_delay = Duration::from_secs(30);
    let mut next_retry_at = Instant::now();
    let mut was_connected = driver.is_connected()?;

    loop {
        thread::sleep(Duration::from_secs(1));

        let is_connected = driver.is_connected()?;
        if is_connected != was_connected {
            if is_connected {
                log::info!("Wi-Fi is connected");
            } else {
                log::info!("Wi-Fi is disconnected");
            }
            was_connected = is_connected;
        }

        if is_connected {
            connection_retry_counter = 0;
            retry_delay = Duration::from_secs(2);
            next_retry_at = Instant::now();
        }

        if !is_connected && Instant::now() >= next_retry_at {
            if connection_retry_counter >= CONNECTION_ATTEMPT_LIMIT {
                anyhow::bail!(
                    "Wi-Fi reconnection failed after {} attempts",
                    CONNECTION_ATTEMPT_LIMIT
                );
            }

            connection_retry_counter += 1;
            if let Err(error) = driver.connect() {
                log::error!("Wi-Fi reconnection request failed: {}", error);
            }

            next_retry_at = Instant::now() + retry_delay;
            retry_delay = (retry_delay * 2).min(max_retry_delay);
        }
    }
}
