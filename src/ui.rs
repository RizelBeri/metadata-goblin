use crate::Db;
use crate::db::{
    Aliases, DisplayTrack, Tag, create_tag, delete_tag, get_tags, get_tracks, invert_indexes,
    rename_tag,
};
use crate::filter::{Mode, TagIndex, matching_tracks, search_tags, tag_list, track_search};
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
        let started = std::time::Instant::now();

        let tracks = get_tracks(&pool).await?;
        let by_track = get_tags(&pool, &aliases).await?;
        let index = invert_indexes(&by_track);
        let tags = tag_list(&by_track, &index);

        info!(
            tracks = tracks.len(),
            tags = tags.len(),
            elapsed_ms = started.elapsed().as_millis() as u64,
            "library loaded"
        );

        Ok(Self {
            tracks,
            by_track,
            index,
            tags,
        })
    }
}

const PAGE_SIZE: usize = 100;
const MAX_VISIBLE_TAGS: usize = 15;
const TAG_LIST_LENGTH: usize = 100;

#[component]
pub fn MainLayout(db: Db) -> Element {
    use_context_provider(|| db.clone());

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
    let mode: Signal<Mode> = Signal::new(Mode::AND);
    use_context_provider(|| mode);

    rsx! {
        header {
            TopBar { }
        }

        main {
            aside {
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

    let search_query = use_signal(String::new);

    let mode = use_context::<Signal<Mode>>();
    let selected_tags = use_context::<Signal<HashSet<i64>>>();

    let mut page = use_signal(|| 0usize);
    use_effect(move || {
        let _ = selected_tags.read();
        let _ = mode.read();
        let _ = search_query.read();

        page.set(0);
    });

    match &*guard {
        None => rsx! { "counting... " },
        Some(Err(e)) => rsx! { "query error {e}" },
        Some(Ok(lib)) => {
            let matching = matching_tracks(&lib.index, &*selected_tags.read(), *mode.read());

            println!("Track list load!");

            let filtered_tracks =
                track_search(&lib.tracks, matching.as_ref(), &*search_query.read());

            let total = filtered_tracks.len();
            let last_page = total.div_ceil(PAGE_SIZE).saturating_sub(1);
            let current = page().min(last_page);

            let visible_tracks = filtered_tracks
                .iter()
                .copied()
                .skip(current * PAGE_SIZE)
                .take(PAGE_SIZE);

            let label = if total == 0 {
                "No results".to_string()
            } else {
                let start = current * PAGE_SIZE + 1;
                let end = ((current + 1) * PAGE_SIZE).min(total);
                format!("{start}-{end} of {total}")
            };

            rsx! {

                TrackSearchBar {search_query}

                ul { class: "track-list",
                    for track in visible_tracks {
                        TrackListItem {
                            key: "{track.track_id}",
                            track: track.clone()
                        }
                    }
                }

                div { class: "pagination",
                    button {
                        disabled: current == 0,
                        onclick: move |_| page.set(current.saturating_sub(1)),
                        "Prev"
                    }
                    span { "{label}" }
                    button {
                        disabled: current >= last_page,
                        onclick: move |_| page.set(current + 1),
                        "Next"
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
    let library = use_context::<Resource<anyhow::Result<Library>>>();
    let guard = library.read();

    let Some(Ok(lib)) = &*guard else {
        return rsx! {};
    };

    let tags = lib.by_track.get(&track.track_id);

    rsx! {
        div { class: "track-info-box",
            img {
                src: track.cover_url.as_deref().unwrap_or(""),
                alt: ""
            }

            h3 {class: "track-title",
                "TITLE" }
            h2 { "{track.track_title}" }

            h3 { "ARTIST" }
            h2 { "{track.artist.as_deref().unwrap_or(\"Unknown Artist\")}" }

            h3 { "ALBUM" }
            h2 { "{track.album_title.as_deref().unwrap_or(\"Single\")}" }

            h3 { "TAGS" }
            if let Some(tags) = tags.filter(|t| !t.is_empty()) {
                div { class: "tag-chips",
                    for tag in tags.iter().take(MAX_VISIBLE_TAGS) {
                        span {
                            key: "{tag.tag_id}",
                            class: "chip {tag.source_level}", // {score_strength(tag.score)}
                            "{tag.name}"
                        }
                    }
                }
            } else {
                p { class: "muted", "No tags" }
            }
        }

        details {
            summary { "Additional information" }
            h2 { }
            p { "Duration in ms: {track.duration_ms.unwrap_or(0)} "}
            p { "Duration in sec: {format_duration(track.duration_ms)} "}
            p { "Explicit: {track.explicit}"}

            h2 { }

            h3{ "Enrichment" }
            p { "Status: {track.status.as_deref().unwrap_or(\"Unknown Status\")}" }
            p { "Source: {track.source.as_deref().unwrap_or(\"Unknown Source\")}" }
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
                placeholder: "Search track or artist...",
                value: "{search_query}",
                oninput: move |e| search_query.set(e.value()),
            }
        }

    }
}

#[component]
fn TagList() -> Element {
    let search_query = use_signal(String::new);
    let mut modal_open = use_signal(|| false);

    let library = use_context::<Resource<anyhow::Result<Library>>>();
    let guard = library.read();

    match &*guard {
        None => rsx! { "Loading tags... " },
        Some(Err(e)) => rsx! { "query error {e}" },
        Some(Ok(lib)) => {
            let filtered_tags = search_tags(&lib.tags, &search_query());

            rsx! {
                div { class: "tag-sidebar-header",
                    h2 { "Filter by tags" }
                    button {
                        onclick: move |_| modal_open.set(true),
                        "Manage tags"
                    }
                }

                TagSearchBox { search_query }
                ModeSwitch { }
                span {"Showing first {TAG_LIST_LENGTH} out of {filtered_tags.len().min(TAG_LIST_LENGTH)} tags"}
                ul { class: "tag-list",
                    for (id, name, count) in filtered_tags.iter().take(TAG_LIST_LENGTH) {
                        li { key: "{id}",
                            TagCheckbox { tag_id: *id }
                            span { "{name}" }
                            span { "{count}" }
                        }
                    }
                }

                if modal_open() {
                    TagManager { modal_open }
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
    let mut mode = use_context::<Signal<Mode>>();

    rsx! {
        select { class: "tag_search_mod",
            position: "sticky",
            onchange: move |e| {
                let next = match e.value().as_str() {
                    "or" => Mode::OR,
                    _ => Mode::AND,
                };
                mode.set(next);
            },
            option { value: "and", selected: *mode.read() == Mode::AND, "All selected tags"}
            option { value: "or", selected: *mode.read() == Mode::OR, "Any selected tag"}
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
                },
            }
        }
    }
}

// ------------
// CRUD DIALOGS
// ------------

#[component]
fn TagManager(mut modal_open: Signal<bool>) -> Element {
    let db = use_context::<Db>();
    let mut library = use_context::<Resource<anyhow::Result<Library>>>();
    let mut selected_tags = use_context::<Signal<HashSet<i64>>>();

    let mut new_name = use_signal(String::new);
    let mut rename_input = use_signal(String::new);
    let mut search = use_signal(String::new);
    let mut target = use_signal(|| None::<(i64, String)>);
    let mut confirming = use_signal(|| false);
    let mut message = use_signal(|| None::<String>);

    let matches: Vec<(i64, String, usize)> = {
        let guard = library.read();
        match &*guard {
            Some(Ok(lib)) => search_tags(&lib.tags, &search())
                .into_iter()
                .take(20)
                .cloned()
                .collect(),
            _ => Vec::new(),
        }
    };

    // Handler: Add Tag
    let db_add = db.clone();
    let on_add = move |_| {
        let name = new_name();
        let pool = db_add.0.clone();
        spawn(async move {
            match create_tag(&pool, &name).await {
                Ok(_) => {
                    new_name.set(String::new());
                    message.set(None);
                    library.restart();
                }
                Err(e) => {
                    warn!(tag_name = name, "creation failed:  {e}");
                    message.set(Some(e.to_string()))}
            }
        });
    };

    // Handler: Rename Tag
    let db_rename = db.clone();
    let on_rename = move |_| {
        let Some((id, _)) = target() else { return };
        let updated = rename_input();
        let pool = db_rename.0.clone();
        spawn(async move {
            match rename_tag(&pool, id, &updated).await {
                Ok(_) => {
                    rename_input.set(String::new());
                    target.set(Some((id, updated.trim().to_string())));
                    message.set(None);
                    library.restart();
                }
                Err(e) => {
                    warn!(tag_id = id, "rename failed: {e}");
                    message.set(Some(e.to_string())) }
            }
        });
    };

    // Handler: Double-Click Delete
    let db_delete = db.clone();
    let on_delete = move |_| {
        if !confirming() {
            confirming.set(true);
            return;
        }
        let Some((id, _)) = target() else { return };
        let pool = db_delete.0.clone();
        spawn(async move {
            match delete_tag(&pool, id).await {
                Ok(_) => {
                    selected_tags.write().remove(&id);
                    target.set(None);
                    confirming.set(false);
                    message.set(None);
                    library.restart()
                }
                Err(e) => {
                    warn!(tag_id = id, "delete failed: {e}");
                    confirming.set(false);
                    message.set(Some(e.to_string()))
                }
            }
        });
    };

    rsx! {
        div {
            class: "modal-backdrop",
            onclick: move |_| modal_open.set(false),

            div {
                class: "modal-dialog",
                onclick: move |e| e.stop_propagation(),

                // Header
                div { class: "modal-header",
                    h3 { "Manage tags" }
                    button {
                        class: "modal-close",
                        onclick: move |_| modal_open.set(false),
                        "x"
                    }
                }

                // Error / Status
                if let Some(msg) = message() {
                    div { class: "modal-message", "{msg}"}
                }

                section { class: "modal-section",
                    h4 { "Add tag" }
                    div {
                        input {
                            r#type: "text",
                            placeholder: "New tag name...",
                            value: "{new_name}",
                            oninput: move |e| new_name.set(e.value()),
                        }
                        button {
                            class: "btn-primary",
                            onclick: on_add,
                            "Add"
                        },
                    }
                }

                section { class: "modal-section",
                    label { "Find tag to rename or delete" }
                    input {
                        r#type: "search",
                        placeholder: "Search tags...",
                        value: "{search}",
                        oninput: move |e| search.set(e.value())
                    }

                    ul { class: "tag-search-results",
                        for (id, name, count) in matches {
                            li {
                                key: "{id}",
                                class: if target().as_ref().map(|t| t.0) == Some(id) { "selected "} else { "" },
                                onclick: move |_| {
                                    target.set(Some((id, name.clone())));
                                    confirming.set(false);
                                    message.set(None);
                                },
                                span { "{name}" }
                                span { class: "tag-count", "{count}"}
                            }
                        }
                    }

                    if let Some((_, selected_name)) = target() {
                        div { class: "target-actions",
                            p { class: "selected-label", "Selected: {selected_name}"}

                            div { class: "modal-row",
                                input {
                                    r#type: "text",
                                    placeholder: "New name...",
                                    value: "{rename_input}",
                                    oninput: move |e| rename_input.set(e.value())
                                }
                                button { onclick: on_rename, "Rename" }
                            }

                            button {
                                class: if confirming() { "btn-danger confirming"} else { "btn-danger" },
                                onclick: on_delete,
                                if confirming() { "Really delete?" } else { "Delete" }
                            }
                        }
                    }
                }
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
