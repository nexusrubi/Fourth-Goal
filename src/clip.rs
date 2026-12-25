//! Saving a replay as a video while the game goes on: each picture is drawn out of sight, read back once it is ready, packed as H.264 on its own thread and put in an MP4 file.
use std::sync::{Arc, Mutex};
/// Pictures a second in a clip, and its size.
pub const FPS: u32 = 60;
pub const SIZE: (i32, i32) = (1920, 1080);
/// How a clip is made: its size, its pictures a second and how finely they are drawn.
#[derive(Clone, Copy, PartialEq, Debug)] pub struct Cut { pub size: (i32, i32), pub fps: u32, pub fine: usize }
impl Cut {
    /// As good as this machine can do beside the game: by the quality it runs at, and how far its picture had to shrink already.
    pub fn fit(fine: usize, shrunk: usize, rate: f32, quick: bool) -> Cut { if quick { return Cut { size: (1280, 720), fps: 60, fine: fine.min(1) }; } let c = match (fine, shrunk) { (2, 0) => Cut { size: SIZE, fps: FPS, fine: 2 }, (1 | 2, 0 | 1) => Cut { size: SIZE, fps: FPS, fine: 1 }, _ => Cut { size: (1280, 720), fps: 30, fine: 1 } }; if rate < 40.0 { Cut { fps: 30, ..c } } else { c } }
}
/// While he waits for a clip it goes as fast as the machine can: more and more pictures for each frame on the screen, as long as that still moves.
pub struct Rush { pub many: f32, t: f32, n: u32, skip: u32, worse: u32 }
impl Default for Rush { fn default() -> Rush { Rush { many: 2.0, t: 0.0, n: 0, skip: 2, worse: 0 } } }
/// Frames a second the screen keeps meanwhile.
const LIVELY: f32 = 24.0;
impl Rush {
    pub fn step(&mut self, dt: f32) -> usize {
        if self.skip > 0 { self.skip -= 1; return self.many as usize; } self.t += dt; self.n += 1;
        if self.n >= 4 && self.t >= 0.12 { let rate = self.n as f32 / self.t; if rate < LIVELY { self.many = (self.many * (rate / LIVELY).max(0.5)).max(1.0); self.worse = 6; } else if rate > LIVELY * 1.35 && self.worse == 0 { self.many = (self.many * 1.35 + 0.3).min(12.0); } self.worse = self.worse.saturating_sub(1); self.t = 0.0; self.n = 0; self.skip = 1; }
        self.many as usize
    }
}
/// How many pictures of a clip may be drawn along with each frame of the game, so the game stays as quick as it is without. Now and then it draws none for a moment, to see how quick that is.
pub struct Pace { many: f32, owed: f32, t: f32, n: u32, skip: u32, turn: u32, alone: f32 }
impl Default for Pace { fn default() -> Pace { Pace { many: 0.34, owed: 0.0, t: 0.0, n: 0, skip: 2, turn: 0, alone: 0.0 } } }
impl Pace {
    pub fn step(&mut self, dt: f32) -> usize {
        // What was drawn just before still weighs on the first frames.
        if self.skip > 0 { self.skip -= 1; } else { self.t += dt; self.n += 1; }
        if self.n >= 4 && self.t >= if self.turn % 7 == 0 { 0.16 } else { 0.30 } {
            let rate = self.n as f32 / self.t; if self.turn % 7 == 0 { self.alone = rate; } else if rate < self.alone * 0.88 { self.many = (self.many * 0.6).max(0.03); } else if rate > self.alone * 0.95 { self.many = (self.many * 1.3).min(4.0); }
            self.turn += 1; self.t = 0.0; self.n = 0; if self.turn % 7 <= 1 { self.skip = 2; }
        }
        if self.turn % 7 == 0 { return 0; } self.owed = (self.owed + self.many).min(4.0); let k = self.owed as usize; self.owed -= k as f32; k
    }
}
#[derive(Clone, PartialEq, Debug)]
pub enum State { Busy, /** Written; the phone still has to put it with the photos. */ Written, Saved, Files, /** He stopped it. */ Dropped, Failed(String) }
/// The last finished file, for the shell around the game to hand to the photo library.
static READY: Mutex<Option<(String, Arc<Mutex<State>>)>> = Mutex::new(None);
static GIVEN: Mutex<Option<Arc<Mutex<State>>>> = Mutex::new(None);
pub fn take() -> Option<String> { let (p, s) = READY.lock().unwrap().take()?; *GIVEN.lock().unwrap() = Some(s); Some(p) }
/// Whether the photo library took it. Either way the file stays in the game's own folder.
pub fn given(ok: bool) { if let Some(s) = GIVEN.lock().unwrap().take() { *s.lock().unwrap() = if ok { State::Saved } else { State::Files }; } }
#[cfg(target_arch = "wasm32")]
pub use web::Saver;
/// In a browser the page itself records its canvas and hands over the file.
#[cfg(target_arch = "wasm32")]
mod web { use super::State; use std::sync::{Arc, Mutex};
    pub struct Saver { pub state: Arc<Mutex<State>> }
    impl Saver { pub fn new() -> Saver { let ok = crate::web::clip_on(); Saver { state: Arc::new(Mutex::new(if ok { State::Busy } else { State::Failed("this browser can't record".into()) })) } }
        pub fn end(&self) { let mut s = self.state.lock().unwrap(); if *s == State::Busy { crate::web::clip_off(); *s = State::Saved; } }
        pub fn open(&self) -> bool { false }
        /// Stops it and throws away what there is.
        pub fn drop_it(&self) { let mut s = self.state.lock().unwrap(); if *s == State::Busy { crate::web::clip_drop(); *s = State::Dropped; } } }
}
#[cfg(not(target_arch = "wasm32"))]
pub use disk::{trial, write, Saver, HURRY};
#[cfg(not(target_arch = "wasm32"))]
mod disk {
use super::*; use egui_glow::glow::{self, HasContext}; use std::{collections::VecDeque, sync::{atomic::{AtomicBool, AtomicUsize, Ordering::SeqCst}, mpsc::{channel, Sender}}};
type Frame = (Vec<u8>, usize, usize);
/// Pictures under way at any time: more would only fill the memory.
const MOST: usize = if cfg!(any(target_os = "android", target_os = "ios")) { 14 } else { 24 };
#[derive(Default)]
struct Room { fb: Option<(glow::Framebuffer, glow::Renderbuffer)>, spare: Vec<glow::Buffer>, /** Read out of the picture, but not here yet, and for how many frames. */ due: VecDeque<(glow::Buffer, u32)> }
struct Way { tx: Mutex<Option<Sender<Frame>>>, busy: Arc<AtomicUsize>, last: AtomicBool, quit: AtomicBool, cut: Cut, room: Mutex<Room> }
pub struct Saver { way: Arc<Way>, pub state: Arc<Mutex<State>> }
impl Saver {
    pub fn new(cut: Cut) -> Saver {
        let (tx, rx) = channel::<Frame>(); let state = Arc::new(Mutex::new(State::Busy)); let s = state.clone(); let busy = Arc::new(AtomicUsize::new(0)); let b = busy.clone(); let way = Arc::new(Way { tx: Mutex::new(Some(tx)), busy, last: AtomicBool::new(false), quit: AtomicBool::new(false), cut, room: Default::default() }); let w = way.clone();
        std::thread::spawn(move || {
            humble(); let r = write(rx.into_iter().map(|f: Frame| { b.fetch_sub(1, SeqCst); f }).take_while(|_| !w.quit.load(SeqCst)), cut.fps); if w.quit.load(SeqCst) { return; } let r = r.and_then(|b| { let p = place()?; std::fs::write(&p, b).map_err(|e| e.to_string())?; Ok(p) });
            if w.quit.load(SeqCst) { if let Ok(p) = &r { let _ = std::fs::remove_file(p); } return; } match r { Ok(p) => { if cfg!(any(target_os = "android", target_os = "ios")) { *s.lock().unwrap() = State::Written; *READY.lock().unwrap() = Some((p, s)); } else { *s.lock().unwrap() = State::Saved; } } Err(e) => *s.lock().unwrap() = State::Failed(e) }
        });
        Saver { way, state }
    }
    /// Whether another picture may be drawn now.
    pub fn room(&self, more: usize) -> bool { self.way.busy.load(SeqCst) + more < MOST }
    pub fn lens(&self) -> Lens { self.way.busy.load(SeqCst); Lens(self.way.clone()) }
    pub fn cut(&self) -> Cut { self.way.cut }
    /// Stops it and throws away what there is.
    pub fn drop_it(&self) { let mut s = self.state.lock().unwrap(); if *s == State::Busy { self.way.quit.store(true, SeqCst); self.way.last.store(true, SeqCst); *s = State::Dropped; } }
    /// Whether the graphics card still holds something of it.
    pub fn open(&self) -> bool { self.way.tx.lock().unwrap().is_some() }
    /// The next picture is the last.
    pub fn last(&self) { self.way.last.store(true, SeqCst); }
}
/// He is watching it being made, so it may take all the room it wants.
pub static HURRY: AtomicBool = AtomicBool::new(false);
/// Sets how much this thread gets, whenever that changed.
fn urge(was: &mut Option<bool>) { let now = HURRY.load(SeqCst); if *was == Some(now) { return; } *was = Some(now); if !now { humble(); return; }
    #[cfg(windows)] unsafe { use windows_sys::Win32::System::Threading::*; SetThreadPriority(GetCurrentThread(), THREAD_PRIORITY_NORMAL); }
    #[cfg(any(target_os = "macos", target_os = "ios"))] unsafe { extern "C" { fn pthread_set_qos_class_self_np(q: u32, r: i32) -> i32; } pthread_set_qos_class_self_np(0x19, 0); }
}
/// The game comes first: this thread gets what it leaves over.
fn humble() {
    #[cfg(windows)] unsafe { use windows_sys::Win32::System::Threading::*; SetThreadPriority(GetCurrentThread(), THREAD_PRIORITY_LOWEST); }
    #[cfg(any(target_os = "macos", target_os = "ios"))] unsafe { extern "C" { fn pthread_set_qos_class_self_np(q: u32, r: i32) -> i32; } pthread_set_qos_class_self_np(0x11, 0); }
}
/// Draws a picture off the screen and sends it to be written. Reading it back waits until the graphics card is done with it, so nothing stands still for it.
pub struct Lens(Arc<Way>);
/// Where on the screen to show it as well.
pub type Onto = ([i32; 4], Option<glow::Framebuffer>);
impl Lens {
    pub unsafe fn take(&self, gl: &glow::Context, g: &mut crate::gfx::Gfx, s: &[crate::gfx::Shot], onto: Option<Onto>) {
        let (w, h) = self.0.cut.size; let long = (w * h * 4) as usize; let mut m = self.0.room.lock().unwrap(); if s.is_empty() && m.due.is_empty() && !self.0.last.load(SeqCst) && onto.is_none() { return; }
        let read = gl.get_parameter_framebuffer(glow::READ_FRAMEBUFFER_BINDING); let draw = gl.get_parameter_framebuffer(glow::DRAW_FRAMEBUFFER_BINDING); let cut = gl.is_enabled(glow::SCISSOR_TEST);
        for d in &mut m.due { d.1 += 1; }
        for s in s {
            if m.fb.is_none() { let (Ok(rb), Ok(fb)) = (gl.create_renderbuffer(), gl.create_framebuffer()) else { return }; gl.bind_renderbuffer(glow::RENDERBUFFER, Some(rb)); gl.renderbuffer_storage(glow::RENDERBUFFER, glow::RGBA8, w, h); gl.bind_framebuffer(glow::FRAMEBUFFER, Some(fb)); gl.framebuffer_renderbuffer(glow::FRAMEBUFFER, glow::COLOR_ATTACHMENT0, glow::RENDERBUFFER, Some(rb)); gl.bind_renderbuffer(glow::RENDERBUFFER, None); m.fb = Some((fb, rb)); }
            let fb = m.fb.unwrap().0; let b = match m.spare.pop() { Some(b) => b, None => { let Ok(b) = gl.create_buffer() else { break }; gl.bind_buffer(glow::PIXEL_PACK_BUFFER, Some(b)); gl.buffer_data_size(glow::PIXEL_PACK_BUFFER, long as i32, glow::STREAM_READ); gl.bind_buffer(glow::PIXEL_PACK_BUFFER, None); b } };
            g.paint(gl, s, [0, 0, w, h], Some(fb)); gl.disable(glow::SCISSOR_TEST); gl.bind_framebuffer(glow::READ_FRAMEBUFFER, Some(fb)); gl.pixel_store_i32(glow::PACK_ALIGNMENT, 4); gl.bind_buffer(glow::PIXEL_PACK_BUFFER, Some(b)); gl.read_pixels(0, 0, w, h, glow::RGBA, glow::UNSIGNED_BYTE, glow::PixelPackData::BufferOffset(0)); gl.bind_buffer(glow::PIXEL_PACK_BUFFER, None);
            m.due.push_back((b, 0)); self.0.busy.fetch_add(1, SeqCst);
        }
        // The same picture on the screen, so nothing has to be drawn twice.
        if let (Some(([x, y, ow, oh], to)), Some((fb, _))) = (onto, m.fb) { let k = (ow as f32 / w as f32).max(oh as f32 / h as f32); let (cw, ch) = ((ow as f32 / k) as i32, (oh as f32 / k) as i32); let (cx, cy) = ((w - cw) / 2, (h - ch) / 2); gl.disable(glow::SCISSOR_TEST); gl.bind_framebuffer(glow::READ_FRAMEBUFFER, Some(fb)); gl.bind_framebuffer(glow::DRAW_FRAMEBUFFER, to); gl.blit_framebuffer(cx, cy, cx + cw, cy + ch, x, y, x + ow, y + oh, glow::COLOR_BUFFER_BIT, glow::LINEAR); }
        if self.0.quit.load(SeqCst) { while let Some((b, _)) = m.due.pop_front() { m.spare.push(b); } }
        // Each once it has had two frames to arrive.
        while m.due.front().is_some_and(|d| d.1 >= 2) { let (b, _) = m.due.pop_front().unwrap(); gl.bind_buffer(glow::PIXEL_PACK_BUFFER, Some(b)); let p = gl.map_buffer_range(glow::PIXEL_PACK_BUFFER, 0, long as i32, glow::MAP_READ_BIT); let px = (!p.is_null()).then(|| std::slice::from_raw_parts(p, long).to_vec()); if px.is_some() { gl.unmap_buffer(glow::PIXEL_PACK_BUFFER); } gl.bind_buffer(glow::PIXEL_PACK_BUFFER, None); m.spare.push(b);
            match (px, &*self.0.tx.lock().unwrap()) { (Some(px), Some(t)) => { let _ = t.send((px, w as usize, h as usize)); } _ => { self.0.busy.fetch_sub(1, SeqCst); } } }
        if self.0.last.load(SeqCst) && m.due.is_empty() && self.0.tx.lock().unwrap().is_some() { self.0.tx.lock().unwrap().take(); for b in m.spare.drain(..) { gl.delete_buffer(b); } if let Some((fb, rb)) = m.fb.take() { gl.delete_framebuffer(fb); gl.delete_renderbuffer(rb); } g.cleared(gl); }
        gl.bind_framebuffer(glow::READ_FRAMEBUFFER, read); gl.bind_framebuffer(glow::DRAW_FRAMEBUFFER, draw); if cut { gl.enable(glow::SCISSOR_TEST); }
    }
}
fn place() -> Result<String, String> {
    let now = web_time::SystemTime::now().duration_since(web_time::UNIX_EPOCH).map_or(0, |d| d.as_secs());
    let d = if let Ok(d) = std::env::var("FG_CLIPS") { std::path::PathBuf::from(d) } else {
        #[cfg(any(target_os = "android", target_os = "ios"))] { std::path::PathBuf::from(std::env::var("HOME").map_err(|e| e.to_string())?).join("Documents/Clips") }
        #[cfg(not(any(target_os = "android", target_os = "ios", target_arch = "wasm32")))] { dirs::video_dir().or_else(dirs::home_dir).ok_or("No folder for videos")?.join("Fourth & Goal") } };
    std::fs::create_dir_all(&d).map_err(|e| e.to_string())?; Ok(d.join(format!("replay-{now}.mp4")).to_string_lossy().into())
}
/// Pictures in, each from its bottom row up, a whole MP4 file out. An iPhone or a Mac has a chip for it; elsewhere several cores share the work.
pub fn write(l: impl Iterator<Item = Frame>, fps: u32) -> Result<Vec<u8>, String> {
    let mut l = l.peekable(); let Some(&(_, w, h)) = l.peek() else { return Err("No pictures".into()) }; let l = l.filter(move |f| (f.1, f.2) == (w, h));
    #[cfg(any(target_os = "macos", target_os = "ios"))] if let Some(c) = super::chip::Chip::new(w, h, fps, if h > 720 { 24_000_000 } else { 10_000_000 }) { let mut film = Film::default(); let mut n = 0; let mut way = None; for (px, ..) in l { urge(&mut way); c.put(&px, n)?; n += 1; } for b in c.end()? { film.add(&b.0, b.1); } return film.done((w, h), fps); }
    #[allow(unreachable_code)] share(l, w, h, fps)
}
/// A crowd going by in full HD, to see how many pictures a second it can pack.
pub fn trial(n: usize) -> Result<(Vec<u8>, f32), String> {
    let (w, h) = (SIZE.0 as usize, SIZE.1 as usize); let wide = w + n * 2; let mut r = 7u32; let mut big = vec![0u8; wide * h * 4];
    for y in 0..h { for x in 0..wide { if x % 3 == 0 { r = r.wrapping_mul(1664525).wrapping_add(1013904223); } let v = if y > h * 2 / 3 { (r >> 24) as u8 / 2 } else { 60 + (r >> 29) as u8 + (x / 9 % 20) as u8 }; let i = (y * wide + x) * 4; big[i..i + 4].copy_from_slice(&[v, v.saturating_add(20), v / 2, 255]); } }
    let t = web_time::Instant::now(); let b = write((0..n).map(|k| { let mut p = Vec::with_capacity(w * h * 4); for y in 0..h { let i = (y * wide + k * 2) * 4; p.extend_from_slice(&big[i..i + w * 4]); } (p, w, h) }), FPS)?; Ok((b, n as f32 / t.elapsed().as_secs_f32()))
}
/// Coded pictures, one after the other.
#[derive(Default)]
struct Film { data: Vec<u8>, sizes: Vec<u32>, keys: Vec<u32>, sps: Vec<u8>, pps: Vec<u8> }
/// One picture: its pieces with their lengths in front, whether it stands alone, and what a player must know first.
type Coded = (Vec<u8>, bool, Vec<u8>, Vec<u8>);
impl Film {
    fn add(&mut self, b: &[u8], key: bool) { if b.is_empty() { return; } self.data.extend(b); self.sizes.push(b.len() as u32); if key { self.keys.push(self.sizes.len() as u32); } }
    fn done(self, size: (usize, usize), fps: u32) -> Result<Vec<u8>, String> { #[cfg(any(target_os = "macos", target_os = "ios"))] let (sps, pps) = if self.sps.is_empty() { super::chip::sets() } else { (self.sps, self.pps) }; #[cfg(not(any(target_os = "macos", target_os = "ios")))] let (sps, pps) = (self.sps, self.pps); if self.sizes.is_empty() || sps.len() < 4 { return Err("No pictures".into()); } Ok(mp4(&self.data, &self.sizes, &self.keys, &sps, &pps, size, fps)) }
}
/// The clip in short stretches, each packed by itself on its own thread and starting with a whole picture.
fn share(l: impl Iterator<Item = Frame>, w: usize, h: usize, fps: u32) -> Result<Vec<u8>, String> {
    use std::sync::mpsc::{sync_channel, Receiver, SyncSender}; const RUN: usize = if cfg!(target_os = "android") { 10 } else { 15 }; let cores = std::thread::available_parallelism().map_or(2, |n| n.get()); let many = if cfg!(target_os = "android") { (cores / 2).clamp(1, 4) } else { (cores * 2 / 3).clamp(1, 8) };
    std::thread::scope(|s| {
        let l2: Vec<(SyncSender<(Vec<u8>, bool)>, Receiver<Result<Coded, String>>)> = (0..many).map(|_| { let (tx, rx) = sync_channel::<(Vec<u8>, bool)>(RUN + 1); let (to, out) = channel(); s.spawn(move || { humble(); let r = (|| -> Result<(), String> { let mut enc = coder(if h > 720 { 24_000_000 } else { 10_000_000 }, fps)?; let mut way = None; for (px, first) in rx { urge(&mut way); if first { enc.force_intra_frame(); } let _ = to.send(Ok(code(&mut enc, &px, w, h)?)); } Ok(()) })(); if let Err(e) = r { let _ = to.send(Err(e)); } }); (tx, out) }).collect();
        let mut n = 0; for (px, ..) in l { let y = planes(&px, w, h); drop(px); if l2[n / RUN % many].0.send((y, n % RUN == 0)).is_err() { break; } n += 1; }
        let (txs, outs): (Vec<_>, Vec<_>) = l2.into_iter().unzip(); drop(txs); let mut film = Film::default(); for k in 0..n { let (b, key, sps, pps) = outs[k / RUN % many].recv().map_err(|_| "It stopped halfway".to_string())??; film.add(&b, key); if !sps.is_empty() { film.sps = sps; film.pps = pps; } } film.done((w, h), fps)
    })
}
fn coder(bits: u32, fps: u32) -> Result<openh264::encoder::Encoder, String> { use openh264::{encoder::*, OpenH264API}; Encoder::with_api_config(OpenH264API::from_source(), EncoderConfig::new().bitrate(BitRate::from_bps(bits)).qp(QpRange::new(20, 30)).max_frame_rate(FrameRate::from_hz(fps as f32)).rate_control_mode(RateControlMode::Bitrate).complexity(Complexity::Low).num_threads(1).skip_frames(false).vui(VuiConfig::bt601())).map_err(|e| e.to_string()) }
fn code(enc: &mut openh264::encoder::Encoder, y: &[u8], w: usize, h: usize) -> Result<Coded, String> {
    let (a, b) = y.split_at(w * h); let (b, c) = b.split_at(w * h / 4); let b = enc.encode(&openh264::formats::YUVSlices::new((a, b, c), (w, h), (w, w / 2, w / 2))).map_err(|e| e.to_string())?.to_vec();
    let mut o: Coded = (Vec::with_capacity(b.len() + 64), false, vec![], vec![]); for n in nals(&b) { match n[0] & 31 { 7 => o.2 = n.to_vec(), 8 => o.3 = n.to_vec(), k => { o.1 |= k == 5; o.0.extend((n.len() as u32).to_be_bytes()); o.0.extend(n); } } } Ok(o)
}
/// Turned the right way up, brightness first and then the two colors at half size.
fn planes(px: &[u8], w: usize, h: usize) -> Vec<u8> {
    let mut o = vec![0u8; w * h * 3 / 2]; let (y, c) = o.split_at_mut(w * h); let (u, v) = c.split_at_mut(w * h / 4); let row = |k: usize| &px[(h - 1 - k) * w * 4..(h - k) * w * 4];
    for (k, l) in y.chunks_exact_mut(w).enumerate() { for (o, p) in l.iter_mut().zip(row(k).chunks_exact(4)) { *o = ((66 * p[0] as i32 + 129 * p[1] as i32 + 25 * p[2] as i32 + 4224) >> 8) as u8; } }
    for (k, (u, v)) in u.chunks_exact_mut(w / 2).zip(v.chunks_exact_mut(w / 2)).enumerate() { for ((u, v), (a, b)) in u.iter_mut().zip(v.iter_mut()).zip(row(k * 2).chunks_exact(8).zip(row(k * 2 + 1).chunks_exact(8))) { let s = |i: usize| a[i] as i32 + a[i + 4] as i32 + b[i] as i32 + b[i + 4] as i32; let (r, g, bl) = (s(0), s(1), s(2)); *u = ((-38 * r - 74 * g + 112 * bl + 131584) >> 10) as u8; *v = ((112 * r - 94 * g - 18 * bl + 131584) >> 10) as u8; } } o
}
/// The pieces between the start codes.
fn nals(b: &[u8]) -> Vec<&[u8]> { let at: Vec<usize> = (0..b.len().saturating_sub(3)).filter(|&i| b[i..i + 3] == [0, 0, 1]).collect(); at.iter().enumerate().map(|(k, &i)| { let mut e = at.get(k + 1).copied().unwrap_or(b.len()); while e > i + 3 && b[e - 1] == 0 { e -= 1; } &b[i + 3..e] }).filter(|n| !n.is_empty()).collect() }
fn mp4(data: &[u8], sizes: &[u32], keys: &[u32], sps: &[u8], pps: &[u8], (w, h): (usize, usize), fps: u32) -> Vec<u8> {
    fn bx(k: &str, p: &[&[u8]]) -> Vec<u8> { let n: usize = p.iter().map(|x| x.len()).sum(); let mut o = ((n + 8) as u32).to_be_bytes().to_vec(); o.extend(k.as_bytes()); for x in p { o.extend(*x); } o }
    let be = |l: &[u32]| l.iter().flat_map(|x| x.to_be_bytes()).collect::<Vec<u8>>(); let n = sizes.len() as u32; let each = 30000 / fps; let long = n * each; let (w, h) = (w as u32, h as u32);
    let turn = be(&[0x10000, 0, 0, 0, 0x10000, 0, 0, 0, 0x40000000]);
    let ftyp = bx("ftyp", &[b"isom", &be(&[512]), b"isomiso2avc1mp41"]); let first = ftyp.len() as u32 + 8;
    let avcc = bx("avcC", &[&[1, sps[1], sps[2], sps[3], 0xff, 0xe1], &(sps.len() as u16).to_be_bytes(), sps, &[1], &(pps.len() as u16).to_be_bytes(), pps]);
    // Ordinary HD color, so it looks the same in the photo library.
    let avc1 = bx("avc1", &[&be(&[0, 1, 0, 0, 0, 0, w << 16 | h, 0x480000, 0x480000, 0]), &[0, 1], &[0; 32], &[0, 24, 0xff, 0xff], &avcc]);
    let stbl = bx("stbl", &[&bx("stsd", &[&be(&[0, 1]), &avc1]), &bx("stts", &[&be(&[0, 1, n, each])]), &bx("stss", &[&be(&[0, keys.len() as u32]), &be(keys)]), &bx("stsc", &[&be(&[0, 1, 1, n, 1])]), &bx("stsz", &[&be(&[0, 0, n]), &be(sizes)]), &bx("stco", &[&be(&[0, 1, first])])]);
    let dinf = bx("dinf", &[&bx("dref", &[&be(&[0, 1]), &bx("url ", &[&be(&[1])])])]);
    let minf = bx("minf", &[&bx("vmhd", &[&be(&[1, 0, 0])]), &dinf, &stbl]);
    let mdia = bx("mdia", &[&bx("mdhd", &[&be(&[0, 0, 0, 30000, long, 0x55c40000])]), &bx("hdlr", &[&be(&[0, 0]), b"vide", &be(&[0, 0, 0]), b"Video\0"]), &minf]);
    let tkhd = bx("tkhd", &[&be(&[3, 0, 0, 1, 0, long, 0, 0, 0, 0]), &turn, &be(&[w << 16, h << 16])]);
    let mvhd = bx("mvhd", &[&be(&[0, 0, 0, 30000, long, 0x10000, 0x1000000, 0, 0]), &turn, &be(&[0, 0, 0, 0, 0, 0, 2])]);
    let moov = bx("moov", &[&mvhd, &bx("trak", &[&tkhd, &mdia])]); [ftyp, bx("mdat", &[data]), moov].concat()
}
}

/// The video chip of an iPhone, iPad or Mac.
#[cfg(any(target_os = "macos", target_os = "ios"))]
#[allow(non_upper_case_globals, non_snake_case, clashing_extern_declarations)]
mod chip {
    use std::{ffi::c_void, ptr::{null, null_mut}, sync::Mutex}; type P = *const c_void;
    #[repr(C)] #[derive(Clone, Copy)] struct Time { value: i64, scale: i32, flags: u32, epoch: i64 }
    type Back = extern "C" fn(*mut c_void, *mut c_void, i32, u32, P);
    #[link(name = "VideoToolbox", kind = "framework")] extern "C" {
        fn VTCompressionSessionCreate(a: P, w: i32, h: i32, codec: u32, spec: P, attrs: P, data: P, back: Back, me: *mut c_void, out: *mut P) -> i32; fn VTSessionSetProperty(s: P, k: P, v: P) -> i32;
        fn VTCompressionSessionEncodeFrame(s: P, image: P, at: Time, long: Time, props: P, me: *mut c_void, flags: *mut u32) -> i32; fn VTCompressionSessionCompleteFrames(s: P, until: Time) -> i32; fn VTCompressionSessionInvalidate(s: P);
        static kVTCompressionPropertyKey_RealTime: P; static kVTCompressionPropertyKey_AllowFrameReordering: P; static kVTCompressionPropertyKey_AverageBitRate: P; static kVTCompressionPropertyKey_MaxKeyFrameInterval: P; static kVTCompressionPropertyKey_ExpectedFrameRate: P; static kVTCompressionPropertyKey_ProfileLevel: P; static kVTProfileLevel_H264_High_AutoLevel: P;
    }
    #[link(name = "CoreVideo", kind = "framework")] extern "C" { fn CVPixelBufferCreate(a: P, w: usize, h: usize, kind: u32, attrs: P, out: *mut P) -> i32; fn CVPixelBufferLockBaseAddress(b: P, f: u64) -> i32; fn CVPixelBufferUnlockBaseAddress(b: P, f: u64) -> i32; fn CVPixelBufferGetBaseAddress(b: P) -> *mut u8; fn CVPixelBufferGetBytesPerRow(b: P) -> usize; }
    #[link(name = "CoreMedia", kind = "framework")] extern "C" { fn CMSampleBufferGetDataBuffer(b: P) -> P; fn CMSampleBufferGetFormatDescription(b: P) -> P; fn CMBlockBufferGetDataLength(b: P) -> usize; fn CMBlockBufferCopyDataBytes(b: P, from: usize, n: usize, to: *mut u8) -> i32; fn CMVideoFormatDescriptionGetH264ParameterSetAtIndex(f: P, i: usize, p: *mut *const u8, n: *mut usize, count: *mut usize, head: *mut i32) -> i32; }
    #[link(name = "CoreFoundation", kind = "framework")] extern "C" { fn CFRelease(p: P); fn CFNumberCreate(a: P, kind: isize, v: *const c_void) -> P; static kCFBooleanFalse: P; }
    #[derive(Default)] struct Out { l: Vec<(Vec<u8>, bool)>, bad: i32 }
    /// What a player must know before the first picture, from the last clip packed.
    static SETS: Mutex<(Vec<u8>, Vec<u8>)> = Mutex::new((vec![], vec![]));
    pub fn sets() -> (Vec<u8>, Vec<u8>) { SETS.lock().unwrap().clone() }
    extern "C" fn came(me: *mut c_void, _: *mut c_void, bad: i32, _: u32, b: P) { unsafe {
        let Ok(mut o) = (*(me as *const Mutex<Out>)).lock() else { return }; if bad != 0 || b.is_null() { if bad != 0 { o.bad = bad; } return; } let d = CMSampleBufferGetDataBuffer(b); if d.is_null() { return; }
        let n = CMBlockBufferGetDataLength(d); let mut v = vec![0u8; n]; if CMBlockBufferCopyDataBytes(d, 0, n, v.as_mut_ptr()) != 0 { return; }
        // Its pieces come with their lengths in front already.
        let (mut i, mut key) = (0, false); while i + 5 <= n { key |= v[i + 4] & 31 == 5; i += 4 + u32::from_be_bytes([v[i], v[i + 1], v[i + 2], v[i + 3]]) as usize; }
        if o.l.is_empty() { let f = CMSampleBufferGetFormatDescription(b); let get = |k: usize| { let (mut p, mut n) = (null(), 0usize); if CMVideoFormatDescriptionGetH264ParameterSetAtIndex(f, k, &mut p, &mut n, null_mut(), null_mut()) == 0 && !p.is_null() { std::slice::from_raw_parts(p, n).to_vec() } else { vec![] } }; if let Ok(mut s) = SETS.lock() { *s = (get(0), get(1)); } }
        o.l.push((v, key));
    } }
    pub struct Chip { s: P, out: Box<Mutex<Out>>, w: usize, h: usize, fps: i32 }
    impl Chip {
        pub fn new(w: usize, h: usize, fps: u32, bits: i32) -> Option<Chip> { unsafe {
            let out: Box<Mutex<Out>> = Default::default(); let mut s = null(); if VTCompressionSessionCreate(null(), w as i32, h as i32, u32::from_be_bytes(*b"avc1"), null(), null(), null(), came, &*out as *const _ as *mut c_void, &mut s) != 0 || s.is_null() { return None; }
            let num = |k: P, v: i32| { let n = CFNumberCreate(null(), 3, &v as *const i32 as P); VTSessionSetProperty(s, k, n); CFRelease(n); };
            VTSessionSetProperty(s, kVTCompressionPropertyKey_RealTime, kCFBooleanFalse); VTSessionSetProperty(s, kVTCompressionPropertyKey_AllowFrameReordering, kCFBooleanFalse); VTSessionSetProperty(s, kVTCompressionPropertyKey_ProfileLevel, kVTProfileLevel_H264_High_AutoLevel); num(kVTCompressionPropertyKey_AverageBitRate, bits); num(kVTCompressionPropertyKey_MaxKeyFrameInterval, fps as i32); num(kVTCompressionPropertyKey_ExpectedFrameRate, fps as i32); Some(Chip { s, out, w, h, fps: fps as i32 })
        } }
        pub fn put(&self, px: &[u8], n: i64) -> Result<(), String> { unsafe {
            let (w, h) = (self.w, self.h); let mut b = null(); if CVPixelBufferCreate(null(), w, h, u32::from_be_bytes(*b"BGRA"), null(), &mut b) != 0 || b.is_null() { return Err("no room for a picture".into()); }
            CVPixelBufferLockBaseAddress(b, 0); let (to, row) = (CVPixelBufferGetBaseAddress(b), CVPixelBufferGetBytesPerRow(b)); if !to.is_null() { for y in 0..h { let o = std::slice::from_raw_parts_mut(to.add(y * row), w * 4); for (o, p) in o.chunks_exact_mut(4).zip(px[(h - 1 - y) * w * 4..(h - y) * w * 4].chunks_exact(4)) { let v = u32::from_le_bytes([p[0], p[1], p[2], p[3]]); o.copy_from_slice(&((v & 0xff00) | (v & 0xff) << 16 | (v >> 16 & 0xff) | 0xff00_0000).to_le_bytes()); } } } CVPixelBufferUnlockBaseAddress(b, 0);
            let t = |v: i64| Time { value: v, scale: self.fps, flags: 1, epoch: 0 }; let e = VTCompressionSessionEncodeFrame(self.s, b, t(n), t(1), null(), null_mut(), null_mut()); CFRelease(b); if e != 0 { return Err(format!("video chip {e}")); } Ok(())
        } }
        pub fn end(self) -> Result<Vec<(Vec<u8>, bool)>, String> { unsafe { let e = VTCompressionSessionCompleteFrames(self.s, Time { value: 0, scale: 0, flags: 0, epoch: 0 }); let o = std::mem::take(&mut *self.out.lock().unwrap()); if e != 0 || o.bad != 0 { return Err(format!("video chip {}", if e != 0 { e } else { o.bad })); } Ok(o.l) } }
    }
    impl Drop for Chip { fn drop(&mut self) { unsafe { VTCompressionSessionInvalidate(self.s); CFRelease(self.s); } } }
}

#[cfg(test)]
mod pace {
    /// The game keeps its speed while a clip is made, on a quick machine and on a slow one, and the clip still gets done.
    #[test] fn clips_leave_the_game_alone() {
        // Milliseconds for a frame of the game, for a picture of the clip, and what the screen waits for.
        for (own, film, screen) in [(4.0f32, 5.0f32, 8.33f32), (9.0, 12.0, 16.67), (15.0, 25.0, 16.67), (22.0, 60.0, 16.67), (30.0, 200.0, 16.67)] {
            let mut p = super::Pace::default(); let (mut t, mut n, mut k, mut late) = (0.0f32, 0, 0, 0.0f32); let mut dt = 0.016;
            // The graphics card is a frame behind.
            while t < 40.0 { let l = p.step(dt); let cost = own + late; late = l as f32 * film; dt = (cost.max(screen) / 1000.0).max((cost / screen).ceil() * screen / 1000.0); t += dt; n += 1; k += l; }
            let alone = 1000.0 / ((own / screen).ceil() * screen); let with = n as f32 / t; println!("alone {alone:.0}, with a clip {with:.0} frames a second, {:.1} pictures a second", k as f32 / t); assert!(with > alone * 0.80, "{with} of {alone}"); assert!(k as f32 / t > 0.5);
        }
    }
}
#[cfg(test)]
mod quick { use super::*;
    /// How long a clip of twenty seconds takes on machines that need so many milliseconds for a frame of the game and for a picture of the clip, and how many frames a second the screen keeps.
    fn run(game: f32, pic: f32, tied: bool) -> (f32, f32) { let (mut r, mut p) = (Rush::default(), Pace::default()); let (mut left, mut t, mut dt, mut n) = (1200i32, 0.0f32, 1.0 / 60.0, 0); while left > 0 && t < 600.0 { let k = (if tied { r.step(dt) } else { p.step(dt) }).min(left as usize); left -= k as i32; dt = ((if tied { 0.0 } else { game }) + pic * k as f32).max(1000.0 / 60.0) / 1000.0; t += dt; n += 1; } (t, n as f32 / t) }
    #[test] fn a_clip_is_soon_done() { for (what, game, pic) in [("new phone", 8.0, 5.0), ("older phone", 13.0, 10.0), ("computer", 4.0, 2.5)] { let (a, fa) = run(game, pic, true); let (b, fb) = run(game, pic, false); println!("{what}: watching {a:.1} s at {fa:.0} a second, playing on {b:.1} s at {fb:.0} a second"); assert!(a < 1200.0 * pic / 1000.0 * 1.6 + 2.0 && a < 20.0 && fa > 18.0); assert!(fb > 45.0, "{fb}"); } }
}
