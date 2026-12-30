//! What feet do to the turf, for eyes and ears only: a puff and a few blades thrown back by each step
//! that pushes, and the dull knock of a shoe. Nothing of it goes back into the game.

use crate::eye::level;
use glam::{Quat, Vec3};
use margins::{Athlete, Id, body};
use russet_core::components::{Rng, Velocity};
use russet_core::doll::Limb;
use russet_core::fx::{Fx, LEAF, PUFF, Particle};
use russet_core::turn::Turn;
use russet_ecs::{Entity, World};
use std::collections::HashMap;

/// A foot that came down.
pub struct Step {
    pub who: Id,
    pub at: Vec3,
    /// How hard (0 to 1).
    pub hard: f32,
    /// Whoever it was, how heavy they are (kg).
    pub heavy: f32,
}

pub struct Steps {
    was: HashMap<Id, [u32; 2]>,
    rng: Rng,
}

impl Steps {
    pub fn new() -> Steps {
        Steps { was: HashMap::new(), rng: Rng::stream(1, "steps") }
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
                out.push(Step { who: l.of, at, hard, heavy: a.mass });
                // Thrown against the push, or back along the run.
                let back = -(level(v.lin) * 0.05 + push * 0.09);
                let r = &mut self.rng;
                if hard > 0.45 {
                    let phase = r.f32();
                    thrown.push(Particle {
                        pos: at + Vec3::Y * 0.05,
                        vel: back * 0.8 + Vec3::Y * 0.35,
                        rot: Quat::IDENTITY,
                        axis: Vec3::Y,
                        spin: 0.0,
                        age: 0.0,
                        life: 0.30 + 0.25 * hard,
                        size: 0.04 + 0.055 * hard,
                        color: Vec3::new(0.93, 0.98, 0.86),
                        kind: PUFF,
                        resting: false,
                        phase,
                    });
                }
                for _ in 0..(hard * hard * 9.0) as u32 {
                    let side = Vec3::new(r.range(-1.0, 1.0), 0.0, r.range(-1.0, 1.0));
                    let shade = r.range(0.75, 1.1);
                    thrown.push(Particle {
                        pos: at + side * 0.06 + Vec3::Y * 0.03,
                        vel: back * r.range(1.0, 3.0) + side * 0.5 + Vec3::Y * r.range(1.3, 3.2) * (0.5 + 0.5 * hard),
                        rot: Quat::arc(Vec3::Y, side.normalize_or(Vec3::X)),
                        axis: side.normalize_or(Vec3::X),
                        spin: r.range(6.0, 16.0),
                        age: 0.0,
                        life: r.range(1.0, 1.6),
                        size: r.range(0.022, 0.045),
                        color: if r.f32() < 0.5 { Vec3::new(0.86, 0.96, 0.78) } else { Vec3::new(0.24, 0.55, 0.22) } * shade,
                        kind: LEAF,
                        resting: false,
                        phase: r.f32(),
                    });
                }
            }
        }
        if !thrown.is_empty()
            && let Some(fx) = w.try_resource_mut::<Fx>()
        {
            fx.particles.extend(thrown);
        }
        out
    }
}
