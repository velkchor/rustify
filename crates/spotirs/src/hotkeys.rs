//! Customizable global system-wide hotkeys (Win32 `RegisterHotKey` on Windows, stubs elsewhere).
use std::collections::HashMap;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum HotkeyAction {
    TogglePlay,
    NextTrack,
    PrevTrack,
    VolumeUp,
    VolumeDown,
    ToggleMute,
    ToggleLike,
    ShowHide,
}

impl HotkeyAction {
    pub const ALL: &'static [HotkeyAction] = &[
        HotkeyAction::TogglePlay,
        HotkeyAction::NextTrack,
        HotkeyAction::PrevTrack,
        HotkeyAction::VolumeUp,
        HotkeyAction::VolumeDown,
        HotkeyAction::ToggleMute,
        HotkeyAction::ToggleLike,
        HotkeyAction::ShowHide,
    ];

    pub fn id(self) -> i32 {
        match self {
            HotkeyAction::TogglePlay => 0x5101,
            HotkeyAction::NextTrack => 0x5102,
            HotkeyAction::PrevTrack => 0x5103,
            HotkeyAction::VolumeUp => 0x5104,
            HotkeyAction::VolumeDown => 0x5105,
            HotkeyAction::ToggleMute => 0x5106,
            HotkeyAction::ToggleLike => 0x5107,
            HotkeyAction::ShowHide => 0x5108,
        }
    }

    pub fn from_id(id: i32) -> Option<Self> {
        Self::ALL.iter().copied().find(|a| a.id() == id)
    }

    pub fn key(self) -> &'static str {
        match self {
            HotkeyAction::TogglePlay => "toggle_play",
            HotkeyAction::NextTrack => "next_track",
            HotkeyAction::PrevTrack => "prev_track",
            HotkeyAction::VolumeUp => "volume_up",
            HotkeyAction::VolumeDown => "volume_down",
            HotkeyAction::ToggleMute => "toggle_mute",
            HotkeyAction::ToggleLike => "toggle_like",
            HotkeyAction::ShowHide => "show_hide",
        }
    }

    pub fn label(self) -> &'static str {
        match self {
            HotkeyAction::TogglePlay => "Play / Pause",
            HotkeyAction::NextTrack => "Next track",
            HotkeyAction::PrevTrack => "Previous track",
            HotkeyAction::VolumeUp => "Volume up",
            HotkeyAction::VolumeDown => "Volume down",
            HotkeyAction::ToggleMute => "Mute / Unmute",
            HotkeyAction::ToggleLike => "Like / Unlike track",
            HotkeyAction::ShowHide => "Show / Hide Spotirs",
        }
    }

    pub fn default_combo(self) -> &'static str {
        match self {
            HotkeyAction::TogglePlay => "Ctrl+Alt+Space",
            HotkeyAction::NextTrack => "Ctrl+Alt+Right",
            HotkeyAction::PrevTrack => "Ctrl+Alt+Left",
            HotkeyAction::VolumeUp => "Ctrl+Alt+Up",
            HotkeyAction::VolumeDown => "Ctrl+Alt+Down",
            HotkeyAction::ToggleMute => "Ctrl+Alt+M",
            HotkeyAction::ToggleLike => "Ctrl+Alt+L",
            HotkeyAction::ShowHide => "Ctrl+Alt+S",
        }
    }
}

pub fn default_bindings() -> HashMap<String, String> {
    let mut m = HashMap::new();
    for action in HotkeyAction::ALL {
        m.insert(action.key().to_string(), action.default_combo().to_string());
    }
    m
}

pub fn combo_for(bindings: &HashMap<String, String>, action: HotkeyAction) -> &str {
    bindings
        .get(action.key())
        .map(String::as_str)
        .unwrap_or_else(|| action.default_combo())
}

/// Parsed hotkey modifiers (matches Win32 `MOD_*` bits) and virtual-key code.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ParsedHotkey {
    pub mods: u32,
    pub vk: u32,
}

pub const MOD_ALT: u32 = 0x0001;
pub const MOD_CONTROL: u32 = 0x0002;
pub const MOD_SHIFT: u32 = 0x0004;
pub const MOD_WIN: u32 = 0x0008;
pub const MOD_NOREPEAT: u32 = 0x4000;

/// Parse a human-readable hotkey combo like `"Ctrl+Alt+Space"`, `"Ctrl+Shift+F9"`, or `"Alt+Right"`.
/// Returns `Ok(None)` when empty/disabled, `Err` for invalid syntax.
pub fn parse_combo(raw: &str) -> Result<Option<ParsedHotkey>, &'static str> {
    let trimmed = raw.trim();
    if trimmed.is_empty() || trimmed.eq_ignore_ascii_case("none") {
        return Ok(None);
    }
    let mut mods = MOD_NOREPEAT;
    let mut vk: Option<u32> = None;
    for part in trimmed.split('+').map(str::trim).filter(|p| !p.is_empty()) {
        let upper = part.to_ascii_uppercase();
        match upper.as_str() {
            "CTRL" | "CONTROL" => mods |= MOD_CONTROL,
            "ALT" => mods |= MOD_ALT,
            "SHIFT" => mods |= MOD_SHIFT,
            "WIN" | "SUPER" | "META" | "CMD" => mods |= MOD_WIN,
            _ => {
                if vk.is_some() {
                    return Err("Only one main key is allowed per hotkey.");
                }
                vk = Some(parse_vk(&upper).ok_or("Unknown key name.")?);
            }
        }
    }
    let Some(vk) = vk else {
        return Err("Specify a main key (e.g. Space, Right, M, F9).");
    };
    let is_media = matches!(vk, 0xB0..=0xB3 | 0xAD..=0xAF);
    if (mods & !MOD_NOREPEAT) == 0 && !is_media && !(0x70..=0x87).contains(&vk) {
        return Err("Add at least one modifier (Ctrl, Alt, Shift, or Win).");
    }
    Ok(Some(ParsedHotkey { mods, vk }))
}

fn parse_vk(upper: &str) -> Option<u32> {
    if upper.len() == 1 {
        let b = upper.as_bytes()[0];
        if b.is_ascii_alphanumeric() {
            return Some(b as u32);
        }
    }
    match upper {
        "SPACE" => Some(0x20),
        "ENTER" | "RETURN" => Some(0x0D),
        "ESC" | "ESCAPE" => Some(0x1B),
        "TAB" => Some(0x09),
        "BACKSPACE" | "BS" => Some(0x08),
        "DELETE" | "DEL" => Some(0x2E),
        "INSERT" | "INS" => Some(0x2D),
        "HOME" => Some(0x24),
        "END" => Some(0x23),
        "PGUP" | "PAGEUP" => Some(0x21),
        "PGDN" | "PAGEDOWN" => Some(0x22),
        "LEFT" => Some(0x25),
        "UP" => Some(0x26),
        "RIGHT" => Some(0x27),
        "DOWN" => Some(0x28),
        "MEDIA_NEXT" | "NEXTTRACK" => Some(0xB0),
        "MEDIA_PREV" | "PREVTRACK" => Some(0xB1),
        "MEDIA_STOP" | "STOP" => Some(0xB2),
        "MEDIA_PLAY" | "PLAYPAUSE" => Some(0xB3),
        "VOL_MUTE" | "MUTE" => Some(0xAD),
        "VOL_DOWN" => Some(0xAE),
        "VOL_UP" => Some(0xAF),
        s if s.starts_with('F') => {
            let n: u32 = s[1..].parse().ok()?;
            if (1..=24).contains(&n) {
                Some(0x70 + n - 1)
            } else {
                None
            }
        }
        _ => None,
    }
}

pub fn init(window: &rust_glass::winit::window::Window) {
    imp::init(window);
}

pub fn apply(enabled: bool, bindings: &HashMap<String, String>) -> Vec<String> {
    imp::apply(enabled, bindings)
}

pub fn next() -> Option<HotkeyAction> {
    imp::next()
}

pub fn shutdown() {
    imp::shutdown();
}

#[cfg(not(windows))]
mod imp {
    use super::HotkeyAction;
    use std::collections::HashMap;

    pub fn init(_window: &rust_glass::winit::window::Window) {}
    pub fn apply(_enabled: bool, _bindings: &HashMap<String, String>) -> Vec<String> {
        Vec::new()
    }
    pub fn next() -> Option<HotkeyAction> {
        None
    }
    pub fn shutdown() {}
}

#[cfg(windows)]
mod imp {
    use super::{combo_for, parse_combo, HotkeyAction};
    use rust_glass::winit::raw_window_handle::{HasWindowHandle, RawWindowHandle};
    use rust_glass::winit::window::Window;
    use std::collections::{HashMap, VecDeque};
    use std::sync::atomic::{AtomicBool, AtomicIsize, Ordering};
    use std::sync::Mutex;
    use windows::Win32::Foundation::{HWND, LPARAM, LRESULT, WPARAM};
    use windows::Win32::UI::Input::KeyboardAndMouse::{
        RegisterHotKey, UnregisterHotKey, HOT_KEY_MODIFIERS,
    };
    use windows::Win32::UI::Shell::{DefSubclassProc, RemoveWindowSubclass, SetWindowSubclass};
    use windows::Win32::UI::WindowsAndMessaging::{WM_HOTKEY, WM_NCDESTROY};

    const SUBCLASS_ID: usize = 3;
    static HWND_RAW: AtomicIsize = AtomicIsize::new(0);
    static SUBCLASSED: AtomicBool = AtomicBool::new(false);
    static QUEUE: Mutex<VecDeque<HotkeyAction>> = Mutex::new(VecDeque::new());

    fn hwnd(raw: isize) -> HWND {
        HWND(raw as *mut std::ffi::c_void)
    }

    unsafe extern "system" fn hotkey_proc(
        window: HWND,
        msg: u32,
        wp: WPARAM,
        lp: LPARAM,
        id: usize,
        _: usize,
    ) -> LRESULT {
        if msg == WM_HOTKEY {
            if let Some(action) = HotkeyAction::from_id(wp.0 as i32) {
                if let Ok(mut q) = QUEUE.lock() {
                    if q.len() < 16 {
                        q.push_back(action);
                    }
                }
            }
            return LRESULT(0);
        }
        if msg == WM_NCDESTROY {
            let _ = RemoveWindowSubclass(window, Some(hotkey_proc), id);
        }
        DefSubclassProc(window, msg, wp, lp)
    }

    pub fn init(window: &Window) {
        if SUBCLASSED.load(Ordering::Relaxed) {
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
        unsafe {
            let _ = SetWindowSubclass(w, Some(hotkey_proc), SUBCLASS_ID, 0);
        }
        SUBCLASSED.store(true, Ordering::Relaxed);
    }

    fn unregister_all(w: HWND) {
        for action in HotkeyAction::ALL {
            unsafe {
                let _ = UnregisterHotKey(Some(w), action.id());
            }
        }
    }

    pub fn apply(enabled: bool, bindings: &HashMap<String, String>) -> Vec<String> {
        let raw = HWND_RAW.load(Ordering::Relaxed);
        if raw == 0 {
            return Vec::new();
        }
        let w = hwnd(raw);
        unregister_all(w);
        if !enabled {
            return Vec::new();
        }
        let mut errors = Vec::new();
        for action in HotkeyAction::ALL {
            let combo = combo_for(bindings, *action);
            match parse_combo(combo) {
                Ok(Some(parsed)) => {
                    let ok = unsafe {
                        RegisterHotKey(
                            Some(w),
                            action.id(),
                            HOT_KEY_MODIFIERS(parsed.mods),
                            parsed.vk,
                        )
                    };
                    if ok.is_err() {
                        errors.push(format!("{} ({}) is already in use", action.label(), combo));
                    }
                }
                Ok(None) => {}
                Err(msg) => errors.push(format!("{}: {}", action.label(), msg)),
            }
        }
        errors
    }

    pub fn next() -> Option<HotkeyAction> {
        QUEUE.lock().ok()?.pop_front()
    }

    pub fn shutdown() {
        let raw = HWND_RAW.load(Ordering::Relaxed);
        if raw != 0 {
            let w = hwnd(raw);
            unregister_all(w);
            if SUBCLASSED.swap(false, Ordering::Relaxed) {
                unsafe {
                    let _ = RemoveWindowSubclass(w, Some(hotkey_proc), SUBCLASS_ID);
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_standard_and_function_and_media_combos() {
        let p = parse_combo("Ctrl+Alt+Space").unwrap().unwrap();
        assert_eq!(p.mods, MOD_NOREPEAT | MOD_CONTROL | MOD_ALT);
        assert_eq!(p.vk, 0x20);

        let f = parse_combo("F9").unwrap().unwrap();
        assert_eq!(f.vk, 0x78);

        let m = parse_combo("Media_Play").unwrap().unwrap();
        assert_eq!(m.vk, 0xB3);

        assert_eq!(parse_combo("").unwrap(), None);
        assert_eq!(parse_combo("none").unwrap(), None);
    }

    #[test]
    fn rejects_invalid_or_unmodified_normal_keys() {
        assert!(parse_combo("A").is_err());
        assert!(parse_combo("Ctrl+Alt").is_err());
        assert!(parse_combo("Ctrl+A+B").is_err());
        assert!(parse_combo("Ctrl+UnknownKey").is_err());
    }

    #[test]
    fn action_ids_are_unique_and_roundtrip() {
        let mut seen = std::collections::HashSet::new();
        for a in HotkeyAction::ALL {
            assert!(seen.insert(a.id()));
            assert_eq!(HotkeyAction::from_id(a.id()), Some(*a));
            assert!(parse_combo(a.default_combo()).unwrap().is_some());
        }
    }
}
