mod config;
mod network;

use std::sync::mpsc::{sync_channel, SyncSender, TrySendError};
use std::thread;
use std::time::Duration;

use anyhow::Context;
use config::Config;
use esp_idf_svc::eventloop::EspSystemEventLoop;
use esp_idf_svc::hal::peripherals::Peripherals;
use esp_idf_svc::nvs::EspDefaultNvsPartition;
use network::{Network, NetworkEvent};

use crate::display::Display;
use crate::input::{ButtonEvent, Command, Inputs};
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

    let (command_tx, command_rx) = sync_channel::<Command>(8);
    let (event_tx, event_rx) = sync_channel::<NetworkEvent>(8);

    let worker_builder = thread::Builder::new()
        .name("spotify-network".to_owned())
        .stack_size(16 * 1024);

    let mut network_worker = Some(
        worker_builder
            .spawn(move || -> anyhow::Result<()> {
                let mut network = Network::connect(
                    peripherals.modem,
                    system_event_loop,
                    nonvolatile_storage,
                    config,
                )?;

                loop {
                    let mut latest_volume = None;
                    // bound each batch so new commands cannot indefinitely delay polling
                    for command in command_rx.try_iter().take(8) {
                        match command {
                            Command::SetVolume(percent) => latest_volume = Some(percent),
                            command => {
                                execute_command(&mut network, command, &event_tx)?;
                            }
                        }
                    }
                    if let Some(percent) = latest_volume {
                        execute_command(&mut network, Command::SetVolume(percent), &event_tx)?;
                    }
                    network.update(&event_tx)?;
                    thread::sleep(Duration::from_millis(10));
                }
            })
            .context("Starting network worker failed")?,
    );

    let mut pending_volume: Option<u8> = None;

    loop {
        for event in event_rx.try_iter() {
            apply_network_event(&mut ui_state, event);
        }

        handle_inputs(&mut inputs, &mut ui_state, &command_tx);
        if let Some(Command::SetVolume(percent)) = volume.poll()? {
            pending_volume = Some(percent);
        }

        if let Some(percent) = pending_volume {
            match command_tx.try_send(Command::SetVolume(percent)) {
                Ok(()) => {
                    pending_volume = None;
                }
                Err(TrySendError::Full(_)) => {}
                Err(TrySendError::Disconnected(_)) => {
                    pending_volume = None;
                    log::warn!("Worker unavailable");
                }
            }
        }

        // show navigation changes before starting any network requests
        display.render(&ui_state)?;
        update_status_led(&mut status_led, &ui_state)?;

        // animate text locally between spotify requests
        display.render(&ui_state)?;

        // sleep for a full freertos tick so the idle task can service the watchdog
        thread::sleep(Duration::from_millis(10));
    }
}

fn execute_command(
    network: &mut Network<'_>,
    command: Command,
    events: &SyncSender<NetworkEvent>,
) -> anyhow::Result<()> {
    if let Err(error) = network.execute(command) {
        log::warn!("Spotify command failed: {:#}", error);
        events
            .send(NetworkEvent::Error("Spotify command failed".to_owned()))
            .map_err(|_| anyhow::anyhow!("UI event receiver disconnected"))?;
    }
    Ok(())
}

fn send_command(sender: &SyncSender<Command>, command: Command) {
    match sender.try_send(command) {
        Ok(()) => {}
        Err(TrySendError::Full(_)) => {
            log::warn!("Command queue full; command not sent");
        }
        Err(TrySendError::Disconnected(_)) => {
            log::warn!("Network worker unavailable; command not sent");
        }
    }
}

fn apply_network_event(state: &mut UiState, event: NetworkEvent) {
    match event {
        NetworkEvent::Connected(connected) => {
            state.connected = connected;
        }
        NetworkEvent::Playback(playback) => {
            state.update_playback(playback);
            state.error_message = None;
        }
        NetworkEvent::Error(message) => {
            state.error_message = Some(message);
        }
    }
}

fn handle_inputs(inputs: &mut Inputs<'_>, state: &mut UiState, sender: &SyncSender<Command>) {
    for event in inputs.poll().into_iter().flatten() {
        if let ButtonEvent::Pressed(button) = event {
            if let Some(command) = state.handle_button(button) {
                send_command(sender, command);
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
