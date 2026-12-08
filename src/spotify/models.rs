pub(crate) enum RepeatMode {
    Off,
    Context,
    Track,
}

#[derive(serde::Deserialize)]
pub(crate) struct Track {
    pub(crate) name: String,
}

#[derive(serde::Deserialize)]
pub(crate) struct PlaybackState {
    pub(crate) is_playing: bool,
    pub(crate) item: Option<Track>,
}

#[derive(serde::Deserialize)]
pub(crate) struct Device {
    pub(crate) id: Option<String>,
    pub(crate) name: String,
    pub(crate) is_active: bool,
    pub(crate) is_restricted: bool,
}

#[derive(serde::Deserialize)]
pub(crate) struct DeviceResponse {
    pub(crate) devices: Vec<Device>,
}

#[derive(serde::Deserialize)]
pub(crate) struct Playlist {
    id: String,
    name: String,
    uri: String,
}

#[derive(serde::Deserialize)]
pub(crate) struct PlaylistsResponse {
    pub(crate) items: Vec<Playlist>,
    pub(crate) next: Option<String>,
}
