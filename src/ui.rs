use crate::Db;
use crate::db::{Aliases, DisplayTrack, Tag, get_tags, get_tracks, invert_indexes};
use crate::filter::{matching_tracks, search_tags, tag_list, Mode, TagIndex, track_search};
use dioxus::core::Element;
use dioxus::core_macro::component;
use dioxus::hooks::{use_context_provider, use_signal};
use dioxus::prelude::*;
use sqlx::SqlitePool;
use std::collections::{HashMap, HashSet};



// Structure that hold all info from DB for UI
pub struct Library {
    pub tracks: Vec<DisplayTrack>,        // all tracks
    pub by_track: HashMap<i64, Vec<Tag>>, // track_id -> ids tags
    pub index: TagIndex,                  // tag_id -> set of tracks ids
    pub tags: Vec<(i64, String, usize)>,  // sidebar list: (tag_id, name, track count)
}

impl Library {
    pub async fn load(pool: SqlitePool, aliases: Aliases) -> anyhow::Result<Self> {
        let tracks = get_tracks(&pool).await?;
        let by_track = get_tags(&pool, &aliases).await?;
        let index = invert_indexes(&by_track);
        let tags = tag_list(&by_track, &index);
        Ok(Self {
            tracks,
            by_track,
            index,
            tags,
        })
    }
}

#[component]
pub fn MainLayout(db: Db) -> Element {
    let library = use_resource(move || {
        let pool = db.0.clone();
        async move {
            let aliases = Aliases::default();
            Library::load(pool, aliases).await
        }
    });
    use_context_provider(|| library);

    let selected_track = use_signal(|| None::<DisplayTrack>);
    use_context_provider(|| selected_track);

    let selected_tags: Signal<HashSet<i64>> = Signal::new(HashSet::new());
    use_context_provider(|| selected_tags);
    let _mode: Signal<Mode> = Signal::new(Mode::AND);
    use_context_provider(|| _mode);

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
    let library = use_context::<Resource<anyhow::Result<Library>>>();
    let guard = library.read();

    println!("TrackList rendered!");

    let search_query = use_signal(String::new);

    let _mode = use_context::<Signal<Mode>>();
    let selected_tags = use_context::<Signal<HashSet<i64>>>();

    match &*guard {
        None => rsx! { "counting... " },
        Some(Err(e)) => rsx! { "query error {e}" },
        Some(Ok(lib)) => {
            let matching_tracks = matching_tracks(
                &lib.index,
                &*selected_tags.read(),
                *_mode.read()
            );

            let filtered_tracks = track_search(&lib.tracks, matching_tracks.as_ref(), &*search_query.read());

            rsx! {

                TrackSearchBar {search_query}

                ul { class: "track-list",
                    for track in filtered_tracks {
                        TrackListItem {
                            key: "{track.track_id}",
                            track: track.clone()
                        }
                    }
                }
            }
        }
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
    let search_query = use_signal(String::new);

    let library = use_context::<Resource<anyhow::Result<Library>>>();
    let guard = library.read();

    match &*guard {
        // None => rsx! { "Loading tags" },
        // Some(Err(e)) => rsx! { "Error loading tags {e}" },
        // Some(Ok(None)) => rsx! { "No tags found" },
        // Some(Ok(Some(tags))) => {
        None => rsx! { "Loading tags... " },
        Some(Err(e)) => rsx! { "query error {e}" },
        Some(Ok(lib)) => {
            let filtered_tags = search_tags(&lib.tags, &search_query());

            rsx! {
                TagSearchBox { search_query }
                ModeSwitch { }
                ul { class: "tag-list",
                    for (id, name, count) in filtered_tags {
                        li { key: "{id}",
                            TagCheckbox { tag_id: *id }
                            span { "{name}" }
                            span { "{count}" }
                        }
                    }
                }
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
fn TrackSearchBar(mut search_query: Signal<String>) -> Element {
    rsx! {
        div { class: "search-box",
            position: "sticky",
            input {
                r#type: "search",
                placeholder: "Search track...",
                value: "{search_query}",
                oninput: move |e| search_query.set(e.value()),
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

#[component]
fn ModeSwitch() -> Element {
    let mut _mode = use_context::<Signal<Mode>>();

    rsx! {
        select {
            onchange: move |e| {
                let next = match e.value().as_str() {
                    "or" => Mode::OR,
                    _ => Mode::AND,
                };
                _mode.set(next);
            },
            option { value: "and", selected: *_mode.read() == Mode::AND, "All selected tags"}
            option { value: "or", selected: *_mode.read() == Mode::OR, "Any selected tag"}
        }
    }
}

#[component]
fn TagCheckbox(tag_id: i64) -> Element {
    let mut selected = use_context::<Signal<HashSet<i64>>>();

    rsx! {
        label {
            input {
                r#type: "checkbox",
                checked: selected.read().contains(&tag_id),
                oninput: move |e| {
                    let mut set = selected.write();
                    if e.checked() {
                        set.insert(tag_id);
                    } else {
                        set.remove(&tag_id);
                    }
                    println!("{:?}", *set);
                },
            }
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
