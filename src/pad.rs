//! Gamepads: one shape for all of them, whichever way the machine hands them over.
use std::sync::Mutex;
use glam::Vec2;
#[derive(Clone, Copy, PartialEq, Debug, Default)]
pub enum Kind { #[default] Xbox, Play }
/// Buttons by place, so both makes read the same: the lower one of the four is `A` or cross.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Hash)]
#[repr(u8)]
pub enum B { South, East, West, North, LB, RB, LT, RT, Back, Start, LS, RS, Up, Down, Left, Right }
pub const ALL: [B; 16] = [B::South, B::East, B::West, B::North, B::LB, B::RB, B::LT, B::RT, B::Back, B::Start, B::LS, B::RS, B::Up, B::Down, B::Left, B::Right];
/// What it is doing now.
#[derive(Clone, Copy, Default, Debug)]
pub struct Raw { pub on: bool, pub kind: Kind, pub left: Vec2, pub right: Vec2, pub held: u16, pub lt: f32, pub rt: f32 }
static NOW: Mutex<Raw> = Mutex::new(Raw { on: false, kind: Kind::Xbox, left: Vec2::ZERO, right: Vec2::ZERO, held: 0, lt: 0.0, rt: 0.0 });
/// A pad seen by the game: what is held, what was just pressed, and how long since it was last touched.
#[derive(Clone, Copy, Default, Debug)]
pub struct Pad { pub now: Raw, pub was: u16, pub idle: f32, /** The menu way pushed this frame, repeating while held. */ pub step: Vec2, wait: f32 }
fn dead(v: Vec2) -> Vec2 { let l = v.length(); if l < 0.16 { Vec2::ZERO } else { v / l * ((l - 0.16) / 0.80).min(1.0) } }
impl Raw { pub fn has(&self, b: B) -> bool { self.held >> b as u8 & 1 == 1 } }
impl Pad {
    pub fn on(&self) -> bool { self.now.on }
    pub fn held(&self, b: B) -> bool { self.now.has(b) }
    pub fn hit(&self, b: B) -> bool { self.held(b) && self.was >> b as u8 & 1 == 0 }
    /// In use: touched in the last few seconds.
    pub fn live(&self) -> bool { self.now.on && self.idle < 12.0 }
    pub fn tick(&mut self, dt: f32) { let r = *NOW.lock().unwrap(); self.feed(r, dt); }
    pub fn feed(&mut self, r: Raw, dt: f32) {
        self.was = self.now.held; let fresh = !self.now.on && r.on; self.now = Raw { left: dead(r.left), right: dead(r.right), ..r }; let busy = r.held != 0 || self.now.left != Vec2::ZERO || self.now.right != Vec2::ZERO; self.idle = if busy || fresh { 0.0 } else { self.idle + dt };
        // The cross and the left stick both move through menus: once at first, then again and again.
        let k = |a: B, b: B| (self.held(b) as i32 - self.held(a) as i32) as f32; let mut d = Vec2::new(k(B::Left, B::Right), k(B::Up, B::Down)); if d == Vec2::ZERO && self.now.left.length() > 0.55 { let l = self.now.left; d = if l.x.abs() > l.y.abs() { Vec2::new(l.x.signum(), 0.0) } else { Vec2::new(0.0, -l.y.signum()) }; }
        self.step = Vec2::ZERO; if d == Vec2::ZERO { self.wait = -1.0; } else if self.wait < 0.0 { self.step = d; self.wait = 0.36; } else { self.wait -= dt; if self.wait <= 0.0 { self.step = d; self.wait = 0.11; } }
    }
}
/// Which make, by the name it gives itself.
pub fn kind_of(name: &str) -> Kind { let n = name.to_lowercase(); if ["dualsense", "dualshock", "playstation", "ps5", "ps4", "054c", "wireless controller", "sony"].iter().any(|k| n.contains(k)) && !n.contains("xbox") { Kind::Play } else { Kind::Xbox } }
/// From a phone or a page: which buttons in the order of `ALL`, each 0 to 1, and the sticks with up as plus.
pub fn set(name: &str, sticks: [f32; 4], buttons: &[f32]) {
    let mut r = Raw { on: !name.is_empty(), kind: kind_of(name), left: Vec2::new(sticks[0], sticks[1]), right: Vec2::new(sticks[2], sticks[3]), ..Default::default() }; for (i, b) in buttons.iter().take(16).enumerate() { if *b > 0.35 { r.held |= 1 << i; } }
    r.lt = buttons.get(6).copied().unwrap_or(0.0); r.rt = buttons.get(7).copied().unwrap_or(0.0); if !r.on { r = Raw::default(); } *NOW.lock().unwrap() = r;
}
/// A browser's standard layout: its order is the same as ours, but down is plus.
#[cfg(target_arch = "wasm32")]
pub fn from_web(name: &str, s: &[f32], b: &[f32]) { let g = |i: usize| s.get(i).copied().unwrap_or(0.0); set(name, [g(0), -g(1), g(2), -g(3)], b); }
/// Watches the computer's own gamepads.
#[cfg(not(any(windows, target_os = "macos")))]
pub fn watch() {}
#[cfg(any(windows, target_os = "macos"))]
pub fn watch() {
    std::thread::spawn(|| { use gilrs::{Axis, Button as G}; let Ok(mut g) = gilrs::Gilrs::new() else { return }; let mut last = None;
        const MAP: [G; 16] = [G::South, G::East, G::West, G::North, G::LeftTrigger, G::RightTrigger, G::LeftTrigger2, G::RightTrigger2, G::Select, G::Start, G::LeftThumb, G::RightThumb, G::DPadUp, G::DPadDown, G::DPadLeft, G::DPadRight];
        loop { while let Some(e) = g.next_event_blocking(Some(std::time::Duration::from_millis(4))) { last = Some(e.id); break; }
            let id = last.filter(|i| g.connected_gamepad(*i).is_some()).or_else(|| g.gamepads().next().map(|x| x.0)); let Some(id) = id else { set("", [0.0; 4], &[]); std::thread::sleep(std::time::Duration::from_millis(60)); continue }; let p = g.gamepad(id);
            let v: Vec<f32> = MAP.iter().map(|b| p.button_data(*b).map_or(0.0, |d| d.value().max(d.is_pressed() as i32 as f32))).collect(); let mut n = p.name().to_string(); if p.vendor_id() == Some(0x054c) { n.push_str(" sony"); } if n.is_empty() { n = "pad".into(); }
            set(&n, [p.value(Axis::LeftStickX), p.value(Axis::LeftStickY), p.value(Axis::RightStickX), p.value(Axis::RightStickY)], &v); } });
}
#[cfg(test)] mod t { use super::*;
    #[test] fn presses_and_steps() { let mut p = Pad::default(); let r = |held: u16, l: Vec2| Raw { on: true, held, left: l, ..Default::default() }; p.feed(r(0, Vec2::ZERO), 0.016); p.feed(r(1, Vec2::ZERO), 0.016); assert!(p.hit(B::South)); p.feed(r(1, Vec2::ZERO), 0.016); assert!(!p.hit(B::South) && p.held(B::South));
        let mut n = 0; for _ in 0..60 { p.feed(r(0, Vec2::new(0.0, -1.0)), 1.0 / 60.0); n += (p.step.y > 0.5) as i32; } assert!((5..9).contains(&n), "{n}"); p.feed(r(0, Vec2::new(0.1, 0.05)), 0.016); assert!(p.now.left == Vec2::ZERO && p.step == Vec2::ZERO);
        assert_eq!(kind_of("DualSense Wireless Controller"), Kind::Play); assert_eq!(kind_of("Xbox Wireless Controller"), Kind::Xbox); assert_eq!(kind_of("Wireless Controller (STANDARD GAMEPAD Vendor: 054c Product: 0ce6)"), Kind::Play); assert_eq!(kind_of("Xbox 360 Controller (XInput STANDARD GAMEPAD)"), Kind::Xbox); }
}
