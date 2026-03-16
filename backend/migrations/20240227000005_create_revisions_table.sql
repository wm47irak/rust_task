-- Create revisions table for document version history
CREATE TABLE IF NOT EXISTS revisions (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    document_id UUID NOT NULL REFERENCES documents(id) ON DELETE CASCADE,
    user_id UUID NOT NULL REFERENCES users(id) ON DELETE CASCADE,
    crdt_version BIGINT NOT NULL,
    content BYTEA NOT NULL,
    content_hash BYTEA NOT NULL,  -- SHA-256 hash for integrity
    blob_ref TEXT,  -- S3 key if content stored externally
    size_bytes BIGINT NOT NULL DEFAULT 0,
    mime_type TEXT NOT NULL DEFAULT 'application/octet-stream',
    change_summary TEXT,
    created_at TIMESTAMPTZ NOT NULL DEFAULT now()
);

-- Create index on document_id for fast revision lookup
CREATE INDEX IF NOT EXISTS idx_revisions_document_id ON revisions(document_id);

-- Create index on user_id for fast user revision history
CREATE INDEX IF NOT EXISTS idx_revisions_user_id ON revisions(user_id);

-- Create index on created_at for revision timeline queries
CREATE INDEX IF NOT EXISTS idx_revisions_created_at ON revisions(created_at DESC);

-- Create index on crdt_version for version-based queries
CREATE INDEX IF NOT EXISTS idx_revisions_crdt_version ON revisions(document_id, crdt_version DESC);

-- Create index on content_hash for deduplication
CREATE INDEX IF NOT EXISTS idx_revisions_content_hash ON revisions(content_hash);