//! What the screen can show: how many pictures a second, which speeds to offer, and drawing without waiting for it.
use std::sync::atomic::{AtomicU32, Ordering::Relaxed};
/// As fast as the computer can.
pub const FREE: u32 = 9999;
const PHONE: bool = cfg!(any(target_os = "android", target_os = "ios"));
const FREED: bool = cfg!(any(windows, target_os = "macos"));
static HERTZ: AtomicU32 = AtomicU32::new(0);
/// Screens say 59 or 143 when they mean 60 or 144.
fn snap(n: u32) -> u32 { [60, 75, 90, 100, 120, 144, 165, 180, 240, 360, 480].into_iter().find(|t| n.abs_diff(*t) <= if *t < 200 { 2 } else { 5 }).unwrap_or(n) }
pub fn set(n: u32) { if (20..=1000).contains(&n) { HERTZ.store(snap(n), Relaxed); } }
/// 60 until the screen has been asked.
pub fn hertz() -> u32 { match HERTZ.load(Relaxed) { 0 => 60, n => n } }
/// The speeds to choose from on a screen like this.
pub fn choices(hz: u32, free: bool) -> Vec<u32> {
    let mut l: Vec<u32> = [30, 60, 90, 120, 144, 165, 240, 360].into_iter().filter(|r| *r < hz && !(cfg!(target_os = "ios") && hz % r != 0)).collect(); l.push(hz); if free { l.push(FREE); } l
}
pub fn offered() -> Vec<u32> { choices(hertz(), FREED) }
/// What a saved choice means here. The first versions kept 0, 1 and 2 for 30, 60 and 120.
pub fn speed(saved: Option<usize>, hz: u32, free: bool) -> u32 { let n = match saved { None | Some(1) => 60, Some(0) => 30, Some(2) => 120, Some(n) => n as u32 }; if n >= FREE && free { FREE } else { n.min(hz) } }
pub fn wanted(saved: Option<usize>) -> u32 { speed(saved, hertz(), FREED) }
pub fn label(n: u32) -> String { if n >= FREE { "Unlimited".into() } else { format!("{n} FPS") } }
pub fn is_phone() -> bool { PHONE }

/// Asks every monitor how fast it is, and keeps the fastest.
#[cfg(windows)]
pub fn ask() {
    use windows_sys::Win32::Graphics::Gdi::*;
    unsafe { let mut best = 0; for i in 0..16 { let mut d: DISPLAY_DEVICEW = std::mem::zeroed(); d.cb = std::mem::size_of::<DISPLAY_DEVICEW>() as u32; if EnumDisplayDevicesW(std::ptr::null(), i, &mut d, 0) == 0 { break; } if d.StateFlags & 1 == 0 { continue; }
        let mut m: DEVMODEW = std::mem::zeroed(); m.dmSize = std::mem::size_of::<DEVMODEW>() as u16; if EnumDisplaySettingsW(d.DeviceName.as_ptr(), ENUM_CURRENT_SETTINGS, &mut m) != 0 { best = best.max(m.dmDisplayFrequency); } } set(best); }
}
/// Whether each picture waits for the screen. Only while a picture is being drawn.
#[cfg(windows)]
pub fn wait(on: bool) {
    use std::ffi::c_void; #[link(name = "opengl32")] extern "system" { fn wglGetProcAddress(n: *const u8) -> *const c_void; }
    unsafe { let f = wglGetProcAddress(c"wglSwapIntervalEXT".as_ptr().cast()); if f as usize > 3 { let f: extern "system" fn(i32) -> i32 = std::mem::transmute(f); f(on as i32); } }
}
#[cfg(target_os = "macos")]
pub fn ask() {
    use std::ffi::c_void;
    #[link(name = "CoreGraphics", kind = "framework")] extern "C" { fn CGGetActiveDisplayList(most: u32, l: *mut u32, n: *mut u32) -> i32; fn CGDisplayCopyDisplayMode(d: u32) -> *mut c_void; fn CGDisplayModeGetRefreshRate(m: *mut c_void) -> f64; fn CGDisplayModeRelease(m: *mut c_void); }
    unsafe { let (mut l, mut n) = ([0u32; 16], 0u32); if CGGetActiveDisplayList(16, l.as_mut_ptr(), &mut n) != 0 { return; } let mut best = 0.0f64; for d in &l[..n.min(16) as usize] { let m = CGDisplayCopyDisplayMode(*d); if !m.is_null() { best = best.max(CGDisplayModeGetRefreshRate(m)); CGDisplayModeRelease(m); } } set(best.round() as u32); }
}
#[cfg(target_os = "macos")]
pub fn wait(on: bool) {
    use std::ffi::c_void; #[link(name = "OpenGL", kind = "framework")] extern "C" { fn CGLGetCurrentContext() -> *mut c_void; fn CGLSetParameter(c: *mut c_void, p: i32, v: *const i32) -> i32; }
    unsafe { let c = CGLGetCurrentContext(); let v = on as i32; if !c.is_null() { CGLSetParameter(c, 222, &v); } }
}
#[cfg(not(any(windows, target_os = "macos")))] pub fn ask() {}
#[cfg(not(any(windows, target_os = "macos")))] pub fn wait(_: bool) {}

#[cfg(test)] mod t { use super::*;
    #[test] fn every_screen_gets_its_own_speeds() {
        assert_eq!(choices(60, false), [30, 60]); assert_eq!(choices(120, false), [30, 60, 90, 120]); assert_eq!(choices(144, true), [30, 60, 90, 120, 144, FREE]); assert_eq!(choices(50, true), [30, 50, FREE]);
        assert_eq!((snap(59), snap(143), snap(119), snap(239), snap(85)), (60, 144, 120, 240, 85));
        // Old saves, and one brought over from a faster screen.
        assert_eq!([None, Some(0), Some(1), Some(2)].map(|s| speed(s, 240, true)), [60, 30, 60, 120]); assert_eq!((speed(Some(2), 60, false), speed(Some(144), 60, true), speed(Some(FREE as usize), 60, true), speed(Some(FREE as usize), 120, false)), (60, 60, FREE, 120));
    }
}
