# Requirements Document

## Introduction

This document specifies the requirements for a single quote toggle button feature that allows users to switch between viewing all quotes with cards (normal mode) and viewing only the first visible quote without a card in a focused, distraction-free display (single quote mode).

## Glossary

- **System**: The quote display application
- **Toggle_Button**: The UI control in the title bar that switches display modes
- **Single_Quote_Mode**: Display state showing only the first visible quote without card styling
- **Normal_Mode**: Display state showing all visible quotes with card styling (existing behavior)
- **Quote**: A data structure containing main_text, sub_text, and is_hidden fields
- **Visible_Quote**: A quote where is_hidden = false
- **Card**: Visual container with background and border styling around a quote
- **Title_Bar**: The top bar of the application containing control buttons
- **App_State**: The application state structure containing quotes and configuration

## Requirements

### Requirement 1: Toggle Button Display

**User Story:** As a user, I want to see a toggle button in the title bar, so that I can easily switch between display modes.

#### Acceptance Criteria

1. THE System SHALL display a toggle button in the title bar with an appropriate icon
2. WHEN the single quote mode is active, THE Toggle_Button SHALL display in an active/highlighted state
3. WHEN the normal mode is active, THE Toggle_Button SHALL display in an inactive state
4. WHEN the user hovers over the toggle button, THE System SHALL provide visual feedback

### Requirement 2: Mode Switching

**User Story:** As a user, I want to click the toggle button to switch display modes, so that I can choose my preferred viewing experience.

#### Acceptance Criteria

1. WHEN the user clicks the toggle button, THE System SHALL invert the current display mode
2. WHEN switching from normal mode to single quote mode, THE System SHALL change from showing all visible quotes to showing only the first visible quote
3. WHEN switching from single quote mode to normal mode, THE System SHALL change from showing only the first visible quote to showing all visible quotes
4. WHEN the mode is toggled, THE System SHALL persist the new mode setting immediately

### Requirement 3: Single Quote Mode Display

**User Story:** As a user, I want to view only the first quote in a focused display, so that I can concentrate on one motivational message without distractions.

#### Acceptance Criteria

1. WHILE in single quote mode, THE System SHALL display only the first visible quote
2. WHILE in single quote mode, THE System SHALL render the quote without card styling
3. WHILE in single quote mode, THE System SHALL center the quote text vertically and horizontally in the available space
4. WHILE in single quote mode, THE System SHALL use the full display area for the quote
5. WHILE in single quote mode, THE System SHALL display both main text and sub text if sub text is present

### Requirement 4: Normal Mode Display

**User Story:** As a user, I want to view all my quotes with cards, so that I can see my full collection in an organized manner.

#### Acceptance Criteria

1. WHILE in normal mode, THE System SHALL display all visible quotes
2. WHILE in normal mode, THE System SHALL render each quote with card styling
3. WHILE in normal mode, THE System SHALL use the existing quote display layout

### Requirement 5: First Visible Quote Selection

**User Story:** As a user, I want the system to automatically select the first non-hidden quote in single quote mode, so that I always see relevant content.

#### Acceptance Criteria

1. WHEN determining which quote to display in single quote mode, THE System SHALL select the first quote where is_hidden is false
2. WHEN all quotes are hidden, THE System SHALL display a message indicating no visible quotes are available
3. WHEN the quotes list is empty, THE System SHALL display a message indicating no quotes are available

### Requirement 6: State Persistence

**User Story:** As a user, I want my display mode preference to be remembered, so that the application opens in my preferred mode.

#### Acceptance Criteria

1. WHEN the display mode is changed, THE System SHALL save the mode setting to persistent storage
2. WHEN the application starts, THE System SHALL load the previously saved display mode setting
3. WHEN no saved mode setting exists, THE System SHALL default to normal mode

### Requirement 7: Toggle Idempotence

**User Story:** As a developer, I want the toggle operation to be predictable, so that the system behavior is reliable.

#### Acceptance Criteria

1. WHEN the toggle button is clicked twice in succession, THE System SHALL return to the original display mode
2. THE System SHALL ensure that toggling is a pure inversion operation with no side effects on other state

### Requirement 8: Rendering Consistency

**User Story:** As a user, I want the quote display to be consistent with the selected mode, so that the interface behaves predictably.

#### Acceptance Criteria

1. WHILE in single quote mode, THE System SHALL not render any card backgrounds or borders
2. WHILE in single quote mode, THE System SHALL apply text styling consistently with normal mode
3. WHILE in single quote mode, THE System SHALL respect the configured text size and color settings
4. WHILE in single quote mode, THE System SHALL maintain the configured gap between main text and sub text
