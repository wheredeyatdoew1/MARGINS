//! What a league is like: how many games there are and who plays whom, who plays on after the season, and what a club may
//! spend. Some of it is settled once and for all when it is founded.

use super::people::Uid;
use super::{CAMP, FINAL, HALVES, League, MONDAY, OPENING, QUARTERS, SEMIS, SIDES, SUNDAY, Stage, THURSDAY, live, shuffle};
use crate::stage::CLUBS;
use russet_core::components::Rng;
use serde::{Deserialize, Serialize};

/// What the league has agreed on.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Rules {
    /// Millions a club may pay in a year (0, before it is founded: as much as the squads need), and the least anybody gets.
    pub cap: f32,
    pub least: f32,
    pub roster: u32,
    /// How many more may train with a club.
    pub practice: u32,
    /// Until the end of which week trades are allowed.
    pub deadline: u32,
    pub rounds: u32,
    /// How many clubs there are, and how many divisions each half of them is in (or all of them, in one table).
    pub clubs: u32,
    pub divisions: u32,
    /// Games of a club, and weeks in which it has none.
    pub games: u32,
    pub byes: u32,
    /// Two halves with a table each, or one table.
    pub halves: u32,
    /// How many play on.
    pub places: u32,
    /// How long a quarter is.
    pub minutes: u32,
    /// A game of the season may end level.
    pub ties: bool,
    /// There are contracts, and a cap.
    pub money: bool,
    /// The most years on a contract.
    pub longest: u32,
    /// How fast its days go by on their own, if they do ([`live::RATES`]).
    pub live: u32,
}

impl Default for Rules {
    fn default() -> Rules {
        Rules { cap: 200.0, least: 0.7, roster: 42, practice: 6, deadline: 7, rounds: 3, games: 10, byes: 0, halves: 2, places: 4, minutes: 5, ties: false, money: true, longest: 4, clubs: 8, divisions: 1, live: 0 }
    }
}

/// When something may be changed.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum When {
    Never,
    Between,
    Always,
}
impl When {
    pub fn name(self) -> &'static str {
        ["SETTLED FOR GOOD", "BETWEEN SEASONS", "ANY TIME"][self as usize]
    }
}

/// Something about a league that can be set.
pub struct Dial {
    pub name: &'static str,
    pub about: &'static str,
    pub when: When,
    /// A new heading begins with it, and what that is about.
    pub head: Option<(&'static str, &'static str)>,
    pub get: fn(&Rules) -> String,
    /// More of it (1), or less (-1).
    pub turn: fn(&mut Rules, i32),
    /// Only yes and no.
    pub yes: bool,
}

fn step(x: u32, by: i32, lo: u32, hi: u32) -> u32 {
    (x as i32 + by).clamp(lo as i32, hi as i32) as u32
}
fn yes(b: bool) -> String {
    if b { "YES" } else { "NO" }.into()
}

pub const DIALS: [Dial; 18] = [
    Dial { name: "CLUBS", about: "How many clubs play. The rest is set to fit when it changes.", when: When::Never, head: Some(("THE LEAGUE", "How many clubs, and how they are divided.")), get: |r| r.clubs.to_string(), turn: |r, by| r.grows(by), yes: false },
    Dial { name: "HALVES", about: "Two halves with a table each, or one table for everybody.", when: When::Never, head: None, get: |r| r.halves.to_string(), turn: |r, by| r.halves = step(r.halves, by, 1, 2), yes: false },
    Dial { name: "DIVISIONS", about: "In each half. Whoever wins one is sure to play on.", when: When::Never, head: None, get: |r| if r.divisions < 2 { "NONE".into() } else { r.divisions.to_string() }, turn: |r, by| r.divides(by), yes: false },
    Dial { name: "GAMES EACH", about: "How often a club plays before it counts for everything.", when: When::Never, head: Some(("THE SEASON", "How long it runs, and how the games fall.")), get: |r| r.games.to_string(), turn: |r, by| r.games = step(r.games, by, 3, 21), yes: false },
    Dial { name: "BYE WEEKS", about: "Weeks off for each club, spread through the middle of the year.", when: When::Never, head: None, get: |r| r.byes.to_string(), turn: |r, by| r.byes = step(r.byes, by, 0, 3.min(r.games / 2)), yes: false },
    Dial { name: "LIVE CLOCK", about: "Days go by on their own, also while MARGINS is closed. Games keep their pace.", when: When::Never, head: None, get: |r| live::called(r.live), turn: |r, by| { let k = live::RATES.iter().position(|x| *x == r.live).unwrap_or(0); r.live = live::RATES[step(k as u32, by, 0, live::RATES.len() as u32 - 1) as usize] }, yes: false },
    Dial { name: "QUARTER LENGTH", about: "Longer means more plays and points, on the field and in a quick sim.", when: When::Always, head: Some(("A GAME", "The clock, and whether a tie can stand.")), get: |r| format!("{}:00", r.minutes), turn: |r, by| r.minutes = step(r.minutes, by, 1, 15), yes: false },
    Dial { name: "TIES CAN STAND", about: "Regular season only. After it, somebody always wins.", when: When::Always, head: None, get: |r| yes(r.ties), turn: |r, _| r.ties = !r.ties, yes: true },
    Dial { name: "CLUBS THAT PLAY ON", about: "As many from each half. The best wait a round if there is no foe for them.", when: When::Between, head: Some(("AFTER THE SEASON", "Who goes on when the season is over.")), get: |r| r.places.to_string(), turn: |r, by| r.places = step(r.places, by * 2, 2, 16), yes: false },
    Dial { name: "TRADE DEADLINE", about: "The last week of the season in which clubs may trade.", when: When::Between, head: None, get: |r| format!("WEEK {}", r.deadline), turn: |r, by| r.deadline = step(r.deadline, by, 1, r.weeks()), yes: false },
    Dial { name: "CONTRACTS AND A CAP", about: "Without them money never matters and no contract runs out.", when: When::Never, head: Some(("MONEY AND SQUADS", "What a club can spend, and how many it may keep.")), get: |r| yes(r.money), turn: |r, _| r.money = !r.money, yes: true },
    Dial { name: "SALARY CAP", about: "What a club may spend on its squad.", when: When::Between, head: None, get: |r| if r.cap <= 0.0 { "FITS ALL".into() } else { format!("{:.0}M", r.cap) }, turn: |r, by| r.cap = if r.cap <= 0.0 { if by > 0 { 200.0 } else { 0.0 } } else { let c = r.cap + 5.0 * by as f32; if c < 160.0 { 160.0 } else { c.min(600.0) } }, yes: false },
    Dial { name: "SQUAD LIMIT", about: "How many a club may keep. Enforced at training camp.", when: When::Between, head: None, get: |r| r.roster.to_string(), turn: |r, by| r.roster = step(r.roster, by, SQUADS[0], SQUADS[1]), yes: false },
    Dial { name: "PRACTICE SQUAD", about: "How many more train with a club, to be called up when somebody is missing.", when: When::Between, head: None, get: |r| r.practice.to_string(), turn: |r, by| r.practice = step(r.practice, by, 0, 10), yes: false },
    Dial { name: "DRAFT ROUNDS", about: "Picks are dealt three years ahead, so this can't change later.", when: When::Never, head: None, get: |r| r.rounds.to_string(), turn: |r, by| r.rounds = step(r.rounds, by, 1, 7), yes: false },
    Dial { name: "LONGEST DEAL", about: "The most years a club may offer at once.", when: When::Between, head: None, get: |r| r.longest.to_string(), turn: |r, by| r.longest = step(r.longest, by, 1, 6), yes: false },
    Dial { name: "MINIMUM WAGE", about: "What somebody at the end of a bench costs.", when: When::Between, head: None, get: |r| format!("{:.1}M", r.least), turn: |r, by| r.least = ((r.least * 10.0).round() + by as f32).clamp(1.0, 20.0) / 10.0, yes: false },
    Dial { name: "", about: "", when: When::Never, head: None, get: |_| String::new(), turn: |_, _| {}, yes: false },
];
/// The fewest and the most a squad may be limited to.
pub const SQUADS: [u32; 2] = [39, 53];
/// How many of them there are.
pub const SET: usize = 17;
/// The one of them that is about the clock, and how many are about the field and not about money.
pub const CLOCK: usize = 5;
pub const PLAYS: usize = 8;

/// Leagues to start from.
pub const SHAPES: [(&str, &str); 4] = [
    ("THE FAMILIAR SHAPE", "Two halves of four, ten games each, and the best two of each half play on."),
    ("ONE TABLE", "No halves. Everybody twice in fourteen weeks, and the best four play on."),
    ("THE FULL THING", "All 32 clubs in eight divisions, 17 games and a week off. 14 play on."),
    ("SOMETHING SMALLER", "Everybody once in seven weeks, short quarters, and straight to the final."),
];
pub fn shaped(k: usize) -> Rules {
    let r = Rules { cap: 0.0, ..Default::default() };
    match k {
        1 => Rules { halves: 1, games: 14, byes: 0, deadline: 9, ..r },
        2 => Rules { clubs: 32, divisions: 4, games: 17, byes: 1, places: 14, deadline: 11, ..r },
        3 => Rules { halves: 1, games: 7, places: 2, minutes: 3, deadline: 5, rounds: 2, ..r },
        _ => r,
    }
}

/// One side of a pairing: which club, and how it came in. `nobody`: whoever is on the other side has this round off.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct Spot {
    pub club: Option<u8>,
    pub seed: u32,
    pub nobody: bool,
}
/// Two who meet after the season, once it is known who they are, and their game once there is one.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Tie {
    pub week: u32,
    pub two: [Spot; 2],
    pub game: Option<u32>,
}
impl Tie {
    pub fn off(&self) -> bool {
        self.two.iter().any(|t| t.nobody)
    }
}

impl Rules {
    /// How long the season is, before anybody plays on.
    pub fn weeks(&self) -> u32 {
        self.games + self.byes
    }
    /// How many clubs are in each half.
    pub fn size(&self) -> u32 {
        self.clubs / self.halves.max(1)
    }
    /// Into how many divisions a half can be split: all of one size, and never fewer than three clubs in one.
    pub fn splits(&self) -> Vec<u32> {
        let n = self.size();
        (1..=SIDES.len() as u32).filter(|d| *d == 1 || n % d == 0 && n / d >= 3).collect()
    }
    /// One step along those.
    fn divides(&mut self, by: i32) {
        let all = self.splits();
        let at = all.iter().rposition(|d| *d <= self.divisions).unwrap_or(0) as i32;
        self.divisions = all[(at + by).clamp(0, all.len() as i32 - 1) as usize];
    }
    /// More clubs or fewer, and with them what goes with so many: divisions of about four, and how many play on.
    fn grows(&mut self, by: i32) {
        self.clubs = step(self.clubs, by * 4, 8, CLUBS.len() as u32);
        let n = self.size();
        self.divisions = self.splits().into_iter().filter(|d| *d == 1 || self.clubs >= 16).min_by_key(|d| (n / d).abs_diff(4)).unwrap_or(1);
        self.places = [4, 6, 8, 8, 12, 12, 14][((self.clubs - 8) / 4) as usize % 7];
        self.places = self.sane().places;
    }
    /// What a table begins its rounds with, if some of it wait: 2, 4 or 8.
    fn slots(&self) -> u32 {
        (self.cut() as u32).next_power_of_two()
    }
    /// The first week in which only some are left.
    pub fn opener(&self) -> u32 {
        match self.slots() * self.halves {
            0..=2 => FINAL,
            3..=4 => SEMIS,
            5..=8 => QUARTERS,
            _ => OPENING,
        }
    }
    /// The week after one.
    pub fn after(&self, week: u32) -> u32 {
        if week == self.weeks() { self.opener() } else { week + 1 }
    }
    /// How many of each table play on.
    pub fn cut(&self) -> usize {
        (self.places / self.halves.max(1)) as usize
    }
    /// In a line.
    pub fn says(&self) -> String {
        let quarter = if self.minutes == 1 { "a minute".to_string() } else { format!("{} minutes", self.minutes) };
        let how = match (self.halves, self.divisions) {
            (2, 1) => "two halves".to_string(),
            (2, d) => format!("{} divisions", 2 * d),
            (_, 1) => "one table".into(),
            (_, d) => format!("{d} divisions"),
        };
        format!("{} clubs in {how}, {} weeks, {} games each, quarters of {quarter}. {} play on.{}", self.clubs, self.weeks(), self.games, self.places, match self.live { 0 => String::new(), 1 => " Live, in real time.".into(), r => format!(" Live, {r}X.") })
    }
    /// Everything in its bounds.
    pub fn sane(&self) -> Rules {
        let mut r = self.clone();
        r.settles();
        r
    }
    fn settles(&mut self) {
        self.games = self.games.clamp(3, 21);
        self.byes = self.byes.min(3).min(self.games / 2);
        self.halves = self.halves.clamp(1, 2);
        self.clubs = (self.clubs / 4 * 4).clamp(8, CLUBS.len() as u32);
        self.divisions = self.splits().into_iter().rfind(|d| *d <= self.divisions).unwrap_or(1);
        // (Whoever wins a division plays on.)
        self.places = (self.places.clamp(2.max(self.halves * self.divisions), 16.min(self.clubs)) / 2) * 2;
        self.minutes = self.minutes.clamp(1, 15);
        (self.roster, self.rounds, self.longest) = (self.roster.clamp(SQUADS[0], SQUADS[1]), self.rounds.clamp(1, 7), self.longest.clamp(1, 6));
        self.practice = self.practice.min(10);
        self.live = live::RATES.into_iter().rfind(|r| *r <= self.live).unwrap_or(0);
        self.deadline = self.deadline.clamp(1, self.weeks());
    }
}

impl League {
    /// Which half of the league a club is in: the first four, the next four, then one here and one there.
    pub fn half(&self, club: u8) -> usize {
        if self.rules.halves < 2 { 0 } else if club < 8 { club as usize / 4 } else { club as usize % 2 }
    }
    /// Which division of its half.
    pub fn division(&self, club: u8) -> usize {
        let place = (0..club).filter(|c| self.half(*c) == self.half(club)).count() as u32;
        (place * self.rules.divisions / self.rules.size().max(1)) as usize
    }
    /// What a half or a division of it is called: "TIDE", "TIDE NORTH", "NORTH".
    pub fn called(&self, half: usize, division: Option<usize>) -> String {
        let h = if self.rules.halves == 2 { HALVES[half % 2] } else { "" };
        match division.filter(|_| self.rules.divisions > 1) {
            Some(d) if h.is_empty() => SIDES[d % SIDES.len()].into(),
            Some(d) => format!("{h} {}", SIDES[d % SIDES.len()]),
            None if h.is_empty() => "EVERYBODY".into(),
            None => h.into(),
        }
    }

    /// How many weeks a year has, with everything after the season.
    pub fn year_long(&self) -> u32 {
        self.rules.weeks() + CAMP + 1 - self.rules.opener()
    }
    /// The week before this one.
    pub fn week_before(&self) -> u32 {
        if self.week == self.rules.opener() { self.rules.weeks() } else { self.week.saturating_sub(1) }
    }
    /// How far into the year it is, in weeks.
    pub fn week_no(&self) -> u32 {
        if self.week >= self.rules.opener() { self.rules.weeks() + 1 + self.week - self.rules.opener() } else { self.week }
    }
    /// It is between two seasons, or nothing has been played yet.
    pub fn between(&self) -> bool {
        self.week > FINAL || self.week == 1 && self.games.iter().all(|g| g.played.is_none())
    }
    /// A deal is never longer than the league allows; without contracts nobody counts.
    pub fn term(&self, years: u32) -> u32 {
        years.clamp(1, self.rules.longest.max(1))
    }

    /// Who plays whom, week by week: in halves everybody meets their own twice for every time they meet the others, in
    /// one table everybody meets everybody; the other way round each time. With more than eight clubs in halves or divisions
    /// see [`League::pairs`].
    pub(super) fn schedule(&mut self) {
        let mut rng = self.dice("schedule", 0);
        let mut cycle: Vec<Vec<[u8; 2]>> = Vec::new();
        if self.clubs.len() > 8 && (self.rules.halves == 2 || self.rules.divisions > 1) {
            cycle = self.pairs(&mut rng);
        } else if self.rules.halves == 2 {
            let mut of: [Vec<u8>; 2] = [(0..4).collect(), (4..8).collect()];
            for h in &mut of {
                shuffle(h, &mut rng);
            }
            let pairs = [[(0, 1), (2, 3)], [(0, 2), (3, 1)], [(0, 3), (1, 2)]];
            let own = |turn: usize| pairs.map(|p| of.iter().flat_map(|h| p.map(|(a, b)| if turn == 0 { [h[a], h[b]] } else { [h[b], h[a]] })).collect::<Vec<_>>());
            cycle.extend(own(0));
            for k in 0..4 {
                cycle.push((0..4).map(|i| { let (a, b) = (of[0][i], of[1][(i + k) % 4]); if (i + k) % 2 == 0 { [a, b] } else { [b, a] } }).collect());
            }
            cycle.extend(own(1));
        } else {
            // (One stays, the others go round.)
            let mut of: Vec<u8> = (0..self.clubs.len() as u8).collect();
            shuffle(&mut of, &mut rng);
            let n = of.len();
            for k in 0..n - 1 {
                let at = |i: usize| if i == 0 { of[0] } else { of[1 + (i - 1 + k) % (n - 1)] };
                cycle.push((0..n / 2).map(|i| { let (a, b) = (at(i), at(n - 1 - i)); if (i + k) % 2 == 0 { [a, b] } else { [b, a] } }).collect());
            }
        }
        let mut weeks: Vec<Vec<[u8; 2]>> = Vec::new();
        for turn in 0.. {
            if weeks.len() >= self.rules.games as usize {
                break;
            }
            weeks.extend(cycle.iter().map(|w| w.iter().map(|[a, b]| if turn % 2 == 0 { [*a, *b] } else { [*b, *a] }).collect()));
        }
        weeks.truncate(self.rules.games as usize);
        shuffle(&mut weeks, &mut rng);
        // Byes: a week in the middle becomes two, with half of its games in each. In a larger league three weeks become
        // four, and never more than about a quarter of it has nothing to do.
        let n = weeks.len();
        let byes = self.rules.byes as usize;
        for k in (0..byes).rev() {
            let at = (n * (2 * k + 2) / (2 * byes + 2)).min(n - 1);
            let one = weeks[at].len();
            if one <= 4 || n / byes < 4 {
                let rest = weeks[at].split_off(one / 2);
                weeks.insert(at + 1, rest);
                continue;
            }
            let from = at.min(n - 3);
            let mut more: Vec<[u8; 2]> = Vec::new();
            for i in 0..3 {
                let want = one * (i + 1) / 4;
                let list = &mut weeks[from + i];
                let mut j = 0;
                while j < list.len() && more.len() < want {
                    if more.iter().flatten().any(|c| list[j].contains(c)) { j += 1 } else { more.push(list.swap_remove(j)) }
                }
            }
            weeks.insert(from + 1 + (rng.next_u64() % 2) as usize, more);
        }
        self.games.clear();
        for (w, mut list) in weeks.into_iter().enumerate() {
            shuffle(&mut list, &mut rng);
            // (One on Thursday, one on Monday, and everybody else on Sunday.)
            let n = list.len();
            let day = |k: usize| if n > 2 { if k == 0 { THURSDAY } else if k + 1 == n { MONDAY } else { SUNDAY } } else if k == 0 { SUNDAY } else { MONDAY };
            let slots = if self.is_live() { live::slots(n) } else { Vec::new() };
            for (k, g) in list.into_iter().enumerate() {
                let day = day(k);
                self.new_game(w as u32 + 1, slots.get(k).copied().unwrap_or((day, 0)), Stage::Regular, g);
            }
        }
    }

    /// The weeks of a season in which everybody plays: each of them pairs all the clubs, and whom a club has met too seldom
    /// for what they are to each other comes first. Those of its division it meets twice where there is time for that, then
    /// those of its half, then the rest.
    fn pairs(&self, rng: &mut Rng) -> Vec<Vec<[u8; 2]>> {
        let n = self.clubs.len();
        let kin: Vec<Vec<usize>> = (0..n as u8).map(|a| (0..n as u8).map(|b| if self.half(a) != self.half(b) { 2 } else if self.division(a) != self.division(b) { 1 } else { 0 }).collect()).collect();
        // How often a club is to meet one of each kind, and all of that kind together.
        let all = self.rules.games as f32;
        let mut each = [0.0f32; 3];
        let mut whole = vec![[0.0f32; 3]; n];
        for (a, whole) in whole.iter_mut().enumerate() {
            let mut many = [0.0f32; 3];
            (0..n).filter(|b| *b != a).for_each(|b| many[kin[a][b]] += 1.0);
            const MORE: [f32; 3] = [2.0, 0.6, 0.25];
            let sum: f32 = many.iter().zip(MORE).map(|(m, w)| m * w).sum();
            each[0] = (MORE[0] * all / sum).min((1.6 * all / (n - 1) as f32).max(2.0));
            let rest = (all - each[0] * many[0]).max(0.0) / (many[1] * MORE[1] + many[2] * MORE[2]).max(0.1);
            (each[1], each[2]) = (MORE[1] * rest, MORE[2] * rest);
            *whole = std::array::from_fn(|k| each[k] * many[k]);
        }
        let mut had = vec![[0.0f32; 3]; n];
        let mut met = vec![vec![0u32; n]; n];
        let mut home = vec![0i32; n];
        let mut last = vec![vec![usize::MAX; n]; n];
        let games = self.rules.games as usize;
        (0..games).map(|week| {
            // What it would be to have these two meet now.
            let cost = |a: u8, b: u8| {
                let (a, b) = (a as usize, b as usize);
                let soon = if last[a][b] != usize::MAX && week - last[a][b] < 3 { 6.0 } else { 0.0 };
                let k = kin[a][b];
                let part = (week + 1) as f32 / all;
                let over = |c: usize| had[c][k] + 1.0 - whole[c][k] * part;
                over(a) + over(b) + 2.0 * met[a][b] as f32 / each[k].max(0.2) + soon
            };
            let mut best: (f32, Vec<u8>) = (f32::MAX, Vec::new());
            for _ in 0..6 {
                let mut of: Vec<u8> = (0..n as u8).collect();
                shuffle(&mut of, rng);
                // Two pairs change partners for as long as that is any good.
                let mut goes = true;
                while goes {
                    goes = false;
                    for i in (0..n).step_by(2) {
                        for j in (i + 2..n).step_by(2) {
                            let (a, b, c, d) = (of[i], of[i + 1], of[j], of[j + 1]);
                            let now = cost(a, b) + cost(c, d);
                            let (x, y) = (cost(a, c) + cost(b, d), cost(a, d) + cost(c, b));
                            if x.min(y) < now - 1e-4 {
                                goes = true;
                                if x <= y { (of[i + 1], of[j]) = (c, b) } else { (of[i + 1], of[j + 1]) = (d, b) }
                            }
                        }
                    }
                }
                let sum: f32 = of.chunks_exact(2).map(|p| cost(p[0], p[1])).sum();
                if sum < best.0 - 1e-4 {
                    best = (sum, of);
                }
            }
            best.1.chunks_exact(2).map(|p| {
                let (a, b) = (p[0] as usize, p[1] as usize);
                (met[a][b], met[b][a]) = (met[a][b] + 1, met[b][a] + 1);
                (last[a][b], last[b][a]) = (week, week);
                (had[a][kin[a][b]], had[b][kin[a][b]]) = (had[a][kin[a][b]] + 1.0, had[b][kin[a][b]] + 1.0);
                let first = home[a] < home[b] || home[a] == home[b] && rng.next_u64() >> 63 == 0;
                home[a] += if first { 1 } else { -1 };
                home[b] += if first { -1 } else { 1 };
                if first { [p[0], p[1]] } else { [p[1], p[0]] }
            }).collect()
        }).collect()
    }

    /// Those who play on, the best first, by table: whoever has won a division before anybody who hasn't.
    pub fn seeds(&self) -> Vec<Vec<u8>> {
        (0..self.rules.halves as usize).map(|h| {
            let t: Vec<u8> = self.table_of(h).iter().map(|r| r.club).collect();
            let wins = |c: &u8| t.iter().find(|x| self.division(**x) == self.division(*c)) == Some(c);
            let (mut first, rest): (Vec<u8>, Vec<u8>) = if self.rules.divisions > 1 { t.iter().copied().partition(wins) } else { (t.clone(), Vec::new()) };
            first.extend(rest);
            first.truncate(self.rules.cut());
            first
        }).collect()
    }

    /// Every round there is after the season, from the first to the final, as it stands: whoever wins a pairing meets whoever
    /// wins the one beside it, and the best are kept apart for as long as it goes. In a league with two tables the first
    /// half of each round is the first table's.
    pub fn bracket(&self) -> Vec<Vec<Tie>> {
        let slots = self.rules.slots() as usize;
        // (Who is where: the best against the last, and so on, with those who win staying apart. 8: 1 8 4 5 3 6 2 7.)
        let mut order = vec![1usize];
        while order.len() < slots {
            let n = order.len() * 2 + 1;
            order = order.iter().flat_map(|a| [*a, n - *a]).collect();
        }
        if slots >= 4 {
            // (The second best comes in at the other end, not in the middle.)
            order[slots / 2..].rotate_left(slots / 4);
        }
        let mut from: Vec<Spot> = self.seeds().iter().flat_map(|s| order.iter().map(|k| Spot { club: s.get(k - 1).copied(), seed: *k as u32, nobody: s.get(k - 1).is_none() }).collect::<Vec<_>>()).collect();
        let mut out = Vec::new();
        for week in self.rules.opener()..=FINAL {
            let ties: Vec<Tie> = from.as_chunks::<2>().0.iter().map(|two| {
                let game = match two.map(|t| t.club) {
                    [Some(a), Some(b)] => self.games.iter().find(|g| g.week == week && g.stage != Stage::Regular && g.has(a) && g.has(b)).map(|g| g.id),
                    _ => None,
                };
                Tie { week, two: *two, game }
            }).collect();
            from = ties.iter().map(|t| match (t.two.iter().position(|s| s.nobody), t.game.and_then(|g| self.game(g)).and_then(|g| g.winner())) {
                (Some(k), _) => t.two[1 - k],
                (_, Some(w)) => *t.two.iter().find(|s| s.club == Some(w)).unwrap_or(&t.two[0]),
                _ => Spot::default(),
            }).collect();
            out.push(ties);
        }
        out
    }

    /// Who meets whom in a week after the season; the better one is at home.
    pub fn meets(&self, week: u32) -> Vec<[u8; 2]> {
        let all = self.bracket();
        // (A league that was kept in the middle of its playoffs, before there was a bracket: it goes on as it began.)
        if self.games.iter().any(|g| g.stage != Stage::Regular && g.week < week && !all.iter().flatten().any(|t| t.game == Some(g.id))) {
            return self.meets_again(week);
        }
        all.into_iter().flatten().filter(|t| t.week == week).filter_map(|t| {
            let [a, b] = t.two;
            let two = [a.club?, b.club?];
            // (Two from different tables: by how they did.)
            let first = if a.seed != b.seed && (week < FINAL || self.rules.halves == 1) { a.seed < b.seed } else { self.record(two[0]).rate() >= self.record(two[1]).rate() };
            Some(if first { two } else { [two[1], two[0]] })
        }).collect()
    }
    /// The best of those who are left against the last of them, in every round.
    fn meets_again(&self, week: u32) -> Vec<[u8; 2]> {
        let seeds = self.seeds();
        // Those of a table who are still in it.
        let left = |s: &Vec<u8>| -> Vec<u8> { s.iter().copied().filter(|c| self.games.iter().filter(|g| g.stage != Stage::Regular && g.week < week && g.has(*c)).all(|g| g.winner() == Some(*c))).collect() };
        let ends = |l: &[u8]| -> Vec<[u8; 2]> { (0..l.len() / 2).map(|i| [l[i], l[l.len() - 1 - i]]).collect() };
        if week == FINAL {
            return match seeds.iter().flat_map(left).collect::<Vec<u8>>()[..] {
                [a, b, ..] => vec![if self.record(a).rate() >= self.record(b).rate() { [a, b] } else { [b, a] }],
                _ => Vec::new(),
            };
        }
        // (In the first of these weeks the best sit out, if there is nobody for them.)
        let out = if week == self.rules.opener() { self.rules.slots() as usize - self.rules.cut() } else { 0 };
        seeds.iter().flat_map(|s| { let l = left(s); ends(&l[out.min(l.len())..]) }).collect()
    }

    /// Whether a club is sure to play on, or sure not to.
    pub fn fate(&self, c: u8) -> Option<bool> {
        let cut = self.rules.cut();
        let h = self.half(c);
        let t = self.table_of(h);
        let left = |c: u8| self.games.iter().filter(|g| g.stage == Stage::Regular && g.played.is_none() && g.has(c)).count() as u32;
        let me = t.iter().find(|r| r.club == c)?;
        if (0..self.clubs.len() as u8).all(|c| left(c) == 0) {
            return Some(self.seeds()[h].contains(&c));
        }
        let many = self.rules.divisions as usize;
        let own = |r: &&super::Row| r.club != c && self.division(r.club) == self.division(c);
        // (Nobody of its division can catch it any more; or the places nobody wins a division for are enough.)
        if many > 1 && t.iter().filter(own).all(|r| r.won + left(r.club) < me.won) {
            return Some(true);
        }
        let above = t.iter().filter(|r| r.club != c && r.won + left(r.club) >= me.won).count();
        if above < cut - if many > 1 { many } else { 0 } {
            return Some(true);
        }
        let surely = |r: &&super::Row| r.club != c && r.won > me.won + left(c);
        let wins = many > 1 && !t.iter().any(|r| own(&r) && surely(&r));
        (!wins && t.iter().filter(surely).count() >= cut).then_some(false)
    }

    /// Kept before weeks after the season had numbers of their own: they followed the tenth.
    pub(super) fn shifts(&mut self) {
        let f = |w: &mut u32| if *w > 10 { *w += SEMIS - 11 };
        f(&mut self.week);
        self.games.iter_mut().for_each(|g| f(&mut g.week));
        self.wire.iter_mut().for_each(|g| f(&mut g.week));
        self.moves.iter_mut().for_each(|g| f(&mut g.week));
        self.offers.iter_mut().for_each(|g| f(&mut g.week));
        self.weekly.iter_mut().for_each(|g: &mut (u32, u32, [Uid; 2])| f(&mut g.1));
        self.past.iter_mut().for_each(|y| y.games.iter_mut().for_each(|g| f(&mut g.2)));
        for p in &mut self.people {
            p.days.iter_mut().for_each(|d| f(&mut d.week));
            p.notes.iter_mut().chain(&mut p.honors).for_each(|n| f(&mut n.week));
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Whatever a league is like, everybody plays as often as they should, never twice in a week, and a year ends with
    /// somebody who has won it.
    #[test]
    fn a_league_of_any_shape_goes_on() {
        let base = shaped(0);
        let big = Rules { roster: 40, rounds: 2, ..base.clone() };
        let all = [shaped(0), shaped(1), shaped(3), shaped(2), Rules { clubs: 12, divisions: 2, places: 6, byes: 1, ..big.clone() }, Rules { clubs: 20, divisions: 2, places: 10, games: 9, byes: 2, ..big.clone() }, Rules { clubs: 28, halves: 1, divisions: 7, places: 16, games: 6, ..big.clone() }, Rules { clubs: 16, halves: 1, games: 15, places: 12, ..big }, Rules { games: 5, byes: 2, places: 8, ..base.clone() }, Rules { halves: 1, games: 9, byes: 1, places: 6, minutes: 1, ..base.clone() }, Rules { games: 12, places: 6, rounds: 7, longest: 1, roster: 22, ..base.clone() }, Rules { games: 21, byes: 3, places: 2, money: false, minutes: 15, ties: true, roster: 16, ..base }];
        std::thread::scope(|s| {
            for (k, r) in all.into_iter().enumerate() {
                s.spawn(move || {
                    let mut l = League::with(40 + k as u64, r.clone(), k % 2 == 1);
                    while l.year < if r.clubs > 8 { 2 } else { 3 } {
                        if l.week == 1 && l.day == 0 && l.founding.is_none() {
                            for c in 0..r.clubs as u8 {
                                let mut on: Vec<u32> = l.games.iter().filter(|g| g.has(c)).map(|g| g.week).collect();
                                assert_eq!(on.len(), r.games as usize, "{r:?}");
                                on.sort_unstable();
                                on.dedup();
                                assert_eq!(on.len(), r.games as usize);
                            }
                            assert_eq!(l.games.iter().map(|g| g.week).max(), Some(r.weeks()));
                        }
                        let was = (l.year, l.week);
                        // (After the season: as many as there are places, two by two, and everybody who has won is where the
                        // lines lead.)
                        if l.week > r.weeks() && l.week <= FINAL && l.founding.is_none() {
                            let all = l.bracket();
                            let k = (l.week - l.rules.opener()) as usize;
                            assert_eq!(all.last().map(Vec::len), Some(1));
                            assert_eq!(all[0].iter().flat_map(|t| t.two).filter(|s| s.club.is_some()).count() as u32, r.places);
                            assert!(all[k].iter().all(|t| t.off() || t.game.is_some()), "{r:?} {}", l.week);
                            assert_eq!(all[k].iter().filter(|t| !t.off()).count(), l.games.iter().filter(|g| g.week == l.week).count());
                            assert!(all[k].iter().filter(|t| t.off()).all(|t| t.two.iter().any(|s| !s.nobody && s.seed <= 2 * r.places / 3)), "the best have the round off");
                        }
                        l.advance_week();
                        assert!(l.year > was.0 || l.week == l.rules.after(was.1), "{was:?} {}", l.week);
                    }
                    for y in &l.past {
                        assert_eq!(y.games.len() as u32, r.games * r.clubs / 2 + r.places - 1, "{r:?}");
                        assert!(y.champion != y.second);
                    }
                    assert_eq!(l.rules.rounds, r.rounds);
                });
            }
        });
    }

    /// Whoever is in a division with somebody meets them more often than anybody else, and nobody plays everything away.
    #[test]
    fn a_large_league_is_fair() {
        for (shape, seed) in [(2, 1), (2, 2), (2, 3)] {
            let l = League::with(seed, shaped(shape), false);
            let n = l.clubs.len() as u8;
            let met = |a: u8, b: u8| l.games.iter().filter(|g| g.has(a) && g.has(b)).count() as u32;
            for a in 0..n {
                let home = l.games.iter().filter(|g| g.home == a).count() as u32;
                assert!(home.abs_diff(l.rules.games - home) <= 3, "{a}: {home} at home");
                let (mut own, mut half, mut far) = (0, 0, 0);
                for b in (0..n).filter(|b| *b != a) {
                    let m = met(a, b);
                    assert!(m <= 3, "{a} and {b} meet {m} times");
                    if l.half(a) != l.half(b) { far += m } else if l.division(a) != l.division(b) { half += m } else {
                        assert!(m >= 1, "{a} never meets {b} of its division");
                        own += m;
                    }
                }
                if a % 9 == 0 { println!("{a}: {own} own, {half} in its half, {far} elsewhere, {home} at home"); }
                assert!(own >= 5 && half > far / 2, "{own} {half} {far}");
            }
            let mut by = vec![0; l.rules.weeks() as usize + 1];
            l.games.iter().for_each(|g| by[g.week as usize] += 1);
            println!("{by:?}");
            assert!(by[1..].iter().all(|n| *n >= 10 && *n <= 16));
        }
    }
}
