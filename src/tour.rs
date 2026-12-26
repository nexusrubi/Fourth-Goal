//! Looking round a team's stadium: the camera flies through it, by day or by night.
use crate::{app::*, teams::*, ui::*};
use egui::*;
use glam::{vec3, Vec3};
/// Where the camera is, seconds into the flight: high round the outside, down one end, and low along the turf.
pub fn way(t: f32) -> (Vec3, Vec3, f32) { let l = [((172.0, -196.0, 92.0), (0.0, -4.0, 10.0), 46.0), ((-34.0, -168.0, 94.0), (0.0, 10.0, 6.0), 50.0), ((-8.0, -66.0, 30.0), (0.0, 20.0, 4.0), 56.0), ((9.0, -30.0, 5.0), (0.0, 40.0, 9.0), 60.0), ((16.0, 20.0, 9.0), (-24.0, 40.0, 14.0), 62.0), ((0.0, 44.0, 18.0), (0.0, -40.0, 7.0), 60.0), ((-70.0, 96.0, 62.0), (0.0, 0.0, 6.0), 52.0), ((-190.0, 90.0, 104.0), (0.0, 0.0, 10.0), 46.0), ((30.0, -236.0, 112.0), (0.0, 0.0, 10.0), 46.0)];
    let v = |k: usize| { let a = l[k % l.len()]; (Vec3::from(a.0), Vec3::from(a.1), a.2) }; let t = t / 3.6; let k = t as usize; let f = t.fract(); let (a, b, c, d) = (v(k + l.len() - 1), v(k), v(k + 1), v(k + 2));
    let mix = |p: Vec3, q: Vec3, r: Vec3, s: Vec3| 0.5 * (2.0 * q + (r - p) * f + (2.0 * p - 5.0 * q + 4.0 * r - s) * f * f + (3.0 * q - p - 3.0 * r + s) * f * f * f); (mix(a.0, b.0, c.0, d.0), mix(a.1, b.1, c.1, d.1), b.2 + (c.2 - b.2) * f) }
impl App {
    pub fn tour(&mut self, ui: &mut Ui, r: Rect, dt: f32) {
        self.flight.0 += dt; let shut = crate::arena::soul(&all()[self.team]).shut() && { /* Round the outside first, then in. */ let k = self.flight.0 / 3.6 % 9.0; (1.2..7.0).contains(&k) }; let (mut eye, at, mut fov) = way(self.flight.0);
        // Under a roof he can't go up over it.
        if shut { eye = vec3((eye.x * 0.26).clamp(-28.0, 28.0), (eye.y * 0.46).clamp(-66.0, 66.0), (eye.z * 0.34 + 1.6).min(33.0)); fov = 66.0; }
        let mut s = self.stage(eye, at, fov, vec![], vec![]); s.stage = false; s.blur = 0.0; s.night = !self.flight.1; s.cheer = 0.7; self.scene(ui, r, s);
        if self.shot.is_some() && self.flight.2 { return; }
        let u = (r.height() / 720.0).min(r.width() / 1100.0); let p = ui.painter().clone(); let g = self.glass(r); blend(&p, Rect::from_min_max(pos2(g.left(), g.bottom() - 170.0 * u), g.max), Color32::TRANSPARENT, fade(NAVY, 0.9), true);
        let t = &all()[self.team]; let y = r.bottom() - 62.0 * u; if let Some(l) = self.logo(ui.ctx(), self.team) { p.image(l.id(), Rect::from_center_size(pos2(r.left() + 84.0 * u, y - 8.0 * u), vec2(104.0, 104.0) * u), Rect::from_min_max(Pos2::ZERO, pos2(1.0, 1.0)), Color32::WHITE); }
        text(&p, pos2(r.left() + 150.0 * u, y - 24.0 * u), Align2::LEFT_CENTER, t.place.to_uppercase(), black(50.0 * u), Color32::WHITE); text(&p, pos2(r.left() + 152.0 * u, y + 14.0 * u), Align2::LEFT_CENTER, format!("{}   {}", t.full(), if t.turf { "Turf" } else { "Grass" }), semi(22.0 * u), GREY);
        let dark = fade(NAVY, 0.8); let mut x = r.right() - 46.0 * u; let mut key = |w: f32, id: &str, k: usize, s: &str, me: &mut Self| { x -= w * u; let hit = chip(ui, &p, Rect::from_min_size(pos2(x, y - 24.0 * u), vec2(w - 10.0, 48.0) * u), id, k, s, dark, u); let _ = me; hit };
        if key(130.0, "tour back", I_EXIT, "BACK", self) { self.back(); } if key(150.0, "tour sun", I_WATCH, if self.flight.1 { "NIGHT" } else { "DAY" }, self) { self.flight.1 = !self.flight.1; } if key(130.0, "tour on", I_ARENA, "NEXT", self) { self.team = (self.team + 1) % all().len(); self.pick = self.team; } if key(130.0, "tour off", I_ARENA, "LAST", self) { self.team = (self.team + all().len() - 1) % all().len(); self.pick = self.team; }
    }
}
