//! Real recordings: the crowd, the hits and the announcer.
use std::{collections::{HashMap, VecDeque}, sync::{Arc, Mutex, OnceLock}};
use symphonia::core::{audio::SampleBuffer, codecs::DecoderOptions, io::MediaSourceStream, meta::MetadataOptions, probe::Hint};
const RATE: u32 = 44100;
type Clip = Arc<Vec<[f32; 2]>>;
static PACK: &[u8] = include_bytes!("../assets/sounds.bin");
fn index() -> &'static HashMap<&'static str, &'static [u8]> { static I: OnceLock<HashMap<&'static str, &'static [u8]>> = OnceLock::new(); I.get_or_init(|| { let n = u32::from_le_bytes(PACK[..4].try_into().unwrap()) as usize; let mut at = 4 + n; std::str::from_utf8(&PACK[4..4 + n]).unwrap().lines().map(|l| { let (k, s) = l.split_once('\t').unwrap(); let s: usize = s.parse().unwrap(); at += s; (k, &PACK[at - s..at]) }).collect() }) }
fn open(b: &'static [u8]) -> Option<Vec<[f32; 2]>> {
    let m = MediaSourceStream::new(Box::new(std::io::Cursor::new(b)), Default::default()); let mut f = symphonia::default::get_probe().format(Hint::new().with_extension("mp3"), m, &Default::default(), &MetadataOptions::default()).ok()?.format; let t = f.default_track()?.clone(); let mut d = symphonia::default::get_codecs().make(&t.codec_params, &DecoderOptions::default()).ok()?; let mut o: Vec<[f32; 2]> = vec![]; let mut rate = 44100;
    while let Ok(p) = f.next_packet() { let Ok(a) = d.decode(&p) else { continue }; let s = *a.spec(); rate = s.rate; let n = s.channels.count().max(1); let mut b = SampleBuffer::<f32>::new(a.capacity() as u64, s); b.copy_interleaved_ref(a); o.extend(b.samples().chunks_exact(n).map(|c| [c[0], c[n - 1]])); }
    if o.is_empty() { return None; } let k = rate as f64 / RATE as f64; let n = (o.len() as f64 / k) as usize; Some((0..n).map(|i| { let x = i as f64 * k; let (a, f) = (x as usize, x.fract() as f32); let (p, q) = (o[a.min(o.len() - 1)], o[(a + 1).min(o.len() - 1)]); [p[0] + (q[0] - p[0]) * f, p[1] + (q[1] - p[1]) * f] }).collect())
}
struct Voice { c: Clip, at: usize, from: usize, end: usize, vol: [f32; 2] }
/// What is sounding now.
#[derive(Default)]
struct Desk { voices: Vec<Voice>, talk: VecDeque<Clip>, talking: Option<(Clip, usize)>, gap: usize, bed: Option<Clip>, bed_at: usize, crowd: f32, want: f32, duck: f32, vol: [f32; 3], off: bool, tune: Option<(Clip, usize)>, tune_vol: f32, tune_want: f32 }
impl Desk {
    fn next(&mut self) -> [f32; 2] {
        if self.off { return [0.0; 2]; }
        let mut o = [0.0f32; 2]; self.crowd += (self.want - self.crowd) * 0.00004;
        if let Some(b) = &self.bed { let n = b.len(); let f = 44100.min(n / 3); let l = n - f; let i = self.bed_at; let mut s = b[i]; if i < f { let k = i as f32 / f as f32; let t = b[l + i]; for c in 0..2 { s[c] = s[c] * k.sqrt() + t[c] * (1.0 - k).sqrt(); } } self.bed_at = if i + 1 >= l { 0 } else { i + 1 }; for c in 0..2 { o[c] += s[c] * self.crowd * self.vol[0]; } }
        for v in &mut self.voices { let s = v.c[v.at]; let left = (v.end - v.at).min(400) as f32 / 400.0; let inn = ((v.at - v.from) as f32 / 40.0).min(1.0); for c in 0..2 { o[c] += s[c] * v.vol[c] * left * inn * self.vol[0]; } v.at += 1; } self.voices.retain(|v| v.at < v.end);
        let on = self.talking.is_some(); self.duck += (if on { 0.55 } else { 1.0 } - self.duck) * 0.0002; for c in &mut o { *c *= self.duck; }
        if self.gap > 0 { self.gap -= 1; } else if self.talking.is_none() { self.talking = self.talk.pop_front().map(|c| (c, 0)); }
        if let Some((c, i)) = &mut self.talking { let s = c[*i]; o[0] += s[0] * self.vol[1]; o[1] += s[1] * self.vol[1]; *i += 1; if *i >= c.len() { self.talking = None; self.gap = 2600; } }
        self.tune_vol += (self.tune_want - self.tune_vol) * 0.00006; let mut over = false; if let Some((c, i)) = self.tune.as_mut().filter(|_| self.tune_vol > 0.002 || self.tune_want > 0.0) { let s = c[*i]; let k = self.tune_vol * if self.talking.is_some() { 0.55 } else { 1.0 }; o[0] += s[0] * k; o[1] += s[1] * k; *i += 1; over = *i >= c.len(); } if over { self.tune = None; }
        o.map(|x| (x * self.vol[2]).tanh())
    }
}
struct Out(Arc<Mutex<Desk>>, VecDeque<f32>);
impl Iterator for Out { type Item = f32; fn next(&mut self) -> Option<f32> { if self.1.is_empty() { let mut d = self.0.lock().unwrap(); for _ in 0..256 { let s = d.next(); self.1.extend(s); } } self.1.pop_front() } }
#[cfg(not(target_arch = "wasm32"))]
impl rodio::Source for Out { fn current_frame_len(&self) -> Option<usize> { None } fn channels(&self) -> u16 { 2 } fn sample_rate(&self) -> u32 { RATE } fn total_duration(&self) -> Option<std::time::Duration> { None } }
/// The mix, for the page to pull from.
#[cfg(target_arch = "wasm32")] static WEB: Mutex<Option<Arc<Mutex<Desk>>>> = Mutex::new(None);
#[cfg(target_arch = "wasm32")] pub fn pull(n: usize) -> Vec<f32> { let d = WEB.lock().unwrap(); let Some(d) = &*d else { return vec![0.0; n * 2] }; let mut d = d.lock().unwrap(); (0..n).flat_map(|_| d.next()).collect() }
pub struct Sound { /** Where the next song comes in, in seconds. */ skip: f32, desk: Arc<Mutex<Desk>>, have: HashMap<&'static str, Clip>, n: usize, busy: f32, song: usize, loading: Arc<Mutex<bool>>, /** The song that just started and how long ago. */ pub now: Option<(usize, f32)> }
/// Name, artist and the file.
pub const SONGS: &[(&str, &str, &[u8])] = &[("Hip Hop Beat", "coolrealistic", include_bytes!("../assets/songs/hip-hop-beat.mp3")), ("Mystery Trap Beat", "RokZRooM", include_bytes!("../assets/songs/mystery-trap.mp3"))];
impl Sound {
    pub fn new(play: bool) -> Sound {
        let desk = Arc::new(Mutex::new(Desk { duck: 1.0, vol: [0.8, 1.0, 1.0], ..Default::default() }));
        #[cfg(target_arch = "wasm32")] if play { *WEB.lock().unwrap() = Some(desk.clone()); }
        #[cfg(not(target_arch = "wasm32"))] if play { let d = desk.clone(); std::thread::spawn(move || { if let Ok((_o, h)) = rodio::OutputStream::try_default() { if h.play_raw(rodio::source::Source::convert_samples(Out(d, VecDeque::new()))).is_ok() { loop { std::thread::park(); } } } }); }
        Sound { desk, have: HashMap::new(), n: 0, busy: 0.0, song: 0, loading: Default::default(), now: None, skip: 0.0 }
    }
    fn get(&mut self, n: &str) -> Option<Clip> { let (k, b) = index().get_key_value(n)?; if let Some(c) = self.have.get(k) { return Some(c.clone()); } let c = Arc::new(open(b)?); self.have.insert(k, c.clone()); Some(c) }
    pub fn volumes(&mut self, sfx: f32, talk: f32) { let mut d = self.desk.lock().unwrap(); d.vol[0] = sfx; d.vol[1] = talk; }
    /// How loud the crowd murmurs, 0 for none.
    pub fn crowd(&mut self, k: f32) { if k > 0.0 && self.desk.lock().unwrap().bed.is_none() { let b = self.get("bed"); self.desk.lock().unwrap().bed = b; } self.desk.lock().unwrap().want = k; }
    pub fn play(&mut self, n: &str, vol: f32, side: f32) { self.cut(n, vol, side, 0.0, 99.0); }
    /// Part of a recording, in seconds.
    pub fn cut(&mut self, n: &str, vol: f32, side: f32, from: f32, long: f32) { if let Some(c) = self.get(n) { let a = (from * RATE as f32) as usize; let e = (a + (long * RATE as f32) as usize).min(c.len()); if a < e { let mut d = self.desk.lock().unwrap(); if d.voices.len() < 28 { d.voices.push(Voice { at: a, from: a, end: e, vol: [vol * (1.0 - side.max(0.0) * 0.6), vol * (1.0 + side.min(0.0) * 0.6)], c }); } } } }
    /// One of a numbered set.
    pub fn any(&mut self, n: &str, of: usize, vol: f32, side: f32) { self.n += 1; let k = format!("{n}{}", self.n * 7 % of); self.play(&k, vol, side); }
    /// Says lines one after another. Over whatever is being said if `now`; otherwise only when the booth is quiet or nearly so.
    pub fn say(&mut self, lines: &[String], now: bool) {
        { let mut d = self.desk.lock().unwrap(); if now { d.talk.clear(); if d.talking.as_ref().is_some_and(|t| t.1 < t.0.len()) { d.talking = None; } d.gap = 0; } else if d.talk.len() > 1 { return; } }
        for l in lines { self.n += 1; let n = (0..9).take_while(|j| index().contains_key(format!("v{l}-{j}").as_str())).count(); if n == 0 { continue; } if let Some(c) = self.get(&format!("v{l}-{}", self.n % n)) { self.desk.lock().unwrap().talk.push_back(c); } }
    }
    /// This song next, from here. The one before it stops.
    pub fn start(&mut self, k: usize, from: f32) { self.song = SONGS.len() + k - 1; self.skip = from; self.now = None; self.desk.lock().unwrap().tune = None; #[cfg(target_arch = "wasm32")] crate::web::next(k, from); }
    /// Which song is on, and how far it has come.
    pub fn at(&self) -> Option<(usize, f32)> { let n = self.now?; #[cfg(target_arch = "wasm32")] { let t = crate::web::fgAt(); return (t >= 0.0).then_some((n.0, t)); } #[cfg(not(target_arch = "wasm32"))] self.desk.lock().unwrap().tune.as_ref().map(|t| (n.0, t.1 as f32 / RATE as f32)) }
    /// Keeps songs coming, one after another, this loud. Silence stops them where they are.
    pub fn music(&mut self, vol: f32, dt: f32) {
        #[cfg(target_arch = "wasm32")] { if let Some(n) = &mut self.now { n.1 += dt; } if let Some(k) = crate::web::song(vol) { self.now = Some((k, 0.0)); } return; }
        #[cfg(not(target_arch = "wasm32"))] { if let Some(n) = &mut self.now { n.1 += dt; } if SONGS.is_empty() { return; } let idle = { let mut d = self.desk.lock().unwrap(); d.tune_want = vol; d.tune.is_none() }; if !idle || vol <= 0.0 || std::mem::replace(&mut *self.loading.lock().unwrap(), true) { return; }
        if self.song == 0 { self.song = web_time::SystemTime::now().duration_since(web_time::UNIX_EPOCH).map_or(0, |d| d.as_secs() as usize); } self.song += 1; let k = self.song % SONGS.len(); self.now = Some((k, 0.0)); let from = std::mem::take(&mut self.skip); let (desk, busy) = (self.desk.clone(), self.loading.clone());
        // Unpacking a whole song takes a moment, so it happens to one side.
        std::thread::spawn(move || { let c = open(SONGS[k].2); if let Some(c) = c.filter(|c| !c.is_empty()) { desk.lock().unwrap().tune = Some({ let at = ((from * RATE as f32) as usize).min(c.len() - 1); (Arc::new(c), at) }); *busy.lock().unwrap() = false; } }); }
    }
    pub fn mute(&mut self, on: bool) { self.desk.lock().unwrap().off = on; }
    pub fn quiet(&self) -> bool { let d = self.desk.lock().unwrap(); d.talk.is_empty() && d.talking.is_none() }
    pub fn hush(&mut self) { let mut d = self.desk.lock().unwrap(); d.talk.clear(); d.talking = None; d.voices.clear(); d.want = 0.0; }
    /// The mix itself, for a video.
    pub fn take(&mut self, secs: f32) -> Vec<[f32; 2]> { self.busy += secs * RATE as f32; let n = self.busy as usize; self.busy -= n as f32; let mut d = self.desk.lock().unwrap(); (0..n).map(|_| d.next()).collect() }
}
#[cfg(test)]
mod t { use super::*; #[test] fn songs_play() { for (n, a, b) in SONGS { let c = open(b).unwrap(); assert!(!a.is_empty() && c.len() > 60 * 44100 && c.iter().any(|x| x[0].abs() > 0.1), "{n}"); }
        let loud = |s: &mut Sound| s.take(1.0).iter().map(|x| x[0].abs()).fold(0.0, f32::max); let mut s = Sound::new(false); let mut t = 0.0; while s.desk.lock().unwrap().tune.is_none() && t < 60.0 { s.music(0.5, 0.02); std::thread::sleep(std::time::Duration::from_millis(20)); t += 0.02; } for _ in 0..3 { s.take(1.0); } assert!(loud(&mut s) > 0.05); s.music(0.0, 0.1); for _ in 0..5 { s.take(1.0); } assert!(loud(&mut s) < 0.01); }
    /// The dance waits for its own song, which comes in just before the drop.
    #[test] fn the_dance_gets_its_song() { use crate::emote::*; let mut s = Sound::new(false); s.start(SONG, FROM); let mut t = 0.0; while s.at().is_none() && t < 60.0 { s.music(0.5, 0.02); std::thread::sleep(std::time::Duration::from_millis(20)); t += 0.02; } s.take(1.0); let (k, at) = s.at().unwrap(); assert!(k == SONG && (FROM + 0.5..DROP).contains(&at), "{k} {at}"); }
    #[test] fn every_sound_opens() { let l = index(); assert!(l.len() > 30); let k: Vec<_> = l.iter().map(|x| (*x.0, *x.1)).collect(); std::thread::scope(|s| { for c in k.chunks(k.len() / 4 + 1) { s.spawn(move || for (n, b) in c { match open(b) { Some(a) if a.len() > 3000 && a.iter().any(|x| x[0].abs() > 0.05) => {} a => println!("BAD {n} {:?}", a.map(|a| a.len())) } }); } }); let mut s = Sound::new(false); for n in ["td", "big", "wow", "tkl", "shoe", "sack", "fum"] { assert!(l.contains_key(format!("v{n}-0").as_str()), "{n}"); } s.say(&["td".into()], true); assert!(s.take(1.0).iter().any(|x| x[0].abs() > 0.1)); } }
