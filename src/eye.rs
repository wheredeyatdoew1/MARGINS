//! Where it is seen from. Which way that looks also says what "up" on the stick means.

use glam::{Mat4, Vec3};
use margins::flight::{Ball, THROWN};
use margins::play::{MATCH, OVER, Play, passes};
use margins::traits::Job;
use margins::{Athlete, Id, body};
use russet_core::components::{Transform, Velocity};
use russet_core::doll::Limb;
use russet_ecs::{Entity, World};
use russet_render::View;

pub struct Eye {
    at: Vec3,
    to: Vec3,
    way: Vec3,
    /// Which play it looks at (a new one: at once, not in a swing).
    play: u32,
    whose: Id,
    /// Given a knock by hits near by.
    knock: f32,
    /// How far it is lifted over whoever walks past.
    over: f32,
    fov: f32,
    pub view: View,
}

pub fn level(v: Vec3) -> Vec3 {
    Vec3::new(v.x, 0.0, v.z)
}

/// A limb of someone: where it is and how fast it goes.
pub fn limb(w: &World, who: Id, k: usize) -> Option<(Vec3, Vec3)> {
    w.query_ref::<(&Limb, &Transform, &Velocity)>().find(|(l, _, _)| l.of == who && l.limb == k as u32).map(|(_, t, v)| (t.pos, v.lin))
}

impl Eye {
    pub fn new() -> Eye {
        let view = View { eye: Vec3::new(-14.0, 4.0, 0.0), target: Vec3::Y, fov_y_deg: 50.0, near: 0.12, far: 400.0 };
        Eye { at: view.eye, to: view.target, way: Vec3::X, play: 0, whose: margins::NOBODY, knock: 0.0, over: 0.0, fov: view.fov_y_deg, view }
    }

    pub fn follow(&mut self, w: &World, p: &Play, dt: f32) {
        let me = Entity { index: p.human[0], generation: p.human[1] };
        let Some(a) = w.get::<Athlete>(me) else { return };
        let Some((hips, vel)) = limb(w, p.human, body::PELVIS) else { return };
        let ball = w.query_ref::<(&Ball, &Transform)>().next().map(|(b, t)| (*b, t.pos));
        let carrier = w.query_ref::<(Entity, &Athlete)>().find(|(_, a)| a.carries != 0).map(|(e, a)| ([e.index, e.generation], a.team));
        let passer = passes(p) && a.job == Job::Passer as u32;
        // Behind them, looking the way that matters to them.
        let mut way = if a.team == 0 { Vec3::X } else { Vec3::NEG_X };
        let (mut back, mut up, mut ahead) = (4.1, 1.95, 4.5);
        // (Both receivers belong in a passer's picture.)
        let mut wide = 50.0;
        if passer && a.carries != 0 {
            // (More of them, and further apart, in a match.)
            (back, up, ahead) = if p.drill == MATCH { (9.0, 5.2, 13.0) } else { (7.6, 3.9, 9.0) };
            wide = 64.0;
        } else if let Some((c, _)) = carrier.filter(|c| c.1 != a.team && c.0 != p.human) {
            // Somebody to bring down: they stay in the picture.
            if let Some((at, _)) = limb(w, c, body::PELVIS) {
                let d = level(at - hips);
                if d.length() > 1.2 {
                    way = d.normalize();
                }
                (back, up, ahead) = (4.3, 2.05, 3.5);
            }
        } else if ball.is_some_and(|(b, _)| b.state == THROWN) {
            (back, up, ahead) = (6.6, 3.4, 5.5);
        } else if a.carries != 0 && level(vel).length() > 2.0 {
            // A little the way they run.
            way = (way * 2.2 + level(vel).normalize()).normalize();
        } else if passes(p) {
            (back, up, ahead) = (6.6, 3.2, 6.0);
        }
        // After the play: from beside, so that both who met are seen.
        let mut hips = hips;
        if p.phase == OVER && p.clock > 0.5 && let Some((at, _)) = limb(w, a.foe, body::PELVIS).filter(|x| level(x.0 - hips).length() < 6.0) {
            let d = level(at - hips);
            way = self.way;
            if d.length() > 0.5 {
                let across = Vec3::new(-d.z, 0.0, d.x).normalize();
                way = if across.dot(self.way) < 0.0 { -across } else { across };
            }
            hips += d * 0.5;
            (back, up, ahead) = (4.0 + 0.35 * d.length(), 1.75, 1.5);
        }
        let fresh = self.play != p.count;
        self.play = p.count;
        self.whose = p.human;
        let ease = |rate: f32| if fresh { 1.0 } else { 1.0 - (-rate * dt).exp() };
        self.way = (self.way + (way - self.way) * ease(3.2)).normalize_or(way);
        let quick = (level(vel).length() / 9.0).min(1.0);
        let to = level(hips) + self.way * ahead + Vec3::Y * 0.95;
        let at = level(hips) - self.way * (back + 0.5 * quick) + Vec3::Y * up;
        // Whoever walks past between them and the eye is looked over.
        let line = level(to - at);
        let past = p.phase == OVER && w.query_ref::<(Entity, &Athlete)>().map(|(e, _)| [e.index, e.generation]).filter(|e| *e != p.human && *e != a.foe).filter_map(|e| limb(w, e, body::PELVIS)).any(|(x, _)| {
            let d = level(x - at);
            let t = d.dot(line) / line.length_squared().max(0.01);
            (-0.2..0.65).contains(&t) && (d - line * t).length() < 1.1
        });
        self.over += (past as u32 as f32 - self.over) * ease(if past { 5.0 } else { 1.2 });
        let at = at + (Vec3::Y * 2.3 - self.way * 0.6) * self.over;
        self.at += (at - self.at) * ease(7.0);
        self.to += (to - self.to) * ease(9.0);
        // A hit shakes it, once.
        if a.jolt > self.knock + 0.8 {
            self.knock = a.jolt.min(5.0);
        }
        self.knock *= (-7.0 * dt).exp();
        let shake = Vec3::new(0.0, (self.knock * 9.0).sin(), (self.knock * 7.0).cos()) * self.knock * 0.022;
        self.view.eye = self.at + shake;
        self.view.target = self.to + shake * 0.5;
        self.fov += (wide + 6.0 * quick - self.fov) * ease(4.0);
        self.view.fov_y_deg = self.fov;
    }

    /// From the stand, a little up, after the ball: what is behind the menu.
    pub fn about(&mut self, w: &World, p: &Play, dt: f32) {
        let Some(ball) = w.query_ref::<(&Ball, &Transform)>().next().map(|x| x.1.pos) else { return };
        let ease = |rate: f32| if self.play != p.count { 1.0 } else { 1.0 - (-rate * dt).exp() };
        // (To the right of the words.)
        let to = Vec3::new(ball.x - 1.6, 1.0, ball.z * 0.9);
        self.to += (to - self.to) * ease(1.8);
        self.at = self.to + Vec3::new(2.4, 2.3, 9.4);
        self.play = p.count;
        (self.view.eye, self.view.target, self.view.fov_y_deg) = (self.at, self.to, 40.0);
    }

    /// From the sideline, near, level with whoever has something to do with the ball: for pictures of hits.
    pub fn beside(&mut self, w: &World, p: &Play, on: Option<u32>, dt: f32) {
        if let Some(at) = on.and_then(|s| w.query_ref::<(Entity, &Athlete)>().find(|x| x.1.slot == s)).and_then(|(e, _)| limb(w, [e.index, e.generation], body::PELVIS)) {
            // (One of them, whatever the others do.)
            let to = level(at.0) + Vec3::Y * 0.95;
            (self.view.eye, self.view.target, self.view.fov_y_deg) = (to + Vec3::new(0.7, 0.25, 3.4), to, 42.0);
            return;
        }
        let who: Vec<Vec3> = w.query_ref::<(Entity, &Athlete)>().filter(|(_, a)| !passes(p) || a.carries != 0 || a.team == 1).filter_map(|(e, _)| limb(w, [e.index, e.generation], body::PELVIS)).map(|x| x.0).collect();
        let Some(me) = limb(w, p.human, body::PELVIS).map(|x| x.0) else { return };
        // (Both of them while they are near each other, else the person's own.)
        let near: Vec<Vec3> = who.into_iter().filter(|x| level(*x - me).length() < 7.0).collect();
        let mid = level(near.iter().sum::<Vec3>() / near.len().max(1) as f32);
        let wide = near.iter().map(|x| level(*x - mid).length()).fold(0.0, f32::max);
        let ease = |rate: f32| if self.play != p.count { 1.0 } else { 1.0 - (-rate * dt).exp() };
        let to = mid + Vec3::Y * 0.85;
        self.to += (to - self.to) * ease(8.0);
        let at = self.to + Vec3::new(0.8, 0.45, 3.7 + 0.9 * wide);
        self.at += (at - self.at) * ease(8.0);
        self.play = p.count;
        (self.view.eye, self.view.target, self.view.fov_y_deg) = (self.at, self.to, 42.0);
    }

    /// The stick on the field: `x` to the right, `y` away.
    pub fn on_field(&self, x: f32, y: f32) -> [f32; 2] {
        let f = level(self.view.target - self.view.eye).normalize_or(Vec3::X);
        let v = f * y + Vec3::new(-f.z, 0.0, f.x) * x;
        [v.x, v.z]
    }

    /// Where a place in the world is on a screen of `w` by `h` pixels; None behind the eye.
    pub fn on_screen(&self, p: Vec3, (w, h): (f32, f32)) -> Option<[f32; 2]> {
        let v = &self.view;
        let m = Mat4::perspective_rh(v.fov_y_deg.to_radians(), w / h, v.near, v.far) * Mat4::look_at_rh(v.eye, v.target, Vec3::Y);
        let c = m * p.extend(1.0);
        (c.w > 0.1).then(|| [(0.5 + 0.5 * c.x / c.w) * w, (0.5 - 0.5 * c.y / c.w) * h])
    }
}
