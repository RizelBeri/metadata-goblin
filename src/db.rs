use crate::spotify::client::{Album, Artist, Track};
use anyhow::{Context, Ok};
use sqlx::{SqliteConnection, SqlitePool, sqlite::SqliteConnectOptions};
use std::str::FromStr;

///
/// Tries to connect to database.
/// If one does not exist creates one.
///
/// Returns SQLitePool structure.
pub async fn connect() -> anyhow::Result<SqlitePool> {
    dotenvy::dotenv().ok();

    let database_url =
        dotenvy::var("DATABASE_URL").unwrap_or_else(|_| "sqlite:data/goblin.db".to_string());

    dbg!(&database_url);

    // Which option will database have
    //
    // Foreigner key are ON by default
    let options = SqliteConnectOptions::from_str(&database_url)?.create_if_missing(true);
    // creating folder for DB if one does not exist
    if let Some(folder) = options.get_filename().parent() {
        std::fs::create_dir_all(folder).context("Failed to create database folder")?;
    }

    let pool = SqlitePool::connect_with(options).await?;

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
    // Do somethig about this abomination of error
    Ok(track_id)
}

// -----------------
// LINKING FUNCTIONS
// -----------------

// Adding connetion with track_artists table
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

// Adding connetion with album_artists table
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

pub async fn deactivate_all_tracks(_conn: &mut SqliteConnection) -> anyhow::Result<()> {
    sqlx::query!(
        r#"UPDATE tracks
        set active = 0
        where active = 1"#
    ).execute(_conn).await?;
    Ok(())
}
