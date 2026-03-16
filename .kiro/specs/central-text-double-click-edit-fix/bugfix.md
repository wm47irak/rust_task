# Bugfix Requirements Document

## Introduction

Double-clicking on text in the central display area does not trigger edit mode. The application has a Rust GUI using egui where users should be able to double-click any text (main or sub text) in quote cards displayed in the central area to make it editable. The text should then populate the "add custom text" input fields for editing. Currently, the double-click detection logic exists but is blocked by an overlapping interaction layer that consumes click events before they reach the text elements.

## Bug Analysis

### Current Behavior (Defect)

1.1 WHEN a user double-clicks on main text in a quote card in the central display THEN the system does not enter edit mode and the text remains non-editable

1.2 WHEN a user double-clicks on sub text in a quote card in the central display THEN the system does not enter edit mode and the text remains non-editable

1.3 WHEN a user double-clicks on any text in a quote card THEN the full-card interaction layer with `Sense::click()` consumes the click events before they reach the text label's double-click handlers

### Expected Behavior (Correct)

2.1 WHEN a user double-clicks on main text in a quote card in the central display THEN the system SHALL enter edit mode, set `editing_quote_index` to the card's index, populate `main_text_input` and `sub_text_input` fields, focus the main text edit field, and position the cursor at the clicked location

2.2 WHEN a user double-clicks on sub text in a quote card in the central display THEN the system SHALL enter edit mode, set `editing_quote_index` to the card's index, populate `main_text_input` and `sub_text_input` fields, focus the sub text edit field, and position the cursor at the clicked location

2.3 WHEN a user double-clicks on text in a quote card THEN the system SHALL allow the double-click event to reach the text label's interaction handler without being blocked by the full-card interaction layer

### Unchanged Behavior (Regression Prevention)

3.1 WHEN a user single-clicks on the card background (not on text) THEN the system SHALL CONTINUE TO handle the card-level interaction without triggering edit mode

3.2 WHEN a user hovers over a quote card THEN the system SHALL CONTINUE TO display the hover effects (lighter background, brighter glow, enhanced border)

3.3 WHEN a quote card is already in edit mode THEN the system SHALL CONTINUE TO display TextEdit widgets for main and sub text with proper focus management

3.4 WHEN a user double-clicks on text in Bengali script THEN the system SHALL CONTINUE TO use the cosmic_text shaper for rendering and hit-testing

3.5 WHEN a user double-clicks on text in Latin script THEN the system SHALL CONTINUE TO use egui's galley layout for cursor positioning
