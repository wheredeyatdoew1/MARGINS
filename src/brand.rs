//! What a club is called and what it shows once somebody has changed that: another name, other letters, the crest that is
//! drawn for it, or a picture of one's own. The league keeps what was chosen ([`Brand`]); whatever is drawn asks here.

use crate::canvas::Canvas;
use crate::forge::Rgb;
use crate::forge::Paint;
use crate::league::teams::{self, Came};
use crate::league::{Kit, League, closet};
use crate::logos::{self, Logo};
use crate::stage::{self, CLUBS};
use crate::trace::Drawn;
use glam::Vec2;
use serde::{Deserialize, Serialize};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU32, Ordering::Relaxed};
use std::sync::{Arc, RwLock};

/// Which sign a club has.
#[derive(Debug, Clone, PartialEq, Default, Serialize, Deserialize)]
pub enum Sign {
    /// The one it came with.
    #[default]
    First,
    /// A shield in the colours of its uniform with its letters on it: which of [`SHAPES`].
    Crest(u16),
    /// A picture in [`folder`].
    Picture(String),
    /// One of the drawn ones that came with the game ([`stage::FILED`]).
    Own(u8),
}

/// What is different about a club (empty: nothing).
#[derive(Debug, Clone, PartialEq, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct Brand {
    pub town: String,
    pub name: String,
    pub short: String,
    pub sign: Sign,
    /// The two colours it has on every page and board (none: those of its uniform).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub ui: Option<[Rgb; 2]>,
}

/// How many crests there are ([`crate::marks::split`]).
pub const SHAPES: u16 = crate::marks::CRESTS;
/// How long a name may be: the town, the club, the letters.
pub const LONG: [usize; 3] = [16, 14, 4];
/// A picture is kept so large (dots each way), and has to be this large at least.
const DOTS: usize = 1080;
const LEAST: u32 = 128;

/// A picture that is a sign: its dots, and the same laid on in a few colours one after the other ([`Picture::flat`]).
pub struct Picture {
    n: usize,
    /// Red, green and blue (already times how much there is) and how much there is, 0 to 1.
    dots: Vec<[f32; 4]>,
    inks: Vec<[f32; 3]>,
}

enum Shown {
    /// The one this club came with.
    First(usize),
    Crest(Logo),
    Picture(Picture),
    Drawn(Drawn),
}

/// How a club is to be, and in which colours its shield is drawn (none: it has none, or the one it came with).
type Want = (Brand, Option<[Rgb; 2]>);

#[derive(Default)]
struct Now {
    signs: Vec<Option<Arc<Shown>>>,
    /// The letters of those who have a sign or letters of their own.
    own: Vec<bool>,
    sheets: [Option<String>; 2],
    turn: u64,
    was: Vec<Want>,
}
static NOW: RwLock<Option<Now>> = RwLock::new(None);

/// Where one's own pictures are kept.
pub fn folder() -> Option<PathBuf> {
    League::folder().map(|f| f.join("logos"))
}

/// The pictures there are, by name.
pub fn pictures() -> Vec<String> {
    let mut all: Vec<String> = folder().and_then(|d| std::fs::read_dir(d).ok()).into_iter().flatten().flatten()
        .filter(|f| f.path().extension().is_some_and(|e| e.eq_ignore_ascii_case("png") || e.eq_ignore_ascii_case("svg")))
        .map(|f| f.file_name().to_string_lossy().into_owned())
        .collect();
    all.sort_by_key(|n| n.to_lowercase());
    all
}

/// A PNG or a JPEG as dots.
fn opened(from: &Path) -> Result<(usize, usize, Vec<u8>), String> {
    let end = from.extension().map(|e| e.to_string_lossy().to_ascii_lowercase()).unwrap_or_default();
    let bad = || "THIS PICTURE CAN'T BE OPENED".to_string();
    let (w, h, px) = match end.as_str() {
        "png" => russet_render::read_png(from).map_err(|_| bad())?,
        "jpg" | "jpeg" => {
            use jpeg_decoder::PixelFormat::*;
            let mut d = jpeg_decoder::Decoder::new(std::io::BufReader::new(std::fs::File::open(from).map_err(|_| bad())?));
            let px = d.decode().map_err(|_| bad())?;
            let i = d.info().ok_or_else(bad)?;
            let px: Vec<u8> = match i.pixel_format {
                RGB24 => px.as_chunks::<3>().0.iter().flat_map(|c| [c[0], c[1], c[2], 255]).collect(),
                L8 => px.iter().flat_map(|g| [*g, *g, *g, 255]).collect(),
                CMYK32 => px.as_chunks::<4>().0.iter().flat_map(|c| { let k = c[3] as u32; [(c[0] as u32 * k / 255) as u8, (c[1] as u32 * k / 255) as u8, (c[2] as u32 * k / 255) as u8, 255] }).collect(),
                L16 => return Err(bad()),
            };
            (i.width as u32, i.height as u32, px)
        }
        _ => return Err("ONLY PNG AND JPEG PICTURES CAN BE A LOGO".into()),
    };
    if w.max(h) < LEAST {
        return Err(format!("TOO SMALL: {w} BY {h}. 1080 BY 1080 IS BEST"));
    }
    if w.max(h) > 8192 {
        return Err(format!("TOO LARGE: {w} BY {h}. 1080 BY 1080 IS BEST"));
    }
    Ok((w as usize, h as usize, px))
}

/// The same in a square, without its plain background.
fn dots(from: &Path) -> Result<(usize, Vec<u8>), String> {
    let (w, h, px) = opened(from)?;
    let px = uncovered(w, h, px);
    // (Only as much of it as there is something on, in the middle of a square.)
    let there = |i: usize| px[i * 4 + 3] > 12;
    let (mut x0, mut x1, mut y0, mut y1) = (w, 0, h, 0);
    for i in (0..w * h).filter(|i| there(*i)) {
        (x0, x1, y0, y1) = (x0.min(i % w), x1.max(i % w + 1), y0.min(i / w), y1.max(i / w + 1));
    }
    if x1 <= x0 {
        return Err("THE PICTURE IS EMPTY".into());
    }
    let (cw, ch) = (x1 - x0, y1 - y0);
    let n = cw.max(ch) + cw.max(ch) / 40 * 2;
    let mut out = vec![0u8; n * n * 4];
    let (x, y) = ((n - cw) / 2, (n - ch) / 2);
    for r in 0..ch {
        out[((y + r) * n + x) * 4..][..cw * 4].copy_from_slice(&px[((y0 + r) * w + x0) * 4..][..cw * 4]);
    }
    Ok((n, out))
}

/// Without its plain background, if it has one instead of a transparent one: whatever is like its corners and hangs
/// together with its rim.
fn uncovered(w: usize, h: usize, mut px: Vec<u8>) -> Vec<u8> {
    let dot = |px: &[u8], i: usize| -> [i32; 3] { [0, 1, 2].map(|k| px[i * 4 + k] as i32) };
    let far = |a: [i32; 3], b: [i32; 3]| (0..3).map(|k| (a[k] - b[k]).abs()).max().unwrap_or(0);
    if px.as_chunks::<4>().0.iter().any(|p| p[3] < 128) {
        return px;
    }
    let corners = [0, w - 1, (h - 1) * w, h * w - 1].map(|i| dot(&px, i));
    let back = corners[0];
    if corners.iter().any(|c| far(*c, back) > 24) {
        return px;
    }
    let mut off = vec![false; w * h];
    let mut all: Vec<usize> = (0..w).flat_map(|x| [x, (h - 1) * w + x]).chain((0..h).flat_map(|y| [y * w, y * w + w - 1])).collect();
    while let Some(i) = all.pop() {
        if off[i] || far(dot(&px, i), back) > 30 {
            continue;
        }
        off[i] = true;
        let (x, y) = (i % w, i / w);
        all.extend([(x > 0).then(|| i - 1), (x + 1 < w).then(|| i + 1), (y > 0).then(|| i - w), (y + 1 < h).then(|| i + w)].into_iter().flatten());
    }
    // The dots beside it are part background, part whatever is on the picture there: only that is left of them.
    let was = px.clone();
    for i in 0..w * h {
        if off[i] {
            px[i * 4 + 3] = 0;
            continue;
        }
        let (x, y) = (i % w, i / w);
        let near = || (y.saturating_sub(2)..(y + 3).min(h)).flat_map(|v| (x.saturating_sub(2)..(x + 3).min(w)).map(move |u| v * w + u));
        if near().any(|j| off[j]) {
            let c = near().map(|j| dot(&was, j)).max_by_key(|c| far(*c, back)).unwrap_or(back);
            let much = far(dot(&was, i), back) as f32 / far(c, back).max(1) as f32;
            (0..3).for_each(|k| px[i * 4 + k] = c[k] as u8);
            px[i * 4 + 3] = (((much - 0.10) / 0.80).clamp(0.0, 1.0) * 255.0) as u8;
        }
    }
    px
}

/// How many dots a picture for an end zone has each way: it lies in the middle of a square, over all of its width and as much
/// of its height as an end zone has ([`crate::ground`]).
const BAND: [usize; 3] = [2048, 2048, 384];
/// A picture from anywhere for the end zones: what it is called there (`before`: how its name begins). One that is long enough
/// fills them, any other lies in the middle.
pub fn imports_for_a_zone(from: &Path, before: &str) -> Result<String, String> {
    let (w, h, px) = opened(from)?;
    let [n, wide, high] = BAND;
    let (to_w, to_h) = if w >= h * 3 { (wide, high) } else { ((w * high / h).max(1), high) };
    let mut out = vec![0u8; n * n * 4];
    for y in 0..to_h {
        let (v0, v1) = (y * h / to_h, ((y + 1) * h).div_ceil(to_h).min(h));
        for x in 0..to_w {
            let (u0, u1) = (x * w / to_w, ((x + 1) * w).div_ceil(to_w).min(w));
            let mut s = [0u32; 4];
            for v in v0..v1 {
                for p in px[(v * w + u0) * 4..(v * w + u1) * 4].as_chunks::<4>().0 {
                    (0..3).for_each(|k| s[k] += p[k] as u32 * p[3] as u32);
                    s[3] += p[3] as u32;
                }
            }
            let to = (((n - high) / 2 + y) * n + (n - to_w) / 2 + x) * 4;
            (0..3).for_each(|k| out[to + k] = (s[k] / s[3].max(1)) as u8);
            out[to + 3] = (s[3] / ((v1 - v0) * (u1 - u0)) as u32) as u8;
        }
    }
    let dir = folder().ok_or("THE LOGO FOLDER IS MISSING")?;
    std::fs::create_dir_all(&dir).map_err(|e| e.to_string())?;
    let stem: String = from.file_stem().map(|s| s.to_string_lossy().into_owned()).unwrap_or_default().chars().map(|c| if c.is_ascii_alphanumeric() || c == '-' { c.to_ascii_lowercase() } else { '-' }).take(24).collect();
    let name = (1..1000).map(|k| if k == 1 { format!("{before}{stem}.png") } else { format!("{before}{stem} {k}.png") }).find(|k| !dir.join(k).exists()).ok_or("THERE ARE TOO MANY PICTURES")?;
    russet_render::write_png(&dir.join(&name), n as u32, n as u32, &out).map_err(|e| e.to_string())?;
    Ok(name)
}

/// A picture from anywhere becomes one of them: what it is called there.
pub fn imports(from: &Path) -> Result<String, String> {
    let (n, px) = dots(from)?;
    let clear = px.as_chunks::<4>().0.iter().filter(|p| p[3] < 128).count();
    if clear < px.len() / 4 / 50 {
        return Err("THE PICTURE NEEDS A TRANSPARENT OR PLAIN BACKGROUND".into());
    }
    if clear + 200 > px.len() / 4 {
        return Err("THE PICTURE IS EMPTY".into());
    }
    let dir = folder().ok_or("THE LOGO FOLDER IS MISSING")?;
    std::fs::create_dir_all(&dir).map_err(|e| e.to_string())?;
    let stem: String = from.file_stem().map(|s| s.to_string_lossy().into_owned()).unwrap_or_default().chars().map(|c| if c.is_ascii_alphanumeric() || c == '-' { c.to_ascii_lowercase() } else { '-' }).take(24).collect();
    let stem = stem.trim_matches('-');
    let stem = if stem.is_empty() { "logo" } else { stem };
    let small = shrunk(n, &px);
    let png = dir.join("new.tmp");
    russet_render::write_png(&png, DOTS as u32, DOTS as u32, &small).map_err(|e| e.to_string())?;
    let made = std::fs::read(&png).map_err(|e| e.to_string())?;
    // (The same one again is the same one; another one of that name gets a number.)
    for n in 1..99 {
        let name = if n == 1 { format!("{stem}.png") } else { format!("{stem}-{n}.png") };
        let to = dir.join(&name);
        match std::fs::read(&to) {
            Ok(there) if there == made => {
                let _ = std::fs::remove_file(&png);
                return Ok(name);
            }
            Ok(_) => continue,
            Err(_) => return std::fs::rename(&png, &to).map(|_| name).map_err(|e| e.to_string()),
        }
    }
    Err("TOO MANY LOGOS WITH THAT NAME".into())
}

/// One of the pictures as shapes of so many colours, beside it in the folder: what that is called.
pub fn vector(name: &str, colors: u8) -> Result<String, String> {
    let dir = folder().ok_or("THE LOGO FOLDER IS MISSING")?;
    let (n, px) = dots(&dir.join(name))?;
    let drawn = crate::trace::traces(n, &px, colors);
    if drawn.layers.is_empty() {
        return Err("THE PICTURE IS EMPTY".into());
    }
    let to = format!("{}-{colors}.svg", name.trim_end_matches(".png"));
    // (One that is there already may be somebody's logo: another beside it.)
    let to = (1..).map(|n| if n == 1 { to.clone() } else { format!("{}-{n}.svg", to.trim_end_matches(".svg")) }).find(|t| !dir.join(t).exists()).unwrap_or(to);
    std::fs::write(dir.join(&to), drawn.svg()).map_err(|e| e.to_string())?;
    Ok(to)
}
/// Such shapes aren't wanted after all.
pub fn forgets(name: &str) {
    if let Some(d) = folder().filter(|_| name.ends_with(".svg") && !name.contains(['/', '\\'])) {
        let _ = std::fs::remove_file(d.join(name));
    }
}

/// The mean of whatever lies under each dot, with as much weight as there is of it.
fn shrunk(n: usize, px: &[u8]) -> Vec<u8> {
    let of = |x: usize| (x * n / DOTS, ((x + 1) * n).div_ceil(DOTS).min(n));
    let mut out = Vec::with_capacity(DOTS * DOTS * 4);
    for y in 0..DOTS {
        for x in 0..DOTS {
            let ((x0, x1), (y0, y1)) = (of(x), of(y));
            let mut s = [0u32; 4];
            for v in y0..y1 {
                for u in x0..x1 {
                    let p = &px[(v * n + u) * 4..][..4];
                    (0..3).for_each(|k| s[k] += p[k] as u32 * p[3] as u32);
                    s[3] += p[3] as u32;
                }
            }
            let all = ((x1 - x0) * (y1 - y0)) as u32;
            out.extend((0..3).map(|k| (s[k] / s[3].max(1)) as u8));
            out.push((s[3] / all) as u8);
        }
    }
    out
}

impl Picture {
    pub fn read(file: &Path) -> Option<Picture> {
        let (w, h, px) = russet_render::read_png(file).ok().filter(|p| p.0 == p.1 && p.0 >= 8)?;
        Some(Picture::of(w as usize, h as usize, &px))
    }
    fn of(n: usize, _h: usize, px: &[u8]) -> Picture {
        let dots: Vec<[f32; 4]> = px.as_chunks::<4>().0.iter().map(|p| { let a = p[3] as f32 / 255.0; [p[0] as f32 / 255.0 * a, p[1] as f32 / 255.0 * a, p[2] as f32 / 255.0 * a, a] }).collect();
        // Its colours: a dozen of them that everything on it is near, or between two of.
        let some: Vec<[f32; 3]> = dots.iter().step_by((n * n / 9000).max(1)).filter(|d| d[3] > 0.9).map(|d| [d[0] / d[3], d[1] / d[3], d[2] / d[3]]).collect();
        let far = |a: &[f32; 3], b: &[f32; 3]| (0..3).map(|k| (a[k] - b[k]).powi(2)).sum::<f32>();
        let mut inks: Vec<[f32; 3]> = some.first().copied().into_iter().collect();
        while inks.len() < 12 && !inks.is_empty() {
            let (next, d) = some.iter().map(|s| (s, inks.iter().map(|i| far(i, s)).fold(9.0, f32::min))).max_by(|a, b| a.1.total_cmp(&b.1)).map_or(([0.0; 3], 0.0), |x| (*x.0, x.1));
            if d < 0.003 {
                break;
            }
            inks.push(next);
        }
        for _ in 0..8 {
            let mut sum = vec![[0.0f32; 4]; inks.len()];
            for s in &some {
                let k = (0..inks.len()).min_by(|a, b| far(&inks[*a], s).total_cmp(&far(&inks[*b], s))).unwrap_or(0);
                (0..3).for_each(|i| sum[k][i] += s[i]);
                sum[k][3] += 1.0;
            }
            inks.iter_mut().zip(sum).filter(|x| x.1[3] > 0.0).for_each(|(i, s)| *i = [s[0] / s[3], s[1] / s[3], s[2] / s[3]]);
        }
        Picture { n, dots, inks }
    }

    /// What lies between two places of it, both 0 to 1 (as an image has them: from the left, from above).
    fn at(&self, a: Vec2, b: Vec2) -> [f32; 4] {
        let n = self.n as f32;
        let (x0, y0) = ((a.x * n).max(0.0) as usize, (a.y * n).max(0.0) as usize);
        let (x1, y1) = (((b.x * n).ceil().max(0.0) as usize).min(self.n).max(x0 + 1), ((b.y * n).ceil().max(0.0) as usize).min(self.n).max(y0 + 1));
        if x0 >= self.n || y0 >= self.n || b.x <= 0.0 || b.y <= 0.0 {
            return [0.0; 4];
        }
        let mut s = [0.0; 4];
        for y in y0..y1.min(self.n) {
            for d in &self.dots[y * self.n + x0..y * self.n + x1.min(self.n)] {
                (0..4).for_each(|k| s[k] += d[k]);
            }
        }
        s.map(|x| x / ((x1 - x0) * (y1 - y0)) as f32)
    }

    fn paints(&self, c: &mut Canvas, at: Vec2, size: f32) {
        // (A little air around it, as the others have.)
        let (at, size) = (at + size * 0.05, size * 0.90);
        let (lo, hi) = (at.floor().max(Vec2::ZERO), (at + size).ceil());
        for y in lo.y as usize..(hi.y as usize).min(c.high) {
            for x in lo.x as usize..(hi.x as usize).min(c.wide) {
                let p = Vec2::new(x as f32, y as f32);
                let d = self.at((p - at) / size, (p + 1.0 - at) / size);
                if d[3] > 0.0 {
                    c.over(x, y, [d[0] / d[3], d[1] / d[3], d[2] / d[3], d[3]]);
                }
            }
        }
    }

    /// In layers, as [`logos::flat`] has them: each dot is one of its colours, or one of them with some of another over it.
    fn flat(&self, n: usize) -> Vec<(Rgb, Vec<u8>)> {
        let mut c = Canvas::new(n, n);
        self.paints(&mut c, Vec2::ZERO, n as f32);
        let px = c.rgba();
        let mut out: Vec<(Rgb, Vec<u8>)> = self.inks.iter().map(|i| (i.map(|x| (x * 255.0).round() as u8), vec![0u8; n * n])).collect();
        for (i, p) in px.as_chunks::<4>().0.iter().enumerate().filter(|p| p.1[3] > 0) {
            let is = [0, 1, 2].map(|k| p[k] as f32 / 255.0);
            let mut best = (f32::MAX, 0, 0, 0.0f32);
            for a in 0..self.inks.len() {
                for b in a..self.inks.len() {
                    let (u, v) = (&self.inks[a], &self.inks[b]);
                    let long: f32 = (0..3).map(|k| (v[k] - u[k]).powi(2)).sum();
                    let t = if long < 1e-6 { 0.0 } else { ((0..3).map(|k| (is[k] - u[k]) * (v[k] - u[k])).sum::<f32>() / long).clamp(0.0, 1.0) };
                    let off: f32 = (0..3).map(|k| (u[k] + (v[k] - u[k]) * t - is[k]).powi(2)).sum::<f32>() + if a == b { 0.0 } else { 0.0008 };
                    if off < best.0 {
                        best = (off, a, b, t);
                    }
                }
            }
            let (_, a, b, t) = best;
            if p[3] < 250 || a == b || t < 0.02 {
                out[if t > 0.5 { b } else { a }].1[i] = p[3];
            } else {
                (out[a].1[i], out[b].1[i]) = (255, (t * 255.0).round() as u8);
            }
        }
        out
    }
}

/// The two colours of each club on a page, one after the other (0: as it has always been).
static HUES: [AtomicU32; 64] = [const { AtomicU32::new(0) }; 64];
/// The same for what it plays in, whatever its pages look like.
static WORN: [AtomicU32; 64] = [const { AtomicU32::new(0) }; 64];

/// Which two colours a club has on pages and boards.
pub fn hues(club: usize) -> [Rgb; 2] {
    hues_of(&HUES, club)
}
/// The colours a club's people, stands and tents have: its two, and a dark one that goes with them.
pub fn dress(club: usize) -> [Rgb; 3] {
    with_dark(club, hues_of(&WORN, club))
}
/// The same for its rooms, which look like its pages.
pub fn rooms(club: usize) -> [Rgb; 3] {
    with_dark(club, hues(club))
}
fn with_dark(club: usize, [a, b]: [Rgb; 2]) -> [Rgb; 3] {
    let c = &CLUBS[club % CLUBS.len()];
    [a, b, if a == c.color { c.dark } else { crate::clay::mix(a, [14, 15, 24], 0.74) }]
}
fn hues_of(from: &[AtomicU32; 64], club: usize) -> [Rgb; 2] {
    let c = club % CLUBS.len();
    let get = |k: usize, or: Rgb| match from[(c * 2 + k) % 64].load(Relaxed) {
        0 => or,
        x => [(x >> 16) as u8, (x >> 8) as u8, x as u8],
    };
    [get(0, CLUBS[c].color), get(1, CLUBS[c].second)]
}
fn dyes(to: &[AtomicU32; 64], all: impl Iterator<Item = Option<[Rgb; 2]>>) {
    let mut all = all.fuse();
    for h in to.as_chunks::<2>().0 {
        let two = all.next().flatten();
        (0..2).for_each(|k| h[k].store(two.map_or(0, |t| 1 << 24 | (t[k][0] as u32) << 16 | (t[k][1] as u32) << 8 | t[k][2] as u32), Relaxed));
    }
}

/// From now on the clubs are called and look as they do in this league.
pub fn wears(l: &League) {
    crate::ground::wears(l);
    // (Pages know the colours of those that are always the same.)
    let kits: Vec<_> = (0..CLUBS.len().min(l.clubs.len())).map(|c| {
        let (now, first) = (l.kit(Some(c as u8)).paint, Kit::first(c as u8).paint);
        ([now.base, now.second] != [first.base, first.second]).then_some([now.base, now.second])
    }).collect();
    dyes(&HUES, kits.iter().zip(&l.clubs).map(|(k, c)| c.brand.ui.or(*k)));
    dyes(&WORN, kits.iter().copied());
    puts((0..CLUBS.len()).map(|c| match l.clubs.get(c) {
        Some(_) => {
            let brand = l.shows(c as u8);
            // (What is drawn from its colours changes with them.)
            let (kit, first) = (l.kit(Some(c as u8)).paint, Kit::first(c as u8).paint);
            let two = [kit.base, kit.second];
            let drawn = match brand.sign {
                Sign::Crest(_) => true,
                Sign::First => c >= stage::FILED as usize && two != [first.base, first.second],
                Sign::Picture(_) | Sign::Own(_) => false,
            };
            (brand, drawn.then_some(two))
        }
        None => Default::default(),
    }).collect());
}
/// Everybody is who they always were.
pub fn nobody() {
    crate::ground::nobody();
    let Some(all) = DEALT.read().ok().and_then(|d| d.clone()) else {
        dyes(&HUES, std::iter::empty());
        dyes(&WORN, std::iter::empty());
        puts(vec![Default::default(); CLUBS.len()]);
        return;
    };
    let two = |x: &Came| [x.paint.base, x.paint.second];
    dyes(&HUES, all.iter().map(|x| Some(two(x))));
    dyes(&WORN, all.iter().map(|x| Some(two(x))));
    puts(all.iter().map(|x| (Brand { town: x.town.clone(), name: x.name.clone(), short: x.short.clone(), sign: Sign::Crest(x.crest), ui: None }, Some(two(x)))).collect());
}

/// Those who play when there is no league: dealt when the game starts.
static DEALT: RwLock<Option<Arc<Vec<Came>>>> = RwLock::new(None);
pub fn deals(seed: u64) {
    if let Ok(mut d) = DEALT.write() {
        *d = Some(Arc::new(teams::deal(seed, CLUBS.len())));
    }
    nobody();
}
/// What one of them wears (none: nobody was dealt).
pub(crate) fn worn(club: usize, away: bool) -> Option<Paint> {
    let d = DEALT.read().ok()?;
    let x = d.as_ref()?.get(club % CLUBS.len())?;
    Some(if away { closet::made(club as u8, 1, &x.paint) } else { x.paint })
}
/// Whether a club's sign is a shield (a drawn one fills its place less).
pub fn shield(club: usize) -> bool {
    match shown(club).as_deref() {
        Some(s) => matches!(s, Shown::Crest(_)),
        None => club >= stage::FILED as usize,
    }
}

fn puts(want: Vec<Want>) {
    let plain = |w: &[Want]| w.iter().all(|b| *b == Want::default());
    {
        let now = NOW.read().unwrap_or_else(|e| e.into_inner());
        if now.as_ref().map_or(plain(&want), |n| n.was == want) {
            return;
        }
    }
    stage::rename(want.iter().map(|(b, _)| [b.town.clone(), b.name.clone(), b.short.clone()]).collect());
    let mut now = NOW.write().unwrap_or_else(|e| e.into_inner());
    let mut n = now.take().unwrap_or_default();
    n.turn += 1;
    n.signs = want.iter().enumerate().map(|(c, (b, two))| {
        if b.sign == Sign::First && two.is_none() && (b.short.is_empty() || c < stage::FILED as usize) {
            return None;
        }
        shows(c, &b.sign, two.unwrap_or([CLUBS[c].color, CLUBS[c].second]), &CLUBS[c].short).map(Arc::new)
    }).collect();
    n.own = want.iter().zip(&n.signs).map(|((b, _), s)| s.is_some() || !b.short.is_empty()).collect();
    n.was = want;
    n.sheets = [None, None];
    *now = Some(n);
}

/// The colours of a club's signs when these two are its own: with the light and the dark one for letters and edges, which are
/// of the club's own shades, or of these colours'.
pub fn inks(club: usize, two: [Rgb; 2]) -> crate::marks::Inks {
    let (light, dark) = if two == [stage::first(club).color, stage::first(club).second] { logos::edges(club) } else { ([0xfb, 0xfa, 0xf5], two[0].map(|x| (x as f32 * 0.20 + 9.0) as u8)) };
    [two[0], two[1], light, dark]
}

/// Keeps what somebody has made beside the other pictures, under a name nobody has yet: which one.
pub fn makes(short: &str, svg: &str) -> Result<String, String> {
    makes_for("own ", short, svg)
}
/// The same, its name beginning so.
pub fn makes_for(before: &str, short: &str, svg: &str) -> Result<String, String> {
    let dir = folder().ok_or("THE LOGO FOLDER IS MISSING")?;
    std::fs::create_dir_all(&dir).map_err(|_| "THE LOGO FOLDER CAN'T BE CREATED")?;
    let short: String = short.chars().filter(|c| c.is_ascii_alphanumeric()).collect::<String>().to_lowercase();
    let name = (1..10_000).map(|n| format!("{before}{short} {n}.svg")).find(|n| !dir.join(n).exists()).ok_or("THERE ARE TOO MANY LOGOS")?;
    std::fs::write(dir.join(&name), svg).map_err(|_| "THE LOGO COULDN'T BE SAVED")?;
    Ok(name)
}

/// A sign as it would look on a club in these two colours. None: there is no such picture (any longer).
fn shows(club: usize, sign: &Sign, two: [Rgb; 2], short: &str) -> Option<Shown> {
    let [_, _, light, dark] = inks(club, two);
    let k = match sign {
        Sign::Picture(f) if f.ends_with(".svg") => return Drawn::reads(&std::fs::read_to_string(folder()?.join(f)).ok()?).map(Shown::Drawn),
        Sign::Picture(f) => return Picture::read(&folder()?.join(f)).map(Shown::Picture),
        Sign::Own(k) => return Some(Shown::First(*k as usize % stage::FILED as usize)),
        Sign::Crest(k) => *k as usize,
        Sign::First if club < stage::FILED as usize => return Some(Shown::First(club)),
        Sign::First => logos::shape(&CLUBS[club].id),
    };
    Some(Shown::Crest(logos::crest(two[0], two[1], light, dark, short, k)))
}
/// The same in layers, to choose from.
pub fn would(club: usize, sign: &Sign, two: [Rgb; 2], short: &str, n: usize) -> Vec<(Rgb, Vec<u8>)> {
    shows(club, sign, two, short).map_or(Vec::new(), |s| layers(&s, n))
}
fn layers(s: &Shown, n: usize) -> Vec<(Rgb, Vec<u8>)> {
    match s {
        Shown::First(c) => logos::flat_of(logos::came_with(*c), n),
        Shown::Crest(l) => logos::flat_of(l, n),
        Shown::Picture(p) => p.flat(n),
        Shown::Drawn(d) => d.flat(n),
    }
}

/// Which sign a club shows now.
pub fn sign(club: usize) -> Sign {
    NOW.read().unwrap_or_else(|e| e.into_inner()).as_ref().and_then(|n| Some(n.was.get(club)?.0.sign.clone())).unwrap_or_default()
}

/// A picture in [`folder`] over all of a square, without the air round it.
pub fn covers(c: &mut Canvas, name: &str, at: Vec2, size: f32) {
    // (What is drawn of one leaves a twentieth free on every side.)
    let (at, size) = (at - size * 0.05 / 0.90, size / 0.90);
    let Some(file) = folder().map(|d| d.join(name)) else { return };
    if name.ends_with(".svg") {
        if let Some(d) = std::fs::read_to_string(file).ok().and_then(|t| Drawn::reads(&t)) {
            d.paints(c, at, size);
        }
    } else if let Some(p) = Picture::read(&file) {
        p.paints(c, at, size);
    }
}

/// Goes up by one whenever a sign or a name has changed.
pub fn turn() -> u64 {
    NOW.read().unwrap_or_else(|e| e.into_inner()).as_ref().map_or(0, |n| n.turn)
}

fn shown(club: usize) -> Option<Arc<Shown>> {
    NOW.read().unwrap_or_else(|e| e.into_inner()).as_ref()?.signs.get(club)?.clone()
}

/// Draws the sign of a club that has one of its own. False: it has none.
pub fn draw(c: &mut Canvas, club: usize, at: Vec2, size: f32) -> bool {
    match shown(club).as_deref() {
        Some(Shown::First(k)) => logos::paints(c, logos::came_with(*k), at, size),
        Some(Shown::Crest(l)) => logos::paints(c, l, at, size),
        Some(Shown::Picture(p)) => p.paints(c, at, size),
        Some(Shown::Drawn(d)) => d.paints(c, at, size),
        None => return false,
    }
    true
}
pub fn flat(club: usize, n: usize) -> Option<Vec<(Rgb, Vec<u8>)>> {
    Some(layers(&*shown(club)?, n))
}
/// Whether a club shows a picture of one's own.
pub fn pictured(club: usize) -> bool {
    matches!(shown(club).as_deref(), Some(Shown::Picture(_) | Shown::Drawn(_)))
}

/// Where a robot finds the sign and the letters of a club that has its own: the image, and which of its cells.
pub fn cells(club: usize) -> Option<(String, usize, usize)> {
    // (Drawn when somebody first needs them: it takes a moment.)
    if NOW.read().unwrap_or_else(|e| e.into_inner()).as_ref().is_some_and(|n| n.own.get(club) == Some(&true) && n.sheets == [None, None]) {
        static ONE: std::sync::Mutex<()> = std::sync::Mutex::new(());
        let _one = ONE.lock().unwrap_or_else(|e| e.into_inner());
        sheets();
    }
    let now = NOW.read().unwrap_or_else(|e| e.into_inner());
    let n = now.as_ref().filter(|n| n.own.get(club).is_some_and(|o| *o))?;
    Some((n.sheets[club / 16 % 2].clone()?, 10 + club % 16 * 2, 11 + club % 16 * 2))
}

/// Where the figures come from, once the folder of the scenes is known ([`crate::unit::reads`]).
static FIGURES: RwLock<Option<PathBuf>> = RwLock::new(None);
pub fn figures(file: PathBuf) {
    if FIGURES.read().is_ok_and(|f| f.as_ref() == Some(&file)) {
        return;
    }
    if let Ok(mut f) = FIGURES.write() {
        *f = Some(file);
    }
}

/// Draws the images robots wear with the signs of those who have their own on them, and keeps them beside the leagues.
fn sheets() {
    let Some(first) = FIGURES.read().ok().and_then(|f| f.clone()) else { return };
    let (own, turn) = match NOW.read().unwrap_or_else(|e| e.into_inner()).as_ref() {
        Some(n) if n.own.contains(&true) && n.sheets == [None, None] => (n.own.clone(), n.turn),
        _ => return,
    };
    let (Some(dir), Ok((w, _, px))) = (League::folder(), russet_render::read_png(&first)) else { return };
    let _ = std::fs::create_dir_all(&dir);
    let mut out = [None, None];
    for (k, out) in out.iter_mut().enumerate() {
        let clubs: Vec<usize> = (16 * k..16 * k + 16).filter(|c| own.get(*c).is_some_and(|o| *o)).collect();
        if clubs.is_empty() {
            continue;
        }
        let made = logos::sheet_of(&px, w as usize, clubs.iter().map(|c| (*c, 10 + c % 16 * 2, 11 + c % 16 * 2)));
        // (Another name for each: what has been read once isn't read again.)
        let hash = made.iter().fold(0xcbf2_9ce4_8422_2325u64, |h, b| (h ^ *b as u64).wrapping_mul(0x100_0000_01b3));
        let file = dir.join(format!("signs-{k}-{hash:016x}.png"));
        if !file.is_file() {
            for old in std::fs::read_dir(&dir).into_iter().flatten().flatten().filter(|f| f.file_name().to_string_lossy().starts_with(&format!("signs-{k}-"))) {
                let _ = std::fs::remove_file(old.path());
            }
            if russet_render::write_png(&file, w, w, &made).is_err() {
                continue;
            }
        }
        // (The scene's folder is no part of it.)
        *out = std::path::absolute(&file).ok().map(|f| f.to_string_lossy().replace('\\', "/"));
    }
    if let Some(n) = NOW.write().unwrap_or_else(|e| e.into_inner()).as_mut().filter(|n| n.turn == turn) {
        n.sheets = out;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// (What clubs look like is the same for all: one of these at a time.)
    static ALONE: std::sync::Mutex<()> = std::sync::Mutex::new(());
    fn alone() -> std::sync::MutexGuard<'static, ()> {
        ALONE.lock().unwrap_or_else(|e| e.into_inner())
    }

    /// A picture in layers is the picture, whatever is on it.
    #[test]
    fn a_picture_in_layers_looks_the_same() {
        let n = 200;
        let px: Vec<u8> = (0..n * n).flat_map(|i| {
            let (x, y) = ((i % n) as f32 / n as f32 - 0.5, (i / n) as f32 / n as f32 - 0.5);
            let r = (x * x + y * y).sqrt();
            // (A ball in three colours that run into each other, with a white middle and a dark rim.)
            let c = if r < 0.12 { [250.0, 250.0, 250.0] } else if r > 0.40 { [20.0, 20.0, 40.0] } else { [255.0 * (x + 0.5), 120.0, 255.0 * (0.5 - x)] };
            [c[0] as u8, c[1] as u8, c[2] as u8, if r < 0.45 { 255 } else { 0 }]
        }).collect();
        let p = Picture::of(n, n, &px);
        let mut c = Canvas::new(120, 120);
        p.paints(&mut c, Vec2::ZERO, 120.0);
        let whole = c.rgba();
        let mut d = Canvas::new(120, 120);
        let layers = p.flat(120);
        assert!((3..=12).contains(&layers.len()));
        for (hue, a) in layers {
            for (i, a) in a.iter().enumerate() {
                d.over(i % 120, i / 120, [hue[0] as f32 / 255.0, hue[1] as f32 / 255.0, hue[2] as f32 / 255.0, *a as f32 / 255.0]);
            }
        }
        let off: Vec<i32> = whole.as_chunks::<4>().0.iter().zip(d.rgba().as_chunks::<4>().0).filter(|x| x.0[3] > 250).map(|(a, b)| (0..4).map(|k| (a[k] as i32 - b[k] as i32).abs()).max().unwrap_or(0)).collect();
        assert!(off.len() > 6000 && off.iter().filter(|x| **x > 30).count() < off.len() / 50, "{} of {}", off.iter().filter(|x| **x > 30).count(), off.len());
    }

    /// A club with a sign of its own has it on its units, too: in an image of its own, until it is as it was.
    #[test]
    fn a_sign_goes_on_the_units() {
        let _alone = alone();
        let scenes = Path::new(env!("CARGO_MANIFEST_DIR")).join("scenes");
        crate::unit::reads(&scenes);
        let mut l = League::found(8);
        wears(&l);
        assert!(cells(5).is_none() && flat(5, 40).is_none());
        let first = crate::forge::signs(5);
        let was = logos::flat(5, 60);
        l.clubs[5].brand = Brand { short: "QQ".into(), sign: Sign::Crest(9), ..Default::default() };
        let t = turn();
        wears(&l);
        assert!(turn() == t + 1 && CLUBS[5].short == "QQ" && CLUBS[4].short == stage::first(4).short);
        wears(&l);
        assert_eq!(turn(), t + 1);
        let (file, sign, letters) = crate::forge::signs(5);
        assert!(file != first.0 && Path::new(&file).is_file() && (sign, letters) == (20, 21) && cells(4).is_none());
        let (w, _, px) = russet_render::read_png(Path::new(&file)).unwrap();
        let some = |cell: usize| { let c = w as usize / 8; (0..c * c).filter(|i| px[((cell / 8 * c + i / c) * w as usize + cell % 8 * c + i % c) * 4 + 3] > 200).count() * 10 / (c * c) };
        assert!(some(sign) > 2 && some(letters) > 0, "{} {}", some(sign), some(letters));
        assert!(logos::flat(5, 60) != was);
        nobody();
        assert!(cells(5).is_none() && CLUBS[5].short == stage::first(5).short && logos::flat(5, 60) == was);
        let _ = std::fs::remove_file(&file);
    }

    /// A club that changes its colours has other rooms, stands and people's clothes from then on, and its old ones once it is
    /// as it was; colours for its pages alone change only what looks like those.
    #[test]
    fn its_colors_go_everywhere() {
        let _alone = alone();
        let mut l = League::found(8);
        wears(&l);
        let c = &CLUBS[3];
        let was = [c.color, c.second, c.dark];
        assert_eq!((dress(3), rooms(3)), (was, was));
        let mut kit = l.wears(3, 0);
        (kit.paint.base, kit.paint.second) = ([222, 178, 40], [30, 26, 20]);
        l.sews(3, 0, kit);
        wears(&l);
        let gold = dress(3);
        assert!(gold[..2] == [[222, 178, 40], [30, 26, 20]] && rooms(3) == gold && gold[2] != was[2] && dress(4) == [CLUBS[4].color, CLUBS[4].second, CLUBS[4].dark]);
        assert_eq!(crate::decor::garage(Some(3), &kit.paint, crate::forge::Spec::whole(0, 0)).0.color, gold[0]);
        l.clubs[3].brand.ui = Some([[200, 30, 60], [240, 240, 240]]);
        wears(&l);
        assert!(dress(3) == gold && rooms(3)[..2] == [[200, 30, 60], [240, 240, 240]]);
        nobody();
        assert_eq!((dress(3), rooms(3)), (was, was));
    }

    /// A league of thirty two whose clubs all have signs of their own, one of them traced from a picture: their images are
    /// there soon, also for many who ask at once from hands that help each other out.
    #[test]
    fn signs_are_there_soon() {
        let _alone = alone();
        let scenes = Path::new(env!("CARGO_MANIFEST_DIR")).join("scenes");
        crate::unit::reads(&scenes);
        let mut l = League::with(8, crate::league::shape::shaped(2), false);
        // (One with a great many corners.)
        let n = 300usize;
        let px: Vec<u8> = (0..n * n).flat_map(|i| {
            let (u, v) = ((i % n) as f32 / n as f32 - 0.5, (i / n) as f32 / n as f32 - 0.5);
            let k = (9.0 * v.atan2(u) + 40.0 * u.hypot(v)).sin() + (60.0 * u).sin() * (70.0 * v).cos();
            [(128.0 + 60.0 * k) as u8, (120.0 + 60.0 * (25.0 * v + k).sin()) as u8, (140.0 + 90.0 * (17.0 * u - k).cos()) as u8, if u.hypot(v) < 0.46 { 255 } else { 0 }]
        }).collect();
        let dir = folder().unwrap();
        std::fs::create_dir_all(&dir).unwrap();
        let name = format!("busy-{}.svg", std::process::id());
        std::fs::write(dir.join(&name), crate::trace::traces(n, &px, 16).svg()).unwrap();
        for (k, c) in l.clubs.iter_mut().enumerate() {
            c.brand = Brand { short: format!("Q{k}"), sign: if k % 8 == 0 { Sign::Picture(name.clone()) } else { Sign::Crest(k as u16 * 37 % SHAPES) }, ..Default::default() };
        }
        wears(&l);
        let _ = std::fs::remove_file(dir.join(&name));
        let pool = rayon::ThreadPoolBuilder::new().num_threads(3).build().unwrap();
        let t = std::time::Instant::now();
        let (to, from) = std::sync::mpsc::channel();
        for k in 0..6 {
            let to = to.clone();
            pool.spawn(move || {
                use rayon::prelude::*;
                let n = (0..8usize).into_par_iter().map(|_| cells(k).is_some() as usize).sum::<usize>();
                let _ = to.send(n);
            });
        }
        for _ in 0..6 {
            assert_eq!(from.recv_timeout(std::time::Duration::from_secs(60)).expect("they wait for each other"), 8);
        }
        println!("{} clubs: all there after {:?}", l.clubs.len(), t.elapsed());
        let t = std::time::Instant::now();
        assert!(cells(5).is_some());
        println!("and again after {:?}", t.elapsed());
        nobody();
    }

    #[test]
    fn only_what_can_be_a_logo_is_taken() {
        let dir = std::env::temp_dir().join(format!("margins-logo-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let made = |name: &str, w: u32, h: u32, clear: bool| {
            let px: Vec<u8> = (0..w * h).flat_map(|i| [200, 30, 60, if clear && (i % w) < w / 3 { 0 } else { 255 }]).collect();
            russet_render::write_png(&dir.join(name), w, h, &px).unwrap();
            dir.join(name)
        };
        // (What isn't square stands in the middle of a square.)
        let (n, wide) = dots(&made("wide.png", 400, 300, true)).unwrap();
        assert!(n < 320 && wide[(n / 2 * n + n / 2) * 4 + 3] == 255 && wide[(2 * n + n / 2) * 4 + 3] == 0, "{n}");
        assert!(imports(&made("tiny.png", 60, 60, true)).unwrap_err().contains("TOO SMALL"));
        assert!(imports(&made("solid.png", 300, 300, false)).unwrap_err().contains("THE PICTURE IS EMPTY"));
        assert!(imports(&dir.join("not there.png")).is_err() && imports(Path::new("a.bmp")).unwrap_err().contains("ONLY PNG"));
        // A plain background goes, and what is of its colour inside the sign stays.
        let on: Vec<u8> = (0..300 * 300).flat_map(|i| { let r = (((i % 300) as f32 - 150.0).powi(2) + ((i / 300) as f32 - 150.0).powi(2)).sqrt(); if r > 100.0 || r < 30.0 { [250, 251, 250, 255] } else { [30, 60, 160, 255] } }).collect();
        let free = uncovered(300, 300, on);
        let a = |x: usize, y: usize| free[(y * 300 + x) * 4 + 3];
        assert!(a(5, 5) == 0 && a(150, 150) == 255 && a(150, 80) == 255 && a(150, 20) == 0);
        let small = shrunk(300, &russet_render::read_png(&made("fine.png", 300, 300, true)).unwrap().2);
        assert!(small.len() == DOTS * DOTS * 4 && small[3] == 0 && small[DOTS * 4 - 4..DOTS * 4] == [200, 30, 60, 255]);
        std::fs::remove_dir_all(&dir).unwrap();
    }
}
