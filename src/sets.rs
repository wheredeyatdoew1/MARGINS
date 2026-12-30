//! Where the night of the draft happens: the hall with its stage and its screen, the room behind it where some of them
//! wait, and the homes where the others do; and what people hold or stand beside. Models for
//! [`russet_render::inset`]. +x is towards whoever looks, y up, left on the screen +z.

use crate::canvas::lettering;
use crate::clay::{Clay, Rgb, block, mix};
use crate::decor::{FLAT, GLOW, LAID, THIN};
use crate::stage::CLUBS;
use crate::unit;
use glam::{EulerRot, Quat, Vec2, Vec3};
use russet_render::inset::{Model, Piece};

fn v(x: f32, y: f32, z: f32) -> Vec3 {
    Vec3::new(x, y, z)
}
const INK: Rgb = [20, 20, 28];
/// What is lit in the colour of a club is made in this and tinted later.
const LAMP: Rgb = [240, 240, 240];

/// Numbers out of a number.
pub(crate) struct Dice(pub u64);
impl Dice {
    pub(crate) fn next(&mut self) -> u64 {
        self.0 = self.0.wrapping_add(0x9e37_79b9_7f4a_7c15);
        let mut z = self.0;
        z = (z ^ (z >> 30)).wrapping_mul(0xbf58_476d_1ce4_e5b9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94d0_49bb_1331_11eb);
        z ^ (z >> 31)
    }
    pub(crate) fn of(&mut self, n: usize) -> usize {
        (self.next() % n.max(1) as u64) as usize
    }
    pub(crate) fn in_(&mut self, a: f32, b: f32) -> f32 {
        a + (b - a) * (self.next() >> 40) as f32 / (1u64 << 24) as f32
    }
    pub(crate) fn is(&mut self, percent: u64) -> bool {
        self.next() % 100 < percent
    }
}

/// A place once it is made: what stands there, and what shines in somebody's colour.
#[derive(Clone, Copy, Default, Debug)]
pub struct Set {
    pub plain: [u32; 2],
    pub lamps: [u32; 2],
    /// Where a home has its light from: the bulb, and the lamp on the floor.
    pub bulbs: [Vec3; 2],
}

impl Set {
    pub fn pieces(&self, model: u32, color: Rgb) -> [Piece; 2] {
        let base = Piece { model, part: self.plain, ..Default::default() };
        [base, Piece { part: self.lamps, tint: color.map(|c| c as f32 / 255.0), ..base }]
    }
}

/// Puts the two together: `plain` first.
pub(crate) fn both(plain: Clay, lamps: Clay) -> (Set, Clay) {
    let mut r = plain;
    let first = r.len();
    let n = r.points.len() as u32;
    let set = Set { plain: [0, first], lamps: [first, lamps.len()], ..Default::default() };
    r.points.extend(lamps.points);
    r.idx.extend(lamps.idx.iter().map(|i| i + n));
    (set, r)
}

impl Clay {
    /// A block turned some way (degrees about x, y, z).
    pub(crate) fn tilted(&mut self, half: [f32; 3], at: [f32; 3], turn: [f32; 3], c: Rgb, how: crate::clay::Look) {
        let q = Quat::from_euler(EulerRot::YZX, turn[1].to_radians(), turn[2].to_radians(), turn[0].to_radians());
        self.add(&block(Vec3::from(half), Vec3::ZERO, c).turned(q, Vec3::from(at)), how);
    }
}

// ---- The hall ----
/// The screen: its middle, and half as wide and high.
pub const SCREEN: Vec3 = Vec3::new(-2.9, 2.35, 0.0);
pub const SCREEN_HALF: [f32; 2] = [4.4, 1.95];
/// Where the desk stands, and how high it is.
pub const DESK: Vec3 = Vec3::new(0.46, 0.0, 0.0);
pub const DESK_HIGH: f32 = 0.96;

/// The stage, with a desk at the front of it and rows of people below.
pub fn hall() -> (Set, Model) {
    let (mut r, mut g) = (Clay::default(), Clay::default());
    let (floor, dark, steel) = ([36, 37, 50], [22, 23, 33], [96, 99, 118]);
    r.laid(&[[-3.4, -9.0], [2.3, -9.0], [2.3, 9.0], [-3.4, 9.0]], 0.0, floor, LAID);
    for i in -8..9 {
        let z = i as f32 * 1.05;
        r.laid(&[[-3.4, z - 0.008], [2.3, z - 0.008], [2.3, z + 0.008], [-3.4, z + 0.008]], 0.002, mix(floor, [0; 3], 0.4), LAID);
    }
    // A way of light along which they come.
    for z in [-1.0f32, 1.0] {
        let _ = z;
    }
    for i in 0..15 {
        let z = 1.5 + i as f32 * 0.5;
        g.laid(&[[-0.62, z], [-0.58, z], [-0.58, z + 0.32], [-0.62, z + 0.32]], 0.004, LAMP, GLOW);
        g.laid(&[[0.66, z], [0.70, z], [0.70, z + 0.32], [0.66, z + 0.32]], 0.004, LAMP, GLOW);
    }
    // Its edge, and the floor of the hall below.
    r.block([0.10, 0.45, 9.0], [2.3, -0.46, 0.0], dark, FLAT);
    g.block([0.012, 0.022, 9.0], [2.405, -0.10, 0.0], LAMP, GLOW);
    g.block([0.012, 0.008, 9.0], [2.405, -0.20, 0.0], LAMP, GLOW);
    r.laid(&[[2.3, -9.0], [14.0, -9.0], [14.0, 9.0], [2.3, 9.0]], -0.92, [17, 17, 25], LAID);
    // The frame of the screen, and walls beside it.
    let [w, h] = SCREEN_HALF;
    r.block([0.12, h + 0.14, w + 0.14], [SCREEN.x - 0.16, SCREEN.y, 0.0], dark, FLAT);
    r.block([0.10, 3.2, 9.5], [-3.3, 2.4, 0.0], [26, 27, 38], FLAT);
    for s in [1.0f32, -1.0] {
        for (k, (x, high)) in [(5.05f32, 2.05f32), (5.75, 1.75), (6.45, 1.40), (7.15, 1.05)].into_iter().enumerate() {
            r.block([0.12, high, 0.27], [-2.95 + 0.14 * k as f32, high, s * x], [38, 39, 54], FLAT);
            g.block([0.014, high * 0.86, 0.030], [-2.815 + 0.14 * k as f32, high, s * x], LAMP, GLOW);
        }
        // Speakers.
        for k in 0..4 {
            r.block([0.26, 0.17, 0.34], [-1.6 + 0.05 * k as f32, 4.9 - 0.36 * k as f32, s * 5.9], dark, FLAT);
        }
    }
    // Trusses with lamps.
    for x in [-1.9f32, 0.6] {
        for (y, dx) in [(4.95f32, 0.0f32), (5.25, 0.0), (5.10, 0.18)] {
            r.rod(0.028, 8.0, Vec3::Z, [x + dx, y, 0.0], steel, THIN);
        }
        for i in 0..11 {
            let z = -7.0 + i as f32 * 1.4;
            r.rod(0.10, 0.13, Vec3::Y, [x, 4.70, z], dark, THIN);
            r.rod(0.085, 0.006, Vec3::Y, [x, 4.565, z], [255, 248, 226], GLOW);
        }
    }
    // The desk.
    let d = DESK;
    r.block([0.21, DESK_HIGH * 0.5 - 0.02, 0.36], [d.x, DESK_HIGH * 0.5, d.z], [44, 45, 62], FLAT);
    r.block([0.25, 0.022, 0.42], [d.x, DESK_HIGH, d.z], [70, 72, 92], FLAT);
    r.block([0.24, 0.03, 0.40], [d.x, 0.03, d.z], dark, FLAT);
    g.block([0.010, DESK_HIGH * 0.36, 0.016], [d.x + 0.212, DESK_HIGH * 0.48, d.z + 0.31], LAMP, GLOW);
    g.block([0.010, DESK_HIGH * 0.36, 0.016], [d.x + 0.212, DESK_HIGH * 0.48, d.z - 0.31], LAMP, GLOW);
    for s in [0.10f32, -0.10] {
        r.rod(0.007, 0.13, v(0.0, 0.92, -0.38 * s.signum()).normalize(), [d.x + 0.13, DESK_HIGH + 0.13, s], [30, 30, 38], THIN);
        r.rod(0.017, 0.030, v(0.0, 0.92, -0.38 * s.signum()).normalize(), [d.x + 0.13, DESK_HIGH + 0.27, s * 0.45], [24, 24, 30], THIN);
    }
    // Whoever has come: rows of dark shapes, some with a light in their hand.
    let mut q = Dice(5);
    for row in 0..5 {
        let x = 4.3 + row as f32 * 0.95;
        for i in 0..15 {
            let z = -6.6 + i as f32 * 0.95 + 0.4 * (row % 2) as f32 + q.in_(-0.12, 0.12);
            let c = mix([26, 26, 38], [52, 50, 74], q.in_(0.0, 1.0));
            let y = -0.92 + q.in_(-0.05, 0.08);
            r.block([0.10, 0.30, 0.20], [x, y + 0.72, z], c, FLAT);
            r.rod(0.15, 0.13, Vec3::Y, [x, y + 1.18, z], mix(c, [0; 3], 0.2), THIN);
            if q.is(16) {
                g.block([0.008, 0.045, 0.026], [x - 0.12, y + 1.02, z + 0.24], LAMP, GLOW);
            }
        }
    }
    let (s, r) = both(r, g);
    (s, r.model(None))
}

/// What the screen shows.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Shows {
    /// The night's own sign.
    Sign,
    /// A club, and that it has chosen.
    In(u8),
    /// A club, and whom.
    Whom(u8),
}

/// The screen with a picture on it; `text`: in its largest letters (their name).
pub fn screen(shows: Shows, colors: [Rgb; 3], text: &str, small: &str) -> Model {
    let [w, h] = SCREEN_HALF;
    let n = 1400usize;
    let m = (n as f32 * h / w) as usize;
    let (club, [main, second, deep]) = match shows {
        Shows::Sign => (None, [[48, 50, 74], [240, 240, 246], [24, 25, 36]]),
        Shows::In(c) | Shows::Whom(c) => (Some(c as usize % CLUBS.len()), colors),
    };
    let dark = mix(main, deep, 0.72);
    let light = mix(main, [255; 3], 0.16);
    let mut px = vec![255u8; n * m * 4];
    use rayon::prelude::*;
    let f = |x: f32| x - x.floor();
    px.par_chunks_exact_mut(n * 4).enumerate().for_each(|(y, row)| {
        for x in 0..n {
            let (a, b) = (x as f32 / m as f32, y as f32 / m as f32);
            // (Slanted bands, darker towards the edges, dots that grow at the bottom.)
            let band = f((a + 0.45 * b) / 0.42);
            let mut c = if band < 0.5 { main } else { light };
            let cell = Vec2::new(f(a / 0.034 + (b / 0.034).floor() * 0.5) - 0.5, f(b / 0.034) - 0.5);
            if cell.length() < 0.55 * ((b - 0.62) / 0.38).clamp(0.0, 1.0) {
                c = mix(c, dark, 0.8);
            }
            if b < 0.020 || b > 0.980 {
                c = second;
            }
            row[x * 4..x * 4 + 3].copy_from_slice(&c);
        }
    });
    let mut put = |dots: &[u8], dw: usize, at: [i32; 2], c: Rgb| {
        for (i, a) in dots.iter().enumerate().filter(|x| *x.1 > 0) {
            let (x, y) = (at[0] + (i % dw) as i32, at[1] + (i / dw) as i32);
            if x >= 0 && y >= 0 && (x as usize) < n && (y as usize) < m {
                let k = (y as usize * n + x as usize) * 4;
                let q = mix([px[k], px[k + 1], px[k + 2]], c, *a as f32 / 255.0);
                px[k..k + 3].copy_from_slice(&q);
            }
        }
    };
    let ink = if (main[0] as u32 * 3 + main[1] as u32 * 6 + main[2] as u32) / 10 > 150 { INK } else { [250, 248, 240] };
    // As large as there is room for, its middle there.
    let mut word = |t: &str, high: f32, room: f32, mid: [f32; 2], c: Rgb, left: bool| {
        if t.is_empty() {
            return;
        }
        let (tw, _, _) = lettering(t, 100.0);
        let high = high.min(100.0 * room / tw as f32);
        let (tw, th, dots) = lettering(t, high);
        put(&dots, tw, [(mid[0] - if left { 0.0 } else { tw as f32 * 0.5 }) as i32, (mid[1] - th as f32 * 0.47) as i32], c);
    };
    let (nf, mf) = (n as f32, m as f32);
    match shows {
        Shows::Sign => {
            word("THE DRAFT", mf * 0.40, nf * 0.80, [nf * 0.5, mf * 0.44], [246, 246, 238], false);
            word(small, mf * 0.10, nf * 0.7, [nf * 0.5, mf * 0.78], second, false);
        }
        Shows::In(_) => {
            word("THE PICK IS IN", mf * 0.30, nf * 0.56, [nf * 0.39, mf * 0.46], ink, true);
            word(small, mf * 0.095, nf * 0.56, [nf * 0.395, mf * 0.74], if ink == INK { deep } else { second }, true);
        }
        Shows::Whom(_) => {
            word(text, mf * 0.52, nf * 0.93, [nf * 0.5, mf * 0.45], ink, false);
            word(small, mf * 0.095, nf * 0.8, [nf * 0.5, mf * 0.86], if ink == INK { deep } else { second }, false);
        }
    }
    if let (Some(c), Shows::In(_)) = (club, shows) {
        let k = (mf * 0.78) as usize;
        let (_, _, sign) = unit::sign(c, k);
        for (i, p) in sign.chunks_exact(4).enumerate().filter(|x| x.1[3] > 0) {
            let (x, y) = ((nf * 0.045) as usize + i % k, (mf * 0.11) as usize + i / k);
            let at = (y * n + x) * 4;
            let q = mix([px[at], px[at + 1], px[at + 2]], [p[0], p[1], p[2]], p[3] as f32 / 255.0);
            px[at..at + 3].copy_from_slice(&q);
        }
    }
    // (The same once more under it, dark: what stands behind somebody who speaks.)
    let night: Vec<u8> = px.par_iter().enumerate().map(|(i, p)| if i % 4 == 3 { *p } else { (*p as f32 * [0.20, 0.19, 0.25][i % 4]) as u8 + [7, 7, 12][i % 4] }).collect();
    px.extend(night);
    let mut r = Clay::default();
    r.sign_(SCREEN, SCREEN_HALF, [0.0, 0.5 / m as f32, 1.0, 0.5 - 0.5 / m as f32], 0.0, GLOW);
    r.model(Some((n as u32, 2 * m as u32, px)))
}

// ---- Where they wait ----
/// How high one sits, and where (they look towards +x).
pub const SEAT: f32 = 0.415;
pub const SOFA: f32 = -0.02;

fn sofa(r: &mut Clay, half: f32, c: Rgb, legs: Rgb, worn: Option<&mut Dice>) {
    let dark = mix(c, [0; 3], 0.28);
    r.block([0.36, 0.10, half], [-0.10, 0.22, 0.0], dark, FLAT);
    r.block([0.10, 0.30, half], [-0.40, 0.58, 0.0], c, FLAT);
    for s in [1.0f32, -1.0] {
        r.block([0.37, 0.24, 0.10], [-0.10, 0.35, s * (half + 0.10)], c, FLAT);
        for x in [-0.38, 0.18] {
            r.block([0.03, 0.06, 0.03], [x, 0.06, s * half], legs, FLAT);
        }
    }
    let n = (half / 0.42).round().max(2.0) as i32;
    let w = half / n as f32;
    match worn {
        None => {
            for i in 0..n {
                let z = -half + w * (2 * i + 1) as f32;
                r.block([0.33, 0.055, w - 0.012], [-0.06, 0.365, z], mix(c, [255; 3], 0.06), FLAT);
                r.block([0.07, 0.20, w - 0.014], [-0.29, 0.63, z], mix(c, [255; 3], 0.04), FLAT);
            }
        }
        Some(q) => {
            // (Cushions that have seen better days, none of them straight; one is patched.)
            let patch = q.of(n as usize) as i32;
            for i in 0..n {
                let z = -half + w * (2 * i + 1) as f32;
                r.tilted([0.33, 0.055, w - 0.016], [-0.06, 0.360, z], [q.in_(-2.5, 2.5), q.in_(-3.0, 3.0), q.in_(-2.0, 1.0)], mix(c, [255; 3], q.in_(0.0, 0.10)), FLAT);
                r.tilted([0.07, 0.19, w - 0.018], [-0.29, 0.61, z], [q.in_(-5.0, 5.0), 0.0, q.in_(2.0, 9.0)], mix(c, [0; 3], q.in_(0.0, 0.10)), FLAT);
                if i == patch {
                    r.tilted([0.004, 0.055, 0.065], [0.272, 0.36, z + 0.05], [8.0, 0.0, 0.0], mix(c, [230, 190, 120], 0.6), FLAT);
                }
            }
        }
    }
}

/// The room behind the stage: a sofa, a table with glasses on it, walls of light.
pub fn lounge() -> (Set, Model) {
    let (mut r, mut g) = (Clay::default(), Clay::default());
    r.laid(&[[-3.0, -6.0], [6.0, -6.0], [6.0, 6.0], [-3.0, 6.0]], 0.0, [44, 42, 60], LAID);
    r.laid(&[[-0.9, -2.1], [1.7, -2.1], [1.7, 2.1], [-0.9, 2.1]], 0.004, [62, 56, 84], LAID);
    g.laid(&[[1.62, -2.1], [1.66, -2.1], [1.66, 2.1], [1.62, 2.1]], 0.006, LAMP, GLOW);
    sofa(&mut r, 1.26, [74, 78, 118], [30, 30, 40], None);
    // The wall behind, in panels, with light between them.
    for i in -5..6 {
        let z = i as f32 * 1.0;
        r.block([0.05, 1.7, 0.46], [-1.9, 1.7, z], if i % 2 == 0 { [40, 40, 58] } else { [48, 47, 68] }, FLAT);
        g.block([0.010, 1.55, 0.014], [-1.85, 1.7, z + 0.5], mix(LAMP, [0; 3], 0.15), GLOW);
    }
    g.block([0.012, 0.42, 0.75], [-1.82, 2.25, -2.0], LAMP, GLOW);
    r.block([0.03, 0.47, 0.80], [-1.85, 2.25, -2.0], INK, FLAT);
    // Others' tables further back, dark, each with a lamp.
    for (x, z) in [(-1.1f32, 2.9f32), (-0.9, -3.3), (0.9, 4.0)] {
        r.rod(0.42, 0.018, Vec3::Y, [x, 0.52, z], [58, 58, 78], THIN);
        r.rod(0.03, 0.26, Vec3::Y, [x, 0.26, z], INK, THIN);
        r.rod(0.055, 0.09, Vec3::Y, [x, 0.63, z], [255, 226, 170], GLOW);
        r.rod(0.075, 0.008, Vec3::Y, [x, 0.73, z], INK, THIN);
    }
    // The table before them: glasses, a bottle, flowers.
    r.block([0.30, 0.020, 0.62], [0.98, 0.29, 0.0], [86, 88, 112], FLAT);
    r.block([0.24, 0.13, 0.50], [0.98, 0.14, 0.0], INK, FLAT);
    for (x, z) in [(0.86, 0.42), (1.02, 0.20), (0.84, -0.34), (1.06, -0.46)] {
        r.rod(0.024, 0.040, Vec3::Y, [x, 0.35, z], [176, 208, 226], THIN);
        r.rod(0.021, 0.018, Vec3::Y, [x, 0.335, z], [240, 178, 80], THIN);
    }
    r.rod(0.034, 0.075, Vec3::Y, [0.92, 0.385, -0.08], [56, 116, 92], THIN);
    r.rod(0.013, 0.035, Vec3::Y, [0.92, 0.495, -0.08], [56, 116, 92], THIN);
    let (s, r) = both(r, g);
    (s, r.model(None))
}

// ---- Homes ----
pub const HOMES: usize = 4;
/// So wide is the sofa there (half).
pub const COUCH: f32 = 0.98;

/// Somebody's home: small, dark, and nobody has tidied up. `seed`: whose.
pub fn home(seed: u64) -> (Set, Model) {
    let mut q = Dice(seed ^ 0x686f_6d65);
    let kind = q.of(HOMES);
    let (mut r, g) = (Clay::default(), Clay::default());
    let walls: [[Rgb; 3]; HOMES] = [[[94, 98, 78], [78, 62, 74], [70, 84, 96]], [[86, 88, 96], [78, 80, 86], [92, 86, 82]], [[104, 72, 50], [92, 66, 52], [112, 84, 56]], [[72, 80, 92], [84, 74, 70], [66, 76, 74]]];
    let wall = walls[kind][q.of(3)];
    let grime = mix(wall, [30, 24, 26], 0.45);
    let floor: Rgb = [[84, 62, 50], [74, 74, 80], [98, 78, 58], [70, 70, 74]][kind];
    let back = -1.05;
    // Floor and walls.
    r.laid(&[[back, -4.0], [6.0, -4.0], [6.0, 4.0], [back, 4.0]], 0.0, floor, LAID);
    match kind {
        0 | 2 => for i in 0..26 {
            let z = -4.0 + i as f32 * 0.32;
            r.laid(&[[back, z], [6.0, z], [6.0, z + 0.012], [back, z + 0.012]], 0.002, mix(floor, [0; 3], 0.35), LAID);
        },
        _ => for _ in 0..7 {
            let (x, z, w) = (q.in_(-0.4, 2.4), q.in_(-2.4, 2.4), q.in_(0.10, 0.34));
            r.stain(x, z, w, 0.003, mix(floor, [24, 22, 26], q.in_(0.2, 0.5)));
        },
    }
    r.block([0.06, 1.7, 4.2], [back - 0.06, 1.7, 0.0], wall, FLAT);
    for s in [1.0f32, -1.0] {
        r.block([3.0, 1.7, 0.06], [back + 3.0, 1.7, s * 2.75], mix(wall, [0; 3], 0.18), FLAT);
    }
    r.block([0.02, 0.07, 4.2], [back + 0.01, 0.07, 0.0], mix(grime, [0; 3], 0.3), FLAT);
    let on = back + 0.012;
    match kind {
        // Paper that comes off the wall.
        0 => {
            for i in 0..20 {
                let z = -2.7 + i as f32 * 0.285;
                r.block([0.004, 1.6, 0.045], [on, 1.75, z], mix(wall, [255; 3], 0.10), LAID);
            }
            for _ in 0..3 {
                let (y, z) = (q.in_(1.3, 2.7), q.in_(-2.3, 2.3));
                r.tilted([0.006, q.in_(0.10, 0.22), q.in_(0.07, 0.16)], [on + 0.004, y, z], [q.in_(-20.0, 20.0), 0.0, 0.0], mix(wall, [196, 182, 156], 0.7), LAID);
            }
        }
        // Blocks of concrete, pipes along the ceiling.
        1 => {
            for j in 0..9 {
                let y = 0.20 + j as f32 * 0.36;
                r.block([0.004, 0.008, 2.7], [on, y, 0.0], grime, LAID);
                for i in 0..9 {
                    r.block([0.004, 0.17, 0.007], [on, y + 0.18, -2.6 + i as f32 * 0.62 + 0.31 * (j % 2) as f32], grime, LAID);
                }
            }
            for (y, c) in [(2.72, [150, 104, 70]), (2.90, [120, 122, 134]), (3.04, [96, 98, 110])] {
                r.rod(0.045, 2.7, Vec3::Z, [back + 0.16, y, 0.0], c, THIN);
            }
            r.rod(0.045, 0.9, Vec3::Y, [back + 0.16, 1.85, -2.15], [150, 104, 70], THIN);
        }
        // Boards.
        2 => {
            for i in 0..22 {
                let z = -2.72 + i as f32 * 0.26;
                r.block([0.004, 1.7, 0.009], [on, 1.7, z], mix(wall, [0; 3], 0.45), LAID);
            }
            r.block([0.012, 0.03, 2.75], [on, 2.45, 0.0], mix(wall, [0; 3], 0.3), FLAT);
        }
        // A door that rolls up.
        _ => {
            for j in 0..11 {
                r.block([0.030, 0.125, 1.45], [back + 0.03, 0.16 + j as f32 * 0.27, 0.55], if j % 2 == 0 { [104, 108, 120] } else { [94, 98, 110] }, FLAT);
            }
            r.block([0.05, 0.03, 0.18], [back + 0.08, 0.46, 0.55], INK, FLAT);
        }
    }
    // Damp stains.
    for _ in 0..3 {
        let (y, z, w) = (q.in_(1.9, 3.1), q.in_(-2.5, 2.5), q.in_(0.10, 0.30));
        r.tilted([0.003, w * 0.7, w], [on + 0.001, y, z], [q.in_(0.0, 90.0), 0.0, 0.0], mix(wall, [52, 40, 34], 0.30), LAID);
    }
    // A window on one side, with something orange outside.
    let side = if q.is(50) { 1.0f32 } else { -1.0 };
    let (wy, wz, wh, ww) = if kind == 1 { (2.42, side * 1.35, 0.20, 0.46) } else { (1.92, side * 1.62, 0.52, 0.46) };
    if kind != 3 {
        r.block([0.03, wh + 0.05, ww + 0.05], [on + 0.01, wy, wz], mix(grime, [220, 214, 200], 0.35), FLAT);
        r.block([0.01, wh, ww], [on + 0.04, wy, wz], [54, 48, 84], GLOW);
        r.block([0.01, wh * 0.45, ww], [on + 0.042, wy - wh * 0.55, wz], [178, 98, 62], GLOW);
        r.block([0.01, 0.030, 0.030], [on + 0.05, wy + wh * 0.3, wz - ww * 0.4], [255, 226, 160], GLOW);
        let n = (wh / 0.045) as i32;
        for i in 0..n {
            // (Blinds, one of them has given up.)
            let y = wy + wh - (i as f32 + 0.5) * 0.09;
            if i == n - 3 {
                r.tilted([0.014, 0.010, ww], [on + 0.075, y - 0.04, wz], [9.0, 0.0, 0.0], [168, 160, 144], FLAT);
            } else if i % 5 != 4 {
                r.block([0.014, 0.010, ww], [on + 0.075, y, wz], [186, 178, 160], FLAT);
            }
        }
    }
    // Posters, none of them level.
    let show: [Rgb; 6] = [[200, 70, 60], [66, 120, 170], [220, 170, 64], [120, 76, 150], [70, 140, 110], [216, 206, 186]];
    for k in 0..3 {
        let z = [-side * 1.55, -side * 0.62, side * 0.35][k] + q.in_(-0.10, 0.10);
        if k == 2 && q.is(40) || kind == 3 && k > 0 {
            continue;
        }
        let (y, c, d, t) = (q.in_(1.62, 1.98), show[q.of(6)], show[q.of(6)], q.in_(-6.0, 6.0));
        let (hh, hw) = (q.in_(0.27, 0.36), q.in_(0.19, 0.25));
        let x = on + if kind == 3 { 0.10 } else { 0.012 };
        r.tilted([0.004, hh, hw], [x, y, z], [t, 0.0, 0.0], mix(c, [40, 36, 44], 0.35), LAID);
        let (s, o) = (t.to_radians().sin(), t.to_radians().cos());
        for (a, b, h, w, col) in [(0.35f32, 0.0f32, 0.18f32, 0.7f32, d), (-0.25, 0.1, 0.35, 0.45, mix(d, [255; 3], 0.4)), (-0.75, 0.0, 0.08, 0.8, INK)] {
            r.tilted([0.004, hh * h, hw * w], [x + 0.003, y + a * hh * o - b * hw * s, z + b * hw * o + a * hh * s], [t, 0.0, 0.0], mix(col, [40, 36, 44], 0.3), LAID);
        }
    }
    // What they sit on, and the shadow of it.
    let cloth: [Rgb; 5] = [[112, 82, 66], [86, 96, 72], [96, 74, 96], [74, 84, 104], [128, 98, 60]];
    sofa(&mut r, COUCH, cloth[q.of(5)], INK, Some(&mut q));
    // A low table: a crate, boxes of pizza, cans.
    let tx = 1.12;
    let tz = -1.18;
    r.tilted([0.26, 0.018, 0.48], [tx, 0.335, tz], [0.0, q.in_(-6.0, 6.0), 0.0], [122, 92, 62], FLAT);
    for (dx, dz) in [(-0.16, 0.30), (0.16, 0.30), (-0.16, -0.30), (0.16, -0.30)] {
        r.block([0.05, 0.16, 0.05], [tx + dx, 0.16, tz + dz], [92, 68, 48], FLAT);
    }
    let boxes = 1 + q.of(3);
    for k in 0..boxes {
        r.tilted([0.17, 0.020, 0.17], [tx - 0.04, 0.375 + 0.042 * k as f32, tz + 0.20 + q.in_(-0.03, 0.03)], [0.0, q.in_(-20.0, 20.0), 0.0], [188, 154, 112], FLAT);
    }
    let can = |r: &mut Clay, q: &mut Dice, x: f32, y: f32, z: f32, fell: bool| {
        let c = [[196, 60, 60], [70, 130, 196], [90, 168, 96], [214, 186, 74], [150, 154, 170]][q.of(5)];
        let a = if fell { v(q.in_(-1.0, 1.0), 0.0, q.in_(-1.0, 1.0)).normalize_or(Vec3::Z) } else { Vec3::Y };
        let y = if fell { y - 0.028 } else { y };
        r.rod(0.028, 0.050, a, [x, y, z], c, THIN);
        r.rod(0.022, 0.053, a, [x, y, z], [190, 192, 204], THIN);
    };
    for _ in 0..4 {
        let (x, z) = (tx + q.in_(-0.18, 0.18), tz - q.in_(0.10, 0.42));
        can(&mut r, &mut q, x, 0.405, z, false);
    }
    // The floor has not been seen for some time.
    for _ in 0..9 {
        let (x, z) = (q.in_(0.62, 2.1), q.in_(-2.1, 2.1));
        if (x - tx).abs() < 0.32 && (z - tz).abs() < 0.55 {
            continue;
        }
        let fell = q.is(70);
        can(&mut r, &mut q, x, 0.055, z, fell);
    }
    for _ in 0..5 {
        // Clothes, where they fell.
        let (x, z, c) = (q.in_(0.35, 1.9), side * q.in_(0.9, 2.2), show[q.of(6)]);
        for _ in 0..3 {
            r.tilted([q.in_(0.06, 0.15), q.in_(0.015, 0.045), q.in_(0.06, 0.13)], [x + q.in_(-0.10, 0.10), 0.035, z + q.in_(-0.10, 0.10)], [q.in_(-14.0, 14.0), q.in_(0.0, 180.0), q.in_(-14.0, 14.0)], mix(c, [60, 54, 62], q.in_(0.25, 0.5)), FLAT);
        }
    }
    let paper = |r: &mut Clay, q: &mut Dice| {
        let (x, z) = (q.in_(0.4, 2.2), q.in_(-2.2, 2.2));
        r.tilted([0.07, 0.002, 0.10], [x, 0.008, z], [0.0, q.in_(0.0, 180.0), 0.0], [196, 190, 176], LAID);
    };
    (0..6).for_each(|_| paper(&mut r, &mut q));
    // Beside the sofa: boxes that were never unpacked, one on the other; a lamp without its shade.
    let bx = side * (COUCH + 0.52);
    let mut y = 0.0;
    for k in 0..(2 + q.of(2)) {
        let h = q.in_(0.13, 0.21);
        r.tilted([0.21, h, 0.24], [back + 0.42, y + h, bx + q.in_(-0.04, 0.04)], [0.0, q.in_(-14.0, 14.0), 0.0], mix([176, 136, 92], [90, 70, 56], 0.12 * k as f32 + 0.1), FLAT);
        r.tilted([0.215, 0.012, 0.03], [back + 0.42, y + h * 2.0, bx], [0.0, 0.0, 0.0], [206, 178, 130], FLAT);
        y += 2.0 * h;
    }
    let lz = -side * (COUCH + 0.36);
    r.rod(0.12, 0.012, Vec3::Y, [-0.42, 0.012, lz], INK, THIN);
    r.rod(0.013, 0.66, v(0.03, 1.0, 0.02).normalize(), [-0.40, 0.67, lz], [70, 70, 84], THIN);
    r.rod(0.030, 0.035, Vec3::Y, [-0.38, 1.36, lz], INK, THIN);
    r.rod(0.045, 0.045, Vec3::Y, [-0.38, 1.44, lz], [255, 214, 138], GLOW);
    match kind {
        1 => {
            // A washing machine that has stopped half way.
            let z = -side * 1.95;
            r.block([0.28, 0.42, 0.30], [back + 0.34, 0.42, z], [172, 174, 184], FLAT);
            r.rod(0.17, 0.012, Vec3::X, [back + 0.63, 0.44, z], [90, 92, 106], THIN);
            r.rod(0.13, 0.012, Vec3::X, [back + 0.645, 0.44, z], [54, 72, 96], THIN);
            r.tilted([0.13, 0.05, 0.16], [back + 0.34, 0.90, z], [6.0, 24.0, 4.0], [150, 84, 90], FLAT);
        }
        3 => {
            // Tires and a shelf of tools.
            let z = -side * 2.0;
            for k in 0..3 {
                r.rod(0.27, 0.075, Vec3::Y, [back + 0.40, 0.08 + 0.155 * k as f32, z], [40, 40, 48], THIN);
                r.rod(0.14, 0.078, Vec3::Y, [back + 0.40, 0.08 + 0.155 * k as f32, z], [90, 92, 104], THIN);
            }
            for y in [1.35f32, 1.95] {
                r.block([0.16, 0.015, 0.55], [back + 0.18, y, side * 2.1], [110, 112, 124], FLAT);
                for i in 0..5 {
                    let h = q.in_(0.05, 0.14);
                    r.block([0.07, h, 0.045], [back + 0.18, y + 0.015 + h, side * 2.1 - 0.42 + 0.21 * i as f32], show[q.of(6)], FLAT);
                }
            }
        }
        _ => {
            // A shelf that hangs from one screw, with a cup on it that somebody won.
            let z = -side * 1.55;
            r.tilted([0.11, 0.014, 0.42], [back + 0.12, 2.42, z], [side * 5.0, 0.0, 0.0], [120, 92, 64], FLAT);
            r.rod(0.045, 0.055, Vec3::Y, [back + 0.12, 2.50, z], [214, 172, 72], THIN);
            r.rod(0.020, 0.03, Vec3::Y, [back + 0.12, 2.43, z], [214, 172, 72], THIN);
        }
    }
    // A bulb on a wire, and a line of small lights somebody never took down.
    r.rod(0.006, 0.36, Vec3::Y, [0.7, 3.04, side * 0.4], INK, THIN);
    r.rod(0.040, 0.050, Vec3::Y, [0.7, 2.63, side * 0.4], [255, 208, 130], GLOW);
    let bulbs: [Rgb; 4] = [[255, 110, 96], [255, 206, 96], [110, 214, 150], [116, 170, 255]];
    if q.is(60) {
        for i in 0..23 {
            let u = i as f32 / 22.0;
            let z = -2.5 + 5.0 * u;
            let y = 2.86 - 0.16 * (u * 3.0 * std::f32::consts::PI).sin().abs();
            r.block([0.014, 0.020, 0.014], [back + 0.05, y, z], if q.is(22) { [60, 58, 66] } else { bulbs[i % 4] }, GLOW);
        }
    }
    let (mut s, r) = both(r, g);
    s.bulbs = [v(0.7, 2.50, side * 0.4), v(-0.38, 1.44, lz)];
    (s, r.model(None))
}

// ---- What people have with them ----
/// Things to hold, or to stand somewhere: which triangles are what.
#[derive(Clone, Copy, Default, Debug)]
pub struct Props {
    /// A camera for the shoulder: its middle over it, the lens ahead.
    pub camera: [u32; 2],
    /// A lamp on a stand.
    pub lamp: [u32; 2],
    /// A microphone on a pole: along +x from the hands on.
    pub boom: [u32; 2],
    pub phone: [u32; 2],
    /// A card with a name on it.
    pub card: [u32; 2],
    /// A microphone for one hand: that at its middle, its head along +y.
    pub mic: [u32; 2],
    /// A large camera for the shoulder, as it is beside a field: where that shoulder is, the lens ahead.
    pub shoulder: [u32; 2],
}

pub fn props() -> (Props, Model) {
    let mut r = Clay::default();
    let mut out = Props::default();
    let mut part = |of: &mut [u32; 2], make: &mut dyn FnMut(&mut Clay)| {
        let first = r.len();
        make(&mut r);
        *of = [first, r.len() - first];
    };
    let (body, dark, grey) = ([46, 47, 60], [26, 26, 34], [96, 98, 114]);
    part(&mut out.camera, &mut |r| {
        r.block([0.17, 0.070, 0.055], [0.02, 0.09, 0.0], body, FLAT);
        r.block([0.07, 0.050, 0.050], [-0.17, 0.08, 0.0], dark, FLAT);
        r.rod(0.045, 0.070, Vec3::X, [0.25, 0.09, 0.0], dark, THIN);
        r.rod(0.056, 0.020, Vec3::X, [0.33, 0.09, 0.0], grey, THIN);
        r.rod(0.040, 0.004, Vec3::X, [0.352, 0.09, 0.0], [110, 160, 214], THIN);
        r.block([0.10, 0.014, 0.012], [0.02, 0.20, 0.0], dark, FLAT);
        for x in [-0.07, 0.11] {
            r.block([0.010, 0.025, 0.012], [x, 0.175, 0.0], dark, FLAT);
        }
        r.block([0.045, 0.022, 0.020], [0.10, 0.13, -0.085], dark, FLAT);
        r.block([0.008, 0.010, 0.010], [0.185, 0.150, 0.035], [255, 60, 60], GLOW);
        r.block([0.050, 0.030, 0.040], [0.16, 0.235, 0.0], grey, FLAT);
        r.block([0.004, 0.026, 0.036], [0.212, 0.235, 0.0], [255, 250, 232], GLOW);
    });
    part(&mut out.lamp, &mut |r| {
        for k in 0..3 {
            let (s, c) = (k as f32 * 2.094 + 0.5).sin_cos();
            r.rod(0.012, 0.26, v(c, -1.4, s).normalize(), [c * 0.15, 0.22, s * 0.15], dark, THIN);
        }
        r.rod(0.013, 0.60, Vec3::Y, [0.0, 0.95, 0.0], grey, THIN);
        r.block([0.045, 0.17, 0.23], [0.0, 1.66, 0.0], dark, FLAT);
        r.block([0.004, 0.15, 0.21], [0.047, 1.66, 0.0], [255, 250, 234], GLOW);
        for s in [1.0f32, -1.0] {
            r.tilted([0.004, 0.17, 0.07], [0.07, 1.66, s * 0.29], [0.0, -s * 35.0, 0.0], dark, FLAT);
        }
    });
    part(&mut out.boom, &mut |r| {
        r.rod(0.011, 0.95, Vec3::X, [0.75, 0.0, 0.0], dark, THIN);
        r.rod(0.045, 0.13, Vec3::X, [1.74, -0.05, 0.0], [92, 90, 104], THIN);
        r.rod(0.030, 0.16, Vec3::X, [1.74, -0.05, 0.0], [118, 116, 130], THIN);
    });
    part(&mut out.shoulder, &mut |r| {
        r.block([0.19, 0.105, 0.075], [0.02, 0.115, 0.0], [70, 73, 88], FLAT);
        r.block([0.075, 0.085, 0.070], [-0.21, 0.105, 0.0], [214, 186, 70], FLAT);
        r.block([0.11, 0.016, 0.018], [0.02, 0.262, 0.0], dark, FLAT);
        for x in [-0.07, 0.11] {
            r.block([0.012, 0.030, 0.014], [x, 0.235, 0.0], dark, FLAT);
        }
        r.rod(0.066, 0.055, Vec3::X, [0.255, 0.115, 0.0], dark, THIN);
        r.block([0.035, 0.075, 0.095], [0.325, 0.115, 0.0], [38, 40, 50], FLAT);
        r.rod(0.052, 0.004, Vec3::X, [0.362, 0.115, 0.0], [120, 170, 220], THIN);
        r.block([0.055, 0.032, 0.030], [0.13, 0.170, -0.105], dark, FLAT);
        r.block([0.030, 0.045, 0.060], [0.15, 0.325, 0.0], grey, FLAT);
        r.block([0.004, 0.038, 0.052], [0.182, 0.325, 0.0], [255, 250, 232], GLOW);
        r.block([0.006, 0.016, 0.016], [0.212, 0.200, 0.045], [255, 60, 60], GLOW);
    });
    part(&mut out.mic, &mut |r| {
        r.rod(0.013, 0.085, Vec3::Y, [0.0, 0.0, 0.0], dark, THIN);
        r.rod(0.026, 0.026, Vec3::Y, [0.0, 0.110, 0.0], [70, 72, 84], THIN);
        r.block([0.030, 0.020, 0.030], [0.0, 0.062, 0.0], [226, 226, 230], FLAT);
    });
    part(&mut out.phone, &mut |r| {
        r.block([0.007, 0.062, 0.030], [0.0, 0.0, 0.0], dark, FLAT);
        r.block([0.001, 0.055, 0.026], [0.0085, 0.0, 0.0], [150, 206, 240], GLOW);
    });
    part(&mut out.card, &mut |r| {
        r.block([0.075, 0.003, 0.055], [0.0, 0.0, 0.0], [246, 242, 230], FLAT);
        r.block([0.050, 0.001, 0.006], [0.0, 0.0035, 0.020], dark, LAID);
        r.block([0.050, 0.001, 0.004], [0.0, 0.0035, 0.0], grey, LAID);
    });
    (out, r.model(None))
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Everything there is can be made, whoever's home it is, and none of it is empty.
    #[test]
    fn every_place_can_be_made() {
        let full = |m: &Model| assert!(!m.idx.is_empty() && m.idx.iter().all(|i| (*i as usize) < m.points.len()));
        let (s, m) = hall();
        full(&m);
        assert!(s.lamps[1] > 0 && (s.lamps[0] + s.lamps[1]) as usize == m.idx.len());
        full(&lounge().1);
        (0..24).for_each(|k| full(&home(k).1));
        full(&props().1);
        for (s, t) in [(Shows::Sign, ""), (Shows::In(3), ""), (Shows::Whom(1), "CHRISTOPHER MONTGOMERY-VANCE")] {
            let m = screen(s, [[200, 120, 40], [20, 20, 60], [30, 20, 20]], t, "ROUND 1, PICK 3");
            full(&m);
            assert!(m.image.is_some());
        }
    }
}
