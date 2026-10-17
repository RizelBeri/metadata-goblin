-- core: catalog from Spotify + user tags

CREATE TABLE albums (
    id                           INTEGER PRIMARY KEY AUTOINCREMENT,
    spotify_id                   TEXT NOT NULL UNIQUE,
    title                        TEXT NOT NULL,
    album_type                   TEXT NOT NULL,
    release_date                 TEXT NOT NULL,  -- YYYY, YYYY-MM or YYYY-MM-DD
    release_date_precision       TEXT NOT NULL,
    total_tracks                 INTEGER,
    cover_url                    TEXT,
    musicbrainz_release_id       TEXT,
    musicbrainz_release_group_id TEXT,
    created_at                   TEXT NOT NULL DEFAULT CURRENT_TIMESTAMP,
    CONSTRAINT chk_album_type CHECK (album_type IN ('album','single','compilation')),
    CONSTRAINT chk_release_precision CHECK (release_date_precision IN ('year','month','day'))
);
CREATE INDEX idx_albums_title ON albums(title);
CREATE INDEX idx_albums_mb_release ON albums(musicbrainz_release_id);

CREATE TABLE artists (
    id             INTEGER PRIMARY KEY AUTOINCREMENT,
    spotify_id     TEXT NOT NULL UNIQUE,
    name           TEXT NOT NULL,
    musicbrainz_id TEXT,
    created_at     TEXT NOT NULL DEFAULT CURRENT_TIMESTAMP
);
CREATE INDEX idx_artists_name ON artists(name);
CREATE INDEX idx_artists_mb ON artists(musicbrainz_id);

CREATE TABLE tags (
    id              INTEGER PRIMARY KEY AUTOINCREMENT,
    name            TEXT NOT NULL,
    normalized_name TEXT NOT NULL UNIQUE,
    category        TEXT,
    created_at      TEXT NOT NULL DEFAULT CURRENT_TIMESTAMP,
    updated_at      TEXT NOT NULL DEFAULT CURRENT_TIMESTAMP,
    CONSTRAINT chk_tag_category CHECK (
        category IS NULL OR category IN ('genre','mood','era','scene','language','other')
    )
);

CREATE TABLE tracks (
    id                       INTEGER PRIMARY KEY AUTOINCREMENT,
    spotify_id               TEXT NOT NULL UNIQUE,
    album_id                 INTEGER NOT NULL REFERENCES albums(id) ON DELETE RESTRICT,
    title                    TEXT NOT NULL,
    duration_ms              INTEGER NOT NULL,
    explicit                 INTEGER NOT NULL DEFAULT 0 CHECK (explicit IN (0,1)),
    isrc                     TEXT,  -- indexed, NOT unique
    musicbrainz_recording_id TEXT,
    added_at                 TEXT NOT NULL,  -- ISO 8601 from Spotify
    active                   INTEGER NOT NULL DEFAULT 1 CHECK (active IN (0,1)),
    created_at               TEXT NOT NULL DEFAULT CURRENT_TIMESTAMP,
    updated_at               TEXT NOT NULL DEFAULT CURRENT_TIMESTAMP
);
CREATE INDEX idx_tracks_album ON tracks(album_id);
CREATE INDEX idx_tracks_isrc ON tracks(isrc);
CREATE INDEX idx_tracks_added_at ON tracks(added_at);
CREATE INDEX idx_tracks_mb_recording ON tracks(musicbrainz_recording_id);

CREATE TABLE track_artists (
    track_id  INTEGER NOT NULL REFERENCES tracks(id)  ON DELETE CASCADE,
    artist_id INTEGER NOT NULL REFERENCES artists(id) ON DELETE RESTRICT,
    position  INTEGER NOT NULL,  -- 0 = primary artist
    PRIMARY KEY (track_id, artist_id)
);
CREATE INDEX idx_track_artists_artist ON track_artists(artist_id);

CREATE TABLE album_artists (
    album_id  INTEGER NOT NULL REFERENCES albums(id)  ON DELETE CASCADE,
    artist_id INTEGER NOT NULL REFERENCES artists(id) ON DELETE RESTRICT,
    position  INTEGER NOT NULL,
    PRIMARY KEY (album_id, artist_id)
);
CREATE INDEX idx_album_artists_artist ON album_artists(artist_id);

CREATE TABLE tag_aliases (
    alias            TEXT PRIMARY KEY,  -- normalized form
    canonical_tag_id INTEGER NOT NULL REFERENCES tags(id) ON DELETE CASCADE
);
CREATE INDEX idx_tag_aliases_canonical ON tag_aliases(canonical_tag_id);

CREATE TABLE track_tags (
    track_id     INTEGER NOT NULL REFERENCES tracks(id) ON DELETE CASCADE,
    tag_id       INTEGER NOT NULL REFERENCES tags(id)   ON DELETE CASCADE,
    source       TEXT NOT NULL DEFAULT 'user',   -- user, lastfm, musicbrainz
    source_level TEXT NOT NULL DEFAULT 'track',
    score        REAL CHECK (score IS NULL OR (score >= 0 AND score <= 1)),  -- NULL for manual tags
    PRIMARY KEY (track_id, tag_id, source, source_level),
    CONSTRAINT chk_source_level CHECK (source_level IN ('track','album','artist'))
);
CREATE INDEX idx_track_tags_tag ON track_tags(tag_id);
