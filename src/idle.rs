//! What somebody does while nothing is asked of them: nobody just stands there. Each has a rhythm and habits of their own
//! ([`crate::league::people::CHARACTERS`]); whoever is out of breath gets it back first; and at the line it is what goes
//! with their place there. The robot does it with its own muscles, as in [`crate::party`]: this only says where its hands
//! are to be, how low it gets and where it looks. Always the same for the same play.

use crate::fingers::Shape;
use crate::play::{LIVE, Man, OVER, Play, SET};
use crate::temper::{COOL, GRITTY, HOT, SHOWY};
use crate::traits::Job;
use crate::{UP, eleven, kicks};
use glam::Vec3;
use russet_core::muscle::level;
use std::f32::consts::TAU;

pub const HIPS: u32 = 0;
pub const ONE_HIP: u32 = 1;
pub const CROSSED: u32 = 2;
pub const ON_KNEES: u32 = 3;
pub const SHAKES: u32 = 4;
pub const REACHES: u32 = 5;
pub const ACROSS: u32 = 6;
pub const TWISTS: u32 = 7;
pub const BOUNCES: u32 = 8;
pub const LOOKS: u32 = 9;
pub const GLOVES: u32 = 10;
pub const HELMET: u32 = 11;
pub const BROW: u32 = 12;
pub const CLAPS: u32 = 13;
pub const POINTS: u32 = 14;
pub const WRIST: u32 = 15;
pub const NECK: u32 = 16;
pub const KNUCKLES: u32 = 17;
pub const CHEST: u32 = 18;
pub const SQUATS: u32 = 19;
pub const SWINGS: u32 = 20;
pub const TUGS: u32 = 21;
pub const SKY: u32 = 22;
pub const STAMPS: u32 = 23;
pub const NODS: u32 = 24;
pub const SHIFTS: u32 = 25;
pub const COUNT: u32 = 26;

/// A hand: from its shoulder ahead, up and out (in arm's lengths), and what its fingers do.
type At = (Vec3, Shape);

/// What a body is to do just now.
#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct Idle {
    pub hands: [Option<At>; 2],
    pub low: f32,
    pub dips: f32,
    pub twist: f32,
    /// How far it leans ahead and to its right.
    pub lean: [f32; 2],
    /// Where it looks: to its right and up (rad); none: as ever.
    pub look: Option<[f32; 2]>,
    /// One foot so far in front of the other (m), which one, and how far that is off the ground (m).
    pub stance: f32,
    pub front: usize,
    pub lifts: f32,
}

const fn v(x: f32, y: f32, z: f32) -> Vec3 {
    Vec3::new(x, y, z)
}
fn wave(u: f32) -> f32 {
    libm::sinf(TAU * u)
}
fn from(t: f32, a: f32, b: f32) -> f32 {
    let u = ((t - a) / (b - a)).clamp(0.0, 1.0);
    u * u * (3.0 - 2.0 * u)
}
fn both(at: Vec3, s: Shape) -> [Option<At>; 2] {
    [Some((at, s)); 2]
}
/// A number for so many things, between 0 and 1, always the same.
fn die(a: u32, b: u32) -> f32 {
    let mut x = a.wrapping_mul(0x9e37_79b9) ^ b.wrapping_mul(0x85eb_ca6b);
    x = (x ^ (x >> 15)).wrapping_mul(0x2c1b_3c6d);
    x = (x ^ (x >> 12)).wrapping_mul(0x297a_2d39);
    (x ^ (x >> 15)) as f32 / u32::MAX as f32
}

/// Hands at rest: elbows a little bent, in front of the thighs.
const HANGS: Vec3 = v(0.20, -0.86, 0.06);

/// How anybody stands who does nothing at all: they breathe, and their weight goes from one foot to the other.
fn stands(t: f32, own: f32) -> Idle {
    let breath = wave(t * 0.23 + own);
    let sway = wave(t * (0.07 + 0.04 * own) + own * 3.0);
    let hand = |s: f32| Some((HANGS + v(0.02 * breath + 0.05 * s * sway, 0.012 * breath, 0.02 * s), if own > 0.6 { Shape::Half } else { Shape::Loose }));
    Idle { hands: [hand(-1.0), hand(1.0)], low: 0.05 + 0.02 * breath, twist: 0.07 * sway, lean: [0.01, 0.035 * sway], ..Default::default() }
}

/// What `kind` looks like `t` seconds after it began, on top of how they stand; `m`: the hand it is done with.
pub fn pose(kind: u32, t: f32, own: f32, m: usize) -> Idle {
    let o = stands(t, own);
    let z = if m == 0 { -1.0 } else { 1.0 };
    let one = |at: Vec3, s: Shape, other: Option<At>| if m == 0 { [Some((at, s)), other] } else { [other, Some((at, s))] };
    let rest = o.hands[1 - m];
    let hip = (v(0.06, -0.62, 0.17), Shape::Fist);
    match kind {
        HIPS => Idle { hands: [Some(hip); 2], look: Some([0.35 * wave(t * 0.16 + own), -0.05]), ..o },
        ONE_HIP => Idle { hands: one(hip.0, hip.1, rest), lean: [0.0, 0.05 * z], twist: 0.10 * z, look: Some([0.5 * wave(t * 0.12 + own), 0.0]), ..o },
        CROSSED => Idle { hands: [Some((v(0.42, -0.34, -0.40), Shape::Half)), Some((v(0.32, -0.48, -0.36), Shape::Half))], look: Some([0.4 * wave(t * 0.13 + own), 0.02]), ..o },
        ON_KNEES => Idle { hands: both(v(0.46, -0.80, 0.03), Shape::Flat), dips: 0.42 + 0.03 * wave(t * 0.55), low: 0.30 + 0.03 * wave(t * 0.55), look: Some([0.0, if t < 2.2 { -0.45 } else { 0.10 }]), ..o },
        SHAKES => {
            // Both arms loose from the shoulder down.
            let hand = |s: f32| Some((v(0.12 + 0.05 * wave(t * 3.1 + 0.3 * s), -0.86 + 0.05 * wave(t * 4.3 + 0.2 * s), 0.17 + 0.06 * wave(t * 3.7 + 0.4 * s)), Shape::Wide));
            Idle { hands: [hand(0.0), hand(1.0)], low: 0.08 + 0.05 * wave(t * 1.9), look: Some([0.0, -0.25]), ..o }
        }
        REACHES => {
            // Up over the head, and over to one side with it, then to the other.
            let up = from(t, 0.2, 1.0);
            let side = from(t, 1.0, 1.7) - 2.0 * from(t, 2.3, 3.1);
            Idle { hands: both(HANGS.lerp(v(0.05, 0.90, -0.22), up), Shape::Loose), lean: [-0.03 * up, 0.10 * side * z], twist: 0.10 * side * z, look: Some([0.0, 0.35 * up]), low: 0.0, ..o }
        }
        ACROSS => Idle { hands: one(v(0.46, -0.06, -0.62), Shape::Loose, Some((v(0.52, -0.16, -0.06), Shape::Close))), twist: -0.22 * z * from(t, 0.3, 1.2), look: Some([0.45 * z, 0.0]), ..o },
        TWISTS => {
            let w = wave(t * 0.42);
            Idle { hands: both(v(0.36, -0.24, -0.16), Shape::Fist), twist: 0.55 * w, low: 0.12, look: Some([-0.25 * w, 0.0]), ..o }
        }
        BOUNCES => {
            let w = wave(t * 1.9);
            Idle { hands: both(v(0.42, -0.46 + 0.05 * w, 0.06), Shape::Half), low: 0.14 + 0.12 * w, look: Some([0.2 * wave(t * 0.2 + own), 0.0]), ..o }
        }
        LOOKS => {
            // At the stands, at the board, at the others.
            let k = (t / 1.5) as u32;
            let to = |k: u32| (die(k, (own * 4096.0) as u32) - 0.5) * 2.0;
            let yaw = to(k) + (to(k + 1) - to(k)) * from(t % 1.5, 1.0, 1.5);
            Idle { twist: -0.22 * yaw, look: Some([yaw, 0.12 + 0.25 * to(k + 7).max(0.0)]), ..o }
        }
        GLOVES => {
            // One hand works at the glove of the other, and then the other way round.
            let turn = t % 3.2 < 1.6;
            let (a, b) = (v(0.52, -0.40, -0.18), v(0.44, -0.33 + 0.025 * wave(t * 2.4), -0.18));
            Idle { hands: if turn { [Some((a, Shape::Wide)), Some((b, Shape::Close))] } else { [Some((b, Shape::Close)), Some((a, Shape::Wide))] }, look: Some([0.0, -0.45]), ..o }
        }
        HELMET => Idle { hands: one(v(0.10, 0.22 + 0.02 * wave(t * 1.6), 0.04), Shape::Flat, rest), look: Some([-0.15 * z, -0.12 + 0.10 * wave(t * 1.6)]), ..o },
        BROW => {
            let u = from(t % 2.8, 0.5, 1.3) * (1.0 - from(t % 2.8, 1.9, 2.7));
            Idle { hands: one(v(0.34, 0.20, -0.30).lerp(v(0.28, 0.16, 0.12), u), Shape::Flat, rest), look: Some([0.0, -0.20]), ..o }
        }
        CLAPS => {
            // Three, and hands ready again.
            let on = from(t, 0.1, 0.4) * (1.0 - from(t, 2.0, 2.5));
            let open = 0.5 + 0.5 * wave(t * 2.1 + 0.25);
            Idle { hands: both(HANGS.lerp(v(0.56, -0.30, -0.27 + 0.30 * open), on), Shape::Flat), low: 0.08, ..o }
        }
        POINTS => {
            let on = from(t, 0.1, 0.5) * (1.0 - from(t, 2.4, 2.9));
            let yaw = 0.7 * (own - 0.4) * z;
            Idle { hands: one(HANGS.lerp(v(0.84, 0.08 + 0.04 * wave(t * 1.2), 0.30), on), Shape::Point, rest), look: Some([yaw + 0.25 * z, 0.0]), ..o }
        }
        WRIST => Idle { hands: one(v(0.50, -0.26, -0.26), Shape::Fist, Some((v(0.46, -0.24 + 0.02 * wave(t * 1.9), -0.14), Shape::Point))), look: Some([0.12 * z, -0.40]), ..o },
        NECK => {
            let roll = wave(t * 0.40);
            Idle { hands: one(v(-0.06, 0.30, -0.12), Shape::Flat, rest), look: Some([0.45 * roll, -0.25 + 0.20 * wave(t * 0.40 + 0.25)]), lean: [0.02, 0.03 * roll], ..o }
        }
        KNUCKLES => {
            let push = from(t % 1.3, 0.3, 0.6) * (1.0 - from(t % 1.3, 0.9, 1.2));
            Idle { hands: one(v(0.50, -0.38, -0.25 - 0.05 * push), Shape::Fist, Some((v(0.52, -0.38, -0.22), Shape::Close))), low: 0.06, look: Some([0.0, -0.10]), ..o }
        }
        CHEST => {
            // A fist against it, twice.
            let hit = from(t % 1.1, 0.25, 0.45) * (1.0 - from(t % 1.1, 0.5, 0.9));
            Idle { hands: one(v(0.46 - 0.18 * hit, -0.16, -0.22), Shape::Fist, rest), lean: [0.02 * hit, 0.0], ..o }
        }
        SQUATS => {
            let down = from(t, 0.1, 0.9) * (1.0 - from(t, 3.0, 3.8));
            Idle { hands: both(HANGS.lerp(v(0.72, -0.42, -0.08), down), Shape::Half), low: 0.05 + 0.90 * down, dips: 0.18 * down, look: Some([0.2 * wave(t * 0.2), 0.05]), ..o }
        }
        SWINGS => {
            // Arms wide, and round itself.
            let u = 0.5 + 0.5 * wave(t * 0.62);
            Idle { hands: [Some((v(0.10, -0.14, 0.80).lerp(v(0.60, -0.12, -0.42), u), Shape::Loose)), Some((v(0.10, -0.14, 0.80).lerp(v(0.52, -0.24, -0.40), u), Shape::Loose))], lean: [0.05 * u - 0.03, 0.0], ..o }
        }
        TUGS => {
            // At what it wears on its shoulder.
            let pull = 0.5 + 0.5 * wave(t * 1.1);
            Idle { hands: one(v(0.34 + 0.05 * pull, -0.10 - 0.05 * pull, -0.16), Shape::Close, rest), look: Some([-0.35 * z, -0.30]), twist: 0.08 * z, ..o }
        }
        SKY => {
            let up = from(t, 0.3, 1.1) * (1.0 - from(t, 2.8, 3.5));
            Idle { hands: [Some(hip); 2], lean: [-0.05 * up, 0.0], look: Some([0.1, 0.55 * up - 0.3 * (1.0 - up)]), ..o }
        }
        STAMPS => {
            // One foot, a few times: is the turf any good?
            let u = (t * 1.1).fract();
            Idle { stance: 0.14, front: m, lifts: 0.12 * (4.0 * u * (1.0 - u) - 0.4).max(0.0), look: Some([0.0, -0.50]), lean: [0.0, -0.05 * z], ..o }
        }
        NODS => Idle { hands: [Some(hip); 2], look: Some([0.0, -0.08 + 0.16 * wave(t * 0.9)]), low: 0.06, ..o },
        // A long look at nothing, weight on one leg.
        _ => Idle { lean: [0.0, 0.06 * z * wave(t * 0.12)], twist: 0.12 * z, look: Some([0.3 * z, -0.10]), ..o },
    }
}

/// A hand of somebody who is pleased with themselves after a play: each has a way of their own to show it.
pub fn proud(slot: u32, count: u32, t: f32, k: usize) -> At {
    let what = (die(slot, count) * 6.0) as u32;
    let first = (k == 0) == (die(slot, count + 9) > 0.5);
    let w = wave(t * 1.3 + 0.2 * k as f32);
    match what {
        // Both fists pumped; one up and the other on the hip; flexed; a finger to the sky; come on, louder; a nod to the chest.
        0 => (v(0.16, 0.42 + 0.26 * w, 0.30), Shape::Fist),
        1 if first => (v(0.12, 0.66 + 0.16 * w, 0.18), Shape::Fist),
        1 | 3 if !first => (v(0.06, -0.62, 0.17), Shape::Fist),
        2 => (v(0.14, 0.28 + 0.10 * w, 0.52), Shape::Fist),
        3 => (v(0.12, 0.84, 0.10), Shape::Point),
        4 => (v(0.40, 0.02 + 0.24 * w, 0.40), Shape::Flat),
        _ => (v(0.38 - 0.10 * w.max(0.0), -0.18, if first { -0.20 } else { 0.18 }), Shape::Fist),
    }
}

/// How often who does what (how much more than nothing; the same for everybody else).
fn likes(kind: u32, temper: u32, puffs: f32, talks: bool, passes: bool) -> f32 {
    let of = |k: &[u32], much: f32| if k.contains(&kind) { much } else { 0.0 };
    let base = match kind {
        SHIFTS | LOOKS | HIPS | ONE_HIP => 1.3,
        SQUATS | REACHES | STAMPS => 0.5,
        POINTS => 0.35,
        ON_KNEES => 0.35,
        _ => 0.8,
    };
    let own = match temper {
        COOL => of(&[SHIFTS, LOOKS, CROSSED, GLOVES, HIPS], 1.2) - of(&[BOUNCES, CHEST, STAMPS], 0.5),
        GRITTY => of(&[SHAKES, TWISTS, REACHES, NODS, WRIST], 1.0),
        SHOWY => of(&[TUGS, POINTS, CROSSED, BROW, SWINGS], 1.1),
        HOT => of(&[BOUNCES, CHEST, STAMPS, KNUCKLES, CLAPS], 1.3) - of(&[CROSSED, SHIFTS], 0.6),
        _ => 0.0,
    };
    let tired = puffs * (of(&[ON_KNEES], 9.0) + of(&[HIPS, SKY], 4.0) - of(&[BOUNCES, SWINGS, STAMPS, SQUATS], 0.8));
    let round = if talks { of(&[ON_KNEES, NODS, HIPS], 2.2) - of(&[SWINGS, REACHES, POINTS, SQUATS], 0.8) } else { 0.0 };
    let calls = if passes { of(&[WRIST, CLAPS, POINTS], 1.8) } else { 0.0 };
    (base + own + tired + round + calls).max(0.0)
}

/// What somebody does now, `t` seconds into the evening, and since when. `who`: a number of their own.
fn does(who: u32, t: f32, like: impl Fn(u32) -> f32) -> (u32, f32, usize) {
    // (Everybody has their own pace, and nobody begins at the same time as another.)
    let long = 3.4 + 2.6 * die(who, 1);
    let u = t / long + die(who, 2) * 7.0;
    let n = u as u32;
    let picks = |n: u32| {
        let odds = |k: u32| like(k);
        let mut x = die(who ^ 0x5bd1, n) * (0..COUNT).map(odds).sum::<f32>();
        (0..COUNT).find(|k| { x -= odds(*k); x < 0.0 }).unwrap_or(SHIFTS)
    };
    let (mut kind, was) = (picks(n), picks(n.wrapping_sub(1)));
    if kind == was {
        // (Not the same thing twice.)
        kind = (kind + 1 + (die(who, n) * 5.0) as u32) % COUNT;
    }
    (kind, (u - n as f32) * long, (die(who ^ 0x77, n) > 0.5) as usize)
}

/// The two of them, `u` of the second.
fn mixed(a: Idle, b: Idle, u: f32) -> Idle {
    let f = |a: f32, b: f32| a + (b - a) * u;
    let hand = |k: usize| match (a.hands[k], b.hands[k]) {
        (Some(x), Some(y)) => Some((x.0.lerp(y.0, u), if u > 0.5 { y.1 } else { x.1 })),
        (x, y) => if u > 0.5 { y } else { x },
    };
    let look = match (a.look, b.look) {
        (None, None) => None,
        (x, y) => { let (x, y) = (x.unwrap_or_default(), y.unwrap_or_default()); Some([f(x[0], y[0]), f(x[1], y[1])]) }
    };
    Idle { hands: [hand(0), hand(1)], low: f(a.low, b.low), dips: f(a.dips, b.dips), twist: f(a.twist, b.twist), lean: [f(a.lean[0], b.lean[0]), f(a.lean[1], b.lean[1])], look, stance: b.stance, front: b.front, lifts: b.lifts }
}

/// At the line, before the ball goes: how each of them waits for it. `fidgets`: nobody who blocks does.
fn at_line(job: Job, inside: bool, own: f32, who: u32, t: f32) -> Idle {
    let ready = |hands: Vec3, low: f32, dips: f32, stance: f32| Idle { hands: both(hands, Shape::Loose), low, dips, stance, front: (own > 0.5) as usize, look: Some([0.0, 0.05]), ..Default::default() };
    // What they do every now and then, for a second or so.
    let long = 2.3 + 1.7 * die(who, 11);
    let u = t / long + 5.0 * own;
    let (n, s) = (u as u32, (u - u.floor()) * long);
    let on = from(s, 0.0, 0.30) * (1.0 - from(s, 1.0, 1.4));
    let what = (die(who ^ 0x91, n) * 6.0) as u32;
    let z = if die(who, n + 40) > 0.5 { 1usize } else { 0 };
    let side = if z == 0 { -1.0 } else { 1.0 };
    let rocks = wave(t * (0.55 + 0.3 * own) + own);
    match job {
        // (Set is set: not a finger moves until the ball does.)
        Job::Blocker => ready(v(0.62, -0.66, 0.02), 0.50, 0.30, 0.22),
        Job::Rusher => {
            // A hand nearly on the grass, and the weight on it: more, and less.
            let mut o = ready(v(0.62, -0.60, 0.04), 0.66 + 0.03 * rocks, 0.58, 0.30);
            let down = (own > 0.5) as usize;
            o.hands[down] = Some((v(0.46, -0.88, -0.10), Shape::Half));
            o.lean = [0.03 + 0.03 * rocks, 0.0];
            match what {
                0 => o.hands[1 - down] = Some((v(0.62, -0.60, 0.04 + 0.06 * on), Shape::Wide)),
                1 => o.hands[down] = Some((v(0.46, -0.88 + 0.10 * on, -0.10), Shape::Wide)),
                2 => o.look = Some([0.5 * side * on, 0.05]),
                3 => (o.low, o.dips) = (o.low - 0.12 * on, o.dips - 0.08 * on),
                _ => {}
            }
            o
        }
        Job::Backer | Job::Tackler => {
            let w = wave(t * 1.4 + own);
            let mut o = ready(v(0.56, -0.56 + 0.03 * w, 0.10), 0.34 + 0.05 * w, 0.16, 0.0);
            match what {
                0 | 1 => { o.hands[z] = Some((v(0.56, -0.56, 0.10).lerp(v(0.86, 0.02, 0.16), on), Shape::Point)); o.look = Some([0.4 * side * on, 0.0]) }
                2 => o.hands = both(v(0.56, -0.40, 0.10 - 0.32 * (0.5 + 0.5 * wave(s * 2.2)) * on), Shape::Flat),
                3 => o.look = Some([0.7 * side * on, 0.0]),
                _ => o.twist = 0.10 * w,
            }
            o
        }
        Job::Cover | Job::Deep => {
            let w = wave(t * 1.1 + own);
            let deep = job == Job::Deep;
            let mut o = ready(v(0.34, -0.66 + 0.02 * w, 0.10), if deep { 0.16 } else { 0.30 } + 0.05 * w, 0.10, 0.12);
            o.lean = [0.0, 0.04 * wave(t * 0.5 + own)];
            match what {
                0 => { o.hands = both(v(0.34, -0.66, 0.10).lerp(v(0.46, -0.42, -0.12), on), Shape::Wide); o.look = Some([0.0, -0.35 * on]) }
                1 => o.hands = [Some((v(0.24, -0.78 + 0.05 * wave(s * 4.0) * on, 0.16), Shape::Wide)); 2],
                2 => o.look = Some([0.7 * side * on, 0.0]),
                3 => o.hands[z] = Some((v(0.34, -0.66, 0.10).lerp(v(0.62, 0.30, 0.14), on), Shape::Point)),
                _ => {}
            }
            o
        }
        Job::Receiver if inside => ready(v(0.56, -0.68, 0.03), 0.44, 0.26, 0.20),
        Job::Receiver => {
            // One foot back, hands loose, and an eye on the ball.
            let mut o = ready(v(0.30, -0.70, 0.04), 0.20 + 0.02 * rocks, 0.14, 0.42);
            match what {
                0 => o.hands = both(v(0.30, -0.70 + 0.05 * wave(s * 4.0) * on, 0.10), Shape::Wide),
                1 => { o.hands = both(v(0.30, -0.70, 0.04).lerp(v(0.50, -0.38, -0.16), on), Shape::Close); o.look = Some([0.0, -0.40 * on]) }
                2 => o.hands[z] = Some((v(0.30, -0.70, 0.04).lerp(v(0.14, 0.20, 0.04), on), Shape::Flat)),
                3 => (o.low, o.lean) = (o.low + 0.10 * on, [0.03 * on, 0.0]),
                _ => o.twist = 0.10 * rocks,
            }
            o
        }
        Job::Runner => {
            let mut o = ready(v(0.52, -0.72, 0.03), 0.30 + 0.02 * rocks, 0.24, 0.0);
            match what {
                0 => o.look = Some([0.6 * side * on, 0.0]),
                1 => o.hands = both(v(0.52, -0.72, 0.03).lerp(v(0.50, -0.50, -0.14), on), Shape::Flat),
                2 => o.lean = [0.0, 0.06 * side * on],
                _ => {}
            }
            o
        }
        Job::Passer => {
            // Hands out for it; a look to each side, a finger at somebody, or the hands wiped.
            let mut o = ready(v(0.56, -0.46, -0.10), 0.20 + 0.02 * rocks, 0.06, 0.0);
            o.look = Some([0.0, 0.0]);
            match what {
                0 => o.look = Some([0.9 * side * on, 0.0]),
                1 => { o.hands[z] = Some((v(0.56, -0.46, -0.10).lerp(v(0.86, 0.04, 0.10), on), Shape::Point)); o.look = Some([0.35 * side * on, 0.0]) }
                2 => o.hands = both(v(0.56, -0.38, -0.10 - 0.16 * (0.5 + 0.5 * wave(s * 2.4)) * on), Shape::Flat),
                3 => { o.hands[z] = Some((v(0.56, -0.46, -0.10).lerp(v(0.36, 0.20, -0.30), on), Shape::Half)); o.look = Some([0.0, -0.15 * on]) }
                4 => o.hands[z] = Some((v(0.56, -0.46, -0.10).lerp(v(0.16, -0.30, 0.66), on), Shape::Wide)),
                _ => {}
            }
            o
        }
        Job::Kicker => { let mut o = stands(t, own); o.lean[0] = 0.04 * rocks; o }
    }
}

/// Whether somebody is where they belong for the next play, and it is about to begin.
fn is_set(m: &Man, p: &Play) -> bool {
    p.phase == SET && (p.eleven == 0 || eleven::off(m) < 0.55) && !crate::pace::huddles(p)
}

/// What somebody does of their own while nothing else is asked of them; `None`: something is.
pub fn at_ease(men: &[Man], i: usize, p: &Play, now: f32) -> Option<Idle> {
    let m = &men[i];
    let (a, o) = (&m.a, &m.o);
    if p.phase == LIVE || a.mode != UP || a.throws >= 0.0 || a.shook > 0.0 || a.fits >= 0.0 || a.juke >= 0.0 || a.swaps >= 0.0 {
        return None;
    }
    let asked = o.party.is_some() || o.reach.is_some() || o.tees.is_some() || o.wrap.is_some() || o.shove.is_some() || o.block.is_some() || o.gives.is_some() || o.takes.is_some() || o.throw.is_some() || o.shows_off || o.pinned;
    if asked || a.carries != 0 && (p.phase == OVER || !crate::snap::pending(p)) || a.met < 0.4 || crate::party::goes_on(a) && a.partied > 0.0 {
        return None;
    }
    let who = p.seed.wrapping_mul(31) ^ (a.team * 97 + a.slot * 13 + 5);
    let own = die(who, 3);
    let speed = level(m.vel).length();
    let job = Job::of(a.job);
    if is_set(m, p) && p.kick == 0 {
        let inside = a.slot == eleven::TIGHT && p.eleven != 0;
        let mut q = at_line(job, inside, own, who, now);
        if p.snaps < 0.0 && a.team == 0 && a.slot == p.snapper {
            // (Down to where a hand gets to the ball.)
            (q.low, q.dips) = (0.62, 0.95);
        }
        return Some(q);
    }
    // (On their way their arms go along with them.)
    if speed > 0.9 || level(o.go).length() > 0.9 {
        return None;
    }
    // (Next to somebody who gets up they keep their arms to themselves.)
    if men.iter().any(|x| x.a.mode != UP && level(x.com - m.com).length_squared() < 1.7) {
        return None;
    }
    let near = (a.post[0] - p.line).abs() < 1.5 && a.post[1].abs() < 5.5;
    if matches!(p.kick, kicks::GOAL | kicks::PUNT) && is_set(m, p) && near {
        let mut q = at_line(if a.team == 0 { Job::Blocker } else { Job::Rusher }, false, own, who, now);
        if p.snaps < 0.0 && a.team == 0 && a.slot == p.snapper {
            (q.low, q.dips) = (0.62, 0.95);
        }
        return Some(q);
    }
    let puffs = ((0.86 - a.wind) / 0.35).clamp(0.0, 1.0);
    let talks = crate::pace::huddles(p) && a.team == 0;
    let passes = job == Job::Passer;
    let (kind, t, hand) = does(who, now, |k| likes(k, a.temper, puffs, talks, passes));
    // In and out of it.
    let mut u = from(t, 0.0, 0.55);
    if p.phase == SET {
        // (They have only just come: nobody drops into the middle of a squat.)
        u *= from(p.clock, 0.1, 1.1);
    }
    Some(mixed(stands(now, own), pose(kind, t, own, hand), u))
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Everything there is comes up, nobody does one thing twice in a row, and two of them seldom do the same.
    #[test]
    fn no_two_stand_alike() {
        let mut seen = [0; COUNT as usize];
        let mut same = 0;
        for s in 0..400 {
            let t = s as f32 * 0.5;
            let all: Vec<_> = (0..22).map(|who| does(who * 13 + 5, t, |k| likes(k, who % 4, 0.0, false, who == 0)).0).collect();
            all.iter().for_each(|k| seen[*k as usize] += 1);
            same += (0..22).filter(|k| all.iter().filter(|x| **x == all[*k]).count() > 5).count();
        }
        assert!(seen.iter().all(|n| *n > 20), "{seen:?}");
        assert!(same < 400, "{same}");
    }

    /// Nobody holds their arms straight out or straight down, a hand never goes further than an arm, and nothing jumps.
    #[test]
    fn hands_go_where_arms_get_to() {
        for kind in 0..COUNT {
            for hand in 0..2 {
                let mut was: Option<Idle> = None;
                for s in 0..720 {
                    let q = pose(kind, s as f32 / 120.0, 0.37, hand);
                    for (k, h) in q.hands.iter().enumerate() {
                        let h = h.unwrap_or_else(|| panic!("{kind}: a hand of nobody's")).0;
                        assert!(h.length() < 1.02, "{kind}: {h}");
                        assert!(h.length() < 0.95 || h.x > 0.05, "{kind}: straight {h}");
                        if let Some(w) = was {
                            let step = (h - w.hands[k].unwrap().0).length();
                            assert!(step < 0.05 || kind == GLOVES, "{kind}: {step}");
                        }
                    }
                    was = Some(q);
                }
            }
        }
    }

    /// Whoever blocks is still once they are set, and everybody else isn't.
    #[test]
    fn the_line_keeps_still() {
        let moves = |job: Job| (0..600).any(|s| at_line(job, false, 0.4, 77, s as f32 / 60.0) != at_line(job, false, 0.4, 77, 0.0));
        assert!(!moves(Job::Blocker));
        for job in [Job::Rusher, Job::Backer, Job::Cover, Job::Deep, Job::Receiver, Job::Runner, Job::Passer] {
            assert!(moves(job), "{job:?}");
        }
    }
}
