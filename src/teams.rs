//! The 32 teams, what they wear and where they play. All of it is read from assets/teams.txt.
use std::sync::{atomic::{AtomicU32, Ordering::Relaxed}, OnceLock, RwLock};
pub type Rgb = [f32; 3];
#[derive(Clone, Copy, PartialEq, Debug)] pub enum Roof { Open, Dome, Glass, Ring, Canopy }
#[derive(Clone, Copy, PartialEq, Debug)] pub enum Board { Ends, Corner, Hung, Halo }
#[derive(Clone, Copy, Debug)] pub struct Kit { pub jersey: Rgb, pub num: Rgb, pub edge: Rgb, pub sleeve: [Rgb; 2], pub pants: Rgb, pub stripe: Rgb, pub socks: Rgb, /** How the stripes on his sleeves and pants are cut: see SLEEVES and LEGS. */ pub cut: [usize; 2] }
#[derive(Clone)] pub struct Team { pub ab: String, pub city: String, pub name: String, pub conf: usize, pub div: usize, pub shell: Rgb, pub band: Option<Rgb>, pub mask: Rgb, pub home: Kit, pub away: Kit, pub flip: bool, pub place: String, pub roof: Roof, pub board: Board, pub turf: bool, pub decks: usize, pub seats: Rgb, pub rate: f32, /** Pictures of his own for a team someone made: everywhere, helmet, midfield. */ pub pics: [Option<&'static [u8]>; 3], /** Whose logo it has without pictures, and whose stadium it is built like. */ pub mark: usize, pub like: usize, /** Made by him. */ pub own: bool }
pub const SLEEVES: [&str; 6] = ["Two bands", "Blocks", "Three bands", "One wide", "Dipped", "None"];
pub const LEGS: [&str; 6] = ["Single", "Five stripe", "Seven stripe", "Double", "Piped", "None"];
/// The cut each of the 32 wears: sleeves, pants.
fn cut(ab: &str) -> [usize; 2] { match ab { "TEN" => [1, 1], "MIA" => [3, 2], "BUF" => [2, 1], "NE" => [3, 1], "NYR" => [0, 1], "KC" => [2, 1], "GB" => [1, 1], "WAS" => [2, 1], "HOU" => [3, 4], "DET" => [0, 1], "CHI" => [2, 2], "DEN" => [4, 2], "TB" => [0, 2], "LAX" => [3, 2], "CIN" => [5, 2], "CLE" => [1, 1], "DAL" => [1, 1], "IND" => [2, 3], "NYM" => [0, 3], "SF" => [2, 1], "SEA" => [4, 4], "CAR" => [3, 4], "LA" => [4, 4], "ARI" => [3, 4], "MIN" => [4, 4], "ATL" => [4, 0], "PIT" => [2, 0], _ => [0, 0] } }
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
pub fn hex(s: &str) -> Rgb { let v = u32::from_str_radix(s, 16).unwrap_or(0xFF00FF); [16, 8, 0].map(|b| ((v >> b) & 255) as f32 / 255.0) }
static NOW: RwLock<Option<&'static [Team]>> = RwLock::new(None); static TURN: AtomicU32 = AtomicU32::new(0);
/// The league as it is now, with any teams he made in their spots.
pub fn all() -> &'static [Team] { if let Some(l) = *NOW.read().unwrap() { l } else { base() } }
/// Changes the league. The old list is still being read somewhere, so it stays.
pub fn put(l: Vec<Team>) { *NOW.write().unwrap() = Some(l.leak()); TURN.fetch_add(1, Relaxed); }
/// Goes up whenever a team changes, so pictures and stadiums made from the old one are thrown out.
pub fn turn() -> u32 { TURN.load(Relaxed) }
/// The 32 as they come.
pub fn base() -> &'static [Team] {
    static L: OnceLock<Vec<Team>> = OnceLock::new();
    L.get_or_init(|| include_str!("../assets/teams.txt").lines().filter(|l| !l.starts_with('#') && !l.is_empty()).enumerate().map(|(at, l)| {
        let f: Vec<&str> = l.split('|').collect(); assert_eq!(f.len(), 30, "{l}");
        let (c, d) = f[3].split_once(' ').unwrap();
        let home = Kit { jersey: hex(f[7]), num: hex(f[8]), edge: hex(f[9]), sleeve: [hex(f[10]), hex(f[11])], pants: hex(f[12]), stripe: hex(f[13]), socks: hex(f[14]), cut: cut(f[0]) };
        let away = Kit { jersey: hex("F4F5F6"), num: hex(f[15]), edge: hex(f[16]), sleeve: [hex(f[17]), hex(f[18])], pants: hex(f[19]), stripe: hex(f[20]), socks: hex(f[21]), cut: cut(f[0]) };
        Team { ab: f[0].into(), city: f[1].into(), name: f[2].into(), conf: (c == "National") as usize, div: DIVS.iter().position(|x| *x == d).unwrap(), shell: hex(f[4]), band: (f[5] != "-").then(|| hex(f[5])), mask: hex(f[6]), home, away, flip: f[22] == "y", place: f[23].into(),
            roof: match f[24] { "dome" => Roof::Dome, "glass" => Roof::Glass, "ring" => Roof::Ring, "canopy" => Roof::Canopy, _ => Roof::Open }, board: match f[25] { "corner" => Board::Corner, "hung" => Board::Hung, "halo" => Board::Halo, _ => Board::Ends }, turf: f[26] == "turf", decks: f[27].parse().unwrap(), seats: hex(f[28]), rate: f[29].parse().unwrap(), pics: [None; 3], mark: at, like: at, own: false }
    }).collect())
}
pub fn by(ab: &str) -> usize { base().iter().position(|t| t.ab == ab).unwrap_or(0) }
impl Team {
    pub fn full(&self) -> String { format!("{} {}", self.city, self.name) }
    /// The color people think of first, bright enough to see on black.
    pub fn main(&self) -> Rgb { let c = self.home.jersey; if c.iter().cloned().fold(0.0, f32::max) > 0.42 { c } else if let Some(b) = [self.home.num, self.home.sleeve[0], self.home.edge, self.shell].into_iter().find(|c| c.iter().cloned().fold(0.0, f32::max) > 0.55 && c.iter().sum::<f32>() < 2.6) { b } else { c.map(|x| (x * 1.7 + 0.08).min(1.0)) } }
    pub fn second(&self) -> Rgb { let m = self.main(); [self.home.sleeve[0], self.home.sleeve[1], self.home.edge, self.home.num].into_iter().find(|c| c.iter().zip(m).map(|(a, b)| (a - b).abs()).sum::<f32>() > 0.6).unwrap_or([1.0; 3]) }
}
/// `spot` is 0 for menus and scores, 1 for the helmet, 2 for midfield.
pub fn logo(i: usize, spot: usize) -> &'static [u8] {
    let t = &all()[i]; if let Some(p) = t.pics[spot] { return p; }
    macro_rules! l { ($($a:literal)*) => { match base()[t.mark].ab.as_str() { $($a => include_bytes!(concat!("../assets/logos/", $a, ".png")),)* _ => &[] } } }
    l!("ARI" "ATL" "BAL" "BUF" "CAR" "CHI" "CIN" "CLE" "DAL" "DEN" "DET" "GB" "HOU" "IND" "JAX" "KC" "LA" "LAX" "LV" "MIA" "MIN" "NE" "NO" "NYM" "NYR" "PHI" "PIT" "SEA" "SF" "TB" "TEN" "WAS")
}
