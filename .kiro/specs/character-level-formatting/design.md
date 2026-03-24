# Design Document: Character-Level Formatting

## Overview

Add the ability to select individual characters in quote text and apply custom color and size to each character independently. This allows users to emphasize specific words or letters with different colors and sizes.

## Core Data Structure

```rust
// Add to Quote struct
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Quote {
    pub main_text: String,
    pub sub_text: String,
    pub is_hidden: bool,
    
    // NEW: Character-level formatting
    pub main_text_formats: Vec<CharFormat>,  // One entry per character in main_text
    pub sub_text_formats: Vec<CharFormat>,   // One entry per character in sub_text
}

// Character formatting data
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CharFormat {
    pub color: Option<Color32>,  // None = use default text color
    pub size: Option<f32>,       // None = use default text size
}

impl Default for CharFormat {
    fn default() -> Self {
        Self {
            color: None,
            size: None,
        }
    }
}
```

## UI Components

### 1. Character Selection
- Click and drag to select characters in text
- Selected characters show highlight background
- Selection stored as `(start_index, end_index)`

### 2. Format Toolbar (appears when text is selected)
- Color picker button → opens color palette
- Size buttons: A+ (increase), A- (decrease), Reset
- Appears above or below selected text

### 3. Rendering
- Iterate through each character
- Apply custom color/size if CharFormat exists
- Fall back to default if CharFormat is None

## Simple Algorithm

### Applying Format to Selection

```rust
fn apply_format_to_selection(
    quote: &mut Quote,
    is_main_text: bool,
    start: usize,
    end: usize,
    color: Option<Color32>,
    size: Option<f32>,
) {
    let formats = if is_main_text {
        &mut quote.main_text_formats
    } else {
        &mut quote.sub_text_formats
    };
    
    // Ensure formats vec matches text length
    let text_len = if is_main_text {
        quote.main_text.len()
    } else {
        quote.sub_text.len()
    };
    
    if formats.len() != text_len {
        formats.resize(text_len, CharFormat::default());
    }
    
    // Apply format to selected range
    for i in start..end {
        if let Some(c) = color {
            formats[i].color = Some(c);
        }
        if let Some(s) = size {
            formats[i].size = Some(s);
        }
    }
}
```

### Rendering Formatted Text

```rust
fn render_formatted_text(
    ui: &mut Ui,
    text: &str,
    formats: &[CharFormat],
    default_color: Color32,
    default_size: f32,
) {
    ui.horizontal_wrapped(|ui| {
        for (i, ch) in text.chars().enumerate() {
            let format = formats.get(i).unwrap_or(&CharFormat::default());
            
            let color = format.color.unwrap_or(default_color);
            let size = format.size.unwrap_or(default_size);
            
            ui.label(
                RichText::new(ch.to_string())
                    .color(color)
                    .size(size)
            );
        }
    });
}
```

## UI Flow

```
1. User clicks on text → enters edit mode
2. User drags to select characters → highlight appears
3. Format toolbar appears with options:
   - Color picker (shows palette)
   - A+ button (increase size by 2px)
   - A- button (decrease size by 2px)
   - Reset button (clear formatting)
4. User clicks color → applies to selection
5. User clicks A+/A- → adjusts size for selection
6. Changes auto-save to current card
7. Formatted text syncs to cloud
```

## Storage Format

```json
{
  "main_text": "Hello World",
  "sub_text": "Welcome",
  "is_hidden": false,
  "main_text_formats": [
    {"color": null, "size": null},           // H
    {"color": [255,0,0,255], "size": 24.0},  // e (red, 24px)
    {"color": [255,0,0,255], "size": 24.0},  // l (red, 24px)
    {"color": [255,0,0,255], "size": 24.0},  // l (red, 24px)
    {"color": [255,0,0,255], "size": 24.0},  // o (red, 24px)
    {"color": null, "size": null},           // space
    {"color": [0,0,255,255], "size": 30.0},  // W (blue, 30px)
    {"color": null, "size": null},           // o
    {"color": null, "size": null},           // r
    {"color": null, "size": null},           // l
    {"color": null, "size": null}            // d
  ],
  "sub_text_formats": []
}
```

## Implementation Steps

1. Add `CharFormat` struct and fields to `Quote`
2. Add selection tracking to edit mode
3. Add format toolbar UI
4. Implement format application logic
5. Implement formatted text rendering
6. Update save/load to handle new fields
7. Update cloud sync API to include formats

## Key Considerations

- Keep it simple: no font changes, no bold/italic, just color and size
- Selection works character-by-character (not word-by-word)
- Formats persist across edits (if text changes, formats may need adjustment)
- Default behavior: if no format exists, use default color/size
- Cloud sync: formats are part of quote data, sync automatically
