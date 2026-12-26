//! How a man kicks a football: the last two steps, the foot planted beside it, the hips opening and coming through, the leg up after the ball, and down onto that same foot.
use crate::{body::*, book::Kind, play::*}; use glam::*;
use std::f32::consts::PI;
const G: f32 = 9.81;
/// Seconds from the foot meeting the ball. Then his hips (right, forward, up), how his pelvis and his chest are turned, leaned forward and tipped left, each foot (right, forward, off the grass, turned, heel up), and each hand from its shoulder.
type Key = (f32, [f32; 3], [f32; 3], [f32; 3], [f32; 5], [f32; 5], [f32; 3], [f32; 3]);
/// Off the ground: from the left and behind, round the ball. All of it from the middle of the ball.
const PLACE: [Key; 14] = [
    (-0.64, [-1.55, -2.20, 0.95], [-0.55, 0.12, 0.00], [-0.50, 0.22, 0.00], [-1.45, -2.05, 0.00, -0.50, 0.00], [-1.72, -2.45, 0.00, -0.50, 0.20], [0.20, -0.15, -0.42], [-0.20, 0.05, -0.45]),
    (-0.48, [-1.25, -1.78, 0.93], [-0.60, 0.18, 0.00], [-0.45, 0.30, 0.00], [-1.45, -2.05, 0.00, -0.50, 0.30], [-1.15, -1.75, 0.12, -0.50, 0.10], [0.20, -0.25, -0.35], [-0.20, 0.12, -0.42]),
    (-0.34, [-0.92, -1.28, 0.91], [-0.60, 0.12, 0.05], [-0.45, 0.28, 0.05], [-1.40, -1.95, 0.10, -0.50, 0.90], [-0.80, -1.18, 0.00, -0.45, 0.00], [0.32, -0.10, -0.30], [-0.20, -0.10, -0.42]),
    (-0.20, [-0.63, -0.80, 0.90], [-0.70, 0.00, 0.14], [-0.42, 0.15, 0.12], [-0.62, -0.50, 0.16, -0.20, -0.25], [-0.84, -1.24, 0.06, -0.50, 0.80], [0.48, 0.02, 0.05], [-0.18, -0.30, -0.32]),
    (-0.09, [-0.47, -0.50, 0.88], [-0.75, -0.08, 0.22], [-0.38, 0.10, 0.18], [-0.33, -0.06, 0.00, -0.08, 0.00], [-0.72, -1.12, 0.50, -0.60, 1.45], [0.50, 0.00, 0.16], [-0.15, -0.36, -0.25]),
    (-0.035, [-0.40, -0.38, 0.88], [-0.45, -0.06, 0.27], [-0.30, 0.22, 0.18], [-0.33, -0.06, 0.00, -0.08, 0.00], [-0.40, -0.70, 0.27, -0.55, 1.25], [0.49, -0.12, 0.13], [-0.20, -0.18, -0.36]),
    (0.0, [-0.36, -0.30, 0.90], [-0.15, -0.08, 0.28], [-0.22, 0.30, 0.18], [-0.33, -0.06, 0.00, -0.08, 0.00], [0.01, -0.15, 0.06, -0.35, 0.80], [0.45, -0.22, 0.08], [-0.25, 0.00, -0.42]),
    (0.06, [-0.34, -0.20, 0.92], [0.10, -0.16, 0.25], [-0.12, 0.32, 0.12], [-0.33, -0.06, 0.00, -0.08, 0.10], [0.02, 0.42, 0.42, -0.20, 0.60], [0.30, -0.38, 0.02], [-0.30, 0.14, -0.38]),
    (0.15, [-0.31, -0.04, 0.95], [0.32, -0.28, 0.16], [-0.02, 0.28, 0.06], [-0.33, -0.06, 0.00, -0.08, 0.45], [-0.10, 0.76, 0.98, 0.05, 0.10], [0.04, -0.48, -0.05], [-0.36, 0.26, -0.28]),
    (0.26, [-0.27, 0.14, 0.97], [0.42, -0.28, 0.10], [0.05, 0.24, 0.02], [-0.33, -0.04, 0.04, -0.05, 0.85], [-0.22, 0.92, 1.05, 0.10, -0.05], [-0.05, -0.46, -0.12], [-0.38, 0.26, -0.22]),
    (0.42, [-0.22, 0.42, 0.94], [0.25, -0.05, 0.04], [0.10, 0.25, 0.00], [-0.33, 0.05, 0.13, 0.00, 1.00], [-0.16, 0.92, 0.38, 0.05, -0.15], [0.10, -0.36, -0.28], [-0.30, 0.10, -0.36]),
    (0.56, [-0.20, 0.68, 0.89], [0.10, 0.12, 0.00], [0.04, 0.28, 0.00], [-0.36, 0.35, 0.16, 0.00, 0.70], [-0.10, 0.86, 0.00, 0.00, 0.00], [0.20, -0.20, -0.38], [-0.22, -0.05, -0.42]),
    (0.80, [-0.22, 1.02, 0.94], [0.00, 0.08, 0.00], [0.00, 0.15, 0.00], [-0.34, 1.12, 0.00, 0.00, 0.00], [-0.10, 0.86, 0.00, 0.00, 0.35], [0.20, -0.10, -0.42], [-0.20, -0.05, -0.43]),
    (1.10, [-0.22, 1.15, 0.96], [0.00, 0.03, 0.00], [0.00, 0.08, 0.00], [-0.34, 1.14, 0.00, 0.00, 0.00], [-0.09, 1.14, 0.00, 0.00, 0.00], [0.16, -0.06, -0.45], [-0.16, -0.06, -0.45])];
/// Out of the hands: straight at it, the ball dropped onto the foot. All of it from the grass under where they meet.
const PUNT: [Key; 14] = [
    (-0.64, [-0.10, -1.95, 0.95], [0.00, 0.08, 0.00], [0.00, 0.18, 0.00], [-0.22, -1.75, 0.00, 0.05, 0.00], [0.02, -2.15, 0.00, -0.05, 0.30], [-0.15, -0.40, -0.28], [0.08, -0.40, -0.28]),
    (-0.48, [-0.10, -1.65, 0.93], [0.00, 0.12, 0.00], [0.00, 0.22, 0.00], [-0.22, -1.75, 0.00, 0.05, 0.25], [0.02, -1.62, 0.10, -0.05, 0.10], [-0.14, -0.41, -0.30], [0.07, -0.42, -0.29]),
    (-0.34, [-0.10, -1.35, 0.92], [-0.05, 0.10, 0.00], [0.00, 0.22, 0.00], [-0.22, -1.66, 0.09, 0.05, 0.80], [0.02, -1.18, 0.00, -0.05, 0.00], [-0.10, -0.42, -0.30], [0.06, -0.46, -0.31]),
    (-0.20, [-0.10, -1.08, 0.90], [-0.12, 0.00, 0.05], [-0.05, 0.16, 0.05], [-0.22, -1.02, 0.16, 0.05, -0.15], [0.02, -1.24, 0.06, -0.05, 0.80], [0.30, -0.28, -0.10], [0.00, -0.48, -0.36]),
    (-0.09, [-0.10, -0.88, 0.89], [-0.30, -0.08, 0.10], [-0.10, 0.14, 0.08], [-0.22, -0.70, 0.00, 0.03, 0.00], [0.04, -1.42, 0.42, -0.10, 1.40], [0.48, -0.08, 0.06], [-0.10, -0.40, -0.40]),
    (-0.035, [-0.10, -0.79, 0.91], [-0.16, -0.10, 0.12], [-0.10, 0.20, 0.08], [-0.22, -0.70, 0.00, 0.03, 0.00], [0.04, -0.92, 0.22, -0.05, 1.15], [0.48, -0.14, 0.08], [-0.20, -0.20, -0.42]),
    (0.0, [-0.10, -0.72, 0.93], [0.00, -0.16, 0.12], [-0.10, 0.26, 0.08], [-0.22, -0.70, 0.00, 0.03, 0.05], [0.00, -0.12, 0.44, -0.05, 0.80], [0.44, -0.20, 0.06], [-0.26, 0.02, -0.40]),
    (0.06, [-0.10, -0.66, 0.95], [0.12, -0.26, 0.10], [-0.06, 0.30, 0.05], [-0.22, -0.70, 0.00, 0.03, 0.20], [-0.02, 0.12, 0.96, 0.00, 0.50], [0.28, -0.38, 0.04], [-0.32, 0.16, -0.34]),
    (0.15, [-0.10, -0.56, 0.98], [0.22, -0.36, 0.06], [0.00, 0.30, 0.02], [-0.22, -0.70, 0.00, 0.03, 0.55], [-0.06, 0.08, 1.45, 0.00, 0.20], [0.06, -0.48, 0.02], [-0.36, 0.24, -0.26]),
    (0.27, [-0.10, -0.44, 0.99], [0.24, -0.32, 0.04], [0.04, 0.26, 0.00], [-0.22, -0.69, 0.05, 0.03, 0.90], [-0.05, 0.22, 1.32, 0.00, 0.05], [0.00, -0.46, -0.08], [-0.36, 0.24, -0.24]),
    (0.45, [-0.10, -0.22, 0.95], [0.12, -0.05, 0.02], [0.04, 0.24, 0.00], [-0.22, -0.62, 0.07, 0.03, 1.00], [0.00, 0.32, 0.45, 0.00, -0.10], [0.14, -0.34, -0.26], [-0.28, 0.10, -0.36]),
    (0.59, [-0.10, 0.00, 0.89], [0.04, 0.12, 0.00], [0.00, 0.26, 0.00], [-0.22, -0.32, 0.15, 0.03, 0.70], [0.02, 0.20, 0.00, 0.00, 0.00], [0.20, -0.18, -0.38], [-0.22, -0.05, -0.42]),
    (0.83, [-0.10, 0.32, 0.94], [0.00, 0.08, 0.00], [0.00, 0.15, 0.00], [-0.22, 0.42, 0.00, 0.05, 0.00], [0.02, 0.20, 0.00, 0.00, 0.35], [0.20, -0.10, -0.42], [-0.20, -0.05, -0.43]),
    (1.10, [-0.10, 0.42, 0.96], [0.00, 0.03, 0.00], [0.00, 0.08, 0.00], [-0.22, 0.44, 0.00, 0.05, 0.00], [0.03, 0.44, 0.00, 0.00, 0.00], [0.16, -0.06, -0.45], [-0.16, -0.06, -0.45])];
/// When his feet leave the way he usually runs for this, and when he lets go of a punt.
pub const FROM: f32 = -0.64; pub const DROP: f32 = -0.27;
/// Where he is over the grass as it starts, and as his foot meets the ball.
pub fn start(punt: bool) -> Vec2 { let h = keys(punt)[0].1; vec2(h[0], h[1]) }
pub fn meets(punt: bool) -> Vec2 { let h = keys(punt)[6].1; vec2(h[0], h[1]) }
fn keys(punt: bool) -> &'static [Key; 14] { if punt { &PUNT } else { &PLACE } }
fn flat(k: &Key) -> [f32; 25] { let mut o = [0.0; 25]; for (o, v) in o.iter_mut().zip(k.1.iter().chain(&k.2).chain(&k.3).chain(&k.4).chain(&k.5).chain(&k.6).chain(&k.7)) { *o = *v; } o }
/// Smoothly through every one of them, and never past one: a foot that is down stays put.
fn at(punt: bool, t: f32) -> [f32; 25] {
    let l = keys(punt); let t = t.clamp(l[0].0, l[13].0); let i = (0..13).rfind(|i| l[*i].0 <= t).unwrap_or(0); let p = |k: usize| flat(&l[k]); let (b, c) = (p(i), p(i + 1)); let (a, e) = (p(i.max(1) - 1), p((i + 2).min(13)));
    let h = l[i + 1].0 - l[i].0; let u = (t - l[i].0) / h; let (h0, h1) = (l[i].0 - l[i.max(1) - 1].0, l[(i + 2).min(13)].0 - l[i + 1].0); let mut o = [0.0; 25];
    for k in 0..25 { let d = (c[k] - b[k]) / h; let s = |x: f32, hx: f32| if hx <= 0.0 || x * d <= 0.0 { 0.0 } else { let w = (2.0 * h + hx, h + 2.0 * hx); (w.0 + w.1) / (w.0 / x + w.1 / d) }; let m0 = s(if h0 > 0.0 { (b[k] - a[k]) / h0 } else { 0.0 }, h0); let m1 = s(if h1 > 0.0 { (e[k] - c[k]) / h1 } else { 0.0 }, h1);
        let (u2, u3) = (u * u, u * u * u); o[k] = b[k] * (2.0 * u3 - 3.0 * u2 + 1.0) + m0 * h * (u3 - 2.0 * u2 + u) + c[k] * (3.0 * u2 - 2.0 * u3) + m1 * h * (u3 - u2); }
    o
}
/// All of him, so long after his foot met the ball. `ball` is the point it is measured from, on the grass.
pub fn pose(rig: &Rig, punt: bool, t: f32, ball: Vec2, see: Vec3, tall: f32) -> Pose {
    let v = at(punt, t); let id = &rig.id; let mut rot = [Quat::IDENTITY; NB]; let turn = |a: &[f32]| Quat::from_rotation_z(PI + a[0]) * Quat::from_rotation_x(a[1]) * Quat::from_rotation_y(a[2]);
    let hips = turn(&v[3..6]); let chest = turn(&v[6..9]); let at = (ball + vec2(v[0], v[1])).extend(v[2] * tall); rot[id.pelvis] = hips; for k in 0..3 { rot[id.spine[k]] = hips.slerp(chest, (k + 1) as f32 / 3.0); }
    let joint = |rot: &[Quat; NB], b: usize| { let mut l = vec![b]; let mut k = b; while rig.bones[k].up != usize::MAX { k = rig.bones[k].up; l.push(k); } let mut p = at; for w in l.windows(2).rev() { p += rot[w[1]] * ((rig.bones[w[0]].at - rig.bones[w[1]].at) * tall); } p };
    let neck = joint(&rot, id.spine[2]) + chest * Vec3::Z * 0.3; let s = chest.inverse() * (see - neck).normalize_or(Vec3::Y); let head = chest * Quat::from_rotation_z(s.x.atan2(-s.y).clamp(-0.9, 0.9)) * Quat::from_rotation_x(-(s.z.clamp(-1.0, 1.0).asin().clamp(-0.85, 0.6)) * 0.9); rot[id.neck] = chest.slerp(head, 0.45) * Quat::from_rotation_x(-0.15); rot[id.head] = head;
    for i in 0..2 { let s = if i == 0 { 1.0 } else { -1.0 };
        let h = Vec3::from_slice(&v[19 + i * 3..22 + i * 3]) * tall; let (a, b) = (rig.bones[id.low[i]].at - rig.bones[id.up[i]].at, rig.bones[id.hand[i]].at - rig.bones[id.low[i]].at); let l = h.length().max(0.01); rot[id.clav[i]] = chest * Quat::from_rotation_y(-s * 0.4 * ramp(h.z / l, -0.15, 0.95)) * Quat::from_rotation_z(-s * 0.3 * ramp(-h.y / l, 0.45, 1.0));
        let sh = joint(&rot, id.up[i]); let (el, end) = reach(sh, a.length() * tall, b.length() * tall, sh + chest * h, chest * vec3(s * 0.55, 0.60, -0.60)); let h0 = a.cross(b); let hinge = (el - sh).cross(end - el); let hinge = if hinge.length() < 1e-4 { chest * h0 } else { hinge }; rot[id.up[i]] = frame(el - sh, hinge) * frame(a, h0).inverse(); rot[id.low[i]] = frame(end - el, hinge) * frame(b, h0).inverse(); rot[id.hand[i]] = rot[id.low[i]];
        // The leg, from the hip to where the foot goes.
        let f = &v[9 + i * 5..14 + i * 5]; let q = Quat::from_rotation_z(PI + f[3]); let hip = joint(&rot, id.thigh[i]); let toe = (rig.bones[id.toes[i]].at - rig.bones[id.foot[i]].at) * tall; let down = f[2] < 0.02; let tip = q * Quat::from_rotation_x(f[4]);
        // The heel comes up round the ball of a foot that is on the grass.
        let mut to = (ball + vec2(f[0], f[1])).extend(f[2] + rig.bones[id.foot[i]].at.z * tall); if down { to += q * toe - tip * toe; } else { to.z = to.z.max(rig.bones[id.toes[i]].at.z * tall - (tip * toe).z); }
        let (a, b) = (rig.bones[id.calf[i]].at - rig.bones[id.thigh[i]].at, rig.bones[id.foot[i]].at - rig.bones[id.calf[i]].at); let (kn, end) = reach(hip, a.length() * tall, b.length() * tall, to, hips * vec3(s * 0.12, -1.0, 0.1)); let side = hips * Vec3::X; let hinge = (kn - hip).cross(end - kn); let hinge = if hinge.length() < 2e-3 { side } else { hinge.normalize() * hinge.dot(side).signum() };
        rot[id.thigh[i]] = frame(kn - hip, hinge) * frame(a, Vec3::X).inverse(); rot[id.calf[i]] = frame(end - kn, hinge) * frame(b, Vec3::X).inverse();
        // The kicking foot is locked out straight as it goes through the ball, whatever the leg is doing.
        let lock = if i == 1 { ramp(t, -0.16, -0.05) * (1.0 - ramp(t, 0.24, 0.42)) } else { 0.0 }; rot[id.foot[i]] = tip.slerp(rot[id.calf[i]] * Quat::from_rotation_x(0.62), lock); rot[id.toes[i]] = if down && f[4] > 0.0 { rot[id.foot[i]] * Quat::from_rotation_x(-f[4] * 0.85) } else { rot[id.foot[i]] }; }
    let curl = 0.55; for &(b, i, k, thumb) in &id.fingers { let s = if i == 0 { 1.0 } else { -1.0 }; rot[b] = rot[rig.bones[b].up] * Quat::from_rotation_y(s * curl * if thumb { 0.35 } else { [0.15, 0.9, 1.0, 0.8][k.min(3)] }); }
    for b in 0..NB { if rig.bones[b].name.starts_with("breast") { rot[b] = chest; } }
    rig.place(at, &rot, tall)
}
impl Game {
    /// Seconds from the kick, for whoever kicks it. Less than nothing before.
    pub fn kick_clock(&self) -> Option<f32> { if self.play.kind == Kind::Pass || !self.special() || !matches!(self.phase, Phase::Live) { return None; } Some(self.boot.map_or(self.t - self.kick_at(), |b| b.t)) }
    /// How long after it starts his foot meets the ball.
    pub fn kick_at(&self) -> f32 { match self.play.kind { Kind::Kick => 1.08, Kind::Punt => 1.42, _ => 1.60 } }
    /// The kicker's whole body, from his last two steps until he is running again.
    pub fn strike(&mut self, rig: &Rig, dt: f32) {
        let Some(t) = self.kick_clock() else { return }; if !(FROM..1.10).contains(&t) || self.guys.len() < 6 || self.guys[5].anim.loose() || !self.guys[5].up() { self.foot = None; return; }
        let punt = self.play.kind == Kind::Punt; let from = match self.foot { Some(f) => f, None if t > 0.0 => return, None => { let f = if punt { self.guys[5].p - start(true) } else { self.tee().truncate() }; self.foot = Some(f); f } };
        if self.boot.is_some_and(|b| b.held) && self.holder() == Some(5) { self.foot = None; return; }
        let w = ramp(t, FROM, FROM + 0.14) * (1.0 - ramp(t, 0.82, 1.08)); let tall = self.guys[5].look.tall(); let ball = self.carry_at_foot(rig, from, t); let p = pose(rig, punt, t, from, ball, tall); let g = &mut self.guys[5]; g.anim.pose = g.anim.pose.mix(&p, w, rig, tall).into();
        let v = at(punt, t); let to = from + vec2(v[0], v[1]); let was = g.p; if t < 0.82 { g.p = g.p.lerp(to, w.max(0.15)); g.v = ((g.p - was) / dt.max(1e-3)).clamp_length_max(6.0); }
    }
    fn carry_at_foot(&self, _: &Rig, from: Vec2, t: f32) -> Vec3 { let low = from.extend(if self.play.kind == Kind::Punt { 0.8 } else { 0.15 }); match self.ball { Ball::Kicked { p, .. } => low.lerp(p, ramp(t, 0.05, 0.45)), _ => low } }
    /// The ball on its way from his hands to his foot.
    pub fn dropped(&mut self, dt: f32) { let Some(t) = self.kick_clock() else { return }; let Some(f) = self.foot else { return }; if self.play.kind != Kind::Punt || self.boot.is_some() || t < DROP { return; }
        let p = match self.ball { Ball::Dead(p) => p, _ => { self.guys[5].hands = Hands::Free; self.let_go() } }; let fall = 0.75 + 0.5 * G * (DROP * DROP - (t - DROP) * (t - DROP)); let k = (dt / (-t).max(dt)).min(1.0); self.ball = Ball::Dead(p.truncate().lerp(f, k).extend(lerp(p.z - G * (t - DROP) * dt, fall, k))); }
    fn let_go(&self) -> Vec3 { let l = &self.guys[5].anim.pose; let at = |i: usize| l.at[self.hands_of()[i]]; at(0).lerp(at(1), 0.6) + Vec3::Z * 0.05 + Vec3::Y * 0.10 }
    fn hands_of(&self) -> [usize; 2] { [15, 38] }
}
#[cfg(test)] mod t { use super::*;
    /// His foot is at the ball when it leaves, the other stays where it was planted, and no part of him jumps.
    #[test] fn a_whole_body_kick() { let rig = Rig::load(); let id = &rig.id; for punt in [false, true] { let l: Vec<Pose> = (0..=208).map(|k| pose(&rig, punt, FROM + k as f32 / 120.0, Vec2::ZERO, vec3(0.0, 0.0, 0.2), 1.0)).collect(); let n = |t: f32| ((t - FROM) * 120.0).round() as usize; let hit = &l[n(0.0)]; let gap = hit.at[id.foot[1]].lerp(hit.at[id.toes[1]], 0.6).distance(vec3(0.0, 0.0, if punt { 0.62 } else { 0.13 }));
            let slid = (n(-0.08)..n(0.14)).map(|k| l[k].at[id.toes[0]].distance(hit.at[id.toes[0]])).fold(0.0, f32::max); let low = l.iter().flat_map(|p| (0..2).map(|i| p.at[id.toes[i]].z.min(p.at[id.foot[i]].z))).fold(9.0, f32::min); let speed = |b: usize, a: f32, z: f32| (n(a) + 1..n(z)).map(|k| l[k].at[b].distance(l[k - 1].at[b]) * 120.0).fold(0.0, f32::max); let foot = speed(id.foot[1], -0.1, 0.1); let head = speed(id.head, FROM, 1.09); let mut knee = 0.0f32; for p in &l { for i in 0..2 { knee = knee.max((p.at[id.calf[i]] - p.at[id.thigh[i]]).angle_between(p.at[id.foot[i]] - p.at[id.calf[i]]).to_degrees()); } }
            println!("punt {punt}: foot {gap:.2} m from the ball at {foot:.0} m/s, planted foot slides {slid:.3}, lowest {low:.3}, head {head:.1} m/s, knee {knee:.0}"); assert!(gap < 0.16 && slid < 0.03 && low > 0.0 && (9.0..30.0).contains(&foot) && head < 6.5 && knee < 140.0); } }
}
