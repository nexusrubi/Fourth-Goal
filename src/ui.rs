//! The look of the menus: slanted slabs, heavy condensed letters, and the logo's own red, white, gold and navy.
use crate::teams::Rgb;
use egui::{epaint::{Mesh, TextShape}, *};
pub const NAVY: Color32 = Color32::from_rgb(1, 8, 30);
pub const RED: Color32 = Color32::from_rgb(250, 14, 36);
pub const GOLD: Color32 = Color32::from_rgb(255, 199, 7);
pub const GREY: Color32 = Color32::from_rgb(150, 160, 182);
pub fn rgb(c: Rgb) -> Color32 { Color32::from_rgb((c[0] * 255.0) as u8, (c[1] * 255.0) as u8, (c[2] * 255.0) as u8) }
pub fn fade(c: Color32, a: f32) -> Color32 { c.gamma_multiply(a.clamp(0.0, 1.0)) }
/// Black or white, whichever reads better on this.
pub fn on(c: Color32) -> Color32 { if c.r() as f32 * 0.35 + c.g() as f32 * 0.55 + c.b() as f32 * 0.10 > 150.0 { NAVY } else { Color32::WHITE } }
pub fn fonts(ctx: &Context) {
    let mut f = FontDefinitions::default();
    for (n, b) in [("semi", include_bytes!("../assets/fonts/BarlowCondensed-SemiBold.ttf").as_slice()), ("bold", include_bytes!("../assets/fonts/BarlowCondensed-BoldItalic.ttf")), ("black", include_bytes!("../assets/fonts/BarlowCondensed-ExtraBoldItalic.ttf")), ("heavy", include_bytes!("../assets/fonts/Barlow-ExtraBold.ttf")), ("heavyi", include_bytes!("../assets/fonts/Barlow-ExtraBoldItalic.ttf")), ("wide", include_bytes!("../assets/fonts/EncodeSansExpanded-Bold.ttf"))] { f.font_data.insert(n.into(), std::sync::Arc::new(FontData::from_static(b))); f.families.insert(FontFamily::Name(n.into()), vec![n.into(), "Ubuntu-Light".into(), "emoji-icon-font".into()]); }
    f.families.get_mut(&FontFamily::Proportional).unwrap().insert(0, "semi".into()); ctx.set_fonts(f);
}
pub fn semi(s: f32) -> FontId { FontId::new(s, FontFamily::Name("semi".into())) }
pub fn bold(s: f32) -> FontId { FontId::new(s, FontFamily::Name("bold".into())) }
pub fn black(s: f32) -> FontId { FontId::new(s, FontFamily::Name("black".into())) }
/// A slab leaning like the letters in the logo.
pub fn slab(p: &Painter, r: Rect, c: Color32) { let k = r.height() * 0.21; p.add(Shape::convex_polygon(vec![r.left_top() + vec2(k, 0.0), r.right_top() + vec2(k, 0.0), r.right_bottom(), r.left_bottom()], c, Stroke::NONE)); }
pub fn frame(p: &Painter, r: Rect, s: Stroke) { let k = r.height() * 0.21; p.add(Shape::closed_line(vec![r.left_top() + vec2(k, 0.0), r.right_top() + vec2(k, 0.0), r.right_bottom(), r.left_bottom()], s)); }
/// A soft change from one color to another, left to right or top to bottom.
pub fn blend(p: &Painter, r: Rect, a: Color32, b: Color32, down: bool) { let mut m = Mesh::default(); let (tr, bl) = if down { (a, b) } else { (b, a) }; m.colored_vertex(r.left_top(), a); m.colored_vertex(r.right_top(), tr); m.colored_vertex(r.right_bottom(), b); m.colored_vertex(r.left_bottom(), bl); m.add_triangle(0, 1, 2); m.add_triangle(0, 2, 3); p.add(m); }
pub fn text(p: &Painter, at: Pos2, a: Align2, s: impl ToString, f: FontId, c: Color32) -> Rect { p.text(at, a, s, f, c) }
/// Text with a dark edge, for reading over the field.
pub fn sharp(p: &Painter, at: Pos2, a: Align2, s: &str, f: FontId, c: Color32) -> Rect { let g = p.layout_no_wrap(s.into(), f, c); let r = a.anchor_size(at, g.size()); let e = (g.size().y * 0.035).max(1.0); for d in [vec2(-e, 0.0), vec2(e, 0.0), vec2(0.0, -e), vec2(0.0, e), vec2(e, e * 1.6)] { p.add(TextShape::new(r.min + d, g.clone(), c).with_override_text_color(fade(NAVY, c.a() as f32 / 255.0 * 0.8))); } p.galley(r.min, g, c); r }
/// Anything that can be pressed. Returns how lit it is, 0 to 1, and whether it was.
pub fn press(ui: &Ui, r: Rect, id: impl std::hash::Hash) -> (f32, bool) { let i = ui.interact(r, Id::new(id), Sense::click()); let k = ui.ctx().animate_bool_with_time(i.id, i.hovered() || i.is_pointer_button_down_on(), 0.09); (k, i.clicked()) }
pub fn mix(a: Color32, b: Color32, k: f32) -> Color32 { let l = |x: u8, y: u8| (x as f32 + (y as f32 - x as f32) * k) as u8; Color32::from_rgba_premultiplied(l(a.r(), b.r()), l(a.g(), b.g()), l(a.b(), b.b()), l(a.a(), b.a())) }
