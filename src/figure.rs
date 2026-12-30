//! A robot in large dots, seen from behind: the outlines of its own pieces, so that every one of them has the figure it
//! has on the field. Each part of it is as coloured as it is worn; what is broken is only a shell, and hangs apart.

use crate::kit::{BONE, C, LIT, Out, RED, chance, mix, rect, see};
use glam::{Affine3A, Quat, Vec2, Vec3};
use margins::body;
use margins::wear::{self, HIGH, SEVERE, SLIGHT, ZONES};
use russet_core::grunge::Part;
use russet_core::hull::HullRef;
use russet_core::turn::Turn;
use std::cell::RefCell;
use std::collections::HashMap;
use std::rc::Rc;

const AMBER: C = [255, 206, 46];
const ORANGE: C = [255, 134, 36];

/// The colour of a part worn so far.
pub fn color(w: f32) -> C {
    let at = [0.0, SLIGHT + 0.10, HIGH + 0.10, SEVERE + 0.10];
    let all = [LIT, AMBER, ORANGE, RED];
    let k = at.iter().rposition(|x| w >= *x).unwrap_or(0);
    if k >= 3 { RED } else { mix(all[k], all[k + 1], (w - at[k]) / (at[k + 1] - at[k])) }
}

pub fn word(w: f32) -> &'static str {
    match w {
        w if w >= 1.0 => "BROKEN",
        w if w >= SEVERE => "SEVERE",
        w if w >= HIGH => "HIGH",
        w if w >= SLIGHT => "SLIGHT",
        _ => "FINE",
    }
}

/// How bright each of the four shades of a colour is.
const SHADES: [f32; 4] = [0.36, 0.58, 0.79, 1.0];

/// Rows of dots from the top: 0 is nothing, else 1 + 4 x which part it is + how bright.
pub struct Figure {
    pub wide: usize,
    pub high: usize,
    dots: Vec<u8>,
    /// The middle of each part (dots).
    pub mids: [[f32; 2]; ZONES],
}

thread_local!(static MADE: RefCell<HashMap<(String, usize), Rc<Figure>>> = RefCell::new(HashMap::new()));

/// The figure of this robot, `high` dots high (made once).
pub fn of(part: &Part, hulls: &[HullRef], high: usize) -> Rc<Figure> {
    let key = (part.name.clone(), high);
    if let Some(f) = MADE.with_borrow(|m| m.get(&key).cloned()) {
        return f;
    }
    let f = Rc::new(Figure::new(part, hulls, high));
    MADE.with_borrow_mut(|m| m.insert(key, f.clone()));
    f
}

/// Which part of the body each bone belongs to.
fn zones(part: &Part) -> Vec<usize> {
    let mut out = vec![wear::TRUNK; part.bones.len() + 1];
    let Some(s) = &part.doll else { return out };
    for (i, b) in part.bones.iter().enumerate() {
        let own = s.limbs.iter().position(|l| l.bone == i).map(wear::zone);
        out[i + 1] = own.unwrap_or_else(|| b.parent.map_or(wear::TRUNK, |p| out[p as usize + 1]));
    }
    out
}

/// How what is on each bone goes from how it is built (arms held out) to how somebody stands: arms at the sides, one elbow
/// bent a little more than the other. Points in the figure's own frame.
fn stands(part: &Part) -> Vec<Affine3A> {
    let mut out = vec![Affine3A::IDENTITY; part.bones.len() + 1];
    let Some(s) = &part.doll else { return out };
    let about = |at: Vec3, q: Quat| Affine3A::from_translation(at) * Affine3A::from_quat(q) * Affine3A::from_translation(-at);
    let mut limbs = vec![Affine3A::IDENTITY; s.limbs.len()];
    for k in 0..2 {
        let z = body::sign(k);
        let at = [body::arm(k), body::fore(k), body::hand(k)].map(|l| s.limbs[l].at);
        let to = |a: Vec3, b: Vec3| <Quat as Turn>::arc((a).normalize(), b.normalize());
        let upper = about(at[0], to(at[1] - at[0], Vec3::new(-0.10, -0.97, 0.20 * z)));
        let elbow = upper.transform_point3(at[1]);
        let way = upper.transform_vector3(at[2] - at[1]);
        let lower = about(elbow, to(way, Vec3::new(0.30 + 0.12 * k as f32, -0.93, 0.02 * z))) * upper;
        (limbs[body::arm(k)], limbs[body::fore(k)], limbs[body::hand(k)]) = (upper, lower, lower);
    }
    for (i, b) in part.bones.iter().enumerate() {
        out[i + 1] = s.limbs.iter().position(|l| l.bone == i).map(|l| limbs[l]).unwrap_or_else(|| b.parent.map_or(Affine3A::IDENTITY, |p| out[p as usize + 1]));
    }
    out
}

impl Figure {
    fn new(part: &Part, hulls: &[HullRef], high: usize) -> Figure {
        let (zones, stands) = (zones(part), stands(part));
        // Its corners as they are seen from behind: right is +z.
        let mut tris: Vec<([Vec3; 3], usize, f32)> = Vec::new();
        for p in part.pieces.iter().filter(|p| p.render && !p.cut) {
            let Ok(s) = russet_core::hard::piece_solid(&hulls[p.hull as usize], p, 0.02) else { continue };
            let bone = p.group.map_or(p.bone, |g| part.groups[g as usize].bone).max(p.bone);
            let zone = zones.get(bone as usize).copied().unwrap_or(wear::TRUNK);
            // (What it is painted as makes some of its plates darker.)
            let paint = p.color.map_or(0.5, |c| chance((c.x * 97.0) as u32, (c.y * 89.0) as u32 + 7));
            let hangs = stands.get(bone as usize).copied().unwrap_or(Affine3A::IDENTITY);
            tris.extend(s.tris.iter().map(|t| (t.map(|i| { let v = hangs.transform_point3(s.verts[i as usize]); Vec3::new(v.z, v.y, v.x) }), zone, paint)));
        }
        let (mut lo, mut hi) = (Vec2::splat(f32::MAX), Vec2::splat(f32::MIN));
        for v in tris.iter().flat_map(|t| t.0) {
            (lo, hi) = (lo.min(v.truncate()), hi.max(v.truncate()));
        }
        if tris.is_empty() {
            return Figure { wide: 0, high: 0, dots: Vec::new(), mids: [[0.0; 2]; ZONES] };
        }
        const FINE: usize = 3;
        let per = high as f32 / (hi.y - lo.y);
        let wide = ((hi.x - lo.x) * per).ceil() as usize;
        let (w, h) = (wide * FINE, high * FINE);
        let mut seen = vec![(f32::MAX, 0u8, 0.0f32); w * h];
        let light = Vec3::new(-0.45, 0.72, -0.53).normalize();
        for (t, zone, paint) in &tris {
            // (Pixels from the top left.)
            let q = t.map(|v| Vec2::new((v.x - lo.x) * per, (hi.y - v.y) * per) * FINE as f32);
            let n = (t[1] - t[0]).cross(t[2] - t[0]).normalize_or_zero();
            // (The order of its corners turned round with the axes; whichever side it is, what faces the eye counts.)
            let n = if n.z > 0.0 { -n } else { n };
            let shine = (0.30 + 0.70 * n.dot(light).max(0.0)) * (0.62 + 0.38 * paint);
            let area = (q[1] - q[0]).perp_dot(q[2] - q[0]);
            if area.abs() < 1e-6 {
                continue;
            }
            let (a, b) = (q[0].min(q[1]).min(q[2]).floor().max(Vec2::ZERO), q[0].max(q[1]).max(q[2]).ceil());
            for y in a.y as usize..(b.y as usize).min(h) {
                for x in a.x as usize..(b.x as usize).min(w) {
                    let p = Vec2::new(x as f32 + 0.5, y as f32 + 0.5);
                    let u = (q[2] - q[1]).perp_dot(p - q[1]) / area;
                    let v = (q[0] - q[2]).perp_dot(p - q[2]) / area;
                    let s = 1.0 - u - v;
                    if u < 0.0 || v < 0.0 || s < 0.0 {
                        continue;
                    }
                    let deep = t[0].z * u + t[1].z * v + t[2].z * s;
                    if deep < seen[y * w + x].0 {
                        seen[y * w + x] = (deep, *zone as u8 + 1, shine);
                    }
                }
            }
        }
        // A dot is what most of it is.
        let mut raw = vec![(0u8, 0.0f32); wide * high];
        for (i, r) in raw.iter_mut().enumerate() {
            let (x, y) = (i % wide * FINE, i / wide * FINE);
            let (mut n, mut sum, mut all) = ([0u32; ZONES + 1], 0.0, 0);
            for (_, z, s) in (0..FINE * FINE).map(|j| seen[(y + j / FINE) * w + x + j % FINE]) {
                n[z as usize] += 1;
                if z > 0 {
                    sum += s;
                    all += 1;
                }
            }
            if all * 9 >= 4 * (FINE * FINE) as u32 {
                let z = (1..=ZONES).max_by_key(|z| n[*z]).unwrap_or(2);
                *r = (z as u8, sum / all as f32);
            }
        }
        // (A quarter of each part in each shade, whatever it is painted.)
        let mut steps = [[0.0f32; 3]; ZONES];
        for (z, s) in steps.iter_mut().enumerate() {
            let mut all: Vec<f32> = raw.iter().filter(|r| r.0 as usize == z + 1).map(|r| r.1).collect();
            all.sort_by(f32::total_cmp);
            if !all.is_empty() {
                *s = [0.14, 0.40, 0.70].map(|u| all[(u * (all.len() - 1) as f32) as usize]);
            }
        }
        let (mut mids, mut count) = ([[0.0f32; 2]; ZONES], [0.0f32; ZONES]);
        let dots = raw.iter().enumerate().map(|(i, (z, s))| {
            if *z == 0 {
                return 0;
            }
            let z = *z as usize - 1;
            count[z] += 1.0;
            mids[z][0] += (i % wide) as f32 + 0.5;
            mids[z][1] += (i / wide) as f32 + 0.5;
            1 + 4 * z as u8 + steps[z].iter().filter(|x| *s > **x).count() as u8
        }).collect();
        for (m, n) in mids.iter_mut().zip(count) {
            *m = m.map(|x| x / n.max(1.0));
        }
        Figure { wide, high, dots, mids }
    }

    /// Which part a dot belongs to.
    fn at(&self, x: i32, y: i32) -> Option<usize> {
        if x < 0 || y < 0 || x >= self.wide as i32 || y >= self.high as i32 {
            return None;
        }
        (self.dots[y as usize * self.wide + x as usize] as usize).checked_sub(1).map(|d| d / 4)
    }

    /// Its top middle at (x, y), a dot `one` pixels wide. `zaps`: parts that have just been hit; `t`: a clock.
    #[allow(clippy::too_many_arguments)]
    pub fn draw(&self, out: &mut Out, x: f32, y: f32, one: f32, worn: &[f32; ZONES], zaps: &[f32; ZONES], t: f32, show: f32) {
        let one = one.round().max(1.0);
        let left = (x - self.wide as f32 * one * 0.5).round();
        let tick = (t * 14.0) as u32;
        let own: [C; ZONES] = std::array::from_fn(|z| mix(color(worn[z]), BONE, zaps[z] * 1.5));
        for j in 0..self.high {
            let mut i = 0;
            while i < self.wide {
                let d = self.dots[j * self.wide + i];
                let from = i;
                i += 1;
                let Some(d) = (d as usize).checked_sub(1) else { continue };
                let (z, shade) = (d / 4, d % 4);
                let (px, py) = (from as i32, j as i32);
                let mut off = 0.0;
                if worn[z] >= 1.0 {
                    // Only its edge is left, a little off its place, and that comes and goes.
                    let edge = [(1, 0), (-1, 0), (0, 1), (0, -1)].iter().any(|d| self.at(px + d.0, py + d.1) != Some(z));
                    if !edge && (px + py) % 4 != 0 || chance(tick / 3, py as u32 / 3 + z as u32 * 50) > 0.90 {
                        continue;
                    }
                    let way = (self.mids[z][0] - self.wide as f32 * 0.5).signum();
                    off = way * if z >= 2 { 2.0 } else { 0.0 };
                } else {
                    // (Holes where it is worn, more and more of them; most of them near its edge.)
                    if worn[z] > SLIGHT && chance(px as u32 / 2 + 31 * z as u32, py as u32 / 2) < (worn[z] - SLIGHT) * 0.30 {
                        continue;
                    }
                    while i < self.wide && self.dots[j * self.wide + i] == d as u8 + 1 && worn[z] <= SLIGHT {
                        i += 1;
                    }
                }
                if zaps[z] > 0.05 {
                    // (A hit goes through its rows.)
                    off += ((chance(py as u32 / 2, tick) - 0.5) * 7.0 * zaps[z].min(1.0)).round();
                }
                let c = own[z].map(|v| (v as f32 * if worn[z] >= 1.0 { 0.9 } else { SHADES[shade] }) as u8);
                rect(out, left + (from as f32 + off) * one, y + j as f32 * one, (i - from) as f32 * one, one, see(c, show));
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_robot_has_a_figure_of_its_own() {
        margins::plug_in();
        let app = crate::alone(3, margins::play::MATCH, [0; 2], margins::stage::FIRST).unwrap();
        let parts = &app.world.resource::<russet_core::grunge::Parts>().0;
        let hulls = &app.world.resource::<russet_core::hull::Hulls>().0;
        let mut all = Vec::new();
        for i in margins::play::squad(parts, 0) {
            let f = of(&parts[i], hulls, 56);
            assert!(f.high == 56 && (18..56).contains(&f.wide), "{} wide", f.wide);
            for z in 0..ZONES {
                let n = f.dots.iter().filter(|d| **d > 0 && (**d as usize - 1) / 4 == z).count();
                assert!(n > if z == 0 { 20 } else { 40 }, "{}: {} has {n} dots", parts[i].name, wear::NAMES[z]);
            }
            // (Its right arm is on the right, its head on top.)
            assert!(f.mids[2][0] > f.mids[3][0] + 8.0 && f.mids[4][0] > f.mids[5][0] && f.mids[0][1] < f.mids[1][1] && f.mids[1][1] < f.mids[4][1]);
            let mut out = Vec::new();
            f.draw(&mut out, 0.0, 0.0, 3.0, &[0.0, 0.2, 0.5, 0.8, 1.0, 0.0], &[0.0, 0.5, 0.0, 0.0, 0.0, 0.0], 1.0, 1.0);
            assert!((200..2500).contains(&out.len()), "{}", out.len());
            if !all.contains(&f.dots) {
                all.push(f.dots.clone());
            }
        }
        // (The bench has some of the same make as those on the field.)
        assert!(all.len() >= 7, "{} different ones", all.len());
    }
}
