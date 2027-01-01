//! A league that goes by a real clock, whether anybody looks or not: days go by as fast as was settled when it was founded,
//! and every game takes as long as a game takes. Several of them can be on the air at once. What comes of one is worked
//! out as it kicks off, and told play by play; whoever tunes in goes on from there on a real field, and when they leave,
//! the rest of it is worked out again from where it stands.

use super::people::Uid;
use super::record::{Kick, Snap};
use super::sim::{self, From};
use super::{League, Stage};
use crate::wear;
use russet_core::components::Rng;
use serde::{Deserialize, Serialize};
use std::time::{Duration, Instant};

/// How much faster than a real one the days of a league may go by (0: it has no clock, and waits for somebody).
pub const RATES: [u32; 7] = [0, 1, 2, 4, 12, 24, 60];

pub fn called(rate: u32) -> String {
    match rate {
        0 => "NO CLOCK".into(),
        1 => "REAL TIME".into(),
        r => format!("{r}X"),
    }
}

/// So many minutes after midnight: "1:05 PM".
pub fn oclock(m: u32) -> String {
    let h = m / 60 % 24;
    format!("{}:{:02} {}", (h + 11) % 12 + 1, m % 60, if h < 12 { "AM" } else { "PM" })
}

/// A day (s).
pub const DAY: f64 = 86400.0;

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct Live {
    /// What time of its day it is there (s), and when that was so here (ms since 1970; 0: nobody has looked yet).
    pub now: f64,
    pub seen: u64,
    pub paused: bool,
    pub air: Vec<Air>,
}

/// A game that is on.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Air {
    pub game: u32,
    /// How long it has been on since kick off, or since somebody left it (s).
    pub t: f32,
    pub who: [Vec<Uid>; 2],
    /// All of its plays, how each of them leaves it, and when it is over (s, as [`Air::t`]); those before `from` really
    /// happened while somebody was there, or had before they came.
    pub snaps: Vec<Snap>,
    pub then: Vec<From>,
    pub ends: Vec<f32>,
    pub from: usize,
    /// As it was before the first of all.
    pub first: From,
    /// Somebody is there: it is on a real field just now, and nothing is worked out.
    pub held: bool,
}

/// How a game stands that is on.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Stands {
    pub score: [u32; 2],
    pub quarter: u32,
    pub left: f32,
    /// Who has the ball and where (yards from their own goal line), and what is next.
    pub side: usize,
    pub at: i32,
    pub down: u32,
    pub togo: i32,
    pub next: Kick,
    /// How many plays are over.
    pub done: usize,
}

/// How long a play takes on the field (s).
pub fn lasts(s: &Snap) -> f32 {
    match s.kick {
        Kick::Point => 3.0,
        Kick::No | Kick::Two => 3.6 + if s.pass { 1.0 } else { 0.0 } + 0.12 * s.yards.clamp(0, 99) as f32,
        _ => 6.0 + 0.10 * s.yards.clamp(0, 99) as f32,
    }
}

/// And how long it is until the next one is snapped, as on television: after points, after a quarter, or with the clock
/// running.
fn until(s: &Snap, next: Option<&Snap>) -> f32 {
    use super::record::End::*;
    let Some(n) = next else { return 8.0 };
    if n.quarter != s.quarter {
        return if s.quarter == 2 { 75.0 } else { 34.0 };
    }
    match s.end {
        Touchdown | PickSix | House => 24.0,
        Picked | Lost | Safety | Blocked => 26.0,
        Good | Missed => 22.0,
        _ if s.kick != Kick::No => 20.0,
        Incomplete | Dropped | Wide | Out => 17.0,
        _ => 20.0,
    }
}

impl Air {
    /// How many plays are over by now.
    pub fn done(&self) -> usize {
        if self.held { self.snaps.len() } else { self.ends.partition_point(|e| *e <= self.t).min(self.snaps.len()) }
    }
    /// Those nobody can know of any more than that they have been.
    pub fn told(&self) -> &[Snap] {
        &self.snaps[..self.done()]
    }
    pub fn long(&self) -> f32 {
        self.ends.last().copied().unwrap_or(0.0) + 6.0
    }
    fn after(&self, k: usize) -> From {
        if k == 0 { self.first } else { self.then[k - 1] }
    }
    /// How it stands now.
    pub fn stands(&self) -> Stands {
        let k = self.done();
        let f = self.after(k);
        // (The clock goes on towards what the play that is on will leave of it, once that has begun.)
        let left = match self.snaps.get(k).filter(|s| !self.held && s.quarter as u32 == f.quarter) {
            Some(s) => {
                let to = if self.then[k].quarter == f.quarter { self.then[k].left.max(0.0) } else { 0.0 };
                let from = if k == 0 { 0.0 } else { self.ends[k - 1] };
                let snap = (self.ends[k] - lasts(s)).max(from);
                let runs = k > 0 && self.snaps[k - 1].kick == Kick::No && !matches!(self.snaps[k - 1].end, super::record::End::Incomplete | super::record::End::Dropped | super::record::End::Wide | super::record::End::Out);
                let from = if runs { from } else { snap };
                let u = ((self.t - from) / (self.ends[k] - from).max(0.1)).clamp(0.0, 1.0);
                let had = f.left.max(0.0);
                had + (to - had).min(0.0) * u
            }
            None => f.left.max(0.0),
        };
        Stands { score: f.score, quarter: f.quarter.clamp(1, 4), left, side: f.side, at: f.at, down: f.down, togo: f.togo, next: f.next, done: k }
    }
    /// The last thing that happened, and how long ago (s).
    pub fn last(&self) -> Option<(&Snap, f32)> {
        let k = self.done().checked_sub(1)?;
        Some((&self.snaps[k], if self.held || k < self.from { 99.0 } else { self.t - self.ends[k] }))
    }

    /// The rest of it, from `f` on.
    fn writes(&mut self, rest: Vec<(Snap, From)>) {
        self.from = self.snaps.len();
        // (What is over already ended before this began.)
        self.ends = vec![0.0; self.from];
        let mut t = 0.0;
        for (k, (s, f)) in rest.iter().enumerate() {
            t += if k == 0 { 9.0 } else { until(&rest[k - 1].0, Some(s)) } + lasts(s);
            self.snaps.push(*s);
            self.then.push(*f);
            self.ends.push(t);
        }
        (self.t, self.held) = (0.0, false);
    }
}

/// What has happened while the clock went on.
#[derive(Debug, Clone, Default)]
pub struct Went {
    /// It couldn't get all the way in the time there was for it.
    pub more: bool,
    pub began: Vec<u32>,
    pub over: Vec<u32>,
    /// Plays that were just told: of which game, and which one.
    pub plays: Vec<(u32, usize)>,
    pub days: u32,
    pub new_week: bool,
}

/// The time here (ms since 1970).
pub fn clock() -> u64 {
    std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map_or(0, |d| d.as_millis() as u64)
}

/// On which day of a week and at what time (minutes) each of `n` games begins, so that there is something on for most of the
/// week, and several at once when everybody is at home.
pub fn slots(n: usize) -> Vec<(u32, u16)> {
    const fn at(h: u16, m: u16) -> u16 {
        h * 60 + m
    }
    let (wed, thu, fri, sat, sun, mon) = (1, 2, 3, 4, 5, 6);
    let mut out = match n {
        0 => vec![],
        1 => vec![(sun, at(18, 30))],
        2 => vec![(sat, at(19, 0)), (sun, at(18, 30))],
        3 => vec![(thu, at(20, 15)), (sun, at(13, 0)), (sun, at(13, 5))],
        _ => vec![(thu, at(20, 15)), (mon, at(20, 15))],
    };
    if n >= 8 {
        out.extend([(sat, at(16, 30)), (sun, at(20, 20))]);
    }
    if n >= 10 {
        out.extend([(fri, at(20, 0)), (sat, at(20, 15))]);
    }
    if n >= 14 {
        out.extend([(wed, at(20, 0)), (mon, at(20, 30))]);
    }
    let rest = n.saturating_sub(out.len());
    // (Most of them at one, the others when those are in their last quarter.)
    let early = if rest < 3 { rest } else { (rest * 3).div_ceil(5) };
    out.extend((0..rest).map(|k| if k < early { (sun, at(13, 0) + [0, 0, 5, 10][k % 4]) } else { (sun, at(16, 5) + [0, 20][(k - early) % 2]) }));
    out.sort_unstable();
    out
}

impl League {
    /// Whether its days go by on their own.
    pub fn is_live(&self) -> bool {
        self.rules.live != 0
    }
    /// When a game begins (s of its day).
    pub fn kicks_at(&self, id: u32) -> f64 {
        self.game(id).map_or(0.0, |g| if g.at != 0 { g.at as f64 * 60.0 } else { 18.0 * 3600.0 })
    }
    pub fn on_air(&self, id: u32) -> Option<&Air> {
        self.live.air.iter().find(|a| a.game == id)
    }
    /// What time it is there: "1:05 PM".
    pub fn hour(&self) -> String {
        oclock((self.live.now / 60.0) as u32)
    }
    /// How long it is until a game of today kicks off, here (s).
    pub fn begins_in(&self, id: u32) -> Option<f64> {
        let g = self.game(id).filter(|g| g.played.is_none() && g.week == self.week && self.on_air(id).is_none())?;
        let there = (g.day as f64 - self.day as f64) * DAY + self.kicks_at(id) - self.live.now;
        (there >= 0.0).then(|| there / self.rules.live.max(1) as f64)
    }

    /// It is this time here now: everything that was to happen until then does. `most`: how long that may take; what is left
    /// comes the next time.
    pub fn goes_on(&mut self, now: u64, most: Duration) -> Went {
        let mut out = Went::default();
        if !self.is_live() {
            return out;
        }
        if self.live.seen == 0 || self.live.paused || self.founding.is_some() || now < self.live.seen {
            self.live.seen = now;
            return out;
        }
        let began = Instant::now();
        let mut left = (now - self.live.seen) as f64 / 1000.0;
        // (A little is left for the next time where it is too little to count.)
        while left > 1e-4 {
            if began.elapsed() > most {
                out.more = true;
                break;
            }
            // ---- Until something happens.
            let on = !self.live.air.is_empty();
            let fast = if on { 1.0 } else { self.rules.live as f64 };
            let next = self.today().into_iter().filter(|id| self.on_air(*id).is_none()).map(|id| self.kicks_at(id)).fold(DAY, f64::min);
            // (A day isn't over while somebody still plays.)
            let stays = on && next >= DAY;
            let mut dt = if stays { left } else { left.min(((next - self.live.now) / fast).max(0.0)) };
            for a in self.live.air.iter().filter(|a| !a.held) {
                dt = dt.min((a.long() - a.t).max(0.0) as f64);
            }
            self.live.now = (self.live.now + dt * fast).min(if on { DAY - 1.0 } else { DAY });
            left -= dt;
            for a in self.live.air.iter_mut().filter(|a| !a.held) {
                let was = a.done();
                a.t += dt as f32;
                out.plays.extend((was..a.done()).map(|k| (a.game, k)));
            }
            // ---- What does.
            let over: Vec<u32> = self.live.air.iter().filter(|a| !a.held && a.t >= a.long() - 0.01).map(|a| a.game).collect();
            for id in over {
                self.signs_off(id);
                out.over.push(id);
            }
            for id in self.today() {
                if self.on_air(id).is_none() && self.kicks_at(id) <= self.live.now + 1e-3 {
                    self.signs_on(id);
                    out.began.push(id);
                }
            }
            if self.live.now >= DAY - 1e-3 && self.live.air.is_empty() {
                out.days += 1;
                out.new_week |= self.advance().new_week;
                self.live.now = 0.0;
            }
        }
        self.live.seen = now - ((left.max(0.0) * 1000.0) as u64).min(now);
        // (Only what somebody could have seen.)
        if out.days > 0 {
            out.plays.clear();
        }
        out
    }

    fn must(&self, id: u32) -> bool {
        self.game(id).is_some_and(|g| g.stage != Stage::Regular || !self.rules.ties)
    }
    fn script(&self, id: u32, who: &[Vec<Uid>; 2], from: From, rng: &mut Rng) -> Vec<(Snap, From)> {
        let Some(clubs) = self.game(id).map(|g| g.clubs()) else { return Vec::new() };
        let sides = [0, 1].map(|k| sim::Side::new(who[k].iter().map(|u| self.p(*u)).collect(), &self.club(clubs[k]).staff));
        sim::script(&sides, from, self.must(id), self.rules.minutes as f32 * 60.0, rng)
    }

    /// Kick off.
    fn signs_on(&mut self, id: u32) {
        self.lines_up(id);
        let Some(g) = self.game(id) else { return };
        let who = g.clubs().map(|c| self.club(c).sheet.clone());
        let mut rng = self.dice("game", id as u64);
        let first = sim::kick_off(self.rules.minutes as f32 * 60.0, &mut rng);
        let all = self.script(id, &who, first, &mut rng);
        let mut a = Air { game: id, t: 0.0, who, snaps: Vec::new(), then: Vec::new(), ends: Vec::new(), from: 0, first, held: false };
        a.writes(all);
        self.live.air.push(a);
    }

    /// The last whistle: it is in the books.
    fn signs_off(&mut self, id: u32) {
        let Some(k) = self.live.air.iter().position(|a| a.game == id) else { return };
        let a = self.live.air.remove(k);
        // (Who was there for some of it has seen to what that did to everybody.)
        let much = (a.snaps.len() - a.from) as f32 / a.snaps.len().max(1) as f32;
        let mut rng = self.dice("leaves", id as u64);
        let mut hurt = Vec::new();
        for (place, u) in a.who.iter().flat_map(|w| w.iter().enumerate()) {
            if let Some(z) = sim::wears(self.p_mut(*u), much * sim::share(place), &mut rng) {
                hurt.push((*u, z as u8));
            }
        }
        self.ends(id, a.who, a.snaps, hurt, a.from > 0);
    }

    /// Somebody tunes in: it is played on a real field from here on. How it stands there, and all that has been.
    pub fn tunes_in(&mut self, id: u32) -> Option<(From, Vec<Snap>)> {
        let a = self.live.air.iter_mut().find(|a| a.game == id)?;
        let k = a.done();
        let mut f = a.after(k);
        f.left = a.stands().left.max(if f.next == Kick::No { 1.0 } else { 0.0 });
        a.snaps.truncate(k);
        a.then.truncate(k);
        a.ends.truncate(k);
        a.held = true;
        let (who, snaps) = (a.who.clone(), a.snaps.clone());
        // (Whoever was dressed at kick off still is.)
        let clubs = self.game(id)?.clubs();
        for (c, w) in clubs.into_iter().zip(who) {
            self.clubs[c as usize].sheet = w;
        }
        Some((f, snaps))
    }

    /// How it stands while somebody is there, for everybody else.
    pub fn reports(&mut self, id: u32, snaps: &[Snap], f: From) {
        let first = self.live.air.iter().find(|a| a.game == id).map(|a| a.first);
        if let Some((a, first)) = self.live.air.iter_mut().find(|a| a.game == id && a.held).zip(first) {
            a.snaps = snaps.to_vec();
            // (Only the last one says how it stands.)
            a.then = vec![first; snaps.len()];
            if let Some(t) = a.then.last_mut() { *t = f } else { a.first = f }
            a.ends = vec![0.0; snaps.len()];
        }
    }

    /// Whoever was there is gone without a word (the game was closed): every game goes on from the last play that was told.
    pub fn lets_go(&mut self) {
        let held: Vec<u32> = self.live.air.iter().filter(|a| a.held).map(|a| a.game).collect();
        for id in held {
            let Some(a) = self.on_air(id) else { continue };
            let (snaps, f) = (a.snaps.clone(), a.then.last().copied().unwrap_or(a.first));
            let mut worn = [[[0.0; wear::ZONES]; wear::MOST]; 2];
            for (c, w) in worn.iter_mut().enumerate() {
                a.who[c].iter().zip(w).for_each(|(u, w)| *w = self.p(*u).worn);
            }
            self.tunes_out(id, snaps, &worn, Some(f));
        }
    }

    /// And they have left. `worn`: how everybody is; `rest`: how it stands, or nothing if it is over.
    pub fn tunes_out(&mut self, id: u32, snaps: Vec<Snap>, worn: &[[[f32; wear::ZONES]; wear::MOST]; 2], rest: Option<From>) {
        let Some(k) = self.live.air.iter().position(|a| a.game == id && a.held) else { return };
        let who = self.live.air[k].who.clone();
        let Some(f) = rest else {
            self.live.air.remove(k);
            return self.played(id, who, snaps, worn);
        };
        for (men, worn) in who.iter().zip(worn) {
            for (u, w) in men.iter().zip(worn) {
                self.p_mut(*u).worn = *w;
            }
        }
        let mut rng = self.dice("goes on", ((id as u64) << 12) ^ snaps.len() as u64);
        let all = self.script(id, &who, f, &mut rng);
        let a = &mut self.live.air[k];
        a.then = vec![a.first; snaps.len()];
        if let Some(t) = a.then.last_mut() { *t = f } else { a.first = f }
        a.snaps = snaps;
        a.writes(all);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::league::{FINAL, SUNDAY};
    use crate::league::shape::{Rules, shaped};

    const LONG: Duration = Duration::from_secs(1000);

    fn live(rate: u32, shape: usize) -> League {
        League::with(7, Rules { live: rate, ..shaped(shape) }, false)
    }

    /// However often somebody looks, the same happens at the same time.
    #[test]
    fn it_goes_the_same_way_whoever_looks() {
        let (mut a, mut b) = (live(24, 0), live(24, 0));
        let start = 1_000_000u64;
        a.goes_on(start, LONG);
        b.goes_on(start, LONG);
        // (Twelve hours: a week and a half, with the games in it.)
        let end = start + 12 * 3600 * 1000;
        a.goes_on(end, LONG);
        let (mut t, mut k) = (start, 0u64);
        while t < end {
            t = (t + 700 + (k * 7919) % 95_000).min(end);
            b.goes_on(t, LONG);
            k += 1;
        }
        assert!(a.week >= 2, "week {}", a.week);
        assert_eq!((a.year, a.week, a.day), (b.year, b.week, b.day));
        assert!((a.live.now - b.live.now).abs() < 200.0, "{} {}", a.live.now, b.live.now);
        let score = |l: &League| l.games.iter().filter_map(|g| g.played.as_ref().map(|p| (g.id, p.score))).collect::<Vec<_>>();
        assert_eq!(score(&a), score(&b));
        assert!(score(&a).len() >= 4);
    }

    /// Several are on at once, each at its own pace; what is told never goes back, and the last of it is what it ends with.
    #[test]
    fn several_are_on_at_once() {
        let mut l = live(60, 2);
        let mut t = 5_000u64;
        l.goes_on(t, LONG);
        let (mut most, mut was, mut ends) = (0, std::collections::HashMap::<u32, Stands>::new(), std::collections::HashMap::new());
        let mut long = Vec::new();
        while l.week == 1 {
            t += 5_000;
            let w = l.goes_on(t, LONG);
            w.began.iter().for_each(|id| { ends.insert(*id, t); });
            long.extend(w.over.iter().map(|id| (t - ends[id]) as f32 / 60_000.0));
            for id in &w.over {
                let p = l.game(*id).unwrap().played.as_ref().unwrap();
                assert!((0..2).all(|k| p.score[k] >= was[id].score[k]) && p.snaps.len() >= was[id].done);
            }
            most = most.max(l.live.air.len());
            for a in &l.live.air {
                let s = a.stands();
                assert!(s.left >= 0.0 && s.left <= 300.0 && a.told().len() == s.done);
                assert!(a.told().last().is_none_or(|x| x.score == s.score));
                if let Some(o) = was.insert(a.game, s) {
                    assert!(s.done >= o.done && (s.quarter, -s.left) >= (o.quarter, -o.left - 0.01), "{o:?} {s:?}");
                    assert!((0..2).all(|k| s.score[k] >= o.score[k]));
                }
            }
        }
        assert!(most >= 4, "{most} at once");
        assert!(l.games.iter().filter(|g| g.week == 1).all(|g| g.played.is_some()));
        let mean = long.iter().sum::<f32>() / long.len() as f32;
        println!("{} games, up to {most} at once, {mean:.0} minutes each", long.len());
        assert!((30.0..75.0).contains(&mean), "{mean} minutes");
    }

    /// Somebody comes, sees a few plays of their own and goes: what they saw counts, and the rest is played from there.
    #[test]
    fn who_tunes_in_and_out_changes_the_rest() {
        let mut l = live(60, 0);
        let mut t = 1_000u64;
        l.goes_on(t, LONG);
        while l.live.air.len() < 2 {
            t += 10_000;
            l.goes_on(t, LONG);
        }
        assert_eq!(l.day, SUNDAY);
        (0..40).for_each(|_| { t += 20_000; l.goes_on(t, LONG); });
        let [a, b] = [l.live.air[0].game, l.live.air[1].game];
        let (f, mut snaps) = l.tunes_in(a).unwrap();
        let (n, had) = (snaps.len(), l.on_air(b).unwrap().done());
        assert!(n > 10 && f.score == snaps[n - 1].score);
        // (They see them score.)
        let score = [f.score[0] + 6, f.score[1]];
        snaps.push(Snap { side: 0, yards: 30, at: 70, end: super::super::record::End::Touchdown, score, kick: Kick::No, ..snaps[n - 1] });
        let f = From { score, side: 0, at: 85, next: Kick::Two, ..f };
        l.reports(a, &snaps, f);
        // The other one goes on meanwhile.
        (0..30).for_each(|_| { t += 10_000; l.goes_on(t, LONG); });
        assert!(l.on_air(b).is_none_or(|x| x.done() > had + 5));
        assert_eq!(l.on_air(a).unwrap().stands().score, score);
        let worn = [[[0.3; wear::ZONES]; wear::MOST]; 2];
        l.tunes_out(a, snaps.clone(), &worn, Some(f));
        assert_eq!(l.on_air(a).unwrap().stands().done, n + 1);
        while l.on_air(a).is_some() {
            t += 30_000;
            l.goes_on(t, LONG);
        }
        let p = l.game(a).unwrap().played.as_ref().unwrap();
        assert!(p.real && p.snaps[..n + 1] == snaps[..] && p.snaps.len() > n + 5 && p.score[0] >= score[0]);
        assert!(matches!(p.snaps[n + 1].kick, Kick::Point | Kick::Two));
    }

    /// Nothing happens while it is paused; what was missed while the game was closed is made up for, a bit at a time; and a
    /// league that is kept goes on where it was.
    #[test]
    fn it_waits_and_catches_up() {
        let mut l = live(60, 0);
        l.goes_on(1, LONG);
        l.live.paused = true;
        l.goes_on(100_000_000, LONG);
        assert_eq!((l.week, l.day, l.live.now as u32), (1, 0, 0));
        l.live.paused = false;
        let end = 100_000_000 + 4 * 24 * 3600 * 1000;
        let (mut n, mut k) = (0, l);
        while k.goes_on(end, Duration::from_millis(5)).more {
            n += 1;
            if n == 3 {
                k = serde_json::from_slice(&serde_json::to_vec(&k).unwrap()).unwrap();
            }
        }
        assert!(n > 5 && (k.year > 1 || k.week > FINAL), "{n}: year {} week {}", k.year, k.week);
        println!("four days away at 60X: year {} week {}, in {n} steps", k.year, k.week);
    }

    #[test]
    fn every_week_has_something_on_most_days() {
        for n in 1..=16 {
            let s = slots(n);
            assert_eq!(s.len(), n);
            let days: std::collections::BTreeSet<u32> = s.iter().map(|x| x.0).collect();
            assert!(days.len() >= [1, 2, 2, 3, 3, 3, 3, 4, 4, 5, 5, 5, 5, 6, 6, 6][n - 1], "{n}: {s:?}");
            assert!(s.iter().all(|x| (1..=6).contains(&x.0) && x.1 < 22 * 60));
        }
    }
}
