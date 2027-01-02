//! Where somebody makes a logo of their own: plates, shapes, signs and letters ([`margins::marks`]), one over the other,
//! moved, turned and painted with the mouse, the keys or a controller, as in any drawing program. What comes of it is kept as
//! an SVG file beside the other pictures, and can be opened here again.

use super::pages::{EDGE, P, TOP};
use super::grounds::{FILED, ZONES};
use super::{Do, Office, Page};
use crate::kit::{self, BONE, C, DIM, Face, INK, LIT, LINE, PANEL, ROW, on};
use glam::Vec2;
use margins::brand::{self, Sign};
use margins::compose::{self, Frame};
use margins::ground::Says;
use margins::league::League;
use margins::marks::{self, Ink, Inks, KINDS, LETTERS, MOST, Mark, Piece, SHAPES, What};
use margins::stage::CLUBS;
use winit::window::CursorIcon;

/// The line a word on it is written in, and that for the name of a layer.
pub const WORD: u8 = 201;
pub const NAME: u8 = 202;
pub const LONG: usize = 14;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Make {
    /// One of the things on it, or one of its groups.
    Pick(u8),
    Whole(u8),
    /// Everything, or nothing.
    All(bool),
    /// Whether it is to be seen, and whether it stays as it is; the same for a group; and whether that lists what is in it.
    Eye(u8),
    Lock(u8),
    Eyes(u8),
    Locks(u8),
    Fold(u8),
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
    Flip(bool),
    Twin,
    Inside,
    Align(u8),
    Spread(bool),
    /// Over and under the others: up or down, by one or all the way.
    Order(bool, bool),
    Group,
    Loose,
    Copy,
    /// Into the hand, out of it, and both at once.
    Takes,
    Puts,
    Gone,
    Undo,
    Redo,
    Afresh,
    Halo,
    Near(i8),
    Done,
}

/// What the mouse would do there, for the picture it shows itself as.
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Hand {
    Icon(CursorIcon),
    Turns,
}

/// What the mouse has hold of.
#[derive(Clone, PartialEq)]
enum Hold {
    /// Everything that is chosen, from there, as it was then; whether it goes, and whether that is the same once more.
    Moves { from: Vec2, was: Mark, goes: bool, twice: bool, other: bool, press: usize },
    /// A side or a corner of the box round it (-1 to 1).
    Sizes { at: Vec2, off: Vec2, was: Mark, f: Frame },
    Turns { from: f32, was: Mark, f: Frame },
    /// A box round whatever is to be chosen, and what was before.
    Box { from: Vec2, to: Vec2, had: Vec<usize> },
    /// The whole picture.
    Pans { from: [f32; 2], was: Vec2 },
    /// One of the list, from that height; where it would go: before which one, and into which group.
    Row { from: f32, goes: bool, to: Option<(usize, u16)> },
}

#[derive(Default)]
pub struct Maker {
    pub mark: Mark,
    /// The letters and both colours of whoever it is for.
    short: String,
    two: [C; 2],
    /// What is chosen, from below, and into which group somebody has gone.
    pub sel: Vec<usize>,
    into: u16,
    past: Vec<(Mark, Vec<usize>)>,
    next: Vec<(Mark, Vec<usize>)>,
    hand: Vec<Piece>,
    tab: u8,
    kind: u8,
    swaps: bool,
    edge: bool,
    hold: Option<Hold>,
    /// Shift, control and alt.
    pub keys: [bool; 3],
    /// What was last changed, and since when (s): the same thing again at once is one change.
    what: u8,
    since: f32,
    /// What was last pressed and how long ago: twice is something else.
    last: (usize, f32),
    /// How near it is looked at, and where its middle is then (parts of the box).
    zoom: f32,
    off: Vec2,
    /// Where it lies (pixels) and all there is round it; the list, each row of it (a piece, or a group and its uppermost one);
    /// and the lines it has just been lined up with.
    pub field: [f32; 4],
    all: [f32; 4],
    list: [f32; 4],
    pub rows: Vec<([f32; 4], usize, u16)>,
    top: usize,
    fits: usize,
    guides: [Option<f32>; 2],
    rough: (u64, Vec<(u16, u16, u16, C)>),
    /// It is for an end zone: long and narrow.
    band: bool,
    /// Which one is called something else now.
    names: Option<(usize, u16)>,
    /// Something on it has been changed since it was last kept.
    new: bool,
}
/// How much narrower than it is long an end zone is.
const BAND: f32 = 10.0 / 53.33;
/// How many squares it is made of while something on it moves.
const ROUGH: usize = 300;
/// How far back one can go.
const PAST: usize = 120;
/// So near is on it (pixels): a corner to take, a line to be lined up with.
const TAKES: f32 = 9.0;
const SNAPS: f32 = 6.0;

const OWN: [(&str, Ink); 6] = [("PRIMARY", Ink::First), ("SECONDARY", Ink::Second), ("LIGHT", Ink::Light), ("DARK", Ink::Dark), ("SHADE", Ink::Deep), ("TINT", Ink::Bright)];
const STEPS: [(&str, &str, &str); 6] = [("X", "<", ">"), ("Y", "^", "V"), ("SCALE", "-", "+"), ("WIDTH", "-", "+"), ("HEIGHT", "-", "+"), ("ROTATION", "<", ">")];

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
            self.past.push((self.mark.clone(), self.sel.clone()));
            if self.past.len() > PAST {
                self.past.remove(0);
            }
        }
        self.next.clear();
        (self.what, self.since, self.new) = (what, 0.0, true);
    }
    /// The one that is chosen, if it is only one.
    fn one(&self) -> Option<&Piece> {
        if let [i] = self.sel[..] { self.mark.pieces.get(i) } else { None }
    }
    /// What can be changed of what is chosen.
    fn free(&self) -> Vec<usize> {
        self.sel.iter().copied().filter(|i| self.mark.pieces.get(*i).is_some_and(|q| !q.lock)).collect()
    }
    fn adds(&mut self, p: Piece) {
        self.sel = self.mark.takes_in(vec![p], Vec2::ZERO, None);
        self.into = 0;
    }
    /// From the window to where it lies on the mark.
    fn at(&self, m: [f32; 2]) -> Vec2 {
        let f = self.field;
        Vec2::new((m[0] - f[0]) / f[2].max(1.0), (m[1] - f[1]) / f[3].max(1.0)) * 2.0 - 1.0
    }
    /// So many pixels, on the mark.
    fn wide(&self, px: f32) -> f32 {
        px / self.field[2].max(1.0) * 2.0
    }
    pub fn over(&self, m: [f32; 2]) -> bool {
        within(self.all, m)
    }
    /// The uppermost that is to be seen there and can be moved; `under`: the one below what is chosen, if there is one.
    fn finds(&self, q: Vec2, under: bool, scale: f32) -> Option<usize> {
        let m = &self.mark;
        let base = m.lowest();
        let on = |near: f32| (0..m.pieces.len()).rev().filter(move |i| {
            let x = &m.pieces[*i];
            !x.hide && !x.lock && x.touches(q, near) && (!x.inside || base.is_none_or(|b| b.touches(q, near) || b.hit(q)))
        });
        // (Right on it first; then whatever is as good as there.)
        let all: Vec<usize> = on(0.0).collect();
        let all = if all.is_empty() { on(self.wide(4.0 * scale)).collect() } else { all };
        if under && let Some(k) = all.iter().position(|i| self.sel.contains(i)) {
            return all.get(k + 1).or(all.first()).copied();
        }
        all.first().copied()
    }
    /// Everybody who is chosen along with this one: its group, unless somebody has gone into that.
    fn with(&self, i: usize) -> Vec<usize> {
        let g = self.mark.pieces[i].group;
        // (Nobody who stays where they are or isn't to be seen.)
        if g == 0 || g == self.into { vec![i] } else { self.mark.members(g).into_iter().filter(|k| { let q = &self.mark.pieces[*k]; *k == i || !q.lock && !q.hide }).collect() }
    }
    fn frame(&self) -> Option<Frame> {
        compose::frame(&self.mark, &self.sel).filter(|_| !self.sel.is_empty())
    }
    /// What the mouse would take hold of on the box round what is chosen: a side or a corner of it, or (none) what turns it.
    fn handle(&self, q: Vec2, scale: f32) -> Option<Option<Vec2>> {
        let f = self.frame()?;
        if self.free().is_empty() {
            return None;
        }
        let near = self.wide(TAKES * scale);
        let knob = self.knob(&f, scale);
        if q.distance(knob) < near * 1.2 {
            return Some(None);
        }
        let all = (0..9).filter(|k| *k != 4).map(|k| Vec2::new((k % 3) as f32 - 1.0, (k / 3) as f32 - 1.0));
        // (Corners before sides.)
        let hit = all.clone().filter(|u| u.x * u.y != 0.0).chain(all.clone().filter(|u| u.x * u.y == 0.0)).find(|u| q.distance(f.place(*u)) < near);
        if let Some(u) = hit {
            return Some(Some(u));
        }
        // (A little way outside a corner it turns.)
        let out = all.filter(|u| u.x * u.y != 0.0).any(|u| q.distance(f.place(u)) < near * 2.8);
        (out && !f.holds(q)).then_some(None)
    }
    fn knob(&self, f: &Frame, scale: f32) -> Vec2 {
        f.place(Vec2::new(0.0, -1.0)) + compose::spun(Vec2::new(0.0, -self.wide(26.0 * scale)), f.turn)
    }
    fn back(&mut self) {
        let n = self.mark.pieces.len();
        self.sel.retain(|k| *k < n);
        if !self.mark.groups.iter().any(|g| g.id == self.into) {
            self.into = 0;
        }
    }
}

fn within(f: [f32; 4], m: [f32; 2]) -> bool {
    f[2] > 0.0 && (f[0]..f[0] + f[2]).contains(&m[0]) && (f[1]..f[1] + f[3]).contains(&m[1])
}

/// The part of a line that lies in a box (x, y, wide, high).
fn kept_in(a: [f32; 2], b: [f32; 2], r: [f32; 4]) -> Option<([f32; 2], [f32; 2])> {
    let (mut u, mut v) = (0.0f32, 1.0f32);
    let d = [b[0] - a[0], b[1] - a[1]];
    for k in 0..2 {
        let (lo, hi) = (r[k], r[k] + r[k + 2]);
        if d[k].abs() < 1e-6 {
            if !(lo..=hi).contains(&a[k]) {
                return None;
            }
            continue;
        }
        let (s, t) = ((lo - a[k]) / d[k], (hi - a[k]) / d[k]);
        (u, v) = (u.max(s.min(t)), v.min(s.max(t)));
    }
    (u < v).then(|| ([a[0] + d[0] * u, a[1] + d[1] * u], [a[0] + d[0] * v, a[1] + d[1] * v]))
}

impl Office {
    /// Somebody begins: with the logo the club has if it was made here, else with its crest.
    pub(super) fn makes(&mut self, c: u8) {
        let Some(l) = &self.l else { return };
        if let Some(ch) = Self::airs_it(l, c) {
            let mut mark = ch.mark.clone();
            mark.tidies(&[]);
            self.maker = Maker { mark, since: 9.0, zoom: 1.0, hand: std::mem::take(&mut self.maker.hand), short: ch.short.clone(), two: ch.colors, ..Default::default() };
            return;
        }
        if let Some(club) = c.checked_sub(ZONES) {
            // (An end zone: with what is drawn there, or its name to begin with.)
            let old = match l.ground(club).zone.says {
                Says::Design(n) if n.ends_with(".svg") => brand::folder().and_then(|f| std::fs::read_to_string(f.join(n)).ok()).and_then(|t| Mark::reads(&t)),
                _ => None,
            };
            let word = || Piece { size: [0.10; 2], line: 0.03, line_ink: Ink::Deep, ..Piece::new(What::Word(0, CLUBS[club as usize].name.to_uppercase()), Ink::Light) };
            let mut mark = old.unwrap_or_else(|| Mark { pieces: vec![word()], halo: false, groups: Vec::new() });
            mark.tidies(&[]);
            self.maker = Maker { mark, since: 9.0, zoom: 1.0, band: true, hand: std::mem::take(&mut self.maker.hand), short: CLUBS[club as usize].short.clone(), two: super::about::two(l, club), ..Default::default() };
            return;
        }
        let sign = super::about::sign_of(l, c);
        let old = match &sign {
            Sign::Picture(n) if n.ends_with(".svg") => brand::folder().and_then(|f| std::fs::read_to_string(f.join(n)).ok()).and_then(|t| Mark::reads(&t)),
            _ => None,
        };
        let k = match sign {
            Sign::Crest(k) => k,
            _ => l.club(c).came.as_ref().map_or(super::about::shape(c), |x| x.crest),
        };
        let mut mark = old.unwrap_or_else(|| Mark { halo: true, ..marks::crest(&CLUBS[c as usize].short, k) });
        mark.tidies(&[]);
        self.maker = Maker { mark, since: 9.0, zoom: 1.0, hand: std::mem::take(&mut self.maker.hand), short: CLUBS[c as usize].short.clone(), two: super::about::two(l, c), ..Default::default() };
    }

    /// The channel whose logo it is, if it isn't a club's.
    fn airs_it(l: &League, c: u8) -> Option<&margins::league::channels::Channel> {
        l.channels.get(c.checked_sub(super::channels::MAKES)? as usize)
    }
    fn inks_of(l: &League, c: u8) -> Inks {
        if let Some(ch) = Self::airs_it(l, c) {
            return ch.inks();
        }
        let c = c.checked_sub(ZONES).unwrap_or(c);
        brand::inks(c as usize, super::about::two(l, c))
    }

    pub(super) fn maker(&mut self, p: &mut P, l: &League, c: u8) {
        let inks = Self::inks_of(l, c);
        let (x, w) = (EDGE, p.w - 2.0 * EDGE);
        let (y, h) = (TOP, p.h - 72.0 - TOP);
        let lw = 300.0;
        let side = (h - 118.0).min(w * 0.42);
        let cx = x + lw + 24.0;
        self.maker.back();
        self.lies(p, &inks, cx, y, side);
        self.layers(p, &inks, x, y, lw, h);
        // What there is to do with what is chosen, and with all of it.
        let it = &self.maker;
        let (some, many) = (!it.sel.is_empty(), it.sel.len() > 1);
        let together = it.sel.iter().any(|i| it.mark.pieces[*i].group != 0);
        let by = y + side + 12.0;
        let rows: [Vec<(String, Make, bool)>; 2] = [
            vec![("UNDO".into(), Make::Undo, !it.past.is_empty()), ("REDO".into(), Make::Redo, !it.next.is_empty()), ("DUPLICATE".into(), Make::Copy, some), ("GROUP".into(), Make::Group, many), ("UNGROUP".into(), Make::Loose, together), ("DELETE".into(), Make::Gone, some)],
            vec![(if self.sure == Some(Do::Make(Make::Afresh)) { "CONFIRM" } else { "RESET" }.into(), Make::Afresh, true), (format!("BORDER: {}", if it.mark.halo { "ON" } else { "OFF" }), Make::Halo, true), ("ZOOM OUT".into(), Make::Near(-1), it.zoom > 1.0), ("ZOOM IN".into(), Make::Near(1), true)],
        ];
        for (j, row) in rows.into_iter().enumerate() {
            let n = row.len() as f32;
            // (As wide as its word asks for.)
            let long: Vec<f32> = row.iter().map(|r| p.wide(Face::Bold, 11.5, &r.0)).collect();
            let air = (if j == 0 { side - 8.0 * (n - 1.0) } else { side * 0.72 - 8.0 * n } - long.iter().sum::<f32>()) / n;
            let mut next = cx;
            for (i, (word, d, some)) in row.into_iter().enumerate() {
                let b = long[i] + air;
                let (bx, by, bh) = (next, by + j as f32 * 44.0, if j == 0 { 36.0 } else { 54.0 });
                let lit = p.place(Do::Make(d), bx, by, b, bh);
                p.rect(bx, by, b, bh, if lit { LIT } else { ROW }, 1.0);
                next += b + 8.0;
                let size = (11.5 * (b - 6.0) / long[i]).min(11.5);
                p.center(Face::Bold, size, &word, bx + b * 0.5, by + bh * 0.5, if lit { INK } else if some { BONE } else { LINE });
            }
        }
        p.button(Do::Make(Make::Done), "SAVE", cx + side * 0.72, by + 44.0, side * 0.28, 54.0, true);
        // And with what is chosen.
        let rx = cx + side + 28.0;
        let rw = x + w - rx;
        let list = ["SHAPES", "TEXT", "COLORS", "ARRANGE"].iter().enumerate().map(|(i, t)| (*t, Do::Make(Make::Tab(i as u8)))).collect::<Vec<_>>();
        p.tabs(&list, self.maker.tab as usize, rx, y, 40.0, 14.0);
        p.rule(rx, y + 40.0, rw);
        let (ty, th) = (y + 58.0, h - 58.0);
        match self.maker.tab {
            0 => self.shapes_of_it(p, rx, ty, rw, th),
            1 => self.letters_of_it(p, rx, ty, rw),
            2 => self.colors_of_it(p, &inks, rx, ty, rw, th),
            _ => self.place_of_it(p, rx, ty, rw),
        }
    }

    /// The mark itself, and how small it can be.
    fn lies(&mut self, p: &mut P, inks: &Inks, x: f32, y: f32, side: f32) {
        let z = p.k;
        let small = 92.0;
        let box_ = [x, y, side, side];
        self.maker.zoom = self.maker.zoom.max(1.0);
        let zoom = self.maker.zoom;
        // (Its middle never leaves the picture, and as a whole it lies in the middle.)
        let most = (zoom - 1.0) * 0.5;
        self.maker.off = self.maker.off.clamp(Vec2::splat(-most), Vec2::splat(most));
        let (bx, by, bs) = { let s = side * zoom; (x + (side - s) * 0.5 + self.maker.off.x * side, y + (side - s) * 0.5 + self.maker.off.y * side, s) };
        p.rect(x, y, side, side, PANEL, 1.0);
        let first = p.out.len();
        // (Squares to measure by.)
        for i in 1..12 {
            let at = bs * i as f32 / 12.0;
            p.rect(bx + at, y, 1.0 / z, side, ROW, 0.9);
            p.rect(x, by + at, side, 1.0 / z, ROW, 0.9);
        }
        let pad = bs * 0.05;
        let (fx, fy, fs) = (bx + pad, by + pad, bs - 2.0 * pad);
        // (A mark keeps clear of the edges of its box, and with a rim a little more.)
        let (mx, my, ms) = { let s = fs * 0.90 * if self.maker.mark.halo { 0.90 } else { 1.0 }; (fx + (fs - s) * 0.5, fy + (fs - s) * 0.5, s) };
        // (An end zone is as long as the box is wide, and much narrower.)
        let band = [mx, my + ms * (0.5 - BAND * 0.5), ms, ms * BAND];
        if self.maker.band {
            let (a, b) = ([band[0].max(x), band[1].max(y)], [(band[0] + band[2]).min(x + side), (band[1] + band[3]).min(y + side)]);
            p.rect(a[0], a[1], (b[0] - a[0]).max(0.0), (b[1] - a[1]).max(0.0), kit::not_ours(self.maker.two[0]), 1.0);
        }
        let by = self.aside;
        self.maker.field = [mx * z + by, my * z, ms * z, ms * z];
        self.maker.all = [x * z + by, y * z, side * z, side * z];
        let key = stamp(&self.maker.mark, inks);
        let drawn = || self.maker.mark.drawn(inks);
        let moving = self.maker.hold.as_ref().is_some_and(|h| matches!(h, Hold::Moves { goes: true, .. } | Hold::Sizes { .. } | Hold::Turns { .. }));
        if moving || self.maker.since < 0.22 {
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
        }
        kit::clip(p.out, first, [x * z, y * z, (x + side) * z, (y + side) * z]);
        if self.maker.band {
            let (top, end) = (band[1].clamp(y, y + side), (band[1] + band[3]).clamp(y, y + side));
            p.rect(x, y, side, top - y, PANEL, 0.78);
            p.rect(x, end, side, y + side - end, PANEL, 0.78);
            if band[1] > y + 30.0 {
                p.t(Face::Mono, 11.0, "ONLY WHAT IS INSIDE THIS STRIP SHOWS IN THE END ZONE", x + 14.0, top - 16.0, DIM);
            }
        }
        if !moving && !self.maker.band && self.maker.since >= 0.22 {
            // (On the club's colours, and on dark and light, as small as on a score board.)
            for (i, ground) in [self.maker.two[0], self.maker.two[1], INK].into_iter().enumerate() {
                let (sx, sy) = (x + side - (3 - i) as f32 * (small * 0.62 + 6.0) - 4.0, y + side - small * 0.62 - 10.0);
                p.rect(sx, sy, small * 0.62, small * 0.62, ground, 1.0);
                kit::drawn(p.out, key, (sx + small * 0.31) * z, (sy + small * 0.31) * z, small * 0.54 * z, |n| drawn().flat(n));
            }
        }
        let at = |q: Vec2| [mx + (q.x + 1.0) * 0.5 * ms, my + (q.y + 1.0) * 0.5 * ms];
        let seg = |p: &mut P, a: Vec2, b: Vec2, w: f32, c: C, show: f32| if let Some((a, b)) = kept_in(at(a), at(b), box_) { p.line(a, b, w, c, show) };
        let round = |p: &mut P, q: &Piece, w: f32, c: C, show: f32| q.ways().iter().for_each(|r| (0..r.len()).for_each(|i| seg(p, r[i], r[(i + 1) % r.len()], w, c, show)));
        for (k, on) in self.maker.guides.into_iter().enumerate() {
            if let Some(v) = on.filter(|_| moving) {
                let (a, b) = if k == 0 { (Vec2::new(v, -9.0), Vec2::new(v, 9.0)) } else { (Vec2::new(-9.0, v), Vec2::new(9.0, v)) };
                seg(p, a, b, 1.6, LIT, 0.9);
            }
        }
        // What the mouse is over, before anybody presses.
        let over = self.mouse.filter(|m| self.maker.over(*m) && self.maker.hold.is_none() && !self.mixer.over()).map(|m| self.maker.at(m));
        if let Some(q) = over && self.maker.handle(q, self.scale).is_none() && let Some(i) = self.maker.finds(q, self.maker.keys[1], self.scale) {
            for k in self.maker.with(i) {
                round(p, &self.maker.mark.pieces[k], 2.0, LIT, 0.55);
            }
        }
        // (And the one whose row it is over.)
        if let Some(r) = self.mouse.filter(|_| self.maker.hold.is_none()).and_then(|m| self.maker.rows.iter().find(|r| within(r.0, m))) {
            let all = if r.2 == 0 { vec![r.1] } else { self.maker.mark.members(r.2) };
            all.into_iter().filter_map(|k| self.maker.mark.pieces.get(k)).for_each(|q| round(p, q, 2.0, LIT, 0.55));
        }
        if let Some(f) = self.maker.frame() {
            // (Its own lines, so that it can be told from others with the same box.)
            for i in &self.maker.sel {
                let q = &self.maker.mark.pieces[*i];
                let show = if self.maker.sel.len() > 1 { 0.45 } else { 1.0 };
                round(p, q, 3.4, INK, 0.6 * show);
                round(p, q, 1.8, LIT, show);
            }
            let u = [[-1.0, -1.0], [1.0, -1.0], [1.0, 1.0], [-1.0, 1.0]].map(|u| f.place(Vec2::from(u)));
            for i in 0..4 {
                seg(p, u[i], u[(i + 1) % 4], 3.0, INK, 0.7);
                seg(p, u[i], u[(i + 1) % 4], 1.4, BONE, 1.0);
            }
            if !self.maker.free().is_empty() {
                let knob = self.maker.knob(&f, self.scale);
                seg(p, u[0].lerp(u[1], 0.5), knob, 1.4, BONE, 1.0);
                let dot = |p: &mut P, q: Vec2, s: f32| {
                    let q = at(q);
                    if within(box_, q) {
                        p.rect(q[0] - s - 2.0, q[1] - s - 2.0, 2.0 * s + 4.0, 2.0 * s + 4.0, INK, 1.0);
                        p.rect(q[0] - s, q[1] - s, 2.0 * s, 2.0 * s, LIT, 1.0);
                    }
                };
                for i in 0..4 {
                    dot(p, u[i], 5.0);
                    dot(p, u[i].lerp(u[(i + 1) % 4], 0.5), 4.0);
                }
                dot(p, knob, 5.0);
            }
        }
        if let Some(Hold::Box { from, to, .. }) = &self.maker.hold {
            let (a, b) = (at(from.min(*to)), at(from.max(*to)));
            let (a, b) = ([a[0].max(x), a[1].max(y)], [b[0].min(x + side), b[1].min(y + side)]);
            p.rect(a[0], a[1], (b[0] - a[0]).max(0.0), (b[1] - a[1]).max(0.0), LIT, 0.10);
            p.frame(a[0], a[1], (b[0] - a[0]).max(1.0), (b[1] - a[1]).max(1.0), 1.4, LIT);
        }
        if self.maker.into != 0 && let Some(g) = self.maker.mark.groups.iter().find(|g| g.id == self.maker.into) {
            p.rect(x, y, side, 26.0, INK, 0.8);
            p.t(Face::Mono, 11.0, &format!("EDITING INSIDE {}. CLICK OUTSIDE IT TO LEAVE.", g.name), x + 12.0, y + 13.0, BONE);
        }
        p.frame(x, y, side, side, 1.4, LINE);
    }

    /// What is on it, the uppermost first.
    fn layers(&mut self, p: &mut P, inks: &Inks, x: f32, y: f32, w: f32, h: f32) {
        let m = &self.maker.mark;
        p.head("LAYERS", x, y + 8.0, w);
        p.right(Face::Mono, 11.0, &format!("{}", m.pieces.len()), x + w, y + 8.0, DIM);
        let foot = 2.0 * 44.0;
        let (y0, room) = (y + 30.0, h - 30.0 - foot - 10.0);
        // Row by row: a group, and what is in it unless it is folded.
        let mut all: Vec<(usize, u16)> = Vec::new();
        let mut last = 0;
        for i in (0..m.pieces.len()).rev() {
            let g = m.pieces[i].group;
            if g != 0 && g != last {
                all.push((i, g));
            }
            if g == 0 || !m.groups.iter().any(|k| k.id == g && k.shut) {
                all.push((i, 0));
            }
            last = g;
        }
        let one = 40.0;
        let fits = ((room / one) as usize).max(1);
        self.maker.fits = all.len().saturating_sub(fits);
        self.maker.top = self.maker.top.min(self.maker.fits);
        let (top, z) = (self.maker.top, p.k);
        let by = self.aside;
        self.maker.list = [x * z + by, y0 * z, w * z, room * z];
        let (mouse, sel) = (self.mouse, self.maker.sel.clone());
        let mark = self.maker.mark.clone();
        let mut rows = Vec::new();
        let typing = self.typing.as_ref().filter(|t| t.0 == NAME).and(self.maker.names);
        for (j, (i, g)) in all.iter().copied().enumerate().skip(top).take(fits) {
            let (ry, rh) = (y0 + (j - top) as f32 * one, one - 3.0);
            let own = if g == 0 { sel.contains(&i) } else { mark.members(g).iter().all(|k| sel.contains(k)) };
            let group = mark.groups.iter().find(|k| k.id == g);
            let k = mark.groups.iter().position(|k| k.id == g).unwrap_or(0) as u8;
            let q = &mark.pieces[i];
            let ids = mark.members(g);
            let (hide, lock) = if g == 0 { (q.hide, q.lock) } else { (ids.iter().all(|k| mark.pieces[*k].hide), ids.iter().all(|k| mark.pieces[*k].lock)) };
            let b = [x * z + by, ry * z, w * z, rh * z];
            rows.push((b, i, g));
            let lit = p.place(Do::Make(if g == 0 { Make::Pick(i as u8) } else { Make::Whole(k) }), x, ry, w - 68.0, rh);
            p.rect(x, ry, w, rh, if own { LIT } else { ROW }, if own { 1.0 } else if lit { 1.0 } else { 0.55 });
            if lit && !own {
                p.frame(x, ry, w, rh, 1.6, LIT);
            }
            let ink = if own { INK } else if hide { DIM } else { BONE };
            let mut at = x + 6.0 + if g == 0 && q.group != 0 { 18.0 } else { 0.0 };
            let s = rh - 10.0;
            if g != 0 {
                let over = p.place(Do::Make(Make::Fold(k)), at, ry, 24.0, rh);
                p.center(Face::Big, 16.0, if group.is_some_and(|g| g.shut) { "+" } else { "-" }, at + 12.0, ry + rh * 0.5, if over && !own { LIT } else { ink });
                at += 26.0;
            } else {
                let c = if q.hollow { q.line_ink } else { q.ink }.of(inks);
                p.rect(at, ry + 5.0, s, s, kit::not_ours(c), 1.0);
                // (As the shape it is, in whatever can be seen on that.)
                if let What::Shape(k) = q.what {
                    thumb(p, k, (at + s * 0.5) * z, (ry + 5.0 + s * 0.5) * z, (s - 6.0) * z, on(c));
                } else {
                    p.center(Face::Big, s * 0.5, "A", at + s * 0.5, ry + 5.0 + s * 0.5, on(c));
                }
                at += s + 10.0;
            }
            let room = x + w - 72.0 - at;
            if typing == Some((i, g)) {
                let now = self.typing.as_ref().map_or(String::new(), |t| t.1.clone());
                p.rect(at - 4.0, ry + 3.0, room, rh - 6.0, INK, 1.0);
                let long = p.fit(Face::Bold, 12.0, &now, at + 2.0, ry + rh * 0.5, room - 14.0, LIT);
                if (self.clock * 2.0) as u32 % 2 == 0 {
                    p.rect(at + 4.0 + long, ry + 8.0, 2.0, rh - 16.0, LIT, 1.0);
                }
            } else {
                p.fit(Face::Bold, 12.0, &group.map_or_else(|| q.name(), |g| g.name.clone()), at, ry + rh * 0.5, room, ink);
            }
            // Whether it is to be seen, and whether it stays as it is.
            for (e, (d, is)) in [(if g == 0 { Make::Eye(i as u8) } else { Make::Eyes(k) }, hide), (if g == 0 { Make::Lock(i as u8) } else { Make::Locks(k) }, lock)].into_iter().enumerate() {
                let bx = x + w - 66.0 + e as f32 * 33.0;
                let over = p.place(Do::Make(d), bx, ry, 31.0, rh);
                if over {
                    p.frame(bx, ry + 2.0, 31.0, rh - 4.0, 1.4, if own { INK } else { LIT });
                }
                let c = if own { INK } else if e == 0 && hide || e == 1 && !lock { LINE } else { BONE };
                if e == 0 { eye(p, bx + 15.5, ry + rh * 0.5, is, c) } else { padlock(p, bx + 15.5, ry + rh * 0.5, is, c) }
            }
        }
        // Where it would go if it were let go of now.
        if let Some(Hold::Row { goes: true, to: Some((to, g)), .. }) = &self.maker.hold {
            let j = all.iter().position(|a| a.1 == 0 && a.0 + 1 == *to || a.1 != 0 && a.0 + 1 == *to && *g == 0).map_or(if *to == 0 { all.len() } else { 0 }, |j| if *g != 0 && all[j].1 != 0 { j + 1 } else { j });
            let ly = (y0 + (j as f32 - top as f32) * one - 2.5).clamp(y0 - 3.0, y0 + room);
            let inset = if *g != 0 { 24.0 } else { 0.0 };
            p.rect(x + inset, ly, w - inset, 3.0, LIT, 1.0);
        }
        if self.maker.fits > 0 {
            self.more_(p, all.len(), top, fits, x + w + 4.0, y0, room);
        }
        if all.is_empty() {
            p.para(Face::Mono, 12.0, "No layers yet. Pick a shape on the right to add one.", x, y0 + 12.0, w, 3, DIM);
        }
        let _ = mouse;
        self.maker.rows = rows;
        let b = (w - 8.0) * 0.5;
        for (i, (word, d)) in [("BRING TO FRONT", Make::Order(true, true)), ("BRING FORWARD", Make::Order(true, false)), ("SEND TO BACK", Make::Order(false, true)), ("SEND BACKWARD", Make::Order(false, false))].into_iter().enumerate() {
            let (bx, by) = (x + (i % 2) as f32 * (b + 8.0), y + h - foot + (i / 2) as f32 * 44.0);
            let lit = p.place(Do::Make(d), bx, by, b, 36.0);
            p.rect(bx, by, b, 36.0, if lit { LIT } else { ROW }, 1.0);
            p.center(Face::Bold, 11.0, word, bx + b * 0.5, by + 18.0, if lit { INK } else if sel.is_empty() { LINE } else { BONE });
        }
    }

    fn shapes_of_it(&mut self, p: &mut P, x: f32, y: f32, w: f32, h: f32) {
        let m = &self.maker;
        let list: Vec<(&str, Do)> = ["SHIELDS", "BASIC", "ICONS", "PATTERNS"].iter().enumerate().map(|(i, k)| (*k, Do::Make(Make::Kind(i as u8)))).collect();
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
        let word = if m.swaps { "CLICKING A SHAPE: REPLACES THE SELECTED LAYER" } else { "CLICKING A SHAPE: ADDS A NEW LAYER" };
        p.button(Do::Make(Make::Swaps), word, x, y + h - 46.0, w, 40.0, false);
    }

    fn letters_of_it(&mut self, p: &mut P, x: f32, y: f32, w: f32) {
        let now = self.word_of_it();
        let own = self.maker.one().and_then(|q| match &q.what { What::Word(s, _) => Some(*s), _ => None });
        p.head(if own.is_some() { "SELECTED TEXT" } else { "NEW TEXT" }, x, y + 8.0, w);
        self.field(p, WORD, &now, x, y + 30.0, w, 50.0);
        p.head("FONT", x, y + 110.0, w);
        let z = p.k;
        for s in 0..LETTERS {
            let (by, h) = (y + 132.0 + s as f32 * 92.0, 84.0);
            let lit = p.place(Do::Make(Make::Cut(s as u8)), x, by, w, h);
            p.rect(x, by, w, h, if lit { LIT } else { ROW }, if lit { 1.0 } else { 0.55 });
            if own == Some(s as u8) {
                p.frame(x, by, w, h, 2.4, LIT);
            }
            p.t(Face::Mono, 10.0, marks::lettering(s), x + 20.0, by + h * 0.5, if lit { INK } else { DIM });
            // (As large as it has room for.)
            let (high, room) = (44.0 * z, (w - 130.0) * z);
            let word = if now.is_empty() { "ABC".into() } else { now.clone() };
            let key = { use std::hash::{Hash, Hasher}; let mut q = std::hash::DefaultHasher::new(); ("word", &word, s).hash(&mut q); q.finish() };
            // (It may be made smaller than it is shown: only what it is given says how large.)
            kit::drawn_in(p.out, key, (x + 100.0) * z + room * 0.5, (by + h * 0.5) * z, room, if lit { INK } else { BONE }, |n| {
                let k = n as f32 / room;
                let ways: Vec<Vec<Vec2>> = marks::lines(&word, s, high * k, n as f32, Vec2::splat(n as f32 * 0.5)).into_iter().map(|q| q.0).collect();
                vec![(BONE, margins::canvas::Canvas::new(n, n).inside(&ways).bytes(n))]
            });
        }
        let word = if own.is_some() { "Click a font to change the selected text. Double-click text on the logo to edit it." } else { "Click a font to add this text as a new layer." };
        p.para(Face::Mono, 11.0, word, x, y + 132.0 + LETTERS as f32 * 92.0 + 14.0, w, 3, DIM);
    }

    fn colors_of_it(&mut self, p: &mut P, inks: &Inks, x: f32, y: f32, w: f32, h: f32) {
        let Some(q) = self.maker.sel.last().and_then(|i| self.maker.mark.pieces.get(*i)).cloned() else {
            p.para(Face::Mono, 12.0, "Select a layer to change its colors.", x, y + 20.0, w, 2, DIM);
            return;
        };
        let edge = self.maker.edge;
        let half = (w - 10.0) * 0.5;
        for (i, (word, ink)) in [("FILL", q.ink), ("OUTLINE", q.line_ink)].into_iter().enumerate() {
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
        stepper(p, &format!("OUTLINE WIDTH {:.0}", q.line * 100.0), [Make::Thick(-1), Make::Thick(1)], ["-", "+"], x, ty, half);
        p.button(Do::Make(Make::Hollow), if q.hollow { "FILL: OFF" } else { "FILL: ON" }, x + half + 10.0, ty, half, 42.0, !q.hollow);
        p.head("TEAM COLORS", x, ty + 72.0, w);
        let own = if edge { q.line_ink } else { q.ink };
        let b = (w - 50.0) / 6.0;
        for (i, (word, ink)) in OWN.into_iter().enumerate() {
            let (bx, by) = (x + i as f32 * (b + 10.0), ty + 92.0);
            let c = ink.of(inks);
            let lit = p.place(Do::Make(Make::Ink(i as u8)), bx, by, b, 54.0);
            p.rect(bx, by, b, 54.0, kit::not_ours(c), 1.0);
            let size = (10.0 * (b - 8.0) / p.wide(Face::Mono, 10.0, word)).min(10.0);
            p.center(Face::Mono, size, word, bx + b * 0.5, by + 27.0, on(c));
            p.frame(bx, by, b, 54.0, if own == ink { 4.0 } else { 1.4 }, if own == ink || lit { LIT } else { LINE });
        }
        let iy = ty + 180.0;
        p.head("ALL COLORS", x, iy, w);
        self.inks(p, own.of(inks), x, iy + 20.0, w, (h - (iy - y) - 24.0).min(360.0));
    }

    fn place_of_it(&mut self, p: &mut P, x: f32, y: f32, w: f32) {
        let Some(f) = self.maker.frame() else {
            p.para(Face::Mono, 12.0, "Select a layer to move, resize, rotate or align it.", x, y + 20.0, w, 2, DIM);
            self.keys_of_it(p, x, y + 70.0, w);
            return;
        };
        let q = self.maker.one().cloned();
        let half = (w - 10.0) * 0.5;
        let mid = f.place(Vec2::ZERO);
        let size = (f.hi - f.lo) * 50.0;
        let now = [mid.x * 100.0, mid.y * 100.0, (size.x * size.y).sqrt(), size.x, size.y, f.turn];
        for (i, (word, a, b)) in STEPS.into_iter().enumerate() {
            stepper(p, &format!("{word} {:.0}", now[i]), [Make::Step(i as u8, -1), Make::Step(i as u8, 1)], [a, b], x + (i % 2) as f32 * (half + 10.0), y + (i / 2) as f32 * 50.0, half);
        }
        let ty = y + 3.0 * 50.0 + 20.0;
        let units = self.maker.mark.units(&self.maker.sel).len();
        let many = units > 1;
        p.head(if many { "ALIGN TO EACH OTHER" } else { "ALIGN TO THE LOGO" }, x, ty, w);
        let third = (w - 16.0) / 3.0;
        let mut list: Vec<(String, Make, bool)> = ["LEFT", "CENTER", "RIGHT", "TOP", "MIDDLE", "BOTTOM"].iter().enumerate().map(|(i, t)| (t.to_string(), Make::Align(i as u8), false)).collect();
        list.extend([("FLIP HORIZONTAL".into(), Make::Flip(false), false), ("FLIP VERTICAL".into(), Make::Flip(true), false)]);
        if units > 2 {
            list.extend([("SPACE EVENLY ACROSS".into(), Make::Spread(false), false), ("SPACE EVENLY DOWN".into(), Make::Spread(true), false)]);
        }
        if let Some(q) = &q {
            list.extend([(format!("MIRROR COPY: {}", if q.twin { "ON" } else { "OFF" }), Make::Twin, q.twin), (format!("CLIP TO BOTTOM LAYER: {}", if q.inside { "ON" } else { "OFF" }), Make::Inside, q.inside)]);
        }
        for (i, (word, d, is)) in list.into_iter().enumerate() {
            let (bx, by, bw) = if i < 6 { (x + (i % 3) as f32 * (third + 8.0), ty + 20.0 + (i / 3) as f32 * 42.0, third) } else { (x + (i % 2) as f32 * (half + 10.0), ty + 112.0 + ((i - 6) / 2) as f32 * 42.0, half) };
            let lit = p.place(Do::Make(d), bx, by, bw, 36.0);
            p.rect(bx, by, bw, 36.0, if lit { LIT } else if is { BONE } else { ROW }, 1.0);
            let size = (12.0 * (bw - 12.0) / p.wide(Face::Bold, 12.0, &word)).min(12.0);
            p.center(Face::Bold, size, &word, bx + bw * 0.5, by + 18.0, if lit || is { INK } else { BONE });
        }
        self.keys_of_it(p, x, ty + 210.0, w);
    }

    /// Which key and which way with the mouse does what.
    fn keys_of_it(&self, p: &mut P, x: f32, y: f32, w: f32) {
        p.head("SHORTCUTS", x, y, w);
        let list = [
            ("SHIFT + CLICK", "select more than one"), ("DRAG ON EMPTY SPACE", "select with a box"), ("DOUBLE-CLICK", "edit text, or go into a group"), ("CTRL + CLICK", "select the layer underneath"),
            ("SHIFT + RESIZE", "keep the proportions"), ("ALT + RESIZE", "resize from the center"), ("ALT + DRAG", "drag a copy"), ("ARROW KEYS", "move a little, with SHIFT more"),
            ("CTRL + G", "group, with SHIFT ungroup"), ("CTRL + C, X, V, D", "copy, cut, paste, duplicate"), ("CTRL + Z, Y", "undo, redo"), ("CTRL + [ ]", "send backward, bring forward"), ("WHEEL", "zoom, drag with the right button to pan"),
        ];
        let room = p.h - 72.0 - y - 16.0;
        let one = (room / list.len() as f32).min(21.0);
        for (i, (k, t)) in list.iter().enumerate().filter(|_| one > 12.0) {
            let at = y + 24.0 + i as f32 * one;
            p.t(Face::Bold, 10.5, k, x, at, BONE);
            p.fit(Face::Mono, 10.5, t, x + 200.0, at, w - 200.0, DIM);
        }
    }

    /// The word that is chosen, or the club's letters for a new one.
    pub(super) fn word_of_it(&self) -> String {
        match self.maker.one().map(|q| &q.what) {
            Some(What::Word(_, t)) => t.clone(),
            _ => self.maker.short.clone(),
        }
    }
    pub(super) fn words_it(&mut self, t: String) {
        if t.is_empty() {
            return;
        }
        let it = &mut self.maker;
        it.changes(0);
        match it.sel[..] {
            [i] if matches!(it.mark.pieces[i].what, What::Word(..)) => if let What::Word(_, old) = &mut it.mark.pieces[i].what { *old = t },
            _ => it.adds(letters(0, t)),
        }
    }
    /// What a layer is called.
    pub(super) fn name_of_it(&self) -> String {
        let Some((i, g)) = self.maker.names else { return String::new() };
        let m = &self.maker.mark;
        m.groups.iter().find(|k| k.id == g).map_or_else(|| m.pieces.get(i).map_or(String::new(), |q| q.name().replace('"', "")), |g| g.name.clone())
    }
    pub(super) fn names_it(&mut self, t: String) {
        let Some((i, g)) = self.maker.names.take() else { return };
        if t.is_empty() {
            return;
        }
        self.maker.changes(0);
        let m = &mut self.maker.mark;
        if let Some(k) = m.groups.iter_mut().find(|k| k.id == g) { k.name = t } else if let Some(q) = m.pieces.get_mut(i) { q.name = t }
    }

    // ---- With the mouse ----
    /// What it would do there, if that isn't just to press something.
    pub fn hand(&self) -> Option<Hand> {
        let m = self.mouse.filter(|_| matches!(self.at, Page::Maker(_)))?;
        let way = |f: &Frame, u: Vec2| {
            let d = compose::spun(u, f.turn);
            // (By eighths of a turn.)
            Hand::Icon(match ((d.y.atan2(d.x) / std::f32::consts::FRAC_PI_4).round() as i32).rem_euclid(4) { 0 => CursorIcon::EwResize, 1 => CursorIcon::NwseResize, 2 => CursorIcon::NsResize, _ => CursorIcon::NeswResize })
        };
        let it = &self.maker;
        match &it.hold {
            Some(Hold::Moves { .. }) => return Some(Hand::Icon(CursorIcon::Move)),
            Some(Hold::Sizes { at, f, .. }) => return Some(way(f, *at)),
            Some(Hold::Turns { .. }) => return Some(Hand::Turns),
            Some(Hold::Pans { .. }) => return Some(Hand::Icon(CursorIcon::Grabbing)),
            Some(Hold::Box { .. }) => return Some(Hand::Icon(CursorIcon::Crosshair)),
            Some(Hold::Row { goes: true, .. }) => return Some(Hand::Icon(CursorIcon::Grabbing)),
            _ => {}
        }
        if !it.over(m) || self.mixer.over() || self.small_over(m) {
            return None;
        }
        let q = it.at(m);
        match it.handle(q, self.scale) {
            Some(Some(u)) => it.frame().map(|f| way(&f, u)),
            Some(None) => Some(Hand::Turns),
            None if it.finds(q, it.keys[1], self.scale).is_some() => Some(Hand::Icon(CursorIcon::Move)),
            None => Some(Hand::Icon(CursorIcon::Default)),
        }
    }

    /// It takes hold of something there.
    pub(super) fn takes(&mut self, m: [f32; 2]) -> bool {
        if !matches!(self.at, Page::Maker(_)) || self.mixer.over() || self.small_over(m) {
            return false;
        }
        if within(self.maker.list, m) {
            return self.takes_row(m);
        }
        if !self.maker.over(m) {
            return false;
        }
        // (Whoever still writes is done with that.)
        if let Some((k, t)) = self.typing.take() {
            self.named(k, t.trim().to_string());
        }
        let scale = self.scale;
        let clock = self.clock;
        let it = &mut self.maker;
        let q = it.at(m);
        let [shift, ctrl, _] = it.keys;
        if !shift && !ctrl && let Some(h) = it.handle(q, scale) && let Some(f) = it.frame() {
            it.changes(0);
            let was = it.mark.clone();
            it.hold = Some(match h {
                Some(u) => Hold::Sizes { at: u, off: f.own(q) - f.own(f.place(u)), was, f },
                None => { let d = q - f.place(Vec2::ZERO); Hold::Turns { from: d.y.atan2(d.x), was, f } }
            });
            return true;
        }
        let Some(i) = it.finds(q, ctrl, scale) else {
            // Nothing is there: a box for whatever will be in it.
            if !shift {
                it.sel.clear();
                it.into = 0;
            }
            it.hold = Some(Hold::Box { from: q, to: q, had: it.sel.clone() });
            it.last = (usize::MAX, clock);
            return true;
        };
        // (Twice at the same place: into a group, or on with a word.)
        let twice = it.last.0 == i && clock - it.last.1 < 0.42 && !shift && !ctrl;
        it.last = (i, clock);
        if it.into != 0 && it.mark.pieces[i].group != it.into {
            it.into = 0;
        }
        if twice {
            let g = it.mark.pieces[i].group;
            if g != 0 && it.into != g {
                (it.into, it.sel) = (g, vec![i]);
            } else if matches!(it.mark.pieces[i].what, What::Word(..)) {
                (it.sel, it.tab) = (vec![i], 1);
                self.typing = Some((WORD, self.word_of_it()));
                return true;
            }
        }
        let with = it.with(i);
        if shift {
            // (Once more: not that one.)
            if with.iter().all(|k| it.sel.contains(k)) { it.sel.retain(|k| !with.contains(k)) } else { it.sel.extend(with) }
            it.sel.sort_unstable();
            it.sel.dedup();
        } else if !with.iter().all(|k| it.sel.contains(k)) || ctrl {
            it.sel = with;
        }
        if it.sel.contains(&i) {
            let piece = &it.mark.pieces[i];
            // (On the other side it goes the other way.)
            let other = piece.twin && !Piece { twin: false, ..piece.clone() }.touches(q, it.wide(4.0 * scale));
            it.hold = Some(Hold::Moves { from: q, was: it.mark.clone(), goes: false, twice: false, other, press: i });
        }
        true
    }

    /// A layer in the list.
    fn takes_row(&mut self, m: [f32; 2]) -> bool {
        let Some((b, i, g)) = self.maker.rows.iter().find(|r| within(r.0, m)).copied() else { return false };
        // (What can be pressed on it is pressed.)
        if !matches!(self.under(Some(m)), Some(Do::Make(Make::Pick(_) | Make::Whole(_)))) || self.maker.names.is_some() && self.typing.is_some() {
            return false;
        }
        let _ = b;
        let it = &mut self.maker;
        let [shift, ctrl, _] = it.keys;
        let id = if g == 0 { i } else { 1000 + g as usize };
        let twice = it.last.0 == id && self.clock - it.last.1 < 0.42;
        it.last = (id, self.clock);
        let own = if g == 0 { vec![i] } else { it.mark.members(g) };
        if twice && !shift && !ctrl {
            it.names = Some((i, g));
            self.typing = Some((NAME, self.name_of_it()));
            return true;
        }
        let all = own.iter().all(|k| it.sel.contains(k));
        if ctrl {
            if all { it.sel.retain(|k| !own.contains(k)) } else { it.sel.extend(&own) }
        } else if shift && !it.sel.is_empty() {
            let (lo, hi) = (it.sel[0].min(own[0]), it.sel[it.sel.len() - 1].max(own[own.len() - 1]));
            it.sel = (lo..=hi).collect();
        } else if !all || it.sel.len() == own.len() {
            it.sel = own;
        }
        it.sel.sort_unstable();
        it.sel.dedup();
        it.into = if g == 0 { it.mark.pieces[i].group } else { 0 };
        it.hold = Some(Hold::Row { from: m[1], goes: false, to: None });
        true
    }

    /// And it goes along.
    pub(super) fn along(&mut self, m: [f32; 2]) -> bool {
        let scale = self.scale;
        let it = &mut self.maker;
        let Some(mut h) = it.hold.take() else { return false };
        let q = it.at(m);
        let [shift, ctrl, alt] = it.keys;
        it.guides = [None; 2];
        match &mut h {
            Hold::Moves { from, was, goes, twice, other, .. } => {
                let d = q - *from;
                // (A hand that only presses shakes a little.)
                if !*goes && d.length() < it.wide(4.0 * scale) {
                    it.hold = Some(h);
                    return true;
                }
                if !*goes {
                    *goes = true;
                    it.mark = was.clone();
                    it.changes(0);
                }
                if alt && !*twice {
                    *twice = true;
                    it.mark = was.clone();
                    it.sel = it.mark.doubles(&it.sel.clone(), Vec2::ZERO);
                    *was = it.mark.clone();
                }
                it.mark = was.clone();
                it.since = 0.0;
                let free = it.free();
                let mut d = if *other { Vec2::new(-d.x, d.y) } else { d };
                if shift {
                    d = if d.x.abs() > d.y.abs() { Vec2::new(d.x, 0.0) } else { Vec2::new(0.0, d.y) };
                }
                // (Lined up with the middle and with the others, unless somebody would rather not.)
                if !ctrl && let Some(b) = compose::bounds(&it.mark, &free) {
                    let near = it.wide(SNAPS * scale);
                    let base = it.mark.lowest().map(|q| q as *const Piece);
                    let _ = base;
                    for k in 0..2 {
                        if shift && d[k] == 0.0 {
                            continue;
                        }
                        let own = [b[0][k] + d[k], (b[0][k] + b[1][k]) * 0.5 + d[k], b[1][k] + d[k]];
                        let others = it.mark.pieces.iter().enumerate().filter(|(i, q)| !free.contains(i) && !q.hide).map(|(_, q)| compose::reach(q)).flat_map(|r| [r[0][k], (r[0][k] + r[1][k]) * 0.5, r[1][k]]);
                        let mut best: Option<(f32, f32)> = None;
                        for to in std::iter::once(0.0).chain(others) {
                            for o in own {
                                if (to - o).abs() < best.map_or(near, |b| b.0.abs() - 1e-5) {
                                    best = Some((to - o, to));
                                }
                            }
                        }
                        if let Some((by, at)) = best {
                            d[k] += by;
                            it.guides[k] = Some(at);
                        }
                    }
                }
                it.mark.moves(&free, d);
            }
            Hold::Sizes { at, off, was, f } => {
                it.mark = was.clone();
                it.since = 0.0;
                let hold = if alt { Vec2::ZERO } else { -*at };
                let mid = (f.lo + f.hi) * 0.5;
                let half = ((f.hi - f.lo) * 0.5).max(Vec2::splat(1e-4));
                let about = mid + half * hold;
                let (had, now) = (mid + half * *at - about, f.own(q) - *off - about);
                let mut by = Vec2::new(if at.x == 0.0 { 1.0 } else { now.x / had.x }, if at.y == 0.0 { 1.0 } else { now.y / had.y });
                let corner = at.x != 0.0 && at.y != 0.0;
                if corner && (shift || f.even) {
                    by = Vec2::splat(now.dot(had) / had.length_squared().max(1e-9));
                } else if shift {
                    by = Vec2::splat(if at.x != 0.0 { by.x } else { by.y });
                }
                let free = it.free();
                it.mark.scales(&free, f, hold, by.max(Vec2::splat(0.004)));
            }
            Hold::Turns { from, was, f } => {
                it.mark = was.clone();
                it.since = 0.0;
                let mid = f.place(Vec2::ZERO);
                let d = q - mid;
                let mut by = (d.y.atan2(d.x) - *from).to_degrees();
                // (Every 15 degrees it stays a little, and with shift altogether.)
                let to = f.turn + by;
                let near = (to / 15.0).round() * 15.0;
                if shift || (to - near).abs() < 2.0 && !ctrl {
                    by = near - f.turn;
                }
                let free = it.free();
                it.mark.turns(&free, mid, by);
            }
            Hold::Box { from, to, had } => {
                *to = q;
                let (lo, hi) = (from.min(q), from.max(q));
                let m = &it.mark;
                let hit = |i: usize| {
                    let x = &m.pieces[i];
                    let r = compose::reach(x);
                    !x.hide && !x.lock && r[0].cmple(hi).all() && r[1].cmpge(lo).all() && (x.ways().iter().any(|w| (0..w.len()).any(|k| crosses(w[k], w[(k + 1) % w.len()], lo, hi))) || x.touches(lo, 0.0))
                };
                let mut sel = had.clone();
                if (hi - lo).length() > it.wide(4.0 * scale) {
                    (0..m.pieces.len()).filter(|i| hit(*i)).for_each(|i| sel.extend(it.with(i)));
                }
                sel.sort_unstable();
                sel.dedup();
                it.sel = sel;
            }
            Hold::Pans { from, was } => {
                let s = it.all[2].max(1.0);
                it.off = *was + Vec2::new(m[0] - from[0], m[1] - from[1]) / s;
            }
            Hold::Row { from, goes, to } => {
                *goes |= (m[1] - *from).abs() > 7.0 * scale;
                if *goes {
                    *to = it.drops(m);
                }
            }
        }
        it.hold = Some(h);
        true
    }
    pub(super) fn puts_down(&mut self) {
        let it = &mut self.maker;
        let Some(h) = it.hold.take() else { return };
        it.guides = [None; 2];
        match h {
            Hold::Moves { goes: false, press, .. } => {
                // (Only pressed: of several that were chosen this one is left.)
                if !it.keys[0] && it.sel.len() > 1 {
                    it.sel = it.with(press);
                }
            }
            Hold::Moves { .. } | Hold::Sizes { .. } | Hold::Turns { .. } => {
                // (Nothing was done with it: nothing to go back to.)
                if it.past.last().is_some_and(|m| m.0 == it.mark) {
                    it.past.pop();
                }
                it.since = 0.3;
            }
            Hold::Row { goes: true, to: Some((to, g)), .. } => {
                let sel = it.sel.clone();
                it.changes(0);
                it.sel = it.mark.goes(&sel, to, g);
                it.since = 0.3;
                if it.past.last().is_some_and(|m| m.0 == it.mark) {
                    it.past.pop();
                }
            }
            _ => {}
        }
    }
    /// The other button: on with the picture, to look at another part of it.
    pub fn pans(&mut self, m: Option<[f32; 2]>) -> bool {
        let Some(m) = m.filter(|m| matches!(self.at, Page::Maker(_)) && self.maker.over(*m) && !self.mixer.over() && self.maker.hold.is_none()) else { return false };
        self.maker.hold = Some(Hold::Pans { from: m, was: self.maker.off });
        true
    }
    /// The wheel over it: nearer and further away, about where the mouse is; or through the list.
    pub(super) fn swells(&mut self, by: i32) -> bool {
        let Some(m) = self.mouse.filter(|_| matches!(self.at, Page::Maker(_))) else { return false };
        let it = &mut self.maker;
        if within(it.list, m) {
            it.top = (it.top as i32 + by).clamp(0, it.fits as i32) as usize;
            return true;
        }
        if !it.over(m) {
            return false;
        }
        it.nears(1.18f32.powi(-by.signum()), Some(m));
        true
    }

    /// A key that means something only here.
    pub fn key_of_it(&mut self, k: winit::keyboard::KeyCode, ctrl: bool) -> bool {
        use winit::keyboard::KeyCode as K;
        if !matches!(self.at, Page::Maker(_)) || self.types() {
            return false;
        }
        let [shift, _, alt] = self.maker.keys;
        let far = if shift { 10 } else { 1 };
        let some = !self.maker.sel.is_empty();
        let d = match k {
            K::Delete | K::Backspace => Make::Gone,
            K::KeyZ if ctrl && shift => Make::Redo,
            K::KeyZ if ctrl => Make::Undo,
            K::KeyY if ctrl => Make::Redo,
            K::KeyD if ctrl => Make::Copy,
            K::KeyC if ctrl => Make::Takes,
            K::KeyX if ctrl => {
                self.making(Make::Takes);
                Make::Gone
            }
            K::KeyV if ctrl => Make::Puts,
            K::KeyA if ctrl => Make::All(!shift),
            K::KeyG if ctrl => if shift { Make::Loose } else { Make::Group },
            K::BracketRight if ctrl => Make::Order(true, shift),
            K::BracketLeft if ctrl => Make::Order(false, shift),
            K::Equal | K::NumpadAdd if ctrl => Make::Near(1),
            K::Minus | K::NumpadSubtract if ctrl => Make::Near(-1),
            K::Digit0 if ctrl => Make::Near(0),
            K::KeyS if ctrl => Make::Done,
            K::ArrowLeft if some => Make::Step(0, -far),
            K::ArrowRight if some => Make::Step(0, far),
            K::ArrowUp if some => Make::Step(1, -far),
            K::ArrowDown if some => Make::Step(1, far),
            // (Out of a group first, then nothing is chosen any longer, then it leaves.)
            K::Escape if some => Make::All(false),
            _ => return false,
        };
        let _ = alt;
        self.making(d);
        true
    }

    pub(super) fn making(&mut self, d: Make) {
        let Page::Maker(c) = self.at else { return };
        let word = self.word_of_it();
        // (Whoever still calls a layer something is done with that.)
        if self.typing.as_ref().is_some_and(|t| t.0 == NAME) && let Some((k, t)) = self.typing.take() {
            self.named(k, t.trim().to_string());
        }
        let it = &mut self.maker;
        it.back();
        let n = it.mark.pieces.len();
        let of = |k: u8, it: &Maker| it.mark.groups.get(k as usize).map(|g| g.id);
        match d {
            Make::Tab(k) => return it.tab = k % 4,
            Make::Kind(k) => return it.kind = k % 4,
            Make::Swaps => return it.swaps = !it.swaps,
            Make::Edge(e) => return it.edge = e,
            Make::Pick(k) => {
                it.sel = if (k as usize) < n { vec![k as usize] } else { Vec::new() };
                return it.into = it.one().map_or(0, |q| q.group);
            }
            Make::Whole(k) => {
                if let Some(g) = of(k, it) {
                    (it.sel, it.into) = (it.mark.members(g), 0);
                }
                return;
            }
            Make::All(all) => {
                if !all && it.into != 0 && it.sel.len() == 1 {
                    // (Back out of the group first.)
                    (it.sel, it.into) = (it.mark.members(it.into), 0);
                    return;
                }
                it.into = 0;
                return it.sel = if all { (0..n).filter(|i| !it.mark.pieces[*i].lock && !it.mark.pieces[*i].hide).collect() } else { Vec::new() };
            }
            Make::Near(by) => return if by == 0 { (it.zoom, it.off) = (1.0, Vec2::ZERO) } else { it.nears(1.35f32.powi(by as i32), None) },
            Make::Eye(k) | Make::Lock(k) => {
                if (k as usize) < n {
                    it.changes(0);
                    let q = &mut it.mark.pieces[k as usize];
                    if matches!(d, Make::Eye(_)) { q.hide = !q.hide } else { q.lock = !q.lock }
                }
                return;
            }
            Make::Eyes(k) | Make::Locks(k) => {
                if let Some(g) = of(k, it) {
                    it.changes(0);
                    let own = it.mark.members(g);
                    let eye = matches!(d, Make::Eyes(_));
                    let all = own.iter().all(|i| { let q = &it.mark.pieces[*i]; if eye { q.hide } else { q.lock } });
                    for i in own {
                        let q = &mut it.mark.pieces[i];
                        if eye { q.hide = !all } else { q.lock = !all }
                    }
                }
                return;
            }
            Make::Fold(k) => {
                if let Some(g) = it.mark.groups.get_mut(k as usize) {
                    g.shut = !g.shut;
                }
                return;
            }
            Make::Undo | Make::Redo => {
                let (from, to) = if d == Make::Undo { (&mut it.past, &mut it.next) } else { (&mut it.next, &mut it.past) };
                if let Some((m, sel)) = from.pop() {
                    to.push((std::mem::replace(&mut it.mark, m), std::mem::replace(&mut it.sel, sel)));
                    it.back();
                    (it.since, it.what, it.new) = (0.3, 0, true);
                }
                return;
            }
            Make::Afresh => {
                if self.asked(Do::Make(d)) {
                    let Some(l) = &self.l else { return };
                    if let Some(ch) = Self::airs_it(l, c) {
                        let mark = ch.came_as();
                        self.maker.changes(0);
                        (self.maker.mark, self.maker.sel, self.maker.into) = (mark, vec![0], 0);
                        return;
                    }
                    let k = l.club(c).came.as_ref().map_or(super::about::shape(c), |x| x.crest);
                    self.maker.changes(0);
                    self.maker.mark = Mark { halo: true, pieces: marks::crest(&CLUBS[c as usize].short, k).pieces.into_iter().take(1).collect(), groups: Vec::new() };
                    (self.maker.sel, self.maker.into) = (vec![0], 0);
                }
                return;
            }
            Make::Done => return self.keeps_it(c),
            Make::Shape(k) => {
                let what = What::Shape(k % SHAPES.len() as u8);
                let free = it.free();
                if it.swaps && !free.is_empty() {
                    it.changes(0);
                    free.into_iter().for_each(|i| it.mark.pieces[i].what = what.clone());
                } else if n >= MOST {
                    self.say(format!("A LOGO CAN HAVE {MOST} LAYERS AT MOST"));
                } else {
                    it.changes(0);
                    // (A plate goes below everything if there is none yet.)
                    let new = Piece::new(what, if n == 0 { Ink::First } else { Ink::Second });
                    let over = new.inside;
                    it.adds(if n == 0 || over { new } else { Piece { size: [0.5; 2], ..new } });
                }
                return;
            }
            Make::Cut(s) => {
                let words: Vec<usize> = it.free().into_iter().filter(|i| matches!(it.mark.pieces[*i].what, What::Word(..))).collect();
                if words.is_empty() && n >= MOST {
                    return self.say(format!("A LOGO CAN HAVE {MOST} LAYERS AT MOST"));
                }
                it.changes(0);
                if words.is_empty() {
                    it.adds(letters(s, word));
                }
                for i in words {
                    if let What::Word(old, _) = &mut it.mark.pieces[i].what { *old = s }
                }
                return;
            }
            Make::Halo => {
                it.changes(0);
                return it.mark.halo = !it.mark.halo;
            }
            Make::Puts => {
                if it.hand.is_empty() {
                    return;
                }
                if n >= MOST {
                    return self.say(format!("A LOGO CAN HAVE {MOST} LAYERS AT MOST"));
                }
                it.changes(0);
                // (Groups of another mark aren't known here: whatever went together does so again.)
                let hand = it.hand.clone();
                it.sel = it.mark.takes_in(hand, Vec2::splat(0.06), None);
                it.into = 0;
                return;
            }
            _ => {}
        }
        if it.sel.is_empty() {
            return;
        }
        if d == Make::Takes {
            return it.hand = it.sel.iter().map(|i| it.mark.pieces[*i].clone()).collect();
        }
        let free = it.free();
        if free.is_empty() {
            return self.say("THIS LAYER IS LOCKED");
        }
        it.changes(match d { Make::Step(k, _) => 1 + k, Make::Thick(_) => 9, _ => 0 });
        let edge = it.edge;
        let Some(f) = compose::frame(&it.mark, &free) else { return };
        let mid = f.place(Vec2::ZERO);
        // (Those who aren't all the same become so.)
        let lead = it.mark.pieces[free[free.len() - 1]].clone();
        let each = |m: &mut Mark, g: &dyn Fn(&mut Piece)| free.iter().for_each(|i| g(&mut m.pieces[*i]));
        match d {
            Make::Ink(k) => {
                let ink = OWN[k as usize % 6].1;
                each(&mut it.mark, &|p| if edge { p.line_ink = ink } else { p.ink = ink });
            }
            Make::Thick(by) => each(&mut it.mark, &|p| p.line = ((p.line * 100.0).round() + by as f32).clamp(0.0, 40.0) / 100.0),
            Make::Hollow => each(&mut it.mark, &|p| {
                p.hollow = !lead.hollow;
                if p.hollow && p.line == 0.0 {
                    p.line = 0.06;
                }
            }),
            Make::Twin => each(&mut it.mark, &|p| p.twin = !lead.twin),
            Make::Inside => each(&mut it.mark, &|p| p.inside = !lead.inside),
            Make::Step(k, by) => {
                let by = by as f32;
                let s = 1.03f32.powf(by);
                match k {
                    0 => it.mark.moves(&free, Vec2::new(by * 0.01, 0.0)),
                    1 => it.mark.moves(&free, Vec2::new(0.0, by * 0.01)),
                    2 => it.mark.scales(&free, &f, Vec2::ZERO, Vec2::splat(s)),
                    3 => it.mark.scales(&free, &f, Vec2::ZERO, Vec2::new(s, 1.0)),
                    4 => it.mark.scales(&free, &f, Vec2::ZERO, Vec2::new(1.0, s)),
                    _ => it.mark.turns(&free, mid, by * 5.0),
                }
            }
            Make::Flip(down) => it.mark.mirrors(&free, down),
            Make::Align(k) => it.mark.aligns(&free, k),
            Make::Spread(down) => it.mark.spreads(&free, down),
            Make::Order(up, far) => it.sel = it.mark.orders(&free, up, far),
            Make::Group => (it.sel, it.into) = (it.mark.grouped(&free), 0),
            Make::Loose => (it.sel, it.into) = (it.mark.loose(&free), 0),
            Make::Copy if n < MOST => it.sel = it.mark.doubles(&free, Vec2::splat(0.06)),
            Make::Gone => {
                it.mark.without(&free);
                it.sel.clear();
            }
            _ => {}
        }
        if it.past.last().is_some_and(|m| m.0 == it.mark) {
            it.past.pop();
        }
    }

    /// The colour of what is chosen is this one.
    pub(super) fn dyes_it(&mut self, c: C) {
        let it = &mut self.maker;
        it.back();
        let (edge, free) = (it.edge, it.free());
        if !free.is_empty() {
            it.changes(20 + edge as u8);
        }
        for i in free {
            let p = &mut it.mark.pieces[i];
            if edge { p.line_ink = Ink::Own(c) } else { p.ink = Ink::Own(c) }
        }
    }
    pub(super) fn dyed_it(&self, c: u8) -> C {
        let (Some(l), Some(p)) = (&self.l, self.maker.sel.last().and_then(|i| self.maker.mark.pieces.get(*i))) else { return LIT };
        if self.maker.edge { p.line_ink } else { p.ink }.of(&Self::inks_of(l, c))
    }

    /// It is kept as a file, and is this club's logo.
    fn keeps_it(&mut self, c: u8) {
        let Some(l) = &mut self.l else { return };
        if self.maker.mark.pieces.iter().all(|q| q.hide) {
            return self.say("THE LOGO IS EMPTY: ADD A SHAPE FIRST");
        }
        if (super::channels::MAKES..ZONES).contains(&c) {
            let Some(ch) = l.channels.get_mut((c - super::channels::MAKES) as usize) else { return };
            (ch.mark, self.maker.new) = (self.maker.mark.clone(), false);
            let name = ch.name.clone();
            self.touched();
            self.save();
            self.back();
            return self.say(format!("LOGO SAVED FOR {name}"));
        }
        let svg = self.maker.mark.svg(&Self::inks_of(l, c));
        if let Some(club) = c.checked_sub(ZONES) {
            return match brand::makes_for(FILED, &CLUBS[club as usize].short, &svg) {
                Ok(n) => {
                    self.maker.new = false;
                    self.drawn_there(club, n);
                    self.back();
                    self.say("DESIGN SAVED FOR THE END ZONES");
                }
                Err(e) => self.say(e),
            };
        }
        match brand::makes(&CLUBS[c as usize].short, &svg) {
            Ok(n) => {
                l.clubs[c as usize].brand.sign = Sign::Picture(n);
                self.maker.new = false;
                self.branded();
                self.pictures = brand::pictures();
                self.back();
                self.say(format!("LOGO SAVED FOR THE {}", super::pages::name(c)));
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

impl Maker {
    /// So much nearer, with what is there staying there.
    fn nears(&mut self, by: f32, m: Option<[f32; 2]>) {
        let s = self.all[2].max(1.0);
        let was = self.zoom.max(1.0);
        self.zoom = (was * by).clamp(1.0, 8.0);
        if (self.zoom - 1.0).abs() < 0.02 {
            self.zoom = 1.0;
        }
        let at = m.map_or(Vec2::ZERO, |m| Vec2::new((m[0] - self.all[0]) / s - 0.5, (m[1] - self.all[1]) / s - 0.5));
        self.off = at - (at - self.off) * (self.zoom / was);
    }
    /// Where a layer goes that is let go of there: before which one (from below), and into which group.
    fn drops(&self, m: [f32; 2]) -> Option<(usize, u16)> {
        let (b, i, g) = *self.rows.iter().min_by(|a, b| { let far = |r: &[f32; 4]| (m[1] - (r[1] + r[3] * 0.5)).abs(); far(&a.0).total_cmp(&far(&b.0)) })?;
        let upper = m[1] < b[1] + b[3] * 0.5;
        if g != 0 {
            let shut = self.mark.groups.iter().any(|k| k.id == g && k.shut);
            return Some(if upper { (i + 1, 0) } else if shut { (self.mark.members(g).first().copied().unwrap_or(0), 0) } else { (i + 1, g) });
        }
        let own = self.mark.pieces.get(i)?.group;
        // (Well below the last one it is below everything.)
        if i == 0 && m[1] > b[1] + b[3] * 1.2 {
            return Some((0, 0));
        }
        Some((if upper { i + 1 } else { i }, own))
    }
}

/// Whether a line goes through a box.
fn crosses(a: Vec2, b: Vec2, lo: Vec2, hi: Vec2) -> bool {
    kept_in(a.into(), b.into(), [lo.x, lo.y, hi.x - lo.x, hi.y - lo.y]).is_some()
}

/// An eye, open or with a line through it; and a lock.
fn eye(p: &mut P, x: f32, y: f32, shut: bool, c: C) {
    let q = [[-9.0, 0.0], [-4.5, -4.5], [4.5, -4.5], [9.0, 0.0], [4.5, 4.5], [-4.5, 4.5]].map(|v| [x + v[0], y + v[1]]);
    (0..6).for_each(|i| p.line(q[i], q[(i + 1) % 6], 1.6, c, 1.0));
    p.rect(x - 2.0, y - 2.0, 4.0, 4.0, c, 1.0);
    if shut {
        p.line([x - 8.0, y + 7.0], [x + 8.0, y - 7.0], 2.0, c, 1.0);
    }
}
fn padlock(p: &mut P, x: f32, y: f32, shut: bool, c: C) {
    p.rect(x - 6.0, y - 1.0, 12.0, 9.0, c, 1.0);
    let up = if shut { 0.0 } else { -2.5 };
    p.line([x - 4.0, y - 1.0], [x - 4.0, y - 7.0 + up], 1.8, c, 1.0);
    p.line([x - 4.0, y - 7.0 + up], [x + 4.0, y - 7.0 + up], 1.8, c, 1.0);
    p.line([x + 4.0, y - 7.0 + up], [x + 4.0, y - if shut { 1.0 } else { 6.0 }], 1.8, c, 1.0);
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
