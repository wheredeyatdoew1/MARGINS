//! Kicks: off to begin with, away on the fourth down, and between the posts.
//!
//! A kick is a leg that swings and a foot that meets the ball; what the ball does then is up to how fast the foot was, how
//! well it met it, and which way it went. How much leg there is wanders like every other trait, so the same kick is easy
//! on one play and out of reach on the next. Whoever is at the ball, a hand of theirs in its way stops it, a post sends it
//! back, and one nobody gets hold of rolls on.
//!
//! Those who kick are team 0 and go towards +x, as whoever has the ball always does; those who bring it back are team 1.

use crate::{bring, cast};
use crate::body::{G, PELVIS, top_speed};
use crate::flight::{self, Ball, DROPPED, LOOSE, PLACED, THROWN};
use crate::grip::{self, Held, ON_PLAYER, id};
use crate::mind::{self, Order};
use crate::play::{FUMBLES, LIVE, Man, OVER, Pig, Play, SET, SWATS, TACKLED, WIDE};
use crate::seven::{self, BACKER, COVERS, END, FROM, GOAL as LINE, Place, RETURNED, RUNNER, RUSHERS, SAFETY, TOUCHDOWN, YARD};
use crate::wear::{HOLDS as BACKS, KICKS, LEADS, PUNTS as PUNTED, SAM};
use crate::traits::{AGILITY, AWARENESS, HANDS, Job, KICK_ACCURACY, KICK_POWER, RUSH, Row, SPEED};
use crate::{A, Athlete, DOWN, JUMP, NOBODY, Pad, RB, SNAP, UP, eleven, low, moves};
use glam::{Quat, Vec3};
use russet_core::components::{Rng, Transform, Velocity};
use russet_core::muscle::level;
use russet_core::rigid::Collider;
use russet_core::turn::Turn;
use russet_ecs::World;

// What kind of kick a play is ([`Play::kick`]; 0: none).
pub const PUNT: u32 = 1;
pub const GOAL: u32 = 2;
pub const OFF: u32 = 3;
pub const ONSIDE: u32 = 4;

// More ways for a play to end (after those in `seven`).
pub const GOOD: u32 = 11;
pub const MISSED: u32 = 12;
/// The others have it, where it ended.
pub const RETURN: u32 = 13;
pub const TOUCHBACK: u32 = 14;
/// Those who kicked it have it again.
pub const KEPT: u32 = 15;
/// Kicked off over a sideline.
pub const ASTRAY: u32 = 16;

// What else there is to say about one ([`Play::how`]).
pub const DEAD_THERE: u32 = 1;
pub const FAIR: u32 = 2;
pub const BLOCKED: u32 = 3;
pub const POST: u32 = 4;
pub const SHORT: u32 = 5;
pub const WIDE_OF_IT: u32 = 6;

/// Where they kick off from, and after a safety.
pub(crate) const KICKS_FROM: f32 = -15.0 * YARD;
const FREE_FROM: f32 = -30.0 * YARD;
/// Where a try is kicked from, and where one that is run or thrown begins.
const TRY_AT: f32 = LINE - 15.0 * YARD;
const TWO_AT: f32 = LINE - 2.0 * YARD;
/// How far behind the line the ball is put down for a kick at the posts, and where somebody stands who punts (m).
const HOLDS: f32 = 6.9;
const PUNTS: f32 = 12.4;
/// The posts: where, how far each is from the middle, and the bar between them.
pub const POSTS: f32 = END + 0.4;
pub const APART: f32 = 2.77;
pub const BAR: f32 = 3.12;
/// How high its middle is while it stands on the ground (m).
const STANDS: f32 = grip::BALL_LONG + grip::BALL_WIDE + 0.003;
/// Seconds from the leg going back to the foot at the ball: off the ground, and dropped out of the hands.
const SWING: f32 = 0.27;
const DROP: f32 = 0.42;
/// All a leg has in it takes so long to load (s).
const LOADS: f32 = 0.95;
/// Somebody who doesn't kick at all has so long (s), at the posts and elsewhere; then the kicker does it alone ([`ALONE`]).
const WAITS: [f32; 2] = [2.6, 12.0];
const ALONE: u32 = 2;
/// Less than this in the leg of a person is a duff: it goes, but hardly anywhere.
const DUFF: f32 = 0.34;

/// Whether it is one at the start of a drive.
pub fn off(p: &Play) -> bool {
    matches!(p.kick, OFF | ONSIDE)
}

// ---- What is called.

/// How many calls there are now, and which one it is: the plays, then a punt and the posts; on a try only the posts come
/// after them; and two ways to kick off.
pub fn calls(p: &Play) -> u32 {
    let n = crate::books::many(p);
    if p.then_kick != 0 { 2 } else if p.tries != 0 { n + 1 } else { n + 2 }
}

pub fn call(p: &Play) -> u32 {
    let n = crate::books::many(p);
    match p.kick {
        OFF => 0,
        ONSIDE => 1,
        PUNT => n,
        GOAL => if p.tries != 0 { n } else { n + 1 },
        _ => crate::books::place(p),
    }
}

/// Which call this kick is, of those there are from the field.
pub fn number(p: &Play, kick: u32) -> u32 {
    crate::books::many(p) + (kick == GOAL && p.tries == 0) as u32
}

/// The kick that was decided on is only what the coach would do: they stand there as for any other play.
pub fn hints(p: &mut Play) {
    p.hint = std::mem::take(&mut p.kick);
    if p.tries != 0 {
        p.line = TWO_AT;
    }
    p.start = p.line;
}

/// Another call, while they stand there. True: it is a matter of who is on the field, so they line up anew.
pub fn another(p: &mut Play, by: i32) -> bool {
    let (now, all) = (call(p), calls(p));
    let next = (now as i32 + by).rem_euclid(all as i32) as u32;
    let plays = if p.tries != 0 { all - 1 } else { all - 2 };
    if p.then_kick == 0 && now < plays && next < plays {
        return false;
    }
    if next == now {
        // (They stand there for it already.)
        return true;
    }
    p.wants = next + 1;
    true
}

pub fn name(p: &Play) -> &'static str {
    match p.kick {
        PUNT => "PUNT",
        GOAL => if p.tries != 0 { "EXTRA POINT" } else { "FIELD GOAL" },
        OFF => "KICK DEEP",
        _ => "ONSIDE KICK",
    }
}

/// From the ball to the posts, as people count it (yards).
pub fn yards(p: &Play) -> i32 {
    ((END - (p.line - HOLDS)) / YARD).round() as i32
}

/// How good a foot is (power, accuracy), of what somebody is like.
pub fn foot(r: &Row) -> f32 {
    0.5 * (r[KICK_POWER] + r[KICK_ACCURACY])
}

/// How fast a ball leaves a foot (m/s) with so much of its power (0 to 99) and so much of the leg in it.
fn pace(kick: u32, power: f32, load: f32) -> f32 {
    let k = power / 99.0;
    let all = match kick {
        PUNT => 14.6 + 11.4 * k,
        ONSIDE => return 8.6 + 5.6 * load.min(1.0),
        OFF => 14.4 + 11.6 * k,
        _ => 14.6 + 11.4 * k,
    } * if load < DUFF { 0.52 + 0.48 * (load / DUFF).max(0.0) } else { 1.0 };
    all * if load > 1.0 { 1.0 + 0.24 * (load - 1.0) } else { 0.48 + 0.52 * load }
}

/// How steep it goes up (rad).
fn loft(kick: u32) -> f32 {
    match kick {
        PUNT => 0.985,
        OFF => 0.76,
        ONSIDE => 0.20,
        _ => 0.67,
    }
}

/// The same for what was called: a low one that bounces, or one that is a long time up there.
fn rises(p: &Play) -> f32 {
    match (p.kick, p.unit[0]) { (OFF, bring::SQUIB) => 0.40, (OFF, bring::SKY) => 0.99, (k, _) => loft(k) }
}

/// How high one that leaves the ground with `v` at `up` is after `far`, level.
fn high(v: f32, up: f32, far: f32) -> f32 {
    let (sn, cs) = libm::sincosf(up);
    let t = far / (v * cs).max(0.1);
    STANDS + v * sn * t - 0.5 * G * t * t
}

/// How far one goes that leaves from `from` over the ground, until it is on it.
fn range(v: f32, up: f32, from: f32) -> f32 {
    let (sn, cs) = libm::sincosf(up);
    let rise = v * sn / G;
    v * cs * (rise + (rise * rise + 2.0 * from.max(0.0) / G).sqrt())
}

/// The longest one between the posts there is in a leg (yards).
pub fn longest(power: f32) -> i32 {
    (18..75).take_while(|y| high(pace(GOAL, power, 1.0), loft(GOAL), *y as f32 * YARD) > BAR + 0.25).last().unwrap_or(17)
}

/// By how much a foot is off (rad, at the most) with nothing to bother it.
fn off_by(accuracy: f32) -> f32 {
    0.046 + 0.40 * (1.0 - accuracy / 99.0)
}

/// How likely one from so far away is good.
pub fn chance(power: f32, accuracy: f32, yards: i32) -> f32 {
    if yards > longest(power) + 1 {
        return 0.0;
    }
    let near = (APART / (yards as f32 * YARD) / (1.18 * off_by(accuracy))).min(1.0);
    let leg = ((longest(power) + 1 - yards) as f32 / 4.0).clamp(0.35, 1.0);
    0.985 * (1.0 - (1.0 - near) * (1.0 - near)) * leg
}

/// Where a game stands, for whoever has to make up their mind about a kick.
#[derive(Debug, Clone, Copy)]
pub struct Stands {
    /// Their best foot: how far, how true.
    pub leg: [f32; 2],
    /// Yards from their own goal line.
    pub at: i32,
    pub down: u32,
    pub togo: i32,
    pub quarter: u32,
    pub left: f32,
    /// How far behind they are.
    pub behind: i32,
}

/// From the ball to the posts, for a line so far from their own goal line (yards).
pub fn from_there(at: i32) -> i32 {
    110 - at + (HOLDS / YARD).round() as i32
}

/// What the computer's club does on a fourth down (or before a half ends): 0: goes for it. `u`: a die, 0 to 1; `bold`:
/// how much whoever decides likes to go for it (0.5: like anybody).
pub fn fourth(s: &Stands, u: f32, bold: f32) -> u32 {
    let u = u * (1.6 - 1.2 * bold);
    // (The boldest go for it with two or three to go.)
    let few = 1 + (bold > 0.62) as i32 + (bold > 0.85) as i32;
    let good = chance(s.leg[0], s.leg[1], from_there(s.at));
    let ends = s.left < 9.0 && (s.quarter == 2 || s.quarter == 4 && (0..=3).contains(&s.behind));
    if ends && good > 0.12 {
        return GOAL;
    }
    if s.down < 4 {
        return 0;
    }
    if s.quarter == 4 && s.left < 150.0 && s.behind > 0 {
        // (Three don't help any more, or there won't be another time.)
        return if s.behind <= 3 && good > 0.35 { GOAL } else if s.left > 110.0 && s.at < 40 && s.togo > 8 { PUNT } else { 0 };
    }
    if good > 0.46 {
        return if s.togo <= few && u < 0.28 || s.at >= 98 && u < 0.4 { 0 } else { GOAL };
    }
    if s.at >= 58 {
        // Too far for the posts, too near for a punt.
        return if s.togo <= 4 || u < 0.35 { 0 } else { PUNT };
    }
    if s.togo <= few && s.at > 42 && u < 0.35 { 0 } else { PUNT }
}

/// Whether they go for two, so far ahead after the touchdown; some like to, whatever the score (`want`, 0 to 1; `u`: a die).
pub fn two(quarter: u32, lead: i32, u: f32, want: f32) -> bool {
    u < 0.30 * (want - 0.25).max(0.0) || quarter == 4 && matches!(lead, -10 | -5 | -2 | 1 | 5) || quarter == 3 && matches!(lead, -2 | 5)
}

/// Whether they kick it short, so far behind; or because nobody expects it.
pub fn short(quarter: u32, left: f32, behind: i32, u: f32, want: f32) -> bool {
    u < 0.12 * (want - 0.3).max(0.0) || quarter == 4 && (1..=16).contains(&behind) && left < if behind > 8 { 240.0 } else { 130.0 }
}

/// How often they only look as if they would punt.
pub fn fakes(l: &cast::Likes) -> f32 {
    0.16 * (l[cast::FAKE] - 0.2).max(0.0)
}

fn behind(p: &Play) -> i32 {
    let us = p.club.min(1) as usize;
    p.score[1 - us] as i32 - p.score[us] as i32
}

/// What the next play is: a kick or not, and where from. What a person has asked for goes first.
pub fn decide(p: &mut Play, rng: &mut Rng) {
    let asked = std::mem::take(&mut p.wants);
    let n = crate::books::many(p);
    (p.kick, p.tries) = (0, p.then_try);
    let own = &mut Rng::stream(((p.seed as u64) << 20) ^ ((p.count as u64) << 4), "calls");
    let _ = rng;
    if p.then_kick != 0 {
        let behind = behind(p);
        let short = p.line > FREE_FROM + 1.0 && short(p.quarter, p.left, behind, own.f32(), p.likes(p.club)[cast::ONSIDE]);
        p.kick = if asked == 2 || asked == 0 && short { ONSIDE } else { OFF };
        return;
    }
    if p.tries != 0 {
        let kicks = if asked > 0 { asked == n + 1 } else { !two(p.quarter, -behind(p), own.f32(), p.likes(p.club)[cast::TWO]) };
        (p.line, p.first) = (if kicks { TRY_AT } else { TWO_AT }, LINE);
        p.kick = if kicks { GOAL } else { 0 };
    } else if asked > n {
        p.kick = if asked == n + 1 { PUNT } else { GOAL };
    } else if asked == 0 {
        let at = Stands { leg: p.legs[p.club.min(1) as usize], at: (p.line / YARD).round() as i32 + 50, down: p.down, togo: ((p.first - p.line) / YARD).ceil() as i32, quarter: p.quarter, left: p.left, behind: behind(p) };
        let l = p.likes(p.club);
        p.kick = fourth(&at, own.f32(), l[cast::HEAD_BOLD]);
        // (A punt that never was one: they stay on the field.)
        if p.kick == PUNT && at.togo <= 6 && at.at > 30 && own.f32() < fakes(&l) {
            p.kick = 0;
        }
    }
    p.start = p.line;
}

/// Which play was asked for by number, if one was.
pub fn wanted(p: &Play) -> Option<u32> {
    let n = crate::books::many(p);
    (p.then_kick == 0 && (1..=n).contains(&p.wants)).then(|| p.wants - 1)
}

/// The next play is a kick off by `club`.
pub(crate) fn next(p: &mut Play, club: u32, from: f32) {
    seven::series(p, club, from);
    (p.then_kick, p.then_try) = (OFF, 0);
}

/// The next play is the try of `club` after a touchdown.
pub(crate) fn tries(p: &mut Play, club: u32) {
    seven::series(p, club, TRY_AT);
    (p.then_kick, p.then_try, p.then_first) = (0, 1, LINE);
}

// ---- What it comes to.

/// Points and whose ball it is next, after a kick, a try or a touchdown; false: that is not what it was. (The rest is
/// [`seven::whistle`]'s.)
pub fn settle(p: &mut Play, at: f32) -> bool {
    let (us, them) = (p.club.min(1), 1 - p.club.min(1));
    if p.tries != 0 {
        match p.result {
            GOOD => p.score[us as usize] += 1,
            TOUCHDOWN => p.score[us as usize] += 2,
            RETURNED => p.score[them as usize] += 2,
            _ => {}
        }
        next(p, us, KICKS_FROM);
        return true;
    }
    match p.result {
        TOUCHDOWN | RETURNED => {
            let who = if p.result == TOUCHDOWN { us } else { them };
            p.score[who as usize] += 6;
            tries(p, who);
            // (Nothing left that a point or two would change.)
            let lead = p.score[who as usize] as i32 - p.score[1 - who as usize] as i32;
            if p.quarter == 4 && p.left <= 0.0 && !(-2..=0).contains(&lead) {
                p.then_try = 0;
            }
        }
        SAFETY => {
            p.score[them as usize] += 2;
            next(p, us, FREE_FROM);
        }
        GOOD => {
            p.score[us as usize] += 3;
            next(p, us, KICKS_FROM);
        }
        // (From where it was kicked, or the twenty.)
        MISSED => seven::series(p, them, -(p.spot[0].min(LINE - 20.0 * YARD))),
        RETURN => seven::series(p, them, -at),
        TOUCHBACK => seven::series(p, them, if p.kick == PUNT { -30.0 * YARD } else { FROM }),
        ASTRAY => seven::series(p, them, -10.0 * YARD),
        KEPT => {
            seven::series(p, us, at);
            p.news = seven::NEW_SET;
        }
        crate::play::FUMBLE if p.struck != 0 && p.got == 0 && p.blocked == 0 => seven::series(p, us, at),
        crate::play::NO_TIME if p.struck != 0 => seven::series(p, them, -at.min(LINE - YARD)),
        _ => return false,
    }
    true
}

// ---- Who lines up where.

/// Who is on the field for it, and where.
pub fn line_up(p: &Play, rng: &mut Rng) -> Vec<Place> {
    let x = p.line;
    let mut out: Vec<Place> = Vec::new();
    let mut add = |slot: u32, team: u32, job: Job, which: usize, at: [f32; 2]| out.push(Place { slot, team, job, which, at: Vec3::new((x + at[0]).clamp(-END + 0.8, END - 0.8), 0.0, at[1].clamp(-WIDE + 1.5, WIDE - 1.5)), path: Vec::new(), marks: None, duty: crate::cover::MAN, zone: [0.0; 3] });
    let full = p.eleven != 0;
    let [c1, c2, c3] = COVERS;
    let [r1, r2] = RUSHERS;
    let [e1, e2] = eleven::ENDS;
    let (t, d) = (Job::Tackler, Job::Deep);
    // (Who is who from the heaviest to the lightest: [`Place::which`].)
    match p.kick {
        GOAL => {
            add(0, 0, Job::Passer, 3, [-HOLDS - 2.55, -1.75]);
            // (Somebody light, on a knee beside it.)
            add(RUNNER, 0, t, 4, [-HOLDS - 0.02, 0.66]);
            let line: &[(u32, usize, f32)] = if full { &[(14, 7, 0.0), (5, 0, -0.95), (6, 1, 0.95), (15, 8, -1.9), (16, 9, 1.9), (17, 10, 2.85), (3, 2, -2.85), (1, 6, -3.9), (2, 5, 3.9)] } else { &[(3, 2, 0.0), (5, 0, -1.0), (6, 1, 1.0), (1, 6, -2.1), (2, 5, 2.1)] };
            for (slot, which, z) in line {
                add(*slot, 0, t, *which, [if z.abs() > 3.5 { -1.35 } else { -0.75 }, *z]);
            }
            let rush: &[(u32, usize, f32, f32)] = if full { &[(r1, 0, 0.9, -0.5), (r2, 1, 0.9, 0.5), (e1, 7, 0.9, -1.5), (e2, 8, 0.9, 1.5), (BACKER, 2, 0.9, -2.5), (eleven::WILL, 9, 0.9, 2.5), (c1, 6, 1.0, -4.4), (c2, 5, 1.0, 4.4), (c3, 4, 5.5, -3.4), (eleven::STRONG, 10, 5.5, 3.4), (seven::DEEP, 3, 9.0, 0.0)] } else { &[(r1, 0, 0.9, -0.5), (r2, 1, 0.9, 0.5), (BACKER, 2, 1.0, -1.7), (c2, 5, 1.0, 1.7), (c1, 6, 1.0, -3.2), (c3, 4, 5.5, 3.0), (seven::DEEP, 3, 9.0, 0.0)] };
            for (slot, which, x, z) in rush {
                add(*slot, 1, if *slot == seven::DEEP { d } else { t }, *which, [*x, *z]);
            }
        }
        PUNT => {
            add(0, 0, Job::Passer, 3, [-PUNTS, 0.0]);
            let wide = [rng.range(14.0, 17.5), rng.range(14.0, 17.5)];
            add(1, 0, t, 6, [-0.7, -wide[0]]);
            add(2, 0, t, 5, [-0.7, wide[1]]);
            let line: &[(u32, usize, f32, f32)] = if full { &[(14, 7, -0.6, 0.0), (5, 0, -0.8, -1.2), (6, 1, -0.8, 1.2), (15, 8, -1.0, -2.5), (16, 9, -1.0, 2.5), (17, 10, -1.2, 3.8), (3, 4, -1.2, -3.8), (RUNNER, 2, -6.0, 1.6)] } else { &[(3, 4, -0.6, 0.0), (5, 0, -0.8, -1.5), (6, 1, -0.8, 1.5), (RUNNER, 2, -6.0, 1.4)] };
            for (slot, which, x, z) in line {
                add(*slot, 0, t, *which, [*x, *z]);
            }
            let deep = (0.93 * lands(p, p.legs[p.club.min(1) as usize][0], 1.0)).min(LINE - 9.0 * YARD - x);
            add(seven::DEEP, 1, d, 6, [deep, 0.0]);
            add(c1, 1, t, 5, [1.6, -wide[0]]);
            add(c2, 1, t, 4, [1.6, wide[1]]);
            let rush: &[(u32, usize, f32, f32)] = if full { &[(r1, 0, 0.9, -0.6), (r2, 1, 0.9, 0.6), (e1, 7, 0.9, -1.9), (e2, 8, 0.9, 1.9), (BACKER, 2, 1.0, -3.3), (eleven::WILL, 9, 1.0, 3.3), (c3, 3, 5.0, -1.5), (eleven::STRONG, 10, 5.0, 2.0)] } else { &[(r1, 0, 0.9, -0.7), (r2, 1, 0.9, 0.7), (BACKER, 2, 1.0, -2.5), (c3, 3, 1.0, 2.5)] };
            for (slot, which, x, z) in rush {
                // (If they come for it, those behind stand on the line too, outside of the others.)
                let at = if p.unit[1] == bring::BLOCK && *x > 2.0 { [1.0, if *slot == c3 { -4.6 } else { 4.6 }] } else { [*x, *z] };
                add(*slot, 1, t, *which, at);
            }
        }
        _ => {
            let short = p.kick == ONSIDE;
            add(0, 0, Job::Passer, 3, if short { [-3.4, -2.0] } else { [-7.4, -3.4] });
            let line: &[(u32, usize)] = if full { &[(1, 6), (15, 8), (5, 0), (17, 10), (RUNNER, 2), (14, 7), (6, 1), (16, 9), (3, 4), (2, 5)] } else { &[(1, 6), (5, 0), (RUNNER, 2), (3, 4), (6, 1), (2, 5)] };
            let n = line.len() as f32;
            for (k, (slot, which)) in line.iter().enumerate() {
                // (Out of the way of whoever kicks; for a short one all on the side it goes to.)
                let z = if short { 2.2 + 2.0 * k as f32 } else { (k as f32 + 0.5 - n / 2.0) * 42.0 / n };
                add(*slot, 0, t, *which, [-0.9, z]);
            }
            let far = LINE - x;
            let there: Vec<(u32, usize, f32, f32)> = if short {
                let mut v = vec![(r1, 0, 10.0, 3.0), (r2, 1, 10.0, 7.0), (BACKER, 2, 10.0, 11.0), (c1, 6, 10.4, 15.0), (c2, 5, 13.5, 5.5), (c3, 4, 13.5, 12.0), (seven::DEEP, 3, 34.0, 0.0)];
                if full { v.extend([(e1, 7, 10.0, 0.0), (e2, 8, 10.0, -5.0), (eleven::WILL, 9, 13.5, 1.0), (eleven::STRONG, 10, 13.5, 17.0)]) }
                v
            } else {
                let mut v = vec![(r1, 0, 11.0, -5.0), (r2, 1, 11.0, 5.0), (BACKER, 2, 12.0, 0.0), (c1, 5, 26.0, -10.0), (c2, 4, 26.0, 10.0), (c3, 3, far - 16.0 * YARD, 0.0), (seven::DEEP, 6, far - 2.0 * YARD, 0.0)];
                if full { v.extend([(e1, 7, 11.5, -13.0), (e2, 8, 11.5, 13.0), (eleven::WILL, 9, 24.0, -3.0), (eleven::STRONG, 10, 24.0, 3.0)]) }
                v
            };
            for (slot, which, x, z) in there {
                add(slot, 1, if slot == seven::DEEP { d } else { t }, which, [x, z]);
            }
        }
    }
    out
}

/// With everybody in one place only ([`crate::wear::Size`]): the kicker and the punter kick, the punter holds, those who
/// defend run down under it and stand across from it. (Who waits for it: [`crate::play`].)
pub fn units(p: &Play, all: &mut [Place]) {
    let full = p.eleven != 0;
    for l in all.iter_mut() {
        l.which = match (l.team, p.kick, l.which) {
            (1, _, w) => BACKS + w,
            (_, GOAL, 3) => KICKS,
            (_, GOAL, 4) => PUNTED,
            (_, GOAL, 2) if full => LEADS,
            (_, GOAL, 6) if full => BACKS + 2,
            (_, GOAL, 5) if full => SAM,
            (_, PUNT, 3) => PUNTED,
            (_, PUNT, 6) => BACKS + 5,
            (_, PUNT, 5) => BACKS + 6,
            (_, PUNT, 4) if full => SAM,
            (_, PUNT, 2) if full => LEADS,
            (_, GOAL | PUNT, w) => w,
            (_, _, 3) => KICKS,
            (_, _, w) => BACKS + w,
        };
    }
}

/// How good somebody is at bringing one back.
pub fn brings(r: &Row) -> f32 {
    r[SPEED] + 0.6 * r[AGILITY] + 0.8 * r[HANDS]
}

/// The best foot of theirs kicks, and whoever is quick and has hands waits for it: they change places with whoever stands
/// there on other plays. `row`: what the one in a club's place is like.
pub fn sends(all: &mut [Place], row: impl Fn(u32, usize) -> Row) {
    for (slot, team, worth) in [(0u32, 0u32, &(|r: &Row| foot(r)) as &dyn Fn(&Row) -> f32), (seven::DEEP, 1, &brings)] {
        let Some(at) = all.iter().position(|l| l.slot == slot) else { continue };
        let best = (0..all.len()).filter(|k| all[*k].team == team).max_by(|a, b| worth(&row(team, all[*a].which)).total_cmp(&worth(&row(team, all[*b].which)))).unwrap_or(at);
        let (a, b) = (all[at].which, all[best].which);
        (all[at].which, all[best].which) = (b, a);
    }
}

/// Where the ball stands for it, if it stands.
pub fn stands(p: &Play) -> Option<Vec3> {
    match p.kick {
        GOAL => Some(Vec3::new(p.line - HOLDS, STANDS, 0.0)),
        OFF | ONSIDE => Some(Vec3::new(p.line, STANDS, 0.0)),
        _ => None,
    }
}

/// How it stands: on its end, leaning back a little.
pub fn upright() -> Quat {
    Quat::arc(Vec3::X, Vec3::new(-0.10, 1.0, 0.0).normalize())
}

/// How far one goes from the line, in the middle of what a leg like that does.
fn lands(p: &Play, power: f32, load: f32) -> f32 {
    let behind = if p.kick == PUNT { PUNTS - 1.0 } else { 0.0 };
    range(pace(p.kick, power, load), loft(p.kick), if p.kick == PUNT { 0.7 } else { STANDS }) - behind
}

// ---- The leg.

/// Where the foot that kicks is to be, seen from its ankle, and how its toes point.
#[derive(Clone, Copy)]
pub struct Leg {
    pub side: usize,
    pub ankle: Vec3,
    pub toe: f32,
}

/// Which way it is aimed, as the leg has it now.
fn way(p: &Play) -> Vec3 {
    let (sn, cs) = libm::sincosf(p.aims);
    Vec3::new(cs, 0.0, sn)
}

/// With which one of them somebody kicks: that on the side of their better hand, unless it is no good any more.
fn side(a: &Athlete) -> usize {
    let own = a.left.min(1) as usize;
    if a.worn[crate::wear::a_leg(own)] > a.worn[crate::wear::a_leg(1 - own)] + 0.35 { 1 - own } else { own }
}

/// How long the swing takes to get to the ball.
fn takes(p: &Play) -> f32 {
    if p.kick == PUNT { DROP } else { SWING }
}

/// What the leg does in a kick, `None`: nothing out of the ordinary.
pub fn leg(m: &Man, pig: &Pig, p: &Play) -> Option<Leg> {
    if p.kick == 0 || m.a.slot != 0 || m.a.team != 0 || !(0.0..0.62).contains(&p.swing) || m.a.mode != UP {
        return None;
    }
    let on = way(p);
    let (t, all) = (p.swing, takes(p));
    let k = side(&m.a);
    let hips = m.b[PELVIS].x.pos;
    let right = Vec3::new(-on.z, 0.0, on.x) * crate::body::sign(k) * 0.11;
    // Back and up behind, through the ball, and on up in front.
    let back = hips + right - on * 0.52 - Vec3::Y * 0.52;
    let left = (all - t).max(0.0);
    let ball = if p.struck != 0 { Vec3::new(p.spot[0], p.spot_high, p.spot[1]) } else { flight::at(pig.t.pos, if pig.b.state == DROPPED { pig.v.lin } else { Vec3::ZERO }, if pig.b.state == DROPPED { left } else { 0.0 }, 1.0 / 120.0) };
    let through = ball - on * 0.10 - Vec3::Y * if p.kick == PUNT { 0.10 } else { 0.015 };
    let up = hips + right + on * 0.72 + Vec3::Y * if p.kick == PUNT { 0.32 } else { 0.02 };
    let draw = 0.50 * all;
    let ankle = if t < draw {
        let u = t / draw;
        let from = m.b[crate::body::foot(k)].x.pos;
        from.lerp(back, (0.25 + 0.75 * u).min(1.0))
    } else if t < all {
        // (Faster and faster, low over the grass.)
        let u = (t - draw) / (all - draw);
        let q = u * u * (1.6 - 0.6 * u);
        back.lerp(through, q) - Vec3::Y * 0.10 * 4.0 * q * (1.0 - q)
    } else {
        let u = ((t - all) / 0.14).min(1.0);
        through.lerp(up, u * (2.0 - u))
    };
    Some(Leg { side: k, ankle: ankle.max(Vec3::new(f32::MIN, 0.06, f32::MIN)), toe: if t < all { -0.55 } else { -0.35 } })
}

/// How much of what a leg has is in it now, and how clean it is going to be met: 1 in the margin just below all of it.
pub fn margin(accuracy: f32) -> f32 {
    0.05 + 0.14 * accuracy / 99.0
}

/// How the leg sways off where it is aimed (rad) `t` seconds into the play: only somebody who plays him has to deal with
/// that, the others are off by as much without seeing it.
fn sways(a: &Athlete, t: f32) -> f32 {
    let much = 0.55 * off_by(a.live[KICK_ACCURACY]) * (1.0 + 0.6 * a.jolt);
    much * (0.72 * libm::sinf(2.3 * t + 6.0 * a.plan) + 0.42 * libm::sinf(5.1 * t + 11.0 * a.plan))
}

/// Where one that is struck now would come down (or where it is once it gets to the posts), for whoever aims it.
pub fn meant(m: &Man, p: &Play, from: Vec3, load: f32) -> (Vec3, Vec3) {
    aimed(&m.a, p, from, load)
}

/// The same from the figure alone: where it goes, and how fast it leaves.
pub fn aimed(a: &Athlete, p: &Play, from: Vec3, load: f32) -> (Vec3, Vec3) {
    let (sn, cs) = libm::sincosf(p.aims + p.sways);
    let (up, on) = libm::sincosf(rises(p));
    let v = Vec3::new(cs * on, up, sn * on) * pace(p.kick, a.live[KICK_POWER], load);
    let t = if p.kick == GOAL { (POSTS - from.x) / v.x.max(0.1) } else { flight::down(from, v, 0.1).1 };
    (flight::at(from, v, t, 1.0 / 120.0), v)
}

/// One step of whatever has to do with the ball and a foot, before hands get to it.
pub fn step(w: &mut World, men: &mut [Man], grips: &mut Vec<Held>, pig: &mut Pig, p: &mut Play, rng: &mut Rng, dt: f32) {
    if p.kick == 0 {
        return;
    }
    let Some(k) = men.iter().position(|m| m.a.slot == 0) else { return };
    if pig.b.state == PLACED && !crate::snap::pending(p) {
        // It stands there: on a finger, or on its tee.
        if let Some(at) = stands(p) {
            (pig.t.pos, pig.t.rot, pig.v) = (at, upright(), Velocity::default());
            w.insert(pig.e, pig.t);
            w.insert(pig.e, pig.v);
        }
    }
    if p.phase != LIVE || p.struck != 0 {
        if p.swing >= 0.0 {
            p.swing += dt;
        }
        return;
    }
    men[k].a.effort[if p.load > 0.0 { KICK_POWER } else { KICK_ACCURACY }] += 0.2;
    if p.swing < 0.0 {
        return;
    }
    let me = id(men[k].e);
    if p.swing == 0.0 && p.kick == PUNT {
        // Out of the hands, in front of the leg.
        grips.retain(|x| {
            let own = x.g.by == me && x.g.kind != ON_PLAYER;
            if own {
                w.despawn(x.e);
            }
            !own
        });
        let on = way(p);
        let m = &mut men[k];
        let right = Vec3::new(-on.z, 0.0, on.x) * crate::body::sign(side(&m.a));
        // (It is to be a good way in front of the hips when the foot comes through.)
        let to = m.com + level(m.vel) * DROP + on * 0.70 + right * 0.12;
        let v = level(to - pig.t.pos) / DROP + Vec3::Y * 0.25;
        (m.a.carries, m.a.secure, m.a.sore) = (0, 0.0, [0.6; 2]);
        pig.b = Ball { state: DROPPED, from: me, live: 1, ..Default::default() };
        pig.v = Velocity { lin: v.clamp_length_max(4.5), ang: Vec3::ZERO };
        w.insert(pig.e, pig.v);
        if let Some(c) = w.get_mut::<Collider>(pig.e) {
            c.mask = grip::ball_mask(Some(0));
        }
    }
    p.swing += dt;
    let m = &men[k];
    let b = &m.b[crate::body::foot(side(&m.a))];
    let far = b.x.pos.distance(pig.t.pos);
    let late = p.swing - takes(p);
    if m.a.mode == UP && late > -0.05 && (far < 0.20 || late > 0.012 && far < 0.42) {
        return strike(w, men, k, pig, p, rng, dt);
    }
    if late > 0.12 || m.a.mode != UP {
        // It never got there.
        (p.swing, p.lost, p.struck) = (9.0, 1, 0);
        p.kick = if p.kick == PUNT { PUNT } else { p.kick };
        p.spoilt = 1;
        p.tally[FUMBLES] += 1;
        pig.b = Ball { state: LOOSE, live: 1, from: me, ..Default::default() };
        if let Some(c) = w.get_mut::<Collider>(pig.e) {
            c.mask = u32::MAX;
        }
    }
}

/// The foot meets the ball.
fn strike(w: &mut World, men: &mut [Man], k: usize, pig: &mut Pig, p: &mut Play, rng: &mut Rng, dt: f32) {
    let me = id(men[k].e);
    let a = men[k].a;
    let foot = &men[k].b[crate::body::foot(side(&a))];
    let on = way(p);
    // How fast it comes through, against what a leg does that nothing holds up; and how much of the ball it gets.
    let quick = (foot.v.lin.dot((on + Vec3::Y * if p.kick == PUNT { 0.8 } else { 0.2 }).normalize()) / if p.kick == PUNT { 5.5 } else { 7.5 }).clamp(0.45, 1.0);
    let meets = 1.0 - 0.9 * (foot.x.pos.distance(pig.t.pos) - 0.26).clamp(0.0, 0.3);
    let near = men.iter().filter(|m| m.a.team == 1 && m.a.mode != DOWN).map(|m| level(m.com - men[k].com).length()).fold(9.0, f32::min);
    let cool = flight::cool(&a);
    let person = p.auto == 0 && p.side == 0;
    let load = p.load.clamp(0.05, 1.15);
    // (Past all there is in it, it is wild; somebody right there, or a bad foothold, makes it worse.)
    let over = 5.5 * (load - 1.02).max(0.0);
    let short = if person { (1.0 - margin(a.live[KICK_ACCURACY]) - load).max(0.0) * 0.9 } else { 0.0 };
    let bothered = (2.6 - near).clamp(0.0, 1.6) * 0.5 * (1.0 - 0.7 * cool) + 0.8 * (1.0 - a.footing) + 0.5 * a.jolt.min(2.0) * (1.0 - 0.6 * cool);
    let wild = flight::draw(rng);
    let much = off_by(a.live[KICK_ACCURACY]) * (1.0 + over + short + bothered) * if person { 0.45 } else { 1.0 };
    let clean = (1.0 / (1.0 + over + short + bothered) * quick * meets).clamp(0.0, 1.0);
    let from = pig.t.pos;
    let (sn, cs) = libm::sincosf(p.aims + if person { p.sways } else { 0.0 } + wild[0] * much);
    let (up, out) = libm::sincosf((rises(p) + wild[1] * much * 0.55).clamp(0.08, 1.35));
    let v = Vec3::new(cs * out, up, sn * out) * pace(p.kick, a.live[KICK_POWER], load) * (1.0 + 0.35 * wild[2] * much) * quick * meets;
    let (aim, t) = flight::down(from, v, if p.kick == GOAL { 0.1 } else { flight::CHEST_HIGH });
    // Who is to have it: whoever of those who wait gets to it best.
    let to = if p.kick == GOAL { NOBODY } else {
        men.iter().filter(|m| m.a.team == 1).min_by(|a, b| {
            let far = |m: &Man| level(aim - m.com).length() - if m.a.slot == seven::DEEP { 5.0 } else { 0.0 };
            far(a).total_cmp(&far(b))
        }).map_or(NOBODY, |m| id(m.e))
    };
    let across = Vec3::new(-on.z, 0.0, on.x);
    // (End over end off the ground, about its long side from the hands.)
    pig.v = Velocity { lin: v, ang: if p.kick == PUNT { Vec3::ZERO } else { across * (14.0 + 6.0 * clean) } };
    w.insert(pig.e, pig.v);
    pig.b = Ball { state: THROWN, from: me, to, aim: aim.to_array(), after: t, tight: 0.25 + 0.75 * clean, live: 1, ..Default::default() };
    if let Some(c) = w.get_mut::<Collider>(pig.e) {
        // (Nor through whoever has just held it.)
        c.mask = grip::ball_mask(Some(0)) & if p.kick == GOAL { !crate::body::layer(RUNNER) } else { u32::MAX };
    }
    (p.struck, p.spot, p.spot_high, p.clean, p.hands_on, p.blocked) = (1, [from.x, from.z], from.y, clean, 0, 0);
    let _ = dt;
    for m in men.iter_mut() {
        let off = (0.030 + 0.12 * (1.0 - m.a.live[HANDS] / 99.0)) * (1.3 - 0.3 * pig.b.tight);
        m.a.miss = [0; 3].map(|_| (rng.f32() + rng.f32() - 1.0) * off);
        (m.a.reads_it, m.a.catch, m.a.reads) = ([0; 3].map(|_| rng.f32() + rng.f32() - 1.0), 0, 0);
    }
    if p.kick != GOAL {
        // The person goes on as whoever gets there first, or as the one it comes to.
        p.human = if p.side != 0 { to } else {
            men.iter().filter(|m| m.a.team == 0 && m.a.slot != 0 && m.a.mode == UP).min_by(|a, b| level(a.com - aim).length().total_cmp(&level(b.com - aim).length())).map_or(p.human, |m| id(m.e))
        };
    }
}

// ---- What they have in mind.

/// How much of the leg the computer puts into it, and which way: the whole of it at the posts from far away, and a punt
/// that comes down before the goal line.
fn wishes(m: &Man, p: &Play) -> [f32; 2] {
    let power = m.a.live[KICK_POWER];
    let mut own = Rng::stream(((p.seed as u64) << 16) ^ p.count as u64, "aims");
    match p.kick {
        GOAL => {
            let far = POSTS - (p.line - HOLDS);
            let need = (0..=20).map(|k| 0.5 + 0.025 * k as f32).find(|u| high(pace(GOAL, power * 0.93, *u), loft(GOAL), far) > BAR + 1.6).unwrap_or(1.0);
            [need.clamp(0.92, 1.0), 0.0]
        }
        PUNT => {
            let room = LINE - 6.0 * YARD - p.line;
            let need = (0..=20).map(|k| 0.4 + 0.03 * k as f32).take_while(|u| lands(p, power, *u) < room).last().unwrap_or(0.4);
            // (To a side, more so when there is little room behind them.)
            let side = if own.f32() < 0.5 { -1.0 } else { 1.0 };
            [need.min(1.0), side * own.range(0.04, 0.20)]
        }
        ONSIDE => [own.range(0.25, 0.55), own.range(0.42, 0.62)],
        _ => {
            let aside = own.range(0.17, 0.25);
            match p.unit[0] {
                bring::TO_LEFT => [own.range(0.90, 0.98), -aside],
                bring::TO_RIGHT => [own.range(0.90, 0.98), aside],
                bring::SQUIB => [own.range(0.80, 0.95), own.range(-0.16, 0.16)],
                bring::SKY => [own.range(0.92, 1.0), own.range(-0.18, 0.18)],
                _ => [own.range(0.94, 1.0), own.range(-0.13, 0.13)],
            }
        }
    }
}

/// Whoever kicks: up to the ball in their own time, the leg through it, and on. `person`: somebody else has the leg.
fn boots(men: &[Man], i: usize, pig: &Pig, p: &mut Play, person: bool, dt: f32) -> Order {
    let m = &men[i];
    // (Nobody is waited for forever.)
    if person && p.load == 0.0 && p.loaded == 0 && p.swing < 0.0 && p.kick != PUNT && p.clock > WAITS[(p.kick != GOAL) as usize] {
        p.loaded = ALONE;
    }
    let person = person && p.loaded != ALONE;
    if !person && p.load == 0.0 && p.swing < 0.0 {
        let [load, aim] = wishes(m, p);
        (p.wish, p.aims) = (load, aim);
    }
    if !person && p.swing < takes(p) && p.load < p.wish {
        p.load = (p.load + dt / LOADS).min(p.wish);
    }
    let on = way(p);
    let k = side(&m.a);
    let right = Vec3::new(-on.z, 0.0, on.x) * crate::body::sign(k);
    let mut o = Order { face: on, look: Some(pig.t.pos), ..Default::default() };
    if p.swing >= takes(p) + 0.25 {
        // (After it, if it is one that comes back.)
        o.go = on * 1.0;
        o.look = Some(pig.t.pos);
        return o;
    }
    if p.kick == PUNT {
        if p.swing >= 0.0 {
            o.go = on * if p.swing < DROP { 2.5 } else { 1.0 };
            return o;
        }
        o.holds = true;
        let near = seven::foes(men, 0, m.com).map_or(9.0, |x| x.0);
        let goes = if person { p.loaded != 0 || p.load >= 1.15 } else { p.clock > 0.40 && p.load >= p.wish || p.clock > 0.3 && near < 2.3 };
        if p.load > 0.0 {
            o.go = on * 1.5;
        }
        if goes && m.a.mode == UP && !crate::snap::pending(p) {
            p.swing = 0.0;
            o.holds = false;
        }
        return o;
    }
    // Off the ground: the foot that stands goes beside the ball, the hips a little behind it.
    let ball = level(stands(p).filter(|_| crate::snap::pending(p)).unwrap_or(pig.t.pos));
    let to = ball - on * 0.30 - right * 0.20;
    let d = to - level(m.com);
    let far = d.length();
    if p.swing >= 0.0 {
        o.go = if p.swing < SWING { (d / (SWING - p.swing).max(0.05)).clamp_length_max(5.0) } else { on * 1.6 };
        return o;
    }
    // (Whoever nobody loads a leg for takes a while to go by himself.)
    let goes = !person && p.clock > if p.kick == GOAL { 0.30 } else { 0.35 } || person && (p.load > DUFF || p.loaded != 0);
    if !goes {
        return o;
    }
    let most = match p.kick { GOAL => 4.2, ONSIDE => 3.6, _ => 6.0 };
    let speed = level(m.vel).dot(d.normalize_or_zero()).max(0.0);
    o.go = d.normalize_or(on) * (1.6 + 2.2 * far).min(most);
    o.sprint = p.kick == OFF;
    if far < (speed * SWING * 0.92).max(0.22) && m.a.mode == UP {
        p.swing = 0.0;
        o.go = d / SWING;
    }
    if far > 1.6 {
        o.face = (d.normalize() + on).normalize_or(on);
    }
    o
}

/// The leg in a person's hands: while the button is down it loads, and lets go with it. Where they look is where it
/// goes. `None`: he may still run with it, or throw it.
pub fn by_hand(men: &[Man], i: usize, pig: &Pig, p: &mut Play, pad: &Pad, fresh: u32, dt: f32) -> Option<Order> {
    let m = &men[i];
    if p.struck == 0 && m.a.slot == 0 && m.a.team == 0 && p.spoilt == 0 {
        let down = pad.buttons & (A | SNAP | JUMP) != 0;
        if p.swing < 0.0 || p.kick != PUNT && p.swing < SWING {
            if down && p.loaded == 0 {
                p.load = (p.load + dt / LOADS).min(1.15);
            } else if !down && p.load > 0.0 && p.loaded == 0 {
                // (A tap right at the beginning only asked for the ball; any other one is a kick, however weak.)
                if p.load < 0.12 && (p.kick == PUNT || p.clock < 0.5) { p.load = 0.0 } else { p.loaded = 1 }
            }
        }
        if p.loaded != ALONE {
            aim(p, pad, dt);
        }
        p.sways = sways(&m.a, p.clock);
        if p.kick == PUNT && p.load == 0.0 && (m.a.carries == 0 || pad.go != [0.0; 2] || pad.buttons & !(A | SNAP | JUMP) != 0) && p.swing < 0.0 {
            return None;
        }
        return Some(boots(men, i, pig, p, true, dt));
    }
    if waits(m, pig, p) && fresh & RB != 0 && p.fair == 0 {
        (p.fair, p.waved) = (1, 0.0);
    }
    None
}

/// Where a person aims it: where they look, or with the stick where nobody looks.
pub fn aim(p: &mut Play, pad: &Pad, dt: f32) {
    let most = if p.kick == GOAL { 0.45 } else { 0.70 };
    p.aims = if pad.look != [0.0; 2] {
        libm::atan2f(pad.look[1], pad.look[0]).clamp(-most, most)
    } else {
        (p.aims + pad.go[1] * 0.45 * dt).clamp(-most, most)
    };
}

/// Whether a kick is on its way to them, and nobody has touched it.
pub fn waits(m: &Man, pig: &Pig, p: &Play) -> bool {
    p.kick != 0 && p.struck != 0 && m.a.team == 1 && pig.b.state == THROWN && p.hands_on == 0 && pig.b.to == id(m.e)
}

/// What somebody does of their own accord while it is about a kick; `None`: the same as on any other play.
pub fn think(men: &mut [Man], i: usize, pig: &Pig, p: &mut Play, rng: &mut Rng, dt: f32) -> Option<Order> {
    if p.kick == 0 || p.phase != LIVE || pig.b.dead != 0 {
        return None;
    }
    let (team, slot) = (men[i].a.team, men[i].a.slot);
    let c = men.iter().position(|m| m.a.carries != 0);
    if let Some(c) = c.filter(|c| men[*c].a.team == 1) {
        let m = &men[c];
        if c == i && m.com.x > LINE {
            // In their own end zone with it: out, if there is room; else he stays there.
            let near = seven::foes(men, 1, m.com).map_or(99.0, |x| x.0);
            if p.fair != 0 || near < 25.0 - 20.0 * p.likes(1 - p.club.min(1))[cast::OUT] || m.com.x > LINE + 3.5 {
                return Some(Order { protect: true, ..Default::default() });
            }
        }
        // Whoever kicked it stays behind the others, with one more of them, between him and their goal: nobody else is.
        // They don't run at him, they give ground and stay in front, until he is close or the others have caught up.
        if p.fair == 0 && p.kick != GOAL {
            // (As it was called: the wall, the wedge, and whoever runs behind them.)
            let o = if c == i { bring::runs(men, i, p) } else if team == 1 { bring::sets(men, i, c, p, level(men[c].com), true) } else { bring::lanes(men, i, c, p) };
            if o.is_some() {
                return o;
            }
        }
        if team == 0 && p.struck != 0 && p.kick != GOAL && (slot == 0 || slot == RUNNER) && men[i].a.mode == UP {
            let d = level(m.com + m.vel * 0.30) - level(men[i].com);
            let far = d.length();
            if far > 3.0 && d.x > 0.0 {
                let last = (far - 1.2).clamp(3.0, if slot == 0 { 17.0 } else { 11.0 });
                let at = m.com + m.vel * 0.45;
                let to = Vec3::new((at.x - last).max(-LINE + 2.0), 0.0, if far > 9.0 { 0.85 * at.z } else { at.z }) - level(men[i].com);
                let quick = top_speed(&men[i].a) * if far < 9.0 { 0.80 } else { 1.0 };
                // (Bit by bit: whoever turns round at a run ends up on the grass.)
                let v = level(men[i].vel);
                let go = v + ((to * 2.0).clamp_length_max(quick) - v).clamp_length_max(2.4);
                return Some(Order { go, sprint: go.length() > 4.5, face: d, look: Some(m.com), ..Default::default() });
            }
        }
        return None;
    }
    if p.spoilt != 0 || c.is_some_and(|c| men[c].com.x > p.line - 1.0) {
        return None;
    }
    if team == 0 && slot == 0 && (p.struck == 0 || p.swing < takes(p) + 0.3) {
        return Some(boots(men, i, pig, p, false, dt));
    }
    let m = &men[i];
    let quick = top_speed(&m.a);
    if p.struck == 0 {
        return Some(match (p.kick, team) {
            (GOAL, 0) if slot == RUNNER => holder(m, pig, p).unwrap_or_default(),
            (GOAL | PUNT, 0) => {
                // Those outside are gone with the ball; the others keep theirs off until it is away.
                if p.kick == PUNT && slot <= 2 {
                    return Some(covers(men, i, Vec3::new(LINE - 12.0, 0.0, 0.0)));
                }
                holds(men, i, p, Vec3::new(p.line - if p.kick == GOAL { 5.0 } else { 7.0 }, 0.0, 0.0))
            }
            (GOAL, _) => {
                if m.a.post[0] > p.line + 4.0 {
                    // (Those behind stay, in case it is something else.)
                    return Some(Order { face: Vec3::NEG_X, ..Default::default() });
                }
                blocks_it(men, i, pig, p, Vec3::new(p.line - HOLDS + 1.5, 0.0, 0.0), rng, dt)
            }
            (PUNT, _) if slot == seven::DEEP => Order { face: Vec3::NEG_X, look: Some(pig.t.pos), ..Default::default() },
            (PUNT, _) if slot == COVERS[0] || slot == COVERS[1] => {
                // In the way of the one outside.
                let foe = men.iter().position(|x| x.a.team == 0 && x.a.slot == if slot == COVERS[0] { 1 } else { 2 });
                match foe {
                    Some(k) => seven::wall(men, i, k, Vec3::new(LINE - 14.0, 0.0, 0.0), 0.86),
                    None => Order::default(),
                }
            }
            // (If it is to be brought back, those behind the line stay there: they are needed further up.)
            (PUNT, _) if p.unit[1] != bring::BLOCK && m.a.post[0] > p.line + 0.95 => Order { face: Vec3::NEG_X, look: Some(pig.t.pos), ..Default::default() },
            (PUNT, _) => blocks_it(men, i, pig, p, Vec3::new(p.line - PUNTS + 1.8, 0.0, 0.0), rng, dt),
            // Off: with the ball, not before it.
            (_, 0) => if p.swing >= 0.0 { Order { go: Vec3::X * if p.kick == ONSIDE { 0.25 } else { 0.75 } * quick, sprint: true, ..Default::default() } } else { Order { face: Vec3::X, ..Default::default() } },
            _ => Order { face: Vec3::NEG_X, low: 0.12, look: Some(pig.t.pos), ..Default::default() },
        });
    }
    if p.kick == GOAL {
        if p.blocked != 0 || pig.b.state == LOOSE {
            return None;
        }
        // It is up there, and they look after it.
        if let Some(o) = holder(m, pig, p) {
            return Some(o);
        }
        return Some(Order { look: Some(pig.t.pos), face: if team == 0 { Vec3::X } else { level(pig.t.pos - m.com) }, ..Default::default() });
    }
    let (falls, left) = if pig.b.state == THROWN { flight::down(pig.t.pos, pig.v.lin, flight::CHEST_HIGH) } else { (pig.t.pos, 0.0) };
    let falls = level(falls);
    let muffed = p.hands_on & 2 != 0;
    if pig.b.state == LOOSE {
        let far = |x: &Man| level(x.com - pig.t.pos).length();
        let nearer = men.iter().filter(|x| x.a.team == team && x.a.mode != DOWN && far(x) < far(m)).count();
        let slow = level(pig.v.lin).length() < 1.6 && pig.v.lin.y.abs() < 1.0;
        if team == 1 {
            return if nearer < 2 + (p.kick == ONSIDE) as usize { Some(low::loose(men, i, pig)) } else { Some(seven::clears(men, i, returner(men, pig))) };
        }
        // Theirs only once it has gone ten yards, or the others have touched it. And a punt may roll as long as it will.
        let may = muffed || p.kick == PUNT || pig.t.pos.x > p.line + 10.0 * YARD;
        let wants = muffed || off(p) || slow || pig.t.pos.x > LINE - 5.0 || pig.v.lin.x < -0.5;
        if may && wants && nearer < 2 {
            return Some(low::loose(men, i, pig));
        }
        let to = level(pig.t.pos + pig.v.lin * 0.3) - level(m.com) - Vec3::X * 1.5 + Vec3::Z * (m.a.post[1] * 0.12);
        return Some(Order { go: (to * 3.0).clamp_length_max(quick), sprint: to.length() > 3.0, ..Default::default() });
    }
    if team == 0 {
        if p.kick == ONSIDE {
            // For it, as soon as they may.
            return if falls.x > p.line + 9.0 * YARD && level(falls - m.com).length() < 7.0 { Some(seven::contest(men, i, pig, quick, None)) } else { Some(covers(men, i, falls.max(Vec3::new(p.line + 11.0 * YARD, f32::MIN, f32::MIN)))) };
        }
        let mut o = covers(men, i, falls);
        if slot == 0 {
            // (Whoever kicked it only follows: somebody has to be there if he gets past the others.)
            let to = falls - Vec3::X * 27.0 - level(m.com);
            return Some(Order { go: (to * 0.8).clamp_length_max(0.55 * quick), face: level(falls - m.com), look: Some(pig.t.pos), ..Default::default() });
        }
        // Nobody touches whoever waits for it before they have it, or at all if they waved.
        if let Some(r) = men.iter().find(|x| x.is(pig.b.to)) {
            let d = level(r.com - m.com);
            let keep = if p.fair != 0 { 3.2 } else { 3.0 };
            if d.length() < keep + 1.2 + 0.40 * level(m.vel).length() {
                o = Order { go: d.normalize_or(Vec3::X) * (d.length() - keep) * 2.5, face: d, look: Some(pig.t.pos), ..Default::default() };
            }
        }
        return Some(o);
    }
    if waits(m, pig, p) {
        let deep = flight::down(pig.t.pos, pig.v.lin, 0.1).0.x - LINE;
        let away = falls.z.abs() > WIDE + 0.4;
        if deep > if p.kick == PUNT { -1.5 } else { 3.2 } || away {
            // (Let it go: it is theirs further up.)
            let aside = level(m.com - falls);
            return Some(Order { go: if aside.length() < 3.0 { aside.normalize_or(Vec3::NEG_X) * 3.0 } else { Vec3::ZERO }, face: level(pig.t.pos - m.com), look: Some(pig.t.pos), leaves: true, ..Default::default() });
        }
        if p.fair == 0 && p.unit[1] == bring::SAFE && (0.45..1.1).contains(&left) {
            (p.fair, p.waved) = (1, 0.0);
        }
        if p.fair == 0 && (0.45..1.1).contains(&left) {
            // Too many of them too near: a hand up, and nobody may touch him.
            let sees = 0.75 + 0.35 * m.a.live[AWARENESS] / 99.0;
            let near = men.iter().filter(|x| x.a.team == 0 && x.a.mode == UP).map(|x| (level(x.com - falls).length() - 1.0) / top_speed(&x.a)).fold(9.0, f32::min);
            // (Those who like to be looked at never do.)
            if near < (left - 0.10) * sees * (1.25 - 0.5 * p.likes(1 - p.club.min(1))[cast::OUT]) && p.kick != ONSIDE && m.a.temper != crate::temper::SHOWY {
                (p.fair, p.waved) = (1, 0.0);
            }
        }
        return Some(seven::contest(men, i, pig, quick, None));
    }
    if pig.b.touched > 0 && level(m.com - pig.t.pos).length() < 5.0 {
        return None;
    }
    // The others see to it that he has room: back to him, then into whoever comes.
    let r = returner(men, pig);
    if p.kick != ONSIDE && p.fair == 0 && let Some(o) = bring::sets(men, i, r, p, falls, false) {
        return Some(Order { leaves: true, ..o });
    }
    let d = level(falls - m.com);
    if p.kick != ONSIDE && d.length() > 17.0 && slot != seven::DEEP {
        return Some(Order { leaves: true, go: d.normalize_or(Vec3::X) * 0.8 * quick, sprint: true, ..Default::default() });
    }
    // Nobody stands in his way while he looks up: they turn to whoever comes, and leave him room.
    let near = level(m.com - men[r].com);
    if near.length() < 3.4 || d.length() < 2.6 {
        let from = if near.length() < 3.4 { near } else { -d };
        return Some(Order { leaves: true, go: from.normalize_or(Vec3::NEG_X) * 0.6 * quick, face: Vec3::NEG_X, ..Default::default() });
    }
    // (Hands off a punt that comes down short: whoever touches it makes it anybody's.)
    Some(Order { leaves: p.kick == PUNT, ..seven::clears(men, i, r) })
}

/// Whoever it comes to, or has gone after it.
fn returner(men: &[Man], pig: &Pig) -> usize {
    men.iter().position(|x| x.is(pig.b.to)).or_else(|| men.iter().position(|x| x.a.slot == seven::DEEP)).unwrap_or(0)
}

/// On one knee, a finger on the end of the ball, until it is gone.
pub fn holder(m: &Man, pig: &Pig, p: &Play) -> Option<Order> {
    let at = stands(p).filter(|_| p.kick == GOAL && m.a.slot == RUNNER && m.a.team == 0 && p.phase != OVER && (p.struck == 0 && p.spoilt == 0 || p.struck != 0 && p.swing < SWING + 0.25))?;
    let to = Vec3::new(m.a.post[0], 0.0, m.a.post[1]) - level(m.com);
    Some(Order { go: (to * 3.0).clamp_length_max(1.5), face: Vec3::new(0.35, 0.0, at.z - m.com.z), tees: Some(at + Vec3::Y * 0.12), look: Some(pig.t.pos), ..Default::default() })
}

/// Down the field after one, each in a lane of its own until it is near.
fn covers(men: &[Man], i: usize, to: Vec3) -> Order {
    let m = &men[i];
    let pace = top_speed(&m.a);
    let far = level(to - m.com).length();
    let lane = (0.42 * m.a.post[1]).clamp(-13.0, 13.0) * ((far - 6.0) / 16.0).clamp(0.0, 1.0);
    let way = (level(to) + Vec3::Z * lane - level(m.com)).normalize_or(Vec3::X);
    Order { go: round(men, i, way) * pace, sprint: true, ..Default::default() }
}
/// That way, but round whoever of the others stands in it.
pub(crate) fn round(men: &[Man], i: usize, mut way: Vec3) -> Vec3 {
    let m = &men[i];
    if let Some((d, k)) = seven::foes(men, 0, m.com).filter(|x| x.0 < 2.6) {
        let e = level(men[k].com + men[k].vel * 0.2 - m.com);
        if e.dot(way) > 0.2 {
            let across = Vec3::new(-way.z, 0.0, way.x);
            way = (way + across * if e.dot(across) > 0.0 { -1.0 } else { 1.0 } * (2.6 - d) * (0.45 + 0.5 * moves::nimble(&m.a))).normalize_or(way);
        }
    }
    way
}

/// On the line, before it is away: in front of whoever comes at him, each one of theirs, the nearest first.
fn holds(men: &[Man], i: usize, p: &Play, at: Vec3) -> Order {
    let ours = |m: &Man| m.a.team == 0 && m.a.slot != 0 && m.a.mode != DOWN && !(p.kick == GOAL && m.a.slot == RUNNER) && !(p.kick == PUNT && m.a.slot <= 2);
    let mut us: Vec<usize> = (0..men.len()).filter(|k| ours(&men[*k])).collect();
    let mut them: Vec<usize> = (0..men.len()).filter(|k| men[*k].a.team == 1 && men[*k].a.mode != DOWN && men[*k].a.slot != seven::DEEP && men[*k].com.x < p.line + 3.5 && men[*k].com.z.abs() < 8.0).collect();
    // (Those who are nearest to him first.)
    them.sort_by(|a, b| level(men[*a].com - at).length().total_cmp(&level(men[*b].com - at).length()));
    for k in them {
        let z = men[k].com.z;
        let Some(n) = (0..us.len()).min_by(|a, b| {
            let far = |u: usize| (men[u].com.z - z).abs() + 0.5 * level(men[u].com - men[k].com).length();
            far(us[*a]).total_cmp(&far(us[*b]))
        }) else { break };
        if us.remove(n) == i {
            let mut o = seven::wall(men, i, k, at, 0.82);
            // (Side by side: nobody goes out to meet them.)
            let x = men[i].com.x;
            // (Nor back into the way of the ball.)
            o.go.x = o.go.x.min((p.line - 0.5 - x) * 4.0).max(if p.kick == GOAL { (p.line - 2.0 - x) * 4.0 } else { -9.0 });
            return o;
        }
    }
    let d = Vec3::new(men[i].a.post[0] - 0.3, 0.0, men[i].a.post[1]) - level(men[i].com);
    Order { go: (d * 3.0).clamp_length_max(2.5), face: Vec3::X, low: 0.25, ..Default::default() }
}

/// Through them to where it is kicked from; and when the leg comes, up with both hands in its way.
fn blocks_it(men: &mut [Man], i: usize, pig: &Pig, p: &Play, to: Vec3, rng: &mut Rng, dt: f32) -> Order {
    let m = &men[i];
    // (He sees it go.)
    if p.clock < if p.kick == GOAL { 0.16 } else { 0.06 } + 0.18 * (1.0 - m.a.live[AWARENESS] / 99.0) {
        return Order { face: Vec3::NEG_X, low: 0.32, ..Default::default() };
    }
    let pace = top_speed(&m.a);
    let skill = m.a.live[RUSH] / 99.0;
    let d = to - level(m.com);
    let (far, way) = (d.length(), d.normalize_or(Vec3::NEG_X));
    let ball = level(pig.t.pos - m.com);
    let mut o = Order { go: way * (4.0 * far).min(pace), sprint: far > 1.5, face: if far < 2.0 { ball } else { way }, ..Default::default() };
    let near = men.iter().enumerate().filter(|(_, x)| x.a.team == 0 && x.a.slot != 0 && x.a.mode != DOWN).map(|(k, x)| (level(x.com - m.com), k)).filter(|(e, _)| e.length() < 1.6 && e.dot(way) > 0.1).min_by(|a, b| a.0.length().total_cmp(&b.0.length()));
    if let Some((e, k)) = near {
        let across = Vec3::new(-way.z, 0.0, way.x);
        let off = e.dot(across);
        let side = if off.abs() > 0.2 { -off.signum() } else if m.com.z * across.z > 0.0 { 1.0 } else { -1.0 };
        o.go = (way * (0.6 + 0.35 * skill) + across * side * 0.8).normalize() * pace;
        o.block = (e.length() < 1.15).then_some(k);
        o.low = 0.28;
        o.churn = true;
        if m.a.wait <= 0.0 && m.a.juke < 0.0 && rng.f32() < dt * (0.2 + 1.2 * skill * skill) {
            o.cut = across * side;
        }
    }
    // The leg is on its way, and he is in front of it: hands up, and off the ground for it.
    let left = takes(p) - p.swing;
    if p.swing >= 0.0 && ball.length() < 7.0 && ball.x < 0.0 {
        let up = (ball.length() * 0.62 + 0.5).min(2.6);
        o.reach = Some(m.com + ball.normalize_or(Vec3::NEG_X) * 0.5 + Vec3::Y * up);
        o.swats = true;
        o.block = None;
        o.face = ball;
        if ball.length() < 5.0 && (0.02..0.12).contains(&left) && m.a.plan < 0.35 + 0.5 * skill {
            o.leap = Vec3::Y * mind::jump(m);
        }
    }
    o
}

// ---- The rules.

/// What the referees make of it in this step.
pub enum Says {
    /// Nothing that is only about kicks.
    Nothing,
    /// It goes on, and nothing else ends it.
    GoesOn,
    Over(u32, f32),
}

pub fn rules(men: &[Man], pig: &mut Pig, p: &mut Play, grips: &[Held], dt: f32) -> Says {
    if p.kick == 0 {
        return Says::Nothing;
    }
    p.waved += dt;
    let ball = pig.t.pos;
    let c = men.iter().find(|m| m.a.carries != 0);
    if p.struck == 0 {
        // Whoever holds a punt back may be brought down with it like anybody; one that stands there waits.
        return if c.is_some() || p.spoilt != 0 { Says::Nothing } else { Says::GoesOn };
    }
    // Whose hands were on it.
    let holds = |team: u32| grips.iter().any(|x| x.g.kind != ON_PLAYER && men.iter().any(|m| m.is(x.g.by) && m.a.team == team));
    let was = p.hands_on;
    if holds(0) {
        p.hands_on |= 1;
    }
    if holds(1) {
        p.hands_on |= 2;
    }
    if p.tally[SWATS] != p.slaps {
        p.slaps = p.tally[SWATS];
        let near = men.iter().min_by(|a, b| a.chest().distance(ball).total_cmp(&b.chest().distance(ball)));
        p.hands_on |= near.map_or(0, |m| 1 << m.a.team.min(1));
    }
    if was == 0 && p.hands_on & 2 != 0 && ball.x < p.line + 4.0 && !off(p) {
        // Out of the air right in front of the foot.
        (p.blocked, p.how) = (1, BLOCKED);
        if p.kick == GOAL && p.tries != 0 {
            return Says::Over(MISSED, p.line);
        }
        p.lost = 1;
    }
    if p.blocked != 0 {
        // Anybody's, as any other ball that comes loose.
        return Says::Nothing;
    }
    let touched = p.hands_on & 2 != 0;
    if let Some(m) = c {
        let x = m.com.x;
        let down = crate::play::is_down(m);
        if m.a.team == 1 {
            if p.fielded == 0 {
                (p.fielded, p.fielded_at) = (1, x);
            }
            if p.lost != 0 {
                return Says::Nothing;
            }
            if x < -LINE {
                return Says::Over(RETURNED, x);
            }
            if p.fair != 0 && x <= LINE {
                p.how = FAIR;
                return Says::Over(RETURN, x);
            }
            let out = m.out || crate::lines::over(m.com, true) > 1.0;
            if x > LINE {
                p.knelt = if level(m.vel).length() < 1.0 { p.knelt + dt } else { 0.0 };
                return if down || out || p.knelt > 0.7 || p.fair != 0 { Says::Over(TOUCHBACK, x) } else { Says::GoesOn };
            }
            let stuck = seven::stood_up(m, &mut p.stuck, dt);
            return if down || out || stuck { Says::Over(RETURN, x) } else { Says::GoesOn };
        }
        // Those who kicked it have it.
        if p.lost != 0 && p.fielded != 0 {
            return Says::Nothing;
        }
        if touched {
            return Says::Over(KEPT, x.min(LINE - YARD));
        }
        if off(p) {
            return if x > p.line + 10.0 * YARD - 0.3 { Says::Over(KEPT, x) } else { Says::Over(RETURN, x) };
        }
        p.how = DEAD_THERE;
        return if x > LINE { Says::Over(TOUCHBACK, x) } else { Says::Over(RETURN, x) };
    }
    if p.lost != 0 && p.fielded != 0 {
        return Says::Nothing;
    }
    let v = pig.v.lin;
    if p.kick == GOAL {
        // Off a post it goes some other way than its weight takes it.
        if (ball.x - POSTS).abs() < 0.45 && p.phase == LIVE {
            let near = (ball.z.abs() - 2.82).abs() < 0.30 && ball.y > BAR - 0.3 || (ball.y - 3.05).abs() < 0.30 && ball.z.abs() < 3.1;
            if near && (v.x - p.goes).abs() > 1.2 && p.goes != 0.0 {
                p.how = POST;
            }
        }
        p.goes = v.x;
        if ball.x >= POSTS + 0.10 {
            let good = ball.z.abs() < 2.82 && ball.y > BAR;
            if !good && p.how != POST {
                p.how = if ball.z.abs() < 2.82 { SHORT } else { WIDE_OF_IT };
            }
            pig.b.dead = 1;
            return Says::Over(if good { GOOD } else { MISSED }, p.line);
        }
        let done = flight::low(&pig.t) < 0.02 || ball.z.abs() > WIDE + 3.0 || p.clock > 12.0 || v.x < 0.5 && ball.x > p.line + 5.0;
        if done {
            if p.how != POST {
                p.how = SHORT;
            }
            pig.b.dead = 1;
            return Says::Over(MISSED, p.line);
        }
        return Says::GoesOn;
    }
    let grounds = flight::low(&pig.t) + (v.y * dt).min(0.0) < 0.012;
    let held = grips.iter().any(|x| x.g.kind != ON_PLAYER);
    let beyond = ball.x > END || ball.x > LINE && grounds && !touched;
    if beyond {
        pig.b.dead = 1;
        return Says::Over(TOUCHBACK, ball.x);
    }
    if ball.z.abs() > WIDE && (grounds || ball.z.abs() > WIDE + 1.5) {
        pig.b.dead = 1;
        let at = ball.x.min(LINE - YARD);
        return Says::Over(if off(p) && !touched { ASTRAY } else { RETURN }, at);
    }
    // A hand of those who punted it on it is enough: there it is dead.
    if p.kick == PUNT && p.hands_on & 1 != 0 && !touched {
        (pig.b.dead, p.how) = (1, DEAD_THERE);
        return Says::Over(if ball.x > LINE { TOUCHBACK } else { RETURN }, ball.x);
    }
    p.knelt = if pig.b.state == LOOSE && !held && v.length() < 0.5 { p.knelt + dt } else { 0.0 };
    if p.knelt > 1.6 && !men.iter().any(|m| m.a.mode == UP && level(m.com - ball).length() < 1.6) || p.clock > 17.0 {
        pig.b.dead = 1;
        return Says::Over(RETURN, ball.x);
    }
    if p.clock > 9.0 && pig.b.state == LOOSE && pig.b.clock > 6.0 {
        // (They lie on it, and nobody has it: whoever is nearest.)
        let who = men.iter().min_by(|a, b| a.com.distance(ball).total_cmp(&b.com.distance(ball))).map_or(1, |m| m.a.team);
        pig.b.dead = 1;
        return Says::Over(if who == 0 && (touched || off(p) && ball.x > p.line + 9.0) { KEPT } else { RETURN }, ball.x);
    }
    if grounds && pig.b.state == THROWN {
        (pig.b.state, pig.b.clock) = (LOOSE, 0.0);
    }
    Says::GoesOn
}

/// Whether it is a play with a kick in it that went as one.
pub fn kicked(p: &Play) -> bool {
    p.kick != 0 && p.struck != 0
}

/// Whoever is to kick it, as long as nobody has.
pub fn ready(p: &Play) -> bool {
    p.kick != 0 && p.struck == 0 && matches!(p.phase, SET | LIVE)
}

/// How far it was brought back (yards), if it was.
pub fn back(p: &Play) -> Option<i32> {
    (p.kick != 0 && p.fielded != 0 && matches!(p.result, RETURN | RETURNED | TACKLED | crate::play::FUMBLE)).then(|| ((p.fielded_at - (p.start + p.gain)) / YARD).round() as i32)
}

/// What the ball is to be at the start of it, if it doesn't begin in somebody's hands.
pub fn lies(p: &Play) -> Option<(Ball, Transform)> {
    stands(p).map(|at| (Ball { state: PLACED, live: 1, ..Default::default() }, Transform { pos: at, rot: upright(), scale: 1.0 }))
}

/// Nobody goes on with a kick after the play.
pub fn over(p: &Play) -> bool {
    p.phase == OVER
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::play::NO_TIME;

    /// Club 1 has the ball on its own 40; the kick ends like this, so many yards from the line.
    fn after(kick: u32, result: u32, at: f32, change: impl Fn(&mut Play)) -> Play {
        let line = -10.0 * YARD;
        let mut p = Play { club: 1, kick, struck: 1, line, start: line, down: 4, first: line + 6.0 * YARD, quarter: 1, left: 60.0, result, ..Default::default() };
        change(&mut p);
        let at = p.line + at * YARD;
        seven::whistle(&mut p, at);
        p
    }
    /// Whose it is, on which yard line from their own goal, and whether it is kicked off.
    fn next(p: &Play) -> (u32, i32, u32) {
        (p.then_club, (p.then_spot / YARD).round() as i32 + 50, p.then_kick)
    }

    #[test]
    fn whose_ball_it_is_after_a_kick() {
        assert_eq!(next(&after(PUNT, RETURN, 45.0, |_| ())), (0, 15, 0));
        assert_eq!(next(&after(PUNT, TOUCHBACK, 62.0, |_| ())), (0, 20, 0));
        assert_eq!(next(&after(OFF, TOUCHBACK, 62.0, |p| p.line = KICKS_FROM)), (0, 25, 0));
        assert_eq!(next(&after(OFF, ASTRAY, 40.0, |p| p.line = KICKS_FROM)), (0, 40, 0));
        // They have it again themselves, on the spot.
        let p = after(ONSIDE, KEPT, 12.0, |p| p.line = KICKS_FROM);
        assert_eq!((next(&p), p.then_down), ((1, 47, 0), 1));
        // Three, and they kick off; or the others have it where it was kicked, or on their twenty.
        let p = after(GOAL, GOOD, 0.0, |p| p.line = 20.0 * YARD);
        assert_eq!((p.score, next(&p)), ([0, 3], (1, 35, OFF)));
        let far = after(GOAL, MISSED, 0.0, |p| (p.line, p.spot) = (15.0 * YARD, [15.0 * YARD - HOLDS, 0.0]));
        assert_eq!((far.score, next(&far)), ([0; 2], (0, 43, 0)));
        assert_eq!(next(&after(GOAL, MISSED, 0.0, |p| (p.line, p.spot) = (45.0 * YARD, [45.0 * YARD - HOLDS, 0.0]))), (0, 20, 0));
    }

    #[test]
    fn a_try_is_worth_one_or_two() {
        let tries = |kick: u32, result: u32| { let p = after(kick, result, 0.0, |p| (p.tries, p.struck) = (1, (kick != 0) as u32)); (p.score, next(&p)) };
        assert_eq!(tries(GOAL, GOOD), ([0, 1], (1, 35, OFF)));
        assert_eq!(tries(GOAL, MISSED), ([0, 0], (1, 35, OFF)));
        assert_eq!(tries(0, TOUCHDOWN), ([0, 2], (1, 35, OFF)));
        assert_eq!(tries(0, TACKLED), ([0, 0], (1, 35, OFF)));
        assert_eq!(tries(0, RETURNED), ([2, 0], (1, 35, OFF)));
        let _ = NO_TIME;
    }

    #[test]
    fn they_know_when_to_kick() {
        let s = Stands { leg: [84.0, 84.0], at: 30, down: 4, togo: 7, quarter: 2, left: 200.0, behind: 0 };
        assert_eq!(fourth(&s, 0.9, 0.5), PUNT);
        assert_eq!(fourth(&Stands { down: 3, ..s }, 0.9, 0.5), 0);
        assert_eq!(fourth(&Stands { at: 80, ..s }, 0.9, 0.5), GOAL);
        // Three points down with nothing left: from anywhere that can be reached, on any down.
        assert_eq!(fourth(&Stands { at: 72, down: 1, quarter: 4, left: 4.0, behind: 3, ..s }, 0.9, 0.5), GOAL);
        assert_eq!(fourth(&Stands { at: 80, quarter: 4, left: 60.0, behind: 6, ..s }, 0.9, 0.5), 0, "three are no use");
        // The better the leg, the farther; and the farther, the harder.
        assert!(longest(95.0) > longest(75.0) + 4);
        assert!(chance(84.0, 84.0, 30) > chance(84.0, 84.0, 45) && chance(84.0, 95.0, 45) > chance(84.0, 70.0, 45));
        assert_eq!(chance(70.0, 90.0, 70), 0.0);
        assert!(two(4, -2, 0.5, 0.0) && !two(1, -2, 0.0, 0.0) && short(4, 60.0, 5, 0.5, 0.0) && !short(2, 60.0, 5, 0.0, 0.0));
    }
}
