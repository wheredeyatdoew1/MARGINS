//! Where a pilot sits while their unit plays: a closed dome whose inside is one screen in sections, a heavy console round
//! the seat, and half of the dome that turns back along the other half when somebody gets in or out. And the bay under
//! the stands where a club's pods stand. Models for [`russet_render::inset`]. In a pod +x is ahead, y up, +z their right,
//! which is where it opens; in the bay +x is towards whoever looks, left on the screen +z.

use crate::clay::{Clay, Raw, Rgb, block, mix};
use crate::decor::{FLAT, GLOW, LAID, THIN};
use crate::forge::Paint;
use crate::unit;
use glam::{Quat, Vec2, Vec3};
use russet_render::inset::{Model, Piece};

const fn v(x: f32, y: f32, z: f32) -> Vec3 {
    Vec3::new(x, y, z)
}
/// The middle of the dome, and how far its screen is from there.
pub const MID: Vec3 = v(0.10, 1.30, 0.0);
pub const WIDE: f32 = 1.36;
/// Where somebody sits in it: their feet are so high.
pub const FLOOR: f32 = 0.24;
/// The lowest its screen goes (degrees up).
const LOW: f32 = -51.0;
/// So far the open half turns back at the most (radians).
pub const OPEN: f32 = 2.85;
/// What is lit in the colour of a club is made in this and tinted later.
const LAMP: Rgb = [240, 240, 240];
const SHELL: Rgb = [62, 64, 74];
const DARK: Rgb = [30, 31, 38];
const STEEL: Rgb = [104, 107, 122];

/// What it is made of: the half that stays, the half that turns, the screen in each, what shines in the club's colour,
/// and the arm rest that sinks into the floor for whoever leaves.
#[derive(Clone, Copy, Default, Debug)]
pub struct Pod {
    base: [u32; 2],
    base_lamps: [u32; 2],
    wall: [u32; 2],
    door: [u32; 2],
    door_lamps: [u32; 2],
    gate: [u32; 2],
    rest: [u32; 2],
}

impl Pod {
    /// It where it stands, so far open and its arm rest so far down (0 to 1), its screen so bright.
    pub fn pieces(&self, model: u32, at: Vec3, yaw: f32, open: f32, down: f32, on: f32, color: Rgb) -> [Piece; 7] {
        let turn = Quat::from_rotation_y(yaw);
        let base = Piece { model, at, turn, shine: 0.8, ..Default::default() };
        let tint = color.map(|c| c as f32 / 255.0 * (0.25 + 0.75 * on));
        // (Round the upright through its middle.)
        let q = Quat::from_rotation_y(-OPEN * open);
        let to = turn * (MID - q * MID);
        let door = Piece { at: at + to, turn: turn * q, ..base };
        let screen = Piece { cells: [[0.0; 2], [0.0, 0.5]], mix: 1.0 - on, ..base };
        [
            Piece { part: self.base, ..base },
            Piece { part: self.base_lamps, tint, ..base },
            Piece { part: self.wall, ..screen },
            Piece { part: self.door, ..door },
            Piece { part: self.door_lamps, tint, ..door },
            Piece { part: self.gate, at: door.at, turn: door.turn, ..screen },
            Piece { part: self.rest, at: at - Vec3::Y * 0.37 * down, ..base },
        ]
    }
}

/// Ahead, so far round (degrees, to their right) and up.
pub fn way(a: f32, e: f32) -> Vec3 {
    let ((s, c), (h, k)) = (a.to_radians().sin_cos(), e.to_radians().sin_cos());
    v(k * c, h, k * s)
}

/// A stretch of a ball round [`MID`]. `out`: seen from outside. `uv`: where in the image a way lies.
pub(crate) fn cap(r: f32, [a, b]: [f32; 2], [lo, hi]: [f32; 2], step: f32, out: bool, c: Rgb, uv: Option<&dyn Fn(f32, f32) -> Vec2>) -> Raw {
    let n = (((b - a) / step).ceil() as usize).max(1);
    let m = (((hi - lo) / step).ceil() as usize).max(1);
    let mut raw = Raw::default();
    for i in 0..=m {
        for j in 0..=n {
            let (x, e) = (a + (b - a) * j as f32 / n as f32, lo + (hi - lo) * i as f32 / m as f32);
            raw.at.push(MID + way(x, e) * r);
            if let Some(f) = uv {
                raw.uv.push(f(x, e));
            }
        }
    }
    let w = n as u32 + 1;
    for i in 0..m as u32 {
        for j in 0..n as u32 {
            let q = i * w + j;
            for t in [[q, q + w, q + 1], [q + 1, q + w, q + w + 1]] {
                raw.tri.push((if out { t } else { [t[0], t[2], t[1]] }, [c; 3]));
            }
        }
    }
    raw
}

/// A band between two balls, along an upright line or a level one, seen from every side.
fn band(ways: impl Fn(f32) -> Vec3, side: impl Fn(f32) -> Vec3, r: [f32; 2], half: f32, n: usize, c: Rgb) -> Raw {
    let mut raw = Raw::default();
    for k in 0..=n {
        let u = k as f32 / n as f32;
        let (d, s) = (ways(u), side(u) * half);
        for p in [d * r[0] - s, d * r[1] - s, d * r[1] + s, d * r[0] + s] {
            raw.at.push(MID + p);
        }
    }
    for k in 0..n as u32 {
        for i in 0..4u32 {
            let (a, b) = (k * 4 + i, k * 4 + (i + 1) % 4);
            raw.tri.push(([a, b, a + 4], [c; 3]));
            raw.tri.push(([b, b + 4, a + 4], [c; 3]));
        }
    }
    // (Whichever way round that came out, its faces look away from its middle line.)
    let mid: Vec<Vec3> = raw.at.chunks(4).map(|q| (q[0] + q[1] + q[2] + q[3]) * 0.25).collect();
    let [x, y, z] = raw.tri[0].0.map(|i| raw.at[i as usize]);
    if (y - x).cross(z - x).dot((x + y) * 0.5 - mid[0]) < 0.0 {
        raw.tri.iter_mut().for_each(|t| t.0.swap(1, 2));
    }
    raw
}

/// Something with flat faces between two outlines of four corners each.
pub(crate) fn wedge(a: [Vec3; 4], b: [Vec3; 4], c: Rgb) -> Raw {
    let mut raw = Raw { at: a.into_iter().chain(b).collect(), ..Default::default() };
    let mut quad = |q: [u32; 4]| {
        raw.tri.push(([q[0], q[1], q[2]], [c; 3]));
        raw.tri.push(([q[0], q[2], q[3]], [c; 3]));
    };
    quad([3, 2, 1, 0]);
    quad([4, 5, 6, 7]);
    for i in 0..4 {
        let j = (i + 1) % 4;
        quad([i, j, j + 4, i + 4]);
    }
    let mid = raw.at.iter().sum::<Vec3>() / 8.0;
    for t in &mut raw.tri {
        let [x, y, z] = t.0.map(|i| raw.at[i as usize]);
        if (y - x).cross(z - x).dot((x + y + z) / 3.0 - mid) < 0.0 {
            t.0.swap(1, 2);
        }
    }
    raw
}
/// The same from what it looks like from the side (x and y), between two depths, narrower or wider at the far end.
pub(crate) fn slab(side: [[f32; 2]; 4], z: [f32; 2], c: Rgb) -> Raw {
    wedge(side.map(|p| v(p[0], p[1], z[0])), side.map(|p| v(p[0], p[1], z[1])), c)
}

impl Clay {
    pub(crate) fn turned_block(&mut self, half: [f32; 3], at: Vec3, q: Quat, c: Rgb, how: crate::clay::Look) {
        self.add(&block(Vec3::from(half), Vec3::ZERO, c).turned(q, at), how);
    }
}

/// The screen as it lies in the image: round once, from [`LOW`] up to right above.
pub(crate) fn place(a: f32, e: f32) -> Vec2 {
    Vec2::new((a.rem_euclid(360.0) / 360.0).clamp(0.0005, 0.9995), 0.5 * (0.002 + 0.996 * (90.0 - e) / (90.0 - LOW)))
}

/// What a unit sees at night, all round it: the lamps, the stands, the field with its lines, and others on it.
pub(crate) fn seen(w: usize, h: usize, home: [Rgb; 2], others: [Rgb; 2]) -> Vec<u8> {
    use rayon::prelude::*;
    let f = |x: f32| x - x.floor();
    let hash = |x: i32, y: i32| {
        let mut z = (x as u32).wrapping_mul(0x9e37_79b9) ^ (y as u32).wrapping_mul(0x85eb_ca6b);
        z = (z ^ (z >> 15)).wrapping_mul(0x2c1b_3c6d);
        ((z ^ (z >> 12)) & 0xffff) as f32 / 65535.0
    };
    let soft = |a: f32, b: f32, x: f32| { let u = ((x - a) / (b - a)).clamp(0.0, 1.0); u * u * (3.0 - 2.0 * u) };
    // (Others: which way, how far, whose.)
    let men: Vec<(f32, f32, bool)> = (0..15).map(|i| (hash(i, 7) * 330.0 - 165.0, 5.0 + 22.0 * hash(i, 9), i % 2 == 0)).collect();
    let mut px = vec![255u8; w * h * 4];
    px.par_chunks_exact_mut(w * 4).enumerate().for_each(|(y, row)| {
        let e = 90.0 - (y as f32 + 0.5) / h as f32 * (90.0 - LOW);
        for x in 0..w {
            let a = (x as f32 + 0.5) / w as f32 * 360.0;
            let d = way(a, e);
            let mut c;
            if e > 0.0 {
                // The sky, paler over the lamps; the stands under it.
                c = v(12.0, 20.0, 46.0).lerp(v(46.0, 66.0, 116.0), (1.0 - e / 70.0).max(0.0).powi(2));
                let rim = 27.0 + 5.0 * (a.to_radians() * 2.0).cos();
                if e < rim {
                    let row = (e / 1.6).floor() as i32;
                    let who = hash((a / 0.9) as i32, row);
                    let shirt = if who < 0.45 { home[0] } else if who < 0.62 { home[1] } else if who < 0.80 { others[0] } else { [70, 66, 80] };
                    let lit = 0.35 + 0.45 * hash((a / 0.9) as i32 + 991, row);
                    c = Vec3::from(shirt.map(|x| x as f32)) * lit * if row % 5 == 4 { 0.3 } else { 1.0 };
                    // (From far off they are one colour more than many.)
                    c = c.lerp(Vec3::from(mix(home[0], [60, 58, 74], 0.55).map(|x| x as f32)) * 0.55, 0.45);
                    if (e - rim + 1.2).abs() < 1.2 {
                        c = v(24.0, 26.0, 36.0);
                    }
                }
                let ring = (e - 11.0 - 1.5 * (a.to_radians() * 2.0).cos()).abs();
                c = c.lerp(Vec3::from(mix(home[0], [255; 3], 0.45).map(|x| x as f32)), 0.9 * soft(1.0, 0.7, ring));
                let lamp = (f(a / 45.0 + 0.5) - 0.5) * 45.0;
                let up = e - rim - 5.0;
                let off = Vec2::new(lamp * e.to_radians().cos() * 0.45, up).length();
                c += v(255.0, 250.0, 236.0) * (soft(2.8, 1.8, off) + 0.40 * (-off * 0.20).exp());
            } else {
                // The field.
                let t = 1.7 / (-d.y).max(0.004);
                let (gx, gz) = (d.x * t + 2.0, d.z * t);
                let far = (t / 60.0).min(1.0);
                let mow = if f(gx / 9.144) < 0.5 { 1.0 } else { 0.84 };
                c = v(48.0, 116.0, 56.0) * mow;
                c = c.lerp(v(66.0, 108.0, 92.0), far * 0.7);
                let width = 0.06 + t * 0.003;
                let line = (f(gx / 4.572 + 0.5) - 0.5).abs() * 4.572;
                let side = (gz.abs() - 24.4).abs();
                let hash_ = ((f(gx / 0.9144 + 0.5) - 0.5).abs() * 0.9144).max((gz.abs() - 2.8).abs() - 0.3);
                let much = soft(width * 1.6, width * 0.8, line).max(soft(0.9, 0.7, side)).max(0.8 * soft(width, width * 0.5, hash_));
                if gz.abs() < 25.3 {
                    c = c.lerp(v(222.0, 230.0, 226.0), much * (1.0 - 0.75 * far));
                } else {
                    c = v(46.0, 50.0, 62.0);
                }
            }
            for (at, far, ours) in &men {
                let k = (a - at + 540.0).rem_euclid(360.0) - 180.0;
                let (across, up) = (k.to_radians() * far * e.to_radians().cos(), 1.7 + (e.to_radians().tan() * far));
                // (Two legs, a body, a head.)
                let on = up > 0.0 && (up < 0.9 && (across.abs() - 0.16).abs() < 0.11 || (0.85..1.55).contains(&up) && across.abs() < 0.36 - 0.10 * ((1.5 - up) / 0.7).abs() || Vec2::new(across, up - 1.72).length() < 0.17);
                if on {
                    let p = if *ours { home } else { others };
                    let k = if (0.85..1.55).contains(&up) { p[0] } else { mix(p[0], [20, 20, 28], 0.65) };
                    c = Vec3::from(k.map(|x| x as f32)) * (0.75 + 0.35 * (up / 1.8));
                }
            }
            // (Made of rows of lamps: hardly to be seen.)
            c = c * 1.02 + Vec3::splat(4.0);
            for i in 0..3 {
                row[x * 4 + i] = c[i].clamp(0.0, 255.0) as u8;
            }
        }
    });
    px
}

const IMAGE: [usize; 2] = [1536, 600];

/// The upright lines of the screen's sections (degrees round) and the level ones (up).
const LINES: [f32; 5] = [18.0, 54.0, 90.0, 126.0, 162.0];
const LEVELS: [f32; 3] = [-14.0, 24.0, 58.0];

/// One half of the dome: from outside in plates, with its edge; from inside a screen. `s`: 1 the half that turns.
fn half(r: &mut Clay, g: &mut Clay, screen: &mut Clay, s: f32, paint: &Paint) {
    let round = |a: f32| if s > 0.0 { a } else { a + 180.0 };
    let (inner, outer) = if s > 0.0 { (1.410, 1.470) } else { (1.360, 1.398) };
    screen.add(&cap(inner, [round(0.0), round(180.0)], [LOW, 90.0], 5.0, false, [0; 3], Some(&place)), crate::clay::Look { crease: -1.0, ..GLOW });
    let main = mix(paint.base, DARK, 0.25);
    // What the plates lie on, and then those, with gaps between them.
    r.add(&cap(outer - 0.014, [round(0.0), round(180.0)], [LOW, 90.0], 6.0, true, [16, 17, 22], None), crate::clay::Look { crease: 0.2, ..LAID });
    let rows = [LOW, -22.0, 8.0, 38.0, 66.0, 88.0];
    for (i, e) in rows.windows(2).enumerate() {
        let n = [5, 5, 5, 4, 2][i];
        for j in 0..n {
            let wide = 180.0 / n as f32;
            let gap = 0.45 / e[0].abs().min(e[1].abs()).to_radians().cos().max(0.3);
            let (a, b) = (round(j as f32 * wide) + gap, round((j + 1) as f32 * wide) - gap);
            let k = (i * 7 + j * 5 + (s > 0.0) as usize * 3) % 6;
            let c = if i == 2 && s > 0.0 && j == 2 || i == 0 && k == 2 { main } else { mix(SHELL, DARK, [0.10, 0.32, 0.0, 0.45, 0.22, 0.38][k]) };
            r.add(&cap(outer, [a, b], [e[0] + 0.45, e[1] - 0.45], 6.0, true, c, None), crate::clay::Look { crease: 0.6, ..LAID });
            // (Some have a grille, or a hatch with a lamp.)
            if k == 1 && i > 0 && i < 4 {
                for q in 0..5 {
                    let e = e[0] + 6.0 + q as f32 * 2.2;
                    r.add(&cap(outer + 0.004, [a + 5.0, a + wide * 0.45], [e, e + 1.1], 6.0, true, [18, 19, 24], None), LAID);
                }
            } else if k == 3 {
                g.add(&cap(outer + 0.004, [b - 7.0, b - 3.0], [e[1] - 4.5, e[1] - 3.2], 6.0, true, LAMP, None), GLOW);
            }
        }
    }
    // The edge where the halves meet, with a line of light in it.
    for a in [0.0f32, 180.0] {
        let e = |u: f32| LOW + (90.0 - LOW) * u;
        r.add(&band(|u| way(a, e(u)), |_| v(0.0, 0.0, 1.0), [inner - 0.004, outer + 0.006], 0.022, 30, STEEL), FLAT);
        g.add(&band(|u| way(a, e(u) - 0.0), |_| v(0.0, 0.0, 1.0), [outer + 0.004, outer + 0.012], 0.008, 30, LAMP), GLOW);
    }
    // The lines between its sections: fine from inside.
    for a in LINES {
        r.add(&band(|u| way(round(a), LOW + (90.0 - LOW) * u), |_| way(round(a) + 90.0, 0.0), [inner - 0.006, inner - 0.002], 0.0055, 26, [8, 9, 14]), GLOW);
    }
    for e in LEVELS {
        r.add(&band(|u| way(round(180.0 * u), e), |_| Vec3::Y, [inner - 0.006, inner - 0.002], 0.0055, 30, [8, 9, 14]), GLOW);
    }
    // (Small marks along the horizon.)
    for i in 0..18 {
        let a = round(5.0 + i as f32 * 10.0);
        r.add(&cap(inner - 0.008, [a - 0.35, a + 0.35], [1.0, if i % 3 == 1 { 5.5 } else { 3.2 }], 6.0, false, [92, 255, 138], None), GLOW);
    }
}

/// A club's pod, on whose screens it plays against those `others`.
pub fn pod(paint: &Paint, others: &Paint) -> (Pod, Model) {
    let (mut base, mut lamps, mut wall) = (Clay::default(), Clay::default(), Clay::default());
    let (mut door, mut door_lamps, mut gate, mut rest) = (Clay::default(), Clay::default(), Clay::default(), Clay::default());
    half(&mut base, &mut lamps, &mut wall, -1.0, paint);
    half(&mut door, &mut door_lamps, &mut gate, 1.0, paint);
    under(&mut base, &mut lamps, paint);
    console(&mut base, &mut lamps, &mut rest, paint);
    let mut out = Pod::default();
    let mut all = Clay::default();
    for (c, part) in [(base, &mut out.base), (lamps, &mut out.base_lamps), (wall, &mut out.wall), (door, &mut out.door), (door_lamps, &mut out.door_lamps), (gate, &mut out.gate), (rest, &mut out.rest)] {
        let (first, n) = (all.len(), all.points.len() as u32);
        *part = [first, c.len()];
        all.points.extend(c.points);
        all.idx.extend(c.idx.iter().map(|i| i + n));
    }
    let [w, h] = IMAGE;
    let mut px = seen(w, h, [paint.base, paint.second], [others.base, others.second]);
    // (The same once more, switched off.)
    let dark: Vec<u8> = px.chunks_exact(4).flat_map(|p| [6 + p[0] / 40, 8 + p[1] / 40, 14 + p[2] / 32, 255]).collect();
    px.extend(dark);
    (out, all.model(Some((w as u32, 2 * h as u32, px))))
}

/// What it stands on: a heavy ring on feet, vents, a step, and the cables that come out behind.
fn under(r: &mut Clay, g: &mut Clay, paint: &Paint) {
    let ring = |r: &mut Clay, lo: f32, hi: f32, a: f32, b: f32, c: Rgb| {
        let n = 24;
        let rows: Vec<Vec<Vec3>> = [(a, lo), (b, hi)].iter().map(|(w, y)| (0..n).map(|i| { let (s, q) = (i as f32 / n as f32 * std::f32::consts::TAU).sin_cos(); MID * v(1.0, 0.0, 1.0) + v(q * w, *y, s * w) }).collect()).collect();
        let mut raw = crate::clay::skin(&rows, true, [crate::clay::End::Flat, crate::clay::End::Flat], true, &|_, _| c);
        crate::clay::outward(&mut raw);
        r.add(&raw, FLAT);
    };
    ring(r, 0.0, 0.09, 1.22, 1.20, DARK);
    ring(r, 0.09, 0.19, 1.12, 1.08, mix(SHELL, DARK, 0.4));
    ring(r, 0.19, 0.235, 1.04, 0.98, mix(SHELL, DARK, 0.1));
    for i in 0..12 {
        let a = i as f32 * 30.0 + 15.0;
        let d = way(a, 0.0);
        let q = Quat::from_rotation_y(-a.to_radians());
        let at = MID * v(1.0, 0.0, 1.0) + d * 1.16;
        r.turned_block([0.07, 0.065, 0.11], at + Vec3::Y * 0.10, q, mix(SHELL, DARK, if i % 2 == 0 { 0.2 } else { 0.55 }), FLAT);
        if i % 2 == 0 {
            g.turned_block([0.004, 0.012, 0.060], at + d * 0.072 + Vec3::Y * 0.10, q, LAMP, GLOW);
        } else {
            for k in 0..3 {
                r.turned_block([0.004, 0.006, 0.08], at + d * 0.072 + Vec3::Y * (0.075 + 0.025 * k as f32), q, [14, 15, 19], LAID);
            }
        }
    }
    // The step on the side where it opens.
    r.block([0.32, 0.055, 0.16], [0.02, 0.055, 1.36], mix(SHELL, DARK, 0.3), FLAT);
    r.block([0.29, 0.004, 0.12], [0.02, 0.113, 1.36], mix(paint.base, DARK, 0.35), LAID);
    // Its works behind the seat: a box, pipes, and cables down to the floor.
    r.add(&slab([[-1.72, 0.0], [-1.32, 0.0], [-1.32, 1.10], [-1.60, 1.02]], [-0.95, -0.35], mix(SHELL, DARK, 0.5)), FLAT);
    for (k, z) in [-0.88f32, -0.76, -0.64].into_iter().enumerate() {
        g.block([0.004, 0.020, 0.030], [-1.70 + 0.045 * k as f32, 0.55 + 0.18 * k as f32, z], LAMP, GLOW);
    }
    let cloth = [[46, 47, 56], mix(paint.base, DARK, 0.45), [40, 40, 48], mix(paint.second, DARK, 0.5)];
    for k in 0..4 {
        let z = -0.80 + 0.12 * k as f32;
        let way = crate::clay::Way(vec![v(-1.42, 1.0 - 0.05 * k as f32, z), v(-1.72 - 0.05 * k as f32, 0.95, z - 0.03), v(-1.78, 0.45, z + 0.03 * k as f32), v(-1.86 - 0.08 * k as f32, 0.03, z), v(-2.5, 0.025, z - 0.25 + 0.2 * k as f32)]);
        let pts: Vec<Vec3> = (0..=22).map(|i| way.at(i as f32 / 22.0)).collect();
        for w in pts.windows(2) {
            r.add(&unit::rod(w[0], w[1] + (w[1] - w[0]) * 0.1, 0.024, 8, cloth[k]), THIN);
        }
    }
}

/// The seat, and the console round it: heavy in front, a desk on their left, an arm rest on their right.
fn console(r: &mut Clay, g: &mut Clay, rest: &mut Clay, paint: &Paint) {
    let f = FLOOR;
    let (body, deep) = (mix(SHELL, DARK, 0.35), mix(DARK, [0; 3], 0.25));
    let ring: Vec<[f32; 2]> = (0..28).map(|i| { let (s, q) = (i as f32 / 28.0 * std::f32::consts::TAU).sin_cos(); [MID.x + q * 0.94, s * 0.94] }).collect();
    r.laid(&ring, f, mix(DARK, SHELL, 0.2), LAID);
    // The seat: under it, its cushions, its back with a rest for the head.
    r.add(&slab([[-0.30, f], [0.16, f], [0.20, f + 0.30], [-0.36, f + 0.30]], [-0.17, 0.17], deep), FLAT);
    r.block([0.25, 0.045, 0.20], [-0.03, f + 0.360, 0.0], mix(paint.base, DARK, 0.55), FLAT);
    let lean = Quat::from_rotation_z(0.16);
    r.turned_block([0.055, 0.40, 0.20], v(-0.345, f + 0.72, 0.0), lean, deep, FLAT);
    r.turned_block([0.030, 0.33, 0.15], v(-0.285, f + 0.72, 0.0), lean, mix(paint.base, DARK, 0.55), FLAT);
    r.turned_block([0.045, 0.10, 0.12], v(-0.440, f + 1.18, 0.0), lean, deep, FLAT);
    for s in [1.0f32, -1.0] {
        r.turned_block([0.075, 0.10, 0.025], v(-0.36, f + 1.16, s * 0.135), lean, body, FLAT);
        r.turned_block([0.080, 0.22, 0.030], v(-0.300, f + 0.76, s * 0.215), lean, body, FLAT);
    }
    // Ahead: a wedge that rises towards the screen, in three parts, the outer ones turned in.
    for (s, wide) in [(0.0f32, 0.23f32), (1.0, 0.20), (-1.0, 0.20)] {
        let q = Quat::from_rotation_y(-s * 0.62);
        let at = v(0.62, 0.0, 0.0) + if s == 0.0 { Vec3::ZERO } else { v(-0.075, 0.0, s * 0.385) };
        let k = if s == 0.0 { 0.0 } else { -0.07 };
        let c = mix(body, DARK, if s == 0.0 { 0.0 } else { 0.35 });
        let mut raw = slab([[-0.02, f + 0.47], [0.10, f + 0.34], [0.33, f + 0.82 + k], [0.19, f + 0.86 + k]], [-wide, wide], c);
        raw = raw.turned(q, at);
        r.add(&raw, FLAT);
        r.add(&slab([[0.06, f], [0.34, f], [0.37, f + 0.80 + k], [0.09, f + 0.36]], [-wide * 0.92, wide * 0.92], deep).turned(q, at), FLAT);
        // (What is lit on it, small: seen from outside.)
        let lay = Quat::from_rotation_z(-(0.39f32 / 0.21).atan() + std::f32::consts::FRAC_PI_2) ;
        let on = |u: f32, z: f32| at + q * v(-0.02 + 0.21 * u - 0.006, f + 0.47 + (0.39 + k) * u + 0.004, z);
        for (u, z, h, w) in [(0.62f32, 0.0f32, 0.115f32, wide * 0.60), (0.22, -wide * 0.45, 0.045, wide * 0.30), (0.22, wide * 0.45, 0.045, wide * 0.30)] {
            g.turned_block([0.004, h, w], on(u, z), q * lay, LAMP, GLOW);
        }
    }
    r.block([0.055, 0.022, 0.24], [0.88, f + 0.868, 0.0], body, FLAT);
    // On their left: a desk with a stick, a screen at its end.
    let side = |r: &mut Clay, g: &mut Clay, s: f32| {
        r.add(&slab([[-0.30, f + 0.14], [0.42, f + 0.14], [0.50, f + 0.44], [-0.24, f + 0.40]], [s * 0.31, s * 0.55], body), FLAT);
        r.add(&slab([[-0.24, f + 0.40], [0.48, f + 0.44], [0.46, f + 0.462], [-0.22, f + 0.422]], [s * 0.30, s * 0.56], mix(body, DARK, 0.5)), FLAT);
        // (The stick stands on a bracket of its own, where a hand comes to by itself.)
        let [x, y, z] = STICKS[if s > 0.0 { 0 } else { 1 }].to_array();
        r.block([0.050, 0.014, 0.075], [x, f + 0.445, s * 0.280], mix(body, DARK, 0.4), FLAT);
        r.rod(0.034, 0.014, Vec3::Y, [x, f + 0.466, z], deep, THIN);
        r.rod(0.009, 0.050, Vec3::Y, [x, f + 0.500, z], STEEL, THIN);
        r.rod(crate::dash::THICK, 0.055, Vec3::Y, [x, f + y, z], [22, 22, 28], THIN);
        for k in 0..3 {
            g.block([0.016, 0.003, 0.014], [0.06 - 0.07 * k as f32, f + 0.448 - 0.004 * k as f32, s * 0.50], LAMP, GLOW);
        }
        g.turned_block([0.055, 0.003, 0.09], v(0.385, f + 0.468, s * 0.43), Quat::from_rotation_z(0.10), LAMP, GLOW);
    };
    side(r, g, -1.0);
    let mut none = Clay::default();
    side(rest, &mut none, 1.0);
    // (What shines there has no colour of its own: it is part of the rest.)
    let n = rest.points.len() as u32;
    rest.points.extend(none.points.into_iter().map(|mut p| { let c = mix(paint.base, [255; 3], 0.25); p.rgba = [c[0], c[1], c[2], p.rgba[3]]; p }));
    rest.idx.extend(none.idx.iter().map(|i| i + n));
}

/// The middle of the grip of both sticks (right and left), over their feet.
pub const STICKS: [Vec3; 2] = [v(0.245, 0.590, 0.245), v(0.245, 0.590, -0.245)];

// ---- The bay ----
/// Where a pod stands in the bay: the place, how it is turned, and in which row (0: near).
pub const PLACES: [(Vec3, f32, usize); 9] = [
    (v(-4.1, 0.0, -3.75), 1.32, 0), (v(-4.5, 0.0, 0.25), 1.35, 0), (v(-4.1, 0.0, 4.25), 1.10, 0),
    (v(-9.0, 0.5, -6.3), 1.85, 1), (v(-9.2, 0.5, -2.4), 1.60, 1), (v(-9.2, 0.5, 1.7), 1.50, 1), (v(-9.0, 0.5, 5.8), 1.30, 1),
    (v(-1.6, 0.0, -7.4), 2.35, 0), (v(-1.4, 0.0, 8.2), 0.80, 0),
];
/// How high the ceiling is, and where the far wall stands.
const HIGH: f32 = 5.0;
const BACK: f32 = -12.4;

/// The bay under the stands: a long, low hall with pods in two rows, the far one a little higher; lamps over each,
/// cables from the ceiling, screens on the wall, and what people leave standing about.
pub fn bay() -> (crate::sets::Set, Model) {
    let (mut r, mut g) = (Clay::default(), Clay::default());
    let mut q = crate::sets::Dice(17);
    let (floor, wall, beam) = ([40, 42, 52], [38, 40, 52], [26, 27, 35]);
    r.laid(&[[BACK, -14.0], [8.0, -14.0], [8.0, 14.0], [BACK, 14.0]], 0.0, floor, LAID);
    let seam = mix(floor, [0; 3], 0.45);
    for i in -11..12 {
        let z = i as f32 * 1.25;
        r.laid(&[[BACK, z - 0.010], [8.0, z - 0.010], [8.0, z + 0.010], [BACK, z + 0.010]], 0.002, seam, LAID);
    }
    for i in -5..4 {
        let x = i as f32 * 2.5 + 0.7;
        r.laid(&[[x - 0.010, -14.0], [x + 0.010, -14.0], [x + 0.010, 14.0], [x - 0.010, 14.0]], 0.002, seam, LAID);
    }
    // The way between the rows: two lines, and marks that lead along it.
    for x in [-2.35f32, -1.05] {
        r.laid(&[[x - 0.03, -14.0], [x + 0.03, -14.0], [x + 0.03, 14.0], [x - 0.03, 14.0]], 0.004, [120, 118, 104], LAID);
    }
    for i in -13..14 {
        let z = i as f32;
        g.laid(&[[-2.24, z], [-2.21, z], [-2.21, z + 0.34], [-2.24, z + 0.34]], 0.006, LAMP, GLOW);
    }
    // The far row stands on a step, with a rail and a line of light along it.
    r.block([2.0, 0.25, 9.4], [-9.2, 0.25, 0.0], mix(floor, [0; 3], 0.2), FLAT);
    g.block([0.012, 0.018, 9.4], [-7.195, 0.40, 0.0], LAMP, GLOW);
    for i in 0..14 {
        let z = -8.6 + i as f32 * 1.32;
        if (4..6).contains(&i) || i == 10 {
            continue;
        }
        r.rod(0.020, 0.42, Vec3::Y, [-7.32, 0.92, z], STEEL, THIN);
        if i != 3 && i != 9 && i != 13 {
            for y in [0.95f32, 1.33] {
                r.rod(0.016, 0.66, Vec3::Z, [-7.32, y, z + 0.66], STEEL, THIN);
            }
        }
    }
    for k in 0..3 {
        r.block([0.16, 0.0625 + 0.083 * k as f32, 1.2], [-6.72 - 0.30 * k as f32 + 0.15, 0.0625 + 0.083 * k as f32, -2.4], mix(floor, STEEL, 0.15), FLAT);
    }
    // The wall: plates, ribs, pipes, and large screens with what all of them do.
    for i in 0..14 {
        let z = -13.0 + i as f32 * 2.0;
        for (y, h, k) in [(0.75f32, 0.72f32, 0.25f32), (2.45, 0.92, 0.0), (4.2, 0.74, 0.4)] {
            r.block([0.10, h, 0.96], [BACK, y, z], mix(wall, beam, k + 0.10 * (i * 5 % 3) as f32), FLAT);
        }
        r.block([0.22, HIGH * 0.5, 0.10], [BACK + 0.10, HIGH * 0.5, z + 1.0], beam, FLAT);
        g.block([0.010, 0.34, 0.018], [BACK + 0.33, 1.30, z + 1.0], LAMP, GLOW);
    }
    for (y, a) in [(3.42f32, 0.07f32), (3.62, 0.05), (0.62, 0.06)] {
        r.rod(a, 14.0, Vec3::Z, [BACK + 0.30, y, 0.0], mix(STEEL, beam, 0.5), THIN);
    }
    for (z, half) in [(-4.4f32, 1.45f32), (0.0, 1.9), (4.4, 1.45)] {
        r.block([0.06, 0.86, half + 0.07], [BACK + 0.50, 3.45, z], [14, 15, 20], FLAT);
        g.block([0.005, 0.80, half], [BACK + 0.565, 3.45, z], mix(LAMP, [0; 3], 0.72), GLOW);
        // (Curves, bars, and lines of something.)
        let x = BACK + 0.578;
        for k in 0..12 {
            let u = (k as f32 + 0.5) / 12.0;
            let h = q.in_(0.05, 0.36);
            g.block([0.003, h, half * 0.032], [x, 2.78 + h, z + half * 0.92 - half * 0.95 * u], mix(LAMP, [0; 3], if k % 4 == 1 { 0.0 } else { 0.35 }), GLOW);
        }
        for k in 0..7 {
            let w = q.in_(0.12, 0.38) * half;
            g.block([0.003, 0.018, w], [x, 4.10 - 0.105 * k as f32, z - half * 0.12 - w], mix(LAMP, [0; 3], if k == 0 { 0.0 } else { 0.42 }), GLOW);
        }
        g.block([0.003, 0.10, half * 0.38], [x, 4.02, z + half * 0.52], LAMP, GLOW);
    }
    r.block([0.05, HIGH * 0.5 + 0.2, 14.0], [BACK - 0.13, HIGH * 0.5, 0.0], beam, FLAT);
    // Side walls far off, and the ceiling: girders, ducts, and a lamp over every pod.
    for s in [1.0f32, -1.0] {
        r.block([11.0, HIGH * 0.5, 0.15], [-2.0, HIGH * 0.5, s * 13.6], mix(wall, beam, 0.5), FLAT);
        for i in 0..7 {
            r.block([0.12, HIGH * 0.5, 0.12], [-11.0 + i as f32 * 2.4, HIGH * 0.5, s * 13.4], beam, FLAT);
        }
    }
    r.block([10.5, 0.10, 14.0], [-2.0, HIGH + 0.10, 0.0], [20, 21, 28], FLAT);
    for i in 0..6 {
        let x = -11.0 + i as f32 * 2.6;
        r.block([0.09, 0.16, 14.0], [x, HIGH - 0.16, 0.0], beam, FLAT);
        for k in 0..18 {
            r.tilted([0.03, 0.17, 0.03], [x, HIGH - 0.42, -12.0 + k as f32 * 1.4], [if k % 2 == 0 { 42.0 } else { -42.0 }, 0.0, 0.0], beam, FLAT);
        }
        r.block([0.06, 0.05, 14.0], [x, HIGH - 0.62, 0.0], beam, FLAT);
    }
    for (x, a) in [(-6.6f32, 0.24f32), (-1.7, 0.30)] {
        r.rod(a, 14.0, Vec3::Z, [x, HIGH - 0.86, 0.0], mix(STEEL, beam, 0.62), THIN);
        for k in 0..14 {
            r.rod(a + 0.02, 0.03, Vec3::Z, [x, HIGH - 0.86, -13.0 + 2.0 * k as f32], beam, THIN);
        }
    }
    for (k, (at, yaw, _)) in PLACES.iter().enumerate() {
        let c = *at + Quat::from_rotation_y(*yaw) * (MID * v(1.0, 0.0, 1.0));
        r.rod(0.012, 0.55, Vec3::Y, [c.x, HIGH - 0.75, c.z], beam, THIN);
        r.rod(0.30, 0.05, Vec3::Y, [c.x, HIGH - 1.32, c.z], beam, THIN);
        r.rod(0.26, 0.006, Vec3::Y, [c.x, HIGH - 1.375, c.z], [255, 244, 220], GLOW);
        // Cables from above to its works.
        let from = *at + Quat::from_rotation_y(*yaw) * v(-1.48, 1.06, -0.65);
        for j in 0..3 {
            let s = 0.10 * j as f32;
            let way = crate::clay::Way(vec![from + v(0.03 * j as f32, 0.0, s), from + v(-0.25 - s, 0.35, s * 0.5), from + v(-0.45 - s, 1.7, 0.3 - s), v(from.x - 0.7, HIGH - 0.3, from.z + 0.5 - s)]);
            let pts: Vec<Vec3> = (0..=14).map(|i| way.at(i as f32 / 14.0)).collect();
            for w in pts.windows(2) {
                r.add(&unit::rod(w[0], w[1] + (w[1] - w[0]) * 0.1, 0.021, 7, [[40, 40, 48], [62, 44, 44], [40, 46, 60]][(j + k) % 3]), THIN);
            }
        }
        // Its number on the floor before it.
        let (z, x) = (c.z, c.x + 1.85);
        for i in 0..=k.min(4) {
            r.laid(&[[x, z - 0.30 + 0.12 * i as f32], [x + 0.26, z - 0.30 + 0.12 * i as f32], [x + 0.26, z - 0.24 + 0.12 * i as f32], [x, z - 0.24 + 0.12 * i as f32]], at.y + 0.005, [120, 118, 104], LAID);
        }
    }
    // What stands about: a bench, a cart with a screen, crates, lockers.
    let crate_ = |r: &mut Clay, x: f32, z: f32, h: f32, turn: f32, c: Rgb| {
        r.tilted([0.30, h, 0.42], [x, h, z], [0.0, turn, 0.0], c, FLAT);
        r.tilted([0.305, 0.018, 0.425], [x, h * 1.5, z], [0.0, turn, 0.0], mix(c, [0; 3], 0.4), FLAT);
        r.tilted([0.31, 0.03, 0.05], [x, h * 1.8, z], [0.0, turn, 0.0], STEEL, FLAT);
    };
    crate_(&mut r, -5.9, 2.35, 0.26, 12.0, [58, 60, 70]);
    crate_(&mut r, -5.95, 2.45, 0.20, -5.0, [70, 66, 58]);
    crate_(&mut r, -2.75, -5.75, 0.28, 24.0, [60, 58, 66]);
    crate_(&mut r, -2.9, 6.25, 0.30, -14.0, [58, 60, 70]);
    for (x, z, yaw) in [(-2.75f32, 2.25f32, 74.0f32), (-6.35, -5.0, 96.0), (-6.2, -0.9, 100.0)] {
        let t = Quat::from_rotation_y(yaw.to_radians());
        let at = v(x, 0.0, z);
        r.turned_block([0.22, 0.025, 0.30], at + Vec3::Y * 0.86, t, mix(SHELL, DARK, 0.3), FLAT);
        r.turned_block([0.20, 0.02, 0.28], at + Vec3::Y * 0.36, t, mix(SHELL, DARK, 0.5), FLAT);
        for (a, b) in [(0.19f32, 0.27f32), (0.19, -0.27), (-0.19, 0.27), (-0.19, -0.27)] {
            r.turned_block([0.014, 0.42, 0.014], at + t * v(a, 0.45, b), t, STEEL, FLAT);
        }
        r.turned_block([0.02, 0.17, 0.26], at + t * v(-0.12, 1.12, 0.0), t * Quat::from_rotation_z(0.12), [16, 17, 22], FLAT);
        g.turned_block([0.003, 0.145, 0.235], at + t * v(-0.098, 1.122, 0.0), t * Quat::from_rotation_z(0.12), mix(LAMP, [0; 3], 0.35), GLOW);
        r.turned_block([0.06, 0.03, 0.09], at + t * v(0.10, 0.915, 0.12), t, [130, 58, 50], FLAT);
        r.turned_block([0.05, 0.05, 0.05], at + t * v(0.08, 0.43, -0.12), t, [70, 74, 88], FLAT);
    }
    for i in 0..6 {
        r.block([0.24, 0.98, 0.27], [-11.9, 0.98, 7.2 + 0.56 * i as f32], mix([52, 56, 72], beam, 0.12 * (i % 3) as f32), FLAT);
        r.block([0.004, 0.05, 0.03], [-11.655, 1.05, 7.38 + 0.56 * i as f32], STEEL, FLAT);
    }
    // The corner where they talk: a wall of its own with the club's light round it, and a mat.
    r.laid(&[[-0.95, -1.7], [1.5, -1.7], [1.5, 1.5], [-0.95, 1.5]], 0.006, [52, 54, 68], LAID);
    g.laid(&[[-0.95, -1.7], [-0.90, -1.7], [-0.90, 1.5], [-0.95, 1.5]], 0.008, LAMP, GLOW);
    let t = Quat::from_rotation_y(0.42);
    let at = v(-0.95, 0.0, -2.35);
    r.turned_block([0.05, 1.20, 0.86], at + Vec3::Y * 1.22, t, [30, 31, 42], FLAT);
    for s in [1.0f32, -1.0] {
        g.turned_block([0.016, 1.16, 0.014], at + t * v(0.050, 1.22, s * 0.84), t, LAMP, GLOW);
        r.turned_block([0.22, 0.03, 0.04], at + t * v(0.0, 0.03, s * 0.7), t, STEEL, FLAT);
    }
    for i in 0..5 {
        for j in 0..3 {
            let on = (i + j) % 2 == 0;
            g.turned_block([0.003, if on { 0.05 } else { 0.012 }, 0.14], at + t * v(0.053, 0.42 + 0.40 * i as f32, -0.52 + 0.52 * j as f32), t, mix(LAMP, [0; 3], if on { 0.45 } else { 0.2 }), GLOW);
        }
    }
    let (s, r) = crate::sets::both(r, g);
    (s, r.model(None))
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Nothing of a pod is inside out, and it isn't heavier than it looks.
    #[test]
    fn a_pod_is_whole() {
        let p = Paint::club(1, false);
        let (pod, m) = pod(&p, &Paint::club(2, false));
        println!("{} points, {} triangles", m.points.len(), m.idx.len() / 3);
        assert!(m.idx.len() / 3 < 40_000);
        for (part, out) in [(pod.wall, -1.0f32), (pod.gate, -1.0)] {
            for t in m.idx[part[0] as usize..(part[0] + part[1]) as usize].chunks_exact(3) {
                let [a, b, c] = [t[0], t[1], t[2]].map(|i| Vec3::from(m.points[i as usize].pos));
                let n = (b - a).cross(c - a);
                assert!(n.length() < 1e-6 || n.dot(a - MID) * out > 0.0);
            }
        }
        let (_, b) = bay();
        println!("the bay: {} points, {} triangles", b.points.len(), b.idx.len() / 3);
    }
}
