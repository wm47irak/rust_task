# Implementation Plan: Single Quote Toggle Button

## Overview

This implementation adds a toggle button to the title bar that switches between two display modes: showing all visible quotes with cards (normal mode) and showing only the first visible quote without a card in a focused display (single quote mode). The implementation involves extending the AppState, adding UI controls, implementing rendering logic, and ensuring state persistence.

## Tasks

- [x] 1. Add core data structures and types
  - [x] 1.1 Add single_quote_mode field to AppState struct
    - Add `pub single_quote_mode: bool` field to AppState
    - Initialize to false in AppState::default()
    - _Requirements: 2.1, 6.3_
  
  - [x] 1.2 Add ToggleSingleQuote variant to TitleBarAction enum
    - Add `ToggleSingleQuote` variant to the TitleBarAction enum
    - _Requirements: 2.1_
  
  - [x] 1.3 Add single_quote_btn_hovered field to TitleBarState struct
    - Add `pub single_quote_btn_hovered: bool` field to TitleBarState
    - Initialize to false in TitleBarState::default()
    - _Requirements: 1.4_
  
  - [x] 1.4 Add SINGLE_QUOTE icon constant to icons module
    - Define icon with Unicode character, tooltip text, and dimensions
    - Use appropriate icon character for single quote/focus mode
    - _Requirements: 1.1_

- [x] 2. Implement toggle button in title bar
  - [x] 2.1 Add toggle button rendering to title bar
    - Call draw_icon_button with SINGLE_QUOTE icon
    - Pass single_quote_mode as active state
    - Handle hover state updates
    - Return ToggleSingleQuote action on click
    - _Requirements: 1.1, 1.2, 1.3, 1.4_
  
  - [ ]* 2.2 Write property test for toggle button state
    - **Property 1: Toggle operation is idempotent after two applications**
    - **Validates: Requirements 7.1, 7.2**

- [x] 3. Implement mode switching logic
  - [x] 3.1 Add toggle action handler
    - Handle TitleBarAction::ToggleSingleQuote in action processing
    - Invert state.single_quote_mode value
    - Call state.save() to persist change
    - _Requirements: 2.1, 2.4_
  
  - [ ]* 3.2 Write unit tests for toggle action handler
    - Test mode inversion from false to true
    - Test mode inversion from true to false
    - Verify save() is called
    - _Requirements: 2.1, 2.4_

- [x] 4. Checkpoint - Ensure toggle button works
  - Ensure all tests pass, ask the user if questions arise.

- [x] 5. Implement helper function for finding first visible quote
  - [x] 5.1 Create get_first_visible_quote function
    - Implement function that takes &[Quote] and returns Option<usize>
    - Return Some(index) for first quote where is_hidden is false
    - Return None if all quotes are hidden or list is empty
    - _Requirements: 5.1, 5.2, 5.3_
  
  - [ ]* 5.2 Write property test for first visible quote selection
    - **Property 3: First visible quote is always selected in single mode**
    - **Validates: Requirements 5.1**
  
  - [ ]* 5.3 Write unit tests for get_first_visible_quote
    - Test with all quotes visible (returns index 0)
    - Test with first quote hidden (returns next visible)
    - Test with all quotes hidden (returns None)
    - Test with empty list (returns None)
    - _Requirements: 5.1, 5.2, 5.3_

- [x] 6. Implement single quote mode rendering
  - [x] 6.1 Create render_single_quote_mode function
    - Call get_first_visible_quote to find quote to display
    - Handle None case with "No visible quotes available" message
    - Calculate available display area
    - Use vertical_centered layout for centering
    - Render main_text with centered alignment
    - Render sub_text if present with configured gap
    - Do not render card background or border
    - _Requirements: 3.1, 3.2, 3.3, 3.4, 3.5, 8.1, 8.2, 8.3, 8.4_
  
  - [ ]* 6.2 Write property test for single quote rendering
    - **Property 2: Single quote mode always shows exactly one quote**
    - **Validates: Requirements 3.1**
  
  - [ ]* 6.3 Write property test for no card rendering
    - **Property 5: No card rendering in single quote mode**
    - **Validates: Requirements 3.2, 8.1**

- [x] 7. Integrate mode selection into main rendering
  - [x] 7.1 Add conditional rendering in render_main_content
    - Check state.single_quote_mode value
    - If true, call render_single_quote_mode
    - If false, call existing render_all_quotes_mode (or equivalent)
    - _Requirements: 2.2, 2.3, 3.1, 4.1, 4.2, 4.3_
  
  - [ ]* 7.2 Write integration tests for mode switching
    - Test rendering switches correctly when mode changes
    - Verify correct function is called for each mode
    - _Requirements: 2.2, 2.3_

- [x] 8. Checkpoint - Ensure rendering works correctly
  - Ensure all tests pass, ask the user if questions arise.

- [ ] 9. Implement state persistence
  - [x] 9.1 Add single_quote_mode to AppConfig struct
    - Add field to AppConfig for serialization
    - Update AppConfig::from(AppState) conversion
    - Update AppState::from(AppConfig) conversion
    - _Requirements: 6.1, 6.2_
  
  - [x] 9.2 Ensure save() persists single_quote_mode
    - Verify AppState::save() includes single_quote_mode in saved config
    - _Requirements: 6.1_
  
  - [x] 9.3 Ensure load() restores single_quote_mode
    - Verify AppState::default() or load function reads single_quote_mode from config
    - Verify default value is false when no saved config exists
    - _Requirements: 6.2, 6.3_
  
  - [x] 9.4 Write property test for mode persistence
    - **Property 4: Mode persists across application restarts**
    - **Validates: Requirements 6.1, 6.2**

- [ ] 10. Final checkpoint - Ensure all tests pass
  - Ensure all tests pass, ask the user if questions arise.

## Notes

- Tasks marked with `*` are optional and can be skipped for faster MVP
- Each task references specific requirements for traceability
- The implementation builds incrementally: data structures → UI controls → logic → rendering → persistence
- Property tests validate universal correctness properties from the design document
- Unit tests validate specific examples and edge cases
- Integration tests ensure components work together correctly
