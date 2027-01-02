//! The palette on a page ([`crate::palette`]), the wheel that opens over it, where a colour is mixed and put into it, and
//! what a right click on one of its colours asks.

use super::pages::P;
use super::{Do, Office, Page};
use crate::kit::{BONE, C, DIM, Face, INK, LIT, LINE, PANEL, ROW, on, see};
use crate::palette;
use russet_render::UiShape;

/// The line somebody can write a colour's number in.
pub const HEX: u8 = 200;
/// The wheel is made of so many squares across, and has so many places for those without a mouse: round it, and from its
/// middle to its edge; and how many steps there are from dark to light.
const DOTS: usize = 45;
pub const HUES: usize = 16;
const RINGS: usize = 3;
pub const LIGHTS: usize = 12;
const WIDE: f32 = 360.0;
const HIGH: f32 = 578.0;

#[derive(Clone, Copy, PartialEq)]
enum Holds {
    Wheel,
    Light,
}

#[derive(Default)]
pub struct Mixer {
    pub open: bool,
    /// Hue, how much of it, and how light.
    pub now: [f32; 3],
    /// Where the button is that opened it (of the page's own units), and where its wheel and its bar are (pixels).
    from: [f32; 4],
    wheel: [f32; 4],
    bar: [f32; 4],
    holds: Option<Holds>,
    /// Since something was last put on whatever is painted (s), and whether there is something newer.
    waits: f32,
    new: bool,
    /// Which colour is asked about, and where.
    doom: Option<(u8, [f32; 2])>,
}

impl Mixer {
    pub fn color(&self) -> C {
        palette::mixed(self.now)
    }
    pub fn shuts(&mut self) {
        (self.open, self.holds, self.doom, self.new) = (false, None, None, false);
    }
    /// Whether something of it lies over the page.
    pub fn over(&self) -> bool {
        self.open || self.doom.is_some()
    }
}

fn within(b: [f32; 4], m: [f32; 2]) -> bool {
    (b[0]..b[0] + b[2]).contains(&m[0]) && (b[1]..b[1] + b[3]).contains(&m[1])
}

impl Office {
    /// All the colours there are in a box this wide and high, as large as fits, and below them the wheel. `own`: the one
    /// that is there now.
    pub(super) fn inks(&mut self, p: &mut P, own: C, x: f32, y: f32, w: f32, h: f32) {
        let all = palette::all();
        let foot = 34.0;
        let (h, gap) = (h - foot - 10.0, 6.0);
        // (As many side by side as make them the largest.)
        let side = |cols: usize| ((w + gap) / cols as f32 - gap).min((h + gap) / all.len().div_ceil(cols) as f32 - gap);
        let cols = (6..40).max_by(|a, b| side(*a).total_cmp(&side(*b)).then(b.cmp(a))).unwrap_or(8);
        let (cw, ch) = ((w + gap) / cols as f32 - gap, side(cols).min(46.0));
        for (i, c) in all.iter().enumerate() {
            let (cx, cy) = (x + (i % cols) as f32 * (cw + gap), y + (i / cols) as f32 * (ch + gap));
            let lit = p.place(Do::Tint(i as u8), cx, cy, cw, ch);
            // (One of them is that of the pages themselves, which may have another one: this stays what it is.)
            p.rect(cx, cy, cw, ch, if *c == LIT { [c[0], c[1], c[2] - 1] } else { *c }, 1.0);
            if own == *c {
                let d = (ch * 0.34).min(12.0);
                p.rect(cx + (cw - d) * 0.5, cy + (ch - d) * 0.5, d, d, on(*c), 1.0);
            }
            if lit {
                p.frame(cx - 3.0, cy - 3.0, cw + 6.0, ch + 6.0, 2.6, LIT);
            }
        }
        let rows = all.len().div_ceil(cols) as f32;
        let by = y + rows * (ch + gap) + 4.0;
        let lit = p.place(Do::Wheel, x, by, w, foot);
        let it = self.mixer.open;
        p.rect(x, by, w, foot, if lit { LIT } else if it { BONE } else { ROW }, 1.0);
        for k in 0..12 {
            p.rect(x + 12.0 + k as f32 * 6.0, by + 11.0, 6.0, foot - 22.0, palette::mixed([k as f32 / 12.0, 0.85, 1.0]), 1.0);
        }
        p.t(Face::Bold, 12.0, "COLOR WHEEL", x + 98.0, by + foot * 0.5, if lit || it { INK } else { BONE });
        p.right(Face::Mono, 9.0, "RIGHT CLICK: DELETE", x + w - 12.0, by + foot * 0.5, if lit || it { INK } else { DIM });
        self.mixer.from = [x + self.aside / p.k, by, w, foot];
    }

    /// What lies over the page: the wheel, and what is asked about a colour.
    pub(super) fn mixes(&mut self, p: &mut P) {
        let k = p.k;
        if self.mixer.open {
            let [bx, by, bw, bh] = self.mixer.from;
            // (Beside the panel if there is room, else over it.)
            let x = if bx - WIDE - 24.0 > 0.0 { bx - WIDE - 24.0 } else { (bx + bw + 24.0).min(p.w - WIDE - 20.0) };
            let y = (by + bh - HIGH).clamp(20.0, (p.h - HIGH - 70.0).max(20.0));
            p.out.push(UiShape { soft: 34.0 * k, ..UiShape::panel((x - 14.0) * k, (y - 10.0) * k, (WIDE + 28.0) * k, (HIGH + 30.0) * k, 0.0, see(INK, 0.85)) });
            // (Nothing below it can be pressed.)
            p.place(Do::Idle, x, y, WIDE, HIGH);
            p.rect(x, y, WIDE, HIGH, PANEL, 1.0);
            p.frame(x, y, WIDE, HIGH, 1.4, LINE);
            p.t(Face::Wide, 15.0, "COLOR WHEEL", x + 20.0, y + 26.0, BONE);
            let lit = p.place(Do::Wheel, x + WIDE - 46.0, y + 6.0, 40.0, 40.0);
            p.center(Face::Big, 20.0, "X", x + WIDE - 26.0, y + 26.0, if lit { LIT } else { DIM });
            let d = 300.0;
            let (wx, wy) = (x + (WIDE - d) * 0.5, y + 52.0);
            self.mixer.wheel = [wx, wy, d, d].map(|v| v * k);
            let one = d / DOTS as f32;
            let [h, s, v] = self.mixer.now;
            for j in 0..DOTS {
                for i in 0..DOTS {
                    let (u, t) = ((i as f32 + 0.5) / DOTS as f32 * 2.0 - 1.0, (j as f32 + 0.5) / DOTS as f32 * 2.0 - 1.0);
                    let r = u.hypot(t);
                    if r <= 1.0 {
                        // (A little under each other, so that nothing shows between them.)
                        p.rect(wx + i as f32 * one, wy + j as f32 * one, one + 0.6, one + 0.6, palette::mixed([t.atan2(u) / std::f32::consts::TAU, r, v]), 1.0);
                    }
                }
            }
            let at = |h: f32, r: f32| { let (sn, cs) = (h * std::f32::consts::TAU).sin_cos(); [wx + d * 0.5 * (1.0 + r * cs), wy + d * 0.5 * (1.0 + r * sn)] };
            for r in 0..RINGS {
                for i in 0..HUES {
                    let c = at(i as f32 / HUES as f32, [0.34, 0.66, 0.96][r]);
                    if p.place(Do::Hue((r * HUES + i) as u8), c[0] - 10.0, c[1] - 10.0, 20.0, 20.0) && self.mouse.is_none() {
                        p.frame(c[0] - 9.0, c[1] - 9.0, 18.0, 18.0, 2.0, INK);
                    }
                }
            }
            let c = at(h, s);
            p.frame(c[0] - 9.0, c[1] - 9.0, 18.0, 18.0, 3.0, INK);
            p.frame(c[0] - 7.0, c[1] - 7.0, 14.0, 14.0, 2.4, LIT);
            // From dark to light.
            let (ly, lh) = (wy + d + 20.0, 28.0);
            self.mixer.bar = [wx, ly, d, lh].map(|v| v * k);
            let step = d / LIGHTS as f32;
            for i in 0..LIGHTS {
                let lit = p.place(Do::Light(i as u8), wx + i as f32 * step, ly, step, lh);
                for j in 0..4 {
                    p.rect(wx + (i as f32 + j as f32 * 0.25) * step, ly, step * 0.25 + 0.6, lh, palette::mixed([h, s, (i as f32 + (j as f32 + 0.5) * 0.25) / LIGHTS as f32]), 1.0);
                }
                if lit && self.mouse.is_none() {
                    p.frame(wx + i as f32 * step, ly - 3.0, step, lh + 6.0, 2.4, LIT);
                }
            }
            p.rect(wx + v * d - 3.0, ly - 5.0, 6.0, lh + 10.0, INK, 1.0);
            p.rect(wx + v * d - 1.5, ly - 5.0, 3.0, lh + 10.0, LIT, 1.0);
            // What it is now, in a square and as a number; and into the palette with it.
            let now = self.mixer.color();
            let fy = ly + lh + 20.0;
            p.rect(wx, fy, 54.0, 46.0, now, 1.0);
            p.frame(wx, fy, 54.0, 46.0, 1.4, LINE);
            self.field(p, HEX, &palette::hex(now), wx + 62.0, fy, d - 62.0, 46.0);
            let there = palette::all().contains(&now);
            p.button(Do::Add, if there { "ALREADY SAVED" } else { "SAVE THIS COLOR" }, wx, fy + 56.0, d, 44.0, !there);
            let lit = p.place(Do::Afresh, wx, fy + 106.0, d, 26.0);
            p.center(Face::Mono, 11.0, if self.sure == Some(Do::Afresh) { "CLICK AGAIN TO DELETE YOUR COLORS" } else { "RESET SAVED COLORS" }, x + WIDE * 0.5, fy + 120.0, if lit { LIT } else { DIM });
        }
        if let Some((i, [x, y])) = self.mixer.doom {
            let (w, h) = (188.0, 98.0);
            let (x, y) = (x.min(p.w - w - 10.0), y.min(p.h - h - 10.0));
            p.out.push(UiShape { soft: 24.0 * k, ..UiShape::panel((x - 8.0) * k, (y - 6.0) * k, (w + 16.0) * k, (h + 18.0) * k, 0.0, see(INK, 0.85)) });
            p.place(Do::Idle, x, y, w, h);
            p.rect(x, y, w, h, PANEL, 1.0);
            p.frame(x, y, w, h, 1.4, LINE);
            let c = palette::all().get(i as usize).copied().unwrap_or(INK);
            p.rect(x + 10.0, y + 10.0, 30.0, 30.0, c, 1.0);
            p.t(Face::Mono, 12.0, &palette::hex(c), x + 50.0, y + 25.0, BONE);
            p.button(Do::Drop(i), "DELETE", x + 10.0, y + 50.0, w - 20.0, 38.0, true);
        }
    }

    /// A right click somewhere on the page (or its button on a controller).
    pub fn right(&mut self, m: Option<[f32; 2]>) {
        let d = m.map_or(self.on, |m| self.under(Some(m)));
        self.mixer.doom = match d {
            Some(Do::Tint(i)) => {
                let k = self.scale;
                let at = m.or_else(|| self.places.iter().find(|p| Some(p.1) == d).map(|p| [p.0[0] + p.0[2], p.0[1] + p.0[3]])).unwrap_or_default();
                Some((i, at.map(|v| v / k)))
            }
            _ => None,
        };
    }

    /// The mouse takes hold of the wheel or the bar.
    pub(super) fn turns_wheel(&mut self, m: [f32; 2]) -> bool {
        if !self.mixer.open || self.mixer.doom.is_some() {
            return false;
        }
        self.mixer.holds = if within(self.mixer.wheel, m) { Some(Holds::Wheel) } else if within(self.mixer.bar, m) { Some(Holds::Light) } else { None };
        self.wheeled(m)
    }
    /// And goes on with it.
    pub(super) fn wheeled(&mut self, m: [f32; 2]) -> bool {
        let Some(h) = self.mixer.holds else { return false };
        match h {
            Holds::Wheel => {
                let b = self.mixer.wheel;
                let (u, v) = ((m[0] - b[0]) / b[2].max(1.0) * 2.0 - 1.0, (m[1] - b[1]) / b[3].max(1.0) * 2.0 - 1.0);
                (self.mixer.now[0], self.mixer.now[1]) = ((v.atan2(u) / std::f32::consts::TAU).rem_euclid(1.0), u.hypot(v).min(1.0));
                // (Nothing can be seen of a hue in the dark.)
                if self.mixer.now[2] < 0.04 {
                    self.mixer.now[2] = 1.0;
                }
            }
            Holds::Light => self.mixer.now[2] = ((m[0] - self.mixer.bar[0]) / self.mixer.bar[2].max(1.0)).clamp(0.0, 1.0),
        }
        self.mixer.new = true;
        true
    }
    pub(super) fn lets_wheel_go(&mut self) {
        self.mixer.holds = None;
    }

    /// Whatever is mixed goes on what is painted, a few times a second while it still changes.
    pub(super) fn mixing(&mut self, dt: f32) {
        self.mixer.waits += dt;
        if self.mixer.new && (self.mixer.waits > 0.12 || self.mixer.holds.is_none()) {
            (self.mixer.new, self.mixer.waits) = (false, 0.0);
            let c = self.mixer.color();
            self.dyes(c);
        }
    }

    /// What of this page is painted has this colour now.
    pub(super) fn dyes(&mut self, c: C) {
        match self.at {
            Page::Kit(club) => self.paints(club, c),
            Page::About(club) => self.brands_in(club, c),
            Page::Maker(_) => self.dyes_it(c),
            Page::Stadium(_) => self.paints_it(c),
            Page::Channel(k) => self.airs_in(k, c),
            _ => {}
        }
    }

    pub(super) fn mixed(&mut self, d: Do) {
        match d {
            Do::Wheel => {
                self.mixer.open = !self.mixer.open;
                self.mixer.doom = None;
                if self.mixer.open {
                    self.mixer.now = palette::apart(self.dyed_in());
                }
            }
            Do::Tint(k) => {
                let all = palette::all();
                if let Some(c) = all.get(k as usize) {
                    self.mixer.now = palette::apart(*c);
                    self.dyes(*c);
                }
            }
            Do::Hue(k) => {
                (self.mixer.now[0], self.mixer.now[1]) = ((k as usize % HUES) as f32 / HUES as f32, [0.34, 0.66, 1.0][k as usize / HUES % RINGS]);
                self.mixer.new = true;
            }
            Do::Light(k) => {
                self.mixer.now[2] = (k as f32 + 1.0) / LIGHTS as f32;
                self.mixer.new = true;
            }
            Do::Add => {
                let c = self.mixer.color();
                if palette::add(c) {
                    self.say(format!("{} SAVED", palette::hex(c)));
                } else if palette::all().len() >= palette::MOST {
                    self.say("NO ROOM FOR MORE COLORS");
                }
                self.dyes(c);
            }
            Do::Afresh => {
                if self.asked(d) {
                    palette::resets();
                }
            }
            Do::Drop(k) => {
                palette::drop(k as usize);
                self.mixer.doom = None;
            }
            _ => {}
        }
    }
    /// Somebody has written a colour's number.
    pub(super) fn hexed(&mut self, t: &str) {
        match palette::read(t) {
            Some(c) => {
                self.mixer.now = palette::apart(c);
                self.dyes(c);
            }
            None => self.say("ENTER A HEX COLOR, LIKE #1A2B3C"),
        }
    }
}
