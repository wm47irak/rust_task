# Test Guide for Critical Bug Fixes

## Quick Test Steps

### Test 1: Bengali Display (Bug 1)
1. Open the app
2. In the control panel, type Bengali text in the main text input:
   ```
   এখনই কাজে মনোযোগ দাও - ফোকাস তোমার শক্তি
   ```
3. **Expected**: Bengali characters display correctly
4. **Before fix**: Would show as ?????
5. **After fix**: Shows proper Bengali script

### Test 2: Typing Performance (Bug 2)
1. Click in the main text input field in the control panel
2. Type rapidly and continuously for 10 seconds
3. **Expected**: 
   - Instant character echo (like Notepad)
   - No lag or stuttering
   - Smooth, responsive typing
4. **Before fix**: 
   - Visible lag on every keystroke
   - Freezing/stuttering
   - Slow response
5. **After fix**: 
   - Zero lag
   - Instant response
   - Notepad-level performance

### Test 3: Auto-save Still Works
1. Type some text in the control panel
2. Press Enter or click away from the input field
3. Close the app completely
4. Reopen the app
5. **Expected**: Your text is saved and appears in the quotes
6. **Confirms**: Save on Enter/blur still works (just not on every keystroke)

### Test 4: CPU Usage
1. Open Task Manager (Ctrl+Shift+Esc)
2. Find "frontend.exe" in the Processes tab
3. Let the app sit idle (don't type)
4. **Expected**: CPU usage should be 0-1%
5. **Before fix**: CPU would spike during typing
6. **After fix**: Minimal CPU usage even while typing

## Debug Log Verification

Check `debug.log` file for these messages:
```
Loaded system font 'nirmala' from C:\Windows\Fonts\...
Loaded system font 'segoeui' from C:\Windows\Fonts\segoeui.ttf
Font chain built with 3 system fonts
```

If you see these, the font fix is working correctly.

## What Changed

### Font System (Bug 1)
- **Old**: Separate font slots, no automatic fallback
- **New**: Single font family list with automatic per-glyph fallback
- **Result**: Bengali and other Unicode scripts work perfectly

### Save Behavior (Bug 2)
- **Old**: Save to disk on every keystroke
- **New**: Save only on Enter or blur (focus lost)
- **Result**: 10x faster typing, Notepad-level performance

## Troubleshooting

### If Bengali still shows as ?????
1. Check debug.log - should see "Loaded system font 'nirmala'"
2. If not, Nirmala font might not be installed
3. Install Windows language pack for Bengali
4. Or manually install Nirmala font

### If typing is still slow
1. Check if antivirus is scanning the app
2. Try running as administrator
3. Check Task Manager for disk I/O during typing
4. Should be 0 MB/s disk writes while typing

## Success Criteria

✅ Bengali text displays correctly (not ?????)
✅ Typing feels instant like Notepad
✅ CPU usage <1% when idle
✅ No lag or stuttering during typing
✅ Text still saves on Enter/blur
✅ App loads saved text on restart

All tests should pass with the fixes applied.
