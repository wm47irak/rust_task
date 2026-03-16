// =============================================================================
// PATCH FILE — Apply these replacements to fix bumpy window resize
// =============================================================================
// Three sections:
//   A) native_drag module  (full replacement)
//   B) AppRunner::window_event  Resized arm  (replacement)
//   C) AppRunner::render  signature + opening  (replacement)
//   D) cpu_render resize + render  (replacement)
// =============================================================================

// ─────────────────────────────────────────────────────────────────────────────
// A) REPLACE the entire native_drag module with this clean version
// ─────────────────────────────────────────────────────────────────────────────

#[cfg(windows)]
mod native_drag {
    use std::sync::atomic::{AtomicBool, AtomicI32, AtomicIsize, Ordering};
    use windows::Win32::Foundation::{HWND, LPARAM, LRESULT, POINT, RECT, WPARAM};
    use windows::Win32::UI::HiDpi::GetDpiForWindow;
    use windows::Win32::Graphics::Gdi::ScreenToClient;
    use windows::Win32::UI::WindowsAndMessaging::{
        CallWindowProcW, DefWindowProcW, GetClientRect,
        SetWindowLongPtrW, GWLP_WNDPROC,
    };

    // Message constants
    const WM_ERASEBKGND:       u32 = 0x0014;
    const WM_NCHITTEST:        u32 = 0x0084;
    const WM_WINDOWPOSCHANGING:u32 = 0x0046;
    const WM_GETMINMAXINFO:    u32 = 0x0024;
    const WM_ENTERSIZEMOVE:    u32 = 0x0231;
    const WM_EXITSIZEMOVE:     u32 = 0x0232;

    // WINDOWPOS flags
    const SWP_NOCOPYBITS: u32 = 0x0100;

    // Hit-test results
    const HTCLIENT:      isize = 1;
    const HTCAPTION:     isize = 2;
    const HTLEFT:        isize = 10;
    const HTRIGHT:       isize = 11;
    const HTTOP:         isize = 12;
    const HTTOPLEFT:     isize = 13;
    const HTTOPRIGHT:    isize = 14;
    const HTBOTTOM:      isize = 15;
    const HTBOTTOMLEFT:  isize = 16;
    const HTBOTTOMRIGHT: isize = 17;

    // WINDOWPOS matches the Win32 struct layout
    #[repr(C)]
    struct WINDOWPOS {
        hwnd:             HWND,
        hwnd_insert_after:HWND,
        x: i32, y: i32, cx: i32, cy: i32,
        flags: u32,
    }

    // MINMAXINFO — we only need ptMinTrackSize (offset 6, 7 in i32 pairs)
    // Layout: ptReserved(2), ptMaxSize(2), ptMaxPosition(2), ptMinTrackSize(2), ptMaxTrackSize(2)
    #[repr(C)]
    struct MINMAXINFO {
        pt_reserved:      [i32; 2],
        pt_max_size:      [i32; 2],
        pt_max_position:  [i32; 2],
        pt_min_track_size:[i32; 2],  // ← zero these for resize-to-zero
        pt_max_track_size:[i32; 2],
    }

    // Configurable metrics (logical pixels, set once after install)
    pub static RESIZE_BORDER_PX: AtomicI32 = AtomicI32::new(6);
    pub static TITLE_BAR_H_PX:   AtomicI32 = AtomicI32::new(28);
    pub static DRAG_START_X_PX:  AtomicI32 = AtomicI32::new(0);
    pub static DRAG_WIDTH_PX:    AtomicI32 = AtomicI32::new(0);
    // Fallback constants when dynamic area is not yet set
    pub static LEFT_DEAD_PX:     AtomicI32 = AtomicI32::new(5);
    pub static RIGHT_BUTTONS_PX: AtomicI32 = AtomicI32::new(440);

    // True while the OS modal move/size loop is active
    static IS_DRAGGING: AtomicBool  = AtomicBool::new(false);
    static PREV_WNDPROC: AtomicIsize = AtomicIsize::new(0);

    pub fn is_dragging() -> bool { IS_DRAGGING.load(Ordering::Relaxed) }

    unsafe extern "system" fn wnd_proc(
        hwnd: HWND, msg: u32, wparam: WPARAM, lparam: LPARAM,
    ) -> LRESULT {

        // ── 1. Suppress WM_ERASEBKGND ───────────────────────────────────
        // We blit our own surface every frame — Windows must not repaint the
        // background behind us (that is the source of the white flash).
        if msg == WM_ERASEBKGND { return LRESULT(1); }

        // ── 2. Stop Windows from smearing old pixels during resize ───────
        // THE PRIMARY FIX FOR "TV BUMPS":
        // When the window changes size, Windows by default BitBlts the old
        // pixel content to the new size before WM_PAINT.  Since softbuffer
        // always redraws the full surface, that copy only produces the
        // smeared/stretched artifact you see.  SWP_NOCOPYBITS tells Windows
        // to skip the copy entirely and go straight to WM_PAINT.
        // NOTE: Do NOT return here — let DefWindowProc finish its work.
        if msg == WM_WINDOWPOSCHANGING {
            let wpos = &mut *(lparam.0 as *mut WINDOWPOS);
            wpos.flags |= SWP_NOCOPYBITS;
            // fall through to CallWindowProcW / DefWindowProcW below
        }

        // ── 3. Allow resize to zero ──────────────────────────────────────
        // Override Windows' minimum track size (normally ~100x100px).
        if msg == WM_GETMINMAXINFO {
            let mmi = &mut *(lparam.0 as *mut MINMAXINFO);
            mmi.pt_min_track_size[0] = 0;
            mmi.pt_min_track_size[1] = 0;
            return LRESULT(0);
        }

        // ── 4. Track OS modal move/size loop ─────────────────────────────
        if msg == WM_ENTERSIZEMOVE { IS_DRAGGING.store(true, Ordering::Relaxed); }
        if msg == WM_EXITSIZEMOVE  {
            IS_DRAGGING.store(false, Ordering::Relaxed);
            use windows::Win32::Graphics::Gdi::InvalidateRect;
            let _ = InvalidateRect(hwnd, None, false);
        }

        // ── 5. Custom resize borders + title-bar drag ────────────────────
        if msg == WM_NCHITTEST {
            let default = DefWindowProcW(hwnd, msg, wparam, lparam);
            if default.0 == HTCLIENT {
                let screen_x = (lparam.0 & 0xFFFF) as i16 as i32;
                let screen_y = ((lparam.0 >> 16) & 0xFFFF) as i16 as i32;
                let mut pt   = POINT { x: screen_x, y: screen_y };
                let _ = ScreenToClient(hwnd, &mut pt);

                let dpi   = GetDpiForWindow(hwnd);
                let scale = dpi as f32 / 96.0;

                let mut rect = RECT::default();
                let _ = GetClientRect(hwnd, &mut rect);
                let cw = rect.right  as f32;
                let ch = rect.bottom as f32;

                let border = RESIZE_BORDER_PX.load(Ordering::Relaxed) as f32 * scale;
                let lx = pt.x as f32;
                let ly = pt.y as f32;

                // When the window is very small both edges may both trigger.
                // Pick the closer one — this lets resize-to-1px work from
                // all four sides.
                let is_left   = lx < border && (!(lx > cw - border) || lx < cw / 2.0);
                let is_right  = lx > cw - border && (!(lx < border) || lx >= cw / 2.0);
                let is_top    = ly < border && (!(ly > ch - border)  || ly < ch / 2.0);
                let is_bottom = ly > ch - border && (!(ly < border)  || ly >= ch / 2.0);

                if is_top    && is_left  { return LRESULT(HTTOPLEFT);     }
                if is_top    && is_right { return LRESULT(HTTOPRIGHT);    }
                if is_bottom && is_left  { return LRESULT(HTBOTTOMLEFT);  }
                if is_bottom && is_right { return LRESULT(HTBOTTOMRIGHT); }
                if is_top                { return LRESULT(HTTOP);         }
                if is_bottom             { return LRESULT(HTBOTTOM);      }
                if is_left               { return LRESULT(HTLEFT);        }
                if is_right              { return LRESULT(HTRIGHT);       }

                // Title-bar drag zone
                let title_h    = TITLE_BAR_H_PX.load(Ordering::Relaxed) as f32 * scale;
                let dyn_w      = DRAG_WIDTH_PX.load(Ordering::Relaxed)   as f32;
                let (drag_start, drag_width) = if dyn_w > 0.0 {
                    (DRAG_START_X_PX.load(Ordering::Relaxed) as f32 * scale, dyn_w * scale)
                } else {
                    let ld = LEFT_DEAD_PX.load(Ordering::Relaxed)     as f32 * scale;
                    let rb = RIGHT_BUTTONS_PX.load(Ordering::Relaxed) as f32 * scale;
                    (ld, cw - rb - ld)
                };

                if ly >= 0.0 && ly < title_h
                    && lx >= drag_start && lx < drag_start + drag_width
                {
                    return LRESULT(HTCAPTION);
                }
            }
            return default;
        }

        // Chain to previous wndproc
        let prev = PREV_WNDPROC.load(Ordering::Relaxed);
        if prev != 0 {
            CallWindowProcW(Some(std::mem::transmute(prev as usize)), hwnd, msg, wparam, lparam)
        } else {
            DefWindowProcW(hwnd, msg, wparam, lparam)
        }
    }

    /// Install the subclass.  Call once, immediately after window creation.
    pub fn install(hwnd: HWND) {
        let new_proc = wnd_proc as *const () as usize as isize;
        let prev = unsafe { SetWindowLongPtrW(hwnd, GWLP_WNDPROC, new_proc) };
        PREV_WNDPROC.store(prev, Ordering::Relaxed);
        eprintln!("[native_drag] Smooth-resize subclass installed");
    }

    #[allow(dead_code)]
    pub fn uninstall(hwnd: HWND) {
        let prev = PREV_WNDPROC.load(Ordering::Relaxed);
        if prev != 0 {
            unsafe { SetWindowLongPtrW(hwnd, GWLP_WNDPROC, prev) };
        }
    }
}

#[cfg(not(windows))]
mod native_drag {
    pub fn install(_hwnd: ()) {}
    pub fn is_dragging() -> bool { false }
}


// ─────────────────────────────────────────────────────────────────────────────
// B) REPLACE the Resized arm in window_event
// ─────────────────────────────────────────────────────────────────────────────
//
// Find:
//   WindowEvent::Resized(size) => {
//       if let Some(render_state) = self.render_state.as_mut() {
//           render_state.resize(size.width, size.height);
//       }
//       window.request_redraw();   ← or whatever was here
//       ...
//   }
//
// Replace with:

/*
WindowEvent::Resized(size) => {
    if let Some(render_state) = self.render_state.as_mut() {
        render_state.resize(size.width, size.height);
    }
    // Render immediately at the new size.
    // This fills the softbuffer surface BEFORE Windows shows it,
    // so the user never sees a blank or stale frame during resize.
    // Combined with SWP_NOCOPYBITS this eliminates all "TV bumps".
    if let Some(window_arc) = self.window.clone() {
        self.render(window_arc.as_ref());
    }
    event_loop.set_control_flow(winit::event_loop::ControlFlow::Poll);
}
*/


// ─────────────────────────────────────────────────────────────────────────────
// C) REPLACE render() signature — remove size_override parameter
// ─────────────────────────────────────────────────────────────────────────────
//
// Change:
//   fn render(&mut self, window: &Window, size_override: Option<(u32, u32)>)
//
// To:
//   fn render(&mut self, window: &Window)
//
// Inside render(), delete the size_override block:
//
//   // DELETE:
//   // let (width, height) = if let Some((w, h)) = size_override {
//   //     render_state.resize(w, h);
//   //     (w, h)
//   // } else {
//   //     let size = window.inner_size();
//   //     (size.width, size.height)
//   // };
//
// Replace with simply:
//
//   let size     = window.inner_size();
//   let width    = size.width;
//   let height   = size.height;
//
// Also DELETE the early-return on is_dragging:
//   // DELETE:
//   // #[cfg(windows)]
//   // if native_drag::is_dragging() { return; }
//
// And update all call sites:
//   self.render(&window, None)   →   self.render(&window)
//   self.render(window, None)    →   self.render(window)


// ─────────────────────────────────────────────────────────────────────────────
// D) REPLACE cpu_render resize + render for correct slice usage
// ─────────────────────────────────────────────────────────────────────────────

mod cpu_render {
    // ... (keep all existing imports and struct definitions unchanged) ...

    impl CpuRenderState {
        // Replace resize():
        pub fn resize(&mut self, w: u32, h: u32) {
            let (w, h) = (w.max(1), h.max(1));
            if w == self.width && h == self.height { return; }
            self.width  = w;
            self.height = h;
            let _ = self.surface.resize(
                NonZeroU32::new(w).unwrap(),
                NonZeroU32::new(h).unwrap(),
            );
            // GROW ONLY — never shrink the allocation.
            // Shrinking causes reallocations every frame during resize (the
            // window alternates between slightly larger and smaller sizes).
            // A pixel buffer that only grows is cache-friendly and O(1) amortised.
            let needed = (w * h) as usize;
            if self.pixels.len() < needed {
                self.pixels.resize(needed, 0u32);
            }
        }

        pub fn render(
            &mut self,
            paint_jobs:     &[ClippedPrimitive],
            textures_delta: &TexturesDelta,
            scale:          f32,
            bg:             Color32,
        ) {
            for (id, delta) in &textures_delta.set { self.upload_texture(*id, delta); }

            // Fill background
            if bg.a() == 0 {
                // Transparent mode — fill with alpha=0 so DWM glass shows through
                self.pixels[..(self.width * self.height) as usize].fill(0x00000000);
            } else {
                let bg_px = xrgb(bg.r(), bg.g(), bg.b());
                self.pixels[..(self.width * self.height) as usize].fill(bg_px);
            }

            // Rasterise
            for prim in paint_jobs {
                if let Primitive::Mesh(mesh) = &prim.primitive {
                    let clip = prim.clip_rect;
                    let cx0 = (clip.min.x * scale).max(0.0)               as i32;
                    let cy0 = (clip.min.y * scale).max(0.0)               as i32;
                    let cx1 = (clip.max.x * scale).min(self.width  as f32) as i32;
                    let cy1 = (clip.max.y * scale).min(self.height as f32) as i32;
                    let tex = self.textures.get(&mesh.texture_id);
                    for tri in mesh.indices.chunks_exact(3) {
                        rasterise_triangle(
                            &mesh.vertices[tri[0] as usize],
                            &mesh.vertices[tri[1] as usize],
                            &mesh.vertices[tri[2] as usize],
                            scale, cx0, cy0, cx1, cy1, tex,
                            &mut self.pixels, self.width, self.height,
                        );
                    }
                }
            }

            // Present — slice to EXACTLY width*height even though the backing
            // Vec may be larger (grow-only buffer).
            if let Ok(mut buf) = self.surface.buffer_mut() {
                let needed = (self.width * self.height) as usize;
                buf.copy_from_slice(&self.pixels[..needed]);
                let _ = buf.present();
            }

            for id in &textures_delta.free { self.textures.remove(id); }
        }

        // ... keep upload_texture, rasterise_triangle etc. unchanged ...
    }

    // Helper — XRGB (alpha=FF, opaque)
    #[inline(always)]
    fn xrgb(r: u8, g: u8, b: u8) -> u32 {
        0xFF000000 | ((r as u32) << 16) | ((g as u32) << 8) | (b as u32)
    }
    // Helper — ARGB (with explicit alpha)
    #[inline(always)]
    fn argb(r: u8, g: u8, b: u8, a: u8) -> u32 {
        ((a as u32) << 24) | ((r as u32) << 16) | ((g as u32) << 8) | (b as u32)
    }
}
