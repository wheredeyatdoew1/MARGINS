//! What receivers and those who cover them know of their trade: how a route is run and how one gets loose on it, what
//! to do where it ends, how to stay with somebody without running him over, and whether a pass is there to be had or
//! only to be spoiled. How well it is done is up to awareness, coverage and intelligence.

use crate::body::top_speed;
use crate::flight::THROWN;
use crate::grip::id;
use crate::mind::{self, Order, ahead_of, along};
use crate::moves::nimble;
use crate::play::{FLAGS, LIVE, Man, Pig, Play, WIDE};
use crate::seven::{self, END, YARD};
use crate::traits::{AWARENESS, COVERAGE, HANDS, INTELLIGENCE, Job, STRENGTH};
use crate::{DOWN, LEAP, UP};
use glam::{Quat, Vec3};
use russet_core::components::Rng;
use russet_core::muscle::level;

/// What somebody makes of a pass that comes ([`crate::Athlete::reads`]).
pub const HAWKS: u32 = 1;
pub const SPOILS: u32 = 2;

fn of(m: &Man, trait_: usize) -> f32 {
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
    let near = closest(men, i);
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
    let craft = 0.45 * nimble(&m.a) + 0.55 * of(m, INTELLIGENCE);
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
        let mates = men.iter().filter(|x| x.a.team == m.a.team && !x.is(id(m.e)) && (1..=seven::RUNNER).contains(&x.a.slot)).map(|x| level(ahead_of(x, 0.5) - q).length()).fold(9.0f32, f32::min);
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

/// Stays with whom it covers: a little inside of him and between him and the goal, near enough for a hand and not so
/// near that they run into each other. The clever ones know where he is going before he does.
pub fn cover(men: &[Man], i: usize, p: &Play) -> Order {
    let m = &men[i];
    let Some(r) = men.iter().find(|x| x.is(m.a.mark)) else { return Order::default() };
    let (good, smart) = (of(m, COVERAGE), of(m, INTELLIGENCE));
    // It sees what the receiver did a moment ago.
    let late = 0.34 - 0.24 * good;
    let at = level(r.com) - level(r.vel) * late + level(r.vel) * 0.22;
    let inside = Vec3::new(0.0, 0.0, -r.com.z.signum()) * if r.com.z.abs() > 4.0 { 0.60 } else { 0.25 };
    let over = Vec3::X * (1.6 - 0.8 * good);
    let mut to = at + over + inside;
    // Where he breaks, if it can tell from how he runs.
    if r.a.next + 1 < r.a.places && r.a.next < 3 {
        let (a, b) = (r.a.path[r.a.next as usize], r.a.path[r.a.next as usize + 1]);
        let left = (Vec3::new(a[0], 0.0, a[1]) - level(r.com)).length();
        let turn = Vec3::new(b[0] - a[0], 0.0, b[1] - a[1]).normalize_or_zero();
        let tells = ((smart - 0.55) / 0.40).clamp(0.0, 1.0);
        to += turn * 1.1 * tells * (1.0 - left / 3.5).max(0.0);
    }
    let pace = top_speed(&m.a);
    let d = to - level(m.com);
    let mut v = level(r.vel) * 0.88 + d * 2.4;
    // Not through him.
    let gap = level(r.com - m.com);
    if gap.length() < 0.85 {
        let way = gap.normalize_or_zero();
        let into = (v - level(r.vel)).dot(way);
        v -= way * into.max(0.0) * (0.5 + 0.5 * smart);
    }
    let go = v * (pace / v.length().max(pace));
    let back = go.x > 0.0 && gap.length() > 2.5 && go.length() < 0.6 * pace;
    let _ = p;
    Order { go, sprint: go.length() > 0.7 * pace, face: if back || go.length() < 1.0 { gap } else { Vec3::ZERO }, ..Default::default() }
}

/// A pass is on its way to whom `i` covers, or near it: is it there to be had?
pub fn reads(men: &mut [Man], i: usize, pig: &Pig, rng: &mut Rng) {
    if men[i].a.reads != 0 {
        return;
    }
    let aim = level(Vec3::from_array(pig.b.aim));
    let left = (pig.b.after - pig.b.clock).max(0.0);
    let eta = |x: &Man| (level(x.com - aim).length() - 0.55).max(0.0) / top_speed(&x.a);
    let m = &men[i];
    let him = men.iter().find(|x| x.is(pig.b.to));
    let ahead = him.map_or(1.0, |r| eta(r) - eta(m));
    // In front of him as the ball sees it.
    let way = level(pig.v.lin).normalize_or(Vec3::X);
    let before = him.map_or(1.0, |r| level(r.com - m.com).dot(way)).clamp(-1.0, 1.5);
    let sure = 1.6 * ahead + 0.45 * before + 1.9 * (of(m, HANDS) - 0.80) + if eta(m) < left { 0.10 } else { -0.8 };
    let guess = (rng.f32() - 0.5) * 1.6 * (1.0 - 0.5 * (of(m, INTELLIGENCE) + of(m, AWARENESS)));
    men[i].a.reads = if sure + guess > 0.75 { HAWKS } else { SPOILS };
}

/// Not first at the ball: next to whoever is, without touching him before it comes, and then a hand through it.
pub fn spoil(men: &[Man], i: usize, pig: &Pig, pace: f32) -> Order {
    let m = &men[i];
    let aim = level(Vec3::from_array(pig.b.aim));
    let left = pig.b.after - pig.b.clock;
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

fn flag(p: &mut Play, against: u32, x: f32, whom: crate::Id) {
    (p.flag, p.flag_at, p.flagged) = (against, x, whom);
    p.tally[FLAGS] += 1;
}

/// Pass interference: somebody covers a man, the ball is still on its way, and he is hit or held up before it is there.
pub fn watch(men: &[Man], pig: &Pig, p: &mut Play, held: impl Fn(crate::Id) -> bool) {
    let b = &pig.b;
    if p.flag != 0 || p.phase != LIVE || b.state != THROWN || b.touched != 0 || b.dead != 0 || b.live != 0 {
        return;
    }
    let left = b.after - b.clock;
    let Some(r) = men.iter().find(|m| m.is(b.to) && m.a.team == 0) else { return };
    let aim = level(Vec3::from_array(b.aim));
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
        _ => return false,
    }
    p.stands = 1;
    true
}

/// Whether somebody runs a route.
pub fn runs(m: &Man, p: &Play) -> bool {
    m.a.job == Job::Receiver as u32 || p.drill == crate::play::MATCH && m.a.slot == seven::RUNNER
}
