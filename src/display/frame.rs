use super::playlists::ROWS_PER_PAGE;
use crate::spotify::models::{PlaybackItem, RepeatMode};
use crate::state::{Screen, Setting, UiState};

// cache only the current screen so playback polling cannot redraw other screens
#[derive(PartialEq)]
pub(super) enum Frame {
    NowPlaying {
        item: Option<PlaybackItem>,
        playing: Option<bool>,
        volume: Option<u8>,
    },
    Playlists {
        names: Vec<String>,
        selected: usize,
        page_count: usize,
    },
    Settings {
        network_stopped: bool,
        selected: Setting,
        shuffle: Option<bool>,
        repeat: Option<RepeatMode>,
        connected: bool,
        error: Option<String>,
    },
}

impl Frame {
    pub(super) fn from_state(state: &UiState) -> Self {
        match state.screen {
            Screen::NowPlaying => Self::NowPlaying {
                item: state.playback.as_ref().and_then(|p| p.item.clone()),
                playing: state.playback.as_ref().map(|p| p.is_playing),
                volume: state
                    .playback
                    .as_ref()
                    .and_then(|p| p.device.as_ref())
                    .and_then(|d| d.volume_percent),
            },
            Screen::Playlists => {
                let selected = state
                    .selected_playlist
                    .min(state.playlists.len().saturating_sub(1));
                let start = selected / ROWS_PER_PAGE * ROWS_PER_PAGE;
                Self::Playlists {
                    names: state
                        .playlists
                        .iter()
                        .skip(start)
                        .take(ROWS_PER_PAGE)
                        .map(|p| p.name.clone())
                        .collect(),
                    selected,
                    page_count: state.playlists.len().div_ceil(ROWS_PER_PAGE),
                }
            }
            Screen::Settings => Self::Settings {
                network_stopped: state.network_stopped,
                selected: state.selected_setting,
                shuffle: state.playback.as_ref().map(|p| p.shuffle_state),
                repeat: state.playback.as_ref().map(|p| p.repeat_state.clone()),
                connected: state.connected,
                error: if state.connected {
                    state.error_message.clone()
                } else {
                    None
                },
            },
        }
    }
}
