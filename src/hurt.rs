//! Big hits and what comes of them: the ball comes out, someone is shaken up, or he is out cold and everyone comes over.
use crate::{body::*, look::{Dress, Look}, play::*, roster::Player, stadium::HW};
use glam::{vec2, vec3, Quat, Vec2, Vec3};
/// What can be wrong with him, and for about how many plays he sits.
const WHERE: [(&str, u32); 7] = [("ribs", 6), ("shoulder", 14), ("knee", 30), ("ankle", 18), ("hand", 8), ("back", 12), ("hip", 10)];
/// One of the officials.
#[derive(Clone)] pub struct Zebra { pub p: Vec2, v: Vec2, yaw: f32, pub anim: Anim, pub look: Look, pub dress: Dress, to: Vec2 }
#[derive(Clone)] pub struct Hurt { pub who: usize, pub by: usize, /** Out cold, not just hurt. */ pub cold: bool, /** Which of `WHERE`. */ what: usize, /** Seconds since the whistle. */ pub t: f32, /** Everyone is there, for so long. */ pub here: f32, mid: Vec2, men: Vec<(usize, Vec2, bool)>, pub refs: Vec<Zebra>, /** Seen enough. */ pub over: bool, on: bool, /** Which way round him it is seen from. */ side: f32 }
impl Hurt {
    pub fn done(&self) -> bool { self.over || self.t > 15.0 || self.here > if self.cold { 4.2 } else { 1.8 } }
    /// Low and slowly round him, once they are on their way.
    pub fn view(&self) -> Option<(Vec3, Vec3, f32)> { if self.done() || self.t < 1.35 { return None; } let a = 0.5 + (self.t - 1.35) * 0.10; let k = ramp(self.t, 1.5, 6.0); let far = 8.6 - 1.6 * k; let side = self.side; Some(((self.mid + vec2(side * a.sin(), -a.cos()) * far).extend(3.7 - 0.4 * k), self.mid.extend(0.65), 40.0)) }
    /// What it says on the screen: who, and how he is.
    pub fn say(&self, p: &Player, me: bool) -> (String, String) { (format!("{} {} IS DOWN", p.pos, p.last.to_uppercase()), if self.here <= 0.0 { "Officials' timeout".into() } else if me { "He is coming round".into() } else if self.cold { "Knocked out cold. Out for the game".into() } else { format!("Hurt his {}. Out about {} plays", WHERE[self.what].0, WHERE[self.what].1) }) }
}
/// How hard a hitter he is, 0 to 1.
pub fn pop(p: &Player, s: &crate::book::Skill) -> f32 { p.rate("POW").map_or(s.power, |v| v as f32 / 99.0) }
/// How likely the ball comes out, he gets hurt, and he is out cold, from how hard it was.
pub fn odds(force: f32) -> [f32; 3] { [0.03 + 0.37 * ramp(force, 0.70, 1.65), 0.14 * ramp(force, 0.85, 1.65), 0.20 * ramp(force, 0.95, 1.65)] }
impl Game {
    /// How hard it was: how fast they met, how hard a hitter he is and who weighs more. About 1 for a good one.
    pub fn force(&self, i: usize, h: usize, close: f32, how: Tackle) -> f32 { let (g, c) = (&self.guys[i], &self.guys[h]); let p = pop(&g.who, &g.skill); let speed = if how.lifts() { 0.92 } else { (close / 10.0).min(1.3) }; speed * (0.35 + 0.85 * p) * (g.mass() / c.mass()).sqrt().clamp(0.75, 1.30) }
    /// What a hit does to him, past knocking him down. True if the ball comes out.
    pub fn harm(&mut self, i: usize, h: usize, close: f32, how: Tackle) -> bool {
        let f = self.force(i, h, close, how); self.hard_hit = f; let o = odds(f); let k = if self.user(i) { 1.0 } else { 0.7 }; let (a, b, c) = (self.dice(), self.dice(), self.dice());
        if self.rival.is_none() && self.drill.is_none() && self.hurt.is_none() { let cold = self.lights.unwrap_or(a < o[2] * k * if how.lifts() { 0.6 } else { 1.0 }); if cold || b < o[1] * k { self.drops(i, h, cold); } }
        how == Tackle::Stick && c < o[0] * if self.user(i) { 1.0 } else { 0.6 }
    }
    fn drops(&mut self, i: usize, h: usize, cold: bool) {
        let what = (self.dice() * WHERE.len() as f32) as usize % WHERE.len(); self.hurt = Some(Box::new(Hurt { who: h, by: i, cold, what, t: 0.0, here: 0.0, mid: self.guys[h].p, men: vec![], refs: vec![], over: false, on: false, side: if self.guys[h].p.x > 0.0 { -1.0 } else { 1.0 } }));
        // Out before he lands: nothing in him holds on to anything any more.
        if cold && self.slams.is_none() { if let Some(d) = &mut self.guys[h].anim.doll { d.body.out(); } }
    }
    /// The one who threw himself into it: knocked off his balance for a step or two, and right back on his feet.
    pub fn steady_up(&mut self, dt: f32) {
        // For a picture he goes and gets him by himself.
        if let (Some(true), Phase::Live, Ball::Held(10), None) = (self.lights, self.phase, self.ball, self.down_by) { let to = self.guys[10].p - self.guys[16].p; self.stick = to.normalize_or_zero(); { let g = &mut self.guys[10]; if g.up() && g.foe.is_none() { g.trick = None; g.skill.elude = 0.1; g.v = g.v.lerp(-to.normalize_or_zero() * 6.8, (6.0 * dt).min(1.0)); } } let g = &mut self.guys[16]; if g.up() && g.foe.is_none() { g.v = g.v.lerp(to.normalize_or_zero() * 7.6, (5.0 * dt).min(1.0)); if to.length() < 3.2 && g.trick.is_none() { self.act(Act::Hit); } } }
        // Whatever else runs into him, he stays out.
        if let Some(u) = self.hurt.as_ref().filter(|u| u.cold && self.slams.is_none()) { let g = &mut self.guys[u.who]; if let Some(d) = &mut g.anim.doll { if !d.body.limp() { d.up = None; d.body.out(); } } }
        let Some((i, t)) = &mut self.stagger else { return }; *t += dt; let (i, t) = (*i, *t); let done = if self.hurt.as_ref().is_some_and(|h| h.t > 0.8) { 1.0 } else { 0.0 }; let g = &mut self.guys[i]; let tall = g.look.tall();
        // Stumbling: his weight carries him sideways past the man, slower with every step.
        if t >= 2.0 { let u = t - 2.0; if u > 1.0 || g.anim.loose() { g.bend = 0.0; g.crouch = 0.0; self.stagger = None; return; } let low = 1.0 - ramp(u, 0.35, 0.80); g.bend = 0.50 * low; g.crouch = 0.13 * low; g.v = self.stumble * (1.0 - ramp(u, 0.30, 0.95)); g.p += g.v * dt * done; g.hands = Hands::Free; if u < 0.45 { g.reel = 1.0; } return; }
        let Some(d) = &mut g.anim.doll else { self.stagger = None; return };
        // Two or three quick steps off to the side of him, bent over with his arms out, and up again.
        let fine = d.p[0].z > 0.50 * tall && d.p[3].z > d.p[0].z + 0.06; if d.body.save.is_none() && (d.body.met(0.05) || t > 0.30) { if !fine { self.stagger = None; return; } d.body.catches(); self.stagger = Some((i, 1.0)); }
        else if t > 1.0 && (t > 1.24 || d.p[3].z - d.p[0].z < 0.26 * tall) { let v = d.v[0].truncate(); let on = way_of(g.yaw); g.anim.land(); let side = if v.dot(on.perp()) + (t * 977.0).sin() * 0.3 > 0.0 { 1.0 } else { -1.0 }; self.stumble = on * 1.1 + on.perp() * side * 3.5; g.v = v * 0.4 + self.stumble; g.reel = 1.0; g.dive = None; g.trick = None; g.hands = Hands::Free; self.stagger = Some((i, 2.0)); }
    }
    /// They come over: his team right round him, the officials to his side, and the others stand back.
    pub fn tend(&mut self, rig: &Rig, dt: f32) {
        let Some(mut u) = self.hurt.take() else { return }; if !matches!(self.phase, Phase::Dead(_)) || u.done() { self.hurt = Some(u); return; } u.t += dt;
        // Still sliding: their places go along with him.
        if let Some(d) = &self.guys[u.who].anim.doll { let by = ((d.p[0] + d.p[2]) * 0.5).truncate() - u.mid; let by = by * (1.0 - (-dt * 6.0).exp()); u.mid += by; for m in &mut u.men { m.1 += by; } for z in &mut u.refs { z.to += by; } }
        if !u.on && u.t > 1.1 { u.on = true; self.ev.push(Ev::Whistle);
            let out = if u.mid.x.abs() > HW - 5.0 { -u.mid.x.signum() } else { 0.0 }; let mine = self.guys[u.who].off; let ring = |n: usize, of: usize, r: f32| { let a = (n as f32 + 0.5) / of as f32 * 3.9 - 0.38; vec2(a.cos(), a.sin()) * r };
            let mut spots: Vec<(Vec2, bool)> = (0..10).map(|n| (u.mid + ring(n, 10, if n % 2 == 0 { 2.05 } else { 2.9 }), n % 4 == 0)).collect(); if !u.cold { spots.truncate(4); }
            // Nearest man to each place, so nobody runs through anybody.
            let mut free: Vec<usize> = (0..self.guys.len()).filter(|i| *i != u.who && self.guys[*i].off == mine).collect(); for (s, kneel) in spots { if let Some(k) = (0..free.len()).min_by(|a, b| self.guys[free[*a]].p.distance(s).total_cmp(&self.guys[free[*b]].p.distance(s))) { u.men.push((free.swap_remove(k), s, kneel)); } }
            let mut back: Vec<usize> = (0..self.guys.len()).filter(|i| self.guys[*i].off != mine).collect(); back.sort_by(|a, b| self.guys[*a].p.x.total_cmp(&self.guys[*b].p.x)); let n = back.len(); for (k, i) in back.into_iter().enumerate() { u.men.push((i, u.mid + vec2((k as f32 - (n as f32 - 1.0) * 0.5) * 1.35, 7.2 + (k % 2) as f32 * 0.9), k % 3 == 1)); }
            for m in &mut u.men { m.1.x = (m.1.x + out * 0.4).clamp(-HW - 4.0, HW + 4.0); }
            // One at his head, one kneeling on the far side of him, and one waving for help.
            let lies = self.guys[u.who].anim.doll.as_ref().map_or(Vec2::X, |d| (d.p[6] - d.p[0]).truncate().normalize_or(Vec2::X)); let far = if lies.perp().y > 0.0 { lies.perp() } else { -lies.perp() };
            for k in 0..if u.cold { 3 } else { 2 } { let look = Look { first: "Zebra".into(), last: format!("Ref{k}"), num: 0, skin: [2, 5, 3][k], tone: String::new(), weight: [205, 190, 215][k], height: [72, 71, 74][k], body: 1, sleeves: 0, bands: 0, hair: [24, 12, 1][k], no_helmet: true, no_towel: true, bare: true, black: false, ..Default::default() }; let from = u.mid + [vec2(-15.0, 5.0), vec2(13.0, -9.0), vec2(-9.0, -14.0)][k]; let to = u.mid + [if lies.y > 0.0 { lies } else { -lies } * 1.25, far * 0.85 - lies * 0.15, vec2(-lies.x.signum() * 2.1, -0.9)][k];
                u.refs.push(Zebra { p: vec2(from.x.clamp(-HW - 3.0, HW + 3.0), from.y), v: Vec2::ZERO, yaw: yaw_of(to - from), anim: Anim::with(rig, [0.0; 5]), dress: stripes(&look), look, to }); }
        }
        if !u.on { self.hurt = Some(u); return; }
        let near: Vec<Vec2> = self.guys.iter().map(|g| g.p).chain(u.refs.iter().map(|z| z.p)).collect(); let mut there = true;
        // Runs over, slows down, and stops looking at him. Round the man on the ground, never over him.
        let go = |me: usize, p: &mut Vec2, v: &mut Vec2, yaw: &mut f32, to: Vec2, top: f32| -> bool { let d = to - *p; let l = d.length(); let at = l < 0.22; let mut want = d.normalize_or_zero() * (l * 2.6).clamp(0.0, top); let off = *p - u.mid; if !at && off.length() < 1.7 && off.dot(d) < 0.0 && l > 1.0 { want += off.perp().normalize_or_zero() * off.perp_dot(d).signum() * 2.2 + off.normalize_or_zero() * 1.5; }
            for (k, q) in near.iter().enumerate() { let e = *p - *q; let far = e.length(); if k != me && far < 0.85 && far > 0.01 && !at { want += e / far * (0.85 - far) * 5.0; } } let at = at && off.length() > 0.8; if off.length() < 0.8 { want += off.normalize_or(Vec2::X) * 2.0; } if at { want = Vec2::ZERO; } *v = v.lerp(want, (6.0 * dt).min(1.0)); if at && v.length() < 0.25 { *v = Vec2::ZERO; } *p += *v * dt; let face = if l > 0.9 && v.length() > 0.8 { *v } else { u.mid - *p }; *yaw = turn_to(*yaw, yaw_of(face), 7.0 * dt); l < 0.6 };
        for (i, to, kneel) in &u.men { let g = &mut self.guys[*i]; if self.stagger.is_some_and(|s| s.0 == *i) || !g.up() || g.anim.loose() || g.anim.rise.is_some() { if u.t < 7.0 { there = false; } continue; } let far = self.has_far(*i, u.mid); let g = &mut self.guys[*i]; let ok = go(*i, &mut g.p, &mut g.v, &mut g.yaw, *to, if far { 7.4 } else { 5.0 }); there &= ok; let down = ok && *kneel; g.hands = if down { Hands::Ready } else { Hands::Free }; g.crouch += (if down { 0.40 } else { 0.0 } - g.crouch) * (5.0 * dt).min(1.0); g.bend += (if down { 0.50 } else if ok { 0.12 } else { 0.0 } - g.bend) * (5.0 * dt).min(1.0); g.reel = 0.0; }
        let n = self.guys.len(); let chest = self.guys[u.who].anim.doll.as_ref().map_or(u.mid.extend(0.2), |d| d.p[2]); let mut refs = std::mem::take(&mut u.refs);
        for (k, z) in refs.iter_mut().enumerate() { let to = z.to; let ok = go(n + k, &mut z.p, &mut z.v, &mut z.yaw, to, 6.6); there &= ok; let down = ok && k < 2; let (tall, heft) = (z.look.tall(), z.look.heft());
            let c = &mut z.anim; let mut d = Drive { pos: z.p, vel: z.v, yaw: z.yaw, tall, heft, look: chest, wide: 0.3, ..Default::default() }; if down { d.crouch = 0.44; d.bend = 0.80; d.hands = if k == 0 { Hands::Reach(chest + vec3(0.0, 0.0, 0.10)) } else { Hands::Ready }; } else if ok { /* The third one waves for help. */ d.hands = Hands::One(1, z.p.extend(1.95 * tall) + (way_of(z.yaw) * 0.25).extend(0.10 * (u.t * 7.0).sin()) + (way_of(z.yaw).perp() * 0.22 * (u.t * 7.0).cos()).extend(0.0)); } c.tick(rig, &d, dt); }
        u.refs = refs; if there || u.t > 9.0 { u.here += dt; } self.hurt = Some(u);
    }
    fn has_far(&self, i: usize, p: Vec2) -> bool { self.guys[i].p.distance(p) > 6.0 }
    /// The next play: whoever was hurt sits, and those who sat long enough come back. His own man is always fit to go on.
    pub fn mend(&mut self) {
        for b in &mut self.bench { for x in &mut b.hurt { x.1 = x.1.saturating_sub(1); } b.hurt.retain(|x| x.1 > 0); }
        if let Some(u) = self.hurt.take() { let g = &self.guys[u.who]; if !g.me { let side = if g.off { self.has } else { 1 - self.has }; if let Some(k) = self.index(side, &g.who.clone()) { self.bench[side].hurt.push((k, if u.cold { 9999 } else { WHERE[u.what].1 })); } } }
        self.stagger = None;
    }
    /// Someone laid out for a picture.
    pub fn stage_cold(&mut self) { self.lights = Some(true); }
}
/// Black and white, black trousers and shoes.
fn stripes(l: &Look) -> Dress {
    let mut d = crate::look::dress(0, 0, l); let (w, k) = ([0.93, 0.93, 0.93], [0.028, 0.028, 0.032]); let mut set = |i: usize, c: [f32; 3], a: f32| d.col[i] = [c[0], c[1], c[2], a];
    set(0, w, 10.0); for i in [1, 2, 4, 5, 6, 7, 8, 9, 14, 19, 20, 30, 31] { set(i, k, 0.0); } set(3, k, 0.0); d.name = [39; 14]; d.num = 0; d
}
#[cfg(test)] mod t { use super::*; use crate::camp;
    /// The harder the hitter, the more comes of it.
    #[test] fn power_matters() { let (a, b, c) = (odds(0.90), odds(1.25), odds(1.55)); println!("{a:?} {b:?} {c:?}"); for k in 0..3 { assert!(a[k] <= b[k] && b[k] < c[k]); } assert!(c[0] < 0.40 && c[2] < 0.35); }
    /// Hit sticks: the hitter staggers and mostly stays up. Laid out, he stays down, and everyone gets to him without standing on him.
    #[test] fn they_come_over() { let rig = Rig::load(); let (mut up, mut n) = (0, 0); for s in 0..10u64 { let drill = s % 2 == 0; let mut g = Game::new([10, 11], 0, 600.0, 11 + s * 53, &rig); g.must = None; g.has = 1; g.at = 40.0; g.play = crate::book::coded(8); g.line_up(&rig); if drill { camp::start(&mut g, 1, true); } else { g.snap(); g.ball = Ball::Held(10); g.ran = true; g.handed = true; g.ctl = 16; g.guys[10].p = vec2(0.0, 0.0); g.guys[16].p = vec2(0.2, 7.0); for i in 0..22 { if i != 10 && i != 16 { g.guys[i].p = vec2(if i < 11 { -14.0 } else { 14.0 }, i as f32 - 9.0); } } }
        g.guys[10].skill.elude = 0.4; g.stage_cold(); let mut f = 0; let mut caught = false; let (mut since, mut low) = (0, 9.0f32); while f < 1500 { let to = g.guys[10].p - g.guys[16].p; g.stick = to.normalize_or_zero(); if to.length() < 3.4 && g.phase == Phase::Live && g.guys[16].trick.is_none() { g.act(Act::Hit); } g.ev.clear(); g.tick(&rig, 1.0 / 60.0); if drill { camp::keep(&mut g, 1, true); } if g.struck.is_some() { since += 1; low = low.min(g.guys[16].anim.pose.at[0].z); if since == 90 { caught = low > 0.55 && g.guys[16].up() && !g.guys[16].anim.loose(); } } f += 1; if g.hurt.as_ref().is_some_and(|h| h.here > 1.0) || matches!(g.phase, Phase::Dead(t) if t > 3.0) && g.hurt.is_none() { break; } }
        let Some(u) = &g.hurt else { println!("{s}: missed him, {}", g.say); continue }; n += 1; up += caught as i32; let hip = g.guys[u.who].anim.pose.at[0]; let close = u.men.iter().map(|m| g.guys[m.0].p.distance(u.mid)).chain(u.refs.iter().map(|z| z.p.distance(u.mid))).fold(9.0f32, f32::min); let late = u.men.iter().filter(|m| g.guys[m.0].up() && g.guys[m.0].p.distance(m.1) > 0.8).count(); println!("{s}: drill {drill}, there after {:.1} s, his hips {:.2}, nearest {close:.2} m, late {late}, hitter caught himself {caught}, hips never under {low:.2}", u.t, hip.z); assert!(hip.z < 0.40 && close > 0.55 && u.refs.len() == 3 && late <= 2, "{s}"); assert!(g.guys[u.who].anim.loose()); }
        println!("{n} laid out, {up} hitters caught themselves"); assert!(n >= 7 && up * 10 >= n * 6); }
    /// Nobody is lost for good by accident: how often it happens in games the computer plays, and the games still go on after it.
    #[test] fn not_every_play() { let l: Vec<_> = (0..4u64).map(|k| { std::thread::spawn(move || { let rig = Rig::load(); let mut n = [0; 6]; for s in 0..10u64 { let mut g = Game::new([(s * 5 + k) as usize % 32, (s * 7 + k * 3 + 1) as usize % 32], 0, 600.0, 900 + s * 31 + k * 977, &rig); g.auto = true; g.must = None; for _ in 0..12 { g.pick_plays(None); g.line_up(&rig); g.snap(); n[0] += 1; let mut fell = false; for _ in 0..1500 { g.ev.clear(); g.tick(&rig, 1.0 / 60.0); for e in &g.ev { match e { Ev::Hit(_) => n[1] += 1, Ev::Fumble => n[4] += 1, _ => {} } } if let Some(h) = &g.hurt { if !fell { fell = true; n[if h.cold { 3 } else { 2 }] += 1; } } if matches!(g.phase, Phase::Dead(t) if t > 1.0) && g.hurt.as_ref().is_none_or(|h| h.done()) || g.phase == Phase::Over { break; } }
        let side = g.hurt.as_ref().map(|u| (if g.guys[u.who].off { g.has } else { 1 - g.has }, g.guys[u.who].who.clone())); if g.phase == Phase::Over { break; } g.advance(); if let Some((side, p)) = side { g.pick_plays(None); g.line_up(&rig); if g.guys.iter().any(|x| (if x.off { g.has } else { 1 - g.has }) == side && x.who.num == p.num && x.who.last == p.last) { n[5] += 1; } } } } n }) }).collect();
        let n = l.into_iter().map(|h| h.join().unwrap()).fold([0; 6], |mut a, b| { for k in 0..6 { a[k] += b[k]; } a }); println!("{} plays: {} hit sticks, {} hurt, {} out cold, {} fumbles, {} back too soon", n[0], n[1], n[2], n[3], n[4], n[5]); assert!(n[2] + n[3] < n[0] / 12 && n[5] == 0); }
    /// The same drill with a weak hitter and a strong one: the strong one gets more balls out and lays more men out.
    #[test] fn strong_men_hurt() { let run = |pow: f32| -> [f32; 5] { let l: Vec<_> = (0..3u64).map(|k| std::thread::spawn(move || { let rig = Rig::load(); let mut n = [0.0f32; 5]; for s in 0..30u64 { let mut g = Game::new([10, 11], 0, 600.0, 77 + s * 131 + k * 7919, &rig); g.must = None; g.has = 1; g.at = 40.0; g.play = crate::book::coded(8); g.line_up(&rig); camp::start(&mut g, 1, true); g.guys[10].skill.elude = 0.4; { let m = &mut g.guys[16]; m.who.rates.clear(); m.skill.power = pow; }
            for _ in 0..400 { let to = g.guys[10].p - g.guys[16].p; g.stick = to.normalize_or_zero(); if to.length() < 3.2 && g.phase == Phase::Live && g.guys[16].trick.is_none() { g.act(Act::Hit); } g.ev.clear(); g.tick(&rig, 1.0 / 60.0); camp::keep(&mut g, 1, true); let mut hit = false; for e in &g.ev { if matches!(e, Ev::Hit(_)) { hit = true; } if matches!(e, Ev::Fumble) { n[1] += 1.0; } } if hit { n[0] += 1.0; n[4] += g.hard_hit; if let Some(h) = &g.hurt { n[if h.cold { 3 } else { 2 }] += 1.0; } } if matches!(g.phase, Phase::Dead(t) if t > 0.3) { break; } } } n })).collect(); l.into_iter().map(|h| h.join().unwrap()).fold([0.0; 5], |mut a, b| { for k in 0..5 { a[k] += b[k]; } a }) };
        let (a, b, c) = (run(0.45), run(0.75), run(0.97)); for (n, r) in [("45", a), ("75", b), ("97", c)] { println!("hit power {n}: {} hits at {:.2}, {} fumbles, {} hurt, {} out cold", r[0], r[4] / r[0].max(1.0), r[1], r[2], r[3]); } let all = |r: [f32; 5]| (r[1] + r[2] + r[3]) / r[0].max(1.0); assert!(all(c) > all(a) * 1.5 && c[3] >= 3.0); }
}
