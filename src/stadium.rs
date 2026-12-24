//! Builds a stadium around the field from what is known about it: decks, roof, boards and seat color.
use crate::teams::{Board, Rgb, Roof, Team};
use glam::{vec2, vec3, Vec2, Vec3};
use std::f32::consts::{PI, TAU};

pub const YD: f32 = 0.9144;
/// Half the field's width, and half its length with the end zones.
pub const HW: f32 = 53.333 * YD * 0.5;
pub const HL: f32 = 60.0 * YD;
/// From the lines to the wall in front of the seats: beside the field, and behind the end zones.
pub const SIDE: f32 = 13.0; pub const BACK: f32 = 15.0;
/// The tightest any stadium's corners are.
const BEND: f32 = 36.0;
/// The nearest place to `p` that is still at least `gap` inside the wall.
pub fn hold(p: Vec2, gap: f32) -> Vec2 { let (w, l, r) = (HW + SIDE - gap, HL + BACK - gap, BEND - gap); let q = p.abs().min(vec2(w, l)); let c = vec2(w - r, l - r); let d = q - c; let q = if d.x > 0.0 && d.y > 0.0 && d.length() > r { c + d.normalize() * r } else { q }; q * vec2(p.x.signum(), p.y.signum()) }
/// Keeps a camera out of the seats: the higher it is, the further back it can be.
pub fn lens(e: Vec3) -> Vec3 { hold(e.truncate(), 0.7 - ((e.z - 3.0) * 1.4).clamp(0.0, 30.0)).extend(e.z.max(0.15)) }
/// What the shader makes of a corner: 0 plain, 1 the field, 2 fans, 3 light, 4 ribbon board, 5 big screen, 6 seats and steps, 7 glass, 8 a painted logo wall.
#[repr(C)] #[derive(Clone, Copy)] pub struct Vert { pub p: [f32; 3], pub n: [f32; 3], pub c: [f32; 3], pub uv: [f32; 2], pub k: f32 }
#[derive(Default)] pub struct Shape { pub v: Vec<Vert>, pub i: Vec<u32> }
impl Shape {
    pub fn quad(&mut self, p: [Vec3; 4], c: Rgb, uv: [[f32; 2]; 4], k: f32) {
        let n = (p[1] - p[0]).cross(p[3] - p[0]).try_normalize().or((p[2] - p[1]).cross(p[3] - p[1]).try_normalize()).unwrap_or(Vec3::Z); let b = self.v.len() as u32;
        for j in 0..4 { self.v.push(Vert { p: p[j].into(), n: n.into(), c, uv: uv[j], k }); }
        self.i.extend([b, b + 1, b + 2, b, b + 2, b + 3]);
    }
    fn plain(&mut self, p: [Vec3; 4], c: Rgb, k: f32) { self.quad(p, c, [[0.0, 0.0], [1.0, 0.0], [1.0, 1.0], [0.0, 1.0]], k); }
    pub fn block(&mut self, m: Vec3, h: Vec3, c: Rgb, k: f32) {
        for (n, u, v) in [(Vec3::X, Vec3::Y, Vec3::Z), (-Vec3::X, -Vec3::Y, Vec3::Z), (Vec3::Y, -Vec3::X, Vec3::Z), (-Vec3::Y, Vec3::X, Vec3::Z), (Vec3::Z, Vec3::X, Vec3::Y), (-Vec3::Z, -Vec3::X, Vec3::Y)] { let o = m + n * h; let (u, v) = (u * h, v * h); self.plain([o - u - v, o + u - v, o + u + v, o - u + v], c, k); }
    }
    /// A round bar.
    pub fn bar(&mut self, a: Vec3, b: Vec3, r: f32, c: Rgb, k: f32) {
        let d = (b - a).normalize_or(Vec3::Z); let x = d.any_orthonormal_vector(); let y = d.cross(x); const N: usize = 8;
        let q = |i: usize| { let t = i as f32 / N as f32 * TAU; x * t.cos() + y * t.sin() };
        for i in 0..N { let s = self.v.len(); self.plain([a + q(i) * r, a + q(i + 1) * r, b + q(i + 1) * r, b + q(i) * r], c, k); for (j, w) in [(0, i), (1, i + 1), (2, i + 1), (3, i)] { self.v[s + j].n = q(w).into(); } }
    }
}
/// A rounded rectangle round the field. `out` is how far it lies from the sidelines.
fn ring(out: f32, n: usize, round: (f32, f32)) -> Vec<(Vec2, Vec2)> {
    let (w, l) = (HW + SIDE + out, HL + BACK + out); let r = (round.0.min(BEND) + out * 0.86).min(w - 0.5); let e = round.1;
    (0..n).map(|i| {
        let t = i as f32 / n as f32 * TAU; let (s, c) = t.sin_cos();
        // Square-ish corners: more even steps round the bends.
        let d = vec2(c.signum() * c.abs().powf(e), s.signum() * s.abs().powf(e));
        let q = vec2(d.x * w, d.y * l); let k = vec2((q.x.abs() - (w - r)).max(0.0), (q.y.abs() - (l - r)).max(0.0));
        let p = if k.x > 0.0 && k.y > 0.0 { let e = k.normalize() * r; vec2((w - r + e.x) * q.x.signum(), (l - r + e.y) * q.y.signum()) } else { let m = (q.x.abs() / w).max(q.y.abs() / l); q / m };
        (p, Vec2::ZERO)
    }).collect::<Vec<_>>().into_iter().collect()
}
const DARK: Rgb = [0.10, 0.11, 0.125];
const CONC: Rgb = [0.42, 0.43, 0.45];

/// A practice field out in the open: grass, goal posts, and trees a long way off.
pub fn open() -> Shape {
    let mut s = Shape::default(); let g = 420.0; s.quad([vec3(-g, -g, 0.0), vec3(g, -g, 0.0), vec3(g, g, 0.0), vec3(-g, g, 0.0)], [1.0, 0.0, 0.0], [[0.0; 2]; 4], 1.0);
    for y in [-1.0f32, 1.0] { let b = vec3(0.0, y * (HL + 1.6), 0.0); let f = vec3(0.0, y * HL, 3.05); let c = [0.92, 0.74, 0.06]; s.bar(b, b + Vec3::Z * 2.2, 0.09, c, 0.0); s.bar(b + Vec3::Z * 2.2, f, 0.09, c, 0.0); s.bar(f - Vec3::X * 2.82, f + Vec3::X * 2.82, 0.07, c, 0.0); for x in [-2.82, 2.82] { s.bar(f + Vec3::X * x, f + vec3(x, 0.0, 9.1), 0.05, c, 0.0); } }
    let mut n = 7u32; let mut dice = move || { n = n.wrapping_mul(1664525).wrapping_add(1013904223); (n >> 8) as f32 / 16777216.0 };
    for i in 0..420 { let a = i as f32 / 420.0 * TAU; let far = 105.0 + dice() * 60.0; let c = vec3(a.cos() * far, a.sin() * far * 1.25, 0.0); let h = 6.0 + dice() * 7.0; s.bar(c, c + Vec3::Z * h * 0.45, 0.22, [0.20, 0.15, 0.10], 0.0);
        let k = 0.75 + dice() * 0.45; let green = [0.30 * k + dice() * 0.08, 0.46 * k, 0.20 * k];
        for j in 0..7 { let up = j as f32 / 6.0; let m = c + vec3((dice() - 0.5) * h * 0.7 * (1.0 - up * 0.7), (dice() - 0.5) * h * 0.7 * (1.0 - up * 0.7), h * (0.14 + 0.68 * up)); let r = h * (0.24 - 0.10 * up + dice() * 0.06); let green = green.map(|x| x * (0.72 + 0.42 * up)); const U: usize = 8; const V: usize = 5;
            let at = |u: usize, v: usize| { let (x, y) = (u as f32 / U as f32 * TAU, v as f32 / V as f32 * PI); let n = vec3(y.sin() * x.cos(), y.sin() * x.sin(), y.cos()); (m + n * r * vec3(1.0, 1.0, 0.85), n) };
            for u in 0..U { for v in 0..V { let q = [at(u, v + 1), at(u + 1, v + 1), at(u + 1, v), at(u, v)]; let b = s.v.len(); s.plain(q.map(|x| x.0), green, 0.0); for (j, x) in q.iter().enumerate() { s.v[b + j].n = x.1.into(); } } } } }
    s
}
pub fn build(t: &Team) -> Shape {
    let mut s = Shape::default();
    let (main, second) = (t.main(), t.second()); let pl = crate::places::plan(&crate::teams::base()[t.like.min(31)].ab);
    // Field and what lies around it.
    let g = 82.0; let l = HL + 42.0;
    s.quad([vec3(-g, -l, 0.0), vec3(g, -l, 0.0), vec3(g, l, 0.0), vec3(-g, l, 0.0)], if t.turf { [0.0, 1.0, 0.0] } else { [0.0, 0.0, 0.0] }, [[0.0; 2]; 4], 1.0);
    const N: usize = 96;
    let at = |out: f32| ring(out, N, pl.round);
    // Wall round the field, with boards on it.
    let low = 1.25; let base = at(0.0);
    let long = |r: &[(Vec2, Vec2)]| { let mut d = vec![0.0]; for i in 0..N { d.push(d[i] + r[i].0.distance(r[(i + 1) % N].0)); } d };
    let d0 = long(&base);
    for i in 0..N { let (a, b) = (base[i].0, base[(i + 1) % N].0); s.quad([b.extend(0.0), a.extend(0.0), a.extend(low), b.extend(low)], main, [[d0[i + 1], 0.0], [d0[i], 0.0], [d0[i], 1.0], [d0[i + 1], 1.0]], 8.0); }
    // Decks of seats. Each row is a step, with a strip of fans standing on it.
    let (mut out, mut z) = (0.0, low);
    let plan = pl.decks; let mids: Vec<Vec2> = { let r = at(8.0); (0..N).map(|i| r[i].0.lerp(r[(i + 1) % N].0, 0.5)).collect() };
    // How far out and how high the stands really go at each step round.
    let mut tops = vec![(0.0f32, low); N]; let gone = |deck: usize, i: usize| deck > 0 && pl.open(deck, mids[i]);
    for (deck, &(rows, tread, rise, gap)) in plan.iter().enumerate() {
        if deck > 0 {
            // Suites and a ribbon board under the next deck.
            let front = out - 4.4; let (r, q) = (at(front), at(out)); let d = long(&r);
            for i in 0..N { let j = (i + 1) % N; if gone(deck, i) { continue; }
                let (a, b) = (r[i].0, r[j].0); let (a2, b2) = (q[i].0, q[j].0);
                s.quad([b2.extend(z), a2.extend(z), a2.extend(z + gap - 1.2), b2.extend(z + gap - 1.2)], [1.0, 0.86, 0.62], [[d[i + 1], 0.0], [d[i], 0.0], [d[i], 1.0], [d[i + 1], 1.0]], 9.0);
                s.quad([b.extend(z + gap - 1.2), a.extend(z + gap - 1.2), a.extend(z + gap), b.extend(z + gap)], main, [[d[i + 1], 0.0], [d[i], 0.0], [d[i], 1.0], [d[i + 1], 1.0]], 4.0);
                s.plain([a.extend(z + gap - 1.2), b.extend(z + gap - 1.2), b2.extend(z + gap - 1.2), a2.extend(z + gap - 1.2)], [0.30, 0.31, 0.33], 0.0);
                // Lamps in the ceiling, columns, and the ledge the glass stands on.
                let m = a.lerp(b, 0.5).lerp(a2.lerp(b2, 0.5), 0.5); s.block(m.extend(z + gap - 1.23), vec3(0.45, 0.45, 0.03), [1.0, 0.93, 0.80], 3.0);
                if i % 4 == 0 { s.bar(a.lerp(a2, 0.80).extend(z - 0.3), a.lerp(a2, 0.80).extend(z + gap - 1.2), 0.24, CONC, 0.0); }
                s.plain([a.lerp(a2, 0.86).extend(z + 0.95), b.lerp(b2, 0.86).extend(z + 0.95), b2.extend(z + 0.95), a2.extend(z + 0.95)], [0.12, 0.12, 0.13], 0.0); s.plain([b.lerp(b2, 0.86).extend(z), a.lerp(a2, 0.86).extend(z), a.lerp(a2, 0.86).extend(z + 0.95), b.lerp(b2, 0.86).extend(z + 0.95)], [0.16, 0.165, 0.18], 0.0);
            }
            z += gap; out = front;
        }
        // A glass front with a steel rail along the first row.
        { let r = at(out + 0.10); let h = if deck == 0 { 0.55 } else { 0.95 }; for i in 0..N { if gone(deck, i) { continue; } let (a, b) = (r[i].0, r[(i + 1) % N].0); s.bar(a.extend(z + h), b.extend(z + h), 0.035, [0.72, 0.74, 0.77], 0.0); for k in 0..3 { let p = a.lerp(b, k as f32 / 3.0); s.bar(p.extend(z), p.extend(z + h), 0.022, [0.6, 0.62, 0.65], 0.0); } } }
        let mut r = at(out); let mut d = long(&r); let back = out + rows as f32 * tread; let gate = rows / 3;
        for row in 0..rows {
            // Under the deck above it is darker the further back you sit.
            let k = if deck + 1 < plan.len() { let x = ((out - (back - 8.5)) / 8.0).clamp(0.0, 1.0); 1.0 - 0.62 * x * x * (3.0 - 2.0 * x) } else { 1.0 }; let dim = |c: Rgb| c.map(|x| x * k.sqrt());
            let r2 = at(out + tread); let d2 = long(&r2); let up = z + rise;
            for i in 0..N { let j = (i + 1) % N;
                let last = deck + 1 == plan.len(); let short = |i: usize| gone(deck, i) || last && pl.wave > 0.0 && row as f32 > rows as f32 * pl.rim(mids[i]); if short(i) { continue; }
                let (a, b, a2, b2) = (r[i].0, r[j].0, r2[i].0, r2[j].0); tops[i] = (out + tread, up);
                // A wall where a deck ends.
                if deck > 0 { let foot = z - row as f32 * rise * 0.55 - 1.4; if short((i + N - 1) % N) { s.plain([a.extend(foot), a2.extend(foot), a2.extend(up + 0.9), a.extend(z + 0.9)], [0.34, 0.35, 0.38], 0.0); } if short(j) { s.plain([b2.extend(foot), b.extend(foot), b.extend(z + 0.9), b2.extend(up + 0.9)], [0.34, 0.35, 0.38], 0.0); } }
                // Ways in: a doorway through the seats, with a wall round it.
                if i % 6 == 3 && (gate..gate + 5).contains(&row) {
                    if row == gate { let f = at(out + 5.0 * tread); let (c, e) = (f[i].0, f[j].0); let zz = z + 5.0 * rise; let w = [0.50, 0.51, 0.53]; let top = zz + 0.95;
                        s.plain([b.extend(z), e.extend(z), c.extend(z), a.extend(z)], CONC, 0.0);
                        s.plain([a.extend(z - 0.1), c.extend(z), c.extend(top), a.extend(z + 1.0)], w, 0.0); s.plain([e.extend(z), b.extend(z - 0.1), b.extend(z + 1.0), e.extend(top)], w, 0.0);
                        s.quad([e.extend(z), c.extend(z), c.extend(top), e.extend(top)], w, [[1.0, 0.0], [0.0, 0.0], [0.0, 1.0], [1.0, 1.0]], 11.0);
                        s.bar(a.extend(z + 1.05), c.extend(top + 0.05), 0.03, [0.75; 3], 0.0); s.bar(b.extend(z + 1.05), e.extend(top + 0.05), 0.03, [0.75; 3], 0.0); s.bar(c.extend(top + 0.05), e.extend(top + 0.05), 0.03, [0.75; 3], 0.0); }
                    continue;
                }
                s.quad([b.extend(z), b2.extend(z), a2.extend(z), a.extend(z)], dim(CONC), [[d[i + 1], 0.0], [d2[i + 1], 1.0], [d2[i], 1.0], [d[i], 0.0]], 6.0);
                s.quad([b2.extend(z), a2.extend(z), a2.extend(up), b2.extend(up)], dim(pl.seat(t, i, row, rows, deck, N)), [[d2[i + 1], 0.0], [d2[i], 0.0], [d2[i], 1.0], [d2[i + 1], 1.0]], 6.0);
                let (am, bm) = (a.lerp(a2, 0.6), b.lerp(b2, 0.6));
                s.quad([bm.extend(z), am.extend(z), am.extend(z + 1.32), bm.extend(z + 1.32)], [k, 0.0, 0.0], [[d2[i + 1], 0.0], [d2[i], 0.0], [d2[i], 1.0], [d2[i + 1], 1.0]], 20.0 + (row + deck * 40) as f32);
            }
            r = r2; d = d2; out += tread; z = up;
        }
    }
    // Outer wall.
    for i in 0..N { let j = (i + 1) % N; let (o, h) = tops[i]; let r = at(o); let (a, b) = (r[i].0, r[j].0); let d = i as f32 * 3.6; let top = h + 2.4; s.quad([b.extend(h), a.extend(h), a.extend(top), b.extend(top)], if o < out - 1.0 { main } else { [0.24, 0.25, 0.27] }, [[d + 3.6, 0.0], [d, 0.0], [d, 1.0], [d + 3.6, 1.0]], if o < out - 1.0 { 8.0 } else { 0.0 }); }
    let end = [1.0f32, -1.0].map(|y| (0..N).filter(|i| mids[*i].y * y > HL + 3.0 && mids[*i].x.abs() < 12.0).map(|i| tops[i]).fold((0.0f32, 0.0f32), |a, b| if b.1 > a.1 { b } else { a }));
    // Big screens.
    let screen = |s: &mut Shape, m: Vec3, w: f32, h: f32, to: Vec2| { let f = to.normalize(); let x = vec3(-f.y, f.x, 0.0); let u = Vec3::Z; let n = f.extend(0.0);
        s.quad([m - x * w - u * h, m + x * w - u * h, m + x * w + u * h, m - x * w + u * h].map(|p| p + n * 0.35), [0.0; 3], [[0.0, 0.0], [1.0, 0.0], [1.0, 1.0], [0.0, 1.0]], 5.0);
        let (w, h) = (w + 0.8, h + 0.8); s.plain([m + x * w - u * h, m - x * w - u * h, m - x * w + u * h, m + x * w + u * h].map(|p| p - n * 0.5), DARK, 0.0); s.plain([m - x * w - u * h, m + x * w - u * h, m + x * w + u * h, m - x * w + u * h], DARK, 0.0); };
    let inside = t.roof == Roof::Dome || t.roof == Roof::Glass || t.roof == Roof::Canopy;
    let roof_z = z + if inside { 13.0 } else { 9.0 };
    match t.board {
        Board::Ends => for y in [-1.0, 1.0] { let (out, z) = end[if y > 0.0 { 0 } else { 1 }]; let big = if y > 0.0 { 1.0 } else { 0.82 }; let zz = if inside { z + 3.0 } else { z + 9.5 }; screen(&mut s, vec3(0.0, y * (HL + BACK + out - if inside { 9.0 } else { 0.0 }), zz), 24.0 * big, 7.0 * big, vec2(0.0, -y)); if !inside { for x in [-17.0, 17.0] { s.bar(vec3(x * big, y * (HL + BACK + 1.0 + out), z - 3.0), vec3(x * big, y * (HL + BACK + 1.0 + out), z + 9.0), 0.55, CONC, 0.0); } } },
        Board::Corner => for (x, y) in [(-1.0, -1.0), (1.0, -1.0), (-1.0, 1.0), (1.0, 1.0)] { let p = vec2(x * (HW + 5.0 + out * 0.80), y * (HL + 7.0 + out * 0.66)); screen(&mut s, p.extend(z + 7.0), 15.0, 5.4, -p); },
        Board::Hung => { for x in [-1.0, 1.0] { screen(&mut s, vec3(x * 7.5, 0.0, 31.0), 27.0, 6.6, vec2(x, 0.0)); } for y in [-1.0, 1.0] { screen(&mut s, vec3(0.0, y * 27.5, 31.0), 7.0, 6.2, vec2(0.0, y)); } for x in [-6.0, 6.0] { for y in [-20.0, 20.0] { s.bar(vec3(x, y, 37.0), vec3(x, y, roof_z + 6.0), 0.18, CONC, 0.0); } } }
        Board::Halo => { let (a, b) = (26.0, 45.0); const M: usize = 64; let q = |i: usize, k: f32| { let t = i as f32 / M as f32 * TAU; vec2(t.cos() * a * k, t.sin() * b * k) }; let h = z + 1.0;
            for i in 0..M { let (p, r) = (q(i, 1.0), q(i + 1, 1.0)); let (u0, u1) = (i as f32 / 16.0, (i + 1) as f32 / 16.0);
                s.quad([p.extend(h), r.extend(h), r.extend(h + 9.0), p.extend(h + 9.0)], [1.0; 3], [[u0, 0.0], [u1, 0.0], [u1, 1.0], [u0, 1.0]], 5.0);
                let (p2, r2) = (q(i, 0.965), q(i + 1, 0.965)); s.quad([r2.extend(h), p2.extend(h), p2.extend(h + 9.0), r2.extend(h + 9.0)], [1.0; 3], [[u1, 0.0], [u0, 0.0], [u0, 1.0], [u1, 1.0]], 5.0); s.plain([p.extend(h), p2.extend(h), r2.extend(h), r.extend(h)], DARK, 0.0);
                if i % 8 == 0 { s.bar(p.extend(h + 9.0), p.extend(roof_z + 9.0), 0.12, CONC, 0.0); } } }
    }
    // Roofs.
    let edge = at(out + 1.0);
    match t.roof {
        Roof::Open | Roof::Ring => {
            let dep = if t.roof == Roof::Ring { 24.0 } else { 0.0 };
            if dep > 0.0 { let inn = at(out - dep); for i in 0..N { let j = (i + 1) % N; let (a, b, a2, b2) = (edge[i].0, edge[j].0, inn[i].0, inn[j].0); let (h, h2) = (z + 8.0, z + 13.0); s.plain([a.extend(h), b.extend(h), b2.extend(h2), a2.extend(h2)], [0.58, 0.60, 0.63], 0.0); s.plain([a2.extend(h2 - 0.6), b2.extend(h2 - 0.6), b.extend(h - 0.6), a.extend(h - 0.6)], [0.55, 0.57, 0.6], 0.0); s.plain([a2.extend(h2 - 0.6), b2.extend(h2 - 0.6), b2.extend(h2), a2.extend(h2)], [1.0, 1.0, 1.0], 0.0); if i % 6 == 0 { s.bar(a.extend(z), a.extend(h), 0.4, CONC, 0.0); s.bar(a.extend(h + 7.0), a2.extend(h2), 0.16, [0.9; 3], 0.0); s.bar(a.extend(h), a.extend(h + 7.0), 0.3, [0.9; 3], 0.0); } if i % 3 == 0 { let m = a2.lerp(b2, 0.5); s.block(m.extend(h2 - 0.9), vec3(0.9, 0.9, 0.2), [1.0, 0.98, 0.92], 3.0); } } }
            else { // Light towers.
                for i in 0..8 { let a = (i as f32 + 0.5) / 8.0 * TAU; let p = vec2(a.cos().signum() * a.cos().abs().powf(0.7) * (HW + SIDE + 1.5 + out), a.sin().signum() * a.sin().abs().powf(0.7) * (HL + BACK + 1.5 + out)); let h = z + 17.0; let f = (-p).normalize(); let x = vec3(-f.y, f.x, 0.0);
                    s.bar(p.extend(z - 6.0), p.extend(h), 0.55, [0.6, 0.62, 0.65], 0.0); s.bar(p.extend(z - 6.0) + x * 5.0, p.extend(h), 0.25, [0.6, 0.62, 0.65], 0.0); s.bar(p.extend(z - 6.0) - x * 5.0, p.extend(h), 0.25, [0.6, 0.62, 0.65], 0.0);
                    for u in -5..=5 { for v in 0..4 { let c = p.extend(h - 2.0 + v as f32 * 1.45) + x * u as f32 * 1.5 + f.extend(-0.35) * 0.6; let (a, b) = (x * 0.62, vec3(0.0, 0.0, 0.58) + f.extend(0.0) * 0.2); s.plain([c - a - b, c + a - b, c + a + b, c - a + b], [1.0, 0.98, 0.92], 3.0); } } s.plain([p.extend(h - 3.0) + x * 9.0, p.extend(h - 3.0) - x * 9.0, p.extend(h + 3.5) - x * 9.0, p.extend(h + 3.5) + x * 9.0], DARK, 0.0); }
            }
        }
        _ => {
            // A closed roof on trusses. Glass and canopy roofs let the sky through.
            let clear = t.roof != Roof::Dome; const R: usize = 9; let bow = if t.roof == Roof::Canopy { 9.0 } else { 14.0 };
            let h = |k: f32| roof_z + bow * (1.0 - k * k); let c0 = [0.62, 0.64, 0.67];
            for i in 0..N { let j = (i + 1) % N; let (a, b) = (edge[i].0, edge[j].0);
                s.plain([b.extend(z), a.extend(z), a.extend(roof_z), b.extend(roof_z)], if clear { [0.5, 0.62, 0.75] } else { [0.36, 0.37, 0.40] }, if clear && i % 4 != 0 { 7.0 } else { 0.0 });
                for k in 0..R { let (u, v) = (1.0 - k as f32 / R as f32, 1.0 - (k + 1) as f32 / R as f32); let pane = clear && (2..7).contains(&k) && i % 4 != 0; s.plain([a * u, b * u, b * v, a * v].into_iter().zip([u, u, v, v]).map(|(p, w)| p.extend(h(w))).collect::<Vec<_>>().try_into().unwrap(), if pane { [0.5, 0.62, 0.75] } else { [0.30, 0.31, 0.34] }, if pane { 7.0 } else { 0.0 }); }
                if i % 6 == 0 { for k in 0..R { let (u, v) = (1.0 - k as f32 / R as f32, 1.0 - (k + 1) as f32 / R as f32); let lo = |w: f32| (a * w).extend(h(w) - 2.6); let hi = |w: f32| (a * w).extend(h(w) - 0.2); s.bar(lo(u), lo(v), 0.28, c0, 0.0); s.bar(lo(u), hi(v), 0.14, c0, 0.0); s.bar(lo(v), hi(v), 0.14, c0, 0.0); if k > 1 && k < R - 1 { s.block(lo(v) - Vec3::Z * 0.6, vec3(1.3, 1.3, 0.18), [1.0, 0.98, 0.93], 3.0); } } }
            }
            // Banners along the rafters.
            for i in 0..14 { let y = (i as f32 - 6.5) * 6.0; for x in [-1.0, 1.0] { let p = vec3(x * 30.0, y, roof_z + 3.0); s.plain([p - vec3(0.0, 1.5, 4.5), p + vec3(0.0, 1.5, -4.5), p + vec3(0.0, 1.5, 0.0), p - vec3(0.0, 1.5, 0.0)], if i % 2 == 0 { main } else { second }, 0.0); } }
        }
    }
    // Goal posts, pylons, benches.
    for y in [-1.0, 1.0] {
        let c = [1.0, 0.80, 0.05]; let (b, w) = (y * (HL), 9.25 * 0.3048); let foot = vec3(0.0, y * (HL + 2.0), 0.0);
        s.bar(foot, foot + Vec3::Z * 2.0, 0.16, c, 0.0); s.bar(foot + Vec3::Z * 2.0, vec3(0.0, b, 3.05), 0.13, c, 0.0); s.bar(foot, foot + Vec3::Z * 1.8, 0.40, main, 0.0);
        s.bar(vec3(-w, b, 3.05), vec3(w, b, 3.05), 0.08, c, 0.0); for x in [-w, w] { s.bar(vec3(x, b, 3.05), vec3(x, b, 13.7), 0.055, c, 0.0); s.plain([vec3(x, b, 13.2), vec3(x + 0.9, b, 13.3), vec3(x + 0.9, b, 13.5), vec3(x, b, 13.6)], [1.0, 0.25, 0.05], 0.0); }
        for x in [-HW, HW] { for q in [HL, HL - 10.0 * YD] { s.block(vec3(x, y * q, 0.23), vec3(0.07, 0.07, 0.23), [1.0, 0.36, 0.02], 0.0); } }
    }
    for x in [-1.0, 1.0] { for i in -3..=3 { let p = vec3(x * (HW + 8.4), i as f32 * 6.4, 0.0); s.block(p + Vec3::Z * 0.44, vec3(0.28, 2.3, 0.04), if x < 0.0 { main } else { [0.8, 0.8, 0.82] }, 0.0); s.block(p + vec3(x * 0.3, 0.0, 0.75), vec3(0.03, 2.3, 0.16), if x < 0.0 { main } else { [0.8, 0.8, 0.82] }, 0.0); for y in [-2.0, 2.0] { s.block(p + vec3(0.0, y, 0.2), vec3(0.2, 0.05, 0.2), DARK, 0.0); } } }
    sideline(&mut s, t);
    crate::places::shell(&mut s, t, &tops, &|o| at(o).into_iter().map(|x| x.0).collect(), 2.4);
    crate::places::around(&mut s, t, &pl, out, z, [end[0].1, end[1].1], roof_z);
    if t.like == crate::teams::by("DAL") { for y in [-24.0, 24.0] { for i in 0..24 { let q = |i: usize| { let a = i as f32 / 24.0 * PI; vec3(-a.cos() * (HW + out + 4.0), y, roof_z - 4.0 + a.sin() * 22.0) }; s.bar(q(i), q(i + 1), 1.1, [0.88, 0.89, 0.91], 0.0); } } }
    s
}

/// One person standing about: what he has on, and how he stands.
struct One { top: Rgb, legs: Rgb, head: Rgb, skin: Rgb, helmet: bool, kneel: bool, folded: bool }
fn person(s: &mut Shape, p: Vec2, yaw: f32, h: f32, o: &One) {
    let f = vec2(yaw.cos(), yaw.sin()); let x = vec2(-f.y, f.x); let at = |a: f32, b: f32, z: f32| (p + x * a * h + f * b * h).extend(z * h);
    let low = if o.kneel { 0.46 } else { 0.0 }; let hip = 0.93 - low;
    for i in [-1.0, 1.0] {
        let knee = if o.kneel { if i > 0.0 { at(0.13, 0.42, 0.50) } else { at(-0.13, 0.05, 0.08) } } else { at(i * 0.13, 0.05, 0.50) }; let foot = if o.kneel { if i > 0.0 { at(0.13, 0.40, 0.05) } else { at(-0.13, -0.42, 0.08) } } else { at(i * 0.15, 0.0, 0.05) };
        s.bar(at(i * 0.09, 0.0, hip), knee, 0.082 * h, o.legs, 0.0); s.bar(knee, foot, 0.060 * h, if o.helmet { o.top } else { o.legs }, 0.0); s.block(foot + f.extend(0.0) * 0.05, vec3(0.06, 0.06, 0.045), [0.9; 3], 0.0);
        let sh = at(i * 0.20, 0.0, 1.42 - low); let (el, hand) = if o.folded { (at(i * 0.27, 0.08, 1.16 - low), at(-i * 0.05, 0.22, 1.18 - low)) } else if o.kneel { (at(i * 0.24, 0.18, 1.20 - low), at(i * 0.06, 0.34, 1.46 - low)) } else { (at(i * 0.29, -0.03, 1.15 - low), at(i * 0.27, 0.08, 0.90 - low)) };
        s.bar(sh, el, 0.055 * h, if o.helmet { o.skin } else { o.top }, 0.0); s.bar(el, hand, 0.042 * h, o.skin, 0.0);
    }
    // Trunk: hips, waist, chest and shoulders in one skin, wider than deep.
    let w = if o.helmet { 1.22 } else { 1.0 }; let rows = [(0.90, 0.155, 0.115), (1.05, 0.150, 0.110), (1.28, 0.185 * w, 0.130), (1.43, 0.205 * w, 0.115), (1.52, 0.075, 0.070)]; const M: usize = 10;
    for k in 0..4 { let q = |k: usize, i: usize| { let a = i as f32 / M as f32 * TAU; let (z, u, v) = rows[k]; at(a.cos() * u, a.sin() * v, z - low) }; for i in 0..M { let b = s.v.len(); s.plain([q(k, i), q(k, i + 1), q(k + 1, i + 1), q(k + 1, i)], if k == 0 { o.legs } else { o.top }, 0.0); for (j, g) in [(0, i), (1, i + 1), (2, i + 1), (3, i)] { let a = g as f32 / M as f32 * TAU; s.v[b + j].n = (x * a.cos() + f * a.sin()).extend(0.15).normalize().into(); } } }
    s.bar(at(0.0, 0.0, 1.48 - low), at(0.0, 0.01, 1.62 - low), 0.055 * h, o.skin, 0.0);
    let mut ball = |c: Vec3, r: Vec3, from: f32, col: Rgb, k: f32| { let q = |u: usize, v: usize| { let (a, b) = (u as f32 / 8.0 * TAU, from + (1.0 - from) * (v as f32 / 5.0)); let b = b * PI - PI * 0.5; vec3(a.cos() * b.cos(), a.sin() * b.cos(), b.sin()) }; for u in 0..8 { for v in 0..5 { let g = [q(u, v), q(u + 1, v), q(u + 1, v + 1), q(u, v + 1)]; let b = s.v.len(); s.plain(g.map(|n| c + (x * n.x * r.x + f * n.y * r.y).extend(n.z * r.z) * h), col, k); for j in 0..4 { s.v[b + j].n = (x * g[j].x + f * g[j].y).extend(g[j].z).into(); } } } };
    let c = at(0.0, 0.02, 1.72 - low); if !o.helmet { ball(c, vec3(0.078, 0.098, 0.118), 0.0, o.skin, 0.0); ball(c + Vec3::Z * 0.012, vec3(0.088, 0.108, 0.118), 0.56, o.head, 0.0); } else { ball(c + Vec3::Z * 0.01, vec3(0.125, 0.150, 0.140), 0.0, o.head, 10.0); s.bar(at(-0.08, 0.17, 1.67 - low), at(0.08, 0.17, 1.67 - low), 0.012, [0.3; 3], 0.0); s.bar(at(-0.08, 0.17, 1.72 - low), at(0.08, 0.17, 1.72 - low), 0.012, [0.3; 3], 0.0); }
}
/// Everyone and everything between the field and the wall.
fn sideline(s: &mut Shape, t: &Team) {
    let mut n = 77u32; let mut dice = || { n ^= n << 13; n ^= n >> 17; n ^= n << 5; (n >> 8) as f32 / 16777216.0 };
    let skins: [Rgb; 5] = [[0.80, 0.60, 0.47], [0.62, 0.42, 0.30], [0.42, 0.27, 0.18], [0.30, 0.19, 0.13], [0.70, 0.50, 0.38]]; let grey: Rgb = [0.72, 0.73, 0.75];
    for x in [-1.0f32, 1.0] {
        let home = x < 0.0; let (jersey, pants, shell) = if home { (t.home.jersey, t.home.pants, t.shell) } else { ([0.93, 0.93, 0.94], [0.70, 0.72, 0.75], [0.62, 0.64, 0.68]) };
        // Players and coaches crowd the middle of the bench area.
        for _ in 0..30 { let y = (dice() + dice() - 1.0) * 25.0; let p = vec2(x * (HW + 4.6 + dice() * 2.9), y); let coach = dice() < 0.30; let k = skins[(dice() * 4.99) as usize]; let yaw = if home { 0.0 } else { PI } + (dice() - 0.5) * 1.5;
            person(s, p, yaw, 0.96 + dice() * 0.10, &if coach { One { top: if dice() < 0.6 { t.main().map(|c| c * 0.8) } else { [0.13, 0.13, 0.15] }, legs: if dice() < 0.5 { [0.62, 0.55, 0.42] } else { [0.12, 0.12, 0.14] }, head: if dice() < 0.7 { t.main() } else { [0.1, 0.08, 0.07] }, skin: k, helmet: false, kneel: false, folded: dice() < 0.6 } } else { One { top: jersey, legs: pants, head: shell, skin: k, helmet: true, kneel: false, folded: dice() < 0.25 } }); }
        // Drinks, trunks and big fans behind the benches.
        for i in -2..=2 { let y = i as f32 * 10.4 + 2.6; s.block(vec3(x * (HW + 10.0), y, 0.42), vec3(0.45, 0.9, 0.42), [0.13, 0.14, 0.16], 0.0); for k in 0..2 { let q = vec3(x * (HW + 10.0), y - 0.35 + k as f32 * 0.7, 0.84); s.bar(q, q + Vec3::Z * 0.52, 0.21, [0.98, 0.42, 0.05], 0.0); s.bar(q + Vec3::Z * 0.52, q + Vec3::Z * 0.60, 0.22, [0.95; 3], 0.0); } }
        for y in [-19.0, 19.0] { let q = vec3(x * (HW + 10.0), y * 1.25, 0.0); s.block(q + Vec3::Z * 0.75, vec3(0.5, 0.95, 0.75), t.main().map(|c| c * 0.7), 0.0); s.block(q + Vec3::Z * 1.56, vec3(0.55, 1.0, 0.06), [0.85; 3], 0.0); }
        // Yard markers and the chains.
        for i in -4..=4 { let y = i as f32 * 10.0 * YD; let q = vec3(x * (HW + 2.0), y, 0.0); s.block(q + Vec3::Z * 0.36, vec3(0.05, 0.22, 0.36), [1.0, 0.42, 0.04], 0.0); }
        // Photographers in the corners.
        for y in [-1.0f32, 1.0] { for i in 0..5 { let p = vec2(x * (HW - 1.0 - i as f32 * 2.7 - dice()), y * (HL + 9.6 + dice() * 1.4)); let yaw = (-p.y).atan2(-p.x * 0.5); person(s, p, yaw, 0.97, &One { top: if i % 2 == 0 { [0.10, 0.30, 0.62] } else { [0.12; 3] }, legs: [0.16, 0.17, 0.20], head: [0.12, 0.09, 0.07], skin: skins[i % 5], helmet: false, kneel: true, folded: false }); let f = vec2(yaw.cos(), yaw.sin()); let q = (p + f * 0.36).extend(1.02); s.block(q, vec3(0.08, 0.08, 0.07), [0.06; 3], 0.0); s.bar(q, q + f.extend(0.0) * 0.42, 0.055, [0.92; 3], 0.0); } }
        // Guards along the wall.
        for i in -5..=5 { let y = i as f32 * 9.6 + dice() * 3.0; if y.abs() < 26.0 { continue; } person(s, vec2(x * (HW + 11.9), y), if home { PI } else { 0.0 } + PI, 0.98, &One { top: [0.95, 0.78, 0.05], legs: [0.10, 0.10, 0.12], head: [0.08; 3], skin: skins[(dice() * 4.99) as usize], helmet: false, kneel: false, folded: true }); }
        // A camera on a cart.
        let y = 14.0 * x; let q = vec3(x * (HW + 5.0), y + 14.0, 0.0); s.block(q + Vec3::Z * 0.35, vec3(0.7, 1.2, 0.25), [0.15, 0.15, 0.17], 0.0); for w in [-0.9, 0.9] { for v in [-0.6, 0.6] { let c = q + vec3(v, w, 0.22); s.bar(c - Vec3::X * 0.08, c + Vec3::X * 0.08, 0.22, [0.05; 3], 0.0); } } s.bar(q + Vec3::Z * 0.6, q + Vec3::Z * 2.3, 0.07, grey, 0.0); s.block(q + Vec3::Z * 2.45, vec3(0.38, 0.17, 0.18), [0.08; 3], 0.0); s.bar(q + vec3(-x * 0.38, 0.0, 2.45), q + vec3(-x * 0.75, 0.0, 2.45), 0.12, [0.05; 3], 0.0);
    }
}
