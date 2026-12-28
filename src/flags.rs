//! Penalties: what gets called, on whom, and what it costs. The game stops, the foul is shown again, and then the referee gives it.
use crate::{body::*, book::*, kicks::Must, live::GOAL, play::*, stadium::{HW, YD}};
use glam::*;

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Foul { FalseStart, Offside, Delay, Holding, DefHolding, Contact, Interference, Pushing, Back, Rough, Targeting, Passer, Kicker, HipDrop, Horse, Facemask, Late, Grounding, Forward, Taunt }
/// Where the yards are counted from.
#[derive(Clone, Copy, PartialEq)] enum From { /** Where the ball was snapped, and the down over again. */ Snap, /** Where it happened. */ There, /** Added to the end of the play. */ End }
impl Foul {
    pub fn name(self) -> &'static str { match self { Foul::FalseStart => "FALSE START", Foul::Offside => "OFFSIDE", Foul::Delay => "DELAY OF GAME", Foul::Holding => "HOLDING", Foul::DefHolding => "DEFENSIVE HOLDING", Foul::Contact => "ILLEGAL CONTACT", Foul::Interference => "PASS INTERFERENCE", Foul::Pushing => "OFFENSIVE PASS INTERFERENCE", Foul::Back => "BLOCK IN THE BACK", Foul::Rough => "UNNECESSARY ROUGHNESS", Foul::Targeting => "HELMET TO HELMET HIT", Foul::Passer => "ROUGHING THE PASSER", Foul::Kicker => "ROUGHING THE KICKER", Foul::HipDrop => "HIP DROP TACKLE", Foul::Horse => "HORSE COLLAR TACKLE", Foul::Facemask => "FACEMASK", Foul::Late => "LATE HIT", Foul::Grounding => "INTENTIONAL GROUNDING", Foul::Forward => "ILLEGAL FORWARD PASS", Foul::Taunt => "TAUNTING" } }
    /// What he did, in plain words.
    pub fn why(self) -> &'static str { match self { Foul::FalseStart => "Moved before the snap", Foul::Offside => "Over the line at the snap", Foul::Delay => "The play clock ran out", Foul::Holding => "Grabbed his man and wouldn't let go", Foul::DefHolding => "Held the receiver", Foul::Contact => "Hit the receiver on his way down the field", Foul::Interference => "Got to the receiver before the ball did", Foul::Pushing => "Pushed off to get open", Foul::Back => "Blocked him from behind", Foul::Rough => "Drove him into the ground", Foul::Targeting => "Led with his helmet", Foul::Passer => "Hit the quarterback after the throw", Foul::Kicker => "Ran into the kicker", Foul::HipDrop => "Dropped his weight on the runner's legs", Foul::Horse => "Pulled him down by the back of the collar", Foul::Facemask => "Grabbed the facemask", Foul::Late => "Hit him after the play was over", Foul::Grounding => "Threw it away from inside the pocket", Foul::Forward => "Threw it from past the line", Foul::Taunt => "Got in his face after the play" } }
    pub fn yards(self) -> f32 { match self { Foul::FalseStart | Foul::Offside | Foul::Delay | Foul::DefHolding | Foul::Contact | Foul::Forward => 5.0, Foul::Holding | Foul::Pushing | Foul::Back | Foul::Grounding => 10.0, _ => 15.0 } }
    fn from(self) -> From { match self { Foul::Interference => From::There, Foul::Rough | Foul::Targeting | Foul::Passer | Foul::HipDrop | Foul::Horse | Foul::Facemask | Foul::Late | Foul::Taunt => From::End, _ => From::Snap } }
    /// Nothing was played: the whistle went at once.
    pub fn dead(self) -> bool { matches!(self, Foul::FalseStart | Foul::Offside | Foul::Delay) }
}
/// Where the game stands, to go back to.
#[derive(Clone)] pub struct Then { pub has: usize, pub at: f32, pub down: u32, pub gain: f32, pub pts: [u32; 2], pub must: Option<Must>, pub next: Option<(usize, f32, bool)>, stat: Vec<u32>, worth: f32 }
#[derive(Clone, Copy, PartialEq, Debug)] pub enum Call { /** Not shown yet. */ Up, Taken, Declined }
#[derive(Clone, Copy, Debug)]
pub struct Flag { pub foul: Foul, pub by: usize, /** Who it was done to. */ pub on: Option<usize>, /** On the side that had the ball at the snap. */ pub off: bool, pub spot: Vec2, /** Seconds since it was thrown. */ pub t: f32, pub call: Call, /** The other side would sooner have it than not. */ pub good: bool }
impl Game {
    pub fn note(&mut self) { self.before = Some(self.now()); }
    pub fn now(&self) -> Then { Then { has: self.has, at: self.at, down: self.down, gain: self.gain, pts: self.pts, must: self.must, next: self.next, stat: self.stat.to_vec(), worth: self.worth } }
    fn go_to(&mut self, t: &Then) { (self.has, self.at, self.down, self.gain, self.pts, self.must, self.next, self.worth) = (t.has, t.at, t.down, t.gain, t.pts, t.must, t.next, t.worth); for (a, b) in self.stat.iter_mut().zip(&t.stat) { *a = *b; } }
    /// Whether a referee is watching: never in drills or when a play is only looked at.
    fn refs(&self) -> bool { !self.two && self.calls > 0.0 && self.drill.is_none() && !self.moss && self.steal.is_none() && self.flag.is_none() && self.before.is_some() }
    /// One goes up, so often.
    pub fn flag(&mut self, foul: Foul, by: usize, on: Option<usize>, odds: f32) -> bool {
        if !self.refs() || self.dice() >= odds * self.calls { return false; } let spot = on.map_or(self.guys[by].p, |o| self.guys[o].p); self.throw_flag(foul, by, on, spot); true
    }
    pub fn throw_flag(&mut self, foul: Foul, by: usize, on: Option<usize>, spot: Vec2) { let off = self.guys[by].off; self.flag = Some(Flag { foul, by, on, off, spot, t: 0.0, call: Call::Up, good: true }); self.ev.push(Ev::Flag); if self.solo.is_none() || self.guys[by].me { if self.guys[by].me { self.worth -= 2.0; } } }
    /// Before the ball moves: someone jumps, or lined up over the line.
    pub fn too_soon(&mut self) -> bool {
        if !self.refs() || self.special() { return false; } let r = self.dice() / self.calls; let foul = if r < 0.011 { Foul::FalseStart } else if r < 0.021 { Foul::Offside } else { return false };
        let k = self.dice(); let by = if foul == Foul::FalseStart { [0, 1, 3, 4][(k * 3.99) as usize] } else { let l: Vec<usize> = (11..self.guys.len()).filter(|i| self.guys[*i].job == Job::Rush && !(*i == self.ctl && !self.auto)).collect(); if l.is_empty() { return false; } l[(k * (l.len() as f32 - 0.01)) as usize] };
        self.guys[by].v = vec2(0.0, if foul == Foul::FalseStart { 2.4 } else { -3.2 }); let p = self.guys[by].p; self.throw_flag(foul, by, None, p); self.stop_dead(); true
    }
    fn stop_dead(&mut self) { self.phase = Phase::Dead(0.0); self.stop = true; self.ev.push(Ev::Whistle); self.say = self.flag.map_or(String::new(), |f| f.foul.name().into()); }
    /// The clock for the next snap has run out.
    pub fn too_late(&mut self) { if self.refs() && !self.special() && self.guys.len() > 5 { let p = self.guys[5].p; self.throw_flag(Foul::Delay, 5, None, p); self.stop_dead(); } }
    /// A tackle just happened. Some ways of doing it are against the rules.
    pub fn rough(&mut self, i: usize, h: usize, how: Tackle, behind: bool) {
        if self.guys[i].off == self.guys[h].off { return; } let out = self.guys[h].p.x.abs() > HW + 0.4;
        if out { self.flag(Foul::Late, i, Some(h), 0.45); return; }
        let (foul, odds) = match how { Tackle::Suplex | Tackle::Toss => (Foul::Rough, 0.16), Tackle::Lift => (Foul::Rough, 0.10), Tackle::HipDrop => (Foul::HipDrop, 0.030), Tackle::Stick => (Foul::Targeting, 0.055), Tackle::Drag if behind => (Foul::Horse, 0.040), Tackle::Wrap => (Foul::Facemask, 0.028), _ => return }; self.flag(foul, i, Some(h), odds);
    }
    /// Little things that happen away from the ball, a few times a game.
    pub fn off_ball(&mut self, rig: &Rig, dt: f32) {
        if let Some(f) = &mut self.flag { f.t += dt; } if !self.refs() || self.phase != Phase::Live { return; } let live = self.t; let pass = self.play.kind == Kind::Pass && !self.ran;
        if self.special() { if self.boot.is_some_and(|b| b.held) && live > 1.0 { let r = self.dice(); if r < 0.012 * dt * self.calls { let h = self.holder(); let l: Vec<(usize, usize)> = (0..self.guys.len()).filter_map(|i| { let f = self.guys[i].foe?; (Some(i) != h && !self.guys[i].off && self.guys[f].off).then_some((i, f)) }).collect(); if let Some((a, b)) = l.first().copied() { self.throw_flag(Foul::Back, a, Some(b), self.guys[b].p); } } } return; }
        // Still coming when the ball is already gone: he runs into the passer.
        if self.thrown && matches!(self.ball, Ball::Air { t, tip: false, .. } if t < 0.55) && self.guys[5].up() { let q = self.guys[5].p; if let Some(i) = (11..self.guys.len()).find(|i| { let g = &self.guys[*i]; g.up() && g.foe.is_none() && g.p.distance(q) < 1.15 && (q - g.p).dot(g.v) > 1.5 && !(*i == self.ctl && !self.auto) }) { if self.flag(Foul::Passer, i, Some(5), 0.45 * dt) { let v = self.guys[i].v; let g = &mut self.guys[5]; let (t, f) = (g.look.tall(), g.look.heft()); g.anim.fall(rig, (g.v * 0.5 + v * 0.35).extend(0.0), (v * 0.45).extend(0.0), 1.1, t, f); g.throw = None; return; } } }
        // Blockers hang on when their man is about to get away.
        for i in 0..11 { if let Some(f) = self.guys[i].foe { if self.guys[i].lock < 0.25 && live > 0.8 && !self.guys[i].me && self.flag(Foul::Holding, i, Some(f), 0.0032 * dt) { return; } } }
        if pass && self.holder() == Some(5) && live > 0.9 { for i in 11..self.guys.len() { let Job::Man(r) = self.guys[i].job else { continue }; if i == self.ctl && !self.auto || self.guys[i].p.distance(self.guys[r].p) > 1.3 { continue; } let far = self.guys[r].p.y - self.start > 5.0 * YD; let k = 1.35 - self.guys[i].skill.cover; if self.flag(if far { Foul::Contact } else { Foul::DefHolding }, i, Some(r), 0.055 * k * dt) { /* It shows: he is knocked off his stride. */ self.guys[r].v *= 0.45; let d = (self.guys[r].p - self.guys[i].p).normalize_or(Vec2::Y); self.guys[r].v += d * 1.1; return; } } }
    }
    /// The ball got there and he didn't catch it: was he let?
    pub fn at_the_ball(&mut self, r: usize) { let (d, near) = self.near(self.guys[r].p, false); if near > 1.25 || self.guys[r].p.y < self.start + 1.0 { return; } let k = 1.4 - self.guys[d].skill.cover; if self.flag(Foul::Interference, d, Some(r), 0.24 * k) { return; } self.flag(Foul::Pushing, r, Some(d), 0.012); }
    /// Thrown where nobody is.
    pub fn thrown_away(&mut self) { if self.guys[5].p.x.abs() < 3.4 { let near = (11..self.guys.len()).any(|i| self.guys[i].p.distance(self.guys[5].p) < 3.0); if near { self.flag(Foul::Grounding, 5, None, 0.75); } } }
    /// How good it is for the side that had the ball: points, and what the next down is worth.
    fn worth_of(&self, t: &Then, side: usize) -> f32 {
        let ep = |at: f32, down: u32, gain: f32| at * 0.062 - 1.5 - [0.0, 0.0, 0.55, 1.35, 3.2][down.min(4) as usize] * (0.45 + gain / 14.0).min(1.5); let pts = (t.pts[side] as f32 - t.pts[1 - side] as f32) + if t.must == Some(Must::Point) { 0.95 } else { 0.0 };
        pts + match t.next { Some((s, at, _)) => { let v = if t.must.is_some() { 0.0 } else { ep(at, 1, 10.0) }; if s == side { v } else { -v } } None => ep(t.at, t.down, t.gain) }
    }
    /// How it all stands if it is taken.
    fn if_taken(&self, f: &Flag) -> Option<Then> {
        let b = self.before.clone()?; let end = self.now(); let n = f.foul.yards(); let up = |at: f32| n.min((99.5 - at) * 0.5).max(0.0); let back = |at: f32| n.min(at * 0.5);
        let scored = end.pts != b.pts; let mut t;
        if f.foul.from() == From::End && !scored && end.must.is_none() {
            t = end; match &mut t.next { // The ball went over: it counts against or for whoever has it now.
                Some((s, at, _)) if !(!f.off && *s != b.has && self.down > 4) => { let his = (*s == b.has) == f.off; *at = if his { *at - back(*at) } else { *at + up(*at) }; }
                _ if f.off => { let d = back(t.at); t.at -= d; t.gain += d; }
                // From the end of a gain, but never worse than from where it began.
                _ => { t.next = None; t.at = t.at.max(b.at); t.at += up(t.at); t.down = 1; t.gain = 10f32.min(100.0 - t.at); } }
            return Some(t);
        }
        if f.foul.from() == From::End && scored { return None; }
        t = b.clone(); if t.must == Some(Must::Punt) || t.must == Some(Must::Field) || f.foul == Foul::Kicker { t.must = None; } else if t.must.is_some() || self.special() { /* On a return: from where it ended. */ let mut e = end; if scored { e = b.clone(); e.must = None; e.next = Some((1 - b.has, 25.0, true)); return Some(e); } if let Some((_, at, _)) = &mut e.next { *at -= back(*at); } return Some(e); }
        if f.off { let d = back(t.at); t.at -= d; t.gain += d; if matches!(f.foul, Foul::Grounding | Foul::Forward) { t.down += 1; if t.down > 4 { t.next = Some((1 - t.has, 100.0 - t.at, true)); } } }
        else { let d = if f.foul == Foul::Interference { ((f.spot.y / YD + 50.0).min(99.0) - t.at).max(1.0) } else { up(t.at) }; t.at += d; t.gain -= d; let auto = !matches!(f.foul, Foul::Offside); if auto || t.gain <= 0.0 { t.down = 1; t.gain = 10f32.min(100.0 - t.at); } }
        Some(t)
    }
    /// Whether the side it was done to does better with it, and whether it has a choice at all.
    pub fn weigh(&mut self) { let Some(f) = self.flag else { return }; let side = self.before.as_ref().map_or(0, |b| b.has); let hurt = if f.off { 1.0 } else { -1.0 }; let good = f.foul.dead() || self.if_taken(&f).is_some_and(|a| (self.worth_of(&a, side) - self.worth_of(&self.now(), side)) * hurt < 0.0); self.flag = Some(Flag { good, ..f }); }
    /// He can choose when it was done to his side and there is something to choose.
    pub fn may_choose(&self) -> bool { self.flag.is_some_and(|f| { let b = self.before.as_ref().map_or(0, |b| b.has); let theirs = if f.off { b } else { 1 - b }; theirs != self.mine && !f.foul.dead() && !self.auto && self.solo.is_none() && self.if_taken(&f).is_some() }) }
    /// The referee has given it. What is played next depends on what was chosen.
    pub fn rule_on(&mut self, take: bool) {
        let Some(mut f) = self.flag else { return }; if f.call != Call::Up { return; } let n = self.if_taken(&f); let take = take && n.is_some(); f.call = if take { Call::Taken } else { Call::Declined }; self.flag = Some(f);
        if let (true, Some(t)) = (take, n) { self.log.flag = Some((f.off, f.foul.yards() as i32)); self.log.void = f.foul.from() != From::End; let was = self.at; let first = !f.off && t.down == 1; let kept = t.next; self.go_to(&t); let moved = (self.at - self.before.as_ref().map_or(was, |b| b.at)).abs().round(); let _ = moved; self.review = None; self.say = format!("{}, {}", title(f.foul.name()), if f.foul == Foul::Interference { "ball at the spot".to_string() } else { format!("{} yards", f.foul.yards()) }); if first && kept.is_none() { self.say += ", first down"; } self.stop = true; } else { self.say = format!("{} declined", title(f.foul.name())); }
        self.phase = Phase::Dead(1.2); self.calm = self.calm.max(3.0);
    }
    /// Ring and name for the picture: his number, his side.
    pub fn culprit(&self) -> Option<(usize, String)> { let f = self.flag?; let g = &self.guys[f.by]; let b = self.before.as_ref()?.has; let s = if g.off { b } else { 1 - b }; Some((f.by, format!("#{} {}, {}", g.look.num, g.who.last, crate::teams::all()[self.teams[s]].name))) }
}
fn title(s: &str) -> String { let l = s.to_lowercase(); let mut c = l.chars(); c.next().map_or(String::new(), |a| a.to_uppercase().collect::<String>() + c.as_str()) }
/// Off, now and then, or as often as on Sundays and more.
pub const HOW: [&str; 3] = ["Off", "Normal", "Strict"]; pub const OFTEN: [f32; 3] = [0.0, 1.0, 2.0];
const _: f32 = GOAL;

/// The yellow cloth itself, lying where it was thrown.
pub fn cloth(p: &egui::Painter, q: egui::Pos2, size: f32, t: f32) { let k = (t / 0.55).min(1.0); let q = q - egui::vec2(0.0, (1.0 - k) * k * 4.0 * size * 9.0 + (1.0 - k) * size * 4.0); let a = (1.0 - k) * 9.0; let l: Vec<egui::Pos2> = [(-1.0f32, -0.35f32), (-0.1, -0.75), (0.95, -0.40), (0.70, 0.45), (-0.2, 0.30), (-0.85, 0.60)].iter().map(|(x, y)| q + egui::vec2(x * a.cos() - y * a.sin(), (x * a.sin() + y * a.cos()) * 0.75) * size).collect(); for w in 1..5 { p.add(egui::Shape::convex_polygon(vec![l[0], l[w], l[(w + 1).min(5)]], egui::Color32::from_rgb(255, 214 - w as u8 * 9, 20), egui::Stroke::NONE)); } }
#[cfg(test)] mod t { use super::*;
    /// Whole games with the referees out: about as many flags as on a Sunday, every kind makes sense, and the downs still add up.
    #[test] fn flags_in_whole_games() {
        let rig = std::sync::Arc::new(Rig::load()); let l: Vec<_> = (0..4u64).map(|c| { let rig = rig.clone(); std::thread::spawn(move || { let mut seen: Vec<(Foul, bool)> = vec![]; let mut plays = 0; for s in 0..2u64 { let mut g = Game::new([(c * 7 + s) as usize % 32, (c * 5 + s * 3 + 9) as usize % 32], 1, 300.0, 40 + c * 1000 + s, &rig); g.calls = 1.0; g.open(); g.auto = true; let mut n = 0;
            while g.phase != Phase::Over && n < 220 { g.pick_plays(None); g.line_up(&rig); g.snap(); let mut k = 0; while g.phase == Phase::Live && k < 1800 { g.tick(&rig, 1.0 / 60.0); k += 1; } if g.phase == Phase::Live { g.whistle(None, true); } n += 1; let was = g.now();
                if g.flag.is_some() { g.review = None; g.weigh(); let f = g.flag.unwrap(); g.rule_on(f.good); let f = g.flag.unwrap(); seen.push((f.foul, f.call == Call::Taken)); if f.call == Call::Taken { if f.foul.dead() { let b = g.before.clone().unwrap(); assert_eq!(b.pts, g.pts); assert!((b.at - g.at).abs() <= 5.01); } } else { assert_eq!(was.pts, g.pts); assert_eq!(was.at, g.at); } }
                assert!((0.0..=100.0).contains(&g.at) && g.gain > 0.0 && (1..=5).contains(&g.down), "{:?} left {} {} {}", g.flag, g.at, g.gain, g.down); g.advance(); assert!(g.phase == Phase::Over || g.down <= 4 && g.flag.is_none()); } plays += n; assert!(n < 220, "never ends"); } (seen, plays) }) }).collect();
        let mut all = std::collections::BTreeMap::new(); let (mut n, mut took, mut plays) = (0, 0, 0); for h in l { let (s, p) = h.join().unwrap(); plays += p; for (f, t) in s { *all.entry(f.name()).or_insert(0) += 1; n += 1; took += t as i32; } } println!("flags: {n} in {plays} plays, {took} taken: {all:?}"); let k = n as f32 / plays as f32; assert!((0.03..0.16).contains(&k)); assert!(all.len() > 5);
    }
    /// What each costs, worked out by hand.
    #[test] fn yards_and_downs() {
        let rig = Rig::load(); let mut case = |foul: Foul, by: usize, end: (f32, u32, f32), want: (f32, u32, f32)| { let mut g = Game::new([10, 11], 1, 300.0, 5, &rig); g.must = None; g.has = 1; g.at = 30.0; g.down = 2; g.gain = 7.0; g.calls = 1.0; g.pick_plays(Some(0)); g.line_up(&rig); g.note(); let p = vec2(0.0, (50.0 - 50.0) * YD); g.throw_flag(foul, by, None, p); (g.at, g.down, g.gain) = end; g.phase = Phase::Dead(1.0); g.rule_on(true); assert_eq!((g.at.round(), g.down, g.gain.round()), want, "{}", foul.name()); };
        case(Foul::Holding, 2, (38.0, 1, 10.0), (20.0, 2, 17.0)); case(Foul::Offside, 12, (30.0, 2, 7.0), (35.0, 2, 2.0)); case(Foul::Facemask, 14, (34.0, 3, 3.0), (49.0, 1, 10.0)); case(Foul::Interference, 17, (30.0, 3, 7.0), (50.0, 1, 10.0)); case(Foul::Grounding, 5, (30.0, 3, 7.0), (20.0, 3, 17.0)); case(Foul::DefHolding, 17, (30.0, 3, 7.0), (35.0, 1, 10.0));
    }
}
