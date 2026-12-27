//! Who is on the field: men tire and get spelled by the next in line, and anyone can be sent in for anyone.
use crate::app::App;
use crate::game::Match;
use crate::play::{Game, Phase};
use crate::roster::{self, Player};
use crate::ui::*;
use egui::{pos2, vec2, Align2, Color32, Rect, Sense, Ui};
const W: Color32 = Color32::WHITE;
/// Out of breath past the first, and back in once under the second.
const SPENT: f32 = 0.62; const FRESH: f32 = 0.25;
/// Those who are never taken off for being tired.
const STAY: [&str; 9] = ["QB", "K", "P", "LS", "LT", "LG", "C", "RG", "RT"];
pub const UNITS: [(&str, &[&str]); 3] = [("OFFENSE", &["QB", "RB", "WR", "WR", "WR", "TE", "LT", "LG", "C", "RG", "RT"]), ("DEFENSE", &["DE", "DE", "DT", "DT", "LB", "LB", "CB", "CB", "CB", "S", "S"]), ("KICKING", &["K", "P"])];
/// How worn out a man is from the plays before.
#[derive(Clone, Copy, Default)]
pub struct Wind { pub gone: f32, pub sits: bool }
/// One team's bench during a game.
#[derive(Clone, Default)]
pub struct Bench { /** Hurt, and for how many more plays. */ pub hurt: Vec<(usize, u32)>, /** Whose place each man on the roster has: his own unless the user moved him. */ pub order: Vec<usize>, pub wind: Vec<Wind>, /** The coach leaves tired men in. */ pub by_hand: bool }
fn kin(a: &str, b: &str) -> bool { [&["LT", "LG", "C", "RG", "RT"][..], &["WR", "TE", "RB", "FB"], &["DE", "DT", "LB"], &["CB", "S", "LB"], &["K", "P"]].iter().any(|l| l.contains(&a) && l.contains(&b)) }
impl Game {
    /// Everyone in the order the coach has them, by the place each one fills.
    pub fn listed(&self, side: usize) -> Vec<(usize, &'static str)> {
        let l = &roster::everyone()[self.teams[side]]; let b = &self.bench[side]; (0..l.len()).map(|s| (b.order.get(s).copied().filter(|k| *k < l.len()).unwrap_or(s), l[s].pos.as_str())).collect()
    }
    /// The next man for one of these positions. A tired one sits if someone fresh is behind him.
    pub fn next_man(&self, side: usize, pos: &[&str], used: &[(String, u32)]) -> Option<Player> {
        let l = &roster::everyone()[self.teams[side]]; let all = self.listed(side); let free = |k: usize| !used.contains(&(l[k].last.clone(), l[k].num)); let sits = |k: usize| self.bench[side].wind.get(k).is_some_and(|w| w.sits);
        let hurt = |k: usize| self.bench[side].hurt.iter().any(|x| x.0 == k); for q in pos { let mine: Vec<usize> = all.iter().filter(|x| x.1 == *q && free(x.0)).map(|x| x.0).collect(); if let Some(&k) = mine.iter().find(|k| !sits(**k) && !hurt(**k)).or(mine.iter().find(|k| !hurt(**k))) { return Some(l[k].clone()); } } /* Nobody fit is left: he plays hurt. */ all.iter().find(|x| pos.contains(&x.1) && free(x.0)).map(|x| l[x.0].clone())
    }
    pub fn index(&self, side: usize, p: &Player) -> Option<usize> { roster::everyone()[self.teams[side]].iter().position(|q| q.num == p.num && q.last == p.last && q.first == p.first) }
    /// What he still has in his legs, from 1 down to 0.
    pub fn breath(&self, side: usize, p: &Player) -> f32 { self.index(side, p).and_then(|k| self.bench[side].wind.get(k)).map_or(1.0, |w| 1.0 - w.gone) }
    /// A play is over: what it took out of those who were in it, and what the rest got back.
    pub fn breathe(&mut self) {
        let mut out: [Vec<(usize, f32)>; 2] = [vec![], vec![]];
        for g in &self.guys { let side = if g.off { self.has } else { 1 - self.has }; if g.me { continue; } if let Some(k) = self.index(side, &g.who) { let sta = g.who.rates.get(6).map_or(0.75, |v| *v as f32 / 99.0); out[side].push((k, (0.03 + g.tired.min(0.5) * 0.42) * (1.75 - sta))); } }
        for side in 0..2 { let l = &roster::everyone()[self.teams[side]]; let hand = self.bench[side].by_hand; let w = &mut self.bench[side].wind; w.resize(l.len(), Wind::default());
            for (k, w) in w.iter_mut().enumerate() { let own = out[side].iter().find(|x| x.0 == k); w.gone = (w.gone + own.map_or(-0.11, |x| x.1 - 0.035)).clamp(0.0, 1.0); w.sits = !hand && !STAY.contains(&l[k].pos.as_str()) && if w.sits { w.gone > FRESH } else { w.gone > SPENT }; } }
    }
    /// A stop in play: everyone gets some of it back.
    pub fn breather(&mut self, k: f32) { for b in &mut self.bench { for w in &mut b.wind { w.gone = (w.gone - k).max(0.0); if w.gone < FRESH { w.sits = false; } } } }
    /// Trades the places of two men.
    pub fn swap(&mut self, side: usize, a: usize, b: usize) {
        let n = roster::everyone()[self.teams[side]].len(); let o = &mut self.bench[side].order; if o.len() != n { *o = (0..n).collect(); } let (Some(x), Some(y)) = (o.iter().position(|k| *k == a), o.iter().position(|k| *k == b)) else { return }; o.swap(x, y);
        // The user put him in, so in he goes, tired or not.
        if let Some(w) = self.bench[side].wind.get_mut(b) { w.sits = false; }
    }
    /// The men a unit starts: the place, who has it, and his number on the roster unless he is the user himself.
    pub fn unit(&self, side: usize, k: usize) -> Vec<(&'static str, Player, Option<usize>)> {
        let mut used: Vec<(String, u32)> = vec![]; let mut me = self.solo.clone().filter(|_| side == self.mine); let mut o = vec![];
        for q in UNITS[k].1 { let own = me.as_ref().is_some_and(|m| m.pos == *q); let p = if own { me.take() } else { self.next_man(side, &[q], &used) }; if let Some(p) = p { used.push((p.last.clone(), p.num)); let i = if own { None } else { self.index(side, &p) }; o.push((*q, p, i)); } } o
    }
    /// Who could come in there: his own position first, then those close to it.
    pub fn behind(&self, side: usize, pos: &str, out: &[usize]) -> Vec<usize> {
        let l = &roster::everyone()[self.teams[side]]; let mut o: Vec<usize> = self.listed(side).into_iter().map(|x| x.0).filter(|k| !out.contains(k) && (l[*k].pos == pos || kin(pos, &l[*k].pos))).collect(); o.sort_by_key(|k| (l[*k].pos != pos, std::cmp::Reverse(l[*k].ovr))); o
    }
}
/// What the screen for it is showing.
#[derive(Clone, Copy, Default)]
pub struct Sheet { pub unit: usize, pub pick: usize, pub page: usize }
impl App {
    /// The bench. Gives back whether it stays open.
    pub fn bench(&mut self, ui: &mut Ui, r: Rect, m: &mut Match, u: f32) -> bool {
        let Some(mut s) = m.subs else { return false }; let p = ui.painter().clone(); let u = u.min(r.width() / 1200.0); ui.interact(r.expand(200.0), ui.id().with("bench"), Sense::click()); plate(&p, r.expand(200.0), fade(NAVY, 0.93)); let side = m.g.mine; let c = r.center().x; let l = &roster::everyone()[m.g.teams[side]]; let mut stay = true;
        title(&p, pos2(c - 558.0 * u, r.top() + 44.0 * u), "SUBSTITUTIONS", 44.0 * u);
        for (k, x) in UNITS.iter().enumerate() { let q = Rect::from_min_size(pos2(c + (-150.0 + k as f32 * 158.0) * u, r.top() + 22.0 * u), vec2(150.0, 46.0) * u); let (hot, hit) = press(ui, q, ("unit", k)); slab(&p, q, if k == s.unit { hue() } else { mix(fade(W, 0.16), hue(), hot) }); text(&p, q.center(), Align2::CENTER_CENTER, x.0, black(24.0 * u), W); if hit { s = Sheet { unit: k, ..Default::default() }; } }
        let q = Rect::from_min_size(pos2(c + 408.0 * u, r.top() + 22.0 * u), vec2(150.0, 46.0) * u); let (hot, hit) = press(ui, q, "in"); slab(&p, q, mix(GOLD, W, hot)); text(&p, q.center(), Align2::CENTER_CENTER, "DONE", black(26.0 * u), NAVY); if hit { stay = false; }
        let bar = |q: Rect, k: f32| { let b = Rect::from_min_size(pos2(q.right() - 128.0 * u, q.center().y - 5.0 * u), vec2(106.0, 10.0) * u); plate(&p, b, fade(NAVY, 0.8)); let c = if k > 0.7 { Color32::from_rgb(70, 210, 110) } else if k > 0.4 { GOLD } else { hue() }; plate(&p, Rect::from_min_size(b.min, vec2(b.width() * k, b.height())), c); };
        let row = |q: Rect, pos: &str, who: &Player, k: f32, ink: Color32| { let y = q.center().y; text(&p, pos2(q.left() + 42.0 * u, y), Align2::CENTER_CENTER, pos, black(23.0 * u), ink); text(&p, pos2(q.left() + 76.0 * u, y), Align2::LEFT_CENTER, format!("#{}", who.num), semi(20.0 * u), fade(ink, 0.75)); let f = who.first.chars().next().map_or(String::new(), |c| format!("{c}. ")); let mut size = 23.0; let name = format!("{f}{}", who.last); if name.chars().count() > 17 { size = 19.0; } text(&p, pos2(q.left() + 128.0 * u, y), Align2::LEFT_CENTER, name, bold(size * u), ink); if who.ovr > 0 { text(&p, pos2(q.right() - 160.0 * u, y), Align2::CENTER_CENTER, who.ovr, black(24.0 * u), ink); } bar(q, k); };
        text(&p, pos2(c - 558.0 * u, r.top() + 92.0 * u), Align2::LEFT_CENTER, "ON THE FIELD", semi(20.0 * u), GOLD); text(&p, pos2(c + 12.0 * u, r.top() + 92.0 * u), Align2::LEFT_CENTER, "TAP WHO COMES IN", semi(20.0 * u), GOLD); for x in [-22.0 - 53.0, 558.0 - 75.0] { text(&p, pos2(c + (x - 0.0) * u, r.top() + 92.0 * u), Align2::CENTER_CENTER, "ENERGY", semi(16.0 * u), fade(W, 0.6)); }
        let on = m.g.unit(side, s.unit); s.pick = s.pick.min(on.len().saturating_sub(1));
        for (k, (pos, who, i)) in on.iter().enumerate() { let q = Rect::from_min_size(pos2(c - 558.0 * u, r.top() + (108.0 + k as f32 * 46.0) * u), vec2(546.0, 42.0) * u); let (hot, hit) = press(ui, q, ("on", k)); let sel = k == s.pick; slab(&p, q, if sel { hue() } else { mix(fade(W, 0.12), hue(), hot * 0.6) }); row(q, pos, who, if i.is_some() { m.g.breath(side, who) } else { 1.0 }, W); if hit { s.pick = k; s.page = 0; } }
        if let Some((pos, who, i)) = on.get(s.pick) { if let Some(i) = i { let out: Vec<usize> = on.iter().filter_map(|x| x.2).collect(); let back = m.g.behind(side, pos, &out); let n = 10; let all = back.len().div_ceil(n).max(1); s.page = s.page.min(all - 1); if back.is_empty() { text(&p, pos2(c + 12.0 * u, r.top() + 130.0 * u), Align2::LEFT_CENTER, "NOBODY LEFT ON THE BENCH THERE", semi(21.0 * u), fade(W, 0.7)); }
                for (j, k) in back.iter().skip(s.page * n).take(n).enumerate() { let q = Rect::from_min_size(pos2(c + 12.0 * u, r.top() + (108.0 + j as f32 * 46.0) * u), vec2(546.0, 42.0) * u); let (hot, hit) = press(ui, q, ("off", j)); slab(&p, q, mix(fade(W, 0.12), GOLD, hot)); row(q, &l[*k].pos, &l[*k], m.g.breath(side, &l[*k]), if hot > 0.5 { NAVY } else { W });
                    if hit { m.g.swap(side, *i, *k); m.note = (format!("#{} {} in for #{} {}", l[*k].num, l[*k].last, who.num, who.last), 4.0); if m.g.phase == Phase::Set { m.g.line_up(&self.rig); } } }
                if all > 1 { let q = Rect::from_min_size(pos2(c + 412.0 * u, r.top() + 572.0 * u), vec2(146.0, 42.0) * u); let (hot, hit) = press(ui, q, "leaf"); slab(&p, q, mix(fade(W, 0.18), hue(), hot)); text(&p, q.center(), Align2::CENTER_CENTER, format!("MORE {}/{all}", s.page + 1), black(22.0 * u), W); if hit { s.page = (s.page + 1) % all; } } }
            else { text(&p, pos2(c + 12.0 * u, r.top() + 130.0 * u), Align2::LEFT_CENTER, "THAT'S YOU. YOU STAY IN.", semi(21.0 * u), fade(W, 0.7)); } }
        let y = r.top() + 640.0 * u; let hand = m.g.bench[side].by_hand; let q = Rect::from_min_size(pos2(c - 558.0 * u, y), vec2(330.0, 46.0) * u); let (hot, hit) = press(ui, q, "coach"); slab(&p, q, mix(if hand { fade(W, 0.16) } else { hue() }, W, hot * 0.2)); text(&p, q.center(), Align2::CENTER_CENTER, if hand { "REST TIRED PLAYERS: OFF" } else { "REST TIRED PLAYERS: ON" }, black(23.0 * u), W); if hit { m.g.bench[side].by_hand = !hand; if !hand { for w in &mut m.g.bench[side].wind { w.sits = false; } } if m.g.phase == Phase::Set { m.g.line_up(&self.rig); } }
        let q = Rect::from_min_size(pos2(c - 218.0 * u, y), vec2(206.0, 46.0) * u); let (hot, hit) = press(ui, q, "usual"); slab(&p, q, mix(fade(W, 0.16), hue(), hot)); text(&p, q.center(), Align2::CENTER_CENTER, "STARTERS BACK", black(23.0 * u), W); if hit { m.g.bench[side].order.clear(); if m.g.phase == Phase::Set { m.g.line_up(&self.rig); } }
        m.subs = stay.then_some(s); stay
    }
}
#[cfg(test)]
mod t {
    use super::*;
    fn game(rig: &crate::body::Rig) -> Game { Game::new([10, 11], 1, 600.0, 31, rig) }
    #[test] fn anyone_goes_in() {
        let rig = crate::body::Rig::load(); let mut g = game(&rig); let on = g.unit(1, 0); assert_eq!(on.len(), 11); let i = on[2].2.unwrap(); let out: Vec<usize> = on.iter().filter_map(|x| x.2).collect(); let b = g.behind(1, "WR", &out)[0]; g.swap(1, i, b); let l = &roster::everyone()[g.teams[1]];
        g.must = None; g.has = 1; g.play = crate::book::coded(0); g.line_up(&rig); assert_eq!(g.guys[6].who.last, l[b].last, "he came in"); assert!(g.guys.iter().all(|x| !(x.off && x.who.last == l[i].last && x.who.num == l[i].num)), "and the other went out");
        g.bench[1].order.clear(); g.line_up(&rig); assert_eq!(g.guys[6].who.last, l[i].last);
        for t in 0..32 { g.teams[1] = t; g.bench = Default::default(); for k in 0..3 { assert_eq!(g.unit(1, k).len(), UNITS[k].1.len(), "team {t} unit {k}"); } }
    }
    #[test] fn tired_men_sit() {
        let rig = crate::body::Rig::load(); let mut g = game(&rig); g.must = None; g.has = 1; g.play = crate::book::coded(0); g.line_up(&rig); let first = g.guys[6].who.clone(); let quarter = g.guys[5].who.clone(); let mut went = None;
        for n in 0..40 { for x in &mut g.guys { x.tired = 0.4; } g.breathe(); g.line_up(&rig); if went.is_none() && g.guys[6].who.last != first.last { went = Some(n); } assert_eq!(g.guys[5].who.last, quarter.last); let mut l: Vec<_> = g.guys.iter().map(|x| (x.off, x.who.last.clone(), x.who.num)).collect(); l.sort(); l.dedup(); assert_eq!(l.len(), 22, "nobody twice"); }
        let n = went.expect("he got a rest"); assert!((3..14).contains(&n), "{n}");
        g.bench = Default::default(); g.bench[1].by_hand = true; for _ in 0..20 { for x in &mut g.guys { x.tired = 0.4; } g.breathe(); g.line_up(&rig); assert_eq!(g.guys[6].who.last, first.last); }
    }
}
