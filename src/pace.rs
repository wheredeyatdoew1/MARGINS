//! How time goes by between two plays: as good as not at all, the way a broadcast is cut down, or all of it.

use crate::play::{LIVE, MATCH, Man, OVER, Play, SET};
use crate::seven::{self, Place, YARD};
use crate::UP;
use crate::traits::Job;
use glam::Vec3;

/// The next play comes at once, and the clock only takes what is seen.
pub const FAST: u32 = 0;
/// Between two plays the clock runs ahead, until it has taken about what it takes in a stadium.
pub const BROADCAST: u32 = 1;
/// Forty seconds from one play to the next, or twenty-five, and all of them pass.
pub const FULL: u32 = 2;
pub const NAMES: [&str; 3] = ["FAST", "BROADCAST", "FULL"];

/// What goes with the five minutes there are in a quarter if nothing is said (minutes).
const FITS: [f32; 3] = [1.0, 1.6, 3.0];

/// How long a quarter should be with this clock, where it is `minutes` with the fast one.
pub fn fits(pace: u32, minutes: u32) -> u32 {
    ((minutes as f32 * FITS[pace.min(2) as usize]).round() as u32).clamp(1, 15)
}

/// A second of the play clock, as it is kept: in 480ths, next to which clock it is.
const TICKS: f32 = 480.0;
/// So much is on the play clock after a play, and when the clock stood.
const LONG: [f32; 3] = [0.0, 25.0, 40.0];
const SHORT: f32 = 25.0;
/// From here on a broadcast's clock runs like any other.
const CUT: f32 = 10.0;
/// So long before the snap they come out of the huddle (s).
const BREAKS: f32 = 9.0;

impl Play {
    /// Which clock it is played with.
    pub fn pace(&self) -> u32 {
        self.wound & 3
    }
    /// What is left on the play clock (s).
    pub fn waits(&self) -> f32 {
        (self.wound >> 2) as f32 / TICKS
    }
    pub fn winds(&mut self, pace: u32, s: f32) {
        self.wound = pace.min(2) | ((s.max(0.0) * TICKS + 0.5) as u32) << 2;
    }
}

/// Who has it next, or just now.
fn holds(p: &Play) -> usize {
    (if p.phase == OVER { p.then_club } else { p.club }).min(1) as usize
}

/// Whether a person decides how fast it goes.
fn own(p: &Play) -> bool {
    p.auto == 0 && holds(p) as u32 == p.mine
}

/// Whoever has it needs time: behind near the end, or on their way before the half.
pub fn hurries(p: &Play) -> bool {
    let k = holds(p);
    let behind = p.score[1 - k] as f32 - p.score[k] as f32;
    let u = p.left / seven::long(p);
    let spot = if p.phase == OVER { p.then_spot } else { p.line };
    !own(p) && (p.quarter == 4 && behind > 0.0 && u < (0.14 + 0.014 * behind).min(0.45) || p.quarter == 2 && u < 0.13 && spot > -25.0 * YARD)
}

/// Whoever has it wants it over.
fn lingers(p: &Play) -> bool {
    let k = holds(p);
    !own(p) && p.quarter == 4 && p.score[k] > p.score[1 - k] && p.left < 0.45 * seven::long(p)
}

/// Near the end of a half the clock stands for everybody who gets out of bounds.
pub fn late(p: &Play) -> bool {
    let u = p.left / seven::long(p);
    p.quarter == 2 && u < 0.134 || p.quarter >= 4 && u < 0.334
}

/// It is snapped once the play clock is down to this (s).
pub fn snaps(p: &Play) -> f32 {
    if p.pace() == FAST || p.pace() == BROADCAST && !lingers(p) || hurries(p) {
        f32::MAX
    } else if lingers(p) {
        2.0
    } else if p.kick != 0 || p.tries != 0 {
        16.0
    } else {
        // (Some like to take their time. Always the same for the same play.)
        3.5 + (p.seed ^ p.count.wrapping_mul(0x9e37_79b9)).wrapping_mul(0x85eb_ca6b).rotate_left(9) as f32 / u32::MAX as f32 * 9.0
    }
}

/// It has just been blown dead, and what comes next is settled.
pub fn whistle(p: &mut Play) {
    let pace = p.pace();
    if pace != FAST {
        p.winds(pace, if p.runs != 0 { LONG[pace as usize] } else { SHORT });
    }
}

/// How fast both clocks go just now.
fn rate(p: &Play) -> f32 {
    if p.pace() != BROADCAST || p.phase == LIVE || p.runs == 0 || p.phase == OVER && p.clock < 1.0 || hurries(p) {
        return 1.0;
    }
    match (lingers(p), p.waits()) {
        (true, w) if w > 3.0 => 5.0,
        (false, w) if w > CUT => 3.0,
        _ => 1.0,
    }
}

/// Whether everything waits for somebody who picks a play.
pub fn stands(p: &Play) -> bool {
    p.picks != 0 && p.drill == MATCH && p.phase == SET && p.pace() != FULL
}

/// Both clocks, for a step.
pub fn step(p: &mut Play, dt: f32) {
    if stands(p) {
        if p.pace() == BROADCAST {
            p.winds(BROADCAST, p.waits().max(CUT));
        }
        return;
    }
    let much = dt * rate(p);
    if seven::ticks(p) {
        p.left = (p.left - much).max(0.0);
    }
    if p.pace() != FAST && p.phase != LIVE {
        p.winds(p.pace(), p.waits() - much);
    }
}

/// `s` seconds go by that nobody sees.
pub fn passes(p: &mut Play, s: f32) {
    if p.pace() == FAST || p.phase == LIVE || p.over != 0 {
        return;
    }
    if seven::ticks(p) {
        p.left = (p.left - s).max(0.0);
    }
    p.winds(p.pace(), p.waits() - s);
}

/// Whoever watches wants the next one now: what would have gone by does.
pub fn skips(p: &mut Play) {
    if p.pace() != FAST && !own(p) && matches!(p.phase, SET | OVER) {
        let to = if p.pace() == BROADCAST { CUT } else { snaps(p).min(14.0) + if p.phase == OVER { 4.0 } else { 0.0 } };
        if !hurries(p) {
            passes(p, (p.waits() - to).max(0.0));
        }
    }
}

/// How long everybody is seen after a play.
pub fn after(p: &Play) -> f32 {
    match (p.pace(), hurries(p)) {
        (FAST, _) => 4.6,
        (BROADCAST, true) => 3.4,
        (BROADCAST, false) => 6.2,
        (_, true) => 5.0,
        _ => 10.0,
    }
}

/// Whether they still stand together and talk about it.
pub fn huddles(p: &Play) -> bool {
    p.pace() == FULL && p.phase == SET && p.kick == 0 && p.eleven != 0 && !own(p) && !hurries(p) && p.waits() > snaps(p) + BREAKS
}

/// Where each of them stands in the huddle (round it, 0: towards the line): whoever goes first in front, the passer behind them all.
fn ring(l: &Place, all: &[Place]) -> f32 {
    if l.slot == 0 {
        return 180.0;
    }
    let front = l.job == Job::Blocker;
    let before = all.iter().filter(|x| x.team == l.team && x.slot != 0 && (x.job == Job::Blocker) == front && x.slot != l.slot && (x.at.z, x.slot) < (l.at.z, l.slot)).count();
    if front { [-56.0, -28.0, 0.0, 28.0, 56.0][before.min(4)] } else { [-88.0, -119.0, 149.0, 119.0, 88.0, -149.0][before.min(5)] }
}

/// Whether `m` still waits for the others to get to the line: whoever the ball goes to first comes once the line in front of
/// them is there, and waits for nobody else.
pub fn lingers_behind(men: &[Man], m: &Man, p: &Play) -> bool {
    let off = |m: &Man| (Vec3::new(m.a.post[0], 0.0, m.a.post[1]) - Vec3::new(m.com.x, 0.0, m.com.z)).length();
    on(p) && p.eleven != 0 && p.phase == SET && p.kick == 0 && m.a.team == 0 && m.a.slot == p.taker && p.waits() > 4.0 && men.iter().any(|x| x.a.team == 0 && x.a.job == Job::Blocker as u32 && x.a.mode == UP && off(x) > 0.7)
}

/// Where somebody comes from who belongs at `l`, one of `all`.
pub fn from(p: &Play, l: &Place, all: &[Place]) -> Vec3 {
    if p.pace() == FAST || p.eleven == 0 || p.kick != 0 {
        return l.at;
    }
    let (x, z) = (l.at.x - p.line, l.at.z);
    let quick = p.pace() == BROADCAST || hurries(p);
    let (x, z) = if l.team == 0 {
        if quick {
            (x - 2.4, z * 0.86)
        } else {
            let (sn, cs) = libm::sincosf(ring(l, all).to_radians());
            (-7.0 + 2.0 * cs, 2.0 * sn)
        }
    } else if quick {
        (x + 1.8, z * 0.90)
    } else {
        (x * 0.8 + 3.2, z * 0.55)
    };
    Vec3::new((p.line + x).clamp(-seven::END + 1.0, seven::END - 1.5), l.at.y, z)
}

/// Whether anything of this counts here.
pub fn on(p: &Play) -> bool {
    p.drill == MATCH && p.pace() != FAST
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::play::{INCOMPLETE, OUT, TACKLED};
    use crate::seven::QUARTER;

    /// The home club has just been stopped after a run, or went out, or dropped it.
    fn after(pace: u32, result: u32, change: impl Fn(&mut Play)) -> Play {
        let mut p = Play { drill: MATCH, eleven: 1, auto: 1, matches: 1, quarter: 1, left: 200.0, long: QUARTER, down: 1, first: 9.144, phase: OVER, result, count: 7, seed: 3, ..Default::default() };
        p.winds(pace, 0.0);
        change(&mut p);
        seven::whistle(&mut p, 3.0);
        whistle(&mut p);
        p
    }

    /// So much of the clock is gone after `s` seconds.
    fn gone(mut p: Play, s: f32) -> f32 {
        let from = p.left;
        for _ in 0..(s * 120.0) as u32 {
            p.clock += 1.0 / 120.0;
            step(&mut p, 1.0 / 120.0);
        }
        from - p.left
    }

    #[test]
    fn each_clock_takes_what_it_says() {
        let of = |pace, s| gone(after(pace, TACKLED, |_| ()), s);
        assert!((of(FAST, 6.0) - 6.0).abs() < 0.1);
        assert!((14.0..18.0).contains(&of(BROADCAST, 7.0)), "{}", of(BROADCAST, 7.0));
        assert!((of(FULL, 20.0) - 20.0).abs() < 0.1);
        // Nothing runs after a ball that nobody caught; and after somebody went out only with the fast one it stands.
        assert_eq!([FAST, BROADCAST, FULL].map(|k| after(k, INCOMPLETE, |_| ()).runs), [0; 3]);
        assert_eq!([FAST, BROADCAST, FULL].map(|k| after(k, OUT, |_| ()).runs), [0, 1, 1]);
        assert_eq!(after(FULL, OUT, |p| (p.quarter, p.left) = (4, 60.0)).runs, 0, "near the end it stands");
        assert_eq!(after(FULL, TACKLED, |_| ()).waits(), 40.0);
        assert_eq!(after(FULL, INCOMPLETE, |_| ()).waits(), 25.0);
    }

    #[test]
    fn whoever_is_behind_hurries_and_whoever_leads_does_not() {
        let late = |score: [u32; 2]| after(BROADCAST, TACKLED, |p| (p.quarter, p.left, p.score) = (4, 40.0, score));
        let (behind, ahead) = (late([0, 7]), late([7, 0]));
        assert!(hurries(&behind) && !hurries(&ahead));
        assert!(gone(behind, 5.0) < 5.1 && gone(ahead, 5.0) > 15.0);
        assert!(super::after(&behind) < super::after(&ahead) && snaps(&ahead) < 3.0);
    }

    #[test]
    fn what_is_skipped_goes_by_all_the_same() {
        for (pace, least) in [(FAST, 0.0), (BROADCAST, 14.9), (FULL, 20.0)] {
            let mut p = after(pace, TACKLED, |_| ());
            let was = p.left;
            skips(&mut p);
            let gone = was - p.left;
            assert!(gone >= least && gone < least + 16.0, "{pace}: {gone}");
            // (Whoever has the ball themselves and calls the next one at once is in a hurry.)
            let mut own = after(pace, TACKLED, |p| (p.auto, p.mine) = (0, 0));
            let was = own.left;
            skips(&mut own);
            assert_eq!(own.left, was);
        }
    }

    /// Whoever looks through the plays has the time for it, but for the full clock.
    #[test]
    fn it_waits_for_whoever_picks() {
        for pace in [FAST, BROADCAST, FULL] {
            let mut p = after(pace, TACKLED, |p| (p.auto, p.mine) = (0, 0));
            (p.phase, p.picks) = (SET, 1);
            p.winds(pace, 4.0);
            let took = gone(p, 3.0);
            assert_eq!(took == 0.0, pace != FULL, "{pace}: {took}");
            step(&mut p, 0.01);
            assert!(pace == FAST || (p.waits() >= CUT) == (pace == BROADCAST));
        }
    }

    #[test]
    fn quarters_fit_the_clock() {
        assert_eq!([FAST, BROADCAST, FULL].map(|k| fits(k, 5)), [5, 8, 15]);
        assert_eq!([fits(FULL, 8), fits(FAST, 1)], [15, 1]);
    }
}
