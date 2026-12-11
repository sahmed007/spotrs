#[derive(Clone, PartialEq, serde::Deserialize)]
#[serde(tag = "type", rename_all = "snake_case")]
pub(crate) enum PlaybackItem {
    Track(Track),
    Episode(Episode),
}

#[derive(Clone, Debug, PartialEq, Eq, serde::Deserialize)]
#[serde(rename_all = "snake_case")]
pub(crate) enum RepeatMode {
    Off,
    Context,
    Track,
}

#[derive(Clone, PartialEq, serde::Deserialize)]
pub(crate) struct Track {
    pub(crate) name: String,
    pub(crate) artists: Vec<Artist>,
    pub(crate) duration_ms: u64,
}

#[derive(Clone, PartialEq, serde::Deserialize)]
pub(crate) struct Episode {
    pub(crate) name: String,
    pub(crate) duration_ms: u64,
    pub(crate) show: Option<Show>,
}

#[derive(Clone, PartialEq, serde::Deserialize)]
pub(crate) struct Show {
    pub(crate) name: String,
}

#[derive(Clone, PartialEq, serde::Deserialize)]
pub(crate) struct PlaybackState {
    pub(crate) device: Option<Device>,
    pub(crate) is_playing: bool,
    pub(crate) item: Option<PlaybackItem>,
    pub(crate) progress_ms: Option<u64>,
    pub(crate) shuffle_state: bool,
    pub(crate) repeat_state: RepeatMode,
}

#[derive(Clone, PartialEq, serde::Deserialize)]
pub(crate) struct Device {
    pub(crate) id: Option<String>,
    pub(crate) name: String,
    pub(crate) is_active: bool,
    pub(crate) is_restricted: bool,
    pub(crate) supports_volume: bool,
    pub(crate) volume_percent: Option<u8>,
}

#[derive(Clone, PartialEq, serde::Deserialize)]
pub(crate) struct DeviceResponse {
    pub(crate) devices: Vec<Device>,
}

#[derive(Clone, PartialEq, serde::Deserialize)]
pub(crate) struct Playlist {
    pub(crate) id: String,
    pub(crate) name: String,
    pub(crate) uri: String,
}

#[derive(Clone, PartialEq, serde::Deserialize)]
pub(crate) struct PlaylistsResponse {
    pub(crate) items: Vec<Playlist>,
    pub(crate) next: Option<String>,
}

#[derive(Clone, PartialEq, serde::Deserialize)]
pub(crate) struct Artist {
    pub(crate) name: String,
}
