//! Where a channel makes its show: four studios, each in the colours of whoever it belongs to, with a desk for two and a
//! screen behind it; what that screen can show; and the wall people are asked things in front of. Models for
//! [`russet_render::inset`]. +x is towards whoever looks, y up, left on the screen +z.

use crate::canvas::lettering;
use crate::clay::{Clay, Rgb, mix};
use crate::decor::{FLAT, GLOW, LAID, THIN};
use crate::league::channels::Channel;
use crate::offices::{Light, TOP};
use crate::sets::Dice;
use crate::stage::CLUBS;
use glam::Vec3;
use russet_render::inset::Model;

const fn v(x: f32, y: f32, z: f32) -> Vec3 {
    Vec3::new(x, y, z)
}
const INK: Rgb = [20, 20, 28];
const PALE: Rgb = [250, 248, 240];

/// Half as deep and wide as the desk is, and where the two of them sit behind it.
pub const DESK: [f32; 2] = [0.34, 1.50];
pub const SEATS: [Vec3; 2] = [v(-0.58, 0.0, 0.66), v(-0.58, 0.0, -0.66)];
/// The screen behind them: its middle, and half as wide and high.
pub const SCREEN: Vec3 = v(-2.70, 1.98, 0.0);
pub const HALF: [f32; 2] = [2.45, 1.16];
/// The wall somebody is asked things before.
pub const WALL: f32 = -0.80;

/// The darkest colour of a channel: what its studio is painted in.
pub fn deep(c: &Channel) -> Rgb {
    c.inks()[3]
}

// ---- The studios ----
/// A studio of this kind ([`crate::league::channels::STUDIOS`]) in these colours.
pub fn studio(kind: usize, c: &Channel) -> Model {
    let [a, b] = c.colors;
    let deep = deep(c);
    let mut r = Clay::default();
    let mut q = Dice(71 + kind as u64);
    let lit = |c: Rgb| mix(c, [255; 3], 0.12);
    let [d, w] = DESK;
    // Two chairs.
    for s in SEATS {
        let x = s.x - 0.02;
        r.block([0.19, 0.030, 0.20], [x, 0.385, s.z], [42, 43, 54], FLAT);
        r.rod(0.022, 0.17, Vec3::Y, [x, 0.20, s.z], [110, 112, 126], THIN);
        r.rod(0.19, 0.012, Vec3::Y, [x, 0.018, s.z], [60, 61, 74], THIN);
        r.tilted([0.025, 0.26, 0.19], [x - 0.20, 0.72, s.z], [0.0, 0.0, 6.0], mix([42, 43, 54], a, 0.30), FLAT);
    }
    // What holds the screen.
    let frame = |r: &mut Clay, c: Rgb| {
        r.block([0.06, HALF[1] + 0.06, HALF[0] + 0.06], [SCREEN.x - 0.075, SCREEN.y, 0.0], c, FLAT);
    };
    match kind % 4 {
        0 => {
            let wall = mix(deep, [70, 76, 96], 0.45);
            r.laid(&[[-3.6, -9.0], [11.0, -9.0], [11.0, 9.0], [-3.6, 9.0]], 0.0, mix(deep, [52, 55, 70], 0.6), LAID);
            r.laid(&[[-1.5, -2.3], [1.3, -2.3], [1.3, 2.3], [-1.5, 2.3]], 0.006, mix(deep, a, 0.16), LAID);
            for (x0, z0, x1, z1) in [(1.29, -2.3, 1.33, 2.3), (-1.5, 2.29, 1.33, 2.33), (-1.5, -2.33, 1.33, -2.29)] {
                r.laid(&[[x0, z0], [x1, z0], [x1, z1], [x0, z1]], 0.010, lit(b), GLOW);
            }
            frame(&mut r, INK);
            for i in -8..9 {
                let z = i as f32 * 1.02;
                let t = mix(wall, if i % 2 == 0 { [0; 3] } else { [255; 3] }, 0.07);
                r.block([0.06, 2.2, 0.49], [-3.05, 2.2, z], t, FLAT);
                if z.abs() > 2.7 {
                    r.block([0.012, 1.7, 0.018], [-2.975, 2.1, z + 0.51 * z.signum()], lit(if i % 2 == 0 { a } else { b }), GLOW);
                }
            }
            r.block([0.02, 0.025, 8.0], [-2.96, 3.55, 0.0], lit(a), GLOW);
            // The desk: a body with a light along its foot, a broad top, and wings that come forward.
            r.block([d - 0.05, TOP * 0.5 - 0.03, w - 0.06], [-0.02, TOP * 0.5 - 0.02, 0.0], mix(deep, [58, 62, 80], 0.6), FLAT);
            r.block([d, 0.022, w], [0.0, TOP - 0.022, 0.0], [224, 226, 232], FLAT);
            r.block([0.008, 0.16, w - 0.10], [d - 0.060, 0.36, 0.0], mix(a, INK, 0.30), FLAT);
            r.block([0.008, 0.012, w - 0.04], [d + 0.001, TOP - 0.056, 0.0], lit(b), GLOW);
            r.block([0.008, 0.012, w - 0.10], [d - 0.045, 0.050, 0.0], lit(a), GLOW);
            for s in [1.0f32, -1.0] {
                r.tilted([0.26, 0.022, 0.34], [0.16, TOP - 0.022, s * (w + 0.22)], [0.0, s * 24.0, 0.0], [224, 226, 232], FLAT);
                r.tilted([0.21, TOP * 0.5 - 0.03, 0.30], [0.14, TOP * 0.5 - 0.02, s * (w + 0.20)], [0.0, s * 24.0, 0.0], mix(deep, [58, 62, 80], 0.6), FLAT);
            }
        }
        1 => {
            let night = mix(deep, [10, 9, 16], 0.55);
            r.laid(&[[-3.6, -9.0], [11.0, -9.0], [11.0, 9.0], [-3.6, 9.0]], 0.0, mix(night, [34, 32, 46], 0.5), LAID);
            for i in 0..7 {
                let z = -4.2 + 1.4 * i as f32;
                r.laid(&[[-2.9, z - 0.012], [5.0, z - 0.012], [5.0, z + 0.012], [-2.9, z + 0.012]], 0.006, mix(if i % 2 == 0 { a } else { b }, night, 0.35), GLOW);
            }
            r.block([0.06, 2.6, 9.0], [-3.25, 2.6, 0.0], night, FLAT);
            frame(&mut r, [12, 12, 18]);
            // (Tubes: round the screen, and across the wall in every direction.)
            let tube = |r: &mut Clay, y: f32, z: f32, half: f32, turn: f32, c: Rgb| {
                r.tilted([0.020, half, 0.020], [-3.10, y, z], [turn, 0.0, 0.0], lit(c), GLOW);
            };
            for s in [1.0f32, -1.0] {
                tube(&mut r, SCREEN.y, s * (HALF[0] + 0.16), HALF[1] + 0.05, 0.0, a);
                for (k, (y, z, half, turn)) in [(3.2, 3.5, 0.8, 38.0), (2.2, 3.9, 1.0, -30.0), (1.1, 3.6, 0.7, 52.0), (3.5, 4.9, 0.9, -46.0), (1.9, 5.2, 1.1, 24.0), (0.9, 5.0, 0.6, -60.0), (2.8, 6.3, 1.2, 40.0)].into_iter().enumerate() {
                    tube(&mut r, y, s * z, half, s * turn, if k % 2 == 0 { b } else { a });
                }
            }
            for y in [SCREEN.y + HALF[1] + 0.12, SCREEN.y - HALF[1] - 0.12] {
                r.block([0.020, 0.020, HALF[0] + 0.18], [-3.10, y, 0.0], lit(a), GLOW);
            }
            // The desk: dark glass, with lines of light round it that lean.
            r.block([d - 0.02, TOP * 0.5 - 0.02, w], [0.0, TOP * 0.5 - 0.02, 0.0], mix(night, [28, 28, 40], 0.6), FLAT);
            r.block([d + 0.02, 0.016, w + 0.03], [0.0, TOP - 0.016, 0.0], [30, 30, 42], FLAT);
            for k in 0..9 {
                let z = -w + 0.17 + k as f32 * (2.0 * w - 0.34) / 8.0;
                r.tilted([0.006, 0.27, 0.014], [d - 0.012, 0.33, z], [24.0, 0.0, 0.0], lit(if k % 2 == 0 { a } else { b }), GLOW);
            }
            r.block([0.006, 0.010, w + 0.03], [d + 0.022, TOP - 0.016, 0.0], lit(b), GLOW);
        }
        2 => {
            r.laid(&[[-3.6, -9.0], [11.0, -9.0], [11.0, 9.0], [-3.6, 9.0]], 0.0, [74, 72, 72], LAID);
            for _ in 0..26 {
                let (x, z, s) = (q.in_(-2.6, 5.0), q.in_(-5.0, 5.0), q.in_(0.1, 0.5));
                r.stain(x, z, s, 0.004, mix([74, 72, 72], [30, 28, 28], q.in_(0.2, 0.6)));
            }
            // Bricks, a few of them painted.
            r.block([0.05, 2.4, 9.0], [-3.25, 2.4, 0.0], [70, 54, 48], FLAT);
            for y in 0..22 {
                for z in -19..20 {
                    let (yy, zz) = (0.11 + y as f32 * 0.215, z as f32 * 0.43 + 0.215 * (y % 2) as f32);
                    let c = mix([128, 72, 56], [84, 50, 44], q.in_(0.0, 1.0));
                    let c = if zz.abs() > 2.9 && q.is(22) { mix(c, if q.is(50) { a } else { b }, 0.55) } else { c };
                    r.block([0.02, 0.095, 0.200], [-3.19, yy, zz], c, LAID);
                }
            }
            frame(&mut r, [52, 53, 58]);
            // Steel: posts, a beam, and a scaffold the screen hangs from.
            for s in [1.0f32, -1.0] {
                for (x, z) in [(-2.75f32, 2.72f32), (-2.75, 5.4)] {
                    r.block([0.10, 2.3, 0.025], [x, 2.3, s * z - 0.06], [98, 100, 106], FLAT);
                    r.block([0.10, 2.3, 0.025], [x, 2.3, s * z + 0.06], [98, 100, 106], FLAT);
                    r.block([0.020, 2.3, 0.05], [x, 2.3, s * z], [80, 82, 88], FLAT);
                }
                // (Barrels and crates.)
                for (k, (x, z, y)) in [(-2.2f32, 3.5f32, 0.0f32), (-1.7, 4.1, 0.0), (-2.3, 4.5, 0.0), (-2.25, 3.9, 0.74)].into_iter().enumerate() {
                    if k < 3 {
                        r.rod(0.27, 0.37, Vec3::Y, [x, y + 0.37, s * z], [a, [70, 72, 78], b][k], THIN);
                        for yy in [0.12, 0.37, 0.62] {
                            r.rod(0.28, 0.012, Vec3::Y, [x, y + yy, s * z], [50, 50, 56], THIN);
                        }
                    } else {
                        r.tilted([0.24, 0.18, 0.28], [x, y + 0.18, s * z], [0.0, 14.0, 0.0], [150, 112, 72], FLAT);
                    }
                }
            }
            r.block([0.10, 0.12, 8.0], [-2.75, 3.95, 0.0], [98, 100, 106], FLAT);
            r.rod(0.06, 8.0, Vec3::Z, [-2.95, 4.35, 0.0], mix(a, INK, 0.3), THIN);
            for (x, z) in [(-1.3f32, 2.4f32), (-1.3, -2.4), (-1.5, 0.0)] {
                r.rod(0.008, 0.6, Vec3::Y, [x, 4.2, z], INK, THIN);
                r.rod(0.15, 0.06, Vec3::Y, [x, 3.58, z], [60, 62, 66], THIN);
                r.rod(0.075, 0.020, Vec3::Y, [x, 3.515, z], [255, 226, 170], GLOW);
            }
            // The desk: planks on three barrels.
            for z in [-1.12f32, 0.0, 1.12] {
                r.rod(0.25, TOP * 0.5 - 0.03, Vec3::Y, [0.0, TOP * 0.5 - 0.03, z], if z == 0.0 { mix(b, INK, 0.1) } else { mix(a, INK, 0.1) }, THIN);
                for y in [0.10, 0.32, 0.54] {
                    r.rod(0.26, 0.011, Vec3::Y, [0.0, y, z], [48, 48, 54], THIN);
                }
            }
            for k in 0..4 {
                let c = mix([168, 126, 82], [122, 88, 58], q.in_(0.0, 1.0));
                r.block([d * 0.25 - 0.006, 0.022, w + q.in_(-0.04, 0.05)], [-d + d * 0.25 + k as f32 * d * 0.5, TOP - 0.022, 0.0], c, FLAT);
            }
        }
        _ => {
            r.laid(&[[-3.8, -9.0], [11.0, -9.0], [11.0, 9.0], [-3.8, 9.0]], 0.0, [66, 68, 78], LAID);
            for i in 0..16 {
                let z = -7.5 + i as f32;
                r.laid(&[[-3.8, z - 0.008], [6.0, z - 0.008], [6.0, z + 0.008], [-3.8, z + 0.008]], 0.003, [48, 50, 60], LAID);
            }
            // The edge of the roof, and the town behind it, lit here and there.
            r.block([0.10, 0.42, 9.0], [-3.9, 0.42, 0.0], [84, 84, 94], FLAT);
            r.block([0.14, 0.03, 9.0], [-3.9, 0.87, 0.0], [110, 110, 120], FLAT);
            for row in 0..3 {
                let x = -8.0 - 5.0 * row as f32;
                let mut z = -19.0 - 4.0 * row as f32;
                while z < 19.0 + 4.0 * row as f32 {
                    let (half, high) = (q.in_(0.8, 1.9), q.in_(1.4, 4.0) + 1.2 * row as f32);
                    let c = mix([30, 32, 52], [20, 22, 40], row as f32 * 0.4);
                    r.block([0.8, high + 3.0, half], [x, high - 3.0, z + half], c, FLAT);
                    let (n, m) = ((half / 0.20) as i32, (high * 2.0 / 0.42) as i32);
                    for i in 0..n {
                        for j in 0..m {
                            if q.is(30) {
                                let lamp = if q.is(12) { lit(a) } else { mix([255, 214, 140], [180, 200, 255], q.in_(0.0, 0.5)) };
                                r.block([0.01, 0.075, 0.06], [x + 0.81, 0.30 + j as f32 * 0.42, z + 0.22 + i as f32 * 0.40], lamp, GLOW);
                            }
                        }
                    }
                    z += 2.0 * half + q.in_(0.1, 0.7);
                }
            }
            frame(&mut r, [34, 35, 44]);
            for s in [1.0f32, -1.0] {
                r.rod(0.035, 1.75, Vec3::Y, [-2.85, 1.75, s * (HALF[0] - 0.1)], [120, 122, 134], THIN);
                r.rod(0.028, 1.2, v(-0.55, 1.0, 0.0).normalize(), [-3.35, 0.9, s * (HALF[0] - 0.1)], [120, 122, 134], THIN);
                // Plants in boxes.
                for k in 0..3 {
                    let z = s * (3.2 + 0.9 * k as f32);
                    r.block([0.17, 0.16, 0.36], [-3.2, 0.16, z], mix([96, 70, 52], INK, 0.1), FLAT);
                    for j in 0..12 {
                        let (t, h) = (j as f32 * 2.4, q.in_(0.18, 0.55));
                        r.tilted([0.018, h * 0.5, 0.035], [-3.2 + 0.09 * t.cos(), 0.32 + h * 0.5, z + 0.22 * t.sin()], [18.0 * t.sin(), t * 40.0, 18.0 * t.cos()], mix([60, 110, 70], [34, 70, 56], q.in_(0.0, 1.0)), FLAT);
                    }
                }
            }
            // A string of bulbs over all of it.
            for (x, sag) in [(-2.2f32, 0.34f32), (-0.4, 0.42)] {
                let at = |u: f32| v(x, 3.75 - sag * (1.0 - u * u), u * 5.6);
                for i in 0..28 {
                    let (p, e) = (at(-1.0 + i as f32 / 14.0), at(-1.0 + (i + 1) as f32 / 14.0));
                    r.rod(0.006, (e - p).length() * 0.5, (e - p).normalize(), ((p + e) * 0.5).to_array(), INK, THIN);
                    r.rod(0.032, 0.036, Vec3::Y, [p.x, p.y - 0.06, p.z], if i % 4 == 0 { lit(b) } else { [255, 222, 158] }, GLOW);
                }
            }
            // The desk: a bar with slats.
            r.block([d - 0.04, TOP * 0.5 - 0.02, w - 0.03], [0.0, TOP * 0.5 - 0.02, 0.0], mix(deep, [52, 46, 48], 0.5), FLAT);
            for k in 0..22 {
                let z = -w + 0.09 + k as f32 * (2.0 * w - 0.18) / 21.0;
                r.block([0.010, 0.27, 0.040], [d - 0.030, 0.33, z], mix([150, 108, 74], a, if k % 5 == 2 { 0.75 } else { 0.08 }), FLAT);
            }
            r.block([d + 0.02, 0.020, w + 0.03], [0.0, TOP - 0.020, 0.0], [196, 150, 104], FLAT);
            r.block([0.006, 0.008, w], [d - 0.01, TOP - 0.052, 0.0], lit(a), GLOW);
        }
    }
    // What lies on the desk: their papers, and something to drink.
    for (k, s) in SEATS.into_iter().enumerate() {
        for i in 0..3 {
            r.tilted([0.075, 0.0012, 0.055], [-0.10 + 0.012 * i as f32, TOP + 0.0016 + 0.0028 * i as f32, s.z + 0.02 * i as f32], [0.0, 8.0 * i as f32 - 6.0, 0.0], [240, 238, 230], FLAT);
        }
        let z = s.z + [0.32, -0.32][k];
        r.rod(0.026, 0.034, Vec3::Y, [-0.02, TOP + 0.034, z], if k == 0 { a } else { b }, THIN);
        r.rod(0.021, 0.002, Vec3::Y, [-0.02, TOP + 0.0685, z], [54, 34, 24], THIN);
    }
    r.model(None)
}

/// What the light in it is like.
pub fn light(kind: usize, c: &Channel) -> Light {
    let [a, b] = c.colors.map(|c| mix(c, [255; 3], 0.25));
    let l = |key, sky, ground, haze, thick, back, lamps, cone| Light { key, sky, ground, haze, thick, back, lamps, cone };
    match kind % 4 {
        0 => l([1.72, 1.66, 1.58], [0.30, 0.34, 0.46], [0.16, 0.16, 0.20], [0.020, 0.022, 0.030], 0.020, [14, 15, 22], [(v(-1.9, 2.9, 2.6), 4.2, a, 0.7), (v(-1.9, 2.9, -2.6), 4.2, b, 0.7)], false),
        1 => l([1.05, 1.02, 1.14], [0.13, 0.12, 0.26], [0.07, 0.06, 0.11], [0.020, 0.016, 0.034], 0.050, [8, 7, 13], [(v(-2.2, 2.1, 2.9), 4.6, a, 2.0), (v(-2.2, 2.1, -2.9), 4.6, b, 2.0)], false),
        2 => l([1.32, 1.14, 0.92], [0.18, 0.18, 0.22], [0.10, 0.08, 0.07], [0.022, 0.018, 0.014], 0.020, [16, 14, 13], [(v(-1.3, 3.3, 2.4), 4.4, [255, 214, 150], 1.7), (v(-1.3, 3.3, -2.4), 4.4, [255, 214, 150], 1.7)], true),
        _ => l([1.10, 1.08, 1.14], [0.15, 0.19, 0.40], [0.07, 0.08, 0.13], [0.018, 0.022, 0.046], 0.014, [13, 16, 38], [(v(-0.9, 3.3, 1.8), 4.4, [255, 214, 150], 1.3), (v(-0.9, 3.3, -1.8), 4.4, [255, 214, 150], 1.3)], false),
    }
}

// ---- What is on the screen ----
/// What the screen shows.
#[derive(Clone, Debug, PartialEq)]
pub enum Shows {
    /// The channel's sign and the name of the show.
    Sign,
    Score { clubs: [u8; 2], score: [u32; 2] },
    /// Somebody: their name, their club, and their numbers.
    Person { name: String, club: Option<u8>, lines: Vec<(String, String)> },
    Table(Vec<(u8, String)>),
    Next { clubs: [u8; 2], text: String },
}

/// A picture that is put together from words and signs.
struct Px {
    n: usize,
    m: usize,
    px: Vec<u8>,
}
impl Px {
    fn new(n: usize, m: usize, f: impl Fn(f32, f32) -> Rgb + Sync) -> Px {
        use rayon::prelude::*;
        let mut px = vec![255u8; n * m * 4];
        px.par_chunks_exact_mut(n * 4).enumerate().for_each(|(y, row)| row.chunks_exact_mut(4).enumerate().for_each(|(x, p)| p[..3].copy_from_slice(&f(x as f32 / m as f32, y as f32 / m as f32))));
        Px { n, m, px }
    }
    fn dot(&mut self, x: i32, y: i32, c: Rgb, a: f32) {
        if x >= 0 && y >= 0 && (x as usize) < self.n && (y as usize) < self.m {
            let k = (y as usize * self.n + x as usize) * 4;
            let q = mix([self.px[k], self.px[k + 1], self.px[k + 2]], c, a);
            self.px[k..k + 3].copy_from_slice(&q);
        }
    }
    fn rect(&mut self, x: f32, y: f32, w: f32, h: f32, c: Rgb, a: f32) {
        for yy in y as i32..(y + h) as i32 {
            (x as i32..(x + w) as i32).for_each(|xx| self.dot(xx, yy, c, a));
        }
    }
    /// How wide it has become. `way`: 0 from the left, 1 from the middle, 2 from the right.
    #[allow(clippy::too_many_arguments)]
    fn word(&mut self, t: &str, high: f32, room: f32, x: f32, y: f32, c: Rgb, way: u8) -> f32 {
        if t.is_empty() {
            return 0.0;
        }
        let (tw, _, _) = lettering(t, 100.0);
        let (tw, th, dots) = lettering(t, high.min(100.0 * room / tw as f32));
        let (x, y) = ((x - tw as f32 * way as f32 * 0.5) as i32, (y - th as f32 * 0.47) as i32);
        dots.iter().enumerate().filter(|d| *d.1 > 0).for_each(|(i, a)| self.dot(x + (i % tw) as i32, y + (i / tw) as i32, c, *a as f32 / 255.0));
        tw as f32
    }
    /// Something flat in its layers, its middle there.
    fn flat(&mut self, all: &[(Rgb, Vec<u8>)], k: usize, x: f32, y: f32) {
        let (x, y) = (x as i32 - k as i32 / 2, y as i32 - k as i32 / 2);
        for (c, dots) in all {
            dots.iter().enumerate().filter(|d| *d.1 > 0).for_each(|(i, a)| self.dot(x + (i % k) as i32, y + (i / k) as i32, *c, *a as f32 / 255.0));
        }
    }
    fn club(&mut self, c: u8, k: f32, x: f32, y: f32) {
        self.flat(&crate::logos::flat(c as usize, k as usize), k as usize, x, y);
    }
}
fn bright(c: Rgb) -> u32 {
    (c[0] as u32 * 3 + c[1] as u32 * 6 + c[2] as u32) / 10
}
fn ink(c: Rgb) -> Rgb {
    if bright(c) > 140 { INK } else { PALE }
}

/// The screen with that on it. (Their heads are before its lower part: what matters stands above them or between them.)
pub fn screen(shows: &Shows, c: &Channel) -> Model {
    let [w, h] = HALF;
    let n = 1400usize;
    let m = (n as f32 * h / w) as usize;
    let (nf, mf) = (n as f32, m as f32);
    let [a, b] = c.colors;
    let deep = deep(c);
    let f = |x: f32| x - x.floor();
    // (The ground is that of the channel: its studio says which pattern it has.)
    let (dark, soft) = (mix(deep, a, 0.14), mix(deep, a, 0.24));
    let kind = c.studio % 4;
    let mut p = Px::new(n, m, |x, y| {
        let on = match kind {
            0 => f(y / 0.125) < 0.06,
            1 => f((x + 0.45 * y) / 0.36) < 0.5,
            2 => ((x / 0.24).floor() as i32 * 7 + (y / 0.17).floor() as i32 * 5) % 3 == 0,
            _ => { let d = ((x - nf / mf * 0.5).powi(2) + (y - 0.45).powi(2)).sqrt(); f(d / 0.16) < 0.09 }
        };
        let g = mix(if on { soft } else { dark }, [0; 3], 0.30 * y);
        if y < 0.016 { a } else { g }
    });
    let club = |t: u8| &CLUBS[t as usize % CLUBS.len()];
    match shows {
        Shows::Sign => {
            let k = (mf * 0.66) as usize;
            p.flat(&c.mark.drawn(&c.inks()).flat(k), k, nf * 0.5, mf * 0.38);
            for s in [-1.0f32, 1.0] {
                p.word(&c.show, mf * 0.105, nf * 0.26, nf * (0.5 + s * 0.335), mf * 0.25, if s < 0.0 { PALE } else { mix(a, [255; 3], 0.2) }, 1);
            }
        }
        Shows::Score { clubs, score } => {
            for (i, (t, x)) in clubs.iter().zip([0.25f32, 0.75]).enumerate() {
                let (one, two) = (club(*t).color, club(*t).second);
                p.rect(nf * (x - 0.235), mf * 0.07, nf * 0.47, mf * 0.56, one, 1.0);
                p.rect(nf * (x - 0.235), mf * 0.63, nf * 0.47, mf * 0.020, two, 1.0);
                let s = if i == 0 { -1.0 } else { 1.0 };
                p.club(*t, mf * 0.44, nf * (x + s * 0.115), mf * 0.30);
                p.word(&club(*t).name, mf * 0.070, nf * 0.42, nf * x, mf * 0.575, ink(one), 1);
                p.word(&score[i].to_string(), mf * 0.33, nf * 0.17, nf * (x - s * 0.135), mf * 0.30, ink(one), 1);
            }
        }
        Shows::Person { name, club: t, lines } => {
            let one = t.map_or(a, |t| club(t).color);
            p.rect(0.0, mf * 0.06, nf, mf * 0.27, one, 1.0);
            p.rect(0.0, mf * 0.33, nf, mf * 0.016, t.map_or(b, |t| club(t).second), 1.0);
            let x = if let Some(t) = t { p.club(*t, mf * 0.25, nf * 0.085, mf * 0.195); nf * 0.16 } else { nf * 0.04 };
            p.word(name, mf * 0.175, nf * 0.95 - x, x, mf * 0.195, ink(one), 0);
            let one = nf * 0.94 / lines.len().max(1) as f32;
            for (i, (word, v)) in lines.iter().enumerate() {
                let x = nf * 0.03 + (i as f32 + 0.5) * one;
                p.word(v, mf * 0.115, one * 0.92, x, mf * 0.50, PALE, 1);
                p.word(word, mf * 0.050, one * 0.92, x, mf * 0.625, mix(a, [255; 3], 0.35), 1);
            }
        }
        Shows::Table(list) => {
            p.word("STANDINGS", mf * 0.10, nf * 0.4, nf * 0.5, mf * 0.105, PALE, 1);
            for (i, (t, row)) in list.iter().take(6).enumerate() {
                let (x, y) = (nf * (0.02 + 0.49 * (i % 2) as f32), mf * (0.19 + 0.155 * (i / 2) as f32));
                p.rect(x, y, nf * 0.47, mf * 0.135, mix(deep, [255; 3], 0.10), 1.0);
                p.rect(x, y, nf * 0.012, mf * 0.135, club(*t).color, 1.0);
                p.word(&(i + 1).to_string(), mf * 0.07, nf * 0.04, x + nf * 0.040, y + mf * 0.068, mix(a, [255; 3], 0.3), 1);
                p.club(*t, mf * 0.125, x + nf * 0.090, y + mf * 0.068);
                p.word(&club(*t).name, mf * 0.070, nf * 0.23, x + nf * 0.135, y + mf * 0.068, PALE, 0);
                p.word(row, mf * 0.070, nf * 0.09, x + nf * 0.455, y + mf * 0.068, PALE, 2);
            }
        }
        Shows::Next { clubs, text } => {
            for (i, (t, x)) in clubs.iter().zip([0.21f32, 0.79]).enumerate() {
                p.rect(nf * (x - 0.19), mf * 0.07, nf * 0.38, mf * 0.57, club(*t).color, 1.0);
                p.rect(nf * (x - 0.19), mf * 0.64, nf * 0.38, mf * 0.018, club(*t).second, 1.0);
                p.club(*t, mf * 0.42, nf * x, mf * 0.29);
                p.word(&club(*t).name, mf * 0.075, nf * 0.34, nf * x, mf * 0.575, ink(club(*t).color), 1);
                let _ = i;
            }
            p.word("VS", mf * 0.22, nf * 0.16, nf * 0.5, mf * 0.28, PALE, 1);
            p.word(text, mf * 0.060, nf * 0.18, nf * 0.5, mf * 0.49, mix(a, [255; 3], 0.3), 1);
        }
    }
    let mut r = Clay::default();
    r.sign_(SCREEN, HALF, [0.0, 0.0, 1.0, 1.0], 0.0, GLOW);
    r.model(Some((n as u32, m as u32, p.px)))
}

/// The channel's sign on the front of the desk.
pub fn front(c: &Channel) -> Model {
    let n = 360usize;
    let ground = mix(deep(c), c.colors[0], 0.14);
    let mut p = Px::new(n, n, |x, y| if x.min(y).min(1.0 - x).min(1.0 - y) < 0.022 { c.colors[1] } else { ground });
    let k = n * 84 / 100;
    p.flat(&c.mark.drawn(&c.inks()).flat(k), k, n as f32 * 0.5, n as f32 * 0.5);
    let mut r = Clay::default();
    r.block([0.012, 0.255, 0.255], [0.0, 0.0, 0.0], INK, FLAT);
    r.sign(v(0.0135, 0.0, 0.0), [0.245, 0.245], [0.0, 0.0, 1.0, 1.0], 0.0);
    r.model(Some((n as u32, n as u32, p.px)))
}

/// The wall with its sign over and over, and the floor before it.
pub fn wall(c: &Channel) -> Model {
    let (n, m) = (1500usize, 900usize);
    let deep = deep(c);
    let (one, two) = (mix(deep, c.colors[0], 0.16), mix(deep, c.colors[0], 0.30));
    let (cols, rows) = (6usize, 4usize);
    let (cw, ch) = (n / cols, m / rows);
    let mut p = Px::new(n, m, |x, y| if ((x * m as f32 / cw as f32) as usize + (y * m as f32 / ch as f32) as usize) % 2 == 0 { one } else { two });
    let k = ch * 70 / 100;
    let sign = c.mark.drawn(&c.inks()).flat(k);
    for i in 0..cols * rows {
        let (x, y) = ((i % cols * cw + cw / 2) as f32, (i / cols * ch + ch / 2) as f32);
        // (Every second one is what the show is called.)
        if (i % cols + i / cols) % 2 == 0 { p.flat(&sign, k, x, y) } else { p.word(&c.show, ch as f32 * 0.22, cw as f32 * 0.86, x, y, mix(c.colors[0], [255; 3], 0.25), 1); }
    }
    let mut r = Clay::default();
    r.laid(&[[-3.0, -5.0], [7.0, -5.0], [7.0, 5.0], [-3.0, 5.0]], 0.0, mix(deep, [60, 62, 74], 0.6), LAID);
    r.block([0.03, 1.28, 2.06], [WALL - 0.035, 1.32, 0.0], [70, 72, 84], FLAT);
    for s in [1.0f32, -1.0] {
        r.block([0.05, 1.32, 0.03], [WALL, 1.32, s * 2.06], [120, 122, 134], FLAT);
    }
    r.sign(v(WALL, 1.34, 0.0), [2.0, 1.20], [0.0, 0.0, 1.0, 1.0], 0.0);
    r.model(Some((n as u32, m as u32, p.px)))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::league::channels::MOST;

    /// Every channel's studio, screen and wall can be made, and nothing stands where its two sit or on the desk before them.
    #[test]
    fn every_channel_has_a_studio() {
        let full = |m: &Model| assert!(!m.idx.is_empty() && m.idx.iter().all(|i| (*i as usize) < m.points.len()));
        for k in 0..MOST {
            let c = Channel::came(k, 3);
            let m = studio(c.studio as usize, &c);
            full(&m);
            let inside = |lo: Vec3, hi: Vec3| m.points.iter().filter(|p| { let p = Vec3::from(p.pos); p.cmpgt(lo).all() && p.cmplt(hi).all() }).count();
            for s in SEATS {
                assert_eq!(inside(s + v(-0.10, 0.50, -0.25), v(-DESK[0] - 0.03, 1.7, s.z + 0.25)), 0, "{}: somebody can't sit", c.name);
            }
            // (Nobody stands between them and whoever looks.)
            assert_eq!(inside(v(DESK[0] + 0.1, TOP + 0.05, -1.3), v(4.0, 2.2, 1.3)), 0, "{}: something is in the way", c.name);
            full(&front(&c));
            full(&wall(&c));
            for s in [Shows::Sign, Shows::Score { clubs: [0, 5], score: [31, 7] }, Shows::Person { name: "CHRISTOPHER MONTGOMERY-VANCE".into(), club: Some(3), lines: vec![("AGE".into(), "27".into())] }, Shows::Table((0..6).map(|t| (t, "3-1".into())).collect()), Shows::Next { clubs: [1, 2], text: "WEEK 6".into() }] {
                let m = screen(&s, &c);
                full(&m);
                assert!(m.image.is_some());
            }
        }
    }
}
