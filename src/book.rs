//! The playbook, and how good each man is.
use crate::roster::Player;
#[derive(Clone, Copy, PartialEq, Debug, serde::Serialize, serde::Deserialize)]
pub enum Kind { Pass, /** How far right of the ball the hole is, in yards. */ Run(f32), Punt, Kick, Kickoff }
/// Spots and routes are in yards from the ball: right, then upfield. In order: left receiver, right receiver, slot, tight end, back.
pub struct Play { pub name: &'static str, pub kind: Kind, pub gun: bool, pub set: [(f32, f32); 5], pub go: [&'static [(f32, f32)]; 5] }
const SPREAD: [(f32, f32); 5] = [(-19.0, -0.6), (19.0, -0.6), (-9.0, -1.4), (4.9, -0.6), (1.9, -5.2)];
const TRIPS: [(f32, f32); 5] = [(-18.0, -0.6), (19.0, -0.6), (12.0, -1.4), (6.5, -1.4), (-1.9, -5.2)];
const EYE: [(f32, f32); 5] = [(-18.0, -0.6), (18.0, -0.6), (-6.4, -1.4), (4.6, -0.6), (0.0, -6.8)];
const BUNCH: [(f32, f32); 5] = [(-18.0, -0.6), (12.5, -1.4), (10.5, -0.6), (8.5, -1.4), (-1.9, -5.2)];
const EMPTY: [(f32, f32); 5] = [(-20.0, -0.6), (20.0, -0.6), (-9.5, -1.4), (5.2, -0.6), (12.0, -1.4)];
const DEUCE: [(f32, f32); 5] = [(-17.0, -0.6), (17.0, -0.6), (-5.0, -1.2), (5.0, -0.6), (0.0, -6.4)];
const HEAVY: [(f32, f32); 5] = [(-6.4, -1.3), (6.6, -1.3), (-4.9, -0.7), (4.9, -0.7), (0.0, -6.2)];
/// Formations to start a play of one's own from.
pub const SETS: [(&str, [(f32, f32); 5]); 7] = [("Spread", SPREAD), ("Trips", TRIPS), ("Bunch", BUNCH), ("Empty", EMPTY), ("Deuce", DEUCE), ("I Form", EYE), ("Heavy", HEAVY)];
/// Routes by name, drawn for a man on the left: the inside of the field is to his right.
pub const TREE: [(&str, &[(f32, f32)]); 13] = [("Go", &[(0.0, 40.0)]), ("Slant", &[(0.0, 3.0), (9.0, 9.0)]), ("Out", &[(0.0, 10.0), (-7.0, 10.5)]), ("In", &[(0.0, 12.0), (14.0, 13.0)]), ("Curl", &[(0.0, 12.0), (1.5, 9.5)]), ("Comeback", &[(0.0, 15.0), (-2.5, 12.0)]), ("Post", &[(0.0, 13.0), (12.0, 38.0)]), ("Corner", &[(0.0, 11.0), (-9.0, 25.0)]), ("Drag", &[(3.0, 4.0), (24.0, 6.0)]), ("Flat", &[(-4.0, 2.0), (-10.0, 4.0)]), ("Wheel", &[(-6.0, 1.0), (-9.0, 8.0), (-9.0, 36.0)]), ("Out & Up", &[(0.0, 8.0), (-3.0, 9.0), (-3.0, 40.0)]), ("Block", &[])];
pub const PLAYS: [Play; 61] = [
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
    Play { name: "Stick", kind: Kind::Pass, gun: true, set: SPREAD, go: [&[(0.0, 40.0)], &[(0.0, 40.0)], &[(0.0, 6.0), (-1.5, 5.0)], &[(0.0, 6.0), (1.5, 5.0)], &[(6.0, 2.0), (12.0, 3.0)]] },
    Play { name: "Dagger", kind: Kind::Pass, gun: true, set: SPREAD, go: [&[(0.0, 15.0), (14.0, 16.0)], &[(0.0, 40.0)], &[(0.0, 12.0), (3.0, 40.0)], &[(-5.0, 3.0), (-20.0, 5.0)], &[(5.0, 2.0), (10.0, 4.0)]] },
    Play { name: "Double Post", kind: Kind::Pass, gun: true, set: SPREAD, go: [&[(0.0, 12.0), (13.0, 38.0)], &[(0.0, 9.0), (-14.0, 34.0)], &[(4.0, 5.0), (20.0, 7.0)], &[(0.0, 5.0), (5.0, 4.0)], &[(-5.0, 3.0), (-11.0, 4.0)]] },
    Play { name: "Shallow Cross", kind: Kind::Pass, gun: true, set: SPREAD, go: [&[(1.0, 3.0), (24.0, 6.0)], &[(0.0, 14.0), (-14.0, 15.0)], &[(0.0, 12.0), (0.0, 40.0)], &[(0.0, 6.0), (-2.0, 5.0)], &[(5.0, 2.0), (12.0, 4.0)]] },
    Play { name: "Out and Up", kind: Kind::Pass, gun: true, set: SPREAD, go: [&[(0.0, 8.0), (-3.0, 9.0), (-3.0, 40.0)], &[(0.0, 8.0), (3.0, 9.0), (3.0, 40.0)], &[(0.0, 10.0), (9.0, 11.0)], &[(0.0, 5.0), (0.0, 4.0)], &[(-5.0, 2.0), (-12.0, 3.0)]] },
    Play { name: "Levels", kind: Kind::Pass, gun: true, set: SPREAD, go: [&[(0.0, 5.0), (16.0, 6.0)], &[(0.0, 12.0), (0.0, 40.0)], &[(0.0, 11.0), (18.0, 12.0)], &[(0.0, 4.0), (5.0, 3.0)], &[(5.0, 2.0), (11.0, 4.0)]] },
    Play { name: "Comeback", kind: Kind::Pass, gun: true, set: SPREAD, go: [&[(0.0, 16.0), (-2.5, 13.0)], &[(0.0, 16.0), (2.5, 13.0)], &[(0.0, 8.0), (10.0, 10.0)], &[(0.0, 40.0)], &[(-5.0, 2.0), (-10.0, 4.0)]] },
    Play { name: "Bunch Corner", kind: Kind::Pass, gun: true, set: BUNCH, go: [&[(0.0, 14.0), (12.0, 15.0)], &[(0.0, 10.0), (10.0, 24.0)], &[(1.0, 3.0), (12.0, 4.0)], &[(0.0, 5.0), (-12.0, 7.0)], &[(-5.0, 3.0), (-11.0, 4.0)]] },
    Play { name: "Bunch Mesh", kind: Kind::Pass, gun: true, set: BUNCH, go: [&[(4.0, 5.0), (26.0, 6.0)], &[(-6.0, 5.0), (-28.0, 7.0)], &[(0.0, 12.0), (0.0, 40.0)], &[(0.0, 8.0), (5.0, 7.0)], &[(-5.0, 2.0), (-12.0, 6.0)]] },
    Play { name: "Bunch Sail", kind: Kind::Pass, gun: true, set: BUNCH, go: [&[(0.0, 14.0), (13.0, 30.0)], &[(0.0, 40.0)], &[(0.0, 11.0), (11.0, 14.0)], &[(2.0, 2.0), (13.0, 4.0)], &[(-5.0, 3.0), (-11.0, 4.0)]] },
    Play { name: "Empty Quick", kind: Kind::Pass, gun: true, set: EMPTY, go: [&[(0.0, 5.0), (-1.0, 4.0)], &[(0.0, 3.0), (-8.0, 8.0)], &[(0.0, 5.0), (8.0, 6.0)], &[(0.0, 3.0), (-6.0, 7.0)], &[(0.0, 6.0), (1.0, 5.0)]] },
    Play { name: "Empty Go", kind: Kind::Pass, gun: true, set: EMPTY, go: [&[(0.0, 40.0)], &[(0.0, 40.0)], &[(0.0, 12.0), (8.0, 36.0)], &[(0.0, 6.0), (-2.0, 5.0)], &[(0.0, 10.0), (9.0, 11.0)]] },
    Play { name: "Empty Drive", kind: Kind::Pass, gun: true, set: EMPTY, go: [&[(0.0, 14.0), (16.0, 15.0)], &[(0.0, 16.0), (1.5, 13.0)], &[(3.0, 4.0), (24.0, 6.0)], &[(0.0, 11.0), (-16.0, 12.0)], &[(0.0, 40.0)]] },
    Play { name: "Texas", kind: Kind::Pass, gun: true, set: SPREAD, go: [&[(0.0, 40.0)], &[(0.0, 12.0), (-1.5, 10.0)], &[(0.0, 10.0), (-10.0, 11.0)], &[(0.0, 8.0), (8.0, 9.0)], &[(4.0, 2.0), (-2.0, 9.0), (-6.0, 16.0)]] },
    Play { name: "Wheel", kind: Kind::Pass, gun: true, set: TRIPS, go: [&[(0.0, 12.0), (14.0, 13.0)], &[(0.0, 11.0), (-12.0, 24.0)], &[(0.0, 5.0), (-14.0, 6.0)], &[(0.0, 4.0), (2.0, 3.0)], &[(-7.0, 1.0), (-13.0, 6.0), (-13.0, 34.0)]] },
    Play { name: "Trips Verticals", kind: Kind::Pass, gun: true, set: TRIPS, go: [&[(0.0, 40.0)], &[(0.0, 40.0)], &[(0.0, 12.0), (-1.0, 40.0)], &[(0.0, 12.0), (-6.0, 40.0)], &[(-5.0, 2.0), (-10.0, 4.0)]] },
    Play { name: "Trips Screen", kind: Kind::Pass, gun: true, set: TRIPS, go: [&[(0.0, 8.0), (1.0, 7.0)], &[(-1.0, 0.5), (-4.0, 0.8)], &[], &[], &[(-5.0, 3.0), (-10.0, 3.0)]] },
    Play { name: "Under Center Post", kind: Kind::Pass, gun: false, set: DEUCE, go: [&[(0.0, 14.0), (12.0, 38.0)], &[(0.0, 13.0), (-1.5, 11.0)], &[(0.0, 6.0), (14.0, 7.0)], &[], &[(5.0, 3.0), (11.0, 4.0)]] },
    Play { name: "Under Center Cross", kind: Kind::Pass, gun: false, set: DEUCE, go: [&[(0.0, 10.0), (20.0, 16.0)], &[(0.0, 40.0)], &[(3.0, 4.0), (18.0, 5.0)], &[(0.0, 9.0), (-12.0, 10.0)], &[]] },
    Play { name: "Boot Flood", kind: Kind::Pass, gun: false, set: EYE, go: [&[(0.0, 14.0), (22.0, 18.0)], &[(0.0, 16.0), (3.0, 13.0)], &[(5.0, 5.0), (20.0, 8.0)], &[(1.0, 2.0), (12.0, 4.0)], &[]] },
    Play { name: "Off Tackle", kind: Kind::Run(4.4), gun: true, set: SPREAD, go: [&[], &[], &[], &[], &[]] },
    Play { name: "Off Tackle Left", kind: Kind::Run(-4.4), gun: true, set: SPREAD, go: [&[], &[], &[], &[], &[]] },
    Play { name: "Zone Left", kind: Kind::Run(-0.9), gun: true, set: SPREAD, go: [&[], &[], &[], &[], &[]] },
    Play { name: "Sweep", kind: Kind::Run(9.0), gun: false, set: EYE, go: [&[], &[], &[], &[], &[]] },
    Play { name: "Sweep Left", kind: Kind::Run(-9.0), gun: false, set: EYE, go: [&[], &[], &[], &[], &[]] },
    Play { name: "Dive", kind: Kind::Run(0.2), gun: false, set: EYE, go: [&[], &[], &[], &[], &[]] },
    Play { name: "Iso", kind: Kind::Run(1.6), gun: false, set: EYE, go: [&[], &[], &[], &[], &[]] },
    Play { name: "Bunch Sweep", kind: Kind::Run(8.4), gun: true, set: BUNCH, go: [&[], &[], &[], &[], &[]] },
    Play { name: "Trips Toss", kind: Kind::Run(7.6), gun: true, set: TRIPS, go: [&[], &[], &[], &[], &[]] },
    Play { name: "Weak Side Zone", kind: Kind::Run(-2.6), gun: true, set: TRIPS, go: [&[], &[], &[], &[], &[]] },
    Play { name: "Deuce Stretch", kind: Kind::Run(6.4), gun: false, set: DEUCE, go: [&[], &[], &[], &[], &[]] },
    Play { name: "Deuce Trap", kind: Kind::Run(-1.6), gun: false, set: DEUCE, go: [&[], &[], &[], &[], &[]] },
    Play { name: "Heavy Dive", kind: Kind::Run(0.6), gun: false, set: HEAVY, go: [&[], &[], &[], &[], &[]] },
    Play { name: "Heavy Power", kind: Kind::Run(3.8), gun: false, set: HEAVY, go: [&[], &[], &[], &[], &[]] },
    Play { name: "HB Screen", kind: Kind::Pass, gun: true, set: SPREAD, go: [&[(0.0, 30.0)], &[(0.0, 30.0)], &[(0.0, 20.0)], &[(0.0, 8.0), (6.0, 12.0)], &[(3.0, 0.4), (5.0, -0.6)]] },
    Play { name: "HB Screen Left", kind: Kind::Pass, gun: true, set: TRIPS, go: [&[(0.0, 30.0)], &[(0.0, 30.0)], &[(0.0, 16.0), (8.0, 22.0)], &[(0.0, 12.0)], &[(-3.0, 0.4), (-5.0, -0.6)]] },
    Play { name: "Swing Screen", kind: Kind::Pass, gun: true, set: SPREAD, go: [&[(0.0, 20.0)], &[(-1.0, 8.0)], &[(0.0, 14.0)], &[], &[(6.0, 1.2), (9.5, 0.8)]] },
    Play { name: "Bubble Screen", kind: Kind::Pass, gun: true, set: TRIPS, go: [&[(0.0, 12.0)], &[], &[(1.0, -1.6), (5.0, -1.8)], &[], &[(-4.0, 3.0), (-8.0, 4.0)]] },
    Play { name: "Tunnel Screen", kind: Kind::Pass, gun: true, set: SPREAD, go: [&[(0.0, 1.6), (3.5, -0.6), (6.0, -0.8)], &[(0.0, 20.0)], &[], &[(0.0, 14.0)], &[(5.0, 1.0), (9.0, 1.5)]] },
    Play { name: "TE Screen", kind: Kind::Pass, gun: true, set: SPREAD, go: [&[(0.0, 25.0)], &[(0.0, 25.0)], &[(0.0, 14.0), (8.0, 20.0)], &[(2.5, -0.8), (4.5, -1.8)], &[(-5.0, 2.0), (-10.0, 4.0)]] },
    Play { name: "PA Deep Shot", kind: Kind::Pass, gun: false, set: EYE, go: [&[(0.0, 14.0), (12.0, 40.0)], &[(0.0, 40.0)], &[(0.0, 8.0), (18.0, 11.0)], &[], &[(3.0, 6.0), (7.0, 8.0)]] },
    Play { name: "PA Boot", kind: Kind::Pass, gun: false, set: EYE, go: [&[(0.0, 14.0), (24.0, 17.0)], &[(0.0, 15.0), (3.0, 12.0)], &[(4.0, 5.0), (22.0, 9.0)], &[(1.0, 2.0), (13.0, 4.0)], &[]] },
    Play { name: "PA Crossers", kind: Kind::Pass, gun: false, set: DEUCE, go: [&[(0.0, 12.0), (22.0, 18.0)], &[(0.0, 40.0)], &[(2.0, 6.0), (20.0, 9.0)], &[(0.0, 10.0), (-16.0, 14.0)], &[(4.0, 6.0), (9.0, 7.0)]] },
    Play { name: "RPO Slant", kind: Kind::Pass, gun: true, set: SPREAD, go: [&[(0.0, 3.0), (9.0, 9.0)], &[(0.0, 3.0), (-9.0, 9.0)], &[(0.0, 4.0), (-1.0, 3.5)], &[], &[(-2.0, 5.5), (-2.0, 9.0)]] },
    Play { name: "RPO Stick", kind: Kind::Pass, gun: true, set: TRIPS, go: [&[(0.0, 12.0), (1.5, 10.0)], &[(0.0, 30.0)], &[(0.0, 6.0), (1.5, 5.0)], &[(0.0, 5.0), (2.0, 4.5)], &[(3.0, 5.5), (3.0, 9.0)]] },
    Play { name: "HB Shovel", kind: Kind::Pass, gun: true, set: SPREAD, go: [&[(0.0, 20.0)], &[(0.0, 20.0)], &[(0.0, 12.0)], &[], &[(-3.0, 1.5), (-6.4, 4.4), (-6.4, 14.0)]] },
    Play { name: "Back Shoulder", kind: Kind::Pass, gun: true, set: SPREAD, go: [&[(0.0, 40.0)], &[(0.0, 12.0), (-1.5, 9.5)], &[(0.0, 6.0), (8.0, 7.0)], &[(0.0, 8.0), (1.0, 7.0)], &[(5.0, 2.0), (11.0, 4.0)]] },
    Play { name: "Corner Fade", kind: Kind::Pass, gun: true, set: SPREAD, go: [&[(-0.5, 6.0), (-2.5, 30.0)], &[(0.5, 6.0), (2.5, 30.0)], &[(0.0, 3.0), (-7.0, 6.0)], &[(0.0, 6.0), (4.0, 6.5)], &[(5.0, 2.0), (11.0, 3.0)]] },
    Play { name: "Hail Mary", kind: Kind::Pass, gun: true, set: TRIPS, go: [&[(8.0, 30.0), (12.0, 60.0)], &[(-4.0, 30.0), (-8.0, 60.0)], &[(-2.0, 30.0), (-4.0, 60.0)], &[(0.0, 30.0), (0.0, 60.0)], &[]] },
]; 
/// The codes of every pass, or every run.
pub fn codes(run: bool) -> Vec<usize> { (0..PLAYS.len()).filter(|k| matches!(PLAYS[*k].kind, Kind::Run(_)) == run).collect() }
/// A play someone drew himself, as it is kept.
#[derive(Clone, PartialEq, Debug, serde::Serialize, serde::Deserialize)]
#[serde(default)]
pub struct Draw { pub name: String, pub run: bool, pub hole: f32, pub gun: bool, pub set: [(f32, f32); 5], pub go: [Vec<(f32, f32)>; 5] }
impl Default for Draw { fn default() -> Draw { Draw::from(&PLAYS[0]) } }
impl Draw {
    pub fn from(p: &Play) -> Draw { Draw { name: p.name.into(), run: matches!(p.kind, Kind::Run(_)), hole: if let Kind::Run(h) = p.kind { h } else { 2.0 }, gun: p.gun, set: p.set, go: p.go.map(|g| g.to_vec()) } }
    /// Nobody over the line, on top of someone else, or off the field.
    pub fn tidy(&mut self) {
        let ok = |v: f32, d: f32| if v.is_finite() { v } else { d }; self.hole = ok(self.hole, 0.0).clamp(-10.0, 10.0); let deep = if self.gun { -4.9 } else { -1.45 };
        for i in 0..5 { let (x, y) = self.set[i]; let (mut x, mut y) = (ok(x, 0.0).clamp(-24.5, 24.5), ok(y, -1.0).clamp(-9.0, -0.6)); if x.abs() < 4.4 && y > -2.4 { if y > -1.6 { x = if x < 0.0 { -4.6 } else { 4.6 }; } else { y = -2.4; } } if x.abs() < 1.5 && (y - deep).abs() < 1.4 { x = if x < 0.0 { -1.7 } else { 1.7 }; if !self.gun { y = y.min(-3.2); x = 0.0; } }
            for k in 0..i { let (a, b) = self.set[k]; if (a - x).abs() < 1.5 && (b - y).abs() < 1.2 { x += if x < a { -1.5 } else { 1.5 }; } } self.set[i] = (x.clamp(-24.5, 24.5), y);
            let (x, y) = self.set[i]; self.go[i].truncate(8); for q in &mut self.go[i] { *q = (ok(q.0, 0.0).clamp(-25.5 - x, 25.5 - x), ok(q.1, 0.0).clamp(-6.0 - y, 45.0)); } }
        self.name = self.name.chars().filter(|c| !c.is_control()).take(18).collect(); if self.name.trim().is_empty() { self.name = "My Play".into(); }
    }
    fn play(&self) -> &'static Play { let mut d = self.clone(); d.tidy(); let [a, b, c, e, f] = d.go.map(|g| -> &'static [(f32, f32)] { Box::leak(g.into_boxed_slice()) }); Box::leak(Box::new(Play { name: Box::leak(d.name.into_boxed_str()), kind: if d.run { Kind::Run(d.hole) } else { Kind::Pass }, gun: d.gun, set: d.set, go: if d.run { [&[], &[], &[], &[], &[]] } else { [a, b, c, e, f] } })) }
}
static MADE: std::sync::RwLock<Vec<(Draw, &'static Play)>> = std::sync::RwLock::new(vec![]);
/// Where the codes of his own plays begin.
pub const OWN: usize = 200;
/// Puts his own plays in the book. One that hasn't changed stays the same one.
pub fn learn(l: &[Draw]) { let mut m = MADE.write().unwrap(); let new = l.iter().map(|d| m.iter().find(|x| x.0 == *d).map(|x| (d.clone(), x.1)).unwrap_or_else(|| (d.clone(), d.play()))).collect(); *m = new; }
/// The play with this code: from the book, one of his own, or a kick.
pub fn coded(k: usize) -> &'static Play { static P: [Play; 61] = PLAYS; match k { 100 => { static K: Play = PUNT; &K } 101 => { static K: Play = KICK; &K } k if k >= OWN => MADE.read().unwrap().get(k - OWN).map_or(&P[0], |x| x.1), k => &P[k.min(P.len() - 1)] } }
pub const PUNT: Play = Play { name: "Punt", kind: Kind::Punt, gun: true, set: SPREAD, go: [&[], &[], &[], &[], &[]] };
pub const KICK: Play = Play { name: "Field Goal", kind: Kind::Kick, gun: true, set: [(-5.2, -0.6), (5.2, -0.6), (-6.4, -1.4), (4.0, -0.6), (6.4, -1.4)], go: [&[], &[], &[], &[], &[]] };
#[derive(Clone, Copy, PartialEq, Debug, serde::Serialize, serde::Deserialize)]
pub enum Cover { Two, Three, Man, Blitz, Goal, Four, Under, Nickel }
pub const COVERS: [(&str, &str, Cover); 8] = [("Cover 2", "Two deep, safe against the deep ball", Cover::Two), ("Cover 3", "Three deep, balanced", Cover::Three), ("Man", "Everyone takes a man", Cover::Man), ("Blitz", "Send the house at the quarterback", Cover::Blitz), ("Goal Line", "Stack the box and stop the run", Cover::Goal), ("Cover 4", "Four deep, nothing over the top", Cover::Four), ("2 Man Under", "Man to man with two safeties behind it", Cover::Under), ("Corner Blitz", "The slot corner comes off the edge", Cover::Nickel)];
/// How good he is at things, 0 to 1, and his top speed in metres a second.
#[derive(Clone, Copy, Debug)]
pub struct Skill { pub top: f32, pub quick: f32, pub strong: f32, pub arm: f32, pub hands: f32, pub cover: f32, pub tackle: f32, pub power: f32, pub elude: f32 }
impl Skill {
    /// Better or worse at everything, for how hard the game is.
    pub fn lift(&mut self, d: f32) { self.top += d * 2.6; for (v, k) in [(&mut self.quick, 0.7), (&mut self.strong, 0.8), (&mut self.arm, 1.0), (&mut self.hands, 0.8), (&mut self.cover, 1.0), (&mut self.tackle, 1.0), (&mut self.power, 0.7), (&mut self.elude, 1.0)] { *v = (*v + d * k).clamp(0.05, 0.995); } }
    /// Straight from his ratings.
    pub fn of(p: &Player) -> Skill {
        let Some(v) = (p.rates.len() >= 34).then(|| |n: &str| p.rate(n).unwrap_or(30) as f32) else { return Skill::guess(p) };
        let k = |x: f32| (0.30 + x * 0.0068).clamp(0.40, 0.99); let line = matches!(p.pos.as_str(), "LT" | "LG" | "C" | "RG" | "RT");
        Skill { top: 9.3 + (v("SPD") - 92.0) * if v("SPD") > 78.0 { 0.088 } else { 0.080 } - if v("SPD") > 78.0 { 0.0 } else { 0.112 }, quick: ((v("ACC") + v("AGI")) * 0.5 * 0.0125 - 0.24).clamp(0.45, 0.99), strong: (0.24 + (v("STR") + if line { (v("PBK") + v("RBK")) * 0.5 } else { v("BSH").max(v("RBK")) }) * 0.0039).min(0.99), arm: k((v("SAC") + v("MAC") + v("DAC")) / 3.0), hands: k(v("CTH")), cover: k(v("MCV").max(v("ZCV"))), tackle: k(v("TAK")), power: (0.15 + v("POW").max(v("TRK")) * 0.0055 + p.pounds as f32 / 1100.0).min(0.99), elude: k((v("JKM") + v("SPM") + v("BTK")) / 3.0) }
    }
    /// For a man without ratings: from his position, size, draft pick and place on the depth chart.
    fn guess(p: &Player) -> Skill {
        let t = (0.95 - (p.pick as f32 / 260.0).min(1.0) * 0.16 - (p.depth.max(1) - 1).min(3) as f32 * 0.05 + (p.years as f32).min(6.0) * 0.008).clamp(0.55, 0.99);
        let (top, weight) = match p.pos.as_str() { "WR" => (9.35, 198.0), "CB" => (9.3, 193.0), "S" => (9.1, 205.0), "RB" => (9.1, 212.0), "TE" => (8.5, 250.0), "LB" => (8.5, 236.0), "DE" => (8.1, 264.0), "QB" => (7.9, 220.0), "DT" => (6.9, 308.0), "K" | "P" => (6.9, 200.0), _ => (6.4, 312.0) };
        let q = |on: &[&str]| if on.contains(&p.pos.as_str()) { t } else { t * 0.62 };
        Skill { top: top + (t - 0.82) * 2.2 - (p.pounds as f32 - weight) * 0.006, quick: q(&["WR", "CB", "RB", "S"]).max(0.6), strong: (0.45 + p.pounds as f32 / 640.0 + (t - 0.8) * 0.6).min(1.0), arm: q(&["QB"]), hands: q(&["WR", "TE", "RB"]), cover: q(&["CB", "S", "LB"]), tackle: q(&["LB", "S", "CB", "DE", "DT"]), power: (q(&["LB", "S", "DE", "DT", "RB"]) * 0.7 + p.pounds as f32 / 900.0).min(1.0), elude: q(&["RB", "WR"]) }
    }
}
