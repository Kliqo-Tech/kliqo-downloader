ALTER TABLE downloads ADD COLUMN destination TEXT;
ALTER TABLE downloads ADD COLUMN keep_history INTEGER NOT NULL DEFAULT 1;
CREATE INDEX idx_downloads_source_format ON downloads(source_url, format, quality);
