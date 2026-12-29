//! Sounds of glass for the interface and for what hands do. Each is worked out once, when the game
//! starts: a struck pane rings in a few notes that don't quite fit together; menus click and slam.

use margins::play::{self, CATCHES, GRABS, Play, SHED, SWATS, THROWS, TORN, TOUCHES};
use crate::steps::Step;
use margins::{Athlete, Id, kicks, seven, traits};
use russet_audio::RATE;
use russet_audio::mixer::{Bus, Cmd, Place};
use russet_audio::voice::Make;
use russet_ecs::{Entity, World};
use std::f32::consts::TAU;
use std::sync::Arc;

pub type Clip = Arc<Vec<f32>>;

/// How a pane of glass rings: how high each note is, how loud, and how long (s).
const GLASS: [(f32, f32, f32); 5] = [(1.0, 1.0, 0.75), (2.32, 0.46, 0.42), (4.25, 0.26, 0.22), (6.63, 0.14, 0.12), (9.38, 0.07, 0.06)];
/// Notes that go with each other whatever comes after what (steps of a twelfth).
const FIVE: [i32; 5] = [0, 2, 4, 7, 9];

fn note(n: i32) -> f32 {
    let step = FIVE[n.rem_euclid(5) as usize] + 12 * n.div_euclid(5);
    587.33 * 2f32.powf(step as f32 / 12.0)
}

/// Struck panes: (note, when, how loud), `long` seconds in all. `slide` bends them over their length.
fn panes(hits: &[(f32, f32, f32)], long: f32, slide: f32) -> Clip {
    let rate = RATE as f32;
    let mut out = vec![0.0f32; (long * rate) as usize];
    for &(hz, at, loud) in hits {
        let first = (at * rate) as usize;
        let mut phase = [0.0f32; GLASS.len()];
        for (i, o) in out.iter_mut().enumerate().skip(first) {
            let t = (i - first) as f32 / rate;
            let bend = 1.0 + slide * (t / long);
            // (No click: it comes up in two thousandths of a second.)
            let up = (t / 0.002).min(1.0);
            for (k, g) in GLASS.iter().enumerate() {
                let f = hz * g.0 * bend;
                if f < 15000.0 {
                    phase[k] = (phase[k] + f / rate).fract();
                    *o += loud * up * g.1 * (-t / g.2).exp() * (phase[k] * TAU).sin();
                }
            }
        }
    }
    finish(out)
}

/// A breath of air or a dull knock: noise through a filter that goes from one pitch to another.
fn breath(from: f32, to: f32, long: f32, rise: f32) -> Clip {
    let rate = RATE as f32;
    let (mut low, mut band, mut s) = (0.0f32, 0.0f32, 0x9E37u32);
    let n = (long * rate) as usize;
    let out = (0..n).map(|i| {
        let u = i as f32 / n as f32;
        s = s.wrapping_mul(1664525).wrapping_add(1013904223);
        let white = (s >> 16) as f32 / 32768.0 - 1.0;
        let f = 2.0 * (std::f32::consts::PI * (from + (to - from) * u) / rate).sin();
        low += f * band;
        band += f * (white - low - 0.5 * band);
        band * (u / rise).min(1.0) * (1.0 - u) * (1.0 - u)
    });
    finish(out.collect())
}

/// Short tones with hard edges, one after the other: (how high, from when on, how long), and a knock under the first.
fn beeps(all: &[(f32, f32, f32)], thud: f32, long: f32) -> Clip {
    let rate = RATE as f32;
    let mut s = 0x51EDu32;
    let out = (0..(long * rate) as usize).map(|i| {
        let t = i as f32 / rate;
        s = s.wrapping_mul(1664525).wrapping_add(1013904223);
        let white = (s >> 16) as f32 / 32768.0 - 1.0;
        let tone: f32 = all.iter().filter(|b| (b.1..b.1 + b.2).contains(&t)).map(|b| {
            // (Square, with its corners taken off.)
            let u = (t - b.1) / b.2;
            ((t * b.0 * TAU).sin() * 4.0).clamp(-1.0, 1.0) * 0.35 * (1.0 - u) * (u * 12.0).min(1.0)
        }).sum();
        // (The knock falls from twice as high in a twentieth of a second.)
        let low = (TAU * (52.0 * t + 2.6 * (1.0 - (-t * 26.0).exp()))).sin() * (-t * 17.0).exp();
        tone + thud * (low + 0.28 * white * (-t * 70.0).exp())
    });
    finish(out.collect())
}

/// As loud as the others, and silent at its end.
fn finish(mut v: Vec<f32>) -> Clip {
    let top = v.iter().fold(1e-6f32, |m, x| m.max(x.abs()));
    let (n, tail) = (v.len(), RATE as usize / 100);
    for (i, x) in v.iter_mut().enumerate() {
        *x *= 0.7 / top * ((n - i) as f32 / tail as f32).min(1.0);
    }
    Arc::new(v)
}

pub struct Chime {
    traits: Vec<Clip>,
    knock: Clip,
    shed: Clip,
    torn: Clip,
    touch: Clip,
    catch_: Clip,
    whoosh: Clip,
    snap: Clip,
    good: Clip,
    flat: Clip,
    /// Of the menus: something else is chosen, a screen comes, it goes.
    pub blip: Clip,
    pub slam: Clip,
    pub back: Clip,
    step: Clip,
    // What it was a frame ago.
    tally: [u32; play::COUNTS],
    struck: u32,
    phase: u32,
    shows: Option<u32>,
    /// Seconds since a trait last rang.
    since: f32,
}

impl Chime {
    pub fn new() -> Chime {
        Chime {
            traits: (0..traits::COUNT as i32).map(|k| panes(&[(note(k % 10), 0.0, 1.0)], 0.8, 0.0)).collect(),
            knock: breath(420.0, 90.0, 0.16, 0.02),
            shed: panes(&[(note(2), 0.0, 0.7), (note(5), 0.05, 0.8), (note(8), 0.10, 1.0)], 0.9, 0.06),
            torn: panes(&[(note(4), 0.0, 1.0), (note(3), 0.04, 0.6)], 0.5, -0.05),
            touch: breath(900.0, 240.0, 0.07, 0.03),
            catch_: panes(&[(note(5), 0.0, 0.8), (note(8), 0.09, 1.0)], 1.0, 0.0),
            whoosh: breath(350.0, 1900.0, 0.34, 0.35),
            snap: panes(&[(note(-5), 0.0, 1.0), (note(0), 0.03, 0.6)], 0.5, 0.0),
            good: panes(&[(note(0), 0.0, 0.8), (note(2), 0.07, 0.8), (note(5), 0.14, 0.9), (note(7), 0.21, 1.0)], 1.6, 0.0),
            flat: panes(&[(note(0), 0.0, 1.0), (note(-3), 0.12, 0.9)], 1.2, 0.0),
            blip: beeps(&[(1760.0, 0.0, 0.028), (2640.0, 0.030, 0.022)], 0.0, 0.07),
            slam: beeps(&[(880.0, 0.0, 0.030), (1320.0, 0.066, 0.026), (2640.0, 0.132, 0.040)], 1.0, 0.34),
            back: beeps(&[(1760.0, 0.0, 0.030), (1174.0, 0.040, 0.040)], 0.45, 0.20),
            step: breath(260.0, 70.0, 0.10, 0.02),
            tally: [0; play::COUNTS],
            struck: 0,
            phase: play::FRESH,
            shows: None,
            since: 1.0,
        }
    }

    pub fn ring(clip: &Clip, gain: f32) -> Cmd {
        Cmd::Play { key: 0, bus: Bus::Scene, make: Make::Clip { samples: clip.clone(), looped: false }, gain, p: 0.0, q: 0.0, place: None }
    }

    /// Shoes on turf: their own close by, the others from where they are.
    pub fn steps(&self, steps: &[Step], me: Id) -> Vec<Cmd> {
        steps
            .iter()
            .map(|s| {
                let (gain, place) = if s.who == me { (0.30, None) } else { (0.34, Some(Place { pos: s.at, near: 1.5, far: 22.0, ..Default::default() })) };
                Cmd::Play { key: 0, bus: Bus::Scene, make: Make::Clip { samples: self.step.clone(), looped: false }, gain: gain * (0.35 + 0.65 * s.hard), p: 0.0, q: 0.0, place }
            })
            .collect()
    }

    /// What rings for what happened since the last frame.
    pub fn hear(&mut self, w: &World, p: &Play, dt: f32) -> Vec<Cmd> {
        let mut out = Vec::new();
        let more = |k: usize| p.tally[k] > self.tally[k];
        for (k, clip, gain) in [
            (GRABS, &self.knock, 0.55),
            (SHED, &self.shed, 0.42),
            (TORN, &self.torn, 0.22),
            (TOUCHES, &self.touch, 0.40),
            (CATCHES, &self.catch_, 0.45),
            (THROWS, &self.whoosh, 0.38),
            (SWATS, &self.touch, 0.50),
        ] {
            if more(k) {
                out.push(Chime::ring(clip, gain));
            }
        }
        self.tally = p.tally;
        // A foot at the ball: harder the more of the leg is in it.
        if p.struck != 0 && self.struck == 0 {
            out.push(Chime::ring(&self.slam, 0.30 + 0.25 * p.load.min(1.0)));
            out.push(Chime::ring(&self.knock, 0.45));
        }
        self.struck = p.struck;
        if p.phase != self.phase {
            match p.phase {
                play::LIVE => out.push(Chime::ring(&self.snap, 0.30)),
                play::OVER => {
                    let me = w.get::<Athlete>(Entity { index: p.human[0], generation: p.human[1] });
                    // (Well for one side is ill for the other.)
                    let theirs = matches!(p.result, play::AWAY_CLEAN | seven::TOUCHDOWN | kicks::GOOD | kicks::KEPT) || p.result == play::TACKLED && p.gain > 4.5;
                    let good = me.is_some_and(|a| (a.team == 0) == theirs);
                    out.push(Chime::ring(if good { &self.good } else { &self.flat }, 0.36));
                }
                _ => {}
            }
            self.phase = p.phase;
        }
        // The floating tag turns to another trait.
        self.since += dt;
        let me = w.get::<Athlete>(Entity { index: p.human[0], generation: p.human[1] });
        let now = me.filter(|a| p.phase == play::LIVE && a.effort[a.shows as usize % traits::COUNT] > 0.30).map(|a| a.shows);
        if now != self.shows && self.since > 0.35 {
            if let Some(k) = now {
                out.push(Chime::ring(&self.traits[k as usize % traits::COUNT], 0.16));
                self.since = 0.0;
            }
            self.shows = now;
        }
        out
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_sound_is_heard_and_ends_in_silence() {
        let c = Chime::new();
        for v in c.traits.iter().chain([&c.knock, &c.shed, &c.torn, &c.touch, &c.catch_, &c.whoosh, &c.snap, &c.good, &c.flat, &c.blip, &c.slam, &c.back, &c.step]) {
            let top = v.iter().fold(0.0f32, |m, x| m.max(x.abs()));
            assert!((0.3..=0.71).contains(&top) && v.iter().all(|x| x.is_finite()), "{top}");
            assert!(v.last().unwrap().abs() < 0.01);
        }
    }
}
