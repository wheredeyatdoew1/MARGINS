//! A league with a clock of its own ([`margins::league::live`]), as its pages show it: what time it is there, which games are
//! on and how they stand, and the way into one of them.

use super::pages::{P, color, name, short, tells};
use super::{Do, HOME, Office, Page};
use crate::kit::{BONE, DIM, Face, INK, LIT, RED, ROW, on};
use margins::ahead;
use margins::league::live::{self, Air, Stands};
use margins::league::record::{self, Kick, Snap};
use margins::league::{Game, League, Played};
use std::collections::VecDeque;
use std::time::Duration;

/// A play everybody talks about, in a game somebody may not be looking at.
#[derive(Clone)]
pub struct News {
    pub game: u32,
    pub snap: Snap,
    /// Since it was told (s).
    pub age: f32,
}

#[derive(Default)]
pub struct Going {
    pub news: VecDeque<News>,
    /// For how long it has had more to make up for than goes at once (s), and whether anything has changed meanwhile.
    behind: f32,
    stale: bool,
    last: Option<std::time::Instant>,
}

/// News is no news any longer after this (s).
const OLD: f32 = 150.0;

/// So long still: "3 DAYS", "2 H 05 MIN", "4:31".
pub fn until(s: f64) -> String {
    let s = s.max(0.0).ceil() as u64;
    match s {
        172_800.. => format!("{} DAYS", s / 86_400),
        3600.. => format!("{} H {:02} MIN", s / 3600, s / 60 % 60),
        _ => format!("{}:{:02}", s / 60, s % 60),
    }
}

/// "Q3 4:12", and between them what there is instead.
pub fn when(s: &Stands) -> String {
    let c = s.left.max(0.0).ceil() as u32;
    if s.done == 0 && s.score == [0; 2] && s.next == Kick::Off { "KICKOFF".into() } else if s.quarter == 3 && s.next == Kick::Off && s.left >= 299.0 { "HALFTIME".into() } else { format!("Q{} {}:{:02}", s.quarter, c / 60, c % 60) }
}

/// "3RD AND 4 AT THEIR 32".
pub fn what(s: &Stands) -> String {
    match s.next {
        Kick::Off => "KICKOFF".into(),
        Kick::Two => "EXTRA POINT TRY".into(),
        _ => format!("{} AND {} AT {} {}", ["1ST", "2ND", "3RD", "4TH"][(s.down.clamp(1, 4) - 1) as usize], if s.at + s.togo >= 100 { "GOAL".into() } else { s.togo.to_string() }, if s.at > 50 { "THEIR" } else { "OWN" }, if s.at > 50 { 100 - s.at } else { s.at }),
    }
}

/// What there is of it so far, as if that were all.
pub fn so_far(l: &League, g: &Game, a: &Air) -> Played {
    let snaps = a.told().to_vec();
    Played { score: a.stands().score, real: a.held || a.from > 0, odds: l.odds(g.home, g.away), lines: record::sums(&snaps, &a.who), totals: record::totals(&snaps), who: a.who.clone(), snaps, star: 0, goat: 0, hurt: Vec::new() }
}

impl Office {
    /// The clock goes on, whatever is on the screen. `most`: how long that may take in one picture.
    pub fn goes(&mut self, most: Duration) {
        let now = std::time::Instant::now();
        let dt = self.going.last.replace(now).map_or(0.0, |t| (now - t).as_secs_f32());
        self.going.news.iter_mut().for_each(|n| n.age += dt);
        self.going.news.retain(|n| n.age < OLD);
        // (It waits while somebody is in the draft room, as everything does.)
        let waits = self.air.on;
        let Some(l) = self.l.as_mut().filter(|l| l.is_live()) else { return };
        if waits {
            l.live.seen = live::clock();
            return;
        }
        let w = l.goes_on(live::clock(), most);
        for (id, k) in &w.plays {
            if let Some(s) = l.on_air(*id).and_then(|a| a.snaps.get(*k)).filter(|s| ahead::big(s)) {
                self.going.news.push_back(News { game: *id, snap: *s, age: 0.0 });
            }
        }
        if !w.more && self.going.behind == 0.0 && let Some(g) = w.began.first().and_then(|id| l.game(*id)) {
            let more = w.began.len() - 1;
            let word = format!("{} AT {} {}", name(g.away), name(g.home), if more > 0 { format!("AND {more} MORE KICK OFF") } else { "KICKING OFF".into() });
            self.said = (0.0, word);
        }
        self.going.stale |= w.days > 0 || !w.over.is_empty() || !w.began.is_empty();
        self.going.behind = if w.more { self.going.behind + dt.min(0.1) } else { 0.0 };
        if self.going.stale && !w.more {
            self.going.stale = false;
            self.touched();
            self.save();
        }
    }
    /// It has to make up for a longer time than a moment.
    pub(super) fn behind(&self) -> bool {
        self.going.behind > 0.25
    }

    /// What was missed goes by.
    pub(super) fn catches_up(&self, p: &mut P, l: &League) {
        p.rect(0.0, 0.0, p.w, p.h, INK, 1.0);
        let mid = p.w * 0.5;
        let y = p.h * 0.42;
        p.center(Face::Wide, 16.0, "CATCHING UP ON THE TIME YOU WERE AWAY", mid, y - 84.0, DIM);
        p.center(Face::Big, 96.0, &margins::league::week_name(l.week), mid, y, BONE);
        p.center(Face::Bold, 20.0, &format!("SEASON {} / {}", l.year, margins::league::DAYS[l.day as usize % 7]), mid, y + 78.0, LIT);
        let u = (self.going.behind * 0.8).fract();
        p.cells(mid - 160.0, y + 120.0, 320.0, 10.0, 24, u, LIT);
    }

    /// Where there is a button for the next day: the clock, and that it can stand still.
    pub(super) fn ticks(&mut self, p: &mut P, l: &League, x: f32, y: f32, w: f32, h: f32) {
        let one = (w - 10.0) * 0.5;
        let lit = p.place(Do::Hold, x, y, one, h);
        let still = l.live.paused;
        p.rect(x, y, one, h, if lit { LIT } else if still { BONE } else { ROW }, 1.0);
        p.center(Face::Bold, 15.0, if still { "RESUME" } else { "PAUSE" }, x + one * 0.5, y + h * 0.5, if lit || still { INK } else { BONE });
        p.rect(x + one + 10.0, y, one, h, INK, 1.0);
        p.center(Face::Big, 26.0, &l.hour(), x + one * 1.5 + 10.0, y + h * 0.36, if still { DIM } else { LIT });
        p.center(Face::Mono, 10.0, &if still { "PAUSED".into() } else { live::called(l.rules.live) }, x + one * 1.5 + 10.0, y + h * 0.76, DIM);
    }

    /// Between the two on the first page: how it stands, or when it begins; and what can be done about it.
    pub(super) fn middle_of(&self, p: &mut P, l: &League, g: &Game, mid: f32, y: f32) {
        match l.on_air(g.id) {
            Some(a) => {
                let s = a.stands();
                p.right(Face::Big, 58.0, &s.score[0].to_string(), mid - 24.0, y - 8.0, BONE);
                p.center(Face::Big, 30.0, "-", mid, y - 8.0, DIM);
                p.t(Face::Big, 58.0, &s.score[1].to_string(), mid + 24.0, y - 8.0, BONE);
                p.center(Face::Bold, 14.0, &when(&s), mid, y + 38.0, LIT);
            }
            None => {
                p.center(Face::Big, 52.0, "VS", mid, y - 8.0, LIT);
                p.center(Face::Bold, 13.0, &live::oclock(g.at as u32), mid, y + 34.0, BONE);
            }
        }
    }
    pub(super) fn ways_in(&self, p: &mut P, l: &League, g: &Game, x: f32, y: f32, w: f32, h: f32) {
        let yours = l.you.is_some_and(|c| g.has(c));
        let on_ = l.on_air(g.id).is_some();
        let one = (w - 24.0) * 0.5;
        if on_ {
            p.button(if yours { Do::Play(g.id) } else { Do::Watch(g.id) }, if yours { "PLAY" } else { "WATCH LIVE" }, x, y, one, h, true);
            p.button(Do::Open(Page::Game(g.id)), "LIVE STATS", x + one + 24.0, y, one, h, false);
        } else {
            p.rect(x, y, one, h, INK, 1.0);
            let t = format!("KICKOFF IN {}", until(l.begins_in(g.id).unwrap_or(0.0)));
            p.center(Face::Bold, (15.0 * (one - 20.0) / p.wide(Face::Bold, 15.0, &t)).min(15.0), &t, x + one * 0.5, y + h * 0.5, BONE);
            p.button(Do::Watch(g.id), "UNIFORMS & RULES", x + one + 24.0, y, one, h, false);
        }
    }

    /// The field of a game that is on, from above: where the ball is, and how far they have to go.
    pub(super) fn strip(&self, p: &mut P, l: &League, g: &Game, a: &Air, x: f32, y: f32, w: f32, h: f32) {
        let s = a.stands();
        let [home, away] = g.clubs();
        let end = w * 0.07;
        let (fx, fw) = (x + end, w - 2.0 * end);
        p.rect(x, y, w, h, ROW, 1.0);
        for (c, ex) in [(home, x), (away, x + w - end)] {
            p.rect(ex, y, end, h, color(c), 1.0);
            p.center(Face::Big, (h * 0.34).min(24.0), short(c), ex + end * 0.5, y + h * 0.5, on(color(c)));
        }
        for i in 1..10 {
            let lx = fx + fw * i as f32 / 10.0;
            p.rect(lx - 1.0, y, 2.0, h, INK, if i == 5 { 0.9 } else { 0.5 });
            p.center(Face::Mono, 10.0, &(if i <= 5 { i * 10 } else { 100 - i * 10 }).to_string(), lx, y + h - 11.0, DIM);
        }
        // (Home goes to the right.)
        let to = |at: i32| { let u = at.clamp(0, 100) as f32 / 100.0; fx + fw * if s.side == 0 { u } else { 1.0 - u } };
        let c = [home, away][s.side & 1];
        let bx = to(if s.next == Kick::Two { 98 } else { s.at });
        if s.next == Kick::No {
            let first = to(s.at + s.togo);
            p.rect(first - 2.0, y, 4.0, h, LIT, 1.0);
            p.rect(bx.min(first), y + h * 0.5 - 3.0, (first - bx).abs(), 6.0, LIT, 0.28);
        }
        // Where the last one went, for a moment.
        if let Some((q, age)) = a.last().filter(|q| q.1 < 9.0 && q.0.kick == Kick::No && q.0.yards != 0) {
            let of = |at: i32| { let u = at.clamp(0, 100) as f32 / 100.0; fx + fw * if q.side == 0 { u } else { 1.0 - u } };
            let (a_, b_) = (of(q.at), of(q.at + q.yards));
            p.rect(a_.min(b_), y + h * 0.28, (a_ - b_).abs(), 8.0, color([home, away][q.side as usize & 1]), (1.0 - age / 9.0).clamp(0.0, 1.0));
        }
        p.rect(bx - 10.0, y + h * 0.5 - 15.0, 20.0, 30.0, INK, 1.0);
        p.rect(bx - 7.0, y + h * 0.5 - 12.0, 14.0, 24.0, [0x9a, 0x50, 0x2b], 1.0);
        p.rect(bx - 1.5, y + h * 0.5 - 7.0, 3.0, 14.0, BONE, 1.0);
        p.logo(c, (bx + if s.side == 0 { -34.0 } else { 34.0 }).clamp(fx + 18.0, fx + fw - 18.0), y + h * 0.5, 34.0);
        let _ = l;
    }

    /// Under the two teams of a game that is on: where they are, what just happened, and the way in.
    pub(super) fn on_now(&mut self, p: &mut P, l: &League, g: &Game, a: &Air, x: f32, y: f32, w: f32) {
        let yours = l.you.is_some_and(|c| g.has(c));
        let bw = 240.0;
        self.strip(p, l, g, a, x, y, w - bw - 14.0, 92.0);
        p.button(if yours { Do::Play(g.id) } else { Do::Watch(g.id) }, if yours { "PLAY" } else { "WATCH LIVE" }, x + w - bw, y, bw, 92.0, true);
        let s = a.stands();
        let n = p.t(Face::Bold, 14.0, &what(&s), x, y + 112.0, LIT);
        if let Some((q, age)) = a.last() {
            p.fit(if q.weight() > 2 { Face::Bold } else { Face::Mono }, 14.0, &tells(l, q), x + n + 28.0, y + 112.0, w - n - 40.0, if age < 6.0 { BONE } else { DIM });
        }
    }

    /// The others that are on just now, in a row: one press leads to each of them.
    pub(super) fn others(&mut self, p: &mut P, l: &League, but: u32, x: f32, y: f32, w: f32) -> bool {
        let all: Vec<&Air> = l.live.air.iter().filter(|a| a.game != but).collect();
        if all.is_empty() {
            return false;
        }
        let one = (w / all.len().clamp(3, 6) as f32).min(300.0);
        for (i, a) in all.iter().take(6).enumerate() {
            let Some(g) = l.game(a.game) else { continue };
            let bx = x + i as f32 * one;
            let lit = p.place(Do::Open(Page::Game(a.game)), bx, y, one - 8.0, 40.0);
            p.rect(bx, y, one - 8.0, 40.0, if lit { LIT } else { ROW }, 1.0);
            let s = a.stands();
            p.logo(g.home, bx + 24.0, y + 20.0, 30.0);
            p.logo(g.away, bx + one - 32.0, y + 20.0, 30.0);
            let ink = if lit { INK } else { BONE };
            p.center(Face::Big, 20.0, &format!("{} - {}", s.score[0], s.score[1]), bx + (one - 8.0) * 0.5, y + 14.0, ink);
            p.center(Face::Mono, 9.0, &when(&s), bx + (one - 8.0) * 0.5, y + 32.0, if lit { INK } else { DIM });
        }
        true
    }

    /// In a word how it is with a game: when it begins, how far it is, or nothing.
    pub(super) fn says_when(&self, l: &League, g: &Game) -> Option<(String, bool)> {
        if let Some(a) = l.on_air(g.id) {
            return Some((when(&a.stands()), true));
        }
        (l.is_live() && g.played.is_none()).then(|| (live::oclock(g.at as u32), false))
    }

    /// Somebody wants to go from the game they are in to this one.
    pub fn switches(&mut self, id: u32) -> Option<super::Event> {
        let l = self.l.as_ref().filter(|l| l.on_air(id).is_some())?;
        let yours = l.game(id).is_some_and(|g| l.you.is_some_and(|c| g.has(c)));
        self.at = HOME;
        Some(self.act(if yours { Do::Play(id) } else { Do::Watch(id) }))
    }
    /// The other games that are on: which, who plays, and how it stands.
    pub fn also(&self, but: u32) -> Vec<(u32, String, String)> {
        let Some(l) = &self.l else { return Vec::new() };
        l.live.air.iter().filter(|a| a.game != but).filter_map(|a| {
            let g = l.game(a.game)?;
            let s = a.stands();
            Some((a.game, format!("{} AT {}", name(g.away), name(g.home)), format!("{} - {}  {}", s.score[1], s.score[0], when(&s))))
        }).collect()
    }
    /// What has just happened elsewhere, once each.
    pub fn fresh(&mut self, but: u32) -> Vec<News> {
        self.going.news.drain(..).filter(|n| n.game != but && n.age < 20.0).collect()
    }
}

/// A red dot that says something is on.
pub fn dot(p: &mut P, x: f32, y: f32, clock: f32) {
    p.rect(x - 4.0, y - 4.0, 8.0, 8.0, RED, if clock.fract() < 0.6 { 1.0 } else { 0.35 });
}
