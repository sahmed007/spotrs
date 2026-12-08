#[derive(serde::Deserialize)]
pub(crate) struct Track {
    pub(crate) name: String,
}

#[derive(serde::Deserialize)]
pub(crate) struct PlaybackState {
    pub(crate) is_playing: bool,
    pub(crate) item: Option<Track>,
}
