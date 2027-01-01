//! What a pilot has before them while their unit plays: a heavy dashboard in three parts with dials, switches, keys and
//! screens, a stick on each side, and the frame of the dome's screen round it; and what is round and behind them, for
//! whoever looks in. Models for [`russet_render::inset`]; the eye is at the origin, +x is ahead, y up, +z to their right.
//! And what its screens say, dot by dot.

use crate::canvas::lettering;
use crate::clay::{Clay, Look, Raw, Rgb, block, mix};
use crate::decor::{FLAT, GLOW, LAID, THIN};
use crate::unit::rod;
use crate::wear::{ZONES, an_arm, a_leg, SKULL, TRUNK};
use glam::{Mat3, Quat, Vec3};
use russet_render::inset::{Model, Piece};

const fn v(x: f32, y: f32, z: f32) -> Vec3 {
    Vec3::new(x, y, z)
}
const LAMP: Rgb = [240, 240, 240];
const BODY: Rgb = [58, 60, 70];
const DARK: Rgb = [30, 31, 38];
const BLACK: Rgb = [16, 17, 21];
const STEEL: Rgb = [124, 128, 142];

/// A part of the dashboard: its middle, and how it is turned (its own x towards the pilot, y up along it).
#[derive(Clone, Copy)]
pub struct Panel {
    at: Vec3,
    q: Quat,
}
impl Panel {
    /// So far round (degrees, to the right) and ahead, so high, and leaning back by so much.
    fn new(round: f32, ahead: f32, high: f32, lean: f32) -> Panel {
        let (s, c) = round.to_radians().sin_cos();
        let (h, k) = lean.to_radians().sin_cos();
        let (n, u) = (v(-k * c, h, -k * s), v(h * c, k, h * s));
        Panel { at: v(ahead * c, high, ahead * s), q: Quat::from_mat3(&Mat3::from_cols(n, u, n.cross(u))) }
    }
    /// To the right along it, up, and out of it.
    pub fn on(&self, a: f32, b: f32, out: f32) -> Vec3 {
        self.at + self.q * v(out, b, -a)
    }
}

/// Middle, left, right.
fn panels() -> [Panel; 3] {
    [Panel::new(0.0, 0.70, -0.365, 38.0), Panel::new(-39.0, 0.74, -0.340, 36.0), Panel::new(39.0, 0.74, -0.340, 36.0)]
}
/// Half as wide and high as each is.
const SIZE: [[f32; 2]; 3] = [[0.270, 0.165], [0.225, 0.165], [0.225, 0.165]];

/// Where the image of all screens has what: x, y, wide, high (dots).
pub const SHEET: [usize; 2] = [1024, 700];
const LOG: [usize; 4] = [0, 0, 520, 340];
const HEALTH: [usize; 4] = [528, 0, 340, 340];
const RADAR: [usize; 4] = [0, 350, 340, 340];
const WAVE: [usize; 4] = [350, 350, 300, 130];
const STATE: [usize; 4] = [350, 490, 300, 200];
const BARS: [usize; 4] = [660, 350, 360, 210];
/// The names under the dials, one above the other.
const NAMES: [usize; 4] = [660, 570, 180, 120];

/// Which panel a screen is on, where, half as wide and high, and what it shows.
const SCREENS: [(usize, [f32; 2], [f32; 2], [usize; 4]); 6] = [
    (0, [-0.118, 0.022], [0.100, 0.100], HEALTH),
    (0, [0.118, 0.022], [0.100, 0.100], RADAR),
    (1, [-0.012, 0.040], [0.158, 0.103], LOG),
    (2, [0.055, 0.080], [0.120, 0.070], BARS),
    (2, [-0.150, 0.095], [0.066, 0.044], STATE),
    (1, [0.092, -0.108], [0.085, 0.036], WAVE),
];
/// Which panel a dial is on, and where.
const DIALS: [(usize, [f32; 2]); 4] = [(2, [-0.150, -0.005]), (2, [-0.150, -0.100]), (2, [-0.050, -0.070]), (2, [0.050, -0.070])];
const DIAL: f32 = 0.036;
/// Switches that move: which panel, where.
const SWITCHES: [(usize, [f32; 2]); 10] = [
    (1, [-0.150, -0.085]), (1, [-0.120, -0.085]), (1, [-0.090, -0.085]), (1, [-0.060, -0.085]), (1, [-0.030, -0.085]),
    (2, [0.115, -0.050]), (2, [0.145, -0.050]), (2, [0.175, -0.050]), (0, [-0.040, -0.125]), (0, [0.040, -0.125]),
];
/// Where the sticks stand (left, right): as far off as arms reach that are still bent. How long one is up to the middle of
/// its grip, and how thick that is.
pub const STICKS: [Vec3; 2] = [v(0.270, -0.390, -0.165), v(0.270, -0.390, 0.165)];
const STICK: f32 = 0.130;
pub const THICK: f32 = 0.0165;
/// Where a pilot's neck is, and the floor under their feet.
pub const NECK: Vec3 = v(-0.050, -0.150, 0.0);
pub const FLOOR: f32 = -1.020;
/// The middle of the dome.
const MIDDLE: Vec3 = v(0.05, 0.04, 0.0);

#[derive(Clone, Copy, Default, Debug)]
pub struct Dash {
    body: [u32; 2],
    lamps: [u32; 2],
    /// Keys that are lit now and then, in three lots.
    keys: [[u32; 2]; 3],
    reds: [u32; 2],
    needle: [u32; 2],
    switch: [u32; 2],
    stick: [u32; 2],
    dome: [u32; 2],
    /// What is behind the pilot: the seat and the wall, what of that has the club's colour, and the dome's screen there.
    /// What stands on their right, where they get out: it sinks then.
    pub gate: [u32; 2],
    room: [u32; 2],
    cloth: [u32; 2],
    screen: [u32; 2],
}

/// What moves on it.
#[derive(Clone, Copy, Debug, Default)]
pub struct Moves {
    /// Each dial, 0 to 1.
    pub dials: [f32; 4],
    /// Which switches are up.
    pub switches: u32,
    /// How far each stick leans, ahead and to the right (-1 to 1).
    pub sticks: [[f32; 2]; 2],
    /// How bright the red lamps are, and the lots of keys.
    pub alarm: f32,
    pub keys: [f32; 3],
}

impl Dash {
    pub fn pieces(&self, model: u32, m: &Moves, color: Rgb) -> Vec<Piece> {
        let base = Piece { model, shine: 0.55, ..Default::default() };
        let tint = |by: f32| color.map(|c| c as f32 / 255.0 * by);
        let mut out = vec![Piece { part: self.body, ..base }, Piece { part: self.dome, ..base }, Piece { part: self.lamps, tint: tint(1.0), ..base }];
        out.extend((0..3).map(|k| Piece { part: self.keys[k], tint: tint(0.22 + 0.78 * m.keys[k]), ..base }));
        out.push(Piece { part: self.reds, tint: [0.30 + 0.70 * m.alarm, 0.05 + 0.10 * m.alarm, 0.05 + 0.08 * m.alarm], ..base });
        let p = panels();
        for ((panel, [a, b]), u) in DIALS.iter().zip(m.dials) {
            // (From lower left round to lower right.)
            let turn = p[*panel].q * Quat::from_rotation_x((130.0 - 260.0 * u.clamp(-0.02, 1.04)).to_radians());
            out.push(Piece { part: self.needle, at: p[*panel].on(*a, *b, 0.008), turn, ..base });
        }
        for (k, (panel, [a, b])) in SWITCHES.iter().enumerate() {
            let up = if m.switches >> k & 1 == 1 { 0.42 } else { -0.42 };
            out.push(Piece { part: self.switch, at: p[*panel].on(*a, *b, 0.004), turn: p[*panel].q * Quat::from_rotation_z(up), ..base });
        }
        for (at, s) in STICKS.into_iter().zip(m.sticks) {
            out.push(Piece { part: self.stick, at, turn: lean(s), ..base });
        }
        out.push(Piece { part: self.room, ..base });
        out.push(Piece { part: self.gate, ..base });
        out.push(Piece { part: self.cloth, tint: color.map(|c| 0.05 + 0.42 * c as f32 / 255.0), shine: 0.12, ..base });
        out
    }
    /// The same where it stands in a room: `at`, turned by `turn`; and what is on the right so far out of the way (0 to 1).
    pub fn stands(&self, model: u32, m: &Moves, color: Rgb, at: Vec3, turn: Quat, down: f32) -> Vec<Piece> {
        let mut out = self.pieces(model, m, color);
        out.retain(|p| p.part != self.dome);
        for p in &mut out {
            if p.part == self.gate {
                // (Round the upright through the middle, as the half of the dome it lies in does.)
                let q = Quat::from_rotation_y(-crate::pod::OPEN * down);
                (p.at, p.turn) = (MIDDLE - q * MIDDLE, q);
            } else if p.part == self.stick && p.at.z > 0.0 {
                p.at.y -= 0.72 * down;
            }
            (p.at, p.turn) = (at + turn * p.at, turn * p.turn);
        }
        out
    }
    /// The dome's screen behind the pilot, for whoever looks at them; `day`: how bright it is out there.
    pub fn behind(&self, model: u32, day: f32) -> Piece {
        Piece { model, part: self.screen, tint: [0.55 + 0.60 * day; 3], shine: 0.0, ..Default::default() }
    }
}

/// A hand round something upright as thick as [`THICK`], its middle at `at` and its own way up `q`: the wrist, where the
/// elbow goes, along the fingers, out of the back. `s`: 1 the right one, -1 the left; `more`: turned in further (radians).
pub fn held(at: Vec3, q: Quat, s: f32, more: f32) -> [Vec3; 4] {
    let (z, x) = (0.34 + more).sin_cos();
    let (f, b) = (q * v(x, 0.0, -s * z), q * v(z, 0.0, s * x));
    [at - f * 0.0975 + b * 0.0475, v(-0.45, -1.0, 0.75 * s), f, b]
}

/// How a stick stands that is pushed ahead and to the right.
fn lean([a, r]: [f32; 2]) -> Quat {
    Quat::from_rotation_z(-0.24 * a) * Quat::from_rotation_x(0.24 * r)
}
/// Where the grip of a stick is then, and which way it points.
pub fn grip(side: usize, s: [f32; 2]) -> (Vec3, Quat) {
    let q = lean(s);
    (STICKS[side] + q * Vec3::Y * STICK, q)
}

impl Clay {
    fn put(&mut self, p: &Panel, [a, b]: [f32; 2], half: [f32; 3], out: f32, c: Rgb, how: Look) {
        // (Half as thick, as high and as wide.)
        self.add(&block(Vec3::from(half), Vec3::ZERO, c).turned(p.q, p.on(a, b, out)), how);
    }
    fn knob(&mut self, p: &Panel, [a, b]: [f32; 2], r: f32, out: [f32; 2], c: Rgb, how: Look) {
        self.add(&rod(p.on(a, b, out[0]), p.on(a, b, out[1]), r, 20, c), how);
    }
}

/// All of it. What has a club's colour gets that later.
pub fn dash() -> (Dash, Model) {
    let mut lots: [Clay; 14] = Default::default();
    let [r, g, k0, k1, k2, red, needle, switch, stick, dome, gate, room, cloth, screen] = &mut lots;
    let p = panels();
    behind(room, gate, cloth, screen);
    for (i, p) in p.iter().enumerate() {
        let [w, h] = SIZE[i];
        // The part itself, a rim round it, screws in its corners.
        r.put(p, [0.0, 0.0], [0.030, h, w], -0.030, BODY, FLAT);
        r.put(p, [0.0, -0.02], [0.060, h + 0.05, w + 0.012], -0.110, DARK, FLAT);
        for s in [1.0f32, -1.0] {
            r.put(p, [0.0, s * (h - 0.006)], [0.009, 0.006, w], 0.002, mix(BODY, DARK, 0.5), FLAT);
            r.put(p, [s * (w - 0.006), 0.0], [0.009, h, 0.006], 0.002, mix(BODY, DARK, 0.5), FLAT);
            for t in [1.0f32, -1.0] {
                r.knob(p, [s * (w - 0.020), t * (h - 0.020)], 0.0045, [0.0, 0.003], STEEL, THIN);
            }
        }
        // (Seams between its plates.)
        r.put(p, [0.0, -h * 0.52], [0.0006, 0.0010, w - 0.012], 0.0004, BLACK, LAID);
    }
    for (panel, at, half, _) in SCREENS {
        let p = &p[panel];
        // A deep frame, and small keys along some of them.
        for (a, b, h, w) in [(0.0, half[1] + 0.006, 0.006, half[0] + 0.012), (0.0, -half[1] - 0.006, 0.006, half[0] + 0.012), (half[0] + 0.006, 0.0, half[1], 0.006), (-half[0] - 0.006, 0.0, half[1], 0.006)] {
            r.put(p, [at[0] + a, at[1] + b], [0.010, h, w], 0.004, DARK, FLAT);
        }
        r.put(p, at, [0.002, half[1], half[0]], 0.0, BLACK, LAID);
        if half[0] > 0.09 {
            let n = (half[0] / 0.022) as i32;
            for i in 0..n {
                let a = at[0] + (i as f32 - (n - 1) as f32 * 0.5) * 2.0 * half[0] / n as f32;
                let lot = [&mut *k0, &mut *k1, &mut *k2];
                lot.into_iter().nth((i * 5 % 3) as usize).unwrap().put(p, [a, at[1] - half[1] - 0.019], [0.0035, 0.0045, 0.0105], 0.002, LAMP, GLOW);
            }
        }
    }
    for (panel, at) in DIALS {
        let p = &p[panel];
        r.knob(p, at, DIAL + 0.005, [-0.004, 0.007], DARK, THIN);
        r.knob(p, at, DIAL, [-0.004, 0.0075], [22, 23, 28], THIN);
        for i in 0..11 {
            let t = (-130.0 + 26.0 * i as f32).to_radians();
            let d = [t.sin(), t.cos()];
            let long = if i % 5 == 0 { 0.0060 } else { 0.0034 };
            let c = Panel { at: p.on(at[0] + d[0] * (DIAL - 0.008), at[1] + d[1] * (DIAL - 0.008), 0.008), q: p.q * Quat::from_rotation_x(-t) };
            (if i > 8 { &mut *red } else { &mut *g }).put(&c, [0.0, 0.0], [0.0004, long, 0.0010], 0.0, LAMP, GLOW);
        }
        r.knob(p, at, 0.005, [0.0, 0.013], STEEL, THIN);
    }
    needle.add(&block(v(0.0007, 0.0145, 0.0011), v(0.0014, 0.0105, 0.0), [255, 246, 226]), GLOW);
    // Keys in a block on the right, knobs under them; a row of large keys on the left; a slide.
    for i in 0..4 {
        for j in 0..3 {
            let lot = [&mut *k0, &mut *k1, &mut *k2];
            let at = [0.112 + 0.026 * j as f32, -0.082 - 0.019 * i as f32];
            r.put(&p[2], at, [0.004, 0.0082, 0.0112], 0.002, DARK, FLAT);
            lot.into_iter().nth((i * 2 + j) % 3).unwrap().put(&p[2], at, [0.0022, 0.0060, 0.0088], 0.005, LAMP, GLOW);
        }
    }
    for i in 0..3 {
        r.knob(&p[2], [-0.050 + 0.050 * i as f32, -0.135], 0.011, [0.0, 0.013], [44, 45, 54], THIN);
        r.put(&p[2], [-0.050 + 0.050 * i as f32, -0.130], [0.0010, 0.005, 0.0010], 0.0135, LAMP, GLOW);
        red.knob(&p[1], [-0.150 + 0.034 * i as f32, -0.128], 0.0095, [0.0, 0.008], LAMP, GLOW);
        r.knob(&p[1], [-0.150 + 0.034 * i as f32, -0.128], 0.0125, [0.0, 0.0050], STEEL, THIN);
    }
    for i in 0..5 {
        let lot = [&mut *k0, &mut *k1, &mut *k2];
        lot.into_iter().nth(i % 3).unwrap().put(&p[1], [0.182, 0.110 - 0.034 * i as f32], [0.0035, 0.010, 0.0125], 0.003, LAMP, GLOW);
        r.put(&p[1], [0.182, 0.110 - 0.034 * i as f32], [0.003, 0.0130, 0.0155], 0.001, DARK, FLAT);
    }
    for (panel, at) in SWITCHES {
        r.knob(&p[panel], at, 0.0070, [0.0, 0.0030], STEEL, THIN);
        g.put(&p[panel], [at[0], at[1] + 0.017], [0.0006, 0.0016, 0.0040], 0.001, LAMP, GLOW);
    }
    switch.add(&rod(Vec3::ZERO, v(0.017, 0.0, 0.0), 0.0022, 10, STEEL), THIN);
    switch.add(&rod(v(0.015, 0.0, 0.0), v(0.021, 0.0, 0.0), 0.0034, 10, [196, 198, 208]), THIN);
    // Along the top: a cowl with three red keys behind glass, and a strip of light.
    let top = Panel { at: p[0].on(0.0, SIZE[0][1] + 0.012, -0.030), q: Quat::from_rotation_z(-0.30) * Quat::from_rotation_y(std::f32::consts::PI) };
    r.put(&top, [0.0, 0.0], [0.052, 0.015, SIZE[0][0] + 0.01], 0.0, mix(BODY, DARK, 0.30), FLAT);
    cloth.put(&top, [0.0, 0.0155], [0.040, 0.001, 0.055], 0.0, LAMP, LAID);
    for (i, p) in p.iter().enumerate().skip(1) {
        r.put(p, [0.0, SIZE[i][1] + 0.010], [0.038, 0.012, SIZE[i][0] + 0.006], -0.022, mix(BODY, DARK, 0.45), FLAT);
        g.put(p, [0.0, SIZE[i][1] - 0.0145], [0.0008, 0.0011, SIZE[i][0] - 0.035], 0.001, LAMP, GLOW);
    }
    g.put(&p[0], [0.0, SIZE[0][1] - 0.0145], [0.0008, 0.0011, SIZE[0][0] - 0.035], 0.001, LAMP, GLOW);
    for i in 0..3 {
        let a = -0.115 + 0.115 * i as f32;
        r.put(&p[0], [a, SIZE[0][1] + 0.014], [0.006, 0.0105, 0.031], 0.018, DARK, FLAT);
        red.put(&p[0], [a, SIZE[0][1] + 0.014], [0.004, 0.0070, 0.026], 0.022, LAMP, GLOW);
    }
    // Between the parts, and down to the floor.
    for s in [1.0f32, -1.0] {
        r.add(&block(v(0.030, 0.16, 0.012), Vec3::ZERO, DARK).turned(p[0].q * Quat::from_rotation_y(s * 0.33), p[0].on(s * (SIZE[0][0] + 0.024), -0.01, -0.030)), FLAT);
        // (On the right all of it is one part, with its own lamps.)
        let side = s > 0.0;
        let r = if side { &mut *gate } else { &mut *r };
        // The console a stick stands on: a shelf over the knees, a box beside them, keys and switches of its own.
        r.block([0.215, 0.022, 0.175], [0.330, -0.412, s * 0.290], mix(BODY, DARK, 0.35), FLAT);
        r.block([0.210, 0.004, 0.168], [0.330, -0.389, s * 0.290], mix(BODY, DARK, 0.12), FLAT);
        r.block([0.215, 0.026, 0.010], [0.330, -0.390, s * 0.470], DARK, FLAT);
        r.block([0.235, 0.270, 0.130], [0.330, -0.700, s * 0.350], mix(BODY, DARK, 0.65), FLAT);
        for i in 0..4 {
            (if side { &mut *r } else { &mut *k1 }).block([0.0085, 0.004, 0.0105], [0.440 - 0.026 * i as f32, -0.385, s * 0.425], if side { [150, 156, 176] } else { LAMP }, GLOW);
            (if side { &mut *r } else { &mut *k2 }).block([0.0085, 0.004, 0.0105], [0.440 - 0.026 * i as f32, -0.385, s * 0.398], if side { [90, 94, 110] } else { LAMP }, GLOW);
        }
        r.rod(0.042, 0.010, Vec3::Y, [STICKS[0].x, STICKS[0].y - 0.003, s * STICKS[1].z], BLACK, THIN);
        // The sides of the pod, up to the elbows.
        r.block([0.55, 0.20, 0.03], [0.25, -0.56, s * 0.63], mix(BODY, DARK, 0.6), FLAT);
        (if side { &mut *r } else { &mut *g }).block([0.50, 0.0016, 0.002], [0.25, -0.375, s * 0.598], if side { [150, 156, 176] } else { LAMP }, GLOW);
    }
    // A stick: a boot, a shaft, a grip with two keys on it.
    for (y, w) in [(0.010f32, 0.034f32), (0.024, 0.028), (0.036, 0.021)] {
        stick.rod(w, 0.007, Vec3::Y, [0.0, y, 0.0], BLACK, THIN);
    }
    stick.rod(0.009, 0.045, Vec3::Y, [0.0, 0.070, 0.0], STEEL, THIN);
    stick.rod(THICK, 0.056, Vec3::Y, [0.0, STICK, 0.0], [34, 35, 42], THIN);
    stick.rod(THICK + 0.004, 0.005, Vec3::Y, [0.0, STICK - 0.058, 0.0], BLACK, THIN);
    stick.block([0.026, 0.017, 0.026], [0.004, STICK + 0.070, 0.0], [52, 54, 64], FLAT);
    stick.rod(0.0075, 0.005, Vec3::Y, [0.010, STICK + 0.090, 0.009], [214, 52, 48], THIN);
    stick.rod(0.0060, 0.005, Vec3::Y, [0.010, STICK + 0.090, -0.011], [190, 192, 204], THIN);
    // The frame between the sections of the screen all round: thin dark lines far out.
    let way = |a: f32, e: f32| { let ((s, c), (h, k)) = (a.to_radians().sin_cos(), e.to_radians().sin_cos()); v(k * c, h, k * s) * 2.4 };
    for a in [-93.0f32, -31.0, 31.0, 93.0] {
        for i in 0..26 {
            let e = |i: i32| -34.0 + i as f32 * 4.5;
            dome.add(&rod(way(a, e(i)), way(a, e(i + 1)), 0.0033, 5, [10, 11, 16]), GLOW);
        }
    }
    for (e, step) in [(24.0f32, 4.0f32), (62.0, 6.0)] {
        for i in 0..(200.0 / step) as i32 {
            let a = |i: i32| -100.0 + i as f32 * step;
            dome.add(&rod(way(a(i), e), way(a(i + 1), e), 0.0033, 5, [10, 11, 16]), GLOW);
        }
    }
    let mut out = Dash::default();
    let mut all = Clay::default();
    let parts = [&mut out.body, &mut out.lamps].into_iter().chain(&mut out.keys).chain([&mut out.reds, &mut out.needle, &mut out.switch, &mut out.stick, &mut out.dome, &mut out.gate, &mut out.room, &mut out.cloth, &mut out.screen]);
    for (c, part) in lots.into_iter().zip(parts) {
        let (first, n) = (all.len(), all.points.len() as u32);
        *part = [first, c.len()];
        all.points.extend(c.points);
        all.idx.extend(c.idx.iter().map(|i| i + n));
    }
    let [w, h] = OUTSIDE;
    // (Nobody's colours: what is out there is far off, and the same for everybody.)
    let px = crate::pod::seen(w, h, [[96, 100, 118], [168, 170, 180]], [[72, 74, 90], [120, 122, 134]]);
    (out, all.model(Some((w as u32, h as u32, px))))
}

/// The picture on the dome's screen.
const OUTSIDE: [usize; 2] = [1024, 400];

/// Where the panels of the tub behind the pilot meet (degrees round, the first four on their right), how high it goes, and
/// how far it is from the middle: on the left, and on the right.
const TUB: [f32; 9] = [92.0, 114.0, 136.0, 158.0, 180.0, 202.0, 224.0, 246.0, 268.0];
const TUB_TOP: f32 = -11.0;
const TUB_R: [f32; 2] = [1.315, 1.345];

fn cloth_lamp(to: Option<&mut Clay>, at: Vec3, q: Quat) {
    if let Some(c) = to {
        c.turned_block([0.003, 0.009, 0.018], at, q, LAMP, GLOW);
    }
}

/// The seat, the wall behind it with what hums in there, the floor with its pedals, and the dome's screen over all that.
fn behind(r: &mut Clay, gate: &mut Clay, cloth: &mut Clay, screen: &mut Clay) {
    use std::f32::consts::TAU;
    let (n, f) = (NECK, FLOOR);
    // The seat: a shell, cushions, wings at the shoulders and beside the head, belts that hang ready.
    let hips = n.y - 0.345;
    r.block([0.215, 0.050, 0.190], [n.x + 0.045, hips - 0.150, 0.0], DARK, FLAT);
    r.add(&crate::pod::slab([[n.x - 0.13, f], [n.x + 0.16, f], [n.x + 0.13, hips - 0.19], [n.x - 0.17, hips - 0.19]], [-0.12, 0.12], BLACK), FLAT);
    cloth.block([0.205, 0.030, 0.165], [n.x + 0.050, hips - 0.095, 0.0], LAMP, FLAT);
    let tip = Quat::from_rotation_z(0.10);
    let back = |x: f32, y: f32, z: f32| v(n.x - 0.215, n.y - 0.10, 0.0) + tip * v(x, y, z);
    r.turned_block([0.050, 0.330, 0.185], back(-0.045, -0.02, 0.0), tip, DARK, FLAT);
    r.turned_block([0.038, 0.130, 0.120], back(-0.050, 0.420, 0.0), tip, mix(BODY, DARK, 0.4), FLAT);
    cloth.turned_block([0.022, 0.270, 0.135], back(0.010, -0.03, 0.0), tip, LAMP, FLAT);
    cloth.turned_block([0.020, 0.095, 0.090], back(-0.008, 0.420, 0.0), tip, LAMP, FLAT);
    for s in [1.0f32, -1.0] {
        r.turned_block([0.080, 0.190, 0.022], back(0.030, 0.080, s * 0.205), tip, mix(BODY, DARK, 0.25), FLAT);
        r.turned_block([0.070, 0.105, 0.018], back(-0.010, 0.420, s * 0.140), tip, mix(BODY, DARK, 0.25), FLAT);
        cloth.turned_block([0.006, 0.150, 0.020], back(0.036, 0.120, s * 0.075), tip, [150, 150, 150], FLAT);
        r.turned_block([0.008, 0.018, 0.026], back(0.046, 0.000, s * 0.075), tip, STEEL, FLAT);
        r.rod(0.012, 0.36, Vec3::Y, [n.x - 0.330, n.y + 0.16, s * 0.095], STEEL, THIN);
    }
    // The tub they sit in: it follows the dome all the way down, so that nothing of it reaches through the screen or out of
    // the pod. In flat panels, boxes and pipes on them, small lamps in the club's colour. (What is on their right goes round
    // behind the rest when it opens, like the half of the dome there, and lies a little farther out.)
    for (i, w) in TUB.windows(2).enumerate() {
        let right = w[1] <= 180.0;
        let (out, far) = if right { (&mut *gate, TUB_R[1]) } else { (&mut *r, TUB_R[0]) };
        let on = |a: f32, e: f32, in_: f32| -> (Vec3, Quat) {
            let d = crate::pod::way(a, e);
            let (s, c) = a.to_radians().sin_cos();
            let up = v(-d.y * c, e.to_radians().cos(), -d.y * s);
            (MIDDLE + d * (far - in_), Quat::from_mat3(&Mat3::from_cols(-d, up, (-d).cross(up))))
        };
        let (a, mid) = (w[0], (w[0] + w[1]) * 0.5);
        for (k, e) in [[-50.5f32, -31.0], [-31.0, TUB_TOP]].into_iter().enumerate() {
            let c = mix(BODY, DARK, [0.75, 0.45, 0.6, 0.3][(i * 3 + k) % 4]);
            let p = [[a, e[0]], [w[1], e[0]], [w[1], e[1]], [a, e[1]]].map(|[a, e]| MIDDLE + crate::pod::way(a, e) * far);
            // (Seen from the middle.)
            out.add(&Raw { at: p.to_vec(), tri: vec![([0, 1, 2], [c; 3]), ([0, 2, 3], [c; 3])], ..Default::default() }, FLAT);
        }
        // A seam where two of them meet, a rail along the top, and a line of light under it.
        let seam = |e: f32| MIDDLE + crate::pod::way(a, e) * (far - 0.004);
        out.add(&rod(seam(-50.0), seam(-31.0), 0.010, 5, BLACK), FLAT);
        out.add(&rod(seam(-31.0), seam(TUB_TOP), 0.010, 5, BLACK), FLAT);
        let along = |x: f32, e: f32, in_: f32| MIDDLE + crate::pod::way(x, e) * (far - in_);
        out.add(&rod(along(a, TUB_TOP, 0.012), along(w[1], TUB_TOP, 0.012), 0.022, 7, mix(STEEL, DARK, 0.25)), THIN);
        out.add(&rod(along(a + 2.0, TUB_TOP - 3.2, 0.014), along(w[1] - 2.0, TUB_TOP - 3.2, 0.014), 0.004, 4, [150, 156, 176]), GLOW);
        // A box on each, with slots, and a pipe beside it.
        let (at, q) = on(mid, -24.0, 0.035);
        out.turned_block([0.030, 0.150, 0.115], at, q, mix(BODY, DARK, [0.2, 0.6, 0.35, 0.7][i % 4]), FLAT);
        for k in 0..3 {
            out.turned_block([0.003, 0.007, 0.075], at + q * v(0.031, 0.070 - 0.030 * k as f32, 0.0), q, BLACK, LAID);
        }
        cloth_lamp(if right { None } else { Some(&mut *cloth) }, at + q * v(0.031, 0.115, 0.060), q);
        let (x, e) = on(a + 3.2, -42.0, 0.030);
        out.turned_block([0.014, 0.010, 0.030], x, e, STEEL, FLAT);
        out.add(&rod(along(a + 3.2, -44.0, 0.030), along(a + 3.2, -12.0, 0.030), [0.012, 0.017][i % 2], 6, mix(STEEL, DARK, 0.45)), THIN);
    }
    // What the dashboard stands on.
    r.block([0.080, 0.235, 0.200], [0.770, -0.785, 0.0], mix(BODY, DARK, 0.75), FLAT);
    r.block([0.090, 0.030, 0.210], [0.755, f + 0.030, 0.0], BLACK, FLAT);
    for (i, p) in panels().iter().enumerate().skip(1) {
        let at = p.on(0.0, -0.02, -0.17);
        // (Not so far off that its foot would stand outside the dome.)
        let flat = (at - MIDDLE) * v(1.0, 0.0, 1.0);
        let at = at + flat * ((0.725 / flat.length()).min(1.0) - 1.0);
        r.turned_block([0.070, 0.230, 0.090], v(at.x, -0.795, at.z), Quat::from_rotation_y(if i == 1 { 0.68 } else { -0.68 }), mix(BODY, DARK, 0.75), FLAT);
    }
    for s in [1.0f32, -1.0] {
        // Pedals.
        r.turned_block([0.075, 0.010, 0.048], v(n.x + 0.420, f + 0.055, s * 0.105), Quat::from_rotation_z(0.22), STEEL, FLAT);
        r.block([0.020, 0.030, 0.020], [n.x + 0.450, f + 0.025, s * 0.105], BLACK, FLAT);
    }
    let ring: Vec<[f32; 2]> = (0..28).map(|i| { let (s, q) = (i as f32 / 28.0 * TAU).sin_cos(); [MIDDLE.x + q * 0.835, s * 0.835] }).collect();
    r.laid(&ring, f, mix(DARK, BODY, 0.2), LAID);
    // The dome: its screen where the pilot doesn't look, and the frame between its sections.
    let by = MIDDLE - crate::pod::MID;
    let mut raw = crate::pod::cap(1.36, [92.0, 268.0], [TUB_TOP - 4.0, 90.0], 5.0, false, [0; 3], Some(&crate::pod::place));
    raw.at.iter_mut().for_each(|p| *p += by);
    screen.add(&raw, Look { crease: -1.0, ..GLOW });
    let way = |a: f32, e: f32| MIDDLE + crate::pod::way(a, e) * 1.345;
    for a in [98.0f32, 126.0, 162.0, 198.0, 234.0, 262.0] {
        for i in 0..20 {
            let e = |i: i32| TUB_TOP + i as f32 * 5.0;
            screen.add(&rod(way(a, e(i)), way(a, e(i + 1)), 0.0065, 5, [10, 11, 16]), GLOW);
        }
    }
    for e in [24.0f32, 58.0] {
        for i in 0..30 {
            let a = |i: i32| 92.0 + i as f32 * 5.87;
            screen.add(&rod(way(a(i), e), way(a(i + 1), e), 0.0065, 5, [10, 11, 16]), GLOW);
        }
    }
}

// ---- What its screens say -------------------------------------------------------------------------------------------

/// A line of the log: when (s), what was asked for, what came of it, and whether that was wrong.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Entry {
    pub at: f32,
    pub what: String,
    pub came: String,
    pub wrong: bool,
}

/// Somebody or something on the round screen: to the right, ahead (m), and what it is (0: theirs, 1: the others', 2: the ball).
pub type Blip = ([f32; 2], u8);

/// All that stands on them.
#[derive(Clone, Debug, Default)]
pub struct Says {
    pub color: Rgb,
    pub clock: f32,
    pub worn: [f32; ZONES],
    pub zaps: [f32; ZONES],
    /// Four bars: their names, and how much there is of each (0 to 1).
    pub bars: [(&'static str, f32); 4],
    pub log: Vec<Entry>,
    /// How far the newest line has come in (0 to 1).
    pub roll: f32,
    pub blips: Vec<Blip>,
    /// Lines across the field: how far ahead of them, and how they are turned.
    pub yards: [f32; 3],
    /// "3RD & 7", "12:40 Q2", and what they are doing.
    pub state: [String; 3],
    /// The last few seconds of what the unit draws (0 to 1).
    pub wave: Vec<f32>,
}

/// The picture all screens are cut from.
struct Sheet {
    px: Vec<u8>,
}
impl Sheet {
    fn dot(&mut self, x: i32, y: i32, c: Rgb, a: f32) {
        let [w, h] = SHEET.map(|n| n as i32);
        if x < 0 || y < 0 || x >= w || y >= h || a <= 0.0 {
            return;
        }
        let k = ((y * w + x) * 4) as usize;
        for i in 0..3 {
            self.px[k + i] = (self.px[k + i] as f32 + (c[i] as f32 - self.px[k + i] as f32) * a.min(1.0)) as u8;
        }
    }
    fn rect(&mut self, x: f32, y: f32, w: f32, h: f32, c: Rgb, a: f32) {
        for j in y.round() as i32..(y + h).round() as i32 {
            for i in x.round() as i32..(x + w).round() as i32 {
                self.dot(i, j, c, a);
            }
        }
    }
    fn frame(&mut self, x: f32, y: f32, w: f32, h: f32, c: Rgb, a: f32) {
        self.rect(x, y, w, 2.0, c, a);
        self.rect(x, y + h - 2.0, w, 2.0, c, a);
        self.rect(x, y, 2.0, h, c, a);
        self.rect(x + w - 2.0, y, 2.0, h, c, a);
    }
    /// A line, `t` wide, with soft edges.
    fn line(&mut self, a: [f32; 2], b: [f32; 2], t: f32, c: Rgb, k: f32) {
        let (dx, dy) = (b[0] - a[0], b[1] - a[1]);
        let l2 = (dx * dx + dy * dy).max(1e-6);
        let (x0, x1) = (a[0].min(b[0]) - t - 1.0, a[0].max(b[0]) + t + 1.0);
        let (y0, y1) = (a[1].min(b[1]) - t - 1.0, a[1].max(b[1]) + t + 1.0);
        for y in y0 as i32..=y1 as i32 {
            for x in x0 as i32..=x1 as i32 {
                let (px, py) = (x as f32 + 0.5 - a[0], y as f32 + 0.5 - a[1]);
                let u = ((px * dx + py * dy) / l2).clamp(0.0, 1.0);
                let d = (px - dx * u).hypot(py - dy * u);
                self.dot(x, y, c, k * (t * 0.5 + 0.5 - d).clamp(0.0, 1.0));
            }
        }
    }
    fn disc(&mut self, x: f32, y: f32, r: f32, inner: f32, c: Rgb, a: f32) {
        for j in (y - r - 1.0) as i32..=(y + r + 1.0) as i32 {
            for i in (x - r - 1.0) as i32..=(x + r + 1.0) as i32 {
                let d = (i as f32 + 0.5 - x).hypot(j as f32 + 0.5 - y);
                self.dot(i, j, c, a * (r + 0.5 - d).clamp(0.0, 1.0) * (d - inner + 0.5).clamp(0.0, 1.0));
            }
        }
    }
    /// Letters `high` dots tall, their middle at `y`; how wide they are.
    fn text(&mut self, t: &str, x: f32, y: f32, high: f32, c: Rgb, a: f32, to_left: bool) -> f32 {
        let (w, h, dots) = lettering(t, high);
        let x = if to_left { x - w as f32 } else { x };
        let top = y - high * 0.62 ;
        for (i, d) in dots.iter().enumerate().filter(|d| *d.1 > 0) {
            self.dot((x + (i % w) as f32) as i32, (top + (i / w) as f32) as i32, c, a * *d as f32 / 255.0);
        }
        let _ = h;
        w as f32
    }
}

const RED: Rgb = [255, 74, 58];
const AMBER: Rgb = [255, 184, 60];

/// What colour a part has that is so worn, where a whole one has this.
fn shade(c: Rgb, worn: f32) -> Rgb {
    if worn < 0.42 { mix(c, AMBER, (worn / 0.42).powi(2)) } else { mix(AMBER, RED, ((worn - 0.42) / 0.30).clamp(0.0, 1.0)) }
}

/// The screens, each a small picture on its panel. Their places never change, what is on them does.
pub fn screens(s: &Says) -> Model {
    let c = mix(s.color, [255; 3], 0.26);
    let (dim, back) = (mix(s.color, [10, 11, 15], 0.62), mix(s.color, [8, 9, 12], 0.90));
    let mut t = Sheet { px: [back[0], back[1], back[2], 255].repeat(SHEET[0] * SHEET[1]) };
    let at = |r: [usize; 4]| r.map(|x| x as f32);
    // ---- The log: the newest line at the bottom, those before it on their way up. ----
    {
        let [x, y, w, h] = at(LOG);
        let row = 33.0;
        let rows = 8;
        let first = s.log.len().saturating_sub(rows + 1);
        let shift = row * s.roll.clamp(0.0, 1.0);
        for (i, e) in s.log[first..].iter().enumerate() {
            let left = s.log.len() - first - i;
            let ly = y + h - 14.0 - left as f32 * row + row * 0.5 + (row - shift);
            if ly < y + 58.0 || ly > y + h - 16.0 {
                continue;
            }
            let ink = if e.wrong { RED } else { c };
            if e.wrong {
                t.rect(x + 8.0, ly - 15.0, w - 16.0, 30.0, RED, 0.20);
            }
            t.text(&format!("{:05.1}", e.at % 1000.0), x + 14.0, ly, 15.0, ink, 0.55, false);
            t.text(&e.what, x + 84.0, ly, 18.0, ink, 1.0, false);
            t.text(&e.came, x + w - 14.0, ly, 18.0, ink, if e.wrong { 1.0 } else { 0.75 }, true);
        }
        t.rect(x, y, w, 40.0, back, 1.0);
        t.rect(x + 8.0, y + 8.0, w - 16.0, 32.0, dim, 0.85);
        t.text("INPUT LOG", x + 18.0, y + 24.0, 18.0, c, 1.0, false);
        let bad = s.log.iter().filter(|e| e.wrong).count();
        t.text(&format!("{bad} ERRORS"), x + w - 18.0, y + 24.0, 18.0, if bad > 0 { RED } else { c }, 1.0, true);
    }
    // ---- How the unit is: a figure of its parts, and what is left of each. ----
    {
        let [x, y, w, h] = at(HEALTH);
        t.rect(x + 8.0, y + 8.0, w - 16.0, 32.0, dim, 0.85);
        t.text("UNIT", x + 18.0, y + 24.0, 18.0, c, 1.0, false);
        let least = s.worn.iter().copied().fold(0.0, f32::max);
        let word = if least >= 1.0 { "PART LOST" } else if least >= 0.72 { "CRITICAL" } else if least >= 0.42 { "DAMAGED" } else { "SOUND" };
        t.text(word, x + w - 18.0, y + 24.0, 18.0, shade(c, least), 1.0, true);
        let (mx, top) = (x + w * 0.5, y + 56.0);
        // (Seen from behind, as one sits in it: its right on the right.)
        let mut part = |z: usize, list: &[[f32; 4]]| {
            let worn = s.worn[z];
            let blink = worn >= 1.0 && (s.clock * 3.0).fract() < 0.45;
            let ink = shade(c, worn);
            for b in list {
                if worn < 1.0 {
                    t.rect(mx + b[0], top + b[1], b[2], b[3], ink, 0.26 + 0.74 * s.zaps[z].min(1.0));
                }
                t.frame(mx + b[0], top + b[1], b[2], b[3], ink, if blink { 0.25 } else { 1.0 });
            }
        };
        part(SKULL, &[[-17.0, 0.0, 34.0, 32.0]]);
        part(TRUNK, &[[-34.0, 38.0, 68.0, 52.0], [-25.0, 94.0, 50.0, 24.0]]);
        for (side, s_) in [(0usize, 1.0f32), (1, -1.0)] {
            let f = |x: f32, w: f32| if s_ > 0.0 { x } else { -x - w };
            part(an_arm(side), &[[f(40.0, 20.0), 40.0, 20.0, 46.0], [f(43.0, 17.0), 90.0, 17.0, 42.0], [f(42.0, 19.0), 136.0, 19.0, 18.0]]);
            part(a_leg(side), &[[f(4.0, 24.0), 122.0, 24.0, 52.0], [f(6.0, 20.0), 178.0, 20.0, 52.0], [f(4.0, 28.0), 234.0, 28.0, 14.0]]);
        }
        for (z, name, side, ly) in [(SKULL, "HEAD", 1.0f32, 12.0f32), (TRUNK, "BODY", -1.0, 12.0), (an_arm(0), "R ARM", 1.0, 82.0), (an_arm(1), "L ARM", -1.0, 82.0), (a_leg(0), "R LEG", 1.0, 190.0), (a_leg(1), "L LEG", -1.0, 190.0)] {
            let ink = shade(c, s.worn[z]);
            let ex = if side > 0.0 { x + w - 16.0 } else { x + 16.0 };
            t.text(name, ex, top + ly, 14.0, ink, 0.7, side > 0.0);
            let left = ((1.0 - s.worn[z]).max(0.0) * 100.0).round();
            t.text(&if s.worn[z] >= 1.0 { "LOST".into() } else { format!("{left:.0}") }, ex, top + ly + 25.0, 25.0, ink, 1.0, side > 0.0);
        }
        let _ = h;
    }
    // ---- Who is round it. ----
    {
        let [x, y, w, h] = at(RADAR);
        let (mx, my, r) = (x + w * 0.5, y + h * 0.5, w * 0.5 - 12.0);
        let reach = 24.0;
        let on = |p: [f32; 2]| [mx + p[0] / reach * r, my - p[1] / reach * r];
        // The lines of the field, every five yards.
        let [ahead, sn, cs] = s.yards;
        for i in -7..8 {
            let d = i as f32 * 4.572 + ahead;
            // (A line across the field, seen turned.)
            let half2 = reach * reach - d * d;
            if half2 > 0.0 {
                let half = half2.sqrt();
                let f = |u: f32| on([d * sn + u * cs, d * cs - u * sn]);
                t.line(f(-half), f(half), 1.4, dim, 0.75);
            }
        }
        for k in 1..4 {
            let q = r * k as f32 / 3.0;
            t.disc(mx, my, q, q - 2.0, c, if k == 3 { 0.9 } else { 0.35 });
        }
        t.line([mx, my - r], [mx, my + r], 1.2, c, 0.25);
        t.line([mx - r, my], [mx + r, my], 1.2, c, 0.25);
        // The hand that goes round, and what it leaves behind.
        for i in 0..26 {
            let a = s.clock * 2.4 - i as f32 * 0.024;
            t.line([mx, my], [mx + a.sin() * r, my - a.cos() * r], 2.0, c, 0.42 * (1.0 - i as f32 / 26.0).powi(2));
        }
        for (p, what) in &s.blips {
            let d = p[0].hypot(p[1]);
            if d > reach {
                continue;
            }
            let [bx, by] = on(*p);
            match what {
                0 => t.disc(bx, by, 5.0, 0.0, c, 1.0),
                1 => { t.line([bx - 5.0, by - 5.0], [bx + 5.0, by + 5.0], 2.6, RED, 1.0); t.line([bx - 5.0, by + 5.0], [bx + 5.0, by - 5.0], 2.6, RED, 1.0) }
                _ => { t.disc(bx, by, 8.0, 5.5, [255, 250, 236], 1.0); t.disc(bx, by, 3.0, 0.0, [255, 250, 236], 1.0) }
            }
        }
        for (a, b) in [([0.0, -9.0], [6.0, 7.0]), ([0.0, -9.0], [-6.0, 7.0]), ([-6.0, 7.0], [6.0, 7.0])] {
            t.line([mx + a[0], my + a[1]], [mx + b[0], my + b[1]], 2.4, [255, 250, 236], 1.0);
        }
    }
    // ---- What it draws, over the last seconds. ----
    {
        let [x, y, w, h] = at(WAVE);
        for i in 1..6 {
            t.rect(x + w * i as f32 / 6.0, y, 1.0, h, dim, 0.6);
        }
        t.rect(x, y + h * 0.5, w, 1.0, dim, 0.6);
        let n = s.wave.len();
        for (i, p) in s.wave.windows(2).enumerate() {
            let f = |k: usize, u: f32| [x + 6.0 + (w - 12.0) * k as f32 / (n - 1).max(1) as f32, y + h - 14.0 - (h - 28.0) * u.clamp(0.0, 1.0)];
            t.line(f(i, p[0]), f(i + 1, p[1]), 2.4, c, 0.95);
        }
        t.text("LOAD", x + 12.0, y + 16.0, 14.0, c, 0.7, false);
    }
    // ---- The down, the clock, what they do. ----
    {
        let [x, y, w, h] = at(STATE);
        t.text(&s.state[0], x + 14.0, y + 42.0, 40.0, c, 1.0, false);
        t.text(&s.state[1], x + 14.0, y + 104.0, 30.0, c, 0.8, false);
        t.rect(x + 8.0, y + h - 56.0, w - 16.0, 48.0, dim, 0.85);
        t.text(&s.state[2], x + 18.0, y + h - 32.0, 26.0, [255, 250, 236], 1.0, false);
    }
    // ---- What is left of what runs out. ----
    {
        let [x, y, w, _] = at(BARS);
        for (i, (name, u)) in s.bars.iter().enumerate() {
            let ly = y + 30.0 + 50.0 * i as f32;
            let ink = if *u < 0.25 { RED } else if *u < 0.5 { AMBER } else { c };
            t.text(name, x + 12.0, ly, 19.0, c, 0.85, false);
            for k in 0..20 {
                let on = (k as f32 + 0.5) / 20.0 < *u;
                t.rect(x + 108.0 + k as f32 * (w - 118.0) / 20.0, ly - 13.0, (w - 118.0) / 20.0 - 3.0, 26.0, if on { ink } else { dim }, if on { 0.95 } else { 0.5 });
            }
        }
    }
    {
        let [x, y, w, h] = at(NAMES);
        for (i, n) in ["SPEED", "ENERGY", "STRAIN", "HEAT"].into_iter().enumerate() {
            let ly = y + h * (i as f32 + 0.5) / 4.0;
            let (tw, _, _) = lettering(n, 17.0);
            t.text(n, x + (w - tw as f32) * 0.5, ly, 17.0, c, 0.9, false);
        }
    }
    let mut r = Clay::default();
    let p = panels();
    let mut quad = |panel: usize, at: [f32; 2], half: [f32; 2], [x, y, w, h]: [f32; 4], out: f32| {
        let p = &p[panel];
        let q = |a: f32, b: f32| p.on(at[0] + a * half[0], at[1] + b * half[1], out);
        let mut raw = crate::clay::Raw { at: vec![q(-1.0, -1.0), q(1.0, -1.0), q(1.0, 1.0), q(-1.0, 1.0)], tri: vec![([0, 1, 2], [[0; 3]; 3]), ([0, 2, 3], [[0; 3]; 3])], uv: vec![] };
        raw.uv = [(0.0, 1.0), (1.0, 1.0), (1.0, 0.0), (0.0, 0.0)].map(|(a, b)| glam::Vec2::new((x + 1.0 + a * (w - 2.0)) / SHEET[0] as f32, (y + 1.0 + b * (h - 2.0)) / SHEET[1] as f32)).to_vec();
        crate::clay::turn_to(&mut raw, p.q * Vec3::X);
        r.add(&raw, GLOW);
    };
    for (panel, at_, half, cut) in SCREENS {
        quad(panel, at_, half, at(cut), 0.0028);
    }
    for (i, (panel, [a, b])) in DIALS.into_iter().enumerate() {
        let [x, y, w, h] = at(NAMES);
        quad(panel, [a, b - DIAL * 0.62], [0.0225, 0.0062], [x + 36.0, y + h * i as f32 / 4.0, w - 72.0, h / 4.0], 0.0082);
    }
    r.model(Some((SHEET[0] as u32, SHEET[1] as u32, t.px)))
}

#[cfg(test)]
mod tests {
    use super::*;

    /// What stands on the screens is written quickly enough to change ten times a second, and lies inside its picture.
    #[test]
    fn the_screens_are_quick() {
        let s = Says {
            color: [90, 60, 200], log: (0..30).map(|i| Entry { at: i as f32, what: "JUKE LEFT".into(), came: "OK".into(), wrong: i % 4 == 0 }).collect(), roll: 1.0,
            blips: (0..22).map(|i| ([i as f32 - 11.0, i as f32 * 0.7], (i % 2) as u8)).collect(), yards: [1.0, 0.3, 0.95], state: ["3RD & 7".into(), "12:40 Q2".into(), "RUNNING".into()],
            wave: (0..60).map(|i| (i as f32 * 0.3).sin().abs()).collect(), bars: [("ENERGY", 0.7); 4], ..Default::default()
        };
        let t = std::time::Instant::now();
        for _ in 0..5 {
            screens(&s);
        }
        println!("{:?} each", t.elapsed() / 5);
        let (d, m) = dash();
        println!("{} points, {} triangles, {d:?}", m.points.len(), m.idx.len() / 3);
        for (_, _, _, [x, y, w, h]) in SCREENS {
            assert!(x + w <= SHEET[0] && y + h <= SHEET[1]);
        }
    }

    /// Nothing of the cockpit reaches through the dome's screen, which then would seem to come in through the walls.
    #[test]
    fn all_of_it_is_inside_the_dome() {
        let (d, m) = dash();
        let parts = [("body", d.body), ("lamps", d.lamps), ("reds", d.reds), ("gate", d.gate), ("room", d.room), ("cloth", d.cloth)];
        for (name, [first, n]) in parts {
            let far = m.idx[first as usize..(first + n) as usize].iter().map(|i| Vec3::from(m.points[*i as usize].pos)).max_by(|a, b| a.distance(MIDDLE).total_cmp(&b.distance(MIDDLE))).unwrap();
            assert!(far.distance(MIDDLE) < 1.358, "{name} at {far}: {:.3} m", far.distance(MIDDLE));
        }
        // The panels of the tub look inwards.
        for [first, n] in [d.gate, d.room] {
            let t = &m.idx[first as usize..(first + n) as usize];
            let large = t.chunks_exact(3).map(|t| std::array::from_fn::<_, 3, _>(|k| Vec3::from(m.points[t[k] as usize].pos))).filter(|[a, b, c]| (*b - *a).cross(*c - *a).length() > 0.15 && a.x.max(b.x).max(c.x) < MIDDLE.x && a.distance(MIDDLE) > 1.30);
            let n = large.inspect(|[a, b, c]| assert!((*b - *a).cross(*c - *a).dot(MIDDLE - *a) > 0.0)).count();
            assert!(n >= 12, "{n}");
        }
    }
}
