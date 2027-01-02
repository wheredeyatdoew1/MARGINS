//! What everyone on the field wants to do: read from the pad, or thought up by themselves. An
//! [`Order`] asks the body for something and never gets more than the body can do.

use crate::body::top_speed;
use crate::moves::{nimble, steer};
use crate::body::CHEST;
use crate::flight::{self, LOOSE, THROWN};
use crate::moves;
use crate::grip::id;
use crate::play::{LIVE, MATCH, Man, OPEN_FIELD, OVER, Pig, Play, SET, WIDE, passes};
use crate::{cover, craft, eleven, kicks, seven, temper};
use crate::traits::{AGILITY, AWARENESS, Job, TACKLING, VISION};
use crate::{A, AIMS, ARM, B, BOOM, DIVE, LATERAL, LOW, DOWN, Id, JUKE_LEFT, JUKE_RIGHT, JUMP, LB, Pad, RB, SWITCH, X, Y};
use glam::{Quat, Vec3};
use russet_core::components::Rng;
use russet_core::muscle::{capped, level};

/// How long after the snap whoever has the ball behind the line stays on the ground, whatever is pressed (s).
pub const STAYS: f32 = 2.0;

#[derive(Debug, Clone, Copy, Default)]
pub struct Order {
    /// Where to, how fast (m/s), and which way to look (zero: where it goes).
    pub go: Vec3,
    pub face: Vec3,
    pub sprint: bool,
    /// Legs that keep driving against hands that hold.
    pub churn: bool,
    /// The ball held out to this one (by number), and arms open to get it from that one.
    pub gives: Option<usize>,
    pub takes: Option<usize>,
    /// A sudden twist against every hand on it.
    pub shed: bool,
    pub cut: Vec3,
    /// An arm held out against whoever comes from there.
    pub stiff: Vec3,
    /// Both arms round the ball.
    pub protect: bool,
    /// Arms out for this one (by number).
    pub wrap: Option<usize>,
    pub lets_go: bool,
    /// Off the ground, that much faster; and whether that is a dive.
    pub leap: Vec3,
    /// The chest further round than the hips, for a ball from there (rad).
    pub turns: f32,
    /// In how long it means to be off the ground for a ball, and how fast then.
    pub hop: Option<[f32; 2]>,
    pub dives: bool,
    /// Through the air that way, now or as soon as its feet are good for it.
    pub dive: Vec3,
    /// Back bent and hands down for a ball (0 to 1), and down under one ([`crate::low`]: which way).
    pub dips: f32,
    pub slides: u32,
    /// A shoulder that way (true: at the knees).
    pub boom: Option<bool>,
    pub boom_way: Vec3,
    /// The ball in both hands in front of the chest, ready to throw.
    pub holds: bool,
    /// Over whoever is low in front of it, knees up.
    pub hurdles: bool,
    pub low: f32,
    pub lean: Vec3,
    /// Hands against this one (by number), and somebody lies on it.
    pub shove: Option<usize>,
    pub pinned: bool,
    /// It stays down until somebody beside it is up, and rolls out of their way.
    pub waits: bool,
    pub room: Vec3,
    /// Because somebody scored ([`crate::party`]).
    pub party: Option<crate::party::Pose>,
    /// What it does while nothing is asked of it ([`crate::idle`]).
    pub idle: Option<crate::idle::Idle>,
    /// A push against this one (by number), to get away from them.
    pub parts: Option<usize>,
    /// Hands on the chest of this one (by number), to keep them off or get past them.
    pub block: Option<usize>,
    /// A hand at the ball, to knock it away.
    pub swats: bool,
    /// How much somebody else is in the way of its hands at a catch (0 to 1).
    pub crowd: f32,
    /// Opens the hands round the ball.
    pub drops: bool,
    /// A finger on the end of a ball that stands there for a foot, and hands off one that is on its way.
    pub tees: Option<Vec3>,
    pub leaves: bool,
    /// Hands up towards something that comes, and something to look at (where they are).
    pub reach: Option<Vec3>,
    pub look: Option<Vec3>,
    /// To whom, how hard (0 to 1), how far beside him.
    pub throw: Option<(Id, f32, [f32; 2])>,
    /// Underarm to this one (by number), at once ([`crate::toss`]).
    pub toss: Option<usize>,
    /// A fist at the ball that whoever is in front has ([`crate::moves::punch`]).
    pub punch: Option<usize>,
}

/// Where `m` will be in `t` seconds if they keep to their way (the feet).
pub fn ahead_of(m: &Man, t: f32) -> Vec3 {
    let mut at = Vec3::new(m.com.x, 0.0, m.com.z);
    let mut v = level(m.vel);
    if m.a.places == 0 || m.a.next >= m.a.places {
        return at + v * t;
    }
    // Along what is left of it, as it runs it.
    let pace = 0.93 * top_speed(&m.a);
    let mut next = m.a.next as usize;
    let dt = 0.05f32;
    let mut left = t;
    while left > 0.0 {
        let h = dt.min(left);
        let (go, done) = along(m, next, at, pace);
        if done && next + 1 < m.a.places as usize {
            next += 1;
        }
        let dv = steer(&m.a, v, go) * h;
        v += capped(dv, (go - v).length());
        at += v * h;
        left -= h;
    }
    at
}

/// The speed that takes `m` from `at` towards its place `next`; true once it is there.
pub(crate) fn along(m: &Man, next: usize, at: Vec3, pace: f32) -> (Vec3, bool) {
    let p = m.a.path[next.min(3)];
    let d = Vec3::new(p[0], 0.0, p[1]) - at;
    let far = d.length();
    let last = next + 1 >= m.a.places as usize;
    // (Whoever doesn't turn well slows down before a corner, a little.)
    let sharp = if last { 0.0 } else {
        let q = m.a.path[(next + 1).min(3)];
        1.0 - d.normalize_or_zero().dot(Vec3::new(q[0] - p[0], 0.0, q[1] - p[1]).normalize_or_zero())
    };
    let slow = 1.0 - 0.22 * sharp * (1.0 - nimble(&m.a)) * (1.0 - far / 4.0).max(0.0);
    // (Only a route that comes back stops where it ends.)
    let v = d.normalize_or_zero() * if last && (crate::craft::settles(&m.a, -99.0) || far < 0.8) { pace.min(far * 2.5) } else { pace * slow };
    (v, far < if last { 0.5 } else { 1.1 })
}

/// The nearest one of the other team who is on their feet: (who, how far).
fn nearest(men: &[Man], i: usize) -> Option<(usize, f32)> {
    let me = &men[i];
    men.iter().enumerate().filter(|(_, m)| m.a.team != me.a.team && m.a.mode != DOWN).map(|(k, m)| (k, level(m.com - me.com).length())).fold(None, |b: Option<(usize, f32)>, x| if b.is_none_or(|b| x.1 < b.1) { Some(x) } else { b })
}

fn carrier(men: &[Man]) -> Option<usize> {
    men.iter().position(|m| m.a.carries != 0)
}

/// What a person asks for.
pub fn by_hand(men: &mut [Man], i: usize, pig: &Pig, p: &mut Play, pad: &Pad, fresh: u32, dt: f32) -> Order {
    // (After the play they are themselves, but go where they are told.)
    let mut o = if p.phase == OVER { temper::after(men, i, p, dt) } else { Order::default() };
    let (go, aim) = (Vec3::new(pad.go[0], 0.0, pad.go[1]), Vec3::new(pad.aim[0], 0.0, pad.aim[1]));
    let go = go * (1.0 / go.length().max(1.0));
    let on = |b: u32| pad.buttons & b != 0;
    if p.drill == MATCH && p.phase == SET && p.side == 0 {
        // Another play, while they stand there.
        if p.kick != 0 {
            kicks::aim(p, pad, dt);
        }
        let by = (fresh & (JUKE_RIGHT | RB) != 0) as i32 - (fresh & (JUKE_LEFT | LB) != 0) as i32;
        if by != 0 && p.talks == 0 {
            seven::call(men, p, by);
        }
        return o;
    }
    // Somebody else of theirs: whoever is nearest to the ball, or the next one along while they line up.
    if p.drill == MATCH && fresh & SWITCH != 0 && men[i].a.carries == 0 && p.phase != OVER {
        let next = if p.phase == SET { (1..men.len()).map(|d| (i + d) % men.len()).find(|k| men[*k].a.team == men[i].a.team) } else { other(men, i, pig) };
        if let Some(k) = next {
            p.human = id(men[k].e);
        }
        return o;
    }
    let m = &men[i];
    let flat_out = top_speed(&m.a);
    o.sprint = pad.run > 0.3;
    let pace = flat_out * (0.60 + 0.40 * pad.run.min(1.0));
    if p.phase == OVER && go.length() > 0.3 {
        (o.go, o.face) = (go * 2.4, Vec3::ZERO);
    }
    if p.phase != LIVE {
        return o;
    }
    // Away with it, to whoever is nearest: at once, whatever else he is doing.
    let toss = if fresh & (LATERAL | LB) != 0 && (fresh & LATERAL != 0 || !eleven::meets(p) && !crate::design::offers(p) && !crate::design::gives(p)) && crate::toss::can(m, p) { crate::toss::to_whom(men, i, p) } else { None };
    if toss.is_some() {
        return Order { toss, go: go * pace, churn: o.sprint, sprint: o.sprint, ..Default::default() };
    }
    if p.kick != 0 && let Some(o) = kicks::by_hand(men, i, pig, p, pad, fresh, dt) {
        return o;
    }
    let m = &men[i];
    let ahead = Vec3::new(m.a.ahead[0], 0.0, m.a.ahead[1]);
    let look = Vec3::new(pad.look[0], 0.0, pad.look[1]).normalize_or_zero();
    o.go = go * pace;
    if look != Vec3::ZERO {
        // They turn the way the person looks, as quickly as their feet let them; flat out the hips go with the run, and
        // whoever runs sideways or backwards isn't as fast.
        let run = go.normalize_or_zero();
        let across = run.dot(ahead);
        o.go *= if go.length() > 0.1 { 0.66 + 0.34 * ((across + 0.35) / 1.10).clamp(0.0, 1.0) } else { 1.0 };
        let most = if o.sprint && m.a.job != Job::Passer as u32 { 0.75f32 } else { 3.2 };
        let turn = libm::atan2f(run.cross(look).y, run.dot(look));
        o.face = if run == Vec3::ZERO || turn.abs() <= most { look } else { Quat::from_axis_angle(Vec3::Y, most * turn.signum()) * run };
    }
    // The same button for a shoulder and for hands up: a shoulder where there is somebody with the ball to put it into.
    let foe = carrier(men).filter(|c| men[*c].a.team != m.a.team).map(|c| level(men[c].com - m.com).length());
    let up = m.a.carries == 0 && (on(BOOM) || on(B)) && foe.is_none_or(|x| x > SHOULDER) && m.a.boom < 0.0;
    if up {
        o.reach = Some(pig.t.pos);
    }
    let boom = if fresh & BOOM != 0 && !up { Some(false) } else if fresh & LOW != 0 { Some(true) } else { None };
    // (It counts from the moment it is snapped, not only once he has it.)
    let has = m.a.carries != 0 || m.a.team == 0 && m.a.slot == p.taker && crate::snap::pending(p);
    let keeps = has && p.clock > 0.08 && fresh & (JUMP | LB) != 0;
    // The button that keeps the ball is the one that jumps: behind the line not for the first moments, nor with that press.
    let firm = m.a.team == 0 && p.kick == 0 && (m.a.slot == 0 || m.a.slot == p.taker) && m.com.x < p.line && (p.clock < STAYS || keeps && (eleven::meets(p) || crate::design::gives(p) || crate::design::offers(p)));
    if has && m.a.slot == 0 && eleven::meets(p) {
        // On a run he finds the runner by himself. Before the ball is gone the person can throw it, or keep it.
        let throws = crate::design::to(p).into_iter().any(|t| fresh & t.0 != 0 && t.0 != Y) || fresh & Y != 0 && fresh & JUMP == 0;
        let throws = throws && !eleven::only_runs(p);
        if keeps || throws && m.a.carries != 0 && p.clock > 0.15 {
            p.keeps = if throws { eleven::PULLS } else { eleven::KEEPS };
        } else if m.a.carries != 0 && let Some(o) = eleven::gives(men, i, p, true) {
            return o;
        }
    }
    let offers = crate::design::offers(p);
    if has && (offers || crate::design::gives(p)) && let Some(d) = crate::design::of(p) {
        // (The same in a drawn play: he gives it away by himself, unless the person keeps it, or throws it.)
        let throws = offers && m.a.carries != 0 && p.clock > 0.15 && crate::design::to(p).into_iter().any(|t| fresh & t.0 != 0 && t.1 != crate::design::NONE && (t.0 != Y || fresh & JUMP == 0));
        if offers && (keeps || throws) {
            (p.faked, p.staged) = (1, p.clock);
        } else if keeps {
            p.stage = crate::design::OFF;
        } else if m.a.carries != 0 && !crate::snap::pending(p) && let Some(o) = crate::design::holds(men, i, p, d, &mut Rng::stream(p.count as u64, "hand"), true) {
            return o;
        }
    }
    let m = &men[i];
    if m.a.carries != 0 {
        o.churn = o.sprint;
        // A juke to its own left or right; in somebody's hands, a spin out of them.
        let side = (fresh & JUKE_RIGHT != 0) as i32 - (fresh & JUKE_LEFT != 0) as i32;
        if side != 0 && m.n.held > 0.0 {
            o.shed = m.a.wait <= 0.0;
        } else if side != 0 {
            let way = if level(m.vel).length() > 1.5 { level(m.vel).normalize() } else { Vec3::new(m.a.ahead[0], 0.0, m.a.ahead[1]) };
            o.cut = Vec3::new(-way.z, 0.0, way.x) * side as f32;
        }
        // (Past the line it is too late for a throw, and there is a flag for it; with keys that only throw he can all the same.)
        let late = fresh & AIMS != 0 || p.button != 0 || m.a.throws >= 0.0;
        if m.a.job == Job::Passer as u32 && passes(p) && p.kick == 0 && (m.com.x < p.line - if p.drill == MATCH { 0.1 } else { 0.5 } && p.passed == 0 || late && p.drill == MATCH) {
            // In the pocket: a button each throws to somebody, the ball ready in both hands until he runs.
            if look == Vec3::ZERO {
                o.face = Vec3::X;
            }
            o.holds = !(o.sprint && go.length() > 0.5);
            if aim.length() > 0.6 && m.a.wait <= 0.0 {
                if m.n.held > 0.0 { o.shed = true } else { o.cut = aim.normalize() }
            }
            if fresh & JUMP != 0 && !firm {
                // Over somebody when he runs, else straight up: he can throw from up there, too.
                if level(m.vel).length() > 3.5 { o.hurdles = true } else { o.leap = Vec3::Y * jump(m) }
            }
            if p.button == 0 && let Some((b, _)) = crate::design::to(p).into_iter().find(|t| fresh & t.0 != 0 && t.1 != crate::design::NONE) {
                (p.button, p.held) = (b, 0.0);
            }
            if p.button != 0 {
                let down = on(p.button);
                if p.held >= 0.0 {
                    p.held += 1.0 / 120.0;
                }
                if p.held >= 0.0 && (!down || p.held > 0.42) {
                    let slot = crate::design::to(p).iter().find(|t| t.0 == p.button).map_or(1, |t| t.1);
                    if let Some(r) = men.iter().find(|x| x.a.slot == slot) {
                        // A tap is a bullet; the longer it is held, the higher it goes.
                        let zip = 1.0 - ((p.held - 0.12) / 0.28).clamp(0.0, 1.0);
                        o.throw = Some((id(r.e), zip, [go.x * 1.6, go.z * 1.6]));
                        o.face = level(ahead_of(r, 0.8) - m.com);
                    }
                }
                if !down {
                    (p.button, p.held) = (0, 0.0);
                } else if o.throw.is_some() {
                    p.held = -1.0;
                }
                if p.held > 0.0 {
                    // (Standing in to throw.)
                    o.go = crate::brink::keeps_off(m, p, o.go * 0.6);
                }
            }
            if m.a.throws >= 0.0 && let Some(r) = men.iter().find(|x| x.is(m.a.target)) {
                // (Whoever throws looks at who it is for; where his feet go is still the person's.)
                o.face = level(ahead_of(r, 0.6) - m.com);
                o.go = if go.length() > 0.25 { go * 2.4 } else { o.face.normalize_or_zero() * 1.0 };
            }
            return o;
        }
        if m.a.wait <= 0.0 {
            o.shed |= fresh & B != 0;
            if aim.length() > 0.6 {
                if m.n.held > 0.0 { o.shed = true } else { o.cut = aim.normalize() }
            }
        }
        o.protect = on(RB);
        if boom == Some(false) {
            (o.boom, o.boom_way) = (boom, bump(men, i, o.go.normalize_or(ahead), 0.75));
        }
        if on(X | ARM) {
            let to = nearest(men, i).filter(|x| x.1 < 3.4).map(|(k, _)| men[k].chest() + level(men[k].vel - m.vel) * 0.10 - m.chest());
            o.stiff = to.unwrap_or(Vec3::new(m.a.ahead[0], 0.0, m.a.ahead[1])).normalize_or(Vec3::X);
        }
        if fresh & (A | DIVE) != 0 {
            o.dive = o.go.normalize_or(ahead);
        }
        o.hurdles = fresh & (Y | JUMP) != 0 && !firm;
        return o;
    }
    // A pass on its way to them, or near.
    if pig.b.state == THROWN {
        let to_me = pig.b.to == id(m.e);
        if to_me && go.length() < 0.25 {
            return Order { reach: o.reach, ..crate::seven::contest(men, i, pig, flat_out, None) };
        }
        // (As long as it is down: pressed between two steps it still counts with the next one.)
        if on(Y | JUMP) {
            o.leap = Vec3::Y * jump(m);
        } else if o.reach.is_some() && level(pig.t.pos - m.com).length() < 14.0 {
            // (With their hands up they go up for a high one by themselves.)
            let (t, up) = apex(m, pig);
            if up > m.size.stands() {
                crate::fight::hop(&mut o, crate::fight::goes_up(m, t, up));
            }
        }
        if level(pig.t.pos - m.com).length() < 6.0 && go.length() < 0.25 {
            o.face = level(pig.t.pos - m.com);
        }
        // (The same button that wraps up gets a hand on a pass.)
        o.swats = on(RB) && m.a.team == 1;
    } else if on(Y | JUMP) && (m.a.team == 1 || p.clock > 0.5) && !firm && m.a.boom < 0.0 {
        // Up whenever they like: into a lane before the throw, over somebody who lies there, at whoever runs. (Whoever
        // attacks not with the press that snaps the ball.)
        o.leap = Vec3::Y * jump(m);
    }
    if fresh & DIVE != 0 || m.a.team == 1 && fresh & X != 0 {
        // Where the person looks, whichever way they run; nobody is picked for it. (From the stands it is where they run.)
        o.dive = look.try_normalize().unwrap_or(o.go.normalize_or(ahead));
    }
    if let Some(c) = carrier(men).filter(|c| men[*c].a.team != m.a.team) {
        let d = men[c].com - m.com;
        let near = level(d).length();
        // (Whoever goes for somebody looks at them, wherever the person looks.)
        let busy = on(RB) || m.a.boom >= 0.0 || m.n.hangs > 0.0;
        if near < if look == Vec3::ZERO { 5.0 } else if busy { 4.0 } else { 1.3 } {
            o.face = level(d);
        }
        if fresh & (LATERAL | B) != 0 && crate::punch::can(m, &men[c]) {
            o.punch = Some(c);
        }
        if boom == Some(true) {
            // Low is for whoever has the ball, whoever else stands about and whichever way they run just now.
            let his = level(men[c].vel);
            let soon = near / (level(m.vel).length().max(4.0) - his.dot(level(d).normalize_or_zero())).max(2.0);
            (o.boom, o.boom_way) = (boom, level(d + his * soon.min(0.5)).normalize_or(ahead));
        } else if boom.is_some() {
            (o.boom, o.boom_way) = (boom, bump(men, i, o.go.normalize_or(if look != Vec3::ZERO { look } else { ahead }), 0.82));
        }
        if on(RB) || on(LOW) && (near < 1.6 || m.n.hangs > 0.0) {
            // (And whoever keeps the button down holds on to what they hit.)
            o.wrap = Some(c);
            o.low = if aim.x * d.x + aim.z * d.z < -0.3 { 0.75 } else { 0.35 };
            o.lean = level(d).normalize_or_zero() * 0.22;
        }
        if m.a.mode == crate::LEAP {
            o.wrap = Some(c);
        }
        hold_on(&mut o, men, i, c);
    }
    o
}

/// Where to put the feet among bodies that stand, wrestle or lie in the way: round our own and round the two lines, on the
/// side there is more of. (Whoever covers them is no such thing: that is what routes are for.)
pub(crate) fn threads(men: &[Man], i: usize, go: Vec3) -> Vec3 {
    let m = &men[i];
    let pace = go.length();
    if pace < 1.2 {
        return go;
    }
    let way = go / pace;
    let across = Vec3::new(-way.z, 0.0, way.x);
    let far = 1.3 + 0.30 * pace;
    let mut aside = 0.0;
    for x in men.iter().filter(|x| !x.is(id(m.e)) && (x.a.team == m.a.team || x.a.job == Job::Rusher as u32 || x.a.mode == DOWN)) {
        let d = level(x.com - m.com) + level(x.vel) * 0.22;
        let (on, by) = (d.dot(way), d.dot(across));
        let room = m.size.wide + x.size.wide + if x.a.mode == DOWN { 0.45 } else { 0.22 };
        if (-0.1..far).contains(&on) && by.abs() < room {
            // (Right in front it goes the way it leans already.)
            let side = if by.abs() > 0.06 { by.signum() } else { -level(m.vel).dot(across).signum() };
            aside -= side * (1.0 - by.abs() / room).max(0.25) * (1.25 - on.max(0.0) / far);
        }
    }
    (way + across * aside.clamp(-1.3, 1.3)).normalize() * pace
}

/// Out of the way of whoever of ours is about to have the ball: off the place where they take it and the way they run to it,
/// and off the way of the ball itself, hands down. Everybody does, however little they see otherwise.
pub fn makes_way(men: &[Man], i: usize, pig: &Pig, p: &Play, mut o: Order) -> Order {
    let m = &men[i];
    if p.phase != LIVE || m.a.carries != 0 || m.a.mode != crate::UP {
        return o;
    }
    let flies = pig.b.state == THROWN && pig.b.dead == 0;
    let ours = |x: &Man| x.a.team == m.a.team && !matches!(x.a.mode, DOWN | crate::RISE);
    // Whose it is: whoever it was thrown to as long as they can have it, else whoever is there first.
    let whose = if flies {
        let when = |x: &Man| crate::fight::soonest(x, pig).unwrap_or(9.0) - if x.is(pig.b.to) && pig.b.touched == 0 { 0.45 } else { 0.0 } - if x.a.secure > 0.0 { 2.0 } else { 0.0 };
        (0..men.len()).filter(|k| ours(&men[*k])).map(|k| (k, when(&men[k]))).filter(|x| x.1 < 8.0).min_by(|a, b| a.1.total_cmp(&b.1)).map(|x| x.0)
    } else {
        carrier(men).filter(|c| men[*c].a.throws >= 0.0 && men[*c].a.team == m.a.team).and_then(|c| men.iter().position(|x| x.is(men[c].a.target)))
    };
    let Some(k) = whose.filter(|k| *k != i && ours(&men[*k])) else { return o };
    let r = &men[k];
    let left = if flies { crate::fight::soonest(r, pig).unwrap_or(1.0).min(1.5) } else { 1.0 };
    let going = if flies { level(r.vel) } else { level(ahead_of(r, 0.6) - r.com) / 0.6 };
    let pace = top_speed(&m.a);
    // (Whoever keeps somebody off the passer goes on with that.)
    let holds = o.block.is_some() && level(r.com - m.com).length() > 1.6;
    // Where the two come nearest, if both go on: a little after it is caught as well.
    let mine = if o.go.length() > 0.5 { 0.5 * (level(m.vel) + o.go) } else { level(m.vel) };
    let (t, d) = (0..=10).map(|n| (left + 0.35) * n as f32 / 10.0).map(|t| (t, level(m.com + mine * t - r.com - going * t))).min_by(|a, b| a.1.length().total_cmp(&b.1.length())).unwrap_or((0.0, Vec3::X));
    let room = m.size.wide + r.size.wide + 0.85;
    if d.length() < room && !holds {
        let across = Vec3::new(-going.z, 0.0, going.x).normalize_or(Vec3::Z);
        let aside = if d.length() > 0.15 { d.normalize() } else { across * if across.dot(level(m.com - r.com)) < 0.0 { -1.0 } else { 1.0 } };
        let much = (1.0 - d.length() / room) * (1.25 - 0.45 * t).max(0.4);
        o.go = (o.go * (1.0 - 0.55 * much) + aside * pace * 1.3 * much).clamp_length_max(pace);
        o.dive = Vec3::ZERO;
    }
    // (Half caught it is still theirs. Knocked up in the air it is anybody's.)
    if flies && (pig.b.touched == 0 || r.a.secure > 0.0) {
        // Off its way, if it comes by at a height they are in.
        let near = (1..=16).map(|n| 0.05 * n as f32).filter(|t| *t < left + 0.05).map(|t| (t, flight::at(pig.t.pos, pig.v.lin, t, 0.0) - m.com - level(m.vel) * t)).filter(|x| x.1.y < 1.15).min_by(|a, b| level(a.1).length().total_cmp(&level(b.1).length()));
        if let Some((_, q)) = near.filter(|x| level(x.1).length() < m.size.wide + 0.30) && !holds {
            let across = Vec3::new(-pig.v.lin.z, 0.0, pig.v.lin.x).normalize_or(Vec3::Z);
            o.go += across * if across.dot(level(q)) > 0.0 { -2.6 } else { 2.6 };
        }
        // (Hands off it, unless whoever it is for never gets there.)
        (o.leaves, o.reach, o.hop, o.leap, o.swats) = (true, None, None, Vec3::ZERO, false);
        o.look = Some(pig.t.pos);
    }
    o
}

/// How near somebody with the ball has to be for a shoulder (m).
const SHOULDER: f32 = 3.2;

/// What they look at and hold their hands up for, all by themselves, besides what they do with their feet.
pub fn eyes(men: &[Man], i: usize, pig: &Pig, p: &Play, mut o: Order) -> Order {
    let m = &men[i];
    if p.phase == LIVE && matches!(m.a.mode, DOWN | crate::RISE) {
        // (Down, they look for it already.)
        o.look = Some(carrier(men).filter(|c| *c != i).map_or(pig.t.pos, |c| men[c].chest()));
    }
    if p.phase != LIVE || !matches!(m.a.mode, crate::UP | crate::LEAP) {
        return o;
    }
    let aware = m.a.live[AWARENESS] / 99.0;
    let has = carrier(men);
    let flies = pig.b.state == THROWN && pig.b.dead == 0 && (pig.b.from != id(m.e) || pig.b.touched > 0);
    if o.reach.is_some() {
        // (Asked for: the head goes with the hands.)
        o.look = Some(pig.t.pos);
        return o;
    }
    if o.leaves || o.tees.is_some() {
        return o;
    }
    if m.a.carries != 0 {
        if m.a.throws >= 0.0 {
            o.look = men.iter().find(|x| x.is(m.a.target)).map(|x| x.b[crate::body::HEAD].x.pos);
        }
        return o;
    }
    if flies {
        if m.com.distance(pig.t.pos) < 32.0 {
            o.look = Some(pig.t.pos);
        }
        // How near it comes, and when: up in time for it, the sooner the more they see.
        let me = m.chest() + Vec3::Y * 0.18;
        let away = |t: f32| (flight::at(pig.t.pos, pig.v.lin, t, 0.0) - m.vel * t).distance(me);
        let (t, d) = (0..22).map(|k| 0.05 * k as f32).map(|t| (t, away(t))).fold((9.0, 9.0), |b, x| if x.1 < b.1 { x } else { b });
        if d < 1.35 && t < 0.50 + 0.38 * aware {
            o.reach = Some(pig.t.pos);
        }
        return o;
    }
    let Some(c) = has else {
        o.look = Some(pig.t.pos);
        return o;
    };
    let c = &men[c];
    if c.a.team == m.a.team {
        // Theirs has it, and his arm comes through for this one: eyes and hips round to it and hands up, whatever the
        // feet do. (Nobody has to guess: that is what they have practised.)
        let way = level(c.com - m.com);
        if c.a.throws >= 0.0 && m.is(c.a.target) && c.a.carries != 0 {
            o.look = Some(pig.t.pos);
            if way.length() < 17.0 {
                o.reach = Some(pig.t.pos);
            }
            let run = o.go.normalize_or(m.vel.normalize_or_zero());
            let to = way.normalize_or(Vec3::X);
            let turn = libm::atan2f(run.cross(to).y, run.dot(to));
            o.face = if o.go.length() > 3.2 { Quat::from_axis_angle(Vec3::Y, turn.clamp(-0.95, 0.95)) * run } else { to };
            return o;
        }
        // Whoever waits for a pass looks back at him.
        if passes(p) && c.a.job == Job::Passer as u32 && o.face.dot(c.com - m.com) > 0.0 {
            o.look = Some(c.b[crate::body::HEAD].x.pos);
        }
        return o;
    }
    let d = level(c.com - m.com);
    o.look = (d.length() < 16.0).then(|| c.chest());
    // In front of somebody who throws, and too far off to get to him: hands into the way of it.
    let facing = |a: &Man, way: Vec3| Vec3::new(a.a.ahead[0], 0.0, a.a.ahead[1]).dot(way.normalize_or_zero());
    if c.a.throws > 0.10 && (1.3..4.6).contains(&d.length()) && o.wrap.is_none() && o.block.is_none() && m.a.boom < 0.0 && aware > 0.60 && facing(m, d) > 0.6 && facing(c, -d) > 0.75 {
        o.reach = Some(c.b[crate::body::HEAD].x.pos + Vec3::Y * 0.75);
        o.swats = true;
    }
    o
}

pub(crate) fn jump(m: &Man) -> f32 {
    2.6 + 1.0 * m.a.live[AGILITY] / 99.0
}

/// Goes to where the ball comes down.
pub(crate) fn under_it(m: &Man, pig: &Pig, pace: f32) -> Order {
    // Where it is at the height of the chest, on its way down.
    let (at, t) = flight::down(pig.t.pos, pig.v.lin, flight::CHEST_HIGH);
    let v = pig.v.lin;
    // (It is met a little in front.)
    let d = level(at - m.com) - level(v).normalize_or_zero() * -0.25;
    let far = d.length();
    let need = far / t.max(0.12);
    Order { go: d.normalize_or_zero() * need.min(pace), sprint: need > 0.7 * pace, ..Default::default() }
}

/// So far past the shoulder one from behind has to come by, or it hits that before the hands (m).
const PAST: f32 = 0.15;

/// Takes a pass as it comes, on the run if there is one: of all the places it goes through at a height hands can have it,
/// to the one that asks for the least change of what they are doing anyway. The hips stay with the run and the head and
/// chest go to the ball; over the shoulder only what comes from behind. And whether that gets them there with their feet
/// on the ground.
/// `first`: when one of the others can have it. Whoever would have it later than that at the easiest place goes for an
/// earlier one, up in the air if need be, and gives away some of the run for it.
pub(crate) fn in_stride(m: &Man, pig: &Pig, pace: f32, crowd: f32, first: Option<f32>) -> (Order, bool, [f32; 3]) {
    let (p, v) = (pig.t.pos, pig.v.lin);
    let me = level(m.com);
    let now = Vec3::new(m.a.runs[0], 0.0, m.a.runs[1]);
    let runs = now.length() > 3.0;
    // (Somebody whose route comes to an end there isn't to run off.)
    let want = if runs { now.normalize() * if crate::craft::settles(&m.a, -99.0) { now.length() } else { pace } } else { now };
    let to_ball = level(p - m.com).normalize_or(-level(v).normalize_or(Vec3::X));
    // Where hands meet it, from the hips: in front, whichever way that is.
    let front = |u: Vec3| if u.length() > 3.2 { u.normalize() } else { to_ball };
    let mut best = (f32::MAX, Vec3::ZERO, 9.0f32, 0.0f32, 0.0f32);
    let past = m.size.wide + PAST;
    let high = if first.is_some() { crate::fight::jumps(m) } else { m.size.stands() + 0.10 };
    // (Those who are aware of who else is there fight harder for it.)
    let fights = 5.0 + 5.0 * m.a.live[AWARENESS] / 99.0;
    for k in 1..56 {
        let t = 0.045 * k as f32;
        let q = flight::at(p, v, t, 1.0 / 120.0);
        if !(0.30..high).contains(&q.y) {
            continue;
        }
        // (One from right behind has to come by a shoulder, not into the back: a little to the side it is on already.)
        let (way, by) = (front(want), level(v) - want);
        let across = Vec3::new(-way.z, 0.0, way.x);
        let side = if across.dot(level(p) - me) < 0.0 { -1.0 } else { 1.0 };
        let comes = by.normalize_or_zero();
        let (along, over) = (comes.dot(way), comes.dot(across).abs());
        let aside = if runs { ((past - 0.30 * over) / along.max(0.3)).clamp(0.0, past) * ((along - 0.15) / 0.25).clamp(0.0, 1.0) } else { 0.0 };
        let d = level(q) - me - way * (m.size.deep + 0.15) - across * side * aside;
        // (Next to a line the feet stay in, and the hands go out for it.)
        let d = crate::lines::keeps_in(&m.a, me + d, level(q), want, true) - me;
        let u = (d / t).clamp_length_max(30.0);
        // (With somebody at them, sooner is better.)
        let cost = 0.30 * (u - want).length() + 1.5 * ((q.y - 1.50).abs() - 0.30).max(0.0) + 1.2 * (0.70 - q.y).max(0.0) + (0.6 + 6.0 * t) * (u.length() - pace).max(0.0) + t * (0.10 + 0.8 * crowd);
        let cost = cost + first.map_or(0.0, |f| fights * (t + 0.10 - f).clamp(0.0, 0.7)) + if q.y > m.size.stands() { 1.2 } else { 0.0 };
        if cost < best.0 {
            best = (cost, u, t, q.y, aside);
        }
    }
    if best.0 == f32::MAX {
        return (under_it(m, pig, pace), false, [9.0, 0.0, 9.0]);
    }
    let (_, u, t, up, aside) = best;
    // (How high both hands get there: less, the further out it is from the shoulders.)
    let arm = 0.93 * m.size.arm;
    let gets = m.size.high + (arm * arm - 0.06 - 0.6 * aside * aside).max(0.03).sqrt();
    // At the last moment the feet just go on: what is still off is up to the hands.
    let on = (t / 0.12).min(1.0);
    let go = (u.clamp_length_max(pace) * on + now * (1.0 - on)).clamp_length_max(pace);
    let old = Vec3::new(m.a.ahead[0], 0.0, m.a.ahead[1]);
    let mut face = to_ball;
    if go.length() > 3.2 {
        // (The shoulders open to it once it is near: a lot for one from the side, a little for one from behind.)
        let way = go.normalize();
        // (To where it comes from as they see it, which stays the same all the way in; where it is swings right round them
        // at the end. And the rest of the way round is up to the back: hips that run sideways are slow.)
        let comes = go - level(v);
        let from = if t < 0.8 && comes.length() > 5.0 { comes.normalize() } else { to_ball };
        let most = 0.35 + 0.45 * ((0.7 + way.dot(from)) / 0.5).clamp(0.0, 1.0);
        let turn = libm::atan2f(way.cross(from).y, way.dot(from)).clamp(-most, most) * (1.15 - t).clamp(0.0, 1.0);
        let runs = Quat::from_axis_angle(Vec3::Y, turn) * way;
        // Whoever looks at it already doesn't turn their back on it for a few steps: backwards or sideways will do.
        if !(old.dot(to_ball) > 0.35 && old.dot(to_ball) > old.dot(runs) - 0.25 && t < 0.75 && go.length() < 6.0) {
            face = runs;
        }
    }
    (Order { go, face, sprint: go.length() > 0.6 * pace, ..Default::default() }, (u.length() - pace).max(0.0) * t < 0.35, [t, up, gets])
}

/// Which way a shoulder goes: `way`, or at whoever is about there (`near`: how much about, as a cosine).
fn bump(men: &[Man], i: usize, way: Vec3, near: f32) -> Vec3 {
    let m = &men[i];
    nearest(men, i).filter(|x| x.1 < 3.2).map(|(k, _)| level(men[k].com + (men[k].vel - m.vel) * 0.10 - m.com).normalize_or(way)).filter(|d| d.dot(way) > near).unwrap_or(way)
}

/// Through the air to where somebody will be, by its own guess: once it is off the ground nothing is put right.
fn dive(o: &mut Order, m: &Man, foe: &Man, k: usize) {
    let t = 0.30;
    let sees = 0.7 + 0.4 * m.a.live[AWARENESS] / 99.0;
    let d = level(foe.com + foe.vel * t * sees - m.com - m.vel * t * 0.5);
    let way = d.normalize_or(Vec3::new(m.a.ahead[0], 0.0, m.a.ahead[1]));
    (o.dive, o.wrap, o.face) = (way, Some(k), way);
}

/// Hands that have somebody: weight goes down and against them.
fn hold_on(o: &mut Order, men: &[Man], i: usize, c: usize) {
    let (m, foe) = (&men[i], &men[c]);
    if m.n.hangs <= 0.0 {
        return;
    }
    o.wrap = Some(c);
    let d = level(foe.com - m.com).normalize_or_zero();
    let theirs = level(foe.vel);
    // From in front it drives through them; from behind or beside it drops and hangs on.
    if theirs.dot(d) < 0.6 {
        o.go = d * 3.6;
        o.low = 0.35;
        o.lean = d * 0.30;
    } else {
        o.go = -theirs.normalize_or_zero() * 1.5;
        o.low = 1.0;
        o.lean = -d * 0.35;
    }
}

/// What a player does of their own accord.
pub fn think(men: &mut [Man], i: usize, pig: &Pig, p: &mut Play, rng: &mut Rng, dt: f32) -> Order {
    if p.phase == OVER {
        return temper::after(men, i, p, dt);
    }
    if p.phase != LIVE {
        return Order::default();
    }
    let has = men[i].a.carries != 0;
    if !has && men[i].a.fooled > 0.0 {
        // Gone with a lie.
        let m = &men[i];
        let fake = Vec3::new(m.a.fake[0], 0.0, m.a.fake[1]);
        let d = men.iter().find(|x| x.is(m.a.foe)).map_or(Vec3::ZERO, |x| level(x.com - m.com));
        return Order { go: fake * top_speed(&m.a) * 0.60 + d.normalize_or_zero() * 2.0, face: d, low: 0.25, ..Order::default() };
    }
    let theirs = carrier(men).filter(|c| men[*c].a.team != men[i].a.team);
    let job = men[i].a.job;
    if p.drill == MATCH && let Some(o) = kicks::think(men, i, pig, p, rng, dt) {
        return o;
    }
    if p.drill == MATCH && p.eleven != 0 {
        if has && men[i].a.slot == 0 && eleven::meets(p) && let Some(o) = eleven::gives(men, i, p, false) {
            return o;
        }
        if let Some(o) = eleven::think(men, i, pig, p, rng, dt) {
            return o;
        }
    }
    if p.drill == MATCH && let Some(o) = seven::think(men, i, pig, p, rng, dt) {
        return o;
    }
    if has && job == Job::Passer as u32 && passes(p) && men[i].com.x < 1.0 {
        return pass(men, i, p, rng);
    }
    if has {
        return run(men, i, rng);
    }
    if pig.b.state == LOOSE && pig.b.dead == 0 {
        // The two nearest of each team go for it.
        let far = |m: &Man| level(m.com - pig.t.pos).length();
        let nearer = men.iter().filter(|x| x.a.team == men[i].a.team && x.a.mode != DOWN && far(x) < far(&men[i])).count();
        if nearer < 2 {
            return crate::low::loose(men, i, pig);
        }
    }
    if pig.b.state == THROWN {
        let m = &men[i];
        let pace = top_speed(&m.a);
        let mine = pig.b.to == id(m.e);
        // Those who cover see it a moment later, the less aware the later.
        let seen = pig.b.clock > 0.55 - 0.45 * m.a.live[AWARENESS] / 99.0;
        let near = level(Vec3::from_array(pig.b.aim) - m.com).length() < 7.0;
        if mine || m.a.team == 1 && seen && near && m.a.mark == pig.b.to {
            return crate::seven::contest(men, i, pig, pace, None);
        }
    }
    if let Some(c) = theirs.filter(|c| men[*c].a.job != Job::Passer as u32 || p.drill == OPEN_FIELD || men[*c].com.x > p.line + 0.5) {
        return chase(men, i, c, rng, dt);
    }
    if craft::runs(&men[i], p) {
        return craft::route(men, i, p, rng, dt);
    }
    if job == Job::Cover as u32 || job == Job::Backer as u32 {
        return cover::man(men, i, p);
    }
    Order::default()
}

/// When the ball is nearest to `m`, and how high it is then.
pub(crate) fn apex(m: &Man, pig: &Pig) -> (f32, f32) {
    let away = |t: f32| level(flight::at(pig.t.pos, pig.v.lin, t, 0.0) - m.com - m.vel * t).length();
    let mut best = (0.0, away(0.0));
    for i in 1..30 {
        let t = i as f32 * 0.02;
        if away(t) < best.1 {
            best = (t, away(t));
        }
    }
    (if best.1 < 0.8 { best.0 } else { 9.0 }, flight::at(pig.t.pos, pig.v.lin, best.0, 0.0).y)
}

/// Whom else the person can be: the one of theirs who is nearest to the ball, or to where it comes down.
fn other(men: &[Man], i: usize, pig: &Pig) -> Option<usize> {
    let at = if pig.b.state == THROWN { Vec3::from_array(pig.b.aim) } else { pig.t.pos };
    let far = |k: &usize| level(men[*k].com - at).length();
    (0..men.len()).filter(|k| *k != i && men[*k].a.team == men[i].a.team && men[*k].a.mode != DOWN).min_by(|a, b| far(a).total_cmp(&far(b)))
}

/// With the ball under the arm: downfield, round whoever is in the way.
pub(crate) fn run(men: &mut [Man], i: usize, rng: &mut Rng) -> Order {
    let near = nearest(men, i);
    let m = &mut men[i];
    let ahead = if m.a.team == 0 { Vec3::X } else { Vec3::NEG_X };
    let pace = top_speed(&m.a);
    let mut o = Order { sprint: true, churn: true, ..Default::default() };
    let mut go = ahead;
    // Not over the sideline.
    let edge = WIDE - 2.5;
    if m.com.z.abs() > edge {
        go.z -= m.com.z.signum() * (m.com.z.abs() - edge);
        m.a.bend = -m.com.z.signum();
    }
    if let Some((k, far)) = near {
        let foe = &men[k];
        let m = &men[i];
        let d = level(foe.com - m.com);
        let front = d.normalize_or_zero().dot(ahead);
        let quick = m.a.live[AGILITY] / 99.0;
        let across = Vec3::new(0.0, 0.0, 1.0);
        if front > 0.2 && far < 5.2 {
            // The side they are not on, and the quicker one the later.
            let way = if d.z.abs() > 0.5 { -d.z.signum() } else { m.a.bend };
            go += across * way * (1.25 - far / 6.0) * (0.45 + 0.5 * m.a.live[VISION] / 99.0);
            // (Early enough for the lie to be seen, and more often by those who are good at it.)
            if far < 3.6 && m.a.wait <= 0.0 && m.a.juke < 0.0 && m.n.held == 0.0 && m.a.plan < 0.35 + 0.5 * quick {
                o.cut = if m.a.plan < 0.10 { -level(m.vel).normalize_or(ahead) } else { across * way };
            }
        }
        if far < 1.9 {
            // Strong ones keep them off with an arm, others cover up.
            if m.a.live[0] > 66.0 && far < 1.6 && m.n.held == 0.0 && m.a.secure > 0.9 { o.stiff = (foe.chest() - m.chest()).normalize_or(ahead) } else { o.protect = true }
            // And the strongest go straight through whoever stands square in their way.
            let v = level(m.vel);
            let square = d.normalize_or_zero().dot(v.normalize_or_zero());
            if m.a.live[0] > 70.0 && m.a.boom < 0.0 && m.a.wait <= 0.0 && square > 0.88 && v.length() > 3.0 && rng.f32() < 0.014 * (m.a.live[0] - 66.0) / 30.0 {
                (o.boom, o.boom_way) = (Some(false), d.normalize_or_zero());
            }
        }
        if m.n.held > 0.0 && m.a.wait <= 0.0 && rng.f32() < 0.02 {
            o.shed = true;
        }
        if o.cut != Vec3::ZERO {
            men[i].a.plan = rng.f32();
        }
    }
    // Somebody who comes flying at its legs, or lies in its way: over them, those who can.
    let m = &men[i];
    let v = level(m.vel);
    let low = |x: &Man| {
        let d = level(x.com - m.com);
        let rel = v - level(x.vel);
        let t = d.dot(rel) / rel.length_squared().max(1.0);
        x.a.mode != crate::UP && x.b[CHEST].x.pos.y < 1.25 && d.dot(v) > 0.0 && rel.length() > 2.5 && (0.10..0.42).contains(&t) && (d - rel * t).length() < 0.85
    };
    if m.feet() && m.n.held == 0.0 && m.a.wait <= 0.0 && v.length() > 3.0 && men.iter().any(|x| x.a.slot != m.a.slot && low(x)) {
        o.hurdles = m.a.plan < 0.25 + 0.75 * moves::nimble(&m.a);
        if !o.hurdles {
            men[i].a.wait = 0.3;
        }
        men[i].a.plan = rng.f32();
    }
    o.go = go.normalize_or(ahead) * pace;
    o
}

/// After whoever has the ball: to where they will be, under control when near, arms round them.
pub(crate) fn chase(men: &mut [Man], i: usize, c: usize, rng: &mut Rng, dt: f32) -> Order {
    let (m, foe) = (&men[i], &men[c]);
    let pace = top_speed(&m.a);
    let d = level(foe.com - m.com);
    let far = d.length();
    let mut o = Order::default();
    // As far ahead as it takes to get there; those who read it badly are late.
    let sees = 0.45 + 0.55 * m.a.live[AWARENESS] / 99.0;
    let mut t = (far / (pace + level(foe.vel).dot(-d.normalize_or_zero()).max(-0.6 * pace))).clamp(0.0, 1.6) * sees;
    if far > 5.0 {
        // From further off to where they can still be met, not to where they are just now: whoever runs behind them all the
        // way sees nothing but their back.
        let v = level(foe.vel);
        let mut meet = t;
        for _ in 0..4 {
            meet = ((d + v * meet).length() / pace).min(3.4);
        }
        t += (meet * (0.62 + 0.38 * sees) - t).max(0.0) * ((far - 5.0) / 3.0).min(1.0);
    }
    let to = level(foe.com + foe.vel * t - m.com);
    let closing = (level(m.vel) - level(foe.vel)).dot(d.normalize_or_zero());
    // Coming at each other: it breaks down a little, to go with a cut, then drives.
    let meets = foe.vel.dot(d) < 0.0;
    o.go = to.normalize_or(d.normalize_or(Vec3::X)) * pace;
    o.sprint = true;
    if meets && far < 9.0 && far > 1.2 {
        // Square to the way they come: stays in it, whichever side they go.
        let way = level(foe.vel).normalize_or(Vec3::X);
        let across = Vec3::new(-way.z, 0.0, way.x);
        let off = d.dot(across);
        // Beside them when they come by: most of it now, or it is too late.
        let come = (d.dot(-way) / (level(foe.vel).length() + 1.5)).max(0.12);
        let goes = level(foe.vel).dot(across) * sees;
        let side = across * ((off * 2.5 / come).clamp(-pace, pace) + goes);
        o.go = side + d.normalize_or_zero() * (1.2 + 0.35 * (9.0 - far));
        o.go *= pace / o.go.length().max(pace);
        o.sprint = false;
    }
    if far < 6.0 {
        o.face = d;
    }
    if far < 1.9 {
        o.wrap = Some(c);
        o.low = 0.40;
        o.lean = d.normalize_or_zero() * 0.24;
    }
    if far < 2.2 && !matches!(foe.a.mode, crate::UP | crate::LEAP) {
        // Down by himself: a hand on him, before he is up again.
        (o.wrap, o.low) = (Some(c), 0.95);
        o.go = d.normalize_or_zero() * (2.0 + 2.0 * far);
        return o;
    }
    // Getting away: a dive is all that is left. (It is that or nothing: whoever misses is out of it.)
    // That is also when they go by at a run, or stay just out of reach.
    let runs = level(foe.vel).length();
    let away = runs > 3.0 && level(foe.vel).dot(d) > 0.25 * runs * far;
    let gone = closing < -0.5 || away && closing < 0.9;
    if m.feet() && m.a.footing > 0.6 && (1.05..2.3).contains(&far) && gone && m.n.hangs <= 0.0 && rng.f32() < dt * if closing < -0.5 { 20.0 } else { 10.0 } {
        dive(&mut o, m, foe, c);
    }
    // Head on, some go for the legs.
    if meets && m.feet() && m.a.footing > 0.6 && (1.5..2.6).contains(&far) && closing > 4.0 && m.n.hangs <= 0.0 && rng.f32() < dt * 1.6 {
        dive(&mut o, m, foe, c);
    }
    // Square on them they put a shoulder in, those who hit hard more than others: mostly high, sometimes at the legs.
    let hits = (0.6 * m.a.live[TACKLING] + 0.4 * m.a.live[crate::traits::STRENGTH]) / 99.0;
    // (At where they will be when it gets there.)
    let there = level(foe.com - m.com + (foe.vel - m.vel) * (0.5 * (far - 0.7) / closing.max(2.0)).clamp(0.0, 0.2)).normalize_or(d.normalize_or_zero());
    let square = there.dot(level(m.vel).normalize_or_zero());
    if m.feet() && m.a.boom < 0.0 && m.a.wait <= 0.0 && (0.9..2.2).contains(&far) && closing > 1.8 && square > 0.82 && m.n.hangs <= 0.0 && rng.f32() < dt * (14.0 + 9.0 * (closing - 2.0).max(0.0)) * (hits - 0.15).max(0.0) {
        (o.boom, o.boom_way) = (Some(rng.f32() < 0.22), there);
    }
    if m.a.boom >= 0.0 {
        o.wrap = None;
    }
    if m.a.mode == crate::LEAP {
        o.wrap = Some(c);
    }
    if crate::punch::thinks(&men[i], &men[c], rng, dt) {
        o.punch = Some(c);
    }
    hold_on(&mut o, men, i, c);
    o
}

/// In the pocket: a few steps back, a look at everyone, and to the one with the most room.
fn pass(men: &[Man], i: usize, p: &Play, rng: &mut Rng) -> Order {
    let m = &men[i];
    let mut o = Order { face: Vec3::X, holds: true, ..Default::default() };
    if p.clock < 0.8 {
        o.go = Vec3::NEG_X * 2.4;
    }
    let room = |r: &Man| {
        let at = ahead_of(r, 0.9);
        men.iter().filter(|x| x.a.team != m.a.team).map(|x| level(x.com + x.vel * 0.7 - at).length()).fold(9.0, f32::min)
    };
    let best = men.iter().filter(|x| x.a.job == Job::Receiver as u32).map(|r| (r, room(r))).fold(None, |b: Option<(&Man, f32)>, x| if b.is_none_or(|b| x.1 > b.1) { Some(x) } else { b });
    if let Some((r, room)) = best {
        // The longer he waits, the less will do.
        let sees = m.a.live[VISION] / 99.0;
        let enough = 3.6 - 1.0 * (p.clock - 1.1 - 0.5 * m.a.plan).max(0.0);
        if p.clock > 1.0 && room > enough && m.a.throws < 0.0 {
            let far = level(r.com - m.com).length();
            // Hard over short ways and through narrow ones, soft over long ones.
            let zip = ((2.6 - room) * 0.35 + (16.0 - far) * 0.05 + (rng.f32() - 0.5) * (1.0 - sees)).clamp(0.0, 1.0);
            o.throw = Some((id(r.e), zip, [0.0; 2]));
            o.face = level(ahead_of(r, 0.7) - m.com);
        }
    }
    if m.a.throws >= 0.0 && let Some(r) = men.iter().find(|x| x.is(m.a.target)) {
        o.face = level(ahead_of(r, 0.7) - m.com);
        o.go = o.face.normalize_or(Vec3::X) * 1.6;
    }
    o
}
