//! Pilots who move: a body is built once, standing with its arms and legs apart, and then bent into whatever pose comes
//! next, every point with the bones it belongs to. That is quick enough for a room full of them in every picture.
//! Metres; x is ahead, y up, +z their right.

use crate::crew::{self, FIST, Grip, HOLD, Joints, LOOSE, Look, Of, PEACE, POINT, Pose, STICK, Suit};
use glam::{Mat3, Quat, Vec3};
use russet_render::inset::{Piece, Point};

/// A hand laid flat on something, and one that is open.
pub const FLAT: Grip = Grip([0.10, 0.10, 0.10, 0.12, 0.14], 0.45);
/// How a hand can be, by number.
pub const GRIPS: [Grip; 7] = [LOOSE, FIST, HOLD, POINT, PEACE, FLAT, STICK];
pub const EASY: u8 = 0;
pub const SHUT: u8 = 1;
pub const ROUND: u8 = 2;
pub const FINGER: u8 = 3;
pub const TWO: u8 = 4;
pub const OPEN: u8 = 5;
pub const STEERS: u8 = 6;

/// A pose, all of which can lie between two others: the hips, how pelvis, chest and head are turned (degrees: leans to
/// its left, turns to its left, tips back), the ankles with how far toes turn out and heels come up, which way the knees
/// go, and the hands: wrist, where the elbow goes, along the fingers, out of the back of it.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Act {
    pub hip: Vec3,
    pub pelvis: Vec3,
    pub chest: Vec3,
    pub head: Vec3,
    pub feet: [(Vec3, f32, f32); 2],
    pub knees: [f32; 2],
    pub hands: [[Vec3; 4]; 2],
    pub grip: [u8; 2],
}

const fn v(x: f32, y: f32, z: f32) -> Vec3 {
    Vec3::new(x, y, z)
}

/// Upright, arms at the sides.
pub const UPRIGHT: Act = Act {
    hip: v(0.0, 0.793, 0.0), pelvis: Vec3::ZERO, chest: v(0.0, 0.0, 1.0), head: Vec3::ZERO,
    feet: [(v(0.0, 0.085, 0.10), 12.0, 0.0), (v(0.0, 0.085, -0.10), 12.0, 0.0)], knees: [0.15; 2],
    hands: [[v(0.045, 0.745, 0.225), v(-0.6, 0.0, 0.7), v(0.12, -1.0, -0.02), v(0.15, 0.1, 1.0)], [v(0.045, 0.745, -0.225), v(-0.6, 0.0, -0.7), v(0.12, -1.0, 0.02), v(0.15, 0.1, -1.0)]],
    grip: [EASY; 2],
};

impl Act {
    pub fn mix(&self, b: &Act, u: f32) -> Act {
        let u = u.clamp(0.0, 1.0);
        let f = |a: f32, b: f32| a + (b - a) * u;
        Act {
            hip: self.hip.lerp(b.hip, u), pelvis: self.pelvis.lerp(b.pelvis, u), chest: self.chest.lerp(b.chest, u), head: self.head.lerp(b.head, u),
            feet: std::array::from_fn(|i| (self.feet[i].0.lerp(b.feet[i].0, u), f(self.feet[i].1, b.feet[i].1), f(self.feet[i].2, b.feet[i].2))),
            knees: std::array::from_fn(|i| f(self.knees[i], b.knees[i])),
            hands: std::array::from_fn(|i| std::array::from_fn(|k| self.hands[i][k].lerp(b.hands[i][k], u))),
            grip: if u < 0.5 { self.grip } else { b.grip },
        }
    }
    /// The other way round.
    pub fn mirrored(&self) -> Act {
        let m = |p: Vec3| v(p.x, p.y, -p.z);
        let t = |p: Vec3| v(-p.x, -p.y, p.z);
        Act {
            hip: m(self.hip), pelvis: t(self.pelvis), chest: t(self.chest), head: t(self.head),
            feet: [1, 0].map(|i| (m(self.feet[i].0), self.feet[i].1, self.feet[i].2)), knees: [self.knees[1], self.knees[0]],
            hands: [1, 0].map(|i| self.hands[i].map(m)), grip: [self.grip[1], self.grip[0]],
        }
    }
    pub fn pose(&self) -> Pose {
        Pose {
            hip: self.hip, pelvis: self.pelvis.to_array(), chest: self.chest.to_array(), head: self.head.to_array(),
            feet: self.feet.map(|f| (f.0, f.1)), knees: self.knees, hands: self.hands.map(|h| (h[0], h[1], h[2], h[3], LOOSE)),
        }
    }
}

/// How it stands when it is built: everything clear of everything else.
fn apart() -> Act {
    let hand = |s: f32| [v(0.06, 0.900, s * 0.50), v(-1.0, 0.0, 0.0), v(0.10, -0.60, s * 0.80), v(0.0, 0.80, s * 0.60)];
    Act { hip: v(0.0, 0.775, 0.0), chest: Vec3::ZERO, feet: [(v(0.0, 0.085, 0.19), 0.0, 0.0), (v(0.0, 0.085, -0.19), 0.0, 0.0)], knees: [0.15; 2], hands: [hand(1.0), hand(-1.0)], ..UPRIGHT }
}

// ---- Bones ----
const PELVIS: usize = 0;
const CHEST: usize = 1;
/// Of each side: upper arm, forearm, hand, thigh, shin, foot.
const SIDE: [usize; 2] = [2, 8];
const BONES: usize = 14;

/// Where a bone is, and how it is turned.
type Bone = (Vec3, Mat3);

/// Its first axis along `x`, the third one as near to `z` as it can be.
fn axes(x: Vec3, z: Vec3) -> Mat3 {
    let x = x.normalize_or(Vec3::X);
    let z = (z - x * z.dot(x)).normalize_or(x.any_orthonormal_vector());
    Mat3::from_cols(x, z.cross(x), z)
}

fn bones(j: &Joints, a: &Act) -> [Bone; BONES] {
    let mut out = [(Vec3::ZERO, Mat3::IDENTITY); BONES];
    out[PELVIS] = (j.hip, Mat3::from_quat(j.pelvis));
    out[CHEST] = (j.waist, Mat3::from_quat(j.chest));
    for (i, at) in SIDE.into_iter().enumerate() {
        let s = if i == 0 { 1.0 } else { -1.0 };
        let [p, q, r] = j.arms[i];
        // (Across the plane an arm bends in.)
        let n = (r - p).cross(j.poles[i][0]).normalize_or(Vec3::Y);
        out[at] = (p, axes(q - p, n));
        out[at + 1] = (q, axes(r - q, n));
        out[at + 2] = (r, axes(a.hands[i][2], a.hands[i][3]));
        let [p, q, r] = j.legs[i];
        let n = (r - p).cross(j.poles[i][1]).normalize_or(Vec3::Z);
        out[at + 3] = (p, axes(q - p, n));
        out[at + 4] = (q, axes(r - q, n));
        out[at + 5] = (r, Mat3::from_quat(Quat::from_rotation_y(-(a.feet[i].1 * s).to_radians()) * Quat::from_rotation_z(-a.feet[i].2.to_radians())));
    }
    out
}

fn ease(a: f32, b: f32, x: f32) -> f32 {
    let u = ((x - a) / (b - a)).clamp(0.0, 1.0);
    u * u * (3.0 - 2.0 * u)
}

pub struct Actor {
    points: Vec<Point>,
    pub idx: Vec<u32>,
    on: Vec<[(u8, f32); 4]>,
    /// Its bones as it was built.
    rest: [Bone; BONES],
    neck: Vec3,
    look: Look,
    /// Triangles that always show, and each hand closed in every way there is.
    always: Vec<[u32; 2]>,
    hands: [Vec<[u32; 2]>; 2],
    /// Runs of its points: those that always show, and those of a hand (which one, closed how).
    runs: Vec<(Option<(u8, u8)>, [u32; 2])>,
}

/// An actor in a pose: where their neck is.
#[derive(Clone, Copy, Debug)]
pub struct Posed {
    pub neck: Vec3,
    pub wrists: [Vec3; 2],
}

impl Actor {
    pub fn new(look: &Look, suit: &Suit) -> Actor {
        let a = apart();
        let f = crew::body(look, suit, &a.pose(), false, false, &GRIPS);
        let j = crew::joints(look, &a.pose());
        let rest = bones(&j, &a);
        let n = f.clay.points.len();
        let mut on = vec![[(CHEST as u8, 0.0f32); 4]; n];
        let mut own = vec![None; n];
        for (of, _, p, _) in &f.limbs {
            own[p[0] as usize..(p[0] + p[1]) as usize].fill(Some(*of));
        }
        let low = j.hip.y - 0.045;
        for (i, p) in f.clay.points.iter().enumerate() {
            let p = Vec3::from(p.pos);
            on[i] = match own[i] {
                Some(Of::Hand(k)) => [((SIDE[k as usize] + 2) as u8, 1.0), (0, 0.0), (0, 0.0), (0, 0.0)],
                Some(Of::Shoe(k)) => [((SIDE[k as usize] + 5) as u8, 1.0), (0, 0.0), (0, 0.0), (0, 0.0)],
                Some(Of::Arm(k)) => {
                    let [a, e, h] = j.arms[k as usize];
                    let b = SIDE[k as usize] as u8;
                    let up = ease(-0.035, 0.035, (p - a).dot((e - a).normalize()));
                    let fore = ease(-0.030, 0.030, (p - e).dot((h - a).normalize()));
                    [(CHEST as u8, 1.0 - up), (b, up * (1.0 - fore)), (b + 1, up * fore), (0, 0.0)]
                }
                Some(Of::Leg(k)) => {
                    let [a, e, h] = j.legs[k as usize];
                    let b = SIDE[k as usize] as u8 + 3;
                    let up = ease(-0.030, 0.065, (p - a).dot((e - a).normalize()));
                    let fore = ease(-0.045, 0.045, (p - e).dot((h - a).normalize()));
                    [(PELVIS as u8, 1.0 - up), (b, up * (1.0 - fore)), (b + 1, up * fore), (0, 0.0)]
                }
                None => {
                    // The trunk bends over all of its length; what hangs below it goes with the legs.
                    let up = ease(0.02, 1.0, (p.y - low) / 0.21);
                    let leg = 0.85 * ease(0.01, 0.13, j.legs[0][0].y - p.y);
                    let right = ease(-0.075, 0.075, p.z);
                    [(CHEST as u8, up), (PELVIS as u8, (1.0 - up) * (1.0 - leg)), (SIDE[0] as u8 + 3, (1.0 - up) * leg * right), (SIDE[1] as u8 + 3, (1.0 - up) * leg * (1.0 - right))]
                }
            };
        }
        let mut hands = [Vec::new(), Vec::new()];
        let mut always = Vec::new();
        let mut at = 0;
        for (of, _, _, t) in &f.limbs {
            if let Of::Hand(k) = of {
                if t[0] > at {
                    always.push([at, t[0] - at]);
                }
                hands[*k as usize].push(*t);
                at = t[0] + t[1];
            }
        }
        if f.body[1] > at {
            always.push([at, f.body[1] - at]);
        }
        let mut runs = Vec::new();
        let mut at = 0;
        for (of, n, p, _) in &f.limbs {
            if let Of::Hand(k) = of {
                runs.push((None, [at, p[0] - at]));
                runs.push((Some((*k, *n)), *p));
                at = p[0] + p[1];
            }
        }
        runs.push((None, [at, n as u32 - at]));
        Actor { runs, points: f.clay.points, idx: f.clay.idx, on, rest, neck: f.neck, look: *look, always, hands }
    }

    pub fn len(&self) -> usize {
        self.points.len()
    }
    /// Its points as it was built, and which triangles are a hand closed like that.
    pub fn points(&self) -> &[Point] {
        &self.points
    }
    pub fn hand(&self, side: usize, grip: u8) -> [u32; 2] {
        self.hands[side].get(grip as usize).copied().unwrap_or_default()
    }
    /// How long a hand is, from the wrist to the end of its fingers.
    pub fn reach(&self) -> f32 {
        let [from, n] = self.hand(0, OPEN);
        let at = self.rest[SIDE[0] + 2].0;
        self.idx[from as usize..(from + n) as usize].iter().map(|i| Vec3::from(self.points[*i as usize].pos).distance(at)).fold(0.0, f32::max)
    }
    pub fn is_empty(&self) -> bool {
        self.points.is_empty()
    }

    /// Bends it: `out` is as long as it has points, and held it in some pose before (hands that don't show are left out).
    pub fn bend(&self, a: &Act, out: &mut [Point]) -> Posed {
        let j = crew::joints(&self.look, &a.pose());
        let now = bones(&j, a);
        // (From how it was built to how it is now.)
        let to: [(Mat3, Vec3); BONES] = std::array::from_fn(|i| {
            let m = now[i].1 * self.rest[i].1.transpose();
            (m, now[i].0 - m * self.rest[i].0)
        });
        let small = |v: Vec3| { let v = v.normalize_or_zero() * 127.0; [v.x as i8, v.y as i8, v.z as i8, 0] };
        let wide = |n: [i8; 4]| Vec3::new(n[0] as f32, n[1] as f32, n[2] as f32);
        // (Hands closed in another way stay as they are: nobody sees them.)
        let shown = self.runs.iter().filter(|(h, r)| r[1] > 0 && h.is_none_or(|(k, n)| a.grip[k as usize] == n)).flat_map(|(_, r)| r[0] as usize..(r[0] + r[1]) as usize);
        for i in shown {
            let (p, on, q) = (&self.points[i], &self.on[i], &mut out[i]);
            let at = Vec3::from(p.pos);
            let (mut m, mut t) = (Mat3::ZERO, Vec3::ZERO);
            for (b, w) in on {
                if *w > 0.0 {
                    let (r, d) = &to[*b as usize];
                    m += *r * *w;
                    t += *d * *w;
                }
            }
            *q = Point { pos: (m * at + t).to_array(), normal: small(m * wide(p.normal)), line: if p.line == [0; 4] { p.line } else { small(m * wide(p.line)) }, ..*p };
        }
        let (m, t) = to[CHEST];
        Posed { neck: m * self.neck + t, wrists: [0, 1].map(|i| j.arms[i][2]) }
    }

    /// What there is to draw of it: its triangles begin at `from` in a model that several share.
    pub fn pieces(&self, a: &Act, from: u32, base: Piece) -> impl Iterator<Item = Piece> {
        let hands = [0, 1].map(|i| self.hands[i].get(a.grip[i] as usize).copied().unwrap_or_default());
        self.always.iter().copied().chain(hands).filter(|t| t[1] > 0).map(move |t| Piece { part: [t[0] + from, t[1]], ..base }).collect::<Vec<_>>().into_iter()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Bent back into the pose it was built in, it is what it was; in any other its hands and feet are where they should
    /// be, and nothing of it is torn far from everything else.
    #[test]
    fn whoever_moves_stays_in_one_piece() {
        for cut in 0..8u8 {
            let look = Look { cut, ..Look::fresh(7 + cut as u64, cut % 2 == 0, cut % 3, 2) };
            let k = Actor::new(&look, &Suit([[200; 3]; 3]));
            let mut out = k.points.clone();
            k.bend(&apart(), &mut out);
            let off = k.points.iter().zip(&out).map(|(a, b)| Vec3::from(a.pos).distance(Vec3::from(b.pos))).fold(0.0, f32::max);
            assert!(off < 1e-3, "{cut}: {off}");
            let sits = Act { hip: v(0.0, 0.50, 0.0), feet: [(v(0.36, 0.085, 0.1), 5.0, 0.0), (v(0.36, 0.085, -0.1), 5.0, 0.0)], ..UPRIGHT };
            let up = Act { hands: UPRIGHT.hands.map(|h| [v(0.05, 1.42, h[0].z), h[1], Vec3::Y, h[3]]), ..UPRIGHT };
            for a in [UPRIGHT, sits, up, sits.mix(&up, 0.4)] {
                let p = k.bend(&a, &mut out);
                for i in 0..2 {
                    assert!(p.wrists[i].distance(a.hands[i][0]) < 0.12, "{cut} {i}: {} {}", p.wrists[i], a.hands[i][0]);
                }
                // (No edge is much longer than it was.)
                let long = k.idx.chunks(3).map(|t| {
                    let e = |q: &[Point]| Vec3::from(q[t[0] as usize].pos).distance(Vec3::from(q[t[1] as usize].pos));
                    e(&out) - 2.2 * e(&k.points)
                }).fold(0.0, f32::max);
                assert!(long < 0.05, "{cut}: {long}");
                assert!(out.iter().all(|p| p.pos.iter().all(|x| x.is_finite() && x.abs() < 2.5)));
            }
        }
    }
}
