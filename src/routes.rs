//! How a receiver runs his route: off the line past whoever is on him, up the stem, down into his hips at the break, and out of it hard. And how the man on him gets left behind.
use crate::{body::{ramp, lerp, Hands}, live::GOAL, play::*, stadium::{HW, YD}}; use glam::*;
/// How sharp a turn is, 0 straight on to 1 right back.
fn sharp(a: Vec2, b: Vec2) -> f32 { ((1.0 - a.normalize_or_zero().dot(b.normalize_or_zero())) * 0.5).clamp(0.0, 1.0) }
impl Game {
    /// The man on him, and how far off.
    fn cover_on(&self, i: usize) -> Option<(usize, f32)> { (11..self.guys.len()).filter(|k| matches!(self.guys[*k].job, Job::Man(r) if r == i) && self.guys[*k].up()).map(|k| (k, self.guys[k].p.distance(self.guys[i].p))).min_by(|a, b| a.1.total_cmp(&b.1)) }
    /// One step of it. He sees who is on him and chooses.
    pub fn run_route(&mut self, i: usize, dt: f32) {
        let (me, vel, leg, top) = { let g = &self.guys[i]; (g.p, g.v, g.leg, g.top()) }; let r = self.guys[i].route.clone(); let who = (self.guys[i].who.num as f32 * 0.377 + self.down as f32 * 0.61 + self.at * 0.173).fract(); let man = self.cover_on(i); let skill = self.guys[i].skill.elude * 0.55 + self.guys[i].skill.quick * 0.45;
        { let g = &mut self.guys[i]; g.burst = (g.burst - dt).max(0.0); g.chop = 0.0; }
        if leg >= r.len() { return self.after_route(i, &r, dt); }
        let from = if leg == 0 { me } else { r[leg - 1] }; let d = r[leg] - me; let far = d.length(); let dir = d.normalize_or(Vec2::Y); let last = leg + 1 == r.len();
        // --- off the line ---
        let tight = man.is_some_and(|m| self.guys[m.0].p.y > me.y - 0.5 && m.1 < 6.0); let quick = r[0].distance(self.guys[i].p) < 3.4 * YD && leg == 0;
        if leg == 0 && self.t < 0.62 && tight && !quick && i < 9 && me.y > self.start - 3.0 * YD { let m = &self.guys[man.unwrap().0]; let side = if (m.p.x - me.x).abs() > 0.3 { -(m.p.x - me.x).signum() } else if who > 0.5 { 1.0 } else { -1.0 }; let t = self.t; let kind = (who * 4.0) as i32;
            let v = match kind { // Straight past him. A hard step one way, then the other. Quick feet on the spot, then gone. A stutter.
                0 => vec2(side * 0.18, 1.0) * top,
                1 => if t < 0.22 { vec2(-side * 0.95, 0.45) * 3.6 } else { vec2(side * 0.75, 0.9).normalize() * top },
                2 => if t < 0.30 { self.guys[i].chop = 1.0; vec2(-side * 0.4, 0.5) * 1.6 } else { vec2(side * 0.55, 1.0).normalize() * top },
                _ => if t > 0.20 && t < 0.42 { self.guys[i].chop = 0.6; vec2(0.0, 0.55) * 4.0 } else { vec2(side * 0.12, 1.0) * top } };
            if kind != 0 && t < 0.30 { let g = &mut self.guys[i]; g.crouch = 0.10; g.bend = 0.30; } let q = if t > 0.22 { 1.55 } else { 1.35 }; self.go(i, v, dt * q); return; }
        // --- up to the break ---
        let next = if last { if self.sits(&r) { Some(r[leg] - from) } else { None } } else { Some(r[leg + 1] - r[leg]) }; let cut = next.map_or(0.0, |n| if last { 0.55 } else { sharp(r[leg] - from.lerp(me, if leg == 0 { 1.0 } else { 0.0 }), n) });
        let pace = lerp(1.0, 0.42, ramp(cut, 0.03, 0.75)); let room = 0.55 + 2.5 * cut * (1.15 - 0.35 * skill); let into = 1.0 - ramp(far, 0.35, room.max(0.4)); let speed = top * lerp(1.0, pace, into);
        // He leans on the man over him, and just before he breaks he sells the other way.
        let mut way = dir; if let (Some(n), Some((k, l))) = (next, man) { let side = dir.perp(); let to = n.dot(side).signum(); if !last && cut > 0.06 && l < 7.0 && far < room + 1.7 && far > 0.7 { way = (dir - side * to * 0.42 * ramp(cut, 0.05, 0.4) * ramp(far, 0.6, 1.4)).normalize(); } else if far > room + 2.0 && l < 3.0 { let lean = (self.guys[k].p - me).dot(side).signum(); way = (dir + side * lean * 0.10).normalize(); } }
        if into > 0.05 && cut > 0.08 { let g = &mut self.guys[i]; let k = into * ramp(cut, 0.06, 0.5); g.crouch = 0.17 * k; g.bend = 0.42 * k; g.chop = 0.85 * k; }
        let past = far < 1.6 && leg > 0 && dir.dot((r[leg] - from).normalize_or(dir)) < 0.0;
        if far < 0.42 + 0.35 * (1.0 - cut) || past {
            self.guys[i].leg += 1; if cut > 0.05 { let g = &mut self.guys[i]; g.burst = 0.55; if let Some(n) = next.filter(|_| !last) { /* The foot is down: the rest of his speed goes where he turns. */ let keep = g.v.length() * (1.0 - 0.55 * cut); g.v = g.v.lerp(n.normalize_or_zero() * keep, 0.42 + 0.25 * skill); }
                if let Some((k, l)) = man.filter(|m| m.1 < 8.0) { let read = self.guys[k].skill.cover; let luck = self.dice(); let late = (0.04 + 0.45 * cut.sqrt() * (0.30 + skill - read * 0.85 + (luck - 0.5) * 0.8)).clamp(0.0, 0.26); if l < 8.0 { self.guys[k].late = late; } } } return; }
        let b = self.guys[i].burst; let q = if b > 0.0 { 1.0 + 0.75 * ramp(b, 0.0, 0.3) } else if into > 0.05 && cut > 0.08 { 1.25 } else { 1.0 }; let _ = vel; self.go(i, way * speed, dt * q);
    }
    /// His route is run. He turns to the ball and finds a gap to sit in, or keeps going, and when the play breaks down he goes and gets open.
    fn after_route(&mut self, i: usize, r: &[Vec2], dt: f32) {
        let g = &self.guys[i]; let (me, top) = (g.p, g.top()); let q = self.guys[5].p; let loose = matches!(self.ball, Ball::Held(5)) && (self.ran || self.t > 3.9); let foe = (11..self.guys.len()).filter(|k| self.guys[*k].up()).map(|k| (self.guys[k].p - me, self.guys[k].p.distance(me))).min_by(|a, b| a.1.total_cmp(&b.1));
        if loose && !matches!(self.ball, Ball::Air { .. }) { // Deep men go deeper, short ones come along with the passer to the side he runs to.
            let deep = me.y - self.start; let to = if deep > 16.0 * YD { vec2(me.x * 0.92, me.y + 9.0) } else { vec2(lerp(me.x, q.x + (me.x - q.x).signum() * 7.0, 0.7), me.y.max(self.start + 5.0) - if deep > 9.0 { 1.5 } else { -1.0 }) }; let to = vec2(to.x.clamp(-HW + 1.6, HW - 1.6), to.y.min(GOAL + 8.0 * YD)); let mut v = (to - me).clamp_length_max(1.0) * top * 0.9; if let Some((d, l)) = foe { if l < 3.0 { v -= d.normalize_or_zero() * 2.6; } } self.go(i, v, dt); return; }
        if self.sits(r) { let home = r[r.len() - 1]; let mut to = home + (q - home).normalize_or_zero() * ((self.t - 2.2).clamp(0.0, 1.5) * 0.7); /* A step away from the nearest man, into the gap. */ if let Some((d, l)) = foe { if l < 4.5 { to -= vec2(d.x, d.y * 0.3).normalize_or_zero() * (4.5 - l) * 0.40; } } let g = &mut self.guys[i]; let d = to - me; if d.length() < 1.6 { g.hands = Hands::Ready; g.crouch = 0.07; g.bend = 0.18; } let v = (d * 2.4).clamp_length_max(top * 0.75); self.go(i, v, dt * 1.3); return; }
        let mut v = self.guys[i].v.normalize_or(Vec2::Y); let n = if r.len() >= 2 { (r[r.len() - 1] - r[r.len() - 2]).normalize_or(v) } else { v }; v = v.lerp(n, 0.2).normalize_or(n); if me.x.abs() > HW - 2.0 { v.x = -me.x.signum() * 0.3; } if me.y > GOAL + 7.0 { v = vec2(-me.x.signum(), 0.0) * 0.7; } self.go(i, v * top, dt);
    }
    fn sits(&self, r: &[Vec2]) -> bool { Self::stays(r) }
}
#[cfg(test)] mod t { use super::*; use crate::body::Rig;
    /// Breaks are breaks: he slows into a sharp one and comes out faster, gets where the play says, and the passer still knows where he will be.
    #[test] fn breaks_are_sharp() { let rig = Rig::load(); let (mut slow, mut fast, mut miss, mut gap, mut n) = (vec![], vec![], vec![], vec![], 0); for (s, p) in [0usize, 2, 4, 7, 13, 16, 18].into_iter().enumerate() { for seed in 0..3u64 { let mut g = Game::new([10, 11], 0, 900.0, 900 + seed * 31 + s as u64, &rig); g.auto = true; g.must = None; g.at = 35.0; g.play = &crate::book::PLAYS[p]; g.cover = crate::book::Cover::Man; g.line_up(&rig); g.snap(); let mut seen: Vec<(usize, f32, Vec2)> = vec![]; let mut legs = vec![0; 22]; let mut out: Vec<(usize, f32)> = vec![];
            while g.t < 3.0 && matches!(g.ball, Ball::Dead(_) | Ball::Held(5)) { g.guys[5].throw = None; for i in 6..10 { let t = g.t; if g.guys[i].leg != legs[i] { legs[i] = g.guys[i].leg; if g.guys[i].route.len() > legs[i] { slow.push(g.guys[i].v.length()); out.push((i, t + 0.5)); } } if (t * 60.0) as i32 % 20 == 0 && t > 0.5 { let to = g.ahead(i, 0.8); seen.push((i, t + 0.8, to)); } } g.tick(&rig, 1.0 / 60.0); g.ev.clear(); let t = g.t; seen.retain(|(i, w, to)| if t >= *w { miss.push(g.guys[*i].p.distance(*to)); false } else { true }); out.retain(|(i, w)| if t >= *w { fast.push(g.guys[*i].v.length()); if let Some(m) = g.cover_on(*i) { gap.push(m.1); } false } else { true }); if !matches!(g.phase, Phase::Live) { break; } } n += 1; } }
        let mid = |v: &mut Vec<f32>| { v.sort_by(f32::total_cmp); if v.is_empty() { 0.0 } else { v[v.len() / 2] } }; let (a, b, c, d) = (mid(&mut slow), mid(&mut fast), mid(&mut miss), mid(&mut gap)); println!("{n} plays: {a:.1} m/s at the break, {b:.1} half a second on, {d:.1} m from his man then; the passer is {c:.2} m out over 0.8 s, worst tenth {:.2}", miss[miss.len() * 9 / 10]); assert!(b > a && c < 1.3); }
    #[test] fn show_one() { let rig = Rig::load(); let p: usize = std::env::var("P").ok().and_then(|x| x.parse().ok()).unwrap_or(7); let mut g = Game::new([10, 11], 0, 900.0, 5, &rig); g.auto = true; g.at = 35.0; g.play = &crate::book::PLAYS[p]; g.cover = crate::book::Cover::Man; g.line_up(&rig); println!("{} {:?}", g.play.name, g.play.kind); g.snap(); g.hurry = 9.0; for n in 0..200 { g.tick(&rig, 1.0 / 60.0); g.ev.clear(); if n % 20 == 0 { println!("{:.1} {}", g.t, (6..10).map(|i| { let x = &g.guys[i]; format!("({:.0} {:.0} v{:.1} l{})", x.p.x / YD, (x.p.y - g.start) / YD, x.v.length(), x.leg) }).collect::<Vec<_>>().join(" ")); } } }
}
