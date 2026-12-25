//! The playbook: which plays are in it, and the board to draw new ones on.
use crate::{app::*, book::*, game::Match, play::Phase, screens::*, ui::*};
use egui::{pos2, vec2, Align2, Color32, Id, Pos2, Rect, Sense, Stroke, Ui};
const W: Color32 = Color32::WHITE;
const CARD: Color32 = Color32::from_rgb(19, 20, 28);
const SOFT: Color32 = Color32::from_rgb(196, 204, 222);
const DIM: Color32 = Color32::from_rgb(45, 48, 61);
const GRASS: Color32 = Color32::from_rgb(25, 28, 37);
/// What is open on these pages.
#[derive(Default)]
pub struct Board { pub tab: usize, pub page: usize, /** The play on the board, and which of his own it is. */ pub draw: Option<(Option<usize>, Draw)>, /** The man picked out, and what the finger is moving: him, or a point of his route. */ pub man: usize, pub grab: Option<Option<usize>>, pub was: Vec<Draw>, pub sure: bool, pub say: (String, f32), /** Choosing a play to practice, and how practice was set up last. */ pub camp: Option<Camp> }
/// The codes a page of cards shows. Taken out of the book means off the list in games.
pub fn listed(tab: usize, own: &[Draw], out: &[String]) -> Vec<usize> { match tab { 0 => codes(false), 1 => codes(true), _ => (0..own.len()).map(|k| OWN + k).collect() }.into_iter().filter(|k| *k >= OWN || !out.iter().any(|n| n == coded(*k).name)).collect() }
impl App {
    /// Practice: pick a play, then run it as often as he likes.
    pub fn open_camp(&mut self, was: Option<Camp>) { self.open_plays(); self.board.camp = Some(Camp { runs: 0, good: 0, best: 0, ..was.unwrap_or_default() }); }
    pub fn open_plays(&mut self) { learn(&self.save.plays); self.board = Board { tab: self.board.tab, page: self.board.page, ..Default::default() }; self.screen = Screen::Plays; self.maker = None; self.cast(); }
    pub fn plays(&mut self, ui: &mut Ui, r: Rect, dt: f32) {
        if self.board.draw.is_some() { self.draw_play(ui, r, dt); return; }
        let u = unit(r); let e = edge(r, u); let x = r.left() + e; let p = self.back_drop(ui, r, dt, 0.86); text(&p, pos2(x, r.top() + 40.0 * u), Align2::LEFT_CENTER, if self.board.camp.is_some() { "PRACTICE" } else { "PLAYBOOK" }, black(48.0 * u), W);
        text(&p, pos2(x, r.top() + 76.0 * u), Align2::LEFT_CENTER, if self.board.camp.is_some() { "Pick a play. You run it over and over: with a defense or without, from anywhere, in slow motion too." } else if self.board.tab == 2 { "Plays you made. Tap one to change it. They show up in every game." } else { "Tap a play to put it in or take it out of your book. Copy one to change it into your own." }, semi(19.0 * u), SOFT);
        let n = [codes(false).len(), codes(true).len(), self.save.plays.len()]; for (k, name) in ["PASS", "RUN", "MY PLAYS"].iter().enumerate() { let w = 176.0 * u; let q = Rect::from_min_size(pos2(r.right() - e - (3 - k) as f32 * (w + 6.0 * u), r.top() + 22.0 * u), vec2(w, 46.0 * u)); let (hot, hit) = press(ui, q, ("booktab", k)); slab(&p, q, if self.board.tab == k { RED } else { mix(fade(W, 0.16), RED, hot) }); text(&p, q.center(), Align2::CENTER_CENTER, format!("{name}  {}", n[k]), black(24.0 * u), W); if hit { self.board.tab = k; self.board.page = 0; } }
        let tab = self.board.tab; let l: Vec<usize> = match tab { 0 => codes(false), 1 => codes(true), _ => (0..self.save.plays.len()).map(|k| OWN + k).collect() }; let camp = self.board.camp; let more = tab == 2 && camp.is_none(); let all = l.len() + more as usize; let pages = all.div_ceil(8).max(1); self.board.page = self.board.page.min(pages - 1);
        let gap = 12.0 * u; let w = (r.width() - e * 2.0 - gap * 3.0) / 4.0; let h = (r.height() - 176.0 * u - gap) / 2.0; let mut act: Option<(usize, bool)> = None; let mut fresh = false;
        for j in 0..8 { let i = self.board.page * 8 + j; if i >= all { break; } let q = Rect::from_min_size(pos2(x + (j % 4) as f32 * (w + gap), r.top() + 100.0 * u + (j / 4) as f32 * (h + gap)), vec2(w, h));
            if i == l.len() { let (hot, hit) = press(ui, q, ("play", j)); p.rect_filled(q, 8.0 * u, mix(fade(CARD, 0.8), DIM, hot)); p.rect_stroke(q, 8.0 * u, Stroke::new(2.0 * u, fade(W, 0.2 + hot * 0.6)), egui::StrokeKind::Inside); text(&p, q.center() - vec2(0.0, 14.0 * u), Align2::CENTER_CENTER, "+", black(80.0 * u), mix(GOLD, W, hot)); text(&p, q.center() + vec2(0.0, 40.0 * u), Align2::CENTER_CENTER, "NEW PLAY", black(28.0 * u), W); if hit { fresh = true; } continue; }
            let k = l[i]; let y = coded(k); let on = k >= OWN || camp.is_some() || !self.save.out.iter().any(|n| n == y.name); let cq = Rect::from_min_size(q.right_top() + vec2(-86.0, 8.0) * u, vec2(78.0, 38.0) * u); let (hot, hit) = press(ui, q, ("play", j)); let (hc, hitc) = if camp.is_some() { (0.0, false) } else { press(ui, cq, ("copy", j)) };
            crate::picks::card(&p, q, y, None, hot, u); if !on { p.rect_filled(q, 8.0 * u, fade(NAVY, 0.72)); text(&p, q.center(), Align2::CENTER_CENTER, "NOT IN YOUR BOOK", black(24.0 * u), SOFT); }
            if camp.is_none() { slab(&p, cq, mix(fade(NAVY, 0.9), RED, hc)); text(&p, cq.center(), Align2::CENTER_CENTER, "COPY", black(20.0 * u), W); } if hitc { act = Some((k, true)); } else if hit { act = Some((k, false)); } }
        if button(ui, &p, Rect::from_min_size(pos2(x, r.bottom() - 58.0 * u), vec2(130.0, 46.0) * u), "back", "BACK", DIM, u) { self.home(); return; }
        if pages > 1 { let c = pos2(r.center().x, r.bottom() - 35.0 * u); for (d, s) in [(-1i32, "<"), (1, ">")] { let q = Rect::from_center_size(c + vec2(d as f32 * 110.0 * u, 0.0), vec2(90.0, 46.0) * u); if button(ui, &p, q, ["bookprev", "booknext"][(d > 0) as usize], s, DIM, u) { self.board.page = (self.board.page as i32 + d).rem_euclid(pages as i32) as usize; } } text(&p, c, Align2::CENTER_CENTER, format!("{} / {pages}", self.board.page + 1), black(26.0 * u), W); }
        if fresh { let mut d = Draw::default(); d.name = format!("My Play {}", self.save.plays.len() + 1); d.go = Default::default(); self.board.draw = Some((None, d)); self.board.man = 0; }
        if let (Some((k, _)), Some(c)) = (act, camp) { self.try_play(k); if let Some(m) = &mut self.game { m.camp = Some(c); let rig = self.rig.clone(); again(m, &rig); } return; }
        if let Some((k, copy)) = act { if copy { let mut d = if k >= OWN { self.save.plays[k - OWN].clone() } else { Draw::from(coded(k)) }; d.name = format!("My {}", d.name).chars().take(18).collect(); self.board.draw = Some((None, d)); } else if k >= OWN { self.board.draw = Some((Some(k - OWN), self.save.plays[k - OWN].clone())); }
            else { let n = coded(k).name.to_string(); if let Some(i) = self.save.out.iter().position(|x| *x == n) { self.save.out.remove(i); } else if listed(tab, &[], &self.save.out).len() > 3 { self.save.out.push(n); } self.keep(); } self.board.man = 0; self.board.was.clear(); }
    }
    /// The board: drag a man to move him, drag on the grass to draw his route, or give him one from the list.
    fn draw_play(&mut self, ui: &mut Ui, r: Rect, dt: f32) {
        let u = unit(r); let e = edge(r, u); let x = r.left() + e; let p = self.back_drop(ui, r, dt, 0.90); let (which, mut d) = self.board.draw.clone().unwrap(); let old = d.clone(); let mut man = self.board.man.min(4);
        let f = Rect::from_min_max(pos2(x, r.top() + 14.0 * u), pos2(r.right() - e - 470.0 * u, r.bottom() - 68.0 * u)); p.rect_filled(f, 10.0 * u, GRASS); let pp = p.with_clip_rect(f);
        // Yards to the screen and back: 52 across, the line of scrimmage a quarter of the way up.
        let sx = f.width() / 53.0; let sy = f.height() / 42.0; let line = f.bottom() - 9.5 * sy; let at = |v: (f32, f32)| pos2(f.center().x + v.0 * sx, line - v.1 * sy); let back = |q: Pos2| ((q.x - f.center().x) / sx, (line - q.y) / sy);
        for k in -1..7 { let y = at((0.0, k as f32 * 5.0)).y; pp.line_segment([pos2(f.left(), y), pos2(f.right(), y)], Stroke::new(if k == 0 { 3.0 } else { 1.2 } * u, if k == 0 { fade(Color32::from_rgb(90, 150, 255), 0.9) } else { fade(W, 0.16) })); if k > 0 && k % 2 == 0 { text(&pp, pos2(f.left() + 8.0 * u, y - 11.0 * u), Align2::LEFT_CENTER, format!("{} YDS", k * 5), semi(15.0 * u), fade(W, 0.45)); } }
        for i in 0..5 { pp.rect_filled(Rect::from_center_size(at(((i as f32 - 2.0) * 1.7, -0.9)), vec2(22.0, 22.0) * u), 4.0 * u, fade(W, 0.55)); } let q = at((0.0, if d.gun { -4.9 } else { -2.5 })); pp.circle_filled(q, 13.0 * u, W); text(&pp, q, Align2::CENTER_CENTER, "QB", black(15.0 * u), NAVY);
        // Fingers.
        let i = ui.interact(f, Id::new("board"), Sense::click_and_drag()); let near = |d: &Draw, q: Pos2, man: usize| -> Option<(usize, Option<usize>)> { let mut l: Vec<(f32, usize, Option<usize>)> = (0..5).map(|k| (at(d.set[k]).distance(q), k, None)).collect(); if !d.run { l.extend(d.go[man].iter().enumerate().map(|(n, g)| (at((d.set[man].0 + g.0, d.set[man].1 + g.1)).distance(q) + 4.0 * u, man, Some(n)))); } l.into_iter().filter(|x| x.0 < 34.0 * u).min_by(|a, b| a.0.total_cmp(&b.0)).map(|x| (x.1, x.2)) };
        let press_at = ui.input(|i| i.pointer.press_origin());
        if i.drag_started() || i.clicked() { if let Some(q) = if i.clicked() { i.interact_pointer_pos() } else { press_at } { if let Some((k, n)) = near(&d, q, man) { man = k; if i.drag_started() { self.board.was.push(d.clone()); self.board.grab = Some(n); } } else if !d.run { // On the grass: his route gets a point there.
                self.board.was.push(d.clone()); let v = back(q); if d.go[man].len() < 8 { d.go[man].push((v.0 - d.set[man].0, v.1 - d.set[man].1)); } if i.drag_started() { self.board.grab = Some(Some(d.go[man].len() - 1)); } } } }
        if let (true, Some(q), Some(g)) = (i.dragged(), i.interact_pointer_pos(), self.board.grab) { let v = back(q); match g { None => d.set[man] = v, Some(n) => if let Some(z) = d.go[man].get_mut(n) { *z = (v.0 - d.set[man].0, v.1 - d.set[man].1); } } let name = d.name.clone(); let keep = d.set; d.tidy(); if g.is_some() { d.set = keep; } d.name = name; } if i.drag_stopped() { self.board.grab = None; }
        // The men and where they go.
        let tint = [Color32::from_rgb(255, 92, 92), Color32::from_rgb(90, 190, 255), Color32::from_rgb(110, 230, 130), Color32::from_rgb(255, 170, 70), Color32::from_rgb(214, 140, 255)]; let tag = ["X", "Z", "SL", "TE", "RB"];
        for k in (0..5).filter(|k| *k != man).chain([man]) { let s = at(d.set[k]); let me = k == man; if d.run { if k == 4 { crate::picks::arrow(&pp, &[s, at((d.hole * 0.8, -1.0)), at((d.hole * 1.25, 9.0))], 6.0 * u, tint[4]); } } else { let l: Vec<Pos2> = std::iter::once(s).chain(d.go[k].iter().map(|g| at((d.set[k].0 + g.0, d.set[k].1 + g.1)))).collect(); if l.len() > 1 { crate::picks::arrow(&pp, &l, if me { 6.5 } else { 4.0 } * u, fade(tint[k], if me { 1.0 } else { 0.75 })); if me { for q in &l[1..] { pp.circle(*q, 8.0 * u, NAVY, Stroke::new(2.5 * u, W)); } } } else { let c = s - vec2(0.0, 20.0 * u); pp.line_segment([c - vec2(13.0 * u, 0.0), c + vec2(13.0 * u, 0.0)], Stroke::new(4.0 * u, tint[k])); } }
            pp.circle(s, if me { 19.0 } else { 15.0 } * u, tint[k], Stroke::new(if me { 4.0 } else { 1.5 } * u, if me { GOLD } else { fade(W, 0.8) })); text(&pp, s, Align2::CENTER_CENTER, tag[k], black(16.0 * u), NAVY); }
        p.rect_stroke(f, 10.0 * u, Stroke::new(2.0 * u, fade(W, 0.3)), egui::StrokeKind::Inside); text(&p, f.center_top() + vec2(0.0, 16.0 * u), Align2::CENTER_CENTER, if d.run { "Drag a player to move him" } else { "Drag a player to move him.  Tap or drag on the field to draw his route." }, semi(17.0 * u), fade(W, 0.8));
        // The panel.
        let px = f.right() + 14.0 * u; let pw = r.right() - e - px; let slot = |k: f32| Rect::from_min_size(pos2(px, r.top() + (14.0 + k * 45.0) * u), vec2(pw, 40.0 * u)); crate::office::typed(ui, &p, slot(0.0), "Name", &mut d.name, 18, u);
        let mut k = d.run as usize; turn(row(ui, &p, slot(1.0), "Kind", ["Pass", "Run"][k], None, u), &mut k, 2); d.run = k == 1; let mut k = !d.gun as usize; turn(row(ui, &p, slot(2.0), "Quarterback", ["Shotgun", "Under center"][k], None, u), &mut k, 2); if d.gun != (k == 0) { d.gun = k == 0; let n = d.name.clone(); d.tidy(); d.name = n; }
        let now = SETS.iter().position(|s| s.1 == d.set); let mut k = now.unwrap_or(SETS.len()); turn(row(ui, &p, slot(3.0), "Formation", now.map_or("Your own", |k| SETS[k].0), None, u), &mut k, SETS.len()); if Some(k) != now && k < SETS.len() { d.set = SETS[k].1; }
        let mut act = 0;
        if d.run { let mut h = ((d.hole + 10.0) * 2.0).round() as u32; h = slide(ui, &p, slot(4.4), "Where he runs", &if d.hole.abs() < 0.3 { "Middle".into() } else { format!("{:.1} yd {}", d.hole.abs(), if d.hole < 0.0 { "left" } else { "right" }) }, h, 0, 40, u); d.hole = h as f32 * 0.5 - 10.0; text(&p, slot(5.6).left_center(), Align2::LEFT_CENTER, "The line and the receivers block for him.", semi(18.0 * u), SOFT); }
        else { let y = slot(4.15).top(); text(&p, pos2(px, y + 8.0 * u), Align2::LEFT_CENTER, format!("ROUTE FOR {}", ["LEFT RECEIVER", "RIGHT RECEIVER", "SLOT", "TIGHT END", "RUNNING BACK"][man]), black(22.0 * u), tint[man]); let bw = (pw - 12.0 * u) / 3.0; for (n, (name, go)) in TREE.iter().enumerate() { let q = Rect::from_min_size(pos2(px + (n % 3) as f32 * (bw + 6.0 * u), y + (26.0 + (n / 3) as f32 * 46.0) * u), vec2(bw, 41.0 * u)); let s = if d.set[man].0 > 0.0 { -1.0 } else { 1.0 }; let mine: Vec<(f32, f32)> = go.iter().map(|g| (g.0 * s, g.1)).collect(); let on = d.go[man] == mine; if button(ui, &p, q, &format!("route{n}"), &name.to_uppercase(), if on { RED } else { DIM }, u * 0.80) { self.board.was.push(d.clone()); d.go[man] = mine; let n = d.name.clone(); d.tidy(); d.name = n; } }
            let q = Rect::from_min_size(pos2(px + bw + 6.0 * u, y + (26.0 + 4.0 * 46.0) * u), vec2(bw * 2.0 + 6.0 * u, 41.0 * u)); if button(ui, &p, q, "flip play", "FLIP THE PLAY", DIM, u * 0.80) { act = 5; } }
        if d.run { if button(ui, &p, slot(6.8), "flip play", "FLIP THE PLAY", DIM, u) { act = 5; } }
        let hb = 50.0 * u; let half = (pw - 8.0 * u) / 2.0; let y = r.bottom() - 68.0 * u - hb; if button(ui, &p, Rect::from_min_size(pos2(px, y - hb - 8.0 * u), vec2(half, hb)), "undo play", "UNDO", DIM, u) { act = 1; } if button(ui, &p, Rect::from_min_size(pos2(px + half + 8.0 * u, y - hb - 8.0 * u), vec2(half, hb)), "delete play", if self.board.sure { "SURE?" } else { "DELETE" }, DIM, u) { act = 2; }
        if button(ui, &p, Rect::from_min_size(pos2(px, y), vec2(half, hb)), "try play", "TRY IT", GOLD, u) { act = 3; } if button(ui, &p, Rect::from_min_size(pos2(px + half + 8.0 * u, y), vec2(half, hb)), "save play", "SAVE", RED, u) { act = 4; } if button(ui, &p, Rect::from_min_size(pos2(x, r.bottom() - 58.0 * u), vec2(130.0, 46.0) * u), "back", "BACK", DIM, u) { act = 6; }
        if self.board.was.len() > 60 { self.board.was.remove(0); } if act != 0 && act != 2 { self.board.sure = false; }
        match act { 1 => if let Some(w) = self.board.was.pop() { d = Draw { name: d.name.clone(), ..w }; }, 5 => { self.board.was.push(d.clone()); d.hole = -d.hole; for q in &mut d.set { q.0 = -q.0; } for q in d.go.iter_mut().flatten() { q.0 = -q.0; } }
            2 => if self.board.sure { if let Some(k) = which { self.save.plays.remove(k); self.keep(); } self.board.tab = 2; self.open_plays(); return; } else { self.board.sure = true; } 6 => { self.open_plays(); return; }
            3 | 4 => { d.tidy(); let k = which.unwrap_or(self.save.plays.len()); if k < self.save.plays.len() { self.save.plays[k] = d.clone(); } else { self.save.plays.push(d.clone()); } learn(&self.save.plays); self.keep(); self.board.tab = 2; self.board.page = k / 8; if act == 4 { self.open_plays(); } else { self.board.draw = Some((Some(k), d)); self.board.man = man; self.try_play(OWN + k); } return; } _ => {} }
        let _ = old; self.board.draw = Some((which, d)); self.board.man = man;
    }
    /// Out on the field with it, over and over from the same spot, until he leaves.
    pub fn try_play(&mut self, code: usize) {
        let foe = (self.team + 1) % crate::teams::all().len(); let seed = self.seed(); self.start_match([foe, self.team], 1, 1, Who::Team, seed); let rig = self.rig.clone(); if let Some(m) = &mut self.game { m.trial = Some(code); m.t = 6.0; again(m, &rig); }
    }
}
/// The same play once more.
pub fn again(m: &mut Match, rig: &crate::body::Rig) {
    let Some(k) = m.trial else { return }; let c = m.camp.unwrap_or_default(); let g = &mut m.g; g.half = c.defend as u8 as _; g.has = if c.defend { 1 - g.mine } else { g.mine }; g.must = None; g.boot = None; g.quarter = 1; g.clock = g.length; g.play_clock = 25.0; g.at = SPOTS[c.spot].1; g.gain = (100.0 - g.at).min(10.0); g.down = 1; g.phase = Phase::Set; g.pick_plays(None); if c.defend { g.play = coded(k); } else { g.pick_plays(Some(k)); } g.line_up(rig); m.called = true; m.eye = glam::Vec3::ZERO; m.watch = None; m.note.1 = 0.0; }
/// Where on the field he practices.
const SPOTS: [(&str, f32); 4] = [("OWN 35", 35.0), ("MIDFIELD", 50.0), ("RED ZONE", 82.0), ("GOAL LINE", 96.0)];
/// Practice: one play over and over, his way.
#[derive(Clone, Copy, Default)]
pub struct Camp { /** He plays the defense against it. */ pub defend: bool, /** Nobody on the other side. */ pub alone: bool, pub slow: bool, pub spot: usize, pub runs: u32, pub good: u32, pub best: i32 }
impl Camp {
    /// With no defense out there, they stand and watch from the sideline.
    pub fn clear(&self, g: &mut crate::play::Game) { if !self.alone || self.defend { return; } for i in 11..22 { let m = &mut g.guys[i]; m.p = glam::vec2(crate::stadium::HW + 3.2, g.start - 9.0 + (i - 11) as f32 * 1.7); m.v = glam::Vec2::ZERO; m.yaw = std::f32::consts::FRAC_PI_2; m.foe = None; m.beat = 9.0; } /* His line has nobody to block and holds its ground. */ for m in &mut g.guys[..5] { m.foe = None; m.v.x = 0.0; m.v.y = m.v.y.clamp(0.0, 1.2); } }
    /// What came of it.
    pub fn tally(&mut self, g: &crate::play::Game) { self.runs += 1; let yards = g.say.split_once(" yard").and_then(|x| x.0.rsplit(' ').next()?.parse::<i32>().ok()).unwrap_or(0); let td = g.say.starts_with("Touchdown"); if yards > 0 || td { self.good += 1; } self.best = self.best.max(yards); }
}
/// The buttons down the side in practice. 1 runs it again, 2 goes back for another play.
pub fn camp_bar(ui: &Ui, p: &egui::Painter, r: Rect, u: f32, m: &mut Match) -> u8 {
    let Some(mut c) = m.camp else { return 0 }; let mut act = 0; let at = |k: usize| Rect::from_min_size(r.left_top() + vec2(14.0, 64.0 + k as f32 * 46.0) * u, vec2(196.0, 40.0) * u);
    if button(ui, p, at(0), "camp again", "RUN IT AGAIN", RED, u * 0.86) { act = 1; } if button(ui, p, at(1), "camp plays", "CHANGE PLAY", DIM, u * 0.86) { act = 2; }
    if button(ui, p, at(2), "camp side", if c.defend { "YOU: DEFENSE" } else { "YOU: OFFENSE" }, DIM, u * 0.86) { c.defend = !c.defend; act = 1; }
    if !c.defend && button(ui, p, at(3), "camp men", if c.alone { "DEFENSE: OFF" } else { "DEFENSE: ON" }, DIM, u * 0.86) { c.alone = !c.alone; act = 1; }
    if button(ui, p, at(4), "camp spot", SPOTS[c.spot].0, DIM, u * 0.86) { c.spot = (c.spot + 1) % SPOTS.len(); act = 1; } if button(ui, p, at(5), "camp slow", if c.slow { "SLOW MOTION" } else { "NORMAL SPEED" }, DIM, u * 0.86) { c.slow = !c.slow; }
    let name = m.trial.map_or("", |k| coded(k).name); let q = Rect::from_min_size(r.left_top() + vec2(124.0, 14.0) * u, vec2(262.0, 40.0) * u); slab(p, q, fade(NAVY, 0.8)); text(p, q.left_center() + vec2(18.0 * u, 0.0), Align2::LEFT_CENTER, name.to_uppercase(), black(22.0 * u), W); if c.runs > 0 { let q = at(6); slab(p, q, fade(NAVY, 0.8)); text(p, q.center(), Align2::CENTER_CENTER, format!("{} OF {}   BEST {}", c.good, c.runs, c.best), semi(18.0 * u), GOLD); }
    m.camp = Some(c); act
}
