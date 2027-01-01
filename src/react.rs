//! What everybody makes of a play once it is over. First of all whom it was good for, and how good ([`went`]): a first
//! down is not a touchdown, and nobody is glad of what the others have just done. Then who had a hand in it, and then
//! who they are ([`crate::league::people::CHARACTERS`]): each of the twelve has ways of their own to be glad and to be
//! sorry, and hardly ever does the same thing twice in a row. Most shrug off most plays. Done as in [`crate::party`],
//! which has the big ones for whoever has scored.

use crate::fingers::Shape;
use crate::mind::Order;
use crate::party::{self, Pose, from, wave};
use crate::play::{AWAY_CLEAN, FUMBLE, INCOMPLETE, INTERCEPTED, MATCH, Man, NO_TIME, OUT, Play, TACKLED};
use crate::seven::{FLAGGED, NEW_SET, RETURNED, SAFETY, STOPPED, TOUCHDOWN, YARD};
use crate::traits::Job;
use crate::{Athlete, LEAP, UP, kicks};
use glam::Vec3;
use russet_core::components::Rng;
use russet_core::muscle::level;

/// How good it was for whoever had the ball, from -1 (the worst there is) to 1 (they have scored). 0: neither.
pub fn went(p: &Play) -> f32 {
    if p.drill != MATCH {
        return match p.result { AWAY_CLEAN => 0.7, TACKLED if p.drill == crate::play::PASSING => 0.4, OUT if p.drill == crate::play::PASSING => 0.4, NO_TIME => 0.0, _ => -0.5 };
    }
    if p.over != 0 {
        let us = p.club.min(1) as usize;
        return (p.score[us] as f32 - p.score[1 - us] as f32).signum() * (p.score[0] != p.score[1]) as u32 as f32;
    }
    let y = p.gain / YARD;
    let good: f32 = match p.result {
        TOUCHDOWN => if p.tries != 0 { 0.8 } else { 1.0 },
        RETURNED | SAFETY => -1.0,
        INTERCEPTED => -0.9,
        FUMBLE if p.then_club != p.club => -0.85,
        kicks::GOOD => if p.tries != 0 { 0.25 } else { 0.6 },
        kicks::MISSED => -0.7,
        kicks::KEPT => 0.9,
        _ if p.how == kicks::BLOCKED => -0.9,
        _ if p.news == FLAGGED => if p.flag != 2 { -0.35 } else { 0.35 },
        _ if p.tries != 0 => -0.6,
        // (Kicked away: a long way back is good for the others.)
        kicks::RETURN | kicks::TOUCHBACK | kicks::ASTRAY => if p.result == kicks::ASTRAY { -0.4 } else { kicks::back(p).map_or(0.05, |b| (0.25 - b as f32 / 60.0).clamp(-0.6, 0.25)) },
        _ if p.news == STOPPED => -0.8,
        _ if p.news == NEW_SET => (0.32 + y / 45.0).min(0.75),
        INCOMPLETE => if p.down >= 3 { -0.45 } else { -0.22 },
        _ if y < -2.5 => -0.5,
        _ if y < 1.5 => if p.down >= 3 { -0.45 } else { -0.18 },
        _ if y >= 8.0 => 0.30,
        // (A little of what it takes, but the last try before the kick is over.)
        _ if p.down >= 3 => -0.45,
        _ => 0.06,
    };
    // Near the end of it everything counts for more, as long as it isn't decided.
    let apart = (p.score[0] as i32 - p.score[1] as i32).abs();
    let late = p.quarter >= 4 && p.left < 180.0;
    (good * if apart > 21 { 0.7 } else if late && apart <= 8 { 1.35 } else { 1.0 }).clamp(-1.0, 1.0)
}

/// The same for whoever plays on this side (0: with the ball).
pub fn for_side(p: &Play, team: u32) -> f32 {
    if team == 0 { went(p) } else { -went(p) }
}

/// What there is. [`Athlete::party`] is [`BASE`] and one of these.
pub const BASE: u32 = 300;
pub const FIRST: u32 = 0;
pub const WAGS: u32 = 1;
pub const WAVED_OFF: u32 = 2;
pub const BEATS: u32 = 3;
pub const BECKONS: u32 = 4;
pub const DRUMS: u32 = 5;
pub const NODDING: u32 = 6;
pub const CLAPS: u32 = 7;
pub const COME_ON: u32 = 8;
pub const PUMPS: u32 = 9;
pub const FLEXES: u32 = 10;
pub const ROARS: u32 = 11;
pub const HOPPING: u32 = 12;
pub const TO_SKY: u32 = 13;
pub const DUSTS: u32 = 14;
pub const LISTENS: u32 = 15;
pub const STANDS_TALL: u32 = 16;
pub const POINTS_AT: u32 = 17;
pub const SHRUGS: u32 = 18;
pub const HANDS_ON_HEAD: u32 = 19;
pub const SLAPS: u32 = 20;
pub const SHAKES_HEAD: u32 = 21;
pub const BENDS: u32 = 22;
pub const SINKS: u32 = 23;
pub const SWIPES: u32 = 24;
pub const HIS_HANDS: u32 = 25;
pub const STARES_UP: u32 = 26;
pub const BLAMES: u32 = 27;
pub const WALKS_OFF: u32 = 28;
pub const THROWS_UP: u32 = 29;
pub const SULKS: u32 = 30;
pub const HELMET: u32 = 31;
pub const COUNT: u32 = 32;
pub const NAMES: [&str; COUNT as usize] = [
    "FIRST DOWN", "NO, NO, NO", "WAVES IT OFF", "BEATS THEIR CHEST", "LOUDER", "DRUMS", "NODS", "CLAPS", "COME ON, NEXT ONE", "FIST PUMP", "FLEXES", "ROARS", "HOPS", "POINTS UP", "DUSTS OFF", "CAN'T HEAR YOU",
    "ARMS CROSSED", "POINTS AT A TEAMMATE", "SHRUGS", "HANDS ON THE HEAD", "SLAPS THEIR THIGHS", "SHAKES THEIR HEAD", "HANDS ON THE KNEES", "SINKS TO A KNEE", "SWIPES AT THE AIR", "LOOKS AT THEIR HANDS", "STARES AT THE BOARD", "POINTS AT WHOSE FAULT IT WAS", "WALKS OFF", "THROWS THEIR ARMS UP", "SULKS", "HAND ON THE HELMET",
];
/// Glad ones that are too much for a few yards.
const LOUD: [u32; 8] = [BEATS, BECKONS, DRUMS, FLEXES, ROARS, HOPPING, LISTENS, TO_SKY];

type Ways = &'static [(u32, f32)];
/// How each of the twelve is glad, and how they are sorry.
const GLAD: [Ways; 12] = [
    &[(NODDING, 4.0), (PUMPS, 2.0), (CLAPS, 2.0)],
    &[(CLAPS, 3.0), (NODDING, 3.0), (POINTS_AT, 1.5), (PUMPS, 1.0)],
    &[(DUSTS, 2.0), (STANDS_TALL, 2.0), (WAGS, 2.0), (POINTS_AT, 1.0), (NODDING, 1.0)],
    &[(WAGS, 4.0), (DUSTS, 2.0), (LISTENS, 2.0), (BECKONS, 1.5), (STANDS_TALL, 1.0)],
    &[(BEATS, 3.0), (ROARS, 2.0), (DRUMS, 2.0), (HOPPING, 2.0), (BECKONS, 2.0)],
    &[(COME_ON, 3.0), (POINTS_AT, 3.0), (CLAPS, 3.0)],
    &[(HOPPING, 2.5), (BEATS, 2.0), (TO_SKY, 2.0), (PUMPS, 2.0), (ROARS, 1.0)],
    &[(PUMPS, 3.0), (ROARS, 2.0), (BEATS, 2.0), (FLEXES, 2.0), (COME_ON, 1.0)],
    &[(BECKONS, 3.0), (LISTENS, 2.0), (DRUMS, 2.5), (WAGS, 1.0), (FLEXES, 1.0)],
    &[(STANDS_TALL, 3.0), (NODDING, 3.0), (PUMPS, 0.6)],
    &[(TO_SKY, 3.0), (CLAPS, 2.0), (NODDING, 2.0), (HANDS_ON_HEAD, 1.0)],
    &[(PUMPS, 3.0), (FLEXES, 2.0), (NODDING, 2.0), (COME_ON, 2.0)],
];
const SORRY: [Ways; 12] = [
    &[(SHAKES_HEAD, 3.0), (WALKS_OFF, 3.0), (BENDS, 1.0)],
    &[(COME_ON, 3.0), (WALKS_OFF, 2.0), (STARES_UP, 1.5), (SHAKES_HEAD, 1.0)],
    &[(SHRUGS, 3.0), (SHAKES_HEAD, 2.0), (STARES_UP, 2.0)],
    &[(BLAMES, 3.0), (SHRUGS, 2.0), (SULKS, 2.0), (THROWS_UP, 2.0)],
    &[(SWIPES, 3.0), (THROWS_UP, 2.0), (SLAPS, 2.0), (BLAMES, 1.0)],
    &[(COME_ON, 4.0), (CLAPS, 2.0), (NODDING, 1.0)],
    &[(HANDS_ON_HEAD, 3.0), (SINKS, 2.5), (THROWS_UP, 2.0), (SLAPS, 1.0)],
    &[(SWIPES, 3.0), (SLAPS, 3.0), (STARES_UP, 1.0), (COME_ON, 1.0)],
    &[(HANDS_ON_HEAD, 2.5), (SHRUGS, 2.5), (THROWS_UP, 2.0), (SINKS, 1.5)],
    &[(WALKS_OFF, 3.0), (SULKS, 2.0), (STARES_UP, 2.0)],
    &[(HANDS_ON_HEAD, 3.0), (HELMET, 3.0), (BENDS, 2.0), (SHAKES_HEAD, 2.0)],
    &[(SLAPS, 2.0), (COME_ON, 2.0), (BENDS, 1.0), (SWIPES, 1.0), (SHAKES_HEAD, 1.0)],
];
/// How much of what goes on in them shows, next to the others.
const SHOWS: [f32; 12] = [0.5, 0.7, 0.9, 1.2, 1.4, 0.9, 1.4, 1.2, 1.4, 0.45, 1.1, 0.9];

/// How long each takes (s).
pub fn lasts(kind: u32) -> f32 {
    match kind {
        SWIPES => 1.5,
        FIRST | SLAPS | THROWS_UP | CLAPS | PUMPS => 1.9,
        SINKS | STANDS_TALL | BECKONS | SULKS => 3.0,
        _ => 2.4,
    }
}

/// What somebody had to do with it.
#[derive(Clone, Copy, PartialEq, Debug)]
enum Part {
    /// It was them.
    Did,
    /// It was done to them.
    Was,
    Near,
    Far,
}

fn picks(ways: &[(u32, f32)], rng: &mut Rng) -> u32 {
    let mut u = rng.f32() * ways.iter().map(|x| x.1).sum::<f32>();
    ways.iter().find(|x| { u -= x.1; u <= 0.0 }).unwrap_or(&ways[0]).0
}

/// What somebody like that does about something this good for them.
fn chooses(a: &Athlete, p: &Play, good: f32, part: Part, rng: &mut Rng) -> u32 {
    let n = (a.nature % party::JUST) as usize % 12;
    let mut ways = if good > 0.0 { GLAD[n] } else { SORRY[n] }.to_vec();
    if good > 0.0 {
        if good < 0.45 && part != Part::Did || good < 0.25 {
            ways.retain(|w| !LOUD.contains(&w.0));
        }
        if a.team == 0 {
            ways.retain(|w| w.0 != WAGS);
        }
        // (Only what goes with it: a finger up the field for a new set of downs, hands across for a ball on the grass.)
        if a.team == 0 && p.news == NEW_SET && p.drill == MATCH && part == Part::Did {
            ways.push((FIRST, 5.0));
        }
        if a.team != 0 && p.result == INCOMPLETE {
            ways.push((WAVED_OFF, if part == Part::Did { 6.0 } else { 2.5 }));
        }
        if ways.is_empty() {
            ways.extend([(CLAPS, 2.0), (NODDING, 1.0)]);
        }
    } else {
        if part == Part::Did && p.result == INCOMPLETE && a.job != Job::Passer as u32 {
            ways.push((HIS_HANDS, 4.0));
        }
        // (It takes more than a few yards to bring somebody to their knees.)
        if good > -0.5 {
            ways.retain(|w| !matches!(w.0, SINKS | THROWS_UP | BLAMES));
        } else {
            ways.iter_mut().filter(|w| matches!(w.0, SINKS | HANDS_ON_HEAD)).for_each(|w| w.1 *= 1.6);
        }
        if ways.is_empty() {
            ways.push((SHAKES_HEAD, 1.0));
        }
    }
    let kind = picks(&ways, rng);
    // (Not what they did last time.)
    if kind + 1 == a.reacted { picks(&ways, rng) } else { kind }
}

/// The play is over and what it means is known: who shows it, and how. Whoever is in the middle of something for a
/// touchdown stays at that.
pub fn begins(men: &mut [Man], p: &Play, rng: &Rng) {
    // (Dice of its own: nothing else falls differently for it.)
    let mut rng = Rng::stream(rng.0, "react");
    let g = went(p);
    let near = |to: Vec3, team: u32, most: f32, men: &[Man]| (0..men.len()).filter(|k| men[*k].a.team == team && level(men[*k].com - to).length() < most).min_by(|a, b| level(men[*a].com - to).length().total_cmp(&level(men[*b].com - to).length()));
    // Where it ended, and who did it: whoever has the ball, and whoever has them; or whoever it was meant for.
    let has = men.iter().position(|m| m.a.carries != 0);
    let ball = has.map(|k| men[k].com).unwrap_or_else(|| Vec3::new(p.start + p.gain, 0.0, 0.0));
    let mut did: Vec<usize> = has.into_iter().collect();
    if let Some(k) = has {
        let foe = men.iter().position(|m| m.is(men[k].a.foe) && m.a.team != men[k].a.team).or_else(|| near(ball, 1 - men[k].a.team.min(1), 1.8, men));
        did.extend(foe);
    }
    if p.result == INCOMPLETE {
        let to = men.iter().find(|m| m.a.team == 0 && m.a.slot == 0).map_or(crate::NOBODY, |m| m.a.target);
        let meant = men.iter().position(|m| m.is(to));
        if let Some(k) = meant {
            did.push(k);
            did.extend(near(men[k].com, 1, 2.2, men));
        }
    }
    // (Whoever threw it had a hand in it, too.)
    if crate::play::passes(p) && p.given == 0 {
        did.extend(men.iter().position(|m| m.a.team == 0 && m.a.slot == 0));
    }
    for i in 0..men.len() {
        if men[i].a.party != 0 {
            continue;
        }
        let a = &men[i].a;
        let good = if a.team == 0 { g } else { -g };
        let far = level(men[i].com - ball).length();
        let part = if did.contains(&i) { Part::Did } else if far < 7.0 { Part::Near } else { Part::Far };
        let part = if part == Part::Did && good < 0.0 && a.team != 0 { Part::Was } else { part };
        let much = good.abs() * match part { Part::Did | Part::Was => 1.9, Part::Near => 1.05, Part::Far => 0.75 } * SHOWS[(a.nature % party::JUST) as usize % 12];
        // (The same number of dice for everybody.)
        let (u, late) = (rng.f32(), rng.f32());
        let kind = chooses(a, p, good, part, &mut rng);
        let a = &mut men[i].a;
        if u < much.min(0.96) && good.abs() > 0.1 {
            (a.party, a.partied, a.reacted) = (BASE + kind, -(0.15 + if part == Part::Did { 0.35 } else { 0.9 } * late), kind + 1);
        }
    }
}

const fn v(x: f32, y: f32, z: f32) -> Vec3 {
    Vec3::new(x, y, z)
}
fn both(at: Vec3, s: Shape) -> [Option<(Vec3, Shape)>; 2] {
    [Some((at, s)); 2]
}

/// What `kind` looks like after `t` seconds; `left`: whether it is done with the left where one hand does it.
pub fn pose(kind: u32, t: f32, left: bool) -> Pose {
    let o = Pose::default();
    let hang = v(0.05, -0.44, 0.06);
    let hip = Some((v(0.05, -0.40, 0.10), Shape::Fist));
    let one = |a: Option<(Vec3, Shape)>, b: Option<(Vec3, Shape)>| if left { [a, b] } else { [b, a] };
    match kind {
        FIRST => {
            // Up to the chest, out along the arm, and it stays there for a moment.
            let out = from(t, 0.25, 0.42) * (1.0 - from(t, 1.45, 1.85));
            Pose { hands: one(Some((v(0.20, 0.16, -0.02).lerp(v(0.56, 0.05, 0.02), out), Shape::Point)), Some((v(0.10, -0.32, 0.12), Shape::Fist))), low: 0.10 + 0.14 * out, lean: 0.10 * out, twist: if left { -0.30 } else { 0.30 } * out, ..o }
        }
        WAGS => Pose { hands: one(Some((v(0.32, 0.18, 0.06 + 0.10 * wave(t * 1.9)), Shape::Point)), hip), aside: 0.8 * wave(t * 0.95), look: Some(0.0), ..o },
        WAVED_OFF => {
            // Both arms across each other, low, and wide again.
            let z = 0.5 + 0.5 * wave(t * 1.35 - 0.25);
            Pose { hands: both(v(0.28, -0.24 + 0.06 * z, -0.16 + 0.60 * z), Shape::Flat), low: 0.14, lean: 0.06, look: Some(0.2), ..o }
        }
        BEATS => {
            // One fist after the other.
            let hit = |k: f32| 0.5 + 0.5 * wave(t * 1.7 + k);
            Pose { hands: [Some((v(0.17 + 0.17 * hit(0.0), -0.12, -0.10), Shape::Fist)), Some((v(0.17 + 0.17 * hit(0.5), -0.12, -0.10), Shape::Fist))], low: 0.12, lean: -0.12, look: Some(1.2), ..o }
        }
        BECKONS => {
            // Palms up, higher and higher: let's hear it.
            let u = 0.5 + 0.5 * wave(t * 1.05 - 0.25);
            Pose { hands: both(v(0.24, -0.26 + 0.52 * u, 0.32), Shape::Wide), low: 0.10 - 0.05 * u, lean: -0.05, yaw: 0.5 * wave(t * 0.22), look: Some(1.8), ..o }
        }
        DRUMS => {
            let hit = |k: f32| 0.13 * wave(t * 2.7 + k);
            Pose { hands: [Some((v(0.36, -0.10 + hit(0.0), 0.04), Shape::Close)), Some((v(0.36, -0.10 + hit(0.5), 0.04), Shape::Close))], low: 0.24, twist: 0.20 * wave(t * 1.35), look: Some(-0.6 + 0.3 * wave(t * 2.7)), ..o }
        }
        NODDING => Pose { hands: [hip, hip], look: Some(-0.25 + 0.45 * wave(t * 1.1)), low: 0.04, ..o },
        CLAPS => party::pose(party::CLAP, t),
        COME_ON if t < 1.35 => Pose { lean: 0.08, ..party::pose(party::CLAP, t) },
        COME_ON => {
            let out = from(t, 1.35, 1.6) * (1.0 - from(t, 2.1, 2.4));
            Pose { hands: one(Some((hang.lerp(v(0.48, 0.10, 0.10), out), Shape::Point)), Some((v(0.10, -0.32, 0.12), Shape::Fist))), lean: 0.06, ..o }
        }
        PUMPS => party::pose(party::PUMP, t),
        FLEXES => party::pose(party::FLEX, t),
        ROARS => party::pose(party::ROAR, t),
        HOPPING => party::pose(party::HOPS, t),
        TO_SKY => party::pose(party::SKY, t),
        DUSTS => party::pose(party::DUST, t),
        LISTENS => party::pose(party::EAR, t * 1.3),
        STANDS_TALL => party::pose(party::CROSSED, t),
        POINTS_AT => {
            let nod = wave(t * 1.6);
            Pose { hands: one(Some((v(0.50, 0.07 + 0.05 * nod, 0.02), Shape::Point)), Some((v(0.10, -0.32, 0.12), Shape::Fist))), look: Some(0.15 * nod), ..o }
        }
        SHRUGS => {
            let up = from(t, 0.1, 0.45) * (1.0 - from(t, 1.7, 2.2));
            Pose { hands: both(hang.lerp(v(0.22, -0.12, 0.40), up), Shape::Wide), aside: 0.9 * wave(t * 0.6), look: Some(0.2 * up), ..o }
        }
        HANDS_ON_HEAD => Pose { hands: both(v(0.05, 0.26, -0.04), Shape::Flat), yaw: 0.35 * wave(t * 0.3), look: Some(0.8 - 2.4 * from(t, 1.0, 1.6)), lean: 0.05, ..o },
        SLAPS => {
            // Up, and down on both thighs with it, twice.
            let u = t % 0.85;
            let down = from(u, 0.25, 0.40) * (1.0 - from(u, 0.62, 0.85));
            Pose { hands: both(v(0.26, -0.08, 0.20).lerp(v(0.12, -0.46, 0.05), down), Shape::Flat), low: 0.08 + 0.16 * down, dips: 0.18 * down, look: Some(-1.6), aside: 0.4 * wave(t * 0.8), ..o }
        }
        SHAKES_HEAD => Pose { hands: [hip, hip], aside: 1.1 * wave(t * 0.95), look: Some(-0.9), ..o },
        BENDS => Pose { hands: both(v(0.28, -0.46, 0.02), Shape::Flat), dips: 0.44, low: 0.30, aside: 0.5 * wave(t * 0.5), look: Some(-1.6), ..o },
        SINKS => Pose { hands: one(Some((v(0.20, 0.20, 0.02), Shape::Flat)), Some((v(0.26, -0.34, -0.04), Shape::Flat))), kneels: (0.2..2.5).contains(&t), lean: 0.12, look: Some(-2.4), ..o },
        SWIPES => {
            // An arm down through the air, and round with it.
            let u = from(t, 0.25, 0.45);
            let back = from(t, 1.0, 1.4);
            Pose { hands: one(Some((v(0.10, 0.34, 0.20).lerp(v(0.32, -0.30, -0.08), u).lerp(hang, back), Shape::Fist)), Some((v(0.06, -0.30, 0.22), Shape::Fist))), twist: if left { 1.0 } else { -1.0 } * (0.35 * u - 0.20) * (1.0 - back), low: 0.18 * u * (1.0 - back), lean: 0.14 * u * (1.0 - back), look: Some(-1.4 * u), ..o }
        }
        HIS_HANDS => {
            // Both of them held out: what was that? And let go.
            let on = from(t, 0.1, 0.5) * (1.0 - from(t, 1.6, 1.9));
            Pose { hands: both(hang.lerp(v(0.34, -0.10, -0.06), on), Shape::Wide), look: Some(-1.9 * on - 0.4), aside: 0.7 * wave(t * 1.0) * (1.0 - on), low: 0.06, ..o }
        }
        STARES_UP => Pose { hands: [hip, hip], look: Some(2.0 - 2.6 * from(t, 1.7, 2.1)), aside: 0.6, ..o },
        BLAMES => {
            let jab = 0.5 + 0.5 * wave(t * 2.2);
            Pose { hands: one(Some((v(0.36 + 0.16 * jab, 0.05, 0.02), Shape::Point)), Some((v(0.18, -0.16, 0.38), Shape::Wide))), lean: 0.10 + 0.05 * jab, low: 0.08, ..o }
        }
        WALKS_OFF => Pose { go: [1.25 * from(t, 0.1, 0.6), 0.0], yaw: 0.0, look: Some(-1.7), ..o },
        THROWS_UP => {
            let up = from(t, 0.05, 0.30) * (1.0 - from(t, 0.95, 1.35));
            Pose { hands: both(hang.lerp(v(0.12, 0.34, 0.34), up), Shape::Wide), look: Some(0.8 * up - 0.8 * (1.0 - up)), yaw: 0.4 * from(t, 0.9, 1.6), ..o }
        }
        SULKS => Pose { look: Some(-1.4), aside: -0.5, ..party::pose(party::CROSSED, t) },
        _ => {
            // A hand on top of the helmet, the other on the hip.
            Pose { hands: one(Some((v(0.06, 0.28, -0.04), Shape::Flat)), hip), aside: 0.5 * wave(t * 0.5), look: Some(-1.0), ..o }
        }
    }
}

/// Which way somebody turns for it.
fn faces(men: &[Man], i: usize, kind: u32) -> Vec3 {
    let m = &men[i];
    let ahead = v(m.a.ahead[0], 0.0, m.a.ahead[1]);
    let mate = |f: &dyn Fn(&Man) -> bool| men.iter().enumerate().filter(|(k, x)| *k != i && x.a.team == m.a.team && f(x)).map(|(_, x)| level(x.com - m.com)).min_by(|a, b| a.length().total_cmp(&b.length()));
    match kind {
        FIRST => Vec3::X,
        BECKONS | LISTENS => v(0.0, 0.0, 1.0),
        POINTS_AT | BLAMES | COME_ON => mate(&|_| true).unwrap_or(ahead),
        ROARS | FLEXES | BEATS | WAGS | STANDS_TALL => (ahead + v(0.0, 0.0, 0.8)).normalize_or(ahead),
        WALKS_OFF => (v(-m.com.x * 0.02, 0.0, 0.0) - ahead).normalize_or(-ahead),
        _ => ahead,
    }.normalize_or(Vec3::X)
}

/// What somebody does about it just now. `None`: nothing, and they are as they always are after a play.
pub fn order(men: &mut [Man], i: usize, dt: f32) -> Option<Order> {
    let kind = men[i].a.party.checked_sub(BASE)?;
    let a = &men[i].a;
    if !matches!(a.mode, UP | LEAP) || a.throws >= 0.0 || a.shook > 0.5 || a.fits >= 0.0 || a.carries != 0 || a.shove > 0.0 || a.partied >= lasts(kind) {
        return None;
    }
    // (Whoever is angry enough goes for whom they are angry at, as long as that one is near.)
    if a.heat > crate::temper::ENOUGH && a.shoves < 3 && men.iter().any(|x| x.is(a.foe) && level(x.com - men[i].com).length() < 6.0) {
        return None;
    }
    // (Whoever gets up right beside them needs the room.)
    if a.partied <= 0.0 && men.iter().enumerate().any(|(k, x)| k != i && !matches!(x.a.mode, UP | LEAP) && level(x.com - men[i].com).length() < 0.85) {
        return None;
    }
    men[i].a.partied += dt;
    let t = men[i].a.partied;
    if t < 0.0 {
        return None;
    }
    let speed = level(men[i].vel);
    if t < 0.1 && speed.length() > 1.6 {
        // (Out of a run it takes a few steps to stop.)
        men[i].a.partied -= dt;
        return Some(Order { go: speed * 0.72, ..Default::default() });
    }
    let left = men[i].a.slot & 1 == 1;
    let to = faces(men, i, kind);
    let mut o = Order::default();
    party::wears(&mut o, pose(kind, t, left), to, men[i].com);
    Some(o)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Whom a play was good for: whoever scores is glad, and those they scored on are not, whatever way it came about.
    #[test]
    fn nobody_is_glad_of_what_the_others_did() {
        let p = Play { drill: MATCH, down: 1, first: 0.0, line: -8.0, start: -8.0, quarter: 1, left: 300.0, ..Default::default() };
        let of = |result: u32, gain: f32, news: u32| went(&Play { result, gain: gain * YARD, news, ..p });
        assert!(of(TOUCHDOWN, 20.0, 0) == 1.0 && for_side(&Play { result: TOUCHDOWN, ..p }, 1) == -1.0);
        assert!(of(RETURNED, 0.0, 0) == -1.0 && of(INTERCEPTED, 0.0, 0) < -0.8 && of(SAFETY, -5.0, 0) == -1.0);
        assert!(of(TACKLED, 12.0, NEW_SET) > 0.5 && of(TACKLED, 3.0, 0).abs() < 0.1 && of(TACKLED, -5.0, 0) < -0.4);
        assert!(of(INCOMPLETE, 0.0, 0) < 0.0 && of(TACKLED, 2.0, STOPPED) < -0.7);
        assert!(of(kicks::GOOD, 0.0, 0) > 0.5 && of(kicks::MISSED, 0.0, 0) < -0.5);
        let won = Play { over: 1, club: 1, score: [7, 21], ..p };
        assert!(for_side(&won, 0) == 1.0 && for_side(&won, 1) == -1.0);
        assert!(went(&Play { over: 1, score: [14, 14], ..p }) == 0.0);
    }

    /// Everything there is belongs to somebody; a few yards bring nobody to their knees and nobody to the crowd.
    #[test]
    fn everybody_has_ways_of_their_own() {
        for kind in 0..COUNT {
            let own = matches!(kind, FIRST | WAVED_OFF | HIS_HANDS);
            assert!(own || GLAD.iter().chain(&SORRY).any(|l| l.iter().any(|x| x.0 == kind)), "nobody ever {}", NAMES[kind as usize]);
            for t in 0..40 {
                let q = pose(kind, t as f32 * 0.1, t % 2 == 0);
                assert!(q.hands.iter().flatten().all(|h| h.0.length() < 0.85), "{}", NAMES[kind as usize]);
            }
        }
        let p = Play { drill: MATCH, result: TACKLED, down: 1, ..Default::default() };
        let mut rng = Rng::stream(3, "react");
        for n in 0..12 {
            let a = Athlete { nature: n, team: 1, ..Default::default() };
            let all = |good: f32, rng: &mut Rng| (0..300).map(|_| chooses(&a, &p, good, Part::Near, rng)).collect::<std::collections::HashSet<_>>();
            assert!(all(0.2, &mut rng).iter().all(|k| !LOUD.contains(k)));
            assert!(all(-0.2, &mut rng).iter().all(|k| !matches!(*k, SINKS | BLAMES | THROWS_UP)));
            assert!(all(0.9, &mut rng).len() >= 3 && all(-0.9, &mut rng).len() >= 3, "{n} only knows one thing");
        }
    }
}
