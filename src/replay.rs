//! Every play once more, from the snap to the whistle and a little on, as soon as it is over. The game stands still
//! meanwhile: where everything was is laid over the world for the picture, and put back before it goes on. The same
//! tape can be opened as a [`crate::theater`].

use crate::eye::level;
use crate::lens::{Lens, around, ball, behind, yaw_of};
use crate::steps::Step;
use crate::theater::Theater;
use glam::{Quat, Vec3};
use margins::league::closet::{LARGE, NONE};
use margins::flight::{Ball, THROWN};
use margins::kicks::KEPT;
use margins::play::{CATCHES, FUMBLE, FUMBLES, HITS, INTERCEPTED, LIVE, OVER, Play, SET, TACKLED};
use margins::seven::{RETURNED, SAFETY, TOUCHDOWN};
use margins::refs::Bit;
use margins::{Athlete, Id, NOBODY, body};
use russet_core::anim::{Animator, Turns};
use russet_core::components::{Time, Transform};
use russet_core::doll::Limb;
use russet_core::fx::{CRUMB, Fx, LEAF, Particle};
use russet_ecs::{Entity, World};
use russet_render::View;

/// So long before the snap it begins, and so long after the whistle it ends (s of the game).
const BEFORE: f32 = 0.5;
const AFTER: f32 = 1.3;
/// How long after the whistle it comes at the earliest; after points; and no later than this because of two who aren't done
/// with each other.
const WAITS: f32 = 2.6;
const POINTS: f32 = 4.2;
const ROWS: f32 = 5.6;
/// No more than so many moments of a second are kept.
const RATE: f32 = 61.0;

/// Something that happened, for the timeline and for whoever cuts the pictures.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum What {
    Snap,
    Throw,
    Catch,
    Hit,
    Fumble,
    Whistle,
}

impl What {
    pub fn name(self) -> &'static str {
        ["SNAP", "THROW", "CATCH", "HIT", "FUMBLE", "WHISTLE"][self as usize]
    }
}

#[derive(Debug, Clone, Copy)]
pub struct Mark {
    pub t: f32,
    pub what: What,
    pub who: Id,
}

#[derive(Clone)]
struct Shot {
    t: f32,
    at: Vec<(Entity, Vec3, Quat)>,
    /// And everybody's fingers.
    turns: Vec<(Entity, Turns)>,
    /// The lamps on their hands, and what the referees and their flag do.
    looks: Vec<(Entity, Animator)>,
    /// Sparks and puffs.
    flies: Vec<Particle>,
    crumbs: Vec<Crumb>,
}

/// A part of the play that is seen from near by, slowly.
#[derive(Clone, Copy)]
struct Moment {
    from: f32,
    to: f32,
    who: Id,
    /// From which side, and whose way.
    out: Vec3,
}

/// Which camera a replay is seen from; C goes on to the next one.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Angle {
    #[default]
    Cut,
    Broadcast,
    Sideline,
    Behind,
    First,
}

impl Angle {
    const ALL: [Angle; 5] = [Angle::Cut, Angle::Broadcast, Angle::Sideline, Angle::Behind, Angle::First];

    pub fn next(self) -> Angle {
        Angle::ALL[(self as usize + 1) % Angle::ALL.len()]
    }

    pub fn name(self) -> &'static str {
        ["ALL CAMERAS", "BROADCAST", "SIDELINE", "BEHIND", "FIRST PERSON"][self as usize]
    }
}

pub struct Replay {
    tape: Vec<Shot>,
    pub marks: Vec<Mark>,
    /// What was to be heard of it besides steps, and when.
    noises: Vec<(f32, Step)>,
    play: u32,
    t: f32,
    /// What was counted, whether a pass was in the air and who had the ball, a frame ago.
    seen: [u32; 3],
    flies: bool,
    had: Id,
    moments: Vec<Moment>,
    /// Which of them is on the screen.
    near: Option<usize>,
    /// Whom it is about.
    pub who: Id,
    pub angle: Angle,
    lens: Lens,
    /// How whoever it is about faces, for the cameras that ride along.
    faces: f32,
    ride: crate::lens::Ride,
    /// Where it is while it is shown, and where it starts and ends.
    now: Option<f32>,
    pub from: f32,
    pub to: f32,
    shown: bool,
    /// Which plays are shown again ([`margins::league::closet::EVERY`] and the others).
    pub takes: u8,
    /// Where everything really is.
    real: Vec<(Entity, Transform)>,
    fingers: Vec<(Entity, Turns)>,
    looks: Vec<(Entity, Animator)>,
    flying: Vec<Particle>,
    pub clock: f32,
    pub theater: Option<Theater>,
    /// How much nearer or further it is seen than it is meant (1: as it is meant).
    pub zoom: f32,
    /// The last picture of it was seen from here.
    pub seen_from: View,
}

impl Default for Replay {
    fn default() -> Replay {
        let seen_from = View { eye: Vec3::new(0.0, 14.0, 40.0), target: Vec3::Y, fov_y_deg: 40.0, near: 0.12, far: 400.0 };
        Replay {
            tape: Vec::new(), marks: Vec::new(), noises: Vec::new(), play: 0, t: 0.0, seen: [0; 3], flies: false, had: NOBODY, moments: Vec::new(), near: None, who: NOBODY, angle: Angle::Cut, lens: Lens::default(),
            faces: 0.0, ride: Default::default(), now: None, from: 0.0, to: 0.0, shown: false, takes: 0, real: Vec::new(), fingers: Vec::new(), looks: Vec::new(), flying: Vec::new(), clock: 0.0, theater: None, zoom: 1.0, seen_from,
        }
    }
}

/// Limbs, robots, the ball, and all there is of the referees.
fn things(w: &World) -> Vec<(Entity, Transform)> {
    let mut all: Vec<(Entity, Transform)> = w.query_ref::<(Entity, &Limb, &Transform)>().map(|(e, _, t)| (e, *t)).collect();
    all.extend(w.query_ref::<(Entity, &Athlete, &Transform)>().map(|(e, _, t)| (e, *t)));
    all.extend(w.query_ref::<(Entity, &Ball, &Transform)>().map(|(e, _, t)| (e, *t)));
    all.extend(w.query_ref::<(Entity, &Bit, &Transform)>().map(|(e, _, t)| (e, *t)));
    all
}

fn looks(w: &World) -> Vec<(Entity, Animator)> {
    w.query_ref::<(Entity, &Animator)>().map(|(e, a)| (e, *a)).collect()
}

/// `a` or `b`, whichever is nearer (`u`: how far it is from the one to the other), and in between where that makes sense: a
/// stride goes on, a pose that is torn doesn't.
fn between(a: &Animator, b: &Animator, u: f32) -> Animator {
    let mut x = if u < 0.5 { *a } else { *b };
    if (a.clip, a.from) != (b.clip, b.from) {
        return x;
    }
    // (Round once a stride: the short way.)
    let on = |a: f32, b: f32| {
        let d = b - a - (b - a).round();
        (d.abs() < 0.12).then_some(a + d * u)
    };
    x.time = if (b.time - a.time).abs() < 0.12 { a.time + (b.time - a.time) * u } else { on(a.time, b.time).unwrap_or(x.time) };
    x.from_time = on(a.from_time, b.from_time).unwrap_or(x.from_time);
    x.fade = a.fade + (b.fade - a.fade) * u;
    x
}

/// A crumb of the ground, as small as it can be kept: there are hundreds of them in every moment.
#[derive(Clone, Copy)]
struct Crumb {
    pos: Vec3,
    size: f32,
    /// Hundredths of a metre a second.
    vel: [i16; 3],
    color: [u8; 3],
    shape: u8,
}
impl Crumb {
    fn whole(&self, gone: f32) -> Particle {
        let vel = Vec3::from(self.vel.map(|v| v as f32 * 0.01));
        // (Of its life only so much matters that it isn't over, and which shape comes of it.)
        Particle { pos: self.pos + vel * gone, vel, rot: Quat::IDENTITY, axis: Vec3::Y, spin: 0.0, age: 0.0, life: 1.0 + self.shape as f32 / 64.0, size: self.size, color: Vec3::from(self.color.map(|c| c as f32 / 255.0)), kind: CRUMB, resting: false, phase: 0.0 }
    }
}
fn crumbs(w: &World) -> Vec<Crumb> {
    let small = |p: &Particle| Crumb { pos: p.pos, size: p.size * p.fade(), vel: if p.resting { [0; 3] } else { p.vel.to_array().map(|v| (v * 100.0) as i16) }, color: p.color.to_array().map(|c| (c * 255.0) as u8), shape: (p.life.fract() * 64.0) as u8 };
    w.try_resource::<Fx>().map_or(Vec::new(), |f| f.particles.iter().filter(|p| p.kind == CRUMB).map(small).collect())
}

/// What flies and is gone in a moment.
fn flies(w: &World) -> Vec<Particle> {
    w.try_resource::<Fx>().map_or(Vec::new(), |f| f.particles.iter().filter(|p| p.kind != LEAF).copied().collect())
}

fn fingers(w: &World) -> Vec<(Entity, Turns)> {
    w.query_ref::<(Entity, &Turns)>().map(|(e, t)| (e, *t)).collect()
}

fn fly(w: &mut World, all: impl Iterator<Item = Particle>) {
    if let Some(f) = w.try_resource_mut::<Fx>() {
        f.particles.retain(|p| p.kind == LEAF);
        f.particles.extend(all);
    }
}

/// How a robot faces: its chest.
pub fn faces(w: &World, who: Id) -> Option<(Vec3, f32)> {
    w.query_ref::<(&Limb, &Transform)>().find(|(l, _)| l.of == who && l.limb == body::CHEST as u32).map(|(_, t)| (t.pos, yaw_of(t.rot * Vec3::X)))
}

/// A play worth another look where not all of them get one: points, a ball that changed hands, or many yards.
fn large(p: &Play) -> bool {
    matches!(p.result, FUMBLE | INTERCEPTED | TOUCHDOWN | SAFETY | RETURNED | KEPT) || p.gain > 15.0 * margins::seven::YARD || p.gain < -5.0 * margins::seven::YARD
}

impl Replay {
    /// The game has gone on.
    pub fn watch(&mut self, w: &World, p: &Play) {
        if p.count != self.play {
            // (The camera stays the one that was chosen.)
            *self = Replay { play: p.count, seen: [p.tally[CATCHES], p.tally[HITS], p.tally[FUMBLES]], angle: self.angle, takes: self.takes, zoom: self.zoom, ..Default::default() };
        }
        // (The game's own clock: a slow computer's pictures are further apart, but the play is as long as it was.)
        self.t = w.resource::<Time>().sim_seconds() as f32;
        let flew = std::mem::replace(&mut self.flies, w.query_ref::<&Ball>().next().is_some_and(|b| b.state == THROWN));
        let has = w.query_ref::<(Entity, &Athlete)>().find(|x| x.1.carries != 0).map(|(e, a)| ([e.index, e.generation], a.foe));
        if p.phase == LIVE {
            let had = has.map_or(self.had, |x| x.0);
            if self.marks.is_empty() {
                self.marks.push(Mark { t: self.t, what: What::Snap, who: had });
            }
            let mut mark = |what, who| self.marks.push(Mark { t: self.t, what, who });
            if self.flies && !flew {
                mark(What::Throw, self.had);
            }
            let now = [p.tally[CATCHES], p.tally[HITS], p.tally[FUMBLES]];
            // (Out of the air, not off the ground.)
            if now[0] > self.seen[0] && flew {
                mark(What::Catch, had);
            }
            if now[1] > self.seen[1] {
                mark(What::Hit, had);
            }
            if now[2] > self.seen[2] {
                mark(What::Fumble, self.had);
            }
            (self.seen, self.had) = (now, had);
        } else if p.phase == OVER && self.marks.last().is_some_and(|m| m.what != What::Whistle) {
            self.marks.push(Mark { t: self.t, what: What::Whistle, who: self.had });
        }
        let last = self.marks.last().filter(|m| m.what == What::Whistle).map(|m| m.t);
        if !matches!(p.phase, SET | LIVE | OVER) || self.shown || last.is_some_and(|c| self.t > c + AFTER + 0.1) || self.tape.last().is_some_and(|s| self.t - s.t < 1.0 / RATE) {
            return;
        }
        self.tape.push(Shot { t: self.t, at: things(w).into_iter().map(|(e, t)| (e, t.pos, t.rot)).collect(), turns: fingers(w), looks: looks(w), flies: flies(w).into_iter().filter(|p| p.kind != CRUMB).collect(), crumbs: crumbs(w) });
        // (Before the snap only the last moments count.)
        if self.marks.is_empty() {
            let old = self.tape.partition_point(|s| s.t < self.t - BEFORE - 0.1);
            self.tape.drain(..old);
        }
    }

    pub fn on(&self) -> bool {
        self.now.is_some()
    }

    /// Where it is (s of the tape).
    pub fn at(&self) -> f32 {
        self.now.unwrap_or(0.0)
    }

    /// Goes there; the theater does it.
    pub fn seek(&mut self, t: f32) {
        if self.now.is_some() {
            self.now = Some(t.clamp(self.from, self.to));
        }
    }

    /// Whether it was seen from the snap to the whistle: one that was over before it began has nothing to show.
    fn whole(&self) -> bool {
        self.marks.last().is_some_and(|m| m.what == What::Whistle)
    }

    /// Not this one: on without it.
    pub fn skip(&mut self) {
        self.shown = true;
    }

    /// Whether this play is still to be shown once more.
    pub fn due(&self, p: &Play) -> bool {
        !(self.takes == NONE || self.takes == LARGE && !large(p) || self.on() || self.shown || p.count != self.play || self.tape.len() < 8 || p.phase == OVER && !self.whole())
    }

    /// Whether it is time for that: whoever has scored has had their moment, and nobody is at anybody's throat any more.
    pub fn ready(&self, w: &World, p: &Play) -> bool {
        if !self.due(p) || p.phase != OVER {
            return false;
        }
        let waits = if matches!(p.result, TOUCHDOWN | RETURNED) { POINTS } else { WAITS };
        let glad = || w.query_ref::<&margins::Athlete>().any(margins::party::goes_on);
        let row = || w.query_ref::<&margins::Athlete>().any(|a| a.shove != 0.0 || a.heat > margins::temper::ENOUGH && a.foe != NOBODY && a.shoves < 2);
        p.clock >= waits && !(p.clock < margins::play::after(p).min(6.2) + 3.0 && glad()) && !(p.clock < ROWS && row())
    }

    /// All there is of it, to be shown at another time (with half as many moments: nobody sees that). None: it isn't over
    /// yet.
    pub fn kept(&self) -> Option<Replay> {
        let end = self.marks.last().filter(|m| m.what == What::Whistle)?.t;
        (self.tape.last()?.t > end + AFTER && !self.on()).then(|| Replay { tape: self.tape.iter().step_by(2).cloned().collect(), marks: self.marks.clone(), noises: self.noises.clone(), play: self.play, ..Default::default() })
    }

    /// Another one of the same.
    pub fn kept_so(&self) -> Replay {
        Replay { tape: self.tape.clone(), marks: self.marks.clone(), noises: self.noises.clone(), play: self.play, ..Default::default() }
    }

    /// This was heard just now.
    pub fn hears(&mut self, all: &[Step]) {
        if !self.shown && !self.tape.is_empty() {
            self.noises.extend(all.iter().map(|s| (self.t, *s)));
        }
    }

    /// What was to be heard between two moments of it.
    pub fn heard(&self, from: f32, to: f32) -> Vec<Step> {
        self.noises.iter().filter(|n| n.0 > from && n.0 <= to).map(|n| n.1).collect()
    }

    /// Whether it is time for one; from then on it is on.
    pub fn begins(&mut self, w: &World, p: &Play) -> bool {
        self.ready(w, p) && self.starts(w, p)
    }

    /// Now.
    pub fn starts(&mut self, w: &World, p: &Play) -> bool {
        let (Some(snap), Some(end)) = (self.marks.first().copied(), self.marks.last().copied().filter(|m| m.what == What::Whistle)) else { return false };
        (self.from, self.to) = ((snap.t - BEFORE).max(self.tape[0].t), (end.t + AFTER).min(self.tape[self.tape.len() - 1].t - 0.01));
        (self.now, self.shown, self.clock, self.near) = (Some(self.from), true, 0.0, None);
        (self.real, self.fingers, self.looks, self.flying) = (things(w), fingers(w), looks(w), flies(w));
        self.lens.cut();
        // (Nobody has a pass that comes down: then it is whoever is nearest to it.)
        let mut end = end;
        if p.result != TACKLED {
            let shot = &self.tape[self.tape.partition_point(|s| s.t < end.t).min(self.tape.len() - 1)];
            let ball = shot.at.iter().find(|x| w.get::<Ball>(x.0).is_some()).map_or(Vec3::ZERO, |x| x.1);
            let chests = shot.at.iter().filter_map(|(e, x, _)| w.get::<Limb>(*e).filter(|l| l.limb == body::CHEST as u32).map(|l| (l.of, x.distance(ball))));
            end.who = chests.min_by(|a, b| a.1.total_cmp(&b.1)).map_or(end.who, |x| x.0);
        }
        // The last catch and how it ended, or the end alone, from near by.
        let caught = self.marks.iter().rfind(|m| m.what == What::Catch).copied();
        self.who = caught.map_or(end.who, |m| m.who);
        self.moments.clear();
        if let Some(c) = caught {
            self.moments.push(self.moment(w, c, 0.60, 0.70));
        }
        if p.result == TACKLED || caught.is_none() {
            let m = self.moment(w, end, 0.55, 0.80);
            match self.moments.last_mut().filter(|x| x.to > m.from - 0.5) {
                Some(x) => x.to = m.to,
                None => self.moments.push(m),
            }
        }
        true
    }

    /// `m` from where nobody stands in between, rather from ahead of them and from beside than from behind.
    fn moment(&self, w: &World, m: Mark, before: f32, after: f32) -> Moment {
        let k = self.tape.partition_point(|s| s.t < m.t).min(self.tape.len() - 1);
        let chests: Vec<(bool, Vec3, Quat)> = self.tape[k].at.iter().filter_map(|(e, x, r)| w.get::<Limb>(*e).filter(|l| l.limb == body::CHEST as u32).map(|l| (l.of == m.who, *x, *r))).collect();
        let (me, way) = chests.iter().find(|x| x.0).map_or((Vec3::ZERO, Vec3::X), |x| (x.1, level(x.2 * Vec3::X).normalize_or(Vec3::X)));
        let worth = |out: Vec3| {
            let blocked: f32 = chests.iter().filter(|x| !x.0).map(|x| {
                let d = level(x.1 - me);
                let along = d.dot(out);
                if (0.0..4.6).contains(&along) { (1.1 - (d - out * along).length()).max(0.0) } else { 0.0 }
            }).sum();
            0.8 * out.dot(way) - 3.0 * blocked
        };
        let out = (0..12).map(|i| Quat::from_rotation_y(i as f32 * std::f32::consts::TAU / 12.0) * Vec3::X).max_by(|a, b| worth(*a).total_cmp(&worth(*b))).unwrap_or(Vec3::Z);
        Moment { from: m.t - before, to: m.t + after, who: m.who, out }
    }

    /// Seconds to the catch (below 0) or since; None in a play without one.
    pub fn since(&self) -> Option<f32> {
        self.marks.iter().rfind(|m| m.what == What::Catch).map(|m| self.at() - m.t)
    }

    /// Which way is up in its picture.
    pub fn up(&self) -> Vec3 {
        match &self.theater {
            Some(t) => t.up(),
            None if self.angle == Angle::First && self.ride.up != Vec3::ZERO => self.ride.up,
            None => Vec3::Y,
        }
    }

    /// Out of whose head it is seen.
    pub fn inside(&self) -> Option<Id> {
        match &self.theater {
            Some(t) => t.inside(),
            None => (self.angle == Angle::First).then_some(self.who),
        }
    }

    /// Another camera.
    pub fn swap(&mut self) {
        self.angle = self.angle.next();
        self.lens.cut();
        self.near = None;
    }

    /// Goes on by `dt` of the clock on the wall and lays that moment over the world. None: it is over, and everything
    /// is back where it was.
    pub fn show(&mut self, w: &mut World, dt: f32, skip: bool) -> Option<View> {
        let now = self.now?;
        if skip || now >= self.to {
            self.end(w);
            return None;
        }
        let first_ = self.clock == 0.0;
        self.clock += dt;
        let near = self.moments.iter().position(|m| (m.from..m.to).contains(&now));
        self.now = Some(now + dt * self.pace(now));
        self.lay(w);
        let angle = self.angle;
        if angle == Angle::Cut && near != self.near {
            self.lens.cut();
        }
        self.near = near;
        let v = match angle {
            Angle::Cut => match near.map(|k| self.moments[k]) {
                Some(m) => {
                    // On whoever it is about, with the ball in the picture while it comes; round them, slowly.
                    let ball = ball(w)?;
                    let chest = faces(w, m.who).map_or(ball, |x| x.0);
                    let to = chest.lerp(ball, 0.35 * (1.0 - (ball.distance(chest) / 9.0).min(1.0)));
                    let u = (now - m.from) / (m.to - m.from);
                    Some(self.lens.close(to, Quat::from_rotation_y(-0.35 + 0.7 * u) * m.out * (4.4 - 0.8 * u), dt))
                }
                None => self.lens.broadcast(w, self.who, true, dt),
            },
            Angle::Broadcast => self.lens.broadcast(w, self.who, true, dt),
            Angle::Sideline => self.lens.sideline(w, self.who, true, dt),
            Angle::Behind | Angle::First => {
                let (chest, yaw) = faces(w, self.who)?;
                self.faces += around(self.faces, yaw) * if first_ { 1.0 } else { 1.0 - (-5.0 * dt).exp() };
                if angle == Angle::Behind {
                    Some(behind(Vec3::new(chest.x, 1.75, chest.z), crate::lens::toward(self.faces, -0.17), 4.3, 54.0))
                } else {
                    if first_ {
                        self.ride.cut();
                    }
                    self.ride.see(w, self.who, [0.0; 2], crate::lens::widest(), dt)
                }
            }
        };
        self.seen_from = v.map_or(self.seen_from, |v| View { fov_y_deg: v.fov_y_deg * if angle == Angle::First { 1.0 } else { self.zoom }, ..v });
        Some(self.seen_from)
    }

    /// How fast it goes on: slowest in the middle of what counts.
    fn pace(&self, now: f32) -> f32 {
        self.moments.iter().find(|m| (m.from..m.to).contains(&now)).map_or(1.0, |m| 1.0 - 0.62 * ((now - m.from) / 0.22).min((m.to - now) / 0.22).clamp(0.0, 1.0))
    }

    /// How long it takes to be shown (s), once it is known what counts in it.
    pub fn lasts(&self) -> f32 {
        let (mut t, mut all) = (self.from, 0.0);
        while t < self.to {
            (t, all) = (t + 0.02 * self.pace(t), all + 0.02);
        }
        all
    }

    /// Lays the moment it is at over the world.
    pub fn lay(&self, w: &mut World) {
        let now = self.at();
        let k = self.tape.partition_point(|s| s.t <= now).clamp(1, self.tape.len() - 1);
        let (a, b) = (&self.tape[k - 1], &self.tape[k]);
        let u = ((now - a.t) / (b.t - a.t).max(1e-4)).clamp(0.0, 1.0);
        for (x, y) in a.at.iter().zip(&b.at) {
            if let Some(t) = w.get_mut::<Transform>(x.0) {
                // (What isn't there in one of the two is in no place in between.)
                (t.pos, t.rot) = if x.0 == y.0 && x.1.distance_squared(y.1) < 25.0 { (x.1.lerp(y.1, u), x.2.slerp(y.2, u)) } else { (x.1, x.2) };
            }
        }
        for ((e, x), (_, y)) in a.turns.iter().zip(&b.turns) {
            if let Some(t) = w.get_mut::<Turns>(*e) {
                let turn = std::array::from_fn(|i| if i < x.n as usize { Quat::from_array(x.turn[i]).lerp(Quat::from_array(y.turn[i]), u).to_array() } else { x.turn[i] });
                *t = Turns { turn, ..*x };
            }
        }
        for ((e, x), (f, y)) in a.looks.iter().zip(&b.looks) {
            if let Some(t) = w.get_mut::<Animator>(*e) {
                *t = if e == f { between(x, y, u) } else { *x };
            }
        }
        // (What flew then, and not what flew when the game stood still.)
        let gone = (now - a.t).clamp(0.0, 0.05);
        fly(w, a.flies.iter().map(|p| Particle { pos: p.pos + p.vel * gone, ..*p }).chain(a.crumbs.iter().map(|c| c.whole(gone))));
    }

    /// Everything back to where it really is.
    pub fn end(&mut self, w: &mut World) {
        for (e, t) in self.real.drain(..) {
            if let Some(x) = w.get_mut::<Transform>(e) {
                *x = t;
            }
        }
        for (e, t) in self.fingers.drain(..) {
            if let Some(x) = w.get_mut::<Turns>(e) {
                *x = t;
            }
        }
        for (e, a) in self.looks.drain(..) {
            if let Some(x) = w.get_mut::<Animator>(e) {
                *x = a;
            }
        }
        fly(w, self.flying.drain(..));
        self.now = None;
        self.theater = None;
        self.tape.clear();
    }
}

/// What is kept of a play that is only played for it to be seen ([`margins::league::restage`]).
#[derive(Default)]
pub struct Kept {
    pub replay: Replay,
    steps: crate::steps::Steps,
}

impl margins::league::restage::Tape for Kept {
    fn sees(&mut self, w: &mut World, p: &Play) {
        self.steps.look(w);
        let all = self.steps.knocks(w);
        self.steps.flies(w, &all);
        self.replay.watch(w, p);
        self.replay.hears(&all);
    }
    fn moves(&mut self, of: Id, w: &World, to: &dyn Fn(usize, Vec3, Quat) -> (Vec3, Quat)) {
        for x in self.replay.tape.iter_mut().flat_map(|s| &mut s.at) {
            if let Some(l) = w.get::<Limb>(x.0).filter(|l| l.of == of) {
                (x.1, x.2) = to(l.limb as usize, x.1, x.2);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A play that was over before it had begun (the clock ran out) has nothing to show: nobody waits for it, and the
    /// match goes on to its end.
    #[test]
    fn a_play_that_never_began_is_not_shown() {
        let mut app = crate::alone(2, margins::play::MATCH, [0; 2], margins::stage::FIRST).unwrap();
        let mut r = Replay { takes: margins::league::closet::EVERY, ..Default::default() };
        for _ in 0..40 {
            app.frame(app.cfg.frame_ns);
            r.watch(&app.world, &Play { phase: margins::play::SET, ..crate::game(&app).1 });
        }
        let over = Play { phase: OVER, over: 1, ..crate::game(&app).1 };
        for _ in 0..40 {
            app.frame(app.cfg.frame_ns);
            r.watch(&app.world, &over);
        }
        assert!(!r.due(&over) && !r.ready(&app.world, &over));
    }

    /// A play is shown again, and the game goes on from exactly where it was.
    #[test]
    fn a_replay_leaves_the_game_as_it_was() {
        let mut app = crate::alone(2, margins::play::MATCH, [0; 2], margins::stage::FIRST).unwrap();
        let mut r = Replay::default();
        let dt = 1.0 / 60.0;
        for _ in 0..60 * 60 {
            app.frame(app.cfg.frame_ns);
            let p = crate::game(&app).1;
            r.watch(&app.world, &p);
            if !r.begins(&app.world, &p) {
                continue;
            }
            let before = app.world.state_hash();
            let (mut frames, mut moved) = (0, false);
            while r.show(&mut app.world, dt, false).is_some() {
                frames += 1;
                moved |= app.world.state_hash() != before;
            }
            assert!(moved && (150..2400).contains(&frames), "{frames} frames");
            assert!(r.marks[0].what == What::Snap && r.marks.last().unwrap().what == What::Whistle, "{:?}", r.marks);
            assert_eq!(app.world.state_hash(), before);
            assert!(!r.begins(&app.world, &p), "once each");
            return;
        }
        panic!("nobody caught anything");
    }
}
