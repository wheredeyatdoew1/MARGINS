//! What a match leaves on a robot. Every knock wears at the part of the body it lands on; a worn part takes from the
//! traits that need it; between two plays it mends a little, or gets worse. What is worn all through breaks, and stays
//! broken until the match is over: an arm or a leg only hangs there, and a head is the end of the match for whoever it
//! belongs to. And everybody gets tired: how much there is to spend is rolled at the start of each play, and what an arm
//! has for throwing once in each half.
//!
//! How things stand between two plays is in the [`Shop`]; on the field it is on the [`Athlete`].

use crate::body::{self, CHEST, HEAD, PELVIS};
use crate::cast::Cast;
use crate::league::SHEET;
use crate::play::Play;
use crate::traits::*;
use crate::{Athlete, NOBODY};
use bytemuck::{Pod, Zeroable};
use glam::Vec3;
use russet_core::anim::Battered;
use russet_core::components::Rng;
use russet_core::doll::DollShape;
use russet_core::fx::Fx;
use russet_core::grunge::Part;
use russet_core::muscle::Body;
use russet_ecs::{Entity, World};
use serde::{Deserialize, Serialize};

/// The parts of a body that wear by themselves.
pub const ZONES: usize = 6;
pub const SKULL: usize = 0;
pub const TRUNK: usize = 1;
pub const fn an_arm(side: usize) -> usize {
    2 + side
}
pub const fn a_leg(side: usize) -> usize {
    4 + side
}
pub const NAMES: [&str; ZONES] = ["HEAD", "BODY", "R ARM", "L ARM", "R LEG", "L LEG"];
/// And in a sentence.
pub const SAID: [&str; ZONES] = ["head", "body", "right arm", "left arm", "right leg", "left leg"];

/// Which one a limb belongs to.
pub fn zone(limb: usize) -> usize {
    match limb {
        HEAD => SKULL,
        PELVIS | CHEST => TRUNK,
        k => (k - 3) / 6 + if (k - 3) % 6 < 3 { 2 } else { 4 },
    }
}

/// From here on it takes anything away; and from here on it is bad.
pub const SLIGHT: f32 = 0.12;
pub const HIGH: f32 = 0.42;
pub const SEVERE: f32 = 0.72;

/// What each part takes from which traits when it is worn right through (points; broken it takes half as much again).
const TAKES: [&[(usize, f32)]; ZONES] = {
    const RIGHT: &[(usize, f32)] = &[(POWER, 20.0), (ACCURACY, 20.0), (RELEASE, 12.0), (HANDS, 11.0), (SECURITY, 10.0), (TACKLING, 11.0), (BLOCKING, 9.0), (RUSH, 9.0), (STRENGTH, 6.0)];
    const LEFT: &[(usize, f32)] = &[(ACCURACY, 5.0), (HANDS, 11.0), (SECURITY, 10.0), (TACKLING, 11.0), (BLOCKING, 9.0), (RUSH, 9.0), (STRENGTH, 6.0)];
    const LEG: &[(usize, f32)] = &[(SPEED, 17.0), (AGILITY, 19.0), (ROUTES, 10.0), (COVERAGE, 8.0), (RUSH, 6.0), (STRENGTH, 6.0), (KICK_POWER, 14.0), (KICK_ACCURACY, 14.0)];
    [
        &[(AWARENESS, 22.0), (VISION, 20.0), (INTELLIGENCE, 16.0), (TUP, 16.0), (COVERAGE, 10.0), (ACCURACY, 6.0)],
        &[(STRENGTH, 18.0), (BLOCKING, 12.0), (RUSH, 12.0), (TACKLING, 8.0), (AGILITY, 8.0), (SPEED, 5.0), (STAMINA, 16.0), (POWER, 6.0)],
        RIGHT,
        LEFT,
        LEG,
        LEG,
    ]
};

/// What somebody who has nothing left has less of (points).
const TIRED: [(usize, f32); 12] = [(SPEED, 17.0), (AGILITY, 17.0), (STRENGTH, 12.0), (BLOCKING, 12.0), (RUSH, 14.0), (TACKLING, 12.0), (COVERAGE, 6.0), (ROUTES, 10.0), (SECURITY, 9.0), (HANDS, 7.0), (AWARENESS, 5.0), (POWER, 4.0)];
/// More than this is as good as fresh.
const FRESH: f32 = 0.72;
/// And an arm that has thrown all it can.
const SPENT: [(usize, f32); 2] = [(POWER, 30.0), (ACCURACY, 24.0)];

/// How much of what it can take a part takes at `worn`.
fn bites(worn: f32) -> f32 {
    if worn >= 1.0 { 1.5 } else { ((worn - SLIGHT) / (1.0 - SLIGHT)).max(0.0) }
}

/// How tired somebody is (0: not at all, 1: done).
pub fn tired(wind: f32) -> f32 {
    ((FRESH - wind) / FRESH).clamp(0.0, 1.0)
}

/// What part `z` of somebody takes from each trait now.
pub fn costs(worn: &[f32; ZONES], z: usize) -> impl Iterator<Item = (usize, f32)> {
    let much = bites(worn[z]);
    TAKES[z].iter().map(move |(k, x)| (*k, x * much))
}

/// What there is of every trait, after all that.
pub fn left(a: &Athlete, live: &mut Row) {
    for z in 0..ZONES {
        if a.worn[z] > SLIGHT {
            for (k, x) in costs(&a.worn, z) {
                live[k] -= x;
            }
        }
    }
    let t = tired(a.wind);
    if t > 0.0 {
        TIRED.iter().for_each(|(k, x)| live[*k] -= x * t);
    }
    SPENT.iter().for_each(|(k, x)| live[*k] -= x * (1.0 - a.arm));
    live.iter_mut().for_each(|x| *x = x.max(8.0));
}

pub fn broken(a: &Athlete, z: usize) -> bool {
    a.worn[z] >= 1.0
}

/// The leg it still has, if the other one is gone.
pub fn hops(a: &Athlete) -> Option<usize> {
    match [broken(a, a_leg(0)), broken(a, a_leg(1))] {
        [true, false] => Some(1),
        [false, true] => Some(0),
        _ => None,
    }
}

/// Whether limb `k` only hangs there.
pub fn hangs(a: &Athlete, k: usize) -> bool {
    a.fits > FITS || k >= 3 && broken(a, zone(k))
}

/// Nobody can go on without a head, or on no leg at all.
pub fn done_for(worn: &[f32; ZONES]) -> bool {
    worn[SKULL] >= 1.0 || worn[a_leg(0)] >= 1.0 && worn[a_leg(1)] >= 1.0
}

/// How battered each bone of a figure looks: its limbs as worn as they are, and fingers like the hand they are on.
pub fn battered(part: &Part, s: &DollShape, worn: &[f32; ZONES]) -> Battered {
    let mut out = Battered::default();
    let all = out.much.as_flattened_mut();
    for (i, b) in part.bones.iter().enumerate().take(all.len() - 1) {
        // (Every bone comes after the one it hangs on.)
        let own = s.limbs.iter().position(|l| l.bone == i).map(|k| worn[zone(k)]);
        all[i + 1] = own.unwrap_or_else(|| b.parent.map_or(0.0, |p| all[p as usize + 1]));
    }
    out
}

/// Sparks that fly from somebody without anything touching them: now and then where a part is bad, in bursts where one
/// is broken, and all the time from a head that goes. (Looks only.)
pub fn glows(a: &Athlete, s: &DollShape, b: &[Body], fx: &mut Fx, rng: &mut Rng, dt: f32) {
    for z in 0..ZONES {
        let w = a.worn[z];
        if w < HIGH {
            continue;
        }
        let fits = z == SKULL && a.fits >= 0.0;
        // (Broken ones come in bursts.)
        let burst = body::wave(a.clock * 1.7 + a.slot as f32 * 0.37 + z as f32 * 0.21) > 0.55;
        let often = if fits { if a.fits < FITS { 26.0 } else { 1.2 } } else if w >= 1.0 { if burst { 14.0 } else { 0.0 } } else { 4.0 * (w - HIGH) };
        if rng.f32() < often * dt {
            // From where it hangs on.
            let k = match z {
                SKULL => HEAD,
                TRUNK => CHEST,
                z => [body::arm(z & 1), body::fore(z & 1), body::thigh(z & 1), body::shin(z & 1)][(z - 2) / 2 * 2 + (rng.f32() < 0.6) as usize],
            };
            let at = body::point(s, b, k, s.limbs[k].at);
            let out = Vec3::new(rng.range(-1.0, 1.0), rng.range(0.0, 1.0), rng.range(-1.0, 1.0));
            let n = if fits { 7 } else if w >= 1.0 { 6 } else { 3 };
            fx.spark(at + out * 0.06, b[k].v.lin + out * 1.6, n, if fits { BLUE } else { GOLD }, 0.0);
        }
    }
}
pub const GOLD: Vec3 = Vec3::new(1.0, 0.72, 0.28);
const BLUE: Vec3 = Vec3::new(0.45, 0.85, 1.0);

/// How long a broken head throws the rest of them about before it all goes dark (s).
pub const FITS: f32 = 2.4;

/// The hardest a knock may be and still do nothing (m/s), and what one of 10 m/s does to somebody of middling toughness.
const HARMLESS: f32 = 3.4;
const HARM: f32 = 0.023;
/// How much of that gets to each part: legs and arms are always in the way and made for it, a head isn't.
const GETS: [f32; ZONES] = [1.7, 0.85, 0.55, 0.55, 0.24, 0.24];

/// A knock on part `z`: `fast` it came (m/s), and how heavy what it came from is against one's own weight. How much
/// of it is new (the rest was part of the one before) counts. True if it broke.
pub fn knock(a: &mut Athlete, z: usize, fast: f32, heavy: f32, rng: &mut Rng) -> bool {
    let hard = ((fast - HARMLESS) / (10.0 - HARMLESS)).max(0.0) * heavy;
    let new = (hard - a.zaps[z]).max(0.0);
    if new <= 0.0 || broken(a, z) {
        return false;
    }
    a.zaps[z] = hard.min(2.0);
    let tough = a.live[TOUGHNESS] / 99.0;
    // (Mostly it is about what it looked like. Now and then it is far worse.)
    let luck = rng.f32();
    let luck = 0.35 + 1.1 * luck + if luck > 0.98 { 8.0 } else { 0.0 };
    let harm = HARM * GETS[z] * new * new.sqrt() * luck * (2.0 - 1.45 * tough) * (1.0 + 0.8 * a.worn[z]);
    a.worn[z] += harm;
    // (What was sound a moment ago doesn't come off at once.)
    if a.worn[z] >= 1.0 && a.worn[z] - harm < 0.40 {
        a.worn[z] = 0.96;
    }
    a.worn[z] = a.worn[z].min(1.0);
    broken(a, z)
}

/// A step of it: what running and wrestling cost, and sparks that go out. `works`: 0 (stands about) to 1 (flat out).
pub fn spend(a: &mut Athlete, works: f32, live: bool, dt: f32) {
    if live {
        let has = 0.35 + 0.65 * a.live[STAMINA] / 99.0;
        a.wind = (a.wind - dt * (0.004 + 0.085 * works * works) / has).max(0.0);
    } else {
        a.wind = (a.wind + 0.010 * dt).min(1.0);
    }
    a.zaps.iter_mut().for_each(|z| *z = (*z - 2.6 * dt).max(0.0));
    if a.fits >= 0.0 {
        a.fits += dt;
    }
}

/// A throw: harder and longer ones cost the arm more, and a worn one pays twice.
pub fn threw(a: &mut Athlete, zip: f32, far: f32) {
    let has = 1.55 - 1.15 * a.live[ARM_STAMINA] / 99.0;
    a.threw += 1;
    a.arm = (a.arm - (0.012 + 0.012 * zip + 0.014 * (far / 40.0).min(1.5)) * has * (1.0 + 0.8 * a.worn[an_arm(a.side.min(1) as usize)])).max(0.0);
}

/// How many robots a club can have: everybody who is dressed ([`SHEET`]).
pub const MOST: usize = 36;
/// How many places there are to fill: eleven who attack, eleven who defend, and those who are only there for some plays.
pub const PLACES: usize = 26;
/// Where the places begin of those who defend, and those of the others.
pub const HOLDS: usize = 11;
pub const LEADS: usize = 22;
pub const KICKS: usize = 23;
pub const PUNTS: usize = 24;
pub const SAM: usize = 25;

/// Two rows of more than serde has a list for (nothing but text needs it: tools, tapes and the log).
pub mod long {
    use serde::{Deserialize, Deserializer, Serialize, Serializer, de::Error};

    pub fn serialize<S: Serializer, T: Serialize, const N: usize>(x: &[[T; N]; 2], s: S) -> Result<S::Ok, S::Error> {
        [&x[0][..], &x[1][..]].serialize(s)
    }
    pub fn deserialize<'d, D: Deserializer<'d>, T: Deserialize<'d>, const N: usize>(d: D) -> Result<[[T; N]; 2], D::Error> {
        let [a, b] = <[Vec<T>; 2]>::deserialize(d)?;
        let own = |v: Vec<T>| <[T; N]>::try_from(v).map_err(|v| D::Error::invalid_length(v.len(), &"as many as are dressed"));
        Ok([own(a)?, own(b)?])
    }
}

/// Whom two clubs have with them: so many play on each side, and either everybody has one place ([`SHEET`]), or there are
/// only so many that all of them attack and defend, with `bench` more to sit there.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Size {
    pub places: usize,
    pub bench: usize,
    pub full: bool,
}

impl Size {
    /// By how many robots the smaller club has on the field.
    pub fn of(eleven: bool, has: usize) -> Size {
        let places = if eleven { 11 } else { 7 };
        Size { places, bench: has.saturating_sub(places).min(4), full: has >= MOST }
    }
    /// Everybody there is, by number.
    pub fn all(self) -> impl Iterator<Item = usize> {
        (0..if self.full { MOST } else { self.places }).chain(if self.full { 0..0 } else { 11..11 + self.bench })
    }
    /// The places that are filled at some time.
    pub fn places(self) -> impl Iterator<Item = usize> {
        let n = self.places;
        (0..PLACES).filter(move |p| if self.full { p % 11 < n && *p < LEADS || matches!(*p, KICKS | PUNTS) || *p >= LEADS && n == 11 } else { *p < n })
    }
    /// The place somebody has who is asked for as `which` ([`crate::seven::Place::which`]).
    pub fn place(self, which: usize) -> usize {
        match which {
            _ if self.full => which % PLACES,
            // (Whoever defends attacks as well; the passer kicks.)
            LEADS => 4,
            SAM => 4,
            KICKS | PUNTS => 3,
            _ => which % 11,
        }
    }
}

/// How everybody of both clubs is, between two plays.
#[derive(Debug, Clone, Copy, PartialEq, Pod, Zeroable, Serialize, Deserialize)]
#[repr(C)]
#[serde(default)]
pub struct Shop {
    /// Which match it is of, and which half of it.
    pub of: u32,
    pub half: u32,
    #[serde(with = "crate::wear::long")]
    pub worn: [[[f32; ZONES]; MOST]; 2],
    /// What they have left to run on, and to throw with; and how good that arm is this half.
    #[serde(with = "crate::wear::long")]
    pub wind: [[f32; MOST]; 2],
    #[serde(with = "crate::wear::long")]
    pub arm: [[f32; MOST]; 2],
    #[serde(with = "crate::wear::long")]
    pub roll: [[f32; MOST]; 2],
    #[serde(with = "crate::wear::long")]
    pub throws: [[u32; MOST]; 2],
    /// Who fills each place, by their number in the club.
    pub fills: [[u32; PLACES]; 2],
    /// Who was out there for the last play, a bit for each.
    pub on: [[u32; 2]; 2],
    /// Who went out in the last break, and for whom (number + 1; 0: nobody), and for how many plays there was no change.
    pub news: [[u32; 2]; 2],
    /// Which part of whom broke last: club + 1, number, part.
    pub broke: [u32; 3],
}

impl Default for Shop {
    fn default() -> Self {
        let mut fills = [[0; PLACES]; 2];
        fills.iter_mut().for_each(|f| f.iter_mut().zip(0..).for_each(|(f, k)| *f = k));
        Shop { of: 0, half: 0, worn: Zeroable::zeroed(), wind: [[1.0; MOST]; 2], arm: [[1.0; MOST]; 2], roll: [[80.0; MOST]; 2], throws: [[0; MOST]; 2], fills, on: [[0; 2]; 2], news: [[0; 2]; 2], broke: [0; 3] }
    }
}

/// How much worse somebody is in a place than whoever belongs there (0: they do).
fn misfit(size: Size, k: usize, place: usize) -> f32 {
    if size.full {
        let (is, asks) = (SHEET[k % MOST], SHEET[place]);
        return if is == asks { 0.0 } else if asks.near().contains(&is) { 0.10 } else if is.unit() == 2 { 0.60 } else if is.unit() == asks.unit() { 0.35 } else { 0.45 };
    }
    // (Those for the line, one who runs, one who throws, those who catch: the places, then the bench.)
    let suits = |k: usize| match k {
        0 | 1 | 7 | 8 | 9 => 0,
        2 => 1,
        3 => 2,
        4 | 5 | 6 | 10 => 3,
        k => (k - 11) % 4,
    };
    if suits(k) == suits(place) { 0.0 } else { 0.35 }
}

impl Shop {
    /// How much is left of somebody (0 to 1): what they can do on the next play, more or less.
    pub fn fit(&self, club: usize, k: usize) -> f32 {
        if done_for(&self.worn[club][k]) {
            return 0.0;
        }
        let worn: f32 = self.worn[club][k].iter().map(|w| if *w >= 1.0 { 0.55 } else { 0.22 * bites(*w) }).sum();
        (1.0 - worn - 0.30 * tired(self.wind[club][k])).max(0.02)
    }

    /// Whether somebody has a place.
    pub fn plays(&self, club: usize, k: usize, size: Size) -> bool {
        size.places().any(|p| self.fills[club][p] == k as u32)
    }

    fn was_on(&self, club: usize, k: usize) -> bool {
        self.on[club][k / 32] >> (k % 32) & 1 != 0
    }

    /// Two of them change places: whoever fills `place` and `k`.
    pub fn swap(&mut self, club: usize, place: usize, k: usize) -> bool {
        if place >= PLACES || k >= MOST || done_for(&self.worn[club][k]) {
            return false;
        }
        let out = self.fills[club][place];
        if let Some(other) = self.fills[club].iter().position(|f| *f == k as u32) {
            self.fills[club][other] = out;
        }
        self.fills[club][place] = k as u32;
        true
    }

    /// Before a play of a match: a new match begins, the half is over, or they catch their breath. `rested`: somebody took
    /// a time out. Where a person looks after a club only what has to be changed is.
    pub fn between(&mut self, p: &Play, cast: Option<&Cast>, size: Size, rested: bool, rng: &mut Rng) {
        let tough = |club: usize, k: usize, t: usize| {
            let (_, top, gap) = crate::seven::drawn(p, cast, club as u32, k, size.full);
            (top[t], gap[t])
        };
        let half = (p.quarter > 2) as u32;
        let new = self.of != p.matches || p.matches == 0;
        let turns = new || half != self.half;
        if new {
            *self = Shop { of: p.matches, ..Default::default() };
            // (In a league they come as the week has left them.)
            for (club, all) in cast.iter().flat_map(|c| c.club.iter().enumerate()) {
                self.worn[club] = all.map(|o| o.worn);
            }
        }
        for club in 0..2 {
            for k in size.all() {
                if turns {
                    // (How much an arm has in it is settled for the whole half.)
                    let (top, gap) = tough(club, k, ARM_STAMINA);
                    (self.roll[club][k], self.arm[club][k], self.throws[club][k]) = (top - gap * rng.f32(), 1.0, 0);
                }
                if new {
                    continue;
                }
                let halves = half != self.half;
                // Breath: more of it for whoever sat out, and they are looked after while they do.
                let on = self.was_on(club, k);
                let (top, gap) = tough(club, k, STAMINA);
                let has = (top - 0.5 * gap) / 99.0;
                let gets = if halves { 1.0 } else if on { 0.16 + 0.30 * has + if rested { 0.30 } else { 0.0 } } else { 0.75 };
                self.wind[club][k] += (1.0 - self.wind[club][k]) * gets;
                let (top, gap) = tough(club, k, TOUGHNESS);
                let t = (top - 0.5 * gap) / 99.0;
                for w in &mut self.worn[club][k] {
                    mend(w, t, if halves { 24.0 } else { 1.0 }, rng);
                }
            }
        }
        self.half = half;
        self.news = [[0; 2]; 2];
        if !new {
            for club in 0..2 {
                self.changes(club, size, p.auto != 0 || club as u32 != p.mine || p.coached & crate::play::SUBS != 0);
            }
        }
    }

    /// Who has to come out does, if there is anybody for him; `all_of_it`: and whoever is worse than who sits there.
    fn changes(&mut self, club: usize, size: Size, all_of_it: bool) {
        for place in size.places() {
            let k = self.fills[club][place] as usize;
            let now = self.fit(club, k);
            let own = misfit(size, k, place);
            let best = size.all().filter(|b| !self.plays(club, *b, size) && !done_for(&self.worn[club][*b])).map(|b| {
                // (Those who belong there first, and nobody for a trifle.)
                (b, self.fit(club, b) - misfit(size, b, place) - if b >= if size.full { PLACES } else { 11 } { 0.12 } else { 0.0 })
            }).max_by(|a, b| a.1.total_cmp(&b.1));
            if let Some((b, fit)) = best
                && (now == 0.0 || all_of_it && fit > now - own + 0.14)
                && self.swap(club, place, b)
            {
                self.news[club] = [k as u32 + 1, b as u32 + 1];
            }
        }
        // (With nobody left to come in, whoever is on it plays on; those who can't stay away: [`Shop::sends`].)
    }

    /// Who goes out for a play, in the places that are asked for: nobody twice, and nobody who can't. Whoever is missing is
    /// stood in for by the next best of all who are left, whatever they play.
    pub fn sends(&self, club: usize, size: Size, whiches: &[usize]) -> Vec<usize> {
        let mut out: Vec<Option<usize>> = Vec::new();
        for w in whiches {
            let k = self.fills[club][size.place(*w)] as usize;
            out.push(Some(k).filter(|k| !out.contains(&Some(*k)) && !done_for(&self.worn[club][*k])));
        }
        for i in 0..out.len() {
            if out[i].is_some() {
                continue;
            }
            let place = size.place(whiches[i]);
            let free = size.all().filter(|k| !out.contains(&Some(*k))).max_by(|a, b| {
                let worth = |k: usize| self.fit(club, k) - misfit(size, k, place);
                worth(*a).total_cmp(&worth(*b))
            });
            out[i] = free.or(Some(self.fills[club][place] as usize));
        }
        out.into_iter().flatten().collect()
    }

    /// Somebody of it leaves the field as they are now.
    pub fn keep(&mut self, a: &Athlete, club: usize) {
        let k = a.which as usize;
        if k < MOST && club < 2 {
            self.on[club][k / 32] |= 1 << (k % 32);
            (self.worn[club][k], self.wind[club][k], self.arm[club][k]) = (a.worn, a.wind, a.arm);
            self.throws[club][k] = a.threw;
        }
    }

    /// And comes on again.
    pub fn send(&self, a: &mut Athlete, club: usize, k: usize) {
        a.which = k as u32;
        (a.worn, a.wind, a.arm) = (self.worn[club][k], self.wind[club][k], self.arm[club][k]);
        // (What was rolled is what there is.)
        (a.top[ARM_STAMINA], a.at[ARM_STAMINA], a.threw) = (self.roll[club][k], 0.0, self.throws[club][k]);
    }
}

/// A break: a part heals a little, more of it the tougher they are, or it gets worse. `long`: how long the break is.
pub fn mend(worn: &mut f32, tough: f32, long: f32, rng: &mut Rng) {
    let (u, v) = (rng.f32(), rng.f32());
    if *worn <= 0.0 || *worn >= 1.0 {
        return;
    }
    if u < 0.16 * *worn * (1.35 - tough) {
        // (It can't break by itself.)
        *worn = (*worn + (0.003 + 0.022 * v) * long.sqrt()).min(worn.max(0.95));
    } else {
        *worn = (*worn - (0.0003 + 0.0024 * tough * tough) * 2.0 * v * long).max(0.0);
    }
}

/// Everybody on the field is worn like this from now on (for films and tests).
pub fn make(w: &mut World, worn: [f32; ZONES]) {
    let all: Vec<(Entity, usize)> = w.query_ref::<(Entity, &Athlete, &russet_core::rigid::Shape)>().map(|x| (x.0, x.2.hull_index())).collect();
    let parts = w.resource::<russet_core::grunge::Parts>().0.clone();
    for (e, part) in all {
        let (Some(s), mut b) = (parts.get(part).and_then(|p| p.doll.as_ref()), Vec::new()) else { continue };
        body::gather(w, s, e, &mut b);
        let Some(a) = w.get_mut::<Athlete>(e) else { continue };
        a.worn = worn;
        seizes(a);
        let a = *a;
        body::lets_go(w, &a, &b);
    }
}

/// Which club somebody on the field belongs to.
pub fn club(p: &Play, a: &Athlete) -> usize {
    (if a.team == 0 { p.club } else { 1 - p.club.min(1) }) as usize & 1
}

/// Whether what somebody did just now breaks them down for good ([`play::step`]).
pub fn seizes(a: &mut Athlete) {
    if a.fits < 0.0 && broken(a, SKULL) {
        a.fits = 0.0;
        a.foe = NOBODY;
    }
}

/// How each limb of somebody whose head has gone jerks about: which way (about its own axes), and how hard.
pub fn jerks(a: &Athlete, limb: usize) -> Vec3 {
    let t = a.fits;
    let k = limb as f32;
    let beat = |hz: f32, at: f32| body::wave(t * hz + at);
    // (In bursts, less and less of it.)
    let burst = (0.55 + 0.45 * beat(2.3, 0.0)) * (1.0 - 0.45 * t / FITS);
    Vec3::new(beat(5.3 + 0.9 * (k * 1.7).fract(), k * 0.37), beat(6.1 - 0.7 * (k * 2.3).fract(), k * 0.61), beat(4.7 + 1.1 * (k * 0.9).fract(), k * 0.83)) * burst
}

#[cfg(test)]
mod tests {
    use super::*;

    fn one(tough: f32) -> Athlete {
        Athlete { live: [tough; COUNT], top: [tough; COUNT], ..Default::default() }
    }

    #[test]
    fn a_limb_belongs_to_a_part() {
        let of: Vec<usize> = (0..body::LIMBS).map(zone).collect();
        assert_eq!(of, [1, 1, 0, 2, 2, 2, 4, 4, 4, 3, 3, 3, 5, 5, 5]);
    }

    #[test]
    fn the_tough_wear_less_and_mend_faster() {
        let mut rng = Rng(5);
        let mut after = |tough: f32| {
            (0..400).map(|_| {
                let mut a = one(tough);
                (0..24).for_each(|_| {
                    a.zaps = [0.0; ZONES];
                    knock(&mut a, TRUNK, 8.0, 1.0, &mut rng);
                });
                a.worn[TRUNK]
            }).sum::<f32>() / 400.0
        };
        let (soft, hard) = (after(50.0), after(95.0));
        assert!(soft > 1.5 * hard && hard > 0.05 && soft < 0.8, "{soft} {hard}");
        let mut heals = |tough: f32| {
            (0..4000).map(|_| {
                let mut w = 0.5;
                (0..60).for_each(|_| mend(&mut w, tough, 1.0, &mut rng));
                0.5 - w
            }).sum::<f32>() / 4000.0
        };
        let (slow, fast) = (heals(0.5), heals(0.95));
        assert!(fast > 0.05 && fast > slow + 0.05, "{slow} {fast}");
        // What is broken stays so, and nothing breaks while it rests.
        let mut w = 1.0;
        (0..100).for_each(|_| mend(&mut w, 0.99, 9.0, &mut rng));
        assert_eq!(w, 1.0);
        let mut w = 0.94;
        (0..2000).for_each(|_| mend(&mut w, 0.0, 9.0, &mut rng));
        assert!(w < 1.0);
    }

    #[test]
    fn one_knock_counts_once() {
        let mut rng = Rng(9);
        let mut a = one(70.0);
        knock(&mut a, SKULL, 9.0, 1.0, &mut rng);
        let was = a.worn[SKULL];
        assert!(was > 0.0);
        knock(&mut a, SKULL, 8.0, 1.0, &mut rng);
        assert_eq!(a.worn[SKULL], was, "the same one, still going on");
        knock(&mut a, a_leg(0), 3.0, 1.0, &mut rng);
        assert_eq!(a.worn[a_leg(0)], 0.0, "a touch");
    }

    #[test]
    fn worn_parts_take_what_needs_them() {
        let mut a = one(80.0);
        a.worn[a_leg(0)] = 1.0;
        let mut live = [80.0; COUNT];
        left(&a, &mut live);
        assert!(live[SPEED] < 60.0 && live[AGILITY] < 55.0 && live[HANDS] == 80.0 && live[AWARENESS] == 80.0, "{live:?}");
        assert_eq!((hops(&a), done_for(&a.worn)), (Some(1), false));
        a.worn[a_leg(1)] = 1.0;
        assert!(done_for(&a.worn) && hops(&a).is_none());
        let mut a = one(80.0);
        (a.wind, a.arm) = (0.0, 0.5);
        let mut live = [80.0; COUNT];
        left(&a, &mut live);
        assert!(live[SPEED] < 65.0 && live[ACCURACY] < 70.0 && live[INTELLIGENCE] == 80.0);
    }

    #[test]
    fn an_arm_lasts_as_long_as_it_has_in_it() {
        let after = |has: f32| {
            let mut a = one(has);
            (0..18).for_each(|_| threw(&mut a, 0.6, 20.0));
            a.arm
        };
        let (weak, strong) = (after(50.0), after(97.0));
        assert!(weak < 0.60 && weak > 0.2 && strong > 0.70 && strong < 0.95, "{weak} {strong}");
    }

    #[test]
    fn whoever_cannot_go_on_is_taken_out() {
        let few = Size { places: 11, bench: 4, full: false };
        let mut s = Shop::default();
        s.worn[0][3][SKULL] = 1.0;
        s.changes(0, few, false);
        assert_eq!(s.fills[0][3], 13, "the one on the bench who throws");
        assert!(!s.swap(0, 3, 3), "and never comes back");
        // A person's own tired ones stay in until he says so; the others are looked after.
        s.wind[0][2] = 0.05;
        s.changes(0, few, false);
        assert_eq!(s.fills[0][2], 2);
        s.changes(0, few, true);
        assert_eq!(s.fills[0][2], 12);
        // With nobody to come in he stays there.
        let mut s = Shop::default();
        s.worn[1][4][SKULL] = 1.0;
        s.changes(1, Size { bench: 0, ..few }, true);
        assert_eq!(s.fills[1][4], 4);
    }

    #[test]
    fn everybody_has_one_place_and_is_stood_in_for_by_their_own_kind() {
        let size = Size::of(true, MOST);
        let mut s = Shop::default();
        assert!(size.full && size.all().count() == MOST && size.places().count() == PLACES);
        for (place, k) in [(3, 26), (2, 27), (14, 35), (16, 34), (18, 33), (12, 32), (8, 30), (1, 31), (5, 28), (10, 29)] {
            s.worn[0][place][SKULL] = 1.0;
            s.changes(0, size, false);
            assert_eq!(s.fills[0][place], k, "{place}: {:?}", SHEET[place]);
            assert_eq!(SHEET[place], SHEET[k as usize]);
        }
        // Nobody who catches passes covers them as long as anybody else is left, and nobody is out there twice.
        s.worn[0][34][SKULL] = 1.0;
        s.changes(0, size, false);
        let holds: Vec<usize> = (HOLDS..HOLDS + 11).collect();
        let who = s.sends(0, size, &holds);
        assert!(who.iter().all(|k| SHEET[*k].unit() == 1 && !done_for(&s.worn[0][*k])), "{who:?}");
        let mut once = who.clone();
        once.sort();
        once.dedup();
        assert_eq!(once.len(), 11);
        // Down to the last eleven the others come too.
        (0..MOST).filter(|k| SHEET[*k].unit() == 1 && *k % 2 == 0).for_each(|k| s.worn[0][k][SKULL] = 1.0);
        let who = s.sends(0, size, &holds);
        assert!(who.len() == 11 && who.iter().all(|k| !done_for(&s.worn[0][*k])), "{who:?}");
    }
}
