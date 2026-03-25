-- SQLite migration for quotes table
-- Supports unlimited text capacity with external file storage

CREATE TABLE IF NOT EXISTS quotes (
    id TEXT PRIMARY KEY NOT NULL,
    main_text TEXT,  -- For small text (<1MB), NULL if external
    sub_text TEXT,   -- For small text (<1MB), NULL if external
    main_text_external TEXT,  -- Path to external file for large text
    sub_text_external TEXT,   -- Path to external file for large text
    is_hidden INTEGER NOT NULL DEFAULT 0,
    
    -- Styling overrides
    main_text_size REAL,
    sub_text_size REAL,
    main_text_color INTEGER,
    sub_text_color INTEGER,
    main_line_gap REAL,
    sub_line_gap REAL,
    between_gap REAL,
    
    -- Interval override
    interval_secs INTEGER,
    
    -- Metadata
    use_virtualization INTEGER NOT NULL DEFAULT 0,
    created_at TEXT NOT NULL DEFAULT CURRENT_TIMESTAMP,
    updated_at TEXT NOT NULL DEFAULT CURRENT_TIMESTAMP
);

-- Index for faster queries
CREATE INDEX IF NOT EXISTS idx_quotes_hidden ON quotes(is_hidden);
CREATE INDEX IF NOT EXISTS idx_quotes_updated ON quotes(updated_at);
