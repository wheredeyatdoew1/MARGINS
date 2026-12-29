//! The front office: a general manager and four coaches to a club, what they believe in, how they get along, and what
//! they make of the people they have. This is where gaps shrink.

use super::names;
use super::people::{Person, Pos};
use crate::traits::*;
use russet_core::components::Rng;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum Role {
    Manager,
    Head,
    Offense,
    Defense,
    Special,
}
pub const ROLES: [Role; 5] = [Role::Manager, Role::Head, Role::Offense, Role::Defense, Role::Special];
impl Role {
    pub fn short(self) -> &'static str {
        ["GM", "HC", "OC", "DC", "STC"][self as usize]
    }
    pub fn name(self) -> &'static str {
        ["GENERAL MANAGER", "HEAD COACH", "OFFENSIVE COORDINATOR", "DEFENSIVE COORDINATOR", "SPECIAL TEAMS COORDINATOR"][self as usize]
    }
}

/// What the four coaches have in common, and then what is only asked of each job.
pub const SPINE: [&str; 5] = ["HOW GOOD THEY ARE", "JUDGE OF A PLAYER", "DEVELOPS PLAYERS", "SHRINKS A POTENTIAL GAP", "STICKS WITH A PROJECT"];
pub const QUALITY: usize = 0;
pub const JUDGE: usize = 1;
pub const DEVELOPS: usize = 2;
pub const SHRINKS: usize = 3;
pub const STICKS: usize = 4;
/// Of a general manager, in the same places.
pub const MANAGER: [&str; 6] = ["JUDGE OF A PLAYER", "PATIENCE WITH A COACH", "APPETITE FOR A DEAL", "LISTENS TO THE ROOM", "HOLDS A GRUDGE", "CHANGES THEIR MIND"];
pub const EYE: usize = 0;
pub const PATIENCE: usize = 1;
pub const DEALS: usize = 2;
pub const LISTENS: usize = 3;
pub const GRUDGE: usize = 4;
pub const CHANGES: usize = 5;

/// What a role has dials for besides.
pub fn dials(r: Role) -> &'static [&'static str] {
    match r {
        Role::Manager => &[],
        Role::Head => &["LETS COORDINATORS RUN IT", "AGGRESSION ON FOURTH DOWN", "PASS OR RUN", "TAKES SHOTS DEEP", "WORKS ON PLAYERS"],
        Role::Offense => &["AGGRESSION", "PASS OR RUN", "TAKES SHOTS DEEP"],
        Role::Defense => &["BLITZ", "PRESS"],
        Role::Special => &["TRIES A FAKE", "TRIES AN ONSIDE", "GOES FOR TWO", "BRINGS IT OUT"],
    }
}

/// What somebody in a role believes in: a name, and where that puts their dials (0 to 1).
pub struct Belief {
    pub name: &'static str,
    pub dials: [f32; 5],
    /// Of a manager: which positions they pay for first.
    pub likes: &'static [Pos],
}

const fn b(name: &'static str, dials: [f32; 5]) -> Belief {
    Belief { name, dials, likes: &[] }
}
const fn m(name: &'static str, likes: &'static [Pos]) -> Belief {
    Belief { name, dials: [0.5; 5], likes }
}

pub fn beliefs(r: Role) -> &'static [Belief] {
    static GM: [Belief; 8] = [
        m("BUILD THROUGH THE DRAFT", &[]), m("WIN NOW", &[Pos::Passer, Pos::Receiver]), m("TRENCHES FIRST", &[Pos::Tackle, Pos::Guard, Pos::Center, Pos::End, Pos::Nose]), m("BEST AVAILABLE", &[]),
        m("SPEED AND SPACE", &[Pos::Receiver, Pos::Runner, Pos::Corner, Pos::Free]), m("VALUE HUNTER", &[]), m("DEFENSIVE FOUNDATION", &[Pos::End, Pos::Nose, Pos::Middle, Pos::Outside, Pos::Corner, Pos::Free, Pos::Strong]), m("STAR CHASING", &[Pos::Passer]),
    ];
    static HC: [Belief; 8] = [
        b("GROUND AND POUND", [0.4, 0.5, 0.25, 0.3, 0.5]), b("AIR RAID", [0.4, 0.7, 0.85, 0.8, 0.4]), b("BALANCED", [0.6, 0.5, 0.5, 0.5, 0.5]), b("BALL CONTROL", [0.4, 0.3, 0.35, 0.2, 0.5]),
        b("RIVERBOAT", [0.5, 1.0, 0.65, 0.8, 0.4]), b("CONSERVATIVE", [0.6, 0.1, 0.45, 0.25, 0.5]), b("PLAYER DEVELOPMENT", [0.9, 0.4, 0.5, 0.45, 1.0]), b("DEFENSIVE MINDED", [0.8, 0.3, 0.40, 0.35, 0.5]),
    ];
    static OC: [Belief; 6] = [
        b("VERTICAL PASSING", [0.7, 0.75, 0.95, 0.0, 0.0]), b("WEST COAST", [0.5, 0.70, 0.30, 0.0, 0.0]), b("ZONE RUN", [0.4, 0.35, 0.45, 0.0, 0.0]),
        b("SPREAD", [0.6, 0.70, 0.60, 0.0, 0.0]), b("POWER RUN", [0.4, 0.25, 0.35, 0.0, 0.0]), b("BALANCED PRO", [0.5, 0.50, 0.50, 0.0, 0.0]),
    ];
    static DC: [Belief; 6] = [
        b("BLITZ HEAVY", [0.9, 0.6, 0.0, 0.0, 0.0]), b("BEND DON'T BREAK", [0.2, 0.2, 0.0, 0.0, 0.0]), b("PRESS MAN", [0.5, 0.95, 0.0, 0.0, 0.0]),
        b("COVER TWO", [0.3, 0.3, 0.0, 0.0, 0.0]), b("FRONT FOUR", [0.15, 0.5, 0.0, 0.0, 0.0]), b("MULTIPLE", [0.55, 0.55, 0.0, 0.0, 0.0]),
    ];
    static STC: [Belief; 4] = [b("TRICKERY", [0.9, 0.8, 0.8, 0.7, 0.0]), b("FIELD POSITION", [0.2, 0.1, 0.2, 0.2, 0.0]), b("RETURN GAME", [0.4, 0.3, 0.4, 0.95, 0.0]), b("BY THE BOOK", [0.1, 0.2, 0.3, 0.4, 0.0])];
    match r {
        Role::Manager => &GM,
        Role::Head => &HC,
        Role::Offense => &OC,
        Role::Defense => &DC,
        Role::Special => &STC,
    }
}

/// Where somebody was before.
const BEFORE: [&str; 8] = ["COLLEGE COACH", "FORMER PLAYER", "POSITION COACH", "SCOUT", "ANALYST", "FILM ROOM", "HIGH SCHOOL COACH", "ROBOTICS LAB"];

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Coach {
    pub first: String,
    pub last: String,
    pub woman: bool,
    pub age: u32,
    pub town: String,
    pub years: u32,
    pub before: String,
    pub role: Role,
    pub belief: u8,
    /// [`SPINE`] or [`MANAGER`] (0 to 1), and how many at a time.
    pub is: [f32; 6],
    pub at_once: u32,
    pub dials: [f32; 5],
    /// How they stand with the manager (0 to 1); a new one begins at [`FRESH`].
    pub stands: f32,
    /// How often they have been overruled this year, and since when they are here.
    pub overruled: u32,
    pub since: u32,
    /// What they were told to work on (a trait).
    pub focus: Option<u8>,
    /// Why they were hired.
    pub why: String,
}

/// From nothing, not from the last one's standing.
pub const FRESH: f32 = 0.55;

impl Coach {
    pub fn new(rng: &mut Rng, role: Role, year: u32) -> Coach {
        let woman = rng.next_u64() >> 63 == 1;
        let (first, last) = names::person(rng, woman);
        let list = beliefs(role);
        let belief = (rng.next_u64() % list.len() as u64) as u8;
        let u = |rng: &mut Rng| (0.5 * (rng.f32() + rng.f32()) * 0.9 + 0.08).clamp(0.05, 0.98);
        let is = std::array::from_fn(|_| u(rng));
        let dials = std::array::from_fn(|k| (list[belief as usize].dials[k] + rng.range(-0.12, 0.12)).clamp(0.0, 1.0));
        let age = 34 + (rng.f32() * 32.0) as u32;
        Coach { first, last, woman, age, town: names::town(rng), years: (age - 30).min(2 + (rng.f32() * 24.0) as u32), before: names::one(rng, &BEFORE).into(), role, belief, is, at_once: 1 + (rng.next_u64() % 6) as u32, dials, stands: FRESH, overruled: 0, since: year, focus: None, why: String::new() }
    }
    pub fn name(&self) -> String {
        format!("{} {}", self.first, self.last).to_uppercase()
    }
    pub fn belief(&self) -> &'static Belief {
        let l = beliefs(self.role);
        &l[self.belief as usize % l.len()]
    }
    pub fn at_risk(&self, gm: &Coach) -> bool {
        self.stands < 0.38 - 0.16 * gm.is[PATIENCE]
    }

    // ---- What moves how they stand with the manager ----
    fn moves(&mut self, by: f32) {
        self.stands = (self.stands + by).clamp(0.0, 1.0);
    }
    /// They were told what to work on.
    pub fn told(&mut self, k: u8) {
        if self.focus != Some(k) {
            self.moves(-0.02);
        }
        self.focus = Some(k);
    }
    /// They were overruled; one who holds a grudge remembers, and each time it costs more.
    pub fn overrule(&mut self, gm: &Coach) {
        self.overruled += 1;
        self.moves(-0.03 * (1.0 + 0.5 * self.overruled as f32) * (0.6 + 0.8 * gm.is[GRUDGE]));
    }
    /// Their advice was taken, and it worked or it didn't.
    pub fn advised(&mut self, gm: &Coach, worked: bool) {
        self.moves(if worked { 0.05 } else { -0.04 } * (0.5 + gm.is[LISTENS]));
    }
    /// The club won or lost, by so much.
    pub fn result(&mut self, gm: &Coach, won: bool, by: f32) {
        self.moves(if won { 0.020 + 0.0010 * by } else { -(0.024 + 0.0014 * by) * (1.35 - 0.8 * gm.is[PATIENCE]) });
    }
    /// With time it goes back to the middle; slowly, if somebody holds a grudge.
    pub fn settle(&mut self, gm: &Coach) {
        let k = 0.05 * if self.stands < 0.5 { 1.0 - 0.7 * gm.is[GRUDGE] } else { 1.0 };
        self.stands += (0.5 - self.stands) * k;
    }
}

/// What a coordinator works on by themselves: the traits of their side of the ball.
fn beat(r: Role) -> &'static [usize] {
    match r {
        Role::Offense => &[ACCURACY, POWER, RELEASE, HANDS, ROUTES, VISION, BLOCKING, SECURITY, TUP],
        Role::Defense => &[COVERAGE, RUSH, TACKLING, AWARENESS, INTELLIGENCE, STRENGTH],
        Role::Special => &[SPEED, AGILITY, STAMINA, ARM_STAMINA, KICK_POWER, KICK_ACCURACY],
        _ => &[AWARENESS, TOUGHNESS, STRENGTH, SPEED, AGILITY, HANDS, TACKLING],
    }
}

/// Somebody who was worked with this week: on what, and by how much their gap is smaller.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct Worked {
    pub uid: u32,
    pub trait_: u8,
    pub by: f32,
    pub role: Role,
}

/// A week of coaching for one club: the coaches take whom they can move the most, as many at a time as they can.
pub fn week(staff: &[Coach], people: &mut [&mut Person], rng: &mut Rng) -> Vec<Worked> {
    let mut out = Vec::new();
    for c in staff.iter().filter(|c| c.role != Role::Manager) {
        // (A head coach who lets the others do it works with fewer.)
        let n = if c.role == Role::Head { ((c.at_once as f32 * c.dials[4]).round() as usize).max(1) } else { c.at_once as usize };
        let list = beat(c.role);
        let mut all: Vec<(f32, usize, usize)> = people.iter().enumerate().flat_map(|(i, p)| {
            let w = p.pos.weights();
            let focus = c.focus;
            list.iter().copied().chain(focus.map(|f| f as usize)).map(move |k| {
                let use_ = w.iter().find(|x| x.0 == k).map_or(0.15, |x| x.1);
                let told = if focus == Some(k as u8) { 2.5 } else { 1.0 };
                let young = 1.0 + 0.08 * (27.0 - p.age as f32).max(0.0) * c.is[STICKS];
                (p.gap[k] * use_ * told * young, i, k)
            }).collect::<Vec<_>>()
        }).collect();
        all.iter_mut().for_each(|x| x.0 *= 1.0 + (0.5 - c.is[JUDGE]).max(0.0) * rng.range(-0.8, 0.8));
        all.sort_by(|a, b| b.0.total_cmp(&a.0));
        let mut seen: Vec<usize> = Vec::new();
        for (_, i, k) in all {
            if seen.len() >= n {
                break;
            }
            if seen.contains(&i) {
                continue;
            }
            seen.push(i);
            let p = &mut people[i];
            let grows = [0.8, 1.0, 1.25, 1.55][p.growth as usize % 4];
            let will = 0.6 + 0.8 * (p.mood[0] / 100.0);
            let by = (0.25 + 1.1 * c.is[SHRINKS]) * (0.5 + c.is[QUALITY]) * grows * will * p.gap[k] / 22.0;
            let by = by.min(p.gap[k] - 4.0).max(0.0);
            p.gap[k] -= by;
            // (Now and then the ceiling moves too, while somebody is young.)
            if p.age <= 26 && rng.f32() < 0.10 + 0.25 * c.is[DEVELOPS] {
                p.top[k] = (p.top[k] + 0.5 * grows).min(PEAK);
            }
            out.push(Worked { uid: p.uid, trait_: k as u8, by, role: c.role });
        }
    }
    out
}

/// By how much a club's scouting is off (points).
pub fn blur(staff: &[Coach]) -> f32 {
    let best = staff.iter().map(|c| if c.role == Role::Manager { c.is[EYE] } else { c.is[JUDGE] * 0.9 }).fold(0.0, f32::max);
    9.0 - 6.5 * best
}
