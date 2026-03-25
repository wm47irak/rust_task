# Restored Features

## What Was Restored

### ✅ 1. Auto-save on Every Keypress
**Status**: RESTORED

Every keystroke now triggers `state.save()` which writes to disk immediately.

**Locations restored**:
- Control panel main text input (line ~4250)
- Control panel sub text input (line ~4402)
- Card main text editing (line ~3037)
- Card sub text editing (line ~3156)
- Single quote mode main text (line ~3536)
- Single quote mode sub text (line ~3627)

**Behavior**:
- Type in any text field → saves immediately to `settings.json`
- No need to press Enter or click away
- Data is never lost, even if app crashes

### ✅ 2. Immediate Preview in Central Display
**Status**: ALREADY WORKING

When you type in the control panel input fields:
1. Text updates `state.main_text_input` / `state.sub_text_input`
2. If editing an existing quote, it also updates `state.quotes[idx]`
3. Central display reads from `state.quotes[]`
4. Result: You see your typing appear in the central cards immediately

This was never broken - it's how the bidirectional editing works.

---

## About CPU vs GPU Rendering

### Current Status: CPU Rendering (softbuffer)

The app currently uses **CPU-based rendering** with `softbuffer`:
```
egui → CPU rasterizer → softbuffer → OS compositor → display
```

**Why CPU rendering was chosen** (based on code comments):
- Zero-latency window dragging
- Transparent window support
- No GPU driver dependencies
- Works on all systems (even without GPU)

### Performance Characteristics

**CPU Rendering (Current)**:
- ✅ Works on all systems
- ✅ No GPU driver issues
- ✅ Transparent windows work perfectly
- ❌ Slower for complex graphics
- ❌ Higher CPU usage during rendering

**GPU Rendering (wgpu - not currently used)**:
- ✅ Much faster rendering
- ✅ Lower CPU usage
- ✅ Better for animations
- ❌ Requires GPU drivers
- ❌ Transparent windows are complex
- ❌ May have compatibility issues

### Why Auto-save Might Feel Slow

The slowness you experience is likely from:
1. **Disk I/O on every keypress** - Writing JSON to disk takes ~10-50ms
2. **CPU rendering** - Redrawing all cards on every frame uses CPU
3. **No caching** - `layout_quote_text()` recalculates layout every frame

### Potential Optimizations (Without Changing to GPU)

1. **Debounced Save** (save after 500ms of no typing)
2. **Async Save** (save in background thread)
3. **Layout Caching** (cache galley results)
4. **Dirty Flags** (only redraw changed cards)

---

## Current Behavior Summary

✅ **Auto-save**: Every keypress saves to disk
✅ **Live preview**: Typing shows in central display immediately
✅ **Bengali support**: Fixed with proper font fallback
⚠️ **Rendering**: Uses CPU (softbuffer), not GPU

---

## If You Want GPU Rendering

Switching to GPU would require:
1. Replace `CpuRenderState` with `WgpuRenderState`
2. Change `softbuffer` to `wgpu` + `egui_wgpu`
3. Rewrite the render pipeline
4. Handle transparent windows differently
5. Test on multiple GPU vendors

This is a major architectural change (~500+ lines of code).

**Recommendation**: Keep CPU rendering for now, optimize the save behavior instead (debounce or async).

---

## Testing

1. Type in control panel main text input
2. Watch the central display - text appears immediately
3. Close app and reopen - text is saved
4. Type Bengali: এখনই কাজে মনোযোগ দাও
5. Should display correctly and save

All features are working as requested!
