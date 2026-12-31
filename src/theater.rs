//! The last play as a theater: a camera that flies wherever somebody wants it, time that goes on, back, slowly or not at
//! all, and things to hold on to: whoever flies up to a robot or the ball is hooked to it, and can ride along behind it,
//! round it or in its head.

use crate::eye::level;
use crate::lens::{Lens, Ride, around, ball, behind, toward, yaw_of};
use crate::kit::{BONE, C, Face, INK, LIT, LINE, Out, PANEL, PLATE, Watch, barcode, center, chevron, comes, corners, decode, does, does_wide, fine, mid, on, plate, plus, rect, ruler, see, wide};
use crate::pads::Fly;
use crate::replay::{Replay, faces};
use crate::ui::club_of;
use glam::{Mat4, Vec3};
use margins::play::Play;
use margins::{Athlete, Id};
use russet_core::components::Name;
use russet_ecs::{Entity, World};
use russet_render::View;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Thing {
    Robot(Id),
    Ball,
}

/// From where it is seen. The first three are for a camera on its own, the others for one that is hooked.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Seat {
    Free,
    Broadcast,
    Sideline,
    /// Still flying, but it goes along.
    Along,
    Orbit,
    First,
    Third,
}

impl Seat {
    pub fn name(self) -> &'static str {
        ["FREE CAMERA", "BROADCAST", "SIDELINE", "FLYING ALONG", "ORBIT", "FIRST PERSON", "THIRD PERSON"][self as usize]
    }
}

/// How fast it flies (m/s), and how fast the play goes.
const SPEEDS: [f32; 7] = [0.7, 1.5, 3.0, 6.0, 12.0, 24.0, 45.0];
const PACES: [f32; 6] = [0.05, 0.1, 0.25, 0.5, 1.0, 2.0];
/// So near it hooks on by itself: to a robot's chest, and to the ball (m); and so far off it has to go before it may again.
const HOOK: [f32; 2] = [1.25, 0.65];
const FREE: f32 = 2.6;

/// Something to press with the mouse.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Press {
    Line,
    Pause,
    Slower,
    Faster,
    View,
    Done,
}

pub struct Theater {
    at: Vec3,
    yaw: f32,
    pitch: f32,
    fov: f32,
    speed: usize,
    pace: usize,
    pub playing: bool,
    pub seat: Seat,
    pub hook: Option<Thing>,
    /// What it was just let go of.
    barred: Option<Thing>,
    /// Where it flies beside what it is hooked to, and how far it orbits.
    off: Vec3,
    far: f32,
    /// How what it is hooked to faces, and how it moves (the ball faces the way it flies).
    faces: f32,
    was: Vec3,
    lens: Lens,
    ride: Ride,
    /// The mouse is an arrow on the screen, not the camera's.
    pub cursor: bool,
    /// The timeline is held.
    drags: bool,
    places: Vec<([f32; 4], Press)>,
    /// Since it opened, since something was changed, and what.
    clock: f32,
    told: (f32, String),
    watch: Watch,
    pub bare: bool,
    pub view: View,
}

fn place(w: &World, t: Thing) -> Option<Vec3> {
    match t {
        Thing::Robot(i) => faces(w, i).map(|x| x.0),
        Thing::Ball => ball(w),
    }
}

impl Theater {
    /// From where the replay was just seen.
    pub fn new(v: &View) -> Theater {
        let d = (v.target - v.eye).normalize_or(Vec3::X);
        Theater {
            at: v.eye, yaw: yaw_of(d), pitch: d.y.clamp(-1.0, 1.0).asin(), fov: 55.0, speed: 3, pace: 4, playing: true, seat: Seat::Free, hook: None, barred: None, off: Vec3::ZERO, far: 4.5,
            faces: 0.0, was: Vec3::ZERO, lens: Lens::default(), ride: Ride::default(), cursor: false, drags: false, places: Vec::new(), clock: 0.0, told: (9.0, String::new()), watch: Watch::default(), bare: false, view: *v,
        }
    }

    fn tell(&mut self, s: impl Into<String>) {
        self.told = (0.0, s.into());
    }

    /// Everything there is to hook on to.
    fn things(w: &World) -> Vec<(Thing, Vec3)> {
        let mut all: Vec<(Thing, Vec3)> = w.query_ref::<(Entity, &Athlete)>().filter_map(|(e, _)| { let t = Thing::Robot([e.index, e.generation]); place(w, t).map(|p| (t, p)) }).collect();
        all.extend(ball(w).map(|p| (Thing::Ball, p)));
        all
    }

    fn take(&mut self, w: &World, t: Thing) {
        let Some(p) = place(w, t) else { return };
        // (What it flew beside stays beside it, and near enough.)
        let off = self.view.eye - p;
        self.off = if off.length() > 6.0 { off.normalize() * 3.0 } else { off };
        self.off.y = self.off.y.max(-12.0 - p.y);
        (self.hook, self.seat, self.barred, self.was) = (Some(t), Seat::Along, None, p);
        self.faces = match t {
            Thing::Robot(i) => faces(w, i).map_or(self.yaw, |x| x.1),
            Thing::Ball => self.yaw,
        };
        let d = (p - (p + self.off)).normalize_or(Vec3::X);
        if off.length() > 6.0 {
            (self.yaw, self.pitch) = (yaw_of(d), d.y.asin());
        }
        self.tell("HOOKED ON");
    }

    fn drop(&mut self) {
        let d = (self.view.target - self.view.eye).normalize_or(Vec3::X);
        (self.at, self.yaw, self.pitch) = (self.view.eye, yaw_of(d), d.y.clamp(-1.0, 1.0).asin());
        (self.barred, self.hook, self.seat) = (self.hook.take(), None, Seat::Free);
        self.tell("LET GO");
    }

    fn swap(&mut self) {
        let robot = matches!(self.hook, Some(Thing::Robot(_)));
        let next = match self.seat {
            Seat::Free => Seat::Broadcast,
            Seat::Broadcast => Seat::Sideline,
            Seat::Sideline => Seat::Free,
            Seat::Along => Seat::Orbit,
            Seat::Orbit if robot => Seat::First,
            Seat::Orbit | Seat::First => Seat::Third,
            Seat::Third => Seat::Along,
        };
        let d = (self.view.target - self.view.eye).normalize_or(Vec3::X);
        match next {
            Seat::Free => (self.at, self.yaw, self.pitch) = (self.view.eye, yaw_of(d), d.y.clamp(-1.0, 1.0).asin()),
            Seat::Orbit => (self.yaw, self.pitch) = (yaw_of(d), d.y.clamp(-0.9, 0.9).asin()),
            // (These look the way it faces; the mouse looks round from there.)
            Seat::First => (self.yaw, self.pitch) = (0.0, 0.0),
            Seat::Third => (self.yaw, self.pitch) = (0.0, -0.17),
            Seat::Along => {
                self.off = self.view.eye - self.was;
                (self.yaw, self.pitch) = (yaw_of(d), d.y.clamp(-1.0, 1.0).asin());
            }
            _ => self.lens.cut(),
        }
        self.seat = next;
        self.tell(next.name());
    }

    /// Time, by the hands: what the replay's clock does this frame. True: it is left.
    pub fn time(&mut self, r: &mut Replay, f: &Fly, dt: f32) -> bool {
        self.clock += dt;
        self.told.0 += dt;
        if f.pause {
            // (At the end it starts again.)
            if r.at() >= r.to - 0.02 {
                r.seek(r.from);
                self.playing = true;
            } else {
                self.playing = !self.playing;
            }
        }
        if f.start {
            r.seek(r.from);
        }
        if f.pace != 0 {
            self.pace = (self.pace as i32 + f.pace).clamp(0, PACES.len() as i32 - 1) as usize;
            self.tell(format!("PLAY {}%", (PACES[self.pace] * 100.0).round()));
        }
        if f.step != 0 {
            self.playing = false;
            r.seek(r.at() + f.step as f32 / 60.0);
        }
        if f.scrub != 0.0 {
            r.seek(r.at() + f.scrub * dt * if f.fast { 5.0 } else { 1.8 });
        } else if self.playing && !self.drags {
            r.seek(r.at() + dt * PACES[self.pace]);
            if r.at() >= r.to {
                self.playing = false;
            }
        }
        f.leave
    }

    /// The camera, after the moment has been laid over the world. `mouse`: how far it turned (radians).
    pub fn fly(&mut self, w: &World, r: &Replay, f: &Fly, mouse: [f32; 2], dt: f32) -> View {
        if f.speed != 0 {
            self.speed = (self.speed as i32 + f.speed).clamp(0, SPEEDS.len() as i32 - 1) as usize;
            self.tell(format!("CAMERA SPEED {}", self.speed + 1));
        }
        if f.cursor {
            self.cursor = !self.cursor;
        }
        if f.drop && self.hook.is_some() {
            self.drop();
        }
        if f.view {
            self.swap();
        }
        if f.hook && !self.cursor && self.hook.is_none() && self.seat == Seat::Free {
            // Whatever is in the middle of the picture.
            let (eye, d) = (self.view.eye, toward(self.yaw, self.pitch));
            let aimed = Theater::things(w).into_iter().map(|(t, p)| (t, (p - eye).length(), (p - eye - d * (p - eye).dot(d)).length(), (p - eye).dot(d))).filter(|x| x.3 > 0.0 && x.2 < 0.45 + 0.045 * x.1).min_by(|a, b| (a.2 + 0.03 * a.1).total_cmp(&(b.2 + 0.03 * b.1)));
            if let Some(x) = aimed {
                self.take(w, x.0);
            }
        }
        let turn = [mouse[0] + f.turn[0] * 2.6 * dt, mouse[1] + f.turn[1] * 1.8 * dt];
        self.yaw = around(0.0, self.yaw + turn[0]);
        self.pitch = (self.pitch + turn[1]).clamp(-1.54, 1.54);
        let look = toward(self.yaw, self.pitch);
        let speed = SPEEDS[self.speed] * if f.fast { 2.5 } else { 1.0 };
        let right = Vec3::new(-look.z, 0.0, look.x).normalize_or(Vec3::Z);
        let goes = (right * f.go[0] + Vec3::Y * f.go[1] + look * f.go[2]) * speed * dt;
        let ease = |rate: f32| 1.0 - (-rate * dt).exp();
        if let Some(t) = self.hook && let Some(p) = place(w, t) {
            let faced = match t {
                Thing::Robot(i) => faces(w, i).map(|x| x.1),
                Thing::Ball => Some(level(p - self.was)).filter(|d| d.length() > 0.02).map(yaw_of),
            };
            if let Some(y) = faced {
                self.faces += around(self.faces, y) * ease(if self.seat == Seat::First { 14.0 } else { 4.5 });
            }
            self.was = p;
            let there = toward(self.faces + self.yaw, self.pitch);
            self.view = match (self.seat, t) {
                (Seat::Orbit, _) => {
                    self.far = (self.far - f.go[2] * speed * 0.6 * dt).clamp(if t == Thing::Ball { 0.7 } else { 1.4 }, 40.0);
                    self.yaw = around(0.0, self.yaw + f.go[0] * dt * 1.6);
                    behind(Vec3::new(p.x, p.y.max(0.35), p.z), look, self.far, 48.0)
                }
                (Seat::Third, Thing::Robot(_)) => {
                    self.far = (self.far - f.go[2] * speed * 0.6 * dt).clamp(1.4, 40.0);
                    behind(Vec3::new(p.x, p.y.max(0.6) + 0.42, p.z), there, self.far, 54.0)
                }
                (Seat::Third, _) => {
                    self.far = (self.far - f.go[2] * speed * 0.6 * dt).clamp(0.7, 40.0);
                    behind(p + Vec3::Y * 0.16, there, self.far, 54.0)
                }
                (Seat::First, Thing::Robot(i)) => self.ride.see(w, i, [self.yaw, self.pitch], crate::lens::widest(), dt).unwrap_or(self.view),
                _ => {
                    self.off += goes;
                    self.off.y = self.off.y.max(-12.0 - p.y);
                    let eye = p + self.off;
                    View { eye, target: eye + look, fov_y_deg: self.fov, near: 0.08, far: crate::lens::FAR }
                }
            };
            return self.view;
        }
        self.hook = None;
        let seen = match self.seat {
            Seat::Broadcast => self.lens.broadcast(w, r.who, true, dt),
            Seat::Sideline => self.lens.sideline(w, r.who, true, dt),
            _ => None,
        };
        self.view = seen.unwrap_or_else(|| {
            self.at += goes;
            self.at = Vec3::new(self.at.x.clamp(-90.0, 90.0), self.at.y.clamp(-12.0, 70.0), self.at.z.clamp(-70.0, 70.0));
            View { eye: self.at, target: self.at + look, fov_y_deg: self.fov, near: 0.08, far: crate::lens::FAR }
        });
        if self.seat == Seat::Free {
            let near = Theater::things(w);
            if let Some(t) = self.barred && near.iter().any(|x| x.0 == t && x.1.distance(self.at) > FREE) {
                self.barred = None;
            }
            // Flown up to: it holds on. (The ball first where somebody carries it: it is the smaller one.)
            let hooks = near.into_iter().filter(|x| Some(x.0) != self.barred).map(|(t, p)| (t, p.distance(self.at) / HOOK[(t == Thing::Ball) as usize])).filter(|x| x.1 < 1.0).min_by(|a, b| a.1.total_cmp(&b.1));
            if let Some(x) = hooks && goes != Vec3::ZERO {
                self.take(w, x.0);
            }
        }
        self.view
    }

    /// The left button of the mouse on what is on the screen; and as long as it is down, the timeline follows it.
    pub fn press(&mut self, r: &mut Replay, at: Option<[f32; 2]>, down: bool) -> bool {
        self.drags &= down;
        let (Some(m), true) = (at, down && self.cursor) else { return false };
        let hit = self.places.iter().find(|(r, _)| (r[0]..r[0] + r[2]).contains(&m[0]) && (r[1]..r[1] + r[3]).contains(&m[1])).map(|x| x.1);
        match hit {
            Some(Press::Line) => self.drags = true,
            Some(Press::Pause) => drop(self.time(r, &Fly { pause: true, ..Fly::default() }, 0.0)),
            Some(Press::Slower) => drop(self.time(r, &Fly { pace: -1, ..Fly::default() }, 0.0)),
            Some(Press::Faster) => drop(self.time(r, &Fly { pace: 1, ..Fly::default() }, 0.0)),
            Some(Press::View) => self.swap(),
            Some(Press::Done) => return true,
            None => {}
        }
        false
    }

    pub fn drag(&mut self, r: &mut Replay, at: Option<[f32; 2]>) {
        if self.drags && let Some(m) = at && let Some((b, _)) = self.places.iter().find(|x| x.1 == Press::Line) {
            r.seek(r.from + ((m[0] - b[0]) / b[2]).clamp(0.0, 1.0) * (r.to - r.from));
        }
    }

    /// Whether the mouse is on something.
    pub fn over(&self, at: Option<[f32; 2]>) -> bool {
        self.cursor && at.is_some_and(|m| self.places.iter().any(|(r, _)| (r[0]..r[0] + r[2]).contains(&m[0]) && (r[1]..r[1] + r[3]).contains(&m[1])))
    }

    /// Which way is up in its picture.
    pub fn up(&self) -> Vec3 {
        if self.inside().is_some() && self.ride.up != Vec3::ZERO { self.ride.up } else { Vec3::Y }
    }

    /// The wheel: a longer or a wider lens.
    pub fn zooms(&mut self, notches: f32) {
        self.fov = (self.fov * 0.9f32.powf(notches)).clamp(12.0, 95.0);
    }

    /// Out of whose head it is seen.
    pub fn inside(&self) -> Option<Id> {
        match self.hook {
            Some(Thing::Robot(i)) if self.seat == Seat::First => Some(i),
            _ => None,
        }
    }

    fn name(w: &World, p: &Play, t: Thing) -> (String, C) {
        let Thing::Robot(i) = t else { return ("BALL".into(), LIT) };
        let e = Entity { index: i[0], generation: i[1] };
        let team = w.get::<Athlete>(e).map_or(0, |a| a.team);
        let (club, color) = club_of(p, if team == 0 { p.club } else { 1 - p.club.min(1) });
        let number = w.get::<Name>(e).and_then(|n| n.0.rsplit('_').next().map(str::to_string)).unwrap_or_default();
        (format!("{club} {number}"), color)
    }

    pub fn draw(&mut self, w: &World, p: &Play, r: &Replay, size: (f32, f32), keys: bool) -> Out {
        let mut out = Vec::new();
        self.places.clear();
        self.watch.step(1.0 / 60.0);
        if self.bare {
            return out;
        }
        let k = crate::ui::scale(size);
        let since = self.clock;
        let v = &self.view;
        let m = Mat4::perspective_rh(v.fov_y_deg.to_radians(), size.0 / size.1, v.near, v.far) * Mat4::look_at_rh(v.eye, v.target, Vec3::Y);
        let seen = |q: Vec3| { let c = m * q.extend(1.0); (c.w > 0.1).then(|| [(0.5 + 0.5 * c.x / c.w) * size.0, (0.5 - 0.5 * c.y / c.w) * size.1]) };
        // Whatever is near enough to fly up to gets corners, closing as it comes nearer.
        if self.seat == Seat::Free {
            for (t, q) in Theater::things(w) {
                let far = q.distance(v.eye);
                if far < 9.0 && Some(t) != self.barred && let Some(c) = seen(q) {
                    let near = 1.0 - ((far - 1.2) / 7.8).clamp(0.0, 1.0);
                    let d = (if t == Thing::Ball { 26.0 } else { 40.0 } + 56.0 * (1.0 - near)) * k;
                    corners(&mut out, c[0] - d * 0.5, c[1] - d * 0.5, d, d, d * 0.26, 2.4 * k, see(if t == Thing::Ball { LIT } else { BONE }, 0.9 * near));
                }
            }
            if !self.cursor {
                plus(&mut out, size.0 * 0.5, size.1 * 0.5, 9.0 * k, fine(k), see(BONE, 0.9));
            }
        }
        // Above: that this is the theater, what is looked through, and what it holds on to.
        let (h, y) = (50.0 * k, 28.0 * k);
        let cy = y + h * 0.5;
        let mut x = 28.0 * k;
        let (title, bold) = (Face::Wide.at(16.0 * k), Face::Bold.at(14.0 * k));
        let long = wide(title, "THEATER") + 150.0 * k;
        let from = out.len();
        rect(&mut out, x, y, long, h, see(LIT, 1.0));
        mid(&mut out, title, "THEATER", x + 22.0 * k, cy, see(INK, 1.0));
        barcode(&mut out, x + long - 108.0 * k, cy - 10.0 * k, 88.0 * k, 20.0 * k, p.count + 9, see(INK, 1.0));
        comes(&mut out, from, [x, y, long, h], since, 9.0, k, BONE);
        x += long + 4.0 * k;
        let name = self.seat.name();
        let key = if keys { "C" } else { "X" };
        let long = 34.0 * k + 40.0 * k + wide(bold, name) + 14.0 * k;
        let turned = self.watch.since("seat", self.seat as u64).min(since - 0.08);
        let from = out.len();
        plate(&mut out, x, y, long, h, k, 1.0);
        crate::kit::key(&mut out, key, x + 14.0 * k, cy, 30.0 * k, see(LIT, 1.0));
        mid(&mut out, bold, name, x + 62.0 * k, cy, see(BONE, 1.0));
        comes(&mut out, from, [x, y, long, h], turned, 9.0, k, LIT);
        self.places.push(([x, y, long, h], Press::View));
        x += long + 4.0 * k;
        let held = self.watch.since("hook", self.hook.map_or(0, |t| if let Thing::Robot(i) = t { 2 + i[0] as u64 } else { 1 }));
        if let Some(t) = self.hook {
            let (name, color) = Theater::name(w, p, t);
            let long = wide(title, &name) + 44.0 * k;
            let from = out.len();
            rect(&mut out, x, y, long, h, see(color, 1.0));
            mid(&mut out, title, &name, x + 22.0 * k, cy, see(on(color), 1.0));
            comes(&mut out, from, [x, y, long, h], held, 9.0, k, LIT);
        }
        // What was just changed, for a moment.
        let stays = 1.4 - self.told.0;
        if stays > 0.0 && !self.told.1.is_empty() {
            let long = wide(bold, &self.told.1) + 70.0 * k;
            let (bx, by) = ((size.0 - long) * 0.5, size.1 - 262.0 * k);
            let from = out.len();
            plate(&mut out, bx, by, long, h, k, 1.0);
            rect(&mut out, bx, by, 6.0 * k, h, see(LIT, 1.0));
            center(&mut out, bold, &decode(&self.told.1, self.told.0 - 0.1), bx + long * 0.5, by + h * 0.5, see(BONE, 1.0));
            comes(&mut out, from, [bx, by, long, h], self.told.0, stays, k, LIT);
        }
        // Below: the play from its first moment to its last, with what happened when.
        let (px, pw, ph) = (28.0 * k, size.0 - 56.0 * k, 108.0 * k);
        let py = size.1 - ph - 66.0 * k;
        let from = out.len();
        plate(&mut out, px, py, pw, ph, k, 1.0);
        let mid_ = py + 70.0 * k;
        // Play or pause.
        let b = [px, py, 84.0 * k, ph];
        rect(&mut out, b[0], b[1], b[2], b[3], see(LIT, 1.0));
        let c = [b[0] + b[2] * 0.5, py + ph * 0.5];
        if self.playing {
            for d in [-11.0, 3.0] {
                rect(&mut out, c[0] + d * k, c[1] - 14.0 * k, 8.0 * k, 28.0 * k, see(INK, 1.0));
            }
        } else {
            let n = 7;
            for j in 0..n {
                let u = 1.0 - (j as f32 / (n - 1) as f32 * 2.0 - 1.0).abs();
                rect(&mut out, c[0] - 11.0 * k, c[1] + (j as f32 - n as f32 * 0.5) * 4.0 * k, (6.0 + 20.0 * u) * k, 4.0 * k, see(INK, 1.0));
            }
        }
        self.places.push((b, Press::Pause));
        // How fast it goes, with a way to change it.
        let word = format!("{}%", (PACES[self.pace] * 100.0).round());
        let (one, room) = (44.0 * k, 84.0 * k);
        let start = px + pw - 2.0 * one - room - 18.0 * k;
        for (way, at, does) in [(-1.0, start, Press::Slower), (1.0, start + one + room, Press::Faster)] {
            let (bx, by) = (at, mid_ - 20.0 * k);
            rect(&mut out, bx, by, one, 40.0 * k, see(LINE, 1.0));
            chevron(&mut out, bx + one * 0.5, mid_, 22.0 * k, way, see(BONE, 1.0));
            self.places.push(([bx, by, one, 40.0 * k], does));
        }
        center(&mut out, Face::Big.at(24.0 * k), &word, start + one + room * 0.5, mid_, see(BONE, 1.0));
        center(&mut out, Face::Mono.at(10.0 * k), "SPEED", start + one + room * 0.5, py + 22.0 * k, see(BONE, 0.6));
        // The clock of the play, and the line.
        let time = format!("{:.1}", (r.at() - r.from).max(0.0));
        mid(&mut out, Face::Big.at(30.0 * k), &time, px + 106.0 * k, mid_, see(LIT, 1.0));
        mid(&mut out, Face::Mono.at(10.0 * k), "SECONDS", px + 106.0 * k, py + 22.0 * k, see(BONE, 0.6));
        let (a, z) = (px + 206.0 * k, start - 34.0 * k);
        let long = (z - a).max(10.0);
        let at = |t: f32| a + long * ((t - r.from) / (r.to - r.from).max(0.1)).clamp(0.0, 1.0);
        let now = at(r.at());
        ruler(&mut out, a, mid_ - 11.0 * k, long, 22.0 * k, 60, fine(k), see(BONE, 0.38));
        rect(&mut out, a, mid_ - 3.0 * k, now - a, 6.0 * k, see(LIT, 1.0));
        let mut last = f32::MIN;
        for q in &r.marks {
            let x = at(q.t);
            rect(&mut out, x - 1.5 * k, mid_ - 16.0 * k, 3.0 * k, 32.0 * k, see(BONE, 1.0));
            // (Words that would run into each other are left out.)
            let small = Face::Bold.at(11.0 * k);
            let half = wide(small, q.what.name()) * 0.5 + 8.0 * k;
            if x - half > last + 6.0 * k {
                let own = (r.at() - q.t).abs() < 0.25;
                if own {
                    rect(&mut out, x - half, py + 12.0 * k, half * 2.0, 22.0 * k, see(LIT, 1.0));
                }
                center(&mut out, small, q.what.name(), x, py + 23.0 * k, see(if own { INK } else { BONE }, if own { 1.0 } else { 0.75 }));
                last = x + half;
            }
        }
        rect(&mut out, now - 7.0 * k, mid_ - 18.0 * k, 14.0 * k, 36.0 * k, see(INK, 1.0));
        rect(&mut out, now - 4.0 * k, mid_ - 18.0 * k, 8.0 * k, 36.0 * k, see(LIT, 1.0));
        self.places.push(([a, mid_ - 24.0 * k, long, 48.0 * k], Press::Line));
        comes(&mut out, from, [px, py, pw, ph], since - 0.10, 9.0, k, LIT);
        // What the keys do here.
        let hooked = self.hook.is_some();
        let along = self.seat == Seat::Along;
        let list: Vec<(&str, &str)> = match (keys, hooked) {
            (true, false) => vec![("WASD Q E", "FLY"), ("1 2", "SPEED"), ("CLICK", "HOOK ON"), ("C", "VIEW"), ("SPACE", "PAUSE"), ("ARROWS", "TIME"), ("TAB", "MOUSE"), ("H", "HIDE"), ("V", "DONE")],
            (true, true) => vec![("C", "VIEW"), ("RIGHT CLICK", "LET GO"), (if along { "WASD Q E" } else { "W S" }, if along { "FLY" } else { "NEAR, FAR" }), ("SPACE", "PAUSE"), ("ARROWS", "TIME"), ("TAB", "MOUSE"), ("H", "HIDE"), ("V", "DONE")],
            (false, false) => vec![("LS LT RT", "FLY"), ("PAD UP DOWN", "SPEED"), ("X", "VIEW"), ("A", "PAUSE"), ("LB RB", "TIME"), ("PAD LEFT RIGHT", "SLOW MOTION"), ("Y", "DONE")],
            (false, true) => vec![("X", "VIEW"), ("B", "LET GO"), ("LS", "MOVE"), ("A", "PAUSE"), ("LB RB", "TIME"), ("PAD LEFT RIGHT", "SLOW MOTION"), ("Y", "DONE")],
        };
        let high = 28.0 * k;
        let gap = 24.0 * k;
        let y = size.1 - 34.0 * k;
        let from = out.len();
        rect(&mut out, px, y - 25.0 * k, pw, 50.0 * k, see(PANEL, PLATE));
        let mut x = px + 18.0 * k;
        for (key, what) in &list {
            let long = does_wide(key, what, high);
            if *what == "DONE" {
                x = px + pw - 18.0 * k - long;
                self.places.push(([x - 10.0 * k, y - 25.0 * k, long + 20.0 * k, 50.0 * k], Press::Done));
            }
            does(&mut out, key, what, x, y, high, 1.0);
            x += long + gap;
        }
        comes(&mut out, from, [px, y - 25.0 * k, pw, 50.0 * k], since - 0.18, 9.0, k, LIT);
        out
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The replay of a play as it comes up.
    fn shown() -> (russet_core::App, Replay, Play) {
        let mut app = crate::alone(3, margins::play::OPEN_FIELD, [0; 2], margins::stage::FIRST).unwrap();
        let (mut r, dt) = (Replay::default(), 1.0 / 60.0);
        for _ in 0..60 * 40 {
            app.frame(app.cfg.frame_ns);
            let p = crate::game(&app).1;
            r.watch(&app.world, &p);
            if r.begins(&app.world, &p) {
                r.show(&mut app.world, dt, false);
                return (app, r, p);
            }
        }
        panic!("no play came to an end");
    }

    #[test]
    fn whoever_flies_up_to_somebody_is_hooked() {
        let (mut app, mut r, p) = shown();
        let dt = 1.0 / 60.0;
        let mut t = Theater::new(&r.seen_from);
        t.playing = false;
        let who = Thing::Robot(r.who);
        let mut go = |t: &mut Theater, r: &mut Replay, f: Fly, turn: [f32; 2]| {
            assert!(!t.time(r, &f, dt));
            r.lay(&mut app.world);
            let v = t.fly(&app.world, r, &f, turn, dt);
            assert!(v.eye.is_finite() && v.eye.y > 0.05 && (v.target - v.eye).length() > 0.5, "{v:?}");
            t.draw(&app.world, &p, r, (1280.0, 720.0), true);
            place(&app.world, who).unwrap()
        };
        let mut at = go(&mut t, &mut r, Fly::default(), [0.0; 2]);
        let from = r.at();
        for _ in 0..60 * 12 {
            if t.hook.is_some() {
                break;
            }
            let (to, v) = ((at - t.view.eye).normalize(), (t.view.target - t.view.eye).normalize());
            let turn = [around(yaw_of(v), yaw_of(to)) * 0.3, (to.y.asin() - v.y.asin()) * 0.3];
            at = go(&mut t, &mut r, Fly { go: [0.0, 0.0, 1.0], ..Fly::default() }, turn);
        }
        assert!(matches!(t.hook, Some(Thing::Robot(_))), "{:?}", t.hook);
        assert_eq!((t.seat, r.at()), (Seat::Along, from), "it stood still meanwhile");
        // Round through what there is, while the play goes on.
        t.playing = true;
        for to in [Seat::Orbit, Seat::First, Seat::Third, Seat::Along] {
            go(&mut t, &mut r, Fly { view: true, ..Fly::default() }, [0.0; 2]);
            assert_eq!(t.seat, to);
            assert_eq!(t.inside().is_some(), to == Seat::First);
            for _ in 0..20 {
                go(&mut t, &mut r, Fly::default(), [0.01, 0.0]);
            }
        }
        assert!(r.at() > from + 1.0);
        // Let go, it isn't caught again until it has been away.
        go(&mut t, &mut r, Fly { drop: true, ..Fly::default() }, [0.0; 2]);
        go(&mut t, &mut r, Fly { go: [0.0, 0.0, 0.1], ..Fly::default() }, [0.0; 2]);
        assert_eq!((t.hook, t.seat), (None, Seat::Free));
        for to in [Seat::Broadcast, Seat::Sideline, Seat::Free] {
            go(&mut t, &mut r, Fly { view: true, ..Fly::default() }, [0.0; 2]);
            assert_eq!(t.seat, to);
        }
    }

    #[test]
    fn time_goes_as_it_is_told() {
        let (mut app, mut r, p) = shown();
        let mut t = Theater::new(&r.seen_from);
        let mut run = |t: &mut Theater, r: &mut Replay, f: Fly, n: u32| {
            let from = r.at();
            for i in 0..n {
                let f = if i == 0 { f } else { Fly { scrub: f.scrub, ..Fly::default() } };
                t.time(r, &f, 1.0 / 60.0);
            }
            r.lay(&mut app.world);
            r.at() - from
        };
        assert!((run(&mut t, &mut r, Fly::default(), 30) - 0.5).abs() < 0.01);
        assert!((run(&mut t, &mut r, Fly { pace: -1, ..Fly::default() }, 30) - 0.25).abs() < 0.01, "half as fast");
        assert_eq!(run(&mut t, &mut r, Fly { pause: true, ..Fly::default() }, 30), 0.0);
        assert!((run(&mut t, &mut r, Fly { step: 1, ..Fly::default() }, 1) - 1.0 / 60.0).abs() < 1e-3);
        assert!(run(&mut t, &mut r, Fly { scrub: -1.0, ..Fly::default() }, 6) < -0.1);
        // The mouse on the timeline: three quarters along it.
        let size = (1280.0, 720.0);
        t.cursor = true;
        t.clock = 9.0;
        t.draw(&app.world, &p, &r, size, true);
        let b = t.places.iter().find(|x| x.1 == Press::Line).unwrap().0;
        let m = Some([b[0] + 0.75 * b[2], b[1] + 0.5 * b[3]]);
        assert!(t.over(m) && !t.press(&mut r, m, true));
        t.drag(&mut r, m);
        assert!((r.at() - (r.from + 0.75 * (r.to - r.from))).abs() < 0.01);
        t.press(&mut r, m, false);
        let b = t.places.iter().find(|x| x.1 == Press::Done).unwrap().0;
        assert!(t.press(&mut r, Some([b[0] + 5.0, b[1] + 5.0]), true));
        assert!(t.time(&mut r, &Fly { leave: true, ..Fly::default() }, 0.01));
    }
}
