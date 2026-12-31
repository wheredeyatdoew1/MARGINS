//! What there is to tell about a club: who they are and where they come from, every season they have played, what they
//! have managed, whose names are in the books, and the Hall of Fame, which the managers of all clubs vote on.

use super::people::{Line, Person, Pos, Uid};
use super::staff::EYE;
use super::{FINAL, Kind, League, OPENING, QUARTERS, Row, SEMIS};
use crate::stage::CLUBS;
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

/// What somebody has written about a club (empty: what has always been told).
#[derive(Debug, Clone, PartialEq, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct About {
    pub bio: String,
    pub lore: String,
    pub founded: String,
}

/// The day each club was founded, how many years before the league that was, and what they tell about themselves.
const TOLD: [(&str, &str, u32, &str); 32] = [
    ("kites", "3 April", 58, "The infield flooded in their first spring, so they practiced on the grandstand roof. The wind took the only ball they had, and somebody went after it. They still leave one seat up there empty."),
    ("herons", "21 October", 64, "Their first field was under water twice a day. They learned to stand still until the tide was out, and to be the first to move after that. Visitors are never told when it comes back in."),
    ("moths", "31 October", 41, "No other club would lend them a field by day, so they played after midnight under one borrowed floodlight. Whoever is hurt here gets a bulb with their name on it, and it burns until they are back."),
    ("hares", "1 March", 52, "It began as a bet that nobody could cross the county before the evening train. Eleven of them did. The train is in the club's crest room, because they won that too."),
    ("mantas", "14 June", 47, "A storm put a cargo of unpainted units on their beach and nobody ever came to ask for them. They were pink by the weekend. The invoice is framed in the tunnel, still unpaid."),
    ("lanterns", "2 December", 73, "The dockers worked in the dark, and so did their first team, with a lamp on every shoulder. When the lights fail on Wharfside, nobody stops playing. The lights fail there more than they should."),
    ("salamanders", "8 August", 61, "The foundry poured the first units from what was left of a bridge. One went back into the fire to fetch its pilot, came out with a burned shoulder, and was never repainted. Everybody since has had it painted on."),
    ("yaks", "11 January", 69, "Snowed in for a whole winter with one ball and one rule: whoever has it, keeps walking. The rule is on the wall in the locker room. There is nothing else on that wall."),
    ("foxes", "29 September", 44, "They were founded to win back a stolen trophy and came home with two. Nobody has asked them about the second one in a way they had to answer."),
    ("owls", "13 November", 56, "A school for night watchmen with nobody to watch. They wrote down every play they saw through the fence of the club next door. The archive has more visitors than the stadium."),
    ("crabs", "17 July", 49, "The town voted on which way to build the field and the vote was a tie, so it lies sideways to everything else. Compasses are not allowed in the visitors' room."),
    ("beetles", "6 May", 38, "Too small for the league, they were told, so they carried their own goalposts to the meeting and put them up in the hall. The posts are still there. So is the hole in the ceiling."),
    ("whales", "25 February", 71, "The harbor bell rings once for a ship and twice for a touchdown. In a bad year sailors thought the port was closed."),
    ("cacti", "19 August", 36, "Their well ran dry on opening day. They won on nothing, liked it, and never had it dug again. Guests are asked to bring their own water and most of them forget."),
    ("frogs", "30 March", 45, "The marsh keeps whatever is dropped in it. Every spring it gives back one ball, and that is the one they open the season with. Nobody knows how many are left."),
    ("koi", "4 May", 88, "The oldest club there is, and the quietest about it. The pond behind the stadium holds one fish for every captain. They come to the edge before a home game and not for anybody else."),
    ("boars", "12 October", 66, "A forest road ended where they wanted a field, and they went on without the road. The first captain gave one speech in nineteen years. It was the word again."),
    ("toucans", "9 July", 40, "Started by the people who shouted the scores on market day. They call every play out loud before they run it, and have found that nobody believes them."),
    ("toadstools", "1 October", 29, "One evening there was a field and the next morning there was a club on it. The groundskeeper has worked there since before it was founded and doesn't like to talk about it."),
    ("comets", "16 November", 77, "They come around. That is what their grandparents said and what is written above the gate. Between two good years they keep a light on, so that the next one finds the way."),
    ("squids", "22 June", 34, "The ink got into the laundry in their first week and the other side couldn't find the ball for a half. There is a rule against it now. It has their name on it."),
    ("wasps", "7 August", 43, "Thrown out of two leagues before they had played a game in either. They kept both letters, and read them out before every kickoff."),
    ("snails", "18 April", 81, "It took them eleven years to finish the stadium and they walked to every away game until it was. They have never been on time and never not turned up."),
    ("rhinos", "26 January", 54, "The mesa has thunder without clouds. People say it is the old line, still practicing. The new line says it is them, and that they can stop whenever they like."),
    ("stags", "23 September", 63, "Every autumn somebody finds an antler on the fifty yard line. It has never been from any animal anybody knows. They hang it up, and that year begins."),
    ("anchors", "5 March", 79, "Their field is the deck of a ship that was never launched. It is moored to the town with four chains, and they check the chains before big games."),
    ("swans", "10 February", 50, "A ballet school and a scrapyard shared a wall until the wall came down. Both sides blamed the other and then somebody threw a ball over what was left."),
    ("cobras", "28 July", 46, "They let the first visitors score, and then the second time they didn't let them leave until it was even. It is considered good manners there."),
    ("crowns", "1 January", 75, "A king gave them the ground on the condition that they win on it. There is no king any longer, but they still send a letter with the score to the empty address, and it has never come back."),
    ("turtles", "15 May", 59, "They were behind in the first game they ever played, and on the way home, when they heard that it had been a draw. They have been careful with the clock ever since."),
    ("geodes", "20 December", 32, "A miner cracked open a rock and there was a football in it. That is the story, and they have the two halves of the rock. They fit."),
    ("badgers", "27 November", 67, "Their first stadium was meant to be torn down on a Monday. They were still in it on Tuesday, and have not come out yet."),
];

fn told(c: u8) -> &'static (&'static str, &'static str, u32, &'static str) {
    let id = CLUBS[c as usize].id.as_str();
    TOLD.iter().find(|t| t.0 == id).unwrap_or(&TOLD[0])
}

/// One season of a club.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Time {
    pub year: u32,
    pub row: Row,
    /// Which place, of how many.
    pub place: usize,
    pub of: usize,
    /// In which week of the games after the season it ended for them ([`FINAL`]: they lost the last one; 0: they had none).
    pub until: u32,
    pub champion: bool,
    /// Won and lost after the season.
    pub after: [u32; 2],
    /// It is still being played.
    pub now: bool,
}

/// One game, as one of the two sees it: theirs, the other's, whom against and when.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Won {
    pub score: [u32; 2],
    pub foe: u8,
    pub year: u32,
    pub week: u32,
}

/// Something a club can manage: in which seasons it did, and how far it is otherwise (of how much).
#[derive(Debug, Clone, PartialEq)]
pub struct Feat {
    pub name: &'static str,
    pub what: &'static str,
    pub years: Vec<u32>,
    pub so_far: Option<[u32; 2]>,
}

/// The most of something: how much, whose it is, for whom, and in which season (0: over a whole career).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Mark {
    pub much: i32,
    pub uid: Uid,
    pub club: u8,
    pub year: u32,
}

type Count = fn(&Line) -> i32;
/// What the books have marks for: in a season, over a career, and the longest one there was.
const MARKS: [(&str, Count); 9] = [
    ("PASSING YARDS", |l| l.pass),
    ("TOUCHDOWN PASSES", |l| l.pass_td as i32),
    ("RUSHING YARDS", |l| l.rush),
    ("RECEIVING YARDS", |l| l.recv),
    ("TOUCHDOWNS", |l| l.touchdowns() as i32),
    ("SACKS", |l| l.sacks as i32),
    ("INTERCEPTIONS", |l| l.ints as i32),
    ("TACKLES", |l| l.tackles as i32),
    ("FIELD GOALS", |l| l.goals[0] as i32),
];
const LONGEST: [(&str, Count); 4] = [("LONGEST RUN", |l| l.long[0]), ("LONGEST CATCH", |l| l.long[1]), ("LONGEST PASS", |l| l.long[2]), ("LONGEST FIELD GOAL", |l| l.far)];

/// A row of the books: what it is about, the best of the club and the best of anybody.
#[derive(Debug, Clone, PartialEq)]
pub struct Entry {
    pub name: &'static str,
    /// 0: in a season, 1: over a career, 2: at once.
    pub kind: u8,
    pub own: Option<Mark>,
    pub all: Option<Mark>,
}

/// Somebody who is in the Hall of Fame: since when, for which club, and how many of the managers wanted them there.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct Plaque {
    pub uid: Uid,
    pub year: u32,
    pub club: u8,
    pub votes: u32,
    pub of: u32,
}

/// Somebody the managers vote on: how often they have, and how many wanted them last time (of how many).
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct Waits {
    pub uid: Uid,
    pub tries: u32,
    pub last: [u32; 2],
}

/// So often somebody is voted on, and so many get in in a year at the most.
pub const TRIES: u32 = 5;
const CLASS: usize = 3;
/// What somebody has to have been for an ordinary manager to want them there ([`legacy`]).
const BAR: f32 = 44.0;
/// (A young league hasn't seen anybody for long, and asks for less.)
fn bar(year: u32) -> f32 {
    BAR * (0.4 + 0.6 * (year.saturating_sub(2) as f32 / 7.0).min(1.0))
}

/// What is left of a career once it is over: how good they were and for how long, and what they were honored for.
pub fn legacy(p: &Person) -> f32 {
    let played = p.career.iter().filter(|y| y.line.games > 0);
    let years: f32 = played.map(|y| 0.6 + 0.42 * (y.overall - 72.0).max(0.0)).sum();
    let honors: f32 = p.honors.iter().map(|n| match n.text.as_str() {
        "MOST VALUABLE PLAYER" => 9.0,
        "ATTACKER OF THE YEAR" | "DEFENDER OF THE YEAR" => 6.0,
        "ROOKIE OF THE YEAR" => 2.5,
        "CHAMPION" => 2.0,
        t if t.contains("PLAYER OF THE WEEK") => 0.5,
        _ => 0.0,
    }).sum();
    years + honors
}

/// Which club somebody has played for the longest.
pub fn home(p: &Person) -> Option<u8> {
    let mut n: BTreeMap<u8, (u32, f32)> = BTreeMap::new();
    for y in &p.career {
        let e = n.entry(y.club).or_default();
        *e = (e.0 + 1, e.1 + y.line.worth().max(0.0));
    }
    n.into_iter().max_by(|a, b| a.1.0.cmp(&b.1.0).then(a.1.1.total_cmp(&b.1.1))).map(|x| x.0)
}

/// What they will be remembered for, in one line.
pub fn deeds(p: &Person) -> String {
    let mut all = Line::default();
    p.career.iter().for_each(|y| all.add(&y.line));
    let n = p.career.iter().filter(|y| y.line.games > 0).count();
    let mut out = vec![format!("{n} SEASON{}", if n == 1 { "" } else { "S" })];
    let has = |t: &str| p.honors.iter().filter(|h| h.text == t).count();
    for (t, one, more) in [("CHAMPION", "TITLE", "TITLES"), ("MOST VALUABLE PLAYER", "MVP", "MVPS"), ("ATTACKER OF THE YEAR", "ATTACKER OF THE YEAR", "TIMES ATTACKER OF THE YEAR"), ("DEFENDER OF THE YEAR", "DEFENDER OF THE YEAR", "TIMES DEFENDER OF THE YEAR")] {
        match has(t) {
            0 => {}
            1 => out.push(if one.contains(' ') { one.into() } else { format!("1 {one}") }),
            k => out.push(format!("{k} {more}")),
        }
    }
    let best: Vec<(i32, &str)> = match p.pos {
        Pos::Passer => vec![(all.pass, "PASSING YARDS"), (all.pass_td as i32, "TOUCHDOWN PASSES")],
        Pos::Runner | Pos::Full => vec![(all.rush, "RUSHING YARDS"), (all.touchdowns() as i32, "TOUCHDOWNS")],
        Pos::Receiver | Pos::Tight => vec![(all.recv, "RECEIVING YARDS"), (all.touchdowns() as i32, "TOUCHDOWNS")],
        Pos::Tackle | Pos::Guard | Pos::Center => vec![(all.snaps as i32, "SNAPS")],
        Pos::Kicker => vec![(all.goals[0] as i32, "FIELD GOALS"), (all.far, "YARDS THE LONGEST")],
        Pos::Punter => vec![(all.punts as i32, "PUNTS")],
        _ => vec![(all.tackles as i32, "TACKLES"), (all.sacks as i32, "SACKS"), (all.ints as i32, "INTERCEPTIONS")],
    };
    out.extend(best.into_iter().filter(|x| x.0 > 0).map(|(n, what)| format!("{n} {}", if n == 1 { what.trim_end_matches('S') } else { what })));
    out.join(" / ")
}

impl League {
    // ---- Who they are ----
    /// What a club is called in this league, whichever one is looked at just now.
    pub fn nick(&self, c: u8) -> String {
        let own = self.shows(c).name;
        if own.is_empty() { crate::stage::first(c as usize).name.clone() } else { own }
    }
    pub fn bio(&self, c: u8) -> String {
        let own = &self.club(c).about.bio;
        if own.is_empty() { self.club(c).came.as_ref().map_or(&CLUBS[c as usize].about, |x| &x.bio).clone() } else { own.clone() }
    }
    pub fn lore(&self, c: u8) -> String {
        let own = &self.club(c).about.lore;
        if own.is_empty() { self.club(c).came.as_ref().map_or(told(c).3, |x| &x.lore).into() } else { own.clone() }
    }
    pub fn founded(&self, c: u8) -> String {
        let own = &self.club(c).about.founded;
        if let (true, Some(x)) = (own.is_empty(), &self.club(c).came) { x.founded.clone() } else if own.is_empty() { format!("{}, {} years before season 1", told(c).1, told(c).2) } else { own.clone() }
    }

    // ---- What they have played ----
    /// Every season of a club, the first one first; the one that is being played last, if they have played in it.
    pub fn times(&self, c: u8) -> Vec<Time> {
        let ends = |games: &mut dyn Iterator<Item = ([u8; 2], [u32; 2], u32)>| {
            let (mut until, mut after) = (0, [0; 2]);
            for (who, score, week) in games.filter(|g| g.2 >= OPENING && g.0.contains(&c)) {
                let k = (who[0] != c) as usize;
                until = until.max(week);
                after[(score[k] < score[1 - k]) as usize] += 1;
            }
            (until, after)
        };
        let mut out: Vec<Time> = self.past.iter().filter_map(|s| {
            let place = s.table.iter().position(|r| r.club == c)?;
            let (until, after) = ends(&mut s.games.iter().copied());
            Some(Time { year: s.year, row: s.table[place], place: place + 1, of: s.table.len(), until, champion: s.champion == c, after, now: false })
        }).collect();
        if self.past.last().is_none_or(|s| s.year != self.year) && self.games.iter().any(|g| g.has(c) && g.played.is_some()) {
            let table = self.table();
            let place = table.iter().position(|r| r.club == c).unwrap_or(0);
            let (until, after) = ends(&mut self.games.iter().filter_map(|g| g.played.as_ref().map(|p| (g.clubs(), p.score, g.week))));
            out.push(Time { year: self.year, row: table[place], place: place + 1, of: table.len(), until, champion: false, after, now: true });
        }
        out
    }

    /// Every game of a club, in the order in which they were played.
    pub fn every_game(&self, c: u8) -> Vec<Won> {
        let mut out = Vec::new();
        let mut add = |year: u32, list: Vec<([u8; 2], [u32; 2], u32)>| {
            let mut list: Vec<Won> = list.into_iter().filter(|g| g.0.contains(&c)).map(|(who, s, week)| {
                let k = (who[0] != c) as usize;
                Won { score: [s[k], s[1 - k]], foe: who[1 - k], year, week }
            }).collect();
            list.sort_by_key(|g| g.week);
            out.extend(list);
        };
        for s in &self.past {
            add(s.year, s.games.clone());
        }
        if self.past.last().is_none_or(|s| s.year != self.year) {
            add(self.year, self.games.iter().filter_map(|g| g.played.as_ref().map(|p| (g.clubs(), p.score, g.week))).collect());
        }
        out
    }

    // ---- What they have managed ----
    pub fn feats(&self, c: u8) -> Vec<Feat> {
        let (times, games) = (self.times(c), self.every_game(c));
        let over: Vec<&Time> = times.iter().filter(|t| !t.now).collect();
        let of = |f: &dyn Fn(&Time) -> bool| over.iter().filter(|t| f(t)).map(|t| t.year).collect::<Vec<u32>>();
        let titles = of(&|t| t.champion);
        let once = |f: &dyn Fn(&Won) -> bool| { let mut y: Vec<u32> = games.iter().filter(|g| f(g)).map(|g| g.year).collect(); y.dedup(); y };
        // (In a row, also from one season into the next.)
        let (mut run, mut best, mut runs) = (0u32, 0u32, Vec::new());
        for g in &games {
            run = if g.score[0] > g.score[1] { run + 1 } else { 0 };
            best = best.max(run);
            if run == 8 {
                runs.push(g.year);
            }
        }
        let wins: Vec<&Won> = games.iter().filter(|g| g.score[0] > g.score[1]).collect();
        let honored = |what: &str| self.past.iter().filter(|s| s.honors.iter().any(|(w, u)| w == what && *u != 0 && self.p(*u).career.iter().any(|y| y.year == s.year && y.club == c))).map(|s| s.year).collect::<Vec<u32>>();
        let most = |f: &dyn Fn(&Won) -> u32| games.iter().map(f).max().unwrap_or(0);
        let all = [
            Feat { name: "CHAMPIONS", what: "Win the final.", years: titles.clone(), so_far: None },
            Feat { name: "BACK TO BACK", what: "Win two finals in a row.", years: titles.windows(2).filter(|w| w[1] == w[0] + 1).map(|w| w[1]).collect(), so_far: None },
            Feat { name: "DYNASTY", what: "Win three finals within five seasons.", years: titles.windows(3).filter(|w| w[2] < w[0] + 5).map(|w| w[2]).collect(), so_far: Some([titles.len().min(3) as u32, 3]) },
            Feat { name: "FINALISTS", what: "Get as far as the final.", years: of(&|t| t.until == FINAL), so_far: None },
            Feat { name: "TOP OF THE TABLE", what: "Finish a season first.", years: of(&|t| t.place == 1), so_far: None },
            Feat { name: "PERFECT", what: "Win every game of a season.", years: of(&|t| t.row.lost + t.row.tied == 0 && t.row.won > 0), so_far: None },
            Feat { name: "OUT OF NOWHERE", what: "Win the final a year after finishing in the last third.", years: over.windows(2).filter(|w| w[1].champion && w[0].place * 3 > w[0].of * 2).map(|w| w[1].year).collect(), so_far: None },
            Feat { name: "WINLESS", what: "Lose every game of a season. Somebody has to.", years: of(&|t| t.row.won + t.row.tied == 0 && t.row.lost > 0), so_far: None },
            Feat { name: "ON A RUN", what: "Win eight games in a row.", years: runs, so_far: Some([best.min(8), 8]) },
            Feat { name: "A HUNDRED WINS", what: "Win a hundred games, whenever.", years: wins.get(99).map(|g| g.year).into_iter().collect(), so_far: Some([wins.len().min(100) as u32, 100]) },
            Feat { name: "FIFTY UP", what: "Score fifty points in a game.", years: once(&|g| g.score[0] >= 50), so_far: Some([most(&|g| g.score[0]).min(50), 50]) },
            Feat { name: "NOTHING GETS PAST", what: "Win a game without giving up a point.", years: once(&|g| g.score[1] == 0 && g.score[0] > 0), so_far: None },
            Feat { name: "NO MERCY", what: "Win a game by thirty five.", years: once(&|g| g.score[0] >= g.score[1] + 35), so_far: Some([most(&|g| g.score[0].saturating_sub(g.score[1])).min(35), 35]) },
            Feat { name: "THE BEST THERE IS", what: "Have the most valuable player.", years: honored("MOST VALUABLE PLAYER"), so_far: None },
            Feat { name: "GOOD EYE", what: "Have the rookie of the year.", years: honored("ROOKIE OF THE YEAR"), so_far: None },
            Feat { name: "FOR GOOD", what: "Have somebody in the Hall of Fame.", years: self.hall.iter().filter(|h| h.club == c).map(|h| h.year).collect(), so_far: None },
        ];
        // (How far they are is only told of what they haven't done.)
        all.into_iter().map(|f| Feat { so_far: f.so_far.filter(|_| f.years.is_empty()), ..f }).collect()
    }

    // ---- The books ----
    /// Who has the most of everything, for a club and in the whole league.
    pub fn marks(&self, c: u8) -> Vec<Entry> {
        let best = |a: &mut Option<Mark>, b: Mark| if b.much > a.map_or(0, |m| m.much) { *a = Some(b) };
        let new = |name, kind| Entry { name, kind, own: None, all: None };
        let mut out: Vec<Entry> = MARKS.iter().map(|m| new(m.0, 0)).chain(MARKS.iter().map(|m| new(m.0, 1))).chain(LONGEST.iter().map(|m| new(m.0, 2))).collect();
        for p in &self.people {
            let now = p.club.or(p.last_club).filter(|_| p.season.games > 0 && !p.retired && p.career.last().is_none_or(|y| y.year != self.year)).map(|k| (self.year, k, &p.season));
            let years: Vec<(u32, u8, &Line)> = p.career.iter().map(|y| (y.year, y.club, &y.line)).chain(now).collect();
            if years.is_empty() {
                continue;
            }
            for (k, (_, f)) in MARKS.iter().enumerate() {
                let (mut own, mut all) = (0, 0);
                for (year, club, line) in &years {
                    let m = Mark { much: f(line), uid: p.uid, club: *club, year: *year };
                    best(&mut out[k].all, m);
                    all += m.much;
                    if *club == c {
                        best(&mut out[k].own, m);
                        own += m.much;
                    }
                }
                let e = &mut out[MARKS.len() + k];
                best(&mut e.own, Mark { much: own, uid: p.uid, club: c, year: 0 });
                // (Over a career it counts for whom they played longest.)
                if all > e.all.map_or(0, |m| m.much) {
                    e.all = Some(Mark { much: all, uid: p.uid, club: home(p).or(p.club).unwrap_or(0), year: 0 });
                }
            }
            for (k, (_, f)) in LONGEST.iter().enumerate() {
                for (year, club, line) in &years {
                    let m = Mark { much: f(line), uid: p.uid, club: *club, year: *year };
                    let e = &mut out[2 * MARKS.len() + k];
                    best(&mut e.all, m);
                    if *club == c {
                        best(&mut e.own, m);
                    }
                }
            }
        }
        out
    }

    // ---- The Hall of Fame ----
    pub fn famous(&self, u: Uid) -> Option<&Plaque> {
        self.hall.iter().find(|h| h.uid == u)
    }

    /// The managers vote, once a year: on whoever has stopped by now and was any good.
    pub(super) fn votes(&mut self) {
        let mut rng = self.dice("hall", 0);
        let (n, bar) = (self.clubs.len() as u32, bar(self.year));
        let mut class: Vec<(Uid, u32)> = Vec::new();
        let mut left = Vec::new();
        for w in std::mem::take(&mut self.ballot) {
            let p = self.p(w.uid);
            let was = legacy(p);
            let votes = self.clubs.iter().filter(|c| {
                let gm = &c.staff[0];
                // (How well they judge, whom they have had themselves, what they pay for first; and the longer it goes on, the
                // milder they get.)
                let theirs = p.career.iter().filter(|y| y.club == c.id).count() as f32;
                let taste = rng.range(-1.0, 1.0) * (4.0 + 11.0 * (1.0 - gm.is[EYE]));
                was + taste + theirs.min(4.0) * 1.6 + 1.2 * w.tries as f32 >= bar
            }).count() as u32;
            class.push((w.uid, votes));
            left.push(Waits { tries: w.tries + 1, last: [votes, n], ..w });
        }
        class.retain(|(_, v)| v * 4 >= n * 3);
        class.sort_by_key(|(u, v)| (std::cmp::Reverse(*v), *u));
        class.truncate(CLASS);
        left.retain(|w| class.iter().all(|c| c.0 != w.uid) && w.tries < TRIES && w.last[0] * 10 >= n);
        self.ballot = left;
        for (u, votes) in class {
            let year = self.year;
            let club = home(self.p(u)).unwrap_or(0);
            self.hall.push(Plaque { uid: u, year, club, votes, of: n });
            self.p_mut(u).honors.push(super::people::Note { year, week: super::DRAMA, text: "HALL OF FAME".into() });
            let name = self.p(u).name();
            self.tell(Kind::Hall, Some(club), u, format!("{name} IS IN THE HALL OF FAME: {votes} OF {n} MANAGERS WANTED THEM THERE."));
        }
    }

    /// Somebody has stopped: are they anybody the managers have to think about?
    pub(super) fn may_be_famous(&mut self, u: Uid) {
        if legacy(self.p(u)) > bar(self.year) * 0.6 {
            self.ballot.push(Waits { uid: u, tries: 0, last: [0, 0] });
        }
    }
}

/// How a season ended for a club.
pub fn ended(t: &Time) -> &'static str {
    match t.until {
        _ if t.champion => "CHAMPIONS",
        _ if t.now && t.until == 0 => "STILL PLAYING",
        FINAL => "LOST THE FINAL",
        SEMIS => "SEMI FINALS",
        QUARTERS => "QUARTER FINALS",
        OPENING => "FIRST ROUND",
        _ => "NO PLAYOFFS",
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The books of a league that has gone on for a while hold together, and somebody is in the Hall of Fame by then.
    #[test]
    fn a_club_has_a_history() {
        let mut l = League::found(12);
        while l.year < 13 {
            l.advance_week();
        }
        while l.week < 5 {
            l.advance_week();
        }
        let n = l.clubs.len() as u8;
        let mut titles = 0;
        for c in 0..n {
            let t = l.times(c);
            assert!(t.len() == 13 && t[12].now && t[..12].iter().all(|t| t.row.won + t.row.lost + t.row.tied == 10 && !t.now));
            assert!(t.iter().all(|t| !t.champion || t.until == FINAL && t.after[1] == 0));
            titles += t.iter().filter(|t| t.champion).count();
            let g = l.every_game(c);
            assert_eq!(g.len() as u32, t.iter().map(|t| t.row.won + t.row.lost + t.row.tied + t.after[0] + t.after[1]).sum::<u32>());
            let f = l.feats(c);
            assert!(f.len() == 16 && f[0].years.len() == t.iter().filter(|t| t.champion).count());
            assert!(f.iter().all(|f| f.so_far.is_none_or(|s| s[0] < s[1] || f.name == "DYNASTY")), "{f:?}");
            assert!(!l.bio(c).is_empty() && l.lore(c).len() > 60 && l.founded(c).contains("before season 1"));
            // Nobody has a better mark for the club than anybody has in the whole league.
            for e in l.marks(c) {
                let (own, all) = (e.own.map_or(0, |m| m.much), e.all.map_or(0, |m| m.much));
                assert!(own <= all && all > 0, "{e:?}");
                assert!(e.kind == 1 || e.own.is_none_or(|m| m.club == c));
            }
        }
        assert_eq!(titles, 12);
        // The Hall: only those who have stopped, each of them once, and not everybody.
        let mut who: Vec<Uid> = l.hall.iter().map(|h| h.uid).collect();
        who.sort_unstable();
        who.dedup();
        assert!(who.len() == l.hall.len() && who.iter().all(|u| l.p(*u).retired));
        assert!(l.hall.iter().all(|h| h.votes * 4 >= h.of * 3 && h.year > 1));
        assert!(l.people.iter().all(|p| p.career.windows(2).all(|y| y[0].year < y[1].year) && (!p.retired || p.career.len() <= p.exp as usize + 1)));
        println!("{} in the hall, {} waiting, of {} who have stopped", who.len(), l.ballot.len(), l.people.iter().filter(|p| p.retired).count());
        for h in &l.hall { println!("{} {} {} {:.1} {}", h.year, l.p(h.uid).pos.short(), h.votes, legacy(l.p(h.uid)), deeds(l.p(h.uid))); }
        // (How many get in is a matter of chance in each league: over three of them it has to be about right.)
        let more: Vec<usize> = std::thread::scope(|s| [13, 14].map(|seed| s.spawn(move || {
            let mut l = League::found(seed);
            while l.year < 13 {
                l.advance_week();
            }
            l.hall.len()
        })).map(|t| t.join().unwrap()).to_vec());
        let all = who.len() + more.iter().sum::<usize>();
        assert!(who.len() >= 3 && more.iter().all(|n| *n >= 3) && (18..=78).contains(&all), "{} {more:?}", who.len());
    }
}
