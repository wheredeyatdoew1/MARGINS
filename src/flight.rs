//! The ball in the air: how it is thrown so that it comes down where it should, and how it flies.

use crate::traits::{ACCURACY, POWER, TUP};
use crate::{Athlete, Id, NOBODY};
use bytemuck::{Pod, Zeroable};
use glam::{Quat, Vec3};
use russet_core::components::{Rng, Transform};
use russet_core::muscle::{capped, turned, vector};
use russet_core::turn::Turn;
use serde::{Deserialize, Serialize};

pub const HELD: u32 = 0;
pub const THROWN: u32 = 1;
/// Dropped, tipped or knocked out.
pub const LOOSE: u32 = 2;
/// On its end on the ground for a foot, or on its way down from the hands to one ([`crate::kicks`]).
pub const PLACED: u32 = 3;
pub const DROPPED: u32 = 4;

#[derive(Debug, Clone, Copy, PartialEq, Pod, Zeroable, Serialize, Deserialize)]
#[repr(C)]
#[serde(default)]
pub struct Ball {
    pub state: u32,
    /// Seconds in it.
    pub clock: f32,
    /// Who threw it, and to whom.
    pub from: Id,
    pub to: Id,
    /// Where it was meant to come down, and how long after the throw.
    pub aim: [f32; 3],
    pub after: f32,
    /// How many hands touched it since.
    pub touched: u32,
    /// It has been on the ground, and that was that.
    pub dead: u32,
    /// Thrown backwards, or lost by whoever ran with it: the ground ends nothing.
    pub live: u32,
    /// How clean it left the hand (1: it doesn't wobble at all).
    pub tight: f32,
}

impl Default for Ball {
    fn default() -> Self {
        Ball { from: NOBODY, to: NOBODY, tight: 1.0, ..Zeroable::zeroed() }
    }
}

/// Where it is after `t` seconds of nothing but its weight (in steps of `dt`, as the engine does it).
pub fn at(p: Vec3, v: Vec3, t: f32, dt: f32) -> Vec3 {
    p + v * t - Vec3::Y * (0.5 * crate::body::G * t * (t + dt))
}

/// The height somebody would rather have it at who waits for it.
pub const CHEST_HIGH: f32 = 1.35;

/// Where it comes down through the height `high`, and in how long: from there on `p` with `v`, whoever it was meant for.
pub fn down(p: Vec3, v: Vec3, high: f32) -> (Vec3, f32) {
    let rise = v.y / crate::body::G;
    let t = rise + (rise * rise + 2.0 * (p.y - high).max(0.0) / crate::body::G).max(0.0).sqrt();
    let t = if v.y < 0.0 && p.y < high { 0.0 } else { t };
    (at(p, v, t, 1.0 / 120.0), t)
}

/// The speed that takes it from `p` to `q` in `t` seconds.
pub fn throw(p: Vec3, q: Vec3, t: f32, dt: f32) -> Vec3 {
    (q - p) / t + Vec3::Y * (0.5 * crate::body::G * (t + dt))
}

/// The hardest a player can throw now (m/s): 14 to 27, from 31 to 60 miles an hour.
pub fn arm(a: &Athlete) -> f32 {
    14.0 + 13.0 * a.live[POWER] / 99.0
}

/// A pass takes at least this long, and a little more for every metre (s).
pub const SOONEST: f32 = 0.34;

/// How long a pass over `far` metres is in the air: `zip` 0 is a lob, 1 as hard as it goes.
pub fn time(a: &Athlete, far: f32, zip: f32) -> f32 {
    let most = arm(a);
    let lob = 0.45 + far / (0.72 * most);
    let hard = far / (0.95 * most);
    // (Nobody can take one that is there at once: however short, there is a little air under it.)
    (lob + (hard - lob) * zip).max(SOONEST + 0.022 * far)
}

/// The speed a throw is to leave the hand with: from `p` for `q` in `t` seconds, by an arm of which there is as much as
/// `behind`, and off by `wild` (three draws of a bell, see [`draw`]) as much as this player and what unsettles him make it.
#[allow(clippy::too_many_arguments)]
pub fn release(a: &Athlete, p: Vec3, q: Vec3, t: f32, unsettled: f32, behind: f32, dt: f32, wild: [f32; 3]) -> Vec3 {
    let mut t = t;
    let mut v = throw(p, q, t, dt);
    let most = arm(a) * behind;
    // Too far for that: higher, then short.
    while v.length() > most && t < 4.0 {
        t += 0.05;
        v = throw(p, q, t, dt);
    }
    let v = capped(v, most);
    let much = (0.007 + 0.062 * (1.0 - a.live[ACCURACY] / 99.0)) * (1.0 + unsettled);
    let (yaw, pitch, pace) = (wild[0] * much * 1.4, wild[1] * much, 1.0 + wild[2] * much * 0.5);
    let side = v.cross(Vec3::Y).normalize_or(Vec3::Z);
    turned(Vec3::Y, yaw) * (turned(side, pitch) * v) * pace
}

/// By how much a throw is off, across, up and in pace: mostly little.
pub fn draw(rng: &mut Rng) -> [f32; 3] {
    [0; 3].map(|_| rng.f32() + rng.f32() - 1.0)
}

/// How little gets to somebody who throws under pressure or on the run (0 to 1).
pub fn cool(a: &Athlete) -> f32 {
    let x = ((a.live[TUP] - 52.0) / 44.0).clamp(0.0, 1.0);
    x * x * (3.0 - 2.0 * x)
}

/// How it turns in the air: its nose follows the way it goes, spinning about it; one that left the hand badly goes
/// round that way with its nose, `t` seconds on.
pub fn spiral(rot: Quat, v: Vec3, tight: f32, t: f32) -> Vec3 {
    let way = v.normalize_or(Vec3::X);
    // (Either end of it is as good as the other.)
    let nose = rot * Vec3::X;
    let nose = if nose.dot(way) < 0.0 { -nose } else { nose };
    let side = way.cross(Vec3::Y).normalize_or(Vec3::Z);
    let (sn, cs) = libm::sincosf(t * 17.0);
    let off = 0.62 * (1.0 - tight).max(0.0);
    let to = (way + (side * cs + way.cross(side) * sn) * off).normalize();
    vector(Quat::arc(nose, to)) * (9.0 + 14.0 * (1.0 - tight)) + way * (20.0 + 18.0 * tight)
}

/// How far the lowest of it is above the ground.
pub fn low(t: &Transform) -> f32 {
    t.pos.y - crate::grip::BALL_WIDE - (t.rot * Vec3::X).y.abs() * crate::grip::BALL_LONG
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn it_comes_down_where_it_was_meant_to() {
        let dt = 1.0 / 120.0;
        let (p, q) = (Vec3::new(0.0, 1.9, 0.0), Vec3::new(22.0, 1.4, -6.0));
        let n = 150;
        let v = throw(p, q, n as f32 * dt, dt);
        let (mut x, mut u) = (p, v);
        for _ in 0..n {
            u.y -= crate::body::G * dt;
            x += u * dt;
        }
        assert!(x.distance(q) < 1e-3, "{x}");
        assert!(at(p, v, n as f32 * dt, dt).distance(q) < 1e-3);
    }

    #[test]
    fn a_better_arm_misses_by_less() {
        let mean = |acc: f32| {
            let mut a = Athlete::default();
            (a.live[POWER], a.live[ACCURACY]) = (80.0, acc);
            let mut rng = Rng(5);
            let (p, q) = (Vec3::Y * 1.9, Vec3::new(18.0, 1.3, 4.0));
            let t = time(&a, 18.4, 0.5);
            (0..500).map(|_| at(p, release(&a, p, q, t, 0.0, 1.0, 1.0 / 120.0, draw(&mut rng)), t, 1.0 / 120.0).distance(q)).sum::<f32>() / 500.0
        };
        let (good, bad) = (mean(95.0), mean(45.0));
        assert!(good < 0.35 && bad > 2.0 * good, "{good} {bad}");
    }
}
