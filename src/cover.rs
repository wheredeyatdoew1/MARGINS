//! Those who are there so that no pass comes down: how they read a ball that is on its way, when they go for it and when
//! they only take care that nobody else has it.
//!
//! At first everybody goes by what the throw looked like; then they see how it flies. How soon, and how well, is up to
//! their intelligence: a ball that comes down short is a gift to the clever, and goes by the others.

use crate::body::top_speed;
use crate::craft::of;
use crate::flight::{self, CHEST_HIGH};
use crate::mind::{self, Order};
use crate::play::{Man, Pig, Play};
use crate::seven;
use crate::traits::{AWARENESS, HANDS, INTELLIGENCE};
use crate::{DOWN, UP};
use glam::Vec3;
use russet_core::components::Rng;
use russet_core::muscle::level;

/// What somebody makes of a pass that comes ([`crate::Athlete::reads`]).
pub const HAWKS: u32 = 1;
pub const SPOILS: u32 = 2;

/// How well somebody reads a flight (0 to 1).
fn reader(m: &Man) -> f32 {
    ((0.75 * of(m, INTELLIGENCE) + 0.25 * of(m, AWARENESS) - 0.42) / 0.48).clamp(0.0, 1.0)
}

/// What `m` takes a ball in the air to do: where it comes down (chest high) and in how long; and by how much that is out
/// (what is to be added to its real way).
pub struct Read {
    pub at: Vec3,
    pub left: f32,
    pub out: Vec3,
}

pub fn sees(m: &Man, pig: &Pig) -> Read {
    let (real, t) = flight::down(pig.t.pos, pig.v.lin, CHEST_HIGH);
    let real = level(real);
    if pig.b.touched > 0 {
        // (Off somebody's hands: everybody looks at the ball.)
        return Read { at: real, left: t, out: Vec3::ZERO };
    }
    let smart = reader(m);
    // From how the arm came through to how it flies.
    let k = ((pig.b.clock - 0.10 - 0.25 * (1.0 - smart)) / (0.14 + 0.95 * (1.0 - smart))).clamp(0.0, 1.0);
    let k = k * k * (3.0 - 2.0 * k) * (0.72 + 0.28 * (smart / 0.45).min(1.0));
    let out = (level(Vec3::from_array(pig.b.aim)) - real) * (1.0 - k);
    let meant = (pig.b.after - pig.b.clock).max(0.0);
    Read { at: real + out, left: t + (meant - t) * (1.0 - k), out }
}

/// How long `m` takes to have a hand at `at` (level).
fn takes(m: &Man, at: Vec3) -> f32 {
    let d = at - level(m.com);
    let (far, v) = (d.length(), level(m.vel));
    // (Who runs the other way has to turn first.)
    let turn = 0.055 * (v.length() - v.dot(d.normalize_or_zero())).max(0.0);
    (far - 0.55).max(0.0) / top_speed(&m.a) + if far > 0.8 { turn } else { 0.0 }
}

/// The first place on the ball's way where `m` can have it, as far as they see: where, how long until then, and how high
/// it is.
fn cuts(m: &Man, pig: &Pig, read: &Read) -> Option<(Vec3, f32, f32)> {
    let high = 2.10 + 0.35 * reader(m);
    (1..70).map(|k| 0.04 * k as f32).map(|t| (t, flight::at(pig.t.pos, pig.v.lin, t, 1.0 / 120.0) + read.out)).take_while(|(_, q)| q.y > 0.45).find(|(t, q)| q.y < high && takes(m, level(*q)) < t - 0.04).map(|(t, q)| (level(q), t, q.y))
}

/// The ball is on its way: who of those who defend goes for it, and what the others do.
pub fn in_the_air(men: &mut [Man], i: usize, pig: &Pig, _p: &Play, rng: &mut Rng) -> Option<Order> {
    let m = &men[i];
    let pace = top_speed(&m.a);
    // They see it a moment later, the less aware the later.
    if pig.b.touched == 0 && pig.b.clock < 0.45 - 0.38 * of(m, AWARENESS) {
        return None;
    }
    let read = sees(m, pig);
    let cut = cuts(m, pig, &read);
    // Who has the most to do with it: those who can have it soonest, and whoever covers him.
    let soon = |x: &Man| takes(x, read.at);
    let mine = soon(m);
    let before = men.iter().filter(|x| x.a.team == 1 && x.a.mode == UP && soon(x) < mine).count();
    let marks = m.a.mark == pig.b.to;
    if marks && mine < read.left + 1.4 || before < 2 && (cut.is_some() || mine < read.left + 0.5) {
        decide(men, i, pig, &read, cut, rng);
        let m = &men[i];
        if m.a.reads == SPOILS {
            return Some(spoil(men, i, pig, pace, &read));
        }
        return Some(seven::contest(men, i, pig, pace, Some(cut.map_or((read.at, read.left), |c| (c.0, c.1)))));
    }
    // To where it comes down, to be there for whoever has it: on the side of the goal.
    let d = read.at + Vec3::X * 0.8 - level(m.com);
    // (Not into him before the ball is.)
    let slow = ((d.length() - if read.left > 0.2 { 1.3 } else { 0.0 }) / 3.0).clamp(0.0, 1.0);
    Some(Order { go: d.normalize_or_zero() * pace * slow, sprint: true, face: if d.length() < 5.0 { level(pig.t.pos - m.com) } else { Vec3::ZERO }, ..Default::default() })
}

/// Whether a pass is there to be had for `i`, or only to be spoiled.
fn decide(men: &mut [Man], i: usize, pig: &Pig, read: &Read, cut: Option<(Vec3, f32, f32)>, rng: &mut Rng) {
    let m = &men[i];
    // Whoever it comes to (if it isn't the one it was for: whoever is nearest to where it comes down).
    let him = men.iter().filter(|x| x.a.team == 0 && x.a.mode != DOWN).min_by(|a, b| {
        let far = |x: &Man| level(x.com - read.at).length() - if x.is(pig.b.to) { 1.5 } else { 0.0 };
        far(a).total_cmp(&far(b))
    });
    // They have it before him, wherever that is: that is theirs, whatever they made of it before.
    if let Some((at, t, _)) = cut && him.is_none_or(|r| takes(r, at) > t + 0.10) {
        men[i].a.reads = HAWKS;
        return;
    }
    if m.a.reads != 0 {
        return;
    }
    let eta = |x: &Man| (level(x.com - read.at).length() - 0.55).max(0.0) / top_speed(&x.a);
    let ahead = him.map_or(1.0, |r| eta(r) - eta(m));
    // In front of him as the ball sees it.
    let way = level(pig.v.lin).normalize_or(Vec3::X);
    let before = him.map_or(1.0, |r| level(r.com - m.com).dot(way)).clamp(-1.0, 1.5);
    let sure = 1.6 * ahead + 0.45 * before + 1.9 * (of(m, HANDS) - 0.80) + if eta(m) < read.left { 0.10 } else { -0.8 };
    let guess = (rng.f32() - 0.5) * 1.6 * (1.0 - 0.5 * (of(m, INTELLIGENCE) + of(m, AWARENESS)));
    men[i].a.reads = if sure + guess > 0.75 { HAWKS } else { SPOILS };
}

/// Not first at the ball: next to whoever is, without touching him before it comes, and then a hand through it.
fn spoil(men: &[Man], i: usize, pig: &Pig, pace: f32, read: &Read) -> Order {
    let m = &men[i];
    let (aim, left) = (read.at, read.left);
    let smart = 0.5 * (of(m, INTELLIGENCE) + of(m, AWARENESS));
    let way = level(pig.v.lin).normalize_or(Vec3::X);
    let him = men.iter().find(|x| x.is(pig.b.to));
    let across = Vec3::new(-way.z, 0.0, way.x);
    let side = if (level(m.com) - aim).dot(across) < 0.0 { -1.0 } else { 1.0 };
    // Beside where he will have it, half a step towards the ball.
    let to = aim + across * side * 0.52 - way * 0.18;
    let d = to - level(m.com);
    let need = d.length() / left.max(0.10);
    let mut v = d.normalize_or_zero() * need.min(pace);
    let ball = level(pig.t.pos - m.com);
    let mut o = Order { sprint: need > 0.7 * pace, face: if ball.length() < 9.0 { ball } else { Vec3::ZERO }, crowd: 1.0, ..Default::default() };
    if let Some(r) = him {
        let gap = level(r.com - m.com);
        let early = 0.26 - 0.16 * (1.0 - smart);
        if gap.length() < 1.15 && left > early {
            // (Those who know better wait for the ball; others are there too soon.)
            let toward = gap.normalize_or_zero();
            let into = (v - level(r.vel)).dot(toward);
            v -= toward * into.max(0.0) * (0.25 + 0.75 * ((smart - 0.45) / 0.35).clamp(0.0, 1.0));
        }
    }
    o.go = v;
    let (t, up) = mind::apex(m, pig);
    if left < 0.42 || pig.b.touched > 0 || t < 0.36 {
        o.swats = true;
    }
    if (0.08..0.30).contains(&t) && (1.75..3.0).contains(&up) && m.feet() && level(m.vel).length() < 8.5 {
        o.leap = Vec3::Y * mind::jump(m) * ((up - 1.2) / 1.2).clamp(0.45, 1.0);
    }
    o
}
