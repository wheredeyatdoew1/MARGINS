//! Who a pilot is, to be changed: all the parts of a name, a birthday, where they are from, how they are spoken of, and
//! what is written about them. Any of it can be left empty but the first and the last name.

use super::pages::P;
use super::{Do, Office, Page};
use crate::kit::{BONE, DIM, Face, LIT, PANEL};
use margins::league::names;
use margins::league::people::Person;
use margins::league::staff::Coach;

/// What can be written, from this number of [`Do::Named`] on.
pub const WHO: u8 = 120;
const FIRST: u8 = WHO;
const LAST: u8 = WHO + 1;
const SECOND: u8 = WHO + 2;
const MIDDLE: u8 = WHO + 3;
const PREFIX: u8 = WHO + 4;
const SUFFIX: u8 = WHO + 5;
const BORN: u8 = WHO + 6;
const TOWN: u8 = WHO + 7;
const SCHOOL: u8 = WHO + 8;
const SAYS: u8 = WHO + 9;
const BIO: u8 = WHO + 10;
/// The most letters of each.
pub const LONG: [usize; 11] = [16, 18, 14, 16, 8, 8, 14, 24, 26, 20, 420];
/// The usual ways to be spoken of ([`Do::Part`] of this slot).
pub const HOW: u8 = 90;
pub(super) const USUAL: [&str; 3] = [names::SHE, names::HE, names::THEY];

fn now(q: &Person, k: u8) -> String {
    match k {
        FIRST => q.first.clone(),
        LAST => q.last.clone(),
        SECOND => q.own.second.clone(),
        MIDDLE => q.own.middle.clone(),
        PREFIX => q.own.prefix.clone(),
        SUFFIX => q.own.suffix.clone(),
        BORN => names::day(q.born_on()),
        TOWN => q.town.clone(),
        SCHOOL => q.school.clone(),
        SAYS => q.own.says.clone(),
        _ => q.own.bio.clone(),
    }
}

/// The same of somebody of the staff: there is less of it.
fn of(s: &Coach, k: u8) -> String {
    match k {
        FIRST => s.first.clone(),
        LAST => s.last.clone(),
        TOWN => s.town.clone(),
        SAYS => s.says.clone(),
        BIO => s.bio.clone(),
        _ => String::new(),
    }
}

impl Office {
    /// Who somebody of the staff is, to be changed.
    #[allow(clippy::too_many_arguments)]
    pub(super) fn coach_who(&mut self, p: &mut P, s: &Coach, x: f32, y: f32, w: f32, low: f32) {
        p.fit(Face::Big, 40.0, &s.name(), x, y + 14.0, w, BONE);
        let mut y = y + 58.0;
        p.head("NAME", x, y, w);
        y += 28.0;
        let one = (w - 20.0) / 3.0;
        for (i, (k, word)) in [(FIRST, "FIRST NAME"), (LAST, "LAST NAME"), (TOWN, "HOMETOWN")].into_iter().enumerate() {
            let at = x + i as f32 * (one + 10.0);
            p.t(Face::Mono, 10.0, word, at, y, if k == FIRST { BONE } else { DIM });
            self.line(p, k, &of(s, k), at, y + 12.0, one, 42.0);
        }
        y += 86.0;
        p.head("PRONOUNS", x, y, w);
        y += 20.0;
        let own = USUAL.iter().position(|t| s.says.eq_ignore_ascii_case(t)).map_or(if s.says.is_empty() { 2 } else { 9 }, |k| k as u8);
        let half = w * 0.62;
        self.options(p, HOW, &USUAL, own, x, y, half, 3, 50.0);
        self.line(p, SAYS, if own < 9 { "" } else { &s.says }, x + half + 10.0, y, w - half - 10.0, 42.0);
        y += 74.0;
        p.head("BIOGRAPHY", x, y, w);
        y += 18.0;
        let bio = margins::league::coaches::bio(s);
        self.writes(p, BIO, if s.bio.is_empty() { "AS IT IS TOLD" } else { "IN YOUR WORDS" }, &bio, x, y, w, (low - y).max(96.0));
    }

    /// The page of it, below its tabs.
    pub(super) fn who_page(&self, p: &mut P, q: &Person, x: f32, y: f32, w: f32, low: f32) {
        // How all of it reads.
        p.fit(Face::Big, 40.0, &q.full().to_uppercase(), x, y + 14.0, w, BONE);
        let mut y = y + 58.0;
        let gap = 10.0;
        let row = |p: &mut P, y: f32, list: &[(u8, &str, f32)]| {
            let all: f32 = list.iter().map(|l| l.2).sum();
            let mut at = x;
            for (k, word, part) in list {
                let fw = (w - gap * (list.len() - 1) as f32) * part / all;
                let needs = *k == FIRST;
                p.t(Face::Mono, 10.0, word, at, y, if needs { BONE } else { DIM });
                self.line(p, *k, &now(q, *k), at, y + 12.0, fw, 42.0);
                at += fw + gap;
            }
        };
        p.head("NAME", x, y, w);
        y += 28.0;
        row(p, y, &[(PREFIX, "PREFIX", 0.7), (FIRST, "FIRST NAME", 1.5), (SECOND, "SECOND NAME", 1.4)]);
        row(p, y + 70.0, &[(MIDDLE, "MIDDLE NAME", 1.4), (LAST, "LAST NAME", 1.5), (SUFFIX, "SUFFIX", 0.7)]);
        y += 156.0;
        p.head("WHERE THEY ARE FROM", x, y, w);
        y += 28.0;
        row(p, y, &[(BORN, "BIRTHDAY", 1.0), (TOWN, "HOMETOWN", 1.4), (SCHOOL, "COLLEGE", 1.5)]);
        y += 86.0;
        p.head("PRONOUNS", x, y, w);
        y += 20.0;
        let own = USUAL.iter().position(|s| q.own.says.eq_ignore_ascii_case(s)).map_or(if q.own.says.is_empty() { 2 } else { 9 }, |k| k as u8);
        let half = w * 0.62;
        self.options(p, HOW, &USUAL, own, x, y, half, 3, 50.0);
        self.line(p, SAYS, if own < 9 { "" } else { &q.own.says }, x + half + gap, y, w - half - gap, 42.0);
        y += 74.0;
        p.head("BIOGRAPHY", x, y, w);
        y += 18.0;
        let room = (low - y).max(96.0);
        let bio = q.bio();
        self.writes(p, BIO, if q.own.bio.is_empty() { "AS IT IS TOLD" } else { "IN YOUR WORDS" }, &bio, x, y, w, room);
    }

    /// A line somebody can write in, without a word of its own.
    #[allow(clippy::too_many_arguments)]
    fn line(&self, p: &mut P, k: u8, what: &str, x: f32, y: f32, w: f32, h: f32) {
        let lit = p.place(Do::Named(k), x, y, w, h);
        let writes = self.typing.as_ref().filter(|t| t.0 == k);
        p.rect(x, y, w, h, PANEL, 1.0);
        p.frame(x, y, w, h, 1.4, if lit || writes.is_some() { LIT } else { crate::kit::LINE });
        let t = writes.map_or(what, |t| t.1.as_str());
        let empty = t.is_empty() && writes.is_none();
        let long = p.fit(if empty { Face::Mono } else { Face::Bold }, if empty { 11.0 } else { 14.0 }, if empty { if k == SAYS { "YOUR OWN" } else { "NONE" } } else { t }, x + 12.0, y + h * 0.5, w - 24.0, if empty { DIM } else { BONE });
        if writes.is_some() && (self.clock * 2.0) as u32 % 2 == 0 {
            p.rect(x + 14.0 + if t.is_empty() { 0.0 } else { long }, y + 9.0, 3.0, h - 18.0, LIT, 1.0);
        }
    }

    /// What is there now, for whoever begins to change it.
    pub(super) fn who_was(&self, k: u8) -> String {
        let Some(l) = &self.l else { return String::new() };
        match self.at {
            Page::Person(u) => now(l.p(u), k),
            Page::Coach(c, i) => of(&l.club(c).staff[i as usize], k),
            _ => String::new(),
        }
    }

    /// It is that now.
    pub(super) fn who_is(&mut self, k: u8, t: String) {
        if let (Page::Coach(c, i), Some(l)) = (self.at, &mut self.l) {
            // (What they look like comes from who they were when nobody had said otherwise: a new name leaves that as it is.)
            let s = &mut l.clubs[c as usize].staff[i as usize];
            let t = if k == BIO { t.trim().to_string() } else { names::cased(&t) };
            if matches!(k, FIRST | LAST | TOWN) {
                (s.look, s.pose, s.office) = (s.looks(), s.stands_like() as u8 + 1, s.sits_in() as u8 + 1);
            }
            match k {
                FIRST if t.is_empty() => return self.say("EVERYBODY NEEDS A FIRST NAME"),
                FIRST => s.first = t,
                LAST => s.last = t,
                TOWN => s.town = t,
                SAYS => s.says = t,
                BIO => s.bio = t,
                _ => return,
            }
            return self.touched();
        }
        let (Page::Person(u), Some(l)) = (self.at, &mut self.l) else { return };
        let q = l.p_mut(u);
        let t = if matches!(k, BIO | BORN) { t.trim().to_string() } else { names::cased(&t) };
        // (Which hand is the better one stays as it was, wherever they are from now.)
        if matches!(k, TOWN | SCHOOL) {
            q.own.left = Some(q.lefty());
        }
        // (Nobody is a day older for having another name.)
        if k == LAST {
            q.own.born = q.born_on();
        }
        match k {
            FIRST if t.is_empty() => return self.say("EVERYBODY NEEDS A FIRST NAME"),
            FIRST => q.first = t,
            LAST => q.last = t,
            SECOND => q.own.second = t.trim_start_matches('-').into(),
            MIDDLE => q.own.middle = t,
            PREFIX => q.own.prefix = t,
            SUFFIX => q.own.suffix = t,
            BORN => match names::read_day(&t) {
                Some(d) => q.own.born = d,
                None => return self.say("A MONTH AND A DAY, LIKE MARCH 14 OR 3/14"),
            },
            TOWN => q.town = t,
            SCHOOL => q.school = t,
            SAYS => q.own.says = if t.is_empty() { names::THEY.into() } else { t },
            _ => q.own.bio = t,
        }
        self.touched();
    }

    /// One of the usual ways.
    pub(super) fn spoken_of(&mut self, u: margins::league::people::Uid, k: usize) {
        if let Some(l) = &mut self.l {
            l.p_mut(u).own.says = USUAL[k % 3].into();
            self.touched();
        }
    }
}
