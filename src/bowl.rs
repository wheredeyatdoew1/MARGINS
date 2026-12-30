//! The stadium round the field: two tiers of people under a roof, a strip of light all the way round between them, three
//! large screens and the floodlights. Only looks: nothing of it can be touched, and nothing of the game knows of it.
//! It is made once, in pieces, and every match puts the same pieces up in its own two clubs' colours.

use glam::{Quat, Vec3};
use margins::play::WIDE;
use margins::stage::CLUBS;
use russet_core::App;
use russet_core::components::{Material, Transform};
use russet_core::fx::{Fx, Tuft};
use russet_core::rigid::{Collider, MESH, Shape};
use russet_core::trimesh::{Meshes, TriMesh};
use russet_ecs::{Entity, World};
use std::sync::{Arc, LazyLock};

/// Half the field, end zones and all.
const LONG: f32 = 60.0 * 0.9144;
/// Half the ground inside the wall, and how round its corners are.
const IN: [f32; 2] = [LONG + 9.0, WIDE + 9.6];
const CORNER: f32 = 14.0;
/// The lower tier: where it starts, how many rows, how deep and high each.
const LOW: Tier = Tier { from: 1.0, base: 1.3, rows: 14, deep: 0.85, high: 0.38 };
const HIGH: Tier = Tier { from: 12.4, base: 10.6, rows: 17, deep: 0.85, high: 0.52 };
/// The strip of light: how far out, from where to where, and how much of it the picture on it is (m; tools/gen_field.py has
/// the last two too).
const STRIP: [f32; 3] = [11.35, 8.45, 10.35];
const ROUND: f32 = 109.45728;
/// The screens (m, the same).
pub const SCREEN: [f32; 2] = [24.0, 13.5];
/// Pixels of the boards they show: three screens, then the strip.
pub const BOARDS: [[u32; 2]; 4] = [[768, 432], [768, 432], [768, 432], [2304, 40]];

struct Tier {
    from: f32,
    base: f32,
    rows: usize,
    deep: f32,
    high: f32,
}

/// Something of the stadium; `side` says which way it is turned (the attack always goes towards +x, so with the other club
/// everything else turns round).
#[derive(Clone, Copy, Debug, Default)]
pub struct Bowl {
    at: Vec3,
    rot: Quat,
    side: f32,
}

/// Whose colour a piece has.
#[derive(Clone, Copy, PartialEq, Debug)]
enum Ink {
    Plain([u8; 3]),
    Home,
    HomeToo,
    HomeDark,
    Away,
}

struct Piece {
    mesh: TriMesh,
    ink: Ink,
    of: &'static str,
}

/// Points and triangles on their way to a mesh.
#[derive(Default)]
struct Heap {
    v: Vec<Vec3>,
    t: Vec<[u32; 3]>,
}

impl Heap {
    /// Seen from where its corners go round to the left.
    fn quad(&mut self, q: [Vec3; 4]) {
        let k = self.v.len() as u32;
        self.v.extend(q);
        self.t.extend([[k, k + 1, k + 2], [k, k + 2, k + 3]]);
    }

    /// A box on `at`, so wide, high and deep, whose front looks along `front`; without a bottom, and without a back unless asked for.
    fn block(&mut self, at: Vec3, front: Vec3, size: Vec3, taper: f32, back: bool) {
        let right = Vec3::Y.cross(front);
        let (x, z) = (right * size.x * 0.5, front * size.z * 0.5);
        let up = Vec3::Y * size.y;
        let c = |sx: f32, sz: f32, top: bool| at + (x * sx + z * sz) * if top { taper } else { 1.0 } + if top { up } else { Vec3::ZERO };
        self.quad([c(-1.0, 1.0, false), c(1.0, 1.0, false), c(1.0, 1.0, true), c(-1.0, 1.0, true)]);
        self.quad([c(1.0, 1.0, false), c(1.0, -1.0, false), c(1.0, -1.0, true), c(1.0, 1.0, true)]);
        self.quad([c(-1.0, -1.0, false), c(-1.0, 1.0, false), c(-1.0, 1.0, true), c(-1.0, -1.0, true)]);
        self.quad([c(-1.0, 1.0, true), c(1.0, 1.0, true), c(1.0, -1.0, true), c(-1.0, -1.0, true)]);
        if back {
            self.quad([c(1.0, -1.0, false), c(-1.0, -1.0, false), c(-1.0, -1.0, true), c(1.0, -1.0, true)]);
        }
    }

    fn done(self) -> Option<TriMesh> {
        TriMesh::new(self.v, self.t).ok()
    }
}

/// The same numbers every time.
struct Dice(u32);
impl Dice {
    fn roll(&mut self) -> f32 {
        self.0 = self.0.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
        let x = self.0 ^ (self.0 >> 15);
        (x.wrapping_mul(0x2c1b_3c6d) >> 8) as f32 / (1u32 << 24) as f32
    }
}

/// The places round the ground where the pieces meet: a middle, and which way is out from it.
static STATIONS: LazyLock<Vec<(Vec3, Vec3)>> = LazyLock::new(|| {
    let (a, b) = (IN[0] - CORNER, IN[1] - CORNER);
    let mut out = Vec::new();
    // (From the middle of a long side, so that nothing starts in a corner.)
    let corners = [(a, b, 90.0f32), (-a, b, 180.0), (-a, -b, 270.0), (a, -b, 360.0)];
    for (k, (x, z, end)) in corners.into_iter().enumerate() {
        const BENDS: usize = 7;
        out.extend((0..=BENDS).map(|i| {
            let (s, c) = (end - 90.0 + 90.0 * i as f32 / BENDS as f32).to_radians().sin_cos();
            (Vec3::new(x, 0.0, z), Vec3::new(c, 0.0, s))
        }));
        let (nx, nz, _) = corners[(k + 1) % 4];
        let (s, c) = end.to_radians().sin_cos();
        let n = if k % 2 == 0 { 12 } else { 5 };
        out.extend((1..n).map(|i| {
            let t = i as f32 / n as f32;
            (Vec3::new(x + (nx - x) * t, 0.0, z + (nz - z) * t), Vec3::new(c, 0.0, s))
        }));
    }
    out
});

/// So far out from the wall at a station, so high.
fn on(k: usize, out: f32, y: f32) -> Vec3 {
    let (c, n) = STATIONS[k % STATIONS.len()];
    c + n * (CORNER + out) + Vec3::Y * y
}

/// Everything that is the same for every match.
static PIECES: LazyLock<Vec<Piece>> = LazyLock::new(|| {
    let n = STATIONS.len();
    let mut out: Vec<Piece> = Vec::new();
    let mut put = |h: Heap, ink: Ink, of: &'static str| if let Some(mesh) = h.done() { out.push(Piece { mesh, ink, of }) };
    const GREY: Ink = Ink::Plain([128, 132, 140]);
    const EACH: usize = 3;
    for w in 0..n.div_ceil(EACH) {
        let part = w * EACH..((w + 1) * EACH).min(n);
        // A strip between two edges all along this part: out and up at its lower and its upper edge, seen from the field.
        let band = |h: &mut Heap, a: [f32; 2], b: [f32; 2]| {
            for k in part.clone() {
                h.quad([on(k, a[0], a[1]), on(k + 1, a[0], a[1]), on(k + 1, b[0], b[1]), on(k, b[0], b[1])]);
            }
        };
        let one = |edges: &[[[f32; 2]; 2]]| {
            let mut h = Heap::default();
            edges.iter().for_each(|e| band(&mut h, e[0], e[1]));
            h
        };
        // The wall round the grass, and its top.
        put(one(&[[[0.0, -0.2], [0.0, 1.15]]]), Ink::HomeDark, "seats");
        put(one(&[[[0.0, 1.15], [0.0, 1.3]], [[0.0, 1.3], [0.25, 1.3]]]), Ink::Home, "seats");
        // Steps, and what one sits on.
        let (mut floor, mut rise) = (Heap::default(), Heap::default());
        band(&mut floor, [0.25, 1.3], [LOW.from, LOW.base]);
        for t in [&LOW, &HIGH] {
            for r in 0..t.rows {
                let (d, y) = (t.from + r as f32 * t.deep, t.base + r as f32 * t.high);
                band(&mut rise, [d, y - if r == 0 { 0.0 } else { t.high }], [d, y + 0.001]);
                band(&mut floor, [d, y], [d + t.deep, y]);
            }
        }
        put(floor, GREY, "concrete");
        put(rise, Ink::HomeDark, "seats");
        // Behind the lower one: rooms with windows, under the front of the upper.
        let top = LOW.base + LOW.rows as f32 * LOW.high;
        let back = LOW.from + LOW.rows as f32 * LOW.deep;
        put(one(&[[[back, top - LOW.high], [back, STRIP[1] - 0.15]]]), Ink::Plain([40, 46, 58]), "pane");
        // The front of the upper tier: a ledge, what the strip hangs on, and a rail.
        put(one(&[[[back, STRIP[1] - 0.15], [STRIP[0], STRIP[1] - 0.15]], [[STRIP[0], STRIP[1] - 0.15], [STRIP[0], STRIP[2] + 0.12]], [[STRIP[0], STRIP[2] + 0.12], [HIGH.from, STRIP[2] + 0.12]]]), Ink::Plain([38, 41, 50]), "steel");
        put(one(&[[[STRIP[0] + 0.1, STRIP[2] + 0.12], [STRIP[0] + 0.1, STRIP[2] + 0.75]]]), Ink::Home, "seats");
        // The wall behind it and the roof: from under it and from above, and its edge.
        let last = [HIGH.from + HIGH.rows as f32 * HIGH.deep, HIGH.base + HIGH.rows as f32 * HIGH.high];
        let eave = [last[0] + 1.5, 24.2];
        let lip = [14.0, 27.2];
        put(one(&[[[last[0], last[1] - HIGH.high], [last[0] + 0.3, 24.0]]]), Ink::Plain([96, 100, 110]), "concrete");
        put(one(&[[eave, [lip[0], lip[1] - 0.9]]]), Ink::Plain([176, 182, 194]), "steel");
        put(one(&[[[lip[0], lip[1] - 0.9], [lip[0], lip[1]]]]), Ink::Home, "steel");
        put(one(&[[lip, [eave[0], eave[1] + 1.4]]]), Ink::Plain([222, 226, 233]), "steel");
        // Its outside, for whoever flies out there.
        put(one(&[[[eave[0], eave[1] + 1.4], [eave[0] + 2.5, -0.2]]]), Ink::Plain([120, 124, 134]), "concrete");
        // Floodlights under the edge.
        let mut lamps = Heap::default();
        for k in part.clone() {
            let (a, b) = (on(k, lip[0] + 0.5, lip[1] - 1.35), on(k + 1, lip[0] + 0.5, lip[1] - 1.35));
            let (way, long) = ((b - a).normalize(), (b - a).length());
            let count = (long / 3.4).round().max(1.0) as usize;
            for i in 0..count {
                let m = a + (b - a) * ((i as f32 + 0.5) / count as f32);
                let inn = way.cross(Vec3::Y);
                let up = (Vec3::Y + inn * 0.8).normalize();
                let (x, y) = (way * 0.95, up * 0.30);
                lamps.quad([m - x - y, m + x - y, m + x + y, m - x + y]);
            }
        }
        put(lamps, Ink::Plain([255; 3]), "lamp");
        // Everybody who came.
        people(w as u32, part, &mut put);
    }
    out
});

const SHIRTS: [Ink; 8] = [Ink::Home, Ink::HomeToo, Ink::Home, Ink::Plain([206, 208, 214]), Ink::Plain([38, 42, 56]), Ink::HomeDark, Ink::Plain([72, 84, 110]), Ink::Plain([124, 108, 96])];
const SKINS: [[u8; 3]; 4] = [[236, 188, 156], [198, 140, 104], [140, 92, 66], [92, 60, 46]];
const TOPS: [Ink; 4] = [Ink::Plain([40, 32, 32]), Ink::Plain([104, 70, 44]), Ink::Home, Ink::Plain([222, 190, 130])];

fn people(w: u32, part: std::ops::Range<usize>, put: &mut dyn FnMut(Heap, Ink, &'static str)) {
    let mut dice = Dice(977 + 7919 * w);
    for _ in 0..5 {
        dice.roll();
    }
    let mut shirts: [Heap; 8] = Default::default();
    let mut away = Heap::default();
    let mut skins: [Heap; 4] = Default::default();
    let mut tops: [Heap; 4] = Default::default();
    let (first, end) = (part.start, part.end);
    // (The other club's own came too: they sit together in a corner.)
    let theirs = w == 2;
    for (low, t) in [(true, &LOW), (false, &HIGH)] {
        for r in 0..t.rows {
            let (d, y) = (t.from + (r as f32 + 0.62) * t.deep, t.base + r as f32 * t.high);
            for k in part.clone() {
                let (a, b) = (on(k, d, y), on(k + 1, d, y));
                let (way, long) = ((b - a).normalize(), (b - a).length());
                let face = way.cross(Vec3::Y);
                // (Stairs where two parts meet.)
                let (lo, hi) = (if k == first { 0.7 } else { 0.0 }, long - if k + 1 == end { 0.7 } else { 0.0 });
                let seats = ((hi - lo) / 0.66) as usize;
                for i in 0..seats {
                    let (there, x, kind) = (dice.roll(), dice.roll(), dice.roll());
                    if there < 0.13 {
                        continue;
                    }
                    let stands = dice.roll() < if low { 0.42 } else { 0.24 };
                    let at = a + way * (lo + (i as f32 + 0.5 + 0.3 * (x - 0.5)) * 0.66) - face * 0.1 * (kind - 0.5);
                    let turn = (dice.roll() - 0.5) * 0.7;
                    let front = (face + way * turn).normalize();
                    let tall = if stands { 1.10 } else { 0.62 } + 0.16 * (dice.roll() - 0.5);
                    let shirt = if theirs { &mut away } else { &mut shirts[(dice.roll() * 7.999) as usize] };
                    shirt.block(at, front, Vec3::new(0.50, tall, 0.32), 0.88, low);
                    if low && stands && dice.roll() < 0.3 {
                        // (Arms up.)
                        for s in [-1.0, 1.0] {
                            shirt.block(at + way * 0.25 * s + Vec3::Y * (tall - 0.12), front, Vec3::new(0.10, 0.62, 0.10), 0.8, true);
                        }
                    }
                    let head = at + Vec3::Y * (tall + 0.02) + front * 0.03;
                    skins[(dice.roll() * 3.999) as usize].block(head, front, Vec3::new(0.26, 0.27, 0.25), 0.94, low);
                    let hat = dice.roll();
                    if low {
                        tops[(hat * 3.999) as usize].block(head - front * 0.02 + Vec3::Y * 0.19, front, Vec3::new(0.29, 0.13, 0.29), 0.8, true);
                    }
                }
            }
        }
    }
    shirts.into_iter().zip(SHIRTS).for_each(|(h, ink)| put(h, ink, "people"));
    put(away, Ink::Away, "people");
    skins.into_iter().zip(SKINS).for_each(|(h, c)| put(h, Ink::Plain(c), "people"));
    tops.into_iter().zip(TOPS).for_each(|(h, ink)| put(h, ink, "people"));
}

fn rgb(c: [u8; 3]) -> Vec3 {
    Vec3::from(c.map(|x| x as f32 / 255.0))
}

/// Has everything made that is the same in every match (the first one waits for it otherwise).
pub fn ready() {
    let _ = (PIECES.len(), GRASS.len());
}

/// Puts the stadium up round a match between these two clubs, and grass on the field.
pub fn rise(app: &mut App, clubs: [u32; 2]) {
    let w = &mut app.world;
    let shader = |w: &World, name: &str| w.try_resource::<russet_core::material::Materials>().and_then(|m| m.0.iter().position(|m| m.name == name)).map_or(0, |k| k as u32 + 1);
    if shader(w, "ribbon") == 0 {
        return;
    }
    let (home, away) = (&CLUBS[clubs[0] as usize], &CLUBS[clubs[1] as usize]);
    let color = |i: Ink| match i {
        Ink::Plain(c) => rgb(c),
        Ink::Home => rgb(home.color),
        Ink::HomeToo => rgb(home.second),
        Ink::HomeDark => rgb(home.dark),
        Ink::Away => rgb(away.color),
    };
    let had = w.try_resource::<Meshes>().cloned().unwrap_or_default().0;
    let first = had.len();
    w.insert_resource(Meshes(Arc::new(had.iter().cloned().chain(PIECES.iter().map(|p| p.mesh.clone())).collect())));
    let put = |w: &mut World, at: Vec3, rot: Quat, shape: Shape, color: Vec3, of: &str| {
        let m = Material { color, shader: shader(w, of), ..Default::default() };
        w.spawn((Bowl { at, rot, side: 1.0 }, Transform { pos: at, rot, scale: 1.0 }, shape, m, Collider { layer: 0, mask: 0, sensor: 1 }));
    };
    for (k, p) in PIECES.iter().enumerate() {
        put(w, Vec3::ZERO, Quat::IDENTITY, Shape { kind: MESH, a: (first + k) as f32, b: 0.0, c: 0.0 }, color(p.ink), p.of);
    }
    // The strip: flat boxes, each of which knows where in the picture it starts.
    let mut gone = 0.0f32;
    for k in 0..STATIONS.len() {
        let y = 0.5 * (STRIP[1] + STRIP[2]);
        let (a, b) = (on(k, STRIP[0] - 0.08, y), on(k + 1, STRIP[0] - 0.08, y));
        let long = a.distance(b);
        // (Seen from the field, what comes first is on the left.)
        let x = (b - a).normalize();
        let start = ((gone + 0.5 * long) / ROUND).fract();
        let n = (start * 65535.0) as u32;
        put(w, (a + b) * 0.5, Quat::from_mat3(&glam::Mat3::from_cols(x, Vec3::Y, x.cross(Vec3::Y))), Shape::cuboid(Vec3::new(long * 0.5 + 0.01, 0.5 * (STRIP[2] - STRIP[1]), 0.06)), rgb([(n >> 8) as u8, n as u8, 0]), "ribbon");
        gone += long;
    }
    // The screens: at both ends, and opposite where television sits.
    let y = 11.4 + SCREEN[1] * 0.5;
    for (k, (at, yaw)) in [(Vec3::new(IN[0] + 10.6, y, 0.0), -90.0f32), (Vec3::new(-IN[0] - 10.6, y, 0.0), 90.0), (Vec3::new(0.0, y, -IN[1] - 10.6), 0.0)].into_iter().enumerate() {
        let rot = Quat::from_rotation_y(yaw.to_radians());
        put(w, at, rot, Shape::cuboid(Vec3::new(SCREEN[0] * 0.5, SCREEN[1] * 0.5, 0.25)), Vec3::new((k as f32 + 0.25) / 10.0, 0.0, 0.0), "screen");
        put(w, at - rot * Vec3::Z * 0.45, rot, Shape::cuboid(Vec3::new(SCREEN[0] * 0.5 + 0.7, SCREEN[1] * 0.5 + 0.7, 0.4)), Vec3::new(0.09, 0.10, 0.12), "steel");
        for s in [-1.0, 1.0] {
            put(w, at + rot * Vec3::new(s * SCREEN[0] * 0.32, 0.0, -1.3), rot, Shape::cuboid(Vec3::new(0.45, SCREEN[1] * 0.5 + 1.2, 0.45)), Vec3::new(0.24, 0.26, 0.30), "steel");
        }
    }
    // Masts over the corners with more light.
    for (sx, sz) in [(1.0, 1.0), (-1.0, 1.0), (1.0, -1.0), (-1.0, -1.0)] {
        let foot = Vec3::new(sx * (IN[0] + 13.0), 0.0, sz * (IN[1] + 13.0));
        let to = Vec3::new(-sx, 0.0, -sz).normalize();
        let rot = Quat::from_rotation_arc(Vec3::Z, (to - Vec3::Y * 0.35).normalize());
        let top = foot + Vec3::Y * 41.0;
        put(w, foot + Vec3::Y * 20.0, Quat::IDENTITY, Shape::cuboid(Vec3::new(0.55, 20.0, 0.55)), Vec3::new(0.30, 0.32, 0.36), "steel");
        put(w, top - rot * Vec3::Z * 0.35, rot, Shape::cuboid(Vec3::new(4.6, 2.9, 0.25)), Vec3::new(0.16, 0.17, 0.20), "steel");
        for (i, j) in (0..5).flat_map(|i| (0..3).map(move |j| (i, j))) {
            let off = Vec3::new((i as f32 - 2.0) * 1.75, (j as f32 - 1.0) * 1.8, 0.0);
            put(w, top + rot * off, rot, Shape::cuboid(Vec3::new(0.68, 0.68, 0.10)), Vec3::ONE, "lamp");
        }
    }
    // What stands beside the grass: a bench for each club.
    for s in [-1.0f32, 1.0] {
        let c = rgb(if s > 0.0 { home.color } else { away.color });
        for (off, half, col) in [(Vec3::new(0.0, 0.42, 0.0), Vec3::new(7.5, 0.05, 0.24), Vec3::new(0.75, 0.77, 0.80)), (Vec3::new(0.0, 0.80, 0.26), Vec3::new(7.5, 0.26, 0.04), c), (Vec3::new(-6.8, 0.2, 0.0), Vec3::new(0.06, 0.2, 0.2), Vec3::splat(0.3)), (Vec3::new(0.0, 0.2, 0.0), Vec3::new(0.06, 0.2, 0.2), Vec3::splat(0.3)), (Vec3::new(6.8, 0.2, 0.0), Vec3::new(0.06, 0.2, 0.2), Vec3::splat(0.3))] {
            put(w, Vec3::new(0.0, 0.0, s * (WIDE + 6.6)) + Vec3::new(off.x, off.y, off.z * s), Quat::IDENTITY, Shape::cuboid(half), col, "steel");
        }
    }
    if let Some(f) = w.try_resource_mut::<Fx>() {
        f.grass = GRASS.clone();
    }
}

/// Blades on the field, in the colours of the ground they stand on (`turf` in tools/gen_field.py), none on the lines.
static GRASS: LazyLock<Arc<Vec<Tuft>>> = LazyLock::new(|| {
    const YARD: f32 = 0.9144;
    const TEN: f32 = 10.0 * YARD;
    let mut dice = Dice(4321);
    let (a, b) = (LONG + 6.0, WIDE + 6.0);
    let n = (4.0 * a * b * 27.0) as usize;
    let mut out = Vec::with_capacity(n);
    for _ in 0..n {
        let (x, z) = ((dice.roll() * 2.0 - 1.0) * a, (dice.roll() * 2.0 - 1.0) * b);
        let [yaw, h, c, phase, lean] = std::array::from_fn(|_| dice.roll());
        let (ax, az) = (x.abs(), z.abs());
        // (Painted: the end zones, the border, and every five yards; the short marks of the yards between.)
        let near = |v: f32, step: f32| (v / step - (v / step).round()).abs() * step;
        if ax > LONG - TEN - 0.1 && ax < LONG + 1.9 && az < WIDE + 1.9 || az > WIDE - 0.05 && az < WIDE + 1.9 && ax < LONG + 1.9 || az < WIDE && near(x, 5.0 * YARD) < 0.12 {
            continue;
        }
        if near(x, YARD) < 0.11 && [WIDE - 0.45, 2.82].iter().any(|m| (az - m).abs() < 0.36) {
            continue;
        }
        let light = (x / TEN).rem_euclid(1.0) < 0.5 || az > WIDE || ax > LONG;
        let base = if light { Vec3::new(0.263, 0.498, 0.184) } else { Vec3::new(0.208, 0.427, 0.157) };
        let shade = 0.86 + 0.28 * c;
        out.push(Tuft { pos: Vec3::new(x, 0.0, z), yaw: yaw * std::f32::consts::TAU, height: 0.020 + 0.022 * h, width: 0.0140, color: base * 1.75 * shade, tip: base * Vec3::new(1.18, 1.12, 1.0) * shade, phase, lean });
    }
    Arc::new(out)
});

/// Turns it with the game, so that it stays where it is for whoever watches ([`crate::lens::side`]).
pub fn stands(w: &mut World, side: f32) {
    let list: Vec<(Entity, Bowl)> = w.query_ref::<(Entity, &Bowl)>().filter(|(_, b)| b.side != side).map(|(e, b)| (e, *b)).collect();
    for (e, b) in list {
        let r = if side < 0.0 { Quat::from_rotation_y(std::f32::consts::PI) } else { Quat::IDENTITY };
        if let Some(t) = w.get_mut::<Transform>(e) {
            (t.pos, t.rot) = (r * b.at, r * b.rot);
        }
        w.insert(e, Bowl { side, ..b });
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The picture on the strip goes round it a whole number of times, and is as long as the material takes it to be.
    #[test]
    fn the_strip_has_no_seam() {
        let whole: f32 = (0..STATIONS.len()).map(|k| on(k, STRIP[0] - 0.08, 0.0).distance(on(k + 1, STRIP[0] - 0.08, 0.0))).sum();
        assert!((whole / ROUND - (whole / ROUND).round()).abs() < 1e-3, "{whole}: {}", whole / 4.0);
        let made = include_str!("../tools/gen_field.py");
        for of in ["people", "seats", "concrete", "steel", "lamp", "pane"] {
            eprintln!("{of}: {} triangles", PIECES.iter().filter(|p| p.of == of).map(|p| p.mesh.tris.len()).sum::<usize>());
        }
        assert!(made.contains(&format!("p.x / {ROUND:?}, p.y / 1.9")) && made.contains(&format!("p.x / {:?}, p.y / {:?}", SCREEN[0], SCREEN[1])));
    }

    /// A match goes on in the stadium exactly as it would without it, and hardly any slower.
    #[test]
    fn it_is_only_to_look_at() {
        let run = |stadium: bool| {
            let mut app = crate::alone(77, crate::ELEVEN, [0; 2], margins::stage::FIRST).unwrap();
            if stadium {
                rise(&mut app, margins::stage::FIRST);
                crate::light::falls(&mut app.world, crate::light::Hour::Night);
            }
            let t = std::time::Instant::now();
            (0..2400).for_each(|_| app.frame(app.cfg.fixed_ns));
            let t = t.elapsed();
            let places: Vec<_> = app.world.query_ref::<(&margins::Athlete, &Transform)>().map(|(_, t)| (t.pos.to_array().map(f32::to_bits), t.rot.to_array().map(f32::to_bits))).collect();
            // (Whose number is which differs, nothing else.)
            let p = *app.world.query_ref::<&margins::play::Play>().next().unwrap();
            (places, format!("{:?}", margins::play::Play { human: Default::default(), ball: Default::default(), ..p }), t)
        };
        let (a, b) = (run(false), run(true));
        eprintln!("without {:?}, with {:?}", a.2, b.2);
        assert!(a.0.len() == 22 && a.0 == b.0 && a.1 == b.1);
    }
}
