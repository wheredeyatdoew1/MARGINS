//! What receivers and those who cover them know of their trade: how a route is run and how one gets loose on it, what
//! to do where it ends, how to stay with somebody without running him over, and whether a pass is there to be had or
//! only to be spoiled. How well it is done is up to awareness, coverage and intelligence.

use crate::body::top_speed;
use crate::flight::{self, CHEST_HIGH, THROWN};
use crate::grip::id;
use crate::mind::{Order, ahead_of, along};
use crate::moves::nimble;
use crate::play::{FLAGS, LIVE, Man, Pig, Play, WIDE};
use crate::seven::{self, END, YARD};
use crate::traits::{COVERAGE, INTELLIGENCE, Job, ROUTES, STRENGTH};
use crate::{DOWN, LEAP, UP};
use glam::{Quat, Vec3};
use russet_core::components::Rng;
use russet_core::muscle::level;

pub(crate) fn of(m: &Man, trait_: usize) -> f32 {
    m.a.live[trait_] / 99.0
}

/// Whoever of the other team is nearest and on their feet: how far, and who.
fn closest(men: &[Man], i: usize) -> Option<(f32, usize)> {
    let me = &men[i];
    men.iter().enumerate().filter(|(_, x)| x.a.team != me.a.team && x.a.mode != DOWN).map(|(k, x)| (level(x.com - me.com).length(), k)).min_by(|a, b| a.0.total_cmp(&b.0))
}

/// Does its last leg come back towards the ball? Then that is where it ends; all others go on for as long as there is
/// field.
pub fn settles(a: &crate::Athlete, from: f32) -> bool {
    let n = a.places.min(4) as usize;
    n > 0 && a.path[n - 1][0] < if n > 1 { a.path[n - 2][0] } else { from } - 0.4
}

/// Runs its route, and gets loose on the way.
pub fn route(men: &mut [Man], i: usize, p: &Play, rng: &mut Rng, dt: f32) -> Order {
    let o = runs_it(men, i, p, rng, dt);
    Order { go: crate::mind::threads(men, i, o.go), ..o }
}

fn runs_it(men: &mut [Man], i: usize, p: &Play, rng: &mut Rng, dt: f32) -> Order {
    let near = closest(men, i);
    leaks(men, i, p, rng, dt);
    let m = &mut men[i];
    m.a.roams = (m.a.roams - dt).max(0.0);
    let top = top_speed(&m.a);
    let (go, done) = along(m, m.a.next as usize, level(m.com), top);
    let last = m.a.next + 1 >= m.a.places;
    let ends = settles(&m.a, p.line);
    // Nowhere left to go, or nothing came of it: somewhere else.
    let waited = p.clock - 2.2 - 0.25 * m.a.places as f32;
    if done && last && (!ends || waited > 1.4 + m.a.plan) || p.clock > 5.0 && m.a.roams <= 0.0 {
        if m.a.roams <= 0.0 {
            roam(men, i, p, rng);
        }
        let m = &men[i];
        let (go, there) = along(m, m.a.next as usize, level(m.com), 0.95 * top);
        return Order { go, sprint: !there, face: if there || go.length() < 1.5 { to_passer(men, i, p) } else { Vec3::ZERO }, ..Default::default() };
    }
    if done && !last {
        m.a.next += 1;
    }
    let m = &men[i];
    let mut o = Order { go, sprint: true, ..Default::default() };
    if done && last {
        o.face = to_passer(men, i, p);
        o.sprint = false;
        return o;
    }
    let Some((far, k)) = near.filter(|x| x.0 < 3.2) else { return o };
    let d = &men[k];
    let next = m.a.path[m.a.next.min(3) as usize];
    let left = Vec3::new(next[0], 0.0, next[1]) - level(m.com);
    let craft = 0.40 * nimble(&m.a) + 0.60 * of(m, ROUTES);
    if !last {
        // The way it is about to break: a step the other way first, for whoever believes it.
        let q = m.a.path[(m.a.next + 1).min(3) as usize];
        let turn = Vec3::new(q[0] - next[0], 0.0, q[1] - next[1]).normalize_or_zero();
        let sharp = 1.0 - turn.dot(left.normalize_or_zero());
        if sharp > 0.25 && (0.7..1.9).contains(&left.length()) && far < 2.6 && m.a.juke < 0.0 && m.a.wait <= 0.0 && rng.f32() < dt * 7.0 * craft {
            o.cut = turn;
        }
    } else if !ends {
        // Nothing but legs left: it slows for a moment as if that was all, and is off again.
        let run = m.com.x - p.line;
        let at = 8.0 + 3.0 * m.a.bend;
        if (at..at + 1.3).contains(&run) && far < 2.4 && m.a.plan < 0.4 + 0.5 * craft {
            o.go *= 0.68;
        }
    }
    // Pressed at the line: to one side and past.
    if p.clock < 0.9 && far < 1.7 && m.a.juke < 0.0 && m.a.wait <= 0.0 && level(d.com - m.com).dot(go) > 0.0 && rng.f32() < dt * 6.0 * craft {
        let side = if (d.com.z - m.com.z).abs() > 0.12 { -(d.com.z - m.com.z).signum() } else { m.a.bend };
        o.cut = Vec3::new(0.25, 0.0, side);
    }
    // A hand against him where it helps: at the break, or shoulder to shoulder.
    let breaks = !last && left.length() < 1.3 || last && far < 0.8;
    // (Once it is thrown, only those who don't think.)
    let flies = !men.iter().any(|x| x.a.carries != 0);
    if far < 0.95 && breaks && m.a.parts <= 0.0 && m.feet() && rng.f32() < dt * 5.0 * if flies { 0.6 * (1.0 - of(m, INTELLIGENCE)) } else { 0.35 + craft } {
        o.parts = Some(k);
    }
    o
}

/// What a receiver's body says before he breaks: a shoulder, a shorter step, a look to where he is going. Good ones keep it
/// to themselves, others show it early.
fn leaks(men: &mut [Man], i: usize, p: &Play, rng: &mut Rng, dt: f32) {
    let m = &mut men[i];
    m.a.leaks = (m.a.leaks - dt).max(0.0);
    let next = m.a.next;
    if next + 1 >= m.a.places.min(4) || p.clock < 0.3 {
        return;
    }
    let good = ((of(m, ROUTES) - 0.50) / 0.45).clamp(0.0, 1.0);
    let turn = next + 1;
    if m.a.told != turn {
        // (Once for each break: whether, and how long before it.)
        let shows = rng.f32() < 0.92 - 0.84 * good;
        (m.a.told, m.a.early) = (turn, if shows { 1.0 + (2.6 - 1.6 * good) * rng.f32() } else { 0.0 });
    }
    let (a, b) = (m.a.path[next as usize], m.a.path[turn as usize]);
    let left = level(Vec3::new(a[0], 0.0, a[1]) - m.com).length();
    if m.a.early > 0.0 && left < m.a.early + 1.1 {
        let way = Vec3::new(b[0] - a[0], 0.0, b[1] - a[1]).normalize_or_zero();
        (m.a.leaks, m.a.early) = (0.45, 0.0);
        let me = id(m.e);
        for d in men.iter_mut().filter(|d| d.a.team == 1 && d.a.mark == me) {
            // Whoever covers him makes something of it: which way he goes, or the other way.
            let good = ((of(d, COVERAGE) - 0.50) / 0.45).clamp(0.0, 1.0);
            let right = rng.f32() < 0.42 + 0.52 * good;
            (d.a.hint, d.a.hinted) = ([way.x, if right { way.z } else { -way.z }], p.clock + 0.55 + 0.25 * good);
        }
    }
}

fn to_passer(men: &[Man], i: usize, p: &Play) -> Vec3 {
    let at = men.iter().find(|x| x.a.carries != 0).map_or(Vec3::new(p.line - 6.0, 0.0, 0.0), |x| level(x.com));
    at - level(men[i].com)
}

/// Another place to be: where nobody is or will be, that the passer can see, and rather deeper than not.
fn roam(men: &mut [Man], i: usize, p: &Play, rng: &mut Rng) {
    let m = &men[i];
    let passer = men.iter().find(|x| x.a.carries != 0).map_or(Vec3::new(p.line - 6.0, 0.0, 0.0), |x| level(x.com));
    let smart = of(m, INTELLIGENCE);
    let me = level(m.com);
    let v = level(m.vel);
    let mut best = (f32::MIN, me);
    for k in 0..26 {
        let u = k as f32;
        let far = if k < 13 { 4.5 } else { 9.0 };
        let q = me + Quat::from_axis_angle(Vec3::Y, u * std::f32::consts::TAU / 13.0) * Vec3::X * far;
        if q.z.abs() > WIDE - 1.2 || q.x > END - 1.5 || q.x < p.line + 1.5 {
            continue;
        }
        let mut worth = 0.0;
        let room = men.iter().filter(|x| x.a.team != m.a.team && x.a.mode != DOWN).map(|x| level(level(x.com + x.vel * 0.5) - q).length()).fold(7.0f32, f32::min);
        worth += room;
        let mates = men.iter().filter(|x| x.a.team == m.a.team && !x.is(id(m.e)) && crate::design::catches(p, x.a.slot)).map(|x| level(ahead_of(x, 0.5) - q).length()).fold(9.0f32, f32::min);
        worth -= (5.0 - mates).max(0.0) * 0.6;
        worth += 0.06 * (q.x - p.line).min(18.0) + if q.x > p.first { 0.7 } else { 0.0 };
        worth -= 0.05 * ((q - passer).length() - 14.0).max(0.0) + 0.03 * (q.z - passer.z).abs();
        worth -= 0.5 * (1.0 - (q - me).normalize_or_zero().dot(v.normalize_or_zero())) * (v.length() / 6.0).min(1.0);
        worth += (rng.f32() - 0.5) * 4.0 * (1.0 - smart);
        if worth > best.0 {
            best = (worth, q);
        }
    }
    let m = &mut men[i];
    (m.a.path[0], m.a.places, m.a.next) = ([best.1.x, best.1.z], 1, 0);
    m.a.roams = 0.75 + 0.5 * rng.f32();
}

/// A push with a hand against whoever covers `i`: he goes one way, the runner the other.
pub fn parts(men: &mut [Man], i: usize, half: &[f32], pig: &Pig, p: &mut Play, rng: &mut Rng, dt: f32) {
    let m = &mut men[i];
    m.a.parts = (m.a.parts - dt).max(0.0);
    let Some(k) = m.o.parts.filter(|_| m.a.parts <= 0.0 && m.a.mode == UP) else { return };
    let (m, d) = (&men[i], &men[k]);
    let to = level(d.chest() - m.chest());
    if to.length() > half[i] + half[k] + 0.62 || d.a.mode != UP {
        return;
    }
    let way = to.normalize_or(Vec3::X);
    let much = (1.05 + 1.5 * of(m, STRENGTH) - 1.1 * of(d, STRENGTH)).clamp(0.5, 1.9) * (90.0 / d.a.mass).clamp(0.7, 1.3);
    let him = &mut men[k];
    for x in him.b.iter_mut() {
        x.v.lin += way * much;
    }
    him.a.footing = (him.a.footing - 0.16 * much).max(0.0);
    let m = &mut men[i];
    for x in m.b.iter_mut() {
        x.v.lin -= way * much * 0.35;
    }
    m.a.parts = 1.7;
    // With the ball in the air somebody looks closely.
    if pig.b.state == THROWN && pig.b.touched == 0 && pig.b.live == 0 && p.flag == 0 && p.phase == LIVE && (level(Vec3::from_array(pig.b.aim)) - level(m.com)).length() < 7.0 && rng.f32() < 0.22 * much {
        flag(p, 1, m.com.x, id(men[k].e));
    }
}

/// How long a hand is out after a push (s of [`crate::Athlete::parts`]).
pub const PUSHES: f32 = 1.48;

/// [`Play::flag`] for a throw from past the line, or a second one: neither of the two teams' numbers.
pub const FORWARD: u32 = 3;

pub(crate) fn flag(p: &mut Play, against: u32, x: f32, whom: crate::Id) {
    (p.flag, p.flag_at, p.flagged) = (against, x, whom);
    p.tally[FLAGS] += 1;
}

/// Pass interference: somebody covers a man, the ball is still on its way, and he is hit or held up before it is there.
pub fn watch(men: &[Man], pig: &Pig, p: &mut Play, held: impl Fn(crate::Id) -> bool) {
    let b = &pig.b;
    if p.flag != 0 || p.phase != LIVE || b.state != THROWN || b.touched != 0 || b.dead != 0 || b.live != 0 {
        return;
    }
    let Some(r) = men.iter().find(|m| m.is(b.to) && m.a.team == 0) else { return };
    // (Where it really comes down: that is where they may both go for it.)
    let (aim, left) = flight::down(pig.t.pos, pig.v.lin, CHEST_HIGH);
    let aim = level(aim);
    // (Nothing to be had there: nothing to take from him. And at the line they may use their hands.)
    if left < 0.10 || (aim - level(r.com)).length() > 6.0 || aim.z.abs() > WIDE + 0.6 || r.com.x < p.line + 0.9 {
        return;
    }
    if held(id(r.e)) {
        return flag(p, 2, r.com.x, id(r.e));
    }
    if r.a.jolt < 1.05 {
        return;
    }
    let by = men.iter().filter(|d| d.a.team == 1 && level(d.chest() - r.chest()).length() < 0.80).min_by(|a, c| level(a.com - r.com).length().total_cmp(&level(c.com - r.com).length()));
    let Some(d) = by else { return };
    // Both of them going for the ball is nobody's fault.
    let plays = left < 0.35 && Vec3::new(d.a.ahead[0], 0.0, d.a.ahead[1]).dot(level(pig.t.pos - d.com).normalize_or_zero()) > 0.35;
    let to = level(r.com - d.com).normalize_or_zero();
    let into = level(d.vel - r.vel).dot(to);
    if !plays && (into > 0.4 || d.a.mode == LEAP) {
        flag(p, 2, r.com.x, id(r.e));
    }
}

/// What a flag comes to, if whoever it was done to is better off with it: true if it stands, and then what is next is
/// written down already.
pub fn settle(p: &mut Play, at: f32) -> bool {
    let turned = matches!(p.result, crate::play::INTERCEPTED | seven::RETURNED) || p.result == crate::play::FUMBLE && p.got == 1;
    let missed = p.result == crate::play::INCOMPLETE;
    match p.flag {
        1 => {
            // By a receiver: ten yards back and the same try again, unless nothing came of it anyway.
            if turned || missed || p.result == seven::SAFETY || !turned && at < p.line {
                return false;
            }
            (p.then_club, p.then_spot, p.then_down, p.then_first) = (p.club, (p.line - 10.0 * YARD).max(-seven::GOAL + 0.5 * (p.line + seven::GOAL)), p.down, p.first);
        }
        2 => {
            // By whoever covered him: the ball is where it happened, and it is first down.
            let spot = if p.flag_at > seven::GOAL { seven::GOAL - YARD } else { p.flag_at };
            if p.result == seven::TOUCHDOWN || !turned && !missed && at >= spot && at >= p.first {
                return false;
            }
            seven::series(p, p.club, spot);
        }
        FORWARD => {
            // From where it left his hand five yards back, and the try is gone. (They only want it if that is worse.)
            let spot = (p.flag_at - 5.0 * YARD).max(-seven::GOAL + 0.5 * YARD);
            if turned || p.result == seven::SAFETY || missed && spot >= p.line || !missed && at <= spot {
                return false;
            }
            if p.down >= 4 {
                seven::series(p, 1 - p.club.min(1), -spot);
            } else {
                (p.then_club, p.then_spot, p.then_down, p.then_first) = (p.club, spot, p.down + 1, p.first);
            }
        }
        _ => return false,
    }
    p.stands = 1;
    true
}

/// Whether somebody runs a route.
pub fn runs(m: &Man, p: &Play) -> bool {
    m.a.job == Job::Receiver as u32 || p.drill == crate::play::MATCH && m.a.slot == seven::RUNNER
}
