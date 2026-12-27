//! Real recordings: the crowd, the hits and the announcer.
use std::{collections::{HashMap, VecDeque}, sync::{Arc, Mutex, OnceLock}};
use symphonia::core::{audio::SampleBuffer, codecs::DecoderOptions, io::MediaSourceStream, meta::MetadataOptions, probe::Hint};
const RATE: u32 = 44100;
type Clip = Arc<Vec<[f32; 2]>>;
static PACK: &[u8] = include_bytes!("../assets/sounds.bin");
fn index() -> &'static HashMap<&'static str, &'static [u8]> { static I: OnceLock<HashMap<&'static str, &'static [u8]>> = OnceLock::new(); I.get_or_init(|| { let n = u32::from_le_bytes(PACK[..4].try_into().unwrap()) as usize; let mut at = 4 + n; std::str::from_utf8(&PACK[4..4 + n]).unwrap().lines().map(|l| { let (k, s) = l.split_once('\t').unwrap(); let s: usize = s.parse().unwrap(); at += s; (k, &PACK[at - s..at]) }).collect() }) }
fn open(b: &'static [u8]) -> Option<Vec<[f32; 2]>> { unpack(b, "mp3") }
/// Any song, or the sound of a video.
fn unpack(b: impl AsRef<[u8]> + Send + Sync + 'static, kind: &str) -> Option<Vec<[f32; 2]>> {
    let m = MediaSourceStream::new(Box::new(std::io::Cursor::new(b)), Default::default()); let mut f = symphonia::default::get_probe().format(Hint::new().with_extension(kind), m, &Default::default(), &MetadataOptions::default()).ok()?.format; let t = f.tracks().iter().find(|t| t.codec_params.sample_rate.is_some())?.clone(); let mut d = symphonia::default::get_codecs().make(&t.codec_params, &DecoderOptions::default()).ok()?; let mut o: Vec<[f32; 2]> = vec![]; let mut rate = 44100;
    while let Ok(p) = f.next_packet() { if p.track_id() != t.id { continue; } let Ok(a) = d.decode(&p) else { continue }; let s = *a.spec(); rate = s.rate; let n = s.channels.count().max(1); let mut b = SampleBuffer::<f32>::new(a.capacity() as u64, s); b.copy_interleaved_ref(a); o.extend(b.samples().chunks_exact(n).map(|c| [c[0], c[n - 1]])); }
    if o.is_empty() { return None; } let k = rate as f64 / RATE as f64; let n = (o.len() as f64 / k) as usize; Some((0..n).map(|i| { let x = i as f64 * k; let (a, f) = (x as usize, x.fract() as f32); let (p, q) = (o[a.min(o.len() - 1)], o[(a + 1).min(o.len() - 1)]); [p[0] + (q[0] - p[0]) * f, p[1] + (q[1] - p[1]) * f] }).collect())
}
/// His own song for the dance: put in a folder of the game, never sent anywhere.
#[derive(Clone)] pub struct Own { pub clip: Clip, /** When the beat drops, in seconds. */ pub drop: f32, pub bpm: f32 }
impl Own {
    /// Where he puts it: a folder he can open on the phone or the computer.
    pub fn place(name: &str) -> Option<std::path::PathBuf> {
        if let Some(d) = std::env::var("FG_DANCE").ok().filter(|_| name == "Dance Song") { return Some(d.into()); }
        #[cfg(target_os = "ios")] { return Some(std::path::PathBuf::from(std::env::var("HOME").ok()?).join("Documents").join(name)); }
        #[cfg(any(target_os = "macos", windows, all(target_os = "linux", not(target_arch = "wasm32"))))] { return dirs::video_dir().or_else(dirs::home_dir).map(|d| d.join("Fourth & Goal").join(name)); }
        #[allow(unreachable_code)] None
    }
    pub fn find(name: &str) -> Option<Own> {
        let d = Self::place(name)?; if std::env::var("FG_SHOT").is_err() { let _ = std::fs::create_dir_all(&d); } let mut l: Vec<_> = std::fs::read_dir(d).ok()?.flatten().map(|e| e.path()).collect(); l.sort();
        for p in l { let kind = p.extension().and_then(|e| e.to_str()).unwrap_or("").to_lowercase(); if !["mp3", "m4a", "mp4", "mov", "aac"].contains(&kind.as_str()) || p.metadata().is_ok_and(|m| m.len() > 200_000_000) { continue; } let Ok(b) = std::fs::read(&p) else { continue }; let Some(c) = unpack(b, &kind) else { continue }; if c.len() < RATE as usize * 6 { continue; } let (drop, bpm) = drop_of(&c); return Some(Own { clip: Arc::new(c), drop, bpm }); } None
    }
}
/// Where the bass first comes in for good, and how fast the song goes, counted slow.
fn drop_of(c: &[[f32; 2]]) -> (f32, f32) {
    const STEP: usize = 441; let dt = STEP as f32 / RATE as f32; let k = 1.0 - (-std::f32::consts::TAU * 110.0 / RATE as f32).exp(); let (mut a, mut b) = (0.0f32, 0.0f32);
    let e: Vec<(f32, f32)> = c.chunks_exact(STEP).map(|s| { let (mut l, mut f) = (0.0, 0.0); for x in s { let x = (x[0] + x[1]) * 0.5; a += (x - a) * k; b += (a - b) * k; l += b * b; f += x * x; } ((l / STEP as f32).sqrt(), (f / STEP as f32).sqrt()) }).collect();
    let n = e.len(); let mut sum = vec![0.0f32; n + 1]; for i in 0..n { sum[i + 1] = sum[i] + e[i].0; } let mean = |a: usize, b: usize| (sum[b.min(n)] - sum[a.min(n)]) / (b.min(n).saturating_sub(a)).max(1) as f32; let s = |t: f32| (t / dt) as usize;
    let rise: Vec<f32> = (0..n.min(s(60.0))).map(|i| if i < s(1.5) || i + s(4.0) > n { 0.0 } else { mean(i, i + s(4.0)) - mean(i.saturating_sub(s(3.0)), i) }).collect(); let top = rise.iter().cloned().fold(0.0, f32::max);
    // The first real one, not the biggest, and then the kick itself.
    let first = rise.iter().position(|x| *x > top * 0.65).unwrap_or(0); let peak = (first..(first + s(1.2)).min(rise.len())).max_by(|a, b| rise[*a].total_cmp(&rise[*b])).unwrap_or(0); let loud = mean(peak, peak + s(4.0)); let hit = (peak.saturating_sub(s(0.35))..(peak + s(0.6)).min(n)).find(|&i| e[i].0 > loud * 0.5).unwrap_or(peak);
    let mut on: Vec<f32> = e.windows(2).map(|w| (w[1].1 - w[0].1).max(0.0)).collect(); let m = on.iter().sum::<f32>() / on.len().max(1) as f32; on.iter_mut().for_each(|x| *x -= m); let ac = |lag: f32| { let (i, f) = (lag as usize, lag.fract()); (0..on.len().saturating_sub(i + 1)).map(|j| on[j] * (on[j + i] * (1.0 - f) + on[j + i + 1] * f)).sum::<f32>() };
    let bpm = (0..241).map(|i| 58.0 + i as f32 * 0.125).max_by(|x, y| { let v = |b: f32| [0.5, 1.0, 2.0, 4.0, 8.0, 16.0].iter().map(|k| ac(60.0 / b / dt * k)).sum::<f32>(); v(*x).total_cmp(&v(*y)) }).unwrap_or(70.0); (hit as f32 * dt, bpm)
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
pub struct Sound { /** Practice: nobody in the stands. */ pub empty: bool, /** His own touchdown song. */ pub td: Arc<Mutex<Option<Own>>>, /** It is on for a touchdown. */ party: bool, /** Where the next song comes in, in seconds. */ skip: f32, desk: Arc<Mutex<Desk>>, have: HashMap<&'static str, Clip>, n: usize, busy: f32, song: usize, /** Asked for by name: comes before the next in line. */ ask: Option<usize>, /** Goes up with every song asked for, so one still being unpacked knows it is too late. */ turn: Arc<std::sync::atomic::AtomicUsize>, loading: Arc<Mutex<bool>>, /** A song of his own for the dance, and where it drops. */ pub own: Arc<Mutex<Option<Own>>>, /** The song that just started and how long ago. */ pub now: Option<(usize, f32)> }
/// The song itself. A page gets only its name and fetches it when it is due.
#[cfg(not(target_arch = "wasm32"))] macro_rules! song { ($n:literal) => { include_bytes!(concat!("../assets/songs/", $n, ".mp3")) } }
#[cfg(target_arch = "wasm32")] macro_rules! song { ($n:literal) => { $n.as_bytes() } }
/// Name, artist and the file. The last one is only for the dance.
pub const SONGS: &[(&str, &str, &[u8])] = &[
    ("Hip Hop Beat", "coolrealistic", song!("hip-hop-beat")),
    ("Mystery Trap Beat", "RokZRooM", song!("mystery-trap")),
    ("Platinum", "Kontraa Music", song!("platinum")),
    ("Wattage", "Kontraa Music", song!("wattage")),
    ("All Money Talk", "Kontraa Music", song!("all-money-talk")),
    ("Goat", "Kontraa Music", song!("goat")),
    ("Over Loaded", "Kontraa Music", song!("over-loaded")),
    ("Cyber Punk", "Kontraa Music", song!("cyber-punk")),
    ("Whiskey Thoughts", "Kontraa Music", song!("whiskey-thoughts")),
    ("Parasite", "Kontraa Music", song!("parasite")),
    ("Random", "Kontraa Music", song!("random")),
];
/// How many of them the menus go through.
pub const ROLL: usize = SONGS.len() - 1;
impl Sound {
    pub fn new(play: bool) -> Sound {
        let desk = Arc::new(Mutex::new(Desk { duck: 1.0, vol: [0.8, 1.0, 1.0], ..Default::default() }));
        #[cfg(target_arch = "wasm32")] if play { *WEB.lock().unwrap() = Some(desk.clone()); }
        #[cfg(not(target_arch = "wasm32"))] if play { let d = desk.clone(); std::thread::spawn(move || { if let Ok((_o, h)) = rodio::OutputStream::try_default() { if h.play_raw(rodio::source::Source::convert_samples(Out(d, VecDeque::new()))).is_ok() { loop { std::thread::park(); } } } }); }
        Sound { empty: false, desk, have: HashMap::new(), n: 0, busy: 0.0, song: 0, ask: None, turn: Default::default(), own: Default::default(), td: Default::default(), party: false, loading: Default::default(), now: None, skip: 0.0 }
    }
    fn get(&mut self, n: &str) -> Option<Clip> { let (k, b) = index().get_key_value(n)?; if let Some(c) = self.have.get(k) { return Some(c.clone()); } let c = Arc::new(open(b)?); self.have.insert(k, c.clone()); Some(c) }
    pub fn volumes(&mut self, sfx: f32, talk: f32) { let mut d = self.desk.lock().unwrap(); d.vol[0] = sfx; d.vol[1] = talk; }
    /// How loud the crowd murmurs, 0 for none.
    pub fn crowd(&mut self, k: f32) { if k > 0.0 && self.desk.lock().unwrap().bed.is_none() { let b = self.get("bed"); self.desk.lock().unwrap().bed = b; } self.desk.lock().unwrap().want = k; }
    pub fn play(&mut self, n: &str, vol: f32, side: f32) { if self.empty && matches!(n, "roar" | "cheer" | "goal") { return; } self.cut(n, vol, side, 0.0, 99.0); }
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
    pub fn start(&mut self, k: usize, from: f32) { self.ask = Some(k); self.skip = from; self.now = None; self.turn.fetch_add(1, std::sync::atomic::Ordering::SeqCst); *self.loading.lock().unwrap() = false; self.desk.lock().unwrap().tune = None; #[cfg(target_arch = "wasm32")] crate::web::next(k, from); }
    /// The song for a touchdown: his own if he put one there, else the one that goes at the same speed as the dance.
    pub fn cheer(&mut self) { self.party = true; self.start(crate::emote::SONG, crate::emote::DROP); }
    pub fn cheer_off(&mut self) { if std::mem::take(&mut self.party) { let k = self.song % ROLL; self.start(k, 0.0); } }
    /// How far the touchdown song has come.
    pub fn cheered(&self) -> Option<f32> { if !self.party { return None; } let (k, t) = self.at()?; let from = if self.td.lock().unwrap().is_some() { 0.0 } else { crate::emote::DROP }; (k == crate::emote::SONG && t >= from).then_some(t - from) }
    /// Skips to the one after this.
    pub fn skip(&mut self) { let k = self.now.map_or(0, |n| n.0); self.start((k + 1) % ROLL, 0.0); }
    /// Which song is on, and how far it has come.
    pub fn at(&self) -> Option<(usize, f32)> { let n = self.now?; #[cfg(target_arch = "wasm32")] { let t = crate::web::fgAt(); return (t >= 0.0).then_some((n.0, t)); } #[cfg(not(target_arch = "wasm32"))] self.desk.lock().unwrap().tune.as_ref().map(|t| (n.0, t.1 as f32 / RATE as f32)) }
    /// Keeps songs coming, one after another, this loud. Silence stops them where they are.
    pub fn music(&mut self, vol: f32, dt: f32) {
        #[cfg(target_arch = "wasm32")] { if let Some(n) = &mut self.now { n.1 += dt; } if let Some(k) = crate::web::song(vol) { self.now = Some((k, 0.0)); } return; }
        #[cfg(not(target_arch = "wasm32"))] { if let Some(n) = &mut self.now { n.1 += dt; } if SONGS.is_empty() { return; } let idle = { let mut d = self.desk.lock().unwrap(); d.tune_want = vol; d.tune.is_none() }; if !idle || vol <= 0.0 || std::mem::replace(&mut *self.loading.lock().unwrap(), true) { return; }
        if self.song == 0 { self.song = web_time::SystemTime::now().duration_since(web_time::UNIX_EPOCH).map_or(0, |d| d.as_secs() as usize) % ROLL; } let k = self.ask.take().unwrap_or(self.song % ROLL); if k < ROLL { self.song = k + ROLL + 1; } self.now = Some((k, 0.0)); let from = std::mem::take(&mut self.skip); let (desk, busy, turn) = (self.desk.clone(), self.loading.clone(), self.turn.clone()); let mine = turn.load(std::sync::atomic::Ordering::SeqCst); let party = self.party && k == crate::emote::SONG; let own = if party { self.td.lock().unwrap().clone() } else if k == crate::emote::SONG { self.own.lock().unwrap().clone() } else { None };
        // Unpacking a whole song takes a moment, so it happens to one side.
        std::thread::spawn(move || { let (c, from) = match own { Some(o) if party => (Some(o.clip.clone()), 0.0), Some(o) => (Some(o.clip.clone()), (o.drop - crate::emote::EARLY).max(0.0)), None => (open(SONGS[k].2).map(Arc::new), from) }; if turn.load(std::sync::atomic::Ordering::SeqCst) != mine { return; } if let Some(c) = c.filter(|c| !c.is_empty()) { desk.lock().unwrap().tune = Some({ let at = ((from * RATE as f32) as usize).min(c.len() - 1); (c, at) }); *busy.lock().unwrap() = false; } }); }
    }
    pub fn mute(&mut self, on: bool) { self.desk.lock().unwrap().off = on; }
    pub fn quiet(&self) -> bool { let d = self.desk.lock().unwrap(); d.talk.is_empty() && d.talking.is_none() }
    pub fn hush(&mut self) { let mut d = self.desk.lock().unwrap(); d.talk.clear(); d.talking = None; d.voices.clear(); d.want = 0.0; }
    /// The mix itself, for a video.
    pub fn take(&mut self, secs: f32) -> Vec<[f32; 2]> { self.busy += secs * RATE as f32; let n = self.busy as usize; self.busy -= n as f32; let mut d = self.desk.lock().unwrap(); (0..n).map(|_| d.next()).collect() }
}
#[cfg(test)]
mod t { use super::*; #[test] fn songs_play() { for (n, a, b) in SONGS { let c = open(b).unwrap(); assert!(!a.is_empty() && c.len() > 55 * 44100 && c.iter().any(|x| x[0].abs() > 0.1), "{n}"); }
        let loud = |s: &mut Sound| s.take(1.0).iter().map(|x| x[0].abs()).fold(0.0, f32::max); let mut s = Sound::new(false); let mut t = 0.0; while s.desk.lock().unwrap().tune.is_none() && t < 60.0 { s.music(0.5, 0.02); std::thread::sleep(std::time::Duration::from_millis(20)); t += 0.02; } for _ in 0..3 { s.take(1.0); } assert!(loud(&mut s) > 0.05); s.music(0.0, 0.1); for _ in 0..5 { s.take(1.0); } assert!(loud(&mut s) < 0.01); }
    /// The drop is found where it was measured by hand, in the song that comes with the game.
    #[test] fn the_drop_is_found() { let (d, b) = drop_of(&open(SONGS[crate::emote::SONG].2).unwrap()); println!("drop {d:.2} s, {b:.1} beats"); assert!((d - crate::emote::DROP).abs() < 0.06 && (b - 70.0).abs() < 0.6, "{d} {b}"); if let Ok(x) = std::env::var("FG_DANCE") { let o = Own::find("Dance Song").unwrap(); println!("{x}: {:.0} s, drop {:.2} s, {:.1} beats", o.clip.len() as f32 / RATE as f32, o.drop, o.bpm); } }
    /// A song asked for while another is still being unpacked is the one that plays.
    #[test] fn the_last_one_asked_for_plays() { let mut s = Sound::new(false); s.music(0.5, 0.02); s.start(crate::emote::SONG, crate::emote::FROM); let mut t = 0.0; while s.at().is_none() && t < 60.0 { s.music(0.5, 0.02); std::thread::sleep(std::time::Duration::from_millis(20)); t += 0.02; } std::thread::sleep(std::time::Duration::from_millis(1500)); s.music(0.5, 0.02); let (k, at) = s.at().unwrap(); assert!(k == crate::emote::SONG && at < crate::emote::DROP, "{k} {at}"); let n = s.desk.lock().unwrap().tune.as_ref().unwrap().0.len(); assert!(n < 62 * 44100); }
    /// The dance waits for its own song, which comes in just before the drop.
    #[test] fn the_dance_gets_its_song() { use crate::emote::*; let mut s = Sound::new(false); s.start(SONG, FROM); let mut t = 0.0; while s.at().is_none() && t < 60.0 { s.music(0.5, 0.02); std::thread::sleep(std::time::Duration::from_millis(20)); t += 0.02; } s.take(1.0); let (k, at) = s.at().unwrap(); assert!(k == SONG && (FROM + 0.5..DROP).contains(&at), "{k} {at}"); }
    #[test] fn every_sound_opens() { let l = index(); assert!(l.len() > 30); let k: Vec<_> = l.iter().map(|x| (*x.0, *x.1)).collect(); std::thread::scope(|s| { for c in k.chunks(k.len() / 4 + 1) { s.spawn(move || for (n, b) in c { match open(b) { Some(a) if a.len() > 3000 && a.iter().any(|x| x[0].abs() > 0.05) => {} a => println!("BAD {n} {:?}", a.map(|a| a.len())) } }); } }); let mut s = Sound::new(false); for n in ["td", "big", "wow", "tkl", "shoe", "sack", "fum"] { assert!(l.contains_key(format!("v{n}-0").as_str()), "{n}"); } s.say(&["td".into()], true); assert!(s.take(1.0).iter().any(|x| x[0].abs() > 0.1)); } }
