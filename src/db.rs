use crate::lastfm::normalize_tag;
use crate::spotify::client::{Album, Artist, Track};
use anyhow::{Context, bail};
use sqlx::{
    Error, SqliteConnection, SqlitePool, query, query_as, query_scalar,
    sqlite::SqliteConnectOptions,
};
use std::collections::{HashMap, HashSet};
use std::str::FromStr;
use tracing::info;
// use dioxus::html::completions::CompleteWithBraces::map;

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

    info!("Migration successful");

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
            active=1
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

fn map_tag_error(e: sqlx::Error) -> anyhow::Error {
    match &e {
        sqlx::Error::Database(db_err) if db_err.is_unique_violation() => {
            anyhow::anyhow!("A tag with this name already exists")
        }
        _ => e.into(),
    }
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
    pub isrc: Option<String>,
}

pub async fn get_tracks_for_enrichment(
    pool: &SqlitePool,
    source: &str,
) -> Result<Vec<EnrichmentTrack>, Error> {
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
        LEFT JOIN enrichment_status es ON es.track_id = t.id AND es.source = ?
        WHERE ta.position = 0
            AND (es.track_id IS NULL OR es.status = 'retry')
        AND t.active = 1"#,
    )
    .bind(source)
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

// adding key and raw JSON to raw_metadata table if there are no data for this track
pub async fn save_key(
    pool: &SqlitePool,
    source: &str,
    key: &str,
    fetched_at: &str,
    data: &str,
) -> anyhow::Result<()> {
    sqlx::query!(
        r#"INSERT INTO raw_metadata (source, cache_key, fetched_at,data)
        VALUES (?, ?, ?, ?)
        ON CONFLICT(source, cache_key) DO UPDATE SET
            data = excluded.data,
            fetched_at = excluded.fetched_at"#,
        source,
        key,
        fetched_at,
        data
    )
    .execute(pool)
    .await?;

    Ok(())
}

pub async fn save_tag(
    pool: &SqlitePool,
    track_id: i64,
    level: &str,
    source: &str,
    tags: &[(String, String, f64)],
) -> anyhow::Result<()> {
    let mut tx = pool.begin().await?;

    for (name, normalized, score) in tags {
        // Statement 1
        sqlx::query(
            r#"INSERT INTO tags (name, normalized_name) VALUES (?, ?)
            ON CONFLICT(normalized_name) DO NOTHING"#,
        )
        .bind(name)
        .bind(normalized)
        .execute(&mut *tx)
        .await?;

        // Statement 2
        let tag_id = sqlx::query_scalar::<_, i64>("SELECT id FROM tags WHERE normalized_name = ?")
            .bind(normalized)
            .fetch_one(&mut *tx)
            .await?;

        // Statement 3
        sqlx::query(
            "INSERT INTO track_tags (track_id, tag_id, source, source_level, score)
                            VALUES (?, ?, ?, ?, ?)
                            ON CONFLICT(track_id, tag_id, source, source_level)
                            DO UPDATE SET score = excluded.score",
        )
        .bind(track_id)
        .bind(tag_id)
        .bind(source)
        .bind(level)
        .bind(score)
        .execute(&mut *tx)
        .await?;
    }
    tx.commit().await?;

    Ok(())
}

pub enum EnrichmentStatus {
    Complete,
    NotFound,
    Retry,
}

impl EnrichmentStatus {
    fn status(self) -> &'static str {
        match self {
            EnrichmentStatus::Complete => "complete",
            EnrichmentStatus::NotFound => "not_found",
            EnrichmentStatus::Retry => "retry",
        }
    }
}

// sets enrichment status
// Note: 'failed' is never sent from Rust. The CASE below promotes
// 'retry' to 'failed' once attempts reach MAX_ATTEMPT.
pub async fn set_enrichment_status(
    pool: &SqlitePool,
    track_id: i64,
    source: &str,
    status: EnrichmentStatus,
    error_message: Option<&str>,
) -> anyhow::Result<()> {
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

// -----------------
// MAIN QUERIES
// -----------------

#[derive(Default)]
pub struct Aliases {
    pub map: HashMap<i64, i64>,
}

impl Aliases {
    fn canonical(&self, id: i64) -> i64 {
        self.map.get(&id).copied().unwrap_or(id)
    }
}
#[derive(Debug, Clone, PartialEq, sqlx::FromRow)]
struct TagRow {
    track_id: i64,
    tag_id: i64,
    name: String,
    score: Option<f64>,
    source_level: String,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Tag {
    pub tag_id: i64,
    pub name: String,
    pub score: Option<f64>,
    pub source_level: String,
}

// Store info for track to later display it via UI
#[derive(Debug, Clone, PartialEq, sqlx::FromRow)]
pub struct DisplayTrack {
    // Base info
    pub track_id: i64,
    pub track_title: String,
    pub artist: Option<String>,
    pub album_title: Option<String>,
    pub cover_url: Option<String>,

    // DETAILED INFO
    pub duration_ms: Option<u64>,
    pub explicit: bool,

    // Enrichment
    pub status: Option<String>,
    pub source: Option<String>,
    // pub tags: Option<Vec<TrackTags>>
}

pub async fn get_tracks(pool: &SqlitePool) -> anyhow::Result<Vec<DisplayTrack>> {
    Ok(sqlx::query_as::<_, DisplayTrack>(
        r#"SELECT
        t.id AS track_id,
        t.isrc AS isrc,
        t.title AS track_title,
        t.duration_ms AS duration_ms,
        t.explicit AS explicit,
        al.title AS album_title,
        al.cover_url as cover_url,
        ec.source as source,
        ec.status as status,
        GROUP_CONCAT(ar.name, ', ') AS artist
        FROM tracks t
        LEFT JOIN albums al ON t.album_id = al.id
        LEFT JOIN track_artists ta ON t.id = ta.track_id
        LEFT JOIN artists ar ON ta.artist_id = ar.id
        LEFT JOIN enrichment_status ec ON t.id = ec.track_id
        WHERE t.active = 1
        GROUP BY t.id
    "#,
    )
    .fetch_all(pool)
    .await?)
}

// returns HashMap of tag id and its tags sorted by descending score
pub async fn get_tags(
    pool: &SqlitePool,
    aliases: &Aliases,
) -> anyhow::Result<HashMap<i64, Vec<Tag>>> {
    let rows = query_as::<_, TagRow>(
        r#" SELECT
        tt.track_id AS track_id,
        tt.tag_id AS tag_id,
        t.name AS name,
        tt.source_level AS source_level,
        MAX(tt.score) AS score
        FROM track_tags tt
        JOIN tags t ON t.id = tt.tag_id
        JOIN tracks tr ON tr.id = tt.track_id
        WHERE tr.active = 1
        GROUP BY tt.track_id, tt.tag_id
        ORDER BY score DESC
        "#,
    )
    .fetch_all(pool)
    .await?;

    let mut map: HashMap<i64, Vec<Tag>> = HashMap::new();
    for row in rows {
        let cid = aliases.canonical(row.tag_id);
        let tags = map.entry(row.track_id).or_default();
        if tags.iter().any(|t| t.tag_id == cid) {
            continue;
        }
        tags.push(Tag {
            tag_id: cid,
            name: row.name,
            score: row.score,
            source_level: row.source_level,
        })
    }
    Ok(map)
}

// transform indexes from
// track 1 -> {indie, rock}
// track 2 -> {rock}
//
// to
//
// indie -> {1}
// rock -> {1, 2}
//
// made for the sake of optimization
pub fn invert_indexes(by_track: &HashMap<i64, Vec<Tag>>) -> HashMap<i64, HashSet<i64>> {
    let mut reversed: HashMap<i64, HashSet<i64>> = HashMap::new();

    for (track_id, tags) in by_track {
        for tag in tags {
            reversed.entry(tag.tag_id).or_default().insert(*track_id);
        }
    }
    reversed
}
pub async fn get_display_tags(pool: &SqlitePool) -> anyhow::Result<Option<Vec<String>>> {
    let tags = sqlx::query_scalar::<_, String>(
        r#"
        SELECT t.name FROM tags t
        JOIN track_tags tt ON t.id = tt.tag_id
        GROUP BY t.id
        ORDER BY MAX(tt.score) DESC"#,
    )
    .fetch_all(pool)
    .await?;

    if tags.is_empty() {
        Ok(None)
    } else {
        Ok(Some(tags))
    }
}

// -----------------
// CRUD for tag
// -----------------

// DELETE
pub async fn delete_tag(pool: &SqlitePool, tag_id: i64) -> anyhow::Result<()> {
    let mut tx = pool.begin().await?;
    let result = query!("DELETE FROM tags WHERE id = ?", tag_id)
        .execute(&mut *tx)
        .await?;
    if result.rows_affected() == 0 {
        bail!("No tags with id {} found", tag_id);
    }
    tx.commit().await?;

    info!(tag_id, "tag deleted");

    Ok(())
}

// CREATE(INSERT)
pub async fn create_tag(pool: &SqlitePool, name: &str) -> anyhow::Result<i64> {
    let normalized_name = normalize_tag(name);
    if normalized_name.is_empty() {
        bail!("Tag name cannot be empty")
    }

    let result = query!(
        "
        INSERT INTO tags (name, normalized_name) VAlUES (?, ?)",
        name,
        normalized_name
    )
    .execute(pool)
    .await
    .map_err(map_tag_error)?;

    info!(tag_id = result.last_insert_rowid(), name = %name, "tag created");

    Ok(result.last_insert_rowid())
}

// SUSPEND TO FUTURE IMPLEMENTATION

// Shenanigans

/// Attaches an existing tag to a track.
// pub async fn add_track_tag(pool: &SqlitePool, track_id: i64, tag_id: i64) -> anyhow::Result<()> {
//     query!(
//         "INSERT INTO track_tags (track_id, tag_id, source, source_level, score)
//         VALUES (?, ?, 'manual', 'track', NULL)
//         ON CONFLICT DO NOTHING",
//         track_id,
//         tag_id
//     )
//         .execute(pool)
//         .await
//         .map_err(map_tag_error)?;
//
//     Ok(())
// }

/// Removes a tag from a track (every source). The tag itself stays.
// async fn remove_tag_to_track(pool: &SqlitePool, track_id: i64, tag_id: i64) -> anyhow::Result<()> {
//     let result = query!(
//         "DELETE FROM track_tags WHERE track_id = ? AND tag_id = ?",
//         track_id,
//         tag_id,
//     )
//         .execute(pool)
//         .await?;
//
//     if result.rows_affected() == 0 {
//         bail!("This track does not have that tag")
//     }
//
//     Ok(())
// }

/// Get-or-create by name, then attach to the track. One transaction,
/// so a failed link can't leave an orphan tag behind.
// pub async fn add_tag_to_track(pool: &SqlitePool, track_id: i64, name: &str) -> anyhow::Result<i64> {
//     let name = name.trim();
//     let normalized = normalize_tag(name);
//     if normalized.is_empty() {
//         bail!("Tag cannot be empty");
//     }
//
//     let mut tx = pool.begin().await?;
//
//     let existing = query_scalar!(
//         "SELECT id AS id FROM tags WHERE normalized_name = ?",
//         normalized
//     )
//         .fetch_optional(&mut *tx)
//         .await?;
//
//     let tag_id
// }

// end of shenanigans

// UPDATE
pub async fn rename_tag(pool: &SqlitePool, tag_id: i64, new_name: &str) -> anyhow::Result<()> {
    let normalized_name = normalize_tag(new_name);
    if normalized_name.is_empty() {
        bail!("Tag name cannot be empty")
    }

    let result = query!(
        "
        UPDATE tags SET name = ?, normalized_name = ? WHERE id = ?",
        new_name,
        normalized_name,
        tag_id
    )
    .execute(pool)
    .await
    .map_err(map_tag_error)?;

    if result.rows_affected() == 0 {
        bail!("Tag with id {} doesn't exist", tag_id);
    }

    info!(tag_id, name = %new_name, "tag renamed");

    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn tag(id: i64) -> Tag {
        Tag {
            tag_id: id,
            name: format!("t{id}"),
            score: Some(1.0),
            source_level: "artist".into(),
        }
    }

    #[test]
    fn invert_basic() {
        let mut by_track = HashMap::new();

        by_track.insert(1, vec![tag(10), tag(20)]);
        by_track.insert(2, vec![tag(10)]);

        let idx = invert_indexes(&by_track);

        assert_eq!(idx[&10], HashSet::from([1, 2]));
        assert_eq!(idx[&20], HashSet::from([1]));
        assert!(!idx.contains_key(&30));
    }

    #[test]
    fn canonical_aliases() {
        let a = Aliases {
            map: HashMap::from([(1, 2)]),
        };

        assert_eq!(a.canonical(1), 2);
        assert_eq!(a.canonical(9), 9);
    }

    #[tokio::test]
    async fn tag_match_db() -> anyhow::Result<()> {
        let pool = connect().await?;

        let aliases = Aliases {
            map: HashMap::new(),
        };

        let by_track = get_tags(&pool, &aliases).await?;
        let idx = invert_indexes(&by_track);

        let (tag_id, tracks) = idx.iter().next().unwrap();
        println!("tag {tag_id} -> {} tracks", tracks.len());

        Ok(())
    }

    use sqlx::SqlitePool;
    use sqlx::sqlite::{SqliteConnectOptions, SqlitePoolOptions};

    // Minimal schema: same keys and ON DELETE behavior as the real tables.
    // Later you can replace this with: const SCHEMA: &str = include_str!("../sql/schema.sql");
    const SCHEMA: &str = r#"
    CREATE TABLE tracks (
        id INTEGER PRIMARY KEY,
        title TEXT NOT NULL
    );
    CREATE TABLE tags (
        id INTEGER PRIMARY KEY,
        name TEXT NOT NULL,
        normalized_name TEXT NOT NULL UNIQUE,
        category TEXT,
        created_at TEXT NOT NULL DEFAULT '',
        updated_at TEXT NOT NULL DEFAULT ''
    );
    CREATE TABLE track_tags (
        track_id INTEGER NOT NULL REFERENCES tracks(id) ON DELETE CASCADE,
        tag_id INTEGER NOT NULL REFERENCES tags(id) ON DELETE CASCADE,
        source TEXT NOT NULL,
        source_level TEXT NOT NULL,
        score REAL,
        PRIMARY KEY (track_id, tag_id, source, source_level)
    );
"#;

    async fn test_pool() -> SqlitePool {
        // max_connections(1): every new connection to ":memory:" is a separate,
        // empty database, so the pool must reuse one connection.
        // foreign_keys(true): ensures ON DELETE CASCADE is enforced in SQLite.
        let opts = SqliteConnectOptions::new()
            .in_memory(true)
            .foreign_keys(true);

        let pool = SqlitePoolOptions::new()
            .max_connections(1)
            .connect_with(opts)
            .await
            .unwrap();

        sqlx::raw_sql(SCHEMA).execute(&pool).await.unwrap();

        // One track, two tags, both tags linked to the track
        sqlx::query("INSERT INTO tracks (id, title) VALUES (1, 'Song')")
            .execute(&pool)
            .await
            .unwrap();
        sqlx::query("INSERT INTO tags (id, name, normalized_name) VALUES (10, 'Rock', 'rock'), (20, 'Pop', 'pop')")
            .execute(&pool)
            .await
            .unwrap();
        sqlx::query(
            "INSERT INTO track_tags (track_id, tag_id, source, source_level, score) VALUES
        (1, 10, 'lastfm', 'artist', 0.5),
        (1, 20, 'lastfm', 'artist', 0.4)",
        )
        .execute(&pool)
        .await
        .unwrap();

        pool
    }

    async fn count(pool: &SqlitePool, sql: &'static str) -> i64 {
        sqlx::query_scalar(sql).fetch_one(pool).await.unwrap()
    }

    #[tokio::test]
    async fn delete_tag_removes_tag_and_its_links() {
        let pool = test_pool().await;

        delete_tag(&pool, 10).await.unwrap();

        assert_eq!(
            count(&pool, "SELECT COUNT(*) FROM tags WHERE id = 10").await,
            0
        );
        // Proves the cascade is active at runtime
        assert_eq!(
            count(&pool, "SELECT COUNT(*) FROM track_tags WHERE tag_id = 10").await,
            0
        );
        // The other tag and its link are untouched
        assert_eq!(
            count(&pool, "SELECT COUNT(*) FROM tags WHERE id = 20").await,
            1
        );
        assert_eq!(
            count(&pool, "SELECT COUNT(*) FROM track_tags WHERE tag_id = 20").await,
            1
        );
    }

    #[tokio::test]
    async fn delete_tag_missing_id_returns_error() {
        let pool = test_pool().await;

        assert!(delete_tag(&pool, 999).await.is_err());
        assert_eq!(count(&pool, "SELECT COUNT(*) FROM tags").await, 2);
    }

    #[tokio::test]
    async fn dropped_transaction_rolls_back() {
        let pool = test_pool().await;

        {
            let mut tx = pool.begin().await.unwrap();
            sqlx::query("DELETE FROM tags WHERE id = 10")
                .execute(&mut *tx)
                .await
                .unwrap();
            // tx dropped here without commit
        }

        assert_eq!(
            count(&pool, "SELECT COUNT(*) FROM tags WHERE id = 10").await,
            1
        );
    }

    async fn migrated_pool() -> SqlitePool {
        // max_connections(1): each new connection to ":memory:" would be a separate empty database
        let pool = SqlitePoolOptions::new()
            .max_connections(1)
            .connect("sqlite::memory:")
            .await
            .unwrap();
        sqlx::migrate!().run(&pool).await.unwrap();
        pool
    }

    async fn normalized_of(pool: &SqlitePool, id: i64) -> String {
        sqlx::query_scalar::<_, String>("SELECT normalized_name FROM tags WHERE id = ?")
            .bind(id)
            .fetch_one(pool)
            .await
            .unwrap()
    }

    #[tokio::test]
    async fn create_tag_stores_normalized_name() {
        let pool = migrated_pool().await;
        let id = create_tag(&pool, "  Hip   Hop ").await.unwrap();
        assert_eq!(normalized_of(&pool, id).await, "hip hop");
    }

    #[tokio::test]
    async fn create_tag_duplicate_fails_with_readable_message() {
        let pool = migrated_pool().await;
        create_tag(&pool, "rock").await.unwrap();

        // "ROCK" normalizes to the same key as "rock"
        let err = create_tag(&pool, "ROCK").await.unwrap_err();
        assert!(err.to_string().contains("already exists"));
    }

    #[tokio::test]
    async fn create_tag_empty_name_fails() {
        let pool = migrated_pool().await;
        assert!(create_tag(&pool, "   ").await.is_err());
    }

    #[tokio::test]
    async fn rename_tag_updates_name_and_key() {
        let pool = migrated_pool().await;
        let id = create_tag(&pool, "rock").await.unwrap();

        rename_tag(&pool, id, "Indie Rock").await.unwrap();

        assert_eq!(normalized_of(&pool, id).await, "indie rock");
    }

    #[tokio::test]
    async fn rename_into_existing_name_fails_and_changes_nothing() {
        let pool = migrated_pool().await;
        let rock = create_tag(&pool, "rock").await.unwrap();
        create_tag(&pool, "pop").await.unwrap();

        let err = rename_tag(&pool, rock, "Pop").await.unwrap_err();

        assert!(err.to_string().contains("already exists"));
        assert_eq!(normalized_of(&pool, rock).await, "rock");
    }

    #[tokio::test]
    async fn rename_missing_id_fails() {
        let pool = migrated_pool().await;
        assert!(rename_tag(&pool, 999, "anything").await.is_err());
    }

    #[tokio::test]
    async fn rename_bumps_updated_at_via_trigger() {
        let pool = migrated_pool().await;
        let id = create_tag(&pool, "rock").await.unwrap();

        let before: String = sqlx::query_scalar("SELECT updated_at FROM tags WHERE id = ?")
            .bind(id)
            .fetch_one(&pool)
            .await
            .unwrap();

        rename_tag(&pool, id, "Rock Music").await.unwrap();

        let after: String = sqlx::query_scalar("SELECT updated_at FROM tags WHERE id = ?")
            .bind(id)
            .fetch_one(&pool)
            .await
            .unwrap();

        // the default has second precision, the trigger writes milliseconds, so they differ
        assert_ne!(before, after);
    }

    // Вставити в кінець `mod tests` у src/db.rs (перед останньою дужкою `}`)

    fn album(album_type: &str) -> Album {
        Album {
            spotify_id: "al1".into(),
            title: "Album".into(),
            album_type: album_type.into(),
            release_date: "2020".into(),
            release_date_precision: "year".into(),
            cover_url: None,
            artists: vec![],
        }
    }

    fn track(title: &str) -> Track {
        Track {
            spotify_id: "tr1".into(),
            title: title.into(),
            duration_ms: 1000,
            explicit: false,
            isrc: None,
            added_at: "2026-01-01T00:00:00Z".into(),
            album: album("album"),
            artists: vec![],
        }
    }

    #[tokio::test]
    async fn upsert_track_twice_keeps_one_row() {
        let pool = migrated_pool().await;
        let mut conn = pool.acquire().await.unwrap();
        let album_id = upsert_album(&mut conn, &album("album")).await.unwrap();

        let first = upsert_track(&mut conn, album_id, &track("Old"))
            .await
            .unwrap();
        let second = upsert_track(&mut conn, album_id, &track("New"))
            .await
            .unwrap();
        drop(conn); // пул має лише одне з'єднання

        assert_eq!(first, second);
        assert_eq!(count(&pool, "SELECT COUNT(*) FROM tracks").await, 1);
        assert_eq!(
            count(&pool, "SELECT COUNT(*) FROM tracks WHERE title = 'New'").await,
            1
        );
    }

    #[tokio::test]
    async fn third_retry_marks_track_failed() {
        let pool = migrated_pool().await;
        let mut conn = pool.acquire().await.unwrap();
        let album_id = upsert_album(&mut conn, &album("album")).await.unwrap();
        let id = upsert_track(&mut conn, album_id, &track("Song"))
            .await
            .unwrap();
        drop(conn);

        // черзі потрібен основний виконавець
        sqlx::query("INSERT INTO artists (id, spotify_id, name) VALUES (1, 'ar1', 'Artist')")
            .execute(&pool)
            .await
            .unwrap();
        sqlx::query("INSERT INTO track_artists (track_id, artist_id, position) VALUES (?, 1, 0)")
            .bind(id)
            .execute(&pool)
            .await
            .unwrap();
        assert_eq!(
            get_tracks_for_enrichment(&pool, "lastfm")
                .await
                .unwrap()
                .len(),
            1
        );

        for _ in 0..3 {
            set_enrichment_status(
                &pool,
                id,
                "lastfm",
                EnrichmentStatus::Retry,
                Some("timeout"),
            )
            .await
            .unwrap();
        }

        assert_eq!(
            count(
                &pool,
                "SELECT COUNT(*) FROM enrichment_status WHERE status = 'failed'"
            )
            .await,
            1
        );
        assert!(
            get_tracks_for_enrichment(&pool, "lastfm")
                .await
                .unwrap()
                .is_empty()
        );
    }

    #[tokio::test]
    async fn invalid_album_type_is_rejected() {
        let pool = migrated_pool().await;
        let mut conn = pool.acquire().await.unwrap();

        let result = upsert_album(&mut conn, &album("podcast")).await;
        drop(conn);

        assert!(result.is_err());
        assert_eq!(count(&pool, "SELECT COUNT(*) FROM albums").await, 0);
    }
}
