//! Whose ball it is while it flies: how soon somebody can have a hand on it, jumping for it if need be, and when to go
//! up. The same for everybody: whoever attacks reckons with those who defend, and the other way round.

use crate::flight;
use crate::body::top_speed;
use crate::play::{Man, Pig};
use crate::mind::{self, Order};
use crate::{DOWN, UP};
use glam::Vec3;
use russet_core::muscle::level;

/// How high hands take a ball with their feet on the ground (m).
pub const STANDS: f32 = 2.10;
const G: f32 = 9.81;

/// How high they take one off the ground.
pub fn jumps(m: &Man) -> f32 {
    let v = mind::jump(m);
    STANDS + 0.85 * v * v / (2.0 * G)
}

/// How long `m` takes to have a hand at `at` (level): whoever runs the other way has to turn first.
pub fn takes(m: &Man, at: Vec3) -> f32 {
    let d = at - level(m.com);
    let (far, v) = (d.length(), level(m.vel));
    let turn = 0.055 * (v.length() - v.dot(d.normalize_or_zero())).max(0.0);
    (far - 0.55).max(0.0) / top_speed(&m.a) + if far > 0.8 { turn } else { 0.0 }
}

/// When `m` can have it at the earliest (s).
pub fn soonest(m: &Man, pig: &Pig) -> Option<f32> {
    if m.a.mode == DOWN {
        return None;
    }
    let high = jumps(m) - 0.05;
    (1..45).map(|k| 0.06 * k as f32).map(|t| (t, flight::at(pig.t.pos, pig.v.lin, t, 1.0 / 120.0))).take_while(|x| x.1.y > 0.20).find(|(t, q)| q.y < high && takes(m, level(*q)) < *t).map(|x| x.0)
}

/// When one of the others can have it at the earliest, and who that is.
pub fn first(men: &[Man], team: u32, pig: &Pig) -> Option<(f32, usize)> {
    men.iter().enumerate().filter(|(_, x)| x.a.team != team && x.a.mode == UP).filter_map(|(k, x)| Some((soonest(x, pig)?, k))).min_by(|a, b| a.0.total_cmp(&b.0))
}

/// Off the ground for a ball that is there in `t` at a height of `up`, so that the hands are at their highest just then:
/// in how long, and how hard. `None`: no use, or no time.
pub fn goes_up(m: &Man, t: f32, up: f32) -> Option<[f32; 2]> {
    let most = mind::jump(m);
    let v = libm::sqrtf(2.0 * G * (up + 0.06 - STANDS).max(0.0)).clamp(0.62 * most, most);
    let wait = t - v / G;
    (m.feet() && t > 0.10 && wait < 0.5 && up < jumps(m) + 0.10).then_some([wait.max(0.0), v])
}

/// That, for a mind: the hands know of it before the feet leave the ground.
pub fn hop(o: &mut Order, goes: Option<[f32; 2]>) {
    o.hop = goes;
    if let Some([wait, v]) = goes && wait < 0.02 {
        o.leap = Vec3::Y * v;
    }
}
