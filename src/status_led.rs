use std::time::Instant;

use esp_idf_svc::hal::gpio::{Gpio32, Output, PinDriver};

#[derive(Clone, Copy, PartialEq, Eq)]
pub(crate) enum LedStatus {
    Connected,
    Disconnected,
    Error,
}

pub(crate) struct StatusLed<'a> {
    pin: PinDriver<'a, Output>,
    status: LedStatus,
    changed_at: Instant,
    is_on: bool,
}

impl<'a> StatusLed<'a> {
    pub(crate) fn new(pin: Gpio32<'a>) -> anyhow::Result<Self> {
        let mut led_driver = PinDriver::output(pin)?;
        led_driver.set_low()?;

        Ok(Self {
            pin: led_driver,
            status: LedStatus::Disconnected,
            changed_at: Instant::now(),
            is_on: false,
        })
    }

    pub(crate) fn update(&mut self, status: LedStatus) -> anyhow::Result<()> {
        if status != self.status {
            self.status = status;
            self.changed_at = Instant::now();
        }

        let elapsed = self.changed_at.elapsed().as_millis();
        let should_be_on = match self.status {
            LedStatus::Connected => true,
            LedStatus::Disconnected => elapsed % 1000 < 500,
            LedStatus::Error => elapsed % 250 < 125,
        };

        if should_be_on != self.is_on {
            if should_be_on {
                self.pin.set_high()?;
            } else {
                self.pin.set_low()?;
            }
            self.is_on = should_be_on;
        }

        Ok(())
    }
}
