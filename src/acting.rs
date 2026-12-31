//! What pilots do with themselves off the field: how they sit, get up, walk, clap, take it, and hold things. Every pose
//! is one of [`margins::actor`]'s; a stretch of acting is a list of them with the time each is reached.
//! Metres; x is ahead, y up, +z their right.

use glam::{Quat, Vec3};
use margins::actor::{Act, EASY, FINGER, OPEN, ROUND, SHUT, TWO, UPRIGHT};
use margins::faces::{self, Face};
use margins::league::speech::Feel;

const fn v(x: f32, y: f32, z: f32) -> Vec3 {
    Vec3::new(x, y, z)
}

/// The faces everybody here can make, by number.
pub const CALM: usize = 0;
pub const SMIRK: usize = 1;
pub const GASP: usize = 2;
pub const GRIN: usize = 3;
pub const LAUGH: usize = 4;
pub const SAD: usize = 5;
pub const SHOUT: usize = 6;
pub const FIRM: usize = 7;
pub const FOND: usize = 8;
pub fn mine(look: &margins::crew::Look) -> [Face; 9] {
    use crate::pilot::{BAD, DANGER, GOOD, LOCKED, RILED, WAITING};
    let f = ["calm", "smirk", "gasp", "grin", "laugh", "sad", "shout", "focus"].map(faces::named);
    // (Whoever has a face of their own for what this is has it here too.)
    let own = [WAITING, GOOD, DANGER, GOOD, GOOD, BAD, RILED, LOCKED].map(|s| look.faces[s]);
    std::array::from_fn(|k| match (f.get(k), own.get(k)) {
        (Some(_), Some(o)) if o.on > 0 && k != SMIRK => o.face(),
        (Some(f), _) => *f,
        _ => faces::FOND,
    })
}

/// A hand: wrist, elbow's way, fingers, back; given for the right one and turned over for the left.
type Hand = [Vec3; 4];
const fn over(h: Hand) -> Hand {
    [v(h[0].x, h[0].y, -h[0].z), v(h[1].x, h[1].y, -h[1].z), v(h[2].x, h[2].y, -h[2].z), v(h[3].x, h[3].y, -h[3].z)]
}
const fn two(h: Hand) -> [Hand; 2] {
    [h, over(h)]
}

// ---- Sitting ----
/// On a sofa, hands on the knees.
pub const SIT: Act = Act {
    hip: v(-0.02, 0.500, 0.0), pelvis: v(0.0, 0.0, 6.0), chest: v(0.0, 0.0, 4.0),
    feet: [(v(0.37, 0.085, 0.105), 14.0, 0.0), (v(0.37, 0.085, -0.105), 14.0, 0.0)], knees: [0.22; 2],
    hands: two([v(0.215, 0.600, 0.125), v(-0.5, -0.2, 1.0), v(0.85, -0.42, -0.10), v(0.42, 0.90, 0.10)]), grip: [EASY; 2], ..UPRIGHT
};
/// On the floor, legs crossed.
pub const FLOOR: Act = Act {
    hip: v(0.0, 0.125, 0.0), pelvis: v(0.0, 0.0, 2.0), chest: v(0.0, 0.0, -8.0),
    feet: [(v(0.235, 0.085, 0.060), 60.0, 0.0), (v(0.300, 0.085, -0.050), 60.0, 0.0)], knees: [1.6; 2],
    hands: two([v(0.200, 0.255, 0.130), v(-0.5, -0.2, 1.0), v(0.75, -0.50, -0.35), v(0.42, 0.90, 0.10)]), ..SIT
};
/// Leaning on the knees, one hand in the other.
pub const WAIT: Act = Act {
    chest: v(0.0, 0.0, -24.0), pelvis: v(0.0, 0.0, -4.0), head: v(0.0, 0.0, 2.0),
    hands: [[v(0.415, 0.660, 0.040), v(-0.3, -0.7, 1.0), v(0.45, -0.25, -0.75), v(0.7, 0.5, 0.35)], [v(0.420, 0.640, -0.045), v(-0.3, -0.7, -1.0), v(0.55, -0.10, 0.75), v(0.75, 0.2, -0.5)]], grip: [ROUND; 2], ..SIT
};
/// Far back, an arm along the top of it.
pub const LOUNGE: Act = Act {
    hip: v(0.02, 0.495, 0.0), pelvis: v(0.0, 0.0, 16.0), chest: v(0.0, 4.0, 16.0), head: v(4.0, 0.0, 6.0),
    feet: [(v(0.42, 0.085, 0.15), 22.0, 0.0), (v(0.40, 0.085, -0.10), 14.0, 0.0)], knees: [0.4, 0.2],
    hands: [[v(-0.17, 0.875, 0.400), v(-0.3, 0.7, 0.4), v(-0.10, -0.30, 1.0), v(-0.2, 1.0, 0.3)], [v(0.200, 0.600, -0.145), v(-0.5, -0.2, -1.0), v(0.80, -0.45, 0.15), v(0.42, 0.90, -0.10)]], grip: [EASY; 2], ..SIT
};
/// A phone at the ear.
pub const PHONES: Act = Act {
    chest: v(0.0, 0.0, -10.0), head: v(-7.0, 4.0, -2.0),
    hands: [[v(0.085, 0.905, 0.250), v(0.2, -1.0, 0.55), v(0.05, 0.95, -0.22), v(0.10, 0.15, 1.0)], SIT.hands[1]], grip: [ROUND, EASY], ..SIT
};

/// Sitting, with what the arms and the head of a standing one do.
pub fn seated(a: &Act) -> Act {
    let by = v(0.0, SIT.hip.y - UPRIGHT.hip.y, 0.0);
    Act { hip: SIT.hip, pelvis: SIT.pelvis, feet: SIT.feet, knees: SIT.knees, hands: a.hands.map(|h| [h[0] + by, h[1], h[2], h[3]]), ..*a }
}

/// Getting up: over the feet first.
pub fn rising() -> Act {
    let mut a = SIT.mix(&UPRIGHT, 0.38);
    (a.hip, a.pelvis, a.chest) = (v(0.14, 0.575, 0.0), v(0.0, 0.0, -12.0), v(0.0, 0.0, -34.0));
    a.head = v(0.0, 0.0, -6.0);
    a.feet = [(v(0.25, 0.085, 0.105), 14.0, 0.0), (v(0.25, 0.085, -0.105), 14.0, 0.0)];
    a.hands = two([v(0.26, 0.62, 0.17), v(-0.6, 0.1, 0.8), v(0.7, -0.6, 0.0), v(0.5, 0.7, 0.3)]);
    a
}

// ---- Standing ----
pub const STAND: Act = Act { feet: [(v(0.03, 0.085, 0.105), 18.0, 0.0), (v(-0.03, 0.085, -0.095), 14.0, 0.0)], pelvis: v(3.0, 0.0, 0.0), chest: v(-2.0, 0.0, 2.0), ..UPRIGHT };
/// Both arms up.
pub const HIGH: Act = Act { chest: v(0.0, 0.0, 8.0), head: v(0.0, 0.0, 12.0), hands: two([v(0.06, 1.375, 0.300), v(-0.2, -0.4, 1.0), v(0.0, 1.0, 0.18), v(-1.0, 0.1, 0.2)]), grip: [SHUT; 2], ..STAND };
/// Arms wide: here one is.
pub const WIDE: Act = Act { chest: v(0.0, 0.0, 7.0), head: v(0.0, 0.0, 7.0), hands: two([v(0.170, 0.985, 0.445), v(-0.4, -0.8, 0.1), v(0.25, 0.20, 1.0), v(-0.1, -1.0, 0.2)]), grip: [OPEN; 2], ..STAND };
/// A fist before the chest.
pub const FIST: Act = Act { chest: v(0.0, 10.0, -5.0), head: v(0.0, -4.0, -6.0), hands: [[v(0.235, 1.015, 0.105), v(0.0, -1.0, 0.5), v(0.12, 1.0, -0.18), v(0.35, 0.0, 1.0)], STAND.hands[1]], grip: [SHUT, SHUT], ..STAND };
/// Hands on the head.
pub const HEAD: Act = Act { chest: v(0.0, 0.0, 6.0), head: v(0.0, 0.0, 6.0), hands: two([v(0.075, 1.285, 0.245), v(-0.2, 0.2, 1.0), v(-0.10, 0.75, -0.65), v(0.3, 0.55, 0.8)]), grip: [OPEN; 2], ..STAND };
/// The face in both hands.
pub const HIDE: Act = Act { chest: v(0.0, 0.0, -10.0), head: v(0.0, 0.0, -20.0), hands: two([v(0.265, 1.045, 0.075), v(0.0, -1.0, 0.6), v(-0.12, 1.0, -0.10), v(1.0, 0.20, 0.10)]), grip: [OPEN; 2], ..STAND };
/// A hand on the heart.
pub const HEART: Act = Act { chest: v(0.0, 0.0, 0.0), head: v(3.0, 0.0, -4.0), hands: [[v(0.140, 0.950, 0.030), v(-0.1, -0.7, 1.0), v(0.10, 0.22, -1.0), v(1.0, 0.0, 0.1)], STAND.hands[1]], grip: [OPEN, EASY], ..STAND };
/// Dust off the shoulder.
const DUST: Act = Act { chest: v(3.0, -8.0, 4.0), head: v(-6.0, -22.0, 4.0), hands: [[v(0.135, 1.040, -0.120), v(0.2, -0.6, 1.0), v(-0.10, 0.10, -1.0), v(0.7, 0.7, 0.0)], STAND.hands[1]], grip: [OPEN, EASY], ..STAND };
const PEACE: Act = Act { pelvis: v(-7.0, 6.0, 0.0), chest: v(8.0, 6.0, 3.0), head: v(-8.0, 6.0, 3.0), hands: [[v(0.170, 1.265, 0.300), v(-0.2, -0.5, 1.0), v(0.10, 1.0, 0.16), v(-1.0, 0.1, 0.15)], [v(0.045, 0.868, -0.140), v(-0.35, 0.0, -1.0), v(0.55, -0.55, 0.62), v(0.45, 0.3, -0.8)]], grip: [TWO, ROUND], ..STAND };
/// Up, to somebody who can't be here.
const SKY: Act = Act { chest: v(0.0, 0.0, 9.0), head: v(0.0, 0.0, 20.0), hands: [[v(0.080, 1.400, 0.165), v(-0.4, 0.0, 1.0), v(0.05, 1.0, 0.0), v(-0.2, 0.0, 1.0)], over(HEART.hands[0])], grip: [FINGER, OPEN], ..STAND };

/// Hands that meet: at the clock's time.
pub fn clapping(base: &Act, clock: f32) -> Act {
    let open = 0.045 + 0.075 * (0.5 + 0.5 * (clock * 17.0).sin());
    let sits = base.hip.y < 0.6;
    let y = if sits { base.hip.y + 0.27 } else { 1.030 };
    Act { hands: two([v(0.265, y, open), v(-0.3, -0.8, 1.0), v(0.55, 0.80, -0.10), v(0.1, -0.1, 1.0)]), grip: [OPEN; 2], ..*base }
}

/// Speaking at a desk whose top is `top` above their feet: hands flat on it, one of them up now and then. `reach`: how
/// long their hands are.
pub fn speaking(clock: f32, top: f32, reach: f32) -> Act {
    let mut a = Act { chest: v(0.0, 2.0 * (clock * 0.8).sin(), -7.0), hands: two([v(0.285, top + 0.0006 + 0.192 * reach, 0.205), v(-0.55, 0.15, 1.0), v(0.94, 0.028, -0.30), v(-0.028, 1.0, 0.0)]), grip: [OPEN; 2], ..STAND };
    let up = (((clock * 0.9).sin() - 0.25) * 1.8).clamp(0.0, 1.0);
    let h = [v(0.300, 1.075, 0.190 + 0.02 * (clock * 5.0).sin()), v(-0.3, -0.8, 1.0), v(0.80, 0.45, -0.10), v(0.0, -0.9, 0.55)];
    a.hands[0] = std::array::from_fn(|k| a.hands[0][k].lerp(h[k], up * up * (3.0 - 2.0 * up)));
    a.head = v(1.5 * (clock * 1.1).sin(), 7.0 * (clock * 0.6).sin(), -2.0 + 2.0 * (clock * 2.3).sin());
    a
}

/// Talking without one: a hand goes along, more or less of it.
pub fn talking(base: &Act, clock: f32, much: f32) -> Act {
    let mut a = *base;
    let (s, q) = ((clock * 2.1).sin(), (clock * 1.3 + 1.0).sin());
    let y = if base.hip.y < 0.6 { base.hip.y + 0.16 } else { 0.945 };
    let h = [v(0.270 + 0.03 * q, y + 0.055 * s, 0.170 + 0.035 * q), v(-0.4, -0.8, 1.0), v(0.80, 0.35 + 0.2 * s, -0.15), v(-0.1, -0.7, 0.8)];
    let u = much * (0.65 + 0.35 * (clock * 0.7).sin()).clamp(0.0, 1.0);
    a.hands[0] = std::array::from_fn(|k| a.hands[0][k].lerp(h[k], u));
    if u > 0.4 {
        a.grip[0] = OPEN;
    }
    a.head += v(2.0 * (clock * 0.9).sin(), 5.0 * (clock * 0.5).sin(), 2.4 * (clock * 2.6).sin()) * (0.5 + 0.5 * much);
    a.chest += v(0.0, 2.0 * q, 1.0 * s) * much;
    a
}

/// Both hands on something held before them, its middle there.
pub fn holding(base: &Act, at: Vec3, wide: f32) -> Act {
    let h = [at + v(-0.045, -0.045, wide), v(-0.4, -0.7, 1.0), v(0.85, 0.05, -0.45), v(0.25, -0.35, 1.0)];
    Act { hands: two(h).map(|mut h| { h[0].z += at.z * if h[0].z < 0.0 { 2.0 } else { 0.0 }; h }), grip: [OPEN; 2], ..*base }
}

/// So far through a step (0 to 1), a stride of so many metres, arms and all.
pub fn walking(phase: f32, stride: f32) -> Act {
    const ON: f32 = 0.60;
    let foot = |late: f32| {
        let u = (phase + late).rem_euclid(1.0);
        if u < ON {
            // (On the ground, it goes back as fast as they go ahead; the heel comes up at the end.)
            let k = u / ON;
            (stride * (0.5 - k), 0.0, 34.0 * ((k - 0.62) / 0.38).max(0.0).powf(1.4) - 14.0 * (1.0 - k / 0.14).max(0.0))
        } else {
            let k = (u - ON) / (1.0 - ON);
            let e = k * k * (3.0 - 2.0 * k);
            (stride * (e - 0.5), 0.085 * (k * std::f32::consts::PI).sin(), 34.0 * (1.0 - k / 0.45).max(0.0) - 14.0 * ((k - 0.7) / 0.3).max(0.0))
        }
    };
    let mut a = STAND;
    for (i, late) in [(0, 0.0), (1, 0.5)] {
        let (x, y, tip) = foot(late);
        let z = if i == 0 { 0.055 } else { -0.055 };
        // (On its toes the ankle is higher.)
        a.feet[i] = (v(x, 0.085 + y + 0.0017 * tip.max(0.0), z), 6.0, tip);
    }
    let w = std::f32::consts::TAU;
    let swing = (phase * w).cos();
    a.hip = v(0.0, 0.772 + 0.012 * (phase * 2.0 * w + 0.6).cos(), 0.012 * (phase * w - 0.9).sin());
    a.pelvis = v(2.5 * (phase * w - 0.9).sin(), 6.0 * swing, 0.0);
    a.chest = v(0.0, -7.0 * swing, -3.0);
    a.head = v(0.0, 0.0, 1.0);
    a.knees = [0.08; 2];
    for (i, s) in [(0, -swing), (1, swing)] {
        let side = if i == 0 { 1.0 } else { -1.0 };
        a.hands[i] = [v(0.045 + 0.175 * s, 0.752 + 0.040 * s.max(0.0) + 0.02 * s.abs(), side * 0.205), v(-1.0, 0.0, side * 0.35), v(0.25 + 0.45 * s, -1.0, 0.0), v(0.1, 0.0, side)];
    }
    a
}

/// Alive: they breathe, and are never quite still.
pub fn alive(a: &Act, clock: f32) -> Act {
    let mut a = *a;
    let b = (clock * 1.7).sin();
    a.chest += v(0.5 * (clock * 0.61).sin(), 0.8 * (clock * 0.43).sin(), 0.7 * b);
    a.head += v(0.8 * (clock * 0.73).sin(), 2.2 * (clock * 0.47).sin() + 1.0 * (clock * 1.13).sin(), 0.8 * (clock * 1.5).sin());
    a.hip.y += 0.0015 * b;
    a
}

/// Where somebody is, how they are turned (radians), what they do and with which face.
#[derive(Clone, Copy)]
pub struct Beat {
    pub t: f32,
    pub act: Act,
    pub at: Vec3,
    pub yaw: f32,
    pub face: usize,
}
fn beat(t: f32, act: Act, x: f32, face: usize) -> Beat {
    Beat { t, act, at: v(x, 0.0, 0.0), yaw: 0.0, face }
}

/// What there is of a list at some time: each one is reached softly from the one before.
pub fn plays(list: &[Beat], t: f32) -> Beat {
    let i = list.iter().rposition(|b| b.t <= t).unwrap_or(0);
    let (a, b) = (list[i], list[(i + 1).min(list.len() - 1)]);
    let u = if b.t > a.t { ((t - a.t) / (b.t - a.t)).clamp(0.0, 1.0) } else { 0.0 };
    let u = u * u * (3.0 - 2.0 * u);
    Beat { t, act: a.act.mix(&b.act, u), at: a.at.lerp(b.at, u), yaw: a.yaw + (b.yaw - a.yaw) * u, face: if u < 0.35 { a.face } else { b.face } }
}

/// So far ahead of the seat they stand once they are up.
pub const UP: f32 = 0.36;

/// How somebody hears it, sitting there, and gets up.
pub fn reacts(feel: Feel, sits: &Act) -> Vec<Beat> {
    let face = if feel == Feel::Cool { SMIRK } else { CALM };
    let s = |t: f32, a: Act, f: usize| beat(t, a, 0.0, f);
    let r = |t: f32, f: usize| beat(t, rising(), 0.12, f);
    let u = |t: f32, a: Act, f: usize| beat(t, a, UP, f);
    let nod = |a: &Act, by: f32| Act { head: a.head + v(0.0, 0.0, by), ..*a };
    let sits = *sits;
    match feel {
        Feel::Still => vec![s(0.0, sits, face), s(0.5, sits, CALM), s(0.9, nod(&sits, -13.0), CALM), s(1.3, nod(&SIT, 2.0), CALM), s(1.7, SIT, CALM), r(2.15, FIRM), u(2.8, STAND, CALM), u(3.3, HEART, CALM), u(3.7, nod(&HEART, -10.0), CALM), u(4.2, HEART, GRIN), u(9.0, STAND, GRIN)],
        Feel::Cool => vec![s(0.0, sits, face), s(0.5, LOUNGE, SMIRK), s(1.3, nod(&LOUNGE, 5.0), SMIRK), r(1.9, SMIRK), u(2.5, STAND, SMIRK), u(2.9, DUST, SMIRK), u(3.1, Act { hands: [[DUST.hands[0][0] + v(0.03, 0.05, -0.05), DUST.hands[0][1], DUST.hands[0][2], DUST.hands[0][3]], DUST.hands[1]], ..DUST }, SMIRK), u(3.3, DUST, SMIRK), u(3.8, WIDE, GRIN), u(9.0, WIDE, SMIRK)],
        Feel::Burst => {
            let jump = |t: f32, y: f32| Beat { t, act: Act { feet: [(v(-0.10, 0.10, 0.12), 10.0, 40.0), (v(-0.02, 0.09, -0.12), 10.0, 40.0)], ..HIGH }, at: v(UP, y, 0.0), yaw: 0.0, face: SHOUT };
            let low = |t: f32| u(t, Act { hip: v(0.0, 0.70, 0.0), chest: v(0.0, 0.0, -10.0), ..HIGH }, LAUGH);
            vec![s(0.0, sits, face), s(0.30, sits, GASP), r(0.62, SHOUT), low(0.85), jump(1.10, 0.24), low(1.36), jump(1.60, 0.18), low(1.84), jump(2.06, 0.12), u(2.34, HIGH, LAUGH), u(2.8, HEAD, LAUGH), u(3.5, HEAD, GASP), u(3.9, FIST, SHOUT), u(9.0, FIST, LAUGH)]
        }
        Feel::Tears => vec![s(0.0, sits, face), s(0.40, sits, GASP), s(0.85, seated(&HIDE), SAD), s(1.6, nod(&seated(&HIDE), -6.0), SAD), s(2.1, seated(&HIDE), SAD), r(2.6, SAD), u(3.2, HIDE, SAD), u(3.8, HEART, SAD), u(4.4, SKY, SAD), u(9.0, SKY, LAUGH)],
        Feel::Fist => vec![s(0.0, sits, face), s(0.45, sits, FIRM), s(0.80, seated(&FIST), FIRM), s(1.10, Act { hands: [[seated(&FIST).hands[0][0] + v(0.03, -0.09, 0.0), FIST.hands[0][1], FIST.hands[0][2], FIST.hands[0][3]], SIT.hands[1]], ..seated(&FIST) }, SHOUT), r(1.55, FIRM), u(2.1, STAND, FIRM), u(2.5, FIST, FIRM), u(2.7, nod(&FIST, -9.0), SHOUT), u(3.1, FIST, FIRM), u(3.8, STAND, GRIN), u(9.0, STAND, GRIN)],
        Feel::Show => {
            let turn = |t: f32, y: f32, a: Act, f: usize| Beat { t, act: a, at: v(UP, 0.0, 0.0), yaw: y, face: f };
            let round = std::f32::consts::TAU;
            vec![s(0.0, sits, face), s(0.35, LOUNGE, SMIRK), r(0.85, GRIN), turn(1.35, 0.0, WIDE, LAUGH), turn(1.9, 0.0, WIDE, GRIN), turn(2.15, round * 0.33, HIGH, LAUGH), turn(2.40, round * 0.70, HIGH, LAUGH), turn(2.70, round, STAND, GRIN), turn(3.1, round, PEACE, LAUGH), turn(9.0, round, PEACE, SMIRK)]
        }
        Feel::Shock => {
            let look = |a: &Act, y: f32| Act { head: a.head + v(0.0, y, 0.0), ..*a };
            vec![s(0.0, sits, face), s(0.45, sits, GASP), s(0.9, seated(&HEAD), GASP), s(1.5, look(&seated(&HEAD), 34.0), GASP), s(2.1, look(&seated(&HEAD), -34.0), GASP), r(2.7, GASP), u(3.3, HEAD, GASP), u(3.9, look(&HEART, 20.0), LAUGH), u(4.5, HEART, SAD), u(9.0, HEART, LAUGH)]
        }
    }
}

/// How whoever came along takes it: on their feet a little later, and they clap.
pub fn cheers(k: usize, from: &Act, t: f32, clock: f32) -> Beat {
    let late = 0.55 + 0.35 * k as f32;
    let clock = clock + k as f32 * 0.7;
    if from.hip.y < 0.6 {
        let b = plays(&[beat(0.0, *from, 0.0, CALM), beat(late, *from, 0.0, GASP), beat(late + 0.45, rising(), 0.12, LAUGH), beat(late + 0.95, STAND, UP, LAUGH), beat(20.0, STAND, UP, LAUGH)], t);
        let u = ((t - late - 0.7) / 0.4).clamp(0.0, 1.0);
        return Beat { act: b.act.mix(&clapping(&b.act, clock), u), ..b };
    }
    let u = ((t - late) / 0.4).clamp(0.0, 1.0);
    let hop = if k % 2 == 1 && t > late { 0.05 * (clock * 9.0).sin().max(0.0) } else { 0.0 };
    Beat { t, act: STAND.mix(&clapping(&STAND, clock), u), at: v(0.0, hop, 0.0), yaw: 0.0, face: if t > late { [LAUGH, GRIN, SAD][k % 3] } else { CALM } }
}

/// How a robot is bent that sits, switched off: on a sofa, or on the floor against something.
pub fn slumped(floor: bool, clock: f32) -> margins::unit::Bent {
    let z = |d: f32| Quat::from_rotation_z(d.to_radians());
    let x = |d: f32| Quat::from_rotation_x(d.to_radians());
    let mut b = margins::unit::Bent::default();
    let sway = 0.6 * (clock * 0.5).sin();
    // (Pelvis, chest, head; each arm: upper, fore, hand; each leg: thigh, shin, foot; the right one first.)
    b.turn[0] = z(if floor { 14.0 } else { 9.0 });
    b.turn[1] = z(if floor { -10.0 } else { -13.0 });
    b.turn[2] = z(-22.0 + sway) * x(9.0);
    for (i, s) in [(3, 1.0f32), (6, -1.0)] {
        b.turn[i] = z(if floor { 6.0 } else { 26.0 }) * x(s * 5.0);
        b.turn[i + 1] = z(if floor { 14.0 } else { 34.0 });
    }
    for (i, s) in [(9, 1.0f32), (12, -1.0)] {
        b.turn[i] = Quat::from_rotation_y(-s * 0.13) * z(if floor { 84.0 } else { 80.0 });
        // (On the floor its legs lie there, the knees a little up.)
        b.turn[i + 1] = z(if floor { -17.0 } else { -88.0 });
        b.turn[i + 2] = z(if floor { -40.0 } else { 0.0 });
    }
    b
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Nobody jumps from one place to another, whatever they feel, and everybody ends on their feet.
    #[test]
    fn whoever_is_chosen_gets_up_smoothly() {
        for feel in [Feel::Still, Feel::Cool, Feel::Burst, Feel::Tears, Feel::Fist, Feel::Show, Feel::Shock] {
            let list = reacts(feel, &WAIT);
            assert!(list.windows(2).all(|w| w[1].t > w[0].t), "{feel:?}");
            let mut was = plays(&list, 0.0);
            for i in 1..600 {
                let now = plays(&list, i as f32 / 120.0);
                for (a, b) in [(was.at + was.act.hip, now.at + now.act.hip), (was.act.hands[0][0], now.act.hands[0][0]), (was.at + was.act.feet[1].0, now.at + now.act.feet[1].0)] {
                    assert!(a.distance(b) < 0.045, "{feel:?} at {:.2}: {:.3}", now.t, a.distance(b));
                }
                was = now;
            }
            assert!(was.act.hip.y > 0.77 && (was.at.x - UP).abs() < 1e-3, "{feel:?}");
        }
    }
    /// A foot that is on the ground stays where it is while somebody walks.
    #[test]
    fn feet_do_not_slide() {
        let stride = 0.52;
        let speed = stride / 0.60;
        for i in 0..50 {
            let p = i as f32 / 100.0;
            let (a, b) = (walking(p, stride), walking(p + 0.01, stride));
            assert!((a.feet[0].0.x - (b.feet[0].0.x + speed * 0.01)).abs() < 1e-3);
        }
    }

    /// Whoever speaks has their hands on the desk: neither over it nor in it, however they are built.
    #[test]
    fn hands_lie_on_the_desk() {
        use margins::crew::{Look, Suit};
        let top = 0.822;
        let mut bad = Vec::new();
        for k in 0..6u64 {
            let k = margins::actor::Actor::new(&Look::fresh(60 + k, k % 2 == 0, (k % 3) as u8, 2), &Suit([[200; 3]; 3]));
            let mut out = k.points().to_vec();
            for clock in [0.0f32, 5.4] {
                let act = alive(&speaking(clock, top, k.reach()), clock);
                k.bend(&act, &mut out);
                for i in 0..2 {
                    if act.hands[i][0].y > top + 0.05 {
                        continue;
                    }
                    let part = k.hand(i, act.grip[i]);
                    let low = k.idx[part[0] as usize..(part[0] + part[1]) as usize].iter().map(|p| out[*p as usize].pos).filter(|p| p[0] > 0.17).map(|p| p[1]).fold(9.0, f32::min) - top;
                    let ends: Vec<f32> = k.idx[part[0] as usize..(part[0] + part[1]) as usize].iter().map(|p| out[*p as usize].pos).map(|p| p[0]).collect();
                    let far = ends.iter().copied().fold(0.0, f32::max);
                    let tip = k.idx[part[0] as usize..(part[0] + part[1]) as usize].iter().map(|p| out[*p as usize].pos).filter(|p| p[0] > far - 0.05).map(|p| p[1]).fold(9.0, f32::min) - top;
                    println!("{clock} {i}: low {:.1} mm, tips {:.1} mm, to {far:.3}, reach {:.3}", low * 1000.0, tip * 1000.0, k.reach());
                    if !(-0.002..0.003).contains(&low) || tip > 0.008 {
                        bad.push(format!("{clock} {i}: {:.1} mm, tips {:.1} mm", low * 1000.0, tip * 1000.0));
                    }
                }
            }
        }
        assert!(bad.is_empty(), "{}", bad.join("\n"));
    }
}
