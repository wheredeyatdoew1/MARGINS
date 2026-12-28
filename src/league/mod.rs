//! The league: clubs and their people, a calendar that goes by days, and everything that happens to them between
//! two games. It runs by itself from the first day to the last; whoever wants to can take over a club.
//!
//! Everything random is drawn from a stream of its own (the league's seed, the year, the week, the day and what it is
//! for), so the same league goes the same way until somebody does something else in it. Nobody is ever deleted: whoever
//! is let go is in the pool, and may be signed by anybody tomorrow.

pub mod book;
pub mod crowd;
pub mod fixture;
pub mod market;
pub mod names;
pub mod notebook;
pub mod people;
pub mod press;
pub mod record;
pub mod sim;
pub mod staff;
pub mod talk;

use crate::forge::{Paint, SQUADS};
use crate::crew::{Look, Suit};
use crate::stage::CLUBS;
use crate::wear;
use people::{Day, Deal, Line, Note, Person, Pos, Uid, Year};
use record::{Snap, Totals};
use russet_core::components::Rng;
use serde::{Deserialize, Serialize};
use staff::{Coach, ROLES, Worked};
use std::collections::BTreeMap;
use std::path::PathBuf;

/// The places of a side, as the match has them ([`crate::seven::Place::which`]), and who sits behind them.
pub const PLACES: [Pos; 11] = [Pos::Line, Pos::Line, Pos::Runner, Pos::Passer, Pos::Receiver, Pos::Receiver, Pos::Receiver, Pos::Line, Pos::Line, Pos::Line, Pos::Tight];
pub const BENCH: [Pos; 4] = [Pos::Line, Pos::Runner, Pos::Passer, Pos::Receiver];
/// So many are dressed for a game.
pub const DRESSED: usize = 15;

pub const HALVES: [&str; 2] = ["TIDE", "DUNE"];
/// Which half of the league a club is in.
pub fn half(club: u8) -> usize {
    (club >= 4) as usize
}

// The year, by weeks.
pub const REGULAR: u32 = 10;
pub const SEMIS: u32 = 11;
pub const FINAL: u32 = 12;
pub const DRAMA: u32 = 13;
pub const FREE: u32 = 14;
pub const DRAFT: u32 = 15;
pub const CAMP: u32 = 16;
/// A week begins on a Tuesday, when everything that comes of the last one is known.
pub const DAYS: [&str; 7] = ["TUESDAY", "WEDNESDAY", "THURSDAY", "FRIDAY", "SATURDAY", "SUNDAY", "MONDAY"];
const THURSDAY: u32 = 2;
const SUNDAY: u32 = 5;
const MONDAY: u32 = 6;

pub fn week_name(week: u32) -> String {
    match week {
        SEMIS => "HALF FINALS".into(),
        FINAL => "THE FINAL".into(),
        DRAMA => "DRAMA".into(),
        FREE => "FREE AGENCY".into(),
        DRAFT => "THE DRAFT".into(),
        CAMP => "TRAINING CAMP".into(),
        w => format!("WEEK {w}"),
    }
}

/// What the league changes about itself, once a year at most.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Rules {
    /// Millions a club may pay in a year, and the least anybody gets.
    pub cap: f32,
    pub least: f32,
    pub roster: u32,
    /// Until the end of which week trades are allowed.
    pub deadline: u32,
    pub rounds: u32,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Club {
    /// Which one of [`CLUBS`].
    pub id: u8,
    pub men: Vec<Uid>,
    pub staff: Vec<Coach>,
    /// The fifteen for the next game; `own`: a person set it, and it stays as long as it can.
    pub fifteen: Vec<Uid>,
    pub own: bool,
    /// What its coaches did last week.
    pub worked: Vec<Worked>,
    /// What its uniform was changed to.
    #[serde(default)]
    pub kit: Option<Kit>,
}

/// A uniform: the paint of a club's units, and its pilots' suits (none: the same colours).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct Kit {
    pub paint: Paint,
    pub suit: Option<Suit>,
}

impl Kit {
    /// What a club has worn from the start.
    pub fn first(club: u8) -> Kit {
        Kit { paint: Paint::club(club as usize, false), suit: None }
    }
    pub fn suit(&self) -> Suit {
        self.suit.unwrap_or(Suit([self.paint.base, self.paint.second, self.paint.third]))
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum Stage {
    Regular,
    Semi,
    Final,
}

/// What was known before a game: how strong scouts take each side for (home, away), and how likely home was to win.
#[derive(Debug, Clone, Copy, PartialEq, Default, Serialize, Deserialize)]
pub struct Odds {
    pub strong: [f32; 2],
    pub home: f32,
}

/// What is left of a game once it is over.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Played {
    pub score: [u32; 2],
    /// It was on the field, not only worked out.
    pub real: bool,
    pub odds: Odds,
    pub who: [Vec<Uid>; 2],
    pub snaps: Vec<Snap>,
    pub lines: BTreeMap<Uid, Line>,
    pub totals: [Totals; 2],
    /// Whoever won it for them, and whoever is blamed.
    pub star: Uid,
    pub goat: Uid,
    /// Who went out hurt, and what it was ([`wear::NAMES`]).
    pub hurt: Vec<(Uid, u8)>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Game {
    /// Its number, never the same again.
    pub id: u32,
    pub year: u32,
    pub week: u32,
    pub day: u32,
    pub stage: Stage,
    pub home: u8,
    pub away: u8,
    pub played: Option<Played>,
}

impl Game {
    pub fn has(&self, club: u8) -> bool {
        self.home == club || self.away == club
    }
    pub fn foe(&self, club: u8) -> u8 {
        if self.home == club { self.away } else { self.home }
    }
    /// Which side a club is (0: home).
    pub fn side(&self, club: u8) -> usize {
        (self.home != club) as usize
    }
    pub fn clubs(&self) -> [u8; 2] {
        [self.home, self.away]
    }
    pub fn winner(&self) -> Option<u8> {
        let s = self.played.as_ref()?.score;
        (s[0] != s[1]).then(|| if s[0] > s[1] { self.home } else { self.away })
    }
}

/// How a club stands.
#[derive(Debug, Clone, Copy, PartialEq, Default, Serialize, Deserialize)]
pub struct Row {
    pub club: u8,
    pub won: u32,
    pub lost: u32,
    pub tied: u32,
    pub made: u32,
    pub allowed: u32,
    /// Within its own half of the league.
    pub half: [u32; 2],
    /// Won (or lost, below 0) in a row.
    pub streak: i32,
}

impl Row {
    pub fn rate(&self) -> f32 {
        let n = self.won + self.lost + self.tied;
        if n == 0 { 0.5 } else { (self.won as f32 + 0.5 * self.tied as f32) / n as f32 }
    }
    pub fn text(&self) -> String {
        if self.tied > 0 { format!("{}-{}-{}", self.won, self.lost, self.tied) } else { format!("{}-{}", self.won, self.lost) }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum Kind {
    Signed,
    Cut,
    Trade,
    Hired,
    Fired,
    Retired,
    Hurt,
    Back,
    Honor,
    Rule,
    Drafted,
    Result,
}
impl Kind {
    pub fn name(self) -> &'static str {
        ["SIGNED", "RELEASED", "TRADE", "HIRED", "FIRED", "RETIRED", "INJURY", "RETURNS", "HONOR", "RULE CHANGE", "DRAFTED", "RESULT"][self as usize]
    }
}

/// One line of what has happened.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Wire {
    pub year: u32,
    pub week: u32,
    pub day: u32,
    pub kind: Kind,
    pub club: Option<u8>,
    pub uid: Uid,
    pub text: String,
}

/// Somebody who went from one club to another, or to none.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct Move {
    pub year: u32,
    pub week: u32,
    pub kind: Kind,
    pub uid: Uid,
    pub from: Option<u8>,
    pub to: Option<u8>,
}

/// A year that is over.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Season {
    pub year: u32,
    pub champion: u8,
    pub second: u8,
    /// Every club, from first to last.
    pub table: Vec<Row>,
    /// Home, away, points, and which week.
    pub games: Vec<([u8; 2], [u32; 2], u32)>,
    pub honors: Vec<(String, Uid)>,
}

/// The right to choose somebody: which year and round, whose it was and whose it is.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct Pick {
    pub year: u32,
    pub round: u32,
    pub from: u8,
    pub owner: u8,
}

/// A draft that goes on: the picks in order, and who was taken with those that are over.
#[derive(Debug, Clone, PartialEq, Default, Serialize, Deserialize)]
pub struct DraftRoom {
    pub order: Vec<Pick>,
    pub taken: Vec<Uid>,
    /// What the rooms are saying.
    pub talk: Vec<(u8, String)>,
}

/// Somebody wants something of whoever runs a club.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Offer {
    pub from: u8,
    /// What they want, and what they give for it.
    pub wants: Vec<Uid>,
    pub gives: Vec<Uid>,
    pub week: u32,
    pub text: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct League {
    pub version: u32,
    pub seed: u64,
    pub year: u32,
    pub week: u32,
    pub day: u32,
    pub rules: Rules,
    /// Somebody's number is their place here, counted from 1.
    pub people: Vec<Person>,
    pub clubs: Vec<Club>,
    pub games: Vec<Game>,
    pub past: Vec<Season>,
    pub wire: Vec<Wire>,
    /// The latest of them at the end, no more than [`MOVES`].
    #[serde(default)]
    pub moves: Vec<Move>,
    pub picks: Vec<Pick>,
    pub draft: DraftRoom,
    /// The best of each week: whose it is, and which week.
    pub weekly: Vec<(u32, u32, [Uid; 2])>,
    /// The club a person runs, if any, and what is on their desk.
    pub you: Option<u8>,
    pub offers: Vec<Offer>,
    /// What they have offered free agents: who, how much and for how long.
    pub bids: Vec<(Uid, Deal)>,
    next_game: u32,
}

/// What a day brought.
#[derive(Debug, Clone, Default)]
pub struct Report {
    /// Games played, by number.
    pub games: Vec<u32>,
    pub new_week: bool,
    pub new_year: bool,
}

const VERSION: u32 = 1;
const MOVES: usize = 80;

impl League {
    // ---- Who is who ----
    pub fn p(&self, u: Uid) -> &Person {
        &self.people[(u as usize).clamp(1, self.people.len()) - 1]
    }
    pub fn p_mut(&mut self, u: Uid) -> &mut Person {
        let n = self.people.len();
        &mut self.people[(u as usize).clamp(1, n) - 1]
    }
    pub fn club(&self, c: u8) -> &Club {
        &self.clubs[c as usize % self.clubs.len()]
    }
    pub fn men(&self, c: u8) -> impl Iterator<Item = &Person> {
        self.club(c).men.iter().map(|u| self.p(*u))
    }
    pub fn pool(&self) -> impl Iterator<Item = &Person> {
        self.people.iter().filter(|p| p.club.is_none() && !p.prospect && !p.retired)
    }
    pub fn prospects(&self) -> impl Iterator<Item = &Person> {
        self.people.iter().filter(|p| p.prospect)
    }
    pub fn game(&self, id: u32) -> Option<&Game> {
        self.games.iter().find(|g| g.id == id)
    }
    /// A stream of its own for `what`, on this day.
    pub fn dice(&self, what: &str, k: u64) -> Rng {
        Rng::stream(self.seed ^ ((self.year as u64) << 40) ^ ((self.week as u64) << 34) ^ ((self.day as u64) << 30) ^ k.wrapping_mul(0x9e37_79b9), what)
    }
    pub fn payroll(&self, c: u8) -> f32 {
        self.men(c).map(|p| p.deal.pay).sum()
    }
    pub fn space(&self, c: u8) -> f32 {
        self.rules.cap - self.payroll(c)
    }
    /// By how much a club's scouts are off; whoever runs none sees what an ordinary scout sees.
    pub fn blur(&self, c: Option<u8>) -> f32 {
        c.map_or(5.0, |c| staff::blur(&self.club(c).staff))
    }
    /// The eyes whoever looks at the league sees through.
    pub fn eyes(&self) -> f32 {
        self.blur(self.you)
    }

    pub fn tell(&mut self, kind: Kind, club: Option<u8>, uid: Uid, text: impl Into<String>) {
        self.wire.push(Wire { year: self.year, week: self.week, day: self.day, kind, club, uid, text: text.into() });
    }

    /// Somebody has gone from one club to another (or to none).
    pub(crate) fn went(&mut self, kind: Kind, uid: Uid, from: Option<u8>, to: Option<u8>) {
        self.moves.push(Move { year: self.year, week: self.week, kind, uid, from, to });
        if self.moves.len() > MOVES {
            self.moves.remove(0);
        }
    }

    /// What a club wears now; whoever has none wears grey.
    pub fn kit(&self, club: Option<u8>) -> Kit {
        club.map_or(Kit { paint: people::BARE, suit: None }, |c| self.club(c).kit.unwrap_or(Kit::first(c)))
    }

    // ---- The first day ----
    /// A new league: every club with the robots it has always had, two more, a front office, and a pool of those
    /// nobody has taken yet.
    pub fn found(seed: u64) -> League {
        let mut l = League {
            version: VERSION, seed, year: 1, week: 1, day: 0,
            rules: Rules { cap: 100.0, least: 0.7, roster: 18, deadline: 7, rounds: 3 },
            people: Vec::new(), clubs: Vec::new(), games: Vec::new(), past: Vec::new(), wire: Vec::new(), moves: Vec::new(), picks: Vec::new(), draft: DraftRoom::default(),
            weekly: Vec::new(), you: None, offers: Vec::new(), bids: Vec::new(), next_game: 1,
        };
        let mut rng = Rng::stream(seed, "founding");
        for c in 0..CLUBS.len() as u8 {
            let mut men = Vec::new();
            // (Who fills which place, from the heaviest to the lightest: [`crate::play::robot`].)
            let mut squad = SQUADS[c as usize].clone();
            squad[..7].sort_by_cached_key(|(_, s)| -(crate::forge::size(&crate::forge::build(*s)).mass * 1000.0) as i64);
            let places: Vec<Pos> = PLACES.into_iter().chain(BENCH).collect();
            for ((number, spec), pos) in squad.into_iter().zip(places) {
                let mut p = l.somebody(&mut rng, pos, None);
                let (look, temper) = Look::regular(c as usize, number);
                (p.number, p.spec, p.look) = (number, spec, look);
                if p.woman != p.look.woman {
                    p.woman = p.look.woman;
                    p.first = names::person(&mut rng, p.woman).0;
                }
                if let Some(t) = temper {
                    // (Somebody whose nature goes with the temper their pilot has.)
                    p.temper = t;
                    let same: Vec<usize> = (0..people::CHARACTERS.len()).filter(|k| people::CHARACTERS[*k].temper == t).collect();
                    p.character = same[(rng.next_u64() % same.len() as u64) as usize] as u8;
                }
                men.push(l.takes_in(p));
            }
            for pos in [Pos::Receiver, [Pos::Tight, Pos::Runner][c as usize % 2]] {
                let mut p = l.somebody(&mut rng, pos, None);
                let taken: Vec<u32> = men.iter().map(|u| l.p(*u).number).collect();
                p.number = people::number(pos, &taken, &mut rng);
                men.push(l.takes_in(p));
            }
            let staff = ROLES.map(|r| { let mut k = Coach::new(&mut rng, r, 1); k.stands = 0.5 + 0.2 * (rng.f32() - 0.5); k }).to_vec();
            for u in &men {
                let years = 1 + (rng.next_u64() % 4) as u32;
                let by = rng.range(0.72, 1.12);
                let p = l.p_mut(*u);
                (p.club, p.last_club) = (Some(c), Some(c));
                p.deal = Deal { pay: (p.value() * by * 10.0).round() / 10.0, years };
                p.note(1, 0, "FOUNDING MEMBER");
            }
            l.clubs.push(Club { id: c, men, staff, fifteen: Vec::new(), own: false, worked: Vec::new(), kit: None });
        }
        for k in 0..44 {
            let pos = people::ALL[k % people::ALL.len()];
            let good = rng.range(-1.6, -0.2);
            let p = l.somebody(&mut rng, pos, Some(good));
            l.takes_in(p);
        }
        // (Enough for everybody, but not for everything.)
        let most = (0..l.clubs.len() as u8).map(|c| l.payroll(c)).fold(0.0, f32::max);
        l.rules.cap = (most * 1.04 / 5.0).ceil() * 5.0;
        for year in 1..=3 {
            l.new_picks(year);
        }
        l.new_class(&mut rng);
        l.schedule();
        l.set_captains();
        for c in 0..l.clubs.len() as u8 {
            l.set_fifteen(c);
        }
        l
    }

    fn somebody(&self, rng: &mut Rng, pos: Pos, good: Option<f32>) -> Person {
        let good = good.unwrap_or_else(|| 0.75 * (rng.f32() + rng.f32() + rng.f32() + rng.f32() - 2.0) * 1.5);
        let u = rng.f32();
        people::born(0, rng, pos, 22 + (u * u * 13.0) as u32, good)
    }

    /// Somebody gets their number and a place among the people.
    pub(crate) fn takes_in(&mut self, mut p: Person) -> Uid {
        p.uid = self.people.len() as u32 + 1;
        let u = p.uid;
        self.people.push(p);
        u
    }

    fn new_picks(&mut self, year: u32) {
        for round in 1..=self.rules.rounds {
            for c in 0..self.clubs.len().max(CLUBS.len()) as u8 {
                self.picks.push(Pick { year, round, from: c, owner: c });
            }
        }
    }

    /// Those who come out of school this year.
    fn new_class(&mut self, rng: &mut Rng) {
        for k in 0..32 {
            let pos = [Pos::Line, Pos::Receiver, Pos::Runner, Pos::Passer, Pos::Receiver, Pos::Line, Pos::Tight, Pos::Line][k % 8];
            let good = rng.range(-1.5, 0.7) + if rng.f32() < 0.08 { 0.8 } else { 0.0 };
            let age = 21 + (rng.next_u64() % 3) as u32;
            let mut p = people::born(0, rng, pos, age, good);
            // (All of it is still in there somewhere.)
            p.gap.iter_mut().for_each(|g| *g = (*g * 1.25).min(40.0));
            (p.prospect, p.exp) = (true, 0);
            self.takes_in(p);
        }
    }

    fn set_captains(&mut self) {
        for c in 0..self.clubs.len() as u8 {
            if self.men(c).any(|p| p.captain) {
                continue;
            }
            let best = self.men(c).max_by(|a, b| (a.overall() + a.exp as f32 + a.nature().bias[0] * 3.0).total_cmp(&(b.overall() + b.exp as f32 + b.nature().bias[0] * 3.0))).map(|p| p.uid);
            if let Some(u) = best {
                self.p_mut(u).captain = true;
            }
        }
    }

    /// Every club against each of its half twice, and once against each of the other: a different order every year.
    fn schedule(&mut self) {
        let mut rng = self.dice("schedule", 0);
        let mut of: [Vec<u8>; 2] = [(0..4).collect(), (4..8).collect()];
        for h in &mut of {
            shuffle(h, &mut rng);
        }
        let pairs = [[(0, 1), (2, 3)], [(0, 2), (3, 1)], [(0, 3), (1, 2)]];
        let mut weeks: Vec<Vec<[u8; 2]>> = Vec::new();
        for turn in 0..2 {
            for p in pairs {
                weeks.push(of.iter().flat_map(|h| p.map(|(a, b)| if turn == 0 { [h[a], h[b]] } else { [h[b], h[a]] })).collect());
            }
        }
        for k in 0..4 {
            weeks.push((0..4).map(|i| { let (a, b) = (of[0][i], of[1][(i + k) % 4]); if (i + k) % 2 == 0 { [a, b] } else { [b, a] } }).collect());
        }
        shuffle(&mut weeks, &mut rng);
        self.games.clear();
        for (w, mut list) in weeks.into_iter().enumerate() {
            shuffle(&mut list, &mut rng);
            for (g, day) in list.into_iter().zip([THURSDAY, SUNDAY, SUNDAY, MONDAY]) {
                self.new_game(w as u32 + 1, day, Stage::Regular, g);
            }
        }
    }

    fn new_game(&mut self, week: u32, day: u32, stage: Stage, clubs: [u8; 2]) {
        let id = self.next_game;
        self.next_game += 1;
        self.games.push(Game { id, year: self.year, week, day, stage, home: clubs[0], away: clubs[1], played: None });
    }

    // ---- Who plays ----
    /// The fifteen for the next game: whoever is best at each place and can play. What a person has set stays, but for
    /// those who can't.
    pub fn set_fifteen(&mut self, c: u8) {
        let own = self.club(c).own;
        let was = self.club(c).fifteen.clone();
        let men: Vec<Uid> = self.club(c).men.clone();
        let mut left = men.clone();
        let mut out: Vec<Option<Uid>> = vec![None; DRESSED];
        if own {
            for (k, u) in was.iter().enumerate().take(DRESSED) {
                if left.contains(u) && self.p(*u).can_play() {
                    out[k] = Some(*u);
                    left.retain(|x| x != u);
                }
            }
        }
        let places: Vec<Pos> = PLACES.into_iter().chain(BENCH).collect();
        for k in [3, 2, 4, 5, 6, 10, 0, 1, 7, 8, 9, 11, 12, 13, 14] {
            if out[k].is_some() {
                continue;
            }
            let worth = |u: &Uid| {
                let p = self.p(*u);
                let out_ = if p.can_play() { 0.0 } else { -200.0 };
                let tired: f32 = p.worn.iter().sum::<f32>() * 6.0;
                p.at(places[k]) + if p.pos == places[k] { 14.0 } else { 0.0 } + p.form * 2.0 - tired + out_
            };
            if let Some(u) = left.iter().copied().max_by(|a, b| worth(a).total_cmp(&worth(b))) {
                out[k] = Some(u);
                left.retain(|x| *x != u);
            }
        }
        self.clubs[c as usize].fifteen = out.into_iter().flatten().collect();
    }

    /// Two of a club change places, on the word of whoever runs it.
    pub fn swap(&mut self, c: u8, place: usize, with: Uid) {
        let club = &mut self.clubs[c as usize];
        if place >= club.fifteen.len() || !club.men.contains(&with) {
            return;
        }
        let out = club.fifteen[place];
        if let Some(k) = club.fifteen.iter().position(|u| *u == with) {
            club.fifteen[k] = out;
        }
        club.fifteen[place] = with;
        club.own = true;
    }

    /// How strong scouts take a club to be, all in all.
    pub fn strength(&self, c: u8) -> f32 {
        let f = &self.club(c).fifteen;
        let each = [1.0, 1.0, 1.3, 3.2, 1.2, 1.2, 1.0, 1.0, 1.0, 1.0, 1.0];
        let sum: f32 = f.iter().zip(PLACES).zip(each).map(|((u, pos), w)| self.p(*u).at(pos) * w).sum();
        sum / each.iter().take(f.len()).sum::<f32>().max(1.0)
    }

    pub fn odds(&self, home: u8, away: u8) -> Odds {
        // (The same scouts look at both; they are off by a little.)
        let mut rng = Rng::stream(self.seed ^ ((self.year as u64) << 20) ^ ((self.week as u64) << 10) ^ ((home as u64) << 5) ^ away as u64, "odds");
        let s = [home, away].map(|c| self.strength(c) + rng.range(-1.2, 1.2));
        Odds { strong: s, home: 1.0 / (1.0 + (-(s[0] - s[1] + 0.8) * 0.30).exp()) }
    }

    // ---- Games ----
    /// Games of today that haven't been played.
    pub fn today(&self) -> Vec<u32> {
        self.games.iter().filter(|g| g.week == self.week && g.day == self.day && g.played.is_none()).map(|g| g.id).collect()
    }
    /// The next one of a club.
    pub fn next_of(&self, c: u8) -> Option<&Game> {
        self.games.iter().filter(|g| g.played.is_none() && g.has(c)).min_by_key(|g| (g.week, g.day))
    }
    pub fn last_of(&self, c: u8) -> Option<&Game> {
        self.games.iter().filter(|g| g.played.is_some() && g.has(c)).max_by_key(|g| (g.week, g.day))
    }

    fn side(&self, c: u8) -> sim::Side<'_> {
        let club = self.club(c);
        sim::Side::new(club.fifteen.iter().map(|u| self.p(*u)).collect(), &club.staff)
    }

    /// Both clubs of a game have fifteen who can go out.
    pub fn lines_up(&mut self, id: u32) {
        for c in self.game(id).map(|g| g.clubs()).into_iter().flatten() {
            self.enough(c);
            self.set_fifteen(c);
        }
    }

    /// Works a game out without anybody watching. `from`: the rest of one that was left in the middle, and what there
    /// is of it.
    pub fn simulate(&mut self, id: u32, from: Option<(sim::From, Vec<Snap>)>) {
        let Some(g) = self.game(id).filter(|g| g.played.is_none()).cloned() else { return };
        self.lines_up(id);
        let mut rng = self.dice("game", id as u64);
        let who = g.clubs().map(|c| self.club(c).fifteen.clone());
        let (f, before) = from.unwrap_or_else(|| (sim::kick_off(&mut rng), Vec::new()));
        let rest = sim::play(&[self.side(g.home), self.side(g.away)], f, true, &mut rng);
        let real = !before.is_empty();
        let snaps: Vec<Snap> = before.into_iter().chain(rest).collect();
        let mut hurt = Vec::new();
        for u in who.iter().flatten() {
            let on = who.iter().any(|w| w[..11.min(w.len())].contains(u));
            if let Some(z) = sim::wears(self.p_mut(*u), if on { 1.0 } else { 0.25 }, &mut rng) {
                hurt.push((*u, z as u8));
            }
        }
        self.ends(id, who, snaps, hurt, real);
    }

    /// A game that was really played is over. `worn`: how everybody is after it, side by side.
    pub fn played(&mut self, id: u32, who: [Vec<Uid>; 2], snaps: Vec<Snap>, worn: &[[[f32; wear::ZONES]; wear::MOST]; 2]) {
        let mut hurt = Vec::new();
        for (side, men) in who.iter().enumerate() {
            for (k, u) in men.iter().enumerate().take(wear::MOST) {
                let p = self.p_mut(*u);
                let was = p.worn;
                p.worn = worn[side][k];
                if let Some(z) = (0..wear::ZONES).filter(|z| p.worn[*z] >= wear::SEVERE && was[*z] < wear::SEVERE).max_by(|a, b| p.worn[*a].total_cmp(&p.worn[*b])) {
                    hurt.push((*u, z as u8));
                }
            }
        }
        // (Nobody goes home with a tie when it is about everything.)
        let must = self.game(id).is_some_and(|g| g.stage != Stage::Regular) && snaps.last().is_some_and(|s| s.score[0] == s.score[1]);
        let mut snaps = snaps;
        if must && let Some(g) = self.game(id).cloned() {
            let mut rng = self.dice("overtime", id as u64);
            let score = snaps.last().map_or([0; 2], |s| s.score);
            let from = sim::From { score, quarter: 4, left: 0.0, side: 0, at: 50, down: 1, togo: 10, opened: 0 };
            snaps.extend(sim::play(&[self.side(g.home), self.side(g.away)], from, true, &mut rng));
        }
        self.ends(id, who, snaps, hurt, true);
    }

    /// What every game leaves behind, however it was played.
    fn ends(&mut self, id: u32, who: [Vec<Uid>; 2], snaps: Vec<Snap>, hurt: Vec<(Uid, u8)>, real: bool) {
        let Some(g) = self.game(id).cloned() else { return };
        let odds = self.odds(g.home, g.away);
        let score = snaps.last().map_or([0; 2], |s| s.score);
        let lines = record::sums(&snaps, &who);
        let won = if score[0] >= score[1] { 0 } else { 1 };
        let worth = |u: &Uid| lines.get(u).map_or(0.0, |l| l.worth());
        let star = who[won].iter().copied().max_by(|a, b| worth(a).total_cmp(&worth(b))).unwrap_or(0);
        // (Blamed is whoever gave it away; if nobody did, whoever throws for them.)
        let fault = |u: &Uid| lines.get(u).map_or(0.0, |l| 3.0 * l.picked as f32 + 3.0 * l.fum as f32 + 1.2 * l.drops as f32 + 0.5 * l.sacked as f32 - 0.10 * l.worth());
        let goat = who[1 - won].iter().copied().take(11).max_by(|a, b| fault(a).total_cmp(&fault(b))).unwrap_or(0);
        let totals = record::totals(&snaps);
        for (side, c) in g.clubs().into_iter().enumerate() {
            // (Whoever wasn't dressed watched, and that goes into their notebook too.)
            let rest: Vec<Uid> = self.club(c).men.iter().copied().filter(|u| !who[side].contains(u)).collect();
            for (k, u) in who[side].iter().chain(&rest).enumerate() {
                let line = lines.get(u).copied().unwrap_or_default();
                let sore = hurt.iter().find(|h| h.0 == *u).map_or_else(|| self.p(*u).hurt().filter(|h| h.1 > 0.42).map_or(255, |h| h.0 as u8), |h| h.1);
                let day = Day { year: self.year, week: g.week, game: id, club: c, foe: g.foe(c), home: side == 0, score: [score[side], score[1 - side]], line, mood: self.p(*u).mood, sore, started: k < 11 };
                let p = self.p_mut(*u);
                p.season.add(&line);
                p.days.push(day);
                if line.games == 0 {
                    p.form *= 0.8;
                    continue;
                }
                p.xp += (60.0 + line.worth().max(0.0) * 14.0) as u32;
                let good = ((line.worth() - 6.0) / 14.0).clamp(-0.5, 0.8);
                p.form = (p.form * 0.6 + good * 0.7).clamp(-1.0, 1.0);
            }
        }
        for (u, z) in &hurt {
            let (name, club, days) = (self.p(*u).name(), self.p(*u).club, self.p(*u).days_out());
            if days < 3 {
                continue;
            }
            self.tell(Kind::Hurt, club, *u, format!("{name} HURT THE {}. OUT FOR ABOUT {days} DAYS.", wear::SAID[*z as usize % wear::ZONES].to_uppercase()));
            let (y, w) = (self.year, self.week);
            self.p_mut(*u).note(y, w, format!("HURT THE {} AGAINST THE {}", wear::SAID[*z as usize % wear::ZONES].to_uppercase(), CLUBS[g.foe(club.unwrap_or(0)) as usize].name));
        }
        for (side, c) in g.clubs().into_iter().enumerate() {
            let by = score[side] as f32 - score[1 - side] as f32;
            if by != 0.0 {
                let club = &mut self.clubs[c as usize];
                let (gm, rest) = club.staff.split_at_mut(1);
                rest.iter_mut().for_each(|k| k.result(&gm[0], by > 0.0, by.abs()));
            }
        }
        let n = CLUBS[g.home as usize].name.clone();
        let m = CLUBS[g.away as usize].name.clone();
        self.tell(Kind::Result, None, star, format!("{n} {} {m} {}", score[0], score[1]));
        if let Some(q) = self.games.iter_mut().find(|q| q.id == id) {
            q.played = Some(Played { score, real, odds, who, snaps, lines, totals, star, goat, hurt });
        }
    }

    // ---- How things stand ----
    fn row(&self, c: u8, regular: bool) -> Row {
        let mut r = Row { club: c, ..Default::default() };
        let mut list: Vec<&Game> = self.games.iter().filter(|g| g.has(c) && g.played.is_some() && (!regular || g.stage == Stage::Regular)).collect();
        list.sort_by_key(|g| (g.week, g.day));
        for g in list {
            let Some(p) = &g.played else { continue };
            let k = g.side(c);
            let (a, b) = (p.score[k], p.score[1 - k]);
            r.made += a;
            r.allowed += b;
            let own = half(c) == half(g.foe(c));
            if a > b {
                r.won += 1;
                r.half[0] += own as u32;
                r.streak = r.streak.max(0) + 1;
            } else if a < b {
                r.lost += 1;
                r.half[1] += own as u32;
                r.streak = r.streak.min(0) - 1;
            } else {
                r.tied += 1;
                r.streak = 0;
            }
        }
        r
    }

    /// Everybody from first to last, by the regular season.
    pub fn table(&self) -> Vec<Row> {
        let mut t: Vec<Row> = (0..self.clubs.len() as u8).map(|c| self.row(c, true)).collect();
        t.sort_by(|a, b| b.rate().total_cmp(&a.rate()).then(b.half[0].cmp(&a.half[0])).then((b.made as i32 - b.allowed as i32).cmp(&(a.made as i32 - a.allowed as i32))).then(a.club.cmp(&b.club)));
        t
    }
    pub fn table_of(&self, h: usize) -> Vec<Row> {
        self.table().into_iter().filter(|r| half(r.club) == h).collect()
    }
    pub fn record(&self, c: u8) -> Row {
        self.row(c, true)
    }

    /// Whether a club is sure to be among the best two of its half, or sure not to be.
    pub fn fate(&self, c: u8) -> Option<bool> {
        let t = self.table_of(half(c));
        let left = |c: u8| self.games.iter().filter(|g| g.stage == Stage::Regular && g.played.is_none() && g.has(c)).count() as u32;
        let me = t.iter().find(|r| r.club == c)?;
        if (0..self.clubs.len() as u8).all(|c| left(c) == 0) {
            return Some(t.iter().take(2).any(|r| r.club == c));
        }
        let above = t.iter().filter(|r| r.club != c && r.won + left(r.club) >= me.won).count();
        if above < 2 {
            return Some(true);
        }
        let surely = t.iter().filter(|r| r.club != c && r.won > me.won + left(c)).count();
        (surely >= 2).then_some(false)
    }

    /// Clubs by how good they look, not by what they have won: strength, record and who has been beaten.
    pub fn rankings(&self) -> Vec<(u8, f32)> {
        let mut all: Vec<(u8, f32)> = (0..self.clubs.len() as u8).map(|c| {
            let r = self.record(c);
            let n = (r.won + r.lost + r.tied).max(1) as f32;
            (c, self.strength(c) + 9.0 * (r.rate() - 0.5) + 0.12 * (r.made as f32 - r.allowed as f32) / n + 0.5 * r.streak.clamp(-4, 4) as f32)
        }).collect();
        all.sort_by(|a, b| b.1.total_cmp(&a.1));
        all
    }

    // ---- The clock ----
    /// A day goes by: today's games that nobody has played are worked out, and then it is tomorrow.
    pub fn advance(&mut self) -> Report {
        let mut out = Report::default();
        for id in self.today() {
            self.simulate(id, None);
            out.games.push(id);
        }
        self.heal();
        match self.week {
            1..=REGULAR => self.business(),
            FREE => self.free_agency(),
            _ => {}
        }
        self.day += 1;
        if self.day >= DAYS.len() as u32 {
            self.day = 0;
            self.close_week();
            self.week += 1;
            out.new_week = true;
            if self.week > CAMP {
                self.new_year();
                out.new_year = true;
            }
            self.open_week();
        }
        out
    }

    pub fn advance_week(&mut self) -> Report {
        let mut out = Report::default();
        loop {
            let r = self.advance();
            out.games.extend(r.games);
            if r.new_week {
                return Report { new_week: true, new_year: r.new_year, ..out };
            }
        }
    }

    /// Everybody gets better by a day, all over the league.
    fn heal(&mut self) {
        let mut rng = self.dice("heal", 0);
        let mut back = Vec::new();
        for p in self.people.iter_mut().filter(|p| !p.retired) {
            let was = p.can_play();
            let all = p.worn.map(|w| if w > 0.0 { (w - p.mends(w) * rng.range(0.6, 1.4)).max(0.0) } else { 0.0 });
            p.worn = all;
            if !was && p.can_play() && p.club.is_some() {
                back.push((p.uid, p.club, p.name()));
            }
        }
        for (u, c, n) in back {
            self.tell(Kind::Back, c, u, format!("{n} IS BACK AT PRACTICE."));
        }
    }

    /// What the turn of a week does: people get over things, moods move, coaches coach, and the office takes note.
    fn close_week(&mut self) {
        if self.week <= FINAL {
            self.week_honors();
        }
        if self.week <= FINAL {
            for c in 0..self.clubs.len() as u8 {
                self.moods(c);
                self.coaching(c);
                let club = &mut self.clubs[c as usize];
                let (gm, rest) = club.staff.split_at_mut(1);
                rest.iter_mut().for_each(|k| k.settle(&gm[0]));
            }
            for p in self.people.iter_mut().filter(|p| p.club.is_some()) {
                let gap = p.pos.weights().iter().map(|(k, _)| p.gap[*k]).sum::<f32>() / p.pos.weights().len() as f32;
                let mood = p.mood.iter().sum::<f32>() / 3.0;
                p.trace.push([p.overall(), gap, mood]);
            }
        }
        match self.week {
            FINAL => self.close_season(),
            DRAFT => while self.draft_goes_on() { self.draft_pick(None); },
            CAMP => self.camp(),
            _ => {}
        }
        // (Papers are thrown away after a while.)
        let keep = self.wire.len().saturating_sub(900);
        self.wire.drain(..keep);
        self.offers.retain(|o| o.week + 1 >= self.week);
    }

    /// What a new week begins with.
    fn open_week(&mut self) {
        match self.week {
            SEMIS => {
                let t = [self.table_of(0), self.table_of(1)];
                for (h, day) in t.iter().zip([5, 5]) {
                    self.new_game(SEMIS, day, Stage::Semi, [h[0].club, h[1].club]);
                }
            }
            FINAL => {
                let won: Vec<u8> = self.games.iter().filter(|g| g.stage == Stage::Semi).filter_map(|g| g.winner()).collect();
                if let [a, b] = won[..] {
                    let at = if self.record(a).rate() >= self.record(b).rate() { [a, b] } else { [b, a] };
                    self.new_game(FINAL, SUNDAY, Stage::Final, at);
                }
            }
            DRAMA => self.drama(),
            FREE => self.opens_market(),
            DRAFT => self.opens_draft(),
            _ => {}
        }
        for c in 0..self.clubs.len() as u8 {
            self.set_fifteen(c);
        }
    }

    /// The best of the week in each half of the league.
    fn week_honors(&mut self) {
        let mut best = [(0.0f32, 0u32); 2];
        for g in self.games.iter().filter(|g| g.week == self.week) {
            let Some(p) = &g.played else { continue };
            for (side, c) in g.clubs().into_iter().enumerate() {
                for u in &p.who[side] {
                    let w = p.lines.get(u).map_or(0.0, |l| l.worth()) + if g.winner() == Some(c) { 3.0 } else { 0.0 };
                    let b = &mut best[half(c)];
                    if w > b.0 {
                        *b = (w, *u);
                    }
                }
            }
        }
        let who = best.map(|b| b.1);
        if who.contains(&0) && self.week <= REGULAR || who == [0, 0] {
            return;
        }
        self.weekly.push((self.year, self.week, who));
        for (h, u) in who.into_iter().enumerate().filter(|x| x.1 != 0) {
            let (y, w, name, club) = (self.year, self.week, self.p(u).name(), self.p(u).club);
            self.p_mut(u).honors.push(Note { year: y, week: w, text: format!("{} PLAYER OF THE WEEK", HALVES[h]) });
            self.p_mut(u).mood[people::CNF] = (self.p(u).mood[people::CNF] + 5.0).min(98.0);
            self.tell(Kind::Honor, club, u, format!("{name} IS THE {} PLAYER OF THE WEEK.", HALVES[h]));
        }
    }

    /// How everybody of a club feels: what happened to it, the team sheet and the pay packet, and what they are like.
    fn moods(&mut self, c: u8) {
        let mut rng = self.dice("mood", c as u64);
        let last = self.games.iter().find(|g| g.week == self.week && g.has(c) && g.played.is_some()).and_then(|g| g.played.as_ref().map(|p| { let k = g.side(c); (p.score[k] as f32 - p.score[1 - k] as f32, p.lines.clone()) }));
        let r = self.record(c);
        let fifteen = self.club(c).fifteen.clone();
        for u in self.club(c).men.clone() {
            let on = fifteen.iter().take(11).any(|x| *x == u);
            let p = self.p_mut(u);
            let n = p.nature();
            let started = p.days.iter().rev().nth(1).is_some_and(|d| d.started);
            let mut by = [0.0f32; 3];
            if let Some((margin, lines)) = &last {
                let up = if *margin > 0.0 { 1.0 } else if *margin < 0.0 { -1.0 } else { 0.0 };
                by[people::CNF] += up * 2.0 + margin.clamp(-28.0, 28.0) * 0.05;
                by[people::SOC] += up * 1.2;
                let w = lines.get(&u).map_or(0.0, |l| l.worth());
                by[people::CNF] += ((w - 6.0) * 0.35).clamp(-3.0, 5.0) * on as u32 as f32;
            }
            by[people::MOT] += (r.rate() - 0.5) * 2.0;
            // (Whoever has just been dropped trains like it, and the other way round.)
            by[people::MOT] += if on && !started { 2.5 } else if !on && started { -5.0 } else if on { 0.6 } else { -0.8 };
            let fair = p.deal.pay / p.value().max(0.7);
            by[people::MOT] += ((fair - 1.0) * 2.4).clamp(-2.0, 1.4);
            by[people::SOC] += if p.captain { 0.8 } else { 0.0 };
            for (i, by) in by.into_iter().enumerate() {
                let rest = 50.0 + n.bias[i] * 6.0;
                let m = &mut p.mood[i];
                *m += by * (0.6 + 0.5 * n.drift) + rng.range(-3.5, 3.5) * n.drift + (rest - *m) * 0.14 * n.rebound;
                *m = m.clamp(3.0, 98.0);
            }
        }
    }

    fn coaching(&mut self, c: u8) {
        let mut rng = self.dice("coach", c as u64);
        let club = &self.clubs[c as usize];
        let (staff, men) = (club.staff.clone(), club.men.clone());
        let mut all: Vec<&mut Person> = self.people.iter_mut().filter(|p| men.contains(&p.uid)).collect();
        let worked = staff::week(&staff, &mut all, &mut rng);
        // What they have learned from playing.
        for p in all {
            while p.xp >= STEP {
                p.xp -= STEP;
                let w = p.pos.weights();
                let k = w[(rng.next_u64() % w.len() as u64) as usize].0;
                let grows = [0.25, 0.4, 0.7, 1.1][p.growth as usize % 4] * if p.age > 29 { 0.4 } else { 1.0 };
                p.top[k] = (p.top[k] + grows).min(crate::traits::PEAK);
                p.gap[k] = (p.gap[k] - 0.6).max(4.0);
            }
        }
        self.clubs[c as usize].worked = worked;
    }

    /// The year is played: who won it, who was the best in it, and everything goes into the books.
    fn close_season(&mut self) {
        let table = self.table();
        let last = self.games.iter().find(|g| g.stage == Stage::Final);
        let champion = last.and_then(|g| g.winner()).unwrap_or(table[0].club);
        let second = last.map_or(table[1].club, |g| g.foe(champion));
        let best = |f: &dyn Fn(&Person) -> f32| self.people.iter().filter(|p| p.club.is_some() && p.season.games > 0).max_by(|a, b| f(a).total_cmp(&f(b))).map_or(0, |p| p.uid);
        let att = |l: &Line| Line { tackles: 0, sacks: 0, ints: 0, broke_up: 0, forced: 0, fell_on: 0, ..*l }.worth();
        let honors: Vec<(String, Uid)> = vec![
            ("MOST VALUABLE PLAYER".into(), best(&|p| p.season.worth() * (0.7 + 0.6 * self.record(p.club.unwrap_or(0)).rate()))),
            ("ATTACKER OF THE YEAR".into(), best(&|p| att(&p.season))),
            ("DEFENDER OF THE YEAR".into(), best(&|p| p.season.worth() - att(&p.season))),
            ("ROOKIE OF THE YEAR".into(), best(&|p| if p.exp == 0 { p.season.worth() } else { -99.0 })),
        ];
        let year = self.year;
        for (what, u) in &honors {
            if *u == 0 {
                continue;
            }
            self.p_mut(*u).honors.push(Note { year, week: FINAL, text: what.clone() });
            let (name, club) = (self.p(*u).name(), self.p(*u).club);
            self.tell(Kind::Honor, club, *u, format!("{name} IS THE {what}."));
        }
        for u in self.club(champion).men.clone() {
            self.p_mut(u).honors.push(Note { year, week: FINAL, text: "CHAMPION".into() });
        }
        self.tell(Kind::Honor, Some(champion), 0, format!("THE {} {} ARE CHAMPIONS OF SEASON {year}.", CLUBS[champion as usize].town, CLUBS[champion as usize].name));
        let games = self.games.iter().filter_map(|g| g.played.as_ref().map(|p| (g.clubs(), p.score, g.week))).collect();
        self.past.push(Season { year, champion, second, table, games, honors });
        for p in self.people.iter_mut().filter(|p| p.season.games > 0) {
            let (club, line, overall) = (p.club.or(p.last_club).unwrap_or(0), p.season, p.overall());
            p.career.push(Year { year, club, line, overall });
        }
    }

    /// On to the next year: everybody is a year older, and nobody has played yet.
    fn new_year(&mut self) {
        self.year += 1;
        self.week = 1;
        self.day = 0;
        let mut rng = self.dice("ages", 0);
        for p in self.people.iter_mut().filter(|p| !p.retired) {
            p.age += 1;
            if p.club.is_some() || !p.career.is_empty() {
                p.exp += 1;
            }
            p.season = Line::default();
            p.trace.clear();
            p.form *= 0.3;
            use crate::traits::*;
            for k in 0..COUNT {
                let legs = matches!(k, SPEED | AGILITY | STAMINA | COVERAGE | RUSH | TOUGHNESS);
                let by = match p.age {
                    ..=25 => 0.55 * rng.f32() * [0.7, 1.0, 1.4, 1.9][p.growth as usize % 4],
                    26..=28 => 0.0,
                    29..=30 => -0.25 * rng.f32(),
                    a => -((a - 30) as f32) * if legs { 0.55 } else { 0.15 } * rng.range(0.4, 1.6),
                };
                p.top[k] = (p.top[k] + by).clamp(25.0, PEAK);
            }
            // (Notebooks go back three years.)
            let from = self.year.saturating_sub(3);
            p.days.retain(|d| d.year >= from);
        }
        self.new_picks(self.year + 2);
        self.picks.retain(|p| p.year >= self.year);
        self.new_class(&mut rng);
        self.set_captains();
        self.schedule();
    }

    /// What two clubs have done against each other before a game: won by the first, by the second, drawn; and the last.
    pub fn series(&self, a: u8, b: u8, before: u32) -> ([u32; 3], Option<([u32; 2], u32, u32)>) {
        let mut n = [0; 3];
        let mut last = None;
        let mut count = |c: [u8; 2], s: [u32; 2], year: u32, week: u32| {
            if c != [a, b] && c != [b, a] {
                return;
            }
            let s = if c[0] == a { s } else { [s[1], s[0]] };
            n[if s[0] > s[1] { 0 } else if s[0] < s[1] { 1 } else { 2 }] += 1;
            last = Some((s, year, week));
        };
        for y in &self.past {
            y.games.iter().for_each(|(c, s, w)| count(*c, *s, y.year, *w));
        }
        if self.past.last().is_none_or(|p| p.year != self.year) {
            self.games.iter().filter(|g| g.id < before).filter_map(|g| g.played.as_ref().map(|p| (g, p.score))).for_each(|(g, s)| count(g.clubs(), s, g.year, g.week));
        }
        (n, last)
    }

    // ---- Files ----
    /// Where leagues are kept.
    pub fn folder() -> Option<PathBuf> {
        russet_core::cache::folder().map(|f| f.with_file_name("margins-franchise"))
    }

    pub fn save(&self, slot: usize) -> Result<(), String> {
        let dir = League::folder().ok_or("no folder to keep it in")?;
        std::fs::create_dir_all(&dir).map_err(|e| e.to_string())?;
        let text = serde_json::to_vec(self).map_err(|e| e.to_string())?;
        // (Written beside it first: what was there stays whole if this doesn't work.)
        let new = dir.join(format!("league-{slot}.new"));
        std::fs::write(&new, miniz_oxide::deflate::compress_to_vec_zlib(&text, 3)).map_err(|e| e.to_string())?;
        std::fs::rename(&new, dir.join(format!("league-{slot}.sav"))).map_err(|e| e.to_string())
    }

    pub fn load(slot: usize) -> Option<League> {
        let f = League::folder()?.join(format!("league-{slot}.sav"));
        let raw = miniz_oxide::inflate::decompress_to_vec_zlib(&std::fs::read(f).ok()?).ok()?;
        let mut l = serde_json::from_slice::<League>(&raw).ok().filter(|l| l.version == VERSION && l.clubs.len() == CLUBS.len() && !l.people.is_empty())?;
        if l.moves.is_empty() {
            // (Kept before there was a list of these.)
            l.moves = l.wire.iter().filter(|w| matches!(w.kind, Kind::Cut | Kind::Signed | Kind::Drafted) && w.uid != 0).map(|w| {
                let (a, b) = if w.kind == Kind::Cut { (w.club, None) } else { (None, w.club) };
                Move { year: w.year, week: w.week, kind: w.kind, uid: w.uid, from: a, to: b }
            }).collect();
            let n = l.moves.len().saturating_sub(MOVES);
            l.moves.drain(..n);
        }
        // (Whoever looked like nobody does any longer.)
        l.people.iter_mut().for_each(|p| p.look = p.look.renewed(l.seed ^ (p.uid as u64) << 24));
        Some(l)
    }

    pub fn erase(slot: usize) {
        if let Some(d) = League::folder() {
            let _ = std::fs::remove_file(d.join(format!("league-{slot}.sav")));
        }
    }
}

/// So much is learned before it shows.
pub const STEP: u32 = 1000;

pub(crate) fn shuffle<T>(list: &mut [T], rng: &mut Rng) {
    for i in (1..list.len()).rev() {
        list.swap(i, (rng.next_u64() % (i as u64 + 1)) as usize);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Everybody is in one place and no other, and every club can line up.
    fn sound(l: &League) {
        for p in &l.people {
            let has: Vec<u8> = l.clubs.iter().filter(|c| c.men.contains(&p.uid)).map(|c| c.id).collect();
            assert_eq!(has, p.club.into_iter().collect::<Vec<_>>(), "{} in year {} week {}", p.name(), l.year, l.week);
            assert!(!(p.club.is_some() && (p.retired || p.prospect)));
            assert!(p.top.iter().all(|x| (20.0..=99.0).contains(x)) && p.gap.iter().all(|g| (2.0..=46.0).contains(g)), "{p:?}");
            assert!(p.mood.iter().all(|m| (0.0..=100.0).contains(m)) && p.worn.iter().all(|w| (0.0..=1.0).contains(w)));
        }
        for c in &l.clubs {
            assert!(c.men.len() <= l.rules.roster as usize + 2 || l.week >= DRAFT, "{} have {}", CLUBS[c.id as usize].name, c.men.len());
            let mut n: Vec<u32> = c.men.iter().map(|u| l.p(*u).number).collect();
            n.sort_unstable();
            n.dedup();
            assert_eq!(n.len(), c.men.len(), "two with the same number");
            if l.week <= FINAL {
                assert!(c.men.len() >= DRESSED, "{} have {} in week {}", CLUBS[c.id as usize].name, c.men.len(), l.week);
                assert_eq!(c.fifteen.len(), DRESSED);
            }
        }
    }

    #[test]
    fn four_years_go_by_themselves() {
        let mut l = League::found(3);
        sound(&l);
        assert_eq!(l.games.len(), 40);
        for year in 1..=4 {
            for week in 1..=CAMP {
                assert_eq!((l.year, l.week), (year, week));
                if week <= REGULAR {
                    let mut on: Vec<u8> = l.games.iter().filter(|g| g.week == week).flat_map(|g| g.clubs()).collect();
                    on.sort_unstable();
                    assert_eq!(on, (0..8).collect::<Vec<u8>>());
                }
                l.advance_week();
                sound(&l);
            }
            let y = l.past.last().unwrap();
            assert_eq!((y.year, y.games.len()), (year, 43));
            assert!(y.table.iter().all(|r| r.won + r.lost + r.tied == REGULAR));
        }
        assert!(l.wire.iter().any(|w| w.kind == Kind::Trade) && l.wire.iter().any(|w| w.kind == Kind::Signed) && l.wire.iter().any(|w| w.kind == Kind::Drafted));
        assert_eq!(l.people.iter().filter(|p| p.drafted[0] == 2).count(), 24);
    }

    #[test]
    fn the_same_league_goes_the_same_way() {
        let run = |l: &mut League, days: usize| (0..days).for_each(|_| drop(l.advance()));
        let (mut a, mut b) = (League::found(9), League::found(9));
        run(&mut a, 60);
        run(&mut b, 25);
        // (Put away and taken out again in between.)
        let mut b: League = serde_json::from_slice(&serde_json::to_vec(&b).unwrap()).unwrap();
        run(&mut b, 35);
        assert_eq!(serde_json::to_string(&a).unwrap(), serde_json::to_string(&b).unwrap());
    }

    #[test]
    fn whoever_is_let_go_is_in_the_pool() {
        let mut l = League::found(4);
        let u = l.club(2).men[5];
        l.release(u, "");
        assert!(l.pool().any(|p| p.uid == u));
        assert!(l.sign(u, 3, Deal { pay: 0.7, years: 2 }) || l.club(3).men.len() == 18);
        sound(&l);
    }

    #[test]
    fn a_mood_moves_the_gap_and_never_the_ceiling() {
        let mut p = League::found(4).people[0].clone();
        let top = p.top;
        p.mood = [90.0, 20.0, 50.0];
        let good = p.usual(crate::traits::SPEED);
        p.mood = [20.0, 90.0, 50.0];
        assert!(p.usual(crate::traits::SPEED) < good && p.top == top);
    }
}
