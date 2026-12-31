//! A player is a range, not a number: twenty-two traits, each with a ceiling and a gap below it, and
//! what is there of it now, which wanders between the two.
//!
//! What it is now is what the body gets to work with (how fast it can go, how hard it can hold)
//! and what the tag beside the player shows. Form moves the gap, never the ceiling.

use russet_core::components::Rng;

pub const COUNT: usize = 22;
/// The first so many wander; how much somebody has in them is rolled ([`crate::wear`]).
pub const WANDERS: usize = 20;
pub type Row = [f32; COUNT];

pub const STRENGTH: usize = 0;
pub const SPEED: usize = 1;
pub const AGILITY: usize = 2;
pub const AWARENESS: usize = 3;
pub const POWER: usize = 4;
pub const ACCURACY: usize = 5;
pub const RELEASE: usize = 6;
pub const HANDS: usize = 7;
pub const BLOCKING: usize = 8;
pub const COVERAGE: usize = 9;
pub const RUSH: usize = 10;
pub const TACKLING: usize = 11;
pub const VISION: usize = 12;
pub const KICK_POWER: usize = 13;
pub const KICK_ACCURACY: usize = 14;
/// How little a knock leaves on them, and how soon it is mended.
pub const TOUGHNESS: usize = 15;
pub const INTELLIGENCE: usize = 16;
/// Throwing under pressure: what a hit or a run takes from a throw, and how soon it is made up for.
pub const TUP: usize = 17;
/// Keeping the ball: how well it sits in hands that have only just got it, and what knocks do to it later.
pub const SECURITY: usize = 18;
/// Running routes: sharp, and without telling whoever covers him where to.
pub const ROUTES: usize = 19;
/// What they have in them to run on: rolled at the start of each play. And to throw with: once in each half.
pub const STAMINA: usize = 20;
pub const ARM_STAMINA: usize = 21;

pub const NAMES: [&str; COUNT] = [
    "STRENGTH", "SPEED", "AGILITY", "AWARENESS", "THROW POWER", "ACCURACY", "RELEASE", "HANDS", "BLOCKING", "COVERAGE", "RUSH", "TACKLING", "VISION", "KICK POWER", "KICK ACCURACY", "TOUGHNESS", "INTELLIGENCE", "TUP", "BALL SECURITY", "ROUTE RUNNING", "STAMINA", "ARM STAMINA",
];

/// The best anyone can be, woman or man.
pub const PEAK: f32 = 99.0;

/// How soon it goes with the years, against the others.
pub fn fades(k: usize) -> f32 {
    match k {
        SPEED | AGILITY | STAMINA => 1.6,
        COVERAGE | RUSH | TOUGHNESS | STRENGTH | ROUTES => 1.2,
        AWARENESS | INTELLIGENCE | VISION | TUP | ACCURACY | HANDS | KICK_ACCURACY => 0.4,
        _ => 0.8,
    }
}

/// What a player's job asks for.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Job {
    Runner,
    Tackler,
    Passer,
    Receiver,
    Cover,
    /// In front of the passer; after him; in the middle; the last one back.
    Blocker,
    Rusher,
    Backer,
    Deep,
    /// Only there to kick.
    Kicker,
}

impl Job {
    /// Which one it is by number.
    pub fn of(k: u32) -> Job {
        use Job::*;
        [Runner, Tackler, Passer, Receiver, Cover, Blocker, Rusher, Backer, Deep, Kicker][k as usize % 10]
    }
    fn asks(self) -> &'static [usize] {
        match self {
            Job::Runner => &[STRENGTH, SPEED, AGILITY, VISION, SECURITY, TOUGHNESS],
            Job::Tackler => &[STRENGTH, TACKLING, SPEED, AWARENESS],
            Job::Passer => &[POWER, ACCURACY, RELEASE, AWARENESS, VISION, INTELLIGENCE, TUP, ARM_STAMINA],
            Job::Receiver => &[SPEED, AGILITY, HANDS, ROUTES, STAMINA],
            Job::Cover => &[SPEED, AGILITY, COVERAGE, HANDS, AWARENESS, INTELLIGENCE, STAMINA],
            Job::Blocker => &[STRENGTH, BLOCKING, TOUGHNESS],
            Job::Rusher => &[STRENGTH, RUSH, TACKLING],
            Job::Backer => &[TACKLING, AWARENESS, COVERAGE],
            Job::Deep => &[SPEED, COVERAGE, AWARENESS, TACKLING, INTELLIGENCE],
            Job::Kicker => &[KICK_POWER, KICK_ACCURACY, TUP],
        }
    }
}

/// A new player: ceilings and gaps. Women and men start from other averages (more agile, stronger)
/// and can become as good as each other at everything.
pub fn draw(rng: &mut Rng, woman: bool, job: Job) -> (Row, Row) {
    draw_for(rng, woman, &[job])
}

/// The same for somebody with several jobs.
pub fn draw_for(rng: &mut Rng, woman: bool, jobs: &[Job]) -> (Row, Row) {
    let (mut top, mut gap) = ([0.0; COUNT], [0.0; COUNT]);
    for k in 0..COUNT {
        // (Two draws: most are near the middle.)
        let u = 0.5 * (rng.f32() + rng.f32());
        let lean = match (k, woman) {
            (AGILITY, true) | (STRENGTH, false) => 4.0,
            (AGILITY, false) | (STRENGTH, true) => -4.0,
            _ => 0.0,
        };
        let job = if jobs.iter().any(|j| j.asks().contains(&k)) { 13.0 } else { 0.0 };
        top[k] = (58.0 + 34.0 * u + lean + job).clamp(30.0, PEAK);
        // Some are steady, some are not.
        let v = rng.f32();
        gap[k] = 6.0 + 30.0 * v * v;
    }
    (top, gap)
}

/// How a trait wanders: `at` is how much of its gap it is down by (0: at its ceiling), `goes` how
/// fast that changes, `to` where it is headed.
pub struct Wander<'a> {
    pub at: &'a mut Row,
    pub goes: &'a mut Row,
    pub to: &'a mut Row,
}

/// How quickly a trait swings, and how soon a swing dies down: loose enough to teeter.
const SWING: f32 = 6.5;
const DAMP: f32 = 0.28;

impl Wander<'_> {
    pub fn step(&mut self, rng: &mut Rng, dt: f32) {
        // Now and then one of them gets somewhere else to go: mostly near the top, sometimes far down.
        if rng.f32() < dt * WANDERS as f32 / 0.9 {
            let k = (rng.next_u64() % WANDERS as u64) as usize;
            let u = rng.f32();
            self.to[k] = u * u;
        }
        for k in 0..WANDERS {
            self.goes[k] += (SWING * SWING * (self.to[k] - self.at[k]) - 2.0 * DAMP * SWING * self.goes[k]) * dt;
            self.at[k] += self.goes[k] * dt;
            if self.at[k] < 0.0 || self.at[k] > 1.15 {
                self.at[k] = self.at[k].clamp(0.0, 1.15);
                self.goes[k] *= -0.4;
            }
        }
    }
}

/// What there is of trait `k` now. `form` is -1 (cold: the gap opens) to 1 (hot: it closes).
pub fn live(top: &Row, gap: &Row, at: &Row, form: f32, k: usize) -> f32 {
    (top[k] - gap[k] * widen(form) * at[k]).clamp(0.0, PEAK)
}

pub fn widen(form: f32) -> f32 {
    if form >= 0.0 { 1.0 - 0.5 * form } else { 1.0 - form }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn women_and_men_start_apart_and_reach_the_same() {
        let mut rng = Rng(7);
        let mut mean = [[0.0f32; 2]; 2];
        let mut best = [[0.0f32; 2]; 2];
        let n = 20000;
        for i in 0..2 * n {
            let g = i % 2;
            let (top, gap) = draw(&mut rng, g == 1, Job::Runner);
            for (j, k) in [STRENGTH, AGILITY].into_iter().enumerate() {
                mean[g][j] += top[k] / n as f32;
                best[g][j] = best[g][j].max(top[k]);
            }
            assert!(top.iter().all(|x| *x <= PEAK) && gap.iter().all(|x| *x >= 6.0 && *x <= 36.0));
        }
        assert!(mean[0][0] > mean[1][0] + 5.0 && mean[1][1] > mean[0][1] + 5.0, "{mean:?}");
        assert_eq!(best, [[PEAK; 2]; 2]);
    }

    #[test]
    fn a_trait_wanders_below_its_ceiling() {
        let mut rng = Rng(3);
        let (top, gap) = draw(&mut rng, false, Job::Passer);
        let (mut at, mut goes, mut to) = ([0.0; COUNT], [0.0; COUNT], [0.0; COUNT]);
        let (mut lo, mut hi) = ([100.0f32; COUNT], [0.0f32; COUNT]);
        for _ in 0..120 * 60 {
            Wander { at: &mut at, goes: &mut goes, to: &mut to }.step(&mut rng, 1.0 / 120.0);
            for k in 0..WANDERS {
                let x = live(&top, &gap, &at, 0.0, k);
                (lo[k], hi[k]) = (lo[k].min(x), hi[k].max(x));
            }
        }
        for k in 0..WANDERS {
            assert!(hi[k] <= top[k] && lo[k] >= top[k] - 1.16 * gap[k] && hi[k] - lo[k] > 0.6 * gap[k], "{} {} {} {}", NAMES[k], lo[k], hi[k], gap[k]);
        }
    }
}
