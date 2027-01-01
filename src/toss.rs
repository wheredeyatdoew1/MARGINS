//! The ball from one to another underarm: a lateral in the open, a pitch to whoever runs outside, or put right into the
//! arms of somebody who comes by. One that is drawn that way flies to where the hands are, like a snap ([`crate::snap`]),
//! and whoever drops it, or isn't on their feet for it, has left it to anybody. Any other is a throw like any: it goes to
//! where whoever gets it should be by then, as well as whoever throws it can, and nobody has it before it is in their hands.

use crate::fingers::Shape;
use crate::flight::{self, Ball, HELD, LOOSE, THROWN};
use crate::grip::{self, Held, ON_PLAYER, id};
use crate::play::{FUMBLES, LATERALS, LIVE, MATCH, Man, Pig, Play};
use crate::traits::{ACCURACY, HANDS, TUP};
use crate::{FALL, LEAP, NOBODY, UP, body, eleven};
use glam::{Quat, Vec3};
use russet_core::components::{Rng, Velocity};
use russet_core::ecs::World;
use russet_core::muscle::{capped, level, vector};
use russet_core::rigid::{Collider, RigidBody};
use russet_core::turn::Turn;

/// How long the arm swings before it goes (s): not long, nobody waits for it. And how long it hangs in the air after.
const SWING: f32 = 0.13;
const HANDS_IT: f32 = 0.05;
const AFTER: f32 = 0.22;
/// How fast it goes (m/s), and how long it takes at the least (s).
const FAST: f32 = 9.5;
const LEAST: f32 = 0.10;
/// How far one goes at all (m), and from how near it is put into the arms rather than thrown.
pub const FAR: f32 = 17.0;
pub const NEAR: f32 = 1.55;

/// Whether it is on its way through the air.
pub fn flies(p: &Play) -> bool {
    p.toss > 0.0
}

/// Which way somebody of this team runs with the ball (x).
fn on(team: u32) -> f32 {
    if team == 0 { 1.0 } else { -1.0 }
}

/// Who would get it from `i` just now: the nearest of theirs who is on their feet and not in front of him.
pub fn to_whom(men: &[Man], i: usize, p: &Play) -> Option<usize> {
    let m = &men[i];
    let goes = on(m.a.team);
    // (Whoever it is drawn for, if he is there for it.)
    if m.a.team == 0 && let Some(k) = crate::design::next(men, p).filter(|k| may(men, i, *k, p)) {
        return Some(k);
    }
    // (Behind the line it may go forward too, as long as nobody has thrown it: best to somebody a pass may go to.)
    let flips = p.kick == 0 && m.a.team == 0 && p.passed == 0;
    men.iter().enumerate().filter(|(k, x)| *k != i && x.a.team == m.a.team && x.a.mode == UP && x.a.footing > 0.3 && x.a.fits < 0.0).filter_map(|(k, x)| {
        let d = level(x.com - m.com);
        let t = d.length() / FAST + SWING;
        let there = d + level(x.vel) * t;
        // (Level with him is good enough: it is the ball that may not go forward.)
        let back = there.x * goes < 0.35 && d.x * goes < 0.9;
        let flip = flips && m.com.x + there.x < p.line - 0.2 && d.length() < 9.0;
        // (Those from the line only if nobody else is about as near.)
        let own = if eleven::lineman(x.a.slot) && x.a.team == 0 && p.kick == 0 { 1.5 } else { 0.0 };
        (d.length() < FAR && (back || flip)).then_some((k, d.length() + own + if back { 0.0 } else { 2.0 }))
    }).min_by(|a, b| a.1.total_cmp(&b.1)).map(|x| x.0)
}

/// Whether it may go from `i` to `r` just now: not too far, and not forward but behind the line.
pub fn may(men: &[Man], i: usize, r: usize, p: &Play) -> bool {
    let (m, x) = (&men[i], &men[r]);
    let d = level(x.com - m.com);
    let there = d + level(x.vel) * (d.length() / FAST + SWING);
    let goes = on(m.a.team);
    let back = there.x * goes < 0.35 && d.x * goes < 0.9;
    i != r && x.a.mode == UP && x.a.footing > 0.3 && d.length() < FAR && (back || p.kick == 0 && m.a.team == 0 && p.passed == 0 && m.com.x + there.x < p.line - 0.2 && d.length() < 11.0)
}

/// Whether he still can: with somebody on him, or on the way down, but not once he lies there.
pub fn can(m: &Man, p: &Play) -> bool {
    p.phase == LIVE && p.drill == MATCH && p.toss == 0.0 && m.a.carries != 0 && m.a.throws < 0.0 && matches!(m.a.mode, UP | LEAP | FALL) && !crate::play::is_down(m)
}

/// From where it comes, as whoever is to get it sees it: no further round than arms go.
fn from(m: &Man, ball: Vec3) -> Vec3 {
    let ahead = Vec3::new(m.a.ahead[0], 0.0, m.a.ahead[1]);
    let d = level(ball - m.com).normalize_or(ahead);
    let turn = libm::atan2f(ahead.cross(d).y, ahead.dot(d)).clamp(-1.5, 1.5);
    Quat::from_axis_angle(Vec3::Y, turn) * ahead
}

/// Where a hand of whoever gets it waits for it.
pub fn waits(m: &Man, ball: Vec3, z: f32) -> (Vec3, Shape) {
    let d = from(m, ball);
    let across = Vec3::new(-d.z, 0.0, d.x);
    (m.chest() + d * (m.size.deep + 0.50 * m.size.arm) - Vec3::Y * 0.16 + across * z * 0.085, Shape::Wide)
}

/// The arm it leaves: back beside the hip, and through low. Where the hand is to be, from the shoulder on.
pub fn arm(p: &Play, m: &Man, to: Vec3) -> Option<Vec3> {
    if !m.is(p.toss_by) || p.toss == 0.0 && p.tossed_for > AFTER {
        return None;
    }
    // (0: it begins, 1: it is gone, and on for a moment.)
    let u = if p.toss < 0.0 { 1.0 + p.toss / SWING } else { 1.0 + p.tossed_for / AFTER };
    let way = level(to - m.com).normalize_or(Vec3::new(m.a.ahead[0], 0.0, m.a.ahead[1]));
    Some(way * (0.50 * u - 0.14).min(0.46) - Vec3::Y * (0.46 - 0.22 * (u - 0.6).max(0.0)))
}

/// From how near it is laid into the hands, and nothing can go wrong but what always can (m).
const LAID: f32 = 1.15;

/// Thrown underarm, and then it is up to everybody who is there: at the chest of `to`, who runs on meanwhile, less well
/// the further it is, and by somebody who is held, hit or falling.
fn flung(w: &mut World, men: &mut [Man], pig: &mut Pig, p: &mut Play, a: usize, b: usize, rng: u64) {
    let (m, r) = (&men[a], &men[b]);
    let ball = pig.t.pos;
    // (It gets there when they do.)
    let mut t = 0.25;
    let mut at = r.chest();
    for _ in 0..4 {
        at = r.chest() + level(r.vel) * t - Vec3::Y * 0.10;
        t = (level(at - ball).length() / FAST).max(0.24);
    }
    let mut own = Rng::stream(rng, "lateral");
    let good = 0.5 * (m.a.live[ACCURACY] + m.a.live[HANDS]) / 99.0;
    let calm = (1.0 - 0.9 * m.a.live[TUP] / 99.0) * (0.55 * m.n.held.min(2.0) + 0.40 * (m.a.jolt / 2.0).min(1.5) + 0.5 * !m.feet() as u32 as f32);
    let off = (0.05 + 0.030 * level(at - ball).length()) * (1.55 - good) * (1.0 + calm);
    let mut one = || (own.f32() + own.f32() - 1.0) * 2.0 * off;
    let at = at + Vec3::new(one(), 0.7 * one(), one());
    let v = flight::throw(ball, at, t, 1.0 / 120.0);
    let nose = level(v).normalize_or(Vec3::X);
    (pig.v, pig.b) = (Velocity { lin: v, ang: nose * 9.0 }, Ball { state: THROWN, from: p.toss_by, to: p.toss_to, aim: at.to_array(), after: t, live: 1, tight: 0.8, ..Default::default() });
    w.insert(pig.e, pig.v);
    if let Some(c) = w.get_mut::<Collider>(pig.e) {
        c.mask = grip::ball_mask(Some(men[a].a.slot));
    }
    for m in men.iter_mut() {
        let much = (0.035 + 0.16 * (1.0 - m.a.live[HANDS] / 99.0)) * 1.1;
        (m.a.miss, m.a.catch, m.a.reads) = ([0; 3].map(|_| (own.f32() + own.f32() - 1.0) * much), 0, 0);
    }
    p.toss = 0.0;
}

/// It is anybody's now.
fn lost(w: &mut World, men: &mut [Man], pig: &mut Pig, p: &mut Play, b: Option<usize>, v: Vec3) {
    let by = p.toss_by;
    pig.v = Velocity { lin: v, ang: Vec3::new(6.0, 3.0, 11.0) };
    pig.b = Ball { state: LOOSE, live: 1, from: by, ..Default::default() };
    if let Some(b) = b {
        (men[b].a.carries, men[b].a.secure, men[b].a.sore) = (0, 0.0, [0.30; 2]);
    }
    (p.toss, p.lost) = (0.0, 1);
    p.tally[FUMBLES] += 1;
    w.insert(pig.e, pig.v);
    if let Some(c) = w.get_mut::<Collider>(pig.e) {
        c.mask = u32::MAX;
    }
    if let Some(x) = w.get_mut::<RigidBody>(pig.e) {
        x.restitution = 0.45;
    }
}

/// One step of it. As long as it flies whoever it is for counts as the one who has it ([`Man::a`]), but for his hands.
pub fn step(w: &mut World, men: &mut [Man], grips: &mut Vec<Held>, pig: &mut Pig, p: &mut Play, rng: u64, dt: f32) {
    p.tossed_for += dt;
    let find = |men: &[Man], who: crate::Id| men.iter().position(|m| m.is(who));
    if p.toss == 0.0 {
        let Some((i, k)) = men.iter().enumerate().find_map(|(i, m)| m.o.toss.filter(|k| *k != i && can(m, p)).map(|k| (i, k))) else { return };
        let near = level(men[k].com - men[i].com).length() < NEAR;
        (p.toss, p.toss_by, p.toss_to, p.tossed_for) = (if near { -HANDS_IT } else { -SWING }, id(men[i].e), id(men[k].e), 0.0);
        return;
    }
    let (Some(a), Some(b)) = (find(men, p.toss_by), find(men, p.toss_to)) else {
        p.toss = 0.0;
        return;
    };
    let ball = pig.t.pos;
    if p.toss < 0.0 {
        if men[a].a.carries == 0 || crate::play::is_down(&men[a]) || p.phase != LIVE {
            // (Too late for it.)
            (p.toss, p.tossed_for) = (0.0, 9.0);
            return;
        }
        p.toss += dt;
        if p.toss < 0.0 {
            return;
        }
        // Out of the hand.
        let me = p.toss_by;
        grips.retain(|x| {
            let his = x.g.by == me && x.g.kind != ON_PLAYER;
            if his {
                w.despawn(x.e);
            }
            !his
        });
        (men[a].a.carries, men[a].a.secure, men[a].a.swaps, men[a].a.sore) = (0, 0.0, -1.0, [0.6; 2]);
        let far = level(men[b].com - ball).length();
        p.tally[LATERALS] += (far > NEAR) as u32;
        p.laterals += 1;
        p.ran = 1;
        (p.tossed_for, p.stuck, p.unsure) = (0.0, 0.0, NOBODY);
        let drawn = men[a].a.team == 0 && crate::design::next(men, p) == Some(b);
        eleven::gone(men, p, a, b);
        if p.human == me {
            p.human = p.toss_to;
        }
        if !drawn && far > LAID {
            return flung(w, men, pig, p, a, b, rng);
        }
        let r = &mut men[b].a;
        (r.carries, r.secure, r.side, r.swaps, r.throws) = (1, 0.0, r.left.min(1) ^ 1, -1.0, -1.0);
        pig.b = Ball { state: HELD, from: me, live: 1, ..Default::default() };
        p.toss = (far / FAST).max(LEAST);
    }
    p.toss -= dt;
    let left = p.toss.max(0.0);
    let m = &men[b];
    if p.phase != LIVE || !matches!(m.a.mode, UP | LEAP) {
        // Nobody there for it any more: on it goes.
        let v = pig.v.lin * 0.8;
        return lost(w, men, pig, p, Some(b), v);
    }
    // Somebody of the others in the way of it: off his hand, or his chest.
    let team = m.a.team;
    let hit = left > dt && p.tossed_for > 0.05 && men.iter().any(|f| f.a.team != team && matches!(f.a.mode, UP | LEAP) && (f.chest().distance(ball) < 0.36 || (0..2).any(|k| f.b[body::hand(k)].x.pos.distance(ball) < 0.15)));
    if hit {
        let v = level(pig.v.lin) * 0.25 + Vec3::Y * 1.8;
        return lost(w, men, pig, p, Some(b), v);
    }
    let (l, r) = (waits(m, ball, -1.0).0, waits(m, ball, 1.0).0);
    let to = (l + r) * 0.5 + m.vel * dt;
    if left <= dt {
        let mut own = Rng::stream(rng, "toss");
        // (The worse his hands, and the more somebody is on him, the sooner it goes through them: never often.)
        let risk = 0.004 + 0.05 * (1.0 - m.a.live[HANDS] / 99.0) + 0.05 * m.n.held.min(2.0) + 0.02 * (m.a.jolt - 0.6).clamp(0.0, 2.0);
        if own.f32() < risk {
            let v = level(pig.v.lin) * 0.35 + Vec3::new(own.f32() - 0.5, 1.4, own.f32() - 0.5) * 1.5;
            return lost(w, men, pig, p, Some(b), v);
        }
        p.toss = 0.0;
        pig.b = Ball { state: HELD, ..Default::default() };
        let m = &mut men[b];
        let hands = [0, 1].map(|k| m.b[body::hand(k)].x.pos);
        for k in 0..2 {
            if hands[k].distance(ball) < 0.45 || k == m.a.side.min(1) as usize {
                grip::gets(w, (m.e, &m.a, &m.b), k, (pig.e, &pig.t));
            }
        }
        (m.a.carries, m.a.secure) = (1, 0.0);
        pig.v.lin = m.vel;
        w.insert(pig.e, pig.v);
        if let Some(c) = w.get_mut::<Collider>(pig.e) {
            c.mask = grip::ball_mask(Some(m.a.slot));
        }
        grip::all(w, grips);
        return;
    }
    let mut v = (to - ball) / left;
    v.y += 0.5 * body::G * left;
    // (End over end hardly at all: it is laid out there.)
    let was = pig.t.rot * Vec3::X;
    let nose = level(v).normalize_or(Vec3::X);
    let off = <Quat as Turn>::arc(was, nose * if nose.dot(was) < 0.0 { -1.0 } else { 1.0 });
    pig.v = Velocity { lin: v, ang: capped(vector(off) * 20.0, 18.0) + nose * 9.0 };
    w.insert(pig.e, pig.v);
    if let Some(c) = w.get_mut::<Collider>(pig.e) {
        c.mask = 0;
    }
}
