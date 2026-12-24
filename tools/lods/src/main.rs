//! Lighter copies of the players and the other helmets, for anyone who isn't close: run in tools/lods, writes assets/lods.bin.
use fourthgoal::{body::Rig, helm};
use meshopt::*;
/// Fewer triangles out of these, over the same corners.
fn thin(verts: &[u8], tris: &[u32], share: f32, least: usize) -> Vec<u32> {
    let v = VertexDataAdapter::new(verts, 32, 0).unwrap(); let want = ((tris.len() as f32 * share) as usize).max(least * 3).min(tris.len()) / 3 * 3;
    let r = simplify(tris, &v, want, 1.0, SimplifyOptions::None, None); if r.is_empty() { tris.to_vec() } else { r }
}
/// Only the corners that are used, in the order they are.
fn pack(verts: &[u8], tris: &[u32]) -> (Vec<u8>, Vec<u32>) {
    let mut at = std::collections::HashMap::new(); let mut v = vec![]; let i = tris.iter().map(|t| *at.entry(*t).or_insert_with(|| { v.extend_from_slice(&verts[*t as usize * 32..][..32]); (v.len() / 32 - 1) as u32 })).collect(); (v, i)
}
fn main() {
    let rig = Rig::load(); let l = &rig.lods[0]; let all: Vec<u32> = l.index.iter().map(|x| *x as u32).collect(); let mut o: Vec<u8> = vec![]; let mut put = |x: u32| o.extend(x.to_le_bytes()); let mut out = vec![];
    for (share, least) in [(0.30, 60), (0.095, 24), (0.042, 12)] {
        let mut t = vec![]; for &(p, a, n) in &l.runs { let r = &all[a as usize..(a + n) as usize]; let r = thin(&l.verts, r, share, least); let r = optimize_vertex_cache(&r, l.verts.len() / 32); if share > 0.2 { println!("part {p}: {} -> {}", n / 3, r.len() / 3); } t.extend(r); }
        let (v, i) = pack(&l.verts, &t); println!("{} corners, {} triangles", v.len() / 32, i.len() / 3); put(v.len() as u32 / 32); put(i.len() as u32); out.push((v, i));
    }
    let h = helm::make(&rig); let mut t: Vec<u32> = vec![]; let mut at = vec![]; for (a, n) in h.shells.iter().chain(&h.masks) { let s = t.len(); if *n > 0 { t.extend(thin(&h.verts, &h.index[*a as usize..(*a + *n) as usize], 0.12, 500)); } at.push((s as u32, (t.len() - s) as u32)); println!("helmet piece {} -> {}", n / 3, (t.len() - s) / 3); }
    let (v, i) = pack(&h.verts, &t); println!("helmets {} corners, {} triangles", v.len() / 32, i.len() / 3); put(v.len() as u32 / 32); put(i.len() as u32); for (a, n) in at { put(a); put(n); } out.push((v, i));
    for (v, i) in out { assert!(v.len() / 32 < 65536); o.extend(&v); for x in i { o.extend((x as u16).to_le_bytes()); } if o.len() % 4 != 0 { o.extend([0, 0]); } }
    std::fs::write("../../assets/lods.bin", &o).unwrap(); println!("{} KB", o.len() / 1024);
}
