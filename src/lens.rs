//! The places a game is watched from besides the one behind the player: the broadcast camera high above one sideline, a
//! camera at the edge of the grass, and out of a robot's own head. The game, its replays and the theater share them.

use crate::eye::{level, limb};
use glam::Vec3;
use margins::flight::Ball;
use margins::play::WIDE;
use margins::{Id, body};
use russet_core::components::Transform;
use russet_core::doll::Limb;
use russet_ecs::{Entity, World};
use russet_render::View;

pub const FAR: f32 = 400.0;

/// Which way a yaw (about up, 0 is +x, the right is more) and a pitch (up is more) look.
pub fn toward(yaw: f32, pitch: f32) -> Vec3 {
    Vec3::new(yaw.cos() * pitch.cos(), pitch.sin(), yaw.sin() * pitch.cos())
}

/// The yaw of a way on the grass.
pub fn yaw_of(d: Vec3) -> f32 {
    d.z.atan2(d.x)
}

/// The short way round from one yaw to another.
pub fn around(from: f32, to: f32) -> f32 {
    (to - from + std::f32::consts::PI).rem_euclid(std::f32::consts::TAU) - std::f32::consts::PI
}

pub fn ball(w: &World) -> Option<Vec3> {
    w.query_ref::<(&Ball, &Transform)>().next().map(|x| x.1.pos)
}

/// Where a robot's head is and which way its face points.
pub fn head(w: &World, who: Id) -> Option<(Vec3, Vec3)> {
    w.query_ref::<(&Limb, &Transform)>().find(|(l, _)| l.of == who && l.limb == body::HEAD as u32).map(|(_, t)| (t.pos, t.rot * Vec3::X))
}

/// A camera on its own legs: it swings after what it looks at.
#[derive(Debug, Clone, Copy, Default)]
pub struct Lens {
    at: Vec3,
    to: Vec3,
    fov: f32,
    /// It has looked at something before.
    set: bool,
}

impl Lens {
    /// The next picture is there at once, not in a swing.
    pub fn cut(&mut self) {
        self.set = false;
    }

    fn go(&mut self, at: Vec3, to: Vec3, fov: f32, [moves, turns]: [f32; 2], dt: f32) -> View {
        let ease = |rate: f32| if self.set { 1.0 - (-rate * dt).exp() } else { 1.0 };
        let (a, b) = (ease(moves), ease(turns));
        self.at += (at - self.at) * a;
        self.to += (to - self.to) * b;
        self.fov += (fov - self.fov) * ease(2.2);
        self.set = true;
        View { eye: self.at, target: self.to, fov_y_deg: self.fov, near: 0.12, far: FAR }
    }

    /// What there is to see: the ball, and whoever it is about, as long as they are near each other.
    /// Once the play is over (`live` false) only them: the ball may be on its way into the stand.
    fn both(w: &World, who: Id, live: bool) -> Option<(Vec3, f32)> {
        let ball = ball(w)?;
        let Some(me) = limb(w, who, body::PELVIS).map(|x| x.0) else { return Some((ball, 0.0)) };
        if !live {
            return Some((me, 6.0));
        }
        let apart = level(me - ball).length();
        let share = 0.38 * (1.0 - ((apart - 14.0) / 16.0).clamp(0.0, 1.0));
        Some((ball.lerp(me, share), apart.min(26.0)))
    }

    /// High above the sideline, level with the ball, as on television.
    pub fn broadcast(&mut self, w: &World, who: Id, live: bool, dt: f32) -> Option<View> {
        let (mid, apart) = Lens::both(w, who, live)?;
        let to = Vec3::new(mid.x, 1.0 + 0.10 * (mid.y - 1.0).max(0.0), mid.z * 0.80);
        let at = Vec3::new(mid.x * 0.94, 14.5, WIDE + 17.0);
        Some(self.go(at, to, 18.5 + 0.72 * apart, [2.6, 3.4], dt))
    }

    /// At the edge of the grass, as high as somebody who stands there.
    pub fn sideline(&mut self, w: &World, who: Id, live: bool, dt: f32) -> Option<View> {
        let (mid, apart) = Lens::both(w, who, live)?;
        let to = Vec3::new(mid.x, 1.0 + 0.30 * (mid.y - 1.0).max(0.0), mid.z);
        // (It steps back from whoever comes its way.)
        let at = Vec3::new(mid.x - 2.5, 1.65, (WIDE + 2.2).max(mid.z + 6.5));
        let far = (at - to).length();
        let fov = (2.0 * ((3.6 + 0.22 * apart) / far).atan()).to_degrees().clamp(13.0, 52.0);
        Some(self.go(at, to, fov, [3.0, 5.0], dt))
    }

    /// Near whoever it is about, from this side, slowly round them: for a catch or a hit.
    pub fn close(&mut self, to: Vec3, out: Vec3, dt: f32) -> View {
        let eye = to + out + Vec3::Y * 0.25;
        self.go(Vec3::new(eye.x, eye.y.max(0.55), eye.z), to, 42.0, [9.0, 9.0], dt)
    }
}

/// A picture out of somebody's head has no head in it: it is out of the way while `f` draws, and back after.
pub fn headless<T>(w: &mut World, who: Option<Id>, f: impl FnOnce(&mut World) -> T) -> T {
    let e = who.and_then(|i| w.query_ref::<(Entity, &Limb)>().find(|(_, l)| l.of == i && l.limb == body::HEAD as u32).map(|x| x.0));
    let was = e.and_then(|e| w.get_mut::<Transform>(e)).map(|t| std::mem::replace(&mut t.pos, Vec3::new(0.0, -60.0, 0.0)));
    let out = f(w);
    if let (Some(e), Some(p)) = (e, was) && let Some(t) = w.get_mut::<Transform>(e) {
        t.pos = p;
    }
    out
}

/// Out of the head of a robot that looks along `way`.
pub fn first(head: Vec3, way: Vec3, fov: f32) -> View {
    let eye = head + level(way).normalize_or(Vec3::X) * 0.17 + way * 0.06 + Vec3::Y * 0.11;
    let eye = Vec3::new(eye.x, eye.y.max(0.14), eye.z);
    View { eye, target: eye + way, fov_y_deg: fov, near: 0.06, far: FAR }
}

/// Behind somebody, along `way`, so far back.
pub fn behind(pivot: Vec3, way: Vec3, back: f32, fov: f32) -> View {
    // (Never under the grass: it comes nearer instead.)
    let back = if way.y > 0.0 { back.min((pivot.y - 0.22).max(0.3) / way.y) } else { back };
    let eye = pivot - way * back;
    View { eye, target: eye + way, fov_y_deg: fov, near: 0.10, far: FAR }
}

/// Has the next picture of `w` drawn through the eyes of whoever the person plays, if a play is `live`.
pub fn through(w: &mut World, live: bool) {
    let p = w.query_ref::<&margins::play::Play>().next().copied().filter(|_| live);
    let sights = p.map(|p| margins::sight::sights(w, &p)).unwrap_or_default();
    w.insert_resource(sights);
}
