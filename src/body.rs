//! The player's body: bones, running with planted feet, reaching, and falling as a loose body once he is hit.
use glam::{vec3, Mat3, Quat, Vec2, Vec3};
use std::f32::consts::{PI, TAU};

pub const NB: usize = 62;
static PACK: &[u8] = include_bytes!("../assets/player.bin");

pub struct Bone { pub name: String, pub up: usize, pub at: Vec3, pub tip: Vec3 }
/// Drawn corners (32 bytes each) and which of them make up each triangle.
pub struct Lod { pub verts: Vec<u8>, pub index: Vec<u16>, /** Runs of triangles that belong to one part: part, first corner, how many. */ pub runs: Vec<(i32, i32, i32)> }
impl Lod { fn new(verts: Vec<u8>, index: Vec<u16>) -> Lod { /* Every part in one piece, so there is less to ask for one by one. */ let mut l: Vec<[u16; 3]> = index.chunks_exact(3).map(|t| [t[0], t[1], t[2]]).collect(); l.sort_by_key(|t| verts[t[0] as usize * 32 + 15]); let index = l.concat(); let mut runs: Vec<(i32, i32, i32)> = vec![]; for (k, t) in index.chunks_exact(3).enumerate() { let p = verts[t[0] as usize * 32 + 15] as i32; match runs.last_mut() { Some(r) if r.0 == p => r.2 += 3, _ => runs.push((p, k as i32 * 3, 3)) } } Lod { verts, index, runs } } }
/// The traced throw, 60 pictures a second. Rotations are the bones' own in the world, facing -Y.
pub struct Throw { pub rot: Vec<[Quat; NB]>, pub ball: Vec<(Vec3, Quat)>, pub release: usize }
/// Bones by what they are. Left first.
pub struct Ids { pub pelvis: usize, pub spine: [usize; 3], pub neck: usize, pub head: usize, pub clav: [usize; 2], pub cup: [usize; 2], pub up: [usize; 2], pub low: [usize; 2], pub hand: [usize; 2], pub thigh: [usize; 2], pub calf: [usize; 2], pub foot: [usize; 2], pub toes: [usize; 2], pub fingers: Vec<(usize, usize, usize, bool)> }
pub struct Rig { pub joints: Option<crate::joints::Joints>, pub bones: Vec<Bone>, pub lods: Vec<Lod>, pub throw: Throw, pub id: Ids }

/// The lighter copies, each about a third of the one before: corners and triangles. Made by tools/lods.
pub fn light() -> Vec<Lod> {
    static B: &[u8] = include_bytes!("../assets/lods.bin"); let n = |i: usize| u32::from_le_bytes(B[i * 4..i * 4 + 4].try_into().unwrap()) as usize; let mut at = 6 * 4; let mut out = vec![];
    for k in 0..3 { let (v, x) = (n(k * 2), n(k * 2 + 1)); let verts = B[at..at + v * 32].to_vec(); at += v * 32; let index: Vec<u16> = B[at..at + x * 2].chunks_exact(2).map(|c| u16::from_le_bytes([c[0], c[1]])).collect(); at += (x * 2).div_ceil(4) * 4; out.push((verts, index)); }
    out.into_iter().map(|(v, i)| Lod::new(v, i)).collect()
}
impl Rig {
    pub fn load() -> Rig {
        let b = PACK; let mut i = 4;
        let mut u32_ = |i: &mut usize| { let v = u32::from_le_bytes(b[*i..*i + 4].try_into().unwrap()); *i += 4; v };
        let f = |i: &mut usize| { let v = f32::from_le_bytes(b[*i..*i + 4].try_into().unwrap()); *i += 4; v };
        let v3 = |i: &mut usize| vec3(f(i), f(i), f(i));
        let n = u32_(&mut i) as usize; assert_eq!(n, NB);
        let bones: Vec<Bone> = (0..n).map(|_| { let l = b[i] as usize; let name = String::from_utf8_lossy(&b[i + 1..i + 1 + l]).into_owned(); i += 1 + l; let up = u32_(&mut i) as i32; Bone { name, up: if up < 0 { usize::MAX } else { up as usize }, at: v3(&mut i), tip: v3(&mut i) } }).collect();
        let mut lods: Vec<Lod> = (0..3).map(|_| { let (v, x) = (u32_(&mut i) as usize, u32_(&mut i) as usize); let verts = b[i..i + v * 32].to_vec(); i += v * 32; let index = b[i..i + x * 2].chunks_exact(2).map(|c| u16::from_le_bytes([c[0], c[1]])).collect(); i += x * 2 + (x % 2) * 2; Lod::new(verts, index) }).collect(); lods.truncate(1); lods.extend(light()); for l in &mut lods { crate::pads::dress(l); }
        let nf = u32_(&mut i) as usize;
        let by = |n: &str| bones.iter().position(|b| b.name == n).unwrap();
        let two = |n: &str| [by(&format!("{n} L")), by(&format!("{n} R"))];
        let mut fingers = vec![];
        for (k, b) in bones.iter().enumerate() { for p in ["thumb", "index", "middle", "ring", "pinky"] { if b.name.starts_with(p) { fingers.push((k, b.name.ends_with('R') as usize, b.name.as_bytes()[p.len() + 1] as usize - 48, p == "thumb")); } } }
        let id = Ids { pelvis: by("pelvis"), spine: [by("spine01"), by("spine02"), by("spine03")], neck: by("neck"), head: by("head"), clav: two("clavicle"), cup: two("breast"), up: two("upperarm"), low: two("lowerarm"), hand: two("hand"), thigh: two("thigh"), calf: two("calf"), foot: two("foot"), toes: two("toes"), fingers };
        // Cloth on his chest goes with his chest. Some of it was tied to his hips and legs, and stood out in spikes when he leaned.
        for l in &mut lods { let l: &mut Lod = l; for v in l.verts.chunks_exact_mut(32) { if v[15] != 0 { continue; } let z = f32::from_le_bytes(v[8..12].try_into().unwrap()); for j in 0..4 { let b = v[20 + j] as usize; if v[24 + j] > 0 && (id.thigh.contains(&b) && z > 1.135 || b == id.pelvis && z > 1.21) { v[20 + j] = id.spine[if z < 1.26 { 0 } else if z < 1.38 { 1 } else { 2 }] as u8; } } } }
        let (mut rot, mut hips) = (vec![], vec![]);
        for _ in 0..nf {
            hips.push(v3(&mut i));
            let mut r = [Quat::IDENTITY; NB];
            for k in 0..NB { let c: Vec<f32> = (0..4).map(|j| i16::from_le_bytes([b[i + j * 2], b[i + j * 2 + 1]]) as f32 / 32767.0).collect(); i += 8; let q = Quat::from_xyzw(c[0], c[1], c[2], c[3]).normalize(); r[k] = if bones[k].up == usize::MAX { q } else { r[bones[k].up] * q }; }
            rot.push(r);
        }
        let ball: Vec<(Vec3, Quat)> = (0..nf).map(|_| { let p = v3(&mut i); (p, Quat::from_xyzw(f(&mut i), f(&mut i), f(&mut i), f(&mut i)).normalize()) }).collect();
        let mut rig = Rig { joints: None, bones, lods, throw: Throw { rot, ball: vec![], release: 0 }, id };
        // Where the ball is in the hand, and when it leaves.
        let hands: Vec<(Vec3, Quat)> = (0..nf).map(|k| { let p = rig.place(rig.bones[0].at + hips[k], &rig.throw.rot[k], 1.0); (p.at[rig.id.hand[1]], p.rot[rig.id.hand[1]]) }).collect();
        rig.throw.release = (20..nf).find(|k| ball[*k].0.distance(hands[*k].0) > 0.21).unwrap_or(nf - 1) - 1;
        let way = ball[(rig.throw.release + 8).min(nf - 1)].0 - ball[rig.throw.release + 1].0;
        let turn = Quat::from_rotation_z(-way.x.atan2(-way.y));
        for r in &mut rig.throw.rot { for q in r.iter_mut() { *q = turn * *q; } }
        rig.throw.ball = (0..nf).map(|k| { let q = hands[k].1.inverse(); (q * (ball[k].0 - hands[k].0), q * ball[k].1) }).collect();
        rig.joints = Some(crate::joints::Joints::new(&rig)); rig
    }
    /// Joints of a body with these turns, hung from its hips.
    /// Which way the fingers and the palm face at rest.
    pub fn palm(&self, i: usize) -> (Vec3, Vec3) { let s = if i == 0 { "L" } else { "R" }; let at = |n: &str| self.bones[self.bones.iter().position(|b| b.name.starts_with(n) && b.name.ends_with(s)).unwrap()].at; let h = self.bones[self.id.hand[i]].at; let f = (at("middle01") - h).normalize(); let a = at("index01") - at("pinky01"); /* The side the fingers close toward, not the back of the hand. */ let n = if i == 0 { f.cross(a) } else { a.cross(f) }; (f, n.normalize()) }
    /// The hard shoulder cups: bone, turn, where, and where at rest. They lift in one piece when the arm goes up.
    pub fn cups(&self, p: &Pose) -> [(usize, Quat, Vec3, Vec3); 2] {
        let id = &self.id; let chest = p.rot[id.spine[2]];
        [0, 1].map(|i| { let up = id.up[i]; let d = chest.inverse() * p.rot[up] * (self.bones[id.low[i]].at - self.bones[up].at).normalize(); let flat = vec3(d.x, d.y, 0.0).normalize_or(Vec3::X); let a = (d.z.clamp(-1.0, 1.0).asin() + 0.62).max(0.0); let lift = 1.7 * (1.0 - (-a * 0.70 / 1.7).exp());
            (id.cup[i], chest * Quat::from_axis_angle((-Vec3::Z).cross(flat).normalize_or(Vec3::Y), lift), p.at[up], self.bones[up].at) })
    }
    /// No joint past what a real one can do.
    pub fn whole(&self, p: &mut Pose, tall: f32) -> bool { self.joints.as_ref().is_some_and(|j| j.fix(self, p, tall)) }
    pub fn place(&self, hips: Vec3, rot: &[Quat; NB], tall: f32) -> Pose {
        let mut at = [Vec3::ZERO; NB];
        for (i, b) in self.bones.iter().enumerate() { at[i] = if b.up == usize::MAX { hips } else { at[b.up] + rot[b.up] * ((b.at - self.bones[b.up].at) * tall) }; }
        Pose { at, rot: *rot }
    }
}
#[derive(Clone)]
pub struct Pose { pub at: [Vec3; NB], pub rot: [Quat; NB] }
impl Pose {
    pub fn mix(&self, o: &Pose, k: f32, rig: &Rig, tall: f32) -> Pose {
        let mut r = self.rot; for i in 0..NB { r[i] = r[i].slerp(o.rot[i], k); }
        rig.place(self.at[0].lerp(o.at[0], k), &r, tall)
    }
}

pub fn ramp(x: f32, a: f32, b: f32) -> f32 { let t = ((x - a) / (b - a)).clamp(0.0, 1.0); t * t * (3.0 - 2.0 * t) }
pub fn lerp(a: f32, b: f32, t: f32) -> f32 { a + (b - a) * t }
/// Goes most of the way in `t` seconds, whatever the frame rate.
pub fn ease(dt: f32, t: f32) -> f32 { 1.0 - (-3.0 * dt / t.max(1e-4)).exp() }
/// Turned to face this way.
pub fn yaw_of(d: Vec2) -> f32 { d.x.atan2(-d.y) }
pub fn way_of(y: f32) -> Vec2 { Vec2::new(y.sin(), -y.cos()) }
pub fn turn_to(a: f32, b: f32, most: f32) -> f32 { a + ((b - a + PI).rem_euclid(TAU) - PI).clamp(-most, most) }
pub fn frame(d: Vec3, h: Vec3) -> Quat { let d = d.normalize_or(Vec3::Z); let h = (h - d * h.dot(d)).normalize_or(d.any_orthonormal_vector()); Quat::from_mat3(&Mat3::from_cols(d, h, d.cross(h))) }
/// From the forearm to the ball he carries on it: up off the arm and in against his ribs. His palm faces that way too, under the ball.
pub fn cradle(chest: Quat, along: Vec3) -> Vec3 { let v = chest * vec3(0.42, -0.22, 0.88); (v - along * v.dot(along)).normalize_or(Vec3::Z) }
/// His right forearm and hand turned so far under the ball.
pub fn roll_under(rig: &Rig, chest: Quat, along: Vec3, low: Quat, hand: Quat, k: f32) -> (Quat, Quat) {
    let (f, n) = rig.palm(1); let up = cradle(chest, along); let now = low * n; let now = (now - along * now.dot(along)).normalize_or(up); let turn = now.cross(up).dot(along).atan2(now.dot(up)) * k;
    ((Quat::from_axis_angle(along, turn * 0.5) * low).normalize(), hand.slerp(frame(along + up * 0.30, up) * frame(f, n).inverse(), k).normalize())
}
/// Where the elbow or knee goes, bending toward `pole`, and where the end gets to.
pub fn reach(a: Vec3, l1: f32, l2: f32, to: Vec3, pole: Vec3) -> (Vec3, Vec3) {
    let d = to - a; let far = d.length().clamp((l1 - l2).abs() + 0.02, (l1 + l2) * 0.9995); let d = d.normalize_or(-Vec3::Z);
    let p = (pole - d * pole.dot(d)).normalize_or(d.any_orthonormal_vector());
    let x = (l1 * l1 - l2 * l2 + far * far) / (2.0 * far);
    (a + d * x + p * (l1 * l1 - x * x).max(0.0).sqrt(), a + d * far)
}

/// A sprint, once round: hip, knee and foot angles in degrees. It starts as the foot lands and leaves the ground at 0.30.
const RUN: [(f32, f32, f32, f32); 11] = [(0.0, 31.0, 22.0, -8.0), (0.08, 20.0, 34.0, 2.0), (0.18, 2.0, 30.0, 16.0), (0.30, -21.0, 16.0, 52.0), (0.40, -18.0, 52.0, 88.0), (0.50, 6.0, 100.0, 92.0), (0.60, 38.0, 116.0, 64.0), (0.70, 60.0, 98.0, 28.0), (0.80, 64.0, 62.0, -6.0), (0.90, 47.0, 26.0, -16.0), (1.0, 31.0, 22.0, -8.0)];
/// The sprint at a moment, smoothly between those.
fn stride(ph: f32) -> [f32; 3] {
    let ph = ph.rem_euclid(1.0); let n = RUN.len() - 1; let i = (0..n).rev().find(|i| RUN[*i].0 <= ph).unwrap_or(0); let at = |k: i32| { let w = (k as f32 / n as f32).floor(); let a = RUN[k.rem_euclid(n as i32) as usize]; (a.0 + w, [a.1, a.2, a.3]) };
    let (a, b, c, d) = (at(i as i32 - 1), at(i as i32), at(i as i32 + 1), at(i as i32 + 2)); let h = c.0 - b.0; let t = (ph - b.0) / h; let (t2, t3) = (t * t, t * t * t);
    std::array::from_fn(|k| { let m0 = (c.1[k] - a.1[k]) / (c.0 - a.0) * h; let m1 = (d.1[k] - b.1[k]) / (d.0 - b.0) * h; ((2.0 * t3 - 3.0 * t2 + 1.0) * b.1[k] + (t3 - 2.0 * t2 + t) * m0 + (3.0 * t2 - 2.0 * t3) * c.1[k] + (t3 - t2) * m1).to_radians() })
}
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Hands { /** Free to swing. */ Free, /** Out in front of the chest, pushing. */ Block, /** One flat on top of the other: time out. */ Time, /** Both on the ball, before a throw. */ Hold, /** Tucked under the right arm. */ Carry, /** Ball held to the belly for a picture. */ Show, /** Carried, with the left arm held out, or its palm on a man here. */ Stiff(Option<Vec3>), /** Both to a place in the world. */ Reach(Vec3), /** Just caught: the ball, and how far it has come in under his arm. */ Tuck(Vec3, f32), /** One arm to a place in the world. */ One(usize, Vec3), /** One hand down, ready to go. */ Down, /** Loose and ready. */ Ready, /** Both arms open, then round someone's waist, here. */ Wrap(Vec3), /** Folded in behind a lowered shoulder. */ Ram, /** Thrown out and round to keep his balance, so far into it. */ Flail(f32) }
/// What the body should be doing now.
#[derive(Clone, Copy)]
pub struct Drive { /** Seconds since he left the ground in a jump. */ pub leap: Option<f32>, /** That jump goes over a man: both knees up high. */ pub hop: bool, pub pos: Vec2, /** Height of the feet over the ground, when jumping. */ pub z: f32, pub vel: Vec2, pub yaw: f32, pub hands: Hands, pub crouch: f32, pub bend: f32, pub wide: f32, pub look: Vec3, /** The ball is coming to him: he turns his head and shoulders to follow it. */ pub track: bool, /** Laid out backwards rather than forwards. */ pub back: bool, /** Seconds into the throw, if throwing. */ pub throw: Option<f32>, /** 0 upright to 1 flat out in the air. */ pub flat: f32, pub spin: f32, /** Shoulder down to run through someone, 0 to 1. */ pub ram: f32, pub tall: f32, pub heft: f32, /** Quick little steps, 0 to 1. */ pub chop: f32 }
impl Default for Drive { fn default() -> Self { Drive { leap: None, hop: false, pos: Vec2::ZERO, z: 0.0, vel: Vec2::ZERO, yaw: 0.0, hands: Hands::Free, crouch: 0.0, bend: 0.0, wide: 0.0, look: Vec3::ZERO, track: false, back: false, throw: None, flat: 0.0, spin: 0.0, ram: 0.0, tall: 1.0, heft: 0.0, chop: 0.0 } } }

#[derive(Clone, Copy, Default)]
struct Foot { at: Vec2, from: Vec2, stand: bool, yaw: f32 }
/// What a body remembers between frames.
/// How long a jump lasts.
pub const HANG: f32 = 0.642;
/// Turns his palms to the ball, fingers up, or under it when it comes in low. The forearm rolls along with the wrist.
fn palms(rig: &Rig, p: &Pose, ball: Vec3, k: f32, tall: f32) -> Pose {
    let id = &rig.id; let mut rot = p.rot; let chest = p.rot[id.spine[2]]; for i in 0..2 {
        let s = if i == 0 { 1.0 } else { -1.0 }; let (el, w) = (p.at[id.low[i]], p.at[id.hand[i]]); let arm = (w - el).normalize_or(Vec3::Z); let to = (ball - w).normalize_or(-arm);
        // The two palms make a cup: each looks at the ball and a little at the other.
        let face = (to + chest * vec3(-s * 0.35, 0.0, 0.0)).normalize_or(to); let up = (arm + Vec3::Z * 0.55 + chest * vec3(s * 0.12, 0.0, 0.0)).normalize_or(arm); let fingers = (up - face * up.dot(face) * 0.80).normalize_or(arm);
        // As far as a wrist bends.
        let a = fingers.angle_between(arm); let fingers = if a > 0.95 { arm.lerp(fingers, 0.95 / a).normalize_or(arm) } else { fingers };
        let (f, n) = rig.palm(i); let want = frame(fingers, face) * frame(f, n).inverse(); let d = want * rot[id.hand[i]].inverse(); let d = if d.w < 0.0 { -d } else { d }; let roll = 2.0 * (Vec3::new(d.x, d.y, d.z).dot(arm)).atan2(d.w); let roll = (roll + PI).rem_euclid(TAU) - PI;
        let full = Quat::IDENTITY.slerp(d, k); let half = Quat::from_axis_angle(arm, roll * 0.5 * k);
        for b in 0..NB { let mut q = b; let mut hit = None; while q != usize::MAX { if q == id.hand[i] { hit = Some(full); break; } if q == id.low[i] { hit = Some(half); break; } q = rig.bones[q].up; } if let Some(h) = hit { rot[b] = (h * rot[b]).normalize(); } }
    }
    rig.place(p.at[0], &rot, tall)
}
#[derive(Clone)]
struct Soft { rot: [Quat; NB], w: [Vec3; NB], z: f32, vz: f32, tall: f32 }
/// One step of a spring that never swings past: `x` is how far off he is, `v` how fast that changes, `k` how tight.
fn settle<T: Copy + std::ops::Add<Output = T> + std::ops::Sub<Output = T> + std::ops::Mul<f32, Output = T>>(x: T, v: T, k: f32, dt: f32) -> (T, T) { let e = (-k * dt).exp(); let q = (v + x * k) * dt; ((x + q) * e, (v - q * k) * e) }
impl Soft {
    fn joints(rig: &Rig, p: &Pose) -> [Quat; NB] { std::array::from_fn(|b| { let u = rig.bones[b].up; if u == usize::MAX { p.rot[b] } else { p.rot[u].inverse() * p.rot[b] } }) }
    fn new(rig: &Rig, p: &Pose, tall: f32) -> Soft { Soft { rot: Self::joints(rig, p), w: [Vec3::ZERO; NB], z: p.at[0].z, vz: 0.0, tall } }
    /// Every joint follows where it should be, however suddenly that changes.
    fn follow(&mut self, rig: &Rig, p: &Pose, k: f32, lift: bool, dt: f32) -> Pose {
        let to = Self::joints(rig, p); for b in 0..NB { let d = self.rot[b] * to[b].inverse(); let d = if d.w < 0.0 { -d } else { d }; let (x, v) = settle(d.to_scaled_axis(), self.w[b], k, dt); self.w[b] = v; self.rot[b] = (Quat::from_scaled_axis(x) * to[b]).normalize(); }
        if lift { let (x, v) = settle(self.z - p.at[0].z, self.vz, k, dt); self.z = p.at[0].z + x; self.vz = v; } else { self.z = p.at[0].z; self.vz = 0.0; }
        let mut rot = [Quat::IDENTITY; NB]; let mut done = [false; NB]; for b in 0..NB { let mut chain = vec![]; let mut k = b; while !done[k] { chain.push(k); if rig.bones[k].up == usize::MAX { break; } k = rig.bones[k].up; } for k in chain.into_iter().rev() { let u = rig.bones[k].up; rot[k] = if u == usize::MAX { self.rot[k] } else { rot[u] * self.rot[k] }; done[k] = true; } }
        rig.place(p.at[0].with_z(self.z), &rot, self.tall)
    }
}
/// How he runs, which no two men do alike: how much his arms pump, how high his knees come, how upright he is, how quick his steps are, how much his shoulders roll. Each about -1 to 1.
pub fn gait(who: &crate::roster::Player, heft: f32) -> [f32; 5] { let mut n = who.last.bytes().fold(who.num as u32 * 7919 + 17, |a, b| a.wrapping_mul(31).wrapping_add(b as u32)); let mut d = || { n = n.wrapping_mul(1664525).wrapping_add(1013904223); (n >> 8) as f32 / 8388608.0 - 1.0 }; let q = heft.clamp(0.0, 1.0); [d(), d() * 0.8 - q * 0.8, d(), d() * 0.8 - q * 0.6, d() * 0.8 + q * 0.7] }
#[derive(Clone)]
pub struct Anim { /** See `gait`. */ pub gait: [f32; 5],  /** What he weighs with his pads on. */ pub kg: f32, /** Which knee drives up in a running jump. */ lead: Option<usize>, /** Where in his stride he picks up running again. */ from: Option<f32>, track: f32, /** Driving off the mark, 0 to 1. */ drive: f32, ram: f32, phase: f32, /** How he is speeding up or turning, smoothed. */ pull: Vec2, feet: [Foot; 2], hand: [Vec3; 2], pole: [Vec3; 2], /** How far each shoulder is lifted and brought forward. */ shrug: [Vec2; 2], /** Seconds since the arms had something to do. */ idle: f32, hips: f32, lean: Vec2, /** How far the whole of him tips into a cut. */ tip: Vec2, was: Vec2, crouch: f32, bend: f32, throw: f32, flat: f32, curl: [f32; 2], /** How far his palms are turned to the ball. */ open: f32, /** How far his right arm is rolled over to carry the ball. */ roll: f32, /** His fingers on the ball. */ pub grip: crate::grip::Grip, /** How far each elbow is held out to clear his side. */ push: [f32; 2], /** A knock the body is still swaying from, and how fast. */ jolt: (Vec2, Vec2), /** His chest on top of his hips, which it follows a moment later and swings past: how far it leans, and how fast. */ sway: (Vec2, Vec2), fresh: bool, pub doll: Option<Doll>, /** Getting up: the pose left behind and how far along. */ pub rise: Option<(Box<Pose>, f32)>, /** Just got to his feet: where, and facing which way. */ pub stood: Option<(Vec2, f32)>, pub pose: Box<Pose>, /** The pose a moment ago. */ before: Box<Pose>, gap: f32, /** Which way his head is turned, side to side and up. */ nod: Vec2, /** The pose as it is shown: joints with weight, that take a moment to get going and to stop. */ soft: Option<Box<Soft>>, look: Vec3, /** Set for a frame when a foot comes down. */ pub step: bool }
impl Anim {
    pub fn with(rig: &Rig, gait: [f32; 5]) -> Anim { Anim { gait, ..Anim::new(rig) } }
    #[cfg(test)] pub fn aim(&self) -> (Vec2, f32) { (self.nod, self.track) }
    pub fn new(rig: &Rig) -> Anim { Anim { gait: [0.0; 5], kg: 104.0, lead: None, from: None, track: 0.0, drive: 0.0, ram: 0.0, shrug: [Vec2::ZERO; 2], idle: 1.0, phase: 0.0, pull: Vec2::ZERO, feet: Default::default(), hand: [vec3(0.2, -0.1, -0.4), vec3(-0.2, -0.1, -0.4)], pole: [vec3(0.5, 0.6, -0.4), vec3(-0.5, 0.6, -0.4)], hips: 0.95, lean: Vec2::ZERO, tip: Vec2::ZERO, was: Vec2::ZERO, crouch: 0.0, bend: 0.0, throw: 0.0, flat: 0.0, curl: [0.4; 2], jolt: Default::default(), sway: Default::default(), fresh: true, doll: None, rise: None, stood: None, pose: Box::new(rig.place(rig.bones[0].at, &[Quat::IDENTITY; NB], 1.0)), before: Box::new(rig.place(rig.bones[0].at, &[Quat::IDENTITY; NB], 1.0)), gap: 0.0, nod: Vec2::ZERO, soft: None, push: [0.0; 2], open: 0.0, roll: 0.0, grip: Default::default(), look: -Vec3::Y, step: false } }
    /// Shoved, but not off his feet.
    /// The leg that trails in the jump he is in, if he is running.
    pub fn trails(&self) -> Option<usize> { self.lead.map(|l| 1 - l) }
    /// Leaves the ground with the speed he had. From here on it is his own weight and muscles.
    pub fn leap(&mut self, rig: &Rig, vel: Vec3, tall: f32, heft: f32) { let p = |i: usize| (self.phase + 0.5 * i as f32).fract(); let l = if p(0) > p(1) { 0 } else { 1 }; self.fall(rig, vel, Vec3::ZERO, 1.0, tall, heft); self.lead = Some(l); if let Some(d) = &mut self.doll { d.body.leap = Some(l); d.body.fight = 1.0; } }
    /// Down on his feet: he runs on out of it.
    pub fn land(&mut self) { let Some(d) = self.doll.take() else { return }; let l = self.lead.take().unwrap_or(0); self.rise = Some((self.pose.clone(), 0.0)); self.fresh = true; self.from = Some((0.06 + 0.5 * l as f32).fract()); self.hips = d.p[0].z.max(0.8); self.crouch = 0.10; self.flat = 0.0; self.lean = Vec2::ZERO; }
    /// Half a stride on: the other foot forward.
    pub fn other_foot(&mut self) { self.phase = (self.phase + 0.5).fract(); }
    pub fn shove(&mut self, d: Vec2) { self.jolt.1 += d; }
    pub fn hand(&self, rig: &Rig, side: usize) -> (Vec3, Quat) { (self.pose.at[rig.id.hand[side]], self.pose.rot[rig.id.hand[side]]) }

    pub fn tick(&mut self, rig: &Rig, d: &Drive, dt: f32) {
        self.drive(rig, d, dt); if dt <= 0.0 { return; }
        let held = self.doll.as_ref().is_some_and(|d| d.body.tuck); let on = d.track && !held && matches!(d.hands, Hands::Reach(_) | Hands::One(..)); self.open += (if on { 1.0 } else { 0.0 } - self.open) * ease(dt, if on { 0.16 } else { 0.22 }); if self.open > 0.01 { let p = palms(rig, &self.pose, d.look, self.open, d.tall); *self.pose = p; } let first = self.soft.is_none(); let s = self.soft.get_or_insert_with(|| Box::new(Soft::new(rig, &self.pose, d.tall))); if first { return; } s.tall = d.tall;
        let (k, lift) = match &self.doll { Some(d) if d.up.is_none() => (95.0, false), Some(_) => (45.0, false), None => (52.0, true) }; rig.whole(&mut self.pose, d.tall); *self.pose = s.follow(rig, &self.pose, k, lift, dt); rig.whole(&mut self.pose, d.tall); /* Fingers lie flat on the grass, not down in it. */ if self.doll.is_some() { for f in &rig.id.fingers { let z = &mut self.pose.at[f.0].z; *z = z.max(0.008); } }
    }
    fn drive(&mut self, rig: &Rig, d: &Drive, dt: f32) {
        self.step = false; if self.doll.is_none() { *self.before = (*self.pose).clone(); self.gap = dt; }
        if let Some(doll) = &mut self.doll { doll.tick(rig, dt); if doll.wish { doll.start_up(); } *self.pose = doll.pose(rig, &self.pose); if let Some(s) = doll.risen() { self.stood = Some(s); self.doll = None; self.rise = Some((self.pose.clone(), 0.0)); self.fresh = true; self.hips = 0.84; self.crouch = 0.12; self.flat = 0.0; self.throw = 0.0; self.lean = Vec2::ZERO; } return; }
        if let Some((_, t)) = &mut self.rise { *t += dt; if *t >= 0.45 { self.rise = None; } }
        let mut dr = *d;
        if let Some((_, t)) = &self.rise { let k = 1.0 - ramp(*t, 0.0, 0.45); dr.crouch = dr.crouch.max(k * 0.12); dr.bend = dr.bend.max(k * 0.35); }
        let p = self.walk(rig, &dr, dt);
        *self.pose = match &self.rise { Some((old, t)) => old.mix(&p, ramp(*t, 0.0, 0.42), rig, d.tall), None => p };
    }
    fn walk(&mut self, rig: &Rig, d: &Drive, dt: f32) -> Pose {
        let id = &rig.id; let t = d.tall;
        let v = d.vel.length(); let r = ramp(v, 1.8, 6.5);
        let fwd = way_of(d.yaw); let side = Vec2::new(-fwd.y, fwd.x); // the man's left
        let along = d.vel.dot(fwd);
        self.crouch += (d.crouch - self.crouch) * ease(dt, 0.22); self.bend += (d.bend - self.bend) * ease(dt, 0.22); self.flat += (d.flat - self.flat) * ease(dt, 0.16);
        let acc = if dt > 0.0 { ((d.vel - self.was) / dt).clamp_length_max(14.0) } else { Vec2::ZERO }; self.was = d.vel; /* Small changes of pace and line are not a change of balance. */ self.pull += (acc - self.pull) * ease(dt, 0.10); let acc = self.pull * ramp(self.pull.length(), 0.8, 4.0);
        let turn = (Vec2::new(acc.dot(fwd) * 0.026, acc.dot(side) * 0.036)).clamp(Vec2::new(-0.30, -0.46), Vec2::new(0.34, 0.46));
        self.lean += (turn + Vec2::new(along * lerp(0.021, 0.038, r), 0.0) - self.lean) * ease(dt, 0.15 * (self.kg / 104.0).sqrt());
        // The weight above the hips comes along late, swings past and settles, and every step sinks into it a little.
        let (x, w) = self.sway; let big = self.kg / 104.0; let w = w + ((self.lean - x) * 112.0 / big - w * 18.0 / big.sqrt()) * dt + if self.step { Vec2::new(0.20 * r * big.sqrt(), if self.phase.fract() < 0.5 { 0.05 } else { -0.05 } * r) } else { Vec2::ZERO }; self.sway = ((x + w * dt).clamp_length_max(0.75), w);
        // A knock sways the chest once and is gone.
        let (x, w) = self.jolt; let w = w + (-x * 105.0 - w * 17.0) * dt; self.jolt = ((x + w * dt).clamp_length_max(0.55), w);
        // --- feet ---
        let half = 0.105 + 0.10 * d.wide - 0.045 * r;
        let home = |i: usize| { let s = if i == 0 { 1.0 } else { -1.0 }; d.pos + side * s * half * t + fwd * (s * (0.09 + 0.10 * d.wide) * (1.0 - r) * if d.wide > 0.0 { 1.0 } else { 0.4 }) };
        if self.fresh { self.fresh = false; for i in 0..2 { self.feet[i] = Foot { at: home(i), from: home(i), stand: true, yaw: d.yaw }; } self.phase = self.from.take().unwrap_or(0.3); }
        /* Driving off the mark: short quick steps, low, until he is up to speed. */ let drive = ramp(self.pull.dot(fwd), 2.0, 6.5) * (1.0 - ramp(v, 5.5, 8.0)) * ramp(v, 0.6, 2.0); self.drive += (drive - self.drive) * ease(dt, 0.10); let drive = self.drive; let [pump, knees, tall_, quick, roll] = self.gait; let cadence = (0.85 + 0.165 * v) * (1.0 + 0.055 * quick + 0.16 * drive) + 1.5 * d.chop;
        let duty = lerp(0.62, 0.27, ((v - 1.0) / 7.0).clamp(0.0, 1.0));
        let off = (0..2).any(|i| self.feet[i].at.distance(home(i)) > 0.17 || ((self.feet[i].yaw - d.yaw + PI).rem_euclid(TAU) - PI).abs() > 0.6);
        let swinging = (0..2).any(|i| (self.phase + 0.5 * i as f32).fract() >= duty);
        // A jump on the run goes off one foot, the other knee driving up, and comes down on that leg in stride.
        let leaps = d.leap.filter(|_| v > 1.6 && d.flat < 0.05); if leaps.is_none() { self.lead = None; } else if self.lead.is_none() { let p = |i: usize| (self.phase + 0.5 * i as f32).fract(); self.lead = Some(if p(0) > p(1) { 0 } else { 1 }); }
        if let (Some(u), Some(l)) = (leaps, self.lead) { let p = (self.phase + 0.5 * l as f32).fract(); if p > 0.4 { self.phase = (self.phase + (1.0 - p) * (dt / (HANG - u).max(dt)).min(1.0)).fract(); } }
        else if v > 0.35 || off || swinging { self.phase = (self.phase + cadence.max(if v < 0.35 { 1.5 } else { 0.0 }) * dt).fract(); }
        let mut foot = [(Vec3::ZERO, 0.0f32, 0.0f32); 2]; // ankle, heel lift, how much it stands
        let air = leaps.is_none() && d.z > 0.02 || self.flat > 0.05; let up = leaps.map_or(0.0, |u| ramp(u, 0.0, 0.13) * (1.0 - ramp(u, HANG * 0.70, HANG)));
        for i in 0..2 {
            let ph = (self.phase + 0.5 * i as f32).fract();
            let f = &mut self.feet[i];
            if f.at.distance(d.pos) > 2.2 { f.at = home(i); f.from = f.at; }
            let (mut z, mut pitch) = (0.0, 0.0);
            if ph < duty {
                if !f.stand { f.stand = true; self.step = v > 2.0; }
                let k = ph / duty;
                pitch = ramp(k, 0.45, 1.0) * (0.25 + 0.75 * ramp(v, 0.6, 5.0)) * if along < -0.5 { 0.3 } else { 1.0 };
                if v < 0.35 { pitch *= 0.2; }
            } else {
                if f.stand { f.stand = false; f.from = f.at; }
                let k = (ph - duty) / (1.0 - duty);
                let left = (1.0 - ph) / cadence;
                let to = home(i) + d.vel * (left + duty / cadence * 0.42);
                let e = ramp(k, 0.0, 0.94);
                f.at = f.from.lerp(to, e);
                f.yaw = turn_to(f.yaw, d.yaw, 14.0 * dt);
                let up = (PI * k).sin();
                z = up * (0.05 + 0.13 * r) + 0.30 * r * (PI * (k / 0.72).min(1.0)).sin() * (1.0 - 0.45 * k);
                pitch = lerp(1.0, -0.22, ramp(k, 0.1, 0.92)) * (0.25 + 0.95 * r) + 0.55 * r * (PI * (k * 1.25).min(1.0)).sin();
            }
            // The heel comes up around the ball of the foot, which stays where it was put.
            let q = Quat::from_rotation_z(f.yaw); let toe = (rig.bones[id.toes[i]].at - rig.bones[id.foot[i]].at) * t; let ank = rig.bones[id.foot[i]].at.z * t;
            let mut a = f.at.extend(ank + z) + q * toe - q * Quat::from_rotation_x(pitch) * toe;
            a.z += d.z;
            foot[i] = (a, pitch, if ph < duty { 1.0 } else { 0.0 });
        }
        // --- running --- The legs swing from the hips, the same smooth way every stride. Nothing is pinned to the ground.
        let running = ramp(v, 0.7, 2.4) * if air { 0.0 } else { 1.0 }; let (th, sh_) = (rig.bones[id.thigh[0]].at.distance(rig.bones[id.calf[0]].at) * t, rig.bones[id.calf[0]].at.distance(rig.bones[id.foot[0]].at) * t); let ank0 = rig.bones[id.foot[0]].at.z * t; let lever = rig.bones[id.toes[0]].at.distance(rig.bones[id.foot[0]].at) * t;
        let go = d.vel.normalize_or(fwd); let ahead = go.dot(fwd); let size = lerp(0.66, 1.0, ramp(v, 2.0, 8.2)) * (1.0 - 0.13 * drive - 0.055 * quick) * (1.0 - 0.30 * d.chop) * lerp(0.62, 1.0, ramp(ahead, -0.2, 0.8));
        // His feet land out to the far side of a cut, behind him when he takes off and ahead of him when he stops, so all of him leans, not just his back.
        self.tip += (turn - self.tip) * ease(dt, 0.14); let out = -(side * self.tip.y.tan() * 0.95 + fwd * self.tip.x.tan() * 0.70) * t * r.max(ramp(v, 1.0, 3.0) * 0.7) * (1.0 - up); let low = (1.0 - (1.0 - out.length_squared()).max(0.5).sqrt()) * 0.95;
        /* A foot on the grass goes back exactly as fast as he goes forward, so it stays where it was put. */ let on = (0.86 * (th + sh_) * size * cadence / v.max(1.0)).clamp(0.17, 0.42); let plant = ((0.30 - on) / (TAU * on).sin().max(0.3)).clamp(-0.10, 0.11) * ramp(v, 2.0, 4.0); let mut legs = [(Vec3::ZERO, 0.0f32); 2]; let mut under = f32::MAX;
        for i in 0..2 { let ph = (self.phase + 0.5 * i as f32).fract(); let [h, k, f] = stride(ph + plant * (TAU * ph).sin()); let up_ = ramp(ph, 0.42, 0.66) * (1.0 - ramp(ph, 0.80, 0.98)) * r; let jog = (1.0 - ramp(v, 3.2, 7.0)) * ramp(ph, 0.32, 0.5) * (1.0 - ramp(ph, 0.72, 0.92)); /* High knees or low ones, heels nearly dragging at a jog, knees punched up and forward as he drives off. */ let (h, k) = (h * size + up_ * (0.10 * knees + 0.16 * drive), lerp(0.24, k, size) * (1.0 - 0.34 * jog) + up_ * (0.10 * knees - 0.22 * drive)); /* Backing up or going sideways his foot stays level with the grass, only a little on its toes when it is lifted. */ let f = lerp((k - h).clamp(-0.10, 0.45) * 0.8, f * size, ramp(ahead, 0.0, 0.8)); let s = if i == 0 { 1.0 } else { -1.0 }; let u = leaps.unwrap_or(0.0) / HANG; let (h1, k1, f1) = if self.lead == Some(i) { (lerp(1.25, 0.45, ramp(u, 0.35, 0.95)), lerp(1.75, 0.30, ramp(u, 0.35, 0.95)), 0.45) } else { (lerp(-0.42, -0.20, ramp(u, 0.3, 0.9)), lerp(0.25, 1.35, ramp(u, 0.15, 0.8)), 1.0) }; let (h1, k1, f1) = if d.hop { let g = ramp(u, 0.62, 0.98); if self.lead == Some(i) { (lerp(1.72, 0.50, g), lerp(1.35, 0.25, g), 0.35) } else { (lerp(0.75, -0.10, g), lerp(2.10, 1.10, g), 0.9) } } else { (h1, k1, f1) }; let (h, k, f) = (lerp(h, h1, up), lerp(k, k1, up), lerp(f, f1, up)); let x = h.sin() * th + (h - k).sin() * sh_; let z = -h.cos() * th - (h - k).cos() * sh_; legs[i] = ((go * x + out).extend(z + low) + (side * s * lerp(0.0, -0.045, r) * t).extend(0.0), f); under = under.min(z + low - ank0 - lever * f.clamp(0.0, 1.2).sin() * 0.72); }
        // --- hips ---
        let bob = (2.0 * TAU * self.phase - 0.6).cos();
        let mut h = (lerp(0.992, 0.975, ramp(v, 0.0, 1.5)) - 0.035 * r - self.crouch) * t + bob * (0.012 + 0.022 * r) * if v > 0.35 { 1.0 } else { 0.0 };
        let lead = self.lean + self.jolt.0 * 0.6; let late = self.sway.0 + self.jolt.0; let cut = ramp(self.lean.y.abs(), 0.10, 0.42); h -= 0.055 * cut * t;
        self.ram += (d.ram - self.ram) * ease(dt, 0.10); let ram = self.ram; let bent = self.bend + self.crouch * 0.35 + ram * 0.40; h -= 0.06 * ram * t;
        let hip_turn = -(0.15 + 0.04 * roll) * r * (TAU * self.phase).cos(); let sink = 0.055 * r * (TAU * self.phase + 0.9).cos(); let post = -0.055 * tall_ * r + 0.20 * drive * (1.0 - self.track) * (1.0 - self.open);
        let hips_q = Quat::from_rotation_z(d.yaw + d.spin + hip_turn) * Quat::from_rotation_x(lead.x * 0.55 + bent * 0.62 + post * 0.5) * Quat::from_rotation_y(lead.y * 0.5 + sink);
        // Up in the air between steps, down as each foot takes his weight.
        if running > 0.0 { let hop = 0.045 / (self.kg / 104.0) * r * (2.0 * TAU * (self.phase - 0.40)).cos().max(-0.4); h = lerp(h, -under - (rig.bones[id.thigh[0]].at.z - rig.bones[0].at.z) * t * 0.9 + hop - self.crouch * t, running); h = lerp(h, 0.975 * t, up); }
        let mut at = (d.pos - fwd * bent * 0.16 * t).extend(0.0);
        // Standing legs must be able to touch the ground.
        let hip_off = |i: usize| hips_q * ((rig.bones[id.thigh[i]].at - rig.bones[0].at) * t);
        let (l1, l2) = (rig.bones[id.thigh[0]].at.distance(rig.bones[id.calf[0]].at) * t, rig.bones[id.calf[0]].at.distance(rig.bones[id.foot[0]].at) * t);
        for i in 0..2 { if foot[i].2 > 0.0 && !air && running < 0.5 {
            let a = foot[i].0 - (at + hip_off(i)); let flat = a.truncate().length(); let most = (l1 + l2) * 0.995;
            let top = (most * most - flat * flat).max(0.12).sqrt() + foot[i].0.z - hip_off(i).z; h = h.min(top);
        } }
        self.hips += (h - self.hips) * ease(dt, 0.07); if self.hips > h && running < 0.5 { self.hips = lerp(self.hips, h, 0.55); }
        at.z = self.hips + d.z;
        let mut rot = [Quat::IDENTITY; NB];
        // --- laid out in the air ---
        let lay = Quat::from_axis_angle(vec3(fwd.y, -fwd.x, 0.0).normalize(), self.flat * if d.back { 1.22 } else { -1.42 });
        let hips_q = lay * hips_q;
        rot[id.pelvis] = hips_q;
        // --- back ---
        let face = Quat::from_rotation_z(d.yaw + d.spin);
        self.track += (if d.track { 1.0 } else { 0.0 } - self.track) * ease(dt, 0.09); let twist = self.nod.x.clamp(-1.2, 1.2) * 0.5 * self.track;
        let chest_q = lay * face * Quat::from_rotation_z(twist) * Quat::from_rotation_x(late.x + bent + post) * Quat::from_rotation_y(late.y + ram * 0.34 - sink * 0.7) * Quat::from_rotation_z(-hip_turn * (1.35 + 0.35 * roll) + ram * 0.95);
        for k in 0..3 { rot[id.spine[k]] = hips_q.slerp(chest_q, (k + 1) as f32 / 3.0); }
        // --- throwing takes over the upper body ---
        let want = if d.throw.is_some() { 1.0 } else { 0.0 };
        self.throw += (want - self.throw) * ease(dt, if d.throw.is_some() { 0.10 } else { 0.35 }); if self.throw < 0.01 { self.throw = 0.0; }
        let clip = &rig.throw;
        let n = clip.rot.len() as f32 - 1.0;
        let cf = (d.throw.unwrap_or(9.0) * 60.0 + clip.release as f32).clamp(0.0, n);
        let traced = |b: usize| face * clip.rot[cf as usize][b].slerp(clip.rot[(cf as usize + 1).min(n as usize)][b], cf.fract());
        if self.throw > 0.0 { let w = self.throw; rot[id.pelvis] = rot[id.pelvis].slerp(traced(0), w * 0.85); for k in 0..3 { let b = id.spine[k]; rot[b] = rot[b].slerp(traced(b), w); } }
        // Joints so far, for the arms to hang from.
        let joint = |rot: &[Quat; NB], b: usize| { let mut chain = vec![b]; let mut k = b; while rig.bones[k].up != usize::MAX { k = rig.bones[k].up; chain.push(k); } let mut p = at; for w in chain.windows(2).rev() { p += rot[w[1]] * ((rig.bones[w[0]].at - rig.bones[w[1]].at) * t); } p };
        // --- head ---
        let chest = rot[id.spine[2]];
        let neck = joint(&rot, id.spine[2]) + chest * ((rig.bones[id.neck].at - rig.bones[id.spine[2]].at) * t);
        let mut see = (d.look - neck).normalize_or(fwd.extend(0.0));
        if d.look == Vec3::ZERO { see = fwd.extend(-0.05 - 0.1 * r); }
        self.look = (self.look + (see - self.look) * ease(dt, lerp(0.25, 0.09, self.track))).normalize_or(see);
        // Something passing behind him: he keeps looking over the same shoulder until it is well round the other side.
        let local = (face.inverse() * see).normalize_or(-Vec3::Y); let side = local.x.atan2(-local.y); let side = if side.abs() > 2.2 && side * self.nod.x < 0.0 { side.abs() * self.nod.x.signum() } else { side };
        let most = 1.15 + 0.40 * self.track; let to = Vec2::new(side.clamp(-most, most), local.z.clamp(-0.6, 0.75 + 0.15 * self.track).asin()); self.nod += ((to - self.nod) * ease(dt, lerp(0.25, 0.08, self.track))).clamp_length_max(lerp(6.0, 9.0, self.track) * dt); let (ty, tp) = (self.nod.x, self.nod.y);
        let head = face * Quat::from_rotation_z(ty) * Quat::from_rotation_x(-tp * 0.9);
        let head = if self.flat > 0.0 { lay.slerp(Quat::IDENTITY, 0.45) * head } else { head };
        rot[id.neck] = chest.slerp(head, 0.45) * Quat::from_rotation_x(-0.28); rot[id.head] = chest.slerp(head, 0.92);
        if self.throw > 0.0 { for b in [id.neck, id.head] { rot[b] = rot[b].slerp(traced(b), self.throw * 0.6); } }
        // --- arms ---
        let swing = (TAU * self.phase).cos(); self.idle = if matches!(d.hands, Hands::Free) { self.idle + dt } else { 0.0 };
        for i in 0..2 {
            let s = if i == 0 { 1.0 } else { -1.0 };
            // The shoulder goes with the arm: up when he reaches over his head, forward when he reaches out.
            { let h = self.hand[i]; let l = h.length().max(0.01); let want = Vec2::new(0.50 * ramp(h.z / l, -0.15, 0.95), 0.34 * ramp(-h.y / l, 0.45, 1.0) * ramp(l, 0.30, 0.55)); self.shrug[i] += (want - self.shrug[i]) * ease(dt, 0.08); }
            rot[id.clav[i]] = chest * Quat::from_rotation_y(-s * self.shrug[i].x) * Quat::from_rotation_z(-s * self.shrug[i].y);
            let sh = joint(&rot, id.up[i]);
            let (l1, l2) = (rig.bones[id.up[i]].at.distance(rig.bones[id.low[i]].at) * t, rig.bones[id.low[i]].at.distance(rig.bones[id.hand[i]].at) * t);
            let back = chest.inverse();
            // Swinging opposite the legs, elbows bent more the faster he goes.
            let sw = -s * swing;
            let a = lerp(0.06, -0.22, r) + sw * (0.18 * ramp(v, 0.4, 1.6) + 0.62 * r) * (1.0 + 0.20 * pump + 0.28 * drive); let e = lerp(0.32, 1.62 + 0.12 * tall_, r) + sw * (0.34 + 0.08 * pump) * r;
            let u = vec3(s * lerp(0.20, 0.30, r + d.heft * 0.5), -a.sin(), -a.cos()).normalize(); let w = vec3(s * lerp(0.10, -0.24, r), -(a + e).sin(), -(a + e).cos()).normalize();
            let free = (u * l1 + w * l2, u + vec3(s * 0.15, 0.25, 0.0));
            let mut quick = 0.12; let mut curl = lerp(0.45, 0.85, r);
            let (to, pole) = match d.hands {
                Hands::Free => free,
                Hands::Ready => (vec3(s * -0.02, -0.30, -0.36), vec3(s * 0.8, 0.5, -0.3)),
                Hands::Time => { curl = 0.0; quick = 0.14; if i == 0 { (vec3(0.02, -0.34, 0.10), vec3(0.10, 0.05, -1.0)) } else { (vec3(-0.13, -0.34, 0.27), vec3(-1.0, 0.0, -0.10)) } }
                Hands::Block => { curl = 0.1; quick = 0.16; (vec3(s * -0.045, -0.47, -0.10), vec3(s * 0.75, 0.1, -0.65)) }
                Hands::Hold => { curl = 0.55; (vec3(s * -0.115 - 0.05, -0.27, -0.12), vec3(s * 0.75, 0.1, -0.7)) }
                Hands::Carry | Hands::Show if i == 0 => free,
                Hands::Stiff(p) if i == 0 => { quick = 0.07; curl = 0.05; let out = vec3(0.20, -0.52, -0.02); (p.map_or(out, |p| { let q = back * (p - sh); vec3(q.x, q.y.min(-0.10), q.z).clamp_length_max((l1 + l2) * 0.97) }), vec3(0.6, 0.2, -0.5)) }
                Hands::Carry | Hands::Stiff(_) => { curl = 0.75; (vec3(0.02, -0.235, -0.235), vec3(-0.55, 0.75, -0.35)) }
                Hands::Show => { curl = 0.30; (vec3(0.045, -0.315 - 0.05 * d.heft.max(0.0), -0.365), vec3(-0.75, 0.55, -0.45)) }
                Hands::Tuck(p, w) if i == 0 && w > 0.92 => { let _ = p; quick = 0.16; free }
                Hands::Tuck(p, w) => { quick = 0.06; curl = lerp(0.35, if i == 1 { 0.75 } else { 0.45 }, w); let both = back * (p + chest * vec3(s * 0.085, 0.02, -0.01) - sh); if i == 1 { (both.lerp(vec3(0.02, -0.235, -0.235), w), vec3(-0.8, 0.1, -0.6).lerp(vec3(-0.55, 0.75, -0.35), w)) } else { (both.lerp(vec3(-0.20, -0.30, -0.22), w), vec3(0.8, 0.2, -0.6)) } }
                Hands::Reach(p) => { quick = 0.07; curl = 0.25; let mid = joint(&rot, id.up[1 - i]).lerp(sh, 0.5); let p = mid + (p - mid).clamp_length_max((l1 + l2) * 0.95); let q = back * (p - mid); let up = ramp(q.z, 0.05, 0.40); /* Shoulders don't go round behind him. */ let p = mid + chest * q.with_y(q.y.min(lerp(-0.20, 0.03, up))); (back * (p + chest * vec3(s * 0.082, 0.0, 0.0) - sh), vec3(s * lerp(0.38, 0.75, up), lerp(0.25, -0.1, up), -0.9)) }
                Hands::Wrap(p) => { quick = 0.10; curl = 0.15; let c = d.pos.extend(p.z); let gap = c.distance(p); let into = (p - c).normalize_or(fwd.extend(0.0)); let out = into.cross(Vec3::Z) * -s; let near = 1.0 - ramp(gap, 0.70, 1.25); (back * (p + into * lerp(-0.10, 0.17, near) * t + out * lerp(0.36, 0.05, near) * t - sh), vec3(s * 1.0, 0.1, -0.25)) }
                Hands::Ram => { quick = 0.09; curl = 0.9; if i == 1 { (vec3(0.17, -0.20, -0.22), vec3(-0.9, -0.5, -0.2)) } else { (vec3(-0.03, -0.17, -0.33), vec3(0.8, 0.6, -0.2)) } }
                Hands::Flail(t) => { quick = 0.10; curl = 0.10; let w = t * 10.5 + s * 0.9; (vec3(s * (0.27 + 0.06 * w.cos()), -0.25 - 0.13 * w.cos(), -0.06 + 0.24 * w.sin()), vec3(s * 0.7, 0.5, -0.6)) }
                Hands::One(k, p) if k == i => { quick = 0.12; curl = 0.15; (back * (p - sh), vec3(s * 0.7, 0.1, -0.6)) }
                Hands::One(..) => free,
                Hands::Down => { curl = 0.3; if i == 1 { (back * ((d.pos + fwd * 0.52 * t - side * 0.10).extend(0.09) - sh), vec3(-0.6, 0.7, 0.0)) } else { (vec3(0.02, -0.22, -0.42), vec3(0.8, 0.5, 0.0)) } }
            };
            // The swing itself is not smoothed, or it would lag the legs.
            let k = if matches!(d.hands, Hands::Free) { ease(dt, lerp(0.13, 0.07, ramp(self.idle, 0.0, 0.6))) } else if matches!(d.hands, Hands::Carry | Hands::Show) && i == 0 { ease(dt, 0.07) } else { ease(dt, quick) };
            self.hand[i] += (to - self.hand[i]) * k; self.pole[i] += (pole - self.pole[i]) * k; self.curl[i] += (curl - self.curl[i]) * ease(dt, 0.12);
            // Never through his own chest.
            let mut to = self.hand[i]; let mid = to + vec3(s * 0.176, 0.0, 0.0); let (rx, ry) = (0.21 + 0.10 * d.heft, 0.20 + 0.14 * d.heft);
            if to.z > -0.62 && to.z < 0.05 { let k = ((mid.x / rx).powi(2) + ((mid.y + 0.02) / ry).powi(2)).sqrt(); if k < 1.0 { let push = 1.0 / k.max(0.3); to.y = (mid.y + 0.02) * push - 0.02; to.x = mid.x * push - s * 0.176; } }
            // Nor his elbow or forearm: they swing out until they are clear of his side.
            let mut pole = self.pole[i]; let (mut el, mut end) = reach(sh, l1, l2, sh + chest * to, chest * pole);
            if self.throw < 0.3 { let mut out = 0.0; let base = pole; for _ in 0..16 { let (a, b) = (back * (el - sh), back * (end - sh)); let deep = [0.0, 0.25, 0.5, 0.75].iter().map(|k| { let q = a.lerp(b, *k); if q.z > 0.10 { return 1.0; } (((q.x + s * 0.176) / (rx + 0.015)).powi(2) + ((q.y + 0.02) / (ry + 0.015)).powi(2)).sqrt() }).fold(1.0, f32::min); if deep >= 0.99 { break; } out += 0.10; pole = base + vec3(s * 0.32, -0.12, -0.05) * out; (el, end) = reach(sh, l1, l2, sh + chest * to, chest * pole); } self.push[i] += (out - self.push[i]) * ease(dt, if out > self.push[i] { 0.06 } else { 0.22 }); pole = base + vec3(s * 0.32, -0.12, -0.05) * self.push[i]; (el, end) = reach(sh, l1, l2, sh + chest * to, chest * pole); }
            let (d0, e0) = (rig.bones[id.low[i]].at - rig.bones[id.up[i]].at, rig.bones[id.hand[i]].at - rig.bones[id.low[i]].at);
            let h0 = d0.cross(e0); let hinge = (el - sh).cross(end - el); let hinge = if hinge.length() < 1e-4 { chest * self.pole[i].cross(d0) } else { hinge };
            rot[id.up[i]] = frame(el - sh, hinge) * frame(d0, h0).inverse();
            rot[id.low[i]] = frame(end - el, hinge) * frame(e0, h0).inverse();
            rot[id.hand[i]] = rot[id.low[i]] * match d.hands { Hands::Block => Quat::from_rotation_y(s * -0.9), _ => Quat::IDENTITY };
            // The arm he carries it on rolls over until the palm is up under the ball, half of that in the forearm, and his fingers go up round the point.
            if i == 1 { let w = match d.hands { Hands::Carry | Hands::Stiff(_) => 1.0, Hands::Tuck(_, w) => w, _ => 0.0 }; self.roll += (w - self.roll) * ease(dt, 0.06); if self.roll > 0.01 && !matches!(d.hands, Hands::Show) {
                (rot[id.low[1]], rot[id.hand[1]]) = roll_under(rig, chest, (end - el).normalize_or(-Vec3::Y), rot[id.low[1]], rot[id.hand[1]], self.roll); } }
            // Palm flat on the front of the ball, fingers up across it.
            if matches!(d.hands, Hands::Show) && i == 1 { let (f, n) = rig.palm(1); rot[id.hand[1]] = chest * frame(vec3(0.80, 0.16, 0.58).normalize(), vec3(-0.06, 1.0, -0.12)) * frame(f, n).inverse(); }
            if self.throw > 0.0 { for b in [id.clav[i], id.up[i], id.low[i], id.hand[i]] { rot[b] = rot[b].slerp(traced(b), self.throw); } }
        }
        for &(b, i, k, thumb) in &id.fingers {
            let s = if i == 0 { 1.0 } else { -1.0 };
            let c = self.curl[i] * if thumb { 0.35 } else { [0.15, 0.9, 1.0, 0.8][k.min(3)] };
            let up = rig.bones[b].up;
            rot[b] = rot[up] * Quat::from_rotation_y(s * c);
            if self.throw > 0.0 { rot[b] = rot[b].slerp(traced(b), self.throw); }
        }
        for b in 0..NB { if rig.bones[b].name.starts_with("breast") { rot[b] = chest; } }
        // --- legs ---
        for i in 0..2 {
            let s = if i == 0 { 1.0 } else { -1.0 };
            let hip = joint(&rot, id.thigh[i]);
            let kick = (TAU * self.phase + PI * i as f32).sin() * 0.10;
            let trail = hip + lay * face * vec3(s * 0.04, 0.10 + kick, -0.86) * t;
            let ankle = if air { foot[i].0.lerp(trail, ramp(self.flat, 0.0, 0.6).max(ramp(d.z, 0.0, 0.25) * 0.6)) } else { foot[i].0.lerp(hip + legs[i].0, running) }; let ankle = if running > 0.0 && !air { ankle.with_z(ankle.z.max(ank0 * 0.9)) } else { ankle }; let lift = lerp(foot[i].1, legs[i].1, running);
            let f = Quat::from_rotation_z(self.feet[i].yaw + s * 0.16 * (1.0 - ramp(v, 0.2, 1.5)));
            let pole = if self.flat > 0.3 { lay * face * -Vec3::Y } else { face * vec3(s * (0.02 + 0.75 * (self.crouch - 0.08).max(0.0)), -1.0, 0.15) };
            let (kn, end) = reach(hip, l1, l2, ankle, pole);
            let (d0, e0) = (rig.bones[id.calf[i]].at - rig.bones[id.thigh[i]].at, rig.bones[id.foot[i]].at - rig.bones[id.calf[i]].at);
            let h0 = Vec3::X; let hinge = (kn - hip).cross(end - kn); let hinge = if hinge.length() < 2e-3 { face * Vec3::X } else { hinge.normalize() * hinge.dot(face * Vec3::X).signum() };
            rot[id.thigh[i]] = frame(kn - hip, hinge) * frame(d0, h0).inverse();
            rot[id.calf[i]] = frame(end - kn, hinge) * frame(e0, h0).inverse();
            let f = f.slerp(Quat::from_rotation_z(d.yaw), running); let fq = f * Quat::from_rotation_x(lift);
            // The ankle gives as far as an ankle can. Past that the foot goes with the leg, however he plants it.
            rot[id.foot[i]] = if air { fq.slerp(rot[id.calf[i]] * Quat::from_rotation_x(0.9), self.flat.min(1.0)) } else { fq };
            rot[id.toes[i]] = if ((self.phase + 0.5 * i as f32).fract() < 0.32 || running < 0.5) && foot[i].2 > 0.0 { rot[id.foot[i]] * Quat::from_rotation_x(-lift * 0.85) } else { rot[id.foot[i]] };
        }
        rig.place(at, &rot, t)
    }
    /// Lets the body go, with the speed it had and a knock at one of its parts.
    pub fn fall(&mut self, rig: &Rig, vel: Vec3, hit: Vec3, high: f32, tall: f32, heft: f32) { self.rise = None; self.doll = Some(Doll::new(rig, &self.pose, (self.doll.is_none() && self.flat < 0.3).then_some((&*self.before, self.gap)), vel, hit, high, tall, heft)); if let Some(d) = &mut self.doll { d.body.weigh(self.kg); } }
    /// Starts getting up from wherever he lies.
    /// Straight out of the roll, in a hurry.
    pub fn pop_up(&mut self) { if let Some(d) = &mut self.doll { /* He uses the speed he still has, instead of sliding it off. */ d.wish = false; d.start_up(); d.wish = false; if let Some(u) = &mut d.up { u.pace *= 1.95; } } }
    pub fn get_up(&mut self) { if let Some(d) = &mut self.doll { d.start_up(); } }
    /// The wall stops him while he slides: moved back this far, and no faster outward.
    pub fn keep_in(&mut self, d: Vec2) { if let Some(o) = &mut self.doll { for p in &mut o.p { *p += d.extend(0.0); } o.body.wall(d); } }
    pub fn loose(&self) -> bool { self.doll.is_some() }
    pub fn reset(&mut self, rig: &Rig) { *self = Anim::with(rig, self.gait); }
}

/// A loose body: joints held together by bones, with muscles that keep some of its shape, and arms that try to catch the fall.
/// 0 hips, 1-2 hip joints, 3 chest, 4-5 shoulders, 6 neck, 7 crown, 8-9 elbows, 10-11 hands, 12-13 knees, 14-15 ankles, 16-17 toes.
#[derive(Clone)]
pub struct Doll { /** To get up as soon as he has landed. */ wish: bool, pub p: [Vec3; 18], pub v: [Vec3; 18], rest: Vec<(usize, usize, f32, f32)>, r: [f32; 18], pub body: Box<crate::phys::Body>, /** Already moved along with the others. */ pub moved: bool, /** The last pose before getting up. */ seen: Box<Pose>, gap: f32, pub t: f32, tall: f32, face: Quat, turn: [Quat; 6], left: f32, pub still: f32, /** Arms wrapped around someone: where on him, until when. */ pub grip: Option<f32>, /** Getting up off the ground. */ pub up: Option<Up> }
/// Getting up: from where he lay, over onto his hands and knees, one foot under him, and up.
#[derive(Clone)]
pub struct Up { t: f32, from: [Vec3; 18], roll: bool, /** How long it takes him to get onto his front. */ first: f32, yaw: f32, at: Vec2, left: bool, pace: f32, /** Up off one hand from his back, not over onto his front. */ side: bool, /** Where it all should be now, against where it is. */ p: [Vec3; 18], face: Quat, turn: [Quat; 6], seen: Box<Pose>, want: Box<Pose> }
/// What each part weighs against the others: a trunk is far heavier than a foot, so legs follow the body and not the other way round.
const MASS: [f32; 18] = [5.0, 3.0, 3.0, 5.0, 2.2, 2.2, 1.4, 1.8, 0.9, 0.9, 0.5, 0.5, 2.0, 2.0, 1.0, 1.0, 0.35, 0.35];
/// Moves two parts of one body, the lighter one more.
fn share(p: &mut [Vec3; 18], a: usize, b: usize, x: Vec3) { let k = 2.0 / (MASS[a] + MASS[b]); p[a] += x * (MASS[b] * k); p[b] -= x * (MASS[a] * k); }
/// The body at each stage of getting up, for a man two metres off his mark: left is +x, ahead is -y.
const GETUP: [[[f32; 3]; 18]; 7] = [
    // Flat on his front, hands by his shoulders.
    [[0.0, 0.0, 0.15], [0.09, 0.02, 0.13], [-0.09, 0.02, 0.13], [0.0, -0.34, 0.22], [0.18, -0.44, 0.22], [-0.18, -0.44, 0.22], [0.0, -0.50, 0.26], [0.0, -0.72, 0.32], [0.33, -0.30, 0.18], [-0.33, -0.30, 0.18], [0.25, -0.50, 0.05], [-0.25, -0.50, 0.05], [0.14, 0.40, 0.09], [-0.12, 0.42, 0.09], [0.13, 0.80, 0.10], [-0.12, 0.82, 0.10], [0.13, 0.90, 0.04], [-0.12, 0.92, 0.04]],
    // Hands and knees.
    [[0.0, 0.02, 0.50], [0.09, 0.02, 0.47], [-0.09, 0.02, 0.47], [0.0, -0.32, 0.56], [0.18, -0.42, 0.55], [-0.18, -0.42, 0.55], [0.0, -0.48, 0.60], [0.0, -0.70, 0.60], [0.23, -0.40, 0.30], [-0.23, -0.40, 0.30], [0.21, -0.50, 0.05], [-0.21, -0.50, 0.05], [0.11, 0.0, 0.08], [-0.11, 0.0, 0.08], [0.11, 0.40, 0.09], [-0.11, 0.40, 0.09], [0.11, 0.50, 0.04], [-0.11, 0.50, 0.04]],
    // One foot under him, a hand on that knee.
    [[0.0, 0.02, 0.54], [0.09, 0.0, 0.52], [-0.09, 0.02, 0.50], [0.0, -0.20, 0.84], [0.18, -0.25, 0.94], [-0.18, -0.25, 0.92], [0.0, -0.28, 1.02], [0.0, -0.42, 1.22], [0.27, -0.24, 0.70], [-0.25, -0.30, 0.68], [0.15, -0.42, 0.58], [-0.22, -0.44, 0.48], [0.12, -0.40, 0.50], [-0.11, 0.06, 0.08], [0.12, -0.34, 0.09], [-0.11, 0.46, 0.10], [0.12, -0.48, 0.04], [-0.11, 0.55, 0.04]],
    // Pushing up off it.
    [[0.0, -0.16, 0.74], [0.09, -0.17, 0.71], [-0.09, -0.15, 0.71], [0.0, -0.38, 1.02], [0.18, -0.44, 1.11], [-0.18, -0.44, 1.11], [0.0, -0.48, 1.18], [0.0, -0.62, 1.37], [0.27, -0.38, 0.88], [-0.27, -0.34, 0.88], [0.16, -0.50, 0.66], [-0.22, -0.48, 0.68], [0.12, -0.52, 0.46], [-0.12, -0.36, 0.38], [0.12, -0.34, 0.09], [-0.12, 0.02, 0.15], [0.12, -0.48, 0.04], [-0.12, -0.10, 0.05]],
    // On both feet, still bent.
    [[0.0, -0.24, 0.86], [0.09, -0.25, 0.83], [-0.09, -0.25, 0.83], [0.0, -0.36, 1.19], [0.18, -0.39, 1.29], [-0.18, -0.39, 1.29], [0.0, -0.42, 1.37], [0.0, -0.50, 1.59], [0.27, -0.32, 1.05], [-0.27, -0.32, 1.05], [0.23, -0.47, 0.84], [-0.23, -0.47, 0.84], [0.12, -0.40, 0.49], [-0.12, -0.38, 0.49], [0.12, -0.32, 0.09], [-0.12, -0.22, 0.09], [0.12, -0.46, 0.04], [-0.12, -0.36, 0.04]],
    // Sat up on one hip, a hand behind him on the grass, one foot planted and the other leg folded under.
    [[0.0, 0.05, 0.17], [0.09, 0.03, 0.18], [-0.09, 0.04, 0.14], [-0.07, 0.24, 0.46], [0.10, 0.25, 0.57], [-0.24, 0.32, 0.50], [-0.08, 0.28, 0.62], [-0.07, 0.20, 0.83], [0.29, 0.10, 0.44], [-0.36, 0.38, 0.28], [0.30, -0.14, 0.52], [-0.40, 0.36, 0.05], [0.13, -0.30, 0.40], [-0.24, -0.32, 0.10], [0.13, -0.46, 0.08], [0.06, -0.54, 0.09], [0.13, -0.58, 0.04], [0.13, -0.62, 0.05]],
    // Hips up off the ground, weight on that hand, the folded leg swept back under him.
    [[-0.02, 0.06, 0.44], [0.07, 0.05, 0.45], [-0.11, 0.07, 0.41], [-0.18, 0.03, 0.70], [-0.04, -0.04, 0.85], [-0.34, 0.07, 0.62], [-0.21, -0.02, 0.86], [-0.23, -0.14, 1.04], [0.18, -0.10, 0.66], [-0.43, 0.13, 0.35], [0.22, -0.32, 0.58], [-0.47, 0.14, 0.07], [0.13, -0.34, 0.48], [-0.20, -0.22, 0.22], [0.13, -0.40, 0.09], [-0.14, 0.12, 0.11], [0.13, -0.53, 0.04], [-0.14, 0.02, 0.04]],
];
const LIMBS: [(usize, usize, usize); 4] = [(4, 8, 10), (5, 9, 11), (1, 12, 14), (2, 13, 15)];
impl Up { /// The stages he goes through.
    fn steps(&self) -> &'static [usize] { if self.side { &[5, 6, 3, 4] } else { &[0, 1, 2, 3, 4] } } }
impl Doll {
    fn points(rig: &Rig, p: &Pose, tall: f32) -> [Vec3; 18] {
        let i = &rig.id; let a = |b: usize| p.at[b];
        let up = p.rot[i.head] * vec3(0.0, -0.03, 0.17) * tall;
        let toe = |k: usize| a(i.toes[k]) + p.rot[i.toes[k]] * rig.bones[i.toes[k]].tip * 0.6 * tall;
        [a(0), a(i.thigh[0]), a(i.thigh[1]), a(i.spine[2]), a(i.up[0]), a(i.up[1]), a(i.neck), a(i.head) + up, a(i.low[0]), a(i.low[1]), a(i.hand[0]), a(i.hand[1]), a(i.calf[0]), a(i.calf[1]), a(i.foot[0]), a(i.foot[1]), toe(0), toe(1)]
    }
    fn new(rig: &Rig, pose: &Pose, old: Option<(&Pose, f32)>, vel: Vec3, hit: Vec3, high: f32, tall: f32, heft: f32) -> Doll {
        let p = Self::points(rig, pose, tall);
        let flat = rig.place(rig.bones[0].at, &[Quat::IDENTITY; NB], tall); let q = Self::points(rig, &flat, tall);
        let mut rest = vec![];
        for (a, b, k) in [(0, 1, 1.0), (0, 2, 1.0), (1, 2, 1.0), (4, 5, 1.0), (4, 6, 1.0), (5, 6, 1.0), (3, 4, 1.0), (3, 5, 1.0), (3, 6, 1.0), (0, 3, 1.0), (1, 3, 0.45), (2, 3, 0.45), (1, 4, 0.10), (2, 5, 0.10), (1, 5, 0.10), (2, 4, 0.10), (6, 7, 1.0), (4, 7, 0.18), (5, 7, 0.18), (3, 7, 0.10),
            (4, 8, 1.0), (8, 10, 1.0), (5, 9, 1.0), (9, 11, 1.0), (1, 12, 1.0), (12, 14, 1.0), (2, 13, 1.0), (13, 15, 1.0), (14, 16, 1.0), (15, 17, 1.0), (12, 16, 0.35), (13, 17, 0.35)] { rest.push((a, b, q[a].distance(q[b]), k)); }
        let face = pose.rot[rig.id.pelvis];
        let g = 1.0 + 0.45 * heft;
        let mut r = [0.10; 18]; for (i, x) in [(0, 0.135 * g), (3, 0.145 * g), (4, 0.105), (5, 0.105), (6, 0.09), (7, 0.115), (8, 0.06), (9, 0.06), (10, 0.055), (11, 0.055), (12, 0.075), (13, 0.075), (14, 0.06), (15, 0.06), (16, 0.035), (17, 0.035)] { r[i] = x * tall; }
        let i = &rig.id; let body = Box::new(crate::phys::Body::new(rig, pose, old, vel, hit, high, tall, heft));
        Doll { wish: false, p, v: [vel; 18], rest, r, body, moved: false, seen: Box::new(pose.clone()), gap: 1.0 / 60.0, t: 0.0, tall, face, turn: [pose.rot[i.up[0]], pose.rot[i.up[1]], pose.rot[i.thigh[0]], pose.rot[i.thigh[1]], pose.rot[i.spine[2]], pose.rot[i.head]], left: 0.0, still: 0.0, grip: None, up: None }
    }
    pub fn mid(&self) -> Vec3 { (self.p[0] + self.p[3]) * 0.5 }
    fn body(&self, a: Vec3, b: Vec3, up: Vec3) -> Quat { let x = (a - b).normalize_or(Vec3::X); let z = (up - x * up.dot(x)).normalize_or(Vec3::Z); Quat::from_mat3(&Mat3::from_cols(x, z.cross(x), z)) }
    /// On his own, with nobody else about. In a game they all move together, in `together`.
    fn tick(&mut self, rig: &Rig, dt: f32) {
        self.gap = dt; if self.up.is_some() { self.left += dt; const H: f32 = 1.0 / 180.0; while self.left >= H { self.left -= H; self.swap(); self.rising(H); self.swap(); }
            self.swap(); let old = self.up.as_ref().unwrap().want.clone(); let to = self.plan(rig, &old); self.swap(); self.body.aim_at(rig, &to, dt); *self.up.as_mut().unwrap().want = to; }
        if !std::mem::take(&mut self.moved) { crate::phys::run(std::slice::from_mut(&mut *self.body), 1, &[], dt); }
        self.follow(rig, dt);
    }
    /// Trades places between where he is and where he should be.
    fn swap(&mut self) { if let Some(u) = &mut self.up { std::mem::swap(&mut u.p, &mut self.p); std::mem::swap(&mut u.face, &mut self.face); std::mem::swap(&mut u.turn, &mut self.turn); std::mem::swap(&mut u.seen, &mut self.seen); } }
    /// Reads off where everything is from the solid parts.
    fn follow(&mut self, rig: &Rig, dt: f32) {
        let was = self.p; let seen = self.body.pose(rig); self.p = Self::points(rig, &seen, self.tall); if self.t > 0.0 && dt > 0.0 { for i in 0..18 { self.v[i] = (self.p[i] - was[i]) / dt; } } self.t += dt; self.face = seen.rot[0];
        let i = &rig.id; self.turn = [seen.rot[i.up[0]], seen.rot[i.up[1]], seen.rot[i.thigh[0]], seen.rot[i.thigh[1]], seen.rot[i.spine[2]], seen.rot[i.head]]; self.seen = Box::new(seen);
        let fast = self.v.iter().map(|v| v.length()).fold(0.0, f32::max); if fast < 0.7 || (self.t > 1.5 && self.p[0].z < 0.55) { self.still += dt; } else { self.still = 0.0; } if self.up.is_some() { self.still = 0.0; }
    }
    /// Speeds or slows all of him toward this.
    pub fn nudge(&mut self, v: Vec3, k: f32) { self.body.nudge(v, k); }
    /// Starts getting up from however he lies.
    pub fn start_up(&mut self) {
        if self.up.is_some() || self.body.limp() { return; } /* Nobody gets up out of the air. He lands first. */ let falls = self.p[0].z > 0.34 * self.tall && self.v[0].z < -0.6 || self.body.flying() || self.wish && self.v[0].length() > 1.4; self.wish = falls && self.t < 6.0; if self.wish { return; } let head = (self.p[6] - self.p[0]).truncate().normalize_or(Vec2::Y); let front = self.body(self.p[4], self.p[5], self.p[6] - self.p[3]) * -Vec3::Y;
        let n = (self.p[0].x * 37.0 + self.p[7].y * 91.0).sin(); let (roll, side) = (front.z > -0.45, front.z > -0.10); let yaw = yaw_of(if side { -head } else { head }); let first0 = if side { 5 } else { 0 }; let far = { let c = self.p[0].truncate().extend(0.0); (0..18).map(|i| { let v = Vec3::from_array(GETUP[first0][i]); self.p[i].distance(c + Quat::from_rotation_z(yaw) * (v * self.tall)) }).fold(0.0, f32::max) }; let first = if roll { 1.0f32 } else { 0.70 }.max(far * if roll { 0.90 } else { 0.65 }).min(1.0); let first = if side { first.min(0.85) } else { first };
        self.up = Some(Up { t: 0.0, from: self.p, roll, first, yaw, at: self.p[0].truncate(), side, p: self.p, face: self.face, turn: self.turn, seen: self.seen.clone(), want: self.seen.clone(), left: if side && self.body.tuck { false } else { n > 0.0 }, pace: 1.0 + 0.16 * (n * 57.0).sin() }); self.grip = None;
    }
    fn rising(&mut self, h: f32) {
        let mut u = self.up.take().unwrap(); /* He waits for his weight to catch up. */ u.t += h * u.pace * (1.50 - self.body.lag / 0.20).clamp(0.82, 1.0); let turn = Quat::from_rotation_z(u.yaw); let m = if u.left { 1.0 } else { -1.0 };
        let key = |k: usize| -> [Vec3; 18] { let mut q = GETUP[k].map(|v| Vec3::from_array(v)); if m < 0.0 { for v in &mut q { v.x = -v.x; } for (a, b) in [(1, 2), (4, 5), (8, 9), (10, 11), (12, 13), (14, 15), (16, 17)] { q.swap(a, b); } } q.map(|v| u.at.extend(0.0) + turn * (v * self.tall)) };
        let r = u.first; let n = u.steps(); let at: &[f32] = if u.side { &[0.0, r, r + 0.36, r + 0.68, r + 0.94] } else { &[0.0, r, r + 0.40, r + 0.82, r + 1.22, r + 1.50] };
        let k = (0..n.len()).rev().find(|k| at[*k] <= u.t).unwrap_or(0); let f = ((u.t - at[k]) / (at[k + 1] - at[k])).clamp(0.0, 1.0); let e = f * f * (3.0 - 2.0 * f);
        let mut p: [Vec3; 18] = if k == 0 { let b = key(n[0]); // Over onto his front, turning about his own length.
            let (qa, qb) = (self.frame(&u.from), self.frame(&b)); let mut qb2 = qb; if qa.dot(qb2) < 0.0 { qb2 = -qb2; } let q = qa.slerp(qb2, e); let c = u.from[0].lerp(b[0], e) + Vec3::Z * (0.10 * (e * PI).sin() * if u.roll && !u.side { 1.0 } else { 0.2 }); std::array::from_fn(|i| c + q * (qa.inverse() * (u.from[i] - u.from[0])).lerp(qb.inverse() * (b[i] - b[0]), e)) }
            else { let (a, b) = (key(n[k - 1]), key(n[k])); std::array::from_fn(|i| { let v = a[i].lerp(b[i], e); // A foot brought forward is lifted, not dragged.
                let lift = if (14..18).contains(&i) { (a[i] - b[i]).truncate().length() * 0.22 } else { 0.0 }; v + Vec3::Z * lift * (f * PI).sin() }) };
        for _ in 0..10 { for &(a, b, l, k) in &self.rest { if k < 0.9 { continue; } let d = p[b] - p[a]; let n = d.length().max(1e-5); share(&mut p, a, b, d * ((n - l) / n * 0.5)); } for i in 0..18 { p[i].z = p[i].z.max(self.r[i] * 0.8); } }
        self.p = p; self.face = self.body(p[1], p[2], p[3] - p[0]); self.up = Some(u); self.still = 0.0;
    }
    /// Gives someone else getting up beside him room.
    pub fn make_room(&mut self, d: Vec2) { if let Some(u) = &mut self.up { u.at += d; for p in &mut u.from { *p += d.extend(0.0); } for p in &mut self.p { *p += d.extend(0.0); } } }
    fn frame(&self, p: &[Vec3; 18]) -> Quat { self.body(p[4] + p[1], p[5] + p[2], p[6] - p[0]) }
    /// Where he stands and which way he faces, once he is up.
    fn risen(&self) -> Option<(Vec2, f32)> { let u = self.up.as_ref()?; let r = u.first; (u.t >= r + if u.side { 0.92 } else { 1.22 + 0.27 }).then(|| (((self.p[14] + self.p[15]) * 0.5).truncate(), u.yaw)) }
    fn pose(&mut self, rig: &Rig, _: &Pose) -> Pose { let p = (*self.seen).clone(); if self.up.is_some() { self.clear(rig, p) } else { p } }
    /// The pose his muscles should be taking him to at this point of getting up.
    fn plan(&mut self, rig: &Rig, old: &Pose) -> Pose {
        let Some(u) = &self.up else { return (*self.seen).clone() }; let k = ramp(u.t, 0.0, u.first * 0.75); let p = self.bent(rig, old); let mut p = if k < 1.0 { self.seen.mix(&p, k, rig, self.tall) } else { p };
        // Nobody whips an arm round faster than this just to get up.
        for b in 0..NB { let a = old.rot[b].angle_between(p.rot[b]); let most = 8.0 * self.gap; if a > most { p.rot[b] = old.rot[b].slerp(p.rot[b], most / a); } } let mut p = rig.place(p.at[0], &p.rot, self.tall);
        self.clear(rig, p)
    }
    /// Nothing sinks into the turf.
    fn clear(&self, rig: &Rig, mut p: Pose) -> Pose {
        // Elbows, then fingertips, stay on top of the grass.
        for i in 0..2 { for top in [rig.id.up[i], rig.id.low[i]] { let under = |b: usize| { let mut k = b; while k != usize::MAX { if k == top { return true; } k = rig.bones[k].up; } false }; let l: Vec<usize> = (0..NB).filter(|b| under(*b)).collect(); let tips: Vec<usize> = if top == rig.id.up[i] { vec![rig.id.low[i]] } else { l.iter().copied().filter(|b| *b != top).collect() };
            for _ in 0..2 { let Some(b) = tips.iter().copied().min_by(|a, b| p.at[*a].z.total_cmp(&p.at[*b].z)) else { break }; let deep = 0.012 - p.at[b].z; if deep <= 0.0 { break; } let d = p.at[b] - p.at[top]; let far = d.length().max(0.05); let a = ((d.z + deep) / far).clamp(-1.0, 1.0).asin() - (d.z / far).clamp(-1.0, 1.0).asin(); let q = Quat::from_axis_angle(d.cross(Vec3::Z).normalize_or(Vec3::X), a); for k in &l { p.rot[*k] = q * p.rot[*k]; } p = rig.place(p.at[0], &p.rot, self.tall); } } }
        // So do feet.
        for i in 0..2 { let top = rig.id.thigh[i]; let leg = |b: usize| { let mut k = b; while k != usize::MAX { if k == top { return true; } k = rig.bones[k].up; } false }; let l: Vec<usize> = (0..NB).filter(|b| leg(*b)).collect();
            for _ in 0..2 { let b = l.iter().copied().min_by(|a, b| p.at[*a].z.total_cmp(&p.at[*b].z)).unwrap(); let deep = 0.012 - p.at[b].z; if deep <= 0.0 || b == top { break; } let d = p.at[b] - p.at[top]; let far = d.length().max(0.05); let a = ((d.z + deep) / far).clamp(-1.0, 1.0).asin() - (d.z / far).clamp(-1.0, 1.0).asin(); let q = Quat::from_axis_angle(d.cross(Vec3::Z).normalize_or(Vec3::X), a); for k in &l { p.rot[*k] = q * p.rot[*k]; } p = rig.place(p.at[0], &p.rot, self.tall); } } p
    }
    fn bent(&mut self, rig: &Rig, old: &Pose) -> Pose {
        let id = &rig.id; let mut rot = old.rot; let p = &self.p; let q0 = |i: usize| rig.bones[i].at;
        let chest = self.body(p[4], p[5], p[6] - p[3]);
        rot[0] = self.face;
        for k in 0..3 { rot[id.spine[k]] = self.face.slerp(chest, (k + 1) as f32 / 3.0); }
        let up0 = (q0(id.head) + vec3(0.0, -0.03, 0.17) - q0(id.neck)).normalize();
        let hd = Quat::from_rotation_arc((chest * up0).normalize(), (p[7] - p[6]).normalize_or(Vec3::Z)) * chest;
        self.turn[5] = self.turn[5].slerp(hd, 0.6); rot[id.neck] = chest.slerp(self.turn[5], 0.5); rot[id.head] = self.turn[5];
        for (k, &(a, m, e)) in LIMBS.iter().enumerate() {
            let i = k % 2; let leg = k > 1;
            let (b0, b1, b2) = if leg { (id.thigh[i], id.calf[i], id.foot[i]) } else { (id.up[i], id.low[i], id.hand[i]) };
            let (d0, e0) = (q0(b1) - q0(b0), q0(b2) - q0(b1)); let h0 = if leg { Vec3::X } else { d0.cross(e0).normalize() };
            let (d1, e1) = (p[m] - p[a], p[e] - p[m]);
            // Which way it hinges is only clear when it is bent.
            let old_h = self.turn[k] * h0; let c = d1.normalize_or(Vec3::Z).cross(e1.normalize_or(Vec3::Z)); let side = if leg { self.face * Vec3::X } else { old_h };
            let c = if c.dot(side) < 0.0 && leg { -c } else { c };
            let h = (old_h * 0.25 + side * 0.05 + c * 1.2).normalize_or(side);
            rot[b0] = frame(d1, h) * frame(d0, h0).inverse(); self.turn[k] = rot[b0];
            rot[b1] = frame(e1, h) * frame(e0, h0).inverse();
            if !leg { rot[id.clav[i]] = chest; rot[b2] = rot[b1]; // A hand lies flat on the grass, not into it.
                let e2 = e1.normalize_or(Vec3::X); if p[e].z < 0.24 && e2.z < -0.05 { let k = ramp(0.24 - p[e].z, 0.0, 0.10); let flat = e2.with_z(e2.z * (1.0 - k)).normalize_or(self.face * -Vec3::Y); rot[b2] = Quat::from_rotation_arc(e2, flat) * rot[b1]; } } else {
                let t = p[14 + i + 2] - p[14 + i]; let t0 = q0(id.toes[i]) + rig.bones[id.toes[i]].tip * 0.6 - q0(b2);
                rot[b2] = Quat::from_rotation_arc((rot[b1] * t0).normalize_or(Vec3::X), t.normalize_or(Vec3::X)) * rot[b1]; rot[id.toes[i]] = rot[b2];
            }
        }
        for &(b, i, k, thumb) in &id.fingers { let s = if i == 0 { 1.0 } else { -1.0 }; rot[b] = rot[rig.bones[b].up] * Quat::from_rotation_y(s * if thumb { 0.2 } else { if self.p[10 + i].z < 0.20 { 0.0 } else { [0.1, 0.5, 0.5, 0.4][k.min(3)] } }); }
        for b in 0..NB { if rig.bones[b].name.starts_with("breast") { rot[b] = chest; } }
        rig.place(p[0], &rot, self.tall)
    }
}
#[derive(Clone, Copy, PartialEq, Debug, serde::Serialize, serde::Deserialize)]
pub enum Tackle { /** Arms round the waist, driving through. */ Wrap, /** Arms round the waist from the side or behind, then his own weight dropped behind the legs. */ HipDrop, /** Pulled down by the shoulders from behind. */ Drag, /** Both feet, diving. */ Ankle, /** A shoulder and no arms. */ Stick, /** Low into the thighs, up off the ground over the shoulder, a few steps, and down. */ Lift, /** Locked round the waist, up, and back over his own head. */ Suplex, /** Up off his feet and round over the hip, onto his back. */ Toss, /** A shoulder through the thighs, no arms: his legs go one way and he goes the other. */ Chop, /** Both arms round the legs, then rolling with them. */ Roll, /** A fistful of shirt at the shoulder, and slung round and down. */ Swing, /** One arm round him, the other hand pulling at the ball. */ Rip }
impl Tackle {
    /// Ends with the man picked up and put down.
    pub fn lifts(self) -> bool { matches!(self, Tackle::Lift | Tackle::Suplex | Tackle::Toss) }
    /// Thrown over him rather than driven down in front of him.
    pub fn throws(self) -> bool { matches!(self, Tackle::Suplex | Tackle::Toss) }
    /// How long he is carried, and how long the way down takes.
    pub fn beats(self) -> (f32, f32) { match self { Tackle::Suplex => (0.58, 0.40), Tackle::Toss => (0.58, 0.38), _ => (0.70, 0.30) } }
}
#[cfg(test)] mod palms_in { use super::*;
    /// A palm is on the side its fingers close toward, and a knee and an ankle fold the way a man's do.
    #[test] fn hands_close_inward() { let rig = Rig::load(); for i in 0..2 { let (_, n) = rig.palm(i); for f in ["middle", "index", "ring"] { let at = |k: &str| { let s = if i == 0 { "L" } else { "R" }; rig.bones.iter().find(|b| b.name.starts_with(&format!("{f}{k}")) && b.name.ends_with(s)).unwrap().at }; let (a, b) = ((at("01") - rig.bones[rig.id.hand[i]].at).normalize(), (at("03") - at("02")).normalize()); assert!((b - a).dot(n) > 0.05, "{f} {i} bends backwards"); } } }
}
