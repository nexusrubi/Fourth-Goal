//! Playing with others: an account, a profile with a photo, and the teams people share. The server is in server/.
use crate::{app::*, league::{self, *}, office::*, screens::*, teams::{self, all}, ui::*};
use base64::Engine;
use egui::{pos2, vec2, Align2, Color32, Id, Painter, Pos2, Rect, Stroke, TextureHandle, Ui};
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use std::{collections::HashMap, sync::mpsc::{channel, Receiver, Sender}};
const W: Color32 = Color32::WHITE;
const HOME: &str = "https://fourth-goal.x382.workers.dev";
fn at() -> String { #[cfg(not(target_arch = "wasm32"))] if let Ok(s) = std::env::var("FG_SERVER") { return s; } HOME.into() }

/// Who he is logged in as. The password itself is never kept.
#[derive(Clone, Default, Serialize, Deserialize)] #[serde(default)] pub struct Acct { pub user: String, pub token: String }
/// What others see of someone.
#[derive(Clone, Default, Deserialize)] #[serde(default)] pub struct Face { pub user: String, pub bio: String, pub color: String, pub photo: String, pub fav: String, pub level: u32, pub wins: u32, pub games: u32 }
/// A shared team in the list.
#[derive(Clone, Default, Deserialize)] #[serde(default)] pub struct Card { pub id: u64, pub city: String, pub name: String, pub ab: String, pub main: String, pub second: String, pub rate: u32, pub college: u8, pub taken: u32, pub by: String }
#[derive(Clone, Copy, PartialEq, Default, Debug)] pub enum View { #[default] Join, Me, Teams, Them }
#[derive(Clone, Copy, PartialEq, Debug)] enum What { Enter, Me, Saved, List(u32), Them, Take, Share, Down, Told, Out, Gone }
struct Post { tx: Sender<(What, u16, Value)>, rx: Receiver<(What, u16, Value)> }
impl Default for Post { fn default() -> Self { let (tx, rx) = channel(); Post { tx, rx } } }
#[derive(Default)] pub struct Net { post: Post, busy: u32, pub view: View, from: Option<View>, me: Option<Face>, /** Whether his own profile was asked for since the game began. */ asked: bool,
    /** Signing up, logging in, or lost password. */ pub door: usize, name: String, pass: String, code: String, /** The recovery code, to write down. */ pub shown: Option<String>,
    bio: String, album: bool, bye: bool, pub list: Vec<Card>, more: bool, page: u32, top: bool, find: String, /** Counts searches, so a late answer to an old one is dropped. */ round: u32, roll: f32, pub open: Option<Card>, them: Option<(Face, Vec<Card>)>, told: bool, faces: HashMap<String, (usize, TextureHandle)> }

fn ink(s: &str) -> Color32 { u32::from_str_radix(s, 16).map_or(Color32::GRAY, |v| Color32::from_rgb((v >> 16) as u8, (v >> 8) as u8, v as u8)) }
fn hex(c: teams::Rgb) -> String { let c = rgb(c); format!("{:02x}{:02x}{:02x}", c.r(), c.g(), c.b()) }
/// A photo made small and square, the right way up, as a JPEG to send.
pub fn portrait(b: &[u8]) -> Option<String> {
    use image::ImageDecoder; let mut d = image::ImageReader::new(std::io::Cursor::new(b)).with_guessed_format().ok()?.into_decoder().ok()?; let o = d.orientation().ok(); let mut i = image::DynamicImage::from_decoder(d).ok()?; if let Some(o) = o { i.apply_orientation(o); }
    let (w, h) = (i.width(), i.height()); let s = w.min(h); if s < 8 { return None; } let i = i.crop_imm((w - s) / 2, (h - s) / 3, s, s).resize_exact(224, 224, image::imageops::FilterType::Triangle);
    // What was see-through turns white.
    let mut o = image::RgbImage::from_pixel(224, 224, image::Rgb([255; 3])); for (x, y, p) in i.to_rgba8().enumerate_pixels() { let a = p[3] as u32; let q = o.get_pixel_mut(x, y); for k in 0..3 { q[k] = ((p[k] as u32 * a + 255 * (255 - a)) / 255) as u8; } }
    for q in [84, 70, 50, 30] { let mut v = vec![]; image::codecs::jpeg::JpegEncoder::new_with_quality(&mut v, q).encode_image(&o).ok()?; let s = base64::engine::general_purpose::STANDARD.encode(v); if s.len() < 56_000 { return Some(s); } } None
}
fn line(ui: &mut Ui, p: &Painter, q: Rect, name: &str, hint: &str, s: &mut String, most: usize, secret: bool, u: f32) -> egui::Response {
    text(p, q.left_top() - vec2(0.0, 5.0 * u), Align2::LEFT_BOTTOM, name, semi(17.0 * u), GREY); p.rect_filled(q, 0.0, Color32::from_rgb(34, 36, 47)); let r = ui.put(q.shrink2(vec2(14.0, 6.0) * u), egui::TextEdit::singleline(s).id(Id::new(("online", name))).password(secret).font(bold(24.0 * u)).char_limit(most).frame(false).vertical_align(egui::Align::Center).text_color(W).hint_text(egui::RichText::new(hint).color(fade(W, 0.35))));
    p.rect_stroke(q, 0.0, Stroke::new(if r.has_focus() { 2.5 } else { 1.0 } * u, if r.has_focus() { GOLD } else { fade(W, 0.16) }), egui::StrokeKind::Inside); r }

impl App {
    pub fn logged(&self) -> bool { self.save.acct.is_some() }
    fn send(&mut self, what: What, how: &str, path: &str, body: Option<Value>) {
        self.net.busy += 1; let mut q = ehttp::Request::get(format!("{}{path}", at())); q.method = how.into(); if let Some(b) = body { q.body = b.to_string().into_bytes(); q.headers.insert("content-type", "application/json"); }
        if let Some(a) = &self.save.acct { q.headers.insert("authorization", format!("Bearer {}", a.token)); }
        let tx = self.net.post.tx.clone(); ehttp::fetch(q, move |r| { let _ = tx.send(match r { Ok(r) => (what, r.status, serde_json::from_slice(&r.bytes).unwrap_or(Value::Null)), Err(_) => (what, 0, Value::Null) }); });
    }
    /// Everything the server answered since the last frame.
    fn answers(&mut self) {
        while let Ok((what, code, v)) = self.net.post.rx.try_recv() {
            self.net.busy = self.net.busy.saturating_sub(1); if let What::List(k) = what { if k != self.net.round { continue; } }
            if !(200..300).contains(&code) {
                let s = v.get("error").and_then(|x| x.as_str()).unwrap_or(if code == 0 { "No connection. Try again in a moment." } else { "The server is busy. Try again." }).to_string();
                // Logged out from somewhere else.
                if code == 401 && matches!(what, What::Me | What::Saved | What::Share) { self.save.acct = None; self.net.me = None; self.keep(); if self.net.view == View::Me { self.net.view = View::Join; self.net.door = 1; } if what == What::Me { continue; } }
                if what == What::Me { self.net.asked = code != 0; continue; } if what == What::Take && code == 404 { self.net.open = None; } self.say(s); continue;
            }
            let face = |v: &Value| serde_json::from_value::<Face>(v.clone()).unwrap_or_default(); let cards = |v: &Value| v.as_array().map_or(vec![], |l| l.iter().filter_map(|x| serde_json::from_value::<Card>(x.clone()).ok()).collect::<Vec<_>>());
            match what {
                What::Enter => { let f = face(&v["me"]); self.save.acct = Some(Acct { user: f.user.clone(), token: v["token"].as_str().unwrap_or("").into() }); self.keep(); self.net.bio = f.bio.clone(); self.net.me = Some(f); self.net.asked = true; self.net.pass.clear(); self.net.code.clear(); self.net.shown = v["code"].as_str().map(str::to_string); let back = self.net.from.take(); self.net.view = if self.net.shown.is_some() { View::Me } else { back.unwrap_or(View::Me) }; self.brag(); }
                What::Me | What::Saved => { let f = face(&v["me"]); if what == What::Me || self.net.view != View::Me { self.net.bio = f.bio.clone(); } self.net.me = Some(f); if what == What::Saved { self.say("Saved."); } }
                What::List(_) => { if self.net.page == 0 { self.net.list.clear(); self.net.roll = 0.0; } self.net.list.extend(cards(&v["teams"])); self.net.more = v["more"].as_bool().unwrap_or(false); }
                What::Them => { self.net.them = Some((face(&v["user"]), cards(&v["teams"]))); }
                What::Take => { self.net.open = None; match unpack(v["code"].as_str().unwrap_or("")) { Some(o) => { let n = o.full(); self.save.owns.push(o); self.keep(); self.league(0); self.say(format!("{n} is in MY TEAMS now.")); } None => self.say("That team is from another version of the game.") } }
                What::Share => self.say("Your team is up for everyone."),
                What::Down => { let id = self.net.open.take().map(|c| c.id); self.net.list.retain(|c| Some(c.id) != id); if let Some(t) = &mut self.net.them { t.1.retain(|c| Some(c.id) != id); } self.say("Taken down."); }
                What::Told => self.say("Reported. Thank you."), What::Out => {} What::Gone => { self.save.acct = None; self.net = Net::default(); self.keep(); self.say("Your account is deleted."); }
            }
        }
    }
    /// Once each time the game starts, if he is logged in.
    pub fn hello(&mut self) { self.answers(); if self.shot.is_none() && self.logged() && !std::mem::replace(&mut self.net.asked, true) { self.send(What::Me, "GET", "/me", None); } }
    /// Tells the server how he is doing.
    pub fn brag(&mut self) { if self.logged() && self.shot.is_none() { let [g, w] = self.save.played; self.send(What::Me, "PATCH", "/me", Some(json!({ "wins": w, "games": g }))); } }
    pub fn open_online(&mut self, v: View) { self.desk.say.1 = 0.0; self.net.view = if v == View::Me && !self.logged() { View::Join } else { v }; self.net.from = None; self.net.open = None; self.net.bye = false; self.net.bio = self.net.me.as_ref().map_or(String::new(), |m| m.bio.clone()); self.screen = Screen::Online; if v == View::Teams { self.search(); } if v == View::Me && self.logged() { self.send(What::Me, "GET", "/me", None); } }
    /// To the login page, and back here afterwards.
    fn ask_in(&mut self) { self.net.from = Some(self.net.view); self.net.view = View::Join; self.net.open = None; }
    pub fn online_back(&mut self) { let n = &mut self.net; if n.shown.is_some() { return; } if n.open.take().is_some() || std::mem::take(&mut n.bye) { return; } n.pass.clear(); match n.view { View::Them => { n.view = View::Teams; if n.list.is_empty() { self.search(); } } View::Join if n.from.is_some() => { n.view = n.from.take().unwrap(); } _ => self.home() } }
    fn search(&mut self) { self.net.page = 0; self.ask_list(); }
    fn ask_list(&mut self) { self.net.round += 1; let q: String = self.net.find.trim().bytes().map(|b| if b.is_ascii_alphanumeric() { (b as char).to_string() } else { format!("%{b:02X}") }).collect(); let s = format!("/teams?sort={}&college={}&page={}&q={q}", if self.net.top { "top" } else { "new" }, teams::college() as u8, self.net.page); self.send(What::List(self.net.round), "GET", &s, None); }
    fn visit(&mut self, who: &str) { self.net.open = None; self.net.told = false; self.net.them = None; self.net.view = View::Them; self.send(What::Them, "GET", &format!("/users/{who}"), None); }
    /// Puts one of his teams up for everyone.
    pub fn share(&mut self, k: usize) {
        if !self.logged() { self.keep(); self.open_online(View::Join); self.say("Log in or sign up to share your team."); return; }
        let Some(o) = self.save.owns.get(k).cloned() else { return }; let t = o.team(); self.say("Sending your team..."); self.send(What::Share, "POST", "/teams", Some(json!({ "code": pack_whole(&o), "city": o.city, "name": o.name, "ab": o.ab, "main": hex(t.main()), "second": hex(t.second()), "rate": strength(&o.men).round(), "college": teams::college() })));
    }
    /// Someone's photo in a circle, or the first letter of their name.
    fn face(&mut self, ui: &Ui, p: &Painter, f: &Face, c: Pos2, s: f32) {
        let m = ink(&f.color); p.circle_filled(c, s * 0.5, m); let pic = if f.photo.is_empty() { None } else { let have = self.net.faces.get(&f.user).is_some_and(|x| x.0 == key(&f.photo)); if !have { if let Some(i) = base64::engine::general_purpose::STANDARD.decode(&f.photo).ok().and_then(|b| image::load_from_memory_with_format(&b, image::ImageFormat::Jpeg).ok()) { if i.width() <= 512 && i.height() <= 512 { let i = i.to_rgba8(); let t = ui.ctx().load_texture("face", egui::ColorImage::from_rgba_unmultiplied([i.width() as usize, i.height() as usize], &i), egui::TextureOptions::LINEAR); self.net.faces.insert(f.user.clone(), (key(&f.photo), t)); } } } self.net.faces.get(&f.user).filter(|x| x.0 == key(&f.photo)).map(|x| x.1.id()) };
        match pic { Some(t) => { let mut g = egui::Mesh::with_texture(t); let r = s * 0.46; g.vertices.push(egui::epaint::Vertex { pos: c, uv: pos2(0.5, 0.5), color: W }); for i in 0..=48 { let a = i as f32 / 48.0 * std::f32::consts::TAU; let d = vec2(a.cos(), a.sin()); g.vertices.push(egui::epaint::Vertex { pos: c + d * r, uv: pos2(0.5, 0.5) + d * 0.5, color: W }); if i > 0 { g.add_triangle(0, i, i + 1); } } p.add(egui::Shape::mesh(g)); }
            None => { text(p, c, Align2::CENTER_CENTER, f.user.chars().next().unwrap_or('?').to_uppercase().to_string(), black(s * 0.58), on(m)); } }
    }
    /// On the menu's top bar: LOG IN and SIGN UP, or him. Gives how far right it goes.
    pub fn badge(&mut self, ui: &mut Ui, p: &Painter, x: f32, mid: f32, u: f32) {
        if let Some(a) = self.save.acct.clone() { let f = self.net.me.clone().unwrap_or(Face { user: a.user, color: "E0162B".into(), ..Default::default() }); let w = p.layout_no_wrap(f.user.clone(), black(23.0 * u), W).size().x; let q = Rect::from_min_size(pos2(x, mid - 26.0 * u), vec2(w + 78.0 * u, 52.0 * u)); let (hot, hit) = press(ui, q, "account"); p.rect_filled(q, 3.0 * u, fade(W, 0.07 + 0.13 * hot)); self.face(ui, p, &f, q.left_center() + vec2(30.0 * u, 0.0), 42.0 * u); text(p, q.left_center() + vec2(60.0 * u, 0.0), Align2::LEFT_CENTER, &f.user, black(23.0 * u), W); if hit { self.open_online(View::Me); } return; }
        let mut x = x; for (i, (s, w)) in [("SIGN UP", 116.0), ("LOG IN", 104.0)].into_iter().enumerate() { let q = Rect::from_min_size(pos2(x, mid - 22.0 * u), vec2(w, 44.0) * u); x = q.right() + 8.0 * u; let (hot, hit) = press(ui, q, ("door", i)); p.rect_filled(q, 3.0 * u, if i == 0 { mix(RED, W, hot * 0.18) } else { fade(W, 0.10 + 0.14 * hot) }); text(p, q.center(), Align2::CENTER_CENTER, s, black(22.0 * u), W); if hit { self.net.door = i; self.open_online(View::Join); } }
    }
    pub fn online(&mut self, ui: &mut Ui, r: Rect, dt: f32) {
        let u = unit(r); let e = edge(r, u); let x = r.left() + e; let far = r.right() - e; let p = self.back_drop(ui, r, dt, 0.86); let view = self.net.view;
        let title = match view { View::Join => ["SIGN UP", "LOG IN", "NEW PASSWORD"][self.net.door.min(2)], View::Me => "MY PROFILE", View::Teams => "COMMUNITY TEAMS", View::Them => "PROFILE" }; text(&p, pos2(x, r.top() + 44.0 * u), Align2::LEFT_CENTER, title, black(48.0 * u), W);
        if self.net.busy > 0 { let a = self.t as f32 * 5.0; let c = pos2(far - 20.0 * u, r.top() + 44.0 * u); for i in 0..8 { let b = a + i as f32 * 0.785; p.circle_filled(c + vec2(b.cos(), b.sin()) * 15.0 * u, 3.0 * u, fade(W, i as f32 / 8.0)); } }
        let (over, bye) = (self.net.open.is_some(), self.net.bye || self.net.shown.is_some());
        match view { View::Join => self.join(ui, &p, r, u), View::Me => self.mine(ui, &p, r, u), View::Teams => self.browse(ui, &p, r, u), View::Them => self.them(ui, &p, r, u) }
        if !bye && self.screen == Screen::Online && button(ui, &p, Rect::from_min_size(pos2(x, r.bottom() - 60.0 * u), vec2(130.0, 46.0) * u), "back", "BACK", Color32::from_rgb(45, 48, 61), u) && !over { self.online_back(); }
        if over { self.detail(ui, &p, r, u); } self.told(&p, r, u, dt);
    }
    fn join(&mut self, ui: &mut Ui, p: &Painter, r: Rect, u: f32) {
        let u0 = u; let e = edge(r, u); let x = r.left() + e; let mut d = self.net.door; tabs(ui, p, x, r.top() + 82.0 * u, u, &[("SIGN UP", I_PLAYER), ("LOG IN", I_SHIELD), ("FORGOT IT", I_WATCH)], &mut d); if d != self.net.door { self.net.door = d; self.net.pass.clear(); }
        let w = 470.0 * u; let mut y = r.top() + 164.0 * u; let mut next = |h: f32| { let q = Rect::from_min_size(pos2(x, y), vec2(w, h * u0)); y += (h + 36.0) * u0; q };
        let a = line(ui, p, next(54.0), "Name", "What others see", &mut self.net.name, 16, false, u); if d == 2 { line(ui, p, next(54.0), "Recovery code", "ABCD-EFGH-JKMN-PQRS", &mut self.net.code, 24, false, u); }
        let b = line(ui, p, next(54.0), if d == 2 { "New password" } else { "Password" }, if d == 1 { "" } else { "8 letters or more" }, &mut self.net.pass, 72, true, u); let done = ui.input(|i| i.key_pressed(egui::Key::Enter)); if done && a.lost_focus() && self.net.pass.is_empty() { ui.memory_mut(|m| m.request_focus(Id::new(("online", if d == 2 { "Recovery code" } else { "Password" })))); } let enter = done && b.lost_focus();
        let q = next(56.0); let wait = self.net.busy > 0; let go = button(ui, p, q, "enter", if wait { "ONE MOMENT" } else { ["CREATE MY ACCOUNT", "LOG IN", "CHANGE PASSWORD"][d] }, if wait { Color32::from_rgb(90, 40, 48) } else { RED }, u);
        // Why, and what to look out for.
        let n = Rect::from_min_max(pos2(x + w + 46.0 * u, r.top() + 164.0 * u), pos2(r.right() - e, r.top() + 470.0 * u)); p.rect_filled(n, 0.0, fade(Color32::from_rgb(19, 20, 28), 0.85)); let l: &[(usize, &str)] = match d { 0 => &[(I_SHIELD, "Share your teams and use other people's"), (I_PHOTO, "A profile with your own photo and colors"), (I_PLAYER, "Don't use your real name. Everyone can see it."), (I_EYE, "Use a password you don't use anywhere else"), (I_LIST, "No email needed. You get a recovery code to keep.")], 1 => &[(I_SHIELD, "Your teams on this device stay as they are"), (I_WATCH, "Lost your password? Tap FORGOT IT")], _ => &[(I_LIST, "Type the recovery code you got when you signed up"), (I_SHIELD, "You get a new code afterwards. The old one stops working."), (I_EXIT, "Every other device is logged out")] };
        for (i, (k, s)) in l.iter().enumerate() { let y = n.top() + (36.0 + i as f32 * 56.0) * u; icon(p, pos2(n.left() + 38.0 * u, y), 34.0 * u, *k, GOLD); text(p, pos2(n.left() + 70.0 * u, y), Align2::LEFT_CENTER, s, semi(20.0 * u), W); }
        if (go || enter) && !wait { let (name, pass, code) = (self.net.name.trim().to_string(), self.net.pass.clone(), self.net.code.clone()); if name.chars().count() < 3 || pass.chars().count() < if d == 1 { 1 } else { 8 } { self.say(if name.chars().count() < 3 { "Names are 3 letters or more." } else if d == 1 { "Type your password." } else { "Use a password with 8 letters or more." }); return; } self.save.acct = None; self.send(What::Enter, "POST", ["/signup", "/login", "/reset"][d], Some(json!({ "user": name, "pass": pass, "code": code }))); }
    }
    fn mine(&mut self, ui: &mut Ui, p: &Painter, r: Rect, u: f32) {
        let e = edge(r, u); let x = r.left() + e; let far = r.right() - e; let f = self.net.me.clone().unwrap_or(Face { user: self.save.acct.as_ref().map_or(String::new(), |a| a.user.clone()), color: "E0162B".into(), ..Default::default() }); let busy = self.net.bye || self.net.shown.is_some();
        self.banner(ui, p, Rect::from_min_max(pos2(x, r.top() + 86.0 * u), pos2(far, r.top() + 256.0 * u)), &f, u); let half = (far - x - 24.0 * u) * 0.5; let y = r.top() + 280.0 * u;
        // The photo he picked comes back from the phone a little later.
        if self.net.album { if let Some(b) = league::album::take() { self.net.album = false; match portrait(&b) { Some(s) => self.send(What::Saved, "PATCH", "/me", Some(json!({ "photo": s }))), None => self.say("That picture didn't work. Try another.") } } }
        if chip(ui, p, Rect::from_min_size(pos2(x, y), vec2(half - 130.0 * u, 54.0 * u)), "photo", I_PHOTO, if f.photo.is_empty() { "ADD A PHOTO" } else { "CHANGE PHOTO" }, RED, u) && !busy { league::album::ask(); self.net.album = true; } if button(ui, p, Rect::from_min_size(pos2(x + half - 120.0 * u, y), vec2(120.0, 54.0) * u), "no photo", "NONE", Color32::from_rgb(45, 48, 61), u) && !busy && !f.photo.is_empty() { self.send(What::Saved, "PATCH", "/me", Some(json!({ "photo": "" }))); }
        line(ui, p, Rect::from_min_size(pos2(x, y + 94.0 * u), vec2(half - 130.0 * u, 52.0 * u)), "About you", "Say something", &mut self.net.bio, 80, false, u); if button(ui, p, Rect::from_min_size(pos2(x + half - 120.0 * u, y + 94.0 * u), vec2(120.0, 52.0) * u), "bio", "SAVE", if self.net.bio.trim() != f.bio { RED } else { Color32::from_rgb(45, 48, 61) }, u) && !busy { let b = self.net.bio.clone(); self.send(What::Saved, "PATCH", "/me", Some(json!({ "bio": b }))); }
        let x2 = x + half + 24.0 * u; text(p, pos2(x2, y + 6.0 * u), Align2::LEFT_CENTER, "Your color", semi(17.0 * u), GREY); let g = 8.0 * u; let s = (half - g * 11.0) / 12.0; for (i, c) in ["E0162B", "F26522", "F5B800", "3FA34D", "00805E", "1FB6D9", "1450A3", "14245A", "5B2C9A", "D13F8E", "8A8D91", "16171C"].into_iter().enumerate() { let q = Rect::from_min_size(pos2(x2 + i as f32 * (s + g), y + 20.0 * u), vec2(s, 36.0 * u)); let (hot, hit) = press(ui, q, ("color", i)); p.rect_filled(q, 2.0 * u, ink(c)); let me = f.color.eq_ignore_ascii_case(c); p.rect_stroke(q, 2.0 * u, Stroke::new(if me { 3.0 } else { 1.0 } * u, if me { GOLD } else { fade(W, 0.25 + 0.7 * hot) }), egui::StrokeKind::Inside); if hit && !busy { self.send(What::Saved, "PATCH", "/me", Some(json!({ "color": c }))); } }
        let q = Rect::from_min_size(pos2(x2, y + 94.0 * u), vec2(half, 52.0 * u)); let d = row(ui, p, q, "Favorite team", if f.fav.is_empty() { "None" } else { &f.fav }, None, u); if d != 0 && !busy { let n = 32.min(all().len()) as i32; let now = all()[..n as usize].iter().position(|t| t.full() == f.fav).map_or(if d > 0 { self.team as i32 - 1 } else { self.team as i32 + 1 }, |k| k as i32); let s = all()[(now + d).rem_euclid(n) as usize].full(); if let Some(m) = &mut self.net.me { m.fav = s.clone(); } self.send(What::Me, "PATCH", "/me", Some(json!({ "fav": s }))); }
        let by = r.bottom() - 60.0 * u; if chip(ui, p, Rect::from_min_size(pos2(x + 140.0 * u, by), vec2(280.0, 46.0) * u), "my shared", I_SHIELD, "MY SHARED TEAMS", RED, u) && !busy { let n = f.user.clone(); self.visit(&n); return; }
        if button(ui, p, Rect::from_min_size(pos2(far - 390.0 * u, by), vec2(150.0, 46.0) * u), "out", "LOG OUT", Color32::from_rgb(45, 48, 61), u) && !busy { self.send(What::Out, "POST", "/logout", Some(json!({}))); self.save.acct = None; self.net.me = None; self.keep(); self.home(); return; }
        if button(ui, p, Rect::from_min_size(pos2(far - 230.0 * u, by), vec2(230.0, 46.0) * u), "bye", "DELETE ACCOUNT", Color32::from_rgb(45, 48, 61), u) && !busy { self.net.bye = true; self.net.pass.clear(); }
        if let Some(c) = self.net.shown.clone() { let q = self.over(ui, p, r, vec2(760.0, 330.0) * u, "SAVE YOUR RECOVERY CODE", u); text(p, q.left_top() + vec2(34.0, 104.0) * u, Align2::LEFT_CENTER, "It is the only way back in if you forget your password.", semi(22.0 * u), SOFT); let b = Rect::from_min_size(q.left_top() + vec2(34.0, 136.0) * u, vec2(692.0, 80.0) * u); p.rect_filled(b, 0.0, Color32::from_rgb(34, 36, 47)); text(p, b.center(), Align2::CENTER_CENTER, &c, black(44.0 * u), GOLD);
            if button(ui, p, Rect::from_min_size(q.left_bottom() + vec2(34.0, -80.0) * u, vec2(338.0, 54.0) * u), "copy code", "COPY IT", Color32::from_rgb(45, 48, 61), u) { board::copy(c); self.say("Copied. Paste it in your notes."); } if button(ui, p, Rect::from_min_size(q.left_bottom() + vec2(388.0, -80.0) * u, vec2(338.0, 54.0) * u), "kept code", "I SAVED IT", RED, u) { self.net.shown = None; } }
        else if self.net.bye { let q = self.over(ui, p, r, vec2(760.0, 330.0) * u, "DELETE YOUR ACCOUNT?", u); text(p, q.left_top() + vec2(34.0, 100.0) * u, Align2::LEFT_CENTER, "Your profile and every team you shared go for good.", semi(22.0 * u), SOFT); line(ui, p, Rect::from_min_size(q.left_top() + vec2(34.0, 154.0) * u, vec2(692.0, 54.0) * u), "Your password", "", &mut self.net.pass, 72, true, u);
            if button(ui, p, Rect::from_min_size(q.left_bottom() + vec2(34.0, -80.0) * u, vec2(338.0, 54.0) * u), "stay", "KEEP IT", Color32::from_rgb(45, 48, 61), u) { self.net.bye = false; self.net.pass.clear(); } if button(ui, p, Rect::from_min_size(q.left_bottom() + vec2(388.0, -80.0) * u, vec2(338.0, 54.0) * u), "gone", "DELETE", RED, u) && !self.net.pass.is_empty() { let s = std::mem::take(&mut self.net.pass); self.send(What::Gone, "POST", "/me/delete", Some(json!({ "pass": s }))); } }
    }
    /// A box over the page. Nothing behind it can be tapped.
    fn over(&self, ui: &Ui, p: &Painter, r: Rect, s: egui::Vec2, title: &str, u: f32) -> Rect { let all = r.expand(300.0); ui.interact(all, Id::new("behind"), egui::Sense::click_and_drag()); p.rect_filled(all, 0.0, fade(NAVY, 0.80)); let q = Rect::from_center_size(r.center(), s); p.rect_filled(q, 0.0, Color32::from_rgb(19, 20, 28)); p.rect_filled(Rect::from_min_size(q.min, vec2(q.width(), 6.0 * u)), 0.0, RED); text(p, q.min + vec2(34.0, 54.0) * u, Align2::LEFT_CENTER, title, black(42.0 * u), W); q }
    /// Someone's photo, name and numbers on their color.
    fn banner(&mut self, ui: &Ui, p: &Painter, q: Rect, f: &Face, u: f32) {
        let m = ink(&f.color); blend(p, q, m, mix(m, NAVY, 0.80), false); p.circle_filled(q.left_center() + vec2(94.0 * u, 0.0), 71.0 * u, W); self.face(ui, p, f, q.left_center() + vec2(94.0 * u, 0.0), 136.0 * u); let c = on(m); text(p, q.left_center() + vec2(186.0, -34.0) * u, Align2::LEFT_CENTER, &f.user, black(50.0 * u), c); text(p, q.left_center() + vec2(186.0, 8.0) * u, Align2::LEFT_CENTER, if f.bio.is_empty() { "Nothing here yet." } else { &f.bio }, semi((22.0f32).min(1000.0 / f.bio.chars().count().max(1) as f32) * u), c); if !f.fav.is_empty() { text(p, q.left_center() + vec2(186.0, 42.0) * u, Align2::LEFT_CENTER, format!("Fan of the {}", f.fav), semi(18.0 * u), fade(c, 0.8)); }
        for (i, (n, v)) in [("WINS", f.wins), ("GAMES", f.games)].into_iter().enumerate() { let c = q.right_center() - vec2(70.0 + (1 - i) as f32 * 130.0, 0.0) * u; text(p, c - vec2(0.0, 12.0 * u), Align2::CENTER_CENTER, v, black(48.0 * u), W); text(p, c + vec2(0.0, 28.0 * u), Align2::CENTER_CENTER, n, black(18.0 * u), fade(W, 0.7)); }
    }
    /// Teams side by side, four to a row. Gives the one he taps.
    fn shelf(&mut self, ui: &mut Ui, p: &Painter, q: Rect, l: &[Card], more: bool, u: f32) -> Option<usize> {
        let gap = 10.0 * u; let q = Rect::from_min_max(q.min, q.max - vec2(50.0 * u, 0.0)); let w = (q.width() - gap * 3.0) / 4.0; let h = 132.0 * u; let n = l.len() + more as usize; let mut roll = self.net.roll; roller(ui, p, q, "shared", &mut roll, n.div_ceil(4), h + gap, u); self.net.roll = roll; let mut out = None; let ui2 = &mut ui.new_child(egui::UiBuilder::new().max_rect(q)); ui2.set_clip_rect(q); let p = ui2.painter().clone();
        for k in 0..n { let c = Rect::from_min_size(pos2(q.left() + (k % 4) as f32 * (w + gap), q.top() + (k / 4) as f32 * (h + gap) - roll), vec2(w, h)); if c.bottom() < q.top() || c.top() > q.bottom() { continue; } let (hot, hit) = press(ui2, c, ("shared", k)); if hit { out = Some(k); }
            let Some(t) = l.get(k) else { p.rect_filled(c, 0.0, mix(Color32::from_rgb(19, 20, 28), Color32::from_rgb(57, 61, 76), hot)); text(&p, c.center(), Align2::CENTER_CENTER, "MORE", black(30.0 * u), W); continue };
            let (m, s) = (ink(&t.main), ink(&t.second)); blend(&p, c, mix(m, W, 0.05 + hot * 0.12), mix(m, NAVY, 0.65), true); p.rect_filled(Rect::from_min_size(c.min, vec2(7.0 * u, h)), 0.0, s); text(&p, c.right_top() + vec2(-14.0, 26.0) * u, Align2::RIGHT_CENTER, t.rate, black(34.0 * u), W); text(&p, c.left_top() + vec2(22.0, 26.0) * u, Align2::LEFT_CENTER, &t.city, semi(18.0 * u), fade(W, 0.85)); let z = (32.0f32).min(w / u * 1.65 / t.name.chars().count().max(1) as f32); text(&p, c.left_top() + vec2(22.0, 60.0) * u, Align2::LEFT_CENTER, t.name.to_uppercase(), black(z * u), W);
            text(&p, c.left_bottom() + vec2(22.0, -22.0) * u, Align2::LEFT_CENTER, format!("by {}", t.by), semi(17.0 * u), W); text(&p, c.right_bottom() + vec2(-14.0, -22.0) * u, Align2::RIGHT_CENTER, format!("{} got it", t.taken), semi(15.5 * u), fade(W, 0.75)); p.rect_stroke(c, 0.0, Stroke::new(1.0, fade(W, 0.15 + 0.7 * hot)), egui::StrokeKind::Inside); }
        out
    }
    fn browse(&mut self, ui: &mut Ui, p: &Painter, r: Rect, u: f32) {
        let e = edge(r, u); let x = r.left() + e; let far = r.right() - e; let y = r.top() + 88.0 * u; let mut k = self.net.top as usize; if tabs(ui, p, x, y, u, &[("NEWEST", I_WATCH), ("MOST USED", I_TROPHY)], &mut k) { self.net.top = k == 1; self.search(); }
        let q = Rect::from_min_size(pos2(far - 520.0 * u, y - 2.0 * u), vec2(370.0, 44.0) * u); p.rect_filled(q, 0.0, Color32::from_rgb(34, 36, 47)); let i = ui.put(q.shrink2(vec2(12.0, 4.0) * u), egui::TextEdit::singleline(&mut self.net.find).id(Id::new("find team")).font(bold(22.0 * u)).char_limit(30).frame(false).vertical_align(egui::Align::Center).text_color(W).hint_text(egui::RichText::new("Team, city or player").color(fade(W, 0.35))));
        if button(ui, p, Rect::from_min_size(pos2(far - 142.0 * u, y - 2.0 * u), vec2(142.0, 44.0) * u), "find", "SEARCH", RED, u) || i.lost_focus() && ui.input(|i| i.key_pressed(egui::Key::Enter)) { self.search(); }
        let area = Rect::from_min_max(pos2(x, y + 58.0 * u), pos2(far, r.bottom() - 76.0 * u)); let l = std::mem::take(&mut self.net.list); if l.is_empty() { text(p, area.center(), Align2::CENTER_CENTER, if self.net.busy > 0 { "Loading..." } else if self.net.find.trim().is_empty() { "No teams yet. Be the first to share one." } else { "Nothing found." }, semi(26.0 * u), SOFT); }
        let more = self.net.more; let hit = self.shelf(ui, p, area, &l, more, u); self.net.list = l; if self.net.open.is_none() { if let Some(k) = hit { match self.net.list.get(k) { Some(c) => self.net.open = Some(c.clone()), None if self.net.busy == 0 => { self.net.page += 1; self.ask_list(); } _ => {} } } }
        if chip(ui, p, Rect::from_min_size(pos2(x + 140.0 * u, r.bottom() - 60.0 * u), vec2(300.0, 46.0) * u), "share mine", I_SHIELD, "SHARE MY TEAM", RED, u) && self.net.open.is_none() { self.open_builder(); self.say("Open a team, tap TEAM, then SHARE ONLINE."); }
        if !self.logged() { if chip(ui, p, Rect::from_min_size(pos2(x + 450.0 * u, r.bottom() - 60.0 * u), vec2(220.0, 46.0) * u), "come in", I_PLAYER, "LOG IN", Color32::from_rgb(45, 48, 61), u) && self.net.open.is_none() { self.net.door = 1; self.ask_in(); } }
    }
    fn them(&mut self, ui: &mut Ui, p: &Painter, r: Rect, u: f32) {
        let e = edge(r, u); let x = r.left() + e; let far = r.right() - e; let Some((f, l)) = self.net.them.clone() else { text(p, r.center(), Align2::CENTER_CENTER, if self.net.busy > 0 { "Loading..." } else { "Nobody by that name." }, semi(26.0 * u), SOFT); return };
        self.banner(ui, p, Rect::from_min_max(pos2(x, r.top() + 86.0 * u), pos2(far, r.top() + 256.0 * u)), &f, u); let area = Rect::from_min_max(pos2(x, r.top() + 272.0 * u), pos2(far, r.bottom() - 76.0 * u)); if l.is_empty() { text(p, area.center(), Align2::CENTER_CENTER, "No shared teams yet.", semi(26.0 * u), SOFT); }
        if let Some(k) = self.shelf(ui, p, area, &l, false, u) { if self.net.open.is_none() { self.net.open = Some(l[k].clone()); } }
        let mine = self.save.acct.as_ref().is_some_and(|a| a.user == f.user); if !mine && chip(ui, p, Rect::from_min_size(pos2(far - 270.0 * u, r.bottom() - 60.0 * u), vec2(270.0, 46.0) * u), "tell on", I_FLAG, if self.net.told { "REPORTED" } else { "REPORT PROFILE" }, Color32::from_rgb(45, 48, 61), u) && self.net.open.is_none() && !self.net.told { if self.logged() { self.net.told = true; self.send(What::Told, "POST", &format!("/users/{}/report", f.user), Some(json!({}))); } else { self.net.door = 1; self.ask_in(); } }
    }
    /// One team, opened.
    fn detail(&mut self, ui: &mut Ui, p: &Painter, r: Rect, u: f32) {
        let Some(c) = self.net.open.clone() else { return }; let q = self.over(ui, p, r, vec2(760.0, 390.0) * u, &format!("{} {}", c.city, c.name).to_uppercase().chars().take(30).collect::<String>(), u); let m = ink(&c.main); let b = Rect::from_min_size(q.min + vec2(34.0, 92.0) * u, vec2(692.0, 96.0) * u); blend(p, b, m, mix(m, NAVY, 0.6), false); p.rect_filled(Rect::from_min_size(b.min, vec2(8.0 * u, b.height())), 0.0, ink(&c.second));
        text(p, b.left_center() + vec2(30.0 * u, 0.0), Align2::LEFT_CENTER, &c.ab, black(56.0 * u), W); for (i, (n, v)) in [("RATING", c.rate), ("GOT IT", c.taken)].into_iter().enumerate() { let k = b.right_center() - vec2(66.0 + (1 - i) as f32 * 120.0, 0.0) * u; text(p, k - vec2(0.0, 10.0 * u), Align2::CENTER_CENTER, v, black(42.0 * u), W); text(p, k + vec2(0.0, 24.0 * u), Align2::CENTER_CENTER, n, black(16.0 * u), fade(W, 0.75)); }
        let dim = Color32::from_rgb(45, 48, 61); let mine = self.save.acct.as_ref().is_some_and(|a| a.user == c.by); let y = q.top() + 206.0 * u; let half = 338.0 * u; let at = |i: usize, j: usize| Rect::from_min_size(pos2(q.left() + 34.0 * u + i as f32 * 354.0 * u, y + j as f32 * 64.0 * u + if j == 1 { 34.0 * u } else { 0.0 }), vec2(half, 54.0 * u)); let wait = self.net.busy > 0;
        if chip(ui, p, at(0, 0), "get team", I_SHIELD, if wait { "ONE MOMENT" } else { "ADD TO MY TEAMS" }, RED, u) && !wait { self.send(What::Take, "GET", &format!("/teams/{}", c.id), None); } if chip(ui, p, at(1, 0), "its maker", I_PLAYER, &format!("BY {}", c.by.to_uppercase()), dim, u) { let n = c.by.clone(); self.visit(&n); return; }
        if mine { if chip(ui, p, at(0, 1), "team down", I_TRASH, "TAKE IT DOWN", dim, u) && !wait { self.send(What::Down, "DELETE", &format!("/teams/{}", c.id), None); } } else if chip(ui, p, at(0, 1), "team report", I_FLAG, "REPORT", dim, u) && !wait { if self.logged() { self.send(What::Told, "POST", &format!("/teams/{}/report", c.id), Some(json!({}))); self.net.open = None; } else { self.net.door = 1; self.ask_in(); return; } }
        if button(ui, p, at(1, 1), "close team", "CLOSE", dim, u) { self.net.open = None; }
    }
    /// Pages filled in for a picture, without the server.
    pub fn show_online(&mut self, what: &str) {
        let f = |n: &str, c: &str| Face { user: n.into(), bio: "Buckeyes all day. Send me your best team.".into(), color: c.into(), fav: "Ohio State Buckeyes".into(), wins: 42, games: 57, ..Default::default() }; let l: Vec<Card> = all().iter().take(14).enumerate().map(|(i, t)| Card { id: i as u64, city: t.city.clone(), name: t.name.clone(), ab: t.ab.clone(), main: hex(t.main()), second: hex(t.second()), rate: 70 + i as u32, taken: 120 - i as u32 * 7, by: ["GridironKing", "Coach_T", "blitz99"][i % 3].into(), ..Default::default() }).collect();
        if what != "join" && what != "login" && what != "lost" { self.save.acct = Some(Acct { user: "GridironKing".into(), token: "x".into() }); } self.net.asked = true; self.net.me = Some(f("GridironKing", "1450A3")); if let Ok(b) = std::env::var("FG_FACE").and_then(|p| std::fs::read(p).map_err(|_| std::env::VarError::NotPresent)) { self.net.me.as_mut().unwrap().photo = portrait(&b).unwrap(); }
        self.screen = Screen::Online; self.net.view = match what { "me" | "code" | "bye" | "type" => View::Me, "teams" | "team" => View::Teams, "them" => View::Them, "menu" => { self.home(); return } _ => View::Join }; self.net.door = match what { "login" => 1, "lost" => 2, _ => 0 }; self.net.bio = self.net.me.as_ref().unwrap().bio.clone(); if what == "code" { self.net.shown = Some("K7QM-2XHB-9TRW-PD4C".into()); } self.net.bye = what == "bye"; self.net.shown = self.net.shown.take().filter(|_| what == "code"); self.net.open = None; if what == "team" { self.net.open = Some(l[3].clone()); } self.net.them = Some((f("Coach_T", "D13F8E"), l[..5].to_vec())); self.net.list = l; self.net.more = true;
    }
}
fn key(s: &str) -> usize { use std::hash::{Hash, Hasher}; let mut h = std::collections::hash_map::DefaultHasher::new(); s.hash(&mut h); h.finish() as usize }
#[cfg(test)] mod t { use super::*;
    #[test] fn photos_become_small() { let i = image::RgbaImage::from_fn(900, 500, |x, y| image::Rgba([(x % 256) as u8, (y % 256) as u8, (x * y % 251) as u8, if x < 100 { 0 } else { 255 }])); let mut v = std::io::Cursor::new(vec![]); i.write_to(&mut v, image::ImageFormat::Png).unwrap(); let s = portrait(&v.into_inner()).unwrap(); assert!(s.starts_with("/9j/") && s.len() < 60_000, "{}", s.len()); assert!(portrait(b"no picture").is_none()); }
    /// Needs `npx wrangler dev` in server/, and something with a made-up certificate on port 9443.
    #[test] #[ignore] fn talks_to_the_server() { let mut q = ehttp::Request::get("http://localhost:8787/me"); q.method = "PATCH".into(); q.body = b"{}".to_vec(); q.headers.insert("authorization", "Bearer no"); let r = ehttp::fetch_blocking(&q).unwrap(); assert_eq!(r.status, 401); let v: Value = serde_json::from_slice(&r.bytes).unwrap(); assert!(v["error"].is_string()); println!("{:?}", ehttp::fetch_blocking(&ehttp::Request::get("https://localhost:9443/")).err()); }
}
