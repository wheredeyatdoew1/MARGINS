//! The league: clubs and their people, a calendar that goes by days, and everything that happens to them between
//! two games. It runs by itself from the first day to the last; whoever wants to can take over a club.
//!
//! Everything random is drawn from a stream of its own (the league's seed, the year, the week, the day and what it is
//! for), so the same league goes the same way until somebody does something else in it. Nobody is ever deleted: whoever
//! is let go is in the pool, and may be signed by anybody tomorrow.

pub mod about;
pub mod book;
pub mod channels;
pub mod closet;
pub mod coaches;
pub mod crowd;
pub mod fixture;
pub mod founding;
pub mod live;
pub mod market;
pub mod names;
pub mod notebook;
pub mod people;
pub mod press;
pub mod record;
pub mod report;
pub mod restage;
pub mod shape;
pub mod speech;
pub mod sim;
pub mod squad;
pub mod staff;
pub mod talk;
pub mod teams;

use crate::brand::Brand;
use crate::forge::{Paint, SQUADS};
use crate::crew::{Look, Suit};
use crate::stage::CLUBS;
use crate::wear;
use about::About;
use people::{Day, Deal, Line, Note, Person, Pos, Uid, Year};
use record::{Snap, Totals};
use russet_core::components::Rng;
use serde::{Deserialize, Serialize};
pub use shape::Rules;
pub use squad::{PRACTICES, TRAINS};
use staff::{Coach, ROLES, Role, Worked};
use std::collections::{BTreeMap, HashMap, HashSet};
use std::path::PathBuf;

/// Who is dressed for a game, and what for, as the match has them ([`crate::seven::Place::which`]): eleven who attack, eleven
/// who defend, those who are only there for some plays (a fullback, two who kick, a third linebacker), and the bench.
pub const SHEET: [Pos; DRESSED] = {
    use Pos::*;
    [
        Guard, Guard, Runner, Passer, Receiver, Receiver, Receiver, Center, Tackle, Tackle, Tight, //
        Nose, Nose, Middle, Free, Corner, Corner, Corner, End, End, Outside, Strong, //
        Full, Kicker, Punter, Outside, //
        Passer, Runner, Receiver, Tight, Tackle, Guard, Nose, End, Corner, Free,
    ]
};
/// So many are dressed for a game, and so many of them have a place on the field.
pub const DRESSED: usize = wear::MOST;
pub const STARTS: usize = wear::PLACES;
/// The places in the order in which they are filled, the ones that matter most first.
const FIRST: [usize; DRESSED] = [3, 2, 5, 6, 10, 8, 9, 7, 0, 1, 18, 19, 16, 17, 13, 14, 21, 11, 12, 20, 4, 15, 23, 24, 22, 25, 26, 27, 28, 34, 30, 33, 32, 35, 31, 29];
/// How many a club may call up from its practice squad for one game.
pub const CALLS: usize = 3;

pub const HALVES: [&str; 2] = ["TIDE", "DUNE"];
/// What the divisions of a half are called.
pub const SIDES: [&str; 8] = ["NORTH", "SOUTH", "EAST", "WEST", "COAST", "HILLS", "PLAINS", "ISLES"];

// The year, by weeks.
// (The season itself is as long as [`Rules`] have it; what comes after it has numbers no season gets to.)
pub const OPENING: u32 = 40;
pub const QUARTERS: u32 = 41;
pub const SEMIS: u32 = 42;
pub const FINAL: u32 = 43;
pub const DRAMA: u32 = 44;
pub const FREE: u32 = 45;
pub const DRAFT: u32 = 46;
pub const CAMP: u32 = 47;
/// A week begins on a Tuesday, when everything that comes of the last one is known.
pub const DAYS: [&str; 7] = ["TUESDAY", "WEDNESDAY", "THURSDAY", "FRIDAY", "SATURDAY", "SUNDAY", "MONDAY"];
const THURSDAY: u32 = 2;
const SATURDAY: u32 = 4;
const SUNDAY: u32 = 5;
const MONDAY: u32 = 6;

pub fn week_name(week: u32) -> String {
    match week {
        OPENING => "FIRST ROUND".into(),
        QUARTERS => "QUARTER FINALS".into(),
        SEMIS => "SEMI FINALS".into(),
        FINAL => "THE FINAL".into(),
        DRAMA => "DRAMA".into(),
        FREE => "FREE AGENCY".into(),
        DRAFT => "THE DRAFT".into(),
        CAMP => "TRAINING CAMP".into(),
        w => format!("WEEK {w}"),
    }
}
/// The same in a few letters: "W7", "SF".
pub fn week_short(week: u32) -> String {
    match week {
        OPENING..=CAMP => ["R1", "QF", "SF", "FINAL", "DRAMA", "FA", "DRAFT", "CAMP"][(week - OPENING) as usize].into(),
        w => format!("W{w}"),
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Club {
    /// Which one of [`CLUBS`].
    pub id: u8,
    pub men: Vec<Uid>,
    /// Those who only train with it, and which of them are called up for the next game.
    #[serde(default)]
    pub practice: Vec<Uid>,
    #[serde(default)]
    pub called: Vec<Uid>,
    pub staff: Vec<Coach>,
    /// Who is dressed for the next game ([`SHEET`]); `own`: a person set it, and it stays as long as it can.
    #[serde(alias = "fifteen")]
    pub sheet: Vec<Uid>,
    pub own: bool,
    /// What its coaches did last week.
    pub worked: Vec<Worked>,
    /// What its uniform was changed to.
    #[serde(default)]
    pub kit: Option<Kit>,
    /// And the others it has beside the one for home ([`closet::WEARS`]).
    #[serde(default)]
    pub more: Vec<Option<Kit>>,
    /// The ground it plays on, once somebody has changed that.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub ground: Option<crate::ground::Ground>,
    /// What it is called and shows, and what is told about it, as far as somebody has changed that.
    #[serde(default)]
    pub brand: Brand,
    #[serde(default)]
    pub about: About,
    /// Out of which book it plays, if somebody chose one ([`crate::books`]); else out of whichever suits its coaches.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub book: Option<String>,
    /// How it came into this league (none: one of those that are always the same, [`CLUBS`]).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub came: Option<teams::Came>,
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
        Kit { paint: Paint::filed(club as usize, false), suit: None }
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
    Quarter,
    /// The round before that one, in large leagues.
    Opening,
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
    /// What the two wear, if somebody has chosen that ([`closet`]).
    #[serde(default)]
    pub wears: [Option<u8>; 2],
    /// When it kicks off (minutes into its day; 0: whenever somebody wants it to).
    #[serde(default, skip_serializing_if = "nothing")]
    pub at: u16,
    pub played: Option<Played>,
}

fn nothing(x: &u16) -> bool {
    *x == 0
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
    Called,
    Hall,
    Office,
}
impl Kind {
    pub fn name(self) -> &'static str {
        ["SIGNED", "RELEASED", "TRADE", "HIRED", "FIRED", "RETIRED", "INJURY", "RETURNS", "HONOR", "RULE CHANGE", "DRAFTED", "RESULT", "CALLED UP", "HALL OF FAME", "STAFF"][self as usize]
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
    /// The picks that come with them.
    #[serde(default)]
    pub picks: Vec<Pick>,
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
    /// What it is called, if anybody has said.
    #[serde(default)]
    pub name: String,
    /// What was settled about the last game somebody watched or played.
    #[serde(default)]
    pub rule: closet::Rule,
    /// What time it is there, and which games are on, where it has a clock of its own.
    #[serde(default)]
    pub live: live::Live,
    /// It is only being built.
    #[serde(default)]
    pub founding: Option<founding::Founding>,
    /// The Hall of Fame, and whoever may get into it.
    #[serde(default)]
    pub hall: Vec<about::Plaque>,
    #[serde(default)]
    pub ballot: Vec<about::Waits>,
    /// Who shows its games.
    #[serde(default)]
    pub channels: Vec<channels::Channel>,
}

/// What a day brought.
#[derive(Debug, Clone, Default)]
pub struct Report {
    /// Games played, by number.
    pub games: Vec<u32>,
    pub new_week: bool,
    pub new_year: bool,
}

const VERSION: u32 = 4;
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
    /// The book a club plays out of.
    pub fn book(&self, c: u8) -> u32 {
        let k = self.club(c);
        k.book.as_deref().and_then(crate::books::find).unwrap_or_else(|| crate::books::suits(&sim::likes(&k.staff), c as u32 * 64 + k.staff.first().map_or(0, |s| s.age)))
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
        self.men(c).chain(self.club(c).practice.iter().map(|u| self.p(*u))).map(|p| p.deal.pay).fold(0.0, |a, b| a + b)
    }
    pub fn space(&self, c: u8) -> f32 {
        if self.rules.money { self.rules.cap - self.payroll(c) } else { 9999.0 }
    }
    /// By how much a club's scouts are off about somebody; whoever runs none sees what an ordinary scout sees.
    pub fn off(&self, c: Option<u8>, p: &Person) -> f32 {
        staff::blur(c.map(|c| &self.club(c).staff[..]), c.is_some() && p.club == c, p)
    }
    /// The same for whoever looks at the league.
    pub fn eyes(&self, p: &Person) -> f32 {
        self.off(self.you, p)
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
        club.map_or(Kit { paint: people::BARE, suit: None }, |c| self.club(c).kit.unwrap_or(self.first_kit(c)))
    }

    // ---- The first day ----
    /// A new league: every club with the robots it has always had, two more, a front office, and a pool of those
    /// nobody has taken yet.
    pub fn found(seed: u64) -> League {
        League::with(seed, Rules { cap: 0.0, ..Default::default() }, false)
    }
    fn first(seed: u64, rules: Rules) -> League {
        let mut l = League {
            version: VERSION, seed, year: 1, week: 1, day: 0,
            rules,
            people: Vec::new(), clubs: Vec::new(), games: Vec::new(), past: Vec::new(), wire: Vec::new(), moves: Vec::new(), picks: Vec::new(), draft: DraftRoom::default(),
            weekly: Vec::new(), you: None, offers: Vec::new(), bids: Vec::new(), next_game: 1, name: String::new(), live: live::Live::default(), rule: Default::default(), founding: None, hall: Vec::new(), ballot: Vec::new(), channels: channels::deal(seed),
        };
        let mut rng = Rng::stream(seed, "founding");
        for c in 0..l.rules.clubs as u8 {
            let mut men = Vec::new();
            // (Who fills which place, from the heaviest to the lightest: [`crate::play::robot`].)
            let mut squad = SQUADS[c as usize].clone();
            squad[..7].sort_by_cached_key(|(_, s)| -(crate::forge::size(&crate::forge::build(*s)).mass * 1000.0) as i64);
            for ((number, spec), pos) in squad.into_iter().zip(SHEET) {
                let mut p = l.somebody(&mut rng, pos, None);
                let (look, temper) = Look::regular(c as usize, number);
                (p.number, p.spec, p.look) = (number, spec, look);
                // (Called and spoken of as they look: they have been here before.)
                p.woman = p.look.woman;
                let says = Look::says(c as usize, number, p.woman);
                let of = if says == names::THEY && number % 2 == 0 { names::Of::Anybody } else { p.woman.into() };
                p.first = names::person(&mut rng, of).0;
                p.own = names::own(p.uid as u64, &p.first, of, says);
                if let Some(t) = temper {
                    // (Somebody whose nature goes with the temper their pilot has.)
                    p.temper = t;
                    let same: Vec<usize> = (0..people::CHARACTERS.len()).filter(|k| people::CHARACTERS[*k].temper == t).collect();
                    p.character = same[(rng.next_u64() % same.len() as u64) as usize] as u8;
                }
                men.push(l.takes_in(p));
            }
            // A few more on the roster, and those who only train with them.
            let more = [Pos::Receiver, Pos::Middle, Pos::Strong].map(|p| (p, None));
            let trains = PRACTICES.into_iter().cycle().skip(c as usize * 3).take(l.rules.practice as usize).map(|p| (p, Some(-1.0)));
            for (pos, good) in more.into_iter().chain(trains) {
                let mut p = l.somebody(&mut rng, pos, good);
                let taken: Vec<u32> = men.iter().map(|u| l.p(*u).number).collect();
                p.number = people::number(pos, &taken, &mut rng);
                men.push(l.takes_in(p));
            }
            let staff = ROLES.map(|r| { let mut k = Coach::new(&mut rng, r, 1); k.stands = staff::FIRST[r as usize]; k }).to_vec();
            for u in &men {
                let years = l.term(1 + (rng.next_u64() % 4) as u32);
                let by = rng.range(0.72, 1.12);
                let p = l.p_mut(*u);
                (p.club, p.last_club) = (Some(c), Some(c));
                p.deal = Deal { pay: (p.value() * by * 10.0).round() / 10.0, years };
                p.note(1, 0, "FOUNDING MEMBER");
            }
            let practice = men.split_off(DRESSED + more.len());
            for u in &practice {
                let least = l.rules.least;
                l.p_mut(*u).deal = Deal { pay: least * TRAINS, years: 1 };
            }
            l.clubs.push(Club { id: c, men, practice, called: Vec::new(), staff, sheet: Vec::new(), own: false, worked: Vec::new(), kit: None, more: Vec::new(), ground: None, brand: Default::default(), about: Default::default(), book: None, came: None });
        }
        for k in 0..l.clubs.len() * 17 / 2 {
            let pos = people::ALL[k % people::ALL.len()];
            let good = rng.range(-1.6, -0.2);
            let p = l.somebody(&mut rng, pos, Some(good));
            l.takes_in(p);
        }
        l.fits_cap();
        for year in 1..=3 {
            l.new_picks(year);
        }
        l.new_class(&mut rng);
        l.schedule();
        l.set_captains();
        for c in 0..l.clubs.len() as u8 {
            l.set_sheet(c);
        }
        l
    }

    /// Clubs nobody has seen before, in place of the ones that are always the same.
    pub fn deals_clubs(&mut self) {
        for (c, came) in self.clubs.iter_mut().zip(teams::deal(self.seed, CLUBS.len())) {
            c.came = Some(came);
        }
    }
    /// What a club wore when it came.
    pub fn first_kit(&self, c: u8) -> Kit {
        self.club(c).came.as_ref().map_or(Kit::first(c), |x| Kit { paint: x.paint, suit: None })
    }
    /// What it is called and shows by now: what somebody has changed about it, and else how it came.
    /// The ground a club plays on.
    pub fn ground(&self, c: u8) -> crate::ground::Ground {
        self.clubs.get(c as usize).and_then(|k| k.ground.clone()).unwrap_or_else(|| crate::ground::Ground::first(c, self.seed))
    }

    pub fn shows(&self, c: u8) -> Brand {
        let mut b = self.club(c).brand.clone();
        if let Some(x) = &self.club(c).came {
            for (own, came) in [(&mut b.town, &x.town), (&mut b.name, &x.name), (&mut b.short, &x.short)] {
                if own.is_empty() {
                    own.clone_from(came);
                }
            }
            if b.sign == crate::brand::Sign::First {
                b.sign = crate::brand::Sign::Crest(x.crest);
            }
        }
        b
    }

    /// A cap that is enough for everybody, but not for everything, if nobody has said how much it is.
    fn fits_cap(&mut self) {
        if self.rules.cap <= 0.0 {
            let most = (0..self.clubs.len() as u8).map(|c| self.payroll(c)).fold(0.0, f32::max);
            self.rules.cap = (most * 1.04 / 5.0).ceil() * 5.0;
        }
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
            for c in 0..self.clubs.len() as u8 {
                self.picks.push(Pick { year, round, from: c, owner: c });
            }
        }
    }

    /// Those who come out of school this year.
    fn new_class(&mut self, rng: &mut Rng) {
        for k in 0..(self.rules.rounds as usize * self.clubs.len() + self.clubs.len()).max(48) {
            // (As many of each as clubs need.)
            const COME: [Pos; 24] = {
                use Pos::*;
                [Tackle, Receiver, Corner, End, Passer, Runner, Nose, Outside, Free, Guard, Receiver, Tight, Middle, Corner, Tackle, End, Strong, Center, Receiver, Runner, Outside, Full, Nose, Kicker]
            };
            let pos = if k % 48 == 47 { Pos::Punter } else { COME[k % 24] };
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

    fn new_game(&mut self, week: u32, (day, at): (u32, u16), stage: Stage, clubs: [u8; 2]) {
        let id = self.next_game;
        self.next_game += 1;
        self.games.push(Game { id, year: self.year, week, day, stage, home: clubs[0], away: clubs[1], wears: [None; 2], at, played: None });
    }

    // ---- Who plays ----
    /// Who is dressed for the next game: whoever is best at each place and can play. What a person has set stays, but for
    /// those who can't.
    pub fn set_sheet(&mut self, c: u8) {
        let club = self.club(c);
        let (own, was) = (club.own, club.sheet.clone());
        let mut left: Vec<Uid> = club.men.iter().chain(&club.called).copied().collect();
        let mut out: Vec<Option<Uid>> = vec![None; DRESSED];
        if own {
            for (k, u) in was.iter().enumerate().take(DRESSED) {
                if left.contains(u) && self.p(*u).can_play() {
                    out[k] = Some(*u);
                    left.retain(|x| x != u);
                }
            }
        }
        for k in FIRST {
            if out[k].is_some() {
                continue;
            }
            let pos = SHEET[k];
            let worth = |u: &Uid| {
                let p = self.p(*u);
                let out_ = if p.can_play() { 0.0 } else { -200.0 };
                let tired: f32 = p.worn.iter().sum::<f32>() * 6.0;
                p.at(pos) + if p.pos == pos { 40.0 } else if pos.near().contains(&p.pos) { 20.0 } else if p.pos.unit() == pos.unit() { 6.0 } else { 0.0 } + p.form * 2.0 - tired + out_
            };
            if let Some(u) = left.iter().copied().max_by(|a, b| worth(a).total_cmp(&worth(b))) {
                out[k] = Some(u);
                left.retain(|x| *x != u);
            }
        }
        self.clubs[c as usize].sheet = out.into_iter().flatten().collect();
    }

    /// Two of a club change places, on the word of whoever runs it.
    pub fn swap(&mut self, c: u8, place: usize, with: Uid) {
        let club = &mut self.clubs[c as usize];
        if place >= club.sheet.len() || !club.men.contains(&with) && !club.called.contains(&with) {
            return;
        }
        let out = club.sheet[place];
        if let Some(k) = club.sheet.iter().position(|u| *u == with) {
            club.sheet[k] = out;
        }
        club.sheet[place] = with;
        club.own = true;
    }

    /// How strong scouts take a club to be, all in all.
    pub fn strength(&self, c: u8) -> f32 {
        let f = &self.club(c).sheet;
        const EACH: [f32; STARTS] = [1.0, 1.0, 1.3, 4.0, 1.0, 1.3, 1.3, 1.0, 1.2, 1.2, 1.0, 1.0, 1.0, 1.2, 1.1, 1.0, 1.2, 1.2, 1.2, 1.2, 1.0, 1.0, 0.3, 0.4, 0.3, 0.3];
        let sum: f32 = f.iter().zip(SHEET).zip(EACH).map(|((u, pos), w)| self.p(*u).at(pos) * w).sum();
        sum / EACH.iter().take(f.len()).sum::<f32>().max(1.0)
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
        sim::Side::new(club.sheet.iter().map(|u| self.p(*u)).collect(), &club.staff)
    }

    /// Both clubs of a game have enough who can go out.
    pub fn lines_up(&mut self, id: u32) {
        for c in self.game(id).map(|g| g.clubs()).into_iter().flatten() {
            self.calls_up(c);
            self.enough(c);
            self.set_sheet(c);
        }
    }

    /// Works a game out without anybody watching. `from`: the rest of one that was left in the middle, and what there
    /// is of it.
    pub fn simulate(&mut self, id: u32, from: Option<(sim::From, Vec<Snap>)>) {
        let Some(g) = self.game(id).filter(|g| g.played.is_none()).cloned() else { return };
        self.lines_up(id);
        let mut rng = self.dice("game", id as u64);
        let who = g.clubs().map(|c| self.club(c).sheet.clone());
        let (f, before) = from.unwrap_or_else(|| (sim::kick_off(self.rules.minutes as f32 * 60.0, &mut rng), Vec::new()));
        let must = g.stage != Stage::Regular || !self.rules.ties;
        let rest = sim::play(&[self.side(g.home), self.side(g.away)], f, must, self.rules.minutes as f32 * 60.0, &mut rng);
        let real = !before.is_empty();
        let snaps: Vec<Snap> = before.into_iter().chain(rest).collect();
        let mut hurt = Vec::new();
        for u in who.iter().flatten() {
            let place = who.iter().find_map(|w| w.iter().position(|x| x == u)).unwrap_or(DRESSED);
            if let Some(z) = sim::wears(self.p_mut(*u), sim::share(place), &mut rng) {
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
        let must = self.game(id).is_some_and(|g| g.stage != Stage::Regular || !self.rules.ties) && snaps.last().is_some_and(|s| s.score[0] == s.score[1]);
        let mut snaps = snaps;
        if must && let Some(g) = self.game(id).cloned() {
            let mut rng = self.dice("overtime", id as u64);
            let score = snaps.last().map_or([0; 2], |s| s.score);
            let from = sim::From { score, quarter: 4, left: 0.0, side: 0, at: 50, down: 1, togo: 10, opened: 0, next: record::Kick::No };
            snaps.extend(sim::play(&[self.side(g.home), self.side(g.away)], from, true, self.rules.minutes as f32 * 60.0, &mut rng));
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
        let goat = who[1 - won].iter().copied().take(STARTS).max_by(|a, b| fault(a).total_cmp(&fault(b))).unwrap_or(0);
        let totals = record::totals(&snaps);
        for (side, c) in g.clubs().into_iter().enumerate() {
            // (Whoever wasn't dressed watched, and that goes into their notebook too.)
            let rest: Vec<Uid> = self.club(c).men.iter().copied().filter(|u| !who[side].contains(u)).collect();
            for (k, u) in who[side].iter().chain(&rest).enumerate() {
                let line = lines.get(u).copied().unwrap_or_default();
                let sore = hurt.iter().find(|h| h.0 == *u).map_or_else(|| self.p(*u).hurt().filter(|h| h.1 > 0.42).map_or(255, |h| h.0 as u8), |h| h.1);
                let day = Day { year: self.year, week: g.week, game: id, club: c, foe: g.foe(c), home: side == 0, score: [score[side], score[1 - side]], line, mood: self.p(*u).mood, sore, started: k < STARTS };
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
            let own = self.half(c) == self.half(g.foe(c));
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
        self.table().into_iter().filter(|r| self.half(r.club) == h).collect()
    }
    pub fn record(&self, c: u8) -> Row {
        self.row(c, true)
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
        if self.founding.is_some() {
            // (No day goes by before there is a league.)
            self.founds();
            return out;
        }
        for id in self.today() {
            self.simulate(id, None);
            out.games.push(id);
        }
        self.heal();
        match self.week {
            w if w <= self.rules.weeks() => self.business(),
            FREE => self.free_agency(),
            _ => {}
        }
        self.day += 1;
        if self.day >= DAYS.len() as u32 {
            self.day = 0;
            self.close_week();
            self.week = self.rules.after(self.week);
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
        // (Whoever a coach works with gets less of the week's rest. Nobody tells them, and no coach knows.)
        let busy: HashSet<Uid> = self.clubs.iter().flat_map(|c| c.worked.iter().map(|w| w.uid)).collect();
        for p in self.people.iter_mut().filter(|p| !p.retired) {
            let was = p.can_play();
            let rests = if busy.contains(&p.uid) { 0.75 } else { 1.0 };
            let all = p.worn.map(|w| if w > 0.0 { (w - p.mends(w) * rests * rng.range(0.6, 1.4)).max(0.0) } else { 0.0 });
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
        for c in &mut self.clubs {
            // (Whoever was called up goes back.)
            c.called.clear();
        }
        if self.week <= FINAL {
            self.week_honors();
        }
        if self.week <= FINAL {
            for c in 0..self.clubs.len() as u8 {
                self.moods(c);
                self.coaching(c);
                self.gets_along(c);
            }
            self.by_results();
            self.ages();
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
        let keep = self.wire.len().saturating_sub(900 * self.clubs.len().max(8) / 8);
        self.wire.drain(..keep);
        let last = self.week_before();
        self.offers.retain(|o| o.week == self.week || o.week == last);
    }

    /// What a new week begins with.
    fn open_week(&mut self) {
        match self.week {
            OPENING..=FINAL => {
                let stage = [Stage::Opening, Stage::Quarter, Stage::Semi, Stage::Final][(self.week - OPENING) as usize];
                let list = self.meets(self.week);
                let n = list.len();
                let slots = if self.is_live() { live::slots(n) } else { Vec::new() };
                for (k, g) in list.into_iter().enumerate() {
                    let day = if n > 2 { [THURSDAY, SATURDAY, SUNDAY, MONDAY][k % 4] } else { SUNDAY };
                    self.new_game(self.week, slots.get(k).copied().unwrap_or((day, 0)), stage, g);
                }
            }
            DRAMA => self.drama(),
            FREE => self.opens_market(),
            DRAFT => self.opens_draft(),
            _ => {}
        }
        for c in 0..self.clubs.len() as u8 {
            self.set_sheet(c);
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
                    let b = &mut best[self.half(c)];
                    if w > b.0 {
                        *b = (w, *u);
                    }
                }
            }
        }
        let who = best.map(|b| b.1);
        if who.contains(&0) && self.week <= self.rules.weeks() && self.rules.halves == 2 && self.rules.byes == 0 || who == [0, 0] {
            return;
        }
        self.weekly.push((self.year, self.week, who));
        let one = self.rules.halves == 1;
        for (h, u) in who.into_iter().enumerate().filter(|x| x.1 != 0) {
            let (y, w, name, club) = (self.year, self.week, self.p(u).name(), self.p(u).club);
            self.p_mut(u).honors.push(Note { year: y, week: w, text: format!("{}PLAYER OF THE WEEK", if one { String::new() } else { format!("{} ", HALVES[h]) }) });
            self.p_mut(u).mood[people::CNF] = (self.p(u).mood[people::CNF] + 5.0).min(98.0);
            self.tell(Kind::Honor, club, u, format!("{name} IS THE {}PLAYER OF THE WEEK.", if one { String::new() } else { format!("{} ", HALVES[h]) }));
        }
    }

    /// How everybody of a club feels: what happened to it, the team sheet and the pay packet, and what they are like.
    fn moods(&mut self, c: u8) {
        let mut rng = self.dice("mood", c as u64);
        let last = self.games.iter().find(|g| g.week == self.week && g.has(c) && g.played.is_some()).and_then(|g| g.played.as_ref().map(|p| { let k = g.side(c); (p.score[k] as f32 - p.score[1 - k] as f32, p.lines.clone()) }));
        let r = self.record(c);
        let sheet = self.club(c).sheet.clone();
        for u in self.club(c).men.clone() {
            let on = sheet.iter().take(STARTS).any(|x| *x == u);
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
        let club = &mut self.clubs[c as usize];
        let men: Vec<Uid> = club.men.iter().chain(&club.practice).copied().collect();
        let mut all: Vec<&mut Person> = self.people.iter_mut().filter(|p| men.contains(&p.uid)).collect();
        club.worked = staff::week(&mut club.staff, &mut all, &mut rng);
        // What they have learned from playing: how to do it every time.
        for p in all {
            let least = club.staff[Role::Offense as usize + p.pos.unit()].least();
            while p.xp >= STEP {
                p.xp -= STEP;
                let w = p.pos.weights();
                let k = w[(rng.next_u64() % w.len() as u64) as usize].0;
                let grows = [0.6f32, 0.8, 1.1, 1.5][p.growth as usize % 4];
                p.gap[k] -= grows.min((p.gap[k] - least).max(0.0));
            }
        }
    }

    /// How the manager gets along with the four coaches after a week of it: whom they spent it on, what became of their
    /// advice, and how the club does.
    fn gets_along(&mut self, c: u8) {
        let mut rng = self.dice("office", c as u64);
        let gm = self.club(c).staff[0].clone();
        let r = self.record(c);
        let played = self.games.iter().any(|g| g.week == self.week && g.has(c) && g.played.is_some());
        let mut told = Vec::new();
        for k in 2..5usize {
            let coach = self.club(c).staff[k].clone();
            let on: Vec<(Uid, f32)> = coach.projects.iter().map(|q| (q.uid, gm.value(self.p(q.uid).pos))).collect();
            if on.is_empty() {
                continue;
            }
            let worth = on.iter().map(|x| x.1).sum::<f32>() / on.len() as f32;
            self.clubs[c as usize].staff[k].worked_with(&gm, worth);
            // (Now and then somebody who doesn't listen puts their foot down: another one has to do.)
            if self.you != Some(c) && worth < 0.42 && rng.f32() < 0.16 * (1.1 - gm.is[staff::LISTENS]) {
                let least = on.iter().min_by(|a, b| a.1.total_cmp(&b.1)).map_or(0, |x| x.0);
                let coach = &mut self.clubs[c as usize].staff[k];
                coach.projects.retain(|q| q.uid != least);
                coach.overrule(&gm, (0.5 - worth) * 2.0);
                told.push((least, format!("{} OVERRULES {}: NO MORE EXTRA WORK WITH {}.", gm.name(), coach.name(), self.p(least).name())));
            }
        }
        // Somebody's advice was taken: this week shows whether it was any good.
        if played && rng.f32() < 0.06 + 0.14 * gm.is[staff::LISTENS] {
            let k = 2 + (rng.next_u64() % 3) as usize;
            let year = self.year;
            let men: Vec<(Uid, f32)> = self.men(c).filter(|p| p.pos.unit() == k - 2 && p.days.last().is_some_and(|d| d.year == year && d.line.games > 0)).map(|p| (p.uid, p.form)).collect();
            if !men.is_empty() {
                let (u, form) = men[(rng.next_u64() % men.len() as u64) as usize];
                let coach = &mut self.clubs[c as usize].staff[k];
                coach.advised(form > 0.0);
                let what = if form > 0.0 { "IT WORKED" } else { "IT DIDN'T WORK" };
                told.push((u, format!("{} LISTENED TO {} ABOUT {}. {what}.", gm.name(), coach.name(), self.p(u).name())));
            }
        }
        if played {
            self.clubs[c as usize].staff[1].results(&gm, r.rate(), r.won + r.lost + r.tied);
        }
        for k in 1..5usize {
            self.clubs[c as usize].staff[k].settle(&gm);
        }
        for (u, text) in told {
            self.tell(Kind::Office, Some(c), u, text);
        }
    }

    /// Those nobody works with: some weeks how they played makes them a little surer of themselves, or less so. Against
    /// everybody who plays where they do.
    fn by_results(&mut self) {
        let mut rng = self.dice("results", 0);
        // (Whoever blocks is judged by what became of the others behind them.)
        let mut line: HashMap<u8, f32> = HashMap::new();
        for g in self.games.iter().filter(|g| g.week == self.week) {
            if let Some(p) = &g.played {
                for (side, c) in g.clubs().into_iter().enumerate() {
                    let t = &p.totals[side];
                    line.insert(c, t.rush as f32 * 0.05 - t.sacked as f32 * 1.1);
                }
            }
        }
        let (year, week) = (self.year, self.week);
        let how = |p: &Person| -> Option<f32> {
            let d = p.days.last().filter(|d| d.year == year && d.week == week && d.line.games > 0)?;
            Some(if people::LINE.contains(&p.pos) || p.pos == Pos::Full { *line.get(&d.club)? } else { d.line.worth() })
        };
        let mut sums = [[0.0f32; 3]; 17];
        for p in self.people.iter().filter(|p| p.club.is_some()) {
            if let Some(v) = how(p) {
                let s = &mut sums[p.pos as usize];
                *s = [s[0] + 1.0, s[1] + v, s[2] + v * v];
            }
        }
        let busy: HashSet<Uid> = self.clubs.iter().flat_map(|c| c.worked.iter().map(|w| w.uid)).collect();
        let least: Vec<[f32; 3]> = self.clubs.iter().map(|c| [2, 3, 4].map(|k| c.staff[k].least())).collect();
        for p in self.people.iter_mut().filter(|p| p.club.is_some() && !busy.contains(&p.uid)) {
            let (Some(v), true) = (how(p), rng.f32() < 0.22) else { continue };
            let [n, sum, square] = sums[p.pos as usize];
            let mean = sum / n;
            let spread = (square / n - mean * mean).max(0.01).sqrt();
            let good = ((v - mean) / spread).clamp(-2.0, 2.0);
            let w = p.pos.weights();
            let least = least[p.club.unwrap_or(0) as usize][p.pos.unit()];
            for _ in 0..2 {
                let k = w[(rng.next_u64() % w.len() as u64) as usize].0;
                let by = good * rng.range(0.4, 1.1);
                p.gap[k] = if by > 0.0 { p.gap[k] - by.min((p.gap[k] - least).max(0.0)) } else { (p.gap[k] - by).min(38.0) };
            }
        }
    }

    /// Everybody is a week older. This moves what they could do on their best day, and nothing else does.
    fn ages(&mut self) {
        // (A year is as much as it is, however many weeks a season has.)
        let part = 22.0 / (self.rules.weeks() + 3) as f32;
        for p in self.people.iter_mut().filter(|p| !p.retired) {
            let by = match p.age { ..=23 => 0.055, ..=26 => 0.030, ..=28 => 0.008, ..=30 => -0.010, ..=32 => -0.038, ..=34 => -0.070, _ => -0.105 } * part;
            for k in 0..crate::traits::COUNT {
                // (Some grow sooner. Legs go first, and heads hardly at all.)
                let much = if by > 0.0 { [0.5, 0.8, 1.2, 1.7][p.growth as usize % 4] } else { crate::traits::fades(k) };
                p.top[k] = (p.top[k] + by * much).clamp(25.0, crate::traits::PEAK);
            }
        }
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
        for s in &mut self.clubs[champion as usize].staff {
            s.honors.push(Note { year, week: FINAL, text: "CHAMPION".into() });
        }
        // (The coach whose club has come the furthest since last year; in the first one, whose is the best.)
        let was = |c: u8| self.past.last().and_then(|s| s.table.iter().find(|r| r.club == c)).map_or(0.5, |r| r.rate());
        if let Some(c) = table.iter().max_by(|a, b| (a.rate() * 1.3 - was(a.club)).total_cmp(&(b.rate() * 1.3 - was(b.club)))).map(|r| r.club) {
            let s = &mut self.clubs[c as usize].staff[1];
            s.honors.push(Note { year, week: FINAL, text: "COACH OF THE YEAR".into() });
            let name = s.name();
            self.tell(Kind::Honor, Some(c), 0, format!("{name} IS THE COACH OF THE YEAR."));
        }
        self.tell(Kind::Honor, Some(champion), 0, format!("THE {} {} ARE CHAMPIONS OF SEASON {year}.", CLUBS[champion as usize].town, CLUBS[champion as usize].name));
        let games = self.games.iter().filter_map(|g| g.played.as_ref().map(|p| (g.clubs(), p.score, g.week))).collect();
        self.past.push(Season { year, champion, second, table, games, honors });
        for p in self.people.iter_mut().filter(|p| p.season.games > 0 && !p.retired) {
            let (club, line, overall) = (p.club.or(p.last_club).unwrap_or(0), p.season, p.overall());
            p.career.push(Year { year, club, line, overall });
        }
    }

    /// On to the next year: everybody is a year older, and nobody has played yet.
    fn new_year(&mut self) {
        self.year += 1;
        self.week = 1;
        self.day = 0;
        let mut rng = self.dice("class", 0);
        for p in self.people.iter_mut() {
            if p.retired {
                p.season = Line::default();
                continue;
            }
            p.age += 1;
            if p.club.is_some() || !p.career.is_empty() {
                p.exp += 1;
            }
            p.season = Line::default();
            p.trace.clear();
            p.form *= 0.3;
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
        League::read(&std::fs::read(League::folder()?.join(format!("league-{slot}.sav"))).ok()?)
    }

    /// One that was kept, by this build or by one from before.
    fn read(kept: &[u8]) -> Option<League> {
        let raw = miniz_oxide::inflate::decompress_to_vec_zlib(kept).ok()?;
        let mut l = serde_json::from_slice::<League>(&raw).ok().filter(|l| (1..=VERSION).contains(&l.version) && (8..=CLUBS.len()).contains(&l.clubs.len()) && l.clubs.len() == l.rules.clubs as usize && !l.people.is_empty())?;
        l.lets_go();
        if l.channels.is_empty() {
            l.channels = channels::deal(l.seed);
        }
        if l.moves.is_empty() {
            // (Kept before there was a list of these.)
            l.moves = l.wire.iter().filter(|w| matches!(w.kind, Kind::Cut | Kind::Signed | Kind::Drafted) && w.uid != 0).map(|w| {
                let (a, b) = if w.kind == Kind::Cut { (w.club, None) } else { (None, w.club) };
                Move { year: w.year, week: w.week, kind: w.kind, uid: w.uid, from: a, to: b }
            }).collect();
            let n = l.moves.len().saturating_sub(MOVES);
            l.moves.drain(..n);
        }
        if l.version < 2 {
            l.shifts();
        }
        if l.version < 3 {
            // (Whoever had stopped went on having their last season again and again.)
            for p in l.people.iter_mut().filter(|p| p.retired) {
                let last = p.notes.iter().rev().find(|n| n.text == "RETIRED").map_or(u32::MAX, |n| n.year);
                p.career.retain(|y| y.year <= last);
                p.season = Line::default();
            }
            l.widens();
        }
        if l.version < 4 {
            l.people.iter_mut().for_each(|p| p.look.shaved());
            l.clubs.iter_mut().flat_map(|c| c.staff.iter_mut()).chain(l.founding.iter_mut().flat_map(|f| f.room.iter_mut())).for_each(|c| c.look.shaved());
        }
        // (Coaches who were kept before they had a temperament, positions they build around, or anybody to work with.)
        let mut rng = Rng::stream(l.seed, "temperaments");
        l.clubs.iter_mut().flat_map(|c| c.staff.iter_mut()).chain(l.founding.iter_mut().flat_map(|f| f.room.iter_mut())).for_each(|c| c.settles_in(&mut rng));
        l.version = VERSION;
        // (Whoever looked like nobody does any longer.)
        l.people.iter_mut().for_each(|p| p.look = p.look.renewed(l.seed ^ (p.uid as u64) << 24));
        // (Nobody had said how they are spoken of: all of them were "they".)
        l.people.iter_mut().filter(|p| p.own.says.is_empty()).for_each(|p| p.own.says = names::spoken(p.uid as u64 ^ l.seed, p.woman).into());
        Some(l)
    }

    /// When it was last written down.
    pub fn kept(slot: usize) -> Option<std::time::SystemTime> {
        std::fs::metadata(League::folder()?.join(format!("league-{slot}.sav"))).ok()?.modified().ok()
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
            let has: Vec<u8> = l.clubs.iter().flat_map(|c| c.men.iter().chain(&c.practice).filter(|u| **u == p.uid).map(|_| c.id)).collect();
            assert_eq!(has, p.club.into_iter().collect::<Vec<_>>(), "{} in year {} week {}", p.name(), l.year, l.week);
            assert!(!(p.club.is_some() && (p.retired || p.prospect)));
            assert!(p.top.iter().all(|x| (20.0..=99.0).contains(x)) && p.gap.iter().all(|g| (2.0..=46.0).contains(g)), "{p:?}");
            assert!(p.mood.iter().all(|m| (0.0..=100.0).contains(m)) && p.worn.iter().all(|w| (0.0..=1.0).contains(w)));
        }
        for c in &l.clubs {
            assert!(c.men.len() <= l.rules.roster as usize + 2 || l.week >= DRAFT, "{} have {}", CLUBS[c.id as usize].name, c.men.len());
            let all: Vec<Uid> = c.men.iter().chain(&c.practice).copied().collect();
            let mut n: Vec<u32> = all.iter().map(|u| l.p(*u).number).collect();
            n.sort_unstable();
            n.dedup();
            assert_eq!(n.len(), all.len(), "two with the same number");
            assert!(c.practice.len() <= l.rules.practice as usize && c.called.len() <= CALLS && c.called.iter().all(|u| c.practice.contains(u)));
            if l.week <= FINAL {
                assert!(c.men.len() >= DRESSED, "{} have {} in week {}", CLUBS[c.id as usize].name, c.men.len(), l.week);
                assert_eq!(c.sheet.len(), DRESSED);
            }
        }
    }

    #[test]
    fn four_years_go_by_themselves() {
        let mut l = League::found(3);
        sound(&l);
        assert_eq!(l.games.len(), 40);
        for year in 1..=4 {
            for week in (1..=l.rules.weeks()).chain(SEMIS..=CAMP) {
                assert_eq!((l.year, l.week), (year, week));
                if week <= l.rules.weeks() {
                    let mut on: Vec<u8> = l.games.iter().filter(|g| g.week == week).flat_map(|g| g.clubs()).collect();
                    on.sort_unstable();
                    assert_eq!(on, (0..8).collect::<Vec<u8>>());
                }
                l.advance_week();
                sound(&l);
            }
            let y = l.past.last().unwrap();
            assert_eq!((y.year, y.games.len()), (year, 43));
            assert!(y.table.iter().all(|r| r.won + r.lost + r.tied == 10));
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

    /// A league that was kept when everybody played both ways goes on with squads as they are now.
    #[test]
    fn an_old_league_gets_more_people() {
        let kept = include_bytes!("../../tests/old-league.sav");
        let was: serde_json::Value = serde_json::from_slice(&miniz_oxide::inflate::decompress_to_vec_zlib(kept).unwrap()).unwrap();
        let mut l = League::read(kept).unwrap();
        assert_eq!((was["version"].as_u64(), l.version, l.you, l.week as u64), (Some(2), VERSION, Some(3), was["week"].as_u64().unwrap()));
        // Whoever was there still is, with the same name, club and numbers behind them.
        for (p, w) in l.people.iter().zip(was["people"].as_array().unwrap()) {
            assert_eq!((p.last.as_str(), p.days.len()), (w["last"].as_str().unwrap(), w["days"].as_array().unwrap().len()));
            // (Those who had none may train with one.)
            assert!(p.club.map(|c| c as u64) == w["club"].as_u64() || w["club"].is_null() && l.trains(p.uid));
            assert!(p.pos.unit() != 2 && !p.own.says.is_empty());
        }
        // (Nobody had been asked: most of them are what they look like.)
        let share = |says: &str| l.people.iter().filter(|p| p.own.says == says).count() as f32 / l.people.len() as f32;
        assert!((0.06..0.18).contains(&share(names::THEY)) && share(names::SHE) > 0.25 && share(names::HE) > 0.25);
        for c in &l.clubs {
            let has = |pos: Pos| c.men.iter().filter(|u| l.p(**u).pos == pos).count();
            assert!(people::ALL.into_iter().all(|p| has(p) >= SHEET.iter().filter(|q| **q == p).count()), "{} {:?}", c.id, people::ALL.map(has));
            assert!(c.men.len() <= l.rules.roster as usize && c.practice.len() == l.rules.practice as usize && l.space(c.id) >= 0.0, "{} {}", c.men.len(), l.space(c.id));
            assert!(c.sheet.iter().zip(SHEET).all(|(u, p)| l.p(*u).pos == p || !p.near().is_empty()));
        }
        sound(&l);
        while l.year < 3 {
            l.advance_week();
            sound(&l);
        }
    }

    /// People are of all kinds, and most of them of one: what they are called, how they are spoken of and how they look go
    /// together, but for some.
    #[test]
    fn most_people_go_with_their_looks() {
        let mut rng = Rng::stream(11, "people");
        let all: Vec<Person> = (1..6000).map(|u| people::born(u, &mut rng, people::ALL[u as usize % people::ALL.len()], 24, 0.0)).collect();
        let share = |f: &dyn Fn(&&Person) -> bool, of: &dyn Fn(&&Person) -> bool| { let of: Vec<&Person> = all.iter().filter(of).collect(); of.iter().filter(|p| f(p)).count() as f32 / of.len() as f32 };
        let says = |w: &'static str| move |p: &&Person| p.own.says == w;
        assert!((0.12..0.16).contains(&share(&says(names::THEY), &|_| true)));
        // (Skirts and beards, which only one of the two has: none at all for most, some for the rest.)
        let skirt = |p: &&Person| (3..5).contains(&p.look.cut);
        let beard = |p: &&Person| p.look.beard > 0;
        for (who, own, other) in [(names::SHE, &skirt as &dyn Fn(&&Person) -> bool, &beard as &dyn Fn(&&Person) -> bool), (names::HE, &beard, &skirt)] {
            let (a, b) = (share(own, &says(who)), share(other, &says(who)));
            assert!(a > 0.35 && (0.01..0.06).contains(&b), "{who}: {a} {b}");
        }
        let (a, b) = (share(&skirt, &says(names::THEY)), share(&beard, &says(names::THEY)));
        assert!((0.15..0.32).contains(&a) && (0.15..0.32).contains(&b), "{a} {b}");
        assert!((0.42..0.58).contains(&share(&|p| p.woman, &|_| true)));
        // Nearly every name is one of a kind.
        let mut full: Vec<String> = all.iter().map(|p| format!("{} {}", p.first, p.last)).collect();
        full.sort();
        full.dedup();
        assert!(full.len() > 5950, "{}", full.len());
    }

    /// A first name is enough, for a whole season of papers, shirts and lists; and two beards are gone from what was kept.
    #[test]
    fn one_name_is_enough() {
        let mut l = League::found(11);
        let born: Vec<_> = l.people.iter().map(|p| p.born_on()).collect();
        for (p, b) in l.people.iter_mut().zip(&born).filter(|p| p.0.uid > 0) {
            p.own.born = *b;
            (p.last, p.look.beard) = (String::new(), (p.uid % 8) as u8);
        }
        l.clubs.iter_mut().flat_map(|c| &mut c.staff).for_each(|c| c.last.clear());
        for _ in 0..40 {
            l.advance();
        }
        for p in l.people.iter().filter(|p| !p.first.is_empty() && p.last.is_empty()).take(300) {
            for t in [p.name(), p.brief(), p.said(), p.full(), p.short().to_string()] {
                assert!(!t.trim().is_empty() && t.trim() == t && !t.contains("  "), "{t:?}");
            }
        }
        assert!(l.wire.iter().all(|w| !w.text.contains("  ")));
        l.version = 3;
        let kept = miniz_oxide::deflate::compress_to_vec_zlib(&serde_json::to_vec(&l).unwrap(), 1);
        let l = League::read(&kept).unwrap();
        assert!(l.version == VERSION && l.people.iter().all(|p| (p.look.beard as usize) < crate::crew::BEARDS.len()));
    }

    /// Whoever is missing is stood in for from the practice squad, for a game.
    #[test]
    fn somebody_is_called_up_when_nobody_is_left() {
        let mut l = League::found(6);
        let id = l.games.iter().find(|g| g.week == 1).unwrap().id;
        let c = l.game(id).unwrap().home;
        // (A club without a sound corner, and one of them who trains with it.)
        let hurt: Vec<Uid> = l.men(c).filter(|p| p.pos == Pos::Corner).map(|p| p.uid).collect();
        hurt.iter().for_each(|u| l.p_mut(*u).worn[4] = 1.0);
        let out = l.club(c).practice[0];
        l.p_mut(out).pos = Pos::Corner;
        assert!(l.trains(out) && l.short_of(c).contains(&(Pos::Corner, 3)));
        l.lines_up(id);
        assert!(l.club(c).called.contains(&out) && l.club(c).sheet[..STARTS].contains(&out), "{:?}", l.club(c).called);
        assert!(l.wire.iter().any(|w| w.kind == Kind::Called && w.uid == out));
        assert!(hurt.iter().all(|u| !l.club(c).sheet[..STARTS].contains(u)));
        sound(&l);
        l.advance_week();
        assert!(l.trains(out) && l.club(c).called.is_empty() && l.p(out).season.games == 1);
        // For good, too, and back again.
        let u = l.club(c).men.iter().copied().find(|u| l.p(*u).pos == Pos::Receiver).unwrap();
        l.release(u, "");
        assert!(l.promotes(out) && !l.trains(out) && l.club(c).men.contains(&out));
        assert!(l.practices(out, c) && l.trains(out));
        sound(&l);
    }

    #[test]
    fn whoever_is_let_go_is_in_the_pool() {
        let mut l = League::found(4);
        let u = l.club(2).men[5];
        l.release(u, "");
        assert!(l.pool().any(|p| p.uid == u));
        assert!(l.sign(u, 3, Deal { pay: 0.7, years: 2 }) || l.club(3).men.len() == l.rules.roster as usize);
        sound(&l);
    }

    /// Coaches make somebody dependable, never better: no best day moves, and nobody gets steadier with them than they
    /// can make anybody.
    #[test]
    fn coaching_never_raises_a_ceiling() {
        let mut l = League::found(8);
        let was: Vec<_> = l.people.iter().map(|p| (p.top, p.gap)).collect();
        let mut worked = std::collections::BTreeSet::new();
        for week in 0..60 {
            l.week = 1 + week;
            for c in 0..l.clubs.len() as u8 {
                l.coaching(c);
                worked.extend(l.club(c).worked.iter().map(|w| w.uid));
            }
        }
        assert!(worked.len() > 40, "{}", worked.len());
        let mut much = 0;
        for (p, (top, gap)) in l.people.iter().zip(&was) {
            assert!(p.top == *top, "{}", p.name());
            let least = p.club.map_or(0.0, |c| l.club(c).staff[1..].iter().map(|s| s.least()).fold(99.0, f32::min));
            for k in 0..crate::traits::COUNT {
                assert!(p.gap[k] <= gap[k] + 1e-4 && p.gap[k] >= gap[k].min(least) - 1e-4, "{} {k}: {} to {}, {least} at the least", p.name(), gap[k], p.gap[k]);
            }
            much += (0..crate::traits::COUNT).any(|k| p.gap[k] < gap[k] - 4.0) as u32;
        }
        assert!(much > 20, "{much}");
    }

    /// Coaches from before they had a temperament get one, once and for all, and keep all else they had.
    #[test]
    fn older_coaches_settle_in() {
        let l = League::found(8);
        let mut raw = serde_json::to_value(&l).unwrap();
        for c in raw["clubs"].as_array_mut().unwrap().iter_mut().flat_map(|c| c["staff"].as_array_mut().unwrap()) {
            for k in ["nature", "values", "regard", "hands_on", "builds", "works", "projects"] {
                c.as_object_mut().unwrap().remove(k);
            }
        }
        let kept = |v: &serde_json::Value| miniz_oxide::deflate::compress_to_vec_zlib(&serde_json::to_vec(v).unwrap(), 6);
        let (a, b) = (League::read(&kept(&raw)).unwrap(), League::read(&kept(&raw)).unwrap());
        assert_eq!(serde_json::to_string(&a.clubs).unwrap(), serde_json::to_string(&b.clubs).unwrap());
        for (new, old) in a.clubs.iter().zip(&l.clubs) {
            for (r, (n, o)) in new.staff.iter().zip(&old.staff).enumerate() {
                // (What a temperament settles comes after the first three.)
                assert_eq!((n.name(), &n.is[..3]), (o.name(), &o.is[..3]));
                assert!(r < 2 || n.works.len() == 3 && n.works.iter().all(|k| n.beat().contains(&(*k as usize))), "{:?}", n.works);
            }
        }
        // And once it has been kept with them, it stays as it is.
        let again = League::read(&kept(&serde_json::to_value(&a).unwrap())).unwrap();
        assert_eq!(serde_json::to_string(&again.clubs).unwrap(), serde_json::to_string(&a.clubs).unwrap());
    }

    /// Whatever is shown of a trait, the truth lies within, however little somebody knows; and the more, the less there is to guess.
    #[test]
    fn what_is_shown_holds_the_truth() {
        let l = League::found(5);
        let wide = |blur: f32| l.people.iter().map(|p| (0..crate::traits::COUNT).map(|k| {
            let [lo, hi] = p.bounds(k, blur).map(|x| x as f32);
            assert!(lo <= p.top[k] - p.gap_now(k) + 1.0 && hi >= p.top[k] && hi <= 99.0, "{} {k}: {lo} to {hi}", p.name());
            hi - lo
        }).sum::<f32>()).sum::<f32>();
        assert!(wide(2.0) < wide(6.0) && wide(6.0) < wide(10.0));
    }

    /// Some are left-handed, some in every league and not the same ones, and they stay that way.
    #[test]
    fn some_are_left_handed() {
        let who = |seed| League::found(seed).people.iter().map(|p| p.lefty()).collect::<Vec<_>>();
        let (a, b) = (who(3), who(4));
        assert!(a == who(3) && a != b);
        for all in [a, b] {
            let share = all.iter().filter(|x| **x).count() as f32 / all.len() as f32;
            assert!((0.06..0.17).contains(&share), "{share}");
        }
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

    /// Who sits in the room decides how soon a card goes in: whoever acts first and thinks later against whoever is never sure.
    #[test]
    fn some_clubs_choose_sooner_than_others() {
        crate::plug_in();
        let mean = |nature: usize| {
            let mut v = Vec::new();
            for seed in 0..6 {
                let mut l = League::found(80 + seed);
                while l.week < DRAFT {
                    l.advance();
                }
                l.clubs.iter_mut().for_each(|c| c.staff[..2].iter_mut().for_each(|k| k.nature = nature as u8));
                while l.draft_goes_on() {
                    v.push(l.ponders());
                    l.draft_pick(None);
                }
            }
            assert!(v.iter().all(|x| (0.05..=0.985).contains(x)));
            v.iter().sum::<f32>() / v.len() as f32
        };
        let all: Vec<f32> = (0..staff::TEMPERAMENTS.len()).map(mean).collect();
        println!("{:?}", staff::TEMPERAMENTS.iter().zip(&all).map(|(t, x)| format!("{} {x:.2}", t.name)).collect::<Vec<_>>());
        assert!(all[3] < 0.5 * all[6] && all[5] < all[2]);
    }
}
