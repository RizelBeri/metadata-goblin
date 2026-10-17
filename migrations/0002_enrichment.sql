-- enrichment: Last.fm / MusicBrainz

CREATE TABLE tag_relationships (
    parent_tag_id INTEGER NOT NULL REFERENCES tags(id) ON DELETE CASCADE,
    child_tag_id  INTEGER NOT NULL REFERENCES tags(id) ON DELETE CASCADE,
    relationship  TEXT NOT NULL,
    PRIMARY KEY (parent_tag_id, child_tag_id, relationship),
    CONSTRAINT chk_tag_relationship CHECK (relationship IN ('is_subgenre_of','related_to','implies')),
    CONSTRAINT chk_tag_not_self CHECK (parent_tag_id <> child_tag_id)
);
CREATE INDEX idx_tag_relationships_child ON tag_relationships(child_tag_id);

CREATE TABLE raw_metadata (
    id         INTEGER PRIMARY KEY AUTOINCREMENT,
    track_id   INTEGER REFERENCES tracks(id) ON DELETE SET NULL,
    source     TEXT NOT NULL,   -- spotify, musicbrainz, lastfm
    endpoint   TEXT,
    cache_key  TEXT NOT NULL,   -- e.g. musicbrainz:isrc:XXXX
    fetched_at TEXT NOT NULL,
    data       TEXT NOT NULL    -- raw JSON
);
CREATE UNIQUE INDEX uq_raw_metadata_source_key ON raw_metadata(source, cache_key);
CREATE INDEX idx_raw_metadata_track ON raw_metadata(track_id);

CREATE TABLE enrichment_status (
    track_id        INTEGER NOT NULL REFERENCES tracks(id) ON DELETE CASCADE,
    source          TEXT NOT NULL,  -- musicbrainz, lastfm, ...
    status          TEXT NOT NULL DEFAULT 'pending',
    attempts        INTEGER NOT NULL DEFAULT 0,
    last_attempt_at TEXT,
    retry_after     TEXT,
    error_message   TEXT,
    PRIMARY KEY (track_id, source),
    CONSTRAINT chk_enrich_status CHECK (
        status IN ('pending','processing','complete','not_found','retry','failed')
    )
);
CREATE INDEX idx_enrichment_source_status ON enrichment_status(source, status);
