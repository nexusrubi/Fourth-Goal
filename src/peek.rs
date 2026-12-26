//! Writes down where every part of two men is, picture by picture, to draw them quickly.
use crate::body::{Rig, Tackle};
use crate::play::{Ball, Game, Phase};
fn put(o: &mut String, rig: &Rig, g: &Game, n: usize, two: [usize; 2]) {
    let b = g.spot(rig).0; *o += &format!("{n} 2 {:.3} {:.3} {:.3} 0.10 {:.3} {:.3} {:.3} {}\n", b.x, b.y, b.z, b.x, b.y, b.z, matches!(g.ball, Ball::Held(_)) as u8); for (m, k) in two.iter().enumerate() { for (a, b, r) in crate::review::body(rig, &g.guys[*k]) { *o += &format!("{n} {m} {:.3} {:.3} {:.3} {r:.3} {:.3} {:.3} {:.3} 0\n", a.x, a.y, a.z, b.x, b.y, b.z); } }
}
#[test] #[ignore] fn peek() {
    let rig = Rig::load(); let what = std::env::var("WHAT").unwrap_or("wrap".into()); let num = |k: &str, d: u64| std::env::var(k).ok().and_then(|s| s.parse().ok()).unwrap_or(d); let seed = num("SEED", 31); let mut o = String::new(); let out = std::env::var("OUT").unwrap(); let dt = 1.0 / 60.0;
    // Out of whole games: the tackles or the catches, one after another.
    if what.starts_with("play") || what.starts_with("catch") {
        let by = |s: &str| crate::teams::all().iter().position(|t| t.ab == s).unwrap(); let want = what.trim_start_matches(|c: char| c.is_alphabetic()).parse().unwrap_or(0); let x = crate::scout::find(&rig, [by("DET"), by("GB")], seed, if what.starts_with("catch") { "catch" } else { "tackle" }, want, 75, dt * crate::game::PACE[1]).unwrap(); let mut g = x.g; println!("{} {:?}", g.play.name, x.two); println!("met at 75");
        for n in 0..180 { g.tick(&rig, dt * crate::game::PACE[1]); put(&mut o, &rig, &g, n, x.two); if (70..130).contains(&n) && n % 4 == 0 { let (a, b) = (&g.guys[x.two[0]], &g.guys[x.two[1]]); println!("{n} grab {:?} apart {:.2} loose {} {} holds {:?} able {:?}", g.grab, a.p.distance(b.p), a.anim.loose(), b.anim.loose(), b.anim.doll.as_ref().map(|d| d.body.holds()), [a, b].map(|x| x.anim.doll.as_ref().map(|d| d.body.able()))); } } std::fs::write(&out, o).unwrap(); return;
    }
    let mut g = Game::new([10, 11], 1, 180.0, seed, &rig); let mut two = [10usize, 16];
    let how = match what.as_str() { "hip" => Tackle::HipDrop, "drag" => Tackle::Drag, "ankle" => Tackle::Ankle, "stick" => Tackle::Stick, "slam" => Tackle::Lift, "suplex" => Tackle::Suplex, "throw" => Tackle::Toss, _ => Tackle::Wrap };
    if what == "tight" { g.must = None; g.has = 1; g.at = 40.0; g.play = crate::book::coded(0); g.cover = crate::book::Cover::Man; g.auto = true; g.steady = true; g.line_up(&rig); for k in 11..22 { g.guys[k].skill.top *= 0.72; } let c = (11..22).min_by(|a, b| g.guys[*a].p.distance(g.guys[6].p).total_cmp(&g.guys[*b].p.distance(g.guys[6].p))).unwrap(); g.guys[c].skill.top *= 1.36; two = [6, c]; g.snap(); } else { g.stage_drill(&rig, how); }
    let mut was = false; for n in 0..num("N", 200) as usize { g.tick(&rig, dt); if matches!(g.phase, Phase::Over) { break; } if two.iter().any(|k| g.guys[*k].anim.loose()) && !was { was = true; println!("met at {n}"); } put(&mut o, &rig, &g, n, two); }
    std::fs::write(out, o).unwrap();
}
/// Eight men lose their feet at the same moment going the same way, and eight are knocked off stride: no two may move alike.
#[test] fn no_two_stumble_alike() {
    let rig = Rig::load(); for fall in [true, false] { let mut g = Game::new([10, 11], 0, 900.0, 5, &rig); g.auto = true; g.must = None; g.has = 1; g.play = crate::book::coded(0); g.line_up(&rig); g.snap(); for _ in 0..12 { g.tick(&rig, 1.0 / 60.0); }
        let at = g.start; let l: Vec<usize> = (14..22).collect(); for (n, k) in l.iter().enumerate() { let x = &mut g.guys[*k]; x.p = glam::vec2(-9.0 + n as f32 * 2.6, at + 9.0); x.v = glam::vec2(0.0, 5.0); x.foe = None; if fall { x.anim.fall(&rig, glam::vec3(0.0, 5.0, 0.0), glam::Vec3::ZERO, 0.3, x.look.tall(), x.look.heft()); if let Some(d) = &mut x.anim.doll { d.body.trip = Some((1, None)); } } else { x.reel = 0.9; } }
        let mut far = vec![0.0f32; 64]; let (mut eyes, mut looks) = (0, 0); for n in 0..36 { g.tick(&rig, 1.0 / 60.0); for (a, i) in l.iter().enumerate() { let q = |k: usize, b: usize| { let p = &g.guys[k].anim.pose; p.rot[rig.bones[b].up].inverse() * p.rot[b] }; for (b, k) in l.iter().enumerate().skip(a + 1) { far[a * 8 + b] += [rig.id.up[0], rig.id.up[1], rig.id.thigh[0], rig.id.thigh[1], rig.id.spine[0]].iter().map(|x| q(*i, *x).angle_between(q(*k, *x))).sum::<f32>() / 5.0 / 36.0; }
            // Eyes on the ball, as far as a neck turns.
            if fall && n > 14 { let p = &g.guys[*i].anim.pose; let h = rig.id.head; let to = (g.spot(&rig).0 - p.at[h]).normalize(); let c = p.rot[rig.id.spine[2]] * -glam::Vec3::Y; if g.guys[*i].p.distance(g.spot(&rig).0.truncate()) < 15.0 && c.angle_between(to) < 1.5 && p.at[0].z > 0.55 { eyes += 1; let a = (p.rot[h] * -glam::Vec3::Y).angle_between(to); if a > 0.65 { println!("{i} at {n}: {a:.2} chest {:.2} up {:.2}", c.angle_between(to), p.at[0].z); } looks += ((p.rot[h] * -glam::Vec3::Y).angle_between(to) < 0.65) as usize; } } } }
        let l: Vec<f32> = far.into_iter().filter(|x| *x > 0.0).collect(); let least = l.iter().copied().fold(9.0, f32::min); println!("falling {fall}: joints apart by {:.2} on the whole, {least:.2} at least; {looks} of {eyes} on the ball", l.iter().sum::<f32>() / l.len() as f32); assert!(least > 0.08, "{least}"); assert!(looks * 10 >= eyes * 8); }
}
/// Whoever is brought down has someone's arms on him.
#[test] fn tackles_get_a_hold() {
    let rig = std::sync::Arc::new(Rig::load()); let dt = 1.0 / 60.0; let l: Vec<_> = (0..8u64).map(|s| { let rig = rig.clone(); std::thread::spawn(move || { let (mut n, mut held, mut free, mut quick, mut long) = (0, 0, 0, 0, 0.0f32); let mut g = Game::new([10, 11], 0, 900.0, 60 + s * 577, &rig); g.auto = true;
        for _ in 0..22 { g.must = None; g.at = g.at.clamp(20.0, 60.0); g.down = g.down.min(3); g.pick_plays(None); g.line_up(&rig); g.snap(); let mut now: Option<(usize, usize, f32, bool)> = None;
            for _ in 0..900 { g.tick(&rig, dt); g.ev.clear(); if matches!(g.phase, Phase::Dead(t) if t > 1.5) { break; }
                if let Some((i, h, t, got)) = &mut now { *t += dt; if !*got && g.guys[*i].anim.doll.as_ref().is_some_and(|d| d.body.holds()) { *got = true; held += 1; if *t < 0.36 { quick += 1; } } let low = g.guys[*h].anim.pose.at[0].z < 0.55; if low || *t > 2.5 { if low && !*got { free += 1; } if low { long += *t; } now = None; break; } if g.grab.is_empty() { now = None; } }
                else if let Some(x) = g.grab.first().filter(|x| !x.2.lifts()) { n += 1; now = Some((x.0, x.1, 0.0, false)); } }
            if g.phase == Phase::Over { break; } g.phase = Phase::Set; g.advance(); } (n, held, free, quick, long) }) }).collect();
    let (mut n, mut held, mut free, mut quick, mut long) = (0, 0, 0, 0, 0.0); for h in l { let x = h.join().unwrap(); n += x.0; held += x.1; free += x.2; quick += x.3; long += x.4; }
    println!("{n} tackles: {held} got a hold, {quick} at once, {free} went down with nobody on them, {:.2} s to the ground", long / n as f32); assert!(n > 20 && held * 10 >= n * 8 && free * 12 <= n);
}
