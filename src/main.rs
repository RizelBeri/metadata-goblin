mod db;
mod filter;
mod lastfm;
mod spotify;
mod ui;

use dioxus::desktop::WindowBuilder;
use crate::ui::MainLayout;
use dioxus::prelude::*;
use sqlx::SqlitePool;
use tracing_subscriber::{EnvFilter, fmt, prelude::*};

#[derive(Clone)]
struct Db(SqlitePool);
impl PartialEq for Db {
    fn eq(&self, other: &Self) -> bool {
        true
    }
}
async fn connect_to_spotify() -> anyhow::Result<()> {
    let spotify = spotify::auth::connect().await?;
    info!("Spotify authentification successful");

    Ok(())
}
fn init_logging() -> tracing_appender::non_blocking::WorkerGuard {
    let file = tracing_appender::rolling::daily("logs", "goblin.log");
    let (file_writer, guard) = tracing_appender::non_blocking(file);

    let filter =
        EnvFilter::try_from_default_env().unwrap_or_else(|_| EnvFilter::new("info,sqlx=warn"));

    tracing_subscriber::registry()
        .with(filter)
        .with(fmt::layer()) // console
        .with(fmt::layer().with_writer(file_writer).with_ansi(false)) // file
        .try_init()
        .ok();

    guard
}

fn main() {
    dotenvy::dotenv().ok();
    let _guard = init_logging();
    info!("Metadata Goblin started");
    LaunchBuilder::desktop()
        .with_cfg(
            dioxus::desktop::Config::new()
                .with_window(
                    WindowBuilder::new().with_title("Metadata Goblin")
                )
        )
        .launch(App);
}

const MAIN_CSS: Asset = asset!("/assets/main.css");
#[derive(Clone, PartialEq)]
struct Track {
    id: usize,
    title: String,
}

#[component]
pub fn App() -> Element {
    let pool = use_resource(|| async { db::connect().await });

    rsx! {
        document::Stylesheet { href: MAIN_CSS }
        document::Title{ "Metadata Goblin" }
        match &*pool.read() {
            None => rsx! { "loading..." },
            Some(Err(e)) => rsx! { "DB error: {e}" },
            Some(Ok(p)) => rsx! {
                MainLayout {db: Db(p.clone())}
            }
        }
    }
}
