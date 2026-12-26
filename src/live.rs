//! What happens while the ball is live.
use crate::{body::*, phys::{run, Body}, book::*, play::*, stadium::{HW, YD}};
use glam::{vec2, vec3, Quat, Vec2, Vec3};
pub const GOAL: f32 = 50.0 * YD;
impl Game {
    pub fn tick(&mut self, rig: &Rig, dt: f32) {
        if let Some(g) = &mut self.got { g.1 += dt; if g.1 > 0.62 { self.got = None; } }
        match self.phase {
            Phase::Set => { self.t += dt; if let Some(m) = &mut self.meter { m.t += dt; } self.play_clock -= dt; if self.play_clock <= 0.0 { self.too_late(); } self.asks(dt); self.bodies(rig, dt); }
            Phase::Live => { self.t += dt; self.been.1 += dt; if let Some(t) = &mut self.asked { *t += dt; } if let Some(r) = &mut self.rival { r.been.1 += dt; if let Some(t) = &mut r.asked { *t += dt; } } if let Some(b) = &mut self.boot { b.t += dt; } if !self.two && self.must != Some(crate::kicks::Must::Point) && (self.play.kind != Kind::Kickoff || self.boot.is_some_and(|b| b.held)) { self.clock -= dt; } if self.special() { self.snapped(); self.dropped(dt); } self.think(rig, dt); self.step(dt); self.duel(rig, dt); for s in 0..2 { if self.rival.is_some() { self.seat_for(s); } else if s > 0 { break; } self.heave(); } self.trips(rig); self.bodies(rig, dt); self.contact(rig); self.air_hits(rig); self.fly(rig, dt); self.off_ball(rig, dt); if !self.feet(rig, dt) { self.check(); } }
            Phase::Dead(t) => { self.phase = Phase::Dead(t + dt); if let Some(f) = &mut self.flag { f.t += dt; } if !self.stop { self.clock = (self.clock - dt).max(0.0); } let mid = match self.holder() { Some(h) => self.guys[h].p, None => self.guys[5].p }; self.settle(dt); let calm = self.calm; for g in &mut self.guys { let away = g.p - mid; if g.up() && away.length() < 2.8 && calm > 0.0 && self.jig.is_none() { let to = away.normalize_or(Vec2::X) * 1.3; g.v = g.v.lerp(to, (6.0 * dt).min(1.0)); } if self.jig.is_none() { g.v *= 1.0 - (3.0 * dt).min(1.0); g.p += g.v * dt; } g.throw = None; g.trick = None; g.hands = Hands::Free; } self.may_dance(); self.gather(dt); self.coach(); self.asks(dt); self.bodies(rig, dt); if let Ball::Loose { .. } = self.ball { self.fly(rig, dt); } }
            Phase::Over => { self.t += dt; self.party(); self.bodies(rig, dt); }
        }
        self.spin += dt * 11.0; self.strike(rig, dt); self.grips(rig, dt); self.seat_home(); if self.jig.is_some() { self.dance(rig, dt); }
    }
    /// Runs toward a speed the way a body can: hard away from a stand, less and less near his best, and round a bend only as sharply as his feet hold. Heavy men take longer over all of it.
    pub fn go(&mut self, i: usize, to: Vec2, dt: f32) {
        let g = &mut self.guys[i]; let top = g.top(); let m = g.mass(); let grip = g.grip(); let v = to.clamp_length_max(top); let s = g.v.length(); let f = g.v.normalize_or(v.normalize_or(Vec2::Y)); let d = v - g.v;
        // Along his way: a burst that fades as he nears full speed, and brakes that bite harder than legs push. Across it: the bend.
        let on = d.dot(f); let side = d - f * on; let k = (s / top.max(1.0)).min(1.0); let most = if on > 0.0 { grip * (1.36 - 0.70 * k * k) } else { grip * (1.50 - 0.28 * k) }; let bend = grip * (1.42 - 0.34 * k);
        let on = on.clamp(-most * dt, most * dt); let turn = side.clamp_length_max(bend * dt); g.v += f * on + turn;
        // A hard cut costs him some speed: he sits down on the outside foot.
        let cut = (side.length() / (top + 0.1)).min(1.0) * k; g.v *= 1.0 - 0.75 * cut * cut * m.sqrt() * dt;
    }
    pub fn chase(&mut self, i: usize, at: Vec2, dt: f32) { let g = &self.guys[i]; let d = at - g.p; let v = d.normalize_or_zero() * g.top().min(d.length() * 4.0); self.go(i, v, dt); }
    /// The offense lost the ball: everyone lets go of his man, and runs down whoever has it now.
    fn turnover(&mut self, hold: Option<usize>, dt: f32) {
        let on = hold.is_some_and(|h| !self.guys[h].off) && !self.special(); if !on { if hold.is_some() { self.turned = 0.0; } return; }
        if self.turned == 0.0 { for i in 0..self.guys.len() { let r = self.dice(); let line = self.guys[i].job == Job::Line; let g = &mut self.guys[i]; g.foe = None; g.lock = 0.0; g.beat = 0.0; if g.off { g.trick = None; g.wait = g.wait.min(0.0) + if line { 0.12 + r * 0.25 } else { 0.04 + r * 0.16 }; } } }
        // Playing the whole team, he gets the man with the best shot at him.
        if self.turned == 0.0 && self.solo.is_none() && self.on_offense() && !self.auto { if let Some(h) = hold { let q = self.guys[h].p + self.guys[h].v * 0.5; self.ctl = self.near(q, true).0; } }
        self.turned += dt;
    }
    fn hunt(&mut self, i: usize, h: usize, dt: f32) {
        // Held up by a block for a moment, then he is past it.
        if let Some(f) = self.guys[i].foe { let s = 1.0 + (self.guys[i].skill.strong - self.guys[f].skill.strong) * 2.0; self.guys[i].lock -= dt * s.max(0.5); self.guys[i].hands = Hands::Block; if self.guys[i].lock <= 0.0 { self.guys[i].foe = None; self.guys[f].foe = None; self.guys[f].beat = 1.6; } return; }
        let (me, c, cv, top) = (self.guys[i].p, self.guys[h].p, self.guys[h].v, self.guys[i].top()); let far = c.distance(me);
        let mut t = 0.0; for _ in 0..5 { t = (c + cv * t).distance(me) / top; } let mut to = c + cv * t.min(2.2) * 0.92; to.x = to.x.clamp(-HW, HW); to.y = to.y.max(-GOAL);
        // The two nearest go right at him. The rest spread out so he can't cut back past all of them at once.
        let rank = self.guys.iter().enumerate().filter(|(k, g)| *k != i && g.off && g.up() && g.p.distance(c) < far).count(); if rank > 1 && far > 5.0 { to.x += [-2.6, 2.6, 0.0][i % 3] * ((far - 5.0) / 8.0).min(1.0); }
        let mut d = (to - me).normalize_or(-Vec2::Y);
        // Round anyone in the way rather than into his back.
        if far > 2.2 { let mut push = Vec2::ZERO; for (k, o) in self.guys.iter().enumerate() { if k == i || k == h || !o.up() && o.p.distance(me) > 1.6 { continue; } let r = o.p - me; let along = r.dot(d); if along < 0.0 || along > 3.0 { continue; } let side = r - d * along; let l = side.length(); if l < 1.0 { let away = if l > 0.05 { -side / l } else { vec2(-d.y, d.x) * if i % 2 == 0 { 1.0 } else { -1.0 } }; push += away * (1.0 - l) * (1.0 - along / 3.4); } } d = (d + push * 1.5).normalize_or(d); }
        self.go(i, d * top, dt);
        if far < 3.2 && self.guys[i].trick.is_none() && self.dice() < 0.012 { self.trick_for(i, Act::Hit); }
    }
    /// The best way through, for a man with the ball going this way.
    fn lane(&self, i: usize, up: f32) -> Vec2 {
        let g = &self.guys[i]; let mut best = (-1e9, Vec2::Y * up);
        for k in -6..=6 { let a = k as f32 * 0.22; let d = vec2(a.sin(), a.cos() * up); let mut s = d.y * up * 6.5; let at = g.p + d * 4.0; if at.x.abs() > HW - 1.2 { s -= 7.0; }
            for (j, o) in self.guys.iter().enumerate() { if j == i || !o.up() { continue; } let r = o.p + o.v * 0.35 - g.p; let along = r.dot(d); if along < -0.5 || along > 9.0 { continue; } let side = (r - d * along).length(); if o.off != g.off { let w = if o.foe.is_some() { 0.55 } else { 1.0 }; s -= w * (3.4 - side).max(0.0) * 9.0 / (along.max(0.0) + 1.2); } else if along < 2.5 { s -= (1.0 - side).max(0.0) * 3.0; } }
            s += d.dot(g.v.normalize_or(d)) * 0.8; if s > best.0 { best = (s, d); } }
        best.1
    }
    /// It is over: the winners jump around whoever has the ball, the losers just stand there.
    fn party(&mut self) {
        let won = if self.pts[0] > self.pts[1] { 0 } else { 1 }; let hero = self.holder().filter(|h| (if self.guys[*h].off { self.had } else { 1 - self.had }) == won); let mid = hero.map_or(self.carry_at(), |h| self.guys[h].p);
        for i in 0..self.guys.len() { let w = (if self.guys[i].off { self.had } else { 1 - self.had }) == won; let t = self.t; let g = &mut self.guys[i]; g.trick = None; if !g.up() { continue; } let d = mid - g.p; let l = d.length();
            if !w { g.v *= 0.9; g.hands = Hands::Free; g.bend = 0.35; continue; } let ring = 1.5 + (i % 4) as f32 * 0.55; let far = l > ring + 0.4 && hero != Some(i); g.v = if far { d.normalize_or_zero() * (4.0 + (i % 3) as f32 * 0.8).min(l * 2.0) } else { g.v * 0.8 }; if l > 0.2 { g.yaw = turn_to(g.yaw, yaw_of(d), 0.1); }
            let up = (t * 6.0 + i as f32 * 1.7).sin(); let f = way_of(g.yaw); g.hands = if hero == Some(i) { Hands::Carry } else { Hands::Reach((g.p + f * 0.25).extend(2.05 * g.look.tall() + up * 0.10)) }; if !far && up > 0.93 && g.jump.is_none() { g.jump = Some(0.0); } }
        for i in 0..self.guys.len() { let v = self.guys[i].v * (1.0 / 60.0); self.guys[i].p += v; for j in 0..i { let d = self.guys[i].p - self.guys[j].p; let l = d.length(); if l < 0.75 { let x = d.normalize_or(Vec2::X) * (0.75 - l) * 0.3; if self.guys[i].up() { self.guys[i].p += x; } if self.guys[j].up() { self.guys[j].p -= x; } } } }
    }
    fn think(&mut self, rig: &Rig, dt: f32) {
        let hold = self.holder(); let ball = match self.ball { Ball::Held(i) => self.guys[i].p, Ball::Air { p, .. } | Ball::Loose { p, .. } | Ball::Kicked { p, .. } | Ball::Dead(p) => p.truncate() };
        self.seat_for(self.has); self.turnover(hold, dt); let pass = self.play.kind == Kind::Pass; let past = hold.is_some_and(|h| h != 5 || self.guys[h].p.y > self.start + 0.4); let land = if let Ball::Air { p, v, t, to, .. } = self.ball { let left = self.plan.map_or(0.5, |q| (q.3 - t).max(0.0)); let _ = (p, v); self.plan.map(|q| (q.2, left, to)) } else { None };
        for i in 0..self.guys.len() {
            self.seat_of(i);
            if self.guys[i].anim.loose() {
                if !matches!(self.ball, Ball::Air { .. } | Ball::Loose { .. }) && self.drill.is_none() && matches!(self.guys[i].hands, Hands::Reach(_) | Hands::One(..)) { self.guys[i].hands = Hands::Free; }
                // His hands stay on their way to the ball while he is laid out for it.
                if let (true, Some((at, left, _)), Ball::Air { p, .. }) = (self.guys[i].dive.is_some() || self.guys[i].jump.is_some() && matches!(self.guys[i].hands, Hands::Reach(_)), land, self.ball) { let _ = at; let v = match self.ball { Ball::Air { v, .. } => v, _ => Vec3::ZERO }; self.guys[i].hands = self.stretch(rig, i, p, v, left); }
                continue;
            }
            let fake = self.plan.is_none();
            { let g = &mut self.guys[i]; g.beat -= dt; g.wait -= dt; g.crouch = 0.0; g.bend = 0.0; g.hands = Hands::Free; let sp = g.v.length() / g.skill.top; g.tired = (g.tired + dt * if sp > 0.8 { 0.05 } else { -0.05 }).clamp(0.0, 1.0); if let Some((_, t)) = &mut g.trick { *t += dt; if *t > if matches!(g.trick, Some((Act::Hurdle, _))) { 0.95 } else { 0.62 } { g.trick = None; } } if let Some(t) = &mut g.throw { *t += dt; if i == 5 && fake && *t > -0.05 { g.throw = None; } } if let Some(t) = &mut g.throw { if *t > 0.55 { g.throw = None; } } }
            // His hands stay on their way to the ball while he is laid out for it.
            if let (true, Some((at, left, _)), Ball::Air { p, .. }) = (self.guys[i].dive.is_some() || self.guys[i].jump.is_some() && matches!(self.guys[i].hands, Hands::Reach(_)), land, self.ball) { let _ = at; let v = match self.ball { Ball::Air { v, .. } => v, _ => Vec3::ZERO }; self.guys[i].hands = self.stretch(rig, i, p, v, left); }
            if self.guys[i].wait > 0.0 || self.guys[i].dive.is_some() { continue; }
            if self.guys[i].back && self.steal.is_none() && self.lays == 0 && !matches!(self.ball, Ball::Air { tip: false, .. }) { self.guys[i].back = false; } let user = i == self.ctl && !self.auto && self.stick.length() > 0.12; let off = self.guys[i].off; let me = self.guys[i].p; let job = self.guys[i].job;
            if self.kick_man(i, user, dt) { continue; }
            // --- the man with the ball ---
            if hold == Some(i) {
                if i == 5 && !past && !self.ran {
                    match self.play.kind {
                        Kind::Run(x) => { let b = self.guys[10].p; self.guys[i].hands = Hands::Hold; if self.t > 0.30 && (b.distance(me) < 1.25 || self.t > 1.3) { self.ball = Ball::Held(10); self.handed = true; self.ran = true; self.ev.push(Ev::Hand(10)); if self.on_offense() && self.solo.is_none() { self.ctl = 10; } } let _ = x; self.go(i, vec2(if self.play.gun { 0.0 } else { x.signum() * 0.8 }, if self.play.gun { 0.0 } else { -1.8 }), dt); continue; }
                        _ => {
                            self.guys[i].hands = Hands::Hold; if self.mesh(dt) { continue; } if self.guys[i].throw.is_some() { let v = if user { self.stick * self.guys[i].top() * 0.45 } else { Vec2::ZERO }; self.go(i, v, dt); continue; }
                            if user { let v = self.stick * self.guys[i].top(); self.go(i, v, dt); if self.guys[i].p.y > self.start - 0.2 { self.guys[i].hands = Hands::Carry; } continue; }
                            let deep = self.start - 7.4 * YD; let (r, d) = self.near(me, false); let away = if d < 2.6 { (me - self.guys[r].p).normalize_or_zero() * 4.2 + vec2(0.0, 0.8) } else { Vec2::ZERO }; let v = if me.y > deep && self.t < 1.5 { vec2(0.0, -4.4) } else { away }; self.go(i, v, dt);
                            if i != self.ctl || self.auto || !self.on_offense() { // reads the field
                                /* Someone on him, or coming free, which now and then he doesn't see. */ let blind = (self.hurry * 1000.0) % 10.0 < 3.4; let press = d < if blind { 1.3 } else { 1.9 } || !blind && self.guys.iter().any(|g| !g.off && g.up() && g.foe.is_none() && g.job == Job::Rush && self.t > 1.0 && { let to = me - g.p; to.length() < 3.6 && g.v.dot(to.normalize_or_zero()) > 3.0 }); let ask = self.asked.is_some_and(|t| t > 0.22 && t < 1.6) && !self.auto && self.t > 0.6 && self.openness(self.ctl) > 2.6 && self.guys[self.ctl].up(); if self.as_drawn() {} else if ask { let k = self.ctl; let hard = self.guys[k].p.distance(me) < 18.0; self.wind_up(k, hard); } else if self.moss { if self.t > if self.steal.is_some() { self.cue } else { 2.15 } { self.wind_up(6, false); } } else if self.t > self.hurry || press && self.t > 0.7 { let mut b = (0.0, 6); for k in 6..11 { if self.guys[k].job == Job::Route && self.guys[k].up() { let o = self.openness(k).min(6.0); let gain = (self.guys[k].p.y - self.start) / YD; let mut s = o + gain.min(20.0) * 0.07; if self.solo.is_some() && k == self.ctl && !self.auto { s += 0.8; if self.asked.is_some_and(|t| t < 1.6) { s += 1.4; } } if gain < -1.0 { s -= 1.0; } if s > b.0 { b = (s, k); } } } let need = 3.5 - (self.t - self.hurry).max(0.0) * 1.9; if b.0 > need || press && b.0 > 1.5 { let k = b.1; let hard = self.guys[k].p.distance(me) < 18.0; self.wind_up(k, hard); } else if self.t > 3.7 && b.0 > 1.0 { self.wind_up(b.1, true); } else if press && self.t > 1.9 && me.x.abs() > 1.05 && self.dice() < 6.0 * dt { /* Nobody open and a man on him: out of bounds with it. */ let c = self.ctl; self.ctl = i; self.act(Act::Away); self.ctl = c; } else if self.t > 4.6 { let s = self.dice(); if s < 0.03 { self.ran = true; } else if s < 0.045 && press && me.x.abs() > 3.0 { let c = self.ctl; self.ctl = i; self.act(Act::Away); self.ctl = c; } } } }
                            continue;
                        }
                    }
                }
                let up = if off { 1.0 } else { -1.0 }; self.run_moves(i);
                if self.juke(i, dt) { continue; }
                let v = if i == self.ctl && !self.auto { self.stick * self.guys[i].top() } else {
                    let mut d = self.lane(i, up); if let (Kind::Run(x), true) = (self.play.kind, off && i == 10 && me.y < self.start - 0.3) { let hole = vec2(x * YD, self.start + 1.2); d = (hole - me).normalize_or(Vec2::Y) * 0.8 + d * 0.2; }
                    let (r, near) = self.near(me, !off); if (3.0..4.2).contains(&near) && self.guys[i].trick.is_none() && self.guys[r].foe.is_none() && self.guys[r].beat <= 0.0 && self.guys[i].v.length() > 5.5 && (self.guys[r].p - me).dot(self.guys[i].v.normalize_or_zero()) > near * 0.85 && !matches!(self.guys[i].who.pos.as_str(), "QB" | "OL") && self.dice() < 0.014 * self.guys[i].skill.elude { self.trick_for(i, Act::Hurdle); }
                    if near < 2.3 && self.guys[i].trick.is_none() && self.guys[r].foe.is_none() { let q = self.dice(); if q < 0.035 { let s = if (self.guys[r].p - me).dot(vec2(d.y, -d.x)) > 0.0 { -1.0 } else { 1.0 }; let a = if q < 0.012 { Act::Juke(s) } else if q < 0.02 { Act::Spin } else if q < 0.028 { Act::Stiff } else { Act::Truck }; if self.guys[i].who.pos != "QB" { self.trick_for(i, a); } } }
                    d.normalize_or(Vec2::Y * up) * self.guys[i].top() }; /* His own man answers the stick at once. */ self.go(i, v, if i == self.ctl && !self.auto { dt * 1.4 } else { dt }); continue;
            }
            if let (Some(t), true) = (self.asked, i == self.ctl && !self.auto) { if t < 1.0 { self.guys[i].hands = Hands::One(0, me.extend(2.25 * self.guys[i].look.tall()) + vec3((t * 13.0).sin() * 0.10, 0.0, 0.0)); } }
            // --- getting to a thrown ball ---
            if let (Some((at, left, to)), Ball::Air { p, .. }) = (land, self.ball) {
                let d = at - me; let mine = self.steal.or(to) == Some(i); /* The defender someone is playing goes after it like the man it was meant for. */ let hunt = !off && self.user(i) && self.steal.is_none() && !self.moss; let can = d.length() < self.guys[i].top() * left + 1.6; let two = off || hunt || self.guys.iter().enumerate().filter(|(k, g)| *k != i && !g.off && g.up() && g.p.distance(at) < me.distance(at)).count() < 2 && (!self.moss || i == 17 || i == 20); if mine || self.steal.is_some() && to == Some(i) || !off && two && can && d.length() < 14.0 {
                    if let Some(h) = self.hands_for(i, at, left, p, mine || hunt) { self.guys[i].hands = h; }
                    // A low one: he sits down into it and bends from the waist.
                    if mine && self.high < 1.2 && left < 0.34 && d.length() < 2.0 && self.guys[i].dive.is_none() { let k = ramp(0.34 - left, 0.0, 0.16) * (1.0 - self.high / 1.45); let g = &mut self.guys[i]; g.crouch = 0.42 * k; g.bend = 1.25 * k; }
                    // Coming from behind him: he turns round to it, so it is in front of his chest and not at his back.
                    if self.steal.is_none() && !self.moss && left < 0.95 && left > 0.05 { let b = (p.truncate() - me).normalize_or_zero(); let v = self.guys[i].v; if v.length() > 2.0 && b.dot(v.normalize()) < -0.15 || b.dot(way_of(self.guys[i].yaw)) < -0.15 { self.guys[i].back = mine && !matches!(self.way, Way::Over) || !mine; } }
                    /* One man goes up for it. The rest stay on their feet: they play his hands and wait for him to come down. */ let up = mine || hunt || self.moss || self.snag || self.steady || self.leaper(at) == Some(i); if up && self.high > 2.2 && left < if mine || hunt { 0.34 } else { 0.21 + 0.11 * own(&self.guys[i], self.down) } && d.length() < 3.2 && self.guys[i].jump.is_none() { self.guys[i].jump = Some(0.0); }
                    // The big one: he runs with his back to it, turns round on the run and lays out backwards.
                    if self.steal == Some(i) { let run = (at - vec2(0.0, 6.0) - self.guys[6].p).normalize_or(Vec2::Y); let run = (run + Vec2::Y * 2.0).normalize(); if left < 0.86 { self.guys[i].back = true; } let to = at - run * 0.80; let v = ((to - me) / left.max(0.05)).clamp_length_max(self.guys[i].top()); if left < 0.36 { self.guys[i].dive = Some(0.0); self.guys[i].v = v.clamp_length(4.5, 8.5); } else { self.go(i, v, dt); } continue; }
                    // Too long, and coming over his shoulder: he turns round to it on the run, and goes out backwards.
                    if let (true, Ball::Air { v: bv, .. }) = (mine && !self.moss && self.steal.is_none() && !self.guys[i].back && left < 0.80 && left > 0.42, self.ball) { let v = self.guys[i].v; let short = d.length() - self.guys[i].top() * left; if self.way == Way::Round && short > 0.25 && v.length() > 4.0 && v.normalize().dot(bv.truncate().normalize_or_zero()) > 0.75 { self.guys[i].back = true; } }
                    let at = if self.steal.is_some() { at + vec2(-0.85, -0.9) } else { at };
                    // Two men can't stand in one place: those covering him come at it from either side.
                    let at = if mine || hunt || self.high < 2.2 { at } else { at + vec2(if i % 2 == 0 { 0.62 } else { -0.62 }, if up { -0.10 } else { 0.55 }) }; let d = at - me;
                    let set = i == self.ctl && !self.auto && self.grab_as.is_some(); let at = if (mine || hunt) && self.steal.is_none() && !self.moss { /* He gets there so that it comes down out in front of his chest, whichever way that faces, not on top of his head. */ let g = &self.guys[i]; let f = if self.way == Way::Over && !g.back && off { g.v.normalize_or(way_of(g.yaw)) } else if left < 0.45 { way_of(g.yaw) } else { (p.truncate() - me).normalize_or(way_of(g.yaw)) }; let at = if g.dive.is_none() && g.jump.is_none() { at - f * if self.high > 2.2 { 0.22 } else { 0.40 } * g.look.tall() } else { at }; vec2(at.x.clamp(0.32 - HW, HW - 0.32), at.y.min(GOAL + 10.0 * YD - 0.32)) } else { at }; let d = if mine || hunt { at - me } else { d };
                    // His own stick, with a pull to where it comes down. Pulling hard the other way lets go of it.
                    if user && !set { let top = self.guys[i].top(); let s = self.stick * top; let need = (d / left.max(0.05)).clamp_length_max(top); let with = self.stick.normalize_or_zero().dot(need.normalize_or_zero()); let k = if hunt { if with < -0.3 || d.length() > 7.0 { 0.0 } else if left < 0.40 { 1.0 } else if with > 0.0 { 0.75 } else { 0.35 } } else if !mine { 0.0 } else if with < -0.6 { 0.0 } else if left < 0.35 { 1.0 } else if with > 0.0 || need.length() < 1.5 { 0.75 } else { 0.45 }; self.go(i, s.lerp(need, k), dt * 1.5); } else { let v = if self.guys[i].jump.is_some() { self.guys[i].v } else if left > 0.05 { (d / left).clamp_length_max(self.guys[i].top()) } else { self.guys[i].v }; self.go(i, v, dt); }
                    let gap = (at - me - self.guys[i].v * left).length(); if left < 0.40 && left > 0.14 && gap > 0.85 && gap < 2.4 && (i != self.ctl || self.auto || set && self.grab_as != Some(Grab::Run)) && mine { self.guys[i].dive = Some(0.0); let v = (d / left.max(0.2)).clamp_length_max(9.0); self.guys[i].v = v; }
                    continue; } }
            if let Ball::Loose { p, t, .. } = self.ball { if t > 0.12 && p.truncate().distance(me) < 14.0 && !(i == self.ctl && user) { self.guys[i].foe = None; self.chase(i, p.truncate(), dt); if p.truncate().distance(me) < 1.6 { self.guys[i].hands = Hands::Reach(p); self.guys[i].bend = 0.8; self.guys[i].crouch = 0.3; } continue; } }
            // Arms open for as long as he holds the button, a step slower for it.
            if user && !off && self.clutch.is_some() && !matches!(self.guys[i].trick, Some((Act::Hit | Act::Dive, _))) { self.guys[i].trick = Some((Act::Tackle, 0.1)); if self.guys[i].v.length() > self.guys[i].top() * 0.90 { self.guys[i].v *= 1.0 - (3.0 * dt).min(0.5); } }
            if user && self.guys[i].foe.is_none() { let top = self.guys[i].top(); let mut v = self.stick * top; let mut quick = 1.0;
                // Going for the man with the ball: once he has pressed, his man goes to where they meet. Before that the stick is only bent a little that way.
                if let Some((d, far)) = self.prey_of(i).filter(|_| self.guys[i].beat <= 0.0) { let k = self.help(); let on = matches!(self.guys[i].trick, Some((Act::Hit | Act::Tackle, _))); let with = self.stick.normalize_or_zero().dot(d); if on && far < 5.0 && (with > -0.3 || self.stick.length() < 0.3) { v = v.lerp(d * top * if matches!(self.guys[i].trick, Some((Act::Hit, _))) { 1.24 } else { 1.18 }, 0.65 + 0.35 * k); quick = 2.4; } else if far < 7.0 && self.stick.length() > 0.35 && with > 0.3 { v = v.lerp(d * v.length(), 0.85 * k * (1.0 - ((far - 3.0) / 4.0).clamp(0.0, 1.0))); quick = 1.0 + 0.6 * k; } }
                self.go(i, v, dt * quick); if off && job == Job::Route { /* He made his own route: the passer throws where he is going, not where the play was drawn. */ let w = self.stick.normalize_or(Vec2::Y); self.guys[i].route = vec![me + w * 0.8]; self.guys[i].leg = 0; } if !off && ball.distance(me) < 2.2 { self.guys[i].hands = Hands::Ready; } continue; }
            if let (true, Some(h)) = (off && self.turned > 0.0, hold.filter(|h| !self.guys[*h].off)) { self.hunt(i, h, dt); continue; }
            if off { if self.convoy(i, hold, dt) || self.sells(i, dt) { continue; } match job {
                Job::Line | Job::Lead => self.block(i, hold, dt),
                Job::Route if hold.is_some_and(|h| h != 5 || past) => self.block(i, hold, dt),
                Job::Route => self.run_route(i, dt),
                Job::Back => { if !self.handed { let to = vec2(if let Kind::Run(x) = self.play.kind { x.signum() * 0.5 } else { 0.0 }, 0.4) + self.guys[5].p; self.chase(i, to, dt); } else { self.block(i, hold, dt); } }
                _ => { let v = -self.guys[i].v * 0.5; self.go(i, v, dt); }
            } continue; }
            // --- defense ---
            if let (Some(f), false) = (self.guys[i].foe, self.turned > 0.0) { let g = &self.guys[i]; let s = 1.0 + (g.skill.strong - self.guys[f].skill.strong) * 2.2 + (g.skill.quick - 0.7) * 0.5; /* Pass blockers hold up longer: about two or three sacks a team in a game. */ let s = if hold == Some(5) && self.guys[f].job == Job::Line { s * 0.62 } else if hold.is_some_and(|h| h != 5) && !self.special() { /* On a run they stay on their man. */ s * 0.72 } else { s }; /* A thumb on the stick sheds him sooner, and going for the man with the ball tears him loose. */ let s = if user { let k = self.help(); let near = self.prey_of(i).is_some_and(|x| x.1 < 3.4); s.max(0.6) * if hold == Some(5) && !self.ran { 1.0 + 0.4 * k } else { 1.0 + 1.6 * k } + if near && matches!(self.guys[i].trick, Some((Act::Hit | Act::Tackle, _))) { 7.0 * k } else if near && self.stick_of(i).length() > 0.5 { 2.5 * k } else { 0.0 } } else { s }; self.guys[i].lock -= dt * if self.moss { 0.1 } else { s.max(0.35) }; self.guys[i].hands = Hands::Block; if self.guys[i].lock <= 0.0 { self.guys[i].foe = None; self.guys[f].foe = None; self.guys[f].beat = 1.3; self.guys[i].wait = 0.0; if user { if let Some((d, _)) = self.prey_of(i).filter(|x| x.1 < 4.5) { self.guys[i].v = d * 4.6; } } } continue; }
            let run = hold.is_some_and(|h| h != 5) && self.t > /* He has to see the ball handed off first, a good one sooner. */ if job == Job::Rush { 0.55 } else { 0.55 + (0.30 + 0.12 * ((i * 5) % 4) as f32) * (1.75 - self.guys[i].skill.quick) } || past || matches!(self.ball, Ball::Held(h) if !self.guys[h].off);
            if let Some(h) = hold.filter(|h| self.guys[*h].off == off || self.guys[*h].off && run) {
                if !self.guys[h].off { self.block(i, hold, dt); continue; }
                // Cut him off rather than follow.
                let (c, cv) = (self.guys[h].p, self.guys[h].v); let top = self.guys[i].top(); let mut t = 0.0; for _ in 0..4 { t = (c + cv * t).distance(me) / top; } let deep = matches!(job, Job::Zone(z) if z.y > 15.0); let mut to = c + cv * t.min(1.6) * 0.9; if deep && c.y < me.y - 9.0 { to = vec2(c.x * 0.8, me.y - 2.0); } self.chase(i, to, dt); if c.distance(me) < 4.5 && self.guys[i].trick.is_none() && (me - c).normalize_or_zero().dot(cv.normalize_or_zero()) > if c.x.abs() > HW - 5.0 { 0.10 } else { 0.45 } && self.guys[i].v.length() > 4.0 && self.dice() < if c.x.abs() > HW - 5.0 { 2.1 } else { 0.6 } * dt { self.trick_for(i, Act::Hit); }
                if c.distance(me) < 2.3 { if self.dice() < 0.004 && self.guys[i].trick.is_none() { self.trick_for(i, Act::Hit); } } continue;
            }
            if hold.is_some_and(|h| !self.guys[h].off) { self.block(i, hold, dt); continue; }
            if self.fooled(i, dt) { continue; }
            match job {
                Job::Rush => { let q = self.guys[5].p; let side = (me.x - q.x).signum(); let wide = if me.y > self.start - 1.0 && me.x.abs() > 3.0 { vec2(side * 1.6, 0.0) } else { Vec2::ZERO }; self.chase(i, q + wide, dt); }
                Job::Man(_) if self.guys[i].late > 0.0 => { /* He bought it: his weight is still going the old way. */ let g = &mut self.guys[i]; g.late -= dt; let v = g.v * 0.86; self.go(i, v, dt); }
                Job::Man(r) => { let o = &self.guys[r]; let k = self.guys[i].skill.cover; let lag = 0.26 - 0.22 * k; let cushion = if o.leg == 0 && o.p.y < me.y && self.t < 1.6 { 2.4 } else if o.p.y > self.start + 11.0 { 1.0 } else { 0.4 }; let to = o.p - o.v * lag + vec2(-o.p.x.signum() * 0.5, cushion); let v = if o.job == Job::Route { o.v * 0.93 + (to - me) * 2.8 } else { (to - me) * 1.5 }; let m = 0.95 + 0.06 * k; let v = v.clamp_length_max(self.guys[i].top() * m); /* Left behind, he digs in to get back on him. */ let far = o.p.distance(me); self.go(i, v, dt * if self.t > 1.0 { 1.0 + 0.45 * ramp(far, 1.2, 3.0) } else { 1.0 }); }
                Job::Zone(z) => { let home = vec2(z.x * YD, self.start + z.y * YD); if z.y > 15.0 { // The last man back never lets anyone in his part of the field get behind him.
                    let wide = if z.x.abs() < 5.0 { 30.0 } else { 14.0 }; if let Some(o) = (6..11).filter(|k| self.guys[*k].up() && (self.guys[*k].p.x - home.x).abs() < wide && self.guys[*k].p.y > self.start + 5.0).map(|k| &self.guys[k]).max_by(|a, b| a.p.y.total_cmp(&b.p.y)) { let to = vec2(o.p.x * 0.75 + home.x * 0.25, (o.p.y + 4.0 + o.v.y * 0.35).max(home.y)); let v = ((to - me) * 2.2).clamp_length_max(self.guys[i].top()); self.go(i, v, dt); continue; } }
                    let r = if z.y > 15.0 { 13.0 } else { 8.5 }; let near = (6..11).filter(|k| self.guys[*k].up()).map(|k| (k, self.guys[k].p.distance(home))).min_by(|a, b| a.1.total_cmp(&b.1)); let mut to = home; if let Some((k, d)) = near { if d < r && self.t > 0.8 { let o = &self.guys[k]; to = o.p + vec2(-o.p.x.signum() * 0.4, if z.y > 15.0 { 3.6 } else { 0.9 }); if z.y > 15.0 { to.y = to.y.max(home.y - 5.0); } } } let v = ((to - me) * 1.9).clamp_length_max(self.guys[i].top() * 0.97); self.go(i, v, dt); }
                _ => {}
            }
        }
        self.seat_for(self.has); if !pass && self.ran && self.solo.is_none() && self.on_offense() { if let Some(h) = hold { if self.guys[h].off { self.ctl = h; } } }
    }
    pub fn trick_for(&mut self, i: usize, a: Act) { let c = self.ctl; let s = self.phase; self.ctl = i; self.guys[i].lock = self.guys[i].lock.max(0.0); self.phase = Phase::Live; self.act(a); self.ctl = c; self.phase = s; }
    fn wind_up(&mut self, k: usize, hard: bool) { let how = self.suits(k, hard); self.hurl(k, how); }
    /// How he holds himself in the middle of a move.
    fn run_moves(&mut self, i: usize) { self.guys[i].hands = match self.guys[i].trick { Some((Act::Stiff, _)) => Hands::Stiff(None), _ => Hands::Carry }; if let Some((Act::Truck, t)) = self.guys[i].trick { let k = ramp(t, 0.0, 0.12) * (1.0 - ramp(t, 0.42, 0.62)); self.guys[i].bend = 0.34 * k; self.guys[i].crouch = 0.13 * k; } }
    /// Sits down on one foot as if to go that way, then drives off it the other way, and the men in front of him go for the first one. True while it lasts.
    fn juke(&mut self, i: usize, dt: f32) -> bool {
        const FAKE: f32 = 0.11; const CUT: f32 = 0.36;
        // Nothing to push off in the air: he goes on the way he left the grass.
        if self.guys[i].hop().is_some() { let g = &mut self.guys[i]; g.v = g.cut.0; return true; }
        // Plants, turns his back to the man and comes out of it on the other side, still running.
        if let Some((Act::Spin, t)) = self.guys[i].trick { if t > 0.44 { return false; } let (f, r) = self.guys[i].cut; let s = f.length(); let g = &mut self.guys[i]; let k = ramp(t, 0.0, 0.10) * (1.0 - ramp(t, 0.30, 0.44)); let quick = 0.7 + 0.5 * g.skill.elude; let to = f * (1.0 - 0.10 * k) + r * 4.6 * quick * k; g.v += (to - g.v).clamp_length_max(46.0 * dt); g.crouch = 0.13 * k; g.bend = 0.24 * k; let _ = s; return true; }
        let Some((Act::Juke(_), t)) = self.guys[i].trick else { return false }; if t > CUT { return false; } let (f, r) = self.guys[i].cut; let s = f.length();
        let g = &mut self.guys[i]; let (to, hard) = if t < FAKE { (f * 0.84 - r * 1.9, 48.0) } else { (f.normalize_or_zero() * (s * 0.78) + r * (4.6 + 3.2 * g.skill.elude), 74.0) }; g.v += (to - g.v).clamp_length_max(hard * dt); let k = ramp(t, 0.0, FAKE) * (1.0 - ramp(t, 0.18, CUT)); g.crouch = 0.17 * k; g.bend = 0.30 * k;
        if t - dt < FAKE && t >= FAKE { g.anim.shove(r * 3.4); let (me, quick) = (g.p, g.skill.elude); if self.jukes.1 > 2.5 { self.jukes.0 = 0; } let again = 0.62f32.powi(self.jukes.0); self.jukes = (self.jukes.0 + 1, 0.0); let way = f.normalize_or_zero();
            for k in 0..self.guys.len() { let o = &self.guys[k]; let d = o.p - me; let l = d.length(); if o.off == self.guys[i].off || !o.up() || o.foe.is_some() || o.jump.is_some() || o.dive.is_some() || l > 5.5 || d.dot(way) < -0.4 { continue; } let odds = (0.70 + (quick - o.skill.quick) * 0.9 - (l - 2.5).max(0.0) * 0.10).clamp(0.15, 0.92) * again; let (a, b) = (self.dice(), self.dice()); if a > odds { continue; }
                // He bites on the fake: his weight goes the wrong way, and now and then his feet go out from under him.
                let o = &mut self.guys[k]; o.trick = None; o.v = o.v * 0.72 - r * 2.7; o.beat = o.beat.max(0.62); o.reel = o.reel.max(0.55); o.anim.shove(-r * 2.2); o.legs = b < 0.13 && l < 3.4; } }
        true
    }
    /// A stiff arm that found someone: the hand stays on him and drives him off while his own body fights to stay up.
    /// Gets in the way of whoever is most dangerous.
    pub fn block(&mut self, i: usize, hold: Option<usize>, dt: f32) {
        let me = self.guys[i].p; let side = self.guys[i].off; let run = !matches!(self.play.kind, Kind::Pass) || hold.is_some_and(|h| h != 5) || self.guys[i].job == Job::Lead && (crate::throws::screen(self.play).is_some() && self.t > 0.25) || self.play.name.contains("Shovel") && self.t > 0.20 && !self.thrown; let save = hold.map_or(self.guys[5].p, |h| self.guys[h].p); self.guys[i].hands = Hands::Ready; let up = if side { 1.0 } else { -1.0 }; if self.guys[i].beat > 0.0 { self.go(i, vec2(0.0, if !side { -4.5 } else if run { 1.0 } else { -1.5 }), dt); return; }
        if let Some(f) = self.guys[i].foe { self.guys[i].hands = Hands::Block; self.guys[i].bend = 0.22; self.guys[i].crouch = 0.12; let drive = (self.guys[i].skill.strong - self.guys[f].skill.strong) * 2.0 + if run { 1.25 } else { -0.55 }; let way = if run && side { vec2((self.guys[f].p.x - save.x).signum() * 0.60, 1.0).normalize() } else if side { (self.guys[f].p - save).normalize_or(Vec2::Y) } else { -Vec2::Y }; let v = way * drive; self.guys[i].v = self.guys[i].v.lerp(v, 1.0 - 0.8f32.powf(dt * 60.0)); self.guys[f].v = self.guys[i].v; return; }
        let taken: Vec<usize> = self.guys.iter().enumerate().filter(|(k, g)| *k != i && g.off == side).filter_map(|(_, g)| g.foe).collect(); let line = self.guys[i].job == Job::Line;
        let pick = self.guys.iter().enumerate().filter(|(k, g)| g.off != side && Some(*k) != hold && g.up() && g.foe.is_none() && !taken.contains(k) && /* Once he is going for the tackle it is too late to block him. */ !(self.user(*k) && matches!(g.trick, Some((Act::Hit | Act::Tackle, _))) && self.prey_of(*k).is_some_and(|x| x.1 < 3.4))).filter(|(_, g)| run || g.job == Job::Rush).map(|(k, g)| (k, g.p.distance(me) + g.p.distance(save) * 0.25 + if line && !run { (g.p.x - me.x).abs() * 0.8 } else { 0.0 })).min_by(|a, b| a.1.total_cmp(&b.1));
        let Some((f, _)) = pick else { let v = if run { vec2(0.0, 3.5 * up) } else { (vec2(me.x, save.y + 2.6) - me) * 1.2 }; self.go(i, v, dt); return };
        let fp = self.guys[f].p; if fp.distance(me) < if run { 1.12 } else { 1.35 } && (fp - me).dot(self.guys[f].p - save) > -0.4 { let r = self.dice(); let t = if run { 2.3 + r * 3.0 } else { 2.9 + r * 4.0 } * if line { 1.0 } else { 0.55 }; let t = if self.turned > 0.0 { 0.45 + r * 0.9 } else { t }; self.guys[i].foe = Some(f); self.guys[f].foe = Some(i); self.guys[f].lock = t; return; }
        let to = if run { fp + (save - fp).normalize_or_zero() * 0.5 } else { fp + (save - fp).normalize_or_zero() * (fp.distance(save) * 0.36).min(2.4) }; let d = to - me; let v = (d * 3.5).clamp_length_max(if run { 7.0 } else { 5.8 }); self.go(i, v, dt);
    }
    fn step(&mut self, dt: f32) {
        let n = self.guys.len(); let hold = self.holder();
        for (i, g) in self.guys.iter_mut().enumerate() { g.loaded = hold == Some(i) && (i != 5 || self.ran); }
        // It takes two to hold on: one who got loose isn't dragged along by a man still pushing at him.
        for i in 0..n { if let Some(f) = self.guys[i].foe { if self.guys[f].foe != Some(i) { self.guys[i].foe = None; } } }
        // Nobody blocks the man with the ball: they tackle him.
        if let Some(h) = hold { if let Some(f) = self.guys[h].foe.take() { self.guys[f].foe = None; } for i in 0..n { if self.guys[i].foe == Some(h) { self.guys[i].foe = None; } } }
        for i in 0..n { let g = &mut self.guys[i]; if g.anim.loose() { continue; } let v = match g.trick { Some((Act::Spin, t)) if t < 0.5 => g.v * 0.9, _ => g.v }; g.p += v * dt; }
        // Room to run out of bounds, then he pulls up before the benches and the wall. The goal posts are padded, not made of air.
        let play = self.phase == Phase::Live; for (i, g) in self.guys.iter_mut().enumerate() { /* Only the man with the ball, and whoever is after a loose one, has any business over the lines. */ let (w, l) = if play && hold != Some(i) { (HW + 0.9, GOAL + 10.0 * YD + 0.9) } else { (HW + 3.6, GOAL + 10.0 * YD + 8.0) };
            // Those off their feet slide to a stop there too, so nobody ends up in the seats.
            if g.anim.loose() { let q = crate::stadium::hold(g.p, 0.8); let d = q - g.p; if d.length() > 0.01 { g.anim.keep_in(d); g.p = q; g.v *= 0.2; } continue; }
            for (p, v, m) in [(&mut g.p.x, &mut g.v.x, w), (&mut g.p.y, &mut g.v.y, l)] { let left = m - p.abs(); if *v * *p > 0.0 && left < 2.2 { *v = v.signum() * v.abs().min((left.max(0.0) * 3.4).max(0.0)); } if left < 0.0 { *p = p.clamp(-m, m); } }
            g.p = crate::stadium::hold(g.p, 1.2); let post = vec2(0.0, g.p.y.signum() * (GOAL + 10.0 * YD + 1.7)); let d = g.p - post; if d.length() < 0.55 { let n = d.normalize_or(vec2(1.0, 0.0)); g.p = post + n * 0.55; let v = g.v.dot(n); if v < 0.0 { g.v -= n * v; } } }
        for i in 0..n { for j in i + 1..n { if !self.guys[i].up() || !self.guys[j].up() { continue; } let d = self.guys[j].p - self.guys[i].p; let l = d.length(); let held = self.guys[i].foe == Some(j); /* A tackler gets all the way to him. */ if !held && self.guys[i].off != self.guys[j].off && (hold == Some(i) && self.guys[j].beat <= 0.0 || hold == Some(j) && self.guys[i].beat <= 0.0) { continue; } let r = if held { 0.80 } else if self.guys[i].off == self.guys[j].off { 0.62 } else { 0.66 }; if l < r || held { let x = d.normalize_or(Vec2::X) * (l - r) * if held { 0.18 } else { 0.35 }; self.guys[i].p += x; self.guys[j].p -= x;
            // What they run into each other with goes from one to the other by weight, and both feel it.
            if !held { let n = d.normalize_or(Vec2::X); let shut = (self.guys[i].v - self.guys[j].v).dot(n); if shut > 0.4 { let (a, b) = (self.guys[i].mass(), self.guys[j].mass()); let foes = self.guys[i].off != self.guys[j].off; let p = shut * a * b / (a + b) * if foes { 1.12 } else if hold == Some(i) || hold == Some(j) { 0.0 } else { 0.35 }; for (k, w, m) in [(i, -1.0f32, a), (j, 1.0, b)] { let g = &mut self.guys[k]; /* A blocker has his feet set for it. */ let u = n * w * (p / m) * if g.off && matches!(g.job, Job::Line | Job::Lead) { 0.22 } else { 1.0 }; g.v += u; g.anim.shove(u * 0.42); if foes && u.length() > 2.2 && g.jump.is_none() { g.reel = g.reel.max(((u.length() - 1.6) * 0.20).min(0.75)); } } } } } } }
        for i in 0..n { let ball = self.look_at(); let g = &self.guys[i]; let v = g.v.length(); let face = match (g.foe, g.job) { _ if g.back && (self.steal.is_some() || self.lays > 0) => yaw_of((self.guys[5].p - g.p).normalize_or(-Vec2::Y) * 5.0 - g.v * 1.5), /* Chest three quarters round to the ball, hips still going his way. */ _ if g.back => { let b = (ball - g.p).normalize_or(-Vec2::Y); let a = b.angle_to(g.v.normalize_or(b)); let most = if self.way == Way::Side { 1.30 } else { 0.70 }; yaw_of(b.rotate(Vec2::from_angle(a.clamp(-most, most)))) }, (Some(f), _) => yaw_of(self.guys[f].p - g.p), (_, Job::Quarter) if hold == Some(i) && !self.ran && g.p.y < self.start => { if let Some((_, _, to, _)) = self.plan.filter(|_| g.throw.is_some()) { yaw_of(to - g.p) } else if self.guys[i].v.length() > 5.0 { yaw_of(g.v) } else { std::f32::consts::PI } } (_, Job::Line) if hold == Some(5) && !self.ran => std::f32::consts::PI, (_, Job::Man(_) | Job::Zone(_)) if v < 5.2 && self.t < 2.2 && hold == Some(5) => 0.0, _ if v > 1.2 => yaw_of(g.v), _ => yaw_of(ball - g.p) }; let g = &mut self.guys[i]; let off = (face - g.yaw + std::f32::consts::PI).rem_euclid(std::f32::consts::TAU) - std::f32::consts::PI; let most = if g.back || g.throw.is_some() { 10.5 } else { 8.5 }; let want = (off * 13.0).clamp(-most, most); g.turning += (want - g.turning).clamp(-85.0 * dt, 85.0 * dt); g.yaw += g.turning * dt; }
    }
    fn look_at(&self) -> Vec2 { match self.ball { Ball::Held(i) => self.guys[i].p, Ball::Air { p, .. } | Ball::Loose { p, .. } | Ball::Kicked { p, .. } | Ball::Dead(p) => p.truncate() } }
    /// Everyone who is off his feet moves as one heap: they push, roll over and hang on to each other, and knock into those still standing.
    fn together(&mut self, rig: &Rig, dt: f32) {
        let falls = |g: &Guy| g.anim.doll.is_some(); let down: Vec<usize> = (0..self.guys.len()).filter(|i| falls(&self.guys[*i])).collect();
        for i in 0..self.guys.len() { for j in i + 1..self.guys.len() { let (a, b) = self.guys.split_at_mut(j); if let (Some(p), Some(q)) = (&mut a[i].anim.doll, &mut b[0].anim.doll) { if p.up.is_none() || q.up.is_none() { continue; } let d = (q.mid() - p.mid()).truncate(); let l = d.length(); if l < 0.95 { let m = d.normalize_or(Vec2::X) * ((0.95 - l) * 0.5).min(0.9 * dt); p.make_room(-m); q.make_room(m); } } } }
        if down.is_empty() { self.grab.clear(); return; }
        let guys = &self.guys; self.grab.retain(|g| falls(&guys[g.0]) && falls(&guys[g.1]) && guys[g.0].anim.doll.as_ref().unwrap().grip.is_some());
        let at = |k: usize| down.iter().position(|x| *x == k).unwrap(); let links: Vec<_> = self.grab.iter().map(|g| (at(g.0), at(g.1), g.2)).collect();
        let near: Vec<usize> = (0..guys.len()).filter(|i| !down.contains(i) && guys[*i].hop().is_none() && down.iter().any(|k| guys[*k].p.distance_squared(guys[*i].p) < 4.5)).collect();
        let mut men: Vec<Body> = down.iter().map(|i| (*guys[*i].anim.doll.as_ref().unwrap().body).clone()).collect();
        for i in &near { let g = &guys[*i]; let v = if g.up() { g.v.clamp_length_max(4.0) } else { Vec2::ZERO }; men.push(Body::new(rig, &g.anim.pose, None, v.extend(0.0), Vec3::ZERO, 1.0, g.look.tall(), g.look.heft())); }
        run(&mut men, down.len(), &links, dt); if let (Some(k), true) = (self.down_by, self.drill.is_none()) { for (a, b, _) in &links { if down[*a] == k { men[*a].ease(self.most); men[*b].ease(self.most); } } /* A big hit drives him back no faster than it came in, either. */ if let Some(h) = down.iter().position(|x| Some(*x) == self.struck) { men[h].ease(self.most); } } let mut men = men.into_iter();
        for i in &down { let d = self.guys[*i].anim.doll.as_mut().unwrap(); *d.body = men.next().unwrap(); d.moved = true; }
        for (i, m) in near.into_iter().zip(men) { let g = &mut self.guys[i]; if m.hard < 0.3 { continue; } let (t, f, push) = (g.look.tall(), g.look.heft(), m.felt.truncate()); let way = push.normalize_or_zero(); g.p += way * (m.hard * 0.010).min(0.03);
            if g.anim.loose() { if m.hard > 4.0 { g.anim.fall(rig, Vec3::ZERO, (way * 0.8).extend(0.0), 0.8, t, f); } continue; } if m.hard > 1.5 { g.anim.shove(way * (m.hard * 0.12).min(0.8)); }
            let low = down.iter().any(|k| { let d = self.guys[*k].anim.doll.as_ref().unwrap(); d.p[0].z < 0.5 && d.mid().truncate().distance(self.guys[i].p) < 1.2 }); let g = &mut self.guys[i]; if !low || g.foe.is_some() || g.jump.is_some() || g.dive.is_some() { continue; } if m.hard > 1.5 { g.v *= 0.90; }
            if m.hard > 5.0 && !matches!(g.trick, Some((Act::Stiff | Act::Truck, _))) && (g.p.x * 73.0 + g.p.y * 31.0).sin() > 0.55 { let v = g.v; g.anim.fall(rig, v.extend(0.2), Vec3::ZERO, 0.25, t, f); if let Some(d) = &mut g.anim.doll { d.body.fight = 0.7; } g.trick = None; } }
    }
    /// Moves the bodies to match.
    pub fn bodies(&mut self, rig: &Rig, dt: f32) {
        // A man already in someone's arms: the rest pull up instead of running through him.
        if let (Some(k), Some(h)) = (self.down_by, self.holder()) { if self.guys[h].anim.loose() { let (p, v) = (self.guys[h].p, self.guys[h].v); for i in (0..self.guys.len()).filter(|i| *i != k && *i != h) { let g = &mut self.guys[i]; let to = p - g.p; let l = to.length(); if g.anim.loose() || g.jump.is_some() || g.dive.is_some() || l > 3.0 { continue; } let n = to / l.max(0.01); let over = (g.v - v).dot(n) - (l - 1.0).max(0.0) * 2.2; if over > 0.0 { g.v -= n * over.min(28.0 * dt); } } } }
        // Someone has it, or it is over: nobody's hands are still out for it.
        if self.drill.is_none() && matches!(self.ball, Ball::Held(_) | Ball::Dead(_)) && (matches!(self.phase, Phase::Dead(_)) || self.got.is_some()) { for (i, g) in self.guys.iter_mut().enumerate() { if i != 5 && matches!(g.hands, Hands::Reach(_) | Hands::One(..)) { g.hands = Hands::Free; } } }
        self.together(rig, dt);
        if let Some(h) = self.slams { match &self.guys[h].anim.doll { Some(d) if d.p[0].z > 0.42 => {} Some(_) => { self.slams = None; self.ev.push(Ev::Slam(h)); } None => self.slams = None } }
        let ball = match self.ball { Ball::Held(i) => self.guys[i].p.extend(1.3), Ball::Air { p, .. } | Ball::Loose { p, .. } | Ball::Kicked { p, .. } | Ball::Dead(p) => p }; let set = self.phase == Phase::Set; let hold = self.holder(); let done = matches!(self.phase, Phase::Dead(_) | Phase::Over); let y0 = self.start; let mut land: Vec<usize> = vec![];
        let prey = hold.filter(|h| !self.guys[*h].anim.loose() && (*h != 5 || self.ran || self.t > 0.5)).map(|h| (self.guys[h].p, self.guys[h].v, self.guys[h].off));
        let flying = matches!(self.ball, Ball::Air { .. }); let side = hold.map(|h| self.guys[h].off);
        let coming = match self.ball { Ball::Air { to, tip: false, .. } => self.steal.or(to), _ => None };
        for i in 0..self.guys.len() {
            let g = &mut self.guys[i]; let (tall, heft) = (g.look.tall(), g.look.heft()); g.anim.kg = g.look.weight as f32 * 0.4536 + 9.0; let mut d = Drive { pos: g.p, vel: g.v, yaw: g.yaw, hands: g.hands, crouch: g.crouch, bend: g.bend, wide: 0.3, look: if hold == Some(i) { g.p.extend(1.5) + way_of(g.yaw).extend(0.0) * 8.0 } else { ball }, throw: g.throw, tall, heft, chop: g.chop, ..Default::default() };
            // Off his stride: bent over his feet, knees deep, a hand going down for the grass at the worst of it.
            if g.reel > 0.0 || g.bent > 0.01 { g.bent += (g.reel - g.bent) * (1.0 - (-dt * 11.0).exp()); let k = g.bent * g.bent * (3.0 - 2.0 * g.bent); let (a, b) = (own(g, self.down), own(g, self.down + 7)); let sway = (self.t * (5.0 + 4.0 * a) + b * 6.3).sin(); d.bend += (0.30 + 0.55 * a + 0.25 * sway) * k; d.crouch += (0.08 + 0.20 * b) * k; d.wide += (0.10 + 0.35 * a) * k; d.yaw += 0.30 * sway * k; if hold != Some(i) && matches!(g.hands, Hands::Free) && g.reel > 0.30 { d.hands = Hands::Flail(self.t + b); } g.reel = (g.reel - dt * (1.1 + 0.9 * b)).max(0.0); }
            if set && i == 10 && self.play.kind == Kind::Kick { d.crouch = 0.46; d.bend = 0.60; d.hands = Hands::Ready; }
            d.leap = g.jump; if let Some((Act::Hurdle, t)) = g.trick { if t < 0.10 { let k = ramp(t, 0.0, 0.06); d.crouch = d.crouch.max(0.15 * k); d.bend = d.bend.max(0.25 * k); } if let Some(t) = g.hop() { d.leap = Some(t / crate::hot::HOP * HANG); d.hop = true; d.z = 1.12 * 4.0 * (t / crate::hot::HOP) * (1.0 - t / crate::hot::HOP) * 0.62; } else if t > 0.6 { d.crouch = d.crouch.max(0.16 * (1.0 - ramp(t, 0.75, 0.95))); } } d.track = coming == Some(i); d.back = g.back;
            if set { d.look = vec3(g.p.x, g.p.y, 1.4) + way_of(g.yaw).extend(0.0) * 9.0; let down = matches!(g.job, Job::Line) || g.job == Job::Rush && g.p.distance(vec2(0.0, y0)) < 6.0 && !g.off; if down { d.hands = Hands::Down; d.crouch = 0.40; d.bend = 0.95; d.wide = 0.9; } else { d.crouch = 0.10; d.bend = 0.25; d.wide = 0.6; d.hands = Hands::Ready; if matches!(g.job, Job::Quarter | Job::Kicker) { d.crouch = 0.05; d.bend = 0.12; } } }
            if done && hold == Some(i) { d.hands = Hands::Carry; }
            if let Some((_, t, from, _)) = self.got.filter(|x| x.0 == i) { let c = g.anim.pose.rot[rig.id.spine[2]]; let give = way_of(g.yaw) * -0.05 * ramp(t, 0.0, 0.12); d.hands = Hands::Tuck(g.anim.pose.at[rig.id.spine[2]] + c * from + give.extend(-0.03 * ramp(t, 0.0, 0.12)), ramp(t, 0.10, 0.46)); if t < 0.30 { d.look = g.anim.pose.at[rig.id.spine[2]] + c * from; } }
            if let Some((Act::Spin, t)) = g.trick { d.spin = ramp(t, 0.02, 0.46) * std::f32::consts::TAU * if g.cut.1.dot(way_of(g.yaw).perp()) > 0.0 { 1.0 } else { -1.0 }; }
            // He runs like anyone until he is about to get there. Only then do his arms open to go round the man.
            if let Some((c, cv, off)) = prey { if off != g.off && !set && !done && g.up() && g.foe.is_none() && g.dive.is_none() && g.jump.is_none() { let to = c - g.p; let l = to.length(); let near = (g.v - cv).dot(to / l.max(0.01)).max(1.0) * 0.17 + 0.80; if l < near.min(2.9) { d.hands = Hands::Wrap(c.extend(if (g.v.normalize_or_zero()).dot(cv.normalize_or_zero()) > 0.5 { 1.18 } else { 1.0 })); d.bend = 0.45; d.crouch = 0.13; } } }
            if let Some((Act::Truck, t)) = g.trick { d.ram = 0.9 * ramp(t, 0.0, 0.12) * (1.0 - ramp(t, 0.40, 0.60)); }
            if let Some((Act::Hit, t)) = g.trick { if t < 0.75 && !set { d.ram = 1.0; d.hands = Hands::Ram; } }
            if self.arm.is_some_and(|u| u.c == i || u.k == i) { let mut e = d; self.duel_pose(rig, i, &mut e, dt); d = e; } let g = &mut self.guys[i];
            // Straight up and down again, by gravity alone. Two men who meet up there come down in a heap.
            if let Some(t) = &mut g.jump { *t += dt; if !g.anim.loose() { g.anim.leap(rig, g.v.extend(3.15), tall, heft); } if let Some(l) = &mut g.anim.doll { l.body.reach = match g.hands { Hands::Reach(p) if flying => Some(match self.ball {
                // The last bit is by eye: right onto where the ball goes past him, however he drifts up there.
                Ball::Air { p: b, v, .. } => { let w = v - l.v[3]; let s = ((p - b).dot(w) / w.length_squared().max(1.0)).clamp(0.0, 0.40); let at = b + w * s; let k = 1.0 - ramp(at.distance(p), 0.40, 0.70); p.lerp(at, k) } _ => p }), _ => None }; if hold == Some(i) { l.body.tuck = true; } if l.body.landed() || *t > 1.2 { g.jump = None; l.body.leap = None; if l.body.trip.is_none() { land.push(i); } } } }
            // Off his feet: he leans into it, then real falling takes over.
            if let (Some(t), true) = (&mut g.dive, g.back && self.steal == Some(i)) { *t += dt; d.flat = ramp(*t, 0.03, 0.36); d.z = (2.9 * *t - 4.9 * *t * *t).max(0.021); if *t > 0.46 || hold == Some(i) { let up = 2.9 - 9.81 * *t; if !g.anim.loose() { g.anim.fall(rig, g.v.extend(up), Vec3::ZERO, 1.0, tall, heft); if let Some(l) = &mut g.anim.doll { l.body.dived = true; l.body.laid = true; l.body.fight = 0.5; l.body.tuck = hold == Some(i); } } } }
            else if let Some(t) = &mut g.dive {
                *t += dt; let load = if g.off { 0.13 } else { 0.09 };
                // Down over the leg he pushes off, then away.
                if !g.anim.loose() { let k = ramp(*t, 0.0, load); d.crouch = d.crouch.max(0.24 * k); d.bend = d.bend.max(0.75 * k); if *t > load { g.anim.fall(rig, g.v.extend(if g.off { 1.60 } else { 0.85 }), Vec3::ZERO, 1.0, tall, heft); if let Some(l) = &mut g.anim.doll { l.body.dived = true; l.body.lay_out(); l.body.tuck = hold == Some(i); } } }
                if let Some(l) = &mut g.anim.doll { if l.body.flying() { let ahead = l.p[3] + g.v.extend(0.0).normalize_or(Vec3::Y) * 0.85 + Vec3::Z * 0.08; l.body.tuck = hold == Some(i); l.body.reach = if hold == Some(i) || hold.is_some() && Some(g.off) == side { None } else { Some(match g.hands { Hands::Reach(p) => p, _ => ahead }) }; } }
            }
            g.anim.tick(rig, &d, dt); if g.anim.step && g.v.length() > 3.0 { self.ev.push(Ev::Step(g.p.distance(self.guys_ctl_pos(i)))); }
            let g = &mut self.guys[i]; if let Some((p, y)) = g.anim.stood.take() { g.p = p; g.v = Vec2::ZERO; g.yaw = y; g.back = false; g.dive = None; g.trick = None; } if let Some(l) = &g.anim.doll { g.p = l.p[0].truncate(); g.v = l.v[0].truncate(); if !done && l.still > 0.5 && hold != Some(i) { g.anim.get_up(); } }
        }
        // Whoever laid the hit and kept his feet runs on.
        if let Some(i) = self.down_by.filter(|i| !self.grab.iter().any(|g| g.0 == *i)) { let g = &mut self.guys[i]; let tall = g.look.tall(); if g.jump.is_none() && g.anim.doll.as_ref().is_some_and(|d| d.t > 0.65 && d.body.able() > 0.75 && d.up.is_none() && d.p[0].z > 0.80 * tall && d.p[3].z > 1.15 * tall) { g.anim.land(); } }
        // Caught himself: upright again, he runs on.
        for g in &mut self.guys { if let Some(d) = &g.anim.doll { if d.body.saved() && d.p[0].z > 0.66 * g.look.tall() && d.p[3].z > 0.98 * g.look.tall() { g.anim.land(); g.reel = 0.35; } } }
        if self.phase == Phase::Over { land.clear(); } for i in land { let p = self.guys[i].p; let near = self.guys.iter().enumerate().any(|(k, g)| k != i && g.off != self.guys[i].off && g.p.distance(p) < 1.0); let g = &mut self.guys[i]; let kick = g.anim.trails().unwrap_or(1); let Some(d) = &mut g.anim.doll else { continue }; if near && d.body.bumped() && self.keeps != Some(i) { let o = d.body.odd; let staged = self.drill.is_some();
            // No two of them come down alike: one trips over his own leg, one gets a hand down, one sinks, one just reels off a few steps.
            if staged || o[0] < 0.42 { d.body.trip = Some((if !staged && o[3] > 0.7 { 1 - kick } else { kick }, None)); d.body.late = if staged { 0.2 } else { 0.42 * o[1] }; } else if o[0] < 0.78 { let v = d.v[0]; d.body.trip = None; d.body.leap = None; d.body.fight = 1.0 - 0.6 * o[1]; d.body.save = Some(d.body.age()); d.body.weak = o[0] > 0.64; d.body.nudge(v.with_z(v.z.max(-0.6)), 0.3); } else { g.anim.land(); g.reel = g.reel.max(0.45 + 0.5 * o[1]); } } else if self.saves == Some(i) { self.saves = None; let v = d.v[0]; d.body.trip = None; d.body.leap = None; d.body.fight = 1.0; d.body.tuck = true; d.body.save = Some(d.body.age()); d.body.nudge(v.with_z(v.z.max(-0.6)), 0.3); } else { g.anim.land(); } }
    }
    fn guys_ctl_pos(&self, i: usize) -> Vec2 { self.guys.get(self.ctl).map_or(self.guys[i].p, |g| g.p) }
    /// Whether he has really got to him: body on body, not just close.
    fn touches(&self, rig: &Rig, i: usize, h: usize, hard: bool) -> bool {
        let man = |k: usize| { let g = &self.guys[k]; Body::new(rig, &g.anim.pose, None, Vec3::ZERO, Vec3::ZERO, 1.0, g.look.tall(), g.look.heft()) }; man(i).space(&man(h), hard) < 0.015
    }
    /// Ankles broken: his feet slide out from under him.
    fn trips(&mut self, rig: &Rig) { for g in &mut self.guys { if !std::mem::take(&mut g.legs) || g.anim.loose() { continue; } let (t, f, v) = (g.look.tall(), g.look.heft(), g.v); g.anim.fall(rig, v.extend(0.0), (v.normalize_or_zero() * 2.4).extend(0.0), 0.25, t, f); if let Some(d) = &mut g.anim.doll { d.body.fight = 0.30; } } }
    fn contact(&mut self, rig: &Rig) {
        let Some(h) = self.holder() else { return }; /* Catching himself he can still be brought down, once the first moment is over. */ let open = self.guys[h].anim.doll.as_ref().is_some_and(|d| d.body.save.is_some_and(|x| d.body.age() - x > 0.45) && !d.body.weak && self.down_by.is_none()); if self.guys[h].anim.loose() && !open || self.guys[h].jump.is_some() { return; }
        // A man who is almost there at full speed leaves his feet and goes for the legs.
        if self.drill.is_none() && !self.steady { for i in 0..self.guys.len() { let (g, c) = (&self.guys[i], &self.guys[h]); if g.off == c.off || g.beat > 0.0 || g.foe.is_some() || g.jump.is_some() || g.dive.is_some() || !g.up() || self.user(i) || !c.up() { continue; } let d = c.p - g.p; let l = d.length(); if !(1.35..2.3).contains(&l) || g.v.length() < 5.0 || c.v.length() < 3.5 { continue; }
            let v = (g.v.length() * 1.06).clamp(6.5, 9.4); let t = l / v; let to = (d + c.v * t).normalize_or(Vec2::Y); if to.dot(g.v.normalize_or_zero()) < 0.80 { continue; } let side = 1.0 - d.normalize_or_zero().dot(-c.v.normalize_or_zero()).max(0.0); let chance = 0.022 * (0.35 + side) * (0.6 + g.skill.tackle * 0.6); if self.dice() < chance { let g = &mut self.guys[i]; g.dive = Some(0.0); g.v = to * v; g.trick = None; } } }
        for i in 0..self.guys.len() {
            let (g, c) = (&self.guys[i], &self.guys[h]); if g.off == c.off || g.beat > 0.0 || g.jump.is_some() { continue; } let flying = g.dive.is_some_and(|t| t < 0.55); if !g.up() && !flying { continue; }
            let d = c.p - g.p; let l = d.length();
            // An arm's length away, before he can get his own hands on him.
            if let (Some((Act::Stiff, _)), None, false, true) = (c.trick, self.arm, flying || g.foe.is_some(), l < 1.12) { let run = c.v.normalize_or_zero(); if (-d).dot(run) > -0.35 * l { let odds = (0.74 + (c.skill.power - g.skill.power) * 0.8 + (c.mass() - g.mass()) * 0.25 - if matches!(g.trick, Some((Act::Hit, _))) { 0.30 } else { 0.0 }).clamp(0.15, 0.93); if self.dice() < odds { let stays = self.dice() > 0.75; let p = self.guys[i].p; self.guys[i].beat = 1.6; self.arm = Some(Duel::new(h, i, false, -d, p, stays)); self.guys[i].anim.shove(-d / l.max(0.1) * 1.8); continue; } /* He knocks the arm away. */ self.guys[h].trick = None; continue; } }
            if l > if flying { 2.2 } else { 1.5 } { continue; } let tied = g.foe.is_some(); let mine = self.user(i); let reach = if !mine || tied { 0.0 } else if matches!(g.trick, Some((Act::Tackle | Act::Hit, _))) { 1.32 } else { 0.95 }; if tied && l > 0.85 || l > reach && !self.touches(rig, i, h, matches!(g.trick, Some((Act::Hit, _)))) { continue; }
            let n = d.normalize_or(Vec2::Y); let close = (g.v - c.v).dot(n).max(0.0); let big = matches!(g.trick, Some((Act::Hit, _))); let wrap = matches!(g.trick, Some((Act::Tackle, _))); let front = (-n).dot(c.v.normalize_or_zero());
            let edge = (g.skill.tackle - 0.80) - (c.skill.elude - 0.72); let mut k = 0.85 + edge * 1.5 + if wrap { 0.15 } else { 0.0 } + if flying { -0.10 } else { 0.0 } + if big { 0.06 } else { 0.0 }; /* A man standing still is easy. */ if c.job != Job::Quarter { k += (3.0 - c.v.length()).max(0.0) * 0.13; } /* Reaching from the side or behind, he only gets an arm on him. */ if !flying && !wrap && c.job != Job::Quarter { k *= lerp(0.70, 1.0, ramp(close, 0.8, 3.5)); k -= (c.v.length() - 6.0).max(0.0) * 0.03; } if mine && !flying { k = k.max((if wrap { 0.93 } else if big { 0.94 } else { 0.76 }) + (edge * 0.9).clamp(-0.14, 0.10) - (1.0 - self.help()) * 0.12); } if tied { k *= if mine && (wrap || big) { 0.40 } else { 0.14 }; } if c.job == Job::Quarter && !self.ran { k += 0.12; }
            match c.trick { Some((Act::Juke(_), t)) if t < 0.50 => k *= 0.25, Some((Act::Spin, t)) if t < 0.5 => k *= 0.30 - 0.22 * (c.skill.elude - 0.72), Some((Act::Hurdle, t)) if (0.08..0.62).contains(&t) => k = if flying { 0.03 } else if big { 0.97 } else { (k * 0.80).max(0.55) }, Some((Act::Stiff, _)) => k *= if front > -0.3 { 0.52 } else { 0.8 }, Some((Act::Truck, _)) if front > 0.4 => k *= 0.30 + 0.6 * (g.skill.power - c.skill.power + 0.25 + (g.mass() - c.mass()) * 0.4).clamp(0.0, 1.0), _ => {} }
            if self.dice() < k { self.bring_down(rig, i, h, n, close, big); return; }
            // Missed him.
            let c = &self.guys[h]; let truck = matches!(c.trick, Some((Act::Truck, _))); let cv = c.v; let bump = if truck { let rel = (cv - self.guys[i].v).dot(-n).max(0.0); -n * (1.6 + rel * 0.42 * c.mass() / (c.mass() + self.guys[i].mass()) * 2.0).min(5.4) } else { cv.normalize_or_zero() * 0.8 }; if truck { self.ev.push(Ev::Truck); } let r = self.dice(); let (gw, cw) = (self.guys[i].mass(), self.guys[h].mass()); let duel = truck && !tied && self.arm.is_none() && self.guys[i].up(); if duel { let p = self.guys[i].p; self.arm = Some(Duel::new(h, i, true, -d, p, false)); } let g = &mut self.guys[i]; g.beat = if mine { 0.48 } else { 1.15 }; if !tied { g.foe = None; } if !tied && !duel && (truck || (big || r < 0.45) && (!mine || r < 0.35)) { let (t, f, v) = (g.look.tall(), g.look.heft(), g.v); if !g.anim.loose() { g.anim.fall(rig, if truck { ((v * gw + cv * cw) / (gw + cw)).extend(0.2) } else { (v * 0.8).extend(0.3) }, bump.extend(0.0), 1.1, t, f); if let Some(d) = &mut g.anim.doll { d.body.fight = if truck { 0.22 } else { 0.8 }; } } } let gv = self.guys[i].v; let (gm, cm) = (self.guys[i].mass(), self.guys[h].mass()); let strong = self.guys[h].skill.power; let c = &mut self.guys[h];
            // He keeps the ball and his feet, but not his stride: the blow pushes him off his line, he pitches forward and catches himself.
            let blow = n * (close * gm / (gm + cm) * if tied { 0.30 } else if truck { 0.45 } else { 0.85 }) + (gv - cv) * 0.06; c.v = c.v * if tied { 0.97 } else { 0.90 } + blow.clamp_length_max(3.2); c.anim.shove(n * 1.0 + blow * 0.55); if !matches!(c.trick, Some((Act::Juke(_) | Act::Spin, _))) { c.reel = c.reel.max(((0.20 + blow.length() * 0.20) * (1.25 - 0.45 * strong) * if tied { 0.4 } else { 1.0 }).clamp(0.2, 0.95)); }
        }
    }
    /// One runner, one tackler and nobody else about.
    pub fn stage_drill(&mut self, rig: &Rig, how: Tackle) {
        self.line_up(rig); self.drill = Some((how, 0.0)); self.ctl = 10; for (i, g) in self.guys.iter_mut().enumerate() { if i != 10 && i != 16 { g.p = vec2(-60.0, -40.0 - i as f32 * 2.0); } g.v = Vec2::ZERO; }
        let from = match how { Tackle::Wrap => vec2(0.5, 13.5), Tackle::Stick => vec2(0.2, 15.0), Tackle::HipDrop => vec2(-4.2, 1.0), Tackle::Drag => vec2(0.15, -2.2), Tackle::Ankle => vec2(0.3, -2.6), Tackle::Lift | Tackle::Toss | Tackle::Suplex => vec2(0.1, 13.5) };
        self.guys[10].p = Vec2::ZERO; self.guys[16].p = from; self.guys[10].v = vec2(0.0, 6.6); for i in [10, 16] { self.guys[i].foe = None; self.guys[i].yaw = std::f32::consts::PI; self.guys[i].anim.reset(rig); } self.ball = Ball::Held(10); self.phase = Phase::Live; self.ran = true;
    }
    pub fn tick_drill(&mut self, rig: &Rig, dt: f32) { self.run_drill(rig, dt); self.grips(rig, dt); }
    fn run_drill(&mut self, rig: &Rig, dt: f32) {
        let Some((how, t)) = self.drill else { return }; self.drill = Some((how, t + dt)); if self.lays > 0 { self.tick_lay(rig, t, dt); return; } if self.reel { self.tick_reel(rig, t, dt); return; } if self.snag { self.tick_snag(rig, t, dt); return; } let (r, d) = (self.guys[10].p, self.guys[16].p); let loose = self.guys[10].anim.loose() || self.down_by.is_some();
        // One move on one man coming at him.
        if let Some(a) = self.show { let c = 10; self.jukes.1 += dt; if let Some((_, t)) = &mut self.guys[c].trick { *t += dt; if *t > 0.62 { self.guys[c].trick = None; } } for i in [c, 16] { let g = &mut self.guys[i]; g.beat -= dt; g.crouch = 0.0; g.bend = 0.0; g.hands = Hands::Free; }
            if self.guys[c].trick.is_none() && r.distance(d) < match a { Act::Juke(_) => 3.8, Act::Stiff => 2.8, Act::Hurdle => 3.8, _ => 3.0 } && self.guys[16].beat <= 0.0 && d.y > r.y { self.trick_for(c, a); }
            if !self.guys[c].anim.loose() { self.run_moves(c); if !self.juke(c, dt) { let v = vec2(0.0, self.guys[c].top()); self.go(c, v, dt); } let g = &mut self.guys[c]; g.p += g.v * dt; g.yaw = turn_to(g.yaw, yaw_of(g.v), 8.0 * dt); }
            if !self.guys[16].anim.loose() { let to = r + self.guys[c].v * 0.25; self.chase(16, to, dt); let g = &mut self.guys[16]; g.p += g.v * dt; if g.v.length() > 0.8 { g.yaw = turn_to(g.yaw, yaw_of(g.v), 8.0 * dt); } }
            self.duel(rig, dt); self.trips(rig); self.bodies(rig, dt); self.contact(rig); return; }
        // Running with the ball: hard cuts, a stop, and off again.
        if self.cuts { let to = match (t * 1.25) as usize % 6 { 0 => vec2(0.0, 7.8), 1 => vec2(5.2, 5.4), 2 => vec2(-5.6, 5.0), 3 => vec2(0.6, 7.6), 4 => vec2(0.3, 1.2), _ => vec2(5.0, 6.0) }; let g = &mut self.guys[10]; let d = to - g.v; g.v += d.clamp_length_max(16.0 * dt); g.p += g.v * dt; g.yaw += ((yaw_of(g.v) - g.yaw + std::f32::consts::PI).rem_euclid(std::f32::consts::TAU) - std::f32::consts::PI) * (9.0 * dt).min(1.0); g.hands = Hands::Carry; self.guys[16].p = vec2(-60.0, -40.0); self.bodies(rig, dt); return; }
        if !loose {
            self.guys[10].v = vec2(0.0, 6.6); let top = match how { Tackle::Wrap => 5.2, Tackle::Stick => 7.2, Tackle::Lift => 6.2, Tackle::Suplex | Tackle::Toss if d.y > r.y => 5.0, _ => 8.3 }; let to = r + vec2(0.0, 6.6) * (r.distance(d) / (top + 4.0)).min(0.6) - d; let v = to.normalize_or(Vec2::Y) * top; self.guys[16].v = self.guys[16].v.lerp(v, (8.0 * dt).min(1.0)); self.guys[16].yaw = yaw_of(self.guys[16].v); self.guys[10].hands = Hands::Carry; self.guys[16].hands = Hands::Free;
             if matches!(how, Tackle::Stick | Tackle::Lift) && r.distance(d) < if how == Tackle::Lift { 4.0 } else { 6.0 } && self.guys[16].trick.is_none() { self.guys[16].trick = Some((Act::Hit, 0.0)); }
            if how == Tackle::Ankle && r.distance(d) < 2.6 && self.guys[16].dive.is_none() { self.guys[16].dive = Some(0.0); self.guys[16].v = to.normalize_or(Vec2::Y) * 10.4; } if self.guys[16].dive.is_some() { self.guys[16].hands = Hands::Reach((r + vec2(0.0, 0.3)).extend(0.45)); if !self.guys[16].anim.loose() { self.guys[16].v = self.guys[16].v.normalize_or(Vec2::Y) * 10.4; } }
            for i in [10, 16] { let v = self.guys[i].v; if !self.guys[i].anim.loose() { self.guys[i].p += v * dt; } }
            let l = r.distance(d); if if how == Tackle::Ankle { l < 1.15 } else { l < 1.5 && self.touches(rig, 16, 10, how == Tackle::Stick) } { let n = (r - d).normalize_or(Vec2::Y); let close = (self.guys[16].v - self.guys[10].v).dot(n).max(0.0); self.bring_down(rig, 16, 10, n, close, how == Tackle::Stick); }
        } else { self.heave(); for i in [10, 16] { let g = &mut self.guys[i]; g.hands = Hands::Free; g.bend = 0.0; g.crouch = 0.0; if !g.anim.loose() { let v = g.v; g.p += v * dt; } if g.anim.doll.as_ref().is_some_and(|d| d.still > 0.30) { g.anim.get_up(); } if !g.anim.loose() { g.v *= 1.0 - (4.0 * dt).min(1.0); } } if matches!(self.ball, Ball::Loose { .. }) { self.fly(rig, dt); } }
        if let Some((_, t)) = &mut self.guys[16].trick { *t += dt; if *t > 1.1 { self.guys[16].trick = None; } }
        self.bodies(rig, dt);
    }
    /// Two men go up for one ball, and the one who gets it comes down off balance.
    pub fn stage_snag(&mut self, rig: &Rig) {
        self.stage_drill(rig, Tackle::Wrap); self.snag = true; self.guys[10].p = vec2(60.0, 40.0); self.guys[16].p = vec2(-60.0, 40.0);
        for (i, x) in [(17, 0.0), (6, 1.15)] { let g = &mut self.guys[i]; g.p = vec2(x, -4.0); g.v = vec2(0.0, 5.6); g.foe = None; g.yaw = std::f32::consts::PI; g.anim.reset(rig); } self.high = 2.52; self.ctl = 17;
        let (p, to, time) = (vec3(-12.0, 15.0, 2.0), vec3(-0.04, 4.98, 2.52), 1.55f32); self.ball = Ball::Air { p, v: loft(p, to, time), to: Some(17), by: 5, t: 0.0, tip: false, deep: true };
    }
    /// Both run under a deep ball. The catcher goes up first, the other takes his legs, and he rolls out of it and runs on.
    pub fn stage_flip(&mut self, rig: &Rig) {
        self.stage_snag(rig); self.flip = true; self.ctl = 6; for (i, x) in [(6, 0.0), (17, 0.80)] { let g = &mut self.guys[i]; g.p = vec2(x, -4.0 - if i == 17 { 0.35 } else { 0.0 }); }
        let (p, to, time) = (vec3(-5.0, -17.0, 2.0), vec3(-0.04, 4.98, 2.50), 1.55f32); self.ball = Ball::Air { p, v: loft(p, to, time), to: Some(6), by: 5, t: 0.0, tip: false, deep: true };
    }
    /// Up the sideline: he and the corner go up shoulder to shoulder, he comes down with it and runs, and the safety is waiting.
    pub fn stage_reel(&mut self, rig: &Rig) {
        self.stage_flip(rig); self.flip = false; self.reel = true; self.drill = Some((Tackle::Stick, 0.0)); let x = HW - 3.4;
        for (i, dx, dy) in [(6, 0.0, 0.0), (17, -0.60, -0.10)] { let g = &mut self.guys[i]; g.p = vec2(x + dx, -4.0 + dy); }
        let s = &mut self.guys[20]; s.p = vec2(x - 8.0, 27.0); s.v = Vec2::ZERO; s.yaw = yaw_of(vec2(0.4, -0.9)); s.foe = None; s.anim.reset(rig);
        if let Ball::Air { p, .. } = &mut self.ball { p.x += x; }
    }
    /// All out for a ball just too far ahead of him, or over the line with it.
    pub fn stage_lay(&mut self, rig: &Rig, k: u8) {
        self.stage_flip(rig); self.flip = false; self.snag = false; self.high = 1.45; self.lays = k; let g = &mut self.guys[6]; g.p = vec2(0.0, -4.0); g.v = vec2(0.0, 7.4); self.guys[17].p = vec2(-60.0, 40.0); self.ctl = 6;
        if k == 1 { let (p, to, time) = (vec3(-9.0, -12.0, 2.0), vec3(-0.07, 8.30, 1.28), 1.55f32); self.ball = Ball::Air { p, v: loft(p, to, time), to: Some(6), by: 5, t: 0.0, tip: false, deep: true }; } else if k == 4 { let (p, to, time) = (vec3(5.5, -15.0, 2.0), vec3(0.05, 7.95, 1.62), 1.55f32); self.ball = Ball::Air { p, v: loft(p, to, time), to: Some(6), by: 5, t: 0.0, tip: false, deep: true }; } else if k == 3 { let (p, to, time) = (vec3(3.5, -16.0, 2.0), vec3(0.12, 8.28, 1.66), 1.55f32); self.ball = Ball::Air { p, v: loft(p, to, time), to: Some(6), by: 5, t: 0.0, tip: false, deep: true }; } else { self.ball = Ball::Held(6); }
    }
    fn tick_lay(&mut self, rig: &Rig, t: f32, dt: f32) {
        const AT: f32 = 1.55; let left = AT - t; let a = 6; if t == 0.0 { for _ in 0..12 { self.bodies(rig, 1.0 / 60.0); } }
        if let Ball::Air { p, v, to, by, t: w, tip, deep } = self.ball { let (p, v) = sail(p, v, dt); self.ball = Ball::Air { p, v, to, by, t: w + dt, tip, deep };
            let at = p.truncate() + v.truncate() * left.max(0.0); let h = self.hands_for(a, at, left.max(0.0), p, true); let g = &mut self.guys[a]; let out = g.dive.is_some(); let full = self.stretch(rig, a, p, v, left); let g = &mut self.guys[a]; g.hands = if out { full } else { h.unwrap_or(Hands::Free) };
            let m = crate::grip::cup(rig, &g.anim.pose, g.look.tall()); if m.distance(p) < 0.20 || left < -0.02 && m.distance(p) < 0.34 { self.take(rig, a); self.ev.push(Ev::Catch(a, true)); } else if p.z < 0.1 { self.ball = Ball::Loose { p, v, t: 0.0 }; } }
        if self.lays == 3 { let g = &mut self.guys[a]; if left < 0.80 && left > 0.0 { g.back = true; } let face = if g.back { yaw_of(vec2(0.25, -1.0)) } else { std::f32::consts::PI }; if !g.anim.loose() { let off = (face - g.yaw + std::f32::consts::PI).rem_euclid(std::f32::consts::TAU) - std::f32::consts::PI; g.turning += ((off * 13.0).clamp(-10.5, 10.5) - g.turning).clamp(-85.0 * dt, 85.0 * dt); g.yaw += g.turning * dt; } }
        if self.lays != 4 && left < 0.42 && self.guys[a].dive.is_none() && self.guys[a].up() && t < AT + 0.3 { self.guys[a].dive = Some(0.0); } if let Some(x) = &mut self.got { x.1 += dt; }
        let g = &mut self.guys[a]; if g.anim.loose() { if g.anim.doll.as_ref().is_some_and(|d| d.up.is_none() && d.t > 0.72 && d.p[0].z < 0.40 && d.v[0].length() < 5.2) { g.anim.pop_up(); } } else { if self.lays == 2 || self.lays == 4 && t > AT + 0.1 { g.hands = Hands::Carry; } let v = g.v; g.p += v * dt; if g.dive.is_none() && t > AT && self.lays != 4 { g.v *= 1.0 - (4.0 * dt).min(1.0); } }
        if matches!(self.ball, Ball::Loose { .. }) { self.fly(rig, dt); } self.bodies(rig, dt);
    }
    fn tick_reel(&mut self, rig: &Rig, t: f32, dt: f32) {
        const AT: f32 = 1.55; let left = AT - t; let (a, b, s) = (6, 17, 20);
        if let Ball::Air { p, v, to, by, t: w, tip, deep } = self.ball { let (p, v) = sail(p, v, dt); self.ball = Ball::Air { p, v, to, by, t: w + dt, tip, deep };
            if t == 0.0 { for _ in 0..12 { self.bodies(rig, 1.0 / 60.0); } self.guys[a].anim.other_foot(); }
            for i in [a, b] { let at = p.truncate() + v.truncate() * left.max(0.0); let h = self.hands_for(i, at, left.max(0.0), p, i == a); let up = self.guys[i].jump.is_some() || self.guys[i].anim.loose(); let h = if up && left > -0.05 { Some(self.stretch(rig, i, p, v, left)) } else { h }; let g = &mut self.guys[i]; g.hands = h.unwrap_or(Hands::Free); g.yaw = turn_to(g.yaw, std::f32::consts::PI + if left < 0.7 && i == b { 0.35 } else { 0.0 }, 3.0 * dt); if i == b { g.v.x = if left < 0.6 { 0.55 } else { 0.0 }; }
                if left < if i == a { 0.31 } else { 0.27 } && g.jump.is_none() && !g.anim.loose() { g.jump = Some(0.0); } }
            if left <= 0.0 { self.take(rig, a); self.ctl = a; self.keeps = Some(a); self.ev.push(Ev::Catch(a, true)); self.mid_air(rig, a); self.down_by = None; } }
        if left < 0.0 { self.guys[b].hands = Hands::Free; } if let Some(x) = &mut self.got { x.1 += dt; }
        // Away up the sideline.
        let run = t > AT && self.guys[a].up() && self.guys[a].jump.is_none(); if run && self.down_by.is_none() { let g = &mut self.guys[a]; if t > AT + 0.5 { g.hands = Hands::Carry; } let to = vec2(((HW - 1.5 - g.p.x) * 1.2).clamp(-1.5, 1.5), 8.3); g.v += (to - g.v).clamp_length_max(6.5 * dt); g.yaw = turn_to(g.yaw, yaw_of(g.v), 6.0 * dt); }
        // The safety comes down at an angle, reading where he will be, and drops his shoulder.
        let (r, rv) = (self.guys[a].p, self.guys[a].v); let g = &mut self.guys[s]; if self.down_by.is_none() && !g.anim.loose() { let l = r.distance(g.p); let far = t < AT - 0.2; let to = if far { vec2(1.4, -1.5) } else { let ahead = r + rv * (l / 13.0).min(1.0); (ahead - g.p).normalize_or(-Vec2::Y) * 7.2 }; g.v += (to - g.v).clamp_length_max(8.0 * dt); g.yaw = turn_to(g.yaw, yaw_of(g.v), 8.0 * dt); if l < 4.6 && !far && g.trick.is_none() { g.trick = Some((Act::Hit, 0.0)); }
            let hits = l < 1.5 && run && self.touches(rig, s, a, true); if hits { let g = &self.guys[s]; let n = (r - g.p).normalize_or(Vec2::X); let close = (g.v - rv).dot(n).max(0.0); self.bring_down(rig, s, a, n, close, true); } }
        for i in [a, b, s] { let g = &mut self.guys[i]; if g.anim.loose() { if i == b && g.anim.doll.as_ref().is_some_and(|d| d.still > 0.5) { g.anim.get_up(); } } else { let v = g.v; g.p += v * dt; if i == b && t > AT { g.v *= 1.0 - (3.0 * dt).min(1.0); } if let Some((_, t)) = &mut g.trick { *t += dt; if *t > 1.2 { g.trick = None; } } } }
        if matches!(self.ball, Ball::Loose { .. }) { self.fly(rig, dt); } self.bodies(rig, dt);
    }
    fn tick_snag(&mut self, rig: &Rig, t: f32, dt: f32) {
        const AT: f32 = 1.55; let left = AT - t; let (a, b) = if self.flip { (6, 17) } else { (17, 6) };
        if let Ball::Air { p, v, to, by, t: s, tip, deep } = self.ball { let (p, v) = sail(p, v, dt); self.ball = Ball::Air { p, v, to, by, t: s + dt, tip, deep };
            if t == 0.0 { for _ in 0..12 { self.bodies(rig, 1.0 / 60.0); } self.guys[a].anim.other_foot(); }
            for i in [a, b] { let at = p.truncate() + v.truncate() * left.max(0.0); let h = self.hands_for(i, at, left.max(0.0), p, i == a); let up = self.guys[i].jump.is_some() || self.guys[i].anim.loose(); let h = if up && left > -0.05 { Some(self.stretch(rig, i, p, v, left)) } else { h }; let g = &mut self.guys[i]; g.hands = h.unwrap_or(Hands::Free); g.yaw = turn_to(g.yaw, std::f32::consts::PI + if left < 0.75 && !self.flip { 0.25 } else { 0.0 }, 3.0 * dt); if left < if i == a { if self.flip { 0.30 } else { 0.34 } } else if self.flip { 0.06 } else { 0.22 } && g.jump.is_none() && !g.anim.loose() { g.jump = Some(0.0); } }
            if left <= 0.0 { self.take(rig, a); self.ctl = a; self.ev.push(if a == 17 { Ev::Pick(17) } else { Ev::Catch(6, true) }); self.mid_air(rig, a); } }
        if left < 0.0 { self.guys[b].hands = Hands::Free; }
        if let Some(x) = &mut self.got { x.1 += dt; }
        for i in [a, b] { let on = self.flip && i == a; let g = &mut self.guys[i]; if g.anim.loose() { if g.anim.doll.as_ref().is_some_and(|d| d.still > if self.flip && !on { 1.3 } else { 0.30 } || on && d.body.lain() > 0.50) { g.anim.get_up(); } } else { let v = g.v; g.p += v * dt; if on && t > AT + 0.5 { g.hands = Hands::Carry; g.v = g.v.lerp(vec2(0.0, 6.0), (2.2 * dt).min(1.0)); g.yaw = turn_to(g.yaw, std::f32::consts::PI, 5.0 * dt); } else if t > AT { g.v *= 1.0 - (4.0 * dt).min(1.0); } } }
        self.bodies(rig, dt);
    }
    /// How likely he is to get this man off the ground.
    fn might(&self, i: usize, h: usize) -> f32 { let (g, c) = (&self.guys[i], &self.guys[h]); (0.62 + (g.mass() - c.mass()) * 0.9 + (g.skill.power - c.skill.power) * 1.2 + (g.skill.tackle - 0.75) * 0.7).clamp(0.12, 0.95) }
    /// Another press with his arms round him: he squeezes, and the man goes down sooner.
    pub fn squeeze(&mut self, i: usize) { let Some(h) = self.grab.iter().find(|g| g.0 == i).map(|g| g.1) else { return }; if let Some(d) = &mut self.guys[h].anim.doll { d.body.fight = (d.body.fight - 0.14).max(0.0); } if let Some(d) = &mut self.guys[i].anim.doll { d.body.fight = (d.body.fight + 0.15).min(1.0); } }
    /// He has him wrapped up and both still stand: pulling the button now lifts him, slams him or throws him.
    fn heave(&mut self) {
        let (c, Some(Some(to))) = (self.ctl, self.clutch) else { return }; if self.auto && !self.steady { return; } let Some(k) = self.grab.iter().position(|g| g.0 == c && g.2 == Tackle::Wrap) else { return }; let h = self.grab[k].1; let odds = self.might(c, h);
        let stands = |g: &Guy, least: f32| g.anim.doll.as_ref().is_some_and(|d| d.t > 0.06 && d.t < 1.1 && d.p[0].z > least * g.look.tall()); if !stands(&self.guys[c], 0.56) || !stands(&self.guys[h], 0.70) || !self.guys[c].anim.doll.as_ref().is_some_and(|d| d.body.holds()) || self.heaved { return; } self.heaved = true; if self.dice() > odds && !self.steady { return; }
        self.grab[k].2 = to; self.slams = Some(h); for (i, f) in [(c, 1.0), (h, 0.02)] { if let Some(d) = &mut self.guys[i].anim.doll { d.body.anew(); d.body.fight = f; d.t = 0.0; } }
    }
    /// Takes him down. How depends on where the tackler comes from, how fast, and how low.
    fn bring_down(&mut self, rig: &Rig, i: usize, h: usize, n: Vec2, close: f32, big: bool) {
        let (gv, cv) = (self.guys[i].v, self.guys[h].v); let run = cv.normalize_or(n); let front = -n.dot(run); let low = self.guys[i].dive.is_some(); let r = self.dice();
        let strong = self.guys[i].who.pounds as f32 > self.guys[h].who.pounds as f32 * 0.86; let how = if big { Tackle::Stick } else if low { Tackle::Ankle } else if self.caught && self.drill.is_none() && !self.user(i) && cv.length() > 5.0 && r > if front < 0.35 { 0.74 } else { 0.86 } { Tackle::Ankle } else if front < -0.45 { if r < 0.55 { Tackle::Drag } else { Tackle::HipDrop } } else if front < 0.35 { if r < 0.03 && strong { Tackle::Toss } else if r < 0.50 { Tackle::HipDrop } else { Tackle::Wrap } } else if strong && close > 3.0 && r < 0.07 && !self.user(i) { if r < 0.04 { Tackle::Lift } else if r < 0.055 { Tackle::Suplex } else { Tackle::Toss } } else { Tackle::Wrap };
        // His own man: holding the button wraps, pulling it one way or another says what comes next, and a tap is only a shoulder and an arm.
        self.seat_of(i); let mine = i == self.ctl && !self.auto && !big && !low; let how = match self.clutch.filter(|_| mine) { Some(k) => { let odds = self.might(i, h); match k { Some(t) if front > -0.45 && self.dice() < odds => t, _ if front < -0.45 => Tackle::Drag, _ => Tackle::Wrap } } None => how };
        let how = self.drill.map_or(how, |d| d.0);
        let (mi, mh) = (self.guys[i].who.pounds as f32, self.guys[h].who.pounds as f32); let k = mi / (mi + mh); let both = cv * (1.0 - k) + gv * k; let hard = how == Tackle::Stick;
        // Speeds after the bodies meet: what they had between them, never more.
        let (hv, hit, high, tv) = match how {
            // The shoulder stops him dead and sends his chest back the way he came. The heavier man wins, and most of it is still where the bodies meet.
            Tackle::Stick => (cv.lerp(both, 0.55) + n * (close * 0.12).min(1.3), n * (close * 0.44).min(4.8), 1.18, gv.lerp(both, 0.20)),
            Tackle::Wrap => (both * 0.95 + n * (close * 0.10).min(0.9), n * (close * 0.30).min(2.6), 0.95, both * 0.95 + n * (close * 0.16).min(1.4)),
            Tackle::Lift => (both * 0.92 + n * (close * 0.16).min(1.4), n * (close * 0.28).min(2.4), 0.80, both * 0.95 + n * (close * 0.24).min(2.2)),
            Tackle::Suplex | Tackle::Toss => (both * 0.85, Vec2::ZERO, 0.80, both * 0.80),
            Tackle::HipDrop => (cv * 0.92, -run * 1.5, 0.70, cv * 0.84),
            Tackle::Drag => (cv * 0.94, -run * 0.8, 1.30, cv * 0.90),
            Tackle::Ankle => (cv * 0.98, -run * (2.4 + cv.length() * 0.34), 0.28, cv * 0.40 + gv * 0.45) };
        { let g = &mut self.guys[h]; let (t, f) = (g.look.tall(), g.look.heft()); g.anim.fall(rig, hv.extend(0.0), hit.extend(0.0), high, t, f); g.trick = None; g.dive = None; }
        // Both men go down. The one who lowered his shoulder is knocked back off it, still trying to catch himself.
        { let g = &mut self.guys[i]; let (t, f) = (g.look.tall(), g.look.heft()); let drop = match how { Tackle::HipDrop => -1.6, Tackle::Drag => -0.8, Tackle::Ankle => -0.8, _ => 0.0 }; if g.anim.loose() { if let Some(d) = &mut g.anim.doll { if low { d.nudge(tv.extend(-0.6), 0.3); } else { d.nudge(tv.extend(drop), 0.6); } } } else { g.anim.fall(rig, tv.extend(drop), Vec3::ZERO, 1.0, t, f); if hard { if let Some(d) = &mut g.anim.doll { d.body.fight = 0.06; d.body.press((gv * 0.9 + n * 1.2).clamp_length_max(gv.length() + 0.5).extend(0.0), 0.7); } } } if let (false, Some(d)) = (hard, &mut g.anim.doll) { d.grip = Some(4.0); } g.foe = None; g.trick = None; }
        let fight = match how { Tackle::Wrap => 0.50, Tackle::Drag => 0.60, Tackle::HipDrop => 0.55, Tackle::Ankle => 0.30, Tackle::Lift | Tackle::Suplex | Tackle::Toss => 0.02, Tackle::Stick => 0.0 }; /* The harder they meet, the less he has left to stand on. */ let fight = fight * (1.0 - 0.75 * ramp(close + cv.length() * 0.35, 4.0, 8.5)); let (a, b) = (strength(&self.guys[i]), strength(&self.guys[h])); let gap = (a - b) * 0.8; if let Some(d) = &mut self.guys[i].anim.doll { d.body.might = (a + gap).clamp(0.05, 1.0); } if let Some(d) = &mut self.guys[h].anim.doll { d.body.might = (b - gap).clamp(0.05, 1.0) * if hard { 0.35 } else { 1.0 }; d.body.tuck = true; d.body.fight = fight; } /* He put all of himself into it, so he goes through him and down on top. */ if hard { if let Some(d) = &mut self.guys[i].anim.doll { d.body.might *= 0.40; d.body.fight = 0.0; } } if matches!(how, Tackle::Wrap | Tackle::Drag) { if let Some(d) = &mut self.guys[i].anim.doll { d.body.fight = 0.7; } } if !hard { self.grab.push((i, h, how)); } if let Some(f) = self.guys[h].foe.take() { self.guys[f].foe = None; }
        if how.lifts() { self.slams = Some(h); } self.rough(i, h, how, front < -0.45);
        self.most = cv.length().max(gv.length()).max(3.0) + 0.25; self.struck = Some(h); self.down_by = Some(i); if hard { self.ev.push(Ev::Hit(i)); } if self.guys[i].me { self.worth += 1.2 + hard as u32 as f32; }
        if self.dice() < if hard { 0.10 } else { 0.012 } { let (p, _) = self.spot(rig); let up = 1.0 + self.dice() * 1.2; let v = both * 0.6 + n * 1.2; self.ball = Ball::Loose { p, v: v.extend(up), t: 0.0 }; self.ev.push(Ev::Fumble); if self.guys[i].me { self.tally_ff(); } }
        // His legs cut from under him at full speed: head over heels, and now and then round and back up onto his feet.
        else if how == Tackle::Ankle && self.drill.is_none() && cv.length() > 5.6 && self.dice() < 0.45 { self.grab.retain(|x| x.1 != h); if let Some(d) = &mut self.guys[h].anim.doll { let v = d.v[0]; d.body.nudge(v.with_z(v.z.max(1.9)), 0.8); d.body.flip(3.4); } if self.caught && self.dice() < 0.50 { self.gets_away(h); } }
    }
    fn tally_ff(&mut self) { match self.guys[self.ctl].who.pos.as_str() { "DE" => self.stat[3] += 1, "LB" => self.stat[4] += 1, "CB" | "S" => self.stat[3] += 1, _ => {} } self.worth += 4.0; }
    fn fly(&mut self, rig: &Rig, dt: f32) {
        // Letting go of a throw.
        if self.holder() == Some(5) && self.guys[5].off { if let (Some(t), Some((k, _, to, time))) = (self.guys[5].throw, self.plan) { if t >= 0.0 { self.way = self.style(k); /* What the man did since the arm came forward still counts for half of it. */ let to = if k < 11 && !self.moss && self.steal.is_none() && self.lays == 0 && self.guys[k].up() { let now = self.ahead(k, time); if now.distance(to) < 5.0 && crate::review::inside(now.extend(0.0)) > 0.4 && crate::review::inside(to.extend(0.0)) > 0.8 { to.lerp(now, 0.55) } else { to } } else { to }; if self.sent == crate::throws::Pass::Touch && !self.moss && self.steal.is_none() { match self.way { Way::Up => self.high = self.high.max(2.46), Way::Low => self.high = 0.72, Way::Side => self.high = 1.62, Way::Over => self.high = 1.72, Way::One => self.high = 1.86, Way::Out => self.high = 0.95, Way::Round => {} } } let to = if self.way == Way::Out { to + self.guys[k].v.normalize_or_zero() * 0.9 } else { to }; let (mut p, _) = self.spot(rig); p.z = p.z.max(1.6); let time = if k == 99 { 1.4 } else { time }; let d = to - p.truncate(); let v = loft(p, to.extend(if k == 99 { 1.45 } else { self.high }), time); let q = &self.guys[5]; self.wob = 0.025 + 0.05 * (1.0 - q.skill.arm) + if self.near(q.p, false).1 < 1.8 { 0.09 } else { 0.0 }; let deep = d.length() > 24.0; self.ball = Ball::Air { p, v, to: (k < 11).then_some(k), by: 5, t: 0.0, tip: false, deep }; self.plan = Some((k, 0.0, to, time)); self.ev.push(Ev::Throw(deep)); self.seat_for(self.has); if self.on_offense() && self.solo.is_none() && k < 11 { self.ctl = k; } if k < 11 && self.guys[k].me && self.guys[k].who.pos != "RB" { self.stat[1] += 1; } if self.guys[5].me { self.stat[1] += 1; } for g in &mut self.guys { g.tried = false; } self.juggled = None; } } }
        match self.ball {
            Ball::Air { mut p, mut v, to, by, t, tip, deep } => {
                let from = p; (p, v) = sail(p, v, dt); if tip { self.turn = (Quat::from_scaled_axis(self.roll * dt) * self.turn).normalize(); } else { self.turn = self.spiral(v); self.roll = v.normalize_or(Vec3::Y) * 39.0; } self.ball = Ball::Air { p, v, to, by, t: t + dt, tip, deep };
                // Off hands that didn't catch it.
                if t > 0.12 { for g in self.guys.iter().filter(|g| g.tried && matches!(g.hands, Hands::Reach(_) | Hands::One(..))) { if let Some((q, w)) = crate::grip::off_hands(rig, &g.anim.pose, g.look.tall(), (p, self.turn), v, g.v.extend(0.0)) { (p, v) = (q, w); self.ball = Ball::Air { p, v, to: None, by, t: t + dt, tip: true, deep }; break; } } }
                if p.z < 0.12 { self.ev.push(Ev::Miss); self.ball = Ball::Loose { p, v, t: 9.0 }; self.whistle(None, true); return; }
                if t < 0.12 { return; } let mut l: Vec<(f32, usize)> = self.guys.iter().enumerate().filter(|(i, g)| *i != 5 && !g.tried && g.foe.is_none() && g.job != Job::Line).filter_map(|(i, g)| { let c = if let Some(d) = &g.anim.doll { if g.jump.is_some() { d.p[6] + Vec3::Z * 0.42 } else { d.p[3] } } else { g.p.extend(1.35) }; let f = (p - c) * vec3(1.0, 1.0, 0.72); let c = if g.jump.is_some() && g.anim.doll.is_none() { c + Vec3::Z * (g.anim.pose.at[rig.id.neck].z - 1.5 * g.look.tall() + 0.45) } else { c }; let f = (p - c) * vec3(1.0, 1.0, 0.72); let r = if g.dive.is_some() || !g.off && self.user(i) { 1.38 } else { 1.0 };
                    // Only what gets into his hands or his chest. Off a leg or a back it is just a bounce.
                    let mine = self.user(i); let his = to == Some(i) && g.off; (f.length() < r && (g.up() || g.dive.is_some()) && crate::review::caught_in(rig, g, from, p, if mine { if g.off { 0.09 } else { 0.13 } } else if his { 0.07 } else { 0.0 })).then_some((f.length() - if mine && !g.off { 0.35 } else { 0.0 }, i)) }).collect(); l.sort_by(|a, b| a.0.total_cmp(&b.0));
                for (_, i) in l { self.seat_of(i); self.guys[i].tried = true; let off = self.guys[i].off; let near = self.near(self.guys[i].p, !off).1; let (h, c) = (self.guys[i].skill.hands, self.guys[i].skill.cover); let dive = self.guys[i].dive.is_some(); let r = self.dice(); let how = self.grab_as.filter(|_| i == self.ctl && !self.auto); let catch = how.is_some();
                    // Feet down past the line: no catch. Playing it safe drags the toes.
                    let slack = if off { 1.1 } else { 0.0 }; let q = self.guys[i].p; if !self.moss && (q.x.abs() > HW + slack || q.y.abs() > GOAL + 10.0 * YD + slack) { self.ev.push(Ev::Drops); self.knock(p, v); return; }
                    if off { if self.steal.is_some() || to != Some(i) && !tip { continue; } let mine = i == self.ctl && !self.auto; let k = 0.70 + 0.32 * h - if near < 1.0 { 0.23 - 0.09 * h } else if near < 1.8 { 0.07 } else { 0.0 } * self.sent.odds().0 + self.sent.odds().1 - if dive { 0.06 } else { 0.0 } + if mine { 0.05 } else { 0.0 } + match how { Some(Grab::High) => if near < 1.8 { 0.17 } else { 0.02 }, Some(Grab::Safe) => 0.16, Some(Grab::Run) => if near < 1.2 { -0.10 } else { 0.05 }, None => 0.0 } - if tip { 0.10 } else { 0.0 }; if self.moss || r < k { let big = dive || near < 0.9 || deep; self.take(rig, i); self.ev.push(Ev::Catch(i, big)); self.caught = true; if (near < 1.15 || self.steady) && !dive && self.guys[i].jump.is_none() { self.wobble(rig, i); } self.after(i, how); self.toe_line(rig, i); self.note_catch(i); if self.guys[i].jump.is_some() { self.mid_air(rig, i); } return; } /* Nobody on him: it pops up off his fingers and he gets another go at it. */ if near > 0.9 && self.juggled.is_none() { self.juggled = Some(i); let (a, b) = (self.dice() - 0.5, self.dice()); let g = &mut self.guys[i]; g.tried = false; let up = 1.7 + 0.7 * b; let f = g.v * 0.96; self.roll = vec3(a * 16.0, 6.0, a * 9.0); self.turn = self.spiral(v); self.ball = Ball::Air { p, v: vec3(f.x + a * 0.7, f.y + 0.25, up), to: Some(i), by, t: 0.0, tip: true, deep: false }; return; }
                        self.ev.push(if near < 1.0 { Ev::Broken(self.near(self.guys[i].p, false).0) } else { Ev::Drops }); self.at_the_ball(i); self.knock(p, v); return; }
                    if self.steal == Some(i) { self.take(rig, i); self.ev.push(Ev::Pick(i)); if self.guys[i].jump.is_some() { self.mid_air(rig, i); } return; } if self.moss { continue; } // It was in his hands: he holds on to it or knocks it down, and nobody else has it out of them.
                    let yours = self.user(i); let tight = self.guys.iter().any(|g| g.off && g.up() && g.p.distance(self.guys[i].p) < 1.0); let mut k = if yours { 0.47 + 0.24 * c + 0.12 * h + if catch { 0.10 } else { 0.0 } } else { 0.05 + 0.20 * (c - 0.5).max(0.0) } * if yours { 1.0 } else { self.sent.odds().2 }; if tight { k -= if yours { 0.14 } else { 0.02 }; } if dive { k -= 0.08; }
                    if r < k { self.take(rig, i); self.ev.push(Ev::Pick(i)); if self.guys[i].me { self.stat[if self.guys[i].who.pos == "LB" { 3 } else { 2 }] += 1; self.worth += 9.0; } if self.guys[i].jump.is_some() { self.mid_air(rig, i); } return; }
                    /* The others only get a finger on it more often than not. */ if !yours && r > 0.17 + 0.44 * (c - 0.5).max(0.0) { continue; }
                    if self.guys[i].me && matches!(self.guys[i].who.pos.as_str(), "CB" | "S") { self.stat[1] += 1; self.worth += 4.0; } self.ev.push(Ev::Broken(i)); let at = self.guys[i].p; for g in self.guys.iter_mut().filter(|g| g.off && g.p.distance(at) < 1.6) { g.tried = true; } self.knock(p, v); return; }
                if let Some((q, w, i)) = self.off_body(rig, from, p, v, t) { if !tip && !self.guys[i].off { self.ev.push(Ev::Broken(i)); } self.guys[i].tried = true; self.turn = self.spiral(v); self.ball = Ball::Air { p: q, v: w, to: None, by, t: t + dt, tip: true, deep: false }; }
            }
            Ball::Loose { mut p, mut v, t } => {
                let from = p; (p, v) = bounce(p, v, &mut self.turn, &mut self.roll, dt); if t > 0.15 && v.length() > 0.5 { if let Some((q, w, _)) = self.off_body(rig, from, p, v, 9.0) { (p, v) = (q.with_z(q.z.max(0.09)), w); } } self.ball = Ball::Loose { p, v, t: t + dt }; if self.phase != Phase::Live || self.roll_kick(rig, p, v, t) { return; }
                if t > 0.25 { let (a, b) = (self.near(p.truncate(), true), self.near(p.truncate(), false)); let (i, d) = if a.1 < b.1 { a } else { b }; if d > 0.95 || p.z > 1.6 { self.scoop = 0.0; } else {
                    // He bends down and gets his hands on it first. The nearest man has a moment to do that before anyone can.
                    self.scoop += dt; let g = &mut self.guys[i]; g.hands = Hands::Reach(p); g.crouch += (0.42 - g.crouch) * (9.0 * dt).min(1.0); g.bend += (1.0 - g.bend) * (9.0 * dt).min(1.0); let to = p.truncate() - g.p; if to.length() > 0.2 { g.yaw = turn_to(g.yaw, yaw_of(to), 9.0 * dt); } if to.length() > 0.45 { g.v = g.v.lerp(to * 3.0, (6.0 * dt).min(1.0)); } }
                    let has = d < 0.95 && p.z < 1.6 && { let g = &self.guys[i]; let l = crate::review::mitts(rig, g); l[..2].iter().any(|(q, r)| q.distance(p) < r + 0.05) || self.scoop > 0.75 && d < 0.6 }; if has { self.scoop = 0.0; self.take(rig, i); let off = self.guys[i].off; self.ev.push(Ev::Got(off)); if self.dice() < 0.6 { let g = &mut self.guys[i]; let (t, f, v) = (g.look.tall(), g.look.heft(), g.v); g.anim.fall(rig, (v * 0.6).extend(0.0), Vec3::ZERO, 0.6, t, f); } } else if p.x.abs() > HW || t > 6.0 { self.whistle(Some(p.y), false); } } }
            Ball::Kicked { mut p, mut v } => { let was = p; v.z -= 9.81 * dt; p += v * dt; self.ball = Ball::Kicked { p, v }; let post = 60.0 * YD; if self.play.kind == Kind::Kick { if was.y < post && p.y >= post { let good = p.x.abs() < 2.82 && p.z > 3.05; self.kicked(good); } else if p.z < 0.1 && v.z < 0.0 { self.kicked(false); } } else { self.fly_kick(rig, p, v); } }
            _ => {}
        }
    }
    /// He has it, up in the air, and whoever went up with him has hold of him. From here on it is all weight: they come down together.
    fn mid_air(&mut self, rig: &Rig, h: usize) {
        let p = self.guys[h].p; let mut l: Vec<(f32, usize)> = self.guys.iter().enumerate().filter(|(_, g)| g.off != self.guys[h].off && g.up()).map(|(i, g)| (g.p.distance(p), i)).filter(|x| x.0 < 1.35).collect(); l.sort_by(|a, b| a.0.total_cmp(&b.0)); l.truncate(2); if l.is_empty() { return; }
        // A man lower down who runs into his legs turns him over in the air.
        let z = |i: usize| self.guys[i].anim.doll.as_ref().map_or(self.guys[i].anim.pose.at[0].z, |d| d.p[0].z); let k = l[0].1; if self.flip || z(k) < z(h) - 0.20 && l[0].0 < 0.95 { self.turn_over(h, k, 3.3); if !self.flip && self.dice() < 0.6 { self.gets_away(h); } return; }
        // The leg on the far side from the nearest man is the one that flies out.
        let c = &self.guys[h]; let kick = if (self.guys[l[0].1].p - c.p).dot(way_of(c.yaw).perp()) > 0.0 { 1 } else { 0 };
        if !self.snag && !self.moss && self.drill.is_none() && self.steal.is_none() { let k = l[0].1; /* Over backwards with the ball in his arms, onto his back and round: if nobody gets a hand on him down there he is up again and gone. */ if self.dice() < 0.55 { let r = 2.3 + 1.5 * self.dice(); self.turn_over(h, k, r); if self.dice() < 0.75 { self.gets_away(h); } return; } }
        // Sometimes he is strong enough to shake them off and land running.
        let c = &self.guys[h]; let odds = (c.skill.power * 0.5 + c.skill.hands * 0.5 - 0.55) * 0.9; if !self.snag && self.dice() < odds { self.keeps = Some(h); } let stays = self.keeps == Some(h); let odds = self.balance(h); if !stays && !self.snag && !self.flip && self.dice() < odds { self.saves = Some(h); self.keeps = Some(h); } let stays = stays || self.saves == Some(h);
        // Often enough there is nothing left to come down on: the man beside him takes his balance while he hangs up there, and gravity does the rest.
        if !stays && !self.snag && !self.flip && !self.moss && self.drill.is_none() && self.steal.is_none() && self.dice() < 0.62 { let k = l[0].1; let n = (self.guys[h].p - self.guys[k].p).normalize_or(Vec2::X); let (a, b) = (self.guys[h].mass(), self.guys[k].mass()); let into = ((self.guys[k].v - self.guys[h].v).dot(n)).max(0.0) + 1.1; let low = self.dice() < 0.5; /* Arms round him take the speed out of both, a shoulder doesn't. */ let into = if low { into * 0.45 } else { into }; if let Some(d) = &mut self.guys[h].anim.doll { if low { let v = d.v[0]; d.body.nudge((v.truncate() * 0.86).extend(v.z), 1.0); } d.body.clip((n * into * b / (a + b)).extend(0.0), low, 0.15); d.body.tuck = true; } let g = &mut self.guys[h]; g.jump = None; g.trick = None; g.foe = None; self.down_by = Some(k); if let Some(d) = &mut self.guys[k].anim.doll { /* The blow costs him some of his own speed too. */ let v = d.v[0]; d.body.nudge((v.truncate() * 0.86).extend(v.z), 1.0); d.body.clip((-n * into * a / (a + b)).extend(0.0), !low, 0.5); /* Going in low he throws both arms round his thighs, and they go over together. */ if low { d.grip = Some(4.0); d.body.fight = 0.65; d.body.trip = None; } } self.guys[k].jump = None; if low { self.grab.push((k, h, Tackle::Ankle)); } return; }
        for i in l.iter().map(|x| x.1).chain((!stays).then_some(h)) { let g = &mut self.guys[i]; if !g.anim.loose() { continue; } let kick = g.anim.trails().unwrap_or(kick); g.trick = None; g.foe = None; if let Some(d) = &mut g.anim.doll { let o = d.body.odd; let mine = self.drill.is_none() && !self.snag; d.body.fight = 1.0; d.body.trip = Some((if mine && i != h && o[0] > 0.6 { 1 - kick } else { kick }, None)); if i == h { d.body.tuck = true; } else { d.body.late = if mine { 0.45 * o[1] } else { 0.22 }; } } }
        if !stays { self.down_by = Some(l[0].1); }
    }
    /// His legs go from under him in the air and he turns over with the ball; the other man glances off to his own side, that leg flying out.
    fn turn_over(&mut self, h: usize, k: usize, rate: f32) {
        let g = &mut self.guys[h]; let Some(d) = &mut g.anim.doll else { return }; d.body.flip(rate); g.jump = None; g.trick = None; g.foe = None; let (v, at) = (g.v, g.p); let o = &mut self.guys[k];
        let off = (o.p - at).normalize_or(Vec2::X); let side = if off.dot(way_of(o.yaw).perp()) > 0.0 { 0 } else { 1 }; o.jump = None; if let Some(d) = &mut o.anim.doll { let to = (o.v * 0.85 + v * 0.05 + off * 0.8).extend(d.v[0].z); d.body.nudge(to, 0.6); d.body.fight = 1.0; d.body.trip = Some((side, None)); }
        self.down_by = Some(k);
    }
    fn gets_away(&mut self, h: usize) { self.down_by = None; self.rolls = Some(h); /* The others were set to meet him where he would have come down, and overrun it. */ let at = self.guys[h].p; for g in self.guys[11..].iter_mut().filter(|g| g.up() && g.p.distance(at) < 6.0) { g.beat = g.beat.max(1.8); g.wait = g.wait.max(0.95); } }
    /// On the grass with the ball, and nobody of the others has laid a hand on him since he left his feet: still going.
    fn free(&self, h: usize) -> bool { if self.down_by.is_some() || crate::teams::college() { return false; } let g = &self.guys[h]; let Some(d) = &g.anim.doll else { return false }; if self.drill.is_some() { return false; } g.off && (self.rolls == Some(h) || /* Down on his own with nobody on him: he gets up and goes. */ self.caught && d.body.save.is_some()) && d.t < 4.5 && !self.guys.iter().any(|o| o.off != g.off && !o.anim.loose() && o.p.distance(d.p[0].truncate()) < if d.body.save.is_some() { 0.42 } else { 0.70 }) }
    /// How likely he is to catch himself: strong, quick men, and one whose thumb is pushing to keep him up.
    fn balance(&self, i: usize) -> f32 { let s = &self.guys[i].skill; (0.42 + 0.35 * s.elude.max(s.power) + if self.user(i) { if self.stick_of(i).length() > 0.4 { 0.20 } else { -0.05 } } else { 0.0 }).clamp(0.2, 0.85) }
    /// He has it with a man right on him: the bump throws him off his feet, and he goes down unless he gets a hand and a foot under himself.
    fn wobble(&mut self, rig: &Rig, i: usize) {
        if self.moss || self.steal.is_some() || self.guys[i].anim.loose() { return; } let (k, _) = self.near(self.guys[i].p, !self.guys[i].off); let odds = self.balance(i); let x = self.dice(); if x > 0.48 && !self.steady { return; } let ok = self.dice() < odds || self.steady; let push = (self.guys[i].p - self.guys[k].p).normalize_or_zero(); let g = &mut self.guys[i]; let (t, f, v) = (g.look.tall(), g.look.heft(), g.v);
        g.trick = None; g.anim.fall(rig, (v * 0.92).extend(0.0), (push * 1.5).extend(0.0), 1.1, t, f); if let Some(d) = &mut g.anim.doll { d.body.tuck = true; d.body.save = Some(0.0); d.body.fight = if ok { 1.0 } else { 0.35 }; d.body.weak = !ok; } if !ok { self.down_by = Some(k); }
    }
    fn knock(&mut self, p: Vec3, v: Vec3) { let (a, b) = (self.dice() - 0.5, self.dice()); self.turn = self.spiral(v); self.roll = vec3(a * 26.0 + 9.0, (b - 0.5) * 24.0, a * 14.0); self.ball = Ball::Air { p, v: vec3(v.x * 0.24 + a * 3.4, v.y * 0.24 + (b - 0.5) * 1.6, 1.2 + b * 2.0), to: None, by: 5, t: 0.2, tip: true, deep: false }; }
    /// Diving for it: both arms all the way out, up over his head at the ball, and onto it at the end.
    fn stretch(&self, rig: &Rig, i: usize, p: Vec3, v: Vec3, left: f32) -> Hands {
        let g = &self.guys[i]; let id = &rig.id; let at = &g.anim.pose.at; let s = (at[id.up[0]] + at[id.up[1]]) * 0.5; let f = if g.dive.is_some() && !g.back || self.lays > 0 || self.steal.is_some() { g.v.normalize_or(way_of(g.yaw)) } else { /* The way his chest really points: arms never go round behind it. */ let c = (g.anim.pose.rot[id.spine[2]] * -Vec3::Y).truncate(); if c.length() > 0.35 { c.normalize() } else { way_of(g.yaw) } }.extend(0.0); let long = 0.62 * g.look.tall(); let go = g.anim.doll.as_ref().map_or(g.v.extend(0.0), |d| d.v[3]);
        // The first place along its way that he can get to with his arms straight.
        let (mut q, mut w, mut best) = (p, v, (9.0f32, Vec3::Z)); for k in 0..60 { let d = q - s - go * (k as f32 / 60.0); let far = d.length(); if far < best.0 { best = (far, d); } if far <= long && d.dot(f) > 0.12 || k as f32 / 60.0 > left + 0.25 || q.z < 0.15 { break; } (q, w) = sail(q, w, 1.0 / 60.0); }
        let d = best.1; let d = if best.0 > long { d.normalize_or(f) + Vec3::Z * 0.15 } else { d }; let d = d.normalize_or(f);
        // Aimed at the ball itself while it comes, never back past his own shoulders, then at the place he gets it.
        let b = (p - s).normalize_or(d); let b = (b + f * (0.10 - b.dot(f)).max(0.0)).normalize_or(d); /* Laid out he has no time to bring them across: straight to where he gets it. */ let k = ramp((p - s).length() - long, 0.10, 0.9) * 0.85; let k = if g.dive.is_some() || self.lays > 0 { 0.0 } else { k }; Hands::Reach(s + d.lerp(b, k).normalize_or(f) * best.0.clamp(0.30, long).max(long * k))
    }
    /// Every man with something to do with the ball gets his hands and fingers round it, not through it.
    fn grips(&mut self, rig: &Rig, dt: f32) {
        let ball = self.lies(rig); let hold = self.holder(); self.kept = hold.map(|h| (h, ball)); let coming = match self.ball { Ball::Air { to, .. } => self.steal.or(to), _ => None }; let air = matches!(self.ball, Ball::Air { .. } | Ball::Loose { .. }); let got = self.got.map(|x| (x.0, x.1));
        for (i, g) in self.guys.iter_mut().enumerate() { use crate::grip::Grab as G;
            let what = if hold == Some(i) { if g.throw.is_some() { G::Off } else if matches!(g.hands, Hands::Hold) || got.is_some_and(|x| x.0 == i && x.1 < 0.24) { G::Both } else { G::Carry } } else if air && (coming == Some(i) || matches!(g.hands, Hands::Reach(_) | Hands::One(..))) { G::Wait } else { G::Off };
            let tall = g.look.tall(); let near = !g.off && self.phase == Phase::Live && g.p.distance(ball.0.truncate()) < 16.0 && g.anim.doll.as_ref().is_some_and(|d| d.up.is_none() && d.p[0].z > 0.50); /* On his way down or not, a defender keeps his eyes on the ball, in the air or under an arm. */ let see = near || air && g.anim.loose() && (coming == Some(i) || matches!(g.hands, Hands::Reach(_) | Hands::One(..))) || got.is_some_and(|x| x.0 == i && x.1 < 0.22) && g.anim.loose(); let mut p = std::mem::take(&mut g.anim.grip); p.gaze(rig, &mut g.anim.pose, ball.0, see, dt); let fell = g.anim.loose(); p.hold(rig, &mut g.anim.pose, ball, what, tall, fell, dt); let was = g.anim.hand(rig, 1); if rig.whole(&mut g.anim.pose, tall) && what != G::Off { /* The wrist gave way: his fingers find the ball again from there. */ let b = p.close(rig, &mut g.anim.pose, ball, was, what, tall, hold == Some(i)); if hold == Some(i) { self.kept = Some((i, b)); } } g.anim.grip = p; }
    }
    /// The one defender who leaves his feet for a high ball: the nearest to it, and not every time.
    fn leaper(&self, at: Vec2) -> Option<usize> { let k = self.guys.iter().enumerate().filter(|(_, g)| !g.off && g.up() && g.foe.is_none()).min_by(|a, b| a.1.p.distance(at).total_cmp(&b.1.p.distance(at)))?.0; (own(&self.guys[k], self.down + 3) < 0.35 + 0.35 * self.guys[k].skill.cover).then_some(k) }
    /// How he will go for it: whatever suits the throw, and seldom the same twice.
    fn style(&mut self, k: usize) -> Way {
        if k > 10 || self.moss || self.steady || self.steal.is_some() || self.lays > 0 || self.drill.is_some() { return Way::Round; } let r = self.dice(); let Some((_, _, to, time)) = self.plan else { return Way::Round }; let from = self.guys[5].p; let long = to.distance(from); let g = &self.guys[k]; let near = self.near(to, false).1; let away = g.v.dot((to - from).normalize_or(Vec2::Y)) > 4.0; let line = crate::review::inside(to.extend(0.0)) < 1.6; let hang = time > 1.35;
        if self.high > 2.2 { return Way::Up; } let l: [(Way, f32); 7] = [(Way::Round, 0.24), (Way::Over, if away && hang { 0.50 } else { 0.0 }), (Way::Side, 0.28), (Way::Low, if long > 5.0 { 0.16 } else { 0.05 }), (Way::Up, if long > 11.0 && near < 4.4 { 0.24 + 0.12 * ramp(g.look.tall(), 1.0, 1.08) } else { 0.02 }), (Way::One, if g.skill.hands > 0.70 { 0.16 } else { 0.03 }), (Way::Out, if long > 11.0 && !line && g.v.length() > 5.0 { 0.16 } else { 0.0 })];
        let mut x = r * l.iter().map(|w| w.1).sum::<f32>(); for (w, p) in l { if x < p { return w; } x -= p; } Way::Round
    }
    /// Two men meet and one of them is off the ground: he has nothing to push against, so the blow takes him wherever it takes him.
    fn air_hits(&mut self, rig: &Rig) {
        if self.phase != Phase::Live || self.moss || self.steal.is_some() || self.snag || self.flip || self.lays > 0 { return; } let hold = self.holder();
        for i in 0..self.guys.len() {
            let g = &self.guys[i]; let Some(d) = &g.anim.doll else { continue }; if d.body.clipped || !(g.jump.is_some() || g.dive.is_some() && d.body.flying()) || !(g.tried || hold == Some(i) || !matches!(self.ball, Ball::Air { tip: false, .. })) { continue; } let (gv, gp, hip, m) = (g.v, d.p[0], d.p[0].z, g.mass()); if d.p[14].z.min(d.p[15].z) < 0.13 { continue; }
            let mut best: Option<(f32, usize)> = None; for (k, o) in self.guys.iter().enumerate() { if k == i || o.off == g.off || o.hop().is_some() || o.beat > 0.0 && !o.anim.loose() || o.anim.doll.as_ref().is_some_and(|d| d.body.clipped || d.up.is_some()) { continue; } let r = gp.truncate() - o.p; let l = r.length(); if l > 0.86 { continue; } let close = (o.v - gv).dot(r / l.max(0.05)); if close > 1.3 && best.is_none_or(|b| close > b.0) { best = Some((close, k)); } }
            let Some((close, k)) = best else { continue }; let o = &self.guys[k]; let mo = o.mass(); let n = (gp.truncate() - o.p).normalize_or(o.v.normalize_or(Vec2::Y)); let push = n * close * 1.12; let (a, b) = (push * mo / (m + mo), -push * m / (m + mo)); let at = o.anim.doll.as_ref().map_or(0.95 * o.look.tall(), |d| d.p[0].z); let low = at < hip - 0.22; let hard = close > 4.6;
            let has = hold == Some(i); /* His legs are taken while he hangs there with the ball: over he goes. */ if has && !hard && self.dice() < 0.65 { let r = 2.3 + 1.5 * self.dice(); self.turn_over(i, k, r); if self.dice() < 0.6 { self.gets_away(i); } return; }
            { let g = &mut self.guys[i]; g.jump = None; g.trick = None; if let Some(d) = &mut g.anim.doll { d.body.clip(a.extend(if low { 0.25 } else { 0.0 }), low, if hard { 0.05 } else { 0.35 }); d.body.tuck = has; } }
            let mut hug = false; { let o = &mut self.guys[k]; let (t, f, v) = (o.look.tall(), o.look.heft(), o.v); if o.anim.loose() { if o.jump.is_some() || o.dive.is_some() { o.jump = None; if let Some(d) = &mut o.anim.doll { d.body.clip(b.extend(0.0), false, 0.4); } } } else if hard { o.trick = None; o.foe = None; o.anim.fall(rig, (v + b).extend(0.0), Vec3::ZERO, 1.0, t, f); if let Some(d) = &mut o.anim.doll { d.body.fight = 0.45; if low { d.grip = Some(4.0); } } hug = low; } else if low { /* Both arms round his legs, and over they go together. */ o.trick = None; o.foe = None; o.anim.fall(rig, (v + b * 0.7).extend(0.0), Vec3::ZERO, 0.9, t, f); if let Some(d) = &mut o.anim.doll { d.body.fight = 0.6; d.grip = Some(4.0); } hug = true; } else { o.v += b * 0.6; o.reel = o.reel.max(0.5); o.anim.shove(b * 0.5); } }
            if hug { self.grab.push((k, i, Tackle::Wrap)); } if has { self.down_by = Some(k); self.keeps = None; self.saves = None; if hard { self.ev.push(Ev::Hit(k)); if self.dice() < 0.07 { let (p, _) = self.spot(rig); let up = 1.0 + self.dice(); self.ball = Ball::Loose { p, v: ((gv + a) * 0.7).extend(up), t: 0.0 }; self.ev.push(Ev::Fumble); } } return; }
        }
    }
    /// Where his hands go for a ball that lands at `at` in `left` seconds: up in front of him first, both together, then out to meet it.
    fn hands_for(&self, i: usize, at: Vec2, left: f32, p: Vec3, mine: bool) -> Option<Hands> {
        let g = &self.guys[i]; /* He runs with his arms until it is nearly there. */ let lead = if !mine { 0.46 } else { 0.60 }; if left > lead { return None; } let t = g.look.tall(); let v = match self.ball { Ball::Air { v, .. } => v, _ => Vec3::ZERO };
        // Always the place he meets it, never where it is now: that is still behind him, and his arms would go back after it.
        let f = way_of(g.yaw); let r = f.perp(); let _ = at; let sh = 1.45 * t; let see = |q: Vec3, s: f32| { let d = q.truncate() - g.p - g.v * s; vec3(d.dot(f), d.dot(r), q.z) };
        // The best moment on its way past him: nearest to straight out from his chest.
        let over = self.way == Way::Over && !g.back && mine && g.off; let like = vec3(if over { 0.50 } else { 0.46 }, if over { 0.16 } else { 0.0 }, if self.high > 2.2 && g.jump.is_none() { 2.0 * t } else { sh + 0.05 }); let (mut q, mut w) = (p, v); let mut best = (9.0f32, 0.0f32, see(p, 0.0)); for k in 0..=((left.max(0.0) + 0.12) * 60.0) as usize { let s = k as f32 / 60.0; let x = see(q, s); let d = (x - like).length(); if d < best.0 { best = (d, s, x); } (q, w) = sail(q, w, 1.0 / 60.0); if q.z < 0.1 { break; } }
        // As far as his arms go, and never back behind his chest.
        let (_, soon, x) = best; let o = vec3(0.0, 0.0, sh); let d = x - o; let d = d.with_x(d.x.max(0.16)).with_y(d.y.clamp(-0.55, 0.55)).clamp_length_max(0.70 * t); let on = o + d; let spot = |x: f32, y: f32, z: f32| (g.p + f * x + r * y).extend(z);
        // Up in front of his face first, open to the ball, then out to it.
        let come = (p.truncate() - g.p).normalize_or(f).dot(r) * 0.14; let k = ramp(lead - soon, 0.0, 0.20); let up = spot(0.42, on.y * 0.4 + come, lerp(1.42, 1.78, k) * t);
        let to = up.lerp(spot(on.x, on.y, on.z.max(0.40)), ramp(0.34 - soon, 0.0, 0.18));
        // Wide of him, or with someone on his other arm: one hand goes and gets it.
        let (k, near) = self.near(g.p, !g.off); let wide = d.y.abs() > 0.36; let held = near < 1.0 && ((self.clock * 1.7) as usize + i * 3).is_multiple_of(6) && (self.guys[k].p - g.p).dot(r) * d.y <= 0.0; let one = mine && g.off && self.way == Way::One && self.steal.is_none() && !self.steady || g.off && g.jump.is_none() && g.skill.hands > 0.62 && (wide || held) && self.steal.is_none() && !self.steady;
        Some(if one { Hands::One(if d.y > 0.0 { 0 } else { 1 }, to) } else { Hands::Reach(to) })
    }
    /// After the whistle everyone lies where he fell until the last man has stopped moving. Then they get up, top man first, one beside another only when there is room.
    fn settle(&mut self, dt: f32) {
        let Phase::Dead(t) = self.phase else { return }; if self.calm <= 0.0 && t < if self.steal.is_some() { 1.5 } else { 4.5 } && self.guys.iter().any(|g| g.anim.doll.as_ref().is_some_and(|d| d.still < 0.35)) { return; }
        self.calm += dt; let mut l: Vec<(f32, usize)> = self.guys.iter().enumerate().filter_map(|(i, g)| g.anim.doll.as_ref().map(|d| (-d.p[0].z, i))).collect(); l.sort_by(|a, b| a.0.total_cmp(&b.0));
        for (n, (_, i)) in l.into_iter().enumerate() { if self.calm < 0.45 + 0.30 * n as f32 { break; } let p = self.guys[i].p; let busy = self.calm < 3.0 && self.guys.iter().enumerate().any(|(k, g)| k != i && g.anim.rise.is_some() && g.p.distance(p) < 1.1); if !busy { self.guys[i].anim.get_up(); break; } }
    }
    /// What the way he caught it does to the next second.
    fn after(&mut self, i: usize, how: Option<Grab>) {
        let me = self.guys[i].p; /* Laid out for it with nobody on him: he rolls through, gets up and goes. */ if self.guys[i].dive.is_some() && self.near(me, !self.guys[i].off).1 > 1.3 { self.rolls = Some(i); }
        match how {
            Some(Grab::Safe) => { let g = &mut self.guys[i]; g.v *= 0.30; if g.p.x.abs() > HW - 0.05 { g.p.x = g.p.x.clamp(0.05 - HW, HW - 0.05); } g.beat = 0.45; }
            Some(Grab::Run) => { let g = &mut self.guys[i]; let up = g.v.normalize_or(Vec2::Y); g.v = up * g.top() * 1.05; for o in self.guys.iter_mut().filter(|o| !o.off && o.up() && o.p.distance(me) < 5.0) { o.wait = 0.28; } }
            _ => {}
        }
        // Tight to the line he pulls up and drags his feet.
        if self.steal.is_none() && HW - self.guys[i].p.x.abs() < 1.0 && how != Some(Grab::Run) { let g = &mut self.guys[i]; if g.v.x * g.p.x > 0.0 { g.v.x *= 1.15 - 0.95 * g.skill.hands; } g.v.y *= 0.75; }
    }
    pub fn take(&mut self, rig: &Rig, i: usize) { let (p, q) = self.spot(rig); let c = self.guys[i].anim.pose.rot[rig.id.spine[2]]; self.got = Some((i, 0.0, c.inverse() * (p - self.guys[i].anim.pose.at[rig.id.spine[2]]), c.inverse() * q)); self.ball = Ball::Held(i); self.guys[i].foe = None; self.guys[i].trick = None; self.ran = true; if self.guys[i].anim.loose() { self.guys[i].hands = Hands::Carry; } self.seat_of(i); if self.solo.is_none() && (self.guys[i].off == self.on_offense()) { self.ctl = i; } for g in &mut self.guys { g.foe = None; g.beat = g.beat.min(0.4); } }
    fn check(&mut self) {
        if self.phase != Phase::Live { return; } let Some(h) = self.holder() else { return }; let g = &self.guys[h]; let up = if g.off { 1.0 } else { -1.0 }; let p = g.p; let y = p.y * up;
        if self.toes.is_some_and(|q| q.i == h) && inside_only(p) { return; }
        // Over a line from inside the end zone: he was in with it first, so it is a touchdown. Unless he caught it in the air and never came down in there.
        if inside_only(p) && y > GOAL { if self.caught && g.jump.is_some() { let spot = p.extend(0.0); self.rule(crate::review::Toes { i: h, t: 0.0, feet: [false; 2], good: false, when: 0.0, gap: 9.0, spot, marks: [None; 3] }, false); } else { self.score_td(h); } return; }
        if (p.x.abs() > HW || p.y.abs() > GOAL + 10.0 * YD) && self.phase == Phase::Live { self.ev.push(Ev::Out); self.whistle(Some(p.y), false); self.stop = true; return; }
        if y > GOAL && match &g.anim.doll { Some(d) => d.p[0].z < 0.62 || d.t > 1.1 || g.jump.is_none() && d.body.trip.is_some(), None => g.jump.is_none() } { if let Some(q) = self.toes { self.rule(q, true); } else { self.score_td(h); } return; }
        // The ball over the line as he goes down is enough.
        if self.down_by.is_some() && g.anim.loose() && g.jump.is_none() && self.toes.is_none() && self.kept.is_some_and(|k| k.0 == h && k.1.0.y * up > GOAL && k.1.0.x.abs() < HW) { self.score_td(h); return; }
        if let Some(d) = &g.anim.doll { /* A hand on the grass is not down: he may push himself up again. */ if d.up.is_none() && d.body.grounded() || d.p[0].z < 0.12 || d.t > 1.6 && d.body.save.is_none_or(|_| d.body.weak) { if self.free(h) { if d.up.is_none() && d.t > 0.72 && d.p[0].z < 0.40 && d.v[0].length() < 5.2 { self.guys[h].anim.pop_up(); } return; } /* Right where the ball is as his knee or his seat touches. */ let y = self.kept.filter(|k| k.0 == h).map_or(d.p[0].y, |k| k.1.0.y); let y = (y * up).min(GOAL - 0.1) * up; self.whistle(Some(y), false); return; } }
        let gained = (p.y - self.start) * up; if self.ran && g.off && self.t > 1.0 { let near = self.guys.iter().filter(|o| !o.off && o.up() && o.p.y > p.y - 1.0).map(|o| o.p.distance(p)).fold(99.0, f32::min); if near > 7.0 && gained > 7.0 && !self.gone { self.gone = true; self.ev.push(if GOAL - p.y < 45.0 || near > 14.0 { Ev::Gone } else { Ev::Open }); } }
        if !g.off && p.y > GOAL && g.anim.loose() { self.whistle(Some(p.y), false); }
    }
}
/// Hips over the line, but it is his feet that count.
fn inside_only(p: Vec2) -> bool { p.x.abs() > HW || p.y.abs() > GOAL + 10.0 * YD }
/// Where a flying ball will be this much later: a diving man stretches for that, not for where it is.
fn meet(p: Vec3, v: Vec3, left: f32) -> Vec3 { let q = sail(p, v, left.max(0.0)).0; q.with_z(q.z.max(0.12)) }

#[cfg(test)] mod holds { use super::*; use crate::book::*;
    /// Holding the button and pulling it does what it says, most of the time, and nobody ends up in the air for good.
    #[test] fn pulled_tackles() {
        let rig = Rig::load(); for (to, early) in [(Tackle::Lift, true), (Tackle::Suplex, true), (Tackle::Toss, true), (Tackle::Lift, false), (Tackle::Suplex, false)] { let (mut did, mut n, mut top, mut fell) = (0, 0, 0.0f32, 0); for s in 0..14u64 {
            let mut g = Game::new([10, 11], 0, 600.0, 5 + s * 71, &rig); g.must = None; g.has = 1; g.at = 40.0; g.play = coded(8); g.line_up(&rig); g.snap(); for k in 0..22 { if k != 10 && k != 16 { g.guys[k].p = vec2(if k < 11 { -24.0 } else { 24.0 }, -30.0 - k as f32); } } g.ball = Ball::Held(10); g.ran = true; g.handed = true; g.ctl = 16; g.guys[10].p = vec2(0.0, 0.0); g.guys[10].v = vec2(0.0, 5.0); g.guys[16].p = vec2(0.2, 5.0); g.guys[16].v = vec2(0.0, -4.0); g.guys[16].yaw = yaw_of(vec2(0.0, -1.0)); g.guys[10].skill.elude = 0.5;
            let mut k = 0; let (mut held, mut hi, mut lo) = (false, 0.0f32, 9.0f32); while k < 330 && matches!(g.phase, Phase::Live | Phase::Dead(_)) { let me = g.guys[16].p; g.stick = (g.guys[10].p - me).normalize_or_zero(); let on = !g.grab.is_empty(); g.clutch = Some(if early || on { Some(to) } else { None }); g.tick(&rig, 1.0 / 60.0); if g.grab.iter().any(|x| x.0 == 16 && x.2 == to) { held = true; } if held { if let Some(d) = &g.guys[10].anim.doll { hi = hi.max(d.p[0].z); lo = lo.min(d.p[0].z); } } k += 1; }
            n += 1; if held { did += 1; top += hi; fell += (lo < 0.45) as i32; } }
            println!("pull {to:?} {early}: {did} of {n}, hips {:.2} m high, {fell} ended down", top / did.max(1) as f32); assert!(did >= 4 && fell >= did - 1, "{to:?}"); }
    }
}

#[cfg(test)] mod balance { use super::*; use crate::book::*;
    /// A tight catch throws him off his feet: often he gets a hand down, catches himself and runs on, and otherwise he goes down.
    #[test] fn catches_himself() {
        let rig = std::sync::Arc::new(Rig::load()); let l: Vec<_> = (0..4u64).map(|c| { let rig = rig.clone(); std::thread::spawn(move || { let (mut n, mut up, mut hand, mut ran, mut by) = (0, 0, 0, 0.0f32, 0); for s in 0..24u64 { let steady = c < 2; let mut g = Game::new([10, 11], 1, 600.0, 3 + (c * 100 + s) * 71, &rig); g.must = None; g.has = 1; g.at = 30.0; g.play = coded([0, 1, 2][s as usize % 3]); g.cover = Cover::Man; g.auto = true; g.steady = true; g.line_up(&rig); g.snap(); let mut k = 0; let (mut at, mut low, mut free) = (None, 9.0f32, false);
            while g.phase == Phase::Live && k < 700 { if !steady && g.caught && at.is_none() { g.steady = false; } g.tick(&rig, 1.0 / 60.0); k += 1; if let Some(d) = &g.guys[6].anim.doll { if d.body.save.is_some() && !d.body.weak && at.is_none() { at = Some(g.guys[6].p.y); } if std::env::var("SAY").is_ok() && at.is_some() && c == 0 && s < 3 && k % 6 == 0 { println!("bal {s} {:.2} age {:.2} able {:.2} hips {:.2} head {:.2} arm {:.2?} {:.2} v {:.1} feet {:.2} {:.2}", g.t, d.body.age(), d.body.able(), d.p[0].z, d.p[3].z, d.body.palm(), d.p[9].z, d.v[0].truncate().length(), d.p[14].z, d.p[15].z); } if at.is_some() && d.body.save.is_some() { low = low.min(d.body.palm()); } } else if at.is_some() && !free { free = true; ran += g.guys[6].p.y; } }
            if at.is_some() { n += 1; if !free { by += g.down_by.is_some() as i32; println!("lost {c} {s}: {} by {:?} at {:.2}, {:?}", g.say, g.down_by, g.t, g.guys[6].anim.doll.as_ref().map(|d| (d.body.age(), d.p[0].z, d.p[3].z, d.body.weak))); } up += free as i32; hand += (low < 0.08) as i32; if free { ran -= at.unwrap(); } } } (n, up, hand, ran, by) }) }).collect();
        let t = l.into_iter().map(|h| h.join().unwrap()).fold((0, 0, 0, 0.0, 0), |a, b| (a.0 + b.0, a.1 + b.1, a.2 + b.2, a.3 + b.3, a.4 + b.4)); println!("balance: {} stumbled, {} came back up, {} were tackled first, {} hands on the grass, {:.1} m on the way", t.0, t.1, t.4, t.2, t.3 / t.1.max(1) as f32); assert!(t.0 >= 10 && (t.1 + t.4) * 10 >= t.0 * 8 && t.1 * 3 >= t.0 && t.2 * 2 >= t.0);
    }
}
/// A number from 0 to 1 that is this man's on this down.
/// How hard he pushes with his legs, 0 to 1: his power and his weight.
fn strength(g: &Guy) -> f32 { ((g.skill.power - 0.62) * 1.6 + (g.mass() - 1.0) * 0.6 + 0.42).clamp(0.05, 1.0) }
fn own(g: &Guy, down: u32) -> f32 { let h = (g.who.num * 7919 + down * 104729 + g.off as u32 * 31).wrapping_mul(2654435761); (h >> 8) as f32 / 16777216.0 }
#[cfg(test)] mod roll_out { use super::*;
    /// Nobody touches him on the grass after a diving catch: he is up quickly and running on.
    #[test] fn dives_and_goes() {
        let rig = Rig::load(); let (mut n, mut up, mut time) = (0, 0, 0.0f32);
        for s in 0..12u64 { let mut g = Game::new([10, 11], 1, 600.0, 31 + s * 77, &rig); g.must = None; g.has = 1; g.at = 30.0; g.play = crate::book::coded(0); g.auto = true; g.line_up(&rig); g.snap(); let i = 6;
            for j in 0..22 { if j != i { g.guys[j].p = vec2(if j < 11 { -22.0 } else { 22.0 }, -40.0 + j as f32); } } let x = &mut g.guys[i]; x.p = vec2(0.0, 0.0); x.v = vec2(0.0, 7.0 + s as f32 * 0.1); x.yaw = yaw_of(x.v); x.dive = Some(0.0); g.ball = Ball::Held(i); g.caught = true; g.handed = true; g.after(i, None); n += 1; let mut c = 0;
            while g.phase == Phase::Live && c < 260 { g.tick(&rig, 1.0 / 60.0); c += 1; if c > 25 && !g.guys[i].anim.loose() { up += 1; time += c as f32 / 60.0; break; } } if std::env::var("SAY").is_ok() { println!("{s} after {c}: {} {:?}", g.say, g.guys[i].anim.doll.as_ref().map(|d| (d.t, d.p[0].z, d.v[0].length(), d.up.is_some()))); } }
        println!("dives: {up} of {n} up again, {:.2} s", time / up.max(1) as f32); assert!(up * 10 >= n * 8 && time / (up.max(1) as f32) < 2.6); }
}
