//! What a league is like: how many games there are and who plays whom, who plays on after the season, and what a club may
//! spend. Some of it is settled once and for all when it is founded.

use super::people::Uid;
use super::{CAMP, FINAL, League, MONDAY, QUARTERS, SEMIS, SUNDAY, Stage, THURSDAY, half, shuffle};
use crate::stage::CLUBS;
use serde::{Deserialize, Serialize};

/// What the league has agreed on.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Rules {
    /// Millions a club may pay in a year (0, before it is founded: as much as the squads need), and the least anybody gets.
    pub cap: f32,
    pub least: f32,
    pub roster: u32,
    /// Until the end of which week trades are allowed.
    pub deadline: u32,
    pub rounds: u32,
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
}

impl Default for Rules {
    fn default() -> Rules {
        Rules { cap: 100.0, least: 0.7, roster: 18, deadline: 7, rounds: 3, games: 10, byes: 0, halves: 2, places: 4, minutes: 5, ties: false, money: true, longest: 4 }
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

pub const DIALS: [Dial; 16] = [
    Dial { name: "CLUBS", about: "Everybody there is. More of them need names and signs of their own first.", when: When::Never, head: Some(("THE LEAGUE", "How many clubs, and how they are divided.")), get: |_| CLUBS.len().to_string(), turn: |_, _| {}, yes: false },
    Dial { name: "HALVES", about: "Two halves with a table each, or one table for everybody.", when: When::Never, head: None, get: |r| r.halves.to_string(), turn: |r, by| r.halves = step(r.halves, by, 1, 2), yes: false },
    Dial { name: "GAMES EACH", about: "How often a club plays before it counts for everything.", when: When::Never, head: Some(("THE SEASON", "How long it runs, and how the games fall.")), get: |r| r.games.to_string(), turn: |r, by| r.games = step(r.games, by, 3, 21), yes: false },
    Dial { name: "BYE WEEKS", about: "Weeks off for each club, spread through the middle of the year.", when: When::Never, head: None, get: |r| r.byes.to_string(), turn: |r, by| r.byes = step(r.byes, by, 0, 3.min(r.games / 2)), yes: false },
    Dial { name: "QUARTER LENGTH", about: "Longer quarters mean more plays and more points, on the field and in a quick sim.", when: When::Always, head: Some(("A GAME", "The clock, and whether a tie can stand.")), get: |r| format!("{}:00", r.minutes), turn: |r, by| r.minutes = step(r.minutes, by, 1, 15), yes: false },
    Dial { name: "TIES CAN STAND", about: "Regular season only. After it, somebody always wins.", when: When::Always, head: None, get: |r| yes(r.ties), turn: |r, _| r.ties = !r.ties, yes: true },
    Dial { name: "CLUBS THAT PLAY ON", about: "With two halves, as many from each. With six, the best sit out the first round.", when: When::Between, head: Some(("AFTER THE SEASON", "Who goes on when the season is over.")), get: |r| r.places.to_string(), turn: |r, by| r.places = step(r.places, by * 2, 2, 8), yes: false },
    Dial { name: "TRADE DEADLINE", about: "The last week of the season in which clubs may trade.", when: When::Between, head: None, get: |r| format!("WEEK {}", r.deadline), turn: |r, by| r.deadline = step(r.deadline, by, 1, r.weeks()), yes: false },
    Dial { name: "CONTRACTS AND A CAP", about: "Without them money never comes into it: nobody costs too much, and no contract runs out.", when: When::Never, head: Some(("MONEY AND SQUADS", "What a club can spend, and how many it may keep.")), get: |r| yes(r.money), turn: |r, _| r.money = !r.money, yes: true },
    Dial { name: "SALARY CAP", about: "What a club may spend on its squad.", when: When::Between, head: None, get: |r| if r.cap <= 0.0 { "FITS ALL".into() } else { format!("{:.0}M", r.cap) }, turn: |r, by| r.cap = if r.cap <= 0.0 { if by > 0 { 100.0 } else { 0.0 } } else { let c = r.cap + 5.0 * by as f32; if c < 80.0 { 80.0 } else { c.min(300.0) } }, yes: false },
    Dial { name: "SQUAD LIMIT", about: "How many a club may keep. Enforced at training camp.", when: When::Between, head: None, get: |r| r.roster.to_string(), turn: |r, by| r.roster = step(r.roster, by, 16, 22), yes: false },
    Dial { name: "DRAFT ROUNDS", about: "Picks are dealt three years ahead, so this can't change later.", when: When::Never, head: None, get: |r| r.rounds.to_string(), turn: |r, by| r.rounds = step(r.rounds, by, 1, 7), yes: false },
    Dial { name: "LONGEST DEAL", about: "The most years a club may offer at once.", when: When::Between, head: None, get: |r| r.longest.to_string(), turn: |r, by| r.longest = step(r.longest, by, 1, 6), yes: false },
    Dial { name: "MINIMUM WAGE", about: "What somebody at the end of a bench costs.", when: When::Between, head: None, get: |r| format!("{:.1}M", r.least), turn: |r, by| r.least = ((r.least * 10.0).round() + by as f32).clamp(1.0, 20.0) / 10.0, yes: false },
    Dial { name: "", about: "", when: When::Never, head: None, get: |_| String::new(), turn: |_, _| {}, yes: false },
    Dial { name: "", about: "", when: When::Never, head: None, get: |_| String::new(), turn: |_, _| {}, yes: false },
];
/// How many of them there are.
pub const SET: usize = 14;

/// Leagues to start from.
pub const SHAPES: [(&str, &str); 3] = [
    ("THE FAMILIAR SHAPE", "Two halves of four, ten games each, and the best two of each half play on."),
    ("ONE TABLE", "No halves. Everybody plays everybody twice over fourteen weeks, and the best four play on."),
    ("SOMETHING SMALLER", "Everybody once in seven weeks, short quarters, and straight to the final."),
];
pub fn shaped(k: usize) -> Rules {
    let r = Rules { cap: 0.0, ..Default::default() };
    match k {
        1 => Rules { halves: 1, games: 14, byes: 0, deadline: 9, ..r },
        2 => Rules { halves: 1, games: 7, places: 2, minutes: 3, deadline: 5, rounds: 2, ..r },
        _ => r,
    }
}

impl Rules {
    /// How long the season is, before anybody plays on.
    pub fn weeks(&self) -> u32 {
        self.games + self.byes
    }
    /// The first week in which only some are left.
    pub fn opener(&self) -> u32 {
        match self.places {
            0..=2 => FINAL,
            3..=4 => SEMIS,
            _ => QUARTERS,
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
        format!("{} clubs in {}, {} weeks, {} games each, quarters of {quarter}. {} play on.", CLUBS.len(), if self.halves == 2 { "two halves" } else { "one table" }, self.weeks(), self.games, self.places)
    }
    /// Everything in its bounds.
    pub fn sane(mut self) -> Rules {
        self.games = self.games.clamp(3, 21);
        self.byes = self.byes.min(3).min(self.games / 2);
        self.halves = self.halves.clamp(1, 2);
        self.places = (self.places.clamp(2, 8) / 2) * 2;
        self.minutes = self.minutes.clamp(1, 15);
        (self.roster, self.rounds, self.longest) = (self.roster.clamp(16, 22), self.rounds.clamp(1, 7), self.longest.clamp(1, 6));
        self.deadline = self.deadline.clamp(1, self.weeks());
        self
    }
}

impl League {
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
    /// one table everybody meets everybody; the other way round each time. Weeks with only two games are byes for the rest.
    pub(super) fn schedule(&mut self) {
        let mut rng = self.dice("schedule", 0);
        let mut cycle: Vec<Vec<[u8; 2]>> = Vec::new();
        if self.rules.halves == 2 {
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
            let mut of: Vec<u8> = (0..CLUBS.len() as u8).collect();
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
        // Byes: a week in the middle becomes two, with half of its games in each.
        let n = weeks.len();
        let byes = self.rules.byes as usize;
        for k in (0..byes).rev() {
            let at = (n * (2 * k + 2) / (2 * byes + 2)).min(n - 1);
            let rest = weeks[at].split_off(2);
            weeks.insert(at + 1, rest);
        }
        self.games.clear();
        for (w, mut list) in weeks.into_iter().enumerate() {
            shuffle(&mut list, &mut rng);
            let days = if list.len() > 2 { [THURSDAY, SUNDAY, SUNDAY, MONDAY] } else { [SUNDAY, MONDAY, MONDAY, MONDAY] };
            for (g, day) in list.into_iter().zip(days) {
                self.new_game(w as u32 + 1, day, Stage::Regular, g);
            }
        }
    }

    /// Those who play on, the best first, by table.
    pub fn seeds(&self) -> Vec<Vec<u8>> {
        (0..self.rules.halves as usize).map(|h| self.table_of(h).iter().take(self.rules.cut()).map(|r| r.club).collect()).collect()
    }

    /// Who meets whom in a week after the season; the better one is at home.
    pub fn meets(&self, week: u32) -> Vec<[u8; 2]> {
        let seeds = self.seeds();
        // Those of a table who are still in it.
        let left = |s: &Vec<u8>, stage: Stage| -> Vec<u8> {
            s.iter().copied().filter(|c| self.games.iter().filter(|g| g.stage == stage && g.has(*c)).all(|g| g.winner() == Some(*c))).collect()
        };
        let ends = |l: &[u8]| -> Vec<[u8; 2]> { (0..l.len() / 2).map(|i| [l[i], l[l.len() - 1 - i]]).collect() };
        match week {
            QUARTERS => seeds.iter().flat_map(|s| {
                // (With six the best of each half, or the best two, sit out.)
                let out = (self.rules.places == 6) as usize * if seeds.len() == 1 { 2 } else { 1 };
                ends(&s[out.min(s.len())..])
            }).collect(),
            SEMIS => seeds.iter().flat_map(|s| ends(&left(s, Stage::Quarter))).collect(),
            _ => {
                let won: Vec<u8> = if self.rules.places == 2 { seeds.concat() } else { seeds.iter().flat_map(|s| left(&left(s, Stage::Quarter), Stage::Semi)).collect() };
                match won[..] {
                    [a, b, ..] => vec![if self.record(a).rate() >= self.record(b).rate() { [a, b] } else { [b, a] }],
                    _ => Vec::new(),
                }
            }
        }
    }

    /// Whether a club is sure to play on, or sure not to.
    pub fn fate(&self, c: u8) -> Option<bool> {
        let cut = self.rules.cut();
        let t = self.table_of(if self.rules.halves == 2 { half(c) } else { 0 });
        let left = |c: u8| self.games.iter().filter(|g| g.stage == Stage::Regular && g.played.is_none() && g.has(c)).count() as u32;
        let me = t.iter().find(|r| r.club == c)?;
        if (0..self.clubs.len() as u8).all(|c| left(c) == 0) {
            return Some(t.iter().take(cut).any(|r| r.club == c));
        }
        let above = t.iter().filter(|r| r.club != c && r.won + left(r.club) >= me.won).count();
        if above < cut {
            return Some(true);
        }
        let surely = t.iter().filter(|r| r.club != c && r.won > me.won + left(c)).count();
        (surely >= cut).then_some(false)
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
        let all = [shaped(0), shaped(1), shaped(2), Rules { games: 5, byes: 2, places: 8, ..base.clone() }, Rules { halves: 1, games: 9, byes: 1, places: 6, minutes: 1, ..base.clone() }, Rules { games: 12, places: 6, rounds: 7, longest: 1, roster: 22, ..base.clone() }, Rules { games: 21, byes: 3, places: 2, money: false, minutes: 15, ties: true, roster: 16, ..base }];
        std::thread::scope(|s| {
            for (k, r) in all.into_iter().enumerate() {
                s.spawn(move || {
                    let mut l = League::with(40 + k as u64, r.clone(), k % 2 == 1);
                    while l.year < 3 {
                        if l.week == 1 && l.day == 0 && l.founding.is_none() {
                            for c in 0..8u8 {
                                let mut on: Vec<u32> = l.games.iter().filter(|g| g.has(c)).map(|g| g.week).collect();
                                assert_eq!(on.len(), r.games as usize, "{r:?}");
                                on.sort_unstable();
                                on.dedup();
                                assert_eq!(on.len(), r.games as usize);
                            }
                            assert_eq!(l.games.iter().map(|g| g.week).max(), Some(r.weeks()));
                        }
                        let was = (l.year, l.week);
                        l.advance_week();
                        assert!(l.year > was.0 || l.week == l.rules.after(was.1), "{was:?} {}", l.week);
                    }
                    for y in &l.past {
                        assert_eq!(y.games.len() as u32, r.games * 4 + r.places - 1, "{r:?}");
                        assert!(y.champion != y.second);
                    }
                    assert_eq!(l.rules.rounds, r.rounds);
                });
            }
        });
    }
}
