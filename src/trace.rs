//! Turns a picture into shapes: its few colours, and where each of them goes, as lines that stay sharp at any size. Kept as
//! an SVG file that any drawing program can open.

use crate::canvas::{Canvas, Mask, path};
use crate::forge::Rgb;
use glam::Vec2;
use rayon::prelude::*;
use std::fmt::Write;

/// It is worked out on so many dots each way, and drawn in a box of the same size.
pub(crate) const N: usize = 900;
/// How few and how many colours it can have.
pub const COLORS: [u8; 2] = [2, 16];

/// A picture as shapes, each laid over those before it.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct Drawn {
    pub layers: Vec<(Rgb, Vec<Vec<Vec2>>)>,
    /// What else there is to each of them (empty: nothing), and what those that stay within something lie on.
    pub how: Vec<How>,
    pub first: Vec<Vec<Vec2>>,
}
/// A line in the same colour round a layer, so wide; and whether it shows only on what [`Drawn::first`] says.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct How {
    pub line: f32,
    pub inside: bool,
    /// Only that line.
    pub hollow: bool,
}

type Dot = [f32; 4];

/// The picture on `N` by `N` dots, colours times how much there is of them.
fn spread(n: usize, px: &[u8]) -> Vec<Dot> {
    let at = |x: usize, y: usize| -> Dot {
        let p = &px[(y * n + x) * 4..][..4];
        let a = p[3] as f32 / 255.0;
        [p[0] as f32 / 255.0 * a, p[1] as f32 / 255.0 * a, p[2] as f32 / 255.0 * a, a]
    };
    let k = n as f32 / N as f32;
    (0..N).into_par_iter().flat_map_iter(|y| (0..N).map(move |x| (x, y))).map(|(x, y)| {
        let mut s = [0.0f32; 4];
        if k > 1.0 {
            // The mean of what lies under it.
            let of = |x: usize| (x * n / N, ((x + 1) * n).div_ceil(N).min(n));
            let ((x0, x1), (y0, y1)) = (of(x), of(y));
            for v in y0..y1 {
                for u in x0..x1 {
                    let d = at(u, v);
                    (0..4).for_each(|i| s[i] += d[i]);
                }
            }
            return s.map(|x| x / ((x1 - x0) * (y1 - y0)) as f32);
        }
        // Between the four around it.
        let (u, v) = (((x as f32 + 0.5) * k - 0.5).max(0.0), ((y as f32 + 0.5) * k - 0.5).max(0.0));
        let (x0, y0) = (u as usize, v as usize);
        for (dx, dy) in [(0, 0), (1, 0), (0, 1), (1, 1)] {
            let w = (if dx == 1 { u.fract() } else { 1.0 - u.fract() }) * if dy == 1 { v.fract() } else { 1.0 - v.fract() };
            let d = at((x0 + dx).min(n - 1), (y0 + dy).min(n - 1));
            (0..4).for_each(|i| s[i] += w * d[i]);
        }
        s
    }).collect()
}

fn far(a: &[f32; 3], b: &[f32; 3]) -> f32 {
    // (Green counts most to the eye, blue least.)
    0.9 * (a[0] - b[0]).powi(2) + 1.5 * (a[1] - b[1]).powi(2) + 0.6 * (a[2] - b[2]).powi(2)
}
fn nearest(inks: &[[f32; 3]], c: &[f32; 3]) -> (usize, f32) {
    inks.iter().enumerate().map(|(k, i)| (k, far(i, c))).min_by(|a, b| a.1.total_cmp(&b.1)).unwrap_or((0, 9.0))
}

/// Its colours, no more than `most`: what there is a good deal of, and whatever is unlike all of that.
fn inks(calm: &[[f32; 3]], most: usize) -> Vec<[f32; 3]> {
    let some: Vec<[f32; 3]> = calm.iter().step_by((calm.len() / 12000).max(1)).copied().collect();
    let mut inks: Vec<[f32; 3]> = Vec::new();
    let mut gone: Vec<f32> = vec![9.0; some.len()];
    let least = (some.len() / 700).max(2);
    while inks.len() < most {
        // (One dot of a colour is a flaw: there has to be some of it.)
        let mut by: Vec<usize> = (0..some.len()).collect();
        by.sort_by(|a, b| gone[*b].total_cmp(&gone[*a]));
        let Some(next) = by.iter().take(200).map(|i| some[*i]).find(|c| some.iter().filter(|s| far(s, c) < 0.004).count() >= least) else { break };
        if nearest(&inks, &next).1 < 0.006 && !inks.is_empty() {
            break;
        }
        inks.push(next);
        gone.iter_mut().zip(&some).for_each(|(g, s)| *g = g.min(far(s, &next)));
    }
    for _ in 0..10 {
        let mut sum = vec![[0.0f32; 4]; inks.len()];
        for s in &some {
            let k = nearest(&inks, s).0;
            (0..3).for_each(|i| sum[k][i] += s[i]);
            sum[k][3] += 1.0;
        }
        inks.iter_mut().zip(sum).filter(|x| x.1[3] > 0.0).for_each(|(i, s)| *i = [s[0] / s[3], s[1] / s[3], s[2] / s[3]]);
    }
    // One there is little of, that is as good as another or a mix of two others, is only the edge between them.
    loop {
        let mut much = vec![0usize; inks.len()];
        some.iter().for_each(|s| much[nearest(&inks, s).0] += 1);
        let mix = (0..inks.len()).filter(|k| much[*k] < some.len() / 40).find(|k| {
            let c = inks[*k];
            (0..inks.len()).any(|a| (0..=a).any(|b| {
                if a == *k || b == *k || much[a].min(much[b]) < 2 * much[*k] {
                    return false;
                }
                let (u, v) = (inks[a], inks[b]);
                let long: f32 = (0..3).map(|i| (v[i] - u[i]).powi(2)).sum();
                let t = if long < 1e-6 { 0.0 } else { ((0..3).map(|i| (c[i] - u[i]) * (v[i] - u[i])).sum::<f32>() / long).clamp(0.0, 1.0) };
                far(&c, &[0, 1, 2].map(|i| u[i] + (v[i] - u[i]) * t)) < 0.004
            }))
        });
        match mix {
            Some(k) => drop(inks.remove(k)),
            None => return inks,
        }
    }
}

/// Which colour each dot has (0: none, else one more than its number).
fn labels(dots: &[Dot], most: usize, step: usize) -> (Vec<[f32; 3]>, Vec<u8>) {
    let hue = |d: &Dot| [d[0] / d[3], d[1] / d[3], d[2] / d[3]];
    let there = |i: usize| dots[i][3] >= 0.5;
    // Where nothing changes: only that says which colours it has. What lies on an edge is a mix of two of them.
    let calm: Vec<bool> = (0..N * N).into_par_iter().map(|i| {
        let (x, y) = (i % N, i / N);
        if !there(i) || dots[i][3] < 0.98 || x < step || y < step || x + step >= N || y + step >= N {
            return false;
        }
        let c = hue(&dots[i]);
        [i - step, i + step, i - N * step, i + N * step].into_iter().all(|j| dots[j][3] > 0.98 && far(&c, &hue(&dots[j])) < 0.0016)
    }).collect();
    let all: Vec<[f32; 3]> = (0..N * N).filter(|i| calm[*i]).map(|i| hue(&dots[i])).collect();
    let all = if all.len() > 500 { all } else { (0..N * N).filter(|i| there(*i)).map(|i| hue(&dots[i])).collect() };
    let inks = inks(&all, most);
    let mut of: Vec<u8> = (0..N * N).into_par_iter().map(|i| {
        if !there(i) {
            return 0;
        }
        let (k, d) = nearest(&inks, &hue(&dots[i]));
        if calm[i] || d < 0.0016 { k as u8 + 1 } else { 255 }
    }).collect();
    // The edges go to whichever of the colours beside them is nearer.
    let mut edge: Vec<usize> = (0..N * N).filter(|i| of[*i] == 255).collect();
    let around = |i: usize| {
        let (x, y) = (i % N, i / N);
        [(x > 0).then(|| i - 1), (x + 1 < N).then(|| i + 1), (y > 0).then(|| i - N), (y + 1 < N).then(|| i + N)].into_iter().flatten()
    };
    while !edge.is_empty() {
        let set: Vec<(usize, u8)> = edge.iter().filter_map(|i| {
            let c = hue(&dots[*i]);
            around(*i).map(|j| of[j]).filter(|l| *l != 0 && *l != 255).min_by(|a, b| far(&inks[*a as usize - 1], &c).total_cmp(&far(&inks[*b as usize - 1], &c))).map(|l| (*i, l))
        }).collect();
        if set.is_empty() {
            // (Thinner than any calm place in it: whatever it is nearest to.)
            edge.iter().for_each(|i| of[*i] = nearest(&inks, &hue(&dots[*i])).0 as u8 + 1);
            break;
        }
        set.iter().for_each(|(i, l)| of[*i] = *l);
        edge.retain(|i| of[*i] == 255);
    }
    // What most of those near by are: a frayed edge is a straight one with something in the way.
    for _ in 0..2 {
        let was = of.clone();
        of.par_iter_mut().enumerate().for_each(|(i, l)| {
            let (x, y) = (i % N, i / N);
            if x < 3 || y < 3 || x + 3 >= N || y + 3 >= N || around(i).all(|j| was[j] == *l) {
                return;
            }
            let mut n = [0u8; 256];
            (0..49).for_each(|k| n[was[(y + k / 7 - 3) * N + x + k % 7 - 3] as usize] += 1);
            if let Some((to, much)) = n.iter().enumerate().max_by_key(|x| *x.1) && *much >= 27 {
                *l = to as u8;
            }
        });
    }
    // Specks go to whoever is around them.
    let mut seen = vec![false; N * N];
    for i in 0..N * N {
        if seen[i] {
            continue;
        }
        let (l, mut all, mut k) = (of[i], vec![i], 0);
        seen[i] = true;
        while k < all.len() {
            for j in around(all[k]) {
                if !seen[j] && of[j] == l {
                    seen[j] = true;
                    all.push(j);
                }
            }
            k += 1;
        }
        if all.len() < 90 {
            let mut n = [0u32; 256];
            all.iter().flat_map(|a| around(*a)).filter(|j| of[*j] != l).for_each(|j| n[of[j] as usize] += 1);
            if let Some((to, _)) = n.iter().enumerate().max_by_key(|x| *x.1).filter(|x| *x.1 > 0) {
                all.iter().for_each(|a| of[*a] = to as u8);
            }
        }
    }
    (inks, of)
}

/// The lines around whatever is in, smoothly: between the dots, where a soft edge would be half of it.
fn rings(inside: &(dyn Fn(usize) -> bool + Sync), often: usize) -> Vec<Vec<Vec2>> {
    // With an empty rim, so that every line comes back to where it began.
    const M: usize = N + 6;
    let mut soft: Vec<f32> = (0..M * M).into_par_iter().map(|i| {
        let (x, y) = (i % M, i / M);
        ((3..N + 3).contains(&x) && (3..N + 3).contains(&y) && inside((y - 3) * N + x - 3)) as u32 as f32
    }).collect();
    let w = [0.054, 0.242, 0.408, 0.242, 0.054f32];
    for step in [1isize, M as isize].repeat(often) {
        let from = soft.clone();
        soft.par_iter_mut().enumerate().for_each(|(i, s)| {
            let (x, y) = (i % M, i / M);
            if (2..M - 2).contains(&x) && (2..M - 2).contains(&y) {
                *s = (0..5).map(|k| w[k] * from[(i as isize + (k as isize - 2) * step) as usize]).sum();
            }
        });
    }
    // Each side of a square between four dots is met by one line, or by none: from side to side they make the rings.
    let level = 0.5f32;
    let up = |i: usize| soft[i] > level;
    // (A side by its first dot, and whether it goes down.)
    let mut next: std::collections::HashMap<(usize, bool), (usize, bool)> = Default::default();
    for y in 0..M - 1 {
        for x in 0..M - 1 {
            let i = y * M + x;
            let c = [up(i), up(i + 1), up(i + M + 1), up(i + M)];
            let k = c.iter().enumerate().fold(0, |k, (b, v)| k | (*v as usize) << b);
            if k == 0 || k == 15 {
                continue;
            }
            let (top, right, foot, left) = ((i, false), (i + 1, true), (i + M, false), (i, true));
            // (What is in is on the right hand.)
            let mut go = |a, b| { next.insert(a, b); };
            match k {
                1 => go(left, top),
                2 => go(top, right),
                3 => go(left, right),
                4 => go(right, foot),
                5 => { go(left, top); go(right, foot) }
                6 => go(top, foot),
                7 => go(left, foot),
                8 => go(foot, left),
                9 => go(foot, top),
                10 => { go(top, right); go(foot, left) }
                11 => go(foot, right),
                12 => go(right, left),
                13 => go(right, top),
                14 => go(top, left),
                _ => {}
            }
        }
    }
    let place = |(i, down): (usize, bool)| {
        let j = if down { i + M } else { i + 1 };
        let t = (level - soft[i]) / (soft[j] - soft[i]);
        let (x, y) = ((i % M) as f32, (i / M) as f32);
        // (The middle of a dot is half a dot in.)
        Vec2::new(x + if down { 0.0 } else { t }, y + if down { t } else { 0.0 }) - 2.5
    };
    let mut starts: Vec<(usize, bool)> = next.keys().copied().collect();
    starts.sort();
    let mut out = Vec::new();
    for s in starts {
        let mut ring = Vec::new();
        let mut at = s;
        while let Some(to) = next.remove(&at) {
            ring.push(place(at));
            at = to;
        }
        if ring.len() > 8 {
            out.push(fewer(&eased(&ring)));
        }
    }
    out.retain(|r| r.len() > 2);
    out
}

/// Without the little steps of the dots, but with its corners.
fn eased(r: &[Vec2]) -> Vec<Vec2> {
    let n = r.len();
    let at = |i: usize, d: isize| r[(i as isize + d).rem_euclid(n as isize) as usize];
    if n < 24 {
        return r.to_vec();
    }
    (0..n).map(|i| {
        let (a, b) = ((r[i] - at(i, -7)).normalize_or_zero(), (at(i, 7) - r[i]).normalize_or_zero());
        // (Where it turns sharply it stays as it is.)
        let sharp = ((0.94 - a.dot(b)) / 0.20).clamp(0.0, 1.0);
        let mean = (-3..=3).map(|d| at(i, d) * (4 - d.abs()) as f32).sum::<Vec2>() / 16.0;
        mean.lerp(r[i], sharp)
    }).collect()
}

/// Only the places that are needed for it to look the same.
fn fewer(r: &[Vec2]) -> Vec<Vec2> {
    fn part(p: &[Vec2], out: &mut Vec<Vec2>) {
        let (a, b) = (p[0], p[p.len() - 1]);
        let way = (b - a).normalize_or_zero();
        let off = |q: Vec2| if way == Vec2::ZERO { q.distance(a) } else { (q - a).perp_dot(way).abs() };
        match p.iter().enumerate().skip(1).take(p.len().saturating_sub(2)).max_by(|x, y| off(*x.1).total_cmp(&off(*y.1))) {
            Some((k, q)) if off(*q) > 0.16 => {
                part(&p[..=k], out);
                part(&p[k..], out);
            }
            _ => out.push(a),
        }
    }
    let half = r.len() / 2;
    let mut out = Vec::new();
    part(&r[..=half], &mut out);
    let mut rest = r[half..].to_vec();
    rest.push(r[0]);
    part(&rest, &mut out);
    out
}

/// A picture of `n` by `n` dots (red, green, blue, and how much there is) as shapes of at most so many colours.
pub fn traces(n: usize, px: &[u8], colors: u8) -> Drawn {
    let dots = spread(n, px);
    let (inks, of) = labels(&dots, colors.clamp(COLORS[0], COLORS[1]) as usize, (N as f32 / n as f32).ceil() as usize);
    let mut much: Vec<(usize, usize)> = (0..inks.len()).map(|k| (of.iter().filter(|l| **l as usize == k + 1).count(), k)).filter(|x| x.0 > 0).collect();
    much.sort_by(|a, b| b.cmp(a));
    // Each goes on a little under those after it, so that nothing shows between two of them; no further, or it would show
    // along the edge of another.
    let rank: Vec<usize> = (0..256).map(|l| much.iter().position(|m| m.1 + 1 == l).map_or(usize::MAX, |r| r + 1)).collect();
    let layers = (0..much.len()).map(|k| {
        const UNDER: usize = 5;
        let own: Vec<bool> = of.par_iter().map(|l| rank[*l as usize] == k + 1).collect();
        let wide: Vec<bool> = (0..N * N).into_par_iter().map(|i| { let (x, y) = (i % N, i / N); (x.saturating_sub(UNDER)..(x + UNDER + 1).min(N)).any(|u| own[y * N + u]) }).collect();
        let near: Vec<bool> = (0..N * N).into_par_iter().map(|i| { let (x, y) = (i % N, i / N); (y.saturating_sub(UNDER)..(y + UNDER + 1).min(N)).any(|v| wide[v * N + x]) }).collect();
        let ways = rings(&|i| { let r = rank[of[i] as usize]; r != usize::MAX && r > k && near[i] }, (N as f32 / n as f32).ceil().clamp(1.0, 4.0) as usize);
        (inks[much[k].1].map(|x| (x * 255.0).round() as u8), ways)
    }).filter(|l| !l.1.is_empty()).collect();
    Drawn { layers, ..Default::default() }
}

impl Drawn {
    pub fn svg(&self) -> String {
        // (Holes go round the other way, whoever drew it.)
        let rule = if self.how.is_empty() { "evenodd" } else { "nonzero" };
        let mut s = format!("<svg xmlns=\"http://www.w3.org/2000/svg\" viewBox=\"0 0 {N} {N}\" fill-rule=\"{rule}\">\n");
        let fine = if self.how.is_empty() { 1 } else { 3 };
        let lines = |s: &mut String, ways: &[Vec<Vec2>]| for w in ways {
            for (i, p) in w.iter().enumerate() {
                let _ = write!(s, "{}{:.fine$} {:.fine$}", if i == 0 { "M" } else { "L" }, p.x, p.y);
            }
            s.push('Z');
        };
        if self.how.iter().any(|h| h.inside) {
            s.push_str("<clipPath id=\"first\"><path  d=\"");
            lines(&mut s, &self.first);
            s.push_str("\"/></clipPath>\n");
        }
        for (i, (c, ways)) in self.layers.iter().enumerate() {
            let h = self.how.get(i).copied().unwrap_or_default();
            let c = format!("#{:02x}{:02x}{:02x}", c[0], c[1], c[2]);
            let _ = write!(s, "<path fill=\"{c}\"");
            if h.line > 0.0 {
                let _ = write!(s, " stroke=\"{c}\" stroke-width=\"{:.fine$}\" stroke-linejoin=\"round\"", h.line);
            }
            if h.hollow {
                s.push_str(" fill-opacity=\"0\"");
            }
            s.push_str(if h.inside { " clip-path=\"url(#first)\" d=\"" } else { " d=\"" });
            lines(&mut s, ways);
            s.push_str("\"/>\n");
        }
        s + "</svg>\n"
    }

    /// Reads what [`Drawn::svg`] writes; anything else isn't one of these.
    pub fn reads(t: &str) -> Option<Drawn> {
        t.contains(&format!("viewBox=\"0 0 {N} {N}\"")).then_some(())?;
        let of = |p: &'_ str, k: &str| Some(p.split_once(k)?.1.split_once('"')?.0.to_string());
        let lines = |p: &str| -> Option<Vec<Vec<Vec2>>> { Some(path(&of(p, " d=\"")?).into_iter().map(|w| w.0).collect()) };
        let first = t.split_once("<clipPath").and_then(|x| lines(x.1)).unwrap_or_default();
        let (mut layers, mut how) = (Vec::new(), Vec::new());
        for p in t.split("<path fill=\"#").skip(1) {
            let p = p.split_once("/>")?.0;
            let n = u32::from_str_radix(p.get(..6)?, 16).ok()?;
            layers.push(([(n >> 16) as u8, (n >> 8) as u8, n as u8], lines(p)?));
            how.push(How { line: of(p, "stroke-width=\"").and_then(|w| w.parse().ok()).unwrap_or(0.0), inside: p.contains("clip-path="), hollow: p.contains("fill-opacity=") });
        }
        if how.iter().all(|h| *h == How::default()) {
            how.clear();
        }
        (!layers.is_empty()).then_some(Drawn { layers, how, first })
    }

    /// One colour after the other, in a box of `size` with a little air around it.
    pub fn paints(&self, c: &mut Canvas, at: Vec2, size: f32) {
        for (hue, m) in self.masks(c, at, size) {
            c.paint(&m, crate::canvas::color(hue));
        }
    }
    fn masks(&self, c: &Canvas, at: Vec2, size: f32) -> Vec<(Rgb, Mask)> {
        let first = self.how.iter().any(|h| h.inside).then(|| c.inside(&placed(&self.first, at, size)));
        self.layers.par_iter().enumerate().flat_map_iter(|(i, (hue, ways))| {
            let h = self.how.get(i).copied().unwrap_or_default();
            let ways = placed(ways, at, size);
            let mut all = if h.hollow { vec![] } else { vec![c.inside(&ways)] };
            if h.line > 0.0 {
                all.extend(ways.iter().map(|w| c.wire(w, h.line * size * 0.90 / N as f32, true)));
            }
            let first = first.as_ref().filter(|_| h.inside);
            all.into_iter().map(move |m| (*hue, match first { Some(f) => m.both(f), None => m })).collect::<Vec<_>>()
        }).collect()
    }

    /// In layers, as [`crate::logos::flat`] has them.
    pub fn flat(&self, n: usize) -> Vec<(Rgb, Vec<u8>)> {
        crate::logos::one_by_one(self.masks(&Canvas::new(n, n), Vec2::ZERO, n as f32), n)
    }
}
fn placed(ways: &[Vec<Vec2>], at: Vec2, size: f32) -> Vec<Vec<Vec2>> {
    let k = size * 0.90 / N as f32;
    ways.iter().map(|w| w.iter().map(|p| at + size * 0.05 + *p * k).collect()).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A round sign with a ring, a bar and a hole, softly drawn: its shapes look the same, large and small, and the file
    /// keeps them.
    #[test]
    fn shapes_look_like_the_picture() {
        for n in [180usize, 1080] {
            let px: Vec<u8> = (0..n * n).flat_map(|i| {
                // (Sixteen looks at each dot: soft edges.)
                let mut s = [0.0f32; 4];
                for j in 0..16 {
                    let (x, y) = ((((i % n) as f32 + (j % 4) as f32 * 0.25 + 0.125) / n as f32 - 0.5), ((i / n) as f32 + (j / 4) as f32 * 0.25 + 0.125) / n as f32 - 0.5);
                    let r = (x * x + y * y).sqrt();
                    let c = if r > 0.45 || r < 0.08 { [0.0; 4] } else if r > 0.38 { [20.0, 24.0, 60.0, 255.0] } else if (x + y).abs() < 0.07 { [250.0, 250.0, 250.0, 255.0] } else { [220.0, 60.0, 40.0, 255.0] };
                    (0..4).for_each(|k| s[k] += if k < 3 { c[k] * c[3] / 255.0 } else { c[3] } / 16.0);
                }
                let a = (s[3] / 255.0).max(1e-3);
                [(s[0] / a) as u8, (s[1] / a) as u8, (s[2] / a) as u8, s[3] as u8]
            }).collect();
            let t = std::time::Instant::now();
            let d = traces(n, &px, 8);
            eprintln!("{n}: {} layers, {} places, {:?}", d.layers.len(), d.layers.iter().flat_map(|l| &l.1).map(|w| w.len()).sum::<usize>(), t.elapsed());
            assert_eq!(d.layers.len(), 3, "{:?}", d.layers.iter().map(|l| l.0).collect::<Vec<_>>());
            let back = Drawn::reads(&d.svg()).unwrap();
            assert!(back.layers.len() == 3 && back.layers.iter().zip(&d.layers).all(|(a, b)| a.0 == b.0 && a.1.len() == b.1.len()));
            let mut c = Canvas::new(400, 400);
            back.paints(&mut c, Vec2::ZERO, 400.0);
            let made = c.rgba();
            let (mut off, mut all) = (0, 0);
            for y in 20..380 {
                for x in 20..380 {
                    let at = |v: usize| (((v as f32 + 0.5) / 400.0 - 0.05) / 0.90 * n as f32) as usize;
                    let (p, q) = (&px[(at(y) * n + at(x)) * 4..][..4], &made[(y * 400 + x) * 4..][..4]);
                    all += 1;
                    off += ((p[3] as i32 - q[3] as i32).abs() > 90 || p[3] > 200 && (0..3).any(|k| (p[k] as i32 - q[k] as i32).abs() > 90)) as u32;
                }
            }
            assert!(off * 60 < all, "{off} of {all} dots are something else");
            // (In layers it is the same.)
            let mut e = Canvas::new(400, 400);
            for (hue, a) in back.flat(400) {
                a.iter().enumerate().for_each(|(i, a)| e.over(i % 400, i / 400, [hue[0] as f32 / 255.0, hue[1] as f32 / 255.0, hue[2] as f32 / 255.0, *a as f32 / 255.0]));
            }
            let other = e.rgba();
            assert!(made.iter().zip(&other).filter(|(a, b)| a.abs_diff(**b) > 40).count() < 400);
        }
    }
}
