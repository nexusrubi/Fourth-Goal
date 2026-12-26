//! Pads as they are worn now: small, flat on top, close to him, with a short tight sleeve that ends on the shoulder.
//! The shirt was sculpted over big round ones, and is drawn in to these when the game starts.
use glam::{vec3, Vec3};
fn ss(a: f32, b: f32, x: f32) -> f32 { let t = ((x - a) / (b - a)).clamp(0.0, 1.0); t * t * (3.0 - 2.0 * t) }
const S: Vec3 = vec3(0.18, 0.012, 1.58); const ALONG: Vec3 = vec3(0.838, 0.0, -0.546);
/// In at the waist, the same for shirt, belt and pants, so the belt lies flat on him.
fn waist(p: Vec3, k: f32) -> Vec3 { let k = 0.055 * k; vec3(p.x * (1.0 - k), -0.022 + (p.y + 0.022) * (1.0 - k), p.z) }
/// Pants and socks close round the knee.
fn knee(p: Vec3) -> Vec3 { let side = if p.x < 0.0 { -1.0 } else { 1.0 }; let k = 0.115 * ss(0.36, 0.49, p.z) * (1.0 - ss(0.52, 0.72, p.z)); let c = (0.166, 0.018); vec3((c.0 + (p.x.abs() - c.0) * (1.0 - k)) * side, c.1 + (p.y - c.1) * (1.0 - k), p.z) }
/// Where a place on the big shirt goes.
fn fit(p: Vec3) -> Vec3 {
    let side = if p.x < 0.0 { -1.0 } else { 1.0 }; let mut q = vec3(p.x.abs(), p.y, p.z);
    // The sleeve: shorter, and closing in on his arm.
    let k = ss(0.180, 0.240, q.x); if k > 0.0 { let d = q - S; let t = d.dot(ALONG); let o = d - ALONG * t; let far = ss(0.0, 0.16, t); let to = if t > 0.01 { 0.01 + (t - 0.01) * 0.74 } else { t }; let in_ = vec3(o.x * (1.0 - 0.02 * far), o.y * (1.0 - 0.05 * far), o.z * (1.0 - 0.02 * far)); q = q.lerp(S + ALONG * to + in_, k); }
    // Flat on top, not two hills beside his neck.
    let top = 1.572; if q.z > top { let h = q.z - top; q.z = top + h * (1.0 - 0.24 * ss(0.0, 0.09, h)); }
    // Less in front and behind, and in at the waist.
    let body = 1.0 - ss(0.20, 0.27, q.x); let c = -0.012; let deep = 0.115 * ss(1.30, 1.42, p.z) * (1.0 - ss(1.60, 1.69, p.z)) + 0.10 * ss(1.09, 1.17, p.z) * (1.0 - ss(1.30, 1.42, p.z)); q.y = c + (q.y - c) * (1.0 - deep * (0.35 + 0.65 * body));
    let w = ss(1.09, 1.18, p.z) * (1.0 - ss(1.33, 1.47, p.z)); q.x *= 1.0 - 0.065 * w * body;
    let hang = 0.030 * (1.0 - ss(1.07, 1.20, p.z)) * (1.0 - ss(0.20, 0.24, q.x)); let q = vec3(q.x * (1.0 + hang), c + (q.y - c) * (1.0 + hang), q.z); let q = plate(q); vec3(q.x * side, q.y, q.z)
}
/// The front of the shirt hangs straight down from the pads: one flat plate, not a chest with a fold under it.
fn plate(q: Vec3) -> Vec3 {
    const IS: [[f32; 5]; 11] = [[0.150, 0.146, 0.134, 0.113, 0.085], [0.150, 0.141, 0.122, 0.090, 0.060], [0.145, 0.141, 0.121, 0.086, 0.055], [0.142, 0.137, 0.117, 0.084, 0.050], [0.144, 0.141, 0.118, 0.082, 0.050], [0.145, 0.140, 0.119, 0.086, 0.050], [0.149, 0.152, 0.135, 0.107, 0.050], [0.162, 0.164, 0.152, 0.135, 0.060], [0.164, 0.165, 0.159, 0.144, 0.090], [0.160, 0.162, 0.157, 0.138, 0.101], [0.139, 0.146, 0.144, 0.125, 0.110]];
    const TO: [f32; 5] = [0.153, 0.152, 0.143, 0.120, 0.075]; if q.y > -0.02 { return q; }
    let w = ss(1.10, 1.22, q.z) * (1.0 - ss(1.49, 1.58, q.z)) * (1.0 - ss(0.16, 0.20, q.x)) * ss(-0.02, -0.07, q.y); let (a, b) = (((q.z - 1.16) / 0.04).clamp(0.0, 9.999), (q.x / 0.05).clamp(0.0, 3.999)); let (i, j) = (a as usize, b as usize); let (a, b) = (a.fract(), b.fract()); let row = |r: &[f32; 5]| r[j] + (r[j + 1] - r[j]) * b;
    let is = row(&IS[i]) + (row(&IS[i + 1]) - row(&IS[i])) * a; let to = row(&TO); let k = (to / is).clamp(0.85, 1.36); vec3(q.x, q.y * (1.0 + (k - 1.0) * w), q.z)
}
/// His own neck and the slope of his shoulders, which stay under the lower collar.
fn under(p: Vec3) -> Vec3 { let k = 1.0 - ss(1.630, 1.690, p.z); let out = ss(0.060, 0.100, p.x.abs()).max(ss(0.020, 0.065, p.y)); vec3(p.x * (1.0 - 0.10 * k * out), if p.y > 0.0 { p.y * (1.0 - 0.34 * k * out) } else { p.y }, p.z - 0.026 * k * out) }
/// Pants that sit on the leg: drawn in round the middle of each thigh, less at the knee, and not at all at the belt.
fn slim(p: Vec3) -> Vec3 {
    let p = waist(knee(p), ss(0.99, 1.075, p.z));
    // A flat seat: what stands out behind him comes in.
    let seat = ss(0.80, 0.94, p.z) * (1.0 - ss(1.06, 1.11, p.z)); let p = if p.y > 0.0 { vec3(p.x * (1.0 - 0.05 * seat), p.y - (p.y - 0.018).max(0.0) * 0.50 * seat, p.z) } else { vec3(p.x * (1.0 - 0.05 * seat), p.y, p.z) };
    let side = if p.x < 0.0 { -1.0 } else { 1.0 }; let x = p.x.abs(); let z = p.z; let mix = |a: f32, b: f32, k: f32| a + (b - a) * k; let k = ss(0.54, 0.86, z);
    let c = vec3(mix(0.160, 0.119, k), mix(0.012, -0.042, k), z); let leg = 1.0 - ss(0.90, 1.03, z); let hip = 1.0 - ss(0.98, 1.09, z); let by = mix(0.0, 0.155, ss(0.52, 0.80, z));
    // Above where the legs meet only the outside comes in, so he stays whole in the middle.
    let kx = by * if x > c.x { hip.max(leg) } else { leg }; let ky = by * mix(leg, 1.0, 0.35 * hip * (1.0 - leg)); vec3((c.x + (x - c.x) * (1.0 - kx)) * side, c.y + (p.y - c.y) * (1.0 - ky), z)
}
/// The belt, pulled tight.
fn belt(p: Vec3) -> Vec3 { waist(p, 1.0) }
/// The lower end of the shirt, hanging over his belt and his hips. Each row goes round what is under it.
const ROWS: [f32; 5] = [1.050, 1.030, 1.010, 0.992, 0.980];
fn hem(l: &mut crate::body::Lod) {
    use std::collections::HashMap; const B: usize = 48; use std::f32::consts::TAU; const MID: f32 = -0.022;
    let at = |v: &[u8], i: usize| { let v = &v[i * 32..]; let f = |k: usize| f32::from_le_bytes(v[k..k + 4].try_into().unwrap()); vec3(f(0), f(4), f(8)) };
    let mut first: HashMap<[i32; 3], u32> = HashMap::new(); let mut count: HashMap<(u32, u32), (i32, u32, u32)> = HashMap::new();
    for t in l.index.chunks_exact(3) { if l.verts[t[0] as usize * 32 + 15] != 0 { continue; } let q = [0, 1, 2].map(|k| { let p = at(&l.verts, t[k] as usize); *first.entry((p * 5000.0).round().to_array().map(|x| x as i32)).or_insert(t[k] as u32) }); for k in 0..3 { let (a, b) = (q[k], q[(k + 1) % 3]); if a != b { let e = count.entry((a.min(b), a.max(b))).or_insert((0, a, b)); e.0 += 1; } } }
    let mut next: HashMap<u32, u32> = HashMap::new(); for e in count.values().filter(|e| e.0 == 1) { let (a, b) = (at(&l.verts, e.1 as usize), at(&l.verts, e.2 as usize)); if a.z.max(b.z) < 1.10 && a.x.abs() < 0.24 { next.insert(e.1, e.2); } }
    let Some(&start) = next.keys().min() else { return }; let mut ring = vec![start]; while let Some(&n) = next.get(ring.last().unwrap()) { if n == start || ring.len() > next.len() { break; } ring.push(n); } if ring.len() < 8 { return; }
    // How far out his hips are, all the way round, at each height.
    let way = |p: Vec3| (p.y - MID).atan2(p.x).rem_euclid(TAU) / TAU * B as f32; let pants: Vec<(Vec3, [u8; 8])> = l.verts.chunks_exact(32).filter(|v| v[15] == 2).map(|v| (at(v, 0), v[20..28].try_into().unwrap())).filter(|p| p.0.z > 0.93).collect();
    let far: Vec<[f32; B]> = ROWS.iter().map(|z| { let mut t = [0.0f32; B]; for (p, _) in &pants { if (p.z - z).abs() < 0.030 { let k = way(*p); let r = vec3(p.x, p.y - MID, 0.0).length(); for d in -1..=1 { let i = (k.round() as i32 + d).rem_euclid(B as i32) as usize; t[i] = t[i].max(r - 0.002 * d.abs() as f32); } } } for _ in 0..3 { let q = t; for i in 0..B { t[i] = q[i].max((q[(i + B - 1) % B] + q[(i + 1) % B]) * 0.5); } } let q = t; for i in 0..B { t[i] = q[i] * 0.5 + (q[(i + B - 1) % B] + q[(i + 1) % B]) * 0.25; } t }).collect();
    // The shirt over his belt comes out to meet it, with no pinch.
    for i in 0..l.verts.len() / 32 { if l.verts[i * 32 + 15] != 0 { continue; } let p = at(&l.verts, i); if p.z > 1.20 || p.x.abs() > 0.24 { continue; } let k = way(p); let (a, f) = (k.floor() as usize % B, k.fract()); let want = (far[1][a] * (1.0 - f) + far[1][(a + 1) % B] * f).max(far[0][a] * (1.0 - f) + far[0][(a + 1) % B] * f) + 0.0085; let d = vec3(p.x, p.y - MID, 0.0); let was = d.length(); let to = was + (want - was) * (1.0 - ss(1.08, 1.20, p.z)); let q = d.normalize_or(Vec3::X) * to; for (j, x) in [q.x, q.y + MID].iter().enumerate() { l.verts[i * 32 + j * 4..i * 32 + j * 4 + 4].copy_from_slice(&x.to_le_bytes()); } if p.z < 1.10 { let m = d.normalize_or(Vec3::X); for (j, x) in m.to_array().iter().enumerate() { let o = l.verts[i * 32 + 12 + j] as i8 as f32; l.verts[i * 32 + 12 + j] = (o * 0.4 + x * 76.0) as i8 as u8; } } }
    let n = ring.len(); let base = (l.verts.len() / 32) as u32; let mut rows: Vec<Vec<Vec3>> = vec![ring.iter().map(|i| at(&l.verts, *i as usize)).collect()];
    for (r, z) in ROWS.iter().enumerate() { let up = rows[r].clone(); rows.push((0..n).map(|i| { let p = rows[0][i]; let k = way(p); let (a, f) = (k.floor() as usize % B, k.fract()); let want = far[r][a] * (1.0 - f) + far[r][(a + 1) % B] * f + 0.0095; let d = vec3(p.x, p.y - MID, 0.0); let was = vec3(up[i].x, up[i].y - MID, 0.0).length(); let q = d.normalize_or(Vec3::X) * want.max(was - 0.004); /* A soft fold or two, more toward the edge. */ let wave = 0.0022 * (k / B as f32 * TAU * 7.0 + 0.8).sin() * r as f32 / 4.0; let q = q * (1.0 + wave / want.max(0.05)); vec3(q.x, q.y + MID, *z) }).collect()); }
    // The edge turns in, so it has some thickness.
    let last = rows.last().unwrap().clone(); rows.push(last.iter().map(|p| vec3(p.x * 0.965, MID + (p.y - MID) * 0.965, p.z + 0.004)).collect());
    for r in 1..rows.len() { for i in 0..n { let p = rows[r][i]; let mut v: [u8; 32] = l.verts[ring[i] as usize * 32..ring[i] as usize * 32 + 32].try_into().unwrap(); let side = rows[r][(i + 1) % n] - rows[r][(i + n - 1) % n]; let down = rows[(r + 1).min(rows.len() - 2)][i] - rows[r - 1][i]; let m = side.cross(down).normalize_or(Vec3::Z); let out = vec3(p.x, p.y - MID, 0.0); let m = if m.dot(out) < 0.0 { -m } else { m };
        for (k, x) in p.to_array().iter().enumerate() { v[k * 4..k * 4 + 4].copy_from_slice(&x.to_le_bytes()); } for (k, x) in m.to_array().iter().enumerate() { v[12 + k] = (x * 127.0).round() as i8 as u8; }
        // It moves with the hip under it.
        if let Some(w) = pants.iter().min_by(|a, b| a.0.distance_squared(p).total_cmp(&b.0.distance_squared(p))) { let k = (r as f32 / 4.0).min(1.0); let mut own: Vec<(u8, f32)> = vec![]; for (from, k) in [(&v[20..28], 1.0 - k), (&w.1[..], k)] { for j in 0..4 { if from[4 + j] > 0 { match own.iter_mut().find(|o| o.0 == from[j]) { Some(o) => o.1 += from[4 + j] as f32 * k, _ => own.push((from[j], from[4 + j] as f32 * k)) } } } } own.sort_by(|a, b| b.1.total_cmp(&a.1)); own.truncate(4); let all: f32 = own.iter().map(|o| o.1).sum(); let mut o = [0u8; 8]; let mut left = 255i32; for (j, (b, x)) in own.iter().enumerate().skip(1) { let x = (x / all * 255.0).round() as i32; o[j] = *b; o[4 + j] = x as u8; left -= x; } o[0] = own[0].0; o[4] = left.clamp(0, 255) as u8; v[20..28].copy_from_slice(&o); }
        l.verts.extend(v); } }
    let id = |r: usize, i: usize| if r == 0 { ring[i % n] } else { base + ((r - 1) * n + i % n) as u32 }; let mut add: Vec<u16> = vec![]; for r in 0..rows.len() - 1 { for i in 0..n { let (a, b, c, d) = (id(r, i), id(r, i + 1), id(r + 1, i), id(r + 1, i + 1)); for t in [b, a, c, b, c, d] { add.push(t as u16); } } }
    // With the rest of the shirt, so it is drawn in one go.
    if let Some(k) = l.runs.iter().position(|r| r.0 == 0) { let end = (l.runs[k].1 + l.runs[k].2) as usize; let m = add.len() as i32; l.index.splice(end..end, add); l.runs[k].2 += m; for r in &mut l.runs[k + 1..] { r.1 += m; } }
}
/// Arms with room in the sleeve: drawn in toward the middle of each.
fn arms(verts: &mut [u8]) {
    let f = |v: &[u8], k: usize| f32::from_le_bytes(v[k..k + 4].try_into().unwrap()); let mut mid = [(Vec3::ZERO, 0.0f32); 24];
    let along = |p: Vec3| (vec3(p.x.abs(), p.y, p.z) - S).dot(ALONG); for v in verts.chunks_exact(32) { if v[15] == 5 { let p = vec3(f(v, 0), f(v, 4), f(v, 8)); let t = along(p); if t > 0.0 && t < 0.56 && p.x.abs() > 0.18 { let m = &mut mid[(t / 0.025) as usize]; m.0 += vec3(p.x.abs(), p.y, p.z) - S - ALONG * t; m.1 += 1.0; } } }
    let c = |t: f32| { let at = |i: i32| { let (mut s, mut n) = (Vec3::ZERO, 0.0); for j in i - 2..=i + 2 { if (0..24).contains(&j) { s += mid[j as usize].0; n += mid[j as usize].1; } } s / f32::max(n, 1.0) }; let k = t / 0.025 - 0.5; let i = k.floor() as i32; at(i).lerp(at(i + 1), k - k.floor()) };
    for v in verts.chunks_exact_mut(32) { if !matches!(v[15], 5 | 6) { continue; } let p = vec3(f(v, 0), f(v, 4), f(v, 8)); let t = along(p); if t < 0.0 || t > 0.52 || p.x.abs() < 0.18 { continue; } let k = 0.13 * ss(0.02, 0.10, t) * (1.0 - 0.45 * ss(0.20, 0.30, t)) * (1.0 - ss(0.38, 0.50, t)); let q = vec3(p.x.abs(), p.y, p.z); let m = S + ALONG * t + c(t); let q = m + (q - m) * (1.0 - k); for (i, x) in [q.x * p.x.signum(), q.y, q.z].iter().enumerate() { v[i * 4..i * 4 + 4].copy_from_slice(&x.to_le_bytes()); } }
}
/// Everything a player wears, as it is worn now.
pub fn dress(l: &mut crate::body::Lod) { wear(&mut l.verts); arms(&mut l.verts); hem(l); }
/// Draws in the shirt, its collar and its cuffs, in the players' own corners.
fn wear(verts: &mut [u8]) {
    for v in verts.chunks_exact_mut(32) { if !matches!(v[15], 0 | 1 | 2 | 3 | 7 | 8 | 10 | 11) { continue; } let fit = match v[15] { 7 => under, 2 => slim, 3 => knee, 10 | 11 => belt, _ => fit }; let f = |k: usize| f32::from_le_bytes(v[k..k + 4].try_into().unwrap()); let p = vec3(f(0), f(4), f(8)); if v[15] == 7 && p.z > 1.69 { continue; } let n = vec3(v[12] as i8 as f32, v[13] as i8 as f32, v[14] as i8 as f32).normalize_or(Vec3::Z);
        let a = n.cross(if n.z.abs() < 0.9 { Vec3::Z } else { Vec3::X }).normalize_or(Vec3::X); let b = n.cross(a); const E: f32 = 0.004; let q = fit(p); let m = (fit(p + a * E) - fit(p - a * E)).cross(fit(p + b * E) - fit(p - b * E)).normalize_or(n); let m = if m.dot(n) < 0.0 { -m } else { m };
        for (i, x) in q.to_array().iter().enumerate() { v[i * 4..i * 4 + 4].copy_from_slice(&x.to_le_bytes()); } for (i, x) in m.to_array().iter().enumerate() { v[12 + i] = (x * 127.0).round() as i8 as u8; } }
}
