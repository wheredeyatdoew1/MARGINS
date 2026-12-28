//! The pilots' bodies: smooth cages worked out from a few choices, as `robots/pilot.js` does it for the page and the
//! tools (a test holds the two against each other). Metres; x is forward, y up, +z the pilot's right.

use crate::forge::Rgb;
use serde::{Deserialize, Serialize};
use std::collections::HashMap;

type P = [f64; 3];

// What there is to choose from.
pub const BUILDS: [&str; 3] = ["slim", "regular", "stocky"];
pub const FACES: [&str; 3] = ["round", "square", "heart"];
pub const HAIR: [&str; 8] = ["crop", "sweep", "spikes", "curls", "bob", "long", "tail", "buns"];
pub const LASHES: [&str; 5] = ["none", "flick", "wing", "full", "doll"];
pub const WEAR: [&str; 3] = ["none", "round", "square"];
pub const BLUSH: [&str; 4] = ["none", "soft", "rosy", "sun"];
pub const FRECKLES: [&str; 3] = ["none", "few", "many"];
pub const SHADOW: [&str; 5] = ["none", "rose", "plum", "sky", "gold"];
pub const LIPS: [&str; 5] = ["none", "rose", "red", "plum", "brown"];
pub const MARKS: [&str; 5] = ["none", "mole", "star", "heart", "black"];
pub const SKIN: [Rgb; 6] = [[0xfb, 0xe0, 0xc8], [0xf2, 0xc4, 0x9c], [0xdd, 0xa2, 0x74], [0xb9, 0x7a, 0x4e], [0x8a, 0x54, 0x34], [0x5d, 0x38, 0x26]];
pub const TINT: [Rgb; 7] = [[0x2a, 0x22, 0x30], [0x5a, 0x35, 0x24], [0xa5, 0x56, 0x2c], [0xe3, 0xb0, 0x4b], [0xc9, 0xc4, 0xd6], [0xb8, 0x40, 0x5a], [0x4f, 0x7f, 0xd0]];
pub const EYE: [Rgb; 6] = [[0x8a, 0x52, 0x30], [0x3a, 0xa6, 0x9b], [0x4c, 0x86, 0xd8], [0x5c, 0xad, 0x4c], [0x8b, 0x63, 0xcb], [0xd9, 0x96, 0x2e]];

/// What a pilot looks like: numbers in the lists above.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct Look {
    pub woman: bool,
    pub build: u8,
    pub face: u8,
    pub hair: u8,
    pub wear: u8,
    pub bare: bool,
    pub lash: u8,
    pub shadow: u8,
    pub blush: u8,
    pub freckles: u8,
    pub lips: u8,
    pub mark: u8,
    pub skin: u8,
    pub tint: u8,
    pub eye: u8,
}

impl Look {
    /// As `robots/crew.json` writes it down.
    pub fn read(v: &serde_json::Value) -> Look {
        let of = |k: &str, list: &[&str], or: usize| v[k].as_str().and_then(|s| list.iter().position(|x| *x == s)).unwrap_or(or) as u8;
        let n = |k: &str| v[k].as_u64().unwrap_or(0) as u8;
        Look { woman: v["body"] == "woman", build: of("build", &BUILDS, 1), face: of("face", &FACES, 0), hair: of("hair", &HAIR, 0), wear: of("wear", &WEAR, 0), bare: v["gloves"] == "off", lash: of("lash", &LASHES, 0), shadow: of("shadow", &SHADOW, 0), blush: of("blush", &BLUSH, 0), freckles: of("freckles", &FRECKLES, 0), lips: of("lips", &LIPS, 0), mark: of("mark", &MARKS, 0), skin: n("skin"), tint: n("tint"), eye: n("eye") }
    }
}

/// The three colours of a suit.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct Suit(pub [Rgb; 3]);

/// How somebody stands: in the cockpit, or like their temper ([`crate::temper::NAMES`]).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Way {
    Sits,
    Stands(usize),
}

#[derive(Debug, Clone, Default)]
pub struct Net {
    pub pts: Vec<P>,
    pub faces: Vec<Vec<usize>>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Print {
    Plain,
    Face,
    Suit,
}

/// One of the pieces a pilot is made of.
pub struct Piece {
    pub head: bool,
    pub color: Rgb,
    pub print: Print,
    /// How often it is made finer.
    pub steps: u32,
    pub net: Net,
}

pub struct Body {
    pub pieces: Vec<Piece>,
    /// So wide is the front of the suit (m).
    pub wide: f64,
}

const DROP: f64 = 0.058;
/// The head: its middle's height, and how far it reaches forward and up.
const CY: f64 = 1.275;
const HX: f64 = 0.186;
const HY: f64 = 0.205;
/// Where the head turns, how high the eyes are, and the middle of the face's picture; half as high as that is.
pub const NECK: [f64; 3] = [0.0, 1.045, 0.0];
pub const EYES: f64 = CY - DROP - 0.020;
pub const MID: f64 = CY - DROP - 0.045;
pub const HALF: f64 = 0.235;
/// One of the face's own units (m).
pub const UNIT: f64 = 0.196;

const D: f64 = std::f64::consts::PI / 180.0;

fn add(a: P, b: P, k: f64) -> P {
    [a[0] + b[0] * k, a[1] + b[1] * k, a[2] + b[2] * k]
}
fn dot(a: P, b: P) -> f64 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}
fn cross(a: P, b: P) -> P {
    [a[1] * b[2] - a[2] * b[1], a[2] * b[0] - a[0] * b[2], a[0] * b[1] - a[1] * b[0]]
}
fn unit(a: P) -> P {
    let l = dot(a, a).sqrt();
    let l = if l == 0.0 { 1.0 } else { l };
    a.map(|x| x / l)
}
fn lerp(a: f64, b: f64, k: f64) -> f64 {
    a + (b - a) * k
}
fn pw(v: f64, e: f64) -> f64 {
    if v == 0.0 { 0.0 } else { v.signum() * v.abs().powf(e) }
}
fn span(pts: &[[f64; 2]], x: f64) -> ([f64; 2], [f64; 2], f64) {
    let mut i = 0;
    while i < pts.len() - 2 && x > pts[i + 1][0] {
        i += 1;
    }
    let (a, b) = (pts[i], pts[i + 1]);
    (a, b, ((x - a[0]) / (b[0] - a[0])).clamp(0.0, 1.0))
}
fn through(pts: &[[f64; 2]], x: f64) -> f64 {
    let (a, b, k) = span(pts, x);
    a[1] + (b[1] - a[1]) * k * k * (3.0 - 2.0 * k)
}
fn line(pts: &[[f64; 2]], x: f64) -> f64 {
    let (a, b, k) = span(pts, x);
    a[1] + (b[1] - a[1]) * k
}

// ---- Nets ----
/// An end is closed by a small grid of squares rather than a fan: many edges meeting in one corner never come out smooth.
fn close(n: &mut Net, r: &[usize], turn: bool, top: Option<P>) {
    let count = r.len();
    let at = |faces: &mut Vec<Vec<usize>>, mut f: Vec<usize>| {
        if turn {
            f.reverse();
        }
        faces.push(f);
    };
    if !count.is_multiple_of(4) {
        if let Some(t) = top {
            n.pts.push(t);
            let t = n.pts.len() - 1;
            for (k, i) in r.iter().enumerate() {
                at(&mut n.faces, vec![*i, r[(k + 1) % count], t]);
            }
        } else {
            at(&mut n.faces, r.to_vec());
        }
        return;
    }
    let m = count / 4;
    let mid = r.iter().fold([0.0; 3], |c, i| add(c, n.pts[*i], 1.0 / count as f64));
    let up = top.map_or([0.0; 3], |t| add(t, mid, -1.0));
    let mut grid = Vec::new();
    for j in 0..=m {
        for i in 0..=m {
            let edge = if j == 0 { Some(i) } else if i == m { Some(m + j) } else if j == m { Some(3 * m - i) } else if i == 0 { Some(4 * m - j) } else { None };
            if let Some(e) = edge {
                grid.push(r[e % count]);
                continue;
            }
            let (u, v) = (i as f64 / m as f64, j as f64 / m as f64);
            let (uu, w) = (2.0 * u - 1.0, 2.0 * v - 1.0);
            let q = |k: usize| n.pts[r[k % count]];
            let mut p = [0.0; 3];
            for (q, w) in [(q(i), 1.0 - v), (q(3 * m - i), v), (q(4 * m - j), 1.0 - u), (q(m + j), u), (q(0), -(1.0 - u) * (1.0 - v)), (q(m), -u * (1.0 - v)), (q(2 * m), -u * v), (q(3 * m), -(1.0 - u) * v)] {
                p = add(p, q, w);
            }
            n.pts.push(add(p, up, ((1.0 - uu * uu) * (1.0 - w * w)).sqrt()));
            grid.push(n.pts.len() - 1);
        }
    }
    for j in 0..m {
        for i in 0..m {
            let o = j * (m + 1) + i;
            at(&mut n.faces, vec![grid[o], grid[o + 1], grid[o + m + 2], grid[o + m + 1]]);
        }
    }
}

/// Only the corners in use, facing outward.
fn done(n: Net) -> Net {
    let vol: f64 = n.faces.iter().map(|f| (1..f.len() - 1).map(|i| dot(n.pts[f[0]], cross(n.pts[f[i]], n.pts[f[i + 1]]))).sum::<f64>()).sum();
    let mut to: HashMap<usize, usize> = HashMap::new();
    let mut out = Net::default();
    for f in &n.faces {
        let mut f: Vec<usize> = f.iter().map(|i| *to.entry(*i).or_insert_with(|| { out.pts.push(n.pts[*i]); out.pts.len() - 1 })).collect();
        if vol < 0.0 {
            f.reverse();
        }
        out.faces.push(f);
    }
    out
}

/// Rings of as many corners each, closed at both ends, up to a point if one is given.
fn rings(list: &[Vec<P>], tip: Option<P>, tail: Option<P>) -> Net {
    let n = list[0].len();
    let mut net = Net { pts: list.concat(), faces: Vec::new() };
    for k in 0..list.len() - 1 {
        for i in 0..n {
            let j = (i + 1) % n;
            net.faces.push(vec![k * n + i, k * n + j, (k + 1) * n + j, (k + 1) * n + i]);
        }
    }
    let ring = |k: usize| (0..n).map(|i| k * n + i).collect::<Vec<_>>();
    close(&mut net, &ring(0), true, tail);
    close(&mut net, &ring(list.len() - 1), false, tip);
    done(net)
}

/// Along a path; a size is [along up, across]; both ends rounded off.
fn tube(path: &[P], size: &[[f64; 2]], n: usize, up: P) -> Net {
    let mut u = up;
    let out: Vec<Vec<P>> = path.iter().enumerate().map(|(i, p)| {
        let w = unit(add(path[(i + 1).min(path.len() - 1)], path[i.saturating_sub(1)], -1.0));
        u = unit(add(u, w, -dot(u, w)));
        let v = cross(w, u);
        let [a, b] = size[i];
        (0..n).map(|j| { let t = std::f64::consts::TAU * j as f64 / n as f64; add(add(*p, u, a * t.cos()), v, b * t.sin()) }).collect()
    }).collect();
    rings(&out, None, None)
}
fn even<const N: usize>(r: [f64; N]) -> [[f64; 2]; N] {
    r.map(|x| [x, x])
}
const AHEAD: P = [1.0, 0.0, 0.0];

/// A closed ring of wire.
fn hoop(ring: &[P], r: f64) -> Net {
    let (m, n) = (ring.len(), 6);
    let mut net = Net::default();
    for (i, p) in ring.iter().enumerate() {
        let w = unit(add(ring[(i + 1) % m], ring[(i + m - 1) % m], -1.0));
        let u = unit(add(AHEAD, w, -w[0]));
        let v = cross(w, u);
        for k in 0..n {
            let t = std::f64::consts::TAU * k as f64 / n as f64;
            net.pts.push(add(add(*p, u, r * t.cos()), v, r * t.sin()));
        }
    }
    for i in 0..m {
        for k in 0..n {
            let (j, q) = ((i + 1) % m, (k + 1) % n);
            net.faces.push(vec![i * n + k, i * n + q, j * n + q, j * n + k]);
        }
    }
    done(net)
}

fn ball(c: P, r: P, n: usize) -> Net {
    let list: Vec<Vec<P>> = [-50.0, 0.0, 50.0].iter().map(|e: &f64| (0..n).map(|j| {
        let t = std::f64::consts::TAU * j as f64 / n as f64;
        let (s, k) = (e * D).sin_cos();
        [c[0] + r[0] * 1.1 * k * t.cos(), c[1] + r[1] * 1.1 * s, c[2] + r[2] * 1.1 * k * t.sin()]
    }).collect()).collect();
    rings(&list, Some([c[0], c[1] + r[1] * 1.08, c[2]]), Some([c[0], c[1] - r[1] * 1.08, c[2]]))
}

fn level(y: f64, hx: f64, hz: f64, x: f64, e: f64) -> Vec<P> {
    (0..12).map(|i| { let t = std::f64::consts::TAU * i as f64 / 12.0; [x + hx * pw(t.cos(), e), y, hz * pw(t.sin(), e)] }).collect()
}

/// One step of Catmull and Clark's rule.
pub fn finer(n: &Net) -> Net {
    let mean = |l: &[P]| l.iter().fold([0.0; 3], |s, p| add(s, *p, 1.0)).map(|v| v / l.len() as f64);
    let mids: Vec<P> = n.faces.iter().map(|f| mean(&f.iter().map(|i| n.pts[*i]).collect::<Vec<_>>())).collect();
    let mut vf: Vec<Vec<P>> = vec![Vec::new(); n.pts.len()];
    let mut ve = vf.clone();
    let mut edges: HashMap<(usize, usize), usize> = HashMap::new();
    let mut list: Vec<(usize, usize, Vec<P>)> = Vec::new();
    for (k, f) in n.faces.iter().enumerate() {
        for (i, &a) in f.iter().enumerate() {
            vf[a].push(mids[k]);
            let b = f[(i + 1) % f.len()];
            let e = *edges.entry((a.min(b), a.max(b))).or_insert_with(|| {
                list.push((a, b, Vec::new()));
                let m = mean(&[n.pts[a], n.pts[b]]);
                ve[a].push(m);
                ve[b].push(m);
                list.len() - 1
            });
            list[e].2.push(mids[k]);
        }
    }
    let mut pts: Vec<P> = n.pts.iter().enumerate().map(|(i, p)| {
        let c = vf[i].len() as f64;
        let (q, r) = (mean(&vf[i]), mean(&ve[i]));
        std::array::from_fn(|x| (q[x] + 2.0 * r[x] + (c - 3.0) * p[x]) / c)
    }).collect();
    let at = pts.len();
    pts.extend(&mids);
    let on = pts.len();
    pts.extend(list.iter().map(|(a, b, f)| mean(&[&[n.pts[*a], n.pts[*b]][..], f].concat())));
    let edge = |a: usize, b: usize| on + edges[&(a.min(b), a.max(b))];
    let faces = n.faces.iter().enumerate().flat_map(|(k, f)| (0..f.len()).map(move |i| (k, f, i))).map(|(k, f, i)| vec![f[i], edge(f[i], f[(i + 1) % f.len()]), at + k, edge(f[(i + f.len() - 1) % f.len()], f[i])]).collect();
    Net { pts, faces }
}

// ---- The head ----
/// How wide it is, how much of that the jaw has, and how far the chin goes.
fn shape(face: u8) -> [f64; 3] {
    [[0.208, 0.90, 0.0], [0.200, 1.02, -0.006], [0.206, 0.74, -0.008]][face as usize % 3]
}

/// A point of the head: around from the front (90 is its right side), up from its middle, and how far out (1 is the skin).
fn skull(face: u8, az: f64, el: f64, out: f64) -> P {
    let [w, jaw, chin] = shape(face);
    let (sn, c) = (el * D).sin_cos();
    let low = (-sn).max(0.0);
    let k = lerp(1.0, jaw, low.powf(1.2));
    let back = if (az * D).cos() < 0.0 { 1.06 } else { 1.0 };
    [HX * back * k * out * c.powf(0.82) * pw((az * D).cos(), 0.90) + low * 0.012, CY + (HY + if el < 0.0 { -chin } else { 0.0 }) * out * sn, w * k * out * c.powf(0.82) * pw((az * D).sin(), 0.90)]
}

fn head_net(f: u8) -> Net {
    let list: Vec<Vec<P>> = [-58.0, -34.0, -12.0, 10.0, 32.0, 56.0].iter().map(|el| (0..16).map(|i| skull(f, i as f64 * 22.5, *el, 1.03)).collect()).collect();
    rings(&list, Some(skull(f, 0.0, 90.0, 1.02)), Some(skull(f, 0.0, -90.0, 1.0)))
}

/// Hair that covers the head from the crown down to `edge(around)`, `thick` beyond the skin.
fn cap(f: u8, edge: impl Fn(f64) -> f64, thick: impl Fn(f64, f64) -> f64, low: f64) -> Net {
    let n = 24;
    let at = |g: &dyn Fn(f64, f64, f64) -> P| -> Vec<P> {
        (0..n).map(|i| {
            let a = i as f64 * 360.0 / n as f64;
            let s = if a > 180.0 { a - 360.0 } else { a };
            g(a, s, edge(s))
        }).collect()
    };
    let mut rows = vec![at(&|a, _, e| skull(f, a, e + 6.0, 0.93)), at(&|a, s, e| skull(f, a, e, 1.0 + thick(s, 0.0) * 0.55 + low))];
    for k in [0.12, 0.35, 0.6, 0.82] {
        rows.push(at(&|a, s, e| skull(f, a, lerp(e, 90.0, k), 1.0 + thick(s, k))));
    }
    rings(&rows, Some(skull(f, 0.0, 90.0, 1.0 + thick(0.0, 1.0))), None)
}

/// A lock from one place on the head to another: [around, up, out] a few times, wide and thick in metres.
fn lock(f: u8, way: &[P], wide: f64, thick: f64) -> Net {
    let p: Vec<P> = way.iter().map(|w| skull(f, w[0], w[1], w[2])).collect();
    let m = (p.len() - 1) as f64;
    let size: Vec<[f64; 2]> = (0..p.len()).map(|i| {
        let k = i as f64 / m;
        let q = if k < 0.5 { lerp(0.75, 1.0, k * 2.0) } else { lerp(1.0, 0.12, (k - 0.5) * 2.0) };
        [thick * q, wide * q]
    }).collect();
    let up = unit(add(p[0], [0.0, CY, 0.0], -1.0));
    tube(&p, &size, 6, up)
}

fn hair(style: u8, h: u8) -> Vec<Net> {
    let half = |list: &'static [[f64; 2]]| move |s: f64| through(list, s.abs());
    match style {
        0 => vec![cap(h, half(&[[0.0, 38.0], [38.0, 34.0], [62.0, 12.0], [80.0, 8.0], [100.0, -4.0], [140.0, -34.0], [180.0, -38.0]]), |s, k| 0.06 + 0.07 * k + if s.abs() < 40.0 { 0.05 * (1.0 - k) } else { 0.0 }, 0.0),
            lock(h, &[[30.0, 60.0, 1.12], [18.0, 50.0, 1.22], [2.0, 42.0, 1.22], [-18.0, 34.0, 1.12]], 0.050, 0.030), lock(h, &[[-8.0, 66.0, 1.12], [-20.0, 52.0, 1.22], [-36.0, 42.0, 1.20], [-52.0, 30.0, 1.10]], 0.046, 0.028)],
        1 => vec![cap(h, |s| through(&[[-180.0, -40.0], [-130.0, -36.0], [-100.0, -6.0], [-78.0, 6.0], [-60.0, 14.0], [-34.0, 24.0], [0.0, 34.0], [30.0, 44.0], [56.0, 26.0], [78.0, 6.0], [100.0, -6.0], [130.0, -36.0], [180.0, -40.0]], s), |_, k| 0.08 + 0.08 * k, 0.0),
            lock(h, &[[42.0, 62.0, 1.10], [14.0, 58.0, 1.28], [-22.0, 38.0, 1.27], [-56.0, 12.0, 1.13]], 0.064, 0.036), lock(h, &[[38.0, 74.0, 1.10], [-10.0, 74.0, 1.27], [-52.0, 48.0, 1.26], [-80.0, 14.0, 1.14]], 0.060, 0.034), lock(h, &[[48.0, 56.0, 1.10], [62.0, 40.0, 1.18], [74.0, 20.0, 1.14], [82.0, 2.0, 1.06]], 0.036, 0.022)],
        2 => {
            let mut out = vec![cap(h, half(&[[0.0, 36.0], [40.0, 30.0], [64.0, 10.0], [90.0, 2.0], [120.0, -24.0], [180.0, -36.0]]), |_, k| 0.07 + 0.05 * k, 0.0)];
            for [a, e, l] in [[0.0, 46.0, 30.0], [38.0, 40.0, 26.0], [-38.0, 40.0, 26.0], [0.0, 78.0, 34.0], [62.0, 60.0, 30.0], [-62.0, 60.0, 30.0], [100.0, 40.0, 28.0], [-100.0, 40.0, 28.0], [140.0, 46.0, 30.0], [-140.0, 46.0, 30.0], [180.0, 30.0, 28.0], [180.0, 66.0, 32.0]] {
                let p = skull(h, a, e, 1.0);
                let o = unit(add(p, [-0.02, CY - 0.06, 0.0], -1.0));
                let t = add(add(p, o, l * 0.0046), [-0.012, 0.020, 0.0], 1.0);
                out.push(tube(&[p, add(add(p, o, l * 0.0022), [0.0, 0.004, 0.0], 1.0), t], &even([0.052, 0.036, 0.004]), 6, AHEAD));
            }
            out
        }
        3 => {
            let mut out = vec![cap(h, half(&[[0.0, 40.0], [44.0, 32.0], [70.0, 8.0], [100.0, -10.0], [140.0, -34.0], [180.0, -38.0]]), |_, _| 0.08, 0.0)];
            let all = [[0.0, 44.0], [32.0, 42.0], [-32.0, 42.0], [62.0, 34.0], [-62.0, 34.0], [88.0, 14.0], [-88.0, 14.0], [16.0, 66.0], [-22.0, 68.0], [60.0, 62.0], [-64.0, 62.0], [104.0, 44.0], [-104.0, 44.0], [118.0, 6.0], [-118.0, 6.0], [140.0, 34.0], [-140.0, 34.0], [180.0, 40.0], [152.0, -14.0], [-152.0, -14.0], [180.0, 2.0], [180.0, 74.0], [120.0, 70.0], [-120.0, 70.0]];
            out.extend(all.iter().enumerate().map(|(i, [a, e])| ball(skull(h, *a, *e, 1.13), [0.056 + 0.009 * (i as f64 * 7.3).sin(); 3], 6)));
            out
        }
        4 => vec![cap(h, |s| { let a = s.abs(); through(&[[0.0, 17.0], [30.0, 17.0], [44.0, 12.0], [54.0, -22.0], [62.0, -50.0], [80.0, -56.0], [110.0, -56.0], [180.0, -56.0]], a) + if a < 36.0 && (a / 15.0).round() as i32 % 2 != 0 { 4.0 } else { 0.0 } }, |s, k| 0.10 + 0.06 * k + if s.abs() > 48.0 { 0.20 * (1.0 - k) * (1.0 - k) } else { 0.0 }, 0.05)],
        5 => {
            let mut out = vec![cap(h, half(&[[0.0, 44.0], [22.0, 28.0], [42.0, 8.0], [54.0, -18.0], [66.0, -40.0], [90.0, -46.0], [180.0, -50.0]]), |s, k| 0.09 + 0.07 * k + if s.abs() > 50.0 { 0.10 * (1.0 - k) } else { 0.0 }, 0.03)];
            let fall: Vec<Vec<P>> = [[1.32, 1.0], [1.20, 1.08], [1.06, 1.06], [0.92, 0.96], [0.82, 0.74], [0.78, 0.40]].iter().enumerate().map(|(i, [y, k])| level(*y, 0.072 * k, 0.215 * k, -0.125 - 0.012 * i as f64 + if i > 3 { 0.012 } else { 0.0 }, 0.9)).collect();
            out.push(rings(&fall, None, None));
            for g in [1.0, -1.0] {
                out.push(tube(&[skull(h, g * 60.0, 6.0, 1.10), skull(h, g * 66.0, -30.0, 1.20), [0.055, 1.05, g * 0.172], [0.062, 0.93, g * 0.150], [0.055, 0.86, g * 0.132]], &[[0.034, 0.030], [0.036, 0.036], [0.030, 0.034], [0.022, 0.026], [0.004, 0.005]], 6, AHEAD));
            }
            out.push(lock(h, &[[4.0, 80.0, 1.10], [20.0, 58.0, 1.22], [40.0, 34.0, 1.22], [58.0, 4.0, 1.12]], 0.052, 0.028));
            out.push(lock(h, &[[-4.0, 80.0, 1.10], [-20.0, 58.0, 1.22], [-40.0, 34.0, 1.22], [-58.0, 4.0, 1.12]], 0.052, 0.028));
            out
        }
        6 => vec![cap(h, half(&[[0.0, 34.0], [40.0, 30.0], [60.0, 8.0], [78.0, 2.0], [100.0, -10.0], [140.0, -34.0], [180.0, -40.0]]), |_, k| 0.06 + 0.07 * k, 0.0),
            tube(&[[-0.150, 1.40, 0.0], [-0.225, 1.43, 0.0], [-0.275, 1.33, 0.0], [-0.270, 1.17, 0.01], [-0.245, 1.02, 0.02], [-0.215, 0.92, 0.03]], &even([0.030, 0.060, 0.076, 0.068, 0.044, 0.006]), 8, [0.0, 1.0, 0.0]),
            lock(h, &[[34.0, 66.0, 1.10], [10.0, 54.0, 1.24], [-18.0, 36.0, 1.22], [-42.0, 16.0, 1.10]], 0.054, 0.030), lock(h, &[[36.0, 60.0, 1.10], [46.0, 40.0, 1.18], [54.0, 20.0, 1.14], [62.0, -8.0, 1.06]], 0.034, 0.022), lock(h, &[[-44.0, 52.0, 1.10], [-56.0, 32.0, 1.16], [-64.0, 8.0, 1.12], [-68.0, -20.0, 1.06]], 0.032, 0.020)],
        _ => {
            let mut out = vec![cap(h, |s| { let a = s.abs(); through(&[[0.0, 20.0], [34.0, 18.0], [52.0, 6.0], [66.0, -10.0], [90.0, -14.0], [130.0, -34.0], [180.0, -40.0]], a) + if a < 40.0 && (s / 15.0 + 0.5).floor() as i32 % 2 != 0 { 5.0 } else { 0.0 } }, |_, k| 0.08 + 0.06 * k, 0.04)];
            out.extend([1.0, -1.0].map(|g| ball(add(skull(h, g * 104.0, 52.0, 1.22), [0.0, 0.02, g * 0.01], 1.0), [0.078; 3], 8)));
            out.extend([1.0, -1.0].map(|g| lock(h, &[[g * 58.0, 24.0, 1.12], [g * 62.0, 0.0, 1.18], [g * 60.0, -30.0, 1.16], [g * 52.0, -52.0, 1.12]], 0.026, 0.018)));
            out
        }
    }
}

// ---- Where the limbs go ----
/// Elbow, hand, and which way the hand points, for the right and the left.
fn arms(way: Way) -> [[P; 3]; 2] {
    match way {
        Way::Sits => [[[0.02, 0.715, 0.240], [0.215, 0.725, 0.165], [0.5, 0.5, -0.3]], [[0.02, 0.715, -0.240], [0.215, 0.725, -0.165], [0.5, 0.5, 0.3]]],
        Way::Stands(0) => [[[-0.015, 0.735, 0.232], [0.035, 0.570, 0.236], [0.1, -1.0, 0.0]], [[-0.060, 0.735, -0.275], [0.065, 0.655, -0.185], [0.6, -0.2, 0.6]]],
        Way::Stands(1) => [[[-0.015, 0.735, 0.246], [0.060, 0.580, 0.256], [0.5, -1.0, -0.1]], [[-0.015, 0.735, -0.246], [0.060, 0.580, -0.256], [0.5, -1.0, 0.1]]],
        Way::Stands(2) => [[[0.020, 0.778, 0.300], [0.100, 0.955, 0.385], [0.1, 1.0, 0.05]], [[-0.060, 0.735, -0.275], [0.065, 0.655, -0.185], [0.6, -0.2, 0.6]]],
        Way::Stands(_) => [[[-0.080, 0.735, 0.246], [0.090, 0.680, 0.250], [1.0, 0.15, -0.1]], [[-0.080, 0.735, -0.246], [0.090, 0.680, -0.250], [1.0, 0.15, 0.1]]],
    }
}
const FEET: [f64; 4] = [0.075, 0.115, 0.085, 0.120];

// ---- Clothes ----
type Size<'a> = &'a dyn Fn(f64) -> P;

/// One net for a whole garment: a body, and sleeves that grow out of it. `rows` are (height, how far off the body);
/// `size` gives the body's half depth, half width and shift at a height; `open`: how far around from the front its edges
/// stand.
fn garment(rows: &[[f64; 2]], size: Size, open: Option<f64>, sleeves: Option<&[(Vec<P>, Vec<f64>); 2]>, thick: f64) -> Net {
    let cols: Vec<f64> = match open {
        Some(o) => vec![o, (o + 67.5) / 2.0, 67.5, 90.0, 112.5, 135.0, 157.5, 180.0, 202.5, 225.0, 247.5, 270.0, 292.5, 360.0 - (o + 67.5) / 2.0, 360.0 - o],
        None => (0..16).map(|i| i as f64 * 22.5).collect(),
    };
    let n = cols.len();
    let spot = |y: f64, d: f64, c: f64| { let [a, b, x] = size(y); [x + (a + d) * pw((c * D).cos(), 0.85), y, (b + d) * pw((c * D).sin(), 0.85)] };
    let mut net = Net { pts: rows.iter().flat_map(|[y, d]| cols.iter().map(|c| spot(*y, *d, *c)).collect::<Vec<_>>()).collect(), faces: Vec::new() };
    let rs = rows.len();
    let v = |r: usize, j: usize| r * n + j % n;
    let i = |r: usize, j: usize| rs * n + r * n + j;
    let a = if sleeves.is_some() { rows.iter().position(|r| r[0] > 0.83) } else { None };
    let is_open = open.is_some();
    let near = if is_open { 2 } else { 3 };
    let hole = |r: usize, j: usize| a.is_some_and(|a| r == a || r == a + 1) && (j == near || j == near + 1 || j == n - near - if is_open { 2 } else { 1 } || j == n - near - if is_open { 3 } else { 2 });
    for r in 0..rs - 1 {
        for j in 0..if is_open { n - 1 } else { n } {
            if !hole(r, j) {
                net.faces.push(vec![v(r, j), v(r, j + 1), v(r + 1, j + 1), v(r + 1, j)]);
            }
        }
    }
    if is_open {
        for [y, d] in rows {
            for c in &cols {
                net.pts.push(spot(*y, d - thick, c + if *c < 180.0 { 1.5 } else if *c > 180.0 { -1.5 } else { 0.0 }));
            }
        }
        for j in 0..n - 1 {
            for r in 0..rs - 1 {
                net.faces.push(vec![i(r, j), i(r + 1, j), i(r + 1, j + 1), i(r, j + 1)]);
            }
            net.faces.push(vec![v(0, j + 1), v(0, j), i(0, j), i(0, j + 1)]);
            net.faces.push(vec![v(rs - 1, j), v(rs - 1, j + 1), i(rs - 1, j + 1), i(rs - 1, j)]);
        }
        for r in 0..rs - 1 {
            net.faces.push(vec![v(r, 0), v(r + 1, 0), i(r + 1, 0), i(r, 0)]);
            net.faces.push(vec![v(r + 1, n - 1), v(r, n - 1), i(r, n - 1), i(r + 1, n - 1)]);
        }
    } else {
        close(&mut net, &(0..n).map(|j| v(0, j)).collect::<Vec<_>>(), true, None);
        close(&mut net, &(0..n).map(|j| v(rs - 1, j)).collect::<Vec<_>>(), false, None);
    }
    // (The left arm is worked out as a right one and mirrored.)
    for (side, (path, radii)) in sleeves.into_iter().flatten().enumerate() {
        let left = side == 1;
        let a = a.unwrap_or(0);
        let g = if left { -1.0 } else { 1.0 };
        let last = if is_open { n - 1 } else { n };
        let c = [near, near + 1, near + 2].map(|j| if left { (last - j) % n } else { j });
        let p: Vec<P> = path.iter().map(|q| [q[0], q[1], q[2] * g]).collect();
        let mut from: Vec<usize> = [[a, 0], [a, 1], [a, 2], [a + 1, 2], [a + 2, 2], [a + 2, 1], [a + 2, 0], [a + 1, 0]].iter().map(|[r, k]| v(*r, c[*k])).collect();
        let mut u = [0.0, 1.0, 0.0];
        for (i, q) in p.iter().enumerate() {
            let mut w = unit(if i > 0 { add(p[(i + 1).min(p.len() - 1)], p[i - 1], -1.0) } else { add(unit(add(p[1], p[0], -1.0)), [0.0, 0.0, 1.0], 1.0) });
            if i == 1 {
                w = unit(add(w, [0.0, 0.0, 0.7], 1.0));
            }
            u = unit(add(u, w, -dot(u, w)));
            let vv = cross(u, w);
            let ring: Vec<usize> = (0..8).map(|k| {
                let t = (135.0 + 45.0 * k as f64) * D;
                let q = add(add(*q, u, radii[i] * t.cos()), vv, radii[i] * t.sin());
                net.pts.push([q[0], q[1], q[2] * g]);
                net.pts.len() - 1
            }).collect();
            for k in 0..8 {
                let mut f = vec![from[k], from[(k + 1) % 8], ring[(k + 1) % 8], ring[k]];
                if left {
                    f.reverse();
                }
                net.faces.push(f);
            }
            from = ring;
        }
        close(&mut net, &from, left, None);
    }
    done(net)
}

/// A waist that splits into two legs. `legs`: (centre, half deep, half wide) down one leg.
fn trousers(waist: &[Vec<P>], legs: &[(P, f64, f64)], crotch: f64) -> Net {
    let n = 16;
    let l = (waist.len() - 1) * n;
    let mut net = Net { pts: waist.concat(), faces: Vec::new() };
    for r in 0..waist.len() - 1 {
        for j in 0..n {
            net.faces.push(vec![r * n + j, r * n + (j + 1) % n, (r + 1) * n + (j + 1) % n, (r + 1) * n + j]);
        }
    }
    close(&mut net, &(0..n).collect::<Vec<_>>(), true, None);
    let mid = [-0.045, 0.0, 0.045].map(|x| { net.pts.push([x, crotch, 0.0]); net.pts.len() - 1 });
    for side in [0, 1] {
        let mut from: Vec<usize> = (0..9).map(|k| l + if side == 1 { (n - k) % n } else { k }).chain(mid).collect();
        for (c, a, b) in legs {
            let ring: Vec<usize> = (0..12).map(|k| {
                let t = (30.0 * k as f64 - 30.0) * D;
                net.pts.push([c[0] + a * t.cos(), c[1], (c[2] + b * t.sin()) * if side == 1 { -1.0 } else { 1.0 }]);
                net.pts.len() - 1
            }).collect();
            for k in 0..12 {
                let mut f = vec![from[k], from[(k + 1) % 12], ring[(k + 1) % 12], ring[k]];
                if side == 1 {
                    f.reverse();
                }
                net.faces.push(f);
            }
            from = ring;
        }
        close(&mut net, &from, side == 1, None);
    }
    done(net)
}

/// The same tube round each leg.
fn both_legs(l: &[(P, f64, f64)]) -> Net {
    let one = |s: f64| rings(&l.iter().map(|(c, a, b)| (0..12).map(|i| { let t = i as f64 * 30.0 * D; [c[0] + a * t.cos(), c[1], s * (c[2] + b * t.sin())] }).collect()).collect::<Vec<Vec<P>>>(), None, None);
    let (mut p, q) = (one(1.0), one(-1.0));
    let n = p.pts.len();
    p.pts.extend(q.pts);
    p.faces.extend(q.faces.into_iter().map(|f| f.into_iter().map(|i| i + n).collect()));
    p
}

const WHITE: Rgb = [0xf6, 0xf2, 0xea];
const DARK: Rgb = [0x2f, 0x2a, 0x3d];
pub const BLACK: Rgb = [0x17, 0x13, 0x1f];
const GEAR: Rgb = [0x35, 0x30, 0x4a];

struct Limb {
    s: f64,
    shoulder: P,
    elbow: P,
    hand: P,
    along: P,
}

/// The pilot as pieces.
pub fn build(look: &Look, suit: &Suit, way: Way) -> Body {
    let mut out: Vec<Piece> = Vec::new();
    let [a, b, c] = suit.0;
    let (skin, tint) = (SKIN[look.skin as usize % SKIN.len()], TINT[look.tint as usize % TINT.len()]);
    let mut put = |color: Rgb, mut net: Net, head: bool, steps: u32, print: Print| {
        if head {
            net.pts.iter_mut().for_each(|p| p[1] -= DROP);
        }
        out.push(Piece { head, color, print, steps, net });
    };
    use Print::Plain;
    let g: f64 = [0.90, 1.0, 1.16][look.build as usize % 3];
    let (w, sit) = (look.woman, way == Way::Sits);
    // The body under the clothes: half deep, half wide and shift forward, by height.
    let t: &[[f64; 4]; 10] = if w {
        &[[0.50, 0.092, 0.138, 0.0], [0.56, 0.100, 0.146, 0.0], [0.62, 0.092, 0.132, 0.0], [0.70, 0.080, 0.106, 0.0], [0.78, 0.087, 0.108, 0.005], [0.845, 0.096, 0.115, 0.008], [0.90, 0.090, 0.117, 0.005], [0.955, 0.071, 0.087, 0.0], [1.0, 0.052, 0.060, -0.004], [1.05, 0.044, 0.050, -0.004]]
    } else {
        &[[0.50, 0.092, 0.126, 0.0], [0.56, 0.098, 0.130, 0.0], [0.62, 0.096, 0.128, 0.0], [0.70, 0.098, 0.130, 0.0], [0.78, 0.104, 0.134, 0.002], [0.845, 0.107, 0.140, 0.003], [0.90, 0.100, 0.143, 0.002], [0.955, 0.078, 0.106, 0.0], [1.0, 0.056, 0.066, -0.004], [1.05, 0.048, 0.055, -0.004]]
    };
    let col = |k: usize| t.map(|r| [r[0], r[k]]);
    let (ta, tb, tx) = (col(1), col(2), col(3));
    let fat = [-0.13, 0.0, 0.12][look.build as usize % 3];
    let size = |y: f64| -> P {
        let k = 1.0 + (g - 1.0) * ((1.04 - y) / 0.12).clamp(0.0, 1.0);
        let q = (y - 0.69) / 0.10;
        let b = 1.0 + fat * (-(q * q)).exp();
        [line(&ta, y) * k * b, line(&tb, y) * k * b, line(&tx, y) + (b - 1.0).max(0.0) * 0.06]
    };
    // The arms' line: from the shoulder over the elbow to the wrist, and the hand on its end.
    let r0 = (if w { 0.040 } else { 0.047 }) * g.powf(0.7);
    let limbs = arms(way);
    let limbs: [Limb; 2] = std::array::from_fn(|i| {
        let s = if i == 1 { -1.0 } else { 1.0 };
        let [e, h, _] = limbs[i];
        let shoulder = [0.002, 0.888, s * (size(0.90)[1] + 0.032)];
        let elbow = [e[0], e[1], e[2] + s * (0.010 + (g - 1.0) * 0.20)];
        let hand = [h[0], h[1], h[2] + s * if sit { 0.0 } else { 0.008 + (g - 1.0) * 0.18 }];
        Limb { s, shoulder, elbow, hand, along: unit(add(hand, elbow, -1.0)) }
    });
    let near = |p: P, q: P, k: f64| -> P { std::array::from_fn(|c| lerp(p[c], q[c], k)) };
    // (`end`: 1 is the wrist, less is short of it.)
    let sleeve = |loose: f64, end: f64, flare: f64| -> [(Vec<P>, Vec<f64>); 2] {
        std::array::from_fn(|i| {
            let l = &limbs[i];
            let (s, e, h) = (l.shoulder, l.elbow, l.hand);
            let way = [(s, 1.10), (add(near(s, e, 0.28), [0.0, 0.004, l.s * 0.015], 1.0), 1.06), (near(s, e, 0.62), 1.02), (e, 0.98), (near(e, h, 0.5), 0.90), (add(h, l.along, -0.030), 0.80)];
            let part: Vec<(P, f64)> = if end < 1.0 { vec![way[0], way[1], (near(s, e, end * 1.7), 1.06)] } else { way.to_vec() };
            (part.iter().map(|q| q.0).collect(), part.iter().enumerate().map(|(i, q)| r0 * q.1 + loose + if end < 1.0 { flare * i as f64 / 2.0 } else { 0.0 }).collect())
        })
    };
    let up = [0.0, 1.0, 0.0];
    put(skin, tube(&[[-0.004, 0.95, 0.0], [-0.004, 1.01, 0.0], [0.0, 1.10, 0.0]], &even([0.050, 0.046, 0.050]), 8, AHEAD), false, 2, Plain);
    // A light space suit in layers: a dark soft suit that shows at the elbows and knees, over it a one-piece shell in the
    // club's colour with white sides, and on the outside long gloves, boots and a slim pack.
    let shoulders = 0.030;
    put(DARK, garment(&[[0.700, -0.010], [0.78, 0.002], [0.845, 0.003], [0.90, 0.003], [0.955, 0.004], [0.988, 0.004], [0.998, -0.002]], &size, None, Some(&sleeve(0.002, 1.0, 0.0)), 0.010), false, 2, Plain);
    let wide = size(0.78)[1] + 0.024;
    put(a, garment(&[[0.585, -0.012], [0.605, 0.004], [0.635, 0.013], [0.70, 0.020], [0.78, 0.021], [0.845, 0.019], [0.90, 0.017], [0.955, 0.014], [0.982, 0.012], [0.990, 0.004]], &size, None, Some(&sleeve(0.008, 0.40, 0.004)), 0.010), false, 2, Print::Suit);
    // The neck ring, split at the throat, and a slim pack on the back.
    put(c, garment(&[[0.964, 0.020], [0.972, 0.030], [0.992, 0.030], [1.000, 0.020]], &|_| [0.054, 0.064, -0.004], Some(16.0), None, 0.016), false, 2, Plain);
    put(b, garment(&[[0.700, -0.010], [0.712, 0.004], [0.80, 0.006], [0.885, 0.004], [0.900, -0.010]], &|y| { let [a, b, x] = size(y); [0.026, b * 0.56, x - a - 0.034] }, None, None, 0.010), false, 2, Plain);
    for l in &limbs {
        let (e, h) = (l.elbow, l.hand);
        let ends = [add(h, l.along, -0.008), add(h, l.along, -0.004), add(h, l.along, 0.002)];
        if !look.bare {
            put(b, tube(&[near(e, h, 0.30), near(e, h, 0.33), near(e, h, 0.66), ends[0], ends[1]], &even([0.86, 1.16, 1.04, 0.94, 0.74].map(|q| r0 * q)), 8, AHEAD), false, 2, Plain);
            put(c, tube(&[0.27, 0.285, 0.37, 0.385].map(|t| near(e, h, t)), &even([1.0, 1.24, 1.24, 1.0].map(|q| r0 * q)), 8, AHEAD), false, 1, Plain);
        } else {
            // The cuffs of the under-suit.
            put(DARK, tube(&[near(e, h, 0.30), near(e, h, 0.34), near(e, h, 0.70), ends[1], ends[2]], &even([0.84, 1.04, 1.0, 0.96, 0.80].map(|q| r0 * q)), 8, AHEAD), false, 2, Plain);
        }
    }
    // (Hands are plain balls.)
    for l in &limbs {
        put(if look.bare { skin } else { WHITE }, ball(add(l.hand, l.along, 0.022), [r0 * 1.34; 3], 8), false, 2, Plain);
    }
    if let Way::Stands(pose) = way {
        let z = FEET[pose.min(3)] * if w { 0.94 } else { 1.0 };
        let row = |y: f64, d: f64| -> Vec<P> { let [a, b, x] = size(y); (0..16).map(|i| { let t = i as f64 * 22.5 * D; [x + (a + d) * pw(t.cos(), 0.85), y, (b + d) * pw(t.sin(), 0.85)] }).collect() };
        let top = size(0.52)[1] * 0.50;
        let leg = |list: &[[f64; 2]]| -> Vec<(P, f64, f64)> {
            list.iter().map(|[y, r]| {
                let k = ((0.50 - y) / 0.36).min(1.0);
                let g8 = g.powf(0.8);
                ([0.004 + 0.010 * (k * std::f64::consts::PI).sin(), *y, lerp(top, z, k).max(r * g8 + 0.003)], r * g8 * if w { 0.97 } else { 1.0 }, r * g8)
            }).collect()
        };
        put(DARK, both_legs(&leg(&[[0.40, 0.050], [0.36, 0.058], [0.26, 0.052], [0.17, 0.046], [0.10, 0.042]])), false, 2, Plain);
        put(a, trousers(&[row(0.665, 0.006), row(0.64, 0.010), row(0.59, 0.010), row(0.545, 0.010)], &leg(&[[0.455, 0.076], [0.38, 0.072], [0.315, 0.070], [0.308, 0.062]]), 0.500), false, 2, Print::Suit);
        put(WHITE, both_legs(&leg(&[[0.292, 0.064], [0.296, 0.073], [0.318, 0.075], [0.322, 0.066]])), false, 2, Plain);
        put(b, both_legs(&leg(&[[0.060, 0.044], [0.12, 0.047], [0.19, 0.057], [0.232, 0.064], [0.238, 0.056]])), false, 2, Plain);
        put(c, both_legs(&leg(&[[0.216, 0.060], [0.219, 0.069], [0.240, 0.071], [0.243, 0.062]])), false, 2, Plain);
        for s in [1.0, -1.0] {
            let sole = |y: f64, k: f64| -> Vec<P> {
                (0..12).map(|i| {
                    let (sn, c) = (std::f64::consts::TAU * i as f64 / 12.0).sin_cos();
                    [0.026 + if c > 0.0 { 0.108 } else { 0.080 } * k * pw(c, 0.82), y, s * (z + (0.046 + 0.010 * c) * k * pw(sn, 0.82) + 0.006 * c.max(0.0))]
                }).collect()
            };
            let upper = |[y, a, b, x]: [f64; 4]| -> Vec<P> { level(y, a, b, x, 0.85).into_iter().map(|p| [p[0], p[1], s * (z + p[2])]).collect() };
            put(WHITE, rings(&[sole(0.0, 0.98), sole(0.004, 1.06), sole(0.028, 1.07), sole(0.034, 0.98)], None, None), false, 1, Plain);
            put(b, rings(&[sole(0.026, 0.90), sole(0.040, 0.985), sole(0.056, 0.93), upper([0.078, 0.078, 0.046, 0.014]), upper([0.100, 0.054, 0.043, -0.002]), upper([0.112, 0.048, 0.041, -0.006]), upper([0.116, 0.040, 0.034, -0.006])], None, None), false, 2, Plain);
        }
    } else {
        // The harness.
        for s in [1.0, -1.0] {
            let over = |y: f64, c: f64| -> P { let [p, q, x] = size(y); [x + (p + shoulders + 0.012) * pw((c * D).cos(), 0.85), y, s * (q + shoulders + 0.012) * pw((c * D).sin(), 0.85)] };
            put(GEAR, tube(&[over(0.60, 30.0), over(0.70, 34.0), over(0.80, 32.0), over(0.88, 33.0), over(0.945, 42.0), [0.012, 0.992, s * 0.092], [-0.07, 0.965, s * 0.088]], &[[0.005, 0.016]; 7], 8, AHEAD), false, 2, Plain);
        }
    }
    // The head.
    let f = look.face;
    put(skin, head_net(f), true, 2, Print::Face);
    let y = CY - 0.020;
    for s in [1.0, -1.0] {
        put(skin, ball(skull(f, s * 94.0, -8.0, 0.99), [0.030, 0.040, 0.020], 8), true, 2, Plain);
    }
    let style = look.hair % HAIR.len() as u8;
    for net in hair(style, f) {
        put(tint, net, true, 2, Plain);
    }
    if style == 6 {
        put(c, tube(&[[-0.168, 1.405, 0.0], [-0.170, 1.406, 0.0], [-0.196, 1.418, 0.0], [-0.198, 1.419, 0.0]], &even([0.030, 0.042, 0.042, 0.030]), 8, up), true, 1, Plain);
    }
    if !look.wear.is_multiple_of(3) {
        // Thin black frames, bent a little round the face.
        let sq = |x: f64| x * x;
        let at = |y: f64, z: f64| -> P { [0.013 + (HX * (1.0 - sq(z / 0.208) - sq((y - CY) / HY)).max(0.0).sqrt()).max(0.55 * HX * (1.0 - sq(z / 0.208)).max(0.0).sqrt() + 0.078), y, z] };
        let round = look.wear % 3 == 1;
        for s in [1.0, -1.0] {
            let rim: Vec<P> = (0..20).map(|i| {
                let t = std::f64::consts::TAU * i as f64 / 20.0;
                let e = if round { 1.0 } else { 0.42 };
                at(y + if round { 0.077 } else { 0.066 } * pw(t.sin(), e), s * (0.092 + 0.077 * pw(t.cos(), e)))
            }).collect();
            put(BLACK, hoop(&rim, 0.0030), true, 1, Plain);
            let side = at(y + 0.012, s * 0.168);
            let ear = skull(f, s * 88.0, 2.0, 0.99);
            put(BLACK, tube(&[side, [side[0] - 0.03, side[1], s * 0.190], ear], &even([0.0030; 3]), 6, AHEAD), true, 1, Plain);
        }
        put(BLACK, tube(&[-0.016, -0.006, 0.006, 0.016].map(|z| at(y + 0.012 - z * z * 6.0, z)), &even([0.0030; 4]), 6, AHEAD), true, 1, Plain);
    }
    // Headset: a band over the crown, a cup on each ear and a microphone.
    let puff = [0.0, 0.06, 0.0, 0.10, 0.05, 0.04, 0.0, 0.02][style as usize];
    let ear = |s: f64, o: f64| skull(f, s * 94.0, -8.0, o);
    let arc: [f64; 7] = [-94.0, -60.0, -30.0, 0.0, 30.0, 60.0, 94.0];
    put(GEAR, tube(&arc.map(|a| { let p = skull(f, if a < 0.0 { -92.0 } else { 92.0 }, 90.0 - a.abs(), 1.17 + puff); [p[0] - 0.004, p[1], p[2]] }), &[[0.024, 0.010]; 7], 6, AHEAD), true, 2, Plain);
    for s in [1.0, -1.0] {
        let (p, q) = (ear(s, 1.02 + puff), ear(s, 1.24 + puff));
        let z = |p: P, d: f64| add(p, [0.0, 0.0, s * d], 1.0);
        put(GEAR, tube(&[p, z(p, 0.004), z(q, -0.004), q], &even([0.050, 0.062, 0.062, 0.050]), 10, AHEAD), true, 1, Plain);
        put(c, tube(&[q, z(q, 0.002), z(q, 0.010), z(q, 0.012)], &even([0.030, 0.038, 0.038, 0.030]), 10, AHEAD), true, 1, Plain);
    }
    let m = ear(-1.0, 1.12);
    put(GEAR, tube(&[add(m, [0.03, -0.03, 0.0], 1.0), add(m, [0.085, -0.085, 0.012], 1.0), [HX * 0.80, CY - 0.150, -0.140]], &even([0.007; 3]), 6, AHEAD), true, 1, Plain);
    put(GEAR, ball([HX * 0.84, CY - 0.151, -0.132], [0.012, 0.012, 0.018], 6), true, 1, Plain);
    Body { pieces: out, wide }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::forge::Paint;
    use crate::stage::CLUBS;

    #[test]
    fn it_makes_the_pilots_the_tool_makes() {
        let dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR"));
        let crew: serde_json::Value = serde_json::from_str(include_str!("../robots/crew.json")).unwrap();
        let mut n = 0;
        for (c, club) in CLUBS.iter().enumerate() {
            let p = Paint::club(c, false);
            for (number, m) in crew[&club.id]["men"].as_object().unwrap() {
                let body = build(&Look::read(&m["look"]), &Suit([p.base, p.second, p.third]), Way::Sits);
                let all = std::fs::read(dir.join(format!("scenes/crew/{}_{number}.bin", club.id))).unwrap();
                let size = u32::from_le_bytes(all[..4].try_into().unwrap()) as usize;
                let head: serde_json::Value = serde_json::from_slice(&all[4..4 + size]).unwrap();
                let list = head["pieces"].as_array().unwrap();
                assert_eq!(list.len(), body.pieces.len(), "{} {number}", club.id);
                let mut rest = all[4 + size..].iter().copied();
                for (i, (a, b)) in list.iter().zip(&body.pieces).enumerate() {
                    let at = format!("{} {number}, piece {i}", club.id);
                    assert_eq!((a["points"].as_u64().unwrap() as usize, a["faces"].as_u64().unwrap() as usize), (b.net.pts.len(), b.net.faces.len()), "{at}");
                    assert_eq!((a["steps"].as_u64().unwrap() as u32, a["head"].as_bool().unwrap(), a["paint"].as_u64().unwrap()), (b.steps, b.head, b.print as u64), "{at}");
                    assert_eq!(a["color"].as_array().unwrap().iter().map(|x| x.as_u64().unwrap() as u8).collect::<Vec<_>>(), b.color, "{at}");
                    let mut word = || i16::from_le_bytes([rest.next().unwrap(), rest.next().unwrap()]);
                    for p in &b.net.pts {
                        for x in p {
                            assert!((word() as f64 - x * 16000.0).abs() < 1.6, "{at}");
                        }
                    }
                    for f in &b.net.faces {
                        assert_eq!(rest.next().unwrap() as usize, f.len(), "{at}");
                        for i in f {
                            assert_eq!(u16::from_le_bytes([rest.next().unwrap(), rest.next().unwrap()]) as usize, *i, "{at}");
                        }
                    }
                }
                n += 1;
            }
        }
        assert_eq!(n, 120);
    }
}
