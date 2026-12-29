//! Down for a ball. One that comes by below the hands is bent for; one lower than that is slid under, on the knees or
//! feet first, by whoever runs, and knelt to by whoever stands; one that nobody's legs get to is dived for. A loose one
//! is scooped up on the run if there is time for it, and fallen on if there isn't.

use crate::body::top_speed;
use crate::flight::{self, LOOSE, THROWN};
use crate::mind::Order;
use crate::play::{Man, Pig};
use crate::traits::{AWARENESS, HANDS, Job};
use crate::{Athlete, DOWN, UP, moves};
use glam::Vec3;
use russet_core::muscle::level;

/// [`Athlete::dove`]: through the air, down onto the knees, feet first.
pub const DIVE: u32 = 1;
pub const KNEES: u32 = 2;
pub const FEET: u32 = 3;

/// So high a ball still comes to hands that are held low by somebody upright (m).
const HANDY: f32 = 1.05;

pub fn slides(a: &Athlete) -> bool {
    a.dove >= KNEES
}

/// The best place the ball goes through within reach of `m`, the way it moves now: in how long, and where.
fn chance(m: &Man, pig: &Pig) -> Option<(f32, Vec3)> {
    let vel = Vec3::new(m.a.runs[0], 0.0, m.a.runs[1]);
    let ahead = Vec3::new(m.a.ahead[0], 0.0, m.a.ahead[1]);
    let mut best: Option<(f32, Vec3, f32)> = None;
    for k in 0..45 {
        let t = 0.02 * k as f32;
        let q = flight::at(pig.t.pos, pig.v.lin, t, 0.0);
        if q.y < 0.10 {
            break;
        }
        let near = level(q - m.com - vel * t) - ahead * (m.size.deep + 0.13);
        // (As high as it can be had; standing still, not at the ends of the fingers.)
        let worth = q.y - 0.9 * (1.0 - vel.length() / 3.0).max(0.0) * near.length();
        if near.length() < m.size.arm && best.is_none_or(|b| worth > b.2) {
            best = Some((t, q, worth));
        }
    }
    best.map(|b| (b.0, b.1))
}

/// Whether, and how, somebody gets down to a ball that is on its way to them or lies in their way. Everybody does that by
/// themselves, whoever moves them.
pub fn down_to_it(m: &Man, pig: &Pig, o: &mut Order) {
    let flies = pig.b.state == THROWN && (pig.b.from != crate::grip::id(m.e) || pig.b.touched > 0);
    if pig.b.dead != 0 || m.a.carries != 0 || !(flies || pig.b.state == LOOSE) || m.a.mode != UP || o.swats || o.block.is_some() || m.a.boom >= 0.0 || m.n.held > 1.0 {
        return;
    }
    let big = m.a.job == Job::Blocker as u32 || m.a.job == Job::Rusher as u32;
    let v = Vec3::new(m.a.runs[0], 0.0, m.a.runs[1]);
    let pace = v.length();
    if pig.b.state == LOOSE && pig.t.pos.y < 0.45 && pig.v.lin.y < 1.5 {
        // On the ground: all the way down, in time.
        let d = level(pig.t.pos + pig.v.lin * 0.2 - m.com);
        let near = d.length();
        if near < 0.75 + 0.34 * pace && (near < 0.9 || d.normalize_or_zero().dot(v.normalize_or_zero()) > 0.6) {
            // (And up again with it.)
            (o.dips, o.reach) = (if m.a.secure > 0.04 { 0.35 } else { 1.0 }, None);
        }
        return;
    }
    if m.a.secure > 0.0 {
        // (It is in their hands already.)
        return;
    }
    let Some((t, q)) = chance(m, pig).filter(|c| c.1.y < HANDY) else { return };
    // Those who can bend further do without going down.
    let nimble = moves::nimble(&m.a);
    let bends = 0.62 - 0.24 * nimble;
    // (Hips take longer than hands do.)
    if t < 0.62 {
        o.dips = ((HANDY - q.y) / 0.62).clamp(0.0, 1.0);
    }
    if !big && flies && m.chest().distance(pig.t.pos) > 1.1 && q.y < bends && (0.12..0.34).contains(&t) && m.a.footing > 0.4 && o.dive == Vec3::ZERO {
        let from = level(pig.t.pos - q).normalize_or_zero();
        let way = v.normalize_or(from);
        // (Under one that comes from the side, or towards it when it is fast: feet first. Else on the knees.)
        let meets = from.dot(way);
        o.slides = if pace > 4.5 && meets > -0.35 && (meets < 0.45 || m.a.plan < 0.45) { FEET } else { KNEES };
    }
}

/// Which way to throw oneself at a pass that legs don't get to.
pub fn dives_for(m: &Man, pig: &Pig) -> Option<Vec3> {
    if !m.feet() || m.a.footing < 0.5 || m.n.held > 0.5 {
        return None;
    }
    let far = 0.95 + 0.25 * moves::nimble(&m.a);
    (12..=22).map(|k| 0.02 * k as f32).find_map(|t| {
        let q = flight::at(pig.t.pos, pig.v.lin, t, 0.0);
        let d = level(q - m.com);
        let way = d.normalize_or(Vec3::X);
        // Where a dive takes its hands by then, along the way and beside it.
        let along = level(m.vel).dot(way);
        let gets = along.min(top_speed(&m.a)) * t + (2.6 + 1.3 * m.a.live[crate::traits::AGILITY] / 99.0) * t + far;
        let runs = along * t + 0.55;
        let beside = (level(m.vel) - way * along).length() * 0.55 * t;
        ((0.18..1.15).contains(&q.y) && d.length() < gets && d.length() > runs + 0.25 && beside < 0.45).then_some(way)
    })
}

/// To a loose ball: past it with a hand down if there is time, on top of it if somebody is as near.
pub fn loose(men: &[Man], i: usize, pig: &Pig) -> Order {
    let m = &men[i];
    let pace = top_speed(&m.a);
    let ahead = if m.a.team == 0 { Vec3::X } else { Vec3::NEG_X };
    let takes = |x: &Man| {
        let d = level(pig.t.pos + pig.v.lin * 0.3 - x.com);
        // (Running away from it costs what turning round does.)
        d.length() / top_speed(&x.a) + 0.05 * (top_speed(&x.a) - level(x.vel).dot(d.normalize_or_zero())).max(0.0) + if x.a.mode == UP { 0.0 } else { 0.9 }
    };
    let (mine, theirs) = (takes(m), men.iter().filter(|x| x.a.team != m.a.team && x.a.mode != DOWN).map(takes).fold(9.0, f32::min));
    let high = pig.t.pos.y > 0.6 || pig.v.lin.y > 2.0;
    let mut o = crate::mind::under_it(m, pig, pace);
    if high {
        o.face = level(pig.t.pos - m.com);
        return o;
    }
    // Where it will be when they are there (it rolls and hops on, slower and slower).
    let t = mine.min(1.0);
    let at = level(pig.t.pos + pig.v.lin * (t * 0.8));
    let d = at - level(m.com);
    let near = level(pig.t.pos - m.com);
    // How sure it is that there is time: those who don't see them coming think there is.
    let sees = 0.6 + 0.4 * m.a.live[AWARENESS] / 99.0;
    let time = theirs - mine;
    let scoops = time > (0.75 - 0.35 * m.a.live[HANDS] / 99.0) * sees || theirs > 1.6;
    if m.a.secure > 0.04 {
        // In both hands: on with it.
        return Order { go: ahead * 3.5, sprint: true, ..Default::default() };
    }
    if scoops {
        // By it so that it lies beside the foot, and on the way they want to go with it.
        let way = near.normalize_or(ahead);
        let on = (way + ahead * (0.35 - 0.10 * near.length()).max(0.0)).normalize_or(way);
        let across = Vec3::new(-on.z, 0.0, on.x);
        let side = if across.dot(d) < 0.0 { -1.0 } else { 1.0 };
        let to = d - across * side * 0.12;
        let slow = 2.6 + 2.2 * moves::nimble(&m.a);
        let go = if near.length() < 0.45 { 1.2 } else { (slow + 1.7 * (near.length() - 0.9).max(0.0)).min(pace) };
        o = Order { go: to.normalize_or(on) * go + level(pig.v.lin) * 0.5, sprint: go > 0.7 * pace, face: if near.length() > 0.5 { on } else { Vec3::ZERO }, ..Default::default() };
        return o;
    }
    // On top of it, rather than chasing it with the fingers.
    (o.go, o.face, o.sprint) = (d.normalize_or(ahead) * pace, near, true);
    if m.feet() && m.a.footing > 0.35 && (0.45..1.9).contains(&near.length()) && level(m.vel).dot(near) > 0.0 {
        o.dive = near.normalize_or(ahead);
    }
    o
}
