//! Replays: every play is kept as it was drawn, then shown again slowly from close up.
use crate::{app::App, body::{ramp, Pose}, game::{turn_round, Match}, gfx::{Man, Shot}, live::GOAL, look::Dress, play::{Ev, Phase}, stadium::{HW, YD}, ui::*};
use egui::{pos2, vec2, Align2, Color32, Pos2, Rect, Sense, Stroke, Ui};
use glam::{vec3, Quat, Vec3};
pub const STEP: f32 = 1.0 / 30.0;
const MOST: usize = 1200;
/// How much of the time before the snap stays.
const BEFORE: usize = 60;
/// How long a clip can be, in seconds of video.
pub const LONG: [u32; 7] = [5, 10, 15, 20, 30, 45, 60];
/// How much of a play goes in a clip, before the moment worth seeing and after it.
const CLIP: (f32, f32) = (15.0, 5.5);
pub const VIEWS: [&str; 4] = ["Side", "Front", "Behind", "High"];
#[derive(Clone)]
pub struct Still { pub men: Vec<Pose>, pub ball: (Vec3, Quat) }
/// The last play. The moment worth seeing again: when, who, and how much it is worth.
#[derive(Default, Clone)]
pub struct Tape { /** The men waiting for the snap. */ pre: Vec<std::sync::Arc<Still>>, pre_cast: Vec<(Dress, f32, f32)>, /** The part he picked for a clip. */ pub pick: Option<(f32, f32)>, /** When a flag went up. */ flag: Option<f32>, pub cast: Vec<(Dress, f32, f32)>, pub stills: Vec<std::sync::Arc<Still>>, late: f32, pub turned: bool, pub lines: (f32, f32), live: bool, pub key: Option<(f32, u8)>, shown: bool, /** When the whistle went on a catch to be looked at again. */ mark: Option<f32> }
/// Watching it: where in the play, up to when, from which side, and whether he holds the bar himself.
pub struct Watch { /** Looking at a foul: who, what, and why. */ foul: Option<(usize, String, String, &'static str)>, /** The man the camera stays with: whoever has the ball at that moment. */ who: usize, t: f32, from: f32, to: f32, pub view: usize, slow: bool, hold: bool, open: f32, eye: Option<(Vec3, Vec3)>, /** Stopped on the moment itself. */ stay: f32, /** Being written to a video. */ pub save: Option<crate::clip::Saver>, done: bool, /** The booth's look at his feet. */ booth: Option<crate::review::Review>, /** The moment that decides it. */ key: f32, /** Which look at it this is: the whole catch, slowly from the front, along the line, then stopped with his feet measured. */ look: usize, /** Opened by hand: it starts over until he leaves. */ pub stays: bool, /** Cut to a length of its own. */ cut: bool, /** The parts it is made of, one after the other, and which one this is. */ laps: Vec<(f32, f32)>, lap: usize, /** What its length was worked out from. */ sized: Option<(Option<u32>, bool)>, /** Put in the clips folder, and how that went. */ pub kept: Option<crate::shelf::Kept> }
impl Watch {
    /// The clip goes on: the same play again, from another side. False when that was all of it.
    fn on(&mut self) -> bool { let Some(l) = self.laps.get(self.lap + 1) else { return false }; (self.from, self.to) = *l; self.lap += 1; self.view = (self.view + 1) % 4; self.t = self.from; self.eye = None; true }
    /// Back to the very start.
    fn first(&mut self) { if let Some(l) = self.laps.first() { (self.from, self.to) = *l; self.view = (self.view + 4 - self.lap % 4) % 4; self.lap = 0; } self.t = self.from; self.eye = None; }
    /// How much of it all is behind him.
    fn part(&self) -> f32 { let l = |x: &(f32, f32)| x.1 - x.0; let all: f32 = if self.laps.is_empty() { self.to - self.from } else { self.laps.iter().map(l).sum() }; ((self.laps.iter().take(self.lap).map(l).sum::<f32>() + self.t - self.from) / all.max(0.1)).clamp(0.0, 1.0) }
    /** From the start of the play to its end. */ pub fn all(&mut self, t: &Tape) { (self.from, self.to) = (0.0, t.long()); self.t = 0.0; } /** Only this long round the moment itself, for a quick look. */ pub fn short(&mut self, s: f32) { self.cut = true; self.from = self.key - s * 0.5; self.to = self.key + s * 0.5; self.t = self.from; } }
impl Tape {
    pub fn from_kept(cast: Vec<(Dress, f32, f32)>, stills: Vec<std::sync::Arc<Still>>, turned: bool, lines: (f32, f32), key: Option<(f32, u8)>) -> Tape { Tape { cast, stills, turned, lines, key, ..Default::default() } }
    /// Which pictures go in a clip.
    pub fn kept(&self) -> (usize, usize) { let (a, b) = self.whole(self.key.map_or(self.long() - 1.0, |k| k.0)); ((a / STEP) as usize, ((b / STEP).ceil() as usize + 1).min(self.stills.len())) }
    pub fn ready(&self) -> bool { self.stills.len() > 30 }
    fn long(&self) -> f32 { self.stills.len().saturating_sub(1) as f32 * STEP }
    /// Keeps what was just drawn.
    pub fn roll(&mut self, m: &crate::play::Game, rig: &crate::body::Rig, dt: f32) {
        let live = m.phase == Phase::Live; if live && !self.live { *self = Tape { turned: m.dir() < 0.0, lines: (m.first(), m.los()), stills: std::mem::take(&mut self.pre), ..Default::default() }; self.cast = m.guys.iter().map(|g| (g.dress.clone(), g.look.tall(), g.look.heft())).collect(); } self.live = live;
        if m.phase == Phase::Set { self.waiting(m, rig, dt); return; }
        if !(live || matches!(m.phase, Phase::Dead(_))) || self.cast.is_empty() { return; }
        if m.review.is_some() && self.mark.is_none() { self.mark = Some(self.long()); }
        if self.flag.is_none() && m.flag.is_some_and(|f| !f.foul.dead()) { self.flag = Some(self.long()); }
        for e in &m.ev { let worth = match *e { Ev::Pick(_) => 5, Ev::Slam(_) | Ev::Hit(_) | Ev::Fumble => 4, Ev::Sack(_) => 3, Ev::Catch(i, big) => if m.guys[i].dive.is_some() { 4 } else if big { 3 } else { 2 }, Ev::Broken(_) | Ev::Tackle(_) => 1, Ev::Touchdown => match &mut self.key { Some(k) if k.1 >= 3 => { k.1 = 6; continue; } _ => 6 }, _ => continue }; if self.key.is_none_or(|k| worth >= k.1) { self.key = Some((self.long(), worth)); } }
        self.late += dt; if self.late < STEP { return; } self.late = (self.late - STEP).min(STEP);
        // A long play keeps its end, not its start.
        if self.stills.len() >= MOST { if !live && self.mark.is_none() { return; } self.stills.remove(0); if let Some(k) = &mut self.key { k.0 = (k.0 - STEP).max(0.0); } if let Some(k) = &mut self.mark { *k = (*k - STEP).max(0.0); } if let Some(k) = &mut self.flag { *k = (*k - STEP).max(0.0); } }
        self.stills.push(Still { men: m.guys.iter().map(|g| (*g.anim.pose).clone()).collect(), ball: m.spot(rig) }.into());
    }
    /// Lined up and waiting. Whenever the men or their places change, it starts over.
    fn waiting(&mut self, m: &crate::play::Game, rig: &crate::body::Rig, dt: f32) {
        self.late += dt; if self.late < STEP { return; } self.late = (self.late - STEP).min(STEP); let new = self.pre_cast.len() != m.guys.len() || self.pre_cast.iter().zip(&m.guys).any(|(a, g)| (a.0.num, a.0.name) != (g.dress.num, g.dress.name)) || self.pre.last().is_none_or(|s| s.men.iter().zip(&m.guys).any(|(a, g)| a.at[0].distance(g.anim.pose.at[0]) > 0.8));
        if new { self.pre.clear(); self.pre_cast = m.guys.iter().map(|g| (g.dress.clone(), g.look.tall(), g.look.heft())).collect(); } if self.pre.len() >= BEFORE { self.pre.remove(0); }
        self.pre.push(Still { men: m.guys.iter().map(|g| (*g.anim.pose).clone()).collect(), ball: m.spot(rig) }.into());
    }
    /// The part of the play whose video runs this long, most of it before the moment itself. All of it if there isn't that much.
    pub fn span(&self, key: f32, slow: bool, secs: f32) -> (f32, f32) {
        let cost = |a: f32| STEP / speed(a + STEP * 0.5, key, slow); let (mut a, mut b, mut left, end) = (key.clamp(0.0, self.long()), key.clamp(0.0, self.long()), secs, self.long()); let (mut x, mut y) = (0.0, 0.0);
        while left > 0.0 { let back = a > 0.0 && (x <= y * 1.7 || b >= end); if back { a = (a - STEP).max(0.0); let c = cost(a); x += c; left -= c; } else if b < end { let c = cost(b); b = (b + STEP).min(end); y += c; left -= c; } else { break; } } (a, b)
    }
    /// A clip longer than the play is the play again from other sides, the last time only round the moment itself.
    pub fn laps(&self, key: f32, slow: bool, secs: f32) -> Vec<(f32, f32)> { let mut left = secs; let mut l = vec![]; loop { let a = self.span(key, slow, left); left -= self.runs(a, key, slow); l.push(a); if left < 2.5 || l.len() > 20 { return l; } } }
    /// How long the video of this part runs.
    pub fn runs(&self, (a, b): (f32, f32), key: f32, slow: bool) -> f32 { let n = ((b - a) / STEP).round() as usize; (0..n).map(|i| STEP / speed(a + (i as f32 + 0.5) * STEP, key, slow)).sum() }
    /// All of the play worth keeping.
    fn whole(&self, key: f32) -> (f32, f32) { if let Some(p) = self.pick { return p; } ((key - CLIP.0).max(0.0), (key + CLIP.1).min(self.long())) }
    pub fn flagged(&self) -> bool { self.ready() && self.flag.is_some() }
    /// The foul again, from close by, slowest as it happens.
    pub fn foul(&mut self, g: &crate::play::Game) -> Watch { let k = self.flag.unwrap_or(0.0); let old = self.key; self.key = Some((k, 9)); let f = g.flag.unwrap(); let who = g.culprit().map_or(String::new(), |c| c.1); let w = self.watch(); self.key = old; let w = Watch { who: f.by, key: k, from: (k - 1.5).max(0.0), to: (k + 1.0).min(self.long()), t: (k - 1.5).max(0.0), foul: Some((f.by, who, f.foul.name().into(), f.foul.why())), view: 0, ..w }; w }
    /// Good enough to be shown without asking.
    pub fn big(&self) -> bool { self.ready() && !self.shown && self.key.is_some_and(|k| k.1 >= 4) }
    pub fn watch(&mut self) -> Watch { self.shown = true; let end = self.long(); let k = self.key.map_or(end - 1.5, |k| k.0); let from = (k - 5.0).max(0.0); let s = &self.stills[((k / STEP) as usize).min(self.stills.len() - 1)]; let who = (0..s.men.len()).min_by(|a, b| s.men[*a].at[0].distance(s.ball.0).total_cmp(&s.men[*b].at[0].distance(s.ball.0))).unwrap_or(0); Watch { who, t: from, from, to: (k + 3.6).min(end), stays: false, cut: false, sized: None, laps: vec![], lap: 0, kept: None, view: 0, slow: true, hold: false, open: 0.0, stay: 0.0, eye: None, save: None, done: false, booth: None, key: k, look: 0, foul: None } }
    /// The booth's looks at a catch by the line, one after the other.
    pub fn booth(&mut self, r: crate::review::Review) -> Watch { let k = (self.mark.unwrap_or(self.long()) - r.ago).max(0.3); self.key = Some((k, 6)); self.shown = false; let w = self.watch(); self.shown = true; let mut w = Watch { who: r.i, booth: Some(r), key: k, ..w }; w.cue(0, self.long()); w }
    fn at(&self, t: f32, rig: &crate::body::Rig) -> (Vec<Pose>, (Vec3, Quat)) {
        let x = (t / STEP).clamp(0.0, self.stills.len() as f32 - 1.0); let i = x as usize; let k = x - i as f32; let (a, b) = (&self.stills[i], &self.stills[(i + 1).min(self.stills.len() - 1)]);
        (a.men.iter().zip(&b.men).zip(&self.cast).map(|((a, b), c)| if k < 0.01 { a.clone() } else { a.mix(b, k, rig, c.1) }).collect(), (a.ball.0.lerp(b.ball.0, k), a.ball.1.slerp(b.ball.1, k)))
    }
}
/// What a replay needs to know about the game it is from.
#[derive(Clone, Copy)]
pub struct About { pub teams: [usize; 2], pub pts: [u32; 2], pub open: bool, pub time: f32 }
/// A clip on its way to a file: its own copy of the play, drawn a picture at a time between those of the game.
pub struct Job { tape: Tape, w: Watch, about: About, pub to: crate::clip::Saver, pace: crate::clip::Pace, rush: crate::clip::Rush, /** Its pictures are what he is looking at. */ pub tied: bool, /** Every picture has been drawn. */ drawn: bool, /** How long the outcome has been up. */ told: f32 }
fn speed(t: f32, key: f32, slow: bool) -> f32 { let d = (t - key).abs(); if slow { let far = ramp(d, 1.6, 2.8); 0.62 + 0.38 * far - 0.37 * (1.0 - (d / 0.55).min(1.0)) } else { 1.0 } }
impl Watch {
    /// Slowest right at the moment itself, and at full speed well away from it.
    fn rate(&self, key: f32) -> f32 { speed(self.t, key, self.slow) }
    /// The picture of this moment, and where the camera is for it.
    fn look_at(&mut self, tape: &Tape, g: &About, rig: &crate::body::Rig, dt: f32) -> Shot { let w = self; let who = w.who;
        let (men, ball) = tape.at(w.t, rig); let hip = men[who.min(men.len() - 1)].at[0]; let q = vec3(hip.x, hip.y, 0.0); let z = hip.z.max(0.5); let s = if q.x > 0.0 { -1.0 } else { 1.0 }; let turn = w.open * 0.10;
        let (eye, fov) = match w.view { 0 => (q + vec3(s * 5.6, 2.2 - turn * 6.0, 1.05), 36.0), 1 => (q + vec3(s * (1.6 + turn), 6.4, 1.15), 34.0), 2 => (q + vec3(s * 1.4, -6.4, 1.9), 38.0), _ => (q + vec3(s * 6.0, -5.0, 7.0), 36.0) }; let at = q + Vec3::Z * (0.35 + z * 0.62);
        // Down on the line itself, looking along it at his feet.
        let (eye, at, fov) = if let (Some(_), 0) = (w.booth, w.look) { (q + vec3(s * 9.5, -3.0, 3.4), q + Vec3::Z * (0.4 + z * 0.5), 34.0) } else if let (Some(_), 1) = (w.booth, w.look) { (q + vec3(s * 3.2, 5.0, 1.5), q + Vec3::Z * (0.2 + z * 0.55), 36.0) } else if let Some(b) = w.booth { let f = b.spot; let k = 1.0 - (1.0 - ((w.t - w.from) / 0.45).clamp(0.0, 1.0)).powi(2); let far = 6.2 - 3.4 * k; let side = f.x.abs() / HW > f.y.abs() / (GOAL + 10.0 * YD); let l = if side { vec3(HW * f.x.signum(), f.y, 0.0) } else { vec3(f.x, (GOAL + 10.0 * YD) * f.y.signum(), 0.0) }; let e = if side { vec3(l.x - f.x.signum() * 0.10, l.y - far, 0.50 + 0.75 * (1.0 - k)) } else { vec3(l.x + s * far, l.y - f.y.signum() * 0.10, 0.50 + 0.75 * (1.0 - k)) }; let e = if w.look == 3 { let k = (w.stay / 0.8).min(1.0); let k = k * k * (3.0 - 2.0 * k); e + Vec3::Z * 0.95 * k } else { e }; (e, vec3((l.x + f.x) * 0.5, (l.y + f.y) * 0.5, 0.22 + 0.7 * (1.0 - k)), 34.0) } else { (eye, at, fov) };
        let eye = crate::stadium::lens(eye); let e = match w.eye { Some((a, b)) if a.distance(eye) < 5.0 => { let k = 1.0 - (-dt * 7.0).exp(); (a.lerp(eye, k), b.lerp(at, k)) } _ => (eye, at) }; w.eye = Some(e); let (mut eye, mut at) = e;
        // Nobody stands in front of the lens: whoever does isn't drawn.
        let him = men[who.min(men.len() - 1)].at[0]; let path = at - eye; let long = path.length().max(0.1); let shut = |p: &Pose, i: usize| { let d = p.at[0] - eye; let k = d.dot(path) / long; i != who && k < if w.booth.is_some() { long - 0.9 } else { 3.4 } && k > -0.6 && (d - path * (k / long)).truncate().length() < 0.55 + 0.12 * k.max(0.0) && p.at[0].truncate().distance(him.truncate()) > 1.0 };
        let (mut men, mut balls): (Vec<Man>, _) = (men.into_iter().zip(&tape.cast).enumerate().filter(|(i, (p, _))| !shut(p, *i)).map(|x| x.1).map(|(p, c)| { let lod = if (p.at[0] - eye).length() < 14.0 { 0 } else { 1 }; Man { pose: Box::new(p), dress: c.0.clone(), tall: c.1, heft: c.2, lod, mark: None } }).collect(), vec![ball]); let mut lines = tape.lines;
        if tape.turned { for x in &mut men { turn_round(x); } for b in &mut balls { b.0 = vec3(-b.0.x, -b.0.y, b.0.z); b.1 = Quat::from_rotation_z(std::f32::consts::PI) * b.1; } eye = vec3(-eye.x, -eye.y, eye.z); at = vec3(-at.x, -at.y, at.z); lines = (-lines.0, -lines.1); }
        Shot { eye, at, fov, men, balls, home: g.teams[1], time: g.time + w.open, night: true, cheer: 1.0, lines: Some(lines), flip: false, stage: false, open: g.open, blur: 0.004, scale: 1.0, film: false, fine: 2, score: [g.pts[0] as i32, g.pts[1] as i32, g.teams[0] as i32, g.teams[1] as i32, 0, 0], rings: vec![] }
    }
    /// On to the next look.
    pub fn cue(&mut self, look: usize, long: f32) { let b = self.booth.map_or(0.5, |b| b.since); self.look = look; (self.from, self.to) = match look { 0 => (self.key - b - 1.9, (self.key + 0.55).min(long)), 1 => (self.key - b - 0.45, (self.key + 0.12).min(long)), _ => (self.key - 0.60, self.key) }; self.from = self.from.max(0.0); if look < 3 { self.t = self.from; self.eye = None; } else { self.t = self.key; } self.stay = 0.0; }
}
/// Where a place on the field lies on the screen.
pub fn onto(p: Vec3, eye: Vec3, at: Vec3, fov: f32, r: Rect) -> Option<Pos2> { let f = (at - eye).normalize_or(Vec3::Y); let x = f.cross(Vec3::Z).normalize_or(Vec3::X); let y = x.cross(f); let d = p - eye; let z = d.dot(f); if z < 0.15 { return None; } let k = r.height() * 0.5 / (fov.to_radians() * 0.5).tan() / z; Some(pos2(r.center().x + d.dot(x) * k, r.center().y - d.dot(y) * k)) }
fn inches(m: f32) -> String { let i = m.abs() * 39.37; if i < 1.0 { "UNDER 1\"".into() } else if i < 24.0 { format!("{i:.0}\"") } else { format!("{:.1} FT", i / 12.0) } }
impl App {
    /// Draws the replay in place of the game. True once it is over.
    pub fn watching(&mut self, ui: &mut Ui, r: Rect, m: &mut Match, dt: f32) -> bool {
        let Some(mut w) = m.watch.take() else { return true }; let u = (r.height() / 720.0).min(r.width() / 1200.0); /* The clip as long as he likes them, whenever that or the speed of it changes. */ if w.booth.is_none() && w.foul.is_none() && !w.cut && w.sized != Some((self.save.clip_len, w.slow)) { let first = w.sized.is_none(); let key = m.tape.key.map_or(w.to - 1.0, |k| k.0); w.first(); w.laps = self.save.clip_len.map_or(vec![], |n| m.tape.laps(key, w.slow, n as f32)); m.tape.pick = w.laps.first().copied(); w.sized = Some((self.save.clip_len, w.slow)); if w.stays { (w.from, w.to) = m.tape.whole(key); if first || !w.laps.is_empty() || w.t < w.from || w.t >= w.to { w.t = w.from; w.eye = None; } } }
        let tape = &m.tape; let (key, who) = (if w.foul.is_some() { w.key } else { tape.key.map_or(w.to - 1.0, |k| k.0) }, w.who); w.open += dt;
        // Slowest right at the moment itself.
        let near = 1.0 - ((w.t - key).abs() / 0.55).min(1.0); let rate = w.rate(key); let held = self.clip.as_ref().is_some_and(|j| j.tied); let busy = w.save.is_some() && !w.done; let rate = if w.booth.is_some() { [1.0, 0.45, 0.50 - 0.30 * near, 0.0][w.look] } else { rate }; let pace = if cfg!(target_arch = "wasm32") { dt.min(0.1) } else { 1.0 / crate::clip::FPS as f32 }; if busy { w.t += rate * pace; } else if !w.hold && !held { w.t += dt * rate; } if w.booth.is_some() && w.t >= w.to { w.t = w.to; w.stay += dt; if w.look < 3 && w.stay > [0.25, 0.35, 0.40][w.look] { let l = tape.long(); w.cue(w.look + 1, l); } } if (busy || w.stays) && w.t >= w.to && w.booth.is_none() && w.foul.is_none() { w.on(); } w.hold = false; let dt = if busy { pace } else { dt };
        let about = About { teams: m.g.teams, pts: m.g.pts, open: m.g.flip || m.camp.is_some(), time: m.t }; let shot = w.look_at(tape, &about, &self.rig, dt); let (eye, at, fov) = (shot.eye, shot.at, shot.fov); let g = &m.g;
        // While he saves it, the pictures of the clip are the ones on the screen: one for each, so it runs like any replay.
        #[cfg(not(target_arch = "wasm32"))] match self.clip.take() { Some(mut j) if j.tied => { let g = self.glass(r); if j.drawn { let s = j.w.look_at(&j.tape, &j.about, &self.rig, 0.0); self.scene(ui, r, s); } let real = ui.input(|i| i.unstable_dt).min(0.25); self.clip_step(ui.painter(), g, &mut j, real); self.clip = Some(j); } j => { self.clip = j; self.scene(ui, r, shot); } }
        // A browser records what is on the page, so that has to look its best.
        #[cfg(target_arch = "wasm32")] self.scene(ui, r, Shot { film: busy && self.save.fine() == 2 && self.ease.fit() == 1.0, ..shot });
        // His feet against the line, one after the other.
        if let (Some(b), 2..) = (w.booth, w.look) { let p = ui.painter().clone(); let g = self.glass(r); let turn = |v: Vec3| if tape.turned { vec3(-v.x, -v.y, v.z) } else { v }; let see = |v: Vec3| onto(turn(v), eye, at, fov, g); let f = b.spot; let side = f.x.abs() / HW > f.y.abs() / (GOAL + 10.0 * YD); /* The paint, and the edge of the shoe nearest to it. */ let e = 0.0; let shoe = |v: Vec3| { let k = crate::review::EDGE; if side { vec3(v.x + k * v.x.signum(), v.y, 0.02) } else { vec3(v.x, v.y + k * v.y.signum(), 0.02) } };
            let on = |v: Vec3| if side { vec3((HW - e) * v.x.signum(), v.y, 0.02) } else { vec3(v.x, (GOAL + 10.0 * YD - e) * v.y.signum(), 0.02) }; let far = if side { Vec3::Y } else { Vec3::X } * 2.0; if let (Some(x), Some(y)) = (see(on(f) - far), see(on(f) + far)) { p.line_segment([x, y], Stroke::new(3.0 * u, GOLD)); }
            if w.look == 3 { let mut row = 0; let mut say = |k: usize, name: &str, m: Option<(Vec3, f32)>| { let born = 0.7 + row as f32 * 0.65; let open = ((w.stay - born) / 0.2).clamp(0.0, 1.0); let y = r.top() + (120.0 + row as f32 * 62.0) * u; row += 1; if open <= 0.0 { return; }
                    let c = match m { Some((_, m)) if m >= 0.0 => Color32::from_rgb(40, 200, 96), Some(_) => RED, None => Color32::from_gray(150) }; if let Some((v, _)) = m { if let (Some(a), Some(l)) = (see(shoe(v)), see(on(v))) { p.circle_stroke(a, (34.0 - 14.0 * open) * u, Stroke::new(3.5 * u, c)); p.circle_filled(a, 4.0 * u, c); p.line_segment([a, l], Stroke::new(3.0 * u, c)); text(&p, a + vec2(0.0, -30.0) * u, Align2::CENTER_BOTTOM, ["LEFT", "RIGHT", "BODY"][k], black(22.0 * u), c); } }
                    let q = Rect::from_min_size(pos2(r.left() + 34.0 * u, y), vec2(400.0 * open, 54.0) * u); slab(&p, q, fade(Color32::from_rgb(18, 19, 26), 0.92)); plate(&p, Rect::from_min_size(q.min, vec2(7.0, 54.0) * u), c); if open >= 1.0 { text(&p, q.left_center() + vec2(24.0, 0.0) * u, Align2::LEFT_CENTER, name, black(26.0 * u), Color32::WHITE); text(&p, q.right_center() - vec2(20.0, 0.0) * u, Align2::RIGHT_CENTER, match m { Some((_, m)) => format!("{} {}", inches(m), if m >= 0.0 { "INSIDE" } else { "OUT" }), None => "NOT DOWN".into() }, black(26.0 * u), c); } };
                say(0, "LEFT FOOT", b.marks[0]); say(1, "RIGHT FOOT", b.marks[1]); if b.marks[2].is_some() { say(2, "BODY", b.marks[2]); } } }
        #[cfg(target_arch = "wasm32")] if busy { if let Some(s) = &w.save { if w.t >= w.to { s.end(); w.done = true; } } }
        let p = ui.painter().clone(); let wide = self.glass(r); let bar = 46.0 * u; for b in [Rect::from_min_size(wide.min, vec2(wide.width(), bar)), Rect::from_min_max(pos2(wide.left(), wide.bottom() - bar * 1.7), wide.max)] { plate(&p, b, Color32::BLACK); }
        let blink = if (w.open * 1.6) as i32 % 2 == 0 { RED } else { Color32::from_rgb(120, 10, 26) }; p.circle_filled(pos2(r.left() + 34.0 * u, wide.top() + bar * 0.5), 8.0 * u, blink); text(&p, pos2(r.left() + 52.0 * u, wide.top() + bar * 0.5), Align2::LEFT_CENTER, if w.booth.is_some() { ["VAR REVIEW  1/4  FULL REPLAY", "VAR REVIEW  2/4  SLOW MOTION", "VAR REVIEW  3/4  LINE CAMERA", "VAR REVIEW  4/4  FOOT CHECK"][w.look.min(3)] } else if w.foul.is_some() { "FLAG ON THE PLAY" } else { "REPLAY" }, black(30.0 * u), Color32::WHITE);
        let who_is = &g.say; if !who_is.is_empty() && w.booth.is_none() && w.foul.is_none() { text(&p, pos2(r.center().x, wide.top() + bar * 0.5), Align2::CENTER_CENTER, who_is.to_uppercase(), black(26.0 * u), GOLD); }
        if let Some(b) = w.booth {
            let y = wide.bottom() - bar * 0.85; text(&p, pos2(r.left() + 40.0 * u, y), Align2::LEFT_CENTER, if b.call { "CALL ON THE FIELD: CATCH" } else { "CALL ON THE FIELD: NO CATCH" }, black(30.0 * u), Color32::WHITE);
            let q = Rect::from_center_size(pos2(r.right() - 74.0 * u, y), vec2(116.0, 48.0) * u); let (h, hit) = press(ui, q, "booth"); slab(&p, q, mix(RED, Color32::WHITE, h * 0.2)); text(&p, q.center(), Align2::CENTER_CENTER, "SKIP", black(24.0 * u), Color32::WHITE);
            let read = if b.marks[2].is_some() { 3.3 } else { 2.6 }; let out = b.marks.iter().flatten().any(|m| m.1 < 0.0); if w.look == 3 && w.stay > read { let k = ((w.stay - read) / 0.18).min(1.0); let good = b.truth; let c = if good { Color32::from_rgb(18, 140, 66) } else { RED }; let q = Rect::from_center_size(pos2(r.center().x, r.bottom() - 170.0 * u), vec2(720.0 * k, 104.0) * u); slab(&p, q, c); if k >= 1.0 { text(&p, q.center() - vec2(0.0, 18.0) * u, Align2::CENTER_CENTER, if good && b.score { "TOUCHDOWN" } else if good { "CATCH, HE WAS IN" } else if out { "NO CATCH, HE WAS OUT" } else { "NO CATCH, ONLY ONE FOOT DOWN" }, black(48.0 * u), Color32::WHITE); text(&p, q.center() + vec2(0.0, 30.0) * u, Align2::CENTER_CENTER, if b.truth == b.call { "CALL STANDS" } else { "CALL OVERTURNED" }, black(28.0 * u), Color32::WHITE); } }
            let done = hit || w.look == 3 && w.stay > read + 3.0; if done { m.g.judge(); } else { m.watch = Some(w); } return done;
        }
        // The man who did it, ringed, and what he did.
        if let Some((i, name, foul, why)) = &w.foul {
            let gold = Color32::from_rgb(255, 208, 20); let (men, _) = m.tape.at(w.t, &self.rig); let turn = |v: Vec3| if m.tape.turned { vec3(-v.x, -v.y, v.z) } else { v }; let g = self.glass(r); let hip = men[*i].at[0]; if let (Some(c), Some(h)) = (onto(turn(hip), eye, at, fov, g), onto(turn(hip + Vec3::Z), eye, at, fov, g)) { let k = (w.open / 0.3).min(1.0); let z = c.distance(h).clamp(40.0 * u, 230.0 * u); p.circle_stroke(c, z * (1.9 - 0.75 * k), Stroke::new(4.5 * u, fade(gold, k))); let q = c + vec2(0.0, -z * 1.15 - 18.0 * u); let l = p.layout_no_wrap(name.to_uppercase(), black(24.0 * u), Color32::from_rgb(20, 18, 8)); let b = Rect::from_center_size(q, l.size() + vec2(26.0, 8.0) * u); slab(&p, b, fade(gold, k)); p.galley(b.center() - l.size() * 0.5, l, Color32::BLACK); }
            let y = wide.bottom() - bar * 0.85; text(&p, pos2(r.left() + 40.0 * u, y - 12.0 * u), Align2::LEFT_CENTER, foul, black(34.0 * u), gold); text(&p, pos2(r.left() + 40.0 * u, y + 17.0 * u), Align2::LEFT_CENTER, *why, semi(21.0 * u), Color32::WHITE);
            let q = Rect::from_center_size(pos2(r.right() - 74.0 * u, y), vec2(116.0, 48.0) * u); let (h, hit) = press(ui, q, "foul"); slab(&p, q, mix(RED, Color32::WHITE, h * 0.2)); text(&p, q.center(), Align2::CENTER_CENTER, "SKIP", black(24.0 * u), Color32::WHITE);
            let done = hit || w.t >= w.to; if !done { m.watch = Some(w); } return done;
        }
        // The bar: drag it to any moment.
        let saving = self.clip.as_ref().is_some_and(|j| !j.say().1); let mut ask = false;
        let y = wide.bottom() - bar * 0.85; let mut done = w.t >= w.to && w.save.is_none() && !held; if done && w.stays { done = false; w.first(); }
        if held { let j = self.clip.as_mut().unwrap(); let (line, over) = j.say(); text(&p, pos2(r.left() + 40.0 * u, y), Align2::LEFT_CENTER, line, black(30.0 * u), if over { GOLD } else { Color32::WHITE });
            if !over { let l = Rect::from_min_max(pos2(r.left() + 330.0 * u, y - 5.0 * u), pos2(r.right() - 430.0 * u, y + 5.0 * u)); plate(&p, l, Color32::from_rgb(34, 37, 47)); plate(&p, Rect::from_min_size(l.min, vec2(l.width() * j.part(), l.height())), RED); }
            let mut button = |k: &str, x: f32, wd: f32, red: bool| { let q = Rect::from_center_size(pos2(r.right() - x * u, y), vec2(wd, 48.0) * u); let (h, hit) = press(ui, q, ("kept", k)); slab(&p, q, if red { mix(RED, Color32::WHITE, h * 0.2) } else { mix(Color32::from_rgb(34, 37, 47), RED, h) }); text(&p, q.center(), Align2::CENTER_CENTER, k, black(24.0 * u), Color32::WHITE); hit };
            // Saved: back to the replay, from its start. Or he plays on, and it finishes by itself. Or he stops it.
            if over { if button("OK", 90.0, 140.0, true) || j.told > 2.0 { if j.to.open() { j.tied = false; } else { self.clip = None; } w.first(); w.stays = true; } }
            else if button("CANCEL", 90.0, 140.0, true) { j.stop(); j.tied = false; w.first(); w.stays = true; }
            else if button("BACK TO GAME", 292.0, 236.0, false) { j.tied = false; done = true; } }
        else if let Some(s) = &w.save { use crate::clip::State as S; let now = s.state.lock().unwrap().clone(); let part = w.part(); let phone = cfg!(any(target_os = "android", target_os = "ios"));
            let (line, over) = match now { S::Busy | S::Written => (format!("SAVING CLIP {}%", (part * 99.0) as u32), false), S::Saved => (if phone { "SAVED TO YOUR PHOTOS" } else { "CLIP SAVED TO YOUR VIDEOS" }.into(), true), S::Files => ("SAVED IN FILES, NOT PHOTOS: PHOTO ACCESS IS OFF".into(), true), S::Dropped => ("CLIP CANCELLED".into(), true), S::Failed(e) => (format!("COULDN'T SAVE IT: {e}"), true) };
            text(&p, pos2(r.left() + 40.0 * u, y), Align2::LEFT_CENTER, line, black(30.0 * u), if over { GOLD } else { Color32::WHITE });
            if !over { let q = Rect::from_center_size(pos2(r.right() - 90.0 * u, y), vec2(140.0, 48.0) * u); let (h, hit) = press(ui, q, "stop"); slab(&p, q, mix(RED, Color32::WHITE, h * 0.2)); text(&p, q.center(), Align2::CENTER_CENTER, "CANCEL", black(24.0 * u), Color32::WHITE); if hit { s.drop_it(); w.save = None; w.done = false; w.stays = true; w.first(); } }
            if over { let q = Rect::from_center_size(pos2(r.right() - 90.0 * u, y), vec2(140.0, 48.0) * u); let (h, hit) = press(ui, q, "kept"); slab(&p, q, mix(RED, Color32::WHITE, h * 0.2)); text(&p, q.center(), Align2::CENTER_CENTER, "OK", black(26.0 * u), Color32::WHITE); if hit || w.stays { w.save = None; w.done = false; w.stays = true; w.first(); } } }
        else if self.shot.is_none() || w.open < 0.0 || std::env::var("FG_BAR").is_ok() {
            // How long the clip gets. The replay shows just that part, so he sees what he keeps.
            let q = Rect::from_center_size(pos2(r.right() - 170.0 * u, wide.top() + bar + 38.0 * u), vec2(300.0, 48.0) * u); let (h, hit) = press(ui, q, "long"); slab(&p, q, mix(fade(Color32::from_rgb(34, 37, 47), 0.94), RED, h));
            text(&p, q.center(), Align2::CENTER_CENTER, match self.save.clip_len { Some(n) => format!("CLIP: {n} SEC"), _ => "CLIP: WHOLE PLAY".into() }, black(24.0 * u), if self.save.clip_len.is_some() { GOLD } else { Color32::WHITE });
            if hit { self.save.clip_len = match self.save.clip_len { None => Some(LONG[0]), Some(n) => LONG.iter().copied().find(|x| *x > n) }; self.keep(); w.cut = false; w.stays = true; w.sized = None; done = false; }
            let dark = Color32::from_rgb(34, 37, 47); let b = |x: f32, wd: f32| Rect::from_center_size(pos2(r.right() - x * u, y), vec2(wd, 48.0) * u);
            let folder = w.kept.as_ref().map(|k| *k.lock().unwrap()); let edge = if m.shelf { 606.0 } else { 812.0 };
            for (k, (q, n)) in [(b(74.0, 116.0), if m.shelf { "BACK" } else { "SKIP" }), (b(208.0, 136.0), VIEWS[w.view.min(3)]), (b(346.0, 124.0), if w.slow { "SLOW" } else { "FULL" }), (b(498.0, 164.0), if saving { "CANCEL" } else if cfg!(any(target_os = "android", target_os = "ios")) { "TO PHONE" } else { "TO VIDEO" }), (b(686.0, 196.0), match (m.shelf, folder) { (true, _) => "", (_, None) => "SAVE CLIP", (_, Some(None)) => "SAVING", (_, Some(Some(true))) => "IN CLIPS", _ => "NO ROOM" })].into_iter().enumerate().filter(|x| !x.1.1.is_empty()) { let (h, hit) = press(ui, q, ("rp", k)); slab(&p, q, if k == 0 { mix(RED, Color32::WHITE, h * 0.2) } else { mix(dark, RED, h) }); text(&p, q.center(), Align2::CENTER_CENTER, n.to_uppercase(), black(24.0 * u), if k == 4 && folder == Some(Some(true)) { GOLD } else { Color32::WHITE }); if hit { match k { 0 => done = true, 1 => { w.view = (w.view + 1) % 4; w.eye = None; } 2 => w.slow ^= true, 4 => { if !matches!(folder, Some(None | Some(true))) { w.kept = Some(self.shelve(&m.tape, about, &m.g.say)); } } _ => { #[cfg(target_arch = "wasm32")] { (w.from, w.to) = m.tape.whole(key); w.first(); w.save = Some(crate::clip::Saver::new()); w.done = false; } #[cfg(not(target_arch = "wasm32"))] { if saving { if let Some(j) = &mut self.clip { j.stop(); } } else { ask = true; } } done = false; } } } }
            let l = Rect::from_min_max(pos2(r.left() + 34.0 * u, y - 4.0 * u), pos2(r.right() - edge * u, y + 4.0 * u)); let i = ui.interact(l.expand2(vec2(10.0, 22.0) * u), egui::Id::new("scrub"), Sense::click_and_drag()); let span = (w.to - w.from).max(0.1);
            if let (true, Some(q)) = (i.is_pointer_button_down_on() || i.dragged(), i.interact_pointer_pos()) { w.t = w.from + ((q.x - l.left()) / l.width()).clamp(0.0, 0.995) * span; w.hold = true; done = false; }
            let at = |t: f32| l.left() + ((t - w.from) / span).clamp(0.0, 1.0) * l.width(); plate(&p, l, dark); plate(&p, Rect::from_min_max(l.min, pos2(at(w.t), l.bottom())), RED); p.circle_filled(pos2(at(key), l.center().y), 6.0 * u, GOLD); p.circle(Pos2::new(at(w.t), l.center().y), 11.0 * u, Color32::WHITE, Stroke::NONE);
        }
        let dim = 1.0 - (w.open / 0.25).min(1.0); if dim > 0.0 && w.save.is_none() { plate(&p, wide, fade(Color32::BLACK, dim)); }
        #[cfg(not(target_arch = "wasm32"))] if ask && !saving { self.start_clip(&w, &m.tape, about); if let Some(j) = &mut self.clip { j.tied = true; } } let _ = ask;
        if !done { m.watch = Some(w); } done
    }
    /// The replay that is up now, kept as a video from its start.
    #[cfg(not(target_arch = "wasm32"))]
    fn start_clip(&mut self, w: &Watch, tape: &Tape, about: About) {
        let key = tape.key.map_or(w.to - 1.0, |k| k.0); let (from, to) = if w.cut { (w.from, w.to) } else { tape.whole(key) }; let w = Watch { t: from, from, to, eye: None, save: None, done: false, booth: None, open: 0.5, hold: false, foul: None, kept: None, laps: if w.cut { vec![] } else { w.laps.clone() }, lap: 0, view: (w.view + 4 - w.lap % 4) % 4, ..*w }; self.clip = Some(Box::new(Job { tape: tape.clone(), w, about, to: crate::clip::Saver::new(crate::clip::Cut::fit(self.save.fine(), self.ease.shrunk(), self.rate.min(self.goal()), self.save.quick_clips)), pace: Default::default(), rush: Default::default(), tied: false, drawn: false, told: 0.0 }));
    }
    pub fn keep_clip(&mut self) { #[cfg(not(target_arch = "wasm32"))] { let Some(m) = self.game.take() else { return }; if let Some(w) = &m.watch { let about = About { teams: m.g.teams, pts: m.g.pts, open: m.g.flip || m.camp.is_some(), time: m.t }; self.start_clip(w, &m.tape, about); } self.game = Some(m); } }
    /// The next pictures of a clip, as many as there is room for, and how it went.
    #[cfg(not(target_arch = "wasm32"))]
    fn clip_step(&mut self, on: &egui::Painter, r: Rect, j: &mut Job, real: f32) {
        if j.say().1 { j.told += real; if j.to.open() { self.film(on, r, vec![], &j.to, 1.0, false); } return; }
        // Only what the game leaves over.
        crate::clip::HURRY.store(j.tied, std::sync::atomic::Ordering::SeqCst); let many = if self.shot.is_some() { 1 } else if j.tied { j.rush.step(real) } else { j.pace.step(real) };
        let mut l = vec![]; let show = j.tied && !j.drawn; let pace = 1.0 / j.to.cut().fps as f32; let key = j.tape.key.map_or(j.w.to - 1.0, |k| k.0);
        while l.len() < many && !j.drawn && j.to.room(l.len()) { let rate = j.w.rate(key); j.w.t += rate * pace; j.w.open += pace; let (w, tape, about) = (&mut j.w, &j.tape, j.about); l.push(w.look_at(tape, &about, &self.rig, pace)); if j.w.t >= j.w.to && !j.w.on() { j.drawn = true; j.to.last(); } }
        self.film(on, r, l, &j.to, 1.0, show);
    }
    /// Keeps a clip going while he plays, and says how far it has come.
    pub fn clip_on(&mut self, ctx: &egui::Context) { #[cfg(not(target_arch = "wasm32"))] {
        let Some(mut j) = self.clip.take() else { return }; if j.tied { if self.screen == crate::app::Screen::Game && self.game.as_ref().is_some_and(|m| m.watch.is_some()) { self.clip = Some(j); return; } j.tied = false; } let dt = ctx.input(|i| i.unstable_dt).min(0.25);
        self.clip_step(&ctx.layer_painter(egui::LayerId::new(egui::Order::Background, "film".into())), ctx.screen_rect(), &mut j, dt); let (line, over) = j.say(); let part = j.part();
        let r = ctx.screen_rect(); let u = (r.height() / 720.0).min(r.width() / 1200.0);
        let wide = line.len() as f32 * 11.0 + 34.0; let far = if over { 0.0 } else { 128.0 }; let q = Rect::from_min_size(pos2(r.right() - self.safe[2] - (wide + far + 14.0) * u, r.top() + self.safe[1] + 58.0 * u), vec2(wide, 44.0) * u);
        let p = ctx.layer_painter(egui::LayerId::new(egui::Order::Foreground, "clip".into())); slab(&p, q, fade(Color32::from_rgb(18, 19, 26), 0.88)); if !over { plate(&p, Rect::from_min_size(q.left_bottom() - vec2(0.0, 5.0 * u), vec2(q.width() * part, 5.0 * u)), RED); } text(&p, q.center(), Align2::CENTER_CENTER, line, black(20.0 * u), if over { GOLD } else { Color32::WHITE });
        if !over { let q = Rect::from_min_size(q.right_top() + vec2(6.0 * u, 0.0), vec2(118.0, 44.0) * u); egui::Area::new("clip stop".into()).order(egui::Order::Foreground).fixed_pos(q.min).constrain(false).show(ctx, |ui| { let (h, hit) = press(ui, q, "stop"); slab(ui.painter(), q, mix(RED, Color32::WHITE, h * 0.2)); text(ui.painter(), q.center(), Align2::CENTER_CENTER, "CANCEL", black(22.0 * u), Color32::WHITE); if hit { j.stop(); } }); }
        if j.told < 3.0 || j.to.open() { self.clip = Some(j); }
    } #[cfg(target_arch = "wasm32")] let _ = ctx; }
}
impl Job {
    /// He doesn't want it after all.
    pub fn stop(&mut self) { self.drawn = true; self.to.drop_it(); }
    fn part(&self) -> f32 { self.w.part() }
    /// How it is going, and whether it is over.
    fn say(&self) -> (String, bool) { use crate::clip::State as S; let phone = cfg!(any(target_os = "android", target_os = "ios")); match self.to.state.lock().unwrap().clone() { S::Busy | S::Written => (format!("SAVING CLIP {}%", (self.part() * 99.0) as u32), false), S::Saved => (if phone { "SAVED TO YOUR PHOTOS" } else { "CLIP SAVED TO YOUR VIDEOS" }.into(), true), S::Files => ("SAVED IN FILES, NOT PHOTOS: PHOTO ACCESS IS OFF".into(), true), S::Dropped => ("CLIP CANCELLED".into(), true), S::Failed(e) => (format!("COULDN'T SAVE THE CLIP: {}", e.to_uppercase()), true) } }
}

#[cfg(test)]
mod t {
    use super::*;
    /// Clips hold the whole play up to fifteen seconds before the moment, and a replay is longer than it was.
    #[test] fn clips_are_long() {
        let rig = crate::body::Rig::load(); let mut l = vec![]; let mut g = crate::play::Game::new([10, 11], 1, 900.0, 77, &rig); g.open(); g.auto = true; for _ in 0..12 { let mut tape = Tape::default(); g.pick_plays(None); g.line_up(&rig); g.snap(); let mut dead = 0;
            for _ in 0..1800 { g.ev.clear(); g.tick(&rig, 1.0 / 60.0); tape.roll(&g, &rig, 1.0 / 60.0); if g.phase != Phase::Live { dead += 1; if dead > 150 || g.phase == Phase::Over { break; } } } g.review = None; g.flag = None; g.advance();
            if !tape.ready() { continue; } let mut w = tape.watch(); let key = w.key; let short = w.to - w.from; (w.from, w.to) = tape.whole(key); assert!(w.to - w.from >= short - 0.01 && w.from >= 0.0 && w.to <= tape.long() + 0.01); w.t = w.from; let mut n = 0; while w.t < w.to && n < 5000 { w.t += w.rate(key) / 60.0; n += 1; } l.push((tape.long(), short, w.to - w.from, n as f32 / 60.0));
            for want in LONG { for slow in [true, false] { let runs: f32 = tape.laps(key, slow, want as f32).iter().map(|a| tape.runs(*a, key, slow)).sum(); assert!(runs > want as f32 - 2.7 && runs < want as f32 + 0.3, "asked for {want}, got {runs}"); } } }
        for x in &l { println!("play {:.1} s, replay {:.1} s of it, clip {:.1} s of it, video {:.1} s", x.0, x.1, x.2, x.3); } assert!(l.len() >= 3 && l.iter().all(|x| x.3 < 25.0) && l.iter().any(|x| x.3 > 7.0));
    }
}
