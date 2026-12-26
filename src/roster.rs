//! Everyone on every team, from assets/rosters.txt, and what each of them wears.
use crate::look::*;
use std::sync::{OnceLock, RwLock};
#[derive(Clone, PartialEq, Debug, serde::Serialize, serde::Deserialize)]
pub struct Player { pub team: usize, pub pos: String, /** 1 starts. */ pub depth: u32, pub num: u32, pub first: String, pub last: String, pub inches: u32, pub pounds: u32, pub years: u32, pub pick: u32, /** Skin tone from his team photo, or empty. */ pub tone: String, /** Out of 99, and each of his ratings in the order of RATES; both empty for a man without any. */ pub ovr: u32, pub rates: Vec<u8>, /** Dressed by hand. */ #[serde(default)] pub own: Option<Look> }
/// What a man on the rosters is rated on: everything a career player is, then blocking and kicking.
pub const RATES: [(&str, &str); 4] = [("PBK", "Pass blocking"), ("RBK", "Run blocking"), ("KPW", "Kick power"), ("KAC", "Kick accuracy")];
static NOW: RwLock<Option<&'static [&'static [Player]]>> = RwLock::new(None);
/// Everyone on the teams as they are now.
pub fn everyone() -> &'static [&'static [Player]] { if let Some(l) = *NOW.read().unwrap() { return l; } put(stock().to_vec()); everyone() }
pub fn put(l: Vec<&'static [Player]>) { *NOW.write().unwrap() = Some(l.leak()); }
/// The men of every team that comes with the game, best first.
pub fn stock() -> &'static [&'static [Player]] { static S: [OnceLock<Vec<&'static [Player]>>; 2] = [const { OnceLock::new() }; 2]; S[crate::teams::college() as usize].get_or_init(|| base().iter().chain(more()).map(|l| ranked(l.clone())).collect()) }
/// Best first, and kept for good. The same list twice is kept once.
pub fn ranked(mut l: Vec<Player>) -> &'static [Player] { static K: RwLock<Vec<&'static [Player]>> = RwLock::new(vec![]); l.sort_by_key(|p| std::cmp::Reverse(p.ovr)); let mut k = K.write().unwrap(); if let Some(o) = k.iter().find(|o| **o == l) { return o; } let l: &'static [Player] = l.leak(); k.push(l); if k.len() > 400 { k.drain(..200); } l }
pub fn base() -> &'static [Vec<Player>] {
    if !crate::teams::college() { return pro(); } static C: OnceLock<Vec<Vec<Player>>> = OnceLock::new();
    // Students: made-up names, first to fourth year, on teams as deep as the pro team that ranks where theirs does.
    C.get_or_init(|| { let rank = |t: &[crate::teams::Team]| { let mut l: Vec<usize> = (0..32).collect(); l.sort_by(|a, b| t[*b].rate.total_cmp(&t[*a].rate)); l }; let (a, b) = (rank(crate::teams::base()), rank(crate::teams::pro())); let mut o = vec![vec![]; 32];
        for k in 0..32 { o[a[k]] = pro()[b[k]].iter().enumerate().map(|(i, p)| { let seed = 7_001 + a[k] as u32 * 977 + i as u32 * 131; let (first, last) = crate::league::named(seed); let mut p = Player { team: a[k], first, last, tone: String::new(), years: (seed / 7 + p.depth.min(1) + (p.years > 3) as u32) % 4, pick: 0, pounds: (p.pounds as f32 * 0.965) as u32, ..p.clone() }; if !p.rates.is_empty() { let v = p.ovr.saturating_sub(4).max(45); crate::league::set_ovr(&mut p, v); } p }).collect(); } o })
}
/// Who plays for the teams beyond the 32: students too, the high schools' younger, lighter and not as good.
pub fn more() -> &'static [Vec<Player>] { static M: OnceLock<Vec<Vec<Player>>> = OnceLock::new(); if !crate::teams::college() { return &[]; }
    M.get_or_init(|| crate::teams::more().iter().enumerate().map(|(k, t)| { let near = (0..32).min_by_key(|i| ((crate::teams::pro()[*i].rate - t.rate).abs() * 10.0) as usize * 32 + (i + k * 5) % 32).unwrap(); let high = t.kind == 2; let less = ((86.0 - t.rate) * 0.45).max(0.0) as u32 + if high { 15 } else { 3 };
        pro()[near].iter().enumerate().map(|(i, p)| { let seed = 90_001 + k as u32 * 977 + i as u32 * 131; let (first, last) = crate::league::named(seed); let mut p = Player { team: 32 + k, first, last, tone: String::new(), years: (seed / 7 + p.depth.min(1) + (p.years > 3) as u32) % 4, pick: 0, pounds: (p.pounds as f32 * if high { 0.87 } else { 0.965 }) as u32, inches: p.inches - high as u32, ..p.clone() }; if !p.rates.is_empty() { let v = p.ovr.saturating_sub(less).max(40); crate::league::set_ovr(&mut p, v); } p }).collect() }).collect()) }
/// The men a team that comes with the game has.
pub fn known(i: usize) -> &'static [Player] { base().get(i).or_else(|| more().get(i.wrapping_sub(32))).map_or(&[], |l| l) }
/// "Rookie" or "Year 3" for a pro, and what year of school he is in for a student.
pub fn year(p: &Player) -> String { if crate::teams::college() { ["Freshman", "Sophomore", "Junior", "Senior"][p.years.min(3) as usize].into() } else if p.years == 0 { "Rookie".into() } else { format!("Year {}", p.years + 1) } }
pub fn pro() -> &'static [Vec<Player>] {
    static L: OnceLock<Vec<Vec<Player>>> = OnceLock::new();
    L.get_or_init(|| { let mut o = vec![vec![]; 32]; for l in include_str!("../assets/rosters.txt").lines().filter(|l| !l.starts_with('#')) { let f: Vec<&str> = l.split('|').collect(); let n = |i: usize| f[i].parse().unwrap_or(0); let Some(t) = crate::teams::pro().iter().position(|t| t.ab == f[0]) else { continue }; o[t].push(Player { team: t, pos: f[1].into(), depth: n(2), num: n(3), first: f[4].into(), last: f[5].into(), inches: n(6), pounds: n(7), years: n(8), pick: n(9), tone: f.get(10).copied().unwrap_or("").into(), ovr: f.get(11).and_then(|x| x.parse().ok()).unwrap_or(0), rates: f.get(12).map_or(vec![], |x| x.split(' ').filter_map(|v| v.parse().ok()).collect()), own: None }); } o })
}
/// The best at a position, `k` of them down.
pub fn at(team: usize, pos: &str, k: usize) -> Option<&'static Player> { everyone()[team].iter().filter(|p| p.pos == pos).nth(k) }
impl Player {
    pub fn rate(&self, n: &str) -> Option<u8> { let i = crate::career::STATS.iter().chain(&RATES).position(|x| x.0 == n)?; self.rates.get(i).copied() }
    /// The ones that matter most where he plays.
    pub fn best(&self) -> [&'static str; 10] { match self.pos.as_str() {
        "QB" => ["THP", "SAC", "MAC", "DAC", "TUP", "AWR", "SPD", "ACC", "AGI", "STR"], "RB" => ["SPD", "ACC", "AGI", "CAR", "BTK", "TRK", "JKM", "SPM", "SFA", "CTH"],
        "WR" => ["SPD", "ACC", "AGI", "CTH", "SPC", "RTE", "RLS", "JKM", "JMP", "AWR"], "TE" => ["SPD", "ACC", "CTH", "SPC", "RTE", "RBK", "PBK", "STR", "BTK", "AWR"],
        "CB" => ["SPD", "ACC", "AGI", "COD", "MCV", "ZCV", "JMP", "TAK", "PUR", "AWR"], "S" => ["SPD", "ACC", "ZCV", "MCV", "TAK", "POW", "PUR", "JMP", "AGI", "AWR"], "LB" => ["SPD", "ACC", "TAK", "POW", "PUR", "BSH", "ZCV", "MCV", "STR", "AWR"],
        "DE" | "DT" => ["SPD", "ACC", "STR", "BSH", "TAK", "POW", "PUR", "AGI", "JMP", "AWR"], "K" | "P" => ["KPW", "KAC", "AWR", "SPD", "ACC", "AGI", "STR", "JMP", "STA", "INJ"], _ => ["PBK", "RBK", "STR", "AWR", "AGI", "ACC", "SPD", "STA", "INJ", "JMP"] } }
    fn dice(&self, k: u32) -> u32 { let mut h = 2166136261u32 ^ k.wrapping_mul(0x9E3779B1); for b in self.first.bytes().chain(self.last.bytes()) { h = (h ^ b as u32).wrapping_mul(16777619); } h ^= h >> 15; h = h.wrapping_mul(0x2C1B3C6D); h ^ (h >> 13) }
    /// Drip. The real rosters say nothing about it, so it is made up, but it is the same every time.
    pub fn look(&self) -> Look {
        if let Some(l) = &self.own { return Look { first: self.first.clone(), last: self.last.clone(), num: self.num, height: self.inches, weight: self.pounds, ..l.clone() }; }
        let r = |k: u32, l: &[usize]| l[self.dice(k) as usize % l.len()]; let p = self.pos.as_str();
        let line = matches!(p, "LT" | "LG" | "C" | "RG" | "RT" | "DT" | "LS"); let skill = matches!(p, "WR" | "CB" | "S" | "RB"); let kick = matches!(p, "K" | "P" | "LS"); let qb = p == "QB";
        let skin = r(4, &[0, 1, 2, 3, 4, 5, 5, 6, 6, 7]); let pale = crate::teams::hex(if self.tone.is_empty() { crate::look::SKIN[skin] } else { &self.tone }).iter().sum::<f32>() > 1.75; let hair = if pale { r(1, &[1, 1, 0, 6, 7, 17, 19, 19, 20, 20, 21, 22, 22, 23, 23, 24, 24]) } else { r(1, &[1, 1, 1, 0, 2, 2, 3, 3, 4, 5, 7, 10, 11, 12, 16, 19, 20]) }; let mouth = if qb || kick { r(2, &[0, 0, 1]) } else { r(2, &[1, 2, 3, 4, 5, 6, 7, 8, 10, 9, 11, 12, 1]) };
        let body = match p { "LT" | "LG" | "C" | "RG" | "RT" | "DT" => 4, "WR" | "CB" => r(3, &[1, 1, 0, 2, 3]), "RB" | "LB" | "DE" => r(3, &[3, 3, 2]), "S" | "TE" => r(3, &[2, 3, 2]), _ => r(3, &[2, 1]) };
        Look { first: self.first.clone(), last: self.last.clone(), num: self.num, tone: self.tone.clone(), skin, height: self.inches, weight: self.pounds, body, visor: if skill || p == "LB" || p == "DE" { r(5, &[0, 1, 2, 2, 3, 7, 0, 5]) } else { r(5, &[0, 0, 0, 1]) },
            mouth, hang: mouth > 0 && r(6, &[0, 1, 0, 1, 1]) == 1, sleeves: if qb { r(7, &[0, 2, 0, 3]) } else { r(7, &[0, 1, 2, 3, 3]) }, sleeve_col: r(8, &[1, 2, 0, 1, 2]), gloves: if qb || kick { 0 } else { r(9, &[1, 2, 0, 0, 1]) }, bare: qb || kick, glove_kind: if line { r(20, &[6, 6, 1]) } else { r(20, &[1, 2, 3, 4, 5, 7, 1]) }, glove_col2: r(21, &[0, 1, 2, 0]), sleeve_kind: r(22, &[0, 1, 2, 3, 4, 5, 6, 7, 0, 0, 1, 2, 8, 9, 10, 12, 0]), sleeve_col2: r(23, &[0, 0, 2, 1]), bands: if line { r(10, &[0, 3]) } else { r(10, &[0, 1, 2, 3, 3]) }, band_col: r(11, &[1, 2, 0, 1]), towel: if skill || qb { r(12, &[1, 1, 0, 2]) } else { r(12, &[0, 0, 1]) }, no_towel: r(13, &[0, 1]) == 1 && !skill,
            hair, hair_col: if pale { r(14, &[0, 0, 1, 1, 1, 2, 3]) } else { r(14, &[0, 0, 0, 0, 0, 0, 1, 2]) }, cleats: r(15, &[1, 2, 0, 1, 0]), socks: r(16, &[0, 0, 0, 1]), black: r(17, &[0, 1, 1]) == 1, tights: r(18, &[0, 0, 1, 2]), no_helmet: false, helmet: crate::helm::usual(p, self.dice(30)).0, mask: crate::helm::usual(p, self.dice(30)).1,
            knee: if line { r(24, &[0, 3, 3]) } else if qb { r(24, &[0, 0, 1]) } else if kick || skill { 0 } else { r(24, &[0, 0, 0, 1, 2]) }, elbow: if line { r(25, &[0, 0, 1, 2, 3]) } else if qb || kick { 0 } else { r(25, &[0, 0, 0, 0, 0, 1, 2]) }, brace: if line { 0 } else { r(26, &[1, 0, 2]) }, brace_col: r(27, &[2, 2, 0]), boot: if line { r(31, &[2, 3, 3, 4, 0]) } else if kick { 0 } else if qb { r(31, &[0, 1, 5]) } else { r(31, &[0, 0, 1, 1, 2, 4, 4, 5, 6, 7, 8, 9]) }, calf: r(32, &[0, 0, 0, 12, 13, 13, 14, 12, 2, 4, 8, 6]), ink: if kick { 0 } else { r(33, &[0, 0, 0, 1, 2, 3, 7, 7, 8, 9, 10, 11, 6]) }, boot_col2: 0, neck: if kick || qb { 0 } else if line { r(34, &[0, 0, 0, 0, 4]) } else { r(34, &[0, 0, 0, 0, 0, 0, 1, 2, 3, 4, 5]) }, neck_col: r(35, &[2, 2, 2, 1, 0]), wrap: r(36, &[0, 1, 2, 0]), wrap_col: 0, wrist: if qb { 3 } else { r(37, &[0, 0, 1, 1, 2, 4, 5]) }, wrist_on: if qb { 1 } else { r(38, &[3, 3, 1, 2]) }, wrist_col: if qb { 2 } else { r(39, &[1, 1, 2, 0]) } }
    }
}
