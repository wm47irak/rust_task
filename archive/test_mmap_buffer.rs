// Temporary test file to verify MmapRopeBuffer implementation
use std::fs::File;
use std::io::Write;
use std::path::Path;

fn main() {
    // Create a test file
    let test_path = "test_mmap_file.txt";
    let mut file = File::create(test_path).unwrap();
    writeln!(file, "Line 1").unwrap();
    writeln!(file, "Line 2").unwrap();
    writeln!(file, "Line 3").unwrap();
    write!(file, "Line 4").unwrap(); // No newline at end
    drop(file);

    // Test MmapRopeBuffer
    println!("Testing MmapRopeBuffer...");
    
    // This would test the implementation
    // let buffer = MmapRopeBuffer::open(Path::new(test_path)).unwrap();
    // println!("Line count: {}", buffer.line_count());
    // println!("Lines 0-2: {}", buffer.get_lines(0, 2));
    
    // Clean up
    std::fs::remove_file(test_path).ok();
}
