//! Those who are there so that no pass comes down: how they read a ball that is on its way, when they go for it and when
//! they only take care that nobody else has it.
//!
//! At first everybody goes by what the throw looked like; then they see how it flies. How soon, and how well, is up to
//! their intelligence: a ball that comes down short is a gift to the clever, and goes by the others.

use crate::fight::{self, takes};
use crate::body::top_speed;
use crate::craft::{of, settles};
use crate::flight::{self, CHEST_HIGH};
use crate::mind::{self, Order, ahead_of};
use crate::play::{Man, Pig, Play, WIDE};
use crate::seven::{self, END, Place};
use crate::traits::{AWARENESS, COVERAGE, HANDS, INTELLIGENCE, Job};
use crate::{DOWN, UP};
use glam::Vec3;
use russet_core::components::Rng;
use russet_core::muscle::level;

/// What somebody makes of a pass that comes ([`crate::Athlete::reads`]).
pub const HAWKS: u32 = 1;
pub const SPOILS: u32 = 2;

// What somebody is there for ([`crate::Athlete::duty`]).
pub const MAN: u32 = 0;
/// A zone under the deep ones; one of the deep ones, that nobody gets behind.
pub const ZONE: u32 = 1;
pub const DEEP: u32 = 2;

// What the whole of them play.
pub const MAN_FREE: u32 = 0;
pub const COVER_2: u32 = 1;
pub const COVER_3: u32 = 2;
pub const BLITZ: u32 = 3;
/// Four of them deep, and only with eleven.
pub const QUARTERS: u32 = 4;
// (What follows is made of the same things: somebody else comes, somebody from the line drops back, or they share it out
// another way. All of it only with eleven.)
/// Nobody deep, and six come.
pub const COVER_0: u32 = 5;
/// Like cover 2, but the one in the middle goes all the way back between the two.
pub const TAMPA_2: u32 = 6;
/// Man to man under two deep ones.
pub const TWO_MAN: u32 = 7;
/// Man to man, one deep, and one who waits for whatever comes across the middle.
pub const ROBBER: u32 = 8;
/// Quarters on the strong side, cover 2 on the other.
pub const COVER_6: u32 = 9;
/// Three come and eight stay.
pub const DROP_EIGHT: u32 = 10;
/// Nobody gets behind them, whatever it costs.
pub const PREVENT: u32 = 11;
/// Five come, but not the five one thinks.
pub const FIRE_ZONE: u32 = 12;
pub const NICKEL: u32 = 13;
pub const CORNER: u32 = 14;
pub const SAFETY: u32 = 15;
/// Everybody comes who isn't on somebody wide.
pub const HOUSE: u32 = 16;
/// One of them only looks after the passer.
pub const SPY: u32 = 17;
pub const GOAL_LINE: u32 = 18;
pub const CALLS: [&str; 19] = [
    "MAN FREE", "COVER 2", "COVER 3", "BLITZ", "QUARTERS", "COVER 0", "TAMPA 2", "TWO MAN", "ROBBER", "COVER 6", "DROP EIGHT", "PREVENT", "FIRE ZONE", "NICKEL BLITZ", "CORNER BLITZ", "SAFETY BLITZ", "ALL OUT BLITZ",
    "QB SPY", "GOAL LINE",
];
/// Each in two or three words, and what it is above all.
pub const ABOUT: [(&str, &str); 19] = [
    ("ONE DEEP", "MAN"), ("TWO DEEP", "ZONE"), ("THREE DEEP", "ZONE"), ("SIX RUSH", "BLITZ"), ("FOUR DEEP", "ZONE"), ("NOBODY DEEP, SIX RUSH", "BLITZ"), ("MIKE DEEP MIDDLE", "ZONE"), ("TWO DEEP OVER MAN", "MAN"),
    ("ONE JUMPS THE MIDDLE", "MAN"), ("HALF QUARTERS, HALF 2", "ZONE"), ("THREE RUSH", "ZONE"), ("EVERYBODY DEEP", "ZONE"), ("FIVE RUSH, END DROPS", "BLITZ"), ("SLOT CORNER COMES", "BLITZ"), ("WIDE CORNER COMES", "BLITZ"),
    ("STRONG SAFETY COMES", "BLITZ"), ("SEVEN RUSH", "BLITZ"), ("ONE ON THE QB", "MAN"), ("ALL DEFENDERS CLOSE", "MAN"),
];
/// Whether they stand close to those they have to themselves.
pub fn presses(k: u32) -> bool {
    matches!(k, MAN_FREE | BLITZ | COVER_0 | ROBBER | TWO_MAN | HOUSE | GOAL_LINE)
}

/// Which of those that are played much the same it is this time.
fn kin(p: &Play, k: u32) -> u32 {
    let mut rng = Rng::stream(((p.seed as u64) << 18) ^ ((p.count as u64) << 3), "front");
    let (need, goal) = (p.first - p.line, seven::GOAL - p.line);
    if (need < 1.6 && p.down >= 3 || goal < 2.8) && rng.f32() < 0.55 {
        return GOAL_LINE;
    }
    let last = crate::pace::late(p) && p.left < 30.0 || need > 16.0;
    let bold = p.likes(1 - p.club.min(1))[crate::cast::BLITZ];
    let odds: &[(u32, f32)] = match k {
        MAN_FREE if need > 6.5 => &[(MAN_FREE, 0.34), (ROBBER, 0.26), (TWO_MAN, 0.30), (SPY, 0.10)],
        MAN_FREE => &[(MAN_FREE, 0.55), (ROBBER, 0.25), (TWO_MAN, 0.10), (SPY, 0.10)],
        COVER_2 => &[(COVER_2, 0.50), (TAMPA_2, 0.50)],
        COVER_3 if need > 8.0 => &[(COVER_3, 0.60), (DROP_EIGHT, 0.40)],
        COVER_3 => &[(COVER_3, 0.92), (DROP_EIGHT, 0.08)],
        QUARTERS => &[(QUARTERS, 0.55), (COVER_6, 0.45)],
        BLITZ if bold > 0.6 => &[(BLITZ, 0.22), (COVER_0, 0.16), (FIRE_ZONE, 0.16), (NICKEL, 0.14), (CORNER, 0.10), (SAFETY, 0.12), (HOUSE, 0.10)],
        BLITZ => &[(BLITZ, 0.30), (COVER_0, 0.06), (FIRE_ZONE, 0.28), (NICKEL, 0.14), (CORNER, 0.08), (SAFETY, 0.12), (HOUSE, 0.02)],
        _ => return k,
    };
    if last && matches!(k, QUARTERS | COVER_3 | COVER_2) && rng.f32() < 0.5 {
        return PREVENT;
    }
    let mut u = rng.f32();
    for (k, o) in odds {
        if u < *o {
            return *k;
        }
        u -= o;
    }
    k
}

/// What they call: more to be safe the further the others have to go, and more against the short one near the line.
pub fn pick(p: &Play, rng: &mut Rng) -> u32 {
    let k = family(p, rng);
    if p.eleven != 0 { kin(p, k) } else { k }
}
fn family(p: &Play, rng: &mut Rng) -> u32 {
    let need = p.first - p.line;
    let odds = if p.down >= 3 && need > 6.5 { [0.30, 0.20, 0.34, 0.16] } else if need < 3.5 { [0.45, 0.10, 0.20, 0.25] } else { [0.40, 0.14, 0.28, 0.18] };
    // (How often somebody more comes is up to whoever calls it; the rest is shared out as it was.)
    let l = p.likes(1 - p.club.min(1));
    let comes = odds[3] * (0.30 + 1.40 * l[crate::cast::BLITZ]);
    let man = 0.80 + 0.40 * l[crate::cast::PRESS];
    let odds = [odds[0] * man, odds[1], odds[2], 0.0];
    let k = (1.0 - comes) / odds.iter().sum::<f32>();
    let odds = [odds[0] * k, odds[1] * k, odds[2] * k, comes];
    let mut u = rng.f32();
    if p.eleven != 0 && u < if need > 6.5 { 0.26 } else { 0.14 } {
        return QUARTERS;
    }
    if p.eleven != 0 {
        u = rng.f32();
    }
    for (k, o) in odds.into_iter().enumerate() {
        if u < o {
            return k as u32;
        }
        u -= o;
    }
    MAN_FREE
}

/// Gives everybody in the lineup what they have to do in it.
pub fn assign(p: &Play, out: &mut [Place]) {
    let [left, right, slot] = seven::COVERS;
    // Which side of the field the slot is on.
    let s = if p.flip == 0 { 1.0 } else { -1.0 };
    let has = |k: u32, duty: u32, zone: [f32; 3]| (k, duty, zone);
    let all: Vec<(u32, u32, [f32; 3])> = match p.cover {
        COVER_2 => vec![
            has(left, ZONE, [4.5, -14.5, 5.0]),
            has(right, ZONE, [4.5, 14.5, 5.0]),
            has(slot, DEEP, [13.0, s * 10.5, 12.0]),
            has(seven::DEEP, DEEP, [13.0, -s * 10.5, 12.0]),
            has(seven::BACKER, ZONE, [6.5, 0.0, 8.5]),
        ],
        COVER_3 => vec![
            has(left, DEEP, [13.0, -15.5, 7.5]),
            has(right, DEEP, [13.0, 15.5, 7.5]),
            has(seven::DEEP, DEEP, [14.0, 0.0, 8.5]),
            has(slot, ZONE, [6.0, s * 8.0, 8.0]),
            has(seven::BACKER, ZONE, [6.0, -s * 6.0, 8.0]),
        ],
        _ => vec![has(seven::DEEP, DEEP, [13.0, 0.0, 30.0])],
    };
    for (k, duty, zone) in all {
        for l in out.iter_mut().filter(|l| l.slot == k && l.job != Job::Rusher) {
            (l.duty, l.zone) = (duty, zone);
            if duty != MAN {
                l.marks = None;
            }
            // (They don't tell, but they can't be everywhere: whoever has it deep doesn't stand on the line.)
            if duty == DEEP {
                l.at.x = l.at.x.max(p.line + if k == seven::DEEP { 11.0 } else { 6.0 }).min(END - 1.5);
                if k != seven::DEEP || p.cover == COVER_2 {
                    l.at.z += (zone[1] - l.at.z) * 0.35;
                }
            }
        }
    }
}

/// Whoever may catch a pass.
fn catches(x: &Man) -> bool {
    x.a.team == 0 && (x.a.job == Job::Receiver as u32 || x.a.job == Job::Runner as u32) && x.a.mode != DOWN
}

/// Two who cover men that cross each other's way: the clever ones swap them, and nobody has to run round anybody.
pub fn talk(men: &mut [Man], p: &Play) {
    let on = |m: &Man| m.a.team == 1 && m.a.duty == MAN && m.a.mode == UP && m.a.job != Job::Rusher as u32;
    if p.clock < 0.5 || men.iter().all(|m| m.a.carries == 0) {
        return;
    }
    for i in 0..men.len() {
        for k in i + 1..men.len() {
            let (a, b) = (&men[i], &men[k]);
            if !on(a) || !on(b) || of(a, INTELLIGENCE) + of(b, INTELLIGENCE) < 1.28 {
                continue;
            }
            let (Some(x), Some(y)) = (men.iter().find(|m| m.is(a.a.mark)), men.iter().find(|m| m.is(b.a.mark))) else { continue };
            if level(x.com - y.com).length() > 2.6 {
                continue;
            }
            let far = |d: &Man, r: &Man| level(d.com + d.vel * 0.3 - r.com - r.vel * 0.3).length();
            if far(a, x).max(far(b, y)) > far(a, y).max(far(b, x)) + 0.9 {
                let (one, other) = (a.a.mark, b.a.mark);
                (men[i].a.mark, men[k].a.mark) = (other, one);
            }
        }
    }
}

/// What somebody who defends does while the passer still has the ball.
pub fn stays(men: &[Man], i: usize, p: &Play) -> Order {
    if men[i].a.duty == MAN { man(men, i, p) } else { zone(men, i, p) }
}

/// Whom the passer is about to throw to, if `m` can tell: his arm is back, and he looks there.
fn betrays<'a>(men: &'a [Man], m: &Man) -> Option<&'a Man> {
    let q = men.iter().find(|x| x.a.carries != 0 && x.a.team == 0 && x.a.throws > 0.02)?;
    let late = 0.05 + 0.30 * (1.0 - reader(m));
    if q.a.throws < late || reader(m) < 0.25 {
        return None;
    }
    men.iter().find(|x| x.is(q.a.target))
}

/// Stays with whom it covers: between him and the goal and a little inside of him, near enough for a hand and not so near
/// that they run into each other. The clever ones know where he is going before he does, and lean on whoever is behind them.
pub fn man(men: &[Man], i: usize, p: &Play) -> Order {
    let m = &men[i];
    let Some(r) = men.iter().find(|x| x.is(m.a.mark)) else { return if m.a.zone[0] > 0.0 { zone(men, i, p) } else { Order::default() } };
    if r.a.job == Job::Passer as u32 && r.a.carries != 0 && r.a.team == 0 {
        // The passer is his: a few steps behind the line, wherever that one goes along it, and up to him once he runs.
        let soon = level(r.com + r.vel * (0.15 + 0.25 * of(m, INTELLIGENCE)));
        let runs = r.vel.x > 2.0 || soon.x > p.line - 2.0;
        let to = if runs { soon + Vec3::X * 0.6 } else { Vec3::new(p.line + 4.2, 0.0, soon.z) };
        return heads(m, to, Vec3::new(0.0, 0.0, r.vel.z * 0.7), top_speed(&m.a));
    }
    let (good, smart) = (of(m, COVERAGE), of(m, INTELLIGENCE));
    let tells = ((smart - 0.55) / 0.40).clamp(0.0, 1.0);
    let pace = top_speed(&m.a);
    let gap = level(r.com - m.com);
    // Whom he stays in for: nothing to cover, but somewhere to be.
    if r.a.job == Job::Runner as u32 && p.clock > 1.3 && r.com.x < p.line + 0.5 && smart > 0.6 {
        return heads(m, Vec3::new(p.line + 5.5, 0.0, (m.com.z * 0.5).clamp(-5.0, 5.0)), Vec3::ZERO, pace);
    }
    // It sees what the receiver did a moment ago.
    let late = 0.32 - 0.26 * good;
    let v = level(r.vel);
    let at = level(r.com) - v * late + v * (0.20 + 0.12 * tells);
    // Somebody deep on this side: then it can be the one underneath, on the side of the ball.
    let help = tells > 0.3 && men.iter().any(|x| x.a.team == 1 && x.a.duty == DEEP && !x.is(crate::grip::id(m.e)) && x.a.mode == UP && x.com.x > r.com.x + 2.5 && (x.com.z - r.com.z).abs() < 11.0);
    let inside = Vec3::new(0.0, 0.0, -r.com.z.signum()) * if r.com.z.abs() > 4.0 { 0.60 } else { 0.25 };
    let deep = r.com.x - p.line;
    let mut over = 1.5 - 0.9 * good;
    if help {
        over *= 0.35;
    } else if deep < 3.0 && gap.length() > 2.0 {
        // (As long as he comes at it there is no hurry to turn.)
        over += 1.1;
    }
    // Behind him already: not after him, but to where he will be.
    let beaten = v.x > 3.0 && r.com.x > m.com.x + 0.4 && gap.length() > 1.4;
    let mut to = if beaten { level(r.com) + v * (0.35 + 0.10 * gap.length()).min(0.9) + inside * 0.6 } else { at + Vec3::X * over + inside };
    // Where he breaks, if his body has given it away ([`crate::craft`]): right or wrong, that is where it goes.
    if p.clock < m.a.hinted {
        to += Vec3::new(m.a.hint[0], 0.0, m.a.hint[1]) * (1.0 + 0.7 * tells) * ((m.a.hinted - p.clock) * 5.0).min(1.0);
    } else if settles(&r.a, p.line) && r.a.next + 1 >= r.a.places && v.length() < 3.5 {
        // (He has sat down: up to him, on the side of the ball.)
        to = level(r.com) + (at_passer(men, p) - level(r.com)).normalize_or_zero() * 0.45 * tells + Vec3::X * 0.55 * (1.0 - tells);
    }
    if betrays(men, m).is_some_and(|x| x.is(m.a.mark)) {
        // It comes to him, now: in front of him.
        let there = ahead_of(r, 0.45);
        to = to.lerp(there + (at_passer(men, p) - there).normalize_or_zero() * 0.55 + inside * 0.4, 0.75 * reader(m));
    }
    let d = to - level(m.com);
    let mut v = v * 0.92 + d * (2.2 + 1.6 * good);
    // Not through him.
    if gap.length() < 0.85 {
        let way = gap.normalize_or_zero();
        let into = (v - level(r.vel)).dot(way);
        v -= way * into.max(0.0) * (0.5 + 0.5 * smart);
    }
    let go = v * (pace / v.length().max(pace));
    let back = go.x > 0.0 && gap.length() > 2.5 && go.length() < 0.6 * pace;
    Order { go, sprint: go.length() > 0.7 * pace, face: if back || go.length() < 1.0 { gap } else { Vec3::ZERO }, ..Default::default() }
}

fn at_passer(men: &[Man], p: &Play) -> Vec3 {
    men.iter().find(|x| x.a.carries != 0).map_or(Vec3::new(p.line - 6.0, 0.0, 0.0), |x| level(x.com))
}

/// To a place that moves like this, with both eyes on the passer.
fn heads(m: &Man, to: Vec3, with: Vec3, pace: f32) -> Order {
    let d = to - level(m.com);
    let go = (with + d * 2.4).clamp_length_max(pace);
    let turns = go.x > 0.6 * go.length() && go.length() > 0.70 * pace;
    Order { go, sprint: go.length() > 0.72 * pace, face: if turns { Vec3::ZERO } else { Vec3::NEG_X }, ..Default::default() }
}

/// In a zone: whoever comes into it is its own as long as they are in it. The deep ones let nobody behind them; those
/// under them stand in the way between the passer and whoever is nearest, and hand on whoever goes deep.
pub fn zone(men: &[Man], i: usize, p: &Play) -> Order {
    let m = &men[i];
    let pace = top_speed(&m.a);
    let (good, smart, reads) = (of(m, COVERAGE), of(m, INTELLIGENCE), reader(m));
    let [depth, across, wide] = m.a.zone;
    let mut home = Vec3::new((p.line + depth).min(END - 2.5), 0.0, across);
    let passer = at_passer(men, p);
    // Where they will be in a moment, as well as it can tell.
    let soon = |r: &Man| if smart > 0.62 { ahead_of(r, 0.10 + 0.25 * reads) } else { level(r.com + r.vel * 0.10) };
    let mut with = Vec3::ZERO;
    let side = |q: Vec3| (q.z - across).abs() / wide.max(1.0);
    if m.a.duty == DEEP {
        let all: Vec<(Vec3, Vec3)> = men.iter().filter(|x| catches(x)).map(|x| (soon(x), level(x.vel))).collect();
        let last = all.iter().map(|q| q.0.x).fold(p.line, f32::max);
        // The deepest of those who are in it or about to be.
        let own = all.iter().copied().filter(|q| side(q.0) < 1.2).max_by(|(a, _), (b, _)| (a.x - 3.0 * side(*a)).total_cmp(&(b.x - 3.0 * side(*b))));
        match own.filter(|q| q.0.x > p.line + depth - 9.5) {
            Some((q, v)) => {
                // A second one, as deep: between the two.
                let two = all.iter().map(|x| x.0).filter(|x| side(*x) < 1.1 && (x.z - q.z).abs() > 2.5 && x.x > q.x - 4.0).min_by(|a, b| (a.z - q.z).abs().total_cmp(&(b.z - q.z).abs()));
                let z = two.map_or(q.z, |t| q.z + (t.z - q.z) * 0.42);
                // (Alone with him it is right on him, a little deeper; between two it needs the time.)
                let cushion = if two.is_some() { 3.4 - 1.4 * good } else { (2.5 - 1.7 * good).max(0.6) + 0.10 * (v.x - 6.0).max(0.0) };
                with = Vec3::new(v.x.max(-2.0), 0.0, if two.is_some() { 0.3 * v.z } else { v.z }) * (0.80 + 0.15 * good);
                home = Vec3::new((q.x + cushion).max(home.x - 5.5), 0.0, (z + (across - z) * 0.12).clamp(across - wide, across + wide));
            }
            None => home.x = home.x.max(last + 3.5),
        }
        home.x = home.x.min(END - 2.0);
    } else {
        let deep = p.line + depth;
        // (Whoever is through it is for those behind it, if somebody is there.)
        let cared = |r: &Man| men.iter().any(|x| x.a.team == 1 && x.a.duty == DEEP && x.a.mode == UP && x.com.x > r.com.x + 0.8 && (r.com.z - x.com.z).abs() < 5.5);
        let own = men.iter().filter(|x| catches(x) && x.com.x > p.line - 2.5).map(|r| (r, soon(r))).filter(|(r, q)| side(*q) < 1.15 && (q.x < deep + 5.0 || !cared(r) && q.x < deep + 14.0)).min_by(|a, b| {
            let far = |(r, q): &(&Man, Vec3)| (*q - home).length() + 0.8 * level(r.com - m.com).length() - if q.x > p.line + 2.0 { 1.5 } else { 0.0 };
            far(a).total_cmp(&far(b))
        });
        if let Some((r, q)) = own {
            with = level(r.vel) * (0.70 + 0.25 * good);
            // In his way to the ball, near enough to be there when it is.
            let lane = (passer - q).normalize_or(Vec3::NEG_X);
            let near = q + lane * (0.9 + 0.8 * reads) * 0.8 + Vec3::X * (0.7 * (1.0 - reads));
            // (Not drawn up to the line by whoever stays short: he can have those few steps.)
            let x = near.x.max(p.line + 1.0 + 0.30 * depth);
            if near.x < x {
                with.x = 0.0;
            }
            home = Vec3::new(x, 0.0, near.z.clamp(across - wide, across + wide));
        }
    }
    if let Some(r) = betrays(men, m) {
        // The ball goes there next: on the way already.
        let there = ahead_of(r, 0.5);
        if (there - level(m.com)).length() < 9.0 {
            let to = if m.a.duty == DEEP { there + Vec3::X * 0.8 } else { there + (passer - there).normalize_or_zero() * 0.6 };
            home = home.lerp(to, 0.7 * reads);
        }
    }
    home.z = home.z.clamp(-WIDE + 1.0, WIDE - 1.0);
    if home.x > END - 2.1 {
        with.x = with.x.min(0.0);
    }
    heads(m, home, with, pace)
}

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
        let mut o = seven::contest(men, i, pig, pace, Some(cut.map_or((read.at, read.left), |c| (c.0, c.1))));
        // (With him right there it is no time to try and catch it, unless one's hands are as good as his.)
        if seven::foes(men, 1, m.com).is_some_and(|(far, k)| far < 0.95 && of(&men[k], HANDS) > of(m, HANDS) - 0.08) {
            o.swats = true;
        }
        return Some(o);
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
    if let Some((at, t, _)) = cut && him.is_none_or(|r| takes(r, at) > t + 0.25 + 0.6 * (0.9 - of(m, HANDS)).max(0.0) || level(r.com + r.vel * t - at).length() > 1.8) {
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
    men[i].a.reads = if sure + guess > 0.85 { HAWKS } else { SPOILS };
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
    if up > 1.80 {
        fight::hop(&mut o, fight::goes_up(m, t, up));
    }
    o
}
