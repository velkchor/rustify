//! Android JNI bridge connecting Rust (`Spotirs`) to Kotlin (`MainActivity` & `MediaPlaybackService`).
//! Provides:
//! - App data directory override (`Context.getFilesDir()`)
//! - Clipboard copy/paste & browser URL intent (`Intent.ACTION_VIEW`)
//! - System safe-area insets (status bar, notch/cutout, gesture nav bar, TV overscan)
//! - TV mode flag (Leanback / Android TV detection)
//! - MediaSession + ForegroundService sync (artwork, metadata, timeline, lock screen, BT/TV keys)
//! - SAF file/folder picker hook

use std::collections::VecDeque;
use std::path::PathBuf;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Mutex, OnceLock};

use jni::objects::{GlobalRef, JClass, JObject, JString, JValue};
use jni::sys::{jboolean, jfloat, jint, jlong};
use jni::{JNIEnv, JavaVM};
use rust_glass::winit::platform::android::activity::AndroidApp;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum MediaCommand {
    Play,
    Pause,
    Toggle,
    Next,
    Previous,
    Stop,
    SeekTo(i64),
}

struct JniState {
    vm: JavaVM,
    activity: GlobalRef,
}

static JNI_STATE: OnceLock<JniState> = OnceLock::new();
static MEDIA_QUEUE: OnceLock<Mutex<VecDeque<MediaCommand>>> = OnceLock::new();
static TV_MODE: AtomicBool = AtomicBool::new(false);

fn queue() -> &'static Mutex<VecDeque<MediaCommand>> {
    MEDIA_QUEUE.get_or_init(|| Mutex::new(VecDeque::new()))
}

pub fn is_tv_mode() -> bool {
    TV_MODE.load(Ordering::Relaxed)
}

pub fn next_media_command() -> Option<MediaCommand> {
    queue().lock().ok()?.pop_front()
}

/// Initializes the Android bridge before `rust_glass::run_android`.
pub fn init(app: &AndroidApp) {
    if let Some(dir) = app.internal_data_path() {
        spotirs_core::user_data::set_data_dir_override(dir);
    }

    let vm_ptr = app.vm_as_ptr() as *mut jni::sys::JavaVM;
    let activity_ptr = app.activity_as_ptr() as jni::sys::jobject;
    if !vm_ptr.is_null() && !activity_ptr.is_null() {
        unsafe {
            if let Ok(vm) = JavaVM::from_raw(vm_ptr) {
                let global_opt = {
                    if let Ok(mut env) = vm.attach_current_thread() {
                        let obj = JObject::from_raw(activity_ptr);
                        let res = env.new_global_ref(&obj).ok().map(|global| {
                            // Also query getFilesDir() from Activity if internal_data_path was empty.
                            if spotirs_core::user_data::data_dir() == PathBuf::from(".spotirs") {
                                if let Ok(val) = env.call_method(&global, "getFilesDirPath", "()Ljava/lang/String;", &[]) {
                                    if let Ok(jobj) = val.l() {
                                        if !jobj.is_null() {
                                            let jstr = JString::from(jobj);
                                            let path_opt: Option<String> = env.get_string(&jstr).ok().map(Into::into);
                                            if let Some(path) = path_opt {
                                                if !path.is_empty() {
                                                    spotirs_core::user_data::set_data_dir_override(PathBuf::from(path));
                                                }
                                            }
                                        }
                                    }
                                }
                            }
                            global
                        });
                        // Prevent Drop from deleting the borrowed activity jobject.
                        std::mem::forget(obj);
                        res
                    } else {
                        None
                    }
                };
                if let Some(global) = global_opt {
                    let _ = JNI_STATE.set(JniState { vm, activity: global });
                }
            }
        }
    }

    rust_glass::set_android_hooks(rust_glass::AndroidHooks {
        copy: Box::new(|text| copy_text(text)),
        paste: Box::new(paste_text),
        open_url: Box::new(|url| open_url(url)),
    });
}

fn with_env<F, R>(f: F) -> Option<R>
where
    F: FnOnce(&mut JNIEnv, &GlobalRef) -> Option<R>,
{
    let state = JNI_STATE.get()?;
    let mut env = state.vm.attach_current_thread().ok()?;
    let out = f(&mut env, &state.activity);
    if env.exception_check().unwrap_or(false) {
        let _ = env.exception_clear();
    }
    out
}

pub fn copy_text(text: &str) {
    with_env(|env, activity| {
        let jtext = env.new_string(text).ok()?;
        env.call_method(
            activity,
            "copyToClipboard",
            "(Ljava/lang/String;)V",
            &[JValue::Object(&jtext)],
        )
        .ok()?;
        Some(())
    });
}

pub fn paste_text() -> Option<String> {
    with_env(|env, activity| {
        let res = env
            .call_method(activity, "readFromClipboard", "()Ljava/lang/String;", &[])
            .ok()?;
        let obj = res.l().ok()?;
        if obj.is_null() {
            return None;
        }
        let jstr = JString::from(obj);
        let s = env.get_string(&jstr).ok()?;
        Some(s.into())
    })
}

pub fn open_url(url: &str) {
    with_env(|env, activity| {
        let jurl = env.new_string(url).ok()?;
        env.call_method(
            activity,
            "openExternalUrl",
            "(Ljava/lang/String;)V",
            &[JValue::Object(&jurl)],
        )
        .ok()?;
        Some(())
    });
}

#[allow(clippy::too_many_arguments)]
pub fn sync_media(
    title: &str,
    artist: &str,
    album: &str,
    art_url: &str,
    duration_ms: u64,
    position_ms: u64,
    playing: bool,
    active: bool,
) {
    with_env(|env, activity| {
        let jtitle = env.new_string(title).ok()?;
        let jartist = env.new_string(artist).ok()?;
        let jalbum = env.new_string(album).ok()?;
        let jart = env.new_string(art_url).ok()?;
        env.call_method(
            activity,
            "updateMediaState",
            "(Ljava/lang/String;Ljava/lang/String;Ljava/lang/String;Ljava/lang/String;JJZZ)V",
            &[
                JValue::Object(&jtitle),
                JValue::Object(&jartist),
                JValue::Object(&jalbum),
                JValue::Object(&jart),
                JValue::Long(duration_ms as jlong),
                JValue::Long(position_ms as jlong),
                JValue::Bool(if playing { 1 } else { 0 }),
                JValue::Bool(if active { 1 } else { 0 }),
            ],
        )
        .ok()?;
        Some(())
    });
}

pub fn stop_media_service() {
    sync_media("", "", "", "", 0, 0, false, false);
}

pub fn set_app_icon(index: u8) {
    with_env(|env, activity| {
        env.call_method(
            activity,
            "setLauncherIcon",
            "(I)V",
            &[JValue::Int(index as jint)],
        )
        .ok()?;
        Some(())
    });
}

#[no_mangle]
pub extern "system" fn Java_cc_spotirs_app_MainActivity_nativeSetSafeArea(
    _env: JNIEnv,
    _class: JClass,
    top: jfloat,
    right: jfloat,
    bottom: jfloat,
    left: jfloat,
) {
    rust_glass::set_safe_area(top, right, bottom, left);
}

#[no_mangle]
pub extern "system" fn Java_cc_spotirs_app_MainActivity_nativeSetTvMode(
    _env: JNIEnv,
    _class: JClass,
    is_tv: jboolean,
) {
    TV_MODE.store(is_tv != 0, Ordering::Relaxed);
}

#[no_mangle]
pub extern "system" fn Java_cc_spotirs_app_MainActivity_nativeMediaCommand(
    _env: JNIEnv,
    _class: JClass,
    action: jint,
    arg: jlong,
) {
    let cmd = match action {
        1 => MediaCommand::Play,
        2 => MediaCommand::Pause,
        3 => MediaCommand::Toggle,
        4 => MediaCommand::Next,
        5 => MediaCommand::Previous,
        6 => MediaCommand::Stop,
        7 => MediaCommand::SeekTo(arg.max(0)),
        _ => return,
    };
    if let Ok(mut q) = queue().lock() {
        q.push_back(cmd);
    }
}
