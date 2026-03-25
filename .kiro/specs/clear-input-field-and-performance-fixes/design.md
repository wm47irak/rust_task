# Clear Input Field and Performance Fixes - Bugfix Design

## Overview

This design addresses four critical bugs in the Rust/egui quote card application that affect card height management, text rendering performance, input field behavior, and cursor event handling. The fixes target specific defects while preserving all existing functionality for non-buggy inputs. The approach uses minimal, surgical changes to fix each bug condition without introducing regressions.

## Glossary

- **Bug_Condition (C)**: The conditions that trigger each of the four bugs - card height overflow, performance freeze with large text, input fields not clearing, and excessive cursor redraws
- **Property (P)**: The desired correct behavior for each bug condition - fixed card height with scrolling, display truncation with full text preservation, input clearing on canvas click, and throttled cursor redraws
- **Preservation**: All existing behaviors that must remain unchanged - normal text rendering, card click behavior, real-time text updates, UI responsiveness, animation smoothness, and hover feedback
- **render_quote_card**: The function in `src/main.rs` (line 2942) that renders individual quote cards with TextEdit components
- **layout_quote_text**: The function in `src/main.rs` (line 2772) that handles text layout with character-level formatting
- **CursorMoved handler**: The event handler in `src/main.rs` (line 6451) that processes mouse cursor movement events
- **render_main_content**: The function in `src/main.rs` (line 3751) that renders the main canvas area and handles background clicks
- **allocate_ui_with_layout**: The egui function that allocates space for UI elements but ignores max_height when content overflows
- **ScrollArea**: The egui component that provides scrolling for content that exceeds available space
- **TextEdit**: The egui multiline text editor component that tessellates all text every frame
- **tessellation**: The process of converting text into renderable glyphs, which becomes expensive with millions of characters

## Bug Details

### Bug Condition

The application exhibits four distinct bug conditions that can be formally specified:

**Bug 1 - Card Height Overflow:**
```
FUNCTION isBugCondition_CardHeight(card_content)
  INPUT: card_content of type QuoteCard
  OUTPUT: boolean
  
  RETURN card_content.main_text.length > THRESHOLD_FOR_OVERFLOW
         AND card_content.uses_allocate_ui_with_layout = true
         AND card_content.has_set_max_height = true
         AND card_content.actual_height > CARD_MAX_HEIGHT
END FUNCTION
```

**Bug 2 - Performance Freeze:**
```
FUNCTION isBugCondition_Performance(text_content)
  INPUT: text_content of type String
  OUTPUT: boolean
  
  RETURN text_content.char_count >= 1_000_000
         AND text_content.is_displayed_in_TextEdit = true
         AND egui_tessellates_all_chars_every_frame = true
END FUNCTION
```

**Bug 3 - Input Fields Not Clearing:**
```
FUNCTION isBugCondition_InputClearing(user_action)
  INPUT: user_action of type ClickEvent
  OUTPUT: boolean
  
  RETURN user_action.target = "empty_canvas_area"
         AND user_action.click_type = "primary_click"
         AND NOT user_action.target_is_quote_card
         AND (main_text_input.is_not_empty OR sub_text_input.is_not_empty)
END FUNCTION
```

**Bug 4 - Excessive Cursor Redraws:**
```
FUNCTION isBugCondition_CursorRedraws(cursor_event)
  INPUT: cursor_event of type CursorMoved
  OUTPUT: boolean
  
  RETURN cursor_event.type = "CursorMoved"
         AND cursor_event.triggers_full_redraw = true
         AND cursor_event.sets_control_flow_to_Poll = true
         AND NOT pointer_is_over_interactive_area
END FUNCTION
```

### Examples

**Bug 1 - Card Height Overflow:**
- User pastes 10,000 characters into a quote card → Card expands to 2000px height instead of staying at 200px max
- User types a very long quote with many paragraphs → Card pushes other cards off screen
- User loads a saved quote with extensive content → Card ignores the CARD_MAX_HEIGHT constant
- Edge case: Card with exactly 200px of content → Should render normally without scrollbar

**Bug 2 - Performance Freeze:**
- User pastes 1,000,000 characters into main_text → Application freezes for 5+ seconds on every frame
- User loads a quote with 2,000,000 characters from JSON → UI becomes completely unresponsive
- User types into a card that already has 1M+ characters → Each keystroke causes multi-second freeze
- Edge case: Text with 99,999 characters → Should render normally without truncation

**Bug 3 - Input Fields Not Clearing:**
- User types "New quote" in side panel, then clicks empty canvas → Input fields still show "New quote"
- User edits a card, saves it, then clicks background → Input fields retain the edited text
- User has text in both main_text_input and sub_text_input, clicks canvas → Both fields remain filled
- Edge case: User clicks on a quote card → Input fields should load that card's content (not clear)

**Bug 4 - Excessive Cursor Redraws:**
- User moves mouse across empty canvas area → CPU usage spikes to 100% with continuous redraws
- User moves cursor over non-interactive background → Full re-render triggered for every pixel movement
- User moves mouse while animation is not active → ControlFlow set to Poll unnecessarily
- Edge case: User hovers over button → Should repaint immediately for hover feedback

## Expected Behavior

### Preservation Requirements

**Unchanged Behaviors:**
- Text content under 100,000 characters must continue to render fully without truncation
- Clicking on quote cards must continue to load their content into input fields
- Typing in side panel input fields must continue to update text in real-time
- UI elements (buttons, text fields) must continue to respond immediately with appropriate redraws
- Active animations must continue to maintain Poll mode for smooth rendering
- Mouse hovering over interactive elements must continue to provide visual feedback
- Character-level formatting must continue to work for text under 20,000 characters
- Card click behavior must continue to set the card_was_clicked flag
- Editing mode must continue to sync text between cards and input fields
- Auto-save on keypress must continue to work as before

**Scope:**
All inputs that do NOT involve the four specific bug conditions should be completely unaffected by these fixes. This includes:
- Normal-sized text content (under display limits)
- Clicks on quote cards or UI controls
- Text editing within normal size ranges
- Mouse movement over interactive UI elements
- All other keyboard and mouse inputs
- Window dragging, resizing, and other window operations

## Hypothesized Root Cause

Based on the bug descriptions and code analysis, the most likely root causes are:

**Bug 1 - Card Height Overflow:**
1. **egui allocate_ui_with_layout limitation**: The function ignores `set_max_height` when child content (TextEdit) naturally expands beyond the specified maximum
   - `allocate_ui_with_layout` with `Vec2::new(card_width, 0.0)` allows unlimited vertical growth
   - `set_max_height(CARD_MAX_HEIGHT)` is advisory only and not enforced by egui
   - TextEdit multiline naturally expands to fit all content without internal scrolling

2. **Missing ScrollArea wrapper**: The TextEdit is rendered directly without a height-constrained container
   - Current code at line 3027: TextEdit is shown directly in the allocated UI space
   - No ScrollArea wraps the TextEdit to enforce height limits
   - The `clip_text(true)` option only prevents visual overflow, not layout expansion

**Bug 2 - Performance Freeze:**
1. **Full text tessellation every frame**: egui's TextEdit tessellates all characters at 60fps regardless of text length
   - At line 2772, `layout_quote_text` processes all characters when formats exist
   - With 1M+ characters, this means millions of glyph calculations per frame
   - The 50k character cap at line 2809 only applies to formatted text, not plain text in TextEdit

2. **No display truncation**: The entire text string is passed to TextEdit for rendering
   - At line 3015, `edit_text` contains the full text from state
   - TextEdit receives and processes all characters even if only a viewport is visible
   - No mechanism exists to show only a window of the text while preserving the full content

**Bug 3 - Input Fields Not Clearing:**
1. **Incomplete click handler logic**: The canvas click handler at line 3989 only saves and exits editing mode
   - Current code: `if bg_resp.clicked() && state.editing_quote_index.is_some()`
   - Only clears editing_quote_index, does not clear main_text_input or sub_text_input
   - Comment explicitly states "Do NOT clear main_text_input or sub_text_input"

2. **Missing card_was_clicked check**: The handler doesn't check if a card was clicked before clearing
   - The card_was_clicked flag exists (line 3762) but isn't used in the canvas click handler
   - No conditional logic to prevent clearing when user clicked a card vs empty space

**Bug 4 - Excessive Cursor Redraws:**
1. **Unconditional redraw on every cursor move**: The handler at line 6451 always calls `window.request_redraw()`
   - Every pixel of mouse movement triggers a full application redraw
   - No check for whether the cursor is over interactive UI elements
   - No throttling based on hover state or animation state

2. **Unconditional Poll mode**: The handler always sets ControlFlow to Poll
   - Poll mode causes continuous event loop processing even when idle
   - No check for whether animations are actually active
   - Wastes CPU cycles when no animation is running

## Correctness Properties

Property 1: Bug Condition - Card Height Fixed with Scrolling

_For any_ quote card where the text content would naturally expand beyond 200px height, the fixed render_quote_card function SHALL maintain a fixed card height of 200px by wrapping the TextEdit inside a ScrollArea with max_height constraint, allowing the text to scroll within the fixed-height container.

**Validates: Requirements 2.1**

Property 2: Bug Condition - Display Truncation with Full Text Preservation

_For any_ text content where the character count is 1,000,000 or greater, the fixed system SHALL store the full text in application state but only pass the first 100,000 characters to the TextEdit for display, and SHALL show a truncation notice indicating the full character count and that text is preserved.

**Validates: Requirements 2.2**

Property 3: Bug Condition - Input Clearing on Canvas Click

_For any_ user click on empty canvas area (not on a quote card), the fixed render_main_content function SHALL clear both main_text_input and sub_text_input fields in the side panel, but only if card_was_clicked flag is false.

**Validates: Requirements 2.3**

Property 4: Bug Condition - Throttled Cursor Redraws

_For any_ CursorMoved event, the fixed event handler SHALL only request a redraw if egui's is_pointer_over_area() returns true, and SHALL only set ControlFlow to Poll if an animation is currently active.

**Validates: Requirements 2.4**

Property 5: Preservation - Normal Text Rendering

_For any_ text content where the character count is less than 100,000, the fixed system SHALL produce exactly the same rendering behavior as the original code, displaying all text content without truncation or truncation notices.

**Validates: Requirements 3.1**

Property 6: Preservation - Card Click Behavior

_For any_ user click on a quote card, the fixed system SHALL produce exactly the same behavior as the original code, loading the card's content into input fields and setting the card_was_clicked flag.

**Validates: Requirements 3.2**

Property 7: Preservation - Real-time Text Updates

_For any_ user typing in side panel input fields, the fixed system SHALL produce exactly the same behavior as the original code, updating text content in real-time with auto-save on keypress.

**Validates: Requirements 3.3**

Property 8: Preservation - UI Responsiveness

_For any_ user interaction with UI elements (buttons, text fields, interactive controls), the fixed system SHALL produce exactly the same immediate response and appropriate redraws as the original code.

**Validates: Requirements 3.4**

Property 9: Preservation - Animation Smoothness

_For any_ active animation state, the fixed system SHALL produce exactly the same Poll mode behavior as the original code, maintaining smooth animation rendering.

**Validates: Requirements 3.5**

Property 10: Preservation - Hover Feedback

_For any_ mouse hover over interactive elements, the fixed system SHALL produce exactly the same visual feedback and hover state updates as the original code.

**Validates: Requirements 3.6**

## Fix Implementation

### Changes Required

Assuming our root cause analysis is correct:

**File**: `src/main.rs`

**Fix 1 - Card Height with ScrollArea (lines 2995-3027)**

**Function**: `render_quote_card`

**Specific Changes**:
1. **Change card allocation**: Replace `Vec2::new(card_width, 0.0)` with `Vec2::new(card_width, CARD_FIXED_HEIGHT)` to allocate fixed height
   - Change CARD_MAX_HEIGHT constant to CARD_FIXED_HEIGHT = 200.0
   - Remove CARD_MIN_HEIGHT as it's no longer needed
   - Use `set_height(CARD_FIXED_HEIGHT)` instead of set_min_height/set_max_height

2. **Wrap TextEdit in ScrollArea**: Replace direct TextEdit::show() with ScrollArea wrapper
   - Add ScrollArea::vertical() with id_salt for unique identification
   - Set max_height to CARD_FIXED_HEIGHT - 40.0 (accounting for padding)
   - Set auto_shrink to [false, false] to maintain consistent size
   - Wrap the entire TextEdit::multiline() call inside ScrollArea::show()
   - Access the TextEdit response via .inner property of ScrollArea result

3. **Adjust spacing**: Reduce top spacing from 10.0 to 6.0 to account for fixed height

**Fix 2 - Display Truncation for Performance (lines 2772-2850, 3015-3050)**

**Function**: `layout_quote_text` and `render_quote_card`

**Specific Changes**:
1. **Add display truncation helper**: Insert new function after layout_quote_text
   ```rust
   fn get_display_text(text: &str, max_display_chars: usize) -> (&str, bool)
   ```
   - Returns tuple of (display_text_slice, is_truncated)
   - Uses char_indices() to find byte boundary at max_display_chars
   - Returns full text if under limit, truncated slice if over

2. **Reduce formatting threshold**: In layout_quote_text, change 50k cap to 20k
   - Line 2809: Change `if text.chars().count() > 50_000` to `> 20_000`
   - Move the chars collection after this check to avoid unnecessary allocation

3. **Apply truncation in render_quote_card**: Before creating edit_text
   - Define DISPLAY_CHAR_LIMIT constant = 100_000
   - Store full_text from state (either main_text_input or quotes[idx].main_text)
   - Check if full_text.chars().count() > DISPLAY_CHAR_LIMIT
   - If truncated, take only first DISPLAY_CHAR_LIMIT chars for edit_text
   - Store is_truncated_for_display flag

4. **Guard text change handler**: Prevent edits when truncated
   - Line 3050: Change `if out.response.changed()` to `if out.response.changed() && !is_truncated_for_display`

5. **Add truncation notice**: After the TextEdit, before separator
   - Show label with warning icon and message
   - Display "⚠ Showing first {DISPLAY_CHAR_LIMIT} of {actual_count} chars. Text is preserved."
   - Use small font size (10.0) and dimmed color

**Fix 3 - Clear Input Fields on Canvas Click (lines 3989-3996)**

**Function**: `render_main_content`

**Specific Changes**:
1. **Expand click condition**: Remove the `&& state.editing_quote_index.is_some()` requirement
   - Change `if bg_resp.clicked() && state.editing_quote_index.is_some()` to just `if bg_resp.clicked()`

2. **Add conditional save**: Keep save logic but make it conditional
   - Inside the if block, check `if state.editing_quote_index.is_some()` before saving
   - Clear editing_quote_index after save

3. **Add input clearing logic**: After editing_quote_index handling
   - Check `if !state.card_was_clicked` to avoid clearing when card was clicked
   - Clear both `state.main_text_input.clear()` and `state.sub_text_input.clear()`

**Fix 4 - Throttle CursorMoved Events (lines 6451-6456)**

**Function**: Event handler in `run` method

**Specific Changes**:
1. **Add hover state check**: Replace unconditional request_redraw()
   - Check `if let Some(ctx) = self.egui_ctx.as_ref()`
   - Call `if ctx.is_pointer_over_area()` before `window.request_redraw()`
   - Only repaint when pointer is actually over interactive UI

2. **Add animation state check**: Replace unconditional Poll mode
   - Check if animation is active: `self.app_state.as_ref().map(|s| s.active_animation != AppAnimation::None).unwrap_or(false)`
   - Only set ControlFlow::Poll if animating is true
   - Otherwise, let WaitUntil handle idle state

## Testing Strategy

### Validation Approach

The testing strategy follows a two-phase approach: first, surface counterexamples that demonstrate each bug on unfixed code, then verify the fixes work correctly and preserve existing behavior. Each bug is tested independently with its own exploratory, fix checking, and preservation checking phases.

### Exploratory Bug Condition Checking

**Goal**: Surface counterexamples that demonstrate all four bugs BEFORE implementing the fixes. Confirm or refute the root cause analysis for each bug. If we refute any hypothesis, we will need to re-hypothesize.

**Test Plan**: Write tests that reproduce each bug condition on the UNFIXED code to observe failures and understand the root causes.

**Test Cases**:
1. **Card Height Overflow Test**: Create a quote with 10,000 characters and measure card height (will fail on unfixed code - card exceeds 200px)
2. **Performance Freeze Test**: Paste 1,000,000 characters and measure frame time (will fail on unfixed code - multi-second freeze)
3. **Input Clearing Test**: Type text in input fields, click empty canvas, check if fields are cleared (will fail on unfixed code - fields not cleared)
4. **Cursor Redraw Test**: Move mouse over empty canvas and count redraws (will fail on unfixed code - excessive redraws)
5. **Edge Case - Normal Text**: Render card with 5,000 characters and verify normal behavior (should pass on unfixed code)
6. **Edge Case - Card Click**: Click on a card and verify input fields load card content (should pass on unfixed code)

**Expected Counterexamples**:
- Card height exceeds 200px when content is large (confirms allocate_ui_with_layout doesn't enforce max_height)
- Application freezes with 1M+ character text (confirms full tessellation every frame)
- Input fields retain text after canvas click (confirms missing clear logic)
- Continuous redraws on every cursor pixel movement (confirms unconditional redraw)
- Possible causes: Missing ScrollArea wrapper, no display truncation, incomplete click handler, unconditional event handling

### Fix Checking

**Goal**: Verify that for all inputs where each bug condition holds, the fixed functions produce the expected behavior.

**Pseudocode for Bug 1 - Card Height:**
```
FOR ALL card_content WHERE isBugCondition_CardHeight(card_content) DO
  result := render_quote_card_fixed(card_content)
  ASSERT result.card_height = CARD_FIXED_HEIGHT
  ASSERT result.has_scrollarea = true
  ASSERT result.text_is_scrollable = true
END FOR
```

**Pseudocode for Bug 2 - Performance:**
```
FOR ALL text_content WHERE isBugCondition_Performance(text_content) DO
  result := render_with_truncation_fixed(text_content)
  ASSERT result.displayed_chars <= DISPLAY_CHAR_LIMIT
  ASSERT result.full_text_preserved = true
  ASSERT result.shows_truncation_notice = true
  ASSERT result.frame_time < 16ms
END FOR
```

**Pseudocode for Bug 3 - Input Clearing:**
```
FOR ALL user_action WHERE isBugCondition_InputClearing(user_action) DO
  result := handle_canvas_click_fixed(user_action)
  ASSERT result.main_text_input = ""
  ASSERT result.sub_text_input = ""
END FOR
```

**Pseudocode for Bug 4 - Cursor Redraws:**
```
FOR ALL cursor_event WHERE isBugCondition_CursorRedraws(cursor_event) DO
  result := handle_cursor_moved_fixed(cursor_event)
  ASSERT result.redraw_requested = false
  ASSERT result.control_flow != Poll
END FOR
```

### Preservation Checking

**Goal**: Verify that for all inputs where the bug conditions do NOT hold, the fixed functions produce the same results as the original functions.

**Pseudocode for General Preservation:**
```
FOR ALL input WHERE NOT (isBugCondition_CardHeight(input) OR 
                         isBugCondition_Performance(input) OR 
                         isBugCondition_InputClearing(input) OR 
                         isBugCondition_CursorRedraws(input)) DO
  ASSERT fixed_system(input) = original_system(input)
END FOR
```

**Testing Approach**: Property-based testing is recommended for preservation checking because:
- It generates many test cases automatically across the input domain
- It catches edge cases that manual unit tests might miss
- It provides strong guarantees that behavior is unchanged for all non-buggy inputs
- It can test combinations of inputs (e.g., normal text + card click + cursor over button)

**Test Plan**: Observe behavior on UNFIXED code first for all non-buggy scenarios, then write property-based tests capturing that behavior.

**Test Cases**:
1. **Normal Text Rendering Preservation**: Generate random text under 100k chars, verify identical rendering before and after fix
2. **Card Click Preservation**: Click various cards, verify input fields load correctly before and after fix
3. **Text Editing Preservation**: Type in input fields, verify real-time updates work identically before and after fix
4. **UI Interaction Preservation**: Click buttons and controls, verify responses are identical before and after fix
5. **Animation Preservation**: Start animations, verify Poll mode and smoothness identical before and after fix
6. **Hover Preservation**: Hover over interactive elements, verify feedback identical before and after fix
7. **Character Formatting Preservation**: Apply formatting to text under 20k chars, verify identical behavior before and after fix
8. **Cursor Over UI Preservation**: Move cursor over buttons/text fields, verify redraws still occur before and after fix

### Unit Tests

- Test ScrollArea wrapper with various text sizes (100 chars, 1000 chars, 10000 chars)
- Test display truncation at boundary conditions (99,999 chars, 100,000 chars, 100,001 chars)
- Test input clearing with different click targets (empty canvas, card, button)
- Test cursor event throttling with different hover states (over UI, over canvas, during animation)
- Test edge cases: empty text, single character, exactly at limits
- Test card_was_clicked flag behavior in various scenarios

### Property-Based Tests

- Generate random text sizes (0 to 2M chars) and verify performance stays under 16ms per frame
- Generate random card configurations and verify all cards maintain 200px height when content is large
- Generate random click sequences and verify input clearing logic works correctly
- Generate random cursor movement patterns and verify redraws only occur when necessary
- Test that all non-buggy inputs continue to work across many scenarios
- Test combinations: large text + card click, normal text + canvas click, cursor over UI + animation

### Integration Tests

- Test full workflow: paste large text → verify card height fixed → verify scrolling works → verify performance acceptable
- Test full workflow: type in input fields → click canvas → verify fields cleared → click card → verify fields loaded
- Test full workflow: move cursor over canvas → verify no excessive redraws → hover over button → verify immediate feedback
- Test switching between normal and large text scenarios
- Test editing large text cards and verifying truncation notice appears/disappears correctly
- Test that visual feedback and hover states work correctly after cursor throttling fix
