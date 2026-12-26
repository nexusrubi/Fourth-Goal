//! The football itself: 22 men, one ball, downs and the clock. Everything is worked out with the offense going toward +Y.
use crate::{body::*, book::*, look::*, roster::{self, Player}, stadium::{HW, YD}};
use glam::{vec2, vec3, Quat, Vec2, Vec3};
#[derive(Clone, Copy, PartialEq, Debug, serde::Serialize, serde::Deserialize)]
pub enum Act { /** Waving for a fair catch, or taking a knee. */ Fair, Snap, Throw(usize, bool), Away, Juke(f32), Spin, Stiff, Truck, Dive, Hit, Tackle, Switch, /** Straight to this man. */ Be(usize), /** Going for a ball in the air. */ Catch(Grab), /** Hand up: throw it here. */ Call, Kick, /** The next way to throw it. */ Style, /** A throw that isn't. */ Pump, /** Hand it off after all. */ Give }
/// Ways to catch: up over everyone, both feet in and safe, or without breaking stride.
#[derive(Clone, Copy, PartialEq, Debug, serde::Serialize, serde::Deserialize)]
pub enum Grab { High, Safe, Run }
/// Nothing but passes, for checking.
pub static PASS: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Job { Line, Route, Lead, Quarter, Back, Rush, Man(usize), Zone(Vec2), Kicker }
/// Two men in one move: the man with the ball and the one he is fending off or running over. Both stay on their feet for it, and only when it ends does falling take over.
#[derive(Clone, Copy, Debug)] pub struct Duel { pub c: usize, pub k: usize, pub t: f32, pub truck: bool, /** Where the other man was when they met. */ from: Vec2, /** Where he was a moment ago. */ last: Vec2, /** Let go of: for how long, and how fast he went. */ gone: Option<(f32, Vec2)>, /** He keeps his feet at the end of it. */ stays: bool }
impl Duel { pub fn new(c: usize, k: usize, truck: bool, from: Vec2, last: Vec2, stays: bool) -> Duel { Duel { c, k, t: 0.0, truck, from, last, gone: None, stays } } }
/// How long he holds him off, and how long he drives him back.
pub const HELD: f32 = 0.62; pub const DRIVEN: f32 = 0.40; const REELS: f32 = 0.24;
impl Game {
    pub fn duel(&mut self, rig: &Rig, dt: f32) {
        self.jukes.1 += dt; self.pumped += dt; let Some(mut d) = self.arm else { return }; let (c, k) = (d.c, d.k); if self.guys[k].anim.loose() { self.arm = None; return; } d.t += dt;
        let (tall, heft) = (self.guys[k].look.tall(), self.guys[k].look.heft()); let strong = self.guys[c].skill.power; let weigh = (self.guys[c].mass() / self.guys[k].mass()).clamp(0.75, 1.3); { let g = &mut self.guys[k]; g.beat = g.beat.max(0.8); g.foe = None; g.trick = None; g.reel = 0.0; }
        // Shoved off: he goes backwards on his heels, arms round, until his feet can't keep up.
        if let Some((t, v)) = d.gone { let t = t + dt; let g = &mut self.guys[k]; g.v = v * (1.0 - 0.45 * (t / REELS).min(1.0)); d.gone = Some((t, v)); self.arm = Some(d); if t > REELS { self.arm = None; let g = &mut self.guys[k]; if d.stays { g.reel = 0.5; g.beat = 0.7; return; } let (v, w) = (g.v, v.normalize_or(Vec2::Y)); let kick = g.anim.trails().unwrap_or(1); g.anim.fall(rig, v.extend(0.0), (w * 2.6).extend(-0.3), 1.3, tall, heft); if let Some(l) = &mut g.anim.doll { l.body.fight = 0.16; l.body.trip = Some((kick, None)); } } return; }
        let live = self.phase == Phase::Live && self.holder() == Some(c) && self.guys[c].up(); let (me, run) = (self.guys[c].p, self.guys[c].v); let f = run.normalize_or(way_of(self.guys[c].yaw)); let left = vec2(-f.y, f.x);
        if !live { self.arm = None; let g = &mut self.guys[k]; let v = g.v; g.anim.fall(rig, v.extend(0.0), Vec3::ZERO, 1.0, tall, heft); return; }
        // Where he is held: out at the end of the arm, going from in front of him round to his side, or square on the shoulder.
        let t = d.t; let a0 = d.from.dot(left).atan2(d.from.dot(f)); let to = if d.truck { let far = 0.70 - 0.08 * ramp(t, 0.0, 0.10) + 0.10 * ramp(t, DRIVEN * 0.6, DRIVEN); f * far + left * (d.from.dot(left) * 0.5).clamp(-0.16, 0.16) } else { let a = lerp(a0.clamp(0.15, 1.45), 1.45, ramp(t, 0.10, HELD)); let far = 0.75 - 0.08 * ramp(t, 0.0, 0.10) * (1.0 - ramp(t, 0.10, 0.22)) - 0.12 * ramp(t, HELD - 0.20, HELD - 0.09) * (1.0 - ramp(t, HELD - 0.09, HELD)) + 0.10 * ramp(t, HELD - 0.09, HELD); (f * a.cos() + left * a.sin()) * far };
        let e = ramp(t, 0.0, 0.13); let p = me + d.from.lerp(to, e); let v = ((p - d.last) / dt.max(1e-3)).clamp_length_max(9.5); d.last = p; let g = &mut self.guys[k]; g.p = p; g.v = if t < dt * 1.5 { g.v.lerp(run, 0.5) } else { g.v.lerp(v, 1.0 - (-dt * 28.0).exp()) }; g.yaw = turn_to(g.yaw, yaw_of(me - p), 11.0 * dt);
        let g = &mut self.guys[c]; g.trick = Some((if d.truck { Act::Truck } else { Act::Stiff }, 0.30)); g.v *= 1.0 - if d.truck { 0.95 * (1.0 - ramp(t, 0.10, 0.30)) } else { 0.32 } * dt / weigh.max(0.6); let end = if d.truck { DRIVEN } else { HELD };
        if t >= end { g.trick = None; let away = (p - me).normalize_or(left); if d.truck { self.arm = None; /* He goes over to one side, and the runner steps past on the other. */ let aside = if d.from.dot(left) > 0.0 { 1.0 } else { -1.0 }; self.guys[c].v -= left * aside * 1.5; self.guys[c].anim.shove(f * 1.4); let g = &mut self.guys[k]; let v = f * (run.length() * 0.92 + 1.1 * strong) + left * aside * 2.7; g.anim.fall(rig, v.extend(0.25), (f * 0.9 * weigh).extend(0.0), 1.1, tall, heft); if let Some(l) = &mut g.anim.doll { l.body.fight = 0.18; } return; } g.anim.shove(away * 1.6); d.gone = Some((0.0, run * 0.62 + away * (2.1 + 1.9 * strong) * weigh)); }
        self.arm = Some(d);
    }
    /// How each of the two holds himself in it.
    pub fn duel_pose(&self, rig: &Rig, i: usize, d: &mut Drive, dt: f32) {
        let Some(u) = self.arm.filter(|u| u.c == i || u.k == i) else { return }; let t = u.t; let body = |k: usize| { let g = &self.guys[k]; let p = &g.anim.pose.at; (p[rig.id.spine[2]], p[rig.id.neck], (g.v * dt).extend(0.0)) }; let toward = |a: usize, b: usize| (self.guys[a].p - self.guys[b].p).normalize_or(Vec2::Y);
        if i == u.c { if u.gone.is_some() { return; } let (chest, neck, on) = body(u.k); d.look = neck + Vec3::Z * 0.12; if u.truck { let up = ramp(t, 0.16, DRIVEN); d.ram = 1.0 - up; d.bend = lerp(0.50, -0.02, up); d.crouch = lerp(0.19, 0.0, up); } else { let push = ramp(t, HELD - 0.09, HELD); let load = ramp(t, HELD - 0.20, HELD - 0.09) * (1.0 - push); d.hands = Hands::Stiff(Some(chest.lerp(neck, 0.45) + (toward(u.c, u.k) * 0.13).extend(0.0) + on)); d.bend = 0.12 + 0.10 * load; d.crouch = 0.05 + 0.05 * load; } return; }
        d.track = false; let (chest, neck, on) = body(u.c); let elbow = self.guys[u.c].anim.pose.at[rig.id.low[0]].lerp(self.guys[u.c].anim.pose.at[rig.id.hand[0]], 0.45) + on;
        if let Some((g, _)) = u.gone { let g = g / REELS; d.hands = Hands::Flail(g * REELS); d.bend = lerp(-0.30, -0.62, g); d.crouch = 0.10; d.wide = 0.5; d.look = neck; return; }
        if u.truck { let back = ramp(t, 0.09, 0.30); d.bend = lerp(0.60 * ramp(t, 0.0, 0.07), -0.40, back); d.crouch = lerp(0.12, 0.02, back); d.wide = 0.35; d.hands = if t < 0.17 { Hands::Reach(chest + (toward(u.c, u.k) * 0.20).extend(0.10) + on) } else { Hands::Flail(t - 0.17) }; d.look = if t < 0.12 { chest - Vec3::Z * 0.6 } else { neck + Vec3::Z * 1.6 }; }
        else { let hit = ramp(t, 0.02, 0.12) * (1.0 - ramp(t, 0.20, 0.38)); d.bend = -0.16 - 0.26 * hit - 0.10 * ramp(t, HELD - 0.12, HELD); d.crouch = 0.09; d.wide = 0.45; d.look = neck + Vec3::Z * 1.5 * hit; d.hands = if t < 0.13 { Hands::Flail(t) } else { Hands::Reach(elbow) }; }
    }
}
#[derive(Clone, PartialEq, Debug, serde::Serialize, serde::Deserialize)]
pub enum Ev { Snap, Drop, Hand(usize), Throw(bool), Catch(usize, bool), Miss, Drops, Broken(usize), Juke, Spin, Stiff, Truck, Hit(usize), /** A man thrown down hits the ground. */ Slam(usize), Tackle(usize), Sack(usize), Fumble, Got(bool), Pick(usize), Step(f32), Open, Gone, Touchdown, Gain(i32, bool), Out, Over, Punt, Kick, Good(bool), Safety, Quarter(u32), Final, /** The team starts its dance. */ Dance, Whistle, Call, Timeout(usize), Flag }
#[derive(Clone, Copy, Debug, serde::Serialize, serde::Deserialize)]
pub enum Ball { Held(usize), Air { p: Vec3, v: Vec3, to: Option<usize>, by: usize, t: f32, tip: bool, deep: bool }, Loose { p: Vec3, v: Vec3, t: f32 }, Kicked { p: Vec3, v: Vec3 }, Dead(Vec3) }
#[derive(Clone, Copy, PartialEq, Debug, serde::Serialize, serde::Deserialize)]
pub enum Phase { /** Lined up. */ Set, Live, /** Whistle blown, seconds ago. */ Dead(f32), Over }
pub struct Guy { pub who: Player, pub look: Look, pub dress: Dress, pub off: bool, pub job: Job, pub skill: Skill, pub p: Vec2, pub v: Vec2, pub yaw: f32, /** Running one way and facing the other, back to the ball. */ pub back: bool, /** How fast he is turning. */ pub turning: f32, pub anim: Anim, pub hands: Hands, pub crouch: f32, pub bend: f32, pub route: Vec<Vec2>, pub leg: usize, pub foe: Option<usize>, pub lock: f32, pub beat: f32, pub trick: Option<(Act, f32)>, pub dive: Option<f32>, pub wait: f32, pub tried: bool, pub throw: Option<f32>, pub me: bool, pub tired: f32, /** Seconds into a jump. */ pub jump: Option<f32>, /** Has the ball under his arm. */ pub loaded: bool, /** A juke: the way he was going, with how fast, and the way he cuts. */ pub cut: (Vec2, Vec2), /** His feet are about to go. */ pub legs: bool, /** Knocked off his stride, 1 at worst. He is upright again when it is gone. */ pub reel: f32, /** How far he is bent over by it now, which takes a moment. */ pub bent: f32, /** On the other man's screen: whether he is on his feet. */ pub feet: Option<bool> }
/// Ways to catch a ball that comes from behind: turned right round to it, over the shoulder in full stride, side on, up in the air, with one hand, or laid out.
#[derive(Clone, Copy, PartialEq, Debug)] pub enum Way { Round, Over, Side, Up, One, Out, /** Scooped off his shoelaces. */ Low }
/// How hard the other side plays.
pub const HARD: [&str; 4] = ["Rookie", "Pro", "All-Pro", "Legend"];
pub struct Game { /** Going for two after a touchdown. */ pub two: bool, /** See `HARD`. */ pub hard: usize, /** How this one gets caught. */ pub way: Way, /** Whose hands it popped out of, this throw. */ pub juggled: Option<usize>, /** Who sits and who is tired, on each side. */ pub bench: [crate::subs::Bench; 2], /** How often the referees see something: 0 never. */ pub calls: f32, /** The flag on the field, if there is one. */ pub flag: Option<crate::flags::Flag>, /** How things stood at the snap. */ pub before: Option<crate::flags::Then>, /** Always a tight catch that he comes out of on his feet, to look at. */ pub steady: bool, /** A short kick, to get it back. */ pub onside: bool, /** He has tried to lift him once already. */ pub heaved: bool, /** The tackle button is held down, and which way it is being pulled. */ pub clutch: Option<Option<Tackle>>, /** Whose timeout it is, and for how long it has been. */ pub tout: Option<(usize, f32)>, /** What came off the clock between plays, and gets put back. */ pub ran_off: f32, /** One timeout to a down. */ pub rested: bool, /** How the next pass is thrown, and how the one in the air was. */ pub style: crate::throws::Pass, pub sent: crate::throws::Pass, /** Seconds since he last faked a throw. */ pub pumped: f32, /** About to hand it off. */ pub gives: bool, /** Up in the air with it and going to land off balance, but not go down. */ pub saves: Option<usize>, /** One move on one man, over and over, to look at. */ pub show: Option<Act>, /** How far up the field he got before he was stopped: the ball is put down there. */ pub got_to: Option<f32>, /** A stiff arm on someone: whose, on whom, for how long. */ pub arm: Option<Duel>, /** Jukes one after the other, and how long since the last. */ pub jukes: (i32, f32), /** The spot on defense he plays, 11 to 21, and what he plays of a whole team: 0 everything, 1 offense, 2 defense. */ pub spot: usize, pub half: u8, /** Men switched through just now, and how long ago. */ pub been: (Vec<usize>, f32), /** How long someone has been reaching down for a loose ball. */ pub scoop: f32, /** Seconds since the defense took the ball away on this play. */ pub turned: f32, /** Which outfit each side has on, away first. */ pub kits: [usize; 2], /** A kick that has to come next. */ pub must: Option<crate::kicks::Must>, /** The kick that is away. */ pub boot: Option<crate::kicks::Boot>, pub meter: Option<crate::kicks::Meter>, /** The most speed a man being tackled may have. */ pub most: f32, /** A catch at the edge, and one being looked at again. */ pub toes: Option<crate::review::Toes>, pub review: Option<crate::review::Review>, /** Where the ball is in whose hands, this moment. */ pub kept: Option<(usize, (Vec3, Quat))>, /** The catch drill. */ pub snag: bool, /** How the ball lies in the air or on the grass, and how it turns. */ pub turn: Quat, pub roll: Vec3, /** How badly a pass wobbles. */ pub wob: f32, /** The one where his legs are taken in the air. */ pub cuts: bool, /** The dives: 1 for a ball out of reach, 2 with it in his hands. */ pub lays: u8, /** The one up the sideline: a fight for the ball, a run, a hit. */ pub reel: bool, /** Who shook off the man he went up with, and lands on his feet. */ /** Turned over in the air with the ball and still going: up again if nobody touches him. */ pub rolls: Option<usize>, pub keeps: Option<usize>, /** Who is being thrown down, until he lands. */ pub slams: Option<usize>, pub flip: bool, /** The set piece where this defender takes it away. */ pub steal: Option<usize>, /** When the pass goes up in it. */ pub cue: f32, /** Whose ball it was when this play began. */ pub had: usize, /** How the man being played means to catch the ball in the air. */ pub grab_as: Option<Grab>, /** Seconds since he called for the ball. */ pub asked: Option<f32>, pub teams: [usize; 2], pub pts: [u32; 2], pub outs: [u32; 2], pub quarter: u32, pub clock: f32, pub length: f32, pub play_clock: f32, pub down: u32, /** Yards from the offense's own goal line, 0 to 100. */ pub at: f32, pub gain: f32, pub has: usize, pub guys: Vec<Guy>, pub ball: Ball, pub phase: Phase, /** The user's side: 0 away, 1 home. */ pub mine: usize, /** Playing as one man for the whole game. */ pub solo: Option<Player>, pub solo_look: Look, pub ctl: usize, pub play: &'static Play, pub cover: Cover, pub t: f32, pub ev: Vec<Ev>, pub say: String, pub stat: [u32; 5], /** Longest play, and points toward a grade. */ pub worth: f32, pub stop: bool, pub spin: f32, pub aim: f32, pub rng: u64, /** The other man at the controls, when two play each other. */ pub rival: Option<Box<crate::versus::Seat>>, /** The two who play, on the field for their sides: his look, where he plays, and the name on his back. */ pub stars: [Option<(Look, String, String)>; 2], /** On the other man's screen: where the ball is drawn. */ pub lain: Option<(Vec3, Quat)>, /** The team dancing after a touchdown. */ pub jig: Option<crate::party::Jig>, /** Where the kick is measured from, while he kicks. */ pub foot: Option<Vec2>, pub plan: Option<(usize, f32, Vec2, f32)>, pub stopped: bool, pub down_by: Option<usize>, pub start: f32, pub ran: bool, pub gone: bool, pub handed: bool, pub hurry: f32, pub caught: bool, pub thrown: bool, pub next: Option<(usize, f32, bool)>, pub stick: Vec2, pub auto: bool, pub opened: usize, /** Who has hold of whom, and how. */ pub grab: Vec<(usize, usize, Tackle)>, /** How high the ball comes down to be caught. */ pub high: f32, /** A set piece: he goes up between two men and comes down with it. */ pub moss: bool, /** One on one, for a look at one kind of tackle, and seconds into it. */ /** A ball just caught: by whom, how long ago, and where it was against his chest. */ pub got: Option<(usize, f32, Vec3, Quat)>, /** Seconds since the last man stopped moving after a play. */ pub calm: f32, pub drill: Option<(Tackle, f32)> }
impl Guy {
    pub fn up(&self) -> bool { if let Some(k) = self.feet { return k; } (!self.anim.loose() || self.jump.is_some()) && self.anim.rise.is_none() }
    /// How hard he can push off, in metres a second each second.
    pub fn grip(&self) -> f32 { (6.6 + 5.6 * self.skill.quick) * if self.loaded { 1.18 } else { 1.0 } * self.mass().powf(-0.34) * (1.0 - 0.45 * self.reel) }
    /// His weight, with pads, against a man of 215 pounds.
    pub fn mass(&self) -> f32 { (self.look.weight as f32 / 215.0).clamp(0.72, 1.75) }
    pub fn top(&self) -> f32 { (1.0 - 0.34 * self.reel) * self.skill.top * if self.loaded { 0.93 } else { 1.0 } * if self.beat > 0.0 { 0.55 } else { 1.0 } * (1.0 - 0.10 * self.tired) }
}
impl Game {
    pub fn new(teams: [usize; 2], mine: usize, length: f32, seed: u64, rig: &Rig) -> Game {
        let mut g = Game { two: false, rival: None, stars: [None, None], lain: None, jig: None, foot: None, hard: 1, way: Way::Round, juggled: None, bench: Default::default(), calls: 0.0, flag: None, before: None, steady: false, onside: false, heaved: false, clutch: None, tout: None, ran_off: 0.0, rested: false, style: crate::throws::Pass::Touch, sent: crate::throws::Pass::Touch, pumped: 9.0, gives: false, saves: None, show: None, got_to: None, arm: None, jukes: (0, 9.0), spot: 15, half: 0, been: (vec![], 9.0), scoop: 0.0, turned: 0.0, kits: [1, 0], must: None, boot: None, meter: None, most: 99.0, toes: None, review: None, snag: false, turn: Quat::IDENTITY, roll: Vec3::ZERO, wob: 0.03, cuts: false, lays: 0, reel: false, rolls: None, keeps: None, slams: None, flip: false, steal: None, cue: 0.7, had: 0, grab_as: None, asked: None, teams, pts: [0; 2], outs: [3; 2], quarter: 1, clock: length, length, play_clock: 25.0, down: 1, at: 35.0, gain: 10.0, has: 0, guys: vec![], ball: Ball::Dead(Vec3::ZERO), phase: Phase::Set, mine, solo: None, solo_look: Look::default(), ctl: 0, play: &PLAYS[0], cover: Cover::Three, t: 0.0, ev: vec![], say: String::new(), stat: [0; 5], worth: 0.0, stop: true, spin: 0.0, aim: 0.0, rng: seed | 1, plan: None, stopped: false, down_by: None, start: 0.0, ran: false, gone: false, handed: false, hurry: 0.0, caught: false, thrown: false, next: None, stick: Vec2::ZERO, auto: false, opened: 0, grab: vec![], high: 1.45, moss: false, kept: None, got: None, calm: 0.0, drill: None };
        g.has = (g.dice() < 0.5) as usize; g.opened = g.has; g.pick_plays(None); g.line_up(rig); g
    }
    /// A pass thrown and taken by the nearest man on defense, for a picture of the run back and a test of the chase. Gives who has it.
    pub fn stage_pick(&mut self, rig: &Rig, play: usize) -> Option<usize> {
        self.auto = true; self.pick_plays(Some(play)); self.line_up(rig); self.snap();
        for _ in 0..500 { self.tick(rig, 1.0 / 60.0); if self.phase != Phase::Live { return None; } if let (Ball::Air { t, tip: false, .. }, Some(q)) = (self.ball, self.plan) { if q.3 - t < 0.10 {
            let i = (11..22).filter(|k| self.guys[*k].up() && !self.guys[*k].anim.loose() && self.guys[*k].foe.is_none()).min_by(|a, b| self.guys[*a].p.distance(q.2).total_cmp(&self.guys[*b].p.distance(q.2)))?; self.ev.clear(); self.take(rig, i); self.ev.push(Ev::Pick(i)); return Some(i); } } } None
    }
    /// Changes what both sides have on.
    pub fn wear(&mut self, kits: [usize; 2]) { self.kits = kits; for i in 0..self.guys.len() { let g = &self.guys[i]; let side = if g.off { self.has } else { 1 - self.has }; self.guys[i].dress = dress(self.teams[side], kits[side], &g.look); } }
    pub fn dice(&mut self) -> f32 { self.rng ^= self.rng << 13; self.rng ^= self.rng >> 7; self.rng ^= self.rng << 17; (self.rng >> 40) as f32 / 16777216.0 }
    /// Which way the offense really goes on the field: the sides change every quarter.
    pub fn dir(&self) -> f32 { if (self.has == 1) ^ (self.quarter % 2 == 0) { 1.0 } else { -1.0 } }
    pub fn y(at: f32) -> f32 { (at - 50.0) * YD }
    pub fn los(&self) -> f32 { Self::y(self.at) }
    pub fn first(&self) -> f32 { Self::y((self.at + self.gain).min(100.0)) }
    pub fn on_offense(&self) -> bool { self.has == self.mine }
    /// Both teams choose. The user's choice, if he made one, stands.
    pub fn pick_plays(&mut self, mine: Option<usize>) {
        let r = self.dice(); let q = self.dice(); let late = self.quarter >= 4 && self.clock < 60.0; let behind = self.pts[1 - self.has] as i32 - self.pts[self.has] as i32;
        self.play = if self.down == 4 && !(late && behind > 0) && self.gain > if self.at > 55.0 { 1.0 } else { 0.0 } { if self.at >= 63.0 { &KICK } else { &PUNT } } else if late && !self.two && (1..=3).contains(&behind) && self.at > 65.0 && self.clock < 8.0 { &KICK } else { let run = if self.gain <= 2.5 { 0.62 } else if self.gain > 8.0 && self.down >= 3 { 0.12 } else { 0.42 }; let run = if late && behind > 0 { 0.0 } else if late { 0.9 } else { run }; { let l = codes(r < run); { let p = coded(l[((q * l.len() as f32) as usize).min(l.len() - 1)]); if p.name == "Hail Mary" && !(late && behind > 0 && self.at < 62.0) || p.name.contains("Fade") && self.at < 78.0 { &PLAYS[(q * 977.0) as usize % 8] } else { p } } } };
        if PASS.load(std::sync::atomic::Ordering::Relaxed) { self.play = &PLAYS[1]; }
        if let Some(m) = self.must { use crate::kicks::*; self.play = match m { Must::Kickoff => &KICKOFF, Must::Point => &POINT, Must::Punt => &PUNT, Must::Field => &KICK }; if m == Must::Kickoff && (self.has != self.mine || self.auto) && self.rival.is_none() { let d = self.dice(); self.onside = late_short(self.quarter, self.clock, behind) && d < 0.8; } }
        let r = self.dice(); self.cover = if self.at > 94.0 || self.gain < 1.5 { Cover::Goal } else if r < 0.19 { Cover::Two } else if r < 0.42 { Cover::Three } else if r < 0.62 { Cover::Man } else if r < 0.74 { Cover::Four } else if r < 0.86 { Cover::Under } else if r < 0.94 { Cover::Blitz } else { Cover::Nickel };
        if let Some(k) = mine { if self.on_offense() && self.must.is_some() {} else if self.on_offense() { self.play = coded(k); } else { self.cover = COVERS[k.min(COVERS.len() - 1)].2; } }
    }
    fn man(&self, side: usize, pos: &[&str], k: usize, used: &[(String, u32)]) -> Player {
        let l = &roster::everyone()[self.teams[side]]; let free = |p: &&Player| !used.contains(&(p.last.clone(), p.num));
        if side == self.mine { if let Some(me) = &self.solo { if k == 0 && me.pos == pos[0] && !used.contains(&(me.last.clone(), me.num)) { return me.clone(); } } }
        if let Some(p) = self.next_man(side, pos, used) { return p; } l.iter().filter(|p| !matches!(p.pos.as_str(), "K" | "P" | "LS" | "QB")).filter(free).next().unwrap_or(&l[0]).clone()
    }
    /// Puts everyone in their places for the chosen plays.
    pub fn line_up(&mut self, rig: &Rig) { self.foot = None; if self.jig.take().is_some() { self.lain = None; }
        let (y0, o, d) = (self.los(), self.has, 1 - self.has); let kicking = self.special(); let ko = self.play.kind == Kind::Kickoff; let mut used = [vec![], vec![]]; let mut list: Vec<(Player, bool, Job, Vec2, Vec<Vec2>)> = vec![];
        let ol = ["LT", "LG", "C", "RG", "RT"]; let set = self.play.set;
        for i in 0..5 { let p = if ko { self.man(o, [&["LB"][..], &["S"], &["LB"], &["TE"], &["CB"]][i], 1, &used[0]) } else { self.man(o, &[ol[i], ["RT", "RG", "LG", "LG", "LT"][i], "C", "LG", "RG"], 0, &used[0]) }; used[0].push((p.last.clone(), p.num)); list.push((p, true, Job::Line, vec2((i as f32 - 2.0) * 1.55, if i == 2 { -0.55 } else { -0.95 }), vec![])); }
        let p = self.man(o, if matches!(self.play.kind, Kind::Kick | Kind::Kickoff) { &["K"] } else if self.play.kind == Kind::Punt { &["P", "K"] } else { &["QB"] }, 0, &used[0]); used[0].push((p.last.clone(), p.num)); list.push((p, true, if kicking { Job::Kicker } else { Job::Quarter }, vec2(if self.play.kind == Kind::Kick { -1.6 } else { 0.0 }, if self.play.kind == Kind::Kick { -8.6 } else if kicking { -11.0 } else if self.play.gun { -4.9 } else { -1.45 }), vec![]));
        for i in 0..5 { let big = kicking && self.play.kind == Kind::Kick; let p = self.man(o, if big { &["LT", "TE", "RG", "DT"] } else if kicking { [&["CB", "WR"][..], &["CB", "WR"], &["LB"], &["LB", "TE"], &["S", "RB"]][i] } else { [&["WR"][..], &["WR"], &["WR", "TE"], &["TE", "WR"], &["RB", "TE"]][i] }, if i == 1 || i == 2 || kicking { 1 } else { 0 }, &used[0]); used[0].push((p.last.clone(), p.num)); let s = set[i]; let s = vec2(s.0, s.1); let run = matches!(self.play.kind, Kind::Run(_));
            list.push((p, true, if big { Job::Line } else if i == 4 && run { Job::Back } else if run || self.play.go[i].is_empty() { Job::Lead } else { Job::Route }, s, self.play.go[i].iter().map(|q| s + vec2(q.0, q.1)).collect())); }
        // --- the defense --- a man for each receiver, a zone for each deep man
        let c = self.cover; let rec = |i: usize| 6 + i; let sp = |i: usize| vec2(set[i].0, 0.0); let blitz = c == Cover::Blitz; let goal = c == Cover::Goal || kicking; let man = matches!(c, Cover::Man | Cover::Blitz | Cover::Goal | Cover::Under);
        let z = |x: f32, y: f32| Job::Zone(vec2(x, y)); let press = if man { 2.2 } else { 6.5 };
        let spots: [(&[&str], Vec2, Job); 11] = [(&["DE", "LB"], vec2(-4.5, 0.9), Job::Rush), (&["DT", "DE"], vec2(-1.3, 0.85), Job::Rush), (&["DT", "DE"], vec2(1.5, 0.85), Job::Rush), (&["DE", "LB"], vec2(4.9, 0.9), Job::Rush),
            (&["LB", "S"], vec2(-2.4, if goal { 2.6 } else { 4.6 }), match c { Cover::Blitz => Job::Rush, Cover::Man | Cover::Goal | Cover::Under => Job::Man(rec(4)), Cover::Two => z(-6.0, 8.0), Cover::Four => z(-7.0, 7.0), Cover::Nickel => z(0.0, 8.0), _ => z(-5.0, 7.0) }), (&["LB", "S"], vec2(2.6, if goal { 2.6 } else { 4.6 }), match c { Cover::Man | Cover::Goal | Cover::Blitz | Cover::Under => Job::Man(rec(3)), Cover::Two => z(6.0, 8.0), Cover::Four => z(7.0, 7.0), Cover::Nickel => z(9.0, 7.0), _ => z(5.0, 7.0) }),
            (&["CB"], sp(0) + vec2(1.0, press), match c { Cover::Two => z(-17.0, 6.0), Cover::Three | Cover::Nickel => z(-16.0, 20.0), Cover::Four => z(-17.0, 19.0), _ => Job::Man(rec(0)) }), (&["CB"], sp(1) + vec2(-1.0, press), match c { Cover::Two => z(17.0, 6.0), Cover::Three | Cover::Nickel => z(16.0, 20.0), Cover::Four => z(17.0, 19.0), _ => Job::Man(rec(1)) }), (&["CB", "S"], if c == Cover::Nickel { vec2(set[2].0.clamp(-7.5, 7.5), 2.2) } else { sp(2) + vec2(0.4, if man { 3.0 } else { 5.0 }) }, match c { Cover::Two => z(0.0, 12.0), Cover::Three => z(-13.0, 7.0), Cover::Four => z(0.0, 8.0), Cover::Nickel => Job::Rush, _ => Job::Man(rec(2)) }),
            (&["S", "CB"], if goal { vec2(-4.6, 4.8) } else if matches!(c, Cover::Two | Cover::Under | Cover::Four) { vec2(-9.0, 13.0) } else { vec2(0.0, 14.0) }, match c { Cover::Two | Cover::Under => z(-11.0, 20.0), Cover::Four => z(-6.0, 19.0), Cover::Three => z(0.0, 22.0), Cover::Goal => z(-3.0, 6.0), _ => z(0.0, 20.0) }), (&["S", "CB"], if goal { vec2(4.6, 4.8) } else if matches!(c, Cover::Two | Cover::Under | Cover::Four) { vec2(9.0, 13.0) } else { vec2(6.4, if blitz { 3.2 } else { 8.0 }) }, match c { Cover::Two | Cover::Under => z(11.0, 20.0), Cover::Four => z(6.0, 19.0), Cover::Nickel => z(-10.0, 7.0), Cover::Three => z(12.0, 7.0), Cover::Blitz => Job::Rush, Cover::Goal => z(3.0, 6.0), _ => z(4.0, 10.0) })];
        for (i, (pos, s, j)) in spots.into_iter().enumerate() { let back = kicking && self.play.kind != Kind::Kick; let mine = self.solo.as_ref().filter(|_| back && d == self.mine).map(|m| m.pos.clone()).filter(|p| matches!(p.as_str(), "WR" | "RB" | "CB" | "S")); let p = if back && i == 10 { match &mine { Some(m) => self.man(d, &[m.as_str()], 0, &used[1]), None => self.man(d, &["WR", "RB"], 1, &used[1]) } } else if ko { self.man(d, [&["TE", "LB"][..], &["LB"], &["LB"], &["TE"], &["S"], &["LB"], &["CB"], &["S"], &["RB"], &["RB", "WR"]][i], 1, &used[1]) } else { self.man(d, pos, back as usize, &used[1]) }; used[1].push((p.last.clone(), p.num)); let j = if kicking { Job::Rush } else { j }; list.push((p, false, j, s, vec![])); }
        let mut star = self.stars.clone(); self.guys = list.into_iter().map(|(mut who, off, job, s, route)| { let side = if off { o } else { d }; let own = if star[side].as_ref().is_some_and(|s| s.1 == who.pos) { star[side].take() } else { None }; if let Some(s) = &own { who.first.clear(); who.last = s.2.clone(); who.num = s.0.num; } let me = side == self.mine && self.solo.as_ref().is_some_and(|m| m.last == who.last && m.num == who.num && m.pos == who.pos); let look = if me { self.solo_look.clone() } else if let Some(s) = own { Look { first: String::new(), last: s.2, ..s.0 } } else { who.look() }; let at = |s: Vec2| vec2((s.x * YD).clamp(-HW + 0.8, HW - 0.8), y0 + s.y * YD); let p = at(s);
            let mut skill = Skill::of(&who); if me { if let Some(m) = &self.solo { skill = Skill::of(m); } } if self.hard != 1 && !me { skill.lift([-0.10, 0.0, 0.08, 0.15][self.hard.min(3)] * if side == self.mine { -0.35 } else { 1.0 }); }
            Guy { dress: dress(self.teams[side], self.kits[side], &look), look, off, job, skill, p, v: Vec2::ZERO, yaw: if off { std::f32::consts::PI } else { 0.0 }, back: false, turning: 0.0, anim: Anim::new(rig), hands: Hands::Ready, crouch: 0.0, bend: 0.0, route: route.into_iter().map(at).collect(), leg: 0, foe: None, lock: 0.0, beat: 0.0, trick: None, dive: None, wait: 0.0, tried: false, throw: None, me, tired: if me { 0.0 } else { (1.0 - self.breath(side, &who)) * 0.6 }, jump: None, reel: 0.0, bent: 0.0, loaded: false, cut: (Vec2::ZERO, Vec2::ZERO), legs: false, feet: None, who } }).collect();
        self.turned = 0.0; self.rolls = None; self.start = y0; self.ball = Ball::Dead(vec3(0.0, y0, 0.15)); self.phase = Phase::Set; self.t = 0.0; self.plan = None; self.stopped = false; self.down_by = None; self.grab.clear(); self.had = self.has; self.got = None; self.kept = None; self.grab_as = None; self.asked = None; self.calm = 0.0; self.start = y0; self.ran = false; self.gone = false; self.handed = false; self.caught = false; self.thrown = false; self.keeps = None; self.next = None; self.aim = 0.0; self.hurry = if self.cover == Cover::Blitz { 1.15 + self.dice() * 0.6 } else { 1.5 + self.dice() * 1.2 }; self.say.clear();
        self.ctl = self.guys.iter().position(|g| g.me).unwrap_or(if self.on_offense() { 5 } else { self.spot.clamp(11, 21) }); self.been = (vec![], 9.0);
        if self.rival.is_some() { self.trade(); self.ctl = if self.on_offense() { 5 } else { self.spot.clamp(11, 21) }; self.been = (vec![], 9.0); self.grab_as = None; self.asked = None; self.clutch = None; self.stick = Vec2::ZERO; self.trade(); }
        self.places(); for _ in 0..40 { self.bodies(rig, 1.0 / 60.0); }
    }
    /// The big game, four points down, nine seconds left, eleven yards to go: he goes up for it in the end zone, and so does the man covering him.
    pub fn stage_steal(&mut self, rig: &Rig) {
        self.has = 0; self.opened = 1; self.quarter = 4; self.pts = [23, 27]; self.down = 3; self.stage_moss(rig); self.at = 83.0; self.gain = 8.0; self.clock = 2.35; self.outs = [0, 1]; self.steal = Some(17); self.line_up(rig); self.auto = true; self.hurry = 99.0; self.guys[17].p.y = self.guys[6].p.y + 3.2; self.guys[17].p.x = self.guys[6].p.x + 1.0;
    }
    /// First and ten at the 28: the left receiver goes deep with two men on him, and the ball goes up.
    /// He is in the end zone with the ball and it counts.
    pub fn stage_party(&mut self, rig: &Rig) {
        self.at = 90.0; self.gain = 10.0; self.must = None; self.has = 1; self.play = &PLAYS[1]; self.line_up(rig); self.auto = true; self.snap(); self.t = 3.0; let g0 = crate::live::GOAL; for (i, x, y) in [(6, -3.0, 2.6), (7, 5.5, -2.0), (8, -9.0, -3.5), (9, 1.0, -5.5), (10, 9.0, 0.5), (17, -6.5, 0.2), (18, 3.0, 1.0), (20, -1.0, -1.5)] { let g = &mut self.guys[i]; g.p = vec2(x, g0 + y); g.v = vec2(0.0, 3.5); g.foe = None; g.yaw = yaw_of(vec2(0.0, 1.0)); g.anim.reset(rig); }
        self.ball = Ball::Held(6); self.guys[6].hands = Hands::Carry; for _ in 0..12 { self.bodies(rig, 1.0 / 60.0); } self.score_td(6); self.must = None;
    }
    pub fn stage_moss(&mut self, rig: &Rig) {
        self.at = 72.0; self.gain = 10.0; self.play = &PLAYS[1]; self.cover = Cover::Man; self.moss = true; self.line_up(rig); self.moss = true; self.auto = true; self.hurry = 99.0;
        let y0 = self.los(); let r = &mut self.guys[6]; r.p.x = -13.0 * YD; r.route = vec![vec2(-12.0 * YD, y0 + 12.0 * YD), vec2(-7.5 * YD, y0 + 38.0 * YD)]; self.guys[20].job = Job::Man(6); self.guys[20].p = vec2(-9.0 * YD, y0 + 9.0 * YD); self.guys[17].p = vec2(-13.0 * YD, y0 + 5.0 * YD); for k in 7..11 { let r = &mut self.guys[k]; let x = r.p.x.max(2.0 * YD); r.route = vec![vec2(x, y0 + 5.0 * YD), vec2(x + 6.0 * YD, y0 + 7.0 * YD)]; } for k in [18, 19, 21] { self.guys[k].job = Job::Zone(vec2(9.0 * YD, y0 + 9.0 * YD)); }
        for g in &mut self.guys { if g.job == Job::Rush { g.skill.top = 5.0; g.skill.strong = 0.4; } g.anim.reset(rig); } for _ in 0..40 { self.bodies(rig, 1.0 / 60.0); }
    }
    pub fn holder(&self) -> Option<usize> { if let Ball::Held(i) = self.ball { Some(i) } else { None } }
    /// Where the ball is.
    /// Where the ball is. In his hands it stays where they closed on it.
    pub fn spot(&self, rig: &Rig) -> (Vec3, Quat) { if let Some(l) = self.lain { return l; } if let (Some((i, at)), Ball::Held(h)) = (self.kept, self.ball) { if i == h { return at; } } self.lies(rig) }
    pub fn lies(&self, rig: &Rig) -> (Vec3, Quat) {
        let fly = |v: Vec3, s: f32| Quat::from_rotation_arc(Vec3::Z, v.normalize_or(Vec3::Y)) * Quat::from_rotation_z(s);
        match self.ball { Ball::Held(i) if self.got.is_some_and(|x| x.0 == i) => { let (_, t, from, turn) = self.got.unwrap(); let g = &self.guys[i]; let c = g.anim.pose.rot[rig.id.spine[2]]; let (b, q) = crate::app::tucked(rig, &g.anim, g.look.heft(), false);
                // From where it met his hands, with his hands, then in under the arm.
                let (l, r) = (g.anim.hand(rig, 0), g.anim.hand(rig, 1)); let both = 1.0 - ramp(l.0.distance(r.0), 0.30, 0.42); let palm = r.0 + r.1 * vec3(-0.075, -0.03, 0.0); let held = palm.lerp((l.0 + r.0) * 0.5 + c * vec3(0.0, -0.03, 0.03), both); let w = ramp(t, 0.16, 0.60);
                ((g.anim.pose.at[rig.id.spine[2]] + c * from).lerp(held, ramp(t, 0.0, 0.09)).lerp(b, w), (c * turn).slerp(q, w)) }
            Ball::Held(i) => { let g = &self.guys[i]; if matches!(g.hands, Hands::Hold) || g.throw.is_some() { let (a, _) = g.anim.hand(rig, 0); let (b, q) = g.anim.hand(rig, 1); let c = g.anim.pose.rot[rig.id.spine[2]]; if g.throw.is_some_and(|t| t > -0.22) { (b + q * vec3(-0.075, -0.03, 0.0), fly(way_of(g.yaw).extend(0.25), 0.0)) } else { ((a + b) * 0.5 + c * vec3(0.0, -0.07, 0.02), c * Quat::from_rotation_arc(Vec3::Z, vec3(0.75, -0.2, 0.55).normalize())) } } else { crate::app::tucked(rig, &g.anim, g.look.heft(), false) } }
            Ball::Air { p, v, tip, .. } => (p, if tip { self.turn } else { self.spiral(v) }), Ball::Loose { p, .. } => (p, self.turn), Ball::Kicked { p, .. } => (p, Quat::from_rotation_x(self.spin)), Ball::Dead(p) => (p, Quat::from_rotation_x(1.5708)) }
    }
    /// Nose along its flight, turning about its length, with a little wobble.
    pub fn spiral(&self, v: Vec3) -> Quat { let s = self.spin * 3.6; Quat::from_rotation_arc(Vec3::Z, v.normalize_or(Vec3::Y)) * Quat::from_rotation_z(s * 0.6) * Quat::from_rotation_x(self.wob) * Quat::from_rotation_z(s * 0.4) }
    /// Where a receiver will be this many seconds from now.
    pub fn ahead(&self, i: usize, t: f32) -> Vec2 { let g = &self.guys[i]; /* He needs time to reach his best, and gives some of it up at every turn. */ let best = g.top() * 0.93; let grip = g.grip(); let gap = (best - g.v.length()).max(0.0); /* A screen is thrown out in front, so he turns upfield with it. */ let set = crate::throws::screen(self.play).is_some(); let late = if set { 0.0 } else { (gap * gap / (1.9 * grip)).min(t * gap) }; let (mut p, mut leg, mut left) = (g.p, g.leg, t * best - late); let mut way = g.v.normalize_or(Vec2::Y); while left > 0.0 && leg < g.route.len() { let d = g.route[leg] - p; let l = d.length(); if l > 0.01 { let to = d / l; let dv = (to - way).length() * best; if !set { left = (left - dv * dv * 0.16 / grip).max(0.0); } way = to; } if l >= left { return p + way * left; } p = g.route[leg]; left -= l; leg += 1; } if Self::stays(&g.route) { p } else { p + way * left } }
    /// Whether he turns and waits at the end of his route.
    fn stays(r: &[Vec2]) -> bool { r.len() >= 2 && r[r.len() - 1].y < r[r.len() - 2].y }
    pub fn near(&self, p: Vec2, off: bool) -> (usize, f32) { self.guys.iter().enumerate().filter(|(_, g)| g.off == off && g.up()).map(|(i, g)| (i, g.p.distance(p))).min_by(|a, b| a.1.total_cmp(&b.1)).unwrap_or((0, 99.0)) }
    pub fn openness(&self, i: usize) -> f32 { let t = (self.guys[i].p.distance(self.guys[5].p) / 20.0).min(1.6) + 0.35; let at = self.ahead(i, t); self.guys.iter().filter(|g| !g.off && g.up()).map(|g| (g.p + g.v * t * 0.6).distance(at)).fold(12.0, f32::min) }
    /// Whether he may take this man over: his own side, when the whole team is his to play.
    pub fn can_be(&self, i: usize) -> bool { self.solo.is_none() && i < self.guys.len() && i != self.ctl && !self.special() && if self.on_offense() { self.turned > 0.0 && self.guys[i].off } else { !self.guys[i].off && self.turned == 0.0 } }
    /// Chosen before the snap, he keeps that spot from play to play.
    fn be(&mut self, i: usize) { if self.can_be(i) && (11..22).contains(&i) { self.ctl = i; self.spot = i; } }
    /// What the man at this spot is called.
    pub fn call(&self, i: usize) -> &'static str { ["LEFT END", "TACKLE", "TACKLE", "RIGHT END", "LINEBACKER", "LINEBACKER", "CORNER", "CORNER", "SLOT CORNER", "SAFETY", "SAFETY"].get(i.wrapping_sub(11)).copied().unwrap_or("") }
    pub fn act(&mut self, a: Act) {
        let c = self.ctl; if self.phase == Phase::Set { if let Act::Switch = a { let k = self.ctl; self.be(if k >= 21 || k < 11 { 11 } else { k + 1 }); return; } if let Act::Be(i) = a { self.be(i); return; } if matches!(a, Act::Snap | Act::Kick) { if self.my_kick() { self.press(); } else { self.snap(); } } return; } /* Going at him after the whistle. */ if let (Phase::Dead(t), Act::Hit | Act::Tackle | Act::Dive) = (self.phase, a) { if t < 1.4 && c < self.guys.len() && !self.guys[c].off { if let Some(h) = self.holder().filter(|h| self.guys[*h].off && self.guys[*h].p.distance(self.guys[c].p) < 2.4 && self.down_by != Some(c)) { self.flag(crate::flags::Foul::Late, c, Some(h), 1.0); } } } if self.phase != Phase::Live || c >= self.guys.len() { return; }
        match a {
            Act::Throw(i, hard) => { if !self.thrown && !self.ran && self.holder() == Some(5) && self.guys[5].off && self.guys[5].p.y < self.start + 0.6 && i < 11 { let how = if hard { crate::throws::Pass::Bullet } else { self.style }; self.wind(i, how); } }
            Act::Tackle if self.grab.iter().any(|g| g.0 == c) => self.squeeze(c),
            Act::Style => self.style = self.style.next(),
            Act::Pump => self.pump(),
            Act::Give => self.give(),
            Act::Away => if !self.thrown && self.holder() == Some(5) && self.guys[5].p.x.abs() > 1.0 { let x = self.guys[5].p.x.signum() * (HW + 4.0); self.plan = Some((99, 20.0, vec2(x, self.guys[5].p.y + 16.0), 0.0)); self.guys[5].throw = Some(-0.30); self.thrown = true; self.thrown_away(); }
            Act::Switch => { let side = self.guys[c].off; if self.boot.is_some_and(|b| b.held) && !self.guys[c].me || self.solo.is_none() && (!self.on_offense() || self.turned > 0.0) { let b = self.carry_at(); let old = self.ctl; if self.been.1 > 1.6 { self.been.0.clear(); } self.been.0.push(old); let n = self.guys.iter().filter(|g| g.off == side && g.up()).count(); if self.been.0.len() >= n { self.been.0 = vec![old]; } /* Pressed again soon, it goes on to the next one, so it reaches every man. */ let been = self.been.0.clone(); if let Some(i) = self.guys.iter().enumerate().filter(|(i, g)| g.off == side && g.up() && !been.contains(i)).min_by(|a, b2| a.1.p.distance(b).total_cmp(&b2.1.p.distance(b))).map(|x| x.0) { self.ctl = i; self.been.1 = 0.0; } } }
            Act::Be(i) => if self.can_be(i) && self.guys[i].up() { self.ctl = i; self.been = (vec![], 9.0); },
            Act::Kick => {}
            Act::Fair => self.wave(),
            Act::Call => if self.can_call() { self.asked = Some(0.0); self.ev.push(Ev::Call); }
            Act::Catch(k) => if self.grab_as.is_none() && self.can_catch() { self.grab_as = Some(k); if k == Grab::High { self.high_point(c); } }
            a => { let has = self.holder() == Some(c); let g = &mut self.guys[c]; if !g.up() || g.trick.is_some() { return; } if g.foe.is_some() { if matches!(a, Act::Juke(_) | Act::Spin | Act::Hit | Act::Tackle) { g.lock -= if matches!(a, Act::Hit | Act::Tackle) { 1.1 } else { 0.75 }; g.trick = Some((a, 0.0)); } return; } if matches!(a, Act::Juke(_) | Act::Spin | Act::Stiff | Act::Truck) && !has { return; } self.trick(c, a); }
        }
    }
    /// He is out on a route and the passer still has it.
    pub fn can_call(&self) -> bool { let c = self.ctl; self.phase == Phase::Live && self.play.kind == Kind::Pass && !self.thrown && !self.ran && self.holder() == Some(5) && (6..11).contains(&c) && self.guys[c].up() && self.asked.is_none_or(|t| t > 1.5) }
    /// The ball is in the air and close enough, in time and distance, to go and get.
    pub fn can_catch(&self) -> bool {
        let (Ball::Air { t, to, .. }, Some(q)) = (self.ball, self.plan) else { return false }; let c = self.ctl; let Some(g) = self.guys.get(c) else { return false }; let left = q.3 - t;
        self.phase == Phase::Live && g.up() && c != 5 && (!g.off || to == Some(c)) && left < 1.15 && left > 0.0 && g.p.distance(q.2) < g.top() * left + 2.6
    }
    /// Goes up to meet it on its way down, before anyone waiting underneath can.
    fn high_point(&mut self, i: usize) {
        let (Ball::Air { p, v, t, .. }, Some(q)) = (self.ball, self.plan) else { return }; let want = 2.55; if p.z < want && v.z <= 0.0 || self.high > want { return; }
        let s = (v.z + (v.z * v.z + 2.0 * 9.81 * (p.z - want)).max(0.0).sqrt()) / 9.81; let at = p.truncate() + v.truncate() * s; let g = &self.guys[i];
        if s > 0.36 && at.distance(g.p) < g.top() * s + 0.5 { self.plan = Some((q.0, q.1, at, t + s)); self.high = if self.steal.is_some() { 1.55 } else { want }; }
    }
    /// The way to where he and the man with the ball meet, and how far off he is now.
    pub fn prey_of(&self, i: usize) -> Option<(Vec2, f32)> {
        let h = self.holder().filter(|h| self.guys[*h].off != self.guys[i].off && self.guys[*h].up())?; let (me, c, cv) = (self.guys[i].p, self.guys[h].p, self.guys[h].v); let top = self.guys[i].top().max(4.0); let mut t = 0.0; for _ in 0..5 { t = ((c + cv * t).distance(me) / top).min(1.2); } let d = (c + cv * t * 0.95 - me).normalize_or((c - me).normalize_or(Vec2::NEG_Y)); Some((d, c.distance(me)))
    }
    /// How much a thumb is helped to the man with the ball.
    pub fn help(&self) -> f32 { [1.0, 0.85, 0.65, 0.45][self.hard.min(3)] }
    fn trick(&mut self, i: usize, a: Act) {
        let at = if self.user(i) && matches!(a, Act::Hit | Act::Tackle | Act::Dive) { self.prey_of(i).filter(|x| x.1 < 5.0) } else { None }; let g = &mut self.guys[i]; let f = at.map_or(g.v.normalize_or(way_of(g.yaw)), |x| x.0); g.trick = Some((a, 0.0));
        let spin = if a == Act::Spin { /* Round the outside of whoever is nearest, or the way he is already turning. */ let me = g.p; let left = f.perp(); let (k, l) = self.near(me, !self.guys[i].off); if l < 5.0 { if (self.guys[k].p - me).dot(left) > 0.0 { -left } else { left } } else if self.stick.dot(left) < 0.0 { -left } else { left } } else { Vec2::ZERO }; let g = &mut self.guys[i];
        match a { Act::Spin => { g.cut = (f * g.v.length().max(3.0), spin); g.anim.shove(spin * 1.6); self.ev.push(Ev::Spin); } Act::Juke(s) => { let r = vec2(f.y, -f.x) * s.signum(); g.cut = (f * g.v.length().max(3.0), r); g.anim.shove(-r * 2.6); self.ev.push(Ev::Juke); } Act::Stiff => self.ev.push(Ev::Stiff), Act::Truck => {} Act::Dive => { g.dive = Some(0.0); g.v = f * g.v.length().max(4.5) * 1.05; } Act::Hit => { g.v = f * (g.v.length() + 3.2).clamp(6.0, 11.5); } Act::Tackle => { g.v += f * 2.0; } _ => {} }
    }
    pub fn carry_at(&self) -> Vec2 { match self.ball { Ball::Held(i) => self.guys[i].p, Ball::Air { p, .. } | Ball::Loose { p, .. } | Ball::Kicked { p, .. } => p.truncate(), Ball::Dead(p) => p.truncate() } }
    pub fn snap(&mut self) { if self.calls > 0.0 { self.flag = None; self.note(); if self.too_soon() { return; } } self.tout = None; self.heaved = false; self.clutch = None; self.rested = false; self.ran_off = 0.0; self.pumped = 9.0; self.gives = false; self.saves = None; self.arm = None; self.got_to = None; self.jukes = (0, 9.0); self.phase = Phase::Live; self.t = 0.0; self.ball = if self.special() { self.ball } else { Ball::Held(5) }; if self.play.kind != Kind::Kickoff { self.ev.push(Ev::Snap); } for i in 0..self.guys.len() { let r = self.dice(); self.guys[i].wait = if self.guys[i].off { 0.0 } else { 0.10 + r * 0.16 }; } if self.play.kind == Kind::Pass { self.ev.push(Ev::Drop); } }
    fn wind(&mut self, i: usize, how: crate::throws::Pass) {
        use crate::throws::Pass; let how = if how == Pass::Shovel && self.guys[i].p.distance(self.guys[5].p) > 9.5 { Pass::Touch } else { how }; let hard = how == Pass::Bullet; self.sent = how;
        let from = self.guys[5].p; let lead = if how == Pass::Shovel { 0.12 } else { 0.30 }; let mut t = 0.8; let mut to = self.guys[i].p; let mut d = 0.0; for _ in 0..6 { to = self.ahead(i, t + lead); if !self.moss { to = vec2(to.x.clamp(0.7 - HW, HW - 0.7), to.y.min(59.0 * YD)); } d = from.distance(to); let s = how.flight(d).0; t = (d / s).max(0.28); }
        // Up high where only one man can get it, if he is covered deep.
        let tight = how == Pass::Touch && d > 20.0 && (self.moss || self.dice() < 0.22) && self.near(self.guys[i].p, false).1 < 2.6; self.high = if tight { 2.52 } else { how.flight(d).1 }; if tight { t = t.max(d / 17.5); to = self.ahead(i, t + lead); if self.moss { to.y = to.y.min(57.0 * YD); } } if self.steal.is_some() { self.high = 1.55; to.y = to.y.min(55.8 * YD); }
        // Covered by the sideline: out where only his man can get it, if he keeps his feet in.
        let edge = how != Pass::Lob && how != Pass::Shovel && !self.moss && self.steal.is_none() && d > 7.0 && to.x.abs() > HW - 4.5 && self.near(self.guys[i].p, false).1 < 3.2 && self.dice() < 0.65; if edge { to.x = to.x.signum() * (HW + 0.10); }
        // Behind him and outside, or a step farther than he would like: where the man on him isn't.
        if !self.moss { let v = self.guys[i].v; match how { Pass::Back => { to -= v.normalize_or_zero() * 1.7; to.x += to.x.signum() * 0.45; } Pass::Lob if v.length() > 4.0 => to += v.normalize_or_zero() * 0.7, _ => {} } to.x = to.x.clamp(-HW - 0.10, HW + 0.10); }
        // Off target by how far, how rushed, and how good he is.
        let q = &self.guys[5]; let rush = self.near(q.p, false).1; let off = (1.02 - q.skill.arm) * (0.25 + d * 0.045) * if rush < 2.0 { 1.9 } else { 1.0 } * match how { Pass::Bullet => 1.15, Pass::Lob => 0.95, Pass::Shovel => 0.4, _ => 1.0 } * (1.0 + q.v.length() * 0.05); let (a, b) = (self.dice() * 6.283, self.dice().sqrt()); if !self.moss { to += Vec2::from_angle(a) * off * b * if edge { 0.8 } else { 1.5 }; }
        self.plan = Some((i, d / t, to, t)); self.guys[5].throw = Some(-lead); self.thrown = true;
    }
}

/// How much the air slows a thrown ball, a second.
const DRAG: f32 = 0.11;
const PULL: Vec3 = Vec3::new(0.0, 0.0, 9.81 / DRAG);
/// Where a ball in the air is after this long, and how fast it goes.
pub fn sail(p: Vec3, v: Vec3, t: f32) -> (Vec3, Vec3) { let e = (-DRAG * t).exp(); (p + (v + PULL) * ((1.0 - e) / DRAG) - PULL * t, (v + PULL) * e - PULL) }
/// How it has to leave the hand to be there by then.
pub fn loft(p: Vec3, to: Vec3, t: f32) -> Vec3 { let e = (-DRAG * t).exp(); (to - p + PULL * t) * (DRAG / (1.0 - e)) - PULL }
/// A football on the grass: long, so it hops whichever way its point sends it, then rolls and lies down.
pub fn bounce(mut p: Vec3, mut v: Vec3, turn: &mut Quat, roll: &mut Vec3, dt: f32) -> (Vec3, Vec3) {
    const A: f32 = 0.140; const B: f32 = 0.086; let n = (dt * 300.0).ceil().max(1.0) as usize; let h = dt / n as f32; let (ia, ib) = (0.55 * B * B, 0.30 * (A * A + B * B));
    for _ in 0..n { v.z -= 9.81 * h; p += v * h; let u = *turn * Vec3::Z; let inv = |x: Vec3| { let a = u * x.dot(u); a / ia + (x - a) / ib };
        let m = u * (A * A - B * B) * u.z + Vec3::Z * B * B; let far = m.z.sqrt(); let r = -m / far;
        if p.z < far { p.z = far; let c = v + roll.cross(r); if c.z < 0.0 { let k = 1.0 + inv(r.cross(Vec3::Z)).cross(r).z; let j = -c.z * (1.0 + if c.z < -0.8 { 0.58 } else { 0.0 }) / k; let s = c.with_z(0.0); let d = s.normalize_or_zero(); let q = (s.length() / (1.0 + inv(r.cross(d)).cross(r).dot(d))).min(0.55 * j); let i = Vec3::Z * j - d * q; v += i; *roll += inv(r.cross(i)); }
            v = (v * vec3(1.0 - 0.9 * h, 1.0 - 0.9 * h, 1.0)).clamp_length_max(40.0); *roll *= 1.0 - 2.2 * h; }
        *roll = roll.clamp_length_max(70.0); *turn = (Quat::from_scaled_axis(*roll * h) * *turn).normalize(); }
    (p, v)
}

/// Behind with hardly any time left: kicking it deep won't do.
fn late_short(quarter: u32, clock: f32, behind: i32) -> bool { quarter == 4 && (behind > 0 && clock < 100.0 || behind > 8 && clock < 210.0) }

#[cfg(test)]
mod duels {
    use super::*;
    /// Fending a man off and running him over: he is on his feet through all of it, the hand is on him, nothing jumps, and most of the time he ends up on the ground.
    #[test]
    fn both_men_act() {
        let rig = Rig::load(); for a in [Act::Stiff, Act::Truck] { let (mut met, mut fell, mut won) = (0, 0, 0); let mut gap = 0.0f32; let mut fast = 0.0f32; for s in 0..24u64 {
            let mut g = Game::new([10, 11], 1, 180.0, 0x9E37_79B9_7F4A_7C15u64.wrapping_mul(s + 3), &rig); g.stage_drill(&rig, Tackle::Wrap); g.show = Some(a); g.guys[16].p = vec2(if a == Act::Stiff { 1.6 } else { 0.2 }, 11.0); let mut on = 0.0; let mut down = false; let mut was: Option<Vec3> = None;
            for _ in 0..200 { g.tick_drill(&rig, 1.0 / 60.0); if let Some(u) = g.arm { on += 1.0 / 60.0; assert!(!g.guys[16].anim.loose()); let p = &g.guys[16].anim.pose.at; let c = p[rig.id.spine[2]]; if let Some(w) = was { fast = fast.max(c.distance(w) * 60.0); } was = Some(c);
                if !u.truck && u.gone.is_none() && u.t > 0.20 && u.t < HELD - 0.02 { gap = gap.max(g.guys[10].anim.pose.at[rig.id.hand[0]].distance(c.lerp(p[rig.id.neck], 0.45))); } } else if on > 0.0 && g.guys[16].anim.doll.as_ref().is_some_and(|d| d.p[0].z < 0.45 && d.p[3].z < 0.70) { down = true; } }
            if on > 0.0 { met += 1; if down { fell += 1; } if g.guys[10].up() { won += 1; } assert!(on > 0.25, "{a:?} over in {on}"); } }
        println!("{a:?}: met {met} of 24, down {fell}, runner kept going {won}, hand off his chest {gap:.3} m, fastest {fast:.1} m/s"); assert!(met >= 8 && fell * 2 > met && won * 10 >= met * 8 && gap < 0.42 && fast < 14.0); }
    }
}
