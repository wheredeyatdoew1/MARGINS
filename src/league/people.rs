//! Everybody in a league: who they are, what they can do (a range, never a number), how they feel, what they are paid
//! and what they have done.

use super::names;
use crate::forge::{self, Paint, Spec};
use crate::crew::{self, Lean, Look};
use crate::temper;
use crate::traits::{self, *};
use crate::wear::ZONES;
use russet_core::components::Rng;
use serde::{Deserialize, Serialize};

pub type Uid = u32;

/// What somebody plays. (Before there were seventeen of them there were five: those are read as the first that fits, and
/// [`super::League::load`] sees to the rest.)
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize)]
pub enum Pos {
    Passer,
    Runner,
    Full,
    Receiver,
    Tight,
    #[serde(alias = "Line")]
    Tackle,
    Guard,
    Center,
    End,
    Nose,
    Outside,
    Middle,
    Corner,
    Free,
    Strong,
    Kicker,
    Punter,
}

pub const ALL: [Pos; 17] = [
    Pos::Passer, Pos::Runner, Pos::Full, Pos::Receiver, Pos::Tight, Pos::Tackle, Pos::Guard, Pos::Center, Pos::End, Pos::Nose, Pos::Outside, Pos::Middle, Pos::Corner, Pos::Free, Pos::Strong, Pos::Kicker, Pos::Punter,
];
/// The five who block for the others.
pub const LINE: [Pos; 3] = [Pos::Tackle, Pos::Guard, Pos::Center];
/// And those across from them.
pub const FRONT: [Pos; 2] = [Pos::End, Pos::Nose];

/// The three parts of a squad.
pub const UNITS: [&str; 3] = ["OFFENSE", "DEFENSE", "SPECIAL TEAMS"];

impl Pos {
    pub fn short(self) -> &'static str {
        ["QB", "HB", "FB", "WR", "TE", "OT", "OG", "C", "DE", "DT", "OLB", "MLB", "CB", "FS", "SS", "K", "P"][self as usize]
    }
    pub fn name(self) -> &'static str {
        [
            "QUARTERBACK", "HALFBACK", "FULLBACK", "RECEIVER", "TIGHT END", "OFFENSIVE TACKLE", "GUARD", "CENTER", "DEFENSIVE END", "DEFENSIVE TACKLE", "OUTSIDE LINEBACKER", "MIDDLE LINEBACKER", "CORNERBACK", "FREE SAFETY", "STRONG SAFETY", "KICKER",
            "PUNTER",
        ][self as usize]
    }
    /// Which part of the squad it belongs to ([`UNITS`]).
    pub fn unit(self) -> usize {
        match self {
            Pos::Kicker | Pos::Punter => 2,
            p if p >= Pos::End => 1,
            _ => 0,
        }
    }
    /// Whether it is one of those who play with the ball (whoever kicks doesn't count).
    pub fn attacks(self) -> bool {
        matches!(self, Pos::Passer | Pos::Runner | Pos::Full | Pos::Receiver | Pos::Tight | Pos::Tackle | Pos::Guard | Pos::Center)
    }
    /// What that asks for, in the game's own terms.
    pub fn jobs(self) -> &'static [Job] {
        match self {
            Pos::Passer => &[Job::Passer],
            Pos::Runner => &[Job::Runner],
            Pos::Full => &[Job::Runner, Job::Blocker],
            Pos::Receiver => &[Job::Receiver],
            Pos::Tight => &[Job::Receiver, Job::Blocker],
            Pos::Tackle | Pos::Guard | Pos::Center => &[Job::Blocker],
            Pos::End | Pos::Nose => &[Job::Rusher],
            Pos::Outside => &[Job::Backer, Job::Rusher],
            Pos::Middle => &[Job::Backer, Job::Tackler],
            Pos::Corner => &[Job::Cover],
            Pos::Free => &[Job::Deep, Job::Cover],
            Pos::Strong => &[Job::Deep, Job::Backer],
            Pos::Kicker | Pos::Punter => &[Job::Kicker],
        }
    }
    /// What makes somebody good at it: traits and how much each counts.
    pub fn weights(self) -> &'static [(usize, f32)] {
        match self {
            Pos::Passer => &[(ACCURACY, 5.0), (POWER, 3.5), (RELEASE, 2.5), (AWARENESS, 3.0), (VISION, 2.0), (INTELLIGENCE, 2.0), (TUP, 2.5), (ARM_STAMINA, 1.0), (SPEED, 1.0)],
            Pos::Runner => &[(SPEED, 3.5), (AGILITY, 3.0), (VISION, 3.0), (STRENGTH, 2.0), (SECURITY, 2.0), (STAMINA, 1.0), (HANDS, 1.0), (AWARENESS, 0.5)],
            Pos::Full => &[(BLOCKING, 4.0), (STRENGTH, 3.5), (SECURITY, 1.5), (TOUGHNESS, 1.5), (VISION, 1.0), (HANDS, 1.0), (SPEED, 1.0)],
            Pos::Receiver => &[(SPEED, 3.5), (HANDS, 4.0), (ROUTES, 3.5), (AGILITY, 2.5), (AWARENESS, 1.0), (STAMINA, 1.0)],
            Pos::Tight => &[(HANDS, 3.0), (BLOCKING, 3.0), (STRENGTH, 2.5), (ROUTES, 2.0), (SPEED, 1.5)],
            Pos::Tackle => &[(BLOCKING, 5.0), (STRENGTH, 3.0), (AGILITY, 1.5), (AWARENESS, 1.0), (TOUGHNESS, 0.5)],
            Pos::Guard => &[(BLOCKING, 4.0), (STRENGTH, 4.5), (TOUGHNESS, 1.0), (AWARENESS, 0.5)],
            Pos::Center => &[(BLOCKING, 4.5), (STRENGTH, 3.0), (AWARENESS, 2.0), (INTELLIGENCE, 1.5)],
            Pos::End => &[(RUSH, 5.0), (SPEED, 1.5), (STRENGTH, 2.5), (AGILITY, 1.5), (TACKLING, 2.0)],
            Pos::Nose => &[(STRENGTH, 5.0), (RUSH, 4.0), (TACKLING, 2.0), (TOUGHNESS, 1.0)],
            Pos::Outside => &[(TACKLING, 3.0), (SPEED, 2.0), (RUSH, 2.0), (COVERAGE, 2.0), (AWARENESS, 1.5), (AGILITY, 1.0)],
            Pos::Middle => &[(TACKLING, 4.0), (AWARENESS, 3.0), (STRENGTH, 2.0), (INTELLIGENCE, 1.5), (COVERAGE, 1.5), (SPEED, 1.0)],
            Pos::Corner => &[(COVERAGE, 5.0), (SPEED, 3.5), (AGILITY, 2.5), (HANDS, 1.0), (AWARENESS, 1.5)],
            Pos::Free => &[(COVERAGE, 3.5), (SPEED, 3.0), (AWARENESS, 3.0), (HANDS, 1.5), (INTELLIGENCE, 1.0), (TACKLING, 1.0)],
            Pos::Strong => &[(TACKLING, 3.5), (COVERAGE, 2.5), (AWARENESS, 2.0), (SPEED, 2.0), (STRENGTH, 1.5)],
            Pos::Kicker => &[(KICK_ACCURACY, 6.0), (KICK_POWER, 4.5), (TUP, 0.5)],
            Pos::Punter => &[(KICK_POWER, 6.0), (KICK_ACCURACY, 3.5), (HANDS, 0.5)],
        }
    }
    /// How many of them a club keeps.
    pub fn wanted(self) -> usize {
        [2, 2, 1, 5, 2, 3, 3, 1, 3, 3, 3, 2, 4, 2, 2, 1, 1][self as usize]
    }
    /// Who else can be put there before it hurts.
    pub fn near(self) -> &'static [Pos] {
        match self {
            Pos::Passer | Pos::Receiver => &[],
            Pos::Runner => &[Pos::Full],
            Pos::Full => &[Pos::Runner, Pos::Tight],
            Pos::Tight => &[Pos::Full],
            Pos::Tackle => &[Pos::Guard, Pos::Center],
            Pos::Guard => &[Pos::Center, Pos::Tackle],
            Pos::Center => &[Pos::Guard, Pos::Tackle],
            Pos::End => &[Pos::Outside, Pos::Nose],
            Pos::Nose => &[Pos::End],
            Pos::Outside => &[Pos::Middle, Pos::End],
            Pos::Middle => &[Pos::Outside],
            Pos::Corner => &[Pos::Free, Pos::Strong],
            Pos::Free => &[Pos::Strong, Pos::Corner],
            Pos::Strong => &[Pos::Free, Pos::Corner],
            Pos::Kicker => &[Pos::Punter],
            Pos::Punter => &[Pos::Kicker],
        }
    }
    /// The kinds each comes in: a name and what they lean on.
    pub fn kinds(self) -> [(&'static str, [usize; 3]); 3] {
        match self {
            Pos::Passer => [("FIELD GENERAL", [ACCURACY, AWARENESS, INTELLIGENCE]), ("CANNON", [POWER, RELEASE, ARM_STAMINA]), ("IMPROVISER", [TUP, SPEED, VISION])],
            Pos::Runner => [("WORKHORSE", [STRENGTH, SECURITY, STAMINA]), ("SLASHER", [SPEED, VISION, AGILITY]), ("OUTLET", [HANDS, ROUTES, AGILITY])],
            Pos::Full => [("BATTERING RAM", [STRENGTH, BLOCKING, TOUGHNESS]), ("SHORT YARDAGE", [STRENGTH, SECURITY, VISION]), ("SAFE HANDS", [HANDS, SECURITY, AWARENESS])],
            Pos::Receiver => [("BURNER", [SPEED, STAMINA, AGILITY]), ("TECHNICIAN", [ROUTES, HANDS, AGILITY]), ("CHAIN MOVER", [HANDS, STRENGTH, AWARENESS])],
            Pos::Tight => [("SAFETY VALVE", [HANDS, ROUTES, AWARENESS]), ("SIXTH LINEMAN", [BLOCKING, STRENGTH, TOUGHNESS]), ("SEAM RUNNER", [SPEED, HANDS, AGILITY])],
            Pos::Tackle | Pos::Guard | Pos::Center => [("ROAD GRADER", [STRENGTH, BLOCKING, TOUGHNESS]), ("WALL", [BLOCKING, AWARENESS, STAMINA]), ("PULLER", [AGILITY, SPEED, BLOCKING])],
            Pos::End => [("HUNTER", [RUSH, SPEED, AGILITY]), ("ANVIL", [STRENGTH, RUSH, TOUGHNESS]), ("EDGE SETTER", [TACKLING, STRENGTH, AWARENESS])],
            Pos::Nose => [("PLUG", [STRENGTH, TOUGHNESS, STAMINA]), ("BULLDOZER", [STRENGTH, RUSH, TACKLING]), ("GAP SHOOTER", [RUSH, AGILITY, AWARENESS])],
            Pos::Outside => [("BLITZER", [RUSH, SPEED, STRENGTH]), ("ROAMER", [COVERAGE, SPEED, AWARENESS]), ("THUMPER", [TACKLING, STRENGTH, TOUGHNESS])],
            Pos::Middle => [("THUMPER", [TACKLING, STRENGTH, TOUGHNESS]), ("SIGNAL CALLER", [AWARENESS, INTELLIGENCE, COVERAGE]), ("ROAMER", [SPEED, TACKLING, COVERAGE])],
            Pos::Corner => [("SHUTDOWN", [COVERAGE, SPEED, AGILITY]), ("BALL HAWK", [HANDS, AWARENESS, COVERAGE]), ("PRESS", [STRENGTH, COVERAGE, TACKLING])],
            Pos::Free => [("CENTER FIELDER", [SPEED, COVERAGE, AWARENESS]), ("BALL HAWK", [HANDS, AWARENESS, SPEED]), ("PROFESSOR", [INTELLIGENCE, AWARENESS, COVERAGE])],
            Pos::Strong => [("ENFORCER", [TACKLING, STRENGTH, SPEED]), ("EIGHTH MAN", [TACKLING, AWARENESS, RUSH]), ("COVER MAN", [COVERAGE, SPEED, AWARENESS])],
            Pos::Kicker => [("SNIPER", [KICK_ACCURACY, AWARENESS, TUP]), ("BIG LEG", [KICK_POWER, STRENGTH, TOUGHNESS]), ("ICE", [TUP, INTELLIGENCE, KICK_ACCURACY])],
            Pos::Punter => [("BOOMER", [KICK_POWER, STRENGTH, STAMINA]), ("COFFIN CORNER", [KICK_ACCURACY, INTELLIGENCE, AWARENESS]), ("LAST LINE", [TACKLING, SPEED, AWARENESS])],
        }
    }
}

/// How a mood wanders and where it comes back to: how far it goes, how soon it is back, and what is normal for them
/// (motivation, confidence, social battery).
pub struct Character {
    pub name: &'static str,
    pub drift: f32,
    pub rebound: f32,
    pub bias: [f32; 3],
    /// How that shows on the field ([`temper`]).
    pub temper: u32,
    pub about: &'static str,
}

pub const CHARACTERS: [Character; 12] = [
    Character { name: "RESERVED", drift: 0.5, rebound: 0.8, bias: [0.0, 0.0, -2.0], temper: temper::COOL, about: "KEEPS TO THEMSELVES" },
    Character { name: "PROFESSIONAL", drift: 0.3, rebound: 1.2, bias: [1.0, 1.0, 0.0], temper: temper::COOL, about: "THE SAME EVERY DAY" },
    Character { name: "CONFIDENT", drift: 0.7, rebound: 1.0, bias: [0.0, 2.0, 1.0], temper: temper::SHOWY, about: "NEVER IN DOUBT" },
    Character { name: "COCKY", drift: 1.4, rebound: 0.5, bias: [-1.0, 2.0, 2.0], temper: temper::SHOWY, about: "GOOD, AND KNOWS IT" },
    Character { name: "RAMBUNCTIOUS", drift: 1.5, rebound: 0.7, bias: [1.0, 1.0, 2.0], temper: temper::HOT, about: "LOUD IN EVERY ROOM" },
    Character { name: "QUIET LEADER", drift: 0.4, rebound: 1.3, bias: [2.0, 1.0, 0.0], temper: temper::GRITTY, about: "OTHERS WATCH THEM WORK" },
    Character { name: "EMOTIONAL", drift: 1.8, rebound: 0.4, bias: [1.0, -1.0, 1.0], temper: temper::HOT, about: "RIDES THE WHOLE SEASON" },
    Character { name: "COMPETITIVE", drift: 0.9, rebound: 1.1, bias: [2.0, 1.0, 0.0], temper: temper::HOT, about: "KEEPS SCORE AT PRACTICE" },
    Character { name: "SHOWMAN", drift: 1.2, rebound: 0.8, bias: [0.0, 2.0, 3.0], temper: temper::SHOWY, about: "BIGGER CROWD, BETTER GAME" },
    Character { name: "STOIC", drift: 0.3, rebound: 1.0, bias: [1.0, 0.0, -1.0], temper: temper::COOL, about: "YOU NEVER KNOW" },
    Character { name: "ANXIOUS", drift: 1.6, rebound: 0.5, bias: [1.0, -2.0, -1.0], temper: temper::GRITTY, about: "FEELS EVERY MISTAKE" },
    Character { name: "GRITTY", drift: 0.6, rebound: 1.4, bias: [2.0, 0.0, 0.0], temper: temper::GRITTY, about: "UP BEFORE ANYBODY ELSE" },
];

/// Five ways of saying the same thing.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum Voice {
    Hedging,
    Blunt,
    Brash,
    Steady,
    Hot,
}

pub const MOT: usize = 0;
pub const CNF: usize = 1;
pub const SOC: usize = 2;
pub const MOODS: [&str; 3] = ["MOTIVATION", "CONFIDENCE", "SOCIAL BATTERY"];

/// Which mood makes a trait's gap smaller, and which one makes it wider.
pub const WIRED: [(usize, usize); COUNT] = [
    (MOT, SOC), // strength
    (MOT, CNF), // speed: a motivated one is reliably fast, a cocky one when they feel like it
    (CNF, MOT), // agility
    (SOC, MOT), // awareness
    (CNF, SOC), // throwing power
    (CNF, MOT), // accuracy
    (MOT, SOC), // release
    (CNF, MOT), // hands
    (SOC, CNF), // blocking
    (SOC, CNF), // coverage
    (MOT, SOC), // rush
    (MOT, CNF), // tackling
    (SOC, MOT), // vision
    (CNF, SOC), // kicking
    (CNF, MOT),
    (MOT, SOC), // toughness: doing the rehab against a head that is elsewhere
    (SOC, CNF), // intelligence
    (CNF, MOT), // under pressure
    (MOT, CNF), // ball security
    (SOC, CNF), // routes
    (MOT, SOC), // stamina
    (MOT, SOC),
];

/// What a scout says in place of a number, and what they say about how much to rely on it.
pub const TIERS: [&str; 7] = ["DIRT LOW", "LOW", "NOTICEABLE", "CONSIDERABLE", "HIGH", "HIGHER", "SUPERSTAR"];
pub const STEPS: [f32; 6] = [48.0, 58.0, 67.0, 76.0, 84.0, 92.0];
pub fn tier(x: f32) -> usize {
    STEPS.iter().filter(|s| x >= **s).count()
}
pub fn sure(gap: f32) -> &'static str {
    match gap {
        g if g < 8.0 => "NEAR ABSOLUTE CERTAINTY",
        g if g < 12.0 => "VERY DEPENDABLE",
        g if g < 17.0 => "DEPENDABLE",
        g if g < 23.0 => "STREAKY",
        g if g < 30.0 => "VOLATILE",
        _ => "PURE COIN FLIP",
    }
}

/// How fast somebody gets better.
pub const GROWTH: [&str; 4] = ["STEADY", "RISING", "STAR", "PHENOM"];

/// What somebody did in a game, or in a season.
#[derive(Debug, Clone, Copy, PartialEq, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct Line {
    #[serde(skip_serializing_if = "nothing")]
    pub games: u32,
    #[serde(skip_serializing_if = "nothing")]
    pub snaps: u32,
    #[serde(skip_serializing_if = "nothing")]
    pub att: u32,
    #[serde(skip_serializing_if = "nothing")]
    pub cmp: u32,
    #[serde(skip_serializing_if = "nothing")]
    pub pass: i32,
    #[serde(skip_serializing_if = "nothing")]
    pub pass_td: u32,
    #[serde(skip_serializing_if = "nothing")]
    pub picked: u32,
    #[serde(skip_serializing_if = "nothing")]
    pub sacked: u32,
    #[serde(skip_serializing_if = "nothing")]
    pub car: u32,
    #[serde(skip_serializing_if = "nothing")]
    pub rush: i32,
    #[serde(skip_serializing_if = "nothing")]
    pub rush_td: u32,
    #[serde(skip_serializing_if = "nothing")]
    pub tgt: u32,
    #[serde(skip_serializing_if = "nothing")]
    pub rec: u32,
    #[serde(skip_serializing_if = "nothing")]
    pub recv: i32,
    #[serde(skip_serializing_if = "nothing")]
    pub recv_td: u32,
    #[serde(skip_serializing_if = "nothing")]
    pub drops: u32,
    #[serde(skip_serializing_if = "nothing")]
    pub fum: u32,
    #[serde(skip_serializing_if = "nothing")]
    pub tackles: u32,
    #[serde(skip_serializing_if = "nothing")]
    pub sacks: u32,
    #[serde(skip_serializing_if = "nothing")]
    pub ints: u32,
    #[serde(skip_serializing_if = "nothing")]
    pub broke_up: u32,
    #[serde(skip_serializing_if = "nothing")]
    pub forced: u32,
    #[serde(skip_serializing_if = "nothing")]
    pub fell_on: u32,
    /// The longest one (yards): run, catch, throw.
    #[serde(skip_serializing_if = "nothing")]
    pub long: [i32; 3],
    /// Kicks at the posts: made and tried, and the farthest; extra points the same; punts, and how far in all.
    #[serde(skip_serializing_if = "nothing")]
    pub goals: [u32; 2],
    #[serde(skip_serializing_if = "nothing")]
    pub far: i32,
    #[serde(skip_serializing_if = "nothing")]
    pub points: [u32; 2],
    #[serde(skip_serializing_if = "nothing")]
    pub punts: u32,
    #[serde(skip_serializing_if = "nothing")]
    pub punted: i32,
    /// Kicks brought back: how many, how far in all, and all the way; kicks blocked; and tries for two that worked.
    #[serde(skip_serializing_if = "nothing")]
    pub backs: u32,
    #[serde(skip_serializing_if = "nothing")]
    pub brought: i32,
    #[serde(skip_serializing_if = "nothing")]
    pub back_td: u32,
    #[serde(skip_serializing_if = "nothing")]
    pub blocks: u32,
    #[serde(skip_serializing_if = "nothing")]
    pub twos: u32,
}

/// (Left out of what is kept: most of a line is, and there are very many of them.)
fn nothing<T: Default + PartialEq>(t: &T) -> bool {
    *t == T::default()
}

impl Line {
    pub fn add(&mut self, o: &Line) {
        self.games += o.games;
        self.snaps += o.snaps;
        self.att += o.att;
        self.cmp += o.cmp;
        self.pass += o.pass;
        self.pass_td += o.pass_td;
        self.picked += o.picked;
        self.sacked += o.sacked;
        self.car += o.car;
        self.rush += o.rush;
        self.rush_td += o.rush_td;
        self.tgt += o.tgt;
        self.rec += o.rec;
        self.recv += o.recv;
        self.recv_td += o.recv_td;
        self.drops += o.drops;
        self.fum += o.fum;
        self.tackles += o.tackles;
        self.sacks += o.sacks;
        self.ints += o.ints;
        self.broke_up += o.broke_up;
        self.forced += o.forced;
        self.fell_on += o.fell_on;
        for k in 0..3 {
            self.long[k] = self.long[k].max(o.long[k]);
        }
        for k in 0..2 {
            self.goals[k] += o.goals[k];
            self.points[k] += o.points[k];
        }
        self.far = self.far.max(o.far);
        self.punts += o.punts;
        self.punted += o.punted;
        self.backs += o.backs;
        self.brought += o.brought;
        self.back_td += o.back_td;
        self.blocks += o.blocks;
        self.twos += o.twos;
    }

    pub fn touchdowns(&self) -> u32 {
        self.rush_td + self.recv_td + self.back_td
    }

    /// How good that was, all in all: about 10 is a good day, 20 a day to remember.
    pub fn worth(&self) -> f32 {
        self.pass as f32 * 0.035 + self.pass_td as f32 * 4.0 - self.picked as f32 * 3.0 - self.sacked as f32 * 0.4
            + self.rush as f32 * 0.09 + self.rush_td as f32 * 5.0
            + self.recv as f32 * 0.09 + self.rec as f32 * 0.4 + self.recv_td as f32 * 5.0 - self.drops as f32 * 1.0
            - self.fum as f32 * 3.0
            + self.tackles as f32 * 0.7 + self.sacks as f32 * 2.6 + self.ints as f32 * 4.5 + self.broke_up as f32 * 1.2 + self.forced as f32 * 2.5 + self.fell_on as f32 * 1.0
            + self.goals[0] as f32 * 2.2 - (self.goals[1] - self.goals[0].min(self.goals[1])) as f32 * 1.6 + self.points[0] as f32 * 0.4 - (self.points[1] - self.points[0].min(self.points[1])) as f32 * 1.4
            + self.brought as f32 * 0.03 + self.back_td as f32 * 5.0 + self.blocks as f32 * 3.0 + self.twos as f32 * 1.5
    }
}

/// Passes by the usual formula (0 to 158.3).
pub fn rating(l: &Line) -> f32 {
    if l.att == 0 {
        return 0.0;
    }
    let n = l.att as f32;
    let k = |x: f32| x.clamp(0.0, 2.375);
    (k((l.cmp as f32 / n - 0.3) * 5.0) + k((l.pass as f32 / n - 3.0) * 0.25) + k(l.pass_td as f32 / n * 20.0) + k(2.375 - l.picked as f32 / n * 25.0)) / 6.0 * 100.0
}

/// One game somebody was in, for their notebook.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct Day {
    pub year: u32,
    pub week: u32,
    pub game: u32,
    pub club: u8,
    pub foe: u8,
    pub home: bool,
    pub score: [u32; 2],
    pub line: Line,
    /// How they felt that week, and what hurt afterwards ([`crate::wear::NAMES`], 255: nothing).
    pub mood: [f32; 3],
    pub sore: u8,
    /// Whether they were on the field from the start.
    pub started: bool,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Year {
    pub year: u32,
    pub club: u8,
    pub line: Line,
    pub overall: f32,
}

/// Something that happened to somebody.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Note {
    pub year: u32,
    pub week: u32,
    pub text: String,
}

/// So much a year (millions), and for how many more years.
#[derive(Debug, Clone, Copy, PartialEq, Default, Serialize, Deserialize)]
pub struct Deal {
    pub pay: f32,
    pub years: u32,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Person {
    pub uid: Uid,
    pub first: String,
    pub last: String,
    /// The rest of their name, their birthday, and what is written about them.
    #[serde(default)]
    pub own: names::Own,
    pub woman: bool,
    pub age: u32,
    pub exp: u32,
    pub town: String,
    pub school: String,
    /// The pilot: how tall (inches) and how heavy (pounds).
    pub tall: u32,
    pub heavy: u32,
    pub pos: Pos,
    pub number: u32,
    /// The robot. (Its paint and their suit are their club's: [`super::League::kit`].)
    pub spec: Spec,
    /// Its skeleton, if somebody has picked one ([`crate::coats::BONES`], see [`Person::skeleton`]).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub bones: Option<u8>,
    pub look: Look,
    pub character: u8,
    /// What they do when they score ([`crate::party`]; 0: whatever somebody like that does).
    #[serde(default)]
    pub party: u8,
    /// For the first clubs' people: the temper their pilot was drawn with.
    pub temper: u32,
    pub growth: u8,
    pub xp: u32,
    pub top: Row,
    pub gap: Row,
    pub mood: [f32; 3],
    /// Hot or cold (-1 to 1).
    pub form: f32,
    pub worn: [f32; ZONES],
    /// Which club has them (none: the pool), and which had them last.
    pub club: Option<u8>,
    pub last_club: Option<u8>,
    pub deal: Deal,
    pub captain: bool,
    /// On the trade block; still at school, waiting for the draft; done with it for good.
    pub block: bool,
    pub prospect: bool,
    pub retired: bool,
    pub season: Line,
    pub days: Vec<Day>,
    pub career: Vec<Year>,
    pub notes: Vec<Note>,
    /// Week by week, all year: how good they are taken for, and how wide the gaps are.
    pub trace: Vec<[f32; 3]>,
    pub honors: Vec<Note>,
    /// Which draft they came in with, round and pick (0: before there was one).
    pub drafted: [u32; 3],
}

impl Person {
    pub fn name(&self) -> String {
        self.said().to_uppercase()
    }
    /// Anna-Marie Hart Jr., as others say it.
    pub fn said(&self) -> String {
        let o = &self.own;
        let mut t = self.first.clone();
        for (between, w) in [("-", &o.second), (" ", &self.last), (" ", &o.suffix)] {
            if !w.is_empty() {
                t = t + between + w;
            }
        }
        t
    }
    /// All of it: Dr. Anna-Marie June Hart Jr.
    pub fn full(&self) -> String {
        let o = &self.own;
        let first = if o.second.is_empty() { self.first.clone() } else { format!("{}-{}", self.first, o.second) };
        [&o.prefix, &first, &o.middle, &self.last, &o.suffix].into_iter().filter(|w| !w.is_empty()).map(String::as_str).collect::<Vec<_>>().join(" ")
    }
    /// What most people call them: their last name, or the first where that is all there is.
    pub fn short(&self) -> &str {
        if self.last.is_empty() { &self.first } else { &self.last }
    }
    /// D. MARLOWE
    pub fn brief(&self) -> String {
        if self.last.is_empty() {
            return self.first.to_uppercase();
        }
        format!("{}. {}", self.first.chars().next().unwrap_or('?'), self.last).to_uppercase()
    }
    /// Their birthday. (Those who are in older leagues have one as well.)
    pub fn born_on(&self) -> [u8; 2] {
        if self.own.born[0] > 0 { self.own.born } else { names::birthday(self.last.bytes().fold(self.uid as u64 * 7919, |h, b| h.wrapping_mul(31) + b as u64)) }
    }
    /// What is written about them, or what there is to say.
    pub fn bio(&self) -> String {
        if !self.own.bio.is_empty() {
            return self.own.bio.clone();
        }
        let ([they, them, their], many) = names::pronouns(&self.own.says);
        let up = |w: &str| w[..1].to_uppercase() + &w[1..];
        let verb = |one: &str, of_many: &str| if many { of_many.to_string() } else { one.to_string() };
        let n = self.uid as usize + self.character as usize;
        let from = match (self.town.is_empty(), self.school.is_empty()) {
            (false, false) => format!("{} grew up in {} and played at {}.", self.first, self.town, self.school),
            (false, true) => format!("{} grew up in {} and never played at a college.", self.first, self.town),
            (true, false) => format!("{} came out of {} and doesn't say from where before that.", self.first, self.school),
            (true, true) => format!("Nobody knows much about where {} is from.", self.first),
        };
        let nature = [
            ["{They} {speak} when there is something to say, which isn't often.", "{Their} teammates learned {their} voice in the third week."],
            ["The same hour in, the same hour out, every day of the year.", "{Their} locker is the tidiest in the building."],
            ["{They} {have} never doubted a throw, a catch or a haircut.", "Asked about pressure, {they} once asked back what that was."],
            ["{They} {keep} a list of everybody who said no, and {read} it at breakfast.", "{They} {watch} {their} own tape for fun."],
            ["You hear {them} before you see {them}.", "Two curfews and one fire alarm are said to be {their} work."],
            ["The young ones sit next to {them} without being told to.", "{They} {stay} after practice until the last one is done."],
            ["{They} {cry} at wins, losses and commercials.", "Everything {they} {feel} is on {their} face, and then on the field."],
            ["{They} {keep} score at cards, at lunch and in traffic.", "Nobody has seen {them} lose a race to the bus."],
            ["{They} {play} to the last row, and the last row knows it.", "{They} {have} a walk for every occasion."],
            ["{Their} agon unit shows more feeling than {they} {do}.", "Nobody has ever found out what {they} {think} of the coffee."],
            ["{They} {count} the steps from the tunnel to the field. Every time.", "{They} {remember} each mistake by its date."],
            ["First up after every pile.", "{They} {tape} {their} own gloves and {fix} {their} own hinges."],
        ][self.character as usize % 12][n % 2];
        let verbs = [("speak", "speaks"), ("have", "has"), ("keep", "keeps"), ("read", "reads"), ("watch", "watches"), ("stay", "stays"), ("cry", "cries"), ("feel", "feels"), ("play", "plays"), ("do", "does"), ("think", "thinks"), ("count", "counts"), ("remember", "remembers"), ("tape", "tapes"), ("fix", "fixes")];
        let mut t = nature.to_string();
        for (a, b) in [("{They}", up(&they)), ("{they}", they.clone()), ("{them}", them), ("{Their}", up(&their)), ("{their}", their)] {
            t = t.replace(a, &b);
        }
        for (of_many, one) in verbs {
            t = t.replace(&format!("{{{of_many}}}"), &verb(one, of_many));
        }
        format!("{from} {t}")
    }
    /// Which hand they throw and carry with, and which foot they kick with: theirs from the day they were born. (Out of
    /// what never changes about them, so that those in older leagues have one as well.)
    pub fn lefty(&self) -> bool {
        if let Some(left) = self.own.left {
            return left;
        }
        let from = self.town.bytes().chain(self.school.bytes()).fold(self.uid, |h, b| (h ^ b as u32).wrapping_mul(16777619));
        crate::cast::lefty(from)
    }
    /// What the skeleton of their unit is like: mostly dark. (As with their hands, out of what never changes about them.)
    pub fn skeleton(&self) -> u8 {
        self.bones.unwrap_or_else(|| {
            let from = self.school.bytes().chain(self.town.bytes()).fold(self.uid ^ 0x5CE1, |h, b| (h ^ b as u32).wrapping_mul(16777619));
            match (from ^ from >> 15) % 100 { 0..6 => 0, 6..12 => 1, 12..22 => 2, 22..38 => 3, 38..70 => 4, _ => 5 }
        })
    }
    /// What can be written on their unit.
    pub fn tag(&self) -> crate::coats::Tag {
        crate::coats::Tag { number: self.number, name: self.short().to_uppercase(), team: self.club.map_or(String::new(), |c| crate::stage::CLUBS[c as usize].name.to_uppercase()) }
    }
    pub fn nature(&self) -> &'static Character {
        &CHARACTERS[self.character as usize % CHARACTERS.len()]
    }

    /// How they talk.
    pub fn voice(&self) -> Voice {
        use Voice::*;
        [Hedging, Steady, Brash, Brash, Hot, Steady, Hot, Blunt, Brash, Blunt, Hedging, Blunt][self.character as usize % 12]
    }

    /// A trait's gap as it is today: how they feel moves it, never the ceiling.
    pub fn gap_now(&self, k: usize) -> f32 {
        let (less, more) = WIRED[k];
        let m = |i: usize| ((self.mood[i] - 50.0) / 50.0).clamp(-1.0, 1.0);
        (self.gap[k] * (1.0 - 0.35 * m(less) + 0.25 * m(more))).clamp(3.0, 45.0)
    }

    /// What there is of a trait on an ordinary day.
    pub fn usual(&self, k: usize) -> f32 {
        self.top[k] - self.gap_now(k) * 0.42
    }

    /// How good they are at a place, on an ordinary day.
    pub fn at(&self, pos: Pos) -> f32 {
        let w = pos.weights();
        w.iter().map(|(k, x)| self.usual(*k) * x).sum::<f32>() / w.iter().map(|x| x.1).sum::<f32>()
    }
    pub fn overall(&self) -> f32 {
        self.at(self.pos)
    }

    /// So many plays of theirs there are to look at.
    pub fn film(&self) -> u32 {
        // (The season goes into the career when it is over, and stays here until the next.)
        let now = if self.career.last().is_some_and(|y| y.line == self.season) { 0 } else { self.season.snaps };
        self.career.iter().map(|y| y.line.snaps).sum::<u32>() + now
    }

    /// What a scout makes of a trait, who is off by up to `blur` points: the same for all of a year, and then they look
    /// again.
    pub fn seen(&self, k: usize, blur: f32) -> f32 {
        let u = Rng::stream(((self.uid as u64) << 16) | (self.exp as u64) << 8 | k as u64, "scout").f32();
        (self.usual(k) + (u * 2.0 - 1.0) * blur).clamp(5.0, PEAK)
    }
    /// And of their gap.
    pub fn seen_gap(&self, k: usize, blur: f32) -> f32 {
        let u = Rng::stream(((self.uid as u64) << 16) | (self.exp as u64) << 8 | k as u64, "scout gap").f32();
        (self.gap_now(k) * (1.0 + (u * 2.0 - 1.0) * blur * 0.05)).clamp(3.0, 45.0)
    }
    /// The lowest their worst day could be and the highest their best one, for whoever is off by up to `blur`: what is true
    /// is always within.
    pub fn bounds(&self, k: usize, blur: f32) -> [u32; 2] {
        let (v, g) = (self.seen(k, blur), self.seen_gap(k, blur));
        let top = (v + g * 0.42).min(PEAK);
        let (lo, hi) = ((top - g - blur).min(self.top[k] - self.gap_now(k)), (top + blur).max(self.top[k]));
        [lo.floor().clamp(1.0, PEAK) as u32, hi.ceil().min(PEAK) as u32]
    }
    pub fn seen_overall(&self, blur: f32) -> f32 {
        self.seen_at(self.pos, blur)
    }
    pub fn seen_at(&self, pos: Pos, blur: f32) -> f32 {
        let w = pos.weights();
        w.iter().map(|(k, x)| self.seen(*k, blur) * x).sum::<f32>() / w.iter().map(|x| x.1).sum::<f32>()
    }

    /// Which of their position's kinds they are, and how much of each.
    pub fn kinds(&self) -> [(&'static str, f32); 3] {
        self.pos.kinds().map(|(n, t)| (n, t.iter().map(|k| self.usual(*k)).sum::<f32>() / 3.0))
    }
    /// The same as somebody sees it who is off by up to `blur`.
    pub fn seen_kinds(&self, blur: f32) -> [(&'static str, f32); 3] {
        self.pos.kinds().map(|(n, t)| (n, t.iter().map(|k| self.seen(*k, blur)).sum::<f32>() / 3.0))
    }
    pub fn kind(&self) -> &'static str {
        self.kinds().into_iter().max_by(|a, b| a.1.total_cmp(&b.1)).map_or("", |k| k.0)
    }

    /// The worst that is wrong with them: which part, and how bad.
    pub fn hurt(&self) -> Option<(usize, f32)> {
        self.worn.iter().copied().enumerate().max_by(|a, b| a.1.total_cmp(&b.1)).filter(|w| w.1 > crate::wear::SLIGHT)
    }
    /// Whether they can go out at all.
    pub fn can_play(&self) -> bool {
        self.worn[0] < 0.60 && self.worn.iter().all(|w| *w < 0.80)
    }
    /// By how much a part is mended in a day, when it is this worn: what has come off takes longest.
    pub fn mends(&self, worn: f32) -> f32 {
        (0.022 + 0.040 * self.usual(TOUGHNESS) / 99.0) * if worn > crate::wear::SEVERE { 0.45 } else { 1.0 }
    }
    /// How many days until they can, if nothing goes wrong.
    pub fn days_out(&self) -> u32 {
        self.worn.iter().enumerate().map(|(z, w)| {
            let ok = if z == 0 { 0.60 } else { 0.80 };
            let (mut w, mut n) = (*w, 0);
            while w >= ok && n < 99 {
                w -= self.mends(w);
                n += 1;
            }
            n
        }).max().unwrap_or(0)
    }

    /// What somebody is worth in a year (millions), at their age.
    pub fn value(&self) -> f32 {
        let q = ((self.overall() - 62.0) / 24.0).clamp(0.0, 1.3);
        let place = [1.55, 0.90, 0.45, 1.05, 0.80, 1.05, 0.80, 0.80, 1.10, 0.90, 0.85, 0.85, 1.00, 0.85, 0.80, 0.35, 0.30][self.pos as usize];
        let old = if self.age > 30 { 1.0 - 0.10 * (self.age - 30) as f32 } else { 1.0 };
        (0.7 + 17.0 * q * q * place) * old.max(0.25)
    }

    pub fn note(&mut self, year: u32, week: u32, text: impl Into<String>) {
        self.notes.push(Note { year, week, text: text.into() });
    }
}

/// What somebody without a club wears.
pub const BARE: Paint = Paint { base: [120, 126, 134], second: [62, 66, 74], third: [214, 218, 222], number: [240, 242, 244], edge: [40, 42, 50], dark: [38, 40, 50], pattern: 3, logo: 0, figures: 0, parts: [crate::coats::Coat::NONE; crate::coats::PARTS.len()], bones: None };

/// A robot that suits a position.
pub fn body_for(pos: Pos, rng: &mut Rng) -> Spec {
    // (Stock, slab, blade, curve: how often each.)
    let odds: [f32; 4] = match pos {
        Pos::Passer | Pos::Kicker | Pos::Punter => [0.60, 0.04, 0.10, 0.26],
        Pos::Runner => [0.34, 0.10, 0.12, 0.44],
        Pos::Receiver | Pos::Corner => [0.10, 0.00, 0.52, 0.38],
        Pos::Free => [0.24, 0.00, 0.40, 0.36],
        Pos::Tight | Pos::Strong | Pos::Outside => [0.62, 0.22, 0.04, 0.12],
        Pos::Full | Pos::Middle => [0.48, 0.44, 0.00, 0.08],
        Pos::End => [0.34, 0.62, 0.00, 0.04],
        Pos::Tackle | Pos::Guard | Pos::Center | Pos::Nose => [0.16, 0.84, 0.00, 0.00],
    };
    let draw = |rng: &mut Rng| {
        let mut u = rng.f32();
        for (k, o) in odds.iter().enumerate() {
            u -= o;
            if u < 0.0 {
                return forge::kin(k as u8, rng.f32());
            }
        }
        0
    };
    let make = draw(rng);
    // (As often as not with the head that was made for it.)
    let head = (rng.next_u64() % forge::HEADS.len() as u64) as u8;
    let mut s = Spec::whole(make, if rng.f32() < 0.5 { forge::head_of(make).unwrap_or(head) } else { head });
    for k in 1..7 {
        // (Most are of one line, with something swapped in.)
        if rng.f32() < 0.20 {
            s.0[k] = draw(rng);
        }
    }
    s
}

/// How somebody new is spoken of, which way their looks lean, what body they have, and whose names. `coin`: which of the
/// two bodies it is where nothing else says so.
pub fn draws_who(rng: &mut Rng, coin: bool) -> (&'static str, Lean, bool, names::Of) {
    let says = match rng.f32() { u if u < 0.43 => names::SHE, u if u < 0.86 => names::HE, _ => names::THEY };
    // (Most of whoever is one of the two is so through and through; the others are a bit of everything.)
    let plain = rng.f32() < crew::PLAIN_ONES as f32 / 100.0;
    let (lean, woman) = match says {
        names::SHE if plain => (Lean::Fem, true),
        names::HE if plain => (Lean::Masc, false),
        _ => (Lean::Mixed, coin),
    };
    let u = rng.f32();
    let of = match says {
        _ if u < 0.06 => names::Of::Anybody,
        names::SHE => names::Of::Women,
        names::HE => names::Of::Men,
        _ if u < 0.55 => names::Of::Anybody,
        _ => woman.into(),
    };
    (says, lean, woman, of)
}

pub fn look(rng: &mut Rng, lean: Lean, woman: bool, pos: Pos) -> Look {
    let n = |rng: &mut Rng, n: usize| (rng.next_u64() % n as u64) as u8;
    let build = match pos {
        Pos::Tackle | Pos::Guard | Pos::Center | Pos::Nose => [1, 2, 2][n(rng, 3) as usize],
        Pos::Receiver | Pos::Corner | Pos::Free => [0, 0, 1][n(rng, 3) as usize],
        _ => n(rng, 3),
    };
    let skin = n(rng, crew::SKIN.len());
    Look::drawn(rng.next_u64(), lean, woman, build, skin)
}

/// Somebody new. `good`: how far above (or below) the usual they are, about -1.5 to 1.5; `age`: how old.
pub fn born(uid: Uid, rng: &mut Rng, pos: Pos, age: u32, good: f32) -> Person {
    let coin = rng.next_u64() >> 63 == 1;
    // (Dice of its own.)
    let (says, lean, woman, of) = draws_who(&mut Rng::stream(rng.0 ^ uid as u64, "who"), coin);
    let (first, last) = names::person(rng, of);
    let (mut top, mut gap) = traits::draw_for(rng, woman, pos.jobs());
    let young = ((25.0 - age as f32) / 4.0).clamp(-1.0, 1.0);
    for k in 0..COUNT {
        top[k] = (top[k] - 5.0 + 5.5 * good + rng.range(-3.0, 3.0)).clamp(28.0, PEAK);
        // (The young ones are anything from one day to the next.)
        gap[k] = (gap[k] * (1.0 + 0.30 * young)).clamp(5.0, 38.0);
    }
    let character = (rng.next_u64() % CHARACTERS.len() as u64) as u8;
    let c = &CHARACTERS[character as usize];
    let build = look(rng, lean, woman, pos);
    let tall = (if woman { 66.0 } else { 70.0 } + rng.range(-4.0, 5.0)) as u32;
    let growth = match rng.f32() + 0.10 * good {
        u if u > 0.97 => 3,
        u if u > 0.86 => 2,
        u if u > 0.58 => 1,
        _ => 0,
    };
    let base = crew::BUILDS.len() as f32;
    let heavy = ((tall as f32 - 60.0) * 4.6 + 118.0 + (build.build as f32 - (base - 1.0) / 2.0) * 26.0 + rng.range(-8.0, 9.0)).max(112.0) as u32;
    Person {
        uid, own: names::own(uid as u64 ^ age as u64 * 977, &first, of, says), first, last, woman, age, exp: age.saturating_sub(22), town: names::town(rng), school: names::school(rng), tall, heavy, pos,
        number: 0, bones: None, spec: body_for(pos, rng), look: build, character, party: 0, temper: c.temper, growth, xp: 0, top, gap,
        mood: std::array::from_fn(|i| 50.0 + c.bias[i] * 6.0 + rng.range(-5.0, 5.0)), form: rng.range(-0.3, 0.3), worn: [0.0; ZONES],
        club: None, last_club: None, deal: Deal::default(), captain: false, block: false, prospect: false, retired: false, season: Line::default(), days: Vec::new(), career: Vec::new(),
        notes: Vec::new(), trace: Vec::new(), honors: Vec::new(), drafted: [0; 3],
    }
}

/// A number nobody in `taken` has, out of those their position usually wears.
pub fn number(pos: Pos, taken: &[u32], rng: &mut Rng) -> u32 {
    let (lo, hi) = [(1, 19), (20, 39), (30, 49), (10, 19), (80, 89), (70, 79), (60, 69), (50, 64), (90, 99), (90, 99), (40, 59), (50, 59), (20, 39), (20, 39), (30, 49), (1, 9), (1, 9)][pos as usize];
    let mut n = lo + (rng.next_u64() % (hi - lo + 1) as u64) as u32;
    for _ in 0..99 {
        if !taken.contains(&n) {
            return n;
        }
        n = n % 99 + 1;
    }
    n
}
