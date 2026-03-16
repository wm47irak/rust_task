# Fix: Smooth Resize for Frameless Window (Hide Native Title Bar, Keep DWM Smoothness)

## The Root Problem

With `with_decorations(true)` → smooth resize (DWM handles compositing)
With `with_decorations(false)` → shaky resize (DWM compositing disabled)

The native title bar provides DWM glass compositing which makes resize smooth.
We cannot simply remove it — we must HIDE it while keeping DWM active.

## The Solution: Keep decorations=true, Use WM_NCCALCSIZE to Hide Title Bar

This is exactly how Chrome, VS Code, and Discord implement frameless windows.
The title bar is not removed — it is extended into the client area so our pixels
cover it completely. DWM's smooth compositing remains fully active.

---

## Step 1 — Change window creation back to with_decorations(true)

Find the window creation code and change:
```rust
// CHANGE FROM:
.with_decorations(false)

// CHANGE TO:
.with_decorations(true)
```

Also change transparent to false (softbuffer works better without layered window):
```rust
// CHANGE FROM:
.with_transparent(true)

// CHANGE TO:
.with_transparent(false)
```

---

## Step 2 — Add WM_NCCALCSIZE handler to native_drag module

Inside `wnd_proc`, add this handler BEFORE the WM_NCHITTEST block.
This is the key: we tell Windows the client area covers the ENTIRE window
including where the title bar would be. The title bar pixels are replaced by
our egui pixels, but DWM's resize compositing stays active.

```rust
const WM_NCCALCSIZE: u32 = 0x0083;

// ── Extend client area to cover entire window (hides native title bar) ──
// Returning 0 when wparam=TRUE tells Windows: "client area = full window rect"
// This makes our egui content cover the title bar area completely.
// CRITICAL: This keeps DWM compositing active (unlike with_decorations(false))
// which is why resize stays smooth — DWM still owns the compositing step.
if msg == WM_NCCALCSIZE && wparam.0 != 0 {
    // When wparam=TRUE, lparam points to NCCALCSIZE_PARAMS.
    // Returning 0 means "keep the proposed client rect as-is" which is the full window.
    // This effectively hides the non-client area (title bar, borders) without
    // disabling DWM composition.
    return LRESULT(0);
}
```

Place this block AFTER the `WM_ERASEBKGND` handler and BEFORE `WM_WINDOWPOSCHANGING`.

---

## Step 3 — Remove WS_THICKFRAME / WS_CAPTION manipulation

Find the block in `resumed()` that does:
```rust
unsafe {
    let mut style = GetWindowLongW(hwnd, GWL_STYLE) as u32;
    style |= WS_THICKFRAME.0;
    style &= !WS_CAPTION.0;
    SetWindowLongW(hwnd, GWL_STYLE, style as i32);
}
```

DELETE this entire unsafe block. When `with_decorations(true)` + `WM_NCCALCSIZE`
returning 0, Windows already provides `WS_THICKFRAME` and `WS_CAPTION` as part
of the normal decorated window. Manually stripping `WS_CAPTION` breaks DWM.
The `WM_NCCALCSIZE` handler hides the visual title bar without touching styles.

Also remove these now-unused imports if they cause compile errors:
```rust
// Remove if no longer used:
// use windows::Win32::UI::WindowsAndMessaging::{..., WS_THICKFRAME, WS_CAPTION};
```

---

## Step 4 — Remove DwmExtendFrameIntoClientArea call in window setup

Find and DELETE the DwmExtendFrameIntoClientArea call that was added for
transparency. We no longer need it since we use WM_NCCALCSIZE instead.
The DWM frame is already extended by the WM_NCCALCSIZE=0 technique.

---

## Step 5 — Adjust WM_NCHITTEST for the hidden title bar area

With `WM_NCCALCSIZE` returning 0, Windows considers the ENTIRE window to be
client area. The WM_NCHITTEST handler in native_drag already handles this
correctly — it checks `if default.0 == HTCLIENT` before applying custom logic.

However, we need to ensure the resize border detection accounts for the fact
that there is no longer a non-client top border. Update the border detection:

```rust
// In the WM_NCHITTEST handler, the border check is already correct.
// Verify RESIZE_BORDER_PX is set to at least 6 (logical pixels).
// The top resize border is now handled by our custom HTTOP return.
pub static RESIZE_BORDER_PX: AtomicI32 = AtomicI32::new(8); // Use 8 instead of 6
```

---

## Step 6 — Verify the final wnd_proc message order

The messages must be handled in this exact order:

```
1. WM_ERASEBKGND       → return LRESULT(1)
2. WM_NCCALCSIZE       → return LRESULT(0) when wparam != 0
3. WM_WINDOWPOSCHANGING → set SWP_NOCOPYBITS, fall through
4. WM_GETMINMAXINFO    → zero ptMinTrackSize, return LRESULT(0)
5. WM_ENTERSIZEMOVE    → set IS_DRAGGING=true
6. WM_EXITSIZEMOVE     → set IS_DRAGGING=false, InvalidateRect
7. WM_NCHITTEST        → custom resize borders + HTCAPTION drag zone
8. Chain to PREV_WNDPROC / DefWindowProcW
```

---

## Why This Works

| Approach | DWM Active | Smooth Resize | Custom Title Bar |
|---|---|---|---|
| with_decorations(true) normal | YES | YES | NO (native bar visible) |
| with_decorations(false) | NO | NO (shaky) | YES |
| with_decorations(true) + WM_NCCALCSIZE=0 | YES | YES | YES ✓ |

The `WM_NCCALCSIZE` returning 0 tells Windows the client area = full window.
Our egui pixels paint over where the title bar would be.
DWM still composites the window for resize/move operations → smooth.

This is the exact technique used by:
- Google Chrome (chromium/ui/views/win/hwnd_message_handler.cc)
- Visual Studio Code (src/vs/platform/windows/electron-main/windowImpl.ts)  
- Discord, Spotify, and every other modern Electron/custom-frame app on Windows

---

## Checklist After Applying

- [ ] `with_decorations(true)` in window creation
- [ ] `with_transparent(false)` in window creation  
- [ ] `WM_NCCALCSIZE` handler added to wnd_proc (returns LRESULT(0) when wparam≠0)
- [ ] WS_THICKFRAME/WS_CAPTION manipulation block DELETED from resumed()
- [ ] `RESIZE_BORDER_PX` set to 8
- [ ] Compile and test: resize should be smooth with no shaking
- [ ] Verify custom title bar (egui TopBottomPanel) still renders at top of window
- [ ] Verify resize from all 8 directions works
- [ ] Verify title-bar drag (HTCAPTION) still works
