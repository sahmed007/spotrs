// offline playlist screen demo: cargo build --example oled_playlists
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
        log::error!("Playlist demo failed: {:#}", error);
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
    state.screen = state::Screen::Playlists;

    loop {
        state.update_playlists(Vec::new());
        display.render(&state)?;
        thread::sleep(Duration::from_secs(2));

        state.update_playlists(
            [
                "Morning mix",
                "A playlist name that is too long for the OLED",
                "Café favourites",
                "Focus",
                "Evening music",
                "Weekend",
                "Last playlist",
            ]
            .into_iter()
            .enumerate()
            .map(|(index, name)| models::Playlist {
                id: index.to_string(),
                name: name.to_owned(),
                uri: String::new(),
            })
            .collect(),
        );

        // extra steps at both ends demonstrate that navigation stops there
        for _ in 0..state.playlists.len() + 2 {
            display.render(&state)?;
            thread::sleep(Duration::from_secs(1));
            state.select_next_playlist();
        }
        for _ in 0..state.playlists.len() + 2 {
            display.render(&state)?;
            thread::sleep(Duration::from_secs(1));
            state.select_previous_playlist();
        }
    }
}
