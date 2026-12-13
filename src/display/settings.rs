use super::{icons, Display};
use crate::spotify::models::RepeatMode;
use crate::state::{Setting, UiState};

impl Display<'_> {
    pub(super) fn draw_settings(&mut self, state: &UiState) -> anyhow::Result<()> {
        self.draw_screen_header("SETTINGS", icons::SETTINGS, None)?;

        // a stopped worker takes priority over ordinary disconnection
        if state.network_stopped {
            self.draw_line("Network stopped", 48)?;
        } else if !state.connected {
            self.draw_line("Wi-Fi: Offline", 48)?;
        } else if let Some(message) = state.error_message.as_deref() {
            self.draw_line(message, 48)?;
        } else {
            self.draw_line("Wi-Fi: Connected", 48)?;
        }

        let Some(playback) = state.playback.as_ref() else {
            self.draw_line("No playback state", 16)?;
            return Ok(());
        };

        let shuffle = if playback.shuffle_state { "On" } else { "Off" };
        let repeat = match playback.repeat_state {
            RepeatMode::Off => "Off",
            RepeatMode::Context => "Playlist",
            RepeatMode::Track => "Track",
        };
        let shuffle_marker = if state.selected_setting == Setting::Shuffle {
            ">"
        } else {
            " "
        };
        let repeat_marker = if state.selected_setting == Setting::Repeat {
            ">"
        } else {
            " "
        };
        self.draw_line(&format!("{} Shuffle: {}", shuffle_marker, shuffle), 16)?;
        self.draw_line(&format!("{} Repeat: {}", repeat_marker, repeat), 32)?;

        Ok(())
    }
}
