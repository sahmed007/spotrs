use std::sync::mpsc::{Receiver, SyncSender, TrySendError};
use std::thread;
use std::time::Duration;

use anyhow::Context;

use super::network::NetworkEvent;
use crate::display::Display;
use crate::input::{ButtonEvent, Command, Inputs};
use crate::state::UiState;
use crate::status_led::{LedStatus, StatusLed};
use crate::volume::VolumeInput;

pub(super) struct Ui<'a> {
    display: Display<'a>,
    inputs: Inputs<'a>,
    volume: VolumeInput<'a>,
    status_led: StatusLed<'a>,
    state: UiState,
    pending_volume: Option<u8>,
}

impl<'a> Ui<'a> {
    pub(super) fn new(
        display: Display<'a>,
        inputs: Inputs<'a>,
        volume: VolumeInput<'a>,
        status_led: StatusLed<'a>,
        state: UiState,
    ) -> Self {
        Self {
            display,
            inputs,
            volume,
            status_led,
            state,
            pending_volume: None,
        }
    }

    pub(super) fn run(
        mut self,
        command_tx: SyncSender<Command>,
        event_rx: Receiver<NetworkEvent>,
    ) -> anyhow::Result<()> {
        loop {
            for event in event_rx.try_iter() {
                apply_network_event(&mut self.state, event);
            }

            handle_inputs(&mut self.inputs, &mut self.state, &command_tx);
            if let Some(Command::SetVolume(percent)) = self.volume.poll()? {
                self.pending_volume = Some(percent);
            }

            if let Some(percent) = self.pending_volume {
                match command_tx.try_send(Command::SetVolume(percent)) {
                    Ok(()) => {
                        self.pending_volume = None;
                    }
                    Err(TrySendError::Full(_)) => {}
                    Err(TrySendError::Disconnected(_)) => {
                        self.pending_volume = None;
                        log::warn!("Worker unavailable");
                    }
                }
            }

            update_status_led(&mut self.status_led, &self.state)?;

            // animate text locally between spotify requests
            self.display.render(&self.state)?;

            // sleep for a full freertos tick so the idle task can service the watchdog
            thread::sleep(Duration::from_millis(10));
        }
    }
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
