# Design Document: Pure Rust Backend Sync System

## Overview

A production-grade Rust backend system for massive-scale (50 PB) real-time document synchronization with local-first architecture. The system provides sub-100ms read latency, WebSocket-based live sync, automatic local cache eviction (1 GB threshold), and zero-credential-exposure security via HashiCorp Vault. Built on Tokio async runtime with Axum web framework, PostgreSQL cloud storage, SQLite local caching, and CRDT-based conflict resolution using yrs.

## Main Algorithm/Workflow

```mermaid
sequenceDiagram
    participant Client as Client Device
    participant Gateway as Axum Gateway
    participant Sync as Sync Engine
    participant CRDT as CRDT Merger
    participant DB as PostgreSQL
    participant S3 as Object Storage
    participant Vault as HashiCorp Vault
    participant Local as SQLite Cache
    
    Client->>Gateway: WebSocket Connect + JWT
    Gateway->>Vault: Request ephemeral DB creds
    Vault-->>Gateway: Temp credentials (1h TTL)
    Gateway->>DB: Connect with temp creds
    
    Client->>Gateway: Document Edit (delta)
    Gateway->>Sync: Process edit
    Sync->>CRDT: Merge with CRDT state
    CRDT-->>Sync: Resolved delta
    Sync->>DB: Persist metadata
    Sync->>S3: Store blob
    Sync->>Gateway: Broadcast to subscribers
    Gateway-->>Client: Delta update
    
    Client->>Local: Store in SQLite cache
    Local->>Local: Check cache size
    alt Cache > 1 GB
        Local->>DB: Verify cloud copy
        Local->>Local: Evict oldest LRU items
    end
```

## Core Interfaces/Types

```rust
use uuid::Uuid;
use serde::{Deserialize, Serialize};
use chrono::{DateTime, Utc};
use std::sync::Arc;
use tokio::sync::{broadcast, RwLock};
use dashmap::DashMap;

// Core document metadata
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Document {
    pub id: Uuid,
    pub workspace_id: Uuid,
    pub owner_id: Uuid,
    pub title: String,
    pub content_hash: Vec<u8>,      // SHA-256
    pub blob_ref: String,            // S3 key
    pub crdt_version: i64,
    pub size_bytes: i64,
    pub mime_type: String,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
    pub deleted_at: Option<DateTime<Utc>>,
}

// CRDT sync message
#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum SyncMessage {
    Delta {
        doc_id: Uuid,
        version: i64,
        update: Vec<u8>,        // yrs encoded update
        author_id: Uuid,
    },
    Presence(PresenceInfo),
    Ack { sequence: u64 },
}

// Real-time presence
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PresenceInfo {
    pub user_id: Uuid,
    pub user_name: String,
    pub doc_id: Uuid,
    pub cursor_position: Option<usize>,
    pub is_typing: bool,
    pub last_active: DateTime<Utc>,
}

// Local cache entry
#[derive(Debug, Clone)]
pub struct CacheEntry {
    pub id: Uuid,
    pub blob_path: Option<String>,
    pub size_bytes: u64,
    pub cloud_version: i64,
    pub cloud_checksum: Vec<u8>,
    pub is_synced: bool,
    pub evicted: bool,
    pub last_accessed_at: DateTime<Utc>,
}

// Application state
#[derive(Clone)]
pub struct AppState {
    pub db_pool: sqlx::PgPool,
    pub s3_client: aws_sdk_s3::Client,
    pub vault_client: Arc<vaultrs::client::VaultClient>,
    pub doc_channels: Arc<DashMap<Uuid, broadcast::Sender<SyncMessage>>>,
    pub presence: Arc<DashMap<Uuid, Vec<PresenceInfo>>>,
    pub crdt_docs: Arc<DashMap<Uuid, Arc<RwLock<yrs::Doc>>>>,
}

// Configuration
#[derive(Debug, Clone)]
pub struct CacheConfig {
    pub max_local_bytes: u64,       // Default: 1 GB
    pub eviction_batch_size: usize, // Default: 100
    pub lru_policy: EvictionPolicy,
}

#[derive(Debug, Clone)]
pub enum EvictionPolicy {
    LRU,
    LFU,
    FIFO,
}

// Vault credentials
#[derive(Debug, Clone)]
pub struct DatabaseCredentials {
    pub username: String,
    pub password: String,
    pub ttl: u64,
    pub issued_at: DateTime<Utc>,
}
```

## Key Functions with Formal Specifications

### Function 1: enforce_local_cache_limit()

```rust
async fn enforce_local_cache_limit(
    db: &sqlx::SqlitePool,
    config: &CacheConfig,
) -> Result<u64, CacheError>
```

**Preconditions:**
- `db` is a valid, open SQLite connection pool
- `config.max_local_bytes` is positive (> 0)
- `config.eviction_batch_size` is positive (> 0)
- SQLite database contains `local_cache` table with required schema

**Postconditions:**
- Returns total bytes freed (≥ 0)
- If total cache size ≤ max_local_bytes: returns 0, no eviction occurs
- If eviction occurs: total cache size after eviction ≤ max_local_bytes
- Only evicts entries where `is_synced = true` AND cloud verification succeeds
- Metadata rows preserved, only blob files deleted
- `evicted` flag set to `true` for evicted entries
- `last_accessed_at` ordering preserved (LRU policy)

**Loop Invariants:**
- For each iteration: `freed_bytes` ≤ sum of all processed item sizes
- All evicted items have verified cloud copies
- Sync queue items (is_synced = false) are never evicted
- Database consistency maintained throughout

### Function 2: handle_websocket_connection()

```rust
async fn handle_websocket_connection(
    socket: WebSocket,
    state: Arc<AppState>,
    auth_token: String,
) -> Result<(), SyncError>
```

**Preconditions:**
- `socket` is a valid, upgraded WebSocket connection
- `state` contains initialized db_pool, doc_channels, presence maps
- `auth_token` is a non-empty JWT string

**Postconditions:**
- If auth fails: socket closed with 401 status, error returned
- If auth succeeds: user subscribed to document channels
- On disconnect: user removed from presence map
- All received deltas are persisted to database before broadcast
- Message ordering preserved per document (FIFO)
- Heartbeat maintained (ping/pong every 30s)

**Loop Invariants:**
- Connection remains in presence map while loop active
- All processed messages have valid sequence numbers
- CRDT state remains consistent across all subscribers
- No message loss during broadcast (best-effort delivery)

### Function 3: merge_crdt_update()

```rust
async fn merge_crdt_update(
    doc: &Arc<RwLock<yrs::Doc>>,
    remote_update: &[u8],
    author_id: Uuid,
) -> Result<Vec<u8>, CRDTError>
```

**Preconditions:**
- `doc` is a valid yrs::Doc instance
- `remote_update` is a valid yrs-encoded update (non-empty)
- `author_id` is a valid UUID

**Postconditions:**
- Returns merged state vector as encoded update
- CRDT document state reflects merged changes
- Merge is commutative: order of updates doesn't affect final state
- No data loss: all operations from remote_update are applied
- Idempotent: applying same update multiple times has no additional effect

**Loop Invariants:** N/A (no explicit loops, yrs handles internal iteration)

### Function 4: get_ephemeral_db_credentials()

```rust
async fn get_ephemeral_db_credentials(
    vault: &vaultrs::client::VaultClient,
    role: &str,
) -> Result<DatabaseCredentials, VaultError>
```

**Preconditions:**
- `vault` is authenticated and connected to Vault server
- `role` is a valid database role name configured in Vault
- Vault database secrets engine is mounted and configured
- Network connectivity to Vault server exists

**Postconditions:**
- Returns temporary credentials with TTL ≤ 3600 seconds (1 hour)
- Credentials are unique (never reused)
- Credentials are valid for PostgreSQL SCRAM-SHA-256 authentication
- Vault automatically revokes credentials after TTL expires
- If Vault unavailable: returns error, no fallback to static credentials

**Loop Invariants:** N/A (single API call)

### Function 5: verify_cloud_copy()

```rust
async fn verify_cloud_copy(
    s3: &aws_sdk_s3::Client,
    db: &sqlx::PgPool,
    entry: &CacheEntry,
) -> Result<bool, VerificationError>
```

**Preconditions:**
- `s3` is a valid, authenticated S3 client
- `db` is a valid PostgreSQL connection pool
- `entry.cloud_checksum` is non-empty SHA-256 hash
- `entry.cloud_version` is positive integer

**Postconditions:**
- Returns `true` if and only if:
  - S3 object exists at expected key
  - S3 object ETag/checksum matches `entry.cloud_checksum`
  - PostgreSQL metadata version matches `entry.cloud_version`
  - S3 object size matches `entry.size_bytes`
- Returns `false` if any verification fails (safe to retry)
- Throws error only on network/auth failures (not verification mismatches)
- No side effects: read-only operation

**Loop Invariants:** N/A (parallel verification checks)

## Algorithmic Pseudocode

### Main Processing Algorithm: WebSocket Message Handler

```rust
// ALGORITHM: handle_websocket_message
// INPUT: message (WebSocket message), state (AppState), user_id (Uuid)
// OUTPUT: Result<(), SyncError>

async fn handle_websocket_message(
    message: Message,
    state: Arc<AppState>,
    user_id: Uuid,
) -> Result<(), SyncError> {
    // ASSERT: state.db_pool is connected
    // ASSERT: user_id is authenticated
    
    match message {
        Message::Text(text) => {
            // Step 1: Deserialize and validate
            let sync_msg: SyncMessage = serde_json::from_str(&text)
                .map_err(|e| SyncError::InvalidMessage(e.to_string()))?;
            
            match sync_msg {
                SyncMessage::Delta { doc_id, version, update, author_id } => {
                    // Step 2: Acquire CRDT document lock
                    let doc = state.crdt_docs
                        .entry(doc_id)
                        .or_insert_with(|| Arc::new(RwLock::new(yrs::Doc::new())));
                    
                    // Step 3: Apply CRDT merge (conflict-free)
                    let merged_update = merge_crdt_update(&doc, &update, author_id).await?;
                    
                    // Step 4: Persist to PostgreSQL + S3
                    // INVARIANT: Always persist before broadcast
                    let revision_id = persist_revision(
                        &state.db_pool,
                        &state.s3_client,
                        doc_id,
                        version,
                        &merged_update,
                        author_id,
                    ).await?;
                    
                    // Step 5: Broadcast to all subscribers
                    if let Some(tx) = state.doc_channels.get(&doc_id) {
                        let broadcast_msg = SyncMessage::Delta {
                            doc_id,
                            version: version + 1,
                            update: merged_update,
                            author_id,
                        };
                        
                        // Best-effort broadcast (ignore disconnected clients)
                        let _ = tx.send(broadcast_msg);
                    }
                    
                    // Step 6: Update presence timestamp
                    update_presence_timestamp(&state.presence, user_id, doc_id).await;
                }
                
                SyncMessage::Presence(info) => {
                    // Broadcast presence update
                    broadcast_presence(&state, info).await?;
                }
                
                SyncMessage::Ack { sequence } => {
                    // Client acknowledgment (for QoS tracking)
                    tracing::debug!(user_id = %user_id, sequence, "Received ack");
                }
            }
        }
        
        Message::Ping(data) => {
            // Heartbeat response (handled by axum automatically)
            return Ok(());
        }
        
        Message::Close(_) => {
            // Cleanup: remove from presence
            cleanup_user_presence(&state.presence, user_id).await;
            return Err(SyncError::ConnectionClosed);
        }
        
        _ => {
            return Err(SyncError::UnsupportedMessageType);
        }
    }
    
    // ASSERT: All state mutations are atomic
    // ASSERT: No partial updates visible to other clients
    Ok(())
}
```

**Preconditions:**
- WebSocket connection is authenticated and active
- state contains valid database connections and CRDT documents
- user_id corresponds to authenticated session

**Postconditions:**
- All deltas are persisted before broadcast (durability)
- CRDT state is consistent across all replicas
- Presence information is up-to-date
- Connection cleanup on close/error

**Loop Invariants:**
- Message processing is atomic per message
- No interleaving of updates for same document
- Broadcast ordering matches persistence ordering

### Cache Eviction Algorithm

```rust
// ALGORITHM: enforce_local_cache_limit
// INPUT: db (SqlitePool), config (CacheConfig)
// OUTPUT: Result<u64, CacheError> (bytes freed)

async fn enforce_local_cache_limit(
    db: &sqlx::SqlitePool,
    config: &CacheConfig,
) -> Result<u64, CacheError> {
    // ASSERT: config.max_local_bytes > 0
    
    // Step 1: Calculate current total size
    let total_size: u64 = sqlx::query_scalar!(
        "SELECT COALESCE(SUM(size_bytes), 0) FROM local_cache WHERE blob_path IS NOT NULL"
    )
    .fetch_one(db)
    .await?;
    
    // Early exit if under threshold
    if total_size <= config.max_local_bytes {
        return Ok(0);
    }
    
    // Step 2: Calculate target bytes to free
    let target_free = total_size - config.max_local_bytes;
    let mut freed: u64 = 0;
    
    // Step 3: Fetch eviction candidates (LRU, synced only)
    let candidates = sqlx::query_as!(
        CacheEntry,
        r#"
        SELECT id, blob_path, size_bytes, cloud_version, cloud_checksum,
               is_synced, evicted, last_accessed_at
        FROM local_cache
        WHERE is_synced = true AND blob_path IS NOT NULL
        ORDER BY last_accessed_at ASC
        LIMIT ?
        "#,
        config.eviction_batch_size
    )
    .fetch_all(db)
    .await?;
    
    // Step 4: Evict with cloud verification
    // INVARIANT: All previously evicted items had verified cloud copies
    for item in candidates {
        // CRITICAL: Verify cloud copy before local deletion
        let cloud_verified = verify_cloud_copy_exists(
            &item.cloud_checksum,
            item.cloud_version,
        ).await?;
        
        if cloud_verified {
            // Delete local blob file
            if let Some(path) = &item.blob_path {
                tokio::fs::remove_file(path).await.ok(); // Ignore file-not-found
            }
            
            // Update database: mark as evicted, clear blob_path
            sqlx::query!(
                r#"
                UPDATE local_cache
                SET blob_path = NULL, evicted = true
                WHERE id = ?
                "#,
                item.id
            )
            .execute(db)
            .await?;
            
            freed += item.size_bytes;
            
            // Stop if target reached
            if freed >= target_free {
                break;
            }
        }
        // INVARIANT: If cloud verification fails, skip item (safety first)
    }
    
    // ASSERT: freed <= sum of all candidate sizes
    // ASSERT: All evicted items have cloud_verified = true
    Ok(freed)
}
```

**Preconditions:**
- SQLite database is open and contains local_cache table
- config.max_local_bytes > 0
- Cloud storage is accessible for verification

**Postconditions:**
- Total cache size ≤ max_local_bytes (or best effort if insufficient synced items)
- Only synced items with verified cloud copies are evicted
- Metadata preserved for all evicted items
- Returns total bytes freed

**Loop Invariants:**
- freed ≤ sum of processed item sizes
- All evicted items have verified cloud copies
- Unsynced items never evicted
- Database consistency maintained

### CRDT Merge Algorithm

```rust
// ALGORITHM: merge_crdt_update
// INPUT: doc (yrs::Doc), remote_update (bytes), author_id (Uuid)
// OUTPUT: Result<Vec<u8>, CRDTError> (merged state vector)

async fn merge_crdt_update(
    doc: &Arc<RwLock<yrs::Doc>>,
    remote_update: &[u8],
    author_id: Uuid,
) -> Result<Vec<u8>, CRDTError> {
    // ASSERT: remote_update is valid yrs-encoded data
    
    // Step 1: Decode remote update
    let update = yrs::updates::decoder::Decode::decode_v1(remote_update)
        .map_err(|e| CRDTError::InvalidUpdate(e.to_string()))?;
    
    // Step 2: Acquire write lock on CRDT document
    let mut doc_guard = doc.write().await;
    
    // Step 3: Apply update (conflict-free merge)
    // INVARIANT: Merge is commutative and idempotent
    let mut txn = doc_guard.transact_mut();
    txn.apply_update(update)
        .map_err(|e| CRDTError::MergeFailed(e.to_string()))?;
    
    // Step 4: Extract merged state vector
    let state_vector = txn.encode_state_as_update_v1(&yrs::StateVector::default());
    
    drop(txn);
    drop(doc_guard);
    
    // ASSERT: state_vector contains all operations from remote_update
    // ASSERT: Applying same update again would be no-op
    Ok(state_vector)
}
```

**Preconditions:**
- doc is a valid yrs::Doc instance
- remote_update is yrs-encoded binary data
- RwLock is not poisoned

**Postconditions:**
- Returns merged state vector encoding all operations
- CRDT document reflects merged changes
- Merge is commutative: order-independent
- Idempotent: duplicate updates have no effect

**Loop Invariants:** N/A (yrs library handles internal iteration)

### Vault Credential Rotation Algorithm

```rust
// ALGORITHM: get_ephemeral_db_credentials
// INPUT: vault (VaultClient), role (string)
// OUTPUT: Result<DatabaseCredentials, VaultError>

async fn get_ephemeral_db_credentials(
    vault: &vaultrs::client::VaultClient,
    role: &str,
) -> Result<DatabaseCredentials, VaultError> {
    // ASSERT: vault is authenticated
    // ASSERT: role exists in Vault database config
    
    // Step 1: Request temporary credentials from Vault
    let creds = vaultrs::database::roles::creds(
        vault,
        "database",  // mount path
        role,        // e.g., "app-readonly" or "app-writer"
    )
    .await
    .map_err(|e| VaultError::RequestFailed(e.to_string()))?;
    
    // Step 2: Validate credential properties
    if creds.username.is_empty() || creds.password.is_empty() {
        return Err(VaultError::InvalidCredentials);
    }
    
    // Step 3: Enforce TTL limits (max 1 hour)
    let ttl = creds.lease_duration.min(3600);
    
    // Step 4: Return structured credentials
    Ok(DatabaseCredentials {
        username: creds.username,
        password: creds.password,
        ttl,
        issued_at: Utc::now(),
    })
    
    // ASSERT: Credentials are unique (never reused)
    // ASSERT: Vault will auto-revoke after TTL
    // POSTCONDITION: No static credentials ever used
}
```

**Preconditions:**
- Vault client is authenticated and connected
- Database secrets engine is configured
- Role has appropriate PostgreSQL permissions

**Postconditions:**
- Returns temporary credentials with TTL ≤ 1 hour
- Credentials are unique per request
- Vault automatically revokes after TTL
- No fallback to static credentials on failure

**Loop Invariants:** N/A (single API call)

## Example Usage

```rust
use axum::{
    extract::{ws::WebSocketUpgrade, State},
    routing::get,
    Router,
};
use std::sync::Arc;

// Example 1: Initialize application state
async fn initialize_app_state() -> Result<AppState, Box<dyn std::error::Error>> {
    // Get ephemeral DB credentials from Vault
    let vault_client = create_vault_client().await?;
    let db_creds = get_ephemeral_db_credentials(&vault_client, "app-writer").await?;
    
    // Connect to PostgreSQL with temporary credentials
    let database_url = format!(
        "postgres://{}:{}@localhost/syncdb",
        db_creds.username,
        db_creds.password
    );
    
    let db_pool = sqlx::postgres::PgPoolOptions::new()
        .max_connections(50)
        .acquire_timeout(std::time::Duration::from_secs(3))
        .connect(&database_url)
        .await?;
    
    // Initialize S3 client
    let s3_config = aws_config::load_from_env().await;
    let s3_client = aws_sdk_s3::Client::new(&s3_config);
    
    Ok(AppState {
        db_pool,
        s3_client,
        vault_client: Arc::new(vault_client),
        doc_channels: Arc::new(DashMap::new()),
        presence: Arc::new(DashMap::new()),
        crdt_docs: Arc::new(DashMap::new()),
    })
}

// Example 2: WebSocket endpoint
async fn ws_handler(
    ws: WebSocketUpgrade,
    State(state): State<Arc<AppState>>,
) -> impl axum::response::IntoResponse {
    ws.max_message_size(2 * 1024 * 1024)  // 2 MB limit
      .on_upgrade(move |socket| handle_websocket_connection(socket, state, "jwt_token".to_string()))
}

// Example 3: Local cache eviction (client-side)
async fn maintain_local_cache() -> Result<(), CacheError> {
    let db = sqlx::SqlitePool::connect("sqlite://local_cache.db").await?;
    
    let config = CacheConfig {
        max_local_bytes: 1_073_741_824,  // 1 GB
        eviction_batch_size: 100,
        lru_policy: EvictionPolicy::LRU,
    };
    
    // Run periodically (e.g., every 5 minutes)
    loop {
        let freed = enforce_local_cache_limit(&db, &config).await?;
        if freed > 0 {
            tracing::info!("Evicted {} bytes from local cache", freed);
        }
        tokio::time::sleep(std::time::Duration::from_secs(300)).await;
    }
}

// Example 4: CRDT document editing
async fn edit_document(
    state: &AppState,
    doc_id: Uuid,
    user_id: Uuid,
    text_insert: &str,
    position: u32,
) -> Result<(), CRDTError> {
    // Get or create CRDT document
    let doc = state.crdt_docs
        .entry(doc_id)
        .or_insert_with(|| Arc::new(RwLock::new(yrs::Doc::new())));
    
    // Apply local edit
    let mut doc_guard = doc.write().await;
    let text = doc_guard.get_or_insert_text("content");
    let mut txn = doc_guard.transact_mut();
    text.insert(&mut txn, position, text_insert);
    
    // Extract update to broadcast
    let update = txn.encode_state_as_update_v1(&yrs::StateVector::default());
    drop(txn);
    drop(doc_guard);
    
    // Broadcast to other clients
    if let Some(tx) = state.doc_channels.get(&doc_id) {
        let msg = SyncMessage::Delta {
            doc_id,
            version: 1,  // Increment from current version
            update,
            author_id: user_id,
        };
        let _ = tx.send(msg);
    }
    
    Ok(())
}

// Example 5: Complete server setup
#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    // Initialize tracing
    tracing_subscriber::fmt::init();
    
    // Create application state
    let state = Arc::new(initialize_app_state().await?);
    
    // Build router
    let app = Router::new()
        .route("/ws", get(ws_handler))
        .route("/health", get(|| async { "OK" }))
        .with_state(state.clone());
    
    // Start credential rotation background task
    let state_clone = state.clone();
    tokio::spawn(async move {
        rotate_credentials_periodically(state_clone).await;
    });
    
    // Start server
    let listener = tokio::net::TcpListener::bind("0.0.0.0:3000").await?;
    tracing::info!("Server listening on {}", listener.local_addr()?);
    
    axum::serve(listener, app).await?;
    
    Ok(())
}
```

## Correctness Properties

*A property is a characteristic or behavior that should hold true across all valid executions of a system—essentially, a formal statement about what the system should do. Properties serve as the bridge between human-readable specifications and machine-verifiable correctness guarantees.*

### Property 1: Cache Size Invariant

*For any* time after eviction completes, the total cache size SHALL be at or below the maximum threshold, OR all remaining items SHALL be unsynced (cannot be safely evicted).

**Validates: Requirements 2.2, 2.5**

### Property 2: Cloud Verification Safety

*For any* cache entry being evicted, cloud verification SHALL succeed before the local blob is deleted, ensuring no data loss.

**Validates: Requirements 2.3, 7.3**

### Property 3: CRDT Convergence

*For any* two replicas that receive the same set of CRDT updates (regardless of order), both SHALL converge to identical final states.

**Validates: Requirements 1.4, 5.3**

### Property 4: CRDT Idempotence

*For any* CRDT update, applying it multiple times SHALL produce the same result as applying it once.

**Validates: Requirement 5.4**

### Property 5: No Static Credentials

*For any* database connection, the credentials SHALL be issued by Vault with a TTL of at most 3600 seconds, never using hardcoded passwords.

**Validates: Requirements 3.1, 3.2**

### Property 6: Persist-Before-Broadcast Ordering

*For any* document delta, persistence to cloud storage SHALL complete before broadcasting to subscribers, ensuring durability.

**Validates: Requirements 1.2, 11.1**

### Property 7: Presence Consistency

*For any* active WebSocket connection to a document, the user SHALL appear in the presence map for that document.

**Validates: Requirements 4.4, 8.1**

### Property 8: Eviction LRU Ordering

*For any* sequence of evicted cache entries, they SHALL be ordered by last_accessed_at timestamp (oldest first).

**Validates: Requirements 2.2, 7.1**

### Property 9: Sync Queue Protection

*For any* cache entry where is_synced is false, it SHALL NOT be evicted regardless of cache size.

**Validates: Requirements 2.4, 7.2**

### Property 10: Local Cache Read Latency

*For any* document read from local cache, the operation SHALL complete within 10ms at p95.

**Validates: Requirements 2.1, 9.1**

### Property 11: CRDT Merge Latency

*For any* CRDT delta merge operation, it SHALL complete within 20ms at p99.

**Validates: Requirements 1.1, 9.4**

### Property 12: WebSocket Heartbeat

*For any* active WebSocket connection, ping messages SHALL be sent at intervals not exceeding 30 seconds.

**Validates: Requirement 4.3**

### Property 13: JWT Authentication Enforcement

*For any* WebSocket connection attempt, a valid JWT token SHALL be required, and invalid tokens SHALL result in connection rejection.

**Validates: Requirements 4.1, 12.1, 12.2**

### Property 14: Checksum Integrity Round-Trip

*For any* blob stored to S3, retrieving it SHALL yield a checksum that matches the originally computed SHA-256 hash.

**Validates: Requirements 6.3, 11.3, 11.4**

### Property 15: Version Monotonicity

*For any* document, each new revision SHALL have a CRDT version number strictly greater than the previous version.

**Validates: Requirement 6.5**

### Property 16: Message FIFO Ordering

*For any* document, messages SHALL be processed in FIFO order, preserving the sequence in which they were received.

**Validates: Requirement 15.1**

### Property 17: Acknowledgment Completeness

*For any* successfully processed WebSocket message, an acknowledgment SHALL be sent to the sender.

**Validates: Requirements 4.5, 15.4**

### Property 18: Compression Threshold

*For any* blob stored to S3, it SHALL be compressed using LZ4, and for any WebSocket payload exceeding 1 KB, it SHALL be compressed before transmission.

**Validates: Requirements 16.1, 16.2**

### Property 19: Rate Limit Enforcement

*For any* WebSocket connection, the system SHALL enforce a rate limit of 1,000 requests per minute, returning 429 status when exceeded.

**Validates: Requirement 17.1**

### Property 20: Soft Delete Preservation

*For any* document deletion, the deleted_at timestamp SHALL be set and the document data SHALL remain in storage (soft delete).

**Validates: Requirement 6.4**

### Property 21: Eviction Metadata Preservation

*For any* evicted cache entry, the metadata SHALL be preserved in the database with the evicted flag set to true.

**Validates: Requirement 2.6**

### Property 22: Presence Cleanup Timeliness

*For any* disconnected user, they SHALL be removed from all presence maps within 5 seconds.

**Validates: Requirement 8.4**

### Property 23: Broadcast Best-Effort Delivery

*For any* delta broadcast, disconnected clients SHALL be skipped without blocking delivery to active clients.

**Validates: Requirement 15.5**

### Property 24: Transaction Atomicity

*For any* database operation, all updates SHALL be atomic with no partial updates visible to concurrent readers.

**Validates: Requirement 11.5**

### Property 25: Structured Logging with Correlation

*For any* operation, structured logs SHALL include correlation IDs for tracing across service boundaries.

**Validates: Requirement 14.1**

### Property 26: Error Context Completeness

*For any* error that occurs, the log entry SHALL include full context including user_id, doc_id, and stack trace.

**Validates: Requirement 14.4**

### Property 27: Blob Size Conditional Storage

*For any* document blob exceeding 1 KB, it SHALL be stored in S3 object storage rather than inline in PostgreSQL.

**Validates: Requirement 6.2**

### Property 28: Content-Addressable Deduplication

*For any* two blobs with identical content, they SHALL result in a single stored object using content-addressable storage.

**Validates: Requirement 16.5**

### Property 29: Authorization Verification

*For any* document access request, the system SHALL verify the requesting user has permission before returning the document.

**Validates: Requirement 12.4**

### Property 30: Eviction Candidate Filtering

*For any* eviction query, only entries with is_synced=true SHALL be returned as candidates.

**Validates: Requirements 2.4, 7.2**


## Architecture Diagrams

### System Architecture

```mermaid
graph TB
    subgraph "Client Layer"
        Desktop[Desktop App<br/>egui/Tauri]
        Mobile[Mobile App<br/>iOS/Android Future]
        Web[Web Client<br/>WASM Future]
    end
    
    subgraph "Local Storage Layer"
        SQLite[(SQLite Cache<br/>≤1 GB)]
        JSON[JSON Snapshots<br/>LZ4 Compressed]
        Eviction[Eviction Manager<br/>LRU Policy]
    end
    
    subgraph "Gateway Layer"
        Axum[Axum HTTP/WS<br/>Tokio Runtime]
        Auth[Auth Middleware<br/>JWT Validation]
        RateLimit[Rate Limiter<br/>Token Bucket]
    end
    
    subgraph "Sync Engine Layer"
        CRDT[CRDT Merger<br/>yrs Library]
        Delta[Delta Compressor<br/>LZ4]
        Presence[Presence Manager<br/>Typing Indicators]
        Broadcast[Message Broadcaster<br/>tokio::broadcast]
    end
    
    subgraph "Storage Layer"
        PG[(PostgreSQL 17+<br/>Metadata)]
        S3[S3 Object Storage<br/>Blobs]
        Search[Tantivy Index<br/>Full-Text Search]
    end
    
    subgraph "Infrastructure Layer"
        Vault[HashiCorp Vault<br/>Ephemeral Creds]
        NATS[NATS Message Bus<br/>Event Fanout]
        Observability[OpenTelemetry<br/>Prometheus/Grafana]
    end
    
    Desktop --> SQLite
    Mobile --> SQLite
    Web --> SQLite
    SQLite --> Eviction
    Eviction --> JSON
    
    Desktop --> Axum
    Mobile --> Axum
    Web --> Axum
    
    Axum --> Auth
    Auth --> RateLimit
    RateLimit --> CRDT
    
    CRDT --> Delta
    Delta --> Presence
    Presence --> Broadcast
    
    Broadcast --> PG
    Broadcast --> S3
    CRDT --> Search
    
    Axum --> Vault
    Vault --> PG
    
    CRDT --> NATS
    NATS --> Observability
    
    style SQLite fill:#e1f5ff
    style PG fill:#e1f5ff
    style S3 fill:#fff4e1
    style Vault fill:#ffe1e1
    style CRDT fill:#e1ffe1
```

### Data Flow: Document Edit

```mermaid
sequenceDiagram
    autonumber
    participant U as User
    participant L as Local Cache
    participant G as Gateway
    participant C as CRDT Engine
    participant D as PostgreSQL
    participant S as S3
    participant B as Broadcast
    participant O as Other Clients
    
    U->>L: Edit document locally
    L->>L: Apply to local CRDT
    L->>G: Send delta via WebSocket
    G->>C: Merge CRDT update
    C->>C: Resolve conflicts
    C->>D: Persist metadata + version
    C->>S: Store blob (if > 1KB)
    C->>B: Broadcast merged delta
    B->>O: Push to subscribers
    O->>O: Apply delta to local CRDT
    D-->>G: Confirm persistence
    G-->>L: Send ACK
    L->>L: Mark as synced
```

### Cache Eviction Flow

```mermaid
flowchart TD
    Start([Periodic Check<br/>Every 5 min]) --> CheckSize{Cache Size<br/>> 1 GB?}
    CheckSize -->|No| End([Sleep])
    CheckSize -->|Yes| CalcTarget[Calculate<br/>bytes to free]
    CalcTarget --> QueryLRU[Query LRU items<br/>WHERE is_synced=true]
    QueryLRU --> LoopStart{More<br/>candidates?}
    LoopStart -->|No| End
    LoopStart -->|Yes| VerifyCloud{Cloud copy<br/>verified?}
    VerifyCloud -->|No| Skip[Skip item<br/>Safety first]
    VerifyCloud -->|Yes| DeleteLocal[Delete local blob]
    DeleteLocal --> UpdateDB[Mark as evicted<br/>Keep metadata]
    UpdateDB --> CheckTarget{Freed enough<br/>bytes?}
    CheckTarget -->|Yes| End
    CheckTarget -->|No| LoopStart
    Skip --> LoopStart
    
    style VerifyCloud fill:#ffe1e1
    style DeleteLocal fill:#fff4e1
    style CheckTarget fill:#e1ffe1
```

### Security Architecture

```mermaid
graph LR
    subgraph "Client (No DB Creds)"
        C[Client App]
        JWT[JWT Token]
    end
    
    subgraph "Backend (No Static Creds)"
        API[Axum API]
        Validate[JWT Validator]
    end
    
    subgraph "Vault (Credential Factory)"
        V[Vault Server]
        DBEngine[Database Engine]
        Lease[Lease Manager<br/>TTL: 1 hour]
    end
    
    subgraph "Database (SCRAM-SHA-256)"
        DB[(PostgreSQL)]
        TempUser[Temporary User<br/>v-app-abc123]
    end
    
    C -->|HTTPS + JWT| API
    API --> Validate
    Validate -->|Valid| API
    API -->|Request Creds| V
    V --> DBEngine
    DBEngine --> Lease
    Lease -->|username + password| API
    API -->|Temp Creds| DB
    DB --> TempUser
    Lease -.->|Auto-revoke after 1h| TempUser
    
    style V fill:#ffe1e1
    style Lease fill:#ffe1e1
    style TempUser fill:#fff4e1
```

## Technology Stack Details

### Core Dependencies (Cargo.toml)

```toml
[workspace]
members = [
    "crates/gateway",
    "crates/sync-engine",
    "crates/storage",
    "crates/local-cache",
    "crates/auth",
    "crates/shared",
]

[workspace.dependencies]
# Async Runtime
tokio = { version = "1.42", features = ["full"] }
tokio-tungstenite = "0.24"

# Web Framework
axum = { version = "0.8", features = ["ws", "macros"] }
tower = "0.5"
tower-http = { version = "0.6", features = ["trace", "cors", "compression-gzip"] }

# Database
sqlx = { version = "0.8", features = ["runtime-tokio", "postgres", "sqlite", "uuid", "chrono", "json"] }
sea-orm = { version = "1.1", optional = true }

# CRDT
yrs = "0.21"
# Alternative: automerge = "0.6"

# Serialization
serde = { version = "1.0", features = ["derive"] }
serde_json = "1.0"

# Cloud Storage
aws-sdk-s3 = "1.60"
aws-config = "1.5"

# Security
jsonwebtoken = "9.3"
vaultrs = "0.7"
ring = "0.17"  # Encryption
argon2 = "0.5"  # Password hashing

# Message Bus
async-nats = "0.37"
# Alternative: rdkafka = "0.36"

# Search
tantivy = "0.22"

# Observability
tracing = "0.1"
tracing-subscriber = { version = "0.3", features = ["env-filter", "json"] }
tracing-opentelemetry = "0.27"
opentelemetry = "0.27"
opentelemetry-otlp = "0.27"

# Utilities
uuid = { version = "1.11", features = ["v4", "serde"] }
chrono = { version = "0.4", features = ["serde"] }
dashmap = "6.1"
lz4_flex = "0.11"
thiserror = "2.0"
anyhow = "1.0"
```

### Infrastructure Components

| Component | Technology | Purpose |
|-----------|-----------|---------|
| **Container Runtime** | Docker 27+ | Isolated deployment |
| **Orchestration** | Kubernetes 1.31+ | Auto-scaling, health checks |
| **Service Mesh** | Linkerd / Istio | mTLS, observability |
| **Load Balancer** | Nginx / Envoy | WebSocket-aware routing |
| **CDN** | CloudFront / Cloudflare | Static asset delivery |
| **Monitoring** | Prometheus + Grafana | Metrics dashboards |
| **Logging** | Loki + Promtail | Centralized logs |
| **Tracing** | Jaeger / Tempo | Distributed traces |
| **Secrets** | HashiCorp Vault | Dynamic credentials |
| **CI/CD** | GitHub Actions / GitLab CI | Automated deployment |

## Performance Characteristics

### Latency Targets

| Operation | Target | Measurement |
|-----------|--------|-------------|
| Local cache read | < 10ms | p95 |
| Cloud metadata read | < 100ms | p95 |
| WebSocket message delivery | < 50ms | p95 |
| CRDT merge | < 20ms | p99 |
| Cache eviction check | < 5ms | p95 |
| Vault credential fetch | < 200ms | p95 |

### Throughput Targets

| Metric | Target | Notes |
|--------|--------|-------|
| Concurrent WebSocket connections | 100,000 per instance | With 16 GB RAM |
| Messages per second | 50,000 | Per instance |
| Database writes | 10,000 TPS | With connection pooling |
| S3 uploads | 5,000 per second | Parallel uploads |
| Cache evictions | 1,000 items per batch | Background task |

### Scalability Characteristics

```
Single Instance Limits:
- 100K concurrent WebSocket connections
- 16 GB RAM, 8 vCPU
- 50K messages/sec throughput

Horizontal Scaling:
- Stateless gateway: linear scaling
- CRDT state: sharded by document_id
- PostgreSQL: read replicas + Citus/CockroachDB
- S3: unlimited (AWS managed)

50 PB Data Distribution:
- Hot tier (1%): 500 TB in PostgreSQL + Redis
- Warm tier (9%): 4.5 PB in S3 Standard
- Cold tier (90%): 45 PB in S3 Glacier
```

## Security Implementation Details

### TLS Configuration

```rust
use axum_server::tls_rustls::RustlsConfig;

async fn configure_tls() -> Result<RustlsConfig, Box<dyn std::error::Error>> {
    let config = RustlsConfig::from_pem_file(
        "/certs/fullchain.pem",
        "/certs/privkey.pem",
    )
    .await?;
    
    // Enforce TLS 1.3 only
    // Configured in rustls ServerConfig
    Ok(config)
}
```

### PostgreSQL Connection Security

```rust
use sqlx::postgres::PgConnectOptions;

async fn create_secure_pg_connection(
    creds: &DatabaseCredentials,
) -> Result<sqlx::PgPool, sqlx::Error> {
    let options = PgConnectOptions::new()
        .host("postgres.example.com")
        .port(5432)
        .username(&creds.username)
        .password(&creds.password)
        .database("syncdb")
        .ssl_mode(sqlx::postgres::PgSslMode::Require)
        // Enforce SCRAM-SHA-256
        .application_name("rust-sync-backend");
    
    sqlx::PgPool::connect_with(options).await
}
```

### Application-Level Encryption

```rust
use ring::aead::{Aad, LessSafeKey, Nonce, UnboundKey, AES_256_GCM};
use ring::rand::{SecureRandom, SystemRandom};

pub struct ContentEncryptor {
    key: LessSafeKey,
    rng: SystemRandom,
}

impl ContentEncryptor {
    pub fn new(key_bytes: &[u8; 32]) -> Self {
        let unbound_key = UnboundKey::new(&AES_256_GCM, key_bytes).unwrap();
        let key = LessSafeKey::new(unbound_key);
        Self {
            key,
            rng: SystemRandom::new(),
        }
    }
    
    pub fn encrypt(&self, plaintext: &[u8]) -> Result<Vec<u8>, ring::error::Unspecified> {
        let mut nonce_bytes = [0u8; 12];
        self.rng.fill(&mut nonce_bytes)?;
        let nonce = Nonce::assume_unique_for_key(nonce_bytes);
        
        let mut ciphertext = plaintext.to_vec();
        self.key.seal_in_place_append_tag(nonce, Aad::empty(), &mut ciphertext)?;
        
        // Prepend nonce to ciphertext
        let mut result = nonce_bytes.to_vec();
        result.extend_from_slice(&ciphertext);
        Ok(result)
    }
    
    pub fn decrypt(&self, encrypted: &[u8]) -> Result<Vec<u8>, ring::error::Unspecified> {
        if encrypted.len() < 12 {
            return Err(ring::error::Unspecified);
        }
        
        let (nonce_bytes, ciphertext) = encrypted.split_at(12);
        let nonce = Nonce::assume_unique_for_key(nonce_bytes.try_into().unwrap());
        
        let mut plaintext = ciphertext.to_vec();
        self.key.open_in_place(nonce, Aad::empty(), &mut plaintext)?;
        
        Ok(plaintext)
    }
}
```

### Rate Limiting

```rust
use tower::limit::RateLimitLayer;
use std::time::Duration;

fn create_rate_limiter() -> RateLimitLayer {
    // 1000 requests per minute per connection
    RateLimitLayer::new(1000, Duration::from_secs(60))
}
```

## Error Handling Strategy

### Error Types

```rust
use thiserror::Error;

#[derive(Error, Debug)]
pub enum SyncError {
    #[error("Database error: {0}")]
    Database(#[from] sqlx::Error),
    
    #[error("CRDT merge failed: {0}")]
    CRDTMerge(String),
    
    #[error("Cloud verification failed: {0}")]
    CloudVerification(String),
    
    #[error("Authentication failed: {0}")]
    Auth(String),
    
    #[error("WebSocket connection closed")]
    ConnectionClosed,
    
    #[error("Invalid message format: {0}")]
    InvalidMessage(String),
    
    #[error("Rate limit exceeded")]
    RateLimitExceeded,
    
    #[error("Cache eviction failed: {0}")]
    CacheEviction(String),
}

#[derive(Error, Debug)]
pub enum VaultError {
    #[error("Vault request failed: {0}")]
    RequestFailed(String),
    
    #[error("Invalid credentials received")]
    InvalidCredentials,
    
    #[error("Credential rotation failed: {0}")]
    RotationFailed(String),
}

#[derive(Error, Debug)]
pub enum CRDTError {
    #[error("Invalid update format: {0}")]
    InvalidUpdate(String),
    
    #[error("Merge operation failed: {0}")]
    MergeFailed(String),
    
    #[error("Document not found: {0}")]
    DocumentNotFound(Uuid),
}
```

### Error Recovery Strategies

| Error Type | Recovery Strategy |
|------------|-------------------|
| **Database connection lost** | Exponential backoff retry (max 5 attempts) |
| **Vault unavailable** | Use cached credentials until expiry, alert ops |
| **S3 upload failed** | Queue for retry, persist locally |
| **CRDT merge conflict** | Automatic resolution (CRDT guarantees convergence) |
| **WebSocket disconnect** | Client auto-reconnect with last sequence number |
| **Cache eviction failure** | Skip item, continue with next candidate |
| **Rate limit exceeded** | Return 429, client backs off exponentially |

## Observability Implementation

### Structured Logging

```rust
use tracing::{info, warn, error, instrument};

#[instrument(skip(state), fields(user_id = %user_id, doc_id = %doc_id))]
async fn handle_document_edit(
    state: &AppState,
    user_id: Uuid,
    doc_id: Uuid,
    delta: Vec<u8>,
) -> Result<(), SyncError> {
    info!("Processing document edit");
    
    let start = std::time::Instant::now();
    let result = merge_crdt_update(&state.crdt_docs, &delta, user_id).await;
    let duration = start.elapsed();
    
    match result {
        Ok(_) => {
            info!(duration_ms = duration.as_millis(), "Edit processed successfully");
            Ok(())
        }
        Err(e) => {
            error!(error = %e, duration_ms = duration.as_millis(), "Edit processing failed");
            Err(e.into())
        }
    }
}
```

### Metrics Collection

```rust
use prometheus::{Counter, Histogram, Registry};

pub struct Metrics {
    pub ws_connections: Counter,
    pub messages_processed: Counter,
    pub crdt_merge_duration: Histogram,
    pub cache_evictions: Counter,
    pub db_query_duration: Histogram,
}

impl Metrics {
    pub fn new(registry: &Registry) -> Self {
        let ws_connections = Counter::new("ws_connections_total", "Total WebSocket connections")
            .unwrap();
        registry.register(Box::new(ws_connections.clone())).unwrap();
        
        let messages_processed = Counter::new("messages_processed_total", "Total messages processed")
            .unwrap();
        registry.register(Box::new(messages_processed.clone())).unwrap();
        
        let crdt_merge_duration = Histogram::with_opts(
            prometheus::HistogramOpts::new("crdt_merge_duration_seconds", "CRDT merge duration")
                .buckets(vec![0.001, 0.005, 0.01, 0.025, 0.05, 0.1, 0.25, 0.5, 1.0])
        ).unwrap();
        registry.register(Box::new(crdt_merge_duration.clone())).unwrap();
        
        Self {
            ws_connections,
            messages_processed,
            crdt_merge_duration,
            cache_evictions: Counter::new("cache_evictions_total", "Total cache evictions").unwrap(),
            db_query_duration: Histogram::with_opts(
                prometheus::HistogramOpts::new("db_query_duration_seconds", "Database query duration")
            ).unwrap(),
        }
    }
}
```

### Distributed Tracing

```rust
use opentelemetry::global;
use tracing_subscriber::layer::SubscriberExt;
use tracing_subscriber::util::SubscriberInitExt;

pub fn init_telemetry() -> Result<(), Box<dyn std::error::Error>> {
    let tracer = opentelemetry_otlp::new_pipeline()
        .tracing()
        .with_exporter(opentelemetry_otlp::new_exporter().tonic())
        .install_batch(opentelemetry_sdk::runtime::Tokio)?;
    
    tracing_subscriber::registry()
        .with(tracing_subscriber::EnvFilter::new(
            std::env::var("RUST_LOG").unwrap_or_else(|_| "info".into()),
        ))
        .with(tracing_subscriber::fmt::layer())
        .with(tracing_opentelemetry::layer().with_tracer(tracer))
        .init();
    
    Ok(())
}
```

## Deployment Configuration

### Dockerfile

```dockerfile
# Build stage
FROM rust:1.85-slim AS builder

WORKDIR /app

# Install dependencies
RUN apt-get update && apt-get install -y \
    pkg-config \
    libssl-dev \
    && rm -rf /var/lib/apt/lists/*

# Copy manifests
COPY Cargo.toml Cargo.lock ./
COPY crates ./crates

# Build release binary
RUN cargo build --release --bin gateway

# Runtime stage (distroless for minimal attack surface)
FROM gcr.io/distroless/cc-debian12

COPY --from=builder /app/target/release/gateway /gateway

# Non-root user
USER nonroot:nonroot

EXPOSE 3000

CMD ["/gateway"]
```

### Kubernetes Deployment

```yaml
apiVersion: apps/v1
kind: Deployment
metadata:
  name: rust-sync-backend
  namespace: production
spec:
  replicas: 3
  strategy:
    type: RollingUpdate
    rollingUpdate:
      maxSurge: 1
      maxUnavailable: 0
  selector:
    matchLabels:
      app: rust-sync-backend
  template:
    metadata:
      labels:
        app: rust-sync-backend
      annotations:
        prometheus.io/scrape: "true"
        prometheus.io/port: "9090"
    spec:
      serviceAccountName: rust-sync-backend
      containers:
      - name: gateway
        image: registry.example.com/rust-sync-backend:v1.0.0
        ports:
        - containerPort: 3000
          name: http
          protocol: TCP
        - containerPort: 9090
          name: metrics
          protocol: TCP
        env:
        - name: RUST_LOG
          value: "info,gateway=debug"
        - name: VAULT_ADDR
          valueFrom:
            secretKeyRef:
              name: vault-config
              key: addr
        - name: VAULT_TOKEN
          valueFrom:
            secretKeyRef:
              name: vault-config
              key: token
        - name: DATABASE_HOST
          value: "postgres-primary.database.svc.cluster.local"
        - name: S3_ENDPOINT
          value: "https://s3.amazonaws.com"
        - name: S3_BUCKET
          value: "sync-backend-blobs"
        resources:
          requests:
            memory: "512Mi"
            cpu: "500m"
          limits:
            memory: "2Gi"
            cpu: "2000m"
        livenessProbe:
          httpGet:
            path: /health
            port: 3000
          initialDelaySeconds: 10
          periodSeconds: 30
        readinessProbe:
          httpGet:
            path: /ready
            port: 3000
          initialDelaySeconds: 5
          periodSeconds: 10
        securityContext:
          runAsNonRoot: true
          runAsUser: 65532
          allowPrivilegeEscalation: false
          readOnlyRootFilesystem: true
          capabilities:
            drop:
            - ALL
---
apiVersion: v1
kind: Service
metadata:
  name: rust-sync-backend
  namespace: production
spec:
  type: ClusterIP
  selector:
    app: rust-sync-backend
  ports:
  - name: http
    port: 80
    targetPort: 3000
  - name: metrics
    port: 9090
    targetPort: 9090
---
apiVersion: autoscaling/v2
kind: HorizontalPodAutoscaler
metadata:
  name: rust-sync-backend-hpa
  namespace: production
spec:
  scaleTargetRef:
    apiVersion: apps/v1
    kind: Deployment
    name: rust-sync-backend
  minReplicas: 3
  maxReplicas: 100
  metrics:
  - type: Resource
    resource:
      name: cpu
      target:
        type: Utilization
        averageUtilization: 70
  - type: Resource
    resource:
      name: memory
      target:
        type: Utilization
        averageUtilization: 80
  behavior:
    scaleUp:
      stabilizationWindowSeconds: 60
      policies:
      - type: Percent
        value: 50
        periodSeconds: 60
    scaleDown:
      stabilizationWindowSeconds: 300
      policies:
      - type: Pods
        value: 1
        periodSeconds: 60
```

## Testing Strategy

### Unit Testing

```rust
#[cfg(test)]
mod tests {
    use super::*;
    
    #[tokio::test]
    async fn test_cache_eviction_respects_threshold() {
        let db = create_test_db().await;
        let config = CacheConfig {
            max_local_bytes: 1000,
            eviction_batch_size: 10,
            lru_policy: EvictionPolicy::LRU,
        };
        
        // Fill cache beyond threshold
        populate_cache(&db, 1500).await;
        
        // Run eviction
        let freed = enforce_local_cache_limit(&db, &config).await.unwrap();
        
        // Verify size is under threshold
        let total = query_total_local_size(&db).await.unwrap();
        assert!(total <= config.max_local_bytes);
        assert!(freed >= 500);
    }
    
    #[tokio::test]
    async fn test_crdt_merge_is_commutative() {
        let doc1 = Arc::new(RwLock::new(yrs::Doc::new()));
        let doc2 = Arc::new(RwLock::new(yrs::Doc::new()));
        
        let update_a = create_test_update("insert A");
        let update_b = create_test_update("insert B");
        
        // Apply in order A, B
        merge_crdt_update(&doc1, &update_a, Uuid::new_v4()).await.unwrap();
        merge_crdt_update(&doc1, &update_b, Uuid::new_v4()).await.unwrap();
        
        // Apply in order B, A
        merge_crdt_update(&doc2, &update_b, Uuid::new_v4()).await.unwrap();
        merge_crdt_update(&doc2, &update_a, Uuid::new_v4()).await.unwrap();
        
        // Both should converge to same state
        assert_eq!(get_doc_content(&doc1).await, get_doc_content(&doc2).await);
    }
}
```

### Integration Testing

```rust
#[tokio::test]
async fn test_end_to_end_sync_flow() {
    // Start test server
    let state = create_test_app_state().await;
    let server = spawn_test_server(state.clone()).await;
    
    // Connect two clients
    let client1 = connect_ws_client(&server.url()).await;
    let client2 = connect_ws_client(&server.url()).await;
    
    // Client 1 edits document
    let doc_id = Uuid::new_v4();
    client1.send_edit(doc_id, "Hello World").await;
    
    // Client 2 should receive update
    let update = client2.recv_update().await.unwrap();
    assert_eq!(update.doc_id, doc_id);
    assert_eq!(update.content, "Hello World");
    
    // Verify persistence
    let doc = state.db_pool
        .fetch_one(sqlx::query_as!(Document, "SELECT * FROM documents WHERE id = $1", doc_id))
        .await
        .unwrap();
    assert_eq!(doc.id, doc_id);
}
```

### Property-Based Testing

```rust
use proptest::prelude::*;

proptest! {
    #[test]
    fn test_eviction_never_removes_unsynced(
        cache_size in 1000u64..10000u64,
        unsynced_count in 1usize..100usize,
    ) {
        let rt = tokio::runtime::Runtime::new().unwrap();
        rt.block_on(async {
            let db = create_test_db().await;
            populate_mixed_cache(&db, cache_size, unsynced_count).await;
            
            let config = CacheConfig {
                max_local_bytes: cache_size / 2,
                eviction_batch_size: 100,
                lru_policy: EvictionPolicy::LRU,
            };
            
            enforce_local_cache_limit(&db, &config).await.unwrap();
            
            // Verify no unsynced items were evicted
            let evicted_unsynced = sqlx::query_scalar!(
                "SELECT COUNT(*) FROM local_cache WHERE evicted = true AND is_synced = false"
            )
            .fetch_one(&db)
            .await
            .unwrap();
            
            prop_assert_eq!(evicted_unsynced, 0);
        });
    }
}
```

## Future Enhancements

### Phase 1 (Months 1-3): Core Foundation
- ✅ Axum gateway with WebSocket support
- ✅ PostgreSQL + Vault integration
- ✅ CRDT sync engine (yrs)
- ✅ Local SQLite cache with eviction
- ✅ S3 blob storage

### Phase 2 (Months 4-6): Scale & Optimize
- [ ] Horizontal scaling with NATS message bus
- [ ] Read replicas for PostgreSQL
- [ ] Tantivy full-text search
- [ ] Advanced metrics and alerting
- [ ] Load testing (100K concurrent connections)

### Phase 3 (Months 7-9): Mobile Support
- [ ] UniFFI bindings for Swift/Kotlin
- [ ] Mobile-optimized sync protocol
- [ ] Background sync on mobile
- [ ] Push notifications for updates
- [ ] Offline conflict resolution UI

### Phase 4 (Months 10-12): Enterprise Features
- [ ] Multi-region deployment
- [ ] CockroachDB migration for global scale
- [ ] End-to-end encryption
- [ ] Compliance (SOC 2, GDPR)
- [ ] Advanced access controls (RBAC)

## Summary

This design provides a production-ready architecture for a massive-scale (50 PB) real-time sync system built entirely in Rust. Key innovations include:

1. **Zero-credential-exposure security** via HashiCorp Vault ephemeral credentials
2. **CRDT-based conflict resolution** for seamless offline editing
3. **Intelligent local cache eviction** with cloud verification (1 GB threshold)
4. **Sub-100ms read latency** through local-first architecture
5. **WebSocket real-time sync** with presence indicators
6. **Horizontal scalability** via stateless gateway design
7. **Future-proof mobile support** through shared Rust core library

The system leverages Rust's performance, safety, and cross-platform capabilities to deliver a robust, scalable, and secure backend that can grow from prototype to production serving billions of documents.
