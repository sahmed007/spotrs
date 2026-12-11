mod filter;

use std::time::{Duration, Instant};

use anyhow::Context;
use esp_idf_svc::hal::adc::attenuation::DB_12;
use esp_idf_svc::hal::adc::oneshot::config::AdcChannelConfig;
use esp_idf_svc::hal::adc::oneshot::{AdcChannelDriver, AdcDriver};
use esp_idf_svc::hal::adc::{Resolution, ADC1, ADCCH6, ADCU1};
use esp_idf_svc::hal::gpio::Gpio34;
use filter::VolumeFilter;

use crate::input::Command;

const SAMPLE_INTERVAL: Duration = Duration::from_millis(20);
// provisional endpoints until the wired potentiometer is measured
const RAW_MIN: u16 = 0;
const RAW_MAX: u16 = 4095;

pub(crate) struct VolumeInput<'a> {
    channel: AdcChannelDriver<'a, ADCCH6<ADCU1>, AdcDriver<'a, ADCU1>>,
    filter: VolumeFilter,
    last_sample: Option<Instant>,
}

impl<'a> VolumeInput<'a> {
    pub(crate) fn new(adc: ADC1<'a>, pin: Gpio34<'a>) -> anyhow::Result<Self> {
        let driver = AdcDriver::new(adc)?;
        let config = AdcChannelConfig {
            attenuation: DB_12,
            resolution: Resolution::Resolution12Bit,
            ..Default::default()
        };
        Ok(Self {
            channel: AdcChannelDriver::new(driver, pin, &config)?,
            filter: VolumeFilter::default(),
            last_sample: None,
        })
    }

    pub(crate) fn poll(&mut self) -> anyhow::Result<Option<Command>> {
        let now = Instant::now();
        if self
            .last_sample
            .is_some_and(|last| now.duration_since(last) < SAMPLE_INTERVAL)
        {
            return Ok(None);
        }
        let raw = self
            .channel
            .read_raw()
            .context("Reading volume potentiometer failed")?;
        self.last_sample = Some(now);
        log::debug!("Volume ADC raw: {}", raw);
        let percent = filter::normalize(raw, RAW_MIN, RAW_MAX);
        Ok(self.filter.update(percent).map(Command::SetVolume))
    }
}
