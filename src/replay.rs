//! Replays: every play is kept as it was drawn, then shown again slowly from close up.
use crate::{app::App, body::Pose, game::{turn_round, Match}, gfx::{Man, Shot, SHARP}, live::GOAL, look::Dress, play::{Ev, Phase}, stadium::{HW, YD}, ui::*};
use egui::{pos2, vec2, Align2, Color32, Pos2, Rect, Sense, Stroke, Ui};
use glam::{vec3, Quat, Vec3};
const STEP: f32 = 1.0 / 30.0;
const MOST: usize = 480;
pub const VIEWS: [&str; 4] = ["Side", "Front", "Behind", "High"];
struct Still { men: Vec<Pose>, ball: (Vec3, Quat) }
/// The last play. The moment worth seeing again: when, who, and how much it is worth.
#[derive(Default)]
pub struct Tape { cast: Vec<(Dress, f32, f32)>, stills: Vec<Still>, late: f32, turned: bool, lines: (f32, f32), live: bool, key: Option<(f32, u8)>, shown: bool, /** When the whistle went on a catch to be looked at again. */ mark: Option<f32> }
/// Watching it: where in the play, up to when, from which side, and whether he holds the bar himself.
pub struct Watch { /** The man the camera stays with: whoever has the ball at that moment. */ who: usize, t: f32, from: f32, to: f32, pub view: usize, slow: bool, hold: bool, open: f32, eye: Option<(Vec3, Vec3)>, /** Stopped on the moment itself. */ stay: f32, /** Being written to a video. */ pub save: Option<crate::clip::Saver>, done: bool, /** The booth's look at his feet. */ booth: Option<crate::review::Review> }
impl Tape {
    pub fn ready(&self) -> bool { self.stills.len() > 30 }
    fn long(&self) -> f32 { self.stills.len().saturating_sub(1) as f32 * STEP }
    /// Keeps what was just drawn.
    pub fn roll(&mut self, m: &crate::play::Game, rig: &crate::body::Rig, dt: f32) {
        let live = m.phase == Phase::Live; if live && !self.live { *self = Tape { turned: m.dir() < 0.0, lines: (m.first(), m.los()), ..Default::default() }; self.cast = m.guys.iter().map(|g| (g.dress.clone(), g.look.tall(), g.look.heft())).collect(); } self.live = live;
        if !(live || matches!(m.phase, Phase::Dead(_))) || self.cast.is_empty() { return; }
        if m.review.is_some() && self.mark.is_none() { self.mark = Some(self.long()); }
        for e in &m.ev { let worth = match *e { Ev::Pick(_) => 5, Ev::Slam(_) | Ev::Hit(_) | Ev::Fumble => 4, Ev::Sack(_) => 3, Ev::Catch(i, big) => if m.guys[i].dive.is_some() { 4 } else if big { 3 } else { 2 }, Ev::Broken(_) | Ev::Tackle(_) => 1, Ev::Touchdown => match &mut self.key { Some(k) if k.1 >= 3 => { k.1 = 6; continue; } _ => 6 }, _ => continue }; if self.key.is_none_or(|k| worth >= k.1) { self.key = Some((self.long(), worth)); } }
        self.late += dt; if self.late < STEP || self.stills.len() >= MOST { return; } self.late = (self.late - STEP).min(STEP);
        self.stills.push(Still { men: m.guys.iter().map(|g| (*g.anim.pose).clone()).collect(), ball: m.spot(rig) });
    }
    /// Good enough to be shown without asking.
    pub fn big(&self) -> bool { self.ready() && !self.shown && self.key.is_some_and(|k| k.1 >= 4) }
    pub fn watch(&mut self) -> Watch { self.shown = true; let end = self.long(); let k = self.key.map_or(end - 1.5, |k| k.0); let from = (k - 2.1).max(0.0); let s = &self.stills[((k / STEP) as usize).min(self.stills.len() - 1)]; let who = (0..s.men.len()).min_by(|a, b| s.men[*a].at[0].distance(s.ball.0).total_cmp(&s.men[*b].at[0].distance(s.ball.0))).unwrap_or(0); Watch { who, t: from, from, to: (k + 1.9).min(end), view: 0, slow: true, hold: false, open: 0.0, stay: 0.0, eye: None, save: None, done: false, booth: None } }
    /// His feet at the line, slowly, up to the moment that decides it.
    pub fn booth(&mut self, r: crate::review::Review) -> Watch { let k = (self.mark.unwrap_or(self.long()) - r.ago).max(0.3); self.key = Some((k, 6)); self.shown = false; let w = self.watch(); self.shown = true; Watch { from: (k - 0.65).max(0.0), t: (k - 0.65).max(0.0), to: k, booth: Some(r), ..w } }
    fn at(&self, t: f32, rig: &crate::body::Rig) -> (Vec<Pose>, (Vec3, Quat)) {
        let x = (t / STEP).clamp(0.0, self.stills.len() as f32 - 1.0); let i = x as usize; let k = x - i as f32; let (a, b) = (&self.stills[i], &self.stills[(i + 1).min(self.stills.len() - 1)]);
        (a.men.iter().zip(&b.men).zip(&self.cast).map(|((a, b), c)| if k < 0.01 { a.clone() } else { a.mix(b, k, rig, c.1) }).collect(), (a.ball.0.lerp(b.ball.0, k), a.ball.1.slerp(b.ball.1, k)))
    }
}
impl App {
    /// Draws the replay in place of the game. True once it is over.
    pub fn watching(&mut self, ui: &mut Ui, r: Rect, m: &mut Match, dt: f32) -> bool {
        let Some(mut w) = m.watch.take() else { return true }; let u = (r.height() / 720.0).min(r.width() / 1200.0); let tape = &m.tape; let (key, who) = (tape.key.map_or(w.to - 1.0, |k| k.0), w.who); w.open += dt;
        // Slowest right at the moment itself.
        let near = 1.0 - ((w.t - key).abs() / 0.55).min(1.0); let rate = if w.slow { 0.62 - 0.37 * near } else { 1.0 }; let busy = w.save.is_some() && !w.done; let rate = if w.booth.is_some() { 0.55 - 0.40 * near } else { rate }; if busy { w.t += rate / 30.0; } else if !w.hold { w.t += dt * rate; } if w.booth.is_some() { if w.t > w.to { w.stay += dt; w.t = w.to; } } w.hold = false; let dt = if busy { 1.0 / 30.0 } else { dt };
        let (men, ball) = tape.at(w.t, &self.rig); let hip = men[who.min(men.len() - 1)].at[0]; let q = vec3(hip.x, hip.y, 0.0); let z = hip.z.max(0.5); let s = if q.x > 0.0 { -1.0 } else { 1.0 }; let turn = w.open * 0.10;
        let (eye, fov) = match w.view { 0 => (q + vec3(s * 5.6, 2.2 - turn * 6.0, 1.05), 36.0), 1 => (q + vec3(s * (1.6 + turn), 6.4, 1.15), 34.0), 2 => (q + vec3(s * 1.4, -6.4, 1.9), 38.0), _ => (q + vec3(s * 6.0, -5.0, 7.0), 36.0) }; let at = q + Vec3::Z * (0.35 + z * 0.62);
        // Down on the line itself, looking along it at his feet.
        let (eye, at, fov) = if let Some(b) = w.booth { let f = b.spot; let k = 1.0 - (1.0 - ((w.t - w.from) / 0.45).clamp(0.0, 1.0)).powi(2); let far = 6.2 - 3.4 * k; let side = f.x.abs() / HW > f.y.abs() / (GOAL + 10.0 * YD); let l = if side { vec3(HW * f.x.signum(), f.y, 0.0) } else { vec3(f.x, (GOAL + 10.0 * YD) * f.y.signum(), 0.0) }; let e = if side { vec3(l.x - f.x.signum() * 0.10, l.y - far, 0.50 + 0.75 * (1.0 - k)) } else { vec3(l.x + s * far, l.y - f.y.signum() * 0.10, 0.50 + 0.75 * (1.0 - k)) }; (e, vec3((l.x + f.x) * 0.5, (l.y + f.y) * 0.5, 0.22 + 0.7 * (1.0 - k)), 34.0) } else { (eye, at, fov) };
        let e = match w.eye { Some((a, b)) if a.distance(eye) < 5.0 => { let k = 1.0 - (-dt * 7.0).exp(); (a.lerp(eye, k), b.lerp(at, k)) } _ => (eye, at) }; w.eye = Some(e); let (mut eye, mut at) = e;
        let (mut men, mut balls): (Vec<Man>, _) = (men.into_iter().zip(&tape.cast).map(|(p, c)| { let lod = if (p.at[0] - eye).length() < 14.0 { 0 } else { 1 }; Man { pose: Box::new(p), dress: c.0.clone(), tall: c.1, heft: c.2, lod, mark: None } }).collect(), vec![ball]); let mut lines = tape.lines;
        if tape.turned { for x in &mut men { turn_round(x); } for b in &mut balls { b.0 = vec3(-b.0.x, -b.0.y, b.0.z); b.1 = Quat::from_rotation_z(std::f32::consts::PI) * b.1; } eye = vec3(-eye.x, -eye.y, eye.z); at = vec3(-at.x, -at.y, at.z); lines = (-lines.0, -lines.1); }
        let g = &m.g; self.scene(ui, r, Shot { eye, at, fov, men, balls, home: g.teams[1], time: m.t + w.open, night: true, cheer: 1.0, lines: Some(lines), flip: false, stage: false, open: g.flip, blur: 0.004, scale: SHARP, score: [g.pts[0] as i32, g.pts[1] as i32, g.teams[0] as i32, g.teams[1] as i32, 0, 0], rings: vec![] });
        if busy { if let Some(s) = &w.save { s.grab(ui, self.glass(r)); if w.t >= w.to { s.end(); w.done = true; } } }
        let p = ui.painter().clone(); let wide = self.glass(r); let bar = 46.0 * u; for b in [Rect::from_min_size(wide.min, vec2(wide.width(), bar)), Rect::from_min_max(pos2(wide.left(), wide.bottom() - bar * 1.7), wide.max)] { p.rect_filled(b, 0.0, Color32::BLACK); }
        let blink = if (w.open * 1.6) as i32 % 2 == 0 { RED } else { Color32::from_rgb(120, 10, 26) }; p.circle_filled(pos2(r.left() + 34.0 * u, wide.top() + bar * 0.5), 8.0 * u, blink); text(&p, pos2(r.left() + 52.0 * u, wide.top() + bar * 0.5), Align2::LEFT_CENTER, if w.booth.is_some() { "VAR REVIEW" } else { "REPLAY" }, black(30.0 * u), Color32::WHITE);
        let who_is = &g.say; if !who_is.is_empty() { text(&p, pos2(r.center().x, wide.top() + bar * 0.5), Align2::CENTER_CENTER, who_is.to_uppercase(), black(26.0 * u), GOLD); }
        if let Some(b) = w.booth {
            let y = wide.bottom() - bar * 0.85; text(&p, pos2(r.left() + 40.0 * u, y), Align2::LEFT_CENTER, if b.call { "CALL ON THE FIELD: CATCH" } else { "CALL ON THE FIELD: NO CATCH" }, black(30.0 * u), Color32::WHITE);
            let q = Rect::from_center_size(pos2(r.right() - 74.0 * u, y), vec2(116.0, 48.0) * u); let (h, hit) = press(ui, q, "booth"); slab(&p, q, mix(RED, Color32::WHITE, h * 0.2)); text(&p, q.center(), Align2::CENTER_CENTER, "SKIP", black(24.0 * u), Color32::WHITE);
            if w.stay > 0.7 { let k = ((w.stay - 0.7) / 0.18).min(1.0); let good = b.truth; let c = if good { Color32::from_rgb(18, 140, 66) } else { RED }; let q = Rect::from_center_size(pos2(r.center().x, r.top() + 190.0 * u), vec2(620.0 * k, 104.0) * u); slab(&p, q, c); if k >= 1.0 { text(&p, q.center() - vec2(0.0, 18.0) * u, Align2::CENTER_CENTER, if good && b.score { "TOUCHDOWN" } else if good { "CATCH, HE WAS IN" } else { "NO CATCH, FOOT WAS OUT" }, black(48.0 * u), Color32::WHITE); text(&p, q.center() + vec2(0.0, 30.0) * u, Align2::CENTER_CENTER, if b.truth == b.call { "CALL STANDS" } else { "CALL OVERTURNED" }, black(28.0 * u), Color32::WHITE); } }
            let done = hit || w.stay > 3.4; if done { m.g.judge(); } else { m.watch = Some(w); } return done;
        }
        // The bar: drag it to any moment.
        let y = wide.bottom() - bar * 0.85; let mut done = w.t >= w.to && w.save.is_none();
        if let Some(s) = &w.save { use crate::clip::State as S; let now = s.state.lock().unwrap().clone(); let part = ((w.t - w.from) / (w.to - w.from).max(0.1)).clamp(0.0, 1.0); let phone = cfg!(any(target_os = "android", target_os = "ios"));
            let (line, over) = match now { S::Busy | S::Written => (format!("SAVING CLIP {}%", (part * 99.0) as u32), false), S::Saved => (if phone { "SAVED TO YOUR PHOTOS" } else { "CLIP SAVED TO YOUR VIDEOS" }.into(), true), S::Files => ("SAVED IN FILES, NOT PHOTOS: PHOTO ACCESS IS OFF".into(), true), S::Failed(e) => (format!("COULDN'T SAVE IT: {e}"), true) };
            text(&p, pos2(r.left() + 40.0 * u, y), Align2::LEFT_CENTER, line, black(30.0 * u), if over { GOLD } else { Color32::WHITE });
            if over { let q = Rect::from_center_size(pos2(r.right() - 90.0 * u, y), vec2(140.0, 48.0) * u); let (h, hit) = press(ui, q, "kept"); slab(&p, q, mix(RED, Color32::WHITE, h * 0.2)); text(&p, q.center(), Align2::CENTER_CENTER, "OK", black(26.0 * u), Color32::WHITE); if hit { w.save = None; w.done = false; w.t = w.from; w.eye = None; } } }
        else if self.shot.is_none() || w.open < 0.0 {
            let dark = Color32::from_rgb(30, 34, 46); let b = |x: f32, wd: f32| Rect::from_center_size(pos2(r.right() - x * u, y), vec2(wd, 48.0) * u);
            for (k, (q, n)) in [(b(74.0, 116.0), "SKIP"), (b(208.0, 136.0), VIEWS[w.view.min(3)]), (b(346.0, 124.0), if w.slow { "SLOW" } else { "FULL" }), (b(498.0, 164.0), "SAVE CLIP")].into_iter().enumerate() { let (h, hit) = press(ui, q, ("rp", k)); slab(&p, q, if k == 0 { mix(RED, Color32::WHITE, h * 0.2) } else { mix(dark, RED, h) }); text(&p, q.center(), Align2::CENTER_CENTER, n.to_uppercase(), black(24.0 * u), Color32::WHITE); if hit { match k { 0 => done = true, 1 => { w.view = (w.view + 1) % 4; w.eye = None; } 2 => w.slow ^= true, _ => { w.save = Some(crate::clip::Saver::new()); w.done = false; w.t = w.from; w.eye = None; done = false; } } } }
            let l = Rect::from_min_max(pos2(r.left() + 34.0 * u, y - 4.0 * u), pos2(r.right() - 606.0 * u, y + 4.0 * u)); let i = ui.interact(l.expand2(vec2(10.0, 22.0) * u), egui::Id::new("scrub"), Sense::click_and_drag()); let span = (w.to - w.from).max(0.1);
            if let (true, Some(q)) = (i.is_pointer_button_down_on() || i.dragged(), i.interact_pointer_pos()) { w.t = w.from + ((q.x - l.left()) / l.width()).clamp(0.0, 0.995) * span; w.hold = true; done = false; }
            let at = |t: f32| l.left() + ((t - w.from) / span).clamp(0.0, 1.0) * l.width(); p.rect_filled(l, 4.0 * u, dark); p.rect_filled(Rect::from_min_max(l.min, pos2(at(w.t), l.bottom())), 4.0 * u, RED); p.circle_filled(pos2(at(key), l.center().y), 6.0 * u, GOLD); p.circle(Pos2::new(at(w.t), l.center().y), 11.0 * u, Color32::WHITE, Stroke::NONE);
        }
        let dim = 1.0 - (w.open / 0.25).min(1.0); if dim > 0.0 && w.save.is_none() { p.rect_filled(wide, 0.0, fade(Color32::BLACK, dim)); }
        if !done { m.watch = Some(w); } done
    }
}
