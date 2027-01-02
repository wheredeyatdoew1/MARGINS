//! The channels of a league: all of them side by side with their logos, and everything about one: its shows, the games it
//! carries, its scoreboard, its look, and who talks on it and how.

use super::pages::{EDGE, P, TOP, color, name, short};
use super::{CHANNELS, Do, MEDIA, Event, Office, Page};
use crate::kit::{self, BONE, C, DIM, Face, INK, LIT, LINE, PANEL, ROW, mix, on};
use crate::scoreboard::{self, Stand};
use margins::league::channels::{Anchor, Board, Channel, DIALS, LONG, MOST, OFTEN, ON, PARTS, STUDIOS, VOICE_NAMES};
use margins::league::{League, report, week_name};
use margins::marks::What;
use crate::shelf::Want;

/// What is done on these pages.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Chan {
    /// One more channel; this one is gone.
    New,
    Drop,
    /// Another way for a part of the scoreboard; something on it or off it; as it was.
    Turn(u8, i8),
    On(u8),
    Plain,
    /// A dial of what it is like, and whose side it is on.
    Dial(u8, i8),
    Loves(i8),
    /// Somebody else at the desk, and how they talk.
    Face(u8),
    Voice(u8, i8),
    Often(i8),
    Studio(i8),
}

const SUBS: [&str; 5] = ["SHOWS", "SCOREBOARD", "LOGO AND COLORS", "HOSTS AND PERSONALITY", "GAMES"];

/// What can be written about a channel, from this number of [`Do::Named`] on: name, letters, slogan, show, both hosts.
pub const AIR: u8 = 150;
/// How long each may be, and whether it is in capitals.
pub fn long(k: u8) -> Option<(usize, bool)> {
    [(LONG[0], true), (LONG[1], true), (LONG[2], false), (LONG[3], true), (LONG[4], false), (LONG[4], false)].get(k.checked_sub(AIR)? as usize).copied()
}
/// From here on a number of a page of the logo maker is a channel's.
pub const MAKES: u8 = 100;

/// The logo of a channel, its middle there.
pub fn sign(p: &mut P, c: &Channel, x: f32, y: f32, size: f32) {
    let z = p.k;
    kit::drawn(p.out, c.stamp(), x * z, y * z, size * z, |n| c.mark.drawn(&c.inks()).flat(n));
}
/// A colour that stays what it is.
fn own(c: C) -> C {
    kit::not_ours(c)
}

/// An arrow on both sides of what there is now.
#[allow(clippy::too_many_arguments)]
fn turner(p: &mut P, word: &str, now: &str, does: [Chan; 2], x: f32, y: f32, w: f32) {
    let h = 46.0;
    p.rect(x, y, w, h, PANEL, 1.0);
    let t = p.wide(Face::Mono, 11.0, word);
    p.t(Face::Mono, 11.0, word, x + 60.0, y + h * 0.5, DIM);
    let room = w - 130.0 - t;
    let long = p.wide(Face::Bold, 15.0, now).min(room);
    p.fit(Face::Bold, 15.0, now, x + w - 60.0 - long, y + h * 0.5, room, BONE);
    for (d, bx, s) in [(does[0], x, "<"), (does[1], x + w - h, ">")] {
        let lit = p.place(Do::Chan(d), bx, y, h, h);
        p.rect(bx, y, h, h, if lit { LIT } else { ROW }, 1.0);
        p.center(Face::Big, 18.0, s, bx + h * 0.5, y + h * 0.5, if lit { INK } else { BONE });
    }
}

impl Office {
    /// The page with all of them on it.
    pub(super) fn to_channels(&mut self) {
        self.sub.insert(MEDIA, CHANNELS);
        self.show(MEDIA);
    }

    /// All of them, in this box.
    pub(super) fn channels(&mut self, p: &mut P, l: &League, x: f32, y: f32, w: f32, h: f32) {
        let n = l.channels.len();
        p.head(&format!("{n} OF {MOST} CHANNELS"), x, y + 8.0, w);
        p.fit(Face::Mono, 12.0, "THEY TAKE TURNS SHOWING THE GAMES. CLICK ONE TO WATCH ITS SHOWS OR CHANGE ANYTHING ABOUT IT.", x, y + 36.0, w, DIM);
        let (y, h) = (y + 58.0, h - 58.0);
        let cols = if w > 1100.0 { 4 } else { 2 };
        let rows = MOST / cols;
        let (cw, ch) = ((w + 14.0) / cols as f32 - 14.0, (h + 14.0) / rows as f32 - 14.0);
        for i in 0..MOST {
            let (cx, cy) = (x + (i % cols) as f32 * (cw + 14.0), y + (i / cols) as f32 * (ch + 14.0));
            let Some(c) = l.channels.get(i) else {
                let lit = i == n && p.place(Do::Chan(Chan::New), cx, cy, cw, ch);
                p.frame(cx, cy, cw, ch, if lit { 3.0 } else { 1.4 }, if lit { LIT } else { LINE });
                if i == n {
                    p.center(Face::Big, 54.0, "+", cx + cw * 0.5, cy + ch * 0.42, if lit { LIT } else { BONE });
                    p.center(Face::Bold, 14.0, "ADD A CHANNEL", cx + cw * 0.5, cy + ch * 0.42 + 54.0, if lit { LIT } else { DIM });
                }
                continue;
            };
            let lit = p.place(Do::Open(Page::Channel(i as u8)), cx, cy, cw, ch);
            let foot = (ch * 0.36).clamp(104.0, 132.0);
            let deep = c.inks()[3];
            let ground = mix(deep, c.colors[0], 0.16);
            let from = p.out.len();
            p.rect(cx, cy, cw, ch - foot, own(ground), 1.0);
            self.ground(p, i, c, [cx, cy, cw, ch - foot]);
            let side = (ch - foot - 24.0).min(cw * 0.62) * if lit { 1.05 } else { 1.0 };
            sign(p, c, cx + cw * 0.5, cy + (ch - foot) * 0.5, side.round());
            let y = cy + ch - foot;
            p.rect(cx, y, cw, foot, own(c.colors[0]), 1.0);
            p.rect(cx, y, cw, 6.0, own(c.colors[1]), 1.0);
            let ink = on(c.colors[0]);
            let soft = mix(ink, c.colors[0], 0.22);
            p.fit(Face::Wide, 19.0, &c.name, cx + 18.0, y + 30.0, cw - 36.0, own(ink));
            p.fit(Face::Mono, 11.0, &c.motto, cx + 18.0, y + 54.0, cw - 36.0, own(soft));
            p.fit(Face::Bold, 11.0, &c.persona.says(), cx + 18.0, y + 78.0, cw - 36.0, own(ink));
            let last = l.shows_of(i).first().copied();
            let fresh = last == Some(l.week.saturating_sub(1)) && l.week > 1;
            let word = if fresh { format!("NEW: {}", c.show) } else { c.show.clone() };
            if fresh {
                p.rect(cx, y + foot - 30.0, cw, 30.0, own(c.colors[1]), 1.0);
            }
            p.fit(Face::Bold, 11.0, &word, cx + 18.0, y + foot - 15.0, cw - 36.0, own(if fresh { on(c.colors[1]) } else { soft }));
            if lit {
                p.frame(cx, cy, cw, ch, 4.0, LIT);
            }
            p.comes(from, cx, cy, cw, ch, 0.03 * i as f32, c.colors[0]);
        }
    }

    /// What lies behind a channel's logo: every studio has lines of its own, in its colours.
    fn ground(&self, p: &mut P, k: usize, c: &Channel, [x, y, w, h]: [f32; 4]) {
        let (a, b) = (own(c.colors[0]), own(c.colors[1]));
        let n = p.out.len();
        match c.studio % 4 {
            0 => (1..8).for_each(|i| p.rect(x, y + h * i as f32 / 8.0, w, 1.4, a, 0.20)),
            1 => (0..14).for_each(|i| { 
                // (From the lower edge to the upper one, as far as it is on the card.)
                let u = x + w * (i as f32 / 10.0 - 0.15);
                let at = |v: f32| [u + h * 0.45 * v, y + h * (1.0 - v)];
                let (lo, hi) = (((x + 3.0 - u) / (h * 0.45)).max(0.0), ((x + w - 3.0 - u) / (h * 0.45)).min(1.0));
                if lo < hi {
                    p.line(at(lo), at(hi), 5.0, if i % 3 == 0 { b } else { a }, 0.16);
                }
            }),
            2 => (0..6).for_each(|i| (0..10).filter(|j| (i * 7 + j * 5 + k) % 4 == 0).for_each(|j| p.rect(x + w * j as f32 / 10.0, y + h * i as f32 / 6.0, w / 10.0 - 4.0, h / 6.0 - 4.0, a, 0.13))),
            _ => (1..6).for_each(|i| p.ring(x + w * 0.5, y + h * 0.5, h * 0.17 * i as f32, 1.6, 48, 1.0, if i % 2 == 0 { b } else { a })),
        }
        let z = p.k;
        kit::clip(p.out, n, [x * z, y * z, (x + w) * z, (y + h) * z]);
        if c.studio % 4 == 3 {
            p.out[n..].iter_mut().for_each(|s| s.rgba[3] = 54);
        }
    }

    /// One of them.
    pub(super) fn channel(&mut self, p: &mut P, l: &League, k: u8) {
        let Some(c) = l.channels.get(k as usize) else { return };
        let (x, w) = (EDGE, p.w - 2.0 * EDGE);
        let (ink, deep) = (own(on(c.colors[0])), c.inks()[3]);
        p.rect(x, TOP, w, 118.0, own(c.colors[0]), 1.0);
        p.rect(x, TOP + 110.0, w, 8.0, own(c.colors[1]), 1.0);
        p.rect(x, TOP, 150.0, 110.0, own(mix(deep, c.colors[0], 0.16)), 1.0);
        sign(p, c, x + 75.0, TOP + 55.0, 100.0);
        p.fit(Face::Big, 46.0, &c.name, x + 174.0, TOP + 42.0, w * 0.5, ink);
        p.fit(Face::Mono, 13.0, &c.motto, x + 174.0, TOP + 84.0, w * 0.5, ink);
        let mut fx = x + w - 20.0;
        for (word, v) in [("SHOW", c.show.clone()), ("STYLE", c.persona.says())] {
            let fw = p.wide(Face::Bold, 15.0, &v).max(p.wide(Face::Mono, 10.0, word));
            if fx - fw < x + w * 0.60 {
                continue;
            }
            p.right(Face::Mono, 10.0, word, fx, TOP + 38.0, ink);
            p.right(Face::Bold, 15.0, &v, fx, TOP + 66.0, ink);
            fx -= fw + 34.0;
        }
        let y = TOP + 132.0;
        let sub = (self.sub() as usize).min(SUBS.len() - 1);
        let list: Vec<(&str, Do)> = SUBS.iter().enumerate().map(|(i, s)| (*s, Do::Sub(i as u8))).collect();
        p.tabs(&list, sub, x, y, 38.0, 13.0);
        p.rule(x, y + 38.0, w);
        let d = Do::Chan(Chan::Drop);
        if l.channels.len() > 1 {
            let word = if self.sure == Some(d) { "CLICK AGAIN TO DELETE" } else { "DELETE CHANNEL" };
            p.button(d, word, x + w - 210.0, y, 210.0, 34.0, false);
        }
        let b = [x, y + 58.0, w, p.h - 72.0 - y - 58.0];
        match sub {
            0 => self.its_shows(p, l, c, k, b),
            1 => self.its_board(p, l, c, k, b),
            2 => self.its_look(p, c, k, b),
            3 => self.its_people(p, l, c, b),
            _ => self.its_games(p, l, c, k, b),
        }
    }

    fn its_shows(&mut self, p: &mut P, l: &League, c: &Channel, k: u8, [x, y, w, h]: [f32; 4]) {
        let lw = (w * 0.60).round();
        let weeks = l.shows_of(k as usize);
        p.head("LATEST SHOW", x, y + 8.0, lw);
        let top = (h * 0.52).clamp(220.0, 380.0);
        let y0 = y + 32.0;
        match weeks.first() {
            None => {
                p.rect(x, y0, lw, top, PANEL, 1.0);
                p.t(Face::Big, 40.0, "NO SHOWS THIS SEASON YET", x + 34.0, y0 + 54.0, BONE);
                let t = format!("{} is on {}. A show comes after a week is over, with highlights of its games and interviews.", report::title(&c.show), ["rarely", "some weeks", "most weeks", "every week"][c.often as usize % 4]);
                p.para(Face::Mono, 14.0, &t, x + 34.0, y0 + 102.0, lw - 68.0, 4, DIM);
            }
            Some(week) => {
                let lit = p.place(Do::Open(Page::Show(k, *week as u8)), x, y0, lw, top);
                let deep = c.inks()[3];
                p.rect(x, y0, lw, top, own(mix(deep, c.colors[0], 0.16)), 1.0);
                self.ground(p, k as usize, c, [x, y0, lw, top]);
                sign(p, c, x + lw - top * 0.46, y0 + top * 0.44, (top * 0.72).round());
                p.rect(x, y0, 10.0, top, own(c.colors[0]), 1.0);
                p.t(Face::Bold, 13.0, &format!("{} / SEASON {}", week_name(*week), l.year), x + 36.0, y0 + 36.0, own(BONE));
                p.fit(Face::Big, 58.0, &c.show, x + 36.0, y0 + 84.0, lw - top - 30.0, own(LIT));
                if let Some(s) = self.shown_(l, k, *week) {
                    for (i, t) in s.iter().take(3).enumerate() {
                        p.rect(x + 36.0, y0 + 128.0 + i as f32 * 26.0, 7.0, 7.0, own(c.colors[1]), 1.0);
                        p.fit(Face::Bold, 14.0, t, x + 54.0, y0 + 132.0 + i as f32 * 26.0, lw - top - 48.0, own(BONE));
                    }
                }
                p.rect(x + 36.0, y0 + top - 74.0, 220.0, 50.0, if lit { LIT } else { own(c.colors[0]) }, 1.0);
                p.center(Face::Bold, 16.0, "WATCH THE SHOW", x + 146.0, y0 + top - 49.0, if lit { INK } else { own(on(c.colors[0])) });
                if lit {
                    p.frame(x, y0, lw, top, 4.0, LIT);
                }
            }
        }
        // Those before.
        let y1 = y0 + top + 30.0;
        p.head("EARLIER SHOWS", x, y1, lw);
        let one = 46.0;
        let rows = (((y + h - y1 - 20.0) / one) as usize).max(1);
        let old: Vec<u32> = weeks.iter().skip(1).copied().collect();
        let first = self.from(old.len(), rows);
        for (i, week) in old.iter().skip(first).take(rows).enumerate() {
            let ry = y1 + 20.0 + i as f32 * one;
            let lit = p.row(Do::Open(Page::Show(k, *week as u8)), x, ry, lw, one - 6.0, i % 2 == 0);
            p.rect(x, ry, 6.0, one - 6.0, own(c.colors[0]), 1.0);
            p.t(Face::Bold, 14.0, &week_name(*week), x + 24.0, ry + 20.0, if lit { INK } else { BONE });
            p.right(Face::Mono, 12.0, "WATCH", x + lw - 18.0, ry + 20.0, if lit { INK } else { DIM });
            if let Some(s) = self.shown_(l, k, *week).and_then(|s| s.first().cloned()) {
                p.fit(Face::Mono, 13.0, &s, x + 190.0, ry + 20.0, lw - 290.0, if lit { INK } else { DIM });
            }
        }
        if old.is_empty() {
            p.t(Face::Mono, 12.0, "NONE YET.", x, y1 + 32.0, DIM);
        }
        self.more_(p, old.len(), first, rows, x + lw + 10.0, y1 + 20.0, rows as f32 * one - 6.0);
        // What can be changed about it.
        let (rx, rw) = (x + lw + 40.0, w - lw - 40.0);
        p.head("SHOW SETTINGS", rx, y + 8.0, rw);
        p.t(Face::Mono, 11.0, "NAME OF THE SHOW", rx, y + 44.0, DIM);
        self.field(p, AIR + 3, &c.show, rx, y + 58.0, rw, 48.0);
        turner(p, "HOW OFTEN", OFTEN[c.often as usize % OFTEN.len()].0, [Chan::Often(-1), Chan::Often(1)], rx, y + 122.0, rw);
        turner(p, "STUDIO", STUDIOS[c.studio as usize % STUDIOS.len()], [Chan::Studio(-1), Chan::Studio(1)], rx, y + 176.0, rw);
        p.para(Face::Mono, 12.0, "The hosts go through the best games of the week, show the plays again on the field, and talk to players and coaches. What they say depends on HOSTS AND PERSONALITY.", rx, y + 250.0, rw, 7, DIM);
    }

    /// What a show is about, worked out once.
    fn shown_(&mut self, l: &League, k: u8, week: u32) -> Option<Vec<String>> {
        let stamp = self.changed;
        if self.heads.0 != stamp {
            self.heads = (stamp, Default::default());
        }
        Some(self.heads.1.entry((k, week)).or_insert_with(|| report::show(l, k as usize, week).map_or(Vec::new(), |s| s.heads)).clone())
    }

    fn its_board(&mut self, p: &mut P, l: &League, c: &Channel, k: u8, [x, y, w, h]: [f32; 4]) {
        let lw = (w * 0.62).round();
        p.head("PREVIEW", x, y + 8.0, lw);
        let (ph, y0) = ((h - 40.0).min(lw * 0.60), y + 32.0);
        // (A field with its lines, seen from above.)
        p.rect(x, y0, lw, ph, [0x2c, 0x5c, 0x36], 1.0);
        for i in 0..11 {
            if i % 2 == 0 {
                p.rect(x + lw * i as f32 / 11.0, y0, lw / 11.0, ph, [0x30, 0x66, 0x3b], 1.0);
            }
            p.rect(x + lw * i as f32 / 11.0, y0, 2.0, ph, [0xc8, 0xd8, 0xca], 0.55);
        }
        for i in 0..44 {
            (0..2).for_each(|j| p.rect(x + lw * i as f32 / 44.0, y0 + ph * (0.38 + 0.24 * j as f32), 2.0, 10.0, [0xc8, 0xd8, 0xca], 0.45));
        }
        let g = l.games.iter().filter(|g| g.year == l.year && l.carried(g) == Some(k as usize)).min_by_key(|g| (g.week < l.week, g.week.abs_diff(l.week), g.id)).or(l.games.last());
        let clubs = g.map_or([0, 1], |g| g.clubs());
        let table = l.table();
        let t = self.clock;
        let s = Stand {
            clubs, score: [17, 14], outs: [2, 1], most: margins::seven::OUTS, has: 0, records: clubs.map(|c| table.iter().find(|r| r.club == c).map_or("0-0".into(), |r| r.text())),
            quarter: "QTR 3".into(), clock: format!("4:{:02}", 59 - (t as u32 % 60)), late: false, snap: Some((40.0 - t.rem_euclid(25.0), t.rem_euclid(25.0) > 35.0)), down: "2ND & 8".into(), line: 0.58, first: Some(0.66), ball: Some(0.58), word: None,
            call: Some(("MESH".into(), "SHOTGUN".into())), since: Default::default(),
        };
        let z = p.k;
        let from = p.out.len();
        let over = 1400.0;
        scoreboard::draw(p.out, &c.board, Some(c), &s, (lw * z, ph * z), lw * z / over);
        p.out[from..].iter_mut().for_each(|q| q.at = [q.at[0] + (x * z).round(), q.at[1] + (y0 * z).round()]);
        p.frame(x, y0, lw, ph, 1.4, LINE);
        // Its parts.
        let (rx, rw) = (x + lw + 30.0, w - lw - 30.0);
        p.head("LAYOUT", rx, y + 8.0, rw);
        let one = ((h - 40.0 - 26.0 - 40.0 - 50.0) / (PARTS as f32 + 4.0)).min(54.0);
        for i in 0..PARTS {
            let (word, now) = c.board.part(i);
            turner(p, word, now, [Chan::Turn(i as u8, -1), Chan::Turn(i as u8, 1)], rx, y + 32.0 + i as f32 * one, rw);
        }
        let ty = y + 32.0 + PARTS as f32 * one + 18.0;
        p.head("SHOW ON THE SCOREBOARD", rx, ty, rw);
        let half = (rw - 10.0) * 0.5;
        for (i, (word, bit)) in ON.into_iter().enumerate() {
            let (bx, by) = (rx + (i % 2) as f32 * (half + 10.0), ty + 24.0 + (i / 2) as f32 * one);
            let d = Do::Chan(Chan::On(i as u8));
            let lit = p.place(d, bx, by, half, one - 8.0);
            let is = c.board.has(bit);
            p.rect(bx, by, half, one - 8.0, if lit { LIT } else if is { BONE } else { ROW }, 1.0);
            let c = if lit || is { INK } else { DIM };
            p.frame(bx + 14.0, by + (one - 8.0) * 0.5 - 7.0, 14.0, 14.0, 2.0, c);
            if is {
                p.rect(bx + 18.0, by + (one - 8.0) * 0.5 - 3.0, 6.0, 6.0, c, 1.0);
            }
            p.fit(Face::Bold, 12.0, word, bx + 40.0, by + (one - 8.0) * 0.5, half - 50.0, c);
        }
        let d = Do::Chan(Chan::Plain);
        p.button(d, if self.sure == Some(d) { "CLICK AGAIN TO CONFIRM" } else { "RESET SCOREBOARD" }, rx, ty + 24.0 + 4.0 * one + 6.0, rw, 40.0, false);
    }

    fn its_look(&mut self, p: &mut P, c: &Channel, k: u8, [x, y, w, h]: [f32; 4]) {
        let lw = (w * 0.40).round();
        p.head("LOGO", x, y + 8.0, lw);
        let side = (h - 32.0 - 62.0).min(lw);
        p.rect(x, y + 32.0, lw, side, own(mix(c.inks()[3], c.colors[0], 0.16)), 1.0);
        self.ground(p, k as usize, c, [x, y + 32.0, lw, side]);
        sign(p, c, x + lw * 0.5, y + 32.0 + side * 0.5, (side * 0.84).round());
        p.button(Do::Open(Page::Maker(MAKES + k)), "EDIT IN LOGO MAKER", x, y + 32.0 + side + 12.0, lw, 48.0, true);
        let (rx, rw) = (x + lw + 36.0, w - lw - 36.0);
        p.head("NAME", rx, y + 8.0, rw);
        for (i, (word, now)) in [("NAME", &c.name), ("LETTERS", &c.short), ("SLOGAN", &c.motto)].into_iter().enumerate() {
            let y = y + 32.0 + i as f32 * 56.0;
            p.t(Face::Mono, 11.0, word, rx, y + 23.0, DIM);
            self.field(p, AIR + i as u8, now, rx + 90.0, y, rw - 90.0, 46.0);
        }
        let y1 = y + 32.0 + 3.0 * 56.0 + 24.0;
        p.head("COLORS", rx, y1, rw);
        let slot = (self.wardrobe.slot as usize).min(1);
        let sw = 168.0;
        for (i, word) in ["PRIMARY", "SECONDARY"].into_iter().enumerate() {
            let ink = c.colors[i];
            let cy = y1 + 26.0 + i as f32 * 76.0;
            let lit = p.place(Do::Slot(i as u8), rx, cy, sw, 66.0);
            p.rect(rx, cy, sw, 66.0, own(ink), 1.0);
            p.fit(Face::Bold, 13.0, word, rx + 14.0, cy + 33.0, sw - 28.0, own(on(ink)));
            p.frame(rx, cy, sw, 66.0, if i == slot { 4.0 } else { 1.4 }, if i == slot { LIT } else if lit { BONE } else { LINE });
        }
        self.inks(p, c.colors[slot], rx + sw + 20.0, y1 + 26.0, rw - sw - 20.0, (y + h - y1 - 26.0).min(320.0));
    }

    fn its_people(&mut self, p: &mut P, l: &League, c: &Channel, [x, y, w, h]: [f32; 4]) {
        let lw = (w * 0.52).round();
        p.head("HOSTS", x, y + 8.0, lw);
        let cw = (lw - 20.0) * 0.5;
        let face = cw.min(h - 32.0 - 190.0);
        for (i, a) in c.anchors.iter().enumerate() {
            let cx = x + i as f32 * (cw + 20.0);
            let y0 = y + 32.0;
            p.rect(cx, y0, cw, face, own(mix(c.inks()[3], c.colors[i], 0.45)), 1.0);
            let (z, s) = (p.k, face.min(cw));
            let at = [cx + (cw - s) * 0.5, y0 + (face - s) * 0.5, s, s].map(|v| v * z);
            self.shelf.shows([at[0] + self.aside, at[1], at[2], at[3]], (0xA1, i as u16), Want::Head { look: a.look, suit: suit(c), temper: 0, club: 0, mood: 0 }, false);
            let y1 = y0 + face + 10.0;
            self.field(p, AIR + 4 + i as u8, &a.name, cx, y1, cw, 46.0);
            turner(p, "VOICE", VOICE_NAMES[a.voice as usize % VOICE_NAMES.len()], [Chan::Voice(i as u8, -1), Chan::Voice(i as u8, 1)], cx, y1 + 54.0, cw);
            p.button(Do::Chan(Chan::Face(i as u8)), "NEW LOOK", cx, y1 + 108.0, cw, 42.0, false);
        }
        let (rx, rw) = (x + lw + 40.0, w - lw - 40.0);
        p.head("PERSONALITY", rx, y + 8.0, rw);
        let now = [c.persona.energy, c.persona.critic, c.persona.humor, c.persona.stats];
        for (i, (word, low, high)) in DIALS.into_iter().enumerate() {
            let y = y + 36.0 + i as f32 * 84.0;
            p.rect(rx, y, rw, 74.0, PANEL, 1.0);
            p.center(Face::Bold, 14.0, word, rx + rw * 0.5, y + 20.0, BONE);
            p.t(Face::Mono, 10.0, low, rx + 62.0, y + 20.0, DIM);
            p.right(Face::Mono, 10.0, high, rx + rw - 62.0, y + 20.0, DIM);
            let one = (rw - 124.0 + 6.0) / 5.0;
            for j in 0..5 {
                let is = j <= now[i] as usize;
                p.rect(rx + 62.0 + j as f32 * one, y + 40.0, one - 6.0, 18.0, if is { own(vivid(c)) } else { ROW }, 1.0);
            }
            for (by, bx, s) in [(-1i8, rx, "-"), (1, rx + rw - 48.0, "+")] {
                let lit = p.place(Do::Chan(Chan::Dial(i as u8, by)), bx, y, 48.0, 74.0);
                p.rect(bx, y, 48.0, 74.0, if lit { LIT } else { ROW }, 1.0);
                p.center(Face::Big, 20.0, s, bx + 24.0, y + 37.0, if lit { INK } else { BONE });
            }
        }
        let y1 = y + 36.0 + 4.0 * 84.0 + 20.0;
        p.head("FAVORITE TEAM", rx, y1, rw);
        let word = c.persona.loves.filter(|t| (*t as usize) < l.clubs.len()).map_or("NONE", |t| name(t));
        turner(p, "TAKES THEIR SIDE", word, [Chan::Loves(-1), Chan::Loves(1)], rx, y1 + 22.0, rw);
        // How that sounds.
        let y2 = y1 + 96.0;
        if y2 + 60.0 < y + h {
            p.head("HOW THEY TALK", rx, y2, rw);
            let t = [
                ("They keep their voices down.", "They shout."), ("They find something good in everyone.", "They say who lost the game, by name."), ("They don't joke.", "Few things are safe from a joke."), ("They tell stories.", "They bring the numbers."),
            ];
            let text: Vec<&str> = now.iter().zip(t).filter(|(n, _)| **n != 2).map(|(n, t)| if *n < 2 { t.0 } else { t.1 }).collect();
            p.para(Face::Mono, 14.0, &if text.is_empty() { "A bit of everything.".to_string() } else { text.join(" ") }, rx, y2 + 32.0, rw, 5, BONE);
        }
    }

    fn its_games(&mut self, p: &mut P, l: &League, c: &Channel, k: u8, [x, y, w, h]: [f32; 4]) {
        p.head(&format!("GAMES ON {}", c.name), x, y + 8.0, w);
        let mut list: Vec<_> = l.games.iter().filter(|g| g.year == l.year && l.carried(g) == Some(k as usize)).collect();
        list.sort_by_key(|g| (g.played.is_some(), if g.played.is_some() { -(g.id as i64) } else { g.id as i64 }));
        let one = 58.0;
        let rows = (((h - 32.0) / one) as usize).max(1);
        let first = self.from(list.len(), rows);
        for (i, g) in list.iter().skip(first).take(rows).enumerate() {
            let ry = y + 32.0 + i as f32 * one;
            let lit = p.row(Do::Open(Page::Game(g.id)), x, ry, w - 20.0, one - 8.0, i % 2 == 0);
            let ink = if lit { INK } else { BONE };
            let cy = ry + (one - 8.0) * 0.5;
            p.t(Face::Mono, 12.0, &week_name(g.week), x + 20.0, cy, if lit { INK } else { DIM });
            for (j, t) in [g.away, g.home].into_iter().enumerate() {
                let bx = x + 180.0 + j as f32 * 300.0;
                p.rect(bx, ry, 6.0, one - 8.0, color(t), 1.0);
                p.logo(t, bx + 38.0, cy, 42.0);
                p.fit(Face::Wide, 15.0, if p.w > 1300.0 { name(t) } else { short(t) }, bx + 70.0, cy, 170.0, ink);
                if let Some(q) = &g.played {
                    p.right(Face::Big, 26.0, &q.score[g.side(t)].to_string(), bx + 284.0, cy, ink);
                }
            }
            p.right(Face::Bold, 12.0, if g.played.is_some() { "FINAL" } else if g.week == l.week { "THIS WEEK" } else { "" }, x + w - 40.0, cy, if lit { INK } else { DIM });
        }
        if list.is_empty() {
            p.t(Face::Mono, 13.0, "NO GAMES ON THE SCHEDULE RIGHT NOW.", x, y + 52.0, DIM);
        }
        self.more_(p, list.len(), first, rows, x + w - 8.0, y + 32.0, rows as f32 * one - 8.0);
    }

    // ---- A show ----
    /// It goes on for as long as its page is open.
    pub(super) fn shown_on(&mut self, dt: f32) {
        let Page::Show(k, week) = self.at else {
            if self.news.on() {
                self.news.ends();
            }
            return;
        };
        if !self.news.on() && !self.news.over {
            let Some(l) = &self.l else { return };
            match report::show(l, k as usize, week as u32) {
                Some(s) => self.news.begins(l, &s, self.scenes.clone()),
                None => { self.back(); return }
            }
        }
        self.news.step(dt);
        if self.news.over {
            self.news.ends();
            self.back();
            self.news.over = false;
        }
    }

    pub(super) fn show_page(&mut self, p: &mut P, _: &League, keys: bool) {
        let z = p.k;
        // (Anywhere: on with it.)
        p.place(Do::Cut, 0.0, 0.0, p.w, p.h);
        self.news.over_it((p.w * z, p.h * z), z, 46.0 * z, p.out);
        let (y, h) = (p.h - 46.0, 46.0);
        p.rect(0.0, y, p.w, h, INK, 0.92);
        let (at, n) = self.news.stands();
        // (How far it is: a cell for each of its parts.)
        let w = p.w / n.max(1) as f32;
        let c = self.news.channel().map_or(LIT, vivid);
        (0..n).for_each(|i| p.rect(i as f32 * w + 1.0, y, w - 2.0, 4.0, if i <= at { own(c) } else { LINE }, 1.0));
        let list = if keys { [("SPACE", "NEXT"), ("ESC", "LEAVE THE SHOW")] } else { [("A", "NEXT"), ("B", "LEAVE THE SHOW")] };
        let mut x = EDGE;
        for (key, does) in list {
            x += kit::does(p.out, key, does, x * z, (y + 2.0 + h * 0.5) * z, 26.0 * z, 1.0) / z + 26.0;
        }
        let d = Do::Back;
        p.button(d, "LEAVE", p.w - 28.0 - 120.0, y + 9.0, 120.0, 32.0, false);
    }

    // ---- What is done ----
    pub(super) fn tunes(&mut self, d: Chan) -> Event {
        let sure = matches!(d, Chan::Drop | Chan::Plain);
        if sure && !self.asked(Do::Chan(d)) {
            return Event::Nothing;
        }
        let Some(l) = &mut self.l else { return Event::Nothing };
        if d == Chan::New {
            if l.new_channel() {
                let k = l.channels.len() as u8 - 1;
                self.touched();
                self.save();
                self.go(Page::Channel(k));
                self.sub.insert(Page::Channel(0), 2);
            }
            return Event::Nothing;
        }
        let Page::Channel(k) = self.at else { return Event::Nothing };
        let k = k as usize;
        if k >= l.channels.len() {
            return Event::Nothing;
        }
        if d == Chan::Drop {
            if l.channels.len() > 1 {
                let gone = l.channels.remove(k);
                self.touched();
                self.save();
                self.to_channels();
                self.before.clear();
                self.say(format!("{} DELETED", gone.name));
            }
            return Event::Nothing;
        }
        let clubs = l.clubs.len() as i32;
        let seed = l.seed;
        let c = &mut l.channels[k];
        let round = |x: u8, by: i8, n: usize| (x as i32 + by as i32).rem_euclid(n as i32) as u8;
        match d {
            Chan::Turn(i, by) => c.board.turns(i as usize, by as i32),
            Chan::On(i) => c.board.on ^= ON[i as usize % ON.len()].1,
            Chan::Plain => c.board = Board { on: Board::default().on | margins::league::channels::LOGO, ..Board::default() },
            Chan::Dial(i, by) => { let x = c.persona.dial(i as usize); *x = (*x as i32 + by as i32).clamp(0, 4) as u8 }
            Chan::Loves(by) => {
                let now = c.persona.loves.map_or(0, |t| t as i32 + 1);
                c.persona.loves = (now + by as i32).rem_euclid(clubs + 1).checked_sub(1).filter(|t| *t >= 0).map(|t| t as u8);
            }
            Chan::Face(i) => {
                self.faced += 1;
                let now = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map_or(0, |d| d.as_nanos() as u64);
                let a = &mut c.anchors[i as usize & 1];
                a.look = Anchor::new(seed ^ now ^ (self.faced as u64) << 32).look;
            }
            Chan::Voice(i, by) => { let a = &mut c.anchors[i as usize & 1]; a.voice = round(a.voice, by, VOICE_NAMES.len()) }
            Chan::Often(by) => c.often = (c.often as i32 + by as i32).clamp(0, OFTEN.len() as i32 - 1) as u8,
            Chan::Studio(by) => c.studio = round(c.studio, by, STUDIOS.len()),
            Chan::New | Chan::Drop => {}
        }
        self.touched();
        self.save();
        Event::Nothing
    }

    /// One of a channel's two colours.
    pub(super) fn airs_in(&mut self, k: u8, ink: C) {
        let slot = (self.wardrobe.slot as usize).min(1);
        if let Some(c) = self.l.as_mut().and_then(|l| l.channels.get_mut(k as usize)) {
            c.colors[slot] = ink;
            self.touched();
            self.save();
        }
    }
    pub(super) fn aired_in(&self, k: u8) -> C {
        self.l.as_ref().and_then(|l| l.channels.get(k as usize)).map_or(LIT, |c| c.colors[(self.wardrobe.slot as usize).min(1)])
    }

    /// What is there now, for somebody who begins to change it; and what it is from then on (nothing: as it was).
    pub(super) fn aired(&self, k: u8) -> String {
        let (Page::Channel(at), Some(l)) = (self.at, &self.l) else { return String::new() };
        let Some(c) = l.channels.get(at as usize) else { return String::new() };
        match k - AIR {
            0 => c.name.clone(),
            1 => c.short.clone(),
            2 => c.motto.clone(),
            3 => c.show.clone(),
            i => c.anchors[i as usize & 1].name.clone(),
        }
    }
    pub(super) fn airs_as(&mut self, k: u8, t: String) {
        let (Page::Channel(at), Some(l)) = (self.at, &mut self.l) else { return };
        let Some(c) = l.channels.get_mut(at as usize) else { return };
        let t: String = t.chars().filter(|c| !"{}".contains(*c)).collect();
        if t.is_empty() {
            return;
        }
        match k - AIR {
            0 => c.name = t,
            1 => {
                // (Its letters on the logo change with them.)
                for p in &mut c.mark.pieces {
                    if let What::Word(_, w) = &mut p.what && *w == c.short {
                        *w = t.clone();
                    }
                }
                c.short = t;
            }
            2 => c.motto = t,
            3 => c.show = t,
            i => c.anchors[i as usize & 1].name = t,
        }
        self.touched();
        self.save();
    }
}

/// What the hosts of a channel wear: its colours.
pub fn suit(c: &Channel) -> margins::crew::Suit {
    margins::crew::Suit([mix(c.inks()[3], c.colors[0], 0.25), c.colors[1], c.colors[0]])
}
/// The one of its two colours that can be seen on a dark page.
pub fn vivid(c: &Channel) -> C {
    let much = |c: C| *c.iter().max().unwrap() as i32 * 2 - *c.iter().min().unwrap() as i32;
    if much(c.colors[1]) > much(c.colors[0]) { c.colors[1] } else { c.colors[0] }
}
