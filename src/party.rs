//! What somebody does who has just scored: it is all in who they are ([`crate::league::people::CHARACTERS`]). The robot
//! does it with its own muscles, like anything else: a pose says where its hands are to be, how low it gets and which way
//! it turns, and the body gets there as well as it can. Whoever is with them comes over, and the others hang their heads.

use crate::fingers::Shape;
use crate::mind::Order;
use crate::play::{Man, Play};
use crate::seven::{RETURNED, TOUCHDOWN};
use crate::{Athlete, LEAP, UP};
use glam::{Quat, Vec3};
use russet_core::components::Rng;
use russet_core::muscle::level;
use std::f32::consts::TAU;

/// What there is.
pub const SPIKE: u32 = 1;
pub const GIFT: u32 = 2;
pub const FLEX: u32 = 3;
pub const ROAR: u32 = 4;
pub const WIDE: u32 = 5;
pub const SKY: u32 = 6;
pub const KNEE: u32 = 7;
pub const BOW: u32 = 8;
pub const EAR: u32 = 9;
pub const SWAY: u32 = 10;
pub const HOPS: u32 = 11;
pub const STRUT: u32 = 12;
pub const SLIDE: u32 = 13;
pub const CROSSED: u32 = 14;
pub const PUMP: u32 = 15;
pub const THANKS: u32 = 16;
pub const DUST: u32 = 17;
pub const SALUTE: u32 = 18;
pub const HEAD: u32 = 19;
pub const ROCK: u32 = 20;
pub const HOIST: u32 = 21;
pub const AWAY: u32 = 22;
pub const COUNT: u32 = 22;
pub const NAMES: [&str; 23] = [
    "", "SPIKES IT", "A GIFT FOR THE CROWD", "FLEXES", "ROARS", "ARMS WIDE", "POINTS TO THE SKY", "TAKES A KNEE", "TAKES A BOW", "CAN'T HEAR YOU", "DANCES", "JUMPS FOR JOY",
    "STRUTS", "SLIDES ON A KNEE", "ARMS CROSSED", "A FIST PUMP", "THANKS THE OTHERS", "DUSTS OFF", "SALUTES", "CAN'T BELIEVE IT", "ROCKS THE BALL", "HOLDS IT UP", "WALKS AWAY",
];
/// Clapping, for whoever comes over.
const CLAP: u32 = 23;
/// Whoever comes over does something of their own, and those it was done to.
const JOINS: u32 = 100;
const MOPES: u32 = 200;
/// [`Athlete::nature`] from here on is one of these and no other: for a look at it.
pub const JUST: u32 = 100;

/// What each of the twelve does, and how often.
const LIKES: [&[(u32, f32)]; 12] = [
    // Reserved; professional; confident; cocky.
    &[(AWAY, 4.0), (PUMP, 2.0), (SKY, 1.0), (THANKS, 1.0)],
    &[(SALUTE, 3.0), (AWAY, 2.0), (THANKS, 2.0), (PUMP, 2.0)],
    &[(HOIST, 3.0), (CROSSED, 2.0), (DUST, 2.0), (GIFT, 2.0), (WIDE, 1.0)],
    &[(EAR, 3.0), (DUST, 3.0), (STRUT, 3.0), (CROSSED, 1.0), (SPIKE, 1.0)],
    // Rambunctious; a quiet leader; emotional; competitive.
    &[(SPIKE, 3.0), (HOPS, 3.0), (SWAY, 2.0), (ROAR, 2.0)],
    &[(THANKS, 5.0), (SKY, 2.0), (SALUTE, 1.0)],
    &[(HEAD, 3.0), (SLIDE, 3.0), (HOPS, 2.0), (KNEE, 2.0)],
    &[(ROAR, 3.0), (SPIKE, 2.0), (FLEX, 2.0), (PUMP, 2.0)],
    // A showman; a stoic; anxious; gritty.
    &[(SWAY, 3.0), (BOW, 3.0), (ROCK, 2.0), (SLIDE, 2.0), (GIFT, 2.0), (STRUT, 1.0)],
    &[(AWAY, 4.0), (CROSSED, 3.0)],
    &[(HEAD, 4.0), (KNEE, 2.0), (SKY, 2.0), (AWAY, 1.0)],
    &[(FLEX, 3.0), (PUMP, 3.0), (ROAR, 2.0), (THANKS, 1.0)],
];

/// How long somebody goes on on a knee (s).
const SLIDES: f32 = 1.1;
/// So far from them the others stand (m).
const ROUND: f32 = 1.9;

/// How long each takes (s).
pub fn lasts(kind: u32) -> f32 {
    match kind {
        AWAY | SALUTE => 2.6,
        CROSSED | PUMP | SPIKE | GIFT => 3.0,
        SWAY | STRUT | BOW | HOPS => 4.2,
        _ => 3.6,
    }
}
/// The ball stays with them as long as it goes on.
fn keeps(kind: u32) -> bool {
    matches!(kind, ROCK | HOIST)
}

/// Whether somebody is still at it.
pub fn goes_on(a: &Athlete) -> bool {
    (1..JOINS).contains(&a.party) && a.partied < lasts(a.party)
}

/// What somebody is like of whom nobody knows more than their temper.
pub fn nature(temper: u32, u: f32) -> u32 {
    let same: Vec<u32> = (0..12).filter(|k| crate::league::people::CHARACTERS[*k as usize].temper == temper).collect();
    same.get((u * same.len() as f32) as usize).or(same.last()).copied().unwrap_or(1)
}

/// What somebody like that does, the likeliest first.
pub fn likes(nature: u32) -> Vec<u32> {
    let mut l = LIKES[nature as usize % 12].to_vec();
    l.sort_by(|a, b| b.1.total_cmp(&a.1));
    l.into_iter().map(|x| x.0).collect()
}

fn picks(nature: u32, rng: &mut Rng) -> u32 {
    if nature >= JUST {
        return (nature - JUST).clamp(1, COUNT);
    }
    let list = LIKES[nature as usize % 12];
    let mut u = rng.f32() * list.iter().map(|x| x.1).sum::<f32>();
    list.iter().find(|x| { u -= x.1; u <= 0.0 }).unwrap_or(&list[0]).0
}

/// The play is over: if somebody has scored, what they do, who comes over and who would rather not have seen it.
pub fn begins(men: &mut [Man], p: &Play, rng: &Rng) {
    men.iter_mut().for_each(|m| (m.a.party, m.a.partied) = (0, 0.0));
    if !matches!(p.result, TOUCHDOWN | RETURNED) {
        return;
    }
    let Some(i) = men.iter().position(|m| m.a.carries != 0) else { return };
    // (Dice of its own: nothing else falls differently for it.)
    let mut rng = Rng::stream(rng.0, "party");
    let kind = picks(men[i].a.nature, &mut rng);
    let (team, at) = (men[i].a.team, men[i].com);
    let quick = level(men[i].vel).length() > 3.2 && men[i].a.mode == UP;
    let a = &mut men[i].a;
    a.party = if kind == SLIDE && !quick { HOPS } else { kind };
    a.heat = a.heat.min(0.4);
    a.gives = match kind { SPIKE => crate::temper::AT_FEET, GIFT => crate::temper::TO_CROWD, _ => crate::temper::LETS_GO };
    a.plan = 0.15;
    let mut mates: Vec<(f32, usize)> = (0..men.len()).filter(|k| *k != i && men[*k].a.team == team).map(|k| (level(men[k].com - at).length(), k)).collect();
    mates.sort_by(|a, b| a.0.total_cmp(&b.0));
    for (_, k) in mates.into_iter().filter(|m| m.0 < 32.0).take(5) {
        let a = &mut men[k].a;
        a.party = JOINS + match a.temper { crate::temper::SHOWY => [WIDE, SWAY, HOPS][(rng.f32() * 3.0) as usize % 3], crate::temper::HOT => [HOPS, ROAR, PUMP][(rng.f32() * 3.0) as usize % 3], crate::temper::GRITTY => [CLAP, PUMP][(rng.f32() * 2.0) as usize % 2], _ => CLAP };
        a.partied = -0.5 * rng.f32();
    }
    for m in men.iter_mut().filter(|m| m.a.team != team) {
        (m.a.party, m.a.partied) = (MOPES + (rng.f32() < 0.35) as u32, -0.8 * rng.f32());
    }
}

/// A hand: from its shoulder ahead, up and out (m), what its fingers do.
type Hand = Option<(Vec3, Shape)>;

/// What a body is to do just now.
#[derive(Debug, Clone, Copy, Default)]
pub struct Pose {
    pub hands: [Hand; 2],
    pub kneels: bool,
    /// Pace ahead and to the right (m/s), and how it is turned away from where it began (rad, to its left).
    go: [f32; 2],
    yaw: f32,
    low: f32,
    lean: f32,
    twist: f32,
    dips: f32,
    /// How far up it looks (m, at three metres).
    look: Option<f32>,
    leap: f32,
}

const fn v(x: f32, y: f32, z: f32) -> Vec3 {
    Vec3::new(x, y, z)
}
fn wave(u: f32) -> f32 {
    libm::sinf(TAU * u)
}
/// From 0 to 1 between two moments, softly.
fn from(t: f32, a: f32, b: f32) -> f32 {
    let u = ((t - a) / (b - a)).clamp(0.0, 1.0);
    u * u * (3.0 - 2.0 * u)
}
fn both(at: Vec3, s: Shape) -> [Hand; 2] {
    [Some((at, s)); 2]
}

/// What `kind` looks like after `t` seconds.
pub fn pose(kind: u32, t: f32) -> Pose {
    let o = Pose::default();
    match kind {
        SPIKE | FLEX => {
            // Both arms up at the sides, elbows bent, and a turn to the left and to the right.
            let t = if kind == SPIKE { t - 0.35 } else { t };
            let much = from(t, 0.0, 0.5);
            Pose { hands: both(v(0.10, -0.10 + 0.32 * much, 0.22 + 0.10 * much), Shape::Fist), low: 0.22 * much, lean: -0.06, twist: 0.42 * wave(t * 0.42) * much, ..o }
        }
        GIFT => Pose { hands: [Some((v(0.46, 0.14 + 0.03 * wave(t * 1.4), 0.04), Shape::Point)), Some((v(0.06, 0.40, 0.24), Shape::Fist))], look: Some(1.4), ..o },
        ROAR => {
            // Down, and out with it: twice.
            let u = t % 1.8;
            let out = from(u, 0.35, 0.60) * (1.0 - from(u, 1.5, 1.8));
            Pose { hands: both(v(0.24, -0.14, 0.02).lerp(v(0.02, -0.30, 0.34), out), Shape::Fist), low: 0.50 - 0.22 * out, lean: 0.16 - 0.34 * out, twist: 0.07 * wave(t * 5.0) * out, look: Some(1.5 * out - 0.5), ..o }
        }
        WIDE => Pose { hands: both(v(0.06, 0.10 + 0.04 * wave(t * 0.8), 0.46), Shape::Wide), yaw: (1.9 * t).min(TAU), lean: -0.06, look: Some(1.6), ..o },
        SKY => Pose { hands: [Some((v(0.08, 0.54, 0.06), Shape::Point)), Some((v(0.24, -0.24, -0.12), Shape::Flat))], look: Some(5.0), ..o },
        KNEE => {
            let down = (0.25..2.9).contains(&t);
            Pose { hands: [Some((v(0.26, 0.10, -0.12), Shape::Fist)), Some((v(0.26, -0.34, -0.04), Shape::Flat))], kneels: down, lean: 0.10, look: Some(-2.2), ..o }
        }
        BOW => {
            // To one side, and to the other.
            let bow = from(t, 0.35, 0.95) * (1.0 - from(t, 1.35, 1.85)) + from(t, 2.45, 3.0) * (1.0 - from(t, 3.4, 3.9));
            let turn = from(t, 1.85, 2.45);
            let across = Some((v(0.24, -0.28, -0.16), Shape::Flat));
            let out = Some((v(-0.08, 0.06 + 0.10 * bow, 0.42), Shape::Flat));
            Pose { hands: if turn < 0.5 { [across, out] } else { [out, across] }, yaw: -0.5 + 1.1 * turn, dips: 0.46 * bow, look: Some(-1.6 * bow), ..o }
        }
        EAR => {
            let other = from(t, 1.6, 2.0);
            let ear = Some((v(0.10, 0.20, 0.06), Shape::Flat));
            let more = Some((v(0.32, 0.02 + 0.13 * wave(t * 1.5), 0.16), Shape::Wide));
            Pose { hands: if other < 0.5 { [ear, more] } else { [more, ear] }, yaw: 0.6 - 1.2 * other, lean: 0.12, low: 0.10, twist: 0.35 * (1.0 - 2.0 * other), look: Some(1.0), ..o }
        }
        SWAY => {
            // From one foot to the other, an arm up on each.
            let w = wave(t * 0.95);
            let arm = |s: f32| Some((v(0.12, 0.16 + 0.32 * s, 0.24 + 0.06 * s), Shape::Fist));
            Pose { hands: [arm(w), arm(-w)], go: [0.0, 0.95 * libm::cosf(TAU * t * 0.95)], low: 0.26 + 0.12 * wave(t * 1.9 + 0.25), twist: 0.45 * w, ..o }
        }
        HOPS => Pose { hands: both(v(0.08, 0.50, 0.16 + 0.05 * wave(t * 2.4)), Shape::Fist), low: 0.10, leap: if t < 3.4 && (t - 0.35).rem_euclid(0.85) < 0.05 && t > 0.3 { 2.1 } else { 0.0 }, look: Some(1.0), ..o },
        STRUT => {
            let walks = 1.0 - from(t, 2.5, 2.8);
            let w = wave(t * 0.85) * walks;
            let arm = |s: f32| Some((v(0.10 + 0.24 * s, -0.32 + 0.10 * s.max(0.0), 0.16), Shape::Half)).map(|h: (Vec3, Shape)| (h.0.lerp(v(0.10, 0.22, 0.32), 1.0 - walks), if walks < 0.5 { Shape::Fist } else { h.1 }));
            Pose { hands: [arm(w), arm(-w)], go: [1.35 * walks, 0.0], lean: -0.08, twist: 0.50 * w, low: 0.12 * walks, ..o }
        }
        SLIDE => Pose { hands: both(v(0.04, 0.24, 0.42), Shape::Wide), look: Some(1.6), kneels: t < SLIDES + 0.5, go: [5.2 * (1.0 - from(t, 0.0, SLIDES)), 0.0], lean: -0.20 * from(t, 0.0, 0.3) * (1.0 - from(t, SLIDES - 0.3, SLIDES + 0.2)), ..o },
        CROSSED => {
            let on = from(t, 0.0, 0.4);
            Pose { hands: [Some((v(0.25, -0.20, -0.25 * on), Shape::Half)), Some((v(0.19, -0.29, -0.22 * on), Shape::Half))], lean: -0.05, look: Some(0.3 * wave(t * 0.7)), ..o }
        }
        PUMP => {
            // Pulled down and in, three times.
            let u = (t % 0.95) / 0.95;
            let pull = from(u, 0.25, 0.45) * (1.0 - from(u, 0.75, 1.0));
            Pose { hands: [Some((v(0.32, 0.18, 0.04).lerp(v(0.14, -0.20, 0.06), pull), Shape::Fist)), Some((v(0.10, -0.30, 0.14), Shape::Fist))], low: 0.06 + 0.30 * pull, twist: -0.22 * pull, lean: 0.06 * pull, ..o }
        }
        THANKS if t < 1.5 => Pose { hands: [Some((v(0.50, 0.06 + 0.03 * wave(t * 2.2), -0.02), Shape::Point)), Some((v(0.22, -0.24, -0.10), Shape::Flat))], ..o },
        THANKS | CLAP => {
            let open = 0.5 + 0.5 * wave(t * 2.6);
            Pose { hands: both(v(0.30, -0.06, -0.15 + 0.15 * open), Shape::Flat), low: 0.05, ..o }
        }
        DUST => {
            // The one shoulder, and the other.
            let u = (t % 0.60) / 0.60;
            let on = v(0.12, -0.05, -0.33).lerp(v(0.34, -0.02, -0.02), from(u, 0.15, 0.75));
            let rest = Some((v(0.06, -0.42, 0.10), Shape::Loose));
            let own = Some((on, Shape::Flat));
            let first = t < 1.8;
            Pose { hands: if first { [own, rest] } else { [rest, own] }, twist: if first { 0.18 } else { -0.18 }, lean: -0.05, look: Some(-0.4), ..o }
        }
        SALUTE => {
            let up = from(t, 0.1, 0.4) * (1.0 - from(t, 1.9, 2.1));
            Pose { hands: [Some((v(0.02, -0.46, 0.05).lerp(v(0.16, 0.17, 0.05), up), Shape::Flat)), Some((v(0.02, -0.47, 0.04), Shape::Flat))], ..o }
        }
        HEAD => {
            // Hands on the head; and then it gets low, and can't look.
            let down = from(t, 1.7, 2.1);
            Pose { hands: both(v(0.06, 0.26, -0.06).lerp(v(0.26, 0.10, -0.12), down), Shape::Flat), yaw: 0.5 * wave(t * 0.35), low: 0.12 + 0.60 * down, lean: 0.12 * down, look: Some(1.2 - 3.0 * down), ..o }
        }
        ROCK => Pose { twist: 0.42 * wave(t * 0.55), low: 0.10 + 0.05 * wave(t * 1.1), look: Some(-1.4), ..o },
        HOIST => Pose { hands: both(v(0.08, 0.48, 0.10), Shape::Fist), yaw: 0.9 * wave(t * 0.25), look: Some(1.4), ..o },
        AWAY => Pose { go: [1.5 * from(t, 0.2, 0.8), 0.0], yaw: 0.0, ..o },
        // Hands on the hips, or on the head.
        MOPES => Pose { hands: both(v(0.05, -0.40, 0.10), Shape::Fist), low: 0.05, look: Some(-1.8), ..o },
        _ => Pose { hands: both(v(0.05, 0.26, -0.04), Shape::Flat), look: Some(-0.8), ..o },
    }
}

/// Where whoever scored looks to begin with: at the crowd, at whoever they owe it to, or back up the field.
fn looks(men: &[Man], i: usize) -> Vec3 {
    let com = men[i].com;
    let crowd = v(0.0, 0.0, 1.0);
    match men[i].a.party {
        THANKS => men.iter().filter(|m| m.a.party >= JOINS && m.a.party < MOPES).min_by(|a, b| level(a.com - com).length().total_cmp(&level(b.com - com).length())).map_or(crowd, |m| level(m.com - com)),
        AWAY => v(-com.x, 0.0, -com.z * 0.3),
        STRUT => v(0.0, 0.0, -com.z.signum()),
        ROAR | CROSSED | PUMP | FLEX | SPIKE | SLIDE => v(-com.x.signum() * 0.8, 0.0, 0.6),
        _ => crowd,
    }.normalize_or(crowd)
}

/// What somebody does about it. `None`: nothing (yet, or any longer), and they are as they always are after a play.
pub fn order(men: &mut [Man], i: usize, dt: f32) -> Option<Order> {
    let a = &men[i].a;
    let party = a.party;
    if party == 0 {
        return None;
    }
    let slides = party == SLIDE && a.partied < SLIDES;
    if !matches!(a.mode, UP | LEAP) || a.throws >= 0.0 || a.shook > 0.6 || a.fits >= 0.0 {
        return None;
    }
    // (The ball first, unless it is part of it.)
    if party < JOINS && a.carries != 0 && !keeps(party) && !slides {
        return None;
    }
    let mut o = Order::default();
    let com = men[i].com;
    if party < JOINS {
        if a.partied >= lasts(party) {
            // (With the ball still in its hands: now it can go.)
            o.drops = a.carries != 0;
            return a.carries.ne(&0).then_some(o);
        }
        let speed = level(men[i].vel);
        if speed.length() > 2.4 && !matches!(party, SLIDE) && a.partied <= 0.0 {
            o.go = speed * 0.72;
            return Some(o);
        }
        let to = if slides { speed.normalize_or(v(a.ahead[0], 0.0, a.ahead[1])) } else { looks(men, i) };
        men[i].a.partied += dt;
        let t = men[i].a.partied;
        let mut q = pose(party, t);
        if t < 0.32 && !keeps(party) && party != SLIDE {
            // (The ball falls out from between them first.)
            q.hands = both(v(0.30, -0.10, 0.26), Shape::Wide);
        }
        wears(&mut o, q, to, com);
        (o.holds, o.protect) = (party == ROCK, party == ROCK);
        return Some(o);
    }
    men[i].a.partied += dt;
    let t = men[i].a.partied;
    if t < 0.0 {
        return None;
    }
    if party >= MOPES {
        // (A few steps, and then they stand there.)
        let mut q = pose(party, t);
        let speed = level(men[i].vel);
        let ahead = v(men[i].a.ahead[0], 0.0, men[i].a.ahead[1]);
        if speed.length() > 2.4 {
            q.hands = [None; 2];
        }
        wears(&mut o, q, ahead, com);
        o.go = if speed.length() > 1.0 { speed * 0.72 } else { Vec3::ZERO };
        return Some(o);
    }
    // Over to them, each to a place of their own round them.
    let k = men.iter().position(|m| (1..JOINS).contains(&m.a.party))?;
    let them = men[k].com;
    let from = level(com - them);
    let r = from.length();
    let way = from.normalize_or(Vec3::X);
    let side = v(-way.z, 0.0, way.x);
    // (No nearer than this, and slowly for the last of it: nobody wants to run them over.)
    let gap = r - ROUND;
    let into = libm::sqrtf(2.0 * 2.6 * gap.max(0.0)).min(5.2) - (-2.0 * gap).clamp(0.0, 2.0);
    // Round them, away from whoever is there already, and not between them and whoever they do it for.
    let mut round = 0.0;
    for m in men.iter().filter(|m| (JOINS..MOPES).contains(&m.a.party) && m.a.slot != men[i].a.slot) {
        let d = level(com - m.com);
        round += d.normalize_or_zero().dot(side) * (1.5 - d.length()).max(0.0) * 2.4;
    }
    let front = looks(men, k);
    if r < 5.0 && way.dot(front) > 0.55 {
        round -= side.dot(front).signum() * 1.6;
    }
    let round = round.clamp(-1.8, 1.8);
    if gap > 0.5 || gap < -0.4 || round.abs() > 0.5 {
        o.go = side * round - way * into;
        if r < 4.0 {
            o.face = -way;
        }
        return Some(o);
    }
    wears(&mut o, Pose { yaw: 0.0, go: [0.0; 2], ..pose(party - JOINS, t) }, -from.normalize_or(Vec3::X), com);
    Some(o)
}

/// Puts a pose on.
fn wears(o: &mut Order, q: Pose, to: Vec3, com: Vec3) {
    let face = Quat::from_axis_angle(Vec3::Y, q.yaw) * to;
    let right = v(-face.z, 0.0, face.x);
    o.face = face;
    o.go = face * q.go[0] + right * q.go[1];
    (o.low, o.turns, o.dips, o.lean) = (q.low, q.twist, q.dips, face * q.lean);
    o.look = q.look.map(|up| com + face * 3.0 + Vec3::Y * (0.6 + up));
    if q.leap > 0.0 {
        o.leap = Vec3::Y * q.leap;
    }
    o.party = Some(q);
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Everything there is belongs to somebody, nobody has only one thing they do, and it is the same again with the same dice.
    #[test]
    fn everybody_has_their_own() {
        for kind in 1..=COUNT {
            assert!(LIKES.iter().any(|l| l.iter().any(|x| x.0 == kind)), "nobody ever {}", NAMES[kind as usize]);
        }
        for n in 0..12 {
            assert!(LIKES[n as usize].len() > 1);
            let mut rng = Rng::stream(7, "party");
            let all: Vec<u32> = (0..200).map(|_| picks(n, &mut rng)).collect();
            assert!(LIKES[n as usize].iter().all(|x| all.contains(&x.0)));
        }
        for t in 0..4 {
            let same: Vec<u32> = (0..12).map(|k| nature(t, k as f32 / 12.0)).collect();
            assert!(same.iter().all(|k| crate::league::people::CHARACTERS[*k as usize].temper == t));
        }
    }
}
