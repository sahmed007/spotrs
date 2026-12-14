use super::icons::{IDLE_MUSIC, MICROPHONE, MUSIC_NOTE, NEXT_TRACK, PAUSE, PLAY, PREVIOUS_TRACK};
use super::Display;
use crate::spotify::models::{PlaybackItem, PlaybackState};

const TITLE_Y: i32 = 22;
const ARTIST_Y: i32 = 35;

impl Display<'_> {
    pub(super) fn draw_now_playing(
        &mut self,
        playback: Option<&PlaybackState>,
    ) -> anyhow::Result<()> {
        let Some(playback) = playback else {
            self.draw_icon(56, 8, IDLE_MUSIC)?;
            self.draw_text_at("Nothing playing", 19, 32)?;
            return self.draw_text_at("Press Menu to browse", 4, 46);
        };

        self.draw_header(Some(playback))?;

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
            PlaybackItem::Episode(episode) => (
                episode.name.as_str(),
                episode
                    .show
                    .as_ref()
                    .map(|show| show.name.as_str())
                    .filter(|name| !name.trim().is_empty())
                    .unwrap_or("Podcast")
                    .to_owned(),
            ),
        };

        self.title_scroll.update(title);
        self.artist_scroll.update(&artist);

        self.draw_marquee(true, TITLE_Y)?;
        self.draw_marquee(false, ARTIST_Y)?;
        self.draw_controls(playback.is_playing)
    }

    fn draw_header(&mut self, playback: Option<&PlaybackState>) -> anyhow::Result<()> {
        match playback.and_then(|state| state.item.as_ref()) {
            Some(PlaybackItem::Track(_)) => self.draw_icon(1, 1, MUSIC_NOTE)?,
            Some(PlaybackItem::Episode(_)) => self.draw_icon(1, 1, MICROPHONE)?,
            None => {}
        }

        let volume = playback
            .and_then(|state| state.device.as_ref())
            .and_then(|device| device.volume_percent)
            .map(|percent| format!("{percent}%"))
            .unwrap_or_else(|| String::from("--%"));

        self.draw_text_at(&volume, 128 - volume.len() as i32 * 6, 0)
    }

    fn draw_controls(&mut self, is_playing: bool) -> anyhow::Result<()> {
        // align matching 9 by 9 icons with equal spacing
        self.draw_icon(29, 50, PREVIOUS_TRACK)?;
        self.draw_icon(89, 50, NEXT_TRACK)?;

        // show the current state, rather than the action a button would perform
        let icon = if is_playing { PLAY } else { PAUSE };

        self.draw_icon(59, 50, icon)
    }
}
