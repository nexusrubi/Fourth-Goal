//! The game on screen: camera, controls, scorebug, intro and the booth.
use crate::{app::*, body::*, book::*, bug, gfx::*, play::*, teams::all, ui::*};
use egui::{pos2, vec2, Align2, Color32, Key, Pos2, Rect, Sense, Stroke, Ui};
use glam::{vec2 as v2, vec3, Vec2, Vec3};
const W: Color32 = Color32::WHITE;
pub const CAMS: [&str; 4] = ["Behind you", "Close", "Broadcast", "High"];
/// How fast a play runs next to real life.
pub const PACE: [f32; 3] = [0.70, 0.82, 1.0];
/// Where a thumb on the stick sends him: up is away from the camera, but a camera that swings doesn't turn him while the thumb stays put.
pub fn thumb(held: &mut Vec2, aim: &mut Vec2, seen: Vec2, stick: Vec2) -> Vec2 { if stick.length() < 0.15 { *held = Vec2::ZERO; *aim = seen; } else if *held == Vec2::ZERO || held.dot(stick.normalize()) < 0.90 { *held = stick.normalize(); *aim = seen; } v2(aim.y, -aim.x) * stick.x + *aim * stick.y }
/// How long the touchdown banner stays up, in seconds.
const BANNER: f32 = 3.6;
pub struct Match { /** Trying out one play: its code. */ pub trial: Option<usize>, /** Which page of the board of plays. */ pub page: usize, /** How far the camera has come round to follow a ball the other side took: 0 to 1. */ round: f32, /** The stick as it was when up was last set to away from the camera. */ held: Vec2, /** The last play, kept to be seen again. */ pub tape: crate::replay::Tape, pub watch: Option<crate::replay::Watch>, pub g: Game, pub t: f32, style: usize, pub eye: Vec3, at: Vec3, /** He has picked a play for this down. */ pub called: bool, /** Which page of plays. */ pub menu: usize, /** The board is shown for a picture of it. */ pub board: bool, /** Always asks for the ball, for a picture of the catch. */ pub want: bool, /** How far round to the front of him the camera has come to show him the ball, and how fast it is going. */ turn: (f32, f32), /** Which way up on the stick is. */ aim: Vec2, /** Seconds since the ball stopped coming to him. */ after: f32, pub paused: bool, /** Filmed from low beside the ball. */ pub close: bool, career: bool, who: Who, note: (String, f32), crowd: f32, /** Fingers on the glass: which, where they came down, where they are, and whether that one is the stick. */ fingers: Vec<(u64, Pos2, Pos2, bool)>, /** Played by touch, so taps are read finger by finger. */ pub glass: bool, /** The right stick last frame. */ flick: Vec2, /** How long the touchdown banner has been up. */ pub banner: f32 }
/// Each television slot has its own score graphic, picked by when the game is on.
pub fn slot(week: u32) -> (usize, &'static str) { if week > 17 { return (1, "netp"); } [(0, "net0"), (4, "net4"), (5, "net5"), (3, "net3"), (6, "net6")].map(|x| x)[(week as usize) % 5] }
impl App {
    pub fn start_game(&mut self, teams: [usize; 2], mine: usize, week: u32, career: bool, seed: u64) { self.start_match(teams, mine, week, if career { Who::Career } else { Who::Me }, seed) }
    pub fn start_match(&mut self, teams: [usize; 2], mine: usize, week: u32, who: Who, seed: u64) {
        let career = who == Who::Career;
        let mut g = Game::new(teams, mine, 180.0, seed, &self.rig);
        if career { if let Some(c) = &self.save.career { let p = crate::roster::Player { team: c.team, pos: crate::career::POS[c.build.pos].0.into(), depth: 1, num: c.look.num, first: c.look.first.clone(), last: c.look.last.clone(), inches: c.look.height, pounds: c.look.weight, years: c.age - 21, pick: c.pick, tone: c.look.tone.clone(), ovr: c.build.overall(&c.look), rates: (0..30).map(|i| c.build.rate(&c.look, i) as u8).chain([40; 4]).collect(), own: None }; g.solo = Some(p); g.solo_look = c.look.clone(); } }
        // One man all game: out there you play him, and what he sits out goes by at once.
        else if self.shot.is_none() && who == Who::Me { let l = &self.me; let pos = crate::career::POS[self.save.post.unwrap_or(2).min(7)].0; g.solo = Some(crate::roster::Player { team: teams[mine], pos: pos.into(), depth: 1, num: l.num, first: l.first.clone(), last: if l.last.is_empty() { "Rookie".into() } else { l.last.clone() }, inches: l.height, pounds: l.weight, years: 4, pick: 8, tone: l.tone.clone(), ovr: 0, rates: vec![], own: None }); g.solo_look = l.clone(); }
        g.half = if who == Who::Team { self.save.half } else { 0 }; g.spot = self.save.spot.unwrap_or(15); if self.shot.is_none() { g.open(); g.pick_plays(None); g.line_up(&self.rig); }
        if self.shot.is_none() && matches!(who, Who::Career | Who::Franchise) { g.wear(crate::teams::for_week(teams, week)); }
        let missed = g.to_me(&self.rig);
        let style = slot(week).0;
        if self.shot.is_none() { self.cover(12, 1.3); } self.sound.hush(); self.sound.crowd(0.30); self.sound.play("cheer", 0.5, 0.0);
        self.game = Some(Box::new(Match { trial: None, page: 0, g, t: 0.0, style, eye: Vec3::ZERO, at: Vec3::ZERO, called: false, menu: 0, board: false, want: false, round: 0.0, held: Vec2::ZERO, turn: (0.0, 0.0), aim: Vec2::Y, after: 9.0, paused: false, close: false, career, who, note: missed_line(&missed, 6.0), crowd: 0.3, fingers: vec![], glass: false, flick: Vec2::ZERO, banner: 0.0, tape: Default::default(), watch: None }));
        self.screen = Screen::Game;
    }
    /// The sound of what just happened, and the announcer's call.
    fn call(&mut self, m: &mut Match) {
        for e in std::mem::take(&mut m.g.ev) {
            let luck = m.g.dice(); let home = |i: usize| (if m.g.guys[i].off { m.g.had } else { 1 - m.g.had }) == 1; match e { Ev::Pick(i) => m.crowd = if home(i) { 1.0 } else { 0.35 }, Ev::Catch(i, big) if home(i) => m.crowd = m.crowd.max(if big { 0.75 } else { 0.5 }), Ev::Sack(i) | Ev::Hit(i) if home(i) => m.crowd = m.crowd.max(0.7), Ev::Fumble | Ev::Gone => m.crowd = m.crowd.max(0.75), _ => {} }
            let side = |i: usize| (m.g.guys[i].p.x / 20.0).clamp(-1.0, 1.0); let s = &mut self.sound; let say = |s: &mut crate::sound::Sound, k: &str, now: bool| s.say(&[k.to_string()], now);
            match e {
                Ev::Snap => s.any("clash", 2, 0.35, 0.0), Ev::Throw(_) => s.play("throw", 0.5, 0.0),
                Ev::Catch(i, big) => { s.any("catch", 2, 0.9, side(i)); if big { s.play("roar", 0.6, 0.0); } }
                Ev::Broken(i) => s.any("clash", 2, 0.6, side(i)),
                Ev::Stiff => s.any("hit", 5, 0.4, 0.0), Ev::Truck => s.any("clash", 2, 0.9, 0.0),
                Ev::Slam(i) => { m.crowd = m.crowd.max(0.6); s.any("hit", 5, 1.0, side(i)); s.play("fall", 1.0, side(i)); }
                Ev::Hit(i) => { s.any("clash", 2, 1.0, side(i)); s.any("hit", 5, 1.0, side(i)); s.play("fall", 0.8, side(i)); say(s, "wow", false); }
                Ev::Tackle(i) => { s.any("hit", 5, 0.8, side(i)); s.play("fall", 0.5, side(i)); let low = matches!(m.g.grab.last(), Some((_, _, Tackle::Ankle))); if low { say(s, "shoe", false); } else if luck < 0.5 { say(s, "tkl", false); } }
                Ev::Sack(i) => { s.any("clash", 2, 0.8, side(i)); s.play("roar", 0.5, 0.0); say(s, "sack", true); }
                Ev::Fumble => { s.play("roar", 0.7, 0.0); say(s, "fum", true); } Ev::Pick(i) => { if home(i) { s.play("roar", 1.0, 0.0); s.play("goal", 0.9, 0.3); s.play("cheer", 0.8, -0.4); } say(s, "wow", true); }
                Ev::Step(d) => { let k = (1.0 - d / 14.0).max(0.0); if k > 0.0 { s.cut("step", 0.22 * k, 0.0, luck * 5.0, 0.16); } }
                Ev::Gone => { s.play("roar", 0.6, 0.0); say(s, "big", true); }
                Ev::Touchdown => { s.play("goal", 0.8, 0.0); s.play("drum", 0.35, 0.0); say(s, "td", true); m.crowd = 1.0; }
                Ev::Gain(y, _) => if y >= 15 { say(s, "big", false); s.play("cheer", 0.5, 0.0); },
                Ev::Over => s.play("boo", 0.4, 0.0), Ev::Punt => s.play("kick", 0.9, 0.0), Ev::Kick => s.play("kick", 1.0, 0.0),
                Ev::Good(g) => if g { s.play("cheer", 0.8, 0.0); }, Ev::Whistle => s.play("whistle", 0.5, 0.0), Ev::Final => { s.play("goal", 1.0, 0.0); s.play("roar", 0.9, 0.4); s.play("drum", 0.4, 0.0); },
                _ => {}
            }
        }
    }
    /// The touchdown banner: his team's colors sweep across, then the word, his name and the score.
    fn scored(&mut self, p: &egui::Painter, r: Rect, u: f32, t: f32, team: usize, who: &str, pts: [u32; 2], sides: [usize; 2]) {
        let tm = &all()[team]; let main = rgb(tm.main()); let g = self.glass(r); let ease = |x: f32| 1.0 - (1.0 - x.clamp(0.0, 1.0)).powi(4); let out = ease((t - BANNER + 0.45) / 0.45); let mid = r.top() + r.height() * 0.30; let h = 150.0 * u; let lean = 46.0 * u;
        let bar = |y0: f32, y1: f32, k: f32, c: Color32| { let w = g.width() + lean * 4.0; let x0 = g.left() - lean * 2.0 + w * out; let x1 = g.left() - lean * 2.0 + w * k; if x1 <= x0 { return; } let s = |y: f32| (mid - y) / h * lean; p.add(egui::Shape::convex_polygon(vec![pos2(x0 + s(y0), y0), pos2(x1 + s(y0), y0), pos2(x1 + s(y1), y1), pos2(x0 + s(y1), y1)], c, Stroke::NONE)); };
        bar(mid - h * 0.5 - 14.0 * u, mid + h * 0.5 + 14.0 * u, ease(t / 0.40), W); bar(mid - h * 0.5 - 6.0 * u, mid + h * 0.5 + 6.0 * u, ease((t - 0.07) / 0.42), NAVY); bar(mid - h * 0.5, mid + h * 0.5, ease((t - 0.14) / 0.45), main);
        let a = ease((t - 0.40) / 0.30) * (1.0 - out); if a <= 0.0 { return; } let lum = main.r() as f32 * 0.3 + main.g() as f32 * 0.59 + main.b() as f32 * 0.11; let ink = if lum > 165.0 { NAVY } else { W };
        if let Some(l) = self.logo(p.ctx(), team) { let z = h * (1.9 - 0.62 * ease((t - 0.35) / 0.35)); for x in [-1.0, 1.0] { p.image(l.id(), Rect::from_center_size(pos2(r.center().x + x * 470.0 * u, mid), vec2(z, z)), Rect::from_min_max(Pos2::ZERO, pos2(1.0, 1.0)), fade(W, a)); } }
        // The word lands letter by letter.
        let f = black(118.0 * u); let word = "TOUCHDOWN"; let wide = |s: &str| p.layout_no_wrap(s.to_string(), f.clone(), ink).size().x; let x0 = r.center().x - wide(word) * 0.5; for (i, c) in word.chars().enumerate() { let k = ease((t - 0.40 - i as f32 * 0.035) / 0.22); if k <= 0.0 { continue; } text(p, pos2(x0 + wide(&word[..i]), mid - 22.0 * u - (1.0 - k) * 60.0 * u), Align2::LEFT_CENTER, c, f.clone(), fade(ink, k * (1.0 - out))); }
        let b = ease((t - 0.85) / 0.3) * (1.0 - out); text(p, pos2(r.center().x, mid + 47.0 * u), Align2::CENTER_CENTER, format!("{}   |   {} {}  -  {} {}", who.to_uppercase(), all()[sides[0]].ab, pts[0], pts[1], all()[sides[1]].ab), black(34.0 * u), fade(ink, b));
    }
    /// Paper in the winners' colors over everything, and who won.
    fn confetti(&mut self, p: &egui::Painter, r: Rect, m: &Match, u: f32) {
        let won = if m.g.pts[0] > m.g.pts[1] { 0 } else { 1 }; let tm = &all()[m.g.teams[won]]; let t = m.g.t; let cols = [rgb(tm.main()), RED, W, GOLD]; let r2 = self.glass(r);
        for i in 0..420u32 { let h = |k: u32| { let mut x = i.wrapping_mul(0x9E37_79B9) ^ k.wrapping_mul(0x85EB_CA6B); x ^= x >> 15; x = x.wrapping_mul(0x2C1B_3C6D); x ^= x >> 12; x = x.wrapping_mul(0x297A_2D39); x ^= x >> 15; (x >> 8) as f32 / 16777216.0 }; let fall = 0.10 + h(1) * 0.12; let y = h(2) * -1.0 + (t - h(3) * 3.0).max(0.0) * fall; if y < -0.02 { continue; } let y = y % 1.05; let x = h(4) + (t * (0.6 + h(5)) + h(6) * 6.0).sin() * 0.02; let c = pos2(r2.left() + x * r2.width(), r2.top() + y * r2.height()); let z = (3.0 + h(7) * 6.0) * u; let a = t * (2.0 + h(8) * 4.0) + h(9) * 6.0; let w = vec2(a.cos(), a.sin()) * z; let b = vec2(-a.sin(), a.cos()) * z * 0.55 * (a * 1.7).sin(); p.add(egui::Shape::convex_polygon(vec![c - w - b, c + w - b, c + w + b, c - w + b], cols[i as usize % 4], Stroke::NONE)); }
        let k = ((t - 1.0) * 1.6).clamp(0.0, 1.0); if k <= 0.0 { return; } let q = Rect::from_center_size(pos2(r.center().x, r.top() + 88.0 * u), vec2(760.0 * k, 120.0) * u); slab(p, q, fade(rgb(tm.main()), 0.94)); if k >= 1.0 { if let Some(l) = self.logo(p.ctx(), m.g.teams[won]) { p.image(l.id(), Rect::from_center_size(q.left_center() + vec2(84.0 * u, 0.0), vec2(112.0, 112.0) * u), Rect::from_min_max(Pos2::ZERO, pos2(1.0, 1.0)), W); } text(p, q.center() + vec2(56.0 * u, -14.0 * u), Align2::CENTER_CENTER, format!("{} WIN", tm.name.to_uppercase()), black(66.0 * u), W); text(p, q.center() + vec2(56.0 * u, 36.0 * u), Align2::CENTER_CENTER, if m.g.steal.is_some() { crate::teams::word("LEGEND BOWL CHAMPIONS", "NATIONAL CHAMPIONS").into() } else { format!("{} - {}", m.g.pts[won], m.g.pts[1 - won]) }, black(28.0 * u), GOLD); }
    }
    pub fn game_screen(&mut self, ui: &mut Ui, r: Rect, dt: f32) {
        let Some(mut m) = self.game.take() else { self.home(); return };
        let u = (r.height() / 720.0).min(r.width() / 1200.0); let filming = self.shot.is_some(); let recording = filming && !self.pad.on() && std::env::var("FG_HUD").is_err();
        if m.watch.is_some() { m.fingers.clear(); let dt = if m.paused { 0.0 } else { dt }; if self.watching(ui, r, &mut m, dt) { m.eye = Vec3::ZERO; } if !m.paused { self.game = Some(m); return; } }
        let intro = m.t < 6.0 && !filming; if !m.paused { m.t += dt; }
        // --- controls ---
        let mut stick = Vec2::ZERO; let mut acts: Vec<Act> = vec![]; let mut go = false;
        let dir = m.g.dir();
        if !recording {
            ui.input(|i| { let k = |a: Key, b: Key| (i.key_down(a) || i.key_down(b)) as i32 as f32; stick = v2(k(Key::D, Key::ArrowRight) - k(Key::A, Key::ArrowLeft), k(Key::W, Key::ArrowUp) - k(Key::S, Key::ArrowDown));
                for (key, a) in [(Key::E, Grab::High), (Key::Q, Grab::Safe), (Key::R, Grab::Run)] { if i.key_pressed(key) { acts.push(Act::Catch(a)); } } if i.key_pressed(Key::G) { acts.push(Act::Call); }
                if i.key_pressed(Key::Space) { if m.g.phase == Phase::Set { go = true; } else { acts.push(Act::Dive); } }
                if i.key_pressed(Key::J) { acts.push(Act::Juke(-1.0)); } if i.key_pressed(Key::L) { acts.push(Act::Juke(1.0)); } if i.key_pressed(Key::K) { acts.push(Act::Spin); } if i.key_pressed(Key::U) { acts.push(Act::Stiff); } if i.key_pressed(Key::I) { acts.push(Act::Truck); } if i.key_pressed(Key::H) { acts.push(Act::Hit); } if i.key_pressed(Key::T) { acts.push(Act::Tackle); } if i.key_pressed(Key::Tab) { acts.push(Act::Switch); }
                for (n, key) in [Key::Num1, Key::Num2, Key::Num3, Key::Num4, Key::Num5].into_iter().enumerate() { if i.key_pressed(key) { acts.push(Act::Throw(6 + n, i.modifiers.shift)); } }
                if i.key_pressed(Key::C) { self.save.cam = (self.save.cam + 1) % 4; self.save.store(); } });
        }
        // The controller. What each button does depends on what he can do right now, so the buttons are read further down.
        let pad = self.pad; let using = pad.live() && !recording || self.shot.is_some() && pad.on();
        if using { use crate::pad::B; if pad.now.left != Vec2::ZERO { stick = pad.now.left; } if pad.hit(B::Start) { m.paused = !m.paused; } if pad.hit(B::Back) || pad.hit(B::RS) { self.save.cam = (self.save.cam + 1) % 4; self.save.store(); }
            if m.t < 6.0 && m.t > 0.4 && pad.hit(B::South) { m.t = 6.0; }
            if m.g.phase == Phase::Set && (m.called || !m.g.on_field()) && (pad.hit(B::RT) || pad.hit(B::South) && m.t > 6.3) { go = true; } if m.g.phase == Phase::Set && m.called && m.g.must.is_none() && !(m.g.no_board() && !m.g.on_offense()) && pad.hit(B::North) { m.called = false; }
            if m.g.phase == Phase::Set && m.called && pad.hit(B::East) { acts.push(Act::Switch); } if m.g.phase == Phase::Live && m.g.holder() == Some(m.g.ctl) { let (n, w) = (pad.now.right, m.flick); if n.length() > 0.7 && w.length() <= 0.7 { acts.push(if n.x.abs() > n.y.abs() { Act::Juke(n.x.signum()) } else if n.y > 0.0 { Act::Truck } else { Act::Spin }); } } else if m.g.phase == Phase::Live && (!m.g.guys[m.g.ctl.min(21)].off || m.g.turned > 0.0) { let (n, w) = (pad.now.right, m.flick); if n.y > 0.7 && w.y <= 0.7 { acts.push(Act::Hit); } } m.flick = pad.now.right; }
        // Every finger counts: one steers while others press buttons.
        let mut taps: Vec<Pos2> = vec![];
        for e in ui.input(|i| i.events.clone()) { if let egui::Event::Touch { id, phase, pos, .. } = e { m.glass = true; match phase {
            egui::TouchPhase::Start => { let steer = !m.paused && pos.x < r.left() + r.width() * 0.42 && pos.y > r.top() + r.height() * 0.28 && !m.fingers.iter().any(|f| f.3); taps.push(pos); m.fingers.retain(|f| f.0 != id.0); m.fingers.push((id.0, pos, pos, steer)); }
            egui::TouchPhase::Move => if let Some(f) = m.fingers.iter_mut().find(|f| f.0 == id.0) { f.2 = pos; }
            _ => m.fingers.retain(|f| f.0 != id.0) } } }
        // --- the camera, behind the man being played ---
        let c = m.g.ctl.min(21); let me = m.g.guys[c].p; let ball = m.g.spot(&self.rig).0;
        let fwd = if m.g.guys[c].off { 1.0 } else { -1.0 };
        let flying = matches!(m.g.ball, Ball::Air { .. } | Ball::Kicked { .. });
        let who = if flying && m.g.solo.is_none() && m.after > 2.5 { v2(ball.x, ball.y) } else { me };
        let cam = if intro { 9 } else { self.save.cam.min(3) };
        let (eye, at, fov) = match cam {
            9 => { let k = m.t / 6.0; if k < 0.55 { let a = k * 2.2 - 0.6; (vec3(a.sin() * 46.0, m.g.los() - a.cos() * 46.0, 19.0 - k * 14.0), vec3(0.0, m.g.los(), 3.0), 38.0) } else { let k = (k - 0.55) / 0.45; let f = way_of(m.g.guys[c].yaw); let s = v2(-f.y, f.x); let p = me + f * (3.4 - k * 0.8) + s * (1.4 - k * 2.6); (p.extend(1.5), me.extend(1.25), 30.0) } }
            0 => (vec3(who.x * 0.85, who.y - fwd * 7.8, 3.5), vec3(who.x * 0.92, who.y + fwd * 4.5, 1.0), 46.0),
            1 => (vec3(who.x, who.y - fwd * 4.6, 2.5), vec3(who.x, who.y + fwd * 3.0, 1.1), 48.0),
            2 => (vec3(-dir * 30.0, who.y, 13.0), vec3(dir * 1.0, who.y, 0.5), 34.0),
            _ => (vec3(who.x * 0.3, who.y - fwd * 17.0, 14.0), vec3(who.x * 0.4, who.y + fwd * 5.0, 0.0), 42.0),
        };
        // The other side took it: the camera swings round to look the way they are going.
        let lost = m.g.turned > 0.0 && m.g.guys[c].off && m.g.holder() != Some(c); m.round = if m.g.phase == Phase::Set { 0.0 } else if lost && m.g.phase == Phase::Live { (m.round + dt / 0.85).min(1.0) } else if m.g.turned == 0.0 { (m.round - dt / 0.85).max(0.0) } else { m.round };
        let (eye, at) = if m.round > 0.0 && cam != 2 && !intro { let k = m.round * m.round * (3.0 - 2.0 * m.round) * std::f32::consts::PI; let t = Vec2::from_angle(k); (((eye.truncate() - me).rotate(t) + me).extend(eye.z), ((at.truncate() - me).rotate(t) + me).extend(at.z)) } else { (eye, at) };
        // A ball on its way to him: the camera comes round to where he and the ball are both in the picture, and goes back once he has it.
        let bound = m.g.guys[c].off && !m.g.moss && m.g.drill.is_none() && m.g.lays == 0 && !intro && cam != 2 && match m.g.ball { Ball::Air { to, tip: false, .. } => to == Some(c), Ball::Held(5) => m.g.thrown && c != 5 && m.g.plan.is_some_and(|q| q.0 == c), _ => false };
        m.after = if bound { 0.0 } else { m.after + dt }; let near = bound || m.after < 0.55 && m.g.phase == Phase::Live; let base = v2(0.0, -fwd);
        { let goal = if near { let out = (me - v2(ball.x, ball.y)).normalize_or(-base); let a = base.angle_to(out); let l = [a + 0.42, a - 0.42].map(|x| (x + std::f32::consts::PI).rem_euclid(std::f32::consts::TAU) - std::f32::consts::PI); let l = if m.turn.0.abs() > 0.2 { l.map(|x| x + ((m.turn.0 - x) / std::f32::consts::TAU).round() * std::f32::consts::TAU) } else { l }; /* The shorter way round, unless someone stands in front of the lens there. */ let cost = |x: f32| { let e = me + base.rotate(Vec2::from_angle(x)) * 5.4; let d = (me - e).normalize_or(base); (x - m.turn.0).abs() * 0.35 + m.g.guys.iter().enumerate().filter(|(i, _)| *i != c).map(|(_, g)| { let q = g.p + g.v * 0.25 - e; let n = q.dot(d); let s = q.perp_dot(d).abs(); if n > -0.5 && n < 5.0 { (1.4 - s).max(0.0) } else { 0.0 } }).sum::<f32>() + if e.x.abs() > 33.0 { 1.0 } else { 0.0 } }; if cost(l[0]) < cost(l[1]) { l[0] } else { l[1] } } else { 0.0 };
            let goal = if near && m.after > 0.0 { m.turn.0 } else { goal }; if m.g.phase == Phase::Set { m.turn = (0.0, 0.0); } let w = 5.4; let a = (goal - m.turn.0) * w * w - m.turn.1 * 2.0 * w; m.turn.1 += a * dt; m.turn.0 += m.turn.1 * dt; }
        let (eye, at, fov) = if m.turn.0.abs() > 0.02 && !intro {
            let k = (m.turn.0.abs() / 1.3).min(1.0); let k = k * k * (3.0 - 2.0 * k); let s = (eye.truncate() - me).rotate(Vec2::from_angle(m.turn.0)); let s = s.normalize_or(base) * (s.length() + (5.4 - s.length()) * k); let e = (me + s).extend(eye.z + (1.75 - eye.z) * k); let e = vec3(e.x.clamp(-33.0, 33.0), e.y.clamp(-66.0, 66.0), e.z);
            let head = me.extend(1.45); let (a, b) = ((head - e).normalize(), (ball - e).normalize_or(Vec3::Y)); let gap = a.angle_between(b).min(1.5); let want = (gap.to_degrees() * 1.25 + 26.0).clamp(46.0, 74.0); let share = 0.5f32.min((want * 0.5 - 9.0).to_radians() / gap.max(0.01)); let mid = a.lerp(b, 0.40f32.max(1.0 - share)).normalize(); let t = e + mid * 6.0;
            (eye.lerp(e, k), at.lerp(t, k), fov + (want - fov) * k) } else { (eye, at, fov) };
        // The set piece: behind the passer, over the ball as it flies, then low beside the catch.
        let (eye, at, fov) = if m.g.moss { let r = m.g.guys[6].p; let z = m.g.guys[6].anim.pose.at[0].z; let q = m.g.guys[5].p; match m.g.ball { Ball::Held(5) => (vec3(q.x + 1.6, q.y - 5.6, 2.7), vec3(q.x * 0.6 + r.x * 0.4, q.y + 9.0, 1.2), 46.0), Ball::Air { p, .. } if p.y < r.y - if m.g.steal.is_some() { 11.5 } else { 17.0 } && !(m.g.steal.is_some() && p.y > m.g.los() + 1.0) => (vec3(p.x + 1.4, p.y - 7.0, p.z + 1.2), vec3(r.x, r.y, 1.5), 40.0), _ if m.g.steal.is_some() => { let q = m.g.guys[17].p; let z = m.g.guys[17].anim.pose.at[0].z; (vec3(q.x - 6.2 * q.x.signum(), q.y - 3.0, 1.2), vec3(q.x, q.y, z.max(0.7) + 0.40), 42.0) } _ => { let y = r.y.min(54.5); (vec3(r.x + 2.6, y + 6.4, 1.15), vec3(r.x, y, z.max(0.8) + 0.45), 44.0) } } } else { (eye, at, fov) };
        let (eye, at, fov) = if m.g.lays > 0 && std::env::var("FG_NEAR").is_ok() { let q = m.g.guys[6].p; { let h = m.g.guys[6].anim.pose.at[self.rig.id.neck].z; { let k = if m.g.lays == 4 { 0.0 } else { 0.55 }; (vec3(q.x - 2.6 - k * 0.8, q.y + 1.9 + k, h + 0.25), vec3(q.x, q.y + 0.65 + k, h), 38.0) } } } else if m.g.lays > 0 { let q = m.g.guys[6].p; (vec3(q.x - 5.4, q.y + 1.6, 1.0), vec3(q.x, q.y + 0.3, 0.75), 38.0) } else if m.g.reel { let q = m.g.guys[6].p; let z = m.g.guys[6].anim.pose.at[0].z; (vec3(q.x - 6.2, q.y + 3.2, 1.35), vec3(q.x - 0.5, q.y + 0.4, 0.45 + z * 0.75), 40.0) } else if m.g.cuts { let q = m.g.guys[10].p; (vec3(q.x * 0.6 - 4.2, q.y + 5.0, 1.15), vec3(q.x * 0.92, q.y, 1.0), 34.0) } else if m.g.drill.is_some_and(|d| d.0.lifts()) { let q = (m.g.guys[10].p + m.g.guys[16].p) * 0.5; (vec3(q.x - 5.6, q.y - 2.4, 1.25), vec3(q.x, q.y, 0.95), 36.0) } else if m.g.snag { let q = (m.g.guys[17].p * 2.0 + m.g.guys[6].p) / 3.0; if m.g.flip { let q = m.g.guys[6].p; (vec3(q.x - 2.4, q.y - 6.2, 2.3), vec3(q.x + 0.25, q.y, 1.0), 36.0) } else { (vec3(q.x - 3.4, q.y - 5.2, 2.3), vec3(q.x, q.y, 1.05), 44.0) } } else if let Some((_, t)) = m.g.drill { let q = if m.g.snag { (m.g.guys[17].p * 2.0 + m.g.guys[6].p) / 3.0 } else if t < 0.9 { me } else { (m.g.guys[10].p + m.g.guys[16].p) * 0.5 }; (vec3(q.x + 4.6, q.y + 2.2, 1.5), vec3(q.x, q.y, 0.75), 42.0) } else if m.close { let z = if m.g.phase == Phase::Set { 1.0 } else { 0.8 }; (vec3(who.x + 5.0, who.y + 2.6, 1.7), vec3(who.x, who.y, z), 46.0) } else { (eye, at, fov) };
        let (eye, at, fov) = if intro || m.g.drill.is_some() || m.g.moss || cam == 2 { (eye, at, fov) } else { Self::kick_view(&m, ball, me).unwrap_or((eye, at, fov)) };
        if m.eye == Vec3::ZERO || intro || m.g.moss && m.eye.distance(eye) > 14.0 { m.eye = eye; m.at = at; } else { let k = 1.0 - (-dt * if m.g.moss { 3.2 } else if m.turn.0.abs() > 0.02 || m.round > 0.0 { 11.0 } else { 6.0 }).exp(); m.eye = m.eye.lerp(eye, k); m.at = m.at.lerp(at, k); }
        // Won: slowly round the man with the ball.
        let (eye, at, fov) = if m.g.phase == Phase::Over && m.g.steal.is_some() { let a = m.g.t * 0.16 - 0.5; let k = v2(a.sin(), -a.cos()) * 6.4; let q = v2(who.x, who.y); ((q + k).extend(1.75), q.extend(1.35), 40.0) } else { (eye, at, fov) }; if m.g.phase == Phase::Over && m.g.steal.is_some() { let k = 1.0 - (-dt * 2.0).exp(); m.eye = m.eye.lerp(eye, k); m.at = m.at.lerp(at, k); }
        m.eye = crate::stadium::lens(m.eye); let (eye, at) = (m.eye, m.at); let shaken = (eye, at);
        // Stick up is away from the camera.
        let look = (m.at - m.eye).truncate().normalize_or(Vec2::Y); if m.turn.0.abs() < 0.05 { m.aim = look; } let look = m.aim; let right = v2(look.y, -look.x);
        // Any man on his side is a tap away: before the snap, and while the play runs.
        let seen_at = |w: Vec3| crate::replay::onto(w, m.eye, m.at, fov, r); let open = !recording && !intro && !m.paused && !m.board && (m.g.phase == Phase::Live || m.g.phase == Phase::Set && m.called); let mut tags: Vec<(usize, Pos2)> = vec![];
        if open { for i in 0..m.g.guys.len() { if m.g.can_be(i) || i == c && m.g.phase == Phase::Set && i > 10 && m.g.solo.is_none() && !m.g.special() { let g = &m.g.guys[i]; if let Some(q) = seen_at(g.p.extend(2.35 * g.look.tall())).filter(|q| r.contains(*q)) { tags.push((i, q)); } } } }
        { let live = m.g.phase == Phase::Live; let hit: Vec<Pos2> = if m.glass { taps.clone() } else { ui.input(|i| i.pointer.primary_pressed().then(|| i.pointer.interact_pos()).flatten()).into_iter().collect() };
            for t in hit { if live && (t.x < r.left() + r.width() * 0.42 && t.y > r.top() + r.height() * 0.55 || t.x > r.right() - 420.0 * u && t.y > r.bottom() - 400.0 * u) || t.y < r.top() + 60.0 * u || !live && t.x > r.right() - 290.0 * u && t.y > r.bottom() - 260.0 * u { continue; }
                let near = tags.iter().filter(|x| x.0 != c).map(|x| { let foot = seen_at(m.g.guys[x.0].p.extend(0.0)).unwrap_or(x.1); let d = foot - x.1; let k = ((t - x.1).dot(d) / d.length_sq().max(1.0)).clamp(0.0, 1.0); (t.distance(x.1 + d * k), x.0) }).min_by(|a, b| a.0.total_cmp(&b.0)); if let Some((d, i)) = near { if d < if live { 44.0 } else { 60.0 } * u { acts.push(Act::Be(i)); } } } }
        // --- touch ---
        let mut buttons: Vec<(Pos2, f32, &str, Act)> = vec![]; let mut steer: Option<(Pos2, Vec2)> = None;
        if !recording && !intro && m.g.phase == Phase::Live {
            if using && !m.fingers.iter().any(|f| f.3) {} else if m.glass { if let Some(f) = m.fingers.iter_mut().find(|f| f.3) { let d = f.2 - f.1; let far = 70.0 * u; if d.length() > far * 1.25 { f.1 = f.2 - d * (far * 1.25 / d.length()); } let d = (f.2 - f.1) / far; stick = v2(d.x, -d.y).clamp_length_max(1.0); steer = Some((f.1, stick)); } else { steer = Some((pos2(r.left() + 150.0 * u, r.bottom() - 150.0 * u), Vec2::ZERO)); } } else {
            let area = Rect::from_min_max(pos2(r.left(), r.top() + r.height() * 0.35), pos2(r.left() + r.width() * 0.42, r.bottom()));
            let drag = ui.interact(area, egui::Id::new("stick"), Sense::drag());
            if drag.drag_started() { if let Some(p) = drag.interact_pointer_pos() { ui.data_mut(|d| d.insert_temp(egui::Id::new("home"), p)); } }
            if drag.dragged() { if let (Some(h), Some(p)) = (ui.data(|d| d.get_temp::<Pos2>(egui::Id::new("home"))), drag.interact_pointer_pos()) { let d = (p - h) / (70.0 * u); stick = v2(d.x, -d.y).clamp_length_max(1.0); steer = Some((h, stick)); } } }
            let has = m.g.holder() == Some(c); let b = |x: f32, y: f32| pos2(r.right() - x * u, r.bottom() - y * u);
            let qb = has && c == 5 && m.g.play.kind == Kind::Pass && m.g.guys[c].p.y < m.g.los() + 0.5;
            if qb { buttons.push((b(90.0, 90.0), 52.0, "AWAY", Act::Away)); }
            else if has { if m.g.can_wave() { buttons.push((b(345.0, 200.0), 48.0, "KNEEL", Act::Fair)); } buttons.extend([(b(100.0, 100.0), 60.0, "DIVE", Act::Dive), (b(230.0, 90.0), 46.0, "JUKE<", Act::Juke(-1.0)), (b(90.0, 230.0), 46.0, "JUKE>", Act::Juke(1.0)), (b(220.0, 205.0), 46.0, "SPIN", Act::Spin), (b(345.0, 80.0), 42.0, "STIFF", Act::Stiff), (b(80.0, 345.0), 42.0, "TRUCK", Act::Truck)]); }
            // Only while the ball is really on its way to him.
            else if m.g.can_catch() && m.g.guys[c].off { buttons.extend([(b(95.0, 95.0), 60.0, "AGGRESSIVE", Act::Catch(Grab::High)), (b(235.0, 95.0), 60.0, "POSSESSION", Act::Catch(Grab::Safe)), (b(95.0, 235.0), 60.0, "RAC", Act::Catch(Grab::Run))]); }
            else if m.g.can_call() { buttons.push((b(100.0, 100.0), 60.0, "CALL FOR IT", Act::Call)); }
            else if m.g.can_wave() { buttons.push((b(100.0, 100.0), 66.0, if m.g.boot.is_some_and(|b| b.held) { "KNEEL" } else { "FAIR CATCH" }, Act::Fair)); }
            else if m.g.special() && !m.g.boot.is_some_and(|b| b.held && m.g.holder().is_some_and(|h| m.g.guys[h].off != m.g.guys[c].off)) {}
            else if m.g.guys[c].off && !m.g.special() && m.g.turned == 0.0 {}
            else if m.g.can_catch() { buttons.push((b(100.0, 100.0), 66.0, "PICK IT", Act::Catch(Grab::High))); }
            else { buttons.extend([(b(100.0, 100.0), 60.0, "HIT", Act::Hit), (b(230.0, 90.0), 48.0, "TACKLE", Act::Tackle), (b(90.0, 230.0), 48.0, "DIVE", Act::Dive)]); if m.g.solo.is_none() || !m.g.guys[c].me { buttons.push((b(220.0, 205.0), 42.0, "SWITCH", Act::Switch)); } }
        }
        // On a controller the round buttons give way to the panel at the side.
        let mut panel: Vec<(crate::pad::B, String, bool)> = vec![];
        if using && !intro { use crate::pad::B; match m.g.phase {
            Phase::Live => { for (_, _, n, a) in std::mem::take(&mut buttons) { let k = crate::hud::key(a); if pad.hit(k) { acts.push(a); } let n = match n { "JUKE<" => "Juke left".to_string(), "JUKE>" => "Juke right".into(), "RAC" => "Catch and run".into(), "AWAY" => "Throw it away".into(), n => { let l = n.to_lowercase(); l[..1].to_uppercase() + &l[1..] } }; panel.push((k, n, matches!(a, Act::Catch(g) if m.g.grab_as == Some(g)))); }
                if m.g.holder() == Some(5) && c == 5 && m.g.play.kind == Kind::Pass { for k in 6..11 { let b = crate::hud::key(Act::Throw(k, false)); if pad.hit(b) { acts.push(Act::Throw(k, pad.held(B::LT))); } panel.push((b, format!("Throw to {}", m.g.guys[k].who.last), false)); } panel.push((B::LT, "Hold for a bullet".into(), false)); } }
            Phase::Set if m.called => { panel.push((B::South, if m.g.my_kick() { "Set aim, then power" } else { "Snap" }.into(), false)); if m.g.must.is_none() && m.g.on_offense() { panel.push((B::North, "Change play".into(), false)); } if m.g.solo.is_none() && !m.g.on_offense() && !m.g.special() { panel.push((B::East, "Switch player".into(), false)); } panel.push((B::Back, "Camera".into(), false)); } _ => {} } }
        // The camera swings under his thumb: he keeps going the way he was until the thumb moves, then up is up again on what he sees.
        let seen = (m.at - m.eye).truncate().normalize_or(Vec2::Y); let _ = (look, right); let world = thumb(&mut m.held, &mut m.aim, seen, stick); m.g.stick = world.clamp_length_max(1.0);
        // --- the play ---
        let calls = m.g.on_field(); let mine = m.g.my_kick() && !recording;
        if mine && !intro && !m.paused && m.g.phase == Phase::Set && m.called { let cap = r.top() + 60.0 * u; let tap = |t: &Pos2| !(t.y < cap && t.x > r.right() - 200.0 * u) && !(m.g.must.is_none() && Rect::from_center_size(pos2(r.right() - 150.0 * u, r.bottom() - 100.0 * u), vec2(250.0, 74.0) * u).contains(*t)); let click = !m.glass && ui.input(|i| i.pointer.primary_pressed().then(|| i.pointer.interact_pos()).flatten()).is_some_and(|t| tap(&t)); if click || taps.iter().any(tap) { go = true; } }
        let hurls = m.g.solo.as_ref().is_none_or(|s| s.pos == "QB") && m.g.on_offense();
        if !intro && !m.paused {
            if m.g.phase != Phase::Set { m.called = false; } else if m.g.no_board() && m.t < 6.5 { m.called = true; }
            if m.g.phase == Phase::Set && (filming && m.g.t > 0.8 || !mine && (m.g.solo.is_some() && (!calls || m.called && !hurls) || m.g.special() && !m.g.on_offense()) && m.g.t > 1.9) { go = true; } if go && calls && !m.called && !filming { go = false; }
            if go { m.g.act(Act::Snap); }
            if m.want && m.g.can_call() && m.g.t > 0.9 { m.g.act(Act::Call); }
            for a in &acts { m.g.act(*a); } if m.g.spot != self.save.spot.unwrap_or(15) { self.save.spot = Some(m.g.spot); self.keep(); }
            // A touch slower than life, so there is time to see it and react.
            let dt = dt * PACE[self.save.speed.unwrap_or(1).min(2)]; if m.g.drill.is_some() { let rig = self.rig.clone(); m.g.tick_drill(&rig, dt * 0.5); m.g.tick_drill(&rig, dt * 0.5); } else { let slow = if m.g.steal.is_some_and(|i| m.g.guys[i].back && !matches!(m.g.phase, Phase::Over) && (m.g.guys[i].dive.is_some() || m.g.guys[i].anim.doll.as_ref().is_some_and(|d| d.t < 0.45))) { 0.35 } else { 1.0 }; m.g.tick(&self.rig, dt.min(1.0 / 30.0) * slow); }
            if let (Phase::Dead(t), None) = (m.g.phase, m.g.review) { let big = m.g.say.starts_with("Touchdown") || m.g.say.contains("goal") || m.g.say.starts_with("Extra"); if t > if big { 5.5 } else { 3.6 } && m.g.calm > 2.6 || t > 9.0 || m.g.steal.is_some() && m.g.calm > 1.5 { m.note = (m.g.say.clone(), 2.5); m.g.advance(); let l = m.g.to_me(&self.rig); if !l.is_empty() { m.note = missed_line(&l, 5.0); } if m.g.phase != Phase::Over { if m.g.solo.is_none() { m.g.pick_plays(None); m.g.line_up(&self.rig); } m.called = m.g.no_board(); m.eye = Vec3::ZERO; } if m.trial.is_some() { let rig = self.rig.clone(); crate::plays::again(&mut m, &rig); } } }
        }
        if !m.paused && !intro { m.tape.roll(&m.g, &self.rig, dt * PACE[self.save.speed.unwrap_or(1).min(2)]); if let (Phase::Dead(t), Some(r)) = (m.g.phase, m.g.review) { if t > 1.5 { if !m.tape.ready() { m.g.judge(); } else { m.watch = Some(m.tape.booth(r)); } } }
            else if matches!(m.g.phase, Phase::Dead(t) if t > if m.g.say.starts_with("Touchdown") { 3.7 } else { 1.7 }) && m.g.drill.is_none() && !self.save.no_replays && !m.g.moss && m.tape.big() { m.watch = Some(m.tape.watch()); } }
        self.call(&mut m);
        { let g = &m.g; let red = g.at > 80.0; let late = g.quarter >= 4 && g.pts[0].abs_diff(g.pts[1]) <= 8; let deep = matches!(g.ball, Ball::Air { deep: true, .. }); let calm = if g.phase == Phase::Over { 0.95 } else { 0.32 + if red { 0.10 } else { 0.0 } + if late { 0.14 } else { 0.0 } + if deep { 0.20 } else { 0.0 } }; m.crowd += (calm - m.crowd) * dt * if calm > m.crowd { 1.6 } else { 0.22 }; } self.sound.crowd(m.crowd);
        // --- draw ---
        let men: Vec<Man> = m.g.guys.iter().enumerate().map(|(i, g)| Man { pose: g.anim.pose.clone(), dress: g.dress.clone(), tall: g.look.tall(), heft: g.look.heft(), lod: if g.p.distance(v2(m.eye.x, m.eye.y)) < 16.0 { 0 } else { 1 }, mark: (i == c && !intro && m.g.drill.is_none()).then_some([1.0, 0.85, 0.1, 0.9]) }).collect();
        let balls = vec![m.g.spot(&self.rig)];
        let mut s = Shot { eye: shaken.0, at: shaken.1, fov, men, balls, home: m.g.teams[1], time: m.t, night: true, cheer: (m.crowd * 1.5).min(1.4), lines: (!intro && !matches!(m.g.play.name, "Kickoff" | "Extra Point")).then(|| (m.g.first(), m.g.los())), flip: dir < 0.0, stage: false, open: m.g.flip, blur: 0.0, scale: 1.0, film: false, fine: 2, score: [m.g.pts[0] as i32, m.g.pts[1] as i32, m.g.teams[0] as i32, m.g.teams[1] as i32, 0, 0], rings: match (m.g.ball, m.g.plan) { _ if m.g.landing().is_some() => { let l = m.g.landing().unwrap(); vec![(l.0.extend(0.0), 1.1, if m.g.boot.is_some_and(|b| b.fair) { [1.0, 0.85, 0.1, 0.9] } else { [0.2, 0.9, 0.45, 0.85] })] } (Ball::Air { tip: false, .. }, Some(q)) if !m.g.moss && m.g.drill.is_none() => vec![(q.2.extend(0.0), 0.9, [0.2, 0.9, 0.45, 0.85])], _ => vec![] } };
        if dir < 0.0 { for man in &mut s.men { turn_round(man); } for b in &mut s.rings { b.0 = vec3(-b.0.x, -b.0.y, b.0.z); } for b in &mut s.balls { b.0 = vec3(-b.0.x, -b.0.y, b.0.z); b.1 = glam::Quat::from_rotation_z(std::f32::consts::PI) * b.1; } if cam != 2 { s.eye = vec3(-s.eye.x, -s.eye.y, s.eye.z); s.at = vec3(-s.at.x, -s.at.y, s.at.z); } if let Some(l) = &mut s.lines { *l = (-l.0, -l.1); } }
        s.flip = false;
        self.scene(ui, r, s);
        let p = ui.painter().clone();
        if self.save.boxes && !intro { self.boxes(&p, r, &m, fov); }
        // --- score ---
        let a = m.g.teams[0]; let h = m.g.teams[1];
        if let (Some(la), Some(lh)) = (self.logo(ui.ctx(), a), self.logo(ui.ctx(), h)) {
            let sc = bug::Score { team: [a, h], pts: m.g.pts, outs: m.g.outs, record: [String::new(), String::new()], quarter: if m.g.phase == Phase::Over { 0 } else { m.g.quarter }, clock: m.g.clock, play: m.g.play_clock.max(0.0), down: match m.g.play.name { "Kickoff" => 9, "Extra Point" => 8, _ => m.g.down.min(4) }, to_go: m.g.gain.ceil().max(1.0) as u32, goal: m.g.at + m.g.gain >= 100.0, ball: m.g.has };
            if !intro && m.g.drill.is_none() { bug::draw(&p, pos2(r.center().x, r.bottom() - 8.0 * u), 620.0 * u, m.style, &sc, [&la, &lh], self.mark.as_ref(), 1.0); }
            else if intro && m.t > 1.0 { let k = ((m.t - 1.0) * 2.0).min(1.0); let y = r.bottom() - 190.0 * u; for (i, l) in [&la, &lh].into_iter().enumerate() { let x = r.center().x + if i == 0 { -250.0 } else { 250.0 } * u * (2.0 - k); p.image(l.id(), Rect::from_center_size(pos2(x, y), vec2(150.0, 150.0) * u), Rect::from_min_max(Pos2::ZERO, pos2(1.0, 1.0)), fade(W, k)); text(&p, pos2(x, y + 100.0 * u), Align2::CENTER_CENTER, all()[[a, h][i]].name.to_uppercase(), black(40.0 * u), fade(W, k)); } text(&p, pos2(r.center().x, y), Align2::CENTER_CENTER, "AT", black(54.0 * u), fade(W, k)); if let Some(mk) = &self.mark { let z = mk.size_vec2(); let w = 210.0 * u; p.image(mk.id(), Rect::from_min_size(pos2(r.center().x - w / 2.0, r.top() + 30.0 * u), vec2(w, w * z.y / z.x)), Rect::from_min_max(Pos2::ZERO, pos2(1.0, 1.0)), fade(W, k)); } }
        }
        if m.g.phase == Phase::Over { m.note.1 = 0.0; self.confetti(&p, r, &m, u); }
        if let Some((how, _)) = m.g.drill { let n = match how { _ if m.g.lays == 4 => "ON THE RUN", _ if m.g.lays & 1 == 1 => "DIVING CATCH", _ if m.g.lays == 2 => "DIVE", _ if m.g.reel => if m.g.down_by.is_some() { "HIT STICK" } else { "CONTESTED CATCH" }, _ if m.g.cuts => "HARD CUTS", _ if m.g.flip => "CATCH AND ROLL", _ if m.g.snag => "CATCH AND STUMBLE", Tackle::Wrap => "WRAP UP", Tackle::HipDrop => "HIP DROP", Tackle::Drag => "DRAG DOWN", Tackle::Ankle => "ANKLE DIVE", Tackle::Stick => "HIT STICK", Tackle::Lift => "LIFT AND DRIVE", Tackle::Suplex => "SUPLEX", Tackle::Toss => "HIP TOSS" }; let q = Rect::from_center_size(pos2(r.center().x, r.bottom() - 60.0 * u), vec2(300.0, 60.0) * u); slab(&p, q, fade(NAVY, 0.9)); text(&p, q.center(), Align2::CENTER_CENTER, n, black(40.0 * u), W); }
        if m.note.1 > 0.0 { m.note.1 -= dt; }
        let say = if matches!(m.g.phase, Phase::Dead(_)) { m.g.say.clone() } else if m.note.1 > 0.0 { m.note.0.clone() } else { String::new() };
        let scored = matches!(m.g.phase, Phase::Dead(_)) && m.g.review.is_none() && m.g.drill.is_none() && say.starts_with("Touchdown");
        if !scored { m.banner = 0.0; } else if !m.paused { m.banner += dt; } let up = scored && m.banner < BANNER; if up { let (t, side) = (m.banner, m.g.next.map_or(m.g.has, |n| n.0)); self.scored(&p, r, u, t, m.g.teams[side], say.trim_start_matches("Touchdown").trim(), m.g.pts, m.g.teams); }
        if !say.is_empty() && !up && m.g.drill.is_none() { let q = Rect::from_center_size(pos2(r.center().x, r.top() + 44.0 * u), vec2((say.len() as f32 * 15.0 + 60.0) * u, 48.0 * u)); slab(&p, q, fade(NAVY, 0.9)); text(&p, q.center(), Align2::CENTER_CENTER, say.to_uppercase(), black(30.0 * u), W); }
        // --- buttons ---
        for (at, rad, name, act) in buttons { let q = Rect::from_center_size(at, vec2(rad, rad) * 2.0 * u); let (hot, _) = press(ui, q, name); let i = ui.interact(q, egui::Id::new((name, "down")), Sense::click_and_drag()); p.circle(at, rad * u, if matches!(act, Act::Catch(k) if m.g.grab_as == Some(k)) { GOLD } else { mix(fade(NAVY, 0.72), RED, hot) }, Stroke::new(2.0 * u, fade(W, 0.6))); text(&p, at, Align2::CENTER_CENTER, name, black((rad * 0.45).max(20.0).min(rad * 3.7 / name.len() as f32) * u), W); if if m.glass { taps.iter().any(|t| t.distance(at) < rad * u * 1.18) } else { i.drag_started() || i.clicked() } { m.g.act(act); } }
        if let Some((h, s)) = steer { p.circle(h, 70.0 * u, fade(NAVY, 0.30), Stroke::new(3.0 * u, fade(W, 0.40))); p.circle_filled(h + vec2(s.x, -s.y) * 70.0 * u, 32.0 * u, fade(W, 0.60)); }
        // Before the snap everyone on defense has his position over his head: tap one to play him.
        if m.g.phase == Phase::Set { for (i, q) in &tags { let on = *i == m.g.ctl; let g = &m.g.guys[*i]; let s = if on { 1.0 } else { 0.82 }; let b = Rect::from_center_size(*q - vec2(0.0, 12.0 * u), vec2(54.0, 28.0) * u * s); p.rect(b, 5.0 * u, if on { GOLD } else { fade(NAVY, 0.80) }, Stroke::new(1.5 * u, fade(W, if on { 1.0 } else { 0.5 })), egui::StrokeKind::Inside); text(&p, b.center(), Align2::CENTER_CENTER, &g.who.pos, black(20.0 * u * s), if on { NAVY } else { W }); }
            if let (false, Some(g)) = (tags.is_empty(), m.g.guys.get(m.g.ctl).filter(|g| !g.off)) { let b = Rect::from_center_size(pos2(r.center().x, r.top() + 98.0 * u), vec2(620.0, 58.0) * u); slab(&p, b, fade(NAVY, 0.88)); text(&p, b.center() - vec2(0.0, 11.0 * u), Align2::CENTER_CENTER, format!("YOU ARE  {}  #{}  {}", m.g.call(m.g.ctl), g.who.num, g.who.last.to_uppercase()), black(27.0 * u), GOLD); text(&p, b.center() + vec2(0.0, 16.0 * u), Align2::CENTER_CENTER, if using { "Press SWITCH for the next man" } else { "Tap any defender to play him instead" }, semi(18.0 * u), W);
                let q = Rect::from_center_size(pos2(r.right() - 150.0 * u, r.bottom() - 262.0 * u), vec2(230.0, 54.0) * u); if !using { let (hot, hit) = press(ui, q, "next man"); slab(&p, q, mix(fade(NAVY, 0.9), RED, hot)); text(&p, q.center(), Align2::CENTER_CENTER, "SWITCH PLAYER", black(26.0 * u), W); if hit { m.g.act(Act::Switch); } } } }
        // Who to throw to: tap the man's tag.
        if !recording && !intro && m.g.phase == Phase::Live && m.g.holder() == Some(5) && m.g.ctl == 5 && m.g.play.kind == Kind::Pass {
            let vp = glam::Mat4::perspective_rh_gl(fov.to_radians(), r.width() / r.height(), 0.25, 500.0) * glam::Mat4::look_at_rh(m.eye, m.at, Vec3::Z);
            for k in 6..11 { let g = m.g.guys[k].p; let q = vp * vec3(g.x, g.y, 2.5).extend(1.0); if q.w <= 0.0 { continue; } let at = pos2((r.center().x + q.x / q.w * r.width() * 0.5).clamp(r.left() + 30.0, r.right() - 30.0), (r.center().y - q.y / q.w * r.height() * 0.5).clamp(r.top() + 30.0, r.bottom() - 200.0 * u)); let open = m.g.openness(k); let col = if open > 3.0 { Color32::from_rgb(30, 190, 90) } else if open > 1.6 { GOLD } else { RED }; let tap = ui.interact(Rect::from_center_size(at, vec2(64.0, 64.0) * u), egui::Id::new(("to", k)), Sense::click()); if using { p.circle_filled(at, 25.0 * u, col); crate::hud::glyph(&p, at, 19.0 * u, crate::hud::key(Act::Throw(k, false)), pad.now.kind, 1.0); } else { p.circle(at, 24.0 * u, col, Stroke::new(2.0 * u, W)); text(&p, at, Align2::CENTER_CENTER, k - 5, black(30.0 * u), W); } if if m.glass { taps.iter().any(|t| t.distance(at) < 44.0 * u) } else { tap.clicked() } { m.g.act(Act::Throw(k, false)); } }
        }
        let vp = glam::Mat4::perspective_rh_gl(fov.to_radians(), r.width() / r.height(), 0.25, 500.0) * glam::Mat4::look_at_rh(m.eye, m.at, Vec3::Z);
        // The ball on its way: a ring round it that closes as it arrives, or an arrow to it when it is out of the picture.
        if let (Ball::Air { p: b, t, tip: false, .. }, Some(q), true) = (m.g.ball, m.g.plan, m.g.phase == Phase::Live && m.g.drill.is_none() && !m.g.moss) { let left = q.3 - t; let k = vp * b.extend(1.0); let at = pos2(r.center().x + k.x / k.w.abs().max(0.1) * r.width() * 0.5, r.center().y - k.y / k.w.abs().max(0.1) * r.height() * 0.5); let inside = k.w > 0.3 && r.shrink(20.0 * u).contains(at);
            if left > -0.05 && (bound || !m.g.guys[c].off) { let col = if left < 0.35 { Color32::from_rgb(60, 220, 110) } else { GOLD };
                if inside { let see = |w: Vec3| { let q = vp * w.extend(1.0); (q.w > 0.3).then(|| pos2(r.center().x + q.x / q.w * r.width() * 0.5, r.center().y - q.y / q.w * r.height() * 0.5)) }; let size = (0.16 / k.w * r.height() * 0.9).max(4.5 * u);
                    // Where it has just been, fading out behind it, and never too small to find.
                    if let Ball::Air { v, .. } = m.g.ball { let n = 14; let back = t.min(0.42); let mut was = at; for j in 1..=n { let s = back * j as f32 / n as f32; let Some(q) = see(b - v * s + vec3(0.0, 0.0, -4.9 * s * s)) else { break }; let f = 1.0 - j as f32 / (n + 1) as f32; p.line_segment([was, q], Stroke::new((size * 1.1 * f).max(1.0), fade(W, 0.55 * f))); was = q; } }
                    if size < 9.0 * u { p.circle(at, size, Color32::from_rgb(170, 84, 40), Stroke::new(1.6 * u, W)); }
                    p.circle_stroke(at, (16.0 + 46.0 * left.clamp(0.0, 1.6)) * u, Stroke::new(3.5 * u, fade(col, 0.9))); }
                else { let d = at - r.center(); let d = if k.w > 0.3 { d } else { vec2(d.x, -d.y.abs()) }.normalized(); let s = ((r.width() * 0.5 - 60.0 * u) / d.x.abs().max(0.001)).min((r.height() * 0.5 - 90.0 * u) / d.y.abs().max(0.001)); let e = r.center() + d * s; let n = vec2(-d.y, d.x); p.add(egui::Shape::convex_polygon(vec![e + d * 26.0 * u, e + n * 18.0 * u, e - n * 18.0 * u], col, Stroke::new(2.0 * u, W))); text(&p, e - d * 26.0 * u, Align2::CENTER_CENTER, "BALL", black(20.0 * u), W); } } }
        if !intro && !m.paused && (m.called || recording || m.g.phase != Phase::Set) { self.meter(&p, r, &m, vp, u); }
        if !intro { Self::trail(&p, r, &m, vp, u); }
        // --- choosing a play ---
        if (!recording || m.board) && !intro && m.g.phase == Phase::Set && calls && !m.paused {
            if !m.called || m.board { if self.picking(ui, r, &mut m, recording) { m.called = true; m.eye = Vec3::ZERO; } }
            else {
                if m.g.on_offense() { self.routes(&p, r, &m, vp); }
                // With a controller the panel on the side says which buttons do this.
                if !using && !(m.g.no_board() && (m.g.must.is_some() || !m.g.on_offense())) {
                let q = Rect::from_center_size(pos2(r.right() - 150.0 * u, r.bottom() - 200.0 * u), vec2(230.0, 54.0) * u).translate(vec2(0.0, if mine { 100.0 * u } else { 0.0 })); let (hot, hit) = press(ui, q, "change"); slab(&p, q, mix(fade(NAVY, 0.9), RED, hot)); text(&p, q.center(), Align2::CENTER_CENTER, "CHANGE PLAY", black(26.0 * u), W); if hit { m.called = false; }
                if !mine && (hurls || m.g.solo.is_none()) { let q = Rect::from_center_size(pos2(r.right() - 150.0 * u, r.bottom() - 118.0 * u), vec2(230.0, 84.0) * u); let (hot, hit) = press(ui, q, "snap"); slab(&p, q, mix(RED, GOLD, hot)); text(&p, q.center(), Align2::CENTER_CENTER, "SNAP", black(50.0 * u), W); if hit { Self::snap_now(&mut m); } }
                }
            }
        }
        if using && !m.paused { crate::hud::side(&p, r, u, &pad, &panel); }
        // --- top corner: camera and leave ---
        let mut leave = false;
        if !recording {
            let cq = Rect::from_min_size(r.right_top() + vec2(-190.0, 14.0) * u, vec2(176.0, 40.0) * u); let (hot, hit) = press(ui, cq, "cam"); slab(&p, cq, mix(fade(NAVY, 0.8), RED, hot)); text(&p, cq.center(), Align2::CENTER_CENTER, format!("CAM: {}", CAMS[self.save.cam.min(3)].to_uppercase()), black(20.0 * u), W); if hit { self.save.cam = (self.save.cam + 1) % 4; self.keep(); }
            if !intro && m.tape.ready() && matches!(m.g.phase, Phase::Set | Phase::Dead(_) | Phase::Over) { let q = Rect::from_min_size(r.left_top() + vec2(122.0, 14.0) * u, vec2(120.0, 40.0) * u); let (hot, hit) = press(ui, q, "again"); slab(&p, q, mix(fade(NAVY, 0.8), RED, hot)); text(&p, q.center(), Align2::CENTER_CENTER, "REPLAY", black(22.0 * u), W); if hit { m.watch = Some(m.tape.watch()); } }
            let lq = Rect::from_min_size(r.left_top() + vec2(14.0, 14.0) * u, vec2(100.0, 40.0) * u); let (hot, hit) = press(ui, lq, "leave"); slab(&p, lq, mix(fade(NAVY, 0.8), RED, hot)); text(&p, lq.center(), Align2::CENTER_CENTER, if m.trial.is_some() { "EDIT" } else if m.g.phase == Phase::Over { "DONE" } else { "QUIT" }, black(22.0 * u), W); leave = hit;
        }
        if m.paused { p.rect_filled(r.expand(200.0), 0.0, fade(NAVY, 0.72)); let q = Rect::from_center_size(r.center(), vec2(420.0, 110.0) * u); let (hot, hit) = press(ui, q, "resume"); slab(&p, q, mix(RED, GOLD, hot)); text(&p, q.center(), Align2::CENTER_CENTER, "TAP TO PLAY", black(54.0 * u), W); if hit { m.paused = false; } }
        if leave && m.trial.is_some() { self.sound.hush(); self.screen = Screen::Plays; self.cast(); return; } if leave { self.sound.hush(); if m.career && m.g.phase == Phase::Over { let (us, them) = (m.g.pts[m.g.mine], m.g.pts[1 - m.g.mine]); let line = m.g.stat; let grade = m.g.grade(); if let Some(c) = &mut self.save.career { c.played(us, them, line, grade); } self.keep(); } if m.who == Who::Franchise { if m.g.phase == Phase::Over { let (us, them) = (m.g.pts[m.g.mine], m.g.pts[1 - m.g.mine]); if let Some(f) = &mut self.save.franchise { f.play(Some((us, them))); } self.keep(); } self.open_office(); } else if m.career { self.open_career(); } else { self.home(); } return; }
        self.game = Some(m);
    }
}
/// What went by while he sat, for the top of the screen.
fn missed_line(l: &[String], secs: f32) -> (String, f32) { let n = l.len(); (l[n.saturating_sub(2)..].join(", "), if n > 0 { secs } else { 0.0 }) }
/// Turns a man half way round the middle of the field, for the quarters played the other way.
impl App {
    /// What the ball goes by: green where it can be caught, blue where it bounces off, yellow the ball itself.
    fn boxes(&self, p: &egui::Painter, r: Rect, m: &Match, fov: f32) {
        let r = self.glass(r); let see = |v: Vec3| crate::replay::onto(v, m.eye, m.at, fov, r); let size = |v: Vec3, k: f32| { let z = (v - m.eye).dot((m.at - m.eye).normalize_or(Vec3::Y)).max(0.3); k * r.height() * 0.5 / (fov.to_radians() * 0.5).tan() / z };
        let blue = Color32::from_rgb(70, 170, 255); let green = Color32::from_rgb(60, 240, 120); let ball = m.g.spot(&self.rig).0; let mut l: Vec<&crate::play::Guy> = m.g.guys.iter().filter(|g| (g.p.extend(1.0) - m.eye).length() < 60.0).collect(); l.sort_by(|a, b| b.p.distance(m.eye.truncate()).total_cmp(&a.p.distance(m.eye.truncate())));
        for g in l { let grabs = matches!(g.hands, crate::body::Hands::Reach(_)); for (a, b, k) in crate::review::body(&self.rig, g) { let (Some(x), Some(y)) = (see(a), see(b)) else { continue }; let w = size((a + b) * 0.5, k); let d = y - x; let n = if d.length() > 0.5 { d.normalized() } else { vec2(0.0, 1.0) }; let a0 = n.y.atan2(n.x); let mut c = vec![]; for (at, from) in [(y, a0 - std::f32::consts::FRAC_PI_2), (x, a0 + std::f32::consts::FRAC_PI_2)] { for i in 0..=6 { let t = from + i as f32 / 6.0 * std::f32::consts::PI; c.push(at + vec2(t.cos(), t.sin()) * w); } } p.add(egui::Shape::convex_polygon(c, fade(blue, 0.16), Stroke::new(1.2, fade(blue, 0.9)))); }
            for (c, k) in crate::review::mitts(&self.rig, g) { if k > 0.0 && grabs { if let Some(q) = see(c) { p.circle(q, size(c, k), fade(green, 0.10), Stroke::new(1.5, fade(green, 0.9))); } } } }
        if let Some(q) = see(ball) { let c = Color32::from_rgb(255, 220, 50); p.circle(q, size(ball, 0.14).max(4.0), fade(c, 0.25), Stroke::new(2.0, c)); }
    }
}
pub fn turn_round(m: &mut Man) { let q = glam::Quat::from_rotation_z(std::f32::consts::PI); for i in 0..NB { m.pose.at[i] = q * m.pose.at[i]; m.pose.rot[i] = q * m.pose.rot[i]; } }
