//! A league that is built from nothing: everybody who plays and everybody who coaches in one room, then the jobs are
//! handed out, and then the clubs choose their squads one after the other. After that it is the first Tuesday.

use super::people::{ALL, Deal, Person, Pos, Uid};
use super::shape::Rules;
use super::staff::{Coach, EYE, QUALITY, ROLES, Role, SHRINKS};
use super::{DraftRoom, Kind, League, Pick, SHEET, shuffle};
use crate::stage::CLUBS;
use russet_core::components::Rng;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum Step {
    /// Everybody is there, and nobody belongs to anybody.
    Setup,
    /// The offices are filled.
    Hirings,
    /// The clubs choose.
    Draft,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Founding {
    pub step: Step,
    /// Who wants a job.
    pub room: Vec<Coach>,
    /// Which club has which place to fill, in order, and how many of them are filled.
    pub jobs: Vec<(u8, u8)>,
    pub given: usize,
}

impl Coach {
    /// An empty chair.
    pub fn nobody(role: Role) -> Coach {
        Coach { first: String::new(), last: "NOBODY YET".into(), is: [0.3; 6], at_once: 0, why: String::new(), ..Coach::new(&mut Rng::stream(1, "nobody"), role, 1) }
    }
    pub fn is_nobody(&self) -> bool {
        self.first.is_empty()
    }
}

/// How many of a position a club can't line up without.
fn least(pos: Pos) -> usize {
    SHEET.iter().filter(|p| **p == pos).count()
}

impl League {
    /// A new league with these rules; `build`: from nothing.
    pub fn with(seed: u64, rules: Rules, build: bool) -> League {
        let mut l = League::first(seed, rules.sane());
        if build {
            l.empties();
        }
        l
    }

    /// Everybody out of everywhere.
    fn empties(&mut self) {
        let mut rng = Rng::stream(self.seed, "hirings");
        for p in self.people.iter_mut().filter(|p| !p.prospect) {
            (p.club, p.last_club, p.deal, p.captain) = (None, None, Deal::default(), false);
            p.notes.clear();
        }
        let mut room = Vec::new();
        for c in &mut self.clubs {
            (c.men, c.sheet, c.practice) = (Vec::new(), Vec::new(), Vec::new());
            room.append(&mut c.staff);
            c.staff = ROLES.map(Coach::nobody).to_vec();
        }
        for r in ROLES {
            room.extend((0..self.clubs.len() / 2).map(|_| Coach::new(&mut rng, r, 1)));
        }
        shuffle(&mut room, &mut rng);
        let mut clubs: Vec<u8> = (0..self.clubs.len() as u8).collect();
        shuffle(&mut clubs, &mut rng);
        let jobs = clubs.iter().flat_map(|c| (0..ROLES.len() as u8).map(|k| (*c, k))).collect();
        self.founding = Some(Founding { step: Step::Setup, room, jobs, given: 0 });
    }

    pub fn step_is(&self, s: Step) -> bool {
        self.founding.as_ref().is_some_and(|f| f.step == s)
    }

    /// Everybody has been looked at.
    pub fn to_the_hirings(&mut self) {
        if let Some(f) = &mut self.founding && f.step == Step::Setup {
            f.step = Step::Hirings;
        }
    }

    /// The next job is given to somebody: which club, and which place.
    pub fn hires(&mut self) -> Option<(u8, usize)> {
        let f = self.founding.as_ref().filter(|f| f.step == Step::Hirings)?;
        let (c, k) = *f.jobs.get(f.given)?;
        let mut rng = self.dice("hires", f.given as u64);
        // (Whoever judges people well finds the good ones; the first one of a club is found by its owner.)
        let eye = if k == 0 { 0.5 } else { self.club(c).staff[0].is[EYE] };
        let role = ROLES[k as usize];
        let worth = |x: &Coach, rng: &mut Rng| if role == Role::Manager { x.is.iter().take(3).sum::<f32>() / 3.0 } else { 0.6 * x.is[QUALITY] + 0.4 * x.is[SHRINKS] } + (1.0 - eye) * rng.range(-0.5, 0.5);
        let best = f.room.iter().enumerate().filter(|x| x.1.role == role).map(|(i, x)| (i, worth(x, &mut rng))).max_by(|a, b| a.1.total_cmp(&b.1))?.0;
        let f = self.founding.as_mut()?;
        let mut new = f.room.remove(best);
        f.given += 1;
        let done = f.given >= f.jobs.len();
        (new.stands, new.why) = (super::staff::FIRST[k as usize], "THERE FROM THE FIRST DAY".into());
        let nick = &CLUBS[c as usize].name;
        self.tell(Kind::Hired, Some(c), 0, format!("{} IS THE FIRST {} OF THE {nick}. PHILOSOPHY: {}.", new.name(), role.name(), new.belief().name));
        self.clubs[c as usize].staff[k as usize] = new;
        if done {
            self.opens_founding_draft();
        }
        Some((c, k as usize))
    }

    /// There and back again, until every squad is full.
    fn opens_founding_draft(&mut self) {
        let mut rng = self.dice("order", 0);
        let mut clubs: Vec<u8> = (0..self.clubs.len() as u8).collect();
        shuffle(&mut clubs, &mut rng);
        let rounds = self.rules.roster.min((self.pool().count() / clubs.len()) as u32);
        let mut order = Vec::new();
        for round in 1..=rounds {
            order.extend(clubs.iter().map(|c| Pick { year: self.year, round, from: *c, owner: *c }));
            clubs.reverse();
        }
        self.draft = DraftRoom { order, ..Default::default() };
        if let Some(f) = &mut self.founding {
            f.step = Step::Draft;
        }
    }

    /// Whom a club may still take without being short of somebody in the end (None: anybody).
    pub(super) fn must_take(&self, c: u8) -> Option<Vec<Pos>> {
        let left = self.draft.order[self.draft.taken.len()..].iter().filter(|p| p.owner == c).count();
        let short: Vec<(Pos, usize)> = ALL.into_iter().map(|p| (p, least(p).saturating_sub(self.men(c).filter(|m| m.pos == p).count()))).filter(|x| x.1 > 0).collect();
        (short.iter().map(|x| x.1).sum::<usize>() >= left).then(|| short.iter().map(|x| x.0).collect())
    }
    /// Enough of a position already: the next one is worth less.
    pub(super) fn full_of(&self, c: u8, pos: Pos) -> f32 {
        (self.men(c).filter(|m| m.pos == pos).count() + 1).saturating_sub(pos.wanted()) as f32
    }
    pub(super) fn founding_deal(&self, u: Uid, n: u32) -> Deal {
        let mut rng = self.dice("deal", u as u64 ^ (n as u64) << 32);
        let p: &Person = self.p(u);
        Deal { pay: ((p.value() * rng.range(0.80, 1.05) * 10.0).round() / 10.0).max(self.rules.least), years: self.term(1 + (rng.next_u64() % 4) as u32) }
    }

    /// The last one is chosen: from here on it is a league like any other.
    pub(super) fn is_founded(&mut self) {
        self.founding = None;
        self.draft = DraftRoom::default();
        self.fits_cap();
        self.set_captains();
        for c in 0..self.clubs.len() as u8 {
            self.enough(c);
            self.fills_practice(c);
            self.set_sheet(c);
        }
    }

    /// What is left to do of the step it is at, all at once.
    pub fn founds(&mut self) {
        match self.founding.as_ref().map(|f| f.step) {
            Some(Step::Setup) => self.to_the_hirings(),
            Some(Step::Hirings) => while self.step_is(Step::Hirings) && self.hires().is_some() {},
            Some(Step::Draft) => while self.draft_goes_on() { self.draft_pick(None); },
            None => {}
        }
    }
}
