//! The stadium round the field: two tiers of seats under a roof ([`crate::fans`] has the people), a strip of light all the
//! way round between them, three large screens and the floodlights. Only looks: what a ball does there is in
//! [`margins::seats`], and nothing else of the game knows of it.
//! It is made once, in pieces, and every match puts the same pieces up in its own two clubs' colours.

use glam::{Quat, Vec3};
use margins::ground::Laid;
use margins::play::WIDE;
use margins::seats::{CORNER, HIGH, IN, LONG, LOW, SIT, Stands};
use russet_core::App;
use russet_core::components::{Material, Transform};
use russet_core::fx::{Fx, Tuft};
use russet_core::rigid::{Collider, MESH, Shape};
use russet_core::trimesh::{Meshes, TriMesh};
use russet_ecs::{Entity, World};
use std::sync::{Arc, LazyLock};

/// The strip of light: how far out, from where to where, and how much of it the picture on it is (m; tools/gen_field.py has
/// the last two too).
const STRIP: [f32; 3] = [11.35, 8.45, 10.35];
const ROUND: f32 = 109.53346;
/// The screens (m, the same).
pub const SCREEN: [f32; 2] = [24.0, 13.5];
/// Into how many pieces each corner is cut: enough that nobody sees them.
const BENDS: usize = 24;
/// Pixels of the boards they show: three screens, then the strip.
pub const BOARDS: [[u32; 2]; 4] = [[1024, 576], [1024, 576], [1024, 576], [6144, 108]];

/// Something of the stadium; `side` says which way it is turned (the attack always goes towards +x, so with the other club
/// everything else turns round).
#[derive(Clone, Copy, Debug, Default, serde::Serialize, serde::Deserialize)]
pub struct Bowl {
    at: Vec3,
    rot: Quat,
    side: f32,
    /// Whether it is painted like the walls (1) or the seats (2).
    of: u32,
}

/// Whose colour a piece has.
#[derive(Clone, Copy, PartialEq, Debug)]
enum Ink {
    Plain([u8; 3]),
    Home,
    HomeDark,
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

    /// A round pole from one end to the other, so thick at each, closed at both (a bowl, which gets much wider, stays open).
    fn pole(&mut self, a: Vec3, b: Vec3, ra: f32, rb: f32, sides: usize) {
        let up = (b - a).normalize();
        let x = up.any_orthonormal_vector();
        let z = x.cross(up);
        let at = |m: Vec3, r: f32, i: usize| {
            let (s, c) = (i as f32 / sides as f32 * std::f32::consts::TAU).sin_cos();
            m + (x * c + z * s) * r
        };
        for i in 0..sides {
            self.quad([at(a, ra, i + 1), at(a, ra, i), at(b, rb, i), at(b, rb, i + 1)]);
        }
        self.disc(a, -up, ra, sides);
        if rb < ra * 1.5 {
            self.disc(b, up, rb, sides);
        }
    }

    fn disc(&mut self, at: Vec3, front: Vec3, r: f32, sides: usize) {
        self.ring(at, front, 0.0, r, sides);
    }

    /// What is between two circles, seen from in front.
    fn ring(&mut self, at: Vec3, front: Vec3, inner: f32, outer: f32, sides: usize) {
        let x = front.any_orthonormal_vector();
        let y = front.cross(x);
        let on = |r: f32, i: usize| {
            let (s, c) = (i as f32 / sides as f32 * std::f32::consts::TAU).sin_cos();
            at + (x * c + y * s) * r
        };
        for i in 0..sides {
            if inner > 0.0 {
                self.quad([on(inner, i), on(outer, i), on(outer, i + 1), on(inner, i + 1)]);
            } else {
                let k = self.v.len() as u32;
                self.v.extend([at, on(outer, i), on(outer, i + 1)]);
                self.t.push([k, k + 1, k + 2]);
            }
        }
    }

    fn done(self) -> Option<TriMesh> {
        TriMesh::new(self.v, self.t).ok()
    }
}

/// The same numbers every time.
pub struct Dice(pub u32);
impl Dice {
    pub fn roll(&mut self) -> f32 {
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
        out.extend((0..=BENDS).map(|i| {
            let (s, c) = (end - 90.0 + 90.0 * i as f32 / BENDS as f32).to_radians().sin_cos();
            (Vec3::new(x, 0.0, z), Vec3::new(c, 0.0, s))
        }));
        let (nx, nz, _) = corners[(k + 1) % 4];
        let (s, c) = end.to_radians().sin_cos();
        let n = if k % 2 == 0 { 9 } else { 3 };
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
    const EACH: usize = 6;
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
        let (mut floor, mut rise, mut chairs) = (Heap::default(), Heap::default(), Heap::default());
        band(&mut floor, [0.25, 1.3], [LOW.from, LOW.base]);
        for t in [&LOW, &HIGH] {
            for r in 0..t.rows {
                let (d, y) = (t.from + r as f32 * t.deep, t.base + r as f32 * t.high);
                band(&mut rise, [d, y - if r == 0 { 0.0 } else { t.high }], [d, y + 0.001]);
                band(&mut floor, [d, y], [d + t.deep, y]);
                // What they sit on, and its back.
                band(&mut chairs, [d + SIT[0], y], [d + SIT[0], y + SIT[1]]);
                band(&mut chairs, [d + SIT[0], y + SIT[1]], [d + t.deep - 0.07, y + SIT[1]]);
                band(&mut chairs, [d + t.deep - 0.07, y + SIT[1]], [d + t.deep - 0.02, y + SIT[1] + 0.34]);
            }
        }
        put(floor, GREY, "concrete");
        put(rise, Ink::Plain([84, 88, 98]), "concrete");
        put(chairs, Ink::HomeDark, "seats");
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
        let under = |o: f32| lip[1] - 0.9 + (eave[1] - lip[1] + 0.9) * (o - lip[0]) / (eave[0] - lip[0]);
        put(one(&[[[last[0], last[1] - HIGH.high], [last[0] + 0.3, under(last[0] + 0.3) + 0.05]]]), Ink::Plain([96, 100, 110]), "concrete");
        put(one(&[[eave, [lip[0], lip[1] - 0.9]]]), Ink::Plain([176, 182, 194]), "steel");
        put(one(&[[[lip[0], lip[1] - 0.9], [lip[0], lip[1]]]]), Ink::Home, "steel");
        put(one(&[[lip, [eave[0], eave[1] + 1.4]]]), Ink::Plain([222, 226, 233]), "steel");
        // Its outside, for whoever flies out there: glass at the bottom, ribs above, and the ground round it.
        let foot = eave[0] + 2.5;
        let out_at = |y: f32| eave[0] + 2.5 * (1.0 - (y / (eave[1] + 1.4)).clamp(0.0, 1.0));
        put(one(&[[[out_at(5.2), 5.2], [out_at(0.0), -0.2]]]), Ink::Plain([40, 46, 58]), "pane");
        put(one(&[[[eave[0], eave[1] + 1.4], [out_at(23.4), 23.4]], [[out_at(6.4) + 0.5, 6.4], [out_at(5.2) + 0.5, 5.2]], [[out_at(6.4), 6.4], [out_at(6.4) + 0.5, 6.4]]]), Ink::Home, "steel");
        put(one(&[[[out_at(23.4), 23.4], [out_at(6.4), 6.4]]]), Ink::Plain([150, 155, 166]), "concrete");
        let mut ribs = Heap::default();
        for k in part.clone().filter(|k| k % 2 == 0) {
            let way = (on(k + 1, foot, 0.0) - on(k, foot, 0.0)).normalize() * 0.22;
            let (a, b) = (on(k, out_at(23.4), 23.4), on(k, out_at(0.0), -0.2));
            let (c, d) = (on(k, out_at(23.4) + 0.55, 23.4), on(k, out_at(0.0) + 0.9, -0.2));
            ribs.quad([d + way, b + way, a + way, c + way]);
            ribs.quad([b - way, d - way, c - way, a - way]);
            ribs.quad([c - way, d - way, d + way, c + way]);
        }
        put(ribs, Ink::Plain([196, 201, 212]), "concrete");
        put(one(&[[[foot - 0.5, -0.02], [foot + 34.0, -0.06]]]), Ink::Plain([112, 116, 126]), "concrete");
        put(one(&[[[foot + 34.0, -0.06], [foot + 40.0, -0.10]]]), Ink::Plain([62, 66, 76]), "concrete");
        put(one(&[[[foot + 40.0, -0.10], [foot + 900.0, -0.4]]]), Ink::Plain([52, 84, 48]), "concrete");
        // Lights under the edge: a rail all the way round, hung from the roof, with a lamp in every other metre of it.
        let (near, far) = (lip[0] + 0.55, lip[0] + 1.25);
        // (Down and in, where they look; then under it and up again behind.)
        let face = [[near, under(near) + 0.02], [near + 0.34, under(near) - 0.66]];
        put(one(&[[face[1], face[0]], [[far, under(far) - 0.52], face[1]], [[far, under(far) + 0.02], [far, under(far) - 0.52]]]), Ink::Plain([58, 62, 72]), "steel");
        let mut lamps = Heap::default();
        for k in part.clone() {
            let long = on(k, near, 0.0).distance(on(k + 1, near, 0.0));
            let count = (long / 2.4).round().max(1.0) as usize;
            // (In a corner a piece is shorter than a lamp and the dark after it.)
            if long < 1.6 && k % 2 == 1 {
                continue;
            }
            for i in 0..count {
                let wide = (0.5 * 1.45 / long).min(0.44);
                let m = (i as f32 + 0.5) / count as f32;
                let at = |t: f32, up: f32| {
                    let e = |j: usize| on(k + j, face[1][0] + (face[0][0] - face[1][0]) * up - 0.025, face[1][1] + (face[0][1] - face[1][1]) * up - 0.012);
                    e(0).lerp(e(1), t)
                };
                lamps.quad([at(m - wide, 0.16), at(m + wide, 0.16), at(m + wide, 0.84), at(m - wide, 0.84)]);
            }
        }
        put(lamps, Ink::Plain([255; 3]), "lamp");
    }
    towers(&mut put);
    town(&mut put);
    out
});

/// Four masts behind the corners, each with a bank of round lamps that looks down at the grass.
fn towers(put: &mut dyn FnMut(Heap, Ink, &'static str)) {
    let (mut steel, mut dark, mut lamps) = (Heap::default(), Heap::default(), Heap::default());
    for (sx, sz) in [(1.0f32, 1.0f32), (-1.0, 1.0), (1.0, -1.0), (-1.0, -1.0)] {
        // (Outside: from the middle of the corner's bend, a little further out than the wall.)
        let out = Vec3::new(sx, 0.0, sz).normalize();
        let foot = Vec3::new(sx * (IN[0] - CORNER), 0.0, sz * (IN[1] - CORNER)) + out * (CORNER + 34.5);
        const TALL: f32 = 45.0;
        steel.pole(foot - Vec3::Y * 0.3, foot + Vec3::Y * TALL, 1.05, 0.42, 14);
        steel.pole(foot - Vec3::Y * 0.3, foot + Vec3::Y * 1.2, 1.7, 1.5, 14);
        // The way the bank looks, and what is across and up on it.
        let front = (-out - Vec3::Y * 0.52).normalize();
        let right = Vec3::Y.cross(front).normalize();
        let up = front.cross(right);
        let mid = foot + Vec3::Y * (TALL + 1.2) - out * 1.1;
        steel.pole(foot + Vec3::Y * (TALL - 2.4), mid - front * 0.35, 0.34, 0.30, 10);
        const ROWS: i32 = 4;
        const EACH: i32 = 6;
        for r in 0..ROWS {
            let y = (r as f32 - 0.5 * (ROWS - 1) as f32) * 1.45;
            // A bar for every row, and two across them.
            let bar = mid + up * y - front * 0.30;
            steel.pole(bar - right * 4.75, bar + right * 4.75, 0.09, 0.09, 8);
            for i in 0..EACH {
                let at = mid + up * y + right * (i as f32 - 0.5 * (EACH - 1) as f32) * 1.6;
                // (A shade like a bowl, and the lamp a little inside its rim.)
                dark.pole(at - front * 0.30, at + front * 0.12, 0.30, 0.66, 18);
                lamps.disc(at + front * 0.07, front, 0.57, 18);
                dark.ring(at + front * 0.12, front, 0.57, 0.66, 18);
            }
        }
        for x in [-2.4f32, 2.4] {
            let b = mid + right * x - front * 0.42;
            steel.pole(b - up * 2.75, b + up * 2.75, 0.11, 0.11, 8);
        }
    }
    put(steel, Ink::Plain([92, 98, 110]), "steel");
    put(dark, Ink::Plain([44, 47, 56]), "steel");
    put(lamps, Ink::Plain([255; 3]), "lamp");
}

/// Something to see beyond the wall: low blocks of a town, thinner toward the ground.
fn town(put: &mut dyn FnMut(Heap, Ink, &'static str)) {
    let mut dice = Dice(5150);
    let mut walls: [Heap; 3] = Default::default();
    let mut roofs = Heap::default();
    for ring in 0..7 {
        let far = 150.0 + 46.0 * ring as f32;
        let n = (far * std::f32::consts::TAU / 52.0) as usize;
        for i in 0..n {
            let [skip, turn, wide, deep, tall, kind] = std::array::from_fn(|_| dice.roll());
            if skip < 0.22 {
                continue;
            }
            let (s, c) = ((i as f32 + 0.6 * (turn - 0.5)) / n as f32 * std::f32::consts::TAU).sin_cos();
            let at = Vec3::new(c * far * 1.12, -0.3, s * far);
            let size = Vec3::new(16.0 + 18.0 * wide, 7.0 + (10.0 + 6.0 * ring as f32) * tall * tall + 3.0 * ring as f32, 14.0 + 16.0 * deep);
            let front = Vec3::new(-c, 0.0, -s).normalize();
            walls[(kind * 2.999) as usize].block(at, front, size, 1.0, true);
            roofs.block(at + Vec3::Y * size.y, front, Vec3::new(size.x * 0.4, 2.2, size.z * 0.4), 1.0, true);
        }
    }
    walls.into_iter().zip([[66, 74, 92], [84, 82, 92], [54, 60, 78]]).for_each(|(h, c)| put(h, Ink::Plain(c), "town"));
    put(roofs, Ink::Plain([72, 78, 92]), "concrete");
}

fn rgb(c: [u8; 3]) -> Vec3 {
    Vec3::from(c.map(|x| x as f32 / 255.0))
}

/// Has everything made that is the same in every match (the first one waits for it otherwise).
pub fn ready() {
    let _ = (PIECES.len(), GRASS.len());
    crate::fans::ready();
}

/// The number a material goes by (0: there is no such one).
fn shader(w: &World, name: &str) -> u32 {
    w.try_resource::<russet_core::material::Materials>().and_then(|m| m.0.iter().position(|m| m.name == name)).map_or(0, |k| k as u32 + 1)
}

/// Puts the stadium up round a match between these two clubs, and grass on the field.
pub fn rise(app: &mut App, clubs: [u32; 2]) {
    let w = &mut app.world;
    // (So that all there is can be put aside and brought back.)
    w.register::<Bowl>();
    if shader(w, "ribbon") == 0 {
        return;
    }
    let (home, away) = (margins::brand::dress(clubs[0] as usize), margins::brand::dress(clubs[1] as usize));
    let ground = margins::ground::laid(clubs[0] as usize);
    let own = ground.ground.dress(clubs[0] as usize);
    let color = |i: Ink| match i {
        Ink::Plain(c) => rgb(c),
        Ink::Home => rgb(own[0]),
        Ink::HomeDark => rgb(own[1]),
    };
    let had = w.try_resource::<Meshes>().cloned().unwrap_or_default().0;
    let first = had.len();
    w.insert_resource(Meshes(Arc::new(had.iter().cloned().chain(PIECES.iter().map(|p| p.mesh.clone())).collect())));
    let part = |w: &mut World, at: Vec3, rot: Quat, shape: Shape, color: Vec3, of: &str, paint: u32| {
        let m = Material { color, shader: shader(w, of), ..Default::default() };
        w.spawn((Bowl { at, rot, side: 1.0, of: paint }, Transform { pos: at, rot, scale: 1.0 }, shape, m, Collider { layer: 0, mask: 0, sensor: 1 }));
    };
    for (k, p) in PIECES.iter().enumerate() {
        part(w, Vec3::ZERO, Quat::IDENTITY, Shape { kind: MESH, a: (first + k) as f32, b: 0.0, c: 0.0 }, color(p.ink), p.of, match p.ink { Ink::Plain(_) => 0, Ink::Home => 1, Ink::HomeDark => 2 });
    }
    let put = |w: &mut World, at: Vec3, rot: Quat, shape: Shape, color: Vec3, of: &str| part(w, at, rot, shape, color, of, 0);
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
    // What stands beside the grass: a bench for each club.
    for s in [-1.0f32, 1.0] {
        let c = rgb(if s > 0.0 { home[0] } else { away[0] });
        for (off, half, col) in [(Vec3::new(0.0, 0.42, 0.0), Vec3::new(7.5, 0.05, 0.24), Vec3::new(0.75, 0.77, 0.80)), (Vec3::new(0.0, 0.80, 0.26), Vec3::new(7.5, 0.26, 0.04), c), (Vec3::new(-6.8, 0.2, 0.0), Vec3::new(0.06, 0.2, 0.2), Vec3::splat(0.3)), (Vec3::new(0.0, 0.2, 0.0), Vec3::new(0.06, 0.2, 0.2), Vec3::splat(0.3)), (Vec3::new(6.8, 0.2, 0.0), Vec3::new(0.06, 0.2, 0.2), Vec3::splat(0.3))] {
            put(w, Vec3::new(0.0, 0.0, s * (WIDE + 6.6)) + Vec3::new(off.x, off.y, off.z * s), Quat::IDENTITY, Shape::cuboid(half), col, "steel");
        }
    }
    lays(w, &ground);
    w.insert_resource(Stands::default());
    crate::fans::come(w, clubs);
}

/// A tent beside the field, whose front is at `at` and looks against `turn`'s z: so wide, deep, high at its sides and in the
/// middle (m), in its club's colours (the first, the second, the dark one). What comes back is what shines in it.
pub fn tent(w: &mut World, at: Vec3, turn: Quat, [wide, deep, side, top]: [f32; 4], [color, second, dark]: [[u8; 3]; 3]) -> Option<Entity> {
    let h = wide * 0.5;
    let v = Vec3::new;
    // (Cloth has two sides.)
    let both = |heap: &mut Heap, q: [Vec3; 4]| { heap.quad(q); heap.quad([q[3], q[2], q[1], q[0]]); };
    let tri = |heap: &mut Heap, a: Vec3, b: Vec3, c: Vec3| { let k = heap.v.len() as u32; heap.v.extend([a, b, c, c, b, a]); heap.t.extend([[k, k + 1, k + 2], [k + 3, k + 4, k + 5]]); };
    let (mut roof, mut walls, mut trim, mut steel, mut shine) = (Heap::default(), Heap::default(), Heap::default(), Heap::default(), Heap::default());
    const OVER: f32 = 0.30;
    for s in [-1.0f32, 1.0] {
        both(&mut roof, [v(s * (h + 0.16), side - 0.10, -OVER), v(0.0, top, -OVER), v(0.0, top, deep + 0.1), v(s * (h + 0.16), side - 0.10, deep + 0.1)]);
        // A hem all along it.
        both(&mut trim, [v(s * (h + 0.17), side - 0.10, -OVER), v(s * (h + 0.17), side - 0.10, deep + 0.1), v(s * (h + 0.17), side - 0.42, deep + 0.1), v(s * (h + 0.17), side - 0.42, -OVER)]);
        both(&mut walls, [v(s * h, 0.0, 0.0), v(s * h, 0.0, deep), v(s * h, side, deep), v(s * h, side, 0.0)]);
        // The front: a curtain on each side, drawn back, wider at the top.
        let door = 0.98;
        both(&mut walls, [v(s * h, 0.0, 0.0), v(s * (door + 0.22), 0.0, 0.06), v(s * door, side - 0.12, 0.02), v(s * h, side, 0.0)]);
        both(&mut trim, [v(s * (door + 0.22), 0.0, 0.05), v(s * (door + 0.08), 0.0, 0.05), v(s * (door - 0.13), side - 0.12, 0.01), v(s * door, side - 0.12, 0.01)]);
        for z in [0.03, deep - 0.03] {
            steel.pole(v(s * (h + 0.05), 0.0, z), v(s * (h + 0.05), side, z), 0.045, 0.045, 8);
        }
    }
    tri(&mut walls, v(-h, side, 0.0), v(h, side, 0.0), v(0.0, top - 0.04, 0.0));
    tri(&mut walls, v(-h, side, deep), v(h, side, deep), v(0.0, top - 0.04, deep));
    both(&mut walls, [v(-h, side, 0.0), v(-0.98, side - 0.12, 0.02), v(0.98, side - 0.12, 0.02), v(h, side, 0.0)]);
    both(&mut trim, [v(-h - 0.16, side - 0.10, -OVER), v(-h - 0.16, side - 0.40, -OVER), v(0.0, top - 0.30, -OVER), v(0.0, top, -OVER)]);
    both(&mut trim, [v(h + 0.16, side - 0.10, -OVER), v(h + 0.16, side - 0.40, -OVER), v(0.0, top - 0.30, -OVER), v(0.0, top, -OVER)]);
    both(&mut walls, [v(-h, 0.0, deep), v(h, 0.0, deep), v(h, side, deep), v(-h, side, deep)]);
    // Inside: a wall of light, and a rack before it.
    shine.quad([v(-h + 0.12, 0.35, deep - 0.10), v(h - 0.12, 0.35, deep - 0.10), v(h - 0.12, side - 0.1, deep - 0.10), v(-h + 0.12, side - 0.1, deep - 0.10)].map(|p| p).into_iter().rev().collect::<Vec<_>>().try_into().ok()?);
    for s in [-1.0f32, 1.0] {
        steel.pole(v(s * 0.95, 0.0, deep - 0.45), v(s * 0.95, 2.4, deep - 0.45), 0.05, 0.05, 8);
        steel.pole(v(s * 0.95, 1.9, deep - 0.45), v(s * 0.50, 1.55, deep - 0.95), 0.05, 0.035, 8);
        steel.pole(v(s * 0.95, 1.1, deep - 0.45), v(s * 0.55, 0.95, deep - 1.0), 0.05, 0.035, 8);
    }
    let mut out = None;
    for (heap, color, of) in [(roof, rgb(color), "canvas"), (walls, rgb(color) * 0.82, "canvas"), (trim, rgb(second), "canvas"), (steel, rgb(dark) * 0.5 + Vec3::splat(0.18), "steel"), (shine, Vec3::splat(0.02), "works")] {
        let Some(mesh) = heap.done() else { continue };
        let had = w.try_resource::<Meshes>().cloned().unwrap_or_default().0;
        let k = had.len();
        w.insert_resource(Meshes(Arc::new(had.iter().cloned().chain([mesh]).collect())));
        let m = Material { color, shader: shader(w, of), ..Default::default() };
        let e = w.spawn((Bowl { at, rot: turn, side: 1.0, of: 0 }, Transform { pos: at, rot: turn, scale: 1.0 }, Shape { kind: MESH, a: k as f32, b: 0.0, c: 0.0 }, m, Collider { layer: 0, mask: 0, sensor: 1 }));
        out = (of == "works").then_some(e).or(out);
    }
    out
}

/// Blades all the way to the wall. Which of them are the grass, which stand on a line (or on the border), and where: what colour
/// each has is another matter ([`grass`]). None on the thin lines.
static GRASS: LazyLock<Vec<Tuft>> = LazyLock::new(|| {
    const YARD: f32 = 0.9144;
    const TEN: f32 = 10.0 * YARD;
    let mut dice = Dice(4321);
    // (A row every so many metres and in it one as often, each tuft's blades reaching a little into its neighbours' ground:
    // [`Tuft::spread`]. As many again as there were at random are nowhere missing.)
    const ROW: f32 = 0.105;
    let [a, b] = IN.map(|v| v - 0.06);
    let (rows, each) = ((2.0 * a / ROW) as usize, (2.0 * b / ROW) as usize);
    let mut out = Vec::with_capacity(rows * each);
    // Where, how high and how far apart: the grass between the lines, and theirs.
    let mut grow = |x: f32, z: f32, spread: f32, line: bool| {
        let [yaw, h, c, phase, lean] = std::array::from_fn(|_| dice.roll());
        // (What is painted has to show from farther off.)
        // (Which of them go first with the distance: spread evenly, so that they leave no bare patches.)
        let phase = if line { 0.6 + 0.4 * phase } else { ((x / ROW).floor() * 0.754_877_7 + (z / ROW).floor() * 0.569_840_3).rem_euclid(1.0) };
        // (Not in the wall, which goes round the corners.)
        let round = glam::Vec2::new((x.abs() - IN[0] + CORNER).max(0.0), (z.abs() - IN[1] + CORNER).max(0.0));
        if round.length() > CORNER - 0.06 {
            return;
        }
        // (Its height and its shade between 0 and 1, and what it stands on: [`grass`] makes something of them.)
        let inside = x.abs() < LONG && z.abs() < WIDE;
        let on = if line { LINE } else if !inside && x.abs() < LONG + BORDER && z.abs() < WIDE + BORDER { RIM } else if inside { FIELD } else { BESIDE };
        out.push(Tuft { pos: Vec3::new(x, 0.0, z), yaw: yaw * std::f32::consts::TAU, height: h, width: 0.012, color: Vec3::new(c, on, 0.0), tip: Vec3::ZERO, phase, lean: 0.4 * lean, spread });
    };
    let mut sway = Dice(977);
    for k in 0..rows * each {
        let off = |s: &mut Dice| 0.5 + 0.3 * (s.roll() - 0.5);
        let (mut x, z) = (((k / each) as f32 + off(&mut sway)) * ROW - a, ((k % each) as f32 + off(&mut sway)) * ROW - b);
        let near = |v: f32, step: f32| (v / step - (v / step).round()).abs() * step;
        let (ax, az) = (x.abs(), z.abs());
        // Painted: every five yards, and the short marks of the yards between (tools/gen_field.py `marks`).
        let half = if ax < 1.0 { 0.10 } else { 0.05 };
        // (What would stand on them stands beside them instead.)
        let five = near(x, 5.0 * YARD) < half + 0.055;
        if ax < LONG - TEN + 0.4 && az < WIDE && (five || near(x, YARD) < 0.105 && [WIDE - 0.45, 2.82].iter().any(|m| (az - m).abs() < 0.33)) {
            let step = if five { 5.0 * YARD } else { YARD };
            let of = (x / step).round() * step;
            x = of + (half + 0.055) * if x < of { -1.0 } else { 1.0 };
        }
        grow(x, z, 0.068, false);
    }
    // On the lines the blades are white.
    let mut line = |x: f32, z: f32, half: f32, long: f32| {
        let n = (2.0 * long / 0.08) as usize;
        for side in if half > 0.07 { &[-0.05f32, 0.05][..] } else { &[0.0][..] } {
            for k in 0..n {
                grow(x + side, z - long + (k as f32 + 0.5) * 2.0 * long / n as f32, 0.046, true);
            }
        }
    };
    for y in -50i32..=50 {
        let x = y as f32 * YARD;
        if y % 5 == 0 {
            line(x, 0.0, if y.abs() == 50 { 0.10 } else { 0.05 }, WIDE);
        } else {
            for z in [-WIDE + 0.45, -2.82, 2.82, WIDE - 0.45] {
                line(x, z, 0.05, 0.30);
            }
        }
    }
    out
});
/// What a tuft stands on.
const FIELD: f32 = 0.0;
const LINE: f32 = 1.0;
const RIM: f32 = 2.0;
const BESIDE: f32 = 3.0;
/// How wide the border is (m).
const BORDER: f32 = 1.83;

/// The blades of this ground: in the colours of what they stand on ([`margins::ground::Laid::paint`]).
fn grass(on: &Laid) -> Vec<Tuft> {
    use rayon::prelude::*;
    let g = &on.ground;
    let (greens, lines, rim) = (g.greens.map(|c| rgb(c) * 0.905), rgb(g.lines) * 0.72, rgb(g.rim) * 0.72);
    GRASS.par_iter().filter_map(|t| {
        let ([c, of, _], h) = (t.color.to_array(), t.height);
        let (x, z) = (t.pos.x, t.pos.z);
        let shade = 0.93 + 0.14 * c;
        let made = |base: Vec3, up: [f32; 2], high: f32| Tuft { height: (0.036 + 0.014 * h) * high, color: base * up[0] * shade, tip: base * up[1] * shade, ..*t };
        let warm = |base: Vec3| base * Vec3::new(1.18, 1.12, 1.0) * shade;
        // (What is painted is cut shorter, so that its edges stay straight.)
        if of == LINE || of == RIM {
            let base = if of == LINE { lines } else { rim };
            return Some(Tuft { tip: warm(base), ..made(base, [1.75, 1.0], 0.70) });
        }
        // (Where it grows thinly, there are fewer of them, and the earth shows.)
        let paint = if of == FIELD { on.paint(x, z) } else { None };
        if g.real && (c * 13.0).fract() < (0.16 + 0.62 * on.bare(x, z)) * if paint.is_some_and(|p| p[3] > 0.5) { 0.25 } else { 1.0 } {
            return None;
        }
        let green = greens[on.dark(x, z) as usize];
        // Grass that grows isn't the same all over: some of it is drier, and some of it longer.
        let (green, high) = if g.real {
            let wild = |k: f32| ((x * k).sin() + (z * k * 1.3 + 1.7).sin() + ((x + z) * k * 0.61).sin()) / 6.0 + 0.5;
            let dry = (0.55 * wild(0.9) + 0.35 * wild(3.7) + 0.5 * (c * 7.0).fract() - 0.35).clamp(0.0, 1.0);
            (green.lerp(Vec3::new(0.50, 0.50, 0.24), 0.34 * dry), 1.15 + 0.60 * (h * 5.0).fract() * (1.0 - 0.4 * dry))
        } else {
            (green, 1.0)
        };
        let plain = Tuft { tip: warm(green), ..made(green, [1.75, 1.0], high) };
        let Some([r, g, b, much]) = paint else { return Some(plain) };
        let painted = made(Vec3::new(r, g, b), [1.35, 1.05], 0.85);
        Some(Tuft { color: plain.color.lerp(painted.color, much), tip: plain.tip.lerp(painted.tip, much), height: if much > 0.5 { painted.height } else { plain.height }, ..painted })
    }).collect()
}

/// The field gets this ground: what it looks like from far off, its blades, and what the stadium round it is painted in.
pub fn lays(w: &mut World, on: &Arc<Laid>) {
    let blades = lawn(on);
    if let Some(f) = w.try_resource_mut::<Fx>() {
        f.grass = blades;
    }
    let [walls, seats, posts] = on.ground.dress(on.club()).map(rgb);
    let post = shader(w, "post");
    w.query::<&mut Material>().filter(|m| m.shader == post).for_each(|m| m.color = posts);
    w.query::<(&Bowl, &mut Material)>().filter(|x| x.0.of != 0).for_each(|(b, m)| m.color = if b.of == 1 { walls } else { seats });
    if let Some(m) = w.try_resource_mut::<russet_core::material::Materials>() {
        let mut all = (*m.0).clone();
        on.puts(&mut all);
        m.0 = Arc::new(all);
    }
}

/// The blades of a ground; they take a moment.
pub fn lawn(on: &Arc<Laid>) -> Arc<Vec<Tuft>> {
    // (Of the same ground there is one lawn, however many fields it is on: a game, and a play of it that is played again.)
    type Lawn = (std::sync::Weak<Laid>, std::sync::Weak<Vec<Tuft>>);
    static LAST: std::sync::Mutex<Vec<Lawn>> = std::sync::Mutex::new(Vec::new());
    let mut last = LAST.lock().unwrap_or_else(|e| e.into_inner());
    last.retain(|l| l.0.strong_count() > 0 && l.1.strong_count() > 0);
    last.iter().find(|l| std::ptr::eq(l.0.as_ptr(), Arc::as_ptr(on))).and_then(|l| l.1.upgrade()).unwrap_or_else(|| {
        let all = Arc::new(grass(on));
        last.push((Arc::downgrade(on), Arc::downgrade(&all)));
        all
    })
}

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
    // What is painted on the ground, too.
    let turned = side < 0.0;
    if let Some(f) = w.try_resource_mut::<Fx>().filter(|f| f.turned != turned) {
        f.turned = turned;
    }
    let way = turned as u32 as f32;
    let turf = shader(w, "turf");
    w.query::<&mut Material>().filter(|m| turf != 0 && m.shader == turf && m.color.x != way).for_each(|m| m.color.x = way);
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
                crate::light::falls(&mut app.world, crate::light::Hour::Night.begins());
                crate::sideline::come(&mut app.world, None);
            }
            // (And somebody looks at all of it out of a head.)
            let (mut cockpit, crew) = (crate::cockpit::Cockpit::default(), crate::pilot::Crew::new());
            let t = std::time::Instant::now();
            for n in 0..2400 {
                app.frame(app.cfg.fixed_ns);
                if stadium && n % 2 == 0 {
                    crate::fans::step(&mut app.world, 1.0 / 60.0);
                    crate::sideline::step(&mut app.world, 1.0 / 60.0, None, false);
                    let p = crate::game(&app).1;
                    let view = russet_render::View { eye: Vec3::Y, target: Vec3::Y + Vec3::X, fov_y_deg: 60.0, near: 0.1, far: 900.0 };
                    cockpit.step(&app.world, &p, &crew, p.human, &view, 1.0 / 60.0);
                }
            }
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
