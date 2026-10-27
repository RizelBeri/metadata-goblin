mod db;
mod spotify;

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    // let spotify = spotify::auth::connect().await?;
    // let tracks = spotify::client::fetch_liked_songs(&spotify).await?;
    
    let pool = db::connect().await?;
    let connection = pool.acquire().await?;
    
    //
    // let what = upsert_artist(&pool, &artist).await?;
    //
    // println!("{what}");

    Ok(())
}
