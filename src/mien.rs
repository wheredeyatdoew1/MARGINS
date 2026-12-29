//! A pilot's face, drawn flat: large eyes with rings in them under a heavy lid, a small mouth off the middle, a spot of a
//! nose. Units: 0.1 m on the head, (0, 0) its middle; y is up, +x the pilot's right.

use crate::canvas::{Canvas, color, oval};
use crate::clay::{Rgb, mix};
use crate::crew::{EYE, HALF, Look, SHADE, SKIN, TINT};
use crate::faces::Face;
use glam::{Affine2, Vec2};

const INK: Rgb = [0x17, 0x11, 0x1f];
const PAPER: Rgb = [0xff, 0xfc, 0xf4];

fn v(x: f32, y: f32) -> Vec2 {
    Vec2::new(x, y)
}

/// A smooth closed line through some corners; those marked stay sharp.
fn round(pts: &[(f32, f32, bool)]) -> Vec<Vec2> {
    let n = pts.len();
    let mut out = Vec::new();
    for i in 0..n {
        let q = |k: usize| v(pts[k % n].0, pts[k % n].1);
        let (a, b, c, d) = (q(i + n - 1), q(i), q(i + 1), q(i + 2));
        let (m0, m1) = (if pts[i].2 { (c - b) * 0.6 } else { (c - a) * 0.5 }, if pts[(i + 1) % n].2 { (c - b) * 0.6 } else { (d - b) * 0.5 });
        for j in 0..12 {
            let k = j as f32 / 12.0;
            let (k2, k3) = (k * k, k * k * k);
            out.push(b * (2.0 * k3 - 3.0 * k2 + 1.0) + m0 * (k3 - 2.0 * k2 + k) + c * (3.0 * k2 - 2.0 * k3) + m1 * (k3 - k2));
        }
    }
    out
}

/// A line that is so wide along it: (place, width) pairs, smooth, with pointed ends where the width is 0.
fn brush(c: &mut Canvas, pts: &[(f32, f32, f32)], ink: Rgb) {
    let n = pts.len();
    let at = |t: f32| {
        let x = t * (n - 1) as f32;
        let i = (x as usize).min(n - 2);
        let k = x - i as f32;
        let q = |j: usize| glam::Vec3::new(pts[j].0, pts[j].1, pts[j].2);
        let (b, c) = (q(i), q(i + 1));
        let a = if i == 0 { b * 2.0 - c } else { q(i - 1) };
        let d = if i + 2 >= n { c * 2.0 - b } else { q(i + 2) };
        let p = 0.5 * (2.0 * b + (c - a) * k + (2.0 * a - 5.0 * b + 4.0 * c - d) * k * k + (3.0 * b - a - 3.0 * c + d) * k * k * k);
        (v(p.x, p.y), p.z.max(0.0))
    };
    let m = 40;
    let (mut left, mut right) = (Vec::new(), Vec::new());
    for i in 0..=m {
        let t = i as f32 / m as f32;
        let (p, w) = at(t);
        let d = (at((t + 0.02).min(1.0)).0 - at((t - 0.02).max(0.0)).0).normalize_or(Vec2::X).perp();
        left.push(p + d * w * 0.5);
        right.push(p - d * w * 0.5);
    }
    right.reverse();
    left.extend(right);
    c.fill(&[left], color(ink));
}

/// The eyes' own numbers: half as wide and high as they are, how far out, how the outer corner is lifted, and how round.
struct Kind {
    wide: f32,
    high: f32,
    out: f32,
    lift: f32,
    lid: f32,
}
const KINDS: [Kind; 5] = [
    Kind { wide: 0.56, high: 0.50, out: 0.98, lift: 0.08, lid: 1.0 },
    Kind { wide: 0.60, high: 0.43, out: 0.99, lift: 0.20, lid: 1.0 },
    Kind { wide: 0.58, high: 0.47, out: 0.99, lift: -0.02, lid: 0.66 },
    Kind { wide: 0.54, high: 0.55, out: 0.97, lift: 0.02, lid: 1.0 },
    Kind { wide: 0.57, high: 0.36, out: 0.98, lift: 0.08, lid: 0.92 },
];
const LEVEL: f32 = -0.15;

/// One face, closed or not. The canvas is at its middle, 1 is 0.1 m.
pub fn draw(c: &mut Canvas, f: &Face, look: &Look, shut: bool) {
    let skin = SKIN[look.skin as usize % SKIN.len()];
    let hair = TINT[look.tint as usize % TINT.len()];
    let iris = EYE[look.eye as usize % EYE.len()];
    let kind = &KINDS[look.eyes as usize % KINDS.len()];
    let base = c.to;
    let deep = mix(skin, [0x9c, 0x2f, 0x4e], 0.36);
    // Freckles, marks.
    if !look.freckles.is_multiple_of(3) {
        let spots = [(0.72, -0.82), (0.90, -0.90), (1.08, -0.80), (0.82, -1.00), (1.02, -1.02), (1.22, -0.91), (0.60, -0.93)];
        for (x, y) in spots.iter().take(if look.freckles % 3 == 1 { 3 } else { 7 }) {
            for s in [1.0f32, -1.0] {
                let d = v(x * s, *y);
                c.fill(&[vec![d + v(-0.036, 0.0), d + v(0.0, 0.042), d + v(0.036, 0.0), d + v(0.0, -0.042)]], color(deep));
            }
        }
    }
    match look.mark % 6 {
        1 => c.fill(&[oval(-1.02, -0.88, 0.05, 0.05)], color(INK)),
        2 => {
            let at = v(-1.08, -0.92);
            c.fill(&[(0..8).map(|i| at + Vec2::from_angle(std::f32::consts::FRAC_PI_4 * i as f32 + std::f32::consts::FRAC_PI_2) * if i % 2 == 1 { 0.055 } else { 0.21 }).collect()], color([0xff, 0xd8, 0x3d]));
        }
        3 => {
            brush(c, &[(1.28, 0.58, 0.0), (1.12, -0.10, 0.07), (0.92, -0.92, 0.0)], deep);
            brush(c, &[(0.98, 0.26, 0.0), (1.10, 0.22, 0.05), (1.26, 0.22, 0.0)], deep);
        }
        4 => for (i, y) in [-0.78f32, -0.94].into_iter().enumerate() {
            for s in [1.0f32, -1.0] {
                c.fill(&[vec![v(s * (0.72 + 0.05 * i as f32), y), v(s * 1.30, y + 0.10), v(s * 1.30, y + 0.01), v(s * (0.72 + 0.05 * i as f32), y - 0.09)]], color(INK));
            }
        },
        5 => c.fill(&[vec![v(-0.18, -0.62), v(0.18, -0.58), v(0.20, -0.72), v(-0.16, -0.76)]], color([0xff, 0xf2, 0xd8])),
        _ => {}
    }
    // Blush: slanted strokes.
    if f.blush() > 0.05 {
        c.alpha = f.blush().min(1.0);
        for s in [1.0f32, -1.0] {
            for i in 0..3 {
                let x = 0.92 + 0.17 * i as f32;
                c.fill(&[vec![v(s * x, -0.90), v(s * (x + 0.10), -0.74), v(s * (x + 0.155), -0.74), v(s * (x + 0.055), -0.90)]], color([0xf0, 0x5a, 0x72]));
            }
        }
        c.alpha = 1.0;
    }
    // The nose: a cut of red.
    c.fill(&[vec![v(0.0, -0.76), v(0.10, -0.80), v(0.02, -0.845)]], color(deep));
    mouth(c, f, look);
    let woman = look.woman;
    for s in [1.0f32, -1.0] {
        // (+x is outward from here on.)
        c.to = base * Affine2::from_translation(v(s * kind.out, LEVEL)) * Affine2::from_scale(v(s, 1.0));
        eye(c, f, look, kind, s, shut, iris, woman);
        brow(c, f, look, kind, s, hair);
    }
    c.to = base;
    // Sweat and tears, as cut drops.
    let mut drop = |x: f32, y: f32, k: f32| {
        let p = round(&[(x, y + 0.24 * k, true), (x + 0.10 * k, y - 0.02, false), (x, y - 0.12 * k, false), (x - 0.10 * k, y - 0.02, false)]);
        let m = c.wire(&p, 0.05, true);
        c.paint(&m, color(INK));
        c.fill(&[p], color([0x9f, 0xe4, 0xff]));
    };
    if f.sweat() > 0.05 {
        drop(-1.52, 0.22, 0.8 + 0.4 * f.sweat());
    }
    if f.tear() > 0.05 {
        drop(1.22, -0.86, 0.9);
        drop(-1.12, -0.82, 0.7);
    }
}

#[allow(clippy::too_many_arguments)]
fn eye(c: &mut Canvas, f: &Face, look: &Look, k: &Kind, side: f32, shut: bool, iris: Rgb, woman: bool) {
    let (w, h) = (k.wide, k.high);
    let lash = look.lash as usize % 4;
    let fat = if lash > 0 { 1.0 } else if woman { 0.86 } else { 0.72 };
    if let Some(s) = (look.shadow as usize).checked_sub(1) {
        // The lid: colour up to the brow, darker towards the lashes.
        let col = SHADE[s % SHADE.len()];
        c.fill(&[round(&[(-w * 1.02, -h * 0.10, true), (-w * 0.78, h * 1.02, false), (w * 0.20, h * 1.42, false), (w * 1.22, h * 0.92 + k.lift * 0.6, false), (w * 1.26, h * 0.10 + k.lift, true), (0.0, h * 0.2, false)])], color(col));
    }
    if f.spiral() > 0.5 {
        c.fill(&[oval(0.0, 0.0, w * 0.98, h * 1.02)], color(INK));
        c.fill(&[oval(0.0, 0.0, w * 0.86, h * 0.90)], color(PAPER));
        for (r, col) in [(0.66, iris), (0.48, PAPER), (0.30, iris), (0.13, PAPER)] {
            c.fill(&[oval(0.03, -0.02, w * r, h * r)], color(col));
        }
        return;
    }
    if f.squeeze() > 0.5 {
        brush(c, &[(w * 1.0, h * 0.62, 0.02), (w * 0.1, h * 0.26, 0.13), (-w * 0.80, 0.0, 0.10)], INK);
        brush(c, &[(-w * 0.80, 0.0, 0.10), (w * 0.1, -h * 0.26, 0.13), (w * 1.0, -h * 0.62, 0.02)], INK);
        return;
    }
    let open = f.top() * k.lid * if side < 0.0 { 1.0 - f.wink() } else { 1.0 };
    if shut || open < 0.16 {
        let up = if f.arc() > 0.5 && !shut { 1.0 } else { -1.0 };
        let y = if up > 0.0 { -h * 0.30 } else { -h * 0.10 };
        brush(c, &[(-w * 1.0, y, 0.0), (-w * 0.45, y + up * h * 0.42, 0.10), (w * 0.35, y + up * h * 0.46, 0.17), (w * 1.05, y + up * h * 0.02 + k.lift * 0.3, 0.04)], INK);
        if lash > 0 && up < 0.0 {
            for (x, dx, dy) in [(0.95, 0.24, -0.10), (0.62, 0.16, -0.20), (0.25, 0.06, -0.22)] {
                brush(c, &[(w * x, y - h * 0.40 * (1.0 - x * x), 0.09), (w * x + dx, y - h * 0.40 * (1.0 - x * x) + dy, 0.0)], INK);
            }
        }
        return;
    }
    // The white: a flat bottom, corners that stay corners.
    let up = h * 0.88 + (open.max(1.0) - 1.0) * h;
    let white = round(&[(-w * 0.98, -h * 0.20, true), (-w * 0.72, up * 0.72, false), (w * 0.10, up * 1.04, false), (w * 0.80, up * 0.74 + k.lift * 0.5, false), (w * 1.04, h * 0.10 + k.lift, true), (w * 0.66, -h * 0.78, false), (-w * 0.10, -h * 0.98, false), (-w * 0.70, -h * 0.74, false)]);
    // Lids: lines across it.
    let lid = |x: f32| -h * 1.0 + (up * 1.04 + h) * open.min(1.0) + f.tilt() * h * 0.80 * (x / w) * if f.tilt() > 0.0 { 1.0 } else { 0.8 };
    let low = |x: f32| -h * 1.05 + h * 1.3 * f.bot() * (1.0 - 0.35 * (x / w) * (x / w));
    let far = 3.0 * w;
    let between = vec![v(-far, low(-w)), v(-w * 0.5, low(-w * 0.5)), v(0.0, low(0.0)), v(w * 0.5, low(w * 0.5)), v(far, low(w)), v(far, lid(w * 1.1)), v(-far, lid(-w * 1.1))];
    // (Straight between its corners, so the slant only counts across the eye.)
    let between = if f.tilt() != 0.0 { vec![v(-w * 1.1, low(-w)), v(0.0, low(0.0)), v(w * 1.1, low(w)), v(w * 1.1, lid(w * 1.1)), v(-w * 1.1, lid(-w * 1.1))] } else { between };
    let clip = c.inside(std::slice::from_ref(&white)).both(&c.inside(&[between]));
    c.paint(&clip, color(PAPER));
    let was = c.clip.take();
    c.clip = Some(match &was { Some(w) => clip.both(w), None => clip });
    let rim = |x: f32| { let q = x / w; (up * 1.02 * (1.0 - (q - 0.05).abs().powf(2.4) * 0.62) + k.lift * q.max(0.0) * 0.5).min(lid(x)) };
    // The lid's shade, one flat tone, deeper towards the outer corner.
    let n = 20;
    let xs = |i: usize| w * (-1.1 + 2.2 * i as f32 / n as f32);
    let mut shade: Vec<Vec2> = (0..=n).map(|i| v(xs(i), rim(xs(i).clamp(-w, w)) + 0.30)).collect();
    shade.extend((0..=n).rev().map(|i| { let x = xs(i).clamp(-w, w); v(xs(i), rim(x) - h * (0.36 + 0.10 * x / w)) }));
    c.alpha = 0.34;
    c.fill(std::slice::from_ref(&shade), color([0x3c, 0x2c, 0x86]));
    c.alpha = 1.0;
    // Rings: line, colour, its darker upper half, line, a pale middle.
    let r = h.min(w) * 0.82 * f.pupil().sqrt();
    let (x, y) = (side * f.x() * w * 0.55 - w * 0.02, -h * 0.02 + f.y() * h * 0.45);
    let (rx, ry) = (r * 0.94, r * 1.06);
    c.fill(&[oval(x, y, rx, ry)], color(INK));
    c.fill(&[oval(x, y, rx - 0.045, ry - 0.045)], color(iris));
    // (Two tones: a light one lies in it from below, along a curve.)
    let (ax, ay) = (rx - 0.045, ry - 0.045);
    let arc = |from: f32, to: f32, down: f32, k: f32| (0..=16).map(move |i| { let (s, q) = (from + (to - from) * i as f32 / 16.0).to_radians().sin_cos(); v(x + ax * q * k, y + ay * s * down) });
    let mut glow: Vec<Vec2> = arc(196.0, 344.0, 1.0, 1.0).collect();
    glow.extend(arc(344.0, 196.0, 0.36, 1.0).map(|p| v(p.x, p.y - ay * 0.18)));
    c.fill(&[glow], color(mix(iris, [0xff, 0xff, 0xe0], 0.22)));
    c.fill(&[oval(x, y, rx * 0.56, ry * 0.56)], color(INK));
    c.fill(&[oval(x, y, rx * 0.27, ry * 0.27)], color(PAPER));
    let g = v(x - side * rx * 0.42, y + ry * 0.50);
    c.fill(&[vec![g + v(-0.085, 0.0), g + v(0.0, 0.085), g + v(0.085, 0.0), g + v(0.0, -0.085)]], color(PAPER));
    // (The same shade on the iris, in a darker tone, so its colour stays its own.)
    let inner = c.inside(&[oval(x, y, rx, ry)]);
    let whole = c.clip.take();
    c.clip = Some(match &whole { Some(w) => inner.both(w), None => inner });
    c.alpha = 0.42;
    c.fill(&[shade], color([0x16, 0x10, 0x38]));
    c.alpha = 1.0;
    c.clip = was;
    // The upper line: thin at the nose, heavy outside, past the corner.
    let end = (w * 1.06, (h * 0.10 + k.lift).min(lid(w)));
    let far = if lash == 1 || lash == 3 { (w * 1.42, end.1 + 0.20) } else { (w * 1.20, end.1 + 0.04) };
    brush(c, &[(-w * 1.02, (-h * 0.16).min(lid(-w)), 0.02), (-w * 0.70, rim(-w * 0.70), 0.10 * fat), (0.0, rim(0.0) + 0.02, 0.17 * fat), (w * 0.62, rim(w * 0.62) + 0.02, 0.23 * fat), (end.0, end.1 + 0.03, 0.20 * fat), (far.0, far.1, 0.0)], INK);
    // A thin line over it where the lid folds.
    if look.eyes % 5 != 4 {
        brush(c, &[(-w * 0.55, rim(-w * 0.55) + 0.15, 0.0), (w * 0.15, rim(w * 0.15) + 0.20, 0.035), (w * 0.95, rim(w * 0.95) + 0.24, 0.0)], mix(INK, SKIN[look.skin as usize % SKIN.len()], 0.25));
    }
    // Below: only outside, with a hook.
    let b = |x: f32| (-h * 0.96 * (1.0 - (x / w).abs().powf(2.6) * 0.42)).max(low(x));
    brush(c, &[(w * 0.02, b(w * 0.02), 0.0), (w * 0.48, b(w * 0.48), 0.055), (w * 0.80, b(w * 0.80) + 0.02, 0.06), (w * 1.0, -h * 0.10 + k.lift * 0.4, 0.02)], INK);
    let spikes: &[(f32, f32, f32)] = match lash {
        2 => &[(0.95, 0.34, 0.12), (0.72, 0.30, 0.26), (0.44, 0.18, 0.30)],
        3 => &[(0.80, 0.30, 0.26), (0.52, 0.18, 0.30)],
        _ => &[],
    };
    for (q, dx, dy) in spikes {
        let p = (w * q, rim(w * q) + 0.05);
        brush(c, &[(p.0, p.1, 0.12), (p.0 + dx * 0.5, p.1 + dy * 0.62, 0.07), (p.0 + dx, p.1 + dy, 0.0)], INK);
    }
    if lash >= 2 {
        for (q, dx, dy) in [(0.78, 0.13, -0.17), (0.50, 0.07, -0.19)] {
            let p = (w * q, b(w * q));
            brush(c, &[(p.0, p.1, 0.075), (p.0 + dx, p.1 + dy, 0.0)], INK);
        }
    }
}

fn brow(c: &mut Canvas, f: &Face, look: &Look, k: &Kind, side: f32, hair: Rgb) {
    let (w, h) = (k.wide, k.high);
    let l = (hair[0] as u32 * 3 + hair[1] as u32 * 6 + hair[2] as u32) / 10;
    let ink = if l < 80 { INK } else { mix(hair, INK, 0.50) };
    let up = h * 1.45 + f.brow() * 1.7 + if side > 0.0 { f.lift() * 1.5 } else { -f.lift() * 0.4 };
    let s = f.slant() * 0.95;
    let fat = [0.085, 0.20, 0.145, 0.21][look.brow as usize % 4] * if look.woman { 0.85 } else { 1.15 };
    let y = |x: f32| up + s * (x - 0.1) + f.bend() * 0.24 * (1.0 - x * x);
    let list: Vec<(f32, f32, f32)> = match look.brow % 4 {
        2 => vec![(-w * 1.0, y(-0.95) - 0.02, 0.05), (-w * 0.55, y(-0.5), fat), (w * 0.35, y(0.45) + 0.13, fat), (w * 1.22, y(0.98) - 0.10, 0.0)],
        3 => vec![(-w * 0.85, y(-0.9), fat * 0.8), (-w * 0.45, y(-0.5) + 0.02, fat), (w * 0.10, y(0.0) + 0.02, 0.02)],
        _ => vec![(-w * 1.0, y(-0.95) - 0.01, fat * 0.55), (-w * 0.45, y(-0.45), fat), (w * 0.35, y(0.4) + 0.03, fat * 0.8), (w * 1.12, y(1.0) - 0.06, 0.0)],
    };
    brush(c, &list, ink);
}

fn mouth(c: &mut Canvas, f: &Face, look: &Look) {
    let base = c.to;
    // (Never quite in the middle.)
    c.to = base * Affine2::from_translation(v(0.06, -1.10));
    let lip: Option<Rgb> = [None, Some([0xf4, 0x7c, 0x78]), Some([0xd8, 0x26, 0x3c]), Some([0x8c, 0x35, 0x74]), Some([0x2a, 0x1c, 0x34])][look.lips as usize % 5];
    let line = |c: &mut Canvas, p: &[(f32, f32, f32)]| {
        if let Some(l) = lip {
            let fat: Vec<_> = p.iter().map(|(x, y, w)| (*x * 0.86, *y - 0.02, w * 1.0 + 0.10)).collect();
            brush(c, &fat, l);
        }
        brush(c, p, INK);
    };
    // Open: black all through; only clenched ones show teeth.
    let hole = |c: &mut Canvas, pts: &[(f32, f32, bool)], teeth: bool| {
        let p = round(pts);
        let m = c.wire(&p, if lip.is_some() { 0.15 } else { 0.085 }, true);
        c.paint(&m, color(lip.unwrap_or(INK)));
        c.fill(std::slice::from_ref(&p), color(if teeth { PAPER } else { INK }));
        if teeth {
            let m = c.wire(&p, 0.045, true);
            c.paint(&m, color(INK));
        }
    };
    match f.name {
        "calm" => line(c, &[(-0.24, 0.02, 0.0), (0.0, -0.05, 0.06), (0.25, 0.055, 0.0)]),
        "bored" => line(c, &[(-0.17, 0.0, 0.01), (0.0, 0.01, 0.055), (0.18, -0.01, 0.01)]),
        "smirk" => { line(c, &[(-0.20, -0.03, 0.0), (0.06, -0.04, 0.07), (0.30, 0.10, 0.03)]); brush(c, &[(0.27, 0.16, 0.0), (0.32, 0.09, 0.05), (0.30, 0.02, 0.0)], INK); }
        "focus" => line(c, &[(-0.19, -0.02, 0.0), (0.0, 0.015, 0.065), (0.19, -0.02, 0.0)]),
        "glare" => line(c, &[(-0.25, -0.07, 0.0), (0.0, 0.05, 0.075), (0.25, -0.07, 0.0)]),
        "sad" => line(c, &[(-0.17, -0.06, 0.0), (-0.02, 0.045, 0.06), (0.17, -0.08, 0.0)]),
        "sulk" => { line(c, &[(-0.13, -0.03, 0.0), (0.0, 0.05, 0.07), (0.13, -0.03, 0.0)]); brush(c, &[(-0.05, -0.10, 0.0), (0.0, -0.09, 0.04), (0.06, -0.10, 0.0)], INK); }
        "worry" => brush(c, &[(-0.28, -0.03, 0.02), (-0.14, 0.045, 0.06), (0.0, -0.035, 0.06), (0.14, 0.045, 0.06), (0.28, -0.03, 0.02)], INK),
        "squeeze" => {
            let p: Vec<Vec2> = (0..7).map(|i| v(-0.33 + 0.11 * i as f32, if i % 2 == 0 { -0.05 } else { 0.05 })).collect();
            let m = c.wire(&p, 0.065, false);
            c.paint(&m, color(INK));
        }
        "grit" | "wince" => {
            let t = if f.name == "wince" { 0.05 } else { 0.0 };
            hole(c, &[(-0.32, 0.05 - t, true), (0.0, 0.10, false), (0.32, 0.05 + t, true), (0.28, -0.10 + t, true), (0.0, -0.09, false), (-0.28, -0.10 - t, true)], true);
            for i in -2..=2 {
                let x = i as f32 * 0.11;
                brush(c, &[(x, 0.09, 0.022), (x, -0.09, 0.022)], INK);
            }
            brush(c, &[(-0.29, 0.0, 0.022), (0.0, 0.01, 0.026), (0.29, 0.0, 0.022)], INK);
        }
        "dazed" => hole(c, &[(-0.15, 0.03, false), (0.02, 0.09, false), (0.16, 0.0, false), (0.02, -0.10, false)], false),
        "gasp" => hole(c, &[(-0.10, 0.12, false), (0.10, 0.12, false), (0.13, -0.10, false), (-0.13, -0.10, false)], false),
        "grin" => hole(c, &[(-0.32, 0.08, true), (0.0, 0.045, false), (0.36, 0.12, true), (0.22, -0.12, false), (-0.08, -0.16, false)], false),
        "laugh" => hole(c, &[(-0.34, 0.12, true), (0.0, 0.09, false), (0.37, 0.15, true), (0.24, -0.19, false), (0.0, -0.28, false), (-0.22, -0.17, false)], false),
        "shout" => hole(c, &[(-0.27, 0.13, true), (0.0, 0.17, false), (0.30, 0.13, true), (0.25, -0.22, true), (0.0, -0.25, false), (-0.22, -0.22, true)], false),
        _ => line(c, &[(-0.2, 0.0, 0.0), (0.0, -0.02, 0.06), (0.2, 0.0, 0.0)]),
    }
    c.to = base;
}

/// The faces side by side, four to a row, each `n` dots wide and high, from the canvas' top left corner.
pub fn sheet(c: &mut Canvas, look: &Look, faces: &[(Face, bool)], n: usize) {
    let half = n as f32 / 2.0;
    let k = half / (HALF * 10.0);
    for (j, (f, shut)) in faces.iter().enumerate() {
        // (The first of the last row is the club's sign.)
        let j = if j < 16 { j } else { j + 1 };
        let (x, y) = ((j % 4 * n) as f32, (j / 4 * n) as f32);
        (c.to, c.clip) = (Affine2::IDENTITY, None);
        let r = n as f32;
        c.clip = Some(c.inside(&[vec![v(x + 2.0, y + 2.0), v(x + r - 2.0, y + 2.0), v(x + r - 2.0, y + r - 2.0), v(x + 2.0, y + r - 2.0)]]));
        // (Seen from in front their right is on the left.)
        c.to = Affine2::from_translation(v(x + half, y + half)) * Affine2::from_scale(v(-k, -k));
        draw(c, f, look, *shut);
    }
    (c.to, c.clip) = (Affine2::IDENTITY, None);
}
