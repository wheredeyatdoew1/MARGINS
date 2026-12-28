//! Plays that were really played, kept to be looked at: how every robot's bones were turned, twenty times a second, and
//! where the ball was (`scenes/plays.bin`, written by `margins plays`). Whoever is shown in one has their own robot, so
//! only turns are kept, and where the hips were.

use crate::body::LIMBS;
use crate::flight::Ball;
use crate::play::{Play, squad};
use crate::unit::{ABOVE, Bent, Unit};
use crate::Athlete;
use glam::{Quat, Vec3};
use russet_core::components::Transform;
use russet_core::rigid::Shape;
use russet_core::doll::Limb;
use russet_core::grunge::Parts;
use russet_ecs::{Entity, World};
use std::path::Path;

/// Moments a second.
pub const RATE: f32 = 20.0;
/// Which limb each of [`crate::unit::BONES`] is.
const OF: [usize; LIMBS] = [0, 1, 2, 3, 4, 5, 9, 10, 11, 6, 7, 8, 12, 13, 14];

/// One of them in one moment: where the hips are, and how each bone is turned (in the world).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Frame {
    pub hips: Vec3,
    pub turn: [Quat; LIMBS],
}

impl Default for Frame {
    fn default() -> Frame {
        Frame { hips: Vec3::ZERO, turn: [Quat::IDENTITY; LIMBS] }
    }
}

/// Somebody in a play: 0 has the ball, 1 the other side; which of their club's chart; how long their leg was.
#[derive(Clone, Debug, PartialEq)]
pub struct Man {
    pub team: u8,
    pub place: u8,
    pub leg: f32,
    pub at: Vec<Frame>,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Tape {
    pub men: Vec<Man>,
    pub ball: Vec<(Vec3, Quat)>,
    /// Where the play begins (x; they go towards +x), and how far it went (m).
    pub line: f32,
    pub gain: f32,
}

/// The largest three of a turn's numbers left out one by one: ten bits each for the others.
fn pack(q: Quat) -> u32 {
    let v = q.normalize().to_array();
    let k = (0..4).max_by(|a, b| v[*a].abs().total_cmp(&v[*b].abs())).unwrap_or(3);
    let s = if v[k] < 0.0 { -1.0 } else { 1.0 };
    let mut out = (k as u32) << 30;
    for (i, j) in (0..4).filter(|j| *j != k).enumerate() {
        let x = (v[j] * s * std::f32::consts::SQRT_2).clamp(-1.0, 1.0);
        out |= (((x * 511.0).round() + 511.0) as u32) << (10 * i);
    }
    out
}
fn unpack(x: u32) -> Quat {
    let k = (x >> 30) as usize;
    let mut v = [0.0f32; 4];
    let mut sum = 0.0;
    for (i, j) in (0..4).filter(|j| *j != k).enumerate() {
        v[j] = ((x >> (10 * i) & 1023) as f32 - 511.0) / 511.0 / std::f32::consts::SQRT_2;
        sum += v[j] * v[j];
    }
    v[k] = (1.0 - sum).max(0.0).sqrt();
    Quat::from_array(v).normalize()
}

impl Tape {
    /// How everybody on the field is just now, one more moment of it.
    pub fn adds(&mut self, w: &World, p: &Play) {
        let parts = &w.resource::<Parts>().0;
        let mut men: Vec<(Entity, u32, u32, usize)> = w.query_ref::<(Entity, &Athlete, &Shape)>().map(|(e, a, s)| (e, a.slot, a.team, s.hull_index())).collect();
        men.sort_by_key(|m| (m.2, m.1));
        if self.men.is_empty() {
            self.line = p.line;
            for (_, _, team, part) in &men {
                // (Its squad is one of the two clubs'.)
                let place = (0..2).find_map(|c| squad(parts, c).position(|k| k == *part)).unwrap_or(0) as u8;
                let leg = parts[*part].doll.as_ref().map_or(0.8, |d| d.limbs[6].at.y - d.limbs[8].at.y);
                self.men.push(Man { team: *team as u8, place, leg, at: Vec::new() });
            }
        }
        if men.len() != self.men.len() {
            return;
        }
        for ((e, _, _, part), m) in men.iter().zip(&mut self.men) {
            let mut f = m.at.last().copied().unwrap_or_default();
            let Some(d) = &parts[*part].doll else { continue };
            for (l, t) in w.query_ref::<(&Limb, &Transform)>().filter(|(l, _)| l.of == [e.index, e.generation]) {
                let k = l.limb as usize;
                let (Some(s), Some(i)) = (d.limbs.get(k), OF.iter().position(|o| *o == k)) else { continue };
                f.turn[i] = (t.rot * s.turn.inverse()).normalize();
                if k == 0 {
                    f.hips = t.pos + f.turn[i] * (s.at - s.mid);
                }
            }
            m.at.push(f);
        }
        let ball = w.query_ref::<(&Ball, &Transform)>().next().map_or((Vec3::ZERO, Quat::IDENTITY), |(_, t)| (t.pos, t.rot));
        self.ball.push(ball);
    }

    /// How long it is (s).
    pub fn long(&self) -> f32 {
        self.ball.len().saturating_sub(1) as f32 / RATE
    }

    fn between(&self, t: f32) -> (usize, usize, f32) {
        let x = (t * RATE).clamp(0.0, self.ball.len().saturating_sub(1) as f32);
        let i = x as usize;
        (i, (i + 1).min(self.ball.len().saturating_sub(1)), x - i as f32)
    }

    /// Where the ball is at `t`.
    pub fn ball(&self, t: f32) -> (Vec3, Quat) {
        let (a, b, u) = self.between(t);
        let (Some(x), Some(y)) = (self.ball.get(a), self.ball.get(b)) else { return Default::default() };
        (x.0.lerp(y.0, u), x.1.slerp(y.1, u))
    }

    /// How the `k`th of them stands at `t`, in a unit of these measures: where its hips go, and every bone on the one above.
    pub fn man(&self, k: usize, t: f32, unit: &Unit) -> (Bent, Vec3) {
        let (a, b, u) = self.between(t);
        let m = &self.men[k];
        let (Some(x), Some(y)) = (m.at.get(a), m.at.get(b)) else { return Default::default() };
        let turn: [Quat; LIMBS] = std::array::from_fn(|i| x.turn[i].slerp(y.turn[i], u));
        let hips = x.hips.lerp(y.hips, u);
        // (On longer legs they are higher up.)
        let root = Vec3::new(hips.x, 0.0, hips.z);
        let high = hips.y * (unit.leg / m.leg.max(0.2)).clamp(0.7, 1.4);
        let bent = Bent { turn: std::array::from_fn(|i| if i == 0 { turn[0] } else { (turn[ABOVE[i]].inverse() * turn[i]).normalize() }), hips: Vec3::Y * high - unit.at[0] };
        (bent, root)
    }
}

/// All of them as bytes.
pub fn write(all: &[Tape]) -> Vec<u8> {
    let mut out = b"PLAY1\0\0\0".to_vec();
    let mut n = |x: &[u8]| out.extend_from_slice(x);
    n(&(all.len() as u32).to_le_bytes());
    let near = |v: Vec3| [v.x, v.y, v.z].map(|x| ((x * 400.0).round().clamp(-32000.0, 32000.0) as i16).to_le_bytes()).concat();
    for t in all {
        n(&t.line.to_le_bytes());
        n(&t.gain.to_le_bytes());
        n(&(t.ball.len() as u32).to_le_bytes());
        n(&(t.men.len() as u32).to_le_bytes());
        for b in &t.ball {
            n(&near(b.0));
            n(&pack(b.1).to_le_bytes());
        }
        for m in &t.men {
            n(&[m.team, m.place]);
            n(&m.leg.to_le_bytes());
            for f in &m.at {
                n(&near(f.hips));
                f.turn.iter().for_each(|q| n(&pack(*q).to_le_bytes()));
            }
        }
    }
    out
}

/// And back. None: that isn't what they are.
pub fn read(b: &[u8]) -> Option<Vec<Tape>> {
    let mut at = 8usize;
    if b.get(..8)? != b"PLAY1\0\0\0" {
        return None;
    }
    let mut take = |n: usize| {
        let s = b.get(at..at + n);
        at += n;
        s
    };
    fn u(b: &[u8]) -> u32 {
        u32::from_le_bytes([b[0], b[1], b[2], b[3]])
    }
    fn near(b: &[u8]) -> Vec3 {
        Vec3::from_array(std::array::from_fn(|k| i16::from_le_bytes([b[2 * k], b[2 * k + 1]]) as f32 / 400.0))
    }
    let count = u(take(4)?);
    let mut all = Vec::new();
    for _ in 0..count.min(1000) {
        let mut t = Tape { line: f32::from_bits(u(take(4)?)), gain: f32::from_bits(u(take(4)?)), ..Default::default() };
        let (frames, men) = (u(take(4)?), u(take(4)?));
        for _ in 0..frames {
            t.ball.push((near(take(6)?), unpack(u(take(4)?))));
        }
        for _ in 0..men.min(30) {
            let who = take(2)?;
            let mut m = Man { team: who[0], place: who[1], leg: f32::from_bits(u(take(4)?)), at: Vec::new() };
            for _ in 0..frames {
                let hips = near(take(6)?);
                let mut turn = [Quat::IDENTITY; LIMBS];
                for q in &mut turn {
                    *q = unpack(u(take(4)?));
                }
                m.at.push(Frame { hips, turn });
            }
            t.men.push(m);
        }
        all.push(t);
    }
    Some(all)
}

/// Those there are beside the scenes.
pub fn load(scenes: &Path) -> Vec<Tape> {
    std::fs::read(scenes.join("plays.bin")).ok().and_then(|b| read(&b)).unwrap_or_default()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_turn_comes_back_as_it_was() {
        let mut r = russet_core::components::Rng::stream(3, "tape");
        for _ in 0..2000 {
            let q = Quat::from_xyzw(r.f32() - 0.5, r.f32() - 0.5, r.f32() - 0.5, r.f32() - 0.5).normalize();
            assert!(q.dot(unpack(pack(q))).abs() > 0.99999);
        }
    }

    /// Those that come with the game: whole, on the field, and nobody's feet far from the ground for long.
    #[test]
    fn the_plays_are_there() {
        let all = load(&Path::new(env!("CARGO_MANIFEST_DIR")).join("scenes"));
        assert!(all.len() >= 8, "{} plays", all.len());
        assert_eq!(read(&write(&all)).map(|x| x.len()), Some(all.len()));
        for t in &all {
            assert!(t.men.len() == 22 && (3.0..14.0).contains(&t.long()), "{} men, {} s", t.men.len(), t.long());
            for side in [0, 1] {
                let mut places: Vec<u8> = t.men.iter().filter(|m| m.team == side).map(|m| m.place).collect();
                places.sort();
                places.dedup();
                assert!(places.len() == 11 && places[10] < 15, "{places:?}");
            }
            assert!(t.men.iter().all(|m| m.at.len() == t.ball.len()));
            // In a unit of another build everybody still stands on the ground.
            let u = crate::unit::shape(&crate::forge::build(crate::forge::Spec::whole(1, 3)), 0.03).unit;
            let (mut low, mut n) = (0.0f32, 0.0f32);
            for k in 0..22 {
                for i in 0..(t.long() * 4.0) as usize {
                    let (b, root) = t.man(k, i as f32 / 4.0, &u);
                    let p = u.places(&b, root, Quat::IDENTITY);
                    let feet = p[11].0.y.min(p[14].0.y);
                    assert!(feet > -0.25 && feet < 1.6, "a foot at {feet}");
                    (low, n) = (low + feet, n + 1.0);
                }
            }
            assert!((0.02..0.30).contains(&(low / n)), "ankles at {} m", low / n);
        }
    }
}
