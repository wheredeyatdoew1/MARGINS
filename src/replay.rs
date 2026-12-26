//! Every catch once more, slowly and from close by, once the play is over. The game stands still meanwhile: where
//! everything was is laid over the world for the picture, and put back before it goes on.

use crate::eye::level;
use glam::{Quat, Vec3};
use margins::flight::{Ball, THROWN};
use margins::play::{CATCHES, LIVE, OVER, Play};
use margins::{Athlete, Id, NOBODY, body};
use russet_core::components::Transform;
use russet_core::doll::Limb;
use russet_ecs::{Entity, World};
use russet_render::View;
use std::collections::VecDeque;

/// So long before the catch it begins, and so long after it it ends (s of the game).
const BEFORE: f32 = 1.05;
const AFTER: f32 = 1.05;
/// How long after the whistle.
const WAITS: f32 = 2.2;

struct Shot {
    t: f32,
    at: Vec<(Entity, Vec3, Quat)>,
    ball: Vec3,
}

#[derive(Default)]
pub struct Replay {
    tape: VecDeque<Shot>,
    play: u32,
    t: f32,
    catches: u32,
    flies: bool,
    /// When it was caught, by whom, and which way they went.
    caught: Option<f32>,
    pub who: Id,
    way: Vec3,
    /// From which side it is seen.
    from: Vec3,
    /// Where it is while it is shown.
    now: Option<f32>,
    shown: bool,
    /// Where everything really is.
    real: Vec<(Entity, Transform)>,
    at: Vec3,
    pub clock: f32,
}

/// Limbs, robots and the ball.
fn things(w: &World) -> Vec<(Entity, Transform)> {
    let mut all: Vec<(Entity, Transform)> = w.query_ref::<(Entity, &Limb, &Transform)>().map(|(e, _, t)| (e, *t)).collect();
    all.extend(w.query_ref::<(Entity, &Athlete, &Transform)>().map(|(e, _, t)| (e, *t)));
    all.extend(w.query_ref::<(Entity, &Ball, &Transform)>().map(|(e, _, t)| (e, *t)));
    all
}

impl Replay {
    /// The game has gone on by `dt`.
    pub fn watch(&mut self, w: &World, p: &Play, dt: f32) {
        if p.count != self.play {
            *self = Replay { play: p.count, catches: p.tally[CATCHES], who: NOBODY, ..Default::default() };
        }
        self.t += dt;
        let flew = std::mem::replace(&mut self.flies, w.query_ref::<&Ball>().next().is_some_and(|b| b.state == THROWN));
        if p.tally[CATCHES] > self.catches && p.phase == LIVE {
            self.catches = p.tally[CATCHES];
            // (Out of the air, not off the ground. The last one, if there was more than one.)
            if flew && let Some((e, a)) = w.query_ref::<(Entity, &Athlete)>().find(|x| x.1.carries != 0) {
                (self.caught, self.who, self.way) = (Some(self.t), [e.index, e.generation], Vec3::new(a.ahead[0], 0.0, a.ahead[1]));
            }
        }
        if !matches!(p.phase, LIVE | OVER) || self.shown || self.caught.is_some_and(|c| self.t > c + AFTER + 0.1) {
            return;
        }
        let Some(ball) = w.query_ref::<(&Ball, &Transform)>().next().map(|x| x.1.pos) else { return };
        self.tape.push_back(Shot { t: self.t, at: things(w).into_iter().map(|(e, t)| (e, t.pos, t.rot)).collect(), ball });
        while self.caught.is_none() && self.tape.front().is_some_and(|s| s.t < self.t - BEFORE - 0.3) {
            self.tape.pop_front();
        }
    }

    pub fn on(&self) -> bool {
        self.now.is_some()
    }

    /// Whether it is time for one; from then on it is on.
    pub fn begins(&mut self, w: &World, p: &Play) -> bool {
        if self.on() || self.shown || p.count != self.play || p.phase != OVER || p.clock < WAITS || p.over != 0 || self.tape.len() < 30 {
            return false;
        }
        let Some(c) = self.caught else { return false };
        (self.now, self.shown, self.clock) = (Some((c - BEFORE).max(self.tape[0].t)), true, 0.0);
        self.real = things(w);
        self.at = self.tape[0].ball;
        // From where nobody stands in between, rather from ahead of them and from beside than from behind.
        let k = self.tape.partition_point(|s| s.t < c).min(self.tape.len() - 1);
        let chests: Vec<(bool, Vec3)> = self.tape[k].at.iter().filter_map(|(e, x, _)| w.get::<Limb>(*e).filter(|l| l.limb == body::CHEST as u32).map(|l| (l.of == self.who, *x))).collect();
        let me = chests.iter().find(|x| x.0).map_or(self.tape[k].ball, |x| x.1);
        let worth = |out: Vec3| {
            let blocked: f32 = chests.iter().filter(|x| !x.0).map(|x| {
                let d = level(x.1 - me);
                let along = d.dot(out);
                if (0.0..4.6).contains(&along) { (1.1 - (d - out * along).length()).max(0.0) } else { 0.0 }
            }).sum();
            0.8 * out.dot(self.way) - 3.0 * blocked
        };
        self.from = (0..12).map(|i| Quat::from_rotation_y(i as f32 * std::f32::consts::TAU / 12.0) * Vec3::X).max_by(|a, b| worth(*a).total_cmp(&worth(*b))).unwrap_or(Vec3::Z);
        true
    }

    /// Seconds before (below 0) or after the catch.
    pub fn since(&self) -> f32 {
        self.now.unwrap_or(0.0) - self.caught.unwrap_or(0.0)
    }

    /// Goes on by `dt` of the clock on the wall and lays that moment over the world. None: it is over, and everything
    /// is back where it was.
    pub fn show(&mut self, w: &mut World, dt: f32, skip: bool) -> Option<View> {
        let now = self.now?;
        let since = self.since();
        let last = self.tape.back().map_or(0.0, |s| s.t);
        if skip || now >= last || since > AFTER {
            self.end(w);
            return None;
        }
        self.clock += dt;
        // Slowest while the hands close on it.
        let slow = |a: f32, b: f32| ((since - a) / (b - a)).clamp(0.0, 1.0);
        let pace = 0.75 - 0.45 * slow(-0.70, -0.45) + 0.35 * slow(0.25, 0.50);
        let now = now + dt * pace;
        self.now = Some(now);
        let k = self.tape.partition_point(|s| s.t <= now).clamp(1, self.tape.len() - 1);
        let (a, b) = (&self.tape[k - 1], &self.tape[k]);
        let u = ((now - a.t) / (b.t - a.t).max(1e-4)).clamp(0.0, 1.0);
        let mut chest = None;
        for (x, y) in a.at.iter().zip(&b.at) {
            if x.0 != y.0 {
                continue;
            }
            let (pos, rot) = (x.1.lerp(y.1, u), x.2.slerp(y.2, u));
            if w.get::<Limb>(x.0).is_some_and(|l| l.of == self.who && l.limb == body::CHEST as u32) {
                chest = Some(pos);
            }
            if let Some(t) = w.get_mut::<Transform>(x.0) {
                (t.pos, t.rot) = (pos, rot);
            }
        }
        // On whoever catches it, with the ball in the picture while it comes; round them, slowly.
        let ball = a.ball.lerp(b.ball, u);
        let chest = chest.unwrap_or(ball);
        let to = chest.lerp(ball, 0.35 * (1.0 - (ball.distance(chest) / 9.0).min(1.0)));
        let first = self.clock <= dt * 1.5;
        self.at += (to - self.at) * if first { 1.0 } else { 1.0 - (-9.0 * dt).exp() };
        let out = Quat::from_rotation_y(-0.42 + 0.17 * self.clock) * self.from;
        let eye = self.at + out * (4.3 - 0.9 * slow(-0.9, 0.2)) + Vec3::Y * 0.25;
        Some(View { eye: Vec3::new(eye.x, eye.y.max(0.55), eye.z), target: self.at, fov_y_deg: 42.0, near: 0.12, far: 400.0 })
    }

    /// Everything back to where it really is.
    pub fn end(&mut self, w: &mut World) {
        for (e, t) in self.real.drain(..) {
            if let Some(x) = w.get_mut::<Transform>(e) {
                *x = t;
            }
        }
        self.now = None;
        self.tape.clear();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Catches are shown again, and the game goes on from exactly where it was.
    #[test]
    fn a_replay_leaves_the_game_as_it_was() {
        let mut app = crate::alone(2, margins::play::MATCH, [0; 2], margins::stage::FIRST).unwrap();
        let mut r = Replay::default();
        let dt = 1.0 / 60.0;
        for _ in 0..60 * 60 {
            app.frame(app.cfg.frame_ns);
            let p = crate::game(&app).1;
            r.watch(&app.world, &p, dt);
            if !r.begins(&app.world, &p) {
                continue;
            }
            let before = app.world.state_hash();
            let (mut frames, mut moved) = (0, false);
            while r.show(&mut app.world, dt, false).is_some() {
                frames += 1;
                moved |= app.world.state_hash() != before;
            }
            assert!(moved && (120..600).contains(&frames), "{frames} frames");
            assert_eq!(app.world.state_hash(), before);
            assert!(!r.begins(&app.world, &p), "once each");
            return;
        }
        panic!("nobody caught anything");
    }
}
