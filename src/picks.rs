//! Choosing the play: a card for each with everyone's route on it.
use crate::{app::App, book::*, game::Match, play::Act, ui::*};
use egui::{pos2, vec2, Align2, Color32, Painter, Pos2, Rect, Shape, Stroke, Ui};
const W: Color32 = Color32::WHITE;
/// A line with rounded turns and an arrow at its end.
fn arrow(p: &Painter, l: &[Pos2], wide: f32, c: Color32) {
    if l.len() < 2 { return; } let mut q = vec![l[0]]; for i in 1..l.len() - 1 { let (a, b, d) = (l[i - 1], l[i], l[i + 1]); let k = |x: Pos2| b + (x - b).normalized() * (x.distance(b) * 0.4).min(wide * 5.0); let (s, e) = (k(a), k(d)); for n in 0..=4 { let t = n as f32 / 4.0; q.push(s.lerp(b, t).lerp(b.lerp(e, t), t)); } } q.push(l[l.len() - 1]);
    let e = q[q.len() - 1]; let d = (e - l[l.len() - 2]).normalized(); let s = vec2(-d.y, d.x) * wide * 2.2; p.add(Shape::line(q, Stroke::new(wide, c))); p.add(Shape::convex_polygon(vec![e + d * wide * 4.0, e + s, e - s], c, Stroke::NONE));
}
/// The play as a coach draws it. `mine` is the receiver he plays.
fn offense(p: &Painter, r: Rect, y: &Play, mine: Option<usize>) {
    let u = r.width() / 48.0; let at = |x: f32, up: f32| pos2((r.center().x + x * u).clamp(r.left() + u, r.right() - u), (r.bottom() - (up + 8.0) * r.height() / 27.0).clamp(r.top() + 2.0 * u, r.bottom()));
    p.line_segment([at(-30.0, 0.0), at(30.0, 0.0)], Stroke::new(u * 0.2, fade(W, 0.35)));
    for i in 0..5 { let c = at((i as f32 - 2.0) * 1.9, -0.8); p.rect_filled(Rect::from_center_size(c, vec2(1.4, 1.4) * u), 0.0, fade(W, 0.55)); }
    let deep = if y.kind == Kind::Kick { -8.6 } else if y.kind == Kind::Punt { -11.0 } else if y.gun { -4.9 } else { -2.4 }; let q = at(0.0, deep); p.circle_filled(q, 0.85 * u, W);
    for i in 0..5 { let s = y.set[i]; let me = mine == Some(i); let c = if me { GOLD } else { W }; let mut l = vec![at(s.0, s.1)]; if let Kind::Run(h) = y.kind { if i == 4 { l.push(at(h * 0.8, -1.0)); l.push(at(h * 1.25, 8.0)); } } l.extend(y.go[i].iter().map(|g| at(s.0 + g.0, s.1 + g.1)));
        let lit = me || matches!(y.kind, Kind::Run(_)) && i == 4; arrow(p, &l, if lit { 0.55 } else { 0.38 } * u, if me { GOLD } else if lit { RED } else { fade(W, 0.85) }); p.circle_filled(l[0], if me { 1.1 } else { 0.85 } * u, c); }
}
fn defense(p: &Painter, r: Rect, c: Cover) {
    let u = r.width() / 48.0; let at = |x: f32, up: f32| pos2(r.center().x + x * u, r.bottom() - (up + 3.0) * r.height() / 29.0); p.line_segment([at(-23.0, 0.0), at(23.0, 0.0)], Stroke::new(u * 0.2, fade(W, 0.35)));
    let cloud = |x: f32, y: f32, w: f32, h: f32, k: Color32| { p.add(Shape::ellipse_filled(at(x, y), vec2(w * u, h * r.height() / 29.0), fade(k, 0.45))); };
    let (deep, low) = (Color32::from_rgb(60, 120, 235), Color32::from_rgb(235, 190, 50)); let rush: &[f32] = if c == Cover::Blitz { &[-7.0, -4.5, -1.4, 1.4, 4.5, 7.0] } else { &[-4.5, -1.4, 1.4, 4.5] };
    match c { Cover::Two => { cloud(-11.5, 20.0, 10.0, 4.2, deep); cloud(11.5, 20.0, 10.0, 4.2, deep); for x in [-18.0, -9.0, 0.0, 9.0, 18.0] { cloud(x, 8.5, 4.0, 3.0, low); } } Cover::Three => { for x in [-15.5, 0.0, 15.5] { cloud(x, 20.5, 7.2, 4.2, deep); } for x in [-14.0, -5.0, 5.0, 14.0] { cloud(x, 8.5, 4.2, 3.0, low); } }
        _ => { let far = if c == Cover::Goal { 4.0 } else { 9.0 }; for x in [-18.0, 18.0, -9.0, 6.0] { p.add(Shape::dashed_line(&[at(x, 2.0), at(x, far)], Stroke::new(0.4 * u, W), u, u * 0.7)); p.circle_filled(at(x, far), 0.9 * u, W); } if c == Cover::Man { cloud(0.0, 20.5, 11.0, 4.2, deep); } } }
    for x in rush { arrow(p, &[at(*x, 3.4), at(*x * 0.8, 0.2)], 0.45 * u, RED); }
}
impl App {
    /// The board of plays over the field. True once he has chosen.
    pub fn picking(&mut self, ui: &mut Ui, r: Rect, m: &mut Match, look: bool) -> bool {
        let u = (r.height() / 720.0).min(r.width() / 1200.0); let p = ui.painter().clone(); let off = m.g.on_offense(); let solo = m.g.solo.is_some(); let c = r.center().x; p.rect_filled(self.glass(r), 0.0, fade(NAVY, 0.80));
        let head = if off { "PICK YOUR PLAY" } else { "PICK YOUR DEFENSE" }; text(&p, pos2(c - 558.0 * u, r.top() + 88.0 * u), Align2::LEFT_CENTER, head, black(44.0 * u), W);
        let to_go = m.g.gain.ceil().max(1.0) as u32; let down = ["1ST", "2ND", "3RD", "4TH"][(m.g.down.clamp(1, 4) - 1) as usize]; let goal = m.g.at + m.g.gain >= 100.0; let left = (100.0 - m.g.at).round() as u32; let spot = if goal { format!("{down} & GOAL AT THE {left}") } else { format!("{down} & {to_go}, {left} YARDS TO SCORE") };
        let n = if !off { 1 } else if solo { 2 } else { 3 }; if m.menu >= n { m.menu = 0; }
        if off { for k in 0..n { let q = Rect::from_min_size(pos2(c + (558.0 - (n - k) as f32 * 142.0) * u, r.top() + 66.0 * u), vec2(136.0, 46.0) * u); let (hot, hit) = press(ui, q, ("tab", k)); slab(&p, q, if k == m.menu { RED } else { mix(fade(W, 0.16), RED, hot) }); text(&p, q.center(), Align2::CENTER_CENTER, ["PASS", "RUN", "KICK"][k], black(26.0 * u), W); if hit { m.menu = k; } } }
        text(&p, pos2(c - 558.0 * u + if off { 372.0 } else { 450.0 } * u, r.top() + 91.0 * u), Align2::LEFT_CENTER, spot, semi(22.0 * u), GOLD);
        let l: Vec<(&str, usize)> = if !off { COVERS.iter().enumerate().map(|(k, x)| (x.0, k)).collect() } else { match m.menu { 0 => (0..8).map(|k| (PLAYS[k].name, k)).collect(), 1 => (8..12).map(|k| (PLAYS[k].name, k)).collect(), _ => vec![("Punt", 100), ("Field Goal", 101)] } };
        let mine = solo.then(|| m.g.guys.iter().position(|g| g.me)).flatten().filter(|i| (6..11).contains(i)).map(|i| i - 6); let mut done = false;
        for (j, (name, code)) in l.into_iter().enumerate() {
            let q = Rect::from_min_size(pos2(c + (-558.0 + (j % 4) as f32 * 282.0) * u, r.top() + (136.0 + (j / 4) as f32 * 222.0) * u), vec2(270.0, 212.0) * u); let (hot, hit) = press(ui, q, ("card", j)); let hot = if look && j == 1 { 1.0 } else { hot };
            p.rect_filled(q, 8.0 * u, mix(Color32::from_rgb(24, 66, 40), Color32::from_rgb(34, 96, 56), hot)); let d = Rect::from_min_max(q.min + vec2(6.0, 8.0) * u, q.max - vec2(6.0, 46.0) * u); for k in 1..5 { let y = q.top() + k as f32 * 34.0 * u; p.line_segment([pos2(q.left(), y), pos2(q.right(), y)], Stroke::new(u, fade(W, 0.10))); }
            if off { offense(&p, d, match code { 100 => &PUNT, 101 => &KICK, k => &PLAYS[k] }, mine); } else { defense(&p, d, COVERS[code].2); }
            let b = Rect::from_min_max(pos2(q.left(), q.bottom() - 38.0 * u), q.max); p.rect_filled(b, 8.0 * u, mix(NAVY, RED, hot)); text(&p, b.center(), Align2::CENTER_CENTER, name.to_uppercase(), black(25.0 * u), W); p.rect_stroke(q, 8.0 * u, Stroke::new(2.0 * u, mix(fade(W, 0.25), GOLD, hot)), egui::StrokeKind::Inside);
            if hit { m.g.pick_plays(Some(code)); m.g.line_up(&self.rig); done = true; }
        }
        if mine.is_some() && off { text(&p, pos2(c - 558.0 * u, r.top() + 590.0 * u), Align2::LEFT_CENTER, "YOU ARE THE GOLD ONE", semi(20.0 * u), GOLD); }
        done
    }
    /// Lined up: every route drawn on the grass, his own in gold.
    pub fn routes(&self, p: &Painter, r: Rect, m: &Match, vp: glam::Mat4) {
        if m.g.play.kind != Kind::Pass { return; } let k = ((m.g.t - 0.1) / 0.3).clamp(0.0, 1.0);
        for i in 6..11 { let g = &m.g.guys[i]; let mine = i == m.g.ctl; let mut l: Vec<Pos2> = vec![]; let mut a = g.p; for b in &g.route { let n = (a.distance(*b) / 1.0).ceil().max(1.0) as usize; for s in 0..=n { let w = a.lerp(*b, s as f32 / n as f32); let q = vp * w.extend(0.03).extend(1.0); if q.w > 0.4 { l.push(pos2(r.center().x + q.x / q.w * r.width() * 0.5, r.center().y - q.y / q.w * r.height() * 0.5)); } } a = *b; }
            if l.len() > 1 { p.add(Shape::line(l, Stroke::new(r.height() * if mine { 0.008 } else { 0.004 }, fade(if mine { GOLD } else { W }, k * if mine { 0.95 } else { 0.5 })))); } }
    }
    pub fn snap_now(m: &mut Match) { m.g.act(Act::Snap); }
}
