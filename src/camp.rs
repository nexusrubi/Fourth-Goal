//! Tackling practice: one man with the ball, one who has to bring him down, over and over.
use crate::{body::yaw_of, hot, play::{Act, Ball, Game, Phase}, stadium::YD};
use glam::{vec2, Vec2};
pub struct Drill { pub name: &'static str, pub what: &'static str, /** Where the ball is, in yards. */ pub at: f32, /** The runner and the tackler, from the line, in metres. */ pub run: Vec2, pub tackle: Vec2, /** How far he may get, in yards. */ pub most: f32 }
const fn d(name: &'static str, what: &'static str, at: f32, run: (f32, f32), tackle: (f32, f32), most: f32) -> Drill { Drill { name, what, at, run: Vec2::new(run.0, run.1), tackle: Vec2::new(tackle.0, tackle.1), most } }
pub const DRILLS: [Drill; 6] = [
    d("Open Field", "One on one in space. Don't let him by.", 35.0, (0.0, 1.0), (0.0, 13.0), 25.0),
    d("Hit Stick", "He comes straight at you. Lay him out.", 40.0, (0.0, 1.0), (0.0, 13.5), 25.0),
    d("Angle", "He heads for the sideline. Cut him off.", 35.0, (3.0, 0.5), (-4.0, 11.0), 30.0),
    d("Moves", "He jukes, spins, hurdles and stiff-arms.", 35.0, (0.0, 1.0), (0.0, 12.0), 25.0),
    d("Goal Line", "Three yards to go. Keep him out.", 97.0, (0.0, -4.5), (0.0, 1.0), 3.0),
    d("Chase Down", "He has a step on you. Run him down.", 25.0, (0.0, 4.0), (-2.6, 1.0), 60.0),
];
/// Who runs and who tackles. His own man does the job he has on the team.
pub fn pair(g: &Game) -> (usize, usize) { match g.guys.iter().position(|x| x.me) { Some(i) if g.guys[i].off => (i, 16), Some(i) => (10, i), None => (10, 16) } }
/// Puts the two of them out there and starts it.
pub fn start(g: &mut Game, k: usize, tackles: bool) {
    let d = &DRILLS[k.min(DRILLS.len() - 1)]; g.phase = Phase::Live; g.snap(); g.ev.clear(); let (r, t) = pair(g); let a = g.dice() - 0.5; let b = g.dice() - 0.5; let side = if k == 2 && a < 0.0 { -1.0 } else { 1.0 }; let y = g.start;
    g.ball = Ball::Held(r); g.ran = true; g.handed = true; g.t = 1.5; g.down_by = None; g.ctl = if tackles { t } else { r }; g.cover = crate::book::Cover::Man;
    for (i, at, up) in [(r, d.run * vec2(side, 1.0) + vec2(a * if k == 1 { 0.6 } else { 3.0 }, 0.0), 1.0f32), (t, d.tackle * vec2(side, 1.0) + vec2(b * if k == 1 { 0.6 } else { 3.0 }, 0.0), -1.0)] { let m = &mut g.guys[i]; m.p = at + vec2(0.0, y); m.wait = 0.0; m.foe = None; m.beat = 0.0; m.v = if k == 5 { vec2(0.0, 5.0) } else { vec2(0.0, up * 1.5) }; m.yaw = yaw_of(if k == 5 { Vec2::Y } else { Vec2::Y * up }); m.trick = None; }
    if k == 2 { g.guys[r].v = vec2(side * 4.0, 1.5); } keep(g, k, tackles);
}
/// Everyone else watches from the sidelines. The computer's man does what the drill is about.
pub fn keep(g: &mut Game, k: usize, tackles: bool) {
    let (r, t) = pair(g); let y = g.start; let mut n = 0; /* Someone is down: they all come in off the sideline. */ if g.hurt.is_some() && matches!(g.phase, Phase::Dead(_)) { return; }
    for i in 0..g.guys.len() { if i == r || i == t { continue; } let s = if g.guys[i].off { -1.0 } else { 1.0 }; let m = &mut g.guys[i]; m.p = vec2(s * (crate::stadium::HW + 3.2), y - 6.0 + (n % 11) as f32 * 1.7); n += 1; m.v = Vec2::ZERO; m.yaw = -s * -std::f32::consts::FRAC_PI_2; m.foe = None; m.beat = 9.0; m.wait = 9.0; m.trick = None; m.dive = None; }
    if g.phase != Phase::Live { return; } g.ctl = if tackles { t } else { r };
    let up = |g: &Game, i: usize| g.guys[i].up() && g.guys[i].trick.is_none() && !g.guys[i].anim.loose(); let (a, b) = (g.guys[r].p, g.guys[t].p); let far = a.distance(b);
    if tackles && g.holder() == Some(r) && up(g, r) { match k {
        1 => { let x = g.guys[r].p.x.clamp(-1.4, 1.4); g.guys[r].p.x = x; if far < 2.6 && b.y > a.y && g.dice() < 0.05 { g.trick_for(r, Act::Truck); } }
        3 => if far < if hot::OFF > 0.0 { 3.9 } else { 3.0 } && far > 1.6 && b.y > a.y && g.guys[t].beat <= 0.0 && g.dice() < 0.10 { let n = g.dice(); let side = if g.dice() < 0.5 { -1.0 } else { 1.0 }; g.trick_for(r, if n < 0.35 { Act::Juke(side) } else if n < 0.60 { Act::Spin } else if n < 0.80 { Act::Hurdle } else { Act::Stiff }); }
        5 => { let top = g.guys[r].top() * 0.86; let v = g.guys[r].v.clamp_length_max(top); g.guys[r].v = v; }
        _ => {} } }
    // By him and gone: that one is over.
    if g.holder() == Some(r) && g.guys[r].up() && (g.guys[r].p.y - y) / YD > DRILLS[k].most.min(100.0 - g.at) + if k == 4 { 9.0 } else { 0.0 } { let y = g.guys[r].p.y; g.whistle(Some(y), false); g.say = "He got away".into(); }
}
/// Did the tackler do his job?
pub fn stopped(g: &Game) -> bool { !g.say.starts_with("Touchdown") && g.say != "He got away" }
#[cfg(test)] mod t { use super::*; use crate::body::Rig;
    /// Every drill starts, plays out and ends, whoever he is, and nobody else gets in the way.
    #[test] fn drills_play_out() { let rig = Rig::load(); for k in 0..DRILLS.len() { for tackles in [true, false] { let mut n = [0; 2]; for s in 0..6u64 { let mut g = Game::new([10, 11], 1, 900.0, 31 + s * 997, &rig); g.has = 0; g.at = DRILLS[k].at; g.phase = Phase::Set; g.pick_plays(None); g.line_up(&rig); start(&mut g, k, tackles); g.auto = true; let mut f = 0; while g.phase == Phase::Live && f < 1500 { g.ev.clear(); g.tick(&rig, 1.0 / 60.0); keep(&mut g, k, tackles); f += 1; }
        assert!(matches!(g.phase, Phase::Dead(_)), "{k} {tackles} never ends"); assert!(f > 30, "{k} over at once: {}", g.say); n[stopped(&g) as usize] += 1; } println!("{} ({}): got by {}, stopped {}", DRILLS[k].name, if tackles { "tackling" } else { "running" }, n[0], n[1]); } } }
}
