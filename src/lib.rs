//! Fourth & Goal.
pub mod app;
pub mod body;
pub mod book;
pub mod bug;
pub mod career;
pub mod clip;
pub mod game;
pub mod gfx;
pub mod grip;
pub mod live;
pub mod look;
pub mod mobile;
pub mod phys;
pub mod picks;
pub mod play;
pub mod replay;
pub mod review;
pub mod rules;
pub mod roster;
pub mod screens;
pub mod sound;
pub mod stadium;
pub mod teams;
pub mod ui;

#[cfg(not(any(target_os = "android", target_os = "ios")))]
struct Desk(app::App);
#[cfg(not(any(target_os = "android", target_os = "ios")))]
impl eframe::App for Desk { fn update(&mut self, ctx: &egui::Context, _: &mut eframe::Frame) { self.0.frame(ctx); } }
#[cfg(not(any(target_os = "android", target_os = "ios")))]
pub fn desktop() -> eframe::Result {
    let ic = image::load_from_memory(include_bytes!("../assets/icon.png")).unwrap().to_rgba8();
    let size = std::env::var("FG_SIZE").ok().and_then(|s| { let (a, b) = s.split_once('x')?; Some([a.parse().ok()?, b.parse().ok()?]) }).unwrap_or([1280.0, 720.0]);
    let vp = egui::ViewportBuilder::default().with_title("Fourth & Goal").with_inner_size(size).with_icon(egui::IconData { width: ic.width(), height: ic.height(), rgba: ic.into_raw() });
    eframe::run_native("Fourth & Goal", eframe::NativeOptions { viewport: vp, renderer: eframe::Renderer::Glow, ..Default::default() }, Box::new(|cc| Ok(Box::new(Desk(app::App::new(&cc.egui_ctx))))))
}
