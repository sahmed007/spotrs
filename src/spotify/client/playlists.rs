use esp_idf_svc::http::Method;

use super::{Client, HTTP_NO_CONTENT, HTTP_OK};
use crate::spotify::models::{Playlist, PlaylistsResponse};

impl Client {
    pub(crate) fn play_playlist(&mut self, playlist_uri: &str) -> anyhow::Result<()> {
        let payload = serde_json::json!({
            "context_uri": playlist_uri
        });

        let body = serde_json::to_vec(&payload)?;

        let response = self.request(
            Method::Put,
            "https://api.spotify.com/v1/me/player/play",
            Some(&body),
        )?;

        if response.status != HTTP_NO_CONTENT {
            anyhow::bail!(
                "Spotify play-playlist request failed (HTTP {})",
                response.status
            );
        }

        Ok(())
    }

    pub(crate) fn get_playlists(&mut self) -> anyhow::Result<Vec<Playlist>> {
        const MAX_PLAYLISTS: usize = 100;
        let mut playlists: Vec<Playlist> = Vec::new();
        let mut next_url = Some(String::from("https://api.spotify.com/v1/me/playlists"));

        while let Some(url) = next_url {
            let response = self.request(Method::Get, &url, None)?;

            if response.status != HTTP_OK {
                anyhow::bail!(
                    "Spotify playlists request failed (HTTP {})",
                    response.status
                );
            }

            let page = serde_json::from_slice::<PlaylistsResponse>(&response.body)?;
            let remaining = MAX_PLAYLISTS - playlists.len();
            playlists.extend(page.items.into_iter().take(remaining));

            if playlists.len() == MAX_PLAYLISTS {
                break;
            }

            next_url = page.next;
        }

        Ok(playlists)
    }
}
