//! A pilot's face, drawn flat, as `robots/face.js` draws it: eyes with their brows, a mouth and makeup. Units: 1 is half
//! the face's width; (0, 0) is between the eyes; y is up.

use crate::canvas::{Canvas, bow, color, oval};
use crate::forge::Rgb;
use crate::mannequin::{EYE, EYES, HALF, Look, MID, SKIN, TINT, UNIT};
use glam::{Affine2, Vec2};
use serde::Deserialize;
use std::sync::LazyLock;

/// One face: lids and pupils, brows, what else shows, and how the head is held (degrees, and how much it trembles).
#[derive(Clone, Copy)]
pub struct Face {
    pub name: &'static str,
    mouth: usize,
    top: f32,
    bot: f32,
    tilt: f32,
    arc: f32,
    squeeze: f32,
    spiral: f32,
    wink: f32,
    pupil: f32,
    x: f32,
    y: f32,
    brow: f32,
    slant: f32,
    bend: f32,
    lift: f32,
    blush: f32,
    sweat: f32,
    tear: f32,
    pub nod: f32,
    pub turn: f32,
    pub roll: f32,
    pub shake: f32,
}

impl Face {
    pub fn top(&self) -> f32 { self.top }
    pub fn bot(&self) -> f32 { self.bot }
    pub fn tilt(&self) -> f32 { self.tilt }
    pub fn arc(&self) -> f32 { self.arc }
    pub fn squeeze(&self) -> f32 { self.squeeze }
    pub fn spiral(&self) -> f32 { self.spiral }
    pub fn wink(&self) -> f32 { self.wink }
    pub fn pupil(&self) -> f32 { self.pupil }
    pub fn x(&self) -> f32 { self.x }
    pub fn y(&self) -> f32 { self.y }
    pub fn brow(&self) -> f32 { self.brow }
    pub fn slant(&self) -> f32 { self.slant }
    pub fn bend(&self) -> f32 { self.bend }
    pub fn lift(&self) -> f32 { self.lift }
    pub fn blush(&self) -> f32 { self.blush }
    pub fn sweat(&self) -> f32 { self.sweat }
    pub fn tear(&self) -> f32 { self.tear }
}

const REST: Face = Face { name: "", mouth: SMILE, top: 1.0, bot: 0.0, tilt: 0.0, arc: 0.0, squeeze: 0.0, spiral: 0.0, wink: 0.0, pupil: 1.0, x: 0.0, y: 0.0, brow: 0.0, slant: 0.0, bend: 0.25, lift: 0.0, blush: 0.0, sweat: 0.0, tear: 0.0, nod: 0.0, turn: 0.0, roll: 0.0, shake: 0.0 };

const SMILE: usize = 0;
const LINE: usize = 1;
const FIRM: usize = 2;
const SMIRK: usize = 3;
const FROWN: usize = 4;
const SAD: usize = 5;
const POUT: usize = 6;
const WAVE: usize = 7;
const ZIGZAG: usize = 8;
const GRIT: usize = 9;
const WINCE: usize = 10;
const SLACK: usize = 11;
const GASP: usize = 12;
const GRIN: usize = 13;
const LAUGH: usize = 14;
const SHOUT: usize = 15;

pub const LIBRARY: [Face; 16] = [
    Face { name: "calm", mouth: SMILE, top: 0.86, bot: 0.02, ..REST },
    Face { name: "bored", mouth: LINE, top: 0.46, y: -0.10, brow: -0.04, bend: 0.05, roll: 5.0, nod: 3.0, ..REST },
    Face { name: "smirk", mouth: SMIRK, top: 0.72, bot: 0.14, tilt: 0.16, lift: 0.13, x: 0.10, roll: -5.0, turn: -6.0, ..REST },
    Face { name: "focus", mouth: FIRM, top: 0.70, bot: 0.20, tilt: 0.24, slant: 0.20, brow: -0.09, bend: 0.06, pupil: 0.94, nod: 4.0, ..REST },
    Face { name: "glare", mouth: FROWN, top: 0.58, bot: 0.26, tilt: 0.50, slant: 0.46, brow: -0.15, bend: 0.0, pupil: 0.80, nod: 8.0, ..REST },
    Face { name: "grit", mouth: GRIT, top: 0.62, bot: 0.30, tilt: 0.44, slant: 0.42, brow: -0.13, bend: 0.02, pupil: 0.84, sweat: 0.6, shake: 0.5, nod: 6.0, ..REST },
    Face { name: "squeeze", mouth: ZIGZAG, squeeze: 1.0, slant: 0.36, brow: -0.16, sweat: 1.0, shake: 1.0, nod: 7.0, roll: 4.0, ..REST },
    Face { name: "worry", mouth: WAVE, top: 0.96, tilt: -0.24, slant: -0.34, brow: 0.06, bend: 0.10, pupil: 0.80, sweat: 1.0, x: 0.12, turn: 5.0, ..REST },
    Face { name: "gasp", mouth: GASP, top: 1.18, slant: -0.10, brow: 0.24, bend: 0.34, pupil: 0.62, nod: -6.0, ..REST },
    Face { name: "wince", mouth: WINCE, top: 0.60, bot: 0.30, wink: 1.0, tilt: 0.20, slant: 0.26, brow: -0.10, roll: 9.0, turn: 8.0, nod: 5.0, ..REST },
    Face { name: "dazed", mouth: SLACK, spiral: 1.0, slant: -0.16, brow: 0.10, roll: -10.0, nod: 6.0, ..REST },
    Face { name: "grin", mouth: GRIN, top: 0.92, bot: 0.40, brow: 0.12, bend: 0.40, blush: 0.5, nod: -3.0, ..REST },
    Face { name: "laugh", mouth: LAUGH, top: 0.02, arc: 1.0, brow: 0.16, bend: 0.42, blush: 1.0, nod: -9.0, roll: 4.0, ..REST },
    Face { name: "sulk", mouth: POUT, top: 0.62, tilt: 0.10, slant: 0.18, brow: -0.06, x: 0.42, y: 0.06, blush: 0.6, turn: 14.0, roll: 4.0, ..REST },
    Face { name: "sad", mouth: SAD, top: 0.70, tilt: -0.42, slant: -0.44, brow: 0.02, bend: 0.08, y: -0.20, tear: 1.0, nod: 9.0, ..REST },
    Face { name: "shout", mouth: SHOUT, top: 0.98, bot: 0.06, tilt: 0.52, slant: 0.50, brow: -0.03, bend: 0.02, pupil: 0.74, shake: 0.6, nod: -2.0, ..REST },
];

pub fn named(n: &str) -> Face {
    LIBRARY.iter().find(|f| f.name == n).copied().unwrap_or(LIBRARY[0])
}

/// What a pilot's face does when (robots/minds.json).
#[derive(Deserialize)]
pub struct Slot {
    pub id: String,
    pub rank: f32,
    pub hold: f32,
}
pub static SLOTS: LazyLock<Vec<Slot>> = LazyLock::new(|| {
    let v: serde_json::Value = serde_json::from_str(include_str!("../robots/minds.json")).unwrap_or_default();
    serde_json::from_value(v["slots"].clone()).unwrap_or_default()
});

/// The faces somebody of this temper has for all the slots.
pub fn set(temper: u32) -> [Face; 8] {
    static SETS: LazyLock<serde_json::Value> = LazyLock::new(|| serde_json::from_str::<serde_json::Value>(include_str!("../robots/minds.json")).unwrap_or_default()["sets"].clone());
    let own = &SETS[crate::temper::NAMES[temper as usize % 4]];
    std::array::from_fn(|k| named(SLOTS.get(k).and_then(|s| own[&s.id].as_str()).unwrap_or("calm")))
}

const INK: [f32; 3] = [0x1c as f32 / 255.0, 0x14 as f32 / 255.0, 0x28 as f32 / 255.0];
const PAPER: [f32; 3] = [1.0, 0xfd as f32 / 255.0, 0xf6 as f32 / 255.0];

fn v(x: f32, y: f32) -> Vec2 {
    Vec2::new(x, y)
}

/// A brush line that thins towards its ends.
fn stroke(c: &mut Canvas, pts: &[Vec2], w: f32, ends: f32, ink: [f32; 3]) {
    let n = (pts.len() - 1) as f32;
    let mut all = Vec::new();
    for (i, s) in pts.windows(2).enumerate() {
        let m = (s[0].distance(s[1]) / 0.008).ceil().max(2.0) as usize;
        for j in 0..=m {
            let u = j as f32 / m as f32;
            let k = (i as f32 + u) / n;
            let thin = (std::f32::consts::PI * k).sin().max(0.0).powf(0.6).max(0.3);
            all.push((s[0].lerp(s[1], u), w * 0.5 * (1.0 - ends + ends * thin)));
        }
    }
    let m = c.dabs(&all);
    c.paint(&m, ink);
}

fn curve(n: usize, f: impl Fn(f32) -> Vec2) -> Vec<Vec2> {
    (0..=n).map(|i| f(i as f32 / n as f32)).collect()
}

/// Lashes: where along the lid each grows (0 is the nose's side), and how far it reaches out and up, in eye sizes.
const LASHES: [&[[f32; 3]]; 5] = [
    &[], &[[0.90, 0.46, 0.10], [0.78, 0.40, 0.28]], &[[0.94, 0.66, 0.20]],
    &[[0.94, 0.42, 0.04], [0.84, 0.42, 0.20], [0.72, 0.32, 0.32], [0.58, 0.18, 0.36]], &[[0.90, 0.42, 0.12], [0.76, 0.34, 0.30], [-0.84, 0.28, -0.16], [-0.70, 0.16, -0.24]],
];
/// Freckles on one cheek.
const SPOTS: [[f32; 2]; 10] = [[0.30, -0.385], [0.44, -0.425], [0.57, -0.375], [0.37, -0.505], [0.52, -0.515], [0.67, -0.455], [0.22, -0.475], [0.62, -0.565], [0.75, -0.365], [0.46, -0.595]];

/// The eye's width, and how far from the middle it is.
const W: f32 = 0.252;
const GAP: f32 = 0.465;

struct Paints {
    iris: [f32; 3],
    brow: [f32; 3],
    skin: Rgb,
    high: f32,
    brow_wide: f32,
}

fn eyes(c: &mut Canvas, p: &Face, look: &Look, s: &Paints) {
    let base = c.to;
    let (w, h) = (W, s.high);
    let lashes = LASHES[look.lash as usize % 5];
    for side in [1.0f32, -1.0] {
        // (+x is outward.)
        c.to = base * Affine2::from_translation(v(side * GAP, 0.0)) * Affine2::from_scale(v(side, 1.0));
        let top = p.top * (1.0 - if side < 0.0 { p.wink } else { 0.0 });
        if p.spiral > 0.5 {
            c.oval(0.0, 0.0, w * 1.08, w * 1.08, PAPER);
            stroke(c, &curve(60, |k| v(w * k * (k * 15.0).cos() * side, w * k * (k * 15.0).sin())), 0.030, 0.0, INK);
            stroke(c, &curve(30, |k| v(w * 1.1 * (k * 6.283).cos(), w * 1.1 * (k * 6.283).sin())), 0.026, 0.0, INK);
        } else if p.squeeze > 0.5 {
            stroke(c, &[v(w * 0.95, h * 0.50), v(-w * 0.75, 0.0), v(w * 0.95, -h * 0.50)], 0.052, 0.5, INK);
        } else if top < 0.16 {
            let a = if p.arc > 0.5 { 1.0 } else { -0.7 };
            let low = if a > 0.0 { h * 0.22 } else { -h * 0.02 };
            stroke(c, &curve(20, |k| { let x = -1.08 + 2.16 * k; v(x * w, (1.0 - x * x) * h * 0.62 * a - low) }), 0.056, 0.7, INK);
            for [k, x, y] in lashes.iter().filter(|l| l[0] > 0.0) {
                let q = (k * 2.0 - 1.0) * w * 1.04;
                let b = (1.0 - (q / w) * (q / w)) * h * 0.62 * a - low;
                stroke(c, &[v(q, b), v(q + w * x, b + h * y * if a > 0.0 { 1.0 } else { -0.8 })], 0.030, 0.6, INK);
            }
        } else {
            let big = top.max(1.0);
            let lid = |x: f32| h * (-1.0 + 2.0 * top.min(1.0)) + p.tilt * h * 0.62 * (x / w);
            let low = |x: f32| -h * big + 2.0 * h * p.bot * (1.0 - (0.25 + (p.bot - 0.2).max(0.0) * 2.0) * (x / w) * (x / w));
            let (ww, hh) = (w * (1.0 + (big - 1.0) * 0.5), h * big);
            let lidded = top < 1.0 || p.tilt > 0.0;
            let mut open = vec![v(-1.0, low(-w))];
            open.extend((0..=20).map(|i| -w * 1.3 + 2.6 * w * i as f32 / 20.0).map(|x| v(x, low(x))));
            open.push(v(1.0, low(w)));
            open.extend(if lidded { [v(1.0, lid(w * 1.3)), v(-1.0, lid(-w * 1.3))] } else { [v(1.0, 1.0), v(-1.0, 1.0)] });
            let clip = c.inside(&[oval(0.0, 0.0, ww, hh)]).both(&c.inside(&[open]));
            c.paint(&clip, PAPER);
            let was = c.clip.replace(clip);
            let (ix, iy) = (side * p.x * w * 0.62 - w * 0.06, p.y * h * 0.5);
            let (rw, rh) = (w * 0.70 * p.pupil.sqrt(), h * 0.72 * p.pupil.sqrt());
            // One flat colour, a pupil and one light.
            c.oval(ix, iy, rw, rh, s.iris);
            c.oval(ix, iy, rw * 0.52 * p.pupil, rh * 0.52 * p.pupil, INK);
            c.oval(ix - side * rw * 0.34, iy + rh * 0.34, 0.036, 0.036, [1.0; 3]);
            c.clip = was;
            // Lines: heavy above, a thin one below.
            let rim = |x: f32| hh * (1.0 - (x / ww) * (x / ww)).max(0.0).sqrt();
            let tops = curve(26, |k| {
                let x = -ww + 2.03 * ww * k;
                let y = rim(x.clamp(-ww, ww)).min(if lidded { lid(x) } else { 9.0 });
                v(x, y.max(-rim(x)))
            });
            stroke(c, &tops, if look.lash == 0 { 0.050 } else { 0.062 }, 0.62, INK);
            stroke(c, &curve(20, |k| { let x = ww * (-0.62 + 1.24 * k); v(x, low(x).max(-rim(x))) }), 0.024, 0.8, INK);
            // (From the upper lid; a negative place is on the lower one.)
            for [k, x, y] in lashes {
                let q = tops[(k.abs() * 26.0).round() as usize];
                let b = if *k > 0.0 { q } else { v(q.x, low(q.x).max(-rim(q.x))) };
                stroke(c, &[b, v(b.x + w * x, b.y + h * y)], 0.032, 0.6, INK);
            }
        }
        let up = h * 1.36 + p.brow * 0.9 + if side > 0.0 { p.lift } else { -p.lift * 0.3 } - if p.arc > 0.5 { 0.02 } else { 0.0 };
        stroke(c, &curve(20, |k| { let q = 2.0 * k - 1.0; v(-w * 0.86 + w * 2.0 * k, up + p.slant * 0.42 * (k - 0.55) + p.bend * 0.22 * (1.0 - q * q) - 0.02) }), s.brow_wide, 0.55, s.brow);
        if p.blush > 0.05 {
            c.alpha = p.blush * 0.5;
            c.oval(w * 0.62, -h * 1.34, 0.115, 0.058, color([0xee, 0x6a, 0x6a]));
            c.alpha = 1.0;
        }
        let mut drop = |x: f32, y: f32, r: f32, a: f32| {
            let mut q = vec![v(x, y + r * 2.2)];
            q.extend(bow(v(x, y + r * 2.2), &[v(x + r * 1.5, y)], v(x, y - r)));
            q.extend(bow(v(x, y - r), &[v(x - r * 1.5, y)], v(x, y + r * 2.2)));
            c.alpha = (a * 1.4).min(1.0);
            c.fill(&[q.clone()], color([0xa9, 0xde, 0xf8]));
            let m = c.wire(&q, 0.012, true);
            c.paint(&m, color([0x4a, 0x7f, 0xb8]));
            c.alpha = 1.0;
        };
        if p.sweat > 0.05 && side < 0.0 {
            drop(w * 1.62, h * 0.62, 0.046, p.sweat);
        }
        if p.tear > 0.05 {
            drop(w * 0.72, -h * 1.10, 0.040, p.tear);
        }
    }
    c.to = base;
}

/// Under the eyes: makeup. A face's own blush always wins over the chosen one, which fades out as it comes.
fn makeup(c: &mut Canvas, p: &Face, look: &Look, s: &Paints) {
    let (h, w, own) = (s.high, W, (1.0 - p.blush / 0.3).max(0.0));
    let both = [1.0f32, -1.0];
    if let Some(hue) = [None, Some([0xe8, 0x62, 0x8c]), Some([0x7d, 0x3f, 0x9e]), Some([0x3f, 0x8f, 0xe0]), Some([0xe9, 0xb2, 0x3c])][look.shadow as usize % 5] {
        let was = c.clip.take();
        let over = c.inside(&[vec![v(-1.2, -h * 0.1), v(1.2, -h * 0.1), v(1.2, 2.0), v(-1.2, 2.0)]]);
        c.clip = Some(match &was { Some(w) => over.both(w), None => over });
        c.alpha = 0.62;
        for side in both {
            c.oval(side * (GAP + w * 0.06), h * 0.22, w * 1.16, h * 0.98, color(hue));
        }
        c.clip = was;
    }
    let red = color([0xf0, 0x56, 0x6e]);
    match look.blush % 4 {
        1 => for q in [1.0, 0.72] {
            for side in both {
                c.alpha = 0.22 * own;
                c.oval(side * (GAP + 0.14), -h * 1.38, 0.16 * q, 0.095 * q, red);
            }
        },
        2 => for side in both {
            c.alpha = 0.60 * own;
            c.oval(side * (GAP + 0.13), -h * 1.42, 0.125, 0.110, red);
        },
        3 => {
            c.alpha = 0.34 * own;
            let mut at = v(-0.74, -h * 1.12);
            let mut q = vec![at];
            for (by, to) in [(v(0.0, -h * 0.60), v(0.74, -h * 1.12)), (v(0.78, -h * 1.62), v(0.52, -h * 1.60)), (v(0.0, -h * 1.12), v(-0.52, -h * 1.60)), (v(-0.78, -h * 1.62), v(-0.74, -h * 1.12))] {
                q.extend(bow(at, &[by], to));
                at = to;
            }
            c.fill(&[q], red);
        }
        _ => {}
    }
    if !look.freckles.is_multiple_of(3) {
        // A darker shade of the skin.
        c.alpha = 0.9;
        let hue = color(std::array::from_fn(|k| (s.skin[k] as f32 * [0.72, 0.58, 0.54][k]).round() as u8));
        for (i, [x, y]) in SPOTS.iter().take(if look.freckles % 3 == 1 { 5 } else { 10 }).enumerate() {
            for side in both {
                let (dx, dy) = if side > 0.0 { (0.0, 0.0) } else { (0.02 * ((i % 3) as f32 - 1.0), 0.018 * (i % 2) as f32) };
                c.oval(side * (x + dx), y + dy, 0.021 + 0.004 * (i % 3) as f32, 0.019 + 0.004 * (i % 3) as f32, hue);
            }
        }
    }
    c.alpha = 1.0;
    let at = v(-0.62, -h * 1.42);
    match look.mark % 5 {
        1 => c.oval(-0.60, -h * 1.45, 0.026, 0.026, INK),
        4 => for side in both {
            stroke(c, &[v(side * (GAP - 0.10), -h * 1.22), v(side * (GAP + 0.20), -h * 1.16)], 0.080, 0.0, INK);
        },
        k @ (2 | 3) => {
            let (q, hue): (Vec<Vec2>, Rgb) = if k == 2 {
                ((0..10).map(|i| at + Vec2::from_angle(std::f32::consts::PI * (0.5 + i as f32 / 5.0)) * if i % 2 == 1 { 0.042 } else { 0.095 }).collect(), [0xff, 0xd2, 0x4a])
            } else {
                let (low, top) = (v(0.0, -0.080), v(0.0, 0.040));
                ([low].into_iter().chain(bow(low, &[v(-0.15, 0.015), v(-0.075, 0.105)], top)).chain(bow(top, &[v(0.075, 0.105), v(0.15, 0.015)], low)).map(|p| at + p).collect(), [0xe8, 0x48, 0x6a])
            };
            let m = c.wire(&q, 0.022, true);
            c.paint(&m, INK);
            c.fill(&[q], color(hue));
        }
        _ => {}
    }
}

fn bulge(x: f32, k: f32) -> f32 {
    (1.0 - x.abs().powf(k)).max(0.0).sqrt()
}

/// Half as wide as a mouth is, whether it is open, and its upper and lower edge from corner (-1) to corner (1).
fn lip(m: usize, x: f32, low: bool) -> f32 {
    match (m, low) {
        (SMILE, _) => 0.075 * x * x - 0.04,
        (FIRM, _) => 0.012 - 0.035 * x.abs().powf(1.4),
        (SMIRK, _) => (if x > -0.1 { 0.105 * ((x + 0.1) / 1.1).powf(2.2) } else { 0.0 }) - 0.015,
        (FROWN, _) => 0.04 - 0.095 * x * x,
        (SAD, _) => 0.045 - 0.115 * x.abs().powf(1.7),
        (POUT, _) => 0.03 - 0.060 * x * x,
        (WAVE, _) => 0.026 * (x * 7.6).sin(),
        (ZIGZAG, _) => { let t = (x + 1.0) * 2.5; let f = t.fract(); 0.034 * if t.floor() as i32 % 2 != 0 { 1.0 - 2.0 * f } else { 2.0 * f - 1.0 } }
        (GRIT, l) => (if l { -0.050 } else { 0.050 }) * bulge(x, 5.0) - 0.03 * x * x,
        (WINCE, l) => (if l { -0.045 } else { 0.045 }) * bulge(x, 4.0) - 0.045 * x,
        (SLACK, l) => (if l { -0.065 } else { 0.050 }) * bulge(x, 2.0) + 0.015 * x,
        (GASP, l) => (if l { -0.125 } else { 0.115 }) * bulge(x, 2.0),
        (GRIN, l) => 0.030 * x * x - if l { 0.150 * bulge(x, 2.1) } else { 0.0 },
        (LAUGH, l) => 0.045 + 0.020 * x * x - if l { 0.270 * bulge(x, 2.3) } else { 0.0 },
        (SHOUT, l) => if l { -0.170 * bulge(x, 4.0) } else { 0.100 * bulge(x, 2.6) },
        _ => 0.0,
    }
}
const WIDTHS: [f32; 16] = [0.25, 0.19, 0.16, 0.23, 0.23, 0.17, 0.12, 0.23, 0.25, 0.25, 0.20, 0.12, 0.095, 0.28, 0.31, 0.27];

fn mouth(c: &mut Canvas, p: &Face, look: &Look) {
    let base = c.to;
    c.to = base * Affine2::from_translation(v(0.0, -0.54));
    let (m, w) = (p.mouth, WIDTHS[p.mouth]);
    let open = m >= GRIT;
    let hue: Option<Rgb> = [None, Some([0xe0, 0x70, 0x8a]), Some([0xcf, 0x2f, 0x45]), Some([0x7e, 0x2f, 0x5e]), Some([0x6a, 0x35, 0x22])][look.lips as usize % 5].filter(|_| !matches!(m, WAVE | ZIGZAG));
    let fat = (0.45 + w * 2.3).min(1.0);
    let edge = |low: bool, o: &dyn Fn(f32) -> f32| curve(48, |t| { let x = t * 2.0 - 1.0; v(x * w, lip(m, x, low) + o(x)) });
    let between = |mut a: Vec<Vec2>, b: Vec<Vec2>| { a.extend(b.into_iter().rev()); a };
    if let Some(hue) = hue {
        // Lips: a bow above and a fuller curve below, following this mouth's own edges and closing at its corners.
        let dim = hue.map(|x| (x as f32 * 0.76).round() as u8);
        c.fill(&[between(edge(false, &|x| 0.078 * fat * bulge(x, 1.7) * (1.0 - 0.30 * (-(x / 0.20) * (x / 0.20)).exp())), edge(false, &|_| -0.004))], color(dim));
        c.fill(&[between(edge(true, &|_| 0.004), edge(true, &|x| -0.088 * fat * bulge(x, 2.0)))], color(hue));
    }
    if open {
        let all = between(edge(false, &|_| 0.0), edge(true, &|_| 0.0));
        c.fill(std::slice::from_ref(&all), INK);
        stroke(c, &all, 0.030, 0.0, INK);
    } else {
        stroke(c, &edge(false, &|_| 0.0), if hue.is_some() { 0.034 } else { 0.046 }, 0.35, INK);
    }
    if m == POUT && hue.is_none() {
        stroke(c, &[v(-0.045, -0.085), v(0.045, -0.085)], 0.032, 0.5, INK);
    }
    c.to = base;
}

/// So wide is one face in the picture (dots).
pub const CELL: usize = 256;

/// The faces in rows of four, each in a cell of `n` dots: `shut` ones have their eyes closed.
pub fn sheet(c: &mut Canvas, look: &Look, faces: &[(Face, bool)], n: usize) {
    let dark = [0x1c, 0x14, 0x28];
    let tint = TINT[look.tint as usize % TINT.len()];
    let brow: Rgb = std::array::from_fn(|k| (tint[k] as f32 * 0.62 + dark[k] as f32 * 0.38).round() as u8);
    let s = Paints { iris: color(EYE[look.eye as usize % EYE.len()]), brow: color(brow), skin: SKIN[look.skin as usize % SKIN.len()], high: if look.woman { 0.365 } else { 0.335 }, brow_wide: if look.woman { 0.056 } else { 0.084 } };
    let half = n as f32 / 2.0;
    let k = half / HALF as f32 * UNIT as f32;
    let e = (EYES - MID) as f32;
    for (j, (face, shut)) in faces.iter().enumerate() {
        let (x, y) = ((j % 4 * n) as f32, (j / 4 * n) as f32);
        c.to = Affine2::IDENTITY;
        c.clip = None;
        let r = n as f32;
        c.clip = Some(c.inside(&[vec![v(x + 2.0, y + 2.0), v(x + r - 2.0, y + 2.0), v(x + r - 2.0, y + r - 2.0), v(x + 2.0, y + r - 2.0)]]));
        c.to = Affine2::from_translation(v(x + half, y + half - e * half / HALF as f32)) * Affine2::from_scale(v(k, -k));
        let mut p = *face;
        if *shut && p.top > 0.3 && p.squeeze < 0.5 && p.spiral < 0.5 {
            (p.top, p.arc) = (0.1, 0.0);
        }
        makeup(c, &p, look, &s);
        mouth(c, &p, look);
        eyes(c, &p, look, &s);
    }
    (c.to, c.clip) = (Affine2::IDENTITY, None);
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::stage::CLUBS;

    #[test]
    fn it_draws_the_faces_the_tool_draws() {
        let dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR"));
        let crew: serde_json::Value = serde_json::from_str(include_str!("../robots/crew.json")).unwrap();
        for club in CLUBS.iter() {
            for (number, m) in crew[&club.id]["men"].as_object().unwrap().iter().take(4) {
                let look = Look::read(&m["look"]);
                let temper = crate::temper::NAMES.iter().position(|t| m["temper"] == **t).unwrap() as u32;
                let mut own = set(temper);
                for (k, s) in SLOTS.iter().enumerate() {
                    if let Some(f) = m["faces"][&s.id].as_str() {
                        own[k] = named(f);
                    }
                }
                let list: Vec<(Face, bool)> = [false, true].iter().flat_map(|s| own.map(|f| (f, *s))).collect();
                let mut c = Canvas::new(4 * CELL, 4 * CELL);
                sheet(&mut c, &look, &list, CELL);
                let ours = c.rgba();
                let theirs = russet_render::read_png(&dir.join(format!("scenes/crew/{}_{number}.png", club.id))).unwrap();
                // (Every edge comes out a little otherwise; nothing else does.)
                let far = ours.as_chunks::<4>().0.iter().zip(theirs.2.as_chunks::<4>().0).filter(|(a, b)| {
                    let k = |p: &[u8], i: usize| p[i] as i32 * p[3] as i32 / 255;
                    (0..3).any(|i| (k(&a[..], i) - k(&b[..], i)).abs() > 70) || (a[3] as i32 - b[3] as i32).abs() > 70
                }).count();
                assert!(far < 2000, "{} {number}: {far} dots", club.id);
            }
        }
    }
}
