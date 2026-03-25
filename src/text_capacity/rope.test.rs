#[cfg(test)]
mod tests {
    use crate::text_capacity::rope::{RopeBuffer, MmapRopeBuffer};
    use std::fs::File;
    use std::io::Write;
    use std::path::Path;

    #[test]
    fn test_new_empty_buffer() {
        let buffer = RopeBuffer::new();
        assert_eq!(buffer.len(), 0);
        assert!(buffer.is_empty());
    }

    #[test]
    fn test_from_string_small() {
        let text = "Hello, World!".to_string();
        let buffer = RopeBuffer::from_string(text.clone());
        assert_eq!(buffer.len(), text.len());
        assert_eq!(buffer.slice(0, buffer.len()), text);
    }

    #[test]
    fn test_from_string_large() {
        let text = "a".repeat(10000);
        let buffer = RopeBuffer::from_string(text.clone());
        assert_eq!(buffer.len(), text.len());
        assert_eq!(buffer.slice(0, buffer.len()), text);
    }

    #[test]
    fn test_insert_at_beginning() {
        let mut buffer = RopeBuffer::from_string("World".to_string());
        buffer.insert(0, "Hello ");
        assert_eq!(buffer.slice(0, buffer.len()), "Hello World");
    }

    #[test]
    fn test_insert_at_end() {
        let mut buffer = RopeBuffer::from_string("Hello".to_string());
        buffer.insert(buffer.len(), " World");
        assert_eq!(buffer.slice(0, buffer.len()), "Hello World");
    }

    #[test]
    fn test_insert_in_middle() {
        let mut buffer = RopeBuffer::from_string("Hello World".to_string());
        buffer.insert(6, "Beautiful ");
        assert_eq!(buffer.slice(0, buffer.len()), "Hello Beautiful World");
    }

    #[test]
    fn test_delete_single_char() {
        let mut buffer = RopeBuffer::from_string("Hello".to_string());
        buffer.delete(1, 2); // Delete 'e'
        assert_eq!(buffer.slice(0, buffer.len()), "Hllo");
    }

    #[test]
    fn test_delete_range() {
        let mut buffer = RopeBuffer::from_string("Hello World".to_string());
        buffer.delete(5, 11); // Delete " World"
        assert_eq!(buffer.slice(0, buffer.len()), "Hello");
    }

    #[test]
    fn test_delete_entire_buffer() {
        let mut buffer = RopeBuffer::from_string("Hello".to_string());
        buffer.delete(0, buffer.len());
        assert_eq!(buffer.len(), 0);
        assert!(buffer.is_empty());
    }

    #[test]
    fn test_slice_full() {
        let text = "Hello World".to_string();
        let buffer = RopeBuffer::from_string(text.clone());
        assert_eq!(buffer.slice(0, buffer.len()), text);
    }

    #[test]
    fn test_slice_partial() {
        let buffer = RopeBuffer::from_string("Hello World".to_string());
        assert_eq!(buffer.slice(0, 5), "Hello");
        assert_eq!(buffer.slice(6, 11), "World");
        assert_eq!(buffer.slice(2, 9), "llo Wor");
    }

    #[test]
    fn test_slice_out_of_bounds() {
        let buffer = RopeBuffer::from_string("Hello".to_string());
        assert_eq!(buffer.slice(0, 100), "Hello");
        assert_eq!(buffer.slice(10, 20), "");
    }

    #[test]
    fn test_char_at() {
        let buffer = RopeBuffer::from_string("Hello".to_string());
        assert_eq!(buffer.char_at(0), Some('H'));
        assert_eq!(buffer.char_at(1), Some('e'));
        assert_eq!(buffer.char_at(4), Some('o'));
        assert_eq!(buffer.char_at(5), None);
    }

    #[test]
    fn test_char_at_unicode() {
        let buffer = RopeBuffer::from_string("Hello 🌍".to_string());
        assert_eq!(buffer.char_at(6), Some('🌍'));
    }

    #[test]
    fn test_len_after_operations() {
        let mut buffer = RopeBuffer::new();
        assert_eq!(buffer.len(), 0);
        
        buffer.insert(0, "Hello");
        assert_eq!(buffer.len(), 5);
        
        buffer.insert(5, " World");
        assert_eq!(buffer.len(), 11);
        
        buffer.delete(5, 11);
        assert_eq!(buffer.len(), 5);
    }

    #[test]
    fn test_multiple_inserts() {
        let mut buffer = RopeBuffer::new();
        buffer.insert(0, "a");
        buffer.insert(1, "b");
        buffer.insert(2, "c");
        buffer.insert(0, "x");
        assert_eq!(buffer.slice(0, buffer.len()), "xabc");
    }

    #[test]
    fn test_insert_large_text() {
        let mut buffer = RopeBuffer::new();
        let large_text = "x".repeat(10000);
        buffer.insert(0, &large_text);
        assert_eq!(buffer.len(), 10000);
        assert_eq!(buffer.slice(0, 100), "x".repeat(100));
    }

    #[test]
    fn test_delete_from_middle() {
        let mut buffer = RopeBuffer::from_string("abcdefghij".to_string());
        buffer.delete(3, 7); // Delete "defg"
        assert_eq!(buffer.slice(0, buffer.len()), "abchij");
    }

    #[test]
    fn test_empty_operations() {
        let mut buffer = RopeBuffer::new();
        buffer.insert(0, "");
        assert_eq!(buffer.len(), 0);
        
        buffer.delete(0, 0);
        assert_eq!(buffer.len(), 0);
        
        assert_eq!(buffer.slice(0, 0), "");
    }

    #[test]
    fn test_unicode_handling() {
        let text = "Hello 世界 🌍".to_string();
        let buffer = RopeBuffer::from_string(text.clone());
        assert_eq!(buffer.slice(0, buffer.len()), text);
        
        // Test char_at with unicode
        assert_eq!(buffer.char_at(6), Some('世'));
        assert_eq!(buffer.char_at(7), Some('界'));
        assert_eq!(buffer.char_at(9), Some('🌍'));
    }

    #[test]
    fn test_insert_unicode() {
        let mut buffer = RopeBuffer::from_string("Hello ".to_string());
        buffer.insert(6, "世界");
        assert_eq!(buffer.slice(0, buffer.len()), "Hello 世界");
    }

    #[test]
    fn test_delete_unicode() {
        let mut buffer = RopeBuffer::from_string("Hello 世界 World".to_string());
        buffer.delete(6, 8); // Delete "世界"
        assert_eq!(buffer.slice(0, buffer.len()), "Hello  World");
    }

    #[test]
    #[should_panic(expected = "out of bounds")]
    fn test_insert_out_of_bounds() {
        let mut buffer = RopeBuffer::from_string("Hello".to_string());
        buffer.insert(10, "World");
    }

    // MmapRopeBuffer tests
    #[test]
    fn test_mmap_buffer_creation() {
        let test_path = "test_mmap_creation.txt";
        
        // Create test file
        let mut file = File::create(test_path).unwrap();
        writeln!(file, "Line 1").unwrap();
        writeln!(file, "Line 2").unwrap();
        writeln!(file, "Line 3").unwrap();
        drop(file);
        
        // Test loading
        let buffer = MmapRopeBuffer::open(Path::new(test_path)).unwrap();
        assert_eq!(buffer.line_count(), 4); // 3 lines + 1 empty line after final newline
        
        // Clean up
        std::fs::remove_file(test_path).ok();
    }

    #[test]
    fn test_mmap_buffer_get_lines() {
        let test_path = "test_mmap_get_lines.txt";
        
        // Create test file
        let mut file = File::create(test_path).unwrap();
        writeln!(file, "Line 1").unwrap();
        writeln!(file, "Line 2").unwrap();
        writeln!(file, "Line 3").unwrap();
        drop(file);
        
        // Test get_lines
        let buffer = MmapRopeBuffer::open(Path::new(test_path)).unwrap();
        assert_eq!(buffer.get_lines(0, 1), "Line 1\n");
        assert_eq!(buffer.get_lines(1, 2), "Line 2\n");
        assert_eq!(buffer.get_lines(0, 2), "Line 1\nLine 2\n");
        assert_eq!(buffer.get_lines(0, 3), "Line 1\nLine 2\nLine 3\n");
        
        // Clean up
        std::fs::remove_file(test_path).ok();
    }

    #[test]
    fn test_mmap_buffer_no_trailing_newline() {
        let test_path = "test_mmap_no_newline.txt";
        
        // Create test file without trailing newline
        let mut file = File::create(test_path).unwrap();
        write!(file, "Line 1\nLine 2\nLine 3").unwrap();
        drop(file);
        
        // Test
        let buffer = MmapRopeBuffer::open(Path::new(test_path)).unwrap();
        assert_eq!(buffer.line_count(), 3); // 3 lines, no trailing newline
        assert_eq!(buffer.get_lines(2, 3), "Line 3");
        
        // Clean up
        std::fs::remove_file(test_path).ok();
    }

    #[test]
    fn test_mmap_buffer_empty_file() {
        let test_path = "test_mmap_empty.txt";
        
        // Create empty file
        File::create(test_path).unwrap();
        
        // Test
        let buffer = MmapRopeBuffer::open(Path::new(test_path)).unwrap();
        assert_eq!(buffer.line_count(), 0);
        assert_eq!(buffer.get_lines(0, 1), "");
        
        // Clean up
        std::fs::remove_file(test_path).ok();
    }

    #[test]
    fn test_mmap_buffer_single_line() {
        let test_path = "test_mmap_single.txt";
        
        // Create single line file
        let mut file = File::create(test_path).unwrap();
        write!(file, "Single line").unwrap();
        drop(file);
        
        // Test
        let buffer = MmapRopeBuffer::open(Path::new(test_path)).unwrap();
        assert_eq!(buffer.line_count(), 1);
        assert_eq!(buffer.get_lines(0, 1), "Single line");
        
        // Clean up
        std::fs::remove_file(test_path).ok();
    }

    #[test]
    fn test_mmap_buffer_out_of_bounds() {
        let test_path = "test_mmap_bounds.txt";
        
        // Create test file
        let mut file = File::create(test_path).unwrap();
        writeln!(file, "Line 1").unwrap();
        writeln!(file, "Line 2").unwrap();
        drop(file);
        
        // Test out of bounds access
        let buffer = MmapRopeBuffer::open(Path::new(test_path)).unwrap();
        assert_eq!(buffer.get_lines(10, 20), ""); // Start beyond file
        assert_eq!(buffer.get_lines(0, 100), "Line 1\nLine 2\n"); // End beyond file
        
        // Clean up
        std::fs::remove_file(test_path).ok();
    }
}
