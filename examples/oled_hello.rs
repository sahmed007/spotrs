// standalone SH1106 SPI display test
// run with: cargo build --example oled_hello
use std::thread;
use std::time::Duration;

use embedded_graphics::mono_font::ascii::FONT_6X10;
use embedded_graphics::mono_font::MonoTextStyle;
use embedded_graphics::pixelcolor::BinaryColor;
use embedded_graphics::prelude::*;
use embedded_graphics::text::{Baseline, Text};
use esp_idf_svc::hal::gpio::{AnyInputPin, AnyOutputPin, PinDriver};
use esp_idf_svc::hal::peripherals::Peripherals;
use esp_idf_svc::hal::spi::config::DriverConfig;
use esp_idf_svc::hal::spi::{SpiConfig, SpiDeviceDriver};
use esp_idf_svc::hal::units::*;
use sh1106::mode::GraphicsMode;
use sh1106::Builder;

fn main() {
    esp_idf_svc::sys::link_patches();
    esp_idf_svc::log::EspLogger::initialize_default();

    if let Err(error) = display_test() {
        log::error!("OLED test failed: {:#}", error);
    }
}

fn display_test() -> anyhow::Result<()> {
    let peripherals = Peripherals::take()?;

    // OLED: CLK=18, MOSI=23, RES=16, DC=17, CS=19, VCC=3.3V, GND=GND
    // SH1106 manages CS as a GPIO; the SPI driver has no hardware CS or MISO
    let spi = SpiDeviceDriver::new_single(
        peripherals.spi2,
        peripherals.pins.gpio18,
        peripherals.pins.gpio23,
        None::<AnyInputPin<'_>>,
        None::<AnyOutputPin<'_>>,
        &DriverConfig::default(),
        &SpiConfig::new().baudrate(1.MHz().into()),
    )?;

    let mut dc = PinDriver::output(peripherals.pins.gpio17)?;
    let mut cs = PinDriver::output(peripherals.pins.gpio19)?;
    let mut reset = PinDriver::output(peripherals.pins.gpio16)?;
    cs.set_high()?;
    dc.set_low()?;

    // RES is active-low. Allow power to settle, then pulse reset
    reset.set_high()?;
    thread::sleep(Duration::from_millis(100));
    reset.set_low()?;
    thread::sleep(Duration::from_millis(20));
    reset.set_high()?;
    thread::sleep(Duration::from_millis(100));

    let mut display: GraphicsMode<_> = Builder::new().connect_spi(spi, dc, cs).into();
    display
        .init()
        .map_err(|error| anyhow::anyhow!("SH1106 initialization: {:?}", error))?;
    display.clear();

    let style = MonoTextStyle::new(&FONT_6X10, BinaryColor::On);
    Text::with_baseline("Hello, world!", Point::new(0, 0), style, Baseline::Top)
        .draw(&mut display)
        .map_err(|error| anyhow::anyhow!("Drawing text: {:?}", error))?;
    Text::with_baseline("SpotRS / SH1106", Point::new(0, 16), style, Baseline::Top)
        .draw(&mut display)
        .map_err(|error| anyhow::anyhow!("Drawing text: {:?}", error))?;

    display
        .flush()
        .map_err(|error| anyhow::anyhow!("SH1106 flush: {:?}", error))?;
    log::info!("SH1106 Hello world sent over SPI; check the display");
    // SPI has no acknowledgement: a successful write does not prove the
    // display received it. Keep the driver and reset pin alive for inspection
    loop {
        thread::sleep(Duration::from_secs(1));
    }
}
