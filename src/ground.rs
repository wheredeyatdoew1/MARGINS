//! The ground a club plays on, and what its stadium is painted in: turf or grass, how it is cut, the lines, the numbers, what
//! is in the middle and in the end zones. A club keeps what somebody chose ([`Ground`]); a picture comes of it that the ground
//! wears and its blades take their colours from ([`laid`]).

use crate::brand;
use crate::canvas::{Canvas, color};
use crate::forge::Rgb;
use crate::league::League;
use crate::marks;
use crate::play::WIDE;
use crate::seats::LONG;
use crate::stage::CLUBS;
use glam::Vec2;
use rayon::prelude::*;
use russet_core::material::MaterialDef;
use russet_core::components::Rng;
use serde::{Deserialize, Serialize};
use std::sync::{Arc, Mutex, RwLock};

const YARD: f32 = 0.9144;
const TEN: f32 = 10.0 * YARD;
/// From here on it is an end zone.
const GOAL: f32 = 50.0 * YARD;

/// How it is cut: what it is called, two sets of stripes (the way across them, as many a metre), rings, and how wavy.
struct Cut {
    name: &'static str,
    a: [f32; 2],
    b: [f32; 2],
    rings: f32,
    wave: f32,
}
const fn cut(name: &'static str, a: [f32; 2], b: [f32; 2], rings: f32, wave: f32) -> Cut {
    Cut { name, a, b, rings, wave }
}
const D: f32 = 0.5 / TEN;
const Q: f32 = 0.707 / TEN;
const CUTS: [Cut; 10] = [
    cut("10-YARD STRIPES", [1.0 / TEN, 0.0], [0.0, 0.0], 0.0, 0.0),
    cut("20-YARD STRIPES", [D, 0.0], [0.0, 0.0], 0.0, 0.0),
    cut("5-YARD STRIPES", [2.0 / TEN, 0.0], [0.0, 0.0], 0.0, 0.0),
    cut("LONG STRIPES", [0.0, 1.0 / (2.0 * WIDE / 4.5)], [0.0, 0.0], 0.0, 0.0),
    cut("CHECKERED", [D, 0.0], [0.0, D], 0.0, 0.0),
    cut("DIAGONAL", [Q, Q], [0.0, 0.0], 0.0, 0.0),
    cut("DIAMONDS", [Q, Q], [Q, -Q], 0.0, 0.0),
    cut("RINGS", [0.0, 0.0], [0.0, 0.0], D, 0.0),
    cut("WAVES", [1.0 / TEN, 0.0], [0.0, 0.0], 0.0, 0.22),
    cut("PLAIN", [0.0, 0.0], [0.0, 0.0], 0.0, 0.0),
];
pub const PATTERNS: usize = CUTS.len();
pub fn pattern(k: u8) -> &'static str {
    CUTS[k as usize % PATTERNS].name
}

/// What is painted in the middle of the field.
#[derive(Debug, Clone, PartialEq, Default, Serialize, Deserialize)]
pub enum Mid {
    Nothing,
    #[default]
    Logo,
    Letters,
    /// A picture in [`brand::folder`].
    Picture(String),
}

/// What is painted in the end zones.
#[derive(Debug, Clone, PartialEq, Default, Serialize, Deserialize)]
pub enum Says {
    Nothing,
    #[default]
    Name,
    Town,
    Letters,
    Words(String),
    /// A picture in [`brand::folder`], over the whole of it.
    Design(String),
}

/// What is under it: a colour all over, or two of them.
pub const FILLS: [&str; 8] = ["ONE COLOR", "STRIPES", "CHECKERED", "HALVES", "FADE", "BORDER", "DIAMONDS", "NO PAINT"];
/// The most letters there are room for in an end zone.
pub const LETTERS: usize = 18;

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Zone {
    pub fill: u8,
    /// Its two colours, those of what it says, and the line round that (none: the club's).
    pub inks: [Option<Rgb>; 4],
    pub says: Says,
    /// The cut of its letters ([`marks::lettering`]).
    pub style: u8,
    /// A logo on both sides of the word.
    pub logos: bool,
    /// Both are read from the middle of the field (or else both from the same side).
    pub mirrored: bool,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Ground {
    /// Grass that grows in dirt, or else turf.
    pub real: bool,
    /// The light and the dark stripes.
    pub greens: [Rgb; 2],
    pub cut: u8,
    /// The lines and the border beside the field.
    pub lines: Rgb,
    pub rim: Rgb,
    /// Whether there are numbers, the cut of them, arrows beside them, and their colours.
    pub numbers: bool,
    pub style: u8,
    pub arrows: bool,
    pub inks: [Option<Rgb>; 2],
    pub mid: Mid,
    /// How large that is: 0 to 2.
    pub large: u8,
    pub zone: Zone,
    /// Walls and roof, seats, goal posts (none: the club's, the club's, yellow).
    pub accents: [Option<Rgb>; 3],
}

pub const WHITE: Rgb = [250, 250, 246];
pub const TURF: [Rgb; 2] = [[75, 139, 51], [60, 120, 44]];
pub const GRASS: [Rgb; 2] = [[92, 139, 48], [72, 117, 38]];
pub const POSTS: Rgb = [255, 219, 115];
/// So large is what is in the middle (m).
const SIZES: [f32; 3] = [8.5, 12.0, 17.0];

impl Default for Zone {
    fn default() -> Zone {
        Zone { fill: 0, inks: [None; 4], says: Says::Name, style: 0, logos: false, mirrored: true }
    }
}
impl Default for Ground {
    fn default() -> Ground {
        Ground { real: false, greens: TURF, cut: 0, lines: WHITE, rim: WHITE, numbers: true, style: 0, arrows: true, inks: [None; 2], mid: Mid::Logo, large: 1, zone: Zone::default(), accents: [None; 3] }
    }
}

impl Ground {
    /// What a club has that nobody has changed anything for: always the same one.
    pub fn first(club: u8, seed: u64) -> Ground {
        let mut r = Rng::stream(seed ^ 0x6B1D ^ (club as u64) << 32, "ground");
        let mut pick = |of: &[u8]| of[(r.next_u64() % of.len() as u64) as usize];
        let real = pick(&[0, 0, 0, 1, 1]) == 1;
        let shade = [0i32, 0, -8, 7][pick(&[0, 1, 2, 3]) as usize];
        let greens = if real { GRASS } else { TURF }.map(|c| c.map(|x| (x as i32 + shade).clamp(0, 255) as u8));
        Ground {
            real,
            greens,
            cut: pick(&[0, 0, 0, 0, 1, 1, 2, 2, 3, 4, 5, 6, 9]),
            style: pick(&[0, 1, 1, 2, 3, 4, 4]),
            arrows: pick(&[0, 1, 1]) == 1,
            mid: match pick(&[0, 1, 1, 1, 1, 1, 2]) { 0 => Mid::Nothing, 2 => Mid::Letters, _ => Mid::Logo },
            large: pick(&[0, 1, 1, 2]),
            zone: Zone {
                fill: pick(&[0, 0, 0, 0, 0, 1, 2, 3, 4, 5, 6]),
                says: match pick(&[0, 0, 0, 0, 1, 1, 2]) { 1 => Says::Town, 2 => Says::Letters, _ => Says::Name },
                style: pick(&[0, 1, 1, 2, 2, 3]),
                logos: pick(&[0, 1]) == 1,
                mirrored: pick(&[0, 1, 1]) == 1,
                ..Zone::default()
            },
            ..Ground::default()
        }
    }

    /// The colours things have that nobody chose one for: the two of the end zones, of what they say, and of the line round it.
    pub fn zones(&self, club: usize) -> [Rgb; 4] {
        let [a, b, dark] = brand::dress(club);
        let mine = self.zone.inks;
        let under = mine[0].unwrap_or(a);
        let second = mine[1].unwrap_or(if near(b, under) { dark } else { b });
        // (Letters have to show: the club's other colour, or the light or the dark one.)
        let says = mine[2].unwrap_or([b, WHITE, dark].into_iter().find(|c| apart(*c, under) > 0.30 && (self.zone.fill % 7 == 0 || apart(*c, second) > 0.30)).unwrap_or(WHITE));
        [under, second, says, mine[3].unwrap_or(if light(says) > 0.5 { darker(dark) } else { WHITE })]
    }
    pub fn figures(&self, club: usize) -> [Rgb; 2] {
        let [_, _, dark] = brand::dress(club);
        [self.inks[0].unwrap_or(WHITE), self.inks[1].unwrap_or(darker(dark))]
    }
    /// What the stadium itself is painted in: walls and roof, seats, goal posts.
    pub fn dress(&self, club: usize) -> [Rgb; 3] {
        let [a, _, dark] = brand::dress(club);
        [self.accents[0].unwrap_or(a), self.accents[1].unwrap_or(dark), self.accents[2].unwrap_or(POSTS)]
    }
}

fn light(c: Rgb) -> f32 {
    (0.30 * c[0] as f32 + 0.59 * c[1] as f32 + 0.11 * c[2] as f32) / 255.0
}
fn apart(a: Rgb, b: Rgb) -> f32 {
    (light(a) - light(b)).abs()
}
fn near(a: Rgb, b: Rgb) -> bool {
    (0..3).all(|k| a[k].abs_diff(b[k]) < 30)
}
fn darker(c: Rgb) -> Rgb {
    c.map(|x| (x as f32 * 0.45) as u8)
}

// ---- Whose it is ------------------------------------------------------------------------------------------------------

static HAVE: RwLock<Vec<Ground>> = RwLock::new(Vec::new());

/// From now on the clubs have the grounds they have in this league.
pub fn wears(l: &League) {
    let all = (0..CLUBS.len()).map(|c| l.ground(c as u8)).collect();
    if let Ok(mut h) = HAVE.write() {
        *h = all;
    }
}
/// Everybody has the one they always had.
pub fn nobody() {
    if let Ok(mut h) = HAVE.write() {
        h.clear();
    }
}
pub fn of(club: usize) -> Ground {
    HAVE.read().ok().and_then(|h| h.get(club).cloned()).unwrap_or_else(|| Ground::first(club as u8, 0))
}

/// Whether grass grows there, rather than turf lying.
pub fn real(club: usize) -> bool {
    HAVE.read().ok().and_then(|h| h.get(club).map(|g| g.real)).unwrap_or_else(|| Ground::first(club as u8, 0).real)
}

// ---- The picture ------------------------------------------------------------------------------------------------------

/// How many dots it has each way, and what of it is what: the end zone (long and narrow), the middle, and the numbers, one
/// under the other from the fifty outwards.
const N: usize = 2048;
const ZONE: [f32; 4] = [16.0, 16.0, 2016.0, 378.0];
const MID: [f32; 3] = [0.0, 416.0, 1024.0];
const NUM: [f32; 4] = [1040.0, 416.0, 690.0, 300.0];
/// Dots a metre of the numbers; where their middle is from the middle of the field.
const FINE: f32 = 125.0;
const TALL: f32 = 1.18;
const ROW: f32 = WIDE - 11.0 * YARD;

/// A ground as it is painted.
pub struct Laid {
    pub ground: Ground,
    club: usize,
    /// The file it is kept in (none: there is nowhere to keep one).
    file: Option<String>,
    dots: Vec<u8>,
}

/// The one this club has now. (Drawn when somebody first wants it: that takes a moment.)
pub fn laid(club: usize) -> Arc<Laid> {
    lays(club, of(club))
}

/// The same for one nobody has yet.
pub fn lays(club: usize, g: Ground) -> Arc<Laid> {
    static LAST: Mutex<Vec<(String, Arc<Laid>)>> = Mutex::new(Vec::new());
    let c = &CLUBS[club % CLUBS.len()];
    let key = format!("{VERSION} {club} {} {:?} {:?} {:?} {:?}", serde_json::to_string(&g).unwrap_or_default(), brand::dress(club), [&c.town, &c.name, &c.short], brand::sign(club), brand::hues(club));
    let mut last = LAST.lock().unwrap_or_else(|e| e.into_inner());
    if let Some(i) = last.iter().position(|l| l.0 == key) {
        let l = last.remove(i);
        last.push(l.clone());
        return l.1;
    }
    let hash = key.bytes().fold(0xcbf2_9ce4_8422_2325u64, |h, b| (h ^ b as u64).wrapping_mul(0x100_0000_01b3));
    let file = League::folder().map(|d| d.join("grounds").join(format!("ground-{hash:016x}.png")));
    let read = file.as_ref().and_then(|f| russet_render::read_png(f).ok()).filter(|p| (p.0, p.1) == (N as u32, N as u32)).map(|p| p.2);
    let dots = read.unwrap_or_else(|| {
        let t = std::time::Instant::now();
        let px = draw(club, &g);
        eprintln!("[margins] the paint of a field: {:?}", t.elapsed());
        if let Some((f, dir)) = file.as_ref().and_then(|f| Some((f, f.parent()?))) {
            let _ = std::fs::create_dir_all(dir);
            tidies(dir);
            let _ = russet_render::write_png(f, N as u32, N as u32, &px);
        }
        px
    });
    let file = file.filter(|f| f.is_file()).map(|f| f.to_string_lossy().into_owned());
    let l = Arc::new(Laid { ground: g, club, file, dots });
    last.push((key, l.clone()));
    if last.len() > 4 {
        last.remove(0);
    }
    l
}
/// Goes up when they are drawn differently.
const VERSION: u32 = 3;
/// So many of them are kept.
const KEPT: usize = 60;
fn tidies(dir: &std::path::Path) {
    let mut all: Vec<_> = std::fs::read_dir(dir).into_iter().flatten().flatten().filter_map(|f| Some((f.metadata().ok()?.modified().ok()?, f.path()))).filter(|f| f.1.extension().is_some_and(|e| e == "png")).collect();
    all.sort();
    let over = all.len().saturating_sub(KEPT);
    all.into_iter().take(over).for_each(|f| drop(std::fs::remove_file(f.1)));
}

/// A word with a line round it: as high as `high`, no wider than `room`, and wider letters where there is room for them. What is
/// cut through the letters shows the colour of the line (`solid`: nothing is).
#[allow(clippy::too_many_arguments)]
fn word(c: &mut Canvas, text: &str, style: u8, solid: bool, mid: Vec2, high: f32, room: f32, stretch: f32, [ink, edge]: [Rgb; 2]) -> f32 {
    let (s, r) = (style as usize, room / 1.05);
    let whole = marks::solid(text, s, high, r, Vec2::ZERO);
    let half = whole.iter().flat_map(|r| &r.0).fold(0.0f32, |m, p| m.max(p.x.abs())).max(1.0);
    let k = (room / (2.1 * half)).clamp(1.0, stretch);
    let laid = |all: &[(Vec<Vec2>, bool)]| -> Vec<Vec<Vec2>> { all.iter().map(|r| r.0.iter().map(|p| mid + Vec2::new(p.x * k, p.y)).collect()).collect() };
    let under = laid(&whole);
    for r in &under {
        let m = c.wire(r, high * 0.13, true);
        c.paint(&m, color(edge));
    }
    c.fill(&under, color(edge));
    c.fill(&if solid { under } else { laid(&marks::lines(text, s, high, r, Vec2::ZERO)) }, color(ink));
    half * k
}
fn block(x: f32, y: f32, w: f32, h: f32) -> Vec<Vec2> {
    vec![Vec2::new(x, y), Vec2::new(x + w, y), Vec2::new(x + w, y + h), Vec2::new(x, y + h)]
}

/// One end zone as it is read, from its left to its right and from its far line to its near one.
fn zone(club: usize, g: &Ground) -> Canvas {
    let [_, _, w, h] = ZONE;
    let z = &g.zone;
    let [a, b, ink, edge] = g.zones(club);
    let mut c = Canvas::new(w as usize, h as usize);
    let (ca, cb) = (color(a), color(b));
    if z.fill as usize % FILLS.len() != 7 {
        c.fill(&[block(0.0, 0.0, w, h)], ca);
    }
    match z.fill as usize % FILLS.len() {
        1 => (-2..12).for_each(|k| { let x = k as f32 * w / 10.0; c.fill(&[vec![Vec2::new(x, h), Vec2::new(x + h * 0.6, 0.0), Vec2::new(x + h * 0.6 + w / 20.0, 0.0), Vec2::new(x + w / 20.0, h)]], cb) }),
        2 => { let s = h / 4.0; (0..(w / s).ceil() as usize * 4).filter(|i| (i % 4 + i / 4) % 2 == 1).for_each(|i| c.fill(&[block((i / 4) as f32 * s, (i % 4) as f32 * s, s, s)], cb)) }
        3 => c.fill(&[block(w * 0.5, 0.0, w * 0.5, h)], cb),
        4 => for y in 0..h as usize {
            let t = y as f32 / h;
            let t = t * t * (3.0 - 2.0 * t);
            (0..w as usize).for_each(|x| c.set(x, y, [0, 1, 2].map(|k| ca[k] + (cb[k] - ca[k]) * t).iter().copied().chain([1.0]).collect::<Vec<_>>().try_into().unwrap_or([0.0; 4])));
        },
        5 => { let e = h * 0.09; [block(0.0, 0.0, w, e), block(0.0, h - e, w, e), block(0.0, 0.0, e, h), block(w - e, 0.0, e, h)].into_iter().for_each(|r| c.fill(&[r], cb)) }
        6 => { let s = h / 2.0; (0..=(w / s) as usize * 2).for_each(|i| { let (x, y) = ((i / 2) as f32 * s + s * 0.5, (i % 2) as f32 * s + s * 0.5); let r = s * 0.5; c.fill(&[vec![Vec2::new(x, y - r), Vec2::new(x + r, y), Vec2::new(x, y + r), Vec2::new(x - r, y)]], cb) }) }
        _ => {}
    }
    let n = &CLUBS[club % CLUBS.len()];
    let mid = Vec2::new(w, h) * 0.5;
    let text = match &z.says {
        Says::Nothing => String::new(),
        Says::Name => n.name.to_uppercase(),
        Says::Town => n.town.to_uppercase(),
        Says::Letters => n.short.to_uppercase(),
        Says::Words(t) => t.to_uppercase(),
        Says::Design(f) => {
            brand::covers(&mut c, f, Vec2::new(0.0, mid.y - w * 0.5), w);
            return c;
        }
    };
    let high = h * 0.60;
    let half = if text.trim().is_empty() { 0.0 } else { word(&mut c, &text, z.style, false, mid, high, w * if z.logos { 0.66 } else { 0.86 }, 1.5, [ink, edge]) };
    if z.logos {
        let size = h * 0.84;
        let off = if half == 0.0 { w * 0.30 } else { (half + size * 0.62 + w * 0.02).clamp(w * 0.28, w * 0.5 - size * 0.55) };
        for s in [-1.0, 1.0] {
            crate::logos::draw(&mut c, club, mid + Vec2::new(s * off, 0.0) - size * 0.5, size);
        }
    }
    c
}

/// All of it.
fn draw(club: usize, g: &Ground) -> Vec<u8> {
    let (mut z, (mut mid, mut figures)) = (None, (None, None));
    rayon::scope(|s| {
        s.spawn(|_| z = Some(zone(club, g)));
        s.spawn(|_| {
            let n = MID[2];
            let mut c = Canvas::new(n as usize, n as usize);
            let (at, size) = (Vec2::splat(n * 0.02), n * 0.96);
            match &g.mid {
                Mid::Nothing => {}
                Mid::Logo => crate::logos::draw(&mut c, club, at, size),
                Mid::Letters => { let [a, b, _] = brand::dress(club); word(&mut c, &CLUBS[club % CLUBS.len()].short.to_uppercase(), g.zone.style, false, Vec2::splat(n * 0.5), n * 0.62, n * 0.94, 1.3, [a, if apart(a, b) > 0.2 { b } else { WHITE }]); }
                Mid::Picture(f) => brand::covers(&mut c, f, at, size),
            }
            mid = Some(c);
        });
        s.spawn(|_| {
            let [_, _, w, h] = NUM;
            let mut c = Canvas::new(w as usize, h as usize * 5);
            if g.numbers {
                let [ink, edge] = g.figures(club);
                for k in 0..5 {
                    let y = (k as f32 + 0.5) * h;
                    // (The line goes between the two figures. The letter has nothing in its middle, as the figure has.)
                    for (t, s) in [((5 - k).to_string(), -1.0), ("O".into(), 1.0)] {
                        word(&mut c, &t, g.style, true, Vec2::new(w * 0.5 + s * 0.84 * FINE, y), 2.10 * FINE, 1.28 * FINE, 1.25, [ink, edge]);
                    }
                    for s in [-1.0, 1.0].into_iter().filter(|_| k > 0 && g.arrows) {
                        let x = |m: f32| w * 0.5 + s * m * FINE;
                        let tip = vec![Vec2::new(x(1.90), y - 0.34 * FINE), Vec2::new(x(2.62), y), Vec2::new(x(1.90), y + 0.34 * FINE)];
                        c.fill(&[tip], color(ink));
                    }
                }
            }
            figures = Some(c);
        });
    });
    let mut out = vec![0u8; N * N * 4];
    let mut put = |c: Option<Canvas>, x: f32, y: f32| {
        let Some(c) = c else { return };
        let px = c.rgba();
        for (r, row) in px.chunks_exact(c.wide * 4).enumerate() {
            out[((y as usize + r) * N + x as usize) * 4..][..row.len()].copy_from_slice(row);
        }
    };
    put(z, ZONE[0], ZONE[1]);
    put(mid, MID[0], MID[1]);
    put(figures, NUM[0], NUM[1]);
    bleeds(&mut out);
    out
}

/// Dots with nothing on them take the colour of what is beside them: seen from far off they are mixed into it.
fn bleeds(px: &mut [u8]) {
    for _ in 0..6 {
        let was = px.to_vec();
        px.par_chunks_exact_mut(N * 4).enumerate().for_each(|(y, row)| {
            for x in 0..N {
                let i = (y * N + x) * 4;
                if was[i + 3] > 0 || was[i] | was[i + 1] | was[i + 2] > 0 {
                    continue;
                }
                let beside = [(x > 0).then(|| i - 4), (x + 1 < N).then(|| i + 4), (y > 0).then(|| i - N * 4), (y + 1 < N).then(|| i + N * 4)];
                if let Some(j) = beside.into_iter().flatten().find(|j| was[*j] | was[j + 1] | was[j + 2] > 0) {
                    row[x * 4..x * 4 + 3].copy_from_slice(&was[j..j + 3]);
                }
            }
        });
    }
}

impl Laid {
    /// What is painted there, if anything is (a place on the field as it lies for whoever watches: [`crate::seats::side`]).
    pub fn paint(&self, x: f32, z: f32) -> Option<[f32; 4]> {
        let (ax, az) = (x.abs(), z.abs());
        if ax >= LONG || az >= WIDE {
            return None;
        }
        let (sx, sz) = (if x < 0.0 { -1.0 } else { 1.0 }, if z < 0.0 { -1.0 } else { 1.0 });
        let [px, py] = if ax > GOAL {
            let same = self.ground.zone.mirrored || sx < 0.0;
            let u = if self.ground.zone.mirrored { sx } else { -1.0 } * z;
            let v = if same { ax - GOAL } else { LONG - ax };
            [ZONE[0] + (0.5 + u / (2.0 * WIDE)) * ZONE[2], ZONE[1] + (1.0 - v / TEN) * ZONE[3]]
        } else {
            let size = SIZES[self.ground.large as usize % 3];
            if ax < size * 0.5 && az < size * 0.5 {
                [MID[0] + (0.5 + x / size) * MID[2], MID[1] + (0.5 + z / size) * MID[2]]
            } else {
                let ten = (x / TEN).round();
                let (u, v) = ((x - ten * TEN) * sz, az - ROW);
                if ten.abs() > 4.0 || v.abs() > TALL || u.abs() > 2.70 || u.abs() > 1.80 && (x - ten * TEN) * ten <= 0.0 {
                    return None;
                }
                [NUM[0] + NUM[2] * 0.5 + u * FINE, NUM[1] + NUM[3] * (ten.abs() + 0.5) + v * FINE]
            }
        };
        let i = (py as usize).min(N - 1) * N + (px as usize).min(N - 1);
        let p = self.dots.get(i * 4..i * 4 + 4)?;
        (p[3] > 0).then(|| [0, 1, 2, 3].map(|k| p[k] as f32 / 255.0))
    }

    /// Whether the darker of its greens is there.
    pub fn dark(&self, x: f32, z: f32) -> bool {
        let c = &CUTS[self.ground.cut as usize % PATTERNS];
        let of = |w: [f32; 2], r: f32| (x * w[0] + z * w[1] + r * x.hypot(z) + c.wave * (z * 0.42).sin()).rem_euclid(1.0) >= 0.5;
        of(c.a, c.rings) != of(c.b, 0.0)
    }

    /// How bare the earth is there (0 to 1): grass grows unevenly, and least of it is left in the middle, where they all run.
    pub fn bare(&self, x: f32, z: f32) -> f32 {
        if !self.ground.real {
            return 0.0;
        }
        let wild = |k: f32| ((x * k).sin() + (z * k * 1.3 + 1.7).sin() + ((x + z) * k * 0.61).sin()) / 6.0 + 0.5;
        ((0.45 * wild(0.53) + 0.35 * wild(1.9) + 0.20 * wild(5.3) + 0.14 * (1.0 - (z / 11.0).abs()).max(0.0) * if x.abs() < GOAL { 1.0 } else { 0.0 } - 0.55) * 3.4).clamp(0.0, 1.0)
    }

    /// The materials of a field that change with it, and the colours of the lines and the border.
    pub fn puts(&self, mats: &mut [MaterialDef]) {
        // (Beside the pictures robots wear lies one with nothing on it.)
        let none = mats.iter().find(|m| m.image.ends_with("robots.png")).map_or("tex/blank.png".into(), |m| std::path::Path::new(&m.image).with_file_name("blank.png").to_string_lossy().into_owned());
        let hex = |c: Rgb| format!("@#{:02x}{:02x}{:02x}", c[0], c[1], c[2]);
        for m in mats.iter_mut() {
            match m.name.as_str() {
                "chalk" => m.color = hex(self.ground.lines),
                "rim" => m.color = hex(self.ground.rim),
                "turf" => {
                    (m.vars, m.color) = self.turf();
                    m.image = self.file.clone().unwrap_or_else(|| none.clone());
                }
                _ => {}
            }
        }
    }

    /// The same as [`Laid::paint`] and [`Laid::dark`] for the card. (Every number that changes from club to club has an `@`: so
    /// one shader does for them all.)
    fn turf(&self) -> (Vec<(String, String)>, String) {
        let g = &self.ground;
        let hex = |c: Rgb| format!("@#{:02x}{:02x}{:02x}", c[0], c[1], c[2]);
        let c = &CUTS[g.cut as usize % PATTERNS];
        let n = N as f32;
        let size = SIZES[g.large as usize % 3];
        let soil = if g.real { [[92, 62, 38], [136, 98, 62]] } else { [[38, 51, 28], [61, 58, 39]] };
        let here = |k: bool| if k { 1.0 } else { 0.0 };
        let v = |name: &str, e: String| (name.to_string(), e);
        let stripes = |w: [f32; 2], r: f32, wave: f32| format!("step(0.5, fract(qx * @{:.5} + qz * @{:.5} + @{r:.5} * length(p.xz) + @{wave:.3} * sin(qz * 0.42)))", w[0], w[1]);
        let vars = vec![
            // (Whichever way the field is turned.)
            v("way", "1.0 - 2.0 * step(0.5, base.r)".into()),
            v("qx", "p.x * way".into()),
            v("qz", "p.z * way".into()),
            v("dxx", "dpdx(p.x)".into()),
            v("dxz", "dpdx(p.z)".into()),
            v("dyx", "dpdy(p.x)".into()),
            v("dyz", "dpdy(p.z)".into()),
            v("on", format!("step(abs(p.x), {LONG:.3}) * step(abs(p.z), {WIDE:.3})")),
            v("zone", format!("on * step({GOAL:.3}, abs(p.x))")),
            v("mid", format!("step(max(abs(p.x), abs(p.z)), @{:.3}) * @{:.1}", size * 0.5, here(g.mid != Mid::Nothing))),
            v("ten", format!("round(qx / {TEN:.4})")),
            v("off", format!("qx - ten * {TEN:.4}")),
            v("sz", "select(-1.0, 1.0, qz >= 0.0)".into()),
            v("num", format!("step(abs(ten), 4.5) * step(abs(abs(p.z) - {ROW:.3}), {TALL:.2}) * step(abs(off), select(1.80, 2.70, off * ten > 0.0)) * @{:.1}", here(g.numbers))),
            v("what", "select(select(select(3.0, 2.0, num > 0.5), 1.0, mid > 0.5), 0.0, zone > 0.5)".into()),
            // (As the two of them are read.)
            v("sx", "select(-1.0, 1.0, qx >= 0.0)".into()),
            v("zu", format!("mix(-1.0, sx, @{:.1}) * qz", here(g.zone.mirrored))),
            v("zv", format!("select({LONG:.3} - abs(p.x), abs(p.x) - {GOAL:.3}, max(@{:.1}, -sx) > 0.5)", here(g.zone.mirrored))),
            v("at", format!(
                "two_of(what, vec2<f32>({:.5} + zu * {:.7}, {:.5} + zv * {:.7}), vec2<f32>({:.5} + qx * @{:.7}, {:.5} - qz * @{:.7}), vec2<f32>({:.5} + off * sz * {:.7}, {:.5} - (abs(ten) * {:.1} + (abs(p.z) - {ROW:.3}) * {FINE:.1}) / {n:.1}))",
                (ZONE[0] + 0.5 * ZONE[2]) / n, ZONE[2] / (2.0 * WIDE) / n,
                1.0 - (ZONE[1] + ZONE[3]) / n, ZONE[3] / TEN / n,
                (MID[0] + 0.5 * MID[2]) / n, MID[2] / size / n, 1.0 - (MID[1] + 0.5 * MID[2]) / n, MID[2] / size / n,
                (NUM[0] + 0.5 * NUM[2]) / n, FINE / n, 1.0 - (NUM[1] + 0.5 * NUM[3]) / n, NUM[3],
            )),
            v("fine", format!("one_of(what, {:.7}, @{:.7}, {:.7})", ZONE[2] / (2.0 * WIDE) / n, MID[2] / size / n, FINE / n)),
            v("gx", "two_of(what, vec2<f32>(dxz, dxx) * fine, vec2<f32>(dxx, dxz) * fine)".into()),
            v("gy", "two_of(what, vec2<f32>(dyz, dyx) * fine, vec2<f32>(dyx, dyz) * fine)".into()),
            v("bare", {
                let wild = |k: f32| format!("((sin(qx * {k:.2}) + sin(qz * {:.3} + 1.7) + sin((qx + qz) * {:.4})) / 6.0 + 0.5)", k * 1.3, k * 0.61);
                format!("@{:.1} * clamp((0.45 * {} + 0.35 * {} + 0.20 * {} + 0.14 * max(1.0 - abs(p.z / 11.0), 0.0) * step(abs(p.x), {GOAL:.3}) - 0.55) * 3.4, 0.0, 1.0)", here(g.real), wild(0.53), wild(1.9), wild(5.3))
            }),
            v("ink", "four_of(step(2.5, what), sheet_by(at, vec2<f32>(1.0, 1.0), 0.0, gx, gy), vec4<f32>(0.0, 0.0, 0.0, 0.0))".into()),
        ];
        let color = format!(
            "mix(mix({}, {}, fbm(p * vec3<f32>(60.0, 1.0, 60.0), 3)), (0.92 + 0.16 * noise(p * vec3<f32>(0.9, 1.0, 0.5))) * (0.80 + 0.40 * fbm(p * vec3<f32>(34.0, 1.0, 34.0), 3)) * (1.0 - 0.20 * ink.a) * mix(mix({}, {}, abs({} - {})), ink.rgb, ink.a), max(1.0 - grown(w), @{:.2}) * (1.0 - 0.50 * bare * (1.0 - ink.a)))",
            hex(soil[0]), hex(soil[1]), hex(g.greens[0]), hex(g.greens[1]), stripes(c.a, c.rings, c.wave), stripes(c.b, 0.0, c.wave), if g.real { 0.25 } else { 0.55 },
        );
        (vars, color)
    }
    pub fn club(&self) -> usize {
        self.club
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Any ground at all.
    fn some(seed: u64) -> Ground {
        let mut r = Rng::stream(seed, "a ground");
        let mut k = |n: usize| (r.next_u64() % n as u64) as u8;
        let mut g = Ground::first(k(32), seed);
        g.real = k(2) == 0;
        g.greens = [[k(255), k(255), k(255)], [k(255), k(255), k(255)]];
        (g.cut, g.lines, g.rim) = (k(PATTERNS), [k(255), k(255), k(255)], [k(255), k(255), k(255)]);
        (g.numbers, g.arrows, g.style, g.large) = (k(2) == 0, k(2) == 0, k(LETTERS), k(3));
        g.mid = match k(3) { 0 => Mid::Nothing, 1 => Mid::Logo, _ => Mid::Letters };
        g.zone.fill = k(FILLS.len());
        g.zone.says = match k(5) { 0 => Says::Nothing, 1 => Says::Name, 2 => Says::Town, 3 => Says::Letters, _ => Says::Words("ANYTHING AT ALL".into()) };
        (g.zone.style, g.zone.logos, g.zone.mirrored) = (k(LETTERS), k(2) == 0, k(2) == 0);
        g
    }

    /// Whatever a ground looks like, the card draws it with the shader it has already: only numbers change. And it is kept as
    /// it is.
    #[test]
    fn one_shader_does_for_all_of_them() {
        let bare = |g: &Ground| {
            let (vars, color) = Laid { ground: g.clone(), club: 3, file: None, dots: Vec::new() }.turf();
            let all = vars.into_iter().map(|v| format!("{} = {}\n", v.0, v.1)).collect::<String>() + &color;
            // (What follows an `@` is a number.)
            let mut it = all.split('@');
            let mut out = it.next().unwrap_or_default().to_string();
            it.for_each(|s| out += &format!("@{}", s.trim_start_matches(|c: char| c.is_ascii_hexdigit() || "#.-".contains(c))));
            out
        };
        let first = bare(&Ground::first(0, 0));
        assert!(first.contains('@'));
        for i in 0..300 {
            let g = some(i);
            assert_eq!(bare(&g), first, "{g:?}");
            assert!(serde_json::from_str::<Ground>(&serde_json::to_string(&g).unwrap()).unwrap() == g);
        }
        // (And one from before there were any.)
        assert!(serde_json::from_str::<Ground>("{}").is_ok());
    }

    /// What is painted lies where it should: both end zones are read from the middle of the field, or both from the same side;
    /// where nothing is asked for, nothing is.
    #[test]
    fn it_is_painted_where_it_should_be() {
        crate::plug_in();
        let mut g = Ground::first(3, 1);
        (g.zone.says, g.zone.fill, g.numbers, g.mid) = (Says::Name, 0, true, Mid::Logo);
        let at = |l: &Laid, n: usize, side: f32, turned: f32| -> Vec<Option<[f32; 4]>> {
            (0..n * n).map(|i| {
                let (u, v) = ((i % n) as f32 / n as f32, (i / n) as f32 / n as f32);
                l.paint(side * (GOAL + 0.2 + u * (TEN - 0.4)), turned * (v - 0.5) * 2.0 * (WIDE - 0.5))
            }).collect()
        };
        g.zone.mirrored = true;
        let l = lays(3, g.clone());
        assert!(at(&l, 60, 1.0, 1.0) == at(&l, 60, -1.0, -1.0) && at(&l, 60, 1.0, 1.0) != at(&l, 60, -1.0, 1.0));
        assert!(at(&l, 60, 1.0, 1.0).iter().flatten().count() > 3000);
        // (The numbers stand where they do on any field, and are there on both sides of it.)
        let painted = |l: &Laid, x: f32, z: f32| (0..400).filter(|i| l.paint(x - 2.0 + (i % 20) as f32 * 0.2, z - 1.0 + (i / 20) as f32 * 0.1).is_some()).count();
        for ten in -4..=4 {
            for s in [-1.0, 1.0] {
                assert!(painted(&l, ten as f32 * TEN, s * ROW) > 60, "{ten} {s}");
            }
        }
        assert!(painted(&l, 0.0, 0.0) > 60 && painted(&l, 0.5 * TEN, ROW) == 0);
        g.zone.mirrored = false;
        let same = lays(3, g.clone());
        assert!(at(&same, 60, 1.0, 1.0) != at(&same, 60, -1.0, -1.0));
        // (Read from one side: what is at the back of one is at the front of the other.)
        let back = |x: f32, z: f32| (same.paint(GOAL + x, z), same.paint(-LONG + x, z));
        assert!((1..80).all(|i| { let (a, b) = back(i as f32 * 0.11, (i as f32 * 0.37).sin() * 20.0); a == b }));
        (g.zone.says, g.zone.fill, g.zone.logos, g.numbers, g.mid) = (Says::Nothing, 7, false, false, Mid::Nothing);
        let none = lays(3, g);
        assert!((0..4000).all(|i| none.paint((i % 80) as f32 * 1.3 - 52.0, (i / 80) as f32 - 25.0).is_none()));
    }
}
