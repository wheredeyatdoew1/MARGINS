//! Watches a match that is really played and writes it down ([`Snap`]), from what is on the field and nothing else.

use super::people::Uid;
use super::record::{End, Kick, NONE, Snap};
use crate::kicks;
use crate::flight::{Ball, THROWN};
use crate::grip::{Grip, ON_BALL, ON_PLAYER, id};
use crate::play::{self, LIVE, MATCH, OVER, Play};
use crate::seven::{RETURNED, SAFETY, TOUCHDOWN, YARD};
use crate::{Athlete, Id, NOBODY, wear};
use glam::Vec3;
use russet_core::components::Transform;
use russet_ecs::{Entity, World};

/// Somebody on the field: which club (0 home, 1 away) and which of its men.
type Who = (usize, usize);

#[derive(Default)]
pub struct Book {
    pub snaps: Vec<Snap>,
    phase: u32,
    count: u32,
    /// As it was at the snap.
    start: Option<Snap>,
    thrown: Option<(Who, Option<Who>)>,
    /// Who had the ball last, on whose team, and who has had hold of them since when.
    had: Option<(Who, u32)>,
    grabs: Vec<(Who, f32)>,
    swats: [u32; 2],
    slapped: Option<Who>,
    lost: Option<(Who, Option<Who>)>,
    /// Whoever it was thrown to really had hold of it; and who of the others was at him while he did.
    held: Option<(Who, Option<Who>)>,
    kicks: Option<Who>,
}

fn of(w: &World, p: &Play, i: Id) -> Option<Who> {
    w.get::<Athlete>(Entity { index: i[0], generation: i[1] }).map(|a| (wear::club(p, a), a.which as usize))
}

impl Book {
    /// A new match: nothing is written down of it.
    pub fn new() -> Book {
        Book::default()
    }

    /// Looks at the match as it is now (once a frame). `who`: the fifteen of each club. True: a play has just been
    /// written down.
    pub fn look(&mut self, w: &World, p: &Play, who: &[Vec<Uid>; 2]) -> bool {
        if p.drill != MATCH {
            return false;
        }
        let uid = |x: Option<Who>| x.and_then(|(c, k)| who[c].get(k)).copied().unwrap_or(NONE);
        let yards = |x: f32| (x / YARD).round() as i32;
        if p.phase == LIVE && (self.phase != LIVE || self.count != p.count) {
            let side = p.club.min(1) as u8;
            self.start = Some(Snap { quarter: p.quarter as u8, left: p.left, side, down: p.down as u8, togo: yards(p.first - p.line).max(1), at: yards(p.line) + 50, yards: 0, pass: false, passer: NONE, ball: NONE, stop: NONE, other: NONE, end: End::Tackled, score: p.score, first: false, stopped: false, kick: Kick::No, far: 0, off: 0, caller: 0 });
            (self.thrown, self.had, self.slapped, self.lost, self.held) = (None, None, None, None, None);
            self.kicks = w.query_ref::<&Athlete>().find(|a| a.team == 0 && a.slot == 0).map(|a| (wear::club(p, a), a.which as usize)).filter(|_| p.kick != 0);
            self.grabs.clear();
            self.swats = [p.tally[play::SWATS], p.tally[play::FUMBLES]];
        }
        let ball = w.query_ref::<(&Ball, &Transform)>().next().map(|(b, t)| (*b, t.pos));
        if p.phase == LIVE {
            let carrier = w.query_ref::<(Entity, &Athlete)>().find(|x| x.1.carries != 0).map(|(e, a)| (id(e), (wear::club(p, a), a.which as usize), a.team, a.throws, a.target));
            if let Some((e, me, team, throws, target)) = carrier {
                if self.had.is_some_and(|h| h.0 != me) {
                    self.grabs.clear();
                }
                self.had = Some((me, team));
                if throws >= 0.0 && team == 0 {
                    self.thrown = Some((me, of(w, p, target)));
                }
                for g in w.query_ref::<&Grip>().filter(|g| g.kind == ON_PLAYER && g.on == e) {
                    if let Some(x) = of(w, p, g.by) {
                        self.grabs.retain(|q| q.0 != x);
                        self.grabs.push((x, p.clock));
                    }
                }
            } else if let Some((b, _)) = &ball
                && b.state == THROWN
                && let Some(t) = &mut self.thrown
                && t.1.is_none()
            {
                // (Where he meant it to go is known a moment later.)
                t.1 = w.query_ref::<&Athlete>().find(|a| a.team == 0 && wear::club(p, a) == t.0.0 && a.which as usize == t.0.1).and_then(|a| of(w, p, a.target)).filter(|_| b.dead == 0);
            }
            let near = |team: u32| {
                let at = ball.map_or(Vec3::ZERO, |b| b.1);
                w.query_ref::<(&Athlete, &Transform)>().filter(|(a, _)| a.team == team).min_by(|a, b| a.1.pos.distance(at).total_cmp(&b.1.pos.distance(at))).map(|(a, _)| (wear::club(p, a), a.which as usize))
            };
            // A pass that is in somebody's hands, and isn't theirs yet.
            if let Some((from, _)) = self.thrown && ball.is_some_and(|b| b.0.state == THROWN) {
                for g in w.query_ref::<&Grip>().filter(|g| g.kind == ON_BALL) {
                    let e = Entity { index: g.by[0], generation: g.by[1] };
                    let Some((a, t)) = w.get::<Athlete>(e).zip(w.get::<Transform>(e)) else { continue };
                    let me = (wear::club(p, a), a.which as usize);
                    if a.team != 0 || me == from {
                        continue;
                    }
                    // (A hand on him, or as good as one.)
                    let by = w.query_ref::<&Grip>().find(|g| g.kind == ON_PLAYER && g.on == id(e)).and_then(|g| of(w, p, g.by));
                    let by = by.or_else(|| w.query_ref::<(&Athlete, &Transform)>().filter(|(x, y)| x.team == 1 && y.pos.distance(t.pos) < 0.95).map(|(x, _)| (wear::club(p, x), x.which as usize)).next());
                    let was = self.held.filter(|h| h.0 == me).and_then(|h| h.1);
                    self.held = Some((me, by.or(was)));
                }
            }
            if p.tally[play::SWATS] > self.swats[0] {
                self.slapped = near(1);
            }
            if p.tally[play::FUMBLES] > self.swats[1] && self.lost.is_none() {
                self.lost = self.had.map(|h| (h.0, self.grabs.last().map(|g| g.0).or_else(|| near(1 - h.1.min(1)))));
            }
            self.swats = [p.tally[play::SWATS], p.tally[play::FUMBLES]];
        }
        let over = p.phase == OVER && self.phase == LIVE && self.count == p.count;
        (self.phase, self.count) = (p.phase, p.count);
        let Some(mut s) = self.start.filter(|_| over) else { return false };
        self.start = None;
        s.yards = yards(p.gain);
        s.score = p.score;
        // (Whoever had hold of him last; or whoever stood nearest, if nobody did.)
        let nearest = || {
            let (me, team) = self.had?;
            let at = w.query_ref::<(&Athlete, &Transform)>().find(|(a, _)| (wear::club(p, a), a.which as usize) == me).map(|x| x.1.pos)?;
            w.query_ref::<(&Athlete, &Transform)>().filter(|(a, _)| a.team != team).map(|(a, t)| (t.pos.distance(at), (wear::club(p, a), a.which as usize))).filter(|x| x.0 < 2.6).min_by(|a, b| a.0.total_cmp(&b.0)).map(|x| x.1)
        };
        let stop = self.grabs.last().map(|g| g.0).or_else(nearest);
        let had = self.had;
        let caught = p.result != play::INCOMPLETE && had.is_some_and(|h| self.thrown.is_some_and(|t| t.0 != h.0));
        s.pass = self.thrown.is_some();
        if let Some((from, to)) = self.thrown {
            (s.passer, s.ball) = (uid(Some(from)), uid(if caught && had.is_some_and(|h| h.1 == 0) { had.map(|h| h.0) } else { to }));
        } else {
            s.ball = uid(had.map(|h| h.0));
        }
        s.stop = uid(stop);
        s.first = p.news == crate::seven::NEW_SET;
        s.stopped = p.news == crate::seven::STOPPED;
        s.end = match p.result {
            _ if p.stands != 0 => End::Flag,
            play::INCOMPLETE => {
                (s.yards, s.stop, s.other) = (0, NONE, uid(self.slapped));
                if let Some((me, by)) = self.held {
                    s.ball = uid(Some(me));
                    if s.other == NONE && p.wide == 0 {
                        s.other = uid(by);
                    }
                }
                // (Dropped is only what he had hold of, in bounds, with nobody at him.)
                match self.held {
                    _ if p.wide != 0 => {
                        s.other = NONE;
                        End::Wide
                    }
                    Some((_, None)) if self.slapped.is_none() => End::Dropped,
                    _ => End::Incomplete,
                }
            }
            play::INTERCEPTED | RETURNED if p.lost == 0 => {
                (s.yards, s.other) = (0, uid(had.map(|h| h.0)));
                s.ball = uid(self.thrown.and_then(|t| t.1));
                if p.result == RETURNED { End::PickSix } else { End::Picked }
            }
            play::FUMBLE | RETURNED | play::INTERCEPTED => {
                let (who, by) = self.lost.map_or((had.map(|h| h.0), None), |l| (Some(l.0), l.1));
                (s.ball, s.other, s.stop) = (uid(who), uid(by), uid(had.map(|h| h.0).filter(|_| p.got == 1)));
                if p.result == RETURNED { End::PickSix } else if p.got == 1 { End::Lost } else { End::Kept }
            }
            TOUCHDOWN => End::Touchdown,
            SAFETY => End::Safety,
            play::OUT => End::Out,
            _ => {
                let behind = !s.pass && s.yards < 0 && !crate::eleven::only_runs(p) && had.is_some_and(|h| h.1 == 0 && w.query_ref::<&Athlete>().any(|a| a.team == 0 && a.slot == 0 && (wear::club(p, a), a.which as usize) == h.0));
                if behind {
                    (s.pass, s.passer) = (true, s.ball);
                    End::Sack
                } else {
                    End::Tackled
                }
            }
        };
        if s.end == End::Touchdown {
            s.yards = 100 - s.at;
        }
        if p.tries != 0 && !kicks::kicked(p) {
            (s.kick, s.stopped) = (Kick::Two, false);
        }
        if kicks::kicked(p) {
            let us = p.club.min(1) as usize;
            s.kick = match p.kick { kicks::PUNT => Kick::Punt, kicks::OFF => Kick::Off, kicks::ONSIDE => Kick::Onside, _ if p.tries != 0 => Kick::Point, _ => Kick::Goal };
            (s.pass, s.passer, s.first, s.stopped) = (false, NONE, false, false);
            (s.ball, s.off) = (uid(self.kicks), p.how as u8);
            let ends = yards(p.start + p.gain) + 50;
            let theirs = had.filter(|h| h.0.0 != us);
            s.far = if p.kick == kicks::GOAL { kicks::yards(p) } else if p.fielded != 0 { yards(p.fielded_at - p.line) } else { ends.min(100) - s.at };
            s.yards = kicks::back(p).unwrap_or(0);
            (s.other, s.stop) = (uid(theirs.map(|h| h.0)), if theirs.is_some() { uid(stop.filter(|x| x.0 == us)) } else { NONE });
            s.end = match p.result {
                kicks::GOOD => End::Good,
                _ if p.blocked != 0 || p.how == kicks::BLOCKED => {
                    (s.far, s.yards, s.stop) = (if p.kick == kicks::GOAL { s.far } else { 0 }, 0, NONE);
                    s.other = uid(self.slapped.filter(|x| x.0 != us).or(theirs.map(|h| h.0)));
                    if p.result == RETURNED { End::House } else { End::Blocked }
                }
                kicks::MISSED => End::Missed,
                kicks::TOUCHBACK => End::Touchback,
                kicks::ASTRAY => End::Astray,
                kicks::KEPT | TOUCHDOWN => End::Ours,
                RETURNED => End::House,
                play::FUMBLE if p.got == 0 => End::Ours,
                _ if p.how == kicks::FAIR => End::Fair,
                _ if p.fielded == 0 => End::Downed,
                _ => End::Back,
            };
            if matches!(s.end, End::Good | End::Missed | End::Touchback | End::Astray | End::Downed) {
                (s.other, s.stop, s.yards) = (NONE, NONE, 0);
            }
        }
        s.caller = if s.kick == Kick::No { p.caller as u8 } else { 0 };
        if s.kick == Kick::No && (s.first || s.end == End::Touchdown) {
            s.first = true;
        }
        self.snaps.push(s);
        true
    }

    /// A play that nobody saw ([`crate::ahead`]).
    pub fn adds(&mut self, s: Snap) {
        self.start = None;
        self.snaps.push(s);
    }

    /// Nobody on the field is anybody ([`NOBODY`]): for whoever only wants the numbers.
    pub fn strangers() -> [Vec<Uid>; 2] {
        let _ = NOBODY;
        [0u32, 1].map(|c| (0..15).map(|k| 100 * (c + 1) + k).collect())
    }
}
