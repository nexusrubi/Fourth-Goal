//! A career: a made-up player, his ratings, the draft, seasons, and everyone else's results.
use crate::{look::Look, roster, teams::all};
use serde::{Deserialize, Serialize};
pub const POS: [(&str, &str); 8] = [("QB", "Quarterback"), ("RB", "Running back"), ("WR", "Wide receiver"), ("TE", "Tight end"), ("DE", "Edge rusher"), ("LB", "Linebacker"), ("CB", "Cornerback"), ("S", "Safety")];
/// Every rating: short name, long name.
pub const STATS: [(&str, &str); 30] = [("SPD", "Speed"), ("ACC", "Acceleration"), ("AGI", "Agility"), ("COD", "Change of direction"), ("STR", "Strength"), ("JMP", "Jumping"), ("STA", "Stamina"), ("INJ", "Toughness"), ("AWR", "Awareness"),
    ("THP", "Throw power"), ("SAC", "Short accuracy"), ("MAC", "Medium accuracy"), ("DAC", "Deep accuracy"), ("TUP", "Throw under pressure"),
    ("CAR", "Carrying"), ("BTK", "Break tackle"), ("TRK", "Trucking"), ("JKM", "Juke move"), ("SPM", "Spin move"), ("SFA", "Stiff arm"),
    ("CTH", "Catching"), ("SPC", "Spectacular catch"), ("RTE", "Route running"), ("RLS", "Release"),
    ("TAK", "Tackle"), ("POW", "Hit power"), ("PUR", "Pursuit"), ("BSH", "Block shedding"), ("MCV", "Man coverage"), ("ZCV", "Zone coverage")];
pub const GROUPS: [(&str, std::ops::Range<usize>); 5] = [("Body", 0..9), ("Passing", 9..14), ("Running", 14..20), ("Catching", 20..24), ("Defense", 24..30)];
/// Which ratings count toward each position's overall, and how much.
fn weigh(pos: usize) -> &'static [(&'static str, f32)] { match pos {
    0 => &[("THP", 3.0), ("SAC", 4.0), ("MAC", 4.0), ("DAC", 3.0), ("TUP", 3.0), ("AWR", 4.0), ("SPD", 1.0), ("AGI", 1.0)],
    1 => &[("SPD", 4.0), ("ACC", 3.0), ("AGI", 2.0), ("COD", 2.0), ("CAR", 3.0), ("BTK", 3.0), ("TRK", 2.0), ("JKM", 2.0), ("SFA", 1.0), ("CTH", 1.0), ("AWR", 1.0)],
    2 => &[("SPD", 4.0), ("ACC", 3.0), ("AGI", 2.0), ("CTH", 4.0), ("RTE", 4.0), ("RLS", 2.0), ("SPC", 2.0), ("JMP", 1.0), ("AWR", 1.0)],
    3 => &[("CTH", 4.0), ("RTE", 3.0), ("STR", 3.0), ("SPD", 2.0), ("BTK", 2.0), ("SPC", 2.0), ("RLS", 1.0), ("AWR", 2.0)],
    4 => &[("BSH", 4.0), ("STR", 3.0), ("POW", 2.0), ("TAK", 3.0), ("ACC", 3.0), ("PUR", 3.0), ("SPD", 2.0), ("AWR", 1.0)],
    5 => &[("TAK", 4.0), ("PUR", 4.0), ("POW", 2.0), ("BSH", 2.0), ("SPD", 2.0), ("AWR", 3.0), ("ZCV", 2.0), ("STR", 1.0)],
    6 => &[("SPD", 4.0), ("ACC", 3.0), ("AGI", 2.0), ("MCV", 5.0), ("ZCV", 4.0), ("JMP", 1.0), ("AWR", 2.0), ("TAK", 1.0)],
    _ => &[("ZCV", 5.0), ("SPD", 3.0), ("TAK", 3.0), ("POW", 2.0), ("PUR", 3.0), ("AWR", 3.0), ("MCV", 2.0), ("ACC", 2.0)] } }
/// Styles of play for each position: name, and what each is better at.
pub fn kinds(pos: usize) -> [(&'static str, &'static [&'static str]); 3] { match pos {
    0 => [("Field general", &["SAC", "MAC", "AWR"]), ("Strong arm", &["THP", "DAC", "TUP"]), ("Scrambler", &["SPD", "ACC", "AGI"])],
    1 => [("Elusive back", &["AGI", "COD", "JKM"]), ("Power back", &["TRK", "BTK", "SFA"]), ("Receiving back", &["CTH", "RTE", "ACC"])],
    2 => [("Deep threat", &["SPD", "ACC", "RLS"]), ("Route artist", &["RTE", "AGI", "CTH"]), ("Red zone", &["SPC", "JMP", "STR"])],
    3 => [("Vertical threat", &["SPD", "RTE", "SPC"]), ("Possession", &["CTH", "AWR", "BTK"]), ("Blocker", &["STR", "TRK", "SFA"])],
    4 => [("Speed rusher", &["ACC", "SPD", "PUR"]), ("Power rusher", &["STR", "POW", "BSH"]), ("Run stopper", &["BSH", "TAK", "STR"])],
    5 => [("Field general", &["AWR", "TAK", "ZCV"]), ("Pass rusher", &["BSH", "ACC", "POW"]), ("Coverage", &["ZCV", "MCV", "SPD"])],
    6 => [("Man to man", &["MCV", "ACC", "AGI"]), ("Zone", &["ZCV", "AWR", "JMP"]), ("Slot", &["AGI", "TAK", "COD"])],
    _ => [("Ball hawk", &["ZCV", "JMP", "SPD"]), ("Hit man", &["POW", "TAK", "STR"]), ("Hybrid", &["MCV", "PUR", "ACC"])] } }
pub fn stat(s: &str) -> usize { STATS.iter().position(|x| x.0 == s).unwrap() }
pub fn size(pos: usize) -> (u32, u32) { [(75, 218), (70, 212), (72, 198), (77, 250), (76, 262), (74, 238), (71, 192), (72, 204)][pos] }
#[derive(Clone, PartialEq, Debug, Serialize, Deserialize)]
pub struct Build { pub pos: usize, pub kind: usize, /** Points spent on each rating. */ pub spent: [u32; 30] }
impl Default for Build { fn default() -> Self { Build { pos: 2, kind: 0, spent: [0; 30] } } }
impl Build {
    /// Before any points: position, style, and what his size does for him.
    pub fn base(&self, l: &Look, i: usize) -> f32 {
        let n = STATS[i].0; let own = weigh(self.pos).iter().any(|w| w.0 == n);
        let mut v: f32 = match (n, self.pos) { ("SPD", 2 | 6) => 85.0, ("SPD", 1 | 7) => 84.0, ("SPD", 5) => 78.0, ("SPD", 0 | 3 | 4) => 74.0, ("ACC", 1 | 2 | 6 | 7) => 84.0, ("ACC", _) => 77.0, ("AGI" | "COD", 1 | 2 | 6) => 80.0, ("AGI" | "COD", _) => 70.0, ("STR", 3..=5) => 72.0, ("STR", _) => 60.0, ("JMP" | "STA" | "INJ", _) => 76.0, _ => if own { 65.0 } else { 38.0 } };
        if kinds(self.pos)[self.kind.min(2)].1.contains(&n) { v += 6.0; }
        let (h, w) = size(self.pos); let dh = l.height as f32 - h as f32; let fit = w as f32 * (l.height as f32 / h as f32).powi(2); let dw = (l.weight as f32 - fit) / fit; // heavier than usual for his height
        v + match n { "SPD" => -dw * 26.0 - dh.max(0.0) * 0.35, "ACC" => -dw * 28.0 - dh * 0.5, "AGI" | "COD" => -dw * 24.0 - dh * 0.8, "STR" | "TRK" | "BSH" | "SFA" => dw * 34.0 + dh * 0.5, "POW" | "BTK" => dw * 26.0, "JMP" => -dw * 18.0 + dh * 0.3, "STA" => -dw * 20.0, "SPC" | "CTH" => dh * 0.6, "THP" => dh * 0.5 + dw * 6.0, "INJ" => dw * 14.0, _ => 0.0 }
    }
    pub fn rate(&self, l: &Look, i: usize) -> u32 { (self.base(l, i).round().clamp(20.0, 94.0) as u32 + self.spent[i]).min(99) }
    /// Points for the next step up. The better he is, the more it takes.
    pub fn price(&self, l: &Look, i: usize) -> u32 { match self.rate(l, i) { 0..=69 => 1, 70..=79 => 2, 80..=87 => 3, 88..=93 => 5, _ => 8 } }
    pub fn overall(&self, l: &Look) -> u32 { let (mut a, mut b) = (0.0, 0.0); for (n, w) in weigh(self.pos) { a += self.rate(l, stat(n)) as f32 * w; b += w; } (a / b * 1.18 - 14.0).round().clamp(40.0, 99.0) as u32 }
    pub fn matters(&self, i: usize) -> bool { weigh(self.pos).iter().any(|w| w.0 == STATS[i].0) }
}
/// Numbers for one game or a season. What each column means depends on the position.
pub fn columns(pos: usize) -> [&'static str; 5] { match pos { 0 => ["CMP", "ATT", "YDS", "TD", "INT"], 1 => ["CAR", "YDS", "TD", "REC", "REC YDS"], 2 | 3 => ["REC", "TGT", "YDS", "TD", "LONG"], 4 => ["TKL", "TFL", "SACKS", "FF", "HURRIES"], 5 => ["TKL", "TFL", "SACKS", "INT", "FF"], _ => ["TKL", "PD", "INT", "FF", "TD"] } }
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Game { pub week: u32, pub foe: usize, pub home: bool, pub us: u32, pub them: u32, pub line: [u32; 5], pub grade: u32, /** What it earned him. */ #[serde(default)] pub xp: u32 }
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Year { pub year: u32, pub team: usize, pub won: u32, pub lost: u32, pub line: [u32; 5], pub end: String }
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Career { pub look: Look, pub build: Build, pub team: usize, pub year: u32, pub week: u32, pub age: u32, pub pick: u32, /** Wins and losses of every team. */ pub table: Vec<[u32; 2]>, pub games: Vec<Game>, pub years: Vec<Year>, pub points: u32, pub xp: u32, pub seed: u64, /** Teams still in the playoffs, in order of who plays whom. */ pub left: Vec<usize>, pub over: Option<String>, /** When he may skip a game again, in seconds since 1970. */ #[serde(default)] pub rest: u64 }
pub const START: u32 = 30;
/// The wait between skipped games, in seconds. Playing one ends it.
pub const REST: u64 = 600;
const LEVEL: u32 = 500;
/// Who plays whom in a week of the regular season: everyone meets someone new for 17 weeks.
pub fn slate(week: u32, year: u32) -> Vec<(usize, usize)> { let r = ((week - 1 + year * 7) % 31) as usize; let at = |i: usize| (i * 11 + year as usize * 5) % 31; let mut o = vec![(at(r), 31)]; for k in 1..16 { o.push((at((r + k) % 31), at((r + 31 - k) % 31))); } o.into_iter().map(|(a, b)| if (a + b + week as usize) % 2 == 0 { (a, b) } else { (b, a) }).collect() }
pub fn next_for(team: usize, week: u32, year: u32, left: &[usize]) -> Option<(usize, bool)> { if week <= 17 { slate(week, year).into_iter().find_map(|(a, h)| if a == team { Some((h, false)) } else if h == team { Some((a, true)) } else { None }) } else { let i = left.iter().position(|t| *t == team)?; let o = left[i ^ 1]; (o != team).then_some((o, i % 2 == 0)) } }
/// A final score, away then home, when the home team should win by `d`. Takes seven throws of the dice.
pub fn points(d: f32, r: [f32; 7]) -> (u32, u32) { let one = |m: f32, r: &[f32]| { let x = (m + (r[0] + r[1] + r[2] - 1.5) * 15.0).max(0.0); [0, 3, 6, 7, 10, 13, 14, 16, 17, 20, 21, 23, 24, 27, 28, 30, 31, 34, 35, 38, 41, 42, 45, 48, 52].into_iter().min_by_key(|s| ((*s as f32 - x) * 10.0).abs() as i32).unwrap() }; let (x, y) = (one(22.5 - d * 0.5, &r[..3]), one(22.5 + d * 0.5, &r[3..6])); if x == y { if r[6] < 0.5 { (x + 3, y) } else { (x, y + 3) } } else { (x, y) } }
/// What a week after the season is called.
pub fn stage(week: u32) -> &'static str { if crate::teams::college() { return match week { 18 => "First round", 19 => "Quarterfinal", 20 => "Semifinal", _ => "National championship" }; } match week { 18 => "Wild card", 19 => "Divisional round", 20 => "Conference championship", _ => "The big game" } }
/// Four division winners and three more from each half. The first gets a week off by meeting itself.
pub fn seeds(table: &[[u32; 2]]) -> Vec<usize> { let best = |a: usize| table[a][0] as f32 * 100.0 + all()[a].rate; let mut o = vec![]; for c in 0..2 { let mut l: Vec<usize> = (0..32).filter(|i| all()[*i].conf == c).collect(); l.sort_by(|a, b| best(*b).total_cmp(&best(*a))); let mut w: Vec<usize> = (0..4).map(|d| *l.iter().find(|i| all()[**i].div == d).unwrap()).collect(); w.sort_by(|a, b| best(*b).total_cmp(&best(*a))); w.extend(l.iter().filter(|i| !w.contains(i)).take(3).copied().collect::<Vec<_>>()); for (a, b) in [(0, 0), (3, 4), (1, 6), (2, 5)] { o.push(w[a]); o.push(w[b]); } } o }
impl Career {
    pub fn new(look: Look, build: Build, points: u32, seed: u64) -> Career {
        let mut c = Career { look, build, team: 0, year: 2027, week: 1, age: crate::teams::word(21, 18), pick: 1, table: vec![[0; 2]; 32], games: vec![], years: vec![], points, xp: 0, seed: seed | 1, left: vec![], over: None, rest: 0 };
        // The better he is, the sooner he goes. Teams pick worst first, and the ones thin at his position reach for him.
        let o = c.build.overall(&c.look) as f32; let at = ((80.0 - o) * 9.0 + 6.0 + c.dice() * 24.0 - 12.0).clamp(1.0, 224.0) as u32; c.pick = at;
        let mut l: Vec<usize> = (0..32).collect(); l.sort_by(|a, b| all()[*a].rate.total_cmp(&all()[*b].rate)); c.team = l[(at as usize - 1) % 32]; c
    }
    fn dice(&mut self) -> f32 { self.seed ^= self.seed << 13; self.seed ^= self.seed >> 7; self.seed ^= self.seed << 17; (self.seed >> 40) as f32 / 16777216.0 }
    pub fn slate(&self, week: u32) -> Vec<(usize, usize)> { slate(week, self.year) }
    /// The next opponent, and if it is at home.
    pub fn next(&self) -> Option<(usize, bool)> { if self.over.is_some() { return None; } next_for(self.team, self.week, self.year, &self.left) }
    pub fn round(&self) -> String { match self.week { 1..=17 => format!("Week {}", self.week), k => stage(k).into() } }
    pub fn level(&self) -> (u32, f32) { (self.xp / LEVEL + 1, (self.xp % LEVEL) as f32 / LEVEL as f32) }
    fn score(&mut self, a: usize, h: usize, bonus: f32) -> (u32, u32) { let d = (all()[h].rate - all()[a].rate) * 0.55 + 1.8 + if h == self.team { bonus } else if a == self.team { -bonus } else { 0.0 }; let mut r = [0.0; 7]; for x in &mut r { *x = self.dice(); } points(d, r) }
    fn mine(&mut self) -> ([u32; 5], u32) {
        let o = self.build.overall(&self.look) as f32; let g = ((o - 60.0) / 30.0 + (self.dice() + self.dice() - 1.0) * 0.55).clamp(0.05, 1.5); let d = self.dice(); let e = self.dice(); let n = |x: f32| x.max(0.0).round() as u32;
        let l = match self.build.pos { 0 => { let a = 26.0 + d * 14.0; let c = a * (0.54 + 0.13 * g); [n(c), n(a), n(c * (9.0 + 2.6 * g + e)), n(g * 2.6 * (0.4 + e)), n((1.3 - g) * 1.6 * d)] } 1 => { let a = 9.0 + g * 11.0 + d * 3.0; let r = g * 3.2 * e + 0.6; [n(a), n(a * (3.3 + g * 1.7 + d)), n(g * 1.5 * (e + 0.2)), n(r), n(r * (6.0 + 4.0 * d))] } 2 | 3 => { let r = 1.5 + g * 5.2 * (0.6 + d * 0.8); let y = r * (9.0 + g * 5.0 * (0.5 + e)); [n(r), n(r * 1.45 + 1.0), n(y), n(g * 1.3 * (e + 0.05)), n((y * 0.38).max(8.0) + d * 14.0)] }
            4 => [n(1.5 + g * 4.0 * d), n(g * 2.0 * e), n(g * 1.9 * d), n(g * 0.8 * e * d), n(1.0 + g * 5.0 * e)], 5 => [n(4.0 + g * 7.0 * d), n(g * 1.8 * e), n(g * 1.0 * d * e), n(g * 0.7 * e * d), n(g * 0.7 * d * e)], _ => [n(2.5 + g * 5.0 * d), n(g * 2.4 * e), n(g * 1.1 * d * e), n(g * 0.6 * d * d * e), n(g * 0.5 * d * e * e)] };
        (l, (48.0 + g * 36.0).clamp(40.0, 99.0) as u32)
    }
    /// A week he played himself.
    pub fn played(&mut self, us: u32, them: u32, line: [u32; 5], grade: u32) { self.rest = 0; self.sim_with(Some((us, them, line, grade))); }
    /// Plays the week without him being on the field: his numbers come from his ratings.
    pub fn sim(&mut self) { self.sim_with(None); }
    /// Skips a week and starts the wait before the next skip. A week without a game costs nothing.
    pub fn skip(&mut self, now: u64) { let game = self.next().is_some(); self.sim(); if game { self.rest = now + REST; } }
    /// Seconds until he may skip again. A clock set back can't make it longer than it started.
    pub fn wait(&self, now: u64) -> u64 { if self.next().is_none() { return 0; } self.rest.saturating_sub(now).min(REST) }
    fn sim_with(&mut self, played: Option<(u32, u32, [u32; 5], u32)>) {
        if self.over.is_some() { return; }
        let o = self.build.overall(&self.look) as f32; let pairs: Vec<(usize, usize)> = if self.week <= 17 { self.slate(self.week) } else { self.left.chunks(2).map(|c| (c[1], c[0])).collect() }; let mut through = vec![];
        for (a, h) in pairs { let mine = a == self.team || h == self.team; if a == h { through.push(a); continue; } let r = if mine { Some(played.map_or_else(|| self.mine(), |p| (p.2, p.3))) } else { None }; let bonus = r.as_ref().map_or(0.0, |r| (r.1 as f32 - 66.0) * 0.16 + (o - 72.0) * 0.06); let (mut x, mut y) = self.score(a, h, bonus); if let (true, Some(p)) = (mine, played) { (x, y) = if h == self.team { (p.1, p.0) } else { (p.0, p.1) }; if self.week > 17 && x == y { y += 3; } }
            if self.week <= 17 { self.table[if x > y { a } else { h }][0] += 1; self.table[if x > y { h } else { a }][1] += 1; } else { through.push(if x > y { a } else { h }); }
            if let Some((line, grade)) = r { let home = h == self.team; let (us, them) = if home { (y, x) } else { (x, y) }; let won = us > them; self.games.push(Game { week: self.week, foe: if home { a } else { h }, home, us, them, line, grade, xp: 0 }); let was = self.level().0;
                // Skipping the game teaches him a quarter of what playing it does.
                let full = 60 + grade * 3 + if won { 90 } else { 0 } + if self.week > 17 { 120 } else { 0 }; let xp = if played.is_some() { full } else { full / 4 }; self.games.last_mut().unwrap().xp = xp; self.xp += xp; self.points += (self.level().0 - was) * 4; } }
        if self.week == 17 { self.left = seeds(&self.table); if !self.left.contains(&self.team) { self.over = Some("Missed the playoffs".into()); } }
        else if self.week > 17 { let inside = self.left.contains(&self.team); self.left = through; if inside && !self.left.contains(&self.team) { self.over = Some(if crate::teams::college() { match self.week { 18 => "Lost in the first round", 19 => "Lost the quarterfinal", 20 => "Lost the semifinal", _ => "Lost the national championship" } } else { match self.week { 18 => "Lost in the wild card round", 19 => "Lost in the divisional round", 20 => "Lost the conference championship", _ => "Lost the big game" } }.into()); } else if self.left.len() == 1 && self.left[0] == self.team { self.over = Some("CHAMPIONS".into()); self.points += 6; } }
        self.week += 1;
    }
    pub fn total(&self) -> [u32; 5] { let mut t = [0; 5]; for g in &self.games { for i in 0..5 { t[i] = if columns(self.build.pos)[i] == "LONG" { t[i].max(g.line[i]) } else { t[i] + g.line[i] }; } } t }
    pub fn roll(&mut self) { let r = self.table[self.team]; self.years.push(Year { year: self.year, team: self.team, won: r[0], lost: r[1], line: self.total(), end: self.over.take().unwrap_or_default() }); self.year += 1; self.age += 1; self.week = 1; self.table = vec![[0; 2]; 32]; self.games.clear(); self.left.clear(); self.points += 5; }
    pub fn teammate(&self, pos: &str) -> Option<&'static roster::Player> { roster::at(self.team, pos, 0) }
}
/// Everything kept between times.
#[derive(Clone, Serialize, Deserialize, Default)]
#[serde(default)]
pub struct Save { /** Who he is online. */ pub acct: Option<crate::online::Acct>, /** What he bought in the shop. */ pub gear: Vec<String>, /** Games played to the end, and won. */ pub played: [u32; 2], /** Clips in 720p, which takes half the time. */ pub quick_clips: bool, /** How long his clips are, in seconds, or the whole play. */ pub clip_len: Option<u32>, /** Steps down in quality this computer needed, found out anew each time. */ #[serde(skip)] pub slip: usize, pub me: Option<Look>, pub team: Option<usize>, /** The one he is playing now. */ pub career: Option<Career>, /** The others, one for each position. */ pub careers: Vec<Option<Career>>, /** Replays only when asked for. */ pub no_replays: bool, /** How many penalties are called: see `flags::HOW`. */ pub flags: Option<usize>, pub bug: usize, /** The score graphic he wants in every game; none goes by when the game is on. */ pub tv: Option<usize>, /** See `play::HARD`. */ pub hard: Option<usize>, /** The last team he deleted. */ pub bin: Option<crate::league::Own>, pub cam: usize, /** What he plays outside a career. */ pub post: Option<usize>, /** 0 off to 3 loud. */ pub music: Option<usize>, /** 0 low to 2 high. */ pub quality: Option<usize>, /** Pictures a second: see `screen::speed`. */ pub fps: Option<usize>, #[serde(default)] pub no_count: bool, /** No clicks in the menus. */ #[serde(default)] pub no_clicks: bool, /** The spot on defense he last chose, and which side of the ball he plays: 0 both. */ pub spot: Option<usize>, pub half: u8, /** Plays he drew, and the names of the ones he took out of his book. */ pub plays: Vec<crate::book::Draw>, pub out: Vec<String>, /** Draw what the ball and the tackles go by. */ pub boxes: bool, /** 0 slow to 2 fast. */ pub speed: Option<usize>, /** Teams he made. */ pub owns: Vec<crate::league::Own>, pub franchise: Option<crate::league::Franchise>, /** Playing in college, and what he has in the league he is not playing in now. */ pub college: bool, pub other: Option<Box<Away>> }
/// Everything that belongs to one league.
#[derive(Clone, Serialize, Deserialize, Default)]
#[serde(default)]
pub struct Away { pub team: Option<usize>, pub career: Option<Career>, pub careers: Vec<Option<Career>>, pub owns: Vec<crate::league::Own>, pub franchise: Option<crate::league::Franchise> }
pub fn spot() -> Option<std::path::PathBuf> {
    if let Ok(p) = std::env::var("FG_SAVE") { return Some(p.into()); }
    #[cfg(not(any(target_os = "android", target_os = "ios", target_arch = "wasm32")))] { dirs::data_dir().map(|d| d.join("fourth-goal/save.json")) }
    #[cfg(target_arch = "wasm32")] { None }
    #[cfg(any(target_os = "android", target_os = "ios"))] { std::env::var("HOME").ok().map(|h| std::path::PathBuf::from(h).join("Documents/save.json")) }
}
impl Save {
    /// Goes over to the other league. Careers, teams he made and franchises stay behind in theirs.
    pub fn cross(&mut self) { let mut o = self.other.take().unwrap_or_default(); std::mem::swap(&mut o.team, &mut self.team); std::mem::swap(&mut o.career, &mut self.career); std::mem::swap(&mut o.careers, &mut self.careers); std::mem::swap(&mut o.owns, &mut self.owns); std::mem::swap(&mut o.franchise, &mut self.franchise); self.other = Some(o); self.college = !self.college; }
    /// Graphics quality, 0 to 2: phones and browsers start in the middle.
    pub fn fine(&self) -> usize { self.quality.unwrap_or(if crate::gfx::SMALL { 1usize } else { 2 }.saturating_sub(self.slip)).min(2) }
    /// Puts the career he is in back with the others.
    pub fn stash(&mut self) { self.careers.resize(POS.len(), None); if let Some(c) = self.career.take() { let k = c.build.pos.min(POS.len() - 1); self.careers[k] = Some(c); } }
    /// Takes one out to play. False if there is none for that position.
    pub fn pick(&mut self, k: usize) -> bool { self.stash(); self.career = self.careers[k].take(); self.career.is_some() }
    pub fn load() -> Save { #[cfg(target_arch = "wasm32")] if let Some(s) = crate::web::kept() { return serde_json::from_str(&s).unwrap_or_default(); } spot().and_then(|p| std::fs::read(p).ok()).and_then(|b| serde_json::from_slice(&b).ok()).unwrap_or_default() }
    /// Written beside the old one first, so a crash can't lose both.
    pub fn store(&self) { #[cfg(target_arch = "wasm32")] if let Ok(s) = serde_json::to_string(self) { crate::web::keep(&s); } let Some(p) = spot() else { return }; if let Some(d) = p.parent() { let _ = std::fs::create_dir_all(d); } let t = p.with_extension("new"); if serde_json::to_vec(self).is_ok_and(|b| std::fs::write(&t, b).is_ok()) { let _ = std::fs::rename(t, p); } }
}
#[cfg(test)]
mod t {
    use super::*;
    #[test] fn one_for_each_position() {
        // A save from before there were slots.
        let old = Career::new(Look::default(), Build { pos: 2, ..Build::default() }, 3, 7); let mut s: Save = serde_json::from_value(serde_json::json!({ "career": old, "bug": 1 })).unwrap(); assert!(!s.pick(0)); s.career = Some(Career::new(Look::default(), Build { pos: 0, ..Build::default() }, 9, 8)); assert!(s.pick(2)); assert_eq!((s.career.as_ref().unwrap().points, s.careers[0].as_ref().unwrap().points), (3, 9)); assert!(s.careers[2].is_none()); s.stash(); assert_eq!(s.careers.iter().flatten().count(), 2);
    }
    #[test] fn skipping_costs() {
        let mut c = Career::new(Look::default(), Build::default(), 0, 7); assert_eq!(c.wait(1000), 0); c.skip(1000); assert_eq!(c.wait(1000), REST); assert_eq!(c.wait(1000 + REST), 0); assert_eq!(c.wait(5), REST); let a = c.xp; let grade = c.games[0].grade;
        c.played(24, 20, [5; 5], grade); assert_eq!(c.wait(1001), 0); assert!(c.xp - a > a * 2, "{a} then {}", c.xp - a);
    }
    #[test] fn week_is_fair() { let c = Career::new(Look::default(), Build::default(), 0, 7); let mut met = std::collections::HashSet::new(); for w in 1..=17 { let s = c.slate(w); let mut seen: Vec<usize> = s.iter().flat_map(|g| [g.0, g.1]).collect(); seen.sort(); assert_eq!(seen, (0..32).collect::<Vec<_>>(), "week {w}"); for (a, b) in s { assert!(met.insert((a.min(b), a.max(b))), "met twice"); } } }
    #[test] fn seasons_end() { let mut ends = std::collections::BTreeMap::new(); for seed in 1..200u64 { let mut c = Career::new(Look::default(), Build::default(), 0, seed * 7919); for _ in 0..3 { let mut n = 0; while c.over.is_none() { if c.week <= 17 { assert!(c.next().is_some()); } c.sim(); n += 1; assert!(n < 23); } let w: u32 = c.table.iter().map(|t| t[0]).sum(); assert_eq!(w, 17 * 16); *ends.entry(c.over.clone().unwrap()).or_insert(0) += 1; c.roll(); } } println!("{ends:?}"); assert!(ends.contains_key("CHAMPIONS") && ends.len() >= 5); }
    #[test] fn size_matters() { let b = Build::default(); let (a, z) = (Look { weight: 180, ..Look::default() }, Look { weight: 240, ..Look::default() }); assert!(b.rate(&a, stat("SPD")) > b.rate(&z, stat("SPD")) + 4); assert!(b.rate(&a, stat("STR")) + 5 < b.rate(&z, stat("STR"))); for p in 0..8 { let (h, w) = size(p); let l = Look { height: h, weight: w, ..Look::default() }; let o = Build { pos: p, ..b.clone() }.overall(&l); println!("{} {o}", POS[p].0); assert!((60..=78).contains(&o)); } }
}
