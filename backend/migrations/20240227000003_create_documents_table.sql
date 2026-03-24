-- Create documents table
CREATE TABLE IF NOT EXISTS documents (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    workspace_id UUID REFERENCES workspaces(id) ON DELETE SET NULL,
    owner_id UUID NOT NULL REFERENCES users(id) ON DELETE CASCADE,
    title TEXT NOT NULL,
    content BYTEA,  -- CRDT state stored as bytes
    content_hash BYTEA,  -- SHA-256 hash for integrity
    blob_ref TEXT,  -- S3 key if content stored externally
    crdt_version BIGINT NOT NULL DEFAULT 0,
    size_bytes BIGINT NOT NULL DEFAULT 0,
    mime_type TEXT NOT NULL DEFAULT 'application/octet-stream',
    deleted_at TIMESTAMPTZ,
    created_at TIMESTAMPTZ NOT NULL DEFAULT now(),
    updated_at TIMESTAMPTZ NOT NULL DEFAULT now()
);

-- Create index on workspace_id for fast document queries by workspace
CREATE INDEX IF NOT EXISTS idx_documents_workspace_id ON documents(workspace_id);

-- Create index on owner_id for fast user document queries
CREATE INDEX IF NOT EXISTS idx_documents_owner_id ON documents(owner_id);

-- Create composite index for workspace + owner queries
CREATE INDEX IF NOT EXISTS idx_documents_workspace_owner ON documents(workspace_id, owner_id);

-- Create index on updated_at for sorting
CREATE INDEX IF NOT EXISTS idx_documents_updated_at ON documents(updated_at DESC);

-- Create index on created_at for document sorting
CREATE INDEX IF NOT EXISTS idx_documents_created_at ON documents(created_at DESC);

-- Create index on content_hash for deduplication
CREATE INDEX IF NOT EXISTS idx_documents_content_hash ON documents(content_hash);
