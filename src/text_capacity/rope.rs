// Rope Text Buffer Implementation
//
// Provides efficient text storage using a rope data structure (balanced tree of text chunks).
// Supports O(log n) insertions, deletions, and random access for large text volumes.

const CHUNK_SIZE: usize = 4096; // 4KB chunks for leaf nodes
const MAX_CHUNK_SIZE: usize = 8192; // 8KB max before splitting

/// Efficient text storage using rope data structure
pub struct RopeBuffer {
    root: Option<Box<RopeNode>>,
    total_len: usize,
}

/// Internal node structure for the rope tree
struct RopeNode {
    // Leaf nodes store actual text chunks (4KB-8KB each)
    text: Option<String>,
    // Internal nodes store children
    left: Option<Box<RopeNode>>,
    right: Option<Box<RopeNode>>,
    // Metadata for fast indexing
    weight: usize,  // Total chars in left subtree (or text length for leaf nodes)
    height: u8,     // For AVL balancing
}

impl RopeNode {
    /// Create a new leaf node with text
    fn new_leaf(text: String) -> Self {
        let weight = text.len();
        RopeNode {
            text: Some(text),
            left: None,
            right: None,
            weight,
            height: 1,
        }
    }

    /// Create a new internal node with children
    fn new_internal(left: Box<RopeNode>, right: Box<RopeNode>) -> Self {
        let weight = left.weight + left.right.as_ref().map_or(0, |r| r.weight);
        let height = 1 + left.height.max(right.height);
        RopeNode {
            text: None,
            left: Some(left),
            right: Some(right),
            weight,
            height,
        }
    }

    /// Check if this is a leaf node
    fn is_leaf(&self) -> bool {
        self.text.is_some()
    }

    /// Get the total length of text in this subtree
    fn len(&self) -> usize {
        if self.is_leaf() {
            self.weight
        } else {
            self.weight + self.right.as_ref().map_or(0, |r| r.len())
        }
    }

    /// Get balance factor for AVL balancing
    fn balance_factor(&self) -> i16 {
        let left_height = self.left.as_ref().map_or(0, |n| n.height);
        let right_height = self.right.as_ref().map_or(0, |n| n.height);
        left_height as i16 - right_height as i16
    }

    /// Update height based on children
    fn update_height(&mut self) {
        let left_height = self.left.as_ref().map_or(0, |n| n.height);
        let right_height = self.right.as_ref().map_or(0, |n| n.height);
        self.height = 1 + left_height.max(right_height);
    }

    /// Update weight based on left subtree
    fn update_weight(&mut self) {
        if !self.is_leaf() {
            self.weight = self.left.as_ref().map_or(0, |n| n.len());
        }
    }

    /// Rotate right for AVL balancing
    fn rotate_right(mut self: Box<Self>) -> Box<RopeNode> {
        let mut new_root = self.left.take().unwrap();
        self.left = new_root.right.take();
        self.update_height();
        self.update_weight();
        new_root.right = Some(self);
        new_root.update_height();
        new_root.update_weight();
        new_root
    }

    /// Rotate left for AVL balancing
    fn rotate_left(mut self: Box<Self>) -> Box<RopeNode> {
        let mut new_root = self.right.take().unwrap();
        self.right = new_root.left.take();
        self.update_height();
        self.update_weight();
        new_root.left = Some(self);
        new_root.update_height();
        new_root.update_weight();
        new_root
    }

    /// Rebalance the tree using AVL rotations
    fn rebalance(mut self: Box<Self>) -> Box<RopeNode> {
        self.update_height();
        self.update_weight();

        let balance = self.balance_factor();

        // Left heavy
        if balance > 1 {
            if let Some(ref left) = self.left {
                if left.balance_factor() < 0 {
                    // Left-Right case
                    let left = self.left.take().unwrap();
                    self.left = Some(left.rotate_left());
                }
            }
            return self.rotate_right();
        }

        // Right heavy
        if balance < -1 {
            if let Some(ref right) = self.right {
                if right.balance_factor() > 0 {
                    // Right-Left case
                    let right = self.right.take().unwrap();
                    self.right = Some(right.rotate_right());
                }
            }
            return self.rotate_left();
        }

        self
    }
}

impl RopeBuffer {
    /// Create new empty buffer
    pub fn new() -> Self {
        RopeBuffer {
            root: None,
            total_len: 0,
        }
    }

    /// Create from existing string (splits into chunks)
    pub fn from_string(s: String) -> Self {
        if s.is_empty() {
            return Self::new();
        }

        let mut buffer = Self::new();
        
        // Split into chunks and build tree
        let chunks: Vec<String> = s
            .chars()
            .collect::<Vec<_>>()
            .chunks(CHUNK_SIZE)
            .map(|chunk| chunk.iter().collect())
            .collect();

        // Build balanced tree from chunks
        if let Some(root) = Self::build_tree(&chunks, 0, chunks.len()) {
            buffer.total_len = s.len();
            buffer.root = Some(root);
        }

        buffer
    }

    /// Build a balanced tree from a slice of text chunks
    fn build_tree(chunks: &[String], start: usize, end: usize) -> Option<Box<RopeNode>> {
        if start >= end {
            return None;
        }

        if start + 1 == end {
            return Some(Box::new(RopeNode::new_leaf(chunks[start].clone())));
        }

        let mid = (start + end) / 2;
        let left = Self::build_tree(chunks, start, mid)?;
        let right = Self::build_tree(chunks, mid, end)?;

        Some(Box::new(RopeNode::new_internal(left, right)))
    }

    /// Insert text at position (O(log n))
    pub fn insert(&mut self, pos: usize, text: &str) {
        if text.is_empty() {
            return;
        }

        if pos > self.total_len {
            panic!("Insert position {} out of bounds (len: {})", pos, self.total_len);
        }

        let text_len = text.len();
        
        if let Some(root) = self.root.take() {
            self.root = Some(Self::insert_recursive(root, pos, text));
        } else {
            // Empty buffer, create new leaf
            self.root = Some(Box::new(RopeNode::new_leaf(text.to_string())));
        }

        self.total_len += text_len;
    }

    /// Recursive insert helper
    fn insert_recursive(mut node: Box<RopeNode>, pos: usize, text: &str) -> Box<RopeNode> {
        if node.is_leaf() {
            // Insert into leaf node
            let mut leaf_text = node.text.take().unwrap();
            let char_pos = leaf_text.chars().take(pos).map(|c| c.len_utf8()).sum();
            leaf_text.insert_str(char_pos, text);

            // Check if we need to split the leaf
            if leaf_text.len() > MAX_CHUNK_SIZE {
                let mid = leaf_text.len() / 2;
                let right_text = leaf_text.split_off(mid);
                let left = Box::new(RopeNode::new_leaf(leaf_text));
                let right = Box::new(RopeNode::new_leaf(right_text));
                Box::new(RopeNode::new_internal(left, right)).rebalance()
            } else {
                Box::new(RopeNode::new_leaf(leaf_text))
            }
        } else {
            // Insert into internal node
            if pos <= node.weight {
                // Insert into left subtree
                let left = node.left.take().unwrap();
                node.left = Some(Self::insert_recursive(left, pos, text));
            } else {
                // Insert into right subtree
                let right = node.right.take().unwrap();
                node.right = Some(Self::insert_recursive(right, pos - node.weight, text));
            }
            node.rebalance()
        }
    }

    /// Delete range (O(log n))
    pub fn delete(&mut self, start: usize, end: usize) {
        if start >= end || start >= self.total_len {
            return;
        }

        let end = end.min(self.total_len);
        let delete_len = end - start;

        if let Some(root) = self.root.take() {
            self.root = Self::delete_recursive(root, start, end);
        }

        self.total_len -= delete_len;
    }

    /// Recursive delete helper
    fn delete_recursive(mut node: Box<RopeNode>, start: usize, end: usize) -> Option<Box<RopeNode>> {
        if node.is_leaf() {
            let leaf_text = node.text.take().unwrap();
            let len = leaf_text.len();

            if start == 0 && end >= len {
                // Delete entire leaf
                return None;
            }

            // Convert character positions to byte positions
            let chars: Vec<char> = leaf_text.chars().collect();
            let start_char = start.min(chars.len());
            let end_char = end.min(chars.len());

            let new_text: String = chars.iter()
                .enumerate()
                .filter(|(i, _)| *i < start_char || *i >= end_char)
                .map(|(_, c)| c)
                .collect();

            if new_text.is_empty() {
                None
            } else {
                Some(Box::new(RopeNode::new_leaf(new_text)))
            }
        } else {
            let node_len = node.len();
            
            if start == 0 && end >= node_len {
                // Delete entire subtree
                return None;
            }

            if end <= node.weight {
                // Delete only from left subtree
                let left = node.left.take().unwrap();
                node.left = Self::delete_recursive(left, start, end);
            } else if start >= node.weight {
                // Delete only from right subtree
                let right = node.right.take().unwrap();
                node.right = Self::delete_recursive(right, start - node.weight, end - node.weight);
            } else {
                // Delete spans both subtrees
                let left = node.left.take().unwrap();
                let right = node.right.take().unwrap();
                node.left = Self::delete_recursive(left, start, node.weight);
                node.right = Self::delete_recursive(right, 0, end - node.weight);
            }

            // Handle case where one or both children are gone
            match (node.left.take(), node.right.take()) {
                (Some(left), Some(right)) => {
                    node.left = Some(left);
                    node.right = Some(right);
                    Some(node.rebalance())
                }
                (Some(child), None) | (None, Some(child)) => Some(child),
                (None, None) => None,
            }
        }
    }

    /// Get substring (O(log n + k) where k is output length)
    pub fn slice(&self, start: usize, end: usize) -> String {
        if start >= end || start >= self.total_len {
            return String::new();
        }

        let end = end.min(self.total_len);
        let mut result = String::new();

        if let Some(ref root) = self.root {
            Self::slice_recursive(root, start, end, &mut result);
        }

        result
    }

    /// Recursive slice helper
    fn slice_recursive(node: &RopeNode, start: usize, end: usize, result: &mut String) {
        if node.is_leaf() {
            let text = node.text.as_ref().unwrap();
            let chars: Vec<char> = text.chars().collect();
            let start_char = start.min(chars.len());
            let end_char = end.min(chars.len());
            
            for i in start_char..end_char {
                result.push(chars[i]);
            }
        } else {
            let node_len = node.len();
            
            if start >= node_len || end == 0 {
                return;
            }

            // Process left subtree
            if start < node.weight && end > 0 {
                if let Some(ref left) = node.left {
                    Self::slice_recursive(left, start, end.min(node.weight), result);
                }
            }

            // Process right subtree
            if end > node.weight {
                if let Some(ref right) = node.right {
                    let right_start = if start > node.weight { start - node.weight } else { 0 };
                    Self::slice_recursive(right, right_start, end - node.weight, result);
                }
            }
        }
    }

    /// Get character at position (O(log n))
    pub fn char_at(&self, pos: usize) -> Option<char> {
        if pos >= self.total_len {
            return None;
        }

        self.root.as_ref().and_then(|root| Self::char_at_recursive(root, pos))
    }

    /// Recursive char_at helper
    fn char_at_recursive(node: &RopeNode, pos: usize) -> Option<char> {
        if node.is_leaf() {
            let text = node.text.as_ref().unwrap();
            text.chars().nth(pos)
        } else {
            if pos < node.weight {
                node.left.as_ref().and_then(|left| Self::char_at_recursive(left, pos))
            } else {
                node.right.as_ref().and_then(|right| Self::char_at_recursive(right, pos - node.weight))
            }
        }
    }

    /// Total character count
    pub fn len(&self) -> usize {
        self.total_len
    }

    /// Check if buffer is empty
    pub fn is_empty(&self) -> bool {
        self.total_len == 0
    }
}

impl Default for RopeBuffer {
    fn default() -> Self {
        Self::new()
    }
}

/// Memory-mapped text storage for large content (>10MB)
pub struct MmapRopeBuffer {
    mmap: memmap2::Mmap,
    index: Vec<LineIndex>,
    path: std::path::PathBuf,
}

/// Line index for fast line lookup in memory-mapped buffer
struct LineIndex {
    byte_offset: u64,
    char_offset: usize,
}

impl MmapRopeBuffer {
    /// Load from file path
    pub fn open(path: &std::path::Path) -> Result<Self, std::io::Error> {
        use std::fs::File;
        
        // Open the file
        let file = File::open(path)?;
        
        // Create memory-mapped view
        let mmap = unsafe { memmap2::Mmap::map(&file)? };
        
        // Build line index
        let index = Self::build_line_index(&mmap);
        
        Ok(MmapRopeBuffer {
            mmap,
            index,
            path: path.to_path_buf(),
        })
    }
    
    /// Build line index by scanning the memory-mapped content
    fn build_line_index(mmap: &memmap2::Mmap) -> Vec<LineIndex> {
        let mut index = vec![LineIndex {
            byte_offset: 0,
            char_offset: 0,
        }];
        
        let content = std::str::from_utf8(mmap).unwrap_or("");
        let mut char_offset = 0usize;
        
        for (byte_idx, ch) in content.char_indices() {
            char_offset += 1;
            if ch == '\n' {
                // Next line starts after the newline
                let next_byte_offset = (byte_idx + ch.len_utf8()) as u64;
                index.push(LineIndex {
                    byte_offset: next_byte_offset,
                    char_offset,
                });
            }
        }
        
        index
    }
    
    /// Get line range as string slice
    pub fn get_lines(&self, start_line: usize, end_line: usize) -> &str {
        if start_line >= self.index.len() {
            return "";
        }
        
        let end_line = end_line.min(self.index.len());
        if start_line >= end_line {
            return "";
        }
        
        let start_byte = self.index[start_line].byte_offset as usize;
        let end_byte = if end_line < self.index.len() {
            self.index[end_line].byte_offset as usize
        } else {
            self.mmap.len()
        };
        
        let slice = &self.mmap[start_byte..end_byte];
        std::str::from_utf8(slice).unwrap_or("")
    }
    
    /// Total line count
    pub fn line_count(&self) -> usize {
        // The index contains one entry per line start
        // If the file is empty, there are 0 lines
        // If the file has content, the number of lines is:
        // - index.len() if the file ends with a newline (last entry is for empty line after final \n)
        // - index.len() if the file doesn't end with newline (we count the last partial line)
        if self.mmap.is_empty() {
            0
        } else {
            // Check if the last byte is a newline
            let last_byte = self.mmap[self.mmap.len() - 1];
            if last_byte == b'\n' {
                // File ends with newline, so index.len() - 1 complete lines
                // But we want to count the empty line after the final newline
                self.index.len()
            } else {
                // File doesn't end with newline, so we have index.len() lines
                // (the last line is partial)
                self.index.len()
            }
        }
    }
}

#[cfg(test)]
#[path = "rope.test.rs"]
mod tests;
