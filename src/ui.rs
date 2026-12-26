//! The look of the menus: everything leans forward. Slanted plates, italic letters, and his team's color for what matters.
use crate::teams::Rgb;
use egui::{epaint::{Mesh, TextShape}, *};
pub const NAVY: Color32 = Color32::from_rgb(11, 13, 18);
pub const RED: Color32 = Color32::from_rgb(250, 14, 36);
pub const GOLD: Color32 = Color32::from_rgb(255, 199, 7);
pub const GREY: Color32 = Color32::from_rgb(152, 157, 170);
pub const TILE: Color32 = Color32::from_rgb(18, 20, 27);
/// Whichever of the two shows on black, or white.
pub fn bright(a: Color32, b: Color32) -> Color32 { [a, b].into_iter().find(|c| c.r() as f32 * 0.35 + c.g() as f32 * 0.55 + c.b() as f32 * 0.25 > 62.0).unwrap_or(Color32::WHITE) }
/// White, unless this is so light that only black reads.
pub fn on_dark(c: Color32) -> Color32 { if c.r() > 215 && c.g() > 215 && c.b() > 200 { NAVY } else { Color32::WHITE } }
pub fn rgb(c: Rgb) -> Color32 { Color32::from_rgb((c[0] * 255.0) as u8, (c[1] * 255.0) as u8, (c[2] * 255.0) as u8) }
pub fn fade(c: Color32, a: f32) -> Color32 { c.gamma_multiply(a.clamp(0.0, 1.0)) }
/// Black or white, whichever reads better on this.
pub fn on(c: Color32) -> Color32 { if c.r() as f32 * 0.35 + c.g() as f32 * 0.55 + c.b() as f32 * 0.10 > 150.0 { NAVY } else { Color32::WHITE } }
pub fn fonts(ctx: &Context) {
    let mut f = FontDefinitions::default();
    for (n, b) in [("semi", include_bytes!("../assets/fonts/Archivo-Label.ttf").as_slice()), ("bold", include_bytes!("../assets/fonts/Archivo-Bold.ttf")), ("black", include_bytes!("../assets/fonts/BarlowCondensed-ExtraBoldItalic.ttf")), ("heavy", include_bytes!("../assets/fonts/Barlow-ExtraBold.ttf")), ("heavyi", include_bytes!("../assets/fonts/Barlow-ExtraBoldItalic.ttf")), ("wide", include_bytes!("../assets/fonts/EncodeSansExpanded-Bold.ttf"))] { f.font_data.insert(n.into(), std::sync::Arc::new(FontData::from_static(b))); f.families.insert(FontFamily::Name(n.into()), vec![n.into(), "Ubuntu-Light".into(), "emoji-icon-font".into()]); }
    f.families.get_mut(&FontFamily::Proportional).unwrap().insert(0, "semi".into()); ctx.set_fonts(f);
}
pub fn semi(s: f32) -> FontId { FontId::new(s, FontFamily::Name("semi".into())) }
pub fn bold(s: f32) -> FontId { FontId::new(s, FontFamily::Name("bold".into())) }
/// The big letters.
pub fn black(s: f32) -> FontId { FontId::new(s * 1.12, FontFamily::Name("black".into())) }
/// How far everything leans, for each point of height.
pub const LEAN: f32 = 0.22;
/// The corners of a plate: leaning if it is a button or a row, one corner cut off if it is a whole panel.
fn shape(p: &Painter, r: Rect) -> Option<Vec<Pos2>> {
    let (w, h) = (r.width(), r.height()); let k = p.ctx().screen_rect(); let u = (k.height() / 720.0).min(k.width() / 1200.0); if h < 9.0 * u || w > k.width() * 0.93 || w < 2.0 { return None; }
    if h > 104.0 * u { let c = (h * 0.2).min(w * 0.2).min(26.0 * u); return Some(vec![r.left_top(), r.right_top() - vec2(c, 0.0), r.right_top() + vec2(0.0, c), r.right_bottom(), r.left_bottom() + vec2(c, 0.0), r.left_bottom() - vec2(0.0, c)]); }
    let d = vec2(h * LEAN * 0.5, 0.0); Some(vec![r.left_top() + d, r.right_top() + d, r.right_bottom() - d, r.left_bottom() - d])
}
/// A button, a row or a panel. The dark ones take a little of his team's color.
pub fn plate(p: &Painter, r: Rect, c: Color32) {
    let (hi, lo) = (c.r().max(c.g()).max(c.b()), c.r().min(c.g()).min(c.b())); let a = c.a() as f32 / 255.0; let c = if hi < 90 && hi - lo < 26 && a > 0.3 { let t = hue(); let k = 0.13 * a; let f = |x: u8, y: u8| (x as f32 + y as f32 * k).min(255.0 * a) as u8; Color32::from_rgba_premultiplied(f(c.r(), t.r()), f(c.g(), t.g()), f(c.b(), t.b()), c.a()) } else { c };
    match shape(p, r) { Some(l) => { let e = (l[0], l[1]); p.add(Shape::convex_polygon(l, c, Stroke::NONE)); if r.height() > 24.0 && r.width() > 40.0 { p.line_segment([e.0 + vec2(0.0, 0.5), e.1 + vec2(0.0, 0.5)], Stroke::new(1.0, fade(Color32::WHITE, 0.13 * a))); } } None => { p.rect_filled(r, 0.0, c); } }
}
/// The edge of one.
pub fn rim(p: &Painter, r: Rect, s: Stroke) { match shape(p, r) { Some(l) => { p.add(Shape::closed_line(l, s)); } None => { p.rect_stroke(r, 0.0, s, StrokeKind::Inside); } } }
pub fn slab(p: &Painter, r: Rect, c: Color32) { plate(p, r, c); }
pub fn frame(p: &Painter, r: Rect, s: Stroke) { rim(p, r, s); }
/// What the whole menu shares: his team's color, how long this screen has been up, what was just pressed and what should be heard.
pub struct Mood { pub hue: Color32, pub lit: Color32, pub age: f32, /** Seconds drawn so far. */ pub clock: f32, pub quiet: bool, /** For recordings: what to point at, and whether to press it. */ pub act: Option<(Id, bool)>, pub hits: Vec<(Rect, f32, bool)>, pub heard: Vec<(&'static str, f32)>, over: Option<Id> }
thread_local! { pub static MOOD: std::cell::RefCell<Mood> = const { std::cell::RefCell::new(Mood { hue: RED, lit: RED, age: 9.0, clock: 0.0, act: None, quiet: false, hits: vec![], heard: vec![], over: None }) }; }
/// His team's color, dark enough for white letters.
pub fn hue() -> Color32 { MOOD.with_borrow(|m| m.hue) }
/// His team's color, light enough to show on black.
pub fn lit() -> Color32 { MOOD.with_borrow(|m| m.lit) }
pub fn paint_with(main: Color32, second: Color32) {
    let bright_ = |c: Color32| c.r() as f32 * 0.35 + c.g() as f32 * 0.55 + c.b() as f32 * 0.10; let vivid = |c: Color32| c.r().max(c.g()).max(c.b()) - c.r().min(c.g()).min(c.b());
    let pick = [main, second].into_iter().filter(|c| vivid(*c) > 24 && vivid(*c) as f32 > 0.35 * c.r().max(c.g()).max(c.b()) as f32).find(|c| (9.0..165.0).contains(&bright_(*c))).or([main, second].into_iter().find(|c| vivid(*c) > 45)).unwrap_or(RED); let b = bright_(pick); let pick = if b > 148.0 { mix(Color32::BLACK, pick, 148.0 / b) } else if b < 42.0 { let k = pick.r().max(pick.g()).max(pick.b()).max(1) as f32; let f = |x: u8| (x as f32 * (170.0 / k).min(1.7)).min(255.0) as u8; Color32::from_rgb(f(pick.r()), f(pick.g()), f(pick.b())) } else { pick };
    MOOD.with_borrow_mut(|m| { m.hue = pick; m.lit = bright(main, second); });
}
pub fn hear(n: &'static str, v: f32) { MOOD.with_borrow_mut(|m| if !m.quiet { m.heard.push((n, v)); }) }
/// 0 to 1 as a screen comes up, `after` that many seconds.
pub fn come(after: f32) -> f32 { let k = MOOD.with_borrow(|m| ((m.age - after) / 0.34).clamp(0.0, 1.0)); 1.0 - (1.0 - k).powi(3) }
/// The name of a screen, on a slash of his team's color that shoots in.
pub fn title(p: &Painter, at: Pos2, s: impl ToString, size: f32) -> Rect {
    let k = come(0.10); let g = p.layout_no_wrap(s.to_string().to_uppercase(), black(size), Color32::WHITE); let h = size * 1.08; let at = at - vec2(0.0, size * 0.10); let w = g.size().x + size * 0.9; let left = p.ctx().screen_rect().left() - h; let r = Rect::from_min_max(pos2(left, at.y - h * 0.5), pos2(left + (at.x + w - left) * k, at.y + h * 0.5));
    let d = h * LEAN * 0.5; let quad = |a: f32, b: f32, c: Color32| { p.add(Shape::convex_polygon(vec![pos2(a + d, r.top()), pos2(b + d, r.top()), pos2(b - d, r.bottom()), pos2(a - d, r.bottom())], c, Stroke::NONE)); };
    quad(r.left(), r.right(), hue()); let k2 = come(0.18); for i in 0..3 { let x = r.right() + (9.0 + i as f32 * 17.0 * k2) * size / 48.0; quad(x, x + (9.0 - i as f32 * 2.0) * size / 48.0, fade(lit(), (0.95 - i as f32 * 0.3) * k2)); }
    let q = Rect::from_min_size(pos2(at.x - (1.0 - k) * 90.0, at.y - g.size().y * 0.5), g.size()); p.galley(q.min, g, Color32::WHITE); q
}
/// Slashes of his team's color that cross the glass and uncover a new screen, and the flash on what was pressed.
pub fn overlay(ctx: &Context, dt: f32) {
    let (age, hits, a, b) = MOOD.with_borrow_mut(|m| { m.age += dt; m.clock += dt; for h in &mut m.hits { h.1 += dt; } m.hits.retain(|h| h.1 < 0.34); (m.age, m.hits.clone(), m.hue, m.lit) }); let p = ctx.layer_painter(LayerId::new(Order::Foreground, Id::new("wipe"))); let r = ctx.screen_rect();
    for (q, t, big) in hits { let k = 1.0 - (1.0 - t / 0.34f32).powi(3); let f = 1.0 - k; let u = r.height() / 720.0; if let Some(l) = shape(&p, q.expand2(vec2(14.0, 9.0) * u * k)) { p.add(Shape::closed_line(l, Stroke::new((1.0 + 3.0 * f) * u, fade(Color32::WHITE, f * 0.9)))); } if let Some(l) = shape(&p, q) { p.add(Shape::convex_polygon(l, fade(Color32::WHITE, f * f * if big { 0.55 } else { 0.40 }), Stroke::NONE)); } }
    if age > 0.62 { return; } let lean = r.height() * LEAN; let wide = r.width() + lean * 2.0;
    for (i, c) in [mix(NAVY, a, 0.45), b, a].into_iter().enumerate() { let t = ((age - (2 - i) as f32 * 0.055) / 0.42).clamp(0.0, 1.0); let k = 1.0 - (1.0 - t).powf(1.8); let x = r.left() - lean + wide * k; if k >= 1.0 { continue; } p.add(Shape::convex_polygon(vec![pos2(x + lean, r.top()), pos2(r.right() + lean * 2.0, r.top()), pos2(r.right() + lean, r.bottom()), pos2(x, r.bottom())], c, Stroke::NONE)); }
}
/// A soft change from one color to another, left to right or top to bottom.
pub fn blend(p: &Painter, r: Rect, a: Color32, b: Color32, down: bool) { let mut m = Mesh::default(); let (tr, bl) = if down { (a, b) } else { (b, a) }; m.colored_vertex(r.left_top(), a); m.colored_vertex(r.right_top(), tr); m.colored_vertex(r.right_bottom(), b); m.colored_vertex(r.left_bottom(), bl); m.add_triangle(0, 1, 2); m.add_triangle(0, 2, 3); p.add(m); }
pub fn text(p: &Painter, at: Pos2, a: Align2, s: impl ToString, f: FontId, c: Color32) -> Rect { p.text(at, a, s, f, c) }
/// Text with a dark edge, for reading over the field.
pub fn sharp(p: &Painter, at: Pos2, a: Align2, s: &str, f: FontId, c: Color32) -> Rect { let g = p.layout_no_wrap(s.into(), f, c); let r = a.anchor_size(at, g.size()); let e = (g.size().y * 0.035).max(1.0); for d in [vec2(-e, 0.0), vec2(e, 0.0), vec2(0.0, -e), vec2(0.0, e), vec2(e, e * 1.6)] { p.add(TextShape::new(r.min + d, g.clone(), c).with_override_text_color(fade(NAVY, c.a() as f32 / 255.0 * 0.8))); } p.galley(r.min, g, c); r }
/// Anything that can be pressed. Returns how lit it is, 0 to 1, and whether it was.
pub fn press(ui: &Ui, r: Rect, id: impl std::hash::Hash) -> (f32, bool) { let i = ui.interact(r, Id::new(id), Sense::click()); let (at, go) = FOCUS.with_borrow_mut(|f| { f.next.push((i.id, r)); let at = f.on && f.now == Some(i.id); (at, at && std::mem::take(&mut f.go)) }); if at { let t = ui.input(|i| i.time) as f32; ui.ctx().layer_painter(LayerId::new(Order::Foreground, Id::new("focus"))).rect_stroke(r.expand(3.0), 5.0, Stroke::new(2.5, fade(GOLD, 0.75 + 0.25 * (t * 5.0).sin())), StrokeKind::Outside); } let (at, go) = MOOD.with_borrow_mut(|m| match m.act { Some((a, tap)) if a == i.id => { if tap { m.act = None; } (true, go || tap) } _ => (at, go) }); let k = ui.ctx().animate_bool_with_time(i.id, at || i.hovered() || i.is_pointer_button_down_on(), 0.09); let hit = i.clicked() || go;
    let small = r.width() < r.height() * 1.7; let is = |l: &[&str]| l.iter().any(|n| Id::new(n) == i.id); let warm = at || i.hovered() && ui.input(|i| !i.pointer.any_down() && !i.any_touches());
    MOOD.with_borrow_mut(|m| { if m.quiet { return; } if hit { let go = is(&["go", "kick", "kickoff", "play", "find game", "start", "done", "sign up", "draft"]); m.hits.push((r, 0.0, go)); m.heard.push(if is(&["back", "leave", "cancel", "no", "close", "exit", "quit"]) { ("ui-back", 0.8) } else if go { ("ui-go", 0.95) } else if small { ("ui-flick", 0.7) } else { ("ui-tap", 0.8) }); m.over = Some(i.id); } else if warm && m.over != Some(i.id) { m.over = Some(i.id); m.heard.push(("ui-move", 0.55)); } else if !warm && m.over == Some(i.id) { m.over = None; } });
    (k, hit) }
/// What the controller has picked out on the screen. Every button there can be reached, by where it stands.
#[derive(Default)] pub struct Focus { pub on: bool, main: Option<Id>, now: Option<Id>, go: bool, last: Vec<(Id, Rect)>, next: Vec<(Id, Rect)> }
thread_local! { pub static FOCUS: std::cell::RefCell<Focus> = Default::default(); }
/// The button to go to from `a` that way: the nearest one, and those straight ahead count as nearer.
fn toward(a: Rect, d: Vec2, l: &[(Id, Rect)]) -> Option<Id> { let c = a.center(); l.iter().filter_map(|(i, r)| { let gap = |lo: f32, hi: f32, x0: f32, x1: f32| (lo - x1).max(x0 - hi).max(0.0); let v = r.center() - c; let on = v.dot(d); if on < 4.0 || *r == a { return None; } let (ahead, off) = if d.x != 0.0 { (gap(r.left(), r.right(), a.left(), a.right()), gap(r.top(), r.bottom(), a.top(), a.bottom())) } else { (gap(r.top(), r.bottom(), a.top(), a.bottom()), gap(r.left(), r.right(), a.left(), a.right())) }; let side = (v - d * on).length(); if off > ahead * 3.0 + 40.0 { return None; } Some((*i, ahead + off * 2.5 + side * 0.25 + on * 0.05)) }).min_by(|x, y| x.1.total_cmp(&y.1)).map(|x| x.0) }
/// Before a frame is drawn: moves the pick. `menu` is false while he is running with the ball.
pub fn steer(pad: &crate::pad::Pad, touched: bool, menu: bool) { use crate::pad::B; FOCUS.with_borrow_mut(|f| { f.last = std::mem::take(&mut f.next); f.go = false; /* The main thing on a screen is picked out as soon as it comes up. */ let main = [Id::new("go"), Id::new(("card", 0usize))].into_iter().find(|m| f.last.iter().any(|l| l.0 == *m)); if main != f.main { f.main = main; if main.is_some() { f.now = main; } } if touched { f.on = false; } if !menu || !pad.on() { f.on = false; return; } let d = vec2(pad.step.x, pad.step.y); let here = f.now.and_then(|n| f.last.iter().find(|l| l.0 == n)).copied();
    if d != Vec2::ZERO || pad.hit(B::South) || pad.idle < 0.05 { let was = f.on; f.on = true; if here.is_none() { f.now = f.main.or(f.last.first().map(|l| l.0)); } else if let (Some(h), true) = (here, was) { if d != Vec2::ZERO { if let Some(n) = toward(h.1, d, &f.last) { f.now = Some(n); } } } if was && pad.hit(B::South) && here.is_some() { f.go = true; } } }); }
pub fn mix(a: Color32, b: Color32, k: f32) -> Color32 { let l = |x: u8, y: u8| (x as f32 + (y as f32 - x as f32) * k) as u8; Color32::from_rgba_premultiplied(l(a.r(), b.r()), l(a.g(), b.g()), l(a.b(), b.b()), l(a.a(), b.a())) }

// Every icon's place on the sheet.
pub const I_BALL: usize = 0; pub const I_HELMET: usize = 1; pub const I_PLAYER: usize = 2; pub const I_TROPHY: usize = 3; pub const I_COG: usize = 4; pub const I_TEAM: usize = 5; pub const I_OFFICE: usize = 6; pub const I_MONEY: usize = 7; pub const I_TRADE: usize = 8; pub const I_CALENDAR: usize = 9; pub const I_PAD: usize = 10; pub const I_CAMERA: usize = 11; pub const I_MEDAL: usize = 12; pub const I_WHISTLE: usize = 13; pub const I_SHIRT: usize = 14; pub const I_TRAIN: usize = 15; pub const I_BRUSH: usize = 16; pub const I_PODIUM: usize = 17; pub const I_SHIELD: usize = 18; pub const I_RUN: usize = 19; pub const I_GLOVE: usize = 20; pub const I_SHOE: usize = 21; pub const I_FACE: usize = 22; pub const I_LIST: usize = 23; pub const I_CHART: usize = 24; pub const I_ARENA: usize = 25; pub const I_PHOTO: usize = 26; pub const I_SOUND: usize = 27; pub const I_TRASH: usize = 28; pub const I_BACK: usize = 29; pub const I_PLAY: usize = 30; pub const I_FILM: usize = 31; pub const I_FLAG: usize = 32; pub const I_PENCIL: usize = 33; pub const I_EYE: usize = 34; pub const I_HAIR: usize = 35; pub const I_LEG: usize = 36; pub const I_DICE: usize = 37; pub const I_WATCH: usize = 38; pub const I_EXIT: usize = 39;
/// A white picture from the icon sheet, in any color.
pub fn icon(p: &Painter, c: Pos2, s: f32, k: usize, col: Color32) { let id = Id::new("icons"); let t = p.ctx().data(|d| d.get_temp::<TextureHandle>(id)).or_else(|| { let i = image::load_from_memory(include_bytes!("../assets/icons.png")).ok()?.to_rgba8(); let t = p.ctx().load_texture("icons", ColorImage::from_rgba_unmultiplied([i.width() as usize, i.height() as usize], &i), TextureOptions { mipmap_mode: Some(TextureFilter::Linear), ..TextureOptions::LINEAR }); p.ctx().data_mut(|d| d.insert_temp(id, t.clone())); Some(t) }); if let Some(t) = t { let (x, y) = ((k % 8) as f32 / 8.0, (k / 8) as f32 / 5.0); p.image(t.id(), Rect::from_center_size(c, Vec2::splat(s)), Rect::from_min_size(pos2(x, y), vec2(0.125, 0.2)), col); } }
/// A slanted button with an icon.
pub fn chip(ui: &Ui, p: &Painter, r: Rect, id: &str, k: usize, s: &str, c: Color32, u: f32) -> bool { let (h, hit) = press(ui, r, id); let c = mix(c, Color32::WHITE, h * 0.18); slab(p, r, c); let g = p.layout_no_wrap(s.into(), black(26.0 * u), on(c)); let i = r.height() * 0.62; let w = g.size().x + i + 9.0 * u; let x = r.center().x - w * 0.5; icon(p, pos2(x + i * 0.5, r.center().y), i, k, on(c)); p.galley(pos2(x + i + 9.0 * u, r.center().y - g.size().y * 0.5), g, on(c)); hit }

/// A box with the code of a color: shows the one in use, and gives back another when he types or pastes it.
pub fn hex_box(ui: &mut Ui, q: Rect, id: impl std::hash::Hash, now: Rgb, u: f32) -> Option<usize> {
    let id = egui::Id::new(("hex", id)); let c = rgb(now); let shown = format!("#{:02X}{:02X}{:02X}", c.r(), c.g(), c.b()); let held = id.with("held"); let on = ui.memory(|m| m.has_focus(id)) || ui.data(|d| d.get_temp::<bool>(held)).unwrap_or(false);
    let mut s = if on { ui.data(|d| d.get_temp::<String>(id)).unwrap_or(shown.clone()) } else { shown.clone() }; let good = crate::teams::code(&s).is_some();
    let r = ui.put(q, egui::TextEdit::singleline(&mut s).id(id).font(semi(18.0 * u)).horizontal_align(egui::Align::Center).vertical_align(egui::Align::Center).text_color(if good { Color32::WHITE } else { Color32::from_rgb(255, 130, 120) }).background_color(Color32::from_rgb(34, 36, 47)));
    // Whatever was there goes at the first letter typed.
    if r.gained_focus() { let mut st = egui::TextEdit::load_state(ui.ctx(), id).unwrap_or_default(); st.cursor.set_char_range(Some(egui::text::CCursorRange::two(egui::text::CCursor::new(0), egui::text::CCursor::new(s.chars().count())))); st.store(ui.ctx(), id); }
    let l: String = s.chars().filter(|c| c.is_ascii_hexdigit()).take(6).collect::<String>().to_uppercase(); let out = if r.changed() && l.len() == 6 || r.lost_focus() && l.len() == 3 { crate::teams::code(&l) } else { None };
    let still = r.has_focus(); ui.data_mut(|d| { d.insert_temp(id, l.clone()); d.insert_temp(held, still); }); out.filter(|_| format!("#{l}") != shown)
}
