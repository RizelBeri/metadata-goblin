use crate::db;
use anyhow::{Context};
use serde::Deserialize;
use std::time::Duration;
use reqwest::Client;
use sqlx::encode::IsNull::No;
use sqlx::SqlitePool;


#[derive(Deserialize, Debug)]
struct LastFmErrorResponse {
    error: u32,
    message: String,
}

pub async fn enrich_track() {}
// ================================
// MAIN LOOP
pub async fn last_fm_main_loop() -> anyhow::Result<()> {
    let pool = db::connect().await?;

    // Building client
    let client = reqwest::Client::builder()
        .connect_timeout(Duration::from_secs(5))
        .timeout(Duration::from_secs(10))
        .build()
        .context("Failed to build request client")?;

    let tracks_for_enrichment = db::get_tracks_for_enrichment(&pool).await?;

    let mut iter = tracks_for_enrichment.into_iter().enumerate();
    while let Some(track) = iter.next() {
        // let body = get_answer().await;
        // parse
        // if tags useful save; return
    }

    Ok(())
}

// ================================

// API CALL
pub async fn get_metadata(pool: &SqlitePool, client: &Client, source: &str, kind: &str, artist: &str, title_or_album: &str) ->anyhow::Result<Option<String>>{
    let key = make_key(&kind, &artist, &title_or_album);

    if let Some(data) = db::find_key(pool, source, &key).await? {
        return Ok(Some(data))
    }

    if let Some(data) = fetch_from_network(source, client, kind, artist, title_or_album).await? {

        return Ok(Some(data));
    }

    Ok(None)

    // TODO save key
    // pub async fn save_key(pool: &SqlitePool, source: &str, key: &str, data: &str) -> Result<(), Error> {
    //     sqlx::query!(
    //         r#"INSERT INTO raw_metadata (source, cache_key, data)
    //         VALUES (?, ?, ?)
    //         ON CONFLICT(source, cache_key) DO UPDATE SET
    //             data = excluded.data"#,
    //         source,
    //         key,
    //         data
    //     )
    //     .execute(pool)
    //     .await?;
    // 
    //     Ok(())
    // } In db.rs


}

async fn fetch_from_network(source: &str, client: &Client, kind: &str, artist: &str, title_or_album: &str) -> anyhow::Result<Option<String>> {

    match source {
        "last_fm" => {
            let body = fetch_lastfm(kind, client, artist, title_or_album).await?;
            Ok(body)
        }
        _ => return Ok(None)
    }
}

// ================================

async fn  fetch_lastfm(kind: &str, client: &Client, artist: &str, title_or_album: &str) -> anyhow::Result<Option<String>> {
    let api_key = dotenvy::var("LASTFM_API_KEY").expect("Missing LASTFM_API_KEY");

    let params = match kind {
        "album" => vec![
            ("method", "album.getTopTags"),
            ("api_key", &api_key),
            ("artist", artist),
            ("album",  title_or_album),
            ("autocorrect", "1"),
            ("format", "json"),
        ],
        "artist" => vec![
            ("method", " artist.getTopTags"),
            ("api_key", &api_key),
            ("artist", artist),
            ("autocorrect", "1"),
            ("format", "json"),
        ],
        _ => vec![
            ("method",  "track.getTopTags"),
            ("api_key", &api_key),
            ("artist", artist),
            ("track", title_or_album),
            ("autocorrect", "1"),
            ("format", "json"),
        ],
    };


    // Creating request body from params
    let request_builder = client
        .get("https://ws.audioscrobbler.com/2.0/")
        .query(&params);

    let request = request_builder.build()?;

    // Send  request
    let res = client
        .execute(request)
        .await
        .context("last fm request failed or timed out")?;

    let raw_json = res.text().await.context("Failed to read response text")?;

    if let Ok(err) = serde_json::from_str::<LastFmErrorResponse>(&raw_json) {
        if err.error == 6 {
            return Ok(None);
        }
        anyhow::bail!("Last.fm API Error {}: {}", err.error, err.message);
    }

    Ok(Some(raw_json))
}

// HELPERS

/// Returns key in format:
/// - track|artist_name|track_name
/// - album|artis_name|album_name
/// - artist|artist_name|
pub fn make_key(kind: &str, artist: &str, title_or_album: &str) -> String {
    format!("{}|{}|{}", kind, artist, title_or_album)
}

// #[cfg(test)]
// mod test {
//     use super::*;
//
//     #[tokio::test]
//     async fn get_artist_test() {
//         // Simple throwaway test hook
//         dotenvy::dotenv().ok();
//         match get_tags().await {
//             Ok(Some(json)) => println!("Got data: {}", json),
//             Ok(None) => println!("Track/Artist not found (handled cleanly)."),
//             Err(e) => panic!("Test failed catastrophically: {:?}", e),
//         }
//     }
// }
