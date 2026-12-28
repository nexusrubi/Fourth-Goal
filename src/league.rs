//! Teams people make themselves, and franchises: a whole team run for years, with trades, signings, a salary cap and a draft.
use crate::{career::{self, STATS}, look::Look, roster::{self, Player, RATES}, teams::{self, all, base, Kit, Rgb, Team, Worn}};
use serde::{Deserialize, Serialize};
use base64::Engine;
fn mix(mut h: u32) -> u32 { h ^= h >> 15; h = h.wrapping_mul(0x2C1B_3C6D); h ^= h >> 12; h = h.wrapping_mul(0x297A_2D39); h ^ (h >> 15) }
fn dice(seed: u32, k: u32) -> f32 { (mix(seed ^ k.wrapping_mul(0x9E37_79B9)) >> 8) as f32 / 16777216.0 }
/// Colors to choose from in the team builder.
pub const PAINT: [&str; 36] = ["FFFFFF", "D9DCE0", "A5ACB4", "6B7178", "2B2E34", "101114", "FFE14A", "FFB612", "C9A24A", "8A6A34", "5A3A1E", "3A1F12", "FF8A3C", "FB4F14", "D8431F", "E0142C", "B0102A", "6E0F22", "FF7FB0", "E0358C", "A02CC8", "5B2C9C", "33175E", "1B1240", "9CD8FF", "4BA3F0", "0A6CD6", "0B3FA8", "0A2560", "071430", "7CF0C8", "12A08A", "08605A", "5AD040", "14803C", "0E4028"];
pub fn paint(i: usize) -> Rgb { teams::own(i).unwrap_or_else(|| teams::hex(PAINT[i.min(35)])) }
/// The parts of a uniform he can color, home then away.
pub const PARTS: [&str; 8] = ["Jersey", "Numbers", "Number edge", "Sleeve stripe", "Second stripe", "Pants", "Pants stripe", "Socks"];
/// A team someone made. Everyone can be played in an exhibition; one that is `on` also takes the place of one of the 32 in careers and franchises.
#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(default)]
pub struct Own { pub city: String, pub name: String, pub ab: String, pub place: String, /** Whose spot it takes. */ pub slot: usize, pub on: bool, pub shell: usize, pub mask: usize, pub band: Option<usize>, pub kits: [[usize; 8]; 2], /** How the stripes on the sleeves and pants are cut, home and away. */ pub cuts: [[usize; 2]; 2], /** Alternate, rivalry, color rush and whiteout. */ pub more: Vec<[usize; 8]>, pub more_cuts: [[usize; 2]; 4], /** The pattern in each of the six jerseys. */ pub weaves: [usize; 6], pub flip: bool,
    /** Pictures he brought in, as PNG in base64: everywhere, on the helmet, and at midfield. */ pub pics: [String; 3], /** Used where there is no picture: one of the 32. */ pub mark: usize, /** Built like this team's stadium. */ pub like: usize, pub seats: usize, pub turf: bool, pub men: Vec<Player>, /** Who was on it before everyone was swapped, to go back to. */ pub old: Vec<Player> }
impl Default for Own { fn default() -> Own { Own::new(0, 1) } }
impl Own {
    pub fn new(slot: usize, seed: u32) -> Own {
        let mut o = Own { city: "Legend City".into(), name: "Kings".into(), ab: "LGC".into(), place: "Legend Field".into(), slot, on: false, shell: 5, mask: 7, band: None, kits: [[5, 7, 0, 7, 0, 7, 5, 5], [0, 5, 7, 7, 5, 5, 7, 5]], cuts: [[0, 1]; 2], more: vec![], more_cuts: [[2, 1], [5, 4], [3, 4], [4, 4]], weaves: [0, 0, 0, 5, 0, 0], flip: false, pics: Default::default(), mark: slot, like: slot, seats: 5, turf: true, men: vec![], old: vec![] };
        if let Some(l) = roster::base().get(slot) { o.men = l.iter().enumerate().map(|(i, p)| { let (first, last) = named(seed.wrapping_add(i as u32 * 131)); let mut p = Player { first, last, tone: String::new(), ..p.clone() }; p.years = p.years.min(12); p }).collect(); } o
    }
    /// A copy of a team everyone can pick in Exhibition: its men, colors and stadium, to change as he likes.
    pub fn copy(slot: usize) -> Own {
        let b = teams::known(slot); let c = |c: Rgb| teams::OWN + c.iter().fold(0usize, |a, x| a << 8 | (x.clamp(0.0, 1.0) * 255.0).round() as usize); let kit = |k: &Kit| [k.jersey, k.num, k.edge, k.sleeve[0], k.sleeve[1], k.pants, k.stripe, k.socks].map(c); let more: Vec<&Kit> = b.more.iter().map(|w| &w.kit).collect();
        Own { city: b.city.clone(), name: b.name.clone(), ab: b.ab.clone(), place: b.place.clone(), shell: c(b.shell), mask: c(b.mask), band: b.band.map(c), kits: [kit(&b.home), kit(&b.away)], cuts: [b.home.cut, b.away.cut], more: more.iter().map(|k| kit(k)).collect(), more_cuts: std::array::from_fn(|i| more[i].cut), weaves: std::array::from_fn(|i| match i { 0 => b.home.weave, 1 => b.away.weave, i => more[i - 2].weave }), flip: b.flip, seats: c(b.seats), turf: b.turf, men: Own::squad(slot), mark: slot, like: b.like, on: false, ..Own::new(slot % 32, 1) }
    }
    /// That team's own men.
    pub fn squad(slot: usize) -> Vec<Player> { roster::known(slot).iter().map(|p| Player { own: None, ..p.clone() }).collect() }
    /// The other outfits, made from his home colors until he changes them.
    pub fn rest(&self) -> Vec<[usize; 8]> { if self.more.len() == 4 { return self.more.clone(); } let h = self.kits[0]; let far = |a: usize, b: usize| paint(a).iter().zip(paint(b)).map(|(x, y)| (x - y).abs()).sum::<f32>() > 0.8; let (a, b) = (h[0], if far(h[3], h[0]) { h[3] } else if far(h[1], h[0]) { h[1] } else { h[4] }); let n = if far(0, b) { 0 } else { 5 }; let dark = if far(5, a) { 5 } else { 29 }; let c = if far(a, dark) { a } else { b };
        vec![[b, if far(a, b) { a } else { n }, n, a, n, a, a, b], [dark, c, dark, c, dark, c, c, c], [a, b, a, b, b, a, b, a], [0, if far(a, 0) { a } else { b }, 1, 1, 0, 0, 1, 0]] }
    pub fn outfit(&self, k: usize) -> ([usize; 8], [usize; 2]) { if k < 2 { (self.kits[k], self.cuts[k]) } else { (self.rest()[k - 2], self.more_cuts[k - 2]) } }
    pub fn full(&self) -> String { format!("{} {}", self.city, self.name) }
    pub fn team(&self) -> Team {
        let b = &base()[self.slot]; let l = &base()[self.like.min(31)]; let k = |k: usize| { let (c, cuts) = self.outfit(k); let c = c.map(paint); Kit { jersey: c[0], num: c[1], edge: c[2], sleeve: [c[3], c[4]], pants: c[5], stripe: c[6], socks: c[7], cut: cuts.map(|c| c.min(5)), weave: self.weaves[k].min(8) } }; let worn = |i: usize| Worn { kit: k(i), shell: if i == 5 { [1.0; 3] } else { paint(self.shell) }, band: if i == 5 { None } else { self.band.map(paint) }, mask: paint(self.mask) };
        let pic = |i: usize| (!self.pics[i].is_empty()).then(|| base64::engine::general_purpose::STANDARD.decode(&self.pics[i]).ok()).flatten().map(kept); let main = pic(0);
        Team { ab: self.ab.clone(), city: self.city.clone(), name: self.name.clone(), conf: b.conf, div: b.div, shell: paint(self.shell), band: self.band.map(paint), mask: paint(self.mask), home: k(0), away: k(1), more: [worn(2), worn(3), worn(4), worn(5)], flip: self.flip, place: self.place.clone(), roof: l.roof, board: l.board, turf: self.turf, decks: l.decks, seats: paint(self.seats), rate: rate_of(&self.men), pics: [main, pic(1).or(main), pic(2).or(main)], mark: self.mark.min(teams::count() - 1), like: self.like.min(31), site: l.site.clone(), art: teams::known(self.mark).art, own: true, kind: 0 }
    }
}
/// A name from everyone's first and last names, shuffled.
pub fn named(seed: u32) -> (String, String) { let l = roster::pro(); let n: usize = l.iter().map(|t| t.len()).sum(); let pick = |k: u32| { let mut i = (dice(seed, k) * n as f32) as usize; for t in l { if i < t.len() { return &t[i]; } i -= t.len(); } &l[0][0] }; (pick(1).first.clone(), pick(2).last.clone()) }
/// How good a list of men is on the field, best eleven each way, in the points the results are worked out from.
pub fn strength(l: &[Player]) -> f32 {
    let mut s = 0.0; let mut w = 0.0; for (pos, n, k) in [("QB", 1, 5.0), ("RB", 1, 1.0), ("WR", 3, 1.1), ("TE", 1, 1.0), ("LT", 1, 1.0), ("LG", 1, 0.7), ("C", 1, 0.7), ("RG", 1, 0.7), ("RT", 1, 1.0), ("DE", 2, 1.4), ("DT", 2, 0.9), ("LB", 3, 0.8), ("CB", 3, 1.1), ("S", 2, 0.9)] { let mut o: Vec<u32> = l.iter().filter(|p| p.pos == pos).map(|p| p.ovr.max(45)).collect(); o.sort_by(|a, b| b.cmp(a)); for i in 0..n { s += o.get(i).copied().unwrap_or(50) as f32 * k; w += k; } } s / w }
/// The same on the scale the 32 are rated on. Fitted to them.
pub fn rate_of(l: &[Player]) -> f32 { static F: [std::sync::OnceLock<(f32, f32, f32)>; 2] = [const { std::sync::OnceLock::new() }; 2]; let (mx, my, k) = *F[teams::college() as usize].get_or_init(|| { let x: Vec<f32> = roster::base().iter().map(|t| strength(t)).collect(); let y: Vec<f32> = base().iter().map(|t| t.rate).collect(); let m = |v: &[f32]| v.iter().sum::<f32>() / v.len() as f32; let (mx, my) = (m(&x), m(&y)); let d = |v: &[f32], m: f32| (v.iter().map(|a| (a - m).powi(2)).sum::<f32>() / v.len() as f32).sqrt(); (mx, my, d(&y, my) / d(&x, mx).max(0.01)) }); my + (strength(l) - mx) * k }
/// A picture for good. The same one is only kept once.
fn kept(v: Vec<u8>) -> &'static [u8] { static K: std::sync::Mutex<Vec<&'static [u8]>> = std::sync::Mutex::new(vec![]); let mut k = K.lock().unwrap(); if let Some(o) = k.iter().find(|o| **o == v) { return o; } let v: &'static [u8] = v.leak(); k.push(v); v }
/// Puts the league together: the 32, the other teams that come with the game, then every team he made. In a season the ones that take a spot are in it, and a franchise's men are on every team. Called whenever any of it changes.
pub fn apply(owns: &[Own], f: Option<&Franchise>, season: bool) {
    let mut t: Vec<Team> = base().iter().chain(teams::more()).cloned().collect(); let mut m = roster::stock().to_vec();
    for o in owns { let k = t.len(); let team = o.team(); let men = |s: usize| roster::ranked(o.men.iter().map(|p| Player { team: s, ..p.clone() }).collect()); if season && o.on && !o.men.is_empty() { let s = o.slot.min(31); t[s] = team.clone(); m[s] = men(s); } t.push(team); m.push(men(k)); }
    if let Some(f) = f { for i in 0..32 { let l = f.squad(i, owns); if l.len() > 21 { t[i].rate = rate_of(&l); m[i] = roster::ranked(l); } } }
    teams::put(t); roster::put(m);
}
/// Where the team he made with this number is in the league.
pub fn place(k: usize) -> usize { teams::count() + k }
/// Every man that comes with the game, and a number that changes when they do.
fn stock() -> (Vec<&'static Player>, u32) { let l: Vec<&Player> = roster::pro().iter().chain(roster::base()).chain(roster::more()).flatten().collect(); let mut h = l.len() as u32; for p in &l { for b in p.last.bytes().chain(p.rates.iter().copied()) { h = (h ^ b as u32).wrapping_mul(16777619); } } (l, h) }
/// A team as text, to send to someone: everything in it, packed small. A man who comes with the game is only his number and what was changed.
pub fn pack(o: &Own) -> String { code(o, true) }
/// The same with every man written out, so it still opens after the game's own players change.
pub fn pack_whole(o: &Own) -> String { code(o, false) }
fn code(o: &Own, short: bool) -> String {
    use std::io::Write; use serde_json::{json, Value}; let (all, mark) = stock(); let mut v = json!(Own { men: vec![], old: vec![], ..o.clone() });
    let men: Vec<Value> = o.men.iter().map(|m| { let near = (0..all.len()).filter(|i| all[*i].rates == m.rates && all[*i].pos == m.pos).min_by_key(|i| (all[*i].last != m.last) as u32 * 4 + (all[*i].first != m.first) as u32 * 4 + (all[*i].tone != m.tone) as u32 * 2 + (all[*i].num != m.num) as u32 + (all[*i].pounds != m.pounds) as u32); let mut w = json!(Player { team: 0, ..m.clone() }); if let Some(i) = near.filter(|_| short) { let b = json!(Player { team: 0, ..all[i].clone() }); let w = w.as_object_mut().unwrap(); w.retain(|k, x| b.get(k) != Some(x)); w.insert("i".into(), json!(i)); } w }).collect();
    v["men"] = json!(men); v["stock"] = json!(mark); v["college"] = json!(teams::college()); let mut z = flate2::write::ZlibEncoder::new(vec![], flate2::Compression::best()); let _ = z.write_all(&serde_json::to_vec(&v).unwrap_or_default()); format!("FG1:{}!", base64::engine::general_purpose::STANDARD.encode(z.finish().unwrap_or_default()))
}
/// And back. Anything can be in there, so everything in it is checked and cut to size.
pub fn unpack(s: &str) -> Option<Own> {
    use std::io::Read; let s: String = s.chars().filter(|c| !c.is_whitespace() && *c != '`').collect(); let at = s.find("FG1:")? + 4; let s = &s[at..at + s[at..].find('!')?]; if s.len() > 12_000_000 { return None; }
    let b = base64::engine::general_purpose::STANDARD.decode(s).ok()?; let mut v = vec![]; flate2::read::ZlibDecoder::new(&b[..]).take(40_000_000).read_to_end(&mut v).ok()?; let mut v: serde_json::Value = serde_json::from_slice(&v).ok()?; let (all, mark) = stock(); let same = v.get("stock").and_then(|x| x.as_u64()) == Some(mark as u64) && v.get("college").and_then(|x| x.as_bool()) == Some(teams::college());
    if let Some(l) = v.get_mut("men").and_then(|x| x.as_array_mut()) { l.truncate(75); for m in l.iter_mut() { if let Some(i) = m.get("i").and_then(|x| x.as_u64()) { let mut b = serde_json::to_value(if same { *all.get(i as usize)? } else { return None }).ok()?; let (b2, m2) = (b.as_object_mut()?, m.as_object()?); for (k, x) in m2 { if k != "i" { b2.insert(k.clone(), x.clone()); } } *m = b; } } }
    let mut o: Own = serde_json::from_value(v).ok()?; o.old.clear();
    let cut = |s: &mut String, n: usize| *s = s.chars().filter(|c| !c.is_control()).take(n).collect(); cut(&mut o.city, 18); cut(&mut o.name, 18); cut(&mut o.ab, 4); cut(&mut o.place, 34); if o.name.is_empty() { o.name = "Team".into(); }
    let col = |c: &mut usize| if *c >= 36 && !(teams::OWN..teams::OWN * 2).contains(c) { *c = 5; }; col(&mut o.shell); col(&mut o.mask); col(&mut o.seats); if let Some(c) = &mut o.band { col(c); } for c in o.kits.iter_mut().chain(&mut o.more).flatten() { col(c); } if o.more.len() != 4 { o.more.clear(); }
    for c in o.cuts.iter_mut().chain(&mut o.more_cuts) { *c = [c[0].min(5), c[1].min(6)]; } for w in &mut o.weaves { *w = (*w).min(8); } o.slot = o.slot.min(31); o.like = o.like.min(31); o.mark = o.mark.min(teams::count() - 1); o.on = false;
    for p in &mut o.pics { if !p.is_empty() && base64::engine::general_purpose::STANDARD.decode(&p).ok().and_then(|b| image::load_from_memory(&b).ok()).is_none_or(|i| i.width() > 2048 || i.height() > 2048) { p.clear(); } }
    o.men.truncate(75); for m in &mut o.men { cut(&mut m.first, 24); cut(&mut m.last, 24); if m.last.is_empty() { m.last = "Player".into(); } if !SPOTS.contains(&m.pos.as_str()) { m.pos = "WR".into(); } if !(m.tone.len() == 6 && m.tone.bytes().all(|b| b.is_ascii_hexdigit())) { m.tone.clear(); } m.num = m.num.min(99); m.inches = m.inches.clamp(64, 84); m.pounds = m.pounds.clamp(140, 400); m.years = m.years.min(30); if m.ovr > 0 || !m.rates.is_empty() { m.ovr = m.ovr.clamp(40, 99); m.rates.resize(STATS.len() + RATES.len(), 50); } for r in &mut m.rates { *r = (*r).clamp(20, 99); } if let Some(l) = &m.own { if !l.sound() { m.own = None; } } }
    let whole = o.men.len() >= 40 && NEED.iter().all(|(p, _)| *p == "LS" || o.men.iter().any(|m| m.pos == *p)); if !whole { o.men = Own::new(o.slot, 7).men; } Some(o)
}
/// Text going to and coming from the clipboard. The page, or the phone's shell, does the carrying.
pub mod board {
    use std::sync::Mutex; static OUT: Mutex<Option<String>> = Mutex::new(None); static IN: Mutex<Option<String>> = Mutex::new(None); static ASK: Mutex<bool> = Mutex::new(false);
    pub fn copy(s: String) { *OUT.lock().unwrap() = Some(s); } pub fn out() -> Option<String> { OUT.lock().unwrap().take() }
    pub fn ask() { *ASK.lock().unwrap() = true; } pub fn wanted() -> bool { std::mem::take(&mut *ASK.lock().unwrap()) }
    /// Carries it on a computer and in a browser. Phones do it from their shell.
    #[cfg(not(any(target_os = "android", target_os = "ios", target_arch = "wasm32")))]
    pub fn carry() { thread_local! { static C: std::cell::RefCell<Option<arboard::Clipboard>> = const { std::cell::RefCell::new(None) }; } let (o, w) = (out(), wanted()); if o.is_none() && !w { return; } C.with_borrow_mut(|c| { if c.is_none() { *c = arboard::Clipboard::new().ok(); } if let (Some(c), Some(s)) = (c.as_mut(), o) { let _ = c.set_text(s); } if w { give(c.as_mut().and_then(|c| c.get_text().ok()).unwrap_or_default()); } }); }
    #[cfg(target_arch = "wasm32")] pub fn carry() { if let Some(s) = out() { crate::web::fgCopy(&s); } if wanted() { crate::web::fgPaste(); } }
    #[cfg(any(target_os = "android", target_os = "ios"))] pub fn carry() {}
    pub fn give(s: String) { *IN.lock().unwrap() = Some(s); } pub fn take() -> Option<String> { IN.lock().unwrap().take() }
}
/// His overall after a rating changed: what matters where he plays moves it.
fn worth(p: &Player) -> f32 { let b = p.best(); let mut s = 0.0; let mut w = 0.0; for (i, n) in b.iter().enumerate() { let k = 10.0 - i as f32 * 0.8; s += p.rate(n).unwrap_or(50) as f32 * k; w += k; } s / w }
pub fn set_rate(p: &mut Player, i: usize, v: u8) { p.rates.resize(STATS.len() + RATES.len(), 50); let a = worth(p); p.rates[i] = v; p.ovr = (p.ovr as f32 + (worth(p) - a) * 1.15).round().clamp(40.0, 99.0) as u32; }
/// Moves everything he is good at up or down together.
pub fn set_ovr(p: &mut Player, v: u32) { p.rates.resize(STATS.len() + RATES.len(), 50); let d = v as i32 - p.ovr as i32; for n in p.best() { if let Some(i) = STATS.iter().chain(&RATES).position(|x| x.0 == n) { p.rates[i] = (p.rates[i] as i32 + d).clamp(20, 99) as u8; } } p.ovr = v; }
/// Where rookies play, about as often as each is drafted.
const SPOTS: [&str; 26] = ["QB", "RB", "RB", "WR", "WR", "WR", "TE", "LT", "LG", "C", "RG", "RT", "DE", "DE", "DT", "DT", "LB", "LB", "LB", "CB", "CB", "S", "S", "K", "P", "LS"];
/// How many of each a team carries.
pub const NEED: [(&str, usize); 17] = [("QB", 2), ("RB", 3), ("WR", 6), ("TE", 3), ("LT", 2), ("LG", 2), ("C", 2), ("RG", 2), ("RT", 2), ("DE", 5), ("DT", 4), ("LB", 6), ("CB", 6), ("S", 4), ("K", 1), ("P", 1), ("LS", 1)];
/// A young man no one has seen play yet. The same seed is always the same man.
pub fn rookie(seed: u32) -> Player {
    let pos = SPOTS[(dice(seed, 7) * 25.99) as usize]; let (first, last) = named(seed); let r = dice(seed, 9); let ovr = (57.0 + r.powf(2.6) * 25.0) as u32;
    let l: Vec<&Player> = roster::base().iter().flatten().filter(|p| p.pos == pos && !p.rates.is_empty()).collect(); let m = l[(dice(seed, 11) * (l.len() as f32 - 0.01)) as usize]; let mut p = Player { first, last, tone: String::new(), years: 0, depth: 1, num: 1 + (dice(seed, 13) * 98.0) as u32, own: None, ..m.clone() }; set_ovr(&mut p, ovr); p
}
/// Someone under contract: who he is, and what has become of him since.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct Man { /** Which of the men there at the start, or 0 for a rookie made from the seed. */ pub id: u32, pub seed: u32, pub grow: i8, pub age: u8, /** A year, in hundreds of thousands. */ pub pay: u16, /** Years left. */ pub left: u8 }
/// What a man of this quality asks for a year.
pub fn price(p: &Player) -> u16 { let k = ((p.ovr as f32 - 58.0) / 40.0).clamp(0.0, 1.0); let w = match p.pos.as_str() { "QB" => 1.9, "WR" | "DE" | "LT" | "CB" => 1.15, "K" | "P" | "LS" => 0.25, "RB" | "TE" | "S" | "LG" | "RG" | "C" => 0.72, _ => 0.95 }; (9.0 + k.powf(2.7) * 300.0 * w) as u16 }
/// The most a team may pay in a year, in hundreds of thousands.
pub const CAP: u32 = 2800;
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Result { pub week: u32, pub foe: usize, pub home: bool, pub us: u32, pub them: u32 }
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub enum Stage { Season, /** Contracts that ran out. */ Sign, Draft }
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Franchise { /** What his men did this year, in the games he played. */ #[serde(default)] pub stats: crate::stats::Sheet, pub team: usize, pub year: u32, pub week: u32, pub table: Vec<[u32; 2]>, pub left: Vec<usize>, pub over: Option<String>, pub games: Vec<Result>, pub years: Vec<(u32, u32, u32, String)>, pub men: Vec<Vec<Man>>, /** No team. */ pub free: Vec<Man>, /** Still to be drafted, best first. */ pub class: Vec<Man>, pub stage: Stage, /** Which pick of the draft is next. */ pub pick: usize, pub order: Vec<usize>, pub took: Vec<(usize, Man)>, /** To spend on making someone better. */ pub train: u32, pub seed: u64 }
impl Franchise {
    pub fn new(team: usize, seed: u64, owns: &[Own]) -> Franchise {
        let mut f = Franchise { stats: Default::default(), team, year: 2027, week: 1, table: vec![[0; 2]; 32], left: vec![], over: None, games: vec![], years: vec![], men: vec![vec![]; 32], free: vec![], class: vec![], stage: Stage::Season, pick: 0, order: vec![], took: vec![], train: 3, seed: seed | 1 };
        for t in 0..32 { let own = owns.iter().find(|o| o.on && o.slot == t); let l: &[Player] = match own { Some(o) => &o.men, None => &roster::base()[t] }; for (i, p) in l.iter().enumerate() { let id = if own.is_some() { 1_000_000 + t as u32 * 1000 } else { 1 + t as u32 * 1000 } + i as u32; let s = f.roll() * 1e6; let left = 1 + (f.roll() * 3.99) as u8; f.men[t].push(Man { id, seed: s as u32, grow: 0, age: if teams::college() { 18 + p.years.min(3) } else { (22 + p.years).min(44) } as u8, pay: price(p), left: if teams::college() { 4 - p.years.min(3) as u8 } else { left } }); }
            // Everyone starts under the cap.
            let sum: u32 = f.men[t].iter().map(|m| m.pay as u32).sum(); if sum > CAP - 120 { let k = (CAP - 120) as f32 / sum as f32; for m in &mut f.men[t] { m.pay = (m.pay as f32 * k).max(8.0) as u16; } } }
        for _ in 0..60 { let p = f.young(); f.free.push(Man { age: if teams::college() { 18 + (p.seed % 4) as u8 } else { 23 + (p.seed % 9) as u8 }, ..p }); } f
    }
    pub fn roll(&mut self) -> f32 { self.seed ^= self.seed << 13; self.seed ^= self.seed >> 7; self.seed ^= self.seed << 17; (self.seed >> 40) as f32 / 16777216.0 }
    fn young(&mut self) -> Man { let seed = (self.roll() * 1.6e7) as u32; Man { id: 0, seed, grow: 0, age: if teams::college() { 18 } else { 21 + (seed % 3) as u8 }, pay: 9, left: 4 } }
    /// The whole of him: name, size and ratings as they are now.
    pub fn who(&self, m: &Man, owns: &[Own]) -> Player {
        let mut p = if m.id == 0 { rookie(m.seed) } else { let own = m.id >= 1_000_000; let k = m.id % 1_000_000 - !own as u32; let (t, i) = ((k / 1000) as usize, (k % 1000) as usize); let q = if own { owns.iter().find(|o| o.slot == t && o.on).or_else(|| owns.iter().find(|o| o.slot == t)).and_then(|o| o.men.get(i)) } else { roster::base().get(t).and_then(|l| l.get(i)) }; q.cloned().unwrap_or_else(|| rookie(m.seed)) };
        if m.grow != 0 { let v = (p.ovr as i32 + m.grow as i32).clamp(40, 99) as u32; set_ovr(&mut p, v); } p.years = (m.age as u32).saturating_sub(teams::word(22, 18)); p
    }
    pub fn squad(&self, t: usize, owns: &[Own]) -> Vec<Player> { self.men[t].iter().map(|m| Player { team: t, ..self.who(m, owns) }).collect() }
    pub fn paid(&self, t: usize) -> u32 { self.men[t].iter().map(|m| m.pay as u32).sum() }
    pub fn round(&self) -> String { match self.week { 1..=17 => format!("Week {}", self.week), k => career::stage(k).into() } }
    /// The next opponent, and if it is at home.
    pub fn next(&self) -> Option<(usize, bool)> { if self.over.is_some() { return None; } career::next_for(self.team, self.week, self.year, &self.left) }
    /// Plays a week, with his own score if he played it himself.
    pub fn play(&mut self, mine: Option<(u32, u32)>) {
        if self.over.is_some() { return; } let pairs = if self.week <= 17 { career::slate(self.week, self.year) } else { self.left.chunks(2).map(|c| (c[1], c[0])).collect() }; let mut through = vec![];
        for (a, h) in pairs { if a == h { through.push(a); continue; } let me = a == self.team || h == self.team; let d = (all()[h].rate - all()[a].rate) * 0.55 + 1.8; let r = [self.roll(), self.roll(), self.roll(), self.roll(), self.roll(), self.roll(), self.roll()]; let (mut x, mut y) = career::points(d, r);
            if let (true, Some((us, them))) = (me, mine) { (x, y) = if h == self.team { (them, us) } else { (us, them) }; if x == y { if h == self.team { y += 3 } else { x += 3 } } } let win = if x > y { a } else { h };
            if self.week <= 17 { self.table[win][0] += 1; self.table[a + h - win][1] += 1; } else { through.push(win); } if me { let home = h == self.team; self.games.push(Result { week: self.week, foe: a + h - self.team, home, us: if home { y } else { x }, them: if home { x } else { y } }); self.train += if mine.is_some() { 3 } else { 1 } + (win == self.team) as u32; } }
        if self.week == 17 { self.left = career::seeds(&self.table); if !self.left.contains(&self.team) { self.over = Some("Missed the playoffs".into()); } } else if self.week > 17 { let inside = self.left.contains(&self.team); self.left = through; if inside && !self.left.contains(&self.team) { self.over = Some(format!("Out in the {}", self.round().to_lowercase())); } else if self.left.len() == 1 && self.left[0] == self.team { self.over = Some("CHAMPIONS".into()); } } self.week += 1;
    }
    /// A point of training makes one man a little better. Older men take more.
    pub fn cost(&self, m: &Man, ovr: u32) -> u32 { 1 + (ovr >= 80) as u32 + (ovr >= 88) as u32 * 2 + (m.age > 29) as u32 }
    pub fn teach(&mut self, i: usize, owns: &[Own]) -> bool { let m = self.men[self.team][i]; let o = self.who(&m, owns).ovr; let c = self.cost(&m, o); if self.train < c || o >= 99 { return false; } self.train -= c; self.men[self.team][i].grow += 1; true }
    pub fn cut(&mut self, i: usize) -> bool { if self.men[self.team].len() <= 40 { return false; } let m = self.men[self.team].remove(i); self.free.insert(0, m); true }
    pub fn sign(&mut self, i: usize, owns: &[Own]) -> std::result::Result<(), &'static str> { let pay = price(&self.who(&self.free[i], owns)); if self.men[self.team].len() >= 60 { return Err("Your roster is full. Cut someone first."); } if self.paid(self.team) + pay as u32 > CAP { return Err(teams::word("Not enough room under the salary cap.", "Not enough NIL money left.")); } let m = self.free.remove(i); self.men[self.team].push(Man { pay, left: if teams::college() { 22u8.saturating_sub(m.age).max(1) } else { 2 }, ..m }); Ok(()) }
    /// What a man is worth in a trade: how good, how young, and how hard his spot is to fill.
    pub fn value(&self, m: &Man, owns: &[Own]) -> f32 { let p = self.who(m, owns); let q = ((p.ovr as f32 - 52.0).max(1.0) / 10.0).powf(3.0); let w = match p.pos.as_str() { "QB" => 2.0, "K" | "P" | "LS" => 0.15, "WR" | "DE" | "CB" | "LT" => 1.2, _ => 1.0 }; q * w * (1.0 - (m.age as f32 - 26.0).max(0.0) * 0.075).max(0.2) + 0.5 }
    /// His men for theirs. They say no if it isn't good for them.
    pub fn trade(&mut self, foe: usize, mine: &[usize], theirs: &[usize], owns: &[Own]) -> std::result::Result<(), &'static str> {
        if mine.is_empty() || theirs.is_empty() { return Err("Pick someone from each team."); } let v = |t: usize, l: &[usize]| l.iter().map(|i| self.value(&self.men[t][*i], owns)).sum::<f32>(); if v(self.team, mine) < v(foe, theirs) * 1.04 { return Err("They said no. Offer them more."); }
        let pay = |t: usize, l: &[usize]| l.iter().map(|i| self.men[t][*i].pay as u32).sum::<u32>(); if self.paid(self.team) + pay(foe, theirs) > CAP + pay(self.team, mine) { return Err(teams::word("That puts you over the salary cap.", "You don't have the NIL money for that.")); }
        let mut take = |t: usize, l: &[usize]| { let mut l = l.to_vec(); l.sort(); l.into_iter().rev().map(|i| self.men[t].remove(i)).collect::<Vec<_>>() }; let me = self.team; let (a, b) = (take(me, mine), take(foe, theirs)); self.men[foe].extend(a); self.men[me].extend(b); Ok(())
    }
    /// The season is done: everyone is a year older, better or worse for it, and contracts run down.
    pub fn finish(&mut self) {
        let r = self.table[self.team]; self.years.push((self.year, r[0], r[1], self.over.take().unwrap_or_default())); let mut order: Vec<usize> = (0..32).collect(); order.sort_by_key(|t| self.table[*t][0]); self.order = order;
        for t in 0..32 { for i in 0..self.men[t].len() { let r = self.roll(); let m = &mut self.men[t][i]; m.age += 1; m.left = m.left.saturating_sub(1); m.grow = (m.grow as i32 + if teams::college() { (r * 7.0) as i32 - 1 } else if m.age < 25 { (r * 5.0) as i32 - 1 } else if m.age < 29 { (r * 3.0) as i32 - 1 } else if m.age < 33 { (r * 3.0) as i32 - 2 } else { -(r * 4.0) as i32 }).clamp(-30, 30) as i8; } }
        // The other teams keep the ones worth keeping. The oldest stop.
        for t in 0..32 { let me = t == self.team; let l = std::mem::take(&mut self.men[t]); for m in l { let r = self.roll(); /* Seniors are gone. */ if teams::college() { if m.age < 22 { self.men[t].push(Man { left: 22 - m.age, ..m }); } continue; } if m.age > 34 && r < (m.age as f32 - 33.0) * 0.16 { continue; } if m.left == 0 && !me { if r < 0.72 { let pay = price(&rookie_or(self, &m)); self.men[t].push(Man { left: 3, pay, ..m }); } else { self.free.push(m); } } else { self.men[t].push(m); } } }
        for m in &mut self.free { if teams::college() { m.age += 1; } } let old = teams::word(34, 22); self.free.retain(|m| m.age < old); self.stage = Stage::Sign; self.class = (0..teams::word(260, 440)).map(|_| self.young()).collect(); let mut c: Vec<(u32, Man)> = self.class.iter().map(|m| (rookie(m.seed).ovr, *m)).collect(); c.sort_by_key(|x| std::cmp::Reverse(x.0)); self.class = c.into_iter().map(|x| x.1).collect();
    }
    /// Keeps a man whose contract ran out.
    pub fn keep(&mut self, i: usize, owns: &[Own]) -> bool { let m = self.men[self.team][i]; let pay = price(&self.who(&m, owns)); if self.paid(self.team) - m.pay as u32 + pay as u32 > CAP { return false; } let m = &mut self.men[self.team][i]; m.pay = pay; m.left = 3; true }
    /// Everyone not kept is free, and the draft starts.
    pub fn open_draft(&mut self) { let t = self.team; let (a, b): (Vec<Man>, Vec<Man>) = self.men[t].iter().partition(|m| m.left > 0); self.men[t] = a; self.free.extend(b); self.stage = Stage::Draft; self.pick = 0; self.took.clear(); self.others(); }
    pub fn turn(&self) -> usize { self.order[self.pick % 32] }
    /// The other teams pick until it is his turn.
    pub fn others(&mut self) { while self.stage == Stage::Draft && self.turn() != self.team { let t = self.turn(); let have: Vec<String> = self.men[t].iter().map(|m| rookie_or(self, m).pos).collect(); let best = (0..self.class.len().min(24)).max_by(|a, b| { let s = |i: usize| { let p = rookie(self.class[i].seed); let n = NEED.iter().find(|x| x.0 == p.pos).map_or(2, |x| x.1); p.ovr as f32 - i as f32 * 0.05 + (n as f32 - have.iter().filter(|h| **h == p.pos).count() as f32).clamp(-2.0, 3.0) * 1.5 }; s(*a).total_cmp(&s(*b)) }).unwrap_or(0); self.take(best); } }
    pub fn take(&mut self, i: usize) { let t = self.turn(); let m = self.class.remove(i); let pay = (90.0 / (1.0 + self.pick as f32 * 0.09)).max(9.0) as u16; let m = Man { pay, left: 4, ..m }; self.took.push((t, m)); self.men[t].push(m); self.pick += 1; if self.pick >= 32 * teams::word(7, 12) || self.class.is_empty() { self.begin(); } }
    /// The next season. Teams that are short fill up from who is left, and the rest are let go.
    fn begin(&mut self) {
        let c = std::mem::take(&mut self.class); self.free.splice(0..0, c); self.free.truncate(140);
        for t in 0..32 { let l: Vec<(Man, Player)> = self.men[t].iter().map(|m| (*m, rookie_or(self, m))).collect(); for (pos, n) in NEED { let have = l.iter().filter(|x| x.1.pos == pos).count(); let few = if t == self.team { 1.max(n / 2) } else { n }; for _ in have..few { if let Some(i) = self.free.iter().position(|m| rookie_or(self, m).pos == pos) { let m = self.free.remove(i); self.men[t].push(Man { left: if teams::college() { 22u8.saturating_sub(m.age).max(1) } else { 1 }, pay: 9, ..m }); } else { let mut s = self.young(); for _ in 0..400 { if rookie(s.seed).pos == pos { break; } s = self.young(); } self.men[t].push(Man { left: teams::word(1, 4), ..s }); } }
                if t != self.team && have > n + 1 { let mut o: Vec<&(Man, Player)> = l.iter().filter(|x| x.1.pos == pos).collect(); o.sort_by_key(|x| x.1.ovr); let drop: Vec<Man> = o[..have - n - 1].iter().map(|x| x.0).collect(); self.men[t].retain(|m| !drop.contains(m)); self.free.extend(drop); } } }
        // Down to 60 before the season: the weakest are let go, never the last at his spot.
        let t = self.team; while self.men[t].len() > 60 { let l: Vec<Player> = self.men[t].iter().map(|m| rookie_or(self, m)).collect(); let Some(i) = (0..l.len()).filter(|i| l.iter().filter(|p| p.pos == l[*i].pos).count() > 1).min_by_key(|i| l[*i].ovr) else { break }; let m = self.men[t].remove(i); self.free.push(m); }
        self.year += 1; self.week = 1; self.stats = Default::default(); self.table = vec![[0; 2]; 32]; self.left.clear(); self.games.clear(); self.over = None; self.stage = Stage::Season; self.train += 4;
    }
}
fn rookie_or(f: &Franchise, m: &Man) -> Player { if m.id >= 1_000_000 { let (t, i) = (((m.id - 1_000_000) / 1000) as usize, m.id as usize % 1000); if let Some(p) = roster::everyone().get(t).and_then(|l| l.get(i)) { return p.clone(); } } f.who(m, &[]) }
/// Gets a picture ready to be a logo: the plain color round it taken away, trimmed, and no bigger than it needs to be.
pub fn clean(b: &[u8]) -> Option<String> {
    let mut i = image::load_from_memory(b).ok()?; if i.width() > 640 || i.height() > 640 { i = i.resize(640, 640, image::imageops::FilterType::Triangle); } let mut i = i.to_rgba8(); let (w, h) = i.dimensions(); if w < 8 || h < 8 { return None; }
    let c = *i.get_pixel(0, 0); let near = |p: &image::Rgba<u8>| (0..3).all(|k| p[k].abs_diff(c[k]) < 34) && p[3] > 200; let corners = [(0, 0), (w - 1, 0), (0, h - 1), (w - 1, h - 1)];
    if corners.iter().all(|&(x, y)| near(i.get_pixel(x, y))) { let mut todo: Vec<(u32, u32)> = (0..w).flat_map(|x| [(x, 0), (x, h - 1)]).chain((0..h).flat_map(|y| [(0, y), (w - 1, y)])).collect(); while let Some((x, y)) = todo.pop() { if !near(i.get_pixel(x, y)) { continue; } i.get_pixel_mut(x, y)[3] = 0; if x > 0 { todo.push((x - 1, y)); } if y > 0 { todo.push((x, y - 1)); } if x + 1 < w { todo.push((x + 1, y)); } if y + 1 < h { todo.push((x, y + 1)); } } }
    let (mut a, mut z) = ((w, h), (0, 0)); for (x, y, p) in i.enumerate_pixels() { if p[3] > 24 { a = (a.0.min(x), a.1.min(y)); z = (z.0.max(x), z.1.max(y)); } } if z.0 <= a.0 || z.1 <= a.1 { return None; }
    let cut = image::imageops::crop_imm(&i, a.0, a.1, z.0 - a.0 + 1, z.1 - a.1 + 1).to_image(); let s = cut.width().max(cut.height()); let mut sq = image::RgbaImage::new(s, s); image::imageops::overlay(&mut sq, &cut, ((s - cut.width()) / 2) as i64, ((s - cut.height()) / 2) as i64); let out = image::imageops::resize(&sq, 256, 256, image::imageops::FilterType::CatmullRom);
    let mut v = std::io::Cursor::new(vec![]); out.write_to(&mut v, image::ImageFormat::Png).ok()?; Some(base64::engine::general_purpose::STANDARD.encode(v.into_inner()))
}
/// Asking the phone, page or computer for a picture, and where it lands.
pub mod album { use std::sync::{atomic::{AtomicBool, Ordering::Relaxed}, Mutex};
    static WANT: AtomicBool = AtomicBool::new(false); static GOT: Mutex<Option<Vec<u8>>> = Mutex::new(None);
    pub fn ask() { *GOT.lock().unwrap() = None;
        #[cfg(target_arch = "wasm32")] { crate::web::album(); }
        // A Mac only opens windows from the main thread, so there it is opened here and waited for elsewhere.
        #[cfg(target_os = "macos")] { let ask = rfd::AsyncFileDialog::new().add_filter("Pictures", &["png", "jpg", "jpeg"]).pick_file();
            std::thread::spawn(move || { struct Wake(std::thread::Thread); impl std::task::Wake for Wake { fn wake(self: std::sync::Arc<Self>) { self.0.unpark(); } }
                let w = std::sync::Arc::new(Wake(std::thread::current())).into(); let mut cx = std::task::Context::from_waker(&w); let mut ask = std::pin::pin!(ask);
                let got = loop { match std::future::Future::poll(ask.as_mut(), &mut cx) { std::task::Poll::Ready(x) => break x, _ => std::thread::park() } }; if let Some(b) = got.and_then(|f| std::fs::read(f.path()).ok()) { give(b); } }); }
        #[cfg(windows)] { std::thread::spawn(|| if let Some(p) = rfd::FileDialog::new().add_filter("Pictures", &["png", "jpg", "jpeg"]).pick_file() { if let Ok(b) = std::fs::read(p) { give(b); } }); }
        WANT.store(true, Relaxed); }
    /// The phone's shell looks here each frame and opens its photo picker.
    pub fn wanted() -> bool { WANT.swap(false, Relaxed) }
    pub fn give(b: Vec<u8>) { *GOT.lock().unwrap() = Some(b); }
    pub fn take() -> Option<Vec<u8>> { GOT.lock().unwrap().take() }
}
#[cfg(test)] mod t { use super::*;
    #[test] fn ten_years() {
        for seed in [5u64, 91] { let mut f = Franchise::new(8, seed, &[]); let sums: Vec<u32> = (0..32).map(|t| f.paid(t)).collect(); println!("pay {:?}", (sums.iter().min(), sums.iter().max())); assert!(sums.iter().all(|s| *s <= CAP)); let mut best = vec![];
            for y in 0..10 { while f.over.is_none() && f.next().is_some() || f.week <= 17 { f.play(None); } while f.over.is_none() { f.play(None); } assert_eq!(f.table.iter().map(|t| t[0]).sum::<u32>(), 272, "year {y}"); f.finish(); let l: Vec<usize> = (0..f.men[8].len()).filter(|i| f.men[8][*i].left == 0).collect(); for i in l { f.keep(i, &[]); } f.open_draft(); let mut n = 0; while f.stage == Stage::Draft { assert_eq!(f.turn(), 8); f.take(0); n += 1; if f.stage == Stage::Draft { f.others(); } } assert_eq!(n, teams::word(7, 12));
                for t in 0..32 { let s = f.squad(t, &[]); assert!(s.len() >= 40 && s.len() < 90, "{} men", s.len()); for (pos, _) in NEED.iter().filter(|n| n.0 != "LS") { assert!(s.iter().any(|p| p.pos == *pos), "team {t} has no {pos}"); } } let all: Vec<f32> = (0..32).map(|t| strength(&f.squad(t, &[]))).collect(); best.push(all.iter().sum::<f32>() / 32.0); }
            println!("league quality {best:.1?}"); assert!(best.iter().all(|b| (66.0..88.0).contains(b))); let s = serde_json::to_string(&f).unwrap(); println!("save {} KB", s.len() / 1024); assert!(s.len() < 400_000); let _: Franchise = serde_json::from_str(&s).unwrap(); }
    }
    #[test] fn trades_are_fair() { let mut f = Franchise::new(8, 5, &[]); let v = |f: &Franchise, t: usize| { let mut l: Vec<usize> = (0..f.men[t].len()).collect(); l.sort_by(|a, b| f.value(&f.men[t][*b], &[]).total_cmp(&f.value(&f.men[t][*a], &[]))); l }; let (a, b) = (v(&f, 8), v(&f, 3)); assert!(f.trade(3, &[*a.last().unwrap()], &[b[0]], &[]).is_err()); let n = f.men[8].len(); assert!(f.trade(3, &[a[0]], &[*b.last().unwrap()], &[]).is_ok()); assert_eq!(f.men[8].len(), n); }
    #[test] fn a_picture_becomes_a_logo() { let mut i = image::RgbImage::from_pixel(300, 200, image::Rgb([255, 255, 255])); for y in 60..140 { for x in 100..220 { i.put_pixel(x, y, image::Rgb([200, 20, 30])); } } let mut v = std::io::Cursor::new(vec![]); i.write_to(&mut v, image::ImageFormat::Png).unwrap(); let s = clean(&v.into_inner()).unwrap(); let b = base64::engine::general_purpose::STANDARD.decode(s).unwrap(); let o = image::load_from_memory(&b).unwrap().to_rgba8(); assert_eq!(o.dimensions(), (256, 256)); assert!(o.get_pixel(128, 128)[3] == 255 && o.get_pixel(128, 4)[3] == 0 && o.get_pixel(3, 128)[0] > 180); assert!(clean(b"no picture").is_none()); }
    #[test] fn my_team_joins() { let mut o = Own::new(4, 77); o.name = "Testers".into(); let t = o.team(); assert_eq!(t.full(), "Legend City Testers"); assert!((rate_of(&o.men) - base()[4].rate).abs() < 14.0); let mut p = o.men[0].clone(); let was = p.ovr; set_ovr(&mut p, 99); assert!(p.ovr == 99 && was < 99); let s = serde_json::to_string(&o).unwrap(); let b: Own = serde_json::from_str(&s).unwrap(); assert_eq!(b.men.len(), o.men.len()); let _ = Look::default(); }
    #[test] fn his_teams_are_added() {
        for c in [false, true] { teams::set_college(c); let n = teams::count(); assert_eq!(n, if c { 120 } else { 32 }); let owns: Vec<Own> = (0..40).map(|i| Own { on: i == 3, name: format!("Kings {i}"), slot: 5, ..Own::new(5, i) }).collect();
            apply(&owns, None, false); assert_eq!(all().len(), n + 40); assert_eq!(roster::everyone().len(), n + 40); for i in 0..32 { assert_eq!(all()[i].name, base()[i].name); } for k in 0..40 { assert_eq!(all()[place(k)].name, owns[k].name); assert!(roster::everyone()[place(k)].len() > 40); }
            for i in 0..n { assert!(roster::everyone()[i].len() > 40, "{i}"); assert!(!teams::logo(i, 0).is_empty(), "{i}"); assert!(image::load_from_memory(teams::logo(i, 1)).is_ok(), "{i}"); assert!(roster::at(i, "QB", 0).is_some()); }
            apply(&owns, None, true); assert_eq!(all()[5].name, "Kings 3"); assert_eq!(all()[6].name, base()[6].name); } teams::set_college(false); apply(&[], None, false);
    }
    #[test] fn codes_go_and_come_back() {
        for c in [false, true] { teams::set_college(c); for t in [2, teams::count() - 1] { let mut o = Own::copy(t); o.men[3].first = "Test".into(); o.men[4].rates[2] = 77; o.men[5].num = 88; o.old = o.men.clone(); let s = pack(&o); println!("{} letters", s.len()); assert!(s.len() < 5000); let b = unpack(&format!("here you go:\n{s}\nthanks")).unwrap(); let z = |l: &[Player]| l.iter().map(|m| Player { team: 0, ..m.clone() }).collect::<Vec<_>>(); for (x, y) in z(&b.men).iter().zip(z(&o.men)) { assert_eq!(*x, y); } assert_eq!(b.men.len(), o.men.len()); assert_eq!((b.kits, b.shell, &b.name), (o.kits, o.shell, &o.name)); assert!(b.old.is_empty());
            // Written out in full, with pictures, it opens even when the game's own players are others, and the server takes it.
            { use std::io::{Read, Write}; let mut p = image::RgbaImage::new(256, 256); let mut n = 7u32; for q in p.pixels_mut() { n = n.wrapping_mul(1664525).wrapping_add(1013904223); *q = image::Rgba([(n >> 24) as u8 & 0xe0, (n >> 16) as u8 & 0xe0, 40, 255]); } let mut v = std::io::Cursor::new(vec![]); p.write_to(&mut v, image::ImageFormat::Png).unwrap(); let mut o = Own::copy(t); o.pics[0] = base64::engine::general_purpose::STANDARD.encode(v.into_inner()); let s = pack_whole(&o); println!("whole: {} letters, one busy picture {}", s.len(), o.pics[0].len()); let mut v = vec![]; flate2::read::ZlibDecoder::new(&base64::engine::general_purpose::STANDARD.decode(&s[4..s.len() - 1]).unwrap()[..]).read_to_end(&mut v).unwrap(); let mut v: serde_json::Value = serde_json::from_slice(&v).unwrap(); v["stock"] = 1.into(); let mut z = flate2::write::ZlibEncoder::new(vec![], Default::default()); z.write_all(v.to_string().as_bytes()).unwrap(); let b = unpack(&format!("FG1:{}!", base64::engine::general_purpose::STANDARD.encode(z.finish().unwrap()))).unwrap(); assert_eq!(b.men.len(), o.men.len()); for (x, y) in b.men.iter().zip(&o.men) { assert_eq!((&x.last, &x.rates, x.num), (&y.last, &y.rates, y.num)); } }
            // Cut off, or changed on the way.
            for k in (0..s.len()).step_by(97) { assert!(unpack(&s[..k]).is_none()); let mut x = s.clone().into_bytes(); x[k] = b'A'; let _ = unpack(&String::from_utf8(x).unwrap()); } } }
        let o = Own::new(3, 9); println!("made up: {} letters", pack(&o).len()); let z = |v: serde_json::Value| { use std::io::Write; let mut z = flate2::write::ZlibEncoder::new(vec![], Default::default()); z.write_all(v.to_string().as_bytes()).unwrap(); format!("FG1:{}!", base64::engine::general_purpose::STANDARD.encode(z.finish().unwrap())) }; teams::set_college(false);
        let mut v = serde_json::json!(o); v["slot"] = 99999.into(); v["mark"] = 99999.into(); v["shell"] = (1u64 << 40).into(); v["city"] = "x".repeat(9000).into(); v["men"][0]["pos"] = "??".into(); v["men"][0]["rates"] = serde_json::json!([255]); v["men"][1]["own"] = serde_json::json!(Look { hair: 900, ..Default::default() }); let b = unpack(&z(v)).unwrap(); assert!(b.slot < 32 && b.mark < 32 && b.city.len() <= 18 && b.men[1].own.is_none()); let _ = b.team(); for m in &b.men { let _ = m.look(); }
        assert!(unpack("hello").is_none() && unpack("FG1:").is_none() && unpack(&z(serde_json::json!([1, 2]))).is_none());
    }
}
