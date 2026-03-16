# Daily Motivation - Pure Rust GUI

A modern desktop application built with Rust, featuring a custom title bar, smooth animations, and motivational quotes management.

## Features

💪 **Custom Title Bar** - Minimal 3px transparent title bar with custom controls  
🎨 **Theme Customization** - Multiple themes and gradient backgrounds  
📝 **Quote Management** - Add, edit, and organize motivational quotes  
⏱ **Auto Rotation** - Configurable quote rotation intervals  
🔍 **Zoom Controls** - Adjustable text sizing  
🎭 **Animations** - Bounce, shake, dance, rotate, dissolve, and fly effects  
🌟 **3D Background** - Optional quantum logo background  
📤 **Export/Import** - JSON-based quote management  

## Technical Highlights

- **Pure Rust** implementation using `winit + softbuffer + egui`
- **Custom Window Handling** - Advanced Windows API integration for smooth resize
- **Zero-size Window Support** - Can resize to 0x0 pixels from all directions
- **Smooth Resize** - No shaking or bumping during window resize (v3 fixes applied)
- **Transparent Title Bar** - 95% size reduction with full transparency
- **Bengali Text Support** - Cosmic-text integration for complex scripts
- **Performance Optimized** - Grow-only pixel buffers and efficient rendering

## Architecture

### Core Components
- **Frontend** (`src/main.rs`) - Main GUI application
- **Backend** (`backend/`) - REST API server with PostgreSQL
- **Background** (`background/`) - 3D quantum logo renderer
- **Crates** (`crates/`) - Modular components (auth, gateway, storage, sync-engine)

### Window Management
- **Native Drag Module** - Custom Windows message handling
- **SWP_NOCOPYBITS** - Eliminates TV-like bumps during resize
- **WM_GETMINMAXINFO** - Enables zero-size window capability
- **Immediate Rendering** - No blank frames during resize

## Build & Run

```bash
# Build release version
cargo build --release

# Run the application
cargo run --release

# Run backend server
cd backend && cargo run --release
```

## Configuration

- **Quotes**: Stored in JSON format with auto-save
- **Themes**: Customizable gradients and solid colors
- **Animations**: 6 different animation types
- **Window**: Supports zero-size to full-screen

## System Requirements

- **Windows 10/11** (primary platform)
- **Rust 1.70+**
- **PostgreSQL** (for backend)

## Recent Improvements

- ✅ **V3 Resize Fixes** - Eliminated window shaking during resize
- ✅ **Zero-size Support** - Window can be resized to 0x0 pixels
- ✅ **Transparent Title Bar** - 95% size reduction with transparency
- ✅ **Smooth Performance** - Optimized rendering pipeline
- ✅ **Bengali Support** - Complex script rendering

## License

This project is open source. Feel free to contribute!

---

Built with ❤️ in Rust