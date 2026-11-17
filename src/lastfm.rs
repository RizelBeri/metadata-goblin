use crate::db;
use crate::db::{EnrichmentStatus, EnrichmentTrack};
use anyhow::{Context};
use chrono::Utc;
use reqwest::Client;
use serde::Deserialize;
use serde_json::Value;
use sqlx::SqlitePool;
use indicatif::ProgressBar;
use std::time::Duration;
#[derive(Deserialize, Debug)]
struct LastFmErrorResponse {
    error: u32,
    message: String,
}

impl std::fmt::Display for LastFmErrorResponse {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "Last.fm API error {}: {}", self.error, self.message)
    }
}

impl std::error::Error for LastFmErrorResponse {}
const ERROR_LIMIT: i32 = 5;
const JUNK: &[&str] = &["seen live", "favorites", "favourite", "albums i own"];

#[derive(Clone, Copy, PartialEq)]
pub enum Level {
    Track,
    Album,
    Artist,
    Nothing,
}

impl Level {
    pub fn value(self) -> &'static str {
        match self {
            Level::Track => "track",
            Level::Album => "album",
            Level::Artist => "artist",
            Level::Nothing => "",
        }
    }
}

pub async fn enrich_track(
    pool: &SqlitePool,
    client: &Client,
    track: &EnrichmentTrack,
) -> anyhow::Result<(Level, Vec<(String, u64)>)> {
    let body = get_metadata(
        pool,
        client,
        "lastfm",
        "track",
        &track.artist,
        &track.track_title,
    )
    .await?;
    let tags = parse(&body)?;
    let useful: Vec<_> = tags.into_iter().filter(|(n, c)| is_useful(n, *c)).collect();
    if !useful.is_empty() {
        return Ok((Level::Track, useful));
    }

    let body = get_metadata(
        pool,
        client,
        "lastfm",
        "album",
        &track.artist,
        &track.album_title,
    )
    .await?;
    let tags = parse(&body)?;
    let useful: Vec<_> = tags.into_iter().filter(|(n, c)| is_useful(n, *c)).collect();
    if !useful.is_empty() {
        return Ok((Level::Album, useful));
    }

    let body = get_metadata(pool, client, "lastfm", "artist", &track.artist, "").await?;
    let tags = parse(&body)?;
    let useful: Vec<_> = tags.into_iter().filter(|(n, c)| is_useful(n, *c)).collect();
    if !useful.is_empty() {
        Ok((Level::Artist, useful))
    } else {
        Ok((Level::Nothing, useful))
    }
}
// ================================
// MAIN LOOP
pub async fn lastfm_main_loop() -> anyhow::Result<()> {
    let pool = db::connect().await?;

    // Building client
    let client = reqwest::Client::builder()
        .connect_timeout(Duration::from_secs(5))
        .timeout(Duration::from_secs(10))
        .build()
        .context("Failed to build request client")?;

    let tracks_for_enrichment = db::get_tracks_for_enrichment(&pool).await?;

    let pb = ProgressBar::new(tracks_for_enrichment.len() as u64);

    let (mut track_counter, mut album_counter, mut artist_counter, mut none_counter) = (0, 0, 0, 0);
    let mut error_counter = 0; // resets on every success
    for track in &tracks_for_enrichment {
        pb.inc(1);
        let (level, tags) = match enrich_track(&pool, &client, track).await {
            Ok(x) => { error_counter = 0; x },
            Err(e) => {
                if let Some(err) = e.downcast_ref::<LastFmErrorResponse>() {
                    if err.error == 10 {
                        println!("Invalid API key! \n Check .env file!");
                        return Err(e)
                    }
                    if err.error == 26 {
                        println!("Suspended API key! \n Access for your account has been suspended, please contact Last.fm");
                        return Err(e)
                    }
                    if err.error == 29 {
                        println!(" Rate limit exceeded! \n increase sleep time between requests");
                        return Err(e)
                    }
                }

                error_counter += 1;
                pb.println(format!("ERROR {} - {}: {e:#}", track.artist, track.track_title));
                // println!("ERROR {} - {}: {e:#}", track.artist, track.track_title);
                if error_counter >= ERROR_LIMIT {
                    pb.println(format!("Stopping after {} consecutive errors.", ERROR_LIMIT));
                    break
                }

                db::set_enrichment_status(
                    &pool,
                    track.track_id,
                    "lastfm",
                    EnrichmentStatus::Retry,
                    Some(&e.to_string()),
                )
                .await?;
                continue;
            }
        };
        match level {
            Level::Track => track_counter += 1,
            Level::Album => album_counter += 1,
            Level::Artist => artist_counter += 1,
            Level::Nothing => {
                none_counter += 1;
                // println!("{:?} - {:?}", track.artist, track.track_title)
                pb.println(format!("{:?} - {:?}", track.artist, track.track_title));

            }
        }

        if !tags.is_empty() {
            db::save_tag(&pool, track.track_id, level, &tags).await?;
            db::set_enrichment_status(
                &pool,
                track.track_id,
                "lastfm",
                EnrichmentStatus::Complete,
                None,
            )
            .await?;
        } else {
            db::set_enrichment_status(
                &pool,
                track.track_id,
                "lastfm",
                EnrichmentStatus::NotFound,
                None,
            )
            .await?;
        }
    }
    pb.finish();

    println!("Track level counter {}", track_counter);
    println!("Album level counter {}", album_counter);
    println!("Artist level counter {}", artist_counter);
    println!("None level counter {}", none_counter);
    Ok(())
}

// ================================
// API CALLS
async fn fetch_lastfm(
    kind: &str,
    client: &Client,
    artist: &str,
    title_or_album: &str,
) -> anyhow::Result<String> {
    let api_key = dotenvy::var("LASTFM_API_KEY").expect("Missing LASTFM_API_KEY");

    let params = match kind {
        "album" => vec![
            ("method", "album.getTopTags"),
            ("api_key", &api_key),
            ("artist", artist),
            ("album", title_or_album),
            ("autocorrect", "1"),
            ("format", "json"),
        ],
        "artist" => vec![
            ("method", "artist.getTopTags"),
            ("api_key", &api_key),
            ("artist", artist),
            ("autocorrect", "1"),
            ("format", "json"),
        ],
        _ => vec![
            ("method", "track.getTopTags"),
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

    let request = request_builder.build().map_err(|e| e.without_url())?;

    // Send  request
    let res = client
        .execute(request)
        .await
        .map_err(|e| e.without_url())
        .context("lastfm request failed or timed out")?;

    let raw_json = res.text().await.map_err(|e| e.without_url()).context("Failed to read response text")?;

    // Fail if not json
    serde_json::from_str::<serde_json::Value>(&raw_json).context("response was not JSON")?;
    if let Ok(err) = serde_json::from_str::<LastFmErrorResponse>(&raw_json) {
        if err.error == 6 {
            return Ok(raw_json); // not found: a valid answer to store
        }
        return Err(err.into());
    }

    Ok(raw_json)
}

async fn fetch_from_network(
    source: &str,
    client: &Client,
    kind: &str,
    artist: &str,
    title_or_album: &str,
) -> anyhow::Result<String> {
    match source {
        "lastfm" => {
            let body = fetch_lastfm(kind, client, artist, title_or_album).await?;
            Ok(body)
        }
        _ => anyhow::bail!("unknown source: {source}"),
    }
}

// ================================
// HELPERS

/// Returns key in format:
/// - track|artist_name|track_name
/// - album|artis_name|album_name
/// - artist|artist_name|
fn make_key(kind: &str, artist: &str, title_or_album: &str) -> String {
    format!("{}|{}|{}", kind, artist, title_or_album)
}

// saving or taking data from table
async fn get_metadata(
    pool: &SqlitePool,
    client: &Client,
    source: &str,
    kind: &str,
    artist: &str,
    title_or_album: &str,
) -> anyhow::Result<String> {
    let key = make_key(kind, artist, title_or_album);

    if let Some(data) = db::find_key(pool, source, &key).await? {
        return Ok(data);
    }

    let data = fetch_from_network(source, client, kind, artist, title_or_album).await?;
    db::save_key(pool, source, &key, &Utc::now().to_rfc3339(), &data).await?;

    tokio::time::sleep(Duration::from_millis(300)).await; // Sleep for request limit here for 0.3 sec

    Ok(data)
}

pub fn normalize_tag(name: &str) -> String {
    name.trim()
        .to_lowercase()
        .split_whitespace()
        .collect::<Vec<&str>>()
        .join(" ")
}

/// Parse raw json data and returns tags and count
fn parse(body: &str) -> anyhow::Result<Vec<(String, u64)>> {
    if let Ok(err) = serde_json::from_str::<LastFmErrorResponse>(body)
        && err.error == 6
    {
        return Ok(Vec::new());
    }

    let json: Value = serde_json::from_str(body)?;

    let tags_array = json["toptags"]["tag"]
        .as_array()
        .context("Missing or invalid 'toptags.tag' array.")?;

    let mut result = Vec::with_capacity(tags_array.len());

    for item in tags_array {
        let name = item["name"]
            .as_str()
            .context("Tag missing 'name' string")?
            .to_string();

        let count = item["count"]
            .as_u64()
            .context("Tag missing 'count' string")?;
        result.push((name, count));
    }

    Ok(result)
}

fn is_useful(name: &str, count: u64) -> bool {
    count >= 10 && !JUNK.contains(&name.to_lowercase().trim())
}
