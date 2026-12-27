//! Bodies that fall the way real ones do: sixteen solid parts each, held at the joints by muscles, that step to keep their balance, grab hold and break their fall.
use crate::body::{ramp, Pose, Rig, Tackle, NB};
use glam::{vec3, Quat, Vec3};
use std::f32::consts::PI;

pub const PELVIS: usize = 0; pub const BELLY: usize = 1; pub const CHEST: usize = 2; pub const HEAD: usize = 3; pub const ARM: usize = 4; pub const FORE: usize = 6; pub const HAND: usize = 8; pub const THIGH: usize = 10; pub const SHIN: usize = 12; pub const FOOT: usize = 14;
const N: usize = 16;
const H: f32 = 1.0 / 600.0;
const STEP: f32 = 0.21;
/// How fast a tackler tries to run someone over, in metres a second.

#[derive(Clone, Copy)]
struct Solid { m: f32, im: f32, /** How easily it turns, around its own axes. */ ii: Vec3, own: Quat, x: Vec3, q: Quat, v: Vec3, w: Vec3, x0: Vec3, q0: Quat, /** Middle and ends from the middle, at rest. */ mid: Vec3, a: Vec3, b: Vec3, r: f32 }
impl Solid {
    fn at(&self, p: Vec3) -> Vec3 { self.x + self.q * p }
    fn was(&self, p: Vec3) -> Vec3 { self.x0 + self.q0 * p }
    fn less(&self, t: Vec3) -> Vec3 { let r = self.q * self.own; r * ((r.inverse() * t) * self.ii) }
    fn give(&self, arm: Vec3, n: Vec3) -> f32 { let c = arm.cross(n); self.im + c.dot(self.less(c)) }
    fn shove(&mut self, arm: Vec3, j: Vec3) { self.x += j * self.im; self.spin(arm.cross(j)); }
    fn spin(&mut self, j: Vec3) { let t = self.less(j); self.q = (Quat::from_scaled_axis(t) * self.q).normalize(); }
    fn force(&mut self, arm: Vec3, f: Vec3) { self.v += f * self.im * H; self.w += self.less(arm.cross(f)) * H; }
    fn torque(&mut self, t: Vec3) { self.w += self.less(t) * H; }
    fn speed(&self, arm: Vec3) -> Vec3 { self.v + self.w.cross(arm) }
    fn low(&self) -> f32 { self.at(self.a).z.min(self.at(self.b).z) - self.r }
}
#[derive(Clone, Copy)]
enum Limit { /** No farther from this direction than this. */ Cone(Vec3, f32), /** Folds one way around this. */ Fold(Vec3, f32), /** A shoulder: out to this side, not far across the chest, and hardly behind the back. */ Arm(f32), /** A hip: far up in front, a little back and in, some way out to this side. */ Hip(f32), /** An ankle: toes up a little, down further, and hardly to either side. */ Ankle }
impl Limit {
    fn keep(self, d: Vec3, dir: Vec3) -> Vec3 { match self {
        Limit::Hip(s) => { let mut d = d; for _ in 0..3 { d.y = d.y.min(0.26); d.x = s * (d.x * s).clamp(-0.18, 0.50); d.z = d.z.min(0.30 - 0.60 * ramp(d.y, -0.7, -0.1)); d = d.normalize_or(dir); } d }
        Limit::Ankle => { let up = d.z.atan2(-d.y).clamp(-0.68, 0.40); let side = d.x.clamp(-0.16, 0.16); let c = (1.0 - side * side).sqrt(); vec3(side, -up.cos() * c, up.sin() * c) }
        Limit::Arm(s) => { let mut d = d; for _ in 0..3 { let back = 0.16 + 0.46 * (-d.z).clamp(0.0, 1.0); d.y = d.y.min(back); let over = -0.52 + 0.50 * ramp(d.y, -0.45, 0.05); d.x = s * (d.x * s).max(over); d = d.normalize_or(dir); } d }
        Limit::Cone(c, most) => { let a = c.angle_between(d); if a <= most { d } else { let x = c.cross(d).normalize_or(c.any_orthonormal_vector()); Quat::from_axis_angle(x, most) * c } }
        Limit::Fold(n, most) => { let side = d.dot(n).clamp(-0.05, 0.05); let f = (d - n * d.dot(n)).normalize_or(dir); let z = (dir - n * dir.dot(n)).normalize(); let a = z.cross(f).dot(n).atan2(z.dot(f)); let a = if a < -1.2 { most } else { a.clamp(-0.02, most) }; (Quat::from_axis_angle(n, a) * z * (1.0 - side * side).sqrt() + n * side).normalize() }
    } }
}
#[derive(Clone, Copy)]
struct Hinge { p: usize, c: usize, /** The way the child points at rest. */ dir: Vec3, limit: Limit, turn: f32, hard: f32, /** Where it is on each. */ rp: Vec3, rc: Vec3, /** How the muscles hold it. */ aim: Quat }
#[derive(Clone, Copy, PartialEq)]
enum Foot { Air, Down(Vec3), Step { from: Vec3, to: Vec3, at: f32 } }
#[derive(Clone)]
pub struct Body { l: [Solid; N], j: [Hinge; 15], first: [Quat; NB], tall: f32,
    /** What makes this stumble his own: which leg, how wide, how long, 0 to 1 each. */ pub odd: [f32; 4], /** Seconds he has had hold of someone, and seconds someone has had hold of him. */ held: f32, under: f32,
    feet: [Foot; 2], last: usize, /** How well it can still stand, 0 to 1. */ able: f32, down: f32, v: Vec3, way: Vec3, /** Where each hand has a hold: a part of the other one, and a spot on it. */ grab: [Option<(usize, Vec3)>; 2], land: bool, /** When it was hit. */ hit: Option<f32>, t: f32,
    /** The way he was running, for a man still pushing on with the ball. */ pub goes: Vec3, pub tuck: bool, /** How strong he is on his feet, 0 to 1. */ pub might: f32, pub fight: f32, pub dived: bool, /** Diving onto his back. */ pub rear: bool, /** Laid out on purpose: he doesn't try to land on his feet. */ pub laid: bool, /** Came down off balance: which leg flies out, and when the other one touched down. */ pub trip: Option<(usize, Option<f32>)>, /** Off balance and catching himself, since when: bent right over, quick feet, one hand on the grass. */ pub save: Option<f32>, /** But he won't make it. */ pub weak: bool, /** Jumping on purpose: the knee that drives up, and lands. */ pub leap: Option<usize>, /** Going over a man: both knees up. */ pub over: bool, /** Rocked by how fast someone ran into him: how badly, 0 to 1, and when. */ pub stun: (f32, f32), /** Braced for a hit: the way he drives, and how hard. */ pub brace: Option<(Vec3, f32)>, /** Hit while he was up in the air. */ pub clipped: bool, /** At the edge of the field with the ball: how far out his feet may come down, either way. */ pub rim: Option<(f32, f32)>, /** Laid out in a dive: the leg that pushed off, and when he touched the ground. */ pub dive: Option<(usize, Option<f32>)>, /** Tipped over backwards: when he touched the ground. */ pub curl: Option<Option<f32>>, /** Getting up: where his muscles take each part of him. */ goal: Option<Box<[(Vec3, Quat, Vec3); N]>>, /** How far behind that he is. */ pub lag: f32, /** How fast he went when he let go of the ground. */ top: f32, /** Where his hands go for the ball. */ pub reach: Option<Vec3>, /** Has hopped once on that other leg. */ hop: bool, /** How much longer than usual he keeps his feet. */ pub late: f32, /** How hard it was knocked by others this time round, and which way. */ pub felt: Vec3, pub hard: f32 }
fn short(q: Quat) -> Vec3 { let q = q.normalize(); (if q.w < 0.0 { -q } else { q }).to_scaled_axis() }
fn twist(q: Quat, n: Vec3) -> f32 { let a = 2.0 * vec3(q.x, q.y, q.z).dot(n).atan2(q.w); if a > PI { a - 2.0 * PI } else if a < -PI { a + 2.0 * PI } else { a } }
fn flat(v: Vec3) -> Vec3 { vec3(v.x, v.y, 0.0) }
fn two(l: &mut [Solid], a: usize, b: usize) -> (&mut Solid, &mut Solid) { if a < b { let (x, y) = l.split_at_mut(b); (&mut x[a], &mut y[0]) } else { let (x, y) = l.split_at_mut(a); (&mut y[0], &mut x[b]) } }
fn near(a: Vec3, b: Vec3, c: Vec3, d: Vec3) -> (Vec3, Vec3) {
    let (u, v, w) = (b - a, d - c, a - c); let (uu, uv, vv, uw, vw) = (u.dot(u), u.dot(v), v.dot(v), u.dot(w), v.dot(w)); let k = uu * vv - uv * uv;
    let s = if k > 1e-9 { ((uv * vw - vv * uw) / k).clamp(0.0, 1.0) } else { 0.5 }; let t = if vv > 1e-9 { ((uv * s + vw) / vv).clamp(0.0, 1.0) } else { 0.0 }; let s = if uu > 1e-9 { ((uv * t - uw) / uu).clamp(0.0, 1.0) } else { 0.0 };
    (a + u * s, c + v * t)
}
/// The bone each part goes with.
fn bones(rig: &Rig) -> [usize; N] { let i = &rig.id; [i.pelvis, i.spine[0], i.spine[2], i.head, i.up[0], i.up[1], i.low[0], i.low[1], i.hand[0], i.hand[1], i.thigh[0], i.thigh[1], i.calf[0], i.calf[1], i.foot[0], i.foot[1]] }
impl Body {
    /// The space between two men, from the same shapes that collide. A shoulder hit is head, chest and upper arms; otherwise his hands count too.
    pub fn space(&self, o: &Body, hard: bool) -> f32 {
        let mut least = 9.0f32; for a in (0..N).filter(|k| *k <= HEAD || (ARM..ARM + 2).contains(k) || !hard && (FORE..HAND + 2).contains(k)) { for b in (0..N).filter(|k| *k <= HEAD || (ARM..ARM + 2).contains(k) || (THIGH..THIGH + 2).contains(k) || !hard && (SHIN..SHIN + 2).contains(k)) {
            let (x, y) = (&self.l[a], &o.l[b]); let (p, q) = near(x.at(x.a), x.at(x.b), y.at(y.a), y.at(y.b)); least = least.min(p.distance(q) - x.r - y.r); } } least
    }
    /// `old` is the pose a moment before, so arms and legs carry on the way they were swinging. `hit` lands at height `high`.
    #[allow(clippy::too_many_arguments)]
    /// Gives him his real weight. More of him is slower to start and slower to stop, and his muscles are stronger, but not by as much.
    pub fn weigh(&mut self, kg: f32) { let k = kg / self.l.iter().map(|o| o.m).sum::<f32>(); for o in &mut self.l { o.m *= k; o.im /= k; o.ii /= k; } for j in &mut self.j { j.hard *= k.powf(0.75); } }
    pub fn new(rig: &Rig, pose: &Pose, old: Option<(&Pose, f32)>, vel: Vec3, hit: Vec3, high: f32, tall: f32, fat: f32) -> Body {
        let id = &rig.id; let a = |i: usize| rig.bones[i].at * tall; let (x, z) = (Vec3::X, Vec3::Z); let bone = bones(rig);
        let hips = (a(id.thigh[0]) + a(id.thigh[1])) * 0.5; let tops = (a(id.up[0]) + a(id.up[1])) * 0.5; let (lx, sx) = (a(id.thigh[0]).x - hips.x, a(id.up[0]).x - tops.x); let (belly, chest, head) = (a(id.spine[0]), a(id.spine[2]), a(id.head));
        let palm = [0, 1].map(|q| rig.palm(q).0);
        let part = |k: usize| -> (f32, Vec3, Vec3, f32, f32) { let q = k % 2; match k {
            PELVIS => (13.0, hips + x * lx * 0.6 - z * 0.01, hips - x * lx * 0.6 - z * 0.01, 0.135, 0.22),
            BELLY => (11.0, (belly + chest) * 0.5 - x * 0.03, (belly + chest) * 0.5 + x * 0.03, 0.135, 0.42),
            CHEST => (24.0, tops + x * sx * 0.55 - z * 0.09, tops - x * sx * 0.55 - z * 0.09, 0.165, 0.24),
            HEAD => (7.0, head + z * 0.05 * tall, head + z * 0.10 * tall - Vec3::Y * 0.01, 0.15, 0.0),
            4 | 5 => (3.2, a(id.up[q]), a(id.low[q]), 0.062, 0.20), 6 | 7 => (2.0, a(id.low[q]), a(id.hand[q]), 0.048, 0.20), 8 | 9 => (0.9, a(id.hand[q]), a(id.hand[q]) + palm[q] * 0.135 * tall, 0.035, 0.0),
            10 | 11 => (10.0, a(id.thigh[q]), a(id.calf[q]), 0.082, 0.28), 12 | 13 => (4.6, a(id.calf[q]), a(id.foot[q]), 0.058, 0.20),
            _ => { let f = a(id.foot[q]); let low = 0.042 * tall; (1.8, vec3(f.x, f.y + 0.045 * tall, low), vec3(f.x + if q == 0 { 0.02 } else { -0.02 }, f.y - 0.20 * tall, low), 0.042, 0.0) } } };
        let l: [Solid; N] = std::array::from_fn(|k| {
            let (m, p, q, r, f) = part(k); let m = m * tall.powi(3) * (1.0 + 0.5 * fat); let r = r * tall * (1.0 + fat * f); let mid = (p + q) * 0.5; let len = p.distance(q); let b = bone[k];
            let (iz, ix) = (0.5 * m * r * r, m * (len * len / 12.0 + r * r * 0.4)); let turn = pose.rot[b]; let at = pose.at[b] + turn * (mid - a(b));
            let (mut v, mut w) = (vel, Vec3::ZERO);
            if let Some((o, dt)) = old { if dt > 1e-3 { let before = o.at[b] + o.rot[b] * (mid - a(b)); let own = ((at - before) - (pose.at[0] - o.at[0])) / dt; v += own.clamp_length_max(5.0); w = (short(turn * o.rot[b].inverse()) / dt).clamp_length_max(10.0); } }
            Solid { m, im: 1.0 / m, ii: vec3(1.0 / ix, 1.0 / ix, 1.0 / iz) / 1.4, own: Quat::from_rotation_arc(z, (q - p).normalize_or(z)), x: at, q: turn, v, w, x0: at, q0: turn, mid, a: p - mid, b: q - mid, r }
        });
        // Swinging arms and legs doesn't make all of him faster. The nearer to where he was hit, the more of it a part takes.
        let mut l = l; let all: f32 = l.iter().map(|o| o.m).sum(); let extra = flat(l.iter().map(|o| (o.v - vel) * o.m).sum::<Vec3>() / all);
        for o in &mut l { o.v += hit * (0.16 + 1.30 * (-(((o.x.z - high) / 0.42).powi(2))).exp()) - extra; }
        // A hit knocks him over or back, but doesn't send a man who is already running off any faster.
        let now = flat(l.iter().map(|o| o.v * o.m).sum::<Vec3>() / all); let most = flat(vel).length().max(4.0) + 0.3; let over = now - now.clamp_length_max(most); for o in &mut l { o.v -= over; }
        let deg = |d: f32| d.to_radians();
        let tie = |p: usize, c: usize, at: usize, dir: Vec3, limit: Limit, turn: f32, hard: f32| { let w = pose.at[at]; let (o, u) = (&l[p], &l[c]); Hinge { p, c, dir: dir.normalize(), limit, turn: deg(turn), hard, rp: o.q.inverse() * (w - o.x), rc: u.q.inverse() * (w - u.x), aim: (o.q.inverse() * u.q).normalize() } };
        let arm = |q: usize| { let s = if q == 0 { 1.0 } else { -1.0 }; let (u, v) = (a(id.low[q]) - a(id.up[q]), a(id.hand[q]) - a(id.low[q])); let n = u.normalize().cross(v.normalize()); let n = if n.length() > 0.12 { n } else { u.cross(-Vec3::Y) }.normalize_or(z);
            [tie(CHEST, ARM + q, id.up[q], u, Limit::Arm(s), 60.0, 60.0), tie(ARM + q, FORE + q, id.low[q], v, Limit::Fold(n, deg(132.0)), 65.0, 45.0), tie(FORE + q, HAND + q, id.hand[q], palm[q], Limit::Cone(palm[q], deg(55.0)), 25.0, 9.0)] };
        let leg = |q: usize| { let s = if q == 0 { 1.0 } else { -1.0 }; let (u, v) = (a(id.calf[q]) - a(id.thigh[q]), a(id.foot[q]) - a(id.calf[q]));
            [tie(PELVIS, THIGH + q, id.thigh[q], u, Limit::Hip(s), 28.0, 170.0), tie(THIGH + q, SHIN + q, id.calf[q], v, Limit::Fold(u.cross(Vec3::Y).normalize_or(x), deg(125.0)), 5.0, 110.0), tie(SHIN + q, FOOT + q, id.foot[q], -Vec3::Y, Limit::Ankle, 16.0, 25.0)] };
        let back = Limit::Cone(vec3(0.0, -0.17, 1.0).normalize(), deg(33.0)); let (a0, a1, l0, l1) = (arm(0), arm(1), leg(0), leg(1));
        let j = [tie(PELVIS, BELLY, id.spine[0], z, back, 26.0, 190.0), tie(BELLY, CHEST, id.spine[2], z, back, 26.0, 190.0), tie(CHEST, HEAD, id.neck, z, Limit::Cone(vec3(0.0, -0.1, 1.0).normalize(), deg(42.0)), 65.0, 22.0), a0[0], a0[1], a0[2], a1[0], a1[1], a1[2], l0[0], l0[1], l0[2], l1[0], l1[1], l1[2]];
        Body { l, j, first: pose.rot, tall, feet: [Foot::Air; 2], last: 1, able: 1.0, down: 0.0, v: vel, way: flat(vel).normalize_or(-Vec3::Y), grab: [None; 2], land: false, hit: None, t: 0.0, goes: flat(vel).normalize_or_zero(), tuck: false, might: 0.45, save: None, weak: false, fight: 0.0, dived: false, rear: false, laid: false, trip: None, leap: None, over: false, brace: None, stun: (0.0, 0.0), clipped: false, rim: None, dive: None, curl: None, goal: None, lag: 0.0, top: flat(vel).length(), reach: None, hop: false, late: 0.0, odd: odds(l[0].x + vel * 0.37), held: 0.0, under: 0.0, felt: Vec3::ZERO, hard: 0.0 }
    }
    /// His muscles pull him toward this pose from now on.
    pub fn aim_at(&mut self, rig: &Rig, pose: &Pose, dt: f32) {
        let bone = bones(rig); let to: [(Vec3, Quat); N] = std::array::from_fn(|k| { let b = bone[k]; (pose.at[b] + pose.rot[b] * (self.l[k].mid - rig.bones[b].at * self.tall), pose.rot[b]) });
        let old = self.goal.take(); self.goal = Some(Box::new(std::array::from_fn(|k| (to[k].0, to[k].1, old.as_ref().map_or(Vec3::ZERO, |o| ((to[k].0 - o[k].0) / dt.max(1e-3)).clamp_length_max(4.0))))));
        for j in &mut self.j { j.aim = (to[j.p].1.inverse() * to[j.c].1).normalize(); }
        self.laid = true; self.curl = None; self.trip = None; self.leap = None; self.dive = None; self.reach = None; self.lag = [PELVIS, CHEST, THIGH, THIGH + 1, SHIN, SHIN + 1].iter().map(|k| self.l[*k].x.distance(to[*k].0)).sum::<f32>() / 6.0;
    }
    /// His legs are taken from under him in the air: he goes over backwards, holding on to the ball.
    pub fn flip(&mut self, rate: f32) {
        let (com, _) = self.mean(); let face = flat(self.l[PELVIS].q * -Vec3::Y).normalize_or(self.way); let w = vec3(face.y, -face.x, 0.0) * rate;
        for o in &mut self.l { o.v += w.cross(o.x - com); o.w += w; } self.curl = Some(None); self.leap = None; self.trip = None; self.laid = true; self.fight = 0.5; self.tuck = true;
    }
    /// Hit in the air: his chest or his legs take the blow, whichever it reached, and the rest of him is thrown round after them. Nothing holds him up any more.
    pub fn clip(&mut self, v: Vec3, low: bool, fight: f32) {
        for k in 0..self.l.len() { let mine = if low { k >= THIGH } else { k < THIGH && k != PELVIS }; let w = if k == PELVIS { 0.6 } else if mine { 0.95 } else { 0.25 }; self.l[k].v += v * w; }
        self.clipped = true; self.leap = None; self.trip = None; self.reach = None; self.save = None; self.fight = fight; self.laid = true; self.hit = Some(self.t); if let Some((q, None)) = self.dive { self.dive = Some((q, Some(self.t))); } self.top = flat(self.mean().1).length().max(self.top);
    }
    /// Pushes off one leg into a dive. From here his muscles hold the shape of it while he flies, and let go as he slides.
    pub fn lay_out(&mut self) { let q = if self.l[FOOT].x.z < self.l[FOOT + 1].x.z { 0 } else { 1 }; self.rear = flat(self.l[CHEST].q * -Vec3::Y).dot(self.way) < 0.0; self.dive = Some((q, None)); self.laid = true; self.trip = None; self.leap = None; self.curl = None; }
    /// Still in the air.
    #[cfg(test)] pub fn since(&self) -> f32 { self.t }
    pub fn flying(&self) -> bool { matches!(self.dive, Some((_, None))) }
    fn stretch(&mut self, dt: f32) {
        let Some((push, at)) = self.dive else { return }; let t = self.t; let e = |a: f32, b: f32| ramp(t, a, b);
        let touch = (PELVIS..=HEAD).chain(THIGH..THIGH + 2).any(|k| self.l[k].low() < 0.03); if at.is_none() && (touch || t > 1.2) { self.dive = Some((push, Some(t))); self.reach = None; }
        let since = self.dive.unwrap().1.map(|x| t - x); let quick = (16.0 * dt).min(1.0);
        // His trunk comes down level with the ground as he goes. The push off gave him the turn for it.
        if since.is_none() { let (com, _) = self.mean(); let axis = Vec3::Z.cross(self.way).normalize_or(Vec3::X); let knees = (self.l[SHIN].x + self.l[SHIN + 1].x) * 0.5; let up = (self.l[CHEST].q * Vec3::Z).lerp((self.l[CHEST].x - knees).normalize_or(Vec3::Z), 0.35 + 0.35 * e(0.10, 0.34)); let lean = up.dot(self.way).atan2(up.z); let want = 1.36; let rate = ((want - lean) / (0.34 - t).max(0.10)).clamp(-6.0, 5.5); let now = self.l[PELVIS].w.lerp(self.l[CHEST].w, 0.5).dot(axis); let w = axis * (rate - now) * (20.0 * dt).min(1.0); for o in &mut self.l { o.v += w.cross(o.x - com); o.w += w; } }
        for q in 0..2 { let j = 9 + q * 3;
            // The leg he pushed off trails straight. The other knee drives, then goes back to join it. Heels come up as he lands.
            let (h, k) = if self.rear { match since { None if q == push => (0.06, 0.12 + 0.20 * e(0.12, 0.42)), None => (0.80 - 0.45 * e(0.05, 0.34), 1.10 - 0.55 * e(0.08, 0.36)), Some(s) => (0.10 + 0.25 * (1.0 - ramp(s, 0.2, 0.7)), 0.45 - 0.25 * ramp(s, 0.2, 0.8)) } } else { match since { None if q == push => (-0.34 + 0.30 * e(0.08, 0.34), 0.12 + 0.16 * e(0.12, 0.42)), None => (0.95 - 1.00 * e(0.05, 0.32), 1.25 - 0.80 * e(0.08, 0.36)), Some(s) => (-0.08, 0.10 + if q == push { 0.80 } else { 0.50 } * ramp(s, 0.0, 0.16) * (1.0 - ramp(s, 0.28, 0.70))) } };
            self.j[j].aim = self.j[j].aim.slerp(Quat::from_rotation_x(-h), quick); if let Limit::Fold(ax, _) = self.j[j + 1].limit { self.j[j + 1].aim = self.j[j + 1].aim.slerp(Quat::from_axis_angle(ax, k), quick); } if self.j[j + 2].c >= FOOT { let toes = Quat::from_rotation_x(0.55); self.j[j + 2].aim = self.j[j + 2].aim.slerp(toes, quick * 0.5); } }
        // Back arched and eyes up.
        let arch = since.map_or(1.0, |s| 1.0 - ramp(s, 0.25, 0.8)); for (j, a) in if self.rear { [(0, 0.05), (1, 0.05), (2, 0.15)] } else { [(0, -0.07), (1, -0.09), (2, -0.42)] } { self.j[j].aim = self.j[j].aim.slerp(Quat::from_rotation_x(a * arch), quick * 0.6); }
        self.feet = [Foot::Air; 2];
    }
    /// How fast his weight moves over the ground.
    /// Weight behind him may move him along, but not send him off faster than anyone arrived.
    pub fn ease(&mut self, most: f32) { let v = flat(self.mean().1); let s = v.length(); if s > most { let off = v * (1.0 - most / s); for l in &mut self.l { l.v -= off; } } }
    /// A place for a foot, on the right side of the line.
    fn kept_in(&self, p: Vec3) -> Vec3 { match self.rim { Some((x, y)) => vec3(p.x.clamp(-x, x), p.y.clamp(-y, y), p.z), None => p } }
    pub fn pace(&self) -> f32 { flat(self.mean().1).length() }
    /// How long he has been on the ground.
    /// Pushed back in by a wall.
    pub fn wall(&mut self, d: glam::Vec2) { let n = d.normalize_or_zero().extend(0.0); for o in &mut self.l { o.x += d.extend(0.0); o.v -= n * o.v.dot(n).min(0.0); } }
    pub fn lain(&self) -> f32 { self.down }
    /// Someone knocked into him in the air.
    pub fn bumped(&self) -> bool { self.hit.is_some() }
    /// How far the knee under him is bent, in degrees, if he stands on it.
    pub fn knee(&self) -> Option<f32> { if self.able < 0.5 { return None; } (0..2).filter(|q| matches!(self.feet[*q], Foot::Down(_))).map(|q| { let f = |k: usize| { let o = &self.l[k]; o.q * (o.b - o.a) }; f(THIGH + q).angle_between(f(SHIN + q)).to_degrees() }).reduce(f32::min) }
    /// A foot has come down.
    pub fn landed(&self) -> bool { self.t > 0.36 && self.feet.iter().any(|f| *f != Foot::Air) }
    /// Brings its speed toward this.
    pub fn nudge(&mut self, v: Vec3, k: f32) { for o in &mut self.l { o.v = o.v.lerp(v, k); } }
    /// A hand on his chest: his upper body is driven this way, and the rest of him has to come along.
    pub fn press(&mut self, v: Vec3, k: f32) { for (p, w) in [(CHEST, 1.0), (HEAD, 0.8), (PELVIS, 0.45)] { let o = &mut self.l[p]; o.v = o.v.lerp(v.with_z(o.v.z), (k * w).min(1.0)); } }
    /// Any part of him but his hands and feet is on the grass: seat, knees, elbows, back or head.
    pub fn grounded(&self) -> bool { const ON: f32 = 0.020; let l = &self.l; (PELVIS..=HEAD).chain(FORE..FORE + 2).any(|k| { let o = &l[k]; if k >= FORE { o.at(o.a).z - o.r < ON } else { o.low() < ON } }) || (0..2).any(|q| { let (t, s) = (&l[THIGH + q], &l[SHIN + q]); t.low() < ON || s.at(s.a).z - s.r < ON }) }
    pub fn age(&self) -> f32 { self.t }
    pub fn able(&self) -> f32 { self.able }
    /// How high over the grass the fingers of his free hand are.
    pub fn palm(&self) -> f32 { let h = &self.l[HAND]; h.at(h.b).z.min(h.at(h.a).z) - h.r }
    /// Starts what he is doing to the other man over: a new hold, from now.
    pub fn anew(&mut self) { /* What happened to him so far is counted from the old start. */ self.hit = None; self.stun = (0.0, 0.0); for f in &mut self.feet { if let Foot::Step { at, .. } = f { *at -= self.t; } } self.t = 0.0; self.held = 0.0; self.down = 0.0; self.grab = [None; 2]; self.fight = 1.0; self.able = 1.0; }
    /// It worked, and he is on his way back up.
    /// Out cold: he goes limp, and stays that way.
    pub fn out(&mut self) { self.stun = (1.0, 1e9); self.fight = 0.0; self.might = 0.0; self.laid = true; self.tuck = false; self.save = None; self.brace = None; }
    pub fn limp(&self) -> bool { self.stun.1 > 1e8 }
    /// Whether someone has been into him, for this long now.
    pub fn met(&self, long: f32) -> bool { self.hit.is_some_and(|x| self.t - x > long) }
    /// Knocked off balance, he gets his feet back under him.
    pub fn catches(&mut self) { self.brace = None; self.trip = None; self.leap = None; self.laid = false; self.weak = false; self.fight = 1.0; self.stun = (0.0, 0.0); self.down = 0.0; self.under = 0.0; self.hit = None; self.save = Some(self.t); }
    pub fn saved(&self) -> bool { !self.weak && self.save.is_some_and(|x| self.t - x > 0.80) }
    /// How far over he is at this point of it, 0 to 1.
    fn over(&self) -> f32 { self.save.map_or(0.0, |x| { let x = self.t - x; ramp(x, 0.02, 0.20) * if self.weak { 1.0 } else { 1.0 - ramp(x, 0.52, 0.90) } }) }
    pub fn holds(&self) -> bool { self.grab.iter().any(|g| g.is_some()) }
    /// Middle and speed of the weight.
    fn mean(&self) -> (Vec3, Vec3) { let m: f32 = self.l.iter().map(|o| o.m).sum(); (self.l.iter().map(|o| o.x * o.m).sum::<Vec3>() / m, self.l.iter().map(|o| o.v * o.m).sum::<Vec3>() / m) }
    /// How deep the worst limb is inside his own body, past how they touch at rest, and how far the worst joint is bent past its limit.
    pub fn wrong(&self) -> (f32, f32, usize, usize) {
        let l = &self.l; let (mut deep, mut far, mut which, mut joint) = (0.0f32, 0.0f32, 0, 0); for i in 0..N { for k in i + 1..N { if k < ARM || (HAND..THIGH).contains(&k) && i >= ARM || (HAND..THIGH).contains(&i) || k >= FOOT && i >= THIGH && i % 2 == k % 2 || self.j.iter().any(|j| (j.p, j.c) == (i, k)) { continue; } let (o, u) = (&l[i], &l[k]); let (a, b) = near(o.mid + o.a, o.mid + o.b, u.mid + u.a, u.mid + u.b); let spare = (o.r + u.r - a.distance(b)).max(0.0); let (a, b) = near(o.at(o.a), o.at(o.b), u.at(u.a), u.at(u.b)); let d = o.r + u.r - a.distance(b) - spare; if d > deep { deep = d; which = i * 100 + k; } } }
        for (n, j) in self.j.iter().enumerate() { let d = (l[j.p].q.inverse() * (l[j.c].q * j.dir)).normalize(); let a = d.angle_between(j.limit.keep(d, j.dir)); if a > far { far = a; joint = n; } } (deep, far.to_degrees(), which, joint)
    }
    /// The bones where the parts are now.
    pub fn pose(&self, rig: &Rig) -> Pose {
        let id = &rig.id; let bone = bones(rig); let f = &self.first; let mut rot = [Quat::IDENTITY; NB]; let q = |k: usize| self.l[k].q; let (belly, chest) = (q(BELLY), q(CHEST));
        for b in 0..NB { rot[b] = if let Some(k) = bone.iter().position(|x| *x == b) { q(k) } else if b == id.spine[1] { let own = f[id.spine[0]].slerp(f[id.spine[2]], 0.5).inverse() * f[b]; belly.slerp(chest, 0.5) * own } else if b == id.neck { chest.slerp(q(HEAD), 0.5) } else { let u = rig.bones[b].up; rot[u] * f[u].inverse() * f[b] }.normalize(); }
        let p = &self.l[PELVIS]; rig.place(p.x + p.q * (rig.bones[id.pelvis].at * self.tall - p.mid), &rot, self.tall)
    }
}
/// Four numbers from 0 to 1 that no two falls have in common.
fn odds(p: Vec3) -> [f32; 4] { let mut h = p.x.to_bits() ^ p.y.to_bits().rotate_left(11) ^ p.z.to_bits().rotate_left(21) | 1; std::array::from_fn(|_| { for _ in 0..3 { h ^= h << 13; h ^= h >> 17; h ^= h << 5; } (h >> 8) as f32 / 16777216.0 }) }
/// Who has hold of whom.
pub type Link = (usize, usize, Tackle);
/// Moves loose bodies on by `dt`. Those from `free` on are men on their feet: solid, but they carry themselves.
pub fn run(men: &mut [Body], free: usize, links: &[Link], dt: f32) {
    let subs = ((dt / H).round() as usize).clamp(1, 40); if free == 0 { return; }
    let hunts: Vec<Option<(usize, Tackle)>> = (0..men.len()).map(|n| links.iter().find(|l| l.0 == n).map(|l| (l.1, l.2))).collect(); let foe: Vec<Option<usize>> = (0..men.len()).map(|n| hunts[n].map(|h| h.0).or_else(|| links.iter().find(|l| l.1 == n).map(|l| l.0))).collect();
    for m in men.iter_mut() { m.felt = Vec3::ZERO; m.hard = 0.0; }
    for n in 0..free { if men[n].holds() { men[n].held += dt; } men[n].under = (0..men.len()).filter(|k| hunts[*k].is_some_and(|h| h.0 == n && !h.1.lifts())).map(|k| men[k].held).fold(0.0, f32::max);
        let to = foe[n].map(|o| flat(men[o].l[PELVIS].x - men[n].l[PELVIS].x)); men[n].think(dt, hunts[n], to); 
        // Hands that hold on work their way around to the back, where they meet.
        if let (Some((o, _)), true) = (hunts[n], men[n].down < 0.4) { let way = men[n].way; for q in 0..2 { let Some((b, on)) = men[n].grab[q] else { continue }; if b > CHEST { continue; }
            let c = &men[o].l[b]; let r = c.r + 0.03; let way = c.q.inverse() * way; let side = if q == 0 { 1.0 } else { -1.0 }; let a = short(Quat::from_rotation_arc_2d(way.truncate().normalize_or(glam::Vec2::Y), on.truncate().normalize_or(glam::Vec2::Y))).z;
            let a2 = a + (0.22 * side - a).clamp(-6.0 * dt, 6.0 * dt); let d = Quat::from_rotation_z(a2 - a) * flat(on).normalize_or(Vec3::Y) * r; men[n].grab[q] = Some((b, vec3(d.x, d.y, on.z + (0.03 * side - on.z) * 0.1))); } } }
    let mut l: Vec<Solid> = men.iter().flat_map(|m| m.l).collect();
    // Which bodies are close enough to matter.
    let mut pairs: Vec<(usize, usize, bool, f32)> = vec![];
    for a in 0..men.len() { for b in a..men.len() { if a >= free { continue; } if a != b && l[a * N].x.distance_squared(l[b * N].x) > 6.5 { continue; } let link = |t: usize, c: usize| hunts[t].is_some_and(|h| h.0 == c);
        for i in 0..N { for k in if a == b { i + 1 } else { 0 }..N {
            if a == b { let tied = |x: usize, y: usize| men[a].j.iter().any(|j| (j.p, j.c) == (x, y) || (j.p, j.c) == (y, x)); let joint = |x: usize, y: usize| (HAND..HAND + 2).contains(&y) && (ARM..HAND).contains(&x) || y >= FOOT && (THIGH..FOOT).contains(&x) && x % 2 == y % 2 || x <= HEAD && y <= HEAD; if tied(i, k) && !(i == CHEST && (ARM..FORE).contains(&k)) || joint(i, k) || (HAND..HAND + 2).contains(&i) && (HAND..HAND + 2).contains(&k) { continue; }
                // Neighbours touch at the joint as it is. Past that, one is stopped by the other.
                let (o, u) = (&men[a].l[i], &men[a].l[k]); let (p, q) = near(o.mid + o.a, o.mid + o.b, u.mid + u.a, u.mid + u.b); pairs.push((a * N + i, b * N + k, true, (o.r + u.r - p.distance(q)).max(0.0))); continue; }
            // Hands go round a man, they don't bounce off him.
            let hand = |i: usize, k: usize| (FORE..HAND + 2).contains(&i) && (k <= CHEST || (ARM..SHIN + 2).contains(&k)); if a != b && (link(a, b) && hand(i, k) || link(b, a) && hand(k, i)) { continue; }
            pairs.push((a * N + i, b * N + k, false, 0.0)); } } } }
    for _ in 0..subs {
        // Muscles let go of how the arms were when he caught it.
        for n in 0..free { if men[n].tuck && men[n].goal.is_none() { for k in 3..9 { let j = &mut men[n].j[k]; let now = (l[n * N + j.p].q.inverse() * l[n * N + j.c].q).normalize(); j.aim = j.aim.slerp(now, 6.0 * H); } } }
        // Nobody holds the pose he was hit in: how he holds himself gives way to how he is being thrown about, and drifts back to loosely bent.
        for n in 0..free { if men[n].goal.is_some() || men[n].curl.is_some() || men[n].dive.is_some_and(|d| d.1.is_none_or(|x| men[n].t - x < 0.55)) { continue; } let slack = 1.0 - men[n].able; let hit = men[n].hit.is_some(); let loose = matches!(men[n].trip, Some((_, Some(_)))); if !hit && !loose && slack < 0.3 { continue; } let rate = (2.0 + 6.0 * slack) * H; let tuck = men[n].tuck; for k in 0..15 { if tuck && (3..9).contains(&k) || k >= 9 && slack < 0.8 || loose && slack < 0.3 && !(3..9).contains(&k) { continue; } let rate = if loose && (3..9).contains(&k) { 9.0 * H } else { rate }; let j = &mut men[n].j[k]; let now = (l[n * N + j.p].q.inverse() * l[n * N + j.c].q).normalize(); j.aim = j.aim.slerp(now, rate); let rest = match k { 4 | 7 => 0.45, 10 | 13 => 0.40, _ => 0.0 }; if rest > 0.0 { if let Limit::Fold(ax, _) = j.limit { j.aim = j.aim.slerp(Quat::from_axis_angle(ax, rest), 0.8 * H); } } } }
        for n in 0..free { men[n].t += H; act(men, &mut l, n, hunts[n], foe[n]); }
        // A hand that touches what it was after closes on it.
        for n in 0..free { let Some((o, how)) = hunts[n] else { continue }; for q in 0..2 { if men[n].grab[q].is_some() { continue; } let h = &l[n * N + HAND + q]; let hand = h.at(h.a.lerp(h.b, 0.55)); let b = target(how, q, &l[o * N..o * N + N], men[n].way); let c = &l[o * N + b]; let e = hand - c.at(c.a.lerp(c.b, 0.5));
            let reach = if how.lifts() { 0.36 } else if b > CHEST { 0.27 } else { 0.36 }; if e.length() < reach { let on = c.q.inverse() * e; let on = if b > CHEST { let ax = (c.b - c.a).normalize(); let h = on.dot(ax).clamp(-0.12, 0.12); ax * h + (on - ax * on.dot(ax)).normalize_or(Vec3::Y) * (c.r + 0.02) } else { on.clamp_length(c.r + 0.03, c.r + 0.05) }; let on = if how.lifts() { locked(q, c, men[n].way) } else { on }; men[n].grab[q] = Some((b, on)); } } }
        for (k, o) in l.iter_mut().enumerate() { o.x0 = o.x; o.q0 = o.q; if k < free * N { o.v.z -= 9.81 * H; } o.x += o.v * H; if (o.x.x.abs() > 37.0 || o.x.y.abs() > 45.0) && k < free * N { let p = o.x.truncate(); let q = crate::stadium::hold(p, 0.35); if q != p { o.x = q.extend(o.x.z); let n = (q - p).normalize(); let v = o.v.truncate().dot(n); if v < 0.0 { o.v -= (n * v * 1.2).extend(0.0); } } } if k < free * N { o.q = (Quat::from_scaled_axis(o.w * H) * o.q).normalize(); } }
        for n in 0..free { let m = &men[n]; let l = &mut l[n * N..n * N + N]; let tone = m.tone(); /* With a tackler on him he can't push off as hard. */ let firm = if m.trip.is_some() || m.leap.is_some() { 5.0 } else { 3.0 };
            for (k, j) in m.j.iter().enumerate() {
                let arm = (if m.fight < 0.05 && !m.laid { 6..9 } else { 3..9 }).contains(&k); let hard = j.hard * if m.tuck && arm { tone.max(0.7) } else { tone }.max(if k >= 9 { 0.05 } else { 0.012 }) * if k < 9 { 1.0 } else {
                    // The leg he stands on: the hip swings over it, the knee and ankle hold. The one that steps goes where the foot is taken.
                    let part = (k - 9) % 3; match m.feet[(k - 9) / 3] { Foot::Air => 1.0, Foot::Step { .. } => 1.0 - 0.85 * m.able, Foot::Down(_) => match part { 0 => 1.0 - 0.60 * m.able, 1 => 1.0 + firm * m.able, _ => if firm > 4.0 { 1.0 + 2.0 * m.able } else { 1.0 } } } };
                let (p, c) = two(l, j.p, j.c);
                let bend = |p: &mut Solid, c: &mut Solid, e: Vec3, soft: f32, most: f32| { let a = e.length(); if a < 1e-6 { return; } let n = e / a; let w = n.dot(p.less(n)) + n.dot(c.less(n)); let j = n * a.min(most) / (w + soft / (H * H)); c.spin(j); p.spin(-j); };
                // Muscles.
                let e = short(p.q * j.aim * c.q.inverse()); bend(p, c, e, 1.0 / hard, 9.0);
                // Joints only go so far.
                let d = p.q.inverse() * (c.q * j.dir); let e = short(Quat::from_rotation_arc(d.normalize(), j.limit.keep(d, j.dir).normalize())); let e = p.q * e; bend(p, c, e, 0.0, 26.0 * H);
                let rel = (p.q.inverse() * c.q).normalize(); let d = (rel * j.dir).normalize(); let around = twist((rel * Quat::from_rotation_arc(j.dir, d).inverse()).normalize(), d); let over = around - around.clamp(-j.turn, j.turn); let e = p.q * d * -over; bend(p, c, e, 0.0, 14.0 * H);
                // And hold together.
                let (rp, rc) = (p.q * j.rp, c.q * j.rc); let e = (p.x + rp) - (c.x + rc); let a = e.length(); if a > 1e-7 { let n = e / a; let j = n * a / (p.give(rp, n) + c.give(rc, n)); c.shove(rc, j); p.shove(rp, -j); }
            } }
        // Whatever pulls at a joint, it gives way last.
        for n in 0..free { let l = &mut l[n * N..n * N + N]; for j in &men[n].j { let (p, c) = two(l, j.p, j.c); let d = p.q.inverse() * (c.q * j.dir); let e = p.q * short(Quat::from_rotation_arc(d.normalize(), j.limit.keep(d, j.dir).normalize())); let a = e.length(); if a < 0.02 { continue; } let n = e / a; let k = n * a.min(26.0 * H) / (n.dot(p.less(n)) + n.dot(c.less(n))); c.spin(k); p.spin(-k); let (rp, rc) = (p.q * j.rp, c.q * j.rc); let e = (p.x + rp) - (c.x + rc); let a = e.length(); if a > 1e-7 { let n = e / a; let j = n * a / (p.give(rp, n) + c.give(rc, n)); c.shove(rc, j); p.shove(rp, -j); } } }
        for &(a, b, own, spare) in &pairs {
            let (o, u) = two(&mut l, a, b); if o.x.distance_squared(u.x) > (o.a.length() + u.a.length() + o.r + u.r).powi(2) { continue; }
            let (p, q) = near(o.at(o.a), o.at(o.b), u.at(u.a), u.at(u.b)); let d = p - q; let far = d.length(); let deep = o.r + u.r - far - spare; if deep <= 0.0 || far < 1e-6 { continue; }
            let n = d / far; let (p, q) = (p - n * o.r, q + n * u.r); let (ra, rb) = (p - o.x, q - u.x); let moved = (p - o.was(o.q.inverse() * ra)) - (q - u.was(u.q.inverse() * rb));
            // Stops what is coming, and eases out what is already in.
            /* A man on his feet gets out of the way of one who comes down on him: nobody hangs up there on his legs. */ let post = !own && b >= free * N && o.x.z < 1.3; let n = if post { flat(n).normalize_or(n) } else { n }; let deep = if post { deep * 0.55 } else { deep }; let into = (-moved.dot(n)).max(0.0); let push = deep.min(into + if own { 2.0 } else { 1.5 } * H); let j = push / (o.give(ra, n) + u.give(rb, n)); o.shove(ra, n * j); u.shove(rb, -n * j);
            let side = if post { Vec3::ZERO } else { moved - n * moved.dot(n) }; let sl = side.length(); if sl > 1e-7 { let n = side / sl; let j = (sl / (o.give(ra, n) + u.give(rb, n))).min(j * 0.45); o.shove(ra, -n * j); u.shove(rb, n * j); }
            if !own { let (x, y) = (a / N, b / N); men[x].felt += n * j / H; men[y].felt -= n * j / H; for m in [x, y] { men[m].hard = men[m].hard.max(into / H); }
                // The faster they meet, the less is left in his legs. A man who braced for it takes it better.
                for (m, part) in [(x, a % N), (y, b % N)] { if part > HEAD && !(THIGH..SHIN).contains(&part) && !(ARM..FORE).contains(&part) { continue; } /* Whoever is about to lift him saw it coming. */ if hunts[m].is_some_and(|h| h.1.lifts()) { continue; } let s = ramp(into / H, 2.6, 6.5) * if men[m].brace.is_some() { 0.45 } else { 1.0 }; if s > men[m].stun.0 { men[m].stun = (s, men[m].t); } } if (a % N <= HEAD || (ARM..FORE).contains(&(a % N))) && b % N <= HEAD || b % N <= FORE && a % N <= HEAD { for (m, w) in [(x, y), (y, x)] { if foe[m] == Some(w) || into / H > 1.5 { let t = men[m].t; men[m].hit.get_or_insert(t); } } } }
        }
        for o in &mut l[..free * N] { for e in [o.a, o.b] {
            let deep = o.r - o.at(e).z; if deep <= 0.0 { continue; } let arm = o.q * e - Vec3::Z * o.r; let moved = (o.x + arm) - o.was(o.q.inverse() * arm); let push = deep.min((-moved.z).max(0.0) + 0.8 * H); let j = push / o.give(arm, Vec3::Z); o.shove(arm, Vec3::Z * j);
            let side = flat(moved); let sl = side.length(); let rough = if o.r < 0.045 && o.m > 1.2 { 0.95 } else { 0.50 }; if sl > 1e-7 { let n = side / sl; let j = (sl / o.give(arm, n)).min(j * rough); o.shove(arm, -n * j); } } }
        for (k, o) in l.iter_mut().enumerate() {
            if k >= free * N { let v = (o.x - o.x0) / H; o.v = v.lerp(o.v, 0.5); o.q = o.q0; continue; }
            o.v = (o.x - o.x0) / H; o.w = short(o.q * o.q0.inverse()) / H;
            let part = k % N; let lies = men[k / N].down > 0.10 && men[k / N].goal.is_none(); let calm = men[k / N].goal.is_some(); let slid = men[k / N].clipped;
            // Grass and pads soak things up.
            let k = if o.low() < 0.01 { if slid { 6.0 } else { 1.5 } } else { 0.05 }; o.v *= 1.0 - k * 0.5 * H; o.w *= 1.0 - k * H; o.v = o.v.clamp_length_max(14.0); o.w = o.w.clamp_length_max(30.0); /* Once he lies there his legs are dead weight: they drop, they don't swing up over him. */ if part >= SHIN && lies && o.x.z > 0.28 { if o.v.z > 0.0 { o.v.z *= 1.0 - 16.0 * H; } else { o.v.z -= 5.0 * H; } } if calm { o.v = o.v.clamp_length_max(4.0); o.w = o.w.clamp_length_max(9.0); }
        }
        // A hand, forearm or foot caught under him comes along with the arm. It is moved, not thrown.
        for n in 0..free { let l = &mut l[n * N..n * N + N]; for k in (FORE..HAND + 2).chain(FOOT..FOOT + 2) { let Some(j) = men[n].j.iter().find(|j| j.c == k) else { continue }; let (p, c) = two(l, j.p, k); let d = p.q.inverse() * (c.q * j.dir); let e = p.q * short(Quat::from_rotation_arc(d.normalize(), j.limit.keep(d, j.dir).normalize())); let a = e.length(); if a < if (HAND..FOOT).contains(&k) { 0.05 } else { 0.15 } { continue; }
            let most = if k >= FOOT { 25.0 } else { 40.0 } * H; c.q = (Quat::from_scaled_axis(e * most.min(a) / a) * c.q).normalize(); c.x = p.x + p.q * j.rp - c.q * j.rc; c.w = c.w.lerp(p.w, 0.1); } }
        // Living muscles catch a swing before it comes back.
        for n in 0..free { let tone = men[n].tone(); let l = &mut l[n * N..n * N + N]; for j in &men[n].j { let (p, c) = two(l, j.p, j.c); let d = c.w - p.w; let heavy = 1.0 / c.ii.x + c.m * c.a.distance_squared(c.b) * 0.5; let k = (H * (0.9 + 1.3 * (j.hard * tone.max(0.012) / heavy).sqrt())).min(0.6); let (mp, mc) = (1.0 / p.ii.x, 1.0 / c.ii.x); c.w -= d * k * mp / (mp + mc); p.w += d * k * mc / (mp + mc); } }
    }
    for (n, m) in men.iter_mut().enumerate() { m.l.copy_from_slice(&l[n * N..n * N + N]); }
}
/// What a tackler's hand goes for.
fn target(how: Tackle, q: usize, c: &[Solid], way: Vec3) -> usize { match how { Tackle::Drag => CHEST, Tackle::HipDrop | Tackle::Lift | Tackle::Suplex | Tackle::Toss => PELVIS, Tackle::Swing => CHEST, Tackle::Rip if q == 1 => FORE + 1, Tackle::Ankle | Tackle::Roll => { let side = Vec3::Z.cross(way); let d = (c[THIGH].x - c[THIGH + 1].x).dot(side); THIGH + if (d > 0.0) == (q == 0) { 0 } else { 1 } } _ => BELLY } }
/// Where the hands lock together behind a man, under his seat.
fn locked(q: usize, c: &Solid, way: Vec3) -> Vec3 { let side = Vec3::Z.cross(way) * if q == 0 { 1.0 } else { -1.0 }; c.q.inverse() * (way * (c.r + 0.035) + side * 0.055 - Vec3::Z * if q == 0 { 0.13 } else { 0.07 }) }
impl Body {
    fn tone(&self) -> f32 {
        if self.goal.is_some() { return 0.9; } if let Some((_, x)) = self.dive { return 1.15 - 0.90 * x.map_or(0.0, |x| ramp(self.t - x, 0.05, 0.70)); } if let Some(x) = self.curl { return 0.48 - 0.26 * x.map_or(0.0, |x| ramp(self.t - x, 0.10, 0.60)); }
        // Every muscle tight for the hit he is giving.
        if self.brace.is_some() && self.t < 0.20 { return 1.7; }
        // The blow knocks the strength out of him for a moment. It comes back only as far as he is still fighting for his feet.
        let hurt = self.hit.filter(|_| self.trip.is_none() && self.leap.is_none()).map_or(1.0, |x| 0.22 + 0.78 * ramp(self.t - x, 0.10, 0.45)); let dazed = 1.0 - 0.80 * self.stun.0 * (1.0 - 0.6 * ramp(self.t - self.stun.1, 0.45, 1.0)); (0.30 + 1.10 * self.able) * hurt * dazed * (1.0 - 0.80 * ramp(self.down, 0.15, 0.7)) }
    /// Works out where it is falling and where to put its feet.
    fn think(&mut self, dt: f32, hunts: Option<(usize, Tackle)>, to: Option<Vec3>) {
        // Coming down never makes him faster than he took off.
        if self.leap.is_some() || self.trip.is_some() { let v = flat(self.mean().1); let over = v.length() - self.top; if over > 0.0 { let d = v.normalize_or_zero() * over; for o in &mut self.l { o.v -= d; } } }
        let (com, v) = self.mean(); self.v = v; let t = self.t; let l = &self.l; let tall = l[PELVIS].x.z / self.tall; let up = (l[CHEST].q * Vec3::Z).z;
        // The will to stay up goes once someone hangs on for long enough.
        let begun = self.hit.unwrap_or(0.0); let will = if self.fight < 0.02 { 0.0 } else { 1.0 - ramp(t - begun, 0.25 + 0.35 * self.fight, 0.75 + 0.60 * self.fight) };
        // Held by someone who hangs his whole weight on him, he has a step or two. The one who holds keeps driving until the other goes.
        let will = if self.under > 0.0 && self.save.is_none() { will.min(1.0 - ramp(self.under, 0.06 + 0.34 * self.fight, 0.30 + 0.55 * self.fight)) } else { will };
        let will = match hunts { Some((_, Tackle::HipDrop | Tackle::Roll)) => 1.0 - ramp(self.held, 0.10, 0.34), Some((_, Tackle::Wrap | Tackle::Drag | Tackle::Swing | Tackle::Rip)) => 1.0 - ramp(self.held, 0.42, 0.80), _ => will }; let will = if let Some((_, h)) = hunts.filter(|h| h.1.lifts()) { let (c, s) = h.beats(); if h.throws() { 1.0 - ramp(t, c + s * 0.35, c + s) } else { 1.0 - ramp(t, c + s * 0.8, c + s + 0.30) } } else { will }; let will = match self.trip { Some((_, None)) => 1.0, Some((_, Some(x))) => 1.0 - ramp(t - x - self.late, 0.66, 1.02), None if self.leap.is_some() => 1.0, None => will }; let will = if self.save.is_some_and(|x| !self.weak || t - x < 0.40) { 1.0 } else { will }; let low = if hunts.is_some() { (-0.25, 0.25) } else { (0.35, 0.75) }; let low = if self.save.is_some() { (-0.20, 0.25) } else if self.trip.is_some() || self.leap.is_some() { (0.0, 0.45) } else { low };
        let saves = self.save.is_some() && !self.weak; self.able = ramp(up, low.0, low.1) * if saves { ramp(tall, 0.20, 0.35) } else { ramp(tall, 0.42, 0.68) } * if self.laid { 0.0 } else { will } * (1.0 - self.stun.0); if self.able < 0.1 && !matches!(self.curl, Some(None)) && !self.flying() { self.down += dt; }
        // Knees come up, chin and shoulders curl in, so he lands on his back and rocks.
        if let Some(x) = self.curl { if x.is_none() && (PELVIS..=HEAD).any(|k| self.l[k].low() < 0.03) { self.curl = Some(Some(t)); } let k = 1.0 - 0.45 * x.map_or(0.0, |x| ramp(t - x, 0.15, 0.7)); for (q, (h, n)) in [(0.95, 0.95), (0.45, 0.60)].into_iter().enumerate() { let j = 9 + q * 3; self.j[j].aim = self.j[j].aim.slerp(Quat::from_rotation_x(-h * k), (6.0 * dt).min(1.0)); if let Limit::Fold(ax, _) = self.j[j + 1].limit { self.j[j + 1].aim = self.j[j + 1].aim.slerp(Quat::from_axis_angle(ax, n * k), (6.0 * dt).min(1.0)); } } for (j, a) in [(0, 0.22), (1, 0.22), (2, 0.45)] { self.j[j].aim = self.j[j].aim.slerp(Quat::from_rotation_x(a), (6.0 * dt).min(1.0)); } }
        let left = flat(l[PELVIS].q * Vec3::X).normalize_or(Vec3::X); let mut goal = flat(com + v * (tall.max(0.3) / 9.81).sqrt() * 0.95);
        if hunts.is_some_and(|h| h.1.throws()) && t > 0.22 { } else if let (Some(_), Some(d)) = (hunts, to) { self.way = d.normalize_or(self.way); goal += self.way * if matches!(hunts, Some((_, Tackle::Wrap | Tackle::Lift))) { 0.27 } else { 0.14 }; } else { self.way = flat(v).normalize_or(self.way); }
        for q in 0..2 { let o = &l[FOOT + q]; let sole = o.low(); self.feet[q] = match self.feet[q] {
            Foot::Air if sole < 0.03 && v.z < 0.4 => { self.land = true; Foot::Down(flat(o.x)) }
            Foot::Down(_) if sole > 0.10 => Foot::Air,
            Foot::Down(p) if (flat(o.x) - p).length() > 0.10 => Foot::Down(flat(o.x)),
            Foot::Step { from, to, at } => if (t - at > STEP * 0.6 && sole < 0.012) || t - at > STEP * 1.35 { if sole < 0.05 { Foot::Down(flat(o.x)) } else { Foot::Air } } else { Foot::Step { from, to: self.kept_in(to.lerp(goal + left * if q == 0 { 0.12 } else { -0.12 }, 0.06)), at } },
            x => x } }
        self.stretch(dt);
        // In the air his muscles pull toward the shape of a running jump: one knee up, then down ahead of him for the ground, the other leg trailing.
        if let Some(l) = self.leap { let u = t / crate::body::HANG; let e = |x: f32, a: f32, b: f32| ramp(x, a, b); for q in 0..2 { let (h, k) = if q == l { (1.30 - 0.75 * e(u, 0.40, 0.92), 1.75 - 1.45 * e(u, 0.40, 0.92)) } else { (-0.30 + 0.05 * e(u, 0.3, 0.9), 0.25 + 1.25 * e(u, 0.12, 0.75)) }; let (h, k) = if self.over { let u = t * 9.81 / (2.0 * crate::hot::UP); let g = e(u, 0.52, 0.92); let c = e(u, 0.0, 0.32); if q == l { (1.30 + 0.35 * c - 1.48 * g, 1.55 - 1.25 * g) } else { (-0.05 + 1.05 * c - 0.90 * g, 0.40 + 1.75 * c - 1.20 * g) } } else { (h, k) }; let j = 9 + q * 3; self.j[j].aim = Quat::from_rotation_x(-h); if let Limit::Fold(ax, _) = self.j[j + 1].limit { self.j[j + 1].aim = Quat::from_axis_angle(ax, k); } }
            for k in 0..3 { self.j[k].aim = self.j[k].aim.slerp(Quat::IDENTITY, (6.0 * dt).min(1.0)); } if t < 0.36 { self.feet = [Foot::Air; 2]; } }
        // The free arm stretches out for the grass.
        let k = self.over(); if k > 0.15 { let r = (13.0 * dt).min(1.0); let d = self.l[CHEST].q.inverse() * (self.way * 0.28 - Vec3::Z + flat(self.l[CHEST].q * Vec3::X) * 0.12).normalize(); let to = Quat::from_rotation_arc(self.j[3].dir.normalize(), d); self.j[3].aim = self.j[3].aim.slerp(to, r); if let Limit::Fold(ax, _) = self.j[4].limit { self.j[4].aim = self.j[4].aim.slerp(Quat::from_axis_angle(ax, 0.12), r); } }
        // Arms that were up for a ball that is gone come down.
        if self.reach.is_none() && !self.tuck && (self.leap.is_some() && t > 0.12 || self.trip.is_some() || hunts.is_none() && self.under == 0.0 && self.save.is_none() && self.dive.is_none() && self.able > 0.2 && t > 0.14) { for q in 0..2 { let j = 3 + q * 3; let s = if q == 0 { 1.0 } else { -1.0 }; /* Off balance the arms go round for it, each in its own time. */ let wild = if self.trip.is_some() || self.save.is_some() { 1.0 } else { 0.35 }; let a = t * (6.0 + 5.0 * self.odd[1]) + self.odd[2] * 6.3 + q as f32 * (1.4 + 1.6 * self.odd[3]); self.j[j].aim = self.j[j].aim.slerp(Quat::from_rotation_x(-0.35 + 0.75 * wild * a.sin()) * Quat::from_rotation_y(s * (0.45 + 0.50 * wild * (0.5 + 0.5 * a.cos()))), ((5.0 + 4.0 * wild) * dt).min(1.0)); if let Limit::Fold(ax, _) = self.j[j + 1].limit { self.j[j + 1].aim = self.j[j + 1].aim.slerp(Quat::from_axis_angle(ax, 0.8), (5.0 * dt).min(1.0)); } } }
        if let Some((k, at)) = self.trip { if at.is_none() && self.feet[1 - k] != Foot::Air { self.trip = Some((k, Some(t))); self.last = 1 - k; } if at.is_none_or(|x| t - x < 0.40) { self.feet[k] = Foot::Air; } }
        // One quick hop on the leg he came down on, out in front of where his weight is going.
        if let Some((k, Some(x))) = self.trip { if !self.hop && t - x > 0.07 + 0.14 * self.odd[1] && matches!(self.feet[1 - k], Foot::Down(_)) { self.hop = true; self.feet[1 - k] = Foot::Step { from: self.l[FOOT + 1 - k].x, to: goal + self.way * (0.12 + 0.24 * self.odd[3]), at: t }; self.last = 1 - k; } }
        // A knee gives a little as it takes his weight, then pushes back. It only goes once he has lost his feet.
        for q in 0..2 { let j = 10 + q * 3; if self.leap.is_some() && self.t < 0.36 || self.able < 0.15 { continue; } let k = match self.feet[q] { Foot::Down(_) => 0.34 + 0.75 * self.trip.map_or(0.0, |x| x.1.map_or(0.0, |x| ramp(t - x - self.late, 0.62, 0.95))), Foot::Step { .. } => 0.70, Foot::Air => continue }; if let Limit::Fold(ax, _) = self.j[j].limit { self.j[j].aim = self.j[j].aim.slerp(Quat::from_axis_angle(ax, k), (14.0 * dt).min(1.0)); } }
        let l = &self.l; let held = matches!(self.trip, Some((_, x)) if x.is_none_or(|x| t - x < 0.40));
        let busy = self.feet.iter().any(|f| matches!(f, Foot::Step { .. })); let on = self.feet.iter().any(|f| matches!(f, Foot::Down(_)));
        if !busy && !held && on && self.able > 0.12 { let f = [flat(l[FOOT].x), flat(l[FOOT + 1].x)]; let off = goal - (f[0] + f[1]) * 0.5; if off.length() > 0.12 {
            // The foot that is farther from where the weight goes, but not the same one again unless it is much farther.
            let far = |q: usize| f[q].distance(goal + left * if q == 0 { 0.12 } else { -0.12 }) + if self.last == q { -0.18 } else { 0.0 } + if self.feet[q] == Foot::Air { 0.3 } else { 0.0 };
            let q = if far(0) > far(1) { 0 } else { 1 }; let to = goal + off * 0.25 + left * if q == 0 { 0.12 } else { -0.12 }; let hip = flat(l[PELVIS].x); let to = hip + (to - hip).clamp_length_max(0.72); let to = self.kept_in(to); self.feet[q] = Foot::Step { from: l[FOOT + q].x, to, at: t }; self.last = q; } }
    }
}
/// What a body does about it: stands, steps, drives, reaches and holds on.
fn act(men: &[Body], all: &mut [Solid], n: usize, hunts: Option<(usize, Tackle)>, foe: Option<usize>) {
    let m = &men[n]; let b0 = n * N; let mass: f32 = all[b0..b0 + N].iter().map(|o| o.m).sum(); let able = m.able; let t = m.t; 
    // Getting up is work: each part is pulled along only as hard as a man can, so weight, the ground and whoever is in the way all count.
    if let Some(goal) = &m.goal { for k in 0..N { if m.tuck && [5, 7, 9].contains(&k) { continue; } let o = &mut all[b0 + k]; let (x, q, v) = goal[k]; let strong = if k <= CHEST { 30.0 } else { 38.0 }; let a = ((x - o.x) * 190.0 + (v - o.v) * 24.0).clamp_length_max(strong) + Vec3::Z * 9.81 * 0.92; o.force(Vec3::ZERO, a * o.m);
            let e = (short(q * o.q.inverse()) * 150.0 - o.w * 20.0).clamp_length_max(130.0); let i = 1.0 / o.ii.x.max(o.ii.z).max(1e-3); o.torque(e * i); }
        if m.tuck { let k = b0 + 9; let c = &all[b0 + CHEST]; let to = c.at(vec3(-0.09, -0.23, -0.17) * m.tall); let tip = all[k].a.lerp(all[k].b, 0.55); let ra = all[k].q * tip; let g = ((to - all[k].x - ra) * 1500.0 - (all[k].speed(ra) - c.v) * 45.0).clamp_length_max(280.0); all[k].force(ra, g); all[b0 + CHEST].force(Vec3::ZERO, -g); } return; }
    // The muscles inside his thighs keep his legs from being torn apart, whatever threw them: out to the sides least of all.
    { let k = b0 + THIGH; let hips = all[b0].q; let d = [0, 1].map(|q| all[k + q].q * (all[k + q].b - all[k + q].a).normalize()); let d = [0, 1].map(|q| if (all[k + q].at(all[k + q].b) - all[b0].x).length() < (all[k + q].at(all[k + q].a) - all[b0].x).length() { -d[q] } else { d[q] });
        let l = d.map(|v| hips.inverse() * v); let wide = (l[0].x - l[1].x - 0.42).max(0.0); let open = (d[0].angle_between(d[1]) - 0.95).max(0.0); let e = open * 1.0 + wide * 1.4;
        /* Up for a ball he takes off in a long stride, and draws his legs in again behind him. */ let ease = if m.clipped || m.reach.is_none() { 1.0 } else { ramp(t, 0.26, 0.45) }; let e = e * ease; if e > 0.0 { let r = [0, 1].map(|q| { let o = &all[k + q]; let (a, b) = (o.q * o.a, o.q * o.b); if b.dot(d[q]) > a.dot(d[q]) { b } else { a } }); let gap = (all[k + 1].x + r[1]) - (all[k].x + r[0]); let n = gap.normalize_or(Vec3::X); let apart = (all[k + 1].speed(r[1]) - all[k].speed(r[0])).dot(n); let g = n * (e * 1500.0 + apart * 60.0 * (e * 5.0).min(1.0)).clamp(0.0, 900.0); all[k].force(r[0], g); all[k + 1].force(r[1], -g); } }
    let mut on = 0; let hunting = hunts.is_some(); let lifts = hunts.is_some_and(|h| h.1.lifts()); let throws = hunts.is_some_and(|h| h.1.throws()); let (carry, down) = hunts.map_or((0.0, 1.0), |h| h.1.beats()); /* Which way he goes over: back past the head, or round the hip. */ let over = if matches!(hunts, Some((_, Tackle::Toss))) { (Vec3::Z.cross(m.way) - m.way * 0.25).normalize() } else { -m.way }; let up = if lifts { ramp(t, 0.03, if throws { carry * 0.75 } else { 0.34 }) } else { 0.0 }; let load = if lifts { let o = foe.unwrap_or(n); all[o * N..o * N + N].iter().map(|o| o.m).sum::<f32>() * up * (1.0 - ramp(t, carry, carry + 0.10)) } else { 0.0 }; let own: f32 = all[b0..b0 + N].iter().map(|o| o.m).sum(); /* A heavy man hardly leaves the ground. */ let strong = if lifts { let o = foe.unwrap_or(n); (own / all[o * N..o * N + N].iter().map(|o| o.m).sum::<f32>()).clamp(0.55, 1.15) } else { 1.0 }; let slam = if lifts { ramp(t, carry, carry + down) } else { 0.0 }; let pulls = matches!(hunts, Some((_, Tackle::Drag | Tackle::HipDrop | Tackle::Swing | Tackle::Roll)));
    for q in 0..2 {
        let k = b0 + FOOT + q;
        // Flat on the ground, toes the way the hips face.
        if able > 0.05 && m.feet[q] != Foot::Air { let leg = (all[b0 + SHIN + q].q * Vec3::Z).z; let face = flat(all[b0].q * -Vec3::Y).normalize_or(-Vec3::Y); let o = &mut all[k]; let to = short(Quat::from_rotation_arc((o.q * Vec3::Z).normalize(), Vec3::Z)) * 30.0 + Vec3::Z * (o.q * -Vec3::Y).cross(face).z * 5.0 - o.w * 1.2; /* Not once the leg above it lies over. */ let over = ramp(leg, 0.55, 0.85); o.torque(to * able * over); }
        match m.feet[q] {
            Foot::Down(p) => { on += 1; let o = &mut all[k]; let e = flat(p - o.x); let g = (e * 7000.0 - flat(o.v) * 160.0).clamp_length_max(if m.trip.is_some_and(|x| x.1.is_some_and(|x| t - x > 0.16)) { 300.0 } else { 700.0 }) * able; /* A foot on the ground can stop him, it can't tow him along. */ let g = if hunting { g } else { let w = flat(m.v).normalize_or_zero(); g - w * g.dot(w).max(0.0) }; o.force(Vec3::ZERO, g); }
            Foot::Step { from, to, at } => { let s = ((t - at) / STEP).clamp(0.0, 1.0); let e = s * s * (3.0 - 2.0 * s); let want = vec3(from.x + (to.x - from.x) * e, from.y + (to.y - from.y) * e, 0.045 + 0.13 * (PI * s).sin()); let go = flat(to - from) * 6.0 * s * (1.0 - s) / STEP;
                let g = ((want - all[k].x) * 1700.0 + (go - all[k].v) * 70.0).clamp_length_max(650.0) * able; all[k].force(Vec3::ZERO, g); all[b0].force(Vec3::ZERO, -g * if m.trip.is_some() || !hunting { 1.0 } else { 0.8 }); }
            // Off balance he gets it back under him as fast as he can.
            Foot::Air if m.save.is_some() && !m.weak => { let p = all[b0].x; let side = flat(all[b0].q * Vec3::X).normalize_or(Vec3::X) * if q == 0 { 0.12 } else { -0.12 }; let far = if m.last == q { 0.02 } else { 0.10 }; let to = flat(p) + flat(m.v) * far + side + Vec3::Z * 0.04; let g = ((to - all[k].x) * 1500.0 - (all[k].v - flat(m.v)) * 60.0).clamp_length_max(700.0) * able; all[k].force(Vec3::ZERO, g); all[b0].force(Vec3::ZERO, -g); }
            // Coming down by the line: both legs reach back for the grass inside it.
            Foot::Air if m.rim.is_some() && m.trip.is_none() => { let p = all[b0].x; let side = flat(all[b0].q * Vec3::X).normalize_or(Vec3::X) * if q == 0 { 0.10 } else { -0.10 }; let to = m.kept_in(flat(p) + side) + Vec3::Z * 0.03; let g = ((to - all[k].x) * 1100.0 - (all[k].v - flat(m.v)) * 45.0).clamp_length_max(520.0) * able; all[k].force(Vec3::ZERO, g); all[b0].force(Vec3::ZERO, -g); }
            Foot::Air => {}
        }
    }
    if on > 0 {
        // Legs hold the weight up, and push against the way it is going.
        let o = &mut all[b0]; let sag = match m.trip { Some((_, Some(x))) => 0.09 * ramp(t - x, 0.0, 0.10) - 0.11 * ramp(t - x, 0.12, 0.24) * (1.0 - ramp(t - x, 0.26, 0.40)) + 0.40 * ramp(t - x - m.late, 0.54, 0.95), _ => 0.0 }; let stand = (if hunting { 0.62 + 0.25 * up - 0.38 * slam } else { 0.90 - 0.29 * m.over() } - sag) * m.tall; let g = ((mass * 0.93 + load) * 9.81 + (stand - o.x.z) * 5200.0 - o.v.z * 650.0).clamp(0.0, (mass + load) * 9.81 * 2.4) * able; o.force(Vec3::ZERO, Vec3::Z * g);
        if let (Some((d, _)), true) = (m.brace, t < 0.62) { /* And he keeps running, through him. */ let d = flat(d).normalize_or(m.way); let g = ((5.4 - m.v.dot(d)) * 900.0).clamp(0.0, mass * 17.0) * able; o.force(Vec3::ZERO, d * g * 0.35); all[b0 + CHEST].force(Vec3::ZERO, d * g * 0.65); }
        else if !hunting || pulls { let b = (-flat(m.v) * mass * if m.save.is_some() { 0.9 * (1.0 - 3.0 / m.v.length().max(3.0)) } else if m.trip.is_some() { 0.35 } else if m.tuck { 0.25 } else if pulls { 0.8 } else { 1.4 }).clamp_length_max(if m.trip.is_some() || m.save.is_some() { 420.0 } else { 240.0 }) * able; o.force(Vec3::ZERO, b);
            // With the ball he keeps his legs going: forward if he can, and never just walked backward.
            if m.tuck && m.fight > 0.2 && m.hit.is_some_and(|x| t - x < 1.0) { let g = ((0.6 + 2.8 * m.might - m.v.dot(m.goes)) * 700.0).clamp(0.0, 700.0 + 1200.0 * m.might); o.force(Vec3::ZERO, m.goes * g * able); } }
        else if m.hit.is_none_or(|x| t - x < 1.0) && !(throws && t > carry * 0.5) { let g = ((if m.hit.is_some() { 0.8 + 2.8 * m.might } else { 4.6 } - m.v.dot(m.way)) * 500.0).clamp(0.0, if m.hit.is_some() { 550.0 + 800.0 * m.might } else { 1200.0 }); o.force(Vec3::ZERO, m.way * g * able); }
    }
    // Back straight, or down and into the tackle.
    let lean = if throws { let u = up * (1.0 - slam); ((m.way * (0.35 * (1.0 - up)) + over * (0.12 * up + 1.05 * slam)) + Vec3::Z * (0.55 + 0.45 * u - 0.35 * slam)).normalize() } else if lifts { (m.way * (0.85 - 0.72 * up + 0.88 * slam) + Vec3::Z * (0.52 + 0.46 * up - 0.48 * slam)).normalize() } else if pulls { (Vec3::Z - m.way * 0.45).normalize() } else if hunting { (m.way * 0.74 + Vec3::Z * 0.67).normalize() } else { (Vec3::Z - m.way * 0.10 * m.v.length().min(2.0)).normalize() };
    let k = m.over(); let lean = if k > 0.0 { (Vec3::Z * (1.0 - 0.62 * k) + m.way * 0.90 * k).normalize() } else { lean };
    // Down on one foot, with the other leg flying out to the side to save it.
    let lean = if let Some((k, x)) = m.trip { let down = x.is_some(); let x = x.map_or(0.0, |x| t - x); let out = flat(all[b0].q * Vec3::X).normalize_or(Vec3::X) * if k == 0 { 1.0 } else { -1.0 }; let w = 1.0 - ramp(x, 0.22 + 0.20 * m.odd[3], 0.42 + 0.20 * m.odd[3]);
        if w > 0.0 { let c = b0 + SHIN + k; let hip = all[b0].x; let to = hip + out * (0.12 + 0.12 * m.odd[1]) - m.way * (0.34 - 0.26 * m.odd[2]) - Vec3::Z * (0.56 - (0.06 + 0.12 * m.odd[3]) * ramp(x, 0.0, 0.16)); let g = ((to - all[c].x) * 1500.0 - (all[c].v - all[b0].v) * 60.0).clamp_length_max(if down { 420.0 } else { 220.0 }) * w; all[c].force(Vec3::ZERO, g); all[b0].force(Vec3::ZERO, -g); }
        // The other one reaches down and out ahead for the ground.
        if !down { let c = b0 + SHIN + 1 - k; let o = all[c]; let low = o.at(o.b); let to = all[b0].x + m.way * (0.10 + 0.07 * flat(m.v).length()) - out * 0.10 - Vec3::Z * 0.84 * m.tall; let g = ((to - low) * 1500.0 - (o.v - all[b0].v) * 60.0).clamp_length_max(420.0); all[c].force(low - o.x, g); all[b0].force(Vec3::ZERO, -g); }
        (Vec3::Z + m.way * (0.14 + 0.62 * ramp(x - m.late, 0.05, 0.55)) - out * (0.26 * w - (m.odd[2] - 0.5).signum() * (0.26 + 0.34 * (m.odd[2] - 0.5).abs()) * ramp(x - m.late, 0.35, 0.70))).normalize() } else { lean };
    if on == 0 && (matches!(m.trip, Some((_, None))) || m.leap.is_some()) { let lean = if m.trip.is_none() { (Vec3::Z + m.way * 0.10).normalize() } else { lean }; for k in [PELVIS, CHEST] { let o = &mut all[b0 + k]; let e = short(Quat::from_rotation_arc((o.q * Vec3::Z).normalize(), lean)) * 800.0 - o.w * 50.0; o.torque(e); } }
    // Between two quick steps he hangs on to his balance: his weight is still going over his feet.
    if on == 0 && m.save.is_some() && !m.weak && able > 0.1 { let o = &mut all[b0]; let stand = (0.90 - 0.29 * m.over()) * m.tall; let g = (mass * 0.70 * 9.81 + (stand - o.x.z) * 3200.0 - o.v.z * 500.0).clamp(0.0, mass * 9.81 * 2.0) * able; o.force(Vec3::ZERO, Vec3::Z * g); }
    if on > 0 || m.save.is_some() && !m.weak { for (k, g) in [(PELVIS, 260.0), (CHEST, 300.0)] { let o = &mut all[b0 + k]; let to = if hunting && k == PELVIS { (lean + Vec3::Z * 0.6).normalize() } else { lean }; let mut e = short(Quat::from_rotation_arc((o.q * Vec3::Z).normalize(), to)) * g; if hunting { e += Vec3::Z * (o.q * -Vec3::Y).cross(m.way).z * 120.0; } let w = o.w; let firm = if m.save.is_some() && !m.weak { 2.4 } else if m.trip.is_some() { 1.7 } else if lifts { 2.2 } else { 1.0 }; o.torque((e * firm - w * 22.0 * firm) * able); } }
    // Another man on his shoulder slows him, but he runs right through the tackle.
    if let (Some((o, _)), true) = (hunts, lifts && t < carry + 0.45) { let v = flat(m.v); let fast = v.length(); let g = -v.normalize_or_zero() * ((fast - if throws { 2.0 } else { 4.6 }).max(0.0) * 420.0).min(if throws { 2300.0 } else { 700.0 }) * ramp(t, if throws { 0.0 } else { 0.05 }, if throws { 0.12 } else { 0.25 }); all[b0 + PELVIS].force(Vec3::ZERO, g * 0.5); all[o * N + PELVIS].force(Vec3::ZERO, g * 0.5); }
    // Gets his shoulder under the hips, straightens his legs and carries the man, whose weight comes down through him.
    if let (Some((o, _)), true) = (hunts, lifts && t < carry + down + 0.06 && able > 0.1) {
        let c = b0 + CHEST; let b = o * N + PELVIS; let side = Vec3::Z.cross(m.way); let thrown = t > carry;
        if throws && t > carry - 0.06 {
            // Round and over: his hips swing past the thrower's own, his shoulders lead the way down and his legs follow.
            let u = ((t - carry + 0.06) / (down + 0.06)).clamp(0.0, 1.0); let u = u * u * (1.6 - 0.6 * u); let from = (m.way * 0.55 + Vec3::Z * 0.85).normalize(); let a = (-0.10 + 2.45 * u).max(0.0); let out = (from - over * from.dot(over)).normalize_or(Vec3::Z); let base = from.dot(over).atan2(from.dot(out)); let arc = out * (base + a).cos() + over * (base + a).sin();
            let to = all[b0 + PELVIS].x + arc * 0.62 * m.tall + Vec3::Z * 0.10 * (1.0 - u); let g = ((to - all[b].x) * 3600.0 - (all[b].v - all[b0 + PELVIS].v) * 230.0 + Vec3::Z * load * 9.81 * 0.5).clamp_length_max(1900.0); all[b].force(Vec3::ZERO, g); all[c].force(Vec3::ZERO, -g * 0.6); all[b0 + PELVIS].force(Vec3::ZERO, -g * 0.4);
            let e = 0.25 + 2.0 * u; let up = Vec3::Z * e.cos() + over * e.sin(); let h = o * N + CHEST; let g = ((all[b].x + up * 0.38 - all[h].x) * 2600.0 - (all[h].v - all[b].v) * 110.0).clamp_length_max(700.0); all[h].force(Vec3::ZERO, g); all[b].force(Vec3::ZERO, -g);
            for k in 0..2 { let q = o * N + THIGH + k; let to = all[b].x - (up * 0.6 + arc * -0.5).normalize_or(up) * 0.20; let g = ((to - all[q].x) * 1800.0 - (all[q].v - all[b].v) * 80.0).clamp_length_max(300.0); all[q].force(Vec3::ZERO, g); all[b].force(Vec3::ZERO, -g); }
        } else if !thrown {
            let to = if throws { all[b0 + PELVIS].x + m.way * (0.32 - 0.04 * up) + Vec3::Z * (0.04 + 0.42 * up * strong) * m.tall } else { all[c].x + m.way * 0.25 - side * 0.12 + Vec3::Z * (-0.24 + 0.90 * up * strong) * m.tall }; let g = ((to - all[b].x) * 4600.0 - (all[b].v - all[c].v) * 300.0 + Vec3::Z * load * 9.81 * 0.8).clamp_length_max(2700.0); all[b].force(Vec3::ZERO, g); all[c].force(Vec3::ZERO, -g);
            // Held tight against him, he comes up in one piece.
            if throws { let h = o * N + CHEST; let k = ramp(t, -0.04, 0.05); let g = ((all[b].x + (Vec3::Z + over * 0.25 * up).normalize() * 0.38 - all[h].x) * 4200.0 - (all[h].v - all[b].v) * 190.0).clamp_length_max(1500.0) * k; all[h].force(Vec3::ZERO, g); all[c].force(Vec3::ZERO, -g * 0.6); all[b].force(Vec3::ZERO, -g * 0.4); }
        } else {
            // Down they go together. He keeps him pinned to his chest and puts no more than his own weight on top; the ground does the rest.
            let u = ramp(t, carry, carry + 0.22); let to = all[c].x + m.way * (0.25 + 0.20 * u) - side * 0.10 - Vec3::Z * (0.10 + 0.45 * u); let g = ((to - all[b].x) * 3000.0 - (all[b].v - all[c].v) * 220.0 - Vec3::Z * own * 9.81 * 0.45).clamp_length_max(own * 9.81 * 1.5); all[b].force(Vec3::ZERO, g); all[c].force(Vec3::ZERO, -g);
        }
        // His shoulders go back over his hips as his legs are taken.
        let back = ramp(t, carry - 0.20, carry + 0.06); if back > 0.0 && !throws { let h = o * N + CHEST; let to = all[b].x + (m.way * back + Vec3::Z * (1.0 - back) * 0.8).normalize() * 0.38; let g = ((to - all[h].x) * 2400.0 - (all[h].v - all[b].v) * 100.0).clamp_length_max(1000.0) * back; all[h].force(Vec3::ZERO, g); all[b].force(Vec3::ZERO, -g);
            // The arms behind his thighs scoop them up, so he can't get his feet back under him.
            for k in 0..2 { let q = o * N + THIGH + k; let to = all[b].x - m.way * 0.17 + Vec3::Z * 0.10 + flat(all[b].q * Vec3::X) * if k == 0 { 0.10 } else { -0.10 }; let g = ((to - all[q].x) * 2600.0 - (all[q].v - all[b].v) * 90.0).clamp_length_max(620.0) * back; all[q].force(Vec3::ZERO, g); all[c].force(Vec3::ZERO, -g * 0.5); all[b].force(Vec3::ZERO, -g * 0.5); } }
    }
    // Not there yet: he runs in after him, faster than the other gets away, until his chest is on him.
    else if let (Some((o, _)), true) = (hunts, on > 0 && able > 0.2 && t < 0.70 && m.grab.iter().all(|g| g.is_none())) { let q = &all[o * N + BELLY]; let to = flat(q.x - all[b0 + CHEST].x); let gap = (to.length() - 0.30).max(0.0); let want = flat(q.v) + to.normalize_or_zero() * (gap * 9.0).min(3.6); let g = ((want - flat(m.v)) * mass * 9.0).clamp_length_max(1300.0) * able; for (k, w) in [(PELVIS, 0.55), (CHEST, 0.45)] { all[b0 + k].force(Vec3::ZERO, g * w); } }
    // Squeezes in tight once it has a hold.
    else if let (Some((o, how)), true, true) = (hunts, m.down < 0.9, m.grab.iter().any(|g| g.is_some())) { let k = match how { Tackle::Ankle | Tackle::Roll => THIGH, Tackle::HipDrop => PELVIS, Tackle::Drag | Tackle::Swing => CHEST, _ => BELLY }; let b = o * N + k; let to = all[b].x - m.way * (all[b].r + 0.12) + Vec3::Z.cross(m.way) * 0.10; let c = b0 + CHEST; let g = ((to - all[c].x) * 3000.0 - (all[c].v - all[b].v) * 120.0).clamp_length_max(1100.0); all[c].force(Vec3::ZERO, g); all[b].force(Vec3::ZERO, -g);
        // And takes him down: what is pulled one way on him pushes the other way on the one who pulls.
        let h = m.held; let k = ramp(h, 0.05, 0.28) * (1.0 - ramp(h, 0.80, 1.20)) * (own / all[o * N..o * N + N].iter().map(|o| o.m).sum::<f32>()).clamp(0.75, 1.25); let mut pull = |a: usize, p: usize, g: Vec3| { let g = g * k; all[o * N + a].force(Vec3::ZERO, g); all[b0 + p].force(Vec3::ZERO, -g); };
        match how {
            // Shoulder drives his chest back while the arms draw his hips in, so he folds over and goes down underneath.
            Tackle::Wrap => { pull(CHEST, CHEST, m.way * 420.0 - Vec3::Z * 160.0); pull(THIGH, PELVIS, -m.way * 210.0 + Vec3::Z * 60.0); pull(THIGH + 1, PELVIS, -m.way * 210.0 + Vec3::Z * 60.0); }
            // Sits back and hauls the shoulders down behind him.
            Tackle::Drag => { pull(CHEST, PELVIS, -m.way * 430.0 - Vec3::Z * 330.0); pull(PELVIS, PELVIS, -Vec3::Z * 120.0); }
            // Swings round the side of him, all his weight on the hips.
            Tackle::HipDrop => { let side = Vec3::Z.cross(m.way); pull(PELVIS, PELVIS, -m.way * 240.0 - Vec3::Z * 420.0); pull(CHEST, CHEST, side * 170.0 - m.way * 160.0); }
            // Rolls over sideways with both legs in his arms.
            Tackle::Roll => { let side = Vec3::Z.cross(m.way); pull(THIGH, CHEST, side * 330.0 - Vec3::Z * 60.0); pull(THIGH + 1, CHEST, side * 330.0 - Vec3::Z * 60.0); pull(CHEST, PELVIS, -side * 190.0 - Vec3::Z * 120.0); }
            // Plants, turns, and slings him round by the shoulders.
            Tackle::Swing => { let side = Vec3::Z.cross(m.way); pull(CHEST, PELVIS, side * 470.0 - m.way * 190.0 - Vec3::Z * 230.0); pull(PELVIS, CHEST, -side * 150.0); }
            // Hauls the ball arm down and away while the other arm holds on.
            Tackle::Rip => { pull(FORE + 1, CHEST, -m.way * 130.0 - Vec3::Z * 170.0); pull(CHEST, CHEST, m.way * 330.0 - Vec3::Z * 180.0); pull(THIGH, PELVIS, -m.way * 170.0); pull(THIGH + 1, PELVIS, -m.way * 170.0); }
            _ => {} } }
    // The drive behind a hit: his legs push off the grass, up through the shoulder. What that does to the other man is up to where and how hard they meet.
    if let Some((d, f)) = m.brace { let k = f * ramp(t, 0.0, 0.02) * (1.0 - ramp(t, 0.13, 0.19)); if k > 0.0 && all[b0 + PELVIS].x.z > 0.40 * m.tall { let g = d * mass * k; for (q, w) in [(PELVIS, 0.35), (BELLY, 0.20), (CHEST, 0.45)] { all[b0 + q].force(Vec3::ZERO, g * w); } } }
    for q in 0..2 {
        let k = b0 + HAND + q; let tip = all[k].a.lerp(all[k].b, 0.55); let mut want = None;
        if let Some((o, how)) = hunts {
            if let Some((b, spot)) = m.grab[q] { let most = 1500.0 - 1000.0 * ramp(m.down, 0.9, 1.6); let (x, y) = two(all, k, o * N + b); let (ra, rb) = (x.q * tip, y.q * spot); let e = y.x + rb - x.x - ra; let g = (e * 9000.0 + (y.speed(rb) - x.speed(ra)) * 110.0).clamp_length_max(most); x.force(ra, g); y.force(rb, -g); continue; }
            if m.down < 1.2 { let c = &all[o * N + target(how, q, &all[o * N..o * N + N], m.way)]; let side = Vec3::Z.cross(m.way) * if q == 0 { 1.0 } else { -1.0 }; let past = (all[k].at(tip) - c.x).dot(m.way); let r = c.r + 0.04;
                // First wide of him, then in behind.
                if how.lifts() { let at = c.x + c.q * locked(q, c, m.way); let round = side * 0.17 * (1.0 - ramp(past, -0.10, 0.12)); want = Some((at + round - m.way * 0.16 * (1.0 - ramp(past, -0.10, 0.12)), 3200.0, 700.0)); } else {
                want = Some((c.x + side * (r + 0.09 - 0.20 * ramp(past, -0.12, 0.10)) + m.way * r.min(past + 0.16) - Vec3::Z * if q == 0 { 0.10 } else { 0.0 }, 2600.0, 620.0)); } }
        } else if (m.hit.is_some() || foe.is_none()) && !(m.tuck && q == 1) && m.down < 0.9 {
            if 1.0 - able > 0.45 && all[b0 + CHEST].x.z > 0.35 {
                // Out to where the ground is coming from.
                let s = all[b0 + ARM + q].x; let d = flat(m.v).normalize_or(-m.way); let out = flat(all[b0 + CHEST].q * Vec3::X) * if q == 0 { 1.0 } else { -1.0 }; want = Some((vec3(s.x, s.y, 0.05) + d * 0.30 + out * 0.28, 1300.0, 330.0));
            } else if let Some(o) = foe { // Shoves at the one who hangs on.
                let o = &all[o * N + CHEST]; let top = o.at(vec3(0.0, 0.10, 0.12)); want = Some((top + (all[k].x - top).normalize_or(Vec3::Z) * 0.10, 1100.0, 260.0)); }
        }
        // The free hand goes down for the grass ahead of him, and once it is there it holds him up.
        if q == 0 && m.over() > 0.25 { let k2 = m.over(); let s = all[b0 + ARM].x; let out = flat(all[b0 + CHEST].q * Vec3::X); want = Some((vec3(s.x, s.y, 0.03) + m.way * 0.16 + out * 0.08, 3600.0, 760.0)); if all[k].at(tip).z < 0.16 { let push = if m.weak { 120.0 } else { 520.0 }; all[b0 + CHEST].force(Vec3::ZERO, (Vec3::Z - m.way * 0.12) * push * k2); all[k].force(all[k].q * tip, -flat(all[k].v) * 9.0); } }
        // Both hands up for the ball.
        if let (Some(p), false) = (m.reach, m.tuck) { let side = flat(all[b0 + CHEST].q * Vec3::X) * if q == 0 { 0.085 } else { -0.085 }; let s = all[b0 + ARM + q].x; let c = all[b0 + CHEST].q; let l = c.inverse() * (p - s); let up = (l.z / 0.4).clamp(0.0, 1.0); let p = if m.dived || m.laid { p } else { s + c * l.with_y(l.y.min(-0.15 + 0.33 * up)) }; want = Some((s + (p + side - s).clamp_length_max(0.80 * m.tall), 3300.0, 380.0)); }
        // The one with the ball pulls it in, both hands on it at first.
        if m.tuck && m.down < 1.6 && (q == 1 || m.save.is_none() && m.t < if m.trip.is_some() { 1.25 } else { 0.85 } && m.fight > 0.1 && hunts.is_none()) { let c = &all[b0 + CHEST]; want = Some((c.at(vec3(if q == 1 { -0.09 } else { 0.03 }, -0.23, -0.17) * m.tall), 1500.0, 280.0)); }
        if let Some((to, hard, most)) = want { let ra = all[k].q * tip; let base = all[b0 + CHEST].v; let e = to - all[k].x - ra; let g = (e * hard - (all[k].speed(ra) - base) * 45.0).clamp_length_max(most); all[k].force(ra, g); all[b0 + CHEST].force(Vec3::ZERO, -g); }
    }
}
