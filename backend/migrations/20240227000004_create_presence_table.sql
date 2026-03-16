-- Create presence table for "someone is typing..." feature
CREATE TABLE IF NOT EXISTS presence (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    document_id UUID NOT NULL REFERENCES documents(id) ON DELETE CASCADE,
    owner_id UUID NOT NULL REFERENCES users(id) ON DELETE CASCADE,
    is_typing BOOLEAN NOT NULL DEFAULT false,
    cursor_position INTEGER,
    last_active TIMESTAMPTZ NOT NULL DEFAULT now(),
    UNIQUE(document_id, owner_id)
);

-- Create index for fast presence queries by document
CREATE INDEX IF NOT EXISTS idx_presence_document_id ON presence(document_id);

-- Create index for fast presence queries by owner
CREATE INDEX IF NOT EXISTS idx_presence_owner_id ON presence(owner_id);

-- Create index for cleanup of stale presence
CREATE INDEX IF NOT EXISTS idx_presence_last_active ON presence(last_active);
