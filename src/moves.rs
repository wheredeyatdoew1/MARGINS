//! Changing direction: what agility makes of it. Nimble ones plant a foot and are off the other way; the others
//! go round in an arc, and those who ask too much of their feet at speed have to catch themselves first. And the
//! juke: a step that lies, then one that doesn't.

use crate::body::{Arm, CHEST, Intent, PELVIS, hand, shin, sign, thigh, wave};
use crate::grip::{self, Held, ON_BALL, id};
use crate::play::{ARMS, FOOLED, HITS, JUKES, LIVE, Man, Play, STUMBLES};
use crate::traits::{AGILITY, AWARENESS, COVERAGE, SECURITY, STRENGTH, TACKLING};
use crate::{Athlete, FALL, RISE, UP};
use glam::{Quat, Vec3};
use russet_core::components::Rng;
use russet_core::doll::DollShape;
use russet_core::muscle::{capped, level};

/// How nimble it is just now (0 to 1): what agility comes to in the feet. Most differ a lot here.
pub fn nimble(a: &Athlete) -> f32 {
    let x = ((a.live[AGILITY] - 42.0) / 53.0).clamp(0.0, 1.0);
    x * x * (3.0 - 2.0 * x)
}

/// What the feet of a body nobody holds give it (m/s^2, level), when it goes at `v` and wants to go at `go`.
pub fn steer(a: &Athlete, v: Vec3, go: Vec3) -> Vec3 {
    let q = nimble(a);
    let quick = a.live[AGILITY] / 99.0;
    let speed = v.length();
    let push = 10.5 + 8.5 * quick;
    if speed < 0.3 {
        return capped((go - v) * 14.0, a.spring * push);
    }
    let dir = v / speed;
    let mut goal = go;
    let fast = ((speed - 2.5) / 3.0).clamp(0.0, 1.0);
    let far = go.length();
    if fast > 0.0 && far > 1.5 {
        // Whoever can't plant and go keeps running and bends the way round.
        let (cos, side) = (dir.dot(go / far).clamp(-1.0, 1.0), dir.cross(go).y);
        let angle = libm::acosf(cos);
        if angle < 2.3 {
            let by = Quat::from_axis_angle(Vec3::Y, angle.min(0.55) * if side < 0.0 { -1.0 } else { 1.0 });
            let bent = by * dir * (speed * (1.0 - 0.10 * angle)).max(far.min(speed));
            goal = go.lerp(bent, (1.0 - q) * fast * (angle / 0.35).min(1.0));
        }
    }
    let err = (goal - v) * 14.0;
    let along = err.dot(dir);
    let across = err - dir * along;
    let on = if along > 0.0 { push * (1.0 - (0.085 * speed).min(0.72)) } else { 8.0 + 13.0 * q };
    let turn = push + (5.0 + 22.0 * q - push) * ((speed - 1.5) / 3.5).clamp(0.0, 1.0);
    dir * along.clamp(-a.spring * on, a.spring * on) + capped(across, a.spring * turn)
}

/// How fast up it leaves the ground when it goes over somebody (m/s): nimble ones clear a body that comes at their
/// knees, heavy ones hardly their own feet.
pub fn over(a: &Athlete) -> f32 {
    (2.35 + 1.55 * nimble(a) - 0.012 * (a.mass - 90.0)).clamp(1.9, 4.0)
}

// How a body catches itself.
/// Its weight goes on the old way without its feet: long steps after it, arms going round.
const LURCH: u32 = 0;
/// The planted foot goes from under it: down on a hand, and up again.
const SLIP: u32 = 1;
/// Many short steps that get it nowhere.
const CHOP: u32 = 2;

/// Seconds a lie takes to tell, and then the step that is meant.
pub fn tell(a: &Athlete) -> f32 {
    (0.21 - 0.10 * nimble(a)) * if a.jukes == STALL { 1.7 } else { 1.0 }
}
const GO: f32 = 0.15;
/// And how long it is carried on by it.
const ON: f32 = 0.22;

/// A step to one side, or a stop that isn't one.
const STEP: u32 = 0;
const STALL: u32 = 1;

/// What becomes of a juke asked for (`cut`), a turn too sharp for its feet, and all that goes on of either.
/// `men[i]`'s body is told by `n`.
pub fn feet(men: &mut [Man], i: usize, p: &mut Play, n: &mut Intent, rng: &mut Rng, dt: f32) {
    let m = &mut men[i];
    m.a.fooled = (m.a.fooled - dt).max(0.0);
    if m.a.mode != UP || !matches!(p.phase, LIVE) || n.held + n.legs_held > 0.0 || n.hangs > 0.0 {
        (m.a.reel, m.a.juke) = (0.0, -1.0);
        return;
    }
    let v = level(m.vel);
    let speed = v.length();
    let ahead = Vec3::new(m.a.ahead[0], 0.0, m.a.ahead[1]);
    let dir = if speed > 1.5 { v / speed } else { ahead };
    let q = nimble(&m.a);
    let cut = m.o.cut;
    if cut != Vec3::ZERO && m.a.juke < 0.0 && m.a.wait <= 0.0 && m.a.reel <= 0.0 {
        let across = Vec3::new(-dir.z, 0.0, dir.x);
        let (side, on) = (cut.dot(across), cut.dot(dir));
        let way = if on < -0.75 { dir } else { (across * if side < 0.0 { -1.0 } else { 1.0 } + dir * 0.45 * on.max(0.0)).normalize() };
        if on < -0.75 || side.abs() > 0.30 {
            m.a.jukes = if on < -0.75 { STALL } else { STEP };
            (m.a.juke, m.a.juked, m.a.juke_v) = (0.0, [way.x, way.z], speed);
            // The foot on the side of the lie comes down just when it is over.
            let right = Vec3::new(-ahead.z, 0.0, ahead.x);
            let k = if right.dot(way) * sign(0) < 0.0 { 0.0 } else { 0.5 };
            m.a.gait = (1.05 - 2.5 * tell(&m.a) - k).rem_euclid(1.0);
            p.tally[JUKES] += 1;
            fool(men, i, way, p, rng);
        }
    }
    let m = &mut men[i];
    if m.a.juke >= 0.0 {
        juke(m, n, dir, p, rng, dt);
    }
    // A turn sharper than its feet are good for, at speed: some are off balance for a while.
    let want = level(n.go);
    let angle = if want.length() > 2.0 && speed > 0.5 { want.angle_between(v) } else { 0.0 };
    if angle < 0.45 || speed < 2.5 {
        m.a.turned = 0;
    }
    if m.a.turned == 0 && m.a.reel <= 0.0 && m.a.juke < 0.0 && speed > if m.a.bitten > 0.0 { 3.2 } else { 4.5 } && angle > 0.9 {
        m.a.turned = 1;
        let load = speed / 8.5 * (0.40 + 0.60 * ((angle - 0.7) / 1.6).min(1.0)) * if m.a.bitten > 0.0 { 1.6 } else { 1.0 };
        stagger(&mut m.a, load, q, angle, dir, p, rng);
    }
    m.a.bitten = (m.a.bitten - dt).max(0.0);
    if m.a.reel > 0.0 {
        reel(m, n, speed, dt);
    }
}

/// Whether what it asks of its feet (`load`, about 0 to 1) is too much for them, and by how much.
fn stagger(a: &mut Athlete, load: f32, q: f32, angle: f32, dir: Vec3, p: &mut Play, rng: &mut Rng) {
    let over = ((load - 0.42 - 0.75 * q) * 1.6).min(0.8);
    let (roll, how, long) = (rng.f32(), rng.f32(), rng.f32());
    if roll >= over {
        return;
    }
    a.reels = 0.36 + 0.30 * over + 0.30 * long;
    a.reel = a.reels;
    a.reeled = [dir.x, dir.z];
    a.reel_how = if angle > 2.1 { if how < 0.65 { LURCH } else { CHOP } } else if how < 0.45 { SLIP } else if how < 0.75 { LURCH } else { CHOP };
    a.footing = (a.footing * 0.75).min(0.8);
    p.tally[STUMBLES] += 1;
}

/// Catching itself.
fn reel(m: &mut Man, n: &mut Intent, speed: f32, dt: f32) {
    m.a.reel = (m.a.reel - dt).max(0.0);
    let u = 1.0 - m.a.reel / m.a.reels.max(0.1);
    // Quickly into it, slowly out.
    let much = (u * 5.0).min(1.0) * (1.6 * (1.0 - u)).min(1.0);
    let old = Vec3::new(m.a.reeled[0], 0.0, m.a.reeled[1]);
    let new = level(n.go).normalize_or(old);
    let right = Vec3::new(-m.a.ahead[1], 0.0, m.a.ahead[0]);
    let t = m.a.reels - m.a.reel;
    let free = |k: usize| m.a.carries == 0 || m.a.side != k as u32;
    let from = |k: usize| m.chest() + right * sign(k) * 0.24 + Vec3::Y * 0.10;
    n.slips = much * [0.62, 0.70, 0.55][m.a.reel_how as usize % 3];
    match m.a.reel_how {
        LURCH => {
            n.go = n.go.lerp(old * speed * 0.72, much);
            n.lean += old * 0.62 * much;
            n.low = n.low.max(0.55 * much);
            for k in (0..2).filter(|k| free(*k)) {
                let w = 2.1 * t + 0.5 * k as f32;
                let at = from(k) + right * sign(k) * (0.34 + 0.10 * wave(w)) + (old * wave(w) + Vec3::Y * wave(w + 0.25)) * 0.34;
                n.arms[k] = Arm { at: Some(at), tone: 1.2, firm: 1.2 };
            }
        }
        SLIP => {
            n.go = n.go.lerp(old * speed * 0.55 + new * 1.0, much);
            n.lean += new * 0.70 * much;
            n.low = n.low.max(1.0 * much);
            let inner = if right.dot(new) * sign(0) > 0.0 { 0 } else { 1 };
            for k in (0..2).filter(|k| free(*k)) {
                let at = if k == inner { level(m.com) + new * 0.62 + Vec3::Y * 0.08 } else { from(k) - new * 0.42 + Vec3::Y * 0.22 };
                n.arms[k] = Arm { at: Some(from(k).lerp(at, much)), tone: 1.3, firm: 1.3 };
            }
        }
        _ => {
            n.go = n.go.lerp(old * speed * 0.50, much);
            n.lean += (old * 0.14 - new * 0.10) * much;
            n.low = n.low.max(0.45 * much);
            n.chops = much;
            for k in (0..2).filter(|k| free(*k)) {
                let at = from(k) + right * sign(k) * 0.36 + Vec3::Y * (0.10 + 0.10 * wave(3.0 * t + 0.5 * k as f32));
                n.arms[k] = Arm { at: Some(at), tone: 1.0, firm: 1.0 };
            }
        }
    }
}

/// How long a shoulder goes for whoever is there (s), and how hard it drives.
const BOOM: f32 = 0.36;

/// A shoulder thrown at somebody: the legs drive it, whoever it meets gets what the two of them bring along, and
/// whoever it misses is gone while its owner is still on the way. `half`: half as deep as each man's chest is.
pub fn boom(men: &mut [Man], i: usize, grips: &mut [Held], p: &mut Play, half: &[f32], rng: &mut Rng, dt: f32) {
    // While they still come at each other it can put itself right a little, as quick as its feet are.
    let to = |f: &Man| level(f.com + (f.vel - men[i].vel) * 0.08 - men[i].com);
    // (A low one is for whoever has the ball, a high one for whoever is nearest.)
    let prey = |f: &Man| men[i].a.boom_low > 0.5 && f.a.carries != 0;
    let foe = men.iter().filter(|f| f.a.team != men[i].a.team && f.a.mode == UP && men[i].a.boom >= 0.0 && men[i].a.boom < 0.24 && men[i].a.boomed == 0)
        .map(|f| (to(f), prey(f))).filter(|x| x.0.length() < 2.4 + x.1 as u32 as f32).min_by(|a, b| b.1.cmp(&a.1).then(a.0.length().total_cmp(&b.0.length()))).map(|x| x.0);
    let m = &mut men[i];
    if let Some(d) = foe {
        let (d, way) = (d.normalize_or_zero(), Vec3::new(m.a.boom_way[0], 0.0, m.a.boom_way[1]));
        if d.dot(way) > 0.55 {
            let way = (way + (d - way) * (4.0 + 5.0 * m.a.live[crate::traits::AGILITY] / 99.0) * dt).normalize_or(way);
            m.a.boom_way = [way.x, way.z];
        }
    }
    if let Some(low) = m.o.boom.filter(|_| m.a.boom < 0.0 && m.a.wait <= 0.0 && m.a.mode == UP && m.a.footing > 0.3) {
        let way = m.o.boom_way.normalize_or(Vec3::new(m.a.ahead[0], 0.0, m.a.ahead[1]));
        (m.a.boom, m.a.boom_low, m.a.boomed, m.a.boom_way) = (0.0, low as u32 as f32, 0, [way.x, way.z]);
        m.a.juke = -1.0;
    }
    if m.a.boom < 0.0 {
        return;
    }
    m.a.boom += dt;
    if m.a.boomed == 2 && m.a.boom > BOOM && m.a.boom < BOOM + 0.45 && m.a.mode == UP {
        // On over them, knees up.
        m.a.jolt = 0.0;
        return;
    }
    let way = Vec3::new(m.a.boom_way[0], 0.0, m.a.boom_way[1]);
    let low = m.a.boom_low > 0.5;
    if m.a.boom > BOOM || !matches!(m.a.mode, UP) {
        if m.a.boomed == 0 && m.a.mode == UP {
            // All that for nobody: it runs on after its own shoulder.
            (m.a.reels, m.a.reel, m.a.reeled, m.a.reel_how) = (0.55, 0.55, m.a.boom_way, LURCH);
            m.a.footing = m.a.footing.min(0.6);
        }
        (m.a.boom, m.a.wait) = (-1.0, if m.a.boomed == 0 { 1.0 } else { 0.5 });
        return;
    }
    let strong = m.a.live[STRENGTH] / 99.0;
    let gone = m.a.boomed != 0;
    m.n.go = way * level(m.vel).length().max(crate::body::top_speed(&m.a)) * (1.0 - m.a.drag);
    m.n.kick = if gone { way * 3.0 } else { way * (8.0 + 7.0 * strong) };
    let share = if gone { 0.25 } else { 1.0 };
    m.n.lean += way * if low { 0.62 } else if gone { -0.12 } else { 0.16 };
    m.n.low = if low { 0.95 } else { 0.30 } * share;
    m.n.twist += 0.40 * m.a.bend;
    m.n.face = way;
    // Arms in, elbows out: nothing is held.
    let right = Vec3::new(-m.a.ahead[1], 0.0, m.a.ahead[0]);
    for k in (0..2).filter(|k| m.a.carries == 0 || m.a.side != *k as u32) {
        m.n.arms[k] = Arm { at: Some(m.chest() + way * 0.26 - right * sign(k) * 0.06 - Vec3::Y * 0.02), tone: 1.4, firm: 2.0 };
    }
    if gone {
        return;
    }
    let (team, at, hips) = (m.a.team, m.chest(), m.b[PELVIS].x.pos);
    let hit = men.iter().enumerate().filter(|(_, f)| f.a.team != team && matches!(f.a.mode, UP | RISE)).map(|(k, f)| {
        let to = if low { f.b[PELVIS].x.pos - hips } else { f.chest() - at };
        (k, level(to), to.y.abs())
    }).filter(|(k, d, up)| *up < 0.75 && d.dot(way) > 0.20 * d.length() && d.length() < half[i] + half[*k] + 0.36).min_by(|a, b| a.1.length().total_cmp(&b.1.length()));
    let Some((k, d, _)) = hit else { return };
    let d = d.normalize_or(way);
    let (m, f) = (&men[i], &men[k]);
    let closing = (level(m.vel) - level(f.vel)).dot(d).max(0.0);
    let with = |a: &Athlete| if a.carries != 0 { a.live[STRENGTH] } else { 0.65 * a.live[TACKLING] + 0.35 * a.live[STRENGTH] } / 99.0;
    let mine = m.a.mass * (1.6 + closing) * (0.45 + 0.85 * with(&m.a));
    let braced = f.a.footing * (1.0 + 0.8 * (f.a.boom >= 0.0) as u32 as f32) * (1.0 + 0.35 * (-level(f.vel).dot(d)).max(0.0) / 5.0);
    let theirs = f.a.mass * 4.6 * (0.45 + 0.85 * with(&f.a)) * braced;
    let much = (mine / theirs.max(50.0)).clamp(0.25, 2.2);
    let push = (0.9 + 1.35 * much) * (0.55 + 0.45 * (closing / 5.0).min(1.4));
    let both = m.a.mass + f.a.mass;
    // Run over is run past: they go to the side they were a little on already, out from under his feet.
    let across = Vec3::new(-way.z, 0.0, way.x);
    let side = if d.dot(across).abs() > 0.04 { d.dot(across).signum() } else { m.a.bend };
    let off = if m.a.carries != 0 { (d + across * side * 0.95).normalize() } else { d };
    let (dv_f, dv_m) = (off * push * 2.0 * m.a.mass / both + Vec3::Y * 0.35 * much, -d * push * (1.3 - 0.35 * much).clamp(0.45, 1.1) * f.a.mass / both);
    let turn = Vec3::Y.cross(d) * (0.8 * push);
    let com = f.com;
    let mine_ = id(m.e);
    let f = &mut men[k];
    for (l, x) in f.b.iter_mut().enumerate() {
        let legs = [thigh(0), thigh(1), shin(0), shin(1)].contains(&l);
        // High ones go over backwards, low ones have their legs taken.
        let share = if low { if legs { 1.7 } else { 0.55 } } else if l == CHEST { 1.25 } else { 1.0 };
        x.v.lin += dv_f * share + if low { Vec3::ZERO } else { turn.cross(x.x.pos - com) };
        if !low {
            x.v.ang += turn;
        }
    }
    f.a.footing = (f.a.footing - if low { 0.75 } else { 0.62 } * much).max(0.0);
    f.a.jolt += 2.2 * much;
    if much > 1.15 {
        // Off their feet, there and then.
        (f.a.plant, f.a.air) = (0.0, 1.0);
    }
    f.a.foe = mine_;
    let f = &men[k];
    if f.a.carries != 0 {
        // The ball too, more often out of one hand than out of two.
        let good = f.a.live[SECURITY] / 99.0;
        let odds = if p.eleven != 0 { 0.05 } else { 0.10 } * (much - 0.55).max(0.0) * (1.55 - good) * if low { 0.4 } else { 1.0 } * if f.o.protect { 0.30 } else if f.o.stiff != Vec3::ZERO { 1.7 } else { 1.0 };
        if rng.f32() < odds {
            grips.iter_mut().filter(|x| x.g.by == id(f.e) && x.g.kind != grip::ON_PLAYER).for_each(|x| x.g.left = 0.0);
        }
    }
    if f.a.carries == 0 && grips.iter().any(|x| x.g.by == id(f.e) && x.g.kind == grip::ON_BALL) {
        // It is in their hands, but it isn't theirs yet: that is when it comes out.
        let loose = (1.05 - grip::slack(&f.a, f.o.crowd.min(1.0))).max(0.0);
        if rng.f32() < 2.4 * loose * (much - 0.25).max(0.0) * if low { 0.6 } else { 1.0 } {
            grips.iter_mut().filter(|x| x.g.by == id(f.e) && x.g.kind != grip::ON_PLAYER).for_each(|x| x.g.left = 0.0);
        }
    }
    // Whoever they are up against comes loose from whoever runs through them.
    if men[i].a.carries != 0 {
        let who = id(men[k].e);
        grips.iter_mut().filter(|x| x.g.by == who && x.g.kind == grip::ON_PLAYER).for_each(|x| x.g.left -= 0.75 * much);
        men[k].a.sore = [if much > 1.0 { 0.9 } else { 0.22 * much }; 2];
    }
    let foe = id(men[k].e);
    let m = &mut men[i];
    for x in m.b.iter_mut() {
        x.v.lin += dv_m;
    }
    m.a.boomed = if much > 1.0 { 2 } else { 1 };
    m.a.foe = foe;
    if much > 1.0 {
        // (Whoever comes out on top was braced for it.)
        (m.a.footing, m.a.jolt) = (m.a.footing.max(0.88), 0.0);
        if m.a.carries != 0 {
            m.a.boom_way = [way.x - across.x * side * 0.30, way.z - across.z * side * 0.30];
        }
    } else {
        m.a.footing = (m.a.footing - 0.34 / much).max(0.15);
        m.a.jolt += 0.8;
    }
    p.tally[HITS] += 1;
}

/// A hand held out that has met somebody keeps them away, as well as the arm behind it can.
pub fn stiff(men: &mut [Man], i: usize, shapes: &[&DollShape], p: &mut Play, dt: f32) {
    let m = &men[i];
    if m.o.stiff == Vec3::ZERO || m.a.carries == 0 || m.a.mode != UP {
        return;
    }
    let k = 1 - m.a.side.min(1) as usize;
    let mine = grip::line(&shapes[i].limbs[hand(k)], &m.b[hand(k)]);
    let team = m.a.team;
    let met = (0..men.len()).filter(|j| men[*j].a.team != team && matches!(men[*j].a.mode, UP | FALL | crate::LEAP) && level(men[*j].com - men[i].com).length() < 1.6).find(|j| {
        [CHEST, crate::body::HEAD, crate::body::arm(0), crate::body::arm(1)].iter().any(|l| grip::touch(mine, &shapes[*j].limbs[*l], &men[*j].b[*l]).2 < 0.045)
    });
    let Some(j) = met else { return };
    let (me, foe) = (&men[i], &men[j]);
    let (strong, holds) = (me.a.live[STRENGTH] / 99.0, foe.a.live[TACKLING] / 99.0);
    let d = level(foe.com - me.com).normalize_or(m.o.stiff);
    let power = (4.0 + 10.0 * strong - 5.0 * holds).max(1.0) * me.a.mass / (0.5 * (me.a.mass + foe.a.mass));
    let (mf, mm) = (foe.a.mass, me.a.mass);
    let first = foe.a.foe != id(me.e) || foe.a.sore[0] <= 0.0;
    let mine = id(me.e);
    let f = &mut men[j];
    for x in f.b.iter_mut() {
        x.v.lin += d * power * dt;
    }
    f.a.footing = (f.a.footing - (0.3 + 1.6 * strong - holds).max(0.1) * dt * 1.6).max(0.0);
    f.a.sore = f.a.sore.map(|s| s.max(0.02 + 0.05 * strong));
    f.a.foe = mine;
    for x in men[i].b.iter_mut() {
        x.v.lin -= d * power * 0.45 * mf / mm * dt;
    }
    p.tally[ARMS] += first as u32;
}

/// Which grips are on the ball of `who`, by hand.
pub fn hands_on(grips: &[Held], who: crate::Id) -> [bool; 2] {
    [0, 1].map(|k| grips.iter().any(|x| x.g.by == who && x.g.kind == ON_BALL && x.g.side == k))
}

/// A juke that is under way: the lie, then the step.
fn juke(m: &mut Man, n: &mut Intent, dir: Vec3, p: &mut Play, rng: &mut Rng, dt: f32) {
    let q = nimble(&m.a);
    let speed = m.a.juke_v;
    m.a.juke += dt;
    let (t, lie) = (m.a.juke, tell(&m.a));
    let way = Vec3::new(m.a.juked[0], 0.0, m.a.juked[1]);
    let right = Vec3::new(-m.a.ahead[1], 0.0, m.a.ahead[0]);
    let keeps = 0.62 + 0.30 * q;
    let side = (1.9 + 4.3 * q) * m.a.spring.min(1.1);
    if t < lie {
        let u = (2.0 * t / lie).min(1.0);
        if m.a.jukes == STALL {
            n.go = dir * speed * 0.55;
            (n.low, n.chops) = (0.42 * u, 0.7 * u);
            n.lean -= dir * 0.20 * u;
        } else {
            n.go = dir * speed * keeps;
            n.kick = way * -(2.0 + 4.0 * q);
            n.lean -= way * (0.26 + 0.20 * q) * u;
            n.twist += 0.50 * right.dot(way) * u;
            n.low = 0.32 * u;
        }
    } else if t >= lie + GO && t < lie + GO + ON && m.a.jukes == STEP {
        n.go = n.go.normalize_or(dir) * speed * keeps + way * side;
        n.lean += way * 0.10;
    } else if t < lie + GO {
        // Off the planted foot.
        let burst = if m.a.jukes == STALL { (1.6 + 2.4 * q) * m.a.spring.min(1.1) } else { side };
        n.go = if m.a.jukes == STALL { way * speed } else { dir * speed * keeps };
        n.kick = way * burst / GO;
        n.lean += way * (0.24 + 0.14 * q);
        n.low = 0.30;
    } else {
        m.a.juke = -1.0;
        m.a.wait = 0.95 - 0.60 * q;
        // (It asked for it.)
        let load = speed / 8.5 * 0.74;
        stagger(&mut m.a, load, q, 1.2, (dir + way).normalize(), p, rng);
    }
}

/// Whoever is near and looks for it may go with the lie. The better the feet that tell it, the more do; those who
/// see it coming don't.
fn fool(men: &mut [Man], i: usize, way: Vec3, p: &mut Play, rng: &mut Rng) {
    let (q, lie, stall) = (nimble(&men[i].a), tell(&men[i].a), men[i].a.jukes == STALL);
    let (at, team, me) = (level(men[i].com), men[i].a.team, crate::grip::id(men[i].e));
    let person = (p.auto == 0).then_some(p.human);
    for m in men.iter_mut().filter(|m| m.a.team != team && m.a.mode == UP) {
        let roll = rng.f32();
        let far = level(m.com - at).length();
        if far > 6.0 || person == Some(crate::grip::id(m.e)) || m.a.reel > 0.0 {
            continue;
        }
        // (From too far away there is time to see through it, from too near none to fall for it.)
        let near = if far < 1.3 { 0.45 } else { ((6.5 - far) / 2.5).min(1.0) };
        let sees = 0.6 * m.a.live[AWARENESS].max(m.a.live[COVERAGE]) / 99.0 + 0.25 * nimble(&m.a);
        let falls = ((0.12 + 0.85 * q - 0.60 * sees) * near).clamp(0.03, 0.90);
        if roll < falls {
            m.a.fooled = lie + 0.04 + 0.22 * falls * (1.3 - sees);
            m.a.bitten = m.a.fooled + 0.6;
            // The other way than the step goes; a stall stops them where they are.
            m.a.fake = if stall { [0.0; 2] } else { [-way.x, -way.z] };
            m.a.foe = me;
            p.tally[FOOLED] += 1;
        }
    }
}
