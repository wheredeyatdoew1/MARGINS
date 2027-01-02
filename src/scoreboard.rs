//! The scoreboard of a game as a channel puts it together ([`margins::league::channels::Board`]): where it lies, how it is
//! built, what shape its parts have, how the clubs stand on it, in which colours, and what else is on it. The same code
//! draws it in a game and, much smaller, on the page where somebody changes it.

use crate::kit::{BONE, C, DIM, Face, INK, LIT, Out, PANEL, PLATE, RED, center, comes, drawn, drawn_in, fine, frame, mid, mix, not_ours, on, rect, right, ruler, slips, wide};
use crate::office::pages::{color, name, second, short};
use glam::Vec2;
use margins::league::channels::{BALL, Board, CALL, Channel, DOWN, FIELD, LOGO, OUTS, RECORD, SNAP};
use russet_render::UiShape;

/// How a game stands: all there may be on a scoreboard.
pub struct Stand {
    pub clubs: [u8; 2],
    pub score: [u32; 2],
    /// Time outs left, of how many.
    pub outs: [u32; 2],
    pub most: u32,
    pub has: usize,
    /// What each has won and lost this year.
    pub records: [String; 2],
    pub quarter: String,
    pub clock: String,
    pub late: bool,
    /// Seconds to the snap, and whether they run out.
    pub snap: Option<(f32, bool)>,
    pub down: String,
    /// Where the play began, where they have to get and where the ball is: from 0 to 1 across the field.
    pub line: f32,
    pub first: Option<f32>,
    pub ball: Option<f32>,
    /// What there is to say beside it: a flag, a time out.
    pub word: Option<(String, C)>,
    /// The play that is called, and what belongs to it.
    pub call: Option<(String, String)>,
    /// Since when: both scores, who has the ball, the down, the word and the call are what they are (s).
    pub since: Since,
}
#[derive(Clone, Copy)]
pub struct Since {
    pub score: [f32; 2],
    pub has: [f32; 2],
    pub down: f32,
    pub word: f32,
    pub call: f32,
}
impl Default for Since {
    fn default() -> Since {
        Since { score: [99.0; 2], has: [99.0; 2], down: 99.0, word: 99.0, call: 99.0 }
    }
}

const SQUARE: u8 = 0;
const SLANTED: u8 = 1;
/// How far in from the edges of the screen it lies.
const IN: f32 = 28.0;

fn see(c: C, a: f32) -> [u8; 4] {
    crate::kit::see(not_ours(c), a)
}

/// A corner of a shape: half a box, cut from one corner to the other. `which`: the corner that is filled, clockwise from
/// the upper left one.
fn corner(out: &mut Out, which: usize, x: f32, y: f32, w: f32, h: f32, c: C) {
    let (w, h) = (w.round().max(1.0), h.round().max(1.0));
    let size = (w.max(h) / 2.0).ceil() * 2.0;
    let key = 0x5c0e_0000_0000 | (which as u64) << 28 | (w as u64) << 14 | h as u64;
    drawn_in(out, key, x.round() + size * 0.5, y.round() + size * 0.5, size, not_ours(c), |n| {
        let q = [Vec2::ZERO, Vec2::new(w, 0.0), Vec2::new(w, h), Vec2::new(0.0, h)].map(|v| v * (n as f32 / size));
        let way: Vec<Vec2> = (0..4).filter(|i| *i != (which + 2) % 4).map(|i| q[i]).collect();
        vec![(c, margins::canvas::Canvas::new(n, n).inside(&[way]).bytes(n))]
    });
}

/// How far a part leans.
fn lean(shape: u8, h: f32) -> f32 {
    if shape == SLANTED { (h * 0.26).round() } else { 0.0 }
}

/// One part of it.
pub fn block(out: &mut Out, shape: u8, [x, y, w, h]: [f32; 4], c: C) {
    let (x1, y1) = ((x + w).round(), (y + h).round());
    let (x, y) = (x.round(), y.round());
    let (w, h) = (x1 - x, y1 - y);
    let whole = |out: &mut Out, x: f32, y: f32, w: f32, h: f32| if w > 0.0 && h > 0.0 { rect(out, x, y, w, h, see(c, if c == PANEL { PLATE } else { 1.0 })) };
    match shape {
        SQUARE => whole(out, x, y, w, h),
        SLANTED => {
            let s = lean(shape, h).min(w * 0.5);
            corner(out, 2, x, y, s, h, c);
            whole(out, x + s, y, w - 2.0 * s, h);
            corner(out, 0, x1 - s, y, s, h, c);
        }
        _ => {
            let s = (h * 0.24).round().min(w * 0.5);
            corner(out, 2, x, y, s, s, c);
            whole(out, x, y + s, s, h - s);
            whole(out, x + s, y, w - 2.0 * s, h);
            whole(out, x1 - s, y, s, h - s);
            corner(out, 0, x1 - s, y1 - s, s, s, c);
        }
    }
}

/// The colours of its parts.
#[derive(Clone, Copy)]
struct Tones {
    base: C,
    ink: C,
    dim: C,
    /// Whoever has the ball stands on this.
    hot: C,
    hot_ink: C,
    /// How far there is to go stands on this.
    loud: C,
    loud_ink: C,
    late: C,
}
fn tones(b: &Board, of: Option<&Channel>) -> Tones {
    let own = of.map_or([LIT, INK], |c| c.colors);
    match b.paint {
        1 => Tones { base: [0xee, 0xee, 0xf0], ink: INK, dim: [0x66, 0x66, 0x6e], hot: INK, hot_ink: BONE, loud: if of.is_some() { crowded(own) } else { [0x30, 0x30, 0x36] }, loud_ink: on(if of.is_some() { crowded(own) } else { INK }), late: [0xd0, 0x20, 0x18] },
        2 => {
            let base = own[0];
            let ink = on(base);
            let deep = of.map_or(INK, |c| c.inks()[3]);
            Tones { base, ink, dim: mix(ink, base, 0.30), hot: own[1], hot_ink: on(own[1]), loud: deep, loud_ink: on(deep), late: ink }
        }
        _ => Tones { base: PANEL, ink: BONE, dim: DIM, hot: BONE, hot_ink: INK, loud: LIT, loud_ink: INK, late: RED },
    }
}
/// The one of two that stands out more from white.
fn crowded(two: [C; 2]) -> C {
    let far = |c: C| c.iter().map(|x| 238 - (*x).min(238) as i32).sum::<i32>() + (*c.iter().max().unwrap() as i32 - *c.iter().min().unwrap() as i32);
    if far(two[1]) > far(two[0]) { two[1] } else { two[0] }
}

#[derive(Clone, Copy, PartialEq)]
enum Part {
    Sign,
    Team(usize),
    Clock,
    Snap,
    Down,
}

struct Draws<'a> {
    b: &'a Board,
    of: Option<&'a Channel>,
    s: &'a Stand,
    t: Tones,
    k: f32,
    /// How high a row is.
    h: f32,
}

impl Draws<'_> {
    fn low(&self) -> bool {
        self.b.build != 0
    }
    fn faces(&self) -> [crate::kit::Type; 4] {
        let u = if self.low() { 0.80 } else { 1.0 } * self.k;
        [Face::Mono.at(11.0 * u), Face::Wide.at(15.0 * u), Face::Bold.at(18.0 * u), Face::Big.at(36.0 * u)]
    }
    fn word(&self, i: usize) -> &'static str {
        match self.b.teams {
            1 => "",
            3 => name(self.s.clubs[i]),
            _ => short(self.s.clubs[i]),
        }
    }
    fn sign(&self) -> f32 {
        if matches!(self.b.teams, 1 | 2) { self.h * 0.84 } else { 0.0 }
    }
    /// How wide what stands beside the score is: the sign and the name, and the row below the name.
    fn names(&self, i: usize) -> f32 {
        let [small, face, ..] = self.faces();
        let k = self.k;
        let outs = if self.b.has(OUTS) { self.s.most as f32 * 16.0 * k } else { 0.0 };
        let record = if self.b.has(RECORD) { wide(small, &self.s.records[i]) + 8.0 * k } else { 0.0 };
        let under = outs + record;
        let gap = if self.sign() > 0.0 { 10.0 * k } else { 0.0 };
        self.sign() + gap + wide(face, self.word(i)).max(under)
    }
    fn long(&self, p: Part) -> f32 {
        let [_, face, own, big] = self.faces();
        let k = self.k;
        let s = lean(self.b.shape, self.h);
        match p {
            Part::Sign => self.h * 1.34 + s,
            Part::Team(_) => {
                let one = (0..2).map(|i| self.names(i)).fold(0.0, f32::max);
                (24.0 * k + one + if self.b.paint == 3 && self.b.has(BALL) { 36.0 } else { 22.0 } * k + wide(big, "88") + 16.0 * k + s).max(if self.low() { 150.0 } else { 172.0 } * k).round()
            }
            Part::Clock if self.b.build == 2 => (wide(own, "15:00") + wide(face, "Q4") + 46.0 * k + s).round(),
            Part::Clock => (118.0 * k + s).round(),
            Part::Snap => (if self.low() { 50.0 } else { 62.0 } * k + s).round(),
            // (It stays as wide as it is for most of them: the field below it doesn't move about.)
            Part::Down => (wide(face, &self.s.down).max(wide(face, "2ND & 8")) + 40.0 * k + s).round(),
        }
    }

    fn part(&self, out: &mut Out, p: Part, x: f32, y: f32, w: f32, h: f32) {
        let k = self.k;
        let t = self.t;
        let s = lean(self.b.shape, h);
        let cy = y + h * 0.5;
        let [small, face, own, big] = self.faces();
        let from = out.len();
        match p {
            Part::Sign => {
                let Some(c) = self.of else { return };
                let deep = c.inks()[3];
                block(out, self.b.shape, [x, y, w, h], if self.b.paint == 2 { deep } else { t.base });
                drawn(out, c.stamp(), x + w * 0.5, cy, h * 0.92, |n| c.mark.drawn(&c.inks()).flat(n));
            }
            Part::Team(i) => {
                let has = self.b.has(BALL) && self.s.has == i;
                let club = self.s.clubs[i];
                let (one, two) = (color(club), second(club));
                let dyed = self.b.paint == 3;
                let (base, ink) = if dyed { (one, on(one)) } else if has { (t.hot, t.hot_ink) } else { (t.base, t.ink) };
                block(out, self.b.shape, [x, y, w, h], base);
                if dyed {
                    // (Its other colour along the lower edge; whoever has the ball has a ball.)
                    let d = (5.0 * k).round();
                    let back = s * d / h;
                    rect(out, x + back, y + h - d, w - s - back - if self.b.shape > SLANTED { h * 0.24 } else { 0.0 }, d, see(two, 1.0));
                } else {
                    let (a, b) = ((9.0 * k).round(), (4.0 * k).round());
                    if self.b.shape == SLANTED {
                        block(out, SLANTED, [x, y, s * 2.0 + a + b, h], two);
                        block(out, SLANTED, [x, y, s * 2.0 + a, h], one);
                        block(out, SLANTED, [x + a + b, y, s * 3.0, h], base);
                    } else {
                        let cut = if self.b.shape == SQUARE { 0.0 } else { (h * 0.24).round() };
                        rect(out, x, y + cut, a, h - cut, see(one, 1.0));
                        rect(out, x + a, y + cut, b, h - cut, see(two, 1.0));
                    }
                }
                let mut at = x + s + 24.0 * k;
                let sign = self.sign();
                if sign > 0.0 {
                    crate::kit::logo(out, club, at + sign * 0.5, cy, sign, 1.0);
                    at += sign + 10.0 * k;
                }
                let more = self.b.has(OUTS) || self.b.has(RECORD);
                let text = self.word(i);
                let up = if more && !text.is_empty() { y + h * 0.37 } else { cy };
                mid(out, face, text, at, up, see(ink, 1.0));
                let under = if text.is_empty() { cy } else { y + h * 0.72 };
                let mut ux = at;
                if self.b.has(OUTS) {
                    let d = if self.low() { 7.0 } else { 9.0 } * k;
                    for j in 0..self.s.most {
                        let (sx, sy) = (ux + j as f32 * 16.0 * k, under - d * 0.5);
                        if j < self.s.outs[i] { rect(out, sx, sy, d, d, see(ink, 1.0)) } else { frame(out, sx, sy, d, d, fine(k), see(ink, 0.45)) }
                    }
                    ux += self.s.most as f32 * 16.0 * k + 8.0 * k;
                }
                if self.b.has(RECORD) {
                    mid(out, small, &self.s.records[i], ux, under, see(mix(ink, base, 0.25), 1.0));
                }
                let since = self.s.since.score[i];
                let n = out.len();
                let hot = since < 1.5 && (since * 8.0).fract() < 0.5;
                let end = x + w - s - 16.0 * k;
                let score = self.s.score[i].to_string();
                right(out, big, &score, end, cy, see(if hot { mix(ink, if has && !dyed { base } else { LIT }, 0.6) } else { ink }, 1.0));
                slips(out, n, [x, cy - big.high * 0.5, w, big.high], (1.0 - since / 0.8).max(0.0) * 22.0 * k, (since * 24.0) as u32);
                if dyed && has {
                    let long = wide(big, &score);
                    out.push(UiShape { turn: [-0.5, 0.866], ..UiShape::panel(end - long - 17.0 * k, cy - 4.0 * k, 12.0 * k, 8.0 * k, 4.0 * k, see(ink, 1.0)) });
                }
                if self.s.since.has[i] < 0.3 && has && !dyed {
                    comes(out, from, [x, y, w, h], self.s.since.has[i], 9.0, k, LIT);
                }
            }
            Part::Clock => {
                block(out, self.b.shape, [x, y, w, h], t.base);
                let c = if self.s.late { t.late } else { t.ink };
                if self.b.build == 2 {
                    let q = mid(out, face, &self.s.quarter.replace("QTR ", "Q"), x + s + 14.0 * k, cy, see(t.dim, 1.0));
                    mid(out, own, &self.s.clock, x + s + 26.0 * k + q, cy, see(c, 1.0));
                } else {
                    mid(out, small, &self.s.quarter, x + s + 18.0 * k, y + h * 0.317, see(t.dim, 1.0));
                    mid(out, own, &self.s.clock, x + s + 18.0 * k, y + h * 0.683, see(c, 1.0));
                }
            }
            Part::Snap => {
                let Some((left, hot)) = self.s.snap else { return };
                block(out, self.b.shape, [x, y, w, h], t.base);
                center(out, own, &format!("{:02.0}", left.ceil()), x + w * 0.5, cy, see(if hot { t.late } else { t.dim }, 1.0));
            }
            Part::Down => {
                block(out, self.b.shape, [x, y, w, h], t.loud);
                center(out, face, &self.s.down, x + w * 0.5, cy, see(t.loud_ink, 1.0));
                comes(out, from, [x, y, w, h], self.s.since.down, 9.0, k, BONE);
            }
        }
    }
}

/// Draws it into a picture so wide and high, everything `k` as large: the box it takes (x, y, wide, high), and how much of that is only there while
/// there is a play to name.
pub fn draw(out: &mut Out, b: &Board, of: Option<&Channel>, s: &Stand, size: (f32, f32), k: f32) -> [f32; 5] {
    let (whole, edge) = (k, IN * k);
    let mut k = k * [0.84, 1.0, 1.18][b.size as usize % 3];
    let middle = b.place != 0;
    // (What people write and the switch are on the right, and over a board in the middle there is as much on both sides.)
    let room = size.0 - if middle { 720.0 } else { 390.0 } * whole;
    let mut d;
    let mut parts: Vec<(Part, f32, f32, f32, f32)>;
    let mut tries = 0;
    loop {
        let h = ([60.0, 44.0, 44.0][b.build as usize % 3] * k).round();
        d = Draws { b, of, s, t: tones(b, of), k, h };
        let gap = if b.build == 2 { 0.0 } else { (4.0 * k).round() };
        let s_ = lean(b.shape, h);
        parts = Vec::new();
        let mut at = 0.0;
        let snap = b.has(SNAP) && s.snap.is_some();
        let sign = b.has(LOGO) && of.is_some();
        if b.build == 1 {
            // The clubs one above the other, and beside them the clock over how far there is to go.
            let two = h * 2.0 + gap;
            if sign {
                parts.push((Part::Sign, 0.0, 0.0, two * 1.06 + lean(b.shape, two), two));
                at += two * 1.06 + gap;
            }
            let w = d.long(Part::Team(0));
            // (Leaning, the upper row lies a step further to the right.)
            let step = if b.shape == SLANTED { s_ + gap * 0.26 } else { 0.0 };
            parts.push((Part::Team(0), at + step, 0.0, w, h));
            parts.push((Part::Team(1), at, h + gap, w, h));
            at += w - s_ + gap;
            let w = if b.has(DOWN) { d.long(Part::Down) } else { 0.0 }.max(d.long(Part::Clock));
            let n = if snap { d.long(Part::Snap) } else { 0.0 };
            if b.has(DOWN) {
                parts.push((Part::Clock, at + step, 0.0, w - if snap { n - s_ + gap } else { 0.0 }, h));
                if snap {
                    parts.push((Part::Snap, at + step + w - n, 0.0, n, h));
                }
                parts.push((Part::Down, at, h + gap, w, h));
            } else {
                parts.push((Part::Clock, at + step, 0.0, w, h));
                if snap {
                    parts.push((Part::Snap, at, h + gap, w, h));
                }
            }
        } else {
            let list = [(Part::Sign, sign), (Part::Team(0), true), (Part::Team(1), true), (Part::Clock, true), (Part::Snap, snap), (Part::Down, b.has(DOWN))];
            for (p, _) in list.into_iter().filter(|x| x.1) {
                let w = d.long(p);
                parts.push((p, at, 0.0, w, h));
                at += w - s_ + gap;
            }
        }
        let long = parts.iter().map(|p| p.1 + p.3).fold(0.0, f32::max);
        tries += 1;
        if long <= room || tries > 3 {
            break;
        }
        k *= (room / long).min(0.985);
    }
    let long = parts.iter().map(|p| p.1 + p.3).fold(0.0, f32::max);
    let high = parts.iter().map(|p| p.2 + p.4).fold(0.0, f32::max);
    let strip = if b.has(FIELD) { [20.0, 16.0, 14.0][b.build as usize % 3] * k } else { 0.0 };
    let gap = [8.0, 4.0, 4.0][b.build as usize % 3] * k;
    let under = if strip > 0.0 { strip + gap } else { 0.0 };
    let call = b.has(CALL) && s.call.is_some();
    let extra = if call || (middle && s.word.is_some()) { 8.0 * k + 44.0 * k } else { 0.0 };
    let x = if middle { ((size.0 - long) * 0.5).round() } else { edge };
    // (Along the lower edge everything that goes below it goes above it.)
    let down = b.place == 2;
    let y = if down { (size.1 - edge - high).round() } else { edge };
    for (p, px, py, w, h) in &parts {
        let high = Draws { h: *h, b: d.b, of: d.of, s: d.s, t: d.t, k: d.k };
        if *p == Part::Sign { high.part(out, *p, x + px, y + py, *w, *h) } else { d.part(out, *p, x + px, y + py, *w, *h) }
    }
    let fy = if down { y - under } else { y + high + gap };
    if strip > 0.0 {
        let s_ = lean(b.shape, d.h);
        let (fx, fw) = (x + if down && b.shape == SLANTED { s_ } else { 0.0 }, long - s_);
        let t = d.t;
        let at = |v: f32| fx + fw * v.clamp(0.0, 1.0);
        rect(out, fx, fy, fw, strip, see(t.base, PLATE));
        if let Some(f) = s.first {
            rect(out, at(s.line.min(f)), fy, at(s.line.max(f)) - at(s.line.min(f)), strip, see(t.ink, 0.26));
        }
        ruler(out, fx, fy + strip * 0.2, fw, strip * 0.6, 20, fine(k), see(t.ink, 0.40));
        rect(out, at(s.first.unwrap_or(s.line)) - k, fy, 3.0 * k, strip, see(t.ink, 1.0));
        if let Some(v) = s.ball {
            rect(out, at(v) - 5.0 * k, fy + strip * 0.2, 10.0 * k, strip * 0.6, see(t.ink, 1.0));
        }
    }
    let [_, face, ..] = Draws { b: &Board { build: 0, ..*b }, of, s, t: d.t, k, h: d.h }.faces();
    let small = Face::Mono.at(11.0 * k);
    // What is said beside it; over a board in the middle it goes below with the play.
    let mut beside = 0.0;
    let word = s.word.as_ref().map(|(w, c)| (w, *c, wide(face, w) + 40.0 * k));
    let says = |out: &mut Out, w: &str, c: C, x: f32, y: f32, long: f32, h: f32| {
        let from = out.len();
        rect(out, x, y, long, h, see(c, 1.0));
        mid(out, face, w, x + 20.0 * k, y + h * 0.5, see(INK, 1.0));
        comes(out, from, [x, y, long, h], s.since.word, 9.0, k, LIT);
    };
    if let Some((w, c, l)) = &word && !middle {
        says(out, w, *c, x + long + 4.0 * k, y, *l, d.h);
        beside = l + 4.0 * k;
    }
    let (cy, h) = (if down { fy - 8.0 * k - 44.0 * k } else { fy + strip + 8.0 * k - if strip > 0.0 { 0.0 } else { gap } }, 44.0 * k);
    let said = if call { s.call.as_ref() } else { None };
    let gap = |from: &str| if from.is_empty() { 0.0 } else { 18.0 * k };
    let wide_ = said.map_or(0.0, |(c, from)| wide(face, c) + gap(from) + wide(small, from) + 48.0 * k);
    let mut cx = x;
    if middle {
        let w = word.as_ref().map_or(0.0, |w| w.2);
        cx = ((size.0 - wide_ - w - if w > 0.0 && wide_ > 0.0 { 4.0 * k } else { 0.0 }) * 0.5).round();
        if let Some((w, c, l)) = &word {
            says(out, w, *c, cx, cy, *l, h);
            cx += l + 4.0 * k;
        }
    }
    if let Some((name, from)) = said {
        let n = out.len();
        let t = d.t;
        rect(out, cx, cy, wide_, h, see(t.base, PLATE));
        rect(out, cx, cy, 9.0 * k, h, see(t.loud, 1.0));
        let l = mid(out, face, name, cx + 26.0 * k, cy + h * 0.5, see(if t.ink == BONE { LIT } else { t.ink }, 1.0));
        mid(out, small, from, cx + 26.0 * k + l + gap(from), cy + h * 0.5, see(t.dim, 1.0));
        comes(out, n, [cx, cy, wide_, h], s.since.call, 9.0, k, LIT);
    }
    let all = high + under + extra;
    [x, if down { y + high - all } else { y }, long + beside, all, extra]
}
