//! Catches at the edge of the field: whose feet were where, and the second look from the booth.
use crate::{body::*, live::GOAL, play::*, stadium::{HW, YD}};
use glam::*;
pub const EDGE: f32 = 0.05;
/// A catch near a line, until it is known whether he came down in the field.
#[derive(Clone, Copy, Debug)]
pub struct Toes { pub i: usize, pub t: f32, /** Which feet have been down in the field since he had it. */ pub feet: [bool; 2], pub good: bool, /** When that was settled, how near the line it was, and where. */ pub when: f32, pub gap: f32, pub spot: Vec3, pub marks: Marks }
/// Where the left foot, the right foot and anything else first came down, and how far inside the line: less than nothing is out.
pub type Marks = [Option<(Vec3, f32)>; 3];
/// Waiting for the booth.
#[derive(Clone, Copy, Debug)]
pub struct Review { pub truth: bool, /** What was called on the field. */ pub call: bool, pub score: bool, pub y: f32, pub spot: Vec3, /** How long before the whistle it happened. */ pub ago: f32, /** Who, how long after the catch it was settled, and what touched where. */ pub i: usize, pub since: f32, pub marks: Marks }
/// How far inside the lines, less than nothing when out.
pub fn inside(p: Vec3) -> f32 { (HW - EDGE - p.x.abs()).min(GOAL + 10.0 * YD - EDGE - p.y.abs()) }
/// The parts of a man a ball can run into, and how thick they are.
fn parts(rig: &Rig, arms: bool) -> Vec<(usize, usize, f32)> { let d = &rig.id; let mut l = vec![(d.pelvis, d.spine[2], 0.155), (d.spine[2], d.neck, 0.165), (d.neck, d.head, 0.12)]; for k in 0..2 { l.extend([(d.thigh[k], d.calf[k], 0.090), (d.calf[k], d.foot[k], 0.065)]); if arms { l.extend([(d.up[k], d.low[k], 0.060), (d.low[k], d.hand[k], 0.045)]); } } l }
/// The same, as they stand now: from, to and how thick.
pub fn body(rig: &Rig, g: &Guy) -> Vec<(Vec3, Vec3, f32)> { let at = &g.anim.pose.at; parts(rig, true).into_iter().map(|(x, y, r)| { let (a, b) = (at[x], at[y]); (a, if r == 0.12 { b + (b - a).normalize_or(Vec3::Z) * 0.13 } else { b }, r * g.look.tall()) }).collect() }
/// Where along this frame's flight the ball first meets him, and which way it comes off.
pub fn meets(rig: &Rig, g: &Guy, a: Vec3, b: Vec3) -> Option<(f32, Vec3)> {
    if (a.truncate() - g.p).length() > 2.2 { return None; } let at = &g.anim.pose.at; let tall = g.look.tall(); let l = parts(rig, !matches!(g.hands, Hands::Reach(_) | Hands::One(..)));
    for k in 0..=6 { let t = k as f32 / 6.0; let p = a.lerp(b, t); for (x, y, r) in &l { let (x, y) = (at[*x], at[*y]); let y = if *r == 0.12 { y + (y - x).normalize_or(Vec3::Z) * 0.13 } else { y }; let e = y - x; let q = x + e * ((p - x).dot(e) / e.length_squared().max(1e-5)).clamp(0.0, 1.0); let d = p - q; if d.length() < r * tall + 0.085 { return Some((t, d.normalize_or(Vec3::Z))); } } } None
}
/// The boxes a ball can be caught in, as places and sizes: round each hand, between them, and against the chest.
pub const HANDS: f32 = 0.19;
pub fn mitts(rig: &Rig, g: &Guy) -> [(Vec3, f32); 4] {
    let p = &g.anim.pose; let t = g.look.tall(); let palm = |i: usize| { let (f, _) = rig.palm(i); let h = rig.id.hand[i]; p.at[h] + p.rot[h] * (f * 0.08 * t) };
    let (a, b) = (palm(0), palm(1)); let near = a.distance(b); let c = p.rot[rig.id.spine[2]]; let chest = p.at[rig.id.spine[2]] + c * vec3(0.0, -0.30, 0.04) * t;
    [(a, HANDS * t), (b, HANDS * t), (crate::grip::cup(rig, p, t), if near < 0.75 { 0.21 * t } else { 0.0 }), (chest, 0.20 * t)]
}
/// Whether the ball went into his hands or chest on its way from one place to the other, seen from the man, who moves too. Never from behind him.
pub fn caught_in(rig: &Rig, g: &Guy, a: Vec3, b: Vec3, more: f32) -> bool {
    let c = g.anim.pose.rot[rig.id.spine[2]] * -Vec3::Y; let s = g.anim.pose.at[rig.id.spine[2]]; let l = mitts(rig, g);
    (0..=6).any(|k| { let p = a.lerp(b, k as f32 / 6.0); l.iter().enumerate().any(|(n, (q, r))| *r > 0.0 && p.distance(*q) < r + more && (n < 3 && p.distance(*q) < 0.20 || (p - s).dot(c) > -0.02)) })
}
/// A play sent at the edge, for a look at one.
pub fn close_one(s: u64, rig: &Rig) -> Game { let mut g = Game::new([10, 11], 0, 180.0, s * 31 + 5, rig); g.has = 0; g.auto = true; g.at = if s % 3 == 0 { 86.0 } else { 40.0 }; g.gain = 10.0; g.down = 1; g.pick_plays(Some([4, 5, 7, 0][(s % 4) as usize])); g.line_up(rig); g.ctl = 6; g }
impl Game {
    /// The ball never goes through a man: it comes off whatever it hits.
    pub fn off_body(&mut self, rig: &Rig, a: Vec3, b: Vec3, v: Vec3, t: f32) -> Option<(Vec3, Vec3, usize)> {
        let mut best: Option<(f32, Vec3, usize)> = None; for (i, g) in self.guys.iter().enumerate() { if t < 0.35 && (i == 5 || g.off && g.job == Job::Line) || self.steal == Some(i) || self.moss || /* Going up or out for it: his hands decide first. */ !g.tried && (g.dive.is_some() || g.jump.is_some()) && matches!(self.ball, Ball::Air { to, tip: false, .. } if to == Some(i)) { continue; } if let Some((k, n)) = meets(rig, g, a, b) { if (v - g.v.extend(0.0)).dot(n) < 0.0 && best.is_none_or(|q| k < q.0) { best = Some((k, n, i)); } } }
        let (k, n, i) = best?; let w = self.guys[i].v.extend(0.0); let into = (v - w).dot(n); let out = w + (v - w - n * into) * 0.55 - n * into * 0.32; let r = n.cross(v) * 1.4; self.roll = r.clamp_length_max(22.0); Some((a.lerp(b, k) + n * 0.02, out, i))
    }
    /// He has it by a line: from now on his feet decide.
    pub fn toe_line(&mut self, rig: &Rig, i: usize) { let p = self.guys[i].p; if !self.moss && self.guys[i].off && inside(p.extend(0.0)) < 1.3 { self.toes = Some(Toes { i, t: 0.0, feet: [false; 2], good: false, when: 0.0, gap: 9.0, spot: p.extend(0.0), marks: [None; 3] }); self.tap(rig, i); } }
    /// Both feet down before he goes over the line: his weight carries on out, his feet stay behind on the grass.
    fn tap(&mut self, rig: &Rig, i: usize) {
        let rim = (HW - 0.24, GOAL + 10.0 * YD - 0.24); let g = &mut self.guys[i]; if g.dive.is_some() { return; } let (tall, heft) = (g.look.tall(), g.look.heft()); let p = g.p; let out = vec2(if HW - p.x.abs() < 1.3 { p.x.signum() } else { 0.0 }, if GOAL + 10.0 * YD - p.y.abs() < 1.3 { p.y.signum() } else { 0.0 });
        let going = g.v.dot(out.normalize_or_zero()); let left = inside(p.extend(0.0)); if !g.anim.loose() { if going < 0.8 || left > going * 0.55 { return; } let v = g.v - out.normalize_or_zero() * (going - going.min(2.4)); g.trick = None; g.v = v; g.anim.fall(rig, (v * 0.9).extend(0.0), Vec3::ZERO, 1.0, tall, heft); if let Some(d) = &mut g.anim.doll { d.body.fight = 1.0; } }
        if let Some(d) = &mut g.anim.doll { d.body.tuck = true; d.body.rim = Some(rim); d.body.late = d.body.late.max(0.25); }
    }
    /// Watches his feet after such a catch. True while it isn't settled.
    pub fn feet(&mut self, rig: &Rig, dt: f32) -> bool {
        let Some(mut q) = self.toes else { return false }; if self.holder() != Some(q.i) || self.phase != Phase::Live { self.toes = None; return false; } q.t += dt;
        let g = &self.guys[q.i]; let tall = g.look.tall(); let at = &g.anim.pose.at; let id = &rig.id; let mut out: Option<(Vec3, f32)> = None;
        for k in 0..2 { for (b, r) in [(id.toes[k], rig.bones[id.toes[k]].at.z), (id.foot[k], rig.bones[id.foot[k]].at.z)] { let p = at[b]; if p.z > r * tall + 0.030 { continue; } let m = inside(p); if !q.good && if m < 0.0 { q.marks[k].is_none_or(|o| m < o.1) } else { q.marks[k].is_none() } { q.marks[k] = Some((p, m)); } if m < 0.0 { if out.is_none_or(|o| m < o.1) { out = Some((p, m)); } } else if !q.feet[k] && !q.good { q.feet[k] = true; if q.feet == [true; 2] { q.good = true; q.when = q.t; q.gap = m; q.spot = p; } } } }
        for b in [id.pelvis, id.spine[2], id.calf[0], id.calf[1], id.low[0], id.low[1]] { let p = at[b]; if p.z > 0.19 { continue; } let m = inside(p); if !q.good && q.marks[2].is_none_or(|o| m < 0.0 && m < o.1) { q.marks[2] = Some((p, m)); } if m < 0.0 { if out.is_none_or(|o| m < o.1) { out = Some((p, m)); } } else if !q.good { q.good = true; q.when = q.t; q.gap = m; q.spot = p; } }
        if let Some((p, m)) = out { if !q.good { q.when = q.t; q.gap = -m; q.spot = p; } self.toes = Some(q); self.rule(q, false); return true; }
        if q.t > 1.6 { q.good = true; } if q.good && (q.t > 1.1 || inside(self.guys[q.i].p.extend(0.0)) > 1.6) { self.toes = None; return false; } self.toes = Some(q); !q.good
    }
    /// The call on the field. Anything close goes upstairs.
    pub fn rule(&mut self, q: Toes, score: bool) {
        self.toes = None; let y = self.guys[q.i].p.y; self.ev.push(Ev::Out); let score = score || q.good && y > GOAL; let r = Review { truth: q.good, call: q.good, score, y, spot: q.spot, ago: q.t - q.when, i: q.i, since: q.when, marks: q.marks };
        if q.gap > 0.50 || self.drill.is_some() { self.stand(r); return; }
        let wrong = self.dice() < 0.40; let call = q.good ^ wrong; self.review = Some(Review { call, ..r }); self.phase = Phase::Dead(0.0); self.ev.push(Ev::Whistle); self.stop = true; self.say = if call { "Ruled a catch, under review" } else { "Ruled no catch, under review" }.into();
    }
    /// The booth has seen it: what really happened is what counts.
    pub fn judge(&mut self) { if let Some(r) = self.review.take() { self.phase = Phase::Live; self.stand(r); } }
    fn stand(&mut self, r: Review) {
        if !r.truth { self.log.undo(); if let Some(i) = self.holder() { if self.guys[i].me { let k = if self.guys[i].who.pos == "RB" { 3 } else { 0 }; self.stat[k] = self.stat[k].saturating_sub(1); self.worth -= 3.0; } } if self.guys[5].me { self.stat[0] = self.stat[0].saturating_sub(1); self.worth -= 1.0; } self.caught = false; self.down_by = None; self.whistle(None, true); if !self.say.starts_with("Two point") { self.say = "No catch, foot was out".into(); } }
        else if let (true, Some(h)) = (r.score, self.holder()) { self.score_td(h); } else { self.down_by = None; self.whistle(Some(r.y), false); self.stop = true; }
    }
}
#[cfg(test)] mod edge { use super::*;
    /// Whole drives played by themselves: the ball stays out of bodies, slams are rare, close catches go to the booth and get settled.
    #[test] fn ball_body_and_booth() {
        let rig = std::sync::Arc::new(Rig::load()); let rig2 = rig.clone(); let l: Vec<_> = (0..5u64).map(|s| { let rig = rig.clone(); std::thread::spawn(move || { let mut g = Game::new([10, 11], 1, 600.0, 4100 + s * 17, &rig); g.auto = true; let mut n = [0usize; 12];
            for _ in 0..34 { if g.phase == Phase::Over { break; } g.pick_plays(None); g.line_up(&rig); g.snap(); let (mut thr, mut slam, mut toe) = (false, false, false); let mut was = g.spot(&rig).0;
                for _ in 0..1100 { g.tick(&rig, 1.0 / 60.0); let p = g.spot(&rig).0; if let Ball::Air { t, .. } = g.ball { if t > 0.4 { n[0] += 1; let deep = g.guys.iter().any(|x| { let a = &x.anim.pose.at; let (q, e) = (a[rig.id.pelvis], a[rig.id.neck]); let d = e - q; let k = ((p - q).dot(d) / d.length_squared()).clamp(0.0, 1.0); (p - q - d * k).length() < 0.13 }); if deep { n[1] += 1; } } } was = p;
                    for e in &g.ev { match e { Ev::Throw(_) => thr = true, Ev::Catch(..) => n[3] += 1, Ev::Tackle(_) => n[4] += 1, Ev::Slam(_) => slam = true, _ => {} } } g.ev.clear(); if g.toes.is_some() { toe = true; } if let Phase::Dead(t) = g.phase { if t > 0.5 { break; } } }
                let _ = was; n[2] += thr as usize; n[5] += slam as usize; n[6] += toe as usize; if let Some(r) = g.review { n[7] += 1; n[8] += r.truth as usize; n[9] += (r.truth != r.call) as usize; let y = r.score && r.truth; g.judge(); assert!(g.review.is_none() && matches!(g.phase, Phase::Dead(_))); assert!(!y || g.say.starts_with("Touchdown"), "{}", g.say); assert!(r.truth || g.say.starts_with("No catch")); } else if g.say.starts_with("No catch") { n[10] += 1; }
                if g.phase == Phase::Live { n[11] += 1; g.whistle(None, true); } g.advance(); } n }) }).collect();
        let mut n = [0usize; 12]; for h in l { for (a, b) in n.iter_mut().zip(h.join().unwrap()) { *a += b; } }
        println!("ball in the air {} frames, {} inside a chest | throws {}, catches {}, tackles {}, slams {} | by the line {}, reviews {}, good {}, overturned {}, plainly out {} | never ended {}", n[0], n[1], n[2], n[3], n[4], n[5], n[6], n[7], n[8], n[9], n[10], n[11]);
        println!("toe rest {:?} foot rest {:?}", rig2.bones[rig2.id.toes[0]].at, rig2.bones[rig2.id.foot[0]].at);
        assert!(n[1] * 200 < n[0]); assert!(n[5] * 10 < n[4]); assert!(n[11] == 0); assert!(n[3] * 10 > n[2] * 4);
    }
    /// Of 240 plays sent at the edge some are close, go upstairs, and are settled by what his feet did. FIND=1 lists them.
    #[test] fn find_close_ones() { let show = std::env::var("FIND").is_ok(); let rig = std::sync::Arc::new(Rig::load()); let l: Vec<_> = (0..4u64).map(|c| { let rig = rig.clone(); std::thread::spawn(move || { let mut c2 = [0usize; 2]; for s in (c..240).step_by(4) { let mut g = close_one(s, &rig); let dt = 1.0 / 60.0 * crate::game::PACE[1]; let mut n = 0; while g.t <= 0.8 { g.tick(&rig, dt); } g.act(Act::Snap); while g.phase == Phase::Live && n < 900 { g.tick(&rig, dt); n += 1; } if let Some(r) = g.review { c2[r.truth as usize] += 1; if show { println!("seed {s} truth {} call {} score {} ago {:.2} spot {:.2} say {}", r.truth, r.call, r.score, r.ago, r.spot, n); } g.judge(); assert!(g.review.is_none() && matches!(g.phase, Phase::Dead(_)) && r.truth != g.say.starts_with("No catch"), "{}", g.say); } } c2 }) }).collect(); let mut n = [0usize; 2]; for h in l { let c = h.join().unwrap(); n[0] += c[0]; n[1] += c[1]; } println!("sent at the edge: {} reviews out, {} in", n[0], n[1]); assert!(n[0] > 0 && n[1] > 0 && n[0] + n[1] < 60); }
    /// The thumb stays put while the camera swings: he runs on. The thumb moves: up is away from the camera again.
    #[test] fn thumb_and_camera() { use crate::game::thumb; let (mut h, mut a) = (Vec2::ZERO, Vec2::Y); let up = vec2(0.0, 1.0); for k in 0..60 { let seen = Vec2::from_angle(k as f32 * 0.045).rotate(Vec2::Y); assert!(thumb(&mut h, &mut a, seen, up).distance(Vec2::Y) < 0.01); } let seen = -Vec2::Y; assert!(thumb(&mut h, &mut a, seen, vec2(1.0, 0.0)).distance(vec2(-1.0, 0.0)) < 0.01); thumb(&mut h, &mut a, seen, Vec2::ZERO); assert!(thumb(&mut h, &mut a, seen, up).distance(-Vec2::Y) < 0.01); }
    /// Holding the stick somewhere near right while it's in the air still gets him there; pulling hard away takes him off it.
    #[test] fn he_can_be_steered() { let rig = std::sync::Arc::new(Rig::load()); let l: Vec<_> = (0..4u64).map(|c| { let rig = rig.clone(); std::thread::spawn(move || { let mut n = [0usize; 3]; let mut far = [0.0f32; 3]; for s in 0..18u64 { for mode in 0..3 { let mut g = Game::new([10, 11], 0, 180.0, s * 71 + c * 7 + 3, &rig); g.has = 0; g.at = 40.0; g.pick_plays(Some((s % 8) as usize)); g.line_up(&rig); g.snap(); let mut end = None; for _ in 0..500 { if g.phase != Phase::Live { break; } if !g.thrown && g.t > 1.8 { g.act(Act::Throw(6 + (s % 3) as usize, false)); } if let (Ball::Air { to: Some(i), t, tip: false, .. }, Some(q)) = (g.ball, g.plan) { if g.ctl == i { let left = q.3 - t; let d = (q.2 - g.guys[i].p).normalize_or(Vec2::Y); g.stick = match mode { 0 => Vec2::ZERO, 1 => d.rotate(Vec2::from_angle(0.9)), _ => -d }; if left < 0.15 { end = Some((g.guys[i].p + g.guys[i].v * left.max(0.0)).distance(q.2)); } } } g.tick(&rig, 1.0 / 60.0); g.ev.clear(); } if let Some(e) = end { n[mode] += 1; far[mode] += e; } } } (n, far) }) }).collect(); let (mut n, mut f) = ([0; 3], [0.0; 3]); for h in l { let (a, b) = h.join().unwrap(); for k in 0..3 { n[k] += a[k]; f[k] += b[k]; } } let m = [0, 1, 2].map(|k| f[k] / n[k].max(1) as f32); println!("off the spot when it lands: hands off {:.2} m, stick 50 degrees wrong {:.2} m, pulling away {:.2} m, of {n:?}", m[0], m[1], m[2]); assert!(n[0] > 15 && m[1] < m[0] + 0.5 && m[2] > m[1] + 1.0); }
}
