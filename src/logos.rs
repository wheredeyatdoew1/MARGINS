//! The clubs' logos, drawn from `clubs/clubs.json` as `clubs/draw.js` draws them: a light edge, a dark one, then their
//! layers. In a box of 200 by 200. A club without one gets a [`crest`]: a shield in its two colours, and its short name
//! large across it.

use crate::canvas::{Canvas, Mask, bow, color, path};
use crate::forge::Rgb;
use crate::stage::CLUBS;
use glam::{Affine2, Vec2};
use std::sync::LazyLock;

struct Layer {
    color: Rgb,
    /// How wide, if it is only a line.
    line: f32,
    ways: Vec<(Vec<Vec2>, bool)>,
    /// Only what lies on the first layer.
    within: bool,
}

pub struct Logo {
    turn: f32,
    light: Rgb,
    dark: Rgb,
    layers: Vec<Layer>,
}

static LOGOS: LazyLock<Vec<Logo>> = LazyLock::new(|| {
    let v: serde_json::Value = serde_json::from_str(include_str!("../clubs/clubs.json")).unwrap_or_default();
    v["clubs"].as_array().into_iter().flatten().map(|c| {
        let of = |k: &str| {
            let n = c["colors"][k].as_str().and_then(|s| u32::from_str_radix(s.trim_start_matches('#'), 16).ok()).unwrap_or(0xffffff);
            [(n >> 16) as u8, (n >> 8) as u8, n as u8]
        };
        let layers = c["logo"]["layers"].as_array().into_iter().flatten().map(|l| {
            let mut ways = path(l["d"].as_str().unwrap_or(""));
            if l["mirror"] == true {
                let other: Vec<_> = ways.iter().map(|(w, z)| (w.iter().map(|p| Vec2::new(200.0 - p.x, p.y)).collect(), *z)).collect();
                ways.extend(other);
            }
            Layer { color: of(l["fill"].as_str().unwrap_or("light")), line: l["stroke"].as_f64().unwrap_or(0.0) as f32, ways, within: false }
        }).collect::<Vec<_>>();
        if layers.is_empty() {
            let id = c["id"].as_str().unwrap_or("");
            return crest(of("primary"), of("secondary"), of("light"), of("dark"), c["short"].as_str().unwrap_or("?"), shape(id));
        }
        Logo { turn: c["logo"]["turn"].as_f64().unwrap_or(0.0) as f32, light: of("light"), dark: of("dark"), layers }
    }).collect()
});

/// A word as closed lines, its middle at (100, 100): as high as `high`, but no wider than `room`.
fn word(text: &str, high: f32, room: f32) -> Vec<(Vec<Vec2>, bool)> {
    use ab_glyph::{Font, FontRef, OutlineCurve};
    let font = FontRef::try_from_slice(include_bytes!("../fonts/Anton-Regular.ttf")).expect("a typeface of its own");
    let cap = font.outline(font.glyph_id('H')).map_or(1.0, |o| o.bounds.height().abs());
    let (mut ways, mut x): (Vec<(Vec<Vec2>, bool)>, f32) = (Vec::new(), 0.0);
    for c in text.chars() {
        let g = font.glyph_id(c);
        let at = |p: ab_glyph::Point| Vec2::new(x + p.x, cap * 0.5 - p.y);
        let mut last = Vec2::NAN;
        for o in font.outline(g).into_iter().flat_map(|o| o.curves) {
            let (a, by, b) = match o {
                OutlineCurve::Line(a, b) => (at(a), vec![], at(b)),
                OutlineCurve::Quad(a, c, b) => (at(a), vec![at(c)], at(b)),
                OutlineCurve::Cubic(a, c, d, b) => (at(a), vec![at(c), at(d)], at(b)),
            };
            if (a - last).length() > 0.5 || last.is_nan() {
                ways.push((vec![a], true));
            }
            let Some(w) = ways.last_mut() else { continue };
            if by.is_empty() { w.0.push(b) } else { w.0.extend(bow(a, &by, b)) }
            last = b;
        }
        x += font.h_advance_unscaled(g) + cap * 0.045;
    }
    let (lo, hi) = ways.iter().flat_map(|w| &w.0).fold((f32::MAX, f32::MIN), |(a, b), p| (a.min(p.x), b.max(p.x)));
    let k = (high / cap).min(room / (hi - lo).max(1.0));
    ways.iter_mut().for_each(|w| w.0.iter_mut().for_each(|p| *p = Vec2::new((p.x - (lo + hi) * 0.5) * k + 100.0, p.y * k + 100.0)));
    ways
}

/// Halves of shields: down their right side from the top of the middle to its foot.
const SHIELDS: [&str; 6] = [
    "M100 6H176V104C176 150 142 178 100 196",
    "M100 8C124 8 142 18 178 12C186 60 184 128 156 160C140 178 122 184 100 196",
    "M100 2L182 40V160L100 198",
    "M100 4C156 4 192 46 192 100C192 154 156 196 100 196",
    "M100 22L128 4H180V120L100 198",
    "M100 4C120 22 146 28 178 24V112C178 152 150 176 100 196",
];

/// How far the letters of a crest stay from its outline: its rim, their own edge and a little air.
const EDGE: f32 = 6.5 + 4.5 + 3.0;

/// How far a shield reaches to its side at a height.
fn shield_half(ring: &[Vec2], y: f32) -> f32 {
    (0..ring.len()).filter_map(|i| {
        let (a, b) = (ring[i], ring[(i + 1) % ring.len()]);
        ((a.y > y) != (b.y > y)).then(|| (a.x + (y - a.y) / (b.y - a.y) * (b.x - a.x) - 100.0).abs())
    }).fold(0.0, f32::max)
}

/// What a club without a logo has: `k` says which shield it is, and how it is divided.
pub fn crest(first: Rgb, second: Rgb, light: Rgb, dark: Rgb, text: &str, k: usize) -> Logo {
    let mut shield = path(SHIELDS[k % SHIELDS.len()])[0].0.clone();
    let other: Vec<Vec2> = shield.iter().rev().filter(|p| p.x > 100.5).map(|p| Vec2::new(200.0 - p.x, p.y)).collect();
    shield.extend(other);
    let part = |d: &str| Layer { color: second, line: 0.0, ways: path(d), within: true };
    let parts = part([
        // Halves, a sash, chevrons, a chief and a foot, pales, quarters, rays.
        "M100 0H200V200H100Z",
        "M-10 40L40 -10L210 160L160 210Z",
        "M0 40L100 -30L200 40V8L100 -62L0 8ZM0 214L100 144L200 214V178L100 108L0 178ZM0 88L100 18L200 88V62L100 -8L0 62Z",
        "M0 0H200V34H0ZM0 166H200V200H0Z",
        "M22 0H52V200H22ZM85 0H115V200H85ZM148 0H178V200H148Z",
        "M100 0H200V100H100ZM0 100H100V200H0Z",
        "M100 100L70 -20H130ZM100 100L220 30V-30L170 -20ZM100 100L-20 30V-30L30 -20ZM100 100L70 220H130ZM100 100L220 170V230L170 220ZM100 100L-20 170V230L30 220Z",
    ][k / SHIELDS.len() % 7]);
    let whole = Layer { color: first, line: 0.0, ways: vec![(shield.clone(), true)], within: false };
    let rim = Layer { color: second, line: 13.0, ways: vec![(shield, true)], within: true };
    // (All of the word lies inside, clear of the rim: as large as that allows.)
    let half = |y: f32| shield_half(&whole.ways[0].0, y);
    let short = (0..40).map(|i| 78.0 - i as f32 * 1.5).find_map(|high| {
        let room = 2.0 * ((0..=8).map(|k| half(100.0 + high * (k as f32 / 8.0 - 0.5))).fold(f32::MAX, f32::min) - EDGE);
        let w = word(text, high, 999.0);
        let wide = w.iter().flat_map(|w| &w.0).map(|p| (p.x - 100.0).abs()).fold(0.0, f32::max) * 2.0;
        (wide <= room).then_some(w)
    }).unwrap_or_else(|| word(text, 24.0, 90.0));
    let back = Layer { color: dark, line: 9.0, ways: short.clone(), within: false };
    let front = Layer { color: light, line: 0.0, ways: short, within: false };
    Logo { turn: 0.0, light, dark, layers: vec![whole, parts, rim, back, front] }
}

/// Where the box goes on a canvas: its corner, and how large it is.
fn place(l: &Logo, at: Vec2, size: f32) -> Affine2 {
    let mid = Vec2::splat(100.0);
    Affine2::from_translation(at) * Affine2::from_scale(Vec2::splat(size / 200.0)) * Affine2::from_translation(mid) * Affine2::from_scale(Vec2::splat(0.88)) * Affine2::from_angle(l.turn.to_radians()) * Affine2::from_translation(-mid)
}

/// What is painted one after the other, in which colour.
fn layers(c: &mut Canvas, l: &Logo, at: Vec2, size: f32) -> Vec<(Rgb, Mask)> {
    let was = std::mem::replace(&mut c.to, place(l, at, size));
    let rings = |x: &Layer| x.ways.iter().map(|w| w.0.clone()).collect::<Vec<_>>();
    let mut out = Vec::new();
    for (hue, more) in [(l.light, 20.0), (l.dark, 10.0)] {
        for x in l.layers.iter().filter(|x| !x.within) {
            if x.line == 0.0 {
                out.push((hue, c.inside(&rings(x))));
            }
            out.extend(x.ways.iter().map(|(w, z)| (hue, c.wire(w, more + x.line, *z || x.line == 0.0))));
        }
    }
    let whole = l.layers.iter().any(|x| x.within).then(|| c.inside(&rings(&l.layers[0])));
    for x in &l.layers {
        // (Each closed way counts by itself.)
        let list: Vec<Mask> = if x.line == 0.0 { vec![c.inside(&rings(x))] } else { x.ways.iter().map(|(w, z)| c.wire(w, x.line, *z)).collect() };
        out.extend(list.into_iter().map(|m| (x.color, match &whole { Some(w) if x.within => m.both(w), _ => m })));
    }
    c.to = was;
    out
}

/// The sign of a club, whichever it has now ([`crate::brand`]).
pub fn draw(c: &mut Canvas, club: usize, at: Vec2, size: f32) {
    if !crate::brand::draw(c, club % LOGOS.len(), at, size) {
        paints(c, &LOGOS[club % LOGOS.len()], at, size);
    }
}
/// The light and the dark colour around a club's sign.
pub fn edges(club: usize) -> (Rgb, Rgb) {
    let l = &LOGOS[club % LOGOS.len()];
    (l.light, l.dark)
}
/// The sign a club has from the start.
pub fn came_with(club: usize) -> &'static Logo {
    &LOGOS[club % LOGOS.len()]
}
/// Which shield a club has from the start.
pub fn shape(id: &str) -> usize {
    id.bytes().fold(7, |h, b| h * 31 % 9973 + b as usize)
}
pub fn paints(c: &mut Canvas, l: &Logo, at: Vec2, size: f32) {
    for (hue, m) in layers(c, l, at, size) {
        c.paint(&m, color(hue));
    }
}

/// The logo in flat colours: how much of each dot of a box of `n` by `n` is which. Laid over each other in this order
/// they are the logo.
pub fn flat(club: usize, n: usize) -> Vec<(Rgb, Vec<u8>)> {
    crate::brand::flat(club % LOGOS.len(), n).unwrap_or_else(|| flat_of(&LOGOS[club % LOGOS.len()], n))
}
pub fn flat_of(l: &Logo, n: usize) -> Vec<(Rgb, Vec<u8>)> {
    let mut c = Canvas::new(n, n);
    let mut out: Vec<(Rgb, Vec<u8>)> = Vec::new();
    for (hue, m) in layers(&mut c, l, Vec2::ZERO, n as f32) {
        let mut one = Canvas::new(n, n);
        one.paint(&m, [1.0; 3]);
        let a: Vec<u8> = one.rgba().as_chunks::<4>().0.iter().map(|p| p[3]).collect();
        match out.last_mut() {
            Some((h, b)) if *h == hue => b.iter_mut().zip(a).for_each(|(b, a)| *b = 255 - ((255 - *b as u32) * (255 - a as u32) / 255) as u8),
            _ => out.push((hue, a)),
        }
    }
    out
}

/// The second image of figures and signs (`forge::SHEETS`): the figures out of the first one, then the signs of the clubs
/// from the ninth on and their short names, written like the figures: red where they are filled, less so in their edge.
pub fn sheet(first: &[u8], n: usize) -> Vec<u8> {
    sheet_of(first, n, (8..LOGOS.len()).map(|club| (club, 2 + club, 26 + club)))
}
/// The same with these clubs on it: each with the cells its sign and its letters go to.
pub fn sheet_of(first: &[u8], n: usize, clubs: impl Iterator<Item = (usize, usize, usize)>) -> Vec<u8> {
    const HUGE: f32 = 200.0;
    let one = n / 8;
    // Everybody's on threads of their own, a cell at a time. (Not on hands that help each other out: whoever has this drawn
    // keeps others waiting, and they would wait for one another.)
    let clubs: Vec<(usize, usize, usize)> = clubs.collect();
    let next = std::sync::atomic::AtomicUsize::new(0);
    let of = |club: usize| {
        let mut c = Canvas::new(one, one);
        // (A little smaller than its cell: nothing of it reaches the next one.)
        draw(&mut c, club, Vec2::splat(one as f32 * 0.02), one as f32 * 0.96);
        let sign = c.rgba();
        let mut c = Canvas::new(one, one);
        c.to = Affine2::from_scale(Vec2::splat(one as f32 / HUGE));
        let ways = word(&CLUBS[club].short, 82.0, 176.0);
        for (w, _) in &ways {
            let m = c.wire(w, 9.0, true);
            c.paint(&m, [0.0; 3]);
        }
        let m = c.inside(&ways.into_iter().map(|w| w.0).collect::<Vec<_>>());
        c.paint(&m, [1.0; 3]);
        [sign, c.rgba()]
    };
    let hands = std::thread::available_parallelism().map_or(2, |n| n.get()).clamp(1, 8).min(clubs.len().max(1));
    let done: Vec<(usize, Vec<u8>)> = std::thread::scope(|s| {
        let all: Vec<_> = (0..hands).map(|_| s.spawn(|| {
            let mut own = Vec::new();
            while let Some(c) = clubs.get(next.fetch_add(1, std::sync::atomic::Ordering::Relaxed)) {
                own.push((*c, of(c.0)));
            }
            own
        })).collect();
        all.into_iter().flat_map(|h| h.join().unwrap_or_default()).flat_map(|((_, a, b), [x, y])| [(a, x), (b, y)]).collect()
    });
    let mut out = vec![0u8; n * n * 4];
    for (k, px) in &done {
        let (x, y) = (k % 8 * one, k / 8 * one);
        for row in 0..one {
            out[((y + row) * n + x) * 4..][..one * 4].copy_from_slice(&px[row * one * 4..][..one * 4]);
        }
    }
    for k in 0..10 {
        let (x, y) = (k % 8 * one, k / 8 * one);
        for row in y..y + one {
            let at = (row * n + x) * 4;
            out[at..at + one * 4].copy_from_slice(&first[at..at + one * 4]);
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The letters of every crest lie inside its shield, whichever shield it is and however wide they are.
    #[test]
    fn letters_stay_inside_their_crest() {
        for text in ["OWL", "CRN", "MMW", "WWWW", "A", "IL"] {
            for k in 0..SHIELDS.len() {
                let l = crest([1; 3], [2; 3], [3; 3], [4; 3], text, k);
                let ring = &l.layers[0].ways[0].0;
                for p in l.layers[4].ways.iter().flat_map(|w| &w.0) {
                    assert!((p.x - 100.0).abs() + 10.0 < shield_half(ring, p.y), "{text} on {k}: {p}");
                }
            }
        }
    }

    #[test]
    fn a_logo_in_layers_is_the_logo() {
        for club in 0..LOGOS.len() {
            let n = 96;
            let mut c = Canvas::new(n, n);
            draw(&mut c, club, Vec2::ZERO, n as f32);
            let whole = c.rgba();
            let covered = whole.as_chunks::<4>().0.iter().filter(|p| p[3] > 128).count();
            assert!((n * n / 5..n * n).contains(&covered), "{club}: {covered}");
            let mut d = Canvas::new(n, n);
            for (hue, a) in flat(club, n) {
                for (i, a) in a.iter().enumerate() {
                    let h = color(hue);
                    d.over(i % n, i / n, [h[0], h[1], h[2], *a as f32 / 255.0]);
                }
            }
            let far = whole.as_chunks::<4>().0.iter().zip(d.rgba().as_chunks::<4>().0.iter()).filter(|(a, b)| a[3] > 200 && (0..3).any(|k| (a[k] as i32 - b[k] as i32).abs() > 24)).count();
            assert!(far < 40, "{club}: {far}");
        }
    }
}
