use super::{icons, Display};
use crate::state::UiState;

pub(super) const ROWS_PER_PAGE: usize = 4;

impl Display<'_> {
    pub(super) fn draw_playlists(&mut self, state: &UiState) -> anyhow::Result<()> {
        if state.playlists.is_empty() {
            self.draw_screen_header("PLAYLISTS", icons::PLAYLISTS, None)?;
            self.draw_line("No playlists", 16)?;
            return Ok(());
        }

        let selected = state.selected_playlist.min(state.playlists.len() - 1);
        let page = selected / ROWS_PER_PAGE;
        let page_count = state.playlists.len().div_ceil(ROWS_PER_PAGE);
        self.draw_screen_header(
            "PLAYLISTS",
            icons::PLAYLISTS,
            Some(&format!("{}/{}", page + 1, page_count)),
        )?;

        let start = page * ROWS_PER_PAGE;
        for (row, playlist) in state
            .playlists
            .iter()
            .skip(start)
            .take(ROWS_PER_PAGE)
            .enumerate()
        {
            let marker = if start + row == selected { ">" } else { " " };
            // Include the marker before truncating so the whole row fits.
            self.draw_line(
                &format!("{} {}", marker, playlist.name),
                16 + row as i32 * 12,
            )?;
        }

        Ok(())
    }
}
