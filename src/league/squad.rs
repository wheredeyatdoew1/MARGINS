//! The practice squad: those who train with a club without a place on its roster. They cost little, and when a club would
//! have to line somebody up where they don't belong, it calls one of them up for the day.

use super::people::{Deal, Pos, Uid};
use super::{CALLS, Kind, League, SHEET, STARTS};
use crate::stage::CLUBS;
use russet_core::components::Rng;

/// Whom clubs keep there, one after the other.
pub const PRACTICES: [Pos; 14] = [
    Pos::Corner, Pos::Tackle, Pos::Receiver, Pos::Outside, Pos::Runner, Pos::End, Pos::Passer, Pos::Free, Pos::Guard, Pos::Nose, Pos::Tight, Pos::Middle, Pos::Receiver, Pos::Strong,
];
/// What one of them gets, as a part of the least anybody on a roster does.
pub const TRAINS: f32 = 0.3;

impl League {
    /// Whether somebody only trains with their club.
    pub fn trains(&self, u: Uid) -> bool {
        self.p(u).club.is_some_and(|c| self.club(c).practice.contains(&u))
    }

    /// At which positions a club is short of somebody who can play for the places it has to fill: how many are missing.
    pub fn short_of(&self, c: u8) -> Vec<(Pos, usize)> {
        let club = self.club(c);
        let can = |pos: Pos| club.men.iter().chain(&club.called).filter(|u| self.p(**u).pos == pos && self.p(**u).can_play()).count();
        let mut out: Vec<(Pos, usize)> = Vec::new();
        for pos in super::people::ALL {
            let asks = SHEET[..STARTS].iter().filter(|p| **p == pos).count();
            let has = can(pos);
            if has < asks {
                out.push((pos, asks - has));
            }
        }
        out
    }

    /// Before a game: for whoever is missing somebody comes up from the practice squad, for this one game.
    pub(super) fn calls_up(&mut self, c: u8) {
        for (pos, n) in self.short_of(c) {
            for _ in 0..n {
                if self.club(c).called.len() >= CALLS {
                    return;
                }
                let best = |near: bool| {
                    self.club(c).practice.iter().copied().filter(|u| {
                        let p = self.p(*u);
                        p.can_play() && !self.club(c).called.contains(u) && if near { pos.near().contains(&p.pos) } else { p.pos == pos }
                    }).max_by(|a, b| self.p(*a).at(pos).total_cmp(&self.p(*b).at(pos)))
                };
                let Some(u) = best(false).or_else(|| best(true)) else { break };
                self.call(u);
            }
        }
    }

    /// Somebody of the practice squad is dressed for the next game.
    pub fn call(&mut self, u: Uid) -> bool {
        let Some(c) = self.p(u).club.filter(|c| self.club(*c).practice.contains(&u) && !self.club(*c).called.contains(&u) && self.club(*c).called.len() < CALLS) else { return false };
        self.clubs[c as usize].called.push(u);
        let (name, pos, nick) = (self.p(u).name(), self.p(u).pos.name(), &CLUBS[c as usize].name);
        self.tell(Kind::Called, Some(c), u, format!("THE {nick} CALL UP {pos} {name} FROM THE PRACTICE SQUAD."));
        let (y, w) = (self.year, self.week);
        self.p_mut(u).note(y, w, "CALLED UP FROM THE PRACTICE SQUAD");
        self.set_sheet(c);
        true
    }

    /// And isn't after all, or goes back after it.
    pub fn sends_back(&mut self, u: Uid) {
        let Some(c) = self.p(u).club else { return };
        self.clubs[c as usize].called.retain(|x| *x != u);
        self.set_sheet(c);
    }

    /// Somebody out of the pool, or off the roster, trains with a club from now on. False: there is no room.
    pub fn practices(&mut self, u: Uid, c: u8) -> bool {
        let p = self.p(u);
        if self.club(c).practice.len() >= self.rules.practice as usize || p.retired || p.prospect || p.club.is_some_and(|k| k != c) || self.club(c).practice.contains(&u) {
            return false;
        }
        let (from, pay) = (p.club, self.rules.least * TRAINS);
        if from.is_none() {
            // (They count under the cap, too.)
            if pay > self.space(c) + 0.05 {
                return false;
            }
            self.joins(u, c, Deal::default());
        }
        let club = &mut self.clubs[c as usize];
        club.men.retain(|x| *x != u);
        club.practice.push(u);
        self.p_mut(u).deal = Deal { pay, years: 1 };
        self.p_mut(u).captain = false;
        let (name, pos, nick) = (self.p(u).name(), self.p(u).pos.name(), &CLUBS[c as usize].name);
        self.tell(Kind::Signed, Some(c), u, format!("{pos} {name} JOINS THE PRACTICE SQUAD OF THE {nick}."));
        self.set_sheet(c);
        true
    }

    /// One of them gets a place on the roster for good. False: there is no room for them, or no money.
    pub fn promotes(&mut self, u: Uid) -> bool {
        let Some(c) = self.p(u).club.filter(|c| self.club(*c).practice.contains(&u)) else { return false };
        if self.club(c).men.len() >= self.rules.roster as usize || self.rules.least > self.space(c) + 0.05 {
            return false;
        }
        let club = &mut self.clubs[c as usize];
        club.practice.retain(|x| *x != u);
        club.called.retain(|x| *x != u);
        club.men.push(u);
        self.p_mut(u).deal = Deal { pay: self.rules.least, years: 1 };
        let (name, pos, nick) = (self.p(u).name(), self.p(u).pos.name(), &CLUBS[c as usize].name);
        self.tell(Kind::Signed, Some(c), u, format!("THE {nick} MOVE {pos} {name} UP TO THE ROSTER."));
        self.set_sheet(c);
        true
    }

    /// The practice squad of a club as full as it may be, with the best who are left at what it could be short of.
    pub(super) fn fills_practice(&mut self, c: u8) {
        for _ in 0..PRACTICES.len() {
            if self.club(c).practice.len() >= self.rules.practice as usize {
                return;
            }
            let has = |pos: Pos| self.club(c).practice.iter().filter(|u| self.p(**u).pos == pos).count();
            let depth = |pos: Pos| self.men(c).filter(|p| p.pos == pos && p.can_play()).count() as f32 - SHEET[..STARTS].iter().filter(|p| **p == pos).count() as f32;
            let mut list: Vec<Pos> = super::people::ALL.into_iter().filter(|p| p.unit() != 2 && has(*p) == 0).collect();
            list.sort_by(|a, b| depth(*a).total_cmp(&depth(*b)));
            let best = |pos: Pos| self.pool().filter(|p| p.pos == pos && p.can_play()).max_by(|a, b| a.overall().total_cmp(&b.overall())).map(|p| p.uid);
            let Some(u) = list.into_iter().find_map(best) else { return };
            self.practices(u, c);
        }
    }

    /// A league from when everybody attacked and defended, and a club had eighteen: whoever is there gets the position they
    /// are best at, and every club as many more as it needs now.
    pub(super) fn widens(&mut self) {
        let mut rng = Rng::stream(self.seed ^ 0x3a, "widens");
        self.rules.roster = self.rules.roster.max(super::Rules::default().roster);
        self.rules.practice = super::Rules::default().practice;
        let fits = |old: Pos| -> &'static [Pos] {
            match old {
                Pos::Passer => &[Pos::Passer],
                Pos::Runner => &[Pos::Runner, Pos::Middle, Pos::Full, Pos::Outside],
                Pos::Receiver => &[Pos::Receiver, Pos::Corner, Pos::Free],
                Pos::Tight => &[Pos::Tight, Pos::Strong, Pos::Outside],
                _ => &[Pos::Tackle, Pos::Guard, Pos::Center, Pos::End, Pos::Nose],
            }
        };
        // (The best of a club choose first; and nobody is left with six who do the same.)
        for c in 0..self.clubs.len() {
            let mut men = self.clubs[c].men.clone();
            men.sort_by(|a, b| self.p(*b).overall().total_cmp(&self.p(*a).overall()));
            let mut has: Vec<Pos> = Vec::new();
            for u in men {
                let short = |pos: Pos| pos.wanted().saturating_sub(has.iter().filter(|p| **p == pos).count()) as f32 / pos.wanted() as f32;
                let p = self.p(u);
                let pos = fits(p.pos).iter().copied().max_by(|a, b| (p.at(*a) + 9.0 * short(*a)).total_cmp(&(p.at(*b) + 9.0 * short(*b)))).unwrap_or(p.pos);
                has.push(pos);
                self.p_mut(u).pos = pos;
            }
        }
        for k in 0..self.people.len() {
            let p = &mut self.people[k];
            if p.club.is_none() {
                p.pos = fits(p.pos).iter().copied().max_by(|a, b| { let l = |x: Pos| p.at(x) + ((k * 7 + x as usize * 5) % 11) as f32; l(*a).total_cmp(&l(*b)) }).unwrap_or(p.pos);
            }
        }
        // Everybody who is missing, about as good as those at the end of a bench and better.
        let before: Vec<f32> = (0..self.clubs.len() as u8).map(|c| self.payroll(c)).collect();
        let more = |l: &mut League, pos: Pos, good: f32, rng: &mut Rng| {
            let u = rng.f32();
            let p = super::people::born(0, rng, pos, 22 + (u * u * 12.0) as u32, good);
            l.takes_in(p)
        };
        for c in 0..self.clubs.len() as u8 {
            for pos in super::people::ALL {
                let has = self.men(c).filter(|p| p.pos == pos).count();
                for k in has..pos.wanted().max(SHEET.iter().filter(|p| **p == pos).count()) {
                    let good = if k < SHEET[..STARTS].iter().filter(|p| **p == pos).count() { rng.range(-0.6, 0.9) } else { rng.range(-1.3, 0.0) };
                    let u = more(self, pos, good, &mut rng);
                    let deal = Deal { pay: ((self.p(u).value() * rng.range(0.8, 1.0) * 10.0).round() / 10.0).max(self.rules.least), years: self.term(1 + (rng.next_u64() % 4) as u32) };
                    self.joins(u, c, deal);
                }
            }
            self.clubs[c as usize].own = false;
        }
        for k in 0..self.clubs.len() * 14 {
            more(self, PRACTICES[k % PRACTICES.len()], rng.range(-1.6, -0.3), &mut rng);
        }
        for k in 0..self.clubs.len() {
            more(self, [Pos::Kicker, Pos::Punter, Pos::Full, Pos::Center][k % 4], rng.range(-1.2, 0.0), &mut rng);
        }
        self.moves.clear();
        // (As much room under the cap as there was.)
        let most = (0..self.clubs.len()).map(|c| self.payroll(c as u8) - before[c]).fold(0.0, f32::max);
        self.rules.cap = ((self.rules.cap + most) / 5.0).ceil() * 5.0;
        for c in 0..self.clubs.len() as u8 {
            self.fills_practice(c);
            self.set_sheet(c);
        }
        self.wire.retain(|w| !(w.year == self.year && w.week == self.week && w.kind == Kind::Signed));
        self.tell(Kind::Rule, None, 0, format!("THE OWNERS HAVE VOTED. FROM NOW ON NOBODY PLAYS BOTH WAYS: SQUADS OF {}, SEVENTEEN POSITIONS AND A PRACTICE SQUAD.", self.rules.roster));
    }
}
