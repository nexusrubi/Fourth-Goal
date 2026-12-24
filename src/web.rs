//! The game in a browser: the page around it plays the sound, keeps the save and passes on gamepads.
use wasm_bindgen::prelude::*;
use crate::sound::SONGS;
#[wasm_bindgen(js_namespace = window)]
extern "C" {
    fn fgSong(at: usize, name: &[u8], vol: f32) -> i32;
    fn fgClip(on: bool) -> bool;
    fn fgAlbum();
}
fn store() -> Option<web_sys::Storage> { web_sys::window()?.local_storage().ok()? }
pub fn kept() -> Option<String> { store()?.get_item("fourth-goal").ok()? }
pub fn keep(s: &str) { if let Some(k) = store() { let _ = k.set_item("fourth-goal", s); } }
pub fn clip_on() -> bool { fgClip(true) }
pub fn clip_off() { fgClip(false); }
/// The browser unpacks songs itself. Gives the next one's number as it starts.
pub fn song(vol: f32) -> Option<usize> {
    thread_local! { static AT: std::cell::Cell<usize> = const { std::cell::Cell::new(usize::MAX) }; }
    let now = AT.with(|a| a.get()); let r = fgSong(now, &[], vol); if r != 1 { return None; }
    let k = if now == usize::MAX { (js_sys::Date::now() / 1000.0) as usize % SONGS.len() } else { (now + 1) % SONGS.len() }; AT.with(|a| a.set(k)); fgSong(k, SONGS[k].2, vol); Some(k)
}
pub fn album() { fgAlbum(); }
/// A picture he chose.
#[wasm_bindgen] pub fn fg_image(b: Vec<u8>) { crate::league::album::give(b); }
/// Sound for the page to play, left and right in turn.
#[wasm_bindgen] pub fn fg_sound(n: usize) -> Vec<f32> { crate::sound::pull(n) }
/// What a gamepad is doing now. An empty name means it was pulled out.
#[wasm_bindgen] pub fn fg_pad(name: &str, sticks: &[f32], buttons: &[f32]) { crate::pad::from_web(name, sticks, buttons); }
struct Page(crate::app::App);
impl eframe::App for Page { fn update(&mut self, ctx: &egui::Context, _: &mut eframe::Frame) { self.0.frame(ctx); ctx.request_repaint(); } }
#[wasm_bindgen] pub async fn fg_start(id: String) -> Result<(), JsValue> {
    let c = web_sys::window().unwrap().document().unwrap().get_element_by_id(&id).unwrap().dyn_into::<web_sys::HtmlCanvasElement>()?;
    eframe::WebRunner::new().start(c, eframe::WebOptions { webgl_context_option: eframe::WebGlContextOption::WebGl2, ..Default::default() }, Box::new(|cc| Ok(Box::new(Page(crate::app::App::new(&cc.egui_ctx)))))).await
}
