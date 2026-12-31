//! What there is to hear: feet on the turf, metal on metal, bodies that fall and slide, the air of the stadium, the hum of
//! rooms, and buttons. All of it is recordings, which lie with the engine (sounds/margins); without them it is quiet.

use crate::steps::{Made, Step};
use russet_audio::mixer::{Bus, Cmd, Place, RATE};
use russet_audio::voice::Make;
use russet_audio::scape::Batch;
use russet_audio::{Listener, wav};
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering::Relaxed};

const STEPS: Option<&[u8]> = include!(concat!(env!("OUT_DIR"), "/steps.rs"));
const OUTDOORS: Option<&[u8]> = include!(concat!(env!("OUT_DIR"), "/outdoors.rs"));
const HITS: Option<&[u8]> = include!(concat!(env!("OUT_DIR"), "/hits.rs"));
const SLIDES: Option<&[u8]> = include!(concat!(env!("OUT_DIR"), "/slides.rs"));
const CLICK: Option<&[u8]> = include!(concat!(env!("OUT_DIR"), "/click.rs"));
const ROOM: Option<&[u8]> = include!(concat!(env!("OUT_DIR"), "/room.rs"));

/// So long is each step of the recording, one after the other; and each blow, and each slide (s).
const EACH: f32 = 0.20;
const BLOW: f32 = 0.62;
const SLIDE: f32 = 1.0;
/// The same step, heavier and lighter: how fast it is played.
const PITCHES: [f32; 5] = [0.78, 0.87, 0.96, 1.06, 1.17];
/// A blow: from two heavy ones at full speed to an arm that touches another.
const BLOWS: [f32; 7] = [0.62, 0.74, 0.88, 1.06, 1.35, 1.70, 2.15];
const SLIPS: [f32; 3] = [0.86, 0.97, 1.09];
/// What the air of the stadium is called by, and the hum of a room.
const AIR: u64 = 1;
const HUM: u64 = 2;
/// How loud that is.
const INSIDE: f32 = 0.20;
/// How loud steps are, and from how far off there is nothing left of them (m).
const TREADS: f32 = 0.50;
const REACH: f32 = 38.0;

/// Something on a page has been pressed.
static PRESSED: AtomicBool = AtomicBool::new(false);
pub fn click() {
    PRESSED.store(true, Relaxed);
}
/// How loud it is on the field, and under the stands.
const OUTSIDE: f32 = 0.33;
const UNDER: f32 = 0.10;

/// Where whoever listens is.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Where {
    Field,
    /// Under the stands, where people sit in their cockpits.
    Bay,
    /// In a garage, or any other room.
    Room,
    /// While it loads, and in the menu: nowhere.
    Nowhere,
}

pub struct Sounds {
    /// Each step in every pitch, lowest first.
    steps: Vec<[Arc<Vec<f32>>; PITCHES.len()]>,
    /// Each blow and each slide the same way, and the button.
    hits: Vec<[Arc<Vec<f32>>; BLOWS.len()]>,
    slides: Vec<[Arc<Vec<f32>>; SLIPS.len()]>,
    button: Arc<Vec<f32>>,
    outdoors: Arc<Vec<[f32; 2]>>,
    room: Arc<Vec<[f32; 2]>>,
    /// Which step came last, and what the next is picked with.
    last: [usize; 3],
    dice: u32,
    /// How loud the air is just now, and the hum.
    air: f32,
    hum: f32,
    /// How far this has come (samples).
    at: f64,
    queue: Vec<Cmd>,
    /// How loud the air and the steps are to be, as whoever plays likes it (1: as it is meant).
    pub air_by: f32,
    pub steps_by: f32,
    pub hits_by: f32,
    pub room_by: f32,
    pub clicks_by: f32,
}

impl Sounds {
    pub fn new() -> Sounds {
        let read = |b: Option<&[u8]>| b.and_then(|b| wav::parse(b).ok());
        fn cut<const N: usize>(all: Option<(Vec<[f32; 2]>, u32)>, each: f32, pitches: [f32; N]) -> Vec<[Arc<Vec<f32>>; N]> {
            all.map_or(Vec::new(), |(all, rate)| {
                let one: Vec<f32> = all.iter().map(|x| 0.5 * (x[0] + x[1])).collect();
                one.chunks_exact((each * rate as f32) as usize).map(|c| pitches.map(|p| Arc::new(wav::resample(c, (rate as f32 * p) as u32)))).collect()
            })
        }
        let both = |all: Option<(Vec<[f32; 2]>, u32)>| {
            Arc::new(all.map_or(Vec::new(), |(all, rate)| {
                let side = |k: usize| wav::resample(&all.iter().map(|x| x[k]).collect::<Vec<_>>(), rate);
                side(0).into_iter().zip(side(1)).map(|(l, r)| [l, r]).collect()
            }))
        };
        let button = read(CLICK).map_or(Vec::new(), |(all, rate)| wav::resample(&all.iter().map(|x| x[0]).collect::<Vec<_>>(), rate));
        Sounds {
            steps: cut(read(STEPS), EACH, PITCHES), hits: cut(read(HITS), BLOW, BLOWS), slides: cut(read(SLIDES), SLIDE, SLIPS), button: Arc::new(button), outdoors: both(read(OUTDOORS)), room: both(read(ROOM)),
            last: [0; 3], dice: 0x2545_F491, air: 0.0, hum: 0.0, at: 0.0, queue: Vec::new(), air_by: 1.0, steps_by: 1.0, hits_by: 1.0, room_by: 1.0, clicks_by: 1.0,
        }
    }

    fn roll(&mut self) -> u32 {
        self.dice ^= self.dice << 13;
        self.dice ^= self.dice >> 17;
        self.dice ^= self.dice << 5;
        self.dice
    }

    /// Shoes on turf, and all else that makes a sound out there, each from where it came down; heavier ones lower.
    pub fn steps(&mut self, all: &[Step]) {
        // (When a pile comes down, the loudest of it: more only adds up to a noise.)
        let mut blows: Vec<&Step> = all.iter().filter(|s| s.made == Made::Hit).collect();
        blows.sort_by(|a, b| b.hard.total_cmp(&a.hard));
        blows.truncate(4);
        for s in all.iter().filter(|s| s.made != Made::Hit).chain(blows) {
            let by = if s.made == Made::Step { self.steps_by } else { self.hits_by };
            let n = match s.made { Made::Hit => self.hits.len(), Made::Slide => self.slides.len(), _ => self.steps.len() };
            if n == 0 || s.hard < 0.06 || by <= 0.0 {
                continue;
            }
            let of = match s.made { Made::Hit => 1, Made::Slide => 2, _ => 0 };
            // (Never the same twice in a row.)
            self.last[of] = (self.last[of] + 1 + self.roll() as usize % (n - 1).max(1)) % n;
            let (own, some) = (self.last[of], (self.roll() % 100) as f32 * 0.014 - 0.7);
            let of = |at: f32, n: usize| (at + some).clamp(0.0, n as f32 - 1.0).round() as usize;
            let low = (125.0 - s.heavy) / 14.0;
            // How loud, from how near all of it, and from how far off nothing.
            let (samples, gain, near, far) = match s.made {
                Made::Step => (&self.steps[own][of(low, PITCHES.len())], TREADS * (0.18 + 0.82 * s.hard), 1.9, REACH),
                // (A body is the same turf, only more of it.)
                Made::Fall => (&self.steps[own][of(0.3 * low, PITCHES.len())], 0.25 + 0.75 * s.hard, 2.4, 42.0),
                Made::Catch => (&self.steps[own][of(2.6, PITCHES.len())], 0.75, 2.4, 42.0),
                // Hard: low, and all of it. A touch: high and thin.
                Made::Hit => (&self.hits[own][of(4.9 * (1.0 - s.hard).powf(0.7) + 0.35 * low, BLOWS.len())], 0.035 + 0.62 * s.hard * s.hard.sqrt(), 2.6, 60.0),
                Made::Slide => (&self.slides[own][of(0.3 * low, SLIPS.len())], 0.75 * s.hard, 2.2, 42.0),
            };
            let place = Some(Place { pos: s.at, near, far, wide: 0.55, ..Default::default() });
            self.queue.push(Cmd::Play { key: 0, bus: if s.made == Made::Hit { Bus::Hits } else { Bus::Scene }, make: Make::Clip { samples: samples.clone(), looped: false }, gain: gain * by, p: 0.0, q: 0.0, place });
        }
    }

    /// What is to be heard by somebody there, `dt` seconds after the last time (None: nothing, and it stays so).
    pub fn hear(&mut self, at: Where, ears: Listener, dt: f32) -> Option<Batch> {
        let want = match at {
            Where::Field => OUTSIDE * self.air_by,
            Where::Bay => UNDER * self.air_by,
            Where::Room | Where::Nowhere => 0.0,
        };
        let hums = if matches!(at, Where::Bay | Where::Room) { INSIDE * self.room_by } else { 0.0 };
        if PRESSED.swap(false, Relaxed) && !self.button.is_empty() && self.clicks_by > 0.0 {
            self.queue.push(Cmd::Play { key: 0, bus: Bus::Machines, make: Make::Clip { samples: self.button.clone(), looped: false }, gain: 0.40 * self.clicks_by, p: 0.0, q: 0.0, place: None });
        }
        let quiet = self.air == 0.0 && want == 0.0 && self.hum == 0.0 && hums == 0.0;
        self.air += (want - self.air).clamp(-0.3 * dt, 0.21 * dt);
        self.hum += (hums - self.hum).clamp(-0.25 * dt, 0.15 * dt);
        let from = self.at as u64;
        self.at += dt as f64 * RATE as f64;
        let mut cmds = vec![(from, Cmd::Listen(ears))];
        cmds.extend(self.queue.drain(..).map(|c| (from, c)));
        if quiet && cmds.len() == 1 {
            return None;
        }
        for (key, samples, gain) in [(AIR, &self.outdoors, self.air), (HUM, &self.room, self.hum)] {
            if !samples.is_empty() && gain > 0.0 {
                // (The mixer goes on with one it has already.)
                cmds.push((from, Cmd::Play { key, bus: Bus::Scene, make: Make::Both { samples: samples.clone(), looped: true }, gain, p: 0.0, q: 0.0, place: None }));
            } else {
                cmds.push((from, Cmd::Stop { key }));
            }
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
        for (c, long) in s.hits.iter().flatten().map(|c| (c, BLOW)).chain(s.slides.iter().flatten().map(|c| (c, SLIDE))) {
            let top = c.iter().fold(0.0f32, |m, x| m.max(x.abs()));
            assert!((0.25..=0.95).contains(&top) && c.last().unwrap().abs() < 0.01 && c[0].abs() < 0.01 && c.len() as f32 <= 1.7 * long * RATE as f32, "{top}");
        }
        assert!(s.hits.len() == 6 && s.slides.len() >= 12 && !s.button.is_empty());
        let mut long = |heavy: f32| {
            let all: Vec<Step> = (0..200).map(|_| Step { made: Made::Step, at: Vec3::ZERO, hard: 0.5, heavy }).collect();
            s.steps(&all);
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
        assert_eq!(s.hum, INSIDE);
        (0..40).for_each(|_| { s.hear(Where::Room, ears(), 0.1); });
        assert_eq!((s.air, s.hum), (0.0, INSIDE), "a garage hums, and nothing of outside comes in");
        let n = (0..40).filter(|_| s.hear(Where::Nowhere, ears(), 0.1).is_some()).count();
        assert!((3..12).contains(&n), "it stops: {n}");
        // Round and round without a jump.
        for o in [&s.outdoors, &s.room].into_iter().filter(|o| !o.is_empty()) {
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
                let all: Vec<Step> = (0..each).filter(|k| (f as usize + 7 * k) % 10 == 0).map(|k| Step { made: Made::Step, at: Vec3::new(3.0 + k as f32, 0.0, k as f32 - 9.0), hard: 0.75, heavy: 100.0 }).collect();
                s.steps(&all);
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

    /// The harder, the louder and the lower; a pile stays within bounds; and nothing is louder than a hard hit.
    #[test]
    fn hits_go_by_how_hard_they_are() {
        let mut s = Sounds::new();
        if s.hits.is_empty() {
            return;
        }
        (s.air_by, s.air) = (0.0, 0.0);
        let mut heard = |made: Made, hard: f32, n: usize| {
            let mut mixer = russet_audio::Mixer::new(russet_audio::Out::Headphones);
            let all: Vec<Step> = (0..n).map(|k| Step { made, at: Vec3::new(5.0, 1.0, k as f32 * 0.3 - 1.0), hard, heavy: 105.0 }).collect();
            s.steps(&all);
            s.hear(Where::Field, ears(), 0.01).unwrap().cmds.into_iter().for_each(|(_, c)| mixer.push(0, c));
            let mut out = vec![[0.0f32; 2]; 36000];
            mixer.fill(&mut out);
            let top = out.iter().flatten().fold(0.0f32, |m, x| m.max(x.abs()));
            // (How often it goes through zero: how high it is.)
            let high = out.windows(2).filter(|w| w[0][0] * w[1][0] < 0.0).count();
            (out.iter().flatten().map(|x| (*x as f64).powi(2)).sum::<f64>().sqrt(), top, high)
        };
        let all: Vec<_> = [(Made::Hit, 0.1, 1), (Made::Hit, 0.5, 1), (Made::Hit, 1.0, 1), (Made::Hit, 1.0, 12), (Made::Step, 0.7, 1), (Made::Fall, 0.8, 1), (Made::Slide, 1.0, 1), (Made::Catch, 0.8, 1)].map(|(m, h, n)| (m, h, n, heard(m, h, n))).into();
        all.iter().for_each(|x| eprintln!("{x:?}"));
        let of = |k: usize| all[k].3;
        assert!(of(2).0 > 1.6 * of(1).0 && of(1).0 > 2.0 * of(0).0 && of(3).1 < 1.0, "harder is louder, and a pile isn't too much");
        assert!((4..8).all(|k| of(k).0 < of(2).0), "a hard hit is the loudest there is");
    }

    /// A foot to the right is louder on the right, one behind the camera on the other side, and far ones are faint.
    #[test]
    fn a_step_comes_from_the_foot() {
        let mut s = Sounds::new();
        if s.steps.is_empty() {
            return;
        }
        (s.air_by, s.air) = (0.0, 0.0);
        let mut heard = |at: Vec3| {
            let mut mixer = russet_audio::Mixer::new(russet_audio::Out::Headphones);
            s.steps(&[Step { made: Made::Step, at, hard: 0.8, heavy: 100.0 }]);
            mixer.push(0, Cmd::Listen(ears()));
            s.hear(Where::Field, ears(), 0.01).unwrap().cmds.into_iter().for_each(|(_, c)| mixer.push(0, c));
            let mut out = vec![[0.0f32; 2]; 14400];
            mixer.fill(&mut out);
            [0, 1].map(|k| out.iter().map(|x| (x[k] as f64).powi(2)).sum::<f64>().sqrt())
        };
        // (They look along x: their right is +z.)
        let (right, left, far) = (heard(Vec3::new(3.0, 0.0, 6.0)), heard(Vec3::new(3.0, 0.0, -6.0)), heard(Vec3::new(14.0, 0.0, 28.0)));
        eprintln!("to the right {right:?}, to the left {left:?}, far off {far:?}");
        assert!(right[1] > 2.0 * right[0] && left[0] > 2.0 * left[1]);
        assert!(far[1] < 0.3 * right[1] && far[1] > 0.0);
    }
}
