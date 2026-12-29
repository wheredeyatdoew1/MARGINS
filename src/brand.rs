//! What a club is called and what it shows once somebody has changed that: another name, other letters, the crest that is
//! drawn for it, or a picture of one's own. The league keeps what was chosen ([`Brand`]); whatever is drawn asks here.

use crate::canvas::Canvas;
use crate::forge::Rgb;
use crate::league::{Kit, League};
use crate::logos::{self, Logo};
use crate::stage::{self, CLUBS};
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
    Crest(u8),
    /// A picture in [`folder`].
    Picture(String),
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

/// How many shields there are, by how they are divided.
pub const SHAPES: u8 = 42;
/// How long a name may be: the town, the club, the letters.
pub const LONG: [usize; 3] = [16, 14, 4];
/// A picture is kept so large (dots each way), and has to be this large at least.
const DOTS: usize = 540;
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
        .filter(|f| f.path().extension().is_some_and(|e| e.eq_ignore_ascii_case("png")))
        .map(|f| f.file_name().to_string_lossy().into_owned())
        .collect();
    all.sort_by_key(|n| n.to_lowercase());
    all
}

/// A picture from anywhere becomes one of them: what it is called there.
pub fn imports(from: &Path) -> Result<String, String> {
    if !from.extension().is_some_and(|e| e.eq_ignore_ascii_case("png")) {
        return Err("ONLY PNG PICTURES CAN BE A LOGO".into());
    }
    let (w, h, px) = russet_render::read_png(from).map_err(|_| "THAT PICTURE CAN'T BE READ".to_string())?;
    if w != h {
        return Err(format!("IT HAS TO BE SQUARE, LIKE 1080 BY 1080: THIS IS {w} BY {h}"));
    }
    if w < LEAST {
        return Err(format!("TOO SMALL: {w} BY {h}. 1080 BY 1080 IS BEST"));
    }
    let clear = px.as_chunks::<4>().0.iter().filter(|p| p[3] < 128).count();
    if clear < px.len() / 4 / 50 {
        return Err("IT HAS NO TRANSPARENT BACKGROUND: IT WOULD BE A PLAIN SQUARE".into());
    }
    if clear + 200 > px.len() / 4 {
        return Err("THERE IS NOTHING ON IT".into());
    }
    let dir = folder().ok_or("NO FOLDER TO KEEP IT IN")?;
    std::fs::create_dir_all(&dir).map_err(|e| e.to_string())?;
    let stem: String = from.file_stem().map(|s| s.to_string_lossy().into_owned()).unwrap_or_default().chars().map(|c| if c.is_ascii_alphanumeric() || c == '-' { c.to_ascii_lowercase() } else { '-' }).take(28).collect();
    let stem = stem.trim_matches('-');
    let stem = if stem.is_empty() { "logo" } else { stem };
    let small = shrunk(w as usize, &px);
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
    Err("TOO MANY OF THAT NAME".into())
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

/// Which two colours a club has on pages and boards.
pub fn hues(club: usize) -> [Rgb; 2] {
    let c = club % CLUBS.len();
    let get = |k: usize, or: Rgb| match HUES[(c * 2 + k) % 64].load(Relaxed) {
        0 => or,
        x => [(x >> 16) as u8, (x >> 8) as u8, x as u8],
    };
    [get(0, CLUBS[c].color), get(1, CLUBS[c].second)]
}
fn dyes(all: impl Iterator<Item = Option<[Rgb; 2]>>) {
    let mut all = all.fuse();
    for h in HUES.as_chunks::<2>().0 {
        let two = all.next().flatten();
        (0..2).for_each(|k| h[k].store(two.map_or(0, |t| 1 << 24 | (t[k][0] as u32) << 16 | (t[k][1] as u32) << 8 | t[k][2] as u32), Relaxed));
    }
}

/// From now on the clubs are called and look as they do in this league.
pub fn wears(l: &League) {
    dyes((0..CLUBS.len()).map(|c| l.clubs.get(c).and_then(|k| k.brand.ui.or_else(|| {
        let (now, first) = (l.kit(Some(c as u8)).paint, Kit::first(c as u8).paint);
        ([now.base, now.second] != [first.base, first.second]).then_some([now.base, now.second])
    }))));
    puts((0..CLUBS.len()).map(|c| match l.clubs.get(c) {
        Some(k) => {
            // (What is drawn from its colours changes with them.)
            let (kit, first) = (l.kit(Some(c as u8)).paint, Kit::first(c as u8).paint);
            let two = [kit.base, kit.second];
            let drawn = match k.brand.sign {
                Sign::Crest(_) => true,
                Sign::First => c >= stage::FILED as usize && two != [first.base, first.second],
                Sign::Picture(_) => false,
            };
            (k.brand.clone(), drawn.then_some(two))
        }
        None => Default::default(),
    }).collect());
}
/// Everybody is who they always were.
pub fn nobody() {
    dyes(std::iter::empty());
    puts(vec![Default::default(); CLUBS.len()]);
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

/// A sign as it would look on a club in these two colours. None: there is no such picture (any longer).
fn shows(club: usize, sign: &Sign, two: [Rgb; 2], short: &str) -> Option<Shown> {
    let (light, dark) = logos::edges(club);
    let k = match sign {
        Sign::Picture(f) => return Picture::read(&folder()?.join(f)).map(Shown::Picture),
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
        None => return false,
    }
    true
}
pub fn flat(club: usize, n: usize) -> Option<Vec<(Rgb, Vec<u8>)>> {
    Some(layers(&*shown(club)?, n))
}
/// Whether a club shows a picture of one's own.
pub fn pictured(club: usize) -> bool {
    matches!(shown(club).as_deref(), Some(Shown::Picture(_)))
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

    #[test]
    fn only_what_can_be_a_logo_is_taken() {
        let dir = std::env::temp_dir().join(format!("margins-logo-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let made = |name: &str, w: u32, h: u32, clear: bool| {
            let px: Vec<u8> = (0..w * h).flat_map(|i| [200, 30, 60, if clear && (i % w) < w / 3 { 0 } else { 255 }]).collect();
            russet_render::write_png(&dir.join(name), w, h, &px).unwrap();
            dir.join(name)
        };
        assert!(imports(&made("wide.png", 400, 300, true)).unwrap_err().contains("SQUARE, LIKE 1080"));
        assert!(imports(&made("tiny.png", 60, 60, true)).unwrap_err().contains("TOO SMALL"));
        assert!(imports(&made("solid.png", 300, 300, false)).unwrap_err().contains("NO TRANSPARENT"));
        assert!(imports(&dir.join("not there.png")).is_err() && imports(Path::new("a.jpg")).unwrap_err().contains("ONLY PNG"));
        let small = shrunk(300, &russet_render::read_png(&made("fine.png", 300, 300, true)).unwrap().2);
        assert!(small.len() == DOTS * DOTS * 4 && small[3] == 0 && small[DOTS * 4 - 4..DOTS * 4] == [200, 30, 60, 255]);
        std::fs::remove_dir_all(&dir).unwrap();
    }
}
