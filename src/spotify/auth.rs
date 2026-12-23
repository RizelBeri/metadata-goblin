use anyhow::{Context, Result};
use rspotify::{AuthCodePkceSpotify, Config, Credentials, OAuth, prelude::*, scopes};
use tracing::info;

/// ## Sets up connection with spotify account
///
/// Returns spotify client
pub async fn connect() -> Result<AuthCodePkceSpotify> {
    dotenvy::dotenv().ok();

    info!("Connecting to Spotify");

    let spotify_client_id =
        dotenvy::var("SPOTIFY_CLIENT_ID").context("SPOTIFY_CLIENT_ID not set, see .env")?;
    let spotify_redirect_uri =
        dotenvy::var("SPOTIFY_REDIRECT_URI").context("SPOTIFY_REDIRECT_URI not set, see .env")?;

    let creds = Credentials::new_pkce(&spotify_client_id);
    let oauth = OAuth {
        redirect_uri: spotify_redirect_uri,
        scopes: scopes!(
            "user-library-read",
            "playlist-read-private",
            "playlist-read-collaborative",
            "playlist-modify-private"
        ),
        ..Default::default()
    };
    let config = Config {
        token_cached: true,
        token_refreshing: true,
        ..Default::default()
    };

    let mut spotify = AuthCodePkceSpotify::with_config(creds, oauth, config);

    // builds the PKCE URL; prompt_for_token uses the cache first
    let url = spotify.get_authorize_url(None).context("Failed to build Spotify authorization URL")?;
    spotify.prompt_for_token(&url).await.context("Spotify authorization failed")?;

    info!("Spotify connected");

    Ok(spotify)
}