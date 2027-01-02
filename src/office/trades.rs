//! The trade center: with whom, what goes either way, whether they would do it and why not, and who everybody is before
//! they are given away; every club's draft picks; whom the clubs would rather trade than keep; and what has been traded.

use super::pages::{EDGE, P, TOP, color, name, second, short, worth};
use super::{Do, Event, Office, Page, TRADES};
use crate::kit::{BONE, DIM, Face, INK, LIT, LINE, PANEL, RED, ROW, mix};
use margins::league::people::{GROWTH, Person, Pos, TIERS, Uid, tier};
use margins::league::{CAMP, DRAFT, FINAL, Kind, League, Pick};
use margins::stage::CLUBS;
use margins::traits;

/// How many people and picks a club can give in one trade.
const MOST: usize = 6;
const GROUPS: [&str; 5] = ["ALL", "OFFENSE", "DEFENSE", "KICKERS", "DRAFT PICKS"];

/// What can be given: somebody, or a pick.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Thing {
    Man(Uid),
    Pick(Pick),
}

/// What is done on that page.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Barter {
    /// With this club; or from somebody's own page, with them in it already.
    With(u8),
    About(Uid),
    /// Which of a side's are listed (0: one's own).
    Group(u8, u8),
    /// Into the trade, or out of it again.
    Put(u8, Thing),
    /// The same where it lies among what is traded.
    Out(u8, Thing),
    /// They say what else they would want.
    Evens,
    Clear,
    Proposes,
}

/// The trade somebody puts together.
#[derive(Default)]
pub struct Trades {
    with: Option<u8>,
    gives: [Vec<Thing>; 2],
    group: [u8; 2],
    from: [usize; 2],
    more: [usize; 2],
    /// Where the two lists are (pixels), to know which of them the wheel is meant for.
    at: [[f32; 4]; 2],
    /// Who or what was looked at last on each side.
    seen: [Option<Thing>; 2],
}

impl Trades {
    fn men(&self, k: usize) -> Vec<Uid> {
        self.gives[k].iter().filter_map(|t| if let Thing::Man(u) = t { Some(*u) } else { None }).collect()
    }
    fn picks(&self, k: usize) -> Vec<Pick> {
        self.gives[k].iter().filter_map(|t| if let Thing::Pick(p) = t { Some(*p) } else { None }).collect()
    }
    /// With whom, if that is still somebody else.
    fn other(&self, l: &League, you: u8) -> u8 {
        self.with.filter(|c| *c != you && (*c as usize) < l.clubs.len()).unwrap_or(if you == 0 { 1 } else { 0 })
    }
    /// Whoever isn't there any longer is out of it.
    fn tidies(&mut self, l: &League, two: [u8; 2]) {
        for (k, c) in two.into_iter().enumerate() {
            let there = |t: &Thing| match t {
                Thing::Man(u) => l.club(c).men.contains(u),
                Thing::Pick(p) => l.picks_of(c).contains(p),
            };
            self.gives[k].retain(there);
            self.seen[k] = self.seen[k].filter(there);
        }
    }
}

fn says(p: &Pick) -> String {
    format!("ROUND {} PICK", p.round)
}

impl Office {
    /// What the wheel does to the two lists. False: it isn't over one of them.
    pub(super) fn leafs(&mut self, by: i32) -> bool {
        if self.at != TRADES || self.sub() != 0 {
            return false;
        }
        let t = &mut self.trades;
        let on = self.mouse.or_else(|| self.on.and_then(|d| self.places.iter().find(|p| p.1 == d)).map(|p| [p.0[0] + 1.0, p.0[1] + 1.0]));
        let Some(k) = on.and_then(|m| t.at.iter().position(|b| (b[0]..b[0] + b[2]).contains(&m[0]) && (b[1]..b[1] + b[3]).contains(&m[1]))) else { return false };
        let was = t.from[k];
        t.from[k] = (was as i32 + by).clamp(0, t.more[k] as i32) as usize;
        t.from[k] != was
    }

    pub(super) fn barters(&mut self, l: &mut League, b: Barter) -> Event {
        let Some(you) = l.you else {
            self.say("CONTROL A TEAM TO TRADE");
            return Event::Nothing;
        };
        if let Barter::About(u) = b {
            let Some(c) = l.p(u).club.filter(|c| l.club(*c).men.contains(&u)) else { return Event::Nothing };
            let k = (c != you) as usize;
            let t = &mut self.trades;
            if k == 1 && t.other(l, you) != c {
                (t.with, t.gives) = (Some(c), [std::mem::take(&mut t.gives[0]), Vec::new()]);
            }
            if !t.gives[k].contains(&Thing::Man(u)) {
                t.gives[k] = vec![Thing::Man(u)];
            }
            (t.seen[k], t.group[k]) = (Some(Thing::Man(u)), 0);
            self.sub.insert(TRADES, 0);
            self.go(TRADES);
            return Event::Nothing;
        }
        let them = self.trades.other(l, you);
        self.trades.tidies(l, [you, them]);
        let t = &mut self.trades;
        match b {
            Barter::With(c) => {
                if c != them && c != you {
                    (t.with, t.gives[1], t.seen[1], t.from[1]) = (Some(c), Vec::new(), None, 0);
                }
            }
            Barter::Group(k, g) => (t.group[k as usize & 1], t.from[k as usize & 1]) = (g, 0),
            Barter::Put(k, x) | Barter::Out(k, x) => {
                let k = k as usize & 1;
                t.seen[k] = Some(x);
                match t.gives[k].iter().position(|y| *y == x) {
                    Some(i) => drop(t.gives[k].remove(i)),
                    None if t.gives[k].len() >= MOST => self.say(format!("A TEAM CAN TRADE AT MOST {MOST} PLAYERS AND PICKS AT ONCE")),
                    None => t.gives[k].push(x),
                }
            }
            Barter::Clear => t.gives = Default::default(),
            Barter::Evens => {
                let (men, picks, gets, gets_picks) = (t.men(0), t.picks(0), t.men(1), t.picks(1));
                if gets.is_empty() && gets_picks.is_empty() {
                    self.say("FIRST CHOOSE WHAT YOU WANT FROM THEM");
                } else if l.agrees(them, &gets, &men, &gets_picks, &picks) {
                    self.say("THEY ALREADY ACCEPT THIS TRADE");
                } else {
                    match l.evens(them, you, &men, &picks, &gets, &gets_picks).filter(|(m, p)| m.len() + p.len() <= MOST) {
                        Some((m, p)) => {
                            let new: Vec<String> = m.iter().filter(|u| !men.contains(u)).map(|u| l.p(*u).brief()).chain(p.iter().filter(|q| !picks.contains(q)).map(|q| format!("A {} (SEASON {})", says(q), q.year))).collect();
                            t.gives[0] = m.into_iter().map(Thing::Man).chain(p.into_iter().map(Thing::Pick)).collect();
                            t.seen[0] = t.gives[0].last().copied();
                            self.say(format!("THE {} ALSO WANT {}", name(them), new.join(" AND ")));
                        }
                        None => self.say("NOTHING YOU HAVE WOULD BE ENOUGH FOR THEM"),
                    }
                }
            }
            Barter::Proposes => {
                let (men, picks, gets, gets_picks) = (t.men(0), t.picks(0), t.men(1), t.picks(1));
                if !l.trades_on() {
                    self.say(shut(l));
                } else if men.len() + picks.len() == 0 || gets.len() + gets_picks.len() == 0 {
                    self.say("BOTH TEAMS HAVE TO GIVE SOMETHING");
                } else if let Some(why) = l.bars(you, &men, &gets).or_else(|| l.bars(them, &gets, &men)) {
                    self.say(why);
                } else if l.agrees(them, &gets, &men, &gets_picks, &picks) {
                    l.trade(you, them, &men, &gets, &picks, &gets_picks);
                    t.gives = Default::default();
                    self.say(format!("THE {} ACCEPT. TRADE COMPLETED.", name(them)));
                    self.save_of(l);
                } else {
                    let much = l.likes(them, &gets, &men, &gets_picks, &picks);
                    self.say(format!("THE {} REJECT THE TRADE. THEY WANT {} MORE.", name(them), if much < 0.55 { "MUCH" } else if much < 0.85 { "SOMETHING" } else { "A LITTLE" }));
                }
            }
            Barter::About(_) => {}
        }
        Event::Nothing
    }

    /// The page.
    pub(super) fn trading(&mut self, p: &mut P, l: &League) {
        let (x, w) = (EDGE, p.w - 2.0 * EDGE);
        let sub = self.sub() as usize;
        let offers = if l.offers.is_empty() { "OFFERS TO YOU".to_string() } else { format!("OFFERS TO YOU ({})", l.offers.len()) };
        let list = [("PROPOSE A TRADE", Do::Sub(0)), (offers.as_str(), Do::Sub(1)), ("DRAFT PICKS", Do::Sub(2)), ("TRADE BLOCK", Do::Sub(3)), ("COMPLETED TRADES", Do::Sub(4))];
        p.tabs(&list, sub.min(4), x, TOP, 38.0, 13.0);
        p.rule(x, TOP + 38.0, w);
        let open = l.trades_on();
        p.right(Face::Mono, 12.0, &if open { if l.week <= FINAL { format!("TRADES CLOSE AFTER WEEK {}", l.rules.deadline) } else { "TRADES ARE OPEN".into() } } else { shut(l).to_string() }, x + w, TOP + 18.0, if open { DIM } else { RED });
        let (y, h) = (TOP + 52.0, p.h - 72.0 - TOP - 52.0);
        match sub {
            0 => match l.you {
                Some(you) => self.proposes(p, l, you, [x, y, w, h]),
                None => drop(p.para(Face::Mono, 14.0, "Control a team to propose trades. Choose one under SETTINGS. The other tabs show every team's draft picks, who is on the trade block and which trades have been made.", x, y + 24.0, w * 0.6, 4, DIM)),
            },
            1 => self.offers(p, l, x, y, w),
            2 => self.all_picks(p, l, [x, y, w, h]),
            3 => {
                let mut men: Vec<&Person> = (0..l.clubs.len() as u8).flat_map(|c| l.spare(c)).map(|u| l.p(u)).collect();
                men.sort_by_cached_key(|q| (std::cmp::Reverse(q.block), std::cmp::Reverse(worth(l, q)), q.uid));
                p.t(Face::Mono, 12.0, "PLAYERS THEIR TEAMS WOULD RATHER TRADE THAN KEEP. OPEN A PLAYER TO MAKE AN OFFER FOR THEM.", x, y + 6.0, DIM);
                self.list(p, l, &men, false, x, y + 26.0, w, h - 26.0);
            }
            _ => self.made(p, l, [x, y, w, h]),
        }
    }

    fn proposes(&mut self, p: &mut P, l: &League, you: u8, [x, y, w, h]: [f32; 4]) {
        let them = self.trades.other(l, you);
        self.trades.tidies(l, [you, them]);
        if let Some(Do::Barter(Barter::Put(k, t) | Barter::Out(k, t))) = self.on {
            self.trades.seen[k as usize & 1] = Some(t);
        }
        // With whom.
        let all: Vec<u8> = (0..l.clubs.len() as u8).filter(|c| *c != you).collect();
        let per = if all.len() > 16 { all.len().div_ceil(2) } else { all.len() };
        let high = if all.len() > 16 { 40.0 } else { 54.0 };
        let n = p.t(Face::Bold, 13.0, "TRADE WITH", x, y + high * 0.5, BONE) + 20.0;
        let one = ((w - n + 6.0) / per as f32 - 6.0).min(150.0);
        for (i, c) in all.iter().enumerate() {
            let (cx, cy) = (x + n + (i % per) as f32 * (one + 6.0), y + (i / per) as f32 * (high + 6.0));
            let lit = p.place(Do::Barter(Barter::With(*c)), cx, cy, one, high);
            p.rect(cx, cy, one, high, if *c == them { BONE } else if lit { LIT } else { PANEL }, 1.0);
            let small = one < 96.0;
            p.logo(*c, if small { cx + one * 0.5 } else { cx + 30.0 }, cy + high * 0.5, high * 0.74);
            if !small {
                p.fit(Face::Bold, 12.0, if one < 130.0 { short(*c) } else { name(*c) }, cx + 56.0, cy + high * 0.5, one - 60.0, if *c == them || lit { INK } else { BONE });
            }
        }
        let y0 = y + all.len().div_ceil(per) as f32 * (high + 6.0) + 12.0;
        let h = h - (y0 - y);
        let gap = 18.0;
        let side = (w * 0.29).clamp(300.0, 620.0);
        let mid = w - 2.0 * (side + gap);
        self.hand_of(p, l, 0, you, [x, y0, side, h]);
        self.hand_of(p, l, 1, them, [x + w - side, y0, side, h]);
        self.on_the_table(p, l, [you, them], [x + side + gap, y0, mid, h]);
    }

    /// Whom and what one of the two has.
    fn hand_of(&mut self, p: &mut P, l: &League, k: usize, c: u8, [x, y, w, h]: [f32; 4]) {
        p.rect(x, y, w, 58.0, PANEL, 1.0);
        p.rect(x, y, w, 4.0, color(c), 1.0);
        p.logo(c, x + 34.0, y + 31.0, 46.0);
        p.fit(Face::Big, 26.0, name(c), x + 66.0, y + 24.0, w * 0.5, BONE);
        p.t(Face::Mono, 10.0, if k == 0 { "YOUR TEAM" } else { "THEIR TEAM" }, x + 66.0, y + 46.0, DIM);
        if l.rules.money {
            p.right(Face::Bold, 14.0, &format!("{:.1}M", l.space(c)), x + w - 12.0, y + 22.0, BONE);
            p.right(Face::Mono, 10.0, "CAP SPACE", x + w - 12.0, y + 44.0, DIM);
        }
        let y = y + 64.0;
        let g = self.trades.group[k] as usize;
        let long = |p: &P, l: &[&str; 5]| l.iter().map(|t| p.wide(Face::Bold, 11.0, t)).sum::<f32>();
        let words = if long(p, &GROUPS) + 50.0 < w { GROUPS } else { ["ALL", "OFF", "DEF", "K / P", "PICKS"] };
        let air = (w - long(p, &words)) / GROUPS.len() as f32;
        let mut cx = x;
        for (i, t) in words.iter().enumerate() {
            let cw = p.wide(Face::Bold, 11.0, t) + air;
            let lit = p.place(Do::Barter(Barter::Group(k as u8, i as u8)), cx, y, cw - 2.0, 30.0);
            p.rect(cx, y, cw - 2.0, 30.0, if i == g { BONE } else if lit { LIT } else { ROW }, 1.0);
            p.center(Face::Bold, 11.0, t, cx + cw * 0.5 - 1.0, y + 15.0, if i == g || lit { INK } else { BONE });
            cx += cw;
        }
        // The columns.
        let y = y + 36.0;
        let at = [14.0, 60.0, w - 158.0, w - 118.0, w - 76.0, w - 24.0];
        let picks = g == 4;
        if !picks {
            for (i, t) in ["POS", "NAME", "OVR", "AGE", "PAY", "YRS"].into_iter().enumerate() {
                if i < 2 { p.t(Face::Mono, 10.0, t, x + at[i], y + 8.0, DIM); } else { p.center(Face::Mono, 10.0, t, x + at[i], y + 8.0, DIM) }
            }
        }
        let y = y + 18.0;
        let high = h - (64.0 + 36.0 + 18.0);
        let one = 36.0;
        let list: Vec<Thing> = if picks {
            l.picks_of(c).into_iter().map(Thing::Pick).collect()
        } else {
            let mut men: Vec<&Person> = l.men(c).filter(|q| match g { 1 => q.pos.attacks(), 2 => !q.pos.attacks() && !matches!(q.pos, Pos::Kicker | Pos::Punter), 3 => matches!(q.pos, Pos::Kicker | Pos::Punter), _ => true }).collect();
            men.sort_by_cached_key(|q| (std::cmp::Reverse(worth(l, q)), q.uid));
            men.iter().map(|q| Thing::Man(q.uid)).chain(if g == 0 { l.picks_of(c) } else { Vec::new() }.into_iter().map(Thing::Pick)).collect()
        };
        let shown = (high / one) as usize;
        let t = &mut self.trades;
        t.more[k] = list.len().saturating_sub(shown);
        t.from[k] = t.from[k].min(t.more[k]);
        t.at[k] = [x * p.k + self.aside, y * p.k, w * p.k, high * p.k];
        let first = t.from[k];
        for (i, th) in list.iter().skip(first).take(shown).enumerate() {
            let yy = y + i as f32 * one;
            let m = yy + (one - 4.0) * 0.5;
            let in_ = self.trades.gives[k].contains(th);
            let lit = p.place(Do::Barter(Barter::Put(k as u8, *th)), x, yy, w - 8.0, one - 4.0);
            p.rect(x, yy, w - 8.0, one - 4.0, if in_ { BONE } else if lit { LIT } else if i % 2 == 0 { PANEL } else { ROW }, 1.0);
            let (ink, dim) = if lit || in_ { (INK, INK) } else { (BONE, DIM) };
            match th {
                Thing::Man(u) => {
                    let q = l.p(*u);
                    p.t(Face::Bold, 12.0, q.pos.short(), x + at[0], m, dim);
                    p.fit(Face::Bold, 13.0, &q.name(), x + at[1], m, at[2] - at[1] - 26.0, ink);
                    p.center(Face::Big, 20.0, &worth(l, q).to_string(), x + at[2], m, ink);
                    p.center(Face::Mono, 12.0, &q.age.to_string(), x + at[3], m, dim);
                    p.center(Face::Mono, 12.0, &format!("{:.1}", q.deal.pay), x + at[4], m, dim);
                    p.center(Face::Mono, 12.0, &q.deal.years.to_string(), x + at[5], m, dim);
                }
                Thing::Pick(q) => {
                    p.t(Face::Bold, 12.0, "PICK", x + at[0], m, dim);
                    p.t(Face::Bold, 13.0, &format!("ROUND {}", q.round), x + at[1] + 8.0, m, ink);
                    p.t(Face::Mono, 12.0, &format!("SEASON {}", q.year), x + at[1] + 100.0, m, dim);
                    if q.from != c {
                        p.right(Face::Mono, 11.0, &format!("FROM {}", short(q.from)), x + w - 50.0, m, dim);
                        p.logo(q.from, x + w - 30.0, m, 26.0);
                    }
                }
            }
        }
        self.more_(p, list.len(), first, shown, x + w, y, high);
        if list.is_empty() {
            p.t(Face::Mono, 12.0, if picks { "NO PICKS LEFT TO TRADE." } else { "NOBODY." }, x, y + 16.0, DIM);
        }
    }

    /// What goes either way, what they think of it, and who the two are that were looked at.
    fn on_the_table(&mut self, p: &mut P, l: &League, two: [u8; 2], [x, y, w, h]: [f32; 4]) {
        let half = (w - 12.0) * 0.5;
        let one = 34.0;
        let box_ = 36.0 + MOST as f32 * one + 8.0;
        for (k, c) in two.into_iter().enumerate() {
            let bx = x + k as f32 * (half + 12.0);
            p.rect(bx, y, half, box_, PANEL, 1.0);
            p.rect(bx, y, half, 4.0, color(c), 1.0);
            p.t(Face::Bold, 13.0, if k == 0 { "YOU SEND" } else { "YOU GET" }, bx + 14.0, y + 21.0, BONE);
            let list = self.trades.gives[k].clone();
            for i in 0..MOST {
                let yy = y + 36.0 + i as f32 * one;
                let m = yy + (one - 4.0) * 0.5;
                let Some(t) = list.get(i) else {
                    p.frame(bx + 10.0, yy, half - 20.0, one - 4.0, 1.0, LINE);
                    if i == 0 && list.is_empty() {
                        p.fit(Face::Mono, 11.0, "CLICK A PLAYER OR PICK TO ADD IT", bx + 20.0, m, half - 36.0, DIM);
                    }
                    continue;
                };
                let lit = p.place(Do::Barter(Barter::Out(k as u8, *t)), bx + 10.0, yy, half - 20.0, one - 4.0);
                p.rect(bx + 10.0, yy, half - 20.0, one - 4.0, if lit { LIT } else { ROW }, 1.0);
                let (ink, dim) = if lit { (INK, INK) } else { (BONE, DIM) };
                let (a, b) = match t {
                    Thing::Man(u) => { let q = l.p(*u); (format!("{} {}", q.pos.short(), q.brief()), if lit { "REMOVE".into() } else { format!("{}  {:.1}M", worth(l, q), q.deal.pay) }) }
                    Thing::Pick(q) => (format!("{}{}", says(q), if q.from != c { format!(" ({})", short(q.from)) } else { String::new() }), if lit { "REMOVE".into() } else { format!("SEASON {}", q.year) }),
                };
                let n = p.right(Face::Mono, 11.0, &b, bx + half - 20.0, m, dim);
                p.fit(Face::Bold, 12.0, &a, bx + 20.0, m, half - 48.0 - n, ink);
            }
        }
        // What they think of it.
        let t = &self.trades;
        let (men, picks, gets, gets_picks) = (t.men(0), t.picks(0), t.men(1), t.picks(1));
        let (none, some) = (men.len() + picks.len() == 0 && gets.len() + gets_picks.len() == 0, men.len() + picks.len() > 0 && gets.len() + gets_picks.len() > 0);
        let much = if none { 0.0 } else if gets.len() + gets_picks.len() == 0 { 2.0 } else { l.likes(two[1], &gets, &men, &gets_picks, &picks) };
        let why = l.bars(two[0], &men, &gets).or_else(|| l.bars(two[1], &gets, &men)).filter(|_| some);
        let good = some && much >= 1.0 && why.is_none() && l.trades_on();
        let yy = y + box_ + 12.0;
        p.rect(x, yy, w, 92.0, PANEL, 1.0);
        p.t(Face::Mono, 11.0, &format!("INTEREST OF THE {}", name(two[1])), x + 14.0, yy + 18.0, DIM);
        let words = if none { "NO OFFER YET".to_string() } else if let Some(why) = &why { why.clone() } else if !some { "BOTH TEAMS HAVE TO GIVE SOMETHING".into() } else { ["NOT INTERESTED", "THEY WANT MORE", "CLOSE. A LITTLE MORE.", "THEY ACCEPT", "THEY LOVE IT. YOU MAY BE GIVING TOO MUCH."][if much < 0.55 { 0 } else if much < 0.85 { 1 } else if much < 1.0 { 2 } else if much < 1.45 { 3 } else { 4 }].into() };
        let n = p.wide(Face::Mono, 11.0, &format!("INTEREST OF THE {}", name(two[1]))) + 30.0;
        let long = p.wide(Face::Bold, 13.0, &words);
        p.right(Face::Bold, 13.0 * ((w - n - 20.0) / long).min(1.0), &words, x + w - 14.0, yy + 18.0, if why.is_some() { RED } else if good { LIT } else { BONE });
        // (The line is where they do it.)
        let (bx, bw) = (x + 14.0, w - 28.0);
        let line = 0.62;
        let u = if none { 0.0 } else { (much * line).clamp(0.02, 1.0) };
        p.rect(bx, yy + 36.0, bw, 14.0, INK, 1.0);
        p.rect(bx, yy + 36.0, bw * u, 14.0, if good { LIT } else { mix(RED, BONE, (much / 1.0).clamp(0.0, 1.0)) }, 1.0);
        p.rect(bx + bw * line - 1.0, yy + 32.0, 2.0, 22.0, BONE, 1.0);
        if l.rules.money {
            for (k, c) in two.into_iter().enumerate() {
                let (out, in_) = if k == 0 { (&men, &gets) } else { (&gets, &men) };
                let after = l.space(c) + out.iter().map(|u| l.p(*u).deal.pay).sum::<f32>() - in_.iter().map(|u| l.p(*u).deal.pay).sum::<f32>();
                let s = format!("{} CAP SPACE AFTER: {after:.1}M", short(c));
                if k == 0 { p.t(Face::Mono, 11.0, &s, bx, yy + 72.0, if after < 0.0 { RED } else { DIM }); } else { p.right(Face::Mono, 11.0, &s, bx + bw, yy + 72.0, if after < 0.0 { RED } else { DIM }); }
            }
        }
        let yy = yy + 104.0;
        let bw = (w - 24.0) / 4.0;
        p.button(Do::Barter(Barter::Proposes), "PROPOSE TRADE", x, yy, bw * 2.0, 50.0, some);
        p.button(Do::Barter(Barter::Evens), "ASK WHAT THEY WANT", x + bw * 2.0 + 12.0, yy, bw * 1.25, 50.0, false);
        p.button(Do::Barter(Barter::Clear), "CLEAR", x + bw * 3.25 + 24.0, yy, bw * 0.75, 50.0, false);
        // Who they are.
        let yy = yy + 66.0;
        let high = y + h - yy;
        for (k, c) in two.into_iter().enumerate() {
            let bx = x + k as f32 * (half + 12.0);
            match self.trades.seen[k].or(self.trades.gives[k].last().copied()) {
                Some(Thing::Man(u)) => self.introduces(p, l, u, [bx, yy, half, high]),
                Some(Thing::Pick(q)) => pick_card(p, l, &q, [bx, yy, half, high]),
                None => {
                    p.frame(bx, yy, half, high, 1.0, LINE);
                    p.logo(c, bx + half * 0.5, yy + high * 0.42, (high * 0.34).min(110.0));
                    p.para(Face::Mono, 11.0, if k == 0 { "POINT AT ONE OF YOUR PLAYERS TO SEE WHO THEY ARE" } else { "POINT AT ONE OF THEIR PLAYERS TO SEE WHO THEY ARE" }, bx + 20.0, yy + high * 0.42 + (high * 0.17).min(55.0) + 24.0, half - 40.0, 3, DIM);
                }
            }
        }
    }

    /// Somebody before they are traded: their face, what they can do, and what they cost.
    fn introduces(&mut self, p: &mut P, l: &League, u: Uid, [x, y, w, h]: [f32; 4]) {
        let q = l.p(u);
        let c = q.club.unwrap_or(0);
        p.rect(x, y, w, h, PANEL, 1.0);
        p.rect(x, y, w, 4.0, color(c), 1.0);
        p.rect(x, y + 4.0, w, 2.0, second(c), 1.0);
        let pw = (w * 0.36).min((h - 130.0) * 0.9).clamp(90.0, 210.0);
        let ph = (pw * 1.12).min(h * 0.46);
        self.face(p, l, u, crate::pilot::GOOD, [x + 12.0, y + 16.0, pw, ph]);
        let (tx, tw) = (x + pw + 26.0, w - pw - 38.0);
        p.fit(Face::Wide, 17.0, &q.name(), tx, y + 30.0, tw, BONE);
        p.fit(Face::Mono, 11.0, &format!("{} #{} / AGE {}", q.pos.name(), q.number, q.age), tx, y + 54.0, tw, DIM);
        let o = worth(l, q);
        p.t(Face::Big, 46.0, &o.to_string(), tx, y + 92.0, LIT);
        p.t(Face::Mono, 10.0, "OVERALL", tx + 62.0, y + 82.0, DIM);
        p.fit(Face::Bold, 12.0, q.kind(), tx + 62.0, y + 100.0, tw - 62.0, BONE);
        let facts = [("GROWTH", GROWTH[q.growth as usize % 4].to_string()), ("DEAL", format!("{:.1}M / {} YR", q.deal.pay, q.deal.years)), ("HEALTH", if q.can_play() { "HEALTHY".into() } else { "INJURED".into() })];
        let mut yy = y + 128.0;
        for (word, v) in facts {
            p.t(Face::Mono, 10.0, word, tx, yy, DIM);
            p.right(Face::Bold, 11.0, &v, x + w - 14.0, yy, if v == "INJURED" { RED } else { BONE });
            yy += 18.0;
        }
        // What counts where they play.
        let mut yy = (y + 16.0 + ph).max(yy - 8.0) + 20.0;
        let foot = y + h - 52.0;
        let eyes = l.eyes(q);
        for (k, _) in q.pos.weights().iter().take(8) {
            if yy + 10.0 > foot {
                break;
            }
            let v = q.seen(*k, eyes);
            p.fit(Face::Mono, 11.0, traits::NAMES[*k], x + 14.0, yy, w * 0.36, DIM);
            p.bar(x + w * 0.40, yy - 4.0, w * 0.28, 8.0, ((v - 40.0) / 59.0).clamp(0.02, 1.0), BONE);
            p.right(Face::Bold, 11.0, TIERS[tier(v)], x + w - 14.0, yy, BONE);
            yy += 22.0;
        }
        p.button(Do::Open(Page::Person(u)), "OPEN PLAYER PAGE", x + 12.0, y + h - 44.0, w - 24.0, 34.0, false);
    }

    /// Every pick of a club: whose it was, and those it has given away.
    fn all_picks(&mut self, p: &mut P, l: &League, [x, y, w, h]: [f32; 4]) {
        let own = (self.side.get(&TRADES).copied().unwrap_or(l.you.unwrap_or(0) + 1).max(1) - 1).min(l.clubs.len() as u8 - 1);
        let n = l.clubs.len();
        let per = if n > 16 { n.div_ceil(2) } else { n };
        let high = if n > 16 { 40.0 } else { 54.0 };
        let one = ((w + 6.0) / per as f32 - 6.0).min(170.0);
        for c in 0..n as u8 {
            let (cx, cy) = (x + (c as usize % per) as f32 * (one + 6.0), y + (c as usize / per) as f32 * (high + 6.0));
            let lit = p.place(Do::Side(c + 1), cx, cy, one, high);
            p.rect(cx, cy, one, high, if c == own { BONE } else if lit { LIT } else { PANEL }, 1.0);
            let small = one < 96.0;
            p.logo(c, if small { cx + one * 0.5 } else { cx + 30.0 }, cy + high * 0.5, high * 0.74);
            if !small {
                p.fit(Face::Bold, 12.0, if one < 130.0 { short(c) } else { name(c) }, cx + 56.0, cy + high * 0.5, one - 60.0, if c == own || lit { INK } else { BONE });
            }
        }
        let y0 = y + n.div_ceil(per) as f32 * (high + 6.0) + 14.0;
        p.t(Face::Big, 30.0, &if l.you == Some(own) { "YOUR DRAFT PICKS".to_string() } else { format!("DRAFT PICKS OF THE {}", name(own)) }, x, y0 + 16.0, BONE);
        let mut years: Vec<u32> = l.picks.iter().map(|q| q.year).filter(|y| *y > l.year || l.week < DRAFT).collect();
        years.sort_unstable();
        years.dedup();
        let (y1, h1) = (y0 + 46.0, h - (y0 - y) - 46.0);
        let cw = ((w + 14.0) / years.len().max(1) as f32 - 14.0).min(560.0);
        for (i, year) in years.iter().enumerate() {
            let cx = x + i as f32 * (cw + 14.0);
            p.rect(cx, y1, cw, h1, PANEL, 1.0);
            p.t(Face::Wide, 16.0, &format!("SEASON {year} DRAFT"), cx + 18.0, y1 + 26.0, BONE);
            let mut all: Vec<&Pick> = l.picks.iter().filter(|q| q.year == *year && (q.owner == own || q.from == own)).collect();
            all.sort_by_key(|q| (q.owner != own, q.round, q.from != own, q.from));
            let row = ((h1 - 56.0) / all.len().max(1) as f32).min(58.0);
            for (j, q) in all.iter().enumerate() {
                let yy = y1 + 48.0 + j as f32 * row;
                let (m, gone) = (yy + (row - 6.0) * 0.5, q.owner != own);
                p.rect(cx + 10.0, yy, cw - 20.0, row - 6.0, if gone { INK } else { ROW }, 1.0);
                p.rect(cx + 10.0, yy, 4.0, row - 6.0, if gone { LINE } else { color(q.from) }, 1.0);
                p.t(Face::Big, 24.0f32.min(row * 0.5), &format!("ROUND {}", q.round), cx + 28.0, m, if gone { DIM } else { BONE });
                if gone {
                    p.right(Face::Mono, 11.0, &format!("TRADED TO {}", short(q.owner)), cx + cw - 62.0, m, DIM);
                    p.logo(q.owner, cx + cw - 38.0, m, (row - 12.0).min(34.0));
                } else {
                    p.right(Face::Mono, 11.0, if q.from == own { "OWN PICK" } else { "FROM A TRADE" }, cx + cw - 62.0, m, DIM);
                    p.logo(q.from, cx + cw - 38.0, m, (row - 12.0).min(34.0));
                }
            }
        }
        if years.is_empty() {
            p.t(Face::Mono, 13.0, "NO PICKS YET. THEY COME WITH THE FIRST SEASON.", x, y1 + 12.0, DIM);
        }
    }

    /// What has been traded, the last one first.
    fn made(&mut self, p: &mut P, l: &League, [x, y, w, h]: [f32; 4]) {
        let list: Vec<_> = l.wire.iter().rev().filter(|t| t.kind == Kind::Trade).collect();
        let one = 52.0;
        let shown = (h / one) as usize;
        let first = self.from(list.len(), shown);
        for (i, t) in list.iter().skip(first).take(shown).enumerate() {
            let yy = y + i as f32 * one;
            let lit = p.row(if t.uid != 0 { Do::Open(Page::Person(t.uid)) } else { Do::Open(Page::Team(t.club.unwrap_or(0))) }, x, yy, w - 12.0, one - 4.0, i % 2 == 0);
            if let Some(c) = t.club {
                p.logo(c, x + 30.0, yy + 24.0, 36.0);
            }
            p.fit(Face::Mono, 13.0, &t.text, x + 62.0, yy + 24.0, w - 220.0, if lit { INK } else { BONE });
            p.right(Face::Mono, 11.0, &format!("SEASON {} WEEK {}", t.year, t.week), x + w - 24.0, yy + 24.0, if lit { INK } else { DIM });
        }
        self.more_(p, list.len(), first, shown, x + w, y, h);
        if list.is_empty() {
            p.t(Face::Mono, 13.0, "NO TRADES YET.", x, y + 20.0, DIM);
        }
    }
}

fn pick_card(p: &mut P, l: &League, q: &Pick, [x, y, w, h]: [f32; 4]) {
    p.rect(x, y, w, h, PANEL, 1.0);
    p.rect(x, y, w, 4.0, color(q.from), 1.0);
    p.logo(q.from, x + w - 66.0, y + 66.0, 92.0);
    p.t(Face::Big, 44.0, &format!("ROUND {}", q.round), x + 18.0, y + 44.0, BONE);
    p.t(Face::Mono, 12.0, &format!("DRAFT OF SEASON {}", q.year), x + 18.0, y + 82.0, DIM);
    p.fit(Face::Mono, 12.0, &format!("FIRST OWNED BY {} {}", CLUBS[q.from as usize].town, name(q.from)).to_uppercase(), x + 18.0, y + 104.0, w - 130.0, DIM);
    // (The worse that club is, the earlier it is.)
    let mut by: Vec<(u8, f32)> = (0..l.clubs.len() as u8).map(|c| (c, l.record(c).rate())).collect();
    by.sort_by(|a, b| a.1.total_cmp(&b.1).then(a.0.cmp(&b.0)));
    let at = by.iter().position(|b| b.0 == q.from).unwrap_or(0) + 1;
    let n = by.len();
    let t = if q.year == l.year && l.week > 1 { format!("WITH THE STANDINGS AS THEY ARE NOW, IT WOULD BE PICK {at} OF {n} IN ITS ROUND.") } else { "WHERE IN THE ROUND IT IS DEPENDS ON HOW THAT TEAM PLAYS.".into() };
    p.para(Face::Mono, 12.0, &t, x + 18.0, y + 140.0, w - 36.0, 4, BONE);
    p.t(Face::Mono, 11.0, "TRADE VALUE", x + 18.0, y + h - 44.0, DIM);
    p.bar(x + 18.0, y + h - 30.0, w - 36.0, 10.0, (l.pick_worth(q) / 9.0).clamp(0.04, 1.0), BONE);
}

fn shut(l: &League) -> &'static str {
    if l.founding.is_some() {
        "TRADES OPEN WHEN THE FIRST SEASON STARTS"
    } else if l.week == CAMP {
        "NO TRADES DURING TRAINING CAMP"
    } else if l.week <= FINAL {
        "THE TRADE DEADLINE HAS PASSED. TRADES OPEN AGAIN AFTER THE SEASON."
    } else {
        "NO TRADES WHILE THE DRAFT IS ON"
    }
}
