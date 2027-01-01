//! What a match is besides its plays: how it is announced, what stands there between the quarters, a half time with the
//! numbers, the best of them and the best plays once more, and the same when it is over. The game stands still
//! meanwhile; every page goes on by itself, or as soon as somebody wants it to. And the way from the game to any of that
//! and back: a band in a club's colours that crosses the picture.

use crate::kit::{BONE, C, DIM, Face, INK, LIT, LINE, Out, barcode, center, comes, decode, does, does_wide, fine, fit, frame, logo, mid, mix, on, rect, right, ruler, see, wide};
use crate::pilot::{Crew, GOOD, Mood};
use crate::replay::Replay;
use crate::ui::{club_of, scale};
use glam::Vec3;
use margins::league::people::{Line, Uid};
use margins::league::record::{self, End, Kick, Snap, Totals};
use margins::play::Play;
use margins::stage::CLUBS;
use russet_core::snapshot::Snapshot;
use russet_core::App;
use russet_ecs::World;
use russet_render::inset::{Model, Piece, Point, Window};
use russet_render::{Inset, UiShape, View};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Kind {
    Opening,
    /// This many quarters are over.
    Quarter(u32),
    Half,
    Final,
    /// Only a look at the pilots, between two plays.
    Bay,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Page {
    Title,
    Score,
    Numbers,
    Best,
    /// The nth of the best plays.
    Again(usize),
    /// Where the pilots sit.
    Bay,
}

impl Page {
    /// How long it stays (s).
    fn stays(self) -> f32 {
        match self {
            Page::Title => 6.0,
            Page::Score => 5.5,
            Page::Numbers => 8.0,
            Page::Best => 8.0,
            Page::Again(_) | Page::Bay => f32::MAX,
        }
    }
}

/// A play that is worth seeing again later: everything as it was after it, and the tape.
pub struct High {
    pub weight: u32,
    pub snap: Snapshot,
    pub play: Play,
    pub tape: Replay,
    pub what: String,
    pub when: String,
    quarter: u32,
    /// Whose moment it was.
    club: u32,
    /// Those who did something good in it.
    robots: Vec<String>,
}

/// From this weight on it is one of the best plays of a match; what weighs less only counts for whoever did it.
const GREAT: u32 = 200;

/// Who did something good in that play.
fn by(s: &Snap) -> Vec<Uid> {
    let all = match s.end {
        End::Flag | End::Missed | End::Astray | End::Touchback | End::Fair => [0; 2],
        End::House | End::Back | End::Blocked | End::Ours | End::Picked | End::PickSix | End::Lost => [s.other, 0],
        End::Sack | End::Safety => [s.stop, 0],
        End::Good => [s.ball, 0],
        End::Downed => [s.ball, 0],
        _ if s.kicked() => [0; 2],
        _ if s.stopped || s.end == End::Tackled && s.yards <= 0 => [s.stop, s.other],
        End::Dropped | End::Wide | End::Incomplete | End::Kept => [s.other, 0],
        _ if s.pass => [s.ball, s.passer],
        _ => [s.ball, 0],
    };
    all.into_iter().filter(|u| *u != 0).collect()
}

/// Somebody of a club by their number: which robot that is, and what they are called.
pub fn named(w: &World, crew: &Crew, p: &Play, side: usize, k: usize) -> Option<(String, String)> {
    let parts = &w.resource::<russet_core::grunge::Parts>().0;
    let size = margins::wear::Size::of(p.eleven != 0, margins::play::squad(parts, side as u32).count());
    let robot = &parts[margins::play::robot(parts, margins::cast::of(w).is_some(), side as u32, k, size)?].name;
    let name = crew.called(robot).unwrap_or_else(|| format!("{} {}", club_of(p, side as u32).0, robot.rsplit('_').next().unwrap_or("")));
    Some((robot.clone(), name.to_uppercase()))
}

/// The last play, if it is worth seeing again later. `tape`: what there is of it.
pub fn high(app: &App, crew: &Crew, p: &Play, snaps: &[Snap], who: &[Vec<Uid>; 2], tape: Replay) -> Option<High> {
    let s = *snaps.last()?;
    let of = |u: Uid| (0..2).find_map(|c| who[c].iter().position(|x| *x == u && u != 0).and_then(|k| named(&app.world, crew, p, c, k)));
    let robots: Vec<String> = by(&s).into_iter().filter_map(of).map(|x| x.0).collect();
    // (Less will do for somebody of whom there may be nothing better: a first down, a few yards, a stop.)
    let some = s.weight() > 0 || matches!(s.end, End::Tackled | End::Out) && s.kick == Kick::No && (s.first || s.yards >= 6 || s.yards <= 0);
    if !some || s.weight() < 2 && robots.is_empty() {
        return None;
    }
    let what = tells(&s, |u| of(u).map(|x| x.1));
    // (The longer it went the better.)
    let weight = 100 * s.weight() + s.yards.clamp(0, 99) as u32;
    Some(High { weight, snap: app.snapshot().inspect_err(|e| eprintln!("[margins] {e}")).ok()?, play: *p, tape, what, when: when(s.quarter, s.left), quarter: s.quarter as u32, club: if matches!(s.end, End::House | End::Back | End::Picked | End::PickSix | End::Lost | End::Sack | End::Safety | End::Blocked | End::Missed) { 1 - s.side.min(1) as u32 } else { s.side as u32 }, robots })
}

/// So many are kept of each half.
const KEEPS: usize = 3;

/// And of whatever anybody did, and of all of that together (each is some megabytes).
const EACH: usize = 2;
const SMALL: usize = 12;

/// Which of them goes, if one does: neither one of the best of its half nor of whoever did it, or the least of too many
/// that are only somebody's (weight, in the second half, whose).
fn goes(all: &[(u32, bool, &[String])]) -> Option<usize> {
    // (Of two that are as good the later one stays.)
    let better = |k: usize, f: &dyn Fn(usize) -> bool| (0..all.len()).filter(|&j| j != k && f(j) && (all[j].0, j) > (all[k].0, k)).count();
    let best = |k: usize| all[k].0 >= GREAT && better(k, &|j| all[j].0 >= GREAT && all[j].1 == all[k].1) < KEEPS;
    let own = |k: usize| all[k].2.iter().any(|r| better(k, &|j| all[j].2.contains(r)) < EACH);
    let rest: Vec<usize> = (0..all.len()).filter(|&k| !best(k)).collect();
    rest.iter().copied().find(|&k| !own(k)).or_else(|| if rest.len() > SMALL { rest.into_iter().min_by_key(|&k| (all[k].0, k)) } else { None })
}

/// Puts one more among the best, and drops whatever needn't be kept any longer.
pub fn keeps(all: &mut Vec<High>, one: High) {
    all.push(one);
    while let Some(k) = goes(&all.iter().map(|h| (h.weight, h.quarter > 2, &h.robots[..])).collect::<Vec<_>>()) {
        all.remove(k);
    }
}

/// One of the best on a side.
pub struct Star {
    pub side: usize,
    pub robot: String,
    pub name: String,
    pub lines: Vec<(String, &'static str)>,
    pub worth: f32,
}

/// All that is said on the pages.
pub struct Facts {
    pub clubs: [u32; 2],
    pub names: [(String, C); 2],
    pub over: String,
    pub score: [u32; 2],
    pub quarters: [[u32; 2]; 4],
    pub totals: [Totals; 2],
    pub stars: Vec<Star>,
}

fn stands(l: &Line) -> (f32, Vec<(String, &'static str)>) {
    let mut all: Vec<(f32, String, &'static str)> = Vec::new();
    let mut say = |worth: f32, v: String, what| if worth > 0.0 { all.push((worth, v, what)) };
    let td = |n: u32| 20.0 * n as f32;
    say(l.pass as f32 * 0.45, l.pass.to_string(), "PASSING YARDS");
    say(td(l.pass_td) * 0.7, l.pass_td.to_string(), if l.pass_td == 1 { "TOUCHDOWN PASS" } else { "TOUCHDOWN PASSES" });
    say(l.recv as f32, l.recv.to_string(), "RECEIVING YARDS");
    say(l.rush as f32, l.rush.to_string(), "RUSHING YARDS");
    let runs = l.recv_td + l.rush_td;
    say(td(runs), runs.to_string(), if runs == 1 { "TOUCHDOWN" } else { "TOUCHDOWNS" });
    say(4.0 * l.rec as f32, l.rec.to_string(), if l.rec == 1 { "CATCH" } else { "CATCHES" });
    say(5.0 * l.tackles as f32, l.tackles.to_string(), if l.tackles == 1 { "TACKLE" } else { "TACKLES" });
    say(16.0 * l.sacks as f32, l.sacks.to_string(), if l.sacks == 1 { "SACK" } else { "SACKS" });
    say(30.0 * l.ints as f32, l.ints.to_string(), if l.ints == 1 { "INTERCEPTION" } else { "INTERCEPTIONS" });
    say(18.0 * l.forced as f32, l.forced.to_string(), if l.forced == 1 { "FORCED FUMBLE" } else { "FORCED FUMBLES" });
    let worth = all.iter().map(|x| x.0).sum::<f32>() - 14.0 * (l.picked + l.fum) as f32;
    all.sort_by(|a, b| b.0.total_cmp(&a.0));
    (worth, all.into_iter().take(3).map(|x| (x.1, x.2)).collect())
}

impl Facts {
    /// `who`: everybody by number, home and away; `named`: which robot that is, and what they are called.
    pub fn of(p: &Play, snaps: &[Snap], who: &[Vec<Uid>; 2], over: String, named: impl Fn(usize, usize) -> Option<(String, String)>) -> Facts {
        let sums = record::sums(snaps, who);
        let mut stars: Vec<Star> = Vec::new();
        for (side, men) in who.iter().enumerate() {
            let best = men.iter().enumerate().filter_map(|(k, u)| sums.get(u).map(|l| (k, stands(l)))).filter(|x| x.1.0 > 0.0).max_by(|a, b| a.1.0.total_cmp(&b.1.0));
            if let Some((k, (worth, lines))) = best && let Some((robot, name)) = named(side, k) {
                stars.push(Star { side, robot, name, lines, worth });
            }
        }
        Facts {
            clubs: p.clubs,
            names: [0, 1].map(|i| (CLUBS.get(p.clubs[i] as usize).map_or(String::new(), |c| c.name.to_uppercase()), club_of(p, i as u32).1)),
            over,
            score: p.score,
            quarters: record::quarters(snaps),
            totals: record::totals(snaps),
            stars,
        }
    }

    /// Who decided it: the best of whoever won.
    fn player(&mut self) {
        let won = if self.score[0] == self.score[1] { None } else { Some((self.score[1] > self.score[0]) as usize) };
        self.stars.sort_by(|a, b| (won == Some(b.side)).cmp(&(won == Some(a.side))).then(b.worth.total_cmp(&a.worth)));
        self.stars.truncate(1);
    }
}

/// What a play was, in one line.
pub fn tells(s: &Snap, name: impl Fn(Uid) -> Option<String>) -> String {
    let of = |u: Uid| name(u).unwrap_or_default();
    let what = match (s.kick, s.end) {
        (Kick::Goal, End::Good) => format!("{} YARD FIELD GOAL", s.far),
        (_, End::House) => "KICK RETURN TOUCHDOWN".into(),
        (_, End::Blocked) => "BLOCKED KICK".into(),
        (_, End::PickSix) => return format!("{} RETURNS IT FOR SIX", of(s.other)),
        (_, End::Picked) => return format!("{} INTERCEPTS", of(s.other)),
        (_, End::Lost) => return format!("{} FORCES A FUMBLE", of(s.other)),
        (_, End::Kept) if s.other != 0 => return format!("{} KNOCKS IT LOOSE", of(s.other)),
        (_, End::Incomplete) if s.other != 0 => return format!("{} KNOCKS IT AWAY", of(s.other)),
        (_, End::Ours) => "KICK RECOVERED".into(),
        (_, End::Safety) => "SAFETY".into(),
        (_, End::Tackled) if s.stop != 0 && s.kick == Kick::No && (s.stopped || s.yards <= 0) => return format!("{} WITH THE STOP", of(s.stop)),
        (_, End::Sack) => return format!("{} WITH THE SACK", of(s.stop)),
        (_, End::Touchdown) => format!("{} YARD TOUCHDOWN {}", s.yards, if s.pass { "CATCH" } else { "RUN" }),
        _ if s.kick != Kick::No => format!("{} YARD RETURN", s.yards),
        _ => format!("{} YARD {}", s.yards, if s.pass { "CATCH" } else { "RUN" }),
    };
    let who = if matches!(s.end, End::House | End::Blocked | End::Ours) || s.kick != Kick::No && s.end == End::Back { s.other } else { s.ball };
    let who = of(who);
    if who.is_empty() { what } else { format!("{who}, {what}") }
}

/// The same of a play nobody has seen, whatever it was.
pub fn told(s: &Snap, name: impl Fn(Uid) -> Option<String>) -> String {
    let of = |u: Uid| name(u).unwrap_or_default();
    match (s.kick, s.end) {
        (Kick::Point, End::Good) => "THE EXTRA POINT IS GOOD".into(),
        (Kick::Point, _) => "THE EXTRA POINT IS NO GOOD".into(),
        (Kick::Two, End::Touchdown) => "THE TWO POINT TRY IS GOOD".into(),
        (Kick::Two, _) => "THE TWO POINT TRY FAILS".into(),
        (Kick::Goal, End::Missed) => format!("NO GOOD FROM {} YARDS", s.far),
        (Kick::Punt, End::Fair | End::Downed) => format!("{} YARD PUNT", s.far),
        (_, End::Touchback) => "TOUCHBACK".into(),
        (_, End::Astray) => "KICKED OUT OF BOUNDS".into(),
        (_, End::Dropped) => format!("{} DROPS IT", of(s.ball)),
        (_, End::Incomplete | End::Wide) if s.other == 0 || s.end == End::Wide => format!("INCOMPLETE FOR {}", of(s.ball)),
        (Kick::No, End::Tackled | End::Out) if s.pass => format!("{} TO {}, {} YARDS", of(s.passer), of(s.ball), s.yards),
        (Kick::No, End::Tackled | End::Out) => format!("{} RUNS FOR {} YARDS", of(s.ball), s.yards),
        _ => tells(s, name),
    }
}

/// When it was.
pub fn when(quarter: u8, left: f32) -> String {
    let s = left.max(0.0).ceil() as u32;
    format!("{} QUARTER {}:{:02}", NTH[(quarter.clamp(1, 4) - 1) as usize], s / 60, s % 60)
}

const NTH: [&str; 4] = ["1ST", "2ND", "3RD", "4TH"];

/// A sheet of glass before an eye that looks along -x: whatever is drawn onto a board shows in it.
pub fn glass() -> Model {
    let at = |y: f32, z: f32| Point { pos: [0.0, y, z], rgba: [255, 255, 255, 0], uv: [0.5; 2], ..Point::default() };
    Model { points: vec![at(-2.0, -2.0), at(2.0, -2.0), at(2.0, 2.0), at(-2.0, 2.0)], idx: vec![0, 1, 2, 0, 2, 3], image: None }
}
/// The small picture ([`Show::draw_small`]) through that glass, which is model `pane`.
pub fn through(pane: u32, board: u32, size: (f32, f32)) -> Inset {
    let [_, _, w, h] = Show::small_at(size);
    let view = View { eye: Vec3::X, target: Vec3::ZERO, fov_y_deg: 60.0, near: 0.1, far: 10.0 };
    Inset { size: [w, h], fine: 1.0, view, ink_wide: 0.0, pieces: vec![Piece { model: pane, part: [0, 6], window: Window::Out { board, of: [1.0; 2] }, ..Piece::default() }], ..Inset::default() }
}
/// Which board it is, once they are all there.
pub fn points(all: &mut [Inset], pane: Option<u32>, board: u32) {
    all.iter_mut().flat_map(|i| &mut i.pieces).filter(|p| Some(p.model) == pane).for_each(|p| p.window = Window::Out { board, of: [1.0; 2] });
}

/// What is behind the picture once it is covered.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Next {
    Replay,
    Game,
    Show(Kind),
    Page,
    /// A play of another game, and back from there.
    Cut,
    Back,
}

/// What somebody wants from it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Wants {
    Nothing,
    Next,
    Out,
}

pub struct Show {
    pub kind: Kind,
    pages: Vec<Page>,
    at: usize,
    since: f32,
    clock: f32,
    facts: Facts,
    moods: [Mood; 2],
    /// The game as it is, while something else is on the field.
    now: Option<Snapshot>,
    reel: Replay,
    over: bool,
    /// What whoever is asked in the bay did in this match: which of the plays, which of those is on, since when, and
    /// from where it is seen.
    clips: Vec<usize>,
    clip: Option<usize>,
    came: f32,
    seen: Option<View>,
}

/// How long a play in the small picture is at most: its end counts (s).
const SHORT: f32 = 9.0;

impl Show {
    /// `highs`: the best plays, those of this half first or all of them. `bay`: the pilots can be seen.
    pub fn new(kind: Kind, mut facts: Facts, highs: &[High], plays: bool, bay: bool) -> Show {
        let half = matches!(kind, Kind::Half);
        let mut best: Vec<usize> = (0..highs.len()).filter(|k| highs[*k].weight >= GREAT && (!half || highs[*k].quarter <= 2)).collect();
        best.sort_by_key(|k| std::cmp::Reverse(highs[*k].weight));
        best.truncate(if plays { KEEPS } else { 0 });
        best.sort();
        let again = best.into_iter().map(Page::Again);
        let some = facts.totals.iter().any(|t| t.plays > 0);
        let mut pages = match kind {
            Kind::Opening => vec![Page::Title],
            Kind::Quarter(_) => vec![Page::Score, Page::Bay],
            Kind::Half => [Page::Score, Page::Bay, Page::Numbers].into_iter().chain(again).chain([Page::Best]).collect(),
            Kind::Final => [Page::Score, Page::Best, Page::Bay].into_iter().chain(again).chain([Page::Numbers]).collect(),
            Kind::Bay => vec![Page::Bay],
        };
        if kind == Kind::Final {
            facts.player();
        }
        pages.retain(|p| !(*p == Page::Best && facts.stars.is_empty() || *p == Page::Numbers && !some || *p == Page::Bay && !bay));
        Show { kind, pages, at: 0, since: 0.0, clock: 0.0, facts, moods: Default::default(), now: None, reel: Replay::default(), over: false, clips: Vec::new(), clip: None, came: 0.0, seen: None }
    }

    /// Whether nothing comes after this page.
    pub fn last(&self) -> bool {
        self.over || self.at + 1 >= self.pages.len()
    }

    pub fn page(&self) -> Page {
        self.pages[self.at.min(self.pages.len() - 1)]
    }

    /// Which page of how many, among the plays once more.
    fn nth(&self) -> (usize, usize) {
        let all: Vec<usize> = (0..self.pages.len()).filter(|k| matches!(self.pages[*k], Page::Again(_))).collect();
        (all.iter().position(|k| *k == self.at).map_or(0, |k| k + 1), all.len())
    }

    /// Goes on by `dt`. True: this page is over, and whatever crosses the picture may come.
    pub fn step(&mut self, crew: &Crew, dt: f32, wants: Wants) -> bool {
        self.since += dt;
        self.clock += dt;
        for (m, s) in self.moods.iter_mut().zip(&self.facts.stars) {
            m.feel(crew, &s.robot, GOOD, dt);
        }
        if wants == Wants::Out {
            self.over = true;
        }
        if self.page() == Page::Bay {
            // (That has its own way of going on: see [`crate::bay`].)
            return self.over;
        }
        let done = if let Page::Again(_) = self.page() { self.reel.on() && self.reel.at() >= self.reel.to - 0.42 } else { self.since > self.page().stays() };
        // (Not before anybody has seen it.)
        wants != Wants::Nothing && self.since > 0.35 || done
    }

    /// How long all of it has been on (s).
    pub fn lasted(&self) -> f32 {
        self.clock
    }

    /// The next page, while the picture is covered. False: that was all.
    pub fn turns(&mut self, app: &mut App, highs: &[High]) -> bool {
        self.home(app);
        self.at += 1;
        self.since = 0.0;
        if self.over || self.at >= self.pages.len() {
            return false;
        }
        self.begins(app, highs) || self.turns(app, highs)
    }

    /// What the page needs. False: it can't be shown.
    pub fn begins(&mut self, app: &mut App, highs: &[High]) -> bool {
        let Page::Again(k) = self.page() else { return true };
        let Some(h) = highs.get(k) else { return false };
        let Ok(now) = app.snapshot() else { return false };
        if app.restore(&h.snap).is_err() {
            return false;
        }
        self.now = Some(now);
        self.reel = h.tape.kept_so();
        self.reel.starts(&app.world, &h.play) || {
            self.home(app);
            false
        }
    }

    /// Whoever is asked is this one (their robot, with or without the side it plays on): what there is of theirs is shown
    /// beside it.
    pub fn about(&mut self, highs: &[High], robot: &str) {
        let theirs = |r: &str| r == robot || margins::stage::who(r) == robot;
        let mut all: Vec<usize> = (0..highs.len()).filter(|k| highs[*k].robots.iter().any(|r| theirs(r))).collect();
        all.sort_by_key(|k| std::cmp::Reverse(highs[*k].weight));
        all.truncate(KEEPS);
        all.sort();
        self.clips = all;
    }
    /// How many plays there are for the small picture.
    pub fn plays(&self) -> usize {
        self.clips.len()
    }
    /// Whether there is a small picture, or will be.
    pub fn small(&self) -> bool {
        self.page() == Page::Bay && !self.clips.is_empty()
    }
    /// From where it is seen just now.
    pub fn seen(&self) -> Option<View> {
        self.seen.filter(|_| self.small())
    }
    /// Whether anything is shown that isn't so just now.
    pub fn replays(&self) -> bool {
        self.reel.on()
    }

    /// Goes on with the small picture by `dt`, one play after the other and again from the first one. `begins`: it may.
    pub fn clips(&mut self, app: &mut App, highs: &[High], begins: bool, dt: f32) {
        if !self.small() || !begins && self.clip.is_none() {
            return;
        }
        if let Some(v) = self.reel.show(&mut app.world, dt, false) {
            self.came += dt;
            self.seen = Some(v);
            return;
        }
        let next = self.clip.map_or(0, |k| (k + 1) % self.clips.len());
        if self.now.is_none() {
            self.now = app.snapshot().ok();
        }
        let done = self.now.is_some() && highs.get(self.clips[next]).is_some_and(|h| {
            app.restore(&h.snap).is_ok() && {
                self.reel = h.tape.kept_so();
                self.reel.starts(&app.world, &h.play)
            }
        });
        if !done {
            // (None of them, then.)
            self.home(app);
            self.clips.clear();
            return;
        }
        self.reel.seek(self.reel.to - SHORT);
        self.came = if self.clip.is_none() { 0.0 } else { self.came.max(1.0) };
        self.clip = Some(next);
        self.seen = self.reel.show(&mut app.world, 1e-3, false).or(self.seen);
    }

    /// Where the small picture lies, below on the left (x, y, wide, high).
    pub fn small_at(size: (f32, f32)) -> [f32; 4] {
        let k = scale(size);
        let (w, edge) = ((520.0 * k).min(size.0 * 0.28).round(), 46.0 * k);
        [edge, size.1 - edge - w * 9.0 / 16.0, w, w * 9.0 / 16.0]
    }

    /// The small picture, once there is one, and what it is. `at`: which of the insets shows it.
    pub fn draw_small(&self, highs: &[High], size: (f32, f32), at: u32, out: &mut Out) {
        let (Some(h), true) = (self.clip.and_then(|k| highs.get(self.clips.get(k).copied()?)), self.seen.is_some()) else { return };
        let k = scale(size);
        let [x, y, w, high] = Show::small_at(size);
        // (It comes in from the edge.)
        let u = 1.0 - (1.0 - (self.came / 0.35).clamp(0.0, 1.0)).powi(3);
        let x = x - (1.0 - u) * (x + w + 20.0 * k);
        let color = CLUBS.get(self.facts.clubs[h.club.min(1) as usize] as usize).map_or(LIT, |_| self.facts.names[h.club.min(1) as usize].1);
        let head = 40.0 * k;
        out.push(UiShape { soft: 46.0 * k, ..UiShape::panel(x - 14.0 * k, y - head - 14.0 * k, w + 28.0 * k, high + head + 28.0 * k, 0.0, see(INK, 0.60)) });
        rect(out, x, y - head, w, head, see(INK, 1.0));
        rect(out, x, y - head, 7.0 * k, head, see(color, 1.0));
        let t = Face::Bold.at(17.0 * k);
        let time = Face::Mono.at(14.0 * k);
        let when = h.when.split_once(" QUARTER ").map_or(h.when.clone(), |(q, t)| format!("Q{} {t}", &q[..1]));
        let long = wide(time, &when);
        right(out, time, &when, x + w - 14.0 * k, y - head * 0.5, see(BONE, 0.75));
        mid(out, fit(t, &h.what, w - long - 60.0 * k), &h.what, x + 20.0 * k, y - head * 0.5, see(LIT, 1.0));
        out.push(UiShape { picture: at, ..UiShape::panel(x, y, w, high, 0.0, [255; 4]) });
        // How far it is, and which of how many.
        let n = self.clips.len();
        let (from, to) = ((self.reel.to - SHORT).max(self.reel.from), self.reel.to);
        let far = ((self.reel.at() - from) / (to - from).max(0.1)).clamp(0.0, 1.0);
        let gap = 5.0 * k;
        let each = (w - gap * (n - 1) as f32) / n as f32;
        for i in 0..n {
            let part = match self.clip { Some(c) if i < c => 1.0, Some(c) if i == c => far, _ => 0.0 };
            let left = x + i as f32 * (each + gap);
            rect(out, left, y + high - 5.0 * k, each, 5.0 * k, see(INK, 0.55));
            rect(out, left, y + high - 5.0 * k, each * part, 5.0 * k, see(LIT, 1.0));
        }
    }

    /// Everything on the field as it really is.
    pub fn home(&mut self, app: &mut App) {
        (self.clip, self.seen) = (None, None);
        if self.reel.on() {
            self.reel.end(&mut app.world);
        }
        if let Some(now) = self.now.take()
            && let Err(e) = app.restore(&now)
        {
            eprintln!("[margins] {e}");
        }
    }

    /// Where it is seen from.
    pub fn view(&mut self, app: &mut App, dt: f32) -> View {
        if let Page::Again(_) = self.page()
            && let Some(v) = self.reel.show(&mut app.world, dt, false)
        {
            return v;
        }
        let t = self.clock;
        let (eye, target, fov) = match (self.kind, self.page()) {
            // In over the rim, and down.
            (Kind::Opening, _) => {
                let u = (self.since / 6.5).min(1.0);
                let u = u * u * (3.0 - 2.0 * u);
                let a = 2.55 - 0.62 * u;
                (Vec3::new(a.cos() * (88.0 - 26.0 * u), 44.0 - 26.0 * u, a.sin() * (62.0 - 14.0 * u)), Vec3::new(0.0, 3.0 * u, 0.0), 54.0)
            }
            (Kind::Quarter(_), _) => {
                let a = 0.9 + 0.045 * t;
                (Vec3::new(a.cos() * 66.0, 23.0, a.sin() * 46.0), Vec3::new(0.0, 4.0, 0.0), 50.0)
            }
            (_, page) => {
                let from = match page {
                    Page::Score => 2.35,
                    Page::Numbers => 0.70,
                    _ => 3.90,
                };
                let a = from + 0.040 * self.since;
                (Vec3::new(a.cos() * 70.0, 27.0 + 0.35 * self.since, a.sin() * 48.0), Vec3::new(0.0, 5.0, 0.0), 52.0)
            }
        };
        View { eye, target, fov_y_deg: fov, near: 0.12, far: 400.0 }
    }

    /// What stands over it, and the pictures in it.
    pub fn draw(&mut self, crew: &Crew, highs: &[High], size: (f32, f32), keys: bool) -> (Out, Vec<Inset>) {
        let mut out = Vec::new();
        let mut insets = Vec::new();
        let k = scale(size);
        let since = self.since - 0.10;
        match self.page() {
            Page::Title => self.title(&mut out, size, k, since),
            Page::Score => self.score(&mut out, size, k, since),
            Page::Numbers => self.numbers(&mut out, size, k, since),
            Page::Best => self.best(&mut out, &mut insets, crew, size, k, since),
            Page::Again(n) => {
                if let Some(h) = highs.get(n) {
                    self.again(&mut out, h, size, k, since);
                }
            }
            Page::Bay => {}
        }
        // How to get on, small, in the lower right corner.
        let (next, all) = if keys { ("SPACE", "ENTER") } else { ("A", "PAD UP") };
        let more = self.pages.len() > 1 || self.page() == Page::Bay;
        let list: &[(&str, &str)] = if more { &[(next, "NEXT"), (all, "SKIP ALL")] } else { &[(next, "SKIP")] };
        let high = 24.0 * k;
        let mut x = size.0 - 34.0 * k - list.iter().map(|l| does_wide(l.0, l.1, high) + 24.0 * k).sum::<f32>() + 24.0 * k;
        let y = size.1 - 30.0 * k;
        rect(&mut out, x - 14.0 * k, y - 19.0 * k, size.0 - x - 6.0 * k, 38.0 * k, see(INK, 0.80));
        for (key, what) in list {
            does(&mut out, key, what, x, y, high, 1.0);
            x += does_wide(key, what, high) + 24.0 * k;
        }
        (out, insets)
    }

    /// Two broad halves from the sides, one for each.
    fn title(&self, out: &mut Out, size: (f32, f32), k: f32, since: f32) {
        let (w, h) = (size.0, 196.0 * k);
        let y = size.1 - h - 96.0 * k;
        for i in 0..2 {
            let (name, c) = &self.facts.names[i];
            let half = w * 0.5;
            let come = 1.0 - (1.0 - ((since - 0.15 - 0.10 * i as f32) / 0.55).clamp(0.0, 1.0)).powi(3);
            let x = if i == 0 { (come - 1.0) * half } else { half + (1.0 - come) * half };
            if come <= 0.0 {
                continue;
            }
            rect(out, x, y, half, h, see(*c, 1.0));
            rect(out, x, y + h - 10.0 * k, half, 10.0 * k, see(mix(*c, INK, 0.45), 1.0));
            let ink = see(on(*c), 1.0);
            let lx = if i == 0 { x + 130.0 * k } else { x + half - 130.0 * k };
            logo(out, self.facts.clubs[i] as u8, lx, y + h * 0.5 - 4.0 * k, 170.0 * k, 1.0);
            let t = fit(Face::Big.at(84.0 * k), name, half - 330.0 * k);
            if i == 0 {
                mid(out, t, name, x + 240.0 * k, y + h * 0.5 - 4.0 * k, ink);
            } else {
                right(out, t, name, x + half - 240.0 * k, y + h * 0.5 - 4.0 * k, ink);
            }
        }
        let from = out.len();
        let t = Face::Wide.at(20.0 * k);
        let word = &self.facts.over;
        let b = [w * 0.5 - wide(t, word) * 0.5 - 30.0 * k, y - 52.0 * k, wide(t, word) + 60.0 * k, 52.0 * k];
        rect(out, b[0], b[1], b[2], b[3], see(INK, 1.0));
        center(out, t, &decode(word, since - 0.75), w * 0.5, b[1] + b[3] * 0.5, see(LIT, 1.0));
        comes(out, from, b, since - 0.62, 9.0, k, LIT);
    }

    /// Points by quarters.
    fn score(&self, out: &mut Out, size: (f32, f32), k: f32, since: f32) {
        let word = match self.kind {
            Kind::Quarter(n) => format!("END OF THE {} QUARTER", NTH[(n.clamp(1, 4) - 1) as usize]),
            Kind::Half => "HALFTIME".into(),
            _ => "FINAL".into(),
        };
        let (w, one, top) = (1180.0 * k, 124.0 * k, 92.0 * k);
        let (x, y) = ((size.0 - w) * 0.5, size.1 - 2.0 * one - top - 112.0 * k);
        let from = out.len();
        rect(out, x, y, w, top, see(LIT, 1.0));
        mid(out, Face::Big.at(58.0 * k), &word, x + 30.0 * k, y + top * 0.5, see(INK, 1.0));
        let cell = 78.0 * k;
        let total = 150.0 * k;
        let col = |q: usize| x + w - total - (4 - q) as f32 * cell + cell * 0.5;
        for (q, n) in NTH.iter().enumerate() {
            center(out, Face::Mono.at(15.0 * k), n, col(q), y + top * 0.5, see(INK, 0.75));
        }
        center(out, Face::Mono.at(15.0 * k), "TOTAL", x + w - total * 0.5, y + top * 0.5, see(INK, 0.75));
        comes(out, from, [x, y, w, top], since - 0.05, 9.0, k, LIT);
        // (So many of them are over.)
        let over = match self.kind {
            Kind::Quarter(n) => n as usize,
            Kind::Half => 2,
            _ => 4,
        };
        for i in 0..2 {
            let from = out.len();
            let y = y + top + i as f32 * one;
            let (name, c) = &self.facts.names[i];
            rect(out, x, y, w, one, see(INK, 0.92));
            rect(out, x, y, 132.0 * k, one, see(*c, 1.0));
            logo(out, self.facts.clubs[i] as u8, x + 66.0 * k, y + one * 0.5, 104.0 * k, 1.0);
            let t = fit(Face::Wide.at(34.0 * k), name, w - total - 4.0 * cell - 180.0 * k);
            mid(out, t, name, x + 158.0 * k, y + one * 0.5, see(BONE, 1.0));
            for q in 0..over {
                let was = if q == 0 { 0 } else { self.facts.quarters[q - 1][i] };
                // (Points after the last one that was written down belong to it too.)
                let now = if q + 1 == over { self.facts.score[i] } else { self.facts.quarters[q][i] };
                center(out, Face::Bold.at(28.0 * k), &now.saturating_sub(was).to_string(), col(q), y + one * 0.5, see(DIM, 1.0));
            }
            rect(out, x + w - total, y, total, one, see(mix(INK, *c, 0.35), 1.0));
            let ahead = self.facts.score[i] >= self.facts.score[1 - i];
            center(out, Face::Big.at(80.0 * k), &self.facts.score[i].to_string(), x + w - total * 0.5, y + one * 0.5, see(if ahead { LIT } else { DIM }, 1.0));
            rect(out, x, y + one - fine(k), w, fine(k), see(LINE, 1.0));
            comes(out, from, [x, y, w, one], since - 0.22 - 0.14 * i as f32, 9.0, k, LIT);
        }
    }

    /// Both teams against each other, line by line.
    fn numbers(&self, out: &mut Out, size: (f32, f32), k: f32, since: f32) {
        let t = &self.facts.totals;
        let one = |f: &dyn Fn(&Totals) -> i32, what: &'static str| ([f(&t[0]) as f32, f(&t[1]) as f32], [f(&t[0]).to_string(), f(&t[1]).to_string()], what);
        let part = |x: [u32; 2]| x[0] as f32 / x[1].max(1) as f32;
        let list = [
            one(&|t| t.yards, "TOTAL YARDS"),
            one(&|t| t.pass, "PASSING"),
            one(&|t| t.rush, "RUSHING"),
            one(&|t| t.firsts as i32, "FIRST DOWNS"),
            ([part(t[0].thirds), part(t[1].thirds)], [0, 1].map(|i| format!("{} OF {}", t[i].thirds[0], t[i].thirds[1])), "THIRD DOWNS"),
            one(&|t| t.away as i32, "TURNOVERS"),
            one(&|t| t.sacked as i32, "SACKED"),
        ];
        let (w, high, top) = (1180.0 * k, 62.0 * k, 104.0 * k);
        let h = top + list.len() as f32 * high + 16.0 * k;
        let (x, y) = ((size.0 - w) * 0.5, (size.1 - h) * 0.5);
        let mx = size.0 * 0.5;
        let from = out.len();
        rect(out, x, y, w, h, see(INK, 0.90));
        for i in 0..2 {
            let (_, c) = &self.facts.names[i];
            let half = w * 0.5 - 110.0 * k;
            let bx = if i == 0 { x } else { x + w - half };
            rect(out, bx, y, half, top - 16.0 * k, see(*c, 1.0));
            let short = CLUBS.get(self.facts.clubs[i] as usize).map_or("", |c| c.short.as_str());
            let (ink, score) = (see(on(*c), 1.0), self.facts.score[i].to_string());
            let y = y + (top - 16.0 * k) * 0.5;
            if i == 0 {
                logo(out, self.facts.clubs[0] as u8, bx + 56.0 * k, y, 74.0 * k, 1.0);
                mid(out, Face::Wide.at(30.0 * k), short, bx + 112.0 * k, y, ink);
                right(out, Face::Big.at(62.0 * k), &score, bx + half - 24.0 * k, y, ink);
            } else {
                logo(out, self.facts.clubs[1] as u8, bx + half - 56.0 * k, y, 74.0 * k, 1.0);
                right(out, Face::Wide.at(30.0 * k), short, bx + half - 112.0 * k, y, ink);
                mid(out, Face::Big.at(62.0 * k), &score, bx + 24.0 * k, y, ink);
            }
        }
        center(out, Face::Mono.at(14.0 * k), if self.kind == Kind::Half { "HALFTIME" } else { "FINAL" }, mx, y + (top - 16.0 * k) * 0.5, see(LIT, 1.0));
        for (j, (v, says, what)) in list.iter().enumerate() {
            let y = y + top + j as f32 * high;
            center(out, Face::Mono.at(15.0 * k), what, mx, y + high * 0.5, see(DIM, 1.0));
            let grow = 1.0 - (1.0 - ((since - 0.45 - 0.07 * j as f32) / 0.6).clamp(0.0, 1.0)).powi(3);
            let most = v[0].max(v[1]).max(1e-3);
            let room = w * 0.5 - 110.0 * k - 190.0 * k;
            for i in 0..2 {
                let c = self.facts.names[i].1;
                let long = room * (v[i].max(0.0) / most) * grow;
                let lead = v[i] >= v[1 - i];
                let (bh, by) = (18.0 * k, y + high * 0.5 - 9.0 * k);
                let a = if lead { 1.0 } else { 0.5 };
                if i == 0 {
                    rect(out, mx - 110.0 * k - long, by, long, bh, see(c, a));
                    mid(out, Face::Bold.at(27.0 * k), &says[0], x + 28.0 * k, y + high * 0.5, see(if lead { LIT } else { DIM }, 1.0));
                } else {
                    rect(out, mx + 110.0 * k, by, long, bh, see(c, a));
                    right(out, Face::Bold.at(27.0 * k), &says[1], x + w - 28.0 * k, y + high * 0.5, see(if lead { LIT } else { DIM }, 1.0));
                }
            }
        }
        comes(out, from, [x, y, w, h], since - 0.05, 9.0, k, LIT);
    }

    /// The best of each side; or whoever decided it.
    fn best(&self, out: &mut Out, insets: &mut Vec<Inset>, crew: &Crew, size: (f32, f32), k: f32, since: f32) {
        let n = self.facts.stars.len();
        let (w, h, gap) = (660.0 * k, 470.0 * k, 40.0 * k);
        let x0 = (size.0 - n as f32 * w - (n - 1) as f32 * gap) * 0.5;
        let y = (size.1 - h) * 0.5 + 30.0 * k;
        for (i, s) in self.facts.stars.iter().enumerate() {
            let from = out.len();
            let x = x0 + i as f32 * (w + gap);
            let c = self.facts.names[s.side].1;
            let foot = 104.0 * k;
            rect(out, x, y, w, h, see(INK, 0.92));
            rect(out, x, y, w * 0.5, h - foot, see(c, 1.0));
            logo(out, self.facts.clubs[s.side] as u8, x + w * 0.25, y + (h - foot) * 0.5, 300.0 * k, 0.30);
            // Their pilot in front of the club's own colour.
            if since > 0.5 && let Some(p) = self.moods[i].alive(crew, &s.robot, [w * 0.5 - 24.0 * k, h - foot - 24.0 * k]) {
                insets.push(p);
                out.push(UiShape { picture: insets.len() as u32, ..UiShape::panel(x + 12.0 * k, y + 12.0 * k, w * 0.5 - 24.0 * k, h - foot - 24.0 * k, 0.0, see(BONE, 1.0)) });
            }
            for (j, (v, what)) in s.lines.iter().enumerate() {
                let y = y + (62.0 + 112.0 * j as f32) * k;
                let sx = x + w * 0.5 + 30.0 * k;
                mid(out, Face::Big.at(62.0 * k), &decode(v, since - 0.6 - 0.15 * j as f32), sx, y, see(LIT, 1.0));
                mid(out, fit(Face::Mono.at(15.0 * k), what, w * 0.5 - 50.0 * k), what, sx, y + 44.0 * k, see(DIM, 1.0));
            }
            rect(out, x, y + h - foot, w, foot, see(LIT, 1.0));
            rect(out, x, y + h - foot, 12.0 * k, foot, see(c, 1.0));
            let t = fit(Face::Wide.at(34.0 * k), &s.name, w - 60.0 * k);
            mid(out, t, &s.name, x + 34.0 * k, y + h - foot * 0.5, see(INK, 1.0));
            comes(out, from, [x, y, w, h], since - 0.10 - 0.16 * i as f32, 9.0, k, LIT);
        }
        let word = if self.kind == Kind::Final { "PLAYER OF THE GAME" } else if n == 1 { "BEST OF THE HALF" } else { "BEST OF BOTH SIDES" };
        let t = Face::Big.at(54.0 * k);
        let from = out.len();
        let b = [size.0 * 0.5 - wide(t, word) * 0.5 - 36.0 * k, y - 112.0 * k, wide(t, word) + 72.0 * k, 84.0 * k];
        rect(out, b[0], b[1], b[2], b[3], see(LIT, 1.0));
        center(out, t, word, size.0 * 0.5, b[1] + b[3] * 0.5, see(INK, 1.0));
        comes(out, from, b, since, 9.0, k, LIT);
    }

    /// A play once more.
    fn again(&self, out: &mut Out, h: &High, size: (f32, f32), k: f32, since: f32) {
        let (n, of) = self.nth();
        let bar = 66.0 * k;
        rect(out, 0.0, 0.0, size.0, bar, see(INK, 1.0));
        rect(out, 0.0, size.1 - bar, size.0, bar, see(INK, 1.0));
        let t = Face::Wide.at(18.0 * k);
        let word = format!("HIGHLIGHT {n} OF {of}");
        let long = wide(t, &word) + 68.0 * k;
        rect(out, 0.0, 0.0, long, bar, see(LIT, 1.0));
        mid(out, t, &word, 34.0 * k, bar * 0.5, see(INK, 1.0));
        barcode(out, long + 20.0 * k, bar * 0.5 - 10.0 * k, 120.0 * k, 20.0 * k, h.play.count, see(LINE, 1.0));
        right(out, Face::Bold.at(14.0 * k), &h.when, size.0 - 34.0 * k, bar * 0.5, see(BONE, 1.0));
        let u = ((self.reel.at() - self.reel.from) / (self.reel.to - self.reel.from).max(0.1)).clamp(0.0, 1.0);
        ruler(out, 0.0, size.1 - bar - 9.0 * k, size.0, 9.0 * k, 60, fine(k), see(BONE, 0.45));
        rect(out, 0.0, size.1 - bar, size.0 * u, 4.0 * k, see(LIT, 1.0));
        let c = club_of(&h.play, h.club).1;
        let from = out.len();
        let t = Face::Wide.at(26.0 * k);
        let b = [34.0 * k, size.1 - bar - 96.0 * k, wide(t, &h.what) + 74.0 * k, 66.0 * k];
        rect(out, b[0], b[1], b[2], b[3], see(INK, 0.94));
        rect(out, b[0], b[1], 12.0 * k, b[3], see(c, 1.0));
        frame(out, b[0], b[1], b[2], b[3], fine(k), see(LINE, 1.0));
        mid(out, t, &decode(&h.what, since - 0.4), b[0] + 38.0 * k, b[1] + b[3] * 0.5, see(LIT, 1.0));
        comes(out, from, b, since - 0.3, 9.0, k, c);
    }
}

// ---- from the game to something else, and back ----------------------------------------------------------------------

/// A slanted band in a club's colours that crosses the picture; behind it the picture changes.
#[derive(Debug, Clone, Default)]
pub struct Sting {
    at: f32,
    on: bool,
    /// Whose: which club, and its two colours. Nobody's: black, with the game's own name.
    club: Option<(u32, [C; 2])>,
}

const CROSSES: f32 = 0.74;

impl Sting {
    pub fn new(club: Option<(u32, [C; 2])>) -> Sting {
        Sting { at: 0.0, on: true, club }
    }

    /// `dt` on. True: just now nothing of the picture is to be seen.
    pub fn step(&mut self, dt: f32) -> bool {
        if !self.on {
            return false;
        }
        let was = self.at;
        self.at += dt.min(0.034);
        self.on = self.at < CROSSES;
        was < 0.5 * CROSSES && self.at >= 0.5 * CROSSES
    }

    pub fn draw(&self, out: &mut Out, size: (f32, f32), k: f32) {
        if !self.on {
            return;
        }
        let (w, h) = size;
        let lean = 0.36f32;
        let long = w * 1.24 + h * lean;
        let v = 2.0 * self.at / CROSSES - 1.0;
        // (Quick in, nearly still in the middle, quick out.)
        let x = w * 0.5 + (0.10 * v + 0.90 * v * v * v) * (0.5 * long + 0.5 * w + h * lean);
        let (sn, cs) = lean.atan().sin_cos();
        // A band `wide` across, its middle at `x`; it leans to the right.
        let mut band = |x: f32, wide: f32, c: C, a: f32| out.push(UiShape { at: [x, h * 0.5], half: [wide * 0.5 * cs, h * 0.5 / cs + wide * 0.5 * sn + 4.0], turn: [sn, cs], ..UiShape::panel(0.0, 0.0, 1.0, 1.0, 0.0, see(c, a)) });
        let [a, b] = self.club.map_or([INK, LIT], |c| c.1);
        band(x - long * 0.5 - 34.0 * k, 44.0 * k, b, 1.0);
        band(x + long * 0.5 + 34.0 * k, 44.0 * k, b, 1.0);
        band(x + long * 0.5 + 90.0 * k, 16.0 * k, a, 1.0);
        band(x - long * 0.5 - 90.0 * k, 16.0 * k, a, 1.0);
        band(x, long, a, 1.0);
        for i in 0..5 {
            band(x + (i as f32 - 2.0) * long * 0.21, long * 0.075, mix(a, [255; 3], 0.07), 1.0);
        }
        match self.club {
            Some((c, _)) => logo(out, c as u8, x, h * 0.5, crate::kit::STING_SIGN * h, 1.0),
            None => {
                let t = Face::Big.at(0.20 * h);
                center(out, t, "MARGINS", x, h * 0.5, see(LIT, 1.0));
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The best of each half stay, and what somebody did stays for them; but not everything anybody ever did.
    #[test]
    fn the_best_plays_are_kept() {
        let mut all: Vec<(u32, bool, Vec<String>)> = Vec::new();
        let mut dice = russet_core::components::Rng::stream(3, "plays");
        for k in 0..160 {
            let w = [100, 100, 100, 200, 300][(dice.next_u64() % 5) as usize] + (dice.next_u64() % 60) as u32;
            all.push((w, k >= 80, vec![format!("r{}", dice.next_u64() % 9)]));
            while let Some(k) = goes(&all.iter().map(|h| (h.0, h.1, &h.2[..])).collect::<Vec<_>>()) {
                all.remove(k);
            }
            assert!(all.len() <= 2 * KEEPS + SMALL);
        }
        for half in [false, true] {
            assert!(all.iter().filter(|h| h.1 == half && h.0 >= GREAT).count() >= KEEPS);
        }
        // (With nine of them everybody has theirs, unless somebody else's were better.)
        assert!((0..9).filter(|r| all.iter().any(|h| h.2[0] == format!("r{r}"))).count() >= 6);
    }

    #[test]
    fn a_band_covers_all_of_it_once() {
        let mut s = Sting::new(None);
        let mut n = 0;
        for _ in 0..200 {
            if s.step(1.0 / 60.0) {
                n += 1;
                let mut out = Vec::new();
                s.draw(&mut out, (1920.0, 1080.0), 1.0);
                // All four corners lie in the broadest of its bands.
                let b = out.iter().max_by(|a, b| a.half[0].total_cmp(&b.half[0])).unwrap();
                for c in [[0.0, 0.0], [1920.0, 0.0], [0.0, 1080.0], [1920.0, 1080.0f32]] {
                    let d = [c[0] - b.at[0], c[1] - b.at[1]];
                    let on = [d[0] * b.turn[1] + d[1] * b.turn[0], d[1] * b.turn[1] - d[0] * b.turn[0]];
                    assert!(on[0].abs() < b.half[0] && on[1].abs() < b.half[1], "{c:?}: {on:?} in {:?}", b.half);
                }
            }
        }
        assert!(n == 1 && !s.on);
    }
}
