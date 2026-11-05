use rspotify::AuthCodePkceSpotify;
use sqlx::SqlitePool;

use crate::db::{
    add_album_artist, add_track_artist, deactivate_all_tracks, upsert_album, upsert_artist,
    upsert_track,
};
use crate::spotify::client::fetch_liked_songs;

pub async fn import_spotify_to_database(
    pool: &SqlitePool,
    client: &AuthCodePkceSpotify,
) -> anyhow::Result<()> {
    let tracks = fetch_liked_songs(client).await?;

    let mut tx = pool.begin().await?;
    let _ = deactivate_all_tracks(&mut tx).await;

    for item in tracks.into_iter() {
        let album_id = upsert_album(&mut tx, &item.album).await?;
        let track_id = upsert_track(&mut tx, album_id, &item).await?;

        for (i, artist) in item.artists.iter().enumerate() {
            let artist_id = upsert_artist(&mut tx, artist).await?;
            add_track_artist(&mut tx, track_id, artist_id, i as i64).await?;
        }

        for (i, album_artist) in item.album.artists.iter().enumerate() {
            let artist_id = upsert_artist(&mut tx, album_artist).await?;
            add_album_artist(&mut tx, album_id, artist_id, i as i64).await?;
        }
    }
    // 1 generaly, recieve track, take album and artist from there.
    //
    // iterate by each track -
    //
    //      put artist and album in tables
    //
    //      put  traks
    //
    //      Link all staff
    //
    //      repeat
    //
    // Do error handling(comletely optional)
    //
    // Happy end <3

    tx.commit().await?;

    Ok(())
}
