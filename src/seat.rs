//! Somebody who sits in a cockpit and plays: both hands round the sticks ([`margins::dash`]), which go where the unit is
//! to go, their back and shoulders with it; and whenever there is time, a hand goes to a key, a shoulder is rolled, a neck
//! stretched. The same for whoever is looked at from outside and for whoever one looks out of. Only looks.

use crate::acting;
use glam::Vec3;
use margins::Athlete;
use margins::actor::{Act, EASY, FINGER, SHUT, STEERS};
use margins::crew::{Look, joints};
use margins::dash::{self, NECK};
use std::sync::LazyLock;

const fn v(x: f32, y: f32, z: f32) -> Vec3 {
    Vec3::new(x, y, z)
}

/// How they sit when nothing happens.
const SITS: Act = Act { hip: v(0.0, 0.500, 0.0), pelvis: v(0.0, 0.0, 2.0), chest: v(0.0, 0.0, 0.0), head: v(0.0, 0.0, 0.0), feet: [(v(0.415, 0.100, 0.105), 8.0, 0.0), (v(0.415, 0.100, -0.105), 8.0, 0.0)], ..acting::SIT };

/// Where their feet are, so that their neck is where it belongs. (It is as high for everybody.)
pub static ROOT: LazyLock<Vec3> = LazyLock::new(|| {
    let n = joints(&Look::fresh(1, false, 1, 1), &SITS.pose()).neck;
    v(NECK.x - n.x, NECK.y - n.y, 0.0)
});

/// What they do when there is time for it, and how long each takes (s).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Does {
    Key,
    Switch,
    Shoulders,
    Neck,
    Screens,
    Wrist,
    Back,
    Chin,
}
const ALL: [(Does, f32); 8] = [(Does::Key, 1.5), (Does::Switch, 1.7), (Does::Shoulders, 1.9), (Does::Neck, 2.4), (Does::Screens, 1.8), (Does::Wrist, 2.2), (Does::Back, 3.0), (Does::Chin, 2.6)];

#[derive(Clone, Copy, Debug)]
pub struct Seat {
    clock: f32,
    /// How each stick leans (left, right): ahead, to the right.
    pub sticks: [[f32; 2]; 2],
    /// Their body after the unit's: to the right, ahead; and what still shakes from a blow.
    lean: [f32; 2],
    shaken: f32,
    /// What they do besides, which side, since when; and when the next one comes.
    does: Option<(Does, usize, f32)>,
    next: f32,
    dice: u32,
}
impl Default for Seat {
    fn default() -> Self {
        Seat { clock: 0.0, sticks: [[0.0; 2]; 2], lean: [0.0; 2], shaken: 0.0, does: None, next: 1.5, dice: 0x9e37_79b9 }
    }
}

fn ease(a: f32, b: f32, x: f32) -> f32 {
    let u = ((x - a) / (b - a)).clamp(0.0, 1.0);
    u * u * (3.0 - 2.0 * u)
}

/// Where a unit is to go, as its own sticks say it: ahead and to its right, and whether it does something with its arms.
pub fn steers(a: &Athlete) -> [[f32; 2]; 2] {
    let (push, ahead) = (v(a.drives[0], 0.0, a.drives[1]), v(a.ahead[0], 0.0, a.ahead[1]).normalize_or(Vec3::X));
    let right = v(-ahead.z, 0.0, ahead.x);
    let busy = (a.throws >= 0.0 || a.boom >= 0.0 || a.juke >= 0.0 || a.shove >= 0.0) as u32 as f32;
    let one = |x: f32| x.clamp(-1.0, 1.0);
    [[one(push.dot(ahead) / 9.0), one(push.dot(right) / 7.0)], [one(0.3 * push.dot(ahead) / 9.0 + busy), one(0.6 * push.dot(right) / 7.0)]]
}

impl Seat {
    /// One who doesn't do the same as the next one at the same time.
    pub fn of(who: &str) -> Seat {
        let h = who.bytes().fold(0x811c_9dc5u32, |h, b| (h ^ b as u32).wrapping_mul(0x0100_0193)) | 1;
        Seat { clock: (h % 1000) as f32 * 0.037, dice: h, next: 0.0, ..Default::default() }.soon()
    }
    /// One at a moment of their own, whose sticks are there: for whoever knows both.
    pub fn at(clock: f32, sticks: [[f32; 2]; 2]) -> Seat {
        Seat { clock, sticks, lean: [sticks[0][1], sticks[0][0]], next: f32::MAX, ..Default::default() }
    }
    fn throw(&mut self) -> f32 {
        self.dice ^= self.dice << 13;
        self.dice ^= self.dice >> 17;
        self.dice ^= self.dice << 5;
        (self.dice >> 8) as f32 / (1u32 << 24) as f32
    }
    fn soon(mut self) -> Seat {
        self.next = self.clock + 1.0 + 4.0 * self.throw();
        self
    }

    /// On by `dt`: the sticks go to `to`; `calm`: there is time for something else; `blow`: how hard they are shaken just now.
    pub fn step(&mut self, to: [[f32; 2]; 2], calm: bool, blow: f32, dt: f32) {
        self.clock += dt;
        let near = |x: &mut f32, to: f32, rate: f32| *x += (to - *x) * (1.0 - (-rate * dt).exp());
        for (s, t) in self.sticks.iter_mut().flatten().zip(to.into_iter().flatten()) {
            near(s, t.clamp(-1.0, 1.0), 11.0);
        }
        near(&mut self.lean[0], self.sticks[0][1], 5.0);
        near(&mut self.lean[1], self.sticks[0][0], 4.0);
        self.shaken = self.shaken.max(blow) * (-4.5 * dt).exp();
        if let Some((d, _, from)) = self.does {
            // (Whoever is needed has their hands back at once.)
            let long = ALL.iter().find(|x| x.0 == d).map_or(1.0, |x| x.1);
            if self.clock - from > long || !calm && !matches!(d, Does::Shoulders | Does::Neck | Does::Screens) {
                self.does = None;
                self.next = self.clock + 1.2 + 4.5 * self.throw();
            }
        } else if self.clock > self.next {
            let k = (self.throw() * if calm { 8.0 } else { 1.0 }) as usize;
            // (While they play only what needs no hand.)
            let d = if calm { ALL[k.min(7)].0 } else { [Does::Shoulders, Does::Neck, Does::Screens][(self.throw() * 2.99) as usize] };
            self.does = Some((d, (self.throw() > 0.5) as usize, self.clock));
        }
    }

    /// Which hand is off its stick (0: right), and how far (0 to 1).
    pub fn away(&self) -> [f32; 2] {
        let mut out = [0.0; 2];
        if let Some((d, k, from)) = self.does {
            let t = self.clock - from;
            let long = ALL.iter().find(|x| x.0 == d).map_or(1.0, |x| x.1);
            if matches!(d, Does::Key | Does::Switch | Does::Wrist | Does::Chin) {
                out[k] = ease(0.0, 0.38, t) * ease(long, long - 0.42, t);
            }
        }
        out
    }

    /// Their pose, over [`ROOT`].
    pub fn act(&self) -> Act {
        let (t, sin) = (self.clock, f32::sin);
        let mut a = SITS;
        let [side, on] = self.lean;
        let j = self.shaken.min(1.5);
        let breath = sin(t * 1.7);
        // (Into where it goes, and never quite still.)
        a.pelvis += v(-1.5 * side, 0.0, 0.0);
        a.chest += v(-7.0 * side + 0.6 * sin(t * 0.61) + 5.0 * j * sin(t * 23.0), -4.0 * side + 0.9 * sin(t * 0.43), -5.0 * on + 1.1 * breath - 4.0 * j);
        a.head += v(5.0 * side + 0.8 * sin(t * 0.73) + 6.0 * j * sin(t * 27.0), 2.0 * sin(t * 0.47) + 1.2 * sin(t * 1.13), 3.0 * on + 0.8 * sin(t * 1.5) - 5.0 * j);
        a.hip.y += 0.0015 * breath;
        for (i, foot) in a.feet.iter_mut().enumerate() {
            // (A pedal under each: one tips, then the other.)
            foot.2 = 7.0 * (sin(t * (1.9 + 0.7 * i as f32) + 2.0 * i as f32) * sin(t * 0.37 + i as f32)).max(0.0);
        }
        let away = self.away();
        for i in 0..2 {
            let (s, k) = if i == 0 { (1.0, 1) } else { (-1.0, 0) };
            let (g, q) = dash::grip(k, self.sticks[k]);
            // (Wrists give a little, elbows go in and out.)
            let mut h = dash::held(g - *ROOT, q, s, 0.05 * sin(t * 0.9 + i as f32) + 0.10 * self.sticks[k][1] * s);
            h[1] += v(0.0, 0.25 * sin(t * 0.8 + 1.7 * i as f32), 0.12 * s * sin(t * 0.55));
            a.hands[i] = h;
            a.grip[i] = STEERS;
            let u = away[i];
            if u <= 0.0 {
                continue;
            }
            let Some((d, _, from)) = self.does else { continue };
            let t = t - from;
            // (Where the hand goes: wrist, elbow, fingers, back; over the feet.)
            let r = |p: Vec3| p - *ROOT;
            let tap = |a: f32| ease(a, a + 0.10, t) * ease(a + 0.24, a + 0.12, t);
            let (to, grip) = match d {
                Does::Key => ([r(v(0.200 + 0.035 * (tap(0.45) + tap(0.80)), -0.205, 0.235 * s)), v(-0.4, -1.0, 0.8 * s), v(0.92, -0.38, -0.06 * s), v(0.36, 0.92, 0.15 * s)], FINGER),
                Does::Switch => ([r(v(0.215 + 0.02 * tap(0.55), -0.150 - 0.030 * ease(0.6, 0.9, t), 0.075 * s)), v(-0.4, -1.0, 0.8 * s), v(0.93, -0.30, -0.20 * s), v(0.28, 0.93, 0.20 * s)], FINGER),
                Does::Wrist => ([r(v(0.150, -0.200 + 0.018 * sin(t * 9.0), (0.215 + 0.016 * (t * 9.0).cos()) * s)), v(-0.4, -1.0, 0.8 * s), v(0.80, 0.42 + 0.35 * sin(t * 9.0), 0.35 * s * (t * 9.0).cos()), v(-0.35, 0.90, 0.25 * s)], if (t * 2.6).fract() < 0.5 { SHUT } else { EASY }),
                _ => ([r(v(0.105, -0.140 + 0.004 * sin(t * 3.0), 0.050 * s)), v(-0.1, -1.0, 0.7 * s), v(-0.25, 0.80, -0.35 * s), v(0.90, 0.15, 0.25 * s)], SHUT),
            };
            for (h, to) in a.hands[i].iter_mut().zip(to) {
                *h = h.lerp(to, u);
            }
            a.grip[i] = if u > 0.45 { grip } else if u > 0.06 { EASY } else { STEERS };
        }
        if let Some((d, k, from)) = self.does {
            let t = t - from;
            let long = ALL.iter().find(|x| x.0 == d).map_or(1.0, |x| x.1);
            let u = ease(0.0, 0.4, t) * ease(long, long - 0.4, t);
            let s = if k == 0 { 1.0 } else { -1.0 };
            let w = t / long;
            match d {
                Does::Key => (a.head, a.chest) = (a.head + v(0.0, -9.0 * s, -13.0) * u, a.chest + v(0.0, 5.0 * s, -4.0) * u),
                Does::Switch => (a.head, a.chest) = (a.head + v(0.0, -4.0 * s, -8.0) * u, a.chest + v(0.0, 7.0 * s, -5.0) * u),
                Does::Shoulders => a.chest += v(5.0 * sin(w * 12.6) * s, 5.0 * (w * 12.6).cos() * s, 5.0 * sin(w * 12.6)) * u,
                Does::Neck => a.head += v(15.0 * sin(w * 6.28) * s, 6.0 * s, -7.0 * (w * 6.28).cos()) * u,
                Does::Screens => a.head += v(0.0, -17.0 * s * sin(w * 4.0), -13.0) * u,
                Does::Wrist => a.head += v(0.0, -8.0 * s, -12.0) * u,
                Does::Back => (a.chest, a.head) = (a.chest + v(0.0, 0.0, 9.0) * u, a.head + v(3.0 * s, 0.0, 9.0) * u),
                Does::Chin => (a.chest, a.head) = (a.chest + v(0.0, 0.0, -7.0) * u, a.head + v(4.0 * s, 0.0, -3.0) * u),
            }
        }
        a
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use margins::actor::Actor;
    use margins::crew::Suit;
    use margins::dash::THICK;

    /// Both sticks are in the hands of whoever sits there, whichever way they lean: the grip's middle line has the hand all
    /// round it, near by, and hardly any of the hand is inside the stick. And a hand that is off comes back.
    #[test]
    fn hands_hold_the_sticks() {
        for (seed, woman, build) in [(3, false, 0), (4, true, 1), (5, false, 2)] {
            let k = Actor::new(&Look::fresh(seed, woman, build, 2), &Suit([[200; 3]; 3]));
            let mut out = k.points().to_vec();
            let mut s = Seat::of("somebody");
            let mut worst: (f32, f32) = (0.0, 9.0);
            for (a, r) in [(0.0f32, 0.0f32), (1.0, 0.0), (-1.0, 0.0), (0.0, 1.0), (0.0, -1.0), (1.0, 1.0), (-1.0, -1.0)] {
                (0..60).for_each(|_| s.step([[a, r]; 2], false, 0.0, 1.0 / 60.0));
                let act = s.act();
                k.bend(&act, &mut out);
                for (i, side) in [(0usize, 1usize), (1, 0)] {
                    let (g, q) = dash::grip(side, s.sticks[side]);
                    let [from, n] = k.hand(i, act.grip[i]);
                    // (Each corner of the hand, seen from the stick: along it, and round it.)
                    let at: Vec<Vec3> = k.idx[from as usize..(from + n) as usize].iter().map(|j| q.inverse() * (Vec3::from(out[*j as usize].pos) + *ROOT - g)).filter(|p| p.y.abs() < 0.050).collect();
                    let off: Vec<f32> = at.iter().map(|p| p.x.hypot(p.z)).collect();
                    let within = off.iter().filter(|d| **d < THICK - 0.006).count() as f32 / off.len() as f32;
                    let mut round = [9.0f32; 12];
                    for (p, d) in at.iter().zip(&off) {
                        let w = ((p.z.atan2(p.x) / std::f32::consts::TAU + 0.5) * 12.0) as usize % 12;
                        round[w] = round[w].min(*d);
                    }
                    let near = round.iter().filter(|d| **d < THICK + 0.018).count();
                    worst = (worst.0.max(within), worst.1.min(near as f32));
                }
            }
            println!("{seed}: {:.3} of a hand inside, {} of 12 ways held", worst.0, worst.1);
            assert!(worst.0 < 0.03 && worst.1 >= 8.0, "{worst:?}");
        }
    }

    /// Whoever has time does something every few seconds, never two things, and nothing jumps.
    #[test]
    fn nobody_sits_still() {
        let mut s = Seat::of("kites_72");
        let (mut kinds, mut was, mut most) = (Vec::new(), s.act(), 0.0f32);
        for _ in 0..60 * 90 {
            s.step([[0.0; 2]; 2], true, 0.0, 1.0 / 60.0);
            if let Some(d) = s.does && !kinds.contains(&d.0) {
                kinds.push(d.0);
            }
            let a = s.act();
            most = most.max((0..2).map(|i| a.hands[i][0].distance(was.hands[i][0])).fold(0.0, f32::max)).max(a.head.distance(was.head) * 0.01);
            was = a;
        }
        assert!(kinds.len() >= 6 && most < 0.03, "{kinds:?} {most}");
    }
}
