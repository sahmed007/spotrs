use super::{icons, Display};
use crate::spotify::models::RepeatMode;
use crate::state::UiState;

impl Display<'_> {
    pub(super) fn draw_settings(&mut self, state: &UiState) -> anyhow::Result<()> {
        self.draw_screen_header("SETTINGS", icons::SETTINGS, None)?;

        // disconnection takes priority over request errors
        if !state.connected {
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

        let shuffle = playback.shuffle_state;
        if shuffle {
            self.draw_line("Shuffle: On", 16)?;
        } else {
            self.draw_line("Shuffle: Off", 16)?;
        }

        match &playback.repeat_state {
            RepeatMode::Off => self.draw_line("Repeat: Off", 32),
            RepeatMode::Context => self.draw_line("Repeat: Playlist", 32),
            RepeatMode::Track => self.draw_line("Repeat: Track", 32),
        }?;

        Ok(())
    }
}
