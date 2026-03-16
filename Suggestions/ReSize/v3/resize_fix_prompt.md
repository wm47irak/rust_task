# AI Coding Prompt: Fix Smooth Window Resize + Zero-Size Support

## Context
Rust desktop app using `winit + softbuffer + egui`, frameless window on Windows.
The window has a custom `wndproc` subclass in a `native_drag` module.

## Problems to Fix
1. Window bumps/jumps like a black-and-white TV during resize
2. Window cannot be smoothly resized to very small sizes
3. The "Direct Render Bridge" (raw `*mut AppRunner` stored in a window property and
   called from `wndproc`) causes undefined behavior and re-entrancy bugs — REMOVE IT

---

## Fix 1 — Remove the Direct Render Bridge entirely

**Delete** all code that:
- Stores `APP_RUNNER_PTR` as a window property via `SetPropW`
- Retrieves it in `wnd_proc` and calls `runner.render(...)`
- Handles `WM_SIZE` or `WM_PAINT` inside `wnd_proc` to call render

Replace `native_drag::install(hwnd, runner_ptr)` signature with
`native_drag::install(hwnd)` — no raw pointer parameter needed.

**Reason**: `wndproc` is called from the OS message pump on the same thread as the
event loop, but calling `render()` from inside `wndproc` re-enters the borrow checker's
universe while the event loop stack is still live. This is UB in Rust and the actual
source of many of the "bumpy" artifacts.

---

## Fix 2 — Stop Windows from smearing old pixels (THE MAIN FIX for bumps)

Inside `wnd_proc`, add this handler **before** `WM_NCHITTEST`:

```rust
const WM_WINDOWPOSCHANGING: u32 = 0x0046;
const SWP_NOCOPYBITS: u32 = 0x0100;

#[repr(C)]
struct WINDOWPOS {
    hwnd: HWND,
    hwnd_insert_after: HWND,
    x: i32, y: i32, cx: i32, cy: i32,
    flags: u32,
}

if msg == WM_WINDOWPOSCHANGING {
    let wpos = &mut *(lparam.0 as *mut WINDOWPOS);
    wpos.flags |= SWP_NOCOPYBITS;
    // Do NOT return early — let DefWindowProc finish
}
```

**Why**: When you resize a window Windows by default BitBlts the old pixel content
into the new size before WM_PAINT fires. With softbuffer we always redraw the full
surface, so this copy only causes the "TV bump" artifacts. `SWP_NOCOPYBITS` tells
Windows to skip the copy and go straight to WM_PAINT.

---

## Fix 3 — Allow resize to zero / very small

In `wnd_proc`, add this handler:

```rust
const WM_GETMINMAXINFO: u32 = 0x0024;

if msg == WM_GETMINMAXINFO {
    // MINMAXINFO layout: reserved(8) + ptMaxSize(8) + ptMaxPosition(8)
    //                  + ptMinTrackSize(8) + ptMaxTrackSize(8)
    let ptr = lparam.0 as *mut i32;
    if !ptr.is_null() {
        // ptMinTrackSize is at offset 7 and 8 (x, y) in the i32 array
        *ptr.add(7) = 0; // ptMinTrackSize.x
        *ptr.add(8) = 0; // ptMinTrackSize.y
    }
    return LRESULT(0);
}
```

---

## Fix 4 — Remove WM_NCCALCSIZE handler

**Delete** the `WM_NCCALCSIZE` handler that returns `LRESULT(0)`.

```rust
// DELETE THIS ENTIRE BLOCK:
// if msg == WM_NCCALCSIZE && wparam.0 != 0 {
//     return LRESULT(0);
// }
```

**Why**: Returning 0 for `WM_NCCALCSIZE` removes the non-client area and looks
appealing but it breaks resize hit-testing in subtle ways and confuses DWM
composition. The window is already frameless via `with_decorations(false)` in winit
— no additional NCCALCSIZE override is needed.

---

## Fix 5 — Immediately render on Resized event (eliminates resize lag)

In `window_event`, change the `Resized` handler to call render immediately:

```rust
WindowEvent::Resized(size) => {
    if let Some(render_state) = self.render_state.as_mut() {
        render_state.resize(size.width, size.height);
    }
    // CRITICAL: Render immediately at the new size.
    // This fills the new surface before Windows has a chance to show it,
    // eliminating the blank-frame flash during resize.
    if let Some(window) = self.window.clone() {
        self.render(window.as_ref(), None);
    }
    event_loop.set_control_flow(winit::event_loop::ControlFlow::Poll);
}
```

Remove the `size_override: Option<(u32, u32)>` parameter from `render()` — it was
only needed for the now-deleted Direct Render Bridge. Change all `render(window, None)`
calls back to `render(window)`.

---

## Fix 6 — Never shrink the pixel buffer

In `cpu_render::CpuRenderState::resize`, keep the "never shrink" optimization:

```rust
pub fn resize(&mut self, w: u32, h: u32) {
    let (w, h) = (w.max(1), h.max(1));
    if w == self.width && h == self.height { return; }
    self.width = w;
    self.height = h;
    let _ = self.surface.resize(
        NonZeroU32::new(w).unwrap(),
        NonZeroU32::new(h).unwrap(),
    );
    // Grow only — shrinking causes spurious reallocations every frame during resize
    let needed = (w * h) as usize;
    if self.pixels.len() < needed {
        self.pixels.resize(needed, 0u32);
    }
}
```

And in `render()`, slice `pixels` to exactly `width * height` when copying to the
surface buffer:

```rust
if let Ok(mut buf) = self.surface.buffer_mut() {
    let needed = (self.width * self.height) as usize;
    buf.copy_from_slice(&self.pixels[..needed]);
    let _ = buf.present();
}
```

---

## Fix 7 — Keep WM_ERASEBKGND suppressed

Ensure `wnd_proc` still has:

```rust
const WM_ERASEBKGND: u32 = 0x0014;
if msg == WM_ERASEBKGND { return LRESULT(1); }
```

---

## Fix 8 — Keep WM_ENTERSIZEMOVE / WM_EXITSIZEMOVE skip logic

```rust
if msg == WM_ENTERSIZEMOVE { IS_DRAGGING.store(true, Ordering::Relaxed); }
if msg == WM_EXITSIZEMOVE  {
    IS_DRAGGING.store(false, Ordering::Relaxed);
    use windows::Win32::Graphics::Gdi::InvalidateRect;
    let _ = InvalidateRect(hwnd, None, false);
}
```

But in `AppRunner::render()`, remove the early-return on `is_dragging()`:

```rust
// DELETE this block — we now render during drag correctly:
// #[cfg(windows)]
// if native_drag::is_dragging() { return; }
```

The skip-render-during-drag was only valid when the Direct Render Bridge handled
rendering from inside `wndproc`. Now that rendering happens in the normal event loop,
we want to render every frame including during drag.

---

## Fix 9 — WM_NCHITTEST must handle tiny windows

The resize border check must handle overlapping edges in tiny windows:

```rust
if msg == WM_NCHITTEST {
    let default = DefWindowProcW(hwnd, msg, wparam, lparam);
    if default.0 == HTCLIENT {
        let screen_x = (lparam.0 & 0xFFFF) as i16 as i32;
        let screen_y = ((lparam.0 >> 16) & 0xFFFF) as i16 as i32;
        let mut pt = POINT { x: screen_x, y: screen_y };
        let _ = ScreenToClient(hwnd, &mut pt);

        let dpi   = GetDpiForWindow(hwnd);
        let scale = dpi as f32 / 96.0;

        let mut rect = RECT::default();
        let _ = GetClientRect(hwnd, &mut rect);
        let client_w = rect.right  as f32;
        let client_h = rect.bottom as f32;

        let border = RESIZE_BORDER_PX.load(Ordering::Relaxed) as f32 * scale;
        let lx = pt.x as f32;
        let ly = pt.y as f32;

        // When the window is very small, left/right or top/bottom can both be true.
        // Pick the closer edge to allow resizing from all sides even at 1px size.
        let is_left   = lx < border   && (!( lx > client_w - border) || lx < client_w / 2.0);
        let is_right  = lx > client_w - border && (!(lx < border)    || lx >= client_w / 2.0);
        let is_top    = ly < border   && (!(ly > client_h - border)  || ly < client_h / 2.0);
        let is_bottom = ly > client_h - border && (!(ly < border)    || ly >= client_h / 2.0);

        if is_top    && is_left  { return LRESULT(HTTOPLEFT);     }
        if is_top    && is_right { return LRESULT(HTTOPRIGHT);    }
        if is_bottom && is_left  { return LRESULT(HTBOTTOMLEFT);  }
        if is_bottom && is_right { return LRESULT(HTBOTTOMRIGHT); }
        if is_top                { return LRESULT(HTTOP);         }
        if is_bottom             { return LRESULT(HTBOTTOM);      }
        if is_left               { return LRESULT(HTLEFT);        }
        if is_right              { return LRESULT(HTRIGHT);       }

        // Title-bar drag zone (use dynamic width from egui layout)
        let title_h    = TITLE_BAR_H_PX.load(Ordering::Relaxed) as f32 * scale;
        let dyn_w      = DRAG_WIDTH_PX.load(Ordering::Relaxed)   as f32;
        let (drag_start, drag_width) = if dyn_w > 0.0 {
            (DRAG_START_X_PX.load(Ordering::Relaxed) as f32 * scale, dyn_w * scale)
        } else {
            let left_dead  = LEFT_DEAD_PX.load(Ordering::Relaxed)     as f32 * scale;
            let right_btns = RIGHT_BUTTONS_PX.load(Ordering::Relaxed) as f32 * scale;
            (left_dead, client_w - right_btns - left_dead)
        };

        if ly >= 0.0 && ly < title_h
           && lx >= drag_start && lx < drag_start + drag_width
        {
            return LRESULT(HTCAPTION);
        }
    }
    return default;
}
```

---

## Final Checklist

After applying all fixes, verify:
- [ ] `native_drag::install(hwnd)` takes only `hwnd`, no raw pointer
- [ ] `render()` takes only `&mut self, window: &Window`, no `size_override`
- [ ] `WM_NCCALCSIZE` handler is deleted
- [ ] `WM_WINDOWPOSCHANGING` sets `SWP_NOCOPYBITS` (does NOT early-return)
- [ ] `WM_GETMINMAXINFO` returns `LRESULT(0)` after zeroing ptMinTrackSize
- [ ] `WM_ERASEBKGND` returns `LRESULT(1)` 
- [ ] `Resized` event calls `render()` immediately after `resize()`
- [ ] `pixels` buffer in render uses `&self.pixels[..needed]` slice
- [ ] `is_dragging()` early-return is deleted from `render()`
