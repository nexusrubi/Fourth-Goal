//! Who did what: every play is counted once it stands, for both teams, and shown as a box score.
use crate::{app::App, book::Kind, game::Match, play::*, roster::Player, stadium::YD, teams::all, ui::*};
use egui::{pos2, vec2, Align2, Color32, Painter, Rect, Sense, Ui};
use serde::{Deserialize, Serialize};
const W: Color32 = Color32::WHITE;
/// One man's numbers.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)] #[serde(default)]
pub struct Row { pub side: usize, pub first: String, pub last: String, pub num: u32, pub pos: String, pub games: u32,
    pub att: i32, pub comp: i32, pub pyd: i32, pub ptd: i32, pub int: i32, pub sacked: i32, pub lost: i32,
    pub car: i32, pub ryd: i32, pub rtd: i32, pub rlong: i32, pub rec: i32, pub cyd: i32, pub ctd: i32, pub clong: i32, pub fum: i32,
    pub tkl: i32, pub tfl: i32, pub sack: i32, pub pick: i32, pub pd: i32, pub ff: i32, pub dtd: i32, pub hits: i32,
    pub fgm: i32, pub fga: i32, pub flong: i32, pub xpm: i32, pub xpa: i32, pub punts: i32, pub pnet: i32, pub ret: i32, pub retyd: i32, pub rettd: i32 }
impl Row {
    /// The passer rating everyone knows.
    pub fn rating(&self) -> f32 { let n = self.att.max(1) as f32; let c = |x: f32| x.clamp(0.0, 2.375); (c((self.comp as f32 / n - 0.3) * 5.0) + c((self.pyd as f32 / n - 3.0) * 0.25) + c(self.ptd as f32 / n * 20.0) + c(2.375 - self.int as f32 / n * 25.0)) / 6.0 * 100.0 }
    pub fn name(&self) -> String { format!("{}{}", self.first.chars().next().map_or(String::new(), |c| format!("{c}. ")), self.last) }
    fn all(&mut self) -> [&mut i32; 34] { [&mut self.att, &mut self.comp, &mut self.pyd, &mut self.ptd, &mut self.int, &mut self.sacked, &mut self.lost, &mut self.car, &mut self.ryd, &mut self.rtd, &mut self.rec, &mut self.cyd, &mut self.ctd, &mut self.fum, &mut self.tkl, &mut self.tfl, &mut self.sack, &mut self.pick, &mut self.pd, &mut self.ff, &mut self.dtd, &mut self.hits, &mut self.fgm, &mut self.fga, &mut self.xpm, &mut self.xpa, &mut self.punts, &mut self.pnet, &mut self.ret, &mut self.retyd, &mut self.rettd, &mut self.rlong, &mut self.clong, &mut self.flong] }
}
/// What only a whole team has.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)] #[serde(default)]
pub struct Side { pub plays: i32, pub first: i32, pub third: [i32; 2], pub flags: [i32; 2], pub given: i32, pub held: f32 }
/// A whole game, or a season of them.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)] #[serde(default)]
pub struct Sheet { pub men: Vec<Row>, pub side: [Side; 2], /** How many plays are in it. */ pub n: u32, /** Quarter and clock when the last one was counted. */ mark: Option<(u32, f32)>, /** Something worth a line on the screen: whose, who and what. */ #[serde(skip)] pub star: Option<(usize, String, String)> }
/// The play that is on, until it stands.
#[derive(Clone, Debug, Default)]
pub struct Log { on: bool, side: usize, at: f32, down: u32, pick: Option<usize>, broken: Option<usize>, hits: Vec<usize>, tackle: Option<usize>, sack: bool, /** Who lost it, and where. */ fum: Option<(usize, f32, Option<usize>)>, pub yards: Option<(usize, i32)>, td: Option<usize>, first: bool, pub kick: Option<(i32, bool, bool)>, /** Kicked without anyone watching. */ pub quick: Option<(usize, bool)>, pub back: Option<(usize, i32)>, pub flag: Option<(bool, i32)>, /** It has to be played again. */ pub void: bool }
impl Log { /** The catch did not count. */ pub fn undo(&mut self) { self.yards = None; self.td = None; self.first = false; self.tackle = None; self.quick = None; } }
impl Sheet {
    fn row(&mut self, side: usize, p: &Player) -> &mut Row { let k = self.men.iter().position(|r| r.side == side && r.num == p.num && r.last == p.last && r.first == p.first).unwrap_or_else(|| { self.men.push(Row { side, first: p.first.clone(), last: p.last.clone(), num: p.num, pos: p.pos.clone(), games: 1, ..Default::default() }); self.men.len() - 1 }); &mut self.men[k] }
    fn sum(&self, s: usize, f: impl Fn(&Row) -> i32) -> i32 { self.men.iter().filter(|r| r.side == s).map(f).sum() }
    pub fn passing(&self, s: usize) -> i32 { self.sum(s, |r| r.pyd - r.lost) }
    pub fn rushing(&self, s: usize) -> i32 { self.sum(s, |r| r.ryd) }
    /// Another game on top, one side of it only.
    pub fn add(&mut self, o: &Sheet, s: usize) { self.n += o.n; for r in o.men.iter().filter(|r| r.side == s) { let mut r = r.clone(); r.side = 0; match self.men.iter_mut().find(|q| q.num == r.num && q.last == r.last && q.first == r.first) { Some(q) => { q.games += 1; let long = [q.rlong.max(r.rlong), q.clong.max(r.clong), q.flong.max(r.flong)]; for (a, b) in q.all().into_iter().zip(r.all()) { *a += *b; } [q.rlong, q.clong, q.flong] = long; } None => self.men.push(r) } } }
    /// From somewhere else: nothing in it that could not be.
    pub fn sound(&self) -> bool { self.men.len() < 260 && self.men.iter().all(|r| r.side < 2 && r.first.len() < 60 && r.last.len() < 60 && r.pos.len() < 5) }
}
/// Whose numbers went up, for the one who only gets the sheet.
pub fn newest(a: &Sheet, b: &Sheet) -> Option<(usize, String, String)> { b.men.iter().filter_map(|r| { let q = a.men.iter().find(|q| q.side == r.side && q.num == r.num && q.last == r.last && q.first == r.first).cloned().unwrap_or_default(); let k = (r.rtd + r.ctd + r.dtd + r.pick + r.sack - q.rtd - q.ctd - q.dtd - q.pick - q.sack) * 100 + if r.ryd - q.ryd >= 15 || r.cyd - q.cyd >= 20 { 10 } else { 0 }; (k > 0).then(|| (k, r)) }).max_by_key(|x| x.0).map(|(_, r)| (r.side, r.name(), line(r))) }
impl Game {
    fn whose(&self, i: usize) -> usize { if self.guys[i].off { self.log.side } else { 1 - self.log.side } }
    /// The ball is about to move.
    pub fn log_on(&mut self) { self.log = Log { on: !self.two && self.drill.is_none() && !self.moss && self.steal.is_none(), side: self.has, at: self.at, down: self.down, ..Default::default() }; }
    /// What has just happened, from the news of this frame.
    pub fn log_news(&mut self, from: usize) {
        if !self.log.on || self.ev.len() <= from { return; } for e in self.ev[from..].to_vec() { match e {
            Ev::Pick(i) => self.log.pick = self.log.pick.or(Some(i)), Ev::Broken(i) => self.log.broken = Some(i), Ev::Hit(i) => self.log.hits.push(i),
            Ev::Tackle(i) => self.log.tackle = Some(i), Ev::Sack(i) => { self.log.tackle = Some(i); self.log.sack = true; } Ev::Gain(_, first) => self.log.first = first,
            Ev::Fumble if self.log.fum.is_none() => if let Some(h) = self.struck.or(self.log.yards.map(|y| y.0)) { self.log.fum = Some((h, self.guys[h].p.y, self.down_by.filter(|i| self.guys[*i].off != self.guys[h].off))); }
            Ev::Touchdown => self.log.td = self.holder(), _ => {} } }
    }
    /// It stands: into the book with it.
    pub fn log_off(&mut self) {
        let l = std::mem::take(&mut self.log); let mut b = std::mem::take(&mut self.sheet); b.star = None; let s = l.side; let d = 1 - s; let q = self.quarter;
        if l.on { let (wq, wc) = b.mark.unwrap_or((1, self.length)); b.side[s].held += if wq == q { (wc - self.clock).max(0.0) } else { wc + (self.length - self.clock).max(0.0) }; b.mark = Some((q, self.clock)); }
        if let Some((off, yards)) = l.flag { let k = if off { s } else { d }; b.side[k].flags[0] += 1; b.side[k].flags[1] += yards; b.n += 1; }
        if !l.on || l.void || self.guys.len() < 22 { self.sheet = b; return; } b.n += 1; let who = |i: usize| self.guys[i].who.clone(); let whose = |i: usize| if self.guys[i].off { s } else { d };
        let foot = |p: &str| (0..11).find(|i| self.guys[*i].who.pos == p).unwrap_or(5);
        for i in &l.hits { b.row(whose(*i), &who(*i)).hits += 1; }
        match self.play.kind {
            Kind::Kick => { if let Some((far, good, point)) = l.kick { let r = b.row(s, &who(foot("K"))); if point { r.xpa += 1; r.xpm += good as i32; } else { r.fga += 1; if good { r.fgm += 1; r.flong = r.flong.max(far); } if good { let t = format!("{} yard field goal, {} for {} today", far, r.fgm, r.fga); let n = r.name(); b.star = Some((s, n, t)); } } } self.sheet = b; return; }
            Kind::Punt | Kind::Kickoff => { if self.play.kind == Kind::Punt { if let Some((k, spot, _)) = self.next { if k != s { let r = b.row(s, &who(foot("P"))); r.punts += 1; r.pnet += ((100.0 - spot) - l.at).round() as i32; } } } if let Some((h, y)) = l.back { let r = b.row(d, &who(h)); r.ret += 1; r.retyd += y; } if let Some(h) = l.td.filter(|h| !self.guys[*h].off) { let r = b.row(d, &who(h)); r.ret += (l.back.is_none()) as i32; r.rettd += 1; } if let Some((k, good)) = l.quick { extra(&mut b, self, k, good); } self.sheet = b; return; } _ => {} }
        b.side[s].plays += 1; let scored = l.td.is_some_and(|h| self.guys[h].off); let first = l.first || scored; b.side[s].first += first as i32; if l.down == 3 { b.side[s].third[1] += 1; b.side[s].third[0] += first as i32; }
        let qb = who(5); let mut star = None;
        // Where the one who had it was brought down, or lost it.
        let ran = match (l.fum, l.yards) { (Some((h, y, _)), _) if self.guys[h].off => Some((h, ((y / YD + 50.0).clamp(0.0, 100.0) - l.at).round() as i32)), (_, y) => y };
        let ran = ran.or_else(|| (self.say == "Safety").then(|| self.holder().map(|h| (h, -(l.at.round() as i32)))).flatten()); let sack = !self.thrown && ran.is_some_and(|r| r.0 == 5) && l.sack || ran.is_some_and(|r| r.0 == 5 && r.1 < 0 && !self.thrown && !self.caught && !self.ran && self.play.kind == Kind::Pass);
        if self.thrown { let r = b.row(s, &qb); r.att += 1; if l.pick.is_some() { r.int += 1; } else if let (true, Some((h, y))) = (self.caught, ran) { r.comp += 1; r.pyd += y; r.ptd += scored as i32; let t = b.row(s, &who(h)); t.rec += 1; t.cyd += y; t.ctd += scored as i32; t.clong = t.clong.max(y); if scored || y >= 20 { star = Some((s, h)); } } }
        else if let Some((h, y)) = ran { if sack { let r = b.row(s, &qb); r.sacked += 1; r.lost -= y.min(0); } else { let r = b.row(s, &who(h)); r.car += 1; r.ryd += y; r.rtd += scored as i32; r.rlong = r.rlong.max(y); if scored || y >= 15 { star = Some((s, h)); } } }
        if let Some(i) = l.pick { b.side[s].given += 1; let r = b.row(d, &who(i)); r.pick += 1; r.pd += 1; star = Some((d, i)); } else if let Some(i) = l.broken.filter(|_| self.thrown && !self.caught) { if !self.guys[i].off { b.row(d, &who(i)).pd += 1; } }
        if let Some((h, _, by)) = l.fum { if self.guys[h].off { b.row(s, &who(h)).fum += 1; if self.next.is_some_and(|n| n.0 != s) && self.say == "Turnover" || l.td.is_some_and(|t| !self.guys[t].off) { b.side[s].given += 1; } if let Some(i) = by { b.row(d, &who(i)).ff += 1; star = Some((d, i)); } } }
        if let Some(i) = l.tackle.or(l.fum.and_then(|f| f.2)).filter(|i| !self.guys[*i].off && l.pick.is_none()) { let r = b.row(d, &who(i)); r.tkl += 1; if ran.is_some_and(|r| r.1 < 0) { r.tfl += 1; } if sack { r.sack += 1; star = Some((d, i)); } }
        if let Some(h) = l.td.filter(|h| !self.guys[*h].off) { b.row(d, &who(h)).dtd += 1; star = Some((d, h)); } if let Some((k, good)) = l.quick { extra(&mut b, self, k, good); }
        if let Some((k, i)) = star { let r = b.row(k, &who(i)).clone(); let t = line(&r); if !t.is_empty() { b.star = Some((k, r.name(), t)); } }
        self.sheet = b;
    }
}
fn extra(b: &mut Sheet, g: &Game, k: usize, good: bool) { if let Some(p) = g.next_man(k, &["K"], &[]) { let r = b.row(k, &p); r.xpa += 1; r.xpm += good as i32; } }
fn many(n: i32, one: &str) -> String { format!("{n} {one}{}", if n == 1 { "" } else if one.ends_with("ch") { "es" } else { "s" }) }
/// What he has done so far, in a few words.
pub fn line(r: &Row) -> String {
    let mut l = vec![]; if r.att > 0 { l.push(format!("{}/{}, {} yds", r.comp, r.att, r.pyd)); if r.ptd > 0 { l.push(format!("{} TD", r.ptd)); } if r.int > 0 { l.push(format!("{} INT", r.int)); } } if r.rec > 0 { l.push(format!("{}, {} yds", many(r.rec, "catch"), r.cyd)); } if r.car > 0 && (r.att == 0 || r.ryd > 15) { l.push(format!("{}, {} yds", many(r.car, "run"), r.ryd)); } if r.rtd + r.ctd > 0 { l.push(format!("{} TD", r.rtd + r.ctd)); }
    if r.tkl > 0 { l.push(many(r.tkl, "tackle")); } if r.sack > 0 { l.push(many(r.sack, "sack")); } if r.pick > 0 { l.push(format!("{} INT", r.pick)); } if r.ff > 0 { l.push(format!("{} FF", r.ff)); } if r.dtd > 0 { l.push(format!("{} TD", r.dtd)); } l.truncate(4); l.join(", ")
}
type Of = fn(&Row) -> String;
type Part = (&'static str, usize, fn(&Row) -> i32, &'static [(&'static str, Of)]);
fn per(a: i32, b: i32) -> String { format!("{:.1}", a as f32 / b.max(1) as f32) }
/// The parts of a team's page: name, most men in it, what puts him there, and the columns.
const LEFT: [Part; 3] = [
    ("PASSING", 2, |r| if r.att + r.sacked > 0 { 1000 * r.att + r.pyd + 500 } else { 0 }, &[("C/A", |r| format!("{}/{}", r.comp, r.att)), ("YDS", |r| r.pyd.to_string()), ("TD", |r| r.ptd.to_string()), ("INT", |r| r.int.to_string()), ("RTG", |r| if r.att > 0 { format!("{:.1}", r.rating()) } else { "-".into() })]),
    ("RUSHING", 4, |r| if r.car > 0 { 1000 + r.ryd } else { 0 }, &[("CAR", |r| r.car.to_string()), ("YDS", |r| r.ryd.to_string()), ("AVG", |r| per(r.ryd, r.car)), ("TD", |r| r.rtd.to_string()), ("LONG", |r| r.rlong.to_string())]),
    ("RECEIVING", 6, |r| if r.rec > 0 { 1000 + r.cyd } else { 0 }, &[("REC", |r| r.rec.to_string()), ("YDS", |r| r.cyd.to_string()), ("AVG", |r| per(r.cyd, r.rec)), ("TD", |r| r.ctd.to_string()), ("LONG", |r| r.clong.to_string())])];
const RIGHT: [Part; 3] = [
    ("DEFENSE", 9, |r| r.tkl * 10 + r.sack * 25 + r.pick * 40 + r.pd * 8 + r.ff * 25 + r.dtd * 60, &[("TKL", |r| r.tkl.to_string()), ("TFL", |r| r.tfl.to_string()), ("SACK", |r| r.sack.to_string()), ("INT", |r| r.pick.to_string()), ("PD", |r| r.pd.to_string()), ("FF", |r| r.ff.to_string())]),
    ("KICKING", 2, |r| r.fga * 10 + r.xpa * 5 + r.punts, &[("FG", |r| format!("{}/{}", r.fgm, r.fga)), ("LONG", |r| r.flong.to_string()), ("XP", |r| format!("{}/{}", r.xpm, r.xpa)), ("PUNT", |r| r.punts.to_string()), ("NET", |r| if r.punts > 0 { per(r.pnet, r.punts) } else { "-".into() })]),
    ("RETURNS", 1, |r| if r.ret > 0 { 1000 + r.retyd } else { 0 }, &[("RET", |r| r.ret.to_string()), ("YDS", |r| r.retyd.to_string()), ("AVG", |r| per(r.retyd, r.ret)), ("TD", |r| r.rettd.to_string())])];
/// One team's men, in two columns.
pub fn page(p: &Painter, q: Rect, b: &Sheet, s: usize, main: Color32, u: f32) {
    let gap = 20.0 * u; let w = (q.width() - gap) * 0.5;
    for (c, parts) in [LEFT, RIGHT].iter().enumerate() { let x = q.left() + c as f32 * (w + gap); let mut y = q.top();
        for (name, most, key, cols) in parts { let mut l: Vec<&Row> = b.men.iter().filter(|r| r.side == s && key(r) > 0).collect(); l.sort_by_key(|r| (std::cmp::Reverse(key(r)), r.num)); l.truncate(*most); let head = Rect::from_min_size(pos2(x, y), vec2(w, 30.0 * u)); plate(p, head, main); text(p, head.left_center() + vec2(12.0 * u, 0.0), Align2::LEFT_CENTER, *name, black(21.0 * u), W); let cw = 60.0 * u; let at = |k: usize| x + w - (cols.len() - k) as f32 * cw + cw * 0.5 - 6.0 * u;
            for (k, c) in cols.iter().enumerate() { text(p, pos2(at(k), head.center().y), Align2::CENTER_CENTER, c.0, semi(15.0 * u), fade(W, 0.85)); } y += 32.0 * u;
            if l.is_empty() { text(p, pos2(x + 12.0 * u, y + 14.0 * u), Align2::LEFT_CENTER, "Nothing yet", semi(17.0 * u), fade(W, 0.5)); y += 28.0 * u; }
            for (n, r) in l.into_iter().enumerate() { let line = Rect::from_min_size(pos2(x, y), vec2(w, 28.0 * u)); plate(p, line, fade(W, if n % 2 == 0 { 0.10 } else { 0.05 })); let mid = line.center().y; text(p, pos2(x + 24.0 * u, mid), Align2::CENTER_CENTER, &r.pos, semi(15.0 * u), fade(W, 0.6)); let mut name = r.name(); let room = 18; if name.chars().count() > room { name = r.last.chars().take(room).collect(); } text(p, pos2(x + 48.0 * u, mid), Align2::LEFT_CENTER, name, bold(18.0 * u), W); for (k, c) in cols.iter().enumerate() { text(p, pos2(at(k), mid), Align2::CENTER_CENTER, (c.1)(r), semi(19.0 * u), if k == 0 || c.0 == "YDS" { W } else { fade(W, 0.85) }); } y += 28.0 * u; }
            y += 14.0 * u; } }
}
/// Both teams next to each other.
fn sides(p: &Painter, q: Rect, m: &Match, u: f32) {
    let g = &m.g; let b = &g.sheet; let col = [0, 1].map(|s| rgb(all()[g.teams[s]].main())); let t = |s: usize| &b.side[s]; let clock = |x: f32| format!("{}:{:02}", x as u32 / 60, x as u32 % 60);
    let mut l: Vec<(&str, [String; 2], [f32; 2])> = vec![]; let mut num = |n: &'static str, f: &dyn Fn(usize) -> i32| { let v = [f(0), f(1)]; l.push((n, v.map(|x| x.to_string()), v.map(|x| x.max(0) as f32))); };
    num("TOTAL YARDS", &|s| b.passing(s) + b.rushing(s)); num("PASSING YARDS", &|s| b.passing(s)); num("RUSHING YARDS", &|s| b.rushing(s)); num("FIRST DOWNS", &|s| t(s).first); num("PLAYS", &|s| t(s).plays); num("SACKS", &|s| b.sum(s, |r| r.sack)); num("TURNOVERS", &|s| t(s).given); num("BIG HITS", &|s| b.sum(s, |r| r.hits));
    l.insert(4, ("THIRD DOWN", [0, 1].map(|s| format!("{}/{}", t(s).third[0], t(s).third[1])), [0, 1].map(|s| t(s).third[0] as f32 / t(s).third[1].max(1) as f32))); l.push(("PENALTIES", [0, 1].map(|s| format!("{} for {}", t(s).flags[0], t(s).flags[1])), [0, 1].map(|s| t(s).flags[1] as f32))); if g.solo.is_none() { l.push(("TIME WITH THE BALL", [0, 1].map(|s| clock(t(s).held)), [0, 1].map(|s| t(s).held))); }
    let h = (q.height() / l.len() as f32).min(50.0 * u); let c = q.center().x; let half = 330.0 * u;
    for (n, (name, v, k)) in l.iter().enumerate() { let y = q.top() + (n as f32 + 0.5) * h; plate(p, Rect::from_center_size(pos2(c, y), vec2(1020.0 * u, h - 4.0 * u)), fade(W, if n % 2 == 0 { 0.08 } else { 0.04 })); text(p, pos2(c, y - 5.0 * u), Align2::CENTER_CENTER, *name, black(21.0 * u), W);
        let all = (k[0] + k[1]).max(0.001); for s in 0..2 { let d = if s == 0 { -1.0 } else { 1.0 }; text(p, pos2(c + d * 440.0 * u, y), Align2::CENTER_CENTER, &v[s], black(28.0 * u), if k[s] > k[1 - s] { GOLD } else { W }); let far = half * k[s] / all; let bar = Rect::from_two_pos(pos2(c + d * 4.0 * u, y + h * 0.5 - 8.0 * u), pos2(c + d * (4.0 * u + far), y + h * 0.5 - 13.0 * u)); plate(p, bar, mix(col[s], W, 0.15)); } }
}
impl App {
    /// The box score. Gives back whether it stays open.
    pub fn sheet(&mut self, ui: &mut Ui, r: Rect, m: &mut Match, u: f32) -> bool {
        let Some(mut tab) = m.sheet else { return false }; let p = ui.painter().clone(); let u = u.min(r.width() / 1200.0); ui.interact(r.expand(200.0), ui.id().with("sheet"), Sense::click()); plate(&p, r.expand(200.0), fade(NAVY, 0.95)); let c = r.center().x; let g = &m.g; let mut stay = true; let over = g.phase == Phase::Over; let q0 = r.top() + 16.0 * u;
        // The score across the top.
        for s in 0..2 { let d = if s == 0 { -1.0 } else { 1.0 }; let t = &all()[g.teams[s]]; let q = Rect::from_center_size(pos2(c + d * 180.0 * u, q0 + 33.0 * u), vec2(300.0, 66.0) * u); slab(&p, q, rgb(t.main())); self.logo_at(ui, g.teams[s], q.center() + vec2(d * 104.0, 0.0) * u, 58.0 * u); text(&p, q.center() + vec2(d * 30.0, 0.0) * u, Align2::CENTER_CENTER, &t.ab, black(32.0 * u), W); text(&p, q.center() - vec2(d * 70.0, 0.0) * u, Align2::CENTER_CENTER, g.pts[s], black(52.0 * u), W); }
        text(&p, pos2(c, q0 + 33.0 * u), Align2::CENTER_CENTER, if over { "FINAL".into() } else { format!("Q{}", g.quarter) }, black(22.0 * u), GOLD);
        let names = ["TEAMS".to_string(), all()[g.teams[0]].name.to_uppercase(), all()[g.teams[1]].name.to_uppercase()]; for (k, n) in names.iter().enumerate() { let q = Rect::from_min_size(pos2(c + (-558.0 + k as f32 * 212.0) * u, r.top() + 94.0 * u), vec2(204.0, 42.0) * u); let (hot, hit) = press(ui, q, ("sheet", k)); slab(&p, q, if k == tab { hue() } else { mix(fade(W, 0.16), hue(), hot) }); text(&p, q.center(), Align2::CENTER_CENTER, n, black(22.0 * u), W); if hit { tab = k; } }
        let q = Rect::from_min_size(pos2(c + 408.0 * u, r.top() + 94.0 * u), vec2(150.0, 42.0) * u); let (hot, hit) = press(ui, q, "in"); slab(&p, q, mix(GOLD, W, hot)); text(&p, q.center(), Align2::CENTER_CENTER, "CLOSE", black(26.0 * u), NAVY); if hit || ui.input(|i| i.key_pressed(egui::Key::Escape)) { stay = false; }
        let q = Rect::from_min_max(pos2(c - 558.0 * u, r.top() + 150.0 * u), pos2(c + 558.0 * u, r.bottom() - if g.solo.is_some() { 30.0 } else { 12.0 } * u)); if tab == 0 { sides(&p, q, m, u); } else { page(&p, q, &g.sheet, tab - 1, rgb(all()[g.teams[tab - 1]].main()), u); }
        if g.solo.is_some() { text(&p, pos2(c, r.bottom() - 14.0 * u), Align2::CENTER_CENTER, "Drives you sit out are not in here.", semi(16.0 * u), fade(W, 0.6)); }
        m.sheet = Some(tab); stay
    }
}
#[cfg(test)] mod t { use super::*; use crate::body::Rig;
    /// Whole games: catches match completions, yards add up on both sides of the ball, and nobody is counted twice.
    #[test] fn it_adds_up() {
        let l: Vec<_> = (0..4u64).map(|k| std::thread::spawn(move || { let rig = Rig::load(); (0..2u64).map(|s| { let mut g = Game::new([(k * 9 + s * 4) as usize % 32, (k * 7 + s * 11 + 3) as usize % 32], 1, 240.0, 300 + k * 71 + s * 977, &rig); g.calls = 1.0; g.alone(&rig, 170); g.log_off(); (g.sheet.clone(), g.pts, g.phase == Phase::Over, g.teams) }).collect::<Vec<_>>() })).collect(); let mut tot = [0; 9];
        for (b, pts, over, teams) in l.into_iter().flat_map(|h| h.join().unwrap()) { println!("\n{:?} {pts:?} over {over}, {} counted, {:?}", teams.map(|t| &all()[t].ab), b.n, b.side); assert!(b.sound());
            for s in 0..2 { let f = |x: fn(&Row) -> i32| b.sum(s, x); let o = |x: fn(&Row) -> i32| b.sum(1 - s, x); for r in b.men.iter().filter(|r| r.side == s && !line(r).is_empty()) { if r.att + r.rec + r.car > 0 || r.sack + r.pick > 0 { println!("  {s} {} {}: {}", r.pos, r.name(), line(r)); } }
                assert_eq!(f(|r| r.comp), f(|r| r.rec)); assert_eq!(f(|r| r.pyd), f(|r| r.cyd)); assert_eq!(f(|r| r.ptd), f(|r| r.ctd)); assert_eq!(f(|r| r.int), o(|r| r.pick)); assert!(o(|r| r.sack) <= f(|r| r.sacked)); assert!(f(|r| r.comp) <= f(|r| r.att)); let six = f(|r| r.ptd + r.rtd + r.dtd + r.rettd) * 6 + f(|r| r.fgm * 3 + r.xpm); assert!((pts[s] as i32 - six).abs() <= 4, "{six} of {}", pts[s]); assert!(b.side[s].third[0] <= b.side[s].third[1]);
                for (k, v) in [f(|r| r.att), f(|r| r.comp), f(|r| r.car), f(|r| r.ryd), f(|r| r.pyd), f(|r| r.tkl), f(|r| r.fga), f(|r| r.punts), b.side[s].plays].into_iter().enumerate() { tot[k] += v; } } let held = b.side[0].held + b.side[1].held; assert!(!over || (held - 960.0).abs() < 40.0 || held > 960.0, "{held}"); }
        println!("att comp car ryd pyd tkl fga punts plays {tot:?}"); assert!(tot[1] > 40 && tot[2] > 40 && tot[4] > 400 && tot[5] > tot[8] / 3); }
    /// How often a throw is caught, picked and knocked down, when nobody is playing.
    #[test] fn they_pick_some_off() {
        let l: Vec<_> = (0..4u64).map(|k| std::thread::spawn(move || { let rig = Rig::load(); (0..3u64).map(|s| { let mut g = Game::new([(k * 5 + s * 9) as usize % 32, (k * 11 + s * 3 + 1) as usize % 32], 1, 600.0, 900 + k * 37 + s * 1201, &rig); g.calls = 1.0; g.alone(&rig, 110); g.log_off(); let f = |x: fn(&Row) -> i32| g.sheet.sum(0, x) + g.sheet.sum(1, x); [f(|r| r.att), f(|r| r.comp), f(|r| r.pick), f(|r| r.pd), f(|r| r.ptd)] }).collect::<Vec<_>>() })).collect(); let mut t = [0; 5]; for g in l.into_iter().flat_map(|h| h.join().unwrap()) { for k in 0..5 { t[k] += g[k]; } }
        let p = |k: usize| t[k] as f32 / t[0] as f32 * 100.0; println!("throws {} caught {:.0}% picked {:.1}% broken up {:.0}% td {:.1}%", t[0], p(1), p(2), p(3), p(4)); assert!((7.0..14.0).contains(&p(2)) && p(1) > 48.0);
    }
    /// A season is the games in it, and it goes into the save and back.
    #[test] fn seasons_add() { let p = crate::roster::everyone()[0][0].clone(); let mut a = Sheet::default(); { let r = a.row(1, &p); r.att = 20; r.comp = 12; r.pyd = 150; r.rlong = 9; } let mut b = Sheet::default(); b.add(&a, 1); a.men[0].rlong = 30; b.add(&a, 1); b.add(&a, 0); assert_eq!((b.men.len(), b.men[0].att, b.men[0].pyd, b.men[0].rlong, b.men[0].games, b.men[0].num), (1, 40, 300, 30, 2, p.num)); let s = serde_json::to_string(&b).unwrap(); assert_eq!(serde_json::from_str::<Sheet>(&s).unwrap(), b); assert_eq!(serde_json::from_str::<Sheet>("{}").unwrap(), Sheet::default()); }
}
