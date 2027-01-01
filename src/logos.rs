//! The clubs' logos, drawn from `clubs/clubs.json` as `clubs/draw.js` draws them: a light edge, a dark one, then their
//! layers. In a box of 200 by 200. A club without one gets a [`crest`]: a shield in its two colours, and its short name
//! large across it.

use crate::canvas::{Canvas, Mask, color, path};
use crate::forge::Rgb;
use crate::stage::CLUBS;
use glam::{Affine2, Vec2};
use std::sync::LazyLock;

pub(crate) struct Layer {
    pub color: Rgb,
    /// How wide, if it is only a line.
    pub line: f32,
    pub ways: Vec<(Vec<Vec2>, bool)>,
    /// Only what lies on the first layer.
    pub within: bool,
}

pub struct Logo {
    pub(crate) turn: f32,
    pub(crate) light: Rgb,
    pub(crate) dark: Rgb,
    pub(crate) layers: Vec<Layer>,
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

/// What a club without a logo has ([`crate::marks::crest`]).
pub fn crest(first: Rgb, second: Rgb, light: Rgb, dark: Rgb, text: &str, k: usize) -> Logo {
    crate::marks::logo(&crate::marks::crest(text, (k % crate::marks::CRESTS as usize) as u16), &[first, second, light, dark])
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
    one_by_one(layers(&mut c, l, Vec2::ZERO, n as f32), n)
}
/// Masks one after the other as whole pictures, those of one colour that follow each other as one.
pub(crate) fn one_by_one(all: Vec<(Rgb, Mask)>, n: usize) -> Vec<(Rgb, Vec<u8>)> {
    let mut out: Vec<(Rgb, Vec<u8>)> = Vec::new();
    for (hue, m) in all {
        let a = m.bytes(n);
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
        let ways = crate::marks::lines(&CLUBS[club].short, 0, 82.0, 176.0, Vec2::splat(100.0));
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
