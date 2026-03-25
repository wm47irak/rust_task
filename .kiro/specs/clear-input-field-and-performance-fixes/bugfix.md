# Bugfix Requirements Document

## Introduction

This document specifies the requirements for fixing four critical bugs in the Rust/egui quote card application. The bugs affect card height management, text rendering performance with large content, input field clearing behavior, and excessive CPU usage from cursor movement events. These fixes will improve application stability, performance, and user experience.

## Bug Analysis

### Current Behavior (Defect)

1.1 WHEN a quote card contains large text content THEN the system ignores `set_max_height` on `allocate_ui_with_layout` and allows the card to expand indefinitely beyond the intended 200px height limit

1.2 WHEN text content contains 1 million or more characters THEN the system tessellates all text every frame at 60fps, processing millions of glyphs and causing the application to freeze

1.3 WHEN the user clicks on empty canvas area outside of quote cards THEN the system does not clear the side panel input fields (main_text_input and sub_text_input)

1.4 WHEN the mouse cursor moves by any pixel amount THEN the system triggers a full CPU re-render via the CursorMoved event handler, causing excessive redraws and performance degradation

### Expected Behavior (Correct)

2.1 WHEN a quote card contains large text content THEN the system SHALL maintain a fixed height of 200px and wrap the TextEdit inside a ScrollArea with fixed height to prevent card expansion

2.2 WHEN text content contains 1 million or more characters THEN the system SHALL store the full text in state but only display the first 100,000 characters in the TextEdit, and SHALL show a truncation notice when text exceeds the display limit

2.3 WHEN the user clicks on empty canvas area outside of quote cards THEN the system SHALL clear both main_text_input and sub_text_input fields in the side panel

2.4 WHEN the mouse cursor moves THEN the system SHALL only repaint if egui is actively tracking hover state (pointer over interactive area), and SHALL only keep Poll mode active when animating

### Unchanged Behavior (Regression Prevention)

3.1 WHEN a quote card contains text content under the display limit THEN the system SHALL CONTINUE TO render all text content normally without truncation

3.2 WHEN the user clicks on a quote card THEN the system SHALL CONTINUE TO load that card's content into the input fields without clearing them

3.3 WHEN the user types in the side panel input fields THEN the system SHALL CONTINUE TO update the text content in real-time

3.4 WHEN the user interacts with UI elements (buttons, text fields) THEN the system SHALL CONTINUE TO respond immediately with appropriate redraws

3.5 WHEN animations are active THEN the system SHALL CONTINUE TO maintain Poll mode for smooth animation rendering

3.6 WHEN the mouse hovers over interactive elements THEN the system SHALL CONTINUE TO provide visual feedback and update hover states
