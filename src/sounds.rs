//! What there is to hear: feet on the turf, and the air of the stadium. Both are recordings, which lie with the engine
//! (sounds/margins); without them it is quiet.

use crate::steps::Step;
use margins::Id;
use russet_audio::mixer::{Bus, Cmd, Place, RATE};
use russet_audio::voice::Make;
use russet_audio::scape::Batch;
use russet_audio::{Listener, wav};
use std::sync::Arc;

const STEPS: Option<&[u8]> = include!(concat!(env!("OUT_DIR"), "/steps.rs"));
const OUTDOORS: Option<&[u8]> = include!(concat!(env!("OUT_DIR"), "/outdoors.rs"));

/// So long is each step of the recording, one after the other (s).
const EACH: f32 = 0.20;
/// The same step, heavier and lighter: how fast it is played.
const PITCHES: [f32; 5] = [0.78, 0.87, 0.96, 1.06, 1.17];
/// What the air of the stadium is called by.
const AIR: u64 = 1;
/// How loud it is on the field, and under the stands.
const OUTSIDE: f32 = 0.55;
const UNDER: f32 = 0.16;

/// Where whoever listens is.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Where {
    Field,
    Bay,
    /// In a menu: nowhere.
    Nowhere,
}

pub struct Sounds {
    /// Each step in every pitch, lowest first.
    steps: Vec<[Arc<Vec<f32>>; PITCHES.len()]>,
    outdoors: Arc<Vec<[f32; 2]>>,
    /// Which step came last, and what the next is picked with.
    last: usize,
    dice: u32,
    /// How loud the air is just now.
    air: f32,
    /// How far this has come (samples).
    at: f64,
    queue: Vec<Cmd>,
}

impl Sounds {
    pub fn new() -> Sounds {
        let read = |b: Option<&[u8]>| b.and_then(|b| wav::parse(b).ok());
        let steps = read(STEPS).map_or(Vec::new(), |(all, rate)| {
            let one: Vec<f32> = all.iter().map(|x| 0.5 * (x[0] + x[1])).collect();
            one.chunks_exact((EACH * rate as f32) as usize).map(|c| PITCHES.map(|p| Arc::new(wav::resample(c, (rate as f32 * p) as u32)))).collect()
        });
        let outdoors = read(OUTDOORS).map_or(Vec::new(), |(all, rate)| {
            let side = |k: usize| wav::resample(&all.iter().map(|x| x[k]).collect::<Vec<_>>(), rate);
            side(0).into_iter().zip(side(1)).map(|(l, r)| [l, r]).collect()
        });
        Sounds { steps, outdoors: Arc::new(outdoors), last: 0, dice: 0x2545_F491, air: 0.0, at: 0.0, queue: Vec::new() }
    }

    fn roll(&mut self) -> u32 {
        self.dice ^= self.dice << 13;
        self.dice ^= self.dice >> 17;
        self.dice ^= self.dice << 5;
        self.dice
    }

    /// Shoes on turf: one's own close by, the others from where they are; heavier ones lower.
    pub fn steps(&mut self, steps: &[Step], me: Id) {
        for s in steps {
            if self.steps.is_empty() || s.hard < 0.06 {
                continue;
            }
            // (Never the same twice in a row.)
            let n = self.steps.len();
            self.last = (self.last + 1 + self.roll() as usize % (n - 1).max(1)) % n;
            let low = ((125.0 - s.heavy) / 14.0 + (self.roll() % 100) as f32 * 0.014 - 0.7).clamp(0.0, PITCHES.len() as f32 - 1.0).round();
            let samples = self.steps[self.last][low as usize].clone();
            let (gain, place) = if s.who == me { (0.42, None) } else { (0.62, Some(Place { pos: s.at, near: 2.2, far: 34.0, ..Default::default() })) };
            self.queue.push(Cmd::Play { key: 0, bus: Bus::Scene, make: Make::Clip { samples, looped: false }, gain: gain * (0.18 + 0.82 * s.hard), p: 0.0, q: 0.0, place });
        }
    }

    /// What is to be heard by somebody there, `dt` seconds after the last time (None: nothing, and it stays so).
    pub fn hear(&mut self, at: Where, ears: Listener, dt: f32) -> Option<Batch> {
        let want = match at {
            Where::Field => OUTSIDE,
            Where::Bay => UNDER,
            Where::Nowhere => 0.0,
        };
        let quiet = self.air == 0.0 && want == 0.0;
        self.air += (want - self.air).clamp(-0.5 * dt, 0.35 * dt);
        let from = self.at as u64;
        self.at += dt as f64 * RATE as f64;
        let mut cmds = vec![(from, Cmd::Listen(ears))];
        cmds.extend(self.queue.drain(..).map(|c| (from, c)));
        if quiet && cmds.len() == 1 {
            return None;
        }
        if !self.outdoors.is_empty() {
            // (The mixer goes on with one it has already.)
            cmds.push((from, Cmd::Play { key: AIR, bus: Bus::Scene, make: Make::Both { samples: self.outdoors.clone(), looped: true }, gain: self.air, p: 0.0, q: 0.0, place: None }));
        }
        if self.air == 0.0 {
            cmds.push((from, Cmd::Stop { key: AIR }));
        }
        Some(Batch { from, to: self.at as u64, cmds })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use glam::Vec3;

    fn ears() -> Listener {
        Listener::looking(Vec3::new(0.0, 2.0, 0.0), Vec3::X)
    }

    #[test]
    fn steps_differ_and_end_in_silence() {
        let mut s = Sounds::new();
        if s.steps.is_empty() {
            // (Somebody has the game without its recordings.)
            return;
        }
        assert!(s.steps.len() >= 6);
        for c in s.steps.iter().flatten() {
            let top = c.iter().fold(0.0f32, |m, x| m.max(x.abs()));
            assert!((0.25..=0.95).contains(&top) && c.last().unwrap().abs() < 0.01 && c[0].abs() < 0.01, "{top}");
        }
        // Whoever is heavier sounds lower: the same step takes longer.
        let mut long = |heavy: f32| {
            let all: Vec<Step> = (0..200).map(|_| Step { who: [1, 0], at: Vec3::ZERO, hard: 0.5, heavy }).collect();
            s.steps(&all, [2, 0]);
            let b = s.hear(Where::Field, ears(), 0.01).unwrap();
            let n: Vec<(usize, *const f32)> = b.cmds.iter().filter_map(|c| if let Cmd::Play { key: 0, make: Make::Clip { samples, .. }, .. } = &c.1 { Some((samples.len(), samples.as_ptr())) } else { None }).collect();
            assert!(n.len() == 200 && n.windows(2).all(|w| w[0].1 != w[1].1), "never the same twice in a row");
            n.iter().map(|x| x.0).sum::<usize>()
        };
        assert!(long(140.0) > long(80.0) * 11 / 10);
    }

    #[test]
    fn the_air_comes_and_goes_softly() {
        let mut s = Sounds::new();
        assert!(s.hear(Where::Nowhere, ears(), 0.1).is_none(), "a menu is quiet");
        let mut last = 0.0;
        for _ in 0..40 {
            s.hear(Where::Field, ears(), 0.1).unwrap();
            assert!(s.air >= last && s.air - last < 0.05);
            last = s.air;
        }
        assert_eq!(s.air, OUTSIDE);
        (0..40).for_each(|_| { s.hear(Where::Bay, ears(), 0.1); });
        assert_eq!(s.air, UNDER);
        let n = (0..40).filter(|_| s.hear(Where::Nowhere, ears(), 0.1).is_some()).count();
        assert!((3..12).contains(&n), "it stops: {n}");
        // Round and round without a jump.
        let o = &s.outdoors;
        if !o.is_empty() {
            let usual = o.windows(2).map(|w| (w[1][0] - w[0][0]).abs()).fold(0.0f32, f32::max);
            assert!((o[0][0] - o[o.len() - 1][0]).abs() <= usual);
        }
    }

    #[test]
    fn a_run_is_heard_over_the_air_and_nothing_is_cut_off() {
        let mut s = Sounds::new();
        if s.steps.is_empty() {
            return;
        }
        let mut mixer = russet_audio::Mixer::new(russet_audio::Out::Headphones);
        // So loud on the whole, and at most, with so many steps in each sixtieth of a second.
        let mut plays = |each: usize| {
            let (mut sum, mut top, mut block) = (0.0f64, 0.0f32, [[0.0f32; 2]; 800]);
            for f in 0..240u32 {
                let all: Vec<Step> = (0..each).filter(|k| (f as usize + 7 * k) % 10 == 0).map(|k| Step { who: [k as u32, 0], at: Vec3::new(3.0 + k as f32, 0.0, k as f32 - 9.0), hard: 0.75, heavy: 100.0 }).collect();
                s.steps(&all, [0, 0]);
                let b = s.hear(Where::Field, ears(), 1.0 / 60.0).unwrap();
                b.cmds.into_iter().for_each(|(at, c)| mixer.push(at, c));
                mixer.fill(&mut block);
                if f > 120 {
                    sum += block.iter().flatten().map(|x| (*x as f64).powi(2)).sum::<f64>() / 1600.0 / 119.0;
                    top = block.iter().flatten().fold(top, |m, x| m.max(x.abs()));
                }
            }
            (sum.sqrt() as f32, top)
        };
        let (air, alone, all) = (plays(0), plays(1), plays(22));
        eprintln!("the air {air:?}, one runs {alone:?}, all run {all:?}");
        assert!(air.0 > 0.005 && alone.1 > 1.4 * air.1 && all.0 > alone.0 && all.1 < 1.0);
    }
}
