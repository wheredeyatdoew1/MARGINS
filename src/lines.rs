//! Where feet are, to the millimetre, and what the lines say about it. Physics makes do with a simple box for a foot;
//! what counts here is the shoe as it is drawn: its corners are taken off the model once and go with the foot. By them it
//! is decided whether a toe is still in, where feet are put next to a line, and when a catch is one: two feet down in
//! bounds, or any other part of the body, with the ball held.

use crate::body::{foot, hand};
use crate::play::{MATCH, Man, WIDE};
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

/// [`Athlete::tread`]: what has touched the ground since it has had hold of the ball. The first two are its feet.
pub const BODY_IN: u32 = 4;
pub const OUT: u32 = 8;

/// Whether that makes it a catch.
pub fn complete(tread: u32) -> bool {
    tread & OUT == 0 && (tread & 3 == 3 || tread & BODY_IN != 0)
}

/// What touches the ground, and where: into [`Man::steps`], and into what it has done with the ball in its hands.
pub fn tread(m: &mut Man, d: &DollShape, soles: &Soles, holds: bool, drill: u32) {
    let ends = drill == MATCH;
    if !holds {
        m.a.tread = 0;
    }
    m.steps = [Step::default(); 2];
    if !holds && over(m.com, ends) < -3.0 {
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
    if holds && !complete(m.a.tread) {
        if out {
            m.a.tread |= OUT;
        } else {
            m.a.tread |= m.steps[0].down as u32 | (m.steps[1].down as u32) << 1 | if lies { BODY_IN } else { 0 };
        }
    }
}

/// How well somebody knows where the line is (0 to 1).
pub fn knows(a: &Athlete) -> f32 {
    ((a.live[AWARENESS] - 48.0) / 42.0).clamp(0.0, 1.0)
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
    if k < 0.12 || over(m.com, ends) < -1.6 || over(m.com, ends) > 0.9 || !(has || unsure || comes.is_some()) {
        return None;
    }
    // (Whoever runs along it can't go on a rope beyond it.)
    if !unsure && comes.is_none() && over(m.com, ends) > 0.0 {
        return None;
    }
    let (way, line) = nearest(m.com, ends);
    // (Whoever is less sure of it misjudges it, always about as much.)
    let astray = (1.0 - k) * 0.42 * (m.a.plan - 0.35);
    let reach = [0, 1].map(|f| {
        let g = &d.legs[if d.legs[0].hip.z > 0.0 { f } else { 1 - f }];
        let b = &m.b[foot(f)];
        let ankle = g.ankle - d.limbs[foot(f)].mid;
        soles[f].iter().map(|p| (b.r * (*p - ankle)).dot(way)).fold(0.0, f32::max)
    });
    // Both down at once when there is no time for another stride: the body goes over the line, the toes don't.
    let goes = m.vel.dot(way);
    let left = (line - m.com.dot(way)) / goes.max(0.5);
    let drags = (unsure || comes.is_some_and(|t| t < 0.02 + 0.38 * k)) && goes > 0.5 && left < 0.45;
    Some(Edge { way, at: line - 0.045 + astray, reach, drags })
}

/// With the ball in its hands next to a line, and not both feet down yet: it gives up what takes it out.
pub fn holds_back(m: &Man, go: Vec3) -> Vec3 {
    let k = knows(&m.a);
    if m.a.tread == 0 || complete(m.a.tread) || k < 0.12 || over(m.com, true) < -1.2 {
        return go;
    }
    let (way, _) = nearest(m.com, true);
    go - way * go.dot(way).max(0.0) * k
}

/// Where the body can be for a ball that comes by near a line, its feet still in: `at` as it would be without one.
pub fn keeps_in(a: &Athlete, at: Vec3, ball: Vec3, ends: bool) -> Vec3 {
    let k = knows(a);
    let (way, line) = nearest(at, ends);
    // (Hands get to a ball so far outside.)
    let most = line - 0.30 + 1.2 * (1.0 - k);
    let far = at.dot(way) - most;
    if far <= 0.0 || ball.dot(way) - most > 0.95 { at } else { at - way * far }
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
