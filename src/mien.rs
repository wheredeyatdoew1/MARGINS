//! A pilot's face, drawn flat: large eyes with rings in them under a heavy lid, a small mouth off the middle, a spot of a
//! nose. Units: 0.1 m on the head, (0, 0) its middle; y is up, +x the pilot's right.

use crate::canvas::{Canvas, color, oval};
use crate::clay::{Rgb, mix};
use crate::crew::{EYE, HALF, Look, SHADE, SKIN, TINT};
use crate::faces::{self, Face};
use glam::{Affine2, Vec2};

const INK: Rgb = [0x17, 0x11, 0x1f];
const PAPER: Rgb = [0xff, 0xfc, 0xf4];
const TONGUE: Rgb = [0xf0, 0x6a, 0x7c];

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
    if look.beard == 1 {
        // A day or two without shaving.
        c.alpha = 0.26;
        c.fill(&[round(&[(-1.95, -0.30, true), (-1.45, -0.74, false), (-0.80, -0.96, false), (-0.34, -0.90, false), (0.0, -0.87, false), (0.34, -0.90, false), (0.80, -0.96, false), (1.45, -0.74, false), (1.95, -0.30, true), (1.95, -2.1, true), (-1.95, -2.1, true)])], color(mix(hair, INK, 0.45)));
        c.alpha = 1.0;
    }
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
    const ROSE: Rgb = [0xf0, 0x5a, 0x72];
    let red = f.blush().max(match f.flush() { 1 => 0.55, 2 | 3 => 1.0, _ => 0.0 });
    if f.flush() >= 2 {
        // (Hot under it, too.)
        c.alpha = if f.flush() == 4 { 0.62 } else { 0.30 };
        for s in [1.0f32, -1.0] {
            c.fill(&[oval(s * 1.10, -0.82, if f.flush() == 4 { 0.27 } else { 0.40 }, 0.17)], color(ROSE));
        }
        if f.flush() == 3 {
            c.fill(&[oval(0.0, -0.76, 1.05, 0.15)], color(ROSE));
        }
        c.alpha = 1.0;
    }
    if red > 0.05 {
        c.alpha = red.min(1.0);
        let stroke = |c: &mut Canvas, s: f32, x: f32| c.fill(&[vec![v(s * x, -0.90), v(s * (x + 0.10), -0.74), v(s * (x + 0.155), -0.74), v(s * (x + 0.055), -0.90)]], color(ROSE));
        for s in [1.0f32, -1.0] {
            for i in 0..3 {
                stroke(c, s, 0.92 + 0.17 * i as f32);
            }
        }
        if f.flush() == 3 {
            for i in 0..5 {
                stroke(c, 1.0, -0.44 + 0.17 * i as f32);
            }
        }
        c.alpha = 1.0;
    }
    if f.has(faces::GLOOM) {
        // Lines down from the brow, over a shadow.
        c.alpha = 0.42;
        c.fill(&[vec![v(-1.75, 1.6), v(1.75, 1.6), v(1.75, 0.34), v(0.0, 0.16), v(-1.75, 0.34)]], color([0x35, 0x35, 0x86]));
        c.alpha = 1.0;
        for i in 0..5 {
            let x = -0.44 + 0.22 * i as f32;
            brush(c, &[(x, 1.0, 0.05), (x, 0.55, 0.045), (x, [0.12, 0.30, 0.02, 0.26, 0.10][i], 0.0)], [0x2c, 0x2a, 0x62]);
        }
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
    if f.sweat() > 0.05 || f.has(faces::SWEAT) {
        drop(-1.52, 0.22, 0.8 + 0.4 * f.sweat().max(if f.has(faces::SWEAT) { 0.8 } else { 0.0 }));
    }
    if f.tear() > 0.05 || f.has(faces::TEARS) {
        drop(1.22, -0.86, 0.9);
        drop(-1.12, -0.82, 0.7);
    }
    signs(c, f);
}

/// What only shows in drawings: anger, steam, sparkles, a question, a start.
fn signs(c: &mut Canvas, f: &Face) {
    if f.has(faces::VEIN) {
        // Four bent strokes round a middle.
        let at = v(-1.36, 0.50);
        for i in 0..4 {
            let q = Vec2::from_angle(std::f32::consts::FRAC_PI_2 * i as f32 + 0.2);
            let p = |x: f32, y: f32, w: f32| { let r = at + q.rotate(v(x, y)); (r.x, r.y, w) };
            brush(c, &[p(0.06, 0.25, 0.03), p(0.075, 0.075, 0.10), p(0.25, 0.06, 0.03)], [0xe0, 0x1f, 0x35]);
        }
    }
    if f.has(faces::STEAM) {
        // Puffs from both sides of the nose.
        for s in [1.0f32, -1.0] {
            let at = v(s * 0.42, -0.86);
            let puff: Vec<Vec<Vec2>> = [(0.0, 0.0, 0.10), (0.15, 0.05, 0.13), (0.32, 0.03, 0.10), (0.20, -0.07, 0.10)].iter().map(|(x, y, r)| oval(at.x + s * x, at.y + y, *r, r * 0.86)).collect();
            for p in &puff {
                let m = c.wire(p, 0.05, true);
                c.paint(&m, color(INK));
            }
            for p in puff {
                c.fill(&[p], color([0xff, 0xff, 0xff]));
            }
        }
    }
    let star = |c: &mut Canvas, x: f32, y: f32, r: f32, ink: Rgb| c.fill(&[(0..8).map(|i| v(x, y) + Vec2::from_angle(std::f32::consts::FRAC_PI_4 * i as f32) * if i % 2 == 1 { r * 0.30 } else { r }).collect()], color(ink));
    if f.has(faces::SPARKLES) {
        for (x, y, r) in [(1.50, 0.42, 0.24), (1.24, 0.70, 0.13), (-1.48, -0.62, 0.20), (-1.30, -0.96, 0.11), (1.46, -0.70, 0.12)] {
            star(c, x, y, r * 1.35, INK);
            star(c, x, y, r, [0xff, 0xe2, 0x4a]);
        }
    }
    if f.has(faces::QUESTION) {
        let at = v(1.42, 0.40);
        let p = |x: f32, y: f32, w: f32| (at.x - x, at.y + y, w);
        for (ink, more) in [(INK, 0.09), ([0xff, 0xd8, 0x3d], 0.0)] {
            brush(c, &[p(-0.13, 0.13, 0.06 + more), p(-0.06, 0.25, 0.10 + more), p(0.10, 0.22, 0.11 + more), p(0.10, 0.06, 0.10 + more), p(0.0, -0.03, 0.09 + more), p(0.0, -0.12, 0.08 + more)], ink);
            c.fill(&[oval(at.x, at.y - 0.25, 0.06 + more * 0.5, 0.06 + more * 0.5)], color(ink));
        }
    }
    if f.has(faces::SHOCK) {
        // Three wedges away from the temple.
        for (a, r) in [(24.0f32, 0.34), (52.0, 0.40), (80.0, 0.34)] {
            let d = Vec2::from_angle(a.to_radians());
            let (from, to) = (v(1.12, 0.40) + d * 0.10, v(1.12, 0.40) + d * (0.10 + r));
            let w = d.perp() * 0.055;
            c.fill(&[vec![from, to + w, to - w]], color(INK));
        }
    }
}

/// Eyes that are something else, in their place and about as large as theirs are.
fn odd(c: &mut Canvas, f: &Face, k: &Kind, side: f32, iris: Rgb) {
    let (w, h) = (k.wide, k.high.max(0.42));
    let rim = |c: &mut Canvas, p: Vec<Vec2>, ink: Rgb, wide: f32| {
        let m = c.wire(&p, wide, true);
        c.paint(&m, color(INK));
        c.fill(&[p], color(ink));
    };
    match f.odd() {
        faces::STARS => {
            let p: Vec<Vec2> = (0..10).map(|i| Vec2::from_angle(std::f32::consts::PI * (0.5 + 0.2 * i as f32)) * v(w, h * 1.10) * if i % 2 == 1 { 0.50 } else { 1.06 }).collect();
            rim(c, p, [0xff, 0xd8, 0x3d], 0.13);
            c.fill(&[oval(-side * w * 0.16, h * 0.20, 0.075, 0.075)], color(PAPER));
        }
        faces::HEARTS => {
            let p: Vec<Vec2> = (0..48).map(|i| { let t = i as f32 / 48.0 * std::f32::consts::TAU; let (s, q) = t.sin_cos(); v(w * 0.98 * s * s * s, h * (0.98 * q - 0.38 * (2.0 * t).cos() - 0.15 * (3.0 * t).cos() - 0.06 * (4.0 * t).cos()) + h * 0.08) }).collect();
            rim(c, p, [0xf2, 0x3d, 0x62], 0.13);
            c.fill(&[oval(-w * 0.42, h * 0.42, 0.085, 0.065)], color(PAPER));
        }
        faces::CROSSES => for s in [1.0f32, -1.0] {
            brush(c, &[(-w * 0.72, s * h * 0.72, 0.03), (0.0, 0.0, 0.17), (w * 0.72, -s * h * 0.72, 0.03)], INK);
        },
        faces::DOTS => c.fill(&[oval(0.0, -h * 0.05, 0.13, 0.20)], color(INK)),
        faces::BLANK => {
            rim(c, oval(0.0, 0.0, w * 0.90, h * 0.98), PAPER, 0.12);
            brush(c, &[(-w * 0.98, h * 0.12, 0.0), (-w * 0.66, h * 0.72, 0.12), (0.0, h * 1.02, 0.18), (w * 0.68, h * 0.74, 0.17), (w * 1.06, h * 0.16, 0.0)], INK);
        }
        faces::LINES => brush(c, &[(-w * 0.86, 0.0, 0.08), (0.0, 0.0, 0.14), (w * 0.86, 0.0, 0.08)], INK),
        faces::STREAMS => {
            // Shut, and it runs down from them.
            let y = -h * 0.04;
            let p = vec![v(-w * 0.44, y), v(w * 0.56, y), v(w * 0.62, -1.02), v(w * 0.40, -1.16), v(-w * 0.26, -1.16), v(-w * 0.50, -1.02)];
            let m = c.wire(&p, 0.05, true);
            c.paint(&m, color(INK));
            c.fill(&[p], color([0x9f, 0xe4, 0xff]));
            for x in [-w * 0.16, w * 0.22] {
                brush(c, &[(x, y - 0.12, 0.0), (x, -0.62, 0.05), (x, -0.98, 0.0)], PAPER);
            }
            brush(c, &[(-w * 1.0, y + h * 0.28, 0.0), (-w * 0.45, y - h * 0.08, 0.12), (w * 0.35, y - h * 0.08, 0.17), (w * 1.05, y + h * 0.30 + k.lift * 0.3, 0.04)], INK);
        }
        _ => {}
    }
    let _ = iris;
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
    if (1..faces::SHINY).contains(&f.odd()) && !(shut && matches!(f.odd(), faces::STARS | faces::HEARTS | faces::DOTS | faces::BLANK)) {
        return odd(c, f, k, side, iris);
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
    if f.odd() == faces::SHINY {
        // All light: large ones in them, and small ones.
        for (dx, dy, a, b) in [(-0.34, 0.34, 0.30, 0.34), (0.36, -0.36, 0.20, 0.22), (0.38, 0.26, 0.10, 0.11), (-0.30, -0.44, 0.09, 0.10)] {
            c.fill(&[oval(x + side * rx * dx, y + ry * dy, rx * a, ry * b)], color(PAPER));
        }
    }
    // (The same shade on the iris, in a darker tone, so its colour stays its own.)
    let inner = c.inside(&[oval(x, y, rx, ry)]);
    let whole = c.clip.take();
    c.clip = Some(match &whole { Some(w) => inner.both(w), None => inner });
    c.alpha = if f.odd() == faces::SHINY { 0.16 } else { 0.42 };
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

/// The place `t` (0 to 1) of the way along a mouth that is shut.
fn along(p: &[(f32, f32, f32)], t: f32) -> Vec2 {
    let x = t * (p.len() - 1) as f32;
    let i = (x as usize).min(p.len() - 2);
    let q = |j: usize| v(p[j].0, p[j].1);
    let (b, c) = (q(i), q(i + 1));
    let a = if i == 0 { b * 2.0 - c } else { q(i - 1) };
    let d = if i + 2 >= p.len() { c * 2.0 - b } else { q(i + 2) };
    let k = x - i as f32;
    (b * 2.0 + (c - a) * k + (a * 2.0 - b * 5.0 + c * 4.0 - d) * k * k + (b * 3.0 - a - c * 3.0 + d) * k * k * k) * 0.5
}

/// The edge of an open mouth above its corners and below them, both from left to right. `sharp`: it has corners; a
/// round one is parted halfway up.
fn halves(p: &[Vec2], sharp: bool) -> [Vec<Vec2>; 2] {
    let n = p.len();
    let mid = p.iter().map(|q| q.y).fold(f32::MIN, f32::max) * 0.5 + p.iter().map(|q| q.y).fold(f32::MAX, f32::min) * 0.5;
    let end = |s: f32| (0..n).max_by(|a, b| { let w = |k: usize| s * p[k].x - if sharp { 0.0 } else { 4.0 * (p[k].y - mid).abs() }; w(*a).total_cmp(&w(*b)) }).unwrap_or(0);
    let (l, r) = (end(-1.0), end(1.0));
    let walk = |from: usize, to: usize| -> Vec<Vec2> { (0..=(to + n - from) % n).map(|k| p[(from + k) % n]).collect() };
    let (one, mut two) = (walk(l, r), walk(r, l));
    two.reverse();
    let high = |q: &[Vec2]| q.iter().map(|x| x.y).sum::<f32>() / q.len() as f32;
    if high(&one) > high(&two) { [one, two] } else { [two, one] }
}

/// Two lips on a mouth whose upper edge is `up` and whose lower one is `low`: the upper with its bow, thin towards the
/// corners, the lower one fuller and shorter. They never meet: at the corners there is only skin.
fn lips(c: &mut Canvas, up: &[Vec2], low: &[Vec2], k: f32, ink: Rgb) {
    // (By how far it is along the edge, not by how many corners that has.)
    let even = |p: &[Vec2]| -> Vec<Vec2> {
        let mut far = vec![0.0f32];
        p.windows(2).for_each(|w| far.push(far[far.len() - 1] + w[0].distance(w[1])));
        let all = far[far.len() - 1].max(1e-4);
        (0..=40).map(|i| {
            let x = all * i as f32 / 40.0;
            let j = far.partition_point(|f| *f < x).clamp(1, p.len() - 1);
            p[j - 1].lerp(p[j], ((x - far[j - 1]) / (far[j] - far[j - 1]).max(1e-5)).clamp(0.0, 1.0))
        }).collect()
    };
    let mut lip = |p: &[Vec2], side: f32, from: f32, wide: &dyn Fn(f32) -> f32| {
        let p = even(p);
        let n = p.len() - 1;
        let (a, b) = ((from * n as f32) as usize, n - (from * n as f32) as usize);
        let mut out: Vec<Vec2> = (a..=b).map(|i| p[i] - v(0.0, side * 0.012)).collect();
        out.extend((a..=b).rev().map(|i| {
            // (Evened out: a corner in the edge is none in the lip.)
            let d = (p[(i + 5).min(n)] - p[i.saturating_sub(5)]).normalize_or(Vec2::X).perp() * side;
            let d = (d + v(0.0, side * 0.9)).normalize_or(v(0.0, side));
            p[i] + d * wide((i - a) as f32 / (b - a) as f32) * k
        }));
        c.fill(&[out], color(ink));
    };
    let arch = |t: f32, q: f32| (t * std::f32::consts::PI).sin().max(0.0).powf(q);
    lip(up, 1.0, 0.04, &|t| arch(t, 0.9) * (0.098 - 0.036 * (-((t - 0.5) / 0.085).powi(2)).exp()));
    let full = 0.122 * ((low[low.len() - 1].x - low[0].x) / 0.40).clamp(0.60, 1.0);
    // (Down the sides of a mouth that is wide open there is none of it.)
    let p = even(low);
    let flat = |i: usize| (p[i + 1] - p[i]).normalize_or(Vec2::X).x > 0.32;
    let from = (0..20).find(|i| flat(*i)).unwrap_or(4).max((0..20).find(|i| flat(39 - *i)).unwrap_or(4));
    lip(low, -1.0, (from as f32 / 40.0).clamp(0.08, 0.34), &|t| full * arch(t, 0.75));
    // (A spot of light on it.)
    let at = |i: usize, y: f32, w: f32| (p[i].x, p[i].y - y * k, w);
    brush(c, &[at(15, 0.45 * full, 0.0), at(18, 0.54 * full, 0.026), at(21, 0.54 * full, 0.0)], mix(ink, [0xff, 0xff, 0xff], 0.45));
}

fn mouth(c: &mut Canvas, f: &Face, look: &Look) {
    let base = c.to;
    // (Never quite in the middle.)
    c.to = base * Affine2::from_translation(v(0.06, -1.10));
    let lip: Option<Rgb> = [None, Some([0xf4, 0x7c, 0x78]), Some([0xd8, 0x26, 0x3c]), Some([0x8c, 0x35, 0x74]), Some([0x2a, 0x1c, 0x34])][look.lips as usize % 5];
    let line = |c: &mut Canvas, p: &[(f32, f32, f32)]| {
        if let Some(l) = lip {
            let (from, to) = (p[0], p[p.len() - 1]);
            // (Shut they lie on each other: the line between them is where both of them begin.)
            let mid: Vec<Vec2> = (0..=32).map(|i| along(p, i as f32 / 32.0)).collect();
            lips(c, &mid, &mid, 0.80 + 0.5 * (to.0 - from.0).abs().min(0.6), l);
        }
        brush(c, p, INK);
    };
    // Open: black all through; only clenched ones show teeth.
    let hole = |c: &mut Canvas, pts: &[(f32, f32, bool)], teeth: bool| {
        let p = round(pts);
        if let Some(l) = lip {
            let [up, low] = halves(&p, pts.iter().any(|q| q.2));
            lips(c, &up, &low, 1.0, l);
        }
        let m = c.wire(&p, if lip.is_some() { 0.040 } else { 0.085 }, true);
        c.paint(&m, color(INK));
        c.fill(std::slice::from_ref(&p), color(if teeth { PAPER } else { INK }));
        if teeth {
            let m = c.wire(&p, 0.045, true);
            c.paint(&m, color(INK));
        }
    };
    match f.mouth() {
        "calm" => line(c, &[(-0.24, 0.02, 0.0), (0.0, -0.05, 0.06), (0.25, 0.055, 0.0)]),
        "bored" => line(c, &[(-0.17, 0.0, 0.01), (0.0, 0.01, 0.055), (0.18, -0.01, 0.01)]),
        "smirk" => { line(c, &[(-0.20, -0.03, 0.0), (0.06, -0.04, 0.07), (0.30, 0.10, 0.03)]); brush(c, &[(0.27, 0.16, 0.0), (0.32, 0.09, 0.05), (0.30, 0.02, 0.0)], INK); }
        "focus" => line(c, &[(-0.19, -0.02, 0.0), (0.0, 0.015, 0.065), (0.19, -0.02, 0.0)]),
        "glare" => line(c, &[(-0.25, -0.07, 0.0), (0.0, 0.05, 0.075), (0.25, -0.07, 0.0)]),
        "sad" => line(c, &[(-0.17, -0.06, 0.0), (-0.02, 0.045, 0.06), (0.17, -0.08, 0.0)]),
        "sulk" => { line(c, &[(-0.13, -0.03, 0.0), (0.0, 0.05, 0.07), (0.13, -0.03, 0.0)]); brush(c, &[(-0.05, -0.10, 0.0), (0.0, -0.09, 0.04), (0.06, -0.10, 0.0)], INK); }
        "worry" => {
            if let Some(l) = lip {
                let mid: Vec<Vec2> = (0..=32).map(|i| v(-0.27 + 0.54 * i as f32 / 32.0, 0.0)).collect();
                lips(c, &mid, &mid, 1.15, l);
            }
            brush(c, &[(-0.28, -0.03, 0.02), (-0.14, 0.045, 0.06), (0.0, -0.035, 0.06), (0.14, 0.045, 0.06), (0.28, -0.03, 0.02)], INK);
        }
        "squeeze" => {
            if let Some(l) = lip {
                let mid: Vec<Vec2> = (0..=32).map(|i| v(-0.31 + 0.62 * i as f32 / 32.0, 0.0)).collect();
                lips(c, &mid, &mid, 1.25, l);
            }
            let p: Vec<Vec2> = (0..7).map(|i| v(-0.33 + 0.11 * i as f32, if i % 2 == 0 { -0.05 } else { 0.05 })).collect();
            let m = c.wire(&p, 0.065, false);
            c.paint(&m, color(INK));
        }
        "grit" | "wince" => {
            let t = if f.mouth() == "wince" { 0.05 } else { 0.0 };
            hole(c, &[(-0.32, 0.05 - t, true), (0.0, 0.10, false), (0.32, 0.05 + t, true), (0.28, -0.10 + t, true), (0.0, -0.09, false), (-0.28, -0.10 - t, true)], true);
            for i in -2..=2 {
                let x = i as f32 * 0.11;
                let y = t * x / 0.32;
                brush(c, &[(x, y + 0.085, 0.022), (x, y - 0.085, 0.022)], INK);
            }
            brush(c, &[(-0.29, -0.9 * t, 0.022), (0.0, 0.01, 0.026), (0.29, 0.9 * t, 0.022)], INK);
        }
        "dazed" => hole(c, &[(-0.15, 0.03, false), (0.02, 0.09, false), (0.16, 0.0, false), (0.02, -0.10, false)], false),
        "gasp" => hole(c, &[(-0.10, 0.12, false), (0.10, 0.12, false), (0.13, -0.10, false), (-0.13, -0.10, false)], false),
        "grin" => hole(c, &[(-0.32, 0.08, true), (0.0, 0.045, false), (0.36, 0.12, true), (0.22, -0.12, false), (-0.08, -0.16, false)], false),
        "laugh" => hole(c, &[(-0.34, 0.12, true), (0.0, 0.09, false), (0.37, 0.15, true), (0.24, -0.19, false), (0.0, -0.28, false), (-0.22, -0.17, false)], false),
        "shout" => hole(c, &[(-0.27, 0.13, true), (0.0, 0.17, false), (0.30, 0.13, true), (0.25, -0.22, true), (0.0, -0.25, false), (-0.22, -0.22, true)], false),
        "wow" => hole(c, &[(-0.13, 0.15, false), (0.13, 0.15, false), (0.20, -0.10, false), (0.0, -0.27, false), (-0.20, -0.10, false)], false),
        "cat" => {
            line(c, &[(-0.36, 0.05, 0.0), (-0.19, -0.095, 0.075), (0.0, 0.045, 0.06), (0.19, -0.095, 0.075), (0.36, 0.05, 0.0)]);
        }
        "tongue" => {
            line(c, &[(-0.28, 0.03, 0.0), (0.0, -0.045, 0.07), (0.30, 0.07, 0.0)]);
            let p = round(&[(-0.02, -0.045, true), (0.21, 0.0, true), (0.23, -0.17, false), (0.11, -0.26, false), (-0.01, -0.19, false)]);
            let m = c.wire(&p, 0.055, true);
            c.paint(&m, color(INK));
            c.fill(&[p], color(TONGUE));
            brush(c, &[(0.10, -0.05, 0.0), (0.105, -0.12, 0.03), (0.11, -0.19, 0.0)], INK);
        }
        "fangs" => {
            hole(c, &[(-0.32, 0.09, true), (0.0, 0.05, false), (0.34, 0.11, true), (0.22, -0.15, false), (-0.18, -0.16, false)], false);
            for x in [-0.19f32, 0.20] {
                c.fill(&[vec![v(x - 0.055, 0.075), v(x + 0.055, 0.075), v(x, -0.055)]], color(PAPER));
            }
        }
        "triangle" => hole(c, &[(0.0, 0.13, true), (0.19, -0.14, true), (-0.19, -0.14, true)], false),
        "drool" => {
            hole(c, &[(-0.20, 0.05, false), (0.02, 0.08, false), (0.22, 0.04, false), (0.02, -0.12, false)], false);
            let p = round(&[(0.15, -0.04, true), (0.235, -0.02, true), (0.25, -0.22, false), (0.19, -0.30, false), (0.14, -0.20, false)]);
            let m = c.wire(&p, 0.04, true);
            c.paint(&m, color(INK));
            c.fill(&[p], color([0x9f, 0xe4, 0xff]));
        }
        "whistle" => {
            hole(c, &[(0.06, 0.055, false), (0.14, 0.0, false), (0.06, -0.055, false), (-0.02, 0.0, false)], false);
            for (x, y) in [(-0.09, 0.09), (-0.09, -0.09)] {
                brush(c, &[(x, y, 0.0), (x - 0.03, y * 0.4, 0.045), (x + 0.02, 0.0, 0.0)], INK);
            }
        }
        "bite" => {
            line(c, &[(-0.26, 0.03, 0.0), (0.0, -0.02, 0.07), (0.27, 0.05, 0.0)]);
            let p = vec![v(-0.10, -0.010), v(0.12, -0.002), v(0.11, -0.105), v(-0.09, -0.110)];
            let m = c.wire(&p, 0.040, true);
            c.paint(&m, color(INK));
            c.fill(&[p], color(PAPER));
            brush(c, &[(0.01, -0.01, 0.02), (0.01, -0.105, 0.02)], INK);
        }
        "beam" => {
            hole(c, &[(-0.38, 0.12, true), (0.0, 0.06, false), (0.42, 0.15, true), (0.26, -0.18, false), (0.0, -0.26, false), (-0.24, -0.17, false)], false);
            c.fill(&[round(&[(-0.31, 0.085, true), (0.0, 0.035, false), (0.34, 0.11, true), (0.27, 0.015, true), (0.0, -0.05, false), (-0.25, -0.005, true)])], color(PAPER));
            c.fill(&[round(&[(-0.14, -0.165, false), (0.02, -0.12, false), (0.17, -0.165, false), (0.02, -0.235, false)])], color(TONGUE));
        }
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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn lips_dont_go_round_the_corners() {
        let n = 380usize;
        for name in ["calm", "glare", "grit", "wince", "dazed", "gasp", "grin", "laugh", "shout"] {
            let mut c = Canvas::new(n, n);
            let look = Look { woman: true, lips: 2, ..Default::default() };
            c.fill(&[vec![v(0.0, 0.0), v(n as f32, 0.0), v(n as f32, n as f32), v(0.0, n as f32)]], color(SKIN[0]));
            sheet(&mut c, &look, &[(crate::faces::named(name), false)], n);
            let px = c.rgba();
            // (Below the eyes and the nose, where only the mouth is.)
            let mut far = [[n, 0], [n, 0]];
            for y in n * 71 / 100..n * 90 / 100 {
                for x in n * 38 / 100..n * 60 / 100 {
                    let p = &px[4 * (y * n + x)..];
                    let (r, g, b) = (p[0] as i32, p[1] as i32, p[2] as i32);
                    let which = if r < 70 && g < 70 && b < 80 { 0 } else if r > 190 && g < 60 && b < 90 { 1 } else { continue };
                    far[which] = [far[which][0].min(x), far[which][1].max(x)];
                }
            }
            let [ink, lip] = far;
            assert!(lip[1] > lip[0] + 8, "{name}: no lips");
            // (A ring as it was once stands out by five and more.)
            assert!(lip[0] + 3 > ink[0] && lip[1] < ink[1] + 3, "{name}: lips {lip:?} round a mouth {ink:?}");
        }
    }
}
