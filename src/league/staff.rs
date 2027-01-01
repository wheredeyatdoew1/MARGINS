//! The front office: a general manager and four coaches to a club, what they believe in, how they get along, and what
//! they make of the people they have. This is where gaps shrink: a coach makes somebody steadier, never better, and no
//! steadier than the coach is good. Only their age moves a ceiling.

use super::names;
use super::people::{MOT, Note, Person, Pos, Voice};
use crate::crew::{Look, POLO, TIE};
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

/// What somebody is like, for good: how far they listen, how long they hold a grudge, how soon they change their mind.
pub struct Temperament {
    pub name: &'static str,
    pub is: [f32; 3],
}
pub const TEMPERAMENTS: [Temperament; 8] = [
    Temperament { name: "HARDHEADED", is: [0.20, 0.85, 0.10] },
    Temperament { name: "COLLABORATIVE", is: [0.85, 0.25, 0.55] },
    Temperament { name: "CALCULATING", is: [0.55, 0.40, 0.30] },
    Temperament { name: "IMPULSIVE", is: [0.60, 0.30, 0.80] },
    Temperament { name: "LOYAL", is: [0.75, 0.15, 0.35] },
    Temperament { name: "RUTHLESS", is: [0.45, 0.70, 0.25] },
    Temperament { name: "INSECURE", is: [0.70, 0.60, 0.65] },
    Temperament { name: "STEADY", is: [0.60, 0.30, 0.20] },
];

/// How long somebody like that thinks before a card goes in (0: it lies there already, 1: until the last second).
pub const THINKS: [f32; 8] = [0.35, 0.75, 0.90, 0.05, 0.50, 0.22, 0.98, 0.55];

/// What a manager has an opinion about: the positions in ten groups.
pub const GROUPS: [&str; 10] = ["QUARTERBACK", "BACKS", "RECEIVERS", "TIGHT ENDS", "OFFENSIVE LINE", "DEFENSIVE LINE", "LINEBACKERS", "CORNERS", "SAFETIES", "KICKERS"];
pub fn group(p: Pos) -> usize {
    [0, 1, 1, 2, 3, 4, 4, 4, 5, 5, 6, 6, 7, 8, 8, 9, 9][p as usize]
}

/// Nine words for how two people stand. Nobody is told the number.
pub fn bond(x: f32) -> &'static str {
    const STEPS: [(f32, &str); 8] = [(0.92, "INSEPARABLE"), (0.80, "TRUSTED"), (0.68, "GOOD"), (0.56, "WORKING"), (0.44, "GUARDED"), (0.32, "STRAINED"), (0.20, "COLD"), (0.10, "HOSTILE")];
    STEPS.iter().find(|s| x >= s.0).map_or("BROKEN", |s| s.1)
}
/// Below this a manager doesn't stand behind somebody any longer.
pub const BREAKING_POINT: f32 = 0.20;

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
        Role::Head => &["LETS COORDINATORS RUN IT", "AGGRESSION ON FOURTH DOWN", "PASS OR RUN", "TAKES SHOTS DEEP"],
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
    /// (Before there were three: what they were told to work on.)
    #[serde(default, skip_serializing)]
    pub focus: Option<u8>,
    /// Which of [`TEMPERAMENTS`] (255: kept before they had one).
    #[serde(default = "unset")]
    pub nature: u8,
    /// Of a manager: what each group of positions is worth to them, and what they think of each of the four (0 to 1).
    #[serde(default)]
    pub values: [f32; 10],
    #[serde(default)]
    pub regard: [f32; 4],
    /// Of a head coach: how much they have a hand in the attack, the defense and the kicks; and what they build around
    /// ([`GROUPS`], up to three).
    #[serde(default)]
    pub hands_on: [f32; 3],
    #[serde(default)]
    pub builds: Vec<u8>,
    /// Of a coordinator: the traits that get all of their time (up to three), and whom they work with.
    #[serde(default)]
    pub works: Vec<u8>,
    #[serde(default)]
    pub projects: Vec<Project>,
    /// Why they were hired.
    pub why: String,
    /// What they look like (`made` 0: nobody has said, and it comes from who they are), the way they stand at their desk
    /// ([`POSES`], counted from 1; 0: as somebody of their temperament does) and what their office is ([`OFFICES`], the same).
    #[serde(default)]
    pub look: Look,
    #[serde(default)]
    pub pose: u8,
    #[serde(default)]
    pub office: u8,
    /// How they are spoken of, and what somebody has written about them (empty: as it is told).
    #[serde(default)]
    pub says: String,
    #[serde(default)]
    pub bio: String,
    /// What they have won.
    #[serde(default)]
    pub honors: Vec<Note>,
}

/// How somebody can stand at their desk.
pub const POSES: [&str; 12] = [
    "arms crossed", "sitting on the edge", "hands on the desk behind", "worn out", "hands on the hips", "in the pockets",
    "thinking", "coffee", "reading a sheet", "pointing at you", "arms wide", "rubbing the neck",
];
/// And where that is: what somebody of each temperament has made of their office, and the two places outside.
pub const OFFICES: [&str; 10] = ["bunker", "open room", "data room", "the mess", "trophy room", "top floor", "store room", "film room", "camp by day", "camp at night"];
pub const CAMP: usize = 8;

fn unset() -> u8 {
    255
}

/// Somebody a coordinator works with, for so many weeks now.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct Project {
    pub uid: u32,
    pub weeks: u32,
}

/// From nothing, not from the last one's standing.
pub const FRESH: f32 = 0.55;
/// How they stand when a league begins, in the order of [`ROLES`].
pub const FIRST: [f32; 5] = [1.0, 0.60, 0.55, 0.55, 0.50];
/// How many traits of theirs somebody can put first.
pub const CHOSEN: usize = 3;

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
        let mut c = Coach {
            first, last, woman, age, town: names::town(rng), years: (age - 30).min(2 + (rng.f32() * 24.0) as u32), before: names::one(rng, &BEFORE).into(), role, belief, is, at_once: 1 + (rng.next_u64() % 6) as u32, dials, stands: FRESH, overruled: 0, since: year, focus: None, why: String::new(),
            nature: 255, values: [0.5; 10], regard: [0.5; 4], hands_on: [0.0; 3], builds: Vec::new(), works: Vec::new(), projects: Vec::new(),
            look: Look::default(), pose: 0, office: 0, says: String::new(), bio: String::new(), honors: Vec::new(),
        };
        c.settles_in(rng);
        c
    }

    /// Everything about them that hangs on what they are like, for somebody new or kept before there was any of it.
    pub fn settles_in(&mut self, rng: &mut Rng) {
        if self.nature != 255 {
            return;
        }
        self.nature = (rng.next_u64() % TEMPERAMENTS.len() as u64) as u8;
        let t = self.temperament().is;
        match self.role {
            Role::Manager => {
                for (k, x) in [LISTENS, GRUDGE, CHANGES].into_iter().zip(t) {
                    self.is[k] = (x + rng.range(-0.05, 0.05)).clamp(0.02, 0.98);
                }
                self.values_again(rng);
                self.regard = std::array::from_fn(|_| rng.range(0.2, 0.95));
            }
            Role::Head => {
                self.hands_on = std::array::from_fn(|_| (0.5 * (rng.f32() + rng.f32())).clamp(0.03, 0.97));
                for _ in 0..3 {
                    let g = (rng.next_u64() % GROUPS.len() as u64) as u8;
                    if rng.f32() < 0.75 && !self.builds.contains(&g) {
                        self.builds.push(g);
                    }
                }
            }
            r => {
                // (Whoever changes their mind soon doesn't stay with anybody for long.)
                self.is[STICKS] = (0.55 * self.is[STICKS] + 0.45 * (1.0 - t[2])).clamp(0.05, 0.98);
                let all = beat(r);
                self.works = self.focus.take().filter(|f| all.contains(&(*f as usize))).into_iter().collect();
                while self.works.len() < CHOSEN {
                    let k = all[(rng.next_u64() % all.len() as u64) as usize] as u8;
                    if !self.works.contains(&k) {
                        self.works.push(k);
                    }
                }
            }
        }
    }
    /// What a manager with this belief thinks positions are worth.
    pub fn values_again(&mut self, rng: &mut Rng) {
        const USUAL: [f32; 10] = [0.66, 0.44, 0.54, 0.44, 0.52, 0.55, 0.46, 0.54, 0.46, 0.26];
        let likes = self.belief().likes;
        self.values = std::array::from_fn(|g| {
            let up = if likes.iter().any(|p| group(*p) == g) { 0.28 } else { -0.02 };
            (USUAL[g] + up + rng.range(-0.24, 0.24)).clamp(0.02, 0.98)
        });
    }
    pub fn temperament(&self) -> &'static Temperament {
        &TEMPERAMENTS[self.nature as usize % TEMPERAMENTS.len()]
    }
    /// What a position is worth to a manager (0 to 1).
    pub fn value(&self, p: Pos) -> f32 {
        self.values[group(p)]
    }
    /// How small a gap can get with them, whatever they do: a bad one leaves everybody a gamble.
    pub fn least(&self) -> f32 {
        4.0 + 15.0 * (1.0 - self.is[QUALITY])
    }
    /// The traits there are for them to work on.
    pub fn beat(&self) -> &'static [usize] {
        beat(self.role)
    }

    pub fn name(&self) -> String {
        format!("{} {}", self.first, self.last).trim_end().to_uppercase()
    }
    /// What most people call them: their last name, or the first where that is all there is.
    pub fn short(&self) -> &str {
        if self.last.is_empty() { &self.first } else { &self.last }
    }
    /// A number that is theirs.
    pub fn number(&self) -> u64 {
        self.town.bytes().chain(self.first.bytes()).chain(self.last.bytes()).fold(0x7374_6166_6601 ^ self.role as u64, |h, b| h.wrapping_mul(0x100_0000_01b3) ^ b as u64)
    }
    /// What they look like.
    pub fn looks(&self) -> Look {
        if self.look.made > 0 { self.look } else { self.drawn() }
    }
    /// How they look if nobody says otherwise: like anybody, in the clothes of somebody who works beside the field, and
    /// their age shows in their hair.
    pub fn drawn(&self) -> Look {
        let n = self.number();
        let u = |by: u32| (n.wrapping_mul(0x9e37_79b9_7f4a_7c15).rotate_left(by) >> 48) as u32 % 100;
        let mut l = Look::fresh(n, self.woman, (u(3) % 3) as u8, (u(11) % 8) as u8);
        l.cut = match self.role {
            Role::Manager => [TIE, TIE, TIE, 5][u(19) as usize % 4],
            Role::Head => [TIE, POLO, POLO, 2, 5][u(19) as usize % 5],
            _ => [POLO, POLO, POLO, 2, 0, TIE][u(19) as usize % 6],
        };
        l.gear = if self.role != Role::Manager && u(27) < 28 { 0 } else { 3 };
        let grey = (self.age as i32 - 42) * 4;
        if (u(35) as i32) < grey {
            (l.tint, l.dip) = (if u(41) < 50 { 7 } else { 6 }, 0);
        } else if self.age > 40 && l.tint > 5 && u(47) < 70 {
            (l.tint, l.dip) = ([0, 0, 1, 1, 2, 3][u(53) as usize % 6], 0);
        }
        // (Glasses come with the years.)
        if l.wear == 0 && (u(57) as i32) < (self.age as i32 - 34) {
            l.wear = 1 + (u(5) % 2) as u8;
        }
        l
    }
    /// Which of the four tempers of a pilot ([`crate::temper::NAMES`]) is nearest to what they are like.
    pub fn temper(&self) -> u32 {
        [1, 0, 0, 3, 0, 1, 3, 0][self.nature as usize % 8]
    }
    /// How they talk.
    pub fn voice(&self) -> Voice {
        use Voice::*;
        [Blunt, Steady, Blunt, Hot, Steady, Brash, Hedging, Steady][self.nature as usize % 8]
    }
    /// How they stand at their desk ([`POSES`]).
    pub fn stands_like(&self) -> usize {
        if self.pose > 0 {
            return (self.pose as usize - 1) % POSES.len();
        }
        const OWN: [[usize; 3]; 8] = [[0, 4, 9], [1, 10, 7], [6, 8, 0], [10, 9, 1], [2, 7, 5], [0, 5, 4], [11, 3, 8], [2, 0, 7]];
        // (A long career, or a manager who has had enough of them, and one can tell.)
        if self.role != Role::Manager && self.stands < 0.40 {
            return 3;
        }
        OWN[self.nature as usize % 8][(self.number() >> 21) as usize % 3]
    }
    /// Which office is theirs ([`OFFICES`]): some are never found inside.
    pub fn sits_in(&self) -> usize {
        if self.office > 0 {
            return (self.office as usize - 1) % OFFICES.len();
        }
        let out = matches!(self.role, Role::Head | Role::Offense | Role::Defense | Role::Special) && (self.number() >> 33) % 100 < 24;
        if out { CAMP + (self.number() >> 45) as usize % 2 } else { self.nature as usize % 8 }
    }
    /// How they are spoken of.
    pub fn said(&self) -> &str {
        if self.says.is_empty() { names::THEY } else { &self.says }
    }
    pub fn belief(&self) -> &'static Belief {
        let l = beliefs(self.role);
        &l[self.belief as usize % l.len()]
    }
    /// Whether they would lose their job if the season ended now, as far as anybody can tell.
    pub fn at_risk(&self) -> bool {
        self.stands < 0.35
    }

    // ---- What moves how they stand with the manager ----
    fn moves(&mut self, by: f32) {
        self.stands = (self.stands + by).clamp(0.0, 1.0);
    }
    /// They worked with people a manager thinks this much of (0.5: all the same to them). Being ignored costs more than
    /// agreeing earns, and somebody whose judgement isn't rated hardly moves it at all.
    pub fn worked_with(&mut self, gm: &Coach, worth: f32) {
        let d = worth - 0.5;
        let by = if d > 0.0 { d * 0.22 } else { d * 0.36 };
        self.moves(by * (0.4 + 0.6 * gm.regard[(self.role as usize).clamp(1, 4) - 1]));
    }
    /// They were overruled, a little (0) or altogether (1). It never does any good; it costs most under somebody who
    /// remembers everything.
    pub fn overrule(&mut self, gm: &Coach, how: f32) {
        self.overruled += 1;
        self.moves(-(0.05 + 0.10 * how) * (0.5 + gm.is[GRUDGE]));
    }
    /// Their advice was taken, and it worked or it didn't.
    pub fn advised(&mut self, worked: bool) {
        self.moves(if worked { 0.055 } else { -0.030 });
    }
    /// How the season goes, for the one it is judged by: how many are won, out of how many.
    pub fn results(&mut self, gm: &Coach, won: f32, played: u32) {
        let expected = 0.38 + 0.24 * (1.0 - gm.is[PATIENCE]);
        self.moves((won - expected) * 0.10 * (played as f32 / 8.0).min(1.4));
    }
    /// With time everything creeps back to what people can work with.
    pub fn settle(&mut self, gm: &Coach) {
        self.stands += (0.55 + 0.10 * (gm.is[LISTENS] - 0.5) - self.stands) * 0.004;
    }

    /// Whether they are let go when the season is over, and why. A head coach answers for the season; the others for how
    /// they get along, because what they did can't be told from what the head coach did.
    pub fn is_out(&self, gm: &Coach, won: f32) -> Option<&'static str> {
        let faith = if self.stands < BREAKING_POINT { 0.75 } else if self.stands < 0.35 { 0.35 } else { 0.0 };
        let season = if self.role != Role::Head { 0.0 } else if won < 0.30 { 0.45 } else if won < 0.42 { 0.22 } else if won > 0.60 { -0.40 } else { 0.0 };
        let danger = faith + season + (0.5 - gm.is[PATIENCE]) * 0.5;
        (danger > 0.25).then(|| if season > faith { "THE RESULTS WEREN'T THERE" } else if self.overruled > 2 { "THEY COULDN'T AGREE ON ANYTHING" } else if faith > 0.0 { "THE MANAGER HAD LOST FAITH" } else { "THE MANAGER RAN OUT OF PATIENCE" })
    }

    /// Another trait of theirs to put first, or one less; the oldest makes room.
    pub fn puts_first(&mut self, k: u8) -> bool {
        if let Some(i) = self.works.iter().position(|w| *w == k) {
            self.works.remove(i);
            return false;
        }
        if self.works.len() >= CHOSEN {
            self.works.remove(0);
        }
        self.works.push(k);
        true
    }
}

/// What a coordinator works on: the traits of their side of the ball.
fn beat(r: Role) -> &'static [usize] {
    match r {
        Role::Offense => &[POWER, ACCURACY, RELEASE, HANDS, ROUTES, BLOCKING, AGILITY, SPEED, STRENGTH, AWARENESS, VISION, SECURITY, TUP],
        Role::Defense => &[TACKLING, COVERAGE, RUSH, AWARENESS, INTELLIGENCE, SPEED, AGILITY, STRENGTH],
        Role::Special => &[KICK_POWER, KICK_ACCURACY, SPEED, TACKLING, AWARENESS, TUP],
        _ => &[],
    }
}

/// Whom the kicks take away from the others now and then.
const BORROWED: [Pos; 8] = [Pos::Receiver, Pos::Runner, Pos::Corner, Pos::Free, Pos::Strong, Pos::Outside, Pos::Middle, Pos::Tight];

/// Somebody who was worked with this week: on what most, by how much their gap there is smaller, and since when.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct Worked {
    pub uid: u32,
    pub trait_: u8,
    pub by: f32,
    pub role: Role,
    #[serde(default)]
    pub weeks: u32,
}

/// How much there still is to do for somebody with these traits under a coach who gets nobody below `least`.
fn room(p: &Person, list: &[usize], least: f32) -> f32 {
    let w = p.pos.weights();
    let (mut sum, mut all) = (0.0, 0.0);
    for (k, x) in w.iter().filter(|x| list.contains(&x.0)) {
        sum += (p.gap[*k] - least).max(0.0) * x;
        all += x;
    }
    if all > 0.0 { sum / all } else { 0.0 }
}

/// A week of coaching for one club. Each coordinator goes on with whom they had, or looks for somebody with more to do,
/// as many at a time as they can; then gaps shrink, from below: the bad days get better.
pub fn week(staff: &mut [Coach], people: &mut [&mut Person], rng: &mut Rng) -> Vec<Worked> {
    let mut out = Vec::new();
    let head = &staff[Role::Head as usize];
    // (What a head coach adds by being there, for each part of the squad: nothing, if they stay away.)
    let lift = head.hands_on.map(|h| h * head.is[DEVELOPS]);
    let builds = head.builds.clone();
    for r in [Role::Offense, Role::Defense, Role::Special] {
        let unit = r as usize - Role::Offense as usize;
        let c = &mut staff[r as usize];
        let (list, least) = (c.beat(), c.least());
        let extra = r == Role::Special && rng.f32() < 0.10;
        let theirs = |p: &Person| p.pos.unit() == unit || extra && BORROWED.contains(&p.pos);
        // Whoever is still here and has something left to learn, if they stick with it.
        let sticks = c.is[STICKS];
        let mut kept: Vec<Project> = Vec::new();
        for q in std::mem::take(&mut c.projects) {
            let goes_on = people.iter().any(|p| p.uid == q.uid && room(p, list, least) > 0.3);
            if goes_on && rng.f32() < 0.55 + 0.45 * sticks && kept.len() < c.at_once as usize {
                kept.push(q);
            }
        }
        let mut all: Vec<(f32, u32)> = people.iter().filter(|p| theirs(p) && !kept.iter().any(|q| q.uid == p.uid)).map(|p| {
            let around = if builds.contains(&(group(p.pos) as u8)) { 1.2 } else { 1.0 };
            (room(p, list, least) * around * (1.0 + (1.0 - c.is[JUDGE]) * rng.range(-0.5, 0.5)), p.uid)
        }).filter(|x| x.0 > 0.3).collect();
        all.sort_by(|a, b| b.0.total_cmp(&a.0).then(a.1.cmp(&b.1)));
        for (_, uid) in all {
            if kept.len() >= c.at_once as usize {
                break;
            }
            kept.push(Project { uid, weeks: 0 });
        }
        let skill = 0.65 * c.is[DEVELOPS] + 0.35 * c.is[QUALITY];
        let strength = (skill + lift[unit]).min(1.25);
        for q in &mut kept {
            q.weeks += 1;
            let Some(p) = people.iter_mut().find(|p| p.uid == q.uid) else { continue };
            let will = 0.7 + 0.6 * p.mood[MOT] / 100.0;
            let mut most = (0.0f32, list[0]);
            for (k, _) in p.pos.weights().iter().filter(|x| list.contains(&x.0)) {
                let s = strength * if c.works.contains(&(*k as u8)) { 1.0 } else { 0.32 };
                let by = (0.16 + 0.34 * s) * rng.range(0.7, 1.3) + 0.10 + 0.22 * s;
                let by = (by * (0.6 + 0.8 * c.is[SHRINKS]) * will).min(p.gap[*k] - least).max(0.0);
                p.gap[*k] -= by;
                if by > most.0 {
                    most = (by, *k);
                }
            }
            out.push(Worked { uid: p.uid, trait_: most.1 as u8, by: most.0, role: r, weeks: q.weeks });
        }
        c.projects = kept;
    }
    out
}

/// By how much the eyes on somebody are off (points): their own coordinator's, who sees them every day, or a manager's.
/// The more they have played, the less is left to guess; never nothing.
pub fn blur(staff: Option<&[Coach]>, own: bool, p: &Person) -> f32 {
    let eye = match staff {
        None => 0.5,
        Some(s) if own => { let c = &s[Role::Offense as usize + p.pos.unit()]; 0.5 * c.is[JUDGE] + 0.5 * c.is[QUALITY] }
        Some(s) => s[0].is[EYE].max(0.85 * s[Role::Head as usize].is[JUDGE]),
    };
    let film = p.film() as f32 * if own { 1.0 } else { 0.6 };
    (10.5 - 7.5 * eye) * (0.20 + 0.80 / (1.0 + film / 320.0))
}
