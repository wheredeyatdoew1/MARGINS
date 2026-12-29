//! What a player is like, and what comes of it once a play is over: who lies there until they are let
//! up and who shoves people off, who walks away and who has something to settle.

use crate::body::{CHEST, HEAD, hand};
use crate::grip::{TOUCH, line, touch};
use crate::mind::Order;
use crate::play::{AFTER, AWAY_CLEAN, LONGER, Man, NO_TIME, Play};
use crate::traits::STRENGTH;
use crate::{Athlete, DOWN, Id, NOBODY, RISE, UP};
use glam::Vec3;
use russet_core::components::Rng;
use russet_core::grunge::Part;
use russet_core::muscle::level;
use std::collections::HashMap;
use std::sync::LazyLock;

/// Walks away from it.
pub const COOL: u32 = 0;
/// Up before the others, and back to work.
pub const GRITTY: u32 = 1;
/// Lets everyone see it when it went well.
pub const SHOWY: u32 = 2;
/// Doesn't let it go.
pub const HOT: u32 = 3;
pub const NAMES: [&str; 4] = ["COOL", "GRITTY", "SHOWY", "HOT"];

/// What becomes of the ball after the play ([`Athlete::gives`]): the hands just open, it goes up into the
/// stand, or at the head of whoever was in the way.
pub const LETS_GO: u32 = 0;
pub const TO_CROWD: u32 = 1;
pub const AT_HEAD: u32 = 2;
/// Down on the ground before them, hard.
pub const AT_FEET: u32 = 3;

/// So worked up, somebody shoves.
pub const ENOUGH: f32 = 0.6;
/// A shove: hands back, then out; and how long until the next.
pub const DRAWN: f32 = 0.16;
pub const SHOVE: f32 = 0.42;
const PAUSE: f32 = 1.0;
/// From below it takes longer.
const HEAVE: f32 = 1.1;

/// What a hand pushes with (N), while it touches.
fn push(a: &Athlete) -> f32 {
    260.0 + 520.0 * a.live[STRENGTH] / 99.0
}

/// Hands that are out and touch whom they are meant for push them off, as hard as their arms are
/// strong; what they push with pushes them back.
pub fn shoves(men: &mut [Man], parts: &[Part], dt: f32) {
    for i in 0..men.len() {
        let Some(k) = men[i].o.shove.filter(|_| men[i].a.shove >= DRAWN) else { continue };
        let (Some(mine), Some(theirs)) = (&parts[men[i].part].doll, &parts[men[k].part].doll) else { continue };
        let (m, f) = (&men[i], &men[k]);
        let on = (0..2).filter(|side| {
            let h = line(&mine.limbs[hand(*side)], &m.b[hand(*side)]);
            theirs.limbs.iter().zip(&f.b).any(|(l, b)| touch(h, l, b).2 < TOUCH)
        }).count();
        if on == 0 {
            continue;
        }
        let off = level(f.com - m.com).normalize_or(Vec3::new(m.a.ahead[0], 0.0, m.a.ahead[1]));
        // (From below: up, and over to the side.)
        let way = if m.a.mode == DOWN { (off * 0.55 + Vec3::Y).normalize() } else { (off + Vec3::Y * 0.10).normalize() };
        let given = way * push(&m.a) * if m.a.mode == DOWN { 1.6 } else { 1.0 } * on as f32 * dt;
        men[k].b[CHEST].v.lin += given / theirs.limbs[CHEST].mass;
        men[i].b[CHEST].v.lin -= given / mine.limbs[CHEST].mass;
    }
}

/// Who is what by nature: the pilots' tempers, by club and number (robots/crew.json).
static CREW: LazyLock<HashMap<String, u32>> = LazyLock::new(|| {
    let v: serde_json::Value = serde_json::from_str(include_str!("../robots/crew.json")).unwrap_or_default();
    let of = |club: &str| v[club]["men"].as_object().into_iter().flatten().filter_map(|(n, x)| Some((format!("{club}_{n}"), NAMES.iter().position(|t| x["temper"] == **t)? as u32))).collect::<Vec<_>>();
    crate::stage::CLUBS.iter().enumerate().flat_map(|(k, c)| match of(&c.id) {
        l if l.is_empty() => crate::forge::SQUADS[k].iter().filter_map(|(n, _)| Some((format!("{}_{n}", c.id), crate::crew::Look::regular(k, *n).1?))).collect(),
        l => l,
    }).collect()
});

/// What a player in the robot called `name` is like, and how worked up they come.
pub fn draw(rng: &mut Rng, name: &str, own: Option<u32>) -> (u32, f32) {
    // (Drawn either way: what comes after stays the same.)
    let any = match rng.f32() {
        u if u < 0.30 => COOL,
        u if u < 0.52 => GRITTY,
        u if u < 0.72 => SHOWY,
        _ => HOT,
    };
    let t = own.map(|t| t % 4).or_else(|| CREW.get(crate::stage::who(name)).copied()).unwrap_or(any);
    (t, [0.05, 0.25, 0.30, 0.62][t as usize] + 0.20 * rng.f32())
}

/// How much sooner than others it gets up.
pub fn hurry(a: &Athlete) -> f32 {
    if a.temper == GRITTY { 0.85 } else { 1.0 }
}

/// Who lies on `i`: the one with most of their weight above it and near.
pub fn on_top(men: &[Man], i: usize) -> Option<usize> {
    let m = &men[i];
    let above = |k: usize| {
        let f = &men[k];
        [0, 1, 2, 6, 12].iter().filter(|l| [0, 1].iter().any(|mine| {
            let d = f.b[**l].x.pos - m.b[*mine].x.pos;
            d.y > 0.10 && level(d).length() < 0.30 && d.y < 0.55
        })).count()
    };
    (0..men.len()).filter(|k| *k != i && matches!(men[*k].a.mode, DOWN | crate::FALL)).map(|k| (k, above(k))).filter(|x| x.1 > 0).max_by_key(|x| x.1).map(|x| x.0)
}

/// Whether `i` lets `k`, beside it, get up first: whoever pushes goes before whom they push, whoever
/// lies on top before whom they lie on, and else the one who is more worked up.
fn yields(men: &[Man], i: usize, k: usize) -> bool {
    let (a, b) = (&men[i].a, &men[k].a);
    if b.mode == RISE {
        // (Not to somebody it lies on: they can't, before it is off them.)
        return on_top(men, k) != Some(i);
    }
    if (a.shove > 0.0) != (b.shove > 0.0) {
        return b.shove > 0.0;
    }
    match (on_top(men, i) == Some(k), on_top(men, k) == Some(i)) {
        (true, false) => true,
        (false, true) => false,
        _ => (b.heat, b.slot) > (a.heat, a.slot),
    }
}

/// The play is over: what whoever has the ball does with it, and when they let go of it, from when they stand.
pub fn decide(men: &mut [Man], p: &Play, rng: &mut Rng) {
    for m in men.iter_mut().filter(|m| m.a.carries != 0) {
        let a = &mut m.a;
        let won = won(a, p);
        let (crowd, head) = match a.temper {
            SHOWY => (if won { 0.55 } else { 0.12 }, 0.05),
            HOT => (0.06, if won { 0.15 } else { 0.20 + 0.35 * a.heat }),
            GRITTY => (0.03, 0.02),
            _ => (0.04, 0.0),
        };
        let u = rng.f32();
        a.gives = if u < crowd { TO_CROWD } else if u < crowd + head { AT_HEAD } else { LETS_GO };
        a.plan = 0.7 + 0.9 * rng.f32();
    }
}

fn won(a: &Athlete, p: &Play) -> bool {
    (a.team == 0) == (p.result == AWAY_CLEAN) && p.result != NO_TIME
}

/// Where in the stand it goes (along the east side, about the middle rows).
fn stand(from: Vec3) -> Vec3 {
    Vec3::new(from.x.clamp(-48.0, 36.0), 5.0, 40.0)
}

/// Where a ball thrown away goes, and in how many seconds.
pub fn throws_at(men: &[Man], i: usize, from: Vec3) -> Option<(Vec3, f32, Id)> {
    let a = &men[i].a;
    if a.gives == AT_FEET {
        let q = Vec3::new(from.x + a.ahead[0] * 0.75, 0.10, from.z + a.ahead[1] * 0.75);
        return Some((q, 0.13, NOBODY));
    }
    if a.gives == TO_CROWD {
        let q = stand(from);
        return Some((q, 0.6 + 0.045 * q.distance(from), NOBODY));
    }
    let k = men.iter().position(|m| m.is(a.foe))?;
    let (head, v) = (men[k].b[HEAD].x.pos, men[k].b[HEAD].v.lin);
    let t = (head.distance(from) / 9.0).clamp(0.12, 0.9);
    Some((head + v * t, t, a.foe))
}

/// After the play, with the ball or without.
pub fn after(men: &mut [Man], i: usize, p: &Play, dt: f32) -> Order {
    if let Some(o) = crate::party::order(men, i, dt) {
        return o;
    }
    let mut o = settle(men, i, p, dt);
    if men[i].a.carries == 0 && men[i].a.throws < 0.0 {
        return o;
    }
    let m = &men[i];
    let foe = men.iter().position(|f| f.is(m.a.foe));
    // (No time left for it, or nobody to throw it at.)
    if m.a.throws < 0.0 && (p.clock > AFTER + LONGER - 2.0 && m.a.stood > 2.5 || m.a.gives == AT_HEAD && foe.is_none_or(|k| level(men[k].com - m.com).length() > 9.0)) {
        men[i].a.gives = LETS_GO;
    }
    let (m, foe) = (&men[i], foe.map(|k| &men[k]));
    if m.a.gives == LETS_GO {
        // (On their feet first; and then it takes them a moment.)
        o.drops = m.a.mode == UP && m.a.stood > m.a.plan;
        return o;
    }
    if m.a.mode != UP || level(m.vel).length() > 2.4 {
        return o;
    }
    let to = if m.a.gives == TO_CROWD { stand(m.com) } else if m.a.gives == AT_FEET { m.com + Vec3::new(m.a.ahead[0], 0.0, m.a.ahead[1]) * 3.0 } else { foe.map_or(m.com, |f| f.com) };
    let d = level(to - m.com);
    let way = d.normalize_or(Vec3::Z);
    (o.go, o.face, o.shove, o.shows_off) = (Vec3::ZERO, way, None, false);
    if m.a.gives == AT_HEAD && d.length() < 1.4 && m.a.throws < 0.0 {
        o.go = -way * 1.1;
    }
    let turned = m.a.ahead[0] * way.x + m.a.ahead[1] * way.z > 0.90;
    let there = matches!(m.a.gives, TO_CROWD | AT_FEET) || d.length() > 1.1 && foe.is_some_and(|f| f.a.mode == UP || f.a.mode == RISE && f.a.rises > 0.7);
    if turned && there && m.a.stood > m.a.plan && m.a.shook <= 0.0 && level(m.vel).length() < 1.4 {
        o.throw = Some((NOBODY, 0.5, [0.0; 2]));
    }
    o
}

/// Who gets up, who shoves, who walks away.
fn settle(men: &mut [Man], i: usize, p: &Play, dt: f32) -> Order {
    let mut o = Order::default();
    let top = on_top(men, i);
    let me: Id = crate::grip::id(men[i].e);
    let foe = men.iter().position(|m| m.is(men[i].a.foe) && m.a.team != men[i].a.team).or_else(|| {
        // Nobody had a hand on them: whoever is nearest will do.
        let to = |k: &usize| level(men[*k].com - men[i].com).length();
        (0..men.len()).filter(|k| men[*k].a.team != men[i].a.team && to(k) < 4.0).min_by(|a, b| to(a).total_cmp(&to(b)))
    });
    if let Some(k) = foe {
        men[i].a.foe = crate::grip::id(men[k].e);
    }
    let a = &mut men[i].a;
    // (Hands that are out go on; else the wait until the next goes down.)
    if a.shove >= if a.mode == DOWN { HEAVE } else { SHOVE } {
        a.shove = -PAUSE;
    } else if a.shove > 0.0 {
        a.shove += dt;
    } else {
        a.shove = (a.shove + dt).min(0.0);
    }
    o.pinned = top.is_some();
    if a.mode == DOWN {
        // One at a time: the other rolls out of their way, and comes up once they are on their feet.
        let beside = |k: &usize| {
            let (f, d) = (&men[*k], level(men[*k].com - men[i].com));
            *k != i && d.length() < 1.0 && matches!(f.a.mode, DOWN | RISE) && f.a.rises < 0.60
        };
        if let Some(k) = (0..men.len()).filter(beside).find(|k| yields(men, i, *k)) {
            o.waits = p.clock < 6.0;
            let d = level(men[i].com - men[k].com);
            if d.length() < 0.75 && (men[k].a.mode == RISE || men[k].a.shove > 0.0) {
                o.room = d.normalize_or(Vec3::Z);
            }
        }
        let a = &mut men[i].a;
        // Somebody on it: the hot ones want them off, now; everybody else waits a while.
        let patience = if a.heat > ENOUGH { 0.9 } else { 2.6 };
        if let Some(k) = top.filter(|_| p.clock > patience) {
            if a.shove == 0.0 {
                a.shove = dt;
                a.shoves += (a.heat > ENOUGH) as u32;
            }
            o.shove = Some(k);
        }
        return o;
    }
    if a.mode != UP && a.mode != RISE {
        return o;
    }
    // (Out of a run it takes a few steps to stop.)
    let v = level(men[i].vel);
    if men[i].a.mode == UP && v.length() > 2.4 {
        o.go = v * 0.72;
        return o;
    }
    let a = &men[i].a;
    o.shows_off = a.temper == SHOWY && won(a, p) && a.mode == UP && a.shook < 0.4;
    let (m, Some(k)) = (&men[i], foe) else { return o };
    let f = &men[k];
    let d = level(f.chest() - m.chest());
    let far = d.length();
    let way = d.normalize_or(Vec3::X);
    // (First the ball, then the hands.)
    let armed = m.a.carries != 0 && m.a.gives != LETS_GO;
    if m.a.heat > ENOUGH && m.a.shoves < 3 && far < 6.0 && !armed {
        o.face = way;
        if m.a.mode != UP {
            return o;
        }
        // Up to them; not at somebody who still lies there.
        let ready = f.a.mode == UP && m.a.shook < 1.0;
        let near = if ready { 0.52 } else { 1.0 };
        o.go = way * ((far - near) * 3.0).clamp(-1.0, 2.8);
        if ready && far < 0.72 && m.a.shove == 0.0 && level(m.vel).length() < 2.6 {
            men[i].a.shove = dt;
            men[i].a.shoves += 1;
        }
        if men[i].a.shove > 0.0 {
            o.shove = Some(k);
            o.go = way * 1.2;
            let out = men[i].a.shove;
            if out >= DRAWN && out - dt < DRAWN && far < 0.9 {
                // Nobody likes it.
                men[k].a.heat = (men[k].a.heat + 0.30).min(1.0);
                men[k].a.foe = me;
                men[i].a.heat = (men[i].a.heat - 0.12).max(0.0);
            }
        }
    } else if m.a.mode == UP {
        // That was that: a few steps out of the way, once the head is clear.
        if far < 2.2 {
            o.go = -way * if m.a.shook <= 0.0 { 1.1 } else if far < 1.0 { 0.6 } else { 0.0 };
            o.face = if f.a.heat > ENOUGH && f.a.mode == UP { way } else { Vec3::ZERO };
        }
    }
    o
}
