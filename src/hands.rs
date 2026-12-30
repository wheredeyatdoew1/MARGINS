//! Hands in one piece: a wrist, a palm, a thumb and four fingers that run into each other without a seam. Each way a hand
//! can be closed is worked out once, from soft shapes that melt together, and kept.
//! Its own places: x along the fingers from the wrist, y out of its back, z towards the thumb.

use crate::crew::Grip;
use glam::{Quat, Vec3};
use std::collections::HashMap;
use std::sync::{Arc, LazyLock, Mutex};

/// A finished skin: places, which way out is, triangles.
#[derive(Default)]
pub struct Skin {
    pub at: Vec<Vec3>,
    pub out: Vec<Vec3>,
    pub tri: Vec<[u32; 3]>,
}

/// How far apart the places of the skin are.
const STEP: f32 = 0.0048;

/// A round bone from `a` to `b`, so thick at each end.
#[derive(Clone, Copy)]
struct Bone {
    a: Vec3,
    b: Vec3,
    ra: f32,
    rb: f32,
}

impl Bone {
    fn off(&self, p: Vec3) -> f32 {
        let e = self.b - self.a;
        let t = ((p - self.a).dot(e) / e.length_squared().max(1e-12)).clamp(0.0, 1.0);
        p.distance(self.a + e * t) - (self.ra + (self.rb - self.ra) * t)
    }
}

/// Both together, melted over a width of `k` where they meet.
fn melt(a: f32, b: f32, k: f32) -> f32 {
    let h = (k - (a - b).abs()).max(0.0) / k;
    a.min(b) - h * h * k * 0.25
}

struct Hand {
    /// The palm: its middle, half its size, how round.
    palm: [(Vec3, Vec3, f32); 2],
    wrist: Bone,
    heel: Bone,
    mound: Bone,
    fingers: Vec<Vec<Bone>>,
    fill: Vec<Bone>,
}

impl Hand {
    fn new(g: Grip, wrist: f32) -> Hand {
        let mut fingers = Vec::new();
        let mut fill = Vec::new();
        for f in 0..5 {
            let bend = g.0[f];
            let (base, dir, long, r) = if f == 0 {
                (Vec3::new(0.012, -0.004, 0.026), Vec3::new(0.62, -0.12, 0.78) - Vec3::new(0.0, 0.55, 1.05) * bend, 0.062, 0.0125)
            } else {
                let a = [0.0, 0.17, 0.04, -0.10, -0.26][f] * g.1;
                (Vec3::new(0.060, 0.0, [0.0, 0.030, 0.0105, -0.0095, -0.0285][f]), Vec3::new(a.cos(), 0.0, a.sin()), [0.0, 0.066, 0.074, 0.068, 0.054][f], 0.0108)
            };
            let dir = dir.normalize();
            // Three pieces, each bent a little further towards the palm.
            let axis = dir.cross(-Vec3::Y).normalize_or(Vec3::Z);
            let mut p = base;
            let mut way = vec![base];
            for (i, l) in [0.42, 0.32, 0.26].into_iter().enumerate() {
                let deg = bend * [78.0, 172.0, 245.0][i] * if f == 0 { 0.32 } else { 1.0 };
                p += Quat::from_axis_angle(axis, deg.to_radians()) * dir * long * l;
                way.push(p);
            }
            // A closed hand has its thumb across the front of its fingers: out from the palm at its first joint, round
            // the first finger at its second, and flat on the next one.
            let thin: &[f32] = if f == 0 && bend > 0.7 {
                way = [(0.004, -0.004, 0.020), (0.022, -0.022, 0.0385), (0.0440, -0.0400, 0.0345), (0.0500, -0.0475, 0.0150), (0.0505, -0.0475, -0.0065)].map(|(a, b, c)| Vec3::new(a, b, c)).to_vec();
                &[1.25, 1.12, 1.0, 0.95, 0.80]
            } else {
                &[1.0, 0.98, 0.92, 0.76]
            };
            fingers.push(way.windows(2).zip(thin.windows(2)).map(|(w, t)| Bone { a: w[0], b: w[1], ra: r * t[0], rb: r * t[1] }).collect());
            if f > 0 && bend > 0.9 {
                // (Nothing to see through between a closed finger and the palm.)
                let m = base + Vec3::new(-0.010, -0.018, 0.0);
                fill.push(Bone { a: m, b: m, ra: 0.0128, rb: 0.0128 });
            }
        }
        let first: &Bone = &(&fingers[0] as &Vec<Bone>)[0];
        let mound = Bone { a: Vec3::new(0.010, -0.003, 0.010), b: first.a.lerp(first.b, 0.55), ra: 0.0165, rb: 0.0125 };
        Hand {
            palm: [(Vec3::new(0.044, 0.0, 0.0015), Vec3::new(0.028, 0.0150, 0.0400), 0.0145), (Vec3::new(0.030, 0.0005, 0.001), Vec3::new(0.026, 0.0165, 0.0310), 0.0160)],
            wrist: Bone { a: Vec3::new(-0.010, 0.0, 0.0), b: Vec3::new(-0.002, 0.0, 0.0), ra: wrist, rb: wrist },
            heel: Bone { a: Vec3::new(-0.002, 0.0, 0.0), b: Vec3::new(0.030, 0.0, 0.0), ra: wrist * 0.94, rb: 0.0165 },
            mound,
            fingers,
            fill,
        }
    }

    /// How far outside of it a place is (below 0: inside).
    fn off(&self, p: Vec3) -> f32 {
        let mut d = melt(self.wrist.off(p), self.heel.off(p), 0.010);
        for (m, half, r) in self.palm {
            let q = (p - m).abs() - (half - r).max(Vec3::ZERO);
            d = melt(d, q.max(Vec3::ZERO).length() + q.max_element().min(0.0) - r, 0.022);
        }
        d = melt(d, self.mound.off(p), 0.014);
        for (f, bones) in self.fingers.iter().enumerate() {
            let mut own = f32::MAX;
            for b in &bones[1..] {
                own = own.min(b.off(p));
            }
            // (Only its first piece melts into the palm: its tip may lie on it.)
            d = melt(d, bones[0].off(p), if f == 0 { 0.012 } else { 0.0085 });
            d = melt(d, own, 0.0022);
        }
        for b in &self.fill {
            d = melt(d, b.off(p), 0.004);
        }
        d
    }

    fn skin(&self) -> Skin {
        let (mut lo, mut hi) = (Vec3::splat(f32::MAX), Vec3::splat(f32::MIN));
        for b in self.fingers.iter().flatten().chain([&self.wrist, &self.heel, &self.mound]) {
            for (p, r) in [(b.a, b.ra), (b.b, b.rb)] {
                (lo, hi) = (lo.min(p - r), hi.max(p + r));
            }
        }
        for (m, half, _) in self.palm {
            (lo, hi) = (lo.min(m - half), hi.max(m + half));
        }
        let lo = lo - STEP * 2.5;
        let n = ((hi - lo) / STEP + 2.5).as_uvec3().to_array().map(|x| x as usize + 1);
        let id = |[x, y, z]: [usize; 3]| x + n[0] * (y + n[1] * z);
        let place = |[x, y, z]: [usize; 3]| lo + Vec3::new(x as f32, y as f32, z as f32) * STEP;
        // (Only near the skin is it worth knowing exactly: by blocks of eight a side.)
        const B: usize = 8;
        let mut far = vec![f32::MAX; n[0] * n[1] * n[2]];
        for z in (0..n[2]).step_by(B) {
            for y in (0..n[1]).step_by(B) {
                for x in (0..n[0]).step_by(B) {
                    let d = self.off(lo + (Vec3::new(x as f32, y as f32, z as f32) + 0.5 * (B - 1) as f32) * STEP);
                    let near = d.abs() < 0.5 * B as f32 * STEP * 1.8;
                    for (i, j, k) in (z..(z + B).min(n[2])).flat_map(|k| (y..(y + B).min(n[1])).flat_map(move |j| (x..(x + B).min(n[0])).map(move |i| (i, j, k)))) {
                        far[id([i, j, k])] = if near { self.off(place([i, j, k])) } else { d };
                    }
                }
            }
        }
        // A place in every cell the skin goes through, joined where it crosses an edge.
        let grad = |p: Vec3| {
            const E: f32 = 0.0009;
            Vec3::from([Vec3::X, Vec3::Y, Vec3::Z].map(|a| self.off(p + a * E) - self.off(p - a * E))).normalize_or(Vec3::Y)
        };
        let mut out = Skin::default();
        let mut cell = vec![u32::MAX; far.len()];
        for z in 0..n[2] - 1 {
            for y in 0..n[1] - 1 {
                for x in 0..n[0] - 1 {
                    let c: [([usize; 3], f32); 8] = std::array::from_fn(|k| { let q = [x + (k & 1), y + (k >> 1 & 1), z + (k >> 2)]; (q, far[id(q)]) });
                    if c.iter().all(|c| c.1 < 0.0) || c.iter().all(|c| c.1 >= 0.0) {
                        continue;
                    }
                    let (mut sum, mut many) = (Vec3::ZERO, 0.0);
                    for i in 0..8usize {
                        for a in 0..3 {
                            let j = i | 1 << a;
                            if j != i && (c[i].1 < 0.0) != (c[j].1 < 0.0) {
                                let t = c[i].1 / (c[i].1 - c[j].1);
                                sum += place(c[i].0).lerp(place(c[j].0), t);
                                many += 1.0;
                            }
                        }
                    }
                    let mut p = sum / many;
                    for _ in 0..2 {
                        p -= grad(p) * self.off(p).clamp(-STEP * 0.5, STEP * 0.5);
                    }
                    cell[id([x, y, z])] = out.at.len() as u32;
                    out.at.push(p);
                    out.out.push(grad(p));
                }
            }
        }
        for z in 1..n[2] - 1 {
            for y in 1..n[1] - 1 {
                for x in 1..n[0] - 1 {
                    let here = far[id([x, y, z])] < 0.0;
                    for a in 0..3 {
                        let mut q = [x, y, z];
                        q[a] += 1;
                        if (far[id(q)] < 0.0) == here {
                            continue;
                        }
                        let (b, c) = ((a + 1) % 3, (a + 2) % 3);
                        let at = |db: usize, dc: usize| { let mut q = [x, y, z]; q[b] -= db; q[c] -= dc; cell[id(q)] };
                        let mut f = [at(1, 1), at(0, 1), at(0, 0), at(1, 0)];
                        if f.contains(&u32::MAX) {
                            continue;
                        }
                        if !here {
                            f.swap(1, 3);
                        }
                        // (Cut across its shorter way.)
                        let d = |i: usize, j: usize| out.at[f[i] as usize].distance_squared(out.at[f[j] as usize]);
                        out.tri.extend(if d(0, 2) <= d(1, 3) { [[f[0], f[1], f[2]], [f[0], f[2], f[3]]] } else { [[f[0], f[1], f[3]], [f[1], f[2], f[3]]] });
                    }
                }
            }
        }
        out
    }
}

type Known = HashMap<([u32; 6], u32), Arc<Skin>>;

/// A hand closed like that, on a wrist so thick (both as large as it is made here).
pub fn made(g: Grip, wrist: f32) -> Arc<Skin> {
    static KNOWN: LazyLock<Mutex<Known>> = LazyLock::new(Mutex::default);
    let thick = (wrist * 1000.0).round() as u32;
    let key = ([g.0[0], g.0[1], g.0[2], g.0[3], g.0[4], g.1].map(f32::to_bits), thick);
    if let Some(s) = KNOWN.lock().ok().and_then(|k| k.get(&key).cloned()) {
        return s;
    }
    let s = Arc::new(Hand::new(g, thick as f32 / 1000.0).skin());
    if let Ok(mut k) = KNOWN.lock() {
        k.insert(key, s.clone());
    }
    s
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Every hand is one closed skin that looks outward, with a triangle on both sides of every edge.
    #[test]
    fn a_hand_is_all_of_a_piece() {
        for g in crate::actor::GRIPS {
            let t = std::time::Instant::now();
            let s = Hand::new(g, 0.021).skin();
            let mut edges: HashMap<(u32, u32), i32> = HashMap::new();
            for t in &s.tri {
                for k in 0..3 {
                    let (a, b) = (t[k], t[(k + 1) % 3]);
                    *edges.entry((a.min(b), a.max(b))).or_default() += if a < b { 1 } else { -1 };
                }
            }
            assert!(edges.values().all(|n| *n == 0), "{:?}", g.0);
            let vol: f32 = s.tri.iter().map(|t| { let [a, b, c] = t.map(|i| s.at[i as usize]); a.dot(b.cross(c)) / 6.0 }).sum();
            assert!(vol > 5e-5 && vol < 6e-4, "{vol}");
            // One piece: from any place every other can be reached.
            let mut of: Vec<usize> = (0..s.at.len()).collect();
            fn root(of: &mut [usize], mut i: usize) -> usize { while of[i] != i { of[i] = of[of[i]]; i = of[i]; } i }
            for t in &s.tri {
                for k in 1..3 {
                    let (a, b) = (root(&mut of, t[0] as usize), root(&mut of, t[k] as usize));
                    of[a] = b;
                }
            }
            let one = root(&mut of, 0);
            assert!((0..s.at.len()).all(|i| root(&mut of, i) == one), "{:?}", g.0);
            eprintln!("{} places, {} triangles, {:?}", s.at.len(), s.tri.len(), t.elapsed());
        }
    }
}
