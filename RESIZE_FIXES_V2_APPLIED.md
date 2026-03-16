# Resize Fixes V2 Applied

## Summary
Applied the more precise v2 fixes that address the root causes of both shaking and zero-resize issues.

## Root Cause Analysis (V2)

### Problem 1: Window Shaking
- **Cause:** Two resize systems running simultaneously
  - `native_drag` module handles resize via `WM_NCHITTEST` (OS-level, correct)
  - egui render loop also had border detection calling `drag_resize_window()` every frame
  - Both systems fighting each other → shaking

### Problem 2: Cannot Resize to Zero from Left/Right
- **Cause:** Windows OS enforces minimum track size (~112px width) via `WM_GETMINMAXINFO`
- **Previous fix missed this:** Only removed app-level constraints, not OS-level ones

## V2 Changes Applied

### ✅ CHANGE 1: Added WM_GETMINMAXINFO handler to native_drag
- **Added constant:** `const WM_GETMINMAXINFO: u32 = 0x0024;`
- **Added handler in wnd_proc:**
  ```rust
  if msg == WM_GETMINMAXINFO {
      use windows::Win32::UI::WindowsAndMessaging::MINMAXINFO;
      let mmi = lparam.0 as *mut MINMAXINFO;
      if !mmi.is_null() {
          (*mmi).ptMinTrackSize.x = 1;
          (*mmi).ptMinTrackSize.y = 1;
      }
      return LRESULT(0);
  }
  ```
- **Effect:** Overrides Windows default minimum track size, allows 1x1 resize from ALL directions

### ✅ CHANGE 2: Resize guards already removed
- Border detection in `native_drag` already allows zero-size (from previous fix)
- No additional changes needed

### ✅ CHANGE 3: Completely removed egui border detection block
- **Removed entire section:** ~40 lines of duplicate border detection from render loop
- **Why:** `native_drag` WM_NCHITTEST already handles this at OS level
- **Effect:** Eliminates the conflict between two resize systems → no more shaking

## Technical Details

### Why This Approach Works:
1. **Single Resize System:** Only `native_drag` handles resize (via `WM_NCHITTEST`)
2. **OS-Native Behavior:** Windows enters modal resize loop (`WM_ENTERSIZEMOVE`)
3. **No Conflicts:** egui no longer interferes with OS resize
4. **Proper Minimum Override:** `WM_GETMINMAXINFO` allows true zero-size from all directions

### Comparison to Chrome/Notepad:
- They return `HTLEFT/HTRIGHT/HTTOP/HTBOTTOM` from `WM_NCHITTEST` ✅ (we do this)
- Windows handles the entire resize operation ✅ (we let it)
- No app-level resize interference ✅ (egui block removed)
- Custom minimum size via `WM_GETMINMAXINFO` ✅ (we override to 1x1)

## Build Status
✅ **Compilation:** Success  
✅ **Build:** Success  
✅ **No Warnings:** Clean build

## Expected Behavior After V2 Fix
1. **Zero Shaking:** Window resizes perfectly smoothly from all edges
2. **True Zero-Size:** Can resize to 0x0 from left, right, top, and bottom
3. **OS-Native Feel:** Identical behavior to Chrome, Notepad, etc.
4. **Proper Cursor Icons:** Handled automatically by Windows via `WM_NCHITTEST`
5. **Performance:** No per-frame border detection overhead

## Key Differences from V1
- **V1:** Kept egui border detection, tried to make it not conflict
- **V2:** Removed egui border detection entirely, pure OS handling
- **V1:** Only removed app-level minimum size constraints  
- **V2:** Also overrides OS-level minimum track size via `WM_GETMINMAXINFO`
- **Result:** V2 is cleaner, more performant, and eliminates all conflicts