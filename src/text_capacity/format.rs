// Format Store Implementation
//
// Manages character-level formatting using a sparse interval tree.
// Stores only non-default formatting to minimize memory overhead.

use std::collections::BTreeMap;
use crate::CharFormat;

/// Sparse storage for character-level formatting
/// 
/// Uses a BTreeMap-based interval tree to efficiently store character formatting.
/// Only non-default formatting is stored, minimizing memory overhead.
/// 
/// The interval tree maps start positions to format ranges, where each range
/// specifies the end position and the format to apply.
pub struct FormatStore {
    /// Interval tree: start position -> FormatRange
    /// Each entry represents a range [start, end) with a specific format
    ranges: BTreeMap<usize, FormatRange>,
    
    /// Default format applied to characters without explicit formatting
    default_format: CharFormat,
}

/// Represents a formatting range with an end position and format
struct FormatRange {
    /// Exclusive end position of this format range
    end: usize,
    
    /// Format to apply to characters in this range
    format: CharFormat,
}

impl FormatStore {
    /// Create a new FormatStore with the specified default format
    /// 
    /// # Arguments
    /// * `default` - The default CharFormat to use for unformatted text
    /// 
    /// # Example
    /// ```
    /// let default_format = CharFormat::default();
    /// let store = FormatStore::new(default_format);
    /// ```
    pub fn new(default: CharFormat) -> Self {
        Self {
            ranges: BTreeMap::new(),
            default_format: default,
        }
    }
    
    /// Apply formatting to a character range
    /// 
    /// Sets the format for characters in the range [start, end).
    /// This operation has O(log n) time complexity.
    /// 
    /// # Arguments
    /// * `start` - Start position (inclusive)
    /// * `end` - End position (exclusive)
    /// * `format` - CharFormat to apply to the range
    /// 
    /// # Example
    /// ```
    /// let mut store = FormatStore::new(CharFormat::default());
    /// let bold_format = CharFormat { color: Some([255, 0, 0, 255]), size: None };
    /// store.set_format(0, 100, bold_format);
    /// ```
    pub fn set_format(&mut self, start: usize, end: usize, format: CharFormat) {
        if start >= end {
            return; // Invalid range, do nothing
        }
        
        // Remove any existing ranges that overlap with [start, end)
        // We need to handle partial overlaps carefully
        
        // Find all ranges that overlap with [start, end)
        let overlapping: Vec<(usize, FormatRange)> = self.ranges
            .range(..=end)
            .filter(|(range_start, range)| {
                // A range overlaps if it starts before our end and ends after our start
                **range_start < end && range.end > start
            })
            .map(|(k, v)| (*k, FormatRange { end: v.end, format: v.format.clone() }))
            .collect();
        
        // Handle ranges that need to be split or adjusted
        for (range_start, range) in overlapping {
            // Remove the old range
            self.ranges.remove(&range_start);
            
            // If the old range starts before our new range, preserve that part
            if range_start < start {
                self.ranges.insert(range_start, FormatRange {
                    end: start,
                    format: range.format.clone(),
                });
            }
            
            // If the old range ends after our new range, preserve that part
            if range.end > end {
                self.ranges.insert(end, FormatRange {
                    end: range.end,
                    format: range.format,
                });
            }
        }
        
        // Insert the new range
        self.ranges.insert(start, FormatRange {
            end,
            format,
        });
    }
    
    /// Get the format for a character at the specified position
    /// 
    /// Returns a reference to the CharFormat for the character at `pos`.
    /// If no explicit format is set, returns the default format.
    /// This operation has O(log n) time complexity.
    /// 
    /// # Arguments
    /// * `pos` - Character position to query
    /// 
    /// # Returns
    /// Reference to the CharFormat at the specified position
    /// 
    /// # Example
    /// ```
    /// let store = FormatStore::new(CharFormat::default());
    /// let format = store.get_format(50);
    /// ```
    pub fn get_format(&self, pos: usize) -> &CharFormat {
        // Find the range that contains this position
        // We need to find the largest start position that is <= pos
        if let Some((_, range)) = self.ranges.range(..=pos).next_back() {
            if range.end > pos {
                return &range.format;
            }
        }
        
        // No explicit format found, return default
        &self.default_format
    }
    
    /// Get all format ranges within a visible region
    /// 
    /// Returns a vector of tuples (start, end, format) for all format ranges
    /// that overlap with the region [start, end).
    /// This is used for rendering only visible text with formatting.
    /// 
    /// # Arguments
    /// * `start` - Start position of the visible region (inclusive)
    /// * `end` - End position of the visible region (exclusive)
    /// 
    /// # Returns
    /// Vector of (start_pos, end_pos, format_ref) tuples for overlapping ranges
    /// 
    /// # Example
    /// ```
    /// let store = FormatStore::new(CharFormat::default());
    /// let visible_ranges = store.get_ranges(100, 200);
    /// for (start, end, format) in visible_ranges {
    ///     // Render text from start to end with format
    /// }
    /// ```
    pub fn get_ranges(&self, start: usize, end: usize) -> Vec<(usize, usize, &CharFormat)> {
        let mut result = Vec::new();
        
        if start >= end {
            return result; // Invalid range
        }
        
        // Find all ranges that overlap with [start, end)
        for (range_start, range) in self.ranges.range(..end) {
            // Skip ranges that end before our start
            if range.end <= start {
                continue;
            }
            
            // Skip ranges that start at or after our end
            if *range_start >= end {
                break;
            }
            
            // Calculate the intersection of this range with [start, end)
            let intersection_start = (*range_start).max(start);
            let intersection_end = range.end.min(end);
            
            result.push((intersection_start, intersection_end, &range.format));
        }
        
        result
    }
    
    /// Compress consecutive ranges with identical formatting
    /// 
    /// Merges adjacent format ranges that have the same format to reduce
    /// memory overhead. This operation modifies the internal structure
    /// but does not change the logical formatting of any characters.
    /// 
    /// This is useful after multiple formatting operations that may have
    /// created fragmented ranges with identical formats.
    /// 
    /// # Example
    /// ```
    /// let mut store = FormatStore::new(CharFormat::default());
    /// let red = CharFormat { color: Some([255, 0, 0, 255]), size: None };
    /// store.set_format(0, 10, red.clone());
    /// store.set_format(10, 20, red.clone()); // Adjacent range with same format
    /// store.compress(); // Merges into single range [0, 20)
    /// ```
    pub fn compress(&mut self) {
        if self.ranges.is_empty() {
            return;
        }
        
        let mut compressed = BTreeMap::new();
        let mut prev_start: Option<usize> = None;
        let mut prev_end: Option<usize> = None;
        let mut prev_format: Option<CharFormat> = None;
        
        for (start, range) in self.ranges.iter() {
            match (prev_start, prev_end, &prev_format) {
                (Some(p_start), Some(p_end), Some(p_format)) => {
                    // Check if this range is consecutive and has the same format
                    if p_end == *start && p_format == &range.format {
                        // Extend the previous range
                        prev_end = Some(range.end);
                    } else {
                        // Different format or non-consecutive, save previous range
                        compressed.insert(p_start, FormatRange {
                            end: p_end,
                            format: p_format.clone(),
                        });
                        
                        // Start tracking this range
                        prev_start = Some(*start);
                        prev_end = Some(range.end);
                        prev_format = Some(range.format.clone());
                    }
                }
                _ => {
                    // First range, just track it
                    prev_start = Some(*start);
                    prev_end = Some(range.end);
                    prev_format = Some(range.format.clone());
                }
            }
        }
        
        // Don't forget to add the last range
        if let (Some(p_start), Some(p_end), Some(p_format)) = (prev_start, prev_end, prev_format) {
            compressed.insert(p_start, FormatRange {
                end: p_end,
                format: p_format,
            });
        }
        
        self.ranges = compressed;
    }
    
    /// Estimate the memory size of the format store
    /// 
    /// Returns an estimate of the total memory used by this FormatStore
    /// in bytes. This includes:
    /// - The BTreeMap structure overhead
    /// - Each range entry (key + FormatRange)
    /// - The default format
    /// 
    /// This is useful for monitoring memory usage and determining when
    /// compression or other optimizations should be applied.
    /// 
    /// # Returns
    /// Estimated memory usage in bytes
    /// 
    /// # Example
    /// ```
    /// let store = FormatStore::new(CharFormat::default());
    /// let memory_bytes = store.memory_size();
    /// println!("Format store uses approximately {} bytes", memory_bytes);
    /// ```
    pub fn memory_size(&self) -> usize {
        // Base size of the FormatStore struct
        let base_size = std::mem::size_of::<Self>();
        
        // Size of each BTreeMap entry
        // BTreeMap has overhead for tree structure (pointers, etc.)
        // Approximate as: key (usize) + value (FormatRange) + tree overhead
        let entry_size = std::mem::size_of::<usize>() 
            + std::mem::size_of::<FormatRange>()
            + std::mem::size_of::<usize>() * 3; // Approximate tree node overhead
        
        let ranges_size = self.ranges.len() * entry_size;
        
        // Default format size
        let default_format_size = std::mem::size_of::<CharFormat>();
        
        base_size + ranges_size + default_format_size
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    
    fn create_test_format(color: [u8; 4]) -> CharFormat {
        CharFormat {
            color: Some(color),
            size: None,
        }
    }
    
    #[test]
    fn test_new_format_store() {
        let default = CharFormat::default();
        let store = FormatStore::new(default.clone());
        
        // Should return default format for any position
        assert_eq!(store.get_format(0), &default);
        assert_eq!(store.get_format(100), &default);
        assert_eq!(store.get_format(1000), &default);
    }
    
    #[test]
    fn test_set_and_get_format() {
        let default = CharFormat::default();
        let mut store = FormatStore::new(default.clone());
        
        let red = create_test_format([255, 0, 0, 255]);
        store.set_format(10, 20, red.clone());
        
        // Before range
        assert_eq!(store.get_format(5), &default);
        
        // Within range
        assert_eq!(store.get_format(10), &red);
        assert_eq!(store.get_format(15), &red);
        assert_eq!(store.get_format(19), &red);
        
        // After range
        assert_eq!(store.get_format(20), &default);
        assert_eq!(store.get_format(25), &default);
    }
    
    #[test]
    fn test_overlapping_ranges() {
        let default = CharFormat::default();
        let mut store = FormatStore::new(default.clone());
        
        let red = create_test_format([255, 0, 0, 255]);
        let blue = create_test_format([0, 0, 255, 255]);
        
        // Set initial range
        store.set_format(10, 30, red.clone());
        
        // Overlap with a new range
        store.set_format(20, 40, blue.clone());
        
        // Check results
        assert_eq!(store.get_format(15), &red);  // Before overlap
        assert_eq!(store.get_format(25), &blue); // In overlap (blue overwrites)
        assert_eq!(store.get_format(35), &blue); // After original range
    }
    
    #[test]
    fn test_get_ranges() {
        let default = CharFormat::default();
        let mut store = FormatStore::new(default);
        
        let red = create_test_format([255, 0, 0, 255]);
        let blue = create_test_format([0, 0, 255, 255]);
        let green = create_test_format([0, 255, 0, 255]);
        
        store.set_format(10, 20, red.clone());
        store.set_format(30, 40, blue.clone());
        store.set_format(50, 60, green.clone());
        
        // Query range that includes first two ranges
        let ranges = store.get_ranges(0, 45);
        assert_eq!(ranges.len(), 2);
        assert_eq!(ranges[0], (10, 20, &red));
        assert_eq!(ranges[1], (30, 40, &blue));
        
        // Query range that partially overlaps
        let ranges = store.get_ranges(15, 35);
        assert_eq!(ranges.len(), 2);
        assert_eq!(ranges[0], (15, 20, &red));
        assert_eq!(ranges[1], (30, 35, &blue));
        
        // Query range with no overlaps
        let ranges = store.get_ranges(0, 5);
        assert_eq!(ranges.len(), 0);
    }
    
    #[test]
    fn test_invalid_ranges() {
        let default = CharFormat::default();
        let mut store = FormatStore::new(default.clone());
        
        let red = create_test_format([255, 0, 0, 255]);
        
        // Invalid range (start >= end) should be ignored
        store.set_format(20, 10, red.clone());
        assert_eq!(store.get_format(15), &default);
        
        // Empty range should be ignored
        store.set_format(10, 10, red.clone());
        assert_eq!(store.get_format(10), &default);
    }
    
    #[test]
    fn test_compress_consecutive_identical_formats() {
        let default = CharFormat::default();
        let mut store = FormatStore::new(default);
        
        let red = create_test_format([255, 0, 0, 255]);
        
        // Create consecutive ranges with identical formatting
        store.set_format(0, 10, red.clone());
        store.set_format(10, 20, red.clone());
        store.set_format(20, 30, red.clone());
        
        // Before compression, should have 3 ranges
        assert_eq!(store.ranges.len(), 3);
        
        // Compress
        store.compress();
        
        // After compression, should have 1 merged range
        assert_eq!(store.ranges.len(), 1);
        
        // Verify the merged range covers [0, 30)
        assert_eq!(store.get_format(0), &red);
        assert_eq!(store.get_format(15), &red);
        assert_eq!(store.get_format(29), &red);
    }
    
    #[test]
    fn test_compress_non_consecutive_ranges() {
        let default = CharFormat::default();
        let mut store = FormatStore::new(default.clone());
        
        let red = create_test_format([255, 0, 0, 255]);
        
        // Create non-consecutive ranges with identical formatting
        store.set_format(0, 10, red.clone());
        store.set_format(20, 30, red.clone()); // Gap between ranges
        
        // Before compression
        assert_eq!(store.ranges.len(), 2);
        
        // Compress
        store.compress();
        
        // After compression, should still have 2 ranges (not consecutive)
        assert_eq!(store.ranges.len(), 2);
        
        // Verify ranges are still correct
        assert_eq!(store.get_format(5), &red);
        assert_eq!(store.get_format(15), &default); // Gap
        assert_eq!(store.get_format(25), &red);
    }
    
    #[test]
    fn test_compress_different_formats() {
        let default = CharFormat::default();
        let mut store = FormatStore::new(default);
        
        let red = create_test_format([255, 0, 0, 255]);
        let blue = create_test_format([0, 0, 255, 255]);
        
        // Create consecutive ranges with different formatting
        store.set_format(0, 10, red.clone());
        store.set_format(10, 20, blue.clone());
        store.set_format(20, 30, red.clone());
        
        // Before compression
        assert_eq!(store.ranges.len(), 3);
        
        // Compress
        store.compress();
        
        // After compression, should still have 3 ranges (different formats)
        assert_eq!(store.ranges.len(), 3);
        
        // Verify formats are still correct
        assert_eq!(store.get_format(5), &red);
        assert_eq!(store.get_format(15), &blue);
        assert_eq!(store.get_format(25), &red);
    }
    
    #[test]
    fn test_compress_mixed_scenario() {
        let default = CharFormat::default();
        let mut store = FormatStore::new(default);
        
        let red = create_test_format([255, 0, 0, 255]);
        let blue = create_test_format([0, 0, 255, 255]);
        
        // Create a mix: some consecutive identical, some different
        store.set_format(0, 10, red.clone());
        store.set_format(10, 20, red.clone());  // Should merge with previous
        store.set_format(20, 30, blue.clone()); // Different format
        store.set_format(30, 40, blue.clone()); // Should merge with previous
        store.set_format(40, 50, blue.clone()); // Should merge with previous
        
        // Before compression: 5 ranges
        assert_eq!(store.ranges.len(), 5);
        
        // Compress
        store.compress();
        
        // After compression: 2 ranges (red [0,20), blue [20,50))
        assert_eq!(store.ranges.len(), 2);
        
        // Verify formats
        assert_eq!(store.get_format(15), &red);
        assert_eq!(store.get_format(35), &blue);
    }
    
    #[test]
    fn test_compress_empty_store() {
        let default = CharFormat::default();
        let mut store = FormatStore::new(default);
        
        // Compress empty store should not panic
        store.compress();
        assert_eq!(store.ranges.len(), 0);
    }
    
    #[test]
    fn test_compress_single_range() {
        let default = CharFormat::default();
        let mut store = FormatStore::new(default);
        
        let red = create_test_format([255, 0, 0, 255]);
        store.set_format(0, 10, red.clone());
        
        // Compress single range
        store.compress();
        
        // Should still have 1 range
        assert_eq!(store.ranges.len(), 1);
        assert_eq!(store.get_format(5), &red);
    }
    
    #[test]
    fn test_memory_size_empty_store() {
        let default = CharFormat::default();
        let store = FormatStore::new(default);
        
        // Empty store should have base size
        let size = store.memory_size();
        assert!(size > 0, "Memory size should be positive");
        
        // Should be at least the size of the struct itself
        let base_size = std::mem::size_of::<FormatStore>();
        assert!(size >= base_size, "Memory size should be at least base struct size");
    }
    
    #[test]
    fn test_memory_size_with_ranges() {
        let default = CharFormat::default();
        let mut store = FormatStore::new(default);
        
        let red = create_test_format([255, 0, 0, 255]);
        
        // Get initial size
        let initial_size = store.memory_size();
        
        // Add some ranges
        store.set_format(0, 10, red.clone());
        store.set_format(20, 30, red.clone());
        store.set_format(40, 50, red.clone());
        
        // Size should increase
        let size_with_ranges = store.memory_size();
        assert!(size_with_ranges > initial_size, 
                "Memory size should increase after adding ranges");
    }
    
    #[test]
    fn test_memory_size_after_compression() {
        let default = CharFormat::default();
        let mut store = FormatStore::new(default);
        
        let red = create_test_format([255, 0, 0, 255]);
        
        // Add consecutive identical ranges
        store.set_format(0, 10, red.clone());
        store.set_format(10, 20, red.clone());
        store.set_format(20, 30, red.clone());
        
        let size_before = store.memory_size();
        
        // Compress
        store.compress();
        
        let size_after = store.memory_size();
        
        // Size should decrease after compression (fewer ranges)
        assert!(size_after < size_before, 
                "Memory size should decrease after compression");
    }
}
