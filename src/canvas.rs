//! A small canvas: flat shapes with smooth edges, for faces ([`crate::faces`]) and logos. Shapes are lists of corners;
//! what is inside goes by how often a line goes round it.

use glam::{Affine2, Vec2};

/// How many lines a row of dots is looked at on.
const FINE: usize = 5;

/// How much of each dot is covered, in a box of them.
#[derive(Clone)]
pub struct Mask {
    /// From column, row; how many of each.
    at: [i32; 2],
    size: [usize; 2],
    dots: Vec<f32>,
}

impl Mask {
    /// How much of each dot of a picture `n` wide and high it covers (0 to 255).
    pub fn bytes(&self, n: usize) -> Vec<u8> {
        let mut all = vec![0u8; n * n];
        for (y, row) in self.dots.chunks(self.size[0].max(1)).enumerate() {
            let to = (self.at[1] as usize + y) * n + self.at[0] as usize;
            all[to..to + row.len()].iter_mut().zip(row).for_each(|(a, d)| *a = (d.clamp(0.0, 1.0) * 255.0).round() as u8);
        }
        all
    }

    fn get(&self, x: i32, y: i32) -> f32 {
        let (x, y) = (x - self.at[0], y - self.at[1]);
        if x < 0 || y < 0 || x as usize >= self.size[0] || y as usize >= self.size[1] { 0.0 } else { self.dots[y as usize * self.size[0] + x as usize] }
    }

    fn empty() -> Mask {
        Mask { at: [0; 2], size: [0; 2], dots: Vec::new() }
    }

    /// What of it the other one covers too.
    pub fn both(mut self, o: &Mask) -> Mask {
        for (i, d) in self.dots.iter_mut().enumerate() {
            *d *= o.get(self.at[0] + (i % self.size[0]) as i32, self.at[1] + (i / self.size[0]) as i32);
        }
        self
    }
}

pub struct Canvas {
    pub wide: usize,
    pub high: usize,
    /// Red, green, blue (already times the last) and how much there is.
    dots: Vec<[f32; 4]>,
    /// From the shapes' own places to the dots.
    pub to: Affine2,
    /// Nothing is drawn outside of it.
    pub clip: Option<Mask>,
    pub alpha: f32,
}

impl Canvas {
    pub fn new(wide: usize, high: usize) -> Canvas {
        Canvas { wide, high, dots: vec![[0.0; 4]; wide * high], to: Affine2::IDENTITY, clip: None, alpha: 1.0 }
    }

    fn bounds(&self, lo: Vec2, hi: Vec2) -> Option<([i32; 2], [usize; 2])> {
        let a = lo.floor().max(Vec2::ZERO);
        let b = hi.ceil().min(Vec2::new(self.wide as f32, self.high as f32));
        (b.x > a.x && b.y > a.y).then_some(([a.x as i32, a.y as i32], [(b.x - a.x) as usize, (b.y - a.y) as usize]))
    }

    /// What is inside these outlines.
    pub fn inside(&self, rings: &[Vec<Vec2>]) -> Mask {
        let rings: Vec<Vec<Vec2>> = rings.iter().map(|r| r.iter().map(|p| self.to.transform_point2(*p)).collect()).collect();
        let (lo, hi) = rings.iter().flatten().fold((Vec2::INFINITY, Vec2::NEG_INFINITY), |(a, b), p| (a.min(*p), b.max(*p)));
        let Some((at, size)) = self.bounds(lo, hi) else { return Mask::empty() };
        let mut dots = vec![0.0f32; size[0] * size[1]];
        // (Each line only looks at the rows it goes through: a traced picture has thousands of them.)
        let rows = size[1] * FINE;
        let mut all: Vec<(u32, f32, i32)> = Vec::new();
        for r in &rings {
            for (i, a) in r.iter().enumerate() {
                let b = r[(i + 1) % r.len()];
                let row = |y: f32| ((y - at[1] as f32) * FINE as f32 - 0.5).max(0.0) as usize;
                for row in row(a.y.min(b.y)).saturating_sub(1)..(row(a.y.max(b.y)) + 2).min(rows) {
                    let y = at[1] as f32 + (row as f32 + 0.5) / FINE as f32;
                    if (a.y <= y) != (b.y <= y) {
                        all.push((row as u32, a.x + (b.x - a.x) * (y - a.y) / (b.y - a.y) - at[0] as f32, if b.y > a.y { 1 } else { -1 }));
                    }
                }
            }
        }
        all.sort_by_key(|c| c.0);
        let mut all = &all[..];
        let mut cuts: Vec<(f32, i32)> = Vec::new();
        for row in 0..rows {
            let n = all.iter().take_while(|c| c.0 as usize == row).count();
            cuts.clear();
            cuts.extend(all[..n].iter().map(|c| (c.1, c.2)));
            all = &all[n..];
            cuts.sort_by(|a, b| a.0.total_cmp(&b.0));
            let line = &mut dots[row / FINE * size[0]..][..size[0]];
            let mut round = 0;
            for w in cuts.windows(2) {
                round += w[0].1;
                if round == 0 {
                    continue;
                }
                let (from, to) = (w[0].0.max(0.0), w[1].0.min(size[0] as f32));
                let mut x = from;
                while x < to {
                    let end = (x.floor() + 1.0).min(to);
                    line[(x as usize).min(size[0] - 1)] += (end - x) / FINE as f32;
                    x = end;
                }
            }
        }
        Mask { at, size, dots }
    }

    /// Dots side by side: places, and how large each is (in the shapes' own measure).
    pub fn dabs(&self, list: &[(Vec2, f32)]) -> Mask {
        let k = self.to.matrix2.determinant().abs().sqrt();
        let list: Vec<(Vec2, f32)> = list.iter().map(|(p, r)| (self.to.transform_point2(*p), r * k)).collect();
        let (lo, hi) = list.iter().fold((Vec2::INFINITY, Vec2::NEG_INFINITY), |(a, b), (p, r)| (a.min(*p - *r - 1.0), b.max(*p + *r + 1.0)));
        let Some((at, size)) = self.bounds(lo, hi) else { return Mask::empty() };
        let mut dots = vec![0.0f32; size[0] * size[1]];
        for (p, r) in &list {
            let p = *p - Vec2::new(at[0] as f32, at[1] as f32);
            let (x0, x1) = ((p.x - r - 1.0).floor().max(0.0) as usize, ((p.x + r + 1.0).ceil().max(0.0) as usize).min(size[0]));
            let (y0, y1) = ((p.y - r - 1.0).floor().max(0.0) as usize, ((p.y + r + 1.0).ceil().max(0.0) as usize).min(size[1]));
            for y in y0..y1 {
                for x in x0..x1 {
                    let d = Vec2::new(x as f32 + 0.5, y as f32 + 0.5).distance(p);
                    // (One smaller than a dot covers only a part of it.)
                    let c = ((r - d) * 1.6 + 0.95).clamp(0.0, (2.0 * r).min(1.0));
                    let q = &mut dots[y * size[0] + x];
                    *q = q.max(c);
                }
            }
        }
        Mask { at, size, dots }
    }

    /// A line of one width with round ends.
    pub fn wire(&self, pts: &[Vec2], wide: f32, closed: bool) -> Mask {
        let k = self.to.matrix2.determinant().abs().sqrt().max(1e-6);
        let mut way: Vec<Vec2> = pts.iter().map(|p| self.to.transform_point2(*p)).collect();
        if closed && let Some(p) = way.first().copied() {
            way.push(p);
        }
        let way = fewer(&way, 0.06);
        let r = wide * 0.5 * k;
        let (lo, hi) = way.iter().fold((Vec2::INFINITY, Vec2::NEG_INFINITY), |(a, b), p| (a.min(*p - r - 1.0), b.max(*p + r + 1.0)));
        let Some((at, size)) = self.bounds(lo, hi) else { return Mask::empty() };
        let from = Vec2::new(at[0] as f32, at[1] as f32);
        // (How far off the line is, squared: the nearest of its parts counts. Only what can still be seen of it is looked at.)
        let far = (r + 0.6).powi(2);
        let mut near = vec![far; size[0] * size[1]];
        for i in 0..way.len().saturating_sub(1).max(1).min(way.len()) {
            let (a, b) = (way[i] - from, way[(i + 1).min(way.len() - 1)] - from);
            let (d, reach) = (b - a, far.sqrt());
            let long = d.length_squared().max(1e-12);
            let y0 = (a.y.min(b.y) - reach - 0.5).floor().max(0.0) as usize;
            let y1 = ((a.y.max(b.y) + reach + 0.5).ceil().max(0.0) as usize).min(size[1]);
            for y in y0..y1 {
                let v = y as f32 + 0.5;
                // (Which part of it is near enough to this row at all.)
                let (lo, hi) = if d.y.abs() > 1e-4 {
                    let (p, q) = ((v - reach - a.y) / d.y, (v + reach - a.y) / d.y);
                    (p.min(q).clamp(0.0, 1.0), p.max(q).clamp(0.0, 1.0))
                } else {
                    (0.0, 1.0)
                };
                let (p, q) = (a.x + d.x * lo, a.x + d.x * hi);
                let x0 = (p.min(q) - reach - 0.5).floor().max(0.0) as usize;
                let x1 = ((p.max(q) + reach + 0.5).ceil().max(0.0) as usize).min(size[0]);
                let line = &mut near[y * size[0]..][..size[0]];
                for (x, n) in line.iter_mut().enumerate().take(x1).skip(x0) {
                    let o = Vec2::new(x as f32 + 0.5, v) - a;
                    let u = (o.dot(d) / long).clamp(0.0, 1.0);
                    *n = n.min((o - d * u).length_squared());
                }
            }
        }
        let most = (2.0 * r).min(1.0);
        let inner = (r - 0.05).max(0.0).powi(2);
        let dots = near.into_iter().map(|n| if n <= inner && most >= 1.0 { 1.0 } else if n >= far { 0.0 } else { ((r - n.sqrt()) * 1.6 + 0.95).clamp(0.0, most) }).collect();
        Mask { at, size, dots }
    }

    /// Colours what the mask covers.
    pub fn paint(&mut self, m: &Mask, c: [f32; 3]) {
        for (i, d) in m.dots.iter().enumerate() {
            let (x, y) = (m.at[0] + (i % m.size[0]) as i32, m.at[1] + (i / m.size[0]) as i32);
            let a = d.min(1.0) * self.alpha * self.clip.as_ref().map_or(1.0, |c| c.get(x, y).min(1.0));
            if a <= 0.0 {
                continue;
            }
            let q = &mut self.dots[y as usize * self.wide + x as usize];
            for (k, v) in q.iter_mut().enumerate() {
                *v = *v * (1.0 - a) + if k < 3 { c[k] * a } else { a };
            }
        }
    }

    pub fn fill(&mut self, rings: &[Vec<Vec2>], c: [f32; 3]) {
        let m = self.inside(rings);
        self.paint(&m, c);
    }

    pub fn oval(&mut self, x: f32, y: f32, a: f32, b: f32, c: [f32; 3]) {
        self.fill(&[oval(x, y, a, b)], c);
    }

    /// One dot as it is, whatever was there.
    pub fn set(&mut self, x: usize, y: usize, c: [f32; 4]) {
        self.dots[y * self.wide + x] = [c[0] * c[3], c[1] * c[3], c[2] * c[3], c[3]];
    }

    /// Lays a colour with so much of it over one dot.
    pub fn over(&mut self, x: usize, y: usize, c: [f32; 4]) {
        for (k, v) in self.dots[y * self.wide + x].iter_mut().enumerate() {
            *v = *v * (1.0 - c[3]) + if k < 3 { c[k] * c[3] } else { c[3] };
        }
    }

    /// As an image has it.
    pub fn rgba(&self) -> Vec<u8> {
        self.dots.iter().flat_map(|d| {
            let a = d[3].max(1e-6);
            [d[0] / a, d[1] / a, d[2] / a, d[3]].map(|x| (x.clamp(0.0, 1.0) * 255.0).round() as u8)
        }).collect()
    }
}

/// A way with as few corners as it takes to stay within `off` of it.
fn fewer(way: &[Vec2], off: f32) -> Vec<Vec2> {
    let mut out: Vec<Vec2> = Vec::new();
    let mut i = 0;
    while i < way.len() {
        out.push(way[i]);
        // (As far as a straight line goes, but not for ever: a way of thousands would take too long to look at.)
        let mut to = i + 1;
        while to + 1 < way.len() && to - i < 24 {
            let (a, d) = (way[i], way[to + 1] - way[i]);
            let long = d.length_squared().max(1e-12);
            if (i + 1..=to).any(|j| (way[j] - a - d * ((way[j] - a).dot(d) / long).clamp(0.0, 1.0)).length_squared() > off * off) {
                break;
            }
            to += 1;
        }
        i = to;
    }
    out
}

/// A word in large letters, `high` dots from the line to the top of a capital: how wide and high its picture is, and how
/// much of each dot is covered (0 to 255).
pub fn lettering(text: &str, high: f32) -> (usize, usize, Vec<u8>) {
    use ab_glyph::{Font, FontRef, PxScale, ScaleFont};
    let font = FontRef::try_from_slice(include_bytes!("../fonts/Anton-Regular.ttf")).expect("a typeface of its own");
    let cap = font.outline_glyph(font.glyph_id('H').with_scale(PxScale::from(1000.0))).map_or(0.7, |g| g.px_bounds().height() / 1000.0);
    let scale = PxScale::from(high / cap);
    let (f, h) = (font.as_scaled(scale), (high * 1.3) as usize);
    let step = |c: char| f.h_advance(f.glyph_id(c)) + high * 0.03;
    let w = text.chars().map(step).sum::<f32>().ceil().max(1.0) as usize;
    let mut dots = vec![0u8; w * h];
    let mut x = 0.0;
    for c in text.chars() {
        let g = f.glyph_id(c).with_scale_and_position(scale, ab_glyph::point(x, high * 1.12));
        if let Some(g) = font.outline_glyph(g) {
            let b = g.px_bounds();
            g.draw(|gx, gy, a| {
                let (px, py) = (b.min.x as i32 + gx as i32, b.min.y as i32 + gy as i32);
                if px >= 0 && py >= 0 && (px as usize) < w && (py as usize) < h {
                    let d = &mut dots[py as usize * w + px as usize];
                    *d = (*d).max((a.clamp(0.0, 1.0) * 255.0) as u8);
                }
            });
        }
        x += step(c);
    }
    (w, h, dots)
}

pub fn color(c: [u8; 3]) -> [f32; 3] {
    c.map(|x| x as f32 / 255.0)
}

pub fn oval(x: f32, y: f32, a: f32, b: f32) -> Vec<Vec2> {
    (0..48).map(|i| { let t = i as f32 / 48.0 * std::f32::consts::TAU; Vec2::new(x + a * t.cos(), y + b * t.sin()) }).collect()
}

/// A bow from `a` to `b`, drawn towards the places between them.
pub fn bow(a: Vec2, by: &[Vec2], b: Vec2) -> impl Iterator<Item = Vec2> {
    let by = by.to_vec();
    (1..=16).map(move |i| {
        let t = i as f32 / 16.0;
        let u = 1.0 - t;
        match by[..] {
            [c] => a * u * u + c * 2.0 * u * t + b * t * t,
            [c, d] => a * u * u * u + c * 3.0 * u * u * t + d * 3.0 * u * t * t + b * t * t * t,
            _ => a.lerp(b, t),
        }
    })
}

/// The lines of an SVG path (M, L, H, V, C, Q and Z, all from the corner), and whether each is closed.
pub fn path(d: &str) -> Vec<(Vec<Vec2>, bool)> {
    let mut out: Vec<(Vec<Vec2>, bool)> = Vec::new();
    let mut cmd = ' ';
    let mut nums: Vec<f32> = Vec::new();
    let mut now = String::new();
    let run = |cmd: char, n: &mut Vec<f32>, out: &mut Vec<(Vec<Vec2>, bool)>| {
        let need = match cmd { 'M' | 'L' => 2, 'H' | 'V' => 1, 'C' => 6, 'Q' => 4, _ => usize::MAX };
        if n.len() < need {
            return false;
        }
        let v: Vec<f32> = n.drain(..need).collect();
        let last = out.last().and_then(|l| l.0.last()).copied().unwrap_or(Vec2::ZERO);
        let p = |i: usize| Vec2::new(v[i], v[i + 1]);
        match cmd {
            'M' => out.push((vec![p(0)], false)),
            _ => {
                let Some(l) = out.last_mut() else { return true };
                match cmd {
                    'L' => l.0.push(p(0)),
                    'H' => l.0.push(Vec2::new(v[0], last.y)),
                    'V' => l.0.push(Vec2::new(last.x, v[0])),
                    'C' => l.0.extend(bow(last, &[p(0), p(2)], p(4))),
                    _ => l.0.extend(bow(last, &[p(0)], p(2))),
                }
            }
        }
        true
    };
    for c in d.chars().chain([' ']) {
        let number = c.is_ascii_digit() || c == '.' && !now.contains('.') || c == '-' && now.is_empty();
        if number {
            now.push(c);
            continue;
        }
        if !now.is_empty() {
            nums.extend(now.parse::<f32>().ok());
            now.clear();
            if run(cmd, &mut nums, &mut out) && cmd == 'M' {
                cmd = 'L';
            }
        }
        match c {
            '-' | '.' => now.push(c),
            'Z' | 'z' => out.last_mut().into_iter().for_each(|l| l.1 = true),
            c if c.is_ascii_alphabetic() => {
                nums.clear();
                cmd = c;
            }
            _ => {}
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn what_is_drawn_covers_what_it_should() {
        let mut c = Canvas::new(64, 64);
        c.fill(&[oval(32.0, 32.0, 20.0, 10.0)], [1.0, 0.0, 0.0]);
        let sum = |c: &Canvas| c.dots.iter().map(|d| d[3]).sum::<f32>();
        assert!((sum(&c) - std::f32::consts::PI * 200.0).abs() < 4.0, "{}", sum(&c));
        // A ring: the inner line goes the other way round.
        let mut d = Canvas::new(64, 64);
        let mut hole = oval(32.0, 32.0, 10.0, 10.0);
        hole.reverse();
        d.fill(&[oval(32.0, 32.0, 20.0, 20.0), hole], [1.0; 3]);
        assert!((sum(&d) - std::f32::consts::PI * 300.0).abs() < 4.0, "{}", sum(&d));
        let p = path("M10 10H30V30L10 30ZM5 5C5 9 9 9 9 5");
        assert_eq!((p.len(), p[0].0.len(), p[0].1, p[1].1), (2, 4, true, false));
    }

    #[test]
    fn a_line_looks_like_dabs_side_by_side() {
        let mut c = Canvas::new(200, 200);
        c.to = Affine2::from_scale(Vec2::splat(0.9));
        let round: Vec<Vec2> = (0..300).map(|i| i as f32 / 300.0 * std::f32::consts::TAU).map(|a| Vec2::new(100.0 + (70.0 + 8.0 * (a * 5.0).sin()) * a.cos(), 100.0 + 60.0 * a.sin())).collect();
        let corners = [Vec2::new(20.0, 30.0), Vec2::new(150.0, 32.0), Vec2::new(60.0, 170.0)];
        for (way, closed) in [(&round[..], true), (&corners[..], true), (&corners[..], false), (&corners[..1], false)] {
            for wide in [1.0, 3.0, 22.0] {
                let m = c.wire(way, wide, closed);
                let n = if closed { way.len() } else { way.len() - 1 };
                let mut dabs: Vec<(Vec2, f32)> = vec![(way[0], wide * 0.5)];
                for i in 0..n {
                    let (a, b) = (way[i], way[(i + 1) % way.len()]);
                    dabs.extend((0..=(a.distance(b) * 8.0) as usize).map(|j| (a.lerp(b, (j as f32 / (a.distance(b) * 8.0).max(1.0)).min(1.0)), wide * 0.5)));
                }
                let o = c.dabs(&dabs);
                let off = (0..200 * 200).map(|i| (m.get(i % 200, i / 200) - o.get(i % 200, i / 200)).abs()).fold(0.0, f32::max);
                assert!(off < 0.14, "{wide} {closed}: {off}");
            }
        }
    }
}
