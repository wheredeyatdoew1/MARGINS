//! What each part of a unit can have of its own beside the paint all of it has: colours, a pattern that goes over just
//! this part, and something written on it. And the skeleton, which belongs to whoever the unit is.

use crate::canvas;
use crate::forge::{Block, FRAME, GLASS, HEADS, Joints, Kit, LIGHT, MAKES, METAL, Paint, Rgb, SOLE, TRIM};
use serde::{Deserialize, Serialize};
use std::path::Path;
use std::sync::{Arc, Mutex};

pub const PARTS: [&str; 11] = ["HEAD", "TORSO", "WAIST", "SHOULDERS", "UPPER ARMS", "FOREARMS", "HANDS", "THIGHS", "KNEES", "SHINS", "FEET"];
pub const HEAD: usize = 0;
pub const TORSO: usize = 1;
pub const WAIST: usize = 2;
const SHOULDERS: usize = 3;
const UPPER: usize = 4;
const FORE: usize = 5;
pub const HANDS: usize = 6;
const THIGHS: usize = 7;
const KNEES: usize = 8;
pub const SHINS: usize = 9;
const FEET: usize = 10;

/// What can stand on a part.
pub const TEXTS: [&str; 5] = ["AS IT COMES", "NOTHING", "PLAYER'S NAME", "TEAM'S NAME", "NUMBER"];
pub const AS_IT_COMES: u8 = 0;
pub const NAME: u8 = 2;
pub const TEAM: u8 = 3;
pub const NUMBER: u8 = 4;
/// Or the club's crest, in place of whatever comes there: wherever there is room for it, or only on one side of two (in
/// front or behind, left or right) with the other as it comes. Not one of [`TEXTS`]: it has a page of its own.
pub const CREST: u8 = 5;
pub const CREST_A: u8 = 6;
pub const CREST_B: u8 = 7;
/// So many steps each way it can be moved, and made larger or smaller; and how long one is (m, and by how much).
pub const STEPS: i8 = 12;
const STEP: f64 = 0.008;
const LARGER: f64 = 1.09;

/// What a part has of its own (empty: what all of the unit has).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct Coat {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub base: Option<Rgb>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub second: Option<Rgb>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub third: Option<Rgb>,
    /// What is written on it.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub ink: Option<Rgb>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub pattern: Option<u8>,
    pub text: u8,
    /// How far its crest has been moved: across (outwards, ahead, or to the right), up, and how much larger it is.
    #[serde(skip_serializing_if = "still")]
    pub moved: [i8; 3],
}
fn still(m: &[i8; 3]) -> bool {
    *m == [0; 3]
}

impl Coat {
    pub const NONE: Coat = Coat { base: None, second: None, third: None, ink: None, pattern: None, text: AS_IT_COMES, moved: [0; 3] };
}

impl Coat {
    /// On which of the two sides of this part there is a crest. (The head comes with one on both.)
    pub fn crests(&self, part: usize) -> [bool; 2] {
        match self.text { CREST => [true; 2], CREST_A => [true, false], CREST_B => [false, true], AS_IT_COMES => [part == HEAD; 2], _ => [false; 2] }
    }
    /// The same with one of these sides put on or taken off. What was written there goes with it.
    pub fn crested(mut self, part: usize, sides: [bool; 2]) -> Coat {
        self.text = match sides { [true, true] => CREST, [true, false] => CREST_A, [false, true] => CREST_B, _ if part == HEAD => 1, _ => AS_IT_COMES };
        if self.text == CREST && part == HEAD {
            self.text = AS_IT_COMES;
        }
        if sides == [false; 2] {
            self.moved = [0; 3];
        }
        self
    }
}

pub type Coats = [Coat; PARTS.len()];

/// Whether what stands on this part looks ahead (or behind), and whether there are two of it.
pub fn in_front(part: usize) -> bool {
    matches!(part, TORSO | WAIST | THIGHS | KNEES)
}
pub fn pair(part: usize) -> bool {
    !matches!(part, HEAD | TORSO | WAIST)
}

/// What a skeleton can be, from the lightest to the darkest.
pub const BONES: [&str; 6] = ["WHITE", "LIGHT GRAY", "GRAY", "DARK GRAY", "DARKER GRAY", "BLACK"];
pub const SHADES: [Rgb; 6] = [[0xe4, 0xe5, 0xe8], [0xb0, 0xb3, 0xba], [0x7e, 0x81, 0x89], [0x50, 0x53, 0x5b], [0x2f, 0x31, 0x38], [0x15, 0x16, 0x1a]];

impl Paint {
    /// Whether this part has anything of its own.
    pub fn own(&self, part: usize) -> bool {
        self.parts[part] != Coat::default()
    }
    /// Which of the unit's materials a part has: the first for whatever has nothing of its own.
    pub fn coat(&self, part: usize) -> u8 {
        if self.own(part) { 1 + (0..part).filter(|k| self.own(*k)).count() as u8 } else { 0 }
    }
    /// What this part is painted with, as if all of it were.
    pub fn over(&self, part: usize) -> Paint {
        let c = &self.parts[part];
        let ink = c.ink.unwrap_or(self.number);
        Paint { base: c.base.unwrap_or(self.base), second: c.second.unwrap_or(self.second), third: c.third.unwrap_or(self.third), pattern: c.pattern.unwrap_or(self.pattern), number: ink, ..*self }
    }
    /// The same on whoever has a skeleton like this.
    pub fn on(self, bones: u8) -> Paint {
        Paint { bones: Some(bones), ..self }
    }
}

/// Which of [`PARTS`] a block belongs to.
pub fn part_of(b: &Block, j: &Joints) -> usize {
    let mid = b.pts.iter().map(|p| p[1]).sum::<f64>() / b.pts.len().max(1) as f64;
    match (&b.bone[..3], b.slot) {
        ("hea", _) => HEAD,
        ("pel", _) => WAIST,
        ("che", 0) => HEAD,
        ("che", _) => TORSO,
        ("arm", 2) => SHOULDERS,
        ("arm", _) => UPPER,
        ("for", _) => FORE,
        ("han", _) => HANDS,
        ("thi", _) => THIGHS,
        ("shi", _) if mid > j.knee - 0.03 => KNEES,
        ("shi", _) => SHINS,
        _ => FEET,
    }
}

/// Where a part is with the arms down: ahead, up and out from the middle, from where to where.
#[derive(Debug, Clone, Copy)]
pub struct Frame {
    pub x: [f64; 2],
    pub y: [f64; 2],
    pub z: [f64; 2],
}
impl Frame {
    pub fn mid(&self) -> [f64; 3] {
        [self.x, self.y, self.z].map(|v| 0.5 * (v[0] + v[1]))
    }
    /// How much larger a pattern is drawn than on the whole of a unit, so that all of it goes over this part.
    pub fn more(&self, shoulder: f64) -> f64 {
        (0.80 * shoulder / (self.y[1] - self.y[0]).max(0.05)).min(9.0)
    }
    /// How far out its middle is (0: there is only one of it).
    pub fn out(&self) -> f64 {
        if self.z[0] > -0.01 { 0.5 * (self.z[0] + self.z[1]) } else { 0.0 }
    }
}

/// Where something is written: ahead or behind (`front`), or on the outer side; its middle; along the part instead of
/// across it; and how high a capital is.
#[derive(Debug, Clone, Copy)]
pub struct Place {
    pub front: bool,
    pub at: [f64; 3],
    pub along: bool,
    pub cap: f64,
}

/// Where a crest is, how large, and on which sides of its part.
#[derive(Debug, Clone, Copy)]
pub struct Crest {
    pub place: Place,
    pub size: f64,
    pub sides: [bool; 2],
}

/// Where the sign on each kind of a head is: up from the neck, ahead, and how large.
pub const ON_HEADS: [(f64, f64, f64); HEADS.len()] = [(0.170, -0.040, 0.085), (0.178, -0.036, 0.105), (0.150, -0.02, 0.001), (0.150, -0.030, 0.085), (0.156, -0.055, 0.060), (0.150, -0.030, 0.075), (0.140, -0.030, 0.078), (0.186, -0.022, 0.064), (0.134, 0.030, 0.070), (0.194, 0.080, 0.056), (0.132, -0.040, 0.060), (0.142, -0.010, 0.070), (0.130, 0.050, 0.056), (0.060, 0.000, 0.090), (0.176, -0.010, 0.060), (0.165, -0.085, 0.044), (0.160, 0.010, 0.050), (0.150, -0.020, 0.001), (0.118, -0.020, 0.080), (0.126, 0.020, 0.075)];
/// How large the number is on the chest of each make, and how far under the shoulders.
pub const ON_CHESTS: [(f64, f64); MAKES.len()] = [(0.205, 0.064), (0.250, 0.060), (0.150, 0.066), (0.150, 0.060), (0.225, 0.044), (0.190, 0.070), (0.135, 0.040), (0.190, 0.042), (0.125, 0.070), (0.130, 0.056)];
/// The same on the plate of its shoulder: how large, how far up, how far ahead.
pub const ON_SLEEVES: [(f64, f64, f64); MAKES.len()] = [(0.128, -0.070, 0.0), (0.170, -0.105, 0.0), (0.084, -0.010, -0.030), (0.068, 0.006, 0.0), (0.165, -0.012, 0.000), (0.150, -0.040, 0.000), (0.085, 0.004, -0.010), (0.130, -0.010, 0.000), (0.085, 0.016, 0.000), (0.075, 0.030, 0.000)];

impl Kit {
    /// The crest of this part, if it isn't just what comes there. (Of two sides the first is the one in front, or the left.)
    pub fn crest(&self, part: usize, coat: &Coat) -> Option<Crest> {
        let sides = coat.crests(part);
        if sides == [false; 2] || part == HEAD && coat.text == AS_IT_COMES && still(&coat.moved) {
            return None;
        }
        let [across, up, more] = coat.moved.map(|v| v.clamp(-STEPS, STEPS) as f64);
        let (mut place, mut size) = (self.place(part, 1.0), 0.0);
        size += place.cap * [1.0, 0.92, 1.0, 1.15, 1.15, 1.15, 1.0, 1.05, 1.0, 1.15, 1.0][part];
        if part == HEAD {
            let (hy, hx, hs) = ON_HEADS[self.spec.map_or(0, |s| s.0[0]) as usize % HEADS.len()];
            (place.front, place.at, size) = (false, [hx, self.j.neck + 0.012 + hy, 0.0], hs.max(0.05));
        }
        place.at[if place.front { 2 } else { 0 }] += across * STEP;
        place.at[1] += up * STEP;
        Some(Crest { place, size: size * (0..more.abs() as u32).fold(1.0, |s, _| if more > 0.0 { s * LARGER } else { s / LARGER }), sides })
    }

    /// A corner of a block with the arms down.
    fn down(&self, b: &Block, p: [f64; 3]) -> [f64; 3] {
        let j = &self.j;
        if !matches!(&b.bone[..3], "arm" | "for" | "han") {
            return p;
        }
        let (dy, dz) = (p[1] - j.shoulder, p[2].abs() - j.shoulder_z);
        const R: f64 = std::f64::consts::FRAC_1_SQRT_2;
        [p[0], j.shoulder + R * (dy - dz), p[2].signum() * (j.shoulder_z + R * (dy + dz))]
    }

    /// Whether nothing of this part is ever painted by the uniform: then its bare metal takes a colour of its own.
    pub fn bare(&self, part: usize) -> bool {
        !self.blocks.iter().any(|b| b.what == 0 && part_of(b, &self.j) == part)
    }

    pub fn frame(&self, part: usize) -> Frame {
        let bare = self.bare(part);
        let shows = |b: &Block| matches!(b.what, 0 | TRIM) || bare && !matches!(b.what, SOLE | LIGHT | GLASS);
        let mut f = Frame { x: [9.0, -9.0], y: [9.0, -9.0], z: [9.0, -9.0] };
        for b in self.blocks.iter().filter(|b| part_of(b, &self.j) == part && shows(b)) {
            for p in &b.pts {
                let q = self.down(b, *p);
                // (There are two of most of them: one is the other in a mirror.)
                let two = pair(part);
                for (to, v) in [&mut f.x, &mut f.y, &mut f.z].into_iter().zip([q[0], q[1], if two { q[2].abs() } else { q[2] }]) {
                    *to = [to[0].min(v), to[1].max(v)];
                }
            }
        }
        if f.x[0] > f.x[1] { Frame { x: [0.0; 2], y: [0.0; 2], z: [0.0; 2] } } else { f }
    }

    /// Where something so many capitals wide goes on this part.
    pub fn place(&self, part: usize, wide: f64) -> Place {
        let f = self.frame(part);
        let [x, y, z] = f.mid();
        let front = in_front(part);
        let (across, high) = (if front { f.z[1] - f.z[0] } else { f.x[1] - f.x[0] }, f.y[1] - f.y[0]);
        // (What tapers has less room than it is wide.)
        let (across, high) = (across * [0.62, 0.72, 0.66, 0.74, 0.74, 0.74, 0.80, 0.70, 0.80, 0.60, 0.80][part], high * [0.34, 0.60, 0.60, 0.60, 0.80, 0.82, 0.70, 0.80, 0.70, 0.80, 0.50][part]);
        let (flat, up) = ((across / wide).min(high * 0.8), (high / wide).min(across * 0.62));
        let along = wide > 2.2 && up > 1.15 * flat;
        let mut at = [x, y, if f.out() > 0.0 { z } else { 0.0 }];
        if part == TORSO {
            at[1] = self.j.shoulder - 0.062;
        }
        if part == HEAD {
            at[0] = x - 0.03;
        }
        Place { front, at, along, cap: if along { up } else { flat } }
    }
}

/// What is written on somebody's unit.
#[derive(Debug, Clone, Default, PartialEq, Eq, Hash)]
pub struct Tag {
    pub number: u32,
    pub name: String,
    pub team: String,
}
impl From<u32> for Tag {
    fn from(number: u32) -> Tag {
        Tag { number, ..Default::default() }
    }
}
impl Tag {
    pub fn word(&self, text: u8) -> &str {
        match text { NAME => &self.name, TEAM => &self.team, _ => "" }
    }
}

// ---- Words ----
/// A word has a cell so wide and high (dots), in a sheet of so many by so many of them.
pub const CELL: [usize; 2] = [512, 64];
pub const CELLS: [usize; 2] = [4, 32];
const CAP: f32 = 42.0;

/// A word as it is painted: how much of each dot is letter, and how much letter and edge; and how large that came out.
pub struct Word {
    pub dots: Vec<[u8; 2]>,
    /// How high a capital is, as a share of the cell; and how many capitals wide all of it is.
    pub cap: f32,
    pub wide: f32,
}

pub fn word(text: &str) -> Arc<Word> {
    static MADE: Mutex<Vec<(String, Arc<Word>)>> = Mutex::new(Vec::new());
    if let Some(w) = MADE.lock().ok().and_then(|m| m.iter().find(|w| w.0 == text).map(|w| w.1.clone())) {
        return w;
    }
    let [cw, ch] = CELL;
    let room = cw as f32 - 16.0;
    let first = canvas::lettering(text, CAP).0 as f32;
    let cap = if first > room { CAP * room / first } else { CAP };
    let (w, h, px) = canvas::lettering(text, cap);
    let (w, x0) = (w.min(cw), (cw - w.min(cw)) / 2);
    // (The capitals' middle is the cell's.)
    let y0 = ch as f32 * 0.5 - (cap * 1.12 - cap * 0.5);
    let mut ink = vec![0u8; cw * ch];
    let row = canvas::lettering(text, cap).0;
    for y in 0..h {
        let to = y as i32 + y0.round() as i32;
        if (0..ch as i32).contains(&to) {
            ink[to as usize * cw + x0..][..w].copy_from_slice(&px[y * row..][..w]);
        }
    }
    const EDGE: i32 = 4;
    let dots = (0..cw * ch).map(|i| {
        let (x, y) = ((i % cw) as i32, (i / cw) as i32);
        let mut most = 0.0f32;
        for dy in -EDGE..=EDGE {
            for dx in -EDGE..=EDGE {
                let (u, v) = (x + dx, y + dy);
                if (0..cw as i32).contains(&u) && (0..ch as i32).contains(&v) {
                    let far = ((dx * dx + dy * dy) as f32).sqrt();
                    most = most.max(ink[v as usize * cw + u as usize] as f32 * (EDGE as f32 + 0.5 - far).clamp(0.0, 1.0));
                }
            }
        }
        [ink[i], most as u8]
    }).collect();
    let out = Arc::new(Word { dots, cap: cap / ch as f32, wide: w as f32 / cap });
    if let Ok(mut m) = MADE.lock() {
        let n = m.len().saturating_sub(300);
        m.drain(..n);
        m.push((text.into(), out.clone()));
    }
    out
}

/// The words of everybody in a game, in one image.
#[derive(Default)]
pub struct Words {
    pub file: String,
    pub list: Vec<String>,
}
impl Words {
    pub fn find(&self, text: &str) -> Option<usize> {
        if text.is_empty() || self.file.is_empty() { None } else { self.list.iter().position(|w| w == text) }
    }

    /// Those that any of these units shows, drawn and kept in `dir`. (None, if no part of theirs has a name on it.)
    pub fn of<'a>(all: impl Iterator<Item = (&'a Paint, &'a Tag)>, dir: &Path) -> Words {
        let mut list: Vec<String> = Vec::new();
        for (p, t) in all {
            for w in p.parts.iter().map(|c| t.word(c.text)).filter(|w| !w.is_empty()) {
                if list.len() < CELLS[0] * CELLS[1] && !list.iter().any(|x| x == w) {
                    list.push(w.into());
                }
            }
        }
        if list.is_empty() {
            return Words::default();
        }
        let [w, h] = [CELL[0] * CELLS[0], CELL[1] * CELLS[1]];
        let mut px = vec![0u8; w * h * 4];
        for (k, text) in list.iter().enumerate() {
            let one = word(text);
            let (x, y) = (k % CELLS[0] * CELL[0], k / CELLS[0] * CELL[1]);
            for (i, [ink, all]) in one.dots.iter().enumerate() {
                let to = ((y + i / CELL[0]) * w + x + i % CELL[0]) * 4;
                px[to..to + 4].copy_from_slice(&[*ink, *ink, *ink, *all]);
            }
        }
        let hash = px.iter().fold(0xcbf2_9ce4_8422_2325u64, |h, b| (h ^ *b as u64).wrapping_mul(0x100_0000_01b3));
        let file = dir.join(format!("names-{hash:016x}.png"));
        if !file.is_file() {
            let _ = std::fs::create_dir_all(dir);
            for old in std::fs::read_dir(dir).into_iter().flatten().flatten().filter(|f| { let n = f.file_name(); let n = n.to_string_lossy(); n.starts_with("names-") && n.ends_with(".png") }) {
                let _ = std::fs::remove_file(old.path());
            }
            if russet_render::write_png(&file, w as u32, h as u32, &px).is_err() {
                return Words::default();
            }
        }
        Words { file: std::path::absolute(&file).map_or(String::new(), |f| f.to_string_lossy().replace('\\', "/")), list }
    }
}

/// The colour of the bare parts, and of what goes with them: metal and soles.
pub(crate) fn bones(p: &Paint, bare: Rgb) -> Rgb {
    p.bones.map_or(bare, |b| SHADES[b as usize % SHADES.len()])
}
const _: () = assert!(FRAME == 1 && METAL == 2 && UPPER == 4 && FORE == 5 && FEET == 10 && WAIST == 2 && SHOULDERS == 3);
