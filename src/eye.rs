//! Where it is seen from. Which way that looks also says what "up" on the stick means.

use glam::{Mat4, Vec3};
use crate::lens::{FAR, Lens, Ride, around, behind, toward, widest, yaw_of};
use crate::settings::{self, Is};
use margins::flight::{Ball, THROWN};
use margins::kicks;
use margins::play::{MATCH, OVER, Play, passes};
use margins::traits::Job;
use margins::{Athlete, Id, body};
use russet_core::components::{Transform, Velocity};
use russet_core::doll::Limb;
use russet_ecs::{Entity, World};
use russet_render::View;

pub struct Eye {
    pub cam: Cam,
    /// Where the person looks (see [`toward`]), and how long they have left it as it is.
    pub yaw: f32,
    pitch: f32,
    idle: f32,
    /// What it hangs behind, how far, and the camera of the sidelines.
    pivot: Vec3,
    back: f32,
    lens: Lens,
    ride: Ride,
    at: Vec3,
    to: Vec3,
    /// Which play it looks at (a new one: at once, not in a swing).
    play: u32,
    whose: Id,
    /// Given a knock by hits near by.
    knock: f32,
    /// The person reads the field before the snap ([`Eye::reads`]): how far it has gone back for that.
    pub reads: bool,
    read: f32,
    /// How long it has looked at somebody who has scored, from where, and where they are.
    party: f32,
    front: Vec3,
    of: Vec3,
    fov: f32,
    /// Nothing is about to be shown again: there is time to look at somebody between two plays. Whoever had the ball last,
    /// whom it looks at, from where.
    pub quiet: bool,
    /// How much nearer or further each camera is than it comes (1: as it comes): as asked for, and as it is by now.
    zoom: [[f32; 2]; 4],
    /// Whether what it shows is out of somebody's head.
    rides: bool,
    had: Id,
    near: Option<(u32, Id, Vec3)>,
    pub view: View,
}

/// A zoom, by so many notches of the wheel nearer (above 0) or further.
pub fn zoomed(z: f32, notches: f32) -> f32 {
    let z = z * 0.9f32.powf(notches);
    // (Past the usual there is something to hold on to.)
    if (z - 1.0).abs() < 0.04 { 1.0 } else { z.clamp(0.45, 1.9) }
}

pub fn level(v: Vec3) -> Vec3 {
    Vec3::new(v.x, 0.0, v.z)
}

/// A limb of someone: where it is and how fast it goes.
pub fn limb(w: &World, who: Id, k: usize) -> Option<(Vec3, Vec3)> {
    w.query_ref::<(&Limb, &Transform, &Velocity)>().find(|(l, _, _)| l.of == who && l.limb == k as u32).map(|(_, t, v)| (t.pos, v.lin))
}

/// What C goes through.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Cam {
    Behind,
    Broadcast,
    Sideline,
    First,
}

impl Cam {
    pub const ALL: [Cam; 4] = [Cam::Behind, Cam::Broadcast, Cam::Sideline, Cam::First];

    pub fn next(self) -> Cam {
        Cam::ALL[(self as usize + 1) % Cam::ALL.len()]
    }

    pub fn name(self) -> &'static str {
        ["BEHIND", "BROADCAST", "SIDELINE", "FIRST PERSON"][self as usize]
    }

    /// Whether the mouse turns it.
    pub fn free(self) -> bool {
        matches!(self, Cam::Behind | Cam::First)
    }
}

/// How the view starts out: a little down.
const PITCH: f32 = -0.17;
/// So long the mouse has to rest before a view that nobody steers turns by itself (s).
const RESTS: f32 = 2.5;

impl Eye {
    pub fn new() -> Eye {
        let view = View { eye: Vec3::new(-14.0, 4.0, 0.0), target: Vec3::Y, fov_y_deg: 50.0, near: 0.12, far: FAR };
        Eye { cam: Cam::Behind, yaw: 0.0, pitch: PITCH, idle: 99.0, pivot: Vec3::ZERO, back: 4.3, lens: Lens::default(), ride: Ride::default(), at: view.eye, to: view.target, play: 0, whose: margins::NOBODY, knock: 0.0, party: 0.0, front: Vec3::X, of: Vec3::ZERO, fov: view.fov_y_deg, quiet: false, zoom: [[1.0; 2]; 4], rides: false, had: margins::NOBODY, near: None, reads: false, read: 0.0, view }
    }

    /// The person turns their view (radians, to the right and up).
    pub fn turn(&mut self, x: f32, y: f32) {
        if self.cam.free() && (x != 0.0 || y != 0.0) {
            self.yaw = around(0.0, self.yaw + x);
            self.pitch = (self.pitch + y).clamp(-1.30, 1.05);
            self.idle = 0.0;
        }
    }

    /// The wheel: nearer or further, by so many notches; what to say of it.
    pub fn zooms(&mut self, notches: f32) -> Option<String> {
        let z = &mut self.zoom[self.cam as usize][0];
        if self.cam == Cam::First {
            // (Out of a head it is how wide one sees; five degrees at a time, and no further than there is anything to it.)
            let now = crate::lens::opened(*z);
            let one = crate::lens::opened(1.0);
            let next = (((now - 5.0 * notches) / 5.0).round() * 5.0).clamp(45.0, 150.0);
            *z = next / one;
            return Some(format!("FIELD OF VIEW {next:.0}"));
        }
        *z = zoomed(*z, notches);
        Some(format!("ZOOM {:.0}%", 100.0 / *z))
    }

    pub fn swap(&mut self, cam: Cam) {
        self.cam = cam;
        self.lens.cut();
    }

    /// Out of whose head it is seen.
    pub fn inside(&self) -> Option<Id> {
        (self.cam == Cam::First && self.rides).then_some(self.whose)
    }

    /// Which way is up in its picture.
    pub fn up(&self) -> Vec3 {
        if self.inside().is_some() && self.ride.up != Vec3::ZERO { self.ride.up } else { Vec3::Y }
    }

    /// Which way the person looks, for their player to look there too; zero from the sidelines.
    pub fn looks(&self) -> [f32; 2] {
        if self.cam.free() { [self.yaw.cos(), self.yaw.sin()] } else { [0.0; 2] }
    }

    /// The person's view of the game. The mouse has it, and nothing else turns it, unless the computer plays.
    pub fn follow(&mut self, w: &World, p: &Play, dt: f32) {
        let me = Entity { index: p.human[0], generation: p.human[1] };
        let Some(a) = w.get::<Athlete>(me) else { return };
        let Some((hips, vel)) = limb(w, p.human, body::PELVIS) else { return };
        self.rides = false;
        for z in &mut self.zoom {
            z[1] += (z[0] - z[1]) * (1.0 - (-14.0 * dt).exp());
        }
        self.read += (self.reads as u32 as f32 - self.read) * (1.0 - (-7.0 * dt).exp());
        let zoom = self.zoom[self.cam as usize][1] * (1.0 + if self.cam == Cam::Behind { 0.50 } else if self.cam == Cam::First { 0.0 } else { 0.20 } * self.read);
        let fresh = self.play != p.count;
        let other = self.whose != p.human;
        (self.play, self.whose) = (p.count, p.human);
        self.idle += dt;
        let ease = |rate: f32| if fresh { 1.0 } else { 1.0 - (-rate * dt).exp() };
        let passer = passes(p) && a.job == Job::Passer as u32;
        // (Whoever is about to kick, or has just done it, needs the field too.)
        let kicks = p.kick != 0 && passer && a.slot == 0 && p.fielded == 0 && p.blocked == 0;
        let pocket = passer && a.carries != 0 || kicks;
        if fresh {
            // A new play: the way that matters to them.
            (self.yaw, self.pitch) = (if a.team == 0 { 0.0 } else { std::f32::consts::PI }, if kicks { PITCH + if p.kick == kicks::GOAL { 0.13 } else { 0.06 } } else if passer { PITCH - 0.06 } else { PITCH });
            self.lens.cut();
        }
        if p.auto != 0 && self.idle > RESTS {
            // Nobody steers: it turns to whoever has the ball, or the way they run.
            let carrier = w.query_ref::<(Entity, &Athlete)>().find(|(_, x)| x.carries != 0 && x.team != a.team).map(|(e, _)| [e.index, e.generation]);
            let to = carrier.and_then(|c| limb(w, c, body::PELVIS)).map(|c| level(c.0 - hips)).filter(|d| d.length() > 1.5);
            let on = if a.team == 0 { Vec3::X } else { Vec3::NEG_X };
            let up = w.query_ref::<(&Ball, &Transform)>().next().filter(|(b, _)| kicks::kicked(p) && b.state == THROWN && b.touched == 0).map(|(_, t)| t.pos - self.view.eye);
            let to = up.map(level).or(to);
            let way = to.unwrap_or(if a.carries != 0 && !pocket && level(vel).length() > 2.0 { on * 2.2 + level(vel).normalize() } else { on });
            self.yaw += around(self.yaw, yaw_of(way)) * ease(2.4);
            let pitch = up.map_or(PITCH, |d| (d.y / level(d).length().max(1.0)).atan().clamp(PITCH, 0.55) * 0.8);
            self.pitch += (pitch - self.pitch) * ease(2.0);
        }
        // A hit shakes it, once.
        if a.jolt > self.knock + 0.8 && settings::on(Is::Shakes) {
            self.knock = a.jolt.min(5.0) * settings::part(Is::Shakes);
        }
        self.knock *= (-7.0 * dt).exp();
        let shake = Vec3::new(0.0, (self.knock * 9.0).sin(), (self.knock * 7.0).cos()) * self.knock * 0.0035;
        let quick = (level(vel).length() / 9.0).min(1.0);
        let way = toward(self.yaw, self.pitch - if self.cam == Cam::Behind { 0.13 } else { 0.0 } * self.read);
        let live = p.phase != OVER || p.clock < 0.7;
        // Somebody has scored: from in front of them, near and a little below, until they have had their moment.
        let shows = |x: &(Entity, &Athlete)| margins::party::goes_on(x.1) && x.1.partied > 0.0;
        if let Some((e, x)) = w.query_ref::<(Entity, &Athlete)>().find(shows).filter(|_| p.phase == OVER && self.cam != Cam::First && (!self.cam.free() || self.idle > 0.6))
            && let Some((at, _)) = limb(w, [e.index, e.generation], body::PELVIS)
        {
            let ahead = Vec3::new(x.ahead[0], 0.0, x.ahead[1]);
            let cut = self.party == 0.0;
            self.party += dt;
            if cut {
                (self.front, self.of) = (ahead, level(at));
            }
            let u = 1.0 - (-1.8 * dt).exp();
            self.front = (self.front + (ahead - self.front) * u).normalize_or(ahead);
            self.of += (level(at) - self.of) * (1.0 - (-5.0 * dt).exp());
            let way = glam::Quat::from_rotation_y(0.42 - 0.10 * self.party) * self.front;
            // (Below the middle: what it was stands across the upper half.)
            // (Once that has gone, in the middle again; and of whoever runs about with it more from above, over the
            // heads of those who run after them.)
            let far = margins::party::roams(x.party) as u32 as f32;
            let low = ((self.party - 3.0) / 0.8).clamp(0.0, 1.0);
            let to = self.of + Vec3::Y * (2.18 - 0.90 * low * low * (3.0 - 2.0 * low));
            self.view = View { eye: to + way * (6.1 + 1.7 * far - 0.18 * self.party) + Vec3::Y * (2.9 * far - 1.05 + 0.5 * low), target: to, fov_y_deg: 44.0, ..self.view };
            (self.at, self.back, self.to) = (level(hips), 4.3, to);
            return;
        }
        if self.party > 0.0 {
            self.party = 0.0;
            self.lens.cut();
        }
        if let Some(e) = w.query_ref::<(Entity, &Athlete)>().find(|x| x.1.carries != 0).filter(|_| p.phase == margins::play::LIVE || p.phase == OVER && p.clock < 0.2) {
            self.had = [e.0.index, e.0.generation];
        }
        if let Some(v) = (!self.reads).then(|| self.aside(w, p, dt)).flatten() {
            self.view = v;
            (self.at, self.back, self.to) = (level(hips), 4.3, v.target);
            return;
        }
        let seen = match self.cam {
            Cam::Broadcast => self.lens.broadcast(w, p.human, live, dt),
            Cam::Sideline => self.lens.sideline(w, p.human, live, dt),
            // (Where the head looks, that is where one looks: the mouse says where it is to look.)
            Cam::First => {
                if fresh {
                    self.ride.cut();
                }
                crate::lens::opens(zoom);
                // (Nobody steers: then only the head says it, up and down as well.)
                let v = self.ride.see(w, p.human, [0.0, if p.auto != 0 { 0.0 } else { self.pitch }], widest(), dt);
                self.rides = v.is_some();
                v
            }
            Cam::Behind => None,
        };
        if let Some(v) = seen {
            let shake = if self.cam == Cam::First { shake * 0.5 } else { shake };
            self.view = View { eye: v.eye + shake * 0.6, target: v.target + shake * 0.3, fov_y_deg: v.fov_y_deg * if self.cam == Cam::First { 1.0 } else { zoom }, ..v };
            (self.at, self.back) = (level(hips), 4.3);
            return;
        }
        // Over the shoulder; further back and up for a passer, who has a field to read.
        let (back, up, wide) = if pocket { if p.drill == MATCH { (6.4, 2.85, 62.0) } else { (6.0, 2.35, 60.0) } } else { (4.2, 1.72, 54.0) };
        let (back, wide) = (back * settings::part(Is::Back), wide * settings::part(Is::Wide));
        self.at += (level(hips) - self.at) * if fresh { 1.0 } else { 1.0 - (-18.0 * dt).exp() };
        // (Not left behind: somebody else of theirs is at once, a runner within a step.)
        if self.at.distance(level(hips)) > if other { 0.0 } else { 1.2 } {
            self.at = level(hips) + if other { Vec3::ZERO } else { (self.at - level(hips)).normalize() * 1.2 };
        }
        self.back += (back + 0.5 * quick - self.back) * ease(3.0);
        self.pivot.y += (up - self.pivot.y) * ease(3.5);
        self.fov += (wide + 6.0 * quick - self.fov) * ease(4.0);
        // (Over the right shoulder: nobody sees through their own player.)
        let aside = Vec3::new(-self.yaw.sin(), 0.0, self.yaw.cos()) * if pocket { 0.70 } else { 0.42 };
        // (Far back it comes up a little, too: over the heads of those between.)
        let v = behind(self.at + aside + Vec3::Y * (self.pivot.y + 0.9 * (zoom - 1.0).max(0.0) + 2.6 * self.read), way, self.back * zoom, self.fov);
        self.view = View { eye: v.eye + shake, target: v.target + shake * 0.5, ..v };
        self.to = self.view.target;
    }

    /// Whether it looks at somebody just now, not at the game.
    pub fn aims(&self) -> bool {
        self.near.is_some() || self.party > 0.0
    }

    /// Between two plays: whoever it was about, then whoever stopped them, and those who talk about the next one.
    fn aside(&mut self, w: &World, p: &Play, dt: f32) -> Option<View> {
        const EACH: f32 = 3.9;
        let on = !self.cam.free() && p.drill == MATCH && p.over == 0 && match p.phase {
            OVER => self.quiet && p.clock > 2.4,
            margins::play::SET => margins::pace::huddles(p) && p.clock > 0.8,
            _ => false,
        };
        if !on {
            if self.near.take().is_some() {
                self.lens.cut();
            }
            return None;
        }
        let n = 10 * p.count + 5 * (p.phase == margins::play::SET) as u32 + ((p.clock / EACH) as u32).min(4);
        if self.near.is_none_or(|x| x.0 != n) {
            let at = |i: Id| limb(w, i, body::CHEST).map(|x| x.0);
            let id = |e: Entity| [e.index, e.generation];
            let slot = |s: u32| w.query_ref::<(Entity, &Athlete)>().find(|x| x.1.slot == s).map(|x| id(x.0));
            let k = n % 5;
            let who = if p.phase == OVER {
                // (The nearest of the others is as good as the one who did it.)
                let one = at(self.had)?;
                if k % 2 == 0 { Some(self.had) } else {
                    let team = w.get::<Athlete>(Entity { index: self.had[0], generation: self.had[1] })?.team;
                    w.query_ref::<(Entity, &Athlete)>().filter(|x| x.1.team != team).filter_map(|x| at(id(x.0)).map(|c| (id(x.0), c.distance(one)))).min_by(|a, b| a.1.total_cmp(&b.1)).map(|x| x.0)
                }
            } else {
                slot([0, margins::seven::BACKER, 1, margins::seven::DEEP, 0][k as usize])
            }?;
            let (_, yaw) = crate::replay::faces(w, who)?;
            // From in front of them, on the side where nobody is in the way.
            let me = at(who)?;
            let clear = |out: Vec3| w.query_ref::<(Entity, &Athlete)>().filter(|x| id(x.0) != who).filter_map(|x| at(id(x.0))).map(|c| { let d = level(c - me); let along = d.dot(out); if (0.0..5.4).contains(&along) { (0.9 - (d - out * along).length()).max(0.0) } else { 0.0 } }).sum::<f32>();
            let out = [0.5f32, -0.5, 0.0, 1.1, -1.1].map(|a| toward(yaw + a, 0.0)).into_iter().min_by(|a, b| clear(*a).total_cmp(&clear(*b)))?;
            self.near = Some((n, who, out));
            self.lens.cut();
        }
        let (_, who, out) = self.near?;
        let to = limb(w, who, body::CHEST)?.0 + Vec3::Y * 0.12;
        let u = p.clock % EACH;
        Some(self.lens.close(to, glam::Quat::from_rotation_y(0.10 - 0.05 * u) * out * (4.9 - 0.12 * u) + Vec3::Y * 0.75, dt))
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
        // (Or a referee: 50 and up.)
        if let Some(r) = on.and_then(|s| s.checked_sub(50)).and_then(|k| w.query_ref::<&margins::refs::Crew>().next()?.refs.get(k as usize)) {
            let to = Vec3::new(r.at[0], 0.95, r.at[1]);
            (self.view.eye, self.view.target, self.view.fov_y_deg) = (to + Vec3::new(1.2, 0.35, 4.2), to, 42.0);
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
        let m = Mat4::perspective_rh(v.fov_y_deg.to_radians(), w / h, v.near, v.far) * Mat4::look_at_rh(v.eye, v.target, self.up());
        let c = m * p.extend(1.0);
        (c.w > 0.1).then(|| [(0.5 + 0.5 * c.x / c.w) * w, (0.5 - 0.5 * c.y / c.w) * h])
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The mouse turns the view and nothing else does, as long as a person plays.
    #[test]
    fn the_view_stays_where_it_is_left() {
        let mut app = crate::alone(5, margins::play::OPEN_FIELD, [0; 2], margins::stage::FIRST).unwrap();
        let (e, p) = crate::game(&app);
        app.world.insert(e, Play { auto: 0, ..p });
        let mut eye = Eye::new();
        let dt = 1.0 / 60.0;
        let mut left = None;
        for n in 0..240 {
            app.frame(app.cfg.frame_ns);
            let p = crate::game(&app).1;
            eye.follow(&app.world, &p, dt);
            if n == 60 {
                eye.turn(0.9, -0.1);
                left = Some((eye.yaw, eye.pitch, p.count));
            }
            if let Some((yaw, pitch, count)) = left && count == p.count {
                assert_eq!((eye.yaw, eye.pitch), (yaw, pitch));
                let me = limb(&app.world, p.human, body::PELVIS).unwrap().0;
                assert!(level(eye.view.eye - me).length() < 7.0, "{n}: left behind");
            }
        }
        // The stick goes where the view looks.
        let f = eye.on_field(0.0, 1.0);
        let l = eye.looks();
        assert!((f[0] * l[0] + f[1] * l[1]) > 0.999, "{f:?} {l:?}");
        for cam in [Cam::Broadcast, Cam::Sideline, Cam::First, Cam::Behind] {
            assert_eq!(eye.cam.next(), cam);
            eye.swap(cam);
            let p = crate::game(&app).1;
            eye.follow(&app.world, &p, dt);
            let v = eye.view;
            assert!(v.eye.is_finite() && v.target.is_finite() && v.eye.y > 0.05);
            assert_eq!(eye.looks() == [0.0; 2], !cam.free());
            // (Whoever is played is in front of it, or it is in them.)
            let me = limb(&app.world, p.human, body::PELVIS).unwrap().0;
            assert!(cam == Cam::First || (me - v.eye).dot(v.target - v.eye) > 0.0, "{cam:?}");
        }
    }

    /// Out of the head of somebody the computer plays one looks where that head looks, up and down as well, whatever the
    /// mouse did before; and the wheel opens it further.
    #[test]
    fn the_head_says_where_it_looks() {
        let mut app = crate::alone(5, MATCH, [0; 2], margins::stage::FIRST).unwrap();
        let dt = 1.0 / 60.0;
        let (e, _) = crate::game(&app);
        app.world.get_mut::<Play>(e).unwrap().auto = 1;
        let mut eye = Eye::new();
        eye.swap(Cam::First);
        let mut off = Vec::new();
        for n in 0..400 {
            app.frame(app.cfg.frame_ns);
            let p = crate::game(&app).1;
            eye.follow(&app.world, &p, dt);
            eye.pitch = 0.9;
            if n > 30 && p.clock > 0.5 {
                let i = app.world.query_ref::<(&russet_core::doll::Limb, &Transform)>().find(|(l, _)| l.of == p.human && l.limb == body::HEAD as u32).map(|x| x.1.rot * Vec3::X).unwrap();
                off.push((eye.view.target - eye.view.eye).normalize().y - i.y);
            }
        }
        // (A head that is knocked about is followed a moment later.)
        let mean = off.iter().sum::<f32>() / off.len() as f32;
        let far = off.iter().filter(|x| x.abs() > 0.12).count();
        assert!(off.len() > 100 && mean.abs() < 0.04 && far * 6 < off.len(), "{mean} {far} {}", off.len());
        let was = eye.view.fov_y_deg;
        assert_eq!(eye.zooms(-2.0), Some("FIELD OF VIEW 130".into()));
        for _ in 0..60 {
            app.frame(app.cfg.frame_ns);
            let p = crate::game(&app).1;
            eye.follow(&app.world, &p, dt);
        }
        assert!(eye.view.fov_y_deg > was + 8.0, "{was} {}", eye.view.fov_y_deg);
        assert_eq!(eye.zooms(-20.0), Some("FIELD OF VIEW 150".into()));
        assert_eq!(eye.zooms(90.0), Some("FIELD OF VIEW 45".into()));
        crate::lens::opens(1.0);
    }
}
