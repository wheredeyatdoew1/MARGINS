//! What is on the screen while something is loaded: it goes once the scene, its meshes, its pictures, its shaders and the
//! pilots are all there, and not before.

use crate::letters::{scatter, width, write};
use crate::ui::{AMBER, INK, WHITE, see};
use margins::stage::CLUBS;
use russet_render::UiShape;

/// So many pictures in a row have to come out with nothing left to wait for.
const CALM: u32 = 5;
/// How long it takes to go (s).
const GOES: f32 = 0.35;

const TIPS: [&str; 9] = [
    "TAP FOR A BULLET, HOLD FOR A LOB",
    "SET YOUR FEET BEFORE YOU THROW",
    "A DIVE THAT MISSES LEAVES YOU ON THE GROUND",
    "TUCK THE BALL BEFORE THE HIT COMES",
    "A STIFF ARM FINDS THE NEAREST TACKLER BY ITSELF",
    "C CHANGES THE CAMERA",
    "V IN A REPLAY OPENS THE THEATER",
    "LEAVE THE RECEIVER ALONE WHILE THE BALL IS IN THE AIR",
    "THE BIGGER THE HIT, THE WORSE THE MISS",
];

pub struct Load {
    /// The two clubs, before a match.
    clubs: Option<[u32; 2]>,
    /// The scene is there; from then on the pictures behind it count.
    pub got: bool,
    calm: u32,
    /// The most there has been to wait for, and how much of it is there (0 to 1), as it is and as it is shown.
    most: usize,
    done: f32,
    shown: f32,
    since: f32,
    least: f32,
    /// Everything is there: so long since.
    gone: Option<f32>,
    tip: usize,
}

impl Load {
    /// `least`: it stays so long at any rate (s), so that nobody sees it flicker.
    pub fn new(clubs: Option<[u32; 2]>, least: f32, tip: usize) -> Load {
        Load { clubs, got: false, calm: 0, most: 1, done: 0.0, shown: 0.0, since: 0.0, least, gone: None, tip: tip % TIPS.len() }
    }

    /// A picture has come out behind it, with so much still on its way. True: all of it is there now.
    pub fn look(&mut self, left: usize, dt: f32) -> bool {
        // (A long step is the loading itself, not time that somebody watched.)
        self.since += dt.min(0.1);
        self.most = self.most.max(left);
        self.done = if self.got { 0.4 + 0.6 * (1.0 - left as f32 / self.most as f32) } else { 0.4 * (1.0 - (-self.since / 1.1).exp()) }.max(self.done);
        // (A card too small for all of it isn't waited for forever.)
        self.calm = if self.got && (left == 0 || self.since > 40.0) { self.calm + 1 } else { 0 };
        self.shown += (self.done - self.shown) * (1.0 - (-14.0 * dt.min(0.05)).exp());
        if self.calm >= CALM && self.since > self.least && self.gone.is_none() {
            self.gone = Some(0.0);
            return true;
        }
        false
    }

    /// Everything is there, and it is on its way out: `dt` on. False once it is gone.
    pub fn goes(&mut self, dt: f32) -> bool {
        self.shown += (1.0 - self.shown) * (1.0 - (-20.0 * dt).exp());
        let Some(g) = &mut self.gone else { return true };
        *g += dt;
        *g < GOES
    }

    /// Nothing is on its way at the moment.
    pub fn settles(&self) -> bool {
        self.calm > 0
    }

    pub fn over(&self) -> bool {
        self.gone.is_some()
    }

    pub fn draw(&self, out: &mut Vec<UiShape>, size: (f32, f32)) {
        let k = (size.1 / 1080.0).max(0.45);
        let show = 1.0 - (self.gone.unwrap_or(0.0) / GOES).clamp(0.0, 1.0);
        let c = |c, a: f32| see(c, a * show);
        out.push(UiShape::panel(0.0, 0.0, size.0, size.1, 0.0, c(INK, 1.0)));
        // The name comes together as things arrive.
        let big = 96.0 * k;
        let long = width("MARGINS", big);
        let y = size.1 * 0.5 - 120.0 * k;
        let loose = (1.0 - self.shown).powf(1.4) * 90.0 * k + 1.2 * k + (1.0 - show) * 120.0 * k;
        scatter(out, "MARGINS", (size.0 - long) * 0.5, y, big, c(WHITE, 1.0), loose, self.since * 0.8);
        if let Some(clubs) = self.clubs {
            let s = 26.0 * k;
            for (i, club) in clubs.into_iter().enumerate() {
                let Some(club) = CLUBS.get(club as usize) else { continue };
                let w = width(&club.name, s);
                let x = if i == 0 { size.0 * 0.5 - 60.0 * k - w } else { size.0 * 0.5 + 60.0 * k };
                write(out, &club.name, x, y - 96.0 * k, s, c(WHITE, 1.0));
                out.push(UiShape::line([x, y - 54.0 * k], [x + w, y - 54.0 * k], 5.0 * k, c(club.color, 1.0)));
            }
            write(out, "VS", (size.0 - width("VS", s)) * 0.5, y - 96.0 * k, s, c(AMBER, 1.0));
        }
        // A field from goal line to goal line, and how far it has come.
        let (a, z) = (size.0 * 0.5 - 330.0 * k, size.0 * 0.5 + 330.0 * k);
        let y = size.1 * 0.5 + 60.0 * k;
        out.push(UiShape::line([a, y], [z, y], 4.0 * k, c(WHITE, 0.22)));
        for i in 0..=20 {
            let x = a + (z - a) * i as f32 / 20.0;
            let h = if i % 10 == 0 { 15.0 } else if i % 2 == 0 { 9.0 } else { 5.0 } * k;
            let there = i as f32 / 20.0 <= self.shown + 0.004;
            out.push(UiShape::line([x, y - h], [x, y + h], 3.0 * k, c(if there { AMBER } else { WHITE }, if there { 1.0 } else { 0.30 })));
        }
        let at = a + (z - a) * self.shown.min(1.0);
        out.push(UiShape::line([a, y], [at, y], 4.0 * k, c(AMBER, 1.0)));
        out.push(UiShape::line([at - 7.0 * k, y], [at + 7.0 * k, y], 17.0 * k, c(WHITE, 1.0)));
        let s = 15.0 * k;
        let tip = TIPS[self.tip];
        write(out, tip, (size.0 - width(tip, s)) * 0.5, y + 62.0 * k, s, c(WHITE, 0.75));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn it_waits_until_everything_is_there() {
        let mut l = Load::new(None, 0.0, 0);
        let dt = 1.0 / 60.0;
        for _ in 0..200 {
            assert!(!l.look(0, dt), "the scene isn't there yet");
        }
        l.got = true;
        for left in (1..60).rev() {
            assert!(!l.look(left, dt));
        }
        // (Something more turns up.)
        assert!(!l.look(0, dt) && !l.look(3, dt));
        let n = (1..100).find(|_| l.look(0, dt)).unwrap();
        assert_eq!(n, CALM);
        assert!(l.over());
        assert!((1..200).any(|_| !l.goes(dt)));
    }
}
