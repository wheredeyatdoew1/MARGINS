//! Who goes where: signings, cuts and trades every day of the season, and what fills the weeks between two of them:
//! contracts that run out, front offices that are turned over, free agency, the draft and training camp.

use super::founding::Step;
use super::people::{self, Deal, Person, Pos, Uid};
use super::staff::{Coach, DEALS, EYE, FRESH, PATIENCE, Role, beliefs};
use super::{Club, DRESSED, DraftRoom, Kind, League, Offer, Pick, SHEET, STARTS, shuffle};
use russet_core::components::Rng;

/// What a pick is worth, in the same money as somebody ([`League::worth`]).
fn pick_worth(p: &Pick, year: u32) -> f32 {
    [9.0, 4.5, 2.2, 1.2][(p.round as usize - 1).min(3)] * 0.85f32.powi(p.year.saturating_sub(year) as i32)
}

fn money(x: f32) -> f32 {
    (x * 10.0).round() / 10.0
}

impl League {
    /// How short a club is of somebody at a place (0: it has enough).
    pub fn need(&self, c: u8, pos: Pos) -> f32 {
        let mut own: Vec<f32> = self.men(c).filter(|p| p.pos == pos && p.deal.years > 0).map(|p| p.overall()).collect();
        own.sort_by(|a, b| b.total_cmp(a));
        let wanted = pos.wanted();
        let short = wanted.saturating_sub(own.len()) as f32;
        let good = own.iter().take(wanted.min(3)).sum::<f32>() / wanted.min(3) as f32;
        short * 1.2 + ((76.0 - good) / 8.0).max(0.0)
    }

    /// What somebody is worth to a club that would take on their deal: what they can do, how long they still can, and
    /// what they cost.
    pub fn worth(&self, c: u8, u: Uid) -> f32 {
        let p = self.p(u);
        let seen = p.seen_overall(self.off(Some(c), p)) + 0.25 * (p.growth as f32) * (27.0 - p.age as f32).max(0.0);
        let q = ((seen - 62.0) / 24.0).clamp(0.0, 1.3);
        let long = 1.0 + 0.06 * (28.0 - p.age as f32).clamp(-6.0, 6.0);
        let likes = self.club(c).staff[0].value(p.pos);
        let hurt = if p.can_play() { 1.0 } else { 0.8 };
        (0.5 + 17.0 * q * q * long * hurt * (0.85 + 0.30 * likes) + 0.35 * (p.value() - p.deal.pay)).max(0.1)
    }

    /// What somebody would sign for with a club (millions a year).
    pub fn asks(&self, u: Uid, c: u8) -> f32 {
        let p = self.p(u);
        let mut k = 1.0;
        if p.last_club == Some(c) || p.club == Some(c) {
            // (Loyalty: more of it the better they feel there.)
            k -= 0.04 + 0.08 * (p.mood[people::SOC] / 100.0);
        }
        k += 0.10 * (0.5 - self.record(c).rate());
        money((p.value() * k).max(self.rules.least))
    }

    // ---- Moves ----
    fn number_for(&mut self, c: u8, u: Uid) {
        let taken: Vec<u32> = self.men(c).chain(self.club(c).practice.iter().map(|k| self.p(*k))).filter(|p| p.uid != u).map(|p| p.number).collect();
        let (pos, now) = (self.p(u).pos, self.p(u).number);
        if now == 0 || taken.contains(&now) {
            let mut rng = self.dice("number", u as u64);
            self.p_mut(u).number = people::number(pos, &taken, &mut rng);
        }
    }

    /// Somebody is in no club's lists any more.
    fn leaves(&mut self, u: Uid) {
        for k in &mut self.clubs {
            for l in [&mut k.men, &mut k.sheet, &mut k.practice, &mut k.called] {
                l.retain(|x| *x != u);
            }
        }
    }

    /// Somebody joins a club: out of the pool (or from another one) and on to its roster, both or neither.
    pub fn joins(&mut self, u: Uid, c: u8, deal: Deal) {
        let was = self.p(u);
        let (kind, from) = (if was.prospect { Kind::Drafted } else if was.club.is_some_and(|k| k != c) { Kind::Trade } else { Kind::Signed }, was.club.or(was.last_club));
        self.went(kind, u, from, Some(c));
        self.leaves(u);
        self.clubs[c as usize].men.push(u);
        let (y, w, name) = (self.year, self.week, self.nick(c));
        let p = self.p_mut(u);
        let from = p.last_club;
        (p.club, p.last_club, p.deal, p.captain, p.block, p.prospect) = (Some(c), Some(c), deal, false, false, false);
        p.note(y, w, if from == Some(c) { format!("STAYS WITH THE {name}") } else { format!("JOINED THE {name}") });
        self.number_for(c, u);
    }

    /// Somebody is let go, into the pool.
    pub fn release(&mut self, u: Uid, why: &str) {
        let Some(c) = self.p(u).club else { return };
        self.leaves(u);
        let (y, w, nick) = (self.year, self.week, self.nick(c));
        let name = self.p(u).name();
        let p = self.p_mut(u);
        (p.club, p.deal, p.captain, p.block) = (None, Deal::default(), false, false);
        p.mood[people::CNF] = (p.mood[people::CNF] - 14.0).max(5.0);
        p.note(y, w, format!("RELEASED BY THE {nick}"));
        self.went(Kind::Cut, u, Some(c), None);
        self.tell(Kind::Cut, Some(c), u, format!("THE {nick} RELEASE {name}. {why}"));
        self.set_sheet(c);
    }

    /// Somebody out of the pool signs. False: there is no room for them, or no money.
    pub fn sign(&mut self, u: Uid, c: u8, deal: Deal) -> bool {
        if self.p(u).club.is_some() || self.p(u).retired || self.club(c).men.len() >= self.rules.roster as usize || deal.pay > self.space(c) + 0.05 {
            return false;
        }
        self.joins(u, c, deal);
        let (name, pos, nick) = (self.p(u).name(), self.p(u).pos.name(), self.nick(c));
        self.tell(Kind::Signed, Some(c), u, format!("THE {nick} SIGN {pos} {name}: {} YEAR{}, {:.1}M A YEAR.", deal.years, if deal.years == 1 { "" } else { "S" }, deal.pay));
        true
    }

    /// Whether clubs may trade just now.
    pub fn trades_on(&self) -> bool {
        self.founding.is_none() && !(self.week > self.rules.deadline && self.week <= super::FINAL || self.week == super::CAMP || self.draft_goes_on())
    }

    /// What a pick is worth, in the same money as somebody ([`League::worth`]).
    pub fn pick_worth(&self, p: &Pick) -> f32 {
        pick_worth(p, self.year)
    }

    /// Picks that can still be traded: those of a draft that hasn't been.
    pub fn picks_of(&self, c: u8) -> Vec<Pick> {
        let mut l: Vec<Pick> = self.picks.iter().filter(|p| p.owner == c && (p.year > self.year || self.week < super::DRAFT)).copied().collect();
        l.sort_by_key(|p| (p.year, p.round, p.from));
        l
    }

    /// How much a club likes it to give `gives` (and picks) for `gets`: from 1 on it does it. The second and third of
    /// several count for less: a crowd is not a star.
    pub fn likes(&self, c: u8, gives: &[Uid], gets: &[Uid], gives_picks: &[Pick], gets_picks: &[Pick]) -> f32 {
        let all = |l: &[Uid], ps: &[Pick], less: bool| {
            let mut v: Vec<f32> = l.iter().map(|u| self.worth(c, *u) * (1.0 + 0.10 * self.need(c, self.p(*u).pos).min(3.0))).chain(ps.iter().map(|p| pick_worth(p, self.year))).collect();
            v.sort_by(|a, b| b.total_cmp(a));
            v.iter().enumerate().map(|(i, v)| v * if less { [1.0, 0.85, 0.65, 0.5, 0.4][i.min(4)] } else { 1.0 }).sum::<f32>()
        };
        let gm = &self.club(c).staff[0];
        all(gets, gets_picks, true) / (all(gives, gives_picks, false) * (1.08 - 0.10 * gm.is[DEALS])).max(0.05)
    }

    /// Why a club can't do it whatever it is worth: its payroll, or how many it would have.
    pub fn bars(&self, c: u8, gives: &[Uid], gets: &[Uid]) -> Option<String> {
        let was = self.payroll(c);
        let after = was - gives.iter().map(|u| self.p(*u).deal.pay).sum::<f32>() + gets.iter().map(|u| self.p(*u).deal.pay).sum::<f32>();
        let men = self.club(c).men.len() + gets.len() - gives.len().min(self.club(c).men.len());
        // (A club that runs itself may be two over it for a while.)
        let most = self.rules.roster as usize + if self.you == Some(c) { 0 } else { 2 };
        let nick = self.nick(c);
        if self.rules.money && after > self.rules.cap && after > was {
            Some(format!("THE {nick} WOULD BE {:.1}M OVER THE SALARY CAP", after - self.rules.cap))
        } else if men < DRESSED {
            Some(format!("THE {nick} WOULD HAVE ONLY {men} PLAYERS. THEY NEED {DRESSED}."))
        } else if men > most && gets.len() > gives.len() {
            Some(format!("THE {nick} WOULD HAVE {men} PLAYERS. THE LIMIT IS {most}."))
        } else {
            None
        }
    }

    /// Whether a club would do it: gives `gives` (and picks) for `gets`.
    pub fn agrees(&self, c: u8, gives: &[Uid], gets: &[Uid], gives_picks: &[Pick], gets_picks: &[Pick]) -> bool {
        self.bars(c, gives, gets).is_none() && self.likes(c, gives, gets, gives_picks, gets_picks) >= 1.0
    }

    /// The least a club could add to what it gives (`men`, `picks`) for `gets` so that `c` does it: one more of them, or
    /// one more pick, or a pick and one more.
    pub fn evens(&self, c: u8, from: u8, men: &[Uid], picks: &[Pick], gets: &[Uid], gets_picks: &[Pick]) -> Option<(Vec<Uid>, Vec<Pick>)> {
        let fits = |m: &[Uid], p: &[Pick]| self.agrees(c, gets, m, gets_picks, p) && self.bars(from, m, gets).is_none();
        let mut more: Vec<(f32, Option<Uid>, Option<Pick>)> = self.men(from).filter(|q| !q.captain && !men.contains(&q.uid)).map(|q| {
            // (Nobody gives away somebody they can't play without first.)
            let few = self.men(from).filter(|o| o.pos == q.pos).count() <= q.pos.wanted();
            (self.worth(from, q.uid) + if few { 4.0 } else { 0.0 }, Some(q.uid), None)
        }).collect();
        let free: Vec<Pick> = self.picks_of(from).into_iter().filter(|p| !picks.contains(p)).collect();
        more.extend(free.iter().map(|p| (pick_worth(p, self.year), None, Some(*p))));
        more.sort_by(|a, b| a.0.total_cmp(&b.0));
        let with = |u: Option<Uid>, ps: &[Pick]| (men.iter().copied().chain(u).collect::<Vec<_>>(), picks.iter().chain(ps).copied().collect::<Vec<_>>());
        let one = more.iter().map(|m| with(m.1, m.2.as_slice())).find(|(m, p)| fits(m, p));
        one.or_else(|| {
            free.iter().rev().find_map(|f| more.iter().filter(|m| m.2 != Some(*f)).map(|m| { let (a, mut b) = with(m.1, m.2.as_slice()); b.push(*f); (a, b) }).find(|(m, p)| fits(m, p)))
        })
    }

    /// Whom a club would rather trade than keep: those on its trade block, and where it has more than it needs.
    pub fn spare(&self, c: u8) -> Vec<Uid> {
        let mut out: Vec<Uid> = self.men(c).filter(|p| p.block).map(|p| p.uid).collect();
        if self.you != Some(c) {
            for pos in people::ALL {
                let mut own: Vec<&Person> = self.men(c).filter(|p| p.pos == pos && !p.captain && p.can_play()).collect();
                own.sort_by(|a, b| b.overall().total_cmp(&a.overall()));
                // (The one behind those who play, if they are good enough for somebody else.)
                out.extend(own.iter().skip(pos.wanted().max(1)).filter(|p| self.worth(c, p.uid) > 1.4 && !p.block).take(1).map(|p| p.uid));
            }
        }
        out
    }

    /// Two clubs exchange people and picks.
    pub fn trade(&mut self, a: u8, b: u8, from_a: &[Uid], from_b: &[Uid], picks_a: &[Pick], picks_b: &[Pick]) {
        for (list, to) in [(from_a, b), (from_b, a)] {
            for u in list {
                let deal = self.p(*u).deal;
                self.joins(*u, to, deal);
            }
        }
        for (list, to) in [(picks_a, b), (picks_b, a)] {
            for p in list {
                if let Some(q) = self.picks.iter_mut().find(|q| *q == p) {
                    q.owner = to;
                }
            }
        }
        let say = |l: &League, us: &[Uid], ps: &[Pick]| {
            let mut t: Vec<String> = us.iter().map(|u| format!("{} {}", l.p(*u).pos.short(), l.p(*u).name())).collect();
            t.extend(ps.iter().map(|p| format!("A ROUND {} PICK OF SEASON {}", p.round, p.year)));
            t.join(" AND ")
        };
        let text = format!("THE {} SEND {} TO THE {} FOR {}.", self.nick(a), say(self, from_a, picks_a), self.nick(b), say(self, from_b, picks_b)).replace("..", ".");
        let u = from_a.first().or(from_b.first()).copied().unwrap_or(0);
        self.tell(Kind::Trade, Some(a), u, text);
        self.set_sheet(a);
        self.set_sheet(b);
    }

    // ---- Every day of the season ----
    /// What each club does on an ordinary day. (A person's own club does nothing by itself, but it is asked.)
    pub(super) fn business(&mut self) {
        // (Some weeks nobody has any patience.)
        let appetite = Rng::stream(self.seed ^ ((self.year as u64) << 8) ^ self.week as u64, "appetite").range(0.3, 1.7);
        for c in 0..self.clubs.len() as u8 {
            let mut rng = self.dice("business", c as u64);
            let (sign, cut, deal) = (rng.f32(), rng.f32(), rng.f32());
            if self.you == Some(c) {
                continue;
            }
            if sign < 0.35 && self.club(c).men.len() < self.rules.roster as usize && self.space(c) >= self.rules.least {
                self.fills_up(c, 1);
            }
            if cut < 0.085 * appetite && self.club(c).men.len() > DRESSED + 1 {
                let dear = self.men(c).filter(|p| !p.captain && p.deal.pay > 1.35 * p.value() && self.men(c).filter(|q| q.pos == p.pos).count() > SHEET.iter().filter(|q| **q == p.pos).count()).max_by(|a, b| (a.deal.pay - a.value()).total_cmp(&(b.deal.pay - b.value()))).map(|p| p.uid);
                if let Some(u) = dear {
                    self.release(u, "PAID MORE THAN THEY WERE WORTH.");
                }
            }
            if self.day == 0 {
                self.fills_practice(c);
            }
            if self.week <= self.rules.deadline && deal < 0.02 + 0.05 * self.club(c).staff[0].is[DEALS] * appetite {
                self.looks_for_trade(c, &mut rng);
            }
        }
    }

    /// Signs up to `n` out of the pool, on the least there is: where the club is thinnest, or whoever is best.
    fn fills_up(&mut self, c: u8, n: usize) {
        for _ in 0..n {
            if self.club(c).men.len() >= self.rules.roster as usize || self.space(c) < self.rules.least {
                return;
            }
            let seen = |p: &Person| p.seen_overall(self.off(Some(c), p));
            let thin = people::ALL.into_iter().map(|p| (p, self.need(c, p))).max_by(|a, b| a.1.total_cmp(&b.1)).filter(|x| x.1 > 0.6).map(|x| x.0);
            let best = |pos: Option<Pos>| self.pool().filter(|p| pos.is_none_or(|q| p.pos == q)).max_by(|x, y| seen(x).total_cmp(&seen(y))).map(|p| p.uid);
            let Some(u) = thin.and_then(|p| best(Some(p))).or_else(|| best(None)) else { return };
            self.sign(u, c, Deal { pay: self.rules.least, years: 1 });
        }
    }

    /// Somebody they have too many of for somebody they are short of.
    fn looks_for_trade(&mut self, c: u8, rng: &mut Rng) {
        let want = people::ALL.into_iter().max_by(|a, b| self.need(c, *a).total_cmp(&self.need(c, *b)));
        let Some(want) = want.filter(|p| self.need(c, *p) > 0.4) else { return };
        let mut others: Vec<u8> = (0..self.clubs.len() as u8).filter(|d| *d != c).collect();
        shuffle(&mut others, rng);
        for d in others {
            let mut theirs: Vec<Uid> = self.men(d).filter(|p| p.pos == want && !p.captain).map(|p| p.uid).collect();
            // (Whoever is on the block first.)
            theirs.sort_by(|a, b| self.p(*b).block.cmp(&self.p(*a).block).then(self.worth(c, *b).total_cmp(&self.worth(c, *a))));
            let mut ours: Vec<Uid> = self.men(c).filter(|p| p.pos != want && !p.captain).map(|p| p.uid).collect();
            shuffle(&mut ours, rng);
            for t in theirs.into_iter().take(3) {
                for o in &ours {
                    if !self.agrees(c, &[*o], &[t], &[], &[]) {
                        continue;
                    }
                    if self.you == Some(d) {
                        // (They ask: whoever runs it decides.)
                        if self.offers.len() < 6 && !self.offers.iter().any(|x| x.from == c) {
                            // (And a pick on top, where they would rather give it than go without.)
                            let more: Vec<Pick> = if self.likes(d, &[t], &[*o], &[], &[]) >= 1.0 { Vec::new() } else { self.picks_of(c).into_iter().rev().find(|p| self.agrees(c, &[*o], &[t], &[*p], &[])).into_iter().collect() };
                            let text = format!("THE {} WANT {} AND OFFER {}{}.", self.nick(c), self.p(t).name(), self.p(*o).name(), more.first().map_or(String::new(), |p| format!(" AND A ROUND {} PICK", p.round)));
                            self.offers.push(Offer { from: c, wants: vec![t], gives: vec![*o], picks: more, week: self.week, text });
                        }
                        return;
                    }
                    if self.agrees(d, &[t], &[*o], &[], &[]) {
                        self.trade(c, d, &[*o], &[t], &[], &[]);
                        return;
                    }
                }
            }
        }
    }

    // ---- DRAMA ----
    /// A year comes off every contract the moment the season is over; some stop playing; the offices are gone through;
    /// and the league may change something about itself.
    pub(super) fn drama(&mut self) {
        self.votes();
        let mut rng = self.dice("drama", 0);
        if self.rules.money {
            for p in self.people.iter_mut().filter(|p| p.club.is_some()) {
                p.deal.years = p.deal.years.saturating_sub(1);
            }
        }
        let done: Vec<Uid> = self.people.iter().filter(|p| !p.retired && !p.prospect && p.age >= 32 && (p.club.is_some() || p.age >= 34)).map(|p| (p.uid, 0.07 * (p.age - 31) as f32 + if p.overall() < 72.0 { 0.15 } else { 0.0 })).filter(|x| rng.f32() < x.1).map(|x| x.0).collect();
        for u in done {
            let (c, name, n) = (self.p(u).club, self.p(u).name(), self.p(u).career.len());
            self.leaves(u);
            let (y, w) = (self.year, self.week);
            let p = self.p_mut(u);
            (p.club, p.retired, p.captain) = (None, true, false);
            p.note(y, w, "RETIRED");
            self.may_be_famous(u);
            self.tell(Kind::Retired, c, u, format!("{name} RETIRES AFTER {} SEASON{} IN THE LEAGUE.", n.max(1), if n > 1 { "S" } else { "" }));
        }
        for c in 0..self.clubs.len() as u8 {
            self.review(c);
        }
        self.amend(&mut rng);
    }

    /// A manager goes through the four coaches: how the club did, and how they get along.
    fn review(&mut self, c: u8) {
        let mut rng = self.dice("review", c as u64);
        let r = self.record(c);
        let gm = self.club(c).staff[0].clone();
        for k in 1..5 {
            if let Some(why) = self.club(c).staff[k].is_out(&gm, r.rate()).filter(|_| self.you != Some(c)) {
                self.fires(c, k, why, &mut rng);
            }
        }
        let gm = &mut self.clubs[c as usize].staff[0];
        if rng.f32() < 0.50 * gm.is[super::staff::CHANGES] && r.rate() < 0.5 {
            gm.belief = (rng.next_u64() % beliefs(Role::Manager).len() as u64) as u8;
            gm.values_again(&mut rng);
            let (name, what, nick) = (gm.name(), gm.belief().name, self.nick(c));
            self.tell(Kind::Hired, Some(c), 0, format!("{nick} MANAGER {name} CHANGES PHILOSOPHY TO {what}."));
        }
        for k in &mut self.clubs[c as usize].staff {
            k.overruled = 0;
            k.age += 1;
            k.years += 1;
        }
    }

    /// Somebody loses their job, and somebody new has it at once. They begin from nothing, not from the last one's
    /// standing.
    pub fn fires(&mut self, c: u8, k: usize, why: &str, rng: &mut Rng) {
        let old = self.club(c).staff[k].clone();
        let mut list: Vec<Coach> = (0..4).map(|_| Coach::new(rng, old.role, self.year)).collect();
        let eye = self.club(c).staff[0].is[EYE];
        list.sort_by(|a, b| (b.is[0] + b.is[3]).total_cmp(&(a.is[0] + a.is[3])));
        // (A manager who can judge people finds the best of them.)
        let mut new = list.swap_remove(((1.0 - eye) * rng.f32() * 4.0) as usize % 4);
        new.stands = FRESH;
        new.why = format!("IN FOR {}", old.name());
        let nick = self.nick(c);
        self.tell(Kind::Fired, Some(c), 0, format!("THE {nick} FIRE {} {}: {why}.", old.role.name(), old.name()));
        self.tell(Kind::Hired, Some(c), 0, format!("{} IS THE NEW {} OF THE {nick}. PHILOSOPHY: {}.", new.name(), old.role.name(), new.belief().name));
        self.clubs[c as usize].staff[k] = new;
    }

    /// The one week the league changes itself, in public.
    fn amend(&mut self, rng: &mut Rng) {
        let r = &mut self.rules;
        let u = rng.f32();
        let text = if u < 0.40 {
            if !r.money {
                return;
            }
            let was = r.cap;
            r.cap = (r.cap * rng.range(1.03, 1.10) / 1.0).round();
            format!("THE SALARY CAP CHANGES FROM {was:.0}M TO {:.0}M.", r.cap)
        } else if u < 0.52 && r.roster < 48 {
            r.roster += 1;
            format!("THE ROSTER LIMIT IS NOW {}.", r.roster)
        } else if u < 0.62 {
            let most = (r.weeks() * 4 / 5).max(1);
            r.deadline = if r.deadline >= most { (most * 3 / 4).max(1) } else { r.deadline + 1 };
            format!("THE TRADE DEADLINE IS NOW WEEK {}.", r.deadline)
        } else if u < 0.70 && r.least < 1.2 {
            r.least = money(r.least + 0.1);
            format!("THE MINIMUM SALARY IS NOW {:.1}M.", r.least)
        } else {
            return;
        };
        self.tell(Kind::Rule, None, 0, format!("THE OWNERS HAVE VOTED. {text}"));
    }

    // ---- FREE AGENCY ----
    /// Everybody whose contract is over is out of their club, and remembers which it was. A club may keep its own first.
    pub(super) fn opens_market(&mut self) {
        for c in 0..self.clubs.len() as u8 {
            // (Whoever only trained with them is free to go, too.)
            for u in self.club(c).practice.clone() {
                self.leaves(u);
                let p = self.p_mut(u);
                (p.club, p.deal) = (None, Deal::default());
            }
            let mut over: Vec<Uid> = self.men(c).filter(|p| p.deal.years == 0).map(|p| p.uid).collect();
            over.sort_by(|a, b| self.p(*b).overall().total_cmp(&self.p(*a).overall()));
            let mut rng = self.dice("keeps", c as u64);
            for u in over {
                let asks = self.asks(u, c);
                let keeps = self.you != Some(c) && asks <= self.space(c) + self.p(u).deal.pay - 6.0 * self.rules.least && self.worth(c, u) > 0.75 * asks && rng.f32() < 0.55 + 0.3 * self.club(c).staff[0].is[PATIENCE];
                if keeps {
                    let years = self.term(1 + (rng.next_u64() % if self.p(u).age < 29 { 4 } else { 2 }) as u32);
                    self.joins(u, c, Deal { pay: asks, years });
                    let (name, nick) = (self.p(u).name(), self.nick(c));
                    self.tell(Kind::Signed, Some(c), u, format!("{name} STAYS WITH THE {nick}: {years} YEAR{}, {asks:.1}M A YEAR.", if years == 1 { "" } else { "S" }));
                } else {
                    self.leaves(u);
                    let (y, w) = (self.year, self.week);
                    let p = self.p_mut(u);
                    (p.club, p.deal, p.captain) = (None, Deal::default(), false);
                    p.note(y, w, "CONTRACT EXPIRED");
                }
            }
        }
    }

    /// A day of the market: the best who are left hear what everybody offers, and take the best of it.
    pub(super) fn free_agency(&mut self) {
        let mut rng = self.dice("market", 0);
        let mut left: Vec<Uid> = self.pool().filter(|p| p.overall() > 66.0).map(|p| p.uid).collect();
        left.sort_by(|a, b| self.p(*b).value().total_cmp(&self.p(*a).value()));
        let n = (left.len() / (7 - self.day.min(6)) as usize).max(1);
        for u in left.into_iter().take(n) {
            let pos = self.p(u).pos;
            let mut best: Option<(f32, u8, Deal)> = None;
            for c in 0..self.clubs.len() as u8 {
                let asks = self.asks(u, c);
                let deal = if self.you == Some(c) {
                    match self.bids.iter().find(|b| b.0 == u) { Some(b) => b.1, None => continue }
                } else {
                    let wants = self.need(c, pos);
                    let bid = money(asks * rng.range(0.84, 1.06) * (1.0 + 0.07 * wants.min(3.0)) * (0.92 + 0.16 * self.club(c).staff[0].value(pos)));
                    if wants < 0.3 && rng.f32() < 0.7 {
                        continue;
                    }
                    Deal { pay: bid.max(self.rules.least), years: self.term(1 + (rng.next_u64() % if self.p(u).age < 29 { 4 } else { 2 }) as u32) }
                };
                let keep = (DRESSED.saturating_sub(self.club(c).men.len() + 1)) as f32 * self.rules.least;
                if self.club(c).men.len() >= self.rules.roster as usize || deal.pay + keep > self.space(c) || deal.pay < asks * 0.80 {
                    continue;
                }
                let home = if self.p(u).last_club == Some(c) { 1.08 } else { 1.0 };
                let score = deal.pay * home * (0.95 + 0.12 * self.record(c).rate()) * (1.0 + 0.02 * deal.years as f32);
                if best.is_none_or(|b| score > b.0) {
                    best = Some((score, c, deal));
                }
            }
            if let Some((_, c, deal)) = best {
                self.sign(u, c, deal);
            }
        }
        let gone: Vec<Uid> = self.bids.iter().map(|b| b.0).filter(|u| self.p(*u).club.is_some()).collect();
        self.bids.retain(|b| !gone.contains(&b.0));
        if self.day == 6 {
            self.bids.clear();
        }
    }

    // ---- THE DRAFT ----
    /// Everybody is in their rooms: the last of the year before chooses first. It waits until somebody begins it.
    pub(super) fn opens_draft(&mut self) {
        let order: Vec<u8> = match self.past.last() {
            Some(y) => {
                let mut o: Vec<u8> = y.table.iter().rev().map(|r| r.club).filter(|c| *c != y.champion && *c != y.second).collect();
                o.extend([y.second, y.champion]);
                o
            }
            None => self.table().iter().rev().map(|r| r.club).collect(),
        };
        let mut list = Vec::new();
        for round in 1..=self.rules.rounds {
            for c in &order {
                list.extend(self.picks.iter().find(|p| p.year == self.year && p.round == round && p.from == *c).copied());
            }
        }
        self.draft = DraftRoom { order: list, ..Default::default() };
    }

    pub fn draft_goes_on(&self) -> bool {
        (self.week == super::DRAFT || self.step_is(Step::Draft)) && self.draft.taken.len() < self.draft.order.len() && self.candidates().next().is_some()
    }
    /// Whoever can be chosen: those who come out of school, or everybody when the league is built.
    pub fn candidates(&self) -> impl Iterator<Item = &Person> {
        let all = self.step_is(Step::Draft);
        self.people.iter().filter(move |p| if all { p.club.is_none() && !p.prospect && !p.retired } else { p.prospect })
    }
    pub fn on_the_clock(&self) -> Option<Pick> {
        self.draft.order.get(self.draft.taken.len()).copied()
    }

    /// Those who can be chosen, the best first, as a club sees them.
    pub fn board(&self, c: Option<u8>) -> Vec<(Uid, f32)> {
        let mut all: Vec<(Uid, f32)> = self.candidates().map(|p| {
            let b = self.off(c, p) * 1.2;
            // (What could become of them counts as much as what they are.)
            let w = p.pos.weights();
            let top = w.iter().map(|(k, x)| p.top[*k] * x).sum::<f32>() / w.iter().map(|x| x.1).sum::<f32>();
            // (The first fifteen as they always were.)
            let who = c.map_or(15, |c| if c < 15 { c as u64 } else { (c as u64 + 1) << 40 });
            let u = Rng::stream((p.uid as u64) << 4 | who, "board").range(-1.0, 1.0);
            (p.uid, 0.55 * p.seen_overall(b) + 0.45 * (top + u * b) - 0.5 * (p.age as f32 - 22.0) - match p.pos { Pos::Passer => -1.5, Pos::Full => 5.0, Pos::Kicker | Pos::Punter => 11.0, _ => 0.0 })
        }).collect();
        all.sort_by(|a, b| b.1.total_cmp(&a.1));
        all
    }

    /// Those a club really thinks about, and what each is to it.
    fn weighed(&self, c: u8, board: &[(Uid, f32)], rng: &mut Rng) -> Vec<(Uid, f32)> {
        let gm = &self.club(c).staff[0];
        let first = self.founding.is_some();
        let must = if first { self.must_take(c) } else { None };
        board.iter().filter(|(u, _)| must.as_ref().is_none_or(|m| m.contains(&self.p(*u).pos))).take(if first { 24 } else { 9 }).map(|(u, s)| {
            let pos = self.p(*u).pos;
            (*u, s - if first { 7.0 * self.full_of(c, pos) } else { 0.0 } + 2.2 * self.need(c, pos).min(3.0) + 5.0 * (gm.value(pos) - 0.5) + rng.range(-1.0, 1.0))
        }).collect()
    }

    /// How much of its time the club on the clock takes (0 to 1). It hangs on who sits in the room, whether manager and
    /// head coach get along, and how close the two best on their list are; and now and then the phone rings.
    pub fn ponders(&self) -> f32 {
        let Some(pick) = self.on_the_clock() else { return 0.0 };
        let c = pick.owner;
        let n = self.draft.taken.len() as u64;
        let (gm, coach) = (&self.club(c).staff[0], &self.club(c).staff[1]);
        // (Whoever listens thinks as long as the one they listen to.)
        let ear = 0.20 + 0.35 * gm.is[super::staff::LISTENS];
        let slow = |k: &super::staff::Coach| super::staff::THINKS[k.nature as usize % super::staff::THINKS.len()];
        let room = slow(gm) * (1.0 - ear) + slow(coach) * ear + 0.5 * (0.50 - coach.stands).max(0.0);
        let mut list = self.weighed(c, &self.board(Some(c)), &mut self.dice("pick", n));
        list.sort_by(|a, b| b.1.total_cmp(&a.1));
        let gap = if list.len() > 1 { list[0].1 - list[1].1 } else { 9.0 };
        let close = 1.0 - (gap / 3.0).clamp(0.0, 1.0);
        let mut rng = self.dice("ponders", n);
        let phone = if rng.f32() < 0.07 { 0.35 } else { 0.0 };
        let x = 0.62 * room + 0.26 * close - 0.08 + phone + rng.range(-0.12, 0.12);
        // (Less hangs on the later ones.)
        (x * if pick.round == 1 { 1.0 } else { 0.8 }).clamp(0.05, 0.985)
    }

    /// The club on the clock chooses; `who`: somebody else has chosen for it.
    pub fn draft_pick(&mut self, who: Option<Uid>) -> Option<(Pick, Uid)> {
        let pick = self.on_the_clock().filter(|_| self.draft_goes_on())?;
        let c = pick.owner;
        let board = self.board(Some(c));
        let mut rng = self.dice("pick", self.draft.taken.len() as u64);
        let first = self.founding.is_some();
        let list = self.weighed(c, &board, &mut rng);
        let u = who.filter(|u| board.iter().any(|b| b.0 == *u)).or_else(|| list.iter().copied().max_by(|a, b| a.1.total_cmp(&b.1)).map(|x| x.0))?;
        let n = self.draft.taken.len() as u32;
        let pay = [2.6, 1.6, 1.0, 0.8][(pick.round as usize - 1).min(3)] * (1.0 - 0.02 * (n % 8) as f32);
        let place = board.iter().position(|b| b.0 == u).unwrap_or(0) as i32;
        let year = self.year;
        let deal = if first { self.founding_deal(u, n) } else { Deal { pay: money(pay.max(self.rules.least)), years: self.term(3) } };
        self.joins(u, c, deal);
        let p = self.p_mut(u);
        if first {
            p.note(1, 0, format!("PICKED IN ROUND {}, PICK {} OF THE FIRST DRAFT", pick.round, n + 1));
        } else {
            p.drafted = [year, pick.round, n + 1];
        }
        let (name, pos, school, nick) = (p.name(), p.pos.name(), if p.school.is_empty() { String::new() } else { format!(", {}", p.school.to_uppercase()) }, self.nick(c));
        self.tell(Kind::Drafted, Some(c), u, format!("ROUND {}, PICK {}: THE {nick} TAKE {pos} {name}{school}.", pick.round, n + 1));
        let say = |rng: &mut Rng, l: &[&str]| l[(rng.next_u64() % l.len() as u64) as usize].to_string();
        let t = if place > 6 {
            say(&mut rng, &["NOBODY ELSE HAD THEM THIS HIGH. WE DID.", "THE PHONE WENT QUIET FOR A MOMENT.", "THAT IS OUR GUY. ALWAYS WAS."])
        } else if place == 0 {
            say(&mut rng, &["WE CAN'T BELIEVE THEY WERE STILL THERE.", "CARD IN. NOBODY EVEN SAT DOWN.", "BEST ON OUR BOARD, EASY."])
        } else {
            say(&mut rng, &["FILLS A HOLE. NEXT.", "THE COORDINATORS WANTED THIS ONE.", "GOOD VALUE WHERE WE ARE.", "WE TRIED TO MOVE UP. DIDN'T NEED TO."])
        };
        self.draft.talk.push((c, t));
        self.draft.taken.push(u);
        if first && !self.draft_goes_on() {
            self.is_founded();
        }
        Some((pick, u))
    }

    // ---- TRAINING CAMP ----
    /// Cuts first, then filling up: whoever is left over goes to whoever is short, on the least there is.
    pub(super) fn camp(&mut self) {
        // (Whoever wasn't chosen is a free agent like everybody else.)
        for p in self.people.iter_mut().filter(|p| p.prospect) {
            p.prospect = false;
        }
        for c in 0..self.clubs.len() as u8 {
            while self.club(c).men.len() > self.rules.roster as usize || self.space(c) < 0.0 && self.club(c).men.len() > DRESSED {
                let out = self.men(c).filter(|p| self.men(c).filter(|q| q.pos == p.pos).count() > SHEET.iter().filter(|q| **q == p.pos).count()).min_by(|x, y| {
                    let worth = |p: &Person| p.seen_overall(self.off(Some(c), p)) + 1.2 * p.growth as f32 * (26.0 - p.age as f32).max(0.0) * 0.4 - 0.6 * (p.deal.pay - p.value()).max(0.0) + if p.drafted[0] == self.year { 6.0 } else { 0.0 };
                    worth(x).total_cmp(&worth(y))
                }).map(|p| p.uid);
                let Some(u) = out else { break };
                self.release(u, "CUT IN TRAINING CAMP.");
            }
        }
        for _ in 0..self.rules.roster * self.rules.clubs {
            // (Whoever is shortest, first.)
            let short = (0..self.clubs.len() as u8).filter(|c| self.club(*c).men.len() < self.rules.roster as usize - 1).min_by_key(|c| self.club(*c).men.len());
            let Some(c) = short else { break };
            let before = self.club(c).men.len();
            self.fills_up(c, 1);
            if self.club(c).men.len() == before {
                // (No money left: they take somebody all the same if they couldn't line up otherwise.)
                if before >= DRESSED {
                    break;
                }
                let Some(u) = self.pool().max_by(|a, b| a.overall().total_cmp(&b.overall())).map(|p| p.uid) else { break };
                let least = self.rules.least;
                self.joins(u, c, Deal { pay: least, years: 1 });
            }
        }
        for c in 0..self.clubs.len() as u8 {
            self.fills_practice(c);
        }
    }

    /// A club never goes into a game with too few: whoever is missing comes out of the pool.
    pub fn enough(&mut self, c: u8) {
        // (Somebody for a place that nobody of its own can fill, first.)
        for (pos, _) in self.short_of(c) {
            let near = self.club(c).men.iter().chain(&self.club(c).called).filter(|u| self.p(**u).can_play() && (self.p(**u).pos == pos || pos.near().contains(&self.p(**u).pos))).count() > SHEET[..STARTS].iter().filter(|p| **p == pos || pos.near().contains(p)).count();
            if near || self.club(c).men.len() >= self.rules.roster as usize + 2 {
                continue;
            }
            if let Some(u) = self.pool().filter(|p| p.pos == pos && p.can_play()).max_by(|a, b| a.overall().total_cmp(&b.overall())).map(|p| p.uid) {
                let least = self.rules.least;
                self.joins(u, c, Deal { pay: least, years: 1 });
            }
        }
        while self.club(c).men.len() < DRESSED {
            let Some(u) = self.pool().max_by(|a, b| a.overall().total_cmp(&b.overall())).map(|p| p.uid) else { return };
            let least = self.rules.least;
            self.joins(u, c, Deal { pay: least, years: 1 });
        }
    }

    pub fn captain(&mut self, u: Uid) {
        if let Some(c) = self.p(u).club {
            for k in self.club(c).men.clone() {
                self.p_mut(k).captain = k == u;
            }
        }
    }
}

impl Club {
    /// Whoever has this job.
    pub fn coach(&self, r: Role) -> &Coach {
        &self.staff[r as usize]
    }
}
