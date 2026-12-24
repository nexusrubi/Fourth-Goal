//! Whistles, downs, points and the clock.
use crate::{body::*, book::*, play::*, stadium::YD};
impl Game {
    pub fn note_catch(&mut self, i: usize) { let g = &self.guys[i]; if g.me { match g.who.pos.as_str() { "RB" => self.stat[3] += 1, _ => self.stat[0] += 1 } self.worth += 3.0; } if self.guys[5].me && self.guys[5].off { self.stat[0] += 1; self.worth += 1.0; } }
    /// The play is over. `y` is where the ball was, or nothing for an incomplete pass.
    pub fn whistle(&mut self, y: Option<f32>, inc: bool) {
        if self.phase != Phase::Live { return; } self.phase = Phase::Dead(0.0); self.ev.push(Ev::Whistle); let hold = self.holder(); let kept = hold.is_none_or(|h| self.guys[h].off); let at = y.map_or(self.at, |y| (y / YD + 50.0).clamp(0.0, 100.0)); let from = self.at; let yards = (at - from).round() as i32; self.stop = inc;
        if inc { self.down += 1; self.say = "Incomplete".into(); }
        else if !kept { self.ev.push(Ev::Over); let spot = (100.0 - at).max(1.0); let spot = if at >= 100.0 { 20.0 } else { spot }; self.say = match hold { Some(h) if self.thrown && !self.caught => format!("Intercepted by {}", self.guys[h].who.last), _ => "Turnover".into() }; self.next = Some((1 - self.has, spot, true)); self.stop = true; self.end_down(); return; }
        else if at <= 0.0 { self.ev.push(Ev::Safety); self.pts[1 - self.has] += 2; self.say = "Safety".into(); self.next = Some((1 - self.has, 45.0, true)); self.stop = true; self.end_down(); return; }
        else {
            let sack = hold == Some(5) && self.play.kind == Kind::Pass && !self.caught && at < from; if let Some(i) = self.down_by { self.ev.push(if sack { Ev::Sack(i) } else { Ev::Tackle(i) }); if self.guys[i].me && !self.guys[i].off { self.stat[0] += 1; self.worth += 1.5; let p = self.guys[i].who.pos.clone(); if at < from && matches!(p.as_str(), "DE" | "LB") { self.stat[1] += 1; self.worth += 2.0; if sack { self.stat[2] += 1; self.worth += 5.0; } } } }
            self.book(yards); self.at = at.clamp(0.5, 99.5); self.gain -= at - from; let first = self.gain <= 0.0; if first { self.down = 1; self.gain = 10f32.min(100.0 - self.at); } else { self.down += 1; }
            let who = hold.map_or(String::new(), |h| self.guys[h].who.last.clone()); let n = if yards.abs() == 1 { "yard" } else { "yards" }; self.say = if sack { let by = self.down_by.map_or(String::new(), |i| self.guys[i].who.last.clone()); format!("Sack by {by}, {yards} {n}") } else if self.caught { format!("{} to {who}, {yards} {n}", self.guys[5].who.last) } else { format!("{who}, {yards} {n}") }; self.ev.push(Ev::Gain(yards, first)); }
        if self.down > 4 { self.next = Some((1 - self.has, (100.0 - self.at).clamp(1.0, 99.0), true)); self.stop = true; self.say = "Turnover on downs".into(); } self.end_down();
    }
    /// Yards for the man being played.
    fn book(&mut self, yards: i32) { let y = yards.max(0) as u32; if let Some(h) = self.holder() { let g = &self.guys[h]; if g.me && g.off { match g.who.pos.as_str() { "RB" if self.caught => self.stat[4] += y, "RB" => { self.stat[0] += 1; self.stat[1] += y; } "WR" | "TE" => { self.stat[2] += y; self.stat[4] = self.stat[4].max(y); } _ => {} } self.worth += y as f32 * 0.22; } } if self.caught && self.guys[5].me { self.stat[2] += y; self.worth += y as f32 * 0.14; } }
    pub fn score_td(&mut self, h: usize) {
        let off = self.guys[h].off; let side = if off { self.has } else { 1 - self.has }; self.phase = Phase::Dead(0.0); self.ev.push(Ev::Touchdown); self.stop = true; if off { let y = (100.0 - self.at).round() as i32; self.book(y); } if self.guys[h].me { let k = match self.guys[h].who.pos.as_str() { "RB" => 2, "CB" | "S" => 4, _ => 3 }; self.stat[k] += 1; self.worth += 10.0; } if self.caught && off && self.guys[5].me { self.stat[3] += 1; self.worth += 7.0; }
        let xp = self.dice() < 0.95; self.pts[side] += 6 + xp as u32; self.say = format!("Touchdown {}", self.guys[h].who.last); self.next = Some((1 - side, 35.0, true)); self.end_down();
    }
    pub fn kicked(&mut self, good: bool) { if self.phase != Phase::Live { return; } self.phase = Phase::Dead(0.0); self.ev.push(Ev::Good(good)); self.stop = true; let far = (100.0 - self.at + 17.0).round(); if good { self.pts[self.has] += 3; } self.say = format!("{far} yard field goal is {}", if good { "good" } else { "no good" }); self.next = Some((1 - self.has, if good { 35.0 } else { (100.0 - self.at + 7.0).clamp(20.0, 99.0) }, true)); self.end_down(); }
    pub fn punted(&mut self, y: f32) { if self.phase != Phase::Live { return; } self.phase = Phase::Dead(0.0); let at = y / YD + 50.0; let far = (at - self.at).round(); self.say = format!("{far} yard punt"); self.stop = true; self.next = Some((1 - self.has, if at >= 99.0 { 20.0 } else { (100.0 - at).max(2.0) }, true)); self.end_down(); }
    fn end_down(&mut self) { if self.clock <= 0.0 { self.clock = 0.0; } }
    /// On to the next one, once everyone has seen how this one ended.
    pub fn advance(&mut self) {
        self.judge(); self.toes = None;
        if let Some((s, at, _)) = self.next.take() { self.has = s; self.at = at; self.down = 1; self.gain = 10f32.min(100.0 - at); }
        if !self.stop { let run = if self.quarter % 2 == 0 && self.clock < 60.0 { 6.0 } else { 17.0 }; self.clock = (self.clock - run).max(0.0); }
        self.play_clock = 25.0; let tied = self.pts[0] == self.pts[1];
        if self.quarter >= 5 && !tied { self.finish(); return; }
        if self.clock <= 0.0 {
            self.ev.push(Ev::Quarter(self.quarter)); if self.quarter >= 4 && !tied { self.finish(); return; }
            self.quarter += 1; self.clock = self.length; if self.quarter == 3 || self.quarter >= 5 { self.has = if self.quarter == 3 { 1 - self.first_ball() } else { (self.dice() < 0.5) as usize }; self.at = 35.0; self.down = 1; self.gain = 10.0; self.outs = [3; 2]; }
        }
    }
    fn first_ball(&self) -> usize { self.opened }
    fn finish(&mut self) { self.phase = Phase::Over; self.ev.push(Ev::Final); }
    /// A whole possession at once, for when the man being played is on the bench.
    pub fn skip_drive(&mut self) -> String {
        let side = self.has; let name = &crate::teams::all()[self.teams[side]].name.clone(); let d = crate::teams::all()[self.teams[side]].rate - crate::teams::all()[self.teams[1 - side]].rate; let r = self.dice() - d * 0.008 - (self.at - 35.0) * 0.006; self.stop = true; let used = (self.length * (0.18 + self.dice() * 0.35)).min(self.clock); self.clock -= used;
        let (s, at) = if r < 0.24 { self.pts[side] += 7; (format!("{name} score a touchdown"), 35.0) } else if r < 0.42 { self.pts[side] += 3; (format!("{name} kick a field goal"), 35.0) } else if r < 0.54 { (format!("{name} turn it over"), 30.0 + self.dice() * 35.0) } else { (format!("{name} punt"), 15.0 + self.dice() * 22.0) }; self.next = Some((1 - side, at, true)); self.advance(); s
    }
    /// Playing as one man, whether he is out there now.
    pub fn on_field(&self) -> bool { self.solo.is_none() || self.guys.iter().any(|g| g.me) }
    /// Everything that happens while he is on the bench, all at once, up to his next snap. Says what he missed.
    pub fn to_me(&mut self, rig: &Rig) -> Vec<String> {
        let mut said = vec![]; let Some(m) = &self.solo else { return said }; let off = matches!(m.pos.as_str(), "QB" | "RB" | "WR" | "TE");
        for _ in 0..40 {
            if self.phase == Phase::Over { break; }
            if self.on_offense() != off { let s = self.skip_drive(); said.push(s); continue; }
            self.pick_plays(None); self.line_up(rig); if self.on_field() { break; }
            // A kick, or a grouping he has no part in: it plays out without him.
            self.auto = true; self.snap(); let mut k = 0; while self.phase == Phase::Live && k < 500 { self.tick(rig, 1.0 / 30.0); k += 1; } if self.phase == Phase::Live { self.whistle(None, true); } self.auto = false; self.ev.clear(); said.push(self.say.clone()); self.advance();
        }
        said
    }
    pub fn grade(&self) -> u32 { (54.0 + self.worth * 1.05).clamp(40.0, 99.0) as u32 }
    /// Plays by itself until it is over, without drawing, for checking.
    pub fn alone(&mut self, rig: &Rig, most: usize) -> usize {
        self.auto = true; let mut n = 0; while self.phase != Phase::Over && n < most { self.pick_plays(None); self.line_up(rig); self.snap(); let mut k = 0; while self.phase == Phase::Live && k < 1800 { self.tick(rig, 1.0 / 60.0); k += 1; } if self.phase == Phase::Live { self.whistle(None, true); } self.advance(); n += 1; } n
    }
}
#[cfg(test)]
mod t {
    use super::*;
    use crate::stadium::HW;
    #[test] fn goes_up_between_two() {
        let rig = Rig::load(); let mut g = Game::new([10, 11], 1, 180.0, 77, &rig); g.stage_moss(&rig); let mut t = 0.0f32; let mut last = -1.0; let mut top = 0.0f32;
        for _ in 0..700 { if g.phase == Phase::Set && g.t > 0.8 { g.act(Act::Snap); } g.tick(&rig, 1.0 / 30.0); t += 1.0 / 30.0; for e in std::mem::take(&mut g.ev) { if !matches!(e, Ev::Step(_)) { println!("{t:.2} {e:?}"); } } let h = |k: usize| g.guys[k].p; top = top.max(g.guys[6].anim.pose.at[0].z); if t - last > 0.4 || matches!(g.ball, Ball::Air { .. }) && t - last > 0.15 { last = t; println!("{t:.2} qb {:.1} wr {:.1} jump {:?} db17 {:.1} db20 {:.1} ball {:.1} hip {:.2}", h(5), h(6), g.guys[6].jump, h(17), h(20), g.spot(&rig).0, g.guys[6].anim.pose.at[0].z); } if matches!(g.phase, Phase::Dead(x) if x > 1.5) { break; } }
        assert!(g.say.starts_with("Touchdown") && top > 1.3, "{} {top}", g.say);
    }
    #[test] fn gets_up_like_a_man() {
        let rig = Rig::load(); let mut out = vec![]; for k in 0..8 { let a = k as f32 * 0.785; let mut g = Anim::new(&rig); let d = Drive { yaw: a, ..Default::default() }; for _ in 0..20 { g.tick(&rig, &d, 1.0 / 60.0); } let push = glam::Vec2::from_angle(a * 1.7) * 3.0; g.fall(&rig, push.extend(0.0), glam::Vec3::ZERO, 1.2, 1.0, 0.0);
            let (mut t, mut fast, mut low, mut up) = (0.0f32, 0.0f32, 9.0f32, 0.0f32); let mut worst = (0, 0.0, false); let mut was = g.pose.at; let mut began = 0.0; while t < 7.0 { if began == 0.0 && t > 2.2 { g.get_up(); began = t; } let dr = Drive { pos: g.stood.map_or(glam::Vec2::ZERO, |s| s.0), yaw: g.stood.map_or(a, |s| s.1), ..Default::default() }; g.tick(&rig, &dr, 1.0 / 60.0); t += 1.0 / 60.0; if began > 0.0 { for b in 0..NB { fast = fast.max(g.pose.at[b].distance(was[b]) * 60.0); if g.pose.at[b].z < low { low = g.pose.at[b].z; worst = (b, t - began, g.rise.is_some()); } } if g.stood.is_some() && up == 0.0 { up = t - began; } } was = g.pose.at; }
            let head = g.pose.at[rig.id.head].z; println!("way {k}: on his feet after {up:.2}s, fastest part {fast:.1} m/s, lowest {low:.2}, head at {head:.2}, lowest was {worst:?} {}", rig.bones[worst.0].name); out.push(up > 1.0 && up < 3.3 && fast < 8.0 && low > -0.08 && head > 1.4); } assert!(out.iter().all(|x| *x));
    }
    #[test] fn arms_stay_round_him() {
        let rig = Rig::load(); for how in [Tackle::Wrap, Tackle::HipDrop, Tackle::Drag, Tackle::Ankle, Tackle::Lift, Tackle::Suplex, Tackle::Toss] { let mut g = Game::new([10, 11], 1, 180.0, 5, &rig); g.stage_drill(&rig, how); let (mut on, mut all, mut early) = (0, 0, 0);
            for _ in 0..400 { g.tick_drill(&rig, 1.0 / 60.0); let far = g.guys[16].p.distance(g.guys[10].p); if let (Some(t), Some(c)) = (&g.guys[16].anim.doll, &g.guys[10].anim.doll) { if t.up.is_none() && c.up.is_none() && t.t > 0.25 && c.t > 0.25 && c.t < 2.0 { all += 1; let near = |h: usize| [(0, 3), (3, 6), (1, 12), (2, 13), (12, 14), (13, 15), (4, 5)].iter().map(|&(a, b)| { let (a, b) = (c.p[a], c.p[b]); let d = b - a; let k = ((t.p[h] - a).dot(d) / d.length_squared()).clamp(0.0, 1.0); t.p[h].distance(a + d * k) }).fold(9.0, f32::min); if near(10) < 0.32 && near(11) < 0.32 { on += 1; } } } else if how != Tackle::Ankle && far > 3.0 && g.guys[16].up() { let p = &g.guys[16].anim.pose; let f = way_of(g.guys[16].yaw); let out = |i: usize| (p.at[rig.id.hand[i]] - p.at[rig.id.up[i]]).truncate().dot(f); if out(0) > 0.35 && out(1) > 0.35 { early += 1; } } }
            println!("{how:?}: both hands on him {on} of {all} frames, arms out early {early}"); assert!(all > 20 && on * 10 >= all * 8 && early == 0, "{how:?}"); }
    }
    /// No leg through a belly, no arm bent where arms don't go.
    #[test] fn joints_and_bodies_hold() {
        let rig = Rig::load(); let mut ok = true; for k in 0..10 { let mut g = Game::new([10, 11], 1, 180.0, 5 + k as u64, &rig); let (a, b) = if k == 5 { g.stage_snag(&rig); (17, 6) } else if k == 6 { g.stage_flip(&rig); (6, 17) } else { g.stage_drill(&rig, [Tackle::Wrap, Tackle::HipDrop, Tackle::Drag, Tackle::Ankle, Tackle::Stick, Tackle::Wrap, Tackle::Wrap, Tackle::Lift, Tackle::Suplex, Tackle::Toss][k]); (10, 16) };
            let mut knees = vec![]; let (mut deep, mut far, mut n, mut bad) = ((0.0f32, 0, 0.0), (0.0f32, 0, 0.0), 0, 0); for _ in 0..330 { g.tick_drill(&rig, 1.0 / 60.0); for i in [a, b] { if let Some(d) = &g.guys[i].anim.doll { if d.t < 0.12 { continue; } if k == 5 && i == a { if let Some(x) = d.body.knee() { knees.push(x as i32); } } n += 1; let (x, y, p, j) = d.body.wrong(); if x > 0.04 || y > 12.0 { bad += 1; } if x > deep.0 { deep = (x, p, d.t); } if y > far.0 { far = (y, j, d.t); } } } }
            println!("drill {k}: {n} frames, {bad} bad, deepest {deep:.3?}, most past a joint {far:.1?} knees {knees:?}"); ok &= n > 60 && bad * 50 <= n; } assert!(ok);
    }
    #[test] fn nobody_is_flung() {
        let rig = Rig::load(); let mut g = Game::new([10, 11], 1, 600.0, std::env::var("SEED").map_or(31337, |x| x.parse().unwrap()), &rig); g.auto = true; let (mut n, mut worst, mut rise, mut fast) = (0, 0.0f32, 0.0f32, 0.0f32); let mut styles = std::collections::BTreeMap::new();
        for _ in 0..90 { g.pick_plays(None); g.line_up(&rig); g.snap(); let mut from: Option<(usize, f32, f32, f32)> = None; for _ in 0..900 { let v: Vec<f32> = g.guys.iter().map(|x| x.v.length()).collect(); let before = g.down_by; let had = g.holder(); g.tick(&rig, 1.0 / 60.0); if let (None, Some(i)) = (before, g.down_by) { /* The runner, whichever side he is on: a tackler is carried along by a faster man. */ if let Some(h) = had.filter(|h| *h != i && g.guys[*h].anim.loose()) { *styles.entry(g.grab.last().map_or("Stick".into(), |x| format!("{:?}", x.2))).or_insert(0) += 1; from = Some((h, v[h].max(v[i]), g.guys[h].anim.doll.as_ref().unwrap().p[0].z, 0.0)); n += 1; } }
            if let Some((h, v0, z0, t)) = &mut from { if let Some(d) = &g.guys[*h].anim.doll { *t += 1.0 / 60.0; if *t < 1.5 { worst = worst.max(d.p.iter().map(|q| q.z).fold(0.0, f32::max)); rise = rise.max(d.p[0].z - *z0); /* Anyone who topples over gets to about 3 m/s on the way down. */ let s = d.body.pace() - v0.max(3.0); if s > fast + 0.2 || s > 0.4 && s > fast { println!("{t:.2}s after {:?}: {s:.1} m/s from {v0:.1}, grab {:?}, doll {:.2} trip {:?} close {:?}", g.down_by, g.grab, d.t, d.body.trip, g.guys.iter().enumerate().filter(|(k, x)| k != h && x.p.distance(g.guys[*h].p) < 1.3).map(|(k, x)| (k, x.v.length(), x.anim.loose())).collect::<Vec<_>>()); } fast = fast.max(s); } } }
            if let Phase::Dead(t) = g.phase { if t > 1.5 { break; } } } if g.phase == Phase::Live { g.whistle(None, true); } g.advance(); }
        println!("{n} tackles {styles:?}, highest part {worst:.2} m, hips rose {rise:.2} m, sped up by {fast:.2} m/s"); assert!(n > 25 && rise < 1.0 && fast < 0.5 && worst < 2.70 && styles.len() >= 4);
    }
    /// Past the sideline is out, wherever it is along the field, and nobody gets as far as the wall.
    #[test] fn the_field_has_edges() {
        let rig = Rig::load(); for (x, y, want) in [(HW + 0.5, 54.0 * YD, false), (3.0, 61.0 * YD, false), (HW - 0.5, 54.0 * YD, true)] { let mut g = Game::new([10, 11], 1, 180.0, 5, &rig); g.at = 80.0; g.pick_plays(Some(1)); g.line_up(&rig); g.snap(); g.ran = true; g.ball = Ball::Held(6); g.guys[6].p = glam::vec2(x, y); let was = g.pts; g.tick(&rig, 1.0 / 60.0); assert_eq!(g.pts != was, want, "at {x} {y}: {}", g.say); }
        let mut g = Game::new([10, 11], 1, 180.0, 5, &rig); g.pick_plays(Some(1)); g.line_up(&rig); g.snap(); g.ctl = 6; for k in 0..900 { g.stick = if k < 450 { glam::vec2(-1.0, 0.3) } else { glam::vec2(0.2, 1.0) }; g.tick(&rig, 1.0 / 60.0); for q in &g.guys { assert!(q.anim.loose() || q.p.x.abs() < HW + 3.7 && q.p.y.abs() < 60.0 * YD + 8.1, "{:?}", q.p); } }
    }
    /// One man all game: every snap has him in it, and the rest goes by at once. Asking for the ball and going after it work.
    #[test] fn only_his_own_snaps() {
        let rig = std::sync::Arc::new(Rig::load()); let l: Vec<_> = [0usize, 1, 2, 3, 4, 5, 6, 7].map(|pos| { let rig = rig.clone(); std::thread::spawn(move || {
            let mut g = Game::new([10, 11], 1, 60.0, 11 + pos as u64, &rig); let name = crate::career::POS[pos].0; g.solo = Some(crate::roster::Player { team: 11, pos: name.into(), depth: 1, num: 1, first: "A".into(), last: "Tester".into(), inches: 73, pounds: 205, years: 4, pick: 8, tone: Default::default(), ovr: 0, rates: vec![], own: None });
            let (mut n, mut asked, mut to_him, mut went, mut got) = (0, 0, 0, 0, 0); g.to_me(&rig); while g.phase != Phase::Over && n < 60 { assert!(g.guys[g.ctl].me, "{name} is not in it"); assert_eq!(g.on_offense(), pos < 4); g.act(Act::Snap); let mut k = 0; let mut tried = false;
                while g.phase == Phase::Live && k < 900 { let c = g.ctl; if pos == 0 && k == 100 { g.act(Act::Throw(7, false)); } if pos == 0 && g.holder() == Some(5) && k > 160 { g.stick = glam::vec2(0.0, 1.0); } else { g.stick = glam::Vec2::ZERO; } if g.can_call() && k > 50 { g.act(Act::Call); asked += 1; } if g.can_catch() && !tried { tried = true; went += 1; g.act(Act::Catch([Grab::High, Grab::Safe, Grab::Run][n % 3])); assert!(g.grab_as.is_some()); } g.tick(&rig, 1.0 / 60.0); for e in std::mem::take(&mut g.ev) { match e { Ev::Throw(_) if g.plan.is_some_and(|q| q.0 == c) => to_him += 1, Ev::Catch(i, _) if i == c => got += 1, _ => {} } } k += 1; }
                if g.phase == Phase::Live { g.whistle(None, true); } g.advance(); g.to_me(&rig); n += 1; }
            (format!("{name}: {n} snaps, asked {asked}, thrown to {to_him}, went for {went}, caught {got}, {:?}", g.pts), g.phase == Phase::Over, pos, to_him, got) }) }).into_iter().collect();
        for h in l { let (s, over, pos, to, got) = h.join().unwrap(); println!("{s}"); assert!(over); if pos == 2 { assert!(to > 0 && got > 0); } }
    }
    #[test] fn taken_away_to_win_it() { let rig = Rig::load(); let mut g = Game::new([10, 11], 1, 180.0, 77, &rig); g.stage_steal(&rig); for _ in 0..60 { g.tick(&rig, 1.0 / 60.0); } g.snap(); let mut k = 0; while g.phase == Phase::Live && k < 900 { g.tick(&rig, 1.0 / 60.0); k += 1; } assert!(g.say.starts_with("Intercepted"), "{}", g.say); assert!(g.guys[17].p.y > 50.0 * YD); g.advance(); assert!(g.phase == Phase::Over && g.pts[1] > g.pts[0]); }
    #[test] fn plays_like_football() {
        let rig = Rig::load(); let r = std::sync::Arc::new(rig); let l: Vec<_> = (0..4u64).map(|s| { let rig = r.clone(); std::thread::spawn(move || { let mut out = vec![]; let mut g = Game::new([10, 11], 1, 240.0, s * 99991 + 7, &rig); let (mut c, mut a, mut sk, mut pk, mut td, mut fm, mut runs, mut ry, mut py, mut stuck) = (0, 0, 0, 0, 0, 0, 0, 0, 0, 0); g.auto = true; let mut n = 0;
            while g.phase != Phase::Over && n < 170 { g.pick_plays(None); g.line_up(&rig); g.ev.clear(); g.snap(); let mut k = 0; while g.phase == Phase::Live && k < 1500 { g.tick(&rig, 1.0 / 60.0); k += 1; } if k >= 1500 { println!("STUCK {} {:?} loose {} beat {:.1} off {}", g.play.name, g.ball, g.holder().map_or(false, |h| g.guys[h].anim.loose()), 0.0, g.holder().map_or(99, |h| h)); for (i, x) in g.guys.iter().enumerate() { if g.holder().is_some_and(|h| x.p.distance(g.guys[h].p) < 4.0) { println!("   {i} {:?} p {:.1} v {:.1} up {} foe {:?} hip {:.2}", x.job, x.p, x.v, x.up(), x.foe, x.anim.pose.at[0].z); } } stuck += 1; g.whistle(None, true); } let pass = g.play.kind == Kind::Pass; let run = matches!(g.play.kind, Kind::Run(_)); if run { runs += 1; } for e in &g.ev { match e { Ev::Throw(_) => a += 1, Ev::Catch(..) => c += 1, Ev::Sack(i) => { sk += 1; if std::env::var("SAY").is_ok() { println!("sack at {:.1} s of {} by {i}, hurry {:.1}, {:?}, wound {}", g.t, g.play.name, g.hurry, g.cover, g.thrown); } } Ev::Pick(_) => pk += 1, Ev::Touchdown => td += 1, Ev::Fumble => fm += 1, Ev::Gain(y, _) => if run { ry += y } else if pass { py += y }, _ => {} } } g.advance(); n += 1; }
            out.push(format!("{:?} plays {n} | {c}/{a} {py} yd, sacks {sk}, picks {pk}, td {td}, fumbles {fm}, runs {runs} {ry} yd, stuck {stuck}", g.pts)); (out, stuck, g.phase == Phase::Over, a, c) }) }).collect();
        for h in l { let (o, stuck, over, a, c) = h.join().unwrap(); println!("{}", o.join("\n")); assert!(over && stuck == 0); assert!(a > 10 && c * 3 > a); }
    }
}
#[cfg(test)] mod lay { use super::*; use crate::{body::*, stadium::HW};
    #[test] fn dive_meets_ball() { let rig = Rig::load(); for k in [1, 3, 4] { let mut g = Game::new([10, 11], 1, 180.0, 44, &rig); g.stage_lay(&rig, k); for n in 0..110 { g.tick_drill(&rig, 1.0 / 60.0); if (80..104).contains(&n) && std::env::var("SAY").is_ok() { let a = &g.guys[6].anim; println!("{k} {n} hands {:.2} ball {:.2} faces {:.2} held {} sh {:.2}", crate::grip::cup(&rig, &a.pose, 1.0), g.spot(&rig).0, a.pose.rot[rig.id.spine[2]] * -glam::Vec3::Y, g.holder().is_some(), a.pose.at[rig.id.up[0]]); } } assert_eq!(g.holder(), Some(6), "he came up empty, {k}"); } }
    /// The passer turns to where he throws, and leads a man who goes his own way instead of the way it was drawn.
    #[test] fn throws_the_right_way() {
        let rig = Rig::load(); let (mut n, mut good, mut faced) = (0, 0, 0); for s in 0..24u64 { let mut g = Game::new([10, 11], 1, 180.0, 60 + s * 7, &rig); g.pick_plays(Some(s as usize % 4)); if g.play.kind != crate::book::Kind::Pass { continue; } g.line_up(&rig); g.ctl = 6 + s as usize % 3; let c = g.ctl; g.solo = Some(g.guys[c].who.clone()); g.snap(); let way = glam::vec2(if s % 2 == 0 { 0.8 } else { -0.8 }, 0.6); let mut to = None;
            for k in 0..260 { if g.phase != Phase::Live { break; } g.stick = way * if k > 20 { 1.0 } else { 0.0 }; if k == 80 { let me = g.ctl; g.ctl = 5; g.act(Act::Throw(c, false)); g.ctl = me; to = g.plan.map(|q| (q.2, g.guys[c].p, g.guys[c].v)); } g.tick(&rig, 1.0 / 60.0);
                for e in std::mem::take(&mut g.ev) { if let Ev::Throw(_) = e { let Ball::Air { v, .. } = g.ball else { continue }; let f = way_of(g.guys[5].yaw); let ok = f.dot(v.truncate().normalize_or_zero()) > 0.80; faced += ok as usize; n += 1; if let Some((at, p, w)) = to { let lead = at - p; let on = lead.normalize_or_zero().dot(w.normalize_or_zero()) > 0.6 || lead.length() < 1.0 || at.x.abs() > HW - 1.0; good += on as usize; if !on || !ok { println!("{s}: from {p:.1} going {w:.1} thrown to {at:.1}, facing {f:.2} ball {v:.1}"); } } } } } }
        println!("{n} throws, {good} led the right way, {faced} facing it"); assert!(n > 5 && good * 10 >= n * 9 && faced * 10 >= n * 9); }     /// Hands go up in front of him for the ball. They never swing back behind his chest.
    #[test] fn arms_go_up_for_it() {
        let rig = Rig::load(); let (mut n, mut back, mut high, mut late, mut open) = (0, 0, 0, 0, 0); for s in 0..30u64 { let mut g = Game::new([10, 11], 1, 180.0, 400 + s * 13, &rig); g.auto = true; g.pick_plays(None); g.line_up(&rig); g.snap(); for _ in 0..600 { if g.phase != Phase::Live { break; } g.tick(&rig, 1.0 / 60.0); g.ev.clear();
            if let (Ball::Air { to: Some(c), t, tip: false, .. }, Some(q)) = (g.ball, g.plan) { let left = q.3 - t; if !(0.02..0.45).contains(&left) { continue; } let a = &g.guys[c].anim; if a.doll.is_some() { continue; } let ch = a.pose.at[rig.id.spine[2]]; let f = way_of(g.guys[c].yaw); for h in 0..2 { let d = a.pose.at[rig.id.hand[h]] - ch; n += 1; if d.truncate().dot(f) < 0.0 { back += 1; println!("{s} left {left:.2} hand {h} {:.2} {:.2} {:?} back {} v {:.1} dive {:?} high {:.2}", d.truncate().dot(f), d.z, g.guys[c].hands, g.guys[c].back, g.guys[c].v, g.guys[c].dive, g.high); } if h == 0 && left < 0.037 { let m = (a.pose.at[rig.id.hand[0]] + a.pose.at[rig.id.hand[1]]) * 0.5; let e = g.spot(&rig).0 - m;  } if left < 0.2 { let (_, pn) = rig.palm(h); let to = (g.spot(&rig).0 - a.pose.at[rig.id.hand[h]]).normalize(); open += ((a.pose.rot[rig.id.hand[h]] * pn).dot(to) > 0.45) as usize; late += 1; high += (d.z > -0.05) as usize; } } } } }
        println!("{n} hands, {back} behind him, {high} of {late} up at the end, {open} palms to the ball"); assert!(open * 10 >= late * 8 && n > 100 && back * 50 < n && high * 10 > late * 8); } }
#[cfg(test)] mod smooth { use super::*; use crate::body::*;
    /// How hard joints jerk: the change from one frame's turn to the next, in radians, and what he was doing.
    #[test] fn nothing_snaps() {
        let rig = std::sync::Arc::new(Rig::load()); let l: Vec<_> = (0..4u64).map(|s| { let rig = rig.clone(); std::thread::spawn(move || { let mut g = Game::new([10, 11], 1, 600.0, 900 + s, &rig); g.auto = true; let mut m: std::collections::BTreeMap<String, (usize, f32, f32)> = Default::default(); let (mut n, mut jerks) = (0usize, 0usize);
            for _ in 0..14 { g.pick_plays(None); g.line_up(&rig); for _ in 0..20 { g.tick(&rig, 1.0 / 60.0); } g.snap(); let mut was: Vec<Option<(Vec<glam::Quat>, Vec<glam::Vec3>, bool)>> = vec![None; g.guys.len()];
                for _ in 0..900 { g.tick(&rig, 1.0 / 60.0); g.ev.clear(); for (i, x) in g.guys.iter().enumerate() { let loose = x.anim.doll.as_ref().is_some_and(|d| d.up.is_none()); let q: Vec<glam::Quat> = (0..NB).map(|b| { let u = rig.bones[b].up; if u == usize::MAX { x.anim.pose.rot[b] } else { x.anim.pose.rot[u].inverse() * x.anim.pose.rot[b] } }).collect(); let mut w = vec![glam::Vec3::ZERO; NB];
                    if let Some((old, ow, ol)) = &was[i] { n += 1; for b in [rig.id.pelvis, rig.id.spine[2], rig.id.head, rig.id.up[0], rig.id.up[1], rig.id.low[0], rig.id.low[1], rig.id.thigh[0], rig.id.thigh[1], rig.id.calf[0], rig.id.calf[1], rig.id.foot[0], rig.id.foot[1]] { let d = q[b] * old[b].inverse(); let d = if d.w < 0.0 { -d } else { d }; w[b] = d.to_scaled_axis(); let j = (w[b] - ow[b]).length(); if j > 0.20 { jerks += 1;
                        let what = if loose != *ol { if loose { "lets go" } else { "back on feet" } } else if loose { "falling" } else if x.anim.doll.is_some() { "getting up" } else if x.throw.is_some() { "throwing" } else if x.trick.is_some() { "trick" } else if matches!(g.got, Some((k, ..)) if k == i) { "caught" } else { match x.hands { Hands::Free => "free", Hands::Wrap(_) => "wrap", Hands::Reach(_) => "reach", Hands::Block => "block", Hands::Carry => "carry", Hands::Down => "down", _ => "other" } }; let e = m.entry(format!("{what} {}", rig.bones[b].name)).or_insert((0, 0.0, 0.0)); e.0 += 1; e.1 = e.1.max(j); e.2 += j; } } }
                    was[i] = Some((q, w, loose)); } if let Phase::Dead(t) = g.phase { if t > 5.0 { break; } } } if g.phase == Phase::Live { g.whistle(None, true); } g.advance(); } (n, jerks, m) }) }).collect();
        let mut all: std::collections::BTreeMap<String, (usize, f32, f32)> = Default::default(); let (mut n, mut j) = (0, 0); for h in l { let (a, b, m) = h.join().unwrap(); n += a; j += b; for (k, v) in m { let e = all.entry(k).or_insert((0, 0.0, 0.0)); e.0 += v.0; e.1 = e.1.max(v.1); e.2 += v.2; } }
        let mut l: Vec<_> = all.into_iter().collect(); l.sort_by(|a, b| b.1.0.cmp(&a.1.0)); println!("{n} men-frames, {j} jerks, {:.2} per man-second", j as f32 / n as f32 * 60.0); for (k, v) in l.iter().take(20) { println!("{:5} worst {:.2} {k}", v.0, v.1); } assert!((j as f32) < n as f32 / 60.0 * 0.6);
    } }
#[cfg(test)] mod cloth { use crate::body::*;
    /// Nothing on his chest is tied to his legs.
    #[test] fn shirt_goes_with_the_chest() { let rig = Rig::load(); for l in &rig.lods { for v in l.verts.chunks_exact(32).filter(|v| v[15] == 0) { let z = f32::from_le_bytes(v[8..12].try_into().unwrap()); for j in 0..4 { assert!(v[24 + j] == 0 || z < 1.14 || !rig.id.thigh.contains(&(v[20 + j] as usize)), "{z}"); } } } } }
#[cfg(test)] mod solid { use super::*; use crate::{body::*, grip};
    /// The ball is solid to his hands, and his fingers move and close on it.
    #[test] fn nothing_goes_through_the_ball() { let rig = Rig::load(); for k in [1, 3, 4] { let mut g = Game::new([10, 11], 1, 180.0, 44, &rig); g.stage_lay(&rig, k); let (mut n, mut deep, mut bad, mut on, mut held, mut moved) = (0, 0.0f32, 0, 0, 0, 0.0f32); let mut first = None;
        for f in 0..125 { g.tick_drill(&rig, 1.0 / 60.0); if f < 60 { continue; } let a = &g.guys[6]; let p = &a.anim.pose; let ball = g.spot(&rig); let tall = a.look.tall(); let mut touch = [0; 2];
            for h in 0..2 { for x in grip::palm(&rig, p, h, tall) { let d = grip::outside(x, ball).0; n += 1; deep = deep.min(d); bad += (d < 0.0) as usize; touch[h] += (d < 0.035) as usize; } } for &(b, h, ..) in &rig.id.fingers { let d = grip::outside(p.at[b], ball).0; n += 1; deep = deep.min(d); bad += (d < 0.0) as usize; touch[h] += (d < 0.03) as usize; if d < -0.004 && std::env::var("SAY").is_ok() { println!("{k} {f} {} {:.1} {:?}", rig.bones[b].name, d * 1000.0, g.got.map(|x| x.1)); } }
            let q: Vec<_> = rig.id.fingers.iter().map(|x| p.rot[rig.bones[x.0].up].inverse() * p.rot[x.0]).collect(); if let Some(w) = &first { let w: &Vec<glam::Quat> = w; moved = moved.max(q.iter().zip(w).map(|(a, b)| a.angle_between(*b)).fold(0.0, f32::max)); } else { first = Some(q); }
            if g.holder() == Some(6) { held += 1; on += (touch[0] + touch[1] > 1) as usize; } }
        println!("lay {k}: {n} places, {bad} inside, deepest {:.1} mm, touching {on} of {held} frames held, fingers moved {:.0} degrees", -deep * 1000.0, moved.to_degrees()); assert!(bad * 100 < n && deep > -0.02 && on * 10 >= held * 9 && held > 20 && moved > 0.4); } } }
#[cfg(test)] mod eyes { use super::*; use crate::{body::*, grip};
    /// Up in the air for it: he looks at the ball, and both hands are out toward it.
    #[test] fn on_the_ball_in_the_air() { let rig = Rig::load(); let (mut n, mut seen, mut hands) = (0, 0, 0);
        let mut look = |g: &Game, i: usize| { let p = &g.guys[i].anim.pose; let b = g.spot(&rig).0; let face = p.rot[rig.id.head] * -glam::Vec3::Y; let to = (b - p.at[rig.id.head]).normalize(); let s = (p.at[rig.id.up[0]] + p.at[rig.id.up[1]]) * 0.5; let c = grip::cup(&rig, p, 1.0); n += 1; let ok = face.angle_between(to) < 0.70; seen += ok as usize; let on = (c - s).angle_between(b - s) < 0.75 || c.distance(b) < 0.35; hands += on as usize; if std::env::var("SAY").is_ok() { println!("man {i} face off {:.0} deg, arms off {:.0} deg, ball {:.2} m", face.angle_between(to).to_degrees(), (c - s).angle_between(b - s).to_degrees(), b.distance(c)); } };
        for k in 0..4 { let mut g = Game::new([10, 11], 1, 180.0, 40 + k, &rig); if k < 2 { g.stage_reel(&rig); } else { g.stage_moss(&rig); } for _ in 0..500 { if k < 2 { g.tick_drill(&rig, 1.0 / 60.0); } else { if g.phase == Phase::Set && g.t > 0.8 { g.act(Act::Snap); } g.tick(&rig, 1.0 / 60.0); } g.ev.clear(); if let Ball::Air { .. } = g.ball { if g.guys[6].jump.is_some_and(|t| t > 0.12) { look(&g, 6); } } } }
        for k in [1, 3, 4] { let mut g = Game::new([10, 11], 1, 180.0, 44, &rig); g.stage_lay(&rig, k); for _ in 0..110 { g.tick_drill(&rig, 1.0 / 60.0); if let Ball::Air { .. } = g.ball { if g.guys[6].dive.is_some_and(|t| t > 0.10) && g.spot(&rig).0.distance(grip::cup(&rig, &g.guys[6].anim.pose, 1.0)) < 1.0 { look(&g, 6); } } } }
        println!("{n} moments up for it, eyes on the ball {seen}, arms at it {hands}"); assert!(n > 15 && seen * 10 >= n * 9 && hands * 10 >= n * 8); } }
#[cfg(test)] mod picks { use super::*;
    /// Whatever he plays, any play he can pick leaves him out there for it.
    #[test] fn he_is_in_every_play_he_picks() { let rig = Rig::load(); for (pos, _) in crate::career::POS.iter().map(|p| (p.0, ())) { let mut g = Game::new([10, 11], 1, 180.0, 9, &rig); g.solo = Some(crate::roster::Player { team: 11, pos: pos.into(), depth: 1, num: 9, first: "A".into(), last: "Tester".into(), inches: 73, pounds: 205, years: 4, pick: 8, tone: String::new(), ovr: 0, rates: vec![], own: None }); let off = matches!(pos, "QB" | "RB" | "WR" | "TE"); g.has = if off { 1 } else { 0 }; g.at = 40.0; for k in 0..if off { 12 } else { 5 } { g.pick_plays(Some(k)); if !off { g.play = &PLAYS[0]; } g.line_up(&rig); assert!(g.on_field(), "{pos} is not in play {k}"); } } }
    #[test] fn a_clip_is_a_real_video() { let l = (0..40usize).map(|k| { let (w, h) = (640, 296); let mut p = vec![255u8; w * h * 4]; for y in 0..h { for x in 0..w { let i = (y * w + x) * 4; p[i] = (x + k * 9) as u8; p[i + 1] = y as u8; p[i + 2] = 40; } } (p, w, h) }); let b = crate::clip::write(l).unwrap(); assert!(b.len() > 4000 && &b[4..8] == b"ftyp"); if let Ok(p) = std::env::var("CLIP") { std::fs::write(p, b).unwrap(); } } }
#[cfg(test)] mod stall { use super::*;
    /// A man with the ball never stands about while the play is on.
    #[test] fn runners_run() {
        let rig = std::sync::Arc::new(Rig::load()); let l: Vec<_> = (0..4u64).map(|s| { let rig = rig.clone(); std::thread::spawn(move || { let mut g = Game::new([10, 11], 1, 600.0, 700 + s, &rig); g.auto = true; let (mut n, mut slow, mut long, mut now, mut miss) = (0, 0, 0, 0, 0);
            for _ in 0..22 { g.pick_plays(None); g.line_up(&rig); g.snap(); for _ in 0..900 { g.tick(&rig, 1.0 / 60.0); g.ev.clear(); if let Phase::Dead(t) = g.phase { if t > 0.5 { break; } continue; } if let Some(h) = g.holder().filter(|h| *h != 5) { let c = &g.guys[h]; if !c.anim.loose() { n += 1; if c.v.length() < 1.2 { slow += 1; now += 1; if now == 40 { let near: Vec<_> = g.guys.iter().filter(|o| o.off != c.off && o.p.distance(c.p) < 1.6).map(|o| (o.p - c.p, o.up(), o.foe.is_some(), o.beat, o.trick)).collect(); println!("{s} stands: ran {} t {:.1} v {:?} reel {:.2} trick {:?} foe {:?} got {:?} near {near:?}", g.ran, g.t, c.v, c.reel, c.trick, c.foe, g.got.is_some()); } long = long.max(now); } else { now = 0; } if c.reel > 0.5 { miss += 1; } } } } if g.phase == Phase::Live { g.whistle(None, true); } g.advance(); } (n, slow, long, miss) }) }).collect();
        for h in l { let r = h.join().unwrap(); println!("{r:?} with the ball, slow, longest, stumbling"); assert!(r.0 > 100 && r.2 < 40); } } }
#[cfg(test)] mod cost { use super::*; use std::time::Instant;
    /// What one step of the game costs, and how much there is to draw. Run it in a release build.
    #[test] fn what_a_step_costs() {
        let rig = Rig::load(); for (i, l) in rig.lods.iter().enumerate() { println!("man {i}: {} corners, {} triangles", l.verts.len() / 32, l.index.len() / 3); }
        for t in [10, 11, 3] { let a = Instant::now(); let s = crate::stadium::build(&crate::teams::all()[t]); println!("stadium {t}: {} corners, {} triangles, built in {:?}", s.v.len(), s.i.len() / 3, a.elapsed()); }
        let mut g = Game::new([10, 11], 1, 600.0, 77, &rig); g.auto = true; let (mut n, mut all, mut top) = (0u32, 0.0f64, 0.0f64); for _ in 0..10 { g.pick_plays(None); g.line_up(&rig); g.snap(); for _ in 0..600 { let a = Instant::now(); g.tick(&rig, 1.0 / 60.0); let d = a.elapsed().as_secs_f64() * 1000.0; n += 1; all += d; top = top.max(d); g.ev.clear(); if let Phase::Dead(t) = g.phase { if t > 1.0 { break; } } } if g.phase == Phase::Live { g.whistle(None, true); } g.advance(); }
        println!("one step {:.3} ms, worst {top:.2} ms", all / n as f64);
    } }
#[cfg(test)] mod ease { use crate::app::Ease;
    /// A slow device ends up fast enough, a quick one is left alone, and a screen that can't go faster isn't blamed on the picture.
    #[test] fn the_picture_gives_way() {
        let run = |goal: f32, cap: f32, cost: f32, fixed: f32, secs: f32| { let mut e = Ease::default(); let mut t = 0.0; while t < secs { let real = (cost * e.fit() * e.fit() + fixed).max(1.0 / cap); e.tick(real, goal); t += real; } (e.fit(), 1.0 / (cost * e.fit() * e.fit() + fixed).max(1.0 / cap)) };
        let slow = run(60.0, 60.0, 0.035, 0.004, 30.0); assert!(slow.1 > 53.0, "{slow:?}"); let quick = run(60.0, 60.0, 0.006, 0.002, 30.0); assert!(quick.0 == 1.0, "{quick:?}"); let screen = run(120.0, 60.0, 0.004, 0.002, 15.0); assert!(screen.0 == 1.0, "{screen:?}"); println!("{slow:?} {quick:?} {screen:?}");
    } }
#[cfg(test)] mod walls { use crate::{body::Rig, play::*, stadium::*, live::GOAL}; use glam::*;
    /// However hard he runs or is thrown at it, nobody leaves the field's own ground, and no stand reaches over the field.
    #[test] fn nobody_leaves() {
        let rig = Rig::load(); let mut most = 0.0f32; for (n, way) in [vec2(1.0, 0.0), vec2(-1.0, 0.1), vec2(0.1, 1.0), vec2(0.0, -1.0), vec2(1.0, 1.0), vec2(-1.0, -1.0)].into_iter().enumerate() { for down in [false, true] {
            let mut g = Game::new([10, 11], 0, 180.0, 5 + n as u64, &rig); g.pick_plays(Some(0)); g.line_up(&rig); g.snap(); let s = vec2(way.x.signum() * (HW - 4.0) * (way.x.abs() > 0.5) as i32 as f32, way.y.signum() * (GOAL + 3.0) * (way.y.abs() > 0.5) as i32 as f32); g.ball = Ball::Held(10); g.ran = true; g.ctl = 10; g.guys[10].p = s; g.guys[10].v = way.normalize() * 9.5;
            for k in 0..300 { g.stick = way; if k == 25 && down { let v = (way.normalize() * 12.0).extend(2.0); g.guys[10].anim.fall(&rig, v, Vec3::ZERO, 0.4, 1.0, 1.0); } g.tick(&rig, 1.0 / 60.0); for m in &g.guys { let q = hold(m.p, 0.3); most = most.max(q.distance(m.p)); let h = m.anim.pose.at[0]; assert!(hold(h.truncate(), 0.0).distance(h.truncate()) < 0.25, "through the wall at {h}"); } } } }
        let d = hold(vec2(HW, HL), 0.0).distance(vec2(HW, HL)); assert!(d == 0.0, "the corner of the end zone is under the seats"); assert!(hold(vec2(HW + 3.0, HL + 3.0), 0.0) == vec2(HW + 3.0, HL + 3.0)); println!("past it by {most:.2}");
        // Everything a fan sits on or that holds the seats up stands clear of the lines, everywhere.
        for t in crate::teams::all().iter() { let s = build(t); for v in &s.v { if v.k >= 6.0 && v.k != 7.0 && v.p[2] < 9.0 { assert!(v.p[0].abs() > HW + 3.5 || v.p[1].abs() > HL + 3.5, "{} has a stand at {:?}", t.ab, v.p); } } }
    } }
