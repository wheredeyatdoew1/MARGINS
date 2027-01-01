//! An agon unit to be looked at: the blocks of a [`Kit`] as a model in small pictures, painted here instead of on the
//! graphics card, so that another colour is only another image. What the paint looks like is `forge::material`'s, line
//! by line.

use crate::clay::{Clay, End, Look as How, PLAIN, Raw, Rgb, mix, skin};
use crate::coats::{self, Tag};
use crate::forge::{self, Kit, Paint, Pose, hex, mixed};
use crate::logos;
use crate::wear::{SKULL, TRUNK, ZONES, a_leg, an_arm};
use glam::{EulerRot, Quat, Vec2, Vec3};
use russet_render::inset::{Model, Piece};
use std::path::Path;
use std::sync::{Arc, OnceLock, RwLock};

pub const BONES: [&str; 15] = ["pelvis", "chest", "head", "arm_r", "fore_r", "hand_r", "arm_l", "fore_l", "hand_l", "thigh_r", "shin_r", "foot_r", "thigh_l", "shin_l", "foot_l"];
/// Which bone each hangs on.
pub const ABOVE: [usize; 15] = [0, 0, 1, 1, 3, 4, 1, 6, 7, 0, 9, 10, 0, 12, 13];

/// Which part of the body each belongs to ([`crate::wear`]).
pub const ZONE: [usize; 15] = [TRUNK, TRUNK, SKULL, an_arm(0), an_arm(0), an_arm(0), an_arm(1), an_arm(1), an_arm(1), a_leg(0), a_leg(0), a_leg(0), a_leg(1), a_leg(1), a_leg(1)];

/// Where its joints are, and which triangles each bone has.
#[derive(Clone, Default)]
pub struct Unit {
    pub at: [Vec3; 15],
    pub part: [[u32; 2]; 15],
    pub tall: f32,
    /// From the hips to the ankle.
    pub leg: f32,
    /// Where on its front and back the number is; its chest's middle.
    pub chest: Vec3,
}

/// Every bone's turn on the one above it, and how far the hips are from where they are at rest.
#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Bent {
    pub turn: [Quat; 15],
    pub hips: Vec3,
}

impl Default for Bent {
    fn default() -> Bent {
        Bent { turn: [Quat::IDENTITY; 15], hips: Vec3::ZERO }
    }
}

impl Bent {
    /// A pose of the forge's, so far through a breath (s).
    pub fn posed(k: &Kit, p: &Pose, clock: f32) -> Bent {
        let (turns, hips) = forge::posed(k, p);
        let wave = if p.breath > 0.0 { (clock as f64 / p.breath * std::f64::consts::TAU).sin() } else { 0.0 };
        let mut out = Bent { hips: hips.as_vec3(), ..Default::default() };
        for (b, t) in &turns {
            let Some(i) = BONES.iter().position(|n| n == b) else { continue };
            let by = forge::breath(b);
            let [x, y, z] = [0, 1, 2].map(|k| ((t[k] + by[k] * wave) as f32).to_radians());
            out.turn[i] = Quat::from_euler(EulerRot::ZYX, z, y, x);
        }
        out
    }
}

/// The joint between two limbs of these lengths, on the side of `pole`.
fn bent(a: Vec3, b: Vec3, la: f32, lb: f32, pole: Vec3) -> Vec3 {
    let d = b - a;
    let l = d.length().clamp((la - lb).abs() + 0.005, la + lb - 0.002);
    let w = d.normalize_or(Vec3::NEG_Y);
    let out = (pole - w * pole.dot(w)).normalize_or(w.any_orthonormal_vector());
    let t = (la * la + l * l - lb * lb) / (2.0 * l);
    a + w * t + out * (la * la - t * t).max(0.0).sqrt()
}

impl Unit {
    /// Where every bone is and how it is turned, for one that stands at `root` (on the ground), turned by `turn`.
    pub fn places(&self, b: &Bent, root: Vec3, turn: Quat) -> [(Vec3, Quat); 15] {
        let mut out = [(Vec3::ZERO, Quat::IDENTITY); 15];
        out[0] = (root + turn * (self.at[0] + b.hips), turn * b.turn[0]);
        for i in 1..15 {
            let (p, q) = out[ABOVE[i]];
            out[i] = (p + q * (self.at[i] - self.at[ABOVE[i]]), q * b.turn[i]);
        }
        out
    }
    /// A celebration ([`crate::party`]) `t` seconds after it began, on the spot: for somebody who is only looked at. (On the
    /// field its muscles do it.)
    pub fn celebrates(&self, kind: u32, t: f32, root: Vec3, turn: Quat) -> [(Vec3, Quat); 15] {
        use crate::party;
        let long = party::lasts(kind);
        let ease = |a: f32, b: f32| { let u = ((t - a) / (b - a)).clamp(0.0, 1.0); u * u * (3.0 - 2.0 * u) };
        // (They come out of standing about, and go back to it.)
        let much = ease(0.0, 0.35) * (1.0 - ease(long - 0.1, long + 0.45));
        let q = party::pose(kind, t.clamp(0.0, long));
        let at = &self.at;
        let (thigh, shin) = (at[10].distance(at[9]), at[11].distance(at[10]));
        let walks = if q.go[0].abs() > 0.3 && !q.kneels { (q.go[0].abs() / 1.4).min(1.0) * much } else { 0.0 };
        let down = if q.kneels || kind == party::KNEE { let on = if kind == party::KNEE { ease(0.25, 0.75) * (1.0 - ease(2.6, 3.1)) } else { much * (1.0 - ease(1.6, 2.1)) }; on * (at[0].y - thigh - 0.10 - (at[0].y - at[9].y)) } else { 0.0 };
        let low = 0.34 * self.leg * q.low * much + 0.012;
        let up = party::hops(kind).filter(|h| t > h[2] && t < h[3] + 0.5).map_or(0.0, |h| {
            let u = (t - h[2]).rem_euclid(h[0]);
            if t - u < h[3] { (h[1] * u - 4.905 * u * u).max(0.0) } else { 0.0 }
        });
        // (Flat on the floor for a moment, and up again.)
        let flat = if kind == party::FLOP { ease(party::RUN_UP, party::RUN_UP + 0.45) * (1.0 - ease(2.0, 2.7)) } else { 0.0 };
        let sway = if q.go[1] != 0.0 && matches!(kind, party::SWAY | party::STRUMS | party::SHUFFLE) { 0.13 * (std::f32::consts::TAU * 0.95 * t).sin() * much } else { 0.0 };
        let turn = turn * Quat::from_rotation_y(-q.yaw * much);
        let bow = (q.dips + 0.6 * q.lean) * much;
        let mut out = [(Vec3::ZERO, Quat::IDENTITY); 15];
        // Everything first as if they stood at 0 and looked along +x.
        out[0] = (at[0] + Vec3::new(-0.10 * q.dips * much, up - low.max(down), sway), Quat::from_rotation_y(-0.35 * q.twist * much) * Quat::from_rotation_z(-0.45 * bow));
        let hang = |out: &[(Vec3, Quat); 15], i: usize, j: usize| out[i].0 + out[i].1 * (at[j] - at[i]);
        out[1] = (hang(&out, 0, 1), Quat::from_rotation_y(-q.twist * much) * Quat::from_rotation_z(-1.1 * bow));
        let nod = q.look.map_or(0.0, |l| (l / 3.0).atan().clamp(-0.6, 0.7)) * much;
        out[2] = (hang(&out, 1, 2), Quat::from_rotation_y(-0.4 * q.twist * much - (q.aside / 3.0).atan() * much) * Quat::from_rotation_z(0.75 * nod - 0.6 * bow));
        for side in 0..2 {
            let s = [1.0f32, -1.0][side];
            // An arm: from hanging down to where the hand is to be.
            let (a, e, w) = (3 + side * 3, 4 + side * 3, 5 + side * 3);
            let (la, lb) = (at[e].distance(at[a]), at[w].distance(at[e]));
            let k = (la + lb) / 0.52;
            let rest = Vec3::new(0.07, -0.485, 0.10);
            let hand = q.hands[side].map_or(rest, |h| h.0);
            let swing = Vec3::new(0.16 * walks * (std::f32::consts::TAU * 0.85 * t).sin() * s, 0.0, 0.0);
            let h = (rest.lerp(hand, much) + if q.hands[side].is_none() { swing } else { Vec3::ZERO }) * k;
            let from = hang(&out, 1, a);
            let chest = Quat::from_rotation_y(-0.5 * q.twist * much);
            let to = from + chest * Vec3::new(h.x, h.y, h.z * s);
            let elbow = bent(from, to, la, lb, chest * Vec3::new(-0.45, -0.75, s * 0.75));
            let straight = Quat::from_rotation_arc((at[e] - at[a]).normalize(), Vec3::NEG_Y);
            let one = Quat::from_rotation_arc(Vec3::NEG_Y, (elbow - from).normalize()) * straight;
            let two = Quat::from_rotation_arc(one * (at[w] - at[e]).normalize(), (to - elbow).normalize_or(Vec3::NEG_Y)) * one;
            out[a] = (from, one);
            out[e] = (hang(&out, a, e), two);
            out[w] = (hang(&out, e, w), two);
            // A leg: its foot stays where it is, unless they walk or kneel.
            let (a, e, w) = (9 + side * 3, 10 + side * 3, 11 + side * 3);
            let from = hang(&out, 0, a);
            let ph = std::f32::consts::TAU * 0.85 * t + if side == 0 { 0.0 } else { std::f32::consts::PI };
            let mut to = at[w] + Vec3::new(0.19 * walks * ph.sin(), up + 0.09 * walks * ph.cos().max(0.0), 0.0);
            let k = if down > 0.0 { down / (at[0].y - thigh - 0.10 - (at[0].y - at[9].y)) } else { 0.0 };
            let mut toe = 0.0;
            if side == 0 {
                to.x += k * (thigh * 0.96);
            } else {
                to += Vec3::new(-shin * 0.94, 0.02, 0.0) * k;
                toe = -1.15 * k;
            }
            let knee = bent(from, to, thigh, shin, Vec3::new(1.0, if side == 1 { -0.5 * k } else { 0.3 * k }, s * 0.10));
            out[a] = (from, Quat::from_rotation_arc((at[e] - at[a]).normalize(), (knee - from).normalize()));
            out[e] = (hang(&out, a, e), Quat::from_rotation_arc((at[w] - at[e]).normalize(), (to - knee).normalize_or(Vec3::NEG_Y)));
            out[w] = (hang(&out, e, w), Quat::from_rotation_z(toe));
        }
        if flat > 0.0 {
            let over = Quat::from_rotation_z(-1.5 * flat);
            let arc = 0.36 * (std::f32::consts::PI * ease(party::RUN_UP, party::RUN_UP + 0.45)).sin();
            out.iter_mut().for_each(|(p, r)| (*p, *r) = (over * *p + Vec3::new(-0.85 * flat, 0.16 * flat + arc, 0.0), over * *r));
        }
        out.map(|(p, r)| (root + turn * p, turn * r))
    }

    pub fn pieces(&self, model: u32, places: &[(Vec3, Quat); 15]) -> impl Iterator<Item = Piece> {
        let (at, part, places) = (self.at, self.part, *places);
        (0..15).filter(move |i| part[*i][1] > 0).map(move |i| {
            let (p, q) = places[i];
            Piece { model, part: part[i], at: p - q * at[i], turn: q, ..Default::default() }
        })
    }
}

// ---- Shapes ----
/// The flat faces round a block's corners, each with its corners in order (they turn left, seen from outside).
fn faces(pts: &[[f64; 3]]) -> Vec<(Vec3, Vec<Vec3>)> {
    let q: Vec<Vec3> = pts.iter().map(|p| Vec3::new(p[0] as f32, p[1] as f32, p[2] as f32)).collect();
    let mid = q.iter().sum::<Vec3>() / q.len() as f32;
    let mut out: Vec<(Vec3, Vec<Vec3>)> = Vec::new();
    for a in 0..q.len() {
        for b in a + 1..q.len() {
            for c in b + 1..q.len() {
                let n = (q[b] - q[a]).cross(q[c] - q[a]);
                if n.length() < 1e-8 {
                    continue;
                }
                let mut n = n.normalize();
                if n.dot(mid - q[a]) > 0.0 {
                    n = -n;
                }
                let d = n.dot(q[a]);
                // (Two faces can look almost the same way and still be two: only one that has these corners is this one.)
                if out.iter().any(|f| f.0.dot(n) > 0.9999 && [a, b, c].iter().all(|i| f.0.dot(q[*i] - f.1[0]).abs() < 4e-5)) || q.iter().any(|p| n.dot(*p) > d + 2e-5) {
                    continue;
                }
                let mut on: Vec<Vec3> = Vec::new();
                for p in q.iter().filter(|p| (n.dot(**p) - d).abs() < 4e-5) {
                    if on.iter().all(|o| o.distance(*p) > 1e-5) {
                        on.push(*p);
                    }
                }
                if on.len() < 3 {
                    continue;
                }
                let m = on.iter().sum::<Vec3>() / on.len() as f32;
                let u = (on[0] - m).normalize_or(n.any_orthonormal_vector());
                let v = n.cross(u);
                on.sort_by(|x, y| (*x - m).dot(v).atan2((*x - m).dot(u)).total_cmp(&(*y - m).dot(v).atan2((*y - m).dot(u))));
                // (Whatever lies inside of the others' outline is no corner of it.)
                while let Some(k) = (0..on.len()).find(|&k| { let (p, q, r) = (on[(k + on.len() - 1) % on.len()], on[k], on[(k + 1) % on.len()]); on.len() > 3 && (q - p).cross(r - q).dot(n) < -1e-7 }) {
                    on.remove(k);
                }
                out.push((n, on));
            }
        }
    }
    out
}

/// Which bone a block goes with (fingers go with their hand).
fn bone_of(b: &str) -> usize {
    let b = if b.starts_with("hand_") { if b.ends_with("_r") || b == "hand_r" { "hand_r" } else { "hand_l" } } else { b };
    BONES.iter().position(|n| *n == b).unwrap_or(0)
}

/// One face with a place of its own in the image: where that is (dots), how fine, its corner and its two ways, and what
/// it is on.
struct Tile {
    dot: f32,
    at: [u32; 2],
    size: [u32; 2],
    origin: Vec3,
    u: Vec3,
    v: Vec3,
    n: Vec3,
    what: usize,
    arm: bool,
    zone: usize,
    part: usize,
    /// The edges of its face, as lines in its two ways (which way in, how far), and how far in one can get (m).
    rim: Vec<Vec3>,
    deep: f32,
}

/// A unit's shape, once: only its paint changes.
pub struct Shape {
    pub unit: Unit,
    clay: Clay,
    tiles: Vec<Tile>,
    image: [u32; 2],
    /// Which corners are whose, block by block.
    plain: Vec<([u32; 2], Of)>,
    marks: Marks,
    /// For each of its parts ([`coats::PARTS`]): where it is, whether nothing of it is ever painted, and its kit, to ask where
    /// something is written on it.
    frames: [coats::Frame; coats::PARTS.len()],
    bare: [bool; coats::PARTS.len()],
    kit: Kit,
}

/// What a block is of, where it is on the body ([`crate::wear`]), and which of [`coats::PARTS`] it belongs to.
#[derive(Clone, Copy, Debug)]
pub struct Of {
    pub what: usize,
    pub zone: usize,
    pub bone: usize,
    pub arm: bool,
    pub part: usize,
}

/// Where the numbers and signs go.
#[derive(Clone, Copy, Default)]
struct Marks {
    half: f32,
    shoulder: f32,
    shoulder_z: f32,
    waist: f32,
    neck: f32,
    knee: f32,
    ankle: f32,
    shin: f32,
    core: usize,
    shoulders: usize,
    head: usize,
}

const EDGE: How = How { crease: 0.985, ..PLAIN };

/// The blocks of `k` as one model; `fine`: how large a dot of its image is on the body and on the head (m).
pub fn shape(k: &Kit, fine: [f32; 2]) -> Shape {
    shape_in(k, fine, 1024)
}

/// The same with an image so many dots wide.
pub fn shape_in(k: &Kit, fine: [f32; 2], wide: u32) -> Shape {
    let spec = k.spec.unwrap_or(forge::Spec([0; 7]));
    let j = &k.j;
    let marks = Marks { half: k.tall as f32 / 2.0, shoulder: j.shoulder as f32, shoulder_z: j.shoulder_z as f32, waist: j.waist as f32, neck: j.neck as f32, knee: j.knee as f32, ankle: j.ankle as f32, shin: j.shin as f32, core: spec.0[1] as usize % forge::MAKES.len(), shoulders: spec.0[2] as usize % forge::MAKES.len(), head: spec.0[0] as usize % forge::HEADS.len() };
    let mut unit = Unit { tall: k.tall as f32, leg: (j.hip - j.ankle) as f32, chest: Vec3::new(0.0, j.shoulder as f32 - 0.06, 0.0), ..Default::default() };
    for (i, n) in BONES.iter().enumerate() {
        unit.at[i] = k.bones.iter().find(|b| b.0 == *n).map_or(Vec3::ZERO, |b| Vec3::new(b.1[0] as f32, b.1[1] as f32, b.1[2] as f32));
    }
    let mut clay = Clay::default();
    let (mut tiles, mut plain): (Vec<Tile>, Vec<_>) = (Vec::new(), Vec::new());
    // First what there is to paint, so that all of it finds its place; then the corners.
    let bare: [bool; coats::PARTS.len()] = std::array::from_fn(|p| k.bare(p));
    let blocks: Vec<(usize, usize, bool, Vec<(Vec3, Vec<Vec3>)>, usize)> = k.blocks.iter().map(|b| (bone_of(&b.bone), b.what, matches!(&b.bone[..3], "arm" | "for" | "han"), faces(&b.pts), coats::part_of(b, j))).collect();
    // (And what is bare where nothing is painted: it may be, one day. Not the fingers: they are too many and too small.)
    let painted = |what: usize, part: usize| matches!(what, 0 | 3 | 4) || matches!(what, 1 | 2) && bare[part] && part != coats::HANDS;
    let mut order = Vec::new();
    for (b, (bone, what, arm, faces, part)) in blocks.iter().enumerate().filter(|b| painted(b.1.1, b.1.4)) {
        let dot = fine[(*bone == 2) as usize];
        for (f, (n, pts)) in faces.iter().enumerate() {
            let v = (Vec3::Y - *n * n.y).normalize_or((Vec3::X - *n * n.x).normalize_or(Vec3::Z));
            let u = v.cross(*n);
            let (lo, hi) = pts.iter().fold((Vec2::MAX, Vec2::MIN), |(a, b), p| { let q = Vec2::new(p.dot(u), p.dot(v)); (a.min(q), b.max(q)) });
            let size = ((hi - lo) / dot).ceil().as_uvec2() + 3;
            let origin = u * (lo.x - 1.5 * dot) + v * (lo.y - 1.5 * dot) + *n * pts[0].dot(*n);
            order.push((b, f, tiles.len()));
            let flat: Vec<Vec2> = pts.iter().map(|p| Vec2::new((*p - origin).dot(u), (*p - origin).dot(v))).collect();
            let mid = flat.iter().sum::<Vec2>() / flat.len() as f32;
            let rim: Vec<Vec3> = (0..flat.len()).filter_map(|i| {
                let (a, b) = (flat[i], flat[(i + 1) % flat.len()]);
                let way = (b - a).perp().try_normalize()?;
                let way = if way.dot(mid - a) < 0.0 { -way } else { way };
                Some(way.extend(-way.dot(a)))
            }).collect();
            let deep = rim.iter().map(|l| l.dot(mid.extend(1.0))).fold(f32::MAX, f32::min);
            tiles.push(Tile { rim, deep, dot, at: [0; 2], size: size.to_array(), origin, u, v, n: *n, what: *what, arm: *arm, zone: ZONE[*bone], part: *part });
        }
    }
    let mut by: Vec<usize> = (0..tiles.len()).collect();
    by.sort_by_key(|i| std::cmp::Reverse(tiles[*i].size[1]));
    let (mut x, mut y, mut row) = (0, 0, 0);
    for i in by {
        let [w, h] = tiles[i].size;
        if x + w > wide {
            (x, y, row) = (0, y + row, 0);
        }
        tiles[i].at = [x, y];
        x += w;
        row = row.max(h);
    }
    let image = [wide, (y + row).max(1)];
    let mut tile_of = std::collections::HashMap::new();
    for (b, f, t) in &order {
        tile_of.insert((*b, *f), *t);
    }
    for (i, part) in unit.part.iter_mut().enumerate() {
        let first = clay.len();
        for (b, (_, what, arm, faces, own)) in blocks.iter().enumerate().filter(|b| b.1.0 == i) {
            // (All of a block at once, so that its line stays whole round its edges.)
            let mut r = Raw { at: Vec::new(), uv: Vec::new(), tri: Vec::new() };
            for (f, (n, pts)) in faces.iter().enumerate() {
                let from = r.at.len() as u32;
                let t = tile_of.get(&(b, f)).map(|t| &tiles[*t]);
                for p in pts {
                    r.at.push(*p);
                    r.uv.push(t.map_or(Vec2::NEG_ONE, |t| {
                        let q = Vec2::new((*p - t.origin).dot(t.u), (*p - t.origin).dot(t.v)) / t.dot;
                        Vec2::new((t.at[0] as f32 + q.x) / image[0] as f32, (t.at[1] as f32 + q.y) / image[1] as f32)
                    }));
                }
                for k in 1..pts.len() as u32 - 1 {
                    // (Which block's own colour it has comes with the paint.)
                    r.tri.push(([from, from + k, from + k + 1], [[*what as u8, 0, tone(n.y)]; 3]));
                }
            }
            let was = clay.points.len() as u32;
            clay.add(&r, EDGE);
            plain.push(([was, clay.points.len() as u32 - was], Of { what: *what, zone: ZONE[i], bone: i, arm: *arm, part: *own }));
        }
        *part = [first, clay.len() - first];
    }
    Shape { unit, clay, tiles, image, plain, marks, frames: std::array::from_fn(|p| k.frame(p)), bare, kit: forge::build(spec) }
}

/// What looks up is a little lighter, what looks down darker (0, 1, 2).
fn tone(up: f32) -> u8 {
    if up > 0.55 { 2 } else if up < -0.45 { 0 } else { 1 }
}
fn toned(c: Rgb, t: u8) -> Rgb {
    match t { 2 => mix(c, [255; 3], 0.26), 0 => mix(c, [0x4a, 0x3a, 0x6e], 0.30), _ => c }
}

// ---- Paint ----
/// The figures and signs (`scenes/tex/robots.png`), half as large: wide, high, how much there is and how red it is.
struct Sheet(usize, Vec<[f32; 4]>);
static SHEET: OnceLock<[Arc<Sheet>; 2]> = OnceLock::new();
/// Those of clubs with signs of their own, by file ([`crate::brand`]).
static OWN: RwLock<Vec<(String, Arc<Sheet>)>> = RwLock::new(Vec::new());

/// Reads the figures: once, from the folder the scenes are in.
pub fn reads(scenes: &Path) {
    SHEET.get_or_init(|| crate::forge::SHEETS.map(|file| Arc::new(half(&scenes.join(file)))));
    crate::brand::figures(scenes.join(crate::forge::SHEETS[0]));
}

fn half(file: &Path) -> Sheet {
    let Ok((w, h, px)) = russet_render::read_png(file) else {
        eprintln!("[margins] {} can't be read: no numbers", file.display());
        return Sheet(0, Vec::new());
    };
    let (w, h) = (w as usize, h as usize);
    let half: Vec<[f32; 4]> = (0..h / 2 * (w / 2)).map(|i| {
        let (x, y) = (i % (w / 2) * 2, i / (w / 2) * 2);
        let mut s = [0.0f32; 4];
        for (dx, dy) in [(0, 0), (1, 0), (0, 1), (1, 1)] {
            let p = &px[((y + dy) * w + x + dx) * 4..][..4];
            let a = p[3] as f32 / 255.0;
            (0..3).for_each(|k| s[k] += p[k] as f32 / 255.0 * a);
            s[3] += a;
        }
        if s[3] > 0.0 { [s[0] / s[3], s[1] / s[3], s[2] / s[3], s[3] / 4.0] } else { [0.0; 4] }
    }).collect();
    Sheet(w / 2, half)
}

/// The figures, and the image with a club's sign in it with the cells of that and of its letters.
struct Signs {
    figures: Option<Arc<Sheet>>,
    own: Option<Arc<Sheet>>,
    sign: usize,
    letters: usize,
}
impl Signs {
    fn of(logo: u8) -> Signs {
        let (file, sign, letters) = crate::forge::signs(logo);
        let all = SHEET.get();
        let own = match crate::forge::SHEETS.iter().position(|f| *f == file) {
            Some(k) => all.map(|a| a[k].clone()),
            None => {
                let there = OWN.read().ok().and_then(|o| o.iter().find(|x| x.0 == file).map(|x| x.1.clone()));
                Some(there.unwrap_or_else(|| {
                    let new = Arc::new(half(Path::new(&file)));
                    if let Ok(mut o) = OWN.write() {
                        // (A few are enough: the older ones are of names that nobody has any longer.)
                        let n = o.len().saturating_sub(3);
                        o.drain(..n);
                        o.push((file, new.clone()));
                    }
                    new
                }))
            }
        };
        Signs { figures: all.map(|a| a[0].clone()), own, sign, letters }
    }
}

/// One of its eight by eight cells: `x` to the right, `y` up, both 0 to 1 within it.
fn cell(x: f32, y: f32, sheet: &Option<Arc<Sheet>>, n: usize) -> [f32; 4] {
    let Some(s) = sheet.as_ref().filter(|s| s.0 > 0) else { return [0.0; 4] };
    if !(0.0..1.0).contains(&x) || !(0.0..1.0).contains(&y) {
        return [0.0; 4];
    }
    // (Between its dots too, so that a sign that is painted finer than the sheet has smooth edges.)
    let c = s.0 / 8;
    let (px, py) = ((x * c as f32 - 0.5).max(0.0), ((1.0 - y) * c as f32 - 0.5).max(0.0));
    let (fx, fy) = (px.fract(), py.fract());
    let at = |dx: usize, dy: usize| s.1[(n / 8 * c + (py as usize + dy).min(c - 1)) * s.0 + n % 8 * c + (px as usize + dx).min(c - 1)];
    let mut out = [0.0; 4];
    for (d, by) in [(at(0, 0), (1.0 - fx) * (1.0 - fy)), (at(1, 0), fx * (1.0 - fy)), (at(0, 1), (1.0 - fx) * fy), (at(1, 1), fx * fy)] {
        (0..3).for_each(|k| out[k] += d[k] * d[3] * by);
        out[3] += d[3] * by;
    }
    if out[3] > 0.0 {
        (0..3).for_each(|k| out[k] /= out[3]);
    }
    // (Its outline runs where half of a dot is covered: sharp, however large it is painted.)
    out[3] = sharp(out[3]);
    out
}

/// A soft border made a hard one.
fn sharp(a: f32) -> f32 {
    ((a - 0.5) * 3.2 + 0.5).clamp(0.0, 1.0)
}

fn step(edge: f32, x: f32) -> f32 {
    (x >= edge) as u32 as f32
}

/// How much of a unit the second colour and the third of a pattern cover, all in all.
pub(crate) fn much(pattern: u8) -> [f64; 2] {
    let mut sum = [0.0f64; 2];
    let n = 24;
    for i in 0..n * n * 3 {
        let at = |k: usize, m: usize| (k as f32 + 0.5) / m as f32;
        let (b, c) = livery(pattern, 0.22 + 0.78 * at(i % n, n), -0.10 + 0.20 * at(i / (n * n), 3), -0.20 + 0.40 * at(i / n % n, n));
        let b = b.clamp(0.0, 1.0);
        (sum[0], sum[1]) = (sum[0] + b as f64, sum[1] + (c.clamp(0.0, 1.0) * (1.0 - b)) as f64);
    }
    sum.map(|s| s / (n * n * 3) as f64)
}

/// How much of the second colour and of the third a pattern has at a place (`forge::LIVERIES`): `h` its height as a share
/// of the shoulder's, `u` ahead, `v` out to its right.
fn livery(pattern: u8, h: f32, u: f32, v: f32) -> (f32, f32) {
    let o = v.abs();
    let f = |x: f32| x - x.floor();
    let far = |x: f32, y: f32| (x * x + y * y).sqrt();
    let on = |k: f32| noise(Vec3::new(u, h * 1.45, v) * k);
    match pattern as usize % forge::PATTERNS.len() {
        0 => {
            let k = f((h + 0.62 * v + 0.40 * u + 0.02) / 0.80);
            (step(0.68, k), step(0.615, k) * step(k, 0.68))
        }
        1 => {
            let k = f((h + 0.85 * u - 0.55 * o) * 4.6);
            let on = step(0.12, o) * step(0.30, h);
            (step(0.5, k) * on, step(0.40, k) * step(k, 0.5) * on)
        }
        2 => {
            let k = far(u, 1.55 * (h - 0.985)).min(far(u - 0.01, 1.55 * (h - 0.53))) + step(o, 0.16) * step(0.7, h) + step(o, 0.10);
            (step(k, 0.028).max(step(0.056, k) * step(k, 0.088)).max(step(h, 0.36 + 0.5 * u)), step(0.028, k) * step(k, 0.056))
        }
        3 => {
            let (k, q) = ((o - 0.085).abs(), (u + 0.02).abs());
            (step(k, 0.022) + step(0.16, o) * step(q, 0.020), step(0.022, k) * step(k, 0.034) + step(0.16, o) * step(0.020, q) * step(q, 0.034))
        }
        4 => {
            let k = h - 1.03 + 0.75 * o - 0.55 * u;
            (step(0.0, k) + step(h, 0.24), step(-0.045, k) * step(k, 0.0) + step(0.24, h) * step(h, 0.262))
        }
        5 => {
            let k = (h - 0.86).abs().min((h - 0.27).abs());
            (step(k, 0.052) * (step(0.5, f((v + u) / 0.104)) - step(0.5, f(h / 0.070))).abs(), step(0.052, k) * step(k, 0.068))
        }
        6 => {
            let q = v + 0.9 * u;
            let k = h - 0.42 - 0.34 * (f(q * 5.2) - 0.5).abs() - 0.20 * (f(q * 2.3 + 0.3) - 0.5).abs() + 0.5 * u;
            (step(k, 0.0).max(step(v, -0.165) * step(0.55, h)), step(0.0, k) * step(k, 0.040))
        }
        26 => (0.0, 0.0),
        8 => {
            let (k, on) = (f(h * 5.2 + 0.18), step(0.34, h));
            (step(0.5, k) * on, step(0.40, k) * step(k, 0.5) * on)
        }
        9 => (step(0.012, v), step(-0.012, v) * step(v, 0.012)),
        10 => {
            let k = (h - 0.74 - 0.95 * v).abs();
            (step(k, 0.075), step(k, 0.105) * step(0.075, k))
        }
        11 => {
            let k = h - 0.86 + 0.62 * o;
            (step(k.abs(), 0.042) + step((k + 0.30).abs(), 0.042), step((k + 0.15).abs(), 0.030))
        }
        12 => (step(f(v * 13.0 + 0.5), 0.17) * step(0.30, h) + step(h, 0.21), step((h - 0.225).abs(), 0.015)),
        13 => {
            let (a, b) = (f((v + u) * 15.0) - 0.5, f(h * 23.0) - 0.5);
            let (k, r) = ((a * a + b * b).sqrt(), 0.80 - 0.78 * h);
            (step(k, r), step(k, r + 0.10) * step(r, k))
        }
        14 => {
            let k = h - 0.66 - 0.26 * (f((v + u) * 4.2) - 0.5).abs();
            (step(k.abs(), 0.052), step((k + 0.115).abs(), 0.022) + step((k - 0.115).abs(), 0.022))
        }
        15 => (step(0.93, h) + step(0.215, o) * step(0.42, h) + step(h, 0.13), step(0.905, h) * step(h, 0.93) + step(0.195, o) * step(o, 0.215) * step(0.42, h) + step(0.13, h) * step(h, 0.15)),
        16 => {
            let k = f(h * 3.4 + 1.3 * (f(v * 2.6 + u * 1.2) - 0.5).abs() + 0.5 * noise(Vec3::new(v, h, u) * 9.0));
            (step(0.62, k), step(0.54, k) * step(k, 0.62))
        }
        17 => {
            let k = on(8.5) + 0.35 * on(19.0);
            (step(0.76, k), step(k, 0.50))
        }
        18 => {
            let (x, y) = ((v + u) * 16.0, h * 22.0);
            let k = noise(Vec3::new(x, y, 3.0).floor());
            (step(0.5, k) * step((f(y) - 0.5).abs(), 0.13) + step(k, 0.5) * step((f(x) - 0.5).abs(), 0.13), step(0.80, k) * step(far(f(x) - 0.5, f(y) - 0.5), 0.36))
        }
        19 => {
            let k = far(f((v + u) * 13.0 + 0.5 * (h * 17.0).floor()) - 0.5, 0.9 * f(h * 17.0) - 0.9);
            (step((k - 0.50).abs(), 0.065), step(k, 0.20))
        }
        20 => {
            let six = |x: f32, y: f32| { let (x, y) = ((f(x) - 0.5).abs(), (f(y) * 1.732 - 0.866).abs()); x.max(0.5 * x + 0.866 * y) };
            let (x, y) = ((v + u) * 12.0, h * 10.0);
            let k = six(x, y).min(six(x - 0.5, y - 0.5));
            (step(0.42, k), step(k, 0.15))
        }
        21 => {
            let row = (h * 30.0).floor();
            let k = noise(Vec3::new(row, ((v + u) * 5.0 + 3.0 * noise(Vec3::new(row, 1.0, 2.0))).floor(), 5.0));
            (step(0.66, k), step(k, 0.14))
        }
        22 => {
            let k = on(26.0) + 0.5 * on(11.0);
            (step(1.02, k), step(k, 0.40))
        }
        23 => {
            let k = far(v, h - 0.80);
            (step(0.5, f(v.atan2(h - 0.80) * 2.5465)) * step(0.12, k), step(k, 0.12) * step(0.085, k))
        }
        24 => {
            let k = on(4.2) * 7.0;
            (step(f(k), 0.17), step(f(k + 0.5), 0.09))
        }
        25 => (step(0.5, f((h + 1.9 * o * o) * 8.0)) * step(0.022, o) * step(0.40, h) * step(h, 0.99), step(o, 0.014)),
        _ => {
            let q = v + u;
            let k = h - 0.92 - 0.16 * (f(q * 7.0) - 0.5).abs() - 0.10 * (f(q * 3.1) - 0.5).abs();
            (step(0.0, k).max(step(h, 0.20 + 0.10 * (f(q * 9.0) - 0.5).abs())), step(-0.026, k) * step(k, 0.0))
        }
    }
}

fn float(c: Rgb) -> Vec3 {
    Vec3::new(c[0] as f32, c[1] as f32, c[2] as f32) / 255.0
}

/// What the plain blocks are painted with, by what they are of.
fn bare(paint: &Paint) -> [Rgb; 7] {
    let ink = hex("#1c1b26");
    let bare = coats::bones(paint, mixed(mixed(paint.dark, ink, 0.62), [0; 3], 0.05));
    let from = if paint.bones.is_some() { bare } else { paint.dark };
    [paint.base, bare, mixed(hex("#8d90a8"), from, 0.28), mixed(hex("#2b3350"), paint.dark, 0.35), paint.second, mixed(from, ink, 0.35), mixed(bare, [255; 3], 0.16)]
}

/// A word on a part: where it goes, and its dots.
struct Written {
    at: coats::Place,
    word: Option<Arc<coats::Word>>,
}

struct Coat<'a> {
    p: Paint,
    signs: &'a Signs,
    m: Marks,
    digits: Vec<usize>,
    base: Vec3,
    second: Vec3,
    third: Vec3,
    number: Vec3,
    edge: Vec3,
    glass: Vec3,
    plain: [Vec3; 7],
    /// Where a pattern of its own goes, if this is only one part, and what is written there instead of what comes there.
    frame: Option<coats::Frame>,
    text: Option<Option<Written>>,
    /// Its crest, and whether there are two of this part, and whether it is the head.
    crest: Option<(coats::Crest, bool, bool)>,
    /// Its bare metal is painted.
    covers: bool,
}

impl Coat<'_> {
    /// The colour of a place on a painted block that looks to `n`.
    fn at(&self, p: Vec3, n: Vec3, what: usize, arm: bool) -> Vec3 {
        const R: f32 = std::f32::consts::FRAC_1_SQRT_2;
        let m = &self.m;
        let sg = if p.z > 0.0 { 1.0 } else { -1.0 };
        if what == 3 {
            // (Counted from its middle, as on the field.)
            let k = (p.y - m.half + 0.9 * p.z * sg) / 0.21 + 0.1;
            return self.glass.lerp(Vec3::ONE, 0.34 * step(k - k.floor(), 0.16));
        }
        let (dy, dz) = (p.y - m.shoulder, p.z.abs() - m.shoulder_z);
        // (Arms down: where a point is, and which way it faces.)
        let (q, w) = if arm { (Vec3::new(p.x, m.shoulder + R * (dy - dz), sg * (m.shoulder_z + R * (dy + dz))), Vec3::new(n.x, R * (n.y - n.z * sg), sg * R * (n.y + n.z * sg))) } else { (p, n) };
        let (lb, lc) = match &self.frame {
            // (A pattern of its own goes over all of the part, as large as fits it, the same on both sides.)
            Some(w) => {
                let more = w.more(m.shoulder as f64) as f32;
                let out = w.out() as f32;
                livery(self.p.pattern, 0.22 + (q.y - w.y[0] as f32) * more / m.shoulder, (q.x - w.mid()[0] as f32) * more, if out > 0.0 { q.z.abs() - out } else { q.z } * more)
            }
            None => livery(self.p.pattern, q.y / m.shoulder, q.x, q.z),
        };
        let lb = lb.min(1.0);
        if matches!(what, 1 | 2) && !self.covers {
            return self.plain[what];
        }
        // (A crest: how much of it is here, and whether nothing else is then.)
        let (mut sign, mut alone) = ([0.0; 4], false);
        if let Some((crest, pair, head)) = &self.crest {
            let [x, y, z] = crest.place.at.map(|v| v as f32);
            let front = crest.place.front;
            let first = if front && !pair { n.x >= 0.0 } else { p.z < 0.0 };
            let on = if front { if *pair { n.x >= 0.45 } else { n.x.abs() >= 0.45 } } else if *head { !arm && n.z.abs() >= 0.45 && p.y >= m.neck + 0.06 } else { w.z * sg >= 0.55 };
            alone = if *head { true } else if front && *pair { n.x >= 0.0 } else { crest.sides[!first as usize] };
            if on && crest.sides[!first as usize] {
                let across = if front { -(p.z - if *pair { sg * z } else { z }) * n.x.signum() } else { (q.x - x) * sg };
                sign = cell(0.5 + across / crest.size as f32, 0.5 + (q.y - y) / crest.size as f32, &self.signs.own, self.signs.sign);
            }
        }
        let signed = |c: Vec3| c.lerp(Vec3::new(sign[0], sign[1], sign[2]), sign[3]);
        if what == 4 && self.text.is_none() {
            return signed(self.second.lerp(self.third, lb));
        }
        let mut c = self.base.lerp(self.second, lb).lerp(self.third, lc.min(1.0) * (1.0 - lb));
        let body = c;
        if what == 4 {
            c = self.second.lerp(self.third, lb);
        }
        let figure = |c: Vec3, d: [f32; 4]| match self.p.figures {
            1 => c.lerp(self.number.lerp(body, sharp(d[0])), d[3]),
            2 => c.lerp(self.number, d[3] * sharp(d[0])),
            _ => c.lerp(self.edge.lerp(self.number, sharp(d[0])), d[3]),
        };
        let digits = |c: Vec3, x: f32, y: f32, high: f32| {
            let wide = 0.62 * high;
            self.digits.iter().enumerate().fold(c, |c, (i, d)| {
                let off = (i as f32 - (self.digits.len() as f32 - 1.0) / 2.0) * wide;
                figure(c, cell(0.5 + (x - off) / high, 0.5 + y / high, &self.signs.figures, *d as usize))
            })
        };
        if let Some(text) = &self.text {
            let Some(t) = text else { return c };
            let [x, y, z] = t.at.at.map(|v| v as f32);
            let on = if t.at.front { n.x.abs() >= 0.45 } else { w.z * sg >= 0.55 };
            if !on {
                return c;
            }
            let (a, b, cap) = (if t.at.front { -(p.z - sg * z) * n.x.signum() } else { (q.x - x) * sg }, q.y - y, t.at.cap as f32);
            return match &t.word {
                None => digits(c, a, b, cap / 0.80),
                Some(word) => {
                    let high = cap / word.cap;
                    let long = high * coats::CELL[0] as f32 / coats::CELL[1] as f32;
                    let (s, t) = if t.at.along { (b, -a) } else { (a, b) };
                    figure(c, lettered(word, 0.5 + s / long, 0.5 + t / high))
                }
            };
        }
        if alone {
            return signed(c);
        }
        if !arm && n.x.abs() >= 0.45 && p.y >= m.waist + 0.05 && p.y <= m.neck + 0.02 {
            let (big, down) = coats::ON_CHESTS[m.core];
            c = digits(c, -p.z * n.x.signum(), p.y - (m.shoulder - down as f32), big as f32);
        }
        if arm && self.p.pattern != 2 && w.z.abs() >= 0.6 && q.y >= m.shoulder - 0.24 {
            let (ss, sy, sx) = coats::ON_SLEEVES[m.shoulders];
            let (ss, sy, sx) = (ss as f32, sy as f32, sx as f32);
            c = digits(c, (q.x - sx) * sg, q.y - (m.shoulder + sy), ss);
        }
        if !arm && n.z.abs() >= 0.45 && p.y >= m.neck + 0.06 {
            let (hy, hx, hs) = coats::ON_HEADS[m.head];
            let (hy, hx, hs) = (hy as f32, hx as f32, hs as f32);
            let l = cell(0.5 + (p.x - hx) * sg / hs, 0.5 + (p.y - (m.neck + 0.012 + hy)) / hs, &self.signs.own, self.signs.sign);
            c = c.lerp(Vec3::new(l[0], l[1], l[2]), l[3]);
        }
        if !arm && n.z * sg >= 0.6 && p.y <= m.knee && p.y >= m.ankle {
            let l = cell(0.5 + (p.y - (m.ankle + 0.52 * m.shin)) / 0.17, 0.5 - (p.x - 0.006) * sg / 0.17, &self.signs.own, self.signs.letters);
            c = c.lerp(self.edge.lerp(self.number, l[0]), l[3]);
        }
        signed(c)
    }
}

/// A place on a word: how much of it is letter (red), and letter or edge.
fn lettered(w: &coats::Word, x: f32, y: f32) -> [f32; 4] {
    if !(0.0..1.0).contains(&x) || !(0.0..1.0).contains(&y) {
        return [0.0; 4];
    }
    let [cw, ch] = coats::CELL;
    let (px, py) = ((x * cw as f32 - 0.5).max(0.0), ((1.0 - y) * ch as f32 - 0.5).max(0.0));
    let (fx, fy) = (px.fract(), py.fract());
    let at = |dx: usize, dy: usize| w.dots[(py as usize + dy).min(ch - 1) * cw + (px as usize + dx).min(cw - 1)].map(|v| v as f32 / 255.0);
    let mix = |k: usize| (at(0, 0)[k] * (1.0 - fx) + at(1, 0)[k] * fx) * (1.0 - fy) + (at(0, 1)[k] * (1.0 - fx) + at(1, 1)[k] * fx) * fy;
    let (ink, all) = (mix(0), mix(1));
    [ink, 0.0, 0.0, sharp(all)]
}

impl Shape {
    /// How large its image is (dots).
    pub fn image(&self) -> [u32; 2] {
        self.image
    }

    /// What each of its corners belongs to.
    pub fn of(&self) -> Vec<Of> {
        let mut out = Vec::with_capacity(self.clay.points.len());
        for ([_, n], of) in &self.plain {
            out.extend(std::iter::repeat_n(*of, *n as usize));
        }
        out
    }

    /// Where a part is, both of it if there are two: its lowest and its highest corner as it was made.
    pub fn spot(&self, part: usize) -> (Vec3, Vec3) {
        self.plain.iter().filter(|x| x.1.part == part).flat_map(|([a, n], _)| &self.clay.points[*a as usize..(*a + *n) as usize]).fold((Vec3::MAX, Vec3::MIN), |(lo, hi), p| (lo.min(p.pos.into()), hi.max(p.pos.into())))
    }

    /// Where all of its parts are, bone by bone: which, on which bone, its lowest and its highest corner at rest.
    pub fn boxes(&self) -> Vec<(usize, usize, Vec3, Vec3)> {
        let mut out: Vec<(usize, usize, Vec3, Vec3)> = Vec::new();
        for ([a, n], of) in &self.plain {
            for p in &self.clay.points[*a as usize..(*a + *n) as usize] {
                let q = Vec3::from(p.pos);
                match out.iter_mut().find(|b| (b.0, b.1) == (of.part, of.bone)) {
                    Some(b) => (b.2, b.3) = (b.2.min(q), b.3.max(q)),
                    None => out.push((of.part, of.bone, q, q)),
                }
            }
        }
        out
    }

    /// The whole model in this paint, with this number (and these names) on it, and with what hits have left on each part of it.
    pub fn painted(&self, paint: &Paint, tag: impl Into<Tag>, worn: &[f32; ZONES]) -> Model {
        let tag = tag.into();
        let whole = bare(paint);
        let parts: Vec<Option<[Rgb; 7]>> = (0..coats::PARTS.len()).map(|p| paint.own(p).then(|| {
            let mut b = bare(&paint.over(p));
            if self.bare[p] && let Some(c) = paint.parts[p].base {
                (b[1], b[2]) = (c, c);
            }
            b
        })).collect();
        let mut points = self.clay.points.clone();
        for ([first, n], of) in &self.plain {
            // (Too few corners for scratches: all of it goes grey, then dark.)
            let (w, own) = (worn[of.zone], parts[of.part].unwrap_or(whole)[of.what % 7]);
            let own = mix(mix(own, METAL, 0.45 * ((w - 0.2) * 1.6).clamp(0.0, 1.0)), BURNT, ((w - 0.55) * 1.6).clamp(0.0, 0.8));
            for p in &mut points[*first as usize..(*first + *n) as usize] {
                let c = toned(own, p.rgba[2]);
                (p.rgba[0], p.rgba[1], p.rgba[2]) = (c[0], c[1], c[2]);
            }
        }
        Model { points, idx: self.clay.idx.clone(), image: Some((self.image[0], self.image[1], self.coat(paint, &tag, worn))) }
    }

    /// How one part is painted, or all that has nothing of its own.
    fn layer<'a>(&self, whole: &Paint, part: Option<usize>, tag: &Tag, signs: &'a Signs) -> Coat<'a> {
        let paint = part.map_or(*whole, |p| whole.over(p));
        let own = part.map(|p| whole.parts[p]).unwrap_or_default();
        let digits = if tag.number > 9 { vec![(tag.number / 10 % 10) as usize, (tag.number % 10) as usize] } else { vec![tag.number as usize] };
        let plain = bare(&paint).map(float);
        let crest = part.and_then(|p| self.kit.crest(p, &own).map(|c| (c, self.frames[p].out() > 0.0, p == coats::HEAD)));
        let text = part.filter(|_| own.text != coats::AS_IT_COMES && crest.is_none()).map(|p| {
            let word = Some(tag.word(own.text)).filter(|w| !w.is_empty()).map(coats::word);
            let wide = if own.text == coats::NUMBER { 0.62 * digits.len() as f64 / 0.80 } else { word.as_ref()?.wide as f64 };
            Some(Written { at: self.kit.place(p, wide), word })
        });
        Coat {
            signs, m: self.marks, digits, base: float(paint.base), second: float(paint.second), third: float(paint.third), number: float(paint.number), edge: float(paint.edge), glass: plain[3], plain,
            frame: part.filter(|_| own.pattern.is_some()).map(|p| self.frames[p]), text, crest, covers: part.is_some_and(|p| self.bare[p]) && own.base.is_some(), p: paint,
        }
    }

    fn coat(&self, paint: &Paint, tag: &Tag, worn: &[f32; ZONES]) -> Vec<u8> {
        let signs = Signs::of(paint.logo);
        let whole = self.layer(paint, None, tag, &signs);
        let parts: Vec<Option<Coat>> = (0..coats::PARTS.len()).map(|p| paint.own(p).then(|| self.layer(paint, Some(p), tag, &signs))).collect();
        let [w, h] = self.image.map(|v| v as usize);
        let mut out = vec![0u8; w * h * 4];
        use rayon::prelude::*;
        let done: Vec<Vec<u8>> = self.tiles.par_iter().map(|t| self.tile(t, parts[t.part].as_ref().unwrap_or(&whole), worn[t.zone])).collect();
        for (i, px) in done.into_iter().enumerate() {
            let t = &self.tiles[i];
            let n = t.size[0] as usize * 4;
            for (y, row) in px.chunks_exact(n).enumerate() {
                let at = ((t.at[1] as usize + y) * w + t.at[0] as usize) * 4;
                out[at..at + n].copy_from_slice(row);
            }
        }
        out
    }

    fn tile(&self, t: &Tile, coat: &Coat, worn: f32) -> Vec<u8> {
        const OFF: [(f32, f32); 4] = [(0.25, 0.25), (0.75, 0.25), (0.25, 0.75), (0.75, 0.75)];
        let up = {
            let sg = if (t.origin + t.u * t.size[0] as f32 * 0.5 * t.dot).z > 0.0 { 1.0 } else { -1.0 };
            tone(if t.arm { std::f32::consts::FRAC_1_SQRT_2 * (t.n.y - t.n.z * sg) } else { t.n.y })
        };
        let mut out = Vec::with_capacity((t.size[0] * t.size[1] * 4) as usize);
        for y in 0..t.size[1] {
            for x in 0..t.size[0] {
                let c = OFF.iter().map(|(a, b)| coat.at(t.origin + (t.u * (x as f32 + a) + t.v * (y as f32 + b)) * t.dot, t.n, t.what, t.arm)).sum::<Vec3>() * (255.0 / 4.0);
                let at = Vec2::new(x as f32 + 0.5, y as f32 + 0.5) * t.dot;
                let rim = t.rim.iter().map(|l| l.dot(at.extend(1.0))).fold(f32::MAX, f32::min);
                // (Every plate has a bright bevel, and a large one a seam a little way in.)
                let line = |at: f32, half: f32| ((half - (rim - at).abs()) / t.dot + 0.5).clamp(0.0, 1.0);
                let mut c = if matches!(t.what, 1 | 2) && !coat.covers { c } else { c.lerp(Vec3::splat(255.0), 0.20 * line(0.0004, 0.0018)) };
                if t.deep > 0.030 && t.what != 3 && (t.what == 0 || t.what == 4 || coat.covers) {
                    c *= 1.0 - 0.22 * line(0.0100, 0.0007);
                    c = c.lerp(Vec3::splat(255.0), 0.10 * line(0.0114, 0.0006));
                }
                let c = if worn < 0.02 { c } else { worn_by(c / 255.0, t.origin + t.u * at.x + t.v * at.y, t.n, worn, rim) * 255.0 };
                let c = toned([c.x as u8, c.y as u8, c.z as u8], up);
                out.extend([c[0], c[1], c[2], 255]);
            }
        }
        out
    }
}

// ---- What hits leave ----
const METAL: Rgb = [0x8b, 0x8f, 0xa0];
const BURNT: Rgb = [0x2a, 0x23, 0x35];

/// The colour of a place on something so worn (0 to 1), as on the field: cuts with a bright lip, paint that flakes off down
/// to the metal, and soot (`forge::material`, line by line, with the engine's noise). `rim`: how far it is to the edge of
/// its face (m), where paint goes first.
fn worn_by(c: Vec3, p: Vec3, n: Vec3, w: f32, rim: f32) -> Vec3 {
    let soft = |a: f32, b: f32, x: f32| { let t = ((x - a) / (b - a)).clamp(0.0, 1.0); t * t * (3.0 - 2.0 * t) };
    let mut cut = gouged(p + 3.0, n, 0.105) * soft(0.02, 0.30, w);
    if w > 0.35 {
        cut += gouged(p + 9.0, n, 0.062) * soft(0.35, 0.70, w);
    }
    let along = 1.1 * w - 0.12 - rim / 0.012 - 0.55 * noise((p + 2.2) / 0.021);
    let come = (w * 0.60 - flaked(p + 1.7, 0.046)).max(along * 0.5);
    let c = c.lerp(c * 0.30 + Vec3::new(0.05, 0.04, 0.08), 0.85 * cut.x.clamp(0.0, 1.0)).lerp(c.lerp(Vec3::ONE, 0.55), 0.7 * cut.y.clamp(0.0, 1.0));
    let under = if c.dot(Vec3::new(0.299, 0.587, 0.114)) >= 0.45 { hex("#3a3550") } else { hex("#f4f5fa") };
    let mut out = c;
    if come >= 0.0 {
        out = c.lerp(float(under), 0.55);
    }
    if come >= 0.055 {
        out = float(METAL) * (0.84 + 0.24 * noise(p * Vec3::new(9.0, 140.0, 9.0)));
    }
    let soot = if w >= 0.4 { soft(0.10, 0.55, w * 1.15 - 0.35 - 0.75 * noise((p + 5.3) / 0.17)) } else { 0.0 };
    out * Vec3::ONE.lerp(Vec3::new(0.34, 0.30, 0.40), soot)
}
fn hash3(p: Vec3) -> f32 {
    let q = (p * Vec3::new(0.1031, 0.1030, 0.0973)).fract_gl();
    let q = q + q.dot(Vec3::new(q.y, q.z, q.x) + 33.33);
    ((q.x + q.y) * q.z).rem_euclid(1.0)
}
fn hash33(p: Vec3) -> Vec3 {
    let q = (p * Vec3::new(0.1031, 0.1030, 0.0973)).fract_gl();
    let q = q + q.dot(Vec3::new(q.y, q.x, q.z) + 33.33);
    ((Vec3::new(q.x, q.x, q.y) + Vec3::new(q.y, q.x, q.x)) * Vec3::new(q.z, q.y, q.x)).fract_gl()
}
fn noise(p: Vec3) -> f32 {
    let (i, f) = (p.floor(), p.fract_gl());
    let u = f * f * (Vec3::splat(3.0) - 2.0 * f);
    let at = |x: f32, y: f32, z: f32| hash3(i + Vec3::new(x, y, z));
    let mix = |a: f32, b: f32, t: f32| a + (b - a) * t;
    let side = |z: f32| mix(mix(at(0.0, 0.0, z), at(1.0, 0.0, z), u.x), mix(at(0.0, 1.0, z), at(1.0, 1.0, z), u.x), u.y);
    mix(side(0.0), side(1.0), u.z)
}
fn flaked(p: Vec3, size: f32) -> f32 {
    let q = p / size;
    let i = (q - 0.5).floor();
    let (mut near, mut at) = (9.0, q);
    for k in 0..8 {
        let c = i + Vec3::new((k & 1) as f32, (k >> 1 & 1) as f32, (k >> 2) as f32);
        let m = c + hash33(c);
        let d = m.distance(q);
        if d < near {
            (near, at) = (d, m);
        }
    }
    let r = q.lerp(at, 0.86);
    (2.4 * (0.66 * noise(r * 0.42 + 11.0) + 0.34 * noise(r * 1.1 + 3.0)) - 0.7).clamp(0.05, 0.95)
}
fn gouged(p: Vec3, n: Vec3, size: f32) -> Vec2 {
    let a = n.abs();
    let q = if a.y >= a.x.max(a.z) { Vec2::new(p.x, p.z) } else if a.x > a.z { Vec2::new(p.z, p.y) } else { Vec2::new(p.x, p.y) } / size;
    let soft = |a: f32, b: f32, x: f32| { let t = ((x - a) / (b - a)).clamp(0.0, 1.0); t * t * (3.0 - 2.0 * t) };
    let i = q.floor();
    let mut cut = Vec2::ZERO;
    for k in 0..9 {
        let c = i + Vec2::new((k % 3 - 1) as f32, (k / 3 - 1) as f32);
        let (h, more) = (hash33(c.extend(5.0)), hash33(c.extend(9.0)));
        if more.z < 0.5 {
            continue;
        }
        let way = Vec2::from_angle(0.9 + (h.z - 0.5) * 1.1);
        let d = q - c - Vec2::new(h.x, h.y);
        let t = d.dot(way) / (0.30 + 0.55 * more.x);
        if t.abs() >= 1.0 {
            continue;
        }
        let off = d.y * way.x - d.x * way.y;
        let wide = (0.016 + 0.030 * more.y) * (1.0 - t * t);
        cut = cut.max(Vec2::new(1.0 - soft(0.55 * wide, wide, off.abs()), 1.0 - soft(0.4 * wide, 0.8 * wide, (off - 1.35 * wide).abs())));
    }
    Vec2::new(cut.x, cut.y * (1.0 - cut.x))
}

/// One of its parts by itself, the middle of it at the origin, in plain colours; `right`: only one of what there are two of.
pub fn loose(to: &mut Clay, k: &Kit, paint: &Paint, slot: usize, right: bool, at: Vec3, turn: Quat) {
    let own = bare(paint);
    let all: Vec<&forge::Block> = k.blocks.iter().filter(|b| b.slot == slot && !(right && b.pts.iter().map(|p| p[2]).sum::<f64>() < 0.0)).collect();
    let (lo, hi) = all.iter().flat_map(|b| &b.pts).map(|p| Vec3::new(p[0] as f32, p[1] as f32, p[2] as f32)).fold((Vec3::MAX, Vec3::MIN), |(a, b), p| (a.min(p), b.max(p)));
    let mid = (lo + hi) * 0.5;
    for b in all {
        let mut r = Raw { at: Vec::new(), uv: Vec::new(), tri: Vec::new() };
        for (n, pts) in faces(&b.pts) {
            let from = r.at.len() as u32;
            r.at.extend(pts.iter().map(|p| at + turn * (*p - mid)));
            let c = toned(own[b.what % 7], tone(n.y));
            r.tri.extend((1..pts.len() as u32 - 1).map(|k| ([from, from + k, from + k + 1], [c; 3])));
        }
        to.add(&r, EDGE);
    }
}

/// A rod from `a` to `b`, so thick.
pub fn rod(a: Vec3, b: Vec3, r: f32, n: usize, c: Rgb) -> Raw {
    let w = (b - a).normalize_or(Vec3::Y);
    let u = w.any_orthonormal_vector();
    let v = w.cross(u);
    let ring = |p: Vec3| (0..n).map(|i| { let (s, q) = (i as f32 / n as f32 * std::f32::consts::TAU).sin_cos(); p + (u * q + v * s) * r }).collect::<Vec<_>>();
    let mut out = skin(&[ring(a), ring(b)], true, [End::Flat; 2], false, &|_, _| c);
    crate::clay::outward(&mut out);
    out
}

/// A club's sign as an image, `n` dots each way.
pub fn sign(club: usize, n: usize) -> (u32, u32, Vec<u8>) {
    let mut c = crate::canvas::Canvas::new(n, n);
    // (A crest fills more of its square than an animal does.)
    let by = if !crate::brand::shield(club) { 1.0 } else { 0.88 };
    logos::draw(&mut c, club, Vec2::splat((1.0 - by) * 0.5 * n as f32), by * n as f32);
    (n as u32, n as u32, c.rgba())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::forge::{self, Spec};

    /// Nothing of any head can be seen through: every block of it is closed all round. And every one that is painted has an
    /// No two faces of a unit lie in each other: they would flicker. (Only those one can see, that look the same way.)
    #[test]
    fn no_faces_fight() {
        let mut all = Vec::new();
        for make in 0..Spec::choices(1).len() as u8 {
            for head in 0..Spec::choices(0).len() as u8 {
                if head > 0 && make > 0 {
                    continue;
                }
                let k = forge::build(Spec::whole(make, head));
                let blocks: Vec<(usize, usize, Vec<(Vec3, Vec<Vec3>)>)> = k.blocks.iter().map(|b| (bone_of(&b.bone), b.what, faces(&b.pts))).collect();
                // (Whether a point lies inside a face, and well inside a block.)
                let within = |f: &(Vec3, Vec<Vec3>), p: Vec3, by: f32| (0..f.1.len()).all(|i| { let (a, b) = (f.1[i], f.1[(i + 1) % f.1.len()]); (b - a).cross(p - a).dot(f.0) > by * (b - a).length() });
                for (i, a) in blocks.iter().enumerate() {
                    for (j, b) in blocks.iter().enumerate().filter(|(j, b)| *j != i && b.0 == a.0) {
                        for f in &a.2 {
                            for g in b.2.iter().filter(|g| g.0.dot(f.0) > 0.9998 && (g.0.dot(g.1[0]) - g.0.dot(f.1[0])).abs() < 3e-4) {
                                // (Somewhere on the one, a little in from its edge, the other is too, and nothing covers it.)
                                let m = f.1.iter().sum::<Vec3>() / f.1.len() as f32;
                                let hit = f.1.iter().flat_map(|c| [0.0, 0.3, 0.6, 0.9].map(|u| m.lerp(*c, u))).filter(|p| within(f, *p, 0.004) && within(g, *p, 0.004)).any(|p| {
                                    let out = p + f.0 * 0.002;
                                    !blocks.iter().enumerate().any(|(n, c)| n != i && n != j && c.2.iter().all(|h| h.0.dot(out - h.1[0]) < 0.0))
                                });
                                if hit && i < j {
                                    all.push(format!("make {make}, head {head}: {} {} on {}", a.1, b.1, BONES[a.0]));
                                }
                            }
                        }
                    }
                }
            }
        }
        all.sort();
        all.dedup();
        assert!(all.is_empty(), "{} in each other:\n{}", all.len(), all.join("\n"));
    }

    /// edge that is taken off, or the engine paints it as if it were elsewhere.
    #[test]
    fn heads_are_whole() {
        let mut most = 0;
        for head in 0..Spec::choices(0).len() as u8 {
            let mut s = Spec([0; 7].map(|_| 0));
            s.0[0] = head;
            let k = forge::build(s);
            for b in &k.blocks {
                let f = faces(&b.pts);
                let mut sum = Vec3::ZERO;
                let mut all = 0.0;
                for (n, on) in &f {
                    let area = (1..on.len() - 1).map(|i| (on[i] - on[0]).cross(on[i + 1] - on[0])).sum::<Vec3>();
                    assert!(area.dot(*n) > 0.0, "{head} {}: a face that is turned round", b.bone);
                    (sum, all) = (sum + area, all + area.length());
                }
                assert!(f.len() >= 4 && sum.length() < 2e-3 * all, "{head} {}: {} faces, open by {} of {all}", b.bone, f.len(), sum.length());
                assert!(b.round > 0.0 || b.bone != "head", "{head}: a block of the head without a bevel");
                most = most.max(f.len());
            }
        }
        assert!(most >= 6);
    }

    /// Whoever celebrates in the garage stands on its floor all the while, or is in the air for a moment.
    #[test]
    fn celebrations_stay_above_the_floor() {
        let k = forge::build(crate::forge::SQUADS[0][0].1);
        let u = shape(&k, [0.02; 2]).unit;
        for kind in 1..=crate::party::COUNT {
            let mut lowest = 9.0f32;
            for i in 0..80 {
                let at = u.celebrates(kind, i as f32 * 0.05, Vec3::ZERO, Quat::IDENTITY);
                let low = [11, 14].map(|i| at[i].0.y).into_iter().fold(9.0f32, f32::min) - u.at[11].y;
                assert!(low > -0.06 && low < 0.45, "{kind} at {}: its ankles are {low} from where they stand", i as f32 * 0.05);
                assert!(at.iter().all(|x| x.0.is_finite() && x.1.is_finite()));
                lowest = lowest.min(low);
            }
            assert!(lowest < 0.05, "{kind} never comes down");
        }
    }
}
