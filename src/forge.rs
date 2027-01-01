//! The robots, put together from parts: what `tools/gen_robots.py` does before the game is built, for robots that only
//! come to be while it runs (rookies, free agents, whoever somebody has changed something about in the garage).
//!
//! A robot is one part from each of [`SLOTS`], in any mix ([`Spec`]), and a coat of paint ([`Paint`]). Every part brings
//! its own shape, so also its own width, reach and weight. +x is ahead, +y up, +z its right, metres. (The blocks of
//! each part are in `forge_slots.rs`, taken over from the tool line by line; a test holds the two against each other.)

use crate::coats::{self, Coats, Tag, Words};
use crate::league::SHEET;
use crate::league::people::{body_for, number};
use crate::stage::CLUBS;
use glam::{DMat3, DVec3};
use russet_core::components::Rng;
use serde::{Deserialize, Serialize};
use std::fmt::Write;
use std::sync::LazyLock;

pub type Rgb = [u8; 3];
type P = [f64; 3];

// What a block is made of.
pub(crate) const PAINT: usize = 0;
pub(crate) const FRAME: usize = 1;
pub(crate) const METAL: usize = 2;
pub(crate) const GLASS: usize = 3;
pub(crate) const TRIM: usize = 4;
pub(crate) const SOLE: usize = 5;
pub(crate) const LIGHT: usize = 6;
/// kg: battery and motors, the same in everyone, in the core.
const INSIDE: f64 = 50.0;
/// kg/m^3: shells, not solid.
const DENSITY: [f64; 7] = [330.0, 560.0, 760.0, 300.0, 330.0, 520.0, 330.0];
/// Half of the square root of two.
const R: f64 = std::f64::consts::FRAC_1_SQRT_2;

pub const SLOTS: [&str; 7] = ["head", "core", "shoulders", "arms", "hips", "legs", "feet"];
pub const HEADS: [&str; 8] = ["ram", "cage", "drum", "crest", "hare", "swept", "block", "visor"];
pub const MAKES: [&str; 4] = ["stock", "slab", "blade", "curve"];

/// Which part is in each of [`SLOTS`]: one of [`HEADS`], then of [`MAKES`].
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct Spec(pub [u8; 7]);

impl Spec {
    /// All of one make, with this head.
    pub fn whole(make: u8, head: u8) -> Spec {
        Spec([head, make, make, make, make, make, make])
    }

    /// How many there are to choose from in `slot`, and what number `k` is called.
    pub fn choices(slot: usize) -> &'static [&'static str] {
        if slot == 0 { &HEADS } else { &MAKES }
    }

    pub fn name(&self, slot: usize) -> &'static str {
        Spec::choices(slot)[self.0[slot] as usize % Spec::choices(slot).len()]
    }
}

/// What a robot is painted with.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct Paint {
    /// The base, the second colour and the third; the numbers and their edge; and what the bare parts go towards.
    pub base: Rgb,
    pub second: Rgb,
    pub third: Rgb,
    pub number: Rgb,
    pub edge: Rgb,
    pub dark: Rgb,
    /// Whose pattern (by club), whose logo, and how the number is written ([`FIGURES`]).
    pub pattern: u8,
    pub logo: u8,
    pub figures: u8,
    /// What single parts have of their own, and the skeleton of whoever wears it (none: nearly black, towards `dark`).
    #[serde(default, skip_serializing_if = "plain")]
    pub parts: Coats,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub bones: Option<u8>,
}

fn plain(c: &Coats) -> bool {
    *c == Coats::default()
}

/// How a number can be written.
pub const FIGURES: [&str; 3] = ["SOLID", "OUTLINE", "BARE"];

pub(crate) fn hex(s: &str) -> Rgb {
    let n = u32::from_str_radix(s.trim_start_matches('#'), 16).unwrap_or(0xffffff);
    [(n >> 16) as u8, (n >> 8) as u8, n as u8]
}

pub fn text_of(c: Rgb) -> String {
    format!("#{:02x}{:02x}{:02x}", c[0], c[1], c[2])
}

/// The clubs' own paint, home and away.
static KITS: LazyLock<Vec<[Paint; 2]>> = LazyLock::new(|| {
    let v: serde_json::Value = serde_json::from_str(include_str!("../clubs/clubs.json")).unwrap_or_default();
    let of = |c: &serde_json::Value, k: usize, which: &str| {
        let kit = &c["kits"][which];
        let g = |n: &str| hex(kit[n].as_str().unwrap_or("#ffffff"));
        Paint { base: g("jersey"), second: g("secondary"), third: g("trim"), number: g("number"), edge: g("number_outline"), dark: hex(c["colors"]["dark"].as_str().unwrap_or("#222233")), pattern: c["livery"].as_u64().unwrap_or(k as u64) as u8, logo: k as u8, figures: 0, parts: Default::default(), bones: None }
    };
    v["clubs"].as_array().into_iter().flatten().enumerate().map(|(k, c)| [of(c, k, "home"), of(c, k, "away")]).collect()
});

impl Paint {
    /// What a club wears that is in no league just now.
    pub fn club(club: usize, away: bool) -> Paint {
        crate::brand::worn(club, away).unwrap_or_else(|| Paint::filed(club, away))
    }
    /// What it has on file.
    pub fn filed(club: usize, away: bool) -> Paint {
        KITS[club % KITS.len()][away as usize]
    }
}

/// The robots every club starts with: their numbers and parts, in the order of the sheet ([`crate::league::SHEET`]). Fifteen
/// of a club are on file (`robots/squads.json`, from `tools/gen_field.py`): the seven for every match, four more, and one each
/// behind the line, the runner, the passer and those who catch. The others are always the same ones.
pub static SQUADS: LazyLock<Vec<Vec<(u32, Spec)>>> = LazyLock::new(|| {
    let v: serde_json::Value = serde_json::from_str(include_str!("../robots/squads.json")).unwrap_or_default();
    let spec = |m: &serde_json::Value| Spec(std::array::from_fn(|k| Spec::choices(k).iter().position(|n| m[SLOTS[k]] == **n).unwrap_or(0) as u8));
    CLUBS.iter().enumerate().map(|(k, c)| {
        let old = match v[&c.id].as_array() {
            Some(a) => a.iter().map(|m| (m["number"].as_u64().unwrap_or(0) as u32, spec(m))).collect(),
            None => given(k),
        };
        let mut taken: Vec<u32> = old.iter().map(|m| m.0).collect();
        let mut rng = Rng::stream(k as u64, "the others");
        SHEET.iter().enumerate().map(|(i, pos)| {
            if let Some(m) = FILED.iter().position(|f| *f == i).and_then(|f| old.get(f)) {
                return *m;
            }
            let n = number(*pos, &taken, &mut rng);
            taken.push(n);
            (n, body_for(*pos, &mut rng))
        }).collect()
    }).collect()
});

/// Where the fifteen on file stand in it.
pub const FILED: [usize; 15] = [0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 30, 27, 26, 28];

/// The robots of a club that has none on file: always the same ones, each fit for its place.
fn given(club: usize) -> Vec<(u32, Spec)> {
    let mut rng = Rng::stream(club as u64, "squads");
    let mut any = |n: usize| (rng.next_u64() % n as u64) as usize;
    // Slab, blade, stock and curve by what they are for: two heavy ones, somebody who runs, somebody who throws, three who
    // catch; then three more heavy ones and a tight end; then one of each for the bench.
    const FOR: [(u32, u32, [u8; 2]); 15] = [(50, 79, [1, 1]), (50, 79, [1, 0]), (20, 39, [0, 1]), (1, 19, [0, 0]), (10, 39, [2, 3]), (10, 39, [3, 2]), (10, 39, [2, 2]), (50, 79, [1, 1]), (50, 79, [1, 0]), (50, 79, [1, 1]), (80, 89, [0, 1]), (50, 79, [1, 0]), (20, 49, [3, 0]), (1, 19, [0, 3]), (10, 39, [3, 3])];
    let mut out: Vec<(u32, Spec)> = Vec::new();
    for (lo, hi, [main, other]) in FOR {
        let mut n = lo + any((hi - lo + 1) as usize) as u32;
        while out.iter().any(|x| x.0 == n) {
            n = if n == hi { lo } else { n + 1 };
        }
        let mut s = Spec::whole(main, any(HEADS.len()) as u8);
        match any(4) {
            0 => (s.0[5], s.0[6]) = (other, other),
            1 => (s.0[2], s.0[3]) = (other, other),
            2 => s.0[4] = other,
            _ => {}
        }
        out.push((n, s));
    }
    out
}

// ---- Blocks ----
/// A block between two level rectangles (x back, x front, z in, z out).
fn fr(y0: f64, a: [f64; 4], y1: f64, b: [f64; 4]) -> Vec<P> {
    let mut out = Vec::with_capacity(8);
    for (y, q) in [(y0, a), (y1, b)] {
        for x in [q[0], q[1]] {
            out.extend([q[2], q[3]].map(|z| [x, y, z]));
        }
    }
    out
}

fn middle(o: &[[f64; 2]]) -> [f64; 2] {
    let n = o.len() as f64;
    [o.iter().map(|p| p[0]).sum::<f64>() / n, o.iter().map(|p| p[1]).sum::<f64>() / n]
}

/// A shape seen from the side [(x, y)], from z0 to z1; its outer face smaller by `thin`.
fn side(o: &[[f64; 2]], z0: f64, z1: f64, thin: f64) -> Vec<P> {
    let [cx, cy] = middle(o);
    o.iter().map(|p| [p[0], p[1], z0]).chain(o.iter().map(|p| [p[0] + (cx - p[0]) * thin, p[1] + (cy - p[1]) * thin, z1])).collect()
}

/// A shape seen from the front [(z, y)], from x0 to x1; its front face smaller by `thin`.
fn front(o: &[[f64; 2]], x0: f64, x1: f64, thin: f64) -> Vec<P> {
    let [cz, cy] = middle(o);
    o.iter().map(|p| [x0, p[1], p[0]]).chain(o.iter().map(|p| [x1, p[1] + (cy - p[1]) * thin, p[0] + (cz - p[0]) * thin])).collect()
}

/// A drum: joints, lenses.
fn disc(c: P, r: f64, half: f64, axis: u8, n: usize) -> Vec<P> {
    let mut out = Vec::with_capacity(2 * n);
    for e in [-half, half] {
        for i in 0..n {
            let t = std::f64::consts::TAU * (i as f64 + 0.5) / n as f64;
            let (u, v) = (r * t.cos(), r * t.sin());
            out.push(match axis {
                b'z' => [c[0] + u, c[1] + v, c[2] + e],
                b'x' => [c[0] + e, c[1] + u, c[2] + v],
                _ => [c[0] + u, c[1] + e, c[2] + v],
            });
        }
    }
    out
}

pub struct Block {
    pub bone: String,
    pub what: usize,
    pub pts: Vec<P>,
    pub(crate) round: f64,
    pub slot: usize,
    /// Nothing touches it.
    free: bool,
}

/// Where its joints are: heights, and how far out.
#[derive(Debug, Clone, Copy, Default)]
pub struct Joints {
    pub ankle: f64,
    pub knee: f64,
    pub hip: f64,
    pub waist: f64,
    pub shoulder: f64,
    pub neck: f64,
    pub hip_z: f64,
    pub shoulder_z: f64,
    pub shin: f64,
    pub upper: f64,
    pub fore: f64,
}

/// The blocks of one robot as they are put together.
#[derive(Default)]
pub struct Kit {
    pub(crate) blocks: Vec<Block>,
    pub(crate) bones: Vec<(String, P, String)>,
    slot: usize,
    pub j: Joints,
    digits: Vec<(String, P)>,
    pub spec: Option<Spec>,
    pub tall: f64,
}

impl Kit {
    /// `s`: 1 right, -1 left, 0 the middle.
    fn add(&mut self, bone: &str, what: usize, mut pts: Vec<P>, round: f64, s: f64, free: bool) {
        if s < 0.0 {
            pts.iter_mut().for_each(|p| p[2] = -p[2]);
        }
        self.blocks.push(Block { bone: bone.into(), what, pts, round, slot: self.slot, free });
    }

    /// The same in an arm's own coordinates: (ahead, up from the joint along the arm, out).
    fn limb(&mut self, bone: &str, what: usize, pts: Vec<P>, round: f64, s: f64, free: bool) {
        let j = self.j;
        self.add(bone, what, pts.iter().map(|p| place(&j, *p)).collect(), round, s, free);
    }

    fn bone(&mut self, name: &str, at: P, up: &str) {
        self.bones.push((name.into(), at, up.into()));
    }

    fn at(&self, bone: &str) -> P {
        self.bones.iter().find(|b| b.0 == bone).map_or([0.0; 3], |b| b.1)
    }
}

/// An arm's coordinates in the figure (it is modelled held out at 45 degrees).
fn place(j: &Joints, p: P) -> P {
    [p[0], j.shoulder + R * p[1] + R * p[2], j.shoulder_z - R * p[1] + R * p[2]]
}

/// All blocks and bones of a robot.
pub fn build(spec: Spec) -> Kit {
    let mut k = Kit { spec: Some(spec), ..Default::default() };
    let s = spec.0.map(|x| x as usize);
    let of = |x: usize| x % MAKES.len();
    // What the blocks don't say by themselves: where the joints go. Stock, slab, blade, curve.
    let ankle = [0.150, 0.182, 0.118, 0.146][of(s[6])];
    let (shin, thigh) = [(0.410, 0.430), (0.370, 0.385), (0.470, 0.470), (0.430, 0.460)][of(s[5])];
    let (hip_z, waist) = [(0.112, 0.100), (0.164, 0.110), (0.086, 0.090), (0.110, 0.105)][of(s[4])];
    let (up, shoulder_z, neck) = [(0.350, 0.225, 0.100), (0.360, 0.300, 0.110), (0.360, 0.180, 0.110), (0.330, 0.168, 0.110)][of(s[1])];
    let (upper, fore) = [(0.265, 0.245), (0.275, 0.260), (0.290, 0.280), (0.265, 0.250)][of(s[3])];
    let knee = ankle + shin;
    let hip = knee + thigh;
    let waist = hip + waist;
    let shoulder = waist + up;
    let nk = shoulder + neck;
    let j = Joints { ankle, knee, hip, waist, shoulder, neck: nk, hip_z, shoulder_z, shin, upper, fore };
    k.j = j;
    k.bone("pelvis", [0.0, hip + 0.02, 0.0], "");
    k.bone("chest", [0.0, waist, 0.0], "pelvis");
    k.bone("head", [-0.010, nk + 0.012, 0.0], "chest");
    k.slot = 4;
    [hips_stock, hips_slab, hips_blade, hips_curve][of(s[4])](&mut k, hip, waist, hip_z);
    k.slot = 1;
    [core_stock, core_slab, core_blade, core_curve][of(s[1])](&mut k, waist, shoulder, shoulder_z);
    let y0 = shoulder + 0.03;
    k.add("chest", FRAME, disc([-0.005, 0.5 * (y0 + nk) + 0.012, 0.0], 0.040, 0.5 * (nk - y0) + 0.022, b'y', 8), 0.003, 0.0, false);
    k.slot = 0;
    [head_ram, head_cage, head_drum, head_crest, head_hare, head_swept, head_block, head_visor][s[0] % HEADS.len()](&mut k, nk + 0.012);
    for (n, side) in [("r", 1.0), ("l", -1.0)] {
        let first = k.blocks.len();
        k.slot = 2;
        [shoulder_stock, shoulder_slab, shoulder_blade, shoulder_curve][of(s[2])](&mut k, "arm_", side);
        k.slot = 3;
        [arm_stock, arm_slab, arm_blade, arm_curve][of(s[3])](&mut k, side, upper, fore);
        k.slot = 5;
        [leg_stock, leg_slab, leg_blade, leg_curve][of(s[5])](&mut k, &j, hip_z, side);
        k.slot = 6;
        [foot_stock, foot_slab, foot_blade, foot_curve][of(s[6])](&mut k, "foot_", hip_z, side);
        k.blocks[first..].iter_mut().for_each(|b| b.bone += n);
        let at = |t: f64| [0.0, shoulder - R * t, side * (shoulder_z + R * t)];
        k.bone(&format!("arm_{n}"), at(0.0), "chest");
        k.bone(&format!("fore_{n}"), at(upper), &format!("arm_{n}"));
        k.bone(&format!("hand_{n}"), at(upper + fore), &format!("fore_{n}"));
        k.bone(&format!("thigh_{n}"), [0.0, hip, side * hip_z], "pelvis");
        k.bone(&format!("shin_{n}"), [0.0, knee, side * hip_z], &format!("thigh_{n}"));
        k.bone(&format!("foot_{n}"), [0.0, ankle, side * hip_z], &format!("shin_{n}"));
    }
    // (All of them in a row at the end: src/fingers.rs turns them itself.)
    for (n, side) in [("r", 1.0), ("l", -1.0)] {
        for (b, p) in k.digits.clone() {
            let [x, v, w] = place(&j, p);
            let nr = b.as_bytes()[b.len() - 2] - b'0';
            let up = if nr > 0 { format!("{}{}_{n}", &b[..b.len() - 2], nr - 1) } else { format!("hand_{n}") };
            k.bone(&format!("{b}{n}"), [x, v, side * w], &up);
        }
    }
    k.tall = k.blocks.iter().flat_map(|b| &b.pts).map(|p| p[1]).fold(0.0, f64::max);
    k
}

// ---- What the shapes make of it ----
/// The planes round a block (outward, how far from the middle), and what it holds.
fn hull(pts: &[P]) -> (Vec<(DVec3, f64)>, f64) {
    let q: Vec<DVec3> = pts.iter().map(|p| DVec3::from(*p)).collect();
    let mid = q.iter().sum::<DVec3>() / q.len() as f64;
    let mut planes: Vec<(DVec3, f64)> = Vec::new();
    let mut vol = 0.0;
    for a in 0..q.len() {
        for b in a + 1..q.len() {
            for c in b + 1..q.len() {
                let n = (q[b] - q[a]).cross(q[c] - q[a]);
                if n.length() < 1e-9 {
                    continue;
                }
                let mut n = n.normalize();
                let mut d = n.dot(q[a]);
                if n.dot(mid) > d {
                    (n, d) = (-n, -d);
                }
                if q.iter().any(|p| n.dot(*p) > d + 1e-7) || planes.iter().any(|p| p.0.dot(n) > 1.0 - 1e-9) {
                    continue;
                }
                // (Its corners in order round their middle: that many triangles.)
                let mut on: Vec<DVec3> = q.iter().copied().filter(|p| (n.dot(*p) - d).abs() < 1e-7).collect();
                let m = on.iter().sum::<DVec3>() / on.len() as f64;
                let u = (on[0] - m).normalize_or(n.any_orthonormal_vector());
                let v = n.cross(u);
                on.sort_by(|x, y| (*x - m).dot(v).atan2((*x - m).dot(u)).total_cmp(&(*y - m).dot(v).atan2((*y - m).dot(u))));
                let area: f64 = (0..on.len()).map(|i| 0.5 * (on[i] - m).cross(on[(i + 1) % on.len()] - m).length()).sum();
                vol += area * (d - n.dot(mid)) / 3.0;
                planes.push((n, d));
            }
        }
    }
    (planes, vol)
}

/// What somebody weighs and how they are built, to show it.
#[derive(Debug, Clone, Copy, Default)]
pub struct Size {
    pub mass: f64,
    /// By [`SLOTS`]; the core has the battery and the motors in it.
    pub by: [f64; 7],
    pub tall: f64,
    pub wide: f64,
    pub reach: f64,
}

pub fn size(k: &Kit) -> Size {
    let mut by = [0.0; 7];
    by[1] = INSIDE;
    for b in &k.blocks {
        by[b.slot] += hull(&b.pts).1 * DENSITY[b.what];
    }
    let j = &k.j;
    // (Arms down.)
    let out = |p: &P| (j.shoulder_z + R * (p[1] - j.shoulder + p[2].abs() - j.shoulder_z)).abs();
    let hung = k.blocks.iter().filter(|b| b.slot == 2).flat_map(|b| &b.pts).map(out).fold(0.0, f64::max);
    Size { mass: by.iter().sum(), by, tall: k.tall, wide: 2.0 * hung, reach: j.upper + j.fore + 0.15 }
}

// ---- Paint ----
// One material to a robot. A block's colour isn't a colour: red says what it is made of, green numbers it for the ink,
// blue says which limb coordinates it has (0 body, 1 arm).
pub(crate) fn mixed(c: Rgb, to: Rgb, k: f64) -> Rgb {
    std::array::from_fn(|i| (c[i] as f64 + (to[i] as f64 - c[i] as f64) * k).round_ties_even() as u8)
}

/// Each club's pattern: where the second colour and the third go, 0 to 1. `h` is the height as a share of the
/// shoulder's, `u` ahead, `v` out to its right, `o` = |v|, all of the robot as it stands with its arms down.
const LIVERIES: [[&str; 3]; PATTERNS.len()] = [
    ["fract((h + 0.62 * v + 0.40 * u + 0.02) / 0.80)", "step(0.68, k)", "step(0.615, k) * step(k, 0.68)"],
    ["h + 0.85 * u - 0.55 * o", "step(0.5, fract(k * 4.6)) * step(0.12, o) * step(0.30, h)", "step(0.40, fract(k * 4.6)) * step(fract(k * 4.6), 0.5) * step(0.12, o) * step(0.30, h)"],
    ["min(length(vec2<f32>(u, 1.55 * (h - 0.985))), length(vec2<f32>(u - 0.01, 1.55 * (h - 0.53)))) + step(o, 0.16) * step(0.7, h) + step(o, 0.10)", "max(step(k, 0.028), max(step(0.056, k) * step(k, 0.088), step(h, 0.36 + 0.5 * u)))", "step(0.028, k) * step(k, 0.056)"],
    ["abs(o - 0.085)", "step(k, 0.022) + step(0.16, o) * step(abs(u + 0.02), 0.020)", "step(0.022, k) * step(k, 0.034) + step(0.16, o) * step(0.020, abs(u + 0.02)) * step(abs(u + 0.02), 0.034)"],
    ["h - 1.03 + 0.75 * o - 0.55 * u", "step(0.0, k) + step(h, 0.24)", "step(-0.045, k) * step(k, 0.0) + step(0.24, h) * step(h, 0.262)"],
    ["min(abs(h - 0.86), abs(h - 0.27))", "step(k, 0.052) * abs(step(0.5, fract((v + u) / 0.104)) - step(0.5, fract(h / 0.070)))", "step(0.052, k) * step(k, 0.068)"],
    ["h - 0.42 - 0.34 * abs(fract((v + 0.9 * u) * 5.2) - 0.5) - 0.20 * abs(fract((v + 0.9 * u) * 2.3 + 0.3) - 0.5) + 0.5 * u", "max(step(k, 0.0), step(v, -0.165) * step(0.55, h))", "step(0.0, k) * step(k, 0.040)"],
    ["h - 0.92 - 0.16 * abs(fract((v + u) * 7.0) - 0.5) - 0.10 * abs(fract((v + u) * 3.1) - 0.5)", "max(step(0.0, k), step(h, 0.20 + 0.10 * abs(fract((v + u) * 9.0) - 0.5)))", "step(-0.026, k) * step(k, 0.0)"],
    ["fract(h * 5.2 + 0.18)", "step(0.5, k) * step(0.34, h)", "step(0.40, k) * step(k, 0.5) * step(0.34, h)"],
    ["v", "step(0.012, k)", "step(-0.012, k) * step(k, 0.012)"],
    ["abs(h - 0.74 - 0.95 * v)", "step(k, 0.075)", "step(k, 0.105) * step(0.075, k)"],
    ["h - 0.86 + 0.62 * o", "step(abs(k), 0.042) + step(abs(k + 0.30), 0.042)", "step(abs(k + 0.15), 0.030)"],
    ["fract(v * 13.0 + 0.5)", "step(k, 0.17) * step(0.30, h) + step(h, 0.21)", "step(abs(h - 0.225), 0.015)"],
    ["length(fract(vec2<f32>((v + u) * 15.0, h * 23.0)) - vec2<f32>(0.5))", "step(k, 0.80 - 0.78 * h)", "step(k, 0.90 - 0.78 * h) * step(0.80 - 0.78 * h, k)"],
    ["h - 0.66 - 0.26 * abs(fract((v + u) * 4.2) - 0.5)", "step(abs(k), 0.052)", "step(abs(k + 0.115), 0.022) + step(abs(k - 0.115), 0.022)"],
    ["o + 0.35 * abs(u)", "step(0.93, h) + step(0.215, o) * step(0.42, h) + step(h, 0.13)", "step(0.905, h) * step(h, 0.93) + step(0.195, o) * step(o, 0.215) * step(0.42, h) + step(0.13, h) * step(h, 0.15)"],
    ["fract(h * 3.4 + 1.3 * abs(fract(v * 2.6 + u * 1.2) - 0.5) + 0.5 * noise(vec3<f32>(v, h, u) * 9.0))", "step(0.62, k)", "step(0.54, k) * step(k, 0.62)"],
    ["noise(vec3<f32>(u, h * 1.45, v) * 8.5) + 0.35 * noise(vec3<f32>(u, h * 1.45, v) * 19.0)", "step(0.76, k)", "step(k, 0.50)"],
    ["noise(floor(vec3<f32>((v + u) * 16.0, h * 22.0, 3.0)))", "step(0.5, k) * step(abs(fract(h * 22.0) - 0.5), 0.13) + step(k, 0.5) * step(abs(fract((v + u) * 16.0) - 0.5), 0.13)", "step(0.80, k) * step(length(vec2<f32>(fract((v + u) * 16.0), fract(h * 22.0)) - vec2<f32>(0.5)), 0.36)"],
    ["length(vec2<f32>(fract((v + u) * 13.0 + 0.5 * floor(h * 17.0)) - 0.5, 0.9 * fract(h * 17.0) - 0.9))", "step(abs(k - 0.50), 0.065)", "step(k, 0.20)"],
    ["min(max(abs(fract((v + u) * 12.0) - 0.5), 0.5 * abs(fract((v + u) * 12.0) - 0.5) + 0.866 * abs(fract(h * 10.0) * 1.732 - 0.866)), max(abs(fract((v + u) * 12.0 - 0.5) - 0.5), 0.5 * abs(fract((v + u) * 12.0 - 0.5) - 0.5) + 0.866 * abs(fract(h * 10.0 - 0.5) * 1.732 - 0.866)))", "step(0.42, k)", "step(k, 0.15)"],
    ["noise(vec3<f32>(floor(h * 30.0), floor((v + u) * 5.0 + 3.0 * noise(vec3<f32>(floor(h * 30.0), 1.0, 2.0))), 5.0))", "step(0.66, k)", "step(k, 0.14)"],
    ["noise(vec3<f32>(u, h * 1.45, v) * 26.0) + 0.5 * noise(vec3<f32>(u, h * 1.45, v) * 11.0)", "step(1.02, k)", "step(k, 0.40)"],
    ["length(vec2<f32>(v, h - 0.80))", "step(0.5, fract(atan2(v, h - 0.80) * 2.5465)) * step(0.12, k)", "step(k, 0.12) * step(0.085, k)"],
    ["noise(vec3<f32>(u, h * 1.45, v) * 4.2) * 7.0", "step(fract(k), 0.17)", "step(fract(k + 0.5), 0.09)"],
    ["fract((h + 1.9 * o * o) * 8.0)", "step(0.5, k) * step(0.022, o) * step(0.40, h) * step(h, 0.99)", "step(o, 0.014)"],
    ["0.0 * h", "0.0 * k", "0.0 * k"],
];
/// What the patterns are called.
pub const PATTERNS: [&str; 27] = ["SPLIT DIAMOND", "FLIGHT FEATHERS", "EYESPOTS", "SPEED STRIPES", "SWEPT WINGS", "CHEQUERED BAND", "FLAMES", "RAGGED ICE", "HOOPS", "HALVES", "SASH", "CHEVRONS", "PINSTRIPES", "HALFTONE", "LIGHTNING", "YOKE AND CUFFS", "TIGER", "CAMO", "CIRCUIT", "SCALES", "HONEYCOMB", "GLITCH", "SPATTER", "SUNBURST", "CONTOURS", "RIBS", "PLAIN"];

/// Where the signs are kept: the figures and the first eight clubs in one image, the figures once more and the other clubs
/// in the next (`margins sheet` draws that one). Which of the two, and which of its cells hold a club's sign and its name.
pub fn cells(logo: u8) -> (usize, usize, usize) {
    let k = logo as usize % CLUBS.len();
    if k < 8 { (0, 10 + k, 18 + k) } else { (1, 2 + k, 26 + k) }
}
pub const SHEETS: [&str; 2] = ["tex/robots.png", "tex/robots_more.png"];

/// The same as things are now: the image a club's sign and letters are in, and the cells.
pub fn signs(logo: u8) -> (String, usize, usize) {
    crate::brand::cells(logo as usize % CLUBS.len()).unwrap_or_else(|| { let (s, a, b) = cells(logo); (SHEETS[s].into(), a, b) })
}

/// The material of a robot with this number on it.
pub fn material(name: &str, k: &Kit, paint: &Paint, number: u32) -> String {
    one(name, k, paint, &number.into(), None, &Words::default())
}

/// All of a robot's materials: first that of whatever has nothing of its own, then one for each part that has, in order
/// ([`Paint::coat`]).
pub fn materials(name: &str, k: &Kit, paint: &Paint, tag: &Tag, words: &Words) -> String {
    let mut out = one(name, k, paint, tag, None, words);
    for part in (0..coats::PARTS.len()).filter(|p| paint.own(*p)) {
        out += "\n";
        out += &one(&format!("{name}_c{}", paint.coat(part)), k, paint, tag, Some(part), words);
    }
    out
}

fn one(name: &str, k: &Kit, paint: &Paint, tag: &Tag, part: Option<usize>, words: &Words) -> String {
    let (coat, whole) = (part.map(|p| paint.parts[p]).unwrap_or_default(), paint);
    let paint = &part.map_or(*whole, |p| whole.over(p));
    let number = tag.number;
    let j = &k.j;
    let (sheet, sign, letters) = signs(paint.logo);
    let spec = k.spec.unwrap_or(Spec([0; 7]));
    let f = |x: f64| format!("{x:.4}");
    let ink: Rgb = hex("#1c1b26");
    let bone = coats::bones(paint, mixed(mixed(paint.dark, ink, 0.62), [0; 3], 0.05));
    let bare = text_of(bone);
    let metal = text_of(mixed(hex("#8d90a8"), if paint.bones.is_some() { bone } else { paint.dark }, 0.28));
    let glass = text_of(mixed(hex("#2b3350"), paint.dark, 0.35));
    let sole = text_of(if paint.bones.is_some() { mixed(bone, ink, 0.35) } else { mixed(paint.dark, ink, 0.35) });
    let [a, b, c, num, edge] = [paint.base, paint.second, paint.third, paint.number, paint.edge].map(text_of);
    let livery = LIVERIES[paint.pattern as usize % LIVERIES.len()];
    let d: Vec<u32> = if number > 9 { vec![number / 10 % 10, number % 10] } else { vec![number] };
    let mut vars: Vec<(String, String)> = Vec::new();
    let mut var = |n: &str, e: String| vars.push((n.into(), e));
    var("role", "floor(base.r * 10.0)".into());
    var("arm", "step(0.5, base.b)".into());
    var("sg", "select(-1.0, 1.0, p.z > 0.0)".into());
    var("y0", format!("p.y + {}", f(k.tall / 2.0)));
    var("dy", format!("y0 - {}", f(j.shoulder)));
    var("dz", format!("abs(p.z) - {}", f(j.shoulder_z)));
    // Arms down: where a point is, and which way it faces.
    var("q", format!("vec3<f32>(p.x, mix(y0, {} + 0.70711 * (dy - dz), arm), sg * mix(abs(p.z), {} + 0.70711 * (dy + dz), arm))", f(j.shoulder), f(j.shoulder_z)));
    var("m", "vec3<f32>(n.x, mix(n.y, 0.70711 * (n.y - n.z * sg), arm), mix(n.z, sg * 0.70711 * (n.y + n.z * sg), arm))".into());
    match part.filter(|_| coat.pattern.is_some()).map(|p| k.frame(p)) {
        // (A pattern of its own goes over all of this part, as large as fits it, the same on both sides.)
        Some(w) => {
            let more = w.more(j.shoulder);
            var("h", format!("0.22 + (q.y - {}) * {}", f(w.y[0]), f(more / j.shoulder)));
            var("u", format!("(q.x - {}) * {}", signed(w.mid()[0]), f(more)));
            var("v", if w.out() > 0.0 { format!("(abs(q.z) - {}) * {}", f(w.out()), f(more)) } else { format!("q.z * {}", f(more)) });
            var("o", "abs(v)".into());
        }
        None => {
            var("h", format!("q.y / {}", f(j.shoulder)));
            var("u", "q.x".into());
            var("v", "q.z".into());
            var("o", "abs(q.z)".into());
        }
    }
    var("k", livery[0].into());
    let own = part.filter(|_| coat.pattern.is_some()).map(|p| k.frame(p).more(j.shoulder));
    if own.is_some() || paint.pattern >= 16 {
        // (From so far away that a pixel is as large as what it is made of, only how much of each colour there is still
        // shows: else it would sparkle.)
        let [b, c] = crate::unit::much(paint.pattern);
        var("far", format!("smoothstep(0.022, 0.085, pixel(q) * {})", f(own.unwrap_or(1.0))));
        var("lb", format!("mix(sat({}), {}, far)", livery[1], f(b)));
        var("lc", format!("mix(sat({}) * (1.0 - lb), {}, far)", livery[2], f(c)));
    } else {
        var("lb", format!("sat({})", livery[1]));
        var("lc", format!("sat({}) * (1.0 - lb)", livery[2]));
    }
    var("body", format!("mix(mix({a}, {b}, lb), {c}, lc)"));
    // Numbers: chest and back, both shoulders. A logo on each side of the head's back half and a short name on the shin.
    let mut marks: Vec<(String, String, String)> = Vec::new();
    let figure = |cell: &str| match paint.figures {
        // (Red is its inside, alpha that and its edge.)
        1 => (format!("mix({num}, body, {cell}.r)"), String::new()),
        2 => (num.clone(), format!(" * {cell}.r")),
        _ => (format!("mix({edge}, {num}, {cell}.r)"), String::new()),
    };
    let mut digits = |tag: &str, uvx: &str, uvy: &str, high: f64, when: &str, var: &mut dyn FnMut(&str, String)| {
        let wide = 0.62 * high;
        for (i, dig) in d.iter().enumerate() {
            let off = (i as f64 - (d.len() as f64 - 1.0) / 2.0) * wide;
            let cell = format!("{tag}{i}");
            var(&cell, format!("sheet(vec2<f32>(0.5 + ({uvx} - ({})) / {}, 0.5 + ({uvy}) / {}), vec2<f32>(8.0, 8.0), {dig}.0)", f(off), f(high), f(high)));
            let (c, more) = figure(&cell);
            marks.push((cell, format!("{when}{more}"), c));
        }
    };
    let mut image = sheet;
    let crest = part.and_then(|p| k.crest(p, &coat).map(|c| (p, c)));
    // (Where there is one nothing else is.)
    let rest = match crest {
        Some((p, c)) => {
            let way = if c.place.front { "n.x" } else { "-p.z" };
            match c.sides { _ if p == coats::HEAD => " * 0.0".into(), _ if c.place.front && p != coats::TORSO && p != coats::WAIST => " * step(n.x, 0.0)".into(), [true, true] => " * 0.0".into(), [true, false] => format!(" * step({way}, 0.0)"), _ => format!(" * step(0.0, {way})") }
        }
        None => String::new(),
    };
    if let (Some(p), true) = (part, coat.text != coats::AS_IT_COMES && crest.is_none()) {
        // Something else than what comes there: a word, or the number.
        let text = tag.word(coat.text);
        let (cell, drawn) = (words.find(text), (!text.is_empty()).then(|| coats::word(text)));
        let wide = if coat.text == coats::NUMBER { 0.62 * d.len() as f64 / 0.80 } else { drawn.as_ref().map_or(1.0, |w| w.wide as f64) };
        let at = k.place(p, wide);
        let [x, y, z] = at.at;
        let (across, when) = if at.front {
            (if z > 0.0 { format!("-(p.z - sg * {}) * sign(n.x)", f(z)) } else { "-p.z * sign(n.x)".into() }, "step(0.45, abs(n.x))")
        } else {
            (format!("(q.x - ({})) * sg", f(x)), "step(0.55, m.z * sg)")
        };
        let up = format!("q.y - {}", f(y));
        if coat.text == coats::NUMBER {
            digits("nt", &across, &up, at.cap / 0.80, when, &mut var);
        } else if let (Some(cell), Some(w)) = (cell, drawn) {
            let high = at.cap / w.cap as f64;
            let long = high * coats::CELL[0] as f64 / coats::CELL[1] as f64;
            let (s, t) = if at.along { (format!("({up})"), format!("-({across})")) } else { (format!("({across})"), format!("({up})")) };
            var("ww", format!("sheet(vec2<f32>(0.5 + {s} / {}, 0.5 + {t} / {}), vec2<f32>({}.0, {}.0), {cell}.0)", f(long), f(high), coats::CELLS[0], coats::CELLS[1]));
            let (c, more) = figure("ww");
            marks.push(("ww".into(), format!("{when}{more}"), c));
            image = words.file.clone();
        }
    } else {
        // (Stock, slab, blade, curve.)
        let core = spec.0[1] as usize % 4;
        let big = [0.205, 0.250, 0.150, 0.150][core];
        let yc = j.shoulder - [0.064, 0.060, 0.066, 0.060][core];
        digits("nc", "-p.z * sign(n.x)", &format!("y0 - {}", f(yc)), big, &format!("step(0.45, abs(n.x)) * (1.0 - arm) * step({}, y0) * step(y0, {}){rest}", f(j.waist + 0.05), f(j.neck + 0.02)), &mut var);
        let (ss, sy, sx) = [(0.128, -0.070, 0.0), (0.170, -0.105, 0.0), (0.084, -0.010, -0.030), (0.068, 0.006, 0.0)][spec.0[2] as usize % 4];
        // (Eyespots have that place.)
        if paint.pattern != 2 {
            digits("ns", &format!("(q.x - ({})) * sg", f(sx)), &format!("q.y - {}", f(j.shoulder + sy)), ss, &format!("step(0.6, abs(m.z)) * arm * step({}, q.y){rest}", f(j.shoulder - 0.24)), &mut var);
        }
        let (hy, hx, hs) = coats::ON_HEADS[spec.0[0] as usize % 8];
        var("lo", format!("sheet(vec2<f32>(0.5 + (p.x - ({})) * sg / {}, 0.5 + (y0 - {}) / {}), vec2<f32>(8.0, 8.0), {}.0)", f(hx), f(hs), f(j.neck + 0.012 + hy), f(hs), sign));
        marks.push(("lo".into(), format!("step(0.45, abs(n.z)) * (1.0 - arm) * step({}, y0){rest}", f(j.neck + 0.06)), "lo.rgb".into()));
        // (Written up the shin's outer side, as on the side of a car.)
        let ty = j.ankle + 0.52 * j.shin;
        var("wo", format!("sheet(vec2<f32>(0.5 + (y0 - {}) / 0.17, 0.5 - (p.x - 0.006) * sg / 0.17), vec2<f32>(8.0, 8.0), {}.0)", f(ty), letters));
        marks.push(("wo".into(), format!("step(0.6, n.z * sg) * (1.0 - arm) * step(y0, {}) * step({}, y0){rest}", f(j.knee), f(j.ankle)), format!("mix({edge}, {num}, wo.r)")));
    }
    if let Some((p, c)) = crest {
        let [x, y, z] = c.place.at;
        let pair = k.frame(p).out() > 0.0;
        let (across, mut when) = if c.place.front {
            (if pair { format!("-(p.z - sg * {}) * sign(n.x)", f(z)) } else { format!("-(p.z - {}) * sign(n.x)", signed(z)) }, if pair { "step(0.45, n.x)" } else { "step(0.45, abs(n.x))" }.to_string())
        } else if p == coats::HEAD {
            (format!("(p.x - ({})) * sg", f(x)), format!("step(0.45, abs(n.z)) * (1.0 - arm) * step({}, y0)", f(j.neck + 0.06)))
        } else {
            (format!("(q.x - ({})) * sg", f(x)), "step(0.55, m.z * sg)".into())
        };
        let way = if c.place.front && !pair { "n.x" } else { "-p.z" };
        when += &match c.sides { [true, false] => format!(" * step(0.0, {way})"), [false, true] => format!(" * step({way}, 0.0)"), _ => String::new() };
        var("cr", format!("sheet(vec2<f32>(0.5 + ({across}) / {}, 0.5 + (q.y - {}) / {}), vec2<f32>(8.0, 8.0), {sign}.0)", f(c.size), f(y), f(c.size)));
        marks.push(("cr".into(), when, "cr.rgb".into()));
    }
    let on = |from: &str| marks.iter().fold(from.to_string(), |skin, (v, when, c)| format!("mix({skin}, {c}, {v}.a * {when})"));
    // Trim plates take the second colour, or the third where the pattern has put the second.
    let lamp = format!("mix({}, #ffffff, step(0.5, eyes))", text_of(mixed(hex(&bare), [255; 3], 0.16)));
    let mut trim = format!("mix(mix({b}, {b}, 0.0), {c}, lb)");
    let (mut bare, mut metal) = (bare, metal);
    if let Some(p) = part {
        if coat.text != coats::AS_IT_COMES {
            // (A plate that isn't painted has nothing but the crest.)
            var("trim", if crest.is_some() { marks.last().map_or(trim.clone(), |(v, when, c)| format!("mix({trim}, {c}, {v}.a * {when})")) } else { on(&trim) });
            trim = "trim".into();
        }
        // (Where nothing is ever painted the bare parts are, once somebody has picked a colour.)
        if coat.base.is_some() && k.bare(p) {
            (bare, metal) = ("skin".into(), "skin".into());
        }
    }
    var("skin", on("body"));
    var("sound", format!("select(select(select(select(select(select({sole}, {lamp}, role > 5.5), {trim}, role < 4.5), mix({glass}, #ffffff, 0.34 * step(fract((p.y + 0.9 * p.z * sg) / 0.21 + 0.1), 0.16)), role < 3.5), {metal}, role < 2.5), {bare}, role < 1.5), skin, role < 0.5)"));
    // What hits have left on it: cuts with a bright lip first, then paint that flakes off down to the metal, then soot.
    var("cut", "gouged(p + 3.0, m, 0.105) * smoothstep(0.02, 0.30, battered) + gouged(p + 9.0, m, 0.062) * smoothstep(0.35, 0.70, battered)".into());
    var("come", "battered * 0.60 - flaked(p + 1.7, 0.046)".into());
    var("soot", "smoothstep(0.10, 0.55, battered * 1.15 - 0.35 - 0.75 * noise((p + 5.3) / 0.17)) * step(0.4, battered)".into());
    var("cut0", "mix(mix(sound, sound * 0.30 + vec3<f32>(0.05, 0.04, 0.08), 0.85 * sat(cut.x)), mix(sound, vec3<f32>(1.0), 0.55), 0.7 * sat(cut.y) * step(0.01, battered))".into());
    var("rim", "mix(cut0, mix(sound, mix(#3a3550, #f4f5fa, step(lum(sound), 0.45)), 0.55), step(0.0, come))".into());
    var("flat0", "mix(rim, #8b8fa0 * (0.84 + 0.24 * noise(p * vec3<f32>(9.0, 140.0, 9.0))), step(0.055, come)) * mix(vec3<f32>(1.0), vec3<f32>(0.34, 0.30, 0.40), soot)".into());
    // What looks up is a little lighter, what looks down darker: three tones, still flat.
    var("up", "step(0.55, m.y)".into());
    var("dn", "step(m.y, -0.45)".into());
    // (A lamp that is on is as bright in the shade.)
    var("on", "step(5.5, role) * step(0.5, eyes)".into());
    let lit = "mix(mix(mix(flat0, #ffffff, 0.26 * up), mix(flat0, #4a3a6e, 0.30), dn), #ffffff, on)";
    let shade = "mix(mix(flat0 * 0.62, #4a3a6e, 0.30) + 0.04 * up, #ffffff, on)";
    let vars: Vec<String> = vars.iter().map(|(n, e)| format!("(\"{n}\", \"{e}\")")).collect();
    format!("(name: \"{name}\", image: \"{}\", vars: [{}], color: \"{lit}\", glow: \"0.9 * on\", cel: Some((shade: \"{shade}\", ink: \"1.0 + floor(base.g * 60.0 + 0.5)\"))),", image, vars.join(", "))
}

/// A number that may be below nothing, as it stands in a formula.
fn signed(x: f64) -> String {
    format!("({x:.4})")
}

// ---- Text ----
fn num(x: f64) -> String {
    if x.abs() <= 5e-5 {
        return "0".into();
    }
    let s = format!("{x:.4}");
    s.trim_end_matches('0').trim_end_matches('.').into()
}

fn vec(p: &[f64]) -> String {
    format!("({})", p.iter().map(|x| num(*x)).collect::<Vec<_>>().join(", "))
}

/// The pieces and bones of its part, as a scene has them.
fn pieces(name: &str, k: &Kit, paint: Option<&Paint>) -> String {
    let mut rows = String::new();
    for (i, b) in k.blocks.iter().enumerate() {
        let arm = matches!(&b.bone[..3], "arm" | "for" | "han");
        let c = [(b.what as f64 + 0.5) / 10.0, (i % 58 + 1) as f64 / 60.0, arm as u32 as f64];
        let r = if b.round > 0.0 { format!("round: {}, ", num(b.round)) } else { String::new() };
        let pts: Vec<String> = b.pts.iter().map(|p| vec(p)).collect();
        let own = paint.map(|p| p.coat(coats::part_of(b, &k.j))).filter(|c| *c > 0).map_or(String::new(), |c| format!("_c{c}"));
        let _ = write!(rows, "(name: \"{}_{i}\", points: [{}], {r}color: Some({}), material: \"{name}{own}\", bone: \"{}\", collide: false),\n            ", SLOTS[b.slot], pts.join(", "), vec(&c), b.bone);
    }
    let h = num(k.tall / 2.0);
    let _ = write!(rows, "(name: \"solid\", box: (0.12, {h}, 0.16), at: (0, {h}, 0), render: false),");
    let bones: Vec<String> = k.bones.iter().map(|(n, p, u)| format!("(name: \"{n}\", pivot: {}, parent: \"{u}\")", vec(p))).collect();
    format!("[\n            {rows}\n        ], bones: [{}]", bones.join(", "))
}

/// A robot that plays: drawn, with a body, and one clip that does nothing (physics moves it).
/// What a unit of these parts weighs (kg).
pub fn weighs(spec: Spec) -> f32 {
    let t = player("", &build(spec));
    t.split_once("doll: Some((mass: ").and_then(|t| t.1.split(',').next()?.trim().parse().ok()).unwrap_or(0.0)
}

pub fn player(name: &str, k: &Kit) -> String {
    painted(name, k, None)
}
/// The same, each part of the material this paint has for it.
pub fn painted(name: &str, k: &Kit, paint: Option<&Paint>) -> String {
    // (Two of them, the same but for the lamps on its hands: `eyes` in its material.)
    let still = [("still", "off"), ("holds", "on")].map(|(n, l)| format!("(name: \"{n}\", length: 1, loop: true, face: [(0, \"{l}\")], tracks: [(bone: \"head\", turn: [(0, (0, 0, 0))])])")).join(", ");
    format!("        (name: \"{name}\", pieces: {}, {} clips: [{still}], faces: Some((looks: [(\"off\", 0, 0), (\"on\", 1, 0)]))),", pieces(name, k, paint), body(k))
}

// ---- The body ----
const LIMBS: [&str; 9] = ["pelvis", "chest", "head", "arm_r", "fore_r", "hand_r", "thigh_r", "shin_r", "foot_r"];
/// What a limb weighs at least, as a share of the whole: motors go down to the fingertips.
const LEAST: [f64; 9] = [0.0, 0.0, 0.030, 0.020, 0.015, 0.008, 0.070, 0.040, 0.013];

struct Dice(u64);
impl Dice {
    fn next(&mut self) -> f64 {
        self.0 = self.0.wrapping_add(0x9e3779b97f4a7c15);
        let mut z = self.0;
        z = (z ^ (z >> 30)).wrapping_mul(0xbf58476d1ce4e5b9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94d049bb133111eb);
        ((z ^ (z >> 31)) >> 11) as f64 / (1u64 << 53) as f64
    }
}

/// The one box each limb is to physics: its low and high corners in the limb's own frame, and what it weighs. It holds
/// what is drawn but for the last few percent, so that a spike doesn't make a wall. Arms are measured along the arm:
/// (ahead, up the arm, out).
fn boxes(k: &Kit) -> [(P, P, f64); 9] {
    let j = &k.j;
    std::array::from_fn(|i| {
        let bone = LIMBS[i];
        let own: Vec<(&Block, Vec<(DVec3, f64)>, f64)> = k.blocks.iter().filter(|b| b.bone == bone || bone == "hand_r" && b.bone.starts_with("hand_") && b.bone.ends_with("_r")).map(|b| { let (p, v) = hull(&b.pts); (b, p, v) }).collect();
        let whole: f64 = own.iter().filter(|b| !b.0.free).map(|b| b.2).sum();
        let mut q: [Vec<f64>; 3] = Default::default();
        let mut dice = Dice(7 + i as u64);
        for (b, planes, v) in own.iter().filter(|b| !b.0.free) {
            let lo = b.pts.iter().fold(DVec3::INFINITY, |m, p| m.min(DVec3::from(*p)));
            let hi = b.pts.iter().fold(DVec3::NEG_INFINITY, |m, p| m.max(DVec3::from(*p)));
            let mut n = ((4000.0 * v / whole) as usize).max(20);
            while n > 0 {
                let p = lo + (hi - lo) * DVec3::new(dice.next(), dice.next(), dice.next());
                if planes.iter().any(|(m, d)| m.dot(p) > d + 1e-9) {
                    continue;
                }
                n -= 1;
                let p = if (3..6).contains(&i) {
                    let (y, z) = (p.y - j.shoulder, p.z - j.shoulder_z);
                    [p.x, R * (y - z), R * (y + z)]
                } else {
                    p.to_array()
                };
                q.iter_mut().zip(p).for_each(|(q, x)| q.push(x));
            }
        }
        let (mut lo, mut hi) = ([0.0; 3], [0.0; 3]);
        for a in 0..3 {
            q[a].sort_by(f64::total_cmp);
            let at = |u: f64| q[a].get(((q[a].len().max(1) - 1) as f64 * u).round() as usize).copied().unwrap_or(0.0);
            let (l, h) = (at(0.03), at(0.97));
            (lo[a], hi[a]) = (l - (h - l) * 0.032, h + (h - l) * 0.032);
        }
        (lo, hi, own.iter().map(|b| b.2 * DENSITY[b.0.what]).sum())
    })
}

/// `doll:` of a robot: boxes that hang together as its joints do, and its weight.
fn body(k: &Kit) -> String {
    let (j, b) = (&k.j, boxes(k));
    let whole = size(k).mass;
    let mut kg = b.map(|x| x.2);
    kg[1] += 0.6 * INSIDE;
    kg[0] += 0.4 * INSIDE;
    for (kg, least) in kg.iter_mut().zip(LEAST) {
        *kg = kg.max(least * whole);
    }
    let mut out: Vec<String> = Vec::new();
    let mut limb = |i: usize, n: &str, a: P, b: P, wide: f64, more: &str| {
        let bone = LIMBS[i].trim_end_matches("_r");
        let bone = if n.is_empty() { bone.to_string() } else { format!("{bone}_{n}") };
        out.push(format!("(bone: \"{bone}\", from: Some({}), to: {}, wide: {}, share: {}{more})", vec(&a), vec(&b), num(wide), num(kg[i] / whole)));
    };
    let upright = |i: usize, s: f64| {
        let (lo, hi, _) = b[i];
        let (x, z) = ((lo[0] + hi[0]) / 2.0, s * (lo[2] + hi[2]) / 2.0);
        let half = [(hi[0] - lo[0]) / 2.0, if s != 0.0 { (hi[2] - lo[2]) / 2.0 } else { hi[2].max(-lo[2]) }];
        let ends = ([x, hi[1], z], [x, lo[1], z]);
        let (a, b) = if s != 0.0 { ends } else { (ends.1, ends.0) };
        (a, b, half[0].min(half[1]), format!(", block: Some(({}, {}))", num(half[0]), num(half[1])))
    };
    for (i, more) in [(0, ""), (1, ", swing: 34, twist: 32, rub: 5"), (2, ", swing: 46, twist: 78, rub: 2")] {
        let (p, q, w, block) = upright(i, 0.0);
        limb(i, "", p, q, w, &format!("{block}{more}"));
    }
    for (n, s) in [("r", 1.0), ("l", -1.0)] {
        for (i, more) in [(3, format!(", cone: Some((0.62, -0.30, {:.2})), swing: 108, twist: 80, rub: 1.2", 0.72 * s)), (4, format!(", hinge: Some((0, {:.5}, {:.5})), least: -4, most: 148, rub: 0.6, apart: true", R * s, R)), (5, ", swing: 62, twist: 100, rub: 0.2, apart: true".into())] {
            let (lo, hi, _) = b[i];
            let (x, o) = ((lo[0] + hi[0]) / 2.0, (lo[2] + hi[2]) / 2.0);
            let at = |t: f64| [x, j.shoulder + R * (t + o), s * (j.shoulder_z + R * (o - t))];
            let half = [(hi[0] - lo[0]) / 2.0, (hi[2] - lo[2]) / 2.0];
            if i == 5 {
                // (Fingers and palm are round: that is what a ball is caught with.)
                limb(i, n, at(hi[1]), at(lo[1]), 0.5 * (hi[0] - lo[0]), &more);
            } else {
                limb(i, n, at(hi[1]), at(lo[1]), half[0].min(half[1]), &format!(", block: Some(({}, {})){more}", num(half[0]), num(half[1])));
            }
        }
        for (i, more) in [(6, format!(", cone: Some((0.62, -0.77, {:.2})), swing: 74, twist: 34, rub: 3", 0.12 * s)), (7, ", hinge: Some((0, 0, -1)), least: -2, most: 145, rub: 1.5, apart: true".into())] {
            let (p, q, w, block) = upright(i, s);
            limb(i, n, p, q, w, &format!("{block}{more}"));
        }
        let (lo, hi, _) = b[8];
        let (z, h) = (s * (lo[2] + hi[2]) / 2.0, 0.5 * hi[1].min(0.10));
        limb(8, n, [lo[0], h, z], [hi[0], h, z], h, &format!(", swing: 42, twist: 22, rub: 0.8, apart: true, sole: {}", num((hi[2] - lo[2]) / 2.0)));
    }
    format!("doll: Some((mass: {}, grip: (0, {}, 0), rise: (\"still\", \"still\"), limbs: [{}])),", num(whole), num(j.neck), out.join(", "))
}

// ---- Poses ----
/// How one stands, in shares of the robot's own arm and leg, so that a pose fits every mix. `drop`: how far the hips
/// are down; the body, the chest and the head: how they are turned (degrees: leans to its left, turns to its left, tips
/// back); feet and hands, right then left: (ahead, up, out), and how a foot is tipped and turned. Hands go from their
/// shoulder.
#[derive(Debug, Clone, Copy)]
pub struct Pose {
    pub name: &'static str,
    /// How long a breath takes (s; 0: it doesn't move), and by how much the head goes about.
    pub breath: f64,
    pub drop: f64,
    pub body: P,
    pub chest: P,
    pub head: P,
    pub feet: [(P, f64, f64); 2],
    /// How far a knee is turned out beyond its toes (degrees, to its left).
    pub knees: [f64; 2],
    pub hands: [P; 2],
}

pub const STAND: Pose = Pose { name: "stand", breath: 4.0, drop: 0.02, body: [0.0; 3], chest: [0.0; 3], head: [0.0; 3], feet: [([0.05, 0.0, 0.09], 0.0, -14.0), ([-0.05, 0.0, 0.09], 0.0, 16.0)], knees: [0.0; 2], hands: [[0.10, -0.90, 0.22], [0.06, -0.92, 0.22]] };
pub const PROUD: Pose = Pose { name: "proud", breath: 3.4, drop: 0.03, body: [2.0, 8.0, 0.0], chest: [-2.0, 14.0, 3.0], head: [0.0, 16.0, -4.0], feet: [([-0.06, 0.0, 0.14], 0.0, -22.0), ([0.10, 0.0, 0.10], 0.0, 8.0)], knees: [0.0; 2], hands: [[0.16, -0.66, 0.34], [0.02, -0.92, 0.26]] };
pub const HIP: Pose = Pose { name: "hip", breath: 4.6, drop: 0.02, body: [5.0, 10.0, 0.0], chest: [-5.0, 6.0, 2.0], head: [3.0, 14.0, 2.0], feet: [([0.02, 0.0, 0.04], 0.0, -8.0), ([0.06, 0.0, 0.22], 0.0, 26.0)], knees: [0.0; 2], hands: [[0.02, -0.92, 0.22], [0.08, -0.56, 0.22]] };
/// Arms a little off the body, straight ahead: to be looked at from all sides.
pub const SHOWN: Pose = Pose { name: "shown", breath: 4.4, drop: 0.015, body: [0.0; 3], chest: [0.0, 0.0, 1.0], head: [0.0; 3], feet: [([0.0, 0.0, 0.12], 0.0, -10.0), ([0.0, 0.0, 0.12], 0.0, 10.0)], knees: [0.0; 2], hands: [[0.06, -0.86, 0.38], [0.06, -0.86, 0.38]] };

/// The pilot's stance on the uniform page, the other way round: the weight on the left leg, the right one set aside.
pub const POISE: Pose = Pose { name: "poise", breath: 4.2, drop: 0.045, body: [5.0, 0.0, 0.0], chest: [-3.0, 0.0, 2.0], head: [0.0; 3], feet: [([0.06, 0.0, 0.56], 0.0, -34.0), ([-0.02, 0.0, 0.10], 0.0, 10.0)], knees: [62.0, 0.0], hands: [[0.08, -0.84, 0.26], [0.16, -0.74, 0.36]] };

/// Still, wide, the head low: somebody one would rather not meet.
pub const LOOM: Pose = Pose { name: "loom", breath: 5.2, drop: 0.03, body: [0.0; 3], chest: [0.0, 0.0, -5.0], head: [0.0, 0.0, -9.0], feet: [([0.04, 0.0, 0.26], 0.0, -16.0), ([-0.04, 0.0, 0.26], 0.0, 16.0)], knees: [0.0; 2], hands: [[0.10, -0.80, 0.42], [0.10, -0.80, 0.42]] };

fn rot(axis: DVec3, deg: f64) -> DMat3 {
    DMat3::from_axis_angle(axis.normalize(), deg.to_radians())
}

/// Degrees: x leans to its left, y turns to its left, z tips it back (below 0: forward).
fn turned(t: P) -> DMat3 {
    rot(DVec3::Y, t[1]) * rot(DVec3::Z, t[2]) * rot(DVec3::X, t[0])
}

/// The engine's Euler angles (x, then y, then z), in degrees.
fn degrees(m: DMat3) -> P {
    let at = |r: usize, c: usize| m.col(c)[r];
    [at(2, 1).atan2(at(2, 2)), (-at(2, 0)).clamp(-1.0, 1.0).asin(), at(1, 0).atan2(at(0, 0))].map(f64::to_degrees)
}

fn frame(d: DVec3, n: DVec3) -> DMat3 {
    let d = d.normalize();
    let n = (n - d * n.dot(d)).normalize();
    DMat3::from_cols(d, n, d.cross(n))
}

/// Turns a chain of two from `rest` (three joints) so that it goes from start to end, its joint out towards `pole`.
fn chain(rest: [DVec3; 3], start: DVec3, end: DVec3, pole: DVec3, side_rest: DVec3) -> [DMat3; 2] {
    let (u, v) = (rest[1] - rest[0], rest[2] - rest[1]);
    let (a, b) = (u.length(), v.length());
    let d = end - start;
    let far = d.length().max((a - b).abs() + 0.03).min((a + b) * 0.998);
    let w = d.normalize();
    let out = (pole - w * pole.dot(w)).normalize();
    let t = (a * a + far * far - b * b) / (2.0 * far);
    let mid = w * t + out * (a * a - t * t).max(0.0).sqrt();
    let n = out.cross(w);
    [frame(mid, n) * frame(u, side_rest).transpose(), frame(w * far - mid, n) * frame(v, side_rest).transpose()]
}

/// Every bone's turn in a pose, on the one above it (degrees), and the hips' way.
pub(crate) fn posed(k: &Kit, p: &Pose) -> (Vec<(String, P)>, DVec3) {
    let j = &k.j;
    let at = |n: &str| DVec3::from(k.at(n));
    let leg = j.hip - j.ankle;
    let hips = at("pelvis") - DVec3::Y * p.drop * leg;
    let (pelvis, chest, head) = (turned(p.body), turned(p.chest), turned(p.head));
    let on_chest = hips + pelvis * (at("chest") - at("pelvis"));
    let arm = j.upper + j.fore;
    let yaw = turned([0.0, p.chest[1], 0.0]);
    let mut turns: Vec<(String, P)> = vec![("pelvis".into(), degrees(pelvis)), ("chest".into(), degrees(pelvis.transpose() * chest)), ("head".into(), degrees(chest.transpose() * head))];
    for (i, (n, s)) in [("r", 1.0), ("l", -1.0)].into_iter().enumerate() {
        let names = ["thigh", "shin", "foot"].map(|b| format!("{b}_{n}"));
        let start = hips + pelvis * (at(&names[0]) - at("pelvis"));
        let (f, tip, toe) = p.feet[i];
        let end = DVec3::new(f[0] * leg, j.ankle + f[1] * leg, s * (j.hip_z + f[2] * leg * 0.6));
        let aim = turned([0.0, toe, 0.0]);
        let [a, b] = chain([0, 1, 2].map(|x| at(&names[x])), start, end, turned([0.0, p.knees[i], 0.0]) * aim * DVec3::new(1.0, 0.12, 0.0), DVec3::NEG_Z);
        let c = turned([0.0, toe, tip]);
        turns.extend([(names[0].clone(), degrees(pelvis.transpose() * a)), (names[1].clone(), degrees(a.transpose() * b)), (names[2].clone(), degrees(b.transpose() * c))]);
        // (The elbow points back and out.)
        let names = ["arm", "fore", "hand"].map(|b| format!("{b}_{n}"));
        let start = on_chest + chest * (at(&names[0]) - at("chest"));
        let h = p.hands[i];
        let end = start + yaw * (DVec3::new(h[0], h[1], s * h[2]) * arm);
        let [a, b] = chain([0, 1, 2].map(|x| at(&names[x])), start, end, yaw * DVec3::new(-0.75, -0.55, s * 0.55), DVec3::new(0.0, s * R, R));
        turns.extend([(names[0].clone(), degrees(chest.transpose() * a)), (names[1].clone(), degrees(a.transpose() * b)), (names[2].clone(), [0.0; 3])]);
    }
    (turns, hips - at("pelvis"))
}

/// By how much a bone goes to and fro with a breath (degrees).
pub(crate) fn breath(bone: &str) -> P {
    match bone {
        "chest" => [0.6, 1.2, 1.4],
        "head" => [0.8, 4.0, 1.6],
        "arm_r" => [1.2, 0.0, 1.6],
        "arm_l" => [-1.2, 0.0, 1.6],
        _ => [0.0; 3],
    }
}

include!("forge_slots.rs");

#[cfg(test)]
mod tests {
    use super::*;
    use std::path::Path;

    /// The numbers in a text, and the text without them.
    fn numbers(s: &str) -> (String, Vec<f64>) {
        let (mut rest, mut all, mut now) = (String::new(), Vec::new(), String::new());
        for c in s.chars().chain([' ']) {
            if c.is_ascii_digit() || c == '.' || c == '-' {
                now.push(c);
            } else {
                if !now.is_empty() {
                    match now.parse() {
                        Ok(x) => { all.push(x); rest.push('@'); }
                        Err(_) => rest += &now,
                    }
                    now.clear();
                }
                rest.push(c);
            }
        }
        (rest, all)
    }

    #[test]
    fn it_builds_the_robots_the_tool_builds() {
        let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("scenes/clubs");
        let mut n = 0;
        let (mut mean, mut all) = (0.0, 0.0);
        for (c, club) in CLUBS.iter().enumerate().take(8) {
            let text = ["", "_more", "_bench"].map(|x| std::fs::read_to_string(dir.join(format!("{}{x}.ron", club.id))).unwrap()).concat();
            for (number, spec) in FILED.iter().map(|k| &SQUADS[c][*k]) {
                let name = format!("SIDE_{}_{number}", club.id);
                let k = build(*spec);
                let m = material(&name, &k, &Paint::club(c, false), *number);
                let theirs = text.lines().find(|l| l.contains(&format!("(name: \"{name}\", image"))).unwrap().trim();
                // (There the clubs' colours are written in capitals.)
                let (m, theirs) = (m.to_lowercase(), theirs.to_lowercase());
                let same = m.bytes().zip(theirs.bytes()).position(|(a, b)| a != b).unwrap_or(m.len());
                assert!(m == theirs, "{name}: {}\n{}", &m[same.saturating_sub(60)..(same + 60).min(m.len())], &theirs[same.saturating_sub(60)..(same + 60).min(theirs.len())]);
                let p = player(&name, &k);
                let at = text.find(&format!("        (name: \"{name}\", pieces: [")).unwrap();
                let theirs = &text[at..at + text[at..].find("looks: [(\"off\"").unwrap()];
                let ours = &p[..p.find("looks: [(\"off\"").unwrap()];
                let (a, b) = (theirs.split_once("doll: ").unwrap(), ours.split_once("doll: ").unwrap());
                let (x, y) = (numbers(a.0), numbers(b.0));
                assert_eq!(x.0, y.0, "{name}");
                assert!(x.1.iter().zip(&y.1).all(|(x, y)| (x - y).abs() < 1.5e-4), "{name}: a block elsewhere");
                // (The boxes come from points thrown at random: not the same ones.)
                let (x, y) = (numbers(a.1), numbers(b.1));
                assert_eq!(x.0, y.0, "{name}");
                for (x, y) in x.1.iter().zip(&y.1) {
                    let d = y - x;
                    assert!(d.abs() < 0.025 + 0.0005 * x.abs(), "{name}: {x} and {y}");
                    (mean, all) = (mean + d.abs(), all + 1.0);
                }
                n += 1;
            }
        }
        assert_eq!(n, 120);
        assert!(mean / all < 0.0015, "{}", mean / all);
    }

    #[test]
    fn every_mix_stands() {
        let mut dice = Dice(3);
        for _ in 0..40 {
            let s = Spec(std::array::from_fn(|k| (dice.next() * Spec::choices(k).len() as f64) as u8));
            let k = build(s);
            let z = size(&k);
            assert!((75.0..230.0).contains(&z.mass) && (1.5..2.4).contains(&z.tall) && z.wide > 0.4, "{s:?} {z:?}");
            // Shown somewhere it has all its corners, its feet on the ground and its paint.
            let shape = crate::unit::shape(&k, [0.02; 2]);
            let m = shape.painted(&Paint::club(2, false), 38, &[0.0; crate::wear::ZONES]);
            let (w, h, px) = m.image.as_ref().unwrap();
            assert!(px.len() == (w * h * 4) as usize && m.idx.iter().all(|i| (*i as usize) < m.points.len()));
            assert_eq!(shape.unit.part.iter().map(|p| p[1]).sum::<u32>() as usize, m.idx.len());
            for p in [STAND, PROUD, HIP, SHOWN, POISE, LOOM] {
                for t in [0.0, 1.0, 2.3] {
                    let places = shape.unit.places(&crate::unit::Bent::posed(&k, &p, t), glam::Vec3::ZERO, glam::Quat::IDENTITY);
                    let low = (0..15).flat_map(|i| {
                        let [a, n] = shape.unit.part[i];
                        let (m, at, (p, q)) = (&m, shape.unit.at[i], places[i]);
                        (a..a + n).map(move |k| (p + q * (glam::Vec3::from(m.points[m.idx[k as usize] as usize].pos) - at)).y)
                    }).fold(9.0f32, f32::min);
                    assert!(low.abs() < 0.035, "{s:?}: its lowest point is at {low}");
                }
            }
        }
    }
}
