//! A game nobody watches, worked out play by play in a moment: from what the people can do and how they feel, with
//! about the numbers that matches come to when they are really played.

use super::people::{Person, Uid};
use super::record::{End, NONE, Snap};
use super::staff::{Coach, Role};
use crate::traits::*;
use crate::wear;
use russet_core::components::Rng;

/// One side: the fifteen as they line up ([`super::PLACES`], then the bench), and what its coaches like to do.
pub struct Side<'a> {
    pub men: Vec<&'a Person>,
    /// How often they throw (0 to 1), and how often far; how often everybody comes, and how close they cover.
    pub pass: f32,
    pub deep: f32,
    pub blitz: f32,
    pub press: f32,
}

impl<'a> Side<'a> {
    pub fn new(men: Vec<&'a Person>, staff: &[Coach]) -> Side<'a> {
        let of = |r: Role, k: usize| staff.iter().find(|c| c.role == r).map_or(0.5, |c| c.dials[k]);
        let own = of(Role::Head, 0);
        let both = |hc: f32, oc: f32| hc * (1.0 - own) + oc * own;
        Side { men, pass: both(of(Role::Head, 2), of(Role::Offense, 1)), deep: both(of(Role::Head, 3), of(Role::Offense, 2)), blitz: of(Role::Defense, 0), press: of(Role::Defense, 1) }
    }
}

/// Where they are in the fifteen.
const LINE: [usize; 5] = [0, 1, 7, 8, 9];
const BACK: usize = 2;
const PASSER: usize = 3;
const WIDE: [usize; 3] = [4, 5, 6];
const TIGHT: usize = 10;

/// What everybody has today: rolled once for each trait of each person.
struct Today(Vec<Row>);

impl Today {
    fn roll(s: &Side, rng: &mut Rng) -> Today {
        Today(s.men.iter().map(|p| {
            let form = (p.form + rng.range(-0.45, 0.45)).clamp(-1.0, 1.0);
            let mut r: Row = std::array::from_fn(|k| p.top[k] - p.gap_now(k) * traits_widen(form) * rng.f32());
            for z in 0..wear::ZONES {
                if p.worn[z] > wear::SLIGHT {
                    wear::costs(&p.worn, z).for_each(|(k, x)| r[k] -= x);
                }
            }
            r.map(|x| x.clamp(8.0, PEAK))
        }).collect())
    }
    fn of(&self, who: usize, list: &[(usize, f32)]) -> f32 {
        let r = &self.0[who.min(self.0.len() - 1)];
        list.iter().map(|(k, w)| r[*k] * w).sum::<f32>() / list.iter().map(|x| x.1).sum::<f32>()
    }
    fn all(&self, who: &[usize], list: &[(usize, f32)]) -> f32 {
        who.iter().map(|w| self.of(*w, list)).sum::<f32>() / who.len() as f32
    }
}

fn traits_widen(form: f32) -> f32 {
    crate::traits::widen(form)
}

/// What a play is made of, tuned to what `margins books` says of matches that are really played.
pub struct Tuning {
    pub passes: f32,
    pub caught: f32,
    pub sacks: f32,
    pub picks: f32,
    pub drops: f32,
    pub catch: f32,
    pub run: f32,
    pub breaks: f32,
    pub lost: f32,
    /// Seconds of the clock for each play.
    pub clock: f32,
}
pub const TUNED: Tuning = Tuning { passes: 0.50, caught: 0.415, sacks: 0.052, picks: 0.026, drops: 0.115, catch: 16.6, run: 3.4, breaks: 0.05, lost: 0.026, clock: 10.3 };

fn bell(rng: &mut Rng) -> f32 {
    (0..4).map(|_| rng.f32()).sum::<f32>() * 0.5 - 1.0
}

fn pick(rng: &mut Rng, odds: &[(usize, f32)]) -> usize {
    let mut u = rng.f32() * odds.iter().map(|o| o.1.max(0.0)).sum::<f32>();
    for (k, o) in odds {
        u -= o.max(0.0);
        if u < 0.0 {
            return *k;
        }
    }
    odds.last().map_or(0, |o| o.0)
}

/// The rest of a game, from the first play or from somewhere in it. `snaps`: what there is of it already.
pub struct From {
    pub score: [u32; 2],
    pub quarter: u32,
    pub left: f32,
    pub side: usize,
    pub at: i32,
    pub down: u32,
    pub togo: i32,
    pub opened: usize,
}

pub fn kick_off(long: f32, rng: &mut Rng) -> From {
    let opened = (rng.next_u64() >> 63) as usize;
    From { score: [0; 2], quarter: 1, left: long, side: opened, at: 25, down: 1, togo: 10, opened }
}

/// Plays it to its end; `must`: somebody has to win; `long`: a quarter (s). Home is favoured by a little.
pub fn play(sides: &[Side; 2], mut f: From, must: bool, long: f32, rng: &mut Rng) -> Vec<Snap> {
    let t = TUNED;
    let day = [Today::roll(&sides[0], rng), Today::roll(&sides[1], rng)];
    let mut out: Vec<Snap> = Vec::new();
    let mut extra = false;
    let uid = |s: usize, k: usize| -> Uid { sides[s].men.get(k).map_or(NONE, |p| p.uid) };
    for _ in 0..2400 {
        let (o, d) = (f.side, 1 - f.side);
        let (us, them) = (&sides[o], &sides[d]);
        let (a, b) = (&day[o], &day[d]);
        let home = if o == 0 { 1.2 } else { -1.2 };
        let block = a.all(&LINE, &[(BLOCKING, 2.0), (STRENGTH, 1.0)]);
        let rush = b.all(&LINE, &[(RUSH, 2.0), (STRENGTH, 1.0)]);
        // What is called: down and distance, and what they like.
        let late = f.quarter == 4 && f.left < 150.0;
        let need = f.score[d] as i32 - f.score[o] as i32;
        let mut wants = t.passes + 0.34 * (us.pass - 0.5) + if f.togo >= 8 { 0.10 } else if f.togo <= 2 { -0.22 } else { 0.0 } + if f.down >= 3 && f.togo > 4 { 0.22 } else { 0.0 };
        if late {
            wants += (need as f32 * 0.03).clamp(-0.35, 0.35);
        }
        let pass = rng.f32() < wants.clamp(0.08, 0.94);
        let mut s = Snap { quarter: f.quarter as u8, left: f.left, side: o as u8, down: f.down as u8, togo: f.togo, at: f.at, yards: 0, pass, passer: NONE, ball: NONE, stop: NONE, other: NONE, end: End::Tackled, score: f.score, first: false, stopped: false };
        let room = 100 - f.at;
        // Who brings somebody down who got so far.
        let tackler = |rng: &mut Rng, far: i32| {
            let odds: Vec<(usize, f32)> = (0..11).map(|k| {
                let near = if LINE.contains(&k) { if far < 3 { 1.6 } else { 0.25 } } else if k == BACK || k == TIGHT { 1.7 } else if far > 8 { 1.5 } else { 0.7 };
                (k, near * (b.of(k, &[(TACKLING, 1.0)]) / 80.0).powi(3))
            }).collect();
            pick(rng, &odds)
        };
        let mut yards;
        if pass {
            s.passer = uid(o, PASSER);
            let blitz = rng.f32() < 0.10 + 0.35 * them.blitz;
            let pressure = (rush - block) * 0.006 + if blitz { 0.05 } else { 0.0 } - home * 0.003;
            if rng.f32() < (t.sacks + pressure).clamp(0.01, 0.24) {
                yards = -(3.0 + 6.0 * rng.f32()) as i32;
                let odds: Vec<(usize, f32)> = (0..11).map(|k| (k, if LINE.contains(&k) { 1.0 } else if k == BACK { if blitz { 1.2 } else { 0.2 } } else if blitz { 0.15 } else { 0.02 } * (b.of(k, &[(RUSH, 1.0)]) / 80.0).powi(4))).collect();
                (s.stop, s.ball, s.end) = (uid(d, pick(rng, &odds)), s.passer, End::Sack);
            } else {
                // To whom: whoever has the most room, by their legs and their routes against whoever covers them.
                let mut open: Vec<(usize, f32)> = Vec::new();
                let mut best = Vec::new();
                for (i, k) in WIDE.iter().chain([&TIGHT, &BACK]).enumerate() {
                    let c = [4, 5, 6, TIGHT, BACK][i];
                    let gets = a.of(*k, &[(SPEED, 1.0), (ROUTES, 1.2), (AGILITY, 0.8)]);
                    let stays = b.of(c, &[(COVERAGE, 1.6), (SPEED, 0.8), (AWARENESS, 0.6)]);
                    let edge = gets - stays + bell(rng) * 16.0;
                    open.push((*k, ((edge + 22.0) * 0.07).exp() * [1.0, 1.0, 0.95, 0.60, 0.42][i]));
                    best.push((*k, c, edge));
                }
                let to = pick(rng, &open);
                let (_, cover, edge) = *best.iter().find(|x| x.0 == to).unwrap_or(&best[0]);
                s.ball = uid(o, to);
                let arm = a.of(PASSER, &[(ACCURACY, 2.0), (RELEASE, 0.6), (AWARENESS, 0.8), (TUP, if blitz { 1.6 } else { 0.6 })]);
                let hands = a.of(to, &[(HANDS, 1.0)]);
                let deep = rng.f32() < 0.14 + 0.20 * us.deep;
                let good = (t.caught + (arm - 78.0) * 0.007 + (hands - 78.0) * 0.003 + edge * 0.005 - pressure * 0.8 - if deep { 0.15 } else { 0.0 } + home * 0.004).clamp(0.12, 0.88);
                let u = rng.f32();
                if u < good {
                    let air = if deep { 17.0 + 15.0 * rng.f32() } else { 1.0 + 11.0 * rng.f32() };
                    let after = (3.0 + edge * 0.10 + bell(rng) * 4.5).max(0.0);
                    let mut y = (air + after) * t.catch / 12.0;
                    if rng.f32() < t.breaks * (1.0 + edge * 0.03).max(0.2) {
                        y += rng.f32() * rng.f32() * 60.0;
                    }
                    yards = y.round() as i32;
                    s.end = if rng.f32() < 0.16 { End::Out } else { End::Tackled };
                    s.stop = uid(d, if rng.f32() < 0.5 { cover } else { tackler(rng, yards) });
                } else {
                    yards = 0;
                    let ball_hawk = b.of(cover, &[(COVERAGE, 1.0), (HANDS, 1.0), (AWARENESS, 0.6)]);
                    let bad = (t.picks * (1.0 + (ball_hawk - 78.0) * 0.03 - (arm - 78.0) * 0.03) + if deep { 0.02 } else { 0.0 }).clamp(0.008, 0.16);
                    if rng.f32() < bad / (1.0 - good) {
                        s.other = uid(d, if rng.f32() < 0.7 { cover } else { PASSER });
                        s.end = End::Picked;
                        if rng.f32() < 0.12 {
                            s.end = End::PickSix;
                        }
                    } else if rng.f32() < (t.drops * (1.0 + (78.0 - hands) * 0.05)).clamp(0.01, 0.3) / (1.0 - good) {
                        s.end = End::Dropped;
                    } else {
                        s.end = End::Incomplete;
                        if rng.f32() < 0.45 {
                            s.other = uid(d, cover);
                        }
                    }
                }
            }
        } else {
            let keeps = rng.f32() < 0.06 + 0.002 * (a.of(PASSER, &[(SPEED, 1.0)]) - 74.0).max(0.0);
            let who = if keeps { PASSER } else { BACK };
            s.ball = uid(o, who);
            let push = block - rush + a.of(TIGHT, &[(BLOCKING, 1.0)]) * 0.15 - b.of(BACK, &[(TACKLING, 1.0)]) * 0.15;
            let legs = a.of(who, &[(SPEED, 1.0), (AGILITY, 1.0), (VISION, 1.2), (STRENGTH, 0.8)]);
            let stops = b.all(&[BACK, TIGHT, PASSER, 4, 5, 6], &[(TACKLING, 1.0)]);
            let mean = t.run + push * 0.07 + (legs - stops) * 0.06 + home * 0.15;
            let mut y = mean - 1.2 + bell(rng) * 6.4;
            if rng.f32() < t.breaks * (1.0 + (legs - stops) * 0.03).clamp(0.2, 2.5) {
                y += 6.0 + rng.f32() * rng.f32() * 70.0;
            }
            yards = (y.round() as i32).max(-5);
            s.stop = uid(d, tackler(rng, yards));
            s.end = if rng.f32() < 0.09 { End::Out } else { End::Tackled };
        }
        // The ball comes out.
        if matches!(s.end, End::Tackled | End::Out) {
            let who = sides[o].men.iter().position(|p| p.uid == s.ball).unwrap_or(BACK);
            if rng.f32() < (t.lost * (1.0 + (78.0 - a.of(who, &[(SECURITY, 1.0)])) * 0.05)).clamp(0.003, 0.08) {
                s.end = if rng.f32() < 0.55 { End::Lost } else { End::Kept };
                s.other = s.stop;
            }
        }
        let made = yards >= room && !matches!(s.end, End::Sack | End::Lost | End::Kept);
        yards = yards.min(room);
        let mut next = (o, f.at + yards, f.down + 1, f.togo - yards);
        if made {
            (s.end, s.first, s.stop) = (End::Touchdown, true, NONE);
            f.score[o] += 7;
            next = (d, 25, 1, 10);
        } else {
            match s.end {
                End::PickSix => {
                    f.score[d] += 7;
                    next = (o, 25, 1, 10);
                }
                End::Picked => {
                    let at = f.at + (12.0 + 14.0 * rng.f32()) as i32;
                    next = (d, if at >= 100 { 25 } else { 100 - at }, 1, 10);
                }
                End::Lost => next = (d, 100 - (f.at + yards).clamp(1, 99), 1, 10),
                _ if f.at + yards <= 0 => {
                    s.end = End::Safety;
                    f.score[d] += 2;
                    next = (d, 25, 1, 10);
                }
                _ if yards >= f.togo => {
                    s.first = true;
                    let at = f.at + yards;
                    next = (o, at, 1, 10.min(100 - at));
                }
                _ if f.down >= 4 => {
                    s.stopped = true;
                    next = (d, 100 - (f.at + yards).clamp(1, 99), 1, 10);
                }
                _ => {}
            }
        }
        (s.yards, s.score) = (yards, f.score);
        out.push(s);
        (f.side, f.at, f.down, f.togo) = (next.0, next.1.clamp(1, 99), next.2, next.3.max(1));
        if extra {
            if f.score[0] != f.score[1] {
                break;
            }
            continue;
        }
        // (It stands after a ball on the ground, out of bounds, and when it changes hands.)
        let stands = matches!(s.end, End::Incomplete | End::Dropped | End::Out | End::Touchdown | End::Picked | End::PickSix | End::Lost);
        f.left -= if stands { t.clock * 0.42 } else { t.clock * 1.32 } * rng.range(0.7, 1.3);
        if f.left <= 0.0 {
            f.quarter += 1;
            f.left = long;
            if f.quarter == 3 {
                (f.side, f.at, f.down, f.togo) = (1 - f.opened, 25, 1, 10);
            } else if f.quarter > 4 {
                f.quarter = 4;
                f.left = 0.0;
                if !must || f.score[0] != f.score[1] {
                    break;
                }
                // (First to score, from the middle of the field.)
                extra = true;
                (f.side, f.at, f.down, f.togo) = ((rng.next_u64() >> 63) as usize, 50, 1, 10);
            }
        }
    }
    out
}

/// What a game leaves on somebody who was on the field for it: about what is left of a match that is really played (most
/// parts of everybody are scratched, a third of them are bad, and one in fifty has come off).
pub fn wears(p: &mut Person, much: f32, rng: &mut Rng) -> Option<usize> {
    let tough = p.usual(TOUGHNESS) / 99.0;
    let mut broke = None;
    for z in 0..wear::ZONES {
        // (How often it gets how far.)
        let steps = [(0.0, 0.0), (0.16, 0.12), (0.64, 0.42), (0.92, 0.72), (0.985, 0.97), (1.0, 1.0)];
        let u = (rng.f32() * (1.25 - 0.40 * tough)).min(1.0);
        let k = steps.windows(2).position(|s| u <= s[1].0).unwrap_or(4);
        let (a, b) = (steps[k], steps[k + 1]);
        let by = (a.1 + (b.1 - a.1) * (u - a.0) / (b.0 - a.0)) * much * if z == 0 { 0.62 } else { 1.0 };
        let was = p.worn[z];
        p.worn[z] = (was * 0.7).max(by).max((was + by * 0.45).min(0.95)).min(1.0);
        if p.worn[z] >= wear::SEVERE && was < wear::SEVERE {
            broke = Some(z);
        }
    }
    broke
}
