//! The stands as something a ball can come down in: how high the rows are, where everybody sits, and a box round each of
//! them that nobody looks at until the ball is near. A match without a stadium ([`Stands`] isn't there) knows none of it.
//! Everything here is worked out the same way on every machine.

use crate::play::{MATCH, Play, WIDE};
use glam::{Vec2, Vec3};
use russet_core::components::{Transform, Velocity};
use russet_ecs::{Entity, World};
use std::collections::HashMap;
use std::sync::LazyLock;

/// Half the field, end zones and all.
pub const LONG: f32 = 60.0 * 0.9144;
/// Half the ground inside the wall, and how round its corners are.
pub const IN: [f32; 2] = [LONG + 9.0, WIDE + 9.6];
pub const CORNER: f32 = 14.0;
/// How high the wall round the grass is.
pub const WALL: f32 = 1.3;

/// A tier: where it starts, how many rows, how deep and high each.
pub struct Tier {
    pub from: f32,
    pub base: f32,
    pub rows: usize,
    pub deep: f32,
    pub high: f32,
}
pub const LOW: Tier = Tier { from: 1.0, base: 1.3, rows: 14, deep: 0.85, high: 0.38 };
pub const HIGH: Tier = Tier { from: 12.4, base: 10.6, rows: 17, deep: 0.85, high: 0.52 };
/// Where on its step a seat starts and how high it is (m).
pub const SIT: [f32; 2] = [0.42, 0.40];
/// How large they are, of what a pilot is drawn at.
pub const GROWN: f32 = 1.10;
/// How many different ones there are.
pub const SORTS: usize = 20;

/// Somebody's place.
#[derive(Clone, Copy, Debug)]
pub struct Place {
    /// Where their feet are, which way they look (radians about y), and which way out from the field is.
    pub at: Vec3,
    pub yaw: f32,
    pub size: f32,
    /// Which one of the [`SORTS`] they are, and whom they are for (0: home).
    pub sort: u8,
    pub club: u8,
    /// Something of their own, 0 to 1.
    pub own: f32,
}

/// Which places are near a place on the ground (2 m a side).
pub struct Seating {
    pub all: Vec<Place>,
    near: HashMap<[i32; 2], Vec<u32>>,
}

/// The same numbers every time.
struct Dice(u32);
impl Dice {
    fn roll(&mut self) -> f32 {
        self.0 = self.0.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
        let x = self.0 ^ (self.0 >> 15);
        (x.wrapping_mul(0x2c1b_3c6d) >> 8) as f32 / (1u32 << 24) as f32
    }
}

/// How far out of the ground inside the wall a place is (below 0: in it), and which way that is.
pub fn out(p: Vec2) -> (f32, Vec2) {
    let half = Vec2::new(IN[0] - CORNER, IN[1] - CORNER);
    let q = p.abs() - half;
    let sign = Vec2::new(if p.x < 0.0 { -1.0 } else { 1.0 }, if p.y < 0.0 { -1.0 } else { 1.0 });
    if q.x > 0.0 && q.y > 0.0 {
        let l = libm::sqrtf(q.x * q.x + q.y * q.y);
        (l - CORNER, q / l.max(1e-6) * sign)
    } else if q.x > q.y {
        (q.x - CORNER, Vec2::new(sign.x, 0.0))
    } else {
        (q.y - CORNER, Vec2::new(0.0, sign.y))
    }
}

/// How high the rows are so far out, for something at height `y`: those of the lower tier, or once above it the upper.
pub fn floor(out: f32, y: f32) -> f32 {
    let of = |t: &Tier| t.base + libm::floorf(((out - t.from) / t.deep).clamp(0.0, t.rows as f32 - 0.5)) * t.high;
    if out < 0.0 {
        0.0
    } else if out >= HIGH.from - 1.0 && y > HIGH.base - 1.2 {
        of(&HIGH)
    } else if out < LOW.from {
        WALL
    } else {
        of(&LOW)
    }
}

/// Once round the ground, `d` out from the wall: how long that is.
fn round(d: f32) -> f32 {
    let (a, b) = (IN[0] - CORNER, IN[1] - CORNER);
    4.0 * (a + b) + std::f32::consts::TAU * (CORNER + d)
}
/// So far along that way: where it is, and which way is out.
fn along(d: f32, s: f32) -> (Vec2, Vec2) {
    let (a, b) = (IN[0] - CORNER, IN[1] - CORNER);
    let r = CORNER + d;
    let quarter = std::f32::consts::FRAC_PI_2 * r;
    let mut s = s;
    // (From the middle of the side at +z round over -x.)
    let sides: [(f32, Vec2, Vec2, Vec2); 5] = [
        (a, Vec2::new(0.0, b), Vec2::new(-1.0, 0.0), Vec2::new(0.0, 1.0)),
        (2.0 * b, Vec2::new(-a, b), Vec2::new(0.0, -1.0), Vec2::new(-1.0, 0.0)),
        (2.0 * a, Vec2::new(-a, -b), Vec2::new(1.0, 0.0), Vec2::new(0.0, -1.0)),
        (2.0 * b, Vec2::new(a, -b), Vec2::new(0.0, 1.0), Vec2::new(1.0, 0.0)),
        (a, Vec2::new(a, b), Vec2::new(-1.0, 0.0), Vec2::new(0.0, 1.0)),
    ];
    for (i, (long, from, way, n)) in sides.into_iter().enumerate() {
        if s < long || i == 4 {
            return (from + way * s.min(long) + n * r, n);
        }
        s -= long;
        if s < quarter {
            let (sn, c) = libm::sincosf(s / r);
            // (It turns from this side's way out to the next one's.)
            let n = n * c + way * sn;
            return (from + way * long + n * r, n);
        }
        s -= quarter;
    }
    (Vec2::ZERO, Vec2::X)
}

/// Everybody who came: row by row, side by side.
pub static SEATING: LazyLock<Seating> = LazyLock::new(|| {
    let mut dice = Dice(977);
    (0..5).for_each(|_| { dice.roll(); });
    let mut all = Vec::new();
    // Blocks between the stairs, each row of it one after the other, so that whoever is beside each other is so in the list.
    const BLOCKS: usize = 44;
    const WIDE_: f32 = 0.64;
    for t in [&LOW, &HIGH] {
        for block in 0..BLOCKS {
            for r in 0..t.rows {
                let d = t.from + r as f32 * t.deep + 0.18;
                let whole = round(d);
                let (from, till) = (whole * block as f32 / BLOCKS as f32 + 0.65, whole * (block + 1) as f32 / BLOCKS as f32 - 0.65);
                let n = ((till - from) / WIDE_) as usize;
                for i in 0..n {
                    let [there, x, turn, size, sort, own, club] = std::array::from_fn(|_| dice.roll());
                    if there < 0.12 {
                        continue;
                    }
                    let s = from + (i as f32 + 0.5 + 0.22 * (x - 0.5)) * (till - from) / n as f32;
                    let (p, o) = along(d, s);
                    let way = -o;
                    // (The other club's own sit together, and a few of them everywhere.)
                    let theirs = if (29..33).contains(&block) { 0.94 } else { 0.07 };
                    all.push(Place { at: Vec3::new(p.x, t.base + r as f32 * t.high, p.y), yaw: libm::atan2f(-way.y, way.x) + 0.5 * (turn - 0.5), size: GROWN * (0.94 + 0.12 * size), sort: (sort * (SORTS as f32 - 0.001)) as u8, club: (club < theirs) as u8, own });
                }
            }
        }
    }
    let mut near: HashMap<[i32; 2], Vec<u32>> = HashMap::new();
    for (i, p) in all.iter().enumerate() {
        near.entry(cell(p.at)).or_default().push(i as u32);
    }
    Seating { all, near }
});

fn cell(p: Vec3) -> [i32; 2] {
    [libm::floorf(p.x * 0.5) as i32, libm::floorf(p.z * 0.5) as i32]
}

impl Seating {
    /// Whoever has their feet within two metres or so of a place.
    pub fn about(&self, p: Vec3) -> impl Iterator<Item = u32> + '_ {
        let c = cell(p);
        (-1..=1).flat_map(move |x| (-1..=1).map(move |z| [c[0] + x, c[1] + z])).filter_map(|c| self.near.get(&c)).flatten().copied()
    }
}

/// There are stands round this match (a resource). Whom the ball has just met, and how often that was.
#[derive(Clone, Copy, Debug, Default)]
pub struct Stands {
    pub met: Option<u32>,
    pub times: u32,
}

/// The stands are turned with the game: 1, or -1 for the other way round.
pub fn side(p: &Play) -> f32 {
    if p.drill == MATCH && p.club == 1 { -1.0 } else { 1.0 }
}

/// How much of its pace a ball keeps that meets somebody, and one that meets a step.
const SOFT: f32 = 0.22;
const HARD: f32 = 0.35;
const R: f32 = 0.10;

/// A ball that got over the wall, or to it: it bounces off that, off the steps, and off whoever is in its way (true if it
/// did any of that just now).
pub fn meets(w: &mut World, p: &Play, ball: Entity, t: &mut Transform, v: &mut Velocity) -> bool {
    if w.try_resource::<Stands>().is_none() {
        return false;
    }
    let (far, way) = out(Vec2::new(t.pos.x, t.pos.z));
    // (On the field nothing of this is anybody's business.)
    if far < -R - 0.6 {
        return false;
    }
    let n = Vec3::new(way.x, 0.0, way.y);
    let was = (t.pos, v.lin);
    let mut met = None;
    if far < 0.35 && t.pos.y < WALL + R * 0.5 {
        let deep = far + R;
        if deep > 0.0 {
            t.pos -= n * deep;
            let into = v.lin.dot(n);
            if into > 0.0 {
                v.lin -= n * into * (1.0 + HARD);
                v.ang *= 0.6;
            }
        }
    } else if far > 0.0 {
        let s = side(p);
        let here = Vec3::new(t.pos.x * s, t.pos.y, t.pos.z * s);
        for i in SEATING.about(here) {
            let q = &SEATING.all[i as usize];
            let d = here - q.at;
            if d.y < -0.2 || d.y > 1.9 {
                continue;
            }
            // Their box, seen from them.
            let (sn, c) = libm::sincosf(q.yaw);
            let own = Vec3::new(c * d.x - sn * d.z, d.y, sn * d.x + c * d.z);
            let half = Vec3::new(0.24, 0.66, 0.25) * q.size;
            let mid = Vec3::new(0.12, 0.66 * q.size, 0.0);
            let near = (own - mid).clamp(-half, half);
            let off = own - mid - near;
            let l = libm::sqrtf(off.length_squared());
            if l >= R {
                continue;
            }
            // (Right inside of it: back out the way it came.)
            let up = if l > 1e-4 { off / l } else { Vec3::new(0.7, 0.7, 0.0) };
            let turn = |a: Vec3| Vec3::new(c * a.x + sn * a.z, a.y, c * a.z - sn * a.x) * Vec3::new(s, 1.0, s);
            let up = turn(up);
            t.pos += up * (R - l);
            let into = v.lin.dot(up);
            if into < 0.0 {
                v.lin -= up * into * (1.0 + SOFT);
                v.lin *= 0.72;
                v.ang *= 0.5;
                if into < -1.5 {
                    met = Some(i);
                }
            }
        }
        let high = floor(far, t.pos.y);
        if t.pos.y < high + R {
            t.pos.y = high + R;
            if v.lin.y < 0.0 {
                v.lin.y *= -HARD;
            }
            v.lin.x *= 0.90;
            v.lin.z *= 0.90;
            v.ang *= 0.85;
        }
        // (Nothing comes back out of there onto the field.)
        let back = -v.lin.dot(n);
        if back > 1.2 {
            v.lin += n * (back - 1.2);
        }
    }
    let did = (t.pos, v.lin) != was;
    if did {
        w.insert(ball, *t);
        w.insert(ball, *v);
    }
    if met.is_some()
        && let Some(s) = w.try_resource_mut::<Stands>()
    {
        *s = Stands { met, times: s.times.wrapping_add(1) };
    }
    did
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Everybody sits on their row, looks at the field, and has room.
    #[test]
    fn everybody_has_a_seat() {
        let all = &SEATING.all;
        assert!((12_000..24_000).contains(&all.len()), "{}", all.len());
        for (i, p) in all.iter().enumerate() {
            let (d, n) = out(Vec2::new(p.at.x, p.at.z));
            assert!((floor(d, p.at.y + 0.1) - p.at.y).abs() < 1e-3, "{i}: {d} {}", p.at);
            let looks = Vec2::new(libm::cosf(p.yaw), -libm::sinf(p.yaw));
            assert!(looks.dot(-n) > 0.8, "{i}");
            if i > 0 && all[i - 1].at.y == p.at.y {
                assert!(all[i - 1].at.distance(p.at) > 0.42, "{i}");
            }
        }
        let away = all.iter().filter(|p| p.club == 1).count();
        eprintln!("{} came, {away} for the others", all.len());
        assert!(away * 5 < all.len() && away * 12 > all.len());
    }

    /// A ball that is kicked into the stands stays there, meets somebody on the way, and lies on a step in the end.
    #[test]
    fn a_ball_comes_down_among_them() {
        let mut app = crate::field_built_in().unwrap();
        app.world.insert_resource(Stands::default());
        (0..3).for_each(|_| app.frame(app.cfg.fixed_ns));
        let mut p = *app.world.query_ref::<&Play>().next().unwrap();
        let ball = crate::play::entity(p.ball);
        for (from, v) in [(Vec3::new(20.0, 9.0, IN[1] - 6.0), Vec3::new(2.0, 1.0, 14.0)), (Vec3::new(IN[0] - 9.0, 12.0, 3.0), Vec3::new(20.0, 9.0, 0.0)), (Vec3::new(IN[0] - 3.0, 0.6, 9.0), Vec3::new(9.0, 0.0, 0.0))] {
            let (mut t, mut now) = (Transform { pos: from, ..Default::default() }, Velocity { lin: v, ang: Vec3::ZERO });
            app.world.insert_resource(Stands::default());
            for _ in 0..1400 {
                p.drill = MATCH;
                meets(&mut app.world, &p, ball, &mut t, &mut now);
                now.lin.y -= 9.81 / 120.0;
                // (The ground of the field is the engine's.)
                if t.pos.y < R && now.lin.y < 0.0 {
                    now.lin = Vec3::new(now.lin.x * 0.95, -0.4 * now.lin.y, now.lin.z * 0.95);
                }
                t.pos += now.lin / 120.0;
            }
            let (d, _) = out(Vec2::new(t.pos.x, t.pos.z));
            let s = *app.world.resource::<Stands>();
            eprintln!("{} at {d} after {} people", t.pos, s.times);
            if from.y > 5.0 {
                assert!(d > 0.0 && (t.pos.y - floor(d, t.pos.y) - R).abs() < 0.8 && s.times > 0, "{} {d} {s:?}", t.pos);
            } else {
                assert!(d < 0.0 && s.times == 0, "{} {d}", t.pos);
            }
            assert!(now.lin.length() < 3.0, "{}", now.lin);
        }
    }
}
