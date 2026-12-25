//! The 32 teams, what they wear and where they play. All of it is read from assets/teams.txt.
use std::sync::{atomic::{AtomicU32, AtomicU8, Ordering::Relaxed}, OnceLock, RwLock};
pub type Rgb = [f32; 3];
#[derive(Clone, Copy, PartialEq, Debug)] pub enum Roof { Open, Dome, Glass, Ring, Canopy }
#[derive(Clone, Copy, PartialEq, Debug)] pub enum Board { Ends, Corner, Hung, Halo }
#[derive(Clone, Copy, Debug)] pub struct Kit { pub jersey: Rgb, pub num: Rgb, pub edge: Rgb, pub sleeve: [Rgb; 2], pub pants: Rgb, pub stripe: Rgb, pub socks: Rgb, /** How the stripes on his sleeves and pants are cut: see SLEEVES and LEGS. */ pub cut: [usize; 2], /** The pattern in the cloth of his jersey: see WEAVES. */ pub weave: usize }
/// One whole outfit, with the helmet that goes with it.
#[derive(Clone, Copy, Debug)] pub struct Worn { pub kit: Kit, pub shell: Rgb, pub band: Option<Rgb>, pub mask: Rgb }
/// Every outfit a team has.
pub const KITS: [&str; 6] = ["Home", "Away", "Alternate", "Rivalry", "Color Rush", "Whiteout"];
pub const WEAVES: [&str; 9] = ["Plain", "Pinstripe", "Waves", "Camo", "Fade", "Chevrons", "Honeycomb", "Ice", "Claws"];
#[derive(Clone)] pub struct Team { pub ab: String, pub city: String, pub name: String, pub conf: usize, pub div: usize, pub shell: Rgb, pub band: Option<Rgb>, pub mask: Rgb, pub home: Kit, pub away: Kit, /** The other outfits, from Alternate on. */ pub more: [Worn; 4], pub flip: bool, pub place: String, pub roof: Roof, pub board: Board, pub turf: bool, pub decks: usize, pub seats: Rgb, pub rate: f32, /** Pictures of his own for a team someone made: everywhere, helmet, midfield. */ pub pics: [Option<&'static [u8]>; 3], /** Whose logo it has without pictures, and whose stadium it is built like. */ pub mark: usize, pub like: usize, /** Whose stadium that is: what `places` knows it by. */ pub site: String, /** Which drawing of a college logo goes in each of the three spots: 0 the plain one, 1 the one for dark colors. */ pub art: [usize; 3], /** Made by him. */ pub own: bool, /** 0 one of the 32, 1 another college, 2 a high school. */ pub kind: u8 }
pub const SLEEVES: [&str; 6] = ["Two bands", "Blocks", "Three bands", "One wide", "Dipped", "None"];
pub const LEGS: [&str; 7] = ["Single", "Five stripe", "Seven stripe", "Double", "Piped", "None", "Classic"];
fn apart(a: Rgb, b: Rgb) -> f32 { a.iter().zip(b).map(|(a, b)| (a - b).abs()).sum() }
impl Kit {
    /// The second colour of a stripe, and the thin one between: always ones that show.
    pub fn trim(&self) -> [Rgb; 2] {
        let all = [self.sleeve[0], self.sleeve[1], self.edge, self.num, self.jersey, self.socks, [1.0; 3], [0.06; 3]];
        let two = *all.iter().find(|c| apart(**c, self.stripe) > 0.5 && apart(**c, self.pants) > 0.5).unwrap_or(&self.stripe);
        let gap = *[[1.0; 3], self.pants, [0.06; 3]].iter().find(|c| apart(**c, self.stripe) > 0.5 && apart(**c, two) > 0.5).unwrap_or(&self.pants); [two, gap]
    }
    /// The same for the blocks on the sleeve.
    pub fn block(&self) -> Rgb { *[self.sleeve[1], self.stripe, self.num, self.edge, self.pants, [1.0; 3], [0.06; 3]].iter().find(|c| apart(**c, self.sleeve[0]) > 0.5 && apart(**c, self.jersey) > 0.5).unwrap_or(&self.sleeve[0]) }
}
pub const DIVS: [&str; 4] = ["East", "North", "South", "West"];
/// A color of his own, by its code, kept where the number of one from a list would be: this and the code itself.
pub const OWN: usize = 1 << 24;
/// The color with this code, "#1A2B3C" or short "#1AF", as one of his own.
pub fn code(s: &str) -> Option<usize> { let s = s.trim().trim_start_matches('#'); if !s.is_ascii() { return None; } let s = if s.len() == 3 { s.chars().flat_map(|c| [c, c]).collect() } else { s.to_string() }; if s.len() != 6 || !s.bytes().all(|b| b.is_ascii_hexdigit()) { return None; } usize::from_str_radix(&s, 16).ok().map(|v| v | OWN) }
pub fn own(i: usize) -> Option<Rgb> { (i >= OWN).then(|| hex(&format!("{:06X}", i & 0xFFFFFF))) }
pub fn hex(s: &str) -> Rgb { let v = u32::from_str_radix(s, 16).unwrap_or(0xFF00FF); [16, 8, 0].map(|b| ((v >> b) & 255) as f32 / 255.0) }
static NOW: RwLock<Option<&'static [Team]>> = RwLock::new(None); static TURN: AtomicU32 = AtomicU32::new(0);
/// The league as it is now, with any teams he made in their spots.
pub fn all() -> &'static [Team] { if let Some(l) = *NOW.read().unwrap() { l } else { base() } }
/// Changes the league. The old list is still being read somewhere, so it stays.
pub fn put(l: Vec<Team>) { *NOW.write().unwrap() = Some(l.leak()); TURN.fetch_add(1, Relaxed); }
/// Goes up whenever a team changes, so pictures and stadiums made from the old one are thrown out.
pub fn turn() -> u32 { TURN.load(Relaxed) }
/// Which league is being played: 0 not asked yet, 1 the pros, 2 college.
static LEAGUE: AtomicU8 = AtomicU8::new(0);
pub fn college() -> bool { match LEAGUE.load(Relaxed) { 0 => { let c = std::env::var("FG_COLLEGE").is_ok(); LEAGUE.store(1 + c as u8, Relaxed); c } k => k == 2 } }
/// Changes the league. `league::apply` has to be called after it.
pub fn set_college(c: bool) { LEAGUE.store(1 + c as u8, Relaxed); }
/// The first in the pros, the second in college.
pub fn word<T>(pro: T, col: T) -> T { if college() { col } else { pro } }
/// What four teams that play each other most are called.
pub fn group(conf: usize, div: usize) -> String { if college() { [["SEC East", "SEC Texas", "SEC West", "ACC + Irish"], ["Big Ten East", "Big 12 North", "Big 12 South", "Big Ten West"]][conf][div].into() } else { format!("{} {}", ["American", "National"][conf], DIVS[div]) } }
/// The 32 of this league as they come.
pub fn base() -> &'static [Team] { if college() { static L: OnceLock<Vec<Team>> = OnceLock::new(); L.get_or_init(|| read(include_str!("../assets/college.txt"), true)) } else { pro() } }
pub fn pro() -> &'static [Team] { static L: OnceLock<Vec<Team>> = OnceLock::new(); L.get_or_init(|| read(include_str!("../assets/teams.txt"), false)) }
/// Teams beyond the 32, for exhibitions: with college, more colleges and the high schools.
pub fn more() -> &'static [Team] { if !college() { return &[]; } static L: OnceLock<Vec<Team>> = OnceLock::new(); L.get_or_init(|| { macro_rules! pics { ($($a:literal)* ; $($h:literal)*) => { [$(($a, &include_bytes!(concat!("../assets/more/", $a, "-n.png"))[..], &include_bytes!(concat!("../assets/more/", $a, "-d.png"))[..]),)* $(($h, &include_bytes!(concat!("../assets/more/", $h, "-n.png"))[..], &[][..]),)*] } }
    let l = pics!("UNC" "NCST" "VT" "UVA" "LOU" "PITT" "GT" "DUKE" "SYR" "BC" "WAKE" "STAN" "CAL" "SMU" "UK" "VAN" "MIZ" "IOWA" "IU" "PUR" "MINN" "ILL" "MD" "RUTG" "NU" "UCLA" "WASH" "ARIZ" "ASU" "BAY" "WVU" "CIN" "UCF" "HOU" "KU" "BOIS" "MEM" "TULN" "ARMY" "NAVY" "AF" "APP" "LIB" "JMU" "WSU" "ORST" "SDSU" "FRES" "UNLV" "USF" "UTSA" "ECU" "MRSH" "TOL" "NDSU" "JKST" ; "BUFD" "ALLN" "IMG" "CCHS" "GORM" "BOSC" "MATD" "GRAY" "CHAN" "CORN" "DUNC" "NSHR" "SLC" "DESO" "WLAK" "STA" "AHS" "CHMA" "DLS" "SCAN" "BERG" "DBP" "SJP" "MASS" "EDS" "STX" "HOOV" "THOM" "LAKE" "VALD" "CARR" "KATY");
    let b = base(); let mut t = read(include_str!("../assets/more.txt"), true); for (i, t) in t.iter_mut().enumerate() { let p = l.iter().find(|p| p.0 == t.ab).unwrap(); t.pics = t.art.map(|k| Some(if k == 1 { p.2 } else { p.1 })); let like = i * 7 % 32; t.like = like; t.site = b[like].site.clone(); t.mark = 32 + i; t.kind = if p.2.is_empty() { 2 } else { 1 }; } t }) }
/// Everyone who comes with the game.
pub fn known(i: usize) -> &'static Team { base().get(i).or_else(|| more().get(i.wrapping_sub(32))).unwrap_or(&base()[0]) }
/// How many come with the game. The ones he made follow.
pub fn count() -> usize { 32 + more().len() }
fn read(s: &str, school: bool) -> Vec<Team> {
    s.lines().filter(|l| !l.starts_with('#') && !l.is_empty()).enumerate().map(|(at, l)| {
        let f: Vec<&str> = l.split('|').collect(); assert_eq!(f.len(), if school { 35 } else { 30 }, "{l}"); let cuts = if school { let (a, b) = f[30].split_once(',').unwrap(); [a.parse().unwrap(), b.parse().unwrap()] } else { [0, 6] }; let site = if school { format!("c:{}", f[0]) } else { f[0].to_string() }; let art = if school { let b = f[31].as_bytes(); [0, 1, 2].map(|i| (b[i] == b'd') as usize) } else { [0; 3] };
        let (c, d) = f[3].split_once(' ').unwrap();
        let home = Kit { jersey: hex(f[7]), num: hex(f[8]), edge: hex(f[9]), sleeve: [hex(f[10]), hex(f[11])], pants: hex(f[12]), stripe: hex(f[13]), socks: hex(f[14]), cut: cuts, weave: 0 };
        let away = Kit { jersey: hex("F4F5F6"), num: hex(f[15]), edge: hex(f[16]), sleeve: [hex(f[17]), hex(f[18])], pants: hex(f[19]), stripe: hex(f[20]), socks: hex(f[21]), cut: cuts, weave: 0 };
        Team { ab: f[0].into(), city: f[1].into(), name: f[2].into(), conf: (c == "National") as usize, div: DIVS.iter().position(|x| *x == d).unwrap(), shell: hex(f[4]), band: (f[5] != "-").then(|| hex(f[5])), mask: hex(f[6]), more: extras(if school { f[32..].to_vec() } else { include_str!("../assets/kits.txt").lines().find(|l| l.split('|').next() == Some(f[0])).unwrap().split('|').skip(1).collect() }, &home, hex(f[4]), hex(f[6])), home, away, flip: f[22] == "y", place: f[23].into(),
            roof: match f[24] { "dome" => Roof::Dome, "glass" => Roof::Glass, "ring" => Roof::Ring, "canopy" => Roof::Canopy, _ => Roof::Open }, board: match f[25] { "corner" => Board::Corner, "hung" => Board::Hung, "halo" => Board::Halo, _ => Board::Ends }, turf: f[26] == "turf", decks: f[27].parse().unwrap(), seats: hex(f[28]), rate: f[29].parse().unwrap(), pics: [None; 3], mark: at, like: at, site, art, own: false, kind: 0 }
    }).collect()
}
/// Alternate, rivalry and color rush as written in assets/kits.txt, and everything in white.
fn extras(l: Vec<&str>, home: &Kit, shell: Rgb, mask: Rgb) -> [Worn; 4] {
    let p: Vec<Vec<&str>> = l.iter().map(|x| x.split(' ').collect()).collect(); let n = |s: &str| s.parse::<usize>().unwrap();
    let full = |f: &[&str]| Worn { kit: Kit { jersey: hex(f[0]), num: hex(f[1]), edge: hex(f[2]), sleeve: [hex(f[3]), hex(f[2])], pants: hex(f[4]), stripe: hex(f[5]), socks: hex(f[6]), cut: [n(f[10]), n(f[11])], weave: n(f[12]) }, shell: hex(f[7]), band: (f[8] != "-").then(|| hex(f[8])), mask: hex(f[9]) };
    let r = &p[2]; let rush = Worn { kit: Kit { jersey: hex(r[0]), num: hex(r[1]), edge: hex(r[2]), sleeve: [hex(r[1]), hex(r[2])], pants: hex(r[0]), stripe: hex(r[1]), socks: hex(r[0]), cut: [3, 4], weave: n(r[5]) }, shell: hex(r[3]), band: None, mask: hex(r[4]) };
    [full(&p[0]), full(&p[1]), rush, white(home, shell, mask)]
}
/// White from helmet to socks, with only the numbers in the team's color.
pub fn white(home: &Kit, _: Rgb, mask: Rgb) -> Worn { let w = [0.955, 0.96, 0.965]; let c = *[home.jersey, home.sleeve[0], home.edge].iter().find(|c| apart(**c, w) > 0.9).unwrap_or(&[0.08; 3]); let g = [0.80, 0.82, 0.84]; Worn { kit: Kit { jersey: w, num: c, edge: g, sleeve: [g, w], pants: w, stripe: g, socks: w, cut: [4, 4], weave: 0 }, shell: [1.0; 3], band: None, mask: if mask.iter().sum::<f32>() > 2.6 { c } else { mask } } }
/// Whether two outfits are too close in color to play in.
pub fn clash(teams: [usize; 2], kits: [usize; 2]) -> bool { let j = |k: usize| all()[teams[k]].worn(kits[k]).kit.jersey; apart(j(0), j(1)) < 0.70 }
/// Puts the other team in something that can be told apart from what `keep` wears.
pub fn settle(teams: [usize; 2], mut kits: [usize; 2], keep: usize) -> [usize; 2] { let o = 1 - keep; if clash(teams, kits) { for k in [1, 0, 4, 2] { kits[o] = k; if !clash(teams, kits) { break; } } } kits }
/// What they wear in a league game, away first: most weeks the usual, and now and then something special for the people at home.
pub fn for_week(teams: [usize; 2], week: u32) -> [usize; 2] {
    let [a, h] = teams.map(|t| &all()[t]); let r = (teams[1] as u32 * 7 + week * 5 + week * week) % 20; let near = a.conf == h.conf && a.div == h.div;
    let home = if near && r < 9 { 3 } else if r == 11 || r == 12 { 4 } else if (13..16).contains(&r) { 2 } else if r == 16 { 5 } else { 0 }; settle(teams, [if home == 4 { 4 } else if home == 5 { 0 } else { 1 }, home], 1)
}
/// By its letters. In college a pro team's letters give whoever has the same number.
pub fn by(ab: &str) -> usize { if let Some(k) = more().iter().position(|t| t.ab == ab) { return 32 + k; } base().iter().chain(pro()).position(|t| t.ab == ab).unwrap_or(0) % 32 }
impl Team {
    pub fn worn(&self, k: usize) -> Worn { match k { 0 | 1 => Worn { kit: if k == 0 { self.home } else { self.away }, shell: self.shell, band: self.band, mask: self.mask }, _ => self.more[(k - 2).min(3)] } }
    pub fn full(&self) -> String { format!("{} {}", self.city, self.name) }
    /// The color people think of first, bright enough to see on black.
    pub fn main(&self) -> Rgb { let c = self.home.jersey; if c.iter().cloned().fold(0.0, f32::max) > 0.42 { c } else if let Some(b) = [self.home.num, self.home.sleeve[0], self.home.edge, self.shell].into_iter().find(|c| c.iter().cloned().fold(0.0, f32::max) > 0.55 && c.iter().sum::<f32>() < 2.6) { b } else { c.map(|x| (x * 1.7 + 0.08).min(1.0)) } }
    pub fn second(&self) -> Rgb { let m = self.main(); [self.home.sleeve[0], self.home.sleeve[1], self.home.edge, self.home.num].into_iter().find(|c| c.iter().zip(m).map(|(a, b)| (a - b).abs()).sum::<f32>() > 0.6).unwrap_or([1.0; 3]) }
}
/// `spot` is 0 for menus and scores, 1 for the helmet, 2 for midfield.
pub fn logo(i: usize, spot: usize) -> &'static [u8] {
    let t = &all()[i]; if let Some(p) = t.pics[spot] { return p; }
    let t = known(t.mark); if let Some(p) = t.pics[spot] { return p; }
    if college() { macro_rules! c { ($($a:literal)*) => { match (t.ab.as_str(), t.art[spot]) { $(($a, 0) => include_bytes!(concat!("../assets/college/", $a, "-n.png")), ($a, _) => include_bytes!(concat!("../assets/college/", $a, "-d.png")),)* _ => &[] } } } return c!("UGA" "FLA" "TENN" "SC" "TEX" "OU" "TAMU" "ARK" "ALA" "AUB" "LSU" "MISS" "CLEM" "FSU" "MIA" "ND" "OSU" "MICH" "PSU" "MSU" "ORE" "USC" "WIS" "NEB" "COLO" "UTAH" "KSU" "ISU" "TTU" "OKST" "TCU" "BYU"); }
    macro_rules! l { ($($a:literal)*) => { match t.ab.as_str() { $($a => include_bytes!(concat!("../assets/logos/", $a, ".png")),)* _ => &[] } } }
    l!("ARI" "ATL" "BAL" "BUF" "CAR" "CHI" "CIN" "CLE" "DAL" "DEN" "DET" "GB" "HOU" "IND" "JAX" "KC" "LA" "LAX" "LV" "MIA" "MIN" "NE" "NO" "NYM" "NYR" "PHI" "PIT" "SEA" "SF" "TB" "TEN" "WAS")
}
#[cfg(test)] mod t { use super::*;
    #[test] fn every_outfit_can_be_told_apart() {
        for t in base() { for k in 0..6 { let w = t.worn(k); assert!(apart(w.kit.jersey, w.kit.num) > 0.35, "{} {}: numbers don't show", t.ab, KITS[k]); assert!(w.kit.cut[0] < 6 && w.kit.cut[1] < 7 && w.kit.weave < WEAVES.len()); } }
        let mut seen = [0; 6]; for a in 0..32 { for h in 0..32 { if a == h { continue; } for w in 1..19 { let k = for_week([a, h], w); assert!(!clash([a, h], k), "{} {} {k:?}", base()[a].ab, base()[h].ab); seen[k[1]] += 1; } for x in 0..6 { for y in 0..6 { assert!(!clash([a, h], settle([a, h], [x, y], 1)), "{} {x} {} {y}", base()[a].ab, base()[h].ab); } } } } println!("{seen:?}"); assert!(seen[0] > seen[2] + seen[4] && [2, 3, 4, 5].iter().all(|k| seen[*k] > 0));
    }
}
