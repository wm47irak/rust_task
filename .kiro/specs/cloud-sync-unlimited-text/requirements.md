# Requirements Document

## Introduction

This document specifies requirements for a real-time collaborative text editing system with cloud synchronization capabilities. The system enables unlimited text capacity (40,000+ billion pages per card) with zero-lag performance, supporting both offline-first operation and seamless cloud sync across desktop and mobile devices. The architecture integrates an Axum-based backend with WebSocket real-time communication, dual-database storage (SQLite local + PostgreSQL cloud), and CRDT-based conflict resolution for concurrent editing.

## Glossary

- **Cloud_Sync_System**: The complete real-time collaborative text editing system including backend, database layers, and client integration
- **Backend_Server**: Axum-based REST API and WebSocket server handling sync operations
- **Local_Database**: SQLite embedded database for offline-first storage
- **Cloud_Database**: PostgreSQL database for centralized cloud storage
- **Sync_Engine**: Component responsible for synchronizing data between Local_Database and Cloud_Database
- **Text_Chunk**: Fixed-size segment of text data for streaming and storage optimization
- **CRDT_Resolver**: Conflict-free Replicated Data Type resolver for handling concurrent edits
- **RopeBuffer**: Existing text buffer implementation from unlimited-text-capacity spec
- **FormatStore**: Existing character-level formatting storage from unlimited-text-capacity spec
- **WebSocket_Channel**: Real-time bidirectional communication channel between client and Backend_Server
- **REST_API**: HTTP-based API for CRUD operations on documents and user data
- **JWT_Token**: JSON Web Token for authenticating multi-device access
- **Compression_Layer**: Component handling data compression for network transfer
- **Desktop_Client**: egui + winit based desktop application
- **Mobile_Client**: Mobile device application for collaborative editing
- **Card**: A document or text editing unit that can contain unlimited text
- **Presence_System**: Component tracking active users and their cursor positions in real-time

## Requirements

### Requirement 1: Backend Architecture

**User Story:** As a system architect, I want an Axum-based backend with REST API and WebSocket support, so that the system can handle both CRUD operations and real-time synchronization efficiently.

#### Acceptance Criteria

1. THE Backend_Server SHALL provide a REST_API for document CRUD operations
2. THE Backend_Server SHALL provide a WebSocket_Channel for real-time text synchronization
3. THE Backend_Server SHALL handle concurrent connections from multiple Desktop_Client and Mobile_Client instances
4. WHEN a client connects via WebSocket_Channel, THE Backend_Server SHALL authenticate using JWT_Token
5. THE Backend_Server SHALL process REST_API requests within 100ms for operations under 1MB payload

### Requirement 2: Dual Database Storage

**User Story:** As a user, I want my text stored both locally and in the cloud, so that I can work offline and have my data backed up automatically.

#### Acceptance Criteria

1. THE Local_Database SHALL store all Card data in SQLite format
2. THE Cloud_Database SHALL store all Card data in PostgreSQL format
3. THE Cloud_Sync_System SHALL maintain schema compatibility between Local_Database and Cloud_Database
4. WHEN a Card is created, THE Cloud_Sync_System SHALL store it in Local_Database immediately