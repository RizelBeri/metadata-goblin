//! Pure in-memory filtering and search over the loaded library.
//! Everything is unit-testable.

use crate::db::{DisplayTrack, Tag};
use serde::__private229::de::IdentifierDeserializer;
use sqlx::query::Query;
use std::collections::{HashMap, HashSet};

pub type TagIndex = HashMap<i64, HashSet<i64>>; // HashMap<tag_id, HashSet<track_id>>

#[derive(Clone, Copy, PartialEq)]
pub enum Mode {
    AND,
    OR,
}

/// Return the matchin tracks ID for chosen tag
///
/// Option AND return if tracks have all chosen tags
///
/// Option OR if one tag is enough
pub fn matching_tracks(
    index: &TagIndex,
    selected: &HashSet<i64>, // tags id
    mode: Mode,
) -> Option<HashSet<i64>> {
    if selected.is_empty() {
        return None;
    }

    let mut tag_sets: Vec<&HashSet<i64>> = Vec::new();

    match mode {
        Mode::AND => {
            for tag_id in selected {
                if let Some(t) = index.get(tag_id) {
                    tag_sets.push(t)
                } else {
                    return Some(HashSet::new());
                }
            }

            if let Some(min_set) = tag_sets.iter().min_by_key(|k| k.len()) {
                let mut result = (*min_set).clone();
                result.retain(|t| tag_sets.iter().all(|s| s.contains(t)));

                return Some(result);
            } else {
                return Some(HashSet::new());
            } // unreachable, only for compiler
        }
        Mode::OR => {
            let mut result: HashSet<i64> = HashSet::new();
            for tag_id in selected {
                if let Some(t) = index.get(tag_id) {
                    result.extend(t.iter().copied())
                }
            }

            return Some(result);
        }
    }
}

///
/// ## Returst list of all tags
/// Format: **tag_id, tag_name, size**
///
pub fn tag_list(by_track: &HashMap<i64, Vec<Tag>>, index: &TagIndex) -> Vec<(i64, String, usize)> {
    let mut names: HashMap<i64, String> = HashMap::new(); // tag_id to name

    for tags in by_track.values() {
        for tag in tags {
            names.entry(tag.tag_id).or_insert_with(|| tag.name.clone());
        }
    }

    let mut result = Vec::new();
    for (tag_id, tracks) in index {
        result.push((
            *tag_id,
            names.get(tag_id).cloned().unwrap_or_default(),
            tracks.len(),
        ))
    }

    result.sort_by(|a, b| b.2.cmp(&a.2).then_with(|| a.1.cmp(&b.1)));

    result
}

pub fn search_tags<'a>(
    tags: &'a [(i64, String, usize)],
    query: &str,
) -> Vec<&'a (i64, String, usize)> {
    let q = query.trim().to_lowercase();

    if q.is_empty() {
        return tags.iter().collect();
    }

    let mut result = Vec::new();
    for tag in tags {
        if tag.1.to_lowercase().contains(&q) {
            result.push(tag)
        }
    }

    result
}

/// Returns the tracks that pass both the tag filter and the text search.
///
/// # Arguments
/// * `tracks` - the full loaded track list.
/// * `matching_tags` - result of [`matching_tracks`]. `None` means no tag
/// * `query` - search text, matched case-insensitively against the title
///   and artist. Empty or whitespace-only text disables the text filter
pub fn track_search<'a>(
    tracks: &'a [DisplayTrack],
    matching_tags: Option<&HashSet<i64>>,
    query: &str,
) -> Vec<&'a DisplayTrack> {
    let q = query.trim().to_lowercase();

    tracks
        .iter()
        .filter(|t| {
            let tag_ok = match matching_tags {
                Some(set) => set.contains(&t.track_id),
                None => true,
            };
            let text_ok = q.is_empty()
                || (t.track_title.to_lowercase().contains(&q)
                    || t.artist
                        .as_ref()
                        .is_some_and(|a| a.to_lowercase().contains(&q)));
            tag_ok && text_ok
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::filter::Mode::AND;

    fn idx() -> TagIndex {
        HashMap::from([
            (1, HashSet::from([10, 20, 30])), // rock
            (2, HashSet::from([20, 30, 40])), // pop
        ])
    }

    #[test]
    fn selectet_emplty() {
        assert_eq!(matching_tracks(&idx(), &HashSet::from([]), AND), None);
    }

    #[test]
    fn and_something() {
        assert_eq!(
            matching_tracks(&idx(), &HashSet::from([1, 2]), AND),
            Some(HashSet::from([20, 30]))
        );
    }

    #[test]
    fn and_nothing() {
        assert_eq!(
            matching_tracks(&idx(), &HashSet::from([1, 99]), AND),
            Some(HashSet::from([]))
        );
    }

    #[test]
    fn or_something() {
        assert_eq!(
            matching_tracks(&idx(), &HashSet::from([1, 2]), Mode::OR),
            Some(HashSet::from([10, 20, 30, 40]))
        );
    }

    #[test]
    fn or_and_nonexistent() {
        assert_eq!(
            matching_tracks(&idx(), &HashSet::from([1, 99]), Mode::OR),
            Some(HashSet::from([10, 20, 30]))
        );
    }

    #[test]
    fn one_argument() {
        assert_eq!(
            matching_tracks(&idx(), &HashSet::from([1]), Mode::AND),
            Some(HashSet::from([10, 20, 30]))
        );
        assert_eq!(
            matching_tracks(&idx(), &HashSet::from([1]), Mode::OR),
            Some(HashSet::from([10, 20, 30]))
        );
    }

    // TAG LIST TESTS
    fn tag(id: i64, name: &str) -> Tag {
        Tag {
            tag_id: id,
            name: name.to_string(),
            score: Some(1.0),
            source_level: "artist".to_string(),
        }
    }

    #[test]
    fn tag_list_most_tracks_first() {
        let by_track = HashMap::from([
            (1, vec![tag(10, "rock"), tag(20, "indie")]),
            (2, vec![tag(10, "rock")]),
        ]);
        let index: TagIndex =
            HashMap::from([(10, HashSet::from([1, 2])), (20, HashSet::from([1]))]);

        assert_eq!(
            tag_list(&by_track, &index),
            vec![(10, "rock".to_string(), 2), (20, "indie".to_string(), 1)]
        )
    }

    #[test]
    fn tag_list_ties_sorted_by_name() {
        let by_track = HashMap::from([(1, vec![tag(10, "rock"), tag(20, "indie")])]);
        let index: TagIndex = HashMap::from([(10, HashSet::from([1])), (20, HashSet::from([1]))]);

        assert_eq!(
            tag_list(&by_track, &index),
            vec![(20, "indie".to_string(), 1), (10, "rock".to_string(), 1)]
        );
    }

    // TAG SEARCH QUERY

    fn tags() -> Vec<(i64, String, usize)> {
        vec![
            (1, "Hip-Hop".to_string(), 5),
            (2, "hip hop".to_string(), 3),
            (3, "rock".to_string(), 2),
        ]
    }
    #[test]
    fn empty_tag_search_querty_returns_all() {
        let t = tags();
        let result = search_tags(&t, "");
        let ids: Vec<i64> = result.iter().map(|x| x.0).collect();
        assert_eq!(ids, vec![1, 2, 3]);
    }

    #[test]
    fn search_whitespace_acts_like_empty() {
        let t = tags();
        assert_eq!(search_tags(&t, "   ").len(), 3);
    }

    #[test]
    fn search_is_case_insensitive_and_partial() {
        let t = tags();
        let result = search_tags(&t, "HIP");
        let ids: Vec<i64> = result.iter().map(|x| x.0).collect();
        assert_eq!(ids, vec![1, 2]);
    }

    #[test]
    fn search_no_match_returns_empty() {
        let t = tags();
        assert!(search_tags(&t, "jazz").is_empty());
    }

    fn track(id: i64, title: &str, artist: Option<&str>) -> DisplayTrack {
        DisplayTrack {
            track_id: id,
            track_title: title.to_string(),
            artist: artist.map(|a| a.to_string()),
            album_title: None,
            cover_url: None,
            duration_ms: None,
            explicit: false,
            status: None,
            source: None,
        }
    }

    fn library() -> Vec<DisplayTrack> {
        vec![
            track(1, "Yesterday", Some("The Beatles")),
            track(2, "Help", Some("The Beatles")),
            track(3, "Yesterday Once More", Some("Carpenters")),
            track(4, "Untitled", None),
        ]
    }

    fn ids(result: Vec<&DisplayTrack>) -> Vec<i64> {
        result.iter().map(|t| t.track_id).collect()
    }

    #[test]
    fn track_search_no_filters_returns_all_in_order() {
        let lib = library();
        assert_eq!(ids(track_search(&lib, None, "")), vec![1, 2, 3, 4]);
    }

    #[test]
    fn track_search_whitespace_acts_like_empty() {
        let lib = library();
        assert_eq!(track_search(&lib, None, "   ").len(), 4);
    }

    #[test]
    fn track_search_tag_filter_only() {
        let lib = library();
        let set = HashSet::from([2, 3]);
        assert_eq!(ids(track_search(&lib, Some(&set), "")), vec![2, 3]);
    }

    #[test]
    fn track_search_empty_tag_set_returns_nothing() {
        let lib = library();
        let set = HashSet::new();
        assert!(track_search(&lib, Some(&set), "").is_empty());
    }

    #[test]
    fn track_search_matches_title_case_insensitive() {
        let lib = library();
        assert_eq!(ids(track_search(&lib, None, "YESTERDAY")), vec![1, 3]);
    }

    #[test]
    fn track_search_matches_artist() {
        let lib = library();
        assert_eq!(ids(track_search(&lib, None, "beatles")), vec![1, 2]);
    }

    #[test]
    fn track_search_both_filters_combine() {
        let lib = library();
        let set = HashSet::from([1, 4]);
        // "yesterday" matches 1 and 3, the tag set allows 1 and 4, so only 1 passes
        assert_eq!(ids(track_search(&lib, Some(&set), "yesterday")), vec![1]);
    }

    #[test]
    fn track_search_missing_artist_does_not_crash_or_match() {
        let lib = library();
        assert_eq!(ids(track_search(&lib, None, "carpenters")), vec![3]);
        assert!(track_search(&lib, None, "nobody").is_empty());
    }
}
