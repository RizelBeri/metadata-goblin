use crate::spotify::client::{Album, Artist, Track};
use anyhow::{Context, Ok};
use sqlx::{sqlite::SqliteConnectOptions, Error, SqliteConnection, SqlitePool};
use std::str::FromStr;
use crate::lastfm::{normalize_tag, Level};

const MAX_ATTEMPT: i64 = 3;


///
/// Tries to connect to database.
/// If one does not exist creates one.
///
/// Returns SQLitePool structure.
pub async fn connect() -> anyhow::Result<SqlitePool> {
    let database_url =
        dotenvy::var("DATABASE_URL").unwrap_or_else(|_| "sqlite:data/goblin.db".to_string());

    // Which option will database have
    //
    // Foreigner key are ON by default
    let options = SqliteConnectOptions::from_str(&database_url)?.create_if_missing(true);
    // creating folder for DB if one does not exist
    if let Some(folder) = options.get_filename().parent() {
        std::fs::create_dir_all(folder).context("Failed to create database folder")?;
    }

    let pool = SqlitePool::connect_with(options)
        .await
        .context("Failed to connect to database")?;

    sqlx::migrate!()
        .run(&pool)
        .await
        .context("Failed to run migrations")?;

    Ok(pool)
}

// -------------------
// QUERIES
// -------------------

// UPSERT implementation for artist table
//
// Returns artist ID,
pub async fn upsert_artist(conn: &mut SqliteConnection, artist: &Artist) -> anyhow::Result<i64> {
    let artist_id = sqlx::query_scalar!(
        r#"insert into
        artists (spotify_id, name)
        values (?, ?)
        On conflict(spotify_id) do UPDATE set
            name=excluded.name
        returning id"#,
        artist.spotify_id,
        artist.name
    )
    .fetch_one(conn)
    .await?;

    Ok(artist_id)
}

// UPSERT implementation for album
//
// Returns album id
pub async fn upsert_album(conn: &mut SqliteConnection, album: &Album) -> anyhow::Result<i64> {
    let album_id = sqlx::query_scalar!(
        r#"insert into
        albums (spotify_id, title, album_type, release_date, release_date_precision, cover_url )
        values
          (?, ?, ?, ?, ?, ?)
        On conflict (spotify_id) do UPDATE set
            title = excluded.title,
            album_type = excluded.album_type,
            release_date = excluded.release_date,
            release_date_precision = excluded.release_date_precision,
            cover_url = excluded.cover_url
        returning id"#,
        album.spotify_id,
        album.title,
        album.album_type,
        album.release_date,
        album.release_date_precision,
        album.cover_url
    )
    .fetch_one(conn)
    .await?;

    Ok(album_id)
}

// UPSERT implementation for track
//
// returns track id
pub async fn upsert_track(
    conn: &mut SqliteConnection,
    album_id: i64,
    track: &Track,
) -> anyhow::Result<i64> {
    let track_id = sqlx::query_scalar!(
        r#"insert into
        tracks (spotify_id, album_id, title, duration_ms, explicit, isrc, added_at)
        values (?, ?, ?, ?, ?, ?, ?)
        on conflict(spotify_id) do UPDATE set
            album_id=excluded.album_id,
            title=excluded.title,
            duration_ms=excluded.duration_ms,
            explicit=excluded.explicit,
            isrc=excluded.isrc,
            added_at=excluded.added_at,
            active=1,
            updated_at=CURRENT_TIMESTAMP
        returning id as "id!""#,
        track.spotify_id,
        album_id,
        track.title,
        track.duration_ms,
        track.explicit,
        track.isrc,
        track.added_at
    )
    .fetch_one(conn)
    .await?;

    // TODO:
    // Do something about this abomination of error
    Ok(track_id)
}

// -----------------
// LINKING FUNCTIONS
// -----------------

// Adding connection with track_artists table
pub async fn add_track_artist(
    conn: &mut SqliteConnection,
    track_id: i64,
    artist_id: i64,
    position: i64,
) -> anyhow::Result<()> {
    sqlx::query!(
        r#"insert into track_artists (track_id, artist_id, position)
        values (?, ?, ?)
        on conflict(track_id, artist_id) do update set position=excluded.position"#,
        track_id,
        artist_id,
        position
    )
    .execute(conn)
    .await?;
    Ok(())
}

// Adding connection with album_artists table
pub async fn add_album_artist(
    conn: &mut SqliteConnection,
    album_id: i64,
    artist_id: i64,
    position: i64,
) -> anyhow::Result<()> {
    sqlx::query!(
        r#"insert into album_artists (album_id, artist_id, position)
        values (?, ?, ?)
        on conflict(album_id, artist_id) do update set position=excluded.position"#,
        album_id,
        artist_id,
        position
    )
    .execute(conn)
    .await?;
    Ok(())
}

// -----------------
// HELPERS
// -----------------

pub async fn deactivate_all_tracks(conn: &mut SqliteConnection) -> anyhow::Result<()> {
    sqlx::query!(
        r#"UPDATE tracks
        set active = 0
        where active = 1"#
    )
    .execute(conn)
    .await?;
    Ok(())
}

// -----------------
// ENRICHMENT QUERIES
// -----------------

/// Structure different from spotify::Track
///
/// Used for enrichment
#[derive(Debug, sqlx::FromRow)]
pub struct EnrichmentTrack {
    pub track_title: String,
    pub album_title: String,
    pub artist: String,
    pub track_id: i64,
    #[allow(dead_code)]
    pub isrc: Option<String>
}

pub async fn get_tracks_for_enrichment(
    pool: &SqlitePool,
) -> Result<Vec<EnrichmentTrack>, sqlx::Error> {
    sqlx::query_as::<_, EnrichmentTrack>(
        r#"SELECT
        t.id AS track_id,
        t.isrc AS isrc,
        t.title AS track_title,
        al.title AS album_title,
        ar.name AS artist
        FROM tracks t
        JOIN albums al ON t.album_id = al.id
        JOIN track_artists ta ON t.id = ta.track_id
        JOIN artists ar ON ta.artist_id = ar.id
        LEFT JOIN enrichment_status es ON es.track_id = t.id AND es.source = 'lastfm'
        WHERE ta.position = 0
            AND (es.track_id IS NULL OR es.status IN 'retry')
        AND t.active = 1"#,
    )
    .fetch_all(pool)
    .await
}

pub async fn find_key(pool: &SqlitePool, source: &str, key: &str) -> Result<Option<String>, Error> {
    sqlx::query_scalar!(
        r#"SELECT data
        FROM raw_metadata
        WHERE source = ? AND cache_key = ?"#,
        source,
        key
    )
    .fetch_optional(pool)
    .await
}

// adding key and raw JSON to raw_metadata table if there are no data for tihis track
pub async fn save_key(pool: &SqlitePool, source: &str, key: &str, fetched_at: &str, data: &str) -> anyhow::Result<()> {
    sqlx::query!(
        r#"INSERT INTO raw_metadata (source, cache_key, fetched_at,data)
        VALUES (?, ?, ?, ?)
        ON CONFLICT(source, cache_key) DO UPDATE SET
            data = excluded.data"#,
        source,
        key,
        fetched_at,
        data
    )
        .execute(pool)
        .await?;

    Ok(())
}

pub async fn save_tag(pool: &SqlitePool, track_id: i64, level: Level, tags: &[(String, u64)]) -> anyhow::Result<()> {

    for (name, count) in tags {
        let normalized =  normalize_tag(name);
        // Statement 1
        sqlx::query(
            r#"INSERT INTO tags (name, normalized_name) VALUES (?, ?)
            ON CONFLICT(normalized_name) DO NOTHING"#)
            .bind(name).bind(&normalized).execute(pool).await?;

        // Statement 2
        let tag_id = sqlx::query_scalar::<_, i64>("SELECT id FROM tags WHERE normalized_name = ?")
            .bind(&normalized).fetch_one(pool).await?;

        let score: f64 = *count as f64 / 100.0 * factor_for(level);

        // Statement 3
        sqlx::query("INSERT INTO track_tags (track_id, tag_id, source, source_level, score)
                            VALUES (?, ?, ?, ?, ?)
                            ON CONFLICT(track_id, tag_id, source, source_level)
                            DO UPDATE SET score = excluded.score")
            .bind(track_id).bind(tag_id).bind("lastfm").bind(level.value()).bind(score).execute(pool).await?;
    }

    Ok(())
}


pub enum EnrichmentStatus {
    Complete,
    NotFound,
    Retry,
}

impl EnrichmentStatus {
    fn status(self) -> &'static str{
        match self {
            EnrichmentStatus::Complete => "complete",
            EnrichmentStatus::NotFound => "not_found",
            EnrichmentStatus::Retry =>  "retry",

        }

    }

}
// sets enrichment status
// Note: 'failed' is never sent from Rust. The CASE below promotes
// 'retry' to 'failed' once attempts reach MAX_ATTEMPT.
pub async fn set_enrichment_status(pool: &SqlitePool, track_id: i64, source: &str ,status: EnrichmentStatus, error_message: Option<&str>) -> anyhow::Result<()>{
    sqlx::query(
        "INSERT INTO enrichment_status (track_id, source, status, attempts ,error_message, last_attempt_at)
        VALUES (?, ?, ?, 1, ?, CURRENT_TIMESTAMP)
        ON CONFLICT(track_id, source)
        DO UPDATE SET
            attempts = attempts + 1,
            status = CASE
                WHEN excluded.status = 'retry' AND attempts + 1 >= ? THEN 'failed'
                ELSE excluded.status
            END,
            error_message = excluded.error_message,
            last_attempt_at=CURRENT_TIMESTAMP")
        .bind(track_id).bind(source).bind(status.status()).bind(error_message).bind(MAX_ATTEMPT)
        .execute(pool).await?;

    Ok(())
}

// ======================
// HELPERS
fn factor_for(level: Level) -> f64 {
    match level {
        Level::Track => 1.0,
        Level::Album => 0.6,
        Level::Artist => 0.2,
        Level::Nothing => 0.0
    }
}