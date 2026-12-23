# Metadata Goblin
is a local-first music metadata management tool that enriches Spotify Liked Songs with tags and metadata from Last.fm and MusicBrainz. It provides tools to organize, filter and explore music metadata through a desktop interface, with all enriched data stored locally.

![img.png](assets/img.png)

## Features
- Import of liked songs
- track data enrichment
- tag filter (AND/OR), search, pagination
- Tag management: rename, delete (transaction + cascade), track tags

## Tech stack
![Rust Badge](https://img.shields.io/badge/Rust-000?logo=rust&logoColor=fff&style=flat)
![SQLite Badge](https://img.shields.io/badge/SQLite-003B57?logo=sqlite&logoColor=fff&style=flat)
- Dioxus (GUI)
- SQLx + SQLite, tracing.

## Requirements
- Rust (stable), Dioxus CLI: `cargo install dioxus-cli`
- Spotify / Last.fm API keys (only needed for the import, not for the demo data)
- sqlite3

For spotify to work you account have to haave Spotify Premium

## Setup
1. `git clone https://github.com/RizelBeri/metadata-goblin`
2. `cp .env.example .env` and fill in the keys (list the variables)
3. Database: created and migrated on first run, or restore the demo data:
   `sqlite3 data/goblin.db < data/sql/dump.sql`

## Run
`dx serve`   (not `cargo run`: assets are bundled by the Dioxus CLI)

## Tests
`cargo test`   (in-memory SQLite, runs the real migrations)

## Project structure

```
src/db.rs      queries and CRUD wrappers
src/filter.rs  pure filtering and search logic
src/ui.rs      Dioxus components
src/spotify    Spotify modul
src/lastfm.rs  Lastfm modul
migrations/    schema, indexes, triggers
data/sql/dump.sql   demo data
```

## Database

SQLite, accessed through SQLx. The schema is created by the migrations in `migrations/`.

### Tables

| Table | Purpose |
|---|---|
| `albums` | Releases: album, single or compilation |
| `artists` | Track and album artists |
| `tracks` | Saved tracks; `active = 0` marks tracks removed from the library |
| `track_artists` | Track <-> artist link with the artist's position |
| `album_artists` | Album <-> artist link with the artist's position |
| `tags` | Tag dictionary with a unique normalized name |
| `tag_aliases` | Alternative spelling -> canonical tag |
| `track_tags` | Track <-> tag link with source, level and score |
| `tag_relationships` | Relations between tags (subgenre, related, implies) |
| `raw_metadata` | Cached external API responses |
| `enrichment_status` | Enrichment state and attempt count per track and source |

### Integrity

**Foreign keys**

| Foreign key | ON DELETE |
|---|---|
| `tracks.album_id` | RESTRICT |
| `track_artists.artist_id`, `album_artists.artist_id` | RESTRICT |
| `track_artists.track_id`, `album_artists.album_id` | CASCADE |
| `track_tags.track_id`, `track_tags.tag_id` | CASCADE |
| `tag_aliases.canonical_tag_id` | CASCADE |
| `enrichment_status.track_id` | CASCADE |
| `raw_metadata.track_id` | SET NULL |

**CHECK constraints**

- Album type and release date precision.
- Tag category, tag source level and score (0 to 1, or NULL for manual tags).
- Tag relationship type; a tag cannot be related to itself.
- Enrichment status.
- `explicit` and `active` are 0 or 1.

**Indexes**

- `UNIQUE`: Spotify IDs, `tags.normalized_name`, `raw_metadata(source, cache_key)`.
- Lookups and joins: album titles, artist names, MusicBrainz IDs, ISRC, `added_at`.
- Reverse lookups on foreign keys, e.g. `track_tags(tag_id)`.
- Enrichment queue: `enrichment_status(source, status)`.

**Triggers**

`trg_tracks_updated_at` and `trg_tags_updated_at` refresh `updated_at` after an update.

## Building offline
Queries are checked at compile time. `.sqlx/` is committed, so `cargo build`
needs no database. After changing a query: `cargo sqlx prepare`.

## Logging
Console and `logs/goblin.log`. Change verbosity with `RUST_LOG=debug`.

## Limitations and plans
- Tags without tracks are not listed in the UI
- aliases
- playlist creation filter