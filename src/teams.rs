//! The 32 teams, what they wear and where they play. All of it is read from assets/teams.txt.
use std::sync::OnceLock;
pub type Rgb = [f32; 3];
#[derive(Clone, Copy, PartialEq, Debug)] pub enum Roof { Open, Dome, Glass, Ring, Canopy }
#[derive(Clone, Copy, PartialEq, Debug)] pub enum Board { Ends, Corner, Hung, Halo }
#[derive(Clone, Copy, Debug)] pub struct Kit { pub jersey: Rgb, pub num: Rgb, pub edge: Rgb, pub sleeve: [Rgb; 2], pub pants: Rgb, pub stripe: Rgb, pub socks: Rgb }
pub struct Team { pub ab: String, pub city: String, pub name: String, pub conf: usize, pub div: usize, pub shell: Rgb, pub band: Option<Rgb>, pub mask: Rgb, pub home: Kit, pub away: Kit, pub flip: bool, pub place: String, pub roof: Roof, pub board: Board, pub turf: bool, pub decks: usize, pub seats: Rgb, pub rate: f32 }
pub const DIVS: [&str; 4] = ["East", "North", "South", "West"];
pub fn hex(s: &str) -> Rgb { let v = u32::from_str_radix(s, 16).unwrap_or(0xFF00FF); [16, 8, 0].map(|b| ((v >> b) & 255) as f32 / 255.0) }
pub fn all() -> &'static [Team] {
    static L: OnceLock<Vec<Team>> = OnceLock::new();
    L.get_or_init(|| include_str!("../assets/teams.txt").lines().filter(|l| !l.starts_with('#') && !l.is_empty()).map(|l| {
        let f: Vec<&str> = l.split('|').collect(); assert_eq!(f.len(), 30, "{l}");
        let (c, d) = f[3].split_once(' ').unwrap();
        let home = Kit { jersey: hex(f[7]), num: hex(f[8]), edge: hex(f[9]), sleeve: [hex(f[10]), hex(f[11])], pants: hex(f[12]), stripe: hex(f[13]), socks: hex(f[14]) };
        let away = Kit { jersey: hex("F4F5F6"), num: hex(f[15]), edge: hex(f[16]), sleeve: [hex(f[17]), hex(f[18])], pants: hex(f[19]), stripe: hex(f[20]), socks: hex(f[21]) };
        Team { ab: f[0].into(), city: f[1].into(), name: f[2].into(), conf: (c == "National") as usize, div: DIVS.iter().position(|x| *x == d).unwrap(), shell: hex(f[4]), band: (f[5] != "-").then(|| hex(f[5])), mask: hex(f[6]), home, away, flip: f[22] == "y", place: f[23].into(),
            roof: match f[24] { "dome" => Roof::Dome, "glass" => Roof::Glass, "ring" => Roof::Ring, "canopy" => Roof::Canopy, _ => Roof::Open }, board: match f[25] { "corner" => Board::Corner, "hung" => Board::Hung, "halo" => Board::Halo, _ => Board::Ends }, turf: f[26] == "turf", decks: f[27].parse().unwrap(), seats: hex(f[28]), rate: f[29].parse().unwrap() }
    }).collect())
}
pub fn by(ab: &str) -> usize { all().iter().position(|t| t.ab == ab).unwrap_or(0) }
impl Team {
    pub fn full(&self) -> String { format!("{} {}", self.city, self.name) }
    /// The color people think of first, bright enough to see on black.
    pub fn main(&self) -> Rgb { let c = self.home.jersey; if c.iter().cloned().fold(0.0, f32::max) > 0.42 { c } else if let Some(b) = [self.home.num, self.home.sleeve[0], self.home.edge, self.shell].into_iter().find(|c| c.iter().cloned().fold(0.0, f32::max) > 0.55 && c.iter().sum::<f32>() < 2.6) { b } else { c.map(|x| (x * 1.7 + 0.08).min(1.0)) } }
    pub fn second(&self) -> Rgb { let m = self.main(); [self.home.sleeve[0], self.home.sleeve[1], self.home.edge, self.home.num].into_iter().find(|c| c.iter().zip(m).map(|(a, b)| (a - b).abs()).sum::<f32>() > 0.6).unwrap_or([1.0; 3]) }
}
pub fn logo(i: usize) -> &'static [u8] {
    macro_rules! l { ($($a:literal)*) => { match all()[i].ab.as_str() { $($a => include_bytes!(concat!("../assets/logos/", $a, ".png")),)* _ => &[] } } }
    l!("ARI" "ATL" "BAL" "BUF" "CAR" "CHI" "CIN" "CLE" "DAL" "DEN" "DET" "GB" "HOU" "IND" "JAX" "KC" "LA" "LAX" "LV" "MIA" "MIN" "NE" "NO" "NYM" "NYR" "PHI" "PIT" "SEA" "SF" "TB" "TEN" "WAS")
}
