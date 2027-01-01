//! The language of the interface, after the RUSSET hub's: near-black plates, pale text, white for whatever is lit, and one
//! red. Colour is the clubs' own: nothing that is nobody's has any;
//! a tall face for what counts, a wide one for names, a typewriter for the rest. Everything on it is a box with straight
//! edges on whole pixels, so everything can be cut: things slam in as blocks, their content comes out of rows of
//! dashes, and they go the same way.

use ab_glyph::{Font, FontRef, PxScale, ScaleFont};
use margins::brand::Sign;
use russet_render::{Renderer, UiShape};
use std::cell::RefCell;
use std::collections::HashMap;

pub type C = [u8; 3];
/// Chosen, on, the one that counts: nothing else is as bright.
pub const LIT: C = [255, 255, 255];
pub const INK: C = [9, 9, 11];
pub const PANEL: C = [18, 18, 21];
pub const ROW: C = [36, 36, 40];
pub const LINE: C = [70, 70, 76];
pub const DIM: C = [146, 146, 153];
pub const BONE: C = [218, 218, 223];
/// What a plate in [`BONE`] is drawn in, so that a lit one beside it stands out ([`plain`]).
pub const PALE: C = [194, 194, 201];
pub const RED: C = [255, 76, 60];
/// How much of a plate covers what is behind it.
pub const PLATE: f32 = 0.985;

pub type Out = Vec<UiShape>;

pub fn see(c: C, a: f32) -> [u8; 4] {
    [c[0], c[1], c[2], (a.clamp(0.0, 1.0) * 255.0) as u8]
}

pub fn mix(a: C, b: C, u: f32) -> C {
    std::array::from_fn(|i| (a[i] as f32 + (b[i] as f32 - a[i] as f32) * u.clamp(0.0, 1.0)) as u8)
}

/// Black or bone, whichever is read on this colour.
pub fn on(c: C) -> C {
    if c[0] as f32 * 0.30 + c[1] as f32 * 0.59 + c[2] as f32 * 0.11 > 118.0 { INK } else { BONE }
}

/// The last thing that happens to whatever is drawn: light plates are a step darker than light letters.
pub fn plain(out: &mut Out) {
    for s in out.iter_mut().filter(|s| s.letter[2] == 0 && s.rgba[..3] == BONE) {
        s.rgba[..3].copy_from_slice(&PALE);
    }
}

/// The same pages in two other colours: whatever shines on them, and the light plates. (As bright as it has to be to be read.)
pub fn dyed(out: &mut Out, two: [C; 2]) {
    let [a, b] = two.map(|c| {
        let light = |c: C| c[0] as f32 * 0.30 + c[1] as f32 * 0.59 + c[2] as f32 * 0.11;
        (0..20).map(|i| mix(c, [255; 3], i as f32 * 0.05)).find(|c| light(*c) > 124.0).unwrap_or([255; 3])
    });
    for s in out {
        let c = &mut s.rgba;
        if c[..3] == LIT {
            c[..3].copy_from_slice(&a);
        } else if c[..3] == BONE && s.letter[2] == 0 {
            c[..3].copy_from_slice(&b);
        }
    }
}

/// A number between 0 and 1 that belongs to these two.
pub fn chance(a: u32, b: u32) -> f32 {
    let mut x = a.wrapping_mul(0x9E37_79B1) ^ b.wrapping_mul(0x85EB_CA6B) ^ 0x5bd1_e995;
    x = (x ^ x >> 15).wrapping_mul(0x2C1B_3C6D);
    x = (x ^ x >> 12).wrapping_mul(0x297A_2D39);
    (x ^ x >> 15) as f32 / u32::MAX as f32
}

// ---- letters ------------------------------------------------------------------------------------------------------

#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum Face {
    /// Tall and narrow: titles, numbers that count.
    Big,
    /// The same, only its outline.
    Hollow,
    /// Wide: names, headings.
    Wide,
    Mono,
    Bold,
}

/// A face, how high its capitals are and how far apart its letters (pixels).
#[derive(Clone, Copy, Debug)]
pub struct Type {
    pub face: Face,
    pub high: f32,
    pub track: f32,
}

impl Face {
    pub fn at(self, high: f32) -> Type {
        let high = high.round().max(8.0);
        let track = match self {
            Face::Big | Face::Hollow => 0.03,
            Face::Wide => 0.10,
            Face::Mono | Face::Bold => 0.07,
        };
        Type { face: self, high, track: high * track }
    }
}

/// A letter in the sheet: its cut, and where that goes from the pen on the line.
#[derive(Clone, Copy)]
struct Letter {
    cut: [u16; 4],
    off: [f32; 2],
    step: f32,
}

/// So wide is the sheet, and so high it may get.
const WIDE: usize = 2048;
const HIGH: usize = 8192;

struct Sheet {
    fonts: [(FontRef<'static>, f32); 4],
    dots: Vec<u8>,
    /// Where the next letter goes, and how high this row is.
    at: [usize; 2],
    row: usize,
    letters: HashMap<(Face, char, u32), Letter>,
    /// The clubs' logos by size: a cut for each of their colours.
    logos: HashMap<(usize, u32), Vec<(C, Letter)>>,
    /// Which signs those are ([`margins::brand::turn`]).
    turn: u64,
    /// The renderer hasn't seen it as it is now.
    fresh: bool,
}

thread_local!(static TEXTS: RefCell<Option<Vec<(String, [f32; 4], f32)>>> = const { RefCell::new(None) });
/// From now on what is written where is kept, for a look at whether anything lies over something else.
pub fn listens(on: bool) {
    TEXTS.with_borrow_mut(|t| *t = on.then(Vec::new));
}
/// How much has been written since [`listens`], and everything after the first `n` of it further right.
pub fn written() -> usize {
    TEXTS.with_borrow(|t| t.as_ref().map_or(0, |t| t.len()))
}
pub fn shifted(n: usize, by: f32) {
    TEXTS.with_borrow_mut(|t| if let Some(t) = t { t.iter_mut().skip(n).for_each(|t| t.1[0] += by) });
}
/// What didn't fit: the end of it was left out, or it got smaller than it was meant to be.
pub fn tight(what: &str, text: &str, by: f32) {
    TEXTS.with_borrow_mut(|t| if let Some(t) = t { t.push((format!("{what}: {text}"), [0.0; 4], by)) });
}
/// What is wrong with the page that was drawn since [`listens`].
pub fn clashes(size: (f32, f32)) -> Vec<String> {
    let t = TEXTS.with_borrow_mut(|t| t.take()).unwrap_or_default();
    let mut out: Vec<String> = t.iter().filter(|t| t.1[3] == 0.0).map(|t| t.0.clone()).collect();
    let all: Vec<_> = t.iter().filter(|t| t.1[3] > 0.0 && t.0.trim().len() > 1).collect();
    for (i, (a, r, _)) in all.iter().enumerate() {
        if r[0] < -1.0 || r[0] + r[2] > size.0 + 1.0 || r[1] < -1.0 || r[1] + r[3] > size.1 + 1.0 {
            out.push(format!("OUTSIDE: {a}"));
        }
        for (b, q, _) in &all[i + 1..] {
            let (w, h) = ((r[0] + r[2]).min(q[0] + q[2]) - r[0].max(q[0]), (r[1] + r[3]).min(q[1] + q[3]) - r[1].max(q[1]));
            if w > 1.5 && h > 1.5 && a != b {
                out.push(format!("OVER: {a} / {b}"));
            }
        }
    }
    out.sort();
    out.dedup();
    out
}

thread_local!(static SHEET: RefCell<Sheet> = RefCell::new(Sheet::new()));

impl Sheet {
    fn new() -> Sheet {
        let font = |b: &'static [u8]| {
            let f = FontRef::try_from_slice(b).expect("a typeface of its own");
            // (How high a capital is, for each pixel of the size it is asked for in.)
            let cap = f.outline_glyph(f.glyph_id('H').with_scale(PxScale::from(1000.0))).map_or(0.7, |g| g.px_bounds().height() / 1000.0);
            (f, cap)
        };
        let fonts = [font(include_bytes!("../fonts/Anton-Regular.ttf")), font(include_bytes!("../fonts/KronaOne-Regular.ttf")), font(include_bytes!("../fonts/IBMPlexMono-Medium.ttf")), font(include_bytes!("../fonts/IBMPlexMono-Bold.ttf"))];
        Sheet { fonts, dots: vec![0; WIDE * 256], at: [0, 0], row: 0, letters: HashMap::new(), logos: HashMap::new(), turn: 0, fresh: true }
    }

    fn get(&mut self, face: Face, c: char, high: f32) -> Letter {
        let key = (face, c, high as u32);
        if let Some(l) = self.letters.get(&key) {
            return *l;
        }
        let (font, cap) = &self.fonts[match face { Face::Big | Face::Hollow => 0, Face::Wide => 1, Face::Mono => 2, Face::Bold => 3 }];
        let scale = PxScale::from(high / cap);
        let id = font.glyph_id(c);
        let mut l = Letter { cut: [0; 4], off: [0.0; 2], step: font.as_scaled(scale).h_advance(id) };
        if let Some(g) = font.outline_glyph(id.with_scale(scale)) {
            let b = g.px_bounds();
            let (w, h) = (b.width() as usize, b.height() as usize);
            let mut dots = vec![0u8; w * h];
            g.draw(|x, y, v| {
                if let Some(d) = dots.get_mut(y as usize * w + x as usize) {
                    // (Inside it is never quite whole.)
                    *d = if v > 0.97 { 255 } else { (v.max(0.0) * 255.0) as u8 };
                }
            });
            if face == Face::Hollow {
                dots = rim(&dots, w, h, (high / 60.0).round().max(1.0) as i32);
            }
            if let Some(cut) = self.put(&dots, w, h) {
                l.cut = cut;
                l.off = [b.min.x, b.min.y];
            }
        }
        self.letters.insert(key, l);
        l
    }

    /// Finds room for a picture of `w` by `h` dots: where it is now.
    fn put(&mut self, dots: &[u8], w: usize, h: usize) -> Option<[u16; 4]> {
        if self.at[0] + w > WIDE {
            self.at = [0, self.at[1] + self.row];
            self.row = 0;
        }
        if self.at[1] + h > HIGH {
            // (Full, of sizes nobody asks for any longer: from the start.)
            self.letters.clear();
            self.logos.clear();
            (self.at, self.row) = ([0, 0], 0);
        }
        if w > WIDE || h > HIGH || w == 0 {
            return None;
        }
        let need = WIDE * (self.at[1] + h);
        if need > self.dots.len() {
            self.dots.resize(need.next_multiple_of(WIDE * 256), 0);
        }
        for (y, r) in dots.chunks(w).enumerate() {
            let i = (self.at[1] + y) * WIDE + self.at[0];
            self.dots[i..i + w].copy_from_slice(r);
        }
        let cut = [self.at[0], self.at[1], w, h].map(|x| x as u16);
        self.at[0] += w;
        self.row = self.row.max(h);
        self.fresh = true;
        Some(cut)
    }

    fn logo(&mut self, club: usize, n: u32) -> Vec<(C, Letter)> {
        self.turns();
        if let Some(l) = self.logos.get(&(club, n)) {
            return l.clone();
        }
        self.keeps(club, n, inked(club, n))
    }
    /// Somebody may have another sign than last time.
    fn turns(&mut self) {
        let now = margins::brand::turn();
        if std::mem::replace(&mut self.turn, now) != now {
            self.logos.clear();
        }
    }
    fn keeps(&mut self, club: usize, n: u32, all: Vec<Inked>) -> Vec<(C, Letter)> {
        let all: Vec<(C, Letter)> = all.into_iter().filter_map(|(c, dots, [x, y, w, h])| Some((c, Letter { cut: self.put(&dots, w, h)?, off: [x as f32, y as f32], step: n as f32 }))).collect();
        self.logos.insert((club, n), all.clone());
        all
    }
}

/// One color of a logo: which dots have it, and where they are (from the left, from above, how wide and high).
type Inked = (C, Vec<u8>, [usize; 4]);

/// A logo of `n` dots each way, color by color, without the empty edges of any.
fn inked(club: usize, n: u32) -> Vec<Inked> {
    cuts(margins::logos::flat(club, n as usize), n as usize)
}
fn cuts(all: Vec<(C, Vec<u8>)>, n: usize) -> Vec<Inked> {
    all.into_iter().filter_map(|(c, dots)| {
        let there = |r: &[u8]| r.iter().any(|d| *d > 0);
        let top = dots.chunks(n).position(there)?;
        let end = dots.chunks(n).rposition(there)? + 1;
        let across = |x: usize| (top..end).any(|y| dots[y * n + x] > 0);
        let (left, right) = ((0..n).find(|x| across(*x))?, (0..n).rfind(|x| across(*x))? + 1);
        Some((c, (top..end).flat_map(|y| dots[y * n + left..y * n + right].iter().copied()).collect(), [left, top, right - left, end - top]))
    }).collect()
}

/// Draws the logos of all these clubs in one size, all at the same time: for a page that is about to show them.
pub fn ahead(clubs: std::ops::Range<u8>, size: f32) {
    let list: Vec<(u8, f32)> = clubs.map(|c| (c, size)).collect();
    early(&list, 4);
}

/// Draws the logos a match will show, as large as it shows them on a screen of this size ([`crate::ui::scale`]: `k`):
/// while it is still being loaded, and not in the moment somebody has scored.
pub fn before_a_match(clubs: [u32; 2], high: f32, k: f32) {
    let sizes = [TD_LARGE * k, TD_SIGN * k, CALL_SIGN * k, STING_SIGN * high, 300.0 * k, 170.0 * k, 104.0 * k, 74.0 * k];
    early(&clubs.into_iter().flat_map(|c| sizes.map(|s| (c as u8, s))).collect::<Vec<_>>(), 1);
}
/// How large the signs are across a touchdown's card, on it, on the card of any other call, and where one picture turns
/// into the next (that one by how high the screen is).
pub const TD_LARGE: f32 = 518.0;
pub const TD_SIGN: f32 = 278.0;
pub const CALL_SIGN: f32 = 113.5;
pub const STING_SIGN: f32 = 0.46;

/// Those that aren't there yet, if there are `least` of them.
fn early(list: &[(u8, f32)], least: usize) {
    use rayon::prelude::*;
    SHEET.with_borrow_mut(|s| s.turns());
    let gone: Vec<(usize, u32)> = SHEET.with_borrow(|s| list.iter().map(|(c, size)| (*c as usize, (size.round() as u32).clamp(8, 512))).filter(|k| !s.logos.contains_key(k)).collect());
    if gone.len() < least {
        return;
    }
    let done: Vec<((usize, u32), Vec<Inked>)> = gone.into_par_iter().map(|(c, n)| ((c, n), inked(c, n))).collect();
    SHEET.with_borrow_mut(|s| done.into_iter().for_each(|((c, n), all)| drop(s.keeps(c, n, all))));
}

/// What is left of a letter without its inside.
fn rim(dots: &[u8], w: usize, h: usize, t: i32) -> Vec<u8> {
    let at = |x: i32, y: i32| if x < 0 || y < 0 || x >= w as i32 || y >= h as i32 { 0 } else { dots[y as usize * w + x as usize] };
    let across: Vec<u8> = (0..w * h).map(|i| { let (x, y) = ((i % w) as i32, (i / w) as i32); (-t..=t).map(|d| at(x + d, y)).min().unwrap_or(0) }).collect();
    let deep = |x: i32, y: i32| if y < 0 || y >= h as i32 { 0 } else { across[y as usize * w + x as usize] };
    (0..w * h).map(|i| { let (x, y) = ((i % w) as i32, (i / w) as i32); dots[i] - (-t..=t).map(|d| deep(x, y + d)).min().unwrap_or(0).min(dots[i]) }).collect()
}

/// Hands the renderer the letters, if there are any it hasn't got. `new`: it is another renderer.
pub fn hand_over(r: &mut Renderer, new: bool) {
    SHEET.with_borrow_mut(|s| {
        if std::mem::take(&mut s.fresh) || new {
            r.set_sheet(WIDE as u32, &s.dots);
        }
    });
    // (Blades this short are gone before the engine would leave them out.)
    if new {
        crate::settings::fit(r);
    }
    r.thrifty = std::env::var_os("MARGINS_ALL").is_none();
    // (MARGINS_SCALE: drawn small and made large, as SETTINGS does it for the window: speed, balanced, quality.)
    if let Some(u) = std::env::var("MARGINS_SCALE").ok().and_then(|s| russet_render::Upscale::parse(&s)) {
        r.set_upscale(u);
    }
}

pub fn wide(t: Type, text: &str) -> f32 {
    SHEET.with_borrow_mut(|s| text.chars().map(|c| s.get(t.face, c, t.high).step + t.track).sum::<f32>() - if text.is_empty() { 0.0 } else { t.track })
}

/// Writes `text` with the top of its capitals at `y`; how wide it is.
pub fn write(out: &mut Out, t: Type, text: &str, x: f32, y: f32, rgba: [u8; 4]) -> f32 {
    SHEET.with_borrow_mut(|s| {
        let (mut at, line) = (x, y.round() + t.high);
        for c in text.chars() {
            let l = s.get(t.face, c, t.high);
            if l.cut[2] > 0 {
                let (w, h) = (l.cut[2] as f32, l.cut[3] as f32);
                out.push(UiShape { letter: l.cut, ..UiShape::panel(at.round() + l.off[0], line + l.off[1], w, h, 0.0, rgba) });
            }
            at += l.step + t.track;
        }
        let long = (at - x - t.track).max(0.0);
        if rgba[3] > 60 {
            TEXTS.with_borrow_mut(|k| if let Some(k) = k { k.push((text.into(), [x, y, long, t.high], 1.0)) });
        }
        long
    })
}

/// A club's logo, its middle at (x, y).
pub fn logo(out: &mut Out, club: u8, x: f32, y: f32, size: f32, show: f32) {
    let n = (size.round() as u32).clamp(8, 512);
    for (c, l) in SHEET.with_borrow_mut(|s| s.logo(club as usize, n)) {
        out.push(UiShape { letter: l.cut, ..UiShape::panel((x - n as f32 * 0.5).round() + l.off[0], (y - n as f32 * 0.5).round() + l.off[1], l.cut[2] as f32, l.cut[3] as f32, 0.0, see(c, show)) });
    }
}

/// The same on the right hand side of something: one that looks somewhere looks the other way there. (Letters don't.)
pub fn logo_to_left(out: &mut Out, club: u8, x: f32, y: f32, size: f32, show: f32) {
    if margins::brand::shield(club as usize) || margins::brand::pictured(club as usize) {
        return logo(out, club, x, y, size, show);
    }
    let n = (size.round() as u32).clamp(8, 512);
    let all = SHEET.with_borrow_mut(|s| {
        s.turns();
        let key = club as usize | 1 << 41;
        s.logos.get(&(key, n)).cloned().unwrap_or_else(|| {
            let turned = inked(club as usize, n).into_iter().map(|(c, dots, [x, y, w, h])| (c, dots.chunks(w).flat_map(|r| r.iter().rev().copied()).collect(), [n as usize - x - w, y, w, h])).collect();
            s.keeps(key, n, turned)
        })
    });
    for (c, l) in all {
        out.push(UiShape { letter: l.cut, ..UiShape::panel((x - n as f32 * 0.5).round() + l.off[0], (y - n as f32 * 0.5).round() + l.off[1], l.cut[2] as f32, l.cut[3] as f32, 0.0, see(c, show)) });
    }
}

/// The same for a sign that somebody could choose for a club, or has chosen in another league, with these letters on it.
#[allow(clippy::too_many_arguments)]
pub fn sign(out: &mut Out, sign: &Sign, club: u8, two: [C; 2], short: &str, x: f32, y: f32, size: f32) {
    let n = (size.round() as u32).clamp(8, 512);
    let key = known(sign, club, two, short);
    let all = SHEET.with_borrow_mut(|s| {
        s.turns();
        match s.logos.get(&(key, n)) {
            Some(l) => l.clone(),
            None => s.keeps(key, n, cuts(margins::brand::would(club as usize, sign, two, short, n as usize), n as usize)),
        }
    });
    for (c, l) in all {
        out.push(UiShape { letter: l.cut, ..UiShape::panel((x - n as f32 * 0.5).round() + l.off[0], (y - n as f32 * 0.5).round() + l.off[1], l.cut[2] as f32, l.cut[3] as f32, 0.0, see(c, 1.0)) });
    }
}
/// (Beyond the clubs' own numbers.)
fn known(sign: &Sign, club: u8, two: [C; 2], short: &str) -> usize {
    use std::hash::{Hash, Hasher};
    let mut h = std::hash::DefaultHasher::new();
    match sign {
        // (A picture is the same for everybody.)
        Sign::Picture(n) => n.hash(&mut h),
        s => (format!("{s:?}"), club, two, short).hash(&mut h),
    }
    h.finish() as usize | 1 << 40
}
/// Something flat that is drawn once in this size and stays ([`margins::logos::flat`] says in which form), its middle
/// there; `key`: what it is.
pub fn drawn(out: &mut Out, key: u64, x: f32, y: f32, size: f32, make: impl FnOnce(usize) -> Vec<(C, Vec<u8>)>) {
    for (c, at, l) in stays(key, x, y, size, make) {
        out.push(UiShape { letter: l, ..UiShape::panel(at[0], at[1], at[2], at[3], 0.0, see(not_ours(c), 1.0)) });
    }
}
/// The same in this colour, whatever it was drawn in.
pub fn drawn_in(out: &mut Out, key: u64, x: f32, y: f32, size: f32, c: C, make: impl FnOnce(usize) -> Vec<(C, Vec<u8>)>) {
    for (_, at, l) in stays(key, x, y, size, make) {
        out.push(UiShape { letter: l, ..UiShape::panel(at[0], at[1], at[2], at[3], 0.0, see(c, 1.0)) });
    }
}
fn stays(key: u64, x: f32, y: f32, size: f32, make: impl FnOnce(usize) -> Vec<(C, Vec<u8>)>) -> Vec<(C, [f32; 4], [u16; 4])> {
    // (On a very large screen it is drawn a little smaller than it is shown: the sheet has other things on it as well.)
    let n = (size.round() as u32).clamp(8, 900);
    let k = size.round() / n as f32;
    let key = key as usize | 1 << 41;
    let all = SHEET.with_borrow_mut(|s| match s.logos.get(&(key, n)) {
        Some(l) => l.clone(),
        None => s.keeps(key, n, cuts(make(n as usize), n as usize)),
    });
    all.into_iter().map(|(c, l)| (c, [(x - size * 0.5).round() + l.off[0] * k, (y - size * 0.5).round() + l.off[1] * k, l.cut[2] as f32 * k, l.cut[3] as f32 * k], l.cut)).collect()
}
/// A colour that is somebody's own and stays what it is on pages that are painted ([`dyed`]).
pub fn not_ours(c: C) -> C {
    if c == LIT || c == BONE { [c[0], c[1], c[2] - 1] } else { c }
}

/// Draws all of these at the same time, for a page that is about to show them.
pub fn signs_ahead(list: &[Sign], club: u8, two: [C; 2], short: &str, size: f32) {
    use rayon::prelude::*;
    let n = (size.round() as u32).clamp(8, 512);
    SHEET.with_borrow_mut(|s| s.turns());
    let gone: Vec<(usize, &Sign)> = SHEET.with_borrow(|s| list.iter().map(|x| (known(x, club, two, short), x)).filter(|x| !s.logos.contains_key(&(x.0, n))).collect());
    let done: Vec<(usize, Vec<Inked>)> = gone.into_par_iter().map(|(k, x)| (k, cuts(margins::brand::would(club as usize, x, two, short, n as usize), n as usize))).collect();
    SHEET.with_borrow_mut(|s| done.into_iter().for_each(|(k, all)| drop(s.keeps(k, n, all))));
}

/// `text` in lines no longer than `room`.
pub fn wrap(t: Type, text: &str, room: f32) -> Vec<String> {
    let mut out: Vec<String> = Vec::new();
    let (mut line, mut long) = (String::new(), 0.0);
    let gap = wide(t, "n n") - 2.0 * wide(t, "n");
    for word in text.split(' ') {
        let w = wide(t, word);
        if !line.is_empty() && long + gap + w > room {
            out.push(std::mem::take(&mut line));
            long = 0.0;
        }
        if !line.is_empty() {
            line.push(' ');
            long += gap;
        }
        line += word;
        long += w;
    }
    if !line.is_empty() {
        out.push(line);
    }
    out
}

/// The same with the middle of its capitals at `y`.
pub fn mid(out: &mut Out, t: Type, text: &str, x: f32, y: f32, rgba: [u8; 4]) -> f32 {
    write(out, t, text, x, y - t.high * 0.5, rgba)
}

/// The same with its own middle at `x`, or its end there.
pub fn center(out: &mut Out, t: Type, text: &str, x: f32, y: f32, rgba: [u8; 4]) {
    mid(out, t, text, x - wide(t, text) * 0.5, y, rgba);
}

pub fn right(out: &mut Out, t: Type, text: &str, x: f32, y: f32, rgba: [u8; 4]) -> f32 {
    let w = wide(t, text);
    mid(out, t, text, x - w, y, rgba);
    w
}

/// The face made smaller until `text` fits into `room`.
pub fn fit(t: Type, text: &str, room: f32) -> Type {
    let w = wide(t, text);
    if w <= room { t } else { t.face.at((t.high * room / w).floor()) }
}

/// `text` as it comes in: from the left letters fall into place, the next few are still something else.
pub fn decode(text: &str, since: f32) -> String {
    let there = (since * 90.0) as usize;
    let n = text.chars().count();
    if there >= n + 6 {
        return text.into();
    }
    let tick = (since * 30.0) as u32;
    const ANY: &[u8] = b"/#-+=01X[]<>_:%";
    text.chars().enumerate().map(|(i, c)| if i + 6 < there || c == ' ' { c } else if i < there { ANY[(chance(i as u32, tick) * 14.9) as usize] as char } else { ' ' }).collect()
}

// ---- shapes -------------------------------------------------------------------------------------------------------

/// A box on whole pixels.
pub fn rect(out: &mut Out, x: f32, y: f32, w: f32, h: f32, rgba: [u8; 4]) {
    let (x0, y0) = (x.round(), y.round());
    let (x1, y1) = ((x + w).round().max(x0 + 1.0), (y + h).round().max(y0 + 1.0));
    if w > 0.0 && h > 0.0 && rgba[3] > 0 {
        out.push(UiShape::panel(x0, y0, x1 - x0, y1 - y0, 0.0, rgba));
    }
}

/// How thick a fine line is.
pub fn fine(k: f32) -> f32 {
    (1.4 * k).round().max(1.0)
}

pub fn frame(out: &mut Out, x: f32, y: f32, w: f32, h: f32, t: f32, rgba: [u8; 4]) {
    let (x0, y0, t) = (x.round(), y.round(), t.round().max(1.0));
    let (w, h) = ((x + w).round() - x0, (y + h).round() - y0);
    rect(out, x0, y0, w, t, rgba);
    rect(out, x0, y0 + h - t, w, t, rgba);
    rect(out, x0, y0 + t, t, h - 2.0 * t, rgba);
    rect(out, x0 + w - t, y0 + t, t, h - 2.0 * t, rgba);
}

/// A dark plate with a fine line round it.
pub fn plate(out: &mut Out, x: f32, y: f32, w: f32, h: f32, k: f32, show: f32) {
    rect(out, x, y, w, h, see(PANEL, PLATE * show));
    frame(out, x, y, w, h, fine(k), see(LINE, 0.75 * show));
}

/// The mouse where it turns something: most of a ring with a point at both ends.
pub fn turner() -> Result<winit::window::CustomCursorSource, winit::window::BadImage> {
    const N: usize = 24;
    let mid = (N as f32 - 1.0) * 0.5;
    let mut px = vec![0u8; N * N * 4];
    let shade = |x: f32, y: f32, grow: f32| {
        let (dx, dy) = (x - mid, y - mid);
        let (r, a) = (dx.hypot(dy), dy.atan2(dx).to_degrees());
        // (Open at the lower left, the points at both ends of it.)
        let ring = (r - 7.0).abs() < 1.1 + grow && !(70.0..200.0).contains(&a.rem_euclid(360.0));
        let tip = |deg: f32, way: f32| {
            let t = deg.to_radians();
            let (cx, cy) = (mid + 7.0 * t.cos(), mid + 7.0 * t.sin());
            let (ux, uy) = (-t.sin() * way, t.cos() * way);
            let (px, py) = (x - cx, y - cy);
            let (on, off) = (px * ux + py * uy, (px * uy - py * ux).abs());
            on > -1.0 - grow && on < 4.4 + grow && off < (4.4 - on) * 0.85 + grow
        };
        ring || tip(66.0, 1.0) || tip(204.0, -1.0)
    };
    for y in 0..N {
        for x in 0..N {
            let (mut full, mut white) = (0u32, 0u32);
            for k in 0..16 {
                let (sx, sy) = (x as f32 - 0.375 + (k % 4) as f32 * 0.25, y as f32 - 0.375 + (k / 4) as f32 * 0.25);
                full += shade(sx, sy, 1.3) as u32;
                white += shade(sx, sy, 0.0) as u32;
            }
            let i = (y * N + x) * 4;
            let light = if full > 0 { (255 * white / full.max(1)) as u8 } else { 0 };
            px[i..i + 4].copy_from_slice(&[light, light, light, (full * 255 / 16) as u8]);
        }
    }
    winit::window::CustomCursor::from_rgba(px, N as u16, N as u16, N as u16 / 2, N as u16 / 2)
}

/// A cross to line things up by, its arms `r` long.
pub fn plus(out: &mut Out, x: f32, y: f32, r: f32, t: f32, rgba: [u8; 4]) {
    let (x, y, r, t) = (x.round(), y.round(), r.round(), t.round().max(1.0));
    let h = (t * 0.5).floor();
    rect(out, x - r, y - h, 2.0 * r + t, t, rgba);
    rect(out, x - h + r - r.floor(), y - r, t, r - h, rgba);
    rect(out, x - h + r - r.floor(), y - h + t, t, r, rgba);
}

/// Angles at the corners of a box, `l` long.
#[allow(clippy::too_many_arguments)]
pub fn corners(out: &mut Out, x: f32, y: f32, w: f32, h: f32, l: f32, t: f32, rgba: [u8; 4]) {
    let (x, y, w, h, l, t) = (x.round(), y.round(), w.round(), h.round(), l.round(), t.round().max(1.0));
    for (r, b) in [(false, false), (true, false), (false, true), (true, true)] {
        let (cx, cy) = (if r { x + w - l } else { x }, if b { y + h - t } else { y });
        rect(out, cx, cy, l, t, rgba);
        rect(out, if r { x + w - t } else { x }, if b { y + h - l } else { y + t }, t, l - t, rgba);
    }
}

/// An arrow head in steps, pointing right (1) or left (-1), its middle at (x, y), `s` high.
pub fn chevron(out: &mut Out, x: f32, y: f32, s: f32, way: f32, rgba: [u8; 4]) {
    let n = 4i32;
    let step = (s / (2 * n + 1) as f32).round().max(1.0);
    for i in -n..=n {
        let d = way * (n as f32 * 0.5 - i.abs() as f32) * step;
        rect(out, x + d - step, y + (i as f32 - 0.5) * step, 2.0 * step, step, rgba);
    }
}

/// `n` ticks across `w`, every fifth one full.
#[allow(clippy::too_many_arguments)]
pub fn ruler(out: &mut Out, x: f32, y: f32, w: f32, h: f32, n: usize, t: f32, rgba: [u8; 4]) {
    for i in 0..=n {
        let tall = if i % 5 == 0 { h } else { h * 0.45 };
        rect(out, x + (w - t) * i as f32 / n as f32, y + h - tall, t, tall, rgba);
    }
}

/// Bars and gaps that belong to `seed`.
pub fn barcode(out: &mut Out, x: f32, y: f32, w: f32, h: f32, seed: u32, rgba: [u8; 4]) {
    let unit = (w / 46.0).round().max(1.0);
    let (mut at, mut i) = (0.0, 0);
    while at < w {
        let bar = unit * (1.0 + (chance(seed, i) * 3.0).floor());
        rect(out, x + at, y, bar.min(w - at), h, rgba);
        at += bar + unit * (1.0 + (chance(seed, i + 1) * 2.0).floor());
        i += 2;
    }
}

/// A bar of `n` cells, so full.
#[allow(clippy::too_many_arguments)]
pub fn cells(out: &mut Out, x: f32, y: f32, w: f32, h: f32, n: usize, full: f32, c: C, show: f32) {
    let gap = (w / n as f32 * 0.24).round().max(1.0);
    let one = (w + gap) / n as f32;
    let lit = if full <= 0.0 { 0 } else { ((full * n as f32).ceil() as usize).clamp(1, n) };
    for i in 0..n {
        rect(out, x + i as f32 * one, y, one - gap, h, if i < lit { see(c, show) } else { see(BONE, 0.16 * show) });
    }
}

/// A key: a small frame with its name in it; how wide it is.
pub fn key(out: &mut Out, name: &str, x: f32, y: f32, high: f32, rgba: [u8; 4]) -> f32 {
    let t = Face::Bold.at(high * 0.42);
    let w = (wide(t, name) + high * 0.62).max(high).round();
    frame(out, x, y - high * 0.5, w, high, (high / 20.0).max(1.0), [rgba[0], rgba[1], rgba[2], (rgba[3] as f32 * 0.55) as u8]);
    center(out, t, name, x + w * 0.5, y, rgba);
    w
}

/// A key and what it does; how wide both are.
pub fn does(out: &mut Out, name: &str, what: &str, x: f32, y: f32, high: f32, show: f32) -> f32 {
    let t = Face::Mono.at(high * 0.40);
    let w = key(out, name, x, y, high, see(BONE, show));
    w + high * 0.36 + mid(out, t, what, x + w + high * 0.36, y, see(DIM, show))
}

pub fn does_wide(name: &str, what: &str, high: f32) -> f32 {
    (wide(Face::Bold.at(high * 0.42), name) + high * 0.62).max(high).round() + high * 0.36 + wide(Face::Mono.at(high * 0.40), what)
}

/// A strip of keys, its middle at `x`; how wide it is.
pub fn keys(out: &mut Out, list: &[(&str, &str)], x: f32, y: f32, high: f32, k: f32, show: f32) -> Vec<[f32; 4]> {
    let gap = high * 0.9;
    let total = list.iter().map(|l| does_wide(l.0, l.1, high) + gap).sum::<f32>() - gap;
    let (px, ph) = (x - total * 0.5 - high * 0.6, high * 1.7);
    plate(out, px, y - ph * 0.5, total + high * 1.2, ph, k, show);
    let mut at = x - total * 0.5;
    list.iter().map(|l| { let from = at; at += does(out, l.0, l.1, at, y, high, show) + gap; [from - gap * 0.4, y - ph * 0.5, at - from - gap * 0.2, ph] }).collect()
}

/// Broad bands that run across a ground of colour `c`, in steps, so that they can be cut like everything else.
pub fn slants(out: &mut Out, size: (f32, f32), c: C, much: f32, run: f32) {
    let (wide, n) = (size.0 / 6.0, 12);
    let high = size.1 / n as f32;
    for i in (0..12).step_by(2) {
        let x = (i as f32 * wide + run) % (size.0 + wide * 2.0) - wide * 1.6;
        for j in 0..n {
            let y = (j as f32 * high).floor();
            rect(out, x + (n - j) as f32 * size.1 * 0.45 / n as f32, y, wide * 0.46, ((j + 1) as f32 * high).floor() - y, see(mix(c, [255; 3], much), 1.0));
        }
    }
}

// ---- cutting ------------------------------------------------------------------------------------------------------

/// Turns what was drawn from `from` on so that it reads upwards: what was at (0, 0) lies at (x, y).
pub fn up(out: &mut Out, from: usize, x: f32, y: f32) {
    for s in &mut out[from..] {
        s.at = [x.round() + s.at[1], y.round() - s.at[0]];
        s.turn = [-s.turn[1], s.turn[0]];
    }
}

/// Its box on the screen, if it lies along it.
fn lies(s: &UiShape) -> Option<([f32; 4], bool)> {
    let on_side = s.turn[1].abs() < 0.01;
    let [w, h] = if on_side { [s.half[1], s.half[0]] } else { s.half };
    (on_side || s.turn[0].abs() < 0.01).then_some(([s.at[0] - w, s.at[1] - h, s.at[0] + w, s.at[1] + h], on_side))
}

/// Leaves of what was drawn from `from` on only what is in the box (from x, y to x, y).
pub fn clip(out: &mut Out, from: usize, b: [f32; 4]) {
    let b = b.map(f32::round);
    let mut to = from;
    for i in from..out.len() {
        let mut s = out[i];
        let Some((a, on_side)) = lies(&s) else {
            if (b[0]..b[2]).contains(&s.at[0]) && (b[1]..b[3]).contains(&s.at[1]) {
                out[to] = s;
                to += 1;
            }
            continue;
        };
        let c = [a[0].max(b[0]), a[1].max(b[1]), a[2].min(b[2]), a[3].min(b[3])];
        if c[0] >= c[2] || c[1] >= c[3] {
            continue;
        }
        if c != a {
            if s.letter[2] > 0 {
                let [x, y, w, h] = s.letter.map(f32::from);
                let across = |v: f32| (v - a[0]) / (a[2] - a[0]);
                let down = |v: f32| (v - a[1]) / (a[3] - a[1]);
                // (On its side its left end is at the bottom.)
                let (u, v) = if on_side { ([1.0 - down(c[3]), 1.0 - down(c[1])], [across(c[0]), across(c[2])]) } else { ([across(c[0]), across(c[2])], [down(c[1]), down(c[3])]) };
                s.letter = [x + (u[0] * w).round(), y + (v[0] * h).round(), ((u[1] - u[0]) * w).round().max(1.0), ((v[1] - v[0]) * h).round().max(1.0)].map(|q| q as u16);
            }
            s.at = [(c[0] + c[2]) * 0.5, (c[1] + c[3]) * 0.5];
            let half = [(c[2] - c[0]) * 0.5, (c[3] - c[1]) * 0.5];
            s.half = if on_side { [half[1], half[0]] } else { half };
        }
        out[to] = s;
        to += 1;
    }
    out.truncate(to);
}

/// Cuts what was drawn from `from` on into bands (from y, to y, how far to the side); what is in none is gone.
pub fn bands(out: &mut Out, from: usize, list: impl Iterator<Item = (f32, f32, f32)>) {
    let all = out.split_off(from);
    for (a, b, off) in list {
        let n = out.len();
        out.extend(all.iter().filter(|s| { let r = s.half[0].max(s.half[1]); s.at[1] + r > a && s.at[1] - r < b }));
        clip(out, n, [f32::MIN, a, f32::MAX, b]);
        out[n..].iter_mut().for_each(|s| s.at[0] += off.round());
    }
}

/// Some bands of it slip to the side, up to `much` pixels, others with every `tick`.
pub fn slips(out: &mut Out, from: usize, b: [f32; 4], much: f32, tick: u32) {
    if much < 0.7 {
        return;
    }
    let n = 7;
    let h = b[3] / n as f32;
    bands(out, from, (0..n).map(|i| {
        let c = chance(tick, i);
        // (Most of them stay.)
        let off = if c > 0.62 { (chance(i + 40, tick) - 0.5) * 2.0 * much } else { 0.0 };
        (if i == 0 { f32::MIN } else { b[1] + i as f32 * h }, if i + 1 == n { f32::MAX } else { b[1] + (i + 1) as f32 * h }, off)
    }));
}

/// What was drawn from `from` on, in the box (x, y, wide, high), comes out of rows of dashes: `u` from 0 to 1.
pub fn dashes(out: &mut Out, from: usize, b: [f32; 4], u: f32, high: f32, c: C) {
    if u >= 1.0 {
        return;
    }
    let u = u.max(0.0);
    let high = high.round().max(2.0);
    let n = (b[3] / high).ceil() as u32;
    let y = |i: u32| b[1] + i as f32 * high;
    bands(out, from, (0..n).filter(|i| chance(*i, 3) < u * 1.15 - 0.05).map(|i| (if i == 0 { f32::MIN } else { y(i) }, if i + 1 == n { f32::MAX } else { y(i + 1) }, (chance(i, 5) - 0.5) * 6.0 * high * (1.0 - u))));
    // (They get fewer, and thinner.)
    for i in 0..n {
        let mut x = 0.0;
        let mut j = 0;
        while x < b[2] {
            let long = high * (2.0 + 9.0 * chance(i, j + 11));
            let h = chance(i * 57 + j, 29);
            if h > u * 1.1 + 0.22 {
                let thin = if chance(j, i + 5) > 0.35 + u { high } else { (high * 0.34).max(1.0) };
                rect(out, b[0] + x, y(i), long.min(b[2] - x), thin.min(b[1] + b[3] - y(i)), see(c, 1.0));
            }
            x += long;
            j += 1;
        }
    }
}

/// How long something takes to come, and to go (s).
pub const COMES: f32 = 0.30;
pub const GOES: f32 = 0.16;

/// What was drawn from `from` on, in the box (x, y, wide, high), slams in as a block of colour and turns into what it
/// is: `since` it was to come (below 0: not yet), and how long it still stays.
#[allow(clippy::too_many_arguments)]
pub fn comes(out: &mut Out, from: usize, b: [f32; 4], since: f32, stays: f32, k: f32, c: C) {
    // (Not as bright as what it turns into: many come at once.)
    let c = if c == LIT { PALE } else { c };
    let block = |out: &mut Out, a: f32, z: f32| {
        out.truncate(from);
        rect(out, b[0] + a * b[2], b[1], (z - a) * b[2], b[3], see(c, 1.0));
    };
    let high = (b[3] / 14.0).clamp(4.0 * k, 11.0 * k);
    if since < 0.0 || stays <= 0.0 {
        out.truncate(from);
    } else if stays < 0.05 {
        block(out, 0.62, 1.0);
    } else if stays < GOES {
        dashes(out, from, b, (stays - 0.05) / (GOES - 0.05), high, c);
    } else if since < 0.10 {
        block(out, 0.0, [0.16, 0.62, 1.0][(since / 0.0334) as usize % 3]);
    } else if since < COMES {
        dashes(out, from, b, (since - 0.10) / (COMES - 0.10), high, c);
    }
}

/// How long it is since things changed.
#[derive(Default)]
pub struct Watch(Vec<(&'static str, u64, f32)>);

impl Watch {
    pub fn step(&mut self, dt: f32) {
        self.0.iter_mut().for_each(|w| w.2 += dt);
    }

    /// Seconds since `what` became `now` (99 if it was so from the first).
    pub fn since(&mut self, what: &'static str, now: u64) -> f32 {
        match self.0.iter_mut().find(|w| w.0 == what) {
            Some(w) => {
                if w.1 != now {
                    (w.1, w.2) = (now, 0.0);
                }
                w.2
            }
            None => {
                self.0.push((what, now, 99.0));
                99.0
            }
        }
    }
}

// ---- from one screen to the next ------------------------------------------------------------------------------------

/// The way from one screen to the next: blocks slam over the old one until nothing of it is left, a word stands there
/// for a moment, and the new one comes out of it.
#[derive(Clone, Debug, Default)]
pub struct Wipe {
    word: String,
    /// Seconds since it began; 0 to `SHUT` it closes, from `OPEN` on it opens.
    at: f32,
    on: bool,
    /// It stays shut as long as something is on its way: so much of that is there.
    pub full: Option<f32>,
}

const SHUT: f32 = 0.20;
const OPEN: f32 = 0.34;
const PAST: f32 = 0.66;

impl Wipe {
    /// Over whatever is there.
    pub fn over(word: &str) -> Wipe {
        Wipe { word: word.into(), at: 0.0, on: true, full: None }
    }

    /// Only its end, from a screen that covered everything.
    pub fn opens() -> Wipe {
        Wipe { word: String::new(), at: OPEN + 0.34 * (PAST - OPEN), on: true, full: None }
    }

    pub fn on(&self) -> bool {
        self.on
    }

    /// `dt` on. True: from this moment on nothing of the old screen is left.
    pub fn step(&mut self, dt: f32) -> bool {
        if !self.on {
            return false;
        }
        let was = self.at;
        // (A long step was something being loaded; nobody watched.)
        self.at += dt.min(0.034);
        if self.full.is_some() {
            self.at = self.at.min(OPEN);
        }
        self.on = self.at < PAST;
        was < SHUT && self.at >= SHUT
    }

    pub fn draw(&self, out: &mut Out, size: (f32, f32), k: f32) {
        if !self.on {
            return;
        }
        let (w, h) = size;
        let (c, ink) = (INK, LIT);
        if self.at < SHUT {
            // Blocks from the sides, in their order; between them a light one.
            let n = (self.at / SHUT * 6.0) as usize + 1;
            for (x, wide, tone) in [(0.62, 0.20, true), (0.0, 0.16, true), (0.42, 0.20, false), (0.16, 0.26, true), (0.82, 0.18, true), (0.42, 0.20, true)].into_iter().take(n) {
                rect(out, x * w, 0.0, wide * w + 1.0, h, see(if tone { c } else { ink }, 1.0));
            }
            if n > 1 {
                let from = out.len();
                write(out, Face::Big.at(0.10 * w), &self.word, 0.0, 0.0, see(ink, 1.0));
                up(out, from, 0.03 * w, 0.96 * h);
                clip(out, from, [0.0, 0.0, 0.16 * w, h]);
            }
            return;
        }
        let from = out.len();
        rect(out, 0.0, 0.0, w, h, see(c, 1.0));
        self.sign(out, size, k, ink);
        let u = (self.at - OPEN) / (PAST - OPEN);
        if u > 0.0 {
            // First whole bands of it are gone, then what is left goes to pieces.
            let n = 9;
            let band = h / n as f32;
            if u < 0.30 {
                let order = |i: u32| chance(i, 71 + self.word.len() as u32);
                bands(out, from, (0..n).filter(|i| order(*i) > u * 1.9).map(|i| (i as f32 * band, (i + 1) as f32 * band, if order(i) > 0.7 { 0.06 * w } else { 0.0 })));
            } else {
                out.truncate(from);
                dashes(out, from, [0.0, 0.0, w, h], 0.25 + 0.80 * (u - 0.30) / 0.70, 13.0 * k, c);
            }
        }
    }

    /// The word, and what stands round it.
    fn sign(&self, out: &mut Out, size: (f32, f32), k: f32, ink: C) {
        let (w, h) = size;
        let t = fit(Face::Big.at(0.30 * h), &self.word, 0.72 * w);
        center(out, t, &self.word, w * 0.5, h * 0.5, see(ink, 1.0));
        let long = wide(t, &self.word);
        barcode(out, (w - long) * 0.5, h * 0.5 + t.high * 0.5 + 30.0 * k, 190.0 * k, 26.0 * k, self.word.len() as u32 * 7 + 1, see(ink, 1.0));
        right(out, Face::Bold.at(13.0 * k), "MARGINS / RUSSET", (w + long) * 0.5, h * 0.5 + t.high * 0.5 + 43.0 * k, see(ink, 1.0));
        if let Some(full) = self.full {
            cells(out, (w - long) * 0.5, h * 0.5 - t.high * 0.5 - 40.0 * k, long, 12.0 * k, 40, full.max(0.01), ink, 1.0);
        }
        for (x, y) in [(0.06, 0.10), (0.94, 0.10), (0.06, 0.90), (0.94, 0.90)] {
            plus(out, x * w, y * h, 12.0 * k, 2.0 * k, see(ink, 1.0));
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn covers(out: &Out) -> [f32; 4] {
        out.iter().filter_map(lies).fold([f32::MAX, f32::MAX, f32::MIN, f32::MIN], |a, (b, _)| [a[0].min(b[0]), a[1].min(b[1]), a[2].max(b[2]), a[3].max(b[3])])
    }

    #[test]
    fn letters_stand_on_whole_pixels_and_fit() {
        for face in [Face::Big, Face::Hollow, Face::Wide, Face::Mono, Face::Bold] {
            for high in [9.0, 15.0, 64.0] {
                let mut out = Vec::new();
                let t = face.at(high);
                let w = write(&mut out, t, "MARGINS 0123456789", 10.0, 20.0, see(BONE, 1.0));
                assert!((w - wide(t, "MARGINS 0123456789")).abs() < 0.01 && out.len() == 17);
                let b = covers(&out);
                assert!(b.iter().all(|x| x.fract() == 0.0), "{b:?}");
                assert!(b[0] >= 9.0 && b[2] <= 12.0 + w && (b[1] - 20.0).abs() <= 2.0 && (b[3] - 20.0 - high).abs() <= 2.0, "{face:?} {high}: {b:?}");
                assert!(out.iter().all(|s| s.half[0] * 2.0 == s.letter[2] as f32));
            }
        }
        let t = Face::Wide.at(60.0);
        assert!(wide(fit(t, "A LONG NAME OF A CLUB", 200.0), "A LONG NAME OF A CLUB") <= 200.0);
    }

    #[test]
    fn a_cut_letter_keeps_its_dots_in_place() {
        for turned in [false, true] {
            let mut whole = Vec::new();
            write(&mut whole, Face::Big.at(40.0), "R", 0.0, 0.0, see(BONE, 1.0));
            if turned {
                up(&mut whole, 0, 100.0, 100.0);
            }
            let b = covers(&whole);
            let mut out = whole.clone();
            let m = ((b[1] + b[3]) * 0.5).floor();
            bands(&mut out, 0, [(b[1], m, 0.0), (m, b[3], 5.0)].into_iter());
            assert_eq!(out.len(), 2);
            let (a, z) = (out[0].letter, out[1].letter);
            if turned {
                // (Upwards: what is on top is its right half.)
                assert_eq!((a[0], a[2] + z[2], a[1], a[3]), (z[0] + z[2], whole[0].letter[2], z[1], whole[0].letter[3]));
            } else {
                assert_eq!((z[1], a[3] + z[3], a[0], a[2]), (a[1] + a[3], whole[0].letter[3], z[0], whole[0].letter[2]));
            }
            assert_eq!(covers(&out)[2], b[2] + 5.0);
        }
    }

    #[test]
    fn what_comes_ends_up_as_it_is() {
        let draw = |since: f32, stays: f32| {
            let mut out = Vec::new();
            plate(&mut out, 10.0, 10.0, 300.0, 60.0, 1.0, 1.0);
            write(&mut out, Face::Wide.at(20.0), "TOUCHDOWN", 20.0, 20.0, see(BONE, 1.0));
            let n = out.len();
            comes(&mut out, 0, [10.0, 10.0, 300.0, 60.0], since, stays, 1.0, LIT);
            (n, out)
        };
        assert!(draw(-0.1, 9.0).1.is_empty() && draw(9.0, 0.0).1.is_empty());
        assert_eq!(draw(0.07, 9.0).1.len(), 1, "a block");
        let (n, out) = draw(COMES, 9.0);
        assert_eq!(out.len(), n);
        for i in 0..60 {
            let b = covers(&draw(i as f32 * 0.01, 9.0).1);
            assert!(b[1] >= 10.0 && b[3] <= 70.0, "{b:?}");
        }
        assert_eq!(decode("KICK OFF", 9.0), "KICK OFF");
        assert_eq!(decode("KICK OFF", 0.05).chars().count(), 8);
    }

    #[test]
    fn a_wipe_shuts_once_and_goes() {
        let mut w = Wipe::over("VERSUS");
        let (mut shut, mut n, mut whole) = (0, 0, 0);
        while w.on() {
            shut += w.step(1.0 / 60.0) as u32;
            n += 1;
            let mut out = Vec::new();
            w.draw(&mut out, (1280.0, 720.0), 0.67);
            whole += (SHUT..OPEN).contains(&w.at) as u32;
            assert!(out.len() < 4000, "{}", out.len());
        }
        assert!(shut == 1 && (30..60).contains(&n) && whole > 5);
    }
}
