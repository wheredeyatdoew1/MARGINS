//! The pages of franchise mode but for a person's own ([`super::person`]).

use super::{AGENCY, CLASS, Do, FRANCHISES, HISTORY, HOME, Office, PACES, PICTURE, Page, TRADES, chart};
use crate::kit::{BONE, C, DIM, Face, INK, LIT, LINE, PANEL, RED, ROW, mix, on};
use crate::pen::Pen;
use margins::league::fixture::Dressed;
use margins::league::people::{self, Line, Person, Pos, rating};
use margins::league::press::{Story, Tone};
use margins::league::record::{Kick, quarters, spot};
use margins::league::staff::{DEVELOPS, GROUPS, JUDGE, MANAGER, ROLES, SPINE, bond, dials};
use margins::league::{CALLS, CAMP, DAYS, DRAFT, DRESSED, FINAL, FREE, Game, HALVES, Kind, League, Row, SHEET, week_name};
use margins::stage::CLUBS;
use margins::traits;
use margins::wear;

pub type P<'a> = Pen<'a, Do>;

/// Where a page begins below its name.
pub const TOP: f32 = 104.0;
pub const EDGE: f32 = 28.0;

pub fn color(c: u8) -> C {
    margins::brand::hues(c as usize)[0]
}
/// The other one of its two.
pub fn second(c: u8) -> C {
    margins::brand::hues(c as usize)[1]
}
pub fn short(c: u8) -> &'static str {
    &CLUBS[c as usize % CLUBS.len()].short
}
pub fn name(c: u8) -> &'static str {
    &CLUBS[c as usize % CLUBS.len()].name
}

/// What a club can still spend.
fn room(l: &League, c: u8) -> String {
    if l.rules.money { format!("{:.1}M CAP SPACE", l.space(c)) } else { "NO CAP".into() }
}

/// How good somebody looks from outside, as one number: what scouts say, not what is.
pub fn worth(l: &League, p: &Person) -> u32 {
    p.seen_overall(l.eyes(p)).round() as u32
}

/// And at a place that may not be theirs.
fn place_worth(l: &League, p: &Person, pos: Pos) -> u32 {
    p.seen_at(pos, l.eyes(p)).round() as u32
}

pub fn tint(x: f32) -> C {
    if x < 70.0 { mix(RED, BONE, (x - 56.0) / 14.0) } else { mix(BONE, LIT, (x - 70.0) / 18.0) }
}

fn day_of(g: &Game) -> &'static str {
    &DAYS[g.day as usize % 7][..3]
}

impl Office {
    pub(super) fn whole(&mut self, p: &mut P, l: Option<&League>, keys: bool) {
        if !self.staged() {
            p.rect(0.0, 0.0, p.w, p.h, INK, 1.0);
            // (Fine marks all over it.)
            for x in 0..(p.w / 240.0) as i32 + 1 {
                for y in 1..5 {
                    p.plus(120.0 + x as f32 * 240.0, y as f32 * 220.0);
                }
            }
        }
        if self.at == Page::Found {
            return self.found(p, keys);
        }
        let Some(l) = l.filter(|_| self.at != Page::Start) else {
            self.start(p, keys);
            return;
        };
        match self.at {
            Page::Person(u) => {
                self.person(p, l, u, keys);
                return self.small_window(p, l);
            }
            Page::Kit(c) => {
                self.uniform(p, l, c, keys);
                return self.small_window(p, l);
            }
            Page::Coach(c, k) => {
                self.coach(p, l, c, k, keys);
                return self.small_window(p, l);
            }
            Page::Hirings => return self.hirings(p, l, keys),
            Page::Again(g, k) => return self.again_page(p, l, g, k, keys),
            Page::Night => return self.night_page(p, l, keys),
            _ if self.quick.is_some() => return self.quickly(p, l, keys),
            _ if self.behind() => return self.catches_up(p, l),
            Page::Before(id) => return self.before_it(p, l, id, keys),
            HOME => self.home(p, l),
            _ => self.beside(p, |o, p| {
                o.header(p, l);
                match o.at {
                    Page::Tab(1) => o.rooms(p, l),
                    Page::Tab(2) => o.schedule(p, l),
                    Page::Tab(3) => o.standings(p, l),
                    Page::Tab(4) => o.whole_league(p, l),
                    Page::Tab(5) => o.history(p, l),
                    Page::Tab(6) => o.rosters(p, l),
                    Page::Tab(7) => o.teams(p, l),
                    Page::Tab(8) => o.staffs(p, l),
                    Page::Tab(9) => o.draft(p, l),
                    Page::Tab(10) => o.people(p, l),
                    TRADES => o.trading(p, l),
                    PICTURE => o.chances(p, l),
                    Page::Tab(_) => o.media(p, l),
                    Page::Game(id) => o.game(p, l, id),
                    Page::Team(c) => o.team(p, l, c),
                    Page::About(c) => o.about(p, l, c),
                    Page::Maker(c) => o.maker(p, l, c),
                    _ => {}
                }
            }),
        }
        self.list_of_pages(p, l);
        self.foot(p, keys, &[]);
        self.small_window(p, l);
        self.question(p, l);
    }

    /// The bar along the lower edge.
    pub(super) fn foot(&self, p: &mut P, keys: bool, more: &[(&str, &str)]) {
        let (y, h) = (p.h - 52.0, 52.0);
        p.rect(0.0, y, p.w, h, PANEL, 1.0);
        p.rule(0.0, y, p.w);
        let list: Vec<(&str, &str)> = if keys { [("WASD", "MOVE"), ("SPACE", "CHOOSE"), ("Q", ""), ("E", "TABS"), ("ESC", "BACK")].into_iter().chain(more.iter().copied()).collect() } else { [("LS", "MOVE"), ("A", "CHOOSE"), ("LB", ""), ("RB", "TABS"), ("B", "BACK")].into_iter().chain(more.iter().copied()).collect() };
        let mut x = EDGE;
        for (key, does) in list {
            let k = p.k;
            x += crate::kit::does(p.out, key, does, x * k, (y + h * 0.5) * k, 28.0 * k, 1.0) / k + if does.is_empty() { -4.0 } else { 26.0 };
        }
    }

    /// The card before somebody (or something) that is still being put together: whose it is, what of it is there.
    #[allow(clippy::too_many_arguments)]
    pub(super) fn card(&self, p: &mut P, club: u8, who: &str, what: &str, parts: &[&str], done: f32, t: f32) {
        // (Gone, it opens like a shutter: bars that draw back one after the other.)
        let gone = ((t - super::bay::LEAST) / super::bay::GOES).clamp(0.0, 1.0);
        if gone > 0.0 {
            let n = 24;
            for i in 0..n {
                let h = p.h / n as f32;
                let u = 1.0 - ((gone * 1.6 - 0.6 * ((i * 7) % n) as f32 / n as f32) * 1.2).clamp(0.0, 1.0);
                p.rect(p.w * (1.0 - u), i as f32 * h, p.w * u, h + 1.0, INK, 1.0);
            }
            return;
        }
        // (Nothing below it can be pressed.)
        p.places.clear();
        p.rect(0.0, 0.0, p.w, p.h, INK, 1.0);
        for x in 0..(p.w / 240.0) as i32 + 1 {
            for y in 1..5 {
                p.plus(120.0 + x as f32 * 240.0, y as f32 * 220.0);
            }
        }
        let (w, h) = (860.0f32.min(p.w - 80.0), 300.0);
        let (x, y) = ((p.w - w) * 0.5, (p.h - h) * 0.5 - 20.0);
        let c = color(club);
        p.rect(x, y, w, h, PANEL, 1.0);
        p.rect(x, y, 236.0, h, c, 1.0);
        p.logo(club, x + 118.0, y + h * 0.5, 180.0);
        let (tx, tw) = (x + 268.0, w - 268.0 - 32.0);
        p.t(Face::Bold, 13.0, what, tx, y + 42.0, DIM);
        p.fit(Face::Big, 56.0, who, tx, y + 94.0, tw, BONE);
        p.cells(tx, y + 146.0, tw, 20.0, 40, done, LIT);
        p.right(Face::Big, 26.0, &format!("{:.0}%", done.min(1.0) * 100.0), tx + tw, y + 200.0, LIT);
        let one = (tw - 90.0) / parts.len() as f32;
        for (i, word) in parts.iter().enumerate() {
            let there = done + 0.02 > 0.06 + 0.94 * (i + 1) as f32 / parts.len() as f32;
            p.rect(tx + i as f32 * one, y + 194.0, 12.0, 12.0, if there { LIT } else { LINE }, 1.0);
            p.fit(Face::Mono, 11.0, word, tx + i as f32 * one + 20.0, y + 200.0, one - 26.0, if there { BONE } else { DIM });
        }
        p.t(Face::Mono, 11.0, "MARGINS / GARAGE", tx, y + h - 34.0, DIM);
    }

    fn clock_row(&mut self, p: &mut P, l: &League, x: f32, y: f32, w: f32) {
        let next = if l.you.is_some() { "TO YOUR NEXT GAME" } else { "TO THE NEXT GAMES" };
        let run = if self.runs { "STOP" } else { "RUN AUTOMATICALLY" };
        let list = [(Do::Day, "NEXT DAY"), (Do::Week, "NEXT WEEK"), (Do::ToGame, next), (Do::Run, run)];
        let pace = 200.0;
        let one = (w - pace - 40.0) / 4.0;
        for (i, (d, word)) in list.into_iter().enumerate() {
            p.button(d, word, x + i as f32 * (one + 10.0), y, one, 44.0, d == Do::Run && self.runs);
        }
        // How fast.
        let px = x + w - pace;
        let each = pace / PACES.len() as f32;
        for (i, _) in PACES.iter().enumerate() {
            let d = Do::Pace(i as u8);
            let lit = p.place(d, px + i as f32 * each, y, each - 4.0, 44.0);
            let own = i <= self.pace as usize;
            p.rect(px + i as f32 * each, y + 26.0 - 5.0 * i as f32, each - 4.0, 18.0 + 5.0 * i as f32, if lit { LIT } else if own { BONE } else { ROW }, 1.0);
        }
        p.t(Face::Mono, 10.0, PACES[self.pace as usize % 4].0, px, y + 8.0, DIM);
    }

    /// Who is still in it: a club each, with how it stands and whom it plays next.
    #[allow(clippy::too_many_arguments)]
    pub(super) fn hunt(&mut self, p: &mut P, l: &League, h: usize, x: f32, y: f32, w: f32, high: f32) {
        let (what, rows, first) = self.part_of(l, h);
        p.head(&what, x, y + 10.0, w);
        let cut = l.rules.cut();
        let gap = if rows.len() > 6 { 5.0 } else { 10.0 };
        let one = ((high - 34.0) / rows.len() as f32 - gap).min(210.0);
        for (i, r) in rows.iter().enumerate() {
            let y = y + 34.0 + i as f32 * (one + gap);
            let d = Do::Open(Page::Team(r.club));
            let lit = p.place(d, x, y, w, one);
            p.rect(x, y, w, one, if lit { LIT } else { PANEL }, 1.0);
            p.rect(x, y, 8.0, one, color(r.club), 1.0);
            let (ink, dim) = if lit { (INK, INK) } else { (BONE, DIM) };
            // (What that is worth just now.)
            let (word, c) = match self.known.fates[r.club as usize] {
                _ if l.week > l.rules.weeks() && l.week <= FINAL => if self.known.seeds.iter().flatten().any(|c| *c == r.club) && !l.games.iter().any(|g| g.week > l.rules.weeks() && g.has(r.club) && g.winner().is_some_and(|w| w != r.club)) { ("STILL PLAYING", LIT) } else { ("OUT", DIM) },
                _ if l.week > FINAL => (if l.past.last().is_some_and(|y| y.champion == r.club) { "CHAMPIONS" } else { "SEASON OVER" }, DIM),
                Some(true) => ("CLINCHED", LIT),
                Some(false) => ("OUT", DIM),
                None if first + i < cut && r.won + r.lost + r.tied > 0 => ("CURRENTLY IN THE PLAYOFFS", BONE),
                None => ("IN THE HUNT", BONE),
            };
            if one < 110.0 {
                // (Many of them: a line each.)
                let m = y + one * 0.5;
                p.logo(r.club, x + 36.0, m, (one * 0.84).min(64.0));
                // (In a word: there is no room for more beside a name.)
                let word = match word { "CURRENTLY IN THE PLAYOFFS" => "IN", "IN THE HUNT" => "", "SEASON OVER" => "", "CHAMPIONS" => "WON", w => w };
                let state = p.wide(Face::Bold, 11.0, "STILL PLAYING");
                let tight = one < 60.0;
                p.fit(Face::Wide, 14.0, name(r.club), x + 70.0, if tight { m } else { m - 12.0 }, w - state - 160.0, ink);
                if !tight {
                    let next = l.next_of(r.club).map_or(String::new(), |g| format!("{} {} {}", day_of(g), if g.home == r.club { "VS" } else { "AT" }, short(g.foe(r.club))));
                    p.fit(Face::Mono, 11.0, &next, x + 70.0, m + 14.0, w - state - 160.0, dim);
                }
                p.right(Face::Bold, 11.0, word, x + w - 14.0, m, if lit { INK } else { c });
                p.right(Face::Big, 20.0, &r.text(), x + w - state - 28.0, m, ink);
                continue;
            }
            let size = (one * 0.46).min(76.0);
            p.logo(r.club, x + 24.0 + size * 0.5, y + 16.0 + size * 0.5, size);
            let tx = x + 40.0 + size;
            p.fit(Face::Wide, 15.0, name(r.club), tx, y + 30.0, w - size - 60.0, ink);
            p.t(Face::Big, 26.0, &r.text(), tx, y + 62.0, ink);
            if r.streak.abs() > 1 {
                p.right(Face::Bold, 11.0, &format!("{}{}", if r.streak > 0 { "W" } else { "L" }, r.streak.abs()), x + w - 16.0, y + 62.0, dim);
            }
            if one > 130.0 {
                let yy = y + one - 44.0;
                p.t(Face::Bold, 11.0, word, x + 24.0, yy, if lit { INK } else { c });
                let next = l.next_of(r.club).map_or(String::new(), |g| format!("{} {} {}", day_of(g), if g.home == r.club { "VS" } else { "AT" }, name(g.foe(r.club))));
                p.fit(Face::Mono, 11.0, &next, x + 24.0, yy + 22.0, w - 40.0, dim);
            }
        }
    }

    /// A part of the table, for one side of a page: a half of the league, or one half of the only table there is. What it
    /// is, who is in it, and how many are ahead of them.
    /// (Those who would play on come first, in their order.)
    pub(super) fn part_of(&self, l: &League, h: usize) -> (String, Vec<Row>, usize) {
        let sorted = |half: usize| -> Vec<Row> {
            let seeds = &self.known.seeds[half];
            let mut t: Vec<Row> = self.known.table.iter().filter(|r| l.half(r.club) == half).copied().collect();
            t.sort_by_key(|r| seeds.iter().position(|c| *c == r.club).unwrap_or(99));
            t
        };
        if l.rules.halves == 1 {
            let t = sorted(0);
            let n = t.len().div_ceil(2);
            return (["STANDINGS", "STANDINGS, CONTINUED"][h.min(1)].into(), t.into_iter().skip(h * n).take(n).collect(), h * n);
        }
        (l.called(h, None), sorted(h), 0)
    }

    /// The weeks without games.
    pub(super) fn quiet(&mut self, p: &mut P, l: &League, x: f32, y: f32, w: f32, h: f32) {
        p.panel(x, y, w, h);
        p.rect(x, y, 10.0, h, LIT, 1.0);
        p.t(Face::Big, 58.0, &week_name(l.week), x + 40.0, y + 62.0, BONE);
        let (text, button): (&str, Option<(Do, &str)>) = match l.week {
            FREE => ("Free agency lasts one week. Players without a contract choose between the offers they get, the best players first. Their old team has a small advantage.", Some((Do::Open(AGENCY), "SEE FREE AGENTS"))),
            DRAFT => ("Draft day. The team with the worst record picks first. Watch every pick or simulate it.", Some((Do::Open(CLASS), "OPEN THE DRAFT ROOM"))),
            CAMP => ("Training camp. Teams cut their rosters to the limit and fill open spots with free agents. The season starts next.", Some((Do::Open(FRANCHISES), "SEE ALL TEAMS"))),
            _ => ("The season is over. Contracts run down by a year, teams review their coaches, some players retire, and the owners vote on the salary cap.", Some((Do::Open(HISTORY), "SEASON HISTORY"))),
        };
        if l.week == DRAFT && l.draft_goes_on() {
            return self.night_of(p, l, x, y, w, h);
        }
        p.para(Face::Mono, 14.0, text, x + 40.0, y + 122.0, w * 0.62, 5, DIM);
        if let Some((d, word)) = button {
            p.button(d, word, x + 40.0, y + h - 62.0, 300.0, 44.0, true);
        }
        if let Some(y_) = l.past.last() {
            p.logo(y_.champion, x + w - 150.0, y + h * 0.44, 190.0);
            p.center(Face::Bold, 11.0, &format!("CHAMPIONS OF SEASON {}", y_.year), x + w - 150.0, y + h - 32.0, BONE);
        }
    }

    /// The draft is on: watch it, or have it over with.
    fn night_of(&mut self, p: &mut P, l: &League, x: f32, y: f32, w: f32, h: f32) {
        let n = l.candidates().count();
        p.para(Face::Mono, 14.0, &format!("{n} prospects are in this draft. The team with the worst record picks first."), x + 40.0, y + 122.0, w * 0.60, 5, DIM);
        let list = [(Do::Open(CLASS), "OPEN THE DRAFT ROOM"), (Do::See, "FULL SCREEN"), (Do::All, "SIM THE DRAFT")];
        let one = ((w - 90.0) / 3.0).min(330.0);
        for (i, (d, word)) in list.into_iter().enumerate() {
            p.button(d, word, x + 40.0 + i as f32 * (one + 12.0), y + h - 82.0, one, 58.0, i == 0);
        }
        if let Some(k) = l.on_the_clock() {
            p.logo(k.owner, x + w - 150.0, y + 104.0, 150.0);
            p.center(Face::Bold, 11.0, &format!("{} ON THE CLOCK", short(k.owner)), x + w - 150.0, y + 198.0, BONE);
        }
    }

    /// Articles, or what is posted.
    #[allow(clippy::too_many_arguments)]
    fn stories(&mut self, p: &mut P, loud: bool, x: f32, y: f32, w: f32, h: f32) {
        let list = std::mem::take(if loud { &mut self.known.loud } else { &mut self.known.news });
        let one = if loud { 74.0 } else { 98.0 };
        let shown = (h / one) as usize;
        let first = self.from(list.len(), shown.max(1));
        let mut at = y;
        for (i, s) in list.iter().enumerate().skip(first) {
            let open = self.story == Some(i as u16);
            let lines = if open { crate::kit::wrap(Face::Mono.at(12.0 * p.k), &s.body, (w - 48.0) * p.k).len() as f32 } else { 0.0 };
            let one = if open { 74.0 + lines * 21.0 } else { one };
            if at + one > y + h + 4.0 {
                break;
            }
            self.story_(p, s, i, x, at, w, one - 6.0, open);
            at += one;
        }
        if list.is_empty() {
            p.para(Face::Mono, 12.0, "NO GAMES AND NO ARTICLES TODAY. SEE TRANSACTIONS FOR TEAM NEWS.", x, y + 20.0, w, 3, DIM);
        }
        self.more_(p, list.len(), first, shown, x + w, y, h);
        *(if loud { &mut self.known.loud } else { &mut self.known.news }) = list;
    }

    #[allow(clippy::too_many_arguments)]
    fn story_(&self, p: &mut P, s: &Story, i: usize, x: f32, y: f32, w: f32, h: f32, open: bool) {
        let lit = p.place(Do::Story(i as u16), x, y, w - 12.0, h);
        p.rect(x, y, w - 12.0, h, if lit { ROW } else { PANEL }, 1.0);
        let mark = match s.tone { Tone::Analytical => BONE, Tone::Scornful => RED, Tone::Viral => LIT };
        p.rect(x, y, 5.0, h, if lit { LIT } else { mark }, 1.0);
        let n = p.t(Face::Bold, 11.0, s.outlet, x + 20.0, y + 18.0, if s.tone == Tone::Viral { LIT } else { BONE });
        p.t(Face::Mono, 10.0, s.beat, x + 32.0 + n, y + 18.0, DIM);
        if s.tone == Tone::Viral {
            p.para(Face::Mono, 13.0, &s.body, x + 20.0, y + 42.0, w - 48.0, if open { 9 } else { 1 }, BONE);
        } else {
            p.fit(Face::Bold, 15.0, &s.head, x + 20.0, y + 44.0, w - 48.0, BONE);
            p.para(Face::Mono, 12.0, &s.body, x + 20.0, y + 70.0, w - 48.0, if open { 12 } else { 1 }, DIM);
        }
    }

    /// How far a list goes on: a rail at its right.
    #[allow(clippy::too_many_arguments)]
    pub(super) fn more_(&self, p: &mut P, n: usize, first: usize, shown: usize, x: f32, y: f32, h: f32) {
        if n > shown && n > 0 {
            p.rect(x - 4.0, y, 4.0, h, ROW, 1.0);
            let u = shown as f32 / n as f32;
            p.rect(x - 4.0, y + h * (1.0 - u) * first as f32 / (n - shown) as f32, 4.0, h * u, BONE, 1.0);
        }
    }

    fn wire(&mut self, p: &mut P, l: &League, x: f32, y: f32, w: f32, h: f32) {
        let list: Vec<_> = l.wire.iter().rev().filter(|w| !matches!(w.kind, Kind::Result | Kind::Honor | Kind::Hurt | Kind::Back)).collect();
        let one = 44.0;
        let shown = (h / one) as usize;
        let first = self.from(list.len(), shown);
        for (i, t) in list.iter().skip(first).take(shown).enumerate() {
            let y = y + i as f32 * one;
            let d = if t.uid != 0 { Do::Open(Page::Person(t.uid)) } else { Do::Open(Page::Team(t.club.unwrap_or(0))) };
            let lit = p.row(d, x, y, w - 12.0, one - 4.0, i % 2 == 0);
            let (ink, dim) = if lit { (INK, INK) } else { (BONE, DIM) };
            if let Some(c) = t.club {
                p.rect(x, y, 5.0, one - 4.0, color(c), 1.0);
            }
            p.t(Face::Bold, 10.0, t.kind.name(), x + 18.0, y + 20.0, dim);
            p.fit(Face::Mono, 12.0, &t.text, x + 116.0, y + 20.0, w - 220.0, ink);
            p.right(Face::Mono, 10.0, &format!("S{} W{}", t.year, t.week), x + w - 22.0, y + 20.0, dim);
        }
        self.more_(p, list.len(), first, shown, x + w, y, h);
    }

    /// Those two of the last week, with their pilots.
    fn best(&mut self, p: &mut P, l: &League, x: f32, y: f32, w: f32, h: f32) {
        let Some((_, week, who)) = l.weekly.last().filter(|x| x.0 == l.year).copied() else {
            p.para(Face::Mono, 12.0, "NOBODY YET. THE FIRST WEEK ISN'T OVER.", x, y + 20.0, w, 3, DIM);
            return;
        };
        let one = (h - 12.0) * 0.5;
        for (i, u) in who.into_iter().enumerate().filter(|x| x.1 != 0) {
            let q = l.p(u);
            let y = y + i as f32 * (one + 12.0);
            let lit = p.place(Do::Open(Page::Person(u)), x, y, w, one);
            p.rect(x, y, w, one, if lit { ROW } else { PANEL }, 1.0);
            let c = q.club.unwrap_or(0);
            p.rect(x, y, w, 4.0, color(c), 1.0);
            let pw = (one - 24.0).min(w * 0.36);
            self.face(p, l, u, crate::pilot::GOOD, [x + 12.0, y + 14.0, pw, one - 26.0]);
            let tx = x + pw + 30.0;
            p.t(Face::Mono, 10.0, &(if l.rules.halves == 1 { week_name(week) } else { format!("{} / {}", HALVES[i], week_name(week)) }), tx, y + 24.0, DIM);
            p.fit(Face::Wide, 16.0, &q.brief(), tx, y + 50.0, w - pw - 46.0, if lit { LIT } else { BONE });
            p.t(Face::Bold, 11.0, &format!("{} / {} #{}", q.pos.short(), short(c), q.number), tx, y + 74.0, DIM);
            if let Some(day) = q.days.iter().rev().find(|d| d.year == l.year && d.week == week) {
                p.para(Face::Mono, 12.0, &margins::league::press::did(&day.line).to_uppercase(), tx, y + 100.0, w - pw - 46.0, 3, BONE);
            }
        }
    }

    /// A portrait of somebody: the window hangs the living pilot there.
    #[allow(clippy::too_many_arguments)]
    pub(super) fn face(&mut self, p: &mut P, l: &League, u: u32, slot: usize, [x, y, w, h]: [f32; 4]) {
        p.rect(x, y, w, h, INK, 1.0);
        let k = p.k;
        self.faces.push(([(x * k).round(), (y * k).round(), (w * k).round(), (h * k).round()], Dressed::of(l, u), slot));
        let n = self.faces.len() as u32;
        p.out.push(russet_render::UiShape { picture: n, ..russet_render::UiShape::panel((x * k).round(), (y * k).round(), (w * k).round(), (h * k).round(), 0.0, [255; 4]) });
    }

    #[allow(clippy::too_many_arguments)]
    fn hurt(&mut self, p: &mut P, l: &League, club: Option<u8>, x: f32, y: f32, w: f32, h: f32) {
        let mut list: Vec<(&Person, u32)> = l.people.iter().filter(|q| q.club.is_some() && club.is_none_or(|c| q.club == Some(c))).map(|q| (q, q.days_out())).filter(|q| q.1 > 0).collect();
        list.sort_by_key(|q| std::cmp::Reverse(q.1));
        let one = 40.0;
        for (i, (q, days)) in list.iter().take((h / one) as usize).enumerate() {
            let y = y + i as f32 * one;
            let lit = p.row(Do::Open(Page::Person(q.uid)), x, y, w, one - 4.0, i % 2 == 0);
            let (ink, dim) = if lit { (INK, INK) } else { (BONE, DIM) };
            p.rect(x, y, 5.0, one - 4.0, color(q.club.unwrap_or(0)), 1.0);
            p.t(Face::Bold, 10.0, q.pos.short(), x + 16.0, y + 18.0, dim);
            p.fit(Face::Bold, 12.0, &q.brief(), x + 50.0, y + 18.0, w * 0.42, ink);
            p.t(Face::Mono, 11.0, wear::NAMES[q.hurt().map_or(1, |z| z.0)], x + w * 0.60, y + 18.0, dim);
            p.right(Face::Bold, 12.0, &format!("{days} DAY{}", if *days == 1 { "" } else { "S" }), x + w - 12.0, y + 18.0, if lit { INK } else { RED });
        }
        if list.is_empty() {
            p.t(Face::Mono, 12.0, "NO INJURIES.", x, y + 20.0, DIM);
        }
    }

    // ---- Rankings ----
    fn rankings(&mut self, p: &mut P, l: &League, y0: f32) {
        let (x0, all) = (EDGE, p.w - 2.0 * EDGE);
        let n = self.known.ranks.len();
        let cols = if n > 16 { 2 } else { 1 };
        let rows = n.div_ceil(cols);
        let one = ((p.h - 72.0 - y0) / rows.max(8) as f32).min(110.0);
        let gap = if one < 70.0 { 5.0 } else { 8.0 };
        let w = (all - 24.0 * (cols - 1) as f32) / cols as f32;
        let best = self.known.ranks.first().map_or(80.0, |r| r.1);
        for (i, (c, s)) in self.known.ranks.clone().into_iter().enumerate() {
            let (x, y) = (x0 + (i / rows) as f32 * (w + 24.0), y0 + (i % rows) as f32 * one);
            let from = p.out.len();
            let h = one - gap;
            let lit = p.place(Do::Open(Page::Team(c)), x, y, w, h);
            p.rect(x, y, w, h, if lit { ROW } else { PANEL }, 1.0);
            p.rect(x, y, 10.0, h, color(c), 1.0);
            let m = y + h * 0.5;
            let u = (h / 102.0).max(0.62);
            p.center(Face::Big, 44.0 * u, &(i + 1).to_string(), x + 56.0, m, if i == 0 { LIT } else { BONE });
            p.logo(c, x + 136.0, m, h * 0.84);
            p.fit(Face::Wide, 20.0 * u.max(0.75), name(c), x + 196.0, m - 14.0 * u, w * 0.44 - 206.0, if lit { LIT } else { BONE });
            let r = self.known.table.iter().find(|r| r.club == c).copied().unwrap_or_default();
            p.fit(Face::Mono, 12.0, &if cols > 1 { r.text() } else { format!("{} / {} POINTS FOR, {} AGAINST", r.text(), r.made, r.allowed) }, x + 196.0, m + 16.0 * u, w * 0.44 - 206.0, DIM);
            let bx = x + w * 0.45;
            let bw = w * 0.18;
            p.fit(Face::Mono, 11.0, if cols > 1 { "SCOUTED RATINGS" } else { "TEAM STRENGTH (SCOUTED)" }, bx, m - 16.0 * u, bw, DIM);
            p.cells(bx, m, bw, 14.0 * u, if cols > 1 { 17 } else { 34 }, ((s - best + 22.0) / 22.0).clamp(0.05, 1.0), if i == 0 { LIT } else { BONE });
            // Whom it rests on.
            let mut men: Vec<&Person> = l.men(c).collect();
            men.sort_by_cached_key(|q| std::cmp::Reverse(worth(l, q)));
            let many = if cols > 1 { 2 } else { 3 };
            let each = w * 0.336 / many as f32;
            for (j, q) in men.iter().take(many).enumerate() {
                let px = x + w * 0.66 + j as f32 * each;
                p.t(Face::Big, 26.0 * u.max(0.8), &worth(l, q).to_string(), px, m, tint(worth(l, q) as f32));
                p.fit(Face::Bold, 11.0, &q.short().to_uppercase(), px + 40.0, m - 8.0, each - 48.0, BONE);
                p.t(Face::Mono, 10.0, q.pos.short(), px + 40.0, m + 10.0, DIM);
            }
            p.comes(from, x, y, w, h, 0.03 * (i % rows) as f32, LIT);
        }
    }

    // ---- Schedule ----
    fn schedule(&mut self, p: &mut P, l: &League) {
        let (x, side) = (EDGE, 210.0);
        p.head("WEEKS", x, TOP + 10.0, side);
        let y0 = TOP + 34.0;
        let list: Vec<u32> = (1..=l.rules.weeks()).chain(l.rules.opener()..=FINAL).collect();
        let one = ((p.h - 72.0 - y0) / list.len() as f32).min(60.0);
        for (i, w) in list.into_iter().enumerate() {
            let y = y0 + i as f32 * one;
            let lit = p.place(Do::WeekOf(w), x, y, side, one - 6.0);
            let own = w == self.week;
            p.rect(x, y, side, one - 6.0, if lit { LIT } else if own { BONE } else { PANEL }, 1.0);
            p.t(Face::Bold, (one * 0.4).min(13.0), &week_name(w), x + 18.0, y + (one - 6.0) * 0.5, if lit || own { INK } else { BONE });
            if w == l.week {
                p.rect(x + side - 24.0, y + (one - 6.0) * 0.5 - 5.0, 10.0, 10.0, if lit || own { INK } else { LIT }, 1.0);
            }
        }
        let (gx, gw) = (x + side + 28.0, p.w - x - side - 28.0 - EDGE);
        let games: Vec<&Game> = l.games.iter().filter(|g| g.week == self.week).collect();
        p.head(&format!("SEASON {}, {}", l.year, week_name(self.week)), gx, TOP + 10.0, gw);
        if games.is_empty() {
            p.t(Face::Mono, 14.0, if self.week > l.week { "THE TEAMS FOR THESE GAMES ARE NOT DECIDED YET." } else { "NO GAMES THIS WEEK." }, gx, y0 + 24.0, DIM);
        }
        if games.len() > 5 {
            // (Many of them: your own first, then day by day.)
            let mut games = games;
            games.sort_by_key(|g| (!l.you.is_some_and(|c| g.has(c)), g.day, g.id));
            let rows = games.len().div_ceil(2).max(5);
            let (high, wide) = ((p.h - 72.0 - y0) / rows as f32, (gw - 16.0) * 0.5);
            for (i, g) in games.into_iter().enumerate() {
                let (cx, y) = (gx + (i % 2) as f32 * (wide + 16.0), y0 + (i / 2) as f32 * high);
                let from = p.out.len();
                self.plate(p, l, g, cx, y, wide, high - 8.0);
                p.comes(from, cx, y, wide, high - 8.0, 0.02 * i as f32, LIT);
            }
            return;
        }
        let high = ((p.h - 72.0 - y0) / 4.0).min(210.0);
        for (i, g) in games.into_iter().enumerate() {
            let y = y0 + i as f32 * high;
            let from = p.out.len();
            self.fixture(p, l, g, gx, y, gw, high - 14.0);
            p.comes(from, gx, y, gw, high - 14.0, 0.05 * i as f32, LIT);
        }
    }

    /// A game as a small plate, of many: who, how they stand, how it went or when it is.
    #[allow(clippy::too_many_arguments)]
    fn plate(&self, p: &mut P, l: &League, g: &Game, x: f32, y: f32, w: f32, h: f32) {
        let lit = p.place(Do::Open(Page::Game(g.id)), x, y, w, h);
        let yours = l.you.is_some_and(|c| g.has(c));
        p.rect(x, y, w, h, if lit { ROW } else { PANEL }, 1.0);
        for (i, c) in g.clubs().into_iter().enumerate() {
            let m = y + h * (0.27 + 0.46 * i as f32);
            p.rect(x, y + h * 0.5 * i as f32, 8.0, h * 0.5, color(c), 1.0);
            p.logo(c, x + 42.0, m, (h * 0.40).min(48.0));
            let won = g.winner() == Some(c);
            let ink = if g.played.is_none() || won { BONE } else { DIM };
            p.fit(Face::Wide, 15.0, name(c), x + 78.0, m, w * 0.40, ink);
            let r = self.known.table.iter().find(|r| r.club == c).copied().unwrap_or_default();
            p.t(Face::Mono, 11.0, &r.text(), x + w * 0.54, m, DIM);
            if let Some(q) = &g.played {
                p.right(Face::Big, (h * 0.32).min(28.0), &q.score[i].to_string(), x + w * 0.76, m, if won { LIT } else { ink });
            }
        }
        let tx = x + w - 16.0;
        let m = y + h * 0.5;
        p.right(Face::Bold, 12.0, DAYS[g.day as usize % 7], tx, m - 10.0, if yours { LIT } else { BONE });
        let soon = self.says_when(l, g);
        if let Some(a) = l.on_air(g.id) {
            (0..2).for_each(|i| { p.right(Face::Big, (h * 0.32).min(28.0), &a.stands().score[i].to_string(), x + w * 0.76, y + h * (0.27 + 0.46 * i as f32), BONE); });
        }
        let what = match &g.played {
            None if soon.is_some() => soon.map_or(String::new(), |s| s.0),
            Some(q) if q.real => "PLAYED".to_string(),
            Some(_) => "FINAL".into(),
            None => {
                let o = l.odds(g.home, g.away).home;
                let (c, o) = if o >= 0.5 { (g.home, o) } else { (g.away, 1.0 - o) };
                format!("{} {}%", short(c), (o * 100.0).round())
            }
        };
        p.right(Face::Mono, 11.0, &what, tx, m + 12.0, DIM);
        if yours {
            p.frame(x, y, w, h, 2.0, LIT);
        }
    }

    /// A game as a wide plate, with what can be done about it.
    #[allow(clippy::too_many_arguments)]
    fn fixture(&self, p: &mut P, l: &League, g: &Game, x: f32, y: f32, w: f32, h: f32) {
        let lit = p.place(Do::Open(Page::Game(g.id)), x, y, w - 236.0, h);
        p.rect(x, y, w, h, if lit { ROW } else { PANEL }, 1.0);
        for (i, c) in g.clubs().into_iter().enumerate() {
            let m = y + h * (0.27 + 0.46 * i as f32);
            p.rect(x, y + h * 0.5 * i as f32, 10.0, h * 0.5, color(c), 1.0);
            p.logo(c, x + 60.0, m, h * 0.36);
            let won = g.winner() == Some(c);
            let ink = if g.played.is_none() || won { BONE } else { DIM };
            p.t(Face::Wide, 18.0, name(c), x + 110.0, m, ink);
            let r = self.known.table.iter().find(|r| r.club == c).copied().unwrap_or_default();
            p.t(Face::Mono, 12.0, &r.text(), x + 400.0, m, DIM);
            if let Some(q) = &g.played {
                p.right(Face::Big, 36.0, &q.score[i].to_string(), x + 560.0, m, if won { LIT } else { ink });
            }
        }
        let tx = x + 600.0;
        let soon = self.says_when(l, g);
        p.t(Face::Bold, 13.0, &soon.as_ref().map_or(DAYS[g.day as usize % 7].to_string(), |s| format!("{} / {}", DAYS[g.day as usize % 7], s.0)), tx, y + 26.0, if soon.is_some_and(|s| s.1) { LIT } else { BONE });
        if let Some(a) = l.on_air(g.id) {
            (0..2).for_each(|i| { p.right(Face::Big, 36.0, &a.stands().score[i].to_string(), x + 560.0, y + h * (0.27 + 0.46 * i as f32), BONE); });
        }
        let room = w - 236.0 - 620.0;
        match &g.played {
            Some(q) if room > 120.0 => {
                let s = l.p(q.star);
                p.t(Face::Mono, 11.0, if q.real { "PLAYED IN 3D" } else { "QUICK SIM" }, tx, y + 48.0, DIM);
                p.para(Face::Mono, 12.0, &format!("{}: {}", s.brief(), q.lines.get(&q.star).map_or(String::new(), margins::league::press::did).to_uppercase()), tx, y + 76.0, room, ((h - 70.0) / 21.0) as usize, BONE);
            }
            None if room > 120.0 => {
                let o = l.odds(g.home, g.away);
                p.t(Face::Mono, 11.0, &format!("{} {}%  {} {}%", short(g.home), (o.home * 100.0).round(), short(g.away), (100.0 - o.home * 100.0).round()), tx, y + 48.0, DIM);
                p.rect(tx, y + 66.0, room.min(320.0) * o.home, 8.0, color(g.home), 1.0);
                p.rect(tx + room.min(320.0) * o.home + 3.0, y + 66.0, room.min(320.0) * (1.0 - o.home), 8.0, color(g.away), 1.0);
            }
            _ => {}
        }
        let bx = x + w - 224.0;
        if g.played.is_some() {
            p.button(Do::Open(Page::Game(g.id)), "GAME RECAP", bx, y + h * 0.5 - 22.0, 210.0, 44.0, false);
        } else {
            let yours = l.you.is_some_and(|c| g.has(c));
            let live = l.is_live().then(|| vec![if l.on_air(g.id).is_some() { (if yours { Do::Play(g.id) } else { Do::Watch(g.id) }, "WATCH LIVE") } else { (Do::Watch(g.id), "UNIFORMS & RULES") }]);
            let list: Vec<(Do, &str)> = live.unwrap_or_else(|| [(Do::Play(g.id), "PLAY IT")].into_iter().filter(|_| yours).chain([(Do::Watch(g.id), "SPECTATE"), (Do::Sim(g.id), "QUICK SIM")]).collect());
            let one = ((h - 12.0) / list.len() as f32 - 6.0).min(48.0);
            for (i, (d, word)) in list.iter().enumerate() {
                p.button(*d, word, bx, y + 9.0 + i as f32 * (one + 6.0), 210.0, one, i == 0);
            }
        }
    }

    // ---- Teams ----
    fn teams(&mut self, p: &mut P, l: &League) {
        let (x0, w) = (EDGE, p.w - 2.0 * EDGE);
        // By half, or by division where there are any: two of those beside each other, if they are small.
        let parts: Vec<(String, Vec<u8>)> = (0..l.rules.halves as usize).flat_map(|h| (0..l.rules.divisions as usize).map(move |d| (h, d))).map(|(h, d)| {
            (l.called(h, Some(d)), (0..l.clubs.len() as u8).filter(|c| l.half(*c) == h && l.division(*c) == d).collect())
        }).collect();
        let s = parts[0].1.len();
        let beside = if parts.len() > 2 && s <= 5 { 2 } else { 1 };
        let rows = s.div_ceil(8);
        let cols = if rows == 1 { s } else { s.div_ceil(rows) };
        let lines = parts.len().div_ceil(beside);
        let gap = if parts.len() * rows > 2 { 10.0 } else { 16.0 };
        let pw = (w - 28.0 * (beside - 1) as f32) / beside as f32;
        let cw = (pw - (cols - 1) as f32 * gap) / cols as f32;
        let head = 36.0;
        let each = (p.h - 72.0 - TOP) / lines as f32;
        let ch = ((each - head - 6.0) / rows as f32 - gap).min(400.0);
        // (Its name under its sign, on as much as there is room for.)
        let u = (ch / 300.0).clamp(0.55, 1.0);
        let foot = 96.0 * u;
        crate::kit::ahead(0..l.clubs.len() as u8, ((ch - foot) * 0.88).min(cw * 0.7) * p.k);
        for (k, (what, clubs)) in parts.into_iter().enumerate() {
            let x = x0 + (k % beside) as f32 * (pw + 28.0);
            let y = TOP + (k / beside) as f32 * (ch * rows as f32 + gap * rows as f32 + head + if lines > 2 { 0.0 } else { 6.0 });
            p.head(&what, x, y + 10.0, pw);
            for (i, c) in clubs.into_iter().enumerate() {
                let (cx, cy) = (x + (i % cols) as f32 * (cw + gap), y + head - 2.0 + (i / cols) as f32 * (ch + gap));
                let from = p.out.len();
                let lit = p.place(Do::Open(Page::Team(c)), cx, cy, cw, ch);
                p.rect(cx, cy, cw, ch, color(c), 1.0);
                let z = p.k;
                let size = ((ch - foot) * 0.88).min(cw * 0.7);
                crate::kit::logo(p.out, c, (cx + cw * 0.5) * z, (cy + (ch - foot) * 0.5) * z, size * z, 1.0);
                p.rect(cx, cy + ch - foot, cw, foot, INK, 0.92);
                let r = self.known.table.iter().find(|r| r.club == c).copied().unwrap_or_default();
                let pad = 20.0 * u;
                let rw = p.wide(Face::Bold, 18.0 * u.max(0.7), &r.text());
                p.fit(Face::Mono, 11.0 * u.max(0.85), &CLUBS[c as usize].town, cx + pad, cy + ch - foot * 0.76, cw - 2.0 * pad, DIM);
                p.fit(Face::Big, 30.0 * u.max(0.7), name(c), cx + pad, cy + ch - foot * 0.36, cw - 2.0 * pad - rw - 8.0, if lit { LIT } else { BONE });
                p.right(Face::Bold, 18.0 * u.max(0.7), &r.text(), cx + cw - pad, cy + ch - foot * 0.36, BONE);
                if l.you == Some(c) {
                    p.rect(cx, cy, 80.0, 24.0, LIT, 1.0);
                    p.center(Face::Bold, 11.0, "YOURS", cx + 40.0, cy + 12.0, INK);
                }
                if lit {
                    p.frame(cx, cy, cw, ch, 4.0, LIT);
                }
                p.comes(from, cx, cy, cw, ch, 0.03 * (k * 2 + i) as f32, color(c));
            }
        }
    }

    fn team(&mut self, p: &mut P, l: &League, c: u8) {
        let (x, w) = (EDGE, p.w - 2.0 * EDGE);
        let bottom = p.h - 72.0;
        // Who they are, along the top.
        p.rect(x, TOP, w, 118.0, color(c), 1.0);
        p.rect(x, TOP + 110.0, w, 8.0, second(c), 1.0);
        let ink = on(color(c));
        p.logo(c, x + 78.0, TOP + 59.0, 104.0);
        p.t(Face::Mono, 13.0, &CLUBS[c as usize].town, x + 154.0, TOP + 30.0, ink);
        p.t(Face::Big, 50.0, name(c), x + 154.0, TOP + 76.0, ink);
        let r = self.known.table.iter().find(|r| r.club == c).copied().unwrap_or_default();
        let place = self.known.table.iter().position(|r| r.club == c).unwrap_or(0) + 1;
        let mut fx = x + w - 20.0;
        for (word, v) in [("CAP SPACE", if l.rules.money { format!("{:.1}M", l.space(c)) } else { "NO CAP".into() }), ("PAYROLL", format!("{:.0}M", l.payroll(c))), ("ROSTER", format!("{}/{}", l.club(c).men.len(), l.rules.roster)), ("PLACE", place.to_string()), ("RECORD", r.text())] {
            let fw = p.wide(Face::Big, 30.0, &v).max(p.wide(Face::Mono, 10.0, word));
            p.right(Face::Mono, 10.0, word, fx, TOP + 36.0, ink);
            p.right(Face::Big, 30.0, &v, fx, TOP + 72.0, ink);
            fx -= fw + 34.0;
        }
        let y = TOP + 132.0;
        let yours = l.you == Some(c);
        let sub = self.sub() as usize;
        let mut list = vec![("ROSTER", Do::Sub(0)), ("DEPTH CHART", Do::Sub(1)), ("STAFF", Do::Sub(2)), ("GAMES", Do::Sub(3)), ("INJURIES", Do::Sub(4))];
        if yours {
            list.push(("OFFERS", Do::Sub(5)));
        }
        let sub = sub.min(list.len() - 1);
        p.tabs(&list, sub, x, y, 38.0, 13.0);
        p.rule(x, y + 38.0, w);
        if yours {
            let d = Do::Leave;
            p.button(d, if self.sure == Some(d) { "CLICK AGAIN TO CONFIRM" } else { "STOP CONTROLLING" }, x + w - 290.0, y, 290.0, 34.0, false);
        } else {
            p.button(Do::Take(c), if l.you.is_some() { "CONTROL THIS TEAM INSTEAD" } else { "CONTROL THIS TEAM" }, x + w - 290.0, y, 290.0, 34.0, true);
        }
        p.button(Do::Open(Page::Kit(c)), "UNIFORM", x + w - 290.0 - 138.0, y, 130.0, 34.0, false);
        p.button(Do::Open(Page::About(c)), "ABOUT", x + w - 290.0 - 276.0, y, 130.0, 34.0, false);
        p.button(Do::Books(c), "PLAYBOOK", x + w - 290.0 - 414.0, y, 130.0, 34.0, false);
        let (y, h) = (y + 52.0, bottom - y - 52.0);
        match sub {
            0 => {
                let mut men: Vec<&Person> = l.men(c).collect();
                men.sort_by_key(|q| (q.pos, std::cmp::Reverse(worth(l, q))));
                self.list(p, l, &men, false, x, y, w, h);
            }
            1 => self.chart(p, l, c, x, y, w, h),
            2 => self.staff(p, l, c, x, y, w, h),
            3 => {
                let games: Vec<&Game> = l.games.iter().filter(|g| g.has(c)).collect();
                let one = (h / games.len().max(12) as f32).min(48.0);
                for (i, g) in games.iter().enumerate() {
                    let y = y + i as f32 * one;
                    let lit = p.row(Do::Open(Page::Game(g.id)), x, y, w, one - 4.0, i % 2 == 0);
                    let (ink, dim) = if lit { (INK, INK) } else { (BONE, DIM) };
                    let m = y + (one - 4.0) * 0.5;
                    p.t(Face::Mono, 12.0, &format!("{} / {}", week_name(g.week), day_of(g)), x + 18.0, m, dim);
                    p.logo(g.foe(c), x + 300.0, m, one * 0.72);
                    p.t(Face::Bold, 14.0, &format!("{} {}", if g.home == c { "VS" } else { "AT" }, name(g.foe(c))), x + 340.0, m, ink);
                    match &g.played {
                        Some(q) => {
                            let s = g.side(c);
                            let word = if q.score[0] == q.score[1] { "T" } else if g.winner() == Some(c) { "W" } else { "L" };
                            p.t(Face::Big, 22.0, &format!("{word} {}-{}", q.score[s], q.score[1 - s]), x + 640.0, m, if lit { INK } else if word == "W" { LIT } else { BONE });
                            p.t(Face::Mono, 12.0, &format!("{}: {}", l.p(q.star).brief(), q.lines.get(&q.star).map_or(String::new(), margins::league::press::did).to_uppercase()), x + 800.0, m, dim);
                        }
                        None => drop(p.t(Face::Mono, 12.0, "NOT PLAYED YET", x + 640.0, m, dim)),
                    }
                }
            }
            4 => self.hurt(p, l, Some(c), x, y, w * 0.6, h),
            _ => self.offers(p, l, x, y, w),
        }
    }

    pub(super) fn offers(&mut self, p: &mut P, l: &League, x: f32, y: f32, w: f32) {
        if l.offers.is_empty() {
            p.para(Face::Mono, 13.0, "NO TRADE OFFERS RIGHT NOW. OTHER TEAMS SEND OFFERS DURING THE SEASON, UNTIL THE TRADE DEADLINE.", x, y + 20.0, w * 0.6, 3, DIM);
        }
        for (i, o) in l.offers.iter().enumerate() {
            let y = y + i as f32 * 92.0;
            p.rect(x, y, w, 82.0, PANEL, 1.0);
            p.rect(x, y, 8.0, 82.0, color(o.from), 1.0);
            p.logo(o.from, x + 58.0, y + 41.0, 60.0);
            for (j, (word, us)) in [("YOU GIVE", &o.wants), ("YOU GET", &o.gives)].into_iter().enumerate() {
                let tx = x + 120.0 + j as f32 * (w - 460.0) * 0.5;
                p.t(Face::Mono, 11.0, word, tx, y + 24.0, DIM);
                for u in us {
                    let q = l.p(*u);
                    p.t(Face::Bold, 15.0, &format!("{} {} / {} / {:.1}M", q.pos.short(), q.brief(), worth(l, q), q.deal.pay), tx, y + 48.0, BONE);
                }
                for q in o.picks.iter().filter(|_| j == 1) {
                    p.t(Face::Bold, 12.0, &format!("AND A ROUND {} PICK IN SEASON {}", q.round, q.year), tx, y + 68.0, BONE);
                }
            }
            p.button(Do::Offer(i as u8, true), "ACCEPT", x + w - 320.0, y + 20.0, 145.0, 42.0, true);
            p.button(Do::Offer(i as u8, false), "NO", x + w - 165.0, y + 20.0, 145.0, 42.0, false);
        }
    }

    #[allow(clippy::too_many_arguments)]
    fn chart(&mut self, p: &mut P, l: &League, c: u8, x: f32, y: f32, w: f32, h: f32) {
        let all = chart(l, c);
        let yours = l.you == Some(c);
        // Those who attack, those who defend, who kicks and who sits there, and whoever isn't dressed; twelve of each fit.
        let gap = 14.0;
        let cw = (w - gap * 3.0) / 4.0;
        let one = ((h - 62.0) / 12.0 - 6.0).clamp(30.0, 58.0);
        let trains = l.club(c).practice.len();
        if yours {
            p.t(Face::Mono, 12.0, if self.placing.is_some() { "NOW CHOOSE THE PLAYER FOR THAT SPOT" } else { "CLICK A SPOT, THEN THE PLAYER WHO SHOULD HAVE IT" }, x, y + 12.0, if self.placing.is_some() { LIT } else { DIM });
            if l.club(c).own {
                p.button(Do::Chart, "LET THE COACHES DECIDE", x + w - 290.0, y - 4.0, 290.0, 34.0, false);
            }
        }
        for (i, u) in all.iter().enumerate() {
            let (col, row) = match i {
                0..=10 => (0, [6, 7, 1, 0, 4, 2, 3, 8, 5, 9, 10][i]),
                22 => (0, 11),
                11..=21 => (1, [2, 3, 5, 9, 11, 7, 8, 0, 1, 4, 10][i - 11]),
                25 => (1, 6),
                23 | 24 => (2, i - 23),
                26.. if i < DRESSED => (2, i - 24),
                _ => (3, i - DRESSED + (i >= all.len() - trains) as usize),
            };
            let word = if i < DRESSED { SHEET[i].short() } else { "" };
            let (cx, cy) = (x + col as f32 * (cw + gap), y + 58.0 + row as f32 * (one + 6.0));
            if cy + one > y + h + 4.0 {
                continue;
            }
            if row == 0 {
                p.t(Face::Bold, 12.0, ["OFFENSE", "DEFENSE", "KICKERS AND BENCH", "INACTIVE"][col], cx, y + 40.0, BONE);
            }
            if i + trains == all.len() {
                p.t(Face::Bold, 12.0, "PRACTICE SQUAD", cx, cy - one * 0.4, BONE);
                p.right(Face::Mono, 11.0, &format!("{} OF {CALLS} CALLED UP", l.club(c).called.len()), cx + cw, cy - one * 0.4, DIM);
            }
            if i + trains >= all.len() {
                self.trains(p, l, *u, yours, [cx, cy, cw, one]);
                continue;
            }
            let q = l.p(*u);
            let d = if yours { Do::Place(i as u8) } else { Do::Open(Page::Person(*u)) };
            let lit = p.place(d, cx, cy, cw, one);
            let own = self.placing == Some(i as u8);
            p.rect(cx, cy, cw, one, if own { BONE } else if lit { LIT } else { PANEL }, 1.0);
            let (ink, dim) = if own || lit { (INK, INK) } else { (BONE, DIM) };
            let m = cy + one * 0.5;
            // (Whoever stands in where they don't belong.)
            let odd = i < DRESSED && q.pos != SHEET[i];
            p.fit(Face::Wide, 15.0, if word.is_empty() { "--" } else { word }, cx + 14.0, m, 48.0, ink);
            let half = one * 0.21;
            p.t(Face::Mono, 11.0, &format!("#{}{}", q.number, if l.club(c).called.contains(u) { " / CALLED UP" } else { "" }), cx + 72.0, m - half, dim);
            p.fit(Face::Bold, 14.0, &q.name(), cx + 72.0, m + half * 0.9, cw - 188.0, ink);
            p.right(if odd { Face::Bold } else { Face::Mono }, 11.0, &format!("{}{}", q.pos.short(), if q.captain { " / C" } else { "" }), cx + cw - 64.0, m - half, if odd && !own && !lit { LIT } else { dim });
            if !q.can_play() {
                p.right(Face::Bold, 11.0, "OUT", cx + cw - 64.0, m + half * 0.9, if own || lit { INK } else { RED });
            } else if q.form.abs() > 0.4 {
                p.right(Face::Bold, 11.0, if q.form > 0.0 { "HOT" } else { "COLD" }, cx + cw - 64.0, m + half * 0.9, dim);
            }
            let now = if i < DRESSED { place_worth(l, q, SHEET[i]) } else { worth(l, q) };
            p.right(Face::Big, 26.0, &now.to_string(), cx + cw - 12.0, m, ink);
        }
    }

    /// One who only trains with the club.
    fn trains(&mut self, p: &mut P, l: &League, u: u32, yours: bool, [x, y, w, h]: [f32; 4]) {
        let q = l.p(u);
        let up = q.club.is_some_and(|c| l.club(c).called.contains(&u));
        let wide = if yours { w - 132.0 } else { w };
        let lit = p.place(Do::Open(Page::Person(u)), x, y, wide, h);
        p.rect(x, y, wide, h, if lit { LIT } else { PANEL }, 1.0);
        let (ink, dim) = if lit { (INK, INK) } else { (BONE, DIM) };
        let m = y + h * 0.5;
        p.fit(Face::Wide, 14.0, q.pos.short(), x + 12.0, m, 42.0, ink);
        p.t(Face::Mono, 11.0, &format!("#{}{}", q.number, if up { " / CALLED UP" } else if !q.can_play() { " / OUT" } else { "" }), x + 62.0, m - h * 0.21, dim);
        p.fit(Face::Bold, 13.0, &q.brief(), x + 62.0, m + h * 0.19, wide - 112.0, ink);
        p.right(Face::Big, 22.0, &worth(l, q).to_string(), x + wide - 10.0, m, ink);
        if yours {
            p.button(Do::Call(u), if up { "SEND DOWN" } else { "CALL UP" }, x + w - 126.0, y, 126.0, h * 0.5 - 1.0, up);
            p.button(Do::Promote(u), "PROMOTE", x + w - 126.0, y + h * 0.5 + 1.0, 126.0, h * 0.5 - 1.0, false);
        }
    }

    #[allow(clippy::too_many_arguments)]
    fn staff(&mut self, p: &mut P, l: &League, c: u8, x: f32, y: f32, w: f32, h: f32) {
        let yours = l.you == Some(c);
        let gap = 12.0;
        let cw = (w - gap * 4.0) / 5.0;
        let k = l.club(c);
        // (Everything a little closer together where there is less room.)
        let z = (h / 812.0).clamp(0.68, 1.0);
        let end = y + h;
        for (i, r) in ROLES.into_iter().enumerate() {
            let s = k.coach(r);
            let cx = x + i as f32 * (cw + gap);
            let (ix, iw) = (cx + 16.0, cw - 32.0);
            p.rect(cx, y, cw, h, PANEL, 1.0);
            p.rect(cx, y, cw, 6.0, color(c), 1.0);
            p.fit(Face::Mono, 11.0, r.name(), ix, y + 24.0 * z, iw - if s.is_nobody() { 0.0 } else { 74.0 }, DIM);
            if s.is_nobody() {
                p.fit(Face::Wide, 15.0, "NOBODY YET", ix, y + 48.0 * z, iw, DIM);
                continue;
            }
            p.button(Do::Open(Page::Coach(c, i as u8)), "OPEN", cx + cw - 78.0, y + 14.0 * z, 66.0, 26.0 * z, false);
            p.fit(Face::Wide, 15.0, &s.name(), ix, y + 46.0 * z + 4.0, iw, BONE);
            p.fit(Face::Mono, 10.0, &format!("{} / {} YEARS / {}", s.age, s.years, s.before), ix, y + 67.0 * z, iw, DIM);
            p.fit(Face::Bold, 12.0, s.belief().name, ix, y + 90.0 * z, iw, LIT);
            p.fit(Face::Bold, 11.0, s.temperament().name, ix, y + 109.0 * z, iw, BONE);
            let mut yy = y + 134.0 * z;
            let bars = |p: &mut P, yy: &mut f32, list: &[(&str, f32)]| {
                for (word, v) in list {
                    p.fit(Face::Mono, 10.0, word, ix, *yy, iw, DIM);
                    p.cells(ix, *yy + 8.0, iw, 6.0, 20, *v, BONE);
                    *yy += 27.0 * z;
                }
            };
            // Two of them beside each other, for the long lists.
            let pairs = |p: &mut P, yy: &mut f32, list: &[(&str, f32)]| {
                let one = (iw - 14.0) * 0.5;
                for (j, (word, v)) in list.iter().enumerate() {
                    let ax = ix + (j % 2) as f32 * (one + 14.0);
                    p.fit(Face::Mono, 9.0, word, ax, *yy, one, DIM);
                    p.cells(ax, *yy + 8.0, one, 6.0, 10, *v, BONE);
                    if j % 2 == 1 || j + 1 == list.len() {
                        *yy += 27.0 * z;
                    }
                }
            };
            let head = |p: &mut P, yy: &mut f32, t: &str| {
                *yy += 5.0 * z;
                p.head(t, ix, *yy, iw);
                *yy += 21.0 * z;
            };
            if i == 0 {
                bars(p, &mut yy, &MANAGER.iter().copied().zip(s.is).collect::<Vec<_>>());
                head(p, &mut yy, "VALUES");
                pairs(p, &mut yy, &GROUPS.iter().copied().zip(s.values).collect::<Vec<_>>());
                head(p, &mut yy, "RELATIONSHIPS");
                pairs(p, &mut yy, &ROLES[1..].iter().map(|r| r.short()).zip(s.regard).collect::<Vec<_>>());
                continue;
            }
            if i == 1 {
                bars(p, &mut yy, &[(SPINE[JUDGE], s.is[JUDGE]), (SPINE[DEVELOPS], s.is[DEVELOPS])]);
                bars(p, &mut yy, &dials(r).iter().copied().zip(s.dials).collect::<Vec<_>>());
                head(p, &mut yy, "WORKS MOST WITH");
                bars(p, &mut yy, &people::UNITS.iter().copied().zip(s.hands_on).collect::<Vec<_>>());
                head(p, &mut yy, "BUILDS AROUND");
                let list: Vec<&str> = s.builds.iter().map(|g| GROUPS[*g as usize % GROUPS.len()]).collect();
                p.para(Face::Mono, 11.0, &if list.is_empty() { "NO PREFERENCE".to_string() } else { list.join(", ") }, ix, yy, iw, 3, BONE);
            } else {
                bars(p, &mut yy, &SPINE.iter().copied().zip(s.is).collect::<Vec<_>>());
                bars(p, &mut yy, &dials(r).iter().copied().zip(s.dials).collect::<Vec<_>>());
                p.fit(Face::Mono, 9.0, "CONSISTENCY THEY TEACH", ix, yy, iw, DIM);
                p.fit(Face::Bold, 11.0, people::sure(s.least()), ix, yy + 15.0 * z, iw, BONE);
                yy += 36.0 * z;
                // What they put first; a person who runs the club can change that, and they won't like it.
                head(p, &mut yy, "PRIORITIES");
                if yours {
                    let one = (iw - 6.0) * 0.5;
                    for (j, t) in s.beat().iter().enumerate() {
                        let (ax, ay) = (ix + (j % 2) as f32 * (one + 6.0), yy - 9.0 + (j / 2) as f32 * 22.0 * z);
                        let on = s.works.contains(&(*t as u8));
                        let lit = p.place(Do::Focus(i as u8, *t as i8), ax, ay, one, 20.0 * z);
                        p.rect(ax, ay, one, 20.0 * z, if lit { LIT } else if on { BONE } else { ROW }, 1.0);
                        p.fit(Face::Bold, 10.0, traits::NAMES[*t], ax + 8.0, ay + 10.0 * z, one - 12.0, if lit || on { INK } else { DIM });
                    }
                    yy += s.beat().len().div_ceil(2) as f32 * 22.0 * z + 4.0;
                } else {
                    let list: Vec<&str> = s.works.iter().map(|t| traits::NAMES[*t as usize % traits::COUNT]).collect();
                    yy = p.para(Face::Mono, 11.0, &list.join(", "), ix, yy, iw, 2, BONE) + 6.0;
                }
                head(p, &mut yy, &format!("WORKS WITH {} OF {}", s.projects.len(), s.at_once));
                for q in &s.projects {
                    if yy + 14.0 > end - 50.0 * z {
                        break;
                    }
                    let who = l.p(q.uid);
                    let lit = p.place(Do::Open(Page::Person(q.uid)), ix - 6.0, yy - 10.0 * z, iw + 12.0, 21.0 * z);
                    if lit {
                        p.rect(ix - 6.0, yy - 10.0 * z, iw + 12.0, 21.0 * z, LIT, 1.0);
                    }
                    let ink = if lit { INK } else { BONE };
                    p.fit(Face::Bold, 11.0, &format!("{} {}", who.pos.short(), who.brief()), ix, yy, iw - 62.0, ink);
                    p.right(Face::Mono, 10.0, &format!("{} WEEK{}", q.weeks, if q.weeks == 1 { "" } else { "S" }), ix + iw, yy, if lit { INK } else { DIM });
                    yy += 22.0 * z;
                }
                if s.projects.is_empty() {
                    p.t(Face::Mono, 10.0, "NOBODY YET", ix, yy, DIM);
                }
            }
            // How they stand, in a word.
            let risk = s.at_risk();
            let fires = yours;
            let my = end - if fires { 60.0 } else { 24.0 } * z;
            p.rect(ix, my - 15.0 * z, iw, 1.0, LINE, 1.0);
            p.t(Face::Mono, 10.0, "MANAGER", ix, my, DIM);
            p.right(Face::Bold, 12.0, bond(s.stands), ix + iw, my, if risk { RED } else if s.stands > 0.68 { LIT } else { BONE });
            if fires {
                let d = Do::Fire(i as u8);
                p.button(d, if self.sure == Some(d) { "CONFIRM?" } else { "FIRE" }, ix, my + 14.0 * z, iw, 34.0 * z, false);
            }
        }
    }

    // ---- People ----
    /// The clubs side by side, one of them chosen (`all`: or none, at the front).
    /// Returns how high that is.
    #[allow(clippy::too_many_arguments)]
    fn clubs(&self, p: &mut P, l: &League, own: usize, all: bool, x: f32, y: f32, w: f32) -> f32 {
        let n = l.clubs.len() + all as usize;
        let many = n > 13;
        let per = if n > 20 { n.div_ceil(2) } else { n };
        let high = if n > 20 { 42.0 } else { 56.0 };
        let one = ((w + 8.0) / per as f32 - 8.0).min(170.0);
        for i in 0..n {
            let (cx, y) = (x + (i % per) as f32 * (one + 8.0), y + (i / per) as f32 * (high + 6.0));
            let lit = p.place(Do::Sub(i as u8), cx, y, one, high);
            p.rect(cx, y, one, high, if i == own { BONE } else if lit { LIT } else { PANEL }, 1.0);
            let ink = if i == own || lit { INK } else { BONE };
            let m = y + high * 0.5;
            if all && i == 0 {
                p.center(Face::Bold, 13.0, if many { "ALL" } else { "ALL TEAMS" }, cx + one * 0.5, m, ink);
                continue;
            }
            let c = (i - all as usize) as u8;
            p.logo(c, cx + if many { 24.0 } else { 34.0 }, m, high * 0.72);
            let tx = if many { 46.0 } else { 62.0 };
            p.fit(Face::Bold, 12.0, if many { short(c) } else { name(c) }, cx + tx, m, one - tx - 4.0, ink);
        }
        n.div_ceil(per) as f32 * (high + 6.0) - 6.0
    }

    /// Whoever is under contract: of every club, or of one.
    fn rosters(&mut self, p: &mut P, l: &League) {
        let (x, w) = (EDGE, p.w - 2.0 * EDGE);
        let (sub, side) = (self.sub() as usize, self.side() as usize);
        let y = TOP + self.clubs(p, l, sub, true, x, TOP, w) + 12.0;
        let mut list = vec![("ALL POSITIONS", Do::Side(0))];
        list.extend(people::ALL.iter().enumerate().map(|(i, q)| (q.short(), Do::Side(i as u8 + 1))));
        p.tabs(&list, side, x, y, 38.0, 13.0);
        p.rule(x, y + 38.0, w);
        let mut men: Vec<&Person> = l.people.iter().filter(|q| q.club.is_some_and(|c| sub == 0 || c as usize == sub - 1)).filter(|q| side == 0 || q.pos == people::ALL[(side - 1).min(16)]).collect();
        men.sort_by_cached_key(|q| (std::cmp::Reverse(worth(l, q)), q.uid));
        self.list(p, l, &men, false, x, y + 52.0, w, p.h - 72.0 - y - 52.0);
    }

    /// Who coaches where.
    fn staffs(&mut self, p: &mut P, l: &League) {
        let (x, w) = (EDGE, p.w - 2.0 * EDGE);
        let own = self.sub.get(&self.at).copied().unwrap_or(l.you.unwrap_or(0)).min(l.clubs.len() as u8 - 1);
        let y = TOP + self.clubs(p, l, own as usize, false, x, TOP, w) + 16.0;
        self.staff(p, l, own, x, y, w, (p.h - 72.0 - y).min(800.0));
    }

    fn people(&mut self, p: &mut P, l: &League) {
        let (x, w) = (EDGE, p.w - 2.0 * EDGE);
        let sub = self.sub() as usize;
        let mut list = vec![("ALL", Do::Sub(0))];
        list.extend(people::ALL.iter().enumerate().map(|(i, q)| (q.short(), Do::Sub(i as u8 + 1))));
        p.tabs(&list, sub, x, TOP, 38.0, 13.0);
        p.rule(x, TOP + 38.0, w);
        let t = match (l.you, l.week) {
            (Some(c), FREE) => format!("DAY {} OF 7 / {} / {} OFFERS OUT", l.day + 1, room(l, c), l.bids.len()),
            (Some(c), _) => format!("{} / {} OF {} ROSTER SPOTS USED", room(l, c), l.club(c).men.len(), l.rules.roster),
            _ if l.founding.is_some() => "NO PLAYER IS SIGNED YET".into(),
            _ => "CONTROL A TEAM TO SIGN PLAYERS".into(),
        };
        p.right(Face::Mono, 12.0, &t, x + w, TOP + 18.0, BONE);
        let fits = |q: &&Person| sub == 0 || q.pos == people::ALL[(sub - 1).min(16)];
        let mut men: Vec<&Person> = l.pool().filter(fits).collect();
        men.sort_by_cached_key(|q| (std::cmp::Reverse(worth(l, q)), q.uid));
        self.list(p, l, &men, true, x, TOP + 52.0, w, p.h - 72.0 - TOP - 52.0);
    }

    /// People, one a row.
    #[allow(clippy::too_many_arguments)]
    pub(super) fn list(&mut self, p: &mut P, l: &League, men: &[&Person], free: bool, x: f32, y: f32, w: f32, h: f32) {
        let one = 42.0;
        let at = [0.0, 0.040, 0.095, 0.275, 0.335, 0.375, 0.520, 0.690, 0.765, 0.845, 0.925].map(|u| x + u * w);
        for (i, word) in ["", "POS", "NAME", "AGE", "OVR", "ARCHETYPE", "BEST RATINGS", "FORM", "MOOD", if free { "ASKING" } else { "PAY" }, if free { "" } else { "YEARS" }].into_iter().enumerate() {
            p.t(Face::Mono, 10.0, word, at[i], y + 6.0, DIM);
        }
        let (y, h) = (y + 22.0, h - 22.0);
        let shown = (h / one) as usize;
        let first = self.from(men.len(), shown);
        let can = free && l.you.is_some() && l.founding.is_none();
        for (i, q) in men.iter().skip(first).take(shown).enumerate() {
            let y = y + i as f32 * one;
            let lit = p.row(Do::Open(Page::Person(q.uid)), x, y, w - if can { 170.0 } else { 14.0 }, one - 4.0, i % 2 == 0);
            let (ink, dim) = if lit { (INK, INK) } else { (BONE, DIM) };
            let m = y + (one - 4.0) * 0.5;
            if let Some(c) = q.club.or(q.last_club) {
                p.logo(c, at[0] + 28.0, m, 32.0);
            }
            p.t(Face::Bold, 13.0, q.pos.short(), at[1], m, dim);
            p.fit(Face::Bold, 14.0, &q.name(), at[2], m, w * 0.17, ink);
            p.t(Face::Mono, 13.0, &q.age.to_string(), at[3], m, dim);
            let o = worth(l, q);
            p.t(Face::Big, 22.0, &o.to_string(), at[4], m, if lit { INK } else { tint(o as f32) });
            p.t(Face::Mono, 12.0, q.kind(), at[5], m, dim);
            // (The two things about them a scout puts first.)
            let mut best: Vec<usize> = q.pos.weights().iter().map(|k| k.0).collect();
            best.sort_by(|a, b| q.seen(*b, 3.0).total_cmp(&q.seen(*a, 3.0)));
            p.fit(Face::Mono, 11.0, &format!("{}, {}", traits::NAMES[best[0]], traits::NAMES[best[1]]), at[6], m, w * 0.16, dim);
            let (word, c) = if !q.can_play() { ("OUT", RED) } else if q.form > 0.35 { ("HOT", LIT) } else if q.form < -0.35 { ("COLD", DIM) } else { ("STEADY", BONE) };
            p.t(Face::Bold, 11.0, word, at[7], m, if lit { INK } else { c });
            p.cells(at[8], m - 5.0, w * 0.065, 10.0, 10, q.mood.iter().sum::<f32>() / 300.0, if lit { INK } else { BONE });
            let pay = if free { l.you.map_or(q.value(), |c| l.asks(q.uid, c)) } else { q.deal.pay };
            p.t(Face::Bold, 13.0, &format!("{pay:.1}M"), at[9], m, ink);
            if !free {
                p.t(Face::Mono, 13.0, &q.deal.years.to_string(), at[10], m, if q.deal.years == 0 && !lit { RED } else { ink });
            } else if can {
                let out = l.bids.iter().any(|b| b.0 == q.uid);
                p.button(Do::Sign(q.uid), if out { "WITHDRAW OFFER" } else if l.week == FREE { "OFFER" } else { "SIGN" }, x + w - 160.0, y, 146.0, one - 4.0, out);
            }
        }
        self.more_(p, men.len(), first, shown, x + w, y, h);
        if men.is_empty() {
            p.t(Face::Mono, 13.0, "NO PLAYERS FOUND.", x, y + 20.0, DIM);
        }
    }

    // ---- Stats ----
    /// Everybody in it, by what they have done.
    fn whole_league(&mut self, p: &mut P, l: &League) {
        let (x, w) = (EDGE, p.w - 2.0 * EDGE);
        let sub = self.sub() as usize;
        let list = ["RANKINGS", "PASSING", "RUNNING", "CATCHING", "DEFENSE", "KICKING", "TEAMS", "THIS WEEK", "INJURIES"];
        p.tabs(&list.iter().enumerate().map(|(i, t)| (*t, Do::Sub(i as u8))).collect::<Vec<_>>(), sub, x, TOP, 38.0, 13.0);
        p.rule(x, TOP + 38.0, w);
        let (y, h) = (TOP + 56.0, p.h - 72.0 - TOP - 56.0);
        match sub {
            0 => self.rankings(p, l, y),
            1..=6 => self.stats(p, l, sub - 1),
            7 => self.best(p, l, x, y, w * 0.6, h.min(640.0)),
            _ => self.hurt(p, l, None, x, y, w * 0.6, h),
        }
    }

    fn stats(&mut self, p: &mut P, l: &League, sub: usize) {
        let (x, w) = (EDGE, p.w - 2.0 * EDGE);
        let side = self.side() as usize;
        if sub < 5 {
            p.tabs(&[("THIS SEASON", Do::Side(0)), ("ALL TIME", Do::Side(1))], side, x + w - 300.0, TOP, 34.0, 12.0);
        }
        let y = TOP + 56.0;
        let h = p.h - 72.0 - y;
        let one = 40.0;
        type Col = (&'static str, fn(&Line) -> String);
        let table: (&[Col], fn(&Line) -> f32) = match sub {
            0 => (&[("YARDS", |q| q.pass.to_string()), ("TD", |q| q.pass_td.to_string()), ("INT", |q| q.picked.to_string()), ("MADE", |q| format!("{}/{}", q.cmp, q.att)), ("PCT", |q| format!("{:.0}", 100.0 * q.cmp as f32 / q.att.max(1) as f32)), ("AVG", |q| format!("{:.1}", q.pass as f32 / q.att.max(1) as f32)), ("LONG", |q| q.long[2].to_string()), ("SACKED", |q| q.sacked.to_string()), ("RATING", |q| format!("{:.0}", rating(q)))], |q| q.pass as f32),
            1 => (&[("YARDS", |q| q.rush.to_string()), ("TD", |q| q.rush_td.to_string()), ("CARRIES", |q| q.car.to_string()), ("AVG", |q| format!("{:.1}", q.rush as f32 / q.car.max(1) as f32)), ("LONG", |q| q.long[0].to_string()), ("FUMBLES", |q| q.fum.to_string())], |q| q.rush as f32),
            2 => (&[("YARDS", |q| q.recv.to_string()), ("TD", |q| q.recv_td.to_string()), ("CAUGHT", |q| format!("{}/{}", q.rec, q.tgt)), ("AVG", |q| format!("{:.1}", q.recv as f32 / q.rec.max(1) as f32)), ("LONG", |q| q.long[1].to_string()), ("DROPS", |q| q.drops.to_string())], |q| q.recv as f32),
            3 => (&[("TACKLES", |q| q.tackles.to_string()), ("SACKS", |q| q.sacks.to_string()), ("PICKED", |q| q.ints.to_string()), ("PASS BREAKUPS", |q| q.broke_up.to_string()), ("FORCED", |q| q.forced.to_string()), ("RECOVERED", |q| q.fell_on.to_string())], |q| q.tackles as f32 * 0.7 + q.sacks as f32 * 2.6 + q.ints as f32 * 4.5 + q.broke_up as f32 * 1.2 + q.forced as f32 * 2.5),
            4 => (&[("MADE", |q| format!("{}/{}", q.goals[0], q.goals[1])), ("PCT", |q| format!("{:.0}", 100.0 * q.goals[0] as f32 / q.goals[1].max(1) as f32)), ("LONG", |q| q.far.to_string()), ("EXTRA", |q| format!("{}/{}", q.points[0], q.points[1])), ("PUNTS", |q| q.punts.to_string()), ("AVG", |q| format!("{:.1}", q.punted as f32 / q.punts.max(1) as f32)), ("RETURNS", |q| q.backs.to_string()), ("YARDS", |q| q.brought.to_string())], |q| q.goals[0] as f32 * 3.0 + q.points[0] as f32 + q.punts as f32 * 0.5 + q.brought as f32 * 0.02),
            _ => return self.club_stats(p, l, x, y, w, h),
        };
        let line = |q: &Person| {
            let mut a = q.season;
            if side == 1 {
                // (This season is in the career as soon as it is over.)
                a = Line::default();
                q.career.iter().for_each(|y| a.add(&y.line));
                if q.career.last().is_none_or(|y| y.year != l.year) {
                    a.add(&q.season);
                }
            }
            a
        };
        let mut men: Vec<(&Person, Line)> = l.people.iter().map(|q| (q, line(q))).filter(|q| table.1(&q.1) > 0.0).collect();
        men.sort_by(|a, b| table.1(&b.1).total_cmp(&table.1(&a.1)));
        men.truncate(60);
        let name_w = w * 0.36;
        let cw = (w - name_w - 20.0) / table.0.len() as f32;
        p.t(Face::Mono, 10.0, "GAMES", x + name_w - 60.0, y + 4.0, DIM);
        for (j, (word, _)) in table.0.iter().enumerate() {
            p.t(Face::Mono, 10.0, word, x + name_w + 20.0 + j as f32 * cw, y + 4.0, if j == 0 { LIT } else { DIM });
        }
        let (y, h) = (y + 20.0, h - 20.0);
        let shown = (h / one) as usize;
        let first = self.from(men.len(), shown);
        for (i, (q, a)) in men.iter().enumerate().skip(first).take(shown) {
            let y = y + (i - first) as f32 * one;
            let lit = p.row(Do::Open(Page::Person(q.uid)), x, y, w - 14.0, one - 4.0, i % 2 == 0);
            let (ink, dim) = if lit { (INK, INK) } else { (BONE, DIM) };
            let m = y + (one - 4.0) * 0.5;
            p.right(Face::Mono, 12.0, &(i + 1).to_string(), x + 34.0, m, dim);
            if let Some(c) = q.club.or(q.last_club) {
                p.logo(c, x + 66.0, m, 30.0);
            }
            p.fit(Face::Bold, 14.0, &q.name(), x + 96.0, m, name_w - 220.0, ink);
            p.t(Face::Mono, 11.0, q.pos.short(), x + name_w - 110.0, m, dim);
            p.t(Face::Mono, 12.0, &a.games.to_string(), x + name_w - 50.0, m, dim);
            for (j, (_, f)) in table.0.iter().enumerate() {
                p.t(if j == 0 { Face::Bold } else { Face::Mono }, if j == 0 { 15.0 } else { 13.0 }, &f(a), x + name_w + 20.0 + j as f32 * cw, m, ink);
            }
        }
        self.more_(p, men.len(), first, shown, x + w, y, h);
        if men.is_empty() {
            p.t(Face::Mono, 13.0, "NO GAMES PLAYED YET.", x, y + 20.0, DIM);
        }
    }

    #[allow(clippy::too_many_arguments)]
    fn club_stats(&mut self, p: &mut P, l: &League, x: f32, y: f32, w: f32, h: f32) {
        let mut all: Vec<(u8, [f32; 9])> = (0..l.clubs.len() as u8).map(|c| {
            let mut t = [0.0f32; 9];
            for (g, q) in l.games.iter().filter(|g| g.has(c)).filter_map(|g| g.played.as_ref().map(|q| (g, q))) {
                let s = g.side(c);
                let (a, b) = (q.totals[s], q.totals[1 - s]);
                for (t, v) in t.iter_mut().zip([1.0, q.score[s] as f32, q.score[1 - s] as f32, a.yards as f32, b.yards as f32, a.pass as f32, a.rush as f32, b.away as f32 - a.away as f32, 100.0 * a.thirds[0] as f32 / a.thirds[1].max(1) as f32]) {
                    *t += v;
                }
            }
            let n = t[0].max(1.0);
            t[1..].iter_mut().enumerate().for_each(|(i, v)| if i != 6 { *v /= n });
            (c, t)
        }).collect();
        all.sort_by(|a, b| (b.1[1] - b.1[2]).total_cmp(&(a.1[1] - a.1[2])));
        let words = ["POINTS", "POINTS ALLOWED", "YARDS", "YARDS ALLOWED", "PASSING", "RUNNING", "TURNOVERS +/-", "THIRD DOWN %"];
        let cw = (w - 330.0) / 8.0;
        words.iter().enumerate().for_each(|(j, t)| {
            p.t(Face::Mono, 10.0, t, x + 330.0 + j as f32 * cw, y + 4.0, DIM);
        });
        let one = ((h - 24.0) / all.len() as f32).clamp(50.0, 92.0);
        let shown = ((h - 24.0) / one + 0.01) as usize;
        let first = self.from(all.len(), shown);
        self.more_(p, all.len(), first, shown, x + w + 10.0, y + 24.0, h - 24.0);
        for (i, (c, t)) in all.iter().skip(first).take(shown).enumerate() {
            let y = y + 24.0 + i as f32 * one;
            let lit = p.row(Do::Open(Page::Team(*c)), x, y, w, one - 6.0, i % 2 == 0);
            let ink = if lit { INK } else { BONE };
            let m = y + (one - 6.0) * 0.5;
            p.logo(*c, x + 50.0, m, one * 0.66);
            p.fit(Face::Wide, 16.0, name(*c), x + 100.0, m, 210.0, ink);
            for j in 0..8 {
                let v = t[j + 1];
                p.t(Face::Big, 24.0, &if j == 6 { format!("{v:+.0}") } else if j < 2 { format!("{v:.1}") } else { format!("{v:.0}") }, x + 330.0 + j as f32 * cw, m, ink);
            }
        }
    }

    // ---- Standings ----
    fn standings(&mut self, p: &mut P, l: &League) {
        let gap = 28.0;
        let w = (p.w - 2.0 * EDGE - gap) * 0.5;
        let bottom = p.h - 72.0;
        let cut = l.rules.cut();
        let seeds: Vec<u8> = self.known.seeds.iter().flatten().copied().collect();
        // Two columns: the halves, or the only table and what is below it, or its divisions here and there.
        let many = l.rules.divisions as usize;
        let parts: Vec<Vec<(String, Vec<Row>, usize)>> = if many == 1 {
            (0..2).map(|h| vec![self.part_of(l, h)]).collect()
        } else {
            let of = |h: usize, d: usize| (l.called(h, Some(d)), self.known.table.iter().filter(|r| l.half(r.club) == h && l.division(r.club) == d).copied().collect::<Vec<Row>>(), 0);
            if l.rules.halves == 2 { (0..2).map(|h| (0..many).map(|d| of(h, d)).collect()).collect() } else { (0..2).map(|c| (0..many).filter(|d| (d * 2 / many) == c || many % 2 == 1 && *d == many / 2 && c == 0).filter(|d| !(many % 2 == 1 && *d == many / 2 && c == 1)).map(|d| of(0, d)).collect()).collect() }
        };
        let (blocks, rows) = parts.iter().map(|c| (c.len(), c.iter().map(|b| b.1.len()).sum::<usize>())).fold((0, 0), |a, b| (a.0.max(b.0), a.1.max(b.1)));
        let head = if blocks > 1 { 46.0 } else { 62.0 };
        let one = ((bottom - TOP - head * blocks as f32 - 24.0) / rows as f32).min(96.0);
        let u = (one / 96.0).max(0.62);
        let space = if one < 70.0 { 4.0 } else { 8.0 };
        for (h, col) in parts.into_iter().enumerate() {
            let x = EDGE + h as f32 * (w + gap);
            let mut top = TOP;
            for (b, (what, rows, first)) in col.into_iter().enumerate() {
                p.head(&what, x, top + 10.0, w);
                let at = [0.44, 0.51, 0.58, 0.635, 0.745, 0.835, 0.93].map(|u| x + u * w);
                for (i, word) in ["W", "L", "T", "PCT", "FOR", "AGST", "RUN"].into_iter().enumerate() {
                    p.t(Face::Mono, 11.0, word, at[i], top + head - 16.0, DIM);
                }
                top += head;
                for (i, r) in rows.iter().enumerate() {
                    let y = top + i as f32 * one + if many == 1 && first < cut && first + i >= cut { 22.0 } else { 0.0 };
                    let from = p.out.len();
                    let high = one - space;
                    let lit = p.place(Do::Open(Page::Team(r.club)), x, y, w, high);
                    p.rect(x, y, w, high, if lit { ROW } else if l.you == Some(r.club) { LINE } else { PANEL }, 1.0);
                    p.rect(x, y, 8.0, high, color(r.club), 1.0);
                    let m = y + high * 0.5;
                    let inside = seeds.contains(&r.club);
                    p.t(Face::Big, 30.0 * u, &(first + i + 1).to_string(), x + 26.0, m, if inside { LIT } else { DIM });
                    p.logo(r.club, x + 94.0, m, high * if one < 70.0 { 0.88 } else { 0.75 });
                    let word = match self.known.fates[r.club as usize] { Some(true) if one < 60.0 => "IN", Some(true) => "CLINCHED", Some(false) => "OUT", None if one < 60.0 => "", None => "NOT DECIDED" };
                    if one < 60.0 {
                        p.fit(Face::Wide, 14.0, name(r.club), x + 142.0, m, w * 0.44 - if word.is_empty() { 152.0 } else { 184.0 }, if lit { LIT } else { BONE });
                        p.right(Face::Bold, 10.0, word, at[0] - 14.0, m, if word == "IN" { LIT } else { DIM });
                    } else {
                        p.fit(Face::Wide, 17.0, name(r.club), x + 142.0, m - 10.0, w * 0.44 - 160.0, if lit { LIT } else { BONE });
                        p.t(Face::Mono, 11.0, word, x + 142.0, m + 16.0, DIM);
                    }
                    let run = if r.streak == 0 { "-".into() } else { format!("{}{}", if r.streak > 0 { "W" } else { "L" }, r.streak.abs()) };
                    for (j, t) in [r.won.to_string(), r.lost.to_string(), r.tied.to_string(), format!("{:.3}", r.rate()), r.made.to_string(), r.allowed.to_string(), run].into_iter().enumerate() {
                        p.t(if j < 2 { Face::Big } else { Face::Mono }, if j < 2 { 26.0 * u.max(0.75) } else { 13.0 }, &t, at[j], m, BONE);
                    }
                    p.comes(from, x, y, w, high, 0.03 * (i + b * 4 + 4 * h) as f32, LIT);
                    if many == 1 && first + i + 1 == cut && i + 1 < rows.len() {
                        let y = y + one + 11.0 - space;
                        p.rect(x, y, w, 2.0, LIT, 1.0);
                        let t = "TEAMS ABOVE THIS LINE MAKE THE PLAYOFFS";
                        let tw = p.wide(Face::Bold, 10.0, t) + 24.0;
                        p.rect(x + w - tw, y - 7.0, tw, 16.0, INK, 1.0);
                        p.right(Face::Bold, 10.0, t, x + w - 6.0, y + 1.0, LIT);
                    }
                }
                top += rows.len() as f32 * one;
            }
        }
        // Who has won it before, if there is room for them (else they are in the record books alone).
        let y = TOP + head * blocks as f32 + rows as f32 * one + 60.0;
        if y + 172.0 > bottom {
            return;
        }
        p.head("CHAMPIONS", EDGE, y, p.w - 2.0 * EDGE);
        if l.past.is_empty() {
            p.t(Face::Mono, 13.0, "NO CHAMPIONS YET.", EDGE, y + 40.0, DIM);
        }
        let one = 190.0;
        for (i, s) in l.past.iter().rev().take(((p.w - 2.0 * EDGE) / one) as usize).enumerate() {
            let x = EDGE + i as f32 * one;
            let lit = p.place(Do::Open(Page::Team(s.champion)), x, y + 22.0, one - 10.0, 150.0);
            p.rect(x, y + 22.0, one - 10.0, 150.0, if lit { ROW } else { PANEL }, 1.0);
            p.logo(s.champion, x + (one - 10.0) * 0.5, y + 76.0, 80.0);
            p.center(Face::Bold, 12.0, name(s.champion), x + (one - 10.0) * 0.5, y + 132.0, BONE);
            p.center(Face::Mono, 11.0, &format!("SEASON {}", s.year), x + (one - 10.0) * 0.5, y + 154.0, DIM);
        }
    }

    // ---- Media ----
    fn media(&mut self, p: &mut P, l: &League) {
        let (x, w) = (EDGE, p.w - 2.0 * EDGE);
        let sub = self.sub() as usize;
        p.tabs(&[("NEWS", Do::Sub(0)), ("SOCIAL", Do::Sub(1)), ("INTERVIEWS", Do::Sub(2)), ("OUTLETS", Do::Sub(3)), ("CHANNELS", Do::Sub(4)), ("TRANSACTIONS", Do::Sub(5))], sub, x, TOP, 38.0, 13.0);
        p.rule(x, TOP + 38.0, w);
        let (y, h) = (TOP + 54.0, p.h - 72.0 - TOP - 54.0);
        match sub {
            0 | 1 => {
                let left = w * 0.64;
                self.stories(p, sub == 1, x, y, left, h);
                let (rx, rw) = (x + left + 28.0, w - left - 28.0);
                p.head("LATEST TRANSACTIONS", rx, y + 10.0, rw);
                let mut yy = y + 40.0;
                for t in l.wire.iter().rev().filter(|t| t.kind != Kind::Result).take(40) {
                    if yy + 40.0 > y + h {
                        break;
                    }
                    p.t(Face::Bold, 10.0, t.kind.name(), rx, yy, if matches!(t.kind, Kind::Hurt | Kind::Fired | Kind::Cut) { RED } else { LIT });
                    yy = p.para(Face::Mono, 12.0, &t.text, rx, yy + 20.0, rw, 3, BONE) + 12.0;
                }
            }
            5 => self.wire(p, l, x, y, w, h),
            2 => self.talks(p, l, x, y, w, h),
            3 => {
                let list: Vec<_> = margins::league::press::outlets().collect();
                let (cw, one) = ((w - 40.0) / 3.0, (h / 6.0).min(110.0));
                for (i, (n, beat, tone)) in list.into_iter().enumerate() {
                    let (cx, cy) = (x + (i % 3) as f32 * (cw + 20.0), y + (i / 3) as f32 * one);
                    p.rect(cx, cy, cw, one - 12.0, PANEL, 1.0);
                    p.rect(cx, cy, 6.0, one - 12.0, if tone == Tone::Scornful { RED } else { BONE }, 1.0);
                    p.t(Face::Wide, 16.0, n, cx + 26.0, cy + (one - 12.0) * 0.36, BONE);
                    p.t(Face::Mono, 12.0, &format!("{beat} / {}", if tone == Tone::Scornful { "OPINIONATED" } else { "ANALYTICAL" }), cx + 26.0, cy + (one - 12.0) * 0.70, DIM);
                }
            }
            _ => {
                // (Room for them: nothing is behind it yet.)
                p.panel(x, y, w, 220.0);
                p.t(Face::Big, 44.0, "BROADCAST CHANNELS", x + 40.0, y + 60.0, BONE);
                p.para(Face::Mono, 14.0, "Coming later: broadcast channels with their own logos and scoreboards that you can edit.", x + 40.0, y + 110.0, w * 0.6, 4, DIM);
                p.right(Face::Bold, 16.0, "SOON", x + w - 40.0, y + 60.0, LIT);
                for i in 0..4 {
                    let cw = (w - 60.0) / 4.0;
                    let cx = x + i as f32 * (cw + 20.0);
                    p.frame(cx, y + 244.0, cw, 200.0, 1.4, LINE);
                    p.plus(cx + cw * 0.5, y + 344.0);
                    p.center(Face::Mono, 12.0, &format!("CHANNEL {}", i + 1), cx + cw * 0.5, y + 410.0, LINE);
                }
            }
        }
    }

    #[allow(clippy::too_many_arguments)]
    fn talks(&mut self, p: &mut P, l: &League, x: f32, y: f32, w: f32, h: f32) {
        let list = std::mem::take(&mut self.known.said);
        let side = w * 0.42;
        let pick = self.story.unwrap_or(0) as usize;
        if list.is_empty() {
            p.t(Face::Mono, 13.0, "NO INTERVIEWS YET. THEY APPEAR AFTER GAMES.", x, y + 20.0, DIM);
        }
        for (g, word) in ["AFTER GOOD GAMES", "AFTER BAD GAMES"].into_iter().enumerate() {
            let cx = x + g as f32 * (side * 0.5 + 6.0);
            let cw = side * 0.5 - 6.0;
            p.head(word, cx, y + 10.0, cw);
            let one = 84.0;
            for (i, (k, s)) in list.iter().enumerate().filter(|s| s.1.good == (g == 0)).take(((h - 30.0) / one) as usize).enumerate() {
                let y = y + 30.0 + i as f32 * one;
                let q = l.p(s.uid);
                let lit = p.place(Do::Story(k as u16), cx, y, cw, one - 8.0);
                let own = k == pick;
                p.rect(cx, y, cw, one - 8.0, if lit { LIT } else if own { BONE } else { PANEL }, 1.0);
                let (ink, dim) = if lit || own { (INK, INK) } else { (BONE, DIM) };
                p.rect(cx, y, 5.0, one - 8.0, q.club.map_or(DIM, color), 1.0);
                p.fit(Face::Bold, 14.0, &q.brief(), cx + 18.0, y + 20.0, cw - 80.0, ink);
                p.right(Face::Mono, 11.0, q.pos.short(), cx + cw - 12.0, y + 20.0, dim);
                p.para(Face::Mono, 11.0, &s.why.to_uppercase(), cx + 18.0, y + 42.0, cw - 30.0, 2, dim);
            }
        }
        if let Some(s) = list.get(pick) {
            let (tx, tw) = (x + side + 28.0, w - side - 28.0);
            p.panel(tx, y, tw, h);
            let q = l.p(s.uid);
            let c = q.club.unwrap_or(0);
            p.rect(tx, y, tw, 6.0, color(c), 1.0);
            self.face(p, l, s.uid, if s.good { crate::pilot::GOOD } else { crate::pilot::BAD }, [tx + 24.0, y + 28.0, 210.0, 230.0]);
            p.t(Face::Wide, 24.0, &q.name(), tx + 262.0, y + 54.0, BONE);
            p.t(Face::Mono, 13.0, &format!("{} / {} #{}", q.pos.name(), name(c), q.number), tx + 262.0, y + 88.0, DIM);
            p.t(Face::Mono, 12.0, &format!("{} / {}", q.nature().name, margins::league::notebook::sounds(q.voice())), tx + 262.0, y + 112.0, DIM);
            if let Some(g) = l.game(s.game) && let Some(r) = &g.played {
                p.t(Face::Bold, 13.0, &format!("{} {}, {} {}", name(g.home), r.score[0], name(g.away), r.score[1]), tx + 262.0, y + 144.0, BONE);
            }
            p.button(Do::Open(Page::Person(s.uid)), "PLAYER PAGE", tx + 262.0, y + 200.0, 220.0, 40.0, false);
            let mut yy = y + 292.0;
            for a in &s.asked {
                if yy + 80.0 > y + h {
                    break;
                }
                p.t(Face::Bold, 11.0, &format!("{} / {}", a.by.to_uppercase(), a.from), tx + 24.0, yy, DIM);
                yy = p.para(Face::Mono, 13.0, &a.q, tx + 24.0, yy + 22.0, tw - 48.0, 3, DIM);
                yy = p.para(Face::Bold, 14.0, &a.a, tx + 24.0, yy + 4.0, tw - 48.0, 4, BONE) + 16.0;
            }
        }
        self.known.said = list;
    }

    // ---- The office: the league itself ----
    fn rooms(&mut self, p: &mut P, l: &League) {
        let (x, w) = (EDGE, p.w - 2.0 * EDGE);
        let sub = self.sub() as usize;
        p.tabs(&[("TIME AND TEAM", Do::Sub(0)), ("RULES", Do::Sub(1))], sub, x, TOP, 38.0, 13.0);
        p.rule(x, TOP + 38.0, w);
        let y = TOP + 64.0;
        match sub {
            0 => {
                let cw = (w * 0.76).min(1080.0);
                p.head(if l.is_live() { "LIVE CLOCK" } else { "ADVANCE TIME" }, x, y, cw);
                let about = if l.is_live() { format!("This league runs on a live clock, also while the game is closed. Between games a day goes by at {}. Games are always played at normal speed.", margins::league::live::called(l.rules.live).to_lowercase().replace("real time", "normal speed")) } else { "All teams are run by the computer: games, signings, trades, coaches, contracts and the draft. Time stops when you have a decision to make, or when you stop it.".into() };
                p.para(Face::Mono, 13.0, &about, x, y + 34.0, cw, 4, DIM);
                if l.is_live() {
                    self.ticks(p, l, x, y + 122.0, 440.0, 56.0);
                } else {
                    self.clock_row(p, l, x, y + 130.0, cw);
                }
                p.head("YOUR TEAM", x, y + 230.0, cw);
                p.para(Face::Mono, 13.0, "Choose a team to run. You can switch to another one at any time, or run none and only watch.", x, y + 264.0, cw, 3, DIM);
                let n = l.clubs.len();
                let cols = if n > 8 { 8 } else { 4 };
                let one = (cw - 10.0 * (cols - 1) as f32) / cols as f32;
                let tall = if n > 16 { 88.0 } else { 118.0 };
                for c in 0..n as u8 {
                    let (cx, cy) = (x + (c as usize % cols) as f32 * (one + 10.0), y + 316.0 + (c as usize / cols) as f32 * (tall + 10.0));
                    let own = l.you == Some(c);
                    let lit = p.place(if own { Do::Open(Page::Team(c)) } else { Do::Take(c) }, cx, cy, one, tall);
                    p.rect(cx, cy, one, tall, if lit { LIT } else if own { BONE } else { PANEL }, 1.0);
                    p.logo(c, cx + one * 0.5, cy + tall * 0.41, tall * 0.61);
                    p.center(Face::Bold, 11.0, name(c), cx + one * 0.5, cy + tall - 16.0, if lit || own { INK } else { BONE });
                }
                if l.you.is_some() {
                    let d = Do::Leave;
                    p.button(d, if self.sure == Some(d) { "CONFIRM?" } else { "STOP RUNNING THIS TEAM" }, x, y + 328.0 + n.div_ceil(cols) as f32 * (tall + 10.0), 300.0, 44.0, false);
                }
            }
            _ => {
                let bottom = p.h - 72.0;
                let left = w * 0.72;
                self.dials(p, &l.rules, Some(l), x, y - 8.0, left, bottom - y + 8.0);
                let (x, w) = (x + left + 28.0, w - left - 28.0);
                p.head("CHANGING LEAGUE RULES", x, y, w);
                p.para(Face::Mono, 12.0, if l.between() { "You can change the rules now, because it is the offseason. Rules marked PERMANENT can't be changed. The owners vote on the salary cap once a year." } else { "During a season you can only change rules marked ANY TIME. The owners vote on the salary cap once a year." }, x, y + 32.0, w, 8, DIM);
                p.head("RULE CHANGES SO FAR", x, y + 200.0, w);
                let mut yy = y + 236.0;
                for t in l.wire.iter().rev().filter(|t| t.kind == Kind::Rule).take(12) {
                    p.t(Face::Mono, 11.0, &format!("SEASON {}", t.year), x, yy, DIM);
                    yy = p.para(Face::Mono, 12.0, &t.text, x, yy + 22.0, w, 3, BONE) + 14.0;
                }
            }
        }
    }

    // ---- What has been ----
    fn history(&mut self, p: &mut P, l: &League) {
        let (x, w) = (EDGE, p.w - 2.0 * EDGE);
        let sub = self.sub() as usize;
        p.tabs(&[("GAMES", Do::Sub(0)), ("SEASONS", Do::Sub(1)), ("HALL OF FAME", Do::Sub(2))], sub, x, TOP, 38.0, 13.0);
        p.rule(x, TOP + 38.0, w);
        let y = TOP + 64.0;
        if sub == 0 {
            // The last one first.
            let mut all: Vec<&Game> = l.games.iter().filter(|g| g.played.is_some()).collect();
            all.sort_by_key(|g| std::cmp::Reverse((g.week, g.day, g.id)));
            let one = 84.0;
            let shown = ((p.h - 72.0 - y) / one) as usize;
            let first = self.from(all.len(), shown);
            for (i, g) in all.iter().skip(first).take(shown).enumerate() {
                let y = y + i as f32 * one;
                let Some(q) = &g.played else { continue };
                let lit = p.place(Do::Open(Page::Game(g.id)), x, y, w - 14.0, one - 10.0);
                p.rect(x, y, w - 14.0, one - 10.0, if lit { LIT } else { PANEL }, 1.0);
                let (ink, dim) = if lit { (INK, INK) } else { (BONE, DIM) };
                let m = y + (one - 10.0) * 0.5;
                p.t(Face::Mono, 12.0, &format!("SEASON {} / {}", l.year, week_name(g.week)), x + 24.0, m, dim);
                let mid = x + w * 0.5;
                p.logo(g.home, mid - 400.0, m, 52.0);
                p.t(Face::Wide, 17.0, name(g.home), mid - 362.0, m, ink);
                p.right(Face::Big, 34.0, &q.score[0].to_string(), mid - 26.0, m, ink);
                p.center(Face::Big, 26.0, "-", mid, m, dim);
                p.t(Face::Big, 34.0, &q.score[1].to_string(), mid + 26.0, m, ink);
                p.right(Face::Wide, 17.0, name(g.away), mid + 362.0, m, ink);
                p.logo(g.away, mid + 400.0, m, 52.0);
                p.right(Face::Mono, 12.0, if q.real { "PLAYED IN 3D" } else { "QUICK SIM" }, x + w - 40.0, m, dim);
            }
            if all.is_empty() {
                p.t(Face::Mono, 13.0, "NO GAMES PLAYED THIS SEASON.", x, y + 20.0, DIM);
            }
            self.more_(p, all.len(), first, shown, x + w, y, p.h - 72.0 - y);
            return;
        }
            if sub == 2 {
                return self.fame(p, l, None, x, y, w, p.h - 72.0 - y);
            }
            p.head("SEASON HISTORY", x, y, w);
            let one = 74.0;
            let shown = ((p.h - 72.0 - y - 26.0) / one) as usize;
            let first = self.from(l.past.len(), shown);
            for (i, s) in l.past.iter().rev().skip(first).take(shown).enumerate() {
                let y = y + 26.0 + i as f32 * one;
                p.rect(x, y, w, one - 6.0, PANEL, 1.0);
                p.rect(x, y, 8.0, one - 6.0, color(s.champion), 1.0);
                let m = y + (one - 6.0) * 0.5;
                p.t(Face::Big, 26.0, &format!("SEASON {}", s.year), x + 28.0, m, BONE);
                p.logo(s.champion, x + 240.0, m, 56.0);
                p.t(Face::Bold, 14.0, name(s.champion), x + 280.0, m - 10.0, LIT);
                p.t(Face::Mono, 11.0, &format!("BEAT THE {}", name(s.second)), x + 280.0, m + 12.0, DIM);
                let cw = (w - 540.0) / 4.0;
                for (j, (what, u)) in s.honors.iter().enumerate().take(4).filter(|h| h.1.1 != 0) {
                    let cx = x + 530.0 + j as f32 * cw;
                    let lit = p.place(Do::Open(Page::Person(*u)), cx, y + 6.0, cw - 10.0, one - 18.0);
                    if lit {
                        p.rect(cx, y + 6.0, cw - 10.0, one - 18.0, LIT, 1.0);
                    }
                    p.fit(Face::Mono, 10.0, what, cx + 10.0, m - 11.0, cw - 26.0, if lit { INK } else { DIM });
                    p.fit(Face::Bold, 14.0, &l.p(*u).name(), cx + 10.0, m + 11.0, cw - 26.0, if lit { INK } else { BONE });
                }
            }
            if l.past.is_empty() {
                p.t(Face::Mono, 13.0, "NO FINISHED SEASONS YET.", x, y + 44.0, DIM);
            }
            self.more_(p, l.past.len(), first, shown, x + w, y + 26.0, p.h - 72.0 - y - 26.0);
    }

    // ---- One game ----
    fn game(&mut self, p: &mut P, l: &League, id: u32) {
        let (x, w) = (EDGE, p.w - 2.0 * EDGE);
        let Some(g) = l.game(id) else {
            p.t(Face::Mono, 14.0, "THIS GAME IS FROM ANOTHER SEASON.", x, TOP + 30.0, DIM);
            return;
        };
        let bottom = p.h - 72.0;
        let h = 190.0;
        let mid = x + w * 0.5;
        let air = l.on_air(id);
        for (i, c) in g.clubs().into_iter().enumerate() {
            let cx = if i == 0 { x } else { mid };
            p.rect(cx, TOP, w * 0.5, h, color(c), 1.0);
            p.rect(cx, TOP + h - 8.0, w * 0.5, 8.0, second(c), 1.0);
            let ink = on(color(c));
            let lx = if i == 0 { x + 110.0 } else { x + w - 110.0 };
            p.logo(c, lx, TOP + h * 0.5, 160.0);
            let r = self.known.table.iter().find(|r| r.club == c).copied().unwrap_or_default();
            let big = g.played.as_ref().map(|q| q.score[i]).or(air.map(|a| a.stands().score[i])).map_or(String::new(), |s| s.to_string());
            if i == 0 {
                p.t(Face::Mono, 13.0, &CLUBS[c as usize].town, x + 214.0, TOP + 54.0, ink);
                p.t(Face::Big, 44.0, name(c), x + 214.0, TOP + 96.0, ink);
                p.t(Face::Bold, 14.0, &r.text(), x + 214.0, TOP + 144.0, ink);
                p.right(Face::Big, 92.0, &big, mid - 90.0, TOP + h * 0.5, ink);
            } else {
                p.right(Face::Mono, 13.0, &CLUBS[c as usize].town, x + w - 214.0, TOP + 54.0, ink);
                p.right(Face::Big, 44.0, name(c), x + w - 214.0, TOP + 96.0, ink);
                p.right(Face::Bold, 14.0, &r.text(), x + w - 214.0, TOP + 144.0, ink);
                p.t(Face::Big, 92.0, &big, mid + 90.0, TOP + h * 0.5, ink);
            }
        }
        p.rect(mid - 56.0, TOP + 40.0, 112.0, h - 80.0, INK, 1.0);
        match air.map(|a| super::live::when(&a.stands())) {
            Some(t) => {
                let (a, b) = t.split_once(' ').unwrap_or((&t, ""));
                p.center(Face::Big, 30.0, a, mid, TOP + h * 0.5 - 22.0, LIT);
                p.center(Face::Bold, 18.0, b, mid, TOP + h * 0.5 + 6.0, BONE);
                super::live::dot(p, mid, TOP + 52.0, self.clock);
            }
            None => p.center(Face::Big, 34.0, if g.played.is_some() { "FINAL" } else { "VS" }, mid, TOP + h * 0.5 - 10.0, LIT),
        }
        p.center(Face::Mono, 10.0, &format!("{} / {}", margins::league::week_short(g.week), day_of(g)), mid, TOP + h * 0.5 + 28.0, BONE);
        let y = TOP + h + 14.0;
        let so_far = air.map(|a| super::live::so_far(l, g, a));
        let y = match air {
            Some(a) => {
                self.on_now(p, l, g, a, x, y, w);
                y + 136.0
            }
            None => y,
        };
        let Some(q) = g.played.as_ref().or(so_far.as_ref()) else {
            // Before it: what there is to do, and what is written about it.
            let yours = l.you.is_some_and(|c| g.has(c));
            let mut bx = x;
            if l.is_live() {
                self.ways_in(p, l, g, x, y, 484.0, 48.0);
            } else {
                if yours {
                    p.button(Do::Play(g.id), "PLAY IT", bx, y, 230.0, 48.0, true);
                    bx += 242.0;
                }
                p.button(Do::Watch(g.id), "SPECTATE", bx, y, 230.0, 48.0, !yours);
                p.button(Do::Sim(g.id), "QUICK SIM", bx + 242.0, y, 230.0, 48.0, false);
            }
            let o = l.odds(g.home, g.away);
            let (ox, ow) = (bx + 510.0, x + w - bx - 510.0);
            p.t(Face::Mono, 11.0, &format!("{} {}%", name(g.home), (o.home * 100.0).round()), ox, y + 12.0, BONE);
            p.right(Face::Mono, 11.0, &format!("{}% {}", (100.0 - 100.0 * o.home).round(), name(g.away)), ox + ow, y + 12.0, BONE);
            p.rect(ox, y + 28.0, ow * o.home, 14.0, color(g.home), 1.0);
            p.rect(ox + ow * o.home + 4.0, y + 28.0, ow * (1.0 - o.home) - 4.0, 14.0, color(g.away), 1.0);
            let y = y + 70.0;
            let left = w * 0.56;
            p.head("PREGAME COVERAGE", x, y + 6.0, left);
            let known = std::mem::replace(&mut self.known.news, margins::league::press::about(l, g, false).into_iter().filter(|s| s.tone != Tone::Viral).collect());
            self.stories(p, false, x, y + 28.0, left, bottom - y - 28.0);
            self.known.news = known;
            let (rx, rw) = (x + left + 28.0, w - left - 28.0);
            p.head("PLAYERS TO WATCH", rx, y + 6.0, rw);
            for (i, c) in g.clubs().into_iter().enumerate() {
                let mut men: Vec<&Person> = l.club(c).sheet.iter().map(|u| l.p(*u)).collect();
                men.sort_by_cached_key(|q| std::cmp::Reverse(worth(l, q)));
                let cx = rx + i as f32 * (rw * 0.5 + 6.0);
                let cw = rw * 0.5 - 6.0;
                for (j, m) in men.iter().take(5).enumerate() {
                    let y = y + 30.0 + j as f32 * 66.0;
                    if y + 58.0 > bottom {
                        break;
                    }
                    let lit = p.place(Do::Open(Page::Person(m.uid)), cx, y, cw, 58.0);
                    p.rect(cx, y, cw, 58.0, if lit { LIT } else { PANEL }, 1.0);
                    p.rect(cx, y, 6.0, 58.0, color(c), 1.0);
                    let (ink, dim) = if lit { (INK, INK) } else { (BONE, DIM) };
                    p.t(Face::Big, 28.0, &worth(l, m).to_string(), cx + 20.0, y + 29.0, ink);
                    p.fit(Face::Bold, 14.0, &m.brief(), cx + 66.0, y + 20.0, cw - 80.0, ink);
                    p.t(Face::Mono, 11.0, &format!("{} / {}", m.pos.short(), m.kind()), cx + 66.0, y + 40.0, dim);
                }
            }
            return;
        };
        let sub = (self.sub() as usize).min(if air.is_some() { 1 } else { 3 });
        let tabs = [("BOX SCORE", Do::Sub(0)), ("PLAY BY PLAY", Do::Sub(1)), ("ARTICLES", Do::Sub(2)), ("INTERVIEWS", Do::Sub(3))];
        p.tabs(&tabs[..if air.is_some() { 2 } else { 4 }], sub, x, y, 38.0, 13.0);
        if air.is_some() {
            if self.others(p, l, id, x + 340.0, y - 6.0, w - 340.0) {}
        } else {
            p.right(Face::Mono, 11.0, if q.real { "PLAYED IN 3D" } else if l.is_live() { "LIVE SIM" } else { "QUICK SIM" }, x + w, y + 20.0, DIM);
        }
        p.rule(x, y + 38.0, w);
        let (y, h) = (y + 52.0, bottom - y - 52.0);
        match sub {
            0 => {
                let left = w * 0.30;
                // By quarter, then by the numbers.
                let quarters = quarters(&q.snaps);
                for j in 0..4 {
                    p.t(Face::Mono, 11.0, &format!("Q{}", j + 1), x + 90.0 + j as f32 * 62.0, y + 8.0, DIM);
                }
                for (i, c) in g.clubs().into_iter().enumerate() {
                    let yy = y + 38.0 + i as f32 * 34.0;
                    p.t(Face::Bold, 14.0, short(c), x, yy, BONE);
                    for j in 0..4 {
                        let v = quarters[j][i] - if j > 0 { quarters[j - 1][i].min(quarters[j][i]) } else { 0 };
                        p.t(Face::Mono, 14.0, &v.to_string(), x + 90.0 + j as f32 * 62.0, yy, BONE);
                    }
                    p.t(Face::Big, 22.0, &q.score[i].to_string(), x + 350.0, yy, LIT);
                }
                let [a, b] = q.totals;
                let rows = [("YARDS", a.yards as f32, b.yards as f32), ("PASSING", a.pass as f32, b.pass as f32), ("RUNNING", a.rush as f32, b.rush as f32), ("FIRST DOWNS", a.firsts as f32, b.firsts as f32), ("THIRD DOWN %", 100.0 * a.thirds[0] as f32 / a.thirds[1].max(1) as f32, 100.0 * b.thirds[0] as f32 / b.thirds[1].max(1) as f32), ("TURNOVERS", a.away as f32, b.away as f32), ("SACKED", a.sacked as f32, b.sacked as f32), ("FIELD GOALS", a.goals[0] as f32, b.goals[0] as f32), ("PUNTS", a.punts as f32, b.punts as f32)];
                for (i, (word, u, v)) in rows.into_iter().enumerate() {
                    let yy = y + 128.0 + i as f32 * 58.0;
                    if yy + 30.0 > y + h {
                        break;
                    }
                    p.t(Face::Bold, 14.0, &format!("{u:.0}"), x, yy, BONE);
                    p.center(Face::Mono, 11.0, word, x + left * 0.5, yy, DIM);
                    p.right(Face::Bold, 14.0, &format!("{v:.0}"), x + left, yy, BONE);
                    let s = if u + v > 0.0 { (u.max(0.0) / (u.max(0.0) + v.max(0.0)).max(0.1)).clamp(0.02, 0.98) } else { 0.5 };
                    p.rect(x, yy + 14.0, left * s, 8.0, color(g.home), 1.0);
                    p.rect(x + left * s + 3.0, yy + 14.0, left * (1.0 - s) - 3.0, 8.0, color(g.away), 1.0);
                }
                // Who did what.
                for (i, c) in g.clubs().into_iter().enumerate() {
                    let cw = (w - left - 72.0) * 0.5;
                    let cx = x + left + 36.0 + i as f32 * (cw + 36.0);
                    p.head(name(c), cx, y + 8.0, cw);
                    let mut men: Vec<(&u32, &Line)> = q.who[i].iter().filter_map(|u| q.lines.get_key_value(u)).filter(|m| m.1.games > 0).collect();
                    men.sort_by(|a, b| b.1.worth().total_cmp(&a.1.worth()));
                    let one = 48.0;
                    for (j, (u, a)) in men.iter().take(((h - 30.0) / one) as usize).enumerate() {
                        let yy = y + 30.0 + j as f32 * one;
                        let m = l.p(**u);
                        let lit = p.row(Do::Open(Page::Person(**u)), cx, yy, cw, one - 4.0, j % 2 == 0);
                        let (ink, dim) = if lit { (INK, INK) } else { (BONE, DIM) };
                        p.t(Face::Bold, 11.0, m.pos.short(), cx + 12.0, yy + 15.0, dim);
                        p.fit(Face::Bold, 14.0, &m.brief(), cx + 50.0, yy + 15.0, cw - 190.0, ink);
                        if **u == q.star || **u == q.goat {
                            p.right(Face::Bold, 10.0, if **u == q.star { "PLAYER OF THE GAME" } else { "WORST GAME" }, cx + cw - 12.0, yy + 15.0, if lit { INK } else if **u == q.star { LIT } else { RED });
                        }
                        p.fit(Face::Mono, 11.0, &margins::league::press::did(a).to_uppercase(), cx + 50.0, yy + 33.0, cw - 62.0, dim);
                    }
                }
            }
            1 => {
                let one = 34.0;
                let shown = (h / one) as usize;
                let n = q.snaps.len();
                let first = self.from(n, shown);
                for j in first..(first + shown).min(n) {
                    // (While it is on the latest is the first to be seen.)
                    let i = if air.is_some() { n - 1 - j } else { j };
                    let s = &q.snaps[i];
                    let yy = y + (j - first) as f32 * one;
                    let c = g.clubs()[s.side as usize & 1];
                    let weight = s.weight();
                    if j % 2 == 0 {
                        p.rect(x, yy, w - 14.0, one - 3.0, ROW, 0.45);
                    }
                    p.rect(x, yy, 6.0, one - 3.0, color(c), 1.0);
                    let m = yy + (one - 3.0) * 0.5;
                    if crate::recap::seen(s) {
                        let lit = p.place(Do::Again(id, i as u16), x + 6.0, yy, w - 20.0, one - 3.0);
                        if lit {
                            p.rect(x + 6.0, yy, w - 20.0, one - 3.0, LINE, 1.0);
                        }
                        p.right(Face::Bold, 11.0, if lit { "WATCH REPLAY" } else { "REPLAY" }, x + w - 110.0, m, if lit { LIT } else { DIM });
                    }
                    p.t(Face::Mono, 12.0, &format!("Q{} {}:{:02}", s.quarter, s.left as u32 / 60, s.left as u32 % 60), x + 20.0, m, DIM);
                    p.t(Face::Bold, 12.0, short(c), x + 130.0, m, BONE);
                    p.t(Face::Mono, 12.0, &match s.kick { Kick::Off | Kick::Onside => "KICKOFF".into(), Kick::Point | Kick::Two => "TRY".into(), _ => format!("{} & {} AT {}", ["1ST", "2ND", "3RD", "4TH"][(s.down as usize).clamp(1, 4) - 1], s.togo, spot(s.at)) }, x + 190.0, m, DIM);
                    p.fit(if weight > 1 { Face::Bold } else { Face::Mono }, 13.0, &tells(l, s), x + 430.0, m, w - 660.0, if weight > 2 { LIT } else { BONE });
                    p.right(Face::Mono, 12.0, &format!("{}-{}", s.score[0], s.score[1]), x + w - 30.0, m, DIM);
                }
                self.more_(p, n, first, shown, x + w, y, h);
            }
            2 => {
                let all = margins::league::press::about(l, g, true);
                let (loud, calm): (Vec<Story>, Vec<Story>) = all.into_iter().partition(|s| s.tone == Tone::Viral);
                let left = w * 0.62;
                let known = std::mem::replace(&mut self.known.news, calm);
                self.stories(p, false, x, y, left, h);
                self.known.news = known;
                let (rx, rw) = (x + left + 28.0, w - left - 28.0);
                p.head("ONLINE", rx, y + 8.0, rw);
                let mut yy = y + 38.0;
                for s in &loud {
                    p.t(Face::Bold, 12.0, s.outlet, rx, yy, LIT);
                    yy = p.para(Face::Mono, 13.0, &s.body, rx, yy + 24.0, rw, 4, BONE) + 16.0;
                }
                // What was written while it went on, the last of it first.
                p.head("POSTS DURING THE GAME", rx, yy + 8.0, rw);
                yy += 40.0;
                let Some(r) = &g.played else { return };
                let n = r.snaps.len();
                'all: for (k, s) in r.snaps.iter().enumerate().rev().filter(|x| x.1.weight() > 1 || x.0 + 1 == n || x.1.quarter < 3 && r.snaps[x.0 + 1].quarter >= 3) {
                    let ends = if k + 1 == n { Some(true) } else { (s.quarter < 3 && r.snaps[k + 1].quarter >= 3).then_some(false) };
                    let rests = ends.map_or(Vec::new(), |over| margins::league::crowd::rests(g.id, g.clubs(), s.score, over));
                    let about = margins::league::crowd::heard(l, g.id, g.clubs(), k, s);
                    for (i, post) in rests.iter().take(3).chain(about.iter().take(3)).enumerate() {
                        if yy + 60.0 > y + h {
                            break 'all;
                        }
                        p.t(Face::Bold, 12.0, post.handle, rx, yy, LIT);
                        if i == 0 {
                            p.right(Face::Mono, 11.0, &format!("Q{} {}:{:02}", s.quarter, s.left as u32 / 60, s.left as u32 % 60), rx + rw, yy, DIM);
                        }
                        yy = p.para(Face::Mono, 13.0, &post.text, rx, yy + 22.0, rw, 2, BONE) + 12.0;
                    }
                }
            }
            _ => {
                let known = std::mem::replace(&mut self.known.said, margins::league::talk::heard(l, g));
                self.talks(p, l, x, y, w, h);
                self.known.said = known;
            }
        }
    }
}

/// A play in a line.
pub fn tells(l: &League, s: &margins::league::record::Snap) -> String {
    // (And when the head coach would not have what the other one called.)
    if s.caller == 2 { format!("{} / CALLED BY THE HEAD COACH", told(l, s)) } else { told(l, s) }
}
fn told(l: &League, s: &margins::league::record::Snap) -> String {
    use margins::league::record::End;
    use margins::kicks;
    let n = |u: u32| if u == 0 { "SOMEBODY".to_string() } else { l.p(u).short().to_uppercase() };
    let by = if s.stop != 0 { format!(", STOPPED BY {}", n(s.stop)) } else { String::new() };
    // Kicks, and tries after a touchdown.
    match s.kick {
        Kick::No => {}
        Kick::Two => {
            let how = if s.pass { format!("{} TO {}", n(s.passer), n(s.ball)) } else { n(s.ball) };
            return if s.end == End::Touchdown { format!("{how} FOR TWO: IT IS GOOD") } else { format!("{how} FOR TWO: NO GOOD") };
        }
        _ => {
            let what = match s.kick { Kick::Punt => format!("{} PUNTS IT {}", n(s.ball), s.far), Kick::Goal => format!("{} FROM {}", n(s.ball), s.far), Kick::Point => format!("{} FOR THE EXTRA POINT", n(s.ball)), Kick::Onside => format!("{} KICKS IT SHORT", n(s.ball)), _ => format!("{} KICKS IT {}", n(s.ball), s.far) };
            let then = match s.end {
                End::Good => ": IT IS GOOD".into(),
                End::Missed => match s.off as u32 { kicks::POST => ": OFF THE POST".into(), kicks::SHORT => ": SHORT".into(), _ => ": WIDE".into() },
                End::Blocked => return format!("{}: BLOCKED BY {}", if s.kick == Kick::Punt { format!("{} PUNTS", n(s.ball)) } else { what }, n(s.other)),
                End::Fair => format!(", FAIR CATCH BY {}", n(s.other)),
                End::Downed => format!(", DOWN AT THE {}", (100 - s.at - s.far).max(1)),
                End::Touchback => ", TOUCHBACK".into(),
                End::Astray => ", OUT OF BOUNDS".into(),
                End::Ours => ", AND THEY GET IT BACK".into(),
                End::House => format!(". {} BRINGS IT ALL THE WAY BACK", n(s.other)),
                _ => format!(", {} BRINGS IT BACK {}{by}", n(s.other), s.yards),
            };
            return what + &then;
        }
    }
    match s.end {
        End::Touchdown if s.pass => format!("TOUCHDOWN: {} TO {}, {} YARDS", n(s.passer), n(s.ball), s.yards),
        End::Touchdown => format!("TOUCHDOWN: {} RUNS IT IN FROM {}", n(s.ball), s.yards),
        End::PickSix => format!("{} TAKES IT AWAY AND ALL THE WAY BACK", n(s.other)),
        End::Picked => format!("{} IS PICKED OFF BY {}", n(s.passer), n(s.other)),
        End::Lost => format!("{} LOSES THE BALL{}", n(s.ball), if s.other != 0 { format!(", KNOCKED OUT BY {}", n(s.other)) } else { String::new() }),
        End::Kept => format!("{} DROPS IT AND GETS IT BACK", n(s.ball)),
        End::Sack => format!("{} GOES DOWN FOR {}, SACKED BY {}", n(s.passer), s.yards.abs(), n(s.stop)),
        End::Incomplete if s.other != 0 => format!("{} FOR {}, KNOCKED AWAY BY {}", n(s.passer), n(s.ball), n(s.other)),
        End::Incomplete => format!("{} FOR {}, INCOMPLETE", n(s.passer), n(s.ball)),
        End::Dropped => format!("{} DROPS IT", n(s.ball)),
        End::Wide => format!("{} CATCHES IT OUT OF BOUNDS, INCOMPLETE", n(s.ball)),
        End::Safety => format!("SAFETY: {} BROUGHT DOWN AT HOME{by}", n(s.ball)),
        End::Flag => "A FLAG".into(),
        _ => {
            let how = if s.pass { format!("{} TO {} FOR {}", n(s.passer), n(s.ball), s.yards) } else { format!("{} RUNS FOR {}", n(s.ball), s.yards) };
            format!("{how}{}{}", if s.end == End::Out { ", OUT OF BOUNDS".into() } else { by }, if s.stopped { ". STOPPED ON FOURTH DOWN" } else if s.first { ". FIRST DOWN" } else { "" })
        }
    }
}
