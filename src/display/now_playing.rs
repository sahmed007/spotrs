use super::icons::{MUSIC_NOTE, NEXT_TRACK, PAUSE, PLAY, PREVIOUS_TRACK};
use super::Display;
use crate::spotify::models::{PlaybackItem, PlaybackState};

const TITLE_Y: i32 = 22;
const ARTIST_Y: i32 = 35;

impl Display<'_> {
    pub(super) fn draw_now_playing(
        &mut self,
        playback: Option<&PlaybackState>,
    ) -> anyhow::Result<()> {
        self.draw_header(playback)?;

        let Some(playback) = playback else {
            return self.draw_line("No active playback", TITLE_Y);
        };

        let Some(item) = &playback.item else {
            return self.draw_line("No track or episode", TITLE_Y);
        };

        let (title, artist) = match item {
            PlaybackItem::Track(track) => (
                track.name.as_str(),
                track
                    .artists
                    .iter()
                    .map(|artist| artist.name.as_str())
                    .collect::<Vec<_>>()
                    .join(", "),
            ),
            PlaybackItem::Episode(episode) => (episode.name.as_str(), String::from("Podcast")),
        };

        self.title_scroll.update(title);
        self.artist_scroll.update(&artist);

        self.draw_marquee(true, TITLE_Y)?;
        self.draw_marquee(false, ARTIST_Y)?;
        self.draw_controls(playback.is_playing)
    }

    fn draw_header(&mut self, playback: Option<&PlaybackState>) -> anyhow::Result<()> {
        // place the music note beside the fixed header
        self.draw_icon(1, 1, MUSIC_NOTE)?;
        self.draw_text_at("SPOTRS", 14, 0)?;

        let volume = playback
            .and_then(|state| state.device.as_ref())
            .and_then(|device| device.volume_percent)
            .map(|percent| format!("{percent}%"))
            .unwrap_or_else(|| String::from("--%"));

        self.draw_text_at(&volume, 128 - volume.len() as i32 * 6, 0)?;
        self.draw_icon(0, 14, &[&"#".repeat(128)])
    }

    fn draw_controls(&mut self, is_playing: bool) -> anyhow::Result<()> {
        // keep the skip icons on either side of the larger playback indicator
        self.draw_icon(31, 52, PREVIOUS_TRACK)?;
        self.draw_icon(91, 52, NEXT_TRACK)?;

        // show the current state, rather than the action a button would perform
        let icon = if is_playing { PLAY } else { PAUSE };

        self.draw_icon(60, 50, icon)
    }
}
