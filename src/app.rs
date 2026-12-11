mod config;
mod network;

use std::thread;
use std::time::Duration;

use anyhow::Context;
use config::Config;
use esp_idf_svc::eventloop::EspSystemEventLoop;
use esp_idf_svc::hal::peripherals::Peripherals;
use esp_idf_svc::nvs::EspDefaultNvsPartition;
use network::Network;

use crate::display::Display;
use crate::input::{ButtonEvent, Inputs};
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

    let mut inputs = Inputs::new(pins.gpio25, pins.gpio26, pins.gpio27, pins.gpio33)
        .context("Button initialization failed")?;
    let mut volume = VolumeInput::new(peripherals.adc1, pins.gpio34)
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

    let mut ui_state = UiState::new();

    display
        .render(&ui_state)
        .context("Rendering the initial screen failed")?;

    let mut network = Network::connect(
        peripherals.modem,
        system_event_loop,
        nonvolatile_storage,
        config,
    )?;

    loop {
        handle_inputs(&mut inputs, &mut ui_state);
        if let Some(command) = volume.poll()? {
            log::info!("Mock command: {:?}", command);
        }
        // show navigation changes before starting any network requests
        display.render(&ui_state)?;
        network.update(&mut ui_state)?;
        update_status_led(&mut status_led, &ui_state)?;
        // animate text locally between spotify requests
        display.render(&ui_state)?;
        // sleep for a full freertos tick so the idle task can service the watchdog
        thread::sleep(Duration::from_millis(10));
    }
}

fn handle_inputs(inputs: &mut Inputs<'_>, state: &mut UiState) {
    for event in inputs.poll().into_iter().flatten() {
        if let ButtonEvent::Pressed(button) = event {
            if let Some(command) = state.handle_button(button) {
                log::info!("Mock command: {:?}", command);
            }
        }
    }
}

fn update_status_led(led: &mut StatusLed<'_>, state: &UiState) -> anyhow::Result<()> {
    let status = if !state.connected {
        LedStatus::Disconnected
    } else if state.error_message.is_some() {
        LedStatus::Error
    } else {
        LedStatus::Connected
    };
    led.update(status).context("Updating status LED failed")
}
