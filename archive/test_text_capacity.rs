// Manual test file for text_capacity features
// Run with: cargo run --example test_text_capacity

use frontend::text_capacity::rope::RopeBuffer;
use frontend::text_capacity::format::FormatStore;
use frontend::CharFormat;

fn main() {
    println!("=== Testing RopeBuffer ===\n");
    
    // Test 1: Create and manipulate text
    let mut buffer = RopeBuffer::new();
    buffer.insert(0, "Hello, ");
    buffer.insert(7, "World!");
    println!("Buffer content: {}", buffer.slice(0, buffer.len()));
    println!("Buffer length: {}", buffer.len());
    
    // Test 2: Large text
    let large_text = "x".repeat(1_000_000);
    let mut large_buffer = RopeBuffer::from_string(large_text);
    println!("\nLarge buffer length: {} characters", large_buffer.len());
    
    // Test 3: Insert into large buffer
    large_buffer.insert(500_000, " INSERTED ");
    println!("After insertion: {} characters", large_buffer.len());
    
    // Test 4: Delete from large buffer
    large_buffer.delete(500_000, 500_010);
    println!("After deletion: {} characters", large_buffer.len());
    
    println!("\n=== Testing FormatStore ===\n");
    
    // Test 5: Format store
    let mut store = FormatStore::new(CharFormat::default());
    
    let red = CharFormat {
        color: Some([255, 0, 0, 255]),
        size: None,
    };
    
    let blue = CharFormat {
        color: Some([0, 0, 255, 255]),
        size: None,
    };
    
    store.set_format(0, 100, red.clone());
    store.set_format(100, 200, blue.clone());
    
    println!("Format at position 50: {:?}", store.get_format(50));
    println!("Format at position 150: {:?}", store.get_format(150));
    
    let ranges = store.get_ranges(0, 200);
    println!("Number of format ranges: {}", ranges.len());
    
    println!("\n=== All tests completed successfully! ===");
}
