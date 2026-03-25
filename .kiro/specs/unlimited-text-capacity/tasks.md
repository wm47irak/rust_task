# Implementation Plan: Unlimited Text Capacity

## Overview

This implementation plan breaks down the unlimited text capacity feature into discrete, implementable tasks. The approach follows a bottom-up strategy: build core data structures first (rope buffer, format store), then add memory management and virtualization, followed by UI integration, persistence, and finally search and recovery features. Each task builds incrementally on previous work, with checkpoints to validate functionality.

## Tasks

- [x] 1. Set up core data structures and module organization
  - Create `src/text_capacity/` module directory
  - Define module structure: `rope.rs`, `format.rs`, `virtualization.rs`, `memory.rs`, `persistence.rs`, `scroll.rs`
  - Add `mod text_capacity;` to `src/main.rs` or appropriate parent module
  - Create `src/text_capacity/mod.rs` with public module declarations
  - _Requirements: 1.2, 3.1_

- [ ] 2. Implement rope text buffer with efficient operations
  - [x] 2.1 Create RopeBuffer and RopeNode structures in `src/text_capacity/rope.rs`
    - Implement `RopeNode` with leaf/internal node variants
    - Implement `RopeBuffer` with root node and metadata
    - Add AVL balancing fields (height, weight)
    - _Requirements: 1.2, 3.1, 4.1_

  - [x] 2.2 Implement core rope operations
    - Implement `new()` and `from_string()` constructors
    - Implement `insert()` with O(log n) complexity and tree rebalancing
    - Implement `delete()` with range support and tree rebalancing
    - Implement `slice()` for substring extraction
    - Implement `char_at()` for random access
    - Implement `len()` for total character count
    - _Requirements: 1.2, 4.1, 4.3_


  - [ ]* 2.3 Write property test for rope buffer operations
    - **Property 1: Large Text Storage Acceptance**
    - **Validates: Requirements 1.2, 1.3**
    - Test with text sizes from 1M to 10M characters
    - Verify no truncation or data loss

  - [ ]* 2.4 Write unit tests for rope buffer edge cases
    - Test empty buffer, single character, boundary insertions/deletions
    - Test insert at beginning, middle, end positions
    - Test delete single character, range, entire buffer
    - _Requirements: 1.2, 4.1_

- [ ] 3. Implement memory-mapped buffer for large content
  - [x] 3.1 Create MmapRopeBuffer structure in `src/text_capacity/rope.rs`
    - Implement `MmapRopeBuffer` with memory-mapped file support
    - Implement `LineIndex` structure for fast line lookup
    - Add `open()` method to load from file path
    - Implement `get_lines()` for line range extraction
    - Implement `line_count()` for total line count
    - _Requirements: 3.2_

  - [ ]* 3.2 Write unit tests for memory-mapped buffer
    - Test file creation and loading
    - Test line index accuracy
    - Test chunk reading at various positions
    - Test invalid file handling
    - _Requirements: 3.2_

- [ ] 4. Implement sparse format store with interval tree
  - [x] 4.1 Create FormatStore structure in `src/text_capacity/format.rs`
    - Implement `FormatStore` with BTreeMap-based interval tree
    - Implement `FormatRange` structure
    - Add `new()` constructor with default format
    - Implement `set_format()` for applying formatting to ranges
    - Implement `get_format()` for querying character formatting
    - Implement `get_ranges()` for visible region queries
    - _Requirements: 6.1, 6.2, 6.3_

  - [x] 4.2 Implement format compression
    - Add `compress()` method to merge consecutive identical formats
    - Implement `memory_size()` estimation
    - _Requirements: 6.3, 6.5_

  - [ ]* 4.3 Write unit tests for format store
    - Test apply format to range
    - Test overlapping format ranges
    - Test format compression effectiveness
    - Test empty format store
    - Test query at boundaries
    - _Requirements: 6.1, 6.2, 6.3_

- [ ] 5. Implement virtualization engine for viewport calculation
  - [ ] 5.1 Create VirtualizationEngine in `src/text_capacity/virtualization.rs`
    - Implement `VirtualizationEngine` structure with viewport state
    - Implement `VisibleRange` structure
    - Add `new()` constructor with viewport dimensions
    - Implement `calculate_visible()` for visible range calculation
    - Implement `resize()` for viewport dimension updates
    - Implement `set_scroll()` and `scroll_position()` for scroll management
    - _Requirements: 2.1, 2.3_

  - [ ]* 5.2 Write property test for virtualization correctness
    - **Property 3: Virtualization Correctness**
    - **Validates: Requirements 2.1, 2.3**
    - Test with various viewport dimensions and scroll positions
    - Verify all visible characters included, no extra characters rendered

  - [ ]* 5.3 Write unit tests for virtualization engine
    - Test viewport at top, middle, bottom positions
    - Test resize handling
    - Test scroll position updates
    - Test buffer zone calculation
    - _Requirements: 2.1, 2.3, 2.4_

- [ ] 6. Implement scroll controller with momentum physics
  - [ ] 6.1 Create ScrollController in `src/text_capacity/scroll.rs`
    - Implement `ScrollController` structure with position and velocity
    - Add `new()` constructor
    - Implement `on_wheel()` for mouse wheel events
    - Implement `jump_to_line()` for direct navigation
    - Implement `update()` for physics simulation
    - Implement position getters and setters
    - _Requirements: 5.1, 5.3, 5.4_

  - [ ]* 6.2 Write property test for jump-to-line positioning
    - **Property 8: Jump-to-Line Positioning**
    - **Validates: Requirements 5.3**
    - Test with various line numbers across document
    - Verify specified line becomes visible in viewport

  - [ ]* 6.3 Write unit tests for scroll controller
    - Test wheel events with various delta values
    - Test jump to first, middle, last line
    - Test momentum physics decay
    - Test position clamping at boundaries
    - _Requirements: 5.1, 5.3, 5.4_

- [ ] 7. Checkpoint - Ensure core data structures work correctly
  - Ensure all tests pass, ask the user if questions arise.

- [ ] 8. Implement memory manager with compression strategies
  - [ ] 8.1 Create MemoryManager in `src/text_capacity/memory.rs`
    - Implement `MemoryManager` structure with memory budget tracking
    - Implement `BufferHandle` enum (InMemory, MemoryMapped, Compressed)
    - Implement `CompressedBuffer` structure with zstd compression
    - Add `new()` constructor with memory budget parameter
    - Implement `get_buffer()` for buffer retrieval
    - Implement `release_buffer()` for deallocation/compression
    - Implement `check_memory_pressure()` for automatic optimization
    - Implement `memory_usage()` for current usage tracking
    - _Requirements: 3.1, 3.2, 3.3, 3.4, 3.5_

  - [ ]* 8.2 Write property test for memory-mapped storage threshold
    - **Property 4: Memory-Mapped Storage Threshold**
    - **Validates: Requirements 3.2**
    - Test with text content exceeding 10 MB
    - Verify MmapRopeBuffer is used instead of RopeBuffer

  - [ ]* 8.3 Write property test for buffer deallocation
    - **Property 5: Buffer Deallocation on Card Switch**
    - **Validates: Requirements 3.4**
    - Simulate card switching
    - Verify non-visible card buffers are deallocated or compressed

  - [ ]* 8.4 Write property test for memory pressure compression
    - **Property 6: Memory Pressure Compression**
    - **Validates: Requirements 3.5**
    - Simulate memory pressure condition
    - Verify inactive buffers are compressed

  - [ ]* 8.5 Write unit tests for memory manager
    - Test buffer allocation and retrieval
    - Test deallocation on card switch
    - Test compression under memory pressure
    - Test memory budget enforcement
    - _Requirements: 3.1, 3.2, 3.3, 3.4, 3.5_

- [ ] 9. Implement persistence layer with streaming I/O
  - [ ] 9.1 Create PersistenceLayer in `src/text_capacity/persistence.rs`
    - Implement `PersistenceLayer` structure with data directory path
    - Implement `QuoteMetadata` structure
    - Add `new()` constructor
    - Implement `save_card()` with streaming serialization and compression
    - Implement `load_card_metadata()` for metadata-only loading
    - Implement `load_card_text()` for full text loading
    - Implement `load_text_chunk()` for progressive loading
    - Implement `incremental_save()` for changed content only
    - _Requirements: 1.5, 7.1, 7.2, 7.3, 7.4, 7.5_

  - [ ]* 9.2 Write property test for persistence round-trip
    - **Property 2: Persistence Round-Trip Preservation**
    - **Validates: Requirements 1.5**
    - Test with cards containing varying text sizes (including millions of characters)
    - Verify loaded content is identical to original

  - [ ]* 9.3 Write property test for lazy loading
    - **Property 11: Lazy Loading on Demand**
    - **Validates: Requirements 7.4**
    - Test with non-visible cards
    - Verify full text content is NOT loaded into memory

  - [ ]* 9.4 Write unit tests for persistence layer
    - Test save small card (<1MB)
    - Test save large card (>10MB)
    - Test load metadata only
    - Test lazy load text
    - Test chunk loading
    - Test compression/decompression
    - Test corrupted file handling
    - _Requirements: 1.5, 7.1, 7.2, 7.3, 7.4, 7.5_

- [ ] 10. Extend Quote structure for large text support
  - [ ] 10.1 Modify Quote struct in existing code
    - Add `main_text_buffer: Option<Arc<RwLock<RopeBuffer>>>` field
    - Add `sub_text_buffer: Option<Arc<RwLock<RopeBuffer>>>` field
    - Add `main_text_external: Option<String>` field for external file path
    - Add `sub_text_external: Option<String>` field
    - Add `use_virtualization: bool` field with default false
    - Mark buffer fields with `#[serde(skip)]`
    - Mark new fields with `#[serde(default)]`
    - _Requirements: 1.2, 1.3_

  - [ ]* 10.2 Write unit tests for extended Quote structure
    - Test serialization with new fields
    - Test deserialization with backward compatibility
    - Test buffer field skipping in serialization
    - _Requirements: 1.2, 1.5_

- [ ] 11. Checkpoint - Ensure persistence and memory management work
  - Ensure all tests pass, ask the user if questions arise.

- [ ] 12. Integrate text rendering with virtualization
  - [ ] 12.1 Modify existing text rendering code to use virtualization
    - Locate existing `render_formatted_text()` or equivalent function
    - Add viewport parameter to rendering function
    - Integrate VirtualizationEngine to calculate visible range
    - Modify rendering loop to only process visible characters
    - Update texture atlas usage to reuse across frames
    - _Requirements: 2.1, 2.2, 2.3, 2.5_

  - [ ]* 12.2 Write property test for visible text formatting
    - **Property 10: Visible Text Formatting Application**
    - **Validates: Requirements 6.4**
    - Test with various viewport positions and format configurations
    - Verify formatting applied only to visible characters
    - Verify all visible characters display correct formatting

  - [ ]* 12.3 Write property test for character count tracking
    - **Property 18: Character Count Tracking**
    - **Validates: Requirements 12.3**
    - Test with various viewport positions
    - Verify reported character count equals visible characters

  - [ ]* 12.4 Write integration tests for text rendering
    - Test rendering with 1M, 10M character buffers
    - Test scroll through entire document
    - Test formatting application during rendering
    - _Requirements: 2.1, 2.2, 2.3, 6.4_

- [ ] 13. Implement UI integration for large text cards
  - [ ] 13.1 Add loading indicators for progressive loading
    - Create loading indicator UI component
    - Display indicator when loading large text chunks
    - Show progress percentage for large loads
    - _Requirements: 9.3_

  - [ ] 13.2 Integrate scroll controller with UI events
    - Connect mouse wheel events to ScrollController
    - Connect keyboard navigation (Page Up/Down, Home/End)
    - Update viewport position based on scroll controller state
    - _Requirements: 5.1, 5.4_

  - [ ] 13.3 Implement minimap/scrollbar with position indicators
    - Create scrollbar UI component
    - Calculate scrollbar thumb size based on document size
    - Update scrollbar position based on viewport
    - Handle scrollbar drag events
    - _Requirements: 5.5_

  - [ ]* 13.4 Write property test for minimap position accuracy
    - **Property 9: Minimap Position Accuracy**
    - **Validates: Requirements 5.5**
    - Test with various scroll positions
    - Verify minimap indicator reflects accurate viewport location

  - [ ]* 13.5 Write unit tests for UI integration
    - Test loading indicator display
    - Test scroll event handling
    - Test scrollbar rendering and interaction
    - _Requirements: 5.1, 5.4, 5.5, 9.3_

- [ ] 14. Implement text editing with undo/redo
  - [ ] 14.1 Create edit buffer and history management
    - Implement `EditBuffer` structure wrapping RopeBuffer
    - Implement `EditHistory` with undo/redo stack (limit 100 actions)
    - Implement `TextChange` structure for tracking modifications
    - Add `apply_change()` method
    - Add `undo()` and `redo()` methods
    - _Requirements: 4.2, 4.3, 4.4_

  - [ ]* 14.2 Write property test for undo/redo round-trip
    - **Property 7: Undo/Redo Round-Trip**
    - **Validates: Requirements 4.4**
    - Test with sequences of up to 100 edit operations
    - Verify undo restores previous states correctly
    - Verify redo restores forward states correctly

  - [ ]* 14.3 Write unit tests for text editing
    - Test insertions at various positions
    - Test deletions of single characters and ranges
    - Test undo/redo with various operation sequences
    - Test history limit enforcement
    - _Requirements: 4.2, 4.3, 4.4_

- [ ] 15. Implement search functionality with indexing
  - [ ] 15.1 Create search engine with incremental search
    - Implement `SearchEngine` structure
    - Implement incremental search returning first results within 100ms
    - Implement indexed search for text >1M characters
    - Add support for plain text and regex patterns
    - Implement performance warning for complex regex patterns
    - _Requirements: 10.1, 10.2, 10.5_

  - [ ] 15.2 Implement search result highlighting and navigation
    - Implement `SearchResult` structure with match positions
    - Add highlighting for matches within visible viewport
    - Implement next/previous navigation between results
    - Integrate with ScrollController for jump-to-match
    - _Requirements: 10.3, 10.4_

  - [ ]* 15.3 Write property test for search match highlighting
    - **Property 13: Search Match Highlighting**
    - **Validates: Requirements 10.3**
    - Test with various search queries and viewport positions
    - Verify all visible matches are highlighted

  - [ ]* 15.4 Write property test for search navigation
    - **Property 14: Search Navigation Correctness**
    - **Validates: Requirements 10.4**
    - Test with queries having multiple matches
    - Verify next/previous navigation moves viewport to each match sequentially

  - [ ]* 15.5 Write property test for regex search support
    - **Property 15: Regex Search Support**
    - **Validates: Requirements 10.5**
    - Test with various regex patterns
    - Verify all matches are correctly identified
    - Verify performance warning for complex patterns

  - [ ]* 15.6 Write unit tests for search functionality
    - Test incremental search performance
    - Test indexed search for large text
    - Test plain text and regex patterns
    - Test result highlighting
    - Test navigation between results
    - _Requirements: 10.1, 10.2, 10.3, 10.4, 10.5_

- [ ] 16. Checkpoint - Ensure UI integration and search work correctly
  - Ensure all tests pass, ask the user if questions arise.

- [ ] 17. Implement error handling and crash recovery
  - [ ] 17.1 Create custom error types
    - Implement `TextCapacityError` enum with error variants
    - Add error variants: OutOfMemory, IoError, CorruptionError, InvalidOperation, PerformanceWarning
    - Implement Display and Error traits
    - Create type alias `Result<T>` for convenience
    - _Requirements: 11.1, 11.4, 11.5_

  - [ ] 17.2 Implement auto-save mechanism
    - Create auto-save timer (30 second interval)
    - Implement recovery file creation (`.recovery.json` format)
    - Add timestamp and change sequence tracking
    - Integrate with text editing operations
    - _Requirements: 11.2_

  - [ ] 17.3 Implement crash recovery on startup
    - Implement `check_recovery_files()` function
    - Implement `recover_card()` function with integrity validation
    - Add user prompt for recovery confirmation
    - Implement recovery file cleanup after successful recovery
    - _Requirements: 11.3_

  - [ ] 17.4 Add error handling for memory allocation failures
    - Wrap large allocations in Result types
    - Display user-friendly error dialogs
    - Implement fallback to memory-mapped storage
    - Prevent data loss by maintaining last-known-good state
    - _Requirements: 11.1_

  - [ ] 17.5 Add error handling for file I/O errors
    - Handle file not found, permission denied, disk full errors
    - Implement retry with exponential backoff
    - Offer alternative save location on failure
    - _Requirements: 11.1_

  - [ ]* 17.6 Write property test for file corruption recovery
    - **Property 16: File Corruption Recovery**
    - **Validates: Requirements 11.4**
    - Simulate corrupted card files with random byte corruption
    - Verify recovery returns partial content or clear error
    - Verify application doesn't crash

  - [ ]* 17.7 Write unit tests for error handling
    - Test memory allocation failure simulation
    - Test file I/O error simulation
    - Test corruption detection
    - Test recovery file creation and loading
    - Test auto-save mechanism
    - _Requirements: 11.1, 11.2, 11.3, 11.4_

- [ ] 18. Implement performance monitoring and diagnostics
  - [ ] 18.1 Create performance monitoring infrastructure
    - Implement `PerformanceMonitor` structure
    - Add frame time tracking
    - Add memory usage tracking
    - Add render statistics tracking (characters rendered per frame)
    - Implement performance warning logging (frame time >33ms, search time >100ms)
    - _Requirements: 11.5, 12.1, 12.2, 12.3_

  - [ ] 18.2 Create debug overlay UI
    - Implement debug overlay showing frame time, memory usage, render stats
    - Add toggle for enabling/disabling overlay
    - Display viewport boundaries and virtualization regions in debug mode
    - Add profiling hooks for text rendering and layout
    - _Requirements: 12.1, 12.4, 12.5_

  - [ ]* 18.3 Write property test for performance warning logging
    - **Property 17: Performance Warning Logging**
    - **Validates: Requirements 11.5**
    - Simulate operations exceeding time thresholds
    - Verify warnings are logged with operation details and duration

  - [ ]* 18.4 Write unit tests for performance monitoring
    - Test frame time tracking
    - Test memory usage tracking
    - Test render statistics tracking
    - Test performance warning triggers
    - _Requirements: 11.5, 12.1, 12.2, 12.3_

- [ ] 19. Implement progressive loading with priority
  - [ ] 19.1 Add progressive loading to persistence layer
    - Modify `load_card_text()` to support progressive loading
    - Implement chunk prioritization based on viewport position
    - Track loading state for each chunk
    - Implement background loading for non-visible chunks
    - _Requirements: 9.1, 9.2, 9.4, 9.5_

  - [ ]* 19.2 Write property test for progressive loading priority
    - **Property 12: Progressive Loading Priority**
    - **Validates: Requirements 9.5**
    - Test with large documents and various scroll positions
    - Verify chunks near viewport are loaded before distant chunks

  - [ ]* 19.3 Write unit tests for progressive loading
    - Test chunk loading order
    - Test loading state tracking
    - Test background loading
    - Test integration with viewport changes
    - _Requirements: 9.1, 9.2, 9.4, 9.5_

- [ ] 20. Optimize for low-end hardware
  - [ ] 20.1 Implement memory budget enforcement
    - Set memory budget to 500MB for text content on 4GB systems
    - Implement automatic buffer compression when approaching budget
    - Add memory usage warnings in debug overlay
    - _Requirements: 3.3, 8.2_

  - [ ] 20.2 Optimize startup time
    - Implement lazy initialization of text buffers
    - Defer loading of non-visible cards
    - Optimize metadata loading
    - Target: <3 seconds startup on low-end hardware
    - _Requirements: 8.4_

  - [ ] 20.3 Optimize card switching performance
    - Implement buffer caching for recently viewed cards
    - Preload adjacent cards in background
    - Target: <500ms transition time
    - _Requirements: 8.5_

  - [ ]* 20.4 Write integration tests for low-end hardware scenarios
    - Test with 4GB RAM constraint simulation
    - Test with dual-core CPU simulation
    - Test startup time
    - Test card switching time
    - Test memory usage under various loads
    - _Requirements: 8.1, 8.2, 8.3, 8.4, 8.5_

- [ ] 21. Final checkpoint - Comprehensive integration testing
  - Ensure all tests pass, ask the user if questions arise.

- [ ] 22. Create performance benchmarks
  - [ ] 22.1 Implement text operation benchmarks
    - Benchmark insert 1000 characters at random positions
    - Benchmark delete 1000 random ranges
    - Benchmark slice extraction at 1000 random positions
    - Measure operations per second
    - _Requirements: 4.1_

  - [ ] 22.2 Implement rendering performance benchmarks
    - Benchmark render viewport with 1M, 10M, 100M character buffers
    - Benchmark scroll through entire document
    - Measure frame time and FPS
    - Target: 30+ FPS on low-end hardware
    - _Requirements: 2.2, 8.3_

  - [ ] 22.3 Implement memory usage benchmarks
    - Benchmark load cards of varying sizes (1MB, 10MB, 100MB)
    - Measure peak memory and steady-state memory
    - Verify stays under 500MB budget
    - Target: <200MB for 1M character card
    - _Requirements: 3.3, 8.2_

  - [ ] 22.4 Implement file I/O benchmarks
    - Benchmark save cards of 1MB, 10MB, 100MB
    - Benchmark load cards of same sizes
    - Measure time to complete
    - Target: <5 seconds for 10M characters
    - _Requirements: 7.2_

- [ ] 23. Documentation and final polish
  - [ ] 23.1 Add inline documentation
    - Document all public APIs with rustdoc comments
    - Add usage examples for key components
    - Document performance characteristics (O(log n), etc.)
    - _Requirements: All_

  - [ ] 23.2 Create user-facing documentation
    - Document how to enable virtualization for large text
    - Document memory management behavior
    - Document search functionality
    - Document crash recovery process
    - _Requirements: All_

  - [ ] 23.3 Add configuration options
    - Add config for memory budget
    - Add config for buffer zone size
    - Add config for auto-save interval
    - Add config for compression level
    - _Requirements: 3.3, 11.2_

## Notes

- Tasks marked with `*` are optional and can be skipped for faster MVP
- Each task references specific requirements for traceability
- Checkpoints ensure incremental validation at logical breakpoints
- Property tests validate universal correctness properties across input space
- Unit tests validate specific examples and edge cases
- Integration tests validate end-to-end workflows
- Performance benchmarks validate performance targets on low-end hardware
- Implementation uses Rust throughout, integrating with existing egui + winit + softbuffer pipeline
