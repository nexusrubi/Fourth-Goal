//! Fourth & Goal.
pub mod app;
pub mod body;
pub mod book;
pub mod bug;
pub mod career;
pub mod clip;
pub mod shelf;
pub mod party; pub mod strike; pub mod routes; mod hot; mod camp;
mod hurt;
mod stats;
#[cfg(test)] mod feel; pub mod arena;
pub mod game;
pub mod gfx;
pub mod grip;
pub mod hud;
pub mod league;
pub mod live;
pub mod kicks;
pub mod look;
#[cfg(not(target_arch = "wasm32"))]
pub mod mobile;
#[cfg(target_arch = "wasm32")]
pub mod mobile { pub fn step_done(_: &egui_glow::glow::Context, _: &str) {} pub fn telling() -> bool { false } }
pub mod office; pub mod online; pub mod versus; pub mod shop;
pub mod pad;
pub mod phys;
pub mod picks;
pub mod places;
pub mod helm;
pub mod pads;
pub mod hair;
pub mod tour;
pub mod play;
pub mod plays;
pub mod replay;
pub mod emote;
pub mod flags;
pub mod review;
pub mod rules;
pub mod roster;
pub mod screen;
pub mod throws;
pub mod screens;
pub mod sound;
pub mod subs;
pub mod scout;
pub mod joints;
#[cfg(test)] mod peek;
pub mod stadium;
pub mod teams;
pub mod ui;
#[cfg(target_arch = "wasm32")]
pub mod web;

#[cfg(not(any(target_os = "android", target_os = "ios", target_arch = "wasm32")))]
struct Desk(app::App, /** Whether pictures wait for the screen now, and when it was last asked how fast it is. */ Option<bool>, f64);
#[cfg(not(any(target_os = "android", target_os = "ios", target_arch = "wasm32")))]
impl eframe::App for Desk { fn update(&mut self, ctx: &egui::Context, _: &mut eframe::Frame) {
    let t = ctx.input(|i| i.time); if self.2 == 0.0 || t - self.2 > 3.0 { self.2 = t.max(0.001); screen::ask(); }
    let on = self.0.fps() != screen::FREE; if self.1 != Some(on) { self.1 = Some(on); ctx.layer_painter(egui::LayerId::background()).add(egui::PaintCallback { rect: ctx.screen_rect(), callback: std::sync::Arc::new(egui_glow::CallbackFn::new(move |_, _| screen::wait(on))) }); }
    self.0.frame(ctx);
} }
#[cfg(not(any(target_os = "android", target_os = "ios", target_arch = "wasm32")))]
pub fn desktop() -> eframe::Result {
    let ic = image::load_from_memory(include_bytes!("../assets/icon.png")).unwrap().to_rgba8();
    let size = std::env::var("FG_SIZE").ok().and_then(|s| { let (a, b) = s.split_once('x')?; Some([a.parse().ok()?, b.parse().ok()?]) }).unwrap_or([1280.0, 720.0]);
    let vp = egui::ViewportBuilder::default().with_title("Fourth & Goal").with_inner_size(size).with_icon(egui::IconData { width: ic.width(), height: ic.height(), rgba: ic.into_raw() });
    pad::watch(); eframe::run_native("Fourth & Goal", eframe::NativeOptions { viewport: vp, renderer: eframe::Renderer::Glow, ..Default::default() }, Box::new(|cc| Ok(Box::new(Desk(app::App::new(&cc.egui_ctx), None, 0.0)))))
}
