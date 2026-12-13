mod config;
mod network;
mod ui;
mod worker;

use std::sync::mpsc::sync_channel;

use anyhow::Context;
use config::Config;
use esp_idf_svc::eventloop::EspSystemEventLoop;
use esp_idf_svc::hal::peripherals::Peripherals;
use esp_idf_svc::nvs::EspDefaultNvsPartition;
use network::NetworkEvent;
use ui::Ui;

use crate::display::Display;
use crate::input::{Command, Inputs};
use crate::state::UiState;
use crate::status_led::{LedStatus, StatusLed};
use crate::volume::VolumeInput;

pub(crate) fn run() -> anyhow::Result<()> {
    let config = Config::load()?;
    let peripherals = Peripherals::take().context("Taking peripherals failed")?;
    let system_event_loop = EspSystemEventLoop::take().context("The system event loop failed")?;
    let nonvolatile_storage = EspDefaultNvsPartition::take().context("Initializing NVS failed")?;
    let pins = peripherals.pins;

    let mut status_led = StatusLed::new(pins.gpio32).context("Status LED initialization failed")?;
    status_led.update(LedStatus::Disconnected)?;

    let inputs = Inputs::new(pins.gpio25, pins.gpio26, pins.gpio27, pins.gpio33)
        .context("Button initialization failed")?;
    let volume = VolumeInput::new(peripherals.adc1, pins.gpio34)
        .context("Volume input initialization failed")?;

    // render the initial screen before connecting to the network
    let mut display = Display::init(
        peripherals.spi2,
        pins.gpio18,
        pins.gpio23,
        pins.gpio16,
        pins.gpio17,
        pins.gpio19,
    )
    .context("Display initialization failed")?;

    let ui_state = UiState::new();

    display
        .render(&ui_state)
        .context("Rendering the initial screen failed")?;

    let (command_tx, command_rx) = sync_channel::<Command>(8);
    let (event_tx, event_rx) = sync_channel::<NetworkEvent>(8);

    let network_worker = worker::spawn(
        peripherals.modem,
        system_event_loop,
        nonvolatile_storage,
        config,
        command_rx,
        event_tx,
    )?;

    Ui::new(display, inputs, volume, status_led, ui_state).run(command_tx, event_rx, network_worker)
}
