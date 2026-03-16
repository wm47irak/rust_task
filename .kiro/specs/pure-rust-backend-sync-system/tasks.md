# Implementation Plan: Pure Rust Backend Sync System

## Overview

This implementation plan breaks down the Pure Rust Backend Sync System into four major phases: Foundation, Real-Time Sync, Local-First Architecture, and Scale & Hardening. The system will be built as a Cargo workspace with multiple crates for modularity. Each task builds incrementally, with checkpoints to ensure stability before proceeding.

## Tasks

- [ ] 1. Phase 1: Foundation - Project Setup and Core Infrastructure
  - [x] 1.1 Initialize Cargo workspace structure
    - Create workspace root with `Cargo.toml` defining members: `gateway`, `sync-engine`, `storage`, `local-cache`, `auth`, `shared`
    - Set up workspace dependencies for tokio, axum, sqlx, yrs, serde, uuid, chrono
    - Create basic directory structure for each crate
    - _Requirements: 18.1, 18.3_
  
  - [x] 1.2 Implement shared types and error handling
    - Define core types in `crates/shared/src/types.rs`: `Document`, `SyncMessage`, `PresenceInfo`, `CacheEntry`, `CacheConfig`
    - Implement error types using thiserror: `SyncError`, `VaultError`, `CRDTError`, `CacheError`
    - Add serialization derives for all types
    - _Requirements: 13.1, 13.4, 14.4_
  
  - [x] 1.3 Set up PostgreSQL schema and migrations
    - Create sqlx migration files for `documents`, `revisions`, `users`, `workspaces` tables
    - Define UUID primary keys and foreign key constraints
    - Add indexes for common queries (workspace_id, owner_id, created_at)
    - _Requirements: 18.1, 18.2, 18.4, 18.5_
  
  - [x] 1.4 Implement HashiCorp Vault integration
    - Create `crates/auth/src/vault.rs` with `get_ephemeral_db_credentials()` function
    - Implement credential caching with TTL tracking
    - Add automatic credential rotation background task
    - Handle Vault unavailability with cached credentials
    - _Requirements: 3.1, 3.2, 3.3, 3.4, 3.5_
  
  - [ ]* 1.5 Write property test for Vault credential security
    - **Property 5: No Static Credentials**
    - **Validates: Requirements 3.1, 3.2**
    - Test that all database connections use Vault-issued credentials with TTL ≤ 3600 seconds
  
  - [x] 1.6 Implement PostgreSQL connection pool with ephemeral credentials
    - Create `crates/storage/src/postgres.rs` with secure connection setup
    - Configure connection pool with max_connections=50, acquire_timeout=3s
    - Enforce SSL mode and SCRAM-SHA-256 authentication
    - _Requirements: 10.3, 12.5_
  
  - [x] 1.7 Set up S3 client and blob storage operations
    - Create `crates/storage/src/s3.rs` with upload/download functions
    - Implement SHA-256 checksum computation and verification
    - Add LZ4 compression for blobs before upload
    - Implement content-addressable storage for deduplication
    - _Requirements: 6.2, 6.3, 11.3, 16.1, 16.5_
  
  - [ ]* 1.8 Write property test for checksum integrity
    - **Property 14: Checksum Integrity Round-Trip**
    - **Validates: Requirements 6.3, 11.3, 11.4**
    - Test that stored and retrieved blobs have matching SHA-256 checksums
  
  - [x] 1.9 Implement basic Axum gateway with health endpoints
    - Create `crates/gateway/src/main.rs` with Axum router
    - Add `/health` and `/ready` endpoints
    - Set up application state with `AppState` struct
    - Configure TLS 1.3 with rustls
    - _Requirements: 12.5, 14.5_
  
  - [x] 1.10 Implement JWT authentication middleware
    - Create `crates/auth/src/jwt.rs` with token validation
    - Verify signature, expiration, and issuer
    - Add authentication middleware for protected routes
    - _Requirements: 4.1, 4.2, 12.1, 12.2, 12.3_
  
  - [ ]* 1.11 Write property test for JWT authentication enforcement
    - **Property 13: JWT Authentication Enforcement**
    - **Validates: Requirements 4.1, 12.1, 12.2**
    - Test that invalid/expired tokens are rejected with 401 status

- [ ] 2. Checkpoint - Foundation Complete
  - Ensure all tests pass, verify Vault integration works, confirm PostgreSQL and S3 connectivity

- [ ] 3. Phase 2: Real-Time Sync - WebSocket and CRDT Integration
  - [x] 3.1 Implement WebSocket connection handler
    - Create `crates/gateway/src/websocket.rs` with `handle_websocket_connection()` function
    - Implement WebSocket upgrade with JWT validation
    - Add ping/pong heartbeat every 30 seconds
    - Handle connection cleanup on disconnect
    - _Requirements: 4.1, 4.2, 4.3, 4.4, 4.5_
  
  - [ ]* 3.2 Write property test for WebSocket heartbeat
    - **Property 12: WebSocket Heartbeat**
    - **Validates: Requirement 4.3**
    - Test that ping messages are sent at intervals ≤ 30 seconds
  
  - [x] 3.3 Implement CRDT document management
    - Create `crates/sync-engine/src/crdt.rs` with yrs document initialization
    - Implement `merge_crdt_update()` function for conflict-free merging
    - Add document state encoding/decoding
    - Use DashMap for concurrent CRDT document access
    - _Requirements: 1.1, 1.4, 5.1, 5.2, 5.5_
  
  - [ ]* 3.4 Write property test for CRDT convergence
    - **Property 3: CRDT Convergence**
    - **Validates: Requirements 1.4, 5.3**
    - Test that replicas receiving same updates in different orders converge to identical states
  
  - [ ]* 3.5 Write property test for CRDT idempotence
    - **Property 4: CRDT Idempotence**
    - **Validates: Requirement 5.4**
    - Test that applying same update multiple times produces same result as applying once
  
  - [x] 3.6 Implement WebSocket message processing
    - Create `handle_websocket_message()` function in `crates/gateway/src/websocket.rs`
    - Handle `SyncMessage::Delta`, `SyncMessage::Presence`, `SyncMessage::Ack` variants
    - Implement message deserialization and validation
    - Add sequence number tracking for acknowledgments
    - _Requirements: 1.1, 4.5, 15.1, 15.2, 15.4_
  
  - [ ]* 3.7 Write property test for message FIFO ordering
    - **Property 16: Message FIFO Ordering**
    - **Validates: Requirement 15.1**
    - Test that messages for same document are processed in FIFO order
  
  - [x] 3.8 Implement delta persistence before broadcast
    - Create `persist_revision()` function in `crates/storage/src/postgres.rs`
    - Persist metadata to PostgreSQL with version increment
    - Store blob to S3 if size > 1 KB
    - Ensure atomicity with database transactions
    - _Requirements: 1.2, 6.1, 6.2, 6.5, 11.1, 11.5_
  
  - [ ]* 3.9 Write property test for persist-before-broadcast ordering
    - **Property 6: Persist-Before-Broadcast Ordering**
    - **Validates: Requirements 1.2, 11.1**
    - Test that persistence completes before broadcasting to subscribers
  
  - [ ]* 3.10 Write property test for version monotonicity
    - **Property 15: Version Monotonicity**
    - **Validates: Requirement 6.5**
    - Test that each new revision has strictly greater version number than previous
  
  - [x] 3.11 Implement broadcast system with tokio channels
    - Create document-specific broadcast channels in `AppState.doc_channels`
    - Implement subscriber management for each document
    - Add best-effort delivery (skip disconnected clients)
    - _Requirements: 1.3, 15.5_
  
  - [x] 3.12 Write property test for broadcast best-effort delivery
    - **Property 23: Broadcast Best-Effort Delivery**
    - **Validates: Requirement 15.5**
    - Test that disconnected clients are skipped without blocking active clients
  
  - [x] 3.13 Implement real-time presence system
    - Create `crates/sync-engine/src/presence.rs` with presence map management
    - Add `update_presence_timestamp()` and `broadcast_presence()` functions
    - Implement presence cleanup on disconnect
    - Track cursor position and typing indicators
    - _Requirements: 4.4, 8.1, 8.2, 8.3, 8.4, 8.5_
  
  - [ ]* 3.14 Write property test for presence consistency
    - **Property 7: Presence Consistency**
    - **Validates: Requirements 4.4, 8.1**
    - Test that active WebSocket connections appear in presence map
  
  - [ ]* 3.15 Write property test for presence cleanup timeliness
    - **Property 22: Presence Cleanup Timeliness**
    - **Validates: Requirement 8.4**
    - Test that disconnected users are removed from presence maps within 5 seconds

- [ ] 4. Checkpoint - Real-Time Sync Complete
  - Ensure all tests pass, verify WebSocket connections work, test CRDT merging with multiple clients

- [ ] 5. Phase 3: Local-First - SQLite Cache and Eviction
  - [x] 5.1 Implement SQLite local cache schema
    - Create `crates/local-cache/src/schema.rs` with table definition
    - Define columns: id, blob_path, size_bytes, cloud_version, cloud_checksum, is_synced, evicted, last_accessed_at
    - Add index on (is_synced, last_accessed_at) for eviction queries
    - _Requirements: 19.1, 19.2, 19.3, 19.5_
  
  - [x] 5.2 Implement cache read operations
    - Create `crates/local-cache/src/read.rs` with cache lookup functions
    - Update last_accessed_at on each read
    - Return cached blob if available, otherwise fetch from cloud
    - _Requirements: 2.1, 9.1_
  
  - [ ]* 5.3 Write property test for local cache read latency
    - **Property 10: Local Cache Read Latency**
    - **Validates: Requirements 2.1, 9.1**
    - Test that cache reads complete within 10ms at p95
  
  - [ ] 5.4 Implement cloud copy verification
    - Create `verify_cloud_copy()` function in `crates/storage/src/verification.rs`
    - Check S3 object exists and ETag matches cloud_checksum
    - Verify PostgreSQL metadata version matches cloud_version
    - Verify object size matches size_bytes
    - _Requirements: 2.3, 7.3_
  
  - [ ]* 5.5 Write property test for cloud verification safety
    - **Property 2: Cloud Verification Safety**
    - **Validates: Requirements 2.3, 7.3**
    - Test that cloud verification succeeds before local blob deletion
  
  - [ ] 5.6 Implement cache eviction algorithm
    - Create `enforce_local_cache_limit()` function in `crates/local-cache/src/eviction.rs`
    - Calculate total cache size and target bytes to free
    - Query LRU candidates where is_synced=true
    - Verify cloud copy before deleting local blob
    - Update database to mark as evicted
    - _Requirements: 2.2, 2.4, 2.5, 2.6, 7.1, 7.2, 7.5, 7.6_
  
  - [ ]* 5.7 Write property test for cache size invariant
    - **Property 1: Cache Size Invariant**
    - **Validates: Requirements 2.2, 2.5**
    - Test that total cache size ≤ max threshold after eviction
  
  - [ ]* 5.8 Write property test for eviction LRU ordering
    - **Property 8: Eviction LRU Ordering**
    - **Validates: Requirements 2.2, 7.1**
    - Test that evicted entries are ordered by last_accessed_at (oldest first)
  
  - [ ]* 5.9 Write property test for sync queue protection
    - **Property 9: Sync Queue Protection**
    - **Validates: Requirements 2.4, 7.2**
    - Test that entries with is_synced=false are never evicted
  
  - [ ]* 5.10 Write property test for eviction metadata preservation
    - **Property 21: Eviction Metadata Preservation**
    - **Validates: Requirement 2.6**
    - Test that evicted entries preserve metadata with evicted flag set
  
  - [ ]* 5.11 Write property test for eviction candidate filtering
    - **Property 30: Eviction Candidate Filtering**
    - **Validates: Requirements 2.4, 7.2**
    - Test that only entries with is_synced=true are returned as candidates
  
  - [ ] 5.12 Implement periodic cache maintenance task
    - Create background task that runs every 5 minutes
    - Call `enforce_local_cache_limit()` periodically
    - Log eviction statistics
    - _Requirements: 2.2, 9.5_
  
  - [ ] 5.13 Implement bi-directional sync for local changes
    - Create sync queue for local edits not yet persisted to cloud
    - Mark entries as is_synced=false until cloud persistence succeeds
    - Implement retry logic for failed uploads
    - _Requirements: 2.4, 13.3_

- [ ] 6. Checkpoint - Local-First Architecture Complete
  - Ensure all tests pass, verify cache eviction works correctly, test offline editing and sync

- [ ] 7. Phase 4: Scale & Harden - Performance, Search, and Observability
  - [ ] 7.1 Implement rate limiting middleware
    - Create `crates/gateway/src/rate_limit.rs` with token bucket algorithm
    - Enforce 1,000 requests per minute per connection
    - Return 429 status when limit exceeded
    - Add exponential backoff guidance in response
    - _Requirements: 17.1, 17.2, 17.3_
  
  - [ ]* 7.2 Write property test for rate limit enforcement
    - **Property 19: Rate Limit Enforcement**
    - **Validates: Requirement 17.1**
    - Test that rate limit of 1,000 requests/minute is enforced with 429 status
  
  - [ ] 7.3 Implement WebSocket message size limits
    - Add 2 MB message size limit to WebSocket handler
    - Reject oversized messages with error
    - _Requirements: 17.4_
  
  - [ ] 7.4 Implement compression for WebSocket payloads
    - Add LZ4 compression for payloads > 1 KB
    - Implement decompression on receive
    - Use yrs binary format (not JSON) for CRDT updates
    - _Requirements: 16.1, 16.2, 16.3_
  
  - [ ]* 7.5 Write property test for compression threshold
    - **Property 18: Compression Threshold**
    - **Validates: Requirements 16.1, 16.2**
    - Test that blobs are compressed with LZ4 and WebSocket payloads > 1 KB are compressed
  
  - [ ] 7.6 Implement soft delete for documents
    - Add soft delete logic that sets deleted_at timestamp
    - Preserve document data in storage
    - Filter deleted documents from queries
    - _Requirements: 6.4_
  
  - [ ]* 7.7 Write property test for soft delete preservation
    - **Property 20: Soft Delete Preservation**
    - **Validates: Requirement 6.4**
    - Test that deleted documents have deleted_at set and data remains in storage
  
  - [ ] 7.8 Implement authorization verification
    - Create `verify_document_access()` function in `crates/auth/src/authz.rs`
    - Check user permissions before returning documents
    - Enforce workspace membership
    - _Requirements: 12.4_
  
  - [ ]* 7.9 Write property test for authorization verification
    - **Property 29: Authorization Verification**
    - **Validates: Requirement 12.4**
    - Test that document access requires permission verification
  
  - [ ] 7.10 Implement structured logging with correlation IDs
    - Add tracing instrumentation to all major functions
    - Include correlation IDs for request tracing
    - Log user_id, doc_id, and operation context
    - _Requirements: 14.1, 14.4_
  
  - [ ]* 7.11 Write property test for structured logging completeness
    - **Property 25: Structured Logging with Correlation**
    - **Validates: Requirement 14.1**
    - Test that operations include correlation IDs in logs
  
  - [ ]* 7.12 Write property test for error context completeness
    - **Property 26: Error Context Completeness**
    - **Validates: Requirement 14.4**
    - Test that error logs include user_id, doc_id, and stack trace
  
  - [ ] 7.13 Implement Prometheus metrics collection
    - Create metrics registry with counters and histograms
    - Track: ws_connections, messages_processed, crdt_merge_duration, cache_evictions, db_query_duration
    - Expose metrics endpoint on port 9090
    - _Requirements: 14.2, 14.5_
  
  - [ ] 7.14 Implement OpenTelemetry distributed tracing
    - Set up OTLP exporter for traces
    - Add tracing spans for WebSocket message flows
    - Configure trace sampling and export
    - _Requirements: 14.3_
  
  - [ ] 7.15 Implement error recovery with exponential backoff
    - Add retry logic for database connection failures (max 5 attempts)
    - Implement S3 upload retry queue
    - Add client auto-reconnect with last sequence number
    - _Requirements: 13.1, 13.3, 13.4_
  
  - [ ] 7.16 Implement Tantivy full-text search indexing
    - Create `crates/storage/src/search.rs` with Tantivy index setup
    - Index document content on creation/update
    - Implement search query endpoint
    - _Requirements: 10.1, 10.2_
  
  - [ ] 7.17 Implement connection pooling optimizations
    - Configure PostgreSQL connection pool for 10,000 TPS
    - Add connection health checks
    - Implement connection recycling
    - _Requirements: 10.3_
  
  - [ ] 7.18 Implement parallel S3 uploads
    - Add concurrent upload support for multiple blobs
    - Configure for 5,000 uploads per second
    - Implement upload progress tracking
    - _Requirements: 10.4_
  
  - [ ] 7.19 Implement gzip compression for HTTP responses
    - Add tower-http compression middleware
    - Support gzip encoding for API responses
    - _Requirements: 16.4_
  
  - [ ] 7.20 Implement per-user document limit
    - Add validation to limit concurrent documents per user to 100
    - Return error when limit exceeded
    - _Requirements: 17.5_
  
  - [ ]* 7.21 Write property test for CRDT merge latency
    - **Property 11: CRDT Merge Latency**
    - **Validates: Requirements 1.1, 9.4**
    - Test that CRDT delta merge completes within 20ms at p99
  
  - [ ]* 7.22 Write property test for transaction atomicity
    - **Property 24: Transaction Atomicity**
    - **Validates: Requirement 11.5**
    - Test that database operations are atomic with no partial updates visible
  
  - [ ]* 7.23 Write property test for blob size conditional storage
    - **Property 27: Blob Size Conditional Storage**
    - **Validates: Requirement 6.2**
    - Test that blobs > 1 KB are stored in S3, not inline in PostgreSQL
  
  - [ ]* 7.24 Write property test for acknowledgment completeness
    - **Property 17: Acknowledgment Completeness**
    - **Validates: Requirements 4.5, 15.4**
    - Test that successfully processed messages receive acknowledgments

- [ ] 8. Checkpoint - Scale & Hardening Complete
  - Ensure all tests pass, verify rate limiting works, test search functionality, review metrics and traces

- [ ] 9. Deployment and Infrastructure Setup
  - [ ] 9.1 Create multi-stage Dockerfile
    - Build stage with Rust 1.85-slim
    - Runtime stage with distroless base image
    - Run as non-root user (nonroot:nonroot)
    - _Requirements: 20.1, 20.2_
  
  - [ ] 9.2 Create Kubernetes Deployment manifest
    - Define Deployment with 3 replicas and rolling update strategy
    - Configure resource requests (512Mi RAM, 500m CPU) and limits (2Gi RAM, 2000m CPU)
    - Add liveness and readiness probes
    - Set security context (runAsNonRoot, readOnlyRootFilesystem)
    - _Requirements: 20.3, 20.4_
  
  - [ ] 9.3 Create Kubernetes Service manifest
    - Define ClusterIP service for internal access
    - Expose ports 80 (HTTP) and 9090 (metrics)
    - _Requirements: 20.3_
  
  - [ ] 9.4 Create HorizontalPodAutoscaler manifest
    - Configure min 3, max 100 replicas
    - Set CPU target at 70%, memory at 80%
    - Define scale-up and scale-down policies
    - _Requirements: 10.1, 10.5, 20.3_
  
  - [ ] 9.5 Create environment configuration
    - Set up environment variables for Vault, PostgreSQL, S3
    - Configure RUST_LOG for structured logging
    - Add secrets management for Vault token
    - _Requirements: 3.1, 14.1_

- [ ] 10. Final Checkpoint - Production Readiness
  - Ensure all tests pass, verify Kubernetes deployment works, test horizontal scaling, review security configuration

## Notes

- Tasks marked with `*` are optional property-based tests and can be skipped for faster MVP
- Each task references specific requirements for traceability
- Checkpoints ensure incremental validation at major milestones
- Property tests validate universal correctness properties from the design document
- Unit tests validate specific examples and edge cases
- The implementation follows a phased approach: Foundation → Real-Time → Local-First → Scale & Harden
- All code should be production-grade with proper error handling, logging, and security
- Use Rust best practices: ownership, borrowing, async/await, error propagation with `?`
