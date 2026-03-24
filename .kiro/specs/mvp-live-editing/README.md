# MVP: Live Editing Backend (Pure Rust)

## 🎯 Goal
Build a minimal, production-ready backend focused on **live editing** with real-time sync. 100% Pure Rust.

## ✅ What We're Building

### Core Features:
1. **Simple User Registration** (no auth, just input fields)
   - Name, email, country, company
   - Store in PostgreSQL with UUID
   
2. **Live Document Editing**
   - Real-time WebSocket sync
   - CRDT conflict resolution (yrs)
   - "Someone is typing..." presence
   
3. **Offline-First Support**
   - Local SQLite cache for offline editing
   - Automatic sync when back online
   - Conflict-free merge with CRDT
   - Works without internet connection
   
4. **Fast Data Access**
   - PostgreSQL for cloud storage (Aiven)
   - SQLite for local cache
   - Optimized queries
   - Sub-100ms reads

### What We're Skipping (For Now):
- ❌ Authentication/passwords
- ❌ Email verification
- ❌ SMS/phone auth
- ❌ Complex infrastructure (Vault, S3, Kubernetes)

## 🦀 100% Pure Rust Stack

- **Web Server**: Axum 0.8.x
- **Async Runtime**: Tokio 1.42+
- **Database**: sqlx (PostgreSQL)
- **WebSocket**: tokio-tungstenite
- **CRDT**: yrs (Yjs Rust port)
- **Serialization**: serde + serde_json
- **TLS**: rustls
- **UUID**: uuid

## 🚀 Quick Start

```bash
# 1. Copy environment variables
cp .env.example .env

# 2. Install Rust (if not installed)
curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh

# 3. Run database migrations
cargo install sqlx-cli
sqlx migrate run

# 4. Start the server
cargo run --release

# Server runs on http://localhost:3000
```

## 📁 Project Structure

```
backend/
├── Cargo.toml
├── .env
├── migrations/          # Database migrations
├── src/
│   ├── main.rs         # Entry point
│   ├── config.rs       # Environment config
│   ├── db.rs           # PostgreSQL connection
│   ├── models/         # Data models
│   │   ├── user.rs
│   │   └── document.rs
│   ├── routes/         # API endpoints
│   │   ├── users.rs
│   │   ├── documents.rs
│   │   └── websocket.rs
│   ├── crdt/           # CRDT sync engine
│   │   ├── sync.rs
│   │   └── presence.rs
│   └── error.rs        # Error handling
```

## 🔌 API Endpoints

### User Management (No Auth)
```
POST   /api/users              # Create user (name, email, country, company)
GET    /api/users/:id          # Get user info
PUT    /api/users/:id          # Update user info
```

### Documents
```
POST   /api/documents          # Create document
GET    /api/documents/:id      # Get document
PUT    /api/documents/:id      # Update document
DELETE /api/documents/:id      # Delete document
GET    /api/documents          # List user's documents
```

### Live Editing
```
WS     /ws/:document_id        # WebSocket for real-time sync
```

## 📊 Database Schema

### PostgreSQL (Cloud Storage)
```sql
-- Users (no passwords, just info)
CREATE TABLE users (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    name TEXT NOT NULL,
    email TEXT NOT NULL UNIQUE,
    country_code TEXT NOT NULL,
    company_name TEXT NOT NULL,
    created_at TIMESTAMPTZ NOT NULL DEFAULT now(),
    updated_at TIMESTAMPTZ NOT NULL DEFAULT now()
);

-- Documents
CREATE TABLE documents (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    user_id UUID NOT NULL REFERENCES users(id),
    title TEXT NOT NULL,
    content BYTEA,  -- Store content as bytes (CRDT state)
    crdt_version BIGINT NOT NULL DEFAULT 0,
    created_at TIMESTAMPTZ NOT NULL DEFAULT now(),
    updated_at TIMESTAMPTZ NOT NULL DEFAULT now()
);

-- Presence (who's editing what)
CREATE TABLE presence (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    document_id UUID NOT NULL REFERENCES documents(id),
    user_id UUID NOT NULL REFERENCES users(id),
    is_typing BOOLEAN NOT NULL DEFAULT false,
    cursor_position INTEGER,
    last_active TIMESTAMPTZ NOT NULL DEFAULT now(),
    UNIQUE(document_id, user_id)
);
```

### SQLite (Local Cache for Offline)
```sql
-- Local document cache
CREATE TABLE local_documents (
    id TEXT PRIMARY KEY,  -- UUID as string
    user_id TEXT NOT NULL,
    title TEXT NOT NULL,
    content BLOB,  -- CRDT state
    crdt_version INTEGER NOT NULL DEFAULT 0,
    is_synced BOOLEAN NOT NULL DEFAULT 0,  -- 0 = pending sync, 1 = synced
    last_modified INTEGER NOT NULL,  -- Unix timestamp
    created_at INTEGER NOT NULL
);

-- Sync queue (pending changes to upload)
CREATE TABLE sync_queue (
    id INTEGER PRIMARY KEY AUTOINCREMENT,
    document_id TEXT NOT NULL,
    operation TEXT NOT NULL,  -- 'create', 'update', 'delete'
    payload BLOB,  -- CRDT delta
    created_at INTEGER NOT NULL,
    retry_count INTEGER NOT NULL DEFAULT 0
);

CREATE INDEX idx_sync_queue_created ON sync_queue(created_at);
CREATE INDEX idx_local_docs_synced ON local_documents(is_synced);
```

## 🔄 WebSocket Protocol

### Client → Server
```json
{
  "type": "join",
  "document_id": "uuid",
  "user_id": "uuid"
}

{
  "type": "edit",
  "document_id": "uuid",
  "user_id": "uuid",
  "delta": "base64_encoded_crdt_update"
}

{
  "type": "presence",
  "document_id": "uuid",
  "user_id": "uuid",
  "is_typing": true,
  "cursor_position": 42
}
```

### Server → Client
```json
{
  "type": "sync",
  "document_id": "uuid",
  "delta": "base64_encoded_crdt_update",
  "version": 123
}

{
  "type": "presence",
  "user_id": "uuid",
  "user_name": "John Doe",
  "is_typing": true,
  "cursor_position": 42
}
```

## 🎯 Next Steps

1. **Phase 1**: Basic setup + user registration (Tasks 1-3)
2. **Phase 2**: Document CRUD + PostgreSQL storage (Tasks 4-6)
3. **Phase 3**: WebSocket + CRDT live editing (Tasks 7-10)
4. **Phase 4**: Presence system + optimization (Tasks 11-12)

See `tasks.md` for detailed implementation plan.
