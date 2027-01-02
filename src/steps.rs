//! What feet do to the ground, for eyes and ears only: what each step that pushes throws back of it (black crumbs of turf, or
//! brown earth and dust where grass grows), and the dull knock of a shoe. Nothing of it goes back into the game.

use crate::eye::level;
use glam::{Quat, Vec3};
use margins::flight::{Ball, HELD, THROWN};
use margins::{Athlete, DOWN, Id, LEAP, NOBODY, UP, body, low};
use russet_core::components::{Rng, Transform, Velocity};
use russet_core::doll::Limb;
use russet_core::fx::{CRUMB, Fx, LEAF, PUFF, Particle};
use russet_core::rigid::ContactEvents;
use russet_core::turn::Turn;
use russet_ecs::{Entity, World};
use std::collections::HashMap;

/// What made a sound.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Made {
    /// A shoe on the turf.
    Step,
    /// Metal on metal.
    Hit,
    /// A body on the ground.
    Fall,
    /// A body over the grass.
    Slide,
    /// A ball in somebody's hands.
    Catch,
}

/// A foot that came down, or whatever else was to be heard.
#[derive(Debug, Clone, Copy)]
pub struct Step {
    pub made: Made,
    pub at: Vec3,
    /// How hard (0 to 1).
    pub hard: f32,
    /// Whoever it was, how heavy they are (kg).
    pub heavy: f32,
}

/// How loud a knock at that speed is (0 to 1).
fn loud(made: Made, speed: f32) -> f32 {
    let (least, most) = if made == Made::Hit { (KNOCKS, 11.0) } else { (DROPS, 6.5) };
    0.08 + 0.92 * ((speed - least) / (most - least)).clamp(0.0, 1.0)
}

/// How much of somebody is behind that part of them (0 to 1): a chest is all of them, a hand that slaps is next to nothing.
fn behind(limb: u32) -> f32 {
    let l = limb as usize;
    let is = |f: fn(usize) -> usize| l == f(0) || l == f(1);
    if is(body::hand) { 0.30 } else if is(body::fore) || is(body::foot) { 0.50 } else if is(body::shin) { 0.65 } else if is(body::arm) { 0.75 } else { 1.0 }
}

pub struct Steps {
    was: HashMap<Id, [u32; 2]>,
    /// In what is only shown once more: where each foot was, how low it ever was, and whether it is down.
    seen: HashMap<(Id, u32), (Vec3, f32, bool)>,
    rng: Rng,
    /// Up to which step of the game knocks have been heard; who made one last, with whom (or with the ground), and when.
    heard: u64,
    last: HashMap<(Id, Id), (u64, f32)>,
    /// Who is sliding, and whether the ball was in the air.
    slid: HashMap<Id, bool>,
    flew: bool,
}

/// So fast two bodies have to meet to be heard, and one and the ground (m/s).
const KNOCKS: f32 = 2.4;
const DROPS: f32 = 1.6;

impl Default for Steps {
    fn default() -> Steps {
        Steps::new()
    }
}

impl Steps {
    pub fn new() -> Steps {
        Steps { was: HashMap::new(), seen: HashMap::new(), rng: Rng::stream(1, "steps"), heard: 0, last: HashMap::new(), slid: HashMap::new(), flew: false }
    }

    /// The steps since the last look; what they throw up is put among the world's effects.
    pub fn look(&mut self, w: &mut World) -> Vec<Step> {
        let mut out = Vec::new();
        let mut thrown = Vec::new();
        for (l, v) in w.query_ref::<(&Limb, &Velocity)>().filter(|x| x.0.limb == body::PELVIS as u32) {
            let Some(a) = w.get::<Athlete>(Entity { index: l.of[0], generation: l.of[1] }) else { continue };
            let was = self.was.insert(l.of, a.stands).unwrap_or(a.stands);
            let push = Vec3::new(a.drives[0], 0.0, a.drives[1]);
            let speed = level(v.lin).length();
            for k in 0..2 {
                if a.stands[k] == 0 || was[k] != 0 || speed < 0.8 {
                    continue;
                }
                let hard = (0.07 * speed + 0.028 * push.length()).min(1.0);
                let at = Vec3::new(a.spot[k][0], 0.0, a.spot[k][1]);
                out.push(Step { made: Made::Step, at, hard, heavy: a.mass });
                // Thrown against the push, or back along the run.
                let back = -(level(v.lin) * 0.05 + push * 0.09);
                thrown.push((at, back, hard));
            }
        }
        self.throws(w, thrown.into_iter());
        out
    }

    /// The ground flies where somebody steps, falls or slides: crumbs of black rubber from turf; from grass the earth it
    /// grows in, as crumbs and as dust, and a blade or two. Where, which way, and how hard.
    fn throws(&mut self, w: &mut World, all: impl Iterator<Item = (Vec3, Vec3, f32)>) {
        let mut all = all.peekable();
        if all.peek().is_none() {
            return;
        }
        let real = w.query_ref::<&margins::play::Play>().next().is_some_and(|p| margins::ground::real(p.clubs[0] as usize));
        let Some(fx) = w.try_resource_mut::<Fx>() else { return };
        let r = &mut self.rng;
        for (at, back, hard) in all {
            let plain = Particle { pos: at, vel: Vec3::ZERO, rot: Quat::IDENTITY, axis: Vec3::Y, spin: 0.0, age: 0.0, life: 1.0, size: 0.01, color: Vec3::ONE, kind: PUFF, resting: false, phase: 0.0 };
            let n = (3.0 + hard * hard * if real { 18.0 } else { 30.0 }) as u32;
            for _ in 0..n {
                let side = Vec3::new(r.range(-1.0, 1.0), 0.0, r.range(-1.0, 1.0));
                let vel = back * r.range(1.0, 3.2) + side * (0.35 + 0.35 * hard) + Vec3::Y * r.range(0.9, 3.3) * (0.45 + 0.55 * hard);
                let (size, color) = if real {
                    (r.range(0.006, 0.017), Vec3::new(0.36, 0.25, 0.16) * r.range(0.65, 1.15))
                } else {
                    (r.range(0.0050, 0.0095), Vec3::splat(r.range(0.04, 0.12)))
                };
                fx.particles.push(Particle { pos: at + side * 0.07 + Vec3::Y * 0.03, vel, life: r.range(0.7, 1.5), size, color, kind: CRUMB, ..plain });
            }
            if !real {
                continue;
            }
            for _ in 0..(1.0 + hard * 3.2) as u32 {
                let side = Vec3::new(r.range(-1.0, 1.0), 0.0, r.range(-1.0, 1.0));
                fx.particles.push(Particle { pos: at + side * 0.05 + Vec3::Y * 0.05, vel: back * r.range(0.5, 1.3) + side * 0.3 + Vec3::Y * r.range(0.25, 0.6), life: r.range(0.45, 0.80) * (0.6 + 0.6 * hard), size: r.range(0.08, 0.14) * (0.5 + 0.8 * hard), color: Vec3::new(0.52, 0.38, 0.26), phase: r.f32(), ..plain });
            }
            for _ in 0..(hard * hard * 3.0) as u32 {
                let side = Vec3::new(r.range(-1.0, 1.0), 0.0, r.range(-1.0, 1.0));
                let axis = side.normalize_or(Vec3::X);
                fx.particles.push(Particle { pos: at + side * 0.06 + Vec3::Y * 0.03, vel: back * r.range(1.0, 2.6) + side * 0.5 + Vec3::Y * r.range(1.2, 2.8), rot: Quat::arc(Vec3::Y, axis), axis, spin: r.range(6.0, 16.0), life: r.range(0.9, 1.5), size: r.range(0.018, 0.034), color: Vec3::new(0.30, 0.50, 0.18) * r.range(0.75, 1.1), kind: LEAF, phase: r.f32(), ..plain });
            }
        }
    }
    /// The same for whoever falls, or slides over it.
    pub fn flies(&mut self, w: &mut World, all: &[Step]) {
        let list: Vec<_> = all.iter().filter(|s| s.hard > 0.25).flat_map(|s| {
            let n = match s.made { Made::Fall => 2, Made::Slide => 5, _ => 0 };
            (0..n).map(move |k| {
                let a = k as f32 * 2.4;
                (Vec3::new(s.at.x + 0.16 * a.cos() * k as f32 * 0.5, 0.0, s.at.z + 0.16 * a.sin() * k as f32 * 0.5), Vec3::ZERO, (0.35 + 0.65 * s.hard).min(1.0))
            })
        }).collect();
        self.throws(w, list.into_iter());
    }

    /// Everything else since the last look: who ran into whom, who fell, who slid, and who caught it.
    pub fn knocks(&mut self, w: &World) -> Vec<Step> {
        let mut out = Vec::new();
        let man = |i: Id| w.get::<Athlete>(Entity { index: i[0], generation: i[1] });
        if let Some(ev) = w.try_resource::<ContactEvents>() {
            let limb = |b: u64| w.get::<Limb>(Entity::from_bits(b)).copied();
            for e in ev.begin.iter().filter(|e| e.tick > self.heard && !e.sensor && e.speed > DROPS) {
                let is = |b: u64| w.get::<Ball>(Entity::from_bits(b)).is_some();
                if is(e.a) || is(e.b) {
                    continue;
                }
                let (made, a, b, full) = match (limb(e.a), limb(e.b)) {
                    (Some(a), Some(b)) if a.of != b.of && e.speed > KNOCKS => (Made::Hit, a, b.of, (behind(a.limb) * behind(b.limb)).sqrt()),
                    // (Feet are heard as steps.)
                    (Some(a), None) | (None, Some(a)) if a.limb != body::foot(0) as u32 && a.limb != body::foot(1) as u32 && e.point.y < 0.25 => (Made::Fall, a, NOBODY, 1.0),
                    _ => continue,
                };
                let Some(m) = man(a.of) else { continue };
                // (A body is many parts, and they don't all come one after the other.)
                let who = if a.of < b { (a.of, b) } else { (b, a.of) };
                let hard = loud(made, e.speed) * full;
                // (An arm comes first and the shoulder after it: one much harder than the last is heard for itself.)
                if self.last.get(&who).is_some_and(|t| e.tick < t.0 + if made == Made::Hit { 26 } else { 16 } && hard < t.1 + 0.25) {
                    // (The hardest of those that come together is the one that counts.)
                    if let Some(x) = out.iter_mut().rev().find(|x: &&mut (Step, (Id, Id))| x.1 == who) {
                        x.0.hard = x.0.hard.max(hard);
                    }
                    continue;
                }
                self.last.insert(who, (e.tick, hard));
                let heavy = if made == Made::Hit { 0.5 * (m.mass + man(b).map_or(m.mass, |x| x.mass)) } else { m.mass };
                out.push((Step { made, at: e.point, hard, heavy }, who));
            }
            self.heard = ev.tick;
        }
        let mut out: Vec<Step> = out.into_iter().map(|x| x.0).collect();
        for (l, t, v) in w.query_ref::<(&Limb, &Transform, &Velocity)>().filter(|x| x.0.limb == body::PELVIS as u32) {
            let Some(a) = man(l.of) else { continue };
            let fast = level(v.lin).length();
            // On purpose, or thrown so hard that it goes on over the grass.
            let slides = matches!(a.mode, DOWN | LEAP) && t.pos.y < 0.55 && fast > if low::slides(a) { 1.8 } else { 3.2 };
            let was = self.slid.insert(l.of, slides || self.slid.get(&l.of) == Some(&true) && a.mode != UP).unwrap_or(false);
            if slides && !was {
                out.push(Step { made: Made::Slide, at: Vec3::new(t.pos.x, 0.05, t.pos.z) + level(v.lin) * 0.3, hard: (fast / 7.0).min(1.0) * if low::slides(a) { 1.0 } else { 0.7 }, heavy: a.mass });
            }
        }
        if let Some((b, t, v)) = w.query_ref::<(&Ball, &Transform, &Velocity)>().next() {
            if b.state == HELD && self.flew {
                out.push(Step { made: Made::Catch, at: t.pos, hard: 0.8, heavy: 85.0 });
            }
            self.flew = b.state == THROWN && v.lin.length() > 2.0;
        }
        out
    }

    /// The same in a replay, where only what is seen of a foot tells that it came down. `dt`: since the last look.
    pub fn again(&mut self, w: &World, dt: f32) -> Vec<Step> {
        let mut out = Vec::new();
        for (l, t) in w.query_ref::<(&Limb, &Transform)>() {
            if l.limb != body::foot(0) as u32 && l.limb != body::foot(1) as u32 {
                continue;
            }
            let Some(a) = w.get::<Athlete>(Entity { index: l.of[0], generation: l.of[1] }) else { continue };
            let (was, least, on) = self.seen.get(&(l.of, l.limb)).copied().unwrap_or((t.pos, t.pos.y, true));
            let least = least.min(t.pos.y.max(0.03));
            let fast = level(t.pos - was).length() / dt.max(1e-3);
            // (Cut to somewhere else, or shown from its beginning: that is no step.)
            let jumps = fast > 25.0;
            let down = t.pos.y < least + if on { 0.05 } else { 0.03 };
            if down && !on && !jumps {
                let hard = (0.30 + 0.05 * fast).min(0.8);
                out.push(Step { made: Made::Step, at: t.pos, hard, heavy: a.mass });
            }
            self.seen.insert((l.of, l.limb), (t.pos, least, down || jumps));
        }
        out
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// How hard the hits of a match are to the ear.
    #[test]
    fn measures() {
        let mut app = crate::alone(5, margins::play::MATCH, [0; 2], margins::stage::FIRST).unwrap();
        let mut s = Steps::new();
        let mut all: Vec<(f32, u32)> = Vec::new();
        for _ in 0..60 * 100 {
            app.frame(app.cfg.frame_ns);
            for k in s.knocks(&app.world).iter().filter(|k| k.made == Made::Hit) {
                all.push((k.hard, 0));
            }
        }
        all.sort_by(|a, b| a.0.total_cmp(&b.0));
        let n = all.len();
        eprintln!("{n} hits; {:?}", [0.1, 0.25, 0.5, 0.75, 0.9, 0.95, 0.99].map(|q| (all[(n as f32 * q) as usize].0 * 100.0).round()));
    }
}
