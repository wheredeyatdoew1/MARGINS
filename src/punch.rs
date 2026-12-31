//! A fist at the ball instead of an arm round the man: from behind or beside him, at whatever shows of it. It comes out now
//! and then, sooner from those who carry it carelessly; and whoever punches holds him the worse for it.

use crate::body::{CHEST, fore, hand, sign};
use crate::grip::{Held, ON_PLAYER, id};
use crate::play::{LIVE, Man, PUNCHES, Pig, Play};
use crate::traits::{INTELLIGENCE, SECURITY, STRENGTH, TACKLING};
use crate::{Athlete, LEAP, UP};
use glam::Vec3;
use russet_core::components::{Rng, Velocity};
use russet_core::ecs::World;
use russet_core::muscle::level;

/// Back, through, and until the arm is its own again (s).
const BACK: f32 = 0.05;
const THROUGH: f32 = 0.32;
const DONE: f32 = 0.45;
/// From how near it is asked for, how near the ball has to be to the chest for it (m), and how long it waits for that (s).
pub const REACH: f32 = 2.2;
const NEAR: f32 = 0.85;
const WAITS: f32 = 0.45;
/// How long a fist is on its way (s).
const SOON: f32 = 0.13;
/// Below 0: none; and one that waits until it is there.
const NONE: f32 = -1.0;

/// Whether somebody could.
pub fn can(m: &Man, foe: &Man) -> bool {
    m.a.carries == 0 && foe.a.carries != 0 && m.a.team != foe.a.team && m.a.punch <= NONE && m.a.wait <= 0.0 && m.a.boom < 0.0 && matches!(m.a.mode, UP | LEAP) && level(foe.com - m.com).length() < REACH
}

/// Whether somebody who isn't told what to do goes for it just now: with a hand on him already, or from behind, where there
/// is nothing else to be had; the clever ones where the ball shows.
pub fn thinks(m: &Man, foe: &Man, rng: &mut Rng, dt: f32) -> bool {
    if !can(m, foe) || level(foe.com - m.com).length() > 1.15 {
        return false;
    }
    // (Not at one on his far side.)
    let ball = foe.b[hand(foe.a.side.min(1) as usize)].x.pos;
    if m.chest().distance(ball) > m.chest().distance(foe.chest()) + 0.04 {
        return false;
    }
    let loose = 1.15 - foe.a.live[SECURITY] / 99.0;
    let wits = m.a.live[INTELLIGENCE] / 99.0;
    let shows = if foe.o.protect { 0.25 } else if foe.o.stiff != Vec3::ZERO { 1.5 } else { 1.0 };
    let has = if m.n.hangs > 0.0 { 1.0 } else { 0.35 };
    // (The second one there goes for it sooner: somebody has him already.)
    let kept = if foe.n.held > 0.0 { 2.0 } else { 1.0 };
    rng.f32() < dt * 10.0 * kept * loose * (0.5 + wits) * shows * has
}

/// Which hand: one that is free, on the side of the ball.
fn which(m: &Man, grips: &[Held], ball: Vec3) -> Option<usize> {
    let me = id(m.e);
    (0..2).filter(|k| m.a.sore[*k] <= 0.25 && !grips.iter().any(|x| x.g.by == me && x.g.side == *k as u32)).min_by(|a, b| m.b[hand(*a)].x.pos.distance(ball).total_cmp(&m.b[hand(*b)].x.pos.distance(ball)))
}

/// How long before the fist is there (s): that far ahead of the ball it aims.
pub fn leads(a: &Athlete) -> f32 {
    (SOON + BACK - a.punch).clamp(0.03, SOON)
}

/// Where the fist is to be, if one is on its way with this hand.
pub fn arm(a: &Athlete, k: usize, from: Vec3, ahead: Vec3, right: Vec3, ball: Vec3) -> Option<Vec3> {
    if a.punch < 0.0 || a.punch_side != k as u32 || a.punch > THROUGH {
        return None;
    }
    if a.punch < BACK {
        return Some(from - ahead * 0.10 + right * sign(k) * 0.16 - Vec3::Y * 0.14);
    }
    let d = (ball - from).normalize_or(ahead);
    Some(ball + d * 0.20)
}

/// One step of it for `i`, and what it comes to.
#[allow(clippy::too_many_arguments)]
pub fn step(w: &mut World, men: &mut [Man], i: usize, grips: &mut [Held], pig: &mut Pig, p: &mut Play, rng: &mut Rng, dt: f32) {
    if let Some(k) = men[i].o.punch.filter(|k| p.phase == LIVE && can(&men[i], &men[*k])) {
        if let Some(side) = which(&men[i], grips, pig.t.pos) {
            let a = &mut men[i].a;
            (a.punch, a.punch_side, a.foe) = (-WAITS, side as u32, id(men[k].e));
        }
    }
    let m = &mut men[i];
    if m.a.punch <= NONE {
        return;
    }
    if m.a.punch < 0.0 {
        m.a.punch += dt;
        // (Two who run at each other are past each other in no time: it goes to where he is about to be.)
        let off = pig.t.pos - m.chest();
        let soon = off + level(pig.v.lin - m.vel) * SOON;
        if m.a.punch >= 0.0 && off.length() > 1.6 {
            m.a.punch = NONE;
            return;
        }
        if soon.length() < NEAR || m.a.punch >= 0.0 {
            // (On the side of the ball now, if both are free.)
            let side = which(m, grips, pig.t.pos);
            m.a.punch_side = side.map_or(m.a.punch_side, |k| k as u32);
            (m.a.punch, m.a.wait) = (0.0, 0.7);
        }
        return;
    }
    m.a.punch += dt;
    let side = m.a.punch_side.min(1) as usize;
    if m.a.punch < THROUGH {
        // The whole of him goes with it.
        let way = level(pig.t.pos - m.chest()).normalize_or_zero();
        m.n.lean += way * 0.22;
        m.n.face = way;
        m.n.twist += 0.35 * sign(side) * if m.a.punch < BACK { 1.0 } else { -1.0 };
    }
    // (Its fingers are shut: it takes hold of nothing.)
    m.a.sore[side] = m.a.sore[side].max(0.05);
    if m.a.punch > DONE || !matches!(m.a.mode, UP | LEAP | crate::FALL) {
        m.a.punch = NONE;
        return;
    }
    if m.a.punch < BACK || m.a.punch > THROUGH + 0.03 || p.phase != LIVE || p.toss > 0.0 {
        return;
    }
    let fist = m.b[hand(side)].x.pos;
    let (from, team) = (m.b[CHEST].x.pos, m.a.team);
    let Some(c) = men.iter().position(|x| x.a.carries != 0 && x.a.team != team) else { return };
    // (On the arm it is under it does something as well, if less.)
    let his = men[c].b[fore(men[c].a.side.min(1) as usize)].x.pos;
    let full = fist.distance(pig.t.pos) < 0.30;
    if !full && fist.distance(his) > 0.24 {
        return;
    }
    let m = &mut men[i];
    let hits = (0.55 * m.a.live[STRENGTH] + 0.45 * m.a.live[TACKLING]) / 99.0;
    let me = id(m.e);
    m.a.punch = THROUGH + 0.031;
    p.tally[PUNCHES] += 1;
    let f = &mut men[c];
    f.a.foe = me;
    let good = f.a.live[SECURITY] / 99.0;
    let fresh = if f.a.secure < 0.5 { 1.8 } else { 1.0 };
    let odds = (0.10 + 0.26 * hits) * (1.18 - good) * fresh * if full { 1.0 } else { 0.55 } * if f.o.protect { 0.35 } else if f.o.stiff != Vec3::ZERO { 1.4 } else { 1.0 } * if f.a.throws >= 0.0 { 1.6 } else { 1.0 };
    let out = rng.f32() < odds;
    let his = id(f.e);
    for x in grips.iter_mut().filter(|x| x.g.by == his && x.g.kind != ON_PLAYER) {
        x.g.left -= if out { 9.0 } else { 0.22 * (1.2 - good) };
        w.insert(x.e, x.g);
    }
    if out {
        let d = (pig.t.pos - from).normalize_or(Vec3::X);
        pig.v = Velocity { lin: pig.v.lin * 0.5 + d * (1.8 + 1.6 * hits) + Vec3::Y * 1.3, ang: Vec3::new(9.0, 4.0, 13.0) };
        w.insert(pig.e, pig.v);
    }
}
