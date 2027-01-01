//! A game nobody watches, worked out play by play in a moment: from what the people can do and how they feel, with
//! about the numbers that matches come to when they are really played.

use super::people::{Person, Uid};
use super::record::{End, Kick, NONE, Snap};
use crate::cast::{self, Likes};
use crate::kicks;
use super::staff::{Coach, Role};
use crate::traits::*;
use crate::wear;
use russet_core::components::Rng;
use serde::{Deserialize, Serialize};

/// One side: everybody who is dressed, in the order of [`super::SHEET`], and what its coaches like to do.
pub struct Side<'a> {
    pub men: Vec<&'a Person>,
    pub likes: Likes,
}

/// What these coaches like to do.
pub fn likes(staff: &[Coach]) -> Likes {
    let of = |r: Role, k: usize| staff.iter().find(|c| c.role == r).map_or(0.5, |c| c.dials[k]);
    let (h, o, d, s) = (Role::Head, Role::Offense, Role::Defense, Role::Special);
    [of(h, 0), of(h, 2), of(h, 3), of(h, 1), of(o, 0), of(o, 1), of(o, 2), of(d, 0), of(d, 1), of(s, 0), of(s, 1), of(s, 2), of(s, 3), 1.0]
}

impl<'a> Side<'a> {
    pub fn new(men: Vec<&'a Person>, staff: &[Coach]) -> Side<'a> {
        Side { men, likes: likes(staff) }
    }
}

/// Where they are among the eleven who attack. Those who defend are counted the same way ([`Today::holds`]): the line, the one
/// in the middle, the free safety, the corners, the strong safety.
const LINE: [usize; 5] = [0, 1, 7, 8, 9];
const BACK: usize = 2;
const PASSER: usize = 3;
const WIDE: [usize; 3] = [4, 5, 6];
const TIGHT: usize = 10;

/// What everybody has today: rolled once for each trait of each person.
#[derive(Clone)]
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
    /// Those who defend, in the places of the others.
    fn holds(&self) -> Today {
        Today(self.0.iter().skip(wear::HOLDS).take(11).copied().collect())
    }
    /// The same people so far into a game: legs go, sooner for those who have less in them; the break gives some of it back.
    fn later(&self, quarter: u32) -> Today {
        let gone = [0.0, 0.0, 0.40, 0.30, 0.80][quarter.min(4) as usize];
        Today(self.0.iter().map(|r| {
            let mut r = *r;
            let less = gone * 11.0 * (1.0 - r[STAMINA] / PEAK);
            [SPEED, AGILITY, COVERAGE, RUSH, ROUTES, BLOCKING].into_iter().for_each(|k| r[k] = (r[k] - less).max(8.0));
            r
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
pub const TUNED: Tuning = Tuning { passes: 0.50, caught: 0.415, sacks: 0.052, picks: 0.026, drops: 0.018, catch: 16.6, run: 3.4, breaks: 0.05, lost: 0.026, clock: 10.3 };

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
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct From {
    pub score: [u32; 2],
    pub quarter: u32,
    pub left: f32,
    pub side: usize,
    pub at: i32,
    pub down: u32,
    pub togo: i32,
    pub opened: usize,
    /// `side` kicks off next ([`Kick::Off`]), or has its try after a touchdown ([`Kick::Two`]).
    pub next: Kick,
}

pub fn kick_off(long: f32, rng: &mut Rng) -> From {
    let opened = (rng.next_u64() >> 63) as usize;
    From { score: [0; 2], quarter: 1, left: long, side: 1 - opened, at: 35, down: 1, togo: 10, opened, next: Kick::Off }
}

/// Between two plays: what is left of the clock, and what a quarter that is over brings. True: that was the last play.
fn goes_on(f: &mut From, extra: &mut bool, must: bool, long: f32, rng: &mut Rng) -> bool {
    if *extra {
        return f.score[0] != f.score[1];
    }
    // (A try is still played.)
    if f.left > 0.0 || f.next == Kick::Two {
        return false;
    }
    f.quarter += 1;
    f.left = long;
    if f.quarter == 3 {
        (f.side, f.at, f.down, f.togo, f.next) = (f.opened, 35, 1, 10, Kick::Off);
    } else if f.quarter > 4 {
        f.quarter = 4;
        f.left = 0.0;
        if !must || f.score[0] != f.score[1] {
            return true;
        }
        // (First to score, from the middle of the field.)
        *extra = true;
        (f.side, f.at, f.down, f.togo, f.next) = ((rng.next_u64() >> 63) as usize, 50, 1, 10, Kick::No);
    }
    false
}

/// Plays it to its end; `must`: somebody has to win; `long`: a quarter (s). Home is favoured by a little.
pub fn play(sides: &[Side; 2], f: From, must: bool, long: f32, rng: &mut Rng) -> Vec<Snap> {
    script(sides, f, must, long, rng).into_iter().map(|x| x.0).collect()
}

/// The same with how each play leaves it.
pub fn script(sides: &[Side; 2], mut f: From, must: bool, long: f32, rng: &mut Rng) -> Vec<(Snap, From)> {
    let fresh = [Today::roll(&sides[0], rng), Today::roll(&sides[1], rng)];
    let who = [0, 1].map(|c| Who { ids: sides[c].men.iter().map(|p| p.uid).collect(), likes: sides[c].likes });
    let mut day = fresh.clone();
    // (Which quarter that is, and how often each has thrown since the last break.)
    let (mut then, mut thrown) = (0, [0u32; 2]);
    let mut out: Vec<(Snap, From)> = Vec::new();
    let mut extra = false;
    for _ in 0..2400 {
        if then != f.quarter {
            if f.quarter == 3 {
                thrown = [0; 2];
            }
            then = f.quarter;
            day = [fresh[0].later(then), fresh[1].later(then)];
        }
        let s = one(&who, &day, &mut f, &mut thrown, extra, Wants::Any, rng);
        let over = goes_on(&mut f, &mut extra, must, long, rng);
        out.push((s, f));
        if over {
            break;
        }
    }
    out
}

/// Who somebody is by the place they have, and what their coaches like.
struct Who {
    ids: Vec<Uid>,
    likes: Likes,
}

/// What is called already, before anybody has thought about it.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Wants {
    #[default]
    Any,
    Run,
    Pass,
    /// One of the kicks ([`kicks::PUNT`] and the rest).
    Kick(u32),
}

/// One side of a match that is on the field just now: what everybody has left, by their place, and who that is.
pub struct Now {
    pub rows: Vec<Row>,
    pub ids: Vec<Uid>,
    pub likes: Likes,
}

/// The next play alone, with those who are on the field now.
pub fn next(now: [Now; 2], f: &mut From, wants: Wants, rng: &mut Rng) -> Snap {
    let [a, b] = now;
    let day = [Today(a.rows), Today(b.rows)];
    one(&[Who { ids: a.ids, likes: a.likes }, Who { ids: b.ids, likes: b.likes }], &day, f, &mut [0; 2], false, wants, rng)
}

/// A play: what it came to, and in `f` how it goes on from there.
fn one(sides: &[Who; 2], day: &[Today; 2], f: &mut From, thrown: &mut [u32; 2], extra: bool, wants: Wants, rng: &mut Rng) -> Snap {
    let t = TUNED;
    let hold = [day[0].holds(), day[1].holds()];
    let uid = |s: usize, k: usize| -> Uid { sides[s].ids.get(k).copied().unwrap_or(NONE) };
    let (o, d) = (f.side, 1 - f.side);
    let (us, them) = (&sides[o], &sides[d]);
    let (a, b) = (&day[o], &hold[d]);
    // (Somebody who defends, by the place they have there.)
    let foe = |k: usize| uid(d, wear::HOLDS + k);
    let home = if o == 0 { 1.2 } else { -1.2 };
    // The kicker's foot, or the punter's; and the best legs to bring it back of those.
    let foot_of = |foot: usize| [a.of(foot, &[(KICK_POWER, 1.0)]), a.of(foot, &[(KICK_ACCURACY, 1.0)])];
    let (leg, boot) = (foot_of(wear::KICKS), foot_of(wear::PUNTS));
    let backs = [4usize, 5, 6, 27, 28, 15, 16, 17];
    let legs = backs.into_iter().max_by(|x, y| { let l = [(SPEED, 1.0), (AGILITY, 0.6), (HANDS, 0.8)]; day[d].of(*x, &l).total_cmp(&day[d].of(*y, &l)) }).unwrap_or(4);
    let lead = f.score[o] as i32 - f.score[d] as i32;
    let mut s = Snap { quarter: f.quarter as u8, left: f.left, side: o as u8, down: f.down.clamp(1, 4) as u8, togo: f.togo, at: f.at, yards: 0, pass: false, passer: NONE, ball: uid(o, wear::KICKS), stop: NONE, other: NONE, end: End::Tackled, score: f.score, first: false, stopped: false, kick: Kick::No, far: 0, off: 0, caller: 0 };
    if f.next == Kick::Two {
        let two = kicks::two(f.quarter, lead, rng.f32(), us.likes[cast::TWO]);
        if if wants == Wants::Any { two } else { !matches!(wants, Wants::Kick(_)) } {
            s.kick = Kick::Two;
            (s.at, s.togo) = (98, 2);
            s.pass = match wants { Wants::Run => false, Wants::Pass => true, _ => rng.f32() < 0.6 };
            let push = (a.all(&LINE, &[(BLOCKING, 1.0)]) - b.all(&LINE, &[(RUSH, 1.0)])) * 0.006;
            let good = rng.f32() < 0.46 + push;
            let to = if s.pass { *[4, 5, 6, TIGHT].get((rng.next_u64() % 4) as usize).unwrap_or(&4) } else { BACK };
            (s.ball, s.passer) = (uid(o, to), if s.pass { uid(o, PASSER) } else { NONE });
            (s.end, s.yards) = if good { (End::Touchdown, 2) } else if s.pass { (End::Incomplete, 0) } else { (End::Tackled, 1) };
            f.score[o] += 2 * good as u32;
        } else {
            (s.kick, s.at, s.far) = (Kick::Point, 85, kicks::from_there(85));
            s.end = if rng.f32() < kicks::chance(leg[0], leg[1], s.far) { End::Good } else { End::Missed };
            s.off = if s.end == End::Missed { kicks::WIDE_OF_IT as u8 } else { 0 };
            f.score[o] += (s.end == End::Good) as u32;
        }
        s.score = f.score;
        (f.at, f.down, f.togo, f.next) = (35, 1, 10, Kick::Off);
        return s;
    }
    // How far one is brought back, and whether all the way.
    let brings = |rng: &mut Rng, mean: f32, room: i32| -> (i32, bool) {
        let edge = (day[d].of(legs, &[(SPEED, 1.0), (AGILITY, 1.0)]) - hold[o].all(&[BACK, 4, 5, 6, TIGHT], &[(TACKLING, 1.0), (SPEED, 1.0)]) - 4.0) * 0.12;
        let mut y = (mean + edge + bell(rng) * mean * 0.9).max(-2.0);
        if rng.f32() < 0.05 {
            y += 25.0 + rng.f32() * 90.0;
        }
        (y.round() as i32, y.round() as i32 >= room)
    };
    let stops = |rng: &mut Rng| uid(o, wear::HOLDS + [BACK, 4, 5, 6, TIGHT, 9, 9][(rng.next_u64() % 7) as usize]);
    if f.next == Kick::Off {
        f.next = Kick::No;
        let onside = f.at > 25 && kicks::short(f.quarter, f.left, -lead, rng.f32(), us.likes[cast::ONSIDE]);
        let onside = if let Wants::Kick(k) = wants { k == kicks::ONSIDE } else { onside };
        s.kick = if onside { Kick::Onside } else { Kick::Off };
        let u = rng.f32();
        let mut to = (d, 25);
        if onside {
            s.far = 11 + (rng.f32() * 5.0) as i32;
            (s.end, to) = if u < 0.30 { (End::Ours, (o, f.at + s.far)) } else { (End::Back, (d, 100 - f.at - s.far)) };
            s.other = if s.end == End::Back { foe([BACK, 4, 5, 6][(rng.next_u64() % 4) as usize]) } else { NONE };
        } else {
            s.far = (57.0 + (leg[0] - 84.0) * 0.45 + bell(rng) * 6.0) as i32;
            let there = 100 - f.at - s.far;
            if u < 0.02 {
                (s.end, to) = (End::Astray, (d, 40));
            } else if there < 0 && rng.f32() < 0.95 - 0.5 * them.likes[cast::OUT] {
                s.end = End::Touchback;
            } else {
                let (y, house) = brings(rng, 16.0, 100 - there);
                (s.yards, s.other) = (y.max(0).min(100 - there), uid(d, legs));
                if house {
                    s.end = End::House;
                } else {
                    (s.end, s.stop) = (if rng.f32() < 0.012 { End::Ours } else { End::Back }, stops(rng));
                    to = if s.end == End::Ours { (o, 100 - (there + s.yards)) } else { (d, there + s.yards) };
                }
            }
        }
        f.left -= 5.5 * rng.range(0.7, 1.4);
        if s.end == End::House {
            f.score[d] += 6;
            (f.side, f.at, f.next) = (d, 85, Kick::Two);
        } else {
            (f.side, f.at) = (to.0, to.1.clamp(1, 99));
        }
        (f.down, f.togo) = (1, 10.min(100 - f.at));
        s.score = f.score;
        return s;
    }
    let what = kicks::fourth(&kicks::Stands { leg, at: f.at, down: f.down, togo: f.togo, quarter: f.quarter, left: if extra { 200.0 } else { f.left }, behind: -lead }, rng.f32(), us.likes[cast::HEAD_BOLD]);
    // (A punt that never was one.)
    let what = if what == kicks::PUNT && f.togo <= 6 && f.at > 30 && rng.f32() < kicks::fakes(&us.likes) { 0 } else { what };
    let what = match wants { Wants::Any => what, Wants::Kick(k) => k, _ => 0 };
    if what != 0 {
        let held = (b.all(&LINE, &[(RUSH, 1.0)]) - a.all(&LINE, &[(BLOCKING, 1.0)])) * 0.001;
        let blocked = rng.f32() < 0.022 + held;
        let mut to = (d, 100 - f.at);
        if what == kicks::GOAL {
            (s.kick, s.far) = (Kick::Goal, kicks::from_there(f.at));
            // (From where it was kicked, or the twenty.)
            to.1 = (100 - f.at + 7).max(20);
            if blocked {
                s.end = End::Blocked;
            } else if rng.f32() < kicks::chance(leg[0], leg[1], s.far) {
                s.end = End::Good;
                f.score[o] += 3;
                f.next = Kick::Off;
                to = (o, 35);
            } else {
                s.end = End::Missed;
                s.off = if s.far + 2 > kicks::longest(leg[0]) { kicks::SHORT } else if rng.f32() < 0.2 { kicks::POST } else { kicks::WIDE_OF_IT } as u8;
            }
        } else {
            (s.kick, s.ball) = (Kick::Punt, uid(o, wear::PUNTS));
            // (Less leg in it when the goal line is near.)
            s.far = (43.0 + (boot[0] - 84.0) * 0.40 + bell(rng) * 7.0).max(18.0).min((100 - f.at) as f32 - 4.0 + bell(rng) * 8.0) as i32;
            let there = 100 - f.at - s.far;
            let u = rng.f32();
            if blocked {
                (s.end, s.far) = (End::Blocked, 0);
                to.1 = 100 - f.at + 8;
            } else if there <= 0 {
                (s.end, s.far, to.1) = (End::Touchback, 100 - f.at, 20);
            } else if u < 0.18 || there < 8 {
                (s.end, to.1) = (End::Downed, there);
            } else if u < 0.70 - 0.30 * them.likes[cast::OUT] {
                (s.end, s.other, to.1) = (End::Fair, uid(d, legs), there);
            } else {
                let (y, house) = brings(rng, 7.0, 100 - there);
                (s.yards, s.other) = (y.min(100 - there), uid(d, legs));
                if house {
                    s.end = End::House;
                } else {
                    (s.end, s.stop) = (if rng.f32() < 0.02 { End::Ours } else { End::Back }, stops(rng));
                    to = if s.end == End::Ours { (o, 100 - (there + s.yards)) } else { (d, there + s.yards) };
                }
            }
        }
        if s.end == End::Blocked {
            let odds: Vec<(usize, f32)> = LINE.iter().map(|k| (*k, b.of(*k, &[(RUSH, 1.0)]) - 40.0)).collect();
            s.other = foe(pick(rng, &odds));
        }
        f.left -= 6.5 * rng.range(0.7, 1.4);
        if s.end == End::House {
            f.score[d] += 6;
            (to, f.next) = ((d, 85), Kick::Two);
        }
        (f.side, f.at, f.down) = (to.0, to.1.clamp(1, 99), 1);
        f.togo = 10.min(100 - f.at);
        s.score = f.score;
        return s;
    }
    let block = a.all(&LINE, &[(BLOCKING, 2.0), (STRENGTH, 1.0)]);
    let rush = b.all(&LINE, &[(RUSH, 2.0), (STRENGTH, 1.0)]);
    // What is called: down and distance, and what they like.
    let late = f.quarter == 4 && f.left < 150.0;
    let need = -lead;
    let mut urge = t.passes + if f.togo >= 8 { 0.10 } else if f.togo <= 2 { -0.22 } else { 0.0 } + if f.down >= 3 && f.togo > 4 { 0.22 } else { 0.0 };
    if late {
        urge += (need as f32 * 0.03).clamp(-0.35, 0.35);
    }
    // (The one for the attack calls it, or the head coach does; and has it their way only if the other had wanted something else.)
    let l = &us.likes;
    let head = cast::head_calls(l, f.down >= 3 || late, rng.f32());
    let u = rng.f32();
    let would = [(cast::PASS, l[cast::BOLD]), (cast::HEAD_PASS, l[cast::HEAD_BOLD])].map(|(k, bold)| u < (urge + 0.34 * (l[k] - 0.5) + if f.togo <= 2 { 0.14 * (bold - 0.5) } else { 0.0 }).clamp(0.08, 0.94));
    let pass = match wants { Wants::Run => false, Wants::Pass => true, _ => would[head as usize] };
    let far = l[if head { cast::HEAD_DEEP } else { cast::DEEP }];
    s.caller = if !head { 0 } else if would[0] == would[1] { 1 } else { 2 };
    (s.pass, s.ball) = (pass, NONE);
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
        let blitz = rng.f32() < 0.10 + 0.35 * them.likes[cast::BLITZ];
        let pressure = (rush - block) * 0.006 + if blitz { 0.05 } else { 0.0 } - home * 0.003;
        if rng.f32() < (t.sacks + pressure).clamp(0.01, 0.24) {
            yards = -(3.0 + 6.0 * rng.f32()) as i32;
            let odds: Vec<(usize, f32)> = (0..11).map(|k| (k, if LINE.contains(&k) { 1.0 } else if k == BACK { if blitz { 1.2 } else { 0.2 } } else if blitz { 0.15 } else { 0.02 } * (b.of(k, &[(RUSH, 1.0)]) / 80.0).powi(4))).collect();
            (s.stop, s.ball, s.end) = (foe(pick(rng, &odds)), s.passer, End::Sack);
        } else {
            // To whom: whoever has the most room, by their legs and their routes against whoever covers them.
            let mut open: Vec<(usize, f32)> = Vec::new();
            let mut best = Vec::new();
            for (i, k) in WIDE.iter().chain([&TIGHT, &BACK]).enumerate() {
                let c = [4, 5, 6, TIGHT, BACK][i];
                let gets = a.of(*k, &[(SPEED, 1.0), (ROUTES, 1.2), (AGILITY, 0.8)]);
                let stays = b.of(c, &[(COVERAGE, 1.6), (SPEED, 0.8), (AWARENESS, 0.6)]);
                // (Up close they are easier to throw off, and gone if they get by.)
                let edge = gets - stays + bell(rng) * (13.0 + 6.0 * them.likes[cast::PRESS]);
                open.push((*k, ((edge + 22.0) * 0.07).exp() * [1.0, 1.0, 0.95, 0.60, 0.42][i]));
                best.push((*k, c, edge));
            }
            let to = pick(rng, &open);
            let (_, cover, edge) = *best.iter().find(|x| x.0 == to).unwrap_or(&best[0]);
            s.ball = uid(o, to);
            let arm = a.of(PASSER, &[(ACCURACY, 2.0), (RELEASE, 0.6), (AWARENESS, 0.6), (INTELLIGENCE, 0.5), (TUP, if blitz { 1.6 } else { 0.6 })]);
            // (An arm that has thrown a lot since the break.)
            let arm = arm - thrown[o] as f32 * 0.45 * (1.0 - a.of(PASSER, &[(ARM_STAMINA, 1.0)]) / PEAK);
            thrown[o] += 1;
            let hands = a.of(to, &[(HANDS, 1.0)]);
            let deep = rng.f32() < 0.14 + 0.20 * far;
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
                s.stop = foe(if rng.f32() < 0.5 { cover } else { tackler(rng, yards) });
            } else {
                yards = 0;
                let ball_hawk = b.of(cover, &[(COVERAGE, 1.0), (HANDS, 1.0), (AWARENESS, 0.4), (INTELLIGENCE, 0.5)]);
                let bad = (t.picks * (1.0 + (ball_hawk - 78.0) * 0.03 - (arm - 78.0) * 0.03) + if deep { 0.02 } else { 0.0 }).clamp(0.008, 0.16);
                if rng.f32() < bad / (1.0 - good) {
                    s.other = foe(if rng.f32() < 0.7 { cover } else { PASSER });
                    s.end = End::Picked;
                    if rng.f32() < 0.12 {
                        s.end = End::PickSix;
                    }
                } else if rng.f32() < (t.drops * (1.0 + (78.0 - hands) * 0.05)).clamp(0.004, 0.3) / (1.0 - good) {
                    s.end = End::Dropped;
                } else {
                    // (One in seven is caught with a foot on the wrong side.)
                    s.end = if rng.f32() < 0.14 { End::Wide } else { End::Incomplete };
                    if s.end == End::Incomplete && rng.f32() < 0.45 {
                        s.other = foe(cover);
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
        s.stop = foe(tackler(rng, yards));
        s.end = if rng.f32() < 0.09 { End::Out } else { End::Tackled };
    }
    // The ball comes out.
    if matches!(s.end, End::Tackled | End::Out) {
        let who = sides[o].ids.iter().position(|u| *u == s.ball).unwrap_or(BACK);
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
        f.score[o] += 6;
        (f.next, next) = (Kick::Two, (o, 85, 1, 10));
    } else {
        match s.end {
            End::PickSix => {
                f.score[d] += 6;
                (f.next, next) = (Kick::Two, (d, 85, 1, 10));
            }
            End::Picked => {
                let at = f.at + (12.0 + 14.0 * rng.f32()) as i32;
                next = (d, if at >= 100 { 25 } else { 100 - at }, 1, 10);
            }
            End::Lost => next = (d, 100 - (f.at + yards).clamp(1, 99), 1, 10),
            _ if f.at + yards <= 0 => {
                s.end = End::Safety;
                f.score[d] += 2;
                (f.next, next) = (Kick::Off, (o, 20, 1, 10));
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
    (f.side, f.at, f.down, f.togo) = (next.0, next.1.clamp(1, 99), next.2, next.3.max(1));
    // (It stands after a ball on the ground, out of bounds, and when it changes hands.)
    let stands = matches!(s.end, End::Incomplete | End::Dropped | End::Wide | End::Out | End::Touchdown | End::Picked | End::PickSix | End::Lost);
    if !extra {
        f.left -= if stands { t.clock * 0.42 } else { t.clock * 1.32 } * rng.range(0.7, 1.3);
    }
    s
}

/// How much of a game somebody has who is dressed for this place: half of it for those who only attack or defend, little for
/// those who kick, and next to nothing on the bench.
pub fn share(place: usize) -> f32 {
    if place < wear::LEADS { 0.62 } else if place < wear::PLACES { 0.12 } else { 0.16 }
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

#[cfg(test)]
mod tests {
    use super::super::League;
    use super::*;

    /// A score only ever goes up by what there is to be had, whoever kicks is somebody, and what was kicked is in the books.
    #[test]
    fn games_have_kicks_in_them_and_the_points_add_up() {
        let mut l = League::found(11);
        (0..6).for_each(|_| drop(l.advance_week()));
        let mut seen = std::collections::BTreeMap::new();
        let mut n = 0;
        for g in l.games.iter().filter_map(|g| g.played.as_ref()) {
            n += 1;
            let mut was = [0u32; 2];
            for (k, s) in g.snaps.iter().enumerate() {
                let by = [0, 1].map(|c| s.score[c] - was[c]);
                assert!(by[0] == 0 || by[1] == 0, "{s:?}");
                let (up, us) = (by[0] + by[1], s.side as usize);
                let right = match (s.kick, s.end) {
                    (Kick::Goal, End::Good) => by[us] == 3,
                    (Kick::Point, End::Good) => by[us] == 1,
                    (Kick::Two, End::Touchdown) => by[us] == 2,
                    (_, End::Touchdown) => by[us] == 6,
                    (_, End::PickSix | End::House) => by[1 - us] == 6,
                    (_, End::Safety) => by[1 - us] == 2,
                    _ => up == 0,
                };
                assert!(right, "play {k}: {s:?} after {was:?}");
                assert!(!s.kicked() || s.ball != NONE);
                was = s.score;
                *seen.entry(format!("{:?}", s.kick)).or_insert(0) += 1;
                // After six points comes a try, and after that a kick off (unless that was the last of it).
                if up == 6 && let Some(q) = g.snaps.get(k + 1) {
                    assert!(matches!(q.kick, Kick::Point | Kick::Two), "{q:?}");
                }
            }
            assert_eq!(was, g.score);
            let made = g.snaps.iter().filter(|s| s.kick == Kick::Goal && s.end == End::Good).count() as u32;
            assert_eq!((g.lines.values().map(|l| l.goals[0]).sum::<u32>(), g.totals[0].goals[0] + g.totals[1].goals[0]), (made, made));
        }
        assert!(n > 10 && ["Punt", "Goal", "Point", "Off"].iter().all(|k| seen.get(*k).is_some_and(|v| *v > n)), "{n} games: {seen:?}");
    }
}
