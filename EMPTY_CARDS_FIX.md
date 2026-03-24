# Empty Cards Bug - Root Cause & Fix

## Problem
Cards in the central display were completely empty - no text visible inside the cards even though:
- Card borders, glow effects, and backgrounds rendered correctly
- Quote data existed in AppState (default quotes were initialized)
- render_quote_card() was being called

## Root Cause Analysis

### Investigation Process
1. Added debug logging to trace:
   - `card_width`, `wrap_width`, `main_size` - all had valid values
   - `main_text_color` - correct (0xFFFFFFFF = white)
   - `edit_text` - text existed (104 characters of Bengali)
   - `galley.rows` - **THIS WAS 0!**

2. The galley (text layout) was producing **zero rows** even though text was appended to the LayoutJob

3. Tested various hypotheses:
   - ❌ Text color transparency - colors were correct
   - ❌ Font size issues - sizes were valid
   - ❌ `line_height` parameter - not the issue
   - ✅ **`job.wrap.max_rows = 0`** - THIS WAS THE BUG!

### The Actual Bug

In `layout_quote_text()` and `render_formatted_text()`:

```rust
// WRONG - This was the bug!
job.wrap.max_rows = 0;  // Setting to 0 means "allow ZERO rows", not "unlimited"
```

In egui's LayoutJob, `max_rows = 0` means "don't allow any rows", which caused the galley to have 0 rows and thus no visible text!

## The Fix

**File**: `src/main.rs`

**Changed in `layout_quote_text()` (line ~2780)**:
```rust
// BEFORE (BROKEN):
job.wrap.max_rows = 0;  // This prevented any rows from being created!
job.first_row_min_height = 0.0;

// AFTER (FIXED):
// Don't set max_rows at all (default is unlimited)
job.first_row_min_height = 0.0;
```

**Changed in `render_formatted_text()` (line ~2690)**:
```rust
// BEFORE (BROKEN):
job.wrap.max_rows = 0; // No limit
job.first_row_min_height = 0.0;

// AFTER (FIXED):
// Don't set max_rows (default is unlimited)
job.first_row_min_height = 0.0;
```

## Secondary Issue Found & Fixed

### Old Settings File
The app was loading from `settings.json` in the current directory which had old values:
- `main_text_size: 24` (old default)
- `sub_text_size: 14` (old default)
- `main_line_gap: 1.6` (old default)
- `between_gap: 15` (old default)

**Solution**: Delete `settings.json` to use new defaults (16, 12, 1.2, 8)

## Results

After the fix:
- ✅ Cards display text correctly
- ✅ Bengali text renders properly
- ✅ Tight spacing (1.2x line height)
- ✅ Smaller default fonts (16px main, 12px sub)
- ✅ Fast performance (no continuous repainting)

## Key Learnings

1. **egui LayoutJob.wrap.max_rows semantics**:
   - `max_rows = 0` means "allow zero rows" (no text)
   - `max_rows = None` (default) means unlimited rows
   - Don't set it unless you need to limit rows

2. **Debug strategy**:
   - Trace the galley output (rows count, rect size)
   - Check if LayoutJob is being populated correctly
   - Test by removing suspected problematic settings one by one

3. **Settings persistence**:
   - Old settings files can override code defaults
   - Always check for saved config files when debugging
   - Consider migration logic for breaking changes

## Files Modified

- `src/main.rs`:
  - `layout_quote_text()` - Removed `job.wrap.max_rows = 0`
  - `render_formatted_text()` - Removed `job.wrap.max_rows = 0`
  - `render_quote_card()` - Removed debug logging
  - Kept all performance fixes and tight spacing improvements

## Testing

To test the fix:
1. Delete `settings.json` if it exists
2. Run `cargo build --release`
3. Run `.\target\release\frontend.exe`
4. Cards should display Bengali text with proper spacing
