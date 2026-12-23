use super::*;
use std::sync::atomic::{AtomicU8, Ordering};

/// 0 = macOS (Right), 1 = macOS (Left), 2 = Windows (Right)
static WINDOW_STYLE: AtomicU8 = AtomicU8::new(0);

pub fn set_window_style(style: u8) {
    WINDOW_STYLE.store(style.min(2), Ordering::Relaxed);
}

pub fn window_style() -> u8 {
    WINDOW_STYLE.load(Ordering::Relaxed)
}

#[cfg(windows)]
use rust_glass::winit::raw_window_handle::{HasWindowHandle, RawWindowHandle};
#[cfg(windows)]
use windows::Win32::{
    Foundation::{HWND, LPARAM, LRESULT, RECT, WPARAM},
    UI::{
        HiDpi::GetDpiForWindow,
        Shell::{DefSubclassProc, RemoveWindowSubclass, SetWindowSubclass},
        WindowsAndMessaging::*,
    },
};

#[cfg(windows)]
#[link(name = "dwmapi")]
extern "system" {
    fn DwmSetWindowAttribute(
        hwnd: isize,
        attr: u32,
        value: *const core::ffi::c_void,
        size: u32,
    ) -> i32;
}

// Native non-client hit tests run before press/move events can be batched
// by the frame limiter. No Rust pointers are retained by the window.
#[cfg(windows)]
pub fn native_frame(w: &Window, enabled: bool) {
    if let Ok(handle) = w.window_handle() {
        if let RawWindowHandle::Win32(raw) = handle.as_raw() {
            let hwnd = HWND(raw.hwnd.get() as _);
            unsafe {
                if enabled {
                    let _ = SetWindowSubclass(hwnd, Some(test_frame), 1, 0);
                    // Windows 11 DWM rounds the borderless window corners.
                    let corner: i32 = 2; // DWMWCP_ROUND
                    let _ = DwmSetWindowAttribute(
                        hwnd.0 as isize,
                        33, // DWMWA_WINDOW_CORNER_PREFERENCE
                        (&corner as *const i32).cast(),
                        std::mem::size_of::<i32>() as u32,
                    );
                } else {
                    let _ = RemoveWindowSubclass(hwnd, Some(test_frame), 1);
                }
            }
        }
    }
}

#[cfg(not(windows))]
pub fn native_frame(_w: &Window, _enabled: bool) {}

#[cfg(windows)]
unsafe extern "system" fn test_frame(
    hwnd: HWND,
    msg: u32,
    wp: WPARAM,
    lp: LPARAM,
    id: usize,
    _: usize,
) -> LRESULT {
    if msg == WM_NCDESTROY {
        let _ = RemoveWindowSubclass(hwnd, Some(test_frame), id);
    }
    if msg == WM_NCHITTEST {
        let mut r = RECT::default();
        if GetWindowRect(hwnd, &mut r).is_ok() {
            let scale = GetDpiForWindow(hwnd).max(96) as f32 / 96.;
            let x = (lp.0 as i16 as i32 - r.left) as f32 / scale;
            let y = ((lp.0 >> 16) as i16 as i32 - r.top) as f32 / scale;
            let w = (r.right - r.left) as f32 / scale;
            let h = (r.bottom - r.top) as f32 / scale;
            if !IsZoomed(hwnd).as_bool() {
                let edge = match (x < 7., x > w - 7., y < 7., y > h - 7.) {
                    (true, _, true, _) => Some(HTTOPLEFT),
                    (true, _, _, true) => Some(HTBOTTOMLEFT),
                    (_, true, true, _) => Some(HTTOPRIGHT),
                    (_, true, _, true) => Some(HTBOTTOMRIGHT),
                    (true, _, _, _) => Some(HTLEFT),
                    (_, true, _, _) => Some(HTRIGHT),
                    (_, _, true, _) => Some(HTTOP),
                    (_, _, _, true) => Some(HTBOTTOM),
                    _ => None,
                };
                if let Some(code) = edge {
                    return LRESULT(code as isize);
                }
            }
            if y < 36. {
                let caption = match window_style() {
                    1 => x > 105.,      // macOS Left traffic lights
                    2 => x < w - 144.,  // Windows Right 3x46px caption buttons
                    _ => x < w - 105.,  // macOS Right traffic lights
                };
                if caption {
                    return LRESULT(HTCAPTION as isize);
                }
            }
        }
    }
    DefSubclassProc(hwnd, msg, wp, lp)
}

#[cfg(windows)]
pub fn controls(ctx: &mut Context, w: &Window) {
    if w.fullscreen().is_some() {
        return;
    }
    let style = theme::live();
    let mode = style.window_style;
    let a = ctx.screen;
    let id = Id::new("chrome");
    let layer = ctx.layer(id, Order::Bar);
    let top = sub(a, 6., 6., a.width() - 12., 30.);
    let mut ui = Ui::new(ctx, layer, id, top);
    if style.show_titlebar_name {
        let title_x = if mode == 1 { 112. } else { 24. };
        text(
            &mut ui,
            rect(title_x, 7., 100., 26.),
            "Spotirs",
            13.,
            Weight::Bold,
            theme::text_primary(),
        );
    }
    match mode {
        // Windows 11 native-style rectangular caption controls on the right
        2 => {
            let btns = [
                (0u8, "Minimize window", Icon::Minus, false),
                (1u8, "Maximize window", Icon::Expand, false),
                (2u8, "Close window", Icon::Close, true),
            ];
            let bw = 46.;
            let bh = 30.;
            let start_x = a.right() - bw * 3. - 4.;
            for (idx, (act, key, ic, is_close)) in btns.into_iter().enumerate() {
                let b = rect(start_x + idx as f32 * bw, 4., bw, bh);
                let label = i18n::tr(key);
                let (r, t) = hit(&mut ui, ("win-ctl", act), b, label);
                let d = press(&mut ui, &r);
                let mut p = ui.painter();
                let fill = if is_close {
                    Color::hex(0xe81123).fade(t * 0.92 + d * 0.08)
                } else if style.light {
                    Color::black(t * 0.09 + d * 0.06)
                } else {
                    Color::white(t * 0.11 + d * 0.06)
                };
                if t > 0.01 || d > 0.01 {
                    p.fill(b, 6., fill);
                }
                let glyph_col = if is_close && t > 0.35 {
                    Color::hex(0xffffff)
                } else {
                    theme::text_primary().fade(0.84 + 0.16 * t)
                };
                p.icon(b.center(), 13., ic, glyph_col);
                if r.clicked() {
                    match act {
                        0 => w.set_minimized(true),
                        1 => w.set_maximized(!w.is_maximized()),
                        _ => ui
                            .ctx
                            .host_commands
                            .push(rust_glass::context::HostCommand::Close),
                    }
                }
            }
        }
        // macOS traffic lights (Left = Red/Yellow/Green; Right = Yellow/Green/Red)
        _ => {
            let mac_left = mode == 1;
            let specs = if mac_left {
                [
                    (2u8, 0xff5f57, "Close window", Icon::Close),
                    (0u8, 0xfebc2e, "Minimize window", Icon::Minus),
                    (1u8, 0x28c840, "Maximize window", Icon::Expand),
                ]
            } else {
                [
                    (0u8, 0xffc457, "Minimize window", Icon::Minus),
                    (1u8, 0x58dc8e, "Maximize window", Icon::Expand),
                    (2u8, 0xff6968, "Close window", Icon::Close),
                ]
            };
            let start_x = if mac_left { 14. } else { a.right() - 100. };
            for (n, (act, col, key, ic)) in specs.into_iter().enumerate() {
                let b = rect(start_x + n as f32 * 29., 7., 26., 26.);
                let label = i18n::tr(key);
                let (r, t) = hit(&mut ui, ("mac-ctl", act), b, label);
                let d = press(&mut ui, &r);
                let mut p = ui.painter();
                p.fill(b.shrink(6.5 - 2. * t + d), Corner::Capsule, Color::hex(col));
                if t > 0.02 {
                    p.icon(b.center(), 12., ic, INK.fade(t))
                }
                if r.clicked() {
                    match act {
                        0 => w.set_minimized(true),
                        1 => w.set_maximized(!w.is_maximized()),
                        _ => ui
                            .ctx
                            .host_commands
                            .push(rust_glass::context::HostCommand::Close),
                    }
                }
            }
        }
    }
}

#[cfg(not(windows))]
pub fn controls(_ctx: &mut Context, _w: &Window) {}

/// Window and tray icon decoded from the bundled Spotirs mark.
pub fn app_icon() -> rust_glass::WindowIcon {
    let img = image::load_from_memory_with_format(
        include_bytes!("../../../assets/spotirs_logo.png"),
        image::ImageFormat::Png,
    )
    .expect("bundled assets/spotirs_logo.png")
    .resize(64, 64, image::imageops::FilterType::Lanczos3)
    .into_rgba8();
    rust_glass::WindowIcon {
        width: img.width(),
        height: img.height(),
        rgba: img.into_raw(),
    }
}
