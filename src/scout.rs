//! Finds moments in whole games to film: the tackles, or the catches with someone close.
use crate::body::Rig;
use crate::play::{Ev, Game, Phase};
use glam::Vec2;
/// A game a little before the moment, who is in it, and where to stand to see it.
pub struct Scene { pub g: Game, pub two: [usize; 2], pub from: Vec2 }
fn fresh(rig: &Rig, teams: [usize; 2], seed: u64) -> Game { let mut g = Game::new(teams, 0, 900.0, seed, rig); g.auto = true; g }
fn down(g: &mut Game, rig: &Rig) { g.must = None; g.at = g.at.clamp(20.0, 60.0); g.down = g.down.min(3); g.pick_plays(None); g.line_up(rig); g.snap(); }
fn over(g: &mut Game) { g.phase = Phase::Set; g.advance(); }
/// The one numbered `want` of its kind in the game that starts from this seed, `before` ticks early.
pub fn find(rig: &Rig, teams: [usize; 2], seed: u64, kind: &str, want: usize, before: usize, dt: f32) -> Option<Scene> {
    let mut g = fresh(rig, teams, seed); let mut found = 0; let mut hot = None;
    'all: for d in 0..70 { down(&mut g, rig); let mut seen = false; for n in 0..900 { g.tick(rig, dt); let ev = std::mem::take(&mut g.ev);
            if !seen { let two = if kind == "catch" { ev.iter().find_map(|e| if let Ev::Catch(i, _) = e { let p = g.guys[*i].p; let k = (11..22).min_by(|a, b| g.guys[*a].p.distance(p).total_cmp(&g.guys[*b].p.distance(p)))?; (g.guys[k].p.distance(p) < 1.6).then_some([*i, k]) } else { None }) } else if kind == "pick" { ev.iter().find_map(|e| if let Ev::Pick(i) = e { let p = g.guys[*i].p; let k = (5..11).min_by(|a, b| g.guys[*a].p.distance(p).total_cmp(&g.guys[*b].p.distance(p)))?; Some([*i, k]) } else { None }) } else { g.grab.first().map(|x| [x.1, x.0]).or_else(|| ev.iter().find_map(|e| if let (Ev::Hit(i), Some(h)) = (e, g.holder()) { Some([h, *i]) } else { None })) };
                if let Some(two) = two { seen = true; if found == want { let q = (g.guys[two[0]].p + g.guys[two[1]].p) * 0.5;
                        // From where nobody stands in the way, and in front of him if there is a choice.
                        let face = crate::body::way_of(g.guys[two[0]].yaw); let from = (0..24).map(|k| { let a = Vec2::from_angle(k as f32 * std::f32::consts::TAU / 24.0); let e = q + a * 5.0; let clear = g.guys.iter().enumerate().filter(|(k, _)| !two.contains(k)).map(|(_, x)| { let t = (x.p - e).dot(-a).clamp(-1.0, 4.0); x.p.distance(e - a * t) }).fold(9.0f32, f32::min).min(1.6); (clear + 0.5 * a.dot(face) - (e.x.abs() - 27.0).max(0.0), a) }).max_by(|a, b| a.0.total_cmp(&b.0)).unwrap().1;
                        hot = Some((d, n, two, from)); break 'all; } found += 1; } }
            if matches!(g.phase, Phase::Dead(t) if t > 1.0) || g.phase == Phase::Over { break; } } if g.phase == Phase::Over { break; } over(&mut g); }
    let (d, n, two, from) = hot?; let mut g = fresh(rig, teams, seed);
    for k in 0..=d { down(&mut g, rig); for t in 0..900 { if k == d && t + before >= n { return Some(Scene { g, two, from: from * 5.0 }); } g.tick(rig, dt); g.ev.clear(); if matches!(g.phase, Phase::Dead(t) if t > 1.0) { break; } } over(&mut g); } None
}
#[cfg(test)] #[test] fn moments_are_found() { let rig = Rig::load(); for k in ["tackle", "catch"] { let s = find(&rig, [10, 11], 31, k, 1, 60, 1.0 / 60.0).expect(k); let mut g = s.g; for _ in 0..75 { g.tick(&rig, 1.0 / 60.0); } assert!(g.guys[s.two[0]].p.distance(g.guys[s.two[1]].p) < 2.5, "{k}"); } }
