// offline settings screen demo: cargo run --example oled_settings
use std::thread;
use std::time::Duration;

#[path = "../src/display.rs"]
mod display;
#[path = "../src/spotify/models.rs"]
pub(crate) mod models;
mod spotify {
    pub(crate) use crate::models;
}
#[path = "../src/input.rs"]
mod input;
#[path = "../src/state.rs"]
mod state;

use esp_idf_svc::hal::peripherals::Peripherals;

fn main() {
    esp_idf_svc::sys::link_patches();
    esp_idf_svc::log::EspLogger::initialize_default();
    if let Err(error) = run() {
        log::error!("Settings demo failed: {:#}", error);
    }
}

fn run() -> anyhow::Result<()> {
    let peripherals = Peripherals::take()?;
    let pins = peripherals.pins;
    let mut display = display::Display::init(
        peripherals.spi2,
        pins.gpio18,
        pins.gpio23,
        pins.gpio16,
        pins.gpio17,
        pins.gpio19,
    )?;
    let mut state = state::UiState::new();
    state.screen = state::Screen::Settings;

    loop {
        // no playback data, first offline and then connected
        state.playback = None;
        state.error_message = None;
        state.connected = false;
        show(&mut display, &state)?;
        state.connected = true;
        show(&mut display, &state)?;

        for (shuffle, repeat) in [
            (false, models::RepeatMode::Off),
            (true, models::RepeatMode::Context),
            (true, models::RepeatMode::Track),
        ] {
            state.update_playback(Some(models::PlaybackState {
                device: None,
                is_playing: false,
                item: None,
                progress_ms: None,
                shuffle_state: shuffle,
                repeat_state: repeat,
            }));
            show(&mut display, &state)?;
        }

        state.error_message = Some("Spotify request error".to_owned());
        show(&mut display, &state)?;
        state.connected = false;
        show(&mut display, &state)?;
        state.connected = true;
        state.error_message = None;
        show(&mut display, &state)?;
    }
}

fn show(display: &mut display::Display<'_>, state: &state::UiState) -> anyhow::Result<()> {
    display.render(state)?;
    thread::sleep(Duration::from_secs(2));
    Ok(())
}
