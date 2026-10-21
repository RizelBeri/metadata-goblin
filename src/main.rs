mod spotify;
use rspotify::prelude::*;

#[allow(unused_variables)]

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    let spotify = spotify::auth::connect().await?;
    let tracks = spotify::client::fetch_liked_songs(&spotify).await?;

    Ok(())
}
