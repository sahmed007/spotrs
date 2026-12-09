pub(crate) enum Screen {
    NowPlaying,
    Playlists,
    Settings,
}

pub(crate) struct UiState {
    pub(crate) screen: Screen,
}

impl UiState {
    pub(crate) fn new() -> Self {
        Self {
            screen: Screen::NowPlaying,
        }
    }
}
