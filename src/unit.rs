//! An agon unit to be looked at: the blocks of a [`Kit`] as a model in small pictures, painted here instead of on the
//! graphics card, so that another colour is only another image. What the paint looks like is `forge::material`'s, line
//! by line.

use crate::clay::{Clay, End, Look as How, PLAIN, Raw, Rgb, mix, skin};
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
                if out.iter().any(|f| f.0.dot(n) > 0.9999) || q.iter().any(|p| n.dot(*p) > d + 2e-5) {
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
    /// Which corners are whose, what that is of, and on which part of the body.
    plain: Vec<([u32; 2], usize, usize)>,
    marks: Marks,
}

/// Where the numbers and signs go.
#[derive(Clone, Copy, Default)]
struct Marks {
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
    let marks = Marks { shoulder: j.shoulder as f32, shoulder_z: j.shoulder_z as f32, waist: j.waist as f32, neck: j.neck as f32, knee: j.knee as f32, ankle: j.ankle as f32, shin: j.shin as f32, core: spec.0[1] as usize % 4, shoulders: spec.0[2] as usize % 4, head: spec.0[0] as usize % 8 };
    let mut unit = Unit { tall: k.tall as f32, leg: (j.hip - j.ankle) as f32, chest: Vec3::new(0.0, j.shoulder as f32 - 0.06, 0.0), ..Default::default() };
    for (i, n) in BONES.iter().enumerate() {
        unit.at[i] = k.bones.iter().find(|b| b.0 == *n).map_or(Vec3::ZERO, |b| Vec3::new(b.1[0] as f32, b.1[1] as f32, b.1[2] as f32));
    }
    let mut clay = Clay::default();
    let (mut tiles, mut plain): (Vec<Tile>, Vec<_>) = (Vec::new(), Vec::new());
    // First what there is to paint, so that all of it finds its place; then the corners.
    let blocks: Vec<(usize, usize, bool, Vec<(Vec3, Vec<Vec3>)>)> = k.blocks.iter().map(|b| (bone_of(&b.bone), b.what, matches!(&b.bone[..3], "arm" | "for" | "han"), faces(&b.pts))).collect();
    let painted = |what: usize| matches!(what, 0 | 3 | 4);
    let mut order = Vec::new();
    for (b, (bone, what, arm, faces)) in blocks.iter().enumerate().filter(|b| painted(b.1.1)) {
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
            tiles.push(Tile { rim, deep, dot, at: [0; 2], size: size.to_array(), origin, u, v, n: *n, what: *what, arm: *arm, zone: ZONE[*bone] });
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
        for (b, (_, what, _, faces)) in blocks.iter().enumerate().filter(|b| b.1.0 == i) {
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
            plain.push(([was, clay.points.len() as u32 - was], *what, ZONE[i]));
        }
        *part = [first, clay.len() - first];
    }
    Shape { unit, clay, tiles, image, plain, marks }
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

/// How much of the second colour and of the third a pattern has at a place (`forge::LIVERIES`): `h` its height as a share
/// of the shoulder's, `u` ahead, `v` out to its right.
fn livery(pattern: u8, h: f32, u: f32, v: f32) -> (f32, f32) {
    let o = v.abs();
    let f = |x: f32| x - x.floor();
    match pattern % 16 {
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
            let far = |x: f32, y: f32| (x * x + y * y).sqrt();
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
    let bare = mixed(mixed(paint.dark, ink, 0.62), [0; 3], 0.05);
    [paint.base, bare, mixed(hex("#8d90a8"), paint.dark, 0.28), mixed(hex("#2b3350"), paint.dark, 0.35), paint.second, mixed(paint.dark, ink, 0.35), mixed(bare, [255; 3], 0.16)]
}

struct Coat<'a> {
    p: &'a Paint,
    signs: Signs,
    m: Marks,
    digits: Vec<usize>,
    base: Vec3,
    second: Vec3,
    third: Vec3,
    number: Vec3,
    edge: Vec3,
    glass: Vec3,
}

impl Coat<'_> {
    /// The colour of a place on a painted block that looks to `n`.
    fn at(&self, p: Vec3, n: Vec3, what: usize, arm: bool) -> Vec3 {
        const R: f32 = std::f32::consts::FRAC_1_SQRT_2;
        let m = &self.m;
        let sg = if p.z > 0.0 { 1.0 } else { -1.0 };
        if what == 3 {
            let k = (p.y + 0.9 * p.z * sg) / 0.21 + 0.1;
            return self.glass.lerp(Vec3::ONE, 0.34 * step(k - k.floor(), 0.16));
        }
        let (dy, dz) = (p.y - m.shoulder, p.z.abs() - m.shoulder_z);
        // (Arms down: where a point is, and which way it faces.)
        let (q, w) = if arm { (Vec3::new(p.x, m.shoulder + R * (dy - dz), sg * (m.shoulder_z + R * (dy + dz))), Vec3::new(n.x, R * (n.y - n.z * sg), sg * R * (n.y + n.z * sg))) } else { (p, n) };
        let (lb, lc) = livery(self.p.pattern, q.y / m.shoulder, q.x, q.z);
        let lb = lb.min(1.0);
        if what == 4 {
            return self.second.lerp(self.third, lb);
        }
        let mut c = self.base.lerp(self.second, lb).lerp(self.third, lc.min(1.0) * (1.0 - lb));
        let body = c;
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
        if !arm && n.x.abs() >= 0.45 && p.y >= m.waist + 0.05 && p.y <= m.neck + 0.02 {
            let (big, down) = ([0.205, 0.250, 0.150, 0.150][m.core], [0.064, 0.060, 0.066, 0.060][m.core]);
            c = digits(c, -p.z * n.x.signum(), p.y - (m.shoulder - down), big);
        }
        if arm && self.p.pattern != 2 && w.z.abs() >= 0.6 && q.y >= m.shoulder - 0.24 {
            let (ss, sy, sx) = [(0.128, -0.070, 0.0), (0.170, -0.105, 0.0), (0.084, -0.010, -0.030), (0.068, 0.006, 0.0)][m.shoulders];
            c = digits(c, (q.x - sx) * sg, q.y - (m.shoulder + sy), ss);
        }
        if !arm && n.z.abs() >= 0.45 && p.y >= m.neck + 0.06 {
            let (hy, hx, hs) = [(0.170, -0.040, 0.085), (0.178, -0.036, 0.105), (0.150, -0.02, 0.001), (0.150, -0.030, 0.085), (0.156, -0.055, 0.060), (0.150, -0.030, 0.075), (0.140, -0.030, 0.078), (0.150, -0.030, 0.070)][m.head];
            let l = cell(0.5 + (p.x - hx) * sg / hs, 0.5 + (p.y - (m.neck + 0.012 + hy)) / hs, &self.signs.own, self.signs.sign);
            c = c.lerp(Vec3::new(l[0], l[1], l[2]), l[3]);
        }
        if !arm && n.z * sg >= 0.6 && p.y <= m.knee && p.y >= m.ankle {
            let l = cell(0.5 + (p.y - (m.ankle + 0.52 * m.shin)) / 0.17, 0.5 - (p.x - 0.006) * sg / 0.17, &self.signs.own, self.signs.letters);
            c = c.lerp(self.edge.lerp(self.number, l[0]), l[3]);
        }
        c
    }
}

impl Shape {
    /// How large its image is (dots).
    pub fn image(&self) -> [u32; 2] {
        self.image
    }

    /// The whole model in this paint, with this number on it, and with what hits have left on each part of it.
    pub fn painted(&self, paint: &Paint, number: u32, worn: &[f32; ZONES]) -> Model {
        let own = bare(paint);
        let mut points = self.clay.points.clone();
        for ([first, n], what, zone) in &self.plain {
            // (Too few corners for scratches: all of it goes grey, then dark.)
            let (w, own) = (worn[*zone], own[*what % 7]);
            let own = mix(mix(own, METAL, 0.45 * ((w - 0.2) * 1.6).clamp(0.0, 1.0)), BURNT, ((w - 0.55) * 1.6).clamp(0.0, 0.8));
            for p in &mut points[*first as usize..(*first + *n) as usize] {
                let c = toned(own, p.rgba[2]);
                (p.rgba[0], p.rgba[1], p.rgba[2]) = (c[0], c[1], c[2]);
            }
        }
        Model { points, idx: self.clay.idx.clone(), image: Some((self.image[0], self.image[1], self.coat(paint, number, worn))) }
    }

    fn coat(&self, paint: &Paint, number: u32, worn: &[f32; ZONES]) -> Vec<u8> {
        let digits = if number > 9 { vec![(number / 10 % 10) as usize, (number % 10) as usize] } else { vec![number as usize] };
        let coat = Coat { p: paint, signs: Signs::of(paint.logo), m: self.marks, digits, base: float(paint.base), second: float(paint.second), third: float(paint.third), number: float(paint.number), edge: float(paint.edge), glass: float(bare(paint)[3]) };
        let [w, h] = self.image.map(|v| v as usize);
        let mut out = vec![0u8; w * h * 4];
        use rayon::prelude::*;
        let done: Vec<Vec<u8>> = self.tiles.par_iter().map(|t| self.tile(t, &coat, worn[t.zone])).collect();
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
                let mut c = c.lerp(Vec3::splat(255.0), 0.20 * line(0.0004, 0.0018));
                if t.deep > 0.030 && t.what != 3 {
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
    let by = if club < crate::stage::FILED as usize || crate::brand::pictured(club) { 1.0 } else { 0.88 };
    logos::draw(&mut c, club, Vec2::splat((1.0 - by) * 0.5 * n as f32), by * n as f32);
    (n as u32, n as u32, c.rgba())
}
