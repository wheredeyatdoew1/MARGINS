//! Hands. They take hold of what they touch, and of nothing they don't: a [`Hold`] is made only
//! where a hand and the other thing already meet, and it has the strength of that hand. Whatever
//! pulls harder gets away.

use crate::body::{BALL, arm, fore, hand};
use crate::traits::{AGILITY, HANDS, STRENGTH, TACKLING};
use crate::{Athlete, Id};
use bytemuck::{Pod, Zeroable};
use glam::Vec3;
use russet_core::components::Transform;
use russet_core::doll::{DollShape, LimbShape};
use russet_core::hold::Hold;
use russet_core::muscle::Body;
use russet_ecs::{Entity, World};
use serde::{Deserialize, Serialize};

pub const ON_PLAYER: u32 = 0;
pub const ON_BALL: u32 = 1;
/// The forearm under a carried ball.
pub const CRADLE: u32 = 2;

/// Whose hand holds what (on the entity of a [`Hold`]).
#[derive(Debug, Clone, Copy, PartialEq, Default, Pod, Zeroable, Serialize, Deserialize)]
#[repr(C)]
#[serde(default)]
pub struct Grip {
    pub by: Id,
    pub side: u32,
    pub kind: u32,
    /// Whom (or the ball), and which limb.
    pub on: Id,
    pub limb: u32,
    /// How much of the grip is left (1 to 0).
    pub left: f32,
    pub since: f32,
}

/// A grip with its hold, looked at once a step.
#[derive(Clone, Copy)]
pub struct Held {
    pub e: Entity,
    pub g: Grip,
    pub h: Hold,
}

pub fn id(e: Entity) -> Id {
    [e.index, e.generation]
}

/// How near counts as touching: skin and glove give that much.
pub const TOUCH: f32 = 0.022;

/// The ball: a capsule along its x axis.
pub const BALL_LONG: f32 = 0.055;
pub const BALL_WIDE: f32 = 0.086;
pub const BALL_MASS: f32 = 0.41;

/// The nearest two places of two capsules' middle lines, and how far apart their skins are.
pub fn between(a: (Vec3, Vec3, f32), b: (Vec3, Vec3, f32)) -> (Vec3, Vec3, f32) {
    let (d1, d2, r) = (a.1 - a.0, b.1 - b.0, a.0 - b.0);
    let (aa, ee, f) = (d1.length_squared(), d2.length_squared(), d2.dot(r));
    let (c, bb) = (d1.dot(r), d1.dot(d2));
    let den = aa * ee - bb * bb;
    let mut s = if den > 1e-9 { ((bb * f - c * ee) / den).clamp(0.0, 1.0) } else { 0.5 };
    let mut t = if ee > 1e-9 { (bb * s + f) / ee } else { 0.0 };
    if !(0.0..=1.0).contains(&t) {
        t = t.clamp(0.0, 1.0);
        s = if aa > 1e-9 { ((bb * t - c) / aa).clamp(0.0, 1.0) } else { 0.0 };
    }
    let (p, q) = (a.0 + d1 * s, b.0 + d2 * t);
    (p, q, p.distance(q) - a.2 - b.2)
}

/// Where the round thing `a` (a hand) and a limb are nearest: the place on each skin, and how far
/// apart those are (below 0: into each other). Limbs are boxes; hands are round.
pub fn touch(a: (Vec3, Vec3, f32), l: &LimbShape, b: &Body) -> (Vec3, Vec3, f32) {
    let Some(half) = l.block else {
        let (p, q, gap) = between(a, line(l, b));
        // (Where the skins meet.)
        let n = (q - p).normalize_or(Vec3::Y);
        return (p + n * (a.2 + 0.5 * gap), q - n * (l.wide + 0.5 * gap), gap);
    };
    let h = Vec3::new(half.x, l.long + l.wide, half.y);
    let into = b.x.rot.inverse();
    let (u, v) = (into * (a.0 - b.x.pos), into * (a.1 - b.x.pos));
    // How far a place is from the box: outside it by a straight way, inside it below 0.
    let far = |p: Vec3| {
        let d = p.abs() - h;
        d.max(Vec3::ZERO).length() + d.max_element().min(0.0)
    };
    // (Convex along the line, so the nearest place is closed in on from both sides. Nothing far off
    // is worth that.)
    let mut t = (0.0f32, 1.0f32);
    if far(0.5 * (u + v)) < 0.5 * u.distance(v) + a.2 + 0.10 {
        for _ in 0..18 {
            let third = (t.1 - t.0) / 3.0;
            let (x, y) = (t.0 + third, t.1 - third);
            if far(u.lerp(v, x)) <= far(u.lerp(v, y)) { t.1 = y } else { t.0 = x }
        }
    }
    let p = u.lerp(v, 0.5 * (t.0 + t.1));
    let near = p.clamp(-h, h);
    let (on, way) = if near != p {
        (near, (p - near).normalize_or(Vec3::Y))
    } else {
        // Inside: out by the nearest face.
        let d = h - p.abs();
        let k = if d.x <= d.y && d.x <= d.z { 0 } else if d.y <= d.z { 1 } else { 2 };
        let (mut on, mut way) = (p, Vec3::ZERO);
        way[k] = if p[k] >= 0.0 { 1.0 } else { -1.0 };
        on[k] = way[k] * h[k];
        (on, way)
    };
    let out = |x: Vec3| b.x.pos + b.x.rot * x;
    (out(p - way * a.2), out(on), far(p) - a.2)
}

pub fn line(l: &LimbShape, b: &Body) -> (Vec3, Vec3, f32) {
    let h = b.x.rot * Vec3::Y * l.long;
    (b.x.pos - h, b.x.pos + h, l.wide)
}

pub fn ball_line(t: &Transform) -> (Vec3, Vec3, f32) {
    let h = t.rot * Vec3::X * BALL_LONG;
    (t.pos - h, t.pos + h, BALL_WIDE)
}

/// A hand's grip on a runner (N).
pub fn on_player(a: &Athlete) -> f32 {
    60.0 + 520.0 * a.live[TACKLING] / 99.0 + 90.0 * a.live[STRENGTH] / 99.0
}

/// A hand's grip on the ball (N).
pub fn on_ball(a: &Athlete, protects: bool) -> f32 {
    (140.0 + 330.0 * a.live[HANDS] / 99.0) * if protects { 1.7 } else { 1.0 }
}

fn spawn(w: &mut World, g: Grip, a: (&Body, Vec3), b: (Entity, &Transform, Vec3), most: f32) {
    let h = Hold { a: id(a.0.e), b: id(b.0), at_a: a.0.x.rot.inverse() * (a.1 - a.0.x.pos), at_b: b.1.rot.inverse() * (b.2 - b.1.pos), most, ..Default::default() };
    w.spawn((h, Grip { left: 1.0, since: 0.0, ..g }));
}

/// Hand `side` of `me` closes on whatever of `foe` it touches. True if it did.
pub fn take_player(w: &mut World, me: (Entity, &Athlete, &DollShape, &[Body]), side: usize, foe: (Entity, &DollShape, &[Body])) -> bool {
    let (l, h) = (&me.2.limbs[hand(side)], &me.3[hand(side)]);
    let mine = line(l, h);
    let mut best: Option<(usize, Vec3, Vec3, f32)> = None;
    for (k, (fl, fb)) in foe.1.limbs.iter().zip(foe.2).enumerate() {
        let (p, q, gap) = touch(mine, fl, fb);
        if gap < TOUCH && best.is_none_or(|b| gap < b.3) {
            best = Some((k, p, q, gap));
        }
    }
    let Some((k, p, q, _)) = best else { return false };
    let g = Grip { by: id(me.0), side: side as u32, kind: ON_PLAYER, on: id(foe.0), limb: k as u32, ..Default::default() };
    spawn(w, g, (h, p), (foe.2[k].e, &foe.2[k].x, q), on_player(me.1));
    true
}

/// Hand `side` closes on the ball if it touches it.
pub fn take_ball(w: &mut World, me: (Entity, &Athlete, &DollShape, &[Body]), side: usize, ball: (Entity, &Transform)) -> bool {
    let (l, h) = (&me.2.limbs[hand(side)], &me.3[hand(side)]);
    let (p, q, gap) = between(line(l, h), ball_line(ball.1));
    if gap > TOUCH {
        return false;
    }
    let n = (q - p).normalize_or(Vec3::Y);
    let g = Grip { by: id(me.0), side: side as u32, kind: ON_BALL, on: id(ball.0), limb: 0, ..Default::default() };
    spawn(w, g, (h, p + n * (l.wide + 0.5 * gap)), (ball.0, ball.1, q - n * (BALL_WIDE + 0.5 * gap)), on_ball(me.1, false));
    true
}

/// Whether hand `side` meets the ball, and which way it would knock it.
pub fn meets_ball(s: &DollShape, b: &[Body], side: usize, ball: &Transform) -> Option<Vec3> {
    let (p, q, gap) = between(line(&s.limbs[hand(side)], &b[hand(side)]), ball_line(ball));
    (gap < 0.05).then(|| (q - p).normalize_or(Vec3::Y))
}

/// How far the front of a limb is from its middle.
fn deep(l: &LimbShape) -> f32 {
    l.block.map_or(l.wide, |b| b.x)
}

/// Where a carried ball lies against hand and forearm (each in its limb's own frame), and where
/// on the ball that is.
fn tucked(s: &DollShape, side: usize) -> ((Vec3, Vec3), (Vec3, Vec3)) {
    let (f, h) = (&s.limbs[fore(side)], &s.limbs[hand(side)]);
    let c = f.mid + f.way * 0.11 + Vec3::X * (deep(f) + 0.076);
    let own = |l: &LimbShape, p: Vec3| l.turn.inverse() * (p - l.mid);
    ((own(h, c + f.way * 0.09), Vec3::X * 0.09), (own(f, c - f.way * 0.09), Vec3::NEG_X * 0.09))
}

/// Gives `me` the ball: put under the arm, held by hand and forearm.
pub fn hand_over(w: &mut World, me: (Entity, &Athlete, &DollShape, &[Body]), side: usize, ball: Entity) {
    let (h, f) = tucked(me.2, side);
    let fb = &me.3[fore(side)];
    let (l, way) = (&me.2.limbs[fore(side)], fb.r * me.2.limbs[fore(side)].way);
    let pos = fb.x.pos + fb.r * (l.way * 0.11 + Vec3::X * (deep(l) + 0.076));
    if let Some(t) = w.get_mut::<Transform>(ball) {
        (t.pos, t.rot) = (pos, <glam::Quat as russet_core::turn::Turn>::arc(Vec3::X, way));
    }
    let most = on_ball(me.1, false);
    for (kind, k, (a, b)) in [(ON_BALL, hand(side), h), (CRADLE, fore(side), f)] {
        let g = Grip { by: id(me.0), side: side as u32, kind, on: id(ball), limb: 0, left: 1.0, since: 1.0 };
        w.spawn((Hold { a: id(me.3[k].e), b: id(ball), at_a: a, at_b: b, most, ..Default::default() }, g));
    }
}

/// Puts the forearm under a ball that hand `side` has.
pub fn cradle(w: &mut World, me: (Entity, &Athlete, &DollShape, &[Body]), side: usize, ball: (Entity, &Transform)) {
    let f = &me.3[fore(side)];
    let (_, (_, end)) = tucked(me.2, side);
    let end = end * round(me.2, me.3, side, ball.1);
    // (From where that end of the ball is now: it is drawn in from there, not at once.)
    let at = ball.1.pos + ball.1.rot * end;
    let g = Grip { by: id(me.0), side: side as u32, kind: CRADLE, on: id(ball.0), limb: 0, ..Default::default() };
    spawn(w, g, (f, at), (ball.0, ball.1, at), 0.6 * on_ball(me.1, false));
}

/// Which of its two ends is towards the hand (1: the front one). It is the same ball either way round.
fn round(s: &DollShape, b: &[Body], side: usize, ball: &Transform) -> f32 {
    if (ball.rot * Vec3::X).dot(b[fore(side)].r * s.limbs[fore(side)].way) < 0.0 { -1.0 } else { 1.0 }
}

/// Shifts a carried ball in the hands towards where it lies best.
pub fn settle(h: &mut Hold, s: &DollShape, now: (&[Body], &Transform), side: usize, kind: u32, dt: f32) {
    let (a, b) = tucked(s, side);
    let (at_a, at_b) = if kind == CRADLE { b } else { a };
    let at_b = at_b * round(s, now.0, side, now.1);
    let slide = |from: Vec3, to: Vec3| from + russet_core::muscle::capped(to - from, 1.1 * dt);
    (h.at_a, h.at_b) = (slide(h.at_a, at_a), slide(h.at_b, at_b));
}

/// What a runner does to a grip on them in a step: legs that drive wear it off, by who is stronger.
pub fn wear(g: &mut Grip, h: &Hold, by: &Athlete, on: &Athlete, churns: bool, dt: f32) {
    let pull = (h.load / h.most.max(1.0)).min(1.0);
    let (hold, shed) = (by.live[TACKLING] / 99.0, on.live[STRENGTH] / 99.0);
    let rate = if churns { 0.10 + 2.0 * shed * shed } else { 0.10 + 0.25 * shed };
    g.left -= dt * rate * (1.65 - 1.3 * hold) * (0.35 + 0.65 * pull);
}

/// A sudden twist or shove against every hand on them: what it takes off each.
pub fn wrench(on: &Athlete, by: &Athlete) -> f32 {
    let me = 0.5 * (on.live[STRENGTH] + on.live[AGILITY]) / 99.0;
    (0.20 + 0.62 * me) * (1.45 - by.live[TACKLING] / 99.0)
}

/// Is this grip lost? (Torn open further than a hand is long, or worn out.)
pub fn lost(x: &Held) -> bool {
    let far = match x.g.kind {
        ON_PLAYER => 0.17,
        _ => 0.115,
    };
    x.g.left < 0.12 || x.h.gap > far
}

/// Every grip there is.
pub fn all(w: &World, out: &mut Vec<Held>) {
    out.clear();
    out.extend(w.query_ref::<(Entity, &Grip, &Hold)>().map(|(e, g, h)| Held { e, g: *g, h: *h }));
}

/// Who has a hand on the ball: (whose, how many hands).
pub fn has_ball(all: &[Held], who: Id) -> usize {
    all.iter().filter(|x| x.g.by == who && x.g.kind == ON_BALL).count()
}

/// Which limbs of `who` are held by others: (hands on them, hands on their legs).
pub fn on(all: &[Held], who: Id) -> (f32, f32) {
    all.iter().filter(|x| x.g.kind == ON_PLAYER && x.g.on == who).fold((0.0, 0.0), |(n, l), x| (n + 1.0, l + if (6..9).contains(&x.g.limb) || x.g.limb >= 12 { 0.5 } else { 0.0 }))
}

/// What the ball is touched by while `who` carries it: everything but them.
pub fn ball_mask(carrier: Option<u32>) -> u32 {
    !BALL & carrier.map_or(u32::MAX, |slot| !crate::body::layer(slot))
}

pub fn shoulder(s: &DollShape, b: &[Body], side: usize) -> Vec3 {
    crate::body::point(s, b, crate::body::CHEST, s.limbs[arm(side)].at)
}
