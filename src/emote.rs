//! The dance he sometimes does on the main menu, from the moment the beat drops until the song is over.
use crate::body::*;
use glam::{vec3, Quat, Vec2, Vec3};
use std::sync::OnceLock;

static PACK: &[u8] = include_bytes!("../assets/dance.bin");
/// One time round, so that the last picture runs into the first. Turns are the bones' own against the one they hang from, facing -Y.
pub struct Dance { fps: f32, /** Beats in one time round. */ beats: f32, bones: Vec<usize>, hips: Vec<Vec3>, rot: Vec<Vec<Quat>> }
fn dance() -> &'static Dance {
    static D: OnceLock<Dance> = OnceLock::new();
    D.get_or_init(|| open(PACK))
}
/// The three who did the touchdown dance, each his own way.
pub fn team(k: usize) -> &'static Dance {
    static D: OnceLock<Vec<Dance>> = OnceLock::new();
    &D.get_or_init(|| { let mut b: &[u8] = include_bytes!("../assets/party.bin"); let mut l = vec![]; while b.len() > 4 { let n = u32::from_le_bytes(b[..4].try_into().unwrap()) as usize; l.push(open(&b[4..4 + n])); b = &b[4 + n..]; } l }).as_slice()[k]
}
impl Dance { pub fn long(&self) -> f32 { (self.hips.len() - 1) as f32 / self.fps } }
fn open(b: &[u8]) -> Dance {
        let f = |i: usize| f32::from_le_bytes(b[i..i + 4].try_into().unwrap()); let n = |i: usize| u16::from_le_bytes([b[i], b[i + 1]]) as usize; let s = |i: usize| i16::from_le_bytes([b[i], b[i + 1]]) as f32;
        let (nf, nb) = (n(8), n(10)); let bones: Vec<usize> = (0..nb).map(|k| b[12 + k] as usize).collect(); let mut i = 12 + nb; let (mut hips, mut rot) = (vec![], vec![]);
        for _ in 0..nf { hips.push(vec3(s(i), s(i + 2), s(i + 4)) / 8000.0); i += 6; rot.push((0..nb).map(|_| { let q = Quat::from_xyzw(s(i), s(i + 2), s(i + 4), s(i + 6)).normalize(); i += 8; q }).collect()); }
        Dance { fps: f(0), beats: f(4), bones, hips, rot }
}
/// The song it goes with, by number: where to come in, when the beat drops, and how many beats a minute.
pub const SONG: usize = crate::sound::ROLL; pub const DROP: f32 = 15.47; const BPM: f32 = 70.0;
/// The song comes in this long before the drop.
pub const EARLY: f32 = 3.45; pub const FROM: f32 = DROP - EARLY;
/// One time in twenty.
pub const CHANCE: f32 = 0.05;
/// How he stands so many seconds after the drop, at this place and turned this way.
pub fn pose(rig: &Rig, t: f32, bpm: Option<f32>, at: Vec2, yaw: f32, tall: f32) -> Pose {
    let d = dance(); let n = d.hips.len(); let round = d.beats * 60.0 / bpm.unwrap_or(BPM); let x = (t / round).rem_euclid(1.0) * n as f32; let i = x as usize % n; let k = |j: i32| (i as i32 + j).rem_euclid(n as i32) as usize; between(rig, d, x.fract(), (k(-1), i, k(1), k(2)), at, yaw, tall)
}
/// Someone so many seconds into a dance that is done once.
pub fn step(rig: &Rig, d: &Dance, t: f32, at: Vec2, yaw: f32, tall: f32) -> Pose { let n = d.hips.len(); let x = (t * d.fps).clamp(0.0, n as f32 - 1.001); let i = x as usize; between(rig, d, x.fract(), (i.saturating_sub(1), i, (i + 1).min(n - 1), (i + 2).min(n - 1)), at, yaw, tall) }
fn between(rig: &Rig, d: &Dance, u: f32, (a, b, c, e): (usize, usize, usize, usize), at: Vec2, yaw: f32, tall: f32) -> Pose {
    // A smooth curve through the pictures, whatever the frame rate.
    let w = [-0.5 * u + u * u - 0.5 * u * u * u, 1.0 - 2.5 * u * u + 1.5 * u * u * u, 0.5 * u + 2.0 * u * u - 1.5 * u * u * u, -0.5 * u * u + 0.5 * u * u * u];
    let hips = d.hips[a] * w[0] + d.hips[b] * w[1] + d.hips[c] * w[2] + d.hips[e] * w[3];
    let mut own = [Quat::IDENTITY; NB]; for (j, o) in d.bones.iter().enumerate() { let m = d.rot[b][j]; let f = |q: Quat, w: f32| if q.dot(m) < 0.0 { q * -w } else { q * w }; own[*o] = (f(d.rot[a][j], w[0]) + f(m, w[1]) + f(d.rot[c][j], w[2]) + f(d.rot[e][j], w[3])).normalize(); }
    let turn = Quat::from_rotation_z(yaw); let mut rot = [Quat::IDENTITY; NB]; for i in 0..NB { let up = rig.bones[i].up; rot[i] = if up == usize::MAX { turn * own[i] } else { rot[up] * own[i] }; }
    rig.place(at.extend(0.0) + turn * ((rig.bones[0].at + hips) * tall), &rot, tall)
}
/// He has decided to dance. It starts once the song gets there.
#[derive(Clone, Copy, Default)]
pub struct Emote { /** Seconds since the drop. */ pub t: f32, /** The song was heard before the drop. */ pub on: bool, /** How much of him is dancing. */ pub k: f32, /** Set by hand for a video: when the drop is, and how fast the song. */ pub test: Option<(f32, f32, f32)>, pub clock: f32, /** His own song: when it drops and how fast it is. */ pub own: Option<(f32, f32)>, /** He has seen enough. */ pub over: bool }
#[cfg(test)] mod t { use super::*;
    /// It goes round without a jump, stays on its feet, and moves at the same speed at any frame rate.
    #[test] fn goes_round() {
        let rig = Rig::load(); let id = &rig.id; let round = dance().beats * 60.0 / BPM; let mut was: Option<Pose> = None; let (mut most, mut low, mut high) = (0.0f32, 9.0f32, -9.0f32);
        for f in 0..(round * 2.2 * 60.0) as usize { let p = pose(&rig, f as f32 / 60.0, None, Vec2::ZERO, 0.0, 1.0); let g = (0..2).flat_map(|k| [p.at[id.foot[k]].z, p.at[id.toes[k]].z + 0.055]).fold(9.0f32, f32::min); low = low.min(g); high = high.max(g); if let Some(w) = &was { for b in 0..NB { let v = p.at[b].distance(w.at[b]) * 60.0; if v > most { most = v; if v > 11.0 { println!("{} at {:.2} s: {v:.1}", rig.bones[b].name, f as f32 / 60.0); } } } } was = Some(p); }
        println!("dance: {:.1} s round, fastest {most:.1} m/s, lowest foot joint {low:.3} to {high:.3}", round); assert!(most < 11.0 && low > 0.02 && high < 0.22);
    }
}
