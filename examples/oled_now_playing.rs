// offline main screen demo: cargo run --example oled_now_playing
use std::thread;
use std::time::{Duration, Instant};

#[path = "../src/display.rs"]
mod display;
#[path = "../src/spotify/models.rs"]
pub(crate) mod models;
mod spotify {
    pub(crate) use crate::models;
}
#[path = "../src/state.rs"]
mod state;

use esp_idf_svc::hal::peripherals::Peripherals;

fn main() {
    esp_idf_svc::sys::link_patches();
    esp_idf_svc::log::EspLogger::initialize_default();
    if let Err(error) = run() {
        log::error!("Now Playing demo failed: {:#}", error);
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
    state.connected = true;

    loop {
        for (title, artist, playing, volume, seconds) in [
            ("Night Drive", "SpotRS Demo", true, 65, 6),
            ("Night Drive", "SpotRS Demo", false, 65, 4),
            (
                "A very long track title scrolling across the screen",
                "An artist name that also needs room to scroll",
                true,
                85,
                25,
            ),
        ] {
            state.update_playback(Some(models::PlaybackState {
                device: Some(models::Device {
                    id: None,
                    name: "Demo speaker".to_owned(),
                    is_active: true,
                    is_restricted: false,
                    supports_volume: true,
                    volume_percent: Some(volume),
                }),
                is_playing: playing,
                item: Some(models::PlaybackItem::Track(models::Track {
                    name: title.to_owned(),
                    artists: vec![models::Artist {
                        name: artist.to_owned(),
                    }],
                    duration_ms: 180_000,
                })),
                progress_ms: None,
                shuffle_state: false,
                repeat_state: models::RepeatMode::Off,
            }));
            show(&mut display, &state, seconds)?;
        }

        state.update_playback(None);
        show(&mut display, &state, 3)?;
    }
}

fn show(
    display: &mut display::Display<'_>,
    state: &state::UiState,
    seconds: u64,
) -> anyhow::Result<()> {
    let started = Instant::now();
    while started.elapsed() < Duration::from_secs(seconds) {
        display.render(state)?;
        thread::sleep(Duration::from_millis(50));
    }
    Ok(())
}
