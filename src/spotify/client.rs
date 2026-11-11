use anyhow::{Context, anyhow};
use chrono::SecondsFormat;
use rspotify::AuthCodePkceSpotify;
use rspotify::prelude::OAuthClient;
use rspotify_model::{Id, Page, SavedTrack, SimplifiedAlbum, SimplifiedArtist};

#[derive(Debug, Clone)]
pub struct Artist {
    pub spotify_id: String,
    pub name: String,
}

#[derive(Debug, Clone)]
pub struct Album {
    pub spotify_id: String,
    pub title: String,
    pub album_type: String,
    pub release_date: String,
    pub release_date_precision: String,
    //pub total_tracks: Option<u32>,
    pub cover_url: Option<String>,
    pub artists: Vec<Artist>, // album_artist table
} // wft am i doing...

#[derive(Debug, Clone)]
pub struct Track {
    pub spotify_id: String,
    pub title: String,
    pub duration_ms: i64,
    pub explicit: bool,
    pub isrc: Option<String>,
    pub added_at: String,
    pub album: Album,         // albums table
    pub artists: Vec<Artist>, // track_artist table
}

impl TryFrom<SimplifiedArtist> for Artist {
    type Error = anyhow::Error;

    fn try_from(a: SimplifiedArtist) -> Result<Self, Self::Error> {
        let spotify_id = match a.id {
            Some(artist_id) => artist_id.id().to_string(),
            None => return Err(anyhow!("Missing artist ID: {}", a.name)),
        };
        let name = a.name;
        let artist = Artist { spotify_id, name };

        Ok(artist)
    }
}

impl TryFrom<SimplifiedAlbum> for Album {
    type Error = anyhow::Error;

    fn try_from(a: SimplifiedAlbum) -> Result<Self, Self::Error> {
        let spotify_id = match a.id {
            Some(album_id) => album_id.id().to_string(),
            None => return Err(anyhow!("Missing album ID")),
        };
        let title = a.name;
        let album_type = match a.album_type {
            Some(album_type) => album_type,
            None => return Err(anyhow!("Missing album type {}:", &title)),
        };
        let release_date = match a.release_date {
            Some(date) => date,
            None => return Err(anyhow!("Missing release date")),
        };
        let release_date_precision = match a.release_date_precision {
            Some(date) => date,
            None => return Err(anyhow!("Missing release date precision")),
        };
        let cover_url: Option<String> = a.images.first().map(|img| img.url.clone());
        let artists: Vec<Artist> = a
            .artists
            .into_iter()
            .map(Artist::try_from)
            .collect::<Result<Vec<_>, _>>()?;

        Ok(Album {
            spotify_id,
            title,
            album_type,
            release_date,
            release_date_precision,
            cover_url,
            artists,
        })
    }
}

impl TryFrom<SavedTrack> for Track {
    type Error = anyhow::Error;

    fn try_from(s: SavedTrack) -> Result<Self, Self::Error> {
        let added_at = s.added_at.to_rfc3339_opts(SecondsFormat::Secs, true);
        let track = s.track;

        let spotify_id = match track.id {
            Some(track_id) => track_id.id().to_string(),
            None => return Err(anyhow!("Missing track ID")),
        };
        let title = track.name;
        let duration_ms = track.duration.num_milliseconds();
        let explicit = track.explicit;
        let isrc = track.external_ids.get("isrc").cloned();
        let album: Album = Album::try_from(track.album)?;
        let artists: Vec<Artist> = track
            .artists
            .into_iter()
            .map(Artist::try_from)
            .collect::<Result<Vec<_>, _>>()?;

        Ok(Track {
            spotify_id,
            title,
            duration_ms,
            explicit,
            isrc,
            added_at,
            album,
            artists,
        })
    }
}

// -----------------------
// FUNCTION TO WORK IN APP
// -----------------------

pub async fn fetch_liked_songs(client: &AuthCodePkceSpotify) -> anyhow::Result<Vec<Track>> {
    // TODO:
    // NORMAL ERROR HANDLING

    let mut track_list: Vec<Track> = Vec::new();
    let mut offset: u32 = 0;

    while let Ok(page) = fetch_page(client, offset).await {
        //  Extracting and saving tracks from current page
        let items = page.items;

        for saved_track in items {
            let converted_track = Track::try_from(saved_track)?;

            track_list.push(converted_track);
        }

        // Break if next track does not exist
        if page.next == None {
            break;
        }

        // I mean, while, you have to change step :3
        offset += 50;
    }

    Ok(track_list)
}

// ----------------
// HELPER FUNCTIONS
// ----------------

// TODO
// Future cashing. Aka evolution for fetch_page.
// fn get_or_fetch(key, ttl, closure) -> Page<SavedTrack> {
//
//     unimplemented!()
// }

async fn fetch_page(client: &AuthCodePkceSpotify, offset: u32) -> anyhow::Result<Page<SavedTrack>> {
    Ok(client
        .current_user_saved_tracks_manual(None, Some(50), Some(offset))
        .await
        .with_context(|| format!("fetching liked song in offset {offset}"))?)
}
