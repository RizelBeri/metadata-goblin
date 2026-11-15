use crate::spotify::import::import_spotify_to_database;

mod db;
mod lastfm;
mod musikbrainz;
mod spotify;

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    dotenvy::dotenv().ok();

    // Connecting to spotify
    // let spotify = spotify::auth::connect().await?;
    //
    let pool = db::connect().await?;
    //
    // import_spotify_to_database(&pool, &spotify).await?;
    
    lastfm::lastfm_main_loop().await?;
    Ok(())
}
