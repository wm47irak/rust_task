# Design Document: Unlimited Text Capacity

## Overview

This design implements unlimited text capacity for the Daily Motivation application, enabling each card to handle millions to billions of characters without performance degradation on low-end hardware. The solution leverages virtualized rendering, efficient data structures (rope-based text buffers), memory-mapped file storage, and progressive loading to maintain smooth 30+ FPS performance on systems with 4GB RAM and dual-core CPUs.

The design integrates seamlessly with the existing Rust + winit + egui + softbuffer CPU rendering pipeline, preserving the current architecture while adding sophisticated text handling capabilities. Key innovations include viewport-based virtualization that renders only visible text, sparse character formatting storage, streaming serialization with compression, and intelligent memory management with automatic buffer compression under memory pressure.

## Architecture

### High-Level Component Structure

```
┌─────────────────────────────────────────────────────────────┐
│                     Application Layer                        │
│  (main.rs - existing egui UI, event handling, state mgmt)   │
└────────────────────┬────────────────────────────────────────┘
                     │
         ┌───────────┴───────────┐
         │                       │
┌────────▼────────┐    ┌────────▼─────────┐
│  Text Renderer  │    │  Scroll Controller│
│  (egui + CPU)   │    │  (viewport mgmt)  │
└────────┬────────┘    └────────┬──────────┘
         │                      │
         └──────────┬───────────┘
                    │
         ┌──────────▼───────────┐
         │ Virtualization Engine│
         │ (visible text calc)  │
         └──────────┬───────────┘
                    │
    ┌───────────────┼───────────────┐
    │               │               │
┌───▼────┐   ┌─────▼──────┐  ┌────▼─────┐
│  Rope  │   │   Format   │  │  Memory  │
│ Buffer │   │   Store    │  │  Manager │
└───┬────┘   └─────┬──────┘  └────┬─────┘
    │              │              │
    └──────────────┼──────────────┘
                   │
         ┌─────────▼──────────┐
         │ Persistence Layer  │
         │ (streaming I/O +   │
         │  compression)      │
         └────────────────────┘
```

### Component Responsibilities

**Virtualization Engine**: Calculates which text lines/characters are visible based on viewport position and dimensions. Maintains a configurable buffer zone (e.g., 10 lines above/below viewport) for smooth scrolling. Provides line range queries to other components.

**Rope Text Buffer**: Implements efficient text storage using a rope data structure (balanced tree of text chunks). Supports O(log n) insertions, deletions, and random access. Each node stores chunk size metadata for fast indexing.

**Format Store**: Manages character-level formatting using a sparse interval tree. Stores only non-default formatting, compressing consecutive identical formats into single ranges. Provides efficient range queries for visible text.

**Memory Manager**: Monitors memory usage and applies strategies: uses memory-mapped files for text >10MB, deallocates buffers for non-visible cards, compresses inactive buffers under memory pressure. Maintains a 500MB budget for text content on 4GB systems.

**Scroll Controller**: Handles scroll events, implements momentum physics, manages viewport position. Provides jump-to-line functionality and minimap/scrollbar rendering. Coordinates with virtualization engine for smooth updates.

**Persistence Layer**: Implements streaming serialization for large text, uses zstd compression, supports lazy loading and incremental saves. Loads text in 64KB chunks on demand.

### Integration with Existing Architecture

The design preserves the existing CPU rendering pipeline:
- egui generates UI primitives as usual
- Text rendering uses existing `render_formatted_text()` but only for visible characters
- softbuffer continues to handle final pixel buffer presentation
- cosmic-text remains the text shaping engine for complex scripts
- Existing `Quote` struct is extended with new fields for large text support

## Components and Interfaces

### 1. Rope Text Buffer

```rust
/// Efficient text storage using rope data structure
pub struct RopeBuffer {
    root: Option<Box<RopeNode>>,
    total_len: usize,
}

struct RopeNode {
    // Leaf nodes store actual text chunks (4KB-8KB each)
    text: Option<String>,
    // Internal nodes store children
    left: Option<Box<RopeNode>>,
    right: Option<Box<RopeNode>>,
    // Metadata for fast indexing
    weight: usize,  // Total chars in left subtree
    height: u8,     // For AVL balancing
}

impl RopeBuffer {
    /// Create new empty buffer
    pub fn new() -> Self;
    
    /// Create from existing string (splits into chunks)
    pub fn from_string(s: String) -> Self;
    
    /// Insert text at position (O(log n))
    pub fn insert(&mut self, pos: usize, text: &str);
    
    /// Delete range (O(log n))
    pub fn delete(&mut self, start: usize, end: usize);
    
    /// Get substring (O(log n + k) where k is output length)
    pub fn slice(&self, start: usize, end: usize) -> String;
    
    /// Get character at position (O(log n))
    pub fn char_at(&self, pos: usize) -> Option<char>;
    
    /// Total character count
    pub fn len(&self) -> usize;
    
    /// Iterator over line ranges
    pub fn line_ranges(&self) -> LineRangeIter;
    
    /// Convert to memory-mapped storage
    pub fn to_mmap(&self, path: &Path) -> Result<MmapRopeBuffer, io::Error>;
}
```

### 2. Memory-Mapped Buffer

```rust
/// Memory-mapped text storage for large content (>10MB)
pub struct MmapRopeBuffer {
    mmap: Mmap,
    index: Vec<LineIndex>,  // Line start positions
    path: PathBuf,
}

struct LineIndex {
    byte_offset: u64,
    char_offset: usize,
}

impl MmapRopeBuffer {
    /// Load from file
    pub fn open(path: &Path) -> Result<Self, io::Error>;
    
    /// Get line range
    pub fn get_lines(&self, start_line: usize, end_line: usize) -> &str;
    
    /// Total lines
    pub fn line_count(&self) -> usize;
    
    /// Search for pattern (uses memory-mapped search)
    pub fn search(&self, pattern: &str) -> Vec<usize>;
}
```

### 3. Format Store

```rust
/// Sparse storage for character-level formatting
pub struct FormatStore {
    // Interval tree: (start, end) -> CharFormat
    ranges: BTreeMap<usize, FormatRange>,
    default_format: CharFormat,
}

struct FormatRange {
    end: usize,
    format: CharFormat,
}

impl FormatStore {
    /// Create with default formatting
    pub fn new(default: CharFormat) -> Self;
    
    /// Apply formatting to range (O(log n))
    pub fn set_format(&mut self, start: usize, end: usize, format: CharFormat);
    
    /// Get formatting for character (O(log n))
    pub fn get_format(&self, pos: usize) -> &CharFormat;
    
    /// Get all format ranges in visible region
    pub fn get_ranges(&self, start: usize, end: usize) -> Vec<(usize, usize, &CharFormat)>;
    
    /// Compress consecutive identical formats
    pub fn compress(&mut self);
    
    /// Memory usage estimate
    pub fn memory_size(&self) -> usize;
}
```

### 4. Virtualization Engine

```rust
/// Manages viewport and visible text calculation
pub struct VirtualizationEngine {
    viewport_height: f32,
    line_height: f32,
    buffer_lines: usize,  // Extra lines above/below viewport
    scroll_offset: f32,
}

pub struct VisibleRange {
    pub start_line: usize,
    pub end_line: usize,
    pub start_char: usize,
    pub end_char: usize,
}

impl VirtualizationEngine {
    /// Create with viewport dimensions
    pub fn new(viewport_height: f32, line_height: f32, buffer_lines: usize) -> Self;
    
    /// Calculate visible range based on scroll position
    pub fn calculate_visible(&self, total_lines: usize) -> VisibleRange;
    
    /// Update viewport dimensions
    pub fn resize(&mut self, new_height: f32);
    
    /// Set scroll position (0.0 = top, 1.0 = bottom)
    pub fn set_scroll(&mut self, position: f32);
    
    /// Get scroll position
    pub fn scroll_position(&self) -> f32;
}
```

### 5. Scroll Controller

```rust
/// Handles scrolling with momentum physics
pub struct ScrollController {
    position: f32,        // Current scroll position (pixels)
    velocity: f32,        // Current velocity (pixels/sec)
    target_position: f32, // Target for smooth scrolling
    friction: f32,        // Momentum decay factor
}

impl ScrollController {
    /// Create new controller
    pub fn new() -> Self;
    
    /// Handle mouse wheel event
    pub fn on_wheel(&mut self, delta: f32, lines_per_notch: f32);
    
    /// Jump to specific line
    pub fn jump_to_line(&mut self, line: usize, line_height: f32);
    
    /// Update physics (call each frame)
    pub fn update(&mut self, dt: f32) -> bool;  // Returns true if position changed
    
    /// Get current position
    pub fn position(&self) -> f32;
    
    /// Set position directly
    pub fn set_position(&mut self, pos: f32);
}
```

### 6. Memory Manager

```rust
/// Manages memory usage and applies optimization strategies
pub struct MemoryManager {
    memory_budget: usize,  // Max bytes for text content
    current_usage: usize,
    buffers: HashMap<CardId, BufferHandle>,
}

enum BufferHandle {
    InMemory(RopeBuffer),
    MemoryMapped(MmapRopeBuffer),
    Compressed(CompressedBuffer),
}

struct CompressedBuffer {
    compressed_data: Vec<u8>,
    original_size: usize,
}

impl MemoryManager {
    /// Create with memory budget
    pub fn new(budget_mb: usize) -> Self;
    
    /// Get or load buffer for card
    pub fn get_buffer(&mut self, card_id: CardId) -> &mut dyn TextBuffer;
    
    /// Release buffer (deallocate or compress)
    pub fn release_buffer(&mut self, card_id: CardId);
    
    /// Check memory pressure and apply strategies
    pub fn check_memory_pressure(&mut self);
    
    /// Current memory usage
    pub fn memory_usage(&self) -> usize;
}
```

### 7. Persistence Layer

```rust
/// Streaming serialization and compression for large text
pub struct PersistenceLayer {
    data_dir: PathBuf,
    compression_level: i32,
}

impl PersistenceLayer {
    /// Create with data directory
    pub fn new(data_dir: PathBuf) -> Self;
    
    /// Save card with streaming serialization
    pub fn save_card(&self, card: &Quote) -> Result<(), io::Error>;
    
    /// Load card metadata (without full text content)
    pub fn load_card_metadata(&self, card_id: &str) -> Result<QuoteMetadata, io::Error>;
    
    /// Lazy-load card text content
    pub fn load_card_text(&self, card_id: &str) -> Result<String, io::Error>;
    
    /// Load text chunk (for progressive loading)
    pub fn load_text_chunk(&self, card_id: &str, offset: usize, size: usize) 
        -> Result<String, io::Error>;
    
    /// Incremental save (only changed content)
    pub fn incremental_save(&self, card_id: &str, changes: &[TextChange]) 
        -> Result<(), io::Error>;
}

struct QuoteMetadata {
    main_text_len: usize,
    sub_text_len: usize,
    is_hidden: bool,
    // ... other metadata
}
```

### 8. Extended Quote Structure

```rust
/// Extended Quote structure for large text support
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Quote {
    // Existing fields preserved
    pub main_text: String,  // For small text (<1MB)
    pub sub_text: String,
    pub is_hidden: bool,
    pub main_text_size: Option<f32>,
    pub sub_text_size: Option<f32>,
    pub main_text_color: Option<u32>,
    pub sub_text_color: Option<u32>,
    pub main_line_gap: Option<f32>,
    pub sub_line_gap: Option<f32>,
    pub between_gap: Option<f32>,
    pub interval_secs: Option<u64>,
    pub main_text_formats: Vec<CharFormat>,
    pub sub_text_formats: Vec<CharFormat>,
    
    // New fields for large text support
    #[serde(skip)]
    pub main_text_buffer: Option<Arc<RwLock<RopeBuffer>>>,
    #[serde(skip)]
    pub sub_text_buffer: Option<Arc<RwLock<RopeBuffer>>>,
    
    #[serde(default)]
    pub main_text_external: Option<String>,  // Path to external file
    #[serde(default)]
    pub sub_text_external: Option<String>,
    
    #[serde(default)]
    pub use_virtualization: bool,  // Enable for large text
}
```

## Data Models

### Text Buffer Hierarchy

```
RopeBuffer (in-memory, <10MB)
    ├─ RopeNode (internal)
    │   ├─ left: RopeNode
    │   ├─ right: RopeNode
    │   └─ weight: usize
    └─ RopeNode (leaf)
        └─ text: String (4KB-8KB chunk)

MmapRopeBuffer (memory-mapped, >10MB)
    ├─ mmap: Mmap (OS-managed memory)
    └─ index: Vec<LineIndex> (fast line lookup)

CompressedBuffer (inactive cards)
    └─ compressed_data: Vec<u8> (zstd compressed)
```

### Format Storage Model

```
FormatStore
    └─ ranges: BTreeMap<usize, FormatRange>
        ├─ 0 -> FormatRange { end: 100, format: Bold }
        ├─ 100 -> FormatRange { end: 200, format: Italic }
        └─ 200 -> FormatRange { end: 500, format: Default }
```

Sparse representation: Only store non-default formatting. For text with minimal formatting, memory overhead is <1% instead of 100%.

### Viewport State Model

```
ViewportState {
    scroll_position: f32,      // Current scroll (pixels)
    viewport_height: f32,      // Visible height (pixels)
    line_height: f32,          // Height per line (pixels)
    visible_range: VisibleRange {
        start_line: usize,
        end_line: usize,
        start_char: usize,
        end_char: usize,
    },
    buffer_zone: usize,        // Extra lines to render
}
```

### File Storage Format

```
card_data/
├─ {card_id}.meta.json      # Metadata (small, always loaded)
├─ {card_id}.main.txt.zst   # Compressed main text
├─ {card_id}.sub.txt.zst    # Compressed sub text
├─ {card_id}.fmt.bin        # Format store (binary)
└─ {card_id}.mmap           # Memory-mapped file (if >10MB)
```

Metadata file example:
```json
{
  "id": "card_001",
  "main_text_len": 5000000,
  "sub_text_len": 100000,
  "is_hidden": false,
  "use_virtualization": true,
  "main_text_external": "card_001.main.txt.zst",
  "created_at": "2024-01-01T00:00:00Z",
  "modified_at": "2024-01-02T00:00:00Z"
}
```


## Correctness Properties

*A property is a characteristic or behavior that should hold true across all valid executions of a system—essentially, a formal statement about what the system should do. Properties serve as the bridge between human-readable specifications and machine-verifiable correctness guarantees.*

### Property Reflection

After analyzing all acceptance criteria, I identified the following testable properties and performed redundancy elimination:

**Redundancies Identified:**
- Properties for viewport calculation and visible text rendering can be combined into a single comprehensive property about virtualization correctness
- Multiple properties about loading and memory management can be consolidated into broader properties about resource management
- Search highlighting and navigation properties can be combined into a comprehensive search behavior property

**Consolidated Properties:**
The following properties provide unique validation value without logical redundancy. Each property validates distinct system behaviors that cannot be inferred from other properties.

### Property 1: Large Text Storage Acceptance

*For any* text content with character count between 1 million and 2^31 characters (practical limit for testing), when stored in the Text_Buffer, the buffer SHALL accept and store the complete content without truncation or data loss.

**Validates: Requirements 1.2, 1.3**

### Property 2: Persistence Round-Trip Preservation

*For any* card containing text content of varying sizes (including millions of characters), when saved through the Persistence_Layer and then loaded back, the loaded content SHALL be identical to the original content (character-by-character equality).

**Validates: Requirements 1.5**

### Property 3: Virtualization Correctness

*For any* viewport dimensions, scroll position, and text buffer, the Virtualization_Engine SHALL calculate a visible range such that: (a) all characters within the viewport are included in the range, (b) no characters outside the viewport plus buffer zone are included, and (c) the Text_Renderer only processes characters within this calculated range.

**Validates: Requirements 2.1, 2.3**

### Property 4: Memory-Mapped Storage Threshold

*For any* text content exceeding 10 MB in size, the Memory_Manager SHALL use memory-mapped file storage (MmapRopeBuffer) instead of in-memory storage (RopeBuffer).

**Validates: Requirements 3.2**

### Property 5: Buffer Deallocation on Card Switch

*For any* card that becomes non-visible (user switches to different card), the Memory_Manager SHALL deallocate or compress the text buffer for the non-visible card, reducing memory usage.

**Validates: Requirements 3.4**

### Property 6: Memory Pressure Compression

*For any* memory pressure condition (memory usage exceeds threshold), the Memory_Manager SHALL compress inactive text buffers, reducing total memory consumption.

**Validates: Requirements 3.5**

### Property 7: Undo/Redo Round-Trip

*For any* sequence of text edit operations (insertions, deletions) up to 100 operations, applying undo operations in reverse order SHALL restore each previous state correctly, and applying redo operations SHALL restore the forward states.

**Validates: Requirements 4.4**

### Property 8: Jump-to-Line Positioning

*For any* valid line number in a text buffer, invoking jump-to-line functionality SHALL position the viewport such that the specified line is visible within the viewport bounds.

**Validates: Requirements 5.3**

### Property 9: Minimap Position Accuracy

*For any* scroll position in a large document, the minimap/scrollbar indicator SHALL display a position that accurately reflects the current viewport location relative to the total document size (proportional positioning).

**Validates: Requirements 5.5**

### Property 10: Visible Text Formatting Application

*For any* viewport position and format store configuration, when rendering visible text, the Text_Renderer SHALL apply character formatting only to characters within the visible range, and all visible characters SHALL display their correct formatting as defined in the Format_Store.

**Validates: Requirements 6.4**

### Property 11: Lazy Loading on Demand

*For any* card in the application, when the card is not currently visible or accessed, the Persistence_Layer SHALL NOT load the full text content into memory (only metadata SHALL be loaded).

**Validates: Requirements 7.4**

### Property 12: Progressive Loading Priority

*For any* large text document being loaded, when scrolling to different positions, the Application SHALL prioritize loading text chunks near the current viewport position before loading distant chunks (measured by load order timestamps).

**Validates: Requirements 9.5**

### Property 13: Search Match Highlighting

*For any* search query and viewport position, all search matches that fall within the visible viewport SHALL be highlighted in the rendered text, and no matches outside the viewport need to be highlighted.

**Validates: Requirements 10.3**

### Property 14: Search Navigation Correctness

*For any* search query with multiple matches, navigating between search results (next/previous) SHALL move the viewport to position each match within the visible area in sequential order.

**Validates: Requirements 10.4**

### Property 15: Regex Search Support

*For any* valid regular expression pattern, the search functionality SHALL correctly identify all matches in the text content, and for complex patterns (e.g., nested quantifiers, backreferences), the Application SHALL display a performance warning.

**Validates: Requirements 10.5**

### Property 16: File Corruption Recovery

*For any* corrupted card file (simulated by introducing random byte corruption), the Persistence_Layer SHALL attempt recovery and return either: (a) partial content that was successfully recovered, or (b) a clear error indicating unrecoverable corruption, without crashing the application.

**Validates: Requirements 11.4**

### Property 17: Performance Warning Logging

*For any* operation that exceeds its expected time threshold (e.g., frame time >33ms, search time >100ms), the Application SHALL log a performance warning with operation details and measured duration.

**Validates: Requirements 11.5**

### Property 18: Character Count Tracking

*For any* rendered frame, the Application SHALL accurately track and report the number of characters rendered in that frame, which SHALL equal the number of visible characters in the current viewport.

**Validates: Requirements 12.3**

## Error Handling

### Error Categories and Strategies

**1. Memory Allocation Failures**
- **Detection**: Monitor allocation results, catch OOM conditions
- **Response**: Display user-friendly error dialog: "Insufficient memory to load this content. Try closing other applications or reducing text size."
- **Recovery**: Prevent data loss by maintaining last-known-good state, offer to save current work
- **Implementation**: Wrap large allocations in Result types, implement fallback to memory-mapped storage

**2. File I/O Errors**
- **Detection**: Check Result types from all file operations
- **Response**: Specific error messages based on error type:
  - File not found: "Card data file missing. The card may have been deleted."
  - Permission denied: "Cannot access card data. Check file permissions."
  - Disk full: "Insufficient disk space to save changes."
- **Recovery**: Attempt retry with exponential backoff, offer alternative save location
- **Implementation**: Use `std::io::Error` with custom error context

**3. Corruption Detection**
- **Detection**: Validate checksums on load, detect invalid UTF-8, check structural integrity
- **Response**: "Card data appears corrupted. Attempting recovery..."
- **Recovery**: 
  - Try to parse partial content
  - Skip corrupted sections
  - Restore from backup if available
  - Log corruption details for debugging
- **Implementation**: Implement `validate_card_data()` function, maintain backup copies

**4. Performance Degradation**
- **Detection**: Monitor frame times, operation durations, memory usage
- **Response**: Log warnings, display optional performance overlay
- **Recovery**:
  - Reduce buffer zone size
  - Increase compression aggressiveness
  - Suggest reducing text size or formatting complexity
- **Implementation**: Performance monitoring hooks in critical paths

**5. Invalid User Input**
- **Detection**: Validate text positions, line numbers, search patterns
- **Response**: Graceful handling without crashes:
  - Invalid line number: Clamp to valid range
  - Invalid regex: Display error message with pattern issue
  - Invalid format range: Ignore or clamp to text bounds
- **Recovery**: Continue operation with corrected input
- **Implementation**: Input validation functions with clear error types

### Error Propagation Strategy

```rust
/// Custom error type for text capacity features
#[derive(Debug, thiserror::Error)]
pub enum TextCapacityError {
    #[error("Memory allocation failed: {0}")]
    OutOfMemory(String),
    
    #[error("File I/O error: {0}")]
    IoError(#[from] std::io::Error),
    
    #[error("Data corruption detected: {0}")]
    CorruptionError(String),
    
    #[error("Invalid operation: {0}")]
    InvalidOperation(String),
    
    #[error("Performance threshold exceeded: {operation} took {duration_ms}ms")]
    PerformanceWarning {
        operation: String,
        duration_ms: u64,
    },
}

pub type Result<T> = std::result::Result<T, TextCapacityError>;
```

### Crash Recovery Mechanism

**Auto-Save Implementation:**
- Save modified cards every 30 seconds to temporary recovery files
- Recovery file naming: `{card_id}.recovery.json`
- Include timestamp and change sequence number

**Recovery on Startup:**
```rust
fn check_recovery_files() -> Vec<RecoveryInfo> {
    // Scan for .recovery.json files
    // Compare timestamps with main files
    // Return list of recoverable cards
}

fn recover_card(recovery_info: &RecoveryInfo) -> Result<Quote> {
    // Load recovery file
    // Validate integrity
    // Merge with existing data if possible
    // Prompt user for confirmation
}
```

**User Experience:**
- On startup, if recovery files found: "Unsaved changes detected. Would you like to recover?"
- Show list of recoverable cards with timestamps
- Allow user to choose which to recover
- After successful recovery, delete recovery files

## Testing Strategy

### Dual Testing Approach

This feature requires both unit tests and property-based tests for comprehensive coverage:

**Unit Tests** focus on:
- Specific examples of text operations (insert at position 0, delete last character)
- Edge cases (empty text, single character, boundary conditions)
- Error conditions (file not found, invalid UTF-8, memory allocation failure)
- Integration points between components (rope buffer ↔ format store)
- Specific UI behaviors (loading indicator appears, error dialog displays)

**Property-Based Tests** focus on:
- Universal properties across all inputs (any text, any position, any viewport)
- Comprehensive input coverage through randomization (100+ iterations per property)
- Invariants that must hold regardless of input (round-trip preservation, viewport correctness)
- Performance characteristics across varying data sizes

Together, unit tests catch concrete bugs in specific scenarios, while property tests verify general correctness across the input space.

### Property-Based Testing Configuration

**Library Selection**: Use `proptest` crate (already in dependencies) for Rust property-based testing.

**Test Configuration**:
- Minimum 100 iterations per property test (configured via `proptest!` macro)
- Each test tagged with comment referencing design property
- Tag format: `// Feature: unlimited-text-capacity, Property {number}: {property_text}`

**Example Property Test Structure**:
```rust
use proptest::prelude::*;

proptest! {
    #![proptest_config(ProptestConfig::with_cases(100))]
    
    // Feature: unlimited-text-capacity, Property 1: Large Text Storage Acceptance
    #[test]
    fn prop_large_text_storage(
        text_size in 1_000_000usize..10_000_000usize,
        seed in any::<u64>()
    ) {
        let text = generate_random_text(text_size, seed);
        let mut buffer = RopeBuffer::new();
        buffer.insert(0, &text);
        
        prop_assert_eq!(buffer.len(), text.len());
        prop_assert_eq!(buffer.slice(0, text.len()), text);
    }
}
```

### Unit Test Coverage

**Critical Unit Tests**:

1. **Rope Buffer Operations**
   - Insert at beginning, middle, end
   - Delete single character, range, entire buffer
   - Slice extraction at various positions
   - Empty buffer handling
   - Single character buffer
   - Boundary conditions (insert at len, delete at 0)

2. **Memory-Mapped Buffer**
   - File creation and loading
   - Line index accuracy
   - Chunk reading
   - Invalid file handling

3. **Format Store**
   - Apply format to range
   - Overlapping format ranges
   - Format compression
   - Empty format store
   - Query at boundaries

4. **Virtualization Engine**
   - Viewport at top, middle, bottom
   - Resize handling
   - Scroll position updates
   - Buffer zone calculation

5. **Scroll Controller**
   - Wheel events
   - Jump to line (first, middle, last)
   - Momentum physics
   - Position clamping

6. **Memory Manager**
   - Buffer allocation
   - Deallocation on card switch
   - Compression under pressure
   - Memory budget enforcement

7. **Persistence Layer**
   - Save small card (<1MB)
   - Save large card (>10MB)
   - Load metadata only
   - Lazy load text
   - Chunk loading
   - Compression/decompression
   - Corrupted file handling

8. **Error Handling**
   - Memory allocation failure simulation
   - File I/O error simulation
   - Corruption detection
   - Recovery file creation and loading

### Integration Tests

**End-to-End Scenarios**:

1. **Large Text Workflow**
   - Create card with 5M characters
   - Apply formatting to ranges
   - Scroll through content
   - Edit text at various positions
   - Save and reload
   - Verify all data preserved

2. **Memory Management Workflow**
   - Load multiple large cards
   - Switch between cards
   - Verify memory usage stays within budget
   - Trigger memory pressure
   - Verify compression occurs

3. **Search Workflow**
   - Load large text
   - Perform search with multiple matches
   - Navigate between results
   - Verify highlighting
   - Test regex patterns

4. **Crash Recovery Workflow**
   - Make edits to card
   - Simulate crash (exit without save)
   - Restart application
   - Verify recovery prompt
   - Recover changes
   - Verify data integrity

### Performance Testing

**Benchmarks** (not unit tests, separate benchmark suite):

1. **Text Operations**
   - Insert 1000 characters at random positions
   - Delete 1000 random ranges
   - Slice extraction at 1000 random positions
   - Measure: operations per second

2. **Rendering Performance**
   - Render viewport with 1M, 10M, 100M character buffers
   - Scroll through entire document
   - Measure: frame time, FPS

3. **Memory Usage**
   - Load cards of varying sizes
   - Measure: peak memory, steady-state memory
   - Verify: stays under 500MB budget

4. **File I/O**
   - Save cards of 1MB, 10MB, 100MB
   - Load cards of same sizes
   - Measure: time to complete
   - Verify: <5 seconds for 10M characters

**Performance Test Environment**:
- Target hardware: 4GB RAM, dual-core CPU, integrated graphics
- Automated benchmarks run on CI
- Performance regression detection

### Test Data Generation

**Strategies for generating test data**:

1. **Random Text Generation**
   ```rust
   fn generate_random_text(size: usize, seed: u64) -> String {
       use rand::{SeedableRng, Rng};
       let mut rng = rand::rngs::StdRng::seed_from_u64(seed);
       (0..size)
           .map(|_| rng.gen_range(b'a'..=b'z') as char)
           .collect()
   }
   ```

2. **Realistic Text Patterns**
   - Lorem ipsum generation
   - Code snippets (for syntax highlighting tests)
   - Multi-language text (Unicode coverage)
   - Repeated patterns (compression testing)

3. **Edge Case Text**
   - Empty strings
   - Single character
   - All whitespace
   - Maximum length strings
   - Invalid UTF-8 sequences (for error handling)

4. **Format Patterns**
   - No formatting (default)
   - Sparse formatting (1% of characters)
   - Dense formatting (every character different)
   - Alternating patterns
   - Random ranges

### Continuous Integration

**CI Pipeline**:
1. Run all unit tests
2. Run property-based tests (100 iterations each)
3. Run integration tests
4. Run benchmarks (performance regression check)
5. Generate coverage report (target: >80% for new code)
6. Static analysis (clippy, rustfmt)

**Test Execution Time Budget**:
- Unit tests: <30 seconds
- Property tests: <5 minutes
- Integration tests: <2 minutes
- Benchmarks: <10 minutes
- Total CI time: <20 minutes

