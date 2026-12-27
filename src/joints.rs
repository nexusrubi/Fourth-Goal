//! What a human joint can do. Everything that is drawn goes through here, whatever moved it: nobody's knee, elbow, ankle, hip, shoulder, wrist, back or neck ever goes farther than a real one.
use crate::body::{Pose, Rig, NB};
use glam::{vec3, Quat, Vec3};
fn deg(d: f32) -> f32 { d.to_radians() }
fn ramp(x: f32, a: f32, b: f32) -> f32 { let t = ((x - a) / (b - a)).clamp(0.0, 1.0); t * t * (3.0 - 2.0 * t) }
fn turn_about(q: Quat, n: Vec3) -> f32 { let q = if q.w < 0.0 { -q } else { q }; 2.0 * vec3(q.x, q.y, q.z).dot(n).atan2(q.w) }
/// Soft at the end of its travel: the last few degrees come slowly, so nothing snaps against a stop.
fn soft(a: f32, lo: f32, hi: f32) -> f32 { let k = deg(6.0).min((hi - lo) * 0.25); if a > hi - k { hi - k * (-(a - hi + k) / k).exp() } else if a < lo + k { lo + k * (-(lo + k - a) / k).exp() } else { a } }
#[derive(Clone, Copy)]
enum Kind { /** Folds one way round this, from straight: how far, and how much to the side. */ Fold { n: Vec3, from: Vec3, most: f32 }, Ankle, Hip(f32), Arm(f32), Cone(Vec3, f32) }
#[derive(Clone, Copy)]
struct Joint { /** The bone it hangs from, and the one that moves. */ up: usize, b: usize, dir: Vec3, kind: Kind, /** Round its own length, either way. */ turn: f32 }
pub struct Joints { l: Vec<Joint> }
pub const NAMES: [&str; 15] = ["back", "chest", "neck", "shoulder L", "elbow L", "wrist L", "shoulder R", "elbow R", "wrist R", "hip L", "knee L", "ankle L", "hip R", "knee R", "ankle R"];
impl Kind {
    /// The nearest direction the joint allows.
    fn keep(self, d: Vec3, dir: Vec3) -> Vec3 { match self {
        Kind::Fold { n, from, most } => { let side = d.dot(n).clamp(-0.035, 0.035); let z = (from - n * from.dot(n)).normalize_or(dir); let f = (d - n * d.dot(n)).normalize_or(z); let a = z.cross(f).dot(n).atan2(z.dot(f)); let a = if a < -1.6 { most } else { a.clamp(0.0, most) }; (Quat::from_axis_angle(n, a) * z * (1.0 - side * side).sqrt() + n * side).normalize() }
        Kind::Ankle => { let up = d.z.atan2(-d.y); let up = if up > 2.2 { up - std::f32::consts::TAU } else { up }; let up = soft(up, -deg(40.0), deg(24.0)); let side = d.x.clamp(-0.17, 0.17); let c = (1.0 - side * side).sqrt(); vec3(side, -up.cos() * c, up.sin() * c) }
        // Up in front as far as his chest, thirty degrees back, half as far across as out.
        Kind::Hip(s) => { let mut d = d; for _ in 0..24 { let was = d; d.y = d.y.min(0.36); d.x = s * (d.x * s).clamp(-0.22, 0.58); d.z = d.z.min(0.50 - 0.62 * ramp(d.y, -0.7, -0.1)); d = d.normalize_or(dir); if (d - was).length_squared() < 1e-9 { break; } } d }
        Kind::Arm(s) => { let mut d = d; for _ in 0..24 { let was = d; let back = 0.22 + 0.42 * (-d.z).clamp(0.0, 1.0) + 0.13 * d.z.clamp(0.0, 1.0); d.y = d.y.min(back); d.x = s * (d.x * s).max(-0.64 + 0.45 * ramp(d.y, -0.45, 0.10)); d = d.normalize_or(dir); if (d - was).length_squared() < 1e-9 { break; } } d }
        Kind::Cone(c, most) => { let a = c.angle_between(d); if a <= most { d } else { Quat::from_axis_angle(c.cross(d).normalize_or(c.any_orthonormal_vector()), most) * c } }
    } }
}
impl Joints {
    pub fn new(rig: &Rig) -> Joints {
        let id = &rig.id; let a = |b: usize| rig.bones[b].at; let z = Vec3::Z; let mut l = vec![];
        l.push(Joint { up: id.pelvis, b: id.spine[0], dir: z, kind: Kind::Cone(vec3(0.0, -0.17, 1.0).normalize(), deg(36.0)), turn: deg(25.0) }); l.push(Joint { up: id.spine[0], b: id.spine[2], dir: z, kind: Kind::Cone(vec3(0.0, -0.17, 1.0).normalize(), deg(36.0)), turn: deg(30.0) }); l.push(Joint { up: id.spine[2], b: id.head, dir: z, kind: Kind::Cone(vec3(0.0, -0.05, 1.0).normalize(), deg(48.0)), turn: deg(70.0) });
        for q in 0..2 { let s = if q == 0 { 1.0 } else { -1.0 }; let (u, v) = ((a(id.low[q]) - a(id.up[q])).normalize(), (a(id.hand[q]) - a(id.low[q])).normalize()); let n = u.cross(v); let n = if n.length() > 0.12 { n } else { u.cross(-Vec3::Y) }.normalize(); let palm = rig.palm(q).0;
            l.push(Joint { up: id.spine[2], b: id.up[q], dir: u, kind: Kind::Arm(s), turn: deg(100.0) }); l.push(Joint { up: id.up[q], b: id.low[q], dir: v, kind: Kind::Fold { n, from: u, most: deg(143.0) }, turn: deg(95.0) }); l.push(Joint { up: id.low[q], b: id.hand[q], dir: palm, kind: Kind::Cone(palm, deg(60.0)), turn: deg(35.0) }); }
        for q in 0..2 { let s = if q == 0 { 1.0 } else { -1.0 }; let (u, v) = ((a(id.calf[q]) - a(id.thigh[q])).normalize(), (a(id.foot[q]) - a(id.calf[q])).normalize());
            l.push(Joint { up: id.pelvis, b: id.thigh[q], dir: u, kind: Kind::Hip(s), turn: deg(34.0) }); l.push(Joint { up: id.thigh[q], b: id.calf[q], dir: v, kind: Kind::Fold { n: u.cross(Vec3::Y).normalize_or(Vec3::X), from: u, most: deg(132.0) }, turn: deg(5.0) }); l.push(Joint { up: id.calf[q], b: id.foot[q], dir: -Vec3::Y, kind: Kind::Ankle, turn: deg(12.0) }); }
        Joints { l }
    }
    fn apart(j: &Joint, rel: Quat) -> (Vec3, Quat, f32) { let d = (rel * j.dir).normalize(); let swing = Quat::from_rotation_arc(j.dir, d); (d, swing, turn_about((rel * swing.inverse()).normalize(), d)) }
    /// How many degrees each joint is past what it can do.
    pub fn past(&self, p: &Pose) -> [f32; 15] { std::array::from_fn(|k| { let j = &self.l[k]; let (d, _, t) = Self::apart(j, p.rot[j.up].inverse() * p.rot[j.b]); d.angle_between(j.kind.keep(d, j.dir)).max(t.abs() - j.turn).max(0.0).to_degrees() }) }
    /// Puts every joint back where a real one could be. False if nothing was wrong.
    pub fn fix(&self, rig: &Rig, p: &mut Pose, tall: f32) -> bool {
        let old = p.rot; let mut any = false; let mut new: [Option<Quat>; NB] = [None; NB];
        for j in &self.l { let rel = (old[j.up].inverse() * old[j.b]).normalize(); let (d, _, t) = Self::apart(j, rel); let k = j.kind.keep(d, j.dir); /* Past its end it eases back rather than jumping from one end to the other when it has gone all the way round. */ let u = if t.abs() > j.turn { t.signum() * j.turn * ((std::f32::consts::PI - t.abs()) / 0.45).clamp(0.0, 1.0) } else { t }; if d.angle_between(k) > 0.004 || (t - u).abs() > 0.004 { new[j.b] = Some((Quat::from_axis_angle(k, u) * Quat::from_rotation_arc(j.dir, k)).normalize()); any = true; } }
        if !any { return false; }
        // Bones come after the ones they hang from. A joint across two bones moves the ones between along.
        for b in 0..NB { let up = rig.bones[b].up; if up == usize::MAX { continue; } p.rot[b] = match (new[b], self.l.iter().find(|j| j.b == b)) { (Some(q), Some(j)) => p.rot[j.up] * q, (None, Some(j)) => p.rot[j.up] * (old[j.up].inverse() * old[b]), _ => p.rot[up] * (old[up].inverse() * old[b]) }.normalize(); }
        *p = rig.place(p.at[0], &p.rot, tall); true
    }
}
#[cfg(test)]
mod t {
    use super::*; use crate::{game::*, live::*, play::*};
    /// Whole plays, everyone on the field: how far each joint goes past a real one's end, and how many good throws are held.
    #[test] fn bodies_stay_whole() {
        let rig = std::sync::Arc::new(Rig::load()); let seeds: Vec<u64> = (0..4).collect(); let l: Vec<_> = seeds.into_iter().map(|s| { let rig = rig.clone(); std::thread::spawn(move || {
            let js = Joints::new(&rig); let mut worst = [[0.0f32; 15]; 3]; let mut often = [[0u32; 15]; 3]; let mut all = [0u32; 3]; let mut g = Game::new([10, 11], 0, 900.0, 40 + s, &rig); g.auto = true; let (mut thrown, mut held, mut fell, mut time) = (0, 0, 0, 0.0f64); let mut ticks = 0;
            for _ in 0..12 { g.must = None; g.at = g.at.clamp(20.0, 60.0); g.down = g.down.min(3); g.pick_plays(None); g.line_up(&rig); g.snap(); for _ in 0..800 { let t = std::time::Instant::now(); g.tick(&rig, 1.0 / 60.0); time += t.elapsed().as_secs_f64(); ticks += 1; for e in g.ev.drain(..) { match e { Ev::Throw(_) => thrown += 1, Ev::Catch(..) => held += 1, Ev::Drops | Ev::Broken(_) => fell += 1, _ => {} } }
                for m in &g.guys { let k = match &m.anim.doll { None => 0, Some(d) if d.up.is_some() => 2, _ => 1 }; all[k] += 1; for (n, x) in js.past(&m.anim.pose).into_iter().enumerate() { worst[k][n] = worst[k][n].max(x); if x > 3.0 { often[k][n] += 1; } } } if matches!(g.phase, Phase::Dead(t) if t > 1.5) { break; } } if g.phase == Phase::Over { break; } g.phase = Phase::Set; g.advance(); }
            (worst, often, all, thrown, held, fell, time / ticks as f64) }) }).collect();
        let (mut w, mut o, mut a) = ([[0.0f32; 15]; 3], [[0u32; 15]; 3], [0u32; 3]); let (mut th, mut he, mut fe, mut ms) = (0, 0, 0, 0.0); for h in l { let r = h.join().unwrap(); for k in 0..3 { a[k] += r.2[k]; for n in 0..15 { w[k][n] = w[k][n].max(r.0[k][n]); o[k][n] += r.1[k][n]; } } th += r.3; he += r.4; fe += r.5; ms += r.6 * 250.0; }
        for (k, name) in ["on his feet", "loose", "getting up"].iter().enumerate() { println!("{name} ({}):", a[k]); for n in 0..15 { if w[k][n] > 0.5 { println!("   {:<11} {:5.1} degrees too far at worst, over 3 in {:.2}%", NAMES[n], w[k][n], o[k][n] as f32 * 100.0 / a[k].max(1) as f32); } } }
        println!("{th} thrown, {he} caught, {fe} hit hands and fell; a tick takes {ms:.2} ms"); let far = w.iter().flatten().fold(0.0f32, |a, b| a.max(*b)); assert!(far < 2.0, "{far} degrees");
    }
    /// Passes get caught in all sorts of ways, and a man hit in the air loses his body without being thrown across the field.
    #[test] fn caught_all_ways() { use crate::play::Way::*;
        let rig = std::sync::Arc::new(Rig::load()); let show = std::env::var("FIND").is_ok(); let l: Vec<_> = (0..4u64).map(|c| { let rig = rig.clone(); std::thread::spawn(move || { let mut n = [[0u32; 2]; 7]; let (mut hits, mut far, mut quick) = (0, 0.0f32, 0.0f32); let mut near = [0u32; 4]; for s in 0..34u64 { let seed = s * 53 + c * 11 + 5; let mut g = Game::new([10, 11], 0, 300.0, seed, &rig); g.auto = true; g.has = 0; g.at = 40.0; g.pick_plays(Some((s % 8) as usize)); g.line_up(&rig); g.snap(); let mut from = vec![None; 22]; let mut gap = 9.0f32; let mut last = String::new(); let mut near_by = (9.0f32,); let mut way = None; let mut open = true; let mut got = false;
            for f in 0..800 { g.tick(&rig, 1.0 / 60.0 * PACE[1]); if let (true, Ball::Air { to: Some(k), p, t, v, .. }) = (true, g.ball) { let m = &g.guys[k]; let c = m.anim.pose.at[rig.id.spine[2]]; let d = p - c; if d.length() < near_by.0 { gap = g.guys[11..].iter().filter(|o| o.p.distance(m.p) < 9.0).map(|o| o.p.distance(m.p)).fold(9.0, f32::min); let h = |i: usize| m.anim.pose.at[rig.id.hand[i]].distance(p); near_by.0 = d.length(); let fw = crate::body::way_of(m.yaw); last = format!("nearest chest {:.2} (ahead {:.2} side {:.2} up {:.2}) hands {:.2} {:.2} {:?} dive {} jump {} loose {} t {t:.2} ball {:.1} he {:.1} at {:.1} {:.1}", d.length(), d.truncate().dot(fw), d.truncate().dot(fw.perp()), d.z, h(0), h(1), m.hands, m.dive.is_some(), m.jump.is_some(), m.anim.loose(), v.length(), m.v.length(), m.p.x, m.p.y); } } for e in std::mem::take(&mut g.ev) { match e { Ev::Throw(_) => { way = Some([Round, Over, Side, Up, One, Out, Low].iter().position(|w| *w == g.way).unwrap()); n[way.unwrap()][0] += 1; if let Ball::Air { to: Some(k), .. } = g.ball { open = (11..22).all(|d| g.guys[d].p.distance(g.guys[k].p) > 1.8); } } Ev::Miss | Ev::Drops | Ev::Broken(_) | Ev::Pick(_) | Ev::Tackle(_) | Ev::Out if show && way.is_some() && !g.caught => { println!("seed {seed} play {} frame {f} {:?} {e:?} open {open} {last}", s % 8, g.way); } Ev::Catch(..) => { if let Some(w) = way { n[w][1] += 1; got = true; if show { println!("seed {seed} play {} frame {f} {:?}", s % 8, g.way); } } } _ => {} } }
                for (i, m) in g.guys.iter().enumerate() { if let Some(d) = &m.anim.doll { if d.body.clipped { let v = d.v[0].length(); if from[i].is_none() { from[i] = Some(m.p); hits += 1; if show { println!("seed {seed} play {} frame {f} HIT IN THE AIR {i} at {v:.1}", s % 8); } } quick = quick.max(v); far = far.max(m.p.distance(from[i].unwrap())); } } } if matches!(g.phase, Phase::Dead(t) if t > 1.0) { break; } } if way.is_some() { let k = if gap > 1.3 { 0 } else { 2 }; near[k] += 1; near[k + 1] += got as u32; if show && !got { println!("seed {seed} NOT CAUGHT gap {gap:.1} {last}"); } } } (n, hits, far, quick, near) }) }).collect();
        let mut n = [[0u32; 2]; 7]; let (mut hits, mut far, mut quick) = (0, 0.0f32, 0.0f32); let mut near = [0u32; 4]; for h in l { let r = h.join().unwrap(); for k in 0..7 { for j in 0..2 { n[k][j] += r.0[k][j]; } } for k in 0..4 { near[k] += r.4[k]; } hits += r.1; far = far.max(r.2); quick = quick.max(r.3); }
        println!("thrown and caught: round {:?} over {:?} side {:?} up {:?} one hand {:?} laid out {:?} off his shoes {:?} | hit in the air {hits}, slid {far:.1} m at most, {quick:.1} m/s at most | open {}/{} covered {}/{}", n[0], n[1], n[2], n[3], n[4], n[5], n[6], near[1], near[0], near[3], near[2]); assert!(n.iter().filter(|x| x[1] > 0).count() >= 6 && hits > 0 && far < 8.0 && quick < 11.0);
    }
}
#[cfg(test)]
mod roll {
    use crate::play::*;
    /// Turned over in the air with the ball: some of them are up again and gone, and nobody stays down for good without a whistle.
    #[test]
    fn over_and_up() {
        let rig = crate::body::Rig::load(); let dt = 1.0 / 60.0 * crate::game::PACE[1];
        let got: Vec<String> = std::thread::scope(|s| { let h: Vec<_> = (0..4u64).map(|k| { let rig = &rig; s.spawn(move || { let mut o = vec![]; for seed in (0..320u64).filter(|x| x % 4 == k) { let (play, seed) = ((seed / 4 % 8) as usize, seed * 53 + 7);
            let mut g = Game::new([10, 11], 0, 300.0, seed, rig); g.auto = true; g.has = 0; g.at = 40.0; g.pick_plays(Some(play)); g.line_up(rig); g.snap(); let mut wrap = None; let mut over: Option<usize> = None; let mut up = None;
            for f in 0..1100 { g.ev.clear(); g.tick(rig, dt); if wrap.is_none() && g.grab.iter().any(|x| g.guys[x.1].anim.doll.as_ref().is_some_and(|d| d.body.clipped)) { wrap = Some(f); } if let Ball::Held(h) = g.ball { let a = &g.guys[h].anim; if over.is_none() && a.doll.as_ref().is_some_and(|d| d.body.curl.is_some()) { over = Some(f); } if over.is_some_and(|x| f > x + 40) && up.is_none() && !a.loose() && g.phase == Phase::Live { up = Some(f); } } if matches!(g.phase, Phase::Dead(_)) { break; } }
            if std::env::var("FIND").is_ok() { println!("{} {play} wrap {wrap:?} caught {} {:?} t {:.1} {:?} {}", seed, g.caught, g.way, g.t, g.phase, g.say); } if let Some(f) = over { assert!(!matches!(g.phase, Phase::Live), "{seed}: never whistled"); o.push(format!("{seed} {play} over {f} up {up:?} {}", g.say)); } } o }) }).collect(); h.into_iter().flat_map(|h| h.join().unwrap()).collect() });
        for l in &got { println!("{l}"); } let up = got.iter().filter(|l| l.contains("Some")).count(); println!("turned over {}, up and running {up}", got.len()); assert!(got.len() >= 12 && up >= 3);
    }
}
/// A man in the air when the whistle goes comes down before he gets up.
#[cfg(test)] mod lands { #[test] fn before_he_rises() { let rig = crate::body::Rig::load(); let mut n = 0; for s in 0..24u64 { let mut g = crate::play::Game::new([10, 11], 0, 300.0, if s == 0 { 2869 } else { s * 53 + 7 }, &rig); g.auto = true; g.has = 0; g.at = 40.0; g.pick_plays(Some((s as usize * 5 + 5) % 14)); g.line_up(&rig); g.snap(); let mut was = [false; 22];
    for _ in 0..520 { g.ev.clear(); g.tick(&rig, 1.0 / 60.0 * crate::game::PACE[1]); for i in 0..22 { let Some(d) = &g.guys[i].anim.doll else { was[i] = false; continue }; if d.up.is_some() && !was[i] { was[i] = true; n += 1; /* Bumped while he stands there is not the air. */ let stands = d.p[14].z.min(d.p[15].z) < 0.15 && d.v[0].z.abs() < 0.6; assert!(d.p[0].z < 0.62 || stands, "seed {s} man {i} gets up from {:.2}", d.p[0].z); } } } } println!("{n} got up"); assert!(n > 10); } }
