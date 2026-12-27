//! What everybody on the field knows, which is no more than what they see. Each has a cone in front of their eyes, as
//! wide as their awareness is just now. Whoever is in it is where they are; whoever isn't is where they were last seen,
//! or would be by now if they had kept on, and the longer ago that is the less it is worth. Nobody is told that the ball
//! has been thrown, handed over or lost: they see it, or they see somebody look up for it.
//!
//! Minds don't have to know any of that. While one of them thinks, the field *is* what it takes it for ([`believe`]),
//! and afterwards everything is put back where it is.

use crate::body::{CHEST, HEAD, PELVIS};
use crate::craft::{self, of};
use crate::flight::{HELD, LOOSE, THROWN};
use crate::grip::id;
use crate::mind::Order;
use crate::seven::RUNNER;
use crate::play::{LIVE, MATCH, Man, Pig, Play, SET, passes};
use crate::traits::{AWARENESS, COVERAGE, INTELLIGENCE, Job, TUP, VISION};
use crate::{Athlete, DOWN, FALL, Id, UP, cover};
use bytemuck::{Pod, Zeroable};
use glam::{Vec2, Vec3};
use russet_core::components::{Rng, Transform};
use russet_core::doll::Limb;
use russet_core::muscle::level;
use russet_core::sight::{Cone, Sights};
use russet_ecs::{Entity, World};
use serde::{Deserialize, Serialize};

/// As many as there ever are on the field.
pub const MEN: usize = 22;

/// What one of them sees and remembers. Others go by their place in the lineup (as they are sorted: by slot).
#[derive(Debug, Clone, Copy, PartialEq, Pod, Zeroable, Serialize, Deserialize)]
#[repr(C)]
#[serde(default)]
pub struct Eyes {
    /// Which way they look (x, z), and how far to each side of that they see (rad).
    pub way: [f32; 2],
    pub half: f32,
    /// Who is in the cone (a bit each).
    pub sees: u32,
    /// Where each was last seen and how they went; and how long ago (s; below 0: how long they have been in sight).
    pub at: [[f32; 2]; MEN],
    pub went: [[f32; 2]; MEN],
    pub ago: [f32; MEN],
    /// Who has the ball, as far as they know (place + 1; 0: nobody), and whether they know that it flies or lies about.
    pub holder: u32,
    pub loose: u32,
    /// How long ago they saw the ball itself (below 0: for how long), and how far they are with noticing that something
    /// has become of it (0 to 1).
    pub ball: f32,
    pub notice: f32,
    /// How long they have followed it through the air.
    pub follows: f32,
    /// Which of the touches that sent it another way they have taken in, how far they are with the next one (s), and
    /// where and how it would fly without that.
    pub bent: u32,
    pub late: f32,
    pub flies: [f32; 3],
    pub flew: [f32; 3],
    /// What it looks like: a run (1) or a pass (-1).
    pub run: f32,
    /// Whom they look at just now (place + 1) and for how long yet; when they look round next.
    pub on: u32,
    pub dwells: f32,
    pub next: f32,
    /// Which way they think whoever they cover is about to break, for how long they go by that, and for which of his
    /// breaks they have made up their mind.
    pub hint: [f32; 2],
    pub hinted: f32,
    pub read: u32,
}

impl Default for Eyes {
    fn default() -> Self {
        Eyes { way: [1.0, 0.0], half: 0.8, ..Zeroable::zeroed() }
    }
}

impl Eyes {
    pub fn sees(&self, k: usize) -> bool {
        self.sees & 1 << k != 0
    }
    pub fn way(&self) -> Vec3 {
        Vec3::new(self.way[0], 0.0, self.way[1])
    }
    /// Whether something at `to` (from their eyes) is in the cone.
    pub fn covers(&self, to: Vec3) -> bool {
        let d = level(to);
        d.dot(self.way()) >= d.length() * libm::cosf(self.half)
    }
}

/// How far to each side somebody sees (rad): by their awareness, as it is at the moment. Whoever runs with the ball looks
/// for holes, and that is another gift.
pub fn half(a: &Athlete) -> f32 {
    let by = if a.carries != 0 && a.job != Job::Passer as u32 { a.live[VISION] } else { a.live[AWARENESS] };
    0.42 + 0.64 * ((by - 42.0) / 55.0).clamp(0.0, 1.0)
}

/// So near somebody is felt, wherever one looks (m). Passers who are good under pressure know from further off when their
/// pocket is about to be gone.
fn feels(m: &Man) -> f32 {
    1.0 + 0.8 * of(m, AWARENESS) + if m.a.carries != 0 && m.a.job == Job::Passer as u32 { 2.4 * ((of(m, TUP) - 0.45) / 0.45).clamp(0.0, 1.0) } else { 0.0 }
}

pub(crate) fn eyes_at(m: &Man) -> Vec3 {
    m.b[HEAD].x.pos
}

/// How far a neck and eyes go round from where the chest points (rad), and how fast (rad/s).
const ROUND: f32 = 2.45;

/// Turns the eyes to where they are to look, as fast as they go, and the cone to how wide it is now.
pub fn turn(m: &mut Man, dt: f32) {
    let wide = half(&m.a);
    // (Traits teeter; a cone that did it as fast would flicker.)
    m.s.half += (wide - m.s.half) * (3.0 * dt).min(1.0);
    let front = level(m.b[CHEST].r * Vec3::X).normalize_or(Vec3::new(m.a.ahead[0], 0.0, m.a.ahead[1]));
    let runs = level(m.vel);
    let to = m.o.look.map(|at| level(at - eyes_at(m))).filter(|d| d.length() > 0.15).unwrap_or(if runs.length() > 2.5 { runs } else { Vec3::new(m.a.ahead[0], 0.0, m.a.ahead[1]) }).normalize_or(front);
    let yaw = |v: Vec3| libm::atan2f(v.cross(front).y, v.dot(front));
    // (Round to it only as far as that goes; right behind it stays on the side it is on.)
    let (now, mut want) = (yaw(m.s.way()), yaw(to));
    if want.abs() > 2.6 && want * now < 0.0 {
        want = -want;
    }
    let want = want.clamp(-ROUND, ROUND);
    let most = (7.0 + 5.0 * of(m, AWARENESS)) * dt;
    let new = (now.clamp(-ROUND - 0.3, ROUND + 0.3) + (want - now).clamp(-most, most)).clamp(-ROUND - 0.3, ROUND + 0.3);
    let (sn, cs) = libm::sincosf(new);
    let side = Vec3::new(-front.z, 0.0, front.x);
    let way = front * cs + side * sn;
    m.s.way = [way.x, way.z];
}

/// What each of them takes in in this step.
pub fn look(men: &mut [Man], pig: &Pig, p: &Play, rng: &mut Rng, dt: f32) {
    let carrier = men.iter().position(|m| m.a.carries != 0);
    for i in 0..men.len().min(MEN) {
        if p.phase != LIVE || pig.b.dead != 0 {
            // (Before the snap there is time to look at everybody, and after the whistle it is all the same.)
            let n = men.len().min(MEN);
            for k in 0..n {
                let (at, went) = (men[k].com, men[k].vel);
                let s = &mut men[i].s;
                (s.at[k], s.went[k], s.ago[k]) = ([at.x, at.z], [went.x, went.z], 0.0);
            }
            let s = &mut men[i].s;
            s.sees = 0;
            let up = matches!(pig.b.state, THROWN | LOOSE);
            (s.holder, s.loose) = (if up { 0 } else { carrier.map_or(0, |c| c as u32 + 1) }, up as u32);
            (s.ball, s.notice, s.follows, s.run, s.dwells, s.hinted, s.read, s.on) = (0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0, 0);
            s.next = 0.4 + 0.5 * men[i].a.plan;
            if p.phase == SET {
                stance(men, i, p);
            }
            continue;
        }
        people(men, i, dt);
        ball(men, i, carrier, pig, p, dt);
        if men[i].a.team == 1 {
            play(men, i, p, dt);
            body_language(men, i, rng, dt);
        }
    }
}

fn people(men: &mut [Man], i: usize, dt: f32) {
    let (me, near) = (eyes_at(&men[i]), feels(&men[i]));
    let mut s = men[i].s;
    s.sees = 0;
    for k in (0..men.len().min(MEN)).filter(|k| *k != i) {
        let x = &men[k];
        let d = level(x.com - me);
        let seen = s.covers(d);
        if seen {
            s.sees |= 1 << k;
        }
        if seen || d.length() < near {
            (s.at[k], s.went[k]) = ([x.com.x, x.com.z], [x.vel.x, x.vel.z]);
            s.ago[k] = s.ago[k].min(0.0) - dt;
        } else {
            s.ago[k] = s.ago[k].max(0.0) + dt;
        }
    }
    men[i].s = s;
}

/// Whether two of them hide the ball between them just now, one giving it to the other or pretending to.
fn hidden(men: &[Man], p: &Play) -> bool {
    p.eleven != 0 && men.iter().find(|x| x.a.slot == RUNNER).is_some_and(|r| level(r.com - men[0].com).length() < 1.15 && r.com.x < p.line + 0.5)
}

fn ball(men: &mut [Man], i: usize, carrier: Option<usize>, pig: &Pig, p: &Play, dt: f32) {
    let m = &men[i];
    let mut s = m.s;
    let d = pig.t.pos - eyes_at(m);
    let own = m.a.carries != 0 || m.a.throws >= 0.0 || pig.b.from == id(m.e) && pig.b.touched == 0 && pig.b.state == THROWN;
    let felt = pig.t.pos.distance(m.chest()) < 1.1;
    let seen = own || felt || s.covers(d);
    s.ball = if seen { s.ball.min(0.0) - dt } else { s.ball.max(0.0) + dt };
    let up = matches!(pig.b.state, THROWN | LOOSE);
    let real = if up { 0 } else { carrier.map_or(s.holder, |c| c as u32 + 1) };
    let knows = s.holder == real && (s.loose != 0) == up;
    if knows {
        s.notice = 0.0;
        s.follows = if up && seen { s.follows + dt } else if up { s.follows } else { 0.0 };
        if s.bent != pig.b.touched && up {
            // Knocked off its way: for a moment they still see it go where it was going.
            s.late += if seen { dt } else { 0.0 };
            let v = Vec3::from_array(s.flew) + Vec3::NEG_Y * 9.81 * dt;
            (s.flies, s.flew) = ((Vec3::from_array(s.flies) + v * dt).to_array(), v.to_array());
            if s.late >= 0.12 + 0.30 * (1.0 - of(m, AWARENESS)) {
                (s.bent, s.follows) = (pig.b.touched, 0.0);
            }
        } else {
            s.bent = pig.b.touched;
        }
    } else {
        let quick = of(m, AWARENESS);
        let (mut lag, mut tells) = (0.06 + 0.20 * (1.0 - quick), seen);
        if !up && carrier.is_some() && s.loose == 0 {
            // Out of one pair of hands into another, behind bodies: whoever has it now has to be seen with it.
            tells = seen && !hidden(men, p) && carrier.is_some_and(|c| s.ago[c] <= 0.0);
            lag = 0.10 + 0.70 * (1.0 - wits(m));
        }
        if !tells && up {
            // Somebody they have an eye on looks up for it, or has his hands out.
            let sign = (0..men.len().min(MEN)).any(|k| k != i && s.sees(k) && men[k].s.loose != 0 && men[k].s.ball <= 0.0 && men[k].s.holder == 0 && level(men[k].com - m.com).length() < 11.0 && men[k].a.job != Job::Blocker as u32);
            (tells, lag) = (sign, 0.12 + 0.34 * (1.0 - quick));
        }
        s.notice = if tells { s.notice + dt / lag.max(0.02) } else { (s.notice - dt).max(0.0) };
        if s.notice >= 1.0 || own {
            (s.holder, s.loose, s.notice, s.follows, s.bent) = (real, up as u32, 0.0, 0.0, pig.b.touched);
        }
    }
    if s.bent == pig.b.touched {
        (s.flies, s.flew, s.late) = (pig.t.pos.to_array(), pig.v.lin.to_array(), 0.0);
    }
    men[i].s = s;
}

/// How well somebody sees through what the others do (0 to 1).
pub fn wits(m: &Man) -> f32 {
    ((0.5 * of(m, AWARENESS) + 0.5 * of(m, INTELLIGENCE) - 0.42) * 2.0).clamp(0.0, 1.0)
}

/// Before the snap, somebody in a stance gives a little away: weight on the hands for a run, on the heels for a pass.
fn stance(men: &mut [Man], i: usize, p: &Play) {
    if men[i].a.team != 1 || p.eleven == 0 {
        return;
    }
    let runs = crate::eleven::runs(p);
    let (mut sum, mut n) = (0.0, 0.0f32);
    for x in men.iter().filter(|x| x.a.team == 0 && x.a.job == Job::Blocker as u32) {
        // (Who knows better keeps still.)
        sum += (0.95 - of(x, INTELLIGENCE)).max(0.0) * if runs { 1.0 } else { -1.0 };
        n += 1.0;
    }
    let m = &men[i];
    let reads = ((of(m, INTELLIGENCE) - 0.55) / 0.4).clamp(0.0, 1.0);
    men[i].s.run = 0.9 * reads * sum / n.max(1.0);
}

/// Whether it is a run: from what those in front do whom they see, and from where the ball is as far as they know.
fn play(men: &mut [Man], i: usize, p: &Play, dt: f32) {
    if p.eleven == 0 {
        return;
    }
    let m = &men[i];
    let s = &m.s;
    let (mut sum, mut n) = (0.0f32, 0.0f32);
    for (k, x) in men.iter().enumerate().take(MEN) {
        if x.a.team == 0 && s.sees(k) && x.a.job == Job::Blocker as u32 && x.a.mode == UP {
            // They fire out, or they set back.
            sum += ((x.vel.x - 0.1) / 0.9).clamp(-1.0, 1.0);
            n += 1.0;
        }
    }
    let mut says = if n > 0.0 { 1.3 * sum / n } else { 0.0 };
    let mut lag = 0.22 + 0.42 * (1.0 - wits(m));
    let has = s.holder.checked_sub(1).map(|h| h as usize).filter(|h| *h < men.len());
    if let Some(h) = has {
        let x = &men[h];
        if x.a.team == 0 && x.a.job != Job::Passer as u32 || s.at[h][0] > p.line {
            (says, lag) = (1.0, 0.5 * lag);
        } else if s.ball <= 0.0 && !hidden(men, p) && p.clock > 0.9 {
            // (He has it still, and stands there with it.)
            says = says.min(0.0) - 1.0;
        }
    }
    let run = s.run + (says.clamp(-1.0, 1.0) - s.run) * (dt / lag).min(1.0);
    men[i].s.run = run;
}

/// Whether somebody who defends takes it for a run just now.
pub fn believes(m: &Man) -> bool {
    m.s.run > 0.36
}

/// What whoever covers a receiver makes of what he gives away before he breaks: which way it goes, or the other.
fn body_language(men: &mut [Man], i: usize, rng: &mut Rng, dt: f32) {
    men[i].s.hinted = (men[i].s.hinted - dt).max(0.0);
    let m = &men[i];
    let Some(k) = men.iter().position(|x| x.is(m.a.mark)).filter(|k| m.s.sees(*k)) else { return };
    let r = &men[k];
    let turn = r.a.next + 1;
    if r.a.leaks <= 0.0 || m.s.read == turn {
        return;
    }
    let good = ((of(m, COVERAGE) - 0.50) / 0.45).clamp(0.0, 1.0);
    let right = rng.f32() < 0.42 + 0.52 * good;
    let way = r.a.leak;
    // (Read wrong it is the other side.)
    let s = &mut men[i].s;
    (s.hint, s.hinted, s.read) = (if right { way } else { [way[0], -way[1]] }, 0.55 + 0.25 * good, turn);
}

/// What had to be changed so that the field looks as somebody takes it to be.
#[derive(Default)]
pub struct Undo {
    who: Vec<(usize, Vec3, Vec3)>,
    carries: Option<(Option<usize>, Option<usize>)>,
}

/// The field as `i` takes it to be: the others where they were last seen or would be by now, the ball with whoever has
/// it as far as they know. [`Undo::undo`] puts everything back.
pub fn believe(men: &mut [Man], i: usize, pig: &Pig, p: &Play, undo: &mut Undo) -> Pig {
    undo.who.clear();
    undo.carries = None;
    let mut q = *pig;
    if p.phase != LIVE || pig.b.dead != 0 || i >= MEN {
        return q;
    }
    let s = men[i].s;
    for k in (0..men.len().min(MEN)).filter(|k| *k != i && s.ago[*k] > 0.0) {
        let (at, went) = (Vec3::new(s.at[k][0], 0.0, s.at[k][1]), Vec3::new(s.went[k][0], 0.0, s.went[k][1]));
        // (They went on like that, for all one knows; after a second or so nobody would bet on it.)
        let t = s.ago[k];
        let there = at + went * (1.0 - libm::expf(-1.1 * t)) / 1.1;
        let off = there - level(men[k].com);
        let vel = went * libm::expf(-1.1 * t);
        undo.who.push((k, off, men[k].vel));
        shift(&mut men[k], off);
        men[k].vel = vel;
    }
    let real = men.iter().position(|m| m.a.carries != 0);
    let holder = s.holder.checked_sub(1).map(|h| h as usize).filter(|h| *h < men.len());
    let up = matches!(pig.b.state, THROWN | LOOSE);
    if s.loose != 0 {
        // (It is up, and they have lost it: they go by what they saw last.)
        if up && s.ball < 0.45 {
            // How long they have watched it, not how long it flies.
            let left = (q.b.after - q.b.clock).max(0.0);
            q.b.clock = s.follows.max(0.0);
            q.b.after = q.b.clock + left;
            if s.bent != pig.b.touched {
                (q.t.pos, q.v.lin) = (Vec3::from_array(s.flies), Vec3::from_array(s.flew));
            }
            return q;
        }
        if up {
            // Somewhere up there. Until they have found it they do what they did.
            let was = men.iter().position(|m| m.is(pig.b.from));
            had(men, &mut q, real, was, undo);
            return q;
        }
    }
    if holder != real || up {
        had(men, &mut q, real, holder, undo);
    }
    q
}

/// The ball is still with whoever they last saw it with.
fn had(men: &mut [Man], q: &mut Pig, real: Option<usize>, holder: Option<usize>, undo: &mut Undo) {
    undo.carries = Some((real, holder));
    if let Some(r) = real {
        men[r].a.carries = 0;
    }
    if let Some(h) = holder {
        men[h].a.carries = 1;
        q.t.pos = men[h].chest();
        q.v.lin = men[h].vel;
    }
    q.b.state = HELD;
}

fn shift(m: &mut Man, by: Vec3) {
    m.com += by;
    for k in [PELVIS, CHEST, HEAD] {
        m.b[k].x.pos += by;
    }
}

impl Undo {
    pub fn undo(&mut self, men: &mut [Man]) {
        if let Some((real, holder)) = self.carries.take() {
            if let Some(h) = holder {
                men[h].a.carries = 0;
            }
            if let Some(r) = real {
                men[r].a.carries = 1;
            }
        }
        for (k, off, vel) in self.who.drain(..) {
            shift(&mut men[k], -off);
            men[k].vel = vel;
        }
    }
}

/// Whether `m` knows that there is a ball to be caught.
pub fn knows(m: &Man, o: &Order, p: &Play) -> bool {
    p.phase != LIVE || m.s.loose != 0 || o.takes.is_some() || o.reach.is_some()
}

/// Where somebody looks who isn't busy with a ball in the air.
/// `real`: where the ball is.
pub fn gaze(men: &mut [Man], i: usize, (pig, real): (&Pig, Vec3), p: &Play, o: &mut Order, rng: &mut Rng, dt: f32) {
    let m = &men[i];
    if p.phase != LIVE || !matches!(m.a.mode, UP | crate::LEAP) {
        return;
    }
    if m.s.loose != 0 && !matches!(pig.b.state, THROWN | LOOSE) {
        // It is up somewhere: they look for it. (They know where: where everybody looks.)
        (o.look, o.turns) = (Some(real), round(m, level(real - m.com)));
        return;
    }
    if m.a.carries != 0 {
        if m.a.job == Job::Passer as u32 && passes(p) && m.com.x < p.line + 0.3 && m.a.throws < 0.0 {
            scans(men, i, p, o, rng, dt);
        }
        return;
    }
    if m.a.team == 0 {
        with_the_ball(men, i, p, o, dt);
    } else {
        against_it(men, i, p, o, dt);
    }
}

/// To see something right behind somebody who runs, the chest comes round a little too (rad).
pub(crate) fn round(m: &Man, to: Vec3) -> f32 {
    let runs = level(m.vel);
    if runs.normalize_or_zero().dot(to.normalize_or_zero()) > -0.5 {
        return 0.0;
    }
    // (Round the way the head goes already.)
    let goes = runs.normalize_or_zero().cross(m.s.way()).y;
    let side = if goes.abs() > 0.25 { goes } else { runs.cross(to).y };
    if side > 0.0 { 0.70 } else { -0.70 }
}

fn head(m: &Man) -> Vec3 {
    m.b[HEAD].x.pos
}

/// The passer: from one receiver to the next, longer at each the slower he sees. The clever ones begin with the best one,
/// others from one side to the other.
fn scans(men: &mut [Man], i: usize, p: &Play, o: &mut Order, rng: &mut Rng, dt: f32) {
    let quick = 0.5 * (of(&men[i], VISION) + of(&men[i], AWARENESS));
    let smart = of(&men[i], INTELLIGENCE);
    let s = &mut men[i].s;
    s.dwells -= dt;
    let now = s.on.checked_sub(1).map(|k| k as usize);
    if s.dwells <= 0.0 || now.is_none() {
        let ago = s.ago;
        let mut best = (f32::MIN, None);
        for (k, x) in men.iter().enumerate().take(MEN) {
            if x.a.team != 0 || !can_catch(x, p) || Some(k) == now {
                continue;
            }
            // What he last knew of him, and how long he hasn't looked there.
            let worth = crate::seven::worth(men, i, x, p);
            let worth = smart * worth.max(-3.0) + 3.4 * ago[k].clamp(0.0, 1.4) + 1.8 * (1.0 - smart) * rng.f32() - 0.05 * (x.com.x - men[i].com.x).max(0.0) * (1.0 - smart);
            if worth > best.0 {
                best = (worth, Some(k));
            }
        }
        let s = &mut men[i].s;
        if let Some(k) = best.1 {
            s.on = k as u32 + 1;
        }
        s.dwells = 0.46 - 0.26 * quick;
    }
    let on = men[i].s.on.checked_sub(1).map(|k| k as usize).filter(|k| *k < men.len());
    if let Some(k) = on {
        o.look = Some(head(&men[k]));
    }
}

fn can_catch(x: &Man, p: &Play) -> bool {
    x.a.mode == UP && x.a.places > 0 && if p.drill == MATCH { crate::seven::eligible(x.a.slot) } else { x.a.job == Job::Receiver as u32 }
}

fn with_the_ball(men: &mut [Man], i: usize, p: &Play, o: &mut Order, dt: f32) {
    let carrier = men.iter().position(|x| x.a.carries != 0);
    let m = &men[i];
    if let Some(k) = o.block {
        o.look = Some(men[k].chest());
        return;
    }
    let past = carrier.is_some_and(|c| men[c].com.x > p.line + 0.3 || men[c].a.job != Job::Passer as u32);
    if m.a.job == Job::Blocker as u32 || past {
        // Whom he is there for, or whoever is in the way of the one with the ball.
        let k = men.iter().position(|x| x.is(m.a.mark) && x.a.team == 1 && x.a.mode != DOWN).or_else(|| crate::seven::foes(men, 0, m.com).map(|x| x.1));
        if let Some(k) = k.filter(|_| m.a.job != Job::Receiver as u32 || past) {
            o.look = Some(men[k].chest());
        }
        return;
    }
    let Some(c) = carrier.filter(|_| craft::runs(m, p)) else { return };
    if crate::eleven::meets(p) && m.a.slot == RUNNER {
        o.look = Some(men[c].chest());
        return;
    }
    let to = level(men[c].com - m.com);
    let runs = level(m.vel);
    let aware = of(m, AWARENESS);
    let last = m.a.next + 1 >= m.a.places;
    let away = runs.normalize_or_zero().dot(to.normalize_or_zero());
    let at = head(&men[c]) + Vec3::Y * 0.4;
    let round = round(m, to);
    if last && (away > -0.45 || runs.length() < 2.0 || m.a.places > 1) {
        // Out of his last break he looks for it all the way.
        (o.look, o.turns) = (Some(at), round);
        return;
    }
    // With his back to it: a look over the shoulder, and on. Who knows his route needs few and short ones; others look
    // for longer, and aren't as fast meanwhile.
    // (The deeper he is the more likely it is up already.)
    let deep = ((m.com.x - p.line - 9.0) / 10.0).clamp(0.0, 1.0);
    let s = &mut men[i].s;
    s.next -= dt;
    if s.next <= 0.0 {
        // (The first of it goes by turning round.)
        s.dwells = 0.62 - 0.24 * aware;
        s.next = s.dwells + if last { (0.42 + 0.40 * aware) * (1.0 - 0.65 * deep) } else { 0.30 + 1.3 * aware };
    }
    if s.dwells > 0.0 {
        s.dwells -= dt;
        (o.look, o.turns) = (Some(at), round);
        o.go *= 1.0 - 0.22 * (1.0 - aware);
    }
}

fn against_it(men: &mut [Man], i: usize, p: &Play, o: &mut Order, dt: f32) {
    let carrier = men.iter().position(|x| x.a.carries != 0);
    let m = &men[i];
    let Some(c) = carrier else { return };
    let behind = men[c].com.x < p.line + 0.3 && men[c].a.team == 0;
    let covers = behind && !believes(m) && matches!(m.a.job, j if j == Job::Cover as u32 || j == Job::Backer as u32 || j == Job::Deep as u32);
    let mark = men.iter().position(|x| x.is(m.a.mark));
    let at_ball = men[c].chest();
    if !covers {
        o.look = Some(at_ball);
        return;
    }
    if m.a.duty == cover::MAN && let Some(k) = mark {
        // On him. Only somebody who runs with him, near enough to feel him, has a look for the ball now and then.
        let r = &men[k];
        let gap = level(r.com - m.com).length();
        let with = gap < 1.5 && r.com.x > p.line + 7.0 && r.com.x < m.com.x + 0.6;
        let s = &mut men[i].s;
        s.next -= dt;
        s.dwells -= dt;
        if s.next <= 0.0 && with {
            (s.dwells, s.next) = (0.34, 1.35);
        }
        let peeks = s.dwells > 0.0;
        o.look = Some(if peeks { at_ball + Vec3::Y * 0.4 } else { head(&men[k]) });
        return;
    }
    // In a zone: at the passer, and round to whoever comes into it.
    let near = men.iter().enumerate().filter(|(_, x)| x.a.team == 0 && can_catch(x, p)).min_by(|a, b| {
        let far = |x: &Man| (x.com.z - m.a.zone[1]).abs() + 0.5 * (x.com.x - m.com.x).abs();
        far(a.1).total_cmp(&far(b.1))
    }).map(|x| x.0);
    let s = &mut men[i].s;
    s.next -= dt;
    s.dwells -= dt;
    if s.next <= 0.0 {
        (s.dwells, s.next) = (0.30, 0.95);
    }
    let aside = s.dwells > 0.0;
    o.look = Some(near.filter(|_| aside).map_or(at_ball + Vec3::Y * 0.4, |k| head(&men[k])));
}

/// Where the eyes of the one who defends find somebody's hands that go up for a ball they don't see themselves: at them.
pub fn plays_the_hands(men: &[Man], i: usize, p: &Play, o: &mut Order) {
    let m = &men[i];
    if p.phase != LIVE || m.a.team != 1 || m.s.loose == 0 || m.s.ball < 0.10 || !matches!(m.a.mode, UP | FALL) {
        return;
    }
    let Some(k) = men.iter().position(|x| x.is(m.a.mark)).filter(|k| m.s.ago[*k] <= 0.0) else { return };
    let r = &men[k];
    if r.a.catch != 0 && level(r.com - m.com).length() < 1.5 {
        let at = (r.b[crate::body::hand(0)].x.pos + r.b[crate::body::hand(1)].x.pos) * 0.5;
        (o.reach, o.swats) = (Some(at), true);
    }
}

// ---- What the person sees of it.

/// Whose eyes the person sees through: whoever they play, while a play is on.
fn own(w: &World, p: &Play) -> Option<(Id, Eyes, Vec3)> {
    (p.auto == 0 && p.phase == LIVE).then(|| through(w, p.human)).flatten()
}

fn through(w: &World, who: Id) -> Option<(Id, Eyes, Vec3)> {
    let e = Entity { index: who[0], generation: who[1] };
    let s = *w.get::<Eyes>(e)?;
    let at = w.query_ref::<(&Limb, &Transform)>().find(|(l, _)| l.of == who && l.limb == HEAD as u32)?.1.pos;
    Some((who, s, at))
}

/// Whether the person sees somebody, or something, that is there: nobody but whoever they play has to.
pub fn shows(w: &World, p: &Play, at: Vec3) -> bool {
    own(w, p).is_none_or(|(_, s, from)| s.covers(at - from) || level(at - from).length() < 0.1)
}

/// The cones as the picture shows them, and who is broken up outside of the person's own.
pub fn sights(w: &World, p: &Play) -> Sights {
    let cone = |(_, s, at): (Id, Eyes, Vec3), color: Vec3, light: f32| Cone { from: Vec2::new(at.x, at.z), way: Vec2::from_array(s.way), half: s.half, color, light, far: 26.0 };
    if p.phase != LIVE {
        return Sights::default();
    }
    let mine = own(w, p);
    let has = w.query_ref::<(Entity, &Athlete)>().find(|x| x.1.carries != 0).map(|x| id(x.0)).filter(|i| mine.as_ref().is_none_or(|m| m.0 != *i));
    let mut veiled = Vec::new();
    if let Some((me, ..)) = &mine {
        veiled.extend(w.query_ref::<(Entity, &Athlete)>().map(|x| x.0).filter(|e| id(*e) != *me));
        veiled.extend(w.query_ref::<(Entity, &crate::flight::Ball)>().map(|x| x.0));
    }
    Sights { own: mine.map(|m| cone(m, Vec3::new(1.0, 1.0, 1.0), 1.0)), other: has.and_then(|i| through(w, i)).map(|m| cone(m, Vec3::new(1.0, 0.80, 0.42), 0.8)), veiled }
}
