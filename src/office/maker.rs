//! Where somebody makes a logo of their own: plates, shapes, signs and letters ([`margins::marks`]), one over the other,
//! moved, turned and painted with the mouse, the keys or a controller. What comes of it is kept as an SVG file beside the
//! other pictures, and can be opened here again.

use super::pages::{EDGE, P, TOP, color, second};
use super::{Do, Office, Page};
use crate::kit::{self, BONE, C, DIM, Face, INK, LIT, LINE, PANEL, ROW, on};
use glam::Vec2;
use margins::brand::{self, Sign};
use margins::league::League;
use margins::marks::{self, Ink, Inks, KINDS, LETTERS, MOST, Mark, Piece, SHAPES, What};
use margins::stage::CLUBS;

/// The line a word on it is written in.
pub const WORD: u8 = 201;
pub const LONG: usize = 14;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Make {
    /// One of the things on it.
    Pick(u8),
    /// What is looked at beside it: shapes, letters, colours, or where something lies; and which kind of shapes.
    Tab(u8),
    Kind(u8),
    Shape(u8),
    /// A word in this cut.
    Cut(u8),
    /// Something new comes on top, or what is chosen becomes that.
    Swaps,
    /// Painted is what it is filled with, or the line round it; with one of the club's own colours.
    Edge(bool),
    Ink(u8),
    Thick(i8),
    Hollow,
    /// Across, down, size, width, height, and round: a step of it.
    Step(u8, i8),
    Flip,
    Twin,
    Inside,
    Middle,
    Up,
    Down,
    Copy,
    Gone,
    Undo,
    Redo,
    Afresh,
    Halo,
    Done,
}

#[derive(Clone, Copy, PartialEq)]
enum Hold {
    /// Moved from there, where it was then.
    Moves(Vec2, [f32; 2]),
    /// Larger or smaller: across, down or both, and how large it was.
    Sizes(Vec2, [bool; 2], [f32; 2]),
    Turns(f32, f32),
}

#[derive(Default)]
pub struct Maker {
    pub mark: Mark,
    on: Option<usize>,
    past: Vec<Mark>,
    next: Vec<Mark>,
    tab: u8,
    kind: u8,
    swaps: bool,
    edge: bool,
    hold: Option<Hold>,
    /// What was last changed, and since when (s): the same thing again at once is one change.
    what: u8,
    since: f32,
    /// Where it lies (pixels) and all there is round it, and whether its middle lines are to be seen.
    pub field: [f32; 4],
    all: [f32; 4],
    guides: [bool; 2],
    rough: (u64, Vec<(u16, u16, u16, C)>),
    /// Something on it has been changed since it was last kept.
    new: bool,
}
/// How many squares it is made of while something on it moves.
const ROUGH: usize = 300;
/// How far back one can go.
const PAST: usize = 80;

const OWN: [(&str, Ink); 6] = [("FIRST", Ink::First), ("SECOND", Ink::Second), ("LIGHT", Ink::Light), ("DARK", Ink::Dark), ("DEEP", Ink::Deep), ("BRIGHT", Ink::Bright)];
const STEPS: [(&str, &str, &str); 6] = [("ACROSS", "<", ">"), ("DOWN", "^", "V"), ("SIZE", "-", "+"), ("WIDTH", "-", "+"), ("HEIGHT", "-", "+"), ("TURN", "<", ">")];

fn stamp(m: &Mark, c: &Inks) -> u64 {
    use std::hash::{Hash, Hasher};
    let mut h = std::hash::DefaultHasher::new();
    (format!("{m:?}"), c).hash(&mut h);
    h.finish()
}

impl Maker {
    /// Something is about to change: what was there can be had again.
    fn changes(&mut self, what: u8) {
        if what == 0 || what != self.what || self.since > 0.8 {
            self.past.push(self.mark.clone());
            if self.past.len() > PAST {
                self.past.remove(0);
            }
        }
        self.next.clear();
        (self.what, self.since, self.new) = (what, 0.0, true);
    }
    fn piece(&mut self) -> Option<&mut Piece> {
        self.mark.pieces.get_mut(self.on?)
    }
    fn adds(&mut self, p: Piece) {
        if self.mark.pieces.len() < MOST {
            self.mark.pieces.push(p);
            self.on = Some(self.mark.pieces.len() - 1);
        }
    }
    /// From the window to where it lies on the mark.
    fn at(&self, m: [f32; 2]) -> Vec2 {
        let f = self.field;
        Vec2::new((m[0] - f[0]) / f[2].max(1.0), (m[1] - f[1]) / f[3].max(1.0)) * 2.0 - 1.0
    }
    pub fn over(&self, m: [f32; 2]) -> bool {
        let f = self.all;
        f[2] > 0.0 && (f[0]..f[0] + f[2]).contains(&m[0]) && (f[1]..f[1] + f[3]).contains(&m[1])
    }
}

/// The corners of something as it lies, from the upper left one round, and where it is held to be turned.
fn corners(q: &Piece) -> ([Vec2; 4], Vec2) {
    let flat = Piece { at: [0.0; 2], turn: 0.0, twin: false, ..q.clone() };
    let (mut lo, mut hi) = (Vec2::splat(9.0), Vec2::splat(-9.0));
    flat.ways().iter().flatten().for_each(|p| (lo, hi) = (lo.min(*p), hi.max(*p)));
    if lo.x > hi.x {
        (lo, hi) = (Vec2::splat(-0.1), Vec2::splat(0.1));
    }
    let (s, c) = q.turn.to_radians().sin_cos();
    let at = |x: f32, y: f32| Vec2::new(x * c - y * s + q.at[0], x * s + y * c + q.at[1]);
    ([at(lo.x, lo.y), at(hi.x, lo.y), at(hi.x, hi.y), at(lo.x, hi.y)], at((lo.x + hi.x) * 0.5, lo.y - 0.14))
}

impl Office {
    /// Somebody begins: with the logo the club has if it was made here, else with its crest.
    pub(super) fn makes(&mut self, c: u8) {
        let Some(l) = &self.l else { return };
        let sign = super::about::sign_of(l, c);
        let old = match &sign {
            Sign::Picture(n) if n.ends_with(".svg") => brand::folder().and_then(|f| std::fs::read_to_string(f.join(n)).ok()).and_then(|t| Mark::reads(&t)),
            _ => None,
        };
        let k = match sign {
            Sign::Crest(k) => k,
            _ => l.club(c).came.as_ref().map_or(super::about::shape(c), |x| x.crest),
        };
        let mark = old.unwrap_or_else(|| Mark { halo: true, ..marks::crest(&CLUBS[c as usize].short, k) });
        self.maker = Maker { on: mark.pieces.len().checked_sub(1), mark, since: 9.0, ..Default::default() };
    }

    fn inks_of(l: &League, c: u8) -> Inks {
        brand::inks(c as usize, super::about::two(l, c))
    }

    pub(super) fn maker(&mut self, p: &mut P, l: &League, c: u8) {
        let inks = Self::inks_of(l, c);
        let (x, w) = (EDGE, p.w - 2.0 * EDGE);
        let (y, h) = (TOP, p.h - 72.0 - TOP);
        let lw = 268.0;
        let side = (h - 126.0).min(w * 0.42);
        let cx = x + lw + 24.0;
        self.lies(p, &inks, c, cx, y, side);
        self.layers(p, &inks, x, y, lw, h);
        // What there is to do with all of it.
        let by = y + side + 14.0;
        let b = (side - 30.0) / 4.0;
        for (i, (word, d, some)) in [("UNDO", Make::Undo, !self.maker.past.is_empty()), ("REDO", Make::Redo, !self.maker.next.is_empty()), (if self.sure == Some(Do::Make(Make::Afresh)) { "SURE?" } else { "START OVER" }, Make::Afresh, true), (if self.maker.mark.halo { "RIM: ON" } else { "RIM: OFF" }, Make::Halo, true)].into_iter().enumerate() {
            let bx = cx + i as f32 * (b + 10.0);
            let lit = p.place(Do::Make(d), bx, by, b, 42.0);
            p.rect(bx, by, b, 42.0, if lit { LIT } else { ROW }, 1.0);
            p.center(Face::Bold, 13.0, word, bx + b * 0.5, by + 21.0, if lit { INK } else if some { BONE } else { DIM });
        }
        p.button(Do::Make(Make::Done), "KEEP IT AND WEAR IT", cx, by + 52.0, side, 50.0, true);
        // And with what is chosen.
        let rx = cx + side + 28.0;
        let rw = x + w - rx;
        let list = ["SHAPES", "LETTERS", "COLORS", "PLACE"].iter().enumerate().map(|(i, t)| (*t, Do::Make(Make::Tab(i as u8)))).collect::<Vec<_>>();
        p.tabs(&list, self.maker.tab as usize, rx, y, 40.0, 14.0);
        p.rule(rx, y + 40.0, rw);
        let (ty, th) = (y + 58.0, h - 58.0);
        match self.maker.tab {
            0 => self.shapes_of_it(p, rx, ty, rw, th),
            1 => self.letters_of_it(p, c, rx, ty, rw),
            2 => self.colors_of_it(p, &inks, rx, ty, rw, th),
            _ => self.place_of_it(p, rx, ty, rw),
        }
    }

    /// The mark itself, and how small it can be.
    fn lies(&mut self, p: &mut P, inks: &Inks, c: u8, x: f32, y: f32, side: f32) {
        let z = p.k;
        let small = 92.0;
        p.rect(x, y, side, side, PANEL, 1.0);
        // (Squares to measure by.)
        for i in 1..12 {
            let at = side * i as f32 / 12.0;
            p.rect(x + at, y, 1.0 / z, side, ROW, 0.9);
            p.rect(x, y + at, side, 1.0 / z, ROW, 0.9);
        }
        let pad = side * 0.05;
        let (fx, fy, fs) = (x + pad, y + pad, side - 2.0 * pad);
        // (A mark keeps clear of the edges of its box, and with a rim a little more.)
        let (mx, my, ms) = { let s = fs * 0.90 * if self.maker.mark.halo { 0.90 } else { 1.0 }; (fx + (fs - s) * 0.5, fy + (fs - s) * 0.5, s) };
        self.maker.field = [mx, my, ms, ms].map(|v| v * z);
        self.maker.all = [x, y, side, side].map(|v| v * z);
        let key = stamp(&self.maker.mark, inks);
        let drawn = || self.maker.mark.drawn(inks);
        if self.maker.hold.is_some() || self.maker.since < 0.22 {
            if self.maker.rough.0 != key {
                let flat = drawn().flat(ROUGH);
                self.maker.rough = (key, spans(&flat, ROUGH));
            }
            let one = fs / ROUGH as f32;
            for (j, a, b, c) in &self.maker.rough.1 {
                p.rect(fx + *a as f32 * one, fy + *j as f32 * one, (b - a) as f32 * one, one + 0.3 / z, kit::not_ours(*c), 1.0);
            }
        } else {
            kit::drawn(p.out, key, (fx + fs * 0.5) * z, (fy + fs * 0.5) * z, fs * z, |n| drawn().flat(n));
            // (On the club's colours, and on dark and light, as small as on a score board.)
            for (i, ground) in [color(c), second(c), INK].into_iter().enumerate() {
                let (sx, sy) = (x + side - (3 - i) as f32 * (small * 0.62 + 6.0) - 4.0, y + side - small * 0.62 - 10.0);
                p.rect(sx, sy, small * 0.62, small * 0.62, ground, 1.0);
                kit::drawn(p.out, key, (sx + small * 0.31) * z, (sy + small * 0.31) * z, small * 0.54 * z, |n| drawn().flat(n));
            }
        }
        let at = |q: Vec2| [mx + (q.x + 1.0) * 0.5 * ms, my + (q.y + 1.0) * 0.5 * ms];
        for (k, on) in self.maker.guides.into_iter().enumerate() {
            if on && self.maker.hold.is_some() {
                if k == 0 { p.rect(x + side * 0.5 - 1.0, y, 2.0, side, LIT, 0.8) } else { p.rect(x, y + side * 0.5 - 1.0, side, 2.0, LIT, 0.8) }
            }
        }
        if let Some(q) = self.maker.on.and_then(|i| self.maker.mark.pieces.get(i)) {
            let (c, top) = corners(q);
            for i in 0..4 {
                p.line(at(c[i]), at(c[(i + 1) % 4]), 3.0, INK, 0.7);
                p.line(at(c[i]), at(c[(i + 1) % 4]), 1.6, LIT, 1.0);
            }
            p.line(at(c[0].lerp(c[1], 0.5)), at(top), 1.6, LIT, 1.0);
            let dot = |p: &mut P, q: [f32; 2], s: f32| {
                p.rect(q[0] - s - 2.0, q[1] - s - 2.0, 2.0 * s + 4.0, 2.0 * s + 4.0, INK, 1.0);
                p.rect(q[0] - s, q[1] - s, 2.0 * s, 2.0 * s, LIT, 1.0);
            };
            for i in 0..4 {
                dot(p, at(c[i]), 5.0);
                dot(p, at(c[i].lerp(c[(i + 1) % 4], 0.5)), 3.0);
            }
            dot(p, at(top), 5.0);
        }
        p.frame(x, y, side, side, 1.4, LINE);
    }

    /// What is on it, the uppermost first.
    fn layers(&mut self, p: &mut P, inks: &Inks, x: f32, y: f32, w: f32, h: f32) {
        let m = &self.maker;
        let n = m.mark.pieces.len();
        p.head(&format!("ON IT: {n}"), x, y + 8.0, w);
        let foot = 2.0 * 46.0;
        let (y0, room) = (y + 30.0, h - 30.0 - foot - 10.0);
        let one = (room / n.max(1) as f32).min(48.0);
        let z = p.k;
        for (i, q) in m.mark.pieces.iter().enumerate() {
            let ry = y0 + (n - 1 - i) as f32 * one;
            let own = m.on == Some(i);
            let lit = p.place(Do::Make(Make::Pick(i as u8)), x, ry, w, one - 3.0);
            p.rect(x, ry, w, one - 3.0, if lit { LIT } else if own { BONE } else { ROW }, if lit || own { 1.0 } else { 0.55 });
            let s = one - 9.0;
            p.rect(x + 4.0, ry + 3.0, s, s, if q.hollow { q.line_ink } else { q.ink }.of(inks), 1.0);
            // (As the shape it is, in whatever can be seen on that.)
            if let What::Shape(k) = q.what {
                let c = on(if q.hollow { q.line_ink } else { q.ink }.of(inks));
                thumb(p, k, (x + 4.0 + s * 0.5) * z, (ry + 3.0 + s * 0.5) * z, (s - 6.0) * z, c);
            } else {
                p.center(Face::Big, s * 0.5, "A", x + 4.0 + s * 0.5, ry + 3.0 + s * 0.5, on(q.ink.of(inks)));
            }
            p.fit(Face::Bold, 12.0, &q.name(), x + s + 16.0, ry + (one - 3.0) * 0.5, w - s - 24.0, if lit || own { INK } else { BONE });
        }
        let b = (w - 8.0) * 0.5;
        for (i, (word, d)) in [("UP", Make::Up), ("DOWN", Make::Down), ("COPY", Make::Copy), ("DELETE", Make::Gone)].into_iter().enumerate() {
            p.button(Do::Make(d), word, x + (i % 2) as f32 * (b + 8.0), y + h - foot + (i / 2) as f32 * 46.0, b, 38.0, false);
        }
    }

    fn shapes_of_it(&mut self, p: &mut P, x: f32, y: f32, w: f32, h: f32) {
        let m = &self.maker;
        let list: Vec<(&str, Do)> = KINDS.iter().enumerate().map(|(i, k)| (k.0, Do::Make(Make::Kind(i as u8)))).collect();
        p.tabs(&list, m.kind as usize, x, y, 34.0, 12.0);
        let (first, n) = (KINDS[..m.kind as usize].iter().map(|k| k.1).sum::<usize>(), KINDS[m.kind as usize].1);
        let (y0, room) = (y + 48.0, h - 48.0 - 56.0);
        let side = |cols: usize| ((w + 8.0) / cols as f32 - 8.0).min((room + 8.0) / n.div_ceil(cols) as f32 - 8.0 - 20.0);
        let cols = (3..9).max_by(|a, b| side(*a).total_cmp(&side(*b)).then(b.cmp(a))).unwrap_or(5);
        let (cw, s) = ((w + 8.0) / cols as f32 - 8.0, side(cols).min(150.0));
        let z = p.k;
        for i in 0..n {
            let k = (first + i) as u8;
            let (bx, by) = (x + (i % cols) as f32 * (cw + 8.0), y0 + (i / cols) as f32 * (s + 28.0));
            let lit = p.place(Do::Make(Make::Shape(k)), bx, by, cw, s + 20.0);
            p.rect(bx, by, cw, s + 20.0, if lit { LIT } else { ROW }, if lit { 1.0 } else { 0.55 });
            thumb(p, k, (bx + cw * 0.5) * z, (by + s * 0.5) * z, (s * 0.78) * z, if lit { INK } else { BONE });
            p.center(Face::Mono, 9.0, SHAPES[k as usize].name, bx + cw * 0.5, by + s + 8.0, if lit { INK } else { DIM });
        }
        let word = if m.swaps { "TURNS WHAT IS CHOSEN INTO IT" } else { "COMES ON TOP" };
        p.button(Do::Make(Make::Swaps), &format!("A SHAPE {word}"), x, y + h - 46.0, w, 40.0, false);
    }

    fn letters_of_it(&mut self, p: &mut P, c: u8, x: f32, y: f32, w: f32) {
        let now = self.word_of_it(c);
        p.head("THE WORD", x, y + 8.0, w);
        self.field(p, WORD, &now, x, y + 30.0, w, 50.0);
        p.head("ITS LETTERS", x, y + 110.0, w);
        let own = self.maker.on.and_then(|i| match &self.maker.mark.pieces.get(i)?.what { What::Word(s, _) => Some(*s), _ => None });
        let z = p.k;
        for s in 0..LETTERS {
            let (by, h) = (y + 132.0 + s as f32 * 92.0, 84.0);
            let lit = p.place(Do::Make(Make::Cut(s as u8)), x, by, w, h);
            p.rect(x, by, w, h, if lit { LIT } else { ROW }, if lit { 1.0 } else { 0.55 });
            if own == Some(s as u8) {
                p.rect(x, by, 6.0, h, LIT, 1.0);
            }
            p.t(Face::Mono, 10.0, marks::lettering(s), x + 20.0, by + h * 0.5, if lit { INK } else { DIM });
            // (As large as it has room for.)
            let (high, room) = (44.0 * z, (w - 130.0) * z);
            let n = room.ceil() as usize;
            let word = if now.is_empty() { "ABC".into() } else { now.clone() };
            let key = { use std::hash::{Hash, Hasher}; let mut q = std::hash::DefaultHasher::new(); ("word", &word, s).hash(&mut q); q.finish() };
            kit::drawn(p.out, key, (x + 100.0) * z + room * 0.5, (by + h * 0.5) * z, room, |_| {
                let ways: Vec<Vec<Vec2>> = marks::lines(&word, s, high, room, Vec2::splat(n as f32 * 0.5)).into_iter().map(|q| q.0).collect();
                vec![(if lit { INK } else { BONE }, margins::canvas::Canvas::new(n, n).inside(&ways).bytes(n))]
            });
        }
        p.para(Face::Mono, 11.0, "Press one of them: a word on it that is chosen gets these letters, or a new word comes on top.", x, y + 132.0 + LETTERS as f32 * 92.0 + 14.0, w, 2, DIM);
    }

    fn colors_of_it(&mut self, p: &mut P, inks: &Inks, x: f32, y: f32, w: f32, h: f32) {
        let Some(q) = self.maker.on.and_then(|i| self.maker.mark.pieces.get(i)).cloned() else {
            p.t(Face::Mono, 12.0, "NOTHING ON IT IS CHOSEN.", x, y + 20.0, DIM);
            return;
        };
        let edge = self.maker.edge;
        let half = (w - 10.0) * 0.5;
        for (i, (word, ink)) in [("FILLED WITH", q.ink), ("LINE ROUND IT", q.line_ink)].into_iter().enumerate() {
            let bx = x + i as f32 * (half + 10.0);
            let lit = p.place(Do::Make(Make::Edge(i == 1)), bx, y, half, 58.0);
            let c = ink.of(inks);
            p.rect(bx, y, half, 58.0, kit::not_ours(c), 1.0);
            p.t(Face::Bold, 13.0, word, bx + 16.0, y + 29.0, on(c));
            let own = edge == (i == 1);
            p.frame(bx, y, half, 58.0, if own { 4.0 } else { 1.4 }, if own { LIT } else if lit { BONE } else { LINE });
        }
        // The line: how thick, and whether it is all there is.
        let ty = y + 70.0;
        stepper(p, &format!("LINE {:.0}", q.line * 100.0), [Make::Thick(-1), Make::Thick(1)], ["-", "+"], x, ty, half);
        p.button(Do::Make(Make::Hollow), if q.hollow { "ONLY THE LINE: YES" } else { "ONLY THE LINE: NO" }, x + half + 10.0, ty, half, 42.0, q.hollow);
        p.head("THE CLUB'S OWN", x, ty + 72.0, w);
        let own = if edge { q.line_ink } else { q.ink };
        let b = (w - 50.0) / 6.0;
        for (i, (word, ink)) in OWN.into_iter().enumerate() {
            let (bx, by) = (x + i as f32 * (b + 10.0), ty + 92.0);
            let c = ink.of(inks);
            let lit = p.place(Do::Make(Make::Ink(i as u8)), bx, by, b, 54.0);
            p.rect(bx, by, b, 54.0, kit::not_ours(c), 1.0);
            p.center(Face::Mono, 10.0, word, bx + b * 0.5, by + 27.0, on(c));
            p.frame(bx, by, b, 54.0, if own == ink { 4.0 } else { 1.4 }, if own == ink || lit { LIT } else { LINE });
        }
        let iy = ty + 180.0;
        p.head("ANY OTHER", x, iy, w);
        self.inks(p, own.of(inks), x, iy + 20.0, w, (h - (iy - y) - 24.0).min(360.0));
    }

    fn place_of_it(&mut self, p: &mut P, x: f32, y: f32, w: f32) {
        let Some(q) = self.maker.on.and_then(|i| self.maker.mark.pieces.get(i)).cloned() else {
            p.t(Face::Mono, 12.0, "NOTHING ON IT IS CHOSEN.", x, y + 20.0, DIM);
            return;
        };
        let half = (w - 10.0) * 0.5;
        let now = [q.at[0] * 100.0, q.at[1] * 100.0, (q.size[0] * q.size[1]).sqrt() * 100.0, q.size[0] * 100.0, q.size[1] * 100.0, q.turn];
        for (i, (word, a, b)) in STEPS.into_iter().enumerate() {
            stepper(p, &format!("{word} {:.0}", now[i]), [Make::Step(i as u8, -1), Make::Step(i as u8, 1)], [a, b], x + (i % 2) as f32 * (half + 10.0), y + (i / 2) as f32 * 54.0, half);
        }
        let ty = y + 3.0 * 54.0 + 14.0;
        for (i, (word, d, on)) in [("MIRRORED", Make::Flip, q.flip), ("ALSO ON THE OTHER SIDE", Make::Twin, q.twin), ("ONLY ON THE LOWEST ONE", Make::Inside, q.inside), ("TO THE MIDDLE", Make::Middle, false)].into_iter().enumerate() {
            p.button(Do::Make(d), &if d == Make::Middle { word.to_string() } else { format!("{word}: {}", if on { "YES" } else { "NO" }) }, x + (i % 2) as f32 * (half + 10.0), ty + (i / 2) as f32 * 54.0, half, 44.0, on);
        }
        p.para(Face::Mono, 11.0, "On the picture: drag it to move it, a corner to change its size, a side to stretch it, the dot above it to turn it. The wheel makes it larger or smaller. DEL takes it away, CTRL and Z goes back.", x, ty + 130.0, w, 6, DIM);
    }

    /// The word that is chosen, or the club's letters for a new one.
    pub(super) fn word_of_it(&self, c: u8) -> String {
        match self.maker.on.and_then(|i| self.maker.mark.pieces.get(i)).map(|q| &q.what) {
            Some(What::Word(_, t)) => t.clone(),
            _ => CLUBS[c as usize].short.clone(),
        }
    }
    pub(super) fn words_it(&mut self, t: String) {
        if t.is_empty() {
            return;
        }
        self.maker.changes(0);
        match self.maker.piece() {
            Some(Piece { what: What::Word(_, old), .. }) => *old = t,
            _ => self.maker.adds(letters(0, t)),
        }
    }

    // ---- With the mouse ----
    /// It takes hold of something there.
    pub(super) fn takes(&mut self, m: [f32; 2]) -> bool {
        if !matches!(self.at, Page::Maker(_)) || !self.maker.over(m) || self.mixer.over() || self.small_over(m) {
            return false;
        }
        let it = &mut self.maker;
        let q = it.at(m);
        let near = 13.0 / it.field[2].max(1.0) * 2.0 * self.scale.max(0.5);
        let mut hold = None;
        if let Some(own) = it.on.and_then(|i| it.mark.pieces.get(i)) {
            let (c, top) = corners(own);
            if q.distance(top) < near {
                let d = q - Vec2::from(own.at);
                hold = Some(Hold::Turns(d.y.atan2(d.x), own.turn));
            } else if c.iter().any(|c| q.distance(*c) < near) {
                hold = Some(Hold::Sizes(q, [true; 2], own.size));
            } else if let Some(i) = (0..4).find(|i| q.distance(c[*i].lerp(c[(i + 1) % 4], 0.5)) < near) {
                hold = Some(Hold::Sizes(q, [i % 2 == 1, i % 2 == 0], own.size));
            } else if own.hit(q) {
                // (What is chosen is moved even if something lies over it.)
                hold = Some(Hold::Moves(q, own.at));
            }
        }
        if hold.is_none() {
            // (Something that is only to be seen on the lowest one is found only there.)
            let on = |i: usize| { let x = &it.mark.pieces[i]; x.hit(q) && (!x.inside || it.mark.pieces[0].hit(q)) };
            it.on = (0..it.mark.pieces.len()).rev().find(|i| on(*i));
            hold = it.on.map(|i| Hold::Moves(q, it.mark.pieces[i].at));
        }
        if hold.is_some() {
            it.changes(0);
            // (Only held so far.)
            it.new = true;
        }
        it.hold = hold;
        true
    }
    /// And it goes along.
    pub(super) fn along(&mut self, m: [f32; 2]) -> bool {
        let Some(h) = self.maker.hold else { return false };
        let q = self.maker.at(m);
        let it = &mut self.maker;
        it.since = 0.0;
        it.guides = [false; 2];
        let mut guides = [false; 2];
        let Some(p) = it.piece() else { return true };
        match h {
            Hold::Moves(from, was) => {
                let d = q - from;
                p.at = [(was[0] + d.x).clamp(-1.3, 1.3), (was[1] + d.y).clamp(-1.3, 1.3)];
                // (The middle holds it a little.)
                for k in 0..2 {
                    if p.at[k].abs() < 0.022 {
                        (p.at[k], guides[k]) = (0.0, true);
                    }
                }
            }
            Hold::Sizes(from, which, was) => {
                let (s, c) = (-p.turn.to_radians()).sin_cos();
                let own = |v: Vec2| { let v = v - Vec2::from(p.at); Vec2::new(v.x * c - v.y * s, v.x * s + v.y * c) };
                let (a, b) = (own(from), own(q));
                let by = if which == [true; 2] { [b.length() / a.length().max(0.02); 2] } else { [if which[0] { (b.x / a.x).abs() } else { 1.0 }, if which[1] { (b.y / a.y).abs() } else { 1.0 }] };
                p.size = std::array::from_fn(|k| (was[k] * if by[k].is_finite() { by[k] } else { 1.0 }).clamp(0.02, 2.5));
            }
            Hold::Turns(from, was) => {
                let d = q - Vec2::from(p.at);
                let t = was + (d.y.atan2(d.x) - from).to_degrees();
                // (Every 15 degrees it stays a little.)
                let near = (t / 15.0).round() * 15.0;
                p.turn = (if (t - near).abs() < 2.5 { near } else { t } + 180.0).rem_euclid(360.0) - 180.0;
            }
        }
        it.guides = guides;
        true
    }
    pub(super) fn puts_down(&mut self) {
        if self.maker.hold.take().is_some() {
            // (Nothing was done with it: nothing to go back to.)
            if self.maker.past.last() == Some(&self.maker.mark) {
                self.maker.past.pop();
            }
            self.maker.since = 0.3;
        }
    }
    /// The wheel over it.
    pub(super) fn swells(&mut self, by: i32) -> bool {
        if !matches!(self.at, Page::Maker(_)) || !self.mouse.is_some_and(|m| self.maker.over(m)) {
            return false;
        }
        let _ = self.making(Make::Step(2, if by < 0 { 2 } else { -2 }));
        true
    }
    /// A key that means something only here.
    pub fn key_of_it(&mut self, k: winit::keyboard::KeyCode, ctrl: bool) -> bool {
        use winit::keyboard::KeyCode as K;
        if !matches!(self.at, Page::Maker(_)) || self.types() {
            return false;
        }
        let d = match k {
            K::Delete | K::Backspace => Make::Gone,
            K::KeyZ if ctrl => Make::Undo,
            K::KeyY if ctrl => Make::Redo,
            K::KeyD | K::KeyC if ctrl => Make::Copy,
            _ => return false,
        };
        self.making(d);
        true
    }

    pub(super) fn making(&mut self, d: Make) {
        let Page::Maker(c) = self.at else { return };
        let word = self.word_of_it(c);
        let it = &mut self.maker;
        match d {
            Make::Tab(k) => return it.tab = k % 4,
            Make::Kind(k) => return it.kind = k % 4,
            Make::Swaps => return it.swaps = !it.swaps,
            Make::Edge(e) => return it.edge = e,
            Make::Pick(k) => return it.on = Some(k as usize).filter(|k| *k < it.mark.pieces.len()),
            Make::Undo | Make::Redo => {
                let (from, to) = if d == Make::Undo { (&mut it.past, &mut it.next) } else { (&mut it.next, &mut it.past) };
                if let Some(m) = from.pop() {
                    to.push(std::mem::replace(&mut it.mark, m));
                    it.on = it.on.filter(|k| *k < it.mark.pieces.len());
                    (it.since, it.what, it.new) = (0.3, 0, true);
                }
                return;
            }
            Make::Afresh => {
                if self.asked(Do::Make(d)) {
                    let Some(l) = &self.l else { return };
                    let k = l.club(c).came.as_ref().map_or(super::about::shape(c), |x| x.crest);
                    self.maker.changes(0);
                    self.maker.mark = Mark { halo: true, pieces: marks::crest(&CLUBS[c as usize].short, k).pieces.into_iter().take(1).collect() };
                    self.maker.on = Some(0);
                }
                return;
            }
            Make::Done => return self.keeps_it(c),
            Make::Shape(k) => {
                it.changes(0);
                let what = What::Shape(k % SHAPES.len() as u8);
                if it.swaps && it.on.is_some() {
                    if let Some(p) = it.piece() {
                        p.what = what;
                    }
                } else if it.mark.pieces.len() >= MOST {
                    self.say("THERE IS NO MORE ROOM ON IT");
                } else {
                    // (A plate goes below everything if there is none yet.)
                    let first = it.mark.pieces.is_empty();
                    let new = Piece::new(what, if first { Ink::First } else { Ink::Second });
                    let over = new.inside;
                    it.adds(if first || over { new } else { Piece { size: [0.5; 2], ..new } });
                }
                return;
            }
            Make::Cut(s) => {
                it.changes(0);
                match it.piece() {
                    Some(Piece { what: What::Word(old, _), .. }) => *old = s,
                    _ => it.adds(letters(s, word)),
                }
                return;
            }
            Make::Halo => {
                it.changes(0);
                return it.mark.halo = !it.mark.halo;
            }
            _ => {}
        }
        let Some(i) = it.on.filter(|i| *i < it.mark.pieces.len()) else { return };
        it.changes(match d { Make::Step(k, _) => 1 + k, Make::Thick(_) => 9, _ => 0 });
        let n = it.mark.pieces.len();
        let p = &mut it.mark.pieces[i];
        let edge = it.edge;
        match d {
            Make::Ink(k) => {
                let ink = OWN[k as usize % 6].1;
                if edge { p.line_ink = ink } else { p.ink = ink }
            }
            Make::Thick(by) => p.line = ((p.line * 100.0).round() + by as f32).clamp(0.0, 40.0) / 100.0,
            Make::Hollow => {
                p.hollow = !p.hollow;
                if p.hollow && p.line == 0.0 {
                    p.line = 0.06;
                }
            }
            Make::Step(k, by) => {
                let by = by as f32;
                match k {
                    0 | 1 => p.at[k as usize] = ((p.at[k as usize] * 100.0).round() + by).clamp(-130.0, 130.0) / 100.0,
                    2 => p.size = p.size.map(|s| (s * 1.03f32.powf(by)).clamp(0.02, 2.5)),
                    3 | 4 => p.size[k as usize - 3] = (p.size[k as usize - 3] * 1.03f32.powf(by)).clamp(0.02, 2.5),
                    _ => p.turn = (p.turn.round() + by * 5.0 + 180.0).rem_euclid(360.0) - 180.0,
                }
            }
            Make::Flip => p.flip = !p.flip,
            Make::Twin => p.twin = !p.twin,
            Make::Inside => p.inside = !p.inside,
            Make::Middle => p.at = [0.0; 2],
            Make::Up if i + 1 < n => {
                it.mark.pieces.swap(i, i + 1);
                it.on = Some(i + 1);
            }
            Make::Down if i > 0 => {
                it.mark.pieces.swap(i, i - 1);
                it.on = Some(i - 1);
            }
            Make::Copy if n < MOST => {
                let mut new = p.clone();
                new.at = new.at.map(|a| (a + 0.06).min(1.3));
                it.mark.pieces.insert(i + 1, new);
                it.on = Some(i + 1);
            }
            Make::Gone => {
                it.mark.pieces.remove(i);
                it.on = (n > 1).then(|| i.saturating_sub(1));
            }
            _ => {}
        }
    }

    /// The colour of what is chosen is this one.
    pub(super) fn dyes_it(&mut self, c: C) {
        let edge = self.maker.edge;
        if self.maker.on.is_some() {
            self.maker.changes(20 + edge as u8);
        }
        if let Some(p) = self.maker.piece() {
            if edge { p.line_ink = Ink::Own(c) } else { p.ink = Ink::Own(c) }
        }
    }
    pub(super) fn dyed_it(&self, c: u8) -> C {
        let (Some(l), Some(p)) = (&self.l, self.maker.on.and_then(|i| self.maker.mark.pieces.get(i))) else { return LIT };
        if self.maker.edge { p.line_ink } else { p.ink }.of(&Self::inks_of(l, c))
    }

    /// It is kept as a file, and is this club's logo.
    fn keeps_it(&mut self, c: u8) {
        let Some(l) = &mut self.l else { return };
        if self.maker.mark.pieces.is_empty() {
            return self.say("THERE IS NOTHING ON IT YET");
        }
        let svg = self.maker.mark.svg(&Self::inks_of(l, c));
        match brand::makes(&CLUBS[c as usize].short, &svg) {
            Ok(n) => {
                l.clubs[c as usize].brand.sign = Sign::Picture(n);
                self.maker.new = false;
                self.branded();
                self.pictures = brand::pictures();
                self.back();
                self.say(format!("THE LOGO OF THE {} NOW", super::pages::name(c)));
            }
            Err(e) => self.say(e),
        }
    }
    /// Whether something on it would be lost.
    pub(super) fn unkept(&self) -> bool {
        matches!(self.at, Page::Maker(_)) && self.maker.new && !self.maker.past.is_empty()
    }
    pub(super) fn ages_it(&mut self, dt: f32) {
        self.maker.since += dt;
    }
}

/// A new word, with a dark line round it.
fn letters(style: u8, t: String) -> Piece {
    Piece { size: [0.3; 2], line: 0.10, ..Piece::new(What::Word(style, t), Ink::Light) }
}

fn thumb(p: &mut P, k: u8, x: f32, y: f32, size: f32, c: C) {
    // (Every shape once, in whatever colour.)
    kit::drawn_in(p.out, 0x5a9e_0000 + k as u64, x, y, size, c, |n| {
        let ways: Vec<Vec<Vec2>> = SHAPES[k as usize % SHAPES.len()].ways().into_iter().map(|r| r.into_iter().map(|q| (q.clamp(Vec2::splat(-1.0), Vec2::splat(1.0)) + 1.0) * 0.5 * n as f32).collect()).collect();
        vec![(c, margins::canvas::Canvas::new(n, n).inside(&ways).bytes(n))]
    });
}

fn stepper(p: &mut P, word: &str, does: [Make; 2], signs: [&str; 2], x: f32, y: f32, w: f32) {
    p.rect(x, y, w, 42.0, PANEL, 1.0);
    p.center(Face::Bold, 12.0, word, x + w * 0.5, y + 21.0, BONE);
    for (i, d) in does.into_iter().enumerate() {
        let bx = if i == 0 { x } else { x + w - 46.0 };
        let lit = p.place(Do::Make(d), bx, y, 46.0, 42.0);
        p.rect(bx, y, 46.0, 42.0, if lit { LIT } else { ROW }, 1.0);
        p.center(Face::Big, 18.0, signs[i], bx + 23.0, y + 21.0, if lit { INK } else { BONE });
    }
}

/// Lines across of what lies uppermost: how far down, from where to where, and its colour.
fn spans(all: &[(C, Vec<u8>)], n: usize) -> Vec<(u16, u16, u16, C)> {
    use rayon::prelude::*;
    (0..n).into_par_iter().flat_map_iter(|y| {
        let at = |x: usize| all.iter().rev().find(|l| l.1[y * n + x] > 127).map(|l| l.0);
        let mut out: Vec<(u16, u16, u16, C)> = Vec::new();
        let mut from: Option<(usize, C)> = None;
        for x in 0..=n {
            let c = if x < n { at(x) } else { None };
            if from.map(|f| f.1) != c {
                if let Some((a, c)) = from {
                    out.push((y as u16, a as u16, x as u16, c));
                }
                from = c.map(|c| (x, c));
            }
        }
        out
    }).collect()
}
