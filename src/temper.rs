//! What a player is like, and what comes of it once a play is over: who lies there until they are let
//! up and who shoves people off, who walks away and who has something to settle.

use crate::body::{CHEST, hand};
use crate::grip::{TOUCH, between, line};
use crate::mind::Order;
use crate::play::{AWAY_CLEAN, Man, NO_TIME, Play};
use crate::traits::STRENGTH;
use crate::{Athlete, DOWN, Id, RISE, UP};
use glam::Vec3;
use russet_core::components::Rng;
use russet_core::grunge::Part;
use russet_core::muscle::level;

/// Walks away from it.
pub const COOL: u32 = 0;
/// Up before the others, and back to work.
pub const GRITTY: u32 = 1;
/// Lets everyone see it when it went well.
pub const SHOWY: u32 = 2;
/// Doesn't let it go.
pub const HOT: u32 = 3;
pub const NAMES: [&str; 4] = ["COOL", "GRITTY", "SHOWY", "HOT"];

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
            theirs.limbs.iter().zip(&f.b).any(|(l, b)| between(h, line(l, b)).2 < TOUCH)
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

/// What a new player is like, and how worked up they come.
pub fn draw(rng: &mut Rng) -> (u32, f32) {
    let t = match rng.f32() {
        u if u < 0.30 => COOL,
        u if u < 0.52 => GRITTY,
        u if u < 0.72 => SHOWY,
        _ => HOT,
    };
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

/// After the play.
pub fn after(men: &mut [Man], i: usize, p: &Play, dt: f32) -> Order {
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
    let won = (a.team == 0) == (p.result == AWAY_CLEAN) && p.result != NO_TIME;
    o.shows_off = a.temper == SHOWY && won && a.mode == UP && a.shook < 0.4;
    let (m, Some(k)) = (&men[i], foe) else { return o };
    let f = &men[k];
    let d = level(f.chest() - m.chest());
    let far = d.length();
    let way = d.normalize_or(Vec3::X);
    if m.a.heat > ENOUGH && m.a.shoves < 3 && far < 6.0 {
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
