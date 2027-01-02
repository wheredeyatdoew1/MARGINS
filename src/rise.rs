//! Getting up. Nobody plays a clip of it: the hips, the lean of the back, both feet and both hands
//! have places to be at each stage, and muscles, arms and legs bring them there as well as they
//! can. Whoever lies on their front comes up over hands and knees, whoever lies on their back sits up
//! and gets their feet under them. Nothing jumps: hips and joints are led from where they are to
//! where they go no faster than people turn.

use crate::body::{sign, top_speed};
use crate::flight::{HELD, LOOSE, THROWN};
use crate::play::{LIVE, Man, Pig, Play};
use crate::traits::{AGILITY, AWARENESS, TOUGHNESS, Job};
use crate::{Athlete, temper};
use glam::Vec3;
use russet_core::muscle::level;

/// [`Athlete::route`]: over hands and knees, or sitting up.
pub const KNEES: u32 = 0;
pub const SITS: u32 = 1;

const AT: [f32; 5] = [0.0, 0.30, 0.55, 0.78, 1.0];
/// How high the hips are (of standing), and how far the back leans the way it looks (degrees).
const HIGH: [[f32; 5]; 2] = [[0.20, 0.47, 0.56, 0.78, 0.965], [0.15, 0.18, 0.40, 0.70, 0.965]];
const LEAN: [[f32; 5]; 2] = [[80.0, 72.0, 48.0, 28.0, 3.0], [-70.0, -12.0, 42.0, 34.0, 3.0]];
/// Where the ankles are: ahead of the hips and above the ground (of standing), for the foot that
/// steps first and for the other.
const STEP: [[[(f32, f32); 5]; 2]; 2] = [
    [[(-0.84, 0.06), (-0.42, 0.06), (0.20, 0.0), (0.14, 0.0), (0.0, 0.0)], [(-0.84, 0.06), (-0.44, 0.06), (-0.40, 0.05), (-0.24, 0.03), (0.0, 0.0)]],
    [[(0.55, 0.0), (0.34, 0.0), (0.12, 0.0), (0.05, 0.0), (0.0, 0.0)], [(0.62, 0.0), (0.46, 0.0), (0.22, 0.0), (0.12, 0.0), (0.0, 0.0)]],
];

/// The same in a hurry: a sprinter's start. Hands stay on the ground while the first foot shoots forward under the
/// chest and the other leg drives, and it comes up out of that low, on its way already.
const HIGH_NOW: [[f32; 5]; 2] = [[0.20, 0.46, 0.60, 0.73, 0.91], [0.15, 0.21, 0.42, 0.67, 0.91]];
const LEAN_NOW: [[f32; 5]; 2] = [[80.0, 78.0, 66.0, 46.0, 21.0], [-70.0, 6.0, 58.0, 46.0, 21.0]];
const STEP_NOW: [[[(f32, f32); 5]; 2]; 2] = [
    [[(-0.84, 0.06), (-0.16, 0.05), (0.15, 0.0), (0.02, 0.0), (-0.10, 0.0)], [(-0.84, 0.06), (-0.62, 0.04), (-0.56, 0.01), (-0.42, 0.0), (-0.28, 0.0)]],
    [[(0.55, 0.0), (0.26, 0.0), (0.02, 0.0), (-0.06, 0.0), (-0.12, 0.0)], [(0.62, 0.0), (0.42, 0.0), (0.18, 0.0), (0.05, 0.0), (0.0, 0.0)]],
];

/// Between the two, by how much of a hurry it is in.
fn mix(a: &Athlete, calm: f32, now: f32) -> f32 {
    calm + (now - calm) * a.hurries
}

fn on(u: f32, k: impl Fn(usize) -> f32) -> f32 {
    let i = (1..4).find(|i| u < AT[*i]).unwrap_or(4);
    let t = ((u - AT[i - 1]) / (AT[i] - AT[i - 1])).clamp(0.0, 1.0);
    let t = t * t * (3.0 - 2.0 * t);
    k(i - 1) + (k(i) - k(i - 1)) * t
}

/// How much it matters to be up again now (0 to 1): all there is for whoever has the ball or can still get to it, or to
/// whoever has it; hardly anything for somebody it has gone past.
pub fn urge(men: &[Man], i: usize, pig: &Pig, p: &Play) -> f32 {
    let m = &men[i];
    if p.phase != LIVE {
        return 0.0;
    }
    if m.a.carries != 0 {
        return 1.0;
    }
    let pace = top_speed(&m.a);
    let far = |at: Vec3| level(at - m.com).length();
    let much = match pig.b.state {
        LOOSE if pig.b.dead == 0 => 1.0 - 0.6 * ((far(pig.t.pos) - 6.0) / 12.0).clamp(0.0, 1.0),
        THROWN if pig.b.dead == 0 => {
            // There before it comes down, or soon enough for whoever has it then.
            let (at, t) = crate::flight::down(pig.t.pos, pig.v.lin, crate::flight::CHEST_HIGH);
            1.0 - 0.65 * ((far(at) - pace * (t - 0.8).max(0.0) - 3.0) / 12.0).clamp(0.0, 1.0)
        }
        HELD => match men.iter().find(|x| x.a.carries != 0) {
            Some(c) => {
                // Behind him and slower: there is no catching up.
                let d = level(c.com - m.com);
                let runs = level(c.vel).dot(d.normalize_or_zero());
                let gone = ((d.length() + 2.2 * (runs - 0.8 * pace).max(0.0) - 8.0) / 14.0).clamp(0.0, 1.0);
                let own = if c.a.team == m.a.team && c.a.job != Job::Passer as u32 { 0.85 } else { 1.0 };
                own * (1.0 - 0.7 * gone)
            }
            None => 0.4,
        },
        _ => 0.3,
    };
    // (Some see at once that it isn't over, and some would get up if it was.)
    let sees = 0.62 + 0.38 * m.a.live[AWARENESS] / 99.0;
    (much * sees * (0.72 + 0.28 * m.a.live[TOUGHNESS] / 99.0) * if m.a.temper == temper::GRITTY { 1.2 } else { 1.0 } * 1.12).clamp(0.0, 1.0)
}

/// How long it lies there first (s): in a play it hurries; after one, two to three seconds, by how
/// hard it came down.
pub fn rest(a: &Athlete, over: bool, urge: f32) -> f32 {
    if crate::low::slides(a) && !over {
        // (Up again out of the slide.)
        return 0.42 - 0.12 * urge;
    }
    if a.slam < 0.0 {
        // (It tried already.)
        return 0.30 - 0.12 * urge;
    }
    let hard = ((a.slam - 7.0) / 7.0).clamp(0.0, 1.0);
    // The air has to come back first, however urgent it is: longer after a big hit, and for whoever threw themselves at
    // somebody or at a ball.
    if over { 2.0 + hard } else { (0.72 + 0.80 * hard + 0.50 * (a.dove == crate::low::DIVE) as u32 as f32) * (1.0 - 0.28 * urge) }
}

/// How long it takes in all until it begins to get up.
pub fn waits(a: &Athlete, over: bool, urge: f32) -> f32 {
    rest(a, over, urge) * temper::hurry(a)
}

/// Down still, but about to: hands under the chest, head up, a knee drawn in (0 to 1).
pub fn stirs(a: &Athlete, over: bool, urge: f32) -> f32 {
    if a.mode != crate::DOWN || over || a.slam < 0.0 {
        return 0.0;
    }
    ((urge - 0.25) * 3.0).clamp(0.0, 1.0) * ((a.clock - waits(a, over, urge) + 0.38) / 0.30).clamp(0.0, 1.0)
}

/// Seconds from the ground to its feet.
pub fn takes(a: &Athlete, over: bool, urge: f32) -> f32 {
    let fit = 0.5 * (a.live[AGILITY] + a.live[TOUGHNESS]) / 99.0;
    // (Whoever hurries gathers itself, and then all of it goes at once.)
    let drives = 1.0 + a.hurries * if a.rises < 0.30 { 0.10 } else { -0.35 };
    (2.5 - 0.9 * fit) * if over { 1.0 } else { (0.55 - 0.10 * urge) * drives }
}

/// How it starts: which route, and which way it will look. `spine` and `front` are the ways its back
/// and its chest point.
pub fn begin(a: &mut Athlete, spine: Vec3, front: Vec3, urge: f32) {
    a.hurries = ((urge - 0.20) / 0.45).clamp(0.0, 1.0);
    let along = Vec3::new(spine.x, 0.0, spine.z).normalize_or(Vec3::new(a.ahead[0], 0.0, a.ahead[1]));
    // (The way that is less of a turn; from the side, either.)
    a.route = if a.dove == crate::low::KNEES && front.y > -0.7 { KNEES } else if front.y > 0.25 || front.y > -0.25 && a.bend > 0.0 { SITS } else { KNEES };
    let ahead = if a.route == SITS { -along } else { along };
    // (Whoever slid is half way up already.)
    let ahead = if crate::low::slides(a) { Vec3::new(a.ahead[0], 0.0, a.ahead[1]) } else { ahead };
    let kneels = a.dove == crate::low::KNEES && spine.y > 0.4;
    (a.ahead, a.rises) = ([ahead.x, ahead.z], if kneels { 0.32 } else { 0.0 });
}

/// How fast the hips are turned at most, and a joint (rad/s).
pub const TURNS: f32 = 3.2;
pub const BENDS: f32 = 5.0;

fn route(a: &Athlete) -> usize {
    a.route.min(1) as usize
}

/// How far it is with getting off already, while it still gets up (0 to 1).
pub fn off(a: &Athlete, urge: f32) -> f32 {
    urge * ((a.rises - 0.30) / 0.45).clamp(0.0, 1.0)
}

/// The height of its hips now, of standing.
pub fn high(a: &Athlete) -> f32 {
    on(a.rises, |i| mix(a, HIGH[route(a)][i], HIGH_NOW[route(a)][i]))
}

/// Which way its back points: low and forward to the last, if it is off again at once.
pub fn up(a: &Athlete) -> Vec3 {
    let (sn, cs) = libm::sincosf(on(a.rises, |i| mix(a, LEAN[route(a)][i], LEAN_NOW[route(a)][i])).to_radians());
    Vec3::new(a.ahead[0] * sn, cs, a.ahead[1] * sn)
}

/// Where ankle `k` goes: ahead of the hips, above where it stands, and how far the toes point down.
pub fn ankle(a: &Athlete, k: usize) -> (f32, f32, f32) {
    let first = (sign(k) * a.bend < 0.0) as usize;
    let (s, q) = (&STEP[route(a)][first], &STEP_NOW[route(a)][first]);
    let (x, y) = (on(a.rises, |i| mix(a, s[i].0, q[i].0)), on(a.rises, |i| mix(a, s[i].1, q[i].1)));
    // (A foot that comes forward is lifted on its way.)
    let lift = if a.route == KNEES && first == 0 { 4.0 * ((a.rises - 0.30) / 0.25).clamp(0.0, 1.0) * (1.0 - ((a.rises - 0.30) / 0.25).clamp(0.0, 1.0)) * mix(a, 0.06, 0.13) } else { 0.0 };
    (x, y + lift, -22.0 * y)
}

/// How much further apart than under the hips its feet are (m), and how far its knees point outward (of ahead): room for both
/// legs while they are folded under it or in front of it, side by side again once it stands.
pub fn apart(a: &Athlete) -> (f32, f32) {
    const FEET: [[f32; 5]; 2] = [[0.10, 0.12, 0.08, 0.03, 0.0], [0.14, 0.17, 0.12, 0.05, 0.0]];
    const KNEES: [[f32; 5]; 2] = [[0.25, 0.30, 0.20, 0.08, 0.0], [0.40, 0.55, 0.40, 0.15, 0.0]];
    (on(a.rises, |i| FEET[route(a)][i]), on(a.rises, |i| KNEES[route(a)][i]))
}

/// Where a hand of one who still lies there goes, about to get up.
pub fn braces(a: &Athlete, k: usize, chest: Vec3, front: Vec3) -> Vec3 {
    let ahead = Vec3::new(a.ahead[0], 0.0, a.ahead[1]);
    let face = level(front).normalize_or(ahead);
    let out = Vec3::new(-face.z, 0.0, face.x) * sign(k);
    let at = chest + out * 0.30 - face * 0.06;
    Vec3::new(at.x, 0.045, at.z)
}

/// Where hand `k` goes, seen from its shoulder; the height is the ground's own where it leans on that.
pub fn hand(a: &Athlete, k: usize, shoulder: Vec3, knee: Vec3) -> Option<Vec3> {
    let ahead = Vec3::new(a.ahead[0], 0.0, a.ahead[1]);
    let out = Vec3::new(-ahead.z, 0.0, ahead.x) * sign(k);
    let ground = |v: Vec3| Vec3::new(v.x, 0.045, v.z);
    let first = sign(k) * a.bend >= 0.0;
    match (a.route, a.rises) {
        (KNEES, u) if u < if first { mix(a, 0.48, 0.60) } else { mix(a, 0.62, 0.74) } => Some(ground(shoulder + ahead * mix(a, 0.10, 0.18) + out * 0.05)),
        // Lying on its back it pushes itself up beside its hips. (Never from behind its shoulders: an arm that has to
        // come back from there goes up over the head, and stands in the air while the rest squats.)
        (SITS, u) if u < 0.36 => Some(ground(shoulder + ahead * (0.40 - 0.26 * (u / 0.28).min(1.0)) + out * 0.20)),
        // On its knees with both, and up; or off the ground before it, in a hurry.
        (SITS, u) if u < 0.60 && a.hurries >= 0.5 => Some(ground(shoulder + ahead * 0.12 + out * 0.05)),
        (SITS, u) if u < 0.84 && a.hurries < 0.5 => Some(knee + Vec3::Y * 0.09),
        // Off the knee.
        (_, u) if u < 0.86 && first && a.hurries < 0.5 => Some(knee + Vec3::Y * 0.09),
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Nobody is up at once: there is always a moment in which they can't, longer after a hard hit and after a dive.
    #[test]
    fn a_moment_down_comes_first() {
        let soft = Athlete { slam: 5.0, ..Default::default() };
        let hard = Athlete { slam: 14.0, ..soft };
        let dove = Athlete { dove: crate::low::DIVE, ..soft };
        for urge in [0.0, 0.5, 1.0] {
            let [a, b, c] = [soft, hard, dove].map(|a| rest(&a, false, urge));
            assert!(a > 0.5 && b > a + 0.5 && c > a + 0.3, "at {urge}: {a:.2} s, hit hard {b:.2} s, after a dive {c:.2} s");
        }
        assert!(rest(&hard, false, 1.0) < rest(&hard, false, 0.0), "in a hurry it is a little shorter");
    }
}
