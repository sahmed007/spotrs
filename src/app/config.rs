use anyhow::Context;

use crate::spotify::auth::Credentials;

pub(super) struct Config {
    pub(super) wifi_ssid: &'static str,
    pub(super) wifi_password: &'static str,
    pub(super) spotify: Credentials,
}

impl Config {
    pub(super) fn load() -> anyhow::Result<Self> {
        // load embedded credentials without exposing their contents in errors
        let mut wifi = include_str!("../../secrets/wifi.txt").lines();
        let wifi_ssid = wifi.next().context("Wi-Fi SSID line is missing")?;
        let wifi_password = wifi.next().context("Wi-Fi password line is missing")?;
        let spotify = serde_json::from_str(include_str!("../../secrets/spotify.json"))
            .map_err(|_| anyhow::anyhow!("Could not parse Spotify credentials"))?;

        Ok(Self {
            wifi_ssid,
            wifi_password,
            spotify,
        })
    }
}
