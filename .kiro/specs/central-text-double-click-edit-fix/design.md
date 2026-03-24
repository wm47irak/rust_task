# Central Text Double-Click Edit Fix - Bugfix Design

## Overview

The bug prevents users from double-clicking text in quote cards to enter edit mode. The root cause is a full-card interaction layer at the end of the `render_quote_card` function that uses `Sense::click()` to capture all click events across the entire card rectangle. This layer intercepts double-click events before they can reach the individual text label widgets (main text and sub text), which have their own double-click handlers. The fix involves removing or modifying this blocking interaction layer to allow double-click events to propagate to the text labels while preserving hover effects and any necessary card-level interactions.

## Glossary

- **Bug_Condition (C)**: The condition that triggers the bug - when a user double-clicks on text labels (main or sub) in a quote card in the central display area
- **Property (P)**: The desired behavior when double-clicking text - the text's double-click handler should be invoked, entering edit mode with proper focus and cursor positioning
- **Preservation**: Existing hover effects (lighter background, brighter glow, enhanced border) and card rendering that must remain unchanged by the fix
- **render_quote_card**: The function in `src/main.rs` (lines 1662-1969) that renders a quote card with text, background, borders, and interaction handling
- **Full-card interaction layer**: The `ui.interact(card_rect, id, egui::Sense::click())` call at line 1967 that creates an invisible interaction area covering the entire card
- **Text label widgets**: The `egui::Label` and `egui::Image` widgets (lines 1734-1863) that display main and sub text with their own `.sense(egui::Sense::click())` and `.double_clicked()` handlers
- **editing_quote_index**: The state property that determines which quote card is currently in edit mode

## Bug Details

### Fault Condition

The bug manifests when a user double-clicks on any text label (main text or sub text) within a quote card in the central display area. The `render_quote_card` function creates individual text widgets with double-click handlers, but a full-card interaction layer at the end of the function intercepts all pointer events before they reach these text widgets.

**Formal Specification:**
```
FUNCTION isBugCondition(input)
  INPUT: input of type PointerEvent
  OUTPUT: boolean
  
  RETURN input.eventType == "double_click"
         AND input.target IN [main_text_label, sub_text_label]
         AND card_interaction_layer_exists(input.cardRect)
         AND card_interaction_layer_blocks_event(input)
END FUNCTION
```

### Examples

- **Bengali main text**: User double-clicks on Bengali text rendered via cosmic_text shaper → The full-card layer at line 1967 intercepts the event → The Image widget's double-click handler at lines 1738-1756 never fires → Edit mode is not entered
- **Latin main text**: User double-clicks on Latin text rendered via egui::Label → The full-card layer intercepts the event → The Label's double-click handler at lines 1767-1791 never fires → Edit mode is not entered
- **Bengali sub text**: User double-clicks on Bengali sub text → The full-card layer intercepts the event → The Image widget's double-click handler at lines 1837-1855 never fires → Edit mode is not entered
- **Latin sub text**: User double-clicks on Latin sub text → The full-card layer intercepts the event → The Label's double-click handler at lines 1863-1889 never fires → Edit mode is not entered
- **Edge case - empty sub text**: User double-clicks on main text when sub text is empty → Same blocking behavior occurs

## Expected Behavior

### Preservation Requirements

**Unchanged Behaviors:**
- Hover effects must continue to work: when the pointer is over the card, the background should become lighter, the glow should be brighter, and the border should be enhanced
- Card rendering must remain unchanged: all visual elements (background, borders, glows, corner accents, separator line) should display exactly as before
- Edit mode display must continue to work: when a card is in edit mode, TextEdit widgets should display correctly with proper focus management
- Text rendering must remain unchanged: both cosmic_text shaping for Bengali and egui galley layout for Latin text should continue to work

**Scope:**
All interactions that do NOT involve double-clicking on text labels should be completely unaffected by this fix. This includes:
- Hover detection for visual effects
- Single clicks on card background (if any future functionality depends on this)
- Mouse movement over the card
- Any other pointer events not related to double-clicking text

## Hypothesized Root Cause

Based on the bug description and code analysis, the root cause is:

1. **Event Interception by Full-Card Layer**: The `ui.interact(card_rect, id, egui::Sense::click())` call at line 1967 creates an interaction area that covers the entire card rectangle. In egui's event handling system, this layer is processed after the text widgets are laid out, and it intercepts pointer events before they can reach the text widgets.

2. **Sense::click() Captures All Click Events**: The `Sense::click()` parameter means this interaction layer responds to all click events (including double-clicks) within the card_rect. This prevents the text labels' own click handlers from receiving events.

3. **Widget Ordering Issue**: Even though the text labels are created first and have their own `.sense(egui::Sense::click())` handlers, the full-card interaction layer is created last and takes precedence in event handling.

4. **No Event Propagation**: egui's interaction system does not automatically propagate events through multiple overlapping interactive areas. Once the full-card layer consumes the event, it doesn't reach the underlying text widgets.

## Correctness Properties

Property 1: Fault Condition - Double-Click on Text Enters Edit Mode

_For any_ double-click event on a text label (main or sub) within a quote card, the fixed render_quote_card function SHALL invoke the text label's double-click handler, which will set editing_quote_index to the card's index, populate main_text_input and sub_text_input fields, focus the appropriate edit field, and position the cursor at the clicked location.

**Validates: Requirements 2.1, 2.2, 2.3**

Property 2: Preservation - Hover Effects and Card Rendering

_For any_ pointer event that is NOT a double-click on a text label (hover, single click on background, mouse movement), the fixed render_quote_card function SHALL produce exactly the same visual behavior as the original function, preserving hover effects (lighter background, brighter glow, enhanced border) and all card rendering elements.

**Validates: Requirements 3.1, 3.2, 3.3, 3.4, 3.5**

## Fix Implementation

### Changes Required

Assuming our root cause analysis is correct:

**File**: `src/main.rs`

**Function**: `render_quote_card` (lines 1662-1969)

**Specific Changes**:

1. **Remove or Modify the Full-Card Interaction Layer**: At line 1967, the call `ui.interact(card_rect, id, egui::Sense::click())` should be removed or changed to not intercept click events.
   - **Option A (Recommended)**: Remove the line entirely if no card-level click handling is needed
   - **Option B**: Change `Sense::click()` to `Sense::hover()` if hover detection is needed for future functionality
   - **Option C**: Keep the interaction but check if the pointer is over a text widget before consuming the event (more complex)

2. **Verify Hover Detection Still Works**: The hover effects currently use `ui.rect_contains_pointer(card_rect)` at line 1929, which is independent of the interaction layer. This should continue to work after removing the interaction layer.

3. **Ensure Return Value is Correct**: The function returns an `egui::Response`. After removing the interaction layer, we need to return an appropriate response.
   - **Option A**: Return `card_resp.response` (the response from the allocate_ui_with_layout call)
   - **Option B**: Create a new response using `ui.interact(card_rect, id, egui::Sense::hover())` if hover sensing is needed

4. **Test with Both Text Rendering Paths**: Verify the fix works for both:
   - Bengali text rendered via cosmic_text (Image widgets with double-click handlers)
   - Latin text rendered via egui (Label widgets with double-click handlers)

5. **Verify Cursor Positioning**: Ensure that after the fix, the cursor positioning logic (using galley.cursor_from_pos for Latin text and hit_test_shaped_text for Bengali text) still works correctly.

## Testing Strategy

### Validation Approach

The testing strategy follows a two-phase approach: first, surface counterexamples that demonstrate the bug on unfixed code, then verify the fix works correctly and preserves existing behavior.

### Exploratory Fault Condition Checking

**Goal**: Surface counterexamples that demonstrate the bug BEFORE implementing the fix. Confirm or refute the root cause analysis. If we refute, we will need to re-hypothesize.

**Test Plan**: Write tests that simulate double-click events on text labels in quote cards and assert that the double-click handlers are invoked and edit mode is entered. Run these tests on the UNFIXED code to observe failures and understand the root cause.

**Test Cases**:
1. **Bengali Main Text Double-Click**: Simulate double-clicking on Bengali main text rendered via cosmic_text (will fail on unfixed code - edit mode not entered)
2. **Latin Main Text Double-Click**: Simulate double-clicking on Latin main text rendered via egui Label (will fail on unfixed code - edit mode not entered)
3. **Bengali Sub Text Double-Click**: Simulate double-clicking on Bengali sub text (will fail on unfixed code - edit mode not entered)
4. **Latin Sub Text Double-Click**: Simulate double-clicking on Latin sub text (will fail on unfixed code - edit mode not entered)
5. **Edge Case - Empty Sub Text**: Simulate double-clicking on main text when sub text is empty (will fail on unfixed code)
6. **Edge Case - Cursor Positioning**: Verify that cursor position is calculated correctly for the clicked location (may fail if event coordinates are incorrect)

**Expected Counterexamples**:
- Double-click events on text labels do not trigger edit mode
- The `editing_quote_index` state remains `None` after double-clicking
- Possible causes: full-card interaction layer intercepts events, event ordering issue, Sense::click() blocking propagation

### Fix Checking

**Goal**: Verify that for all inputs where the bug condition holds, the fixed function produces the expected behavior.

**Pseudocode:**
```
FOR ALL input WHERE isBugCondition(input) DO
  result := render_quote_card_fixed(input)
  ASSERT expectedBehavior(result)
  ASSERT state.editing_quote_index == Some(card_index)
  ASSERT state.main_text_input == card.main_text
  ASSERT state.sub_text_input == card.sub_text
  ASSERT cursor_positioned_at_click_location(input.pointer_pos)
END FOR
```

### Preservation Checking

**Goal**: Verify that for all inputs where the bug condition does NOT hold, the fixed function produces the same result as the original function.

**Pseudocode:**
```
FOR ALL input WHERE NOT isBugCondition(input) DO
  ASSERT render_quote_card_original(input) = render_quote_card_fixed(input)
  ASSERT hover_effects_unchanged(input)
  ASSERT card_rendering_unchanged(input)
END FOR
```

**Testing Approach**: Property-based testing is recommended for preservation checking because:
- It generates many test cases automatically across the input domain
- It catches edge cases that manual unit tests might miss
- It provides strong guarantees that behavior is unchanged for all non-buggy inputs

**Test Plan**: Observe behavior on UNFIXED code first for hover effects and card rendering, then write property-based tests capturing that behavior.

**Test Cases**:
1. **Hover Effect Preservation**: Observe that hovering over a card produces lighter background, brighter glow, and enhanced border on unfixed code, then write test to verify this continues after fix
2. **Card Rendering Preservation**: Observe that all visual elements (background, borders, glows, corner accents) render correctly on unfixed code, then write test to verify this continues after fix
3. **Edit Mode Display Preservation**: Observe that cards in edit mode display TextEdit widgets correctly on unfixed code, then write test to verify this continues after fix
4. **Single Click Preservation**: Observe behavior when single-clicking on card background (should not enter edit mode), verify this continues after fix

### Unit Tests

- Test double-click on Bengali main text enters edit mode with correct state
- Test double-click on Latin main text enters edit mode with correct state
- Test double-click on Bengali sub text enters edit mode with correct focus
- Test double-click on Latin sub text enters edit mode with correct focus
- Test cursor positioning for various click locations on text
- Test edge case: double-click when sub text is empty
- Test that hover effects still work after removing interaction layer
- Test that single clicks on background do not enter edit mode

### Property-Based Tests

- Generate random quote cards with various text content (Bengali, Latin, mixed) and verify double-click enters edit mode correctly
- Generate random pointer positions within text bounds and verify cursor positioning is accurate
- Generate random hover events and verify hover effects are preserved across many scenarios
- Test that all non-double-click events continue to work correctly

### Integration Tests

- Test full flow: render card → hover to see effects → double-click text → verify edit mode → edit text → save
- Test switching between multiple cards: double-click card 1 → edit → double-click card 2 → verify card 1 exits edit mode and card 2 enters
- Test visual feedback: verify that after double-clicking, the TextEdit widget appears and the cursor is positioned correctly
- Test with different zoom levels: verify double-click works correctly at various zoom_level values
