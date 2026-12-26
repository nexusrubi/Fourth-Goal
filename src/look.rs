//! How a player looks: his team's uniform and his own drip.
use crate::teams::{all, hex, Kit, Rgb, Team};
use serde::{Deserialize, Serialize};

/// Places in the list of colors the shader reads.
pub const SLOTS: usize = 37;
pub const SKIN: [&str; 8] = ["F1C9A5", "E0AC7E", "C68A5C", "A66B42", "8A5636", "6E4128", "4F2D1C", "382015"];
pub fn color_name(c: usize) -> &'static str { if c >= crate::teams::OWN { "Custom" } else { COLORS[c.min(11)].0 } }
pub const COLORS: [(&str, &str); 12] = [("Team", ""), ("White", "F2F3F5"), ("Black", "111114"), ("Red", "D01628"), ("Blue", "1C5FD0"), ("Green", "17803D"), ("Gold", "E2B13C"), ("Orange", "F2650F"), ("Purple", "6B2FC4"), ("Pink", "FF5FA8"), ("Volt", "D8FF2E"), ("Chrome", "C9CFD6")];
pub const VISORS: [&str; 11] = ["None", "Clear", "Smoke", "Black", "Gold", "Blue", "Pink", "Rainbow", "Ruby", "Emerald", "Frost"];
pub const MOUTHS: [&str; 17] = ["None", "White", "Black", "Red", "Gold grill", "Volt", "Pink", "Team", "Iced out", "Blue", "Fangs", "Flame", "Camo", "Diamond grill", "Shark", "Galaxy", "Toxic"];
pub const HAIRS: [&str; 25] = ["Bald", "Fade", "Long dreads", "Short dreads", "Braids", "Afro", "Long hair", "Curls", "Ponytail", "Mohawk", "Twists", "Cornrows", "Waves", "High top", "Man bun", "Two braids", "Tied dreads", "Mullet", "Frohawk", "Messy curls", "Curly top", "Curly mullet", "Middle part", "Textured crop", "Side part"];
pub const HAIR_COLS: [&str; 7] = ["Black", "Brown", "Blond", "Red", "Grey", "Platinum", "Pink"];
/// How soft and how muscled each body is.
pub const BODIES: [(&str, f32, f32); 5] = [("Slim", 0.0, 0.42), ("Lean", 0.02, 0.62), ("Standard", 0.05, 0.72), ("Muscle", 0.05, 1.15), ("Heavy", 0.42, 0.30)];
pub const GLOVES: [&str; 25] = ["None", "Classic", "Striped", "Camo", "Two tone", "Chrome", "Padded", "Bolt", "Flames", "Tiger", "Drip", "Carbon", "Ice", "Team palms", "Checker", "Scales", "Bones", "Galaxy", "Leopard", "Toxic", "24K gold", "Vapor", "Ribbed", "Splatter", "Barbed"];
pub const SLEEVES: [&str; 20] = ["Full", "Half", "Forearm", "Rings", "Camo", "Fade", "Padded", "Wave", "Drip", "Bolts", "Scales", "Flames", "Carbon", "Checker", "Stars", "Splatter", "Galaxy", "Lightning", "Leopard", "24K gold"];
/// Ink on his bare arms.
pub const INKS: [&str; 12] = ["None", "Bands", "Tribal", "Geometric", "Waves", "Full sleeve", "His name", "Roses", "Skulls and roses", "Koi scales", "Feathers", "Stars and smoke"];
/// What he wears on his calves.
pub const CALVES: [&str; 15] = ["Team rings", "Plain", "Compression", "Camo", "Bolts", "Fade", "Scales", "Flames", "Taped", "Leopard", "Lightning", "Galaxy", "Bare legs", "Leg sleeves", "One leg sleeve"];
pub const BOOTS: [&str; 14] = ["Classic", "Speed", "High top", "Strapped", "Spatted", "Sock knit", "Chrome", "Flames", "Splatter", "Retro", "Galaxy", "24K gold", "Leopard", "Ice"];
/// Round his neck, on his head and on his wrists.
pub const NECKS: [&str; 7] = ["None", "Shiesty", "Half mask", "Neck gaiter", "Turtleneck", "Gold chain", "Iced chain"];
pub const WRAPS: [&str; 4] = ["None", "Headband", "Skull cap", "Tied band"];
pub const WRISTS: [&str; 6] = ["None", "Tape", "Sweatband", "Play sheet", "Arm wrap", "Triple bands"];
/// How a knee or elbow brace is built.
pub const BRACES: [&str; 3] = ["Hinged", "Sleeve", "Straps"];
pub const SIDES: [&str; 4] = ["None", "Left", "Right", "Both"];
#[derive(Clone, PartialEq, Debug, Serialize, Deserialize)]
#[serde(default)]
pub struct Look { pub first: String, pub last: String, pub num: u32, pub skin: usize, /** His own tone, when it is known. */ pub tone: String, /** Feet and inches as inches. */ pub height: u32, pub weight: u32, pub visor: usize, pub mouth: usize, pub sleeves: usize, pub sleeve_col: usize, pub gloves: usize, pub bands: usize, pub band_col: usize, pub towel: usize, pub hair: usize, pub hair_col: usize, pub cleats: usize, pub socks: usize, pub black: bool, pub tights: usize, /** Which of `BODIES`. */ pub body: usize, /** The mouthpiece swings from the facemask instead of being in. */ pub hang: bool, /** No gloves. */ pub bare: bool, pub glove_kind: usize, pub glove_col2: usize, pub sleeve_kind: usize, pub sleeve_col2: usize, pub no_towel: bool, pub no_helmet: bool, /** Which of `helm::SHELLS`, and which of `helm::MASKS`. */ pub helmet: usize, pub mask: usize, /** Braces on his knees and elbows: left, right or both, which of `BRACES`, and their color. */ pub knee: usize, pub elbow: usize, pub brace: usize, pub brace_col: usize, /** Which of `BOOTS`, `CALVES` and `INKS`. */ pub boot: usize, pub calf: usize, pub ink: usize, /** The second color of his cleats; team is picked to suit. */ pub boot_col2: usize, /** Which of `NECKS`, `WRAPS` and `WRISTS`, and their colors; the wrists left, right or both. */ pub neck: usize, pub neck_col: usize, pub wrap: usize, pub wrap_col: usize, pub wrist: usize, pub wrist_on: usize, pub wrist_col: usize }
impl Default for Look { fn default() -> Self { Look { first: String::new(), last: String::new(), num: 1, skin: 4, tone: String::new(), height: 73, weight: 205, visor: 2, mouth: 1, sleeves: 2, sleeve_col: 1, gloves: 1, bands: 1, band_col: 2, towel: 1, hair: 2, hair_col: 0, cleats: 1, socks: 0, black: true, tights: 0, body: 3, hang: true, bare: false, glove_kind: 1, glove_col2: 0, sleeve_kind: 0, sleeve_col2: 0, no_towel: false, no_helmet: false, helmet: 1, mask: 0, knee: 0, elbow: 0, brace: 0, brace_col: 2, boot: 0, calf: 0, ink: 0, boot_col2: 0, neck: 0, neck_col: 2, wrap: 0, wrap_col: 0, wrist: 0, wrist_on: 3, wrist_col: 1 } } }
impl Look {
    /// Whether everything in it is something there is. For a look that came from someone else.
    pub fn sound(&self) -> bool {
        let c = |c: usize| c < 12 || (crate::teams::OWN..crate::teams::OWN * 2).contains(&c); let hex = |s: &str| s.is_empty() || s.len() == 6 && s.bytes().all(|b| b.is_ascii_hexdigit());
        [self.sleeve_col, self.gloves, self.band_col, self.towel, self.cleats, self.socks, self.tights, self.glove_col2, self.sleeve_col2, self.brace_col, self.boot_col2, self.neck_col, self.wrap_col, self.wrist_col].into_iter().all(c) && hex(&self.tone) && self.first.chars().count() < 20 && self.last.chars().count() < 20 && self.num < 100 && (60..90).contains(&self.height) && (120..420).contains(&self.weight)
        && [(self.skin, SKIN.len()), (self.visor, VISORS.len()), (self.mouth, MOUTHS.len()), (self.sleeves, 4), (self.bands, 4), (self.hair, HAIRS.len()), (self.hair_col, HAIR_COLS.len()), (self.body, BODIES.len()), (self.glove_kind, GLOVES.len()), (self.sleeve_kind, SLEEVES.len()), (self.helmet, crate::helm::SHELLS.len()), (self.mask, crate::helm::MASKS.len()), (self.knee, 4), (self.elbow, 4), (self.brace, BRACES.len()), (self.boot, BOOTS.len()), (self.calf, CALVES.len()), (self.ink, INKS.len()), (self.neck, NECKS.len()), (self.wrap, WRAPS.len()), (self.wrist, WRISTS.len()), (self.wrist_on, 4)].iter().all(|(i, n)| i < n)
    }
    pub fn tall(&self) -> f32 { self.height as f32 * 0.0254 / 1.93 }
    /// How much bulkier than the lean body he was sculpted as.
    pub fn heft(&self) -> f32 { let lean = 205.0 * (self.height as f32 / 74.0).powi(2); let b = BODIES[self.body.min(4)]; (b.1 + ((self.weight as f32 / lean - 1.0) / 0.62).clamp(-0.05, 0.85) * if self.body == 3 { 0.35 } else { 1.0 }).clamp(-0.06, 0.82) }
    /// How much muscle is on his arms, legs, chest and back.
    pub fn buff(&self) -> f32 { BODIES[self.body.min(4)].2 }
}
/// Everything the shader needs to dress one player.
#[derive(Clone, PartialEq)]
pub struct Dress { pub col: [[f32; 4]; SLOTS], pub hide: i32, pub num: u32, pub name: [i32; 14], pub logo: usize, pub flip: bool, pub band: bool, /** Which cut, or -1 for none that stands off his head. */ pub hair: i32, pub buff: f32, /** Knees, elbows and kind, for the shader. */ pub brace: i32, pub open: bool, pub helm: [usize; 2] }
pub fn letter(c: char) -> i32 { match c.to_ascii_uppercase() { d @ '0'..='9' => d as i32 - 48, d @ 'A'..='Z' => d as i32 - 55, '-' => 36, '.' => 37, '\'' => 38, _ => 39 } }
/// `kit` is which of the team's outfits: see KITS.
pub fn dress(team: usize, kit: usize, l: &Look) -> Dress {
    let t: &Team = &all()[team]; let w = t.worn(kit); let k: &Kit = &w.kit;
    let pick = |c: usize, own: Rgb| crate::teams::own(c).unwrap_or_else(|| if c == 0 { own } else { hex(COLORS[c.min(11)].1) });
    let mut col = [[0.0, 0.0, 0.0, 1.0]; SLOTS];
    let mut set = |i: usize, c: Rgb, a: f32| col[i] = [c[0], c[1], c[2], a];
    set(0, k.jersey, 1.0 + k.weave as f32); set(1, k.num, 1.0); set(2, k.edge, 1.0); set(3, k.sleeve[0], k.cut[0] as f32); set(4, k.sleeve[1], 1.0);
    set(5, k.pants, k.cut[1] as f32); let [two, gap] = k.trim(); set(30, two, 1.0); set(31, gap, 1.0); set(9, k.block(), 1.0); set(6, k.stripe, 1.0); set(7, k.socks, 1.0); set(8, pick(l.socks, k.socks), l.calf.min(14) as f32);
    set(10, w.shell, 1.0); set(11, w.band.unwrap_or(w.shell), if w.band.is_some() { 1.0 } else { 0.0 }); set(12, w.mask, 1.0);
    set(13, if l.bare { if l.tone.is_empty() { hex(SKIN[l.skin.min(7)]) } else { hex(&l.tone) } } else { pick(l.gloves, k.sleeve[0]) }, if l.bare { 0.0 } else { l.glove_kind.clamp(1, 24) as f32 }); set(27, pick(l.glove_col2, k.jersey), 1.0); set(28, pick(l.sleeve_col2, k.jersey), l.ink.min(11) as f32); set(14, k.jersey, 1.0);
    set(15, if l.tone.is_empty() { hex(SKIN[l.skin.min(7)]) } else { hex(&l.tone) }, if l.black { 1.0 } else { 0.0 });
    let sl = pick(l.sleeve_col, k.sleeve[0]); let sk = (l.sleeve_kind.min(19) + 1) as f32; set(16, sl, (l.sleeves & 1) as f32 * sk); set(17, sl, (l.sleeves >> 1 & 1) as f32 * sk);
    let (knee, elbow, kind) = (l.knee.min(3), l.elbow.min(3), l.brace.min(2)); let bands = l.bands & !elbow; let bc = pick(l.brace_col, k.jersey); set(32, bc, (knee | kind << 2) as f32); set(33, bc, (elbow | kind << 2) as f32); set(18, pick(l.band_col, k.sleeve[0]), bands as f32); set(19, pick(l.cleats, k.jersey), l.boot.min(13) as f32); { let (a, b) = (pick(l.cleats, k.jersey), k.sleeve[0]); let far = |x: [f32; 3]| (0..3).map(|i| (a[i] - x[i]).abs()).sum::<f32>(); set(20, if l.boot_col2 > 0 { pick(l.boot_col2, b) } else if far(b) > 0.5 { b } else { *[k.jersey, k.pants, [0.03; 3]].iter().find(|x| far(**x) > 0.5).unwrap_or(&[0.9; 3]) }, 1.0); }
    let v = [("000000", 0.0), ("BFD4E0", 0.16), ("1A1D22", 0.72), ("050507", 0.96), ("C98A1E", 0.80), ("1F62C8", 0.80), ("D9479A", 0.78), ("7A3FE0", 1.80), ("B00A1E", 0.84), ("0A8F45", 0.82), ("CFEFFF", 0.60)][l.visor.min(10)]; set(21, hex(v.0), v.1);
    let mc = if l.mouth == 7 { k.sleeve[0] } else { hex(["F4F4F4", "F4F4F4", "131316", "D01628", "E8B23A", "D8FF2E", "FF5FA8", "", "DCE6F0", "2C7BFF", "9C0A14", "F2650F", "4E6B2E", "E8F4FF", "20262E", "3A1460", "0C2A10"][l.mouth.min(16)]) }; set(22, mc, match l.mouth { 4 => 1.0, 8 => 2.0, 10 => 3.0, 11 => 4.0, 12 => 5.0, k @ 13..=16 => k as f32 - 7.0, _ => 0.0 });
    set(26, if l.mouth == 2 { [0.9; 3] } else { hex("131316") }, 1.0);
    set(23, pick(l.towel, k.jersey), 1.0); set(24, hex(["1A1310", "4A2D18", "C9A45C", "A33A1C", "8F9398", "E9E4D6", "FF7AB8"][l.hair_col.min(6)]), match l.hair { 0 => 0.0, 12 => 2.0, _ => 1.0 });
    set(25, pick(l.tights, k.jersey), if l.tights > 0 { 1.0 } else { 0.0 });
    set(34, if l.neck == 5 { hex("E8B23A") } else if l.neck == 6 { hex("DCE6F0") } else { pick(l.neck_col, k.jersey) }, l.neck.min(6) as f32); set(35, pick(l.wrap_col, k.jersey), l.wrap.min(3) as f32); set(36, pick(l.wrist_col, k.jersey), l.wrist.min(5) as f32);
    // Eyes and beard are his own, but always the same for him.
    let own = l.first.bytes().chain(l.last.bytes()).fold(2166136261u32, |h, b| (h ^ b as u32).wrapping_mul(16777619)); let own = own ^ own >> 13; let dark = col[15][..3].iter().sum::<f32>() < 1.75;
    let eye = if dark { ["3B2314", "2E1A10", "4A2C18", "3B2314"] } else { ["5B7F9C", "6B4A2A", "5E7350", "4A2C18"] }[(own % 4) as usize]; let e = hex(eye); col[29] = [e[0], e[1], e[2], [0.0, 0.30, 0.55, 0.80, 0.95, 0.42][(own >> 4) as usize % 6]];
    let mut hide = 0; for (p, on) in [(19, l.visor > 0 && !l.no_helmet), (20, l.mouth > 0 && !l.hang), (23, l.mouth > 0 && l.hang && !l.no_helmet), (21, !l.no_towel), (22, false), (6, bands > 0), (11, false), (15, !l.no_helmet), (16, !l.no_helmet && l.mask != 5), (17, !l.no_helmet), (18, !l.no_helmet)] { if !on { hide |= 1 << p; } }
    let mut name = [39; 14]; for (i, c) in l.last.chars().take(14).enumerate() { name[i] = letter(c); }
    Dress { col, hide, num: l.num % 100, name, logo: team, flip: t.flip, band: w.band.is_some(), hair: if l.hair < 2 || l.no_helmet && (l.neck == 1 || l.wrap == 2) { -1 } else { l.hair.min(HAIRS.len() - 1) as i32 }, buff: l.buff(), brace: { let s = match l.sleeve_kind { 1 => 2, 2 => 3, _ => 1 }; (if knee | elbow > 0 { knee | elbow << 2 | kind << 4 } else { 0 } | l.boot.min(13) << 8 | (l.sleeves & 1) * s << 12 | (l.sleeves >> 1 & 1) * s << 14 | l.neck.min(6) << 16 | l.wrap.min(3) << 20 | l.wrist.min(5) << 23 | l.wrist_on.min(3) << 26) as i32 }, open: l.no_helmet, helm: if l.no_helmet { [0; 2] } else { [l.helmet.min(6), l.mask.min(7)] } }
}
