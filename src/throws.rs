//! The ways to throw it, and the plays built on fooling someone: screens, play action, and the pass he may hand off instead.
use crate::{body::*, book::{Kind, Play}, play::*, stadium::HW};
use glam::*;
#[derive(Clone, Copy, PartialEq, Debug, serde::Serialize, serde::Deserialize)]
pub enum Pass { /** On a line but catchable. */ Touch, /** As hard as he can. */ Bullet, /** High, dropped in over the top. */ Lob, /** Behind the receiver, away from the man running with him. */ Back, /** Down where only his man can get it. */ Low, /** Underhand, to someone close. */ Shovel }
pub const PASSES: [(Pass, &str); 6] = [(Pass::Touch, "TOUCH"), (Pass::Bullet, "BULLET"), (Pass::Lob, "LOB"), (Pass::Back, "BACK SHLDR"), (Pass::Low, "LOW"), (Pass::Shovel, "SHOVEL")];
impl Pass {
    pub fn name(self) -> &'static str { PASSES.iter().find(|p| p.0 == self).unwrap().1 }
    pub fn next(self) -> Pass { let k = PASSES.iter().position(|p| p.0 == self).unwrap(); PASSES[(k + 1) % PASSES.len()].0 }
    /// How fast it goes over this distance, and how high it should be when it gets there.
    pub fn flight(self, d: f32) -> (f32, f32) { match self { Pass::Touch => (if d > 32.0 { 21.0 } else if d < 11.0 { 14.5 } else { 19.0 }, 1.45), Pass::Bullet => (25.5, 1.45), Pass::Lob => ((d / (0.95 + d * 0.034)).min(19.0), 1.95), Pass::Back => (22.0, 1.65), Pass::Low => (22.5, 0.80), Pass::Shovel => (13.0, 1.10) } }
    /// What a man close by costs the catch, how much easier or harder it is by itself, and how good a chance the defense has at it.
    pub fn odds(self) -> (f32, f32, f32) { match self { Pass::Touch => (1.0, 0.02, 1.0), Pass::Bullet => (0.85, -0.03, 0.75), Pass::Lob => (0.90, 0.0, 1.25), Pass::Back => (0.50, -0.02, 0.50), Pass::Low => (0.45, -0.06, 0.30), Pass::Shovel => (1.0, 0.10, 0.6) } }
}
/// The quarterback acts out a run first.
pub fn fakes(p: &Play) -> bool { p.kind == Kind::Pass && (p.name.contains("PA ") || p.name.contains("RPO")) }
/// He may hand it off after all.
pub fn choice(p: &Play) -> bool { p.kind == Kind::Pass && p.name.contains("RPO") }
/// Who a screen is for: the back, or the first of the others who stays behind the line.
pub fn screen(p: &Play) -> Option<usize> {
    if p.kind != Kind::Pass || !p.name.contains("Screen") { return None; } let short = |k: usize| p.go[k].last().is_some_and(|g| p.set[k].1 + g.1 <= 1.0);
    let back = ["HB", "Slip", "Swing"].iter().any(|n| p.name.contains(n)); if back && short(4) { return Some(10); } (0..5).find(|k| short(*k)).map(|k| 6 + k)
}
/// Who the play is drawn up for, how it is thrown to him, and when.
fn meant(p: &Play) -> Option<(usize, Pass, f32)> {
    if let Some(k) = screen(p) { return Some((k, Pass::Touch, if k == 10 { 1.15 } else { 0.85 })); }
    if p.name.contains("Shovel") { Some((10, Pass::Shovel, 0.34)) } else if p.name.contains("Back Shoulder") { Some((6, Pass::Back, 1.45)) } else if p.name.contains("Fade") { Some((6, Pass::Lob, 1.25)) } else if p.name.contains("Hail Mary") { Some((6, Pass::Lob, 2.6)) } else { None }
}
impl Game {
    /// The play is made for one man: throws it to him as soon as he is ready. True when it did.
    pub fn as_drawn(&mut self) -> bool {
        if self.steady { if self.t > 1.25 { self.hurl(6, Pass::Bullet); } return true; }
        let Some((k, how, at)) = meant(self.play) else { return false }; if self.t < at || self.t > at + 0.9 || !self.guys[k].up() || how != Pass::Lob && self.openness(k) < if how == Pass::Back { 0.5 } else { 0.9 } { return self.t < at && self.near(self.guys[5].p, false).1 > 1.3; }
        self.hurl(k, how); true
    }
    /// The passer's own choice of how: hard over the middle, up over the top when he is covered deep, behind the shoulder when he is run with.
    pub fn suits(&mut self, k: usize, hard: bool) -> Pass {
        let x = self.dice();
        let (g, me) = (&self.guys[k], &self.guys[5]); let d = g.p.distance(me.p); let (r, near) = self.near(g.p, false); let q = &self.guys[r]; let deep = g.v.y > 5.0 && g.p.y > self.start + 9.0; let with = near < 1.7 && q.v.dot(g.v) > 0.0; let press = self.near(me.p, false).1;
        if self.moss { return if hard { Pass::Bullet } else { Pass::Touch }; } if d < 6.5 && g.p.y < self.start + 1.0 && press < 2.6 { Pass::Shovel } else if deep && with && q.p.y >= g.p.y - 0.3 && x < 0.45 { Pass::Back } else if deep && d > 17.0 && x < 0.60 { Pass::Lob } else if with && !deep && x < 0.22 { Pass::Low } else if hard { Pass::Bullet } else { Pass::Touch }
    }
    pub fn hurl(&mut self, k: usize, how: Pass) { let (c, was) = (self.ctl, self.style); self.ctl = 5; self.style = how; self.act(Act::Throw(k, false)); self.ctl = c; self.style = was; }
    /// Arm back, shoulder forward, and the ball stays in his hand. Whoever was reading his eyes jumps at it.
    pub fn pump(&mut self) {
        if self.thrown || self.ran || self.holder() != Some(5) || self.guys[5].throw.is_some() || self.pumped < 1.3 { return; } self.pumped = 0.0; self.plan = None; self.guys[5].throw = Some(-0.30); let me = self.guys[5].p; let f = way_of(self.guys[5].yaw);
        for k in 11..22 { let g = &self.guys[k]; if g.job == Job::Rush || g.foe.is_some() || !g.up() { continue; } let bites = 0.62 - g.skill.cover * 0.45 + if (g.p - me).normalize_or_zero().dot(f) > 0.5 { 0.12 } else { 0.0 }; if self.dice() < bites { let g = &mut self.guys[k]; g.wait = 0.28; g.v *= 0.35; g.anim.shove(-f * 1.4); } }
    }
    /// Hands it to the back after all, when the play leaves him that.
    pub fn can_give(&self) -> bool { choice(self.play) && !self.thrown && !self.ran && self.holder() == Some(5) && self.guys[5].throw.is_none() && self.t > 0.18 && self.t < 1.15 && self.guys[10].up() }
    pub fn give(&mut self) { if !self.can_give() { return; } if self.guys[10].p.distance(self.guys[5].p) > 1.6 { self.gives = true; return; } self.gives = false; self.ball = Ball::Held(10); self.handed = true; self.ran = true; self.ev.push(Ev::Hand(10)); if self.on_offense() && self.solo.is_none() { self.ctl = 10; } }
    /// Where he acts as if he had it: the back comes past, and the hands go to his belly.
    pub fn mesh(&mut self, dt: f32) -> bool {
        if !fakes(self.play) || self.t > 0.95 || self.guys[5].throw.is_some() { return false; } if (!self.user(5) || self.auto) && self.t >= 0.30 && self.t - dt < 0.30 && self.can_give() && self.dice() < 0.42 { self.gives = true; } if self.gives { self.give(); if self.ran { return true; } }
        let (me, b) = (self.guys[5].p, self.guys[10].p); let g = &mut self.guys[5]; let near = 1.0 - ramp(b.distance(me), 0.9, 2.0); if near > 0.1 { let to = (b - me).normalize_or(way_of(g.yaw)); g.hands = Hands::Reach((me + to * 0.48).extend(1.02)); g.bend = 0.28 * near; g.crouch = 0.06; } self.go(5, Vec2::ZERO, dt); true
    }
    /// The back runs his fake first, right past the passer, and only then his route.
    pub fn sells(&mut self, i: usize, dt: f32) -> bool {
        if i != 10 || !fakes(self.play) || self.handed || self.thrown || self.t > 0.80 { return false; } let me = self.guys[i].p; let q = self.guys[5].p; let s = (me.x - q.x).signum() * if self.play.gun { 1.0 } else { 0.4 }; let to = if self.t < 0.45 { q + vec2(s * 0.62, 0.35) } else { vec2(q.x - s * 1.2, self.start - 0.4) }; self.guys[i].hands = Hands::Hold; self.chase(i, to, dt); true
    }
    /// A man in the middle of the defense who takes the fake steps up to stop a run that isn't there.
    pub fn fooled(&mut self, i: usize, dt: f32) -> bool {
        if !fakes(self.play) || self.ran || self.thrown || self.t < 0.38 || self.guys[i].job == Job::Rush || self.guys[i].p.y > self.start + 8.0 { return false; } let g = &self.guys[i]; let mix = ((i as f32 * 12.9898 + self.start * 3.7 + self.at).sin() * 43758.547).rem_euclid(1.0); if mix > 1.02 - g.skill.cover * 0.55 || self.t > 0.62 + mix * 0.40 { return false; }
        let to = vec2(self.guys[10].p.x, self.start + 1.2); let v = (to - g.p).normalize_or_zero() * g.top() * 0.72; self.go(i, v, dt); true
    }
    /// On a screen three of the line let their men go by, and get out in front of the man it is thrown to.
    pub fn convoy(&mut self, i: usize, hold: Option<usize>, dt: f32) -> bool {
        let Some(k) = screen(self.play) else { return false }; if !(1..=3).contains(&i) || self.t < if k == 10 { 0.85 } else { 0.30 } || hold.is_some_and(|h| h != 5) { return false; }
        if let Some(f) = self.guys[i].foe.take() { self.guys[f].foe = None; self.guys[i].beat = 0.0; } let q = self.guys[k].p; let side = q.x.signum(); let to = vec2((q.x + side * (i as f32 - 2.0) * 2.6).clamp(2.0 - HW, HW - 2.0), self.start.max(q.y) + 3.4 + (i % 2) as f32 * 1.6); self.chase(i, to, dt); self.guys[i].hands = Hands::Ready; true
    }
}
#[cfg(test)] mod t { use super::*; use crate::book::*;
    /// Every kind of pass gets there, looks different on the way, and is caught often enough to be worth throwing.
    #[test] fn every_way_to_throw() {
        let rig = std::sync::Arc::new(Rig::load()); let l: Vec<_> = PASSES.iter().map(|x| { let (how, rig) = (x.0, rig.clone()); std::thread::spawn(move || { let (mut n, mut got, mut pick, mut top, mut time) = (0, 0, 0, 0.0f32, 0.0f32);
            for s in 0..26u64 { let mut g = Game::new([10, 11], 1, 600.0, 70 + s * 991, &rig); g.auto = true; g.must = None; g.at = 40.0; g.pick_plays(Some(if how == Pass::Shovel { 2 } else { [0, 2, 14][s as usize % 3] })); g.line_up(&rig); g.snap(); g.hurry = 99.0; let to = if how == Pass::Shovel { 10 } else { 6 }; let mut k = 0; let (mut hi, mut out, mut land) = (0.0f32, None, 0);
                while g.phase == Phase::Live && k < 900 { if k == if how == Pass::Shovel { 24 } else { 100 } && g.holder() == Some(5) { let to = if how == Pass::Shovel { to } else { (6..10).max_by(|a, b| g.openness(*a).total_cmp(&g.openness(*b))).unwrap() }; g.hurl(to, how); } g.ev.clear(); g.tick(&rig, 1.0 / 60.0); k += 1; for e in &g.ev { match e { Ev::Throw(_) => out = Some(k), Ev::Catch(..) => land = 1, Ev::Pick(_) if g.turned == 0.0 => land = 2, _ => {} } } if let Ball::Air { p, tip: false, t, .. } = g.ball { hi = hi.max(p.z); if out.is_some() { time = time.max(0.0) + if t > 0.0 { 1.0 / 60.0 } else { 0.0 }; } } if land > 0 { break; } }
                if out.is_some() { n += 1; got += (land == 1) as i32; pick += (land == 2) as i32; top += hi; } } (how, n, got, pick, top / n.max(1) as f32, time / n.max(1) as f32) }) }).collect();
        let l: Vec<_> = l.into_iter().map(|h| h.join().unwrap()).collect(); for (how, n, got, pick, top, time) in &l { println!("pass {how:?}: {n} thrown, {got} caught, {pick} picked, {top:.1} high, {time:.2} s"); } for x in &l { assert!(x.1 > 10 && x.2 * 3 > x.1, "{:?}", x.0); } assert!(l[2].4 > l[1].4 + 1.0, "a lob goes over, a bullet through");
    }
    #[test] #[ignore] fn one_screen() { let rig = Rig::load(); for k in [46usize, 49, 57] { let mut g = Game::new([10, 11], 1, 600.0, 11, &rig); g.auto = true; g.must = None; g.at = 40.0; g.play = coded(k); g.line_up(&rig); g.snap(); let to = meant(g.play).unwrap().0; println!("== {} to {to}", g.play.name); for n in 0..300 { g.ev.clear(); g.tick(&rig, 1.0 / 60.0); let r = |q: Vec2| format!("{:.1},{:.1}", q.x, q.y - g.start); if n % 10 == 0 || g.ev.iter().any(|e| !matches!(e, Ev::Step(_))) { println!("{:.2} qb {} him {} v {:.1} open {:.1} ball {} line {} {} {} ev {:?}", g.t, r(g.guys[5].p), r(g.guys[to].p), g.guys[to].v.length(), g.openness(to), match g.ball { Ball::Air { p, .. } => format!("{} z {:.1}", r(p.truncate()), p.z), Ball::Held(i) => format!("held {i}"), _ => "-".into() }, r(g.guys[1].p), r(g.guys[2].p), r(g.guys[3].p), g.ev.iter().filter(|e| !matches!(e, Ev::Step(_))).collect::<Vec<_>>()); } if g.phase != Phase::Live { break; } } } }
    /// The trick plays do what they are for.
    #[test] fn screens_and_fakes() {
        let rig = std::sync::Arc::new(Rig::load()); let l: Vec<_> = [0, 1, 6, 13].into_iter().chain(46..PLAYS.len()).map(|k| { let rig = rig.clone(); std::thread::spawn(move || { let (mut caught, mut yards, mut front, mut gave) = (0, 0.0, 0, 0); let many = if screen(coded(k)).is_some() { 48 } else { 16u64 };
            for s in 0..many { let mut g = Game::new([10, 11], 1, 600.0, 11 + s * 577, &rig); g.auto = true; g.must = None; g.at = 40.0; g.pick_plays(None); g.play = coded(k); g.cover = COVERS[s as usize % 8].2; g.line_up(&rig); g.snap(); let mut n = 0; let mut y = 0.0; let mut how = String::new(); while g.phase == Phase::Live && n < 1200 { g.ev.clear(); g.tick(&rig, 1.0 / 60.0); n += 1; for e in &g.ev { if !matches!(e, Ev::Step(_) | Ev::Snap) { how += &format!("{e:?}@{:.1} ", g.t); } if let Ev::Catch(i, _) = e { caught += 1; let q = g.guys[*i].p; front += (1..10).filter(|j| *j != 5 && *j != *i && matches!(g.guys[*j].job, Job::Line | Job::Lead)).filter(|j| { let d = g.guys[*j].p - q; d.y > -0.5 && d.length() < 9.0 }).count(); } if let Ev::Hand(_) = e { gave += 1; } } if let Some(h) = g.holder() { if g.guys[h].off && h != 5 { y = g.guys[h].p.y - g.start; } } } if k == 57 && std::env::var("SAY").is_ok() { println!("say {k} {s} {how}"); } assert!(n < 1200, "{}", coded(k).name); yards += y; }
            (k, caught * 16 / many as i32, yards / many as f32, front as f32 / caught.max(1) as f32, gave) }) }).collect(); let l: Vec<_> = l.into_iter().map(|h| h.join().unwrap()).collect(); for &(k, caught, y, front, gave) in &l { println!("trick {:18} caught {caught} of 16, {y:.1} m a play, {front:.1} linemen in front, handed off {gave}", coded(k).name); } for &(k, caught, y, front, gave) in &l { let _ = caught; if screen(coded(k)).is_some() { assert!(caught >= 8 && front > 0.45 && y > 1.0); } if choice(coded(k)) { assert!((1..16).contains(&gave)); } }
    }
}
