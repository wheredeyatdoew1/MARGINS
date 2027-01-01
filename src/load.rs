//! What is on the screen while something is loaded: it goes once the scene, its meshes, its pictures, its shaders and the
//! pilots are all there, and not before.

use crate::kit::{BONE, Face, INK, LIT, LINE, Out, bands, barcode, center, chance, clip, dashes, logo, logo_to_left, decode, fine, mid, plus, rect, right, ruler, see, slips, wide, write};
use margins::stage::CLUBS;

/// So many pictures in a row have to come out with nothing left to wait for.
const CALM: u32 = 5;
/// How long it takes to go (s).
const GOES: f32 = 0.62;
/// Nothing has arrived for so long (s): nothing more will.
const NOTHING_COMES: f32 = 15.0;
const FOR_EVER: f32 = 300.0;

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
    /// How much there was to wait for last time, and how long that hasn't changed (s).
    last: usize,
    stuck: f32,
    /// Everything is there: so long since.
    gone: Option<f32>,
    tip: usize,
}

impl Load {
    /// `least`: it stays so long at any rate (s), so that nobody sees it flicker.
    pub fn new(clubs: Option<[u32; 2]>, least: f32, tip: usize) -> Load {
        Load { clubs, got: false, calm: 0, most: 1, done: 0.0, shown: 0.0, since: 0.0, least, last: usize::MAX, stuck: 0.0, gone: None, tip: tip % TIPS.len() }
    }

    /// A picture has come out behind it, with so much still on its way, `paints`: and the shaders that draw it too. True:
    /// all of it is there now.
    pub fn look(&mut self, left: usize, paints: bool, dt: f32) -> bool {
        self.stuck = if left == self.last && !paints { self.stuck + dt.min(0.1) } else { 0.0 };
        self.last = left;
        let left = left + paints as usize;
        // (A long step is the loading itself, not time that somebody watched.)
        self.since += dt.min(0.1);
        self.most = self.most.max(left);
        self.done = if self.got { 0.4 + 0.6 * (1.0 - left as f32 / self.most as f32) } else { 0.4 * (1.0 - (-self.since / 1.1).exp()) }.max(self.done);
        // (As long as anything still arrives it waits, however long that takes: until then it would be plain colours and
        // coarse pictures. A card too small for all of it isn't waited for forever, and no shader takes minutes.)
        self.calm = if self.got && (left == 0 || self.stuck > NOTHING_COMES || self.since > FOR_EVER) { self.calm + 1 } else { 0 };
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

    /// Only from one screen to the next, not to a match.
    pub fn brief(&self) -> bool {
        self.clubs.is_none()
    }

    /// How much of it is there, as it is shown (0 to 1).
    pub fn full(&self) -> f32 {
        self.shown.min(1.0)
    }

    pub fn over(&self) -> bool {
        self.gone.is_some()
    }

    pub fn draw(&self, out: &mut Out, size: (f32, f32)) {
        let k = crate::ui::scale(size);
        let gone = self.gone.map_or(-1.0, |g| g / GOES);
        let from = out.len();
        // Full, it turns over once: black on the colour.
        let flash = self.gone.is_some();
        let (back, ink) = if flash { (LIT, INK) } else { (INK, LIT) };
        rect(out, 0.0, 0.0, size.0, size.1, see(back, 1.0));
        if !flash {
            // Fine lines from top to bottom that move apart as things arrive.
            let n = 28;
            for i in 0..n {
                let u = (i as f32 + 0.5) / n as f32;
                let x = size.0 * (0.5 + (u - 0.5) * (0.35 + 0.65 * self.shown));
                rect(out, x, 0.0, fine(k), size.1, see(LINE, if i % 4 == 0 { 0.55 } else { 0.28 }));
            }
        }
        // The two colours come in from the edges and run out towards the middle.
        for (i, c) in self.clubs.into_iter().flatten().enumerate().filter(|_| !flash) {
            let hue = margins::brand::hues(c as usize)[0];
            let come = 1.0 - (1.0 - (self.since / 1.1).clamp(0.0, 1.0)).powi(3);
            let long = size.0 * 0.40 * come;
            let n = (long / (6.0 * k)).ceil().max(1.0) as usize;
            for j in 0..n {
                let (a, b) = ((long * j as f32 / n as f32).round(), (long * (j + 1) as f32 / n as f32).round());
                let u = 1.0 - (j as f32 + 0.5) / n as f32;
                rect(out, if i == 0 { a } else { size.0 - b }, 0.0, b - a, size.1, see(hue, 0.92 * u * u * (3.0 - 2.0 * u)));
            }
        }
        // The name as an outline that fills from the left.
        let t = Face::Big.at(236.0 * k);
        let long = wide(t, "MARGINS");
        let (x, y) = (((size.0 - long) * 0.5).round(), (size.1 * 0.5 - 150.0 * k).round());
        if !flash {
            rect(out, x - 26.0 * k, y - 26.0 * k, long + 52.0 * k, t.high + 52.0 * k, see(INK, 1.0));
            write(out, Face::Hollow.at(236.0 * k), "MARGINS", x, y, see(LIT, 0.8));
        }
        let n = out.len();
        write(out, t, "MARGINS", x, y, see(ink, 1.0));
        if !flash {
            // (In steps, as if something let go each time.)
            let full = (self.shown * 24.0).floor() / 24.0;
            clip(out, n, [x - 40.0 * k, 0.0, x + long * full, size.1]);
        }
        slips(out, n, [x, y, long, t.high], if self.since < 0.25 || (self.since * 0.7).fract() < 0.06 { 24.0 * k } else { 0.0 }, (self.since * 24.0) as u32);
        // Who plays: each of them out of its own side of the screen, in its colour, facing the other.
        if let Some(clubs) = self.clubs {
            let own = Face::Wide.at(30.0 * k);
            for (i, c) in clubs.into_iter().enumerate() {
                let Some(club) = CLUBS.get(c as usize) else { continue };
                let left = i == 0;
                let come = 1.0 - (1.0 - (self.since / 0.85).clamp(0.0, 1.0)).powi(4);
                let big = (size.1 * 0.46).min(size.0 * 0.24).round();
                let cx = -big * 0.6 + (big * 0.6 + big * 0.62) * come;
                let cx = if left { cx } else { size.0 - cx };
                (if left { logo } else { logo_to_left })(out, c as u8, cx, size.1 * 0.5, big, 1.0);
                let ty = size.1 * 0.5 + big * 0.60 + 14.0 * k;
                let t = crate::kit::fit(own, &club.name, big * 1.1);
                let small = Face::Mono.at(14.0 * k);
                let edge = if left { cx - big * 0.5 } else { cx + big * 0.5 };
                for (f, text, dy) in [(small, &club.town, 0.0), (t, &club.name, 30.0 * k)] {
                    if left { mid(out, f, text, edge, ty + dy, see(ink, 1.0)); } else { right(out, f, text, edge, ty + dy, see(ink, 1.0)); }
                }
            }
        }
        // From goal line to goal line, and how far it has come.
        let y = y + t.high + 64.0 * k;
        let u = self.shown.min(1.0);
        ruler(out, x, y, long, 22.0 * k, 50, fine(k), see(if flash { INK } else { BONE }, 0.45));
        rect(out, x, y + 26.0 * k, long * u, 8.0 * k, see(ink, 1.0));
        let small = Face::Bold.at(13.0 * k);
        mid(out, small, if self.shown < 0.995 { "LOADING" } else { "READY" }, x, y + 62.0 * k, see(ink, 1.0));
        right(out, small, &format!("{:03}%", (u * 100.0).round()), x + long, y + 62.0 * k, see(ink, 1.0));
        let tip = TIPS[self.tip];
        center(out, Face::Mono.at(14.0 * k), &decode(tip, self.since - 0.25), size.0 * 0.5, y + 118.0 * k, see(if flash { INK } else { BONE }, 1.0));
        barcode(out, 44.0 * k, size.1 - 74.0 * k, 190.0 * k, 30.0 * k, self.tip as u32 + 11, see(ink, 1.0));
        // (Whoever ships NVIDIA's files names it where the game starts: its own words, on their own.)
        if crate::dlss::aboard() {
            center(out, small, "NVIDIA RTX\u{2122}", size.0 * 0.5, size.1 - 59.0 * k, see(ink, 1.0));
        }
        right(out, small, "MARGINS / RUSSET", size.0 - 44.0 * k, size.1 - 59.0 * k, see(ink, 1.0));
        for (x, y) in [(44.0, 44.0), (size.0 / k - 44.0, 44.0)] {
            plus(out, x * k, y * k, 12.0 * k, 2.0 * k, see(ink, 1.0));
        }
        // It goes in bands, and what is left of them in dashes.
        if gone > 0.36 {
            let u = (gone - 0.36) / 0.64;
            let n = 9;
            let band = size.1 / n as f32;
            if u < 0.35 {
                bands(out, from, (0..n).filter(|i| chance(*i, 77) > u * 1.7).map(|i| (i as f32 * band, (i + 1) as f32 * band, if chance(i, 78) > 0.7 { 0.05 * size.0 } else { 0.0 })));
            } else {
                out.truncate(from);
                dashes(out, from, [0.0, 0.0, size.0, size.1], 0.25 + 0.80 * (u - 0.35) / 0.65, 13.0 * k, LIT);
            }
        }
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
            assert!(!l.look(0, false, dt), "the scene isn't there yet");
        }
        l.got = true;
        for left in (1..60).rev() {
            assert!(!l.look(left, false, dt));
        }
        // (Something more turns up.)
        assert!(!l.look(0, false, dt) && !l.look(3, false, dt));
        let n = (1..100).find(|_| l.look(0, false, dt)).unwrap();
        assert_eq!(n, CALM);
        assert!(l.over());
        assert!((1..200).any(|_| !l.goes(dt)));
    }

    #[test]
    fn shaders_are_waited_for_and_what_never_comes_is_not() {
        let dt = 0.1;
        let mut l = Load::new(None, 0.0, 0);
        l.got = true;
        // (Two minutes of shaders, with every picture there or not.)
        assert!((0..1200).all(|i| !l.look(i % 2, true, dt)));
        assert!((0..CALM).any(|_| l.look(0, false, dt)));
        // (Slowly, but it does arrive.)
        let mut l = Load::new(None, 0.0, 0);
        l.got = true;
        assert!((0..1000).all(|i| !l.look(20 - i / 50, false, dt)));
        // (No room for the last seven.)
        let n = (0..1000).find(|_| l.look(7, false, dt)).unwrap();
        assert!((140..170).contains(&n), "{n}");
    }
}
