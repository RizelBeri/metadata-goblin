mod spotify;
use rspotify::prelude::*;
use rspotify_model as model;
use rspotify_model::Country::Ukraine;
use rspotify_model::TrackId;

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    let spotify = spotify::auth::connect().await?;

    Ok(())
    // // Test 1: liked songs, one page
    // let album = spotify.current_user_saved_tracks_manual(
    //     Some(model::Market::Country(Ukraine)),
    //     Some(50),
    //     Some(0)
    // ).await.unwrap();

    // // dbg!(album);

    // // Test 2: playlist write path (the part the Feb changes hit)
    // // current_user() for the id, create a private playlist, add 2 track ids, then print every result/error
    // let user = spotify.me().await.unwrap();

    // // dbg!(user);

    // let track = TrackId::from_id("2fh3bZ8jZhMxOcfESE9nQY").unwrap();

    // let playlist = spotify.user_playlist_create(
    //     user.id,
    //     "rspotify test",
    //     Some(false),
    //     Some(false),
    //     Some("Pizdec")
    // ).await;

    // let result = spotify.playlist_add_items(playlist.unwrap().id, [PlayableId::Track(track)], Some(0)).await.unwrap();
    
}
