# Implementation Plan

## Phase 1: Bug Condition Exploration (BEFORE Fix)

- [x] 1. Write bug condition exploration tests
  - **Property 1: Bug Condition** - Card Height Overflow, Performance Freeze, Input Clearing, and Cursor Redraws
  - **CRITICAL**: These tests MUST FAIL on unfixed code - failure confirms the bugs exist
  - **DO NOT attempt to fix the tests or the code when they fail**
  - **NOTE**: These tests encode the expected behavior - they will validate the fixes when they pass after implementation
  - **GOAL**: Surface counterexamples that demonstrate all four bugs exist
  - **Scoped PBT Approach**: For deterministic bugs, scope properties to concrete failing cases to ensure reproducibility
  
  - **Bug 1 - Card Height Overflow Test**:
    - Test that a quote card with 10,000 characters maintains CARD_FIXED_HEIGHT (200px) and has a ScrollArea
    - Bug Condition: `card_content.main_text.length > THRESHOLD_FOR_OVERFLOW AND card_content.uses_allocate_ui_with_layout = true`
    - Expected Behavior: Card height = 200px, has ScrollArea wrapper, text is scrollable
    - Run test on UNFIXED code
    - **EXPECTED OUTCOME**: Test FAILS (card height exceeds 200px, no ScrollArea)
    - Document counterexample: "Card with 10k chars expands to 2000px instead of staying at 200px"
  
  - **Bug 2 - Performance Freeze Test**:
    - Test that text with 1,000,000 characters renders within 16ms frame time and shows truncation notice
    - Bug Condition: `text_content.char_count >= 1_000_000 AND text_content.is_displayed_in_TextEdit = true`
    - Expected Behavior: Display only first 100,000 chars, show truncation notice, frame time < 16ms
    - Run test on UNFIXED code
    - **EXPECTED OUTCOME**: Test FAILS (application freezes, no truncation)
    - Document counterexample: "1M character text causes 5+ second freeze on every frame"
  
  - **Bug 3 - Input Clearing Test**:
    - Test that clicking empty canvas area clears both main_text_input and sub_text_input
    - Bug Condition: `user_action.target = "empty_canvas_area" AND NOT user_action.target_is_quote_card`
    - Expected Behavior: Both input fields cleared after canvas click
    - Run test on UNFIXED code
    - **EXPECTED OUTCOME**: Test FAILS (input fields not cleared)
    - Document counterexample: "Input fields retain text after clicking empty canvas"
  
  - **Bug 4 - Cursor Redraw Test**:
    - Test that cursor movement over empty canvas does not trigger redraws when pointer is not over interactive area
    - Bug Condition: `cursor_event.type = "CursorMoved" AND NOT pointer_is_over_interactive_area`
    - Expected Behavior: No redraw requested, ControlFlow not set to Poll
    - Run test on UNFIXED code
    - **EXPECTED OUTCOME**: Test FAILS (excessive redraws on every pixel movement)
    - Document counterexample: "Cursor movement causes 100% CPU usage with continuous redraws"
  
  - Mark task complete when all tests are written, run, and failures are documented
  - _Requirements: 1.1, 1.2, 1.3, 1.4_

## Phase 2: Preservation Property Tests (BEFORE Fix)

- [x] 2. Write preservation property tests (BEFORE implementing fixes)
  - **Property 2: Preservation** - Normal Text Rendering, Card Click, Text Editing, UI Responsiveness, Animation, and Hover
  - **IMPORTANT**: Follow observation-first methodology
  - Observe behavior on UNFIXED code for non-buggy inputs
  - Write property-based tests capturing observed behavior patterns from Preservation Requirements
  - Property-based testing generates many test cases for stronger guarantees
  
  - **Preservation Test 1 - Normal Text Rendering**:
    - Observe: Card with 5,000 characters renders fully without truncation on unfixed code
    - Property: For all text content where char_count < 100,000, system renders all text without truncation
    - Verify test passes on UNFIXED code
    - _Requirements: 3.1_
  
  - **Preservation Test 2 - Card Click Behavior**:
    - Observe: Clicking a quote card loads its content into input fields on unfixed code
    - Property: For all card clicks, system loads card content into input fields and sets card_was_clicked flag
    - Verify test passes on UNFIXED code
    - _Requirements: 3.2_
  
  - **Preservation Test 3 - Real-time Text Updates**:
    - Observe: Typing in input fields updates text in real-time with auto-save on unfixed code
    - Property: For all typing in input fields, system updates text content in real-time
    - Verify test passes on UNFIXED code
    - _Requirements: 3.3_
  
  - **Preservation Test 4 - UI Responsiveness**:
    - Observe: Clicking buttons and text fields responds immediately on unfixed code
    - Property: For all UI element interactions, system responds immediately with appropriate redraws
    - Verify test passes on UNFIXED code
    - _Requirements: 3.4_
  
  - **Preservation Test 5 - Animation Smoothness**:
    - Observe: Active animations maintain Poll mode for smooth rendering on unfixed code
    - Property: For all active animation states, system maintains Poll mode
    - Verify test passes on UNFIXED code
    - _Requirements: 3.5_
  
  - **Preservation Test 6 - Hover Feedback**:
    - Observe: Mouse hover over interactive elements provides visual feedback on unfixed code
    - Property: For all mouse hovers over interactive elements, system provides visual feedback
    - Verify test passes on UNFIXED code
    - _Requirements: 3.6_
  
  - **EXPECTED OUTCOME**: All tests PASS (confirms baseline behavior to preserve)
  - Mark task complete when all tests are written, run, and passing on unfixed code
  - _Requirements: 3.1, 3.2, 3.3, 3.4, 3.5, 3.6_

## Phase 3: Implementation

- [x] 3. Implement all four fixes

  - [x] 3.1 Fix 1 - Card Height with ScrollArea (lines 2995-3027 in src/main.rs)
    - Change CARD_MAX_HEIGHT constant to CARD_FIXED_HEIGHT = 200.0
    - Replace `Vec2::new(card_width, 0.0)` with `Vec2::new(card_width, CARD_FIXED_HEIGHT)`
    - Use `set_height(CARD_FIXED_HEIGHT)` instead of set_min_height/set_max_height
    - Wrap TextEdit in ScrollArea::vertical() with id_salt for unique identification
    - Set ScrollArea max_height to CARD_FIXED_HEIGHT - 40.0 (accounting for padding)
    - Set auto_shrink to [false, false] to maintain consistent size
    - Access TextEdit response via .inner property of ScrollArea result
    - Reduce top spacing from 10.0 to 6.0 to account for fixed height
    - _Bug_Condition: isBugCondition_CardHeight(card_content) where card_content.main_text.length > THRESHOLD_FOR_OVERFLOW_
    - _Expected_Behavior: Card height = CARD_FIXED_HEIGHT, has ScrollArea, text is scrollable_
    - _Preservation: Normal text rendering (< 100k chars) unchanged_
    - _Requirements: 1.1, 2.1, 3.1_

  - [x] 3.2 Fix 2 - Display Truncation for Performance (lines 2772-2850, 3015-3050 in src/main.rs)
    - Add get_display_text helper function after layout_quote_text
    - Function returns tuple of (display_text_slice, is_truncated)
    - Uses char_indices() to find byte boundary at max_display_chars
    - Reduce formatting threshold in layout_quote_text from 50k to 20k chars
    - Define DISPLAY_CHAR_LIMIT constant = 100_000
    - Apply truncation in render_quote_card before creating edit_text
    - Store full_text from state, check if char_count > DISPLAY_CHAR_LIMIT
    - If truncated, take only first DISPLAY_CHAR_LIMIT chars for edit_text
    - Guard text change handler: `if out.response.changed() && !is_truncated_for_display`
    - Add truncation notice after TextEdit with warning icon
    - Display "⚠ Showing first {DISPLAY_CHAR_LIMIT} of {actual_count} chars. Text is preserved."
    - Use small font size (10.0) and dimmed color
    - _Bug_Condition: isBugCondition_Performance(text_content) where text_content.char_count >= 1_000_000_
    - _Expected_Behavior: Display only first 100k chars, show truncation notice, frame time < 16ms_
    - _Preservation: Text under 100k chars renders fully without truncation_
    - _Requirements: 1.2, 2.2, 3.1_

  - [x] 3.3 Fix 3 - Clear Input Fields on Canvas Click (lines 3989-3996 in src/main.rs)
    - Expand click condition: Remove `&& state.editing_quote_index.is_some()` requirement
    - Change to just `if bg_resp.clicked()`
    - Add conditional save: Check `if state.editing_quote_index.is_some()` before saving
    - Clear editing_quote_index after save
    - Add input clearing logic: Check `if !state.card_was_clicked` to avoid clearing when card was clicked
    - Clear both `state.main_text_input.clear()` and `state.sub_text_input.clear()`
    - _Bug_Condition: isBugCondition_InputClearing(user_action) where user_action.target = "empty_canvas_area"_
    - _Expected_Behavior: Both input fields cleared when canvas clicked and card_was_clicked = false_
    - _Preservation: Card click behavior loads content into input fields_
    - _Requirements: 1.3, 2.3, 3.2_

  - [x] 3.4 Fix 4 - Throttle CursorMoved Events (lines 6451-6456 in src/main.rs)
    - Add hover state check: Check `if let Some(ctx) = self.egui_ctx.as_ref()`
    - Call `if ctx.is_pointer_over_area()` before `window.request_redraw()`
    - Only repaint when pointer is actually over interactive UI
    - Add animation state check: Check if animation is active
    - Use `self.app_state.as_ref().map(|s| s.active_animation != AppAnimation::None).unwrap_or(false)`
    - Only set ControlFlow::Poll if animating is true
    - Otherwise, let WaitUntil handle idle state
    - _Bug_Condition: isBugCondition_CursorRedraws(cursor_event) where cursor_event.type = "CursorMoved" AND NOT pointer_is_over_interactive_area_
    - _Expected_Behavior: No redraw when pointer not over UI, Poll mode only when animating_
    - _Preservation: Hover feedback and animation smoothness unchanged_
    - _Requirements: 1.4, 2.4, 3.4, 3.5, 3.6_

  - [x] 3.5 Verify bug condition exploration tests now pass
    - **Property 1: Expected Behavior** - All Four Bugs Fixed
    - **IMPORTANT**: Re-run the SAME tests from task 1 - do NOT write new tests
    - The tests from task 1 encode the expected behavior
    - When these tests pass, it confirms the expected behavior is satisfied
    - Run all four bug condition tests from step 1
    - **EXPECTED OUTCOME**: All tests PASS (confirms all bugs are fixed)
    - _Requirements: 2.1, 2.2, 2.3, 2.4_

  - [x] 3.6 Verify preservation tests still pass
    - **Property 2: Preservation** - All Non-Buggy Behavior Preserved
    - **IMPORTANT**: Re-run the SAME tests from task 2 - do NOT write new tests
    - Run all six preservation property tests from step 2
    - **EXPECTED OUTCOME**: All tests PASS (confirms no regressions)
    - Confirm all tests still pass after fixes (no regressions)
    - _Requirements: 3.1, 3.2, 3.3, 3.4, 3.5, 3.6_

- [x] 4. Checkpoint - Ensure all tests pass
  - Verify all bug condition tests pass (task 3.5)
  - Verify all preservation tests pass (task 3.6)
  - Ensure no regressions in existing functionality
  - Ask the user if questions arise
