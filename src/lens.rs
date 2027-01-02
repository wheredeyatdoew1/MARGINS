//! The places a game is watched from besides the one behind the player: the broadcast camera high above one sideline, a
//! camera at the edge of the grass, and out of a robot's own head. The game, its replays and the theater share them.

use crate::eye::{level, limb};
use glam::{Quat, Vec3};
use margins::flight::Ball;
use margins::play::{MATCH, Play, WIDE};
use margins::{Id, body};
use crate::settings::{self, Is};
use russet_core::components::{Name, Transform};
use russet_core::doll::Limb;
use russet_ecs::{Entity, World};
use russet_render::{Renderer, View};
use std::sync::atomic::{AtomicU32, Ordering::Relaxed};

pub const FAR: f32 = 900.0;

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

/// The sideline the game is seen from (1 or -1): always the same one of the two there are, whichever way the ball goes.
pub fn side(w: &World) -> f32 {
    w.query_ref::<&Play>().next().map_or(1.0, margins::seats::side)
}

/// The sun stays where it is over the stands, too.
pub fn sun(w: &mut World) {
    let side = side(w);
    crate::bowl::stands(w, side);
    if let Some(l) = w.try_resource_mut::<russet_core::look::Look>() {
        // (Where there is an hour of the day, it says where the sun is.)
        if let Some(d) = &mut l.0.day {
            d.azimuth = d.azimuth.rem_euclid(180.0) + if side < 0.0 { 180.0 } else { 0.0 };
            if d.flood.x * side > 0.0 {
                (d.flood.x, d.flood.z) = (-d.flood.x, -d.flood.z);
            }
        }
        let d = &mut l.0.sun.dir;
        // (From the field's file: to the left of whoever goes the first way.)
        if d.x * side > 0.0 {
            (d.x, d.z) = (-d.x, -d.z);
        }
    }
}

/// What the picture is of, for the lens it is taken with.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Taken {
    /// Somebody plays by it, or watches the game go on.
    Play,
    /// Through a unit's own eyes.
    Inside,
    /// Again, or between two plays: a camera on somebody.
    Shot,
}

/// The lens for this view, `gone` seconds after the last one. In a play whatever matters stays sharp: only the stands far
/// behind are soft, and only what moves both by itself and across the picture smears. A shot picks somebody out.
pub fn glass(v: &View, how: Taken, gone: f32) -> Option<russet_render::renderer::Lens> {
    let far = v.eye.distance(v.target).max(0.5);
    // (The longer the lens, the less is sharp.)
    let long = (38.0 / v.fov_y_deg.max(8.0)).clamp(0.6, 2.2);
    let close = how == Taken::Shot && far < 16.0;
    let (smears, soft) = (settings::part(Is::Smears), settings::part(Is::Focus));
    let l = russet_render::renderer::Lens {
        focus: far,
        near: if close { 0.45 * far } else { far },
        far: if close { 0.55 * far + 1.0 } else { 45.0 },
        wide: soft * match how {
            Taken::Inside => 0.0,
            Taken::Play => 3.2 * long.min(1.0),
            Taken::Shot if close => 11.0 * long,
            Taken::Shot => 4.5 * long.min(1.4),
        },
        shutter: smears * match how {
            Taken::Shot => 1.0 / 60.0,
            _ => 1.0 / 170.0,
        },
        eye: if how == Taken::Shot { 0.3 } else { 0.0 },
        gone,
        // (A picture that is made larger is sharpened when that is done.)
        crisp: if settings::of(Is::Scale) == 3 && !settings::dlss() { settings::part(Is::Sharp) } else { 0.0 },
    };
    (l.wide > 0.0 || l.shutter > 0.0 || l.crisp > 0.0).then_some(l)
}

/// A camera on its own legs: it swings after what it looks at.
#[derive(Debug, Clone, Copy, Default)]
pub struct Lens {
    at: Vec3,
    to: Vec3,
    fov: f32,
    /// It has looked at something before, and from which side of the field.
    set: bool,
    side: f32,
    /// Where the play was when it ended.
    last: Vec3,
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

    /// Which side of the field the cameras are on. Whoever has the ball always plays towards +x, so with the other club it
    /// is the far side: seen from the stands nothing turns round, and one club goes to the right, the other to the left.
    fn side(&mut self, w: &World) -> f32 {
        let side = side(w);
        if side != self.side {
            (self.side, self.set) = (side, false);
        }
        side
    }

    /// What there is to see: the ball, and whoever it is about, as long as they are near each other.
    /// Once the play is over (`live` false) only them: the ball may be on its way into the stand.
    fn both(&mut self, w: &World, who: Id, live: bool) -> Option<(Vec3, f32)> {
        let ball = ball(w)?;
        if live || !self.set {
            self.last = ball;
        }
        // (Nobody plays: it stays where the play ended, whoever has the ball next and wherever somebody throws it.)
        if !live && w.query_ref::<&Play>().next().is_some_and(|p| p.auto != 0 && p.drill == MATCH) {
            return Some((self.last, 7.0));
        }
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
        let (mid, apart) = self.both(w, who, live)?;
        let to = Vec3::new(mid.x, 1.0 + 0.10 * (mid.y - 1.0).max(0.0) + 0.50 * (mid.y - 5.0).max(0.0), mid.z * 0.80);
        let at = Vec3::new(mid.x * 0.94, 14.5, self.side(w) * (WIDE + 17.0));
        Some(self.go(at, to, 18.5 + 0.72 * apart, [2.6, 3.4], dt))
    }

    /// At the edge of the grass, as high as somebody who stands there.
    pub fn sideline(&mut self, w: &World, who: Id, live: bool, dt: f32) -> Option<View> {
        let (mid, apart) = self.both(w, who, live)?;
        let to = Vec3::new(mid.x, 1.0 + 0.30 * (mid.y - 1.0).max(0.0), mid.z);
        // (It steps back from whoever comes its way.)
        let side = self.side(w);
        let at = Vec3::new(mid.x - 2.5 * side, 1.65, side * (WIDE + 2.2).max(side * mid.z + 6.5));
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

/// Where the head of the one in slot `slot` is, and which way it looks.
pub fn face(w: &World, slot: u32) -> Option<(Vec3, Vec3)> {
    let i = w.query_ref::<(Entity, &margins::Athlete)>().find(|x| x.1.slot == slot).map(|(e, _)| [e.index, e.generation])?;
    w.query_ref::<(&Limb, &Transform)>().find(|(l, _)| l.of == i && l.limb == body::HEAD as u32).map(|(_, t)| (t.pos, t.rot * Vec3::X))
}

/// A picture out of somebody's head has no head in it, and one from below the ground has no ground: that is out of the way
/// while `f` draws, and back after.
pub fn clear<T>(r: &mut Renderer, w: &mut World, who: Option<Id>, eye: Vec3, f: impl FnOnce(&mut Renderer, &mut World) -> T) -> T {
    let mut away: Vec<Entity> = who.and_then(|i| w.query_ref::<(Entity, &Limb)>().find(|(_, l)| l.of == i && l.limb == body::HEAD as u32).map(|x| x.0)).into_iter().collect();
    let grass = r.quality.grass;
    if eye.y < 0.03 {
        r.quality.grass = 0.0;
        away.extend(w.query_ref::<(Entity, &Name)>().filter(|(_, n)| matches!(n.0.as_str(), "turf" | "lines" | "line_ball" | "line_first")).map(|x| x.0));
    }
    let was: Vec<(Entity, Vec3)> = away.into_iter().filter_map(|e| w.get_mut::<Transform>(e).map(|t| { let p = t.pos; t.pos.y -= 90.0; (e, p) })).collect();
    let out = f(r, w);
    r.quality.grass = grass;
    for (e, p) in was {
        if let Some(t) = w.get_mut::<Transform>(e) {
            t.pos = p;
        }
    }
    out
}

/// How wide the picture is over high, for views that are so many degrees wide whatever they are shown on.
static ASPECT: AtomicU32 = AtomicU32::new(0);
pub fn shape(size: (f32, f32)) {
    ASPECT.store((size.0 / size.1.max(1.0)).to_bits(), Relaxed);
}
/// How high a view is (degrees) that is so wide.
pub fn high(wide: f32) -> f32 {
    let a = f32::from_bits(ASPECT.load(Relaxed));
    let a = if a > 0.2 { a } else { 16.0 / 9.0 };
    (2.0 * ((wide.to_radians() * 0.5).tan() / a).atan()).to_degrees()
}
/// How wide one sees out of a cockpit (degrees).
pub fn widest() -> f32 {
    let more = f32::from_bits(MORE.load(Relaxed));
    opened(if more > 0.0 { more } else { 1.0 })
}
/// The same with so much more to it (1: as it is in the settings).
pub fn opened(more: f32) -> f32 {
    (settings::of(Is::Cockpit) as f32 * more).clamp(45.0, 150.0)
}
/// What the wheel has made of it.
static MORE: AtomicU32 = AtomicU32::new(0);
pub fn opens(more: f32) {
    MORE.store(more.to_bits(), Relaxed);
}

/// A camera in a robot's head: it goes wherever that goes, lies on its side with it and turns over with it.
#[derive(Debug, Clone, Copy, Default)]
pub struct Ride {
    who: Option<Id>,
    turn: Quat,
    high: f32,
    /// Which way is up for it.
    pub up: Vec3,
}
impl Ride {
    /// The next picture is there at once.
    pub fn cut(&mut self) {
        self.who = None;
    }
    /// Out of this one's head; `pitch`: how far up whoever looks wants to look (radians), `yaw`: and to the side.
    pub fn see(&mut self, w: &World, who: Id, [yaw, pitch]: [f32; 2], wide: f32, dt: f32) -> Option<View> {
        let t = w.query_ref::<(&Limb, &Transform)>().find(|(l, _)| l.of == who && l.limb == body::HEAD as u32).map(|x| *x.1)?;
        let cut = self.who.replace(who) != Some(who);
        // (Each step shakes a head; a neck takes the worst out of it, and nothing of where it is turned to.)
        let ease = |rate: f32| if cut { 1.0 } else { 1.0 - (-rate * dt).exp() };
        self.turn = if cut { t.rot } else { self.turn.slerp(t.rot, ease(15.0)).normalize() };
        self.high = if cut { t.pos.y } else { self.high + (t.pos.y - self.high) * ease(16.0) };
        // (Whoever is made sick by it has it roll less: then only the way it looks is the head's.)
        let less = 1.0 - settings::part(Is::Sways);
        let turn = if less > 0.0 {
            let way = self.turn * Vec3::X;
            let flat = crate::eye::level(way).normalize_or(Vec3::X);
            let high = way.y.clamp(-0.9, 0.9).asin();
            self.turn.slerp(Quat::from_rotation_y(-yaw_of(flat)) * Quat::from_rotation_z(high * (1.0 - 0.6 * less)), less)
        } else {
            self.turn
        };
        let (ahead, up) = (turn * Vec3::X, turn * Vec3::Y);
        // The head looks up or down by itself, too: the further of the two counts, and none of it for one who lies there.
        let own = ahead.y.clamp(-1.0, 1.0).asin();
        let more = if own * pitch <= 0.0 { pitch } else if pitch.abs() > own.abs() { pitch - own } else { 0.0 };
        let stands = ((up.y - 0.35) / 0.35).clamp(0.0, 1.0);
        let q = turn * Quat::from_rotation_y(-yaw) * Quat::from_rotation_z(more * stands);
        let eye = Vec3::new(t.pos.x, self.high, t.pos.z) + self.turn * Vec3::new(0.21, 0.17, 0.0);
        let eye = Vec3::new(eye.x, eye.y.max(0.14), eye.z);
        self.up = q * Vec3::Y;
        Some(View { eye, target: eye + q * Vec3::X, fov_y_deg: high(wide), near: 0.06, far: FAR })
    }
}

/// Behind somebody, along `way`, so far back.
pub fn behind(pivot: Vec3, way: Vec3, back: f32, fov: f32) -> View {
    // (Never under the grass: it comes nearer instead. In the theater it may: [`under`].)
    let back = if way.y > 0.0 { back.min((pivot.y - 0.22).max(0.3) / way.y) } else { back };
    under(pivot, way, back, fov)
}

/// The same for whoever may look from under the grass as well: from below there is nothing in the way.
pub fn under(pivot: Vec3, way: Vec3, back: f32, fov: f32) -> View {
    let eye = pivot - way * back;
    View { eye, target: eye + way, fov_y_deg: fov, near: 0.10, far: FAR }
}

#[cfg(test)]
mod tests {
    use super::*;
    use margins::play::OVER;

    /// From the stands one club goes to the right and the other to the left, and the sun stays where it is.
    #[test]
    fn the_stands_stay_where_they_are() {
        let mut app = crate::alone(4, MATCH, [0; 2], margins::stage::FIRST).unwrap();
        (0..90).for_each(|_| app.frame(app.cfg.frame_ns));
        let (e, p) = crate::game(&app);
        let mut seen = Vec::new();
        for club in [0, 1] {
            app.world.insert(e, Play { club, ..p });
            sun(&mut app.world);
            let light = app.world.resource::<russet_core::look::Look>().0.sun.dir;
            for wide in [true, false] {
                let mut l = Lens::default();
                let v = if wide { l.broadcast(&app.world, p.human, true, 0.02) } else { l.sideline(&app.world, p.human, true, 0.02) }.unwrap();
                // What is to the right on the screen, and how far along that the attack goes and the light comes from.
                let right = (v.target - v.eye).cross(Vec3::Y).normalize();
                seen.push([right.x, right.dot(level(light))]);
            }
        }
        assert!(seen[0][0] > 0.9 && seen[2][0] < -0.9 && seen[1][0] > 0.9 && seen[3][0] < -0.9, "{seen:?}");
        assert!((seen[0][1] - seen[2][1]).abs() < 0.12 && (seen[1][1] - seen[3][1]).abs() < 0.12, "{seen:?}");
        // The play is over and somebody throws the ball away: nobody looks after it.
        app.world.insert(e, Play { club: 0, auto: 1, phase: OVER, ..p });
        let mut l = Lens::default();
        let was = l.broadcast(&app.world, p.human, true, 0.02).unwrap();
        let b = app.world.query_ref::<(Entity, &Ball)>().next().map(|x| x.0).unwrap();
        app.world.get_mut::<Transform>(b).unwrap().pos.x += 40.0;
        let now = (0..60).filter_map(|_| l.broadcast(&app.world, p.human, false, 0.02)).last().unwrap();
        assert!((now.eye - was.eye).length() < 3.0, "{was:?} {now:?}");
    }
}
