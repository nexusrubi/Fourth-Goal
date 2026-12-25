//! Screens, and what is drawn behind them.
use crate::{body::*, gfx::*, look::*, roster, teams::{all, by, logo}, ui::*};
use egui::{pos2, vec2, Align2, Color32, Context, Pos2, Rect, Ui};
use glam::{vec3, Vec2, Vec3};
use std::sync::{Arc, Mutex};

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Screen { Menu, Uniforms, Maker, Slots, Career, Settings, Bugs, Game, Quick, Builder, Own, Office, Tour, Plays }
/// Frames a second he can ask for.
/// The cover over the screen while things load: how many frames, how long, how full the bar is.
pub struct Load { n: u32, t: f32, bar: f32, all: u32, least: f32 }
/// What a game is for.
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Who { /** One man, his own. */ Me, Career, /** The whole team. */ Team, Franchise }
/// Someone standing around in a menu.
pub struct Model { pub anim: Anim, pub team: usize, /** Which outfit. */ pub kit: usize, pub look: Look, pub at: Vec2, pub yaw: f32, pub ball: bool, pub hands: Hands }
/// Keeps the game at the speed that was asked for: when frames come late the 3D picture gets a little smaller, and grows back when there is room.
#[derive(Default)] pub struct Ease { step: usize, sum: f32, n: u32, /** How fast it was before the last cut, to see whether that helped. */ was: f32, good: u32, wait: f32, /** A size that was too much, and for how long to leave it alone. */ shy: f32, /** Looks in a row at which it was far too slow with nothing left to cut. */ late: u32 }
impl Ease {
    const FIT: [f32; 5] = [1.0, 0.88, 0.76, 0.66, 0.56];
    /// How far it may go at each quality: High stays sharp whatever happens, recording the screen included. A phone may take one step more, which its small screen hardly shows.
    const LAST: [usize; 3] = if crate::gfx::SMALL { [4, 3, 2] } else { [4, 2, 1] };
    pub fn fit(&self) -> f32 { Self::FIT[self.step] }
    pub fn shrunk(&self) -> usize { self.step }
    pub fn tick(&mut self, real: f32, goal: f32, fine: usize) {
        let last = Self::LAST[fine.min(2)]; if self.step > last { self.step = last; self.was = 0.0; }
        if !(0.0005..0.25).contains(&real) { return; } self.wait = (self.wait - real).max(0.0); self.shy = (self.shy - real).max(0.0); if self.wait > 0.0 { return; }
        self.sum += real; self.n += 1; if self.sum < 0.8 { return; } let rate = self.n as f32 / self.sum; self.sum = 0.0; self.n = 0;
        self.late = if rate < goal * 0.72 && self.step == last { self.late + 1 } else { 0 };
        // The last cut didn't help: something else is holding it up, like the screen itself. Take it back.
        if self.was > 0.0 { let was = std::mem::take(&mut self.was); if rate < was * 1.05 { self.step -= 1; self.wait = 20.0; return; } }
        if rate < goal * 0.90 { self.good = 0; if self.step < last { self.was = rate; self.step += 1; self.wait = 0.25; self.shy = 45.0; } }
        else if rate > goal * 0.97 { self.good += 1; if self.good > 7 && self.step > 0 && self.shy == 0.0 { self.good = 0; self.step -= 1; self.wait = 0.25; } }
    }
}
pub struct App { /** Has looked for his own song. */ sought: bool, /** He is going to dance on the menu, or already does. */ pub emote: Option<crate::emote::Emote>, /** A replay being put in a video while he plays on. */ pub clip: Option<Box<crate::replay::Job>>, /** The playbook pages. */ pub board: crate::plays::Board, pub ease: Ease,  /** Round a stadium: how long he has flown, by day, and with nothing written over it. */ pub flight: (f32, bool, bool), pub game: Option<Box<crate::game::Match>>, pub sound: crate::sound::Sound, pub screen: Screen, gfx: Arc<Mutex<Option<Gfx>>>, pub rig: Arc<Rig>, pub me: Look, pub team: usize, pub models: Vec<Model>, pub save: crate::career::Save, pub maker: Option<crate::screens::Maker>, /** Helmet off while choosing hair. */ pub head_off: bool, pub drafted: bool, pub view: [f32; 3], pub logos: Vec<Option<egui::TextureHandle>>, pub mark: Option<egui::TextureHandle>, pub t: f64, last: f64, pub shot: Option<Shoot>, pub pick: usize, /** Looking through a team's men: how far down the list, and who is picked. */ mate: Option<(usize, usize)>, title: Option<&'static str>, hot: usize, pub born: f64, /** Edges covered by a phone's notch and bars, in points: left, top, right, bottom. */ pub safe: [f32; 4], pub load: Option<Load>, /** The career he is about to delete. */ pub sure: Option<usize>, legend: Option<egui::TextureHandle>, /** Frames a second lately. */ pub rate: f32, due: Option<web_time::Instant>, pub pad: crate::pad::Pad, pub desk: crate::office::Desk, pub roll2: f32 }
/// Pictures for checking the game without a screen: FG_SHOT="menu;uni:GB,DET" saves 0.png and so on in FG_OUT.
pub struct Shoot { took: u32, audio: Vec<u8>, todo: Vec<String>, n: usize, wait: u32, /** Pictures to skip while everyone settles into place. */ need: u32, out: String }

pub fn picture(ctx: &Context, n: &str, b: &[u8]) -> Option<egui::TextureHandle> { let i = image::load_from_memory(b).ok()?.to_rgba8(); Some(ctx.load_texture(n, egui::ColorImage::from_rgba_unmultiplied([i.width() as usize, i.height() as usize], &i), egui::TextureOptions { mipmap_mode: Some(egui::TextureFilter::Linear), ..egui::TextureOptions::LINEAR })) }
impl App {
    pub fn new(ctx: &Context) -> App {
        // On a slow phone a tap can last longer than egui allows, and must still count.
        ctx.options_mut(|o| { o.input_options.max_click_duration = 3.0; o.input_options.max_click_dist = 14.0; });
        fonts(ctx);
        let rig = Arc::new(Rig::load());
        let shot = std::env::var("FG_SHOT").ok().map(|s| Shoot { took: 0, audio: vec![], todo: s.split(';').map(String::from).collect(), n: 0, wait: 0, need: 0, out: std::env::var("FG_OUT").unwrap_or(".".into()) });
        let save = crate::career::Save::load();
        crate::teams::set_college(save.college || crate::teams::college()); crate::league::apply(&save.owns, None);
        crate::book::learn(&save.plays);
        let mut a = App { sought: false, emote: None, clip: None, board: Default::default(), ease: Ease::default(), flight: (0.0, false, false), game: None, sound: crate::sound::Sound::new(shot.is_none()), screen: Screen::Menu, gfx: Default::default(), rig, me: { let mut l = save.me.clone().unwrap_or_default(); /* The name everyone used to start with, not one he typed. */ if l.first == "Jay" && l.last == "Rubi" { l.first.clear(); l.last.clear(); } l }, team: save.team.filter(|t| *t < all().len()).unwrap_or(by("GB")), save, maker: None, head_off: true, drafted: false, view: [0.0; 3], models: vec![], logos: vec![None; all().len()], mark: picture(ctx, "mark", include_bytes!("../assets/logo.png")), t: 0.0, last: 0.0, shot, pick: 0, mate: None, title: None, hot: 0, born: 0.0, safe: [0.0; 4], load: None, sure: None, legend: None, rate: 0.0, due: None, pad: Default::default(), desk: Default::default(), roll2: 0.0 };
        if a.shot.is_none() { a.cover(all().len() as u32 + 8, 2.4); }
        a.cast(); a.dice(); a
    }
    pub fn logo(&mut self, ctx: &Context, i: usize) -> Option<egui::TextureHandle> { if self.logos[i].is_none() { self.logos[i] = picture(ctx, &all()[i].ab, logo(i, 0)); } self.logos[i].clone() }
    /// The logo he set for one place, for the page where he sets it.
    pub fn spot_logo(&mut self, ctx: &Context, i: usize, spot: usize) -> Option<egui::TextureHandle> { if spot == 0 { return self.logo(ctx, i); } let id = egui::Id::new(("spot", i, spot, crate::teams::turn())); if let Some(t) = ctx.data(|d| d.get_temp::<egui::TextureHandle>(id)) { return Some(t); } let t = picture(ctx, "spot", logo(i, spot))?; ctx.data_mut(|d| d.insert_temp(id, t.clone())); Some(t) }
    pub fn home(&mut self) { self.maker = None; self.screen = Screen::Menu; self.born = self.t; self.cast(); self.dice(); }
    /// Now and then he dances to a song on the menu.
    fn dice(&mut self) { self.emote = None; let r = (self.seed() / 1000 % 10007) as f32 / 10007.0; if self.shot.is_none() && r < crate::emote::CHANCE && self.save.music.unwrap_or(2) > 0 { let own = self.sound.own.lock().unwrap().as_ref().map(|o| (o.drop, o.bpm)); self.emote = Some(crate::emote::Emote { own, ..Default::default() }); self.sound.start(crate::emote::SONG, crate::emote::FROM); } }
    /// Looks for a song of his own to dance to, to one side.
    pub fn seek_song(&self) { #[cfg(not(target_arch = "wasm32"))] { let own = self.sound.own.clone(); std::thread::spawn(move || { let o = crate::sound::Own::find(); *own.lock().unwrap() = o; }); } }
    /// Keeps him with the song: ready before the drop, dancing after it, and done when the song is.
    fn groove(&mut self, dt: f32) { let Some(e) = &mut self.emote else { return }; use crate::emote::*; let on = if let Some((drop, _, end)) = e.test { e.clock += dt; e.on = true; e.t = e.clock - drop; e.clock < end } else { match self.sound.at() { Some((SONG, t)) => { let drop = e.own.map_or(DROP, |o| o.0); if t < drop { e.on = true; } /* The clock of the song goes in steps. */ let want = t - drop; e.t += dt; if (want - e.t).abs() > 0.08 { e.t = want; } else { e.t += (want - e.t) * 0.05; } e.on } Some(_) => !e.on, None => !e.on } }; let on = on && !e.over; let k = if on && e.t > -0.10 { 1.0 } else { 0.0 }; e.k += (k - e.k).clamp(-dt / 0.45, dt / 0.20); if !on && e.k <= 0.0 { self.emote = None; } }
    /// A phone took the drawing surface away and gave a new one.
    pub fn rebind(&mut self, ctx: &Context) { fonts(ctx); self.gfx = Default::default(); self.legend = None; self.logos = vec![None; all().len()]; self.mark = picture(ctx, "mark", include_bytes!("../assets/logo.png")); }
    /// Another app is in front now.
    pub fn away(&mut self) { self.keep(); self.sound.mute(true); if let Some(m) = &mut self.game { m.paused = true; } }
    /// Android's back button. False on the main menu.
    pub fn back(&mut self) -> bool { match self.screen { Screen::Menu => false, Screen::Game => { if let Some(m) = &mut self.game { m.paused = !m.paused; } true } Screen::Own => { self.open_builder(); true } Screen::Maker if self.maker.as_ref().is_some_and(|m| m.mate.is_some()) => { let (o, i) = self.maker.as_ref().unwrap().mate.unwrap(); self.edit_own(o); self.desk.pick = Some(i); true } Screen::Career => { self.open_slots(); true } Screen::Office => { self.league(false); self.home(); true } Screen::Plays if self.board.draw.is_some() => { self.open_plays(); true } Screen::Tour => { self.meet(); self.screen = Screen::Uniforms; true } _ => { self.home(); true } } }
    pub fn keep(&self) { self.save.store(); }
    pub fn seed(&self) -> u64 { if self.shot.is_some() { return 77; } web_time::SystemTime::now().duration_since(web_time::UNIX_EPOCH).map_or(1, |d| d.as_nanos() as u64) }
    pub fn model(&self, team: usize, kit: usize, look: Look, at: Vec2, yaw: f32, ball: bool) -> Model { Model { anim: Anim::new(&self.rig), team, kit, look, at, yaw, ball, hands: if ball { Hands::Show } else { Hands::Free } } }
    /// The main menu: him, with two of his real teammates behind.
    pub fn cast(&mut self) {
        self.models = vec![self.model(self.team, 0, self.me.clone(), Vec2::ZERO, 0.2, true)];
        for (pos, x, yaw) in [("WR", 0.98, 0.55), ("DE", -0.92, -0.25)] { if let Some(p) = roster::at(self.team, pos, 0) { let m = self.model(self.team, 0, p.look(), Vec2::new(x, 1.15), yaw, false); self.models.push(m); } }
    }
    fn line(&mut self, team: usize, l: Vec<(Look, bool)>, gap: f32) { self.models.clear(); self.team = team; self.pick = team; let n = l.len() as f32; for (i, (k, back)) in l.into_iter().enumerate() { let x = (i as f32 - (n - 1.0) / 2.0) * gap; let m = self.model(team, 0, k, Vec2::new(x, (i % 2) as f32 * 0.16), if back { 2.72 } else { x * -0.16 + [0.10, -0.14, 0.05][i % 3] }, false); self.models.push(m); } }
    pub fn stand(&mut self, dt: f32) -> (Vec<Man>, Vec<(Vec3, glam::Quat)>) {
        let (mut men, mut balls) = (vec![], vec![]);
        let e = self.emote.filter(|e| self.screen == Screen::Menu && e.k > 0.0);
        for (n, m) in self.models.iter_mut().enumerate() {
            let (tall, heft) = (m.look.tall(), m.look.heft());
            let d = Drive { pos: m.at, yaw: m.yaw, hands: m.hands, wide: 0.35, look: m.at.extend(1.7) + vec3(m.yaw.sin() * 4.0, -m.yaw.cos() * 4.0, 0.0), tall, heft, ..Default::default() };
            m.anim.tick(&self.rig, &d, dt);
            let k = e.map_or(0.0, |e| ramp(e.k, 0.0, 1.0));
            // The ball goes on the grass next to him while he dances.
            if m.ball { let (p, q) = tucked(&self.rig, &m.anim, heft, true); let down = m.at.extend(0.092) + vec3(-0.62, -0.12, 0.0); let u = k * k; balls.push((p.lerp(down, k).with_z(p.z + (down.z - p.z) * u), q.slerp(glam::Quat::from_rotation_z(0.6) * glam::Quat::from_rotation_y(1.571), k))); }
            let pose = match e { Some(e) => m.anim.pose.mix(&crate::emote::pose(&self.rig, e.t - n as f32 * 0.035, e.test.map(|x| x.1).or(e.own.map(|o| o.1)), m.at, m.yaw, tall), k, &self.rig, tall).into(), None => m.anim.pose.clone() };
            men.push(Man { pose, dress: dress(m.team, m.kit, &m.look), tall, heft, lod: 0, mark: None });
        }
        (men, balls)
    }
    pub fn frame(&mut self, ctx: &Context) { let t0 = web_time::Instant::now(); self.frame_(ctx); if std::env::var("FG_BENCH").is_ok() { eprintln!("STEP thinking: {:.3}", t0.elapsed().as_secs_f64() * 1000.0); } }
    fn frame_(&mut self, ctx: &Context) {
        self.sound.mute(false);
        self.t = ctx.input(|i| i.time); let dt = if self.shot.is_some() { 1.0 / 60.0 } else { (self.t - self.last).clamp(0.0, 0.05) as f32 }; let real = (self.t - self.last) as f32; if real > 0.0 { self.rate = if self.rate == 0.0 { 1.0 / real } else { 1.0 / (1.0 / self.rate * 0.95 + real * 0.05) }; } self.last = self.t;
        self.direct(ctx); self.pace(); if self.shot.is_none() && self.load.is_none() && self.clip.is_none() { let goal = self.goal(); self.ease.tick(real, goal, self.save.fine()); /* A computer that can't keep up starts a step lower, unless he picked the quality himself. */ if self.ease.late >= 4 && self.save.quality.is_none() && self.save.fine() > 0 { self.save.slip += 1; self.ease = Ease { wait: 3.0, ..Default::default() }; } }
        // The cover goes up first. What is slow to get ready is then drawn underneath it.
        let (dt, bare) = match &self.load { Some(l) => (if l.bar < 1.0 { 0.0 } else { dt }, l.bar < 1.0 && l.n != 4), None => (dt, false) };
        if self.load.is_some() { self.loading(ctx, real.min(0.1)); if bare { ctx.request_repaint(); return; } }
        self.pad.tick(real.clamp(0.0, 0.1)); let live = self.screen == Screen::Game && self.game.as_ref().is_some_and(|m| !m.paused && m.watch.is_none() && (m.g.phase == crate::play::Phase::Live || m.g.phase == crate::play::Phase::Set && m.called || m.t < 6.0)); let touched = ctx.input(|i| i.pointer.any_down() || i.pointer.delta().length() > 2.0); steer(&self.pad, touched, !live);
        if self.pad.hit(crate::pad::B::East) && !matches!(self.screen, Screen::Menu | Screen::Game) { self.back(); }
        egui::CentralPanel::default().frame(egui::Frame::NONE).show(ctx, |ui| { let r = ui.max_rect(); let s = self.safe; let r = Rect::from_min_max(r.min + vec2(s[0], s[1]), r.max - vec2(s[2], s[3])); match self.screen { Screen::Menu => self.menu(ui, r, dt), Screen::Uniforms => self.uniforms(ui, r, dt), Screen::Tour => self.tour(ui, r, dt), Screen::Maker => self.maker(ui, r, dt), Screen::Slots => self.slots(ui, r, dt), Screen::Career => self.career(ui, r, dt), Screen::Settings => self.settings(ui, r, dt), Screen::Bugs => self.bugs(ui, r), Screen::Game => self.game_screen(ui, r, dt), Screen::Quick => self.quick(ui, r, dt), Screen::Builder => self.builder(ui, r, dt), Screen::Own => self.own(ui, r, dt), Screen::Office => self.office(ui, r, dt), Screen::Plays => self.plays(ui, r, dt) } });
        if self.pad.live() && self.screen != Screen::Game { use crate::pad::B; let r = ctx.screen_rect(); let u = (r.height() / 720.0).min(r.width() / 1200.0); let p = ctx.layer_painter(egui::LayerId::new(egui::Order::Foreground, egui::Id::new("strip"))); let l = [(B::Up, "Move"), (B::South, "Choose"), (B::East, "Back")]; crate::hud::strip(&p, r, u, self.pad.now.kind, if self.screen == Screen::Menu { &l[..2] } else { &l }); }
        // Loud in the menus, from the stadium speakers between plays, and off while the ball is live.
        let k = [0.0, 0.22, 0.42, 0.75][self.save.music.unwrap_or(2).min(3)]; let k = match &self.game { Some(m) if self.screen == Screen::Game => match m.g.phase { _ if m.paused || m.t < 6.0 => k * 0.7, crate::play::Phase::Set | crate::play::Phase::Over => k * 0.45, _ => 0.0 }, _ => k }; if self.shot.is_none() { self.sound.music(k, dt); }
        if let (Some((s, t)), false) = (self.sound.now, k == 0.0 || matches!(self.screen, Screen::Game | Screen::Menu)) { if t < 6.0 { self.playing(ctx, s, t); } }
        self.count(ctx); self.clip_on(ctx);
        // A page always runs as fast as the screen, so there it skips pictures when he asked for fewer.
        let (f, h) = (self.fps() as f64, crate::screen::hertz() as f64); if cfg!(target_arch = "wasm32") && f < h * 0.9 { ctx.request_repaint_after(std::time::Duration::from_secs_f64(1.0 / f - 0.6 / h)); } else { ctx.request_repaint(); }
    }
    /// Slides in with the name of the song that just started.
    fn playing(&self, ctx: &Context, s: usize, t: f32) {
        let r = ctx.screen_rect(); let r = Rect::from_min_max(r.min + vec2(self.safe[0], self.safe[1]), r.max - vec2(self.safe[2], self.safe[3])); let u = (r.height() / 720.0).min(r.width() / 1200.0); let k = (t * 3.0).min((6.0 - t) * 3.0).clamp(0.0, 1.0); let k = 1.0 - (1.0 - k).powi(3); let p = ctx.layer_painter(egui::LayerId::new(egui::Order::Foreground, egui::Id::new("song")));
        let q = Rect::from_min_size(pos2(r.right() - (340.0 * k - 40.0) * u, r.top() + 20.0 * u), vec2(320.0, 62.0) * u); slab(&p, q, fade(NAVY, 0.92 * k)); slab(&p, Rect::from_min_size(q.min, vec2(10.0 * u, q.height())), fade(RED, k)); let (n, a, _) = crate::sound::SONGS[s]; text(&p, q.left_top() + vec2(28.0, 22.0) * u, Align2::LEFT_CENTER, n.to_uppercase(), black(24.0 * u), fade(Color32::WHITE, k)); text(&p, q.left_top() + vec2(26.0, 45.0) * u, Align2::LEFT_CENTER, a, semi(16.0 * u), fade(GREY, k));
    }
    fn direct(&mut self, ctx: &Context) {
        let Some(s) = &mut self.shot else { return }; if s.n >= s.todo.len() { return; }
        if let Some(i) = ctx.input(|i| i.events.iter().find_map(|e| if let egui::Event::Screenshot { image, .. } = e { Some(image.clone()) } else { None })) {
            image::RgbaImage::from_raw(i.width() as u32, i.height() as u32, i.pixels.iter().flat_map(|c| c.to_array()).collect()).unwrap().save(format!("{}/{}.png", s.out, if s.todo[s.n].starts_with("rec:") { 1000 + s.took as usize + s.need as usize } else { s.n })).unwrap(); if s.todo[s.n].starts_with("rec:") { s.took += 1; let a = self.sound.take(1.0 / 60.0); s.audio.extend(a.iter().flat_map(|x| x.map(|v| v.to_le_bytes())).flatten()); if s.took >= s.todo[s.n][4..].split('@').next().unwrap().parse().unwrap() { std::fs::write(format!("{}/sound.raw", s.out), &s.audio).unwrap(); s.n += 1; s.wait = 0; } } else { s.n += 1; s.wait = 0; }
        }
        if s.n >= s.todo.len() { ctx.send_viewport_cmd(egui::ViewportCommand::Close); return; }
        s.wait += 1; let (w, what) = (s.wait, s.todo[s.n].clone());
        if std::env::var("FG_BOXES").is_ok() { self.save.boxes = true; }
        if w == 1 { let (k, v) = what.split_once(':').unwrap_or((&what, "")); match k {
            "rost" => { let (t, k) = v.split_once('/').unwrap(); self.screen = Screen::Uniforms; self.title = None; self.pick = by(t); self.mate = Some((0, k.parse().unwrap())); self.meet(); }
            "uni" => { self.screen = Screen::Uniforms; let kits: Vec<usize> = v.split(',').map(|t| if t.starts_with('-') { 1 } else { t.split_once('=').and_then(|x| x.1.parse().ok()).unwrap_or(0) }).collect(); let l: Vec<usize> = v.split(',').map(|t| by(t.trim_start_matches('-').split('=').next().unwrap())).collect(); self.models.clear(); let n = l.len(); for (i, t) in l.iter().enumerate() { let mut k = Look { num: [12, 9, 88, 23, 54, 7, 91, 15][i % 8], last: all()[*t].name.clone(), skin: (i * 3 + 2) % 7, hair: i % 2, ..Look::default() }; k.visor = [2, 0, 4, 1][i % 4]; let x = -(i as f32 - (n as f32 - 1.0) / 2.0) * 1.05; let m = self.model(*t, kits[i], k, Vec2::new(x, 0.0), 0.0, false); self.models.push(m); } self.pick = l[0]; }
            // Stars in their own drip, one of them turned round.
            "drip" => { let (t, _) = v.split_once(',').unwrap_or((v, "")); let t = by(t); let l = [("QB", 0), ("WR", 0), ("RB", 0), ("CB", 0), ("DE", 0)].iter().filter_map(|&(p, k)| roster::at(t, p, k)).enumerate().map(|(i, p)| (p.look(), i == 2)).collect(); self.line(t, l, 0.84); self.screen = Screen::Uniforms; self.title = Some("drip"); }
            "body" => { let t = by(v); let l = (0..5).map(|b| (Look { body: b, weight: [178, 192, 214, 236, 315][b], height: [73, 74, 74, 74, 76][b], hair: [1, 3, 4, 2, 5][b], bare: true, sleeves: 0, visor: 0, bands: 0, no_towel: true, hang: false, skin: 5, num: b as u32 + 1, last: BODIES[b].0.into(), ..Look::default() }, false)).collect(); self.line(t, l, 0.92); self.screen = Screen::Uniforms; self.title = Some("body"); }
            // Five bodies from the side, close on the belt. Then the three kinds of brace.
            "belt" => { let t = by(v); let l = (0..5).map(|b| (Look { body: b, weight: [178, 192, 214, 236, 330][b], num: b as u32 + 1, last: String::new(), ..Look::default() }, false)).collect(); self.line(t, l, 0.62); for (i, m) in self.models.iter_mut().enumerate() { m.yaw = if i % 2 == 0 { 1.45 } else { 0.5 }; } self.screen = Screen::Uniforms; self.title = Some("palms"); }
            "brace" => { let t = by(v); let l = (0..5).map(|b| (Look { body: [2, 4, 3, 1, 3][b], weight: [214, 315, 230, 195, 236][b], num: [54, 72, 90, 12, 44][b], knee: 3, elbow: 3, brace: [0, 0, 1, 1, 2][b], brace_col: [2, 0, 2, 1, 2][b], sleeves: 0, bands: 0, no_towel: true, skin: b + 1, last: ["Hinged", "Hinged", "Sleeve", "Sleeve", "Straps"][b].into(), ..Look::default() }, false)).collect(); self.line(t, l, 0.92); for m in &mut self.models { m.yaw = 0.35; } self.screen = Screen::Uniforms; self.title = Some("braces"); }
            // Five haircuts from a number on: team/from, then "hat" and "back".
            "hair" => { let o: Vec<&str> = v.split('/').collect(); let from: usize = o.get(1).and_then(|x| x.parse().ok()).unwrap_or(0); let hat = o.contains(&"hat"); let l = (from..(from + if from > 18 { 3 } else { 5 }).min(HAIRS.len())).map(|h| (Look { hair: h, no_helmet: !hat, skin: if h > 18 { [1, 3, 0, 1, 2, 0][h % 6] } else { [5, 6, 4, 6, 1, 3, 2, 5, 7, 6][h % 10] }, hair_col: if h > 18 { [1, 0, 1, 0, 1, 2][h % 6] } else { [0, 0, 0, 1, 0, 0, 3, 0, 1, 0][h % 10] }, num: h as u32, body: 2, last: HAIRS[h].into(), hang: false, mouth: 0, ..Look::default() }, false)).collect(); self.line(by(o[0]), l, 0.5); for (i, m) in self.models.iter_mut().enumerate() { m.at.y = 0.0; m.yaw = if o.contains(&"back") { 2.5 } else if i % 2 == 0 { 0.6 } else { -0.6 }; } self.screen = Screen::Uniforms; self.title = Some("mouth"); }
            "side" => { for (i, m) in self.models.iter_mut().enumerate() { m.yaw = [0.8, 1.57, 2.4, 3.14, -0.8][i % 5]; m.anim.reset(&self.rig); } }
            "arms" => { for (i, m) in self.models.iter_mut().enumerate() { m.hands = [Hands::Block, Hands::Reach(vec3(m.at.x, -0.4, 2.3)), Hands::Carry, Hands::Reach(vec3(m.at.x, -0.6, 1.2)), Hands::Ready][i % 5]; } }
            "ball" => { let l = self.me.clone(); self.line(by(v), vec![(l, false)], 1.0); self.models[0].ball = true; self.models[0].hands = Hands::Show; self.models[0].yaw = 0.3; self.screen = Screen::Uniforms; self.title = Some("ball"); }
            "bugs" => { self.screen = Screen::Bugs; }
            "make" => { self.team = by("DET"); self.open_maker(true, true, v.parse().unwrap()); if let Some(c) = std::env::var("FG_HEX").ok().and_then(|c| crate::teams::code(&c)) { let l = &mut self.maker.as_mut().unwrap().look; l.gloves = c; l.sleeve_col = c; } if v == "5" { let m = self.maker.as_mut().unwrap(); for n in ["SPD", "CTH", "RTE"] { let i = crate::career::stat(n); while m.points >= m.build.price(&m.look, i) + 3 && m.build.spent[i] < 3 { m.points -= m.build.price(&m.look, i); m.build.spent[i] += 1; } } } }
            "draft" => { let l = Look { height: 73, weight: 205, ..self.me.clone() }; let c = crate::career::Career::new(l, Default::default(), 6, 4242); self.team = c.team; self.save.career = Some(c); self.drafted = true; self.open_career(); }
            "season" => { self.drafted = false; let n: u32 = v.parse().unwrap(); if let Some(c) = &mut self.save.career { for _ in 0..n { c.sim(); } } self.open_career(); }
            "set" => { self.save.bug = v.parse().unwrap(); self.screen = Screen::Settings; }
            "slots" => { for (k, n) in [(0, 9), (2, 5), (5, 12)] { let l = Look { last: ["Mercer", "", "Banks", "", "", "Stone"][k].into(), num: [9, 0, 11, 0, 0, 54][k], ..self.me.clone() }; let mut c = crate::career::Career::new(l, crate::career::Build { pos: k, ..Default::default() }, 6, 99 + k as u64 * 77); for _ in 0..n { c.sim(); } self.save.stash(); self.save.career = Some(c); } self.open_slots(); }
            "again" => { if let Some(m) = &mut self.game { let mut w = m.tape.watch(); w.view = v.parse().unwrap_or(0); m.watch = Some(w); } }
            // A controller in his hands, for a picture: make, then buttons held.
            "pad" => { let (k, h) = v.split_once(',').unwrap_or((v, "0")); crate::pad::set(k, [0.4, 0.8, 0.0, 0.0], &(0..16).map(|i| if h.parse::<u32>().unwrap_or(0) >> i & 1 == 1 { 1.0 } else { 0.0 }).collect::<Vec<f32>>()); if let Some(m) = &mut self.game { m.want = false; } }
            "quick" => { self.open_quick(); self.desk.game = [by("KC"), by("DET")]; }
            "own" => { let (a, b) = v.split_once(',').unwrap_or((v, "")); if self.save.owns.is_empty() { let mut o = crate::league::Own::new(by("CAR"), 99); if let Ok(f) = std::fs::read(std::env::var("FG_LOGO").unwrap_or_default()) { o.pics[0] = crate::league::clean(&f).unwrap_or_default(); } o.kits[0] = [22, 6, 0, 6, 0, 0, 22, 22]; if let Ok(c) = std::env::var("FG_HEX") { let c = crate::teams::code(&c).unwrap(); o.kits[0][0] = c; o.kits[0][6] = c; } o.shell = 22; o.mask = 6; o.seats = 21; self.save.owns.push(o); } self.edit_own(0); self.desk.tab = a.parse().unwrap(); self.desk.pick = b.parse().ok(); }
            "build" => self.open_builder(),
            "office" => { let (a, b) = v.split_once(',').unwrap_or((v, "0")); if self.save.franchise.is_none() && a != "x" { let mut f = crate::league::Franchise::new(by("DET"), 77, &self.save.owns); for _ in 0..b.parse().unwrap_or(0) { f.play(None); } self.save.franchise = Some(f); } self.open_office(); self.desk.tab = a.parse().unwrap_or(0); self.desk.pick = Some(3); self.desk.theirs = Some(9); if a == "8" || a == "9" { let f = self.save.franchise.as_mut().unwrap(); f.finish(); if a == "9" { f.open_draft(); } } }
            "low" => { self.save.quality = Some(v.parse().unwrap()); }
            "load" => { self.screen = Screen::Menu; self.cover(300, 1.6); }
            // A kick, set up and played by hand: which one, where, seconds in, and the two taps (or none).
            "kick" => { let f: Vec<&str> = v.split(',').collect(); let n = |i: usize, d: f32| f.get(i).and_then(|x| x.parse().ok()).unwrap_or(d); self.start_game([by("DET"), by("GB")], 1, 1, false, 4242); let rig = self.rig.clone(); if let Some(m) = &mut self.game { use crate::kicks::*; use crate::play::*; m.t = 100.0; m.called = true; let g = &mut m.g; let mine = f.get(1) != Some(&"them"); g.has = if mine { 1 } else { 0 }; g.at = n(2, 35.0); g.must = Some(match f[0] { "off" => Must::Kickoff, "punt" => Must::Punt, "point" => Must::Point, _ => Must::Field }); g.pick_plays(None); g.line_up(&rig); let until = n(3, 0.0); let (a, p) = (n(4, 0.0), n(5, -1.0)); if p >= 0.0 { g.meter = Some(Meter { t: 1.0, aim: Some(a), power: Some(p) }); } else if n(4, 9.0) < 5.0 { g.meter = Some(Meter { t: 0.6, aim: Some(a), power: None }); } g.auto = !mine; if mine && p >= 0.0 || !mine && until > 0.0 { g.snap(); } let mut t = 0.0; while t < until { g.tick(&rig, 1.0 / 60.0); t += 1.0 / 60.0; } g.ev.clear(); } }
            // The touchdown banner, so many seconds in: teams/time.
            "td" => { let (v, at) = v.split_once('/').unwrap_or((v, "1.6")); let (a, b) = v.split_once(',').unwrap_or(("DET", "GB")); let t = [by(a), by(b)]; self.start_game(t, 1, 1, false, 4242); if let Some(m) = &mut self.game { m.t = 100.0; m.g.phase = crate::play::Phase::Dead(0.5); m.g.say = format!("Touchdown {}", m.g.guys[7].who.last); m.g.pts = [20, 17]; m.g.has = 0; m.banner = at.parse().unwrap_or(1.6); } }
            "game" => { let (a, b) = v.split_once(',').unwrap_or(("DET", "GB")); let t = [by(a), by(b)]; self.start_game(t, 1, 1, false, 4242); if let Some(m) = &mut self.game { m.t = 100.0; } }
            "moss" => { let (a, b) = v.split_once(',').unwrap_or(("DET", "GB")); let t = [by(a), by(b)]; self.start_game(t, 1, 1, false, 77); let rig = self.rig.clone(); if let Some(m) = &mut self.game { m.t = 100.0; m.g.stage_moss(&rig); } }
            "steal" => { let (a, b) = v.split_once(',').unwrap_or(("LA", "BUF")); let t = [by(a), by(b)]; self.start_game(t, 1, 21, false, 77); let rig = self.rig.clone(); if let Some(m) = &mut self.game { m.t = 100.0; m.g.stage_steal(&rig); } }
            "hit" => { let (a, b) = (by("DET"), by("GB")); let (n, pl) = v.split_once(',').unwrap_or((v, "8")); self.start_game([a, b], 1, 1, false, n.parse().unwrap()); let rig = self.rig.clone(); if let Some(m) = &mut self.game { m.t = 100.0; m.close = true; m.g.at = 40.0; m.g.pick_plays(Some(pl.parse().unwrap())); m.g.auto = true; m.g.line_up(&rig); } }
            "drill" => { let k: usize = v.parse().unwrap(); let (a, b) = if k == 9 { (by("LA"), by("KC")) } else { (by("DET"), by("GB")) }; self.start_game([a, b], 1, 1, false, 31 + k as u64); let rig = self.rig.clone(); if let Some(m) = &mut self.game { m.t = 100.0; m.close = true; if k == 9 { m.g.stage_reel(&rig); } else if (13..17).contains(&k) { m.g.stage_lay(&rig, k as u8 - 12); } else if k == 5 { m.g.stage_snag(&rig); } else if k == 6 { m.g.stage_flip(&rig); } else if k == 8 { m.g.stage_drill(&rig, crate::body::Tackle::Wrap); m.g.cuts = true; } else if k >= 10 { m.g.stage_drill(&rig, if k == 12 { crate::body::Tackle::Toss } else { crate::body::Tackle::Suplex }); } else { m.g.stage_drill(&rig, [crate::body::Tackle::Wrap, crate::body::Tackle::HipDrop, crate::body::Tackle::Drag, crate::body::Tackle::Ankle, crate::body::Tackle::Stick, crate::body::Tackle::Wrap, crate::body::Tackle::Wrap, crate::body::Tackle::Lift][k]); } } }
            // A stadium: team, seconds into the flight, then "day", then "bare".
            "tour" => { let f: Vec<&str> = v.split(',').collect(); self.team = by(f[0]); self.pick = self.team; self.flight = (f.get(1).map_or(0.0, |x| x.parse().unwrap()), f.contains(&"day"), f.contains(&"bare")); self.screen = Screen::Tour; }
            // The man with the ball, knocked off his stride.
            "reel" => { self.start_game([by("DET"), by("KC")], 0, 1, false, 9); let rig = self.rig.clone(); if let Some(m) = &mut self.game { m.t = 100.0; m.close = true; m.called = true; m.g.at = 40.0; m.g.pick_plays(Some(0)); m.g.line_up(&rig); m.g.snap(); m.g.ran = true; m.g.handed = true; m.g.t = 1.0; m.g.auto = true; m.g.ctl = 10; m.g.ball = crate::play::Ball::Held(10); let g = &mut m.g.guys[10]; g.p = Vec2::new(-14.0, m.g.start + 2.0); g.v = Vec2::new(1.5, 7.0); g.reel = v.parse().unwrap(); } }
            // The ball taken away over the middle, and the run back.
            "picked" => { let (v, follow) = v.strip_suffix("/him").map_or((v, false), |v| (v, true)); self.start_game([by("KC"), by("DET")], 1, 1, false, v.parse().unwrap()); let rig = self.rig.clone(); if let Some(m) = &mut self.game { m.t = 100.0; m.called = true; m.g.has = 1; m.g.at = 45.0; if let Some(b) = m.g.stage_pick(&rig, 0) { if follow { m.g.ctl = b; } } m.g.wear(crate::teams::settle([by("KC"), by("DET")], [1, 3], 1)); } }
            // Wrapped up first, then lifted, slammed or thrown.
            "hold" => { let (k, n) = v.split_once(',').unwrap(); self.start_game([by("DET"), by("GB")], 0, 1, false, n.parse().unwrap()); let rig = self.rig.clone(); if let Some(m) = &mut self.game { m.t = 100.0; m.close = true; let to = match k { "slam" => crate::body::Tackle::Lift, "throw" => crate::body::Tackle::Toss, _ => crate::body::Tackle::Suplex }; m.g.stage_drill(&rig, to); m.g.ctl = 16; } }
            "tight" => { self.start_game([by("LA"), by("KC")], 1, 1, false, v.parse().unwrap()); let rig = self.rig.clone(); if let Some(m) = &mut self.game { m.t = 100.0; m.close = true; m.g.must = None; m.g.has = 1; m.g.at = 40.0; m.g.play = crate::book::coded(0); m.g.cover = crate::book::Cover::Man; m.g.auto = true; m.g.steady = true; m.g.line_up(&rig); for k in 11..22 { m.g.guys[k].skill.top *= 0.72; } let c = (11..22).min_by(|a, b| m.g.guys[*a].p.distance(m.g.guys[6].p).total_cmp(&m.g.guys[*b].p.distance(m.g.guys[6].p))).unwrap(); m.g.guys[c].skill.top *= 1.36; m.g.snap(); } }
            "move" => { /* which move, dice */ let (k, n) = v.split_once(',').unwrap(); self.start_game([by("DET"), by("GB")], 1, 1, false, n.parse().unwrap()); let rig = self.rig.clone(); if let Some(m) = &mut self.game { m.t = 100.0; m.close = true; m.g.stage_drill(&rig, crate::body::Tackle::Wrap); m.g.show = Some(match k { "juke" => crate::play::Act::Juke(1.0), "stiff" => crate::play::Act::Stiff, _ => crate::play::Act::Truck }); m.g.guys[10].p = glam::vec2(0.0, 0.0); m.g.guys[16].p = glam::vec2(if k == "stiff" { 1.6 } else { 0.2 }, 11.0); } }
            "emote" => { self.home(); let l: Vec<f32> = v.split(',').map(|x| x.parse().unwrap()).collect(); self.emote = Some(crate::emote::Emote { test: Some((l[0], l[1], l[2])), clock: l.get(3).copied().unwrap_or(0.0), ..Default::default() }); }
            // A play with sharp-eyed referees: dice.
            "flag" => { let (a, b) = (by("DET"), by("GB")); self.start_game([a, b], 1, 1, false, v.parse().unwrap()); let rig = self.rig.clone(); if let Some(m) = &mut self.game { m.t = 100.0; m.called = true; m.g.calls = 14.0; m.g.auto = true; m.g.at = 40.0; m.g.must = None; m.g.has = 1; m.g.pick_plays(None); m.g.line_up(&rig); } }
            // What the referee says: 0 against them, with a choice, 1 before the snap, 2 against him, 3 only the badge.
            "ref" => { use crate::flags::Foul; let k: u32 = v.parse().unwrap(); self.start_game([by("DET"), by("GB")], 1, 1, false, 5); let rig = self.rig.clone(); if let Some(m) = &mut self.game { m.t = 100.0; m.called = true; m.g.at = 40.0; m.g.must = None; m.g.has = 1; m.g.pick_plays(None); m.g.line_up(&rig); m.g.calls = 1.0; m.g.note(); m.g.calls = 0.0; m.g.gain = 14.0; m.g.down = 3; m.g.at = 36.0; let (f, by, on) = [(Foul::Rough, 14, Some(10)), (Foul::FalseStart, 3, None), (Foul::Holding, 2, Some(13)), (Foul::Facemask, 15, Some(10))][k as usize]; let p = m.g.guys[by].p; m.g.throw_flag(f, by, on, p); m.g.weigh(); m.g.phase = crate::play::Phase::Dead(1.5); m.judged(k != 3); m.g.stop = true; } }
            // The two ways to start a team.
            "fork" => { self.home(); self.open_builder(); self.desk.fork = true; self.desk.like = 9; }
            "rec" => {}
            // Something out of a whole game, up close: tackle or catch, which one, seed.
            "scene" => { let f: Vec<&str> = v.split(',').collect(); let (a, b) = (by("DET"), by("GB")); let s: u64 = f[2].parse().unwrap(); self.start_game([a, b], 0, 1, false, s); let rig = self.rig.clone(); if let (Some(m), Some(x)) = (&mut self.game, crate::scout::find(&rig, [a, b], s, f[0], f[1].parse().unwrap(), if f[0] == "catch" { 42 } else { 60 }, 1.0 / 60.0 * crate::game::PACE[1])) { m.t = 100.0; m.called = true; m.g = x.g; m.film = Some((x.two, x.from)); } }
            "subs" => { if let Some(m) = &mut self.game { m.paused = true; m.subs = Some(crate::subs::Sheet { unit: v.parse().unwrap(), pick: 2, page: 0 }); } }
            "board" => { if let Some(m) = &mut self.game { m.board = v != "off"; if v == "def" { m.g.has = 1 - m.g.mine; } else { m.menu = v.parse().unwrap_or(0); } m.g.t = 0.0; } }
            "def" => { /* seed, who, seconds in */ let mut l = v.split(','); let mut n = || l.next().and_then(|x| x.parse::<f32>().ok()).unwrap_or(0.0); let (seed, k, t) = (n(), n() as usize, n()); self.start_match([by("DET"), by("KC")], 0, 1, Who::Team, seed as u64); let rig = self.rig.clone(); if let Some(m) = &mut self.game { m.t = 100.0; m.g.has = 1; m.g.must = None; m.g.at = 40.0; m.g.gain = 10.0; m.g.down = 1; m.g.pick_plays(None); m.g.play = &crate::book::PLAYS[4]; m.g.line_up(&rig); if k > 10 { m.g.act(crate::play::Act::Be(k)); } m.want = true; m.called = true; if t > 0.0 { m.g.act(crate::play::Act::Snap); for _ in 0..(t * 60.0) as usize { m.g.tick(&rig, 1.0 / 60.0); } } } }
            "book" => { self.open_plays(); self.board.tab = v.parse().unwrap(); }
            "draw" => { let (k, man) = v.split_once(',').unwrap(); self.open_plays(); self.board.draw = Some((None, crate::book::Draw::from(crate::book::coded(k.parse().unwrap())))); self.board.man = man.parse().unwrap(); }
            "try" => { let (k, t) = v.split_once(',').unwrap(); let mut d = crate::book::Draw::from(crate::book::coded(k.parse().unwrap())); d.name = "My Play".into(); self.save.plays = vec![d]; crate::book::learn(&self.save.plays); self.try_play(crate::book::OWN); if let Some(m) = &mut self.game { let t: f32 = t.parse().unwrap(); m.t = 100.0; if t > 0.0 { let rig = self.rig.clone(); m.g.act(crate::play::Act::Snap); for _ in 0..(t * 60.0) as usize { m.g.tick(&rig, 1.0 / 60.0); } } } }
            "route" => { let (n, k) = v.split_once(',').unwrap(); let k: usize = k.parse().unwrap(); self.start_game([by("DET"), by("KC")], 0, 1, false, n.parse().unwrap()); let rig = self.rig.clone(); if let Some(m) = &mut self.game { m.t = 100.0; m.g.has = 0; m.g.at = 40.0; m.g.gain = 10.0; m.g.down = 1; m.g.pick_plays(Some(k)); m.g.line_up(&rig); m.g.ctl = 6; m.want = true; m.called = true; } }
            // One of those catches at the line, live: which one, how many pictures in.
            "toe" => { self.start_game([10, 11], 0, 1, false, 5); let (k, n) = v.split_once(',').unwrap(); let rig = self.rig.clone(); if let Some(m) = &mut self.game { m.t = 100.0; m.called = true; m.close = true; let mut g = crate::review::close_one(k.parse().unwrap(), &rig); let dt = 1.0 / 60.0 * crate::game::PACE[1]; while g.t <= 0.8 { g.tick(&rig, dt); } g.act(crate::play::Act::Snap); for _ in 0..n.parse::<u32>().unwrap() { g.tick(&rig, dt); } g.ev.clear(); m.g = g; } }
            // Practice: the list, or a play in it and how many pictures in: "list" or play,frames,defend,alone.
            "camp" => { if v == "list" { self.open_camp(None); } else { let f: Vec<usize> = v.split(',').map(|x| x.parse().unwrap()).collect(); self.try_play(f[0]); let rig = self.rig.clone(); if let Some(m) = &mut self.game { m.camp = Some(crate::plays::Camp { defend: f[2] == 1, alone: f[3] == 1, runs: 3, good: 2, best: 24, ..Default::default() }); crate::plays::again(m, &rig); m.t = 100.0; if f[1] > 0 { m.g.act(crate::play::Act::Snap); } for _ in 0..f[1] { m.g.ev.clear(); m.g.tick(&rig, 1.0 / 60.0 * crate::game::PACE[1]); let c = m.camp.unwrap(); c.clear(&mut m.g); } } } }
            // One pass, played unseen up to a moment: seed, play, how many pictures in.
            "pass" => { self.start_game([10, 11], 0, 1, false, 5); let f: Vec<u64> = v.split(',').map(|x| x.parse().unwrap()).collect(); let rig = self.rig.clone(); if let Some(m) = &mut self.game { m.t = 100.0; m.called = true; let mut g = crate::play::Game::new([10, 11], 0, 300.0, f[0], &rig); g.auto = true; g.has = 0; g.at = 40.0; g.pick_plays(Some(f[1] as usize)); g.line_up(&rig); g.snap(); for _ in 0..f[2] { g.ev.clear(); g.tick(&rig, 1.0 / 60.0 * crate::game::PACE[1]); } m.g = g; m.close = f.len() > 3; } }
            "edge" => { self.start_game([10, 11], 0, 1, false, 5); let rig = self.rig.clone(); if let Some(m) = &mut self.game { m.t = 100.0; m.called = true; m.g = crate::review::close_one(v.parse().unwrap(), &rig); } }
            // One of those catches, played out unseen up to the booth's replay of it.
            "var" => { self.start_game([10, 11], 0, 1, false, 5); let rig = self.rig.clone(); if let Some(m) = &mut self.game { m.t = 100.0; m.called = true; let mut g = crate::review::close_one(v.split('/').next().unwrap().parse().unwrap(), &rig); let dt = 1.0 / 60.0 * crate::game::PACE[1]; while g.t <= 0.8 { g.tick(&rig, dt); } g.act(crate::play::Act::Snap); let mut late = 0; for _ in 0..1400 { g.ev.clear(); g.tick(&rig, dt); m.tape.roll(&g, &rig, dt); if g.review.is_some() { late += 1; if late > 95 { break; } } } if let Some(r) = g.review { let mut w = m.tape.booth(r); if let Some((_, l)) = v.split_once('/') { w.cue(l.parse().unwrap(), 99.0); } m.watch = Some(w); } else { eprintln!("no review: {}", g.say); } m.g = g; } }
            "booth" => { if let Some(m) = &mut self.game { let r = crate::review::Review { truth: false, call: true, score: false, y: 0.0, spot: vec3(-24.4, 53.63, 0.05), ago: 0.0, i: 6, since: 0.5, marks: [None; 3] }; m.g.review = Some(r); m.watch = Some(m.tape.booth(r)); } }
            "drop" => { if let Some(j) = &mut self.clip { j.stop(); } }
            "keep" => { if let Some(m) = &mut self.game { let mut w = m.tape.watch(); if let Ok(s) = v.parse() { w.short(s); } m.watch = Some(w); } self.keep_clip(); if let Some(j) = &mut self.clip { j.tied = true; } }
            "clip" => { if let Some(m) = &mut self.game { let mut w = m.tape.watch(); if let Ok(s) = v.parse() { w.short(s); } m.watch = Some(w); } self.keep_clip(); }
            "drips" => { let k: usize = v[2..].parse().unwrap(); let l = (0..5).map(|i| { let b = Look { body: 3, last: String::new(), sleeves: 3, visor: 0, bands: 0, num: i as u32 + 1, skin: [6, 4, 2, 5, 1][i], hang: true, ..Look::default() }; (match k { 0 => Look { glove_kind: i + 1, gloves: [0, 0, 5, 2, 11][i], glove_col2: [1, 1, 2, 10, 0][i], sleeves: 0, last: GLOVES[i + 1].into(), ..b }, 1 => Look { sleeve_kind: i, sleeve_col: [1, 2, 0, 0, 1][i], sleeve_col2: [0, 1, 1, 1, 2][i], last: SLEEVES[i].into(), ..b }, _ => Look { sleeve_kind: (i + 5).min(7), sleeve_col: [2, 1, 0, 1, 1][i], sleeve_col2: [0, 2, 1, 0, 0][i], glove_kind: [6, 7, 5, 3, 2][i], last: SLEEVES[(i + 5).min(7)].into(), ..b } }, false) }).take(if k == 2 { 3 } else { 5 }).collect(); self.line(by(&v[..2]), l, 0.72); self.screen = Screen::Uniforms; self.title = Some("hair"); }
            // The five helmets in a row: team, then "side", "back" or "masks".
            // Seven gloves from a number on: team/from.
            "gloves" => { let (t, o) = v.split_once('/').unwrap_or((v, "1")); let from: usize = o.parse().unwrap_or(1); let l = (from..(from + 6).min(17)).map(|k| (Look { glove_kind: k, last: GLOVES[k].into(), skin: k % 7, ..Look::default() }, false)).collect(); self.line(by(t), l, 0.62); for m in &mut self.models { m.at.y = 0.0; m.yaw = 0.9; } self.screen = Screen::Uniforms; self.title = Some("palms"); }
            "helms" => { let (t, o) = v.split_once('/').unwrap_or((v, "")); let n = if o == "masks" { 8 } else { 7 }; let l = (0..n).map(|k| (Look { helmet: if o == "masks" { 1 } else { k }, mask: if o == "masks" { k } else { [0, 4, 3, 1, 5, 7, 6][k] }, visor: 0, mouth: 0, hair: 1, last: if o == "masks" { crate::helm::MASKS[k] } else { crate::helm::SHELLS[k] }.into(), skin: k % 7 + 1, ..Look::default() }, false)).collect(); self.line(by(t), l, 0.36); for m in &mut self.models { m.at.y = 0.0; m.yaw = match o { "side" => 1.35, "back" => 2.6, "masks" => 0.25, _ => 0.55 }; } self.screen = Screen::Uniforms; self.title = Some("mouth"); }
            // His gear in rows of five: team / arms, ink, calves or feet / from.
            "gear" => { let o: Vec<&str> = v.split('/').collect(); let from: usize = o.get(2).and_then(|x| x.parse().ok()).unwrap_or(0); let kind = o[1]; let n = match kind { "arms" => 16, "ink" => 7, "calves" => 9, _ => 10 }; let l = (from..(from + 5).min(n)).map(|k| { let b = Look { body: 3, visor: 0, bands: 0, sleeves: 0, num: k as u32 + 1, no_towel: true, skin: [2, 5, 1, 4, 3][k % 5], ..Look::default() }; (match kind { "arms" => Look { sleeves: 3, sleeve_kind: k, sleeve_col: [1, 2, 0, 2, 1][k % 5], sleeve_col2: [0, 0, 2, 1, 2][k % 5], last: crate::look::SLEEVES[k].into(), ..b }, "ink" => Look { ink: k, last: if k == 6 { "Rubi" } else { crate::look::INKS[k] }.into(), ..b }, "calves" => Look { calf: k, last: crate::look::CALVES[k].into(), ..b }, _ => Look { boot: k, cleats: [1, 0, 2, 0, 1][k % 5], last: crate::look::BOOTS[k].into(), ..b } }, false) }).collect(); self.line(by(o[0]), l, if kind == "arms" || kind == "ink" { 0.72 } else { 0.55 }); for m in &mut self.models { m.at.y = 0.0; m.yaw = o.get(3).and_then(|x| x.parse().ok()).unwrap_or(if kind == "feet" { 0.95 } else { 0.35 }); } self.screen = Screen::Uniforms; self.title = Some(match kind { "arms" | "ink" => "hair", "feet" => "feet", _ => "legs" }); }
            "mouth" => { let l = [1, 4, 8, 10, 11, 12].iter().map(|m| (Look { mouth: *m, hang: true, visor: 0, last: MOUTHS[*m].into(), skin: *m % 7, ..Look::default() }, false)).collect(); self.line(by(v), l, 0.60); for m in &mut self.models { m.at.y = 0.0; m.yaw = 0.0; } self.screen = Screen::Uniforms; self.title = Some("mouth"); }
            "face" => { let t = by(v.split('/').next().unwrap()); let p = roster::at(t, "WR", 0).unwrap(); let o = v.split_once('/').map_or("", |x| x.1); let l = Look { mouth: 8, hang: true, visor: if o == "" { 7 } else { 0 }, no_helmet: o == "bare" || o.starts_with("front"), hair: 4, black: true, skin: 4, ..p.look() }; self.line(t, vec![(l, false)], 1.0); self.models[0].yaw = if o.starts_with("front") { o[5..].parse().unwrap_or(0.0) } else if o == "side" || o == "bare" { std::f32::consts::FRAC_PI_2 } else { 0.42 }; self.screen = Screen::Uniforms; self.title = Some("face"); }
            "near" => { let (t, o) = v.split_once('/').unwrap(); let p = roster::at(by(t), "WR", 0).unwrap(); let l = Look { no_towel: o == "legs", ..p.look() }; self.line(by(t), vec![(l, false)], 1.0); self.models[0].yaw = if o == "back" { 2.9 } else { 0.35 }; self.screen = Screen::Uniforms; self.title = Some(match o { "feet" => "feet", "legs" => "legs", _ => "chest" }); }
            "back" => { for m in &mut self.models { m.yaw = std::f32::consts::PI * 0.88; m.anim.reset(&self.rig); } }
            "div" => { self.screen = Screen::Uniforms; self.models.clear(); let (c, d) = v.split_once(',').unwrap(); let l: Vec<usize> = (0..32).filter(|i| all()[*i].conf == c.parse::<usize>().unwrap() && all()[*i].div == d.parse::<usize>().unwrap()).collect(); for (i, t) in l.iter().enumerate() { for k in 0..2 { let j = i * 2 + k; let mut w = Look { num: [12, 88, 5, 24, 10, 81, 7, 21][j], last: all()[*t].name.clone(), skin: (j * 3 + 2) % 7, hair: (j / 2 + j) % 2, sleeves: j % 4, visor: [2, 0, 1, 4][(i + k) % 4], mouth: [1, 0, 2, 4][j % 4], towel: (j + 1) % 2, ..Look::default() }; w.gloves = [1, 2][k]; let x = -(j as f32 - 3.5) * 0.98 + if k == 0 { -0.08 } else { 0.08 }; let m = self.model(*t, k, w, Vec2::new(x, 0.0), if k == 0 { 0.0 } else { 2.75 }, false); self.models.push(m); } } self.pick = l[0]; }
            "away" => { for m in &mut self.models { m.kit = 1; } }
            "team" => { self.team = by(v); self.cast(); self.screen = Screen::Menu; }
            _ => { self.screen = Screen::Menu; self.cast(); } } }
        if let Some(n) = what.strip_prefix("rec:") { let from: u32 = n.split_once('@').map_or(0, |x| x.1.parse().unwrap()); if let Some(s) = &mut self.shot { s.need = from; } if w <= from { self.sound.take(1.0 / 60.0); return; } { ctx.send_viewport_cmd(egui::ViewportCommand::Screenshot(Default::default())); } return; }
        let need = if what.starts_with("menu") || what.starts_with("team") { 100 } else { 30 }; if let Some(s) = &mut self.shot { s.need = need; } if w == need { ctx.send_viewport_cmd(egui::ViewportCommand::Screenshot(Default::default())); }
    }
    /// Frames a second he asked for.
    pub fn fps(&self) -> u32 { crate::screen::wanted(self.save.fps) }
    /// The speed the picture is sized for: never more than the screen shows.
    pub fn goal(&self) -> f32 { self.fps().min(crate::screen::hertz()) as f32 }
    /// Holds a frame back when the screen is quicker than he asked for. An iPhone does this by itself.
    fn pace(&mut self) {
        if self.shot.is_some() || cfg!(any(target_os = "ios", target_arch = "wasm32")) || self.fps() == crate::screen::FREE { self.due = None; return; }
        let step = std::time::Duration::from_secs_f64(1.0 / self.fps() as f64); let now = web_time::Instant::now(); let slack = std::time::Duration::from_millis(2);
        let due = self.due.filter(|d| *d + step > now).unwrap_or(now); if due > now + slack { std::thread::sleep(due - now - slack); } self.due = Some(due + step);
    }
    pub fn cover(&mut self, all: u32, least: f32) { self.load = Some(Load { n: 0, t: 0.0, bar: 0.0, all, least }); }
    fn loading(&mut self, ctx: &Context, dt: f32) {
        if self.legend.is_none() { self.legend = picture(ctx, "legend", include_bytes!("../assets/legend.png")); }
        let Some(l) = &mut self.load else { return }; l.n += 1; l.t += dt; let n = l.n as usize; let (all_n, least) = (l.all, l.least);
        // One team's badge a frame, so the bar moves for a reason.
        if n > 3 && n - 4 < all().len() && all_n as usize > all().len() { self.logo(ctx, n - 4); }
        let Some(l) = &mut self.load else { return }; let to = (l.n as f32 / all_n as f32).min(l.t / least).min(1.0); l.bar = l.bar.max(to); if l.bar >= 1.0 && l.t < least + 90.0 { l.t = l.t.max(least + 100.0); }
        let gone = if l.bar >= 1.0 { ((l.t - least - 100.0) / 0.4).clamp(0.0, 1.0) } else { 0.0 }; let (bar, t) = (l.bar, l.t); if gone >= 1.0 { self.load = None; self.born = self.t; return; }
        let r = ctx.screen_rect(); let a = 1.0 - gone; let up = if t < 50.0 { (t * 2.5).min(1.0) } else { 1.0 }; let up = 1.0 - (1.0 - up).powi(3);
        egui::Area::new("cover".into()).order(egui::Order::Foreground).fixed_pos(r.min).constrain(false).show(ctx, |ui| {
            ui.allocate_rect(r, egui::Sense::click_and_drag()); let p = ui.painter(); p.rect_filled(r, 0.0, fade(Color32::BLACK, a));
            let w = (r.width() * 0.52).min(r.height() * 1.15); let c = r.center() - vec2(0.0, r.height() * 0.04);
            if let Some(m) = &self.legend { let s = m.size_vec2(); let w = w * (0.94 + 0.06 * up); p.image(m.id(), Rect::from_center_size(c, vec2(w, w * s.y / s.x)), Rect::from_min_max(Pos2::ZERO, pos2(1.0, 1.0)), fade(Color32::WHITE, a * up)); }
            let b = Rect::from_center_size(pos2(c.x, r.bottom() - r.height() * 0.13), vec2(w * 0.62, (r.height() * 0.006).max(2.0)));
            p.rect_filled(b, 0.0, fade(Color32::from_rgb(38, 38, 42), a * up)); p.rect_filled(Rect::from_min_size(b.min, vec2(b.width() * bar, b.height())), 0.0, fade(RED, a * up));
        });
    }
    /// Frames a second, small, in the corner.
    fn count(&self, ctx: &Context) {
        if self.save.no_count || self.load.is_some() || (self.shot.is_some() && self.screen != Screen::Settings) { return; }
        let r = ctx.screen_rect(); let k = r.height() / 720.0; let p = ctx.layer_painter(egui::LayerId::new(egui::Order::Foreground, "fps".into()));
        let q = Rect::from_min_size(pos2(r.center().x - 37.0 * k, r.top() + self.safe[1] + 5.0 * k), vec2(74.0, 24.0) * k); p.rect_filled(q, 4.0 * k, Color32::from_black_alpha(140));
        let ok = self.rate / self.goal(); text(&p, q.center(), Align2::CENTER_CENTER, format!("{:.0} FPS", self.rate), semi(18.0 * k), if ok > 0.9 { Color32::from_rgb(90, 230, 130) } else if ok > 0.6 { GOLD } else { Color32::from_rgb(255, 110, 100) });
    }
    /// Out to the edges of the glass, behind the notch.
    pub fn glass(&self, r: Rect) -> Rect { let e = self.safe; Rect::from_min_max(r.min - vec2(e[0], e[1]), r.max + vec2(e[2], e[3])) }
    /// One picture of a clip: drawn out of sight in full HD at the best quality, whatever the game runs at. Without one it only fetches those drawn before.
    #[cfg(not(target_arch = "wasm32"))]
    pub fn film(&self, on: &egui::Painter, r: Rect, s: Vec<Shot>, to: &crate::clip::Saver, sharp: f32, show: bool) {
        let s: Vec<Shot> = s.into_iter().map(|s| Shot { fine: to.cut().fine, scale: sharp, film: true, ..s }).collect(); let (g, rig, to) = (self.gfx.clone(), self.rig.clone(), to.lens());
        on.add(egui::PaintCallback { rect: r, callback: Arc::new(egui_glow::CallbackFn::new(move |i, p| {
            let mut g = g.lock().unwrap(); let gl = p.gl(); if g.is_none() { match Gfx::new(gl, rig.clone()) { Ok(x) => *g = Some(x), Err(e) => { eprintln!("Graphics: {e}"); return; } } }
            let v = i.viewport_in_pixels(); let onto = show.then(|| ([v.left_px, v.from_bottom_px, v.width_px, v.height_px], p.intermediate_fbo().or_else(|| unsafe { crate::gfx::screen(gl) })));
            unsafe { to.take(gl, g.as_mut().unwrap(), &s, onto); }
        })) });
    }
    /// Draws the 3D picture under everything else.
    pub fn scene(&self, ui: &Ui, r: Rect, mut s: Shot) {
        if !s.film { s.fine = self.save.fine(); s.scale *= self.ease.fit(); }
        if self.shot.as_ref().is_some_and(|h| h.wait < h.need) { return; }
        let (g, rig) = (self.gfx.clone(), self.rig.clone());
        let r = self.glass(r);
        ui.painter().add(egui::PaintCallback { rect: r, callback: Arc::new(egui_glow::CallbackFn::new(move |i, p| {
            use egui_glow::glow::HasContext; let mut g = g.lock().unwrap(); let gl = p.gl();
            if g.is_none() { match Gfx::new(gl, rig.clone()) { Ok(x) => *g = Some(x), Err(e) => { eprintln!("Graphics: {e}"); return; } } }
            let v = i.viewport_in_pixels(); let fb = p.intermediate_fbo().or_else(|| unsafe { crate::gfx::screen(gl) });
            g.as_mut().unwrap().paint(gl, &s, [v.left_px, v.from_bottom_px, v.width_px, v.height_px], fb);
        })) });
    }
    pub fn stage(&self, eye: Vec3, at: Vec3, fov: f32, men: Vec<Man>, balls: Vec<(Vec3, glam::Quat)>) -> Shot { Shot { eye, at, fov, men, balls, home: self.team, time: self.t as f32, night: true, cheer: 0.5, lines: None, flip: false, stage: true, open: false, blur: 0.012, scale: 1.0, film: false, fine: 2, score: [0, 0, self.team as i32, self.team as i32, 0, 0], rings: vec![] } }

    fn menu(&mut self, ui: &mut Ui, r: Rect, dt: f32) {
        let u = (r.height() / 720.0).min(r.width() / 1200.0); let t = self.t as f32; let into = if self.shot.is_some() { 9.0 } else { (self.t - self.born) as f32 };
        if self.shot.is_none() && !std::mem::replace(&mut self.sought, true) { self.seek_song(); }
        self.groove(dt); let t = match self.emote { Some(e) if e.test.is_some() => e.clock, _ => t }; let show = self.emote.map_or(0.0, |e| ramp(e.k, 0.0, 1.0)); self.models[0].yaw = (0.30 + (t * 0.35).sin() * 0.08) * (1.0 - 0.75 * show);
        let (men, balls) = self.stand(dt);
        // Low and close, drifting slowly, him right of the middle.
        let wide = r.width() / r.height(); let a = (t * 0.12).sin(); let side = -0.36 * wide;
        let mut s = self.stage(vec3((side * 1.0 + a * 0.16) * (1.0 + 0.32 * show), -3.45 - 0.05 * a - 1.35 * show, 0.98 - 0.02 * show), vec3(side * 0.93 * (1.0 + 0.32 * show), 0.0, 1.10 + 0.045 * show), 32.0, men, balls); s.blur = 0.017; self.scene(ui, r, s);
        let p = ui.painter().clone(); let team = all()[self.team].clone(); let main = rgb(team.main()); let lit = bright(main, rgb(team.second())); let full = Rect::from_min_max(Pos2::ZERO, pos2(1.0, 1.0)); let wide = self.glass(r); let ease = |x: f32| 1.0 - (1.0 - x.clamp(0.0, 1.0)).powi(3);
        blend(&p, Rect::from_min_max(wide.min, pos2(r.left() + r.width() * 0.50, wide.bottom())), fade(NAVY, 0.88 * (1.0 - 0.6 * show)), Color32::TRANSPARENT, false);
        blend(&p, Rect::from_min_max(pos2(wide.left(), r.bottom() - 420.0 * u), wide.max), Color32::TRANSPARENT, fade(NAVY, 0.98 * (1.0 - 0.7 * show)), true);
        let x = r.left() + (40.0 * u).max(r.width() * 0.030); let far = r.right() - (40.0 * u).max(r.width() * 0.030); let away = 330.0 * u * show;
        // While he dances the tiles are out of the way. A tap brings them back.
        if show > 0.6 { let (_, hit) = press(ui, wide, "dance"); text(&p, pos2(x, r.bottom() - 30.0 * u), Align2::LEFT_CENTER, "TAP FOR THE MENU", semi(17.0 * u), fade(Color32::WHITE, (show - 0.6) * 1.8)); if hit { if let Some(e) = &mut self.emote { if e.test.is_none() { e.over = true; } } } }
        // The tiles: what he plays most is biggest.
        const GAP: f32 = 10.0; let share = (far - x - GAP * u * 4.0) / 5.0; let low = r.bottom() - 26.0 * u; let small = 66.0 * u; let tall = 178.0 * u; let mut hit = None;
        for (i, (n, d, k)) in [("PLAY NOW", "Any two teams. Your player or the whole team.", I_BALL), ("PRACTICE", "Any play, over and over", I_WHISTLE), ("CAREER", crate::teams::word("Get drafted. Win a ring.", "Four years, then go pro."), I_TROPHY), (crate::teams::word("FRANCHISE", "DYNASTY"), crate::teams::word("Trades, cap and the draft", "Recruit and win it all"), I_OFFICE), ("TEAM BUILDER", "", I_SHIELD), ("PLAYBOOK", "", I_PENCIL), ("MY PLAYER", "", I_PLAYER), ("TEAMS", "", I_HELMET), ("SETTINGS", "", I_COG)].into_iter().enumerate() {
            let on = ease((into - 0.10) * 2.4 - i as f32 * 0.13); let big = i < 4; let (col, span) = match i { 0 => (0, 2), 1 => (4, 1), 2 => (2, 1), 3 => (3, 1), i => (i - 4, 1) };
            let q = Rect::from_min_size(pos2(x + col as f32 * (share + GAP * u), if big { low - small - GAP * u - tall } else { low - small } + (1.0 - on) * 70.0 * u + away), vec2(share * span as f32 + GAP * u * (span - 1) as f32, if big { tall } else { small }));
            let (hot, tap) = if show < 0.4 { press(ui, q, ("menu", i)) } else { (0.0, false) }; if tap { hit = Some(i); } let c = p.with_clip_rect(q.intersect(p.clip_rect())); let seen = on * (1.0 - show * 0.6);
            if i == 0 { blend(&c, q, fade(mix(main, Color32::WHITE, hot * 0.10), seen), fade(mix(main, NAVY, 0.62), seen), false); if let Some(g) = self.logo(ui.ctx(), self.team) { let w = (300.0 + 22.0 * hot) * u; c.image(g.id(), Rect::from_center_size(pos2(q.right() - 112.0 * u, q.center().y + 8.0 * u), vec2(w, w)), full, fade(Color32::WHITE, 0.30 * seen)); } blend(&c, Rect::from_min_max(pos2(q.left(), q.center().y - 20.0 * u), q.max), Color32::TRANSPARENT, fade(NAVY, 0.45 * seen), true); }
            else { blend(&c, q, fade(mix(TILE, Color32::WHITE, 0.05 + hot * 0.07), 0.94 * seen), fade(TILE, 0.94 * seen), true); let w = if big { (128.0 + 14.0 * hot) * u } else { 0.0 }; if big { icon(&c, pos2(q.right() - 62.0 * u, q.top() + 66.0 * u), w, k, fade(mix(Color32::WHITE, lit, hot), (0.12 + 0.5 * hot) * seen)); } }
            if big { let y = q.bottom() - 24.0 * u; let size = if i == 0 { 62.0 } else { 34.0 } * u; let sub = if i == 0 { 18.0 } else { 15.5 } * u; let ink = if i == 0 { on_dark(main) } else { Color32::WHITE }; text(&c, pos2(q.left() + 18.0 * u, y), Align2::LEFT_CENTER, d, semi(sub), fade(if i == 0 { Color32::from_rgb(232, 234, 240) } else { GREY }, seen)); text(&c, pos2(q.left() + 18.0 * u, y - 11.0 * u), Align2::LEFT_BOTTOM, n, black(size), fade(ink, seen)); }
            else { icon(&c, pos2(q.left() + 34.0 * u, q.center().y), 32.0 * u, k, fade(mix(GREY, lit, hot), seen)); text(&c, pos2(q.left() + 62.0 * u, q.center().y), Align2::LEFT_CENTER, n, black(23.0 * u), fade(Color32::WHITE, seen)); }
            // A line in his team's color under the one he is on.
            c.rect_filled(Rect::from_min_size(q.left_bottom() - vec2(0.0, 4.0 * u), vec2(q.width() * if i == 0 { 1.0 } else { hot }, 4.0 * u)), 0.0, fade(if i == 0 { Color32::WHITE } else { lit }, seen)); c.rect_stroke(q, 0.0, egui::Stroke::new(1.0, fade(Color32::WHITE, (0.09 + 0.25 * hot) * seen)), egui::StrokeKind::Inside);
        }
        // His team, over the tiles.
        let k = ease(into * 2.0) * (1.0 - show); let y = low - small - tall - 40.0 * u; let slide = (1.0 - k) * -60.0 * u;
        let n = text(&p, pos2(x + slide - 2.0 * u, y), Align2::LEFT_BOTTOM, team.name.to_uppercase(), black(92.0 * u), fade(Color32::WHITE, k)); p.rect_filled(Rect::from_min_size(pos2(x + slide, n.top() - 24.0 * u), vec2(46.0, 5.0) * u), 0.0, fade(lit, k)); text(&p, pos2(x + slide + 58.0 * u, n.top() - 21.0 * u), Align2::LEFT_CENTER, format!("{}   |   {}", team.city.to_uppercase(), team.place.to_uppercase()), semi(17.0 * u), fade(Color32::from_rgb(214, 218, 228), k));
        // The bar along the top.
        let bar = Rect::from_min_max(wide.min, pos2(wide.right(), r.top() + 78.0 * u)); p.rect_filled(bar, 0.0, fade(NAVY, 0.90 * (1.0 - show))); p.rect_filled(Rect::from_min_max(pos2(wide.left(), bar.bottom() - 1.0), bar.max), 0.0, fade(Color32::WHITE, 0.10 * (1.0 - show))); let mid = r.top() + 39.0 * u;
        if let Some(m) = &self.mark { let h = 118.0 * u; let s = m.size_vec2(); p.image(m.id(), Rect::from_min_size(pos2(x - 4.0 * u, r.top() + 6.0 * u), vec2(h * s.x / s.y, h)), full, fade(Color32::WHITE, 1.0 - 0.0 * show)); }
        if show < 0.4 {
            // Which league: the pros or college.
            let col = crate::teams::college(); let mut cross = false; let mut bx = x + 176.0 * u;
            for (i, n) in ["PRO", "COLLEGE"].into_iter().enumerate() { let g = p.layout_no_wrap(n.into(), black(27.0 * u), Color32::WHITE); let b = Rect::from_min_size(pos2(bx, r.top()), vec2(g.size().x + 40.0 * u, 78.0 * u)); bx = b.right(); let (hot, hit) = press(ui, b, ("league", i)); let on = (i == 1) == col; text(&p, b.center(), Align2::CENTER_CENTER, n, black(27.0 * u), fade(Color32::WHITE, (if on { 1.0 } else { 0.5 + 0.4 * hot }) * (1.0 - show))); if on { p.rect_filled(Rect::from_min_max(pos2(b.left() + 16.0 * u, b.bottom() - 5.0 * u), pos2(b.right() - 16.0 * u, b.bottom())), 0.0, fade(lit, 1.0 - show)); } cross |= hit && !on; }
            if cross { self.cross(); return; }
            // Him: number, name and what he plays.
            let l = self.me.clone(); let name = if l.last.is_empty() { crate::teams::word("ROOKIE", "FRESHMAN").to_string() } else { l.last.to_uppercase() }; let nb = Rect::from_center_size(pos2(far - 27.0 * u, mid), vec2(54.0, 54.0) * u); p.rect_filled(nb, 3.0 * u, main); text(&p, nb.center(), Align2::CENTER_CENTER, l.num, black(34.0 * u), on(main));
            let a = text(&p, pos2(nb.left() - 14.0 * u, mid - 11.0 * u), Align2::RIGHT_CENTER, name, black(26.0 * u), Color32::WHITE); let b = text(&p, pos2(nb.left() - 14.0 * u, mid + 15.0 * u), Align2::RIGHT_CENTER, format!("{}   {}'{}\"   {} LB", crate::career::POS[self.save.post.unwrap_or(2).min(7)].0, l.height / 12, l.height % 12, l.weight), semi(15.5 * u), GREY); let mut end = a.left().min(b.left()) - 26.0 * u;
            // What is playing, and on to the next.
            if let (Some((k, _)), true) = (self.sound.now, self.save.music.unwrap_or(2) > 0) { let (n, by, _) = crate::sound::SONGS[k]; let nx = Rect::from_center_size(pos2(end - 22.0 * u, mid), vec2(44.0, 44.0) * u); let (hot, hit) = press(ui, nx, "next song"); p.rect_filled(nx, 3.0 * u, fade(Color32::WHITE, 0.08 + 0.16 * hot)); let c = nx.center(); for d in [-6.0, 3.0] { p.add(egui::Shape::convex_polygon(vec![c + vec2(d, -7.0) * u, c + vec2(d + 8.0, 0.0) * u, c + vec2(d, 7.0) * u], Color32::WHITE, egui::Stroke::NONE)); } p.rect_filled(Rect::from_min_size(c + vec2(11.0, -7.0) * u, vec2(2.5, 14.0) * u), 0.0, Color32::WHITE);
                end = nx.left() - 14.0 * u; let own = k == crate::emote::SONG && self.emote.is_some_and(|e| e.own.is_some()); let (n, by) = if own { ("Your song", "") } else { (n, by) }; text(&p, pos2(end, mid - 9.0 * u), Align2::RIGHT_CENTER, n, bold(19.0 * u), Color32::WHITE); text(&p, pos2(end, mid + 13.0 * u), Align2::RIGHT_CENTER, by, semi(14.5 * u), GREY); if hit { self.sound.skip(); } }
        }
        if let Some(i) = hit { match i { 0 => self.open_quick(), 1 => self.open_camp(None), 2 => self.open_slots(), 3 => self.open_office(), 4 => self.open_builder(), 5 => self.open_plays(), 6 => self.open_maker(false, false, 1), 7 => { self.title = None; self.screen = Screen::Uniforms; self.pick = self.team; self.mate = Some((0, 0)); self.meet(); } _ => self.screen = Screen::Settings } }
    }
    /// Over to the other league, with its own careers, franchise and teams.
    pub fn cross(&mut self) { self.save.team = Some(self.team); self.save.stash(); self.save.cross(); crate::teams::set_college(self.save.college); self.desk = Default::default(); self.maker = None; self.drafted = false; self.league(false); self.team = self.save.team.filter(|t| *t < 32).unwrap_or(if self.save.college { by("OSU") } else { by("GB") }); self.keep(); self.home(); }
    /// A team's men, best first.
    fn squad(&self) -> Vec<&'static roster::Player> { let mut l: Vec<_> = roster::everyone()[self.pick].iter().collect(); l.sort_by_key(|p| std::cmp::Reverse(p.ovr)); l }
    /// Stands the picked man in the middle, or both uniforms if nobody is picked.
    fn meet(&mut self) {
        self.models = if let Some((_, k)) = self.mate { let l = self.squad(); vec![self.model(self.pick, self.desk.worn, l[k.min(l.len() - 1)].look(), Vec2::ZERO, 0.22, false)] } else { let l = self.me.clone(); vec![self.model(self.pick, self.desk.worn, l.clone(), Vec2::new(0.55, 0.0), 0.0, false), self.model(self.pick, self.desk.worn, l, Vec2::new(-0.55, 0.0), 2.75, false)] };
    }
    /// The list down the left, and what the picked man can do down the right.
    fn names(&mut self, ui: &mut Ui, r: Rect, u: f32) {
        let Some((mut top, mut k)) = self.mate else { return }; let p = ui.painter().clone(); let l = self.squad(); const ROWS: usize = 11; let was = k; let dark = Color32::from_rgb(23, 25, 33);
        let x = r.left() + 46.0 * u; let y0 = r.top() + 132.0 * u; let (w, h) = (350.0 * u, 33.0 * u);
        for (i, m) in l.iter().enumerate().skip(top).take(ROWS) { let q = Rect::from_min_size(pos2(x, y0 + (i - top) as f32 * (h + 2.0 * u)), vec2(w, h)); let (hot, hit) = press(ui, q, ("man", i)); let on_ = i == k; p.rect_filled(q, 0.0, if on_ { rgb(all()[self.pick].main()) } else { mix(fade(dark, 0.88), Color32::from_rgb(62, 66, 82), hot) }); let ink = if on_ { on(rgb(all()[self.pick].main())) } else { Color32::WHITE };
            let v = Rect::from_min_size(q.min, vec2(46.0 * u, h)); p.rect_filled(v, 0.0, dark); text(&p, v.center(), Align2::CENTER_CENTER, m.ovr, black(25.0 * u), crate::screens::heat(m.ovr)); text(&p, q.left_center() + vec2(74.0 * u, 0.0), Align2::CENTER_CENTER, &m.pos, black(19.0 * u), ink); text(&p, q.left_center() + vec2(104.0 * u, 0.0), Align2::LEFT_CENTER, format!("{}. {}", m.first.chars().next().unwrap_or(' '), m.last), semi(20.0 * u), ink); text(&p, q.right_center() - vec2(12.0 * u, 0.0), Align2::RIGHT_CENTER, format!("#{}", m.num), semi(17.0 * u), ink);
            if hit { k = i; } }
        let end = (l.len() - 1) / ROWS * ROWS; for (i, n) in ["UP", "MORE"].into_iter().enumerate() { let q = Rect::from_min_size(pos2(x + i as f32 * 178.0 * u, y0 + ROWS as f32 * (h + 2.0 * u) + 4.0 * u), vec2(172.0 * u, 34.0 * u)); let can = if i == 0 { top > 0 } else { top < end }; let (hot, hit) = press(ui, q, ("page", i)); p.rect_filled(q, 0.0, if can { mix(dark, RED, hot) } else { fade(dark, 0.5) }); text(&p, q.center(), Align2::CENTER_CENTER, n, black(20.0 * u), if can { Color32::WHITE } else { GREY }); if hit && can { top = if i == 0 { top.saturating_sub(ROWS) } else { top + ROWS }; k = top; } }
        let m = l[k.min(l.len() - 1)]; let x = r.right() - 46.0 * u - 340.0 * u; let c = Rect::from_min_size(pos2(x, r.top() + 100.0 * u), vec2(340.0, 84.0) * u); p.rect_filled(c, 0.0, fade(dark, 0.92)); let v = Rect::from_min_size(c.min, vec2(84.0, 84.0) * u); p.rect_filled(v, 0.0, crate::screens::heat(m.ovr)); text(&p, v.center() - vec2(0.0, 9.0 * u), Align2::CENTER_CENTER, m.ovr, black(50.0 * u), NAVY); text(&p, v.center() + vec2(0.0, 28.0 * u), Align2::CENTER_CENTER, "OVR", black(16.0 * u), NAVY);
        let name = format!("{} {}", m.first, m.last).to_uppercase(); let fit = (30.0f32).min(480.0 / name.len().max(1) as f32); text(&p, c.min + vec2(98.0, 28.0) * u, Align2::LEFT_CENTER, name, black(fit * u), Color32::WHITE); text(&p, c.min + vec2(98.0, 60.0) * u, Align2::LEFT_CENTER, format!("{}  #{}   {}'{}\"  {} lb   {}", m.pos, m.num, m.inches / 12, m.inches % 12, m.pounds, roster::year(m)), semi(16.5 * u), GREY);
        for (i, n) in m.best().into_iter().enumerate() { let v = m.rate(n).unwrap_or(0) as u32; let q = Rect::from_min_size(pos2(x, c.bottom() + (6.0 + i as f32 * 34.0) * u), vec2(340.0, 32.0) * u); p.rect_filled(q, 0.0, fade(dark, 0.88)); let long = crate::career::STATS.iter().chain(&roster::RATES).find(|s| s.0 == n).map_or(n, |s| s.1); text(&p, q.left_center() + vec2(12.0 * u, -2.0 * u), Align2::LEFT_CENTER, long, semi(17.0 * u), Color32::WHITE); let b = Rect::from_min_size(q.left_bottom() + vec2(12.0 * u, -6.0 * u), vec2(264.0 * u, 3.0 * u)); p.rect_filled(b, 0.0, Color32::from_rgb(55, 58, 73)); p.rect_filled(Rect::from_min_size(b.min, vec2(b.width() * v as f32 / 99.0, b.height())), 0.0, crate::screens::heat(v)); text(&p, q.right_center() - vec2(12.0 * u, 0.0), Align2::RIGHT_CENTER, v, black(25.0 * u), crate::screens::heat(v)); }
        self.mate = Some((top, k)); if k != was { self.meet(); }
    }
    fn uniforms(&mut self, ui: &mut Ui, r: Rect, dt: f32) {
        let n = self.models.len() as f32; let shots = self.shot.is_some(); self.team = self.pick;
        let (men, balls) = self.stand(dt);
        let wide = r.width() / r.height(); let w = self.models.iter().map(|m| m.at.x.abs()).fold(0.0, f32::max) * 2.0;
        let (eye, at, fov) = match self.title { Some("feet") => (vec3(0.35, -1.45, 0.62), vec3(0.0, -0.02, 0.10), 26.0), Some("chest") => (vec3(0.0, -2.0, 1.45), vec3(0.0, 0.0, 1.38), 30.0), Some("palms") => (vec3(0.0, -5.2, 0.95), vec3(0.0, 0.0, 0.88), 14.0), Some("legs") => (vec3(0.25, -2.0, 0.95), vec3(0.0, 0.0, 0.76), 26.0), Some("face") => (vec3(0.10, -1.25, 1.74), vec3(0.0, -0.05, 1.72), 34.0), Some("ball") => (vec3(-0.05, -1.75, 1.42), vec3(0.0, 0.0, 1.38), 34.0), Some("mouth") => (vec3(0.0, -4.6, 1.66), vec3(0.0, 0.0, 1.66), 12.5), Some("hair") => { let d = (w + 0.75) / wide / 0.4663; (vec3(0.0, -d.max(1.6), 1.74), vec3(0.0, 0.0, 1.62), 26.25) } Some(_) => { let d = ((w + 1.15) / wide / 0.4663).max(4.6); (vec3(0.0, -d, 0.98), vec3(0.0, 0.0, 0.985), 26.25) } _ => { let far = if shots && self.mate.is_none() { ((n * 1.02 + 0.3) / wide / 0.61).max(3.3) } else { 4.0 }; (vec3(0.0, -far, 1.12), vec3(0.0, 0.0, 1.0), 34.0) } };
        self.scene(ui, r, self.stage(eye, at, fov, men, balls));
        if let (true, Some(k)) = (shots, self.title) { let p = ui.painter().clone(); let u = r.height() / 720.0; let tm = &all()[self.pick]; let main = rgb(tm.main());
            if k != "face" && k != "ball" { blend(&p, Rect::from_min_max(pos2(self.glass(r).left(), r.bottom() - 120.0 * u), self.glass(r).max), Color32::TRANSPARENT, fade(NAVY, 0.9), true);
                let vp = glam::Mat4::perspective_rh_gl(fov.to_radians(), wide, 0.25, 500.0) * glam::Mat4::look_at_rh(eye, at, Vec3::Z);
                for m in &self.models { let q = vp.project_point3(vec3(m.at.x, m.at.y, 0.0)); let x = r.center().x + q.x * r.width() * 0.5; text(&p, pos2(x, r.bottom() - 26.0 * u), Align2::CENTER_CENTER, m.look.last.to_uppercase(), black(if k == "hair" { 24.0 } else { 32.0 } * u), Color32::WHITE); } }
            if k == "drip" { let g = self.logo(ui.ctx(), self.pick); let c = Rect::from_min_size(r.min + vec2(24.0, 20.0) * u, vec2(400.0, 62.0) * u); slab(&p, c, main); text(&p, c.left_center() + vec2(92.0 * u, 0.0), Align2::LEFT_CENTER, tm.name.to_uppercase(), black(46.0 * u), on(main)); if let Some(g) = g { p.image(g.id(), Rect::from_center_size(c.left_center() + vec2(50.0 * u, 0.0), vec2(74.0, 74.0) * u), Rect::from_min_max(Pos2::ZERO, pos2(1.0, 1.0)), Color32::WHITE); } } }
        if shots && self.mate.is_none() { return; }
        let u = (r.height() / 720.0).min(r.width() / 1100.0); let p = ui.painter().clone(); let ctx = ui.ctx().clone();
        blend(&p, Rect::from_min_max(pos2(self.glass(r).left(), r.bottom() - 190.0 * u), self.glass(r).max), Color32::TRANSPARENT, fade(NAVY, 0.95), true);
        let c = r.width() / 17.0;
        for i in 0..all().len() { let q = Rect::from_center_size(pos2(r.left() + c * (0.5 + (i % 16) as f32) + c * 0.5, r.bottom() - 112.0 * u + (i / 16) as f32 * 64.0 * u), vec2(c * 0.94, 58.0 * u)); let (hot, hit) = press(ui, q, ("team", i)); if i == self.pick || hot > 0.0 { slab(&p, q, fade(rgb(all()[i].main()), if i == self.pick { 0.85 } else { hot * 0.4 })); } if let Some(l) = self.logo(&ctx, i) { let s = (c * 0.8).min(50.0 * u); p.image(l.id(), Rect::from_center_size(q.center(), vec2(s, s)), Rect::from_min_max(Pos2::ZERO, pos2(1.0, 1.0)), Color32::WHITE); } if hit { self.pick = i; if self.mate.is_some() { self.mate = Some((0, 0)); } self.meet(); } }
        let kw = 146.0 * u; for (k, n) in crate::teams::KITS.iter().enumerate() { let q = Rect::from_center_size(pos2(r.center().x + if self.mate.is_some() { 84.0 * u } else { 0.0 } + (k as f32 - 2.5) * (kw + 6.0 * u), r.bottom() - 166.0 * u), vec2(kw, 36.0 * u)); let (hot, hit) = press(ui, q, ("outfit", k)); slab(&p, q, if self.desk.worn == k { RED } else { mix(fade(NAVY, 0.8), RED, hot * 0.6) }); text(&p, q.center(), Align2::CENTER_CENTER, n.to_uppercase(), black(21.0 * u), Color32::WHITE); if hit { self.desk.worn = k; self.meet(); } }
        text(&p, r.left_top() + vec2(46.0, 34.0) * u, Align2::LEFT_TOP, all()[self.pick].full().to_uppercase(), black(56.0 * u), Color32::WHITE); text(&p, r.left_top() + vec2(48.0, 92.0) * u, Align2::LEFT_TOP, &all()[self.pick].place, semi(22.0 * u), GREY);
        self.names(ui, r, u); let q = Rect::from_min_size(r.right_top() + vec2(-386.0, 40.0) * u, vec2(196.0, 44.0) * u); let (hot, hit) = press(ui, q, "kits"); slab(&p, q, mix(fade(NAVY, 0.7), RED, hot)); text(&p, q.center(), Align2::CENTER_CENTER, if self.mate.is_some() { "UNIFORMS" } else { "PLAYERS" }, black(28.0 * u), Color32::WHITE); if hit { self.mate = if self.mate.is_some() { None } else { Some((0, 0)) }; self.meet(); }
        if crate::ui::chip(ui, &p, Rect::from_min_size(r.right_top() + vec2(-596.0, 40.0) * u, vec2(196.0, 44.0) * u), "to tour", I_ARENA, "STADIUM", fade(NAVY, 0.7), u) { self.team = self.pick; self.flight = (0.0, false, false); self.screen = Screen::Tour; }
        let q = Rect::from_min_size(r.right_top() + vec2(-176.0, 40.0) * u, vec2(130.0, 44.0) * u); let (hot, hit) = press(ui, q, "back"); slab(&p, q, mix(fade(NAVY, 0.7), RED, hot)); text(&p, q.center(), Align2::CENTER_CENTER, "BACK", black(28.0 * u), Color32::WHITE); if hit { self.team = self.pick; self.save.team = Some(self.team); self.keep(); self.home(); }
    }
}
/// Where the ball sits: against the palm in a picture, or tucked away under the arm.
pub fn tucked(rig: &Rig, a: &Anim, heft: f32, show: bool) -> (Vec3, glam::Quat) {
    let c = a.pose.rot[rig.id.spine[2]]; let (h, q) = a.hand(rig, 1);
    if show { let (f, n) = rig.palm(1); return (h + q * (f * 0.075 + n * 0.104), c * glam::Quat::from_rotation_arc(Vec3::Z, vec3(0.95, -0.05, 0.26).normalize()) * glam::Quat::from_rotation_z(2.2)); }
    let el = a.pose.at[rig.id.low[1]]; let d = (h - el).normalize_or(Vec3::Y);
    (el.lerp(h, 0.80) + c * vec3(0.055 - 0.02 * heft, -0.055, 0.035), glam::Quat::from_rotation_arc(Vec3::Z, d))
}
