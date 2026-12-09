use anyhow::Context;
use esp_idf_svc::http::Method;

use super::{Client, HTTP_OK};
use crate::spotify::models::{Device, DeviceResponse};

impl Client {
    pub(crate) fn get_devices(&mut self) -> anyhow::Result<Vec<Device>> {
        let response = self.request(
            Method::Get,
            "https://api.spotify.com/v1/me/player/devices",
            None,
        )?;

        if response.status != HTTP_OK {
            anyhow::bail!("Spotify devices request failed (HTTP {})", response.status);
        }

        let device_response = serde_json::from_slice::<DeviceResponse>(&response.body)?;
        Ok(device_response.devices)
    }

    pub(crate) fn get_active_device(&mut self) -> anyhow::Result<Device> {
        let devices = self.get_devices()?;

        let device = devices
            .into_iter()
            .find(|device| device.is_active)
            .context("No active Spotify device; open Spotify and start playback")?;

        if device.is_restricted {
            anyhow::bail!("The active Spotify device does not allow playback controls");
        }

        Ok(device)
    }
}
