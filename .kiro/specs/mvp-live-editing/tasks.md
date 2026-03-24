# Implementation Tasks: MVP Live Editing Backend

## Overview
Ultra-simplified, pure Rust backend focused on live editing with real-time sync. No authentication, just core features.

## Tasks

- [ ] 1. Project Setup and Configuration
  - [ ] 1.1 Initialize Cargo project
    - Create new Cargo project: `cargo init --name backend`
    - Add dependencies to `Cargo.toml`: tokio, axum, sqlx, serde, uuid, yrs, tower-http
    - Set up workspace structure
  
  - [ ] 1.2 Create environment configuration
    - Create `.env` file with Aiven PostgreSQL credentials
    - Create `src/config.rs` to load environment variables
    - Use `dotenvy` crate for .env loading
  
  - [ ] 1.3 Set up PostgreSQL connection
    - Create `src/db.rs` with sqlx connection pool
    - Configure SSL mode for Aiven
    - Test connection with health check query
    - Connection string: `postgresql://username:password@host:port/database?sslmode=require`

- [ ] 2. Database Schema and Migrations
  - [ ] 2.1 Install sqlx-cli
    - Run: `cargo install sqlx-cli --no-default-features --features postgres`
  
  - [ ] 2.2 Create users table migration
    - Create migration: `sqlx migrate add create_users_table`
    - Define schema: id (UUID), name, email, country_code, company_name, timestamps
    - Add unique constraint on email
  
  - [ ] 2.3 Create documents table migration
    - Create migration: `sqlx migrate add create_documents_table`
    - Define schema: id (UUID), user_id (FK), title, content (BYTEA), crdt_version, timestamps
    - Add index on user_id for fast queries
  
  - [ ] 2.4 Create presence table migration
    - Create migration: `sqlx migrate add create_presence_table`
    - Define schema: id (UUID), document_id (FK), user_id (FK), is_typing, cursor_position, last_active
    - Add unique constraint on (document_id, user_id)
  
  - [ ] 2.5 Run migrations
    - Execute: `sqlx migrate run`
    - Verify tables created in Aiven dashboard

- [ ] 3. Data Models and Error Handling
  - [ ] 3.1 Create user model
    - Create `src/models/user.rs`
    - Define `User` struct with sqlx derives
    - Implement `CreateUserRequest` and `UpdateUserRequest` DTOs
  
  - [ ] 3.2 Create document model
    - Create `src/models/document.rs`
    - Define `Document` struct with sqlx derives
    - Implement `CreateDocumentRequest` and `UpdateDocumentRequest` DTOs
  
  - [ ] 3.3 Create presence model
    - Create `src/models/presence.rs`
    - Define `Presence` struct with sqlx derives
    - Implement `PresenceUpdate` DTO
  
  - [ ] 3.4 Implement error handling
    - Create `src/error.rs` with custom error types
    - Use `thiserror` crate for error derives
    - Implement `IntoResponse` for API error responses

- [ ] 4. User Management API (No Auth)
  - [ ] 4.1 Create user registration endpoint
    - Create `src/routes/users.rs`
    - Implement `POST /api/users` handler
    - Accept: name, email, country_code, company_name
    - No validation, just store in database
    - Return created user with UUID
  
  - [ ] 4.2 Create get user endpoint
    - Implement `GET /api/users/:id` handler
    - Query user by UUID from database
    - Return user info as JSON
  
  - [ ] 4.3 Create update user endpoint
    - Implement `PUT /api/users/:id` handler
    - Update user fields in database
    - Return updated user info
  
  - [ ] 4.4 Create list users endpoint (optional)
    - Implement `GET /api/users` handler
    - Return all users (for testing)

- [ ] 5. Document CRUD API
  - [ ] 5.1 Create document creation endpoint
    - Create `src/routes/documents.rs`
    - Implement `POST /api/documents` handler
    - Accept: user_id, title, initial_content (optional)
    - Initialize CRDT document with yrs
    - Store CRDT state as BYTEA in PostgreSQL
    - Return created document with UUID
  
  - [ ] 5.2 Create get document endpoint
    - Implement `GET /api/documents/:id` handler
    - Query document from database
    - Decode CRDT state from BYTEA
    - Return document with content
  
  - [ ] 5.3 Create update document endpoint
    - Implement `PUT /api/documents/:id` handler
    - Update title and metadata (not content - use WebSocket for that)
    - Return updated document
  
  - [ ] 5.4 Create delete document endpoint
    - Implement `DELETE /api/documents/:id` handler
    - Soft delete (set deleted_at timestamp)
    - Return success response
  
  - [ ] 5.5 Create list documents endpoint
    - Implement `GET /api/documents?user_id=uuid` handler
    - Query user's documents from database
    - Return list of documents with metadata

- [ ] 6. CRDT Integration
  - [ ] 6.1 Set up yrs CRDT library
    - Create `src/crdt/sync.rs`
    - Initialize yrs `Doc` for each document
    - Implement encode/decode for CRDT state
  
  - [ ] 6.2 Implement CRDT state management
    - Create in-memory cache of active CRDT documents (DashMap)
    - Load CRDT state from PostgreSQL on first access
    - Keep CRDT docs in memory for active editing sessions
  
  - [ ] 6.3 Implement CRDT merge logic
    - Create `merge_update()` function
    - Apply remote updates to local CRDT state
    - Generate state vector for broadcasting
    - Handle conflicts automatically (CRDT guarantees)
  
  - [ ] 6.4 Implement CRDT persistence
    - Save CRDT state to PostgreSQL after each update
    - Increment crdt_version on each save
    - Use transactions for atomicity

- [ ] 7. WebSocket Connection Management
  - [ ] 7.1 Create WebSocket upgrade handler
    - Create `src/routes/websocket.rs`
    - Implement `GET /ws/:document_id` handler
    - Upgrade HTTP to WebSocket connection
    - Accept user_id as query parameter
  
  - [ ] 7.2 Implement connection registry
    - Create `AppState` with connection tracking
    - Use `DashMap<DocumentId, Vec<ConnectionId>>` for active connections
    - Add connection on WebSocket upgrade
    - Remove connection on disconnect
  
  - [ ] 7.3 Implement WebSocket message handling
    - Parse incoming JSON messages
    - Handle message types: "join", "edit", "presence"
    - Validate message format
    - Route to appropriate handlers
  
  - [ ] 7.4 Implement ping/pong heartbeat
    - Send ping every 30 seconds
    - Close connection if no pong received within 60 seconds
    - Keep connections alive

- [ ] 8. Real-Time Sync Engine
  - [ ] 8.1 Implement document join handler
    - Handle "join" message type
    - Load current CRDT state from database
    - Send full state to joining client
    - Add client to document's subscriber list
  
  - [ ] 8.2 Implement edit handler
    - Handle "edit" message type
    - Decode CRDT delta from base64
    - Merge delta with document's CRDT state
    - Persist updated state to PostgreSQL
    - Broadcast delta to all other connected clients
  
  - [ ] 8.3 Implement broadcast system
    - Create broadcast channels per document (tokio::sync::broadcast)
    - Send updates to all subscribers except sender
    - Handle disconnected clients gracefully
    - Use best-effort delivery
  
  - [ ] 8.4 Implement conflict resolution
    - Let yrs CRDT handle conflicts automatically
    - No manual conflict resolution needed
    - Ensure all clients converge to same state

- [ ] 9. Presence System
  - [ ] 9.1 Implement presence tracking
    - Create `src/crdt/presence.rs`
    - Handle "presence" message type
    - Update presence table in PostgreSQL
    - Track: is_typing, cursor_position, last_active
  
  - [ ] 9.2 Implement presence broadcasting
    - Broadcast presence updates to all document subscribers
    - Include user name and info
    - Debounce updates (max 1 per second per user)
  
  - [ ] 9.3 Implement presence cleanup
    - Remove stale presence entries (last_active > 5 minutes)
    - Run cleanup task every minute
    - Notify clients when users leave

- [ ] 10. Server Setup and Routing
  - [ ] 10.1 Create main server
    - Create `src/main.rs` with Axum router
    - Set up application state (DB pool, CRDT cache, connections)
    - Configure CORS for frontend
    - Add request logging middleware
  
  - [ ] 10.2 Configure routes
    - Mount user routes at `/api/users`
    - Mount document routes at `/api/documents`
    - Mount WebSocket route at `/ws/:document_id`
    - Add health check at `/health`
  
  - [ ] 10.3 Add middleware
    - Add tower-http CORS middleware
    - Add tower-http tracing middleware
    - Add tower-http compression middleware (gzip)
  
  - [ ] 10.4 Start server
    - Bind to `0.0.0.0:3000`
    - Log startup message with URL
    - Handle graceful shutdown

- [ ] 11. Testing and Optimization
  - [ ] 11.1 Test user registration
    - Create test user via POST /api/users
    - Verify user stored in database
    - Test get user endpoint
  
  - [ ] 11.2 Test document creation
    - Create test document via POST /api/documents
    - Verify document stored with CRDT state
    - Test get document endpoint
  
  - [ ] 11.3 Test WebSocket connection
    - Connect to WebSocket endpoint
    - Send join message
    - Verify full state received
  
  - [ ] 11.4 Test live editing
    - Connect two WebSocket clients
    - Send edit from client 1
    - Verify client 2 receives update
    - Test concurrent edits
  
  - [ ] 11.5 Test presence system
    - Send presence updates
    - Verify other clients receive them
    - Test "someone is typing..." indicator
  
  - [ ] 11.6 Test offline mode
    - Disconnect from network
    - Create/edit documents locally
    - Verify stored in SQLite
    - Reconnect and verify sync to cloud
  
  - [ ] 11.7 Optimize database queries
    - Add indexes for common queries
    - Use prepared statements
    - Optimize CRDT state serialization

- [ ] 12. Offline Support Implementation
  - [ ] 12.1 Create SQLite local cache
    - Add rusqlite dependency
    - Create local database schema
    - Implement local_documents and sync_queue tables
  
  - [ ] 12.2 Implement offline document operations
    - Save documents to SQLite when offline
    - Mark as is_synced=false
    - Queue operations in sync_queue
  
  - [ ] 12.3 Implement sync queue processor
    - Background task to process sync_queue
    - Upload pending changes when online
    - Mark documents as synced after successful upload
    - Retry failed uploads with exponential backoff
  
  - [ ] 12.4 Implement conflict resolution
    - Use CRDT to merge offline changes with cloud state
    - Handle concurrent edits from multiple devices
    - Ensure eventual consistency
  
  - [ ] 12.5 Add network status detection
    - Detect when connection is lost
    - Switch to offline mode automatically
    - Detect when connection is restored
    - Trigger sync queue processing

- [ ] 13. Documentation and Deployment
  - [ ] 13.1 Write API documentation
    - Document all endpoints with examples
    - Add request/response schemas
    - Include WebSocket protocol
    - Document offline mode behavior
  
  - [ ] 13.2 Create Docker container
    - Write Dockerfile with multi-stage build
    - Use distroless base image
    - Test container locally
  
  - [ ] 13.3 Write deployment guide
    - Document environment variables
    - Add database migration steps
    - Include troubleshooting tips
    - Add offline mode setup instructions

## Notes

- All code is 100% pure Rust
- No authentication for MVP (add later)
- Focus on live editing performance
- **Offline-first architecture** - works without internet
- Use Aiven PostgreSQL for cloud storage
- Use SQLite for local cache and offline mode
- CRDT ensures conflict-free sync
- Keep it simple and fast
- Each task builds on previous ones
- Test after each major milestone
