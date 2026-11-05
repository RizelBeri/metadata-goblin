use crate::spotify::import::import_spotify_to_database;

mod db;
mod spotify;

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    dotenvy::dotenv().ok();
    
    // Connecting to spotify
    let spotify = spotify::auth::connect().await?;

    let pool = db::connect().await?;

    import_spotify_to_database(&pool, &spotify).await?;
    
    //
    // let what = upsert_artist(&pool, &artist).await?;
    //
    // println!("{what}");

    Ok(())
}
