use std::time::{Duration, Instant};

use esp_idf_svc::eventloop::{EspEventLoop, System};
use esp_idf_svc::hal::modem::Modem;
use esp_idf_svc::nvs::EspDefaultNvsPartition;
use esp_idf_svc::wifi::{BlockingWifi, ClientConfiguration, Configuration, EspWifi};

const CONNECTION_ATTEMPT_LIMIT: u8 = 5;

pub(crate) struct ReconnectState {
    retry_count: u8,
    retry_delay: Duration,
    next_retry_at: Instant,
    was_connected: bool,
}

impl ReconnectState {
    pub(crate) fn new(is_connected: bool) -> Self {
        Self {
            retry_count: 0,
            retry_delay: Duration::from_secs(2),
            next_retry_at: Instant::now(),
            was_connected: is_connected,
        }
    }
}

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

pub(crate) fn maintain_connection(
    driver: &mut BlockingWifi<EspWifi<'_>>,
    state: &mut ReconnectState,
) -> anyhow::Result<()> {
    let max_retry_delay = Duration::from_secs(30);
    let is_connected = driver.is_connected()?;

    if is_connected != state.was_connected {
        if is_connected {
            log::info!("Wi-Fi is connected");
        } else {
            log::info!("Wi-Fi is disconnected");
        }
        state.was_connected = is_connected;
    }

    if is_connected {
        state.retry_count = 0;
        state.retry_delay = Duration::from_secs(2);
        state.next_retry_at = Instant::now();
    }

    if !is_connected && Instant::now() >= state.next_retry_at {
        if state.retry_count >= CONNECTION_ATTEMPT_LIMIT {
            anyhow::bail!(
                "Wi-Fi reconnection failed after {} attempts",
                CONNECTION_ATTEMPT_LIMIT
            );
        }

        state.retry_count += 1;
        if let Err(error) = driver.connect() {
            log::error!("Wi-Fi reconnection request failed: {}", error);
        }

        state.next_retry_at = Instant::now() + state.retry_delay;
        state.retry_delay = (state.retry_delay * 2).min(max_retry_delay);
    }

    Ok(())
}
