//! Draws a page in units of its own: the screen is always 1080 of them high, whatever it really is. Whatever can be
//! chosen on it is written down where it is drawn, so that the mouse, the keys and a controller all find it.

use crate::kit::{self, BONE, C, DIM, Face, INK, LIT, LINE, Out, PANEL, RED, ROW, see};
use russet_render::UiShape;

pub struct Pen<'a, D> {
    pub out: &'a mut Out,
    pub k: f32,
    /// How wide and high the page is.
    pub w: f32,
    pub h: f32,
    pub places: &'a mut Vec<([f32; 4], D)>,
    /// What is chosen just now.
    pub on: Option<D>,
    pub since: f32,
}

impl<D: Copy + PartialEq> Pen<'_, D> {
    pub fn rect(&mut self, x: f32, y: f32, w: f32, h: f32, c: C, a: f32) {
        let k = self.k;
        kit::rect(self.out, x * k, y * k, w * k, h * k, see(c, a));
    }
    pub fn frame(&mut self, x: f32, y: f32, w: f32, h: f32, t: f32, c: C) {
        let k = self.k;
        kit::frame(self.out, x * k, y * k, w * k, h * k, t * k, see(c, 1.0));
    }
    pub fn plus(&mut self, x: f32, y: f32) {
        let k = self.k;
        kit::plus(self.out, x * k, y * k, 8.0 * k, kit::fine(k), see(LINE, 1.0));
    }
    /// A line across.
    pub fn rule(&mut self, x: f32, y: f32, w: f32) {
        let k = self.k;
        kit::rect(self.out, x * k, y * k, w * k, kit::fine(k), see(LINE, 1.0));
    }
    pub fn line(&mut self, a: [f32; 2], b: [f32; 2], thick: f32, c: C, show: f32) {
        let k = self.k;
        self.out.push(UiShape { round: 0.0, ..UiShape::line(a.map(|x| x * k), b.map(|x| x * k), (thick * k).max(1.0), see(c, show)) });
    }
    pub fn logo(&mut self, club: u8, x: f32, y: f32, size: f32) {
        let k = self.k;
        kit::logo(self.out, club, x * k, y * k, size * k, 1.0);
    }

    /// Text with its middle at `y`; how wide it is.
    pub fn t(&mut self, f: Face, high: f32, text: &str, x: f32, y: f32, c: C) -> f32 {
        let k = self.k;
        kit::mid(self.out, f.at(high * k), text, x * k, y * k, see(c, 1.0)) / k
    }
    pub fn right(&mut self, f: Face, high: f32, text: &str, x: f32, y: f32, c: C) -> f32 {
        let k = self.k;
        kit::right(self.out, f.at(high * k), text, x * k, y * k, see(c, 1.0)) / k
    }
    pub fn center(&mut self, f: Face, high: f32, text: &str, x: f32, y: f32, c: C) {
        let k = self.k;
        kit::center(self.out, f.at(high * k), text, x * k, y * k, see(c, 1.0));
    }
    /// The same, smaller if there isn't room for it.
    #[allow(clippy::too_many_arguments)]
    pub fn fit(&mut self, f: Face, high: f32, text: &str, x: f32, y: f32, room: f32, c: C) -> f32 {
        let k = self.k;
        let t = kit::fit(f.at(high * k), text, room * k);
        // (The smallest letters there are may still be too wide for a small window: then the end of it is left out.)
        let whole = text;
        let small = t.high / f.at(high * k).high;
        if small < 0.72 {
            kit::tight("SMALL", whole, small);
        }
        let mut text = std::borrow::Cow::from(text);
        while text.len() > 3 && kit::wide(t, &text) > room * k + 1.0 {
            let cut: String = text.trim_end_matches('.').chars().rev().skip(1).collect::<Vec<_>>().into_iter().rev().collect();
            text = format!("{}..", cut.trim_end()).into();
            kit::tight("CUT", whole, small);
        }
        let text = &text;
        kit::mid(self.out, t, text, x * k, y * k, see(c, 1.0)) / k
    }
    pub fn wide(&self, f: Face, high: f32, text: &str) -> f32 {
        kit::wide(f.at(high * self.k), text) / self.k
    }
    /// Lines of it one under the other, no more than `most`; where the next one would be.
    #[allow(clippy::too_many_arguments)]
    pub fn para(&mut self, f: Face, high: f32, text: &str, x: f32, y: f32, room: f32, most: usize, c: C) -> f32 {
        let step = high * 1.75;
        let lines = kit::wrap(f.at(high * self.k), text, room * self.k);
        let n = lines.len();
        let mut y = y;
        for (i, l) in lines.into_iter().take(most).enumerate() {
            let l = if i + 1 == most && n > most {
                kit::tight("LINES", text, 1.0);
                let mut l = l;
                while l.len() > 4 && self.wide(f, high, &l) + self.wide(f, high, "...") > room {
                    l.pop();
                }
                format!("{}...", l.trim_end_matches(['.', ',', ' ']))
            } else {
                l
            };
            self.t(f, high, &l, x, y, c);
            y += step;
        }
        y
    }

    /// Something that can be chosen lies here. Whether it is.
    pub fn place(&mut self, d: D, x: f32, y: f32, w: f32, h: f32) -> bool {
        let k = self.k;
        self.places.push(([x * k, y * k, w * k, h * k], d));
        self.on == Some(d)
    }
    /// A row of a list: its ground, and whether it is chosen.
    pub fn row(&mut self, d: D, x: f32, y: f32, w: f32, h: f32, dark: bool) -> bool {
        let lit = self.place(d, x, y, w, h);
        if lit {
            self.rect(x, y, w, h, LIT, 1.0);
        } else if dark {
            self.rect(x, y, w, h, ROW, 0.45);
        }
        lit
    }
    /// Back to how it was, as a sign: an arrow that goes round. Red while it waits to be pressed again (`sure`), pale while
    /// there is nothing to undo.
    pub fn reset(&mut self, d: D, x: f32, y: f32, side: f32, sure: bool, some: bool) {
        const ROUND: [&str; 10] = ["...#####..#", "..#.....#.#", ".#.......##", "#......####", "#..........", "#..........", "#.........#", ".#.......#.", "..#.....#..", "...#####..."];
        let lit = self.place(d, x, y, side, side);
        self.rect(x, y, side, side, if sure { RED } else if lit { LIT } else { ROW }, 1.0);
        let c = if lit && !sure { INK } else if some || sure { BONE } else { DIM };
        // (Each of its dots is some whole ones of the screen.)
        let dot = (side * 0.56 / 11.0 * self.k).round().max(1.0);
        let (ox, oy) = (((x + side * 0.5) * self.k - 5.5 * dot).round(), ((y + side * 0.5) * self.k - 5.0 * dot).round());
        for (j, row) in ROUND.iter().enumerate() {
            for (i, _) in row.bytes().enumerate().filter(|b| b.1 == b'#') {
                kit::rect(self.out, ox + i as f32 * dot, oy + j as f32 * dot, dot, dot, see(c, 1.0));
            }
        }
        if lit || sure {
            self.right(Face::Bold, 11.0, if sure { "SURE?" } else { "RESET" }, x - 12.0, y + side * 0.5, if sure { RED } else { LIT });
        }
    }
    /// A button with a word on it.
    #[allow(clippy::too_many_arguments)]
    pub fn button(&mut self, d: D, word: &str, x: f32, y: f32, w: f32, h: f32, loud: bool) -> bool {
        let lit = self.place(d, x, y, w, h);
        self.rect(x, y, w, h, if lit { LIT } else if loud { BONE } else { ROW }, 1.0);
        let c = if lit || loud { INK } else { BONE };
        let high = 13.0;
        let room = w - 24.0;
        let k = self.k;
        let t = kit::fit(Face::Bold.at(high * k), word, room * k);
        let small = t.high / Face::Bold.at(high * k).high;
        if small < 0.75 {
            kit::tight("BUTTON", word, small);
        }
        kit::center(self.out, t, word, (x + w * 0.5) * k, (y + h * 0.5) * k, see(c, 1.0));
        lit
    }
    /// A heading with a line to its end.
    pub fn head(&mut self, what: &str, x: f32, y: f32, w: f32) {
        self.rect(x, y - 6.0, 12.0, 12.0, LIT, 1.0);
        let l = self.t(Face::Wide, 13.0, what, x + 24.0, y, BONE);
        self.rule(x + l + 40.0, y, (w - l - 40.0).max(0.0));
    }
    /// Tabs side by side; how wide they are.
    #[allow(clippy::too_many_arguments)]
    pub fn tabs(&mut self, list: &[(&str, D)], own: usize, x: f32, y: f32, high: f32, size: f32) -> f32 {
        let mut at = x;
        for (i, (word, d)) in list.iter().enumerate() {
            let w = self.wide(Face::Bold, size, word) + 2.0 * size;
            let lit = self.place(*d, at, y, w, high);
            if i == own {
                self.rect(at, y, w, high, if lit { LIT } else { BONE }, 1.0);
            } else if lit {
                self.rect(at, y, w, high, ROW, 1.0);
                self.rect(at, y + high - 3.0, w, 3.0, LIT, 1.0);
            }
            self.t(Face::Bold, size, word, at + size, y + high * 0.5, if i == own { INK } else if lit { BONE } else { DIM });
            at += w + 4.0;
        }
        at - x
    }
    /// So full, from the left.
    pub fn bar(&mut self, x: f32, y: f32, w: f32, h: f32, u: f32, c: C) {
        self.rect(x, y, w, h, ROW, 1.0);
        self.rect(x, y, w * u.clamp(0.0, 1.0), h, c, 1.0);
    }
    #[allow(clippy::too_many_arguments)]
    pub fn cells(&mut self, x: f32, y: f32, w: f32, h: f32, n: usize, u: f32, c: C) {
        let k = self.k;
        kit::cells(self.out, x * k, y * k, w * k, h * k, n, u, c, 1.0);
    }
    /// Values over time in a box, the lowest and highest at its edges.
    #[allow(clippy::too_many_arguments)]
    pub fn graph(&mut self, v: &[f32], lo: f32, hi: f32, x: f32, y: f32, w: f32, h: f32, c: C) {
        let at = |i: usize| [x + w * i as f32 / (v.len().max(2) - 1) as f32, y + h * (1.0 - ((v[i] - lo) / (hi - lo).max(0.01)).clamp(0.0, 1.0))];
        for i in 1..v.len() {
            self.line(at(i - 1), at(i), 2.5, c, 1.0);
        }
        if !v.is_empty() {
            let [px, py] = at(v.len() - 1);
            self.rect(px - 4.0, py - 4.0, 8.0, 8.0, c, 1.0);
        }
    }
    /// A ring of ticks, so many of them lit.
    #[allow(clippy::too_many_arguments)]
    pub fn ring(&mut self, x: f32, y: f32, r: f32, thick: f32, n: usize, u: f32, c: C) {
        for i in 0..n {
            let a = std::f32::consts::TAU * (i as f32 / n as f32) - std::f32::consts::FRAC_PI_2;
            let (s, o) = a.sin_cos();
            let lit = (i as f32 + 0.5) / (n as f32) < u;
            self.line([x + o * (r - thick), y + s * (r - thick)], [x + o * r, y + s * r], 3.0, if lit { c } else { LINE }, if lit { 1.0 } else { 0.7 });
        }
    }
    /// What was drawn since `from` comes in as a block ([`kit::comes`]).
    #[allow(clippy::too_many_arguments)]
    pub fn comes(&mut self, from: usize, x: f32, y: f32, w: f32, h: f32, late: f32, c: C) {
        let k = self.k;
        kit::comes(self.out, from, [x * k, y * k, w * k, h * k], self.since - late, 9.0, k, c);
    }
    pub fn panel(&mut self, x: f32, y: f32, w: f32, h: f32) {
        self.rect(x, y, w, h, PANEL, 0.96);
        self.frame(x, y, w, h, 1.4, LINE);
    }
}
