//! Saving a replay as a video: each picture is read back as it is drawn, packed as H.264 and put in an MP4 file.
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
use super::*; use egui_glow::glow::{self, HasContext}; use std::sync::mpsc::{sync_channel, SyncSender};
type Frame = (Vec<u8>, usize, usize);
pub struct Saver { to: Arc<Mutex<Option<SyncSender<Frame>>>>, pub state: Arc<Mutex<State>> }
impl Saver {
    pub fn new() -> Saver {
        let (tx, rx) = sync_channel::<Frame>(3); let state = Arc::new(Mutex::new(State::Busy)); let s = state.clone();
        std::thread::spawn(move || {
            let r = write(rx.into_iter()).and_then(|b| { let p = place()?; std::fs::write(&p, b).map_err(|e| e.to_string())?; Ok(p) });
            match r { Ok(p) => { if cfg!(any(target_os = "android", target_os = "ios")) { *s.lock().unwrap() = State::Written; *READY.lock().unwrap() = Some((p, s)); } else { *s.lock().unwrap() = State::Saved; } } Err(e) => *s.lock().unwrap() = State::Failed(e) }
        });
        Saver { to: Arc::new(Mutex::new(Some(tx))), state }
    }
    pub fn lens(&self) -> Lens { Lens(self.to.clone()) }
    /// That was the last picture.
    pub fn end(&self) { self.to.lock().unwrap().take(); }
}
/// Draws a picture off the screen, sends it to be written, and shows it.
pub struct Lens(Arc<Mutex<Option<SyncSender<Frame>>>>);
impl Lens {
    pub unsafe fn take(&self, gl: &glow::Context, g: &mut crate::gfx::Gfx, s: &crate::gfx::Shot, v: [i32; 4], screen: Option<glow::Framebuffer>) {
        let (w, h) = SIZE; let read = gl.get_parameter_framebuffer(glow::READ_FRAMEBUFFER_BINDING); let cut = gl.is_enabled(glow::SCISSOR_TEST);
        let (Ok(rb), Ok(fb)) = (gl.create_renderbuffer(), gl.create_framebuffer()) else { return }; gl.bind_renderbuffer(glow::RENDERBUFFER, Some(rb)); gl.renderbuffer_storage(glow::RENDERBUFFER, glow::RGBA8, w, h);
        gl.bind_framebuffer(glow::FRAMEBUFFER, Some(fb)); gl.framebuffer_renderbuffer(glow::FRAMEBUFFER, glow::COLOR_ATTACHMENT0, glow::RENDERBUFFER, Some(rb));
        g.paint(gl, s, [0, 0, w, h], Some(fb)); gl.disable(glow::SCISSOR_TEST);
        let mut px = vec![0u8; (w * h * 4) as usize]; gl.bind_framebuffer(glow::READ_FRAMEBUFFER, Some(fb)); gl.pixel_store_i32(glow::PACK_ALIGNMENT, 4); gl.read_pixels(0, 0, w, h, glow::RGBA, glow::UNSIGNED_BYTE, glow::PixelPackData::Slice(Some(&mut px)));
        // As much of it as fits the shape of the screen.
        let k = (w as f32 / v[2].max(1) as f32).min(h as f32 / v[3].max(1) as f32); let (a, b) = ((v[2] as f32 * k) as i32, (v[3] as f32 * k) as i32); let (x, y) = ((w - a) / 2, (h - b) / 2);
        gl.bind_framebuffer(glow::DRAW_FRAMEBUFFER, screen); gl.blit_framebuffer(x, y, x + a, y + b, v[0], v[1], v[0] + v[2], v[1] + v[3], glow::COLOR_BUFFER_BIT, glow::LINEAR);
        gl.bind_framebuffer(glow::READ_FRAMEBUFFER, read); gl.bind_renderbuffer(glow::RENDERBUFFER, None); gl.delete_framebuffer(fb); gl.delete_renderbuffer(rb); if cut { gl.enable(glow::SCISSOR_TEST); }
        let row = w as usize * 4; let mut out = Vec::with_capacity(px.len()); for l in px.chunks_exact(row).rev() { out.extend_from_slice(l); }
        if let Some(t) = &*self.0.lock().unwrap() { let _ = t.send((out, w as usize, h as usize)); }
    }
}
fn place() -> Result<String, String> {
    let now = web_time::SystemTime::now().duration_since(web_time::UNIX_EPOCH).map_or(0, |d| d.as_secs());
    let d = if let Ok(d) = std::env::var("FG_CLIPS") { std::path::PathBuf::from(d) } else {
        #[cfg(any(target_os = "android", target_os = "ios"))] { std::path::PathBuf::from(std::env::var("HOME").map_err(|e| e.to_string())?).join("Documents/Clips") }
        #[cfg(not(any(target_os = "android", target_os = "ios", target_arch = "wasm32")))] { dirs::video_dir().or_else(dirs::home_dir).ok_or("No folder for videos")?.join("Fourth & Goal") } };
    std::fs::create_dir_all(&d).map_err(|e| e.to_string())?; Ok(d.join(format!("replay-{now}.mp4")).to_string_lossy().into())
}
/// 60 pictures a second in, a whole MP4 file out.
pub fn write(l: impl Iterator<Item = Frame>) -> Result<Vec<u8>, String> {
    use openh264::{encoder::*, formats::{RgbaSliceU8, YUVBuffer}, OpenH264API};
    let mut enc = Encoder::with_api_config(OpenH264API::from_source(), EncoderConfig::new().bitrate(BitRate::from_bps(32_000_000)).qp(QpRange::new(17, 27)).max_frame_rate(FrameRate::from_hz(FPS as f32)).rate_control_mode(RateControlMode::Bitrate).skip_frames(false).vui(VuiConfig::bt601())).map_err(|e| e.to_string())?;
    let (mut data, mut sizes, mut keys, mut sps, mut pps, mut size) = (vec![], vec![], vec![], vec![], vec![], (0, 0));
    for (px, w, h) in l {
        if size == (0, 0) { size = (w, h); } if size != (w, h) { continue; }
        let b = enc.encode(&YUVBuffer::from_rgb_source(RgbaSliceU8::new(&px, (w, h)))).map_err(|e| e.to_string())?.to_vec(); let from = data.len(); let mut key = false;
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
