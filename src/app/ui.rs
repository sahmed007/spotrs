use std::sync::mpsc::{Receiver, SyncSender, TrySendError};
use std::thread::{self, JoinHandle};
use std::time::Duration;

use anyhow::Context;

use super::network::NetworkEvent;
use crate::display::Display;
use crate::input::{ButtonEvent, Command, Inputs};
use crate::state::{Screen, UiState};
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
        network_worker: JoinHandle<anyhow::Result<()>>,
    ) -> anyhow::Result<()> {
        let mut network_worker = Some(network_worker);

        loop {
            for event in event_rx.try_iter() {
                if !self.state.network_stopped {
                    apply_network_event(&mut self.state, event);
                }
            }

            // only join a finished worker so networking cannot block the ui
            if network_worker
                .as_ref()
                .is_some_and(|worker| worker.is_finished())
            {
                if let Some(worker) = network_worker.take() {
                    match worker.join() {
                        Ok(Ok(())) => log::error!("Network worker stopped unexpectedly"),
                        Ok(Err(error)) => log::error!("Network worker failed: {:#}", error),
                        Err(_) => log::error!("Network worker panicked"),
                    }
                }

                self.state.network_stopped = true;
                self.state.connected = false;
                self.state.update_playback(None);
                self.state.error_message = Some("Network stopped".to_owned());
                self.state.screen = Screen::Settings;
                self.pending_volume = None;
            }

            handle_inputs(&mut self.inputs, &mut self.state, &command_tx);
            if let Some(Command::SetVolume(percent)) = self.volume.poll()? {
                if !self.state.network_stopped {
                    self.pending_volume = Some(percent);
                }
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
        NetworkEvent::Playlists(playlists) => {
            state.update_playlists(playlists);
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
                if !state.network_stopped {
                    send_command(sender, command);
                }
            }
        }
    }
}

fn update_status_led(led: &mut StatusLed<'_>, state: &UiState) -> anyhow::Result<()> {
    let status = if state.network_stopped {
        LedStatus::Error
    } else if !state.connected {
        LedStatus::Disconnected
    } else if state.error_message.is_some() {
        LedStatus::Error
    } else {
        LedStatus::Connected
    };
    led.update(status).context("Updating status LED failed")
}
