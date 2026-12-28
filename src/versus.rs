//! Two people, one game. One device plays it out; the other steers his men in it and is told what happens, twenty times a second.
//! It all goes through a room on the server in server/.
use crate::{app::App, body::*, book::*, game::Match, look::{dress, Look}, play::*, roster::Player};
use ewebsock::{WsEvent, WsMessage};
use glam::{vec2, vec3, Quat, Vec2, Vec3};
use serde::{Deserialize, Serialize};
use std::collections::VecDeque;

/// One man at the controls: his side and what he is doing with it. The game always holds one of them itself, and trades with this one.
#[derive(Clone, Debug)] pub struct Seat { pub mine: usize, pub ctl: usize, pub stick: Vec2, pub spot: usize, pub been: (Vec<usize>, f32), pub grab_as: Option<Grab>, pub asked: Option<f32>, pub clutch: Option<Option<Tackle>>, /** The side of the man whose device this is. */ pub home: usize }
impl Game {
    /// Someone takes the other side.
    pub fn join(&mut self) { self.rival = Some(Box::new(Seat { mine: 1 - self.mine, ctl: if self.on_offense() { 15 } else { 5 }, stick: Vec2::ZERO, spot: 15, been: (vec![], 9.0), grab_as: None, asked: None, clutch: None, home: self.mine })); }
    pub fn trade(&mut self) { use std::mem::swap; let Some(mut r) = self.rival.take() else { return }; swap(&mut self.mine, &mut r.mine); swap(&mut self.ctl, &mut r.ctl); swap(&mut self.stick, &mut r.stick); swap(&mut self.spot, &mut r.spot); swap(&mut self.been, &mut r.been); swap(&mut self.grab_as, &mut r.grab_as); swap(&mut self.asked, &mut r.asked); swap(&mut self.clutch, &mut r.clutch); self.rival = Some(r); }
    /// From here on it is this side that is asked about.
    pub fn seat_for(&mut self, side: usize) { if self.rival.is_some() && self.mine != side { self.trade(); } }
    pub fn side_of(&self, i: usize) -> usize { if self.guys[i].off { self.has } else { 1 - self.has } }
    pub fn seat_of(&mut self, i: usize) { if self.rival.is_some() { let s = self.side_of(i); self.seat_for(s); } }
    pub fn seat_home(&mut self) { if let Some(h) = self.rival.as_ref().map(|r| r.home) { self.seat_for(h); } }
    /// Whether someone steers this man.
    pub fn user(&self, i: usize) -> bool { !self.auto && (i == self.ctl || self.rival.as_ref().is_some_and(|r| r.ctl == i)) }
    pub fn stick_of(&self, i: usize) -> Vec2 { match &self.rival { Some(r) if r.ctl == i && self.ctl != i => r.stick, _ => self.stick } }
    /// The other man does something.
    pub fn theirs<T>(&mut self, f: impl FnOnce(&mut Game) -> T) -> T { self.seat_home(); self.trade(); let r = f(self); self.trade(); r }
}

/// A play as it is sent: the other side may not have it in its book.
#[derive(Clone, PartialEq, Debug, Serialize, Deserialize)] pub struct Drawn { name: String, kind: Kind, gun: bool, set: [(f32, f32); 5], go: Vec<Vec<(f32, f32)>> }
impl Drawn {
    pub fn of(p: &Play) -> Drawn { Drawn { name: p.name.into(), kind: p.kind, gun: p.gun, set: p.set, go: p.go.iter().map(|l| l.to_vec()).collect() } }
    /// Each is made once and kept, as plays are everywhere else in the game.
    pub fn play(&self) -> Option<&'static Play> {
        static MADE: std::sync::Mutex<Vec<&'static Play>> = std::sync::Mutex::new(vec![]); let fine = |q: &(f32, f32)| q.0.abs() < 60.0 && q.1.abs() < 120.0;
        if self.name.chars().count() > 40 || self.go.len() != 5 || !self.set.iter().all(fine) || !self.go.iter().all(|l| l.len() < 24 && l.iter().all(fine)) || matches!(self.kind, Kind::Run(x) if !(x.abs() < 40.0)) { return None; }
        for p in [&crate::kicks::KICKOFF, &crate::kicks::POINT, coded(100), coded(101)] { if p.name == self.name && p.kind == self.kind { return Some(p); } } if matches!(self.kind, Kind::Punt | Kind::Kick | Kind::Kickoff) { return None; }
        let mut l = MADE.lock().unwrap(); if let Some(p) = l.iter().find(|p| Drawn::of(p) == *self) { return Some(p); } if l.len() > 400 { return None; }
        let name: &'static str = Box::leak(self.name.clone().into_boxed_str()); let go = std::array::from_fn(|i| -> &'static [(f32, f32)] { Box::leak(self.go[i].clone().into_boxed_slice()) }); let p: &'static Play = Box::leak(Box::new(Play { name, kind: self.kind, gun: self.gun, set: self.set, go })); l.push(p); Some(p)
    }
}
#[derive(Clone, Debug, Serialize, Deserialize)] pub enum Msg {
    /// Which game he has, and his team.
    Hello { ver: String, team: u16, look: Box<Look>, pos: String }, /** Kits, seed. The one who made the room is the home side. */ Start { kits: [u8; 2], teams: [u16; 2] },
    /// Everyone on the field, whenever that changes.
    Men { n: u32, play: Drawn, cover: Cover, men: Vec<(Player, Look, bool)>, routes: Vec<Vec<Vec2>> },
    Now(Box<Now>), Do { acts: Vec<Act>, stick: [i8; 2], clutch: Option<Option<Tackle>> }, Pick(Drawn), Guard(Cover), Rest, Short, Bye, /** Where the needles of the kick were when he pressed. */ Boot(f32, f32), /** One point or two after a touchdown. */ Two, /** The box score, after each play. */ Stats(Box<crate::stats::Sheet>),
}
#[derive(Clone, Debug, Serialize, Deserialize)] struct Body { p: [i16; 2], v: [i8; 2], yaw: i16, up: bool, loaded: bool, hips: [i16; 3], bones: Vec<u32>, /** Only for the men round the ball. */ fingers: Vec<u32> }
#[derive(Clone, Debug, Serialize, Deserialize)] pub struct Now { n: u32, at: f32, phase: Phase, ball: Ball, lies: (Vec3, u32), plan: Option<(usize, f32, Vec2, f32)>, pts: [u32; 2], outs: [u32; 2], quarter: u32, clock: f32, play_clock: f32, down: u32, yard: f32, gain: f32, has: usize, had: usize, start: f32, t: f32, turned: f32, flags: u16, style: crate::throws::Pass, high: f32, boot: Option<crate::kicks::Boot>, meter: Option<crate::kicks::Meter>, must: Option<crate::kicks::Must>, tout: Option<(usize, f32)>, next: Option<(usize, f32, bool)>, say: String, ctl: usize, grab_as: Option<Grab>, asked: Option<f32>, grab: Vec<(usize, usize, Tackle)>, down_by: Option<usize>, men: Vec<Body>, ev: Vec<Ev> }

/// A turn in four bytes: the three smaller parts, and which one was left out.
fn small(q: Quat) -> u32 { let a = q.normalize().to_array(); let k = (0..4).max_by(|x, y| a[*x].abs().total_cmp(&a[*y].abs())).unwrap(); let s = a[k].signum(); let mut o = (k as u32) << 30; let mut j = 0; for (i, x) in a.iter().enumerate() { if i != k { o |= (((x * s / std::f32::consts::FRAC_1_SQRT_2 * 0.5 + 0.5).clamp(0.0, 1.0) * 1023.0).round() as u32) << (20 - 10 * j); j += 1; } } o }
fn large(o: u32) -> Quat { let k = (o >> 30) as usize; let mut a = [0.0; 4]; let mut j = 0; let mut left = 1.0f32; for (i, x) in a.iter_mut().enumerate() { if i != k { *x = (((o >> (20 - 10 * j)) & 1023) as f32 / 1023.0 - 0.5) * 2.0 * std::f32::consts::FRAC_1_SQRT_2; left -= *x * *x; j += 1; } } a[k] = left.max(0.0).sqrt(); Quat::from_array(a).normalize() }
fn cm(x: f32, k: f32) -> i16 { (x * k).clamp(-32000.0, 32000.0) as i16 }
/// Which bones are fingers, the rest, and how fingers lie when nobody says.
struct Bones { main: Vec<usize>, fingers: Vec<usize>, rest: Vec<Quat> }
fn bones(rig: &Rig) -> &'static Bones { static B: std::sync::OnceLock<Bones> = std::sync::OnceLock::new(); B.get_or_init(|| { let f: Vec<usize> = { let mut l: Vec<usize> = rig.id.fingers.iter().map(|x| x.0).collect(); l.sort(); l.dedup(); l }; let mut a = Anim::new(rig); a.tick(rig, &Drive::default(), 0.016); let rest = f.iter().map(|i| a.pose.rot[rig.bones[*i].up].inverse() * a.pose.rot[*i]).collect(); Bones { main: (0..NB).filter(|i| !f.contains(i)).collect(), fingers: f, rest } }) }

/// What goes on his back: who he is online.
fn back(s: &str) -> String { let s: String = s.chars().map(|c| if c == '_' { '-' } else { c }).take(12).collect(); if s.is_empty() { "Player".into() } else { s } }

/// The line to the other device, and what came over it.
pub struct Line { /** How much of the box score he has. */ counted: u32, tx: ewebsock::WsSender, rx: ewebsock::WsReceiver, pub host: bool, pub other: crate::online::Face, /** Both are in the room. */ pub met: bool, pub sent: bool, their: Option<u16>, inbox: VecDeque<Msg>, pub over: Option<String>, heard: f64, clock: f64, due: f64,
    /** The line-up last sent or shown, and how many there have been. */ n: u32, seen: Vec<(String, u32)>, was: Option<(&'static Play, Cover, f32)>, /** Who has chosen for this down: the one here, the other. */ pub called: [bool; 2], evs: Vec<Ev>, acts: Vec<Act>, last: ([i8; 2], Option<Option<Tackle>>),
    /** What is still to be shown, and the time it is there. */ film: VecDeque<Now>, now: Option<Now>, show: f64, pub picked: bool, /** Bytes sent. */ pub sum: usize, /** For checking: who plays by himself, and where he goes. */ pub drive: Option<Vec2>, /** Any, friend, ranked or server. */ pub kind: String, /** The end was reported, and what it did for him. */ told: bool, paid: Option<Paid>, sure: bool }
#[derive(Clone, Copy, Default, Debug, Deserialize)] #[serde(default)] pub struct Paid { pub won: f32, pub was: u32, pub rp: u32, pub coins: u32 }
impl Line {
    pub fn open(url: &str, host: bool) -> Result<Line, String> { let (tx, rx) = ewebsock::connect(url, ewebsock::Options::default())?; Ok(Line { counted: 0, tx, rx, host, other: Default::default(), met: false, sent: false, their: None, inbox: VecDeque::new(), over: None, heard: 0.0, clock: 0.0, due: 0.0, n: 0, seen: vec![], was: None, called: [false; 2], evs: vec![], acts: vec![], last: ([0; 2], None), film: VecDeque::new(), now: None, show: 0.0, picked: false, sum: 0, drive: None, kind: String::new(), told: false, paid: None, sure: false }) }
    pub fn send(&mut self, m: &Msg) { if let Ok(b) = postcard::to_stdvec(m) { self.sum += b.len(); self.tx.send(WsMessage::Binary(b)); } }
    fn hear(&mut self, dt: f64) {
        self.clock += dt; while let Some(e) = self.rx.try_recv() { match e {
            WsEvent::Message(WsMessage::Binary(b)) => { self.heard = self.clock; if let Ok(m) = postcard::from_bytes::<Msg>(&b) { if self.inbox.len() < 400 { self.inbox.push_back(m); } } }
            WsEvent::Message(WsMessage::Text(s)) => { let v: serde_json::Value = serde_json::from_str(&s).unwrap_or_default(); if v["start"] == true { self.met = true; self.heard = self.clock; self.host = v["host"] == true; self.other = serde_json::from_value(v["other"].clone()).unwrap_or_default(); } if let Some(k) = v["kind"].as_str() { self.kind = k.into(); } if let Ok(p) = serde_json::from_value::<Paid>(v["paid"].clone()) { self.paid = Some(p); } if v["left"] == true { self.over.get_or_insert_with(|| "left".into()); } if let Some(s) = v["no"].as_str() { self.over.get_or_insert_with(|| s.into()); } }
            WsEvent::Closed => { self.over.get_or_insert_with(|| "lost".into()); } WsEvent::Error(_) => { self.over.get_or_insert_with(|| if self.met { "lost".into() } else { "No connection. Try again in a moment.".into() }); } _ => {} } }
    }
    /// How long nothing has come from the other side.
    pub fn quiet(&self) -> f64 { self.clock - self.heard }
}
impl Drop for Line { fn drop(&mut self) { self.send(&Msg::Bye); self.tx.close(); } }

impl Match {
    /// What the buttons do: here, or on the device where the game is.
    pub fn act(&mut self, a: Act) { if let Act::Slam(t) = a { if self.g.phase == crate::play::Phase::Live { self.vow = Some((t, 1.8)); } return; } if matches!(a, Act::Hit | Act::Dive | Act::Switch | Act::Be(_)) { self.vow = None; } match &mut self.line { Some(l) if !l.host => { if l.acts.len() < 12 { l.acts.push(a); } } _ => self.g.act(a) } }
    pub fn guest(&self) -> bool { self.line.as_ref().is_some_and(|l| !l.host) }
    /// Both have chosen what to run.
    pub fn both(&self) -> bool { self.line.as_ref().is_none_or(|l| l.called == [true; 2] || self.g.no_board()) }
    /// One side's choice. The other's stays.
    fn choose(&mut self, side: usize, m: &Msg, rig: &Rig) { let g = &mut self.g; if g.phase != Phase::Set { return; } match m { Msg::Pick(d) if g.has == side && g.must.is_none() => { if let Some(p) = d.play().filter(|p| !g.two || matches!(p.kind, Kind::Pass | Kind::Run(_))) { g.play = p; } } Msg::Guard(c) if g.has != side && !g.special() => g.cover = *c, _ => {} } let (t, k) = (g.t, g.play_clock); g.line_up(rig); g.t = t; g.play_clock = k; }
    /// He picked from the board on this device.
    pub fn chose(&mut self, was: (&'static Play, Cover), rig: &Rig) {
        let off = self.g.on_offense(); let m = if off { Msg::Pick(Drawn::of(self.g.play)) } else { Msg::Guard(self.g.cover) }; if self.line.is_none() { return; }
        (self.g.play, self.g.cover) = if off { (self.g.play, was.1) } else { (was.0, self.g.cover) }; let host = !self.guest(); if host { self.g.line_up(rig); } let l = self.line.as_mut().unwrap(); l.called[0] = true; if !host { l.send(&m); }
    }
    /// The device the game is on: takes in what the other man does. Before the game moves on.
    pub fn listen(&mut self, rig: &Rig) {
        let Some(l) = &mut self.line else { return }; let msgs: Vec<Msg> = l.inbox.drain(..).collect(); for m in msgs { match m {
            Msg::Do { acts, stick, clutch } => { let ready = self.both(); let quick = self.g.no_board(); self.g.theirs(|g| { g.stick = vec2(stick[0] as f32, stick[1] as f32).clamp_length_max(100.0) / 100.0; if g.phase == Phase::Live { g.clutch = clutch; } for a in acts.into_iter().take(12) { if matches!(a, Act::Snap) && !(g.on_offense() && (ready || quick)) || matches!(a, Act::Throw(k, _) if k > 21) { continue; } g.act(a); } }); }
            m @ (Msg::Pick(_) | Msg::Guard(_)) => { let side = 1 - self.g.mine; if !self.line.as_ref().unwrap().called[1] { self.choose(side, &m, rig); self.line.as_mut().unwrap().called[1] = true; } }
            Msg::Boot(a, p) => self.g.theirs(|g| if g.my_kick() && g.phase == Phase::Set { g.press_at((a, p)); }),
            Msg::Two => { if self.g.theirs(|g| g.can_two()) { self.two(rig); } }
            Msg::Rest => { let s = 1 - self.g.mine; if self.g.can_rest(s) { self.g.timeout(s); } } Msg::Short => { if self.g.theirs(|g| g.can_onside()) { self.g.onside = !self.g.onside; let t = self.g.t; self.g.line_up(rig); self.g.t = t; } }
            Msg::Bye => { self.line.as_mut().unwrap().over.get_or_insert_with(|| "left".into()); } _ => {} } }
    }
    /// Going for it: both sides choose again.
    pub fn two(&mut self, rig: &Rig) { self.g.go_two(rig); self.called = false; self.eye = Vec3::ZERO; if let Some(l) = &mut self.line { l.called = [false; 2]; } }
    /// Someone who doesn't choose or snap in time has it done for him.
    pub fn hurry(&mut self, rig: &Rig) {
        let g = &mut self.g; let Some(l) = &mut self.line else { return }; if g.phase != Phase::Set { l.called = [false; 2]; return; } if g.must.is_some() || g.special() { l.called = [true; 2]; } if g.play_clock < 9.0 && l.called != [true; 2] {
            // Whoever has the ball gets what a coach would call.
            if !l.called[(g.has != g.mine) as usize] { let (c, k, t) = (g.cover, g.play_clock, g.t); g.pick_plays(None); g.cover = c; g.line_up(rig); g.play_clock = k; g.t = t; } l.called = [true; 2]; self.called = true; }
        if g.play_clock < 0.6 { g.seat_for(g.has); if g.special() { g.meter = None; } g.snap(); g.seat_home(); }
    }
    /// Tells the other device how things stand.
    pub fn tell(&mut self, rig: &Rig) {
        if let Some(l) = &mut self.line { if l.host && l.counted != self.g.sheet.n { l.counted = self.g.sheet.n; l.send(&Msg::Stats(Box::new(self.g.sheet.clone()))); } }
        let g = &self.g; let Some(l) = &mut self.line else { return }; let who: Vec<(String, u32)> = g.guys.iter().map(|x| (x.who.last.clone(), x.who.num + 100 * x.off as u32)).collect(); let new = l.was.is_none_or(|w| !std::ptr::eq(w.0, g.play) || w.1 != g.cover || w.2 != g.start) || l.seen != who;
        if new && !g.guys.is_empty() { l.n += 1; l.seen = who; l.was = Some((g.play, g.cover, g.start)); let m = Msg::Men { n: l.n, play: Drawn::of(g.play), cover: g.cover, men: g.guys.iter().map(|x| (x.who.clone(), x.look.clone(), x.off)).collect(), routes: g.guys.iter().map(|x| x.route.clone()).collect() }; l.send(&m); l.due = 0.0; }
        l.evs.extend(g.ev.iter().filter(|e| !matches!(e, Ev::Step(_))).cloned()); if l.clock < l.due { return; } let busy = !matches!(g.phase, Phase::Set) || !g.calm.is_finite(); l.due = l.clock + if busy { 0.048 } else { 0.12 };
        let Some(s) = &g.rival else { return }; let b = bones(rig); let ball = g.spot(rig); let mut near: Vec<usize> = (0..g.guys.len()).collect(); near.sort_by(|a, b| g.guys[*a].p.distance(ball.0.truncate()).total_cmp(&g.guys[*b].p.distance(ball.0.truncate()))); near.truncate(3);
        let men = g.guys.iter().enumerate().map(|(i, x)| { let p = &x.anim.pose; Body { p: [cm(x.p.x, 200.0), cm(x.p.y, 200.0)], v: [(x.v.x * 10.0) as i8, (x.v.y * 10.0) as i8], yaw: cm(x.yaw.rem_euclid(std::f32::consts::TAU), 1000.0), up: x.up(), loaded: x.loaded, hips: [cm(p.at[0].x, 500.0), cm(p.at[0].y, 500.0), cm(p.at[0].z, 500.0)], bones: b.main.iter().map(|k| small(p.rot[*k])).collect(), fingers: if near.contains(&i) { b.fingers.iter().map(|k| small(p.rot[*k])).collect() } else { vec![] } } }).collect();
        let flags = [g.ran, g.thrown, g.handed, g.stop, g.rested, g.onside, l.called[1], g.gives, g.caught, g.stopped, g.gone, l.called[0], g.two].iter().enumerate().fold(0u16, |a, (i, x)| a | (*x as u16) << i);
        let now = Now { n: l.n, at: l.clock as f32, phase: g.phase, ball: g.ball, lies: (ball.0, small(ball.1)), plan: g.plan, pts: g.pts, outs: g.outs, quarter: g.quarter, clock: g.clock, play_clock: g.play_clock, down: g.down, yard: g.at, gain: g.gain, has: g.has, had: g.had, start: g.start, t: g.t, turned: g.turned, flags, style: g.style, high: g.high, boot: g.boot, meter: g.meter, must: g.must, tout: g.tout, next: g.next, say: g.say.clone(), ctl: s.ctl, grab_as: s.grab_as, asked: s.asked, grab: g.grab.clone(), down_by: g.down_by, men, ev: std::mem::take(&mut l.evs) }; l.send(&Msg::Now(Box::new(now)));
    }
    /// The other device: sends what he does and shows what is so, a tenth of a second late, so that it runs evenly.
    pub fn follow(&mut self, rig: &Rig, dt: f32) {
        let Some(l) = &mut self.line else { return }; let g = &mut self.g; let to = |v: Vec2| [(v.x * 100.0) as i8, (v.y * 100.0) as i8]; let mine = (to(g.stick), g.clutch);
        if g.my_kick() && g.phase == Phase::Set { let n = l.acts.len(); l.acts.retain(|a| !matches!(a, Act::Snap | Act::Kick)); if l.acts.len() < n { let m = Msg::Boot(g.aim_now(), g.power_now()); l.send(&m); } }
        if !l.acts.is_empty() || (l.last != mine || l.clock - l.due > 0.8) && l.clock >= l.due { l.due = l.clock + 0.045; l.last = mine; let acts = std::mem::take(&mut l.acts); l.send(&Msg::Do { acts, stick: mine.0, clutch: mine.1 }); }
        // Shown in the order it was sent: a new line-up waits for its place among the rest.
        while let Some(m) = l.inbox.pop_front() { match m { Msg::Now(n) if n.men.len() == 22 && n.men.iter().all(|b| b.bones.len() == bones(rig).main.len()) && n.ctl < 22 => { if n.n != l.n { continue; } l.film.push_back(*n); while l.film.len() > 60 { l.film.pop_front(); } }
            Msg::Men { n, play, cover, men, routes } => { if men.len() != 22 || routes.len() != 22 { continue; } let Some(play) = play.play() else { continue }; l.film.clear(); l.now = None; l.n = n; g.play = play; g.cover = cover; let same = g.guys.len() == 22 && g.guys.iter().zip(&men).all(|(a, b)| a.who == b.0 && a.off == b.2); if !same || g.phase != Phase::Set { let blank = g.guys.is_empty(); if blank || g.guys.len() != 22 { g.line_up(rig); } }
                for (i, ((who, look, off), route)) in men.into_iter().zip(routes).enumerate() { let x = &mut g.guys[i]; if !look.sound() { continue; } x.look = look; x.who = who; x.off = off; x.me = false; x.route = route; x.skill = Skill::of(&x.who); } l.picked = true; }
            Msg::Stats(b) => { if b.sound() { let star = crate::stats::newest(&g.sheet, &b); g.sheet = *b; g.sheet.star = star; } }
            Msg::Bye => { l.over.get_or_insert_with(|| "left".into()); } _ => {} } }
        let Some(end) = l.film.back().map(|n| n.at as f64) else { return }; if l.now.is_none() { l.show = l.film[0].at as f64; } let want = end - 0.11; l.show += dt as f64 * (1.0 + ((want - l.show) * 1.5).clamp(-0.35, 0.6)); if (want - l.show).abs() > 0.8 { l.show = want; } l.show = l.show.min(end);
        while l.film.front().is_some_and(|n| n.at as f64 <= l.show) || l.now.is_none() && !l.film.is_empty() { let n = l.film.pop_front().unwrap(); g.ev.extend(n.ev.iter().filter(|e| !matches!(e, Ev::Hand(i) | Ev::Broken(i) | Ev::Hit(i) | Ev::Slam(i) | Ev::Tackle(i) | Ev::Sack(i) | Ev::Pick(i) | Ev::Catch(i, _) if *i > 21)).cloned()); l.now = Some(n); }
        let Some(a) = &l.now else { return }; let b = l.film.front(); let k = b.map_or(0.0, |b| ((l.show - a.at as f64) / (b.at - a.at).max(0.001) as f64).clamp(0.0, 1.0) as f32); let b = b.unwrap_or(a); let fresh = l.picked || g.has != a.has;
        let was = g.phase; g.phase = a.phase; g.pts = a.pts; g.outs = a.outs; g.quarter = a.quarter; g.clock = a.clock; g.play_clock = a.play_clock; g.down = a.down; g.at = a.yard; g.gain = a.gain; g.has = a.has; g.had = a.had; g.start = a.start; g.t = a.t; g.turned = a.turned; g.style = a.style; g.high = a.high; g.boot = a.boot; g.meter = a.meter; g.must = a.must; g.tout = a.tout; g.next = a.next; g.say.clone_from(&a.say); g.ctl = a.ctl; if a.ctl > 10 { g.spot = a.ctl; } g.grab_as = a.grab_as; g.asked = a.asked; g.grab.clone_from(&a.grab); g.down_by = a.down_by; g.plan = a.plan; g.rng ^= (a.t.to_bits() as u64) | 1;
        let f = |i: usize| a.flags >> i & 1 == 1; g.ran = f(0); g.thrown = f(1); g.handed = f(2); g.stop = f(3); g.rested = f(4); g.onside = f(5); g.gives = f(7); g.caught = f(8); g.stopped = f(9); g.gone = f(10); if g.phase == Phase::Set && f(6) { l.called[0] = true; } l.called[1] = f(11); if g.two != f(12) { g.two = f(12); if g.two { l.called[0] = false; self.called = false; self.eye = Vec3::ZERO; } }
        g.ball = match (a.ball, b.ball) { (Ball::Air { p, v, to, by, t, tip, deep }, Ball::Air { p: q, .. }) => Ball::Air { p: p.lerp(q, k), v, to, by, t: t + (b.at - a.at) * k, tip, deep }, (Ball::Kicked { p, v }, Ball::Kicked { p: q, .. }) => Ball::Kicked { p: p.lerp(q, k), v }, (Ball::Loose { p, v, t }, Ball::Loose { p: q, .. }) => Ball::Loose { p: p.lerp(q, k), v, t }, (x, _) => x };
        g.lain = Some(if a.lies.0.distance(b.lies.0) > 4.0 { (a.lies.0, large(a.lies.1)) } else { (a.lies.0.lerp(b.lies.0, k), large(a.lies.1).slerp(large(b.lies.1), k)) });
        let bn = bones(rig); for (i, x) in g.guys.iter_mut().enumerate() { let (m, n) = (&a.men[i], &b.men[i]); let v2 = |p: [i16; 2]| vec2(p[0] as f32, p[1] as f32) / 200.0; let v3 = |p: [i16; 3]| vec3(p[0] as f32, p[1] as f32, p[2] as f32) / 500.0; let far = v2(m.p).distance(v2(n.p)) > 3.0; let k = if far { 0.0 } else { k };
            x.p = v2(m.p).lerp(v2(n.p), k); x.v = vec2(m.v[0] as f32, m.v[1] as f32) / 10.0; x.yaw = m.yaw as f32 / 1000.0; x.feet = Some(m.up); x.loaded = m.loaded;
            let mut rot = [Quat::IDENTITY; NB]; for (j, w) in bn.main.iter().enumerate() { rot[*w] = large(m.bones[j]).slerp(large(n.bones[j]), k); }
            for (j, w) in bn.fingers.iter().enumerate() { let up = rig.bones[*w].up; let own = |z: &Body, r: Quat| (z.fingers.len() == bn.fingers.len()).then(|| large(z.fingers[j])).map(|q| r * q); rot[*w] = own(m, Quat::IDENTITY).unwrap_or(rot[up] * bn.rest[j]); }
            x.anim.pose = Box::new(rig.place(v3(m.hips).lerp(v3(n.hips), k), &rot, x.look.tall())); }
        if fresh { l.picked = false; let kits = g.kits; g.wear(kits); } if g.phase != Phase::Set { l.called[0] = false; } if was != Phase::Set && g.phase == Phase::Set { self.called = false; self.eye = Vec3::ZERO; }
    }
}
impl App {
    /// Two devices have met: says who he plays with, and starts when both have.
    pub fn meet_up(&mut self, dt: f32) {
        let ver = self.version(); let team = self.net.team as u16; let pos = crate::career::POS[self.save.post.unwrap_or(2).min(7)].0.to_string(); let look = Box::new(self.me.clone()); let quarter = self.net.quarter; let user = self.save.acct.as_ref().map_or(String::new(), |a| a.user.clone()); let mut star = None; let Some(l) = &mut self.net.line else { return }; l.hear(dt as f64);
        if let Some(s) = l.over.clone() { self.net.line = None; self.say(match s.as_str() { "left" => "They left.".into(), "lost" => "The connection dropped.".into(), _ => s }); return; }
        if !l.met { return; } if !l.sent { l.sent = true; l.send(&Msg::Hello { ver: ver.clone(), team, look: look.clone(), pos: pos.clone() }); } let mut go = None;
        while let Some(m) = l.inbox.pop_front() { match m { Msg::Hello { ver: v, team: t, look: k, pos: at } => { if v != ver || t as usize >= crate::teams::count() { self.net.line = None; self.say("You need the same version of the game, both in PRO or both in COLLEGE."); return; } l.their = Some(t); if k.sound() && crate::career::POS.iter().any(|p| p.0 == at) { star = Some((*k, at, back(&l.other.user))); } if l.host { let teams = [t, team]; let m = Msg::Start { kits: [1, 0], teams }; l.send(&m); go = Some((teams, 1)); break; } } Msg::Start { teams, .. } if !l.host && teams.iter().all(|t| (*t as usize) < crate::teams::count()) => { go = Some((teams, 0)); break; } _ => {} } }
        let Some((teams, mine)) = go else { return }; self.start_match(teams.map(|t| t as usize), mine, 1, crate::app::Who::Team, web_time::SystemTime::now().duration_since(web_time::UNIX_EPOCH).map_or(7, |d| d.as_nanos() as u64 | 1)); let l = self.net.line.take();
        if let Some(m) = &mut self.game { m.g.hard = 1; m.g.half = 0; m.g.kits = [1, 0]; if l.as_ref().unwrap().host { if quarter >= 60.0 { m.g.length = quarter; m.g.clock = quarter; } m.g.stars = [star, Some((*look, pos, back(&user)))]; m.g.join(); m.g.open(); m.g.pick_plays(None); m.g.line_up(&self.rig); } m.note = Default::default(); m.line = l; }
    }
    /// The version, and which league, as both have to be the same.
    pub fn version(&self) -> String { format!("{}{}", env!("CARGO_PKG_VERSION"), if crate::teams::college() { "c" } else { "p" }) }
    /// Before each frame of a game against someone. False when it is over because he is gone.
    pub fn wire(&mut self, m: &mut Match, dt: f32) { if let Some(l) = &mut m.line { l.hear(dt as f64); } if m.line.as_ref().is_some_and(|l| l.host) { m.listen(&self.rig); } }
    /// Over the game: who he is waiting for, and what to do when the other man is gone. Some(true) is a win, Some(false) is only the way out.
    pub fn beside(&mut self, ui: &egui::Ui, p: &egui::Painter, r: egui::Rect, u: f32, m: &mut Match) -> Option<bool> {
        use crate::ui::*; use egui::{pos2, vec2 as v, Align2, Color32, Rect}; let l = m.line.as_mut()?; if l.quiet() > 16.0 { l.over.get_or_insert_with(|| "lost".into()); } let name = l.other.user.clone(); let over = m.g.phase == Phase::Over; let ranked = l.kind == "ranked";
        if over && !l.told { l.told = true; let (a, b) = (m.g.pts[m.g.mine], m.g.pts[1 - m.g.mine]); l.tx.send(WsMessage::Text(serde_json::json!({ "over": if a > b { "won" } else if a < b { "lost" } else { "tie" } }).to_string())); }
        // What it did for him: his new rank, and coins.
        let gain = |c: egui::Pos2| if let Some(k) = l.paid { if ranked { let d = k.rp as i32 - k.was as i32; crate::shop::badge(p, c - v(210.0, 0.0) * u, 74.0 * u, k.rp); text(p, c + v(-160.0, -14.0) * u, Align2::LEFT_CENTER, crate::shop::rank_name(k.rp), black(32.0 * u), Color32::WHITE); text(p, c + v(-160.0, 18.0) * u, Align2::LEFT_CENTER, format!("{}{d} rank points", if d >= 0 { "+" } else { "" }), semi(20.0 * u), GOLD); } if k.coins > 0 { text(p, c + v(if ranked { 90.0 } else { 0.0 }, 0.0) * u, if ranked { Align2::LEFT_CENTER } else { Align2::CENTER_CENTER }, format!("+{} coins", k.coins), black(32.0 * u), GOLD); } };
        if over { let c = r.center_bottom() - v(0.0, 150.0 * u); if l.paid.is_some_and(|k| ranked || k.coins > 0) { slab(p, Rect::from_center_size(c, v(560.0, 96.0) * u), fade(NAVY, 0.92)); gain(c); } }
        if let (Some(w), false) = (&l.over, over) { let left = w == "left"; plate(&p, r.expand(300.0), fade(NAVY, 0.82)); ui.interact(r.expand(300.0), egui::Id::new("gone"), egui::Sense::click()); let c = r.center(); text(p, c - v(0.0, 74.0 * u), Align2::CENTER_CENTER, if left { format!("{} LEFT", name.to_uppercase()) } else { "CONNECTION LOST".into() }, black(60.0 * u), Color32::WHITE); text(p, c - v(0.0, 14.0 * u), Align2::CENTER_CENTER, if left { "You win." } else { "The game can't go on." }, semi(26.0 * u), GOLD); gain(c + v(0.0, 62.0) * u); let q = Rect::from_center_size(c + v(0.0, 152.0 * u), v(260.0, 62.0) * u); let (h, hit) = press(ui, q, "gone ok"); plate(&p, q, mix(hue(), Color32::WHITE, h * 0.2)); text(p, q.center(), Align2::CENTER_CENTER, "OK", black(34.0 * u), Color32::WHITE); return hit.then_some(left); }
        // Walking out is a loss, so he is asked first.
        if m.close { m.close = false; if over { return Some(false); } l.sure = true; }
        if l.sure && !over { plate(&p, r.expand(300.0), fade(NAVY, 0.82)); ui.interact(r.expand(300.0), egui::Id::new("quit cover"), egui::Sense::click()); let c = r.center(); text(p, c - v(0.0, 60.0 * u), Align2::CENTER_CENTER, "QUIT THIS GAME?", black(60.0 * u), Color32::WHITE); text(p, c - v(0.0, 6.0 * u), Align2::CENTER_CENTER, if ranked { "It counts as a loss, and you lose rank points." } else { "The other player gets the win." }, semi(24.0 * u), GOLD); for (i, (n, k)) in [("KEEP PLAYING", hue()), ("QUIT", Color32::from_rgb(45, 48, 61))].into_iter().enumerate() { let q = Rect::from_center_size(c + v(-160.0 + 320.0 * i as f32, 74.0) * u, v(300.0, 62.0) * u); let (h, hit) = press(ui, q, ("quit", i)); plate(&p, q, mix(k, Color32::WHITE, h * 0.2)); text(p, q.center(), Align2::CENTER_CENTER, n, black(32.0 * u), Color32::WHITE); if hit { if i == 0 { l.sure = false; } else { return Some(false); } } } return None; }
        let s = if l.quiet() > 3.0 && !over { Some(format!("WAITING FOR {}", name.to_uppercase())) } else if m.g.phase == Phase::Set && m.called && !(l.called == [true; 2] || m.g.special()) && l.host { Some(format!("{} IS PICKING A PLAY", name.to_uppercase())) } else { None };
        let y = r.top() + 34.0 * u; text(p, pos2(r.right() - 204.0 * u, y), Align2::RIGHT_CENTER, format!("VS {name}"), black(20.0 * u), Color32::WHITE); if let Some(s) = s { let q = Rect::from_center_size(pos2(r.center().x, r.top() + 152.0 * u), v(s.len() as f32 * 13.5 + 50.0, 42.0) * u); slab(p, q, fade(NAVY, 0.88)); text(p, q.center(), Align2::CENTER_CENTER, s, black(24.0 * u), GOLD); } None
    }
}
/// For checking without hands: two of the game on one computer play each other and keep every picture. FG_PEER="0,name,token,folder,pictures", and 1 for the other.
#[cfg(not(target_arch = "wasm32"))] pub fn alone(a: &mut App, ctx: &egui::Context) {
    use std::cell::Cell; thread_local!(static N: Cell<(u32, u32, u32)> = const { Cell::new((0, 0, 0)) }); let Ok(s) = std::env::var("FG_PEER") else { return }; let v: Vec<&str> = s.split(',').collect(); let (me, dir, most) = (v[0], v[3], v[4].parse::<u32>().unwrap()); let (mut n, mut took, mut pace) = N.get(); n += 1; let read = |f: &str| std::fs::read_to_string(format!("{dir}/{f}")).unwrap_or_default();
    if let Some(i) = ctx.input(|i| i.events.iter().find_map(|e| if let egui::Event::Screenshot { image, .. } = e { Some(image.clone()) } else { None })) { image::RgbImage::from_raw(i.width() as u32, i.height() as u32, i.pixels.iter().flat_map(|c| [c.r(), c.g(), c.b()]).collect()).unwrap().save(format!("{dir}/{me}-{took:05}.jpg")).unwrap(); took += 1; if took >= most { std::process::exit(0); } }
    if n == 5 { a.load = None; a.save.acct = Some(crate::online::Acct { user: v[1].into(), token: v[2].into() }); a.open_versus(); a.net.team = if me == "0" { 11 } else { 15 }; } if n == 10 && me == "0" { a.seek("friend"); } if let Some(c) = a.net.made.clone().filter(|_| me == "0" && a.net.line.is_some()) { let _ = std::fs::write(format!("{dir}/code"), c); } if me == "1" && n > 10 && a.net.line.is_none() && a.game.is_none() && n % 60 == 0 { a.net.room = read("code"); if a.net.room.len() == 5 { a.seek("join"); } }
    let rig = a.rig.clone(); if let Some(m) = &mut a.game { pace += 1; let _ = std::fs::write(format!("{dir}/{me}.at"), pace.to_string()); let t = web_time::Instant::now(); while pace > 3 && t.elapsed().as_secs() < 20 && read(if me == "0" { "1.at" } else { "0.at" }).parse::<u32>().unwrap_or(0) + 2 < pace { std::thread::sleep(std::time::Duration::from_millis(4)); }
        let g = &m.g; let off = g.on_offense(); let c = g.ctl.min(21); let mut go = Vec2::ZERO; let mut act = None; if g.guys.len() == 22 { let me = &g.guys[c]; let up = 1.0; match g.phase { Phase::Set if !g.special() => if !m.called && g.t > 1.3 { let was = (g.play, g.cover); let k = if off { 3 } else { 1 }; m.g.pick_plays(Some(k)); if !m.guest() { m.g.line_up(&rig); } m.chose(was, &rig); m.called = true; } else if off && m.called && m.both() && g.t > 2.8 { act = Some(Act::Snap); },
            _ if g.my_kick() && g.phase == Phase::Set => if g.t > 1.5 && pace % 40 == 0 { act = Some(Act::Kick); },
            Phase::Live => match g.ball { Ball::Held(h) if off && h == c => { if h == 5 && !g.ran && g.t > 1.9 { let k = (6..11).max_by(|x, y| { let f = |i: usize| g.guys.iter().filter(|d| !d.off).map(|d| d.p.distance(g.guys[i].p)).fold(9.0, f32::min); f(*x).total_cmp(&f(*y)) }).unwrap(); act = Some(Act::Throw(k, false)); } else if h != 5 { go = vec2(-0.2, up); if pace % 70 == 0 { act = Some(Act::Juke(1.0)); } } } Ball::Air { to, .. } if off && to == Some(c) => {} _ if !off => { let to = match g.ball { Ball::Held(h) => g.guys[h].p + g.guys[h].v * 0.3, Ball::Air { to: Some(k), .. } => g.guys[k].p, _ => g.spot(&rig).0.truncate() }; let d = to - me.p; go = d.clamp_length_max(1.0); if d.length() < 1.6 && pace % 12 == 0 && matches!(g.ball, Ball::Held(_)) { act = Some(Act::Tackle); } } _ => {} }, _ => {} } }
        if let Some(l) = &mut m.line { l.drive = Some(go); } if let Some(x) = act { m.act(x); } if m.g.play.kind == Kind::Kickoff && m.g.phase == Phase::Set && !m.guest() { m.g.play_clock = m.g.play_clock.min(3.0); } if m.g.play.kind != Kind::Kickoff { ctx.send_viewport_cmd(egui::ViewportCommand::Screenshot(Default::default())); } } else if n > 20 && n % 30 == 0 && took < 2 { ctx.send_viewport_cmd(egui::ViewportCommand::Screenshot(Default::default())); }
    N.set((n, took, pace));
}
#[cfg(test)] mod t { use super::*; use crate::app::Screen; use egui::*;
    #[test] fn turns_fit_in_four_bytes() { for i in 0..500 { let f = |k: f32| (i as f32 * k).sin(); let q = Quat::from_xyzw(f(1.3), f(2.1), f(3.7), f(0.9) + 0.01).normalize(); let r = large(small(q)); assert!(q.angle_between(r) < 0.006, "{q:?} {r:?}"); } }
    #[test] fn plays_arrive_whole() { for k in 0..PLAYS.len() { let d = Drawn::of(&PLAYS[k]); let b = postcard::to_stdvec(&d).unwrap(); let e: Drawn = postcard::from_bytes(&b).unwrap(); if matches!(d.kind, Kind::Punt | Kind::Kick | Kind::Kickoff) { continue; } let p = e.play().unwrap(); assert_eq!(p.name, PLAYS[k].name); assert!(std::ptr::eq(p, e.play().unwrap())); } let mut bad = Drawn::of(&PLAYS[1]); bad.go.pop(); assert!(bad.play().is_none()); let mut bad = Drawn::of(&PLAYS[1]); bad.set[0].0 = f32::NAN; assert!(bad.play().is_none()); }
    /// A finger on the grass turns the view, and only that one; the stick does not, and the next play starts straight again.
    #[test] fn a_finger_turns_the_view() {
        std::env::set_var("FG_SAVE", std::env::temp_dir().join(format!("fg-look-{}.json", std::process::id()))); let ctx = Context::default(); let mut a = App::new(&ctx); let mut n = 0u32; let r = Rect::from_min_size(Pos2::ZERO, egui::vec2(1280.0, 590.0));
        let mut step = |a: &mut App, ev: Vec<Event>| { n += 1; let raw = RawInput { screen_rect: Some(r), time: Some(n as f64 / 60.0), predicted_dt: 1.0 / 60.0, events: ev, ..Default::default() }; let _ = ctx.run(raw, |c| a.frame(c)); };
        let touch = |phase, x: f32, y: f32| Event::Touch { device_id: egui::TouchDeviceId(0), id: egui::TouchId(7), phase, pos: egui::pos2(x, y), force: None }; use egui::TouchPhase as T;
        for _ in 0..5 { step(&mut a, vec![]); } a.load = None; a.start_game([10, 11], 1, 1, false, 7); let rig = a.rig.clone();
        let set = |a: &mut App| { let m = a.game.as_mut().unwrap(); m.t = 100.0; m.g.has = 1 - m.g.mine; m.g.at = 40.0; m.g.down = 1; m.g.gain = 10.0; m.g.must = None; m.g.phase = Phase::Set; m.g.pick_plays(Some(1)); m.g.line_up(&rig); m.called = true; }; set(&mut a); for _ in 0..90 { step(&mut a, vec![]); }
        let way = |a: &App| { let m = a.game.as_ref().unwrap(); (m.at - m.eye).truncate().normalize() }; let was = way(&a); let who = a.game.as_ref().unwrap().g.ctl;
        step(&mut a, vec![touch(T::Start, 640.0, 200.0)]); for i in 1..=20 { step(&mut a, vec![touch(T::Move, 640.0 + i as f32 * 15.0, 200.0)]); } step(&mut a, vec![touch(T::End, 940.0, 200.0)]); for _ in 0..30 { step(&mut a, vec![]); }
        let now = way(&a); let turned = was.angle_to(now); println!("turned {turned:.2}"); assert!((-1.0..-0.6).contains(&turned), "{turned}"); assert_eq!(a.game.as_ref().unwrap().g.ctl, who);
        a.game.as_mut().unwrap().g.snap(); step(&mut a, vec![]); let was = a.game.as_ref().unwrap().gaze; step(&mut a, vec![touch(T::Start, 150.0, 450.0)]); for i in 1..=10 { step(&mut a, vec![touch(T::Move, 150.0 + i as f32 * 9.0, 450.0)]); } assert_eq!(a.game.as_ref().unwrap().gaze, was); assert!(a.game.as_ref().unwrap().g.stick.length() > 0.5); step(&mut a, vec![touch(T::End, 240.0, 450.0)]);
        set(&mut a); a.game.as_mut().unwrap().called = false; step(&mut a, vec![]); assert_eq!(a.game.as_ref().unwrap().gaze, glam::Vec2::ZERO);
    }
    /// Needs something with a made-up certificate on port 9443: it must be turned away, not trusted, and not end the game.
    #[test] #[ignore] fn strangers_are_turned_away() { let mut l = Line::open("wss://localhost:9443/room/ABCDE?t=x", true).unwrap(); let t = std::time::Instant::now(); while l.over.is_none() && t.elapsed().as_secs() < 10 { l.hear(0.02); std::thread::sleep(std::time::Duration::from_millis(20)); } assert!(!l.met && l.over.is_some()); }
    /// Two of the game, side by side, through the real server on this computer: `npx wrangler dev` in server/ first.
    #[test] #[ignore] fn two_play_a_game() {
        std::env::set_var("FG_SAVE", std::env::temp_dir().join(format!("fg-two-{}.json", std::process::id()))); std::env::set_var("FG_SERVER", "http://localhost:8787"); let far: f64 = std::env::var("SECS").ok().and_then(|s| s.parse().ok()).unwrap_or(50.0);
        let ctx = [Context::default(), Context::default()]; let mut a = [App::new(&ctx[0]), App::new(&ctx[1])]; for (i, x) in a.iter_mut().enumerate() { let user = format!("two{i}{}", x.seed() % 1_000_000_007); let mut q = ehttp::Request::post("http://localhost:8787/signup", serde_json::json!({ "user": user, "pass": "correct horse" }).to_string().into_bytes()); q.headers.insert("content-type", "application/json"); let v: serde_json::Value = serde_json::from_slice(&ehttp::fetch_blocking(&q).unwrap().bytes).unwrap(); x.save.acct = Some(crate::online::Acct { user, token: v["token"].as_str().unwrap_or_else(|| panic!("{v}")).into() }); x.open_versus(); }
        let t0 = std::time::Instant::now(); let mut n = 0u32; let mut downs = [0i32; 2]; let mut last = [Phase::Set; 2]; let mut off = [0u32; 2]; let mut drift: Vec<f32> = vec![]; let mut joined = false; let mut pts = [0u32; 2]; let mut worst = 0.0f32; let mut asked = false; let mut moved = 0; let mut heard = 0; let mut kicks = [[0; 2]; 2]; let mut kicked = 0.0f32; let mut tries = 0;
        while t0.elapsed().as_secs_f64() < far { let f0 = std::time::Instant::now(); n += 1; let ranked = std::env::var("FULL").is_ok(); if n == 20 { a[0].seek(if ranked { "ranked" } else { "friend" }); } if !joined { if let Some(c) = a[0].net.made.clone().filter(|_| a[0].net.line.is_some() && n > 60) { joined = true; a[1].net.room = c.to_lowercase(); a[1].seek(if ranked { "ranked" } else { "join" }); } } if ranked && n % 20 == 0 { if let Some(m) = &mut a[0].game { m.g.length = 8.0; m.g.clock = m.g.clock.min(8.0); if m.g.quarter == 1 { m.g.pts = [0, 3]; } if m.g.phase == Phase::Set { m.g.play_clock = m.g.play_clock.min(12.0); } if m.g.phase == Phase::Over && m.g.t > 1.0 && m.line.as_ref().unwrap().paid.is_some() { break; } } }
            // The guest scores, and goes for two: both screens have to say so.
            if !ranked && n >= 1100 { if tries == 0 && a[0].game.as_ref().is_some_and(|m| m.g.phase == Phase::Set && m.g.t > 0.5) { let rig = a[0].rig.clone(); let m = a[0].game.as_mut().unwrap(); m.g.has = 1 - m.g.mine; m.g.at = 85.0; m.g.must = Some(crate::kicks::Must::Point); m.g.pick_plays(None); m.g.line_up(&rig); tries = n; } if tries > 0 && n == tries + 40 { let m = a[1].game.as_mut().unwrap(); assert!(m.g.can_two()); m.line.as_mut().unwrap().send(&Msg::Two); } if tries > 0 && n == tries + 80 { for x in &a { let g = &x.game.as_ref().unwrap().g; assert!(g.two && !g.special() && g.at == 98.0, "{} {}", g.two, g.play.name); } eprintln!("both go for two"); } }
            for i in 0..2 { let mut ev = vec![]; let mut r = (n as u64 * 7919 + i as u64 * 104729).wrapping_mul(0x9E37_79B9_7F4A_7C15) >> 20; let mut dice = |k: u64| { r = r.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407); (r >> 33) % k }; let mut key = |k: Key, down: bool| ev.push(Event::Key { key: k, physical_key: None, pressed: down, repeat: false, modifiers: Modifiers::NONE }); let rig = a[i].rig.clone();
                if let Some(m) = &mut a[i].game { m.t += 0.2; let ph = m.g.phase; if ph != last[i] { if ph == Phase::Set { downs[i] += 1; } last[i] = ph; } heard += m.g.ev.len();
                    if ph == Phase::Set && !m.called && m.g.t > 1.0 && dice(20) == 0 && dice(9) > 0 { let was = (m.g.play, m.g.cover); m.g.pick_plays(Some(dice(6) as usize + 1)); if !m.guest() { m.g.line_up(&rig); } m.chose(was, &rig); m.called = true; off[i] += m.g.on_offense() as u32; }
                    if m.g.my_kick() && ph == Phase::Set && m.g.t > 1.5 && dice(25) == 0 { key(Key::Space, true); key(Key::Space, false); }
                    if i == 0 && m.g.special() && m.g.boot.is_some_and(|b| b.t < 0.05) && kicked != m.g.t { kicked = m.g.t; kicks[(m.g.has != m.g.mine) as usize][m.g.meter.is_some_and(|k| k.power.is_some()) as usize] += 1; }
                    for k in [Key::W, Key::A, Key::S, Key::D, Key::T] { if dice(24) == 0 { key(k, dice(3) > 0); } } if dice(12) == 0 { let k = [Key::Space, Key::Num1, Key::Num2, Key::Num3, Key::J, Key::L, Key::K, Key::U, Key::I, Key::H, Key::Tab, Key::E][dice(12) as usize]; key(k, true); key(k, false); } if i == 1 && !asked && m.g.can_rest(m.g.mine) && n > 1500 { asked = true; key(Key::O, true); key(Key::O, false); } }
                let raw = RawInput { screen_rect: Some(Rect::from_min_size(Pos2::ZERO, egui::vec2(1280.0, 720.0))), time: Some(n as f64 / 30.0), predicted_dt: 1.0 / 30.0, events: ev, ..Default::default() }; let x = &mut a[i]; let _ = ctx[i].run(raw, |c| x.frame(c)); }
            if let [Some(h), Some(g)] = [&a[0].game, &a[1].game] { if n % 10 == 0 && !(matches!(h.g.phase, Phase::Set) && h.g.t < 1.0) && h.g.phase == g.g.phase && h.g.guys.len() == 22 && g.g.guys.len() == 22 && h.g.has == g.g.has { let d = (0..22).map(|k| h.g.guys[k].p.distance(g.g.guys[k].p)).sum::<f32>() / 22.0; drift.push(d); worst = worst.max(d); if g.g.guys[g.g.ctl].v.length() > 2.0 { moved += 1; } assert_eq!(h.g.guys[3].who.last, g.g.guys[3].who.last); } pts = h.g.pts; }
            if n % 300 == 0 { for x in &a { if x.game.is_none() { eprintln!("no game: {:?} line {:?} note {:?}", x.screen == Screen::Online, x.net.line.as_ref().map(|l| (l.host, l.met, l.sent, l.inbox.len(), l.over.clone())), x.desk.say); } if let Some(m) = &x.game { let l = m.line.as_ref(); eprintln!("{:5.1}s host {:?} {:?} t{:.1} {} ctl {} has {} mine {} down {} at {:.0} pts {:?} q{} clock {:.0} play clock {:.0} called {:?} {} {} quiet {:.2} sent {}K", t0.elapsed().as_secs_f32(), l.map(|l| l.host), m.g.phase, m.g.t, m.g.play.name, m.g.ctl, m.g.has, m.g.mine, m.g.down, m.g.at, m.g.pts, m.g.quarter, m.g.clock, m.g.play_clock, l.map(|l| l.called), m.called, m.g.say, l.map_or(0.0, |l| l.quiet()), l.map_or(0, |l| l.sum / 1024)); } } }
            std::thread::sleep(std::time::Duration::from_secs_f64(1.0 / 60.0).saturating_sub(f0.elapsed())); }
        drift.sort_by(f32::total_cmp); eprintln!("frames {n} downs {downs:?} offense {off:?} pts {pts:?} drift {:.2} worst {worst:.2} moved {moved} events {heard}", drift.get(drift.len() / 2).unwrap_or(&99.0));
        eprintln!("kicks by the clock and by hand: here {:?}, there {:?}", kicks[0], kicks[1]); assert!(kicks.iter().all(|k| k[0] == 0 || k[1] > 0));
        assert!(joined && a[0].game.is_some() && a[1].game.is_some()); assert!(downs[0] >= 2 && downs[1] >= 2 && downs[0].abs_diff(downs[1]) <= 1, "{downs:?}"); assert!(drift[drift.len() / 2] < 1.0); let [h, g] = &a; let (h, g) = (h.game.as_ref().unwrap(), g.game.as_ref().unwrap()); assert_eq!((h.g.quarter, h.g.pts), (g.g.quarter, g.g.pts));
        eprintln!("counted {} {}, men {} {}", h.g.sheet.n, g.g.sheet.n, h.g.sheet.men.len(), g.g.sheet.men.len()); assert!(h.g.sheet.n > 0 && h.g.sheet.n - g.g.sheet.n <= 1); if h.g.sheet.n == g.g.sheet.n { assert_eq!(h.g.sheet.men, g.g.sheet.men); }
        assert!(h.g.stars.iter().all(|s| s.is_some())); let named = |g: &Game| g.guys.iter().filter(|x| x.who.last.starts_with("two")).count(); eprintln!("stars on the field {} {}", named(&h.g), named(&g.g));
        if std::env::var("FULL").is_ok() { let (x, y) = (h.line.as_ref().unwrap().paid.unwrap(), g.line.as_ref().unwrap().paid.unwrap()); eprintln!("the end: {:?} {x:?} {y:?}", h.g.pts); assert_eq!(h.g.phase, Phase::Over); assert_eq!(g.g.phase, Phase::Over); assert_eq!(x.won + y.won, 1.0); assert!(x.rp + y.rp > 0); assert_eq!(x.won > 0.5, h.g.pts[1] > h.g.pts[0]); return; }
        // One walks out: the other is told, and it counts.
        a[1].game = None; a[1].screen = Screen::Menu; for k in 0..60 { let raw = RawInput { screen_rect: Some(Rect::from_min_size(Pos2::ZERO, egui::vec2(1280.0, 720.0))), time: Some(n as f64 / 60.0 + k as f64 / 60.0), ..Default::default() }; let x = &mut a[0]; let _ = ctx[0].run(raw, |c| x.frame(c)); std::thread::sleep(std::time::Duration::from_millis(16)); } assert_eq!(a[0].game.as_ref().unwrap().line.as_ref().unwrap().over.as_deref(), Some("left"));
    }
}
