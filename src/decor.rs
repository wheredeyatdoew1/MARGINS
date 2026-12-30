//! What stands behind people in small pictures: a garage in the colours of a club, with two arms at work on spare parts;
//! the wall behind a club before a match; a stretch of the field. Models for [`russet_render::inset`], put together here.
//! +x is towards whoever looks, y up, left on the screen +z.

use crate::clay::{Clay, Look as How, PLAIN, Raw, Rgb, block, mix, prism, turn_to};
use crate::forge::{self, Paint, Spec};
use crate::stage::CLUBS;
use crate::unit::{self, rod};
use glam::{EulerRot, Quat, Vec2, Vec3};
use russet_render::inset::{Model, Piece};

/// Where a unit stands in the garage, and where its pilot does (m).
pub const UNIT: Vec3 = Vec3::new(0.0, 0.0, 0.0);
pub const PILOT: Vec3 = Vec3::new(1.75, 0.0, 1.02);
/// Where the garage's lamps hang: over the stand, over the pilot, and the two on the wall that shine through the smoke.
pub const SPOTS: [Vec3; 4] = [Vec3::new(0.55, 3.62, 0.0), Vec3::new(2.05, 3.62, 1.55), Vec3::new(-2.55, 3.55, -2.35), Vec3::new(-2.55, 3.55, 2.90)];
/// So high is the stand it is on.
pub const STAND: f32 = 0.16;
/// Nobody makes spares or tools with a heavy line.
pub(crate) const FLAT: How = How { crease: 0.985, wide: 0.62, ..PLAIN };
pub(crate) const THIN: How = How { crease: 0.6, wide: 0.5, ..PLAIN };
pub(crate) const GLOW: How = How { crease: 0.985, wide: 0.0, shines: true, ..PLAIN };
pub(crate) const LAID: How = How { crease: 0.985, wide: 0.0, ..PLAIN };

fn v(x: f32, y: f32, z: f32) -> Vec3 {
    Vec3::new(x, y, z)
}

impl Clay {
    pub(crate) fn block(&mut self, half: [f32; 3], at: [f32; 3], c: Rgb, how: How) {
        self.add(&block(Vec3::from(half), Vec3::from(at), c), how);
    }
    /// Along x, y or z: how thick and how long (half).
    pub(crate) fn rod(&mut self, r: f32, half: f32, axis: Vec3, at: [f32; 3], c: Rgb, how: How) {
        let at = Vec3::from(at);
        self.add(&rod(at - axis * half, at + axis * half, r, if r > 0.5 { 36 } else { 14 }, c), how);
    }
    /// Something flat on the ground: its corners, and how high above it.
    pub(crate) fn laid(&mut self, pts: &[[f32; 2]], y: f32, c: Rgb, how: How) {
        let at: Vec<Vec3> = pts.iter().map(|p| v(p[0], y, p[1])).collect();
        let mut r = Raw { tri: (1..at.len() as u32 - 1).map(|k| ([0, k, k + 1], [c; 3])).collect(), at, uv: Vec::new() };
        turn_to(&mut r, Vec3::Y);
        self.add(&r, how);
    }
    /// A round stain on the floor.
    pub(crate) fn stain(&mut self, x: f32, z: f32, wide: f32, y: f32, c: Rgb) {
        let pts: Vec<[f32; 2]> = (0..28).map(|i| { let (s, q) = (i as f32 / 28.0 * std::f32::consts::TAU).sin_cos(); [x + q * wide * 0.8, z + s * wide] }).collect();
        self.laid(&pts, y, c, LAID);
    }
    /// A picture on something upright: its middle, half as wide and high, and which of the model's image.
    pub(crate) fn sign(&mut self, at: Vec3, half: [f32; 2], uv: [f32; 4], lean: f32) {
        self.sign_(at, half, uv, lean, LAID);
    }
    pub(crate) fn sign_(&mut self, at: Vec3, half: [f32; 2], uv: [f32; 4], lean: f32, how: How) {
        // (Seen from +x, +z is on the left.)
        let q = |a: f32, b: f32| at + v(0.0, b * half[1], -a * half[0] + lean * b * half[1]);
        let mut r = Raw { at: vec![q(-1.0, -1.0), q(1.0, -1.0), q(1.0, 1.0), q(-1.0, 1.0)], tri: vec![([0, 1, 2], [[0; 3]; 3]), ([0, 2, 3], [[0; 3]; 3])], uv: vec![] };
        r.uv = [(0.0, 1.0), (1.0, 1.0), (1.0, 0.0), (0.0, 0.0)].map(|(a, b)| Vec2::new(uv[0] + a * uv[2], uv[1] + b * uv[3])).to_vec();
        turn_to(&mut r, Vec3::X);
        self.add(&r, how);
    }
}

/// What a workshop looks like: light, dark, and what its lamps are.
struct Tone {
    main: Rgb,
    second: Rgb,
    wall: Rgb,
    deep: Rgb,
    steel: Rgb,
}

fn tone(club: Option<u8>) -> Tone {
    let (main, second, dark) = match club {
        Some(c) => {
            let k = &CLUBS[c as usize % CLUBS.len()];
            (k.color, k.second, k.dark)
        }
        None => ([200, 242, 54], [226, 231, 220], [40, 44, 48]),
    };
    let ink = [22, 23, 34];
    Tone { main, second, wall: mix(mix(dark, ink, 0.55), [70, 74, 96], 0.22), deep: mix(dark, ink, 0.80), steel: mix([126, 131, 152], dark, 0.22) }
}

/// The garage, once made: which triangles are the room, what the arms work on, and each of an arm's joints.
#[derive(Clone, Default)]
pub struct Garage {
    room: [u32; 2],
    work: [u32; 2],
    arm: [[u32; 2]; 5],
    /// Whose it is: the colour of its lamps.
    pub color: Rgb,
}

/// Where an arm's joints are, from its foot up (its foot, the turret, the upper arm, the forearm, the wrist).
const JOINTS: [f32; 5] = [0.0, 0.30, 0.72, 1.62, 2.36];
/// Where the arms stand, how they are turned, and how far one is behind the other (s).
const ARMS: [(Vec3, f32, f32); 2] = [(Vec3::new(-0.98, 0.0, 1.30), 0.61, 0.0), (Vec3::new(-1.35, 0.0, -2.75), -1.34, 4.1)];
const WORK: Vec3 = Vec3::new(-1.55, 1.42, -1.72);

/// The garage of a club (or nobody's); `spec`: whose spares lie about.
pub fn garage(club: Option<u8>, paint: &Paint, spec: Spec) -> (Garage, Model) {
    let Tone { main, second, wall, deep, steel } = tone(club);
    let dark = mix(deep, [0; 3], 0.35);
    let mut r = Clay::default();
    // The floor: plates with seams, and lines that lead to the stand.
    let floor = mix(wall, deep, 0.55);
    r.laid(&[[-3.2, -9.0], [9.0, -9.0], [9.0, 9.0], [-3.2, 9.0]], 0.0, floor, LAID);
    let seam = mix(floor, [0; 3], 0.4);
    for i in -7..8 {
        let z = i as f32 * 1.2;
        r.laid(&[[-3.2, z - 0.009], [9.0, z - 0.009], [9.0, z + 0.009], [-3.2, z + 0.009]], 0.002, seam, LAID);
    }
    for i in -2..8 {
        let x = i as f32 * 1.2;
        r.laid(&[[x - 0.009, -9.0], [x + 0.009, -9.0], [x + 0.009, 9.0], [x - 0.009, 9.0]], 0.002, seam, LAID);
    }
    let line = mix(main, floor, 0.15);
    for z in [1.9f32, -1.9] {
        r.laid(&[[-2.2, z - 0.035], [9.0, z - 0.035], [9.0, z + 0.035], [-2.2, z + 0.035]], 0.004, line, LAID);
    }
    for i in 0..48 {
        let at = |a: usize, r: f32| { let (s, q) = (a as f32 / 48.0 * std::f32::consts::TAU).sin_cos(); [q * r, s * r] };
        r.laid(&[at(i, 1.40), at(i, 1.44), at(i + 1, 1.44), at(i + 1, 1.40)], 0.004, line, LAID);
    }
    // The back wall in plates, with seams of light between some of them.
    for i in 0..9 {
        let z = -5.6 + i as f32 * 1.4;
        for (j, (y, h)) in [(0.55, 0.50), (1.95, 0.82), (3.45, 0.60)].into_iter().enumerate() {
            let c = mix(wall, deep, [0.35, 0.0, 0.5][j] + 0.08 * ((i * 7 + j * 3) % 4) as f32);
            r.block([0.06, h, 0.665], [-3.2, y, z], c, FLAT);
        }
        r.block([0.10, 2.1, 0.045], [-3.12, 2.05, z + 0.70], dark, FLAT);
        if i % 2 == 0 {
            r.block([0.02, 0.80, 0.018], [-3.00, 1.95, z + 0.70], main, GLOW);
        }
    }
    r.block([0.10, 0.05, 6.4], [-3.08, 1.09, 0.0], dark, FLAT);
    // (What the wall stands on, and what is above it: nothing shows through anywhere.)
    r.block([0.12, 0.09, 9.0], [-3.14, 0.04, 0.0], dark, FLAT);
    r.block([0.04, 3.2, 9.0], [-3.34, 3.1, 0.0], deep, FLAT);
    r.block([0.10, 0.05, 6.4], [-3.08, 2.81, 0.0], dark, FLAT);
    r.block([0.02, 0.020, 6.4], [-2.97, 2.81, 0.0], second, GLOW);
    // Beams under the ceiling with long lamps between them.
    for x in [-2.4, -0.4, 1.6, 3.6] {
        r.block([0.10, 0.16, 6.6], [x, 4.15, 0.0], dark, FLAT);
    }
    for z in [-4.2, -1.4, 1.4, 4.2] {
        r.block([3.4, 0.05, 0.10], [0.4, 3.92, z], steel, FLAT);
        r.block([3.2, 0.02, 0.06], [0.4, 3.85, z], [255, 250, 236], GLOW);
    }
    // The lamps that shine through the smoke: a can on a bar each, its glass in front.
    for (k, to) in [UNIT + Vec3::Y * 0.6, PILOT + Vec3::Y * 0.8, v(2.4, 0.3, -1.2), v(2.4, 0.3, 1.6)].into_iter().enumerate() {
        let at = SPOTS[k];
        let way = (to - at).normalize();
        let back = at - way * 0.05;
        r.add(&rod(back - way * 0.24, back - way * 0.05, 0.085, 18, dark), THIN);
        r.add(&rod(back - way * 0.06, back + way * 0.02, 0.120, 18, steel), THIN);
        r.add(&rod(back + way * 0.018, back + way * 0.024, 0.100, 18, if k < 2 { [255, 246, 226] } else { mix(main, [255; 3], 0.55) }), GLOW);
        r.block([0.02, 0.5 * (4.05 - at.y).max(0.05), 0.02], [at.x - way.x * 0.17, 0.5 * (4.05 + at.y), at.z - way.z * 0.17], dark, FLAT);
    }
    // Pipes along the wall.
    for (k, y) in [(0, 3.02), (1, 3.12), (2, 0.98)] {
        r.rod(0.035, 6.4, Vec3::Z, [-2.98, y, 0.0], if k == 1 { main } else { steel }, THIN);
    }
    // The stand: two rounds of steel with a ring of light.
    r.rod(1.06, 0.040, Vec3::Y, [UNIT.x, 0.040, UNIT.z], dark, THIN);
    r.rod(1.00, 0.030, Vec3::Y, [UNIT.x, 0.085, UNIT.z], main, GLOW);
    let plate = mix(steel, dark, 0.45);
    r.rod(0.94, 0.045, Vec3::Y, [UNIT.x, STAND - 0.045, UNIT.z], plate, THIN);
    // Left of it: a bench with drawers, a screen on it, and tools on the wall.
    r.block([0.42, 0.04, 1.25], [-2.35, 0.92, 2.75], steel, FLAT);
    r.block([0.38, 0.44, 0.50], [-2.35, 0.44, 2.05], mix(main, deep, 0.35), FLAT);
    r.block([0.38, 0.44, 0.50], [-2.35, 0.44, 3.45], mix(main, deep, 0.35), FLAT);
    for z in [2.05, 3.45] {
        for y in [0.20, 0.46, 0.72] {
            r.block([0.01, 0.10, 0.44], [-1.965, y, z], mix(main, deep, 0.15), FLAT);
            r.block([0.02, 0.012, 0.16], [-1.94, y + 0.05, z], second, FLAT);
        }
    }
    for (k, (z, w, h)) in [(2.35f32, 0.42f32, 0.26f32), (3.25, 0.34, 0.22)].into_iter().enumerate() {
        r.block([0.03, h + 0.03, w + 0.03], [-2.62, 1.40, z], dark, FLAT);
        r.block([0.01, h, w], [-2.585, 1.40, z], mix(main, [0; 3], 0.84), GLOW);
        // (Rows of something, as on any screen in a workshop.)
        for i in 0..8 {
            let y = 1.40 + h * (0.82 - i as f32 * 0.23);
            let long = w * [0.72, 0.45, 0.60, 0.30, 0.66, 0.52, 0.38, 0.58][(i + 3 * k) % 8];
            r.block([0.004, h * 0.055, long], [-2.572, y, z + w * 0.86 - long], if i % 3 == 0 { second } else { main }, GLOW);
        }
        r.block([0.03, 0.10, 0.04], [-2.62, 1.04, z], dark, FLAT);
    }
    // Right of it: shelves for spares, crates below.
    for y in [0.72, 1.46, 2.20] {
        r.block([0.34, 0.03, 1.15], [-2.45, y, -3.45], steel, FLAT);
        r.block([0.01, 0.012, 1.15], [-2.10, y, -3.45], main, GLOW);
    }
    for z in [-4.62, -2.28] {
        for x in [-2.76, -2.14] {
            r.block([0.03, 1.22, 0.03], [x, 1.22, z], dark, FLAT);
        }
    }
    for (z, w, c) in [(-4.15, 0.34, main), (-3.40, 0.30, second), (-2.75, 0.26, main)] {
        r.block([0.28, 0.24, w], [-2.45, 0.26, z], mix(c, deep, 0.40), FLAT);
        r.block([0.29, 0.03, w + 0.01], [-2.45, 0.40, z], mix(c, deep, 0.10), FLAT);
    }
    // Far right and left: cabinets that close the picture.
    for s in [1.0, -1.0] {
        r.block([0.5, 1.15, 0.45], [-2.2, 1.15, s * 5.0], mix(wall, dark, 0.3), FLAT);
        for k in 0..5 {
            r.block([0.01, 0.018, 0.30], [-1.69, 0.5 + 0.36 * k as f32, s * 5.0], if k % 2 == 0 { main } else { second }, GLOW);
        }
    }
    // Cables from the ceiling to the stand's back.
    for z in [0.62, -0.62] {
        r.rod(0.022, 1.30, Vec3::Y, [-1.05, 2.80, z], dark, THIN);
        r.rod(0.055, 0.10, Vec3::Y, [-1.05, 1.52, z], main, THIN);
    }
    // The club's sign, in a frame.
    r.block([0.03, 1.25, 1.25], [-3.02, 2.45, -0.80], mix(wall, deep, 0.1), FLAT);
    if club.is_some() {
        r.sign(v(-2.985, 2.45, -0.80), [1.12, 1.12], [0.0, 0.0, 1.0, 1.0], 0.0);
    }
    // Spares: heads on the shelf, a leg on the bench.
    for (i, (make, head, y, z)) in [(0, 0u8, 1.66, -4.05), (1, 2, 1.66, -3.25), (2, 4, 1.66, -2.60), (3, 6, 2.42, -3.80), (1, 7, 2.42, -2.90)].into_iter().enumerate() {
        unit::loose(&mut r, &forge::build(Spec::whole(make, head)), paint, 0, false, v(-2.42, y, z), Quat::from_rotation_y(0.25 - 0.1 * i as f32));
    }
    let own = forge::build(spec);
    unit::loose(&mut r, &own, paint, 5, true, v(-2.30, 1.36, 3.95), Quat::from_rotation_y(0.4));
    let mut g = Garage { color: main, room: [0, r.len()], ..Default::default() };
    // (A core that turns while the arms work on it.)
    unit::loose(&mut r, &own, paint, 1, false, Vec3::ZERO, Quat::IDENTITY);
    g.work = [g.room[1], r.len() - g.room[1]];
    let mut joint = |k: usize, make: &mut dyn FnMut(&mut Clay)| {
        let first = r.len();
        make(&mut r);
        g.arm[k] = [first, r.len() - first];
    };
    let half = mix(main, deep, 0.35);
    joint(0, &mut |r| r.rod(0.30, 0.05, Vec3::Y, [0.0, 0.05, 0.0], dark, THIN));
    joint(1, &mut |r| {
        r.rod(0.20, 0.22, Vec3::Y, [0.0, 0.30, 0.0], mix(steel, deep, 0.3), THIN);
        r.block([0.16, 0.16, 0.20], [0.0, 0.62, 0.0], main, FLAT);
        r.rod(0.13, 0.24, Vec3::Z, [0.0, 0.72, 0.0], dark, THIN);
    });
    joint(2, &mut |r| {
        r.block([0.085, 0.42, 0.095], [0.0, 1.16, 0.0], main, FLAT);
        r.block([0.05, 0.36, 0.115], [0.0, 1.16, 0.0], half, FLAT);
        r.rod(0.035, 0.34, Vec3::Y, [-0.13, 1.14, 0.0], steel, THIN);
        r.rod(0.12, 0.17, Vec3::Z, [0.0, 1.62, 0.0], dark, THIN);
    });
    joint(3, &mut |r| {
        r.block([0.075, 0.34, 0.075], [0.0, 1.98, 0.0], main, FLAT);
        r.block([0.080, 0.05, 0.080], [0.0, 1.82, 0.0], second, FLAT);
        r.rod(0.075, 0.11, Vec3::Z, [0.0, 2.36, 0.0], dark, THIN);
    });
    joint(4, &mut |r| {
        r.block([0.05, 0.10, 0.06], [0.0, 2.50, 0.0], steel, FLAT);
        r.rod(0.025, 0.09, Vec3::Y, [0.0, 2.68, 0.0], dark, THIN);
        r.block([0.028, 0.028, 0.028], [0.0, 2.79, 0.0], [255, 246, 214], GLOW);
    });
    // (The sign lies on its plate.)
    let plate = mix(wall, deep, 0.1);
    (g, r.model(club.map(|c| {
        let (w, h, mut px) = unit::sign(c as usize, 512);
        px.chunks_exact_mut(4).for_each(|p| {
            let c = mix(plate, [p[0], p[1], p[2]], p[3] as f32 / 255.0);
            p.copy_from_slice(&[c[0], c[1], c[2], 255]);
        });
        (w, h, px)
    })))
}

/// How an arm is bent at `clock`: the turret about y, the rest about z (degrees). It swings, reaches down, holds still
/// and goes again.
fn bent(clock: f32) -> [f32; 4] {
    const LONG: f32 = 8.6;
    const KEYS: [(f32, [f32; 4]); 9] = [(0.0, [-14.0, -34.0, -72.0, -58.0]), (1.1, [-10.0, -40.0, -76.0, -50.0]), (1.6, [16.0, -30.0, -66.0, -62.0]), (3.2, [18.0, -36.0, -70.0, -56.0]), (3.9, [40.0, -16.0, -58.0, -40.0]), (4.8, [36.0, -20.0, -84.0, -60.0]), (6.4, [-30.0, -24.0, -62.0, -66.0]), (7.4, [-22.0, -38.0, -74.0, -46.0]), (LONG, [-14.0, -34.0, -72.0, -58.0])];
    let t = clock.rem_euclid(LONG);
    let i = KEYS.iter().rposition(|k| k.0 <= t).unwrap_or(0).min(KEYS.len() - 2);
    let (a, b) = (KEYS[i], KEYS[i + 1]);
    let u = ((t - a.0) / (b.0 - a.0)).clamp(0.0, 1.0);
    let u = u * u * (3.0 - 2.0 * u);
    std::array::from_fn(|k| a.1[k] + (b.1[k] - a.1[k]) * u)
}

impl Garage {
    pub fn pieces(&self, model: u32, clock: f32) -> Vec<Piece> {
        let base = Piece { model, ..Default::default() };
        let mut out = vec![Piece { part: self.room, ..base }, Piece { part: self.work, at: WORK, turn: Quat::from_rotation_y(clock * 0.5), ..base }];
        for (at, yaw, late) in ARMS {
            let b = bent(clock + late);
            let (mut p, mut q) = (at, Quat::from_rotation_y(yaw));
            for k in 0..5 {
                p += q * Vec3::Y * (JOINTS[k] - if k > 0 { JOINTS[k - 1] } else { 0.0 });
                q *= match k { 0 => Quat::IDENTITY, 1 => Quat::from_rotation_y(b[0].to_radians()), _ => Quat::from_rotation_z(b[k - 1].to_radians()) };
                out.push(Piece { part: self.arm[k], at: p - q * Vec3::Y * JOINTS[k], turn: q, ..base });
            }
        }
        out
    }
}

// ---- Before a match ----
/// A wall's size and how far it leans over (m a metre), and how far below the ground it begins.
pub const WALL: [f32; 2] = [4.4, 4.6];
pub const LEAN: f32 = -0.2;
const LOW: f32 = -0.6;

/// The wall behind a club, its middle at the origin on the ground, all of it leaning the same way: its colour with fine
/// lines and marks like those of the pages, its letters larger than the wall, dashes that close up towards the ground as
/// they do between two screens, and its sign.
pub fn wall(club: usize) -> Model {
    let c = &CLUBS[club % CLUBS.len()];
    wall_in(club, c.color, c.second, c.dark)
}

/// The same in other colours.
pub fn wall_in(club: usize, color: Rgb, second: Rgb, dark: Rgb) -> Model {
    let c = &CLUBS[club % CLUBS.len()];
    let (wide, high) = (WALL[0], WALL[1]);
    let n = 1200usize;
    let (w, h) = (n, (n as f32 * high / wide) as usize);
    let bright = color.iter().map(|x| *x as u32).sum::<u32>() > 560;
    let fine = if bright { mix(color, dark, 0.22) } else { mix(color, [255; 3], 0.24) };
    let word = if bright { mix(color, dark, 0.10) } else { mix(color, [255; 3], 0.10) };
    let deep = mix(mix(color, dark, 0.80), [0x0a, 0x0c, 0x0b], 0.45);
    let (sw, _, sign) = unit::sign(club, 900);
    // The letters: as high as a robot, from the outer edge in.
    let tall = 2.30f32;
    let dots = 640.0f32;
    let (tw, th, letters) = crate::canvas::lettering(&c.short, dots);
    let f = |x: f32| x - x.floor();
    let chance = |a: i32, b: i32| {
        let n = (a as u32).wrapping_mul(0x9e37_79b1) ^ (b as u32).wrapping_mul(0x85eb_ca6b) ^ (club as u32).wrapping_mul(0xc2b2_ae35);
        let n = (n ^ n >> 15).wrapping_mul(0x2c1b_3c6d);
        ((n ^ n >> 13) & 0xffff) as f32 / 65536.0
    };
    use rayon::prelude::*;
    let mut px = vec![255u8; w * h * 4];
    px.par_chunks_exact_mut(w * 4).enumerate().for_each(|(y, row)| {
        for x in 0..w {
            let mut sum = [0.0f32; 3];
            for (dx, dy) in [(0.25, 0.25), (0.75, 0.25), (0.25, 0.75), (0.75, 0.75)] {
                // (Seen from in front, +z is on the left; along the wall `a` goes with the lean.)
                let (a, b) = ((0.5 - (x as f32 + dx) / w as f32) * wide, (0.5 - (y as f32 + dy) / h as f32) * high);
                let z = a + LEAN * b;
                let mut q = color;
                // Its letters, in nearly the same colour.
                let (u, t) = ((2.05 - z) / tall * dots, (1.62 - b) / tall * dots + dots * 0.12);
                if u >= 0.0 && t >= 0.0 && (u as usize) < tw && (t as usize) < th {
                    q = mix(q, word, letters[t as usize * tw + u as usize] as f32 / 255.0);
                }
                // Lines a hand apart, and a mark where every other one meets a height.
                let (one, up) = (0.44, 0.88);
                let (lz, lb) = (z - (z / one).round() * one, b - (b / up).round() * up);
                if lz.abs() < 0.0022 {
                    q = mix(q, fine, 0.55);
                }
                let every = (z / one).round() as i32 & 1 == 0;
                if every && (lz.abs() < 0.0045 && lb.abs() < 0.045 || lb.abs() < 0.0045 && lz.abs() < 0.045) {
                    q = fine;
                }
                // The dashes: few of them as high as a head, none missing at the ground.
                let line = 0.062;
                let r = (b / line).floor() as i32;
                let full = ((0.10 - b) / 1.75).clamp(0.0, 1.0);
                let seg = 0.13 + 0.42 * chance(r, 7);
                let k = (z / seg + chance(r, 3) * 9.0).floor() as i32;
                let thick = if chance(r, k ^ 91) < 0.10 + 0.9 * full * full { 1.0 } else { 0.42 };
                if chance(r, k) < full.powf(1.35) * 1.15 && f(b / line) < thick {
                    q = if chance(k, r ^ 57) < 0.05 { second } else { deep };
                }
                let (u, t) = (0.5 - z / 3.05, 0.5 - (b - 0.30) / 3.05);
                if (0.0..1.0).contains(&u) && (0.0..1.0).contains(&t) {
                    let k = ((t * sw as f32) as usize * sw as usize + (u * sw as f32) as usize) * 4;
                    q = mix(q, [sign[k], sign[k + 1], sign[k + 2]], sign[k + 3] as f32 / 255.0);
                }
                (0..3).for_each(|k| sum[k] += q[k] as f32);
            }
            (0..3).for_each(|k| row[x * 4 + k] = (sum[k] / 4.0) as u8);
        }
    });
    let mut r = Clay::default();
    let mid = LOW + high / 2.0;
    let q = |a: f32, b: f32, x: f32| v(x, mid + b * high / 2.0, a * wide / 2.0 + LEAN * b * high / 2.0);
    let ring = |x: f32| vec![q(-1.0, -1.0, x), q(1.0, -1.0, x), q(1.0, 1.0, x), q(-1.0, 1.0, x)];
    r.add(&prism(&ring(-0.10), &ring(-0.004), deep), LAID);
    r.sign(v(0.0, mid, 0.0), [wide / 2.0, high / 2.0], [0.0, 0.0, 1.0, 1.0], LEAN);
    r.model(Some((w as u32, h as u32, px)))
}

/// The ground before the walls: as dark as the pages, with fine lines that run towards whoever looks.
pub fn ground() -> Model {
    let mut r = Clay::default();
    r.laid(&[[-2.4, -14.0], [12.0, -14.0], [12.0, 14.0], [-2.4, 14.0]], 0.0, [0x15, 0x16, 0x18], LAID);
    let line = [0x26, 0x2a, 0x29];
    for i in -26..27 {
        let z = |x: f32, k: f32| i as f32 * 0.44 + k + 0.2 * x;
        r.laid(&[[-2.4, z(-2.4, 0.0)], [12.0, z(12.0, 0.0)], [12.0, z(12.0, 0.008)], [-2.4, z(-2.4, 0.008)]], 0.002, line, GLOW);
    }
    for x in [-1.3, -0.4, 0.5, 1.4, 2.3] {
        r.laid(&[[x, -14.0], [x + 0.014, -14.0], [x + 0.014, 14.0], [x, 14.0]], 0.002, line, GLOW);
    }
    r.model(None)
}

// ---- Behind a uniform ----
/// Where the two stand whose uniform it is: the pilot in front, the unit behind and to a side of them.
pub const PAIR: [Vec3; 2] = [Vec3::new(1.25, 0.0, 0.29), Vec3::new(0.0, 0.0, -0.36)];
/// How large the sign behind them is (m), and how far back.
pub const MARK: [f32; 2] = [2.7, -3.0];

/// A club's sign in front of nothing but one colour: it goes over into that colour from the left to the right. Its middle
/// is at the origin; round it is only that colour, so that it has no edge. And the same colour on the ground, where
/// the shadows of the two fall.
pub fn mark(club: usize, base: Rgb) -> (Model, [[u32; 2]; 2]) {
    let n = 1024usize;
    let (sw, _, sign) = unit::sign(club, n);
    let deep = mix(base, [0, 0, 0], 0.62);
    use rayon::prelude::*;
    let mut px = vec![255u8; n * n * 2 * 4];
    px.par_chunks_exact_mut(n * 2 * 4).enumerate().for_each(|(y, row)| {
        for x in 0..n * 2 {
            let q = if x < n {
                let (u, t) = (x * sw as usize / n, y * sw as usize / n);
                let l = &sign[(t * sw as usize + u) * 4..][..4];
                let along = ((x as f32 / n as f32 - 0.30) / 0.62).clamp(0.0, 1.0);
                // (On the left a little darker than it is, on the right nearly gone.)
                let own = mix([l[0], l[1], l[2]], deep, 0.30 * (1.0 - along));
                mix(base, own, l[3] as f32 / 255.0 * (0.94 - 0.82 * along * along * (3.0 - 2.0 * along)))
            } else {
                // (The ground: nothing falls on it.)
                base
            };
            row[x * 4..x * 4 + 3].copy_from_slice(&q);
        }
    });
    let glow = How { crease: 0.985, wide: 0.0, shines: true, ..PLAIN };
    let mut r = Clay::default();
    r.sign_(Vec3::ZERO, [MARK[0] * 0.5; 2], [0.0, 0.0, 0.5, 1.0], 0.0, glow);
    let first = r.idx.len() as u32;
    let glow = How { back: true, ..glow };
    // (The ground: the same quad, laid down.)
    let q = |a: f32, b: f32| v(0.6 + b * 2.0, 0.0, -a * 2.0);
    let mut g = Raw { at: vec![q(-1.0, -1.0), q(1.0, -1.0), q(1.0, 1.0), q(-1.0, 1.0)], tri: vec![([0, 1, 2], [[0; 3]; 3]), ([0, 2, 3], [[0; 3]; 3])], uv: [(0.0, 1.0), (1.0, 1.0), (1.0, 0.0), (0.0, 0.0)].map(|(a, b): (f32, f32)| Vec2::new(0.5 + a * 0.5, b)).to_vec() };
    turn_to(&mut g, Vec3::Y);
    r.add(&g, glow);
    let parts = [[0, first], [first, r.idx.len() as u32 - first]];
    (r.model(Some((n as u32 * 2, n as u32, px))), parts)
}

/// A turn from degrees about x, y and z (x first).
pub fn turned(t: [f32; 3]) -> Quat {
    Quat::from_euler(EulerRot::ZYX, t[2].to_radians(), t[1].to_radians(), t[0].to_radians())
}
