//! Saving a replay as a video while the game goes on: each picture is drawn out of sight, read back once it is ready, packed as H.264 on its own thread and put in an MP4 file.
use std::sync::{Arc, Mutex};
/// Pictures a second in a clip, and its size.
pub const FPS: u32 = 60;
pub const SIZE: (i32, i32) = (1920, 1080);
#[derive(Clone, PartialEq, Debug)]
pub enum State { Busy, /** Written; the phone still has to put it with the photos. */ Written, Saved, Files, Failed(String) }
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
        pub fn end(&self) { let mut s = self.state.lock().unwrap(); if *s == State::Busy { crate::web::clip_off(); *s = State::Saved; } } }
}
#[cfg(not(target_arch = "wasm32"))]
pub use disk::{write, Saver};
#[cfg(not(target_arch = "wasm32"))]
mod disk {
use super::*; use egui_glow::glow::{self, HasContext}; use std::{collections::VecDeque, sync::{atomic::{AtomicBool, AtomicUsize, Ordering::SeqCst}, mpsc::{channel, Sender}}};
type Frame = (Vec<u8>, usize, usize);
/// Pictures under way at any time: more would only fill the memory.
const MOST: usize = 5;
#[derive(Default)]
struct Room { fb: Option<(glow::Framebuffer, glow::Renderbuffer)>, spare: Vec<glow::Buffer>, /** Read out of the picture, but not here yet, and for how many frames. */ due: VecDeque<(glow::Buffer, u32)> }
struct Way { tx: Mutex<Option<Sender<Frame>>>, busy: Arc<AtomicUsize>, last: AtomicBool, room: Mutex<Room> }
pub struct Saver { way: Arc<Way>, pub state: Arc<Mutex<State>> }
impl Saver {
    pub fn new() -> Saver {
        let (tx, rx) = channel::<Frame>(); let state = Arc::new(Mutex::new(State::Busy)); let s = state.clone(); let busy = Arc::new(AtomicUsize::new(0)); let b = busy.clone();
        std::thread::spawn(move || {
            humble(); let r = write(rx.into_iter().map(|f: Frame| { b.fetch_sub(1, SeqCst); f })).and_then(|b| { let p = place()?; std::fs::write(&p, b).map_err(|e| e.to_string())?; Ok(p) });
            match r { Ok(p) => { if cfg!(any(target_os = "android", target_os = "ios")) { *s.lock().unwrap() = State::Written; *READY.lock().unwrap() = Some((p, s)); } else { *s.lock().unwrap() = State::Saved; } } Err(e) => *s.lock().unwrap() = State::Failed(e) }
        });
        Saver { way: Arc::new(Way { tx: Mutex::new(Some(tx)), busy, last: AtomicBool::new(false), room: Default::default() }), state }
    }
    /// Whether another picture may be drawn now.
    pub fn room(&self) -> bool { self.way.busy.load(SeqCst) < MOST }
    pub fn lens(&self) -> Lens { self.way.busy.load(SeqCst); Lens(self.way.clone()) }
    /// The next picture is the last.
    pub fn last(&self) { self.way.last.store(true, SeqCst); }
}
/// The game comes first: this thread gets what it leaves over.
fn humble() {
    #[cfg(windows)] unsafe { use windows_sys::Win32::System::Threading::*; SetThreadPriority(GetCurrentThread(), THREAD_PRIORITY_BELOW_NORMAL); }
    #[cfg(any(target_os = "macos", target_os = "ios"))] unsafe { extern "C" { fn pthread_set_qos_class_self_np(q: u32, r: i32) -> i32; } pthread_set_qos_class_self_np(0x11, 0); }
}
/// Draws a picture off the screen and sends it to be written. Reading it back waits until the graphics card is done with it, so nothing stands still for it.
pub struct Lens(Arc<Way>);
impl Lens {
    pub unsafe fn take(&self, gl: &glow::Context, g: &mut crate::gfx::Gfx, s: Option<&crate::gfx::Shot>) {
        let (w, h) = SIZE; let long = (w * h * 4) as usize; let mut m = self.0.room.lock().unwrap(); if s.is_none() && m.due.is_empty() && !self.0.last.load(SeqCst) { return; }
        let read = gl.get_parameter_framebuffer(glow::READ_FRAMEBUFFER_BINDING); let draw = gl.get_parameter_framebuffer(glow::DRAW_FRAMEBUFFER_BINDING); let cut = gl.is_enabled(glow::SCISSOR_TEST);
        for d in &mut m.due { d.1 += 1; }
        if let Some(s) = s {
            if m.fb.is_none() { let (Ok(rb), Ok(fb)) = (gl.create_renderbuffer(), gl.create_framebuffer()) else { return }; gl.bind_renderbuffer(glow::RENDERBUFFER, Some(rb)); gl.renderbuffer_storage(glow::RENDERBUFFER, glow::RGBA8, w, h); gl.bind_framebuffer(glow::FRAMEBUFFER, Some(fb)); gl.framebuffer_renderbuffer(glow::FRAMEBUFFER, glow::COLOR_ATTACHMENT0, glow::RENDERBUFFER, Some(rb)); gl.bind_renderbuffer(glow::RENDERBUFFER, None); m.fb = Some((fb, rb)); }
            let fb = m.fb.unwrap().0; let b = match m.spare.pop() { Some(b) => b, None => { let Ok(b) = gl.create_buffer() else { return }; gl.bind_buffer(glow::PIXEL_PACK_BUFFER, Some(b)); gl.buffer_data_size(glow::PIXEL_PACK_BUFFER, long as i32, glow::STREAM_READ); gl.bind_buffer(glow::PIXEL_PACK_BUFFER, None); b } };
            g.paint(gl, s, [0, 0, w, h], Some(fb)); gl.disable(glow::SCISSOR_TEST); gl.bind_framebuffer(glow::READ_FRAMEBUFFER, Some(fb)); gl.pixel_store_i32(glow::PACK_ALIGNMENT, 4); gl.bind_buffer(glow::PIXEL_PACK_BUFFER, Some(b)); gl.read_pixels(0, 0, w, h, glow::RGBA, glow::UNSIGNED_BYTE, glow::PixelPackData::BufferOffset(0)); gl.bind_buffer(glow::PIXEL_PACK_BUFFER, None);
            m.due.push_back((b, 0)); self.0.busy.fetch_add(1, SeqCst);
        }
        // One a frame, once it has had two frames to arrive.
        if m.due.front().is_some_and(|d| d.1 >= 2) { let (b, _) = m.due.pop_front().unwrap(); gl.bind_buffer(glow::PIXEL_PACK_BUFFER, Some(b)); let p = gl.map_buffer_range(glow::PIXEL_PACK_BUFFER, 0, long as i32, glow::MAP_READ_BIT); let px = (!p.is_null()).then(|| std::slice::from_raw_parts(p, long).to_vec()); if px.is_some() { gl.unmap_buffer(glow::PIXEL_PACK_BUFFER); } gl.bind_buffer(glow::PIXEL_PACK_BUFFER, None); m.spare.push(b);
            match (px, &*self.0.tx.lock().unwrap()) { (Some(px), Some(t)) => { let _ = t.send((px, w as usize, h as usize)); } _ => { self.0.busy.fetch_sub(1, SeqCst); } } }
        if self.0.last.load(SeqCst) && m.due.is_empty() { self.0.tx.lock().unwrap().take(); for b in m.spare.drain(..) { gl.delete_buffer(b); } if let Some((fb, rb)) = m.fb.take() { gl.delete_framebuffer(fb); gl.delete_renderbuffer(rb); } }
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
/// 60 pictures a second in, each from its bottom row up, a whole MP4 file out.
pub fn write(l: impl Iterator<Item = Frame>) -> Result<Vec<u8>, String> {
    use openh264::{encoder::*, formats::{RgbaSliceU8, YUVBuffer}, OpenH264API};
    let mut enc = Encoder::with_api_config(OpenH264API::from_source(), EncoderConfig::new().bitrate(BitRate::from_bps(32_000_000)).qp(QpRange::new(17, 27)).max_frame_rate(FrameRate::from_hz(FPS as f32)).rate_control_mode(RateControlMode::Bitrate).skip_frames(false).vui(VuiConfig::bt601())).map_err(|e| e.to_string())?;
    let (mut data, mut sizes, mut keys, mut sps, mut pps, mut size) = (vec![], vec![], vec![], vec![], vec![], (0, 0));
    for (px, w, h) in l {
        if size == (0, 0) { size = (w, h); } if size != (w, h) { continue; }
        let mut up = Vec::with_capacity(px.len()); for l in px.chunks_exact(w * 4).rev() { up.extend_from_slice(l); }
        let b = enc.encode(&YUVBuffer::from_rgb_source(RgbaSliceU8::new(&up, (w, h)))).map_err(|e| e.to_string())?.to_vec(); let from = data.len(); let mut key = false;
        for n in nals(&b) { match n[0] & 31 { 7 => sps = n.to_vec(), 8 => pps = n.to_vec(), k => { key |= k == 5; data.extend((n.len() as u32).to_be_bytes()); data.extend(n); } } }
        if data.len() > from { sizes.push((data.len() - from) as u32); if key { keys.push(sizes.len() as u32); } }
    }
    if sizes.is_empty() || sps.len() < 4 { return Err("No pictures".into()); } Ok(mp4(&data, &sizes, &keys, &sps, &pps, size))
}
/// The pieces between the start codes.
fn nals(b: &[u8]) -> Vec<&[u8]> { let at: Vec<usize> = (0..b.len().saturating_sub(3)).filter(|&i| b[i..i + 3] == [0, 0, 1]).collect(); at.iter().enumerate().map(|(k, &i)| { let mut e = at.get(k + 1).copied().unwrap_or(b.len()); while e > i + 3 && b[e - 1] == 0 { e -= 1; } &b[i + 3..e] }).filter(|n| !n.is_empty()).collect() }
fn mp4(data: &[u8], sizes: &[u32], keys: &[u32], sps: &[u8], pps: &[u8], (w, h): (usize, usize)) -> Vec<u8> {
    fn bx(k: &str, p: &[&[u8]]) -> Vec<u8> { let n: usize = p.iter().map(|x| x.len()).sum(); let mut o = ((n + 8) as u32).to_be_bytes().to_vec(); o.extend(k.as_bytes()); for x in p { o.extend(*x); } o }
    let be = |l: &[u32]| l.iter().flat_map(|x| x.to_be_bytes()).collect::<Vec<u8>>(); let n = sizes.len() as u32; let each = 30000 / FPS; let long = n * each; let (w, h) = (w as u32, h as u32);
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
