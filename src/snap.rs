//! The ball goes from the line to whoever is to have it. It lies there under the hand of whoever snaps it, and once it is
//! time it flies: always to where the hands are, however they move, so that a play never hangs on it. (Hardly ever it goes
//! through them: then it is anybody's.) Which one snaps it and which one gets it is up to the play that is called.

use crate::fingers::Shape;
use crate::flight::{Ball, HELD, LOOSE, PLACED};
use crate::grip::{self, Held, id};
use crate::play::{FUMBLES, LIVE, MATCH, Man, Pig, Play, SET};
use crate::{UP, body, eleven, kicks};
use glam::{Quat, Vec3};
use russet_core::components::Velocity;
use russet_core::ecs::World;
use russet_core::muscle::level;
use russet_core::rigid::{Collider, RigidBody};
use russet_core::turn::Turn;

/// How often it goes wrong.
pub const MUFFS: f32 = 0.003;
/// How high its middle is while it lies there (m).
const LIES: f32 = 0.088;
/// How fast it goes back (m/s), and how long it takes at the least (s).
const FAST: f32 = 11.5;
const LEAST: f32 = 0.16;

/// Who snaps it and who gets it (slots); `None`: nobody does on this play.
pub fn who(p: &Play) -> Option<[u32; 2]> {
    if p.drill != MATCH {
        return None;
    }
    match p.kick {
        0 if p.eleven != 0 => Some(eleven::called(p).snap),
        // (Seven a side there is nobody in the middle: one of the two who are there does it.)
        0 => Some([eleven::GUARDS[0], 0]),
        kicks::GOAL | kicks::PUNT => Some([if p.eleven != 0 { eleven::CENTER } else { 3 }, 0]),
        _ => None,
    }
}

/// Whether the ball isn't with whoever is to have it yet.
pub fn pending(p: &Play) -> bool {
    p.snaps != 0.0 || p.toss > 0.0
}

/// Where it lies before that, across the field from whoever has it under their hand (z).
pub fn lies(p: &Play, z: f32) -> Vec3 {
    Vec3::new(p.line, LIES, z)
}

/// Whether whoever gets it stands right behind the one who snaps it.
fn under(m: &Man, p: &Play) -> bool {
    p.line - m.com.x < 2.3
}

/// Where a hand of whoever gets it waits for it, and whether that is all it does.
pub fn waits(m: &Man, p: &Play, ball: Vec3, z: f32) -> (Vec3, Shape) {
    let ahead = Vec3::new(m.a.ahead[0], 0.0, m.a.ahead[1]);
    let right = Vec3::new(-ahead.z, 0.0, ahead.x);
    let at = if under(m, p) {
        Vec3::new((p.line - 1.02).max(m.com.x + 0.25).min(m.com.x + 0.62), 0.82, 0.0) + Vec3::Z * ball.z
    } else {
        // (A little towards where it comes from.)
        m.chest() + ahead * (m.size.deep + 0.62 * m.size.arm) - Vec3::Y * 0.10 + right * (ball.z - m.com.z).clamp(-0.12, 0.12)
    };
    (at + right * z * 0.085, Shape::Wide)
}

/// Where a hand of whoever snaps it is, as long as the ball lies there: on it; the other one on its own knee.
pub fn on_it(m: &Man, p: &Play, ball: Vec3, k: usize) -> Option<Vec3> {
    (p.snaps < 0.0 && m.a.team == 0 && m.a.slot == p.snapper && k == (1 - m.a.left.min(1)) as usize && level(ball - m.com).length() < 1.1).then_some(ball + Vec3::new(-0.02, 0.075, 0.0))
}

/// One step of it. True: it is on its way, and nobody else has a say about it.
pub fn step(w: &mut World, men: &mut [Man], grips: &mut Vec<Held>, pig: &mut Pig, p: &mut Play, dt: f32) {
    if p.snaps == 0.0 {
        return;
    }
    let find = |men: &[Man], slot: u32| men.iter().position(|m| m.a.team == 0 && m.a.slot == slot);
    let (Some(a), Some(b)) = (find(men, p.snapper), find(men, p.taker)) else { return };
    // (For a kick at the posts it goes to the spot.)
    let spot = kicks::stands(p).filter(|_| pig.b.state == PLACED);
    if p.phase == SET {
        pig.t.pos = lies(p, men[a].a.post[1]);
        (pig.t.rot, pig.v) = (Quat::IDENTITY, Velocity::default());
        w.insert(pig.e, pig.t);
        w.insert(pig.e, pig.v);
        return;
    }
    let ball = pig.t.pos;
    let to = spot.unwrap_or_else(|| (waits(&men[b], p, ball, -1.0).0 + waits(&men[b], p, ball, 1.0).0) * 0.5);
    if p.snaps < 0.0 {
        p.snaps = (ball.distance(to) / FAST).max(LEAST);
    }
    p.snaps -= dt;
    let left = p.snaps;
    let hands = [0, 1].map(|k| men[b].b[body::hand(k)].x.pos);
    if p.muffs != 0 && left < 0.05 || p.phase != LIVE {
        // Through the hands, and on.
        let on = level(pig.v.lin).normalize_or(Vec3::NEG_X);
        let aside = Vec3::new(-on.z, 0.0, on.x) * if p.count & 1 == 0 { 1.0 } else { -1.0 };
        pig.v = Velocity { lin: on * 2.6 + aside * 2.2 + Vec3::Y * 1.6, ang: Vec3::new(4.0, 2.0, 9.0) };
        pig.b = Ball { state: LOOSE, live: 1, from: id(men[b].e), ..Default::default() };
        (men[b].a.carries, men[b].a.secure, men[b].a.sore) = (0, 0.0, [0.35; 2]);
        (p.snaps, p.lost) = (0.0, 1);
        p.spoilt = (p.kick != 0) as u32;
        p.tally[FUMBLES] += 1;
        w.insert(pig.e, pig.v);
        if let Some(c) = w.get_mut::<Collider>(pig.e) {
            c.mask = u32::MAX;
        }
        if let Some(x) = w.get_mut::<RigidBody>(pig.e) {
            x.restitution = 0.45;
        }
        return;
    }
    if left <= dt {
        p.snaps = 0.0;
        if spot.is_some() {
            if let Some(c) = w.get_mut::<Collider>(pig.e) {
                c.mask = body::GROUND;
            }
            return;
        }
        // In both hands, wherever these are on it.
        let m = &mut men[b];
        pig.b = Ball { state: HELD, ..Default::default() };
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
    // There in time, wherever that is by then: a little up and down again on the way.
    let mut v = (to - ball) / left;
    v.y += 0.5 * body::G * left;
    let spins = level(v).normalize_or(Vec3::NEG_X) * if spot.is_some() || !under(&men[b], p) { 34.0 } else { 6.0 };
    // (Its nose goes first; for the spot it comes up onto its end on the way.)
    let nose = match spot {
        Some(_) if left < 0.12 => kicks::upright() * Vec3::X,
        _ => v.normalize_or(Vec3::NEG_X),
    };
    let was = pig.t.rot * Vec3::X;
    let off = <Quat as Turn>::arc(was, nose * if nose.dot(was) < 0.0 { -1.0 } else { 1.0 });
    pig.v = Velocity { lin: v, ang: russet_core::muscle::capped(russet_core::muscle::vector(off) * 30.0, 24.0) + spins * 0.5 };
    w.insert(pig.e, pig.v);
    if a != b && men[a].a.mode == UP && let Some(c) = w.get_mut::<Collider>(pig.e) {
        c.mask = 0;
    }
}
