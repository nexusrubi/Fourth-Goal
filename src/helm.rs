//! More helmets: other shells laid over the sculpted one, and other facemasks, all made from its own shape when the game starts.
use crate::body::Rig;
use glam::{vec2, vec3, Vec2, Vec3};
use std::f32::consts::{PI, TAU};
pub const SHELLS: [&str; 7] = ["Flow 7", "Speed Flexx", "Zero Two", "Axis", "Throwback", "Flow 7 Pro", "Blade"];
pub const MASKS: [&str; 8] = ["Open", "Cage", "Bull", "Shark", "Hawk", "Two bar", "Razor", "Trench"];
/// Corners as the players' own are, and where in the list of triangles each shell and each mask lies: first, how many.
pub struct Helms { pub verts: Vec<u8>, pub index: Vec<u32>, /** Close up, then from further off. */ pub shells: [[(i32, i32); 2]; 7], pub masks: [[(i32, i32); 2]; 8] }
const M: Vec3 = vec3(0.0, -0.055, 1.835);
const G: usize = 84; const WIDE: f32 = 1.98;
fn smooth(a: f32, b: f32, x: f32) -> f32 { let t = ((x - a) / (b - a)).clamp(0.0, 1.0); t * t * (3.0 - 2.0 * t) }
/// From the middle of the head outward: straight up at the center, `WIDE` from it at the rim.
fn dir(s: Vec2) -> Vec3 { let r = s.length(); let a = r * WIDE; let k = if r > 1e-5 { a.sin() / r } else { WIDE }; vec3(s.x * k, s.y * k, a.cos()) }
/// How far out the sculpted shell is that way, with its slots closed over, and how far inside its edge that is, 0 to 1.
fn reach(rig: &Rig) -> (Vec<f32>, Vec<f32>) {
    let l = &rig.lods[0]; let at = |i: u16| { let v = &l.verts[i as usize * 32..]; std::array::from_fn::<f32, 3, _>(|j| f32::from_le_bytes(v[j * 4..j * 4 + 4].try_into().unwrap())) };
    let tris: Vec<[Vec3; 3]> = l.runs.iter().filter(|r| r.0 == 15).flat_map(|r| l.index[r.1 as usize..(r.1 + r.2) as usize].chunks_exact(3)).map(|t| [0, 1, 2].map(|i| Vec3::from(at(t[i])) - M)).collect();
    let mut f = vec![0.0f32; G * G]; for (n, f) in f.iter_mut().enumerate() { let s = vec2((n % G) as f32, (n / G) as f32) / (G - 1) as f32 * 2.2 - 1.1; let d = dir(s); for t in &tris { let (a, b) = (t[1] - t[0], t[2] - t[0]); let p = d.cross(b); let e = a.dot(p); if e.abs() < 1e-9 { continue; } let q = -t[0]; let u = q.dot(p) / e; if !(0.0..=1.0).contains(&u) { continue; } let r = q.cross(a); let v = d.dot(r) / e; if v < 0.0 || u + v > 1.0 { continue; } let x = b.dot(r) / e; if x > *f { *f = x; } } }
    // Where there is shell at all: slots are closed by growing it and shrinking it back a little further.
    let grow = |o: &[bool], k: i32, on: bool| -> Vec<bool> { (0..G * G).map(|n| { let (x, y) = ((n % G) as i32, (n / G) as i32); let mut any = false; for i in -k..=k { for j in -k..=k { let (a, b) = (x + i, y + j); if i * i + j * j <= k * k && a >= 0 && b >= 0 && a < G as i32 && b < G as i32 && o[b as usize * G + a as usize] == on { any = true; } } } if any { on } else { !on } }).collect() };
    let there = grow(&grow(&f.iter().map(|x| *x > 0.05).collect::<Vec<_>>(), 3, true), 4, false); let mut edge: Vec<f32> = there.iter().map(|x| *x as u8 as f32).collect();
    // Holes fill from their neighbors, dips are lifted to what lies round them, then all of it is smoothed.
    for _ in 0..40 { let o = f.clone(); let mut left = false; for y in 0..G { for x in 0..G { if o[y * G + x] < 0.05 { let mut s = (0.0, 0.0); for (i, j) in [(0i32, 1i32), (1, 0), (0, -1), (-1, 0)] { let (a, b) = (x as i32 + i, y as i32 + j); if a >= 0 && b >= 0 && a < G as i32 && b < G as i32 { let v = o[b as usize * G + a as usize]; if v > 0.05 { s.0 += v; s.1 += 1.0; } } } if s.1 > 0.0 { f[y * G + x] = s.0 / s.1; } else { left = true; } } } } if !left { break; } }
    let near = |o: &[f32], x: usize, y: usize, k: i32| -> Vec<f32> { let mut v = vec![]; for i in -k..=k { for j in -k..=k { v.push(o[(y as i32 + j).clamp(0, G as i32 - 1) as usize * G + (x as i32 + i).clamp(0, G as i32 - 1) as usize]); } } v };
    let o = f.clone(); for y in 0..G { for x in 0..G { let mut v = near(&o, x, y, 3); v.sort_by(f32::total_cmp); f[y * G + x] = v[44]; } }
    for _ in 0..4 { let o = f.clone(); for y in 0..G { for x in 0..G { let v = near(&o, x, y, 2); f[y * G + x] = v.iter().sum::<f32>() / 25.0; } } }
    for _ in 0..2 { let o = edge.clone(); for y in 0..G { for x in 0..G { let v = near(&o, x, y, 1); edge[y * G + x] = v.iter().sum::<f32>() / 9.0; } } }
    (f, edge)
}
fn look(f: &[f32], s: Vec2) -> f32 { let q = (s + 1.1) / 2.2 * (G - 1) as f32; let (x, y) = (q.x.clamp(0.0, G as f32 - 1.01), q.y.clamp(0.0, G as f32 - 1.01)); let (i, j) = (x as usize, y as usize); let (u, v) = (smooth(0.0, 1.0, x.fract()) * 0.3 + x.fract() * 0.7, smooth(0.0, 1.0, y.fract()) * 0.3 + y.fract() * 0.7); let g = |a: usize, b: usize| f[(j + b) * G + i + a]; (g(0, 0) * (1.0 - u) + g(1, 0) * u) * (1.0 - v) + (g(0, 1) * (1.0 - u) + g(1, 1) * u) * v }
/// How far out each shell stands at a place on it, in metres. The vents and seams are drawn on: see `shell` in gfx. `a` runs from 0 at the crown to the brow in front, negative to the back; `l` is out to the side.
fn shape(kind: usize, l: f32, a: f32) -> f32 {
    let long = smooth(0.135, 0.095, a) * smooth(-0.215, -0.15, a); let ridge = |c: f32, w: f32| 1.0 - smooth(w * 0.35, w, (l - c).abs());
    match kind {
        1 => { let c = 0.047 + 0.014 * smooth(0.05, -0.12, a); 0.0032 * ridge(c, 0.015) * long - 0.0012 * (1.0 - smooth(0.024, 0.040, l)) * long }
        2 => 0.0008 + 0.0008 * (l / 0.033 * PI).cos() * long * smooth(0.115, 0.095, l),
        3 => 0.0006 + 0.0014 * smooth(0.112, 0.104, l),
        4 => 0.0,
        5 => { let c = 0.036 + 0.030 * smooth(0.06, -0.10, a); 0.0024 * smooth(c + 0.004, c - 0.003, l) * long + 0.0016 * ridge(0.092, 0.012) * long }
        _ => { let c = 0.060 - 0.022 * smooth(0.02, 0.12, a); 0.0040 * ridge(c, 0.012) * long - 0.0014 * ridge(c + 0.021, 0.013) * long } }
}
fn put(v: &mut Vec<u8>, p: Vec3, n: Vec3, part: u8, uv: [f32; 2], head: u8) { for x in p.to_array() { v.extend(x.to_le_bytes()); } for x in n.to_array() { v.push((x.clamp(-1.0, 1.0) * 127.0) as i8 as u8); } v.push(part); for x in uv { v.extend(((x.clamp(0.0, 1.0) * 65535.0) as u16).to_le_bytes()); } v.extend([head, 0, 0, 0, 255, 0, 0, 0]); v.extend([255; 4]); }
/// Where the bars run: how far forward the cage is at a place across and up.
fn cage(x: f32, z: f32) -> Vec3 { let l = [0.244f32, 0.244, 0.240, 0.234, 0.220, 0.193, 0.160, 0.135]; let q = (x.abs() / 0.02).min(6.99); let i = q as usize; let y = l[i] + (l[i + 1] - l[i]) * q.fract(); let d = (z - 1.785) / 0.085; vec3(x, -y + 0.019 * d * d, z) }
fn bar(o: &mut Helms, pts: &[Vec3], r: f32, head: u8, n: usize) { let b = (o.verts.len() / 32) as u32; #[allow(non_snake_case)] let N = n; for (i, p) in pts.iter().enumerate() { let d = (pts[(i + 1).min(pts.len() - 1)] - pts[i.saturating_sub(1)]).normalize_or(Vec3::X); let u = d.cross(Vec3::Y).try_normalize().unwrap_or(Vec3::Z); let w = u.cross(d); for k in 0..N { let a = k as f32 / N as f32 * TAU; let n = u * a.cos() + w * a.sin(); put(&mut o.verts, *p + n * r, n, 16, [0.0; 2], head); } } for i in 0..pts.len() as u32 - 1 { for k in 0..N as u32 { let (a, c) = (b + i * N as u32 + k, b + i * N as u32 + (k + 1) % N as u32); let (e, f) = (a + N as u32, c + N as u32); o.index.extend([a, c, f, a, f, e, a, f, c, a, e, f]); } } }
pub fn make(rig: &Rig) -> Helms {
    let (f, edge) = reach(rig); let head = rig.id.head as u8; let mut o = Helms { verts: vec![], index: vec![], shells: [[(0, 0); 2]; 7], masks: [[(0, 0); 2]; 8] };
    for far in 0..2 { let k = [96usize, 34][far]; let s_of = |i: usize, j: usize| vec2(i as f32, j as f32) / (k - 1) as f32 * 2.0 - 1.0;
    for kind in 1..7 { let from = o.index.len(); let b = (o.verts.len() / 32) as u32;
        let g: Vec<(Vec3, [f32; 2], bool)> = (0..k * k).map(|n| { let s = s_of(n % k, n / k); let d = dir(s); let r = look(&f, s); let p = M + d * r; let y = p.y - M.y; let up = p.z - M.z; let a = -(y.atan2(up)) * 0.142; let l = p.x.abs().atan2(y.hypot(up)) * 0.140;
            // Its edge: above the brow in front, over the ears, low behind. There it dives under the old shell.
            let low = 1.803 - 0.012 * smooth(0.0, 0.10, y); let rim = smooth(low - 0.002, low + 0.0055, p.z) * smooth(0.45, 0.95, look(&edge, s)); (M + d * (r + (shape(kind, l, a) + 0.0003) * rim - 0.011 * (1.0 - rim)), [l / 0.25, a / 0.7 + 0.5], p.z > low - 0.010 && look(&edge, s) > 0.42) }).collect();
        for n in 0..k * k { let (i, j) = (n % k, n / k); let at = |i: usize, j: usize| g[j * k + i].0; let u = at((i + 1).min(k - 1), j) - at(i.saturating_sub(1), j); let v = at(i, (j + 1).min(k - 1)) - at(i, j.saturating_sub(1)); let mut nn = u.cross(v).normalize_or(Vec3::Z); if nn.dot(g[n].0 - M) < 0.0 { nn = -nn; } put(&mut o.verts, g[n].0, nn, 15, g[n].1, head); }
        for j in 0..k - 1 { for i in 0..k - 1 { let q = [j * k + i, j * k + i + 1, (j + 1) * k + i + 1, (j + 1) * k + i]; if q.iter().any(|x| !g[*x].2) { continue; } let q = q.map(|x| b + x as u32); o.index.extend([q[0], q[1], q[2], q[0], q[2], q[3]]); } }
        o.shells[kind][far] = (from as i32, (o.index.len() - from) as i32);
    } }
    let across = |z: f32, w: f32, sag: f32| (0..=20).map(|i| { let x = (i as f32 / 10.0 - 1.0) * w; cage(x, z - sag * (1.0 - (x / w).powi(2))) }).collect::<Vec<_>>(); let up = |x0: f32, x1: f32, a: f32, b: f32| (0..=8).map(|i| { let k = i as f32 / 8.0; cage(x0 + (x1 - x0) * k, a + (b - a) * k) }).collect::<Vec<_>>();
    for far in 0..2 { for m in 1..8 { let from = o.index.len(); let r = 0.0033; let mut l: Vec<Vec<Vec3>> = match m {
        1 => vec![across(1.738, 0.086, 0.004), up(0.028, 0.026, 1.781, 1.700)],
        2 => vec![across(1.738, 0.086, 0.004), across(1.812, 0.112, 0.0), up(0.030, 0.026, 1.843, 1.700), up(0.066, 0.058, 1.812, 1.738)],
        3 => vec![up(0.0, 0.0, 1.781, 1.698), up(0.052, 0.020, 1.781, 1.702), across(1.738, 0.086, 0.004)],
        4 => vec![up(0.0, 0.0, 1.843, 1.781), up(0.078, 0.036, 1.843, 1.781), up(0.038, 0.032, 1.781, 1.700)],
        6 => vec![up(0.0, 0.034, 1.700, 1.781), up(0.034, 0.074, 1.700, 1.781), across(1.738, 0.086, 0.010), up(0.070, 0.058, 1.843, 1.781)],
        7 => vec![across(1.752, 0.090, 0.004), across(1.724, 0.076, 0.004), up(0.022, 0.020, 1.781, 1.698), up(0.052, 0.044, 1.781, 1.702)],
        // Only two bars, as they once were, hung from the ears.
        _ => [1.762f32, 1.722].iter().map(|z| (0..=28).map(|i| { let a = (i as f32 / 28.0 - 0.5) * PI; vec3(a.sin() * 0.123, -0.095 - a.cos() * 0.140, z + 0.016 * a.sin().powi(2)) }).collect()).collect() };
        let twin: Vec<Vec<Vec3>> = l.iter().filter(|b| b.iter().all(|p| p.x > 0.004)).map(|b| b.iter().map(|p| p.with_x(-p.x)).collect()).collect(); l.extend(twin); if m == 5 { l.push((0..=6).map(|i| { let z = 1.762 - i as f32 / 6.0 * 0.040; vec3(0.0, -0.235, z) }).collect()); }
        for b in &l { let b: Vec<Vec3> = if far == 1 { b.iter().copied().step_by(3).chain(((b.len() - 1) % 3 != 0).then(|| b[b.len() - 1])).collect() } else { b.clone() }; bar(&mut o, &b, if m == 5 { 0.0050 } else { r }, head, [8, 4][far]); } o.masks[m][far] = (from as i32, (o.index.len() - from) as i32); } }
    o
}
/// What someone wears by what he does and by chance: big men have more bars.
pub fn usual(pos: &str, n: u32) -> (usize, usize) { let h = n.wrapping_mul(2654435761) >> 16; let line = matches!(pos, "LT" | "LG" | "C" | "RG" | "RT" | "DT" | "NT" | "OL" | "DL"); let shell = [0, 1, 1, 2, 3, 5, 6, 2, 3, 5, 1, 0][(h % 12) as usize]; let mask = if line { [1, 2, 7, 3][(h >> 4) as usize % 4] } else if matches!(pos, "LB" | "DE" | "FB" | "TE" | "RB" | "EDGE" | "MLB" | "OLB") { [6, 3, 4, 0][(h >> 4) as usize % 4] } else { [0, 0, 4, 1][(h >> 4) as usize % 4] }; (shell, mask) }
#[cfg(test)] mod t { use super::*; #[test] fn shells_sit_on_the_head() { let rig = Rig::load(); let h = make(&rig); for (k, r) in h.shells.iter().enumerate().skip(1) { assert!(r[0].1 > 12000 && r[1].1 > 1000, "{k} {r:?}"); } for v in h.verts.chunks(32) { let p: [f32; 3] = std::array::from_fn(|j| f32::from_le_bytes(v[j * 4..j * 4 + 4].try_into().unwrap())); let d = (Vec3::from(p) - M).length(); assert!(d.is_finite() && d < 0.30, "{p:?}"); } } }
