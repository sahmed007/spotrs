use crate::input::{Button, Command};
use crate::spotify::models::{PlaybackState, Playlist, RepeatMode};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Setting {
    Shuffle,
    Repeat,
}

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
    pub(crate) selected_setting: Setting,
    pub(crate) connected: bool,
    pub(crate) network_stopped: bool,
    pub(crate) error_message: Option<String>,
}

impl UiState {
    pub(crate) fn new() -> Self {
        Self {
            screen: Screen::NowPlaying,
            playback: None,
            playlists: Vec::new(),
            selected_playlist: 0,
            selected_setting: Setting::Shuffle,
            connected: false,
            network_stopped: false,
            error_message: None,
        }
    }

    pub(crate) fn handle_button(&mut self, button: Button) -> Option<Command> {
        if button == Button::Menu {
            self.next_screen();
            return None;
        }

        if self.screen == Screen::NowPlaying {
            return match button {
                Button::Previous => Some(Command::PreviousTrack),
                Button::Select => Some(Command::TogglePlayback),
                Button::Next => Some(Command::NextTrack),
                Button::Menu => None,
            };
        }

        if self.screen == Screen::Playlists {
            match button {
                Button::Previous => self.select_previous_playlist(),
                Button::Next => self.select_next_playlist(),
                Button::Select => {
                    if let Some(playlist) = self.playlists.get(self.selected_playlist) {
                        return Some(Command::PlayPlaylist(playlist.uri.clone()));
                    }
                }
                _ => {}
            };
        }

        if self.screen == Screen::Settings {
            match button {
                Button::Previous => self.selected_setting = Setting::Shuffle,
                Button::Next => self.selected_setting = Setting::Repeat,
                Button::Select => {
                    // derive commands from the latest playback snapshot
                    let playback = self.playback.as_ref()?;
                    return Some(match self.selected_setting {
                        Setting::Shuffle => Command::SetShuffle(!playback.shuffle_state),
                        Setting::Repeat => Command::SetRepeat(match playback.repeat_state {
                            RepeatMode::Off => RepeatMode::Context,
                            RepeatMode::Context => RepeatMode::Track,
                            RepeatMode::Track => RepeatMode::Off,
                        }),
                    });
                }
                Button::Menu => {}
            }
        }

        None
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
