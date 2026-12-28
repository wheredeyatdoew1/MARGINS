//! A club's uniform: what its units are painted in and what its pilots wear, for all of them at once. Behind the page a
//! play goes on that was really played, with the club's own line-up in it; every change shows on them right away.

use super::pages::{P, color, name};
use super::person::INKS;
use super::{Do, Office};
use crate::kit::{BONE, C, DIM, Face, INK, LIME, LINE, PANEL, ROW};
use crate::stand::{self, Bot, Man, Slot, key};
use glam::{Quat, Vec3};
use margins::crew::{Look, Suit};
use margins::decor;
use margins::forge::{FIGURES, PATTERNS, Spec};
use margins::league::{Kit, League};
use margins::play::WIDE;
use margins::seven::{END, GOAL};
use margins::tape::{self, Tape};
use russet_render::inset::{Inset, Piece};
use russet_render::{Renderer, UiShape, View};
use std::path::Path;

const EDGE: f32 = 28.0;
/// The colours of a unit, and of a suit.
const SLOT: [&str; 6] = ["BASE", "SECOND", "THIRD", "NUMBER", "ITS EDGE", "DARK PARTS"];
const SUIT: [&str; 3] = ["BASE", "SECOND", "THIRD"];
/// How fine the paint is there (m), and how quickly the play goes by.
const DOT: f32 = 0.0065;
const PACE: f32 = 0.85;
/// How long it stands still before it begins again (s).
const HOLDS: f32 = 0.7;

/// Marks the shape of the picture with the pilots, until it has a number.
pub const PILOTS: u32 = 999;

/// Somebody in the play, as they are to be made.
#[derive(Clone, Copy, PartialEq, Debug)]
struct One {
    spec: Spec,
    number: u32,
    own: bool,
}

#[derive(Default)]
pub struct Wardrobe {
    turf: Slot<()>,
    ball: Slot<()>,
    shade: Slot<()>,
    bots: Vec<Slot<Bot>>,
    men: [Slot<Man>; 3],
    tapes: Option<Vec<Tape>>,
    /// Which play, whether the club has the ball in it, and who the others are.
    play: usize,
    has: bool,
    foe: u8,
    club: Option<u8>,
    t: f32,
    /// Which colour is chosen; whether it is about the pilots; and where those are on the screen, how many of them.
    pub slot: u8,
    pub pilots: bool,
    pub box_: Option<([f32; 4], usize)>,
    pub loads: Option<f32>,
    pub done: f32,
    /// How far the view is turned, where that is going, and what it looks at.
    turn: f32,
    goal: f32,
    eye: Vec3,
    pub drags: Option<f32>,
    clock: f32,
    dice: u32,
}

impl Wardrobe {
    pub fn leaves(&mut self) {
        (self.club, self.loads, self.drags) = (None, None, None);
    }

    /// Another play, drawn by lot, with others on the other side.
    pub fn another(&mut self, club: u8) {
        let n = self.tapes.as_ref().map_or(0, |t| t.len()).max(1);
        if self.dice == 0 {
            self.dice = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map_or(7, |d| d.subsec_nanos() | 1);
        }
        let mut of = |n: usize| {
            // (xorshift)
            self.dice ^= self.dice << 13;
            self.dice ^= self.dice >> 17;
            self.dice ^= self.dice << 5;
            self.dice as usize % n.max(1)
        };
        let play = (self.play + 1 + of(n.max(2) - 1)) % n;
        let (has, foe) = (of(10) < 7, ((club as usize + 1 + of(7)) % 8) as u8);
        (self.play, self.has, self.foe, self.t) = (play, has, foe, 0.0);
        self.eye = Vec3::ZERO;
    }

    fn tape(&self) -> Option<&Tape> {
        self.tapes.as_ref()?.get(self.play)
    }

    /// This club's uniform is to be seen.
    pub fn shows(&mut self, l: &League, club: u8, scenes: &Path) {
        if self.tapes.is_none() {
            self.tapes = Some(tape::load(scenes));
        }
        if self.club != Some(club) {
            (self.club, self.loads, self.done) = (Some(club), Some(0.0), 0.0);
            (self.turn, self.goal) = (0.0, 0.0);
            self.another(club);
        }
        let kits = [l.kit(Some(club)), l.kit(Some(self.foe))];
        self.ball.ask(1, || (decor::ball(), ()));
        self.shade.ask(1, || (decor::shade([0x1f, 0x57, 0x37]), ()));
        let ends = color(self.foe);
        self.turf.ask(key(ends), move || (decor::turf(-END, END, WIDE, ends, GOAL), ()));
        let Some(t) = self.tape() else { return };
        let list: Vec<One> = t.men.iter().map(|m| {
            let own = (m.team == 0) == self.has;
            let c = l.club(if own { club } else { self.foe });
            // (Between two seasons there may be fewer than the play needs.)
            let who = c.fifteen.get(m.place as usize).or(c.men.first()).map(|u| l.p(*u));
            One { spec: who.map_or(Spec::whole(m.place % 4, m.place % 8), |q| q.spec), number: who.map_or(m.place as u32 + 1, |q| q.number), own }
        }).collect();
        self.bots.resize_with(list.len(), Slot::default);
        for (s, o) in self.bots.iter_mut().zip(list) {
            let paint = kits[!o.own as usize].paint;
            s.ask(key((o.spec, o.number, paint)), move || stand::bot(o.spec, &paint, o.number, DOT));
        }
        // The pilots: whoever is first on the chart.
        let suit = kits[0].suit();
        let c = l.club(club);
        for (k, s) in self.men.iter_mut().enumerate() {
            let q = c.fifteen.get([0, 3, 7][k]).or(c.men.get(k)).map(|u| l.p(*u));
            let (look, temper) = q.map_or((Look::default(), 0), |q| (q.look, q.temper));
            if k == 0 || self.pilots || s.get().is_some() {
                s.ask(key((look, suit, temper, club)), move || stand::man(&look, &Suit(suit.0), temper, club as usize, &[crate::pilot::GOOD]));
            }
        }
    }

    pub fn take(&mut self, r: &mut Renderer, all: bool) {
        self.turf.take(r, all);
        self.ball.take(r, all);
        self.shade.take(r, all);
        self.bots.iter_mut().for_each(|b| { b.take(r, all); });
        self.men.iter_mut().for_each(|m| { m.take(r, all); });
    }

    /// How many there are of what the page needs, and how many that is.
    fn count(&self) -> (usize, usize) {
        let n = self.bots.iter().filter(|b| b.there()).count() + self.turf.there() as usize + self.ball.there() as usize + self.men[0].there() as usize;
        (n, self.bots.len() + 3)
    }
    pub fn step(&mut self, dt: f32) {
        self.clock += dt;
        if self.goal == 0.0 {
            // (Nobody has turned it yet: it goes round a little by itself.)
            self.turn = 0.35 * (self.clock * 0.13).sin();
        } else {
            self.turn += (self.goal - self.turn) * (1.0 - (-9.0 * dt).exp());
        }
        let (n, all) = self.count();
        if let Some(t) = &mut self.loads {
            let to = 0.06 + 0.94 * n as f32 / all as f32;
            self.done += (to - self.done) * (1.0 - (-16.0 * dt).exp());
            *t = if n == all { *t + dt } else { (*t + dt).min(super::bay::LEAST) };
            if n == all && *t > super::bay::LEAST + super::bay::GOES {
                self.loads = None;
            }
        }
        if self.loads.is_none_or(|t| t > super::bay::LEAST) {
            self.t += dt * PACE;
        }
        let Some(tape) = self.tape() else { return };
        if self.t > tape.long() + HOLDS {
            (self.t, self.eye) = (0.0, Vec3::ZERO);
        }
        let Some(tape) = self.tape() else { return };
        // Behind the ball, but slowly; at the start at once.
        let (b, _) = tape.ball(self.t);
        let to = Vec3::new(b.x, 0.9, b.z * 0.9);
        self.eye = if self.eye == Vec3::ZERO { to } else { self.eye + (to - self.eye) * (1.0 - (-3.2 * dt).exp()) };
    }

    pub fn turns(&mut self, by: f32) {
        self.goal = if self.goal == 0.0 { self.turn } else { self.goal } + by;
    }
    pub fn dragged(&mut self, x: f32) {
        if let Some(was) = self.drags {
            self.turns((x - was) * 0.006);
            self.drags = Some(x);
        }
    }

    /// The play, as it is just now.
    pub fn picture(&self, size: (f32, f32), left: f32) -> Option<Inset> {
        let tape = self.tape()?;
        let whole = [0, u32::MAX];
        let mut pieces: Vec<Piece> = self.turf.get().map(|(model, _)| Piece { model, part: whole, ..Default::default() }).into_iter().collect();
        let t = self.t.min(tape.long());
        for (k, b) in self.bots.iter().enumerate().take(tape.men.len()) {
            let Some((m, b)) = b.get() else { continue };
            let (bent, root) = tape.man(k, t, &b.unit);
            pieces.extend(b.unit.pieces(m, &b.unit.places(&bent, root, Quat::IDENTITY)));
            pieces.extend(self.shade.get().map(|(model, _)| Piece { model, part: whole, at: root + Vec3::Y * 0.012, scale: 0.95, ..Default::default() }));
        }
        if let Some((model, _)) = self.ball.get() {
            let (at, turn) = tape.ball(t);
            pieces.push(Piece { model, part: whole, at, turn, ..Default::default() });
        }
        // From behind whoever has the ball and to a side; from ahead of those who don't.
        let (far, fov, wide) = (11.5f32, 30.0f32, size.0 / size.1);
        let yaw = if self.has { 0.62f32 } else { 0.62 + std::f32::consts::PI } + self.turn;
        let dir = Vec3::new(-yaw.cos(), 0.0, yaw.sin());
        let mut v = View { eye: Vec3::ZERO, target: Vec3::ZERO, fov_y_deg: fov, near: 0.3, far: 160.0 };
        // (Right of the panel: the middle of what is free.)
        let side = dir.cross(Vec3::Y);
        let half = far * (fov * 0.5).to_radians().tan() * wide;
        let off = side * (half * left / size.0) * if side.dot(dir.cross(Vec3::Y)) > 0.0 { 1.0 } else { -1.0 };
        v.target = self.eye + off;
        v.eye = v.target + dir * far + Vec3::Y * 2.5;
        let mut i = stand::lit([size.0, size.1], v, [0x9f, 0xc9, 0xe6], pieces);
        i.key = Vec3::new(0.35, 0.80, 0.45);
        i.ink_wide = 0.0022;
        Some(i)
    }

    /// Some of the pilots, side by side.
    pub fn stands(&self, size: [f32; 2], n: usize) -> Inset {
        let far = 9.0f32;
        let fov = 11.6f32;
        let high = 2.0 * far * (fov * 0.5).to_radians().tan();
        let one = high * size[0] / size[1] / n as f32;
        let mut pieces = Vec::new();
        for (k, s) in self.men.iter().enumerate().take(n) {
            if let Some((m, p)) = s.get() {
                let z = (n as f32 * 0.5 - 0.5 - k as f32) * one;
                pieces.extend(p.pieces(m, Vec3::new(0.0, 0.0, z), 0.16 - 0.16 * k as f32, 0, self.clock + k as f32 * 1.3));
            }
        }
        let mut i = stand::lit(size, View { eye: Vec3::new(far, 1.05, 0.0), target: Vec3::new(0.0, 0.86, 0.0), fov_y_deg: fov, near: 1.0, far: 30.0 }, [0; 3], pieces);
        i.through = true;
        i.fine = 2.0;
        i.ink_wide = 0.0042;
        i
    }
}

impl Office {
    /// The page of a club's uniform.
    pub(super) fn uniform(&mut self, p: &mut P, l: &League, club: u8, keys: bool) {
        let kit = l.kit(Some(club));
        let left = (p.w * 0.44).min(860.0);
        self.panel_ends = left * p.k;
        p.rect(0.0, 0.0, left, p.h, INK, 0.96);
        p.rect(left, 0.0, 2.0, p.h, LINE, 1.0);
        let (paint, suit) = (kit.paint, kit.suit());
        p.rect(0.0, 0.0, 10.0, 92.0, paint.base, 1.0);
        p.logo(club, 68.0, 48.0, 84.0);
        p.t(Face::Bold, 13.0, "UNIFORM OF THE", 128.0, 22.0, DIM);
        p.fit(Face::Big, 50.0, name(club), 128.0, 62.0, left - 160.0, BONE);
        let pilots = self.wardrobe.pilots;
        let one = (left - 2.0 * EDGE - 16.0 - 170.0) / 2.0;
        for (i, (word, d)) in [("AGON UNITS", Do::Who(true)), ("PILOTS", Do::Who(false))].into_iter().enumerate() {
            let own = pilots == (i == 1);
            let bx = EDGE + i as f32 * (one + 8.0);
            let lit = p.place(d, bx, 104.0, one, 48.0);
            p.rect(bx, 104.0, one, 48.0, if own { LIME } else if lit { BONE } else { ROW }, 1.0);
            p.center(Face::Wide, 16.0, word, bx + one * 0.5, 128.0, if own || lit { INK } else { BONE });
        }
        p.button(Do::Reset, if pilots { "AS THE UNITS" } else { "AS IT ALWAYS WAS" }, EDGE + 2.0 * (one + 8.0), 104.0, 170.0, 48.0, false);
        let (x, w) = (EDGE, left - 2.0 * EDGE);
        let mut y = 190.0;
        let slots: Vec<(&str, C)> = if pilots { SUIT.iter().copied().zip(suit.0).collect() } else { SLOT.iter().copied().zip([paint.base, paint.second, paint.third, paint.number, paint.edge, paint.dark]).collect() };
        let own = (self.wardrobe.slot as usize).min(slots.len() - 1);
        p.head(if pilots { "THE SUITS" } else { "THE PAINT" }, x, y, w);
        y += 22.0;
        let cw = (w + 10.0) / slots.len() as f32 - 10.0;
        for (i, (word, c)) in slots.iter().enumerate() {
            let cx = x + i as f32 * (cw + 10.0);
            let lit = p.place(Do::Slot(i as u8), cx, y, cw, 88.0);
            p.rect(cx, y, cw, 88.0, if lit || i == own { BONE } else { PANEL }, 1.0);
            p.rect(cx + 6.0, y + 6.0, cw - 12.0, 50.0, *c, 1.0);
            p.fit(Face::Bold, 11.0, word, cx + 8.0, y + 72.0, cw - 16.0, if lit || i == own { INK } else { DIM });
            if i == own {
                p.frame(cx - 3.0, y - 3.0, cw + 6.0, 94.0, 3.0, LIME);
            }
        }
        y += 122.0;
        p.head(slots[own].0, x, y, w);
        y += 22.0;
        // Twelve in a row.
        let cell = ((w + 6.0) / 12.0 - 6.0).min(62.0);
        for (i, c) in INKS.iter().enumerate() {
            let (cx, cy) = (x + (i % 12) as f32 * (cell + 6.0), y + (i / 12) as f32 * (cell * 0.8 + 6.0));
            let lit = p.place(Do::Tint(i as u8), cx, cy, cell, cell * 0.8);
            p.rect(cx, cy, cell, cell * 0.8, *c, 1.0);
            if slots[own].1 == *c {
                p.rect(cx + cell * 0.5 - 6.0, cy + cell * 0.4 - 6.0, 12.0, 12.0, crate::kit::on(*c), 1.0);
            }
            if lit {
                p.frame(cx - 3.0, cy - 3.0, cell + 6.0, cell * 0.8 + 6.0, 3.0, LIME);
            }
        }
        y += 4.0 * (cell * 0.8 + 6.0) + 26.0;
        if pilots {
            p.para(Face::Mono, 12.0, "Every pilot of the club wears these. Until they are changed the suits have the colors of the units.", x, y, w, 3, DIM);
        } else {
            p.head("PATTERN", x, y, w);
            y = self.options(p, 32, &PATTERNS, paint.pattern, x, y + 20.0, w, 4) + 24.0;
            p.head("NUMBERS", x, y, w);
            self.options(p, 33, &FIGURES, paint.figures, x, y + 20.0, w, 4);
        }
        // The pilots stand before the play: one, or three when it is about them.
        let n = if pilots { 3 } else { 1 };
        let room = p.w - left - 60.0;
        let bh = (p.h * if pilots { 0.60 } else { 0.40 }).min(room / (0.46 * n as f32));
        let bw = bh * 0.46 * n as f32;
        let (bx, by) = (p.w - 30.0 - bw, p.h - 52.0 - 26.0 - bh - 40.0);
        let k = p.k;
        p.rect(bx, by, bw, bh, crate::kit::mix(INK, suit.0[1], 0.16), 0.94);
        for i in 0..n {
            p.rect(bx + i as f32 * bw / n as f32, by + bh - 8.0, bw / n as f32 - 3.0, 8.0, suit.0[i % 3], 1.0);
        }
        let r = [(bx * k).round(), (by * k).round(), (bw * k).round(), ((bh - 8.0) * k).round()];
        p.out.push(UiShape { picture: PILOTS, ..UiShape::panel(r[0], r[1], r[2], r[3], 0.0, crate::kit::see(BONE, 1.0)) });
        self.wardrobe.box_ = Some((r, n));
        p.frame(bx, by, bw, bh, 2.0, BONE);
        p.rect(bx, by + bh, bw, 40.0, INK, 0.96);
        p.t(Face::Wide, 13.0, if n > 1 { "PILOTS" } else { "PILOT" }, bx + 14.0, by + bh + 20.0, BONE);
        // What plays behind it.
        if let Some(t) = self.wardrobe.tape() {
            let word = format!("{} FOR {:.0} YARDS", if self.wardrobe.has { "THEY GO" } else { "THE OTHERS GO" }, t.gain / margins::seven::YARD);
            let tw = p.wide(Face::Bold, 12.0, &word) + 44.0;
            p.rect(left + 30.0, 30.0, tw, 36.0, INK, 0.92);
            p.rect(left + 30.0, 30.0, 6.0, 36.0, paint.base, 1.0);
            p.t(Face::Bold, 12.0, &word, left + 54.0, 48.0, BONE);
            p.button(Do::Another, "ANOTHER PLAY", left + 30.0, 76.0, 190.0, 44.0, true);
        }
        self.foot(p, keys, &[("MOUSE", "LOOK ROUND")]);
        if let Some(t) = self.wardrobe.loads {
            self.card(p, club, name(club), "UNIFORM", &["THE FIELD", "THE UNITS", "THE PILOTS"], self.wardrobe.done, t);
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
            Do::Slot(k) => {
                self.wardrobe.slot = k;
                return super::Event::Tick;
            }
            Do::Another => {
                self.wardrobe.another(club);
                return super::Event::Loud;
            }
            _ => {}
        }
        let Some(l) = &mut self.l else { return super::Event::Tick };
        let mut kit = l.kit(Some(club));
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
            Do::Reset => kit.paint = Kit::first(club).paint,
            _ => return super::Event::Tick,
        }
        l.clubs[club as usize].kit = (kit != Kit::first(club)).then_some(kit);
        self.touched();
        super::Event::Tick
    }
}
