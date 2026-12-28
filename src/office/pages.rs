//! The pages of franchise mode but for a person's own ([`super::person`]).

use super::{Do, Office, PACES, Page, SLOTS, TABS, chart};
use crate::kit::{BONE, C, DIM, Face, INK, LIME, LINE, PANEL, RED, ROW, mix, on};
use crate::pen::Pen;
use margins::league::fixture::Dressed;
use margins::league::people::{self, Line, Person, Pos, rating};
use margins::league::press::{Story, Tone, nick};
use margins::league::record::{quarters, spot};
use margins::league::staff::{MANAGER, ROLES, SPINE, dials};
use margins::league::{BENCH, CAMP, DAYS, DRAFT, DRESSED, FINAL, FREE, Game, HALVES, Kind, League, PLACES, REGULAR, Row, half, week_name};
use margins::stage::CLUBS;
use margins::traits;
use margins::wear;

pub type P<'a> = Pen<'a, Do>;

/// Where a page begins below the tabs and the ticker, and where it ends above the keys.
const TOP: f32 = 136.0;
const EDGE: f32 = 28.0;

pub fn color(c: u8) -> C {
    CLUBS[c as usize % CLUBS.len()].color
}
pub fn short(c: u8) -> &'static str {
    &CLUBS[c as usize % CLUBS.len()].short
}
pub fn name(c: u8) -> &'static str {
    &CLUBS[c as usize % CLUBS.len()].name
}

/// How good somebody looks from outside, as one number: what scouts say, not what is.
pub fn worth(l: &League, p: &Person) -> u32 {
    p.seen_overall(l.eyes()).round() as u32
}

pub fn tint(x: f32) -> C {
    if x < 70.0 { mix(RED, BONE, (x - 56.0) / 14.0) } else { mix(BONE, LIME, (x - 70.0) / 18.0) }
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
        let Some(l) = l.filter(|_| self.at != Page::Start) else {
            self.start(p, keys);
            return;
        };
        match self.at {
            Page::Person(u) => return self.person(p, l, u, keys),
            Page::Kit(c) => return self.uniform(p, l, c, keys),
            Page::Tab(0) => self.home(p, l),
            Page::Tab(1) => self.rankings(p, l),
            Page::Tab(2) => self.schedule(p, l),
            Page::Tab(3) => self.teams(p, l),
            Page::Tab(4) => self.stats(p, l),
            Page::Tab(5) => self.standings(p, l),
            Page::Tab(6) => self.people(p, l, false),
            Page::Tab(7) => self.people(p, l, true),
            Page::Tab(8) => self.media(p, l),
            Page::Tab(_) => self.rooms(p, l),
            Page::Game(id) => self.game(p, l, id),
            Page::Team(c) => self.team(p, l, c),
            Page::Draft => self.draft(p, l),
            Page::Start => {}
        }
        self.top(p, l, keys);
        self.foot(p, keys, &[]);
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
        p.cells(tx, y + 146.0, tw, 20.0, 40, done, LIME);
        p.right(Face::Big, 26.0, &format!("{:.0}%", done.min(1.0) * 100.0), tx + tw, y + 200.0, LIME);
        let one = (tw - 90.0) / parts.len() as f32;
        for (i, word) in parts.iter().enumerate() {
            let there = done + 0.02 > 0.06 + 0.94 * (i + 1) as f32 / parts.len() as f32;
            p.rect(tx + i as f32 * one, y + 194.0, 12.0, 12.0, if there { LIME } else { LINE }, 1.0);
            p.fit(Face::Mono, 11.0, word, tx + i as f32 * one + 20.0, y + 200.0, one - 26.0, if there { BONE } else { DIM });
        }
        p.t(Face::Mono, 11.0, "MARGINS / GARAGE", tx, y + h - 34.0, DIM);
    }

    fn top(&self, p: &mut P, l: &League, keys: bool) {
        p.rect(0.0, 0.0, p.w, 62.0, PANEL, 1.0);
        p.rule(0.0, 62.0, p.w);
        // When it is, on a block of its own.
        let when = if l.week <= REGULAR { format!("WEEK {}", l.week) } else { week_name(l.week) };
        let w = p.wide(Face::Big, 26.0, &when).max(110.0) + 142.0;
        p.rect(0.0, 0.0, w, 62.0, LIME, 1.0);
        p.t(Face::Bold, 11.0, &format!("SEASON {}", l.year), EDGE, 20.0, INK);
        p.t(Face::Bold, 11.0, DAYS[l.day as usize % 7], EDGE, 42.0, INK);
        p.t(Face::Big, 26.0, &when, 126.0, 31.0, INK);
        let own = if let Page::Tab(t) = self.at { t as usize } else { 99 };
        let list: Vec<(&str, Do)> = TABS.iter().enumerate().map(|(i, t)| (*t, Do::Open(Page::Tab(i as u8)))).collect();
        // (As large as there is room for.)
        let room = p.w - w - 260.0;
        let need: f32 = TABS.iter().map(|t| p.wide(Face::Bold, 13.0, t) + 30.0).sum();
        let size = (13.0 * room / need).clamp(9.0, 13.0).floor();
        p.tabs(&list, own, w + 18.0, 0.0, 62.0, size);
        let _ = keys;
        match l.you {
            Some(c) => {
                let lit = p.place(Do::Open(Page::Team(c)), p.w - 226.0, 6.0, 210.0, 50.0);
                if lit {
                    p.rect(p.w - 226.0, 6.0, 210.0, 50.0, ROW, 1.0);
                }
                p.logo(c, p.w - 48.0, 31.0, 44.0);
                p.right(Face::Bold, 12.0, short(c), p.w - 82.0, 22.0, BONE);
                p.right(Face::Mono, 10.0, "YOU RUN THEM", p.w - 82.0, 42.0, DIM);
            }
            None => {
                p.right(Face::Bold, 12.0, "WATCHING", p.w - EDGE, 22.0, BONE);
                p.right(Face::Mono, 10.0, "NO CLUB OF YOUR OWN", p.w - EDGE, 42.0, DIM);
            }
        }
        // The ticker: this week's games, then the last one's.
        p.rect(0.0, 63.0, p.w, 53.0, INK, 1.0);
        let mut x = EDGE;
        let one = 186.0;
        for back in 0..3u32 {
            let Some(week) = l.week.min(FINAL).checked_sub(back).filter(|w| *w > 0) else { break };
            if x + 60.0 > p.w {
                break;
            }
            p.t(Face::Bold, 10.0, &if back == 0 { "NOW".to_string() } else { format!("WK {week}") }, x, 90.0, if back == 0 { LIME } else { DIM });
            x += 54.0;
            for g in l.games.iter().filter(|g| g.week == week) {
                if x + one > p.w - 8.0 {
                    x = p.w;
                    break;
                }
                self.cell(p, g, x, 68.0, one - 8.0, 43.0);
                x += one;
            }
        }
        p.rule(0.0, 116.0, p.w);
    }

    /// A game in two lines.
    fn cell(&self, p: &mut P, g: &Game, x: f32, y: f32, w: f32, h: f32) {
        let lit = p.place(Do::Open(Page::Game(g.id)), x, y, w, h);
        p.rect(x, y, w, h, if lit { LIME } else { PANEL }, 1.0);
        for (i, c) in g.clubs().into_iter().enumerate() {
            let cy = y + h * (0.28 + 0.44 * i as f32);
            p.rect(x, y + h * 0.5 * i as f32, 4.0, h * 0.5, color(c), 1.0);
            let won = g.winner() == Some(c);
            let ink = if lit { INK } else if g.played.is_none() || won { BONE } else { DIM };
            p.t(Face::Bold, 11.0, short(c), x + 14.0, cy, ink);
            if let Some(r) = &g.played {
                p.right(Face::Bold, 12.0, &r.score[i].to_string(), x + w - 58.0, cy, ink);
            }
        }
        p.right(Face::Mono, 10.0, if g.played.is_some() { "FINAL" } else { day_of(g) }, x + w - 7.0, y + h * 0.5, if lit { INK } else { DIM });
    }

    // ---- Which league ----
    fn start(&mut self, p: &mut P, keys: bool) {
        let k = p.k;
        let since = p.since;
        crate::ui::banner(p.out, 216.0 * k, "FRANCHISE", "MARGINS / RUSSET", (p.w * k, p.h * k), k, since);
        let x = 280.0;
        let w = (p.w - x - 64.0).min(1500.0);
        p.t(Face::Big, 64.0, "A LEAGUE THAT RUNS BY ITSELF", x, 120.0, BONE);
        p.para(Face::Mono, 14.0, "Eight clubs, every move their own: line-ups, trades, contracts, sackings, the draft. Watch any game you like, let whole seasons go by, or take a club over whenever you want and give it back when you are done.", x, 186.0, w.min(980.0), 4, DIM);
        p.head("YOUR LEAGUES", x, 300.0, w);
        let (cw, h) = ((w - 40.0) / SLOTS as f32, 480.0);
        for i in 0..SLOTS {
            let from = p.out.len();
            let cx = x + i as f32 * (cw + 20.0);
            let y = 330.0;
            let there = self.slots.get(i).and_then(|s| s.as_ref());
            let d = if there.is_some() { Do::Load(i as u8) } else { Do::New(i as u8) };
            let lit = p.place(d, cx, y, cw, h);
            p.rect(cx, y, cw, h, if lit { LIME } else { PANEL }, 1.0);
            if !lit {
                p.frame(cx, y, cw, h, 1.4, LINE);
            }
            let (ink, dim) = if lit { (INK, INK) } else { (BONE, DIM) };
            p.t(Face::Mono, 12.0, &format!("{:02}", i + 1), cx + 28.0, y + 34.0, dim);
            match there {
                Some((year, week, you, past)) => {
                    p.t(Face::Big, 58.0, &format!("SEASON {year}"), cx + 28.0, y + 100.0, ink);
                    p.t(Face::Bold, 14.0, &week_name(*week), cx + 28.0, y + 158.0, ink);
                    p.t(Face::Mono, 12.0, &you.map_or("WATCHING".into(), |c| format!("YOU RUN THE {}", name(c))), cx + 28.0, y + 188.0, dim);
                    for (j, t) in past.iter().enumerate() {
                        p.t(Face::Mono, 12.0, t, cx + 28.0, y + 250.0 + 28.0 * j as f32, dim);
                    }
                    if let Some(c) = you {
                        p.logo(*c, cx + cw - 80.0, y + 90.0, 104.0);
                    }
                }
                None => {
                    p.t(Face::Big, 58.0, "NEW LEAGUE", cx + 28.0, y + 100.0, ink);
                    p.para(Face::Mono, 12.0, "One hundred and twenty who are there from the first day, everybody else made up. Season 1 starts on a Tuesday.", cx + 28.0, y + 160.0, cw - 56.0, 5, dim);
                }
            }
            p.comes(from, cx, y, cw, h, 0.10 + 0.07 * i as f32, LIME);
            if there.is_some() {
                let d = Do::Erase(i as u8);
                let sure = self.sure == Some(d);
                p.button(d, if sure { "SURE? IT IS GONE FOR GOOD" } else { "ERASE" }, cx, y + h + 14.0, cw, 42.0, false);
            }
        }
        self.foot(p, keys, &[]);
    }

    // ---- Home ----
    fn home(&mut self, p: &mut P, l: &League) {
        let bottom = p.h - 72.0;
        let side = (p.w * 0.205).clamp(300.0, 420.0);
        // The halves, one on each side.
        for h in 0..2 {
            let x = if h == 0 { EDGE } else { p.w - EDGE - side };
            let from = p.out.len();
            self.hunt(p, l, h, x, TOP, side, bottom - TOP);
            p.comes(from, x, TOP, side, bottom - TOP, 0.05 + 0.05 * h as f32, LIME);
        }
        let (x, w) = (EDGE + side + 24.0, p.w - 2.0 * (EDGE + side + 24.0));
        let from = p.out.len();
        self.big(p, l, x, TOP, w, 286.0);
        p.comes(from, x, TOP, w, 286.0, 0.0, BONE);
        // What goes on from here.
        let y = TOP + 300.0;
        self.clock_row(p, l, x, y, w);
        // The papers and the people.
        let y = y + 66.0;
        let left = (w * 0.60).round();
        let (sub, side_) = (self.sub() as usize, self.side() as usize);
        p.tabs(&[("NEWS", Do::Sub(0)), ("SOCIAL", Do::Sub(1)), ("TRANSACTIONS", Do::Sub(2))], sub, x, y, 38.0, 12.0);
        p.rule(x, y + 38.0, left);
        let room = bottom - y - 50.0;
        match sub {
            0 => self.stories(p, false, x, y + 50.0, left, room),
            1 => self.stories(p, true, x, y + 50.0, left, room),
            _ => self.wire(p, l, x, y + 50.0, left, room),
        }
        let (rx, rw) = (x + left + 24.0, w - left - 24.0);
        p.tabs(&[("PLAYERS OF THE WEEK", Do::Side(0)), ("INJURIES", Do::Side(1))], side_, rx, y, 38.0, 12.0);
        p.rule(rx, y + 38.0, rw);
        if side_ == 0 {
            self.best(p, l, rx, y + 50.0, rw, room);
        } else {
            self.hurt(p, l, None, rx, y + 50.0, rw, room);
        }
    }

    fn clock_row(&mut self, p: &mut P, l: &League, x: f32, y: f32, w: f32) {
        let next = if l.you.is_some() { "TO YOUR NEXT GAME" } else { "TO THE NEXT GAMES" };
        let run = if self.runs { "STOP" } else { "RUN BY ITSELF" };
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
            p.rect(px + i as f32 * each, y + 26.0 - 5.0 * i as f32, each - 4.0, 18.0 + 5.0 * i as f32, if lit { LIME } else if own { BONE } else { ROW }, 1.0);
        }
        p.t(Face::Mono, 10.0, PACES[self.pace as usize % 4].0, px, y + 8.0, DIM);
    }

    /// Who is still in it: a club each, with how it stands and whom it plays next.
    #[allow(clippy::too_many_arguments)]
    fn hunt(&mut self, p: &mut P, l: &League, h: usize, x: f32, y: f32, w: f32, high: f32) {
        p.head(HALVES[h], x, y + 10.0, w);
        let rows: Vec<Row> = self.known.table.iter().filter(|r| half(r.club) == h).copied().collect();
        let gap = 10.0;
        let one = ((high - 34.0) / rows.len() as f32 - gap).min(210.0);
        for (i, r) in rows.iter().enumerate() {
            let y = y + 34.0 + i as f32 * (one + gap);
            let d = Do::Open(Page::Team(r.club));
            let lit = p.place(d, x, y, w, one);
            p.rect(x, y, w, one, if lit { LIME } else { PANEL }, 1.0);
            p.rect(x, y, 8.0, one, color(r.club), 1.0);
            let (ink, dim) = if lit { (INK, INK) } else { (BONE, DIM) };
            let size = (one * 0.46).min(76.0);
            p.logo(r.club, x + 24.0 + size * 0.5, y + 16.0 + size * 0.5, size);
            let tx = x + 40.0 + size;
            p.fit(Face::Wide, 15.0, name(r.club), tx, y + 30.0, w - size - 60.0, ink);
            p.t(Face::Big, 26.0, &r.text(), tx, y + 62.0, ink);
            if r.streak.abs() > 1 {
                p.right(Face::Bold, 11.0, &format!("{}{}", if r.streak > 0 { "W" } else { "L" }, r.streak.abs()), x + w - 16.0, y + 62.0, dim);
            }
            // (What that is worth just now.)
            let (word, c) = match l.fate(r.club) {
                _ if l.week > REGULAR && l.week <= FINAL => if l.games.iter().any(|g| g.week > REGULAR && g.has(r.club) && g.winner().is_none_or(|w| w == r.club)) { ("STILL IN IT", LIME) } else { ("OUT", DIM) },
                _ if l.week > FINAL => (if l.past.last().is_some_and(|y| y.champion == r.club) { "CHAMPIONS" } else { "SEASON OVER" }, DIM),
                Some(true) => ("CLINCHED", LIME),
                Some(false) => ("OUT", DIM),
                None if i < 2 => ("IN, AS IT STANDS", BONE),
                None => ("IN THE HUNT", BONE),
            };
            if one > 130.0 {
                let yy = y + one - 44.0;
                p.t(Face::Bold, 11.0, word, x + 24.0, yy, if lit { INK } else { c });
                let next = l.next_of(r.club).map_or(String::new(), |g| format!("{} {} {}", day_of(g), if g.home == r.club { "VS" } else { "AT" }, name(g.foe(r.club))));
                p.fit(Face::Mono, 11.0, &next, x + 24.0, yy + 22.0, w - 40.0, dim);
            }
        }
    }

    /// The game everybody looks at, or what the week is about if there is none.
    fn big(&mut self, p: &mut P, l: &League, x: f32, y: f32, w: f32, h: f32) {
        let Some(g) = self.known.big.and_then(|id| l.game(id)).filter(|_| l.week <= FINAL) else { return self.quiet(p, l, x, y, w, h) };
        let (a, b) = (g.home, g.away);
        let mid = x + w * 0.5;
        for (i, c) in [a, b].into_iter().enumerate() {
            let cx = if i == 0 { x } else { mid };
            p.rect(cx, y, w * 0.5, h, mix(color(c), INK, 0.12), 1.0);
            // (Its logo, very large, behind it all.)
            let k = p.k;
            let from = p.out.len();
            crate::kit::logo(p.out, c, (if i == 0 { x + w * 0.17 } else { x + w * 0.83 }) * k, (y + h * 0.46) * k, 250.0 * k, 1.0);
            crate::kit::clip(p.out, from, [cx * k, y * k, (cx + w * 0.5) * k, (y + h) * k]);
            let ink = on(color(c));
            let tx = if i == 0 { mid - 60.0 } else { mid + 60.0 };
            let r = self.known.table.iter().find(|r| r.club == c).copied().unwrap_or_default();
            let score = g.played.as_ref().map(|q| q.score[i].to_string());
            if i == 0 {
                p.right(Face::Mono, 12.0, &CLUBS[c as usize].town, tx, y + 76.0, ink);
                p.right(Face::Big, 46.0, name(c), tx, y + 116.0, ink);
                p.right(Face::Bold, 14.0, &r.text(), tx, y + 164.0, ink);
                if let Some(t) = score {
                    p.right(Face::Big, 58.0, &t, tx, y + 216.0, ink);
                }
            } else {
                p.t(Face::Mono, 12.0, &CLUBS[c as usize].town, tx, y + 76.0, ink);
                p.t(Face::Big, 46.0, name(c), tx, y + 116.0, ink);
                p.t(Face::Bold, 14.0, &r.text(), tx, y + 164.0, ink);
                if let Some(t) = score {
                    p.t(Face::Big, 58.0, &t, tx, y + 216.0, ink);
                }
            }
        }
        p.rect(mid - 34.0, y + 74.0, 68.0, 104.0, INK, 1.0);
        p.center(Face::Big, 34.0, if g.played.is_some() { "END" } else { "VS" }, mid, y + 126.0, LIME);
        let what = if g.week == FINAL { "THE FINAL" } else if g.week > REGULAR { "HALF FINAL" } else if l.you.is_some_and(|c| g.has(c)) { "YOUR GAME THIS WEEK" } else { "GAME OF THE WEEK" };
        let bw = p.wide(Face::Wide, 14.0, what) + 60.0;
        p.rect(mid - bw * 0.5, y, bw, 40.0, LIME, 1.0);
        p.center(Face::Wide, 14.0, what, mid, y + 20.0, INK);
        // What can be done about it.
        let by = y + h - 58.0;
        p.rect(x, by, w, 58.0, INK, 0.86);
        if g.played.is_some() {
            p.button(Do::Open(Page::Game(g.id)), "HOW IT WENT", x + w * 0.5 - 130.0, by + 8.0, 260.0, 42.0, true);
        } else {
            let yours = l.you.is_some_and(|c| g.has(c));
            let mut bx = x + 12.0;
            if yours {
                p.button(Do::Play(g.id), "PLAY IT", bx, by + 8.0, 190.0, 42.0, true);
                bx += 200.0;
            }
            p.button(Do::Watch(g.id), "WATCH IT", bx, by + 8.0, 190.0, 42.0, !yours);
            p.button(Do::Open(Page::Game(g.id)), "PREVIEW", bx + 200.0, by + 8.0, 160.0, 42.0, false);
            let o = l.odds(a, b);
            let u = o.home;
            let ox = x + w - 300.0;
            p.t(Face::Mono, 11.0, &format!("{} {}%", short(a), (u * 100.0).round()), ox, by + 18.0, BONE);
            p.right(Face::Mono, 11.0, &format!("{}% {}", (100.0 - u * 100.0).round(), short(b)), x + w - 16.0, by + 18.0, BONE);
            p.rect(ox, by + 34.0, 284.0 * u, 10.0, color(a), 1.0);
            p.rect(ox + 284.0 * u + 3.0, by + 34.0, 284.0 * (1.0 - u) - 3.0, 10.0, color(b), 1.0);
        }
    }

    /// The weeks without games.
    fn quiet(&mut self, p: &mut P, l: &League, x: f32, y: f32, w: f32, h: f32) {
        p.panel(x, y, w, h);
        p.rect(x, y, 10.0, h, LIME, 1.0);
        p.t(Face::Big, 64.0, &week_name(l.week), x + 40.0, y + 70.0, BONE);
        let (text, button): (&str, Option<(Do, &str)>) = match l.week {
            FREE => ("Contracts that ran out are over, and everybody without one listens to offers for a week. The best go first. Old clubs have a little ahead of everybody else.", Some((Do::Open(Page::Tab(7)), "WHO IS ON THE MARKET"))),
            DRAFT => ("Everybody is in their rooms. The last of the season chooses first. Watch it pick by pick, or let it run.", Some((Do::Open(Page::Draft), "GO TO THE DRAFT"))),
            CAMP => ("Rosters are cut down to the limit, then filled up from whoever is left over. After this it counts again.", Some((Do::Open(Page::Tab(3)), "THE CLUBS"))),
            _ => ("The season is over. A year comes off every contract, managers go through their coaches, some stop playing, and the owners vote on the rules.", Some((Do::Open(Page::Tab(9)), "THE BOOKS"))),
        };
        p.para(Face::Mono, 14.0, text, x + 40.0, y + 130.0, w * 0.62, 5, DIM);
        if let Some((d, word)) = button {
            p.button(d, word, x + 40.0, y + h - 62.0, 300.0, 44.0, true);
        }
        if let Some(y_) = l.past.last() {
            p.logo(y_.champion, x + w - 150.0, y + h * 0.44, 190.0);
            p.center(Face::Bold, 11.0, &format!("CHAMPIONS OF SEASON {}", y_.year), x + w - 150.0, y + h - 32.0, BONE);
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
            p.para(Face::Mono, 12.0, "NO GAMES, NO PAPERS. WHAT THE CLUBS ARE UP TO IS UNDER TRANSACTIONS.", x, y + 20.0, w, 3, DIM);
        }
        self.more_(p, list.len(), first, shown, x + w, y, h);
        *(if loud { &mut self.known.loud } else { &mut self.known.news }) = list;
    }

    #[allow(clippy::too_many_arguments)]
    fn story_(&self, p: &mut P, s: &Story, i: usize, x: f32, y: f32, w: f32, h: f32, open: bool) {
        let lit = p.place(Do::Story(i as u16), x, y, w - 12.0, h);
        p.rect(x, y, w - 12.0, h, if lit { ROW } else { PANEL }, 1.0);
        let mark = match s.tone { Tone::Analytical => BONE, Tone::Scornful => RED, Tone::Viral => LIME };
        p.rect(x, y, 5.0, h, if lit { LIME } else { mark }, 1.0);
        let n = p.t(Face::Bold, 11.0, s.outlet, x + 20.0, y + 18.0, if s.tone == Tone::Viral { LIME } else { BONE });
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
            p.para(Face::Mono, 12.0, "NOBODY YET: THE FIRST WEEK ISN'T OVER.", x, y + 20.0, w, 3, DIM);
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
            p.t(Face::Mono, 10.0, &format!("{} / WEEK {week}", HALVES[i]), tx, y + 24.0, DIM);
            p.fit(Face::Wide, 16.0, &q.brief(), tx, y + 50.0, w - pw - 46.0, if lit { LIME } else { BONE });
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
        p.out.push(russet_render::UiShape { picture: n, ..russet_render::UiShape::panel((x * k).round(), (y * k).round(), (w * k).round(), (h * k).round(), 0.0, crate::kit::see(BONE, 1.0)) });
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
            p.t(Face::Mono, 12.0, "EVERYBODY CAN PLAY.", x, y + 20.0, DIM);
        }
    }

    // ---- Rankings ----
    fn rankings(&mut self, p: &mut P, l: &League) {
        let (x, w) = (EDGE, p.w - 2.0 * EDGE);
        p.head("POWER RANKINGS: HOW GOOD THEY LOOK, NOT WHAT THEY HAVE WON", x, TOP + 10.0, w);
        let y0 = TOP + 34.0;
        let one = ((p.h - 72.0 - y0) / 8.0).min(110.0);
        let best = self.known.ranks.first().map_or(80.0, |r| r.1);
        for (i, (c, s)) in self.known.ranks.clone().into_iter().enumerate() {
            let y = y0 + i as f32 * one;
            let from = p.out.len();
            let lit = p.place(Do::Open(Page::Team(c)), x, y, w, one - 8.0);
            p.rect(x, y, w, one - 8.0, if lit { ROW } else { PANEL }, 1.0);
            p.rect(x, y, 10.0, one - 8.0, color(c), 1.0);
            let m = y + (one - 8.0) * 0.5;
            p.center(Face::Big, 44.0, &(i + 1).to_string(), x + 56.0, m, if i == 0 { LIME } else { BONE });
            p.logo(c, x + 136.0, m, one * 0.68);
            p.t(Face::Wide, 20.0, name(c), x + 196.0, m - 14.0, if lit { LIME } else { BONE });
            let r = self.known.table.iter().find(|r| r.club == c).copied().unwrap_or_default();
            p.t(Face::Mono, 12.0, &format!("{} / {} FOR, {} AGAINST", r.text(), r.made, r.allowed), x + 196.0, m + 16.0, DIM);
            let bx = x + w * 0.40;
            let bw = w * 0.22;
            p.t(Face::Mono, 11.0, "STRENGTH, AS SCOUTED", bx, m - 16.0, DIM);
            p.cells(bx, m, bw, 14.0, 34, ((s - best + 22.0) / 22.0).clamp(0.05, 1.0), if i == 0 { LIME } else { BONE });
            // Whom it rests on.
            let mut men: Vec<&Person> = l.men(c).collect();
            men.sort_by_key(|q| std::cmp::Reverse(worth(l, q)));
            for (j, q) in men.iter().take(3).enumerate() {
                let px = x + w * 0.66 + j as f32 * w * 0.112;
                p.t(Face::Big, 26.0, &worth(l, q).to_string(), px, m, tint(worth(l, q) as f32));
                p.fit(Face::Bold, 11.0, &q.last.to_uppercase(), px + 40.0, m - 8.0, w * 0.075, BONE);
                p.t(Face::Mono, 10.0, q.pos.short(), px + 40.0, m + 10.0, DIM);
            }
            p.comes(from, x, y, w, one - 8.0, 0.03 * i as f32, LIME);
        }
    }

    // ---- Schedule ----
    fn schedule(&mut self, p: &mut P, l: &League) {
        let (x, side) = (EDGE, 210.0);
        p.head("WEEKS", x, TOP + 10.0, side);
        let y0 = TOP + 34.0;
        let one = ((p.h - 72.0 - y0) / 12.0).min(60.0);
        for w in 1..=FINAL {
            let y = y0 + (w - 1) as f32 * one;
            let lit = p.place(Do::WeekOf(w), x, y, side, one - 6.0);
            let own = w == self.week;
            p.rect(x, y, side, one - 6.0, if lit { LIME } else if own { BONE } else { PANEL }, 1.0);
            p.t(Face::Bold, 13.0, &week_name(w), x + 18.0, y + (one - 6.0) * 0.5, if lit || own { INK } else { BONE });
            if w == l.week {
                p.rect(x + side - 24.0, y + (one - 6.0) * 0.5 - 5.0, 10.0, 10.0, if lit || own { INK } else { LIME }, 1.0);
            }
        }
        let (gx, gw) = (x + side + 28.0, p.w - x - side - 28.0 - EDGE);
        let games: Vec<&Game> = l.games.iter().filter(|g| g.week == self.week).collect();
        p.head(&format!("SEASON {}, {}", l.year, week_name(self.week)), gx, TOP + 10.0, gw);
        if games.is_empty() {
            p.t(Face::Mono, 14.0, if self.week > l.week { "WHO PLAYS THESE IS STILL TO BE SETTLED." } else { "NOTHING WAS PLAYED." }, gx, y0 + 24.0, DIM);
        }
        let high = ((p.h - 72.0 - y0) / 4.0).min(210.0);
        for (i, g) in games.into_iter().enumerate() {
            let y = y0 + i as f32 * high;
            let from = p.out.len();
            self.fixture(p, l, g, gx, y, gw, high - 14.0);
            p.comes(from, gx, y, gw, high - 14.0, 0.05 * i as f32, LIME);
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
                p.right(Face::Big, 36.0, &q.score[i].to_string(), x + 560.0, m, if won { LIME } else { ink });
            }
        }
        let tx = x + 600.0;
        p.t(Face::Bold, 13.0, DAYS[g.day as usize % 7], tx, y + 26.0, BONE);
        let room = w - 236.0 - 620.0;
        match &g.played {
            Some(q) if room > 120.0 => {
                let s = l.p(q.star);
                p.t(Face::Mono, 11.0, if q.real { "PLAYED ON THE FIELD" } else { "WORKED OUT" }, tx, y + 48.0, DIM);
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
            p.button(Do::Open(Page::Game(g.id)), "HOW IT WENT", bx, y + h * 0.5 - 22.0, 210.0, 44.0, false);
        } else {
            let yours = l.you.is_some_and(|c| g.has(c));
            let list: Vec<(Do, &str)> = [(Do::Play(g.id), "PLAY IT")].into_iter().filter(|_| yours).chain([(Do::Watch(g.id), "WATCH IT"), (Do::Sim(g.id), "WORK IT OUT")]).collect();
            let one = ((h - 12.0) / list.len() as f32 - 6.0).min(48.0);
            for (i, (d, word)) in list.iter().enumerate() {
                p.button(*d, word, bx, y + 9.0 + i as f32 * (one + 6.0), 210.0, one, i == 0);
            }
        }
    }

    // ---- Teams ----
    fn teams(&mut self, p: &mut P, l: &League) {
        let (x, w) = (EDGE, p.w - 2.0 * EDGE);
        let gap = 16.0;
        let cw = (w - 3.0 * gap) / 4.0;
        let ch = ((p.h - 72.0 - TOP - 2.0 * 40.0) / 2.0 - gap).min(400.0);
        for c in 0..8u8 {
            let (cx, cy) = (x + (c % 4) as f32 * (cw + gap), TOP + 34.0 + (c / 4) as f32 * (ch + 44.0 + gap));
            if c % 4 == 0 {
                p.head(HALVES[half(c)], x, cy - 24.0, w);
            }
            let from = p.out.len();
            let lit = p.place(Do::Open(Page::Team(c)), cx, cy, cw, ch);
            p.rect(cx, cy, cw, ch, color(c), 1.0);
            let ink = on(color(c));
            let k = p.k;
            crate::kit::logo(p.out, c, (cx + cw * 0.5) * k, (cy + ch * 0.36) * k, (ch * 0.56).min(cw * 0.7) * k, 1.0);
            p.rect(cx, cy + ch - 96.0, cw, 96.0, INK, 0.92);
            p.t(Face::Mono, 11.0, &CLUBS[c as usize].town, cx + 20.0, cy + ch - 74.0, DIM);
            p.fit(Face::Big, 30.0, name(c), cx + 20.0, cy + ch - 38.0, cw - 130.0, if lit { LIME } else { BONE });
            let r = self.known.table.iter().find(|r| r.club == c).copied().unwrap_or_default();
            p.right(Face::Bold, 18.0, &r.text(), cx + cw - 20.0, cy + ch - 38.0, BONE);
            if l.you == Some(c) {
                p.rect(cx, cy, 96.0, 30.0, LIME, 1.0);
                p.center(Face::Bold, 12.0, "YOURS", cx + 48.0, cy + 15.0, INK);
            }
            let _ = ink;
            if lit {
                p.frame(cx, cy, cw, ch, 4.0, LIME);
            }
            p.comes(from, cx, cy, cw, ch, 0.03 * c as f32, color(c));
        }
    }

    fn team(&mut self, p: &mut P, l: &League, c: u8) {
        let (x, w) = (EDGE, p.w - 2.0 * EDGE);
        let bottom = p.h - 72.0;
        // Who they are, along the top.
        p.rect(x, TOP, w, 118.0, color(c), 1.0);
        let ink = on(color(c));
        p.logo(c, x + 78.0, TOP + 59.0, 104.0);
        p.t(Face::Mono, 13.0, &CLUBS[c as usize].town, x + 154.0, TOP + 30.0, ink);
        p.t(Face::Big, 50.0, name(c), x + 154.0, TOP + 76.0, ink);
        let r = self.known.table.iter().find(|r| r.club == c).copied().unwrap_or_default();
        let place = self.known.table.iter().position(|r| r.club == c).unwrap_or(0) + 1;
        let mut fx = x + w - 20.0;
        for (word, v) in [("ROOM UNDER THE CAP", format!("{:.1}M", l.space(c))), ("PAYROLL", format!("{:.0}M", l.payroll(c))), ("ROSTER", format!("{}/{}", l.club(c).men.len(), l.rules.roster)), ("PLACE", place.to_string()), ("RECORD", r.text())] {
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
            p.button(d, if self.sure == Some(d) { "SURE? THE AI TAKES THEM BACK" } else { "GIVE THEM BACK" }, x + w - 290.0, y, 290.0, 34.0, false);
        } else {
            p.button(Do::Take(c), if l.you.is_some() { "RUN THESE INSTEAD" } else { "TAKE THEM OVER" }, x + w - 290.0, y, 290.0, 34.0, true);
        }
        p.button(Do::Open(Page::Kit(c)), "UNIFORM", x + w - 290.0 - 178.0, y, 170.0, 34.0, false);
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
                let one = (h / 12.0).min(48.0);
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
                            p.t(Face::Big, 22.0, &format!("{word} {}-{}", q.score[s], q.score[1 - s]), x + 640.0, m, if lit { INK } else if word == "W" { LIME } else { BONE });
                            p.t(Face::Mono, 12.0, &format!("{}: {}", l.p(q.star).brief(), q.lines.get(&q.star).map_or(String::new(), margins::league::press::did).to_uppercase()), x + 800.0, m, dim);
                        }
                        None => drop(p.t(Face::Mono, 12.0, "STILL TO COME", x + 640.0, m, dim)),
                    }
                }
            }
            4 => self.hurt(p, l, Some(c), x, y, w * 0.6, h),
            _ => self.offers(p, l, x, y, w),
        }
    }

    fn offers(&mut self, p: &mut P, l: &League, x: f32, y: f32, w: f32) {
        if l.offers.is_empty() {
            p.para(Face::Mono, 13.0, "NOBODY WANTS ANYTHING FROM YOU JUST NOW. OTHER CLUBS CALL DURING THE SEASON, UNTIL TRADES CLOSE.", x, y + 20.0, w * 0.6, 3, DIM);
        }
        for (i, o) in l.offers.iter().enumerate() {
            let y = y + i as f32 * 92.0;
            p.rect(x, y, w, 82.0, PANEL, 1.0);
            p.rect(x, y, 8.0, 82.0, color(o.from), 1.0);
            p.logo(o.from, x + 58.0, y + 41.0, 60.0);
            for (j, (word, us)) in [("THEY WANT", &o.wants), ("THEY GIVE", &o.gives)].into_iter().enumerate() {
                let tx = x + 120.0 + j as f32 * (w - 460.0) * 0.5;
                p.t(Face::Mono, 11.0, word, tx, y + 24.0, DIM);
                for u in us {
                    let q = l.p(*u);
                    p.t(Face::Bold, 15.0, &format!("{} {} / {} / {:.1}M", q.pos.short(), q.brief(), worth(l, q), q.deal.pay), tx, y + 52.0, BONE);
                }
            }
            p.button(Do::Offer(i as u8, true), "TAKE IT", x + w - 320.0, y + 20.0, 145.0, 42.0, true);
            p.button(Do::Offer(i as u8, false), "NO", x + w - 165.0, y + 20.0, 145.0, 42.0, false);
        }
    }

    #[allow(clippy::too_many_arguments)]
    fn chart(&mut self, p: &mut P, l: &League, c: u8, x: f32, y: f32, w: f32, h: f32) {
        let all = chart(l, c);
        let yours = l.you == Some(c);
        let cols = 3;
        let gap = 14.0;
        let cw = (w - gap * 2.0) / cols as f32;
        let one = 58.0;
        if yours {
            p.t(Face::Mono, 12.0, if self.placing.is_some() { "NOW CHOOSE WHO TAKES THAT PLACE" } else { "CHOOSE A PLACE, THEN WHO IS TO HAVE IT" }, x, y + 12.0, if self.placing.is_some() { LIME } else { DIM });
            if l.club(c).own {
                p.button(Do::Chart, "LET THE COACHES DO IT", x + w - 290.0, y - 4.0, 290.0, 34.0, false);
            }
        }
        for (i, u) in all.iter().enumerate() {
            let (col, row, word) = if i < PLACES.len() { (i / 6, i % 6, PLACES[i].short()) } else if i < DRESSED { (2, i - PLACES.len(), BENCH[i - PLACES.len()].short()) } else { (2, i - PLACES.len() + 1, "") };
            let (cx, cy) = (x + col as f32 * (cw + gap), y + 58.0 + row as f32 * (one + 8.0));
            if cy + one > y + h {
                continue;
            }
            if row == 0 && col < 3 {
                p.t(Face::Bold, 12.0, ["ON THE FIELD", "", "ON THE BENCH"][col], cx, y + 40.0, BONE);
            }
            let q = l.p(*u);
            let d = if yours { Do::Place(i as u8) } else { Do::Open(Page::Person(*u)) };
            let lit = p.place(d, cx, cy, cw, one);
            let own = self.placing == Some(i as u8);
            p.rect(cx, cy, cw, one, if own { BONE } else if lit { LIME } else { PANEL }, 1.0);
            let (ink, dim) = if own || lit { (INK, INK) } else { (BONE, DIM) };
            let m = cy + one * 0.5;
            p.t(Face::Wide, 15.0, if word.is_empty() { "--" } else { word }, cx + 16.0, m, ink);
            p.t(Face::Mono, 12.0, &format!("#{}", q.number), cx + 72.0, m - 12.0, dim);
            p.fit(Face::Bold, 15.0, &q.name(), cx + 72.0, m + 10.0, cw - 230.0, ink);
            p.right(Face::Mono, 11.0, &format!("{}{}", q.pos.short(), if q.captain { " / C" } else { "" }), cx + cw - 80.0, m - 12.0, dim);
            if !q.can_play() {
                p.right(Face::Bold, 11.0, "OUT", cx + cw - 80.0, m + 10.0, if own || lit { INK } else { RED });
            } else if q.form.abs() > 0.4 {
                p.right(Face::Bold, 11.0, if q.form > 0.0 { "HOT" } else { "COLD" }, cx + cw - 80.0, m + 10.0, dim);
            }
            p.right(Face::Big, 28.0, &worth(l, q).to_string(), cx + cw - 16.0, m, ink);
        }
    }

    #[allow(clippy::too_many_arguments)]
    fn staff(&mut self, p: &mut P, l: &League, c: u8, x: f32, y: f32, w: f32, h: f32) {
        let yours = l.you == Some(c);
        let gap = 14.0;
        let cw = (w - gap * 4.0) / 5.0;
        let k = l.club(c);
        for (i, r) in ROLES.into_iter().enumerate() {
            let s = k.coach(r);
            let cx = x + i as f32 * (cw + gap);
            p.rect(cx, y, cw, h, PANEL, 1.0);
            p.rect(cx, y, cw, 6.0, color(c), 1.0);
            p.fit(Face::Mono, 11.0, r.name(), cx + 18.0, y + 30.0, cw - 36.0, DIM);
            p.fit(Face::Wide, 15.0, &s.name(), cx + 18.0, y + 56.0, cw - 36.0, BONE);
            p.t(Face::Mono, 11.0, &format!("{} / {} / {} YEARS IN IT", s.age, s.town.to_uppercase(), s.years), cx + 18.0, y + 80.0, DIM);
            p.t(Face::Mono, 11.0, &s.before, cx + 18.0, y + 100.0, DIM);
            p.rect(cx + 18.0, y + 118.0, cw - 36.0, 34.0, ROW, 1.0);
            let t = s.belief().name;
            let k_ = p.k;
            let ty = crate::kit::fit(Face::Bold.at(12.0 * k_), t, (cw - 60.0) * k_);
            crate::kit::center(p.out, ty, t, (cx + cw * 0.5) * k_, (y + 135.0) * k_, crate::kit::see(BONE, 1.0));
            let mut yy = y + 176.0;
            let words: Vec<(&str, f32)> = if i == 0 { MANAGER.iter().copied().zip(s.is).collect() } else { SPINE.iter().copied().zip(s.is).chain(dials(r).iter().copied().zip(s.dials)).collect() };
            for (word, v) in words {
                if yy + 26.0 > y + h - 150.0 {
                    break;
                }
                p.fit(Face::Mono, 10.0, word, cx + 18.0, yy, cw - 36.0, DIM);
                p.cells(cx + 18.0, yy + 10.0, cw - 36.0, 8.0, 20, v, BONE);
                yy += 34.0;
            }
            // How they stand, and what they work on.
            let yy = y + h - 138.0;
            if i > 0 {
                let gm = &k.staff[0];
                let risk = s.at_risk(gm);
                p.t(Face::Mono, 10.0, "WITH THE MANAGER", cx + 18.0, yy, DIM);
                p.right(Face::Bold, 10.0, if risk { "IN DANGER" } else if s.stands > 0.6 { "SAFE" } else { "FINE" }, cx + cw - 18.0, yy, if risk { RED } else { BONE });
                p.cells(cx + 18.0, yy + 10.0, cw - 36.0, 8.0, 20, s.stands, if risk { RED } else { LIME });
                p.t(Face::Mono, 10.0, "WORKS ON", cx + 18.0, yy + 40.0, DIM);
                let what = s.focus.map_or("WHAT THEY THINK BEST", |f| traits::NAMES[f as usize]);
                p.fit(Face::Bold, 11.0, what, cx + 18.0, yy + 58.0, cw - if yours { 110.0 } else { 36.0 }, BONE);
                if yours {
                    p.button(Do::Focus(i as u8, -1), "<", cx + cw - 84.0, yy + 38.0, 32.0, 30.0, false);
                    p.button(Do::Focus(i as u8, 1), ">", cx + cw - 48.0, yy + 38.0, 32.0, 30.0, false);
                    let d = Do::Fire(i as u8);
                    p.button(d, if self.sure == Some(d) { "SURE?" } else { "LET THEM GO" }, cx + 18.0, yy + 84.0, cw - 36.0, 38.0, false);
                } else {
                    let n: Vec<&str> = k.worked.iter().filter(|q| q.role == r).map(|q| l.p(q.uid).last.as_str()).take(3).collect();
                    p.para(Face::Mono, 10.0, &if n.is_empty() { "NOBODY YET THIS WEEK".to_string() } else { format!("LAST WEEK WITH {}", n.join(", ").to_uppercase()) }, cx + 18.0, yy + 88.0, cw - 36.0, 2, DIM);
                }
            }
        }
    }

    // ---- People ----
    fn people(&mut self, p: &mut P, l: &League, free: bool) {
        let (x, w) = (EDGE, p.w - 2.0 * EDGE);
        let sub = self.sub() as usize;
        let mut list = vec![("EVERYBODY", Do::Sub(0))];
        list.extend(people::ALL.iter().enumerate().map(|(i, q)| (q.name(), Do::Sub(i as u8 + 1))));
        p.tabs(&list, sub, x, TOP, 38.0, 13.0);
        p.rule(x, TOP + 38.0, w);
        if free {
            let t = match (l.you, l.week) {
                (Some(c), FREE) => format!("DAY {} OF 7 / {:.1}M OF ROOM / {} OFFERS OUT", l.day + 1, l.space(c), l.bids.len()),
                (Some(c), _) => format!("{:.1}M OF ROOM / {} OF {} PLACES TAKEN", l.space(c), l.club(c).men.len(), l.rules.roster),
                _ => "RUN A CLUB TO SIGN SOMEBODY".into(),
            };
            p.right(Face::Mono, 12.0, &t, x + w, TOP + 18.0, BONE);
        }
        let fits = |q: &&Person| sub == 0 || q.pos == people::ALL[(sub - 1).min(4)];
        let mut men: Vec<&Person> = if free { l.pool().filter(fits).collect() } else { l.people.iter().filter(|q| q.club.is_some()).filter(fits).collect() };
        men.sort_by_key(|q| (std::cmp::Reverse(worth(l, q)), q.uid));
        self.list(p, l, &men, free, x, TOP + 52.0, w, p.h - 72.0 - TOP - 52.0);
    }

    /// People, one a row.
    #[allow(clippy::too_many_arguments)]
    fn list(&mut self, p: &mut P, l: &League, men: &[&Person], free: bool, x: f32, y: f32, w: f32, h: f32) {
        let one = 42.0;
        let at = [0.0, 0.040, 0.095, 0.275, 0.335, 0.375, 0.520, 0.690, 0.765, 0.845, 0.925].map(|u| x + u * w);
        for (i, word) in ["", "POS", "NAME", "AGE", "OVR", "KIND", "LEADS THE LIST", "FORM", "MOOD", if free { "ASKS" } else { "PAY" }, if free { "" } else { "YEARS" }].into_iter().enumerate() {
            p.t(Face::Mono, 10.0, word, at[i], y + 6.0, DIM);
        }
        let (y, h) = (y + 22.0, h - 22.0);
        let shown = (h / one) as usize;
        let first = self.from(men.len(), shown);
        let can = free && l.you.is_some();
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
            let (word, c) = if !q.can_play() { ("OUT", RED) } else if q.form > 0.35 { ("HOT", LIME) } else if q.form < -0.35 { ("COLD", DIM) } else { ("STEADY", BONE) };
            p.t(Face::Bold, 11.0, word, at[7], m, if lit { INK } else { c });
            p.cells(at[8], m - 5.0, w * 0.065, 10.0, 10, q.mood.iter().sum::<f32>() / 300.0, if lit { INK } else { BONE });
            let pay = if free { l.you.map_or(q.value(), |c| l.asks(q.uid, c)) } else { q.deal.pay };
            p.t(Face::Bold, 13.0, &format!("{pay:.1}M"), at[9], m, ink);
            if !free {
                p.t(Face::Mono, 13.0, &q.deal.years.to_string(), at[10], m, if q.deal.years == 0 && !lit { RED } else { ink });
            } else if can {
                let out = l.bids.iter().any(|b| b.0 == q.uid);
                p.button(Do::Sign(q.uid), if out { "TAKE IT BACK" } else if l.week == FREE { "OFFER" } else { "SIGN" }, x + w - 160.0, y, 146.0, one - 4.0, out);
            }
        }
        self.more_(p, men.len(), first, shown, x + w, y, h);
        if men.is_empty() {
            p.t(Face::Mono, 13.0, "NOBODY HERE.", x, y + 20.0, DIM);
        }
    }

    // ---- Stats ----
    fn stats(&mut self, p: &mut P, l: &League) {
        let (x, w) = (EDGE, p.w - 2.0 * EDGE);
        let (sub, side) = (self.sub() as usize, self.side() as usize);
        p.tabs(&[("PASSING", Do::Sub(0)), ("RUNNING", Do::Sub(1)), ("CATCHING", Do::Sub(2)), ("DEFENSE", Do::Sub(3)), ("CLUBS", Do::Sub(4))], sub, x, TOP, 38.0, 13.0);
        p.rule(x, TOP + 38.0, w);
        if sub < 4 {
            p.tabs(&[("THIS SEASON", Do::Side(0)), ("ALL TIME", Do::Side(1))], side, x + w - 300.0, TOP, 34.0, 12.0);
        }
        let y = TOP + 56.0;
        let h = p.h - 72.0 - y;
        let one = 40.0;
        type Col = (&'static str, fn(&Line) -> String);
        let table: (&[Col], fn(&Line) -> f32) = match sub {
            0 => (&[("YARDS", |q| q.pass.to_string()), ("TD", |q| q.pass_td.to_string()), ("INT", |q| q.picked.to_string()), ("MADE", |q| format!("{}/{}", q.cmp, q.att)), ("PCT", |q| format!("{:.0}", 100.0 * q.cmp as f32 / q.att.max(1) as f32)), ("PER TRY", |q| format!("{:.1}", q.pass as f32 / q.att.max(1) as f32)), ("LONG", |q| q.long[2].to_string()), ("SACKED", |q| q.sacked.to_string()), ("RATING", |q| format!("{:.0}", rating(q)))], |q| q.pass as f32),
            1 => (&[("YARDS", |q| q.rush.to_string()), ("TD", |q| q.rush_td.to_string()), ("CARRIES", |q| q.car.to_string()), ("EACH", |q| format!("{:.1}", q.rush as f32 / q.car.max(1) as f32)), ("LONG", |q| q.long[0].to_string()), ("FUMBLES", |q| q.fum.to_string())], |q| q.rush as f32),
            2 => (&[("YARDS", |q| q.recv.to_string()), ("TD", |q| q.recv_td.to_string()), ("CAUGHT", |q| format!("{}/{}", q.rec, q.tgt)), ("EACH", |q| format!("{:.1}", q.recv as f32 / q.rec.max(1) as f32)), ("LONG", |q| q.long[1].to_string()), ("DROPS", |q| q.drops.to_string())], |q| q.recv as f32),
            3 => (&[("TACKLES", |q| q.tackles.to_string()), ("SACKS", |q| q.sacks.to_string()), ("PICKED", |q| q.ints.to_string()), ("BROKEN UP", |q| q.broke_up.to_string()), ("FORCED", |q| q.forced.to_string()), ("RECOVERED", |q| q.fell_on.to_string())], |q| q.tackles as f32 * 0.7 + q.sacks as f32 * 2.6 + q.ints as f32 * 4.5 + q.broke_up as f32 * 1.2 + q.forced as f32 * 2.5),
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
            p.t(Face::Mono, 10.0, word, x + name_w + 20.0 + j as f32 * cw, y + 4.0, if j == 0 { LIME } else { DIM });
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
            p.t(Face::Mono, 13.0, "NOBODY HAS PLAYED YET.", x, y + 20.0, DIM);
        }
    }

    #[allow(clippy::too_many_arguments)]
    fn club_stats(&mut self, p: &mut P, l: &League, x: f32, y: f32, w: f32, h: f32) {
        let mut all: Vec<(u8, [f32; 9])> = (0..8u8).map(|c| {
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
        let words = ["POINTS", "ALLOWED", "YARDS", "YARDS ALLOWED", "PASSING", "RUNNING", "TURNOVERS +/-", "THIRD DOWN %"];
        let cw = (w - 330.0) / 8.0;
        words.iter().enumerate().for_each(|(j, t)| {
            p.t(Face::Mono, 10.0, t, x + 330.0 + j as f32 * cw, y + 4.0, DIM);
        });
        let one = ((h - 24.0) / 8.0).min(92.0);
        for (i, (c, t)) in all.iter().enumerate() {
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
        for h in 0..2 {
            let x = EDGE + h as f32 * (w + gap);
            p.head(HALVES[h], x, TOP + 10.0, w);
            let at = [0.44, 0.52, 0.60, 0.68, 0.76, 0.84, 0.93].map(|u| x + u * w);
            for (i, word) in ["W", "L", "T", "PCT", "FOR", "AGST", "RUN"].into_iter().enumerate() {
                p.t(Face::Mono, 11.0, word, at[i], TOP + 44.0, DIM);
            }
            let rows: Vec<Row> = self.known.table.iter().filter(|r| half(r.club) == h).copied().collect();
            let one = 96.0;
            for (i, r) in rows.iter().enumerate() {
                let y = TOP + 62.0 + i as f32 * one + if i >= 2 { 22.0 } else { 0.0 };
                let from = p.out.len();
                let lit = p.place(Do::Open(Page::Team(r.club)), x, y, w, one - 8.0);
                p.rect(x, y, w, one - 8.0, if lit { ROW } else { PANEL }, 1.0);
                p.rect(x, y, 8.0, one - 8.0, color(r.club), 1.0);
                let m = y + (one - 8.0) * 0.5;
                p.t(Face::Big, 30.0, &(i + 1).to_string(), x + 26.0, m, if i < 2 { LIME } else { DIM });
                p.logo(r.club, x + 94.0, m, 66.0);
                p.fit(Face::Wide, 17.0, name(r.club), x + 142.0, m - 10.0, w * 0.44 - 160.0, if lit { LIME } else { BONE });
                let word = match l.fate(r.club) { Some(true) => "CLINCHED", Some(false) => "OUT", None => "STILL OPEN" };
                p.t(Face::Mono, 11.0, word, x + 142.0, m + 16.0, DIM);
                let run = if r.streak == 0 { "-".into() } else { format!("{}{}", if r.streak > 0 { "W" } else { "L" }, r.streak.abs()) };
                for (j, t) in [r.won.to_string(), r.lost.to_string(), r.tied.to_string(), format!("{:.3}", r.rate()), r.made.to_string(), r.allowed.to_string(), run].into_iter().enumerate() {
                    p.t(if j < 2 { Face::Big } else { Face::Mono }, if j < 2 { 26.0 } else { 13.0 }, &t, at[j], m, BONE);
                }
                p.comes(from, x, y, w, one - 8.0, 0.04 * (i + 4 * h) as f32, LIME);
                if i == 1 {
                    let y = y + one + 3.0;
                    p.rect(x, y, w, 2.0, LIME, 1.0);
                    let t = "THE TWO ABOVE THIS LINE PLAY FOR THE HALF";
                    let tw = p.wide(Face::Bold, 10.0, t) + 24.0;
                    p.rect(x + w - tw, y - 7.0, tw, 16.0, INK, 1.0);
                    p.right(Face::Bold, 10.0, t, x + w - 6.0, y + 1.0, LIME);
                }
            }
        }
        // Who has won it before.
        let y = TOP + 62.0 + 4.0 * 96.0 + 60.0;
        p.head("CHAMPIONS", EDGE, y, p.w - 2.0 * EDGE);
        if l.past.is_empty() {
            p.t(Face::Mono, 13.0, "NOBODY HAS WON ANYTHING YET.", EDGE, y + 40.0, DIM);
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
        p.tabs(&[("NEWS", Do::Sub(0)), ("SOCIAL", Do::Sub(1)), ("INTERVIEWS", Do::Sub(2)), ("OUTLETS", Do::Sub(3)), ("CHANNELS", Do::Sub(4))], sub, x, TOP, 38.0, 13.0);
        p.rule(x, TOP + 38.0, w);
        let (y, h) = (TOP + 54.0, p.h - 72.0 - TOP - 54.0);
        match sub {
            0 | 1 => {
                let left = w * 0.64;
                self.stories(p, sub == 1, x, y, left, h);
                let (rx, rw) = (x + left + 28.0, w - left - 28.0);
                p.head("ON THE WIRE", rx, y + 10.0, rw);
                let mut yy = y + 40.0;
                for t in l.wire.iter().rev().filter(|t| t.kind != Kind::Result).take(40) {
                    if yy + 40.0 > y + h {
                        break;
                    }
                    p.t(Face::Bold, 10.0, t.kind.name(), rx, yy, if matches!(t.kind, Kind::Hurt | Kind::Fired | Kind::Cut) { RED } else { LIME });
                    yy = p.para(Face::Mono, 12.0, &t.text, rx, yy + 20.0, rw, 3, BONE) + 12.0;
                }
            }
            2 => self.talks(p, l, x, y, w, h),
            3 => {
                let list: Vec<_> = margins::league::press::outlets().collect();
                let (cw, one) = ((w - 40.0) / 3.0, (h / 6.0).min(110.0));
                for (i, (n, beat, tone)) in list.into_iter().enumerate() {
                    let (cx, cy) = (x + (i % 3) as f32 * (cw + 20.0), y + (i / 3) as f32 * one);
                    p.rect(cx, cy, cw, one - 12.0, PANEL, 1.0);
                    p.rect(cx, cy, 6.0, one - 12.0, if tone == Tone::Scornful { RED } else { BONE }, 1.0);
                    p.t(Face::Wide, 16.0, n, cx + 26.0, cy + (one - 12.0) * 0.36, BONE);
                    p.t(Face::Mono, 12.0, &format!("{beat} / {}", if tone == Tone::Scornful { "LOUD" } else { "MEASURED" }), cx + 26.0, cy + (one - 12.0) * 0.70, DIM);
                }
            }
            _ => {
                // (Room for them: nothing is behind it yet.)
                p.panel(x, y, w, 220.0);
                p.t(Face::Big, 44.0, "BROADCAST CHANNELS", x + 40.0, y + 60.0, BONE);
                p.para(Face::Mono, 14.0, "Every game will be on somebody's channel: scoreboards, logos and how it is all put on the screen, each its own, yours to change. They aren't on the air yet.", x + 40.0, y + 110.0, w * 0.6, 4, DIM);
                p.right(Face::Bold, 16.0, "SOON", x + w - 40.0, y + 60.0, LIME);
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
            p.t(Face::Mono, 13.0, "NOBODY HAS PLAYED, SO NOBODY HAS ANYTHING TO SAY.", x, y + 20.0, DIM);
        }
        for (g, word) in ["WORTH A WORD", "QUESTIONS TO ANSWER"].into_iter().enumerate() {
            let cx = x + g as f32 * (side * 0.5 + 6.0);
            let cw = side * 0.5 - 6.0;
            p.head(word, cx, y + 10.0, cw);
            let one = 84.0;
            for (i, (k, s)) in list.iter().enumerate().filter(|s| s.1.good == (g == 0)).take(((h - 30.0) / one) as usize).enumerate() {
                let y = y + 30.0 + i as f32 * one;
                let q = l.p(s.uid);
                let lit = p.place(Do::Story(k as u16), cx, y, cw, one - 8.0);
                let own = k == pick;
                p.rect(cx, y, cw, one - 8.0, if lit { LIME } else if own { BONE } else { PANEL }, 1.0);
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
            p.button(Do::Open(Page::Person(s.uid)), "WHO THEY ARE", tx + 262.0, y + 200.0, 220.0, 40.0, false);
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
        p.tabs(&[("THE LEAGUE", Do::Sub(0)), ("THE BOOKS", Do::Sub(1)), ("RULES", Do::Sub(2))], sub, x, TOP, 38.0, 13.0);
        p.rule(x, TOP + 38.0, w);
        let y = TOP + 64.0;
        match sub {
            0 => {
                let cw = (w - 28.0) * 0.5;
                p.head("LET IT RUN", x, y, cw);
                p.para(Face::Mono, 13.0, "Day by day, every club looks after itself: games, signings, trades, coaches, contracts, the draft. It stops when there is something for you to decide, or when you say so.", x, y + 34.0, cw, 4, DIM);
                self.clock_row(p, l, x, y + 130.0, cw);
                p.head("WHICH CLUB IS YOURS", x, y + 230.0, cw);
                p.para(Face::Mono, 13.0, "None has to be. Take one over at any time, change to another, or give it back and only watch.", x, y + 264.0, cw, 3, DIM);
                let one = (cw - 30.0) / 4.0;
                for c in 0..8u8 {
                    let (cx, cy) = (x + (c % 4) as f32 * (one + 10.0), y + 316.0 + (c / 4) as f32 * 128.0);
                    let own = l.you == Some(c);
                    let lit = p.place(if own { Do::Open(Page::Team(c)) } else { Do::Take(c) }, cx, cy, one, 118.0);
                    p.rect(cx, cy, one, 118.0, if lit { LIME } else if own { BONE } else { PANEL }, 1.0);
                    p.logo(c, cx + one * 0.5, cy + 48.0, 72.0);
                    p.center(Face::Bold, 11.0, name(c), cx + one * 0.5, cy + 100.0, if lit || own { INK } else { BONE });
                }
                if l.you.is_some() {
                    let d = Do::Leave;
                    p.button(d, if self.sure == Some(d) { "SURE?" } else { "ONLY WATCH AGAIN" }, x, y + 584.0, 300.0, 44.0, false);
                }
                let rx = x + cw + 28.0;
                p.head("WHAT HAPPENED LATELY", rx, y, cw);
                let mut yy = y + 32.0;
                for t in l.wire.iter().rev().filter(|t| t.kind != Kind::Result).take(60) {
                    if yy + 26.0 > p.h - 80.0 {
                        break;
                    }
                    p.t(Face::Mono, 10.0, &format!("S{} W{}", t.year, t.week), rx, yy, DIM);
                    p.fit(Face::Mono, 12.0, &t.text, rx + 74.0, yy, cw - 80.0, BONE);
                    yy += 26.0;
                }
            }
            1 => {
                p.head("EVERY SEASON", x, y, w);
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
                    p.t(Face::Bold, 14.0, name(s.champion), x + 280.0, m - 10.0, LIME);
                    p.t(Face::Mono, 11.0, &format!("OVER THE {}", name(s.second)), x + 280.0, m + 12.0, DIM);
                    let cw = (w - 540.0) / 4.0;
                    for (j, (what, u)) in s.honors.iter().enumerate().take(4).filter(|h| h.1.1 != 0) {
                        let cx = x + 530.0 + j as f32 * cw;
                        let lit = p.place(Do::Open(Page::Person(*u)), cx, y + 6.0, cw - 10.0, one - 18.0);
                        if lit {
                            p.rect(cx, y + 6.0, cw - 10.0, one - 18.0, LIME, 1.0);
                        }
                        p.fit(Face::Mono, 10.0, what, cx + 10.0, m - 11.0, cw - 26.0, if lit { INK } else { DIM });
                        p.fit(Face::Bold, 14.0, &l.p(*u).name(), cx + 10.0, m + 11.0, cw - 26.0, if lit { INK } else { BONE });
                    }
                }
                if l.past.is_empty() {
                    p.t(Face::Mono, 13.0, "THE FIRST ONE IS STILL BEING PLAYED.", x, y + 44.0, DIM);
                }
                self.more_(p, l.past.len(), first, shown, x + w, y + 26.0, p.h - 72.0 - y - 26.0);
            }
            _ => {
                p.head("AS THE OWNERS HAVE VOTED", x, y, w);
                let r = &l.rules;
                let cw = (w - 80.0) / 5.0;
                for (i, (word, v)) in [("THE CAP", format!("{:.0}M", r.cap)), ("THE LEAST ANYBODY GETS", format!("{:.1}M", r.least)), ("PLACES ON A ROSTER", r.roster.to_string()), ("TRADES CLOSE AFTER", format!("WEEK {}", r.deadline)), ("ROUNDS IN THE DRAFT", r.rounds.to_string())].into_iter().enumerate() {
                    let cx = x + i as f32 * (cw + 20.0);
                    p.panel(cx, y + 30.0, cw, 160.0);
                    p.fit(Face::Mono, 12.0, word, cx + 22.0, y + 62.0, cw - 44.0, DIM);
                    p.fit(Face::Big, 50.0, &v, cx + 22.0, y + 130.0, cw - 44.0, BONE);
                }
                p.head("WHAT HAS CHANGED", x, y + 240.0, w);
                let mut yy = y + 276.0;
                for t in l.wire.iter().rev().filter(|t| t.kind == Kind::Rule).take(12) {
                    p.t(Face::Mono, 11.0, &format!("SEASON {}", t.year), x, yy, DIM);
                    p.t(Face::Mono, 13.0, &t.text, x + 120.0, yy, BONE);
                    yy += 30.0;
                }
            }
        }
    }

    // ---- One game ----
    fn game(&mut self, p: &mut P, l: &League, id: u32) {
        let (x, w) = (EDGE, p.w - 2.0 * EDGE);
        let Some(g) = l.game(id) else {
            p.t(Face::Mono, 14.0, "THAT WAS ANOTHER SEASON.", x, TOP + 30.0, DIM);
            return;
        };
        let bottom = p.h - 72.0;
        let h = 190.0;
        let mid = x + w * 0.5;
        for (i, c) in g.clubs().into_iter().enumerate() {
            let cx = if i == 0 { x } else { mid };
            p.rect(cx, TOP, w * 0.5, h, color(c), 1.0);
            let ink = on(color(c));
            let lx = if i == 0 { x + 110.0 } else { x + w - 110.0 };
            p.logo(c, lx, TOP + h * 0.5, 160.0);
            let r = self.known.table.iter().find(|r| r.club == c).copied().unwrap_or_default();
            let big = g.played.as_ref().map_or(String::new(), |q| q.score[i].to_string());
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
        p.center(Face::Big, 34.0, if g.played.is_some() { "FINAL" } else { "VS" }, mid, TOP + h * 0.5 - 10.0, LIME);
        p.center(Face::Mono, 11.0, &format!("{} {}", week_name(g.week), day_of(g)), mid, TOP + h * 0.5 + 28.0, BONE);
        let y = TOP + h + 14.0;
        let Some(q) = &g.played else {
            // Before it: what there is to do, and what is written about it.
            let yours = l.you.is_some_and(|c| g.has(c));
            let mut bx = x;
            if yours {
                p.button(Do::Play(g.id), "PLAY IT", bx, y, 230.0, 48.0, true);
                bx += 242.0;
            }
            p.button(Do::Watch(g.id), "WATCH IT", bx, y, 230.0, 48.0, !yours);
            p.button(Do::Sim(g.id), "WORK IT OUT", bx + 242.0, y, 230.0, 48.0, false);
            let o = l.odds(g.home, g.away);
            let (ox, ow) = (bx + 510.0, x + w - bx - 510.0);
            p.t(Face::Mono, 11.0, &format!("{} {}%", name(g.home), (o.home * 100.0).round()), ox, y + 12.0, BONE);
            p.right(Face::Mono, 11.0, &format!("{}% {}", (100.0 - 100.0 * o.home).round(), name(g.away)), ox + ow, y + 12.0, BONE);
            p.rect(ox, y + 28.0, ow * o.home, 14.0, color(g.home), 1.0);
            p.rect(ox + ow * o.home + 4.0, y + 28.0, ow * (1.0 - o.home) - 4.0, 14.0, color(g.away), 1.0);
            let y = y + 70.0;
            let left = w * 0.56;
            p.head("BEFORE IT", x, y + 6.0, left);
            let known = std::mem::replace(&mut self.known.news, margins::league::press::about(l, g, false).into_iter().filter(|s| s.tone != Tone::Viral).collect());
            self.stories(p, false, x, y + 28.0, left, bottom - y - 28.0);
            self.known.news = known;
            let (rx, rw) = (x + left + 28.0, w - left - 28.0);
            p.head("WHO TO WATCH", rx, y + 6.0, rw);
            for (i, c) in g.clubs().into_iter().enumerate() {
                let mut men: Vec<&Person> = l.club(c).fifteen.iter().map(|u| l.p(*u)).collect();
                men.sort_by_key(|q| std::cmp::Reverse(worth(l, q)));
                let cx = rx + i as f32 * (rw * 0.5 + 6.0);
                let cw = rw * 0.5 - 6.0;
                for (j, m) in men.iter().take(5).enumerate() {
                    let y = y + 30.0 + j as f32 * 66.0;
                    if y + 58.0 > bottom {
                        break;
                    }
                    let lit = p.place(Do::Open(Page::Person(m.uid)), cx, y, cw, 58.0);
                    p.rect(cx, y, cw, 58.0, if lit { LIME } else { PANEL }, 1.0);
                    p.rect(cx, y, 6.0, 58.0, color(c), 1.0);
                    let (ink, dim) = if lit { (INK, INK) } else { (BONE, DIM) };
                    p.t(Face::Big, 28.0, &worth(l, m).to_string(), cx + 20.0, y + 29.0, ink);
                    p.fit(Face::Bold, 14.0, &m.brief(), cx + 66.0, y + 20.0, cw - 80.0, ink);
                    p.t(Face::Mono, 11.0, &format!("{} / {}", m.pos.short(), m.kind()), cx + 66.0, y + 40.0, dim);
                }
            }
            return;
        };
        let sub = self.sub() as usize;
        p.tabs(&[("BOX SCORE", Do::Sub(0)), ("PLAY BY PLAY", Do::Sub(1)), ("THE PAPERS", Do::Sub(2)), ("INTERVIEWS", Do::Sub(3))], sub, x, y, 38.0, 13.0);
        p.right(Face::Mono, 11.0, if q.real { "PLAYED ON THE FIELD" } else { "WORKED OUT" }, x + w, y + 20.0, DIM);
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
                    p.t(Face::Big, 22.0, &q.score[i].to_string(), x + 350.0, yy, LIME);
                }
                let [a, b] = q.totals;
                let rows = [("YARDS", a.yards as f32, b.yards as f32), ("PASSING", a.pass as f32, b.pass as f32), ("RUNNING", a.rush as f32, b.rush as f32), ("FIRST DOWNS", a.firsts as f32, b.firsts as f32), ("THIRD DOWN %", 100.0 * a.thirds[0] as f32 / a.thirds[1].max(1) as f32, 100.0 * b.thirds[0] as f32 / b.thirds[1].max(1) as f32), ("TURNOVERS", a.away as f32, b.away as f32), ("SACKED", a.sacked as f32, b.sacked as f32)];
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
                            p.right(Face::Bold, 10.0, if **u == q.star { "WON IT" } else { "TO BLAME" }, cx + cw - 12.0, yy + 15.0, if lit { INK } else if **u == q.star { LIME } else { RED });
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
                for (i, s) in q.snaps.iter().enumerate().skip(first).take(shown) {
                    let yy = y + (i - first) as f32 * one;
                    let c = g.clubs()[s.side as usize & 1];
                    let weight = s.weight();
                    if i % 2 == 0 {
                        p.rect(x, yy, w - 14.0, one - 3.0, ROW, 0.45);
                    }
                    p.rect(x, yy, 6.0, one - 3.0, color(c), 1.0);
                    let m = yy + (one - 3.0) * 0.5;
                    p.t(Face::Mono, 12.0, &format!("Q{} {}:{:02}", s.quarter, s.left as u32 / 60, s.left as u32 % 60), x + 20.0, m, DIM);
                    p.t(Face::Bold, 12.0, short(c), x + 130.0, m, BONE);
                    p.t(Face::Mono, 12.0, &format!("{} & {} AT {}", ["1ST", "2ND", "3RD", "4TH"][(s.down as usize).clamp(1, 4) - 1], s.togo, spot(s.at)), x + 190.0, m, DIM);
                    p.fit(if weight > 1 { Face::Bold } else { Face::Mono }, 13.0, &tells(l, s), x + 430.0, m, w - 600.0, if weight > 2 { LIME } else { BONE });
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
                    p.t(Face::Bold, 12.0, s.outlet, rx, yy, LIME);
                    yy = p.para(Face::Mono, 13.0, &s.body, rx, yy + 24.0, rw, 4, BONE) + 16.0;
                }
                // What was written while it went on, the last of it first.
                p.head("WHILE IT WENT ON", rx, yy + 8.0, rw);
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
                        p.t(Face::Bold, 12.0, post.handle, rx, yy, LIME);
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

    // ---- The draft ----
    fn draft(&mut self, p: &mut P, l: &League) {
        let (x, w) = (EDGE, p.w - 2.0 * EDGE);
        let bottom = p.h - 72.0;
        let r = &l.draft;
        let left = w * 0.27;
        // Who is on the clock.
        let h = 210.0;
        let now = l.on_the_clock().filter(|_| l.draft_goes_on());
        match now {
            Some(k) => {
                let c = k.owner;
                let ink = on(color(c));
                p.rect(x, TOP, left, h, color(c), 1.0);
                p.t(Face::Mono, 12.0, &format!("ROUND {}, PICK {}", k.round, r.taken.len() + 1), x + 22.0, TOP + 28.0, ink);
                p.logo(c, x + 78.0, TOP + 100.0, 100.0);
                p.fit(Face::Big, 38.0, name(c), x + 142.0, TOP + 90.0, left - 160.0, ink);
                p.t(Face::Bold, 13.0, if l.you == Some(c) { "YOUR PICK: CHOOSE SOMEBODY" } else { "ON THE CLOCK" }, x + 142.0, TOP + 128.0, ink);
                if k.from != c {
                    p.t(Face::Mono, 11.0, &format!("CAME FROM THE {}", name(k.from)), x + 22.0, TOP + 184.0, ink);
                }
            }
            None => {
                p.panel(x, TOP, left, h);
                p.t(Face::Big, 40.0, if l.week == DRAFT { "IT IS DONE" } else { "NOT YET" }, x + 24.0, TOP + 70.0, BONE);
                p.para(Face::Mono, 13.0, if l.week == DRAFT { "Whoever wasn't chosen goes into the pool when camp begins." } else { "The draft is held after free agency. Here are those who will be in it." }, x + 24.0, TOP + 124.0, left - 48.0, 3, DIM);
            }
        }
        if now.is_some() {
            let one = (left - 20.0) / 3.0;
            p.button(Do::One, "ONE PICK", x, TOP + h + 12.0, one, 44.0, l.you.is_none_or(|c| now.is_some_and(|k| k.owner != c)));
            if l.you.is_some() {
                p.button(Do::Mine, "TO MY PICK", x + one + 10.0, TOP + h + 12.0, one, 44.0, false);
            }
            p.button(Do::All, "ALL OF IT", x + 2.0 * (one + 10.0), TOP + h + 12.0, one, 44.0, false);
        }
        // What the rooms say.
        let y = TOP + h + 84.0;
        p.head("FROM THE ROOMS", x, y, left);
        let mut yy = y + 30.0;
        for (c, t) in r.talk.iter().rev() {
            if yy + 40.0 > bottom {
                break;
            }
            p.rect(x, yy - 10.0, 5.0, 34.0, color(*c), 1.0);
            p.t(Face::Bold, 11.0, short(*c), x + 16.0, yy, DIM);
            yy = p.para(Face::Mono, 12.0, t, x + 16.0, yy + 18.0, left - 30.0, 2, BONE) + 12.0;
        }
        // Everybody who can be chosen, as this club (or yours) sees them.
        let bx = x + left + 28.0;
        let bw = w * 0.44;
        let eyes = l.you.or(now.map(|k| k.owner));
        p.head("THE BOARD: WHAT THEY COULD BECOME", bx, TOP + 10.0, bw);
        let board = l.board(eyes);
        let one = 44.0;
        let y0 = TOP + 32.0;
        let shown = ((bottom - y0) / one) as usize;
        let first = self.from(board.len(), shown);
        for (i, (u, v)) in board.iter().enumerate().skip(first).take(shown) {
            let yy = y0 + (i - first) as f32 * one;
            let q = l.p(*u);
            let lit = p.row(Do::Choose(*u), bx, yy, bw - 14.0, one - 4.0, i % 2 == 0);
            let (ink, dim) = if lit { (INK, INK) } else { (BONE, DIM) };
            let m = yy + (one - 4.0) * 0.5;
            p.right(Face::Mono, 12.0, &(i + 1).to_string(), bx + 32.0, m, dim);
            p.t(Face::Bold, 12.0, q.pos.short(), bx + 46.0, m, dim);
            p.fit(Face::Bold, 14.0, &q.name(), bx + 84.0, m, bw * 0.34, ink);
            p.fit(Face::Mono, 11.0, &q.school.to_uppercase(), bx + 84.0 + bw * 0.36, m, bw * 0.24, dim);
            p.t(Face::Mono, 12.0, &q.age.to_string(), bx + bw * 0.80, m, dim);
            p.right(Face::Big, 22.0, &format!("{v:.0}"), bx + bw - 28.0, m, if lit { INK } else { tint(*v) });
        }
        self.more_(p, board.len(), first, shown, bx + bw, y0, bottom - y0);
        if board.is_empty() {
            p.t(Face::Mono, 13.0, "NOBODY IS LEFT.", bx, y0 + 20.0, DIM);
        }
        // What has been chosen, and what is to come.
        let (cx, cw) = (bx + bw + 28.0, w - left - bw - 56.0);
        p.head("PICKS", cx, TOP + 10.0, cw);
        let n = r.order.len();
        let one = 40.0;
        let shown = ((bottom - y0) / one) as usize;
        let first = r.taken.len().saturating_sub(shown / 2).min(n.saturating_sub(shown));
        for (i, k) in r.order.iter().enumerate().skip(first).take(shown) {
            let yy = y0 + (i - first) as f32 * one;
            let m = yy + (one - 4.0) * 0.5;
            p.rect(cx, yy, cw, one - 4.0, if i == r.taken.len() { ROW } else { PANEL }, 1.0);
            p.rect(cx, yy, 5.0, one - 4.0, color(k.owner), 1.0);
            p.t(Face::Mono, 11.0, &format!("{}.{}", k.round, i % 8 + 1), cx + 14.0, m, DIM);
            p.logo(k.owner, cx + 70.0, m, 28.0);
            match r.taken.get(i) {
                Some(u) => {
                    let q = l.p(*u);
                    let lit = p.place(Do::Open(Page::Person(*u)), cx, yy, cw, one - 4.0);
                    p.fit(Face::Bold, 13.0, &format!("{} {}", q.pos.short(), q.brief()), cx + 96.0, m, cw - 106.0, if lit { LIME } else { BONE });
                }
                None => drop(p.t(Face::Mono, 12.0, if i == r.taken.len() { "ON THE CLOCK" } else { short(k.owner) }, cx + 96.0, m, if i == r.taken.len() { LIME } else { LINE })),
            }
        }
        let _ = Pos::Line;
        let _ = nick;
    }
}

/// A play in a line.
fn tells(l: &League, s: &margins::league::record::Snap) -> String {
    use margins::league::record::End;
    let n = |u: u32| if u == 0 { "SOMEBODY".to_string() } else { l.p(u).last.to_uppercase() };
    let by = if s.stop != 0 { format!(", STOPPED BY {}", n(s.stop)) } else { String::new() };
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
        End::Safety => format!("SAFETY: {} BROUGHT DOWN AT HOME{by}", n(s.ball)),
        End::Flag => "A FLAG".into(),
        End::Tackled | End::Out => {
            let how = if s.pass { format!("{} TO {} FOR {}", n(s.passer), n(s.ball), s.yards) } else { format!("{} RUNS FOR {}", n(s.ball), s.yards) };
            format!("{how}{}{}", if s.end == End::Out { ", OUT OF BOUNDS".into() } else { by }, if s.stopped { ". STOPPED ON FOURTH DOWN" } else if s.first { ". FIRST DOWN" } else { "" })
        }
    }
}
