//! The game in a browser: the page around it plays the sound, keeps the save and passes on gamepads.
use wasm_bindgen::prelude::*;
use crate::sound::{ROLL, SONGS};
#[wasm_bindgen(js_namespace = window)]
extern "C" {
    fn fgSong(at: usize, name: &[u8], vol: f32) -> i32;
    /// Where the song is, in seconds, or less than nothing.
    pub fn fgAt() -> f32;
    fn fgClip(on: bool) -> bool;
    fn fgDrop();
    fn fgAlbum();
    /// Keeps a clip in the browser, or throws it away when there is nothing in it.
    pub fn fgShelf(name: &str, b: &[u8]);
    pub fn fgCopy(s: &str);
    pub fn fgPaste();
}
fn store() -> Option<web_sys::Storage> { web_sys::window()?.local_storage().ok()? }
pub fn kept() -> Option<String> { store()?.get_item("fourth-goal").ok()? }
pub fn keep(s: &str) { if let Some(k) = store() { let _ = k.set_item("fourth-goal", s); } }
pub fn clip_on() -> bool { fgClip(true) }
pub fn clip_off() { fgClip(false); }
pub fn clip_drop() { fgDrop(); }
/// The browser unpacks songs itself. Gives the next one's number as it starts.
thread_local! { static AT: std::cell::Cell<usize> = const { std::cell::Cell::new(usize::MAX) }; static NEXT: std::cell::Cell<Option<usize>> = const { std::cell::Cell::new(None) }; }
/// Plays this one as soon as it can.
pub fn next(k: usize, from: f32) { let _ = js_sys::Reflect::set(&js_sys::global(), &"fgFrom".into(), &from.into()); NEXT.with(|n| n.set(Some(k))); }
pub fn song(vol: f32) -> Option<usize> {
    let now = AT.with(|a| a.get()); let r = fgSong(now, &[], vol); let want = NEXT.with(|n| n.get()); if r != 1 && (want.is_none() || vol <= 0.0 || now == usize::MAX) { return None; } NEXT.with(|n| n.set(None));
    let k = if let Some(k) = want { k } else if now == usize::MAX { (js_sys::Date::now() / 1000.0) as usize % ROLL } else { (now + 1) % ROLL }; AT.with(|a| a.set(k)); fgSong(k, SONGS[k].2, vol); Some(k)
}
pub fn album() { fgAlbum(); }
/// How fast the screen is, measured by the page while it loads.
#[wasm_bindgen] pub fn fg_hertz(n: u32) { crate::screen::set(n); }
/// A picture he chose.
/// A clip he kept earlier.
#[wasm_bindgen] pub fn fg_clip(n: String, b: Vec<u8>) { crate::shelf::disk::give(n, b); }
#[wasm_bindgen] pub fn fg_image(b: Vec<u8>) { crate::league::album::give(b); }
/// What was on the clipboard.
#[wasm_bindgen] pub fn fg_paste(s: String) { crate::league::board::give(s); }
/// Sound for the page to play, left and right in turn.
#[wasm_bindgen] pub fn fg_sound(n: usize) -> Vec<f32> { crate::sound::pull(n) }
/// What a gamepad is doing now. An empty name means it was pulled out.
#[wasm_bindgen] pub fn fg_pad(name: &str, sticks: &[f32], buttons: &[f32]) { crate::pad::from_web(name, sticks, buttons); }
struct Page(crate::app::App);
impl eframe::App for Page { fn update(&mut self, ctx: &egui::Context, _: &mut eframe::Frame) { self.0.frame(ctx); } }
#[wasm_bindgen] pub async fn fg_start(id: String) -> Result<(), JsValue> {
    let c = web_sys::window().unwrap().document().unwrap().get_element_by_id(&id).unwrap().dyn_into::<web_sys::HtmlCanvasElement>()?;
    eframe::WebRunner::new().start(c, eframe::WebOptions { webgl_context_option: eframe::WebGlContextOption::WebGl2, ..Default::default() }, Box::new(|cc| Ok(Box::new(Page(crate::app::App::new(&cc.egui_ctx)))))).await
}
