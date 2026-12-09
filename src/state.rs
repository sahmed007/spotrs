use crate::spotify::models::PlaybackState;

pub(crate) enum Screen {
    NowPlaying,
    Playlists,
    Settings,
}

pub(crate) struct UiState {
    pub(crate) screen: Screen,
    pub(crate) playback: Option<PlaybackState>,
}

impl UiState {
    pub(crate) fn new() -> Self {
        Self {
            screen: Screen::NowPlaying,
            playback: None,
        }
    }

    pub(crate) fn update_playback(&mut self, playback: Option<PlaybackState>) {
        self.playback = playback;
    }
}
