//! Getting by one another: on the way to a place before the snap, and on a side's own half of the line after it. Everybody
//! looks a second ahead, takes the way that is nearest to the one they want and hits nobody, and counts on the other to do
//! half of it.

use crate::grip::id;
use crate::play::{LIVE, Man, Play};
use russet_core::muscle::level;
use crate::UP;
use crate::mind::Order;
use glam::Vec3;

/// Eight ways of turning off, to either side (cosine, sine): up to 158 degrees.
const TURNS: [[f32; 2]; 8] = [[0.9397, 0.3420], [0.7660, 0.6428], [0.5, 0.8660], [0.1736, 0.9848], [-0.1736, 0.9848], [-0.5, 0.8660], [-0.7660, 0.6428], [-0.9272, 0.3746]];
/// They look so far ahead (s).
const AHEAD: f32 = 1.3;

/// How soon two who are `d` apart touch, one of them going at `v` as the other sees it, if they touch `room` apart (s).
fn touches(d: Vec3, v: Vec3, room: f32) -> Option<f32> {
    let (a, b, c) = (v.dot(v), d.dot(v), d.dot(d) - room * room);
    if c <= 0.0 {
        // (Already: apart is fine, closer is not.)
        return (b > 0.0).then_some(0.0);
    }
    let under = b * b - a * c;
    (b > 0.0 && under > 0.0 && a > 1e-6).then(|| (b - under.sqrt()) / a)
}

/// What `want` (m/s) comes to with the others about: `minds` says of whom they have to look out.
pub fn steers(men: &[Man], i: usize, want: Vec3, room: f32, minds: impl Fn(&Man) -> bool) -> Vec3 {
    within(men, i, want, room, minds, |_| false)
}

/// The same, and nowhere that is `closed` to them (by how fast they would go).
pub fn within(men: &[Man], i: usize, want: Vec3, room: f32, minds: impl Fn(&Man) -> bool, closed: impl Fn(Vec3) -> bool) -> Vec3 {
    let m = &men[i];
    let pace = want.length();
    if pace < 0.3 {
        return want;
    }
    let near: Vec<(Vec3, Vec3, f32, f32)> = men.iter().enumerate().filter(|(k, x)| *k != i && minds(x)).filter_map(|(k, x)| {
        let d = level(x.com - m.com);
        (d.length() < 1.2 + 2.0 * pace * AHEAD).then(|| {
            // (Somebody who stands there does nothing about it; and of two who do the same one always gives way more.)
            let share = if level(x.vel).length() < 0.5 { 1.0 } else if k < i { 0.62 } else { 0.5 };
            (d, level(x.vel), share, room.min(0.96 * d.length()))
        })
    }).collect();
    if near.is_empty() {
        return want;
    }
    let (on, has) = (want / pace, level(m.vel));
    let side = Vec3::new(-on.z, 0.0, on.x);
    let cost = |v: Vec3| {
        let shut = if closed(v) { 3.0 } else { 0.0 };
        let soon = near.iter().filter_map(|(d, u, share, room)| touches(*d, (v - has * (1.0 - share)) / share - *u, *room)).fold(AHEAD, f32::min);
        // (Not one way now and the other the next moment.)
        shut + (v - want).length() / pace + 2.2 * (1.0 / (soon + 0.18) - 1.0 / (AHEAD + 0.18)) / (1.0 / 0.18) * 1.9 + 0.10 * (v - has).length() / pace
    };
    let mut best = (cost(want), want);
    for (way, slow) in [1.0, 0.55].into_iter().flat_map(|s| std::iter::once(([1.0, 0.0], s)).chain(TURNS.iter().flat_map(move |t| [(*t, s), ([t[0], -t[1]], s)]))) {
        let v = (on * way[0] + side * way[1]) * pace * slow;
        let c = cost(v);
        if c < best.0 {
            best = (c, v);
        }
    }
    // (To wait helps against somebody who goes by, not against somebody who stands there.)
    let first = near.iter().filter_map(|(d, u, share, room)| touches(*d, (want - has * (1.0 - share)) / share - *u, *room).map(|t| (t, u))).min_by(|a, b| a.0.total_cmp(&b.0));
    let c = cost(Vec3::ZERO) + if first.is_some_and(|f| f.1.length() < 0.3) { 0.9 } else { 0.0 };
    if c < best.0 { Vec3::ZERO } else { best.1 }
}

/// Behind their own line those who go somewhere go round their own people, whoever it is that has the ball.
pub fn behind(men: &[Man], i: usize, p: &Play, mut o: Order) -> Order {
    let m = &men[i];
    if p.phase != LIVE || p.kick != 0 || m.a.team != 0 || m.a.mode != UP || m.n.held > 0.1 || m.com.x > p.line + 1.5 || p.clock > 5.0 {
        return o;
    }
    // (Shoulder to shoulder they block. On the way to somebody they go round each other, too.)
    let room = match o.block.map(|k| level(men[k].com - m.com).length()) {
        Some(d) if d < 1.7 => return o,
        Some(_) => 0.60,
        None => 0.72,
    };
    // (Whoever it is given to, or who gives it, has to get near.)
    let meets = |x: &Man| [o.gives, o.takes].into_iter().flatten().any(|k| men[k].is(id(x.e)));
    o.go = steers(men, i, o.go, room, |x| x.a.team == 0 && x.a.mode == UP && x.com.x < p.line + 2.0 && !meets(x));
    o
}
