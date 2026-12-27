//! What a team does after a touchdown: he drops the ball, his teammates run over, and they all do the same dance to the same song.
use crate::{body::*, emote::{step, team}, live::GOAL, play::*, stadium::HW};
use glam::{Quat, Vec2, Vec3};
/// How many of them, him included, and where they stand from him: he is in front in the middle.
const SPOTS: [(f32, f32); 5] = [(0.0, 0.0), (-1.25, 0.75), (1.25, 0.75), (-2.45, 1.45), (2.45, 1.45)];
/// Which of the three dancers each of them does it like.
const LIKE: [usize; 5] = [1, 0, 2, 2, 0];
#[derive(Clone)]
pub struct Jig { /** Who, and where he stands. */ pub men: Vec<(usize, Vec2)>, pub mid: Vec2, /** Which way they face. */ pub yaw: f32, /** Seconds since they set off. */ pub t: f32, /** Seconds into the song. Less than nothing until everyone is there. */ pub on: f32, /** How much of each is dancing. */ k: [f32; 5], ball: Option<(Vec3, Quat)>, /** Seen enough. */ pub over: bool }
impl Jig { pub fn long() -> f32 { team(0).long() } pub fn dances(&self) -> bool { self.on >= 0.0 && !self.over } pub fn done(&self) -> bool { self.over || self.on > Self::long() + 0.2 }
    /// Where to see them all from.
    pub fn view(&self) -> (Vec3, Vec3, f32) { let f = way_of(self.yaw); let k = ramp(self.on, 0.0, 9.0) - ramp(self.on, 9.0, Self::long()); let side = f.perp() * (0.7 * (self.on.max(0.0) * 0.36).sin()); let e = self.mid + f * (5.3 - 0.5 * k) + side; (e.extend(1.20), (self.mid - f * 0.6).extend(1.10), 40.0) }
}
impl Game {
    /// Sets them off once he is on his feet after a touchdown.
    pub fn may_dance(&mut self) {
        let Phase::Dead(t) = self.phase else { return }; if !self.dances || self.jig.is_some() || t < 0.8 || t > 7.0 || !self.say.starts_with("Touchdown") || self.flag.is_some() || self.review.is_some() || self.rival.is_some() || self.moss { return; }
        let Some(h) = self.holder().filter(|h| self.guys[*h].up() && !self.guys[*h].anim.loose() && self.guys[*h].anim.rise.is_none()) else { return }; let p = self.guys[h].p; let side = if p.y > 0.0 { 1.0 } else { -1.0 };
        let mid = Vec2::new(p.x.clamp(-HW + 4.0, HW - 4.0), side * (p.y * side).clamp(GOAL + 1.6, GOAL + 5.6)); let yaw = if side > 0.0 { 0.0 } else { std::f32::consts::PI }; let f = way_of(yaw);
        let mut l: Vec<usize> = (0..self.guys.len()).filter(|i| *i != h && self.guys[*i].off == self.guys[h].off && self.guys[*i].up() && !self.guys[*i].anim.loose()).collect(); l.sort_by(|a, b| self.guys[*a].p.distance(mid).total_cmp(&self.guys[*b].p.distance(mid))); l.truncate(4); if l.len() < 4 { return; }
        // Whoever is farthest to one side takes the spot on that side.
        let side = f.perp(); let mut spots: Vec<Vec2> = SPOTS[1..].iter().map(|s| mid + side * s.0 - f * s.1).collect(); l.sort_by(|a, b| self.guys[*a].p.dot(side).total_cmp(&self.guys[*b].p.dot(side))); spots.sort_by(|a, b| a.dot(side).total_cmp(&b.dot(side)));
        self.jig = Some(Jig { men: std::iter::once((h, mid)).chain(l.into_iter().zip(spots)).collect(), mid, yaw, t: 0.0, on: -1.0, k: [0.0; 5], ball: None, over: false });
    }
    /// Everyone to his place, and the others out of the way.
    pub fn gather(&mut self, dt: f32) {
        let Some(mut j) = self.jig.take() else { return }; j.t += dt; let mut all = true; let f = way_of(j.yaw);
        for (n, (i, to)) in j.men.iter().enumerate() { let g = &mut self.guys[*i]; let d = *to - g.p; let l = d.length(); let there = l < 0.12; all &= there && ang(g.yaw, j.yaw) < 0.2; g.v = if there { Vec2::ZERO } else { g.v.lerp(d.normalize_or_zero() * (l * 3.2).clamp(0.5, 6.4), (7.0 * dt).min(1.0)) }; if there { g.p += d * (5.0 * dt).min(1.0); } else { g.p += g.v * dt; }
            let want = if l > 0.9 && g.v.length() > 1.0 { yaw_of(g.v) } else { j.yaw }; g.yaw = turn_to(g.yaw, want, 9.0 * dt); g.hands = if n == 0 && self.lain.is_none() { Hands::Carry } else { Hands::Free }; g.bend = 0.0; }
        if std::env::var("SAY").is_ok() && j.on < 0.0 && (j.t * 60.0) as i32 % 30 == 0 { println!("{:.1} {:?}", j.t, j.men.iter().map(|(i, p)| (*i, (self.guys[*i].p.distance(*p) * 100.0) as i32, (ang(self.guys[*i].yaw, j.yaw) * 57.0) as i32)).collect::<Vec<_>>()); }
        if j.on < 0.0 && (all || j.t > 6.0) { j.on = 0.0; self.ev.push(Ev::Dance); }
        for i in 0..self.guys.len() { if j.men.iter().any(|m| m.0 == i) || !self.guys[i].up() { continue; } let g = &mut self.guys[i]; let d = g.p - j.mid; let (x, y) = (d.dot(f.perp()), d.dot(f)); if x.abs() < 5.0 && y > -4.5 && y < 9.0 { let s = if x < 0.0 { -1.0 } else { 1.0 }; g.v = g.v.lerp(f.perp() * s * 2.6 - f * 0.4, (4.0 * dt).min(1.0)); g.p += g.v * dt; g.yaw = turn_to(g.yaw, yaw_of(g.v), 6.0 * dt); } else if g.v.length() < 0.4 { g.yaw = turn_to(g.yaw, yaw_of(-d), 3.0 * dt); } }
        self.jig = Some(j);
    }
    /// The dance itself, over whatever their bodies would do.
    pub fn dance(&mut self, rig: &Rig, dt: f32) {
        let Some(mut j) = self.jig.take() else { return };
        if j.on >= 0.0 {
            // He lets the ball go first: it drops next to him and rolls to a stop.
            let b = j.ball.get_or_insert_with(|| { let b = self.spot(rig); b }).clone(); let f = way_of(j.yaw); let down = (j.men[0].1 - f.perp() * 0.75 + f * 0.35).extend(0.092); let u = (j.on / 0.42).min(1.0); let hop = (b.0.z - down.z) * (1.0 - u * u) + if j.on > 0.42 { let x = ((j.on - 0.42) / 0.34).min(1.0); 0.22 * 4.0 * x * (1.0 - x) } else { 0.0 }; let w = ramp(j.on, 0.0, 0.85); self.lain = Some((b.0.lerp(down, w).with_z(down.z + hop), b.1.slerp(Quat::from_rotation_z(j.yaw + 0.6) * Quat::from_rotation_y(1.571), w)));
        }
        for (n, (i, _)) in j.men.iter().enumerate() { let want = if j.on >= 0.0 && !j.done() { 1.0 } else { 0.0 }; j.k[n] += (want - j.k[n]).clamp(-dt / 0.45, dt / 0.35); if j.k[n] <= 0.0 { continue; } let g = &mut self.guys[*i]; let tall = g.look.tall();
            // No two of them are on it to the hundredth of a second.
            let late = [0.0, 0.03, 0.015, 0.05, 0.04][n]; let p = step(rig, team(LIKE[n]), j.on - late, g.p, j.yaw, tall); g.anim.pose = g.anim.pose.mix(&p, ramp(j.k[n], 0.0, 1.0), rig, tall).into(); }
        self.jig = Some(j);
    }
}
fn ang(a: f32, b: f32) -> f32 { let d = (a - b).rem_euclid(std::f32::consts::TAU); d.min(std::f32::consts::TAU - d) }
#[cfg(test)] mod t { use super::*;
    /// After a touchdown five of them get together, nobody stands in anyone, their feet stay on the grass and nothing jumps.
    #[test] fn the_team_dances() { let rig = Rig::load(); let mut g = Game::new([10, 11], 1, 600.0, 4, &rig); g.stage_party(&rig); let (mut n, mut most, mut close, mut low, mut high) = (0, 0.0f32, 9.0f32, 9.0f32, -9.0f32); let mut was: Option<Vec<Pose>> = None;
        for _ in 0..1500 { g.tick(&rig, 1.0 / 60.0); if let Some(j) = &mut g.jig { if j.on >= 0.0 { j.on += 1.0 / 60.0; n += 1; } if j.done() { break; } let l = j.men.clone(); let on = j.on; if on > 0.5 { let now: Vec<Pose> = l.iter().map(|m| (*g.guys[m.0].anim.pose).clone()).collect(); for (a, p) in now.iter().enumerate() { let f = (0..2).map(|k| p.at[rig.id.foot[k]].z).fold(9.0, f32::min); low = low.min(f); high = high.max(f); for q in &now[..a] { for (x, y) in [(rig.id.pelvis, rig.id.pelvis), (rig.id.hand[0], rig.id.head), (rig.id.hand[1], rig.id.head), (rig.id.head, rig.id.hand[0]), (rig.id.head, rig.id.hand[1])] { close = close.min(p.at[x].distance(q.at[y])); } } } if let Some(w) = &was { for (p, q) in now.iter().zip(w) { for b in 0..NB { let v = p.at[b].distance(q.at[b]) * 60.0; if v > most { most = v; if v > 11.0 { println!("{} at {on:.2}: {v:.1} m/s", rig.bones[b].name); } } } } } was = Some(now); } } }
        println!("danced {:.1} s, fastest {most:.1} m/s, closest {close:.2} m, lower foot {low:.3} to {high:.3}", n as f32 / 60.0); assert!(n as f32 / 60.0 > Jig::long() - 0.5 && most < 14.0 && close > 0.20 && low > 0.02); }
}
