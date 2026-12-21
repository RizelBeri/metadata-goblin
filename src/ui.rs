use crate::db::{Aliases, DisplayTrack, Tag, get_tags, get_tracks, invert_indexes};
use crate::filter::{TagIndex, tag_list};
use crate::{Db, db};
use dioxus::core::Element;
use dioxus::core_macro::component;
use dioxus::hooks::{use_context_provider, use_signal};
use dioxus::prelude::*;
use sqlx::SqlitePool;
use std::collections::HashMap;


// Structure that hold all info from DB for UI
pub struct Library {
    pub tracks: Vec<DisplayTrack>,          // all tracks
    pub by_track: HashMap<i64, Vec<Tag>>,   // track_id -> ids tags
    pub index: TagIndex,                    // tag_id -> set of tracks ids
    pub tags: Vec<(i64, String, usize)>     // sidebar list: (tag_id, name, track count)
}

impl Library {
    pub async fn load(pool: &SqlitePool, aliases: &Aliases) -> anyhow::Result<Self> {
        let tracks = get_tracks(pool).await?;
        let by_track = get_tags(pool, aliases).await?;
        let index = invert_indexes(&by_track);
        let tags = tag_list(&by_track, &index);
        Ok(Self { tracks, by_track, index, tags})
    }
}


#[component]
pub fn MainLayout(db: Db) -> Element {
    use_context_provider(|| db);

    let selected_track = use_signal(|| None::<DisplayTrack>);
    use_context_provider(|| selected_track);

    rsx! {
        header {
            TopBar { }
        }

        main {
            aside {
                h2 { "Filter by tags" }
                TagList { }
            }

            hr {}

            section {
                h2 { "Tracks" }
                TrackList { }
            }

            hr {}

            aside {
                h2 { "Track overview" }
                if let Some(track) = selected_track() {
                    TrackInfoItem { track }
                } else {
                    p { "Select track to see details" }
                }
            }
        }
    }
}

#[component]
fn TrackList() -> Element {
    let db = use_context::<Db>();
    println!("TrackList rendered!");

    let track_pool = use_resource(move || {
        let pool = db.0.clone();
        async move { db::get_tracks(&pool).await }
    });

    let state = track_pool.read();
    match &*state {
        None => rsx! { "counting... " },
        Some(Err(e)) => rsx! { "query error {e}" },
        Some(Ok(tracks)) => rsx! {
            TrackSearchBar {}

            ul { class: "track-list",
                for track in tracks {
                    TrackListItem {
                        key: "{track.track_id}",
                        track: track.clone()
                    }
                }
            }
        },
    }
}

#[component]
fn TrackListItem(track: DisplayTrack) -> Element {
    let mut selected_track = use_context::<Signal<Option<DisplayTrack>>>();
    let track_id = track.track_id;

    let is_selected = use_memo(move || {
        selected_track
            .read()
            .as_ref()
            .is_some_and(|t| t.track_id == track_id)
    });

    rsx! {
        li {
            class: if is_selected() { "selected" } else { "" },
            onclick: move |_| selected_track.set(Some(track.clone())),
            span { class: "title", "{track.track_title}" },
            span { class: "artist", "{track.artist.as_deref().unwrap_or(\"Unknown Artist\")}" }
        }
    }
}

#[component]
fn TrackInfoItem(track: DisplayTrack) -> Element {
    rsx! {
        div { class: "track-info-box",
            img {
                src: track.cover_url.as_deref().unwrap_or(""),
                alt: "Example image"
            }

            h3 { "TITLE" }
            h2 { "{track.track_title}" }

            h3 { "ARTIST" }
            h2 { "{track.artist.as_deref().unwrap_or(\"Unknown Artist\")}" }

            h3 { "ABLUM" }
            h2 { "{track.album_title.as_deref().unwrap_or(\"Single\")}" }
        }

        details {
            h2 {}

            h2 { }
            p { "Duration in ms: {track.duration_ms.unwrap_or(0)} "}
            p { "Duration in sec: {format_duration(track.duration_ms)} "}
            p { "Explicit: {track.explicit}"}


            h3{ "Enrichment" }
            p { "Status: {track.status.as_deref().unwrap_or(\"Unknown Status\")}" }
            p { "Source: {track.source.as_deref().unwrap_or(\"Unknown Source\")}" }
        }
    }
}

#[component]
fn TagList() -> Element {
    let db = use_context::<Db>();
    let search_query = use_signal(String::new);

    let mut tags_res = use_resource(move || {
        let pool = db.0.clone();
        async move { db::get_display_tags(&pool).await }
    });

    match &*tags_res.read() {
        None => rsx! { "Loading tags" },
        Some(Err(e)) => rsx! { "Error loading tags {e}" },
        Some(Ok(None)) => rsx! { "No tags found" },
        Some(Ok(Some(tags))) => {
            let search = search_query().to_string().to_lowercase();
            let filtered_tags = tags
                .iter()
                .filter(|tag| tag.to_lowercase().contains(&search));

            rsx! {
                TagSearchBox { search_query }
                ul { class: "tag-list",
                    for tag in filtered_tags {
                        li { key: "{tag}",
                            Checkbox {}
                            span { "{tag}" }}
                    }
                }
            }
        }
    }
}

#[component]
fn Checkbox() -> Element {
    // let db = use_context::<Db>();
    let mut checked = use_signal(|| false);

    rsx! {
        label {
            input {
                r#type: "checkbox",
                checked: checked(),
                oninput: move |_| checked.set(!checked()),
            }
        }
    }
}

#[component]
fn TagSearchBox(mut search_query: Signal<String>) -> Element {
    rsx! {
        div { class: "search-box",
            position: "sticky",
            input {
                r#type: "search",
                placeholder: "Search tag...",
                value: "{search_query}",
                oninput: move |e| search_query.set(e.value()),
            }
        }

    }
}

#[component]
fn TrackSearchBar() -> Element {
    rsx! {
        div { class: "search-box",
            input {
                r#type: "search",
                placeholder: "Search track...",
            }
        }
    }
}

#[component]
fn TopBar() -> Element {
    rsx! {
        ThemeButton { }
    }
}

#[component]
fn ThemeButton() -> Element {
    let mut light = use_signal(|| false);

    use_effect(move || {
        let js = if light() {
            "document.documentElement.classList.add('light');"
        } else {
            "document.documentElement.classList.remove('light');"
        };
        document::eval(js);
    });

    rsx! {
        button {
            class: "theme-btn",
            onclick: move |_| light.toggle(),
            if light() { "☾" } else { "☀︎" }
        }
    }
}

// HELPERS

fn format_duration(ms: Option<u64>) -> String {
    match ms {
        Some(ms) => {
            let total_secs = ms / 1_000;
            let minutes = total_secs / 60;
            let seconds = total_secs % 60;
            format!("{minutes:02}:{seconds:02}")
        }
        None => "--:--".to_string(),
    }
}