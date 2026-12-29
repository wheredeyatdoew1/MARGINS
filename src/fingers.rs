//! Fingers. Each has bones of its own and closes by itself until it lies against whatever the hand has: round a ball,
//! an arm, a chest. Nothing is ever posed for a thing: a finger that has met it stops there, the others go on. How many
//! of them have found something is how well the hand holds ([`crate::Athlete::grasp`]).
//!
//! They weigh nothing and push nothing (the hand is what touches); where they are is worked out from the bones that
//! tools/gen_robots.py gives a hand.

use crate::Athlete;
use bytemuck::{Pod, Zeroable};
use glam::{Mat3, Quat, Vec3};
use russet_core::anim::Turns;
use russet_core::doll::LimbShape;
use russet_core::grunge::Part;
use russet_core::muscle::Body;
use serde::{Deserialize, Serialize};

/// Four fingers from the thumb's side on, and the thumb.
pub const DIGITS: usize = 5;
pub const THUMB: usize = 4;
/// Bones of one hand's.
const BONES: usize = 14;

/// How the fingers of somebody's two hands are bent: at each of three joints (rad, from how they hang by themselves; a
/// thumb has two), and how far to the side.
#[derive(Debug, Clone, Copy, PartialEq, Default, Pod, Zeroable, Serialize, Deserialize)]
#[repr(C)]
#[serde(default)]
pub struct Fingers {
    pub bend: [[[f32; 4]; DIGITS]; 2],
    /// Which of them lie against something, as bits.
    pub on: [u32; 2],
}

/// One finger at rest, in its part's frame from the middle of the hand.
#[derive(Clone, Copy, Default)]
struct Digit {
    at: Vec3,
    /// The way it goes when straight, how long its bones are and how far each is bent at rest.
    way: Vec3,
    long: [f32; 3],
    rest: [f32; 3],
    n: usize,
    round: f32,
}

/// A hand at rest, in its part's frame.
#[derive(Clone, Copy)]
pub struct Hand {
    digits: [Digit; DIGITS],
    /// The way its fingers go and the way its palm faces.
    pub along: Vec3,
    pub palm: Vec3,
    /// The middle of the palm's skin, from the middle of the hand; and how large it is (1: a middling one).
    pub skin: Vec3,
    pub size: f32,
}

/// How long the last bone is, as a share of the first.
const TIP: f32 = 0.028 / 0.044;
const THUMB_TIP: f32 = 0.036 / 0.046;

impl Hand {
    /// Read off the bones of `part`: those of the right hand's fingers are the first of its last ones.
    pub fn of(part: &Part, l: &LimbShape, side: usize) -> Option<Hand> {
        let first = part.bones.len().checked_sub(2 * BONES)? + side * BONES;
        let at = |k: usize| part.bones[first + k].pivot - l.mid;
        let palm = (l.axis_of_palm(side)).normalize();
        let mut digits = [Digit::default(); DIGITS];
        for (i, d) in digits.iter_mut().enumerate() {
            let (n, tip) = if i == THUMB { (2, THUMB_TIP) } else { (3, TIP) };
            let j: [Vec3; 3] = core::array::from_fn(|k| if k < n { at(3 * i + k) } else { Vec3::ZERO });
            let one = j[1] - j[0];
            let way = (one - palm * one.dot(palm)).normalize_or(l.way);
            let bend = |v: Vec3| libm::atan2f(v.dot(palm), v.dot(way));
            let long = one.length();
            *d = Digit { at: j[0], way, long: [long, if n > 2 { j[2].distance(j[1]) } else { long * tip }, long * tip], rest: [bend(one), 0.0, 0.0], n, round: 0.0 };
            d.rest = if n > 2 { [d.rest[0], bend(j[2] - j[1]), 50.0 * DEG] } else { [d.rest[0], 44.0 * DEG, 0.0] };
        }
        let size = digits[1].long[0] / 0.044;
        digits.iter_mut().for_each(|d| d.round = 0.0085 * size);
        let knuckles = 0.5 * (digits[1].at + digits[2].at);
        let wrist = l.at - l.mid;
        let mid = wrist.lerp(knuckles, 0.62);
        Some(Hand { digits, along: l.way, palm, skin: mid - palm * (mid - wrist).dot(palm) + palm * 0.018 * size, size })
    }

    /// Where the middle of a ball lies that this hand has against its palm, from the middle of the hand at rest.
    pub fn seat(&self) -> Vec3 {
        self.skin + self.along * 0.022 * self.size + self.palm * (crate::grip::BALL_WIDE + 0.002)
    }

    /// How a hand is turned whose palm faces `palm` and whose fingers go about `along`.
    pub fn turned(&self, palm: Vec3, along: Vec3) -> Quat {
        let f = (along - palm * along.dot(palm)).normalize_or(palm.any_orthonormal_vector());
        let (a, b) = (Mat3::from_cols(f, palm, f.cross(palm)), Mat3::from_cols(self.along, self.palm, self.along.cross(self.palm)));
        Quat::from_mat3(&(a * b.transpose())).normalize()
    }
}

/// Which way a hand's palm faces at rest: across the arm, in towards the body.
trait Palm {
    fn axis_of_palm(&self, side: usize) -> Vec3;
}

impl Palm for LimbShape {
    fn axis_of_palm(&self, side: usize) -> Vec3 {
        // (Across both the way the hand goes and the way the thumb is on.)
        self.way.cross(Vec3::X) * -crate::body::sign(side)
    }
}

const DEG: f32 = core::f32::consts::PI / 180.0;

/// Something to close on, as the hand sees it (in its part's frame at rest, from its own middle).
#[derive(Clone, Copy)]
pub enum Thing {
    /// From here to there, so round.
    Round(Vec3, Vec3, f32),
    /// Its middle, its turn undone, and half of each side.
    Box(Vec3, Quat, Vec3),
}

impl Thing {
    /// A limb, as hand `h` sees it.
    pub fn limb(h: &Body, l: &LimbShape, b: &Body) -> Thing {
        let into = h.r.inverse();
        match l.block {
            Some(q) => Thing::Box(into * (b.x.pos - h.x.pos), (into * b.x.rot).inverse(), Vec3::new(q.x, l.long + l.wide, q.y)),
            None => {
                let (a, c, r) = crate::grip::line(l, b);
                Thing::Round(into * (a - h.x.pos), into * (c - h.x.pos), r)
            }
        }
    }

    pub fn ball(h: &Body, t: &russet_core::components::Transform) -> Thing {
        let into = h.r.inverse();
        let (a, c, r) = crate::grip::ball_line(t);
        Thing::Round(into * (a - h.x.pos), into * (c - h.x.pos), r)
    }

    /// How far `p` is from its skin (below 0: inside).
    fn away(&self, p: Vec3) -> f32 {
        match *self {
            Thing::Round(a, b, r) => {
                let d = b - a;
                let t = ((p - a).dot(d) / d.length_squared().max(1e-9)).clamp(0.0, 1.0);
                p.distance(a + d * t) - r
            }
            Thing::Box(m, into, h) => {
                let d = (into * (p - m)).abs() - h;
                d.max(Vec3::ZERO).length() + d.max_element().min(0.0)
            }
        }
    }
}

/// What the fingers are to do by themselves.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub enum Shape {
    /// They hang, a little bent.
    #[default]
    Loose,
    /// Half shut, as anybody runs, or shut.
    Half,
    Fist,
    /// Wide, for something that comes; flat, against somebody; closing on what is there.
    Wide,
    Flat,
    Close,
    /// One finger at something, the others shut.
    Point,
}

/// How far each joint goes (degrees, from rest), and how far apart they are spread.
fn goal(s: Shape, i: usize) -> [f32; 4] {
    // (Those towards the little one curl a bit more by themselves.)
    let k = i as f32;
    let out = [1.0, 0.3, -0.35, -1.0][i % 4];
    let d = match (s, i == THUMB) {
        (Shape::Loose, false) => [1.0 + 3.0 * k, 2.0 + 4.0 * k, 2.0 + 2.0 * k, 0.0],
        (Shape::Half, false) => [30.0 + 5.0 * k, 38.0 + 4.0 * k, 24.0, 0.0],
        (Shape::Fist, false) => [58.0 + 3.0 * k, 72.0, 48.0, 0.0],
        (Shape::Wide, false) => [-12.0, -10.0, -10.0, 11.0 * out],
        (Shape::Flat, false) => [-24.0, -18.0, -14.0, 5.0 * out],
        (Shape::Close, false) => [78.0, 88.0, 64.0, 5.0 * out],
        (Shape::Point, false) => if i == 0 { [-20.0, -16.0, -12.0, 0.0] } else { [58.0 + 3.0 * k, 72.0, 48.0, 0.0] },
        (Shape::Point, true) => [44.0, 40.0, 0.0, -30.0],
        (Shape::Loose, true) => [0.0, 0.0, 0.0, 0.0],
        (Shape::Half, true) => [18.0, 22.0, 0.0, -18.0],
        (Shape::Fist, true) => [44.0, 40.0, 0.0, -30.0],
        (Shape::Wide, true) => [-16.0, -22.0, 0.0, 12.0],
        (Shape::Flat, true) => [-20.0, -20.0, 0.0, 0.0],
        (Shape::Close, true) => [84.0, 70.0, 0.0, 0.0],
    };
    d.map(|x| x * DEG)
}

/// How far each joint opens (rad, from rest).
const OPEN: [f32; 3] = [-46.0 * DEG, -46.0 * DEG, -40.0 * DEG];
/// How fast they are (rad/s): by themselves, and shutting on something.
const QUICK: f32 = 11.0;
const SHUTS: f32 = 19.0;

impl Digit {
    /// Its way when it is spread, and the points along it: the middle and the end of each bone.
    fn points(&self, palm: Vec3, bend: &[f32; 4], out: &mut [Vec3; 6]) {
        let way = Quat::from_axis_angle(palm, bend[3]) * self.way;
        let (mut at, mut sum) = (self.at, 0.0);
        for j in 0..self.n {
            sum += bend[j];
            let (sn, cs) = libm::sincosf(self.rest[j] + sum);
            let to = at + (way * cs + palm * sn) * self.long[j];
            (out[2 * j], out[2 * j + 1]) = (0.5 * (at + to), to);
            at = to;
        }
    }
}

/// One step of one hand's fingers: towards what they are to do, each joint only as far as it can without going into
/// `thing`. Gives how much of the hand lies against it (0 to 1; the thumb counts for two).
pub fn step(f: &mut Fingers, h: &Hand, side: usize, shape: Shape, thing: Option<Thing>, dt: f32) -> f32 {
    // (Nothing that far off is in any finger's way.)
    let thing = thing.filter(|t| t.away(h.skin) < 0.16 * h.size);
    let mut share = 0.0;
    f.on[side] = 0;
    for (i, d) in h.digits.iter().enumerate() {
        let to = goal(shape, i);
        let b = &mut f.bend[side][i];
        let rate = (if shape == Shape::Close { SHUTS } else { QUICK }) * [1.0, 1.12, 0.94, 0.86, 1.05][i] * dt;
        // (Round the way the palm faces, which is the other way round on the other side.)
        let spread = to[3] * -crate::body::sign(side);
        b[3] += (spread - b[3]).clamp(-0.5 * rate, 0.5 * rate);
        let mut p = [Vec3::ZERO; 6];
        let n = 2 * d.n;
        for j in 0..d.n {
            // As far as it is to go, or as this bone can before it is up against the thing: from all open on, in steps,
            // and then nearer.
            let mut goes = to[j];
            if let Some(t) = &thing {
                let mut free = |x: f32| {
                    let mut c = *b;
                    c[j] = x;
                    d.points(h.palm, &c, &mut p);
                    t.away(p[2 * j]).min(t.away(p[2 * j + 1])) > d.round
                };
                let (open, step) = (OPEN[j], 14.0 * DEG);
                let mut x = open;
                while x + step < goes && free(x + step) {
                    x += step;
                }
                let (mut lo, mut hi) = (x, (x + step).min(goes));
                if !free(hi) {
                    for _ in 0..4 {
                        let mid = 0.5 * (lo + hi);
                        if free(mid) { lo = mid } else { hi = mid }
                    }
                    goes = lo;
                }
            }
            b[j] += (goes - b[j]).clamp(-rate, rate);
        }
        if let Some(t) = &thing {
            d.points(h.palm, b, &mut p);
            if p[..n].iter().any(|q| t.away(*q) < d.round + 0.006) {
                f.on[side] |= 1 << i;
                share += if i == THUMB { 2.0 / 6.0 } else { 1.0 / 6.0 };
            }
        }
    }
    share
}

/// The same for the picture: every finger's bones, turned.
pub fn shown(f: &Fingers, hands: &[Option<Hand>; 2], bones: usize) -> Turns {
    let mut t = Turns { first: bones.saturating_sub(2 * BONES) as u32, n: 2 * BONES as u32, ..Default::default() };
    for (side, h) in hands.iter().enumerate() {
        let Some(h) = h else { continue };
        for (i, d) in h.digits.iter().enumerate() {
            let b = &f.bend[side][i];
            let axis = d.way.cross(h.palm);
            let first = Quat::from_axis_angle(h.palm, b[3]) * Quat::from_axis_angle(axis, b[0]);
            for j in 0..d.n {
                let q = if j == 0 { first } else { Quat::from_axis_angle(axis, b[j]) };
                t.turn[side * BONES + 3 * i + j] = q.to_array();
            }
        }
    }
    t
}

/// How firmly a hand holds that has so much of its fingers round something: hardly at first, all of it with most of them.
pub fn firm(a: &Athlete, side: usize) -> f32 {
    0.55 + 0.45 * (a.grasp[side] * 1.35).min(1.0)
}

#[cfg(test)]
mod tests {
    use super::*;
    use russet_core::grunge::Parts;

    #[test]
    fn fingers_close_round_what_is_there_and_not_through_it() {
        let app = crate::field_built_in().unwrap();
        let parts = app.world.resource::<Parts>();
        for part in parts.0.iter().filter(|p| p.doll.is_some()) {
            for side in 0..2 {
                let l = &part.doll.as_ref().unwrap().limbs[crate::body::hand(side)];
                let h = Hand::of(part, l, side).unwrap();
                // (Palms face each other, fingers go on from the arm.)
                assert!(h.palm.z * crate::body::sign(side) < 0.0 && h.along.dot(l.way) > 0.99);
                let at = h.seat();
                for (thing, least) in [(Thing::Round(at - Vec3::X * crate::grip::BALL_LONG, at + Vec3::X * crate::grip::BALL_LONG, crate::grip::BALL_WIDE), 0.6), (Thing::Round(h.skin + h.palm * 0.045 - Vec3::X * 0.2, h.skin + h.palm * 0.045 + Vec3::X * 0.2, 0.040), 0.6)] {
                    let mut f = Fingers::default();
                    let mut share = 0.0;
                    for _ in 0..60 {
                        share = step(&mut f, &h, side, Shape::Close, Some(thing), 1.0 / 120.0);
                    }
                    assert!(share > least, "{} {side}: only {share:.2} of the hand has it", part.name);
                    let mut p = [Vec3::ZERO; 6];
                    for (i, d) in h.digits.iter().enumerate() {
                        d.points(h.palm, &f.bend[side][i], &mut p);
                        for q in &p[..2 * d.n] {
                            assert!(thing.away(*q) > 0.0, "{} {side}: finger {i} is {:.3} in it", part.name, thing.away(*q));
                        }
                    }
                }
                // With nothing there it is a fist: every tip nearer to the palm than when it hangs.
                let mut f = Fingers::default();
                (0..90).for_each(|_| {
                    step(&mut f, &h, side, Shape::Fist, None, 1.0 / 120.0);
                });
                assert!(f.bend[side][..4].iter().all(|b| b[0] > 0.9 && b[1] > 1.0));
            }
        }
    }
}
