# Implementation Plan

- [x] 1. Write bug condition exploration test
  - **Property 1: Fault Condition** - Double-Click on Text Enters Edit Mode
  - **CRITICAL**: This test MUST FAIL on unfixed code - failure confirms the bug exists
  - **DO NOT attempt to fix the test or the code when it fails**
  - **NOTE**: This test encodes the expected behavior - it will validate the fix when it passes after implementation
  - **GOAL**: Surface counterexamples that demonstrate the bug exists
  - **Scoped PBT Approach**: Scope the property to concrete failing cases - double-clicking on text labels (main or sub) in quote cards
  - Test that double-clicking on text labels (Bengali main text, Latin main text, Bengali sub text, Latin sub text) triggers the double-click handler and enters edit mode
  - Assert that `editing_quote_index` is set to `Some(card_index)` after double-click
  - Assert that `main_text_input` and `sub_text_input` are populated with card text
  - Assert that cursor is positioned at the clicked location
  - Run test on UNFIXED code
  - **EXPECTED OUTCOME**: Test FAILS (this is correct - it proves the bug exists)
  - Document counterexamples found (e.g., "double-click on Bengali main text does not enter edit mode", "editing_quote_index remains None")
  - Mark task complete when test is written, run, and failure is documented
  - _Requirements: 2.1, 2.2, 2.3_

- [x] 2. Write preservation property tests (BEFORE implementing fix)
  - **Property 2: Preservation** - Hover Effects and Card Rendering
  - **IMPORTANT**: Follow observation-first methodology
  - Observe behavior on UNFIXED code for non-buggy inputs (hover events, single clicks, mouse movement)
  - Observe that hovering over a card produces lighter background, brighter glow, and enhanced border
  - Observe that all visual elements (background, borders, glows, corner accents, separator line) render correctly
  - Observe that cards in edit mode display TextEdit widgets correctly
  - Observe that single clicks on card background do not enter edit mode
  - Write property-based tests capturing observed behavior patterns:
    - For all hover events, verify hover effects are applied correctly
    - For all card rendering scenarios, verify visual elements match expected output
    - For all non-double-click events, verify no edit mode is entered
  - Property-based testing generates many test cases for stronger guarantees
  - Run tests on UNFIXED code
  - **EXPECTED OUTCOME**: Tests PASS (this confirms baseline behavior to preserve)
  - Mark task complete when tests are written, run, and passing on unfixed code
  - _Requirements: 3.1, 3.2, 3.3, 3.4, 3.5_

- [x] 3. Fix for central text double-click edit

  - [x] 3.1 Implement the fix in render_quote_card function
    - Remove or modify the full-card interaction layer at line 1967 in src/main.rs
    - Option A (Recommended): Remove `ui.interact(card_rect, id, egui::Sense::click())` entirely if no card-level click handling is needed
    - Option B: Change `Sense::click()` to `Sense::hover()` if hover detection is needed for future functionality
    - Verify hover detection still works using `ui.rect_contains_pointer(card_rect)` at line 1929
    - Ensure function returns appropriate egui::Response (either `card_resp.response` or create new response with `Sense::hover()`)
    - Test with both Bengali text (cosmic_text/Image widgets) and Latin text (egui Label widgets)
    - Verify cursor positioning logic still works correctly for both text rendering paths
    - _Bug_Condition: isBugCondition(input) where input.eventType == "double_click" AND input.target IN [main_text_label, sub_text_label] AND card_interaction_layer_blocks_event(input)_
    - _Expected_Behavior: Double-click handler is invoked, editing_quote_index set to Some(card_index), text inputs populated, cursor positioned at click location_
    - _Preservation: Hover effects (lighter background, brighter glow, enhanced border), card rendering (all visual elements), edit mode display, non-double-click events_
    - _Requirements: 2.1, 2.2, 2.3, 3.1, 3.2, 3.3, 3.4, 3.5_

  - [x] 3.2 Verify bug condition exploration test now passes
    - **Property 1: Expected Behavior** - Double-Click on Text Enters Edit Mode
    - **IMPORTANT**: Re-run the SAME test from task 1 - do NOT write a new test
    - The test from task 1 encodes the expected behavior
    - When this test passes, it confirms the expected behavior is satisfied
    - Run bug condition exploration test from step 1
    - **EXPECTED OUTCOME**: Test PASSES (confirms bug is fixed)
    - Verify double-click on Bengali main text enters edit mode
    - Verify double-click on Latin main text enters edit mode
    - Verify double-click on Bengali sub text enters edit mode
    - Verify double-click on Latin sub text enters edit mode
    - Verify cursor positioning is correct for various click locations
    - _Requirements: 2.1, 2.2, 2.3_

  - [x] 3.3 Verify preservation tests still pass
    - **Property 2: Preservation** - Hover Effects and Card Rendering
    - **IMPORTANT**: Re-run the SAME tests from task 2 - do NOT write new tests
    - Run preservation property tests from step 2
    - **EXPECTED OUTCOME**: Tests PASS (confirms no regressions)
    - Confirm hover effects still work correctly (lighter background, brighter glow, enhanced border)
    - Confirm all visual elements render correctly (background, borders, glows, corner accents, separator line)
    - Confirm edit mode display still works correctly
    - Confirm single clicks on background do not enter edit mode
    - Confirm all tests still pass after fix (no regressions)

- [x] 4. Checkpoint - Ensure all tests pass
  - Ensure all tests pass, ask the user if questions arise.
