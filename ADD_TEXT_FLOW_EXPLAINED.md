# Add Custom Text Flow - How It Should Work

## Expected Behavior

### 1. Typing in "ADD CUSTOM TEXT" Field
When you type in the main text input field in the "ADD CUSTOM TEXT" section:

**What happens:**
- Text goes into `state.main_text_input`
- `state.editing_quote_index` should be `None` (not editing existing quote)
- A preview card should appear at TOP of central display
- Preview shows your text in real-time as you type

**Code location:** `src/main.rs` line ~3935
```rust
// 1. If user is typing in the Add Quote boxes, show that preview at the top.
if !state.main_text_input.is_empty() && state.editing_quote_index.is_none() {
    render_quote_card(
        ctx,
        ui,
        state,
        _window,
        None,  // None means "preview mode"
        shaper,
        ui.id().with("preview_quote_card"),
    );
    ui.add_space(30.0);
}
```

### 2. Clicking "+ Add Text" Button
When you click the "+ Add Text" button:

**What happens:**
- Calls `state.save_current_input()`
- Checks if `main_text_input` is empty (returns if empty)
- Creates a new `Quote` object
- Inserts it at position 0 (top of list)
- Saves to `settings.json`
- Clears the input fields
- The new quote appears in the central display AND in the TEXT LIST

**Code location:** `src/main.rs` line ~4513
```rust
if add_response.clicked() {
    state.save_current_input();
}
```

**Code location:** `src/main.rs` line ~1688-1712
```rust
pub fn save_current_input(&mut self) {
    let main = self.main_text_input.trim().to_string();
    if main.is_empty() {
        return;  // Don't save empty text
    }
    let sub = self.sub_text_input.trim().to_string();

    if let Some(edit_idx) = self.editing_quote_index.take() {
        // Editing existing quote
        // ...
    } else {
        // Adding NEW quote
        self.add_quote(main, sub);
    }

    self.main_text_input.clear();
    self.sub_text_input.clear();
}
```

### 3. Quote is Added to List
**Code location:** `src/main.rs` line ~1426-1450
```rust
pub fn add_quote(&mut self, main: String, sub: String) {
    let quote = Quote {
        main_text: main.clone(),
        sub_text: sub.clone(),
        is_hidden: false,
        // ... other fields ...
    };

    // New quotes go to the top (most recent first)
    self.quotes.insert(0, quote);
    self.current_quote_index = 0;
    self.save();  // Saves to settings.json
}
```

## Potential Issues

### Issue 1: Preview Not Showing
**Symptom:** You type in ADD CUSTOM TEXT but don't see preview at top of central display

**Possible causes:**
1. `state.editing_quote_index` is not None (you're in edit mode)
2. The central display is scrolled down (scroll to top to see preview)
3. Text color matches background (can't see the text)

**Solution:** Click on empty space in central display to clear edit mode, then try typing again

### Issue 2: Text Not Saving
**Symptom:** You click "+ Add Text" but nothing happens

**Possible causes:**
1. `main_text_input` is empty or only whitespace
2. The button click is not registering
3. File permissions issue (can't write to settings.json)

**Debug steps:**
1. Check if `settings.json` file exists in the app directory
2. Check if you have write permissions
3. Try typing at least one non-space character

### Issue 3: Only 10 Quotes Showing
**Symptom:** TEXT LIST only shows 10 quotes, can't see more

**Solution:** ✅ FIXED - Added ScrollArea to quote list (max height 600px)
- The quote list now has a scrollbar
- You can scroll to see all quotes (11, 12, 13... billions)

## No Limit on Number of Quotes

There is NO "only 10 texts" limit in the code:

1. **add_quote()** - No limit, just inserts at position 0
2. **Central display** - Loops through ALL quotes: `for idx in 0..state.quotes.len()`
3. **TEXT LIST** - Now has ScrollArea, can show billions

## Testing Steps

1. **Clear any existing edit mode:**
   - Click on empty space in central display
   - Make sure no quote is selected for editing

2. **Type new text:**
   - Go to "ADD CUSTOM TEXT" section in side panel
   - Type in the main text field
   - You should see a preview card at TOP of central display

3. **Add the text:**
   - Click "+ Add Text" button
   - The preview disappears
   - The new quote appears in central display
   - The new quote appears at top of TEXT LIST

4. **Verify it saved:**
   - Close the app
   - Reopen the app
   - Your quote should still be there

## Current Status

✅ No limit on number of quotes
✅ Scrollable TEXT LIST (can see all quotes)
✅ Preview shows when typing (if not in edit mode)
✅ Auto-save on every keypress (when editing existing quotes)
❓ Need to verify: Preview showing for NEW text entry
❓ Need to verify: "+ Add Text" button working

## Next Steps

If the preview is still not showing or text is not saving:
1. Check the console/log for any errors
2. Verify `settings.json` file permissions
3. Try clicking on empty space in central display first
4. Make sure you're typing in the correct input field (ADD CUSTOM TEXT section, not the quote list items)
