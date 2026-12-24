//! More helmets: other shells laid over the sculpted one, and other facemasks, all made from its own shape when the game starts.
use crate::body::Rig;
use glam::{vec2, vec3, Vec2, Vec3};
use std::f32::consts::{PI, TAU};
pub const SHELLS: [&str; 5] = ["Flow 7", "Speed Flexx", "Zero Two", "Axis", "Throwback"];
pub const MASKS: [&str; 6] = ["Open", "Cage", "Bull", "Shark", "Hawk", "Two bar"];
/// Corners as the players' own are, and where in the list of triangles each shell and each mask lies: first, how many.
pub struct Helms { pub verts: Vec<u8>, pub index: Vec<u32>, pub shells: [(i32, i32); 5], pub masks: [(i32, i32); 6] }
const M: Vec3 = vec3(0.0, -0.055, 1.835);
const G: usize = 84; const K: usize = 150; const WIDE: f32 = 1.98;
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
/// A long hole: how deep inside it a point is, 0 to 1, and how near its raised lip.
fn slot(x: f32, y: f32, w: f32, h: f32) -> (f32, f32) { let d = vec2(x.abs(), (y.abs() - h).max(0.0)).length(); (1.0 - smooth(w * 0.72, w, d), smooth(w * 1.9, w * 1.15, d) * smooth(w * 0.85, w * 1.1, d)) }
/// What each shell adds at a place on it: how far out in metres, and how dark it is in there. `a` runs from 0 at the crown to the brow in front, negative to the back, in metres over the shell.
fn shape(kind: usize, ax: f32, a: f32, z: f32) -> (f32, f32) {
    let mut h; let mut dark = 0.0f32; let line = |d: f32, w: f32| 1.0 - smooth(w * 0.45, w, d.abs());
    match kind {
        1 => { h = 0.0035; let c = 0.050 + 0.018 * smooth(0.05, -0.12, a); let ridge = (1.0 - smooth(0.004, 0.013, (ax - c).abs())) * smooth(0.115, 0.085, a) * smooth(-0.185, -0.14, a); h += 0.0048 * ridge; h -= 0.0016 * (1.0 - smooth(0.030, 0.044, ax)) * smooth(-0.20, -0.12, a) * smooth(0.07, 0.04, a);
            // The panel over the brow that gives: cut free on three sides.
            let side = line(ax - 0.033, 0.0030) * smooth(0.077, 0.080, a) * (1.0 - smooth(0.150, 0.156, a)); let top = line(a - 0.080, 0.0030) * (1.0 - smooth(0.031, 0.034, ax)); let cut = side.max(top); dark = dark.max(cut); h -= 0.0045 * cut; if ax < 0.031 && a > 0.082 { h += 0.0016; }
            for (y, l) in [(0.045, 0.011), (-0.020, 0.013), (-0.085, 0.013)] { let c = 0.084 + 0.006 * smooth(0.0, -0.1, y); let (i, lip) = slot(ax - c - (a - y) * 0.12, a - y, 0.0058, l); dark = dark.max(i); h += 0.0012 * lip - 0.007 * i; } let (i, _) = slot(ax - 0.020, a + 0.12, 0.004, 0.010); dark = dark.max(i); h -= 0.005 * i; }
        2 => { h = 0.0085; for (c, w) in [(0.0f32, 0.0052f32), (0.034, 0.0052), (0.066, 0.0048)] { for (y, l) in [(0.070f32, 0.018f32), (0.004, 0.020), (-0.066, 0.020), (-0.130, 0.013)] { let (i, lip) = slot(ax - c, a - y + c * 0.25, w, l); dark = dark.max(i); h += 0.0011 * lip - 0.009 * i; } }
            // Long soft waves between the slots.
            h += 0.0011 * ((ax / 0.033) * TAU * 0.5).cos().abs(); }
        3 => { h = 0.0045; // Long pads side by side, each cut free at its ends, with a hole through every other one.
            let lat = ax.atan2((z - M.z).max(0.0).hypot((a / 0.142).tan().clamp(-9.0, 9.0) * (z - M.z).max(0.0))) * 0.138; let fade = 1.0 - smooth(0.104, 0.116, lat);
            let l = [0.0f32, 0.021, 0.050, 0.079, 0.108]; let n = l.iter().rposition(|x| lat >= *x).unwrap_or(0).min(3); let (e, w) = (l[n], l[n + 1] - l[n]); let across = if n == 0 { w - lat } else { (lat - e).min(e + w - lat) }.max(0.0); let y = a / 0.066 + n as f32 * 0.5; let c = (y - y.floor() - 0.5) * 0.066; let d = across.min(0.033 - c.abs()); let cut = (1.0 - smooth(0.0006, 0.0026, d)) * fade; h += 0.0014 * smooth(0.0015, 0.0075, d) * fade - 0.0030 * cut; dark = dark.max(cut * 0.8);
            if n > 0 && (y.floor() as i32 + n as i32).rem_euclid(2) == 0 { let (i, _) = slot(lat - e - w * 0.5, c, 0.0050, 0.012); dark = dark.max(i * fade); h -= 0.008 * i * fade; } }
        _ => { h = 0.0025; for y in [0.030, -0.075] { let (i, _) = slot(ax - 0.060, a - y, 0.0045, 0.0); dark = dark.max(i); h -= 0.005 * i; } } }
    (h.max(0.0014), dark)
}
fn put(v: &mut Vec<u8>, p: Vec3, n: Vec3, part: u8, ao: f32, head: u8) { for x in p.to_array() { v.extend(x.to_le_bytes()); } for x in n.to_array() { v.push((x.clamp(-1.0, 1.0) * 127.0) as i8 as u8); } v.push(part); v.extend([0; 4]); v.extend([head, 0, 0, 0, 255, 0, 0, 0]); let a = (ao.clamp(0.0, 1.0) * 255.0) as u8; v.extend([a, a, a, a]); }
/// Where the bars run: how far forward the cage is at a place across and up.
fn cage(x: f32, z: f32) -> Vec3 { let l = [0.244f32, 0.244, 0.240, 0.234, 0.220, 0.193, 0.160, 0.135]; let q = (x.abs() / 0.02).min(6.99); let i = q as usize; let y = l[i] + (l[i + 1] - l[i]) * q.fract(); let d = (z - 1.785) / 0.085; vec3(x, -y + 0.019 * d * d, z) }
fn bar(o: &mut Helms, pts: &[Vec3], r: f32, head: u8) { let b = (o.verts.len() / 32) as u32; const N: usize = 8; for (i, p) in pts.iter().enumerate() { let d = (pts[(i + 1).min(pts.len() - 1)] - pts[i.saturating_sub(1)]).normalize_or(Vec3::X); let u = d.cross(Vec3::Y).try_normalize().unwrap_or(Vec3::Z); let w = u.cross(d); for k in 0..N { let a = k as f32 / N as f32 * TAU; let n = u * a.cos() + w * a.sin(); put(&mut o.verts, *p + n * r, n, 16, 0.95, head); } } for i in 0..pts.len() as u32 - 1 { for k in 0..N as u32 { let (a, c) = (b + i * N as u32 + k, b + i * N as u32 + (k + 1) % N as u32); let (e, f) = (a + N as u32, c + N as u32); o.index.extend([a, c, f, a, f, e, a, f, c, a, e, f]); } } }
pub fn make(rig: &Rig) -> Helms {
    let (f, edge) = reach(rig); let head = rig.id.head as u8; let mut o = Helms { verts: vec![], index: vec![], shells: [(0, 0); 5], masks: [(0, 0); 6] };
    let s_of = |i: usize, j: usize| vec2(i as f32, j as f32) / (K - 1) as f32 * 2.0 - 1.0;
    for kind in 1..5 { let from = o.index.len(); let b = (o.verts.len() / 32) as u32;
        let g: Vec<(Vec3, f32, bool)> = (0..K * K).map(|n| { let s = s_of(n % K, n / K); let d = dir(s); let r = look(&f, s); let p = M + d * r; let ax = p.x.abs(); let y = p.y - M.y; let a = -(y.atan2(p.z - M.z)) * 0.142;
            // Its edge: above the brow in front, over the ears, low behind. There it dives under the old shell.
            let low = 1.803 - 0.012 * smooth(0.0, 0.10, y); let up = smooth(low - 0.002, low + 0.0055, p.z); let k = up * smooth(0.45, 0.95, look(&edge, s)); let (h, dark) = shape(kind, ax, a, p.z); (M + d * (r + h * k - 0.006 * (1.0 - k)), dark * smooth(0.5, 0.95, k), p.z > low - 0.010 && look(&edge, s) > 0.42) }).collect();
        for n in 0..K * K { let (i, j) = (n % K, n / K); let at = |i: usize, j: usize| g[j * K + i].0; let u = at((i + 1).min(K - 1), j) - at(i.saturating_sub(1), j); let v = at(i, (j + 1).min(K - 1)) - at(i, j.saturating_sub(1)); let mut nn = u.cross(v).normalize_or(Vec3::Z); if nn.dot(g[n].0 - M) < 0.0 { nn = -nn; } let k = g[n].1; put(&mut o.verts, g[n].0, nn, 15, 1.0 - 0.97 * k, head); }
        for j in 0..K - 1 { for i in 0..K - 1 { let q = [j * K + i, j * K + i + 1, (j + 1) * K + i + 1, (j + 1) * K + i]; if q.iter().any(|x| !g[*x].2) { continue; } let q = q.map(|x| b + x as u32); o.index.extend([q[0], q[1], q[2], q[0], q[2], q[3]]); } }
        o.shells[kind] = (from as i32, (o.index.len() - from) as i32);
    }
    let across = |z: f32, w: f32, sag: f32| (0..=20).map(|i| { let x = (i as f32 / 10.0 - 1.0) * w; cage(x, z - sag * (1.0 - (x / w).powi(2))) }).collect::<Vec<_>>(); let up = |x0: f32, x1: f32, a: f32, b: f32| (0..=8).map(|i| { let k = i as f32 / 8.0; cage(x0 + (x1 - x0) * k, a + (b - a) * k) }).collect::<Vec<_>>();
    for m in 1..6 { let from = o.index.len(); let r = 0.0033; let mut l: Vec<Vec<Vec3>> = match m {
        1 => vec![across(1.738, 0.086, 0.004), up(0.028, 0.026, 1.781, 1.700)],
        2 => vec![across(1.738, 0.086, 0.004), across(1.812, 0.112, 0.0), up(0.030, 0.026, 1.843, 1.700), up(0.066, 0.058, 1.812, 1.738)],
        3 => vec![up(0.0, 0.0, 1.781, 1.698), up(0.052, 0.020, 1.781, 1.702), across(1.738, 0.086, 0.004)],
        4 => vec![up(0.0, 0.0, 1.843, 1.781), up(0.078, 0.036, 1.843, 1.781), up(0.038, 0.032, 1.781, 1.700)],
        // Only two bars, as they once were, hung from the ears.
        _ => [1.762f32, 1.722].iter().map(|z| (0..=28).map(|i| { let a = (i as f32 / 28.0 - 0.5) * PI; vec3(a.sin() * 0.123, -0.095 - a.cos() * 0.140, z + 0.016 * a.sin().powi(2)) }).collect()).collect() };
        let twin: Vec<Vec<Vec3>> = l.iter().filter(|b| b.iter().all(|p| p.x > 0.004)).map(|b| b.iter().map(|p| p.with_x(-p.x)).collect()).collect(); l.extend(twin); if m == 5 { l.push((0..=6).map(|i| { let z = 1.762 - i as f32 / 6.0 * 0.040; vec3(0.0, -0.235, z) }).collect()); }
        for b in &l { bar(&mut o, b, if m == 5 { 0.0050 } else { r }, head); } o.masks[m] = (from as i32, (o.index.len() - from) as i32); }
    o
}
/// What someone wears by what he does and by chance: big men have more bars.
pub fn usual(pos: &str, n: u32) -> (usize, usize) { let h = n.wrapping_mul(2654435761) >> 16; let line = matches!(pos, "LT" | "LG" | "C" | "RG" | "RT" | "DT" | "NT" | "OL" | "DL"); let shell = [0, 1, 1, 2, 3, 0, 1, 2, 3, 1][(h % 10) as usize]; let mask = if line { [1, 2, 2, 3][(h >> 4) as usize % 4] } else if matches!(pos, "LB" | "DE" | "FB" | "TE" | "RB" | "EDGE" | "MLB" | "OLB") { [1, 3, 4, 0][(h >> 4) as usize % 4] } else { [0, 0, 4, 1][(h >> 4) as usize % 4] }; (shell, mask) }
#[cfg(test)] mod t { use super::*; #[test] fn shells_sit_on_the_head() { let rig = Rig::load(); let h = make(&rig); for (k, r) in h.shells.iter().enumerate().skip(1) { assert!(r.1 > 20000, "{k} {r:?}"); } for v in h.verts.chunks(32) { let p: [f32; 3] = std::array::from_fn(|j| f32::from_le_bytes(v[j * 4..j * 4 + 4].try_into().unwrap())); let d = (Vec3::from(p) - M).length(); assert!(d.is_finite() && d < 0.30, "{p:?}"); } } }
