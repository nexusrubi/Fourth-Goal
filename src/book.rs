//! The playbook, and how good each man is.
use crate::roster::Player;
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Kind { Pass, /** How far right of the ball the hole is, in yards. */ Run(f32), Punt, Kick, Kickoff }
/// Spots and routes are in yards from the ball: right, then upfield. In order: left receiver, right receiver, slot, tight end, back.
pub struct Play { pub name: &'static str, pub kind: Kind, pub gun: bool, pub set: [(f32, f32); 5], pub go: [&'static [(f32, f32)]; 5] }
const SPREAD: [(f32, f32); 5] = [(-19.0, -0.6), (19.0, -0.6), (-9.0, -1.4), (4.9, -0.6), (1.9, -5.2)];
const TRIPS: [(f32, f32); 5] = [(-18.0, -0.6), (19.0, -0.6), (12.0, -1.4), (6.5, -1.4), (-1.9, -5.2)];
const EYE: [(f32, f32); 5] = [(-18.0, -0.6), (18.0, -0.6), (-6.4, -1.4), (4.6, -0.6), (0.0, -6.8)];
pub const PLAYS: [Play; 12] = [
    Play { name: "Slants", kind: Kind::Pass, gun: true, set: SPREAD, go: [&[(0.0, 3.0), (9.0, 9.0)], &[(0.0, 3.0), (-9.0, 9.0)], &[(0.0, 2.0), (-7.0, 4.0)], &[(0.0, 5.0), (4.0, 12.0)], &[(5.0, 3.0), (12.0, 5.0)]] },
    Play { name: "Four Verticals", kind: Kind::Pass, gun: true, set: SPREAD, go: [&[(0.0, 40.0)], &[(0.0, 40.0)], &[(1.5, 12.0), (2.5, 40.0)], &[(0.0, 12.0), (-1.0, 40.0)], &[(-4.0, 5.0), (-4.0, 4.0)]] },
    Play { name: "Curl Flat", kind: Kind::Pass, gun: true, set: SPREAD, go: [&[(0.0, 12.0), (1.5, 9.5)], &[(0.0, 12.0), (-1.5, 9.5)], &[(-1.0, 2.0), (-9.0, 4.0)], &[(0.0, 8.0), (-1.0, 6.0)], &[(6.0, 3.0), (13.0, 5.0)]] },
    Play { name: "Mesh", kind: Kind::Pass, gun: true, set: SPREAD, go: [&[(0.0, 11.0), (9.0, 24.0)], &[(0.0, 14.0), (-1.5, 11.0)], &[(5.0, 5.5), (26.0, 7.5)], &[(-5.0, 4.0), (-24.0, 6.0)], &[(6.0, 0.0), (10.0, 12.0), (10.0, 34.0)]] },
    Play { name: "Smash", kind: Kind::Pass, gun: true, set: SPREAD, go: [&[(0.0, 6.0), (0.8, 4.5)], &[(0.0, 6.0), (-0.8, 4.5)], &[(0.0, 11.0), (-9.0, 24.0)], &[(0.0, 11.0), (10.0, 24.0)], &[(0.0, 5.0), (0.0, 4.0)]] },
    Play { name: "Trips Flood", kind: Kind::Pass, gun: true, set: TRIPS, go: [&[(0.0, 13.0), (12.0, 26.0)], &[(0.0, 40.0)], &[(0.0, 11.0), (9.0, 18.0)], &[(1.0, 2.0), (12.0, 5.0)], &[(-5.0, 3.0), (-9.0, 4.0)]] },
    Play { name: "Deep Post", kind: Kind::Pass, gun: true, set: SPREAD, go: [&[(0.0, 14.0), (12.0, 40.0)], &[(0.0, 15.0), (-14.0, 16.0)], &[(0.0, 7.0), (18.0, 10.0)], &[(0.0, 5.0), (0.0, 4.0)], &[(6.0, 3.0), (12.0, 5.0)]] },
    Play { name: "Bench", kind: Kind::Pass, gun: true, set: TRIPS, go: [&[(0.0, 10.0), (-7.0, 10.5)], &[(0.0, 10.0), (6.0, 10.5)], &[(0.0, 12.0), (-2.0, 40.0)], &[(0.0, 6.0), (0.0, 4.8)], &[(-5.0, 2.0), (-12.0, 5.0)]] },
    Play { name: "Inside Zone", kind: Kind::Run(0.9), gun: true, set: SPREAD, go: [&[], &[], &[], &[], &[]] },
    Play { name: "Outside Zone", kind: Kind::Run(5.8), gun: false, set: EYE, go: [&[], &[], &[], &[], &[]] },
    Play { name: "Counter", kind: Kind::Run(-3.6), gun: false, set: EYE, go: [&[], &[], &[], &[], &[]] },
    Play { name: "Power", kind: Kind::Run(3.4), gun: false, set: EYE, go: [&[], &[], &[], &[], &[]] },
];
pub const PUNT: Play = Play { name: "Punt", kind: Kind::Punt, gun: true, set: SPREAD, go: [&[], &[], &[], &[], &[]] };
pub const KICK: Play = Play { name: "Field Goal", kind: Kind::Kick, gun: true, set: [(-5.2, -0.6), (5.2, -0.6), (-6.4, -1.4), (4.0, -0.6), (6.4, -1.4)], go: [&[], &[], &[], &[], &[]] };
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Cover { Two, Three, Man, Blitz, Goal }
pub const COVERS: [(&str, &str, Cover); 5] = [("Cover 2", "Two deep, safe against the deep ball", Cover::Two), ("Cover 3", "Three deep, balanced", Cover::Three), ("Man", "Everyone takes a man", Cover::Man), ("Blitz", "Send the house at the quarterback", Cover::Blitz), ("Goal Line", "Stack the box and stop the run", Cover::Goal)];
/// How good he is at things, 0 to 1, and his top speed in metres a second.
#[derive(Clone, Copy, Debug)]
pub struct Skill { pub top: f32, pub quick: f32, pub strong: f32, pub arm: f32, pub hands: f32, pub cover: f32, pub tackle: f32, pub power: f32, pub elude: f32 }
impl Skill {
    /// Straight from his ratings.
    pub fn of(p: &Player) -> Skill {
        let Some(v) = (p.rates.len() >= 34).then(|| |n: &str| p.rate(n).unwrap_or(30) as f32) else { return Skill::guess(p) };
        let k = |x: f32| (0.30 + x * 0.0068).clamp(0.40, 0.99); let line = matches!(p.pos.as_str(), "LT" | "LG" | "C" | "RG" | "RT");
        Skill { top: 9.3 + (v("SPD") - 92.0) * 0.080, quick: ((v("ACC") + v("AGI")) * 0.5 * 0.0125 - 0.24).clamp(0.45, 0.99), strong: (0.24 + (v("STR") + if line { (v("PBK") + v("RBK")) * 0.5 } else { v("BSH").max(v("RBK")) }) * 0.0039).min(0.99), arm: k((v("SAC") + v("MAC") + v("DAC")) / 3.0), hands: k(v("CTH")), cover: k(v("MCV").max(v("ZCV"))), tackle: k(v("TAK")), power: (0.15 + v("POW").max(v("TRK")) * 0.0055 + p.pounds as f32 / 1100.0).min(0.99), elude: k((v("JKM") + v("SPM") + v("BTK")) / 3.0) }
    }
    /// For a man without ratings: from his position, size, draft pick and place on the depth chart.
    fn guess(p: &Player) -> Skill {
        let t = (0.95 - (p.pick as f32 / 260.0).min(1.0) * 0.16 - (p.depth.max(1) - 1).min(3) as f32 * 0.05 + (p.years as f32).min(6.0) * 0.008).clamp(0.55, 0.99);
        let (top, weight) = match p.pos.as_str() { "WR" => (9.35, 198.0), "CB" => (9.3, 193.0), "S" => (9.1, 205.0), "RB" => (9.1, 212.0), "TE" => (8.5, 250.0), "LB" => (8.5, 236.0), "DE" => (8.1, 264.0), "QB" => (7.9, 220.0), "DT" => (6.9, 308.0), "K" | "P" => (6.9, 200.0), _ => (6.4, 312.0) };
        let q = |on: &[&str]| if on.contains(&p.pos.as_str()) { t } else { t * 0.62 };
        Skill { top: top + (t - 0.82) * 2.2 - (p.pounds as f32 - weight) * 0.006, quick: q(&["WR", "CB", "RB", "S"]).max(0.6), strong: (0.45 + p.pounds as f32 / 640.0 + (t - 0.8) * 0.6).min(1.0), arm: q(&["QB"]), hands: q(&["WR", "TE", "RB"]), cover: q(&["CB", "S", "LB"]), tackle: q(&["LB", "S", "CB", "DE", "DT"]), power: (q(&["LB", "S", "DE", "DT", "RB"]) * 0.7 + p.pounds as f32 / 900.0).min(1.0), elude: q(&["RB", "WR"]) }
    }
}
