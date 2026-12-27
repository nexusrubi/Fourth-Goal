//! Hands and the ball. The ball is solid: palms stop at it, and every finger joint closes until it touches.
use crate::body::{Pose, Rig, NB};
use glam::{vec3, Quat, Vec3};

/// Half the ball's width and length.
pub const BALL: Vec3 = vec3(0.086, 0.086, 0.142);
const SKIN: f32 = 0.010;
const PALM: f32 = 0.017;

/// What a man's hands are doing about the ball.
#[derive(Clone, Copy, PartialEq)]
pub enum Grab { Off, /** It is on its way: open, then close as it comes in. */ Wait, /** In both hands. */ Both, /** In under his arm. */ Carry }
#[derive(Clone)]
pub struct Grip { /** How much his head is on the ball, and how it is turned for it. */ eyes: f32, turn: Quat, on: f32, /** How far his palm is turned up under it as he falls. */ under: f32, arm: [f32; 2], bend: [f32; NB] }
impl Default for Grip { fn default() -> Self { Grip { eyes: 0.0, turn: Quat::IDENTITY, on: 0.0, under: 0.0, arm: [0.0; 2], bend: [0.15; NB] } } }

fn ramp(x: f32, a: f32, b: f32) -> f32 { let t = ((x - a) / (b - a)).clamp(0.0, 1.0); t * t * (3.0 - 2.0 * t) }
/// How far a point is outside the ball, and which way is out.
pub fn outside(p: Vec3, ball: (Vec3, Quat)) -> (f32, Vec3) {
    let q = ball.1.inverse() * (p - ball.0); let k = (q / BALL).length().max(1e-4); let g = q / (BALL * BALL); let n = g.length().max(1e-4);
    ((k * (k - 1.0) / n).max(-0.086), ball.1 * (g / n))
}
/// The places on a palm that can touch.
pub fn palm(rig: &Rig, p: &Pose, i: usize, tall: f32) -> [Vec3; 6] {
    let (f, n) = rig.palm(i); let a = f.cross(n); let h = rig.id.hand[i];
    [(0.02, 0.0), (0.05, 0.022), (0.05, -0.022), (0.085, 0.030), (0.085, 0.0), (0.085, -0.030)].map(|(x, y)| p.at[h] + p.rot[h] * ((f * x + a * y) * tall))
}
/// Where a ball sits between his two palms.
pub fn cup(rig: &Rig, p: &Pose, tall: f32) -> Vec3 { [0, 1].map(|i| { let (f, n) = rig.palm(i); let h = rig.id.hand[i]; p.at[h] + p.rot[h] * (f * 0.075 + n * 0.075) * tall }).iter().sum::<Vec3>() * 0.5 }
fn under(rig: &Rig, mut b: usize, top: usize) -> bool { while b != usize::MAX { if b == top { return true; } b = rig.bones[b].up; } false }

impl Grip {
    /// In the air his neck still works: his face goes to the ball and stays on it all the way in.
    pub fn gaze(&mut self, rig: &Rig, p: &mut Pose, ball: Vec3, see: bool, dt: f32) {
        self.eyes += (if see { 1.0 } else { 0.0 } - self.eyes) * (1.0 - (-dt / if see { 0.07 } else { 0.18 }).exp()); if self.eyes < 0.01 { self.turn = Quat::IDENTITY; return; }
        let id = &rig.id; let (n, h, c) = (id.neck, id.head, p.rot[id.spine[2]]); let face = p.rot[h] * -Vec3::Y; let eye = p.at[h] + p.rot[h] * vec3(0.0, -0.08, 0.10); let to = (ball - eye).normalize_or(face);
        // As far as a neck goes from straight ahead.
        let q = c.inverse() * to; let front = -Vec3::Y; let a = q.angle_between(front); let q = if a > 1.60 { Quat::from_axis_angle(front.cross(q).normalize_or(Vec3::Z), 1.60) * front } else { q }; let want = (c * q).normalize();
        let full = Quat::from_rotation_arc(face, want); if see { self.turn = self.turn.slerp(full, 1.0 - (-dt / 0.038).exp()); } let full = Quat::IDENTITY.slerp(self.turn, self.eyes); let half = Quat::IDENTITY.slerp(full, 0.45);
        let mut rot = p.rot; for b in 0..NB { if under(rig, b, h) { rot[b] = (full * rot[b]).normalize(); } else if under(rig, b, n) { rot[b] = (half * rot[b]).normalize(); } } let tall = p.at[id.calf[0]].distance(p.at[id.thigh[0]]) / rig.bones[id.calf[0]].at.distance(rig.bones[id.thigh[0]].at); *p = rig.place(p.at[0], &rot, tall);
    }
    /// Moves his hands to the outside of the ball and closes his fingers on it.
    pub fn hold(&mut self, rig: &Rig, p: &mut Pose, ball: (Vec3, Quat), what: Grab, tall: f32, fell: bool, dt: f32) {
        let id = &rig.id; let want = if what == Grab::Off || what == Grab::Wait && p.at[id.neck].distance(ball.0) > 5.0 { 0.0 } else { 1.0 };
        self.on += (want - self.on) * (1.0 - (-dt / 0.07).exp()); if self.on < 0.01 { return; }
        // Falling with it, the same: palm up under it.
        if fell { self.under += (if what == Grab::Carry { 1.0 } else { 0.0 } - self.under) * (1.0 - (-dt / 0.06).exp()); if self.under > 0.01 { let (l, h) = (id.low[1], id.hand[1]); let along = (p.at[h] - p.at[l]).normalize_or(-Vec3::Y); let (a, b) = crate::body::roll_under(rig, p.rot[id.spine[2]], along, p.rot[l], p.rot[h], self.under); let by = b * p.rot[h].inverse(); let mut rot = p.rot; for k in 0..NB { if under(rig, k, h) { rot[k] = (by * rot[k]).normalize(); } } rot[l] = a; *p = rig.place(p.at[0], &rot, tall); } } else { self.under = if what == Grab::Carry { 1.0 } else { 0.0 }; }
        for i in 0..2 {
            // Off the ball, or onto it once he has it.
            let least = palm(rig, p, i, tall).map(|x| outside(x, ball)).into_iter().fold((9.0f32, Vec3::Z), |a, b| if b.0 < a.0 { b } else { a });
            let gap = least.0 - PALM; let mut to = Vec3::ZERO;
            { let pull = if what == Grab::Both { 1.0 - ramp(gap, 0.12, 0.24) } else if what == Grab::Carry && i == 1 { 1.0 - ramp(gap, 0.08, 0.18) } else { 0.0 }; self.arm[i] += (pull - self.arm[i]) * (1.0 - (-dt / 0.05).exp());
                if gap < 0.0 || self.arm[i] > 0.01 { let (mut q, w) = (p.clone(), p.at[id.hand[i]]); for _ in 0..4 { let l = palm(rig, &q, i, tall).map(|x| outside(x, ball)).into_iter().fold((9.0f32, Vec3::Z), |a, b| if b.0 < a.0 { b } else { a }); let g = l.0 - PALM; let m = -l.1 * if g > 0.0 { g * self.arm[i] } else { g }; to = (to + m).clamp_length_max(0.16); q.at[id.hand[i]] = w + to; } } }
            if to.length() > 1e-4 { shift(rig, p, i, to, tall); }
            self.fingers(rig, p, ball, what, tall, dt, i);
            // A finger with nowhere to go takes the hand with it.
            for _ in 0..4 { let w = id.fingers.iter().filter(|x| x.1 == i).flat_map(|x| { let e = p.at[x.0] + p.rot[x.0] * ((rig.bones[x.0].tip - rig.bones[x.0].at) * tall * 0.9); [p.at[x.0], e] }).map(|x| outside(x, ball)).fold((9.0f32, Vec3::Z), |a, b| if b.0 < a.0 { b } else { a }); if w.0 > 0.0 { break; } shift(rig, p, i, w.1 * (0.004 - w.0), tall); }
        }
    }
    /// His arms went as far as they go. The ball stays in the hand that carries it, wherever that ended up, and the other hand finds it again. Where the ball is now.
    pub fn close(&mut self, rig: &Rig, p: &mut Pose, ball: (Vec3, Quat), was: (Vec3, Quat), what: Grab, tall: f32, held: bool) -> (Vec3, Quat) {
        if self.on < 0.01 { return ball; } let id = &rig.id; let h = id.hand[1]; let turn = |p: &Pose| { let q = p.rot[h] * was.1.inverse(); (p.at[h] + q * (ball.0 - was.0), (q * ball.1).normalize()) }; let mut now = if held { turn(p) } else { ball };
        let hands = if held { 0..1 } else { 0..2 };
        // The other hand goes along with it.
        if held && p.at[id.hand[0]].distance(ball.0) < 0.30 { let by = now.0 - ball.0; if by.length() > 1e-4 { shift(rig, p, 0, by, tall); if rig.whole(p, tall) { now = turn(p); } } }
        for _ in 0..4 { let mut deep = false; for i in hands.clone() { let w = palm(rig, p, i, tall).into_iter().chain(id.fingers.iter().filter(|x| x.1 == i && x.2 <= 1).map(|x| p.at[x.0])).map(|x| outside(x, now)).fold((9.0f32, Vec3::Z), |a, b| if b.0 < a.0 { b } else { a }); if w.0 < 0.0 { deep = true; shift(rig, p, i, w.1 * (0.006 - w.0), tall); } } if !deep || !rig.whole(p, tall) { break; } if held { now = turn(p); } }
        for i in hands { self.fingers(rig, p, now, what, tall, 0.0, i); for _ in 0..8 { let w = id.fingers.iter().filter(|x| x.1 == i).flat_map(|x| { let e = p.at[x.0] + p.rot[x.0] * ((rig.bones[x.0].tip - rig.bones[x.0].at) * tall * 0.9); [p.at[x.0], e] }).map(|x| outside(x, now)).fold((9.0f32, Vec3::Z), |a, b| if b.0 < a.0 { b } else { a }); if w.0 >= 0.0 { break; } shift(rig, p, i, w.1 * (0.010 - w.0), tall); rig.whole(p, tall); } } now
    }
    fn fingers(&mut self, rig: &Rig, p: &mut Pose, ball: (Vec3, Quat), what: Grab, tall: f32, dt: f32, i: usize) {
        let id = &rig.id;
            // Fingers.
            let (f, n) = rig.palm(i); let a = f.cross(n).normalize(); let far = p.at[id.hand[i]].distance(ball.0); let near = p.at[id.hand[i]] + p.rot[id.hand[i]] * (f * 0.085 * tall);
            let shut = match what { Grab::Off => 0.0, Grab::Wait => 1.0 - ramp(outside(near, ball).0, 0.03, 0.13), _ => 1.0 - ramp(outside(near, ball).0, 0.10, 0.22) };
            // The other hand goes back to what it was doing.
            let on = self.on * if matches!(what, Grab::Wait | Grab::Both) { 1.0 } else { 1.0 - ramp(far, 0.24, 0.34) };
            for &(b, s, k, thumb) in id.fingers.iter().filter(|x| x.1 == i) { let _ = s; let k = k.clamp(1, 3); let u = rig.bones[b].up; let old = p.rot[b];
                let at = p.at[u] + p.rot[u] * ((rig.bones[b].at - rig.bones[u].at) * tall); let end = id.fingers.iter().find(|x| rig.bones[x.0].up == b).map_or(rig.bones[b].tip, |x| rig.bones[x.0].at); let bone = (end - rig.bones[b].at) * tall;
                let ax = if thumb { bone.normalize_or(f).cross(n).normalize_or(a) } else { a };
                // Spread wide until it comes.
                let fan = if k == 1 && !thumb { let side = (rig.bones[b].at - rig.bones[id.hand[i]].at).dot(a); Quat::from_rotation_arc(f, (f + a * side * 5.0 * (1.0 - 0.45 * shut)).normalize()) } else { Quat::IDENTITY };
                let (open, most) = if thumb { ([0.0, 0.05, 0.05][k - 1], [0.55, 0.55, 0.60][k - 1]) } else { ([0.12, 0.22, 0.16][k - 1], [1.15, 1.30, 0.95][k - 1]) };
                let turn = |c: f32| Quat::from_axis_angle(ax, c) * fan; let clear = |c: f32| { let d = p.rot[u] * turn(c) * bone; [0.35, 0.7, 1.0].iter().all(|x| outside(at + d * *x, ball).0 > SKIN) };
                let mut c = self.bend[b] + (open + (most - open) * shut - self.bend[b]) * (1.0 - (-dt / 0.045).exp());
                if !clear(c) { // Back out to where it just touches.
                    let mut x = c; while x > -0.45 && !clear(x) { x -= 0.06; } let (mut lo, mut hi) = (x, x + 0.06); for _ in 0..4 { let m = (lo + hi) * 0.5; if clear(m) { lo = m; } else { hi = m; } } c = lo; }
                self.bend[b] = c; p.rot[b] = old.slerp((p.rot[u] * turn(c)).normalize(), on); p.at[b] = at;
            }
    }
}
/// The last moment before it gets there: his eyes have it, and his hands go to the very place it comes past him. `v` is how fast it comes at him.
pub fn meet(rig: &Rig, p: &mut Pose, ball: Vec3, v: Vec3, one: Option<usize>, tall: f32, tip: bool) {
    let at = |p: &Pose, i: usize| { let (f, n) = rig.palm(i); let h = rig.id.hand[i]; p.at[h] + p.rot[h] * (f * 0.075 + n * 0.075) * tall }; let c = match one { Some(k) => at(p, k), None => cup(rig, p, tall) };
    let v = v - Vec3::Z * if tip { 0.8 } else { 0.0 }; let s = ((c - ball).dot(v) / v.length_squared().max(1.0)).max(0.0); if s > 0.26 { return; } let s = s.max(0.0); let q = ball + v * s - Vec3::Z * 4.905 * s * s;
    // Out in front of his chest, never round behind it.
    let id = &rig.id; let chest = p.at[id.spine[2]]; let f = p.rot[id.spine[2]] * -Vec3::Y; let q = q + f * (0.20 * tall - (q - chest).dot(f)).max(0.0); let w = (1.0 - ramp(s, 0.05, 0.24)) * (1.0 - ramp(q.distance(c), 0.45, 0.75)); let by = (q - c).clamp_length_max(0.42 * tall) * w; if by.length() < 0.004 { return; }
    for i in 0..2 { if one.is_none_or(|k| k == i) { shift(rig, p, i, by, tall); } }
}
/// Moves a hand by this much, bending the shoulder and elbow, with the hand turned as it was.
fn shift(rig: &Rig, p: &mut Pose, i: usize, by: Vec3, tall: f32) {
    let id = &rig.id; let (u, l, h) = (id.up[i], id.low[i], id.hand[i]); let (sh, el, w) = (p.at[u], p.at[l], p.at[h]); let (l1, l2) = (el.distance(sh), w.distance(el));
    let d = w + by - sh; let far = d.length().clamp((l1 - l2).abs() + 0.02, (l1 + l2) * 0.998); let d = d.normalize_or(Vec3::Z); let out = el - sh; let side = (out - d * out.dot(d)).normalize_or(d.any_orthonormal_vector());
    let x = (l1 * l1 - l2 * l2 + far * far) / (2.0 * far); let y = (l1 * l1 - x * x).max(0.0).sqrt(); let e2 = sh + d * x + side * y; let w2 = sh + d * far;
    let (a, b) = (Quat::from_rotation_arc((el - sh).normalize(), (e2 - sh).normalize()), Quat::from_rotation_arc((w - el).normalize(), (w2 - e2).normalize())); let mut rot = p.rot;
    for k in 0..NB { if under(rig, k, h) { continue; } if under(rig, k, l) { rot[k] = (b * rot[k]).normalize(); } else if under(rig, k, u) { rot[k] = (a * rot[k]).normalize(); } }
    *p = rig.place(p.at[0], &rot, tall);
}
/// A ball that isn't caught comes off the hands. Gives its new place and speed.
pub fn off_hands(rig: &Rig, p: &Pose, tall: f32, ball: (Vec3, Quat), v: Vec3, with: Vec3) -> Option<(Vec3, Vec3)> {
    for i in 0..2 { let (d, out) = palm(rig, p, i, tall).map(|x| outside(x, ball)).into_iter().fold((9.0f32, Vec3::Z), |a, b| if b.0 < a.0 { b } else { a }); let out = -out; let into = (v - with).dot(out); if d < PALM && into < 0.0 { return Some((ball.0 + out * (PALM - d), v - out * into * 1.35)); } } None
}
