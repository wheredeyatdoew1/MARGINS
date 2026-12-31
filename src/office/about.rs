//! Everything there is to know about a club, and what somebody can change about it: its name, its letters and its logo,
//! where it comes from, every season it has played, what it has managed, the books, and the Hall of Fame.

use super::pages::{EDGE, P, TOP, color, name, second, short};
use super::{Do, Event, Office, Page};
use crate::kit::{BONE, C, DIM, Face, INK, LIT, LINE, PANEL, ROW, on};
use margins::brand::{self, SHAPES, Sign};
use margins::league::about::{self, Entry, Feat, Mark, TRIES, Time, Won};
use margins::league::{League, week_name};
use margins::stage::{self, CLUBS};

const SUBS: [&str; 6] = ["OVERVIEW", "CUSTOMIZE", "HISTORY", "ACHIEVEMENTS", "LEAGUE RECORDS", "HALL OF FAME"];

/// What can be written about a club, from this number of [`Do::Named`] on: its town, its name, its letters, the day it
/// was founded, who they are, and what they tell.
pub const WRITES: u8 = 100;
const LONG: [usize; 6] = [brand::LONG[0], brand::LONG[1], brand::LONG[2], 44, 240, 420];

/// What is worked out about a club once.
#[derive(Default)]
pub struct Known {
    stamp: (u64, u8),
    times: Vec<Time>,
    games: Vec<Won>,
    feats: Vec<Feat>,
    marks: Vec<Entry>,
}

/// How long something may be that is written under this number, and whether it is a name.
pub fn long(k: u8) -> (usize, bool) {
    if k == super::mixer::HEX { (7, true) } else if k >= super::who::WHO { (super::who::LONG[(k - super::who::WHO) as usize % 11], false) } else if k < WRITES { (super::setup::LONG, true) } else { (LONG[(k - WRITES) as usize % 6], k < WRITES + 3) }
}

/// The colours a club's shield is drawn in.
fn two(l: &League, c: u8) -> [C; 2] {
    let p = l.kit(Some(c)).paint;
    [p.base, p.second]
}

impl Office {
    fn looks_up(&mut self, l: &League, c: u8) {
        if self.told.stamp != (self.changed, c) || self.told.feats.is_empty() {
            self.told = Known { stamp: (self.changed, c), times: l.times(c), games: l.every_game(c), feats: l.feats(c), marks: l.marks(c) };
        }
    }

    pub(super) fn about(&mut self, p: &mut P, l: &League, c: u8) {
        self.looks_up(l, c);
        let (x, w) = (EDGE, p.w - 2.0 * EDGE);
        let bottom = p.h - 72.0;
        p.rect(x, TOP, w, 118.0, color(c), 1.0);
        p.rect(x, TOP + 110.0, w, 8.0, second(c), 1.0);
        let ink = on(color(c));
        p.logo(c, x + 78.0, TOP + 59.0, 104.0);
        p.t(Face::Mono, 13.0, &CLUBS[c as usize].town, x + 154.0, TOP + 30.0, ink);
        p.fit(Face::Big, 50.0, name(c), x + 154.0, TOP + 76.0, w * 0.45, ink);
        let sum = all_time(&self.told.times);
        let mut fx = x + w - 20.0;
        for (word, v) in [("TITLES", sum.titles.to_string()), ("ALL TIME", sum.row.text()), ("SEASONS", self.told.times.len().to_string())] {
            let fw = p.wide(Face::Big, 30.0, &v).max(p.wide(Face::Mono, 10.0, word));
            p.right(Face::Mono, 10.0, word, fx, TOP + 36.0, ink);
            p.right(Face::Big, 30.0, &v, fx, TOP + 72.0, ink);
            fx -= fw + 34.0;
        }
        let y = TOP + 132.0;
        let sub = (self.sub() as usize).min(SUBS.len() - 1);
        let list: Vec<(&str, Do)> = SUBS.iter().enumerate().map(|(i, s)| (*s, Do::Sub(i as u8))).collect();
        p.tabs(&list, sub, x, y, 38.0, 13.0);
        p.rule(x, y + 38.0, w);
        p.button(Do::Open(Page::Team(c)), "THE TEAM", x + w - 170.0, y, 170.0, 34.0, false);
        let (y, h) = (y + 58.0, bottom - y - 58.0);
        match sub {
            0 => self.who_they_are(p, l, c, x, y, w, h),
            1 => self.customs(p, l, c, x, y, w, h),
            2 => self.seasons(p, l, x, y, w, h),
            3 => self.managed(p, c, x, y, w, h),
            4 => self.books(p, l, c, x, y, w, h),
            _ => self.fame(p, l, Some(c), x, y, w, h),
        }
    }

    #[allow(clippy::too_many_arguments)]
    fn who_they_are(&mut self, p: &mut P, l: &League, c: u8, x: f32, y: f32, w: f32, h: f32) {
        let lw = (w * 0.34).min(h * 0.62);
        p.rect(x, y, lw, lw, color(c), 1.0);
        p.logo(c, x + lw * 0.5, y + lw * 0.5, lw * 0.86);
        let sum = all_time(&self.told.times);
        let best = self.told.times.iter().filter(|t| !t.now).min_by_key(|t| (!t.champion, t.place));
        let facts = [
            ("FOUNDED", l.founded(c).to_uppercase()),
            ("IN THE LEAGUE", format!("{}{}", l.called(l.half(c), Some(l.division(c))), if l.you == Some(c) { " / YOU RUN THEM" } else { "" })),
            ("BEST SEASON", best.map_or("STILL TO COME".into(), |t| format!("SEASON {}: {}, {}", t.year, t.row.text(), about::ended(t)))),
            ("AFTER THE SEASON", if sum.after == [0, 0] { "NEVER GOT THAT FAR".into() } else { format!("{} WON, {} LOST", sum.after[0], sum.after[1]) }),
        ];
        let one = ((h - lw - 16.0) / facts.len() as f32).min(62.0);
        for (i, (word, v)) in facts.iter().enumerate() {
            let y = y + lw + 16.0 + i as f32 * one;
            p.t(Face::Mono, 10.0, word, x, y + one * 0.24, DIM);
            p.fit(Face::Bold, 15.0, v, x, y + one * 0.62, lw, BONE);
        }
        let (rx, rw) = (x + lw + 40.0, w - lw - 40.0);
        p.head("BIOGRAPHY", rx, y + 8.0, rw);
        let at = p.para(Face::Mono, 16.0, &l.bio(c), rx, y + 44.0, rw, 5, BONE);
        p.head("LORE", rx, at + 24.0, rw);
        let at = p.para(Face::Mono, 16.0, &l.lore(c), rx, at + 60.0, rw, 8, BONE);
        let y0 = at + 24.0;
        p.head("THE LAST SEASONS", rx, y0, rw);
        let cw = 172.0;
        let n = (((rw + 10.0) / (cw + 10.0)) as usize).max(1);
        let ch = (y + h - y0 - 30.0).min(150.0);
        if ch < 90.0 {
            return;
        }
        for (i, t) in self.told.times.iter().rev().take(n).enumerate() {
            let cx = rx + i as f32 * (cw + 10.0);
            p.rect(cx, y0 + 26.0, cw, ch, PANEL, 1.0);
            p.rect(cx, y0 + 26.0, cw, 5.0, if t.champion { LIT } else { color(c) }, 1.0);
            p.t(Face::Mono, 11.0, &format!("SEASON {}", t.year), cx + 16.0, y0 + 50.0, DIM);
            p.t(Face::Big, 32.0, &t.row.text(), cx + 16.0, y0 + 26.0 + ch * 0.52, BONE);
            p.fit(Face::Bold, 11.0, about::ended(t), cx + 16.0, y0 + 26.0 + ch * 0.82, cw - 28.0, if t.champion { LIT } else { DIM });
        }
        if self.told.times.is_empty() {
            p.t(Face::Mono, 12.0, "NOT A GAME YET.", rx, y0 + 40.0, DIM);
        }
    }

    // ---- What can be changed ----
    #[allow(clippy::too_many_arguments)]
    fn customs(&mut self, p: &mut P, l: &League, c: u8, x: f32, y: f32, w: f32, h: f32) {
        let brand = &l.club(c).brand;
        let lw = (w * 0.40).round();
        // Its names.
        p.head("NAME", x, y + 8.0, lw);
        let club = &CLUBS[c as usize];
        for (i, (word, now)) in [("TOWN", &club.town), ("NAME", &club.name), ("LETTERS", &club.short)].into_iter().enumerate() {
            let y = y + 32.0 + i as f32 * 56.0;
            p.t(Face::Mono, 11.0, word, x, y + 23.0, DIM);
            self.field(p, WRITES + i as u8, now, x + 84.0, y, lw - 84.0, 46.0);
        }
        let mut at = y + 32.0 + 3.0 * 56.0;
        p.t(Face::Mono, 11.0, "FOUNDED", x, at + 23.0, DIM);
        self.field(p, WRITES + 3, &l.founded(c), x + 84.0, at, lw - 84.0, 46.0);
        at += 76.0;
        let left = y + h - at;
        for (i, (word, now)) in [("BIOGRAPHY", l.bio(c)), ("LORE", l.lore(c))].into_iter().enumerate() {
            let bh = (left - 20.0) * [0.40, 0.60][i];
            self.writes(p, WRITES + 4 + i as u8, word, &now, x, at, lw, bh - 12.0);
            at += bh + 8.0;
        }
        // Its logo.
        let (rx, rw) = (x + lw + 36.0, w - lw - 36.0);
        p.head("LOGO", rx, y + 8.0, rw);
        let two = two(l, c);
        let k = match brand.sign {
            Sign::Crest(k) => k,
            _ => 0,
        };
        let mut list = vec![Sign::First];
        // (Those with a shield from the start have just that one shield.)
        list.push(Sign::Crest(if matches!(brand.sign, Sign::Crest(_)) { k } else { shape(c) }));
        list.extend(self.pictures.iter().map(|n| Sign::Picture(n.clone())));
        let cols = ((rw / 150.0) as usize).max(3);
        let cell = (rw + 10.0) / cols as f32 - 10.0;
        let foot = 26.0;
        let y0 = y + 32.0;
        let tools = 112.0;
        let dyes = 216.0;
        let rows = (((h - 32.0 - tools - dyes) / (cell + foot + 10.0)) as usize).max(1);
        let shown = rows * cols;
        let first = self.from(list.len().div_ceil(cols), rows) * cols;
        crate::kit::signs_ahead(&list[first..(first + shown).min(list.len())], c, two, &CLUBS[c as usize].short, (cell - 26.0) * p.k);
        for (i, s) in list.iter().enumerate().skip(first).take(shown) {
            let j = i - first;
            let (cx, cy) = (rx + (j % cols) as f32 * (cell + 10.0), y0 + (j / cols) as f32 * (cell + foot + 10.0));
            let lit = p.place(Do::Logo(i as u16), cx, cy, cell, cell + foot);
            let own = *s == brand.sign;
            p.rect(cx, cy, cell, cell, color(c), 1.0);
            let z = p.k;
            crate::kit::sign(p.out, s, c, two, &CLUBS[c as usize].short, (cx + cell * 0.5) * z, (cy + cell * 0.5) * z, (cell - 26.0) * z);
            p.rect(cx, cy + cell, cell, foot, if own { LIT } else if lit { BONE } else { PANEL }, 1.0);
            let word = match s {
                Sign::First => "FIRST LOGO".to_string(),
                Sign::Crest(_) => "CREST".into(),
                Sign::Picture(n) => n.trim_end_matches(".png").to_uppercase(),
            };
            p.fit(Face::Bold, 11.0, &word, cx + 10.0, cy + cell + foot * 0.5, cell - 20.0, if own || lit { INK } else { BONE });
            if lit || own {
                p.frame(cx, cy, cell, cell + foot, 3.0, if own { LIT } else { BONE });
            }
        }
        self.more_(p, list.len().div_ceil(cols), first / cols, rows, rx + rw + 12.0, y0, rows as f32 * (cell + foot + 10.0) - 10.0);
        // What there is to do about them.
        let ty = y + h - tools - dyes + 8.0;
        let bw = (rw - 20.0) / 3.0;
        p.button(Do::Import, "IMPORT A LOGO", rx, ty, bw, 42.0, true);
        p.button(Do::Folder, "OPEN THE FOLDER", rx + bw + 10.0, ty, bw, 42.0, false);
        let d = Do::Restore;
        p.button(d, if self.sure == Some(d) { "SURE? ALL OF IT" } else { "AS IT WAS FROM THE START" }, rx + 2.0 * (bw + 10.0), ty, bw, 42.0, false);
        if matches!(brand.sign, Sign::Crest(_)) {
            for (i, (word, own, n)) in [("SHIELD", k % 6, 6), ("PATTERN", k / 6, SHAPES / 6)].into_iter().enumerate() {
                let (bx, half) = (rx + i as f32 * (rw * 0.5 + 5.0), rw * 0.5 - 5.0);
                p.rect(bx, ty + 54.0, half, 40.0, PANEL, 1.0);
                p.center(Face::Bold, 12.0, &format!("{word} {} OF {n}", own + 1), bx + half * 0.5, ty + 74.0, BONE);
                for (by, bx) in [(-1i8, bx), (1, bx + half - 44.0)] {
                    let lit = p.place(Do::Shield(i as u8, by), bx, ty + 54.0, 44.0, 40.0);
                    p.rect(bx, ty + 54.0, 44.0, 40.0, if lit { LIT } else { ROW }, 1.0);
                    p.center(Face::Big, 18.0, if by < 0 { "<" } else { ">" }, bx + 22.0, ty + 74.0, if lit { INK } else { BONE });
                }
            }
        } else {
            p.para(Face::Mono, 11.0, "A SQUARE PNG WITH A TRANSPARENT BACKGROUND, BEST 1080 BY 1080. DROPPING ONE ON THE WINDOW WORKS TOO. IT GOES ON THE UNITS, THE MENUS AND THE BOARDS.", rx, ty + 64.0, rw, 2, DIM);
        }
        // The two colours it has on pages and boards.
        let y = y + h - dyes + 14.0;
        p.head("SCREEN COLORS", rx, y, rw - 60.0);
        p.reset(Do::Reset, rx + rw - 42.0, y - 21.0, 42.0, self.sure == Some(Do::Reset), brand.ui.is_some());
        let two = [color(c), second(c)];
        let own = (self.wardrobe.slot as usize).min(1);
        let sw = 168.0;
        for (i, (word, ink)) in ["PRIMARY", "SECONDARY"].into_iter().zip(two).enumerate() {
            let (cx, cy) = (rx, y + 34.0 + i as f32 * 76.0);
            let lit = p.place(Do::Slot(i as u8), cx, cy, sw, 66.0);
            p.rect(cx, cy, sw, 66.0, ink, 1.0);
            p.fit(Face::Bold, 13.0, word, cx + 14.0, cy + 33.0, sw - 28.0, on(ink));
            p.frame(cx, cy, sw, 66.0, if i == own { 4.0 } else { 1.4 }, if i == own { LIT } else if lit { BONE } else { LINE });
        }
        self.inks(p, two[own], rx + sw + 20.0, y + 34.0, rw - sw - 20.0, 142.0);
    }

    /// A box somebody can write more than a line in.
    #[allow(clippy::too_many_arguments)]
    pub(super) fn writes(&self, p: &mut P, k: u8, word: &str, what: &str, x: f32, y: f32, w: f32, h: f32) {
        let lit = p.place(Do::Named(k), x, y, w, h);
        let own = self.typing.as_ref().filter(|t| t.0 == k);
        p.rect(x, y, w, h, INK, 1.0);
        p.frame(x, y, w, h, 1.6, if lit || own.is_some() { LIT } else { LINE });
        p.t(Face::Mono, 10.0, word, x + 16.0, y + 18.0, DIM);
        let left = own.map_or(String::new(), |t| format!("{} LEFT / ENTER", long(k).0 - t.1.len()));
        p.right(Face::Mono, 10.0, if own.is_some() { &left } else { "CHANGE" }, x + w - 14.0, y + 18.0, if lit || own.is_some() { LIT } else { DIM });
        let mut t = own.map_or(what, |t| t.1.as_str()).to_string();
        if own.is_some() && (self.clock * 2.0) as u32 % 2 == 0 {
            t.push('_');
        }
        // (As large as all of it fits.)
        let high = [15.0, 13.0, 12.0, 11.0, 10.0, 9.0].into_iter().find(|high| {
            let lines = crate::kit::wrap(Face::Mono.at(high * p.k), &t, (w - 32.0) * p.k).len() as f32;
            46.0 + lines * high * 1.75 <= h
        }).unwrap_or(9.0);
        p.para(Face::Mono, high, &t, x + 16.0, y + 46.0, w - 32.0, (((h - 40.0) / (high * 1.75)) as usize).max(1), BONE);
    }

    /// What is there now, for somebody who begins to change it.
    pub(super) fn written(&self, k: u8) -> String {
        let (Page::About(c), Some(l)) = (self.at, &self.l) else { return String::new() };
        let club = &CLUBS[c as usize];
        match k - WRITES {
            0 => club.town.clone(),
            1 => club.name.clone(),
            2 => club.short.clone(),
            3 => l.founded(c),
            4 => l.bio(c),
            _ => l.lore(c),
        }
    }
    /// It is that from now on (nothing: what it was from the start).
    pub(super) fn rewritten(&mut self, k: u8, t: String) {
        let (Page::About(c), Some(l)) = (self.at, &mut self.l) else { return };
        let first = stage::first(c as usize);
        let club = &mut l.clubs[c as usize];
        let (at, was) = match k - WRITES {
            0 => (&mut club.brand.town, Some(&first.town)),
            1 => (&mut club.brand.name, Some(&first.name)),
            2 => (&mut club.brand.short, Some(&first.short)),
            3 => (&mut club.about.founded, None),
            4 => (&mut club.about.bio, Some(&first.about)),
            _ => (&mut club.about.lore, None),
        };
        *at = if was == Some(&t) { String::new() } else { t };
        self.branded();
    }

    /// Something about a club has changed: everybody sees it from now on, and it is kept.
    fn branded(&mut self) {
        if let Some(l) = &self.l {
            brand::wears(l);
        }
        self.touched();
        self.save();
    }

    /// One of its two colours on pages and boards.
    pub(super) fn brands_in(&mut self, c: u8, ink: C) {
        let slot = (self.wardrobe.slot as usize).min(1);
        if let Some(l) = &mut self.l {
            let mut two = margins::brand::hues(c as usize);
            two[slot] = ink;
            l.clubs[c as usize].brand.ui = Some(two);
        }
        self.branded();
    }

    pub(super) fn brands(&mut self, d: Do) -> Event {
        let Page::About(c) = self.at else { return Event::Nothing };
        match d {
            Do::Import => {
                self.asks = crate::finder::asks();
                if self.asks.is_none() {
                    self.say("DROP A PNG ON THE WINDOW");
                }
                return Event::Nothing;
            }
            Do::Folder => {
                if let Some(f) = brand::folder() {
                    let _ = std::fs::create_dir_all(&f);
                    crate::finder::opens(&f);
                    self.say("PNG PICTURES PUT IN THERE CAN BE CHOSEN HERE");
                }
                return Event::Nothing;
            }
            _ => {}
        }
        let again = matches!(d, Do::Restore | Do::Reset) && self.asked(d);
        let Some(l) = &mut self.l else { return Event::Nothing };
        let club = &mut l.clubs[c as usize];
        match d {
            Do::Slot(k) => {
                self.wardrobe.slot = k;
                return Event::Nothing;
            }
            Do::Reset if again => club.brand.ui = None,
            Do::Reset => return Event::Nothing,
            Do::Logo(0) => club.brand.sign = Sign::First,
            Do::Logo(1) => club.brand.sign = if let Sign::Crest(k) = club.brand.sign { Sign::Crest(k) } else { Sign::Crest(shape(c)) },
            Do::Logo(i) => match self.pictures.get(i as usize - 2) {
                Some(n) => club.brand.sign = Sign::Picture(n.clone()),
                None => return Event::Nothing,
            },
            Do::Shield(which, by) => {
                if let Sign::Crest(k) = &mut club.brand.sign {
                    let turns = |v: u8, n: u8| (v as i8 + by).rem_euclid(n as i8) as u8;
                    *k = if which == 0 { *k / 6 * 6 + turns(*k % 6, 6) } else { turns(*k / 6, SHAPES / 6) * 6 + *k % 6 };
                }
            }
            Do::Restore if again => (club.brand, club.about) = Default::default(),
            _ => return Event::Nothing,
        }
        self.branded();
        Event::Nothing
    }

    /// Somebody has chosen a picture somewhere: it is kept with the others, and is this club's logo.
    pub fn imports(&mut self, file: &std::path::Path) {
        let Page::About(c) = self.at else { return };
        match brand::imports(file) {
            Ok(n) => {
                self.pictures = brand::pictures();
                if let Some(l) = &mut self.l {
                    l.clubs[c as usize].brand.sign = Sign::Picture(n);
                }
                self.branded();
                self.say(format!("THE LOGO OF THE {} NOW", name(c)));
            }
            Err(e) => self.say(e),
        }
    }

    // ---- What they have done ----
    #[allow(clippy::too_many_arguments)]
    fn seasons(&mut self, p: &mut P, l: &League, x: f32, y: f32, w: f32, h: f32) {
        let _ = l;
        let lw = w * 0.60;
        let at = [0.0, 0.20, 0.33, 0.47, 0.60, 0.72];
        for (t, u) in ["SEASON", "RECORD", "PLACE", "POINTS", "AFTER IT", "HOW IT ENDED"].iter().zip(at) {
            p.t(Face::Mono, 11.0, t, x + 18.0 + u * lw, y + 10.0, DIM);
        }
        let one = 44.0;
        let shown = ((h - 28.0) / one) as usize;
        let first = self.from(self.told.times.len(), shown);
        for (i, t) in self.told.times.iter().rev().skip(first).take(shown).enumerate() {
            let y = y + 28.0 + i as f32 * one;
            if i % 2 == 0 {
                p.rect(x, y, lw, one - 4.0, ROW, 0.45);
            }
            let m = y + (one - 4.0) * 0.5;
            let c = if t.champion { LIT } else { BONE };
            p.t(Face::Big, 20.0, &format!("SEASON {}", t.year), x + 18.0, m, c);
            p.t(Face::Bold, 15.0, &t.row.text(), x + 18.0 + at[1] * lw, m, c);
            p.t(Face::Mono, 14.0, &format!("{} OF {}", t.place, t.of), x + 18.0 + at[2] * lw, m, BONE);
            p.t(Face::Mono, 14.0, &format!("{}-{}", t.row.made, t.row.allowed), x + 18.0 + at[3] * lw, m, DIM);
            p.t(Face::Mono, 14.0, &if t.after == [0, 0] { "-".into() } else { format!("{}-{}", t.after[0], t.after[1]) }, x + 18.0 + at[4] * lw, m, DIM);
            p.fit(Face::Bold, 13.0, about::ended(t), x + 18.0 + at[5] * lw, m, lw * 0.26, c);
        }
        if self.told.times.is_empty() {
            p.t(Face::Mono, 13.0, "THEY HAVEN'T PLAYED A GAME YET.", x, y + 40.0, DIM);
        }
        self.more_(p, self.told.times.len(), first, shown, x + lw + 12.0, y + 28.0, h - 28.0);
        // All of it together.
        let (rx, rw) = (x + lw + 44.0, w - lw - 44.0);
        p.head("ALL TIME", rx, y + 8.0, rw);
        let sum = all_time(&self.told.times);
        let g = &self.told.games;
        let by = |g: &Won| g.score[0] as i32 - g.score[1] as i32;
        let says = |g: Option<&Won>| g.map_or(["-".into(), String::new()], |g| [format!("{}-{}", g.score[0], g.score[1]), format!("{}, SEASON {}, {}", name(g.foe), g.year, week_name(g.week))]);
        let (mut run, mut most) = (0, [0; 2]);
        for g in g {
            let s = by(g).signum();
            run = if s == 0 { 0 } else if run * s > 0 { run + s } else { s };
            most = [most[0].max(run), most[1].max(-run)];
        }
        let plain = |a: String, b: String| [a, b];
        let n = sum.row.won + sum.row.lost + sum.row.tied;
        let rows: [(&str, [String; 2]); 8] = [
            ("RECORD", plain(sum.row.text(), if n == 0 { String::new() } else { format!("{:.0}% WON", sum.row.rate() * 100.0) })),
            ("AFTER THE SEASON", plain(format!("{}-{}", sum.after[0], sum.after[1]), format!("{} TITLE{}", sum.titles, if sum.titles == 1 { "" } else { "S" }))),
            ("POINTS", plain(format!("{}-{}", sum.row.made, sum.row.allowed), if n == 0 { String::new() } else { format!("{:.1} TO {:.1} A GAME", sum.row.made as f32 / n as f32, sum.row.allowed as f32 / n as f32) })),
            ("BIGGEST WIN", says(g.iter().filter(|g| by(g) > 0).max_by_key(|g| by(g)))),
            ("WORST DAY", says(g.iter().filter(|g| by(g) < 0).min_by_key(|g| by(g)))),
            ("MOST POINTS", says(g.iter().max_by_key(|g| g.score[0]))),
            ("LONGEST RUN", plain(format!("{} WON", most[0]), "IN A ROW".into())),
            ("LONGEST DROUGHT", plain(format!("{} LOST", most[1]), "IN A ROW".into())),
        ];
        let one = ((h - 30.0) / rows.len() as f32).min(76.0);
        for (i, (word, [big, small])) in rows.iter().enumerate() {
            let y = y + 30.0 + i as f32 * one;
            p.rect(rx, y, rw, one - 8.0, PANEL, 1.0);
            p.t(Face::Mono, 11.0, word, rx + 18.0, y + (one - 8.0) * 0.5, DIM);
            p.right(Face::Big, 24.0, big, rx + rw - 18.0, y + (one - 8.0) * 0.36, BONE);
            let sw = p.wide(Face::Mono, 10.0, small).min(rw - 190.0);
            p.fit(Face::Mono, 10.0, small, rx + rw - 18.0 - sw, y + (one - 8.0) * 0.76, sw + 1.0, DIM);
        }
    }

    #[allow(clippy::too_many_arguments)]
    fn managed(&mut self, p: &mut P, c: u8, x: f32, y: f32, w: f32, h: f32) {
        let feats = &self.told.feats;
        let n = feats.iter().filter(|f| !f.years.is_empty()).count();
        p.head(&format!("{n} OF {}", feats.len()), x, y + 8.0, w);
        let (cols, gap) = (4, 14.0);
        let cw = (w - gap * (cols - 1) as f32) / cols as f32;
        let ch = (h - 34.0) / feats.len().div_ceil(cols) as f32 - gap;
        for (i, f) in feats.iter().enumerate() {
            let (cx, cy) = (x + (i % cols) as f32 * (cw + gap), y + 34.0 + (i / cols) as f32 * (ch + gap));
            let from = p.out.len();
            let done = !f.years.is_empty();
            p.rect(cx, cy, cw, ch, if done { PANEL } else { INK }, 1.0);
            p.frame(cx, cy, cw, ch, 1.4, LINE);
            if done {
                p.rect(cx, cy, 8.0, ch, color(c), 1.0);
                p.rect(cx + cw - 30.0, cy + 14.0, 16.0, 16.0, LIT, 1.0);
            }
            p.fit(Face::Wide, 15.0, f.name, cx + 26.0, cy + 26.0, cw - 70.0, if done { BONE } else { DIM });
            p.para(Face::Mono, 12.0, f.what, cx + 26.0, cy + 56.0, cw - 46.0, 3, DIM);
            let foot = cy + ch - 24.0;
            if done {
                let last = f.years[f.years.len() - 1];
                let t = if f.years.len() == 1 { format!("SEASON {last}") } else { format!("{} TIMES, LAST IN SEASON {last}", f.years.len()) };
                p.fit(Face::Bold, 12.0, &t, cx + 26.0, foot, cw - 46.0, LIT);
            } else if let Some([a, b]) = f.so_far {
                p.bar(cx + 26.0, foot - 4.0, cw - 130.0, 8.0, a as f32 / b as f32, BONE);
                p.right(Face::Mono, 12.0, &format!("{a}/{b}"), cx + cw - 20.0, foot, DIM);
            } else {
                p.t(Face::Mono, 12.0, "NOT YET", cx + 26.0, foot, DIM);
            }
            p.comes(from, cx, cy, cw, ch, 0.012 * i as f32, if done { color(c) } else { ROW });
        }
    }

    #[allow(clippy::too_many_arguments)]
    fn books(&mut self, p: &mut P, l: &League, c: u8, x: f32, y: f32, w: f32, h: f32) {
        let side = (self.side() as usize).min(2);
        p.tabs(&[("IN A SEASON", Do::Side(0)), ("OVER A CAREER", Do::Side(1)), ("THE LONGEST", Do::Side(2))], side, x, y - 6.0, 34.0, 12.0);
        let holds = self.told.marks.iter().filter(|e| e.own.is_some() && e.own.map(|m| (m.uid, m.much)) == e.all.map(|m| (m.uid, m.much))).count();
        p.right(Face::Mono, 12.0, &format!("{holds} OF {} LEAGUE RECORDS ARE THEIRS", self.told.marks.len()), x + w, y + 10.0, if holds > 0 { LIT } else { DIM });
        let (nw, gap) = (w * 0.22, 16.0);
        let half = (w - nw - gap) * 0.5;
        p.t(Face::Mono, 11.0, "THE CLUB'S BEST", x + nw + 18.0, y + 48.0, DIM);
        p.t(Face::Mono, 11.0, "THE LEAGUE'S BEST", x + nw + half + gap + 18.0, y + 48.0, DIM);
        let list: Vec<Entry> = self.told.marks.iter().filter(|e| e.kind == side as u8).cloned().collect();
        let one = ((h - 66.0) / list.len().max(9) as f32).min(70.0);
        for (i, e) in list.iter().enumerate() {
            let y = y + 66.0 + i as f32 * one;
            let m = y + (one - 8.0) * 0.5;
            p.fit(Face::Bold, 14.0, e.name, x, m, nw - 10.0, BONE);
            let theirs = e.own.is_some() && e.own.map(|m| (m.uid, m.much)) == e.all.map(|m| (m.uid, m.much));
            for (j, mark) in [e.own, e.all].into_iter().enumerate() {
                let cx = x + nw + j as f32 * (half + gap);
                self.mark(p, l, mark, theirs, e.kind, j == 1, (i * 2 + j) as u8, [cx, y, half, one - 8.0]);
            }
        }
        if list.iter().all(|e| e.all.is_none()) {
            let _ = c;
            p.t(Face::Mono, 13.0, "THE BOOKS ARE EMPTY: NOBODY HAS PLAYED YET.", x, y + 90.0 + 9.0 * one, DIM);
        }
    }
    #[allow(clippy::too_many_arguments)]
    fn mark(&self, p: &mut P, l: &League, m: Option<Mark>, theirs: bool, kind: u8, club: bool, k: u8, [x, y, w, h]: [f32; 4]) {
        let Some(m) = m else {
            p.rect(x, y, w, h, INK, 1.0);
            p.t(Face::Mono, 13.0, "NOBODY", x + 18.0, y + h * 0.5, DIM);
            return;
        };
        let _ = k;
        let lit = p.place(Do::Open(Page::Person(m.uid)), x, y, w, h);
        p.rect(x, y, w, h, if lit { LIT } else { PANEL }, 1.0);
        let (ink, dim) = if lit { (INK, INK) } else { (BONE, DIM) };
        let mid = y + h * 0.5;
        p.right(Face::Big, 26.0, &m.much.to_string(), x + 104.0, mid, if theirs && !lit { LIT } else { ink });
        let mut at = x + 124.0;
        if club {
            p.logo(m.club, at + 16.0, mid, 34.0);
            at += 44.0;
        }
        let q = l.p(m.uid);
        p.fit(Face::Bold, 14.0, &q.name(), at, mid - 9.0, x + w - at - 12.0, ink);
        let when = if kind == 1 { if q.retired { "RETIRED".into() } else { "STILL PLAYING".to_string() } } else { format!("SEASON {}", m.year) };
        p.fit(Face::Mono, 11.0, &format!("{}{} / {when}", if club { format!("{} ", short(m.club)) } else { String::new() }, q.pos.short()), at, mid + 11.0, x + w - at - 12.0, dim);
    }

    /// The Hall of Fame: of one club, or everybody in it.
    #[allow(clippy::too_many_arguments)]
    pub(super) fn fame(&mut self, p: &mut P, l: &League, c: Option<u8>, x: f32, y: f32, w: f32, h: f32) {
        let mine = |u: u32| c.is_none() || about::home(l.p(u)) == c;
        let all: Vec<_> = l.hall.iter().rev().filter(|h| c.is_none_or(|c| h.club == c)).collect();
        let waits: Vec<_> = l.ballot.iter().filter(|b| mine(b.uid)).collect();
        let lw = w * 0.66;
        p.head(&format!("IN THE HALL: {}", all.len()), x, y + 8.0, lw);
        let one = 126.0;
        let cols = 2;
        let cw = (lw - 14.0) / cols as f32;
        let rows = ((h - 30.0) / one) as usize;
        let first = self.from(all.len().div_ceil(cols), rows);
        for (i, f) in all.iter().skip(first * cols).take(rows * cols).enumerate() {
            let (cx, cy) = (x + (i % cols) as f32 * (cw + 14.0), y + 30.0 + (i / cols) as f32 * one);
            let q = l.p(f.uid);
            let lit = p.place(Do::Open(Page::Person(f.uid)), cx, cy, cw, one - 14.0);
            p.rect(cx, cy, cw, one - 14.0, if lit { ROW } else { PANEL }, 1.0);
            p.rect(cx, cy, cw, 4.0, color(f.club), 1.0);
            self.face(p, l, f.uid, crate::pilot::GOOD, [cx + 12.0, cy + 14.0, 78.0, one - 40.0]);
            let tx = cx + 106.0;
            let tw = cw - 118.0;
            p.fit(Face::Wide, 15.0, &q.name(), tx, cy + 26.0, tw, if lit { LIT } else { BONE });
            p.fit(Face::Bold, 11.0, &format!("{} / {} / SINCE SEASON {} / {} OF {} VOTES", q.pos.name(), short(f.club), f.year, f.votes, f.of), tx, cy + 48.0, tw, DIM);
            p.para(Face::Mono, 11.0, &about::deeds(q), tx, cy + 72.0, tw, 2, BONE);
        }
        if all.is_empty() {
            p.para(Face::Mono, 13.0, "NOBODY YET. ONCE SOMEBODY HAS RETIRED, THE MANAGERS OF ALL CLUBS VOTE ON THEM EVERY YEAR AFTER THE FINAL. THREE OUT OF FOUR HAVE TO AGREE.", x, y + 46.0, lw * 0.8, 4, DIM);
        }
        self.more_(p, all.len().div_ceil(cols), first, rows, x + lw + 12.0, y + 30.0, h - 30.0);
        let (rx, rw) = (x + lw + 40.0, w - lw - 40.0);
        p.head("UP FOR THE VOTE", rx, y + 8.0, rw);
        let one = 60.0;
        for (i, b) in waits.iter().take(((h - 60.0) / one) as usize).enumerate() {
            let y = y + 30.0 + i as f32 * one;
            let q = l.p(b.uid);
            let lit = p.place(Do::Open(Page::Person(b.uid)), rx, y, rw, one - 8.0);
            p.rect(rx, y, rw, one - 8.0, if lit { LIT } else { PANEL }, 1.0);
            let (ink, dim) = if lit { (INK, INK) } else { (BONE, DIM) };
            p.fit(Face::Bold, 14.0, &format!("{} {}", q.pos.short(), q.name()), rx + 16.0, y + 17.0, rw - 32.0, ink);
            let t = if b.tries == 0 { "FIRST VOTE AFTER THE NEXT FINAL".into() } else { format!("{} OF {} LAST TIME / TRY {} OF {TRIES}", b.last[0], b.last[1], b.tries) };
            p.fit(Face::Mono, 11.0, &t, rx + 16.0, y + 36.0, rw - 32.0, dim);
        }
        if waits.is_empty() {
            p.para(Face::Mono, 12.0, "NOBODY WHO HAS RETIRED IS IN QUESTION JUST NOW.", rx, y + 46.0, rw, 3, DIM);
        }
    }
}

/// The shield that goes with a club until somebody chooses another.
fn shape(c: u8) -> u8 {
    (margins::logos::shape(&CLUBS[c as usize].id) % SHAPES as usize) as u8
}

struct Sum {
    row: margins::league::Row,
    after: [u32; 2],
    titles: usize,
}

fn all_time(t: &[Time]) -> Sum {
    let mut s = Sum { row: Default::default(), after: [0; 2], titles: 0 };
    for t in t {
        let (a, b) = (&mut s.row, &t.row);
        (a.won, a.lost, a.tied, a.made, a.allowed) = (a.won + b.won, a.lost + b.lost, a.tied + b.tied, a.made + b.made, a.allowed + b.allowed);
        (0..2).for_each(|k| s.after[k] += t.after[k]);
        s.titles += t.champion as usize;
    }
    s
}
