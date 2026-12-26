//! The kicking game: kickoffs, punts, field goals and extra points, and running them back.
use crate::{body::*, book::*, live::GOAL, play::*, stadium::{HW, YD}};
use glam::{vec2, vec3, Vec2, Vec3};
use crate::{app::App, game::Match, ui::*};
use egui::{pos2, Align2, Color32, Pos2, Rect, Shape, Stroke};
/// A kick that has to come next, whatever anyone would rather do.
#[derive(Clone, Copy, PartialEq, Debug, serde::Serialize, serde::Deserialize)]
pub enum Must { Kickoff, Point, Punt, Field }
/// A kick that is away.
#[derive(Clone, Copy, PartialEq, Debug, Default, serde::Serialize, serde::Deserialize)]
pub struct Boot { /** He waved: he may not run, and nobody may touch him. */ pub fair: bool, /** The returning side has had it. */ pub held: bool, /** It has hit the grass. */ pub down: bool, /** One of the returning side got a hand on it. */ pub touched: bool, /** Where he took it. */ pub from: f32, pub t: f32 }
/// The two taps: which way, then how hard.
#[derive(Clone, Copy, PartialEq, Debug, Default, serde::Serialize, serde::Deserialize)]
pub struct Meter { pub t: f32, pub aim: Option<f32>, pub power: Option<f32> }
pub static KICKOFF: Play = Play { name: "Kickoff", kind: Kind::Kickoff, gun: true, set: PUNT.set, go: [&[], &[], &[], &[], &[]] };
pub static POINT: Play = Play { name: "Extra Point", kind: Kind::Kick, gun: true, set: KICK.set, go: [&[], &[], &[], &[], &[]] };
const G: f32 = 9.81; const LIFT: f32 = 0.72;
impl Game {
    pub fn special(&self) -> bool { matches!(self.play.kind, Kind::Kick | Kind::Punt | Kind::Kickoff) }
    /// The user is the one kicking.
    pub fn my_kick(&self) -> bool { self.special() && self.on_offense() && !self.auto }
    /// The user's side is the one getting it.
    pub fn my_return(&self) -> bool { matches!(self.play.kind, Kind::Punt | Kind::Kickoff) && !self.on_offense() && !self.auto }
    /// The opening kickoff. Whoever was to have the ball first gets it.
    pub fn open(&mut self) { self.has = 1 - self.opened; self.at = 35.0; self.must = Some(Must::Kickoff); }
    fn rate(&self, n: &str) -> f32 { self.guys[5].who.rate(n).unwrap_or(75) as f32 / 99.0 }
    /// How far to the side the arrow swings, in radians.
    pub fn swing(&self) -> f32 { match self.play.kind { Kind::Kick => 0.17, Kind::Punt => 0.34, _ if self.onside => 0.62, _ => 0.30 } }
    pub fn aim_now(&self) -> f32 { let Some(m) = self.meter else { return 0.0 }; m.aim.unwrap_or_else(|| (m.t * (3.3 - 1.3 * self.rate("KAC"))).sin() * self.swing()) }
    pub fn power_now(&self) -> f32 { let Some(m) = self.meter else { return 0.0 }; if m.aim.is_none() { return 0.0; } m.power.unwrap_or_else(|| { let k = (m.t * (1.05 - 0.30 * self.rate("KAC"))).rem_euclid(2.0); if k > 1.0 { 2.0 - k } else { k } }) }
    /// Between these the kick does what it should.
    pub fn sweet(&self) -> (f32, f32) {
        match self.play.kind {
            Kind::Kick => { let d = GOAL + 10.0 * YD - (self.los() - 7.0 * YD); let high = d * LIFT.tan() - 3.05 - 0.5; if high <= 0.0 { return (0.95, 1.0); } let v = (G * d * d / (2.0 * high * LIFT.cos().powi(2))).sqrt(); (((v / self.leg() - 0.55) / 0.45).clamp(0.05, 0.97), 0.95) }
            Kind::Punt => { let top = 91.0 - self.at; (0.55f32.min(((top - 42.0) / 26.0).max(0.0)), ((top - 28.0) / 26.0).clamp(0.12, 1.0)) }
            _ if self.onside => (0.30, 0.62),
            _ => { let to = |yard: f32| ((yard - self.at - 30.0) / 45.0).clamp(0.0, 1.0); (to(81.5), to(98.5)) }
        }
    }
    /// How fast the ball can come off his foot.
    fn leg(&self) -> f32 { 22.4 + 2.9 * self.rate("KPW") }
    /// One tap of the meter. The second starts the play.
    pub fn press(&mut self) { let l = (self.aim_now(), self.power_now()); self.press_at(l); }
    /// The same, where the needles were on his own screen.
    pub fn press_at(&mut self, (a, p): (f32, f32)) { if self.t < 0.45 || !a.is_finite() || !p.is_finite() { return; } let (a, p) = (a.clamp(-self.swing(), self.swing()), p.clamp(0.0, 1.0)); let Some(m) = &mut self.meter else { return }; if m.aim.is_none() { m.aim = Some(a); m.t = 0.0; } else if m.power.is_none() && m.t > 0.12 { m.power = Some(p); self.snap(); } }
    /// Everyone where he belongs for a kickoff or a punt.
    pub fn places(&mut self) {
        let y0 = self.los(); self.boot = None; self.meter = (self.special() && (self.on_offense() || self.rival.is_some())).then(Meter::default);
        let mut put = |i: usize, x: f32, y: f32, j: Job| { let g = &mut self.guys[i]; g.p = vec2(x * YD, y0 + y * YD); g.job = j; };
        match self.play.kind {
            Kind::Kickoff if self.onside => { // Five on each side of the ball, and the other side's best hands ten yards off.
                put(5, -1.6, -6.0, Job::Kicker); for (k, i) in [0, 1, 6, 8, 2, 3, 9, 7, 10, 4].into_iter().enumerate() { let x = if k < 5 { -14.0 + k as f32 * 2.7 } else { 3.2 + (k - 5) as f32 * 2.7 }; put(i, x, -1.1, Job::Lead); }
                for k in 0..9 { put(11 + k, -15.0 + k as f32 * 3.75, if k % 2 == 0 { 10.8 } else { 13.6 }, Job::Lead); } put(20, 5.0, 24.0, Job::Lead); put(21, -4.0, 40.0, Job::Lead); }
            Kind::Kickoff => { // Ten of them wait at the other end of the field, and nobody but the kicker moves until it comes down.
                put(5, -1.6, -8.0, Job::Kicker); for (k, i) in [0, 1, 2, 3, 4, 6, 7, 8, 9, 10].into_iter().enumerate() { put(i, -22.5 + k as f32 * 5.0, 25.0, Job::Lead); }
                for k in 0..9 { put(11 + k, -20.0 + k as f32 * 5.0, if k % 2 == 0 { 30.2 } else { 34.0 }, Job::Lead); } let deep = 98.0 - self.at; put(20, 7.5, deep - 13.0, Job::Lead); put(21, 0.0, deep, Job::Lead); }
            Kind::Punt => { put(5, 0.0, -13.5, Job::Kicker); put(8, -4.9, -1.1, Job::Line); put(9, 4.9, -1.1, Job::Line); put(10, 1.6, -6.0, Job::Line); put(19, -18.6, 1.6, Job::Lead); put(20, 18.6, 1.6, Job::Lead); put(21, 0.0, 44f32.min(91.0 - self.at), Job::Lead); }
            Kind::Kick => { put(5, -2.0, -9.6, Job::Kicker); put(10, 0.35, -7.0, Job::Quarter); }
            _ => {}
        }
        for s in 0..2 { if self.rival.is_some() { self.seat_for(s); } else if s > 0 { break; } if self.my_return() { self.ctl = self.guys.iter().position(|g| g.me && !g.off).unwrap_or(21); } else if self.my_kick() { self.ctl = 5; } } self.seat_home();
    }
    /// Where the ball sits before it is kicked.
    pub fn tee(&self) -> Vec3 { vec3(0.0, self.start - if self.play.kind == Kind::Kick { 7.0 * YD } else { 0.0 }, 0.15) }
    /// Out of the snapper's hands, back to the holder or the punter.
    pub fn snapped(&mut self) {
        let from = vec3(0.0, self.start, 0.30); let k = (self.t / 0.45).min(1.0);
        match self.play.kind { _ if self.boot.is_some() || self.phase != Phase::Live => {}
            Kind::Kickoff => self.ball = Ball::Dead(self.tee()),
            Kind::Kick => { let up = vec3(0.0, 0.0, 0.55 * (k * 3.14).sin()); self.ball = Ball::Dead(from.lerp(self.tee(), k) + up); }
            Kind::Punt if k < 1.0 => { let to = self.guys[5].p.extend(1.0); self.ball = Ball::Dead(from.lerp(to, k) + vec3(0.0, 0.0, 0.5 * (k * 3.14).sin())); }
            Kind::Punt if self.t < 1.42 + crate::strike::DROP => self.ball = Ball::Held(5), _ => {} }
    }
    /// Where a kick starts and how it leaves his foot.
    pub fn flight(&self, aim: f32, pow: f32) -> (Vec3, Vec3) {
        let way = vec2(aim.sin(), aim.cos());
        match self.play.kind {
            Kind::Kick => { let v = self.leg() * (0.55 + 0.45 * pow); (self.tee(), (way * v * LIFT.cos()).extend(v * LIFT.sin())) }
            Kind::Punt => { let t = 3.7 + 0.9 * pow; let from = self.foot.unwrap_or(self.guys[5].p + vec2(0.10, 0.78)).extend(0.75); let far = (28.0 + 26.0 * pow) * YD + (self.start - from.y); (from, (way * far / t).extend(0.5 * G * t)) }
            _ if self.onside => (self.tee(), (way * (9.0 + 6.5 * pow)).extend(3.1)),
            _ => { let t = 3.5 + 0.6 * pow; (self.tee(), (way * (30.0 + 45.0 * pow) * YD / t).extend(0.5 * G * t)) }
        }
    }
    fn boot_it(&mut self) {
        let m = self.meter.filter(|m| m.power.is_some() && !self.auto); let (r, q) = (self.dice(), self.dice()); let wild = (r + q - 1.0) * (1.75 - self.rate("KAC")); let k = self.dice();
        let (aim, pow) = match m { Some(m) => { let p = m.power.unwrap(); (m.aim.unwrap_or(0.0) + if p > 0.96 { (k - 0.5) * 0.10 } else { 0.0 }, p) } None => { let (lo, hi) = self.sweet(); match self.play.kind { Kind::Kick => (wild * 0.115, 0.90 + 0.08 * k), Kind::Punt => (wild * 0.22, lo + (hi - lo) * (0.35 + 0.65 * k)), _ if self.onside => (if q < 0.5 { -0.42 } else { 0.42 } + wild * 0.2, lo + (hi - lo) * k), _ => (wild * 0.20, lo + (hi - lo) * (0.45 + 0.66 * k)) } } };
        let (p, v) = self.flight(aim, pow);
        self.ball = Ball::Kicked { p, v }; self.boot = Some(Boot::default()); self.ev.push(if self.play.kind == Kind::Punt { Ev::Punt } else { Ev::Kick });
        if self.play.kind != Kind::Kick { if let Some((at, _)) = self.landing() {
            self.seat_for(self.has); if self.my_kick() && !self.guys[self.ctl.min(21)].me { self.ctl = (0..11).filter(|i| *i != 5).min_by(|a, b| self.guys[*a].p.distance(at).total_cmp(&self.guys[*b].p.distance(at))).unwrap_or(5); }
            self.seat_for(1 - self.has); if self.my_return() && !self.guys[self.ctl.min(21)].me { self.ctl = self.taker(); } } }
    }
    /// Where a kick comes down into a man's hands, and how long until then.
    pub fn landing(&self) -> Option<(Vec2, f32)> { let Ball::Kicked { p, v } = self.ball else { return None }; if self.play.kind == Kind::Kick { return None; } let t = (v.z + (v.z * v.z + 2.0 * G * (p.z - 1.35)).max(0.0).sqrt()) / G; Some((p.truncate() + v.truncate() * t, t)) }
    /// The one who is to field it.
    pub fn taker(&self) -> usize { if self.play.kind == Kind::Punt { return 21; } if self.onside { return self.near(self.carry_at(), false).0; } let at = match self.ball { Ball::Kicked { .. } => self.landing().map_or(Vec2::ZERO, |l| l.0), _ => self.carry_at() }; if self.guys[20].p.distance(at) + 2.0 < self.guys[21].p.distance(at) { 20 } else { 21 } }
    /// He can still wave for a fair catch, or take a knee.
    pub fn can_wave(&self) -> bool { let Some(b) = self.boot else { return false }; self.phase == Phase::Live && self.my_return() && if b.held { self.holder() == Some(self.ctl) && self.guys[self.ctl].p.y > GOAL } else { self.play.kind == Kind::Punt && !b.fair && !b.down && self.ctl == 21 && matches!(self.ball, Ball::Kicked { .. }) } }
    /// The board needn't come up: what happens next is a kick.
    pub fn no_board(&self) -> bool { self.special() && (self.must.is_some() || !self.on_offense() || self.solo.is_some()) }
    pub fn wave(&mut self) { if !self.can_wave() { return; } if self.boot.is_some_and(|b| b.held) { self.rest(20.0, "Touchback"); } else if let Some(b) = &mut self.boot { b.fair = true; } }
    /// What a man does on a kick. False leaves it to the usual rules.
    pub fn kick_man(&mut self, i: usize, user: bool, dt: f32) -> bool {
        if !self.special() { return false; } let me = self.guys[i].p; let hold = self.holder(); let off = self.guys[i].off;
        if self.play.kind == Kind::Kick {
            if i == 5 { if self.boot.is_none() { let to = self.tee().truncate() + crate::strike::start(false); if self.t > 1.08 { self.boot_it(); } else { let v = if self.t < 0.42 { ((to - me) / (0.44 - self.t).max(0.10)).clamp_length_max(2.0) } else { Vec2::ZERO }; self.shift(i, v, dt); } } else { let v = self.guys[5].v * 0.4; self.shift(i, v, dt); } return true; }
            if i == 10 { let t = self.tee(); let g = &mut self.guys[i]; g.crouch = 0.46; g.bend = 0.85; g.hands = if self.boot.is_none() { Hands::Reach(t + vec3(0.05, 0.0, 0.16)) } else { Hands::Free }; g.v = Vec2::ZERO; return true; }
            if !off && self.boot.is_some() { let v = self.guys[i].v * 0.9; self.shift(i, v, dt); return true; } return false;
        }
        let Some(b) = self.boot else { // Not kicked yet.
            if i == 5 { if self.play.kind == Kind::Punt { self.guys[5].hands = if hold == Some(5) && self.t < 1.42 + crate::strike::DROP { Hands::Hold } else { Hands::Ready }; let v = if self.t > 0.75 { vec2(0.0, 2.6) } else { Vec2::ZERO }; self.shift(i, v, dt); if self.t > 1.42 { self.boot_it(); } } else { let to = vec2(0.0, self.start) + crate::strike::start(false); if self.t > 1.60 { self.boot_it(); } else { let v = ((to - me) / (0.96 - self.t).max(0.10)).clamp_length_max(7.0); self.shift(i, v, dt); } } return true; }
            if self.play.kind == Kind::Kickoff { self.guys[i].hands = Hands::Ready; self.guys[i].crouch = 0.08; self.guys[i].bend = 0.25; self.shift(i, Vec2::ZERO, dt); return true; }
            if i == 21 { self.guys[i].hands = Hands::Ready; self.shift(i, Vec2::ZERO, dt); return true; }
            // The two outside get off the line, and the two over them go with them.
            if i == 6 || i == 7 { let v = vec2(0.0, if self.t < 0.9 { 2.2 } else { 6.0 }); self.go(i, v, dt); return true; }
            if i == 19 || i == 20 { let o = self.guys[i - 13].p; self.chase(i, o + vec2(-o.x.signum() * 0.7, 1.4), dt); return true; } return false };
        let flying = matches!(self.ball, Ball::Kicked { .. }); let still = self.play.kind == Kind::Kickoff && flying;
        if b.held { if matches!(self.ball, Ball::Loose { .. }) || hold == Some(i) || hold.is_some_and(|h| self.guys[h].off) { return false; } if user && self.guys[i].foe.is_none() { return false; } if off { self.cover(i, dt); } else { self.block(i, hold, dt); } return true; }
        let ball = self.carry_at(); let (land, left) = self.landing().unwrap_or((ball, 0.0));
        // Everyone goes for it. The kicking side has to let it go ten yards, unless the other side touches it.
        if self.onside { if user { return false; } let l = if flying { land } else { ball }; let mine = (0..22).filter(|k| { let g = &self.guys[*k]; g.off == off && g.up() && g.p.distance(l) + 0.01 < me.distance(l) }).count(); if i == 5 { let v = vec2(0.0, 4.0); self.shift(i, v, dt); } else if off || mine < 4 { let to = if off && !b.touched && l.y < self.start + 10.0 * YD { vec2(l.x + self.lane_of(i) * 0.05, self.start + 10.0 * YD) } else { l }; self.chase(i, to, dt); if ball.distance(me) < 1.8 { let p = self.where_ball(); let g = &mut self.guys[i]; g.hands = Hands::Reach(p); g.bend = 0.6; g.crouch = 0.22; } } else { let k = self.near(l, false).0; self.block(i, Some(k), dt); } return true; }
        if i == 5 || still && i < 20 { let to = if i == 5 { vec2(0.0, self.start + 8.0 * YD) } else { me }; if i == 5 { let v = (to - me).clamp_length_max(3.5); self.shift(i, v, dt); } else { self.guys[i].hands = Hands::Ready; self.guys[i].crouch = 0.08; self.guys[i].bend = 0.25; self.shift(i, Vec2::ZERO, dt); } return true; }
        if off {
            if user { return false; } if self.guys[i].foe.is_some() { self.cover(i, dt); return true; }
            // Down the field in his lane, and no closer than he may be until it is caught.
            let punt = self.play.kind == Kind::Punt; if punt && flying && b.t < if i == 6 || i == 7 { 0.3 } else { 1.1 } { let v = vec2(0.0, 2.5); self.go(i, v, dt); return true; } let lane = self.lane_of(i); let gap = land.distance(me); let to = if flying { land + vec2(lane * (gap * 0.03).min(1.0), -3.6) } else { ball }; if flying && gap < 5.2 { self.shift(i, Vec2::ZERO, dt); self.guys[i].hands = Hands::Ready; } else { self.chase(i, to, dt); } return true;
        }
        if i == self.taker() {
            if !flying { if !user { self.chase(i, ball, dt); if ball.distance(me) < 1.8 { let p = ball.extend(0.2); let g = &mut self.guys[i]; g.hands = Hands::Reach(p); g.bend = 0.7; g.crouch = 0.25; } return true; } return false; }
            let deep = land.y > GOAL - if self.play.kind == Kind::Punt { 7.0 * YD } else { -0.4 }; let mine = i == self.ctl && !self.auto;
            if deep && !mine { let v = Vec2::ZERO; self.shift(i, v, dt); return true; }
            if !mine && self.play.kind == Kind::Punt && left < 0.9 && !b.fair { let near = self.guys.iter().filter(|g| g.off && g.up()).map(|g| g.p.distance(land)).fold(99.0, f32::min); if near < 2.0 + 5.2 * (self.start * 7.31 + land.x * 3.7).sin().abs() { if let Some(b) = &mut self.boot { b.fair = true; } } }
            let need = ((land + vec2(0.0, 0.35) - me) / left.max(0.08)).clamp_length_max(self.guys[i].top());
            let v = if user { let s = self.stick * self.guys[i].top(); let with = self.stick.normalize_or_zero().dot(need.normalize_or_zero()); s.lerp(need, if with < -0.6 { 0.0 } else if left < 0.6 { 0.85 } else { 0.5 }) } else if mine && deep { Vec2::ZERO } else { need }; self.go(i, v, dt * 1.4);
            if let (Ball::Kicked { p, v }, true) = (self.ball, left < 0.85) { let tall = self.guys[i].look.tall(); let at = p + v * left + vec3(0.0, 0.0, -0.5 * G * left * left); let on = (at.truncate() - me).clamp_length_max(0.55); self.guys[i].hands = Hands::Reach((me + on).extend(lerp(1.75, 1.40, ramp(0.35 - left, 0.0, 0.35)) * tall)); }
            else if b.fair && left > 0.85 { let t = self.t; self.guys[i].hands = Hands::One(0, me.extend(2.25 * self.guys[i].look.tall()) + vec3((t * 12.0).sin() * 0.16, 0.0, 0.0)); }
            return true;
        }
        if user { return false; } if self.guys[i].foe.is_some() || i == 19 || i == 20 { self.block(i, Some(21), dt); return true; }
        // Back in front of the man who catches it, then turn and find someone.
        let gate = land + vec2(self.lane_of(i) * 0.8, -13.0); if me.distance(gate) > 5.0 && self.guys[21].p.distance(me) > 12.0 { self.chase(i, gate, dt); } else { self.block(i, Some(21), dt); } true
    }
    fn lane_of(&self, i: usize) -> f32 { let k = if i > 10 { i - 11 } else if i > 5 { i - 1 } else { i }; (k as f32 - 4.5) * 3.4 }
    /// Under control rather than running: a few steps, or none.
    fn shift(&mut self, i: usize, v: Vec2, dt: f32) { let g = &mut self.guys[i]; g.v += (v - g.v).clamp_length_max(16.0 * dt); }
    /// After the man with the ball, every one of them in his own lane until he is close.
    fn cover(&mut self, i: usize, dt: f32) {
        if let Some(f) = self.guys[i].foe { let s = 1.0 + (self.guys[i].skill.strong - self.guys[f].skill.strong) * 2.0; self.guys[i].lock -= dt * s.max(0.35) * if self.play.kind == Kind::Kickoff { 0.42 } else { 0.72 }; self.guys[i].hands = Hands::Block; if self.guys[i].lock <= 0.0 { self.guys[i].foe = None; self.guys[f].foe = None; self.guys[f].beat = 1.3; } return; }
        let Some(h) = self.holder() else { return }; let (c, v) = (self.guys[h].p, self.guys[h].v); let me = self.guys[i].p; let late = self.play.kind == Kind::Kickoff && c.distance(me) > 9.0; let top = self.guys[i].top() * if late { 0.74 + 0.05 * ((i * 7) % 5) as f32 } else { 1.0 }; let mut t = 0.0; for _ in 0..4 { t = (c + v * t).distance(me) / top; } let d = c.distance(me);
        let to = c + v * t.min(1.5) * 0.9 + vec2(self.lane_of(i) * ((d - 7.0) / 22.0).clamp(0.0, 0.8), 0.0); let v = (to - me).normalize_or_zero() * top; self.go(i, v, dt);
        if d < 4.2 && self.guys[i].trick.is_none() && self.guys[i].v.length() > 5.0 && (me - c).normalize_or_zero().dot(v.normalize_or_zero()) > 0.5 && self.dice() < 0.004 { self.trick_for(i, Act::Hit); }
    }
    /// A kickoff or a punt in the air. True when it has been dealt with.
    pub fn fly_kick(&mut self, rig: &Rig, p: Vec3, v: Vec3) {
        self.seat_for(1 - self.has); let Some(b) = self.boot else { return }; let i = self.taker(); let punt = self.play.kind == Kind::Punt;
        let who = [i, self.ctl.min(21)].into_iter().find(|k| { let g = &self.guys[*k]; !g.off && g.up() && g.p.distance(p.truncate()) < 0.95 && p.z < 1.95 * g.look.tall() && p.z > 0.35 && !(*k != self.ctl || self.auto).then_some(p.y > GOAL).unwrap_or(false) });
        if let (Some(k), true) = (who, v.z < 0.0) {
            let sure = 0.975 + 0.024 * self.guys[k].skill.hands; if !b.fair && self.dice() > sure { self.boot = Some(Boot { held: true, from: p.y, ..b }); self.ev.push(Ev::Fumble); self.ball = Ball::Loose { p, v: vec3(v.x * 0.2, v.y * 0.25, 2.2), t: 0.0 }; return; }
            self.take(rig, k); self.ev.push(Ev::Catch(k, false)); self.boot = Some(Boot { held: true, from: self.guys[k].p.y, ..b }); if self.my_return() && !self.guys[self.ctl.min(21)].me { self.ctl = k; } self.guys[k].v *= 0.8;
            if b.fair { let at = self.yard(p.y); self.rest(at, "Fair catch"); } return;
        }
        if p.x.abs() > HW && p.z < 0.12 || p.z < 0.12 && p.y > GOAL + 9.5 * YD { self.off_field(p, v, false); return; }
        if p.z < 0.12 {
            let at = p.y / YD + 50.0; self.boot = Some(Boot { down: true, ..b }); self.ball = Ball::Loose { p: p.with_z(0.12), v: v * vec3(0.8, if punt { 0.62 } else { 0.72 }, 0.85), t: 0.0 }; let r = self.dice(); self.roll = vec3(14.0 + r * 10.0, r * 6.0 - 3.0, 3.0);
            if at >= 100.0 { self.rest(if punt { 20.0 } else { 35.0 }, "Touchback"); } else if self.onside { let pop = 4.4 + 1.8 * r; self.ball = Ball::Loose { p: p.with_z(0.12), v: vec3(v.x * 0.50, v.y * 0.50, pop), t: 0.0 }; } else if !punt && at < 79.5 { self.rest(40.0, "Short kick"); }
        }
    }
    fn yard(&self, y: f32) -> f32 { (50.0 - y / YD).clamp(1.0, 99.0) }
    fn off_field(&mut self, p: Vec3, v: Vec3, down: bool) { let punt = self.play.kind == Kind::Punt; self.ball = Ball::Loose { p, v: v * vec3(0.4, 0.4, -0.3), t: 9.0 }; if p.y > GOAL { self.rest(if punt || down { 20.0 } else { 35.0 }, "Touchback"); } else if punt { let far = ((p.y - self.start) / YD).round(); let at = self.yard(p.y); self.rest(at, &format!("{far} yard punt, out of bounds")); } else if self.onside { let at = self.yard(p.y); self.rest(at, "Onside kick, out of bounds"); } else { self.rest(40.0, "Kicked out of bounds"); } }
    fn where_ball(&self) -> Vec3 { match self.ball { Ball::Kicked { p, .. } | Ball::Loose { p, .. } | Ball::Air { p, .. } | Ball::Dead(p) => p, Ball::Held(i) => self.guys[i].p.extend(1.1) } }
    /// The kicking side has it: its ball, right there.
    fn stolen(&mut self, rig: &Rig, k: usize) { self.take(rig, k); let at = (self.guys[k].p.y / YD + 50.0).clamp(1.0, 99.0); let say = format!("Onside kick recovered by {}", self.guys[k].who.last); self.rest(at, &say); self.ev.push(Ev::Over); self.next = Some((self.has, at, true)); }
    /// Changes to a short kick and back, before the meter is touched.
    pub fn can_onside(&self) -> bool { self.phase == Phase::Set && self.play.kind == Kind::Kickoff && self.my_kick() && self.meter.is_some_and(|m| m.aim.is_none()) }
    /// On the grass and nobody has had it yet. True while that is so.
    pub fn roll_kick(&mut self, rig: &Rig, p: Vec3, v: Vec3, t: f32) -> bool {
        self.seat_for(1 - self.has); let Some(b) = self.boot.filter(|b| !b.held) else { return false }; let q = p.truncate(); let punt = self.play.kind == Kind::Punt;
        if p.x.abs() > HW || p.y > GOAL { self.off_field(p, v, true); return true; }
        if self.onside {
            if t < if b.touched { 0.30 } else { 0.0 } || p.z > 1.9 { return true; } let ten = b.touched || p.y >= self.start + 10.0 * YD;
            for off in [false, true] { if off && !ten { continue; } let l = (0..22).filter(|k| { let g = &self.guys[*k]; g.off == off && g.up() && g.p.distance(q) < 0.85 }).min_by(|a, b| self.guys[*a].p.distance(q).total_cmp(&self.guys[*b].p.distance(q))); let Some(k) = l else { continue }; let crowd = self.near(q, !off).1 < 1.6; let sure = 0.45 + 0.5 * self.guys[k].skill.hands - if crowd { 0.22 } else { 0.0 } - if p.z > 0.9 { 0.06 } else { 0.0 };
                if self.dice() < sure { if off { self.stolen(rig, k); } else { self.take(rig, k); self.boot = Some(Boot { held: true, from: p.y, ..b }); if self.my_return() && !self.guys[self.ctl.min(21)].me { self.ctl = k; } } } else { let (r, s) = (self.dice(), self.dice()); self.boot = Some(Boot { touched: true, ..b }); self.ball = Ball::Loose { p, v: vec3(r * 5.0 - 2.5, s * 5.0 - 2.5, 2.4), t: 0.0 }; self.ev.push(Ev::Drops); } return true; }
            if t > 6.0 { let at = self.yard(p.y); self.rest(at, "Dead ball"); } return true;
        }
        let i = self.taker(); if let Some(k) = [i, self.ctl.min(21)].into_iter().find(|k| { let g = &self.guys[*k]; !g.off && g.up() && g.p.distance(q) < 0.85 && p.z < 1.5 }) { self.take(rig, k); self.boot = Some(Boot { held: true, from: p.y, ..b }); if self.my_return() && !self.guys[self.ctl.min(21)].me { self.ctl = k; } return true; }
        let (k, d) = self.near(q, true); if d < 0.80 && p.z < 1.2 { if punt { let far = ((p.y - self.start) / YD).round(); let at = self.yard(p.y); self.rest(at, &format!("{far} yard punt, downed")); } else { self.take(rig, k); self.boot = Some(Boot { held: true, from: p.y, ..b }); } return true; }
        if t > 7.0 || t > 1.5 && v.length() < 0.25 && punt { let at = self.yard(p.y); self.rest(at, "Dead ball"); } true
    }
    /// The kick is over and the other side starts here, counted from its own goal line.
    pub fn rest(&mut self, at: f32, say: &str) { if self.phase != Phase::Live { return; } self.phase = Phase::Dead(0.0); self.must = None; self.ev.push(Ev::Whistle); self.stop = true; self.say = say.into(); self.next = Some((1 - self.has, at.clamp(1.0, 99.0), true)); }
}
fn ui_time(p: &egui::Painter) -> f32 { (p.ctx().input(|i| i.time) % 1000.0) as f32 }
impl App {
    /// The ball's whole flight drawn ahead of time, what it will do at the other end, and the dial for how hard.
    pub fn meter(&self, p: &egui::Painter, r: Rect, m: &Match, vp: glam::Mat4, u: f32) {
        if self.shot.is_some() && std::env::var("FG_KICK").is_ok() { return; }
        let g = &m.g; let Some(k) = g.meter else { return }; if !g.my_kick() || g.boot.is_some_and(|b| b.t > 0.8) { return; } let w = Color32::WHITE; let green = Color32::from_rgb(60, 226, 116); let amber = Color32::from_rgb(255, 176, 40);
        let see = |x: Vec3| { let q = vp * x.extend(1.0); (q.w > 0.6).then(|| (pos2(r.center().x + q.x / q.w * r.width() * 0.5, r.center().y - q.y / q.w * r.height() * 0.5), r.height() / q.w)) };
        let goal = g.play.kind == Kind::Kick; let (lo, hi) = g.sweet(); let v = g.power_now(); let show = if k.aim.is_some() { v } else { (lo + hi) * 0.5 }; let (from, go) = g.flight(g.aim_now(), show);
        let fly = |t: f32| from + go * t - vec3(0.0, 0.0, 0.5 * G * t * t); let post = GOAL + 10.0 * YD;
        // When it is over: at the posts, or down on the grass.
        let down = (go.z + (go.z * go.z + 2.0 * G * from.z).max(0.0).sqrt()) / G; let at_post = (post - from.y) / go.y.max(0.1); let short = goal && at_post > down; let end = if goal && !short { at_post } else { down }; let hit = fly(end);
        let wide = goal && !short && hit.x.abs() > 2.82; let low = goal && !short && hit.z < 3.05; let good = if goal { !short && !wide && !low } else { hit.x.abs() < HW && if g.play.kind == Kind::Punt { hit.y < GOAL } else { show >= lo && show <= hi } };
        let live = if good { green } else { RED }; let now = ui_time(p); let n = 46;
        if g.boot.is_none() {
            // Its shadow on the grass, then the path: a soft glow, the line, and light running along it.
            let ground: Vec<_> = (0..=n).filter_map(|i| { let q = fly(end * i as f32 / n as f32); see(vec3(q.x, q.y, 0.03)) }).collect(); for l in ground.windows(2) { p.line_segment([l[0].0, l[1].0], Stroke::new((0.10 * l[0].1).clamp(1.2 * u, 7.0 * u), fade(Color32::BLACK, 0.34))); }
            let path: Vec<_> = (0..=n).filter_map(|i| see(fly(end * i as f32 / n as f32))).collect();
            for (f, a) in [(3.4, 0.10), (2.0, 0.20), (1.0, 0.95)] { for l in path.windows(2) { p.line_segment([l[0].0, l[1].0], Stroke::new((0.13 * l[0].1).clamp(3.2 * u, 10.0 * u) * f, fade(live, a))); } }
            for (i, l) in path.windows(2).enumerate() { let k = (i as f32 / 9.0 - now * 1.6).rem_euclid(1.0); if k > 0.72 { p.line_segment([l[0].0, l[1].0], Stroke::new((0.08 * l[0].1).clamp(2.0 * u, 6.0 * u), fade(w, (k - 0.72) / 0.28))); } }
            if goal {
                // The window between the posts lights up when it is going through.
                let c = [vec3(-2.82, post, 3.05), vec3(2.82, post, 3.05), vec3(2.82, post, 10.7), vec3(-2.82, post, 10.7)].map(see); if let [Some(a), Some(b), Some(c), Some(d)] = c { p.add(Shape::convex_polygon(vec![a.0, b.0, c.0, d.0], fade(live, 0.20 + 0.06 * (now * 6.0).sin()), Stroke::new(2.5 * u, fade(live, 0.9)))); }
            } else { // Rings on the grass where it comes down.
                for f in [1.0, 0.62, 0.24] { let s = f * (2.3 + 0.16 * (now * 5.0).sin()); let l: Vec<_> = (0..=36).filter_map(|i| { let a = i as f32 / 36.0 * std::f32::consts::TAU; see(vec3(hit.x + a.cos() * s, hit.y + a.sin() * s * 1.6, 0.05)).map(|x| x.0) }).collect(); p.add(Shape::line(l, Stroke::new(3.2 * u, fade(live, 1.1 - f * 0.35)))); }
            }
            if let Some((q, _)) = see(hit) {
                p.circle(q, 8.0 * u, w, Stroke::new(3.0 * u, live));
                let word = if goal { if short { "SHORT".into() } else if wide { if hit.x < 0.0 { "WIDE LEFT".into() } else { "WIDE RIGHT".into() } } else if low { "TOO LOW".into() } else { "GOOD".to_string() } } else if hit.x.abs() >= HW { "OUT OF BOUNDS".into() } else if hit.y >= GOAL { if good { "END ZONE" } else { "TOUCHBACK" }.into() } else { let y = (GOAL - hit.y) / YD; if y > 50.0 { format!("OWN {:.0}", 100.0 - y) } else { format!("AT THE {:.0}", y.max(1.0)) } };
                let q = pos2(q.x.clamp(r.left() + 120.0 * u, r.right() - 420.0 * u), (q.y - 34.0 * u).max(r.top() + 140.0 * u)); let b = Rect::from_center_size(q, egui::vec2(word.len() as f32 * 14.0 + 40.0, 36.0) * u); slab(p, b, fade(NAVY, 0.92)); text(p, q, Align2::CENTER_CENTER, word, black(25.0 * u), live);
            }
        }
        // The dial. Empty at the lower left, full at the lower right.
        let c = pos2(r.right() - 285.0 * u, r.center().y - 10.0 * u); let big = 112.0 * u; let (a0, a1) = (-2.2f32, 2.2f32); let spot = |x: f32, d: f32| { let a = a0 + (a1 - a0) * x; c + egui::vec2(a.sin(), -a.cos()) * d };
        let arc = |x0: f32, x1: f32, d: f32, wide: f32, col: Color32| { let n = ((x1 - x0) * 60.0).ceil().max(2.0) as usize; p.add(Shape::line((0..=n).map(|i| spot(x0 + (x1 - x0) * i as f32 / n as f32, d)).collect(), Stroke::new(wide, col))); };
        p.circle(c, big + 24.0 * u, fade(NAVY, 0.86), Stroke::new(2.0 * u, fade(w, 0.22))); arc(0.0, 1.0, big, 24.0 * u, Color32::from_rgb(51, 54, 68)); let on = k.aim.is_some(); let dim = if on { 1.0 } else { 0.45 };
        arc((lo - 0.12).max(0.0), lo, big, 24.0 * u, fade(amber, 0.55 * dim)); if hi < 1.0 { arc(hi, 1.0, big, 24.0 * u, fade(RED, 0.95 * dim)); } arc(lo, hi, big, 24.0 * u, fade(green, 0.95 * dim));
        for i in 0..=10 { let x = i as f32 / 10.0; p.line_segment([spot(x, big - 13.0 * u), spot(x, big - if i % 5 == 0 { 26.0 } else { 20.0 } * u)], Stroke::new(2.0 * u, fade(w, 0.6))); }
        let hot = v >= lo && v <= hi; if on { // The needle and the streak behind it.
            arc(0.0, v.max(0.01), big - 17.0 * u, 5.0 * u, w); p.line_segment([spot(v, big - 34.0 * u), spot(v, big + 18.0 * u)], Stroke::new(12.0 * u, fade(NAVY, 0.9))); p.line_segment([spot(v, big - 32.0 * u), spot(v, big + 16.0 * u)], Stroke::new(7.0 * u, if hot { w } else { GOLD })); }
        let mid = (lo + hi) * 0.5; let (word, col) = match k.power { Some(v) if (v - mid).abs() < (hi - lo) * 0.22 => ("PERFECT", green), Some(v) if v < lo => ("WEAK", amber), Some(v) if v > hi => ("TOO HARD", RED), Some(_) => ("GOOD", green), None if on => ("POWER", w), None => ("AIM", w) };
        text(p, c - egui::vec2(0.0, 12.0 * u), Align2::CENTER_CENTER, if on { format!("{:.0}", v * 100.0) } else { let a = g.aim_now().to_degrees(); format!("{:.0}\u{b0}", a.abs()) }, black(52.0 * u), if on && hot { green } else { w }); text(p, c + egui::vec2(0.0, 27.0 * u), Align2::CENTER_CENTER, word, black(if k.power.is_some() { 26.0 } else { 21.0 } * u), col);
        // His aim, on a small slider under the numbers.
        let y = c.y + 72.0 * u; let half = 52.0 * u; p.line_segment([pos2(c.x - half, y), pos2(c.x + half, y)], Stroke::new(4.0 * u, fade(w, 0.3))); p.line_segment([pos2(c.x, y - 8.0 * u), pos2(c.x, y + 8.0 * u)], Stroke::new(2.0 * u, fade(w, 0.7))); p.circle(pos2(c.x + g.aim_now() / g.swing() * half, y), 8.0 * u, if on { green } else { GOLD }, Stroke::new(2.0 * u, NAVY));
        let far = g.at; let what = match g.play.kind { Kind::Kick if g.play.name == "Extra Point" => "EXTRA POINT".to_string(), Kind::Kick => format!("{:.0} YARD FIELD GOAL", 117.0 - far), Kind::Punt => "PUNT".into(), _ => "KICKOFF".into() };
        let tip = if g.phase != Phase::Set { "" } else if k.aim.is_none() { if m.glass { "TAP TO SET YOUR AIM" } else { "PRESS TO SET YOUR AIM" } } else if m.glass { "TAP IN THE GREEN" } else { "PRESS IN THE GREEN" };
        let c = pos2(r.center().x, r.top() + 58.0 * u); let b = Rect::from_center_size(c, egui::vec2(470.0, 82.0) * u); slab(p, b, fade(NAVY, 0.9)); text(p, c - egui::vec2(0.0, if tip.is_empty() { 0.0 } else { 16.0 * u }), Align2::CENTER_CENTER, what, black(34.0 * u), w); text(p, c + egui::vec2(0.0, 20.0 * u), Align2::CENTER_CENTER, tip, semi(22.0 * u), GOLD);
    }
    /// The ball in the air, never too small to find, with its path behind it.
    pub fn trail(p: &egui::Painter, r: Rect, m: &Match, vp: glam::Mat4, u: f32) {
        let Ball::Kicked { p: b, v } = m.g.ball else { return }; if m.g.phase == Phase::Set { return; } let since = m.g.boot.map_or(0.0, |b| b.t);
        let see = |w: Vec3| { let q = vp * w.extend(1.0); (q.w > 0.3).then(|| (pos2(r.center().x + q.x / q.w * r.width() * 0.5, r.center().y - q.y / q.w * r.height() * 0.5), (0.16 / q.w * r.height() * 0.9).max(5.0 * u))) };
        let Some((at, size)) = see(b) else { return }; let mut was = at; for j in 1..=16 { let s = since.min(0.55) * j as f32 / 16.0; let Some((q, _)) = see(b - v * s - vec3(0.0, 0.0, 0.5 * G * s * s)) else { break }; let f = 1.0 - j as f32 / 17.0; p.line_segment([was, q], Stroke::new((size * f).max(1.0), fade(Color32::WHITE, 0.55 * f))); was = q; }
        if size < 11.0 * u { p.circle(at, size, Color32::from_rgb(170, 84, 40), Stroke::new(1.6 * u, Color32::WHITE)); }
    }
    /// Where the camera stands for a kick: behind whoever is playing it, with the ball in the picture.
    pub fn kick_view(m: &Match, ball: Vec3, me: Vec2) -> Option<(Vec3, Vec3, f32)> {
        let g = &m.g; if !g.special() || g.phase == Phase::Over { return None; }
        if g.play.kind == Kind::Kick { let y = g.los(); let k = g.boot.map_or(0.0, |b| ramp(b.t, 0.1, 1.8)); let post = GOAL + 10.0 * YD; let e = if g.my_kick() || g.on_offense() { vec3(-7.5 * (1.0 - k), y - 21.0 + k * (post - y) * 0.36, 3.6 + k * 1.5) } else { vec3(3.0, y - 19.0, 4.6) }; let look = vec3(0.0, post, 4.6); let at = if g.boot.is_some() { look.lerp(ball, 0.30 * (1.0 - k)) } else { vec3(0.6, y + 8.0, 4.8) }; return Some((e, at, 48.0 - k * 16.0)); }
        let b = match g.boot { Some(b) => b, None => { return Some(if g.my_kick() || g.on_offense() { (vec3(-10.0, g.los() - if g.play.kind == Kind::Punt { 36.0 } else { 25.0 }, 6.5), vec3(1.5, g.los() + 12.0, 7.2), 52.0) } else { (vec3(me.x * 0.9, me.y + 9.0, 3.4), vec3(me.x * 0.8, me.y - 12.0, 1.4), 48.0) }) } };
        if b.held || !matches!(g.ball, Ball::Kicked { .. } | Ball::Loose { .. }) { return None; }
        if g.on_offense() { let l = g.landing().map_or(ball, |l| l.0.extend(1.0)); let e = vec3(ball.x * 0.85, ball.y.max(g.los() - 6.0) - 13.0, 5.0 + ball.z * 0.45); return Some((e, ball.lerp(l, 0.55), 50.0)); }
        // Under it, looking up at it coming down.
        let e = vec3(me.x, me.y + 7.6, 2.3); let d = (ball - e).normalize_or(-Vec3::Y); let near = (me.extend(1.3) - e).normalize(); let mid = near.lerp(d, (0.26 / near.angle_between(d).max(0.26)).max(0.30)).normalize(); Some((e, e + mid * 9.0, 64.0))
    }
}

#[cfg(test)] mod short { use super::*;
    /// Now and then the kicking side gets it back, it always ends, and it is their ball when they do.
    #[test] fn onside_kicks() {
        let rig = Rig::load(); let (mut got, mut n) = (0, 0); for s in 0..40u64 { let mut g = Game::new([10, 11], 1, 600.0, 90 + s * 313, &rig); g.auto = true; g.must = Some(Must::Kickoff); g.at = 35.0; g.has = 0; g.pick_plays(None); g.onside = true; g.line_up(&rig); g.snap(); let mut k = 0; while g.phase == Phase::Live && k < 1800 { g.tick(&rig, 1.0 / 60.0); k += 1; } assert!(k < 1800, "never ends"); n += 1; let say = g.say.clone(); if std::env::var("SAY").is_ok() { println!("onside {s}: {say} {:?}", g.next); } let won = say.starts_with("Onside kick recovered"); got += won as i32; g.advance(); if g.must.is_none() { assert_eq!(g.has, if won { 0 } else { 1 }, "{say}"); } assert!(!g.onside); }
        println!("onside: {got} of {n} recovered"); assert!(got >= 3 && got <= 20);
    }
}
