//! The clips folder: plays he kept, inside the game. Each is the play itself and not a video, so he can walk round it again and send it to his phone later.
use crate::{app::{App, Screen}, body::{Pose, Rig, NB}, look::{Dress, SLOTS}, office::roller, replay::{About, Still, Tape}, screens::{button, edge, unit}, teams::all, ui::*};
use egui::{pos2, vec2, Align2, Color32, Rect, Stroke, Ui};
use glam::{Quat, Vec3};
use serde::{Deserialize, Serialize};
use std::io::{Read, Write};
const W: Color32 = Color32::WHITE;
const CARD: Color32 = Color32::from_rgb(19, 20, 28);
const MARK: &[u8; 4] = b"FGC1";
/// A turn is kept in steps of this part of a whole one.
const FINE: f32 = 8192.0;
#[derive(Clone, Serialize, Deserialize)]
struct Cast { col: Vec<[f32; 4]>, hide: i32, num: u32, name: Vec<i32>, logo: usize, flags: [bool; 3], hair: i32, buff: f32, brace: i32, helm: [usize; 2], size: (f32, f32) }
/// What the list shows, and all a play needs besides how everyone moved.
#[derive(Clone, Serialize, Deserialize)]
pub struct Head { pub teams: [String; 2], pub pts: [u32; 2], pub say: String, pub when: u64, pub college: bool, open: bool, time: f32, key: Option<(f32, u8)>, turned: bool, lines: (f32, f32), cast: Vec<Cast>, stills: usize }
fn put(out: &mut Vec<u8>, v: i32) { let mut z = ((v << 1) ^ (v >> 31)) as u32; while z >= 128 { out.push(z as u8 | 128); z >>= 7; } out.push(z as u8); }
fn get(b: &[u8], at: &mut usize) -> Option<i32> { let (mut z, mut s) = (0u32, 0); loop { let x = *b.get(*at)?; *at += 1; z |= ((x & 127) as u32) << s; if x < 128 { break; } s += 7; if s > 28 { return None; } } Some((z >> 1) as i32 ^ -((z & 1) as i32)) }
/// Every number as how far it is from the same one a picture earlier: mostly nothing at all.
fn row(rig: &Rig, s: &Still) -> Vec<i32> {
    let mut l = vec![]; let turn = |l: &mut Vec<i32>, q: Quat| l.extend(q.to_array().map(|x| (x * FINE).round() as i32)); let spot = |l: &mut Vec<i32>, p: Vec3| l.extend(p.to_array().map(|x| (x * 2000.0).round() as i32));
    for m in &s.men { spot(&mut l, m.at[0]); for b in 0..NB { let u = rig.bones[b].up; turn(&mut l, if u == usize::MAX { m.rot[b] } else { m.rot[u].inverse() * m.rot[b] }); } } spot(&mut l, s.ball.0); turn(&mut l, s.ball.1); l
}
fn unrow(rig: &Rig, l: &[i32], cast: &[Cast]) -> Still {
    let spot = |l: &[i32]| Vec3::new(l[0] as f32, l[1] as f32, l[2] as f32) / 2000.0; let turn = |l: &[i32]| Quat::from_xyzw(l[0] as f32, l[1] as f32, l[2] as f32, l[3] as f32); let turn = |l: &[i32]| { let q = turn(l); if q.length_squared() > 1.0 { q.normalize() } else { Quat::IDENTITY } }; let each = 3 + NB * 4;
    let men = cast.iter().enumerate().map(|(i, c)| { let m = &l[i * each..]; let mut rot = [Quat::IDENTITY; NB]; for b in 0..NB { let q = turn(&m[3 + b * 4..]); let u = rig.bones[b].up; rot[b] = if u == usize::MAX { q } else { (rot[u] * q).normalize() }; } rig.place(spot(m), &rot, c.size.0) }).collect::<Vec<Pose>>();
    let b = &l[cast.len() * each..]; Still { men, ball: (spot(b), turn(&b[3..])) }
}
/// The play as a file.
pub fn pack(rig: &Rig, t: &Tape, a: &About, say: &str, when: u64) -> Option<Vec<u8>> {
    let cast = t.cast.iter().map(|(d, tall, heft)| Cast { col: d.col.to_vec(), hide: d.hide, num: d.num, name: d.name.to_vec(), logo: d.logo, flags: [d.flip, d.band, d.open], hair: d.hair, buff: d.buff, brace: d.brace, helm: d.helm, size: (*tall, *heft) }).collect();
    let (from, to) = t.kept(); let l = &t.stills[from..to]; let key = t.key.map(|k| ((k.0 - from as f32 * crate::replay::STEP).max(0.0), k.1));
    let h = Head { teams: a.teams.map(|k| all()[k].ab.clone()), pts: a.pts, say: say.into(), when, college: crate::teams::college(), open: a.open, time: a.time, key, turned: t.turned, lines: t.lines, cast, stills: l.len() };
    let mut body = vec![]; let mut was: Vec<i32> = vec![]; for s in l { let mut now = row(rig, s); /* A turn and its opposite are the same: whichever is nearer to the last one. */ let men = s.men.len(); let each = 3 + NB * 4; if !was.is_empty() { let mut near = |i: usize| { if (0..4).map(|k| now[i + k] as i64 * was[i + k] as i64).sum::<i64>() < 0 { for k in 0..4 { now[i + k] = -now[i + k]; } } }; for m in 0..men { for b in 0..NB { near(m * each + 3 + b * 4); } } near(men * each + 3); } for (i, v) in now.iter().enumerate() { put(&mut body, v - was.get(i).copied().unwrap_or(0)); } was = now; }
    let h = postcard::to_stdvec(&h).ok()?; let mut out = MARK.to_vec(); out.extend((h.len() as u32).to_le_bytes()); out.extend(h); let mut z = flate2::write::ZlibEncoder::new(out, flate2::Compression::fast()); z.write_all(&body).ok()?; z.finish().ok()
}
/// Only what it says on the front.
pub fn head(b: &[u8]) -> Option<(Head, usize)> { if b.get(..4)? != MARK { return None; } let n = u32::from_le_bytes(b.get(4..8)?.try_into().ok()?) as usize; let end = n.checked_add(8)?; let h: Head = postcard::from_bytes(b.get(8..end)?).ok()?; (h.stills > 1 && h.stills < 5000 && !h.cast.is_empty() && h.cast.len() < 60 && h.cast.iter().all(|c| c.col.len() == SLOTS && c.name.len() == 14)).then_some((h, end)) }
/// Back to a play that can be watched. Nothing if its teams are gone.
fn unpack(rig: &Rig, b: &[u8]) -> Option<(Head, Tape, About)> {
    let (h, end) = head(b)?; let teams = h.sides()?;
    let wide = h.cast.len() * (3 + NB * 4) + 7; let mut body = vec![]; flate2::read::ZlibDecoder::new(&b[end..]).take((wide * h.stills * 5) as u64).read_to_end(&mut body).ok()?;
    let mut now = vec![0i32; wide]; let mut at = 0; let mut stills = Vec::with_capacity(h.stills); for _ in 0..h.stills { for v in &mut now { *v = v.checked_add(get(&body, &mut at)?)?; } stills.push(unrow(rig, &now, &h.cast).into()); }
    let most = all().len(); let cast = h.cast.iter().map(|c| (Dress { col: std::array::from_fn(|i| c.col[i]), hide: c.hide, num: c.num, name: std::array::from_fn(|i| c.name[i]), logo: if c.logo < most { c.logo } else { teams[0] }, flip: c.flags[0], band: c.flags[1], open: c.flags[2], hair: c.hair, buff: c.buff, brace: c.brace, helm: c.helm }, c.size.0, c.size.1)).collect();
    let about = About { teams, pts: h.pts, open: h.open, time: h.time }; let tape = Tape::from_kept(cast, stills, h.turned, h.lines, h.key); Some((h, tape, about))
}
impl Head {
    fn sides(&self) -> Option<[usize; 2]> { let at = |s: &str| all().iter().position(|t| t.ab == s); Some([at(&self.teams[0])?, at(&self.teams[1])?]) }
    /// The day he kept it.
    fn day(&self) -> String { let z = (self.when / 86400) as i64 + 719468; let era = z / 146097; let doe = z % 146097; let yoe = (doe - doe / 1460 + doe / 36524 - doe / 146096) / 365; let doy = doe - (365 * yoe + yoe / 4 - yoe / 100); let mp = (5 * doy + 2) / 153; let m = if mp < 10 { mp + 3 } else { mp - 9 }; let y = yoe + era * 400 + (m <= 2) as i64; format!("{} {}, {y}", ["Jan", "Feb", "Mar", "Apr", "May", "Jun", "Jul", "Aug", "Sep", "Oct", "Nov", "Dec"][(m - 1) as usize], doy - (153 * mp + 2) / 5 + 1) }
}
/// Where they lie: a folder next to his save, or the browser's own store.
#[cfg(not(target_arch = "wasm32"))]
pub mod disk {
    use std::path::PathBuf;
    pub fn folder() -> Option<PathBuf> { crate::career::spot().and_then(|p| Some(p.parent()?.join("clips"))) }
    /// Every clip there is, with only as much of each as the list needs.
    pub fn list() -> Vec<(String, super::Head)> { let Some(d) = folder().and_then(|d| std::fs::read_dir(d).ok()) else { return vec![] }; d.flatten().filter_map(|f| { let n = f.file_name().into_string().ok()?; let n = n.strip_suffix(".clip")?.to_string(); let mut b = vec![]; std::io::Read::read_to_end(&mut std::io::Read::take(std::fs::File::open(f.path()).ok()?, 1 << 17), &mut b).ok()?; Some((n, super::head(&b)?.0)) }).collect() }
    pub fn read(n: &str) -> Option<Vec<u8>> { std::fs::read(folder()?.join(format!("{n}.clip"))).ok() }
    /// Written beside its place first, so half a clip never shows up.
    pub fn write(n: &str, b: &[u8]) -> bool { let Some(d) = folder() else { return false }; let t = d.join(format!("{n}.new")); let ok = std::fs::create_dir_all(&d).is_ok() && std::fs::write(&t, b).is_ok() && std::fs::rename(&t, d.join(format!("{n}.clip"))).is_ok(); if !ok { let _ = std::fs::remove_file(t); } ok }
    pub fn remove(n: &str) { if let Some(d) = folder() { let _ = std::fs::remove_file(d.join(format!("{n}.clip"))); } }
}
#[cfg(target_arch = "wasm32")]
pub mod disk {
    use std::{cell::RefCell, collections::BTreeMap};
    thread_local! { static ALL: RefCell<BTreeMap<String, Vec<u8>>> = const { RefCell::new(BTreeMap::new()) }; }
    /// The page hands over what it kept, once, as it starts.
    pub fn give(n: String, b: Vec<u8>) { ALL.with_borrow_mut(|a| { a.entry(n).or_insert(b); }); }
    pub fn list() -> Vec<(String, super::Head)> { ALL.with_borrow(|a| a.iter().filter_map(|(n, b)| Some((n.clone(), super::head(b)?.0))).collect()) }
    pub fn read(n: &str) -> Option<Vec<u8>> { ALL.with_borrow(|a| a.get(n).cloned()) }
    pub fn write(n: &str, b: &[u8]) -> bool { ALL.with_borrow_mut(|a| a.insert(n.into(), b.to_vec())); crate::web::fgShelf(n, b); true }
    pub fn remove(n: &str) { ALL.with_borrow_mut(|a| a.remove(n)); crate::web::fgShelf(n, &[]); }
}
/// The folder as it is on the screen.
#[derive(Default)]
pub struct Shelf { list: Vec<(String, Head)>, roll: f32, sure: Option<String>, lost: bool }
/// How keeping one went: still at it, there, or not.
pub type Kept = std::sync::Arc<std::sync::Mutex<Option<bool>>>;
impl App {
    pub fn open_shelf(&mut self) { self.field(1); let mut l = disk::list(); l.retain(|c| c.1.college == crate::teams::college()); l.sort_by(|a, b| b.1.when.cmp(&a.1.when).then(b.0.cmp(&a.0))); self.shelf = Shelf { list: l, roll: self.shelf.roll, ..Default::default() }; self.screen = Screen::Shelf; self.born = self.t; }
    /// Puts the play he is watching in the folder.
    pub fn shelve(&self, tape: &Tape, about: About, say: &str) -> Kept {
        let k = Kept::default(); let (o, rig, tape, say) = (k.clone(), self.rig.clone(), tape.clone(), say.to_string()); let now = web_time::SystemTime::now().duration_since(web_time::UNIX_EPOCH).unwrap_or_default();
        let go = move || { let ok = pack(&rig, &tape, &about, &say, now.as_secs()).is_some_and(|b| disk::write(&format!("{:015}", now.as_millis()), &b)); *o.lock().unwrap() = Some(ok); };
        #[cfg(not(target_arch = "wasm32"))] std::thread::spawn(go); #[cfg(target_arch = "wasm32")] go(); k
    }
    pub fn play_kept(&mut self, n: &str) -> bool {
        let Some((h, mut tape, about)) = disk::read(n).and_then(|b| unpack(&self.rig, &b)) else { return false }; self.start_game(about.teams, 1, 1, false, 7);
        if let Some(m) = &mut self.game { m.t = about.time.max(100.0); m.g.pts = about.pts; m.g.say = h.say; m.g.flip = about.open; m.g.ev.clear(); m.shelf = true; let mut w = tape.watch(); w.stays = true; w.all(&tape); m.tape = tape; m.watch = Some(w); } true
    }
    pub fn clips(&mut self, ui: &mut Ui, r: Rect, dt: f32) {
        let u = unit(r); let e = edge(r, u); let x = r.left() + e; let p = self.back_drop(ui, r, dt, 0.86); let soft = Color32::from_rgb(196, 204, 222);
        text(&p, pos2(x, r.top() + 44.0 * u), Align2::LEFT_CENTER, "CLIPS", black(48.0 * u), W); text(&p, pos2(x, r.top() + 84.0 * u), Align2::LEFT_CENTER, if self.shelf.lost { "That clip couldn't be opened." } else { "Tap a clip to watch it." }, semi(20.0 * u), soft);
        let q = Rect::from_min_max(pos2(x, r.top() + 112.0 * u), pos2(r.right() - e, r.bottom() - 78.0 * u)); let h = 92.0 * u; let n = self.shelf.list.len(); let mut roll = self.shelf.roll; roller(ui, &p, q, "clips", &mut roll, n, h, u); self.shelf.roll = roll;
        if n == 0 { text(&p, q.center() - vec2(0.0, 14.0 * u), Align2::CENTER_CENTER, "No clips yet", black(34.0 * u), W); text(&p, q.center() + vec2(0.0, 22.0 * u), Align2::CENTER_CENTER, "Open a replay in a game and tap SAVE CLIP.", semi(21.0 * u), soft); }
        let ui2 = &mut ui.new_child(egui::UiBuilder::new().max_rect(q)); ui2.set_clip_rect(q); let pc = ui2.painter().clone(); let mut act = None;
        for k in 0..n { let c = Rect::from_min_size(pos2(q.left(), q.top() + k as f32 * h - roll), vec2(q.width() - 14.0 * u, h - 8.0 * u)); if c.bottom() < q.top() || c.top() > q.bottom() { continue; } let (name, d) = self.shelf.list[k].clone(); let side = d.sides();
            let (hot, hit) = press(ui2, c, ("clip row", k)); let main = side.map_or(CARD, |s| rgb(all()[s[1]].main())); blend(&pc, c, mix(mix(main, NAVY, 0.45), W, hot * 0.10), mix(NAVY, W, 0.04 + hot * 0.05), false); pc.rect_stroke(c, 0.0, Stroke::new(1.5 * u, fade(W, 0.14 + hot * 0.6)), egui::StrokeKind::Inside);
            if let Some(s) = side { for (i, t) in s.into_iter().enumerate() { if let Some(l) = self.logo(ui2.ctx(), t) { pc.image(l.id(), Rect::from_center_size(pos2(c.left() + (48.0 + 80.0 * i as f32) * u, c.center().y), vec2(70.0, 70.0) * u), Rect::from_min_max(pos2(0.0, 0.0), pos2(1.0, 1.0)), W); } } }
            let tx = c.left() + 186.0 * u; let room = c.width() - 340.0 * u; let mut say = if d.say.is_empty() { format!("{} at {}", d.teams[0], d.teams[1]) } else { d.say.clone() }; let most = (room / (14.0 * u)).max(8.0) as usize; if say.chars().count() > most { say = say.chars().take(most - 2).collect::<String>() + ".."; }
            text(&pc, pos2(tx, c.center().y - 15.0 * u), Align2::LEFT_CENTER, say.to_uppercase(), black(28.0 * u), W); text(&pc, pos2(tx, c.center().y + 18.0 * u), Align2::LEFT_CENTER, format!("{} {}  -  {} {}    {}", d.teams[0], d.pts[0], d.pts[1], d.teams[1], d.day()), semi(19.0 * u), soft);
            let bin = Rect::from_center_size(pos2(c.right() - 70.0 * u, c.center().y), vec2(112.0, 44.0) * u); let sure = self.shelf.sure.as_ref() == Some(&name); let (h2, del) = press(ui2, bin, ("clip bin", k)); slab(&pc, bin, if sure { RED } else { mix(Color32::from_rgb(45, 48, 61), RED, h2) }); text(&pc, bin.center(), Align2::CENTER_CENTER, if sure { "SURE?" } else { "DELETE" }, black(21.0 * u), W);
            if del { act = Some((name, true)); } else if hit { act = Some((name, false)); } }
        if button(ui, &p, Rect::from_min_size(pos2(x, r.bottom() - 60.0 * u), vec2(130.0, 46.0) * u), "back", "BACK", Color32::from_rgb(45, 48, 61), u) { self.home(); return; }
        match act { Some((n, true)) => if self.shelf.sure.as_ref() == Some(&n) { disk::remove(&n); self.open_shelf(); } else { self.shelf.sure = Some(n); }, Some((n, false)) => { let ok = self.play_kept(&n); self.shelf.lost = !ok; } None => {} }
    }
}
#[cfg(test)]
mod t {
    use super::*; use crate::play::*;
    /// A play comes out of the folder as it went in, and doesn't fill the phone.
    #[test] fn clips_come_back() {
        let rig = Rig::load(); let mut g = Game::new([10, 11], 1, 600.0, 31, &rig); g.auto = true; g.pick_plays(None); g.line_up(&rig); g.snap(); let mut t = Tape::default(); for _ in 0..620 { g.ev.clear(); g.tick(&rig, 1.0 / 60.0); t.roll(&g, &rig, 1.0 / 60.0); }
        let a = About { teams: g.teams, pts: [7, 3], open: false, time: 9.0 }; let b = pack(&rig, &t, &a, "Big hit", 1_766_707_200).unwrap(); let (h, u, about) = unpack(&rig, &b).unwrap(); println!("{} pictures, {:.2} MB", h.stills, b.len() as f32 / 1e6); assert!(b.len() < 2_500_000); assert_eq!((h.say.as_str(), h.day().as_str(), about.teams, h.pts), ("Big hit", "Dec 26, 2025", g.teams, [7, 3])); assert!(u.ready());
        let (from, to) = t.kept(); assert_eq!(u.stills.len(), to - from); let mut far = 0.0f32; for (x, y) in t.stills[from..to].iter().zip(&u.stills) { far = far.max(x.ball.0.distance(y.ball.0)); for ((m, n), c) in x.men.iter().zip(&y.men).zip(&t.cast) { let m = rig.place(m.at[0], &m.rot, c.1); for k in 0..NB { far = far.max(m.at[k].distance(n.at[k])); } } } println!("off by {:.1} mm at most", far * 1000.0); assert!(far < 0.004); assert!(t.cast.iter().zip(&u.cast).all(|(a, b)| a == b));
        // Half a file, or something else altogether, is no clip and no crash.
        for n in [0, 3, 7, 60, b.len() / 2] { assert!(unpack(&rig, &b[..n]).is_none()); } let mut c = b.clone(); for i in (8..c.len()).step_by(97) { c[i] ^= 0x5a; } let _ = unpack(&rig, &c);
    }
    /// SAVE CLIP on a replay in a game puts it in the folder, once, and the folder can play it.
    #[test] fn the_button_keeps_it() { use egui::*;
        let dir = std::env::temp_dir().join(format!("fg-shelf-{}", std::process::id())); let _ = std::fs::remove_dir_all(&dir); std::env::set_var("FG_SAVE", dir.join("save.json")); let ctx = Context::default(); let mut a = App::new(&ctx); a.start_game([10, 11], 1, 1, false, 5); let rig = a.rig.clone();
        let mut m = a.game.take().unwrap(); m.g.auto = true; m.g.pick_plays(None); m.g.line_up(&rig); m.g.snap(); for _ in 0..240 { m.g.tick(&rig, 1.0 / 60.0); m.tape.roll(&m.g, &rig, 1.0 / 60.0); } let mut w = m.tape.watch(); w.stays = true; m.watch = Some(w); m.t = 100.0;
        let (mut t, size) = (0.0, vec2(1560.0, 720.0)); let at = pos2(1560.0 - 686.0, 720.0 - 39.0); let mut step = |a: &mut App, m: &mut crate::game::Match, down: Option<bool>| { t += 0.05; let mut e = vec![Event::PointerMoved(at)]; if let Some(d) = down { e.push(Event::PointerButton { pos: at, button: PointerButton::Primary, pressed: d, modifiers: Modifiers::NONE }); } let _ = ctx.run(RawInput { screen_rect: Some(Rect::from_min_size(Pos2::ZERO, size)), time: Some(t), events: e, ..Default::default() }, |c| { CentralPanel::default().frame(Frame::NONE).show(c, |ui| { let r = ui.max_rect(); a.watching(ui, r, m, 0.05); }); }); };
        for _ in 0..20 { step(&mut a, &mut m, None); } for _ in 0..2 { step(&mut a, &mut m, Some(true)); step(&mut a, &mut m, Some(false)); step(&mut a, &mut m, None); let k = m.watch.as_ref().unwrap().kept.clone().expect("nothing pressed"); for _ in 0..600 { if k.lock().unwrap().is_some() { break; } std::thread::sleep(std::time::Duration::from_millis(10)); } assert_eq!(*k.lock().unwrap(), Some(true)); }
        let l = disk::list(); assert_eq!(l.len(), 1); assert!(a.play_kept(&l[0].0) && a.game.as_ref().unwrap().shelf); disk::remove(&l[0].0); assert!(disk::list().is_empty()); let _ = std::fs::remove_dir_all(&dir);
    }
}
