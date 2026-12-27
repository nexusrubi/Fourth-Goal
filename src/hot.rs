//! Changing a man's route at the line: tap him, then tap what he should run instead.
use crate::{app::App, body::Hands, book::Kind, game::Match, play::*, stadium::{HW, YD}, ui::*};
use egui::{pos2, vec2, Align2, Color32, Pos2, Rect, Shape, Stroke, Ui};
use glam::{vec2 as v2, Vec2, Vec3};
const W: Color32 = Color32::WHITE;
/// Each in yards from where he stands: to his own sideline, and up the field.
pub const HOT: [(&str, &[(f32, f32)]); 8] = [("GO", &[(0.6, 9.0), (0.4, 40.0)]), ("SLANT", &[(0.0, 2.6), (-11.0, 9.5)]), ("OUT", &[(0.0, 9.5), (9.0, 10.2)]), ("IN", &[(0.0, 11.0), (-15.0, 11.8)]), ("CURL", &[(0.0, 11.0), (-1.2, 8.4)]), ("POST", &[(0.0, 12.0), (-11.0, 34.0)]), ("CORNER", &[(0.0, 12.0), (11.0, 27.0)]), ("FLAT", &[(3.0, 1.4), (9.0, 3.2)])];
/// How long after a hurdle starts he leaves the grass, and how fast he goes up.
pub const OFF: f32 = 0.09; pub const UP: f32 = 3.65;
thread_local! { pub static WHO: std::cell::Cell<Option<usize>> = const { std::cell::Cell::new(None) }; }
impl Game {
    pub fn can_hot(&self, i: usize) -> bool { self.phase == Phase::Set && self.on_offense() && !self.special() && self.play.kind == Kind::Pass && (6..11).contains(&i) && self.guys.len() > i && self.solo.as_ref().is_none_or(|s| s.pos == "QB") }
    pub fn hot(&mut self, i: usize, k: usize) {
        if !self.can_hot(i) || k >= HOT.len() { return; } let g = &mut self.guys[i]; let p = g.p; let s = if p.x < 0.0 { -1.0 } else { 1.0 }; let m = HW - 1.3; g.job = Job::Route; g.leg = 0; g.hands = Hands::Ready;
        g.route = HOT[k].1.iter().map(|q| v2((p.x + q.0 * s * YD).clamp(-m, m), (p.y + q.1 * YD).min(58.5 * YD))).collect();
    }
    /// He is going up. Each man in front of him reads it or he doesn't: one who sees it stays tall and hits him up there, one who expected a runner is already down at his legs.
    pub fn leap_over(&mut self, i: usize) {
        let (me, v, off) = { let g = &mut self.guys[i]; let f = g.v.normalize_or(crate::body::way_of(g.yaw)); g.v = f * g.v.length().max(4.2); (g.p, g.v, g.off) }; self.ev.push(Ev::Hurdle); let f = v.normalize_or(Vec2::Y); let peak = OFF + UP / 9.81;
        for k in 0..self.guys.len() { let g = &self.guys[k]; let d = g.p - me; let l = d.length(); if g.off == off || !g.up() || g.foe.is_some() || g.dive.is_some() || g.jump.is_some() || g.beat > 0.0 || self.user(k) || d.dot(f) < 0.60 * l || !(1.2..8.0).contains(&l) { continue; }
            let close = l / (v - g.v).dot(d / l).max(1.0); if close > 1.0 { continue; } /* The longer he has to see it, the better he reads it. */ let reads = 0.22 + (g.skill.tackle - 0.55) * 0.9 + (close - 0.45) * 0.7 - (self.guys[i].skill.elude - 0.72) * 0.5;
            if self.dice() < reads.clamp(0.12, 0.85) { let to = me + v * (peak + 0.10) - self.guys[k].p; let g = &mut self.guys[k]; let s = g.v.length().clamp(4.0, 7.5); g.v = to.normalize_or(-f) * s; g.trick = Some((Act::Hit, 0.0)); } else { self.guys[k].duck = 0.70; } }
    }
}
impl Guy {
    /// How high the top of his shoulders is.
    pub fn crown(&self, rig: &crate::body::Rig) -> f32 { match &self.anim.doll { Some(d) => d.p[0].z.max(d.p[3].z) + 0.12, None => self.anim.pose.at[rig.id.neck].z.max(self.anim.pose.at[0].z) } }
}
impl App {
    /// The choices, once a man is picked out. `taps` are where the glass was touched this frame, and `at` puts a place on the field on the glass.
    pub fn hots(&mut self, ui: &mut Ui, r: Rect, m: &mut Match, taps: &[Pos2], at: impl Fn(Vec3) -> Option<Pos2>, u: f32, using: bool) {
        let open = m.called && !m.paused && !m.board && (6..11).any(|i| m.g.can_hot(i)); if !open { WHO.set(None); return; } let p = ui.painter().clone(); let mut who = WHO.get(); let mut pick = None; let key = |k: egui::Key| ui.input(|i| i.key_pressed(k)); let pad = self.pad;
        let spots: Vec<(usize, Pos2, Pos2)> = (6..11).filter_map(|i| { let g = &m.g.guys[i]; Some((i, at(g.p.extend(2.42 * g.look.tall()))?, at(g.p.extend(0.0))?)) }).collect(); let bar = r.bottom() - 262.0 * u; let shut = who.is_none();
        // Over each man a little tag, so it shows that he can be tapped.
        for (i, top, foot) in &spots { if !r.contains(*top) { continue; } let on = who == Some(*i); let bob = MOOD.with_borrow(|m| (m.clock * 4.0 + *i as f32).sin()) * 2.0 * u; let c = *top + vec2(0.0, -8.0 * u + bob); let z = if on { 11.0 } else { 7.5 } * u; p.add(Shape::convex_polygon(vec![c + vec2(-z, -z), c + vec2(z, -z), c + vec2(0.0, z * 0.7)], if on { GOLD } else { fade(W, 0.85) }, Stroke::new(1.5 * u, fade(NAVY, 0.7))));
            for t in taps { let d = *foot - *top; let k = ((*t - *top).dot(d) / d.length_sq().max(1.0)).clamp(0.0, 1.0); if t.distance(*top + d * k) < 46.0 * u && (shut || t.y < bar - 8.0 * u) && !(t.x > r.right() - 290.0 * u && t.y > r.bottom() - 260.0 * u) { who = if on { None } else { Some(*i) }; hear("ui-tap", 0.7); } } }
        for (n, k) in [egui::Key::Num1, egui::Key::Num2, egui::Key::Num3, egui::Key::Num4, egui::Key::Num5].into_iter().enumerate() { if key(k) { if who.is_some() && WHO.get() == who { pick = Some(n); } else { who = Some(6 + n); hear("ui-tap", 0.7); } } }
        if using { use crate::pad::B; let l = pad.hit(B::Left); if l || pad.hit(B::Right) { let mut s = spots.clone(); s.sort_by(|a, b| a.1.x.total_cmp(&b.1.x)); if !s.is_empty() { let k = s.iter().position(|x| Some(x.0) == who).map_or(if l { s.len() - 1 } else { 0 }, |k| (k + if l { s.len() - 1 } else { 1 }) % s.len()); who = Some(s[k].0); hear("ui-move", 0.8); } } if let Some(w) = who { let up = pad.hit(B::Up); if up || pad.hit(B::Down) { let id = egui::Id::new(("hot at", w)); let k = ui.data(|d| d.get_temp::<usize>(id)); let k = k.map_or(0, |k| (k + if up { 1 } else { HOT.len() - 1 }) % HOT.len()); ui.data_mut(|d| d.insert_temp(id, k)); m.act(Act::Hot(w, k)); if m.guest() { m.g.hot(w, k); } hear("ui-flick", 0.8); } } }
        let grow = ui.ctx().animate_bool_with_time(egui::Id::new("hot bar"), who.is_some(), 0.16);
        if let Some(w) = who { let n = HOT.len() as f32; let gap = 6.0 * u; let wide = (r.width() - 330.0 * u).min(860.0 * u); let one = (wide - gap * (n - 1.0)) / n; let x0 = (r.center().x - wide * 0.5).min(r.right() - 300.0 * u - wide).max(r.left() + 14.0 * u); let y = bar + (1.0 - grow) * 40.0 * u; let s = if m.g.guys[w].p.x < 0.0 { -1.0 } else { 1.0 } * if m.g.dir() < 0.0 { 1.0 } else { 1.0 };
            let name = format!("{}  {}   RUN THIS INSTEAD", m.g.guys[w].who.pos, m.g.guys[w].who.last.to_uppercase()); let g = p.layout_no_wrap(name, black(19.0 * u), W); let tag = Rect::from_min_size(pos2(x0, y - 34.0 * u), g.size() + vec2(30.0, 8.0) * u); plate(&p, tag, fade(hue(), grow)); p.galley(tag.center() - g.size() * 0.5, g, W);
            for (k, (name, l)) in HOT.iter().enumerate() { let q = Rect::from_min_size(pos2(x0 + k as f32 * (one + gap), y), vec2(one, 96.0 * u)); let (hot, hit) = press(ui, q, ("hot", k)); plate(&p, q, mix(fade(NAVY, 0.90 * grow), fade(hue(), grow), hot)); let foot = pos2(q.center().x - s * l.last().unwrap().0.clamp(-9.0, 9.0) * 1.1 * u, q.bottom() - 34.0 * u); let at = |a: &(f32, f32)| foot + vec2(a.0 * s * 2.0, -(a.1.min(26.0) * 1.75).max(a.1.min(4.0) * 3.0)) * u; let mut v = vec![foot]; v.extend(l.iter().map(at)); let (a, b) = (v[v.len() - 2], v[v.len() - 1]); let d = (b - a).normalized(); let nn = vec2(-d.y, d.x); p.circle_filled(foot, 3.6 * u, fade(W, grow)); p.add(Shape::line(v, Stroke::new(2.6 * u, fade(mix(mix(crate::ui::lit(), W, 0.6), W, hot), grow)))); p.add(Shape::convex_polygon(vec![b + d * 8.0 * u, b + nn * 5.0 * u, b - nn * 5.0 * u], fade(mix(mix(crate::ui::lit(), W, 0.6), W, hot), grow), Stroke::NONE)); text(&p, pos2(q.center().x, q.bottom() - 13.0 * u), Align2::CENTER_CENTER, name, black(18.0 * u), fade(W, grow)); if hit { pick = Some(k); } }
            if let Some(k) = pick { m.act(Act::Hot(w, k)); if m.guest() { m.g.hot(w, k); } who = None; hear("ui-tap", 0.7); } }
        WHO.set(who);
    }
}

#[cfg(test)] mod t { use super::*; use crate::body::Rig;
    /// Every route can be put on every receiver, and he runs it instead of the one in the play.
    #[test] fn routes_change_at_the_line() { let rig = Rig::load(); for k in 0..HOT.len() { let mut g = Game::new([10, 11], 0, 900.0, 40 + k as u64, &rig); g.auto = true; g.must = None; g.at = 30.0; g.has = g.mine; g.play = &crate::book::PLAYS[1]; g.line_up(&rig); assert!(g.can_hot(6) && !g.can_hot(3) && !g.can_hot(12)); let from = g.guys[6].p; g.act(Act::Hot(6, k)); let end = *g.guys[6].route.last().unwrap(); g.snap(); let mut best = 99.0f32; while g.t < 6.0 && matches!(g.ball, Ball::Held(5)) && g.phase == Phase::Live { g.guys[5].throw = None; g.tick(&rig, 1.0 / 60.0); best = best.min(g.guys[6].p.distance(end)); } assert!(best < (from.distance(end) * 0.5).clamp(2.0, 20.0), "{} {from} {best} {end}", HOT[k].0); assert!(!g.can_hot(6)); } }
    /// Timed well against a man who goes low he gets over and comes down running. Too soon, too late, or against one who stays tall, he is hit up there or comes down badly.
    #[test] fn hurdles_are_real() { let rig = Rig::load(); let mut t = [[0; 4]; 2]; for tall in [false, true] { for far in [2.0f32, 3.2, 4.0, 4.6, 5.2, 7.0] { let mut n = [0; 4]; for s in 0..10u64 { let mut g = Game::new([10, 11], 0, 900.0, 70 + s, &rig); g.stage_drill(&rig, crate::body::Tackle::Wrap); g.drill = None; g.auto = true; g.ran = true; g.guys[16].p = v2(0.15, far + 3.0); g.guys[16].skill.tackle = if tall { 2.0 } else { -1.0 }; let (mut went, mut air) = (false, false); let mut hi = 0.0f32;
        for _ in 0..200 { let d = g.guys[16].p.distance(g.guys[10].p); if !went && d < far && g.guys[16].up() { g.trick_for(10, Act::Hurdle); went = true; if tall { g.guys[16].duck = 0.0; } else { g.guys[16].duck = 0.7; g.guys[16].trick = None; } } g.tick(&rig, 1.0 / 60.0); if let Some(d) = &g.guys[10].anim.doll { hi = hi.max(d.p[14].z.min(d.p[15].z)); air |= d.body.clipped; } if g.phase != Phase::Live || g.guys[10].p.y > g.guys[16].p.y + 2.5 { break; } }
        let ok = g.phase == Phase::Live && g.down_by.is_none() && g.guys[10].p.y > g.guys[16].p.y; n[0] += ok as i32; n[1] += air as i32; n[2] += (hi * 100.0) as i32; if ok { n[3] += 1; } } println!("{} jumps at {far}: over {} hit in the air {} feet {} cm", if tall { "tall" } else { "low " }, n[0], n[1], n[2] / 10); for k in 0..4 { t[tall as usize][k] += n[k]; } } } println!("{t:?}"); assert!(t[0][0] > t[1][0] + 10 && t[1][1] > 12); }
}
