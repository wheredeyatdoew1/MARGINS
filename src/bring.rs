//! What both sides have in mind for a kick: where it is to go, and how whoever gets it is to bring it back. One way is
//! straight up the middle behind a wedge, another along a wall that the others set up on one side, or he gives it to
//! somebody who goes the other way. Those who run down under it keep their lanes until they are near.

use crate::body::top_speed;
use crate::eleven;
use crate::kicks::{OFF, PUNT};
use crate::mind::Order;
use crate::play::{Man, Play, WIDE};
use crate::seven::{self, BACKER, COVERS, GOAL, RUNNER, RUSHERS};
use crate::toss;
use crate::traits::AWARENESS;
use crate::{DOWN, UP};
use glam::Vec3;
use russet_core::components::Rng;
use russet_core::muscle::level;

// How it is brought back. (Left and right as he sees it who has it.)
pub const MIDDLE: u32 = 0;
pub const LEFT: u32 = 1;
pub const RIGHT: u32 = 2;
/// Only after a kick off: he goes one way, and gives it to somebody who goes the other.
pub const REVERSE: u32 = 3;
/// Only against a punt: everybody comes for it.
pub const BLOCK: u32 = 4;
/// Nothing is risked: a hand up.
pub const SAFE: u32 = 5;
pub const BACK: [(&str, &str); 6] = [
    ("WEDGE", "STRAIGHT UP THE MIDDLE"), ("WALL LEFT", "ALONG THE LEFT SIDELINE"), ("WALL RIGHT", "ALONG THE RIGHT SIDELINE"), ("REVERSE", "HANDOFF GOING THE OTHER WAY"), ("BLOCK IT", "EVERYBODY RUSHES THE KICKER"), ("FAIR CATCH", "CATCH WITH NO RETURN"),
];
/// Those there are for a kick.
pub fn backs(kick: u32) -> &'static [u32] {
    if kick == PUNT { &[MIDDLE, LEFT, RIGHT, BLOCK, SAFE] } else { &[MIDDLE, LEFT, RIGHT, REVERSE, SAFE] }
}

// Where it goes. (Left and right as he sees it who kicks.)
pub const DEEP: u32 = 0;
pub const TO_LEFT: u32 = 1;
pub const TO_RIGHT: u32 = 2;
/// Low, and it bounces: hard to handle, and not far.
pub const SQUIB: u32 = 3;
/// High and short: everybody is there when it comes down.
pub const SKY: u32 = 4;
pub const AWAY: [(&str, &str); 5] = [("KICK DEEP", "FULL POWER, MIDDLE OF THE FIELD"), ("KICK LEFT", "INTO THE LEFT CORNER"), ("KICK RIGHT", "INTO THE RIGHT CORNER"), ("SQUIB KICK", "LOW KICK THAT BOUNCES"), ("SKY KICK", "HIGH AND SHORT")];

/// What the two of them have called, by themselves.
pub fn choose(p: &mut Play) {
    let mut own = Rng::stream(((p.seed as u64) << 17) ^ ((p.count as u64) << 5), "units");
    let (u, v) = (own.f32(), own.f32());
    let pick = |u: f32, odds: &[(u32, f32)]| { let mut u = u; odds.iter().find(|(_, o)| { u -= o; u < 0.0 }).map_or(0, |x| x.0) };
    let over = (p.quarter == 2 || p.quarter == 4) && p.left < 0.07 * seven::long(p);
    let bold = p.likes(1 - p.club.min(1))[crate::cast::HEAD_BOLD];
    p.unit = match p.kick {
        OFF => [if over { SQUIB } else { pick(u, &[(DEEP, 0.46), (TO_LEFT, 0.20), (TO_RIGHT, 0.20), (SKY, 0.10), (SQUIB, 0.04)]) }, pick(v, &[(LEFT, 0.24), (RIGHT, 0.24), (REVERSE, 0.03 + 0.14 * bold), (MIDDLE, 1.0)])],
        PUNT => [DEEP, pick(v, &[(LEFT, 0.16), (RIGHT, 0.16), (BLOCK, 0.06 + 0.16 * bold), (MIDDLE, 1.0)])],
        _ => [0; 2],
    };
    if p.auto == 0 && p.side == 0 {
        // (Where a person kicks it is up to where they look.)
        p.unit[0] = DEEP;
    }
}

/// What a person can choose from for a kick, in this order: how it goes away, or how it comes back.
pub const KICKED: [u32; 4] = [DEEP, u32::MAX, SQUIB, SKY];

/// Somebody has chosen it ([`Play::asks`]).
pub fn picked(men: &mut [Man], p: &mut Play, k: u32, defends: bool) {
    if defends {
        if !backs(p.kick).contains(&k) {
            return;
        }
        p.unit[1] = k;
        // (Those behind the line go up to it if everybody is to come, and back if not.)
        for m in men.iter_mut().filter(|m| p.kick == PUNT && p.eleven != 0 && m.a.team == 1 && (m.a.slot == COVERS[2] || m.a.slot == eleven::STRONG)) {
            let s = if m.a.slot == COVERS[2] { -1.0 } else { 1.0 };
            m.a.post = if k == BLOCK { [p.line + 1.0, s * 4.6] } else { [p.line + 5.0, s * 1.7] };
        }
        return;
    }
    let short = p.kick == crate::kicks::ONSIDE;
    match KICKED.get(k as usize) {
        Some(&u32::MAX) if !short => p.wants = 2,
        Some(&u32::MAX) | None => {}
        Some(u) => {
            p.unit[0] = *u;
            if short {
                p.wants = 1;
            }
        }
    }
}

/// Which side it goes along (the sign of z; 0: the middle).
fn side(p: &Play) -> f32 {
    match p.unit[1] {
        // (He runs towards smaller x: his left hand is where z grows.)
        LEFT => 1.0,
        RIGHT => -1.0,
        REVERSE => if p.count & 1 == 0 { 1.0 } else { -1.0 },
        _ => 0.0,
    }
}
/// How far out the lane along the wall is.
const LANE: f32 = 0.50 * WIDE;

/// Who is in the wall, from the back to the front.
fn place(p: &Play, slot: u32) -> Option<f32> {
    let [c1, c2, c3] = COVERS;
    let list: &[u32] = if p.kick == PUNT { &[BACKER, eleven::WILL] } else { &[c3, c1, c2, eleven::WILL, eleven::STRONG] };
    // (After a reverse that one has the ball.)
    list.iter().filter(|s| p.unit[1] != REVERSE || **s != c3).position(|s| *s == slot).map(|n| n as f32)
}

/// In the way of whoever of theirs comes near, or to where he belongs.
fn guards(men: &[Man], i: usize, c: usize, to: Vec3, near: f32) -> Order {
    let m = &men[i];
    let him = level(men[c].com);
    // (The most dangerous one: near to him who stands there, and not past whoever has it.)
    let foe = (0..men.len()).filter(|k| men[*k].a.team == 0 && men[*k].a.mode != DOWN).filter(|k| {
        let f = level(men[*k].com);
        (f - level(m.com)).length() < near && f.x < him.x + 1.5 && !men.iter().enumerate().any(|(x, o)| x != i && x != c && o.a.team == 1 && o.a.mode == UP && (level(o.com) - f).length() + 0.3 < (level(m.com) - f).length().min(1.6))
    }).min_by(|a, b| (level(men[*a].com) - level(m.com)).length().total_cmp(&(level(men[*b].com) - level(m.com)).length()));
    if let Some(k) = foe {
        return seven::wall(men, i, k, him + level(men[c].vel) * 0.3, 0.80);
    }
    let d = to - level(m.com);
    let pace = top_speed(&m.a);
    Order { go: (d * 2.5).clamp_length_max(pace), sprint: d.length() > 2.5, face: if d.length() < 2.0 { Vec3::X * -1.0 } else { Vec3::ZERO }, ..Default::default() }
}

/// Those who make room, from the moment it is in the air: where the wall or the wedge is to be. `at`: where he gets it, or
/// where he is. `None`: whatever they do anyway.
pub fn sets(men: &[Man], i: usize, c: usize, p: &Play, at: Vec3, has: bool) -> Option<Order> {
    let m = &men[i];
    if m.a.team != 1 || i == c || m.a.mode != UP {
        return None;
    }
    let s = side(p);
    let him = level(men[c].com);
    if p.kick == PUNT && p.unit[1] != BLOCK && let Some(n) = [COVERS[0], COVERS[1], COVERS[2], eleven::STRONG].iter().position(|k| *k == m.a.slot) {
        // The two who were outside are there first: two of ours for each, all the way down.
        let k = men.iter().position(|x| x.a.team == 0 && x.a.slot == 1 + n as u32 % 2 && x.a.mode != DOWN)?;
        let f = &men[k];
        if has && level(f.com - him).length() > 9.0 && f.com.x > him.x {
            return None;
        }
        // (One on each side of him, so that he doesn't get round.)
        let to = if has { him } else { at };
        let d = (to - level(f.com)).normalize_or(Vec3::X);
        let aside = Vec3::new(-d.z, 0.0, d.x) * if n < 2 { -0.45 } else { 0.45 };
        let o = seven::wall(men, i, k, to + aside, 0.84);
        return Some(Order { go: o.go + aside * 2.0, ..o });
    }
    if p.unit[1] == REVERSE && m.a.slot == COVERS[2] && p.ran == 0 {
        // Across behind him, the other way, for the ball.
        if !has {
            let to = at + Vec3::new(-1.5, 0.0, -s * -7.0);
            return Some(guardless(m, to));
        }
        let to = him + level(men[c].vel) * 0.35 + Vec3::new(1.1, 0.0, s * 0.4);
        return Some(Order { go: ((to - level(m.com)) * 3.0).clamp_length_max(top_speed(&m.a)), sprint: true, ..Default::default() });
    }
    if s != 0.0 {
        // The two widest of theirs on that side are for those two of the front who stand there: to the outside with them.
        let two = if s > 0.0 { [eleven::ENDS[1], RUSHERS[1]] } else { [eleven::ENDS[0], RUSHERS[0]] };
        if p.kick == OFF && let Some(n) = two.iter().position(|k| *k == m.a.slot) && (!has || him.x > p.fielded_at - 22.0) {
            let mut wide: Vec<usize> = (0..men.len()).filter(|k| men[*k].a.team == 0 && men[*k].a.slot != 0 && men[*k].a.mode != DOWN).collect();
            wide.sort_by(|a, b| (men[*b].com.z * s).total_cmp(&(men[*a].com.z * s)));
            let k = *wide.get(n)?;
            return Some(seven::wall(men, i, k, (if has { him } else { at }) - Vec3::Z * s * 1.5, 0.74));
        }
        let n = place(p, m.a.slot)?;
        // (For a reverse the wall is where it goes in the end.)
        let from = if p.fielded != 0 { p.fielded_at.min(GOAL) } else { at.x.min(GOAL) };
        let spot = Vec3::new((from - 7.0 - 5.0 * n).max(-GOAL + 8.0), 0.0, s * (LANE - 4.2 - 0.25 * n));
        // (Past him, he goes along with whoever has it.)
        if has && him.x < spot.x - 1.5 {
            return None;
        }
        return Some(guards(men, i, c, spot, if has { 4.5 } else { 2.0 }));
    }
    // The wedge: four of them right in front of him.
    let [c1, c2, c3] = COVERS;
    let four: [(u32, [f32; 2]); 5] = [(c3, [-3.6, 0.0]), (c1, [-4.6, -2.2]), (c2, [-4.6, 2.2]), (eleven::WILL, [-6.4, -1.0]), (eleven::STRONG, [-6.4, 1.0])];
    let [x, z] = four.iter().find(|f| f.0 == m.a.slot)?.1;
    if !has {
        // (They wait for him a few steps further on.)
        let to = at + Vec3::new(x * 1.3 - 4.0, 0.0, z * 1.2);
        return Some(guards(men, i, c, to, 2.0));
    }
    if him.x < p.fielded_at - 24.0 {
        return None;
    }
    let to = him + level(men[c].vel) * 0.45 + Vec3::new(x, 0.0, z);
    Some(guards(men, i, c, to, 3.4))
}
fn guardless(m: &Man, to: Vec3) -> Order {
    let d = to - level(m.com);
    Order { leaves: true, go: (d * 2.5).clamp_length_max(top_speed(&m.a)), sprint: d.length() > 3.0, face: Vec3::NEG_X, ..Default::default() }
}

/// Whoever brings it back, as long as it goes as it was meant. `None`: he sees for himself.
pub fn runs(men: &[Man], i: usize, p: &Play) -> Option<Order> {
    let m = &men[i];
    let s = side(p);
    let near = seven::foes(men, 1, m.com).map_or(99.0, |x| x.0);
    if m.a.mode != UP || p.fielded == 0 || m.com.x > GOAL + 8.0 {
        return None;
    }
    let pace = top_speed(&m.a);
    let to = |way: Vec3| Some(Order { go: way.normalize_or(Vec3::NEG_X) * pace, sprint: true, ..Default::default() });
    if p.unit[1] == REVERSE && p.ran == 0 {
        // The one way first, until the other one is there for it.
        let Some(k) = men.iter().position(|x| x.a.team == 1 && x.a.slot == COVERS[2] && x.a.mode == UP).filter(|k| *k != i) else { return None };
        if near < 5.0 || m.com.x < p.fielded_at - 14.0 {
            return None;
        }
        let d = level(men[k].com - m.com);
        if d.length() < 2.2 && toss::may(men, i, k, p) {
            return Some(Order { toss: Some(k), go: Vec3::new(-0.35, 0.0, -s) * 0.6 * pace, ..Default::default() });
        }
        return Some(Order { go: Vec3::new(-0.45, 0.0, -s).normalize() * 0.72 * pace, ..Default::default() });
    }
    if s == 0.0 {
        // Behind the others, straight on, for the first steps.
        return if near > 5.5 && m.com.x > p.fielded_at - 9.0 { to(Vec3::new(-1.0, 0.0, -0.04 * m.com.z)) } else { None };
    }
    // Out to the lane, and up it behind the wall.
    let out = LANE - m.com.z * s;
    if near < if out > 5.0 { 3.4 } else { 2.6 } || m.com.x < p.fielded_at - 30.0 {
        return None;
    }
    to(if out > 1.0 { Vec3::new(-0.95 - 1.6 / out.max(1.6), 0.0, s) } else { Vec3::new(-1.0, 0.0, 0.25 * s * out) })
}

/// Down under it, once somebody has it: everybody in a lane of their own until they are near, those outside so that it
/// doesn't get round them.
pub fn lanes(men: &[Man], i: usize, c: usize, p: &Play) -> Option<Order> {
    let (m, x) = (&men[i], &men[c]);
    if p.struck == 0 || p.fielded == 0 || m.a.mode != UP || m.a.slot == 0 || m.a.slot == RUNNER {
        return None;
    }
    // (It takes a cool head: others leave their lane and run straight at him.)
    if m.a.live[AWARENESS] / 99.0 < 0.30 + 0.5 * m.a.plan {
        return None;
    }
    let d = level(x.com - m.com);
    // (Once it is past them everybody runs after it.)
    if d.length() < 8.5 || x.com.x < m.com.x + 3.0 {
        return None;
    }
    let most = |z: f32| men.iter().filter(|o| o.a.team == 0 && o.a.slot != 0).map(|o| o.a.post[1] * z).fold(f32::MIN, f32::max);
    let own = m.a.post[1];
    let outside = own.abs() > 4.0 && own * own.signum() > most(own.signum()) - 0.1;
    let soon = level(x.com + x.vel * (0.07 * d.length()).min(1.1));
    let u = ((d.length() - 7.0) / 20.0).clamp(0.0, 1.0);
    let lane = if outside { own.signum() * (3.5 + 6.0 * u) } else { 0.38 * own * u };
    let way = (soon + Vec3::Z * lane - level(m.com)).normalize_or(Vec3::X);
    let pace = top_speed(&m.a);
    Some(Order { go: crate::kicks::round(men, i, way) * pace, sprint: true, ..Default::default() })
}
