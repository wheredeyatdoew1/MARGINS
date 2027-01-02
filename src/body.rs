//! A player's body: fifteen limbs that are always bodies of their own, held in shape by muscles.
//!
//! Nobody is ever "animated": a pose is what the muscles are told to go for, and what comes of it is
//! up to whatever else pulls and pushes. What feet do for a person who stands (push off, bear the
//! weight, keep upright) is given to the whole body at once, never more than a foothold and the
//! player's own strength could: that is `Feet`. Off their feet they get none of it.

use crate::traits::{AGILITY, SPEED, STRENGTH};
use crate::{fingers, low, moves, rise, temper, wear};
use crate::{Athlete, DOWN, FALL, LEAP, RISE, UP};
use glam::{Mat3, Quat, Vec3};
use russet_core::components::{Transform, Velocity};
use russet_core::doll::{DollShape, Limb};
use russet_core::joints::{Drive, Joint};
use russet_core::muscle::{Body, Want, capped, level, turned, upright, vector};
use russet_core::rigid::{Collider, RigidBody};
use russet_core::turn::Turn;
use russet_ecs::{Entity, World};

// The limbs, in the order tools/gen_field.py lists them. A side is 0 (right) or 1 (left).
pub const PELVIS: usize = 0;
pub const CHEST: usize = 1;
pub const HEAD: usize = 2;
pub const fn arm(side: usize) -> usize {
    3 + 6 * side
}
pub const fn fore(side: usize) -> usize {
    4 + 6 * side
}
pub const fn hand(side: usize) -> usize {
    5 + 6 * side
}
pub const fn thigh(side: usize) -> usize {
    6 + 6 * side
}
pub const fn shin(side: usize) -> usize {
    7 + 6 * side
}
pub const fn foot(side: usize) -> usize {
    8 + 6 * side
}
pub const LIMBS: usize = 15;

/// Layers: the ground, the ball, and one for each player (their own limbs pass through each other).
pub const GROUND: u32 = 1;
pub const BALL: u32 = 2;
pub fn layer(slot: u32) -> u32 {
    1 << (8 + slot % 22)
}

pub const G: f32 = 9.81;

/// All the layers of players.
const PLAYERS: u32 = 0x3fff_ff00;

/// Where a side is: +1 right, -1 left.
pub fn sign(side: usize) -> f32 {
    if side == 0 { 1.0 } else { -1.0 }
}

/// Puts a player down at `at` (on the ground), looking along `ahead`, all limbs at rest.
pub fn embody(w: &mut World, e: Entity, a: &Athlete, s: &DollShape, at: Vec3, ahead: Vec3) {
    let turn = upright(ahead, Vec3::Y);
    let own = layer(a.slot);
    let whole: f32 = s.limbs.iter().map(|l| l.mass).sum();
    let mut made = [Entity { index: 0, generation: u32::MAX }; LIMBS];
    for (i, l) in s.limbs.iter().enumerate() {
        let pos = at + Vec3::Y * s.high + turn * l.mid;
        let is_foot = l.sole > 0.0;
        let b = w.spawn((
            Limb { of: [e.index, e.generation], limb: i as u32, loose: 1, hurt: 0.0 },
            Transform { pos, rot: (turn * l.turn).unit(), scale: 1.0 },
            Velocity::default(),
            l.shape(),
            RigidBody { mass: l.mass * a.mass / whole, friction: if wear::hangs(a, i) { DRAGS } else { GRIP }, restitution: 0.05, lin_damping: 0.0, ang_damping: if wear::hangs(a, i) { TIRES } else { 0.4 }, ..Default::default() },
            Collider { layer: own, mask: !own & if is_foot && !wear::hangs(a, i) { !GROUND } else { u32::MAX }, sensor: 0 },
        ));
        if let Some(on) = l.on {
            w.insert(b, Joint { parent: [made[on].index, made[on].generation], max_torque: l.rub, ..l.joint });
            w.insert(b, Drive::default());
            w.insert(b, russet_core::artic::Articulated::default());
        }
        made[i] = b;
    }
}

/// What has just come loose only trails over the ground from here on.
pub fn lets_go(w: &mut World, a: &Athlete, b: &[Body]) {
    for (k, x) in b.iter().enumerate().filter(|x| wear::hangs(a, x.0)) {
        if let Some(r) = w.get_mut::<RigidBody>(x.e) {
            (r.friction, r.ang_damping) = (DRAGS, TIRES);
        }
        if let Some(c) = w.get_mut::<Collider>(x.e).filter(|_| [foot(0), foot(1)].contains(&k)) {
            c.mask = !layer(a.slot);
        }
    }
}
const DRAGS: f32 = 0.15;
/// And how soon what swings there comes to rest.
const TIRES: f32 = 2.0;

/// All its limbs, in order; false if one is missing.
pub fn gather(w: &World, s: &DollShape, e: Entity, out: &mut Vec<Body>) -> bool {
    out.clear();
    for (b, l, x, v) in w.query_ref::<(Entity, &Limb, &Transform, &Velocity)>() {
        if l.of == [e.index, e.generation] && (l.limb as usize) < s.limbs.len() {
            let k = l.limb as usize;
            let none = Body { e: b, x: *x, v: *v, r: (x.rot * s.limbs[k].turn.inverse()).unit(), hurt: -1.0 };
            if out.len() <= k {
                out.resize(k + 1, none);
            }
            out[k] = Body { hurt: 0.0, ..none };
        }
    }
    out.len() == s.limbs.len() && out.iter().all(|b| b.hurt >= 0.0)
}

/// Where point `p` of the resting figure is now, on limb `k`.
pub fn point(s: &DollShape, b: &[Body], k: usize, p: Vec3) -> Vec3 {
    b[k].x.pos + b[k].r * (p - s.limbs[k].mid)
}

/// How a chain of two (arm, leg) reaches from `from` to `to`; the joint between them bends out
/// towards `out`. How the two are turned from rest.
fn reach(joints: [Vec3; 3], axis: Vec3, from: Vec3, to: Vec3, out: Vec3) -> (Quat, Quat) {
    let (u, v) = (joints[1] - joints[0], joints[2] - joints[1]);
    let (a, b) = (u.length(), v.length());
    let d = to - from;
    let far = d.length().clamp((a - b).abs() + 0.05, (a + b) * 0.997);
    let way = d.normalize_or(Vec3::NEG_Y);
    let out = (out - way * out.dot(way)).normalize_or(Vec3::Y);
    let along = (a * a + far * far - b * b) / (2.0 * far);
    let mid = way * along + out * (a * a - along * along).max(0.0).sqrt();
    // (It bends about this, the way its hinge goes.)
    let n = out.cross(way);
    (framed(u, axis, mid, n), framed(v, axis, way * far - mid, n))
}

/// Turned so that the way `a` at rest goes along `d`, with `k` (about square to it) kept near `n`.
fn framed(a: Vec3, k: Vec3, d: Vec3, n: Vec3) -> Quat {
    let of = |x: Vec3, y: Vec3| {
        let x = x.normalize_or(Vec3::NEG_Y);
        let y = (y - x * y.dot(x)).normalize_or(Vec3::Z);
        Mat3::from_cols(x, y, x.cross(y))
    };
    Quat::from_mat3(&(of(d, n) * of(a, k).transpose())).unit()
}

/// A turn of the hand against the forearm (which goes `way`), no further than a wrist goes: round it, and off it.
fn wrists(q: Quat, way: Vec3) -> Quat {
    let along = Vec3::new(q.x, q.y, q.z).dot(way);
    let round = Quat::from_xyzw(way.x * along, way.y * along, way.z * along, q.w);
    let round = if round.length_squared() > 1e-8 { round.normalize() } else { Quat::IDENTITY };
    let off = vector((q * round.inverse()).unit());
    let round = vector(round.unit()).dot(way).clamp(-1.65, 1.65);
    (turned(off.normalize_or(Vec3::X), off.length().min(0.95)) * turned(way, round)).unit()
}

/// Sine of a whole number of turns `u` (the same bits everywhere).
pub fn wave(u: f32) -> f32 {
    libm::sinf(core::f32::consts::TAU * u)
}

/// The middle of its weight, how fast that goes, and its mass.
pub fn weight(s: &DollShape, b: &[Body]) -> (Vec3, Vec3) {
    russet_core::muscle::weight(s, b)
}

/// Puts every limb where its muscles would have it, its lowest sole on the grass.
fn poses(w: &mut World, s: &DollShape, b: &mut [Body], want: &[Want]) {
    let soles = |b: &[Body]| (0..2).map(|k| russet_core::muscle::lowest(&s.limbs[foot(k)], &b[foot(k)])).fold(9.0, f32::min);
    for _ in 0..s.limbs.len() {
        // (Whatever it hangs on first, in whichever order they are kept.)
        for k in 0..s.limbs.len() {
            let Some(on) = s.limbs[k].on else { continue };
            let r = (b[on].r * want[k].to).unit();
            let at = point(s, b, on, s.limbs[k].at);
            b[k].r = r;
            b[k].x.pos = at + r * (s.limbs[k].mid - s.limbs[k].at);
            b[k].x.rot = (r * s.limbs[k].turn).unit();
        }
    }
    let down = soles(b);
    for x in b.iter_mut() {
        x.x.pos.y -= down;
        x.v = Velocity::default();
        w.insert(x.e, x.x);
        w.insert(x.e, x.v);
    }
}

/// The last of a push off the ground for a leap: whatever spin a stride had goes out through the foot that
/// pushes, but for what brings it upright on the way.
pub fn sprung(s: &DollShape, b: &mut [Body], com: Vec3, vel: Vec3, ahead: Vec3) {
    let (mut l, mut i) = (Vec3::ZERO, 0.0);
    for (x, q) in b.iter().zip(&s.limbs) {
        let r = x.x.pos - com;
        l += q.mass * r.cross(x.v.lin - vel);
        i += q.mass * r.length_squared();
    }
    let off = vector((upright(ahead, Vec3::Y) * b[PELVIS].r.inverse()).unit());
    // (Most of its weight is above and below, not beside: about as heavy to pitch as all of `i`.)
    let turn = capped(off * 1.5 - l / i.max(0.1), 3.0);
    for x in b.iter_mut() {
        x.v.lin += turn.cross(x.x.pos - com);
        x.v.ang += turn;
    }
}

/// How much of whoever lies on the ground holds on to it.
const GRIP: f32 = 0.7;

/// How high the hips are when it stands.
pub fn standing(s: &DollShape) -> f32 {
    let g = &s.legs[0];
    (g.hip.distance(g.knee) + g.knee.distance(g.ankle)) * 0.985 - g.sole.y
}

/// What a body of this weight and with legs this long makes of the same strength: how fast it runs flat
/// out, how hard it pushes off when free, and how hard against somebody. Each is 1 for 90 kg on legs
/// of a metre. A heavy one gets going later and never as fast, and carries more into whoever it hits.
pub fn heft(mass: f32, leg: f32) -> [f32; 3] {
    let light = 90.0 / mass;
    [libm::powf(light, 0.16) * libm::powf(leg, 0.35), libm::powf(light, 0.38), libm::powf(light, 0.22)]
}

/// How fast it could go now (m/s), flat out.
pub fn top_speed(a: &Athlete) -> f32 {
    // (With a ball under the arm a little less.)
    // (On one leg not half as fast.)
    (6.2 + 3.1 * a.live[SPEED] / 99.0) * a.pace * if a.carries != 0 { 0.94 } else { 1.0 } * if wear::hops(a).is_some() { 0.52 } else { 1.0 }
}

/// Rounds of both legs a second at `pace` (m/s), for legs of a metre: quick steps, long ones only at speed.
fn rounds(pace: f32) -> f32 {
    pace / (0.80 + 0.30 * pace)
}

/// Where a stride is: how much of it a foot is on the ground, and rounds a second.
struct Stride {
    duty: f32,
    rate: f32,
    /// How far it is a run (0 to 1), and how fast it goes round as if.
    going: f32,
    pace: f32,
}

/// The stride for what it does and wants. Whoever wants to be off somewhere else steps at once, and quicker.
fn stride(a: &Athlete, n: &Intent, speed: f32, wants: f32) -> Stride {
    let pace = if n.churn && n.held > 0.0 { speed.max(0.55 * n.go.length()) } else { speed.max((0.45 * wants).min(3.2)) };
    let urge = if a.mode == UP { (wants / 4.0).min(1.0) } else { 0.0 };
    if wear::hops(a).is_some() {
        // One leg does it all: a push, a moment in the air, and down on it again.
        return Stride { duty: 0.60, rate: if pace > 0.25 { 2.0 + 0.10 * pace } else { 0.0 }, going: (pace / 1.2).min(1.0), pace };
    }
    let pace = pace * (1.0 - 0.45 * n.chops);
    let duty = (0.64 - 0.045 * pace).clamp(0.32, 0.64);
    let rate = rounds(pace).max(if pace > 0.25 { 0.9 } else { 0.0 }).max(2.5 * urge) * (1.0 + 0.7 * n.chops);
    // (Off the ground it hurries to get a foot down.)
    let flies = [0.0, 0.5].iter().all(|k| (a.gait + k).fract() >= duty);
    let rate = if flies { rate * (1.0 + 1.2 * urge) } else { rate };
    Stride { duty, rate, going: (pace / 1.2).min(1.0), pace }
}

/// Where an arm is to be: its hand at `at`, with so much of its strength.
#[derive(Clone, Copy, Default)]
pub struct Arm {
    pub at: Option<Vec3>,
    pub tone: f32,
    pub firm: f32,
}

/// What the player wants of the body in this step.
#[derive(Clone, Copy, Default)]
pub struct Intent {
    /// Where to and how fast (m/s, level).
    pub go: Vec3,
    /// Which way to look; zero: where it goes.
    pub face: Vec3,
    /// How far down to get (0 to 1), and how far to lean the way it goes.
    pub low: f32,
    pub lean: Vec3,
    /// Legs that keep driving whatever hangs on them.
    pub churn: bool,
    /// Held at so many places, on so many legs.
    pub held: f32,
    pub legs_held: f32,
    pub arms: [Arm; 2],
    /// Which way each palm faces, and about which way its fingers go; and what the fingers do.
    pub palms: [Option<(Vec3, Vec3)>; 2],
    pub fingers: [fingers::Shape; 2],
    /// Something it turns its head to (where that is).
    pub look: Option<Vec3>,
    /// How the chest turns against the hips (radians, about up).
    pub twist: f32,
    /// How the back bends at the waist, as a lean in the body's own frame (ahead, to the right), and how much of the
    /// chest's own swing a catch takes out of it (0 to 1).
    pub bend: [f32; 2],
    pub still: f32,
    /// Where the chest looks in a dive; zero: down.
    pub fronts: Vec3,
    /// What its own hands are pulled by (N).
    pub hangs: f32,
    /// A hard push off one foot (m/s^2), for a cut.
    pub kick: Vec3,
    /// How much of their hold its feet have lost, and how much it only takes short quick steps (0 to 1).
    pub slips: f32,
    pub chops: f32,
    /// Feet set apart along this way, by so much (m): which one is in front, and how far it is off the ground.
    pub stance: Vec3,
    pub front: usize,
    pub lifts: f32,
    /// The play is over; somebody lies on it.
    pub over: bool,
    pub pinned: bool,
    /// How far down its back is to bend for a ball ([`crate::low`]).
    pub dips: f32,
    /// How much it matters to be on its feet again ([`rise::urge`]).
    pub urge: f32,
    /// A line its feet stay inside of ([`crate::lines`]).
    pub edge: Option<crate::lines::Edge>,
    /// A leg that kicks a ball ([`crate::kicks`]).
    pub leg: Option<crate::kicks::Leg>,
    /// Down on one knee, to hold one.
    pub kneels: bool,
    /// Before the ball is snapped: nothing takes its footing, and arms and legs go by those of others.
    pub steady: bool,
    /// Braced against somebody it blocks: feet wide and hips low, it isn't knocked over so soon.
    pub braced: bool,
    /// It has only just come: it is as it wants to be at once, whatever it is built like at rest.
    pub at_once: bool,
    /// Somebody else gets up first: it stays, and makes room that way.
    pub waits: bool,
    pub room: Vec3,
}

/// Moves one player's body on by a step: what its feet give it, and what its muscles go for.
#[allow(clippy::too_many_arguments)]
pub fn drive(w: &mut World, s: &DollShape, hands: &[Option<fingers::Hand>; 2], a: &mut Athlete, b: &mut [Body], n: &Intent, want: &mut Vec<Want>, dt: f32) {
    let (com, vel) = weight(s, b);
    let hips = point(s, b, PELVIS, 0.5 * (s.legs[0].hip + s.legs[1].hip));
    let up = b[PELVIS].r * Vec3::Y;
    let spine = b[CHEST].r * Vec3::Y;
    // How upright the whole of it is: hips that only roll under a chest that stays are no fall.
    let tilt = (point(s, b, CHEST, s.limbs[CHEST].mid + Vec3::Y * 0.12) - hips).normalize_or(Vec3::Y).y;
    let tall = standing(s);
    let str = a.live[STRENGTH] / 99.0;
    let quick = a.live[AGILITY] / 99.0;
    a.clock += dt;
    apart(w, a, b, n.steady);
    if n.steady {
        (a.footing, a.jolt) = (1.0, 0.0);
    }
    // A hit takes the footing: what changed its speed that it didn't do itself.
    let hit = if n.steady { 0.0 } else { ((vel - Vec3::from_array(a.expect)).length() - 0.015).max(0.0) };
    if a.throws >= 0.0 && hit > 0.10 {
        // (It goes into a throw that is under way.)
        a.shoved = (Vec3::from_array(a.shoved) + capped(vel - Vec3::from_array(a.expect), 4.0)).to_array();
    }
    if a.mode == UP {
        a.footing = (a.footing - if n.braced { 0.45 } else { 1.0 } * hit * (0.50 - 0.50 * str - 0.08 * quick).max(0.05) * (90.0 / a.mass)).max(0.0);
        a.jolt += hit;
    }
    // What the ground (and whoever comes down on top) stops it by.
    match a.mode {
        // (The hit that takes them off their feet counts as well.)
        UP => a.slam = 0.9 * a.jolt,
        FALL | LEAP => a.slam += hit,
        DOWN if a.slam >= 0.0 && a.clock < 0.3 => a.slam += hit,
        _ => {}
    }
    a.shook = (a.shook - dt).max(0.0);
    a.lands = (a.lands - dt).max(0.0);
    a.jolt *= 1.0 - 5.0 * dt;
    a.footing = (a.footing + dt * (0.55 + 0.65 * str + 0.35 * quick)).min(1.0);
    // (Down in a moment, up again more slowly.)
    let dips = if a.mode == UP { n.dips } else { 0.0 };
    a.dips += (dips - a.dips).clamp(if hips.y > 0.85 * standing(s) { -6.0 } else { -1.8 } * dt, 6.5 * dt);
    let slides = low::slides(a) && (a.mode == LEAP || a.mode == DOWN && a.clock < 0.8);
    let (bears, feel) = ground(s, a, b, n, hips, dt);
    let weighs = libm::powf(a.mass / 90.0, 0.8);
    let foothold = feel * a.footing * (1.0 - (0.30 * n.legs_held.min(2.0) * (1.15 - 0.4 * str) / weighs).min(0.8));
    // Which of the two has it lost?
    let bottom = |b: &[Body], k: usize| russet_core::muscle::lowest(&s.limbs[k], &b[k]);
    let trunk = [PELVIS, CHEST, HEAD, thigh(0), thigh(1), fore(0), fore(1)].into_iter().map(|k| bottom(b, k)).fold(f32::MAX, f32::min);
    let next = match a.mode {
        // (Nothing holds up somebody whose feet have both left the ground.)
        // (A head that has gone: it staggers about for a while, and that is it.)
        UP | RISE | LEAP if a.fits > 0.6 * wear::FITS => FALL,
        DOWN if a.fits >= 0.0 => DOWN,
        // (Before the snap nobody falls who bends down for the ball or into their stance.)
        UP if n.steady && hips.y > 0.30 * tall => UP,
        UP if feel < 0.05 || tilt < 0.62 - 0.45 * a.dips - if n.braced { 0.14 } else { 0.0 } || spine.y < 0.40 - 0.55 * a.dips || hips.y < (if n.kneels { 0.34 } else { 0.52 - 0.12 * a.dips }) * tall => FALL,
        // Down under a ball it stays as it is until it is on the ground, and lies there no longer than it takes.
        LEAP if low::slides(a) && a.clock > 0.10 && (trunk < 0.05 || hips.y < 0.30 * tall) => DOWN,
        LEAP if low::slides(a) => if a.clock > 0.8 { FALL } else { LEAP },
        LEAP if a.clock > 0.25 && (trunk < 0.05 || hips.y < 0.6 * tall) => FALL,
        // (A jump that comes down on its feet.)
        // (A dive doesn't come down on them.)
        LEAP if a.dove != 0 && a.clock > 0.2 && vel.y < 0.0 && hips.y < 0.9 * tall => FALL,
        LEAP if a.dove == 0 && a.clock > 0.2 && vel.y < 0.0 && hips.y < tall && up.y > 0.8 => UP,
        // Set down on its feet again before it has tipped over.
        FALL if a.dove == 0 && a.clock > 0.08 && a.air == 0.0 && n.held < 1.5 && tilt > 0.88 && up.y > 0.80 && hips.y > 0.80 * tall && vel.y.abs() < 1.2 => UP,
        FALL if trunk < 0.03 => DOWN,
        FALL if a.clock > 2.5 => DOWN,
        // (Not from under somebody, unless they never move.)
        DOWN if n.held < 0.5 && !n.waits && a.clock > rise::waits(a, n.over, n.urge) + if n.pinned { 1.5 } else { 0.0 } => RISE,
        RISE if a.rises >= 1.0 - 0.20 * n.urge && up.y > 0.93 - 0.20 * n.urge && spine.y > 0.9 - 0.25 * n.urge && hips.y > (0.88 - 0.12 * n.urge) * tall => UP,
        // (All of the way and as good as upright, only bowed over a ball or on a stiff leg: that is up.)
        RISE if a.rises >= 1.0 && a.clock > 2.4 && up.y > 0.80 && spine.y > 0.62 && hips.y > 0.74 * tall => UP,
        // (Nor against somebody who lies on it: those go first.)
        // (All of the way and still not upright: leaning on something. Once more, then.)
        RISE if a.clock > if a.rises >= 1.0 { 2.6 } else { 5.0 } || n.pinned && a.rises < 0.05 && a.clock > 0.75 && hips.y < 0.30 * tall => DOWN,
        m => m,
    };
    let was = a.mode;
    if next != a.mode {
        let (fell, was) = (a.mode == FALL, a.mode);
        (a.mode, a.clock) = (next, 0.0);
        if next == UP {
            a.footing = if fell { 0.35 } else if a.hurdle >= 0.0 { 0.9 } else { 0.7 + 0.25 * n.urge };
            if a.hurdle >= 0.0 {
                // (Down on the leg that went first, which takes it all up, and on.)
                (a.lands, a.gait) = (LANDS, if a.bend > 0.0 { 0.04 } else { 0.54 });
            }
            (a.plant, a.dove) = (1.0, 0);
            if n.over && a.rises > 0.0 && a.slam >= DAZES {
                a.shook = if a.temper == temper::GRITTY { 0.8 } else { 1.4 };
            }
            a.rises = 0.0;
        }
        if next == RISE {
            a.footing = a.footing.max(0.7);
            rise::begin(a, spine, b[CHEST].r * Vec3::X, n.urge);
            a.aim = b[PELVIS].r.to_array();
        } else if was == RISE && next == DOWN {
            (a.slam, a.rises) = (-1.0, 0.0);
        }
        // Feet only meet the ground when they don't carry it.
        for k in [foot(0), foot(1)] {
            if let Some(c) = w.get_mut::<Collider>(b[k].e) {
                c.mask = !layer(a.slot) & if !wear::hangs(a, k) && matches!(next, UP | RISE) || low::slides(a) { !GROUND } else { u32::MAX };
            }
        }
    }
    let feet = a.mode == UP || a.mode == RISE;
    // The way it looks turns only so fast.
    let old = Vec3::new(a.ahead[0], 0.0, a.ahead[1]);
    let face = if a.dove != 0 && a.mode == LEAP { Vec3::new(a.boom_way[0], 0.0, a.boom_way[1]) } else if n.face != Vec3::ZERO { n.face } else { n.go };
    if face.length_squared() > 0.04 && a.mode != DOWN && a.mode != FALL && a.mode != RISE {
        let f = face.normalize();
        let angle = vector(Quat::arc(old, f)).y;
        // (After the play nobody whips round.)
        // (Nor does anybody turn much with nothing under their feet.)
        let most = if a.mode == LEAP && a.dove == 0 && a.hurdle < 0.0 { 1.6 } else if n.over { 3.2 } else { 6.0 + 8.5 * moves::nimble(a) } * dt;
        let new = turned(Vec3::Y, angle.clamp(-most, most)) * old;
        let new = level(new).normalize_or(old);
        a.ahead = [new.x, new.z];
    }
    let ahead = Vec3::new(a.ahead[0], 0.0, a.ahead[1]);
    let side = Vec3::new(-ahead.z, 0.0, ahead.x);
    let mut push = Vec3::ZERO;
    let mut lean = Vec3::ZERO;
    if a.mode == RISE {
        // (Off the ground it turns to where it has to go, on its way up.)
        if n.urge > 0.3 && a.rises > 0.34 && n.go.length_squared() > 1.0 {
            let old = Vec3::new(a.ahead[0], 0.0, a.ahead[1]);
            let most = 5.5 * n.urge * dt;
            let new = level(turned(Vec3::Y, vector(Quat::arc(old, n.go.normalize())).y.clamp(-most, most)) * old).normalize_or(old);
            a.ahead = [new.x, new.z];
        }
        // On to the next stage as fast as the body keeps up with it.
        let goal = upright(Vec3::new(a.ahead[0], 0.0, a.ahead[1]), rise::up(a));
        let (aim, left) = led(Quat::from_array(a.aim), goal, rise::TURNS * (1.0 + 1.1 * n.urge) * dt);
        // (It doesn't run ahead of a body that something holds back.)
        let behind = vector((aim * b[PELVIS].r.inverse()).unit()).length();
        // (Flat on the ground it first has to get its hips up, before it can turn.)
        let slack = if a.rises < 0.30 { 1.1 } else { 0.6 };
        if behind < slack {
            a.aim = aim.to_array();
        } else if a.rises < 0.30 && a.clock > 0.8 {
            // (Lying on an arm, or crooked: the other way round, then.)
            (a.clock, a.bend) = (0.1, -a.bend);
            let was = a.route;
            rise::begin(a, spine, b[CHEST].r * Vec3::X * -1.0, n.urge);
            if a.route == was {
                (a.route, a.ahead) = ((was + 1) % 2, a.ahead.map(|x| -x));
            }
            a.aim = b[PELVIS].r.to_array();
        }
        if hips.y > (rise::high(a) - 0.20) * tall && (left < 0.45 && behind < slack || a.clock > 3.2) {
            a.rises = (a.rises + dt / rise::takes(a, n.over, n.urge)).min(1.0);
        }
    }
    // Nobody has hold of it and nothing hit it: what it does is all its own.
    let calm = if a.mode == UP { 1.0 - (n.held + n.legs_held + (n.hangs > 60.0) as u32 as f32 + 0.6 * a.jolt).min(1.0) } else { 0.0 };
    let off = if a.mode == RISE { rise::off(a, n.urge) } else { 1.0 };
    // (What it still has of its speed it keeps, if that is the way.)
    let err = if a.mode == RISE { (n.go * 0.85 * off).lerp(level(vel), if level(vel).dot(n.go) > 0.0 { n.urge * (1.0 - off) } else { 0.0 }) } else { n.go } - level(vel);
    a.expect = (vel - Vec3::Y * G * dt).to_array();
    if feet {
        // Pushing off: quick feet when free, strong legs against whoever holds on.
        let strong = a.drive * (2.6 + 9.5 * str) * if n.churn { 1.25 } else { 0.85 };
        let own = foothold * if a.mode == RISE { 0.3 + 0.6 * off } else { 1.0 };
        push = if n.held + (n.hangs > 60.0) as u32 as f32 > 0.0 { capped(err * 14.0, strong * own) } else { moves::steer(a, level(vel), level(vel) + err) * own * (1.0 - n.slips) } + n.kick * foothold;
        // It comes from the feet: all of it while one stands, hardly any between two steps.
        let st = stride(a, n, level(vel).length(), err.length());
        let hops = wear::hops(a);
        let stands = (0..2).any(|k| hops.is_none_or(|h| h == k) && (a.gait + 0.5 * k as f32).fract() < st.duty);
        push *= if stands { 1.0 + 0.30 * calm * st.going } else { 1.0 - 0.70 * calm * st.going };
        let ease = (12.0 * dt).min(1.0);
        a.drives = [a.drives[0] + (push.x - a.drives[0]) * ease, a.drives[1] + (push.z - a.drives[1]) * ease];
        // Bearing its weight: hips back up to where they belong, never by more than its legs have.
        // (Deeper the faster it goes and the harder it pushes: legs need the room.)
        let drives = Vec3::new(a.drives[0], 0.0, a.drives[1]);
        let sink = calm * (0.020 * (level(vel).length() / 8.0).min(1.0) + 0.0022 * drives.length().min(18.0));
        let high = tall * if a.mode == RISE { rise::high(a) } else if n.kneels { 0.60 } else { 0.965 - 0.30 * n.low.max(a.dips) - 0.07 * a.dips - sink };
        // Down onto each step and up again off it, no quicker than a body falls.
        let round = core::f32::consts::TAU * if hops.is_some() { 1.0 } else { 2.0 } * st.rate;
        let (bob, at) = match hops {
            // (Once each time round, and higher.)
            Some(h) => (st.going * (9.0 / (round * round).max(1.0)).min(0.060), a.gait + 0.5 * h as f32 - 0.5 * st.duty - 0.5),
            None => (calm * st.going * (8.5 / (round * round).max(1.0)).min(0.035), 2.0 * (a.gait - 0.5 * (st.duty + 0.5))),
        };
        let (cos, sin) = (wave(at + 0.25), wave(at));
        // (Down no quicker than it falls: feet don't pull.)
        let most = G * (1.15 + 1.35 * str + if a.lands > 0.0 { 3.6 } else { 0.0 }) * if a.mode == RISE { 1.0 } else { 0.35 + 0.65 * foothold };
        // (And up in one go only as far as legs push in a moment.)
        let high = if a.mode == RISE { high.min(hips.y + 0.10 + 0.07 * n.urge) } else { high };
        let rise = (G - bob * round * round * cos + 130.0 * (high + bob * cos - hips.y) - 19.0 * (vel.y + bob * round * sin)).clamp(0.0, most * bears);
        push.y = if hips.y < high + 0.10 { rise } else { 0.0 };
        a.expect = (vel + (push - Vec3::Y * G) * dt).to_array();
        // Leaning into it.
        lean = capped(level(vel) * (0.016 + 0.010 * calm) + drives * 0.028 + n.lean + ahead * 1.1 * a.dips, 0.62 + 0.18 * n.slips + 0.9 * a.dips);
    }
    if slides || next != was && low::slides(a) || low::slides(a) && a.mode == DOWN {
        // (Legs fold before they meet the ground: one it still stood on would trip it.)
        // (And it goes on over the grass a while.)
        for x in b.iter() {
            if let Some(r) = w.get_mut::<RigidBody>(x.e) {
                r.friction = if slides { 0.30 } else { GRIP };
            }
        }
        if a.worn.iter().any(|x| *x >= 1.0) {
            lets_go(w, a, b);
        }
        for k in [shin(0), shin(1)] {
            if let Some(c) = w.get_mut::<Collider>(b[k].e) {
                c.mask = !layer(a.slot) & if slides { !GROUND } else { u32::MAX };
            }
        }
    }
    if slides {
        // On the knees a little forward, feet first a good way back.
        lean = ahead * if a.dove == low::KNEES { 0.22 } else { -0.85 };
    }
    let to = if a.mode == RISE { Quat::from_array(a.aim) } else { upright(ahead, (Vec3::Y + lean).normalize()) };
    if feet {
        // Keeping upright: the whole body turns about the middle of its weight.
        // (Whoever holds on to a heavy one turns it over the less.)
        let heavy = 1.0 + (1.0 - calm) * (weighs - 1.0);
        let off = 0.6 * vector((to * b[PELVIS].r.inverse()).unit()) + 0.4 * vector((to * b[CHEST].r.inverse()).unit());
        // (Getting up, somebody who is stuck strains the more.)
        let most = (9.0 + 9.0 * str.max(quick) + 4.0 * quick) * heavy * foothold * if a.mode == RISE { 1.5 + 1.2 * a.hurries + 6.0 * (off.length() - 0.5).clamp(0.0, 0.5) } else { 1.0 + if n.steady { STEADY } else { 5.0 } * calm + if n.braced { 4.0 } else { 0.0 } };
        let spin = 0.6 * b[PELVIS].v.ang + 0.4 * b[CHEST].v.ang;
        let turn = capped(off * 130.0 - spin * 17.0, most);
        // (What only hangs there is pulled along by its joint, and by nothing else: this would spin it.)
        for (_, x) in b.iter_mut().enumerate().filter(|x| !wear::hangs(a, x.0)) {
            x.v.lin += (push + turn.cross(x.x.pos - com)) * dt;
            x.v.ang += turn * dt;
        }
        // What legs that run throw the hips about with goes through the other foot into the ground.
        for (k, most) in [(PELVIS, 1500.0), (CHEST, if wear::broken(a, wear::TRUNK) { 0.0 } else { 400.0 })] {
            let off = vector((to * b[k].r.inverse()).unit());
            b[k].v.ang += capped(off * 1500.0 - b[k].v.ang * 72.0, most) * calm * foothold * dt;
        }
    } else if slides && a.mode == DOWN {
        // (Held up from the hips, as long as it goes.)
        for k in [PELVIS, CHEST] {
            let off = vector((to * b[k].r.inverse()).unit());
            b[k].v.ang += capped(off * 90.0 - b[k].v.ang * 13.0, 55.0) * dt;
        }
    } else if a.mode == LEAP {
        // In the air it can still turn the way it dives.
        let off = vector((to * b[PELVIS].r.inverse()).unit());
        let flat = n.lean.length() > 0.8;
        let along = (Vec3::Y * 0.35 + ahead).normalize();
        // (Rolled round its own length to a ball that comes from the side, as far as from belly to flank.)
        let looks = Vec3::NEG_Y * 0.55 + n.fronts;
        let front = (looks - along * looks.dot(along)).normalize_or(Vec3::NEG_Y);
        let lies = if n.fronts == Vec3::ZERO { upright(ahead, along) } else { Quat::from_mat3(&Mat3::from_cols(front, along, front.cross(along))).unit() };
        let spin = capped(if flat { vector((lies * b[CHEST].r.inverse()).unit()) * 60.0 } else { off * 60.0 } - b[CHEST].v.ang * 9.0, if slides { 40.0 } else if n.fronts != Vec3::ZERO { 34.0 } else { 14.0 });
        for x in b.iter_mut() {
            x.v.lin += spin.cross(x.x.pos - com) * dt;
            x.v.ang += spin * dt;
        }
    }
    if a.mode == DOWN && n.room != Vec3::ZERO {
        // Rolls out of the way: hips and shoulders over, no quicker than somebody lying there does.
        let turn = capped(Vec3::Y.cross(n.room) * 2.2 - b[PELVIS].v.ang, 1.0) * 14.0 * dt;
        let over = capped(n.room * 0.7 - level(vel), 1.0) * 6.0 * dt;
        for k in [PELVIS, CHEST, thigh(0), thigh(1)] {
            b[k].v.ang += turn;
            b[k].v.lin += over;
        }
    }
    if !feet {
        a.stands = [0; 2];
    }
    pose(s, hands, a, b, n, want, (to, ahead, side, vel, hips, tall), (err.length(), calm), dt);
    if n.at_once {
        poses(w, s, b, want);
    }
    // How far the hips still lie from how they should.
    let behind = vector((to * b[PELVIS].r.inverse()).unit()).length();
    // Getting up, and just after, joints are led to where they go: nothing snaps.
    if a.mode == RISE || a.mode == UP && n.over && a.shove <= 0.0 {
        let most = if a.mode == RISE { rise::BENDS * (1.0 + 1.6 * n.urge) } else { 2.0 * rise::BENDS } * dt;
        for (k, l) in s.limbs.iter().enumerate() {
            let Some(on) = l.on else { continue };
            let is = (b[on].r.inverse() * b[k].r).unit();
            let was = if a.mode == RISE && a.clock == 0.0 { is } else { w.get::<Drive>(b[k].e).map_or(is, |d| (s.limbs[on].turn * Quat::from_array(d.to) * l.turn.inverse()).unit()) };
            // (Not further ahead of the limb than it can follow.)
            let (to, _) = led(was, want[k].to, most);
            want[k].to = led(is, to, 0.7).0;
            if a.mode == RISE {
                // Arms and legs that push while it still lies crooked over them only throw it over.
                want[k].tone *= (0.25 + 1.5 * (1.0 + 2.0 * n.urge) * a.clock).min(1.0) * if k > HEAD { (1.25 - 1.6 * behind).clamp(0.15, 1.0) } else { 1.0 };
            }
        }
    }
    if feet {
        stick(s, a, b, foothold * (1.0 - (1.0 - calm) * (level(vel).length() / 5.0).min(1.0)), calm, dt);
    }
    // (A limb never whips round faster than this, whatever it is caught in.)
    // (But for an arm that throws.)
    let throws = if a.throws >= 0.0 { a.side.min(1) as usize } else { 9 };
    if low::slides(a) && a.mode != UP || a.mode == RISE {
        let least = if a.mode == RISE { 0.02 } else { 0.07 };
        // (Legs that the ground doesn't hold up don't sink into it either.)
        for k in [shin(0), shin(1), foot(0), foot(1)] {
            let under = least - b[k].x.pos.y;
            if under > 0.0 {
                b[k].v.lin.y = b[k].v.lin.y.max((under * 30.0).min(4.0));
            }
        }
    }
    // Legs meet nothing of their own body: off their feet they would go through each other, so they part softly, each to its side.
    if matches!(a.mode, FALL | DOWN | RISE) && !low::slides(a) {
        let out = b[PELVIS].r * Vec3::Z * sign(1);
        for [x, y] in [[shin(0), shin(1)], [foot(0), foot(1)]] {
            let (gap, goes) = ((b[y].x.pos - b[x].x.pos).dot(out), (b[y].v.lin - b[x].v.lin).dot(out));
            let wants = ((0.20 - gap) * 9.0).min(2.6);
            if wants > 0.0 && goes < wants {
                let much = out * ((wants - goes).min(3.0) * 0.5 * (14.0 * dt).min(1.0));
                b[x].v.lin -= much;
                b[y].v.lin += much;
            }
        }
    }
    for (k, x) in b.iter_mut().enumerate() {
        x.v.ang = capped(x.v.ang, if wear::hangs(a, k) { 20.0 } else if throws < 2 && [arm(throws), fore(throws), hand(throws)].contains(&k) { 110.0 } else { 45.0 });
        if let Some(v) = w.get_mut::<Velocity>(x.e) {
            *v = x.v;
        }
    }
    let was: [Option<Quat>; LIMBS] = core::array::from_fn(|k| w.get::<Drive>(b[k].e).filter(|d| d.most > 0.0).map(|d| Quat::from_array(d.to)));
    russet_core::muscle::drive(w, s, b, want, dt);
    if calm > 0.0 {
        // Legs that run turn faster than the engine leads a joint by itself: without that they trail.
        for k in 3..LIMBS {
            let Some((on, was)) = s.limbs[k].on.zip(was[k]).filter(|_| !wear::hangs(a, k)) else { continue };
            let to = ((s.limbs[on].turn.inverse() * want[k].to) * s.limbs[k].turn).unit();
            let lead = vector((to * was.inverse()).unit()) / dt;
            if let Some(d) = w.get_mut::<Drive>(b[k].e).filter(|_| lead.length() < 45.0) {
                d.lead = lead.to_array();
            }
        }
    }
}

/// How much more than its strength keeps it upright before the snap.
const STEADY: f32 = 14.0;

/// Arms and legs pass through those of others, or do so no more.
fn apart(w: &mut World, a: &Athlete, b: &[Body], on: bool) {
    let own = PLAYERS & !layer(a.slot);
    if !on && w.get::<Collider>(b[thigh(0)].e).is_none_or(|c| c.mask & PLAYERS != 0) {
        return;
    }
    for x in &b[HEAD + 1..] {
        if let Some(c) = w.get_mut::<Collider>(x.e) {
            c.mask = if on { c.mask & !PLAYERS } else { c.mask | own };
        }
    }
}

/// From `from` towards `to` by at most `most` (rad), and how far that leaves it.
fn led(from: Quat, to: Quat, most: f32) -> (Quat, f32) {
    let d = vector((to * from.inverse()).unit());
    let far = d.length();
    if far <= most { (to, 0.0) } else { ((turned(d / far, most) * from).unit(), far - most) }
}

/// So hard they have to have come down, all blows of it together (m/s), to have to shake it off once they are up again.
pub const DAZES: f32 = 17.0;

/// Shaking itself off: left and right, dying down.
pub fn shaking(a: &Athlete) -> f32 {
    wave(a.shook * 2.8) * (a.shook * 2.0).min(1.0)
}

/// What the feet have of the ground. A foot counts as far as its sole is down and the leg stands
/// under the hip. In a run both are off it for a moment, one ahead and one behind; swept off the
/// same way, or for longer than a step takes, they carry nobody. Gives how far they bear its
/// weight, and how far they keep it upright.
fn ground(s: &DollShape, a: &mut Athlete, b: &[Body], n: &Intent, hips: Vec3, dt: f32) -> (f32, f32) {
    if a.mode == RISE {
        // (Getting up starts from the ground.)
        (a.plant, a.air) = (1.0, 0.0);
        return (1.0, 1.0);
    }
    let smooth = |x: f32| x.clamp(0.0, 1.0) * x.clamp(0.0, 1.0) * (3.0 - 2.0 * x.clamp(0.0, 1.0));
    let mut on = 0.0f32;
    let mut out = [Vec3::ZERO; 2];
    for k in 0..2 {
        if wear::hangs(a, foot(k)) {
            out[k] = out[1 - k];
            continue;
        }
        let f = &b[foot(k)];
        let high = russet_core::muscle::lowest(&s.limbs[foot(k)], f);
        let leg = (hips - f.x.pos).normalize_or(Vec3::Y).y;
        on = on.max((1.0 - smooth((high - 0.03) / 0.045)) * smooth((leg - 0.40) / 0.25));
        out[k] = level(f.x.pos - hips);
    }
    // (Whoever nobody touches is running, and gets the time a stride needs.)
    // (So does whoever has just run somebody over, and strides across them.)
    let busy = if a.boomed == 2 && a.boom >= 0.0 { (n.held + n.legs_held).min(1.0) * 0.5 } else { (n.held + n.legs_held + a.jolt).min(1.0) };
    if on > 0.35 {
        a.air = 0.0;
        let on = (2.0 * on).min(1.0).max(1.0 - busy);
        a.plant = if a.plant < on { (a.plant + 9.0 * dt).min(on) } else { (a.plant - 9.0 * dt).max(on) };
        return (a.plant, a.plant);
    }
    a.air += dt;
    let (far, free) = if wear::hops(a).is_some() { (0.0, 2.0 * FREE_FLIGHT) } else { (out[0].length().min(out[1].length()), FREE_FLIGHT) };
    let same = if far > 0.15 { out[0].normalize().dot(out[1].normalize()).max(0.0) } else { 0.0 };
    let same = same * busy;
    let hit = HIT_FLIGHT + 0.06 * a.live[STRENGTH] / 99.0;
    if a.air > (free + (hit - free) * busy) * (1.0 - same) {
        a.plant = (a.plant - dt / (FADE * (1.0 - 0.67 * same))).max(0.0);
    }
    // Out of a stride of its own it sinks until its feet find the ground, but it doesn't topple yet.
    (a.plant, a.plant.max(if a.air < TOPPLE { 1.0 - busy } else { 0.0 }))
}

/// Soles that stand hold on to their spot, as hard as a studded shoe does.
fn stick(s: &DollShape, a: &Athlete, b: &mut [Body], foothold: f32, calm: f32, dt: f32) {
    for (k, g) in [0, 1].into_iter().map(|k| (k, &s.legs[if s.legs[0].hip.z > 0.0 { k } else { 1 - k }])) {
        if a.stands[k] == 0 {
            continue;
        }
        let l = &s.limbs[foot(k)];
        let (com, _) = weight(s, b);
        let f = &mut b[foot(k)];
        let at = f.x.pos + f.r * (g.ankle - l.mid);
        let off = Vec3::new(a.spot[k][0] - at.x, 0.0, a.spot[k][1] - at.z);
        let most = STUDS * (1.0 + 1.5 * calm) * foothold * dt / l.mass;
        if off.length() > 0.30 {
            continue;
        }
        let pull = capped(off * 25.0 - level(f.v.lin), most) * l.mass;
        f.v.lin += pull / l.mass;
        // The leg does it: what holds the shoe back sends the rest of the body on, and turns it over
        // no more than `drive` already allowed for.
        let back = pull / a.mass;
        // (Running is balanced as a whole: there it doesn't turn it at all.)
        let turn = (at - com).cross(pull) / (0.25 * a.mass) * (1.0 - calm);
        for x in b.iter_mut() {
            x.v.lin -= back + turn.cross(x.x.pos - com);
        }
    }
}
/// The most a sole holds on with, standing (N).
const STUDS: f32 = 1200.0;
/// How long legs give under somebody who comes down from a hurdle (s).
const LANDS: f32 = 0.34;
/// How long both feet may be off the ground (s) before it stops carrying: nobody near, and held or
/// just hit. Then how long it takes to be gone.
const FREE_FLIGHT: f32 = 0.18;
const HIT_FLIGHT: f32 = 0.07;
const FADE: f32 = 0.08;
/// And how long until somebody nobody touches falls over for it.
const TOPPLE: f32 = 0.5;

/// What the muscles go for: legs that run, a chest that turns against them, arms that swing, carry
/// or reach.
#[allow(clippy::too_many_arguments)]
fn pose(s: &DollShape, hands: &[Option<fingers::Hand>; 2], a: &mut Athlete, b: &[Body], n: &Intent, want: &mut Vec<Want>, (to, ahead, side, vel, hips, tall): (Quat, Vec3, Vec3, Vec3, Vec3, f32), (wants, calm): (f32, f32), dt: f32) {
    let slides = low::slides(a) && (a.mode == LEAP || a.mode == DOWN && a.clock < 0.8);
    let stirs = rise::stirs(a, n.over, n.urge);
    let limp = match a.mode {
        _ if slides => if a.mode == LEAP { 1.4 } else { 0.7 },
        // (Legs that are thrown up hard.)
        LEAP if a.hurdle >= 0.0 => 1.5,
        FALL => 0.45,
        DOWN => (0.35 - 0.25 * a.clock).max(0.10 + 0.55 * stirs),
        _ => 1.0,
    };
    want.clear();
    want.resize(s.limbs.len(), Want { to: Quat::IDENTITY, tone: limp, firm: 1.0 });
    let speed = level(vel).length();
    let Stride { duty, rate, going, pace } = stride(a, n, speed, wants);
    a.gait += dt * rate;
    a.gait -= a.gait.floor();
    let way = if speed > 0.4 { level(vel) / speed } else { n.go.normalize_or(ahead) };
    // How far a foot goes back under the body while it stands.
    let half = 0.5 * duty * if n.churn && n.held > 0.0 { speed.max(0.4 * pace) } else { speed } / rate.max(0.5);
    // Feet come down where they are needed: behind it to push on, in front to brake, outside to turn.
    let drives = Vec3::new(a.drives[0], 0.0, a.drives[1]) * calm;
    let place = capped(drives * -0.013, 0.24) - way * 0.10 * going * (speed / 6.0).min(1.0);
    let upright_now = matches!(a.mode, UP | RISE);
    // (Legs are quicker for a run, not for standing about among people who get up.)
    let runs = calm * (speed.max(wants) / 2.5).min(1.0);
    let hops = wear::hops(a).is_some();
    let mut knees = [Vec3::ZERO; 2];
    for k in 0..2 {
        let g = &s.legs[if s.legs[0].hip.z > 0.0 { k } else { 1 - k }];
        let hip = b[PELVIS].x.pos + b[PELVIS].r * (g.hip - s.limbs[PELVIS].mid);
        if wear::hangs(a, thigh(k)) {
            (a.stands[k], knees[k]) = (0, hip + b[PELVIS].r * (g.knee - g.hip));
            continue;
        }
        let (mut ankle, mut toe) = (Vec3::ZERO, 0.0f32);
        let mut knee = if upright_now { ahead } else { b[PELVIS].r * Vec3::X };
        if a.mode == RISE {
            let (x, y, down) = rise::ankle(a, k);
            let (feet, wide) = rise::apart(a);
            let under = Vec3::new(hips.x, 0.0, hips.z) + side * sign(k) * (g.hip.z.abs() + 0.07 + feet);
            knee += side * sign(k) * wide;
            ankle = under + ahead * x * tall + Vec3::Y * (y * tall - g.sole.y);
            toe = down;
        } else if upright_now {
            let p = (a.gait + 0.5 * k as f32).fract();
            let u = ((p - duty) / (1.0 - duty)).max(0.0);
            // The heel leaves the ground first, the ball of the foot pushes on.
            let off = if p < duty { ((p / duty - 0.50) / 0.50).max(0.0) } else { 1.0 - (u * 3.0).min(1.0) } * going * (0.35 + 0.65 * (speed / 5.0).min(1.0));
            let (x, lift) = if p < duty { (half * (1.0 - 2.0 * p / duty), 0.0) } else {
                // It leaves with the ground and meets it again at the ground's speed, or nearly.
                let back = -0.60 * speed * (1.0 - duty) / rate.max(0.5);
                let (u2, u3) = (u * u, u * u * u);
                let x = (2.0 * u3 - 3.0 * u2 + 1.0) * -half + (u3 - 2.0 * u2 + u) * back + (3.0 * u2 - 2.0 * u3) * half + (u3 - u2) * back;
                // (Heels come up behind before the knee drives through.)
                (x, 4.0 * u * (1.0 - u) * (1.25 - 0.5 * u) * (0.09 + 0.060 * pace).min(0.50) * going)
            };
            let apart = 0.055 + 0.06 * (1.0 - going) + 0.05 * n.low;
            let under = Vec3::new(hips.x, 0.0, hips.z) + side * sign(k) * (g.hip.z.abs() + apart * (1.0 - 0.75 * going)) * if hops { 0.30 } else { 1.0 } + place;
            let still = ahead * sign(k) * 0.10 * (1.0 - going);
            ankle = under + way * x + still + Vec3::Y * (lift + 0.09 * off - g.sole.y);
            toe = -0.75 * off - 1.5 * lift * (1.0 - u) + 0.15 * u * going;
            let set = n.stance != Vec3::ZERO && a.mode == UP;
            if set {
                let front = k == n.front;
                ankle = under + n.stance * if front { 0.60 } else { -0.40 } + Vec3::Y * (if front { n.lifts } else { 0.0 } - g.sole.y);
                toe = if front { 0.6 * n.lifts } else { -0.35 * (n.stance.length() - 0.3).max(0.0) };
            }
            // A sole that carries stays on its spot while the body goes on over it.
            let bottom = russet_core::muscle::lowest(&s.limbs[foot(k)], &b[foot(k)]);
            let at = Vec3::new(a.spot[k][0], 0.0, a.spot[k][1]);
            let off = level(at - ankle);
            // Turned over feet that stay, legs would cross: it steps.
            let crossed = level(at - hips).dot(side) * sign(k) < 0.02;
            if p >= duty && !set || a.mode != UP || set && k == n.front && n.lifts > 0.02 || a.stands[k] == 1 && (crossed || off.length() > 0.16 + 0.55 * half) {
                a.stands[k] = 0;
            } else if a.stands[k] == 1 {
                ankle += off;
            } else if bottom < 0.03 {
                // (Where the step was meant to land; the shoe gets there or lets go.)
                (a.stands[k], a.spot[k]) = (1, [ankle.x, ankle.z]);
            }
            if n.kneels && a.mode == UP {
                // (The knee on the side of the ball stays up.)
                let front = k == 1;
                ankle = under + ahead * if front { 0.34 } else { -0.40 } + Vec3::Y * (if front { 0.0 } else { 0.10 } - g.sole.y);
                toe = if front { 0.0 } else { -1.2 };
                a.stands[k] = front as u32 & a.stands[k];
            }
            if let Some(q) = n.leg.filter(|q| q.side == k && a.mode == UP) {
                (ankle, toe) = (q.ankle, q.toe);
                a.stands[k] = 0;
            }
            if let Some(e) = n.edge {
                let far = ankle.dot(e.way) - (e.at - e.reach[k]);
                if far > 0.0 || e.drags {
                    ankle -= e.way * far.max(0.0);
                    a.stands[k] = 0;
                }
                if e.drags {
                    // Toes on the grass, dragged along while the body goes over them.
                    ankle.y = 0.02 - g.sole.y;
                    toe = -0.75 * ((hips - ankle).dot(e.way) / 0.35).clamp(0.0, 1.0);
                }
            }
        } else {
            // Off its feet: knees drawn up a little, legs trailing.
            let r = b[PELVIS].r;
            let out = if a.mode == LEAP && a.hurdle >= 0.0 {
                // Over somebody: one knee up and through, the other heel drawn up behind; then both down to land on.
                let u = a.hurdle / a.flight.max(0.2);
                let lead = (k == 0) == (a.bend > 0.0);
                let (high, land) = if lead { (Vec3::new(0.40, -0.34, 0.03), Vec3::new(0.16, -0.95, 0.03)) } else { (Vec3::new(-0.42, -0.38, 0.10), Vec3::new(-0.10, -0.90, 0.04)) };
                let up = (u / 0.18).min(1.0);
                let down = ((u - 0.58) / 0.30).clamp(0.0, 1.0);
                let x = Vec3::new(if lead { 0.10 } else { -0.35 }, -0.80, 0.04).lerp(high, up).lerp(land, down);
                Some(Vec3::new(x.x, x.y, x.z * sign(k)))
            } else if a.mode == LEAP && a.dove == 0 {
                // Straight up: one knee drives and the other leg trails, and on the way down both come under it to land on.
                let lead = (k == 0) == (a.bend > 0.0);
                let u = ((1.2 - vel.y) / 2.6).clamp(0.0, 1.0);
                let x = if lead { Vec3::new(0.16, -0.60, 0.05) } else { Vec3::new(-0.34, -0.82, 0.05) }.lerp(Vec3::new(if lead { 0.12 } else { -0.06 }, -0.90, 0.08), u * u * (3.0 - 2.0 * u));
                Some(Vec3::new(x.x, x.y, x.z * sign(k)))
            } else {
                None
            };
            if slides {
                // Both shins under it; or one leg out ahead and the other folded under.
                let first = (k == 0) == (a.bend > 0.0);
                let x = if a.dove == low::KNEES { Vec3::new(-0.26, -0.50, 0.11) } else if first { Vec3::new(0.88, -0.22, 0.05) } else { Vec3::new(0.30, -0.24, 0.02) };
                ankle = hip + upright(ahead, Vec3::Y) * Vec3::new(x.x, x.y, x.z * sign(k)) * tall;
            } else {
            // (And one knee comes in, for the foot that goes first.)
            let draws = if (sign(k) * a.bend < 0.0) as usize == 0 { stirs } else { 0.0 };
            if let Some(e) = n.edge.filter(|e| e.drags && matches!(a.mode, LEAP | FALL)) {
                // Off its feet and on its way out: legs down and back in for the grass.
                let at = Vec3::new(hips.x, 0.0, hips.z) + side * sign(k) * 0.12;
                ankle = at - e.way * (at.dot(e.way) - (e.at - e.reach[k])).max(0.0) + Vec3::Y * (0.02 - g.sole.y);
            } else {
            ankle += hip + r * out.unwrap_or(Vec3::new(if a.mode == LEAP { -0.55 } else { -0.18 - 0.10 * draws }, -0.80 + 0.34 * draws, (if a.mode == LEAP { 0.05 } else { 0.13 } + 0.06 * draws) * sign(k))) * tall;
            }
            }
        }
        let (th, sh) = reach([g.hip, g.knee, g.ankle], g.axis, hip, ankle, knee);
        knees[k] = hip + th * (g.knee - g.hip);
        let limp = if n.edge.is_some_and(|e| e.drags) { limp.max(2.0) } else if n.leg.is_some_and(|q| q.side == k) { 3.0 } else { limp };
        want[thigh(k)] = Want { to: (b[PELVIS].r.inverse() * th).unit(), tone: limp * (1.0 + 0.8 * runs), firm: 1.2 + 0.8 * runs };
        want[shin(k)] = Want { to: (th.inverse() * sh).unit(), tone: limp * (1.0 + 0.8 * runs), firm: 1.2 + 0.8 * runs };
        let flat = if upright_now { upright(ahead, Vec3::Y) * turned(Vec3::Z, toe) } else { sh };
        want[foot(k)] = Want { to: (sh.inverse() * flat).unit(), tone: limp * (1.0 + 0.8 * runs), firm: 0.8 + 0.8 * runs };
    }
    // Shoulders go against the hips, and stay over them.
    let swing = wave(a.gait + 0.25) * going * (0.18 + 0.14 * (speed / 7.0).min(1.0)) * (1.0 - n.still);
    // (Bent first, over the hips as they are, and turned about the back as it then lies.)
    let bends = if n.bend == [0.0; 2] { Quat::IDENTITY } else { Quat::arc(Vec3::Y, Vec3::new(n.bend[0], 1.0, n.bend[1]).normalize()) };
    let chest = if upright_now { to } else { b[PELVIS].r } * bends * turned(Vec3::Y, -swing + n.twist);
    let bow = if slides { 0.12 } else if a.mode == FALL || a.mode == DOWN { 0.35 } else { 0.06 + 0.25 * n.low + 0.45 * a.dips };
    want[CHEST] = Want { to: (b[PELVIS].r.inverse() * chest * turned(Vec3::Z, -bow)).unit(), tone: limp.max(0.3), firm: 1.4 };
    if a.mode == RISE {
        // The back stays in line with the hips, a little rounded.
        want[CHEST] = Want { to: turned(Vec3::Z, -0.16), tone: 1.0, firm: 1.4 };
    }
    // It looks where it goes, its chin in when it falls.
    let shake = 0.55 * shaking(a);
    let look = if a.mode == RISE {
        // (Where the chest goes, a little further up.)
        to * turned(Vec3::Z, 0.25)
    } else if upright_now { upright(ahead, Vec3::Y + 0.35 * capped(Vec3::ZERO, 1.0)) } else { b[CHEST].r * turned(Vec3::Z, if a.mode == LEAP { 0.5 } else { -0.35 }) };
    let look = match n.look.filter(|_| (slides || stirs > 0.3 || a.mode == RISE && a.hurries > 0.5 && a.rises > 0.30 || matches!(a.mode, UP | LEAP)) && shake == 0.0) {
        // At something, as far as a neck goes: eyes first, the chest stays where it is.
        Some(at) => {
            let d = b[CHEST].r.inverse() * (at - b[HEAD].x.pos).normalize_or(ahead);
            let far = libm::sqrtf(d.x * d.x + d.z * d.z);
            let yaw = libm::atan2f(-d.z, d.x).clamp(-1.22, 1.22);
            // (Behind it, it looks over its shoulder on the side it already looks to.)
            let up = libm::atan2f(d.y, far).clamp(-0.55, 0.85);
            b[CHEST].r * turned(Vec3::Y, yaw) * turned(Vec3::Z, up)
        }
        None => look,
    };
    want[HEAD] = Want { to: (b[CHEST].r.inverse() * look * turned(Vec3::Y, shake)).unit(), tone: limp.max(0.4), firm: 1.5 };
    // Arms.
    let r = b[CHEST].r;
    for k in 0..2 {
        let z = sign(k);
        let l = [&s.limbs[arm(k)], &s.limbs[fore(k)], &s.limbs[hand(k)]];
        // Shoulder, elbow, wrist.
        let joints = [l[0].at, l[1].at, l[2].at];
        let shoulder = b[CHEST].x.pos + r * (joints[0] - s.limbs[CHEST].mid);
        let palm = l[2].mid.distance(l[2].at);
        let to = n.arms[k];
        let (at, tone, firm) = match to.at {
            Some(p) => (p, to.tone, to.firm),
            None if a.mode == RISE && let Some(p) = rise::hand(a, k, shoulder, knees[k]) => (p, 1.2, 1.3),
            None if upright_now => {
                // Swings against the leg on its side, elbow bent the more it hurries.
                let u = -wave(a.gait + 0.5 * k as f32 + 0.27) * going;
                let run = going * (0.35 + 0.65 * (speed / 6.0).min(1.0));
                let long = joints[0].distance(joints[1]) + joints[1].distance(joints[2]) + palm;
                // From beside the hip to in front of the chin.
                let p = Vec3::new(0.06 + 0.10 * run + 0.42 * run * u, -0.86 + 0.32 * run + 0.30 * run * u, z * (0.16 - 0.14 * run * u.max(0.0))) * long;
                (shoulder + r * p, 0.55 + 0.75 * run * calm, 0.7 + 0.8 * run * calm)
            }
            // About to get up: under it, to push.
            None if stirs > 0.0 => (rise::braces(a, k, b[CHEST].x.pos, b[CHEST].r * Vec3::Y), 0.9 * stirs, 1.2),
            // Falling: out in front, to land on.
            None => (shoulder + level(r * Vec3::X).normalize_or(ahead) * 0.30 + Vec3::NEG_Y * 0.32 + r * Vec3::Z * z * 0.12, if a.mode == DOWN { 0.15 } else { 0.6 }, 1.0),
        };
        // An arm that lies far behind its shoulder comes round over the side: straight there it would go up behind the
        // back, where the shoulder stops it, and stand in the air.
        let axis = Vec3::new(0.62, -0.30, 0.72 * z).normalize();
        let now = (r.inverse() * b[arm(k)].r * (joints[1] - joints[0])).normalize_or(axis);
        let goes = (r.inverse() * (at - shoulder)).normalize_or(axis);
        let stuck = to.at.is_none() && now.dot(axis) < 0.22 && now.dot(goes) < 0.76 && (a.mode == RISE || a.mode == UP && now.y > -0.50);
        let at = if stuck { shoulder + r * axis * 0.72 * joints[0].distance(joints[2]) } else { at };
        // The elbow points down, back and out.
        let out = r * Vec3::new(-0.55, -0.65, 0.40 * z);
        let d = at - shoulder;
        // (A hand that faces something is bent at the wrist, so the wrist isn't in line with it.)
        let bent = n.palms[k].zip(hands[k].as_ref()).map(|((f, along), h)| h.turned(f, along));
        let wrist = at - bent.map_or(d.normalize_or(Vec3::NEG_Y) * palm, |q| q * (l[2].mid - l[2].at));
        let (up, lo) = reach(joints, l[1].axis, shoulder, wrist, out);
        want[arm(k)] = Want { to: (r.inverse() * up).unit(), tone, firm };
        want[fore(k)] = Want { to: (up.inverse() * lo).unit(), tone, firm };
        want[hand(k)] = Want { to: bent.map_or(Quat::IDENTITY, |q| wrists((lo.inverse() * q).unit(), l[2].way)), tone, firm: if bent.is_some() { 1.8 } else { 1.0 } };
    }
    if wear::broken(a, wear::TRUNK) {
        // (Hardly anything holds the upper half of it up any more.)
        (want[CHEST].tone, want[CHEST].firm) = (0.03 * want[CHEST].tone, 0.2);
    }
    for (k, x) in want.iter_mut().enumerate().skip(1) {
        if a.fits >= 0.0 && a.fits <= wear::FITS {
            // Everything at once, and none of it meant.
            let j = wear::jerks(a, k);
            let most = if k == HEAD { 1.5 } else { 1.25 };
            (x.to, x.tone, x.firm) = ((x.to * turned(j.normalize_or(Vec3::X), j.length().min(1.4) * most)).unit(), 2.2, 2.4);
        }
        if let Some(on) = s.limbs[k].on.filter(|_| wear::hangs(a, k)) {
            // It only hangs there, and wants to be nowhere else.
            (x.to, x.tone, x.firm) = ((b[on].r.inverse() * b[k].r).unit(), 0.06, 2.0);
        }
    }
}
