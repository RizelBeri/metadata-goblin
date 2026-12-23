mod db;
mod filter;
mod lastfm;
mod spotify;
mod ui;

use dioxus::prelude::*;
use sqlx::SqlitePool;
use crate::ui::MainLayout;

#[derive(Clone)]
struct Db(SqlitePool);
impl PartialEq for Db {
    fn eq(&self, other: &Self) -> bool {
        true
    }
}
async fn connect_to_spotify() -> anyhow::Result<()> {
    let spotify = spotify::auth::connect().await?;

    Ok(())
}

const MAIN_CSS: Asset = asset!("/assets/main.css");

#[derive(Clone, PartialEq)]
struct Track {
    id: usize,
    title: String,
}

fn main() {
    dotenvy::dotenv().ok();

    dioxus::launch(App);
}

#[component]
pub fn App() -> Element {
    let pool = use_resource(|| async { db::connect().await });

    rsx! {
        document::Stylesheet { href: MAIN_CSS }

        match &*pool.read() {
            None => rsx! { "loading..." },
            Some(Err(e)) => rsx! { "DB error: {e}" },
            Some(Ok(p)) => rsx! {
                MainLayout {db: Db(p.clone())}
            }
        }
    }
}