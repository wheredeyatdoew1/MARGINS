//! The field that plays are shown on again which were only worked out ([`crate::league::restage`]): turf with its lines and
//! a club's end zones, stands full of people, lamps over them, and a ball. A model for [`russet_render::inset`]; where
//! things are is as on the real field ([`crate::seven`]).

use crate::canvas::lettering;
use crate::clay::{Clay, End, Raw, Rgb, mix, skin};
use crate::decor::{FLAT, GLOW, LAID, THIN};
use crate::play::WIDE;
use crate::seven::{END, GOAL, YARD};
use crate::sets::Dice;
use crate::stage::CLUBS;
use crate::unit;
use glam::{Quat, Vec2, Vec3};
use rayon::prelude::*;
use russet_render::inset::{Model, Piece};

/// What there is of it: what stands there, what shines in the club's colour, and the ball.
#[derive(Clone, Copy, Default, Debug)]
pub struct Arena {
    pub plain: [u32; 2],
    pub lamps: [u32; 2],
    pub ball: [u32; 2],
    pub color: Rgb,
}

impl Arena {
    pub fn pieces(&self, model: u32, ball: (Vec3, Quat)) -> [Piece; 3] {
        let base = Piece { model, part: self.plain, shine: 0.0, ..Default::default() };
        // (Leather doesn't shine like metal does.)
        [base, Piece { part: self.lamps, tint: self.color.map(|c| c as f32 / 255.0), ..base }, Piece { part: self.ball, at: ball.0, turn: ball.1, shine: 0.25, ..base }]
    }
}

/// Half as long and wide as the picture of the grass reaches (m), and its dots a metre.
const HALF: [f32; 2] = [60.0, 30.0];
const DOTS: f32 = 25.6;
const IMAGE: [usize; 2] = [3072, 2048];
/// The people in the stands: two pictures of so many dots, each for so many metres.
const TILE: usize = 512;
const TILED: f32 = 11.0;

fn grass(club: usize) -> Vec<u8> {
    let c = &CLUBS[club];
    let [w, h] = [IMAGE[0], (HALF[1] * 2.0 * DOTS) as usize];
    let mut px = vec![255u8; w * h * 4];
    let (light, dark) = ([58, 92, 54], [48, 79, 47]);
    let zone = mix(c.color, [0; 3], 0.30);
    px.par_chunks_mut(w * 4).enumerate().for_each(|(j, row)| {
        let z = (j as f32 + 0.5) / DOTS - HALF[1];
        let mut q = Dice(j as u64 * 7919 + 3);
        for i in 0..w {
            let x = (i as f32 + 0.5) / DOTS - HALF[0];
            let band = ((x + GOAL) / (5.0 * YARD)).floor() as i32;
            let mut c = if band.rem_euclid(2) == 0 { light } else { dark };
            let inside = z.abs() < WIDE && x.abs() < END;
            if inside && x.abs() > GOAL {
                c = zone;
            }
            if !inside {
                c = mix(dark, [22, 30, 34], 0.35);
            }
            // (Blades: no two dots the same.)
            c = mix(c, if q.is(50) { [255; 3] } else { [0; 3] }, q.in_(0.0, 0.055));
            let yard = (x + GOAL) / YARD;
            let near = |to: f32| (yard - to).abs() * YARD;
            let five = (yard / 5.0).round() * 5.0;
            let on = x.abs() <= GOAL + 0.1;
            let chalk = (z.abs() > WIDE && z.abs() < WIDE + 1.8 && x.abs() < END + 1.8)
                || (x.abs() > END && x.abs() < END + 1.8 && z.abs() < WIDE + 1.8)
                || inside && on && near(five) < if x.abs() > GOAL - 0.3 { 0.10 } else { 0.055 }
                || inside && on && (near(yard.round()) < 0.05) && ((z.abs() - 2.82).abs() < 0.30 || WIDE - z.abs() < 0.62);
            if chalk {
                c = [214, 218, 214];
            }
            row[i * 4..i * 4 + 3].copy_from_slice(&c);
        }
    });
    // What is written on it: every ten yards, upright for whoever sits on either side.
    let mut write = |word: &str, high: f32, x: f32, z: f32, turn: u8, c: Rgb| {
        let (lw, lh, dots) = lettering(word, high * DOTS);
        for b in 0..lh {
            for a in 0..lw {
                let much = dots[b * lw + a] as f32 / 255.0;
                if much <= 0.0 {
                    continue;
                }
                let (u, v) = (a as f32 - lw as f32 * 0.5, b as f32 - lh as f32 * 0.5);
                let (dx, dz) = match turn { 0 => (u, v), 1 => (v, -u), 2 => (-u, -v), _ => (-v, u) };
                let (i, j) = (((x + HALF[0]) * DOTS + dx) as isize, ((z + HALF[1]) * DOTS + dz) as isize);
                if i < 0 || j < 0 || i as usize >= w || j as usize >= h {
                    continue;
                }
                let k = (j as usize * w + i as usize) * 4;
                for (o, c) in px[k..k + 3].iter_mut().zip(c) {
                    *o = (*o as f32 + (c as f32 - *o as f32) * much) as u8;
                }
            }
        }
    };
    for k in 1..10i32 {
        let n = (50 - (50 - 10 * k).abs()).to_string();
        let x = (10 * k - 50) as f32 * YARD;
        write(&n, 1.9, x, WIDE - 11.0, 0, [232, 236, 232]);
        write(&n, 1.9, x, -WIDE + 11.0, 2, [232, 236, 232]);
    }
    let name = c.name.to_uppercase();
    let high = (GOAL * 0.0 + 5.2f32).min(36.0 / name.len().max(1) as f32 * 1.55);
    let ink = if c.second.iter().map(|x| *x as u32).sum::<u32>().abs_diff(c.color.iter().map(|x| *x as u32).sum()) > 130 { c.second } else { [240, 240, 240] };
    let mid = (GOAL + END) * 0.5;
    write(&name, high, -mid, 0.0, 1, ink);
    write(&name, high, mid, 0.0, 3, ink);
    // Their sign in the middle.
    let n = (13.0 * DOTS) as usize;
    let (sw, sh, sign) = unit::sign(club, n);
    for j in 0..sh as usize {
        for i in 0..sw as usize {
            let s = &sign[(j * sw as usize + i) * 4..][..4];
            let k = ((h / 2 + j - sh as usize / 2) * w + w / 2 + i - sw as usize / 2) * 4;
            for (o, c) in px[k..k + 3].iter_mut().zip(s) {
                *o = (*o as f32 + (*c as f32 - *o as f32) * s[3] as f32 / 255.0 * 0.94) as u8;
            }
        }
    }
    px
}

/// People on their seats, seen from the field: rows of them, most in the colours of whoever they came for.
fn people(seed: u64, c: [Rgb; 2]) -> Vec<u8> {
    let mut px: Vec<u8> = [26u8, 27, 36, 255].repeat(TILE * TILE);
    let mut q = Dice(seed);
    let (rows, across) = (14, 22);
    let (dy, dx) = (TILE as f32 / rows as f32, TILE as f32 / across as f32);
    let mut dab = |x: f32, y: f32, a: f32, b: f32, c: Rgb| {
        for j in (y - b) as i32..=(y + b) as i32 {
            for i in (x - a) as i32..=(x + a) as i32 {
                let d = ((i as f32 - x) / a).powi(4) + ((j as f32 - y) / b).powi(2);
                if d < 1.0 && (0..TILE as i32).contains(&j) {
                    let k = (j as usize * TILE + i.rem_euclid(TILE as i32) as usize) * 4;
                    px[k..k + 3].copy_from_slice(&c);
                }
            }
        }
    };
    for r in 0..rows {
        let y = (r as f32 + 0.5) * dy;
        for s in 0..across {
            if q.is(7) {
                continue;
            }
            let x = (s as f32 + 0.5 + 0.5 * (r % 2) as f32) * dx + q.in_(-2.0, 2.0);
            let up = q.in_(-2.5, 2.5);
            let shirt = match q.of(10) { 0..=5 => c[0], 6 | 7 => c[1], 8 => [225, 225, 230], _ => [52, 54, 66] };
            let shirt = mix(shirt, [16, 17, 26], q.in_(0.30, 0.72));
            let skin = mix([[92, 62, 46], [146, 101, 74], [201, 156, 124], [226, 186, 156]][q.of(4)], [16, 17, 26], 0.35);
            let hair = mix([[28, 24, 26], [70, 46, 34], [150, 110, 60], [196, 196, 204], [150, 60, 46]][q.of(5)], [16, 17, 26], 0.45);
            dab(x, y + 7.0 + up, 9.0, 11.0, shirt);
            dab(x, y - 8.0 + up, 5.6, 6.8, hair);
            dab(x, y - 5.4 + up, 4.4, 4.8, mix(skin, [0; 3], 0.12));
            if q.is(14) {
                for s in [-1.0f32, 1.0] {
                    dab(x + s * 9.0, y - 8.0 + up, 2.6, 10.0, mix(skin, [0; 3], 0.2));
                }
            }
        }
    }
    px
}

/// A bank of seats: its lower edge from `a` to `b`, its upper one from `c` to `d`. Its people are the first or the other picture.
fn bank(r: &mut Clay, [a, b]: [Vec3; 2], [c, d]: [Vec3; 2], out: Vec3, which: usize, from: f32) {
    let slope = ((c + d - a - b) * 0.5).length();
    let (n, m) = ((((b - a).length() / TILED).round() as usize).max(1), ((slope / TILED).round() as usize).max(1));
    let (w, h) = (TILE as f32 / IMAGE[0] as f32, TILE as f32 / IMAGE[1] as f32);
    let (u0, v0) = (which as f32 * w, 1.0 - TILE as f32 / IMAGE[1] as f32);
    let e = 0.002;
    for i in 0..n {
        for j in 0..m {
            let at = |u: f32, k: f32| a.lerp(b, u / n as f32).lerp(c.lerp(d, u / n as f32), k / m as f32);
            let (i, j) = (i as f32, j as f32);
            let dim = |k: f32| { let c = (255.0 * (1.0 - 0.45 * (from + k / m as f32 * 0.5))) as u8; [c; 3] };
            let (lo, hi) = (dim(j), dim(j + 1.0));
            let mut q = Raw {
                at: vec![at(i, j), at(i + 1.0, j), at(i + 1.0, j + 1.0), at(i, j + 1.0)],
                uv: vec![Vec2::new(u0 + e, v0 + h - e), Vec2::new(u0 + w - e, v0 + h - e), Vec2::new(u0 + w - e, v0 + e), Vec2::new(u0 + e, v0 + e)],
                tri: vec![([0, 1, 2], [lo, lo, hi]), ([0, 2, 3], [lo, hi, hi])],
            };
            crate::clay::turn_to(&mut q, Vec3::Y * 0.6 - out);
            r.add(&q, LAID);
        }
    }
}

/// The field of this club, with somebody else's people among theirs.
pub fn build(club: usize, others: usize) -> (Arena, Model) {
    let (mut r, mut g, mut b) = (Clay::default(), Clay::default(), Clay::default());
    let c = &CLUBS[club];
    // The ground.
    let [x, z] = HALF;
    let v = (2.0 * z * DOTS) / IMAGE[1] as f32;
    let mut floor = Raw { at: [[-x, -z], [x, -z], [x, z], [-x, z]].map(|p| Vec3::new(p[0], 0.0, p[1])).to_vec(), uv: vec![Vec2::ZERO, Vec2::new(1.0, 0.0), Vec2::new(1.0, v), Vec2::new(0.0, v)], tri: vec![([0, 1, 2], [[255; 3]; 3]), ([0, 2, 3], [[255; 3]; 3])] };
    crate::clay::turn_to(&mut floor, Vec3::Y);
    r.add(&floor, LAID);
    r.laid(&[[-110.0, -80.0], [110.0, -80.0], [110.0, 80.0], [-110.0, 80.0]], -0.05, [30, 38, 40], LAID);
    // The stands: a wall, seats, a band of light, more seats; cut corners between the sides.
    let (ex, ez, cut) = (x + 4.0, z + 3.0, 15.0);
    let ring = |by: f32, y: f32| -> Vec<Vec3> {
        let (ex, ez) = (ex + by, ez + by);
        let k = cut + by * 0.41;
        [[ex, -ez + k], [ex, ez - k], [ex - k, ez], [-ex + k, ez], [-ex, ez - k], [-ex, -ez + k], [-ex + k, -ez], [ex - k, -ez]].map(|p| Vec3::new(p[0], y, p[1])).to_vec()
    };
    for s in 0..8 {
        let side = |by: f32, y: f32| { let l = ring(by, y); (l[s], l[(s + 1) % 8]) };
        let (a, z) = side(0.0, 1.3);
        let out = { let d = (z - a).normalize(); let n = Vec3::new(d.z, 0.0, -d.x); if n.dot(a + z) > 0.0 { n } else { -n } };
        let wall = |r: &mut Clay, a: Vec3, b: Vec3, y: [f32; 2], c: Rgb, how| {
            let p = |q: Vec3, y: f32| Vec3::new(q.x, y, q.z);
            let mut w = Raw { at: vec![p(a, y[0]), p(b, y[0]), p(b, y[1]), p(a, y[1])], uv: Vec::new(), tri: vec![([0, 1, 2], [c; 3]), ([0, 2, 3], [c; 3])] };
            crate::clay::turn_to(&mut w, -out);
            r.add(&w, how);
        };
        wall(&mut r, a, z, [0.0, 1.3], mix(c.color, [14, 15, 20], 0.55), FLAT);
        let (a2, z2) = side(16.0, 0.0);
        bank(&mut r, [a, z], [a2 + Vec3::Y * 8.9, z2 + Vec3::Y * 8.9], out, (s % 4 == 0) as usize & (s / 4), 0.0);
        wall(&mut r, a2, z2, [8.9, 12.6], [34, 36, 48], FLAT);
        wall(&mut g, a2 - out * 0.05, z2 - out * 0.05, [10.2, 11.3], [235; 3], GLOW);
        let (a3, z3) = side(33.0, 0.0);
        bank(&mut r, [a2 + Vec3::Y * 12.6, z2 + Vec3::Y * 12.6], [a3 + Vec3::Y * 24.1, z3 + Vec3::Y * 24.1], out, 0, 0.45);
        wall(&mut r, a3, z3, [24.1, 29.0], [26, 28, 38], FLAT);
        // (A row of lamps along the roof.)
        for k in 0..6 {
            let at = a3.lerp(z3, (k as f32 + 0.5) / 6.0) - out * 1.0 + Vec3::Y * 29.5;
            r.add(&unit::rod(at, at - out * 0.3 - Vec3::Y * 0.2, 0.55, 12, [255, 250, 236]), GLOW);
        }
    }
    // The goals.
    for s in [-1.0f32, 1.0] {
        let (x, yellow) = (s * END, [236, 200, 52]);
        r.rod(0.10, 1.52, Vec3::Y, [x + s * 1.6, 1.52, 0.0], yellow, THIN);
        r.rod(0.08, 0.8, Vec3::X, [x + s * 0.8, 3.05, 0.0], yellow, THIN);
        r.rod(0.08, 2.82, Vec3::Z, [x, 3.05, 0.0], yellow, THIN);
        for z in [-2.82f32, 2.82] {
            r.rod(0.055, 4.6, Vec3::Y, [x, 7.65, z], yellow, THIN);
        }
        for z in [-1.0f32, 1.0] {
            r.rod(0.14, 0.20, Vec3::Y, [s * GOAL, 0.2, z * (WIDE + 0.2)], [240, 130, 40], THIN);
            r.rod(0.14, 0.20, Vec3::Y, [s * END, 0.2, z * (WIDE + 0.2)], [240, 130, 40], THIN);
        }
    }
    // The ball: its long way is x.
    let (long, wide) = (0.142f32, 0.086f32);
    let rows: Vec<Vec<Vec3>> = (0..=16).map(|i| {
        let u = -0.992 + 1.984 * i as f32 / 16.0;
        let w = wide * (1.0 - u * u).powf(0.66);
        (0..14).map(|k| { let (s, c) = (k as f32 / 14.0 * std::f32::consts::TAU).sin_cos(); Vec3::new(u * long, w * c, w * s) }).collect()
    }).collect();
    b.add(&skin(&rows, true, [End::Round; 2], true, &|t, a| if (t - 0.5).abs() > 0.28 && (t - 0.5).abs() < 0.345 || (t - 0.5).abs() < 0.16 && !(0.04..0.96).contains(&a) { [238, 236, 230] } else { [122, 62, 36] }), FLAT);
    let mut whole = Arena { color: mix(c.color, [255; 3], 0.10), ..Default::default() };
    whole.plain = [0, r.len()];
    for (part, more) in [(&mut whole.lamps, g), (&mut whole.ball, b)] {
        *part = [r.len(), more.len()];
        let n = r.points.len() as u32;
        r.points.extend(more.points);
        r.idx.extend(more.idx.iter().map(|i| i + n));
    }
    // Its picture: the grass above, the people below.
    let mut image = grass(club);
    image.resize(IMAGE[0] * IMAGE[1] * 4, 255);
    for (k, c) in [[c.color, c.second], [CLUBS[others].color, CLUBS[others].second]].into_iter().enumerate() {
        let t = people(91 + k as u64, c);
        for j in 0..TILE {
            let at = ((IMAGE[1] - TILE + j) * IMAGE[0] + k * TILE) * 4;
            image[at..at + TILE * 4].copy_from_slice(&t[j * TILE * 4..][..TILE * 4]);
        }
    }
    (whole, r.model(Some((IMAGE[0] as u32, IMAGE[1] as u32, image))))
}
