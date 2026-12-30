//! What figures and rooms are made of when they are drawn in the interface ([`russet_render::inset`]): skins over rows
//! of points, limbs along a line, flat blades with sharp edges, blocks. Each brings its colours and the line round it.
//! Metres; x is ahead, y up, +z its right.

use glam::{Quat, Vec2, Vec3};
use russet_render::inset::{Model, Point};
use std::collections::HashMap;

pub type Rgb = [u8; 3];

pub fn mix(a: Rgb, b: Rgb, k: f32) -> Rgb {
    std::array::from_fn(|i| (a[i] as f32 + (b[i] as f32 - a[i] as f32) * k).round().clamp(0.0, 255.0) as u8)
}

/// A line of values: at `t`, between the pairs (where, how much) it lies between.
pub fn along(keys: &[(f32, f32)], t: f32) -> f32 {
    let mut a = keys[0];
    for &b in keys {
        if t <= b.0 {
            return if b.0 - a.0 < 1e-6 { b.1 } else { a.1 + (b.1 - a.1) * ((t - a.0) / (b.0 - a.0)).clamp(0.0, 1.0) };
        }
        a = b;
    }
    a.1
}

/// The same without corners.
pub fn soft(keys: &[(f32, f32)], t: f32) -> f32 {
    let n = keys.len();
    let i = keys.iter().rposition(|k| k.0 <= t).unwrap_or(0).min(n.saturating_sub(2));
    if n < 2 {
        return keys[0].1;
    }
    let (a, b) = (keys[i], keys[i + 1]);
    let d = (b.0 - a.0).max(1e-6);
    let k = ((t - a.0) / d).clamp(0.0, 1.0);
    // (Slopes that never overshoot.)
    let slope = |j: usize| {
        if j == 0 || j + 1 >= n {
            return if j == 0 { (keys[1].1 - keys[0].1) / (keys[1].0 - keys[0].0).max(1e-6) } else { (keys[n - 1].1 - keys[n - 2].1) / (keys[n - 1].0 - keys[n - 2].0).max(1e-6) };
        }
        let (l, r) = ((keys[j].1 - keys[j - 1].1) / (keys[j].0 - keys[j - 1].0).max(1e-6), (keys[j + 1].1 - keys[j].1) / (keys[j + 1].0 - keys[j].0).max(1e-6));
        if l * r <= 0.0 { 0.0 } else { 2.0 * l * r / (l + r) }
    };
    let (m0, m1) = (slope(i) * d, slope(i + 1) * d);
    let (k2, k3) = (k * k, k * k * k);
    (2.0 * k3 - 3.0 * k2 + 1.0) * a.1 + (k3 - 2.0 * k2 + k) * m0 + (3.0 * k2 - 2.0 * k3) * b.1 + (k3 - k2) * m1
}

/// A smooth way through these places.
#[derive(Clone)]
pub struct Way(pub Vec<Vec3>);

impl Way {
    pub fn at(&self, t: f32) -> Vec3 {
        let p = &self.0;
        let n = p.len();
        if n == 2 {
            return p[0].lerp(p[1], t);
        }
        let x = t.clamp(0.0, 1.0) * (n - 1) as f32;
        let i = (x as usize).min(n - 2);
        let k = x - i as f32;
        let (b, c) = (p[i], p[i + 1]);
        let a = if i == 0 { b * 2.0 - c } else { p[i - 1] };
        let d = if i + 2 >= n { c * 2.0 - b } else { p[i + 2] };
        0.5 * (2.0 * b + (c - a) * k + (2.0 * a - 5.0 * b + 4.0 * c - d) * k * k + (3.0 * b - a - 3.0 * c + d) * k * k * k)
    }
    pub fn goes(&self, t: f32) -> Vec3 {
        (self.at((t + 0.01).min(1.0)) - self.at((t - 0.01).max(0.0))).normalize_or(Vec3::Y)
    }
}

/// How a skin is drawn: how sharp an edge still is a curve (cosine), its line (None: as the picture has it), how wide
/// that is, and whether it shines by itself.
#[derive(Clone, Copy)]
pub struct Look {
    pub crease: f32,
    pub ink: Rgb,
    pub wide: f32,
    pub shines: bool,
    /// It is as it is painted, but shadows fall on it.
    pub back: bool,
}
pub const PLAIN: Look = Look { crease: 0.55, ink: [0; 3], wide: 1.0, shines: false, back: false };

/// What lies between two ends of a limb.
#[derive(Clone, Copy, PartialEq)]
pub enum End {
    Open,
    Flat,
    Round,
}

#[derive(Default)]
pub struct Clay {
    pub points: Vec<Point>,
    pub idx: Vec<u32>,
}

/// Triangles before they are finished: places, corners with their colour and place in the image.
#[derive(Default)]
pub struct Raw {
    pub at: Vec<Vec3>,
    pub tri: Vec<([u32; 3], [Rgb; 3])>,
    pub uv: Vec<Vec2>,
}

impl Raw {
    pub fn turned(mut self, q: Quat, by: Vec3) -> Raw {
        self.at.iter_mut().for_each(|p| *p = q * *p + by);
        self
    }
    /// The other side's.
    pub fn mirrored(mut self) -> Raw {
        self.at.iter_mut().for_each(|p| p.z = -p.z);
        self.tri.iter_mut().for_each(|(t, c)| { t.swap(1, 2); c.swap(1, 2); });
        self
    }
    pub fn moved(mut self, f: impl Fn(Vec3) -> Vec3) -> Raw {
        self.at.iter_mut().for_each(|p| *p = f(*p));
        self
    }
}

/// Rows of as many places each, joined. `round`: the last of a row meets the first. The colour goes by row and column
/// (0 to 1); `hard`: one colour to a face, from its middle.
pub fn skin(rows: &[Vec<Vec3>], round: bool, ends: [End; 2], hard: bool, paint: &dyn Fn(f32, f32) -> Rgb) -> Raw {
    let (r, n) = (rows.len(), rows[0].len());
    let mut out = Raw { at: rows.concat(), ..Default::default() };
    let cols = if round { n } else { n - 1 };
    let (fr, fc) = (1.0 / (r - 1).max(1) as f32, 1.0 / cols as f32);
    let mut face = |a: usize, b: usize, c: usize, i: usize, j: usize, q: [(usize, usize); 3]| {
        let col = if hard { [paint((i as f32 + 0.5) * fr, (j as f32 + 0.5) * fc); 3] } else { q.map(|(i, j)| paint(i as f32 * fr, j as f32 * fc)) };
        out.tri.push(([a as u32, b as u32, c as u32], col));
    };
    for i in 0..r - 1 {
        for j in 0..cols {
            let k = (j + 1) % n;
            let (a, b, c, d) = (i * n + j, i * n + k, (i + 1) * n + k, (i + 1) * n + j);
            face(a, d, c, i, j, [(i, j), (i + 1, j), (i + 1, j + 1)]);
            face(a, c, b, i, j, [(i, j), (i + 1, j + 1), (i, j + 1)]);
        }
    }
    for (e, i) in [(ends[0], 0), (ends[1], r - 1)] {
        if e == End::Open || !round {
            continue;
        }
        let mid = rows[i].iter().sum::<Vec3>() / n as f32;
        out.at.push(mid);
        let m = out.at.len() as u32 - 1;
        let c = paint(if hard { ((i as f32) - 0.5).max(0.5) * fr } else { i as f32 * fr }, 0.0);
        for j in 0..n {
            let (a, b) = ((i * n + j) as u32, (i * n + (j + 1) % n) as u32);
            out.tri.push((if i == 0 { [m, a, b] } else { [m, b, a] }, [c; 3]));
        }
    }
    out
}

/// A limb along a way: `size` gives half its height (towards `up`) and half its width at `t`, `square` how square its
/// cut is (1: an oval, less: squarer).
pub struct Limb<'a> {
    pub way: Way,
    pub up: Vec3,
    pub size: &'a dyn Fn(f32) -> [f32; 2],
    pub square: f32,
    pub rows: usize,
    pub cols: usize,
    pub ends: [End; 2],
}

impl Limb<'_> {
    pub fn frame(&self, t: f32) -> (Vec3, Vec3, Vec3) {
        // (Carried along from the start, so that it doesn't twist.)
        let mut u = self.up;
        let n = 24;
        for i in 0..=((t * n as f32).round() as usize) {
            let w = self.way.goes(i as f32 / n as f32);
            u = (u - w * u.dot(w)).normalize_or(w.any_orthonormal_vector());
        }
        let w = self.way.goes(t);
        let u = (u - w * u.dot(w)).normalize_or(w.any_orthonormal_vector());
        (self.way.at(t), u, w.cross(u))
    }
    /// A place on it: `t` along, `a` round (turns, from `up` towards its side), so much further out.
    pub fn on(&self, t: f32, a: f32, out: f32) -> Vec3 {
        let (p, u, v) = self.frame(t);
        let s = (self.size)(t);
        let (sn, c) = (a * std::f32::consts::TAU).sin_cos();
        let pw = |x: f32| x.signum() * x.abs().powf(self.square);
        p + u * (s[0] + out) * pw(c) + v * (s[1] + out) * pw(sn)
    }
    pub fn raw(&self, hard: bool, paint: &dyn Fn(f32, f32) -> Rgb) -> Raw {
        self.cut(&(0..self.rows).map(|i| i as f32 / (self.rows - 1) as f32).collect::<Vec<_>>(), hard, paint)
    }
    /// With its rows just there.
    pub fn cut(&self, ts: &[f32], hard: bool, paint: &dyn Fn(f32, f32) -> Rgb) -> Raw {
        let ring = |t: f32| (0..self.cols).map(|j| self.on(t, j as f32 / self.cols as f32, 0.0)).collect::<Vec<_>>();
        let mut rows: Vec<Vec<Vec3>> = Vec::new();
        let mut at: Vec<f32> = Vec::new();
        let dome = |t: f32, s: f32, rows: &mut Vec<Vec<Vec3>>, at: &mut Vec<f32>| {
            let (p, u, v) = self.frame(t);
            let w = self.way.goes(t) * s;
            let r = (self.size)(t);
            let deep = r[0].min(r[1]);
            let mut list: Vec<Vec<Vec3>> = [0.35f32, 0.68, 0.92].iter().map(|k| {
                let q = (1.0 - k * k).sqrt();
                (0..self.cols).map(|j| {
                    let (sn, c) = (j as f32 / self.cols as f32 * std::f32::consts::TAU).sin_cos();
                    let pw = |x: f32| x.signum() * x.abs().powf(self.square);
                    p + w * deep * *k + u * r[0] * q * pw(c) + v * r[1] * q * pw(sn)
                }).collect()
            }).collect();
            if s < 0.0 {
                list.reverse();
            }
            at.extend([t; 3]);
            rows.extend(list);
        };
        if self.ends[0] == End::Round {
            dome(ts[0], -1.0, &mut rows, &mut at);
        }
        for t in ts {
            rows.push(ring(*t));
            at.push(*t);
        }
        if self.ends[1] == End::Round {
            dome(*ts.last().unwrap(), 1.0, &mut rows, &mut at);
        }
        let n = (rows.len() - 1) as f32;
        let to = |r: f32| { let x = r * n; let i = (x as usize).min(at.len() - 2); at[i] + (at[i + 1] - at[i]) * (x - i as f32) };
        let flat = self.ends.map(|e| if e == End::Round { End::Flat } else { e });
        let mut r = skin(&rows, true, flat, hard, &|r, c| paint(to(r), c));
        outward(&mut r);
        r
    }
}

/// A flat blade with sharp edges: a lock of hair, a leaf, a horn. It lies along a way with its broad side to `up`.
pub struct Blade<'a> {
    pub way: Way,
    /// Which way its broad side looks at `t`.
    pub up: &'a dyn Fn(f32) -> Vec3,
    pub wide: &'a dyn Fn(f32) -> f32,
    pub thick: &'a dyn Fn(f32) -> f32,
    /// Where its ridge is (0: the middle, 1: its edge towards way x up).
    pub ridge: f32,
    pub rows: usize,
}

impl Blade<'_> {
    /// A place on its broad side (or `under` it): `t` along, `x` from edge (-1) to edge (1).
    pub fn on(&self, t: f32, x: f32, out: f32, under: bool) -> Vec3 {
        let w = self.way.goes(t);
        let u = (self.up)(t);
        let u = (u - w * u.dot(w)).normalize_or(w.any_orthonormal_vector());
        let v = w.cross(u);
        let q = if x < self.ridge { (x + 1.0) / (self.ridge + 1.0) } else { (1.0 - x) / (1.0 - self.ridge) }.clamp(0.0, 1.0);
        // (Between a roof and a bow.)
        let h = (self.thick)(t) * (0.35 * q + 0.65 * (1.0 - (1.0 - q) * (1.0 - q)));
        self.way.at(t) + v * (self.wide)(t) * x + u * if under { -(0.55 * h + out) } else { h + out }
    }
    pub fn raw(&self, paint: &dyn Fn(f32, f32) -> Rgb, under: Option<Rgb>) -> Raw {
        const X: [f32; 9] = [-1.0, -0.82, -0.5, -0.2, 0.0, 0.2, 0.5, 0.82, 1.0];
        let rows: Vec<Vec<Vec3>> = (0..self.rows).map(|i| {
            let t = i as f32 / (self.rows - 1) as f32;
            X.iter().map(|x| self.on(t, *x, 0.0, false)).chain(X[1..8].iter().rev().map(|x| self.on(t, *x, 0.0, true))).collect()
        }).collect();
        let mut r = skin(&rows, true, [End::Flat, End::Flat], false, &|t, c| if c * 16.0 > 8.01 { under.unwrap_or_else(|| paint(t, 0.0)) } else { paint(t, X[((c * 16.0) as usize).min(8)]) });
        outward(&mut r);
        r
    }
    /// A patch on its broad side: from `a` to `b` along, between two lines across.
    pub fn patch(&self, a: f32, b: f32, lines: &dyn Fn(f32) -> [f32; 2], c: Rgb) -> Raw {
        let n = 10;
        let rows: Vec<Vec<Vec3>> = (0..=n).map(|i| {
            let k = i as f32 / n as f32;
            let t = a + (b - a) * k;
            let [x, y] = lines(k);
            (0..=4).map(|j| self.on(t, x + (y - x) * j as f32 / 4.0, 0.0016, false)).collect()
        }).collect();
        let mut r = skin(&rows, false, [End::Open; 2], false, &|_, _| c);
        // (Seen from above.)
        let up = (self.up)((a + b) * 0.5);
        turn_to(&mut r, up);
        r
    }
}

/// Has a sheet look towards `up`.
pub fn turn_to(r: &mut Raw, up: Vec3) {
    let n: Vec3 = r.tri.iter().map(|(t, _)| { let [a, b, c] = t.map(|i| r.at[i as usize]); (b - a).cross(c - a) }).sum();
    if n.dot(up) < 0.0 {
        r.tri.iter_mut().for_each(|(t, c)| { t.swap(1, 2); c.swap(1, 2); });
    }
}

/// Has a closed skin look outward.
pub fn outward(r: &mut Raw) {
    let mid = r.at.iter().sum::<Vec3>() / r.at.len() as f32;
    let vol: f32 = r.tri.iter().map(|(t, _)| { let [a, b, c] = t.map(|i| r.at[i as usize] - mid); a.dot(b.cross(c)) }).sum();
    if vol < 0.0 {
        r.tri.iter_mut().for_each(|(t, c)| { t.swap(1, 2); c.swap(1, 2); });
    }
}

/// A block between two outlines of as many corners each.
pub fn prism(a: &[Vec3], b: &[Vec3], c: Rgb) -> Raw {
    let mut r = skin(&[a.to_vec(), b.to_vec()], true, [End::Flat, End::Flat], false, &|_, _| c);
    outward(&mut r);
    r
}

pub fn block(half: Vec3, at: Vec3, c: Rgb) -> Raw {
    let ring = |y: f32| [(-1.0, -1.0), (1.0, -1.0), (1.0, 1.0), (-1.0, 1.0)].map(|(x, z)| at + half * Vec3::new(x, y, z));
    prism(&ring(-1.0), &ring(1.0), c)
}

impl Clay {
    pub fn len(&self) -> u32 {
        self.idx.len() as u32
    }
    pub fn is_empty(&self) -> bool {
        self.idx.is_empty()
    }

    /// Takes in a skin: works out its normals (an edge sharper than `look.crease` stays one) and which way its line goes.
    pub fn add(&mut self, r: &Raw, look: Look) {
        // Corners in the same place are one.
        let key = |p: Vec3| (p * 20000.0).round().as_ivec3();
        let mut same: HashMap<glam::IVec3, u32> = HashMap::with_capacity(r.at.len());
        let one: Vec<u32> = r.at.iter().map(|p| { let n = same.len() as u32; *same.entry(key(*p)).or_insert(n) }).collect();
        let mut on: Vec<Vec<(Vec3, f32)>> = vec![Vec::new(); same.len()];
        let faces: Vec<Vec3> = r.tri.iter().map(|(t, _)| { let [a, b, c] = t.map(|i| r.at[i as usize]); (b - a).cross(c - a) }).collect();
        for ((t, _), n) in r.tri.iter().zip(&faces) {
            let u = n.normalize_or_zero();
            if u == Vec3::ZERO {
                continue;
            }
            for k in 0..3 {
                let [a, b, c] = [0, 1, 2].map(|j| r.at[t[(k + j) % 3] as usize]);
                // (By its angle there, so that how it is cut up doesn't matter.)
                on[one[t[k] as usize] as usize].push((u, (b - a).angle_between(c - a)));
            }
        }
        let line: Vec<Vec3> = on.iter().map(|l| {
            // (Each direction once: a corner of a block goes out along its diagonal.)
            let mut seen: Vec<Vec3> = Vec::new();
            for (u, _) in l {
                if seen.iter().all(|s| s.dot(*u) < 0.95) {
                    seen.push(*u);
                }
            }
            seen.iter().sum::<Vec3>().normalize_or_zero()
        }).collect();
        let small = |v: Vec3| { let v = v * 127.0; [v.x.round() as i8, v.y.round() as i8, v.z.round() as i8, 0] };
        let mut made: HashMap<(u32, [i8; 4], Rgb), u32> = HashMap::with_capacity(r.at.len());
        for ((t, c), n) in r.tri.iter().zip(&faces) {
            let u = n.normalize_or_zero();
            if u == Vec3::ZERO {
                continue;
            }
            for k in 0..3 {
                let i = t[k] as usize;
                let w = one[i] as usize;
                let m = on[w].iter().filter(|(v, _)| v.dot(u) > look.crease).map(|(v, a)| *v * *a).sum::<Vec3>().normalize_or(u);
                let m = small(m);
                let p = *made.entry((t[k], m, c[k])).or_insert_with(|| {
                    self.points.push(Point {
                        pos: r.at[i].to_array(), normal: m, rgba: [c[k][0], c[k][1], c[k][2], if look.back { 96 } else if look.shines { 0 } else { 255 }],
                        uv: r.uv.get(i).map_or([-1.0; 2], |v| v.to_array()), line: small(line[w]), ink: [look.ink[0], look.ink[1], look.ink[2], (look.wide * 128.0).clamp(0.0, 255.0) as u8],
                    });
                    self.points.len() as u32 - 1
                });
                self.idx.push(p);
            }
        }
    }

    /// Takes in a skin that is round everywhere: places, each with which way out is.
    pub fn melted(&mut self, at: impl Iterator<Item = (Vec3, Vec3)>, tri: impl Iterator<Item = [u32; 3]>, c: Rgb) {
        let first = self.points.len() as u32;
        self.points.extend(at.map(|(p, n)| {
            let n = (n * 127.0).round().to_array().map(|x| x as i8);
            let n = [n[0], n[1], n[2], 0];
            Point { pos: p.to_array(), normal: n, rgba: [c[0], c[1], c[2], 255], uv: [-1.0; 2], line: n, ink: [0, 0, 0, 128] }
        }));
        self.idx.extend(tri.flatten().map(|i| i + first));
    }

    pub fn model(self, image: Option<(u32, u32, Vec<u8>)>) -> Model {
        Model { points: self.points, idx: self.idx, image }
    }
}
