//! Runs the phone shell without a phone: an OpenGL ES 3 picture in memory, driven by pretend fingers.
//! cargo run --example phone -- OUT_DIR
use fourthgoal::mobile::*;
use std::{ffi::{c_char, c_void, CString}, ptr::null_mut};
extern "C" { fn dlopen(n: *const c_char, f: i32) -> *mut c_void; fn dlsym(h: *mut c_void, n: *const c_char) -> *mut c_void; }
type P = *mut c_void;
fn main() { unsafe {
    let out = std::env::args().nth(1).unwrap_or(".".into()); let lib = dlopen(c"libEGL.so.1".as_ptr(), 2); assert!(!lib.is_null(), "no EGL");
    let f = |n: &str| { let n = CString::new(n).unwrap(); let p = dlsym(lib, n.as_ptr()); assert!(!p.is_null(), "{n:?}"); p };
    let get: extern "C" fn(*const c_char) -> *const c_void = std::mem::transmute(f("eglGetProcAddress")); let plat: extern "C" fn(u32, P, *const isize) -> P = std::mem::transmute(f("eglGetPlatformDisplay"));
    let init: extern "C" fn(P, *mut i32, *mut i32) -> u32 = std::mem::transmute(f("eglInitialize")); let bind: extern "C" fn(u32) -> u32 = std::mem::transmute(f("eglBindAPI")); let pick: extern "C" fn(P, *const i32, *mut P, i32, *mut i32) -> u32 = std::mem::transmute(f("eglChooseConfig"));
    let surf: extern "C" fn(P, P, *const i32) -> P = std::mem::transmute(f("eglCreatePbufferSurface")); let make: extern "C" fn(P, P, P, *const i32) -> P = std::mem::transmute(f("eglCreateContext")); let cur: extern "C" fn(P, P, P, P) -> u32 = std::mem::transmute(f("eglMakeCurrent"));
    let (w, h) = (1000i32, 462i32); let d = plat(0x31DD, null_mut(), null_mut()); assert_eq!(init(d, null_mut(), null_mut()), 1); bind(0x30A0);
    let (mut c, mut n) = (null_mut(), 0); assert_eq!(pick(d, [0x3033, 1, 0x3040, 0x40, 0x3024, 8, 0x3023, 8, 0x3022, 8, 0x3021, 8, 0x3038].as_ptr(), &mut c, 1, &mut n), 1); assert!(n > 0);
    let s = surf(d, c, [0x3057, w, 0x3056, h, 0x3038].as_ptr()); let x = make(d, c, null_mut(), [0x3098, 3, 0x3038].as_ptr()); assert!(!x.is_null()); assert_eq!(cur(d, s, s, x), 1);
    let load = |n: &str| { let n = CString::new(n).unwrap(); get(n.as_ptr()) };
    fourthgoal::play::PASS.store(true, std::sync::atomic::Ordering::Relaxed); start(load); step(0.04); let k = h as f32 / 393.0; resize(w as f32, h as f32, k, [59.0 * k, 0.0, 59.0 * k, 21.0 * k]);
    let read: extern "C" fn(i32, i32, i32, i32, u32, u32, P) = std::mem::transmute(get(c"glReadPixels".as_ptr())); let err: extern "C" fn() -> u32 = std::mem::transmute(get(c"glGetError".as_ptr()));
    let snap = |name: &str| { let mut b = vec![0u8; (w * h * 4) as usize]; read(0, 0, w, h, 0x1908, 0x1401, b.as_mut_ptr().cast()); let mut i = image::RgbaImage::from_raw(w as u32, h as u32, b).unwrap(); image::imageops::flip_vertical_in_place(&mut i); image::DynamicImage::from(i).to_rgb8().save(format!("{out}/{name}.png")).unwrap(); println!("{name}: gl error {:#x}", err()); };
    let run = |secs: f32| { for _ in 0..(secs * 25.0).ceil() as i32 { frame(); } };
    // Points on a 1200x720 board, from the left, right or middle and the bottom, as the game places things.
    let u = h as f32 * (393.0 - 21.0) / 393.0 / 720.0; let u = u.min((w as f32 - 118.0 * k) / 1200.0); let bottom = h as f32 - 21.0 * k; let right = w as f32 - 59.0 * k; let mid = w as f32 / 2.0; let left = 59.0 * k;
    let tap = |id: u64, x: f32, y: f32| { touch(0, id, x, y); frame(); frame(); touch(2, id, x, y); frame(); };
    run(1.2); snap("0-legend"); run(4.0); snap("0-menu");
    tap(1, left + 200.0 * u, 262.0 * u); run(1.5); snap("1-teams"); let side = (44.0 * u).max((right - left) * 0.038); tap(1, right - side - 115.0 * u, bottom - 41.0 * u); run(2.0); snap("1-intro"); run(6.4); snap("1-plays"); tap(1, mid - 440.0 * u, 250.0 * u); run(0.4); snap("2-set"); run(2.6); snap("3-call");
    // One thumb steers while the other calls for the ball, then goes after it.
    touch(0, 5, left + 150.0 * u, bottom - 150.0 * u); frame(); touch(1, 5, left + 160.0 * u, bottom - 200.0 * u); tap(6, right - 100.0 * u, bottom - 100.0 * u); touch(2, 5, left, bottom);
    for k in 0..5 { run(0.36); snap(&format!("4-air-{k}")); } tap(6, right - 235.0 * u, bottom - 95.0 * u); run(0.5); snap("5-after");
    pause(); run(0.2); snap("6-paused");
    // The surface goes and comes back.
    start(load); run(0.3); snap("7-back"); tap(1, mid, (h as f32 - 21.0 * k) / 2.0); run(0.6); snap("8-resumed");
} }
