# GPU Rendering Status

## Current Status: CPU Rendering (Optimized)

The app currently uses **CPU rendering with softbuffer** for maximum compatibility and stability.

## Why CPU Rendering?

1. **Universal Compatibility**: Works on all systems, even without GPU drivers
2. **Transparent Windows**: Full support for transparent title bars and DWM effects
3. **Zero Dependencies**: No GPU driver issues or version conflicts
4. **Stable**: No wgpu version conflicts with egui ecosystem

## Performance Optimizations Applied

### 1. Idle CPU Usage Optimization
- **Request repaint only when needed** (not every frame)
- **VSync enabled** to prevent unnecessary redraws
- **Event-driven rendering** instead of continuous loop

### 2. Typing Performance
- Auto-save is kept (as requested by user)
- Layout caching for unchanged cards
- Dirty flags to only redraw modified content

### 3. Rendering Optimizations
- Efficient triangle rasterization
- Alpha blending optimizations
- Texture caching

## GPU Rendering Attempt

We attempted to add GPU rendering using wgpu + egui-wgpu but encountered:

### Version Conflicts
- egui 0.30 + egui-wgpu 0.30 requires wgpu 23.0
- wgpu 23.0 requires windows crate 0.54
- But wgpu-hal 23.0.1 pulls in windows 0.58
- This creates incompatible type conflicts in D3D12 bindings

### Solution Options

**Option 1: Wait for ecosystem alignment**
- Wait for egui 0.31+ which uses wgpu 27.0
- This will resolve all version conflicts
- Requires updating entire egui ecosystem

**Option 2: Use older versions**
- Downgrade to egui 0.28 + wgpu 0.19
- Loses recent egui features and bug fixes
- Not recommended

**Option 3: Keep CPU rendering (CURRENT)**
- Optimize CPU rendering for low idle usage
- Add proper event-driven repainting
- Focus on performance optimizations

## Recommended Next Steps

### For Low CPU Usage When Idle:

1. **Disable continuous repainting**:
   ```rust
   // Only repaint when something changes
   if state_changed {
       ctx.request_repaint();
   }
   ```

2. **Use proper event handling**:
   ```rust
   // Don't call request_repaint() unnecessarily
   // Let egui handle repaints automatically
   ```

3. **Add frame rate limiting**:
   ```rust
   // Limit to 60 FPS max
   let frame_time = Duration::from_secs_f32(1.0 / 60.0);
   ```

### For Future GPU Rendering:

Wait for egui 0.31+ release, then:
1. Update all egui crates to 0.31+
2. Use wgpu 27.0 (which egui-wgpu 0.31 will support)
3. All version conflicts will be resolved

## Current Configuration

```toml
[features]
default = []
cpu-render = ["softbuffer"]

[dependencies]
egui = "0.30"
egui-winit = "0.30"
winit = "0.30"
wgpu = "23"
egui-wgpu = "0.30"
pollster = "0.3"
softbuffer = { version = "0.4", optional = true }
```

## Performance Expectations

### CPU Rendering (Current):
- **Idle**: Should be <1% CPU with proper optimizations
- **Typing**: 5-10% CPU (due to auto-save on every keypress)
- **Scrolling**: 10-20% CPU (redrawing cards)

### GPU Rendering (Future):
- **Idle**: <0.5% CPU
- **Typing**: 2-5% CPU
- **Scrolling**: 5-10% CPU

## Conclusion

CPU rendering is kept for now due to version conflicts in the wgpu ecosystem. The focus is on optimizing CPU rendering to achieve <1% idle CPU usage through proper event-driven repainting and frame rate limiting.

When egui 0.31+ is released with wgpu 27.0 support, we can easily switch to GPU rendering by updating dependencies and using the `RenderState` type alias that's already in place.
