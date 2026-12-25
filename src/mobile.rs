//! Runs the game inside a thin Android or iOS shell. The shell owns the screen, touches and keyboard;
//! everything here happens on its drawing thread.
use crate::app::App;
use egui::*;
use egui_glow::glow;
use std::{cell::RefCell, ffi::c_void, sync::Arc, time::Instant};

struct Host { frames: u32, ctx: Context, painter: egui_glow::Painter, app: App, events: Vec<Event>, finger: Option<u64>, t0: Instant, /** Seconds each frame counts for in a test, instead of the clock. */ step: f64, now: f64, size: [f32; 2], scale: f32, inset: [f32; 4] }
thread_local! { static HOST: RefCell<Option<Host>> = const { RefCell::new(None) }; }
fn with<R: Default>(f: impl FnOnce(&mut Host) -> R) -> R { HOST.with(|h| h.borrow_mut().as_mut().map(f).unwrap_or_default()) }

/// The drawing surface is new. Also called when the system threw the old one away, which keeps the game going.
pub fn start(load: impl FnMut(&str) -> *const c_void) {
    let gl = Arc::new(unsafe { glow::Context::from_loader_function(load) });
    // The library asks for low precision, which phone chips take at its word: letters then come out sliced.
    let painter = egui_glow::Painter::new(gl.clone(), "#define mediump highp\n", None, true).or_else(|_| egui_glow::Painter::new(gl.clone(), "", None, true));
    tell(|| { use glow::HasContext; format!("graphics: {:?}, painter {}", gl.version(), painter.is_ok()) });
    let painter = match painter { Ok(p) => p, Err(e) => panic!("Graphics setup failed: {e}") };
    let ctx = Context::default();
    HOST.with(|h| {
        let mut h = h.borrow_mut(); let old = h.take();
        let (t0, size, scale, inset, step, now) = old.as_ref().map_or((Instant::now(), [1.0; 2], 1.0, [0.0; 4], 0.0, 0.0), |o| (o.t0, o.size, o.scale, o.inset, o.step, o.now));
        let app = match old { Some(mut o) => { o.app.rebind(&ctx); o.app } None => App::new(&ctx) };
        tell(|| "ready".into()); *h = Some(Host { frames: 0, ctx, painter, app, events: vec![], finger: None, t0, step, now, size, scale, inset });
    });
}
/// Pixels, pixels per point, and the edges covered by bars, notches and the keyboard: left, top, right, bottom.
pub fn resize(w: f32, h: f32, scale: f32, mut inset: [f32; 4]) {
    with(|a| {
        // Bars and keyboards never cover nearly everything. If they claim to, the system is mid-change.
        if w - inset[0] - inset[2] < w * 0.4 { (inset[0], inset[2]) = (0.0, 0.0); }
        if h - inset[1] - inset[3] < h * 0.2 { (inset[1], inset[3]) = (0.0, 0.0); }
        a.size = [w.max(1.0), h.max(1.0)]; a.scale = scale.max(0.5); a.inset = inset;
    })
}
/// Phase: 0 down, 1 move, 2 up, 3 cancelled. The first finger also acts as the mouse, for menus.
pub fn touch(phase: i32, id: u64, x: f32, y: f32) {
    with(|a| {
        let pos = pos2(x, y) / a.scale; let phase = [TouchPhase::Start, TouchPhase::Move, TouchPhase::End, TouchPhase::Cancel][phase.clamp(0, 3) as usize];
        a.events.push(Event::Touch { device_id: TouchDeviceId(0), id: TouchId(id), phase, pos, force: None });
        let press = |pos, pressed| Event::PointerButton { pos, button: PointerButton::Primary, pressed, modifiers: Modifiers::NONE };
        match phase {
            TouchPhase::Start if a.finger.is_none() => { a.finger = Some(id); a.events.extend([Event::PointerMoved(pos), press(pos, true)]); }
            TouchPhase::Move if a.finger == Some(id) => a.events.push(Event::PointerMoved(pos)),
            TouchPhase::End if a.finger == Some(id) => { a.finger = None; a.events.extend([press(pos, false), Event::PointerGone]); }
            // Let go somewhere harmless, or the press would last forever.
            TouchPhase::Cancel if a.finger == Some(id) => { a.finger = None; let far = pos2(-1e4, -1e4); a.events.extend([Event::PointerMoved(far), press(far, false), Event::PointerGone]); }
            _ => {}
        }
    })
}
pub fn text(s: String) { let s: String = s.chars().filter(|c| !c.is_control()).collect(); if !s.is_empty() { with(|a| a.events.push(Event::Text(s))) } }
/// 0 backspace, 1 enter. 2 is Android's back button, which is false when there is nowhere to go back to.
pub fn key(k: i32) -> bool {
    with(|a| {
        if k == 2 { return a.app.back(); }
        let key = if k == 0 { Key::Backspace } else { Key::Enter };
        for pressed in [true, false] { a.events.push(Event::Key { key, physical_key: None, pressed, repeat: false, modifiers: Modifiers::NONE }); } true
    })
}
pub fn step(s: f64) { with(|a| a.step = s) }
pub fn fps() -> i32 { HOST.with(|h| h.borrow().as_ref().map_or(60, |a| a.app.fps() as i32)) }
pub fn pause() { with(|a| a.app.away()) }
/// For the build test: FG_TELL=1 says how each step went.
pub fn telling() -> bool { static ON: std::sync::OnceLock<bool> = std::sync::OnceLock::new(); *ON.get_or_init(|| std::env::var("FG_TELL").is_ok()) }
pub fn tell(s: impl FnOnce() -> String) { if telling() { eprintln!("{}", s()); } }
/// How long one graphics step took, waiting until the drawing is really done.
pub fn step_done(gl: &glow::Context, what: &str) { if std::env::var("FG_BENCH").is_ok() { use egui_glow::glow::HasContext; thread_local! { static T: std::cell::Cell<Option<web_time::Instant>> = const { std::cell::Cell::new(None) }; } unsafe { gl.finish(); } let n = web_time::Instant::now(); if let Some(t) = T.replace(Some(n)) { eprintln!("STEP {what}: {:.1}", (n - t).as_secs_f64() * 1000.0); } }
    if !telling() { return; } thread_local! { static AT: std::cell::Cell<Option<Instant>> = const { std::cell::Cell::new(None) }; }
    unsafe { use glow::HasContext; gl.finish(); } let now = Instant::now(); let was = AT.with(|a| a.replace(Some(now))); eprintln!("  {what}: {:.2} s", was.map_or(0.0, |w| (now - w).as_secs_f32()));
}
/// Draws a frame. True while a text field wants the keyboard.
pub fn frame() -> bool {
    with(|a| {
        let began = Instant::now(); a.now = if a.step > 0.0 { a.now + a.step } else { a.t0.elapsed().as_secs_f64() }; let s = a.scale; a.app.safe = a.inset.map(|x| x / s);
        let mut raw = RawInput { screen_rect: Some(Rect::from_min_size(Pos2::ZERO, vec2(a.size[0], a.size[1]) / s)), time: Some(a.now), max_texture_side: Some(a.painter.max_texture_side().min(4096)), focused: true, events: std::mem::take(&mut a.events), ..Default::default() };
        let v = raw.viewports.entry(ViewportId::ROOT).or_default(); v.native_pixels_per_point = Some(s); v.focused = Some(true);
        let app = &mut a.app; let out = a.ctx.run(raw, |ctx| app.frame(ctx));
        let px = [a.size[0] as u32, a.size[1] as u32]; let shapes = a.ctx.tessellate(out.shapes, out.pixels_per_point);
        a.painter.clear(px, [0.0, 0.0, 0.0, 1.0]); a.painter.paint_and_update_textures(px, out.pixels_per_point, &shapes, &out.textures_delta);
        a.frames += 1; let n = a.frames; if n < 6 || n % 20 == 0 { let gl = a.painter.gl(); let e = unsafe { use glow::HasContext; gl.get_error() }; tell(|| format!("frame {n}: {:.2} s, {px:?}, gl error {e:#x}", began.elapsed().as_secs_f32())); }
        a.ctx.wants_keyboard_input()
    })
}
/// Where the save goes: phones don't always say where home is.
pub fn home(p: &str) { std::env::set_var("HOME", p); }

#[cfg(target_os = "android")]
mod android {
    use jni::{objects::{JClass, JObject, JString}, sys::{jboolean, jfloat, jint}, JNIEnv};
    use std::ffi::{c_char, c_int, c_void, CString};
    #[link(name = "EGL")] extern "C" { fn eglGetProcAddress(n: *const c_char) -> *const c_void; }
    #[link(name = "log")] extern "C" { fn __android_log_write(p: c_int, tag: *const c_char, s: *const c_char) -> c_int; }
    #[link(name = "GLESv3")] extern "C" {}
    extern "C" { fn dlsym(h: *mut c_void, n: *const c_char) -> *const c_void; }
    fn log(s: &str) { let s = CString::new(s.replace('\0', " ")).unwrap(); unsafe { __android_log_write(6, c"FourthGoal".as_ptr(), s.as_ptr()); } }
    #[no_mangle] pub extern "system" fn Java_app_fourthgoal_game_Core_init(mut env: JNIEnv, _: JClass, ctx: JObject, dir: JString) {
        static ONCE: std::sync::Once = std::sync::Once::new(); let d: String = env.get_string(&dir).map(|s| s.into()).unwrap_or_default();
        ONCE.call_once(|| { std::panic::set_hook(Box::new(|i| log(&i.to_string()))); super::home(&d);
            // The sound library looks these up. The reference is kept for the life of the process.
            let g = env.new_global_ref(ctx).unwrap(); unsafe { ndk_context::initialize_android_context(env.get_java_vm().unwrap().get_java_vm_pointer().cast(), g.as_obj().as_raw().cast()); } std::mem::forget(g); });
    }
    #[no_mangle] pub extern "system" fn Java_app_fourthgoal_game_Core_start(_: JNIEnv, _: JClass) { super::start(|n| { let n = CString::new(n).unwrap(); unsafe { let p = eglGetProcAddress(n.as_ptr()); if p.is_null() { dlsym(std::ptr::null_mut(), n.as_ptr()) } else { p } } }); }
    #[no_mangle] pub extern "system" fn Java_app_fourthgoal_game_Core_resize(_: JNIEnv, _: JClass, w: jfloat, h: jfloat, s: jfloat, l: jfloat, t: jfloat, r: jfloat, b: jfloat) { super::resize(w, h, s, [l, t, r, b]); }
    #[no_mangle] pub extern "system" fn Java_app_fourthgoal_game_Core_touch(_: JNIEnv, _: JClass, phase: jint, id: jint, x: jfloat, y: jfloat) { super::touch(phase, id as u64, x, y); }
    #[no_mangle] pub extern "system" fn Java_app_fourthgoal_game_Core_text(mut env: JNIEnv, _: JClass, s: JString) { let s: String = env.get_string(&s).map(|s| s.into()).unwrap_or_default(); super::text(s); }
    #[no_mangle] pub extern "system" fn Java_app_fourthgoal_game_Core_key(_: JNIEnv, _: JClass, k: jint) -> jboolean { super::key(k) as u8 }
    #[no_mangle] pub extern "system" fn Java_app_fourthgoal_game_Core_hertz(_: JNIEnv, _: JClass, n: jint) { crate::screen::set(n.max(0) as u32); }
    #[no_mangle] pub extern "system" fn Java_app_fourthgoal_game_Core_fps(_: JNIEnv, _: JClass) -> jint { super::fps() }
    #[no_mangle] pub extern "system" fn Java_app_fourthgoal_game_Core_pause(_: JNIEnv, _: JClass) { super::pause(); }
    #[no_mangle] pub extern "system" fn Java_app_fourthgoal_game_Core_frame(_: JNIEnv, _: JClass) -> jboolean { super::frame() as u8 }
    #[no_mangle] pub extern "system" fn Java_app_fourthgoal_game_Core_clip(env: JNIEnv, _: JClass) -> jni::sys::jstring { crate::clip::take().and_then(|p| env.new_string(p).ok()).map_or(std::ptr::null_mut(), |s| s.into_raw()) }
    #[no_mangle] pub extern "system" fn Java_app_fourthgoal_game_Core_given(_: JNIEnv, _: JClass, ok: jboolean) { crate::clip::given(ok != 0); }
    #[no_mangle] pub extern "system" fn Java_app_fourthgoal_game_Core_pad(mut env: JNIEnv, _: JClass, name: JString, v: jni::objects::JFloatArray) { let n: String = env.get_string(&name).map(|s| s.into()).unwrap_or_default(); let mut a = [0.0f32; 20]; if env.get_float_array_region(&v, 0, &mut a).is_ok() { crate::pad::set(&n, [a[0], a[1], a[2], a[3]], &a[4..]); } }
    #[no_mangle] pub extern "system" fn Java_app_fourthgoal_game_Core_album(_: JNIEnv, _: JClass) -> jboolean { crate::league::album::wanted() as u8 }
    #[no_mangle] pub extern "system" fn Java_app_fourthgoal_game_Core_copied(env: JNIEnv, _: JClass) -> jni::sys::jstring { crate::league::board::out().and_then(|p| env.new_string(p).ok()).map_or(std::ptr::null_mut(), |s| s.into_raw()) }
    #[no_mangle] pub extern "system" fn Java_app_fourthgoal_game_Core_paste(_: JNIEnv, _: JClass) -> jboolean { crate::league::board::wanted() as u8 }
    #[no_mangle] pub extern "system" fn Java_app_fourthgoal_game_Core_pasted(mut env: JNIEnv, _: JClass, s: JString) { let s: String = env.get_string(&s).map(|s| s.into()).unwrap_or_default(); crate::league::board::give(s); }
    #[no_mangle] pub extern "system" fn Java_app_fourthgoal_game_Core_image(env: JNIEnv, _: JClass, b: jni::objects::JByteArray) { if let Ok(b) = env.convert_byte_array(&b) { crate::league::album::give(b); } }
}
#[cfg(target_os = "ios")]
mod ios {
    use std::ffi::{c_char, c_void, CStr, CString};
    extern "C" { fn dlsym(h: *mut c_void, n: *const c_char) -> *const c_void; }
    #[no_mangle] pub unsafe extern "C" fn fg_init(home: *const c_char) { super::home(&CStr::from_ptr(home).to_string_lossy()); }
    #[no_mangle] pub extern "C" fn fg_start() { super::start(|n| { let n = CString::new(n).unwrap(); unsafe { dlsym(-2isize as *mut c_void, n.as_ptr()) } }); }
    #[no_mangle] pub extern "C" fn fg_resize(w: f32, h: f32, s: f32, l: f32, t: f32, r: f32, b: f32) { super::resize(w, h, s, [l, t, r, b]); }
    #[no_mangle] pub extern "C" fn fg_touch(phase: i32, id: u64, x: f32, y: f32) { super::touch(phase, id, x, y); }
    #[no_mangle] pub unsafe extern "C" fn fg_text(s: *const c_char) { super::text(CStr::from_ptr(s).to_string_lossy().into_owned()); }
    #[no_mangle] pub extern "C" fn fg_key(k: i32) { super::key(k); }
    #[no_mangle] pub extern "C" fn fg_hertz(n: i32) { crate::screen::set(n.max(0) as u32); }
    #[no_mangle] pub extern "C" fn fg_fps() -> i32 { super::fps() }
    #[no_mangle] pub extern "C" fn fg_pause() { super::pause(); }
    #[no_mangle] pub extern "C" fn fg_frame() -> bool { super::frame() }
    /// Writes the path of a clip that just finished and says so.
    #[no_mangle] pub unsafe extern "C" fn fg_clip(to: *mut u8, room: usize) -> bool { let Some(p) = crate::clip::take() else { return false }; if p.len() + 1 > room { crate::clip::given(false); return false; } std::ptr::copy_nonoverlapping(p.as_ptr(), to, p.len()); *to.add(p.len()) = 0; true }
    #[no_mangle] pub extern "C" fn fg_given(ok: bool) { crate::clip::given(ok); }
    /// Four stick values and sixteen buttons, in the order of `pad::ALL`.
    #[no_mangle] pub unsafe extern "C" fn fg_pad(name: *const c_char, s: *const f32, b: *const f32) { crate::pad::set(&CStr::from_ptr(name).to_string_lossy(), *(s as *const [f32; 4]), std::slice::from_raw_parts(b, 16)); }
    #[no_mangle] pub extern "C" fn fg_album() -> bool { crate::league::album::wanted() }
    /// Text to put on the clipboard, or null. Give it back to `fg_free`.
    #[no_mangle] pub extern "C" fn fg_copied() -> *mut c_char { crate::league::board::out().and_then(|s| CString::new(s).ok()).map_or(std::ptr::null_mut(), |s| s.into_raw()) }
    #[no_mangle] pub unsafe extern "C" fn fg_free(s: *mut c_char) { if !s.is_null() { drop(CString::from_raw(s)); } }
    #[no_mangle] pub extern "C" fn fg_paste() -> bool { crate::league::board::wanted() }
    #[no_mangle] pub unsafe extern "C" fn fg_pasted(s: *const c_char) { if !s.is_null() { crate::league::board::give(CStr::from_ptr(s).to_string_lossy().into_owned()); } }
    #[no_mangle] pub unsafe extern "C" fn fg_image(b: *const u8, n: usize) { if !b.is_null() { crate::league::album::give(std::slice::from_raw_parts(b, n).to_vec()); } }
}
