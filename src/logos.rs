//! The clubs' logos, drawn from `clubs/clubs.json` as `clubs/draw.js` draws them: a light edge, a dark one, then their
//! layers. In a box of 200 by 200.

use crate::canvas::{Canvas, Mask, color, path};
use crate::forge::Rgb;
use glam::{Affine2, Vec2};
use std::sync::LazyLock;

struct Layer {
    color: Rgb,
    /// How wide, if it is only a line.
    line: f32,
    ways: Vec<(Vec<Vec2>, bool)>,
}

struct Logo {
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
            Layer { color: of(l["fill"].as_str().unwrap_or("light")), line: l["stroke"].as_f64().unwrap_or(0.0) as f32, ways }
        }).collect();
        Logo { turn: c["logo"]["turn"].as_f64().unwrap_or(0.0) as f32, light: of("light"), dark: of("dark"), layers }
    }).collect()
});

/// Where the box goes on a canvas: its corner, and how large it is.
fn place(l: &Logo, at: Vec2, size: f32) -> Affine2 {
    let mid = Vec2::splat(100.0);
    Affine2::from_translation(at) * Affine2::from_scale(Vec2::splat(size / 200.0)) * Affine2::from_translation(mid) * Affine2::from_scale(Vec2::splat(0.88)) * Affine2::from_angle(l.turn.to_radians()) * Affine2::from_translation(-mid)
}

/// What is painted one after the other, in which colour.
fn layers(c: &mut Canvas, club: usize, at: Vec2, size: f32) -> Vec<(Rgb, Mask)> {
    let l = &LOGOS[club % LOGOS.len()];
    let was = std::mem::replace(&mut c.to, place(l, at, size));
    let rings = |x: &Layer| x.ways.iter().map(|w| w.0.clone()).collect::<Vec<_>>();
    let mut out = Vec::new();
    for (hue, more) in [(l.light, 20.0), (l.dark, 10.0)] {
        for x in &l.layers {
            if x.line == 0.0 {
                out.push((hue, c.inside(&rings(x))));
            }
            out.extend(x.ways.iter().map(|(w, z)| (hue, c.wire(w, more + x.line, *z || x.line == 0.0))));
        }
    }
    for x in &l.layers {
        if x.line == 0.0 {
            // (Each closed way counts by itself.)
            out.push((x.color, c.inside(&rings(x))));
        } else {
            out.extend(x.ways.iter().map(|(w, z)| (x.color, c.wire(w, x.line, *z))));
        }
    }
    c.to = was;
    out
}

pub fn draw(c: &mut Canvas, club: usize, at: Vec2, size: f32) {
    for (hue, m) in layers(c, club, at, size) {
        c.paint(&m, color(hue));
    }
}

/// The logo in flat colours: how much of each dot of a box of `n` by `n` is which. Laid over each other in this order
/// they are the logo.
pub fn flat(club: usize, n: usize) -> Vec<(Rgb, Vec<u8>)> {
    let mut c = Canvas::new(n, n);
    let mut out: Vec<(Rgb, Vec<u8>)> = Vec::new();
    for (hue, m) in layers(&mut c, club, Vec2::ZERO, n as f32) {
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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_logo_in_layers_is_the_logo() {
        for club in 0..8 {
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
