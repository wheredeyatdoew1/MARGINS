//! The three referees. They are only drawn (`tools/gen_refs.py`): nobody can touch them, they push nobody, and no one on
//! the field knows they are there. Each keeps to its own place by the play: one behind it, one along a sideline, one deep.
//! Its legs go the way it runs, the rest of it looks at the ball. While somebody is where one of them stands, it comes
//! apart into a picture that is broken; as soon as nobody is, it is whole again.

use crate::flight::{self, THROWN};
use crate::play::{FLAGS, INCOMPLETE, LANE, LIVE, MATCH, Man, OVER, Pig, Play, SET, WIDE};
use crate::seven;
use bytemuck::{Pod, Zeroable};
use glam::{Quat, Vec3};
use russet_core::anim::Animator;
use russet_core::components::{Name, Transform};
use russet_core::grunge::Part;
use russet_core::muscle::{level, upright};
use russet_core::rigid::{Collider, Shape};
use russet_ecs::{Entity, World};
use serde::{Deserialize, Serialize};

pub const REFS: usize = 3;
/// Behind the play, along the sideline, deep.
pub const BEHIND: usize = 0;
pub const WING: usize = 1;
pub const BACK: usize = 2;

/// The clips of both halves, in the order they are made in, counted from 1.
pub const CLIPS: [&str; 12] = ["stand", "walk", "jog", "run", "torn", "ready", "flag", "score", "no", "dead", "cyan", "pink"];
const STAND: u32 = 1;
const TORN: u32 = 5;
pub const READY: u32 = 6;
pub const FLAG: u32 = 7;
pub const SCORE: u32 = 8;
pub const NO: u32 = 9;
pub const DEAD: u32 = 10;
/// How long a sign takes (s), from [`READY`] on.
const TAKES: [f32; 5] = [0.0, 1.15, 3.0, 2.1, 1.9];
/// When the flag leaves the hand (s).
const LEAVES: f32 = 0.47;

/// How fast one goes that walks, jogs and runs (m/s), and how long the stride is then (m).
const PACE: [f32; 4] = [0.0, 1.5, 3.5, 6.6];
const LONG: [f32; 4] = [1.45, 1.45, 2.45, 3.60];
const TOP: f32 = 7.4;
/// How far a body may turn against its legs (rad).
const TWIST: f32 = 1.25;
/// On no layer and against none. (Whatever has a shape and no body is a wall to the engine, unless it says so.)
const NOTHING: Collider = Collider { layer: 0, mask: 0, sensor: 0 };
/// Where things are that aren't on the field.
const AWAY: Vec3 = Vec3::new(0.0, -60.0, 0.0);

#[derive(Debug, Clone, Copy, PartialEq, Default, Pod, Zeroable, Serialize, Deserialize)]
#[repr(C)]
#[serde(default)]
pub struct Ref {
    pub at: [f32; 2],
    pub v: [f32; 2],
    /// Which way its legs point, and the rest of it.
    pub legs: [f32; 2],
    pub faces: [f32; 2],
    /// How far into a stride it is, and whether it goes backwards.
    pub stride: f32,
    pub back: u32,
    /// The sign it makes (a clip; 0: none), for how long, and how much of it shows.
    pub sign: u32,
    pub since: f32,
    pub shows: f32,
    /// How badly it is torn (0: whole), how long until it jumps, and to which of the broken poses.
    pub torn: f32,
    pub jump: f32,
    pub pose: u32,
    /// How far into a breath, for one that stands (it stirs a little).
    pub idle: f32,
}

/// All of them, and the flag.
#[derive(Debug, Clone, Copy, PartialEq, Default, Pod, Zeroable, Serialize, Deserialize)]
#[repr(C)]
#[serde(default)]
pub struct Crew {
    pub refs: [Ref; REFS],
    /// 0: in a pocket, 1: about to be thrown, 2: in the air, 3: on the grass; by whom, and where it goes.
    pub flag: u32,
    pub by: u32,
    pub to: [f32; 2],
    pub flag_at: [f32; 3],
    pub flag_v: [f32; 3],
    pub turns: f32,
    /// The play they are at, how many flags there have been, whether this one has been waved off, and where it ended.
    pub count: u32,
    pub flags: u32,
    pub called: u32,
    pub spot: [f32; 2],
    pub dice: u32,
}

/// A thing that is drawn of them: half of a referee (`kind` 0 and 1: legs and the rest), of the two that shine through
/// when it is torn (2 to 5), or the flag (6).
#[derive(Debug, Clone, Copy, PartialEq, Default, Pod, Zeroable, Serialize, Deserialize)]
#[repr(C)]
#[serde(default)]
pub struct Bit {
    pub of: u32,
    pub kind: u32,
}

fn flat(v: Vec3) -> [f32; 2] {
    [v.x, v.z]
}

fn up(v: [f32; 2]) -> Vec3 {
    Vec3::new(v[0], 0.0, v[1])
}

/// From `a` to `b`, both of length 1 on the ground (rad, to its left).
fn angle(a: Vec3, b: Vec3) -> f32 {
    libm::atan2f(a.z * b.x - a.x * b.z, a.dot(b))
}

fn spun(a: Vec3, by: f32) -> Vec3 {
    let (s, c) = libm::sincosf(by);
    Vec3::new(a.x * c + a.z * s, 0.0, a.z * c - a.x * s)
}

/// `a` turned towards `b`, by no more than `most`.
fn toward(a: [f32; 2], b: Vec3, most: f32) -> [f32; 2] {
    let b = level(b).normalize_or(up(a));
    flat(spun(up(a), angle(up(a), b).clamp(-most, most)).normalize_or(Vec3::X))
}

fn roll(dice: &mut u32) -> f32 {
    *dice = dice.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
    (*dice >> 8) as f32 / 16_777_216.0
}

/// Where one of them belongs: `ball` on the ground, where it is or where it will come down.
pub fn belongs(which: usize, p: &Play, ball: Vec3) -> Vec3 {
    let line = if p.drill == MATCH { p.line } else { p.start };
    let far = if p.drill == MATCH { seven::END - 0.8 } else { 60.0 };
    // (While it is still behind the line, that is where they look at things from.)
    let x = ball.x.max(line);
    match which {
        BEHIND => Vec3::new((ball.x - 7.5).min(x - 9.0).max(line - 12.0).max(-far), 0.0, 0.5 * ball.z + 4.6),
        WING => {
            // (Out of the way of what comes to the sideline.)
            let near = ((WIDE + ball.z) / 5.0).clamp(0.0, 1.0);
            Vec3::new((x - 1.2 - 2.4 * (1.0 - near)).clamp(-seven::GOAL, seven::GOAL), 0.0, -(WIDE + 0.6 + 1.3 * (1.0 - near)))
        }
        _ => Vec3::new((ball.x + 10.0).max(line + 18.0).min(far), 0.0, 0.45 * ball.z - 3.6),
    }
}

/// Once it is over: the nearest goes to the spot, the others close in.
fn closes_in(which: usize, nearest: usize, home: Vec3, spot: Vec3) -> Vec3 {
    let off = level(home - spot).normalize_or(Vec3::X);
    spot + off * if which == nearest { 1.7 } else { 6.5 + which as f32 }
}

/// The two gaits a speed lies between, how much of the second there is, and how long a stride of it is.
fn gait(speed: f32) -> (u32, f32, f32) {
    let k = (1..3).find(|k| speed < PACE[*k]).unwrap_or(3);
    let u = ((speed - PACE[k - 1]) / (PACE[k] - PACE[k - 1])).clamp(0.0, 1.0);
    // (Faster than that: longer strides, not quicker ones.)
    (k as u32, u, (LONG[k - 1] + (LONG[k] - LONG[k - 1]) * u) * (speed / PACE[3]).max(1.0))
}

/// They come on, with everything that is drawn of them.
fn enter(w: &mut World, parts: &[Part]) -> Option<Crew> {
    let part = |n: &str| parts.iter().position(|p| p.name == n);
    let (legs, top, flag) = (part("ref_legs")?, part("ref_top")?, part("flag")?);
    let crew = Crew { count: u32::MAX, dice: 7, ..Default::default() };
    let e = w.spawn((crew,));
    w.insert(e, Name("refs".into()));
    let mut thing = |of: usize, kind: u32, part: usize| {
        w.spawn((Bit { of: of as u32, kind }, Transform { pos: AWAY, rot: Quat::IDENTITY, scale: 1.0 }, Shape::part(part as u32), NOTHING, Animator { clip: STAND, ..Default::default() }));
    };
    for k in 0..REFS {
        for kind in 0..6 {
            thing(k, kind, if kind % 2 == 0 { legs } else { top });
        }
    }
    thing(0, 6, flag);
    Some(crew)
}

/// Whether somebody, or the ball, is where this one stands.
fn touched(r: &Ref, men: &[Man], ball: Vec3) -> bool {
    let at = up(r.at);
    let near = |x: Vec3, far: f32| x.y < 1.9 && level(x - at).length_squared() < far * far;
    near(ball, 0.32) || men.iter().any(|m| near(m.chest(), 1.7) && m.b.iter().any(|b| near(b.x.pos, 0.38)))
}

/// How fast one goes that gets out of the way (m/s), and how much room it wants (m).
const DODGES: f32 = 5.6;
const ROOM: f32 = 1.35;

/// Which way one at `at` has to go (m/s) so that nobody runs through it: away from where each of them will be when they are
/// nearest.
fn away(at: Vec3, own: Vec3, men: &[Man], pig: &Pig) -> Vec3 {
    let flies = (pig.b.state == THROWN && pig.t.pos.y < 2.4).then(|| (level(pig.t.pos), level(pig.v.lin), 0.6));
    men.iter().map(|m| (level(m.com), level(m.vel), ROOM)).chain(flies).fold(Vec3::ZERO, |sum, (x, v, room)| {
        let (d, v) = (at - x, v - own * 0.5);
        if d.length_squared() > 81.0 {
            return sum;
        }
        let t = (d.dot(v) / v.length_squared().max(0.01)).clamp(0.0, 1.15);
        let miss = d - v * t;
        let near = miss.length();
        if near >= room {
            return sum;
        }
        // (Straight at it: to whichever side, always the same one for the same run.)
        let side = Vec3::new(-v.z, 0.0, v.x).normalize_or(Vec3::Z);
        let out = if near > 0.06 { miss / near } else { side };
        sum + out * (room - near) / room * (7.5 - 3.6 * t)
    })
}

pub fn step(w: &mut World, p: &Play, men: &[Man], pig: &Pig, parts: &[Part], dt: f32) {
    if p.drill == LANE {
        return;
    }
    let (e, mut c) = match w.query_ref::<(Entity, &Crew)>().next().map(|(e, c)| (e, *c)) {
        Some(x) => x,
        None => {
            if enter(w, parts).is_none() {
                return;
            }
            let Some(x) = w.query_ref::<(Entity, &Crew)>().next().map(|(e, c)| (e, *c)) else { return };
            x
        }
    };
    let ball = pig.t.pos;
    let falls = pig.b.state == THROWN && ball.y > 0.3;
    let look = level(if falls && p.phase == LIVE { flight::down(ball, pig.v.lin, 1.2).0 } else { ball });
    if c.count != p.count {
        // A new play: everybody is in their place.
        (c.count, c.flags, c.called, c.flag) = (p.count, p.tally[FLAGS], 0, 0);
        for (k, r) in c.refs.iter_mut().enumerate() {
            let at = belongs(k, p, level(ball));
            let to = flat(level(ball - at).normalize_or(Vec3::X));
            *r = Ref { at: flat(at), legs: to, faces: to, stride: 0.31 * k as f32, idle: 0.31 * k as f32, ..Default::default() };
        }
    }
    let far = |c: &Crew, k: usize, x: Vec3| up(c.refs[k].at).distance(x);
    let nearest = |c: &Crew, x: Vec3| (0..REFS).min_by(|a, b| far(c, *a, x).total_cmp(&far(c, *b, x))).unwrap_or(0);
    // A penalty: whoever is nearest to it throws.
    if p.tally[FLAGS] != c.flags {
        c.flags = p.tally[FLAGS];
        if c.flag == 0 {
            let x = men.iter().find(|m| m.is(p.flagged)).map_or(Vec3::new(p.flag_at, 0.0, ball.z), |m| level(m.com));
            let k = nearest(&c, x);
            (c.flag, c.by, c.to) = (1, k as u32, flat(x));
            (c.refs[k].sign, c.refs[k].since) = (FLAG, 0.0);
        }
    }
    if p.phase == OVER && c.called == 0 {
        (c.called, c.spot) = (1, flat(if p.result == INCOMPLETE { Vec3::new(p.line, 0.0, 0.0) } else { level(ball) }));
        let how = match p.result {
            seven::TOUCHDOWN | seven::RETURNED | crate::kicks::GOOD => SCORE,
            INCOMPLETE | crate::kicks::MISSED => NO,
            _ => DEAD,
        };
        let one = nearest(&c, level(ball));
        for k in 0..REFS {
            // (Whoever has a flag in hand is done with that first.)
            if (k == one || how == SCORE && far(&c, k, ball) < 25.0) && c.refs[k].sign != FLAG {
                (c.refs[k].sign, c.refs[k].since) = (how, 0.0);
            }
        }
    }
    let last = nearest(&c, up(c.spot));
    let mut dice = c.dice;
    for k in 0..REFS {
        let mut home = belongs(k, p, look);
        if p.phase == OVER {
            home = closes_in(k, last, home, up(c.spot));
        }
        let r = &mut c.refs[k];
        // Where to, no faster than one can, and quicker to stop than to start.
        let way = home - up(r.at);
        let held = r.sign == FLAG || r.sign >= SCORE && r.since < 0.7;
        let most = if held { 1.0 } else if p.phase == OVER { 3.4 } else if p.phase == SET { 1.6 } else { TOP };
        let want = if way.length() < if up(r.v).length() < 0.3 { 0.9 } else { 0.25 } { Vec3::ZERO } else { (way * 1.5).clamp_length_max(most) };
        // Out of the way of whoever comes, and of the ball: to the side they pass on, sooner the faster they are.
        let flees = away(up(r.at), up(r.v), men, pig);
        let hurry = flees.length() > 0.4;
        let want = if hurry { (want * 0.35 + flees).clamp_length_max(DODGES) } else { want };
        let by = (want - up(r.v)).clamp_length_max(if hurry { 22.0 } else if want.length() < up(r.v).length() { 9.0 } else { 6.5 } * dt);
        let v = up(r.v) + by;
        (r.v, r.at) = (flat(v), flat(up(r.at) + v * dt));
        let speed = v.length();
        // Legs by the way it goes, backwards while it isn't in a hurry and the play is in front of it; the rest by the ball.
        let to = level(ball - up(r.at)).normalize_or(up(r.faces));
        if speed < 0.3 {
            r.back = 0;
            if angle(up(r.legs), to).abs() > 0.5 || r.stride.fract() != 0.0 && speed > 0.05 {
                r.legs = toward(r.legs, to, 4.0 * dt);
            }
        } else {
            let goes = v / speed;
            let along = goes.dot(to);
            r.back = (speed < if r.back != 0 { 4.2 } else { 3.2 } && along < if r.back != 0 { -0.2 } else { -0.45 }) as u32;
            r.legs = toward(r.legs, if r.back != 0 { -goes } else { goes }, 8.0 * dt);
        }
        let most = angle(up(r.legs), to).clamp(-TWIST, TWIST);
        r.faces = toward(r.faces, spun(up(r.legs), most), 7.0 * dt);
        let (_, _, long) = gait(speed);
        // (Which way its feet really go: it may still be turning.)
        let along = v.dot(up(r.legs));
        r.stride = (r.stride + along / long * dt).rem_euclid(1.0);
        r.idle = (r.idle + dt / 6.0).fract();
        // Signs.
        r.since += dt;
        if r.sign > READY && r.since > TAKES[(r.sign - READY) as usize] {
            r.sign = 0;
        }
        if p.phase == SET && k != WING && speed < 0.3 && r.sign == 0 {
            (r.sign, r.since) = (READY, 0.0);
        }
        if r.sign == READY && p.phase != SET {
            r.sign = 0;
        }
        let shown = r.sign != 0 && (r.sign == READY || r.since < TAKES[(r.sign - READY) as usize] - 0.18);
        r.shows = (r.shows + if shown { dt } else { -dt } / if r.sign == READY { 0.35 } else { 0.14 }).clamp(0.0, 1.0);
        // Torn.
        let was = r.torn;
        r.torn = if touched(r, men, ball) { (r.torn + 14.0 * dt).min(1.0) } else { (r.torn - 7.0 * dt).max(0.0) };
        r.jump -= dt;
        if r.torn > 0.0 && (was == 0.0 || r.jump <= 0.0) {
            (r.jump, r.pose) = (0.030 + 0.045 * roll(&mut dice), (roll(&mut dice) * 20.0) as u32);
        }
    }
    c.dice = dice;
    // The flag.
    if c.flag == 1 && c.refs[c.by as usize].sign == FLAG && c.refs[c.by as usize].since > LEAVES {
        let r = &c.refs[c.by as usize];
        let from = up(r.at) + up(r.faces) * 0.55 + Vec3::Y * 1.95;
        let to = up(r.at) + (up(c.to) - up(r.at)).clamp_length_max(13.0);
        let t = 0.55 + 0.045 * to.distance(from);
        c.flag = 2;
        c.flag_at = from.to_array();
        c.flag_v = (level(to - from) / t + Vec3::Y * ((0.02 - from.y) / t + 0.5 * crate::body::G * t)).to_array();
    } else if c.flag == 2 {
        let (mut x, mut v) = (Vec3::from(c.flag_at), Vec3::from(c.flag_v));
        v.y -= crate::body::G * dt;
        x += v * dt;
        c.turns += dt;
        if x.y < 0.022 {
            x.y = 0.022;
            v = Vec3::new(v.x * 0.35, -0.22 * v.y, v.z * 0.35);
            if v.y < 0.5 {
                c.flag = 3;
            }
        }
        (c.flag_at, c.flag_v) = (x.to_array(), v.to_array());
    }
    w.insert(e, c);
    draw(w, &c, parts, dt);
}

fn draw(w: &mut World, c: &Crew, parts: &[Part], dt: f32) {
    let ground = |at: Vec3, high: f32| Vec3::new(at.x, high, at.z);
    for (b, s, t, a) in w.query::<(&Bit, &Shape, &mut Transform, &mut Animator)>() {
        // (A part's own middle is where its frame begins; its feet are on the ground.)
        let high = parts.get(s.hull_index()).map_or(1.0, |p| p.com.y);
        if b.kind == 6 {
            t.pos = if c.flag >= 2 { Vec3::from(c.flag_at) } else { AWAY };
            let v = Vec3::from(c.flag_v);
            t.rot = upright(level(v).normalize_or(Vec3::X), Vec3::Y);
            if c.flag == 2 {
                (a.clip, a.time) = (1, (a.time + 3.5 * dt).fract());
            } else {
                a.clip = 2;
            }
            continue;
        }
        let r = &c.refs[b.of as usize % REFS];
        let legs = b.kind % 2 == 0;
        t.pos = ground(up(r.at), high);
        t.rot = upright(up(if legs { r.legs } else { r.faces }), Vec3::Y);
        let speed = up(r.v).length();
        let (k, u, _) = gait(speed);
        let near = if u > 0.5 { k + 1 } else { k };
        let when = |clip: u32| if clip == STAND { r.idle } else { r.stride };
        // (A number that jumps with the pose it is torn into.)
        let odd = |n: u32| ((r.pose * 7 + n * 13 + b.kind) % 20) as f32 / 20.0;
        if b.kind >= 2 {
            // Two more of it, each in one colour, that show beside it now and then.
            let on = r.torn > 0.35 && odd(3) < 0.7;
            let side = if b.kind < 4 { 1.0 } else { -1.0 };
            let off = upright(up(r.faces), Vec3::Y) * Vec3::new(0.10 * (odd(5) - 0.5), 0.05 * (odd(9) - 0.5), side * (0.05 + 0.14 * odd(4)));
            t.pos = if on { t.pos + off * r.torn } else { AWAY };
            (a.clip, a.time, a.from, a.from_time, a.fade) = (10 + b.kind / 2, odd(1), near, when(near), 0.40);
        } else if r.torn > 0.0 {
            // (No less than half of it: the paint goes with the pose that is the stronger one.)
            (a.clip, a.time, a.from, a.from_time, a.fade) = (TORN, r.pose as f32 / 20.0 + 0.01, near, when(near), 1.0 - (0.55 + 0.45 * r.torn * odd(2).sqrt()));
        } else if r.shows > 0.0 && (!legs || r.sign == READY || r.sign == 0 && a.clip == READY) {
            let sign = if r.sign != 0 { r.sign } else { a.clip.clamp(READY, DEAD) };
            (a.clip, a.time, a.from, a.from_time, a.fade) = (sign, if r.sign == 0 && sign == READY { 0.0 } else { r.since }, near, when(near), 1.0 - r.shows);
        } else {
            (a.clip, a.time, a.from, a.from_time, a.fade) = (k + 1, r.stride, k, when(k), 1.0 - u);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use russet_core::App;
    use russet_core::grunge::Parts;

    fn game(drill: u32, seed: u64) -> App {
        crate::plug_in();
        let mut s = russet_core::scene::Scene::load_text(concat!(env!("CARGO_MANIFEST_DIR"), "/scenes/field.ron"), include_str!("../scenes/field.ron")).unwrap();
        s.seed = seed;
        let mut app = App::from_scene(s).unwrap();
        for (_, p) in app.world.query::<(&crate::Pad, &mut Play)>() {
            (p.drill, p.auto) = (drill, 1);
        }
        app
    }

    fn crew(app: &App) -> Crew {
        *app.world.query_ref::<&Crew>().next().unwrap()
    }

    fn play(app: &App) -> Play {
        *app.world.query_ref::<&Play>().next().unwrap()
    }

    /// Both halves have the clips this counts on, there are three, and there is nothing to touch.
    #[test]
    fn they_are_only_drawn() {
        let mut app = game(MATCH, 1);
        app.frame(app.cfg.frame_ns);
        let parts = app.world.resource::<Parts>().0.clone();
        for n in ["ref_legs", "ref_top"] {
            let p = parts.iter().find(|p| p.name == n).unwrap();
            assert_eq!(p.clips.iter().map(|c| c.name.as_str()).collect::<Vec<_>>(), CLIPS);
        }
        let bits: Vec<Entity> = app.world.query_ref::<(Entity, &Bit)>().map(|x| x.0).collect();
        assert_eq!(bits.len(), REFS * 6 + 1);
        assert!(bits.iter().all(|e| app.world.get::<Collider>(*e).is_some_and(|c| c.layer == 0 && c.mask == 0)));
    }

    /// The ball goes straight through one of them, as if nobody were there.
    #[test]
    fn nothing_bumps_into_them() {
        use russet_core::components::Velocity;
        let mut end = Vec::new();
        for there in [true, false] {
            let mut app = game(crate::play::PASSING, 4);
            app.frame(app.cfg.frame_ns);
            let at = Vec3::new(20.0, 0.0, 18.0);
            let ball = app.world.query_ref::<(Entity, &flight::Ball)>().next().unwrap().0;
            let grips: Vec<Entity> = app.world.query_ref::<(Entity, &crate::grip::Grip)>().map(|x| x.0).collect();
            grips.into_iter().for_each(|g| {
                app.world.despawn(g);
            });
            app.world.get_mut::<Transform>(ball).unwrap().pos = at + Vec3::new(-1.5, 1.2, 0.0);
            *app.world.get_mut::<Velocity>(ball).unwrap() = Velocity { lin: Vec3::new(9.0, 1.0, 0.0), ang: Vec3::ZERO };
            for _ in 0..18 {
                for (t, b) in app.world.query::<(&mut Transform, &Bit)>() {
                    if b.kind < 6 {
                        t.pos = if there { Vec3::new(at.x, t.pos.y.max(0.9), at.z) } else { AWAY };
                    }
                }
                for c in app.world.query::<&mut Crew>() {
                    c.refs[0].at = if there { flat(at) } else { [0.0, -200.0] };
                }
                app.frame(app.cfg.frame_ns);
            }
            end.push(app.world.get::<Transform>(ball).unwrap().pos);
        }
        assert!(end[0].x > 20.8 && end[0].distance(end[1]) < 1e-4, "{end:?}");
    }

    /// They keep up with the play, on their own feet, and are broken only as long as somebody is in them.
    #[test]
    fn they_follow_the_play() {
        let mut app = game(MATCH, 3);
        let (mut torn, mut whole, mut worst, mut signs) = (0, 0, 0.0f32, [0; 5]);
        let (mut was, mut n) = (Crew::default(), 0);
        for _ in 0..60 * 150 {
            app.frame(app.cfg.frame_ns);
            let (c, p) = (crew(&app), play(&app));
            let ball = app.world.query_ref::<(&flight::Ball, &Transform)>().next().unwrap().1.pos;
            let near = (0..REFS).map(|k| up(c.refs[k].at).distance(level(ball))).fold(f32::MAX, f32::min);
            if p.phase == LIVE {
                worst = worst.max(near);
            }
            for k in 0..REFS {
                let (a, b) = (&was.refs[k], &c.refs[k]);
                if was.count == c.count {
                    // (Two steps to a frame.)
                    assert!(up(a.at).distance(up(b.at)) < (TOP + 0.1) / 60.0, "one jumps");
                }
                if b.sign >= READY && a.sign != b.sign {
                    signs[(b.sign - READY) as usize] += 1;
                }
                if b.torn > 0.0 { torn += 1 } else { whole += 1 }
            }
            (was, n) = (c, n.max(p.count));
        }
        assert!(n > 5, "{n} plays");
        assert!(worst < 24.0, "nobody nearer than {worst:.0} m to the ball");
        // (How often is a matter of luck in one match: three more of them.)
        for seed in 4..7 {
            let mut app = game(MATCH, seed);
            for _ in 0..60 * 100 {
                app.frame(app.cfg.frame_ns);
                let c = crew(&app);
                for r in &c.refs[..REFS] {
                    if r.torn > 0.0 { torn += 1 } else { whole += 1 }
                }
            }
        }
        assert!(torn > 0 && whole > 120 * torn, "torn {torn}, whole {whole}");
        assert!(signs[0] > 5 && signs[2..].iter().sum::<i32>() > 4, "signs {signs:?}");
    }

    /// A foul brings a flag out of a hand and onto the grass near by, for the rest of the play.
    #[test]
    fn a_flag_flies_and_lies() {
        let mut app = game(MATCH, 2);
        for _ in 0..60 * 3 {
            app.frame(app.cfg.frame_ns);
        }
        for (_, p) in app.world.query::<(&crate::Pad, &mut Play)>() {
            p.tally[FLAGS] += 1;
            p.flag_at = p.line + 9.0;
        }
        let (mut flew, count) = (0, play(&app).count);
        for _ in 0..60 * 4 {
            app.frame(app.cfg.frame_ns);
            let c = crew(&app);
            flew += (c.flag == 2) as u32;
            if c.count != count {
                break;
            }
            if c.flag == 3 {
                assert!(flew > 20, "it flew for {flew} frames");
                assert!(up(c.refs[c.by as usize].at).distance(level(Vec3::from(c.flag_at))) < 16.0);
                return;
            }
        }
        panic!("no flag on the grass: {:?}", crew(&app));
    }
}
