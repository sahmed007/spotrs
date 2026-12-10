use crate::spotify::models::{PlaybackState, Playlist};

#[derive(Clone, PartialEq)]
pub(crate) enum Screen {
    NowPlaying,
    Playlists,
    Settings,
}

#[derive(Clone, PartialEq)]
pub(crate) struct UiState {
    pub(crate) screen: Screen,
    pub(crate) playback: Option<PlaybackState>,
    pub(crate) playlists: Vec<Playlist>,
    pub(crate) selected_playlist: usize,
    pub(crate) connected: bool,
    pub(crate) error_message: Option<String>,
}

impl UiState {
    pub(crate) fn new() -> Self {
        Self {
            screen: Screen::NowPlaying,
            playback: None,
            playlists: Vec::new(),
            selected_playlist: 0,
            connected: false,
            error_message: None,
        }
    }

    pub(crate) fn next_screen(&mut self) {
        self.screen = match self.screen {
            Screen::NowPlaying => Screen::Playlists,
            Screen::Playlists => Screen::Settings,
            Screen::Settings => Screen::NowPlaying,
        };
    }

    pub(crate) fn update_playback(&mut self, playback: Option<PlaybackState>) {
        self.playback = playback;
    }

    pub(crate) fn select_next_playlist(&mut self) {
        if self.selected_playlist < self.playlists.len().saturating_sub(1) {
            self.selected_playlist += 1;
        }
    }

    pub(crate) fn update_playlists(&mut self, playlists: Vec<Playlist>) {
        self.playlists = playlists;
        self.selected_playlist = 0;
    }

    pub(crate) fn select_previous_playlist(&mut self) {
        if self.selected_playlist > 0 {
            self.selected_playlist -= 1;
        }
    }
}
