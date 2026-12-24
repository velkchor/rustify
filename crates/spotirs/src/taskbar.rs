//! Windows taskbar thumbnail toolbar (`ITaskbarList3::ThumbBarAddButtons`)
//! providing Previous / Play-Pause / Next buttons on taskbar hover preview.

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ThumbCommand {
    Previous,
    Toggle,
    Next,
}

pub fn init(window: &rust_glass::winit::window::Window) {
    imp::init(window);
}

pub fn update(playing: bool) {
    imp::update(playing);
}

pub fn set_progress(position_ms: u64, duration_ms: u64, playing: bool, paused: bool) {
    imp::set_progress(position_ms, duration_ms, playing, paused);
}

pub fn next() -> Option<ThumbCommand> {
    imp::next()
}

pub fn shutdown() {
    imp::shutdown();
}

#[cfg(not(windows))]
mod imp {
    use super::ThumbCommand;

    pub fn init(_window: &rust_glass::winit::window::Window) {}
    pub fn update(_playing: bool) {}
    pub fn set_progress(_position_ms: u64, _duration_ms: u64, _playing: bool, _paused: bool) {}
    pub fn set_progress(position_ms: u64, duration_ms: u64, playing: bool, paused: bool) {
        let raw = HWND_RAW.load(Ordering::Relaxed);
        if raw == 0 {
            return;
        }
        let Some(tbl) = taskbar_list() else {
            return;
        };
        let w = hwnd(raw);
        unsafe {
            if duration_ms == 0 || (!playing && !paused) {
                let _ = tbl.SetProgressState(w, TBPF_NOPROGRESS);
            } else {
                let state = if paused { TBPF_PAUSED } else { TBPF_NORMAL };
                let _ = tbl.SetProgressState(w, state);
                let _ = tbl.SetProgressValue(w, position_ms.min(duration_ms), duration_ms);
            }
        }
    }

    pub fn next() -> Option<ThumbCommand> {
        None
    }
    pub fn shutdown() {}
}

#[cfg(windows)]
mod imp {
    use super::ThumbCommand;
    use rust_glass::winit::raw_window_handle::{HasWindowHandle, RawWindowHandle};
    use rust_glass::winit::window::Window;
    use std::collections::VecDeque;
    use std::sync::atomic::{AtomicBool, AtomicIsize, AtomicU32, Ordering};
    use std::sync::Mutex;
    use windows::core::PCWSTR;
    use windows::Win32::Foundation::{HWND, LPARAM, LRESULT, WPARAM};
    use windows::Win32::Graphics::Gdi::{
        CreateBitmap, CreateDIBSection, DeleteObject, BITMAPINFO, BITMAPINFOHEADER, BI_RGB,
        DIB_RGB_COLORS, HBITMAP,
    };
    use windows::Win32::System::Com::{
        CoCreateInstance, CoInitializeEx, CLSCTX_INPROC_SERVER, COINIT_APARTMENTTHREADED,
    };
    use windows::Win32::UI::Shell::{
        DefSubclassProc, ITaskbarList3, RemoveWindowSubclass, SetWindowSubclass, TaskbarList,
        TBPF_NOPROGRESS, TBPF_NORMAL, TBPF_PAUSED, THBF_ENABLED, THBN_CLICKED, THB_FLAGS,
        THB_ICON, THB_TOOLTIP, THUMBBUTTON,
    };
    use windows::Win32::UI::WindowsAndMessaging::{
        CreateIconIndirect, DestroyIcon, RegisterWindowMessageW, HICON, ICONINFO, WM_COMMAND,
        WM_NCDESTROY,
    };

    const SUBCLASS_ID: usize = 4;
    const BTN_PREV: u32 = 1001;
    const BTN_PLAY: u32 = 1002;
    const BTN_NEXT: u32 = 1003;

    static HWND_RAW: AtomicIsize = AtomicIsize::new(0);
    static TASKBAR_BTN_CREATED: AtomicU32 = AtomicU32::new(0);
    static INITIALIZED: AtomicBool = AtomicBool::new(false);
    static BUTTONS_ADDED: AtomicBool = AtomicBool::new(false);
    static LAST_PLAYING: AtomicBool = AtomicBool::new(false);
    static HAS_STATE: AtomicBool = AtomicBool::new(false);

    static ICON_PREV: AtomicIsize = AtomicIsize::new(0);
    static ICON_PLAY: AtomicIsize = AtomicIsize::new(0);
    static ICON_PAUSE: AtomicIsize = AtomicIsize::new(0);
    static ICON_NEXT: AtomicIsize = AtomicIsize::new(0);

    static QUEUE: Mutex<VecDeque<ThumbCommand>> = Mutex::new(VecDeque::new());

    fn hwnd(raw: isize) -> HWND {
        HWND(raw as *mut std::ffi::c_void)
    }

    fn wide(s: &str) -> Vec<u16> {
        s.encode_utf16().chain(std::iter::once(0)).collect()
    }

    fn set_tip(dst: &mut [u16; 260], text: &str) {
        dst.fill(0);
        for (i, u) in text.encode_utf16().take(259).enumerate() {
            dst[i] = u;
        }
    }

    /// Programmatically render a crisp 32x32 ARGB HICON for taskbar thumbnail buttons.
    fn make_icon(kind: u8) -> HICON {
        const S: i32 = 32;
        let bmi = BITMAPINFO {
            bmiHeader: BITMAPINFOHEADER {
                biSize: std::mem::size_of::<BITMAPINFOHEADER>() as u32,
                biWidth: S,
                biHeight: -S, // top-down
                biPlanes: 1,
                biBitCount: 32,
                biCompression: BI_RGB.0,
                ..Default::default()
            },
            ..Default::default()
        };
        let mut bits: *mut std::ffi::c_void = std::ptr::null_mut();
        let Ok(color_bmp) = (unsafe { CreateDIBSection(None, &bmi, DIB_RGB_COLORS, &mut bits, None, 0) }) else {
            return HICON::default();
        };
        if !bits.is_null() {
            let pixels = unsafe { std::slice::from_raw_parts_mut(bits as *mut u32, (S * S) as usize) };
            for y in 0..S {
                for x in 0..S {
                    let fx = x as f32 + 0.5;
                    let fy = y as f32 + 0.5;
                    let white = match kind {
                        // Play triangle
                        1 => {
                            let in_x = fx >= 10.0 && fx <= 24.5;
                            let t = (fx - 10.0) / 14.5;
                            let half = (1.0 - t) * 9.5;
                            in_x && (fy - 16.0).abs() <= half
                        }
                        // Pause two bars
                        2 => {
                            let in_y = fy >= 7.0 && fy <= 25.0;
                            in_y && ((fx >= 9.0 && fx <= 13.5) || (fx >= 18.5 && fx <= 23.0))
                        }
                        // Previous (bar + left triangle)
                        0 => {
                            let bar = fx >= 7.5 && fx <= 10.5 && fy >= 8.0 && fy <= 24.0;
                            let in_x = fx >= 11.5 && fx <= 24.0;
                            let t = (fx - 11.5) / 12.5;
                            let half = t * 8.0;
                            bar || (in_x && (fy - 16.0).abs() <= half)
                        }
                        // Next (right triangle + bar)
                        _ => {
                            let bar = fx >= 21.5 && fx <= 24.5 && fy >= 8.0 && fy <= 24.0;
                            let in_x = fx >= 8.0 && fx <= 20.5;
                            let t = (20.5 - fx) / 12.5;
                            let half = t * 8.0;
                            bar || (in_x && (fy - 16.0).abs() <= half)
                        }
                    };
                    pixels[(y * S + x) as usize] = if white { 0xFFF4_F7F6 } else { 0x0000_0000 };
                }
            }
        }
        let mask_bmp: HBITMAP = unsafe { CreateBitmap(S, S, 1, 1, None) };
        let info = ICONINFO {
            fIcon: true.into(),
            xHotspot: 0,
            yHotspot: 0,
            hbmMask: mask_bmp,
            hbmColor: color_bmp,
        };
        let icon = unsafe { CreateIconIndirect(&info).unwrap_or_default() };
        unsafe {
            let _ = DeleteObject(color_bmp.into());
            let _ = DeleteObject(mask_bmp.into());
        }
        icon
    }

    fn ensure_icons() {
        if ICON_PREV.load(Ordering::Relaxed) != 0 {
            return;
        }
        ICON_PREV.store(make_icon(0).0 as isize, Ordering::Relaxed);
        ICON_PLAY.store(make_icon(1).0 as isize, Ordering::Relaxed);
        ICON_PAUSE.store(make_icon(2).0 as isize, Ordering::Relaxed);
        ICON_NEXT.store(make_icon(3).0 as isize, Ordering::Relaxed);
    }

    fn taskbar_list() -> Option<ITaskbarList3> {
        unsafe {
            let _ = CoInitializeEx(None, COINIT_APARTMENTTHREADED);
            let tbl: ITaskbarList3 =
                CoCreateInstance(&TaskbarList, None, CLSCTX_INPROC_SERVER).ok()?;
            tbl.HrInit().ok()?;
            Some(tbl)
        }
    }

    fn build_buttons(playing: bool) -> [THUMBBUTTON; 3] {
        let mut prev = THUMBBUTTON {
            dwMask: THB_ICON | THB_TOOLTIP | THB_FLAGS,
            iId: BTN_PREV,
            hIcon: HICON(ICON_PREV.load(Ordering::Relaxed) as *mut _),
            dwFlags: THBF_ENABLED,
            ..Default::default()
        };
        set_tip(&mut prev.szTip, crate::i18n::tr("Back"));

        let mut play = THUMBBUTTON {
            dwMask: THB_ICON | THB_TOOLTIP | THB_FLAGS,
            iId: BTN_PLAY,
            hIcon: HICON(
                (if playing {
                    ICON_PAUSE.load(Ordering::Relaxed)
                } else {
                    ICON_PLAY.load(Ordering::Relaxed)
                }) as *mut _,
            ),
            dwFlags: THBF_ENABLED,
            ..Default::default()
        };
        set_tip(
            &mut play.szTip,
            if playing {
                crate::i18n::tr("Pause")
            } else {
                crate::i18n::tr("Play")
            },
        );

        let mut next = THUMBBUTTON {
            dwMask: THB_ICON | THB_TOOLTIP | THB_FLAGS,
            iId: BTN_NEXT,
            hIcon: HICON(ICON_NEXT.load(Ordering::Relaxed) as *mut _),
            dwFlags: THBF_ENABLED,
            ..Default::default()
        };
        set_tip(&mut next.szTip, crate::i18n::tr("Forward"));

        [prev, play, next]
    }

    fn install_buttons(w: HWND) {
        ensure_icons();
        let Some(tbl) = taskbar_list() else {
            return;
        };
        let buttons = build_buttons(LAST_PLAYING.load(Ordering::Relaxed));
        let ok = unsafe { tbl.ThumbBarAddButtons(w, &buttons).is_ok() };
        if ok {
            BUTTONS_ADDED.store(true, Ordering::Relaxed);
        }
    }

    unsafe extern "system" fn thumb_proc(
        window: HWND,
        msg: u32,
        wp: WPARAM,
        lp: LPARAM,
        id: usize,
        _: usize,
    ) -> LRESULT {
        let created = TASKBAR_BTN_CREATED.load(Ordering::Relaxed);
        if created != 0 && msg == created {
            install_buttons(window);
            return LRESULT(0);
        }
        if msg == WM_COMMAND {
            let code = ((wp.0 >> 16) & 0xFFFF) as u32;
            let btn = (wp.0 & 0xFFFF) as u32;
            if code == THBN_CLICKED {
                let cmd = match btn {
                    BTN_PREV => Some(ThumbCommand::Previous),
                    BTN_PLAY => Some(ThumbCommand::Toggle),
                    BTN_NEXT => Some(ThumbCommand::Next),
                    _ => None,
                };
                if let Some(c) = cmd {
                    if let Ok(mut q) = QUEUE.lock() {
                        if q.len() < 8 {
                            q.push_back(c);
                        }
                    }
                    return LRESULT(0);
                }
            }
        }
        if msg == WM_NCDESTROY {
            let _ = RemoveWindowSubclass(window, Some(thumb_proc), id);
        }
        DefSubclassProc(window, msg, wp, lp)
    }

    pub fn init(window: &Window) {
        if INITIALIZED.load(Ordering::Relaxed) {
            return;
        }
        let Ok(handle) = window.window_handle() else {
            return;
        };
        let RawWindowHandle::Win32(raw) = handle.as_raw() else {
            return;
        };
        let w = HWND(raw.hwnd.get() as _);
        HWND_RAW.store(w.0 as isize, Ordering::Relaxed);
        let msg_name = wide("TaskbarButtonCreated");
        let msg_id = unsafe { RegisterWindowMessageW(PCWSTR(msg_name.as_ptr())) };
        TASKBAR_BTN_CREATED.store(msg_id, Ordering::Relaxed);
        unsafe {
            let _ = SetWindowSubclass(w, Some(thumb_proc), SUBCLASS_ID, 0);
        }
        INITIALIZED.store(true, Ordering::Relaxed);
        // Also attempt immediately in case TaskbarButtonCreated already fired.
        install_buttons(w);
    }

    pub fn update(playing: bool) {
        let prev = LAST_PLAYING.swap(playing, Ordering::Relaxed);
        let first = !HAS_STATE.swap(true, Ordering::Relaxed);
        if !first && prev == playing {
            return;
        }
        let raw = HWND_RAW.load(Ordering::Relaxed);
        if raw == 0 || !BUTTONS_ADDED.load(Ordering::Relaxed) {
            return;
        }
        let Some(tbl) = taskbar_list() else {
            return;
        };
        let buttons = build_buttons(playing);
        unsafe {
            let _ = tbl.ThumbBarUpdateButtons(hwnd(raw), &buttons);
        }
    }

    pub fn set_progress(position_ms: u64, duration_ms: u64, playing: bool, paused: bool) {
        let raw = HWND_RAW.load(Ordering::Relaxed);
        if raw == 0 {
            return;
        }
        let Some(tbl) = taskbar_list() else {
            return;
        };
        let w = hwnd(raw);
        unsafe {
            if duration_ms == 0 || (!playing && !paused) {
                let _ = tbl.SetProgressState(w, TBPF_NOPROGRESS);
            } else {
                let state = if paused { TBPF_PAUSED } else { TBPF_NORMAL };
                let _ = tbl.SetProgressState(w, state);
                let _ = tbl.SetProgressValue(w, position_ms.min(duration_ms), duration_ms);
            }
        }
    }

    pub fn next() -> Option<ThumbCommand> {
        QUEUE.lock().ok()?.pop_front()
    }

    pub fn shutdown() {
        let raw = HWND_RAW.load(Ordering::Relaxed);
        if raw != 0 && INITIALIZED.swap(false, Ordering::Relaxed) {
            unsafe {
                let _ = RemoveWindowSubclass(hwnd(raw), Some(thumb_proc), SUBCLASS_ID);
            }
        }
        for slot in [&ICON_PREV, &ICON_PLAY, &ICON_PAUSE, &ICON_NEXT] {
            let h = slot.swap(0, Ordering::Relaxed);
            if h != 0 {
                unsafe {
                    let _ = DestroyIcon(HICON(h as *mut _));
                }
            }
        }
        BUTTONS_ADDED.store(false, Ordering::Relaxed);
    }
}
