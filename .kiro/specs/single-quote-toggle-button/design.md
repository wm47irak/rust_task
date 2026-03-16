# Design Document: Single Quote Toggle Button

## Overview

Add a toggle button to the title bar that switches between two display modes: (1) showing all visible quotes in cards (current behavior), and (2) showing only the first quote from the list without a card, occupying the full display space. This provides a focused, distraction-free view of a single motivational quote.

## Main Algorithm/Workflow

```mermaid
sequenceDiagram
    participant User
    participant TitleBar
    participant AppState
    participant RenderMain
    
    User->>TitleBar: Click toggle button
    TitleBar->>AppState: Toggle single_quote_mode flag
    AppState->>AppState: Update state
    AppState->>RenderMain: Render with new mode
    alt single_quote_mode = true
        RenderMain->>RenderMain: Display first quote only (no card)
    else single_quote_mode = false
        RenderMain->>RenderMain: Display all visible quotes (with cards)
    end
    RenderMain-->>User: Updated display
```

## Core Interfaces/Types

```rust
// Add to AppState struct
pub struct AppState {
    // ... existing fields ...
    
    // New field for single quote mode
    pub single_quote_mode: bool,
}

// Add to TitleBarAction enum
pub enum TitleBarAction {
    // ... existing variants ...
    
    ToggleSingleQuote,
}

// Add to TitleBarState struct
pub struct TitleBarState {
    // ... existing fields ...
    
    pub single_quote_btn_hovered: bool,
}

// Add to icons module
pub mod icons {
    // ... existing icons ...
    
    pub const SINGLE_QUOTE: TitleBarIcon = 
        TitleBarIcon::new("\u{f10d}", "Toggle Single Quote", 20.0, 16.0);
}
```

## Key Functions with Formal Specifications

### Function 1: toggle_single_quote_mode()

```rust
fn toggle_single_quote_mode(state: &mut AppState)
```

**Preconditions:**
- `state` is a valid mutable reference to AppState
- `state.single_quote_mode` is a boolean value

**Postconditions:**
- `state.single_quote_mode` is inverted (true becomes false, false becomes true)
- State is saved to persistence
- No other state fields are modified

**Loop Invariants:** N/A (no loops)

### Function 2: get_first_visible_quote()

```rust
fn get_first_visible_quote(quotes: &[Quote]) -> Option<usize>
```

**Preconditions:**
- `quotes` is a valid slice of Quote objects
- Each quote has an `is_hidden` boolean field

**Postconditions:**
- Returns `Some(index)` where index is the first non-hidden quote
- Returns `None` if all quotes are hidden or list is empty
- Does not modify the quotes slice

**Loop Invariants:**
- All previously checked quotes were hidden when loop continues
- Index remains within bounds of quotes slice

### Function 3: render_single_quote_mode()

```rust
fn render_single_quote_mode(
    ctx: &Context,
    ui: &mut egui::Ui,
    state: &AppState,
    shaper: &mut Option<ShapeContext>
)
```

**Preconditions:**
- `ctx` is a valid egui Context
- `ui` is a valid mutable egui::Ui reference
- `state.quotes` contains at least one non-hidden quote
- `shaper` is properly initialized

**Postconditions:**
- Renders the first visible quote without card styling
- Text occupies full available display space
- Uses centered vertical and horizontal alignment
- No side effects on state (read-only rendering)

**Loop Invariants:** N/A (no loops in main logic)

## Algorithmic Pseudocode

### Main Toggle Algorithm

```pascal
ALGORITHM handleSingleQuoteToggle(state)
INPUT: state of type AppState
OUTPUT: None (modifies state in place)

BEGIN
  // Toggle the mode flag
  state.single_quote_mode ← NOT state.single_quote_mode
  
  // Persist the change
  saveState(state)
  
  // UI will automatically re-render on next frame
END
```

**Preconditions:**
- state is valid and initialized
- state.single_quote_mode is a boolean

**Postconditions:**
- state.single_quote_mode is inverted
- Changes are persisted to settings.json

**Loop Invariants:** N/A

### Render Mode Selection Algorithm

```pascal
ALGORITHM renderMainContent(ctx, ui, state, shaper)
INPUT: ctx (Context), ui (Ui), state (AppState), shaper (ShapeContext)
OUTPUT: None (renders to UI)

BEGIN
  // Determine which render mode to use
  IF state.single_quote_mode = true THEN
    renderSingleQuoteMode(ctx, ui, state, shaper)
  ELSE
    renderAllQuotesMode(ctx, ui, state, shaper)
  END IF
END
```

**Preconditions:**
- All parameters are valid and initialized
- state.quotes is not null

**Postconditions:**
- Appropriate render function is called based on mode
- UI is updated with quote display

**Loop Invariants:** N/A

### Single Quote Rendering Algorithm

```pascal
ALGORITHM renderSingleQuoteMode(ctx, ui, state, shaper)
INPUT: ctx (Context), ui (Ui), state (AppState), shaper (ShapeContext)
OUTPUT: None (renders to UI)

BEGIN
  // Find first visible quote
  firstIndex ← getFirstVisibleQuote(state.quotes)
  
  IF firstIndex = NULL THEN
    displayMessage(ui, "No visible quotes available")
    RETURN
  END IF
  
  quote ← state.quotes[firstIndex]
  
  // Calculate full display area
  availableRect ← ui.availableRect()
  
  // Center the text vertically and horizontally
  ui.vertical_centered(|innerUi| {
    innerUi.add_space(availableRect.height * 0.3)
    
    // Render main text (no card background)
    renderShapedText(
      innerUi,
      quote.main_text,
      state.text_style.main_text_size,
      state.text_style.main_text_color,
      shaper,
      centered = true
    )
    
    innerUi.add_space(state.text_style.between_gap)
    
    // Render sub text if present
    IF quote.sub_text IS NOT EMPTY THEN
      renderShapedText(
        innerUi,
        quote.sub_text,
        state.text_style.sub_text_size,
        state.text_style.sub_text_color,
        shaper,
        centered = true
      )
    END IF
  })
END
```

**Preconditions:**
- state.quotes contains at least one quote
- ui has available rendering space
- shaper is properly initialized

**Postconditions:**
- First visible quote is rendered without card
- Text is centered in available space
- No card background or border is drawn

**Loop Invariants:**
- When iterating through quotes to find first visible: all previously checked quotes were hidden

### Get First Visible Quote Algorithm

```pascal
ALGORITHM getFirstVisibleQuote(quotes)
INPUT: quotes of type Array<Quote>
OUTPUT: index of type Option<usize>

BEGIN
  IF quotes.length = 0 THEN
    RETURN NULL
  END IF
  
  FOR i FROM 0 TO quotes.length - 1 DO
    ASSERT i < quotes.length
    
    IF quotes[i].is_hidden = false THEN
      RETURN Some(i)
    END IF
  END FOR
  
  // All quotes are hidden
  RETURN NULL
END
```

**Preconditions:**
- quotes is a valid array (may be empty)
- Each quote has an is_hidden boolean field

**Postconditions:**
- Returns Some(index) where quotes[index].is_hidden = false
- Returns NULL if all quotes are hidden or array is empty
- Does not modify quotes array

**Loop Invariants:**
- All quotes from index 0 to i-1 are hidden when loop continues
- i remains within bounds [0, quotes.length)

## Example Usage

```rust
// Example 1: Adding the toggle button to title bar
fn render_title_bar(ctx: &Context, state: &mut AppState) -> Vec<TitleBarAction> {
    let mut actions = Vec::new();
    
    // ... existing buttons ...
    
    // Add single quote toggle button
    let single_quote_resp = draw_icon_button(
        ui,
        &icons::SINGLE_QUOTE,
        state.title_bar_state.single_quote_btn_hovered,
        state.single_quote_mode, // Active when in single quote mode
    );
    
    if single_quote_resp.hovered() {
        state.title_bar_state.single_quote_btn_hovered = true;
    }
    
    if single_quote_resp.clicked() {
        actions.push(TitleBarAction::ToggleSingleQuote);
    }
    
    actions
}

// Example 2: Handling the toggle action
fn handle_title_bar_actions(actions: Vec<TitleBarAction>, state: &mut AppState) {
    for action in actions {
        match action {
            // ... existing actions ...
            
            TitleBarAction::ToggleSingleQuote => {
                state.single_quote_mode = !state.single_quote_mode;
                state.save();
            }
        }
    }
}

// Example 3: Conditional rendering in main content
pub fn render_main_content(
    ctx: &Context,
    state: &mut AppState,
    window: &Window,
    shaper: &mut Option<ShapeContext>,
) {
    // ... title bar and panels ...
    
    egui::CentralPanel::default().show(ctx, |ui| {
        if state.single_quote_mode {
            // Render only first quote without card
            render_single_quote_mode(ctx, ui, state, shaper);
        } else {
            // Render all visible quotes with cards (existing behavior)
            render_all_quotes_mode(ctx, ui, state, shaper);
        }
    });
}

// Example 4: Persistence
impl AppState {
    pub fn save(&self) {
        let config = AppConfig {
            quotes: self.quotes.clone(),
            interval_secs: self.interval_secs,
            theme: self.theme.clone(),
            text_style: self.text_style.clone(),
            single_quote_mode: self.single_quote_mode, // Save the mode
        };
        config.save();
    }
}
```

## Correctness Properties

```rust
// Property 1: Toggle operation is idempotent after two applications
#[test]
fn property_toggle_twice_returns_to_original() {
    let mut state = create_test_state();
    let original = state.single_quote_mode;
    
    state.single_quote_mode = !state.single_quote_mode;
    state.single_quote_mode = !state.single_quote_mode;
    
    assert_eq!(state.single_quote_mode, original);
}

// Property 2: Single quote mode always shows exactly one quote
#[test]
fn property_single_mode_shows_one_quote() {
    let mut state = create_test_state_with_quotes(5);
    state.single_quote_mode = true;
    
    let rendered_count = count_rendered_quotes(&state);
    assert_eq!(rendered_count, 1);
}

// Property 3: First visible quote is always selected in single mode
#[test]
fn property_first_visible_quote_selected() {
    let mut state = create_test_state();
    state.quotes[0].is_hidden = true;
    state.quotes[1].is_hidden = true;
    state.quotes[2].is_hidden = false; // First visible
    
    let first_visible = get_first_visible_quote(&state.quotes);
    assert_eq!(first_visible, Some(2));
}

// Property 4: Mode persists across application restarts
#[test]
fn property_mode_persists() {
    let mut state = create_test_state();
    state.single_quote_mode = true;
    state.save();
    
    let loaded_state = AppState::default(); // Loads from saved config
    assert_eq!(loaded_state.single_quote_mode, true);
}

// Property 5: No card rendering in single quote mode
#[test]
fn property_no_card_in_single_mode() {
    let state = create_test_state();
    state.single_quote_mode = true;
    
    // Verify render_quote_card is not called
    // Verify no card background/border is drawn
    assert!(no_card_elements_rendered(&state));
}
```
