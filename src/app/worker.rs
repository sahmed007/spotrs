use std::sync::mpsc::{Receiver, SyncSender};
use std::thread::{self, JoinHandle};
use std::time::Duration;

use anyhow::Context;
use esp_idf_svc::eventloop::EspSystemEventLoop;
use esp_idf_svc::hal::modem::Modem;
use esp_idf_svc::nvs::EspDefaultNvsPartition;

use super::config::Config;
use super::network::{Network, NetworkEvent};
use crate::input::Command;

pub(super) fn spawn(
    modem: Modem<'static>,
    event_loop: EspSystemEventLoop,
    nvs: EspDefaultNvsPartition,
    config: Config,
    commands: Receiver<Command>,
    events: SyncSender<NetworkEvent>,
) -> anyhow::Result<JoinHandle<anyhow::Result<()>>> {
    thread::Builder::new()
        .name("spotify-network".to_owned())
        .stack_size(16 * 1024)
        .spawn(move || {
            let mut network = Network::connect(modem, event_loop, nvs, config)?;
            loop {
                let mut latest_volume = None;
                // bound each batch so new commands cannot indefinitely delay polling
                for command in commands.try_iter().take(8) {
                    match command {
                        Command::SetVolume(percent) => latest_volume = Some(percent),
                        command => {
                            execute_command(&mut network, command, &events)?;
                        }
                    }
                }
                if let Some(percent) = latest_volume {
                    execute_command(&mut network, Command::SetVolume(percent), &events)?;
                }
                network.update(&events)?;
                thread::sleep(Duration::from_millis(10));
            }
        })
        .context("Starting network worker failed")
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
