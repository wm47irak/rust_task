// =============================================================================
// RESIZE FIX — দুটো সমস্যার সমাধান:
//   1. Window shaking during resize
//   2. Window can resize to zero from top/bottom
//
// ROOT CAUSE:
//   egui render function-এ manual resize loop (manual_resize_start) প্রতি 33ms-এ
//   set_outer_position() + request_inner_size() call করে → shaking।
//   native_drag module-এ WM_NCHITTEST দিয়ে OS-native resize already আছে,
//   কিন্তু egui-level code সেটাকে bypass করে নিজেই চালায়।
//
// SOLUTION:
//   Windows-এ manual loop সম্পূর্ণ মুছে দাও।
//   OS-ই resize handle করবে (exactly like Chrome/Notepad).
//   Non-Windows-এ drag_resize_window() fallback রাখো।
// =============================================================================


// ─────────────────────────────────────────────────────────────────────────────
// CHANGE 1: MIN_WINDOW_SIZE — (1,1) থেকে meaningful value-এ পরিবর্তন
// File: src/main.rs, constants section (~line 107)
// ─────────────────────────────────────────────────────────────────────────────

// BEFORE:
// const MIN_WINDOW_SIZE: (u32, u32) = (1, 1);

// AFTER:
const MIN_WINDOW_SIZE: (u32, u32) = (320, 160);


// ─────────────────────────────────────────────────────────────────────────────
// CHANGE 2: AppState থেকে manual resize fields সরাও
// File: src/main.rs, AppState struct (~line 456)
// ─────────────────────────────────────────────────────────────────────────────

// REMOVE these fields from AppState struct:
//   pub manual_resize_start: Option<(winit::window::ResizeDirection, i32, i32, i32, i32, u32, u32)>,
//   pub last_resize_update: Option<Instant>,
//
// KEEP these (used for rotation transform):
//   pub stable_content_rect: Option<Rect>,   ← keep
//   pub last_redraw_request: Option<Instant>, ← keep


// ─────────────────────────────────────────────────────────────────────────────
// CHANGE 3: AppState Default impl-এ same fields সরাও
// File: src/main.rs, impl Default for AppState (~line 530 and ~line 620)
// ─────────────────────────────────────────────────────────────────────────────

// REMOVE from both Default branches:
//   manual_resize_start: None,
//   last_resize_update: None,


// ─────────────────────────────────────────────────────────────────────────────
// CHANGE 4: native_drag module-এ minimum size enforcement
// File: src/main.rs, native_drag module, wnd_proc function
// ─────────────────────────────────────────────────────────────────────────────
//
// BEFORE (current — শুধু border*2 check, zero-resize হয়):
// let left   = (pt.x as f32) < border && client_w > (2.0 * border);
// let right  = (pt.x as f32) > (client_w - border) && client_w > (2.0 * border);
// let top    = (pt.y as f32) < border && client_h > (2.0 * border);
// let bottom = (pt.y as f32) > (client_h - border) && client_h > (2.0 * border);
//
// AFTER (proper minimum size — 320x160 logical px):
// const MIN_LOGICAL_W: f32 = 320.0;
// const MIN_LOGICAL_H: f32 = 160.0;
// let left   = (pt.x as f32) < border && (client_w / scale) > MIN_LOGICAL_W;
// let right  = (pt.x as f32) > (client_w - border) && (client_w / scale) > MIN_LOGICAL_W;
// let top    = (pt.y as f32) < border && (client_h / scale) > MIN_LOGICAL_H;
// let bottom = (pt.y as f32) > (client_h - border) && (client_h / scale) > MIN_LOGICAL_H;


// ─────────────────────────────────────────────────────────────────────────────
// CHANGE 5: render() function-এ manual resize সম্পূর্ণ replace
// File: src/main.rs, AppRunner::render() method
//
// BEFORE section (এই পুরো block মুছো, ~line 2180-2280):
// ─────────────────────────────────────────────────────────────────────────────

/*
    // ── REMOVE THIS ENTIRE BLOCK ──────────────────────────────────────────────
    let mut is_resizing = false;
    // Handle active manual resizing
    if let Some((dir, start_cx, start_cy, start_wx, start_wy, start_w, start_h)) =
        app_state.manual_resize_start
    {
        is_resizing = true;
        if ctx.input(|i| i.pointer.primary_down()) {
            let now = Instant::now();
            let should_update = app_state.last_resize_update
                .map_or(true, |last| now.duration_since(last) >= Duration::from_millis(33));
            if should_update {
                if let Some((cx, cy)) = get_global_cursor() {
                    // ... 60 lines of manual position calculation ...
                    app_state.last_resize_update = Some(now);
                }
            }
        } else {
            app_state.manual_resize_start = None;
            app_state.stable_content_rect = None;
        }
    }
    // ── END REMOVE ────────────────────────────────────────────────────────────
*/

// ─────────────────────────────────────────────────────────────────────────────
// CHANGE 5 (continued): AFTER — নতুন clean resize detection block
// এটা শুধু cursor icon set করে এবং OS-কে resize দেয়।
// shaking নেই কারণ OS-ই সব handle করে (WM_NCHITTEST → HTLEFT/etc.)
// ─────────────────────────────────────────────────────────────────────────────

// ── PASTE THIS IN PLACE OF THE REMOVED BLOCK ─────────────────────────────
//
//   // Frameless window border resize — cursor icon + OS-native drag
//   {
//       let border = 8.0;
//       let screen_rect = ctx.screen_rect();
//       if let Some(pos) = ctx.input(|i| i.pointer.hover_pos()) {
//           let left   = pos.x < border;
//           let right  = pos.x > screen_rect.max.x - border;
//           let top    = pos.y < border && pos.y >= 0.0;
//           let bottom = pos.y > screen_rect.max.y - border;
//
//           if left || right || top || bottom {
//               // Set cursor icon
//               let cursor = match (top || bottom, left || right, top && left, top && right, bottom && left, bottom && right) {
//                   (_, _, true,  false, false, false) => egui::CursorIcon::ResizeNwSe,
//                   (_, _, false, true,  false, false) => egui::CursorIcon::ResizeNeSw,
//                   (_, _, false, false, true,  false) => egui::CursorIcon::ResizeNeSw,
//                   (_, _, false, false, false, true ) => egui::CursorIcon::ResizeNwSe,
//                   (true,  false, ..)                 => egui::CursorIcon::ResizeVertical,
//                   (false, true,  ..)                 => egui::CursorIcon::ResizeHorizontal,
//                   _                                  => egui::CursorIcon::Default,
//               };
//               ctx.set_cursor_icon(cursor);
//
//               // On press → hand off to OS (zero shaking, exactly like Chrome/Notepad)
//               if ctx.input(|i| i.pointer.primary_pressed()) {
//                   use winit::window::ResizeDirection;
//                   let dir = if top && left        { ResizeDirection::NorthWest }
//                             else if top && right  { ResizeDirection::NorthEast }
//                             else if bottom && left{ ResizeDirection::SouthWest }
//                             else if bottom && right{ ResizeDirection::SouthEast}
//                             else if top           { ResizeDirection::North }
//                             else if bottom        { ResizeDirection::South }
//                             else if left          { ResizeDirection::West }
//                             else                  { ResizeDirection::East };
//
//                   // OS takes over — no manual polling, no shaking
//                   let _ = window.drag_resize_window(dir);
//               }
//           }
//       }
//   }
//   // Note: is_resizing variable সম্পূর্ণ মুছে গেছে — আর দরকার নেই
// ── END PASTE ─────────────────────────────────────────────────────────────


// ─────────────────────────────────────────────────────────────────────────────
// CHANGE 6: stable_content_rect simplify করো
// render() function-এ, content_rect calculation (~line 2155-2175)
// Manual resize-এর জন্য complex threshold logic আর দরকার নেই।
// ─────────────────────────────────────────────────────────────────────────────

// BEFORE (complex threshold):
/*
    let content_rect = if let Some(stable_rect) = app_state.stable_content_rect {
        let width_diff = (new_content_rect.width() - stable_rect.width()).abs();
        let height_diff = (new_content_rect.height() - stable_rect.height()).abs();
        let threshold = if app_state.manual_resize_start.is_some() { 5.0 } else { 2.0 };
        if width_diff > threshold || height_diff > threshold {
            app_state.stable_content_rect = Some(new_content_rect);
            new_content_rect
        } else {
            stable_rect
        }
    } else {
        app_state.stable_content_rect = Some(new_content_rect);
        new_content_rect
    };
*/

// AFTER (simple — always use current rect, rotation transform handles smoothing):
/*
    let content_rect = new_content_rect;
    app_state.stable_content_rect = Some(content_rect);
*/


// ─────────────────────────────────────────────────────────────────────────────
// CHANGE 7: window creation-এ min_inner_size update
// File: src/main.rs, AppRunner::resumed() (~line 2080)
// ─────────────────────────────────────────────────────────────────────────────

// BEFORE:
//   .with_min_inner_size(LogicalSize::new(MIN_WINDOW_SIZE.0 as f64, MIN_WINDOW_SIZE.1 as f64))
//   (এটা now (320, 160) হবে CHANGE 1-এর কারণে — automatically fixed)

// ─────────────────────────────────────────────────────────────────────────────
// SUMMARY OF ALL CHANGES:
// ─────────────────────────────────────────────────────────────────────────────
//
//  ✅ CHANGE 1 — MIN_WINDOW_SIZE: (1,1) → (320, 160)
//     Effect: OS-level minimum enforced, zero-resize সম্পূর্ণ বন্ধ
//
//  ✅ CHANGE 2+3 — Remove manual_resize_start, last_resize_update from AppState
//     Effect: Dead code সরিয়ে cleaner state
//
//  ✅ CHANGE 4 — native_drag WM_NCHITTEST minimum fix
//     Effect: Resize border disabled when already at minimum size
//
//  ✅ CHANGE 5 — Replace 60-line manual resize loop with 3-line OS handoff
//     Effect: ZERO shaking — OS handles entire resize like Chrome/Notepad
//             WM_ENTERSIZEMOVE/WM_EXITSIZEMOVE already suppress rendering during drag
//
//  ✅ CHANGE 6 — Simplify stable_content_rect (threshold logic সরাও)
//     Effect: Rotation transform always uses accurate content rect
//
// WHY CHROME/NOTEPAD DON'T SHAKE:
//   They return HTLEFT/HTRIGHT/HTTOP/HTBOTTOM from WM_NCHITTEST.
//   Windows enters its own modal resize loop (WM_ENTERSIZEMOVE).
//   The app just renders the new size — no position polling, no manual updates.
//   তোমার native_drag module এটাই করে — কিন্তু egui-level code সেটাকে
//   bypass করছিল। এখন সে bypass আর নেই।
// =============================================================================
