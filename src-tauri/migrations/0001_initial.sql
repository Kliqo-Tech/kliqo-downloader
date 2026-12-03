-- Kliqo Downloader — esquema inicial.
-- Arquivos de mídia nunca são guardados no banco; apenas metadados e estado.

CREATE TABLE playlists (
    id           TEXT PRIMARY KEY,
    source_url   TEXT NOT NULL,
    title        TEXT NOT NULL,
    total_items  INTEGER NOT NULL DEFAULT 0,
    created_at   TEXT NOT NULL DEFAULT (strftime('%Y-%m-%dT%H:%M:%fZ', 'now'))
);

CREATE TABLE playlist_items (
    id           TEXT PRIMARY KEY,
    playlist_id  TEXT NOT NULL REFERENCES playlists(id) ON DELETE CASCADE,
    media_id     TEXT NOT NULL,
    title        TEXT NOT NULL,
    duration     INTEGER,
    position     INTEGER NOT NULL
);
CREATE INDEX idx_playlist_items_playlist ON playlist_items(playlist_id, position);

CREATE TABLE downloads (
    id            TEXT PRIMARY KEY,
    source_url    TEXT NOT NULL,
    media_id      TEXT,
    playlist_id   TEXT REFERENCES playlists(id) ON DELETE SET NULL,
    title         TEXT NOT NULL,
    format        TEXT NOT NULL,
    quality       TEXT NOT NULL,
    output_path   TEXT,
    status        TEXT NOT NULL CHECK (status IN (
                    'queued','fetching_metadata','downloading','processing',
                    'converting','completed','paused','cancelled','failed')),
    priority      INTEGER NOT NULL DEFAULT 0,
    file_size     INTEGER,
    created_at    TEXT NOT NULL DEFAULT (strftime('%Y-%m-%dT%H:%M:%fZ', 'now')),
    completed_at  TEXT
);
CREATE INDEX idx_downloads_status ON downloads(status);
CREATE INDEX idx_downloads_created ON downloads(created_at DESC);
CREATE INDEX idx_downloads_media ON downloads(media_id, format);

CREATE TABLE download_attempts (
    id           TEXT PRIMARY KEY,
    download_id  TEXT NOT NULL REFERENCES downloads(id) ON DELETE CASCADE,
    status       TEXT NOT NULL,
    error_code   TEXT,
    error_detail TEXT,
    started_at   TEXT NOT NULL DEFAULT (strftime('%Y-%m-%dT%H:%M:%fZ', 'now')),
    finished_at  TEXT
);
CREATE INDEX idx_attempts_download ON download_attempts(download_id);

CREATE TABLE conversion_jobs (
    id           TEXT PRIMARY KEY,
    input_path   TEXT NOT NULL,
    output_path  TEXT NOT NULL,
    format       TEXT NOT NULL,
    options      TEXT NOT NULL DEFAULT '{}',
    status       TEXT NOT NULL,
    created_at   TEXT NOT NULL DEFAULT (strftime('%Y-%m-%dT%H:%M:%fZ', 'now')),
    completed_at TEXT
);

CREATE TABLE settings (
    key    TEXT PRIMARY KEY,
    value  TEXT NOT NULL
);

CREATE TABLE engine_versions (
    engine      TEXT PRIMARY KEY,
    version     TEXT NOT NULL,
    path        TEXT,
    updated_at  TEXT NOT NULL DEFAULT (strftime('%Y-%m-%dT%H:%M:%fZ', 'now'))
);
