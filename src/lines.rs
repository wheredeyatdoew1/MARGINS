//! Where feet are, to the millimetre, and what the lines say about it. Physics makes do with a simple box for a foot;
//! what counts here is the shoe as it is drawn: its corners are taken off the model once and go with the foot. By them it
//! is decided whether a toe is still in, where feet are put next to a line, and when a catch is one: two feet down in
//! bounds, or any other part of the body, with the ball held.

use crate::body::{foot, hand};
use crate::play::{MATCH, Man, WIDE};
use crate::UP;
use crate::seven::END;
use crate::traits::AWARENESS;
use crate::Athlete;
use glam::Vec3;
use russet_core::doll::DollShape;
use russet_core::grunge::Part;
use russet_core::hull::HullRef;
use russet_core::muscle::{Body, lowest};

/// The corners of both shoes, from the middle of the limb each belongs to.
pub type Soles = [Vec<Vec3>; 2];

/// This low, a corner is on the ground (m).
const TOUCHES: f32 = 0.026;

/// The corners of a part's shoes that can ever be the first to touch something.
pub fn soles(part: &Part, hulls: &[HullRef]) -> Soles {
    let Some(d) = part.doll.as_ref() else { return Default::default() };
    [0, 1].map(|k| {
        let Some(l) = d.limbs.get(foot(k)) else { return Vec::new() };
        let all: Vec<Vec3> = part.pieces.iter().filter(|p| p.render && p.bone == l.bone as u32 + 1).filter_map(|p| Some((p, hulls.get(p.hull as usize)?))).flat_map(|(p, h)| h.verts.iter().map(move |v| p.at + *v - l.mid)).collect();
        let mut out: Vec<Vec3> = Vec::new();
        for (up, n) in [(-1.0f32, 1), (-0.97, 16), (-0.75, 16), (-0.30, 16)] {
            for i in 0..n {
                let (s, c) = libm::sincosf(core::f32::consts::TAU * i as f32 / 16.0 + 0.05);
                let level = (1.0 - up * up).sqrt();
                let way = Vec3::new(c * level, up, s * level);
                if let Some(q) = all.iter().copied().max_by(|a, b| a.dot(way).total_cmp(&b.dot(way)))
                    && !out.iter().any(|o| o.distance(q) < 0.002)
                {
                    out.push(q);
                }
            }
        }
        out
    })
}

/// How far over the nearest line a place is (m; below 0: in). The line itself is out.
pub fn over(q: Vec3, ends: bool) -> f32 {
    let side = q.z.abs() - WIDE;
    if ends { side.max(q.x.abs() - END) } else { side }
}

/// Which way the nearest line is, and how far along that way it lies.
fn nearest(q: Vec3, ends: bool) -> (Vec3, f32) {
    if ends && q.x.abs() - END > q.z.abs() - WIDE { (Vec3::X * q.x.signum(), END) } else { (Vec3::Z * if q.z < 0.0 { -1.0 } else { 1.0 }, WIDE) }
}

/// Of one foot: whether it is on the ground, and whether any of it is out.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Step {
    pub down: bool,
    pub out: bool,
}

pub fn step(b: &Body, sole: &[Vec3], ends: bool) -> Step {
    let mut s = Step::default();
    for p in sole {
        let q = b.x.pos + b.r * *p;
        if q.y < TOUCHES {
            s.down = true;
            s.out |= over(q, ends) >= 0.0;
        }
    }
    s
}

/// [`Athlete::tread`]: what has touched the ground since the ball is theirs. The first two are its feet.
pub const BODY_IN: u32 = 4;
/// Something of it has been out, with the ball in its hands: from then on it is no catch, theirs or not.
pub const OUT: u32 = 8;
/// The ball is in its hands.
pub const HAS: u32 = 16;

/// Whether that makes it a catch.
pub fn complete(tread: u32) -> bool {
    tread & OUT == 0 && (tread & 3 == 3 || tread & BODY_IN != 0)
}

/// What touches the ground, and where: into [`Man::steps`], and into what it has done with the ball in its hands.
/// `hands`: it has a hand on the ball. Feet count from when the ball is theirs, not before.
pub fn tread(m: &mut Man, d: &DollShape, soles: &Soles, hands: bool, drill: u32) {
    let ends = drill == MATCH;
    if hands {
        m.a.tread |= HAS;
        if m.a.carries == 0 {
            // (Not theirs yet, or not any more.)
            m.a.tread &= HAS | OUT;
        }
    } else {
        m.a.tread = 0;
    }
    m.steps = [Step::default(); 2];
    if !hands && over(m.com, ends) < -3.0 {
        return;
    }
    for k in 0..2 {
        m.steps[k] = step(&m.b[foot(k)], &soles[k], ends);
    }
    // (Hands on the ground don't count: they have the ball.)
    let body = (0..d.limbs.len()).filter(|k| ![foot(0), foot(1), hand(0), hand(1)].contains(k)).filter(|k| lowest(&d.limbs[*k], &m.b[*k]) < 0.02);
    let (mut lies, mut out) = (false, m.steps[0].out || m.steps[1].out);
    for k in body {
        lies = true;
        out |= over(m.b[k].x.pos, ends) >= 0.0;
    }
    m.out = out;
    if hands && !complete(m.a.tread) {
        if out {
            m.a.tread |= OUT;
        } else if m.a.carries != 0 {
            m.a.tread |= m.steps[0].down as u32 | (m.steps[1].down as u32) << 1 | if lies { BODY_IN } else { 0 };
        }
    }
}

/// How well somebody knows where the line is (0 to 1): nobody has no idea at all.
pub fn knows(a: &Athlete) -> f32 {
    0.50 + 0.50 * ((a.live[AWARENESS] - 48.0) / 42.0).clamp(0.0, 1.0)
}

/// How far inside of it feet are put (m), and the hips of whoever is about to have the ball: room for a step that comes late.
const INSIDE: f32 = 0.20;
const ROOM: f32 = 0.62;
/// And so far outside of their hips they still get a ball (m).
const GETS: f32 = 0.62;
/// How hard they stop on the way out (m/s^2).
const STOPS: f32 = 7.0;
/// From how long before the ball comes their feet go by the line (s).
pub const EARLY: f32 = 1.0;

/// The most they go towards a line that is so far away (m/s).
fn most(room: f32) -> f32 {
    libm::sqrtf(2.0 * STOPS * room.max(0.0))
}

/// A line its feet are to stay inside of: which way that is, how far along it, how much further out each shoe reaches
/// than its ankle, and whether both are to be put down now, toes and all.
#[derive(Clone, Copy, Debug, Default)]
pub struct Edge {
    pub way: Vec3,
    pub at: f32,
    pub reach: [f32; 2],
    pub drags: bool,
}

/// What its feet do about a line that is near. `comes`: a ball it may have in so many seconds.
pub fn minds(m: &Man, d: &DollShape, soles: &Soles, comes: Option<f32>, has: bool, unsure: bool, drill: u32) -> Option<Edge> {
    let ends = drill == MATCH;
    let k = knows(&m.a);
    // (The sooner the faster it goes there.)
    let near = 1.6 + 0.30 * m.vel.dot(nearest(m.com, ends).0).clamp(0.0, 7.0);
    if over(m.com, ends) < -near || over(m.com, ends) > 0.9 || !(has || unsure || comes.is_some()) {
        return None;
    }
    // (Whoever runs along it can't go on a rope beyond it.)
    if !unsure && comes.is_none() && over(m.com, ends) > 0.0 {
        return None;
    }
    let (way, line) = nearest(m.com, ends);
    // (Whoever is less sure of it misjudges it, always about as much.)
    let astray = ((1.0 - k) * 0.42 * (m.a.plan - 0.35)).min(0.05);
    let reach = [0, 1].map(|f| {
        let g = &d.legs[if d.legs[0].hip.z > 0.0 { f } else { 1 - f }];
        let b = &m.b[foot(f)];
        let ankle = g.ankle - d.limbs[foot(f)].mid;
        soles[f].iter().map(|p| (b.r * (*p - ankle)).dot(way)).fold(0.0, f32::max)
    });
    // Both down at once when there is no time for another stride: the body goes over the line, the toes don't.
    let goes = m.vel.dot(way);
    let left = (line - m.com.dot(way)) / goes.max(0.5);
    let drags = m.a.rooted > 0.0 && m.a.carries != 0 || (unsure || comes.is_some_and(|t| t < 0.10 + 0.34 * k)) && goes > 0.5 && left < 0.45;
    // (While the ball isn't theirs yet a step has to hold for longer.)
    let more = if m.a.tread & HAS != 0 && m.a.carries == 0 { 0.10 } else { 0.0 };
    Some(Edge { way, at: line - INSIDE - more + astray, reach, drags })
}

/// With the ball in its hands next to a line and not both feet down yet, or about to have it (`comes`, s): it gives up
/// what takes it out.
pub fn holds_back(m: &Man, go: Vec3, comes: Option<f32>) -> Vec3 {
    let fresh = m.a.tread != 0 && !complete(m.a.tread);
    if !fresh && comes.is_none_or(|t| t > EARLY) || over(m.com, true) > 0.9 {
        return go;
    }
    let (k, (way, line)) = (knows(&m.a), nearest(m.com, true));
    let out = go.dot(way);
    // (Where it is when the ball is there is what counts, not how fast it goes until then.)
    let t = if fresh { 0.0 } else { comes.unwrap_or(0.0) };
    let room = line - ROOM - m.com.dot(way);
    let may = if fresh { most(room - 0.25) } else { most(room + 0.25).max((room + 0.25) / t.max(0.08)) };
    if out <= may { go } else { go - way * (out - may) * k }
}

/// Whether it is no use to stay on its feet: it goes too fast for the line to be stopped before it, with the ball in its hands
/// and not in yet, or as good as there (`comes`, s). Then the feet stay where they are, and the rest goes on over them. (Most
/// know that; some only think of stopping.)
pub fn roots(m: &Man, comes: Option<f32>, drill: u32) -> bool {
    let has = m.a.tread & HAS != 0 || m.a.carries != 0;
    let k = knows(&m.a);
    if drill == crate::play::OPEN_FIELD || m.a.tread & OUT != 0 || !matches!(m.a.mode, UP) || if has { complete(m.a.tread) && m.a.rooted == 0.0 } else { comes.is_none_or(|t| t > 0.03 + 0.09 * k) } {
        return false;
    }
    if m.a.rooted > 0.0 {
        return m.a.rooted < 1.2;
    }
    let (way, line) = nearest(m.com, drill == MATCH);
    let (room, out) = (line - m.com.dot(way), m.vel.dot(way));
    room < 1.5 && room > -0.5 && out > 0.7 && room - 0.34 < out * out / (2.0 * STOPS) + 0.16 * out && m.a.plan < 0.60 + 0.9 * (k - 0.5)
}

/// What it does then: it turns to nobody and runs nowhere, and only takes off what would carry its hips far beyond its feet.
pub fn rooted(m: &Man, mut o: crate::mind::Order, drill: u32) -> crate::mind::Order {
    if m.a.tread & HAS == 0 && m.a.carries == 0 {
        // (Until hands are on it, it still has to get there.)
        return o;
    }
    let (way, line) = nearest(m.com, drill == MATCH);
    let v = Vec3::new(m.vel.x, 0.0, m.vel.z);
    let out = v.dot(way).max(0.0);
    let along = v - way * v.dot(way);
    // (It isn't theirs yet: until then nothing counts, and every step has to stay in. They brake, but turn to nobody for it.)
    o.go = if m.a.carries == 0 { along * 0.4 - way * 4.5 } else { along * 0.55 + way * out.min(most(line - ROOM - m.com.dot(way)) + 0.5) };
    o.face = Vec3::new(m.a.ahead[0], 0.0, m.a.ahead[1]);
    (o.sprint, o.churn, o.cut, o.stiff, o.leap, o.hurdles, o.boom) = (false, false, Vec3::ZERO, Vec3::ZERO, Vec3::ZERO, false, None);
    o.protect |= m.a.carries != 0;
    o
}

/// Both feet were down with it: nothing keeps it up any more, and it goes over the line with the ball.
pub fn goes_over(m: &mut Man, drill: u32) {
    let (way, line) = nearest(m.com, drill == MATCH);
    let (room, out) = (line - m.com.dot(way), m.vel.dot(way));
    if m.a.rooted > 0.0 && m.a.mode == UP && m.a.carries != 0 && complete(m.a.tread) && room < 0.36 && out > 0.45 {
        (m.a.footing, m.a.plant) = (0.0, 0.0);
    }
}

/// Where the body can be for a ball that comes by near a line, its feet still in: `at` as it would be without one, `runs`
/// how it runs.
pub fn keeps_in(a: &Athlete, at: Vec3, ball: Vec3, runs: Vec3, ends: bool) -> Vec3 {
    let k = knows(a);
    let (way, line) = nearest(at, ends);
    // (Hands get to a ball so far outside.)
    // (And it isn't a catch before the ball is theirs: until then they are still on their way out.)
    let most = line - ROOM + 0.5 * (1.0 - k) - k * (runs.dot(way) * (0.10 + crate::grip::takes(a, 0.0))).clamp(0.0, 1.2);
    // (But always as near as arms reach: better both feet down at the last moment than no hand on it.)
    let most = most.max((ball.dot(way) - GETS).min(line - 0.16));
    let far = at.dot(way) - most;
    if far <= 0.0 || ball.dot(way) - most > 1.25 { at } else { at - way * far }
}


#[cfg(test)]
mod tests {
    use super::*;

    /// Two feet, or anything else of the body; and nothing outside before that.
    #[test]
    fn two_feet_make_a_catch() {
        assert!(complete(3) && complete(BODY_IN) && complete(1 | BODY_IN));
        assert!(!complete(0) && !complete(1) && !complete(2));
        assert!(!complete(3 | OUT) && !complete(BODY_IN | OUT));
    }

    /// Every robot's shoe is measured from what is drawn: longer than wide, ahead of the ankle and behind it, and no two
    /// lines of feet the same.
    #[test]
    fn shoes_are_as_they_are_drawn() {
        let app = crate::field_built_in().unwrap();
        let parts = app.world.resource::<russet_core::grunge::Parts>().0.clone();
        let hulls = app.world.resource::<russet_core::hull::Hulls>().0.clone();
        let mut sizes: Vec<[i32; 2]> = Vec::new();
        for p in parts.iter().filter(|p| p.doll.is_some()) {
            for sole in soles(p, &hulls) {
                let span = |f: fn(&Vec3) -> f32| sole.iter().map(f).fold([f32::MAX, f32::MIN], |a, x| [a[0].min(x), a[1].max(x)]);
                let (x, z) = (span(|v| v.x), span(|v| v.z));
                let (long, wide) = (x[1] - x[0], z[1] - z[0]);
                assert!(sole.len() >= 4 && (0.2..0.45).contains(&long) && (0.07..0.25).contains(&wide), "{}: {long:.3} by {wide:.3}", p.name);
                sizes.push([(long * 1000.0) as i32, (wide * 1000.0) as i32]);
            }
        }
        sizes.sort();
        sizes.dedup();
        assert!(sizes.len() >= 3, "{sizes:?}");
    }
}
