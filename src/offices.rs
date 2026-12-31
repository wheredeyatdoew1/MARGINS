//! Where a club's staff work: a desk, and round it what somebody of their temperament has made of the room; and the two
//! places outside, at the camp. Models for [`russet_render::inset`]. The middle of the desk is the origin; whoever sits
//! at it looks towards +x, y is up, left on the screen +z.

use crate::clay::{Clay, Raw, Rgb, mix, turn_to};
use crate::decor::{FLAT, GLOW, LAID, THIN};
use crate::league::staff::CAMP;
use crate::sets::{Dice, Set, both};
use glam::Vec3;
use russet_render::inset::Model;

fn v(x: f32, y: f32, z: f32) -> Vec3 {
    Vec3::new(x, y, z)
}
const INK: Rgb = [20, 20, 28];
/// What is lit in the colour of a club is made in this and tinted later.
const LAMP: Rgb = [240, 240, 240];

/// How high a desk is, and half as deep and as long as it is.
pub const TOP: f32 = 0.66;
pub const DESK: [f32; 2] = [0.34, 0.78];
/// Where the seat behind it is.
pub const SEAT: Vec3 = Vec3::new(-0.58, 0.0, 0.0);
/// The wall behind, and where on it (its middle) the club's sign hangs.
pub const WALL: f32 = -1.95;
pub fn sign(kind: usize) -> Vec3 {
    match kind {
        2 => v(WALL + 0.10, 2.36, -1.62),
        5 => v(WALL + 0.16, 1.72, 1.92),
        7 => v(WALL + 0.06, 1.78, 1.95),
        CAMP | 9 => v(-1.63, 1.66, 1.20),
        _ => v(WALL + 0.05, 1.92, 0.98),
    }
}

/// What the light in a room is like.
#[derive(Clone, Copy, Debug)]
pub struct Light {
    pub key: [f32; 3],
    pub sky: [f32; 3],
    pub ground: [f32; 3],
    pub haze: [f32; 3],
    pub thick: f32,
    pub back: Rgb,
    /// Lamps of its own: where, how far, their colour and how strong.
    pub lamps: [(Vec3, f32, Rgb, f32); 2],
    /// Whether the lamp overhead is a cone (else the light comes from everywhere).
    pub cone: bool,
}
pub fn light(kind: usize) -> Light {
    let l = |key, sky, ground, haze, thick, back, lamps, cone| Light { key, sky, ground, haze, thick, back, lamps, cone };
    match kind {
        0 => l([0.95, 1.00, 0.98], [0.13, 0.17, 0.22], [0.08, 0.08, 0.09], [0.020, 0.026, 0.030], 0.055, [14, 16, 18], [(v(-0.9, 2.5, 0.0), 4.2, [214, 240, 236], 1.1), (v(1.6, 2.4, -1.9), 3.6, [214, 240, 236], 0.5)], true),
        1 => l([1.70, 1.58, 1.38], [0.32, 0.36, 0.46], [0.18, 0.16, 0.15], [0.030, 0.030, 0.030], 0.020, [40, 42, 48], [(v(-1.2, 2.2, -1.8), 3.8, [255, 232, 196], 0.7), (v(1.8, 2.2, 2.2), 3.8, [255, 240, 220], 0.5)], false),
        2 => l([0.72, 0.84, 1.10], [0.12, 0.17, 0.32], [0.06, 0.07, 0.12], [0.012, 0.022, 0.044], 0.060, [8, 10, 18], [(v(-1.1, 1.7, 0.0), 3.4, [120, 190, 255], 1.5), (v(1.2, 0.9, -1.7), 2.8, [110, 160, 255], 0.5)], true),
        3 => l([1.05, 0.86, 0.72], [0.20, 0.14, 0.26], [0.10, 0.07, 0.09], [0.034, 0.018, 0.036], 0.060, [18, 12, 20], [(v(-1.4, 2.0, -1.2), 3.6, [255, 74, 150], 1.4), (v(0.5, 1.4, 1.7), 3.0, [255, 186, 96], 0.9)], true),
        4 => l([1.28, 1.02, 0.72], [0.18, 0.16, 0.18], [0.12, 0.08, 0.06], [0.034, 0.024, 0.014], 0.050, [20, 14, 11], [(v(-0.1, 1.25, -0.62), 2.6, [255, 196, 120], 1.3), (v(-1.5, 2.4, 1.0), 3.0, [255, 214, 150], 0.9)], true),
        5 => l([0.62, 0.66, 0.86], [0.10, 0.13, 0.26], [0.05, 0.05, 0.08], [0.012, 0.016, 0.034], 0.045, [8, 9, 16], [(v(0.05, 1.20, 0.60), 2.6, [255, 220, 170], 1.5), (v(-2.4, 1.6, -0.6), 4.6, [96, 132, 230], 1.1)], true),
        6 => l([1.05, 0.90, 0.62], [0.12, 0.12, 0.15], [0.07, 0.06, 0.05], [0.026, 0.022, 0.014], 0.070, [13, 12, 11], [(v(0.15, 2.05, 0.10), 3.4, [255, 206, 130], 1.9), (v(1.9, 1.5, -2.2), 2.4, [150, 180, 220], 0.4)], true),
        7 => l([0.62, 0.62, 0.66], [0.11, 0.12, 0.17], [0.06, 0.06, 0.07], [0.022, 0.024, 0.030], 0.075, [11, 12, 15], [(v(-1.1, 1.8, -0.9), 3.6, [226, 236, 255], 1.6), (v(0.3, 1.1, 0.62), 2.0, [255, 206, 140], 0.9)], true),
        CAMP => l([1.95, 1.78, 1.48], [0.40, 0.50, 0.70], [0.16, 0.18, 0.13], [0.09, 0.11, 0.15], 0.016, [150, 188, 226], [(v(0.0, 3.0, 3.0), 0.1, [0, 0, 0], 0.0), (v(0.0, 3.0, -3.0), 0.1, [0, 0, 0], 0.0)], false),
        _ => l([1.16, 1.20, 1.34], [0.10, 0.13, 0.28], [0.06, 0.09, 0.08], [0.020, 0.028, 0.052], 0.050, [10, 14, 28], [(v(-1.0, 2.0, -2.2), 4.2, [255, 226, 176], 0.9), (v(0.1, 1.15, 0.58), 2.2, [255, 206, 130], 1.2)], false),
    }
}

/// A desk of these colours; `kind`: whose.
fn desk(r: &mut Clay, g: &mut Clay, kind: usize, top: Rgb, side: Rgb) {
    let [d, w] = DESK;
    let dark = mix(side, [0; 3], 0.35);
    r.block([d, 0.018, w], [0.0, TOP - 0.018, 0.0], top, FLAT);
    match kind {
        // On trestles, or a table one folds up.
        1 | 6 | CAMP | 9 => {
            for z in [-0.62f32, 0.62] {
                for x in [-0.25f32, 0.25] {
                    r.rod(0.016, (TOP - 0.036) * 0.5, v(x.signum() * 0.10, 1.0, 0.0).normalize(), [x * 0.88, (TOP - 0.036) * 0.5, z], side, THIN);
                }
                r.block([0.24, 0.012, 0.014], [0.0, 0.22, z], dark, FLAT);
            }
            r.block([0.012, 0.012, 0.62], [0.0, 0.22, 0.0], dark, FLAT);
        }
        // Glass on two blocks.
        2 => {
            for z in [-0.58f32, 0.58] {
                r.block([0.28, (TOP - 0.036) * 0.5, 0.055], [0.0, (TOP - 0.036) * 0.5, z], side, FLAT);
            }
            g.block([0.004, 0.006, w], [d + 0.001, TOP - 0.018, 0.0], LAMP, GLOW);
            r.block([0.012, 0.15, 0.52], [0.18, 0.42, 0.0], dark, FLAT);
        }
        _ => {
            for z in [-0.55f32, 0.55] {
                r.block([0.29, (TOP - 0.036) * 0.5, 0.20], [-0.01, (TOP - 0.036) * 0.5, z], side, FLAT);
                for k in 0..3 {
                    let y = 0.13 + 0.185 * k as f32;
                    r.block([0.006, 0.080, 0.175], [-0.305, y, z], mix(side, [255; 3], 0.07), FLAT);
                    r.block([0.010, 0.008, 0.045], [-0.315, y + 0.02, z], [150, 150, 160], FLAT);
                }
            }
            // The front of it: a panel, framed.
            r.block([0.012, 0.25, 0.36], [0.24, 0.355, 0.0], dark, FLAT);
            r.block([0.015, 0.20, 0.72], [0.275, 0.355, 0.0], side, FLAT);
            r.block([0.008, 0.15, 0.62], [0.292, 0.355, 0.0], mix(side, [255; 3], 0.05), FLAT);
            r.block([0.30, 0.030, 0.77], [-0.01, 0.030, 0.0], dark, FLAT);
        }
    }
}

/// A chair behind it: how high its back is.
fn chair(r: &mut Clay, c: Rgb, back: f32) {
    let x = SEAT.x - 0.02;
    r.block([0.21, 0.035, 0.22], [x, 0.385, 0.0], c, FLAT);
    r.block([0.035, back, 0.21], [x - 0.215, 0.44 + back, 0.0], mix(c, [255; 3], 0.05), FLAT);
    r.rod(0.022, 0.14, Vec3::Y, [x, 0.21, 0.0], [70, 72, 84], THIN);
    for k in 0..5 {
        let (s, q) = (k as f32 * 1.2566).sin_cos();
        r.rod(0.013, 0.10, v(q, -0.12, s).normalize(), [x + q * 0.10, 0.065, s * 0.10], [70, 72, 84], THIN);
        r.rod(0.024, 0.012, v(-s, 0.0, q), [x + q * 0.205, 0.026, s * 0.205], INK, THIN);
    }
}

/// Papers in a heap: how many, and how untidy.
fn heap(r: &mut Clay, q: &mut Dice, at: [f32; 3], n: usize, wild: f32) {
    for k in 0..n {
        let c = mix([244, 240, 228], [206, 200, 188], q.in_(0.0, 1.0));
        r.tilted([0.075, 0.0045, 0.055], [at[0] + q.in_(-0.02, 0.02) * wild, at[1] + 0.0045 + 0.009 * k as f32, at[2] + q.in_(-0.02, 0.02) * wild], [0.0, q.in_(-14.0, 14.0) * wild, 0.0], c, FLAT);
    }
}
fn mug(r: &mut Clay, x: f32, z: f32, c: Rgb) {
    r.rod(0.026, 0.030, Vec3::Y, [x, TOP + 0.030, z], c, THIN);
    r.rod(0.021, 0.002, Vec3::Y, [x, TOP + 0.0605, z], [54, 34, 24], THIN);
}
/// A lamp that leans over the desk.
fn arm_lamp(r: &mut Clay, x: f32, z: f32, c: Rgb) {
    r.rod(0.045, 0.008, Vec3::Y, [x, TOP + 0.008, z], c, THIN);
    r.rod(0.007, 0.13, v(-0.3, 1.0, 0.0).normalize(), [x - 0.035, TOP + 0.14, z], c, THIN);
    r.rod(0.007, 0.10, v(0.8, 0.6, 0.0).normalize(), [x + 0.005, TOP + 0.32, z], c, THIN);
    r.rod(0.048, 0.030, v(-0.35, 1.0, 0.0).normalize(), [x + 0.095, TOP + 0.36, z], c, THIN);
    r.rod(0.034, 0.004, v(-0.35, 1.0, 0.0).normalize(), [x + 0.106, TOP + 0.327, z], [255, 236, 196], GLOW);
}
fn screen_on(r: &mut Clay, x: f32, z: f32, turn: f32, lit: Rgb) {
    // (Its face looks at whoever sits there.)
    r.rod(0.05, 0.006, Vec3::Y, [x, TOP + 0.006, z], INK, THIN);
    r.rod(0.010, 0.03, Vec3::Y, [x, TOP + 0.03, z], INK, THIN);
    r.tilted([0.010, 0.068, 0.115], [x, TOP + 0.118, z], [0.0, turn, 0.0], [30, 31, 40], FLAT);
    let (s, c) = turn.to_radians().sin_cos();
    r.tilted([0.002, 0.060, 0.107], [x - 0.0115 * c, TOP + 0.118, z + 0.0115 * s], [0.0, turn, 0.0], lit, GLOW);
}
/// A picture in a frame on the wall.
fn framed(r: &mut Clay, q: &mut Dice, y: f32, z: f32, high: f32, wide: f32, frame: Rgb) {
    r.block([0.014, high, wide], [WALL + 0.02, y, z], frame, FLAT);
    r.block([0.004, high - 0.022, wide - 0.022], [WALL + 0.036, y, z], [226, 218, 200], LAID);
    // (A field, and somebody on it.)
    let sky = mix([120, 150, 186], [210, 160, 120], q.in_(0.0, 1.0));
    r.block([0.003, high - 0.045, wide - 0.045], [WALL + 0.039, y, z], sky, LAID);
    r.block([0.003, (high - 0.045) * 0.45, wide - 0.045], [WALL + 0.041, y - (high - 0.045) * 0.55, z], [76, 96, 66], LAID);
    for k in 0..1 + q.of(3) {
        let a = z + (k as f32 - 1.0) * wide * 0.42 + q.in_(-0.01, 0.01);
        let c = mix([40, 44, 70], [190, 70, 60], q.in_(0.0, 1.0));
        r.block([0.003, high * 0.30, wide * 0.11], [WALL + 0.044, y - high * 0.22, a], c, LAID);
        r.block([0.003, high * 0.10, wide * 0.07], [WALL + 0.044, y + high * 0.20, a], [214, 170, 140], LAID);
    }
}
/// A cup, as high as `h`, standing on `y`.
fn cup(r: &mut Clay, at: [f32; 3], h: f32, c: Rgb) {
    let [x, y, z] = at;
    r.block([h * 0.22, h * 0.09, h * 0.22], [x, y + h * 0.09, z], [44, 34, 32], FLAT);
    r.rod(h * 0.05, h * 0.17, Vec3::Y, [x, y + h * 0.34, z], c, THIN);
    r.rod(h * 0.22, h * 0.17, Vec3::Y, [x, y + h * 0.68, z], c, THIN);
    r.rod(h * 0.25, h * 0.02, Vec3::Y, [x, y + h * 0.86, z], mix(c, [255; 3], 0.3), THIN);
    for s in [1.0f32, -1.0] {
        r.rod(h * 0.03, h * 0.10, Vec3::Y, [x, y + h * 0.70, z + s * h * 0.32], c, THIN);
        r.rod(h * 0.03, h * 0.06, Vec3::Z, [x, y + h * 0.80, z + s * h * 0.27], c, THIN);
    }
}
/// The lines of a play on a board: rings, crosses and arrows, in a box round `(y, z)`.
fn play(r: &mut Clay, q: &mut Dice, x: f32, y: f32, z: f32, half: [f32; 2], inks: [Rgb; 2]) {
    let [h, w] = half;
    for k in 0..7 {
        let zz = z + (k as f32 / 3.0 - 1.0) * w * 0.80;
        r.block([0.002, 0.014, 0.014], [x, y - h * 0.22, zz], inks[0], LAID);
        if k % 2 == 0 {
            // (Two strokes crossed.)
            for t in [45.0f32, -45.0] {
                r.tilted([0.002, 0.020, 0.005], [x, y + h * 0.10 + q.in_(0.0, 0.25) * h, zz + q.in_(-0.03, 0.03)], [t, 0.0, 0.0], inks[1], LAID);
            }
        }
        if q.is(60) {
            let (up, lean) = (q.in_(0.18, 0.40) * h, q.in_(-32.0, 32.0f32));
            r.tilted([0.002, up, 0.004], [x, y - h * 0.18 + up * lean.to_radians().cos(), zz - up * lean.to_radians().sin()], [lean, 0.0, 0.0], inks[k % 2], LAID);
        }
    }
    r.block([0.002, 0.003, w * 0.92], [x, y - h * 0.10, z], inks[0], LAID);
}
fn plant(r: &mut Clay, q: &mut Dice, x: f32, z: f32, h: f32, leaf: Rgb, sad: bool) {
    r.rod(0.13, 0.13, Vec3::Y, [x, 0.13, z], [150, 92, 66], THIN);
    r.rod(0.115, 0.01, Vec3::Y, [x, 0.255, z], [50, 38, 32], THIN);
    for k in 0..if sad { 6 } else { 14 } {
        let a = k as f32 * 2.4;
        let out = q.in_(0.10, 0.34) * if sad { 1.3 } else { 1.0 };
        let y = q.in_(0.45, 1.0) * h * if sad { 0.7 } else { 1.0 };
        let c = mix(leaf, [24, 40, 30], q.in_(0.0, 0.5));
        let (at, way) = (v(x + a.cos() * out * 0.5, 0.25 + y * 0.5, z + a.sin() * out * 0.5), v(a.cos() * out, y, a.sin() * out));
        r.rod(0.006, way.length() * 0.5, way.normalize(), at.to_array(), c, THIN);
        r.tilted([0.085, 0.006, 0.040], [x + a.cos() * (out + 0.05), 0.25 + y - if sad { 0.05 } else { 0.0 }, z + a.sin() * (out + 0.05)], [0.0, -a.to_degrees(), if sad { -50.0 } else { q.in_(-25.0, 20.0) }], c, THIN);
    }
}
fn ball(r: &mut Clay, at: [f32; 3]) {
    let c = [138, 74, 44];
    for (x, w, h) in [(0.0f32, 0.040f32, 0.022f32), (0.034, 0.034, 0.020), (-0.034, 0.034, 0.020), (0.062, 0.022, 0.014), (-0.062, 0.022, 0.014), (0.082, 0.010, 0.010), (-0.082, 0.010, 0.010)] {
        r.rod(w, h, Vec3::Z, [at[0], at[1] + 0.040, at[2] + x], if x.abs() > 0.05 && x.abs() < 0.07 { [238, 234, 224] } else { c }, THIN);
    }
}

/// The office of this kind ([`crate::league::staff::OFFICES`]), and which way round everything small lies in it.
pub fn office(kind: usize, seed: u64) -> (Set, Model) {
    let mut q = Dice(seed ^ 0x6f66_6669);
    let (mut r, mut g) = (Clay::default(), Clay::default());
    if kind >= CAMP {
        camp(&mut r, &mut g, &mut q, kind > CAMP);
        let (s, r) = both(r, g);
        return (s, r.model(None));
    }
    let (wall, floor): (Rgb, Rgb) = [
        ([104, 110, 108], [70, 72, 74]), ([214, 208, 196], [150, 120, 88]), ([30, 34, 50], [26, 29, 42]), ([92, 70, 96], [66, 56, 62]),
        ([110, 68, 44], [84, 40, 38]), ([34, 35, 46], [40, 38, 46]), ([116, 104, 84], [78, 74, 70]), ([62, 66, 76], [50, 48, 54]),
    ][kind];
    let deep = mix(wall, [0; 3], 0.30);
    r.laid(&[[WALL, -4.2], [6.0, -4.2], [6.0, 4.2], [WALL, 4.2]], 0.0, floor, LAID);
    if kind != 5 {
        r.block([0.06, 1.75, 4.2], [WALL - 0.06, 1.75, 0.0], wall, FLAT);
    }
    for s in [1.0f32, -1.0] {
        r.block([3.6, 1.75, 0.06], [WALL + 3.6, 1.75, s * 3.05], mix(wall, [0; 3], 0.16), FLAT);
    }
    r.block([0.018, 0.06, 4.2], [WALL + 0.012, 0.06, 0.0], deep, FLAT);
    // A stripe in the colour of the club, on every wall.
    if !matches!(kind, 1 | 4 | 5) {
        g.block([0.006, 0.014, 3.0], [WALL + 0.010, 1.24, 0.0], LAMP, GLOW);
    }
    let paper = |r: &mut Clay, q: &mut Dice, n: usize| heap(r, q, [-0.04, TOP, 0.48], n, 1.0);
    match kind {
        // Concrete and steel: nothing that isn't needed.
        0 => {
            for j in 0..8 {
                let y = 0.36 + j as f32 * 0.40;
                r.block([0.004, 0.007, 3.0], [WALL + 0.006, y, 0.0], deep, LAID);
                for i in 0..10 {
                    r.block([0.004, 0.19, 0.006], [WALL + 0.006, y + 0.2, -2.9 + i as f32 * 0.66 + 0.33 * (j % 2) as f32], deep, LAID);
                }
            }
            for (y, c) in [(2.92, [150, 60, 52]), (3.08, [118, 122, 128])] {
                r.rod(0.045, 3.0, Vec3::Z, [WALL + 0.16, y, 0.0], c, THIN);
            }
            desk(&mut r, &mut g, 0, [120, 126, 130], [74, 80, 84]);
            chair(&mut r, [58, 60, 66], 0.17);
            for k in 0..4 {
                let z = -0.62 - k as f32 * 0.42;
                r.block([0.20, 0.92, 0.20], [WALL + 0.24, 0.92, z], if k == 1 { [98, 58, 52] } else { [78, 86, 92] }, FLAT);
                for j in 0..4 {
                    r.block([0.004, 0.008, 0.10], [WALL + 0.446, 1.62 - j as f32 * 0.035, z], INK, LAID);
                }
                r.block([0.012, 0.030, 0.010], [WALL + 0.45, 1.05, z - 0.13], [170, 172, 180], FLAT);
            }
            // A bag to hit, on its chain.
            r.rod(0.012, 0.45, Vec3::Y, [0.10, 2.75, 1.95], [90, 92, 100], THIN);
            r.rod(0.18, 0.46, Vec3::Y, [0.10, 1.80, 1.95], [140, 52, 44], THIN);
            r.rod(0.184, 0.03, Vec3::Y, [0.10, 1.95, 1.95], [40, 38, 42], THIN);
            r.rod(0.012, 0.16, Vec3::X, [0.02, TOP + 0.014, -0.52], [200, 60, 50], THIN);
            paper(&mut r, &mut q, 3);
            mug(&mut r, 0.10, -0.40, [90, 96, 100]);
        }
        // Light, plants, and a wall everybody writes on.
        1 => {
            for i in 0..12 {
                let z = -3.0 + i as f32 * 0.52;
                r.laid(&[[WALL, z], [6.0, z], [6.0, z + 0.012], [WALL, z + 0.012]], 0.002, mix(floor, [0; 3], 0.25), LAID);
            }
            r.block([0.018, 0.62, 1.10], [WALL + 0.02, 1.62, -0.95], [150, 152, 160], FLAT);
            r.block([0.006, 0.59, 1.07], [WALL + 0.040, 1.62, -0.95], [246, 247, 248], LAID);
            play(&mut r, &mut q, WALL + 0.049, 1.70, -1.42, [0.40, 0.50], [[40, 90, 170], [200, 60, 60]]);
            play(&mut r, &mut q, WALL + 0.049, 1.62, -0.42, [0.36, 0.44], [[46, 130, 90], [40, 44, 60]]);
            for _ in 0..15 {
                let (y, z) = (q.in_(1.10, 2.10), q.in_(1.45, 2.45));
                r.tilted([0.003, 0.045, 0.045], [WALL + 0.010, y, z], [q.in_(-9.0, 9.0), 0.0, 0.0], [[250, 222, 90], [255, 160, 170], [150, 220, 170], [150, 200, 250]][q.of(4)], LAID);
            }
            desk(&mut r, &mut g, 1, [206, 172, 126], [230, 228, 222]);
            chair(&mut r, [70, 120, 130], 0.17);
            plant(&mut r, &mut q, -1.55, 0.55, 1.15, [70, 140, 84], false);
            plant(&mut r, &mut q, 0.0, -2.35, 0.80, [84, 150, 90], false);
            for z in [1.55f32, 2.15] {
                r.block([0.20, 0.030, 0.20], [0.55, 0.40, z], [230, 160, 90], FLAT);
                for (a, b) in [(-0.16f32, -0.16f32), (-0.16, 0.16), (0.16, -0.16), (0.16, 0.16)] {
                    r.rod(0.011, 0.19, Vec3::Y, [0.55 + a, 0.19, z + b], [230, 228, 222], THIN);
                }
            }
            screen_on(&mut r, 0.18, -0.64, 26.0, [170, 214, 250]);
            paper(&mut r, &mut q, 5);
            for (z, c) in [(0.18f32, [236, 120, 90]), (-0.18, [110, 180, 170]), (0.66, [240, 200, 90])] {
                mug(&mut r, 0.20, z, c);
            }
        }
        // Screens from one wall to the other, and nothing else.
        2 => {
            for i in 0..5 {
                for j in 0..2 {
                    let (y, z) = (1.12 + j as f32 * 0.72, -2.0 + i as f32 * 1.0);
                    r.block([0.03, 0.34, 0.47], [WALL + 0.05, y, z], [14, 15, 22], FLAT);
                    r.block([0.002, 0.315, 0.445], [WALL + 0.084, y, z], [16, 34, 62], GLOW);
                    let x = WALL + 0.089;
                    match (i + j * 2) % 4 {
                        0 => for k in 0..9 {
                            let h = q.in_(0.03, 0.22);
                            r.block([0.002, h, 0.028], [x, y - 0.26 + h, z - 0.36 + k as f32 * 0.09], if h > 0.17 { [255, 176, 80] } else { [90, 190, 255] }, GLOW);
                        },
                        1 => {
                            let mut was = q.in_(-0.1, 0.1);
                            for k in 0..12 {
                                let now = (was + q.in_(-0.08, 0.09)).clamp(-0.2, 0.2);
                                let a = ((now - was) / 0.066f32).atan().to_degrees();
                                r.tilted([0.002, 0.005, 0.036 / a.to_radians().cos()], [x, y + (was + now) * 0.5, z + 0.36 - k as f32 * 0.066], [-a, 0.0, 0.0], [120, 255, 190], GLOW);
                                was = now;
                            }
                        }
                        2 => play(&mut r, &mut q, x, y, z, [0.30, 0.42], [[200, 226, 255], [255, 120, 120]]),
                        _ => for k in 0..7 {
                            let w = q.in_(0.10, 0.36);
                            r.block([0.002, 0.014, w * 0.5], [x, y + 0.24 - k as f32 * 0.075, z + 0.38 - w * 0.5], [130, 190, 240], GLOW);
                            r.block([0.002, 0.014, 0.030], [x, y + 0.24 - k as f32 * 0.075, z - 0.36], [240, 244, 255], GLOW);
                        },
                    }
                }
            }
            desk(&mut r, &mut g, 2, [74, 92, 122], [40, 44, 62]);
            chair(&mut r, [34, 36, 50], 0.22);
            screen_on(&mut r, 0.20, -0.66, 26.0, [110, 200, 255]);
            screen_on(&mut r, 0.20, 0.66, -26.0, [120, 255, 200]);
            for k in 0..2 {
                let z = 2.05 + k as f32 * 0.52;
                r.block([0.28, 0.95, 0.24], [WALL + 0.40, 0.95, z], [20, 21, 30], FLAT);
                for j in 0..12 {
                    r.block([0.004, 0.006, 0.17], [WALL + 0.684, 0.25 + j as f32 * 0.13, z], if q.is(70) { [90, 220, 170] } else { [250, 170, 80] }, GLOW);
                }
            }
        }
        // Nobody has ever put anything back.
        3 => {
            desk(&mut r, &mut g, 3, [150, 104, 74], [112, 74, 56]);
            chair(&mut r, [196, 84, 70], 0.19);
            // A sign that buzzes: a bolt.
            for (y, z, l, t) in [(2.24f32, -1.02f32, 0.19f32, 24.0f32), (2.06, -1.00, 0.12, 100.0), (1.86, -1.02, 0.20, 24.0)] {
                r.tilted([0.012, l, 0.014], [WALL + 0.05, y, z], [t, 0.0, 0.0], [255, 90, 170], GLOW);
            }
            for _ in 0..16 {
                let (y, z) = (q.in_(0.8, 2.6), q.in_(-2.7, 2.6));
                if (z - 0.98).abs() < 0.6 || (z + 1.0).abs() < 0.45 {
                    continue;
                }
                r.tilted([0.004, q.in_(0.10, 0.20), q.in_(0.07, 0.15)], [WALL + 0.012, y, z], [q.in_(-22.0, 22.0), 0.0, 0.0], [[236, 226, 200], [250, 200, 90], [110, 170, 190], [220, 110, 100]][q.of(4)], LAID);
            }
            for (x, z) in [(-0.05, 0.50), (0.14, 0.60), (0.02, -0.50), (-0.12, -0.60), (0.20, -0.44)] {
                let n = 4 + q.of(12);
                heap(&mut r, &mut q, [x, TOP, z], n, 2.0);
            }
            for _ in 0..34 {
                let (x, z) = (q.in_(-0.9, 2.2), q.in_(-2.2, 2.2));
                r.tilted([0.075, 0.002, 0.055], [x, 0.006, z], [0.0, q.in_(0.0, 180.0), 0.0], mix([244, 238, 222], [180, 170, 160], q.in_(0.0, 1.0)), LAID);
            }
            // Boxes something to eat came in.
            for k in 0..4 {
                r.tilted([0.14, 0.018, 0.14], [-1.35 + 0.01 * k as f32, 0.02 + 0.037 * k as f32, -1.7], [0.0, q.in_(-16.0, 16.0), 0.0], [206, 164, 112], FLAT);
            }
            r.tilted([0.16, 0.30, 0.24], [-1.55, 0.30, 1.95], [0.0, 12.0, 0.0], [178, 134, 92], FLAT);
            r.tilted([0.14, 0.14, 0.18], [-1.40, 0.74, 1.90], [0.0, -18.0, 0.0], [190, 146, 100], FLAT);
            // (A cup that has fallen over, and nobody has picked it up.)
            r.rod(0.055, 0.045, v(0.2, 0.2, 1.0).normalize(), [0.80, 0.055, 1.15], [232, 186, 80], THIN);
            r.rod(0.012, 0.05, v(0.2, 0.1, 1.0).normalize(), [0.78, 0.050, 1.06], [232, 186, 80], THIN);
            mug(&mut r, 0.24, 0.26, [240, 220, 110]);
            mug(&mut r, 0.18, -0.22, [110, 180, 220]);
        }
        // Wood, and everybody who has ever played for them.
        4 => {
            for i in 0..15 {
                let z = -2.94 + i as f32 * 0.42;
                r.block([0.010, 1.75, 0.012], [WALL + 0.010, 1.75, z], deep, FLAT);
            }
            r.block([0.022, 0.030, 3.0], [WALL + 0.020, 1.12, 0.0], mix(wall, [255; 3], 0.10), FLAT);
            r.laid(&[[-1.3, -1.7], [2.1, -1.7], [2.1, 1.7], [-1.3, 1.7]], 0.004, [120, 44, 42], LAID);
            r.laid(&[[-1.2, -1.6], [2.0, -1.6], [2.0, 1.6], [-1.2, 1.6]], 0.006, [132, 54, 48], LAID);
            for (y, z, h, w) in [(2.10, -0.55, 0.20, 0.27), (1.62, -0.42, 0.17, 0.22), (1.66, -1.02, 0.20, 0.16), (2.16, -1.20, 0.17, 0.22), (1.60, -1.52, 0.15, 0.20), (2.12, -1.82, 0.20, 0.26), (1.58, 2.02, 0.20, 0.26), (2.10, 2.02, 0.16, 0.21)] {
                framed(&mut r, &mut q, y, z, h, w, [70, 42, 30]);
            }
            // Cups on a long board.
            r.block([0.16, 0.42, 1.25], [WALL + 0.18, 0.42, -1.35], [92, 54, 36], FLAT);
            r.block([0.18, 0.018, 1.29], [WALL + 0.19, 0.855, -1.35], [132, 84, 54], FLAT);
            for k in 0..5 {
                let h = q.in_(0.20, 0.36);
                cup(&mut r, [WALL + 0.20, 0.873, -2.35 + k as f32 * 0.46], h, if k % 3 == 1 { [196, 200, 210] } else { [226, 176, 76] });
            }
            desk(&mut r, &mut g, 4, [128, 78, 48], [96, 54, 36]);
            chair(&mut r, [112, 44, 40], 0.26);
            // The green lamp.
            r.rod(0.050, 0.010, Vec3::Y, [0.02, TOP + 0.010, -0.56], [206, 164, 80], THIN);
            r.rod(0.009, 0.13, Vec3::Y, [0.02, TOP + 0.14, -0.56], [206, 164, 80], THIN);
            r.rod(0.055, 0.12, Vec3::Z, [0.02, TOP + 0.285, -0.56], [60, 140, 96], THIN);
            r.block([0.035, 0.004, 0.11], [0.02, TOP + 0.228, -0.56], [255, 232, 180], GLOW);
            paper(&mut r, &mut q, 4);
            ball(&mut r, [0.16, TOP, 0.62]);
        }
        // High over the town, at night.
        5 => {
            for i in 0..5 {
                let z = -2.75 + i as f32 * 1.375;
                r.block([0.05, 1.75, 0.035], [WALL, 1.75, z], [18, 18, 26], FLAT);
            }
            r.block([0.05, 0.05, 3.0], [WALL, 0.05, 0.0], [18, 18, 26], FLAT);
            r.block([0.05, 0.22, 3.0], [WALL, 3.28, 0.0], [18, 18, 26], FLAT);
            // (The town: towers with lights in them, the nearer ones the darker.)
            r.block([0.05, 4.0, 9.0], [WALL - 7.0, 2.0, 0.0], [18, 24, 52], GLOW);
            for k in 0..22 {
                let (x, w) = (WALL - 2.4 - q.in_(0.0, 3.6), q.in_(0.22, 0.52));
                let (z, h) = (-5.2 + k as f32 * 0.5 + q.in_(-0.1, 0.1), q.in_(0.5, 1.9));
                let c = mix([12, 13, 24], [24, 28, 54], (WALL - 2.4 - x) / 3.6);
                r.block([0.20, 2.0 + h, w * 0.5], [x, h - 2.0, z], c, LAID);
                let (cols, rows) = ((w / 0.09) as i32, (h * 2.0 / 0.13) as i32);
                for i in 0..cols {
                    for j in 0..rows {
                        if q.is(34) {
                            r.block([0.004, 0.022, 0.014], [x + 0.205, 2.0 * h - 0.1 - j as f32 * 0.13, z - w * 0.5 + 0.05 + i as f32 * 0.09], [[255, 214, 140], [255, 236, 200], [150, 190, 255]][q.of(3)], GLOW);
                        }
                    }
                }
            }
            r.block([0.03, 1.10, 0.62], [WALL + 0.10, 1.70, 1.92], [22, 22, 31], FLAT);
            desk(&mut r, &mut g, 5, [30, 30, 38], [20, 20, 27]);
            g.block([0.004, 0.006, 0.60], [0.302, 0.20, 0.0], LAMP, GLOW);
            chair(&mut r, [24, 24, 31], 0.31);
            r.laid(&[[0.0, -1.9], [2.6, -1.9], [2.6, 1.9], [0.0, 1.9]], 0.003, mix(floor, [255; 3], 0.04), LAID);
            arm_lamp(&mut r, -0.24, 0.70, [200, 170, 96]);
            // One thing on a column: whatever that is, it was expensive.
            r.block([0.15, 0.50, 0.15], [-1.35, 0.50, -1.95], [36, 36, 46], FLAT);
            for k in 0..5 {
                let a = 24.0 * k as f32;
                r.tilted([0.085, 0.030, 0.085], [-1.35, 1.05 + k as f32 * 0.066, -1.95], [0.0, a, 0.0], [206, 170, 92], FLAT);
            }
            r.block([0.10, 0.004, 0.07], [0.02, TOP + 0.004, -0.50], [20, 20, 26], FLAT);
        }
        // Where they had room for them.
        6 => {
            for (x, z) in [(WALL + 0.28, -1.05), (WALL + 0.28, -2.15)] {
                for j in 0..5 {
                    r.block([0.22, 0.014, 0.50], [x, 0.12 + j as f32 * 0.52, z], [120, 124, 130], FLAT);
                    let mut a = -0.42f32;
                    while a < 0.36 {
                        let w = q.in_(0.07, 0.16);
                        let (h, c) = (q.in_(0.09, 0.19), [[184, 142, 98], [166, 126, 86], [120, 134, 140], [196, 180, 150]][q.of(4)]);
                        if q.is(86) {
                            r.block([q.in_(0.12, 0.18), h, w], [x, 0.134 + j as f32 * 0.52 + h, z + a + w], c, FLAT);
                            r.block([0.004, 0.018, w * 0.5], [x + 0.186, 0.134 + j as f32 * 0.52 + h, z + a + w], [240, 236, 224], LAID);
                        }
                        a += 2.0 * w + 0.03;
                    }
                }
                for (dx, dz) in [(0.21f32, 0.49f32), (0.21, -0.49)] {
                    r.block([0.014, 1.16, 0.014], [x + dx, 1.16, z + dz], [96, 100, 108], FLAT);
                }
            }
            // A bulb on a wire, and a mop.
            r.rod(0.006, 0.55, Vec3::Y, [0.15, 2.72, 0.10], INK, THIN);
            r.rod(0.035, 0.04, Vec3::Y, [0.15, 2.13, 0.10], [255, 226, 160], GLOW);
            r.rod(0.012, 0.70, v(-0.2, 1.0, 0.05).normalize(), [WALL + 0.30, 0.78, 2.35], [180, 140, 90], THIN);
            r.rod(0.075, 0.06, Vec3::Y, [WALL + 0.44, 0.07, 2.32], [200, 196, 184], THIN);
            r.rod(0.14, 0.14, Vec3::Y, [WALL + 0.70, 0.14, 2.45], [70, 110, 170], THIN);
            desk(&mut r, &mut g, 6, [176, 170, 154], [120, 122, 128]);
            chair(&mut r, [132, 104, 70], 0.15);
            // All the books about how it is done.
            let mut y = TOP;
            for _ in 0..7 {
                let h = q.in_(0.010, 0.020);
                r.tilted([0.055, h, 0.080], [0.02, y + h, 0.58], [0.0, q.in_(-16.0, 16.0), 0.0], [[190, 70, 60], [70, 110, 170], [224, 180, 80], [80, 140, 100], [230, 226, 214]][q.of(5)], FLAT);
                y += 2.0 * h;
            }
            plant(&mut r, &mut q, 0.55, 1.75, 0.70, [150, 140, 70], true);
            mug(&mut r, 0.16, -0.40, [236, 232, 220]);
            mug(&mut r, 0.10, -0.52, [236, 232, 220]);
            heap(&mut r, &mut q, [-0.02, TOP, -0.62], 9, 1.2);
        }
        // Where last week is looked at once more.
        _ => {
            // (What is thrown on the wall: a field from above.)
            r.block([0.02, 0.66, 1.10], [WALL + 0.02, 1.76, -0.55], [20, 20, 24], FLAT);
            r.block([0.004, 0.63, 1.07], [WALL + 0.042, 1.76, -0.55], [104, 150, 112], GLOW);
            for k in 0..11 {
                r.block([0.002, 0.63, 0.005], [WALL + 0.047, 1.76, -1.55 + k as f32 * 0.2], [206, 226, 210], GLOW);
            }
            for k in 0..22 {
                let own = k % 2 == 0;
                let z = -0.55 + if own { q.in_(0.02, 0.42) } else { q.in_(-0.55, -0.02) };
                r.block([0.002, 0.018, 0.018], [WALL + 0.052, 1.76 + q.in_(-0.52, 0.52), z], if own { [250, 246, 236] } else { [240, 110, 90] }, GLOW);
            }
            r.block([0.10, 0.06, 0.14], [1.02, 2.62, -0.55], [36, 37, 46], FLAT);
            r.rod(0.032, 0.03, Vec3::X, [0.90, 2.62, -0.55], [230, 240, 255], GLOW);
            r.rod(0.012, 0.35, Vec3::Y, [1.05, 3.02, -0.55], INK, THIN);
            // A board, and shelves of what has been filmed.
            r.block([0.02, 0.42, 0.62], [WALL + 0.02, 0.98 + 0.0, 1.95], [98, 70, 48], FLAT);
            r.block([0.004, 0.39, 0.59], [WALL + 0.042, 0.98, 1.95], [36, 54, 46], LAID);
            play(&mut r, &mut q, WALL + 0.048, 0.98, 1.95, [0.36, 0.52], [[226, 230, 222], [240, 200, 110]]);
            r.block([0.15, 0.40, 1.05], [WALL + 0.17, 0.40, -0.62], [62, 58, 62], FLAT);
            for j in 0..2 {
                r.block([0.006, 0.150, 0.99], [WALL + 0.322, 0.22 + j as f32 * 0.37, -0.62], [24, 24, 30], LAID);
                for k in 0..30 {
                    if q.is(88) {
                        let h = q.in_(0.115, 0.135);
                        r.block([0.014, h, 0.013], [WALL + 0.336, 0.075 + j as f32 * 0.37 + h, -1.58 + k as f32 * 0.0655], [[196, 192, 184], [120, 130, 150], [170, 80, 70], [90, 120, 100]][q.of(4)], FLAT);
                    }
                }
            }
            desk(&mut r, &mut g, 7, [96, 90, 92], [66, 64, 72]);
            chair(&mut r, [52, 56, 70], 0.20);
            arm_lamp(&mut r, -0.24, 0.70, [70, 74, 88]);
            paper(&mut r, &mut q, 7);
            for k in 0..3 {
                r.rod(0.060, 0.009, Vec3::Y, [0.06, TOP + 0.010 + 0.020 * k as f32, -0.56], [60 + 20 * k as u8, 62, 72], THIN);
            }
        }
    }
    let (s, r) = both(r, g);
    (s, r.model(None))
}

/// The camp: a table under a roof of cloth at the edge of the field.
fn camp(r: &mut Clay, g: &mut Clay, q: &mut Dice, night: bool) {
    let turf: Rgb = if night { [40, 74, 50] } else { [84, 122, 70] };
    r.laid(&[[-16.0, -16.0], [7.0, -16.0], [7.0, 16.0], [-16.0, 16.0]], 0.0, turf, LAID);
    // (Mown in stripes, with lines on it.)
    for i in 0..8 {
        let x = -3.2 - i as f32 * 1.6;
        if i % 2 == 0 {
            r.laid(&[[x, -16.0], [x + 1.6, -16.0], [x + 1.6, 16.0], [x, 16.0]], 0.002, mix(turf, [255; 3], 0.08), LAID);
        }
        r.laid(&[[x, -16.0], [x + 0.07, -16.0], [x + 0.07, 16.0], [x, 16.0]], 0.004, [232, 236, 226], LAID);
    }
    // The roof on its poles.
    for (x, z) in [(-1.55f32, 1.95f32), (-1.55, -1.95), (0.95, 2.35), (0.95, -2.35)] {
        r.rod(0.022, 1.28, Vec3::Y, [x, 1.28, z], [206, 208, 214], THIN);
    }
    for s in [1.0f32, -1.0] {
        g.tilted([0.86, 0.010, 1.86], [-0.10 + s * 0.80, 2.72, 0.0], [0.0, 0.0, -s * 19.0], mix(LAMP, [0; 3], 0.12), FLAT);
    }
    for z in [1.80f32, -1.80] {
        g.block([1.55, 0.07, 0.006], [-0.10, 2.42, z], mix(LAMP, [0; 3], 0.20), FLAT);
    }
    g.block([0.006, 0.08, 1.80], [-1.62, 2.40, 0.0], mix(LAMP, [0; 3], 0.20), FLAT);
    // A board to draw on, on legs.
    r.block([0.018, 0.40, 0.60], [-1.66, 1.42, -0.72], [150, 152, 160], FLAT);
    r.block([0.006, 0.37, 0.57], [-1.638, 1.42, -0.72], [246, 247, 248], LAID);
    play(r, q, -1.628, 1.42, -0.72, [0.34, 0.50], [[40, 60, 110], [210, 60, 50]]);
    for z in [-1.20f32, -0.24] {
        r.rod(0.014, 0.52, v(0.10, 1.0, 0.0).normalize(), [-1.70, 0.51, z], [120, 122, 132], THIN);
    }
    desk(r, g, CAMP, [228, 226, 218], [120, 124, 134]);
    // (A chair that folds.)
    let x = SEAT.x - 0.02;
    r.block([0.20, 0.014, 0.22], [x, 0.41, 0.0], [44, 60, 96], FLAT);
    r.block([0.012, 0.16, 0.22], [x - 0.21, 0.70, 0.0], [44, 60, 96], FLAT);
    for z in [-0.22f32, 0.22] {
        r.rod(0.010, 0.28, v(1.0, 1.05, 0.0).normalize(), [x, 0.21, z], [170, 172, 180], THIN);
        r.rod(0.010, 0.28, v(-1.0, 1.05, 0.0).normalize(), [x, 0.21, z], [170, 172, 180], THIN);
        r.rod(0.010, 0.22, Vec3::Y, [x - 0.21, 0.64, z], [170, 172, 180], THIN);
    }
    // Something to drink, helmets, a ball, a radio.
    r.rod(0.15, 0.20, Vec3::Y, [-0.95, 0.72, 1.40], [236, 128, 50], THIN);
    r.rod(0.155, 0.025, Vec3::Y, [-0.95, 0.94, 1.40], [240, 240, 236], THIN);
    r.block([0.24, 0.26, 0.24], [-0.95, 0.26, 1.40], [196, 200, 206], FLAT);
    ball(r, [0.12, TOP, 0.58]);
    heap(r, q, [-0.02, TOP, -0.52], 5, 1.0);
    r.block([0.018, 0.060, 0.026], [0.16, TOP + 0.060, -0.30], INK, FLAT);
    r.rod(0.004, 0.045, Vec3::Y, [0.16, TOP + 0.16, -0.31], INK, THIN);
    // Cones, and pads to run into.
    for k in 0..9 {
        let (x, z) = (-3.0 - (k % 3) as f32 * 1.1, 2.0 + (k / 3) as f32 * 0.9 - 0.2 * k as f32);
        r.rod(0.09, 0.012, Vec3::Y, [x, 0.014, z], [240, 116, 40], THIN);
        r.rod(0.055, 0.05, Vec3::Y, [x, 0.07, z], [240, 116, 40], THIN);
        r.rod(0.028, 0.05, Vec3::Y, [x, 0.16, z], [250, 240, 230], THIN);
    }
    for k in 0..5 {
        let z = -5.2 + k as f32 * 1.0;
        r.block([0.55, 0.06, 0.10], [-5.0, 0.08, z], [70, 74, 86], FLAT);
        r.rod(0.03, 0.40, v(-0.4, 1.0, 0.0).normalize(), [-4.9, 0.50, z], [120, 124, 136], THIN);
        g.tilted([0.13, 0.46, 0.24], [-4.62, 0.86, z], [0.0, 0.0, 14.0], mix(LAMP, [0; 3], 0.10), FLAT);
    }
    r.block([0.06, 0.05, 2.5], [-5.4, 0.14, -3.2], [70, 74, 86], FLAT);
    // The goal at the far end, a fence, trees behind it.
    r.rod(0.07, 0.75, Vec3::Y, [-13.0, 0.75, 1.2], [236, 206, 70], THIN);
    r.rod(0.05, 1.6, Vec3::Z, [-13.0, 1.5, 1.2], [236, 206, 70], THIN);
    for z in [-0.4f32, 2.8] {
        r.rod(0.045, 1.6, Vec3::Y, [-13.0, 3.1, z], [236, 206, 70], THIN);
    }
    let far: Rgb = if night { [18, 28, 32] } else { [84, 122, 86] };
    for k in 0..26 {
        let (z, h) = (-15.0 + k as f32 * 1.2 + q.in_(-0.3, 0.3), q.in_(1.4, 2.9));
        r.rod(q.in_(0.7, 1.1), h * 0.5, Vec3::Y, [-15.4 + q.in_(-0.5, 0.5), h * 0.5, z], mix(far, [0; 3], q.in_(0.0, 0.22)), THIN);
    }
    for k in 0..24 {
        r.rod(0.018, 0.55, Vec3::Y, [-14.2, 0.55, -14.0 + k as f32 * 1.2], [120, 126, 132], THIN);
    }
    for y in [0.5f32, 1.08] {
        r.rod(0.012, 14.0, Vec3::Z, [-14.2, y, 0.0], [120, 126, 132], THIN);
    }
    if night {
        for z in [-6.5f32, 6.0] {
            r.rod(0.09, 3.4, Vec3::Y, [-12.0, 3.4, z], [60, 64, 76], THIN);
            r.block([0.06, 0.42, 0.85], [-11.9, 6.9, z], [60, 64, 76], FLAT);
            for i in 0..8 {
                r.block([0.01, 0.13, 0.15], [-11.83, 6.72 + 0.36 * (i / 4) as f32, z - 0.6 + 0.4 * (i % 4) as f32], [255, 250, 234], GLOW);
            }
        }
        arm_lamp(r, -0.24, 0.70, [60, 64, 76]);
    } else {
        // Clouds, as flat as everything else.
        for (y, z, w) in [(6.4f32, -5.5f32, 2.3f32), (7.4, 3.6, 2.9), (5.6, 9.0, 1.8), (8.0, -12.0, 2.2)] {
            for (dz, dy, k) in [(0.0f32, 0.0f32, 1.0f32), (0.6, 0.22, 0.6), (-0.55, 0.14, 0.7)] {
                r.block([0.02, 0.30 * k, w * k * 0.6], [-15.9, y + dy, z + dz * w], [244, 248, 252], GLOW);
            }
        }
    }
}

// ---- What lies on it, and what they hold ----
/// What lies on the desk on that day, and what they hold: which triangles are what.
#[derive(Clone, Copy, Default)]
pub struct Things {
    pub sheet: [u32; 2],
    pub pen: [u32; 2],
    /// Their name, stroke after stroke.
    pub ink: [u32; 2],
    pub board: [u32; 2],
    pub mug: [u32; 2],
}
/// The strokes of a name: where the pen is along it (0 to 1), on the sheet, and whether it writes there.
pub fn stroke(u: f32) -> (Vec3, bool) {
    let u = u.clamp(0.0, 1.0);
    let a = u * 46.0;
    let grow = 1.0 - 0.55 * u;
    // (Loops that get flatter towards the end, and a long line under it.)
    if u < 0.86 {
        let w = u / 0.86;
        (v(0.004 + 0.013 * grow * a.sin() + 0.005 * (a * 0.43).sin(), 0.0, 0.060 - 0.118 * w + 0.007 * a.cos()), true)
    } else {
        let w = (u - 0.86) / 0.14;
        (v(-0.020 - 0.003 * (w * 3.0).sin(), 0.0, -0.062 + 0.132 * w), w > 0.04)
    }
}
pub const STROKES: usize = 260;
/// Where the sheet lies, and where on it one signs.
pub const SHEET: Vec3 = Vec3::new(-0.145, TOP, 0.055);
pub const LINE: Vec3 = Vec3::new(-0.050, 0.0032, 0.0);

pub fn things() -> (Model, Things) {
    let (mut r, mut t) = (Clay::default(), Things::default());
    let mut part = |of: &mut [u32; 2], make: &mut dyn FnMut(&mut Clay)| {
        let first = r.len();
        make(&mut r);
        *of = [first, r.len() - first];
    };
    let put = |r: &mut Clay, half: [f32; 3], at: [f32; 3], c: Rgb| r.block(half, at, c, LAID);
    part(&mut t.sheet, &mut |r| {
        put(r, [0.115, 0.0012, 0.085], [0.0, 0.0012, 0.0], [250, 248, 240]);
        put(r, [0.010, 0.0004, 0.050], [0.092, 0.0026, 0.0], [40, 42, 54]);
        for k in 0..9 {
            let w = [0.070, 0.066, 0.070, 0.040, 0.070, 0.068, 0.062, 0.070, 0.030][k];
            put(r, [0.0016, 0.0003, w], [0.066 - 0.0095 * k as f32, 0.0026, 0.070 - w], [150, 152, 162]);
        }
        put(r, [0.0008, 0.0003, 0.066], [LINE.x - 0.022, 0.0026, 0.0], [60, 62, 74]);
    });
    part(&mut t.pen, &mut |r| {
        // (Its point at the middle, the rest along +y.)
        r.rod(0.0022, 0.0080, Vec3::Y, [0.0, 0.0080, 0.0], [40, 40, 48], THIN);
        r.rod(0.0062, 0.0605, Vec3::Y, [0.0, 0.0745, 0.0], [28, 30, 44], THIN);
        r.rod(0.0070, 0.0025, Vec3::Y, [0.0, 0.0875, 0.0], [230, 190, 90], THIN);
    });
    part(&mut t.ink, &mut |r| {
        for k in 0..STROKES {
            let ((a, on), (b, _)) = (stroke(k as f32 / STROKES as f32), stroke((k + 1) as f32 / STROKES as f32));
            // (Each as many triangles as the next, so that it can be shown up to any of them.)
            let (a, b) = if on { (a, b) } else { (a, a + v(1e-5, 0.0, 0.0)) };
            let side = (b - a).cross(Vec3::Y).normalize_or(Vec3::Z) * 0.0013;
            let mut q = Raw { at: vec![a - side, b - side, b + side, a + side], tri: vec![([0, 1, 2], [[24, 32, 92]; 3]), ([0, 2, 3], [[24, 32, 92]; 3])], uv: vec![] };
            turn_to(&mut q, Vec3::Y);
            r.add(&q, LAID);
        }
    });
    part(&mut t.board, &mut |r| {
        // (Its middle; what is on it looks at whoever holds it.)
        put(r, [0.006, 0.120, 0.088], [0.0, 0.0, 0.0], [112, 78, 52]);
        put(r, [0.0015, 0.106, 0.078], [-0.0076, -0.006, 0.0], [250, 248, 240]);
        put(r, [0.006, 0.012, 0.026], [-0.008, 0.110, 0.0], [170, 172, 182]);
        for k in 0..8 {
            put(r, [0.0004, 0.002, 0.060 - 0.004 * (k % 3) as f32], [-0.0094, 0.070 - 0.019 * k as f32, 0.0], [130, 134, 150]);
        }
    });
    part(&mut t.mug, &mut |r| {
        r.rod(0.031, 0.0360, Vec3::Y, [0.0, 0.0000, 0.0], [240, 236, 226], THIN);
        r.rod(0.026, 0.0008, Vec3::Y, [0.0, 0.0362, 0.0], [58, 36, 26], THIN);
    });
    (r.model(None), t)
}

/// The club's sign, for a wall.
pub fn plate(club: usize, c: Rgb) -> Model {
    let n = 384usize;
    let (_, _, sign) = crate::unit::sign(club, n * 86 / 100);
    let k = n * 86 / 100;
    let mut px: Vec<u8> = (0..n * n).flat_map(|i| { let (x, y) = (i % n, i / n); let e = x.min(y).min(n - 1 - x).min(n - 1 - y); let q = if e < 9 { mix(c, [255; 3], 0.55) } else { mix(c, [0; 3], 0.25) }; [q[0], q[1], q[2], 255] }).collect();
    let off = (n - k) / 2;
    for (i, p) in sign.chunks_exact(4).enumerate().filter(|x| x.1[3] > 0) {
        let at = ((off + i / k) * n + off + i % k) * 4;
        let q = mix([px[at], px[at + 1], px[at + 2]], [p[0], p[1], p[2]], p[3] as f32 / 255.0);
        px[at..at + 3].copy_from_slice(&q);
    }
    let mut r = Clay::default();
    r.sign(Vec3::ZERO, [0.40, 0.40], [0.0, 0.0, 1.0, 1.0], 0.0);
    r.model(Some((n as u32, n as u32, px)))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::league::staff::OFFICES;

    /// Every office can be made, whoever's it is; there is room for whoever sits there and whoever stands before the desk.
    #[test]
    fn every_office_can_be_made() {
        for kind in 0..OFFICES.len() {
            for seed in 0..4 {
                let (s, m) = office(kind, seed);
                assert!(!m.idx.is_empty() && m.idx.iter().all(|i| (*i as usize) < m.points.len()));
                assert_eq!((s.lamps[0] + s.lamps[1]) as usize, m.idx.len());
                let inside = |lo: Vec3, hi: Vec3| m.points.iter().filter(|p| { let p = Vec3::from(p.pos); p.cmpgt(lo).all() && p.cmplt(hi).all() }).count();
                assert_eq!(inside(v(DESK[0] + 0.02, 0.05, -0.5), v(1.0, 1.7, 0.5)), 0, "{}: something is in the way before the desk", OFFICES[kind]);
                assert_eq!(inside(v(SEAT.x - 0.12, 0.50, -0.25), v(-DESK[0] - 0.02, 1.7, 0.25)), 0, "{}: or behind it", OFFICES[kind]);
                // (Where they write, nothing lies.)
                assert_eq!(inside(v(-0.30, TOP + 0.002, -0.24), v(0.06, TOP + 0.4, 0.24)), 0, "{}: or on the desk", OFFICES[kind]);
            }
        }
    }
}
