//! A club's uniform: what its units are painted in and what its pilots wear, for all of them at once. On the left the
//! colours, on the right a pilot and their unit in them, before the club's own colour and its sign.

use super::pages::{P, name, worth};
use super::person::INKS;
use super::{Do, Office};
use crate::kit::{BONE, C, DIM, Face, INK, LIME, LINE, ROW, on};
use crate::stand::{self, Bot, Man, Slot, key};
use glam::{Quat, Vec3};
use margins::crew::Suit;
use margins::decor::{self, PAIR};
use margins::forge::{FIGURES, PATTERNS, POISE};
use margins::league::League;
use margins::league::closet::WEARS;
use russet_render::inset::{Inset, Piece};
use russet_render::{Renderer, UiShape, View};

const EDGE: f32 = 56.0;
/// The colours of a unit, and of a suit.
const SLOT: [&str; 6] = ["BASE", "SECOND", "THIRD", "NUMBER", "OUTLINE", "SKELETON"];
const SUIT: [&str; 3] = ["BASE", "SECOND", "THIRD"];
/// How fine the paint is there (m), and which of a pilot's stances goes with [`POISE`].
const DOT: f32 = 0.0036;
const STANCE: usize = 4;
/// How high the bar with the keys is.
const FOOT: f32 = 56.0;

/// Marks the shape of the picture with the two of them, until it has a number.
pub const PAIR_: u32 = 999;

#[derive(Default)]
pub struct Wardrobe {
    back: Slot<[[u32; 2]; 2]>,
    bot: Slot<Bot>,
    man: Slot<Man>,
    club: Option<u8>,
    /// Which colour is chosen, whether it is about the pilots, and where the two are on the screen.
    pub slot: u8,
    pub pilots: bool,
    /// Which of its uniforms ([`WEARS`]).
    pub set: u8,
    pub box_: Option<[f32; 4]>,
    pub loads: Option<f32>,
    pub done: f32,
    /// How far they are turned round, and where that is going.
    turn: f32,
    goal: f32,
    pub drags: Option<f32>,
    clock: f32,
    /// The colour behind them.
    base: C,
}

impl Wardrobe {
    pub fn leaves(&mut self) {
        (self.club, self.loads, self.drags) = (None, None, None);
    }

    /// This club's uniform is to be seen, on its captain or whoever is its best.
    pub fn shows(&mut self, l: &League, club: u8) {
        if self.club != Some(club) {
            (self.club, self.loads, self.done) = (Some(club), Some(0.0), 0.0);
            (self.turn, self.goal, self.set) = (0.0, 0.0, 0);
        }
        let kit = l.wears(club, self.set);
        let (paint, suit) = (kit.paint, kit.suit());
        self.back.ask(key((club, paint.base)), move || decor::mark(club as usize, paint.base));
        let Some(q) = l.men(club).max_by_key(|q| (q.captain, worth(l, q), q.uid)) else { return };
        let (spec, number, look, temper) = (q.spec, q.number, q.look, q.temper);
        let worn = stand::steps(&q.worn);
        self.bot.ask(key((spec, number, paint, worn)), move || stand::bot_worn(spec, &paint, number, DOT, worn));
        self.man.ask(key((look, suit, temper, club)), move || stand::posed(&look, &Suit(suit.0), temper, club as usize, &[0], STANCE));
    }

    pub fn take(&mut self, r: &mut Renderer, all: bool) {
        self.back.take(r, all);
        self.bot.take(r, all);
        self.man.take(r, all);
    }

    pub fn step(&mut self, dt: f32) {
        self.clock += dt;
        self.turn += (self.goal - self.turn) * (1.0 - (-9.0 * dt).exp());
        let n = [self.back.there(), self.bot.there(), self.man.there()].iter().filter(|x| **x).count();
        if let Some(t) = &mut self.loads {
            let to = 0.06 + 0.94 * n as f32 / 3.0;
            self.done += (to - self.done) * (1.0 - (-16.0 * dt).exp());
            *t = if n == 3 { *t + dt } else { (*t + dt).min(super::bay::LEAST) };
            if n == 3 && *t > super::bay::LEAST + super::bay::GOES {
                self.loads = None;
            }
        }
    }

    pub fn turns(&mut self, by: f32) {
        self.goal += by;
    }
    pub fn dragged(&mut self, x: f32) {
        if let Some(was) = self.drags {
            self.turns((x - was) * 0.008);
            self.drags = Some(x);
        }
    }

    /// The two of them before the club's sign, as they are just now.
    pub fn picture(&self, size: [f32; 2]) -> Inset {
        let whole = Quat::IDENTITY;
        let wide = size[0] / size[1].max(1.0);
        // (As near as it gets with both still in it.)
        let fov = 21.6f32.max((2.0 * (0.176 / wide).atan()).to_degrees());
        let eye = Vec3::new(6.4, 0.96, 0.0);
        let half = (fov * 0.5).to_radians().tan();
        let mut pieces = Vec::new();
        if let Some((model, part)) = self.back.get() {
            // (The sign: cut off by the panel, as the pilot stands before the rest of it.)
            let far = eye.x - decor::MARK[1];
            let z = half * wide * far - 0.30 * decor::MARK[0];
            pieces.push(Piece { model, part: part[0], at: Vec3::new(decor::MARK[1], eye.y + 0.18, z), turn: whole, ..Default::default() });
            pieces.push(Piece { model, part: part[1], turn: whole, ..Default::default() });
        }
        let turn = Quat::from_rotation_y(self.turn);
        if let Some((m, b)) = self.bot.get() {
            let places = b.stands(&POISE, self.clock, PAIR[1], turn);
            pieces.extend(b.unit.pieces(m, &places));
        }
        if let Some((m, p)) = self.man.get() {
            pieces.extend(p.pieces(m, PAIR[0], self.turn, 0, self.clock));
        }
        let back = self.base;
        let mut i = stand::lit(size, View { eye, target: Vec3::new(0.0, eye.y - 0.17, 0.0), fov_y_deg: fov, near: 1.0, far: 40.0 }, back, pieces);
        i.ink_wide = 0.0030;
        i
    }
}

impl Office {
    /// All the colours there are, `cols` in a row, in a box this wide and high. `own`: the one that is chosen.
    #[allow(clippy::too_many_arguments)]
    pub(super) fn inks(&self, p: &mut P, own: C, x: f32, y: f32, w: f32, h: f32, cols: usize) {
        let gap = 8.0;
        let (cw, ch) = ((w + gap) / cols as f32 - gap, (h + gap) / INKS.len().div_ceil(cols) as f32 - gap);
        for (i, c) in INKS.iter().enumerate() {
            let (cx, cy) = (x + (i % cols) as f32 * (cw + gap), y + (i / cols) as f32 * (ch + gap));
            let lit = p.place(Do::Tint(i as u8), cx, cy, cw, ch);
            // (One of them is that of the pages themselves, which may have another one: this stays what it is.)
            p.rect(cx, cy, cw, ch, if *c == LIME { [c[0], c[1], c[2] + 1] } else { *c }, 1.0);
            if own == *c {
                p.rect(cx + cw * 0.5 - 6.0, cy + ch * 0.5 - 6.0, 12.0, 12.0, on(*c), 1.0);
            }
            if lit {
                p.frame(cx - 4.0, cy - 4.0, cw + 8.0, ch + 8.0, 3.0, LIME);
            }
        }
    }

    /// The page of a club's uniform.
    pub(super) fn uniform(&mut self, p: &mut P, l: &League, club: u8, keys: bool) {
        let set = self.wardrobe.set;
        let kit = l.wears(club, set);
        let (paint, suit) = (kit.paint, kit.suit());
        // The right half: their colour, and the two of them.
        let left = (p.w * 0.497).round();
        let (k, high) = (p.k, p.h - FOOT);
        p.rect(left, 0.0, p.w - left, p.h, paint.base, 1.0);
        let r = [(left * k).round(), 0.0, (p.w * k).round() - (left * k).round(), (high * k).round()];
        p.out.push(UiShape { picture: PAIR_, ..UiShape::panel(r[0], r[1], r[2], r[3], 0.0, [255; 4]) });
        (self.wardrobe.box_, self.wardrobe.base) = (Some(r), paint.base);
        // They turn round: an arrow to both sides.
        let (mx, my) = (left + (p.w - left) * 0.53, high - 38.0);
        for (i, by) in [-1i8, 1].into_iter().enumerate() {
            let to = by as f32;
            let lit = p.place(Do::Next(by), if i == 0 { mx - 150.0 } else { mx }, my - 32.0, 150.0, 64.0);
            let c = if lit { LIME } else { on(paint.base) };
            p.rect(if i == 0 { mx - 92.0 } else { mx }, my - 9.0, 92.0, 18.0, c, 1.0);
            for j in 0..32 {
                // (Its head, a line at a time.)
                let h = 30.0 * (1.0 - j as f32 / 32.0);
                p.rect(mx + to * (92.0 + j as f32) - if i == 0 { 1.0 } else { 0.0 }, my - h, 1.4, 2.0 * h, c, 1.0);
            }
        }
        // The left half: the colours.
        p.rect(0.0, 0.0, left, p.h, INK, 1.0);
        let (x, w) = (EDGE, left - 2.0 * EDGE);
        p.logo(club, x + 44.0, 74.0, 96.0);
        p.fit(Face::Big, 60.0, name(club), x + 112.0, 78.0, w - 112.0 - 140.0, BONE);
        // Which of its uniforms.
        let cw = (w + 8.0) / WEARS.len() as f32 - 8.0;
        for (i, word) in WEARS.iter().enumerate() {
            let (cx, own) = (x + i as f32 * (cw + 8.0), set as usize == i);
            let lit = p.place(Do::Side(i as u8), cx, 136.0, cw, 40.0);
            p.rect(cx, 136.0, cw, 40.0, if own { BONE } else if lit { LIME } else { ROW }, 1.0);
            p.rect(cx, 136.0, 10.0, 40.0, l.wears(club, i as u8).paint.base, 1.0);
            p.center(Face::Bold, 13.0, word, cx + cw * 0.5 + 5.0, 156.0, if own || lit { INK } else { BONE });
        }
        let pilots = self.wardrobe.pilots;
        let one = (w - 12.0) / 2.0;
        for (i, (word, d)) in [("AGON UNITS", Do::Who(true)), ("PILOTS", Do::Who(false))].into_iter().enumerate() {
            let own = pilots == (i == 1);
            let bx = x + i as f32 * (one + 12.0);
            let lit = p.place(d, bx, 186.0, one, 46.0);
            p.rect(bx, 186.0, one, 46.0, if own { LIME } else if lit { BONE } else { ROW }, 1.0);
            p.center(Face::Wide, 17.0, word, bx + one * 0.5, 209.0, if own || lit { INK } else { BONE });
        }
        let slots: Vec<(&str, C)> = if pilots { SUIT.iter().copied().zip(suit.0).collect() } else { SLOT.iter().copied().zip([paint.base, paint.second, paint.third, paint.number, paint.edge, paint.dark]).collect() };
        let own = (self.wardrobe.slot as usize).min(slots.len() - 1);
        let mut y = 256.0;
        let cw = (w + 12.0) / slots.len() as f32 - 12.0;
        for (i, (word, c)) in slots.iter().enumerate() {
            let cx = x + i as f32 * (cw + 12.0);
            let lit = p.place(Do::Slot(i as u8), cx, y, cw, 104.0);
            p.rect(cx, y, cw, 72.0, *c, 1.0);
            p.frame(cx, y, cw, 72.0, 1.4, LINE);
            p.fit(Face::Bold, 12.0, word, cx, y + 92.0, cw, if i == own { LIME } else if lit { BONE } else { DIM });
            if i == own || lit {
                p.frame(cx - 5.0, y - 5.0, cw + 10.0, 82.0, 3.0, if i == own { LIME } else { BONE });
            }
        }
        y += 138.0;
        // (All of it fits, however wide or low the window is.)
        let room = high - y - 24.0;
        let rows = PATTERNS.len().div_ceil(4) + FIGURES.len().div_ceil(4);
        let one = if pilots { 54.0 } else { ((room - 46.0 - 4.0 * 34.0) / rows as f32).clamp(30.0, 54.0) };
        let below = if pilots { 0.0 } else { 46.0 + rows as f32 * one };
        let ih = (room - below).min(4.0 * ((w + 8.0) / 12.0 - 8.0) * 0.82 + 24.0);
        self.inks(p, slots[own].1, x, y, w, ih, 12);
        y += ih + 26.0;
        if !pilots {
            y = self.options(p, 32, &PATTERNS, paint.pattern, x, y, w, 4, one) + 20.0;
            self.options(p, 33, &FIGURES, paint.figures, x, y, w, 4, one);
        }
        p.reset(Do::Reset, left - EDGE - 60.0, 44.0, 60.0, self.sure == Some(Do::Reset), if pilots { kit.suit.is_some() } else { paint != l.plain(club, set).paint });
        self.foot(p, keys, &[("MOUSE", "TURN THEM")]);
        if let Some(t) = self.wardrobe.loads {
            self.card(p, club, name(club), "UNIFORM", &["THE COLORS", "THE UNIT", "THE PILOT"], self.wardrobe.done, t);
        }
    }

    /// Something new about it.
    pub(super) fn wears(&mut self, club: u8, d: Do) -> super::Event {
        let slot = self.wardrobe.slot as usize;
        let pilots = self.wardrobe.pilots;
        match d {
            Do::Who(unit) => {
                (self.wardrobe.pilots, self.wardrobe.slot) = (!unit, 0);
                return super::Event::Tick;
            }
            Do::Side(k) => {
                self.wardrobe.set = k % WEARS.len() as u8;
                return super::Event::Tick;
            }
            Do::Slot(k) => {
                self.wardrobe.slot = k;
                return super::Event::Tick;
            }
            Do::Next(by) => {
                self.wardrobe.turns(by as f32 * std::f32::consts::FRAC_PI_4);
                return super::Event::Tick;
            }
            _ => {}
        }
        if d == Do::Reset && !self.asked(d) {
            return super::Event::Tick;
        }
        let Some(l) = &mut self.l else { return super::Event::Tick };
        let set = self.wardrobe.set;
        let mut kit = l.wears(club, set);
        match d {
            Do::Tint(k) => {
                let c = INKS[k as usize % INKS.len()];
                if pilots {
                    let mut s = kit.suit();
                    s.0[slot.min(2)] = c;
                    kit.suit = Some(s);
                } else {
                    let p = &mut kit.paint;
                    *[&mut p.base, &mut p.second, &mut p.third, &mut p.number, &mut p.edge, &mut p.dark][slot.min(5)] = c;
                }
            }
            Do::Part(32, k) => kit.paint.pattern = k as u8,
            Do::Part(33, k) => kit.paint.figures = k as u8,
            Do::Reset if pilots => kit.suit = None,
            Do::Reset => kit.paint = l.plain(club, set).paint,
            _ => return super::Event::Tick,
        }
        l.sews(club, set, kit);
        self.touched();
        super::Event::Tick
    }
}
