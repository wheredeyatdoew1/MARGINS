//! The pilots: small bodies on long legs that open out like bells, large hands, wide heads with pointed chins, hair in
//! large shapes with sharp ends, all of it flat colour with a black line round it. Everything about them is a number in
//! the lists below ([`Look`]); a club only brings its three colours ([`Suit`]).
//! Metres; x is ahead, y up, +z their right.

use crate::clay::{Blade, Clay, End, Limb, Look as How, PLAIN, Raw, Rgb, Way, along, mix, outward, prism, skin, soft, turn_to};
use glam::{Quat, Vec2, Vec3};
use serde::{Deserialize, Serialize};
use std::f32::consts::TAU;

// What there is to choose from.
pub const BUILDS: [&str; 3] = ["slim", "regular", "stocky"];
pub const FACES: [&str; 4] = ["heart", "sharp", "round", "long"];
pub const HAIR: [&str; 28] = [
    "crop", "quiff", "bob", "shag", "puffs", "afro", "locs", "tail", "twins", "fin", "sweep", "long", "knot", "buzz",
    "fade", "flat top", "slick back", "waves", "cornrows", "spikes", "mullet", "curtains", "twists", "top knot", "frohawk", "side part", "mane", "bald",
];
/// How well each of them goes with somebody whose looks lean one way, and with the other ([`Lean`]): only for whoever is
/// drawn by chance. Nobody is told, and anybody can have any of them.
const HAIR_LEANS: [[u8; 2]; 28] = [
    [1, 3], [0, 3], [4, 0], [3, 1], [3, 0], [2, 2], [2, 2], [4, 0], [4, 0], [1, 2], [3, 0], [4, 0], [3, 0], [0, 3],
    [0, 4], [0, 2], [0, 4], [0, 3], [1, 2], [0, 3], [1, 2], [0, 3], [1, 3], [0, 2], [1, 2], [0, 3], [1, 2], [0, 1],
];
/// The same of outfits ([`CUTS`]; nobody who plays comes in the last two, but anybody can put them on).
const CUT_LEANS: [[u8; 2]; 8] = [[3, 2], [2, 3], [2, 4], [4, 0], [3, 0], [2, 3], [0, 0], [0, 0]];
/// Which way the looks of somebody drawn by chance lean: all of them one way, all of them the other, or each thing by
/// itself.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Lean {
    Fem,
    Masc,
    Mixed,
}
/// So many in a hundred whose looks all go with how they are spoken of.
pub const PLAIN_ONES: u64 = 85;
pub const DIPS: [&str; 4] = ["none", "tips", "streak", "both"];
pub const EYES: [&str; 5] = ["wide", "cat", "sleepy", "round", "hard"];
pub const BROWS: [&str; 4] = ["thin", "bold", "sharp", "short"];
pub const LASHES: [&str; 4] = ["none", "wing", "spikes", "doll"];
pub const WEAR: [&str; 4] = ["none", "round", "square", "shades"];
pub const FRECKLES: [&str; 3] = ["none", "few", "many"];
pub const LIPS: [&str; 5] = ["none", "coral", "red", "plum", "black"];
pub const MARKS: [&str; 6] = ["none", "mole", "star", "scar", "stripes", "patch"];
pub const EARS: [&str; 4] = ["none", "studs", "hoops", "drops"];
pub const CUTS: [&str; 8] = ["flight", "racer", "varsity", "skater", "cargo", "coat", "polo", "suit and tie"];
/// Those of whoever works beside the field.
pub const POLO: u8 = 6;
pub const TIE: u8 = 7;
/// What somebody in the stands has on: a wide jersey over jeans (as a [`Look::cut`]; nobody who plays is given it).
pub const FAN: u8 = 200;
pub const BEARDS: [&str; 8] = ["none", "stubble", "mustache", "handlebar", "goatee", "chin strap", "full beard", "long beard"];
pub const GEAR: [&str; 4] = ["headset", "goggles", "clip", "none"];

const fn h(x: u32) -> Rgb {
    [(x >> 16) as u8, (x >> 8) as u8, x as u8]
}
pub const SKIN: [Rgb; 8] = [h(0xffe6d8), h(0xfbd2b4), h(0xf0b88e), h(0xd9976a), h(0xb87548), h(0x935735), h(0x74422c), h(0x573124)];
pub const TINT: [Rgb; 16] = [
    h(0x241d33), h(0x4b2a26), h(0x8a4526), h(0xd9782d), h(0xffcf3d), h(0xfff0b8), h(0xe9ecf7), h(0x8f94ad),
    h(0xe63950), h(0xff6fae), h(0xffb3d4), h(0x9b5be0), h(0x4a48c9), h(0x36a3f2), h(0x3fd6c0), h(0x7bd24a),
];
/// What gloves and earrings can be dyed.
pub const DYE: [Rgb; 15] = [
    h(0xfaf6ee), h(0xb9bccb), h(0x6d7183), h(0x231f2e), h(0xf0c04a), h(0xf07a2c), h(0xdd2f45), h(0xff7fb8), h(0x8f52d8), h(0x3b46c4), h(0x3b9df0), h(0x2fbfb0), h(0x2f9e5b), h(0xc0ea3c), h(0x7c4a2d),
];
pub fn dye(k: u8) -> Option<Rgb> {
    DYE.get((k as usize).wrapping_sub(1)).copied()
}
pub const EYE: [Rgb; 8] = [h(0x4fc3d6), h(0x3f7fe0), h(0x3fae62), h(0xb7d334), h(0xf2a531), h(0x9a5a34), h(0xe24658), h(0x9a66e6)];
pub const SHADE: [Rgb; 6] = [h(0xb7a6f2), h(0x7fc8f0), h(0xf59ac0), h(0xf4c04e), h(0x6a5aa8), h(0x57c7a0)];
pub const SHADOW: [&str; 7] = ["none", "lilac", "sky", "rose", "gold", "plum", "mint"];

const INK: Rgb = h(0x17111f);
const WHITE: Rgb = h(0xfaf6ee);
const DARK: Rgb = h(0x2a2438);
const STEEL: Rgb = h(0xb9bccb);

/// What a pilot looks like: numbers in the lists above. (`made`: which lists; the ones before had others.)
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct Look {
    pub made: u8,
    pub woman: bool,
    pub build: u8,
    pub face: u8,
    pub hair: u8,
    pub tint: u8,
    pub dip: u8,
    pub second: u8,
    pub eyes: u8,
    pub eye: u8,
    pub brow: u8,
    pub lash: u8,
    pub shadow: u8,
    pub lips: u8,
    pub freckles: u8,
    pub mark: u8,
    pub skin: u8,
    pub wear: u8,
    pub ears: u8,
    pub cut: u8,
    pub gear: u8,
    pub bare: bool,
    /// What colour the gloves and what is in the ears are ([`DYE`], counted from 1; 0: what they come in).
    pub glove: u8,
    pub metal: u8,
    pub beard: u8,
    /// How they stand when somebody looks ([`STANCES`], counted from 1; 0: as their temper has them).
    pub stance: u8,
    /// Faces of their own for what they feel ([`crate::faces::SLOTS`]).
    #[serde(skip_serializing_if = "none")]
    pub faces: [crate::faces::Own; 8],
}
fn none(f: &[crate::faces::Own; 8]) -> bool {
    f.iter().all(|f| f.on == 0)
}

/// Numbers out of a number, the same on every machine.
struct Dice(u64);
impl Dice {
    fn next(&mut self) -> u64 {
        self.0 = self.0.wrapping_add(0x9e37_79b9_7f4a_7c15);
        let mut z = self.0;
        z = (z ^ (z >> 30)).wrapping_mul(0xbf58_476d_1ce4_e5b9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94d0_49bb_1331_11eb);
        z ^ (z >> 31)
    }
    fn of(&mut self, n: usize) -> u8 {
        (self.next() % n as u64) as u8
    }
    /// Once in so many hundred.
    fn is(&mut self, percent: u64) -> bool {
        self.next() % 100 < percent
    }
    fn some(&mut self, percent: u64, n: usize) -> u8 {
        if self.is(percent) { 1 + self.of(n - 1) } else { 0 }
    }
    fn from(&mut self, list: &[u8]) -> u8 {
        list[self.of(list.len()) as usize]
    }
}

impl Look {
    /// Somebody's look, drawn from a number: most of them lean the way their body does.
    pub fn fresh(seed: u64, woman: bool, build: u8, skin: u8) -> Look {
        let lean = if !Dice(seed ^ 0x4c45_414e).is(PLAIN_ONES) { Lean::Mixed } else if woman { Lean::Fem } else { Lean::Masc };
        Look::drawn(seed, lean, woman, build, skin)
    }

    /// The same for somebody who leans this way.
    pub fn drawn(seed: u64, lean: Lean, woman: bool, build: u8, skin: u8) -> Look {
        let mut d = Dice(seed ^ 0x4d41_5247);
        // (For each thing anew where they are mixed: what goes with it is then drawn as for anybody who leans so.)
        let mut ways = Dice(seed ^ 0x4841_4952);
        let mut fem = || match lean { Lean::Fem => true, Lean::Masc => false, Lean::Mixed => ways.is(50) };
        let (f_hair, f_cut, f_face, f_paint, f_ears, f_beard) = (fem(), fem(), fem(), fem(), fem(), fem());
        let by = |d: &mut Dice, list: &[[u8; 2]], f: bool| -> u8 {
            let of = |l: &[u8; 2]| l[!f as usize] as u64;
            let mut u = d.next() % list.iter().map(of).sum::<u64>();
            list.iter().position(|l| { let w = of(l); if u < w { true } else { u -= w; false } }).unwrap_or(0) as u8
        };
        let hair = by(&mut d, &HAIR_LEANS, f_hair);
        // (Half of them have a colour that nobody is born with.)
        let tint = if d.is(48) { d.from(&[0, 0, 1, 1, 2, 3, 5]) } else { 4 + d.of(TINT.len() - 4) };
        let dip = if d.is(46) { 1 + d.of(3) } else { 0 };
        let mut second = 3 + d.of(TINT.len() - 3);
        if second == tint {
            second = if tint > 8 { 4 } else { 13 };
        }
        // (Darker skin, darker lips and so on is nobody's business here: everything goes with everything.)
        let hair_off = matches!(hair, 9 | 13 | 17 | 24 | 27);
        let beard = if f_beard || !d.is(46) { 0 } else { d.from(&[1, 1, 1, 1, 2, 2, 3, 4, 4, 4, 5, 5, 6, 6, 6, 7]) };
        Look {
            made: 1, woman, build, skin: skin % SKIN.len() as u8, face: if f_face { d.from(&[0, 0, 2, 3, 1]) } else { d.from(&[1, 1, 3, 2, 0]) },
            hair, tint, dip: if matches!(hair, 13 | 17) { dip & 1 } else { dip }, second,
            eyes: d.of(EYES.len()), eye: d.of(EYE.len()), brow: if f_face { d.from(&[0, 0, 2, 3]) } else { d.from(&[1, 1, 2, 3]) },
            lash: if f_paint { d.of(LASHES.len()) } else { d.some(4, LASHES.len()) }, shadow: if f_paint { d.some(62, SHADOW.len()) } else { d.some(3, SHADOW.len()) },
            lips: if f_paint && beard < 2 { d.some(56, LIPS.len()) } else { 0 }, freckles: d.some(20, FRECKLES.len()), mark: d.some(26, MARKS.len()), wear: d.some(24, WEAR.len()),
            ears: d.some(if f_ears { 60 } else { 24 }, EARS.len()), cut: by(&mut d, &CUT_LEANS, f_cut), gear: if hair_off { d.from(&[0, 0, 3]) } else { d.from(&[0, 0, 0, 1, 2, 3]) }, bare: d.is(36), beard, ..Look::default()
        }
    }

    /// Whom a club shows first: their number.
    pub fn star(club: usize) -> u32 {
        let own = CREW[&crate::stage::CLUBS[club % crate::stage::CLUBS.len()].id]["star"].as_u64();
        // (The first four after the heavy ones: whoever has the ball in their hands.)
        own.map_or_else(|| crate::forge::SQUADS[club % crate::stage::CLUBS.len()][2 + club * 7 % 5].0, |n| n as u32)
    }

    /// How those the clubs began with are spoken of ([`crate::league::names`]).
    pub fn says(club: usize, number: u32, woman: bool) -> &'static str {
        crate::league::names::spoken((club as u64) << 32 | number as u64, woman)
    }
    /// What one of them looks like: most go with that, and whoever is neither is a bit of everything.
    fn said(club: usize, number: u32, woman: bool, build: u8, skin: u8) -> Look {
        use crate::league::names;
        let seed = (club as u64) << 32 | number as u64;
        let plain = Dice(seed ^ 0x4c45_414e).is(PLAIN_ONES);
        let lean = match Look::says(club, number, woman) {
            names::SHE if plain && woman => Lean::Fem,
            names::HE if plain && !woman => Lean::Masc,
            _ => Lean::Mixed,
        };
        Look::drawn(seed, lean, woman, build, skin)
    }

    /// Those the clubs began with, by club and number (`robots/crew.json`: who they are; what they look like is drawn).
    pub fn regular(club: usize, number: u32) -> (Look, Option<u32>) {
        let m = &CREW[&crate::stage::CLUBS[club % crate::stage::CLUBS.len()].id]["men"][number.to_string()];
        if m.is_null() {
            // (Nobody has written down who they are: drawn, and always the same.)
            let mut d = Dice(((club as u64) << 32 | number as u64) ^ 0x57_4152);
            let (woman, build, skin) = (d.is(50), if number >= 50 { d.from(&[2, 2, 1]) } else { d.from(&[0, 0, 1, 1, 2]) }, d.of(SKIN.len()));
            return (Look::said(club, number, woman, build, skin), Some(d.of(4) as u32));
        }
        let build = BUILDS.iter().position(|b| m["build"] == **b).unwrap_or(1) as u8;
        let look = Look::said(club, number, m["body"] == "woman", build, m["skin"].as_u64().unwrap_or(3) as u8);
        (look, crate::temper::NAMES.iter().position(|t| m["temper"] == **t).map(|t| t as u32))
    }

    /// One from before there were these lists: somebody new with the same build and skin.
    pub fn renewed(self, seed: u64) -> Look {
        // (There was a fifth thing to wear on the nose once.)
        if self.made > 0 { Look { wear: if self.wear as usize >= WEAR.len() { 0 } else { self.wear }, ..self } } else { Look::fresh(seed, self.woman, self.build, [0, 1, 3, 4, 5, 6][self.skin as usize % 6]) }
    }
}

static CREW: std::sync::LazyLock<serde_json::Value> = std::sync::LazyLock::new(|| serde_json::from_str(include_str!("../robots/crew.json")).unwrap_or_default());

/// The three colours of a suit.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct Suit(pub [Rgb; 3]);

/// How somebody stands: in the cockpit, or like their temper ([`crate::temper::NAMES`]).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Stance {
    Sits,
    Stands(usize),
}

/// Which indices are what: (first, how many).
#[derive(Clone, Copy, Default, Debug)]
pub struct Part(pub [u32; 2]);

/// A pilot as one model: the body, the head without its face, the face, and what swings from the head by itself.
#[derive(Default)]
pub struct Figure {
    pub clay: Clay,
    pub body: [u32; 2],
    pub skull: [u32; 2],
    pub face: [u32; 2],
    pub swings: Vec<([u32; 2], Vec3)>,
    /// The locks of the hair, one by one.
    pub locks: Vec<[u32; 2]>,
    /// What is before their eyes, if anything.
    pub specs: [u32; 2],
    /// Where the head turns, and how it is held.
    pub neck: Vec3,
    pub held: Vec3,
    /// Which points belong to a limb and which triangles they are: what it is, and which one of them (a hand: how it is
    /// closed). For whoever moves it ([`crate::actor`]).
    pub limbs: Vec<(Of, u8, [u32; 2], [u32; 2])>,
}

/// What a part of a body belongs to: the right one (0) or the left one (1).
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Of {
    Arm(u8),
    Leg(u8),
    Hand(u8),
    Shoe(u8),
}

/// Where the joints are in some pose.
#[derive(Clone, Copy, Debug)]
pub struct Joints {
    pub hip: Vec3,
    pub pelvis: Quat,
    pub waist: Vec3,
    pub chest: Quat,
    pub neck: Vec3,
    /// Shoulder, elbow, wrist; hip, knee, ankle.
    pub arms: [[Vec3; 3]; 2],
    pub legs: [[Vec3; 3]; 2],
    /// Which way out elbows and knees go.
    pub poles: [[Vec3; 2]; 2],
}

/// The middle of the head over the neck, and half as high as the face's picture is.
pub const UP: f32 = 0.186;
/// How large the head is, of what it is drawn at here.
pub const SIZE: f32 = 0.93;
pub const HALF: f32 = 0.21;
/// The image: the faces' cells above, and the club's sign below them (shares of it).
pub const SIGN: [f32; 4] = [0.0, 0.8, 0.25, 0.2];

// ---- The head ----
// Wide and low: broad cheeks right down to a jaw that is nearly flat below, the face a plane with a small muzzle under
// it that comes forward, all of it well ahead of a thin neck. By height: how far it goes ahead, back and out.
const N: usize = 17;
const TOP: f32 = 0.207;
const LOW: f32 = -0.155;
const HIGH: [f32; N] = [LOW, -0.1525, -0.146, -0.132, -0.112, -0.088, -0.064, -0.042, -0.018, 0.030, 0.080, 0.120, 0.156, 0.183, 0.198, 0.205, TOP];
const FRONT: [f32; N] = [0.100, 0.128, 0.146, 0.158, 0.165, 0.168, 0.167, 0.165, 0.164, 0.164, 0.159, 0.144, 0.114, 0.070, 0.030, -0.004, -0.036];
const BACK: [f32; N] = [0.020, -0.022, -0.052, -0.080, -0.100, -0.114, -0.125, -0.134, -0.142, -0.155, -0.161, -0.155, -0.134, -0.106, -0.078, -0.054, -0.036];
/// The muzzle: how far ahead of the cheeks the middle is.
const SNOUT: [f32; N] = [-0.012, -0.006, 0.004, 0.013, 0.022, 0.026, 0.017, 0.005, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0];
const WIDE: [[f32; N]; 4] = [
    // A little narrower towards the chin.
    [0.012, 0.036, 0.066, 0.108, 0.150, 0.178, 0.190, 0.192, 0.191, 0.187, 0.176, 0.157, 0.124, 0.086, 0.053, 0.026, 0.001],
    // Square.
    [0.044, 0.084, 0.120, 0.154, 0.177, 0.188, 0.190, 0.189, 0.187, 0.183, 0.173, 0.155, 0.123, 0.086, 0.053, 0.026, 0.001],
    // Full cheeks.
    [0.022, 0.056, 0.094, 0.140, 0.177, 0.196, 0.202, 0.201, 0.198, 0.191, 0.178, 0.158, 0.125, 0.086, 0.053, 0.026, 0.001],
    // Narrower all over.
    [0.016, 0.044, 0.076, 0.116, 0.150, 0.170, 0.179, 0.180, 0.179, 0.176, 0.167, 0.150, 0.120, 0.084, 0.052, 0.026, 0.001],
];

#[derive(Clone, Copy)]
struct Head(u8, bool);

impl Head {
    fn row(self, list: &[f32; N], y: f32) -> f32 {
        let keys: [(f32, f32); N] = std::array::from_fn(|i| (HIGH[i], list[i]));
        soft(&keys, y)
    }
    /// A long face has its chin lower, a round one higher.
    fn tall(self) -> f32 {
        [1.0, 1.0, 0.95, 1.10][self.0 as usize % 4]
    }
    /// On the skin at a height, so many degrees round from the front (90: its right).
    fn at(self, y: f32, az: f32) -> Vec3 {
        let q = if y < 0.0 { y / self.tall() } else { y };
        let (f, b, w) = (self.row(&FRONT, q), self.row(&BACK, q), self.row(&WIDE[self.0 as usize % 4], q));
        // (A man's jaw is broader.)
        let w = if self.1 { w } else { w + 0.010 * (-((q + 0.125) / 0.035).powi(2)).exp() };
        let (s, c) = az.to_radians().sin_cos();
        let pw = |x: f32, e: f32| x.signum() * x.abs().powf(e);
        // (Flat in front, round behind.)
        let e = if c > 0.0 { 0.66 } else { 0.92 };
        let side = az.to_radians().sin().abs();
        let snout = self.row(&SNOUT, q) * (1.0 - (side / 0.92).powi(2)).max(0.0).powi(2) * if c > 0.0 { 1.0 } else { 0.0 };
        Vec3::new((f + b) * 0.5 + (f - b) * 0.5 * pw(c, e) + snout, y, w * pw(s, if c > 0.0 { 0.80 } else { 0.92 }))
    }
    /// Its skin all round at a height, seen from above.
    fn ring(self, y: f32) -> Vec<Vec2> {
        (0..48).map(|i| { let p = self.at(y, i as f32 * 7.5); Vec2::new(p.x, p.z) }).collect()
    }
    /// How far outside the skin a place is, measured level (below 0: inside), and which way out is.
    fn off(self, p: Vec3) -> (f32, Vec2) {
        let (ring, q) = (self.ring(p.y.clamp(LOW * self.tall(), TOP)), Vec2::new(p.x, p.z));
        let mut best = (f32::MAX, Vec2::X);
        for i in 0..ring.len() {
            let (a, b) = (ring[i], ring[(i + 1) % ring.len()]);
            let e = b - a;
            let near = a + e * ((q - a).dot(e) / e.length_squared().max(1e-12)).clamp(0.0, 1.0);
            let d = q.distance(near);
            if d < best.0 {
                // (The ring goes round from the front to its right.)
                best = (d, Vec2::new(e.y, -e.x).normalize_or(Vec2::X));
            }
        }
        let inside = (0..ring.len()).filter(|i| { let (a, b) = (ring[*i], ring[(*i + 1) % ring.len()]); (a.y > q.y) != (b.y > q.y) && q.x < a.x + (q.y - a.y) / (b.y - a.y) * (b.x - a.x) }).count() % 2 == 1;
        (if inside { -best.0 } else { best.0 }, best.1)
    }
    /// So many degrees round and up, `out` times as far from its middle as the skin.
    fn on(self, az: f32, el: f32, out: f32) -> Vec3 {
        let s = el.to_radians().sin();
        let p = self.at(s * if s > 0.0 { TOP } else { -LOW }, az);
        let m = Vec3::new(-0.006, 0.0, 0.0);
        m + (p - m) * out
    }
    fn raw(self, c: Rgb) -> Raw {
        // (Closer together where it curves most.)
        let ys: Vec<f32> = (0..=44).map(|i| { let k = i as f32 / 44.0; LOW + (TOP - LOW) * (0.5 - 0.5 * (k * TAU * 0.5).cos()) }).map(|y| if y < 0.0 { y * self.tall() } else { y }).collect();
        let rows: Vec<Vec<Vec3>> = ys.iter().map(|y| (0..60).map(|j| self.at(*y, j as f32 * 6.0)).collect()).collect();
        skin(&rows, true, [End::Flat; 2], false, &|_, _| c)
    }
}

/// What the hair is made with.
struct Hair<'a> {
    to: &'a mut Clay,
    head: Head,
    c: Rgb,
    /// Its second colour, whether the ends have it, and whether a lock has.
    dip: Rgb,
    ends: bool,
    streak: bool,
    how: How,
    /// Which triangles are its locks.
    locks: Vec<[u32; 2]>,
    skin: Rgb,
}

/// How far ahead glasses are, so far from the middle: clear of the muzzle of every head.
fn pane(z: f32) -> f32 {
    0.204 - 1.15 * z * z
}

struct Lock {
    way: Vec<Vec3>,
    wide: Vec<(f32, f32)>,
    thick: f32,
    ridge: f32,
    /// All of it in the second colour.
    dyed: bool,
    /// A little darker than the rest, to stand off from the lock beside it.
    dim: bool,
    /// Where the light lies on it: from, to (along), how far across, slanted by.
    light: Option<[f32; 4]>,
    /// Which way it looks, if not away from the head.
    up: Option<Vec3>,
}

fn lock(way: &[[f32; 3]], wide: f32, thick: f32) -> Lock {
    Lock { way: way.iter().map(|p| Vec3::from(*p)).collect(), wide: vec![(0.0, 0.72 * wide), (0.35, wide), (0.70, 0.66 * wide), (1.0, 0.0)], thick, ridge: 0.0, dyed: false, dim: false, light: None, up: None }
}

impl Lock {
    fn wide(mut self, w: &[(f32, f32)]) -> Self {
        self.wide = w.to_vec();
        self
    }
    fn ridge(mut self, r: f32) -> Self {
        self.ridge = r;
        self
    }
    fn dyed(mut self, d: bool) -> Self {
        self.dyed = d;
        self
    }
    fn lit(mut self, a: f32, b: f32, across: f32, slant: f32) -> Self {
        self.light = Some([a, b, across, slant]);
        self
    }
    fn up(mut self, u: [f32; 3]) -> Self {
        self.up = Some(Vec3::from(u).normalize());
        self
    }
    fn left(mut self) -> Self {
        self.way.iter_mut().for_each(|p| p.z = -p.z);
        self.ridge = -self.ridge;
        if let Some(u) = &mut self.up {
            u.z = -u.z;
        }
        self
    }
}

impl Hair<'_> {
    fn high(&self) -> Rgb {
        // (Dark hair gets a cool light, light hair a nearly white one.)
        let l = (self.c[0] as u32 * 3 + self.c[1] as u32 * 6 + self.c[2] as u32) / 10;
        if l < 70 { mix(self.c, h(0x8d86d8), 0.42) } else { mix(self.c, h(0xfffbe6), 0.62) }
    }

    fn put(&mut self, l: &Lock) {
        let mid = Vec3::new(-0.02, -0.02, 0.0);
        let way = Way(l.way.iter().map(|p| v(p.x, if p.y > 0.0 { p.y * 1.11 } else { p.y }, p.z)).collect());
        let wide = |t: f32| soft(&l.wide, t).max(0.0004);
        // (One of another colour lies a little over its neighbours: where both were equally thick they flickered.)
        let fat = l.thick * if l.dyed { 1.08 } else { 1.0 };
        let thick = |t: f32| fat * (0.55 + 0.45 * (t * TAU * 0.5).sin().max(0.0)) * (1.0 - 0.9 * t.powi(4));
        // Before the face it lies on the skin and never goes through it. (Glasses don't move it: it falls where it
        // falls, and they may go through it.)
        let first = way.clone();
        let up = |t: f32| l.up.unwrap_or_else(|| (first.at(t) - mid).normalize());
        let clears = |t: f32, p: Vec3| -> Vec3 {
            let v = { let w = first.goes(t); let u = up(t); w.cross((u - w * u.dot(w)).normalize_or(Vec3::Y)) } * wide(t);
            let hang = 0.55 * thick(t) + 0.005;
            let mut by = Vec3::ZERO;
            for k in [-1.0f32, -0.75, -0.5, -0.25, 0.0, 0.25, 0.5, 0.75, 1.0] {
                let q = p + v * k;
                if q.x < 0.0 || q.y > 0.105 || q.y < LOW * self.head.tall() {
                    continue;
                }
                let (d, out) = self.head.off(q);
                let on = ((0.105 - q.y) / 0.03).min(1.0) * (q.x / 0.04).min(1.0);
                let need = (hang - d).max(0.0) * on;
                if need > by.length() {
                    by = Vec3::new(out.x, 0.0, out.y) * need;
                }
            }
            p + by
        };
        let way = if l.up.is_none() {
            const N: usize = 14;
            let mut p: [Vec3; N + 1] = std::array::from_fn(|i| first.at(i as f32 / N as f32));
            for _ in 0..3 {
                let mut by: [Vec3; N + 1] = std::array::from_fn(|i| if i < 2 { Vec3::ZERO } else { clears(i as f32 / N as f32, p[i]) - p[i] });
                // (What is beside a place that gives way goes along with it: no kinks.)
                for _ in 0..4 {
                    let was = by;
                    for i in 1..=N {
                        for j in [i - 1, (i + 1).min(N)] {
                            let q = was[j] * 0.72;
                            if q.length() > by[i].length() {
                                by[i] = q;
                            }
                        }
                    }
                }
                p.iter_mut().zip(by).for_each(|(p, b)| *p += b);
            }
            Way(p.to_vec())
        } else {
            way
        };
        let from = self.to.len();
        let b = Blade { way, up: &up, wide: &wide, thick: &thick, ridge: l.ridge, rows: 17 };
        let (c, dip, ends) = (if l.dyed { self.dip } else { self.c }, self.dip, self.ends);
        let c = if l.dim { mix(c, h(0x5a2f6a), 0.15) } else { c };
        let deep = mix(c, h(0x2b1d4a), 0.28);
        let paint = move |t: f32, _x: f32| if ends { mix(c, dip, ((t - 0.42) / 0.45).clamp(0.0, 1.0)) } else { c };
        let how = How { ink: ink_of(c), ..self.how };
        self.to.add(&b.raw(&paint, Some(if ends { mix(deep, dip, 0.3) } else { deep })), how);
        self.locks.push([from, self.to.len() - from]);
        if let Some([a, e, x, slant]) = l.light {
            // Light lies on it as a cut diamond.
            let w = 0.34;
            let hi = if l.dyed { mix(c, [255; 3], 0.55) } else { self.high() };
            self.to.add(&b.patch(a, e, &|k| [x - w + slant * k, x + w * 0.2 + slant * k], hi), How { wide: 0.0, ..self.how });
        }
    }
    fn both(&mut self, l: impl Fn() -> Lock) {
        self.put(&l());
        self.put(&l().left());
    }

    /// Crescents that all start at one point over the forehead (degrees round, degrees up) and sweep out from it.
    /// Each: where it ends (degrees round, height, how far out), how wide, whether in the second colour.
    fn fan(&mut self, from: (f32, f32), full: f32, list: &[(f32, f32, f32, f32, bool)]) {
        for (i, (az, y, out, w, dyed)) in list.iter().enumerate() {
            let root = self.head.on(from.0, from.1, 1.07 + full + 0.012 * i as f32);
            let q = self.head.at(*y, *az);
            let tip = Vec3::new(q.x * out, *y, q.z * out);
            // (It bulges below the straight way, and turns up at the tip.)
            let a = |k: f32| from.0 + (az - from.0) * k;
            let high = |k: f32| root.y + (y - root.y) * k;
            let on = |k: f32, dy: f32, g: f32| { let p = self.head.at((high(k) + dy).clamp(LOW, TOP), a(k)); Vec3::new(p.x * g, high(k) + dy, p.z * g) };
            let lift = 0.012 * (i % 2) as f32;
            let way = vec![root, on(0.30, 0.004, 1.13 + lift + full), on(0.66, -0.022, 1.17 + lift + full * 1.6), tip];
            let mut l = lock(&[[0.0; 3]; 2], *w, 0.026).wide(&[(0.0, w * 0.34), (0.28, w * 0.86), (0.55, *w), (0.82, w * 0.58), (1.0, 0.0)]).dyed(*dyed).lit(0.30, 0.44, 0.05, 0.3);
            l.dim = i % 2 == 1;
            // (`put` lifts what is above the middle.)
            l.way = way.into_iter().map(|p| v(p.x, if p.y > 0.0 { p.y / 1.11 } else { p.y }, p.z)).collect();
            self.put(&l);
        }
    }

    /// Hair that lies on the head from the crown down to `edge` (degrees up, by degrees round), `thick` beyond the skin.
    fn cap(&mut self, c: Rgb, edge: &dyn Fn(f32) -> f32, thick: &dyn Fn(f32, f32) -> f32) {
        let n = 60;
        let ks = [0.0, 0.0, 0.05, 0.11, 0.18, 0.26, 0.35, 0.45, 0.55, 0.66, 0.77, 0.87, 0.95, 1.0];
        let rows: Vec<Vec<Vec3>> = ks.iter().enumerate().map(|(i, k)| (0..n).map(|j| {
            let a = j as f32 * 360.0 / n as f32;
            let s = if a > 180.0 { a - 360.0 } else { a };
            let e = edge(s);
            if i == 0 { self.head.on(a, e + 5.0, 0.95) } else { self.head.on(a, e + (88.0 - e) * k, 1.0 + thick(s, *k)) }
        }).collect()).collect();
        self.to.add(&skin(&rows, true, [End::Open, End::Flat], false, &|_, _| c), How { ink: ink_of(c), ..self.how });
    }
    /// A band of light on the cap: between two heights, zigzag, from so far round to so far.
    fn band(&mut self, a: f32, b: f32, el: f32, high: f32, teeth: f32, out: f32) {
        let n = 24;
        let rows: Vec<Vec<Vec3>> = (0..=n).map(|i| {
            let k = i as f32 / n as f32;
            let z = (k * teeth).fract();
            let z = if z < 0.5 { z * 2.0 } else { 2.0 - z * 2.0 } * high * 0.7;
            let fat = high * (1.0 - (2.0 * k - 1.0).powi(4));
            let az = a + (b - a) * k;
            vec![self.head.on(az, el + z, out), self.head.on(az, el + z + fat, out)]
        }).collect();
        let mut r = skin(&rows, false, [End::Open; 2], false, &|_, _| self.high());
        turn_to(&mut r, self.head.on((a + b) * 0.5, el, 1.0));
        self.to.add(&r, How { wide: 0.0, ..self.how });
    }
    /// Its colour with so much of the skin under it.
    fn shade(&self, k: f32) -> Rgb {
        mix(self.c, self.skin, k)
    }
    /// Sides that are shorter the lower they are.
    fn fade(&mut self) {
        let edge = |k: &'static [(f32, f32)]| move |s: f32| soft(k, s.abs());
        self.cap(self.shade(0.62), &edge(&[(0.0, 39.0), (38.0, 37.0), (50.0, 32.0), (58.0, 12.0), (78.0, 4.0), (100.0, -12.0), (140.0, -34.0), (180.0, -40.0)]), &|_, _| 0.016);
        self.cap(self.shade(0.36), &edge(&[(0.0, 40.0), (40.0, 37.5), (56.0, 30.0), (68.0, 16.0), (100.0, 4.0), (140.0, -10.0), (180.0, -16.0)]), &|_, _| 0.028);
        self.cap(self.shade(0.14), &edge(&[(0.0, 41.0), (40.0, 38.0), (58.0, 33.0), (74.0, 24.0), (100.0, 16.0), (140.0, 6.0), (180.0, 0.0)]), &|_, _| 0.042);
    }
    /// A line cut in on one side (1: its right): through these places (degrees round, degrees up).
    fn line(&mut self, side: f32, way: &[(f32, f32)], c: Rgb) {
        let rows: Vec<Vec<Vec3>> = (0..=12).map(|i| {
            let a = way[0].0 + (way[way.len() - 1].0 - way[0].0) * i as f32 / 12.0;
            let e = soft(way, a);
            vec![self.head.on(a * side, e, 1.10), self.head.on(a * side, e + 2.6, 1.10)]
        }).collect();
        let mut r = skin(&rows, false, [End::Open; 2], false, &|_, _| c);
        turn_to(&mut r, v(0.0, 0.4, side));
        self.to.add(&r, How { wide: 0.0, ..self.how });
    }
    fn ball(&mut self, at: Vec3, r: Vec3, c: Rgb) {
        self.to.add(&ball(at, r, c, 14), How { ink: ink_of(c), ..self.how });
    }
}

/// The line round hair and the like: a darker, stronger shade of its own colour.
fn ink_of(c: Rgb) -> Rgb {
    let l = (c[0] as u32 * 3 + c[1] as u32 * 6 + c[2] as u32) / 10;
    if l < 90 { return INK; }
    mix([(c[0] as f32 * 0.55) as u8, (c[1] as f32 * 0.38) as u8, (c[2] as f32 * 0.50) as u8], INK, 0.25)
}

fn ball(at: Vec3, r: Vec3, c: Rgb, n: usize) -> Raw {
    let rows: Vec<Vec<Vec3>> = (0..=n / 2).map(|i| {
        let (s, k) = ((i as f32 / (n / 2) as f32 - 0.5) * TAU * 0.5 * 0.985).sin_cos();
        (0..n).map(|j| { let (z, x) = (j as f32 / n as f32 * TAU).sin_cos(); at + r * Vec3::new(k * x, s, k * z) }).collect()
    }).collect();
    skin(&rows, true, [End::Flat; 2], false, &|_, _| c)
}

/// What grows on a face ([`BEARDS`]; stubble is drawn on it).
fn beard(o: &mut Hair, style: u8) {
    let t = o.head.tall();
    let c = o.c;
    // (Out from the skin at a height, so far round.)
    let on = |o: &Hair, y: f32, az: f32, k: f32| { let p = o.head.at(y, az); Vec3::new(p.x * k + 0.004, y, p.z * k) };
    let lip = |o: &mut Hair, curls: bool| {
        for side in [1.0f32, -1.0] {
            let mut way = vec![on(o, -0.0850, 0.0, 1.045), on(o, -0.0835, side * 9.0, 1.050), on(o, -0.0960, side * 19.0, 1.045)];
            way[0].z = side * 0.0015;
            if curls {
                way.extend([on(o, -0.0930, side * 27.0, 1.09), on(o, -0.0640, side * 31.0, 1.12)]);
            }
            let mut l = lock(&[[0.0; 3]; 2], 0.021, 0.013).wide(if curls { &[(0.0, 0.013), (0.25, 0.021), (0.55, 0.017), (0.8, 0.009), (1.0, 0.0)] } else { &[(0.0, 0.014), (0.45, 0.023), (0.8, 0.014), (1.0, 0.0)] });
            l.way = way;
            o.put(&l);
        }
    };
    // Along the jaw, from beside the ears to the chin; `top`: how high it begins, so far round.
    let jaw = |o: &mut Hair, top: &dyn Fn(f32) -> f32, thick: f32| {
        let low = LOW * t;
        let rows: Vec<Vec<Vec3>> = [(0.0, -0.25), (0.02, 1.0), (0.30, 1.10), (0.62, 1.12), (0.86, 1.0), (1.0, 0.85), (1.06, -0.25)].iter().map(|(k, much)| (0..=44).map(|i| {
            let az = -88.0 + 4.0 * i as f32;
            let y = top(az.abs()) + (low - top(az.abs())) * k;
            // (Thinner towards the ears.)
            let much = much * thick * soft(&[(0.0, 1.0), (60.0, 0.9), (80.0, 0.55), (88.0, 0.25)], az.abs());
            let p = o.head.at(y.max(low + 0.001), az);
            let out = Vec3::new(p.x, 0.0, p.z).normalize_or(Vec3::X);
            p + out * much - Vec3::Y * if *k > 0.8 { much * 0.8 } else { 0.0 }
        }).collect()).collect();
        let mut r = skin(&rows, false, [End::Open; 2], false, &|_, _| c);
        turn_to(&mut r, v(1.0, 0.0, 0.0));
        o.to.add(&r, How { ink: ink_of(c), ..o.how });
    };
    let tuft = |o: &mut Hair, az: f32, y: f32, long: f32, w: f32, k: f32| {
        let a = on(o, y, az, k);
        let b = Vec3::new(a.x * 0.98 + 0.012 * (k > 1.0) as u8 as f32, y - long * 0.55, a.z * 0.96);
        let e = Vec3::new(a.x * 0.80 + 0.010, y - long, a.z * 0.62);
        let mut l = lock(&[[0.0; 3]; 2], w, if k > 1.0 { 0.030 } else { 0.022 }).wide(&[(0.0, w * 0.8), (0.35, w), (0.7, w * 0.66), (1.0, 0.0)]);
        l.way = vec![a, b, e];
        l.up = Some(Vec3::new(a.x, 0.0, a.z).normalize_or(Vec3::X));
        o.put(&l);
    };
    let round_mouth = |a: f32| soft(&[(0.0, -0.134), (13.0, -0.134), (21.0, -0.108), (30.0, -0.082), (52.0, -0.066), (72.0, -0.030), (88.0, 0.010)], a);
    match style as usize % BEARDS.len() {
        2 => lip(o, false),
        3 => lip(o, true),
        4 => {
            lip(o, false);
            tuft(o, 0.0, -0.137, 0.072, 0.052, 1.02);
            tuft(o, 9.0, -0.139, 0.050, 0.034, 1.02);
            tuft(o, -9.0, -0.139, 0.050, 0.034, 1.02);
        }
        5 => jaw(o, &|a| soft(&[(0.0, -0.142), (24.0, -0.138), (40.0, -0.112), (60.0, -0.078), (76.0, -0.030), (88.0, 0.010)], a), 0.007),
        6 => {
            jaw(o, &round_mouth, 0.012);
            lip(o, false);
            for (az, long) in [(36.0f32, 0.046f32), (-36.0, 0.046), (18.0, 0.058), (-18.0, 0.058), (0.0, 0.070)] {
                tuft(o, az, LOW * t + 0.022, long, 0.056, 0.90);
            }
        }
        7 => {
            jaw(o, &round_mouth, 0.014);
            lip(o, true);
            for (az, long) in [(34.0f32, 0.085f32), (-34.0, 0.085), (17.0, 0.130), (-17.0, 0.130), (0.0, 0.170)] {
                tuft(o, az, LOW * t + 0.030, long, 0.064, 1.02);
            }
        }
        _ => {}
    }
}

fn hair(o: &mut Hair, style: u8) -> Vec<(u32, Vec3)> {
    let c = o.c;
    let half = |k: &'static [(f32, f32)]| move |s: f32| soft(k, s.abs());
    let mut swings: Vec<(u32, Vec3)> = Vec::new();
    let sides = mix(c, INK, 0.35);
    let streak = o.streak;
    if style == 255 {
        return swings;
    }
    match style as usize % HAIR.len() {
        // Short and chopped, thrown forward.
        0 => {
            o.cap(c, &half(&[(0.0, 44.0), (40.0, 38.0), (62.0, 18.0), (78.0, 6.0), (100.0, -8.0), (140.0, -34.0), (180.0, -40.0)]), &|_, k| 0.07 + 0.05 * k);
            for (z, y, w) in [(0.02, 0.0, 0.052), (-0.07, 0.004, 0.050), (0.105, 0.01, 0.046)] {
                o.put(&lock(&[[0.02, 0.200 + y, z * 0.7], [0.115, 0.190 + y, z * 0.9], [0.178, 0.125, z - 0.012], [0.186, 0.062, z - 0.045]], w, 0.030).lit(0.20, 0.42, 0.1, 0.2));
            }
            for (z, s) in [(0.0, 1.0), (0.075, 0.9), (-0.075, 0.9)] {
                o.put(&lock(&[[0.03, 0.185, z], [-0.05, 0.232 * s, z * 1.1], [-0.13, 0.222 * s, z * 1.25], [-0.215, 0.20 * s, z * 1.4]], 0.052, 0.034));
            }
            o.both(|| lock(&[[0.09, 0.12, 0.150], [0.115, 0.05, 0.182], [0.12, -0.01, 0.186], [0.125, -0.06, 0.172]], 0.030, 0.016));
            o.both(|| lock(&[[-0.10, 0.10, 0.150], [-0.17, 0.05, 0.130], [-0.20, -0.02, 0.105], [-0.235, -0.07, 0.10]], 0.048, 0.024));
        }
        // A wave of it over the forehead, the sides close.
        1 => {
            o.cap(sides, &half(&[(0.0, 40.0), (40.0, 35.0), (62.0, 14.0), (80.0, 4.0), (100.0, -10.0), (140.0, -36.0), (180.0, -42.0)]), &|_, _| 0.042);
            for (z, y, x, w, dyed) in [(0.092f32, -0.035f32, -0.025f32, 0.052f32, false), (-0.084, -0.022, -0.018, 0.052, streak), (0.008, 0.012, 0.012, 0.082, false)] {
                o.put(&lock(&[[0.120, 0.110, z * 0.72], [0.205 + x, 0.205 + y, z - 0.012], [0.172 + x, 0.312 + y, z - 0.034], [0.035 + x, 0.352 + y, z - 0.052], [-0.150 + x, 0.300 + y, z - 0.066]], w, 0.046).wide(&[(0.0, w * 0.62), (0.25, w * 1.0), (0.6, w * 0.92), (1.0, 0.0)]).dyed(dyed).lit(0.26, 0.42, 0.0, 0.35));
            }
            o.put(&lock(&[[0.125, 0.125, 0.062], [0.200, 0.128, 0.088], [0.222, 0.078, 0.104], [0.196, 0.040, 0.112]], 0.022, 0.012));
            for z in [0.05f32, -0.05, 0.0] {
                o.put(&lock(&[[0.0, 0.18, z], [-0.10, 0.225, z * 1.2], [-0.19, 0.17, z * 1.3], [-0.245, 0.085, z * 1.4]], 0.060, 0.034));
            }
        }
        // Cut to a line at the jaw, two points in front.
        2 => {
            o.cap(c, &|s| { let a = s.abs(); soft(&[(0.0, 26.0), (30.0, 24.0), (44.0, 14.0), (54.0, -18.0), (64.0, -34.0), (90.0, -38.0), (180.0, -40.0)], a) + if a < 34.0 { 12.0 } else { 0.0 } }, &|s, k| 0.12 + 0.05 * k + if s.abs() > 46.0 { 0.24 * (1.0 - k).powi(2) } else { 0.0 });
            o.both(|| lock(&[[0.055, 0.12, 0.172], [0.085, 0.02, 0.222], [0.098, -0.09, 0.232], [0.140, -0.215, 0.190]], 0.074, 0.030).wide(&[(0.0, 0.05), (0.5, 0.074), (0.82, 0.058), (1.0, 0.0)]).lit(0.30, 0.46, 0.0, 0.3));
            o.both(|| lock(&[[-0.06, 0.10, 0.185], [-0.075, 0.0, 0.232], [-0.085, -0.09, 0.238], [-0.055, -0.175, 0.215]], 0.082, 0.026).wide(&[(0.0, 0.06), (0.5, 0.082), (0.86, 0.070), (1.0, 0.012)]));
            o.put(&lock(&[[-0.155, 0.10, 0.0], [-0.21, 0.0, 0.0], [-0.225, -0.09, 0.0], [-0.20, -0.170, 0.0]], 0.13, 0.03).wide(&[(0.0, 0.09), (0.5, 0.135), (0.86, 0.12), (1.0, 0.03)]));
            o.fan((-34.0, 56.0), 0.11, &[(66.0, 0.050, 1.62, 0.046, false), (44.0, 0.044, 1.24, 0.044, streak), (18.0, 0.040, 1.16, 0.038, false), (-14.0, 0.044, 1.15, 0.032, false), (-62.0, 0.020, 1.20, 0.036, false)]);
        }
        // Layers that flip out.
        3 => {
            o.cap(c, &half(&[(0.0, 50.0), (24.0, 36.0), (46.0, 14.0), (62.0, -14.0), (90.0, -30.0), (180.0, -46.0)]), &|_, k| 0.09 + 0.06 * k);
            o.fan((10.0, 58.0), 0.04, &[(-74.0, 0.030, 1.50, 0.046, false), (-52.0, 0.052, 1.34, 0.044, false), (-24.0, 0.050, 1.18, 0.034, false), (72.0, 0.016, 1.40, 0.046, streak), (46.0, 0.044, 1.22, 0.040, false)]);
            o.both(|| lock(&[[0.02, 0.17, 0.135], [0.05, 0.06, 0.200], [0.055, -0.06, 0.205], [0.10, -0.150, 0.270]], 0.062, 0.030));
            o.both(|| lock(&[[-0.04, 0.17, 0.140], [-0.05, 0.03, 0.205], [-0.06, -0.12, 0.185], [-0.055, -0.225, 0.262]], 0.074, 0.032).dyed(streak));
            o.both(|| lock(&[[-0.10, 0.12, 0.10], [-0.175, 0.0, 0.130], [-0.165, -0.15, 0.110], [-0.215, -0.26, 0.165]], 0.080, 0.034));
            o.put(&lock(&[[-0.15, 0.10, 0.0], [-0.215, -0.02, 0.0], [-0.185, -0.17, 0.0], [-0.245, -0.285, 0.0]], 0.085, 0.034));
            for (z, y) in [(0.0, 0.262), (0.09, 0.235), (-0.09, 0.235)] {
                o.put(&lock(&[[0.07, 0.195, z * 0.6], [-0.03, y, z], [-0.14, y - 0.025, z * 1.3], [-0.235, y - 0.03, z * 1.7]], 0.060, 0.036));
            }
        }
        // Two round puffs, a parting between them.
        4 => {
            o.cap(c, &|s| { let a = s.abs(); soft(&[(0.0, 40.0), (40.0, 33.0), (62.0, 12.0), (90.0, -4.0), (130.0, -30.0), (180.0, -40.0)], a) }, &|s, _| if s.abs() < 6.0 || s.abs() > 174.0 { 0.018 } else { 0.05 });
            for g in [1.0f32, -1.0] {
                let at = Vec3::new(-0.035, 0.205, g * 0.165);
                let d = if o.ends { o.dip } else { c };
                o.ball(at, Vec3::new(0.108, 0.104, 0.108), c);
                for i in 0..9 {
                    let (s, k) = (i as f32 * TAU / 9.0).sin_cos();
                    o.ball(at + Vec3::new(0.060 * k, 0.034 + 0.030 * (i % 2) as f32, 0.060 * s + g * 0.026), Vec3::splat(0.052 + 0.007 * (i % 3) as f32), if i % 2 == 0 { d } else { c });
                }
                o.to.add(&ring_at(Vec3::new(-0.015, 0.135, g * 0.118), Vec3::new(-0.1, 0.55, g * 0.62), 0.052, 0.013, o.dip), How { ink: ink_of(o.dip), ..o.how });
            }
            o.both(|| lock(&[[0.125, 0.125, 0.075], [0.158, 0.085, 0.108], [0.142, 0.040, 0.140], [0.148, 0.020, 0.128]], 0.014, 0.006));
        }
        // Large and round, with a parting cut in.
        5 => {
            let r = |az: f32, k: f32| 0.46 + 0.10 * k + 0.018 * ((az / 360.0 * TAU * 9.0).sin() * (k * 9.0).sin());
            o.cap(c, &half(&[(0.0, 40.0), (38.0, 33.0), (58.0, 11.0), (80.0, -10.0), (110.0, -24.0), (150.0, -40.0), (180.0, -44.0)]), &move |s, k| r(s, k) * (0.62 + 0.38 * (k * 4.0).min(1.0)));
            o.band(18.0, 74.0, 46.0, 7.0, 2.0, 1.545);
            o.band(28.0, 58.0, 34.0, 5.0, 1.0, 1.545);
            if o.streak || o.ends { o.ball(Vec3::new(0.05, 0.175, -0.185), Vec3::new(0.095, 0.085, 0.085), o.dip); }
        }
        // Rolled locks to the shoulders, some with a ring.
        6 => {
            o.cap(c, &half(&[(0.0, 41.0), (40.0, 34.0), (62.0, 12.0), (90.0, -8.0), (180.0, -40.0)]), &|_, k| 0.07 + 0.05 * k);
            let first = o.to.len();
            let list: [(f32, f32, f32); 17] = [(38.0, 50.0, 0.20), (-30.0, 54.0, 0.16), (66.0, 40.0, 0.30), (-62.0, 42.0, 0.28), (84.0, 34.0, 0.36), (-84.0, 34.0, 0.37), (100.0, 40.0, 0.39), (-100.0, 40.0, 0.40), (118.0, 24.0, 0.40), (-118.0, 24.0, 0.40), (136.0, 38.0, 0.43), (-136.0, 38.0, 0.42), (152.0, 22.0, 0.40), (-152.0, 22.0, 0.41), (170.0, 40.0, 0.44), (-172.0, 28.0, 0.42), (-10.0, 62.0, 0.10)];
            for (i, (az, el, long)) in list.into_iter().enumerate() {
                let a = o.head.on(az, el, 1.10);
                let b = o.head.on(az, el - 30.0, 1.30);
                let out = Vec3::new(b.x, 0.0, b.z).normalize_or(Vec3::NEG_X);
                let front = az.abs() < 50.0;
                let low = a.y + 0.04 - long;
                let way = if front { vec![o.head.on(az, 74.0, 1.05), a * 1.06, b * 0.99, Vec3::new(b.x + 0.004, low, b.z * 1.35)] } else { vec![o.head.on(az, el + 26.0, 1.05), a * 1.04, b, Vec3::new(b.x, (b.y + low) * 0.5, b.z) + out * 0.012, Vec3::new(b.x, low, b.z) + out * 0.03] };
                let thick = |t: f32| [0.0215 * along(&[(0.0, 0.8), (0.3, 1.0), (0.9, 0.95), (1.0, 0.7)], t); 2];
                let l = Limb { way: Way(way), up: out, size: &thick, square: 1.0, rows: 12, cols: 8, ends: [End::Flat, End::Round] };
                let (own, dip, ends) = (if o.streak && i % 5 == 2 { o.dip } else { c }, o.dip, o.ends);
                o.to.add(&l.raw(true, &move |t, _| if ends && t > 0.72 { dip } else { own }), How { ink: ink_of(own), ..o.how });
                if i % 3 == 1 {
                    let t = 0.78;
                    o.to.add(&ring_at(l.way.at(t), l.way.goes(t), 0.0245, 0.009, h(0xf0c04a)), PLAIN);
                }
            }
            swings.push((first, Vec3::new(-0.02, 0.06, 0.0)));
        }
        // Slick, and a great curved tail from high up.
        7 => {
            o.cap(c, &half(&[(0.0, 41.0), (36.0, 34.0), (58.0, 14.0), (76.0, 0.0), (100.0, -12.0), (140.0, -32.0), (180.0, -36.0)]), &|_, k| 0.06 + 0.05 * k);
            o.band(-40.0, 40.0, 58.0, 6.0, 3.0, 1.115);
            o.to.add(&ring_at(Vec3::new(-0.105, 0.195, 0.0), Vec3::new(-0.6, 0.8, 0.0), 0.046, 0.022, o.dip), How { ink: ink_of(o.dip), ..o.how });
            let first = o.to.len();
            o.put(&lock(&[[-0.10, 0.19, 0.0], [-0.205, 0.315, 0.0], [-0.345, 0.225, 0.0], [-0.375, 0.0, 0.0], [-0.265, -0.225, 0.0]], 0.13, 0.075).wide(&[(0.0, 0.040), (0.25, 0.098), (0.55, 0.122), (0.80, 0.072), (1.0, 0.0)]).lit(0.28, 0.44, 0.1, -0.3));
            for g in [1.0f32, -1.0] {
                o.put(&lock(&[[-0.10, 0.19, g * 0.01], [-0.20, 0.285, g * 0.085], [-0.315, 0.175, g * 0.135], [-0.330, 0.0, g * 0.130], [-0.265, -0.13, g * 0.21]], 0.085, 0.05).wide(&[(0.0, 0.030), (0.3, 0.075), (0.6, 0.082), (1.0, 0.0)]).dyed(streak && g > 0.0));
            }
            swings.push((first, Vec3::new(-0.10, 0.19, 0.0)));
            o.both(|| lock(&[[0.10, 0.155, 0.085], [0.150, 0.075, 0.148], [0.142, -0.05, 0.196], [0.158, -0.195, 0.172]], 0.026, 0.014));
        }
        // Two tails that widen to a cut end.
        8 => {
            o.cap(c, &|s| { let a = s.abs(); soft(&[(0.0, 30.0), (30.0, 27.0), (48.0, 16.0), (62.0, -4.0), (90.0, -14.0), (140.0, -34.0), (180.0, -40.0)], a) + if a < 40.0 { 13.0 } else { 0.0 } }, &|_, k| 0.09 + 0.05 * k);
            o.fan((0.0, 58.0), 0.0, &[(-68.0, 0.030, 1.34, 0.040, false), (68.0, 0.030, 1.34, 0.040, false), (-42.0, 0.052, 1.24, 0.040, false), (42.0, 0.052, 1.24, 0.040, false), (-10.0, 0.022, 1.17, 0.036, streak)]);
            for g in [1.0f32, -1.0] {
                o.to.add(&ring_at(Vec3::new(-0.045, 0.085, g * 0.205), Vec3::new(-0.12, 0.10, g), 0.040, 0.020, o.dip), How { ink: ink_of(o.dip), ..o.how });
                let first = o.to.len();
                let tail = |spread: f32, long: f32, w: f32, x: f32| {
                    let l = lock(&[[-0.045, 0.085, 0.212], [-0.06 + x, 0.105, 0.300 + spread * 0.3], [-0.07 + x * 2.0, -0.06, 0.350 + spread], [-0.06 + x * 3.0, -0.06 - long, 0.335 + spread * 1.9]], w, 0.045).wide(&[(0.0, 0.030), (0.35, w * 0.72), (0.80, w), (0.93, w * 0.62), (1.0, 0.0)]);
                    if g < 0.0 { l.left() } else { l }
                };
                o.put(&tail(0.0, 0.34, 0.088, 0.0).lit(0.42, 0.56, 0.0, 0.3));
                o.put(&tail(0.05, 0.26, 0.070, -0.035));
                o.put(&tail(-0.045, 0.24, 0.066, 0.035).dyed(streak));
                swings.push((first, Vec3::new(-0.045, 0.085, g * 0.205)));
            }
            o.both(|| lock(&[[0.105, 0.10, 0.140], [0.128, 0.02, 0.186], [0.120, -0.08, 0.196], [0.138, -0.16, 0.172]], 0.026, 0.014));
        }
        // Fins from the forehead to the neck, the sides shaved.
        9 => {
            o.cap(sides, &half(&[(0.0, 42.0), (40.0, 35.0), (62.0, 14.0), (80.0, 2.0), (110.0, -14.0), (180.0, -42.0)]), &|_, _| 0.036);
            for (i, (x, y, lx, ly)) in [(0.105, 0.120, 0.26, 0.225), (0.055, 0.165, 0.175, 0.345), (-0.02, 0.185, 0.03, 0.402), (-0.095, 0.165, -0.125, 0.375), (-0.15, 0.10, -0.255, 0.27), (-0.155, 0.0, -0.30, 0.115), (-0.11, -0.085, -0.255, -0.035)].into_iter().enumerate() {
                let (a, b) = (Vec3::new(x, y, 0.0), Vec3::new(lx, ly, 0.0));
                let m = a.lerp(b, 0.5) + Vec3::new(-0.030, 0.018, 0.0);
                o.put(&lock(&[a.to_array(), m.to_array(), b.to_array()], 0.075, 0.034).wide(&[(0.0, 0.070), (0.4, 0.062), (1.0, 0.0)]).up([0.0, 0.0, 1.0]).dyed(streak && i % 2 == 1).lit(0.25, 0.5, 0.0, 0.3));
            }
        }
        // All of it over to one side, over one eye.
        10 => {
            o.cap(c, &|s| soft(&[(-180.0, -44.0), (-120.0, -38.0), (-90.0, -30.0), (-64.0, -10.0), (-40.0, 16.0), (0.0, 38.0), (30.0, 46.0), (56.0, 28.0), (78.0, 4.0), (110.0, -12.0), (150.0, -38.0), (180.0, -44.0)], s), &|_, k| 0.08 + 0.06 * k);
            o.put(&lock(&[[0.05, 0.205, 0.085], [0.150, 0.180, 0.010], [0.196, 0.080, -0.075], [0.170, -0.035, -0.135], [0.165, -0.150, -0.120]], 0.088, 0.036).wide(&[(0.0, 0.050), (0.3, 0.086), (0.62, 0.074), (0.85, 0.040), (1.0, 0.0)]).lit(0.22, 0.40, 0.0, 0.25));
            o.put(&lock(&[[0.00, 0.215, 0.05], [0.09, 0.205, -0.075], [0.120, 0.075, -0.180], [0.085, -0.075, -0.212], [0.115, -0.235, -0.190]], 0.088, 0.036).dyed(streak));
            o.put(&lock(&[[-0.05, 0.20, 0.0], [-0.02, 0.165, -0.150], [-0.02, 0.0, -0.215], [-0.035, -0.14, -0.200], [-0.01, -0.265, -0.225]], 0.090, 0.034));
            o.put(&lock(&[[0.08, 0.190, 0.09], [0.128, 0.150, 0.132], [0.125, 0.070, 0.176], [0.105, 0.0, 0.196]], 0.036, 0.018));
            for z in [-0.09f32, 0.0, 0.09] {
                o.put(&lock(&[[-0.10, 0.15, z], [-0.195, 0.03, z * 1.1], [-0.205, -0.10, z * 1.1], [-0.245, -0.205, z * 1.35]], 0.062, 0.030));
            }
        }
        // Long and wide, open like a coat, cut to points.
        11 => {
            o.cap(c, &half(&[(0.0, 60.0), (14.0, 42.0), (34.0, 24.0), (52.0, 0.0), (66.0, -30.0), (90.0, -46.0), (180.0, -52.0)]), &|_, k| 0.09 + 0.06 * k);
            o.both(|| lock(&[[0.030, 0.196, 0.004], [0.142, 0.140, 0.055], [0.176, 0.020, 0.136], [0.128, -0.110, 0.206], [0.150, -0.260, 0.190]], 0.052, 0.024).ridge(0.2).lit(0.12, 0.28, 0.0, 0.2));
            let first = o.to.len();
            for (i, (az, r, low, w)) in [(0.0f32, 0.30f32, -0.72f32, 0.10f32), (32.0, 0.31, -0.66, 0.10), (-32.0, 0.31, -0.68, 0.10), (62.0, 0.33, -0.76, 0.10), (-62.0, 0.33, -0.74, 0.10), (90.0, 0.32, -0.60, 0.086), (-90.0, 0.32, -0.62, 0.086)].into_iter().enumerate() {
                let (s, k) = az.to_radians().sin_cos();
                // (Each a little further out than the one beside it.)
                let o3 = |r: f32, y: f32| { let r = r + 0.0025 * (i % 3) as f32; [-0.02 - k * r, y, s * r] };
                o.put(&lock(&[o3(0.10, 0.175), o3(0.205, 0.05), o3(0.215, -0.18), o3(0.26, -0.44), o3(r, low)], w, 0.036).wide(&[(0.0, w * 0.6), (0.3, w * 0.95), (0.80, w * 1.15), (0.92, w * 0.72), (1.0, 0.0)]).dyed(streak && i == 3));
            }
            swings.push((first, Vec3::new(-0.05, 0.08, 0.0)));
        }
        // Up in a knot with two sticks through it.
        12 => {
            o.cap(c, &half(&[(0.0, 41.0), (36.0, 33.0), (58.0, 13.0), (80.0, 0.0), (110.0, -14.0), (150.0, -32.0), (180.0, -36.0)]), &|_, k| 0.06 + 0.06 * k);
            let at = Vec3::new(-0.055, 0.268, 0.0);
            o.ball(at, Vec3::new(0.082, 0.070, 0.082), c);
            for i in 0..5 {
                let (s, k) = (i as f32 * TAU / 5.0 + 0.3).sin_cos();
                let p = at + Vec3::new(k * 0.05, 0.012, s * 0.05);
                o.put(&lock(&[p.to_array(), (p + Vec3::new(k * 0.05, 0.045, s * 0.05)).to_array(), (p + Vec3::new(k * 0.115, 0.055, s * 0.115)).to_array()], 0.032, 0.018).dyed(streak && i == 1));
            }
            o.to.add(&ring_at(Vec3::new(-0.048, 0.215, 0.0), Vec3::Y, 0.060, 0.016, o.dip), How { ink: ink_of(o.dip), ..o.how });
            for g in [1.0f32, -1.0] {
                let d = Vec3::new(-0.25, 0.75, g).normalize();
                let one = |_: f32| [0.0075f32; 2];
                o.to.add(&Limb { way: Way(vec![at - d * 0.13, at + d * 0.165]), up: Vec3::X, size: &one, square: 0.7, rows: 4, cols: 6, ends: [End::Flat; 2] }.raw(true, &|t, _| if t > 0.66 { h(0xf0c04a) } else { DARK }), PLAIN);
            }
            o.both(|| lock(&[[0.112, 0.145, 0.055], [0.165, 0.080, 0.105], [0.155, -0.02, 0.150], [0.170, -0.120, 0.140]], 0.030, 0.015).lit(0.25, 0.45, 0.0, 0.2));
            o.put(&lock(&[[0.10, 0.165, 0.02], [0.178, 0.125, 0.012], [0.196, 0.070, -0.012], [0.190, 0.030, -0.03]], 0.026, 0.014));
        }
        // Shaved, with lines cut in.
        13 => {
            o.cap(c, &half(&[(0.0, 38.0), (34.0, 36.0), (48.0, 32.0), (58.0, 12.0), (78.0, 6.0), (100.0, -12.0), (140.0, -34.0), (180.0, -40.0)]), &|_, _| 0.036);
            let cut = if o.ends || o.streak { o.dip } else { mix(c, WHITE, 0.55) };
            for g in [1.0f32, -1.0] {
                for (a, e) in [(62.0, 26.0), (66.0, 18.0)] {
                    let rows: Vec<Vec<Vec3>> = (0..=8).map(|i| { let k = i as f32 / 8.0; let (az, el) = (g * (a + 62.0 * k), e + 12.0 * (1.0 - k * 1.7).abs()); vec![o.head.on(az, el, 1.046), o.head.on(az, el + 3.4, 1.046)] }).collect();
                    let mut r = skin(&rows, false, [End::Open; 2], false, &|_, _| cut);
                    turn_to(&mut r, Vec3::new(0.0, 0.2, g));
                    o.to.add(&r, How { wide: 0.0, ..o.how });
                }
            }
        }
        // Chopped short on top, the sides faded.
        14 => {
            o.fade();
            o.cap(c, &half(&[(0.0, 42.0), (40.0, 39.0), (58.0, 34.0), (90.0, 32.0), (140.0, 26.0), (180.0, 20.0)]), &|_, k| 0.075 + 0.05 * k);
            for (z, x, w) in [(0.0f32, 0.006f32, 0.040f32), (0.058, 0.0, 0.038), (-0.058, 0.0, 0.038), (0.106, -0.018, 0.032), (-0.106, -0.018, 0.032)] {
                o.put(&lock(&[[0.02, 0.188, z * 0.8], [0.108, 0.186, z * 0.95], [0.164 + x, 0.142, z], [0.178 + x, 0.098, z * 1.04 + 0.010]], w, 0.026).dyed(streak && z == 0.058).lit(0.24, 0.44, 0.05, 0.25));
            }
            for (z, x, y) in [(0.030f32, -0.02f32, 0.218f32), (-0.042, -0.05, 0.214), (0.078, -0.07, 0.196), (-0.086, -0.10, 0.186), (0.0, -0.12, 0.196)] {
                o.put(&lock(&[[x - 0.05, 0.176, z], [x + 0.02, y, z * 1.05], [x + 0.095, y - 0.012, z * 1.15]], 0.042, 0.026));
            }
        }
        // A block of it, cut level.
        15 => {
            o.fade();
            let foot = |a: f32| soft(&[(0.0, 0.142), (40.0, 0.134), (62.0, 0.112), (110.0, 0.100), (180.0, 0.082)], if a > 180.0 { 360.0 - a } else { a });
            let rows: Vec<Vec<Vec3>> = [(0.0f32, 0.96f32), (0.0, 1.05), (0.30, 1.15), (0.66, 1.20), (0.94, 1.21), (1.0, 1.15)].into_iter().map(|(k, g)| (0..60).map(|j| {
                let a = j as f32 * 6.0;
                let (y, p) = (foot(a), o.head.at(foot(a), a));
                // (Square to look at from above.)
                let sq = 1.0 + 0.07 * (a.to_radians() * 2.0).sin().abs() * k;
                Vec3::new((p.x + 0.01) * g * sq - 0.01, y + (0.292 + 0.12 * p.x - y) * k, p.z * g * sq)
            }).collect()).collect();
            let (own, dip, ends) = (c, o.dip, o.ends);
            o.to.add(&skin(&rows, true, [End::Open, End::Flat], false, &move |r, _| if ends && r > 0.70 { dip } else { own }), How { ink: ink_of(c), ..o.how });
            if streak { o.line(-1.0, &[(58.0, 30.0), (92.0, 26.0), (128.0, 12.0)], o.dip); }
        }
        // Long on top and combed straight back, shaved beside.
        16 => {
            o.fade();
            o.cap(c, &half(&[(0.0, 42.0), (40.0, 39.0), (58.0, 34.0), (90.0, 30.0), (140.0, 22.0), (180.0, 14.0)]), &|_, k| 0.06 + 0.05 * k);
            for (i, z) in [0.0f32, 0.052, -0.052, 0.098, -0.098].into_iter().enumerate() {
                let up = 0.030 - 1.6 * z * z;
                o.put(&lock(&[[0.120 - z.abs() * 0.25, 0.128, z * 0.86], [0.118 - z.abs() * 0.25, 0.208 + up, z], [-0.02, 0.236 + up, z * 1.12], [-0.155, 0.170 + up * 0.5, z * 1.10], [-0.215 + z.abs() * 0.2, 0.062, z * 0.95]], 0.044, 0.030).wide(&[(0.0, 0.030), (0.25, 0.044), (0.7, 0.044), (1.0, 0.0)]).dyed(streak && i == 1).lit(0.20, 0.42, 0.0, 0.2));
            }
            // (One that got away.)
            o.put(&lock(&[[0.118, 0.140, 0.040], [0.186, 0.176, 0.052], [0.214, 0.128, 0.062], [0.204, 0.078, 0.060]], 0.014, 0.008));
        }
        // Close to the head, brushed into rings.
        17 => {
            o.cap(o.shade(0.30), &half(&[(0.0, 39.0), (38.0, 37.0), (52.0, 32.0), (60.0, 12.0), (78.0, 5.0), (100.0, -10.0), (140.0, -34.0), (180.0, -40.0)]), &|_, _| 0.026);
            o.cap(c, &half(&[(0.0, 40.0), (40.0, 37.5), (56.0, 32.0), (68.0, 20.0), (100.0, 6.0), (140.0, -6.0), (180.0, -12.0)]), &|_, _| 0.044);
            let (hi, lo) = (if o.ends { o.dip } else { mix(c, o.high(), 0.55) }, 34.0f32);
            // (Rings round the crown, which lies a little behind the top.)
            for (n, el) in [80.0f32, 70.0, 60.0, 50.0, 40.0].into_iter().enumerate() {
                let rows: Vec<Vec<Vec3>> = (0..=72).map(|i| {
                    let a = i as f32 * 5.0;
                    let e = (el + 1.6 * (a.to_radians() * 9.0 + n as f32 * 1.3).sin()).max(if a > 60.0 && a < 300.0 { 0.0 } else { lo });
                    let e = e - if a > 90.0 && a < 270.0 { (80.0 - el) * 0.55 * -(a.to_radians().cos()) } else { 0.0 };
                    vec![o.head.on(a, e, 1.053), o.head.on(a, e + 2.6, 1.053)]
                }).collect();
                let mut r = skin(&rows, false, [End::Open; 2], false, &|_, _| hi);
                turn_to(&mut r, Vec3::Y);
                o.to.add(&r, How { wide: 0.0, ..o.how });
            }
        }
        // Braids laid on the head from the brow to the neck, and their ends.
        18 => {
            o.cap(o.shade(0.45), &half(&[(0.0, 40.0), (40.0, 36.0), (56.0, 26.0), (68.0, 8.0), (90.0, -4.0), (130.0, -26.0), (180.0, -34.0)]), &|_, _| 0.020);
            let first = o.to.len();
            for i in 0..7 {
                let k = (i as f32 - 3.0) / 3.0;
                let own = if o.streak && i % 3 == 1 { o.dip } else { c };
                let mut way: Vec<Vec3> = (0..=9).map(|j| {
                    // (Over the head in planes from front to back.)
                    let t = j as f32 / 9.0;
                    let ang = (38.0 - 6.0 * k.abs() * 2.0 + (196.0 - 38.0) * t).to_radians();
                    let z = k * 0.158 * (1.0 - 0.25 * (2.0 * t - 1.0).powi(2));
                    let r = (1.0 - (z / 0.205).powi(2)).max(0.05).sqrt();
                    let d = Vec3::new(ang.cos() * r * 0.190, ang.sin() * r * 0.215, z);
                    let az = d.z.atan2(d.x).to_degrees();
                    let el = (d.y / (d.x * d.x + d.z * d.z).sqrt().max(1e-3)).atan().to_degrees();
                    o.head.on(az, el, 1.045)
                }).collect();
                let e = way[way.len() - 1];
                let long = 0.12 + 0.05 * (1.0 - k.abs());
                way.push(e + v(-0.022, -long * 0.5, k * 0.012));
                way.push(e + v(-0.012, -long, k * 0.022));
                let (dip, ends) = (o.dip, o.ends);
                let thick = |t: f32| [0.0168 * (0.84 + 0.20 * (t * 46.0).sin().abs()) * if t > 0.97 { 0.7 } else { 1.0 }; 2];
                let l = Limb { way: Way(way), up: Vec3::Z, size: &thick, square: 1.0, rows: 64, cols: 8, ends: [End::Round; 2] };
                o.to.add(&l.raw(true, &move |t, _| if ends && t > 0.80 { dip } else { own }), How { ink: ink_of(own), ..o.how });
                if i % 2 == 0 {
                    let t = 0.95;
                    o.to.add(&ring_at(l.way.at(t), l.way.goes(t), 0.0205, 0.008, h(0xf0c04a)), PLAIN);
                }
            }
            let _ = first;
        }
        // Short, and up in all directions.
        19 => {
            o.cap(c, &half(&[(0.0, 43.0), (40.0, 37.0), (60.0, 20.0), (78.0, 6.0), (100.0, -8.0), (140.0, -34.0), (180.0, -40.0)]), &|_, k| 0.06 + 0.06 * k);
            let list: [(f32, f32, f32, f32); 21] = [(52.0, 58.0, 0.140, 0.046), (-52.0, 58.0, 0.140, 0.046), (88.0, 22.0, 0.095, 0.040), (-88.0, 22.0, 0.095, 0.040), (0.0, 52.0, 0.150, 0.046), (34.0, 50.0, 0.135, 0.044), (-34.0, 50.0, 0.140, 0.044), (70.0, 40.0, 0.120, 0.044), (-70.0, 40.0, 0.120, 0.044), (18.0, 74.0, 0.165, 0.048), (-24.0, 72.0, 0.158, 0.048), (100.0, 62.0, 0.150, 0.048), (-100.0, 62.0, 0.150, 0.048), (180.0, 76.0, 0.165, 0.050), (150.0, 48.0, 0.150, 0.048), (-150.0, 48.0, 0.150, 0.048), (110.0, 26.0, 0.115, 0.044), (-110.0, 26.0, 0.115, 0.044), (180.0, 34.0, 0.140, 0.050), (150.0, 8.0, 0.105, 0.044), (-150.0, 8.0, 0.105, 0.044)];
            for (i, (az, el, long, w)) in list.into_iter().enumerate() {
                let a = o.head.on(az, el, 0.99);
                let out = (a - v(-0.02, 0.0, 0.0)).normalize();
                // (All of them lean forward a little, and up.)
                let way = (out + v(0.18, 0.42, 0.0)).normalize();
                let side = way.cross(Vec3::X).normalize_or(Vec3::Z);
                let n = |p: Vec3| if p.y > 0.0 { v(p.x, p.y / 1.11, p.z) } else { p };
                o.put(&Lock { way: vec![n(a), n(a + out * long * 0.34 + way * 0.01), n(a + out * long * 0.34 + way * long * 0.62)], up: Some(way.cross(side).normalize()), ..lock(&[[0.0; 3]; 2], w, 0.060) }.wide(&[(0.0, w * 1.45), (0.35, w * 1.05), (1.0, 0.0)]).dyed(streak && i % 4 == 1).lit(0.22, 0.46, 0.0, 0.3));
            }
        }
        // Short in front, long behind.
        20 => {
            o.cap(c, &half(&[(0.0, 43.0), (40.0, 37.0), (60.0, 18.0), (78.0, 6.0), (98.0, -10.0), (130.0, -40.0), (180.0, -50.0)]), &|s, k| 0.05 + 0.06 * k + if s.abs() > 104.0 { 0.10 * (1.0 - k) } else { 0.0 });
            for (z, y, w) in [(0.0f32, 0.0f32, 0.044f32), (0.062, -0.004, 0.042), (-0.062, -0.004, 0.042), (0.110, -0.018, 0.034), (-0.110, -0.018, 0.034)] {
                o.put(&lock(&[[-0.02, 0.196 + y, z * 0.85], [0.085, 0.212 + y, z * 0.95], [0.156, 0.176 + y, z * 1.05], [0.190, 0.122 + y, z * 1.12]], w, 0.028).dyed(streak && z > 0.1).lit(0.26, 0.46, 0.0, 0.25));
            }
            for z in [0.045f32, -0.045] {
                o.put(&lock(&[[0.02, 0.190, z], [-0.08, 0.224, z * 1.1], [-0.17, 0.168, z * 1.3], [-0.225, 0.080, z * 1.3]], 0.056, 0.030));
            }
            for (z, long, x) in [(0.0f32, 0.31f32, 0.0f32), (0.066, 0.28, 0.010), (-0.066, 0.29, 0.010), (0.122, 0.23, 0.040), (-0.122, 0.24, 0.040)] {
                let k = o.ends;
                o.put(&lock(&[[-0.150 + x, 0.06, z * 0.9], [-0.196 + x, -0.05, z], [-0.172 + x, -0.05 - long * 0.5, z * 1.06], [-0.232 + x, -0.05 - long, z * 1.35]], 0.050, 0.028).dyed(k && z.abs() > 0.1));
            }
        }
        // Parted in the middle, hanging to the cheekbones on both sides.
        21 => {
            o.cap(c, &half(&[(0.0, 58.0), (12.0, 46.0), (32.0, 36.0), (56.0, 14.0), (76.0, -4.0), (100.0, -18.0), (140.0, -38.0), (180.0, -44.0)]), &|s, k| 0.07 + 0.06 * k - if s.abs() < 5.0 { 0.03 } else { 0.0 });
            o.both(|| lock(&[[0.050, 0.200, 0.006], [0.140, 0.196, 0.046], [0.192, 0.112, 0.112], [0.158, 0.020, 0.176], [0.142, -0.030, 0.184]], 0.050, 0.028).lit(0.22, 0.40, 0.0, 0.25));
            o.both(|| lock(&[[0.010, 0.206, 0.012], [0.080, 0.196, 0.098], [0.110, 0.092, 0.186], [0.080, -0.010, 0.212], [0.090, -0.062, 0.204]], 0.056, 0.028).dyed(streak));
            o.both(|| lock(&[[-0.04, 0.200, 0.02], [-0.02, 0.150, 0.150], [-0.03, 0.02, 0.206], [-0.05, -0.080, 0.190]], 0.066, 0.030));
            for z in [-0.085f32, 0.0, 0.085] {
                o.put(&lock(&[[-0.06, 0.190, z * 0.6], [-0.17, 0.10, z], [-0.205, -0.02, z * 1.1], [-0.200, -0.125, z * 1.15]], 0.064, 0.030));
            }
        }
        // Short twists on top, the sides faded.
        22 => {
            o.fade();
            o.cap(o.shade(0.10), &half(&[(0.0, 41.0), (40.0, 38.0), (58.0, 33.0), (90.0, 30.0), (140.0, 24.0), (180.0, 18.0)]), &|_, _| 0.06);
            let mut n = 0;
            for (el, count, long) in [(40.0f32, 17, 0.056f32), (54.0, 13, 0.066), (68.0, 9, 0.074), (82.0, 4, 0.078)] {
                for i in 0..count {
                    let az = (i as f32 + 0.5 * (n % 2) as f32) * 360.0 / count as f32;
                    let el = el - if az > 110.0 && az < 250.0 { 9.0 } else { 0.0 } + 3.0 * ((n * 7 % 5) as f32 - 2.0) * 0.5;
                    let a = o.head.on(az, el.max(41.0 - if (60.0..300.0).contains(&az) { 12.0 } else { 0.0 }), 1.0);
                    let out = (a - v(-0.02, 0.02, 0.0)).normalize();
                    let bow = v((n * 5 % 7) as f32 / 7.0 - 0.35, 0.55, (n * 3 % 5) as f32 / 5.0 - 0.4) * 0.5;
                    let own = if o.streak && n % 5 == 2 { o.dip } else { c };
                    let (dip, ends) = (o.dip, o.ends);
                    let thick = |t: f32| [0.0235 * (0.86 + 0.16 * (t * 12.0).sin().abs()) * (1.0 - 0.18 * t); 2];
                    let l = Limb { way: Way(vec![a, a + out * long * 0.55 + bow * 0.012, a + (out + bow * 0.55).normalize() * long * 1.12]), up: Vec3::X, size: &thick, square: 1.0, rows: 12, cols: 7, ends: [End::Flat, End::Round] };
                    o.to.add(&l.raw(true, &move |t, _| if ends && t > 0.55 { dip } else { own }), How { ink: ink_of(own), wide: 0.6, ..o.how });
                    n += 1;
                }
            }
        }
        // Shaved beside, the rest tied up behind the crown.
        23 => {
            o.fade();
            o.cap(c, &half(&[(0.0, 42.0), (40.0, 38.0), (58.0, 32.0), (90.0, 26.0), (140.0, 16.0), (180.0, 6.0)]), &|_, k| 0.06 + 0.045 * k);
            o.band(-34.0, 34.0, 56.0, 5.0, 3.0, 1.112);
            let at = v(-0.150, 0.222, 0.0);
            o.to.add(&ring_at(v(-0.112, 0.196, 0.0), v(-0.8, 0.62, 0.0), 0.040, 0.016, o.dip), How { ink: ink_of(o.dip), ..o.how });
            o.ball(at, v(0.058, 0.052, 0.060), if o.ends { mix(c, o.dip, 0.6) } else { c });
            for (dy, dz) in [(0.085f32, 0.030f32), (0.055, -0.060), (0.020, 0.070)] {
                o.put(&lock(&[[-0.150, 0.205, dz * 0.3], [-0.185, 0.205 + dy * 0.7, dz * 0.8], [-0.232, 0.190 + dy, dz * 1.3]], 0.024, 0.014).dyed(streak));
            }
            o.put(&lock(&[[0.112, 0.135, -0.030], [0.176, 0.150, -0.050], [0.200, 0.090, -0.074], [0.188, 0.030, -0.082]], 0.015, 0.008));
        }
        // A strip of curls from the brow to the neck.
        24 => {
            o.cap(o.shade(0.42), &half(&[(0.0, 39.0), (38.0, 36.0), (52.0, 31.0), (60.0, 12.0), (78.0, 5.0), (100.0, -10.0), (140.0, -34.0), (180.0, -40.0)]), &|_, _| 0.024);
            for i in 0..9 {
                let a = (36.0 + 20.5 * i as f32).to_radians();
                let (x, y) = (a.cos(), a.sin());
                let high = 1.0 + 0.16 * (1.0 - ((i as f32 - 3.2) / 5.8).powi(2));
                for (j, z) in [0.0f32, 0.052, -0.052].into_iter().enumerate() {
                    let r = if j == 0 { 0.060 } else { 0.046 };
                    let p = v(x * 0.170 * high - 0.004, (y * 0.226 * high).max(-0.16), z + 0.008 * ((i * 3 + j * 5) % 3) as f32 - 0.008);
                    let own = if (o.ends && j == 0) || (o.streak && i % 3 == 1) { o.dip } else { c };
                    o.ball(p, Vec3::splat(r + 0.004 * ((i + j) % 2) as f32), own);
                }
            }
        }
        // Neat, over to the left from a line on the right.
        25 => {
            o.cap(c, &|s| soft(&[(-180.0, -40.0), (-140.0, -34.0), (-100.0, -10.0), (-78.0, 6.0), (-60.0, 16.0), (-40.0, 37.0), (0.0, 42.0), (38.0, 40.0), (56.0, 26.0), (66.0, 12.0), (80.0, 5.0), (100.0, -10.0), (140.0, -34.0), (180.0, -40.0)], s), &|s, k| if s > 40.0 && s < 150.0 { 0.032 + 0.05 * k * k } else { 0.05 + 0.05 * k });
            for (i, (a, b, d, e, w)) in [([0.096, 0.150, 0.080], [0.138, 0.198, 0.045], [0.122, 0.196, -0.060], [0.080, 0.128, -0.166], 0.050f32), ([0.060, 0.176, 0.088], [0.095, 0.240, 0.030], [0.060, 0.226, -0.095], [0.020, 0.110, -0.196], 0.056), ([0.000, 0.186, 0.086], [0.020, 0.244, 0.020], [-0.020, 0.224, -0.105], [-0.050, 0.095, -0.196], 0.058), ([-0.060, 0.176, 0.080], [-0.070, 0.226, 0.010], [-0.095, 0.196, -0.100], [-0.120, 0.070, -0.168], 0.056)].into_iter().enumerate() {
                o.put(&lock(&[a, b, d, e], w, 0.030).wide(&[(0.0, w * 0.62), (0.3, w), (0.7, w * 0.86), (1.0, 0.0)]).dyed(streak && i == 1).lit(0.24, 0.44, 0.0, 0.25));
            }
            o.line(1.0, &[(40.0, 41.0), (70.0, 44.0), (112.0, 44.0)], mix(o.skin, c, 0.25));
            o.put(&lock(&[[-0.10, 0.17, 0.0], [-0.19, 0.12, 0.0], [-0.215, 0.03, 0.0], [-0.205, -0.05, 0.0]], 0.095, 0.022));
        }
        // Thick and swept back to the shoulders.
        26 => {
            o.cap(c, &half(&[(0.0, 44.0), (30.0, 38.0), (52.0, 22.0), (72.0, 0.0), (90.0, -22.0), (130.0, -46.0), (180.0, -52.0)]), &|_, k| 0.10 + 0.06 * k);
            for (z, y, x) in [(0.0f32, 0.050f32, 0.0f32), (0.060, 0.034, -0.006), (-0.060, 0.040, -0.006)] {
                o.put(&lock(&[[0.106, 0.130, z * 0.8], [0.128 + x, 0.186 + y * 0.6, z * 1.1], [0.010, 0.220 + y * 0.6, z * 1.5], [-0.150, 0.168 + y * 0.5, z * 1.7], [-0.240, 0.070, z * 1.9]], 0.060, 0.038).wide(&[(0.0, 0.032), (0.25, 0.060), (0.65, 0.058), (1.0, 0.0)]).dyed(streak && z > 0.0).lit(0.20, 0.38, 0.0, 0.3));
            }
            o.both(|| lock(&[[0.095, 0.125, 0.108], [0.080, 0.130, 0.196], [-0.03, 0.06, 0.250], [-0.09, -0.08, 0.236], [-0.150, -0.215, 0.270]], 0.062, 0.034));
            o.both(|| lock(&[[0.010, 0.160, 0.120], [-0.06, 0.10, 0.210], [-0.13, -0.04, 0.205], [-0.155, -0.18, 0.180], [-0.215, -0.330, 0.215]], 0.070, 0.036));
            for (z, long) in [(0.0f32, 0.37f32), (0.080, 0.34), (-0.080, 0.35)] {
                o.put(&lock(&[[-0.10, 0.16, z], [-0.215, 0.04, z * 1.1], [-0.215, -0.13, z * 1.1], [-0.275, -long, z * 1.4]], 0.072, 0.036));
            }
        }
        // None: a light on it.
        _ => {
            let hi = mix(o.skin, [255; 3], 0.55);
            let mut r = skin(&[(52.0f32, 0.0f32), (60.0, 1.0)].map(|(el, k)| (0..=8).map(|i| o.head.on(-46.0 + 6.0 * i as f32, el + 3.0 * (i as f32 / 8.0 * TAU * 0.5).sin() * (2.0 * k - 1.0), 1.014)).collect::<Vec<_>>()), false, [End::Open; 2], false, &|_, _| hi);
            turn_to(&mut r, v(0.5, 1.0, 0.0));
            o.to.add(&r, How { wide: 0.0, ..o.how });
        }
    }
    swings
}

/// A flat ring round an axis.
fn ring_at(at: Vec3, axis: Vec3, r: f32, high: f32, c: Rgb) -> Raw {
    let w = axis.normalize();
    let one = |_: f32| [r, r];
    Limb { way: Way(vec![at - w * high, at + w * high]), up: w.any_orthonormal_vector(), size: &one, square: 1.0, rows: 2, cols: 16, ends: [End::Flat; 2] }.raw(false, &|_, _| c)
}

/// A ring of wire.
fn hoop(ring: &[Vec3], r: f32, c: Rgb) -> Raw {
    let (m, n) = (ring.len(), 6);
    let mid = ring.iter().sum::<Vec3>() / m as f32;
    let rows: Vec<Vec<Vec3>> = (0..=m).map(|i| {
        let i = i % m;
        let w = (ring[(i + 1) % m] - ring[(i + m - 1) % m]).normalize();
        let u = (ring[i] - mid - w * (ring[i] - mid).dot(w)).normalize();
        let v = w.cross(u);
        (0..n).map(|k| { let (s, q) = (k as f32 / n as f32 * TAU).sin_cos(); ring[i] + u * r * q + v * r * s }).collect()
    }).collect();
    skin(&rows, true, [End::Open; 2], false, &|_, _| c)
}

// ---- Bodies ----
#[derive(Clone, Copy)]
struct Spot {
    p: Vec3,
    q: Quat,
}
impl Spot {
    fn to(self, v: Vec3) -> Vec3 {
        self.p + self.q * v
    }
}

/// How a hand is held: how far each finger is bent (thumb first, 0 straight, 1 a fist) and how far they stand apart.
#[derive(Clone, Copy, PartialEq)]
pub struct Grip(pub [f32; 5], pub f32);
pub const LOOSE: Grip = Grip([0.25, 0.22, 0.30, 0.38, 0.46], 0.35);
pub const FIST: Grip = Grip([0.9, 1.0, 1.0, 1.0, 1.0], 0.0);
pub const POINT: Grip = Grip([0.75, 0.0, 1.0, 1.0, 1.0], 0.0);
pub const PEACE: Grip = Grip([0.95, 0.0, 0.0, 1.0, 1.0], 1.7);
pub const THUMB: Grip = Grip([0.0, 1.0, 1.0, 1.0, 1.0], 0.0);
pub const HOLD: Grip = Grip([0.55, 0.62, 0.62, 0.62, 0.62], 0.1);
/// Round a stick as thick as [`crate::dash::THICK`]: its middle is where [`crate::dash::held`] has it.
pub const STICK: Grip = Grip([0.45, 0.50, 0.52, 0.53, 0.53], 0.0);

/// Joints: hips, how the pelvis and the chest are turned (degrees: leans to its left, turns to its left, tips back), the
/// head the same way, ankles with how far the toes turn out, wrists, where elbows go, which way the fingers point and
/// where the back of the hand looks.
pub struct Pose {
    pub hip: Vec3,
    pub pelvis: [f32; 3],
    pub chest: [f32; 3],
    pub head: [f32; 3],
    pub feet: [(Vec3, f32); 2],
    /// How far a knee goes out sideways as it bends (below 0: in).
    pub knees: [f32; 2],
    pub hands: [(Vec3, Vec3, Vec3, Vec3, Grip); 2],
}

fn v(x: f32, y: f32, z: f32) -> Vec3 {
    Vec3::new(x, y, z)
}
fn turned(t: [f32; 3]) -> Quat {
    Quat::from_rotation_y(t[1].to_radians()) * Quat::from_rotation_z(t[2].to_radians()) * Quat::from_rotation_x(t[0].to_radians())
}

/// How somebody can stand when they are looked at: [`Stance::Stands`] of each number. The first four are what a temper
/// has by itself.
pub const STANCES: [&str; 15] = [
    "hand on the hip", "fists on the hips", "two fingers up", "at you", "ready",
    "arms crossed", "hands behind head", "flexing", "saluting", "thinking",
    "thumb up", "in the pockets", "double two", "fist up", "arms wide",
];
/// The one that is theirs.
pub fn stands(look: &Look, temper: u32) -> usize {
    if look.stance > 0 { (look.stance as usize - 1) % STANCES.len() } else { temper as usize % 4 }
}

pub fn pose(s: Stance) -> Pose {
    match s {
        // Weight on one leg, a hand on the hip.
        Stance::Stands(0) => Pose {
            hip: v(0.0, 0.795, -0.030), pelvis: [7.0, 0.0, 0.0], chest: [-6.0, 4.0, 2.0], head: [4.0, 6.0, 0.0],
            feet: [(v(0.045, 0.085, 0.185), 26.0), (v(-0.02, 0.085, -0.090), 14.0)],
            knees: [0.25; 2],
            hands: [(v(0.045, 0.760, 0.245), v(-0.4, 0.0, 1.0), v(0.15, -1.0, 0.18), v(0.1, 0.1, 1.0), LOOSE), (v(0.050, 0.862, -0.150), v(-0.35, 0.0, -1.0), v(0.55, -0.55, 0.62), v(0.45, 0.3, -0.8), HOLD)],
        },
        // Wide and square, fists on the hips.
        Stance::Stands(1) => Pose {
            hip: v(0.0, 0.775, 0.0), pelvis: [0.0, 0.0, 0.0], chest: [0.0, 0.0, 3.0], head: [0.0, 0.0, -4.0],
            feet: [(v(0.0, 0.085, 0.205), 22.0), (v(0.0, 0.085, -0.205), 22.0)],
            knees: [0.25; 2],
            hands: [(v(0.045, 0.845, 0.165), v(-0.25, 0.0, 1.0), v(0.5, -0.3, -0.75), v(0.55, 0.45, 0.70), FIST), (v(0.045, 0.845, -0.165), v(-0.25, 0.0, -1.0), v(0.5, -0.3, 0.75), v(0.55, 0.45, -0.70), FIST)],
        },
        // Two fingers up, the hip out.
        Stance::Stands(2) => Pose {
            hip: v(0.0, 0.795, 0.035), pelvis: [-9.0, 6.0, 0.0], chest: [8.0, 6.0, 2.0], head: [-9.0, 6.0, 3.0],
            feet: [(v(-0.02, 0.085, 0.085), 14.0), (v(0.070, 0.085, -0.200), 30.0)],
            knees: [0.25; 2],
            hands: [(v(0.170, 1.275, 0.300), v(-0.2, -0.5, 1.0), v(0.10, 1.0, 0.16), v(-1.0, 0.1, 0.15), PEACE), (v(0.045, 0.868, -0.140), v(-0.35, 0.0, -1.0), v(0.55, -0.55, 0.62), v(0.45, 0.3, -0.8), HOLD)],
        },
        // Straight at whoever looks: the weight on the right leg, the other one set aside from the knee down, fists low at
        // both sides.
        Stance::Stands(4) => Pose {
            hip: v(0.0, 0.778, 0.030), pelvis: [-7.0, 0.0, 0.0], chest: [5.0, 0.0, 2.0], head: [0.0, 0.0, 0.0],
            feet: [(v(-0.02, 0.085, 0.082), 12.0), (v(0.040, 0.085, -0.205), 34.0)],
            knees: [0.10, -0.75],
            hands: [(v(0.050, 0.800, 0.225), v(-0.8, 0.0, 0.35), v(0.12, -1.0, -0.20), v(0.35, -0.1, 1.0), FIST), (v(0.040, 0.795, -0.232), v(-0.5, 0.0, -1.0), v(0.10, -1.0, 0.15), v(0.25, 0.0, -1.0), FIST)],
        },
        // Arms crossed, chin up.
        Stance::Stands(5) => Pose {
            hip: v(0.0, 0.790, 0.018), pelvis: [-4.0, 0.0, 0.0], chest: [3.0, 0.0, 5.0], head: [-3.0, -5.0, 5.0],
            feet: [(v(-0.01, 0.085, 0.120), 16.0), (v(0.035, 0.085, -0.165), 28.0)],
            knees: [0.2; 2],
            hands: [(v(0.175, 0.985, -0.075), v(-0.35, -0.75, 1.0), v(0.10, 0.30, -1.0), v(1.0, 0.25, 0.10), HOLD), (v(0.150, 0.945, 0.085), v(-0.35, -0.75, -1.0), v(-0.10, 0.10, 1.0), v(1.0, 0.0, 0.15), LOOSE)],
        },
        // At their ease, both hands behind the head.
        Stance::Stands(6) => Pose {
            hip: v(0.02, 0.788, 0.030), pelvis: [-8.0, 0.0, 0.0], chest: [6.0, 0.0, 7.0], head: [-5.0, 6.0, 4.0],
            feet: [(v(-0.01, 0.085, 0.090), 14.0), (v(0.080, 0.085, -0.150), 32.0)],
            knees: [0.2, 0.4],
            hands: [1.0f32, -1.0].map(|s| (v(-0.150, 1.260, s * 0.120), v(0.10, 0.35, s), v(-0.25, 0.35, -s), v(-1.0, 0.1, s * 0.25), LOOSE)),
        },
        // One arm shows what it has.
        Stance::Stands(7) => Pose {
            hip: v(0.0, 0.785, -0.020), pelvis: [6.0, 8.0, 0.0], chest: [-9.0, 8.0, 4.0], head: [6.0, 14.0, 2.0],
            feet: [(v(0.050, 0.085, 0.175), 26.0), (v(-0.030, 0.085, -0.110), 20.0)],
            knees: [0.25; 2],
            hands: [(v(0.030, 1.275, 0.310), v(0.0, -0.25, 1.0), v(-0.10, 0.75, -0.65), v(-0.25, 0.60, 0.75), FIST), (v(0.045, 0.862, -0.150), v(-0.35, 0.0, -1.0), v(0.5, -0.4, 0.70), v(0.50, 0.4, -0.75), FIST)],
        },
        // Heels together, a hand at the brow.
        Stance::Stands(8) => Pose {
            hip: v(0.0, 0.802, 0.0), pelvis: [0.0; 3], chest: [0.0, 0.0, 3.0], head: [0.0, 0.0, 2.0],
            feet: [(v(0.0, 0.085, 0.062), 24.0), (v(0.0, 0.085, -0.062), 24.0)],
            knees: [0.0; 2],
            hands: [(v(0.120, 1.255, 0.300), v(-0.2, -0.25, 1.0), v(0.20, 0.72, -0.62), v(0.75, 0.45, 0.55), Grip([0.45, 0.0, 0.0, 0.0, 0.0], 0.0)), (v(0.020, 0.730, -0.205), v(-0.8, 0.0, -0.4), v(0.05, -1.0, 0.05), v(0.1, 0.0, -1.0), LOOSE)],
        },
        // A fist under the chin, the other arm under that one's elbow.
        Stance::Stands(9) => Pose {
            hip: v(0.0, 0.795, -0.025), pelvis: [6.0, 0.0, 0.0], chest: [-4.0, -4.0, 0.0], head: [7.0, -6.0, -3.0],
            feet: [(v(0.050, 0.085, 0.160), 24.0), (v(-0.015, 0.085, -0.095), 12.0)],
            knees: [0.25; 2],
            hands: [(v(0.200, 1.022, 0.085), v(0.10, -1.0, 0.45), v(0.12, 0.80, -0.45), v(0.85, 0.15, 0.40), FIST), (v(0.165, 0.880, 0.075), v(-0.35, -0.6, -1.0), v(0.10, 0.10, 1.0), v(0.55, -0.8, 0.10), LOOSE)],
        },
        // Well done.
        Stance::Stands(10) => Pose {
            hip: v(0.0, 0.795, 0.030), pelvis: [-8.0, 4.0, 0.0], chest: [6.0, 4.0, 3.0], head: [-8.0, 4.0, 2.0],
            feet: [(v(-0.015, 0.085, 0.085), 14.0), (v(0.060, 0.085, -0.180), 30.0)],
            knees: [0.25; 2],
            hands: [(v(0.330, 1.045, 0.190), v(-0.2, -1.0, 0.45), v(0.80, 0.05, -0.60), v(0.60, 0.0, 0.80), THUMB), (v(0.045, 0.868, -0.140), v(-0.35, 0.0, -1.0), v(0.55, -0.55, 0.62), v(0.45, 0.3, -0.8), HOLD)],
        },
        // Slouching, thumbs in the pockets.
        Stance::Stands(11) => Pose {
            hip: v(0.030, 0.780, -0.020), pelvis: [5.0, 0.0, 9.0], chest: [-3.0, 0.0, -11.0], head: [5.0, -6.0, 4.0],
            feet: [(v(0.040, 0.085, 0.150), 28.0), (v(0.0, 0.085, -0.105), 16.0)],
            knees: [0.3; 2],
            hands: [1.0f32, -1.0].map(|s| (v(0.030, 0.790, s * 0.205), v(-0.85, 0.1, s * 0.8), v(0.22, -1.0, -s * 0.06), v(0.15, 0.10, s), LOOSE)),
        },
        // Two fingers up, twice.
        Stance::Stands(12) => Pose {
            hip: v(0.0, 0.790, 0.030), pelvis: [-9.0, 0.0, 0.0], chest: [7.0, 0.0, 4.0], head: [-10.0, 0.0, 2.0],
            feet: [(v(-0.01, 0.085, 0.080), 6.0), (v(0.055, 0.085, -0.185), 26.0)],
            knees: [0.1, 0.0],
            hands: [1.0f32, -1.0].map(|s| (v(0.175, 1.235, s * 0.300), v(-0.2, -0.6, s), v(0.10, 1.0, s * 0.22), v(-1.0, 0.1, s * 0.15), PEACE)),
        },
        // Up with it.
        Stance::Stands(13) => Pose {
            hip: v(0.0, 0.788, 0.0), pelvis: [0.0, 6.0, 0.0], chest: [-6.0, 10.0, 5.0], head: [3.0, 10.0, 8.0],
            feet: [(v(0.040, 0.085, 0.165), 22.0), (v(-0.050, 0.085, -0.150), 24.0)],
            knees: [0.25; 2],
            hands: [(v(0.060, 1.420, 0.330), v(-0.3, -0.2, 1.0), v(0.05, 1.0, 0.10), v(-0.4, 0.1, 1.0), FIST), (v(0.045, 0.862, -0.150), v(-0.35, 0.0, -1.0), v(0.5, -0.4, 0.70), v(0.50, 0.4, -0.75), FIST)],
        },
        // All of it is theirs.
        Stance::Stands(14) => Pose {
            hip: v(0.0, 0.782, 0.0), pelvis: [0.0, 0.0, 3.0], chest: [0.0, 0.0, 8.0], head: [4.0, 0.0, 7.0],
            feet: [(v(0.020, 0.085, 0.170), 24.0), (v(0.020, 0.085, -0.170), 24.0)],
            knees: [0.25; 2],
            hands: [1.0f32, -1.0].map(|s| (v(0.110, 1.080, s * 0.430), v(-0.3, -1.0, s * 0.3), v(0.35, 0.10, s), v(0.10, -1.0, s * 0.2), Grip([0.05, 0.10, 0.10, 0.12, 0.16], 1.0))),
        },
        // Leaning in, a finger at whoever looks.
        Stance::Stands(_) => Pose {
            hip: v(-0.03, 0.770, 0.0), pelvis: [0.0, -10.0, -4.0], chest: [0.0, -14.0, -10.0], head: [3.0, 8.0, 8.0],
            feet: [(v(0.095, 0.085, 0.135), 12.0), (v(-0.095, 0.085, -0.165), 34.0)],
            knees: [0.25; 2],
            hands: [(v(0.370, 1.020, 0.170), v(-0.1, -0.7, 1.0), v(0.80, 0.22, 0.52), v(-0.1, 0.8, -0.35), POINT), (v(-0.030, 0.800, -0.265), v(-0.7, 0.2, -1.0), v(0.30, -0.95, 0.05), v(-0.2, 0.1, -1.0), FIST)],
        },
        Stance::Sits => Pose {
            hip: v(0.0, 0.795, 0.0), pelvis: [0.0; 3], chest: [0.0, 0.0, 0.0], head: [0.0; 3],
            feet: [(v(0.0, 0.085, 0.12), 0.0), (v(0.0, 0.085, -0.12), 0.0)],
            knees: [0.25; 2],
hands: [1.0f32, -1.0].map(|s| {
                // (Where the sticks of a cockpit are for whoever's neck is here.)
                let g = crate::dash::grip((s > 0.0) as usize, [0.0; 2]).0 - crate::dash::NECK + v(0.004, 1.145, 0.0);
                let h = crate::dash::held(g, Quat::IDENTITY, s, 0.0);
                (h[0], h[1], h[2], h[3], STICK)
            }),
        },
    }
}

/// The joint between two limbs of these lengths, towards `pole`. (Too far: straight.)
fn joint(a: Vec3, b: Vec3, la: f32, lb: f32, pole: Vec3) -> Vec3 {
    let d = b - a;
    let l = d.length().clamp((la - lb).abs() + 0.005, la + lb - 0.002);
    let w = d.normalize();
    let out = (pole - w * pole.dot(w)).normalize_or(w.any_orthonormal_vector());
    let t = (la * la + l * l - lb * lb) / (2.0 * l);
    a + w * t + out * (la * la - t * t).max(0.0).sqrt()
}

struct Trunk {
    line: Way,
    turn: [Quat; 2],
    deep: Vec<(f32, f32)>,
    wide: Vec<(f32, f32)>,
    front: Vec<(f32, f32)>,
}
impl Trunk {
    /// On the body: `t` from the crotch (0) over the waist (0.42) and the shoulders (0.88) to the neck (1), degrees
    /// round from the front, and so far off it.
    fn on(&self, t: f32, az: f32, out: f32) -> Vec3 {
        let q = self.turn[0].slerp(self.turn[1], ((t - 0.15) / 0.55).clamp(0.0, 1.0));
        let (s, c) = az.to_radians().sin_cos();
        let pw = |x: f32| x.signum() * x.abs().powf(0.86);
        self.line.at(t) + q * Vec3::new(soft(&self.front, t) + (soft(&self.deep, t) + out) * pw(c), 0.0, (soft(&self.wide, t) + out) * pw(s))
    }
    /// A garment: rows of (`t`, off the body), closed above and below, open in front by so many degrees each way.
    fn wrap(&self, rows: &[(f32, f32)], open: f32, hard: bool, paint: &dyn Fn(f32, f32) -> Rgb) -> Raw {
        let n = 40;
        let az = |j: usize| if open > 0.0 { open + (360.0 - 2.0 * open) * j as f32 / n as f32 } else { j as f32 * 360.0 / n as f32 };
        let cols = if open > 0.0 { n + 1 } else { n };
        let tt: Vec<f32> = rows.iter().map(|r| r.0).collect();
        let list: Vec<Vec<Vec3>> = rows.iter().map(|(t, d)| (0..cols).map(|j| self.on(*t, az(j), *d)).collect()).collect();
        let to = move |r: f32| { let x = r * (tt.len() - 1) as f32; let i = (x as usize).min(tt.len() - 2); tt[i] + (tt[i + 1] - tt[i]) * (x - i as f32) };
        let mut r = skin(&list, open <= 0.0, [End::Flat; 2], hard, &|r, c| paint(to(r), open + c * (360.0 - 2.0 * open)));
        if open > 0.0 {
            // (Its inner side.)
            let m = r.at.len() as u32;
            let inner: Vec<Vec3> = rows.iter().flat_map(|(t, d)| (0..cols).map(move |j| (t, d, j))).map(|(t, d, j)| self.on(*t, az(j), d - 0.007)).collect();
            r.at.extend(inner);
            let more: Vec<_> = r.tri.iter().map(|(t, c)| ([t[0] + m, t[2] + m, t[1] + m], c.map(|c| mix(c, INK, 0.45)))).collect();
            r.tri.extend(more);
            let edge = |a: u32, b: u32, r: &mut Raw, c: Rgb| r.tri.extend([([a, b, b + m], [c; 3]), ([a, b + m, a + m], [c; 3])]);
            for i in 0..rows.len() - 1 {
                let (a, b) = ((i * cols) as u32, ((i + 1) * cols) as u32);
                let c = paint(rows[i].0, open);
                edge(b, a, &mut r, c);
                edge(a + n as u32, b + n as u32, &mut r, c);
            }
            for j in 0..n as u32 {
                let top = ((rows.len() - 1) * cols) as u32;
                edge(j, j + 1, &mut r, paint(rows[0].0, 90.0));
                edge(top + j + 1, top + j, &mut r, paint(rows[rows.len() - 1].0, 90.0));
            }
        }
        r
    }
    /// A sign on it, so large; its places in the image are filled in.
    fn sign(&self, t: f32, az: f32, high: f32, wide: f32, out: f32, c: Rgb, uv: Option<[f32; 4]>) -> Raw {
        let n = 8;
        let rows: Vec<Vec<Vec3>> = (0..=n).map(|i| (0..=n).map(|j| self.on(t + high * (i as f32 / n as f32 - 0.5), az + wide * (j as f32 / n as f32 - 0.5), out)).collect()).collect();
        let mut r = skin(&rows, false, [End::Open; 2], false, &|_, _| c);
        let mid = self.on(t, az, 0.0) - self.line.at(t);
        turn_to(&mut r, mid);
        if let Some([x, y, w, h]) = uv {
            r.uv = (0..=n).flat_map(|i| (0..=n).map(move |j| Vec2::new(x + w * (1.0 - j as f32 / n as f32), y + h * (1.0 - i as f32 / n as f32)))).collect();
        }
        r
    }
}

const FLAT: How = How { wide: 0.0, ..PLAIN };

/// A hand on the end of an arm: `w` along the fingers, `u` its back, `side`: 1 the right one, on a wrist so thick.
#[allow(clippy::too_many_arguments)]
fn hand(to: &mut Clay, at: Vec3, w: Vec3, back: Vec3, side: f32, g: Grip, k: f32, wrist: f32, c: Rgb) {
    let w = w.normalize();
    let u = (back - w * back.dot(w)).normalize_or(w.any_orthonormal_vector());
    // Towards the thumb.
    let t = u.cross(w) * side;
    let skin = crate::hands::made(g, wrist / k);
    let turn = |p: Vec3| w * p.x + u * p.y + t * p.z;
    // (One of the two hands is the other in a mirror.)
    let swap = w.cross(u).dot(t) < 0.0;
    to.melted(skin.at.iter().zip(&skin.out).map(|(p, n)| (at + turn(*p) * k, turn(*n))), skin.tri.iter().map(|q| if swap { [q[0], q[2], q[1]] } else { *q }), c);
}

/// A shoe: `at` the ankle, turned out by `out` degrees; how high its sole is, and its colours (upper, sole, cap).
fn shoe(to: &mut Clay, at: Vec3, out: f32, side: f32, sole: f32, k: f32, c: [Rgb; 3], heel: bool) {
    let q = Quat::from_rotation_y(-(out * side).to_radians());
    let place = |p: Vec3| v(at.x, 0.0, at.z) + q * (p * v(k, 1.0, k));
    let xs = [-0.098f32, -0.090, -0.055, 0.0, 0.055, 0.105, 0.150, 0.180, 0.192];
    let wide = [0.024f32, 0.040, 0.054, 0.053, 0.060, 0.064, 0.052, 0.028, 0.008];
    let top = [0.070f32, 0.086, 0.094, 0.096, 0.082, 0.062, 0.046, 0.034, 0.024];
    let upper: Vec<Vec<Vec3>> = (0..9).map(|i| (0..14).map(|j| {
        let (s, z) = (j as f32 / 14.0 * TAU).sin_cos();
        let p = |x: f32| x.signum() * x.abs().powf(0.70);
        place(v(xs[i], sole + if s > 0.0 { top[i] * p(s) } else { 0.004 * s }, wide[i] * p(z)))
    }).collect()).collect();
    let mut r = skin(&upper, true, [End::Flat; 2], true, &|t, _| if t > 0.66 { c[2] } else { c[0] });
    outward(&mut r);
    to.add(&r, PLAIN);
    // The sole, cut away under the arch if it has a heel.
    let slab = |from: usize, till: usize, lo: f32| {
        let ring = |y: f32, more: f32| -> Vec<Vec3> {
            let right = (from..=till).map(|i| place(v(xs[i] + if i == from { -more } else if i == till { more } else { 0.0 }, y, wide[i] + more)));
            let left = (from..=till).rev().map(|i| place(v(xs[i] + if i == from { -more } else if i == till { more } else { 0.0 }, y, -wide[i] - more)));
            right.chain(left).collect()
        };
        prism(&ring(lo, 0.004), &ring(sole + 0.012, 0.007), c[1])
    };
    if heel {
        to.add(&slab(0, 2, 0.0), PLAIN);
        to.add(&slab(4, 8, 0.0), PLAIN);
        to.add(&slab(0, 8, sole * 0.62), PLAIN);
    } else {
        to.add(&slab(0, 8, 0.0), PLAIN);
    }
}

/// Everything about somebody, as one figure.
pub fn build(look: &Look, suit: &Suit, stance: Stance) -> Figure {
    let mut f = body(look, suit, &pose(stance), stance == Stance::Sits, true, &[]);
    head_of(look, suit, &mut f);
    f
}

/// Where a body of this look has its joints in a pose.
pub fn joints(look: &Look, p: &Pose) -> Joints {
    set(look, p).2
}
fn set(look: &Look, p: &Pose) -> (Trunk, Spot, Joints) {
    let g = [0.90f32, 1.0, 1.20][look.build as usize % 3];
    let w = look.woman;
    let pelvis = Spot { p: p.hip, q: turned(p.pelvis) };
    let chest_q = turned(p.chest);
    let waist = pelvis.to(v(0.0, 0.095, 0.0));
    let mid = waist + chest_q * v(0.004, 0.110, 0.0);
    let top = mid + chest_q * v(-0.004, 0.115, 0.0);
    let crotch = pelvis.to(v(0.0, -0.045, 0.0));
    let trunk = {
        let (deep, wide, front): ([f32; 7], [f32; 7], [f32; 7]) = if w {
            ([0.050, 0.082, 0.054, 0.076, 0.068, 0.050, 0.031], [0.055, 0.108, 0.062, 0.083, 0.088, 0.066, 0.032], [0.0, 0.0, 0.0, 0.012, 0.004, 0.0, 0.0])
        } else {
            ([0.050, 0.076, 0.064, 0.086, 0.080, 0.056, 0.036], [0.050, 0.094, 0.080, 0.112, 0.124, 0.090, 0.041], [0.0, 0.0, 0.0, 0.006, 0.004, 0.0, 0.0])
        };
        let ts = [0.0, 0.16, 0.42, 0.66, 0.80, 0.90, 1.0];
        let fat = [g, g, g.powf(1.25), g, g.powf(0.8), g.powf(0.7), 1.0];
        Trunk { line: Way(vec![crotch, pelvis.p, waist, mid, top]), turn: [pelvis.q, chest_q], deep: (0..7).map(|i| (ts[i], deep[i] * fat[i])).collect(), wide: (0..7).map(|i| (ts[i], wide[i] * fat[i])).collect(), front: (0..7).map(|i| (ts[i], front[i])).collect() }
    };
    let out_z = soft(&trunk.wide, 0.80);
    let legs: [[Vec3; 3]; 2] = std::array::from_fn(|i| {
        let s = if i == 0 { 1.0 } else { -1.0 };
        let hip = pelvis.to(v(0.0, -0.010, s * 0.052 * g.powf(0.6)));
        let foot = p.feet[i].0;
        [hip, joint(hip, foot, 0.355, 0.360, v(1.0, 0.0, s * p.knees[i])), foot]
    });
    let arms: [[Vec3; 3]; 2] = std::array::from_fn(|i| {
        let a = trunk.line.at(0.84) + chest_q * v(-0.004, 0.0, if i == 0 { 1.0 } else { -1.0 } * (out_z + 0.012));
        let (h, pole, ..) = p.hands[i];
        let e = joint(a, h, 0.180, 0.185, pole);
        let d = h - a;
        [a, e, if d.length() > 0.362 { a + d.normalize() * 0.362 } else { h }]
    });
    let neck = trunk.line.at(1.0) + v(0.004, 0.030, 0.0);
    let poles = std::array::from_fn(|i| [p.hands[i].1, v(1.0, 0.0, if i == 0 { 1.0 } else { -1.0 } * p.knees[i])]);
    let j = Joints { hip: pelvis.p, pelvis: pelvis.q, waist, chest: chest_q, neck, arms, legs, poles };
    (trunk, pelvis, j)
}

/// Everything below the head in some pose: that is quick enough to be done over for every picture. `sits`: in the cockpit,
/// where nobody sees their feet; `sign`: their club's is on their back; `grips`: their hands closed in
/// each of these ways, for whoever chooses later.
pub fn body(look: &Look, suit: &Suit, p: &Pose, sits: bool, sign: bool, grips: &[Grip]) -> Figure {
    let mut out = Figure::default();
    let [a, b, c] = suit.0;
    let skin_c = SKIN[look.skin as usize % SKIN.len()];
    let g = [0.90f32, 1.0, 1.20][look.build as usize % 3];
    let w = look.woman;
    let sit = sits;
    let to = &mut out.clay;
    let (trunk, pelvis, j) = set(look, p);
    let legs: [(Way, f32); 2] = std::array::from_fn(|i| {
        let s = if i == 0 { 1.0 } else { -1.0 };
        let [hip, knee, foot] = j.legs[i];
        // (Bowed a little back below the knee.)
        let cap = knee + v(0.006, 0.0, 0.0);
        (Way(vec![hip, hip.lerp(cap, 0.5) + v(0.006, 0.0, s * 0.008), cap, cap.lerp(foot, 0.5) + v(-0.010, 0.0, s * 0.006), foot]), p.feet[i].1)
    });
    let arms: [Way; 2] = j.arms.map(|[a, e, h]| Way(vec![a, a.lerp(e, 0.5), e, e.lerp(h, 0.5), h]));
    let limbs = std::cell::RefCell::new(Vec::new());
    let notes = |to: &Clay, of: Of, n: u8, from: [u32; 2]| limbs.borrow_mut().push((of, n, [from[0], to.points.len() as u32 - from[0]], [from[1], to.len() - from[1]]));
    let mark = |to: &Clay| [to.points.len() as u32, to.len()];
    let ra = if w { 0.0245 } else { 0.031 } * g.powf(0.8);
    let rl = if w { 1.0 } else { 0.97 } * g.powf(0.75);
    let neck_at = trunk.line.at(1.0);
    // ---- Skin ----
    let nk = if w { 0.025 } else { 0.033 };
    let neck_size = |_: f32| [nk; 2];
    let head_at = neck_at + v(0.004, 0.0, 0.0);
    to.add(&Limb { way: Way(vec![trunk.line.at(0.90), head_at + v(0.004, 0.075, 0.0)]), up: Vec3::X, size: &neck_size, square: 1.0, rows: 4, cols: 16, ends: [End::Flat; 2] }.raw(false, &|_, _| skin_c), PLAIN);
    let arm = |to: &mut Clay, i: usize, from: f32, till: f32, size: &dyn Fn(f32) -> f32, ends: [End; 2], hard: bool, paint: &dyn Fn(f32) -> Rgb| {
        let s = |t: f32| [size(t); 2];
        let l = Limb { way: arms[i].clone(), up: Vec3::X, size: &s, square: 1.0, rows: 0, cols: 14, ends };
        let n = 14;
        let ts: Vec<f32> = (0..=n).map(|k| from + (till - from) * k as f32 / n as f32).collect();
        let from = mark(to);
        to.add(&l.cut(&ts, hard, &|t, _| paint(t)), PLAIN);
        notes(to, Of::Arm(i as u8), 0, from);
    };
    // An arm by itself: thin, a little wider at the wrist.
    let bare = |t: f32| ra * along(&[(0.0, 1.10), (0.25, 0.98), (0.5, 0.92), (0.8, 1.06), (1.0, 1.10)], t);
    // (Under a glove it ends inside of it: two ends in one place flicker.)
    let till = if look.bare { 1.0 } else { 0.965 };
    let leg = |to: &mut Clay, i: usize, from: f32, till: f32, size: &dyn Fn(f32) -> f32, ends: [End; 2], paint: &dyn Fn(f32, f32) -> Rgb, rows: usize| {
        let s = |t: f32| [size(t) * 0.94, size(t)];
        let l = Limb { way: legs[i].0.clone(), up: Vec3::X, size: &s, square: 0.94, rows: 0, cols: 24, ends };
        let ts: Vec<f32> = (0..=rows).map(|k| from + (till - from) * k as f32 / rows as f32).collect();
        let from = mark(to);
        to.add(&l.cut(&ts, true, paint), PLAIN);
        notes(to, Of::Leg(i as u8), 0, from);
    };
    // A leg by itself: narrow at the knee, and wide again further down.
    let calf = |t: f32| rl * along(&[(0.0, 0.076), (0.25, 0.066), (0.48, 0.047), (0.62, 0.050), (0.80, 0.063), (1.0, 0.072)], t);
    let bell = |t: f32| rl * soft(&[(0.0, 0.080), (0.25, 0.071), (0.48, 0.053), (0.65, 0.066), (0.85, 0.100), (1.0, 0.128)], t);
    let stripes = |x: f32, n: f32| (x * n).fract() < 0.5;
    let dark = DARK;
    let cut = if look.cut == FAN { CUTS.len() } else { look.cut as usize % CUTS.len() };
    // ---- Clothes ----
    // Trunk rows from `t0` to `t1`, off the body by `d`, both ends rolled in.
    let rows = |t0: f32, t1: f32, d: f32, n: usize| -> Vec<(f32, f32)> {
        std::iter::once((t0 + 0.002, d - 0.010)).chain((0..=n).map(|i| (t0 + (t1 - t0) * i as f32 / n as f32, d))).chain([(t1 - 0.002, d - 0.012)]).collect()
    };
    let glove = if look.bare { skin_c } else { dye(look.glove).unwrap_or([WHITE, c, dark, c, dark, WHITE, dark, dark, skin_c][cut]) };
    let boots: [Rgb; 3];
    let (mut sole, mut heel) = (0.045f32, true);
    let sign = sign.then_some(SIGN);
    match cut {
        // A short jacket over high trousers that open wide.
        0 => {
            to.add(&trunk.wrap(&rows(0.0, 0.52, 0.007, 10), 0.0, false, &|_, _| a), PLAIN);
            for i in 0..2 {
                let s = if i == 0 { 1.0 } else { -1.0 };
                leg(to, i, 0.0, 1.0, &|t| bell(t), [End::Flat; 2], &|t, q| if ((q * 360.0) - if s > 0.0 { 68.0 } else { 292.0 }).abs() < 15.0 && t > 0.03 { b } else { a }, 26);
            }
            to.add(&trunk.wrap(&rows(0.40, 0.47, 0.013, 2), 0.0, false, &|_, _| dark), PLAIN);
            to.add(&trunk.sign(0.435, 0.0, 0.075, 44.0, 0.018, h(0xf0c04a), None), PLAIN);
            to.add(&trunk.wrap(&rows(0.50, 0.965, 0.004, 6), 0.0, false, &|_, _| WHITE), PLAIN);
            // The jacket: puffed, its hem gathered.
            let puff: Vec<(f32, f32)> = vec![(0.545, 0.012), (0.55, 0.020), (0.585, 0.022), (0.59, 0.026), (0.64, 0.040), (0.72, 0.036), (0.80, 0.024), (0.88, 0.018), (0.93, 0.014), (0.96, 0.012), (0.965, 0.004)];
            to.add(&trunk.wrap(&puff, 24.0, true, &|t, az| if t < 0.588 { if stripes(az / 9.0, 1.0) { c } else { mix(c, INK, 0.25) } } else { b }), PLAIN);
            for i in 0..2 {
                arm(to, i, 0.0, 0.93, &|t| ra * soft(&[(0.0, 1.50), (0.2, 1.72), (0.45, 1.50), (0.7, 1.62), (0.93, 1.40)], t) , [End::Round, End::Flat], true, &|_| b);
                arm(to, i, 0.90, 0.972, &|_| ra * 1.30, [End::Flat; 2], true, &|_| c);
                arm(to, i, 0.30, 0.39, &|t| ra * soft(&[(0.0, 1.50), (0.2, 1.72), (0.45, 1.50)], t) + 0.0025, [End::Flat; 2], true, &|_| WHITE);
            }
            collar(to, &trunk, 0.035, 0.050, 30.0, c);
            to.add(&trunk.sign(0.73, 180.0, 0.24, 96.0, 0.041, b, sign), FLAT);
            boots = [c, dark, c];
        }
        // One piece, white down the sides.
        1 => {
            let side = |az: f32| { let d = (az - 180.0).abs(); (62.0..118.0).contains(&d) };
            to.add(&trunk.wrap(&rows(0.0, 0.965, 0.008, 24), 0.0, true, &|t, az| if t > 0.80 { b } else if side(az) { WHITE } else { a }), PLAIN);
            for i in 0..2 {
                leg(to, i, 0.0, 1.0, &|t| bell(t) * if t > 0.5 { 0.94 } else { 1.0 }, [End::Flat; 2], &|t, q| {
                    let d = ((q * 360.0) - if i == 0 { 90.0 } else { 270.0 }).abs();
                    if t > 0.85 { b } else if t > 0.80 { WHITE } else if d < 32.0 { WHITE } else { a }
                }, 40);
                arm(to, i, 0.0, 0.97, &|t| ra * along(&[(0.0, 1.55), (0.3, 1.32), (0.5, 1.12), (0.97, 1.20)], t), [End::Round, End::Flat], true, &|t| if t < 0.24 { b } else if t < 0.29 { WHITE } else { a });
            }
            // A zip, a wide belt with a plate, and a high collar.
            to.add(&trunk.sign(0.68, 0.0, 0.46, 5.0, 0.0115, STEEL, None), FLAT);
            to.add(&trunk.wrap(&rows(0.375, 0.455, 0.016, 2), 0.0, false, &|_, _| c), PLAIN);
            to.add(&trunk.sign(0.415, 0.0, 0.105, 58.0, 0.020, STEEL, None), PLAIN);
            collar(to, &trunk, 0.026, 0.034, 8.0, b);
            to.add(&trunk.sign(0.70, 330.0, 0.13, 50.0, 0.0105, a, sign), FLAT);
            to.add(&trunk.sign(0.66, 180.0, 0.24, 110.0, 0.0105, a, sign), FLAT);
            boots = [WHITE, c, b];
        }
        // A wide jacket with pale sleeves, shorts, long striped socks.
        2 => {
            to.add(&trunk.wrap(&rows(0.0, 0.50, 0.010, 10), 0.0, false, &|_, _| dark), PLAIN);
            for i in 0..2 {
                leg(to, i, 0.03, 0.62, &calf, [End::Flat; 2], &|_, _| skin_c, 14);
                leg(to, i, 0.0, 0.36, &|t| calf(t) + 0.014 + 0.034 * t, [End::Flat; 2], &|t, _| if t > 0.325 { c } else { dark }, 11);
                leg(to, i, 0.55, 1.0, &|t| calf(t) + 0.004 + if t < 0.60 { 0.006 } else { 0.0 }, [End::Flat; 2], &|t, _| if (0.60..0.625).contains(&t) || (0.65..0.675).contains(&t) { a } else { WHITE }, 36);
            }
            to.add(&trunk.wrap(&rows(0.40, 0.965, 0.005, 6), 0.0, false, &|_, _| WHITE), PLAIN);
            let wide: Vec<(f32, f32)> = vec![(0.255, 0.014), (0.26, 0.026), (0.285, 0.028), (0.305, 0.028), (0.325, 0.028), (0.345, 0.028), (0.350, 0.034), (0.45, 0.056), (0.62, 0.042), (0.76, 0.030), (0.86, 0.022), (0.93, 0.016), (0.96, 0.013), (0.965, 0.004)];
            to.add(&trunk.wrap(&wide, 18.0, true, &|t, _| if t < 0.348 { if (0.285..0.305).contains(&t) || (0.325..0.345).contains(&t) { c } else { WHITE } } else { a }), PLAIN);
            for i in 0..2 {
                arm(to, i, 0.0, 0.92, &|t| ra * soft(&[(0.0, 1.62), (0.2, 1.88), (0.5, 1.70), (0.8, 1.85), (0.92, 1.55)], t), [End::Round, End::Flat], true, &|_| WHITE);
                arm(to, i, 0.89, 0.972, &|_| ra * 1.40, [End::Flat; 2], true, &|t| if (0.915..0.945).contains(&t) { c } else { a });
            }
            collar(to, &trunk, 0.030, 0.026, 22.0, WHITE);
            to.add(&trunk.sign(0.66, 38.0, 0.15, 44.0, 0.0405, a, sign), FLAT);
            to.add(&trunk.sign(0.63, 180.0, 0.28, 100.0, 0.0425, a, sign), FLAT);
            boots = [a, WHITE, WHITE];
            (sole, heel) = (0.036, false);
        }
        // A sleeveless top, a pleated skirt, stockings in rings.
        3 => {
            for i in 0..2 {
                leg(to, i, 0.05, 0.40, &|t| calf(t) * along(&[(0.0, 0.66), (0.22, 1.0)], t), [End::Flat; 2], &|_, _| skin_c, 10);
                leg(to, i, 0.33, 1.0, &|t| calf(t) + 0.004, [End::Flat; 2], &|t, _| if stripes(t - 0.33, 6.2) { dark } else { c }, 54);
                leg(to, i, 0.315, 0.345, &|t| calf(t) + 0.009, [End::Flat; 2], &|_, _| WHITE, 2);
            }
            // (The dress ends below the shoulders: what is over it is skin, right up to the neck.)
            to.add(&trunk.wrap(&rows(0.03, 0.965, 0.0015, 14), 0.0, false, &|_, _| skin_c), PLAIN);
            to.add(&trunk.wrap(&rows(0.0, 0.40, 0.004, 8), 0.0, false, &|_, _| dark), PLAIN);
            to.add(&trunk.wrap(&rows(0.36, 0.87, 0.006, 12), 0.0, true, &|t, az| if t > 0.83 { b } else if (az - 180.0).abs() > 150.0 { WHITE } else { a }), PLAIN);
            for i in 0..2 {
                arm(to, i, 0.0, till, &bare, [End::Round, End::Flat], false, &|_| skin_c);
                arm(to, i, 0.62, 0.95, &|t| bare(t) + 0.005 + 0.010 * (t - 0.62), [End::Flat; 2], true, &|t| if t < 0.66 { WHITE } else { b });
            }
            skirt(to, &trunk, &pelvis, 0.155, 0.085, 14, |k| if k > 0.82 { WHITE } else { a }, mix(a, INK, 0.4));
            to.add(&trunk.wrap(&rows(0.365, 0.435, 0.014, 2), 0.0, false, &|_, _| b), PLAIN);
            to.add(&trunk.sign(0.40, 0.0, 0.09, 50.0, 0.018, h(0xf0c04a), None), PLAIN);
            collar(to, &trunk, 0.020, 0.022, 20.0, b);
            to.add(&trunk.sign(0.64, 180.0, 0.22, 110.0, 0.0085, a, sign), FLAT);
            boots = [b, dark, b];
            sole = 0.055;
        }
        // A short top with straps, wide trousers with pockets.
        4 => {
            let baggy = |t: f32| rl * soft(&[(0.0, 0.086), (0.25, 0.088), (0.48, 0.080), (0.70, 0.096), (0.90, 0.108), (0.96, 0.092), (1.0, 0.070)], t);
            to.add(&trunk.wrap(&rows(0.03, 0.965, 0.0015, 14), 0.0, false, &|_, _| skin_c), PLAIN);
            to.add(&trunk.wrap(&rows(0.0, 0.36, 0.010, 8), 0.0, false, &|_, _| b), PLAIN);
            for i in 0..2 {
                let s = if i == 0 { 90.0 } else { 270.0 };
                leg(to, i, 0.0, 1.0, &baggy, [End::Flat; 2], &|t, _| if (0.50..0.525).contains(&t) { mix(b, INK, 0.45) } else { b }, 40);
                leg(to, i, 0.30, 0.44, &|t| baggy(t) + 0.004, [End::Open; 2], &|_, _| b, 1);
                let l = Limb { way: legs[i].0.clone(), up: Vec3::X, size: &|t| [baggy(t) * 0.94, baggy(t)], square: 0.94, rows: 0, cols: 24, ends: [End::Flat; 2] };
                let box_ = |t0: f32, t1: f32, d: f32, half: f32| -> Vec<Vec<Vec3>> { [t0, t1].iter().map(|t| [(-half, d), (half, d), (half, -0.004), (-half, -0.004)].iter().map(|(x, d)| l.on(*t, (s + x) / 360.0, *d)).collect()).collect() };
                for (t0, t1, d, w, col) in [(0.30, 0.43, 0.022, 27.0, b), (0.285, 0.325, 0.028, 29.0, c)] {
                    let mut r = skin(&box_(t0, t1, d, w), true, [End::Flat; 2], false, &|_, _| col);
                    outward(&mut r);
                    to.add(&r, How { crease: 0.9, ..PLAIN });
                }
            }
            to.add(&trunk.wrap(&rows(0.31, 0.37, 0.017, 2), 0.0, false, &|_, _| dark), PLAIN);
            to.add(&trunk.sign(0.34, 0.0, 0.07, 40.0, 0.021, STEEL, None), PLAIN);
            to.add(&trunk.wrap(&rows(if w { 0.57 } else { 0.40 }, 0.86, 0.008, 8), 0.0, true, &|t, _| if t > 0.82 { c } else { a }), PLAIN);
            for i in 0..2 {
                arm(to, i, 0.0, till, &bare, [End::Round, End::Flat], false, &|_| skin_c);
                arm(to, i, 0.56, 0.95, &|t| bare(t) + 0.004, [End::Flat; 2], true, &|t| if stripes(t - 0.56, 9.0) { dark } else { c });
                // Straps over the shoulders.
                let s = if i == 0 { 1.0 } else { -1.0 };
                let q = |t: f32, az: f32| trunk.on(t, az * s, 0.013);
                let way = Way(vec![q(0.36, 32.0), q(0.60, 26.0), q(0.80, 34.0), q(0.90, 56.0), q(0.90, 118.0), q(0.80, 146.0), q(0.58, 156.0), q(0.36, 150.0)]);
                let mid = trunk.line.at(0.6);
                let up = |t: f32| { let p = way.at(t); (p - Vec3::new(mid.x, p.y - 0.02, mid.z)).normalize() };
                let one = |_: f32| 0.0125;
                let th = |_: f32| 0.005;
                to.add(&Blade { way: way.clone(), up: &up, wide: &one, thick: &th, ridge: 0.0, rows: 30 }.raw(&|_, _| dark, None), PLAIN);
            }
            to.add(&trunk.sign(0.70, 0.0, 0.16, 62.0, 0.0105, a, sign), FLAT);
            to.add(&trunk.sign(0.69, 180.0, 0.20, 84.0, 0.0105, a, sign), FLAT);
            boots = [dark, WHITE, dark];
        }
        // A shirt with short sleeves over straight trousers, a whistle round the neck.
        6 => {
            let straight = |t: f32| rl * soft(&[(0.0, 0.076), (0.25, 0.076), (0.48, 0.062), (0.75, 0.066), (1.0, 0.070)], t);
            to.add(&trunk.wrap(&rows(0.0, 0.400, 0.007, 8), 0.0, false, &|_, _| dark), PLAIN);
            for i in 0..2 {
                leg(to, i, 0.0, 1.0, &straight, [End::Flat; 2], &|_, _| dark, 16);
                arm(to, i, 0.0, till, &bare, [End::Round, End::Flat], false, &|_| skin_c);
                arm(to, i, 0.0, 0.44, &|t| ra * soft(&[(0.0, 1.55), (0.18, 1.78), (0.44, 1.92)], t), [End::Round, End::Flat], true, &|t| if t > 0.385 { b } else { a });
            }
            to.add(&trunk.wrap(&rows(0.375, 0.420, 0.016, 2), 0.0, false, &|_, _| c), PLAIN);
            to.add(&trunk.sign(0.398, 0.0, 0.065, 38.0, 0.020, STEEL, None), PLAIN);
            let shirt: Vec<(f32, f32)> = vec![(0.412, 0.004), (0.416, 0.018), (0.45, 0.020), (0.55, 0.019), (0.68, 0.017), (0.80, 0.016), (0.90, 0.014), (0.955, 0.012), (0.965, 0.004)];
            let side = |az: f32| (62.0..118.0).contains(&(az - 180.0).abs());
            to.add(&trunk.wrap(&shirt, 0.0, true, &|t, az| if side(az) && t < 0.80 { b } else { a }), PLAIN);
            to.add(&trunk.sign(0.86, 0.0, 0.15, 13.0, 0.0165, b, None), FLAT);
            for (t, s) in [(0.815, 0.018f32), (0.865, 0.018)] {
                to.add(&trunk.sign(t, 0.0, s, 4.0, 0.0185, WHITE, None), FLAT);
            }
            collar(to, &trunk, 0.024, 0.030, 24.0, b);
            // (Its cord, and the whistle at the end of it.)
            for az in [15.0f32, 345.0] {
                to.add(&trunk.sign(0.755, az, 0.30, 2.6, 0.0200, dark, None), FLAT);
            }
            to.add(&trunk.sign(0.605, 0.0, 0.028, 33.0, 0.0215, dark, None), FLAT);
            to.add(&trunk.sign(0.575, 0.0, 0.052, 17.0, 0.0290, h(0xf0c04a), None), PLAIN);
            to.add(&trunk.sign(0.73, 322.0, 0.10, 30.0, 0.0180, a, sign), FLAT);
            to.add(&trunk.sign(0.68, 180.0, 0.22, 104.0, 0.0195, a, sign), FLAT);
            boots = [WHITE, c, dark];
            (sole, heel) = (0.036, false);
        }
        // A jacket, a shirt and a tie.
        7 => {
            let straight = |t: f32| rl * soft(&[(0.0, 0.076), (0.25, 0.074), (0.48, 0.060), (0.75, 0.062), (1.0, 0.066)], t);
            let low = mix(a, INK, 0.16);
            to.add(&trunk.wrap(&rows(0.0, 0.42, 0.006, 8), 0.0, false, &|_, _| low), PLAIN);
            to.add(&trunk.wrap(&rows(0.36, 0.965, 0.004, 8), 0.0, false, &|_, _| WHITE), PLAIN);
            for i in 0..2 {
                leg(to, i, 0.0, 1.0, &straight, [End::Flat; 2], &|_, _| low, 16);
                arm(to, i, 0.0, 0.95, &|t| ra * soft(&[(0.0, 1.62), (0.18, 1.66), (0.5, 1.46), (0.95, 1.54)], t), [End::Round, End::Flat], true, &|_| a);
                arm(to, i, 0.918, 0.972, &|_| ra * 1.40, [End::Flat; 2], true, &|_| WHITE);
            }
            // (Open down to one button: how far on each side of the middle the shirt shows, and what is turned over beside it.)
            let open = |t: f32| along(&[(0.0, 26.0), (0.36, 10.0), (0.46, 0.0), (0.52, 4.0), (0.70, 24.0), (0.88, 40.0), (1.0, 46.0)], t);
            let jacket: Vec<(f32, f32)> = std::iter::once((0.10, 0.004)).chain((0..=30).map(|k| { let t = 0.104 + 0.85 * k as f32 / 30.0; (t, soft(&[(0.10, 0.030), (0.30, 0.022), (0.46, 0.017), (0.80, 0.018), (0.95, 0.014)], t)) })).chain([(0.965, 0.004)]).collect();
            to.add(&trunk.wrap(&jacket, 0.0, true, &|_, _| a), PLAIN);
            // (Laid over it, so that their edges are straight: the shirt, what is turned over beside it, and the tie.)
            let mut lies = |t: [f32; 2], l: &dyn Fn(f32) -> f32, r: &dyn Fn(f32) -> f32, d: f32, c: Rgb| {
                let n = 9;
                let rows: Vec<Vec<Vec3>> = (0..=n).map(|i| {
                    let t = t[0] + (t[1] - t[0]) * i as f32 / n as f32;
                    (0..=6).map(|j| trunk.on(t, l(t) + (r(t) - l(t)) * j as f32 / 6.0, soft(&[(0.10, 0.030), (0.30, 0.022), (0.46, 0.017), (0.80, 0.018), (0.95, 0.014)], t) + d)).collect()
                }).collect();
                let mut q = skin(&rows, false, [End::Open; 2], true, &|_, _| c);
                let m = 0.5 * (t[0] + t[1]);
                turn_to(&mut q, trunk.on(m, 0.5 * (l(m) + r(m)), 0.1) - trunk.line.at(m));
                to.add(&q, FLAT);
            };
            lies([0.462, 0.955], &|t| open(t), &|t| -open(t), 0.0042, WHITE);
            let turned_ = mix(a, INK, 0.34);
            for s in [1.0f32, -1.0] {
                lies([0.468, 0.930], &|t| s * open(t), &|t| s * (open(t) + 17.0 * (1.0 - ((t - 0.80) / 0.13).max(0.0))), 0.0060, turned_);
            }
            // (Something that shows on white.)
            let light = |c: Rgb| c.iter().map(|x| *x as u32).sum::<u32>() > 560;
            let tie = if !light(b) { b } else if !light(c) { c } else { h(0x9c2f3f) };
            lies([0.500, 0.845], &|t| along(&[(0.50, 0.5), (0.545, 7.5), (0.70, 6.0), (0.845, 3.4)], t), &|t| -along(&[(0.50, 0.5), (0.545, 7.5), (0.70, 6.0), (0.845, 3.4)], t), 0.0064, tie);
            lies([0.845, 0.905], &|t| along(&[(0.845, 3.4), (0.905, 8.5)], t), &|t| -along(&[(0.845, 3.4), (0.905, 8.5)], t), 0.0078, mix(tie, INK, 0.2));
            to.add(&trunk.sign(0.475, 0.0, 0.026, 8.0, 0.0275, h(0xf0c04a), None), PLAIN);
            to.add(&trunk.sign(0.735, 38.0, 0.035, 15.0, 0.0215, c, None), FLAT);
            to.add(&trunk.sign(0.72, 322.0, 0.07, 22.0, 0.0205, a, sign), FLAT);
            collar(to, &trunk, 0.018, 0.028, 20.0, WHITE);
            boots = [dark, dark, dark];
            (sole, heel) = (0.032, false);
        }
        // A jersey a few sizes too large, over jeans: it hangs from the shoulders and stands off everywhere below.
        8 => {
            let jeans = h([0x3d4a6b, 0x23283a, 0x6d7a94, 0x4a4038][look.tint as usize % 4]);
            to.add(&trunk.wrap(&rows(0.0, 0.40, 0.007, 8), 0.0, false, &|_, _| jeans), PLAIN);
            for i in 0..2 {
                leg(to, i, 0.0, 1.0, &|t| rl * soft(&[(0.0, 0.058), (0.10, 0.070), (0.25, 0.076), (0.48, 0.062), (0.75, 0.068), (1.0, 0.075)], t), [End::Flat; 2], &|_, _| jeans, 16);
                arm(to, i, 0.0, till, &bare, [End::Round, End::Flat], false, &|_| skin_c);
                let sleeve = |t: f32| ra * soft(&[(0.0, 1.85), (0.15, 2.25), (0.35, 2.45), (0.50, 2.60)], t);
                arm(to, i, 0.0, 0.50, &sleeve, [End::Round, End::Flat], true, &|t| if (0.36..0.40).contains(&t) || t > 0.445 { b } else { a });
            }
            let full = if w { 0.0 } else { -0.012 };
            let hang: Vec<(f32, f32)> = vec![(0.012, 0.022), (0.016, 0.046), (0.05, 0.043), (0.075, 0.040), (0.10, 0.036), (0.16, 0.032), (0.22, 0.036), (0.30, 0.050 + full), (0.38, 0.062 + full), (0.46, 0.060 + full), (0.56, 0.046 + full * 0.5), (0.66, 0.034), (0.76, 0.026), (0.84, 0.020), (0.90, 0.015), (0.94, 0.010), (0.965, 0.003)];
            to.add(&trunk.wrap(&hang, 0.0, true, &|t, _| if t < 0.045 || (0.075..0.10).contains(&t) { b } else { a }), PLAIN);
            collar(to, &trunk, 0.012, 0.016, 26.0, b);
            // A number on both sides, of seven strokes a figure.
            let n = look.mark as usize % 90 + 10;
            // (Which strokes: the top one, the upper left and right, the middle, the lower left and right, the lowest.)
            const STROKES: [u8; 10] = [0b1110111, 0b0100100, 0b1011101, 0b1101101, 0b0101110, 0b1101011, 0b1111011, 0b0100101, 0b1111111, 0b1101111];
            for (side, top, tall, wide) in [(0.0f32, 0.78f32, 0.29f32, 32.0f32), (180.0, 0.82, 0.40, 42.0)] {
                for (k, d) in [n / 10, n % 10].into_iter().enumerate() {
                    // (Whoever reads it has what comes first on their left: that is further round, before them and behind.)
                    let mid = side + if k == 0 { 0.62 } else { -0.62 } * wide;
                    let (l, r, e) = (mid + 0.5 * wide, mid - 0.5 * wide, 0.27 * wide);
                    let (low, half, thick) = (top - tall, top - 0.5 * tall, 0.18 * tall);
                    let bars = [(top - thick, top, l, r), (half, top, l, l - e), (half, top, r + e, r), (half - 0.5 * thick, half + 0.5 * thick, l, r), (low, half, l, l - e), (low, half, r + e, r), (low, low + thick, l, r)];
                    for (t0, t1, a0, a1) in bars.into_iter().enumerate().filter(|(i, _)| STROKES[d] >> i & 1 == 1).map(|b| b.1) {
                        let row = |t: f32| -> Vec<Vec3> { (0..=2).map(|j| trunk.on(t, a0 + (a1 - a0) * j as f32 / 2.0, soft(&hang, t) + 0.005)).collect() };
                        let mut q = skin(&[row(t0), row((t0 + t1) * 0.5), row(t1)], false, [End::Open; 2], false, &|_, _| b);
                        turn_to(&mut q, trunk.on(half, side, 0.1) - trunk.line.at(half));
                        to.add(&q, FLAT);
                    }
                }
            }
            boots = [WHITE, h(0xd8dbe4), WHITE];
            (sole, heel) = (0.036, false);
        }
        // A long coat with two sharp tails.
        _ => {
            to.add(&trunk.wrap(&rows(0.0, 0.965, 0.004, 14), 0.0, false, &|_, _| dark), PLAIN);
            for i in 0..2 {
                leg(to, i, 0.0, 1.0, &|t| calf(t) + 0.003, [End::Flat; 2], &|t, _| if t > 0.66 { c } else { dark }, 24);
                leg(to, i, 0.64, 0.70, &|t| calf(t) + 0.010, [End::Flat; 2], &|_, _| WHITE, 2);
            }
            let coat: Vec<(f32, f32)> = vec![(0.36, 0.006), (0.365, 0.013), (0.42, 0.012), (0.55, 0.014), (0.70, 0.016), (0.80, 0.017), (0.90, 0.015), (0.96, 0.013), (0.965, 0.004)];
            to.add(&trunk.wrap(&coat, 13.0, true, &|_, az| if !(26.0..334.0).contains(&az) { b } else { a }), PLAIN);
            // Tails: broad blades from the waist down and out.
            for (az, z, long, wd) in [(116.0f32, 0.17f32, 0.44f32, 0.090f32), (158.0, 0.085, 0.52, 0.094), (202.0, -0.085, 0.52, 0.094), (244.0, -0.17, 0.44, 0.090)] {
                let s = trunk.on(0.42, az, 0.008);
                let o = pelvis.q * v(az.to_radians().cos(), 0.0, az.to_radians().sin());
                let way = Way(vec![s, trunk.on(0.20, az, 0.030), s + o * 0.115 + v(0.0, -0.24, 0.0), s + o * 0.175 + v(-0.02, -long, z * 0.12)]);
                let up = |_: f32| o;
                let wide = |t: f32| along(&[(0.0, wd * 0.62), (0.4, wd * 0.95), (0.72, wd * 1.05), (1.0, 0.0)], t);
                let th = |_: f32| 0.007;
                let bl = Blade { way, up: &up, wide: &wide, thick: &th, ridge: 0.0, rows: 18 };
                to.add(&bl.raw(&|_, _| a, Some(b)), PLAIN);
            }
            for i in 0..2 {
                arm(to, i, 0.0, 0.96, &|t| ra * soft(&[(0.0, 1.62), (0.15, 1.60), (0.5, 1.15), (0.75, 1.22), (0.96, 1.62)], t), [End::Round, End::Flat], true, &|t| if t > 0.80 { b } else { a });
                arm(to, i, 0.785, 0.815, &|t| ra * soft(&[(0.5, 1.15), (0.75, 1.22), (0.96, 1.62)], t) + 0.003, [End::Flat; 2], true, &|_| WHITE);
            }
            to.add(&trunk.wrap(&rows(0.385, 0.435, 0.021, 2), 0.0, false, &|_, _| c), PLAIN);
            to.add(&trunk.sign(0.41, 0.0, 0.085, 40.0, 0.025, STEEL, None), PLAIN);
            for (t, az) in [(0.50, 34.0), (0.58, 36.0), (0.66, 38.0), (0.50, 326.0), (0.58, 324.0), (0.66, 322.0)] {
                to.add(&trunk.sign(t, az, 0.032, 10.0, 0.019, h(0xf0c04a), None), PLAIN);
            }
            collar(to, &trunk, 0.040, 0.062, 34.0, b);
            to.add(&trunk.sign(0.68, 180.0, 0.24, 110.0, 0.0195, a, sign), FLAT);
            boots = [c, dark, dark];
        }
    }
    // ---- Hands and feet ----
    let k = (if w { 0.92 } else { 1.06 }) * g.powf(0.35) * 1.12;
    for i in 0..2 {
        let (_, _, way, back, grip) = p.hands[i];
        let at = arms[i].at(1.0);
        let along_ = way.normalize();
        for (n, grip) in if grips.is_empty() { std::slice::from_ref(&grip) } else { grips }.iter().enumerate() {
            let from = mark(to);
            hand(to, at + along_ * 0.004, along_, back, if i == 0 { 1.0 } else { -1.0 }, *grip, k * 1.38, if look.bare { ra * 1.10 } else { ra * 1.26 }, glove);
            notes(to, Of::Hand(i as u8), n as u8, from);
        }
        if !look.bare {
            arm(to, i, 0.93, 1.0, &|_| ra * 1.26, [End::Flat; 2], true, &|_| glove);
        }
        if !sit {
            let from = mark(to);
            shoe(to, legs[i].0.at(1.0), legs[i].1, if i == 0 { 1.0 } else { -1.0 }, sole, (if w { 0.98 } else { 1.12 }) * g.powf(0.3), boots, heel);
            notes(to, Of::Shoe(i as u8), 0, from);
        }
    }
    out.body = [0, to.len()];
    out.limbs = limbs.take();
    // ---- The head: at rest, straight ahead; whoever draws it turns it about the neck ----
    out.neck = head_at + v(0.0, 0.030, 0.0);
    out.held = Vec3::from(p.head);
    out
}

/// And the head on it.
fn head_of(look: &Look, suit: &Suit, out: &mut Figure) {
    let c = suit.0[2];
    let skin_c = SKIN[look.skin as usize % SKIN.len()];
    let w = look.woman;
    let base = out.neck - v(0.0, 0.030, 0.0) + v(0.036, UP * SIZE, 0.0);
    let to = &mut out.clay;
    let from = to.points.len();
    let first = to.len();
    let head = Head(look.face % 4, w);
    let tint = TINT[look.tint as usize % TINT.len()];
    let dip = TINT[look.second as usize % TINT.len()];
    // Ears, long and pointed.
    for s in [1.0f32, -1.0] {
        let r = head.at(-0.040, 98.0 * s);
        let way = Way(vec![r + v(0.010, -0.032, -0.012 * s), r + v(0.0, -0.004, 0.010 * s), r + v(-0.012, 0.026, 0.017 * s), r + v(-0.020, 0.042, 0.016 * s)]);
        let up = |_: f32| v(0.45, 0.0, s);
        let wide = |t: f32| along(&[(0.0, 0.010), (0.3, 0.021), (0.7, 0.024), (0.9, 0.017), (1.0, 0.005)], t);
        let th = |_: f32| 0.011;
        let bl = Blade { way, up: &up, wide: &wide, thick: &th, ridge: 0.0, rows: 12 };
        to.add(&bl.raw(&|_, _| skin_c, None), PLAIN);
        let lobe = r + v(0.012, -0.034, 0.002 * s);
        let (metal, gem) = (dye(look.metal).unwrap_or(h(0xf0c04a)), dye(look.metal).unwrap_or(c));
        match look.ears % 4 {
            1 => to.add(&ball(lobe + v(0.004, 0.002, 0.004 * s), Vec3::splat(0.0085), metal, 8), PLAIN),
            2 => {
                let ring: Vec<Vec3> = (0..20).map(|i| { let (sn, q) = (i as f32 / 20.0 * TAU).sin_cos(); lobe + v(0.040 * q, -0.044 + 0.044 * sn, 0.012 * s) }).collect();
                to.add(&hoop(&ring, 0.0045, metal), PLAIN);
            }
            3 => {
                let q = lobe + v(0.004, -0.030, 0.006 * s);
                let d = |y: f32, r: f32| -> Vec<Vec3> { (0..4).map(|i| { let (sn, k) = (i as f32 / 4.0 * TAU).sin_cos(); q + v(r * k, y, r * sn) }).collect() };
                to.add(&prism(&d(-0.034, 0.0015), &d(0.0, 0.013), gem), PLAIN);
                to.add(&prism(&d(0.0, 0.013), &d(0.022, 0.0015), gem), PLAIN);
            }
            _ => {}
        }
    }
    let out_locks;
    let dips = look.dip % 4;
    let mut hr = Hair { to, head, c: tint, dip: if dips == 0 { c } else { dip }, ends: dips & 1 == 1, streak: dips >= 2, how: PLAIN, locks: Vec::new(), skin: skin_c };
    let swings = hair(&mut hr, look.hair);
    out_locks = std::mem::take(&mut hr.locks);
    (hr.ends, hr.streak) = (false, false);
    beard(&mut hr, look.beard);
    // What they wear on it.
    let puff = [0.12f32, 0.05, 0.18, 0.16, 0.06, 0.56, 0.13, 0.12, 0.15, 0.03, 0.15, 0.16, 0.13, 0.03, 0.10, 0.03, 0.12, 0.04, 0.05, 0.12, 0.10, 0.13, 0.12, 0.09, 0.04, 0.12, 0.16, 0.0][look.hair as usize % HAIR.len()];
    // How far it stands off beside the ears.
    let off = [0.0f32, 0.0, 0.062, 0.034, 0.0, 0.0, 0.036, 0.0, 0.0, 0.0, 0.030, 0.052, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.010, 0.030, 0.0, 0.0, 0.0, 0.0, 0.034, 0.0][look.hair as usize % HAIR.len()];
    let specs = to.len();
    // (Their arms lie beside the cheeks.)
    let beside = head.at(0.0, 90.0).z.max(head.at(-0.03, 90.0).z) + 0.007;
    match look.wear {
        k @ (1 | 2) => {
            for s in [1.0f32, -1.0] {
                let rim: Vec<Vec3> = (0..24).map(|i| {
                    let (sn, q) = (i as f32 / 24.0 * TAU).sin_cos();
                    let e = if k == 1 { 1.0 } else { 0.45 };
                    let p = |x: f32| x.signum() * x.abs().powf(e);
                    let (y, z) = (-0.016 + if k == 1 { 0.074 } else { 0.060 } * p(sn), s * (0.099 + 0.078 * p(q)));
                    v(pane(z), y, z)
                }).collect();
                to.add(&hoop(&rim, 0.0042, INK), How { ink: INK, wide: 0.4, ..PLAIN });
                let e = v(pane(0.177), -0.008, s * 0.177);
                to.add(&stick(&[e, v(0.09, -0.004, s * beside), v(-0.005, 0.0, s * beside)], 0.004, INK), How { wide: 0.4, ..PLAIN });
            }
            to.add(&stick(&[v(pane(0.021), -0.010, -0.021), v(pane(0.0) + 0.003, -0.004, 0.0), v(pane(0.021), -0.010, 0.021)], 0.004, INK), How { wide: 0.4, ..PLAIN });
        }
        3 => {
            // Shades with corners.
            for s in [1.0f32, -1.0] {
                let q = |z: f32, y: f32, d: f32| v(pane(z) + d, y, s * z);
                let o = [(0.016, 0.034), (0.172, 0.054), (0.170, -0.020), (0.136, -0.066), (0.050, -0.058)];
                let ring = |d: f32| o.iter().map(|(z, y)| q(*z, *y - 0.008, d)).collect::<Vec<_>>();
                to.add(&prism(&ring(-0.005), &ring(0.004), h(0x241c36)), PLAIN);
                let g = [(0.054, 0.028), (0.088, 0.034), (0.070, -0.044), (0.052, -0.034)];
                let mut r = skin(&[vec![q(g[0].0, g[0].1, 0.006), q(g[1].0, g[1].1, 0.006)], vec![q(g[3].0, g[3].1, 0.006), q(g[2].0, g[2].1, 0.006)]], false, [End::Open; 2], false, &|_, _| h(0x8f86c8));
                turn_to(&mut r, Vec3::X);
                to.add(&r, FLAT);
                to.add(&stick(&[q(0.148, 0.018, -0.004), v(0.08, 0.004, s * beside), v(-0.005, 0.0, s * beside)], 0.005, h(0x241c36)), How { wide: 0.6, ..PLAIN });
            }
            to.add(&stick(&[v(pane(0.02), 0.004, -0.02), v(pane(0.02), 0.004, 0.02)], 0.005, h(0x241c36)), PLAIN);
        }
        _ => {}
    }
    let specs = [specs, to.len() - specs];
    let band = |to: &mut Clay, c: Rgb, r: f32| {
        // Over the crown from ear to ear.
        let way = Way((0..=8).map(|i| { let a = -92.0 + 23.0 * i as f32; let (s, q) = a.to_radians().sin_cos(); let p = head.at(TOP * q.max(-0.1) * 0.98, if s < 0.0 { -90.0 } else { 90.0 }); let top = v(-0.012, TOP * q * (1.0 + puff) + 0.012, s * (0.196 * (1.0 + puff * 0.9) + 0.004 + off * s.abs())); if a.abs() > 85.0 { v(-0.010, p.y, top.z) } else { top } }).collect());
        let up = |t: f32| { let p = way.at(t); v(0.0, p.y + 0.02, p.z).normalize() };
        let one = |_: f32| r;
        let th = |_: f32| 0.012;
        to.add(&Blade { way: way.clone(), up: &up, wide: &one, thick: &th, ridge: 0.0, rows: 30 }.raw(&|_, _| c, None), PLAIN);
    };
    match look.gear % 4 {
        0 => {
            // A headset: one cup with a fin on each side, a microphone.
            if look.hair != 5 { band(to, DARK, 0.017); }
            for s in [1.0f32, -1.0] {
                let z0 = 0.190 + if look.hair == 5 { 0.02 } else { 0.12 * puff.min(0.18) + off };
                let o = |x: f32, y: f32, z: f32| v(-0.010 + x, -0.030 + y, s * z);
                let six = |r: f32, z: f32| (0..6).map(|i| { let (q, p) = (i as f32 / 6.0 * TAU + 0.52).sin_cos(); o(r * p, r * q * 1.12, z) }).collect::<Vec<_>>();
                to.add(&prism(&six(0.050, z0 - 0.004), &six(0.056, z0 + 0.018), DARK), PLAIN);
                to.add(&prism(&six(0.040, z0 + 0.018), &six(0.032, z0 + 0.032), c), PLAIN);
                let f = [(-0.020, 0.040), (0.010, 0.050), (-0.055, 0.128), (-0.075, 0.120)];
                // (On the cup and not in it, and leaning away from the hair: its sides never share a plane with the cup's.)
                let ring = |z: f32| f.iter().map(|(x, y)| o(*x, *y, z + 0.17 * (y - 0.040))).collect::<Vec<_>>();
                to.add(&prism(&ring(z0 + 0.009), &ring(z0 + 0.026), c), PLAIN);
                if s < 0.0 {
                    to.add(&stick(&[o(0.030, -0.030, z0 + 0.008), v(0.120, -0.108, -0.196), v(0.182, -0.128, -0.112)], 0.0052, DARK), How { wide: 0.7, ..PLAIN });
                    to.add(&ball(v(0.188, -0.130, -0.100), v(0.012, 0.011, 0.016), c, 8), PLAIN);
                }
            }
        }
        1 => {
            // Goggles pushed up into the hair.
            let out_ = 1.0 + puff + 0.055;
            let ring: Vec<Vec3> = (0..40).map(|i| head.on(i as f32 * 9.0, 38.0 - 22.0 * (1.0 - (i as f32 * 9.0).to_radians().cos()) * 0.5, out_)).collect();
            to.add(&hoop(&ring, 0.009, DARK), PLAIN);
            for s in [1.0f32, -1.0] {
                let m = head.on(25.0 * s, 47.0, out_ + if look.hair == 0 { 0.17 } else { 0.03 });
                let w = head.on(22.0 * s, 40.0, 1.0).normalize();
                to.add(&ring_at(m, w, 0.052, 0.018, c), PLAIN);
                to.add(&ring_at(m + w * 0.017, w, 0.040, 0.004, h(0x9fe3f2)), PLAIN);
                let u = w.cross(Vec3::Y).normalize();
                let y = u.cross(w);
                let q = |a: f32, b: f32| m + w * 0.0222 + u * a + y * b;
                let mut r = skin(&[vec![q(-0.024, 0.006), q(-0.006, 0.026)], vec![q(-0.008, -0.022), q(0.012, 0.000)]], false, [End::Open; 2], false, &|_, _| WHITE);
                turn_to(&mut r, w);
                to.add(&r, FLAT);
            }
        }
        2 => {
            // Two clips on one side.
            for (az, el) in [(-46.0f32, 34.0f32), (-54.0, 20.0)] {
                let (p, q) = (head.on(az + 9.0, el + 6.0, 1.0 + puff + 0.05 + 2.0 * off), head.on(az - 13.0, el - 4.0, 1.0 + puff + 0.05 + 2.4 * off));
                to.add(&stick(&[p, q], 0.0085, c), PLAIN);
            }
        }
        _ => {}
    }
    let skull_end = to.len();
    let face_from = to.len();
    let mut r = head.raw(skin_c);
    r.uv = r.at.iter().map(|p| Vec2::new((0.5 - p.z / (2.0 * HALF)) * 0.25, (0.5 - p.y / (2.0 * HALF)) * 0.2)).collect();
    to.add(&r, PLAIN);
    out.face = [face_from, to.len() - face_from];
    out.clay.points[from..].iter_mut().for_each(|p| p.pos = (Vec3::from(p.pos) * SIZE + base).to_array());
    // (What swings lies between the rest: the skull is drawn without it.)
    let mut list: Vec<(u32, u32, Vec3)> = Vec::new();
    for (i, (s, at)) in swings.iter().enumerate() {
        let end = swings.get(i + 1).map_or_else(|| *s, |n| n.0);
        list.push((*s, end, *at * SIZE + base));
    }
    (out.locks, out.specs) = (out_locks, specs);
    out.skull = [first, skull_end - first];
    out.swings = Vec::new();
    let _ = list;
}

/// A thin rod along some places.
fn stick(way: &[Vec3], r: f32, c: Rgb) -> Raw {
    let one = |_: f32| [r; 2];
    Limb { way: Way(way.to_vec()), up: Vec3::Y, size: &one, square: 0.8, rows: if way.len() > 2 { 9 } else { 2 }, cols: 8, ends: [End::Flat; 2] }.raw(false, &|_, _| c)
}

/// A collar that stands open: so high at the back, so far out, open by so many degrees each way in front.
fn collar(to: &mut Clay, t: &Trunk, high: f32, out: f32, open: f32, c: Rgb) {
    let n = 24;
    let q = t.turn[1];
    let row = |k: f32, d: f32| -> Vec<Vec3> {
        (0..=n).map(|j| {
            let az = open + (360.0 - 2.0 * open) * j as f32 / n as f32;
            let p = t.on(0.90, az, 0.004);
            let o = q * v(az.to_radians().cos(), 0.0, az.to_radians().sin());
            // (Points in front, higher behind.)
            let up = high * (1.0 + 0.55 * (1.0 - az.to_radians().cos()) * 0.5);
            let m = t.line.at(0.94);
            let r = if out < 0.025 { 0.040 } else { 0.048 } + (out - 0.02) * k + d;
            let _ = p;
            m + o * v(r, 0.0, r * 1.05) + q * v(0.0, up * k * 1.3, 0.0)
        }).collect()
    };
    let rows = [row(0.0, 0.0), row(0.5, 0.0), row(1.0, 0.0), row(1.0, -0.009), row(0.5, -0.009), row(0.0, -0.009), row(0.0, 0.0)];
    let mut r = skin(&rows, false, [End::Open; 2], false, &|t, _| if t > 0.45 { mix(c, INK, 0.25) } else { c });
    // (Outer side out.)
    let (a, b) = (rows[0][n / 2], rows[0][n / 2 + 1]);
    let e = rows[1][n / 2];
    let nn = (e - a).cross(b - a);
    let o = q * v(-1.0, 0.0, 0.0);
    let f = &r.tri[0].0.map(|i| r.at[i as usize]);
    let _ = f;
    let first = { let [x, y, z] = r.tri[2 * (n / 2)].0.map(|i| r.at[i as usize]); (y - x).cross(z - x) };
    let _ = nn;
    if first.dot(o) < 0.0 {
        r.tri.iter_mut().for_each(|(t, c)| { t.swap(1, 2); c.swap(1, 2); });
    }
    to.add(&r, How { crease: 0.75, ..PLAIN });
}

/// A pleated skirt from the waist: so long, so far out at the hem, in so many folds.
fn skirt(to: &mut Clay, t: &Trunk, pelvis: &Spot, long: f32, flare: f32, folds: usize, paint: impl Fn(f32) -> Rgb, inner: Rgb) {
    let n = folds * 4;
    let ring = |k: f32, less: f32| -> Vec<Vec3> {
        (0..n).map(|j| {
            let az = j as f32 * 360.0 / n as f32;
            let saw = [0.0, 0.35, 0.75, 1.0][j % 4];
            let p = t.on(0.40 - 0.10 * k.min(0.4), az, 0.008);
            let o = pelvis.q * v(az.to_radians().cos(), 0.0, az.to_radians().sin());
            p + o * (flare * k.powf(0.55) + 0.020 * k * saw - less) - pelvis.q * v(0.0, long * k, 0.0)
        }).collect()
    };
    let ks = [0.0, 0.2, 0.45, 0.70, 0.84, 1.0];
    let mut rows: Vec<Vec<Vec3>> = ks.iter().map(|k| ring(*k, 0.0)).collect();
    rows.extend([ring(1.0, 0.006), ring(0.6, 0.006), ring(0.2, 0.004)]);
    let m = (rows.len() - 1) as f32;
    let mut r = skin(&rows, true, [End::Open; 2], true, &|t, _| { let x = t * m; if x < 5.0 { let i = x as usize; paint(ks[i] + (ks[i + 1] - ks[i]) * (x - i as f32)) } else { inner } });
    let x = r.tri[0].0.map(|i| r.at[i as usize]);
    if (x[1] - x[0]).cross(x[2] - x[0]).dot(pelvis.q * v(1.0, 0.3, 0.0)) < 0.0 {
        r.tri.iter_mut().for_each(|(t, c)| { t.swap(1, 2); c.swap(1, 2); });
    }
    to.add(&r, How { crease: 0.8, ..PLAIN });
}

/// Their picture: these faces, each `n` dots, eighteen at the most, and the club's sign.
pub fn picture(look: &Look, faces: &[(crate::faces::Face, bool)], club: usize, n: usize) -> (u32, u32, Vec<u8>) {
    let mut c = crate::canvas::Canvas::new(4 * n, 5 * n);
    crate::mien::sheet(&mut c, look, &faces[..faces.len().min(18)], n);
    crate::logos::draw(&mut c, club, Vec2::new(0.03, 4.03) * n as f32, n as f32 * 0.94);
    ((4 * n) as u32, (5 * n) as u32, c.rgba())
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Whoever leans one way has nothing of the other; those who are mixed have some of both; and nothing there is is left
    /// to nobody.
    #[test]
    fn looks_lean_one_way_or_are_mixed() {
        let some = |lean: Lean, woman: bool| (0..4000u64).map(|k| Look::drawn(k * 7919, lean, woman, 0, 0)).collect::<Vec<_>>();
        let (fem, masc, mixed) = (some(Lean::Fem, true), some(Lean::Masc, false), some(Lean::Mixed, false));
        assert!(fem.iter().all(|l| HAIR_LEANS[l.hair as usize][0] > 0 && CUT_LEANS[l.cut as usize][0] > 0 && l.beard == 0));
        assert!(masc.iter().all(|l| HAIR_LEANS[l.hair as usize][1] > 0 && CUT_LEANS[l.cut as usize][1] > 0 && l.lips == 0));
        let share = |all: &[Look], f: &dyn Fn(&Look) -> bool| all.iter().filter(|l| f(l)).count() as f32 / all.len() as f32;
        assert!((0.38..0.54).contains(&share(&masc, &|l| l.beard > 0)));
        let skirts = |l: &Look| (3..6).contains(&l.cut) && CUT_LEANS[l.cut as usize][1] == 0;
        assert!(share(&fem, &skirts) > 0.3 && share(&masc, &skirts) == 0.0 && (0.10..0.40).contains(&share(&mixed, &skirts)));
        for k in 0..HAIR.len() as u8 {
            assert!([&fem, &masc].iter().any(|a| a.iter().any(|l| l.hair == k)), "nobody has {}", HAIR[k as usize]);
        }
        assert!((1..BEARDS.len() as u8).all(|b| masc.iter().any(|l| l.beard == b)));
        // (Only a body to go by: most of them lean the way it does.)
        let all: Vec<Look> = (0..4000u64).map(|k| Look::fresh(k * 7919, true, 0, 0)).collect();
        assert!((0.88..0.96).contains(&share(&all, &|l| HAIR_LEANS[l.hair as usize][0] > 0)) || share(&all, &|l| HAIR_LEANS[l.hair as usize][0] > 0) > 0.88);
    }

    /// How much of a lock goes through the skin before the face: the worst crossing (m)
    /// and where that is.
    fn pierced(f: &Figure, look: &Look) -> Option<(f32, Vec3)> {
        let head = Head(look.face % 4, look.woman);
        let base = f.neck - v(0.0, 0.030, 0.0) + v(0.036, UP * SIZE, 0.0);
        let own = |i: u32| (Vec3::from(f.clay.points[f.clay.idx[i as usize] as usize].pos) - base) / SIZE;
        let mut worst: Option<(f32, Vec3)> = None;
        for [first, n] in &f.locks {
            for t in (*first..first + n).step_by(3) {
                let p = [own(t), own(t + 1), own(t + 2)];
                for (a, b) in [(p[0], p[1]), (p[1], p[2]), (p[2], p[0])] {
                    let m = (a + b) * 0.5;
                    // (What is below the hairline, before the cheeks.)
                    // (Every edge that has one end in and one out, but for a hair's breadth.)
                    let mut found = 0.0f32;
                    if m.x > 0.045 && m.y < 0.070 && m.y > LOW * head.tall() + 0.004 {
                        let (da, db) = (head.off(a).0, head.off(b).0);
                        found = (-da).min(db).max((-db).min(da));
                    }
                    if found > worst.map_or(0.0002, |w| w.0) {
                        worst = Some((found, m));
                    }
                }
            }
        }
        worst
    }

    /// Nothing before their eyes goes through their skin, on any head: rims and panes stand clear of the face, and the
    /// arms of it lie beside the cheeks.
    #[test]
    #[ignore]
    fn how_long_a_body_takes() {
        for cut in 0..8 {
            let look = Look { cut, ..Look::fresh(3, true, 1, 2) };
            let t = std::time::Instant::now();
            let mut n = 0;
            for i in 0..50 {
                let mut p = pose(Stance::Stands(i % 5));
                p.hip.y -= 0.001 * i as f32;
                n = body(&look, &Suit([[200; 3]; 3]), &p, false, false, &[]).clay.points.len();
            }
            println!("{}: {:?} each, {n} points", CUTS[cut as usize], t.elapsed() / 50);
        }
    }
    /// Nothing flickers at a cuff: no two pieces in different colours lie in the same place there. (Elsewhere pieces do end in
    /// one place, but inside of others.)
    #[test]
    fn no_cuff_flickers() {
        use std::collections::HashMap;
        let mut bad = Vec::new();
        for k in 0..32u8 {
            let look = Look { made: 1, cut: k % 8, bare: k / 8 % 2 == 1, woman: k / 16 == 1, hair: 13, gear: 3, ..Default::default() };
            let f = build(&look, &Suit([[200, 40, 40], [40, 200, 40], [40, 40, 200]]), Stance::Stands(0));
            let c = &f.clay;
            let cuffs = pose(Stance::Stands(0)).hands.map(|h| h.0);
            // (By the plane they lie in, to a third of a millimetre.)
            let mut by: HashMap<[i32; 4], Vec<([Vec3; 3], [u8; 4])>> = HashMap::new();
            for t in c.idx[f.body[0] as usize..(f.body[0] + f.body[1]) as usize].chunks_exact(3) {
                let p = [0, 1, 2].map(|i| Vec3::from(c.points[t[i] as usize].pos));
                let n = (p[1] - p[0]).cross(p[2] - p[0]);
                if n.length() < 1.5e-5 || cuffs.iter().all(|w| w.distance(p[0]) > 0.07) {
                    continue;
                }
                let n = n.normalize();
                let key = [n.x * 40.0, n.y * 40.0, n.z * 40.0, n.dot(p[0]) * 3000.0].map(|x| x.round() as i32);
                by.entry(key).or_default().push((p, c.points[t[0] as usize].rgba));
            }
            let mut worst = 0;
            let mut at = Vec3::ZERO;
            for list in by.values() {
                for (i, a) in list.iter().enumerate() {
                    let mid = (a.0[0] + a.0[1] + a.0[2]) / 3.0;
                    let on = |t: &[Vec3; 3]| { let n = (t[1] - t[0]).cross(t[2] - t[0]); (0..3).all(|k| (t[(k + 1) % 3] - t[k]).cross(mid - t[k]).dot(n) > 1e-12) };
                    if list.iter().enumerate().any(|(j, b)| i != j && a.1 != b.1 && on(&b.0)) {
                        worst += 1;
                        at = mid;
                    }
                }
            }
            if worst > 0 {
                bad.push(format!("{} bare {} woman {}: {worst} at {at}", CUTS[look.cut as usize], look.bare, look.woman));
            }
        }
        assert!(bad.is_empty(), "{} flicker:\n{}", bad.len(), bad.join("\n"));
    }

    #[test]
    fn glasses_stand_clear_of_every_face() {
        let mut bad = Vec::new();
        for k in 0..24u8 {
            let (face, woman, wear) = (k % 4, k / 4 % 2 == 1, k / 8 % 3 + 1);
            let look = Look { made: 1, hair: 13, face, woman, wear, gear: 3, ..Default::default() };
            let f = build(&look, &Suit([[200; 3]; 3]), Stance::Sits);
            let head = Head(face, woman);
            let base = f.neck - v(0.0, 0.030, 0.0) + v(0.036, UP * SIZE, 0.0);
            assert!(f.specs[1] > 0);
            let worst = (f.specs[0]..f.specs[0] + f.specs[1]).map(|i| (Vec3::from(f.clay.points[f.clay.idx[i as usize] as usize].pos) - base) / SIZE).map(|p| (head.off(p).0, p)).min_by(|a, b| a.0.total_cmp(&b.0)).unwrap();
            if worst.0 < 0.0015 {
                bad.push(format!("{} on {} woman {woman}: {:.1} mm at {}", WEAR[wear as usize], FACES[face as usize], worst.0 * 1000.0, worst.1));
            }
        }
        assert!(bad.is_empty(), "{} clip:\n{}", bad.len(), bad.join("\n"));
    }

    /// Whatever they wear, there is no gap between the clothes and the neck: at every height over the chest there is
    /// something all the way round, wider than the neck.
    #[test]
    fn every_outfit_joins_the_neck() {
        let mut bad = Vec::new();
        for k in 0..(CUTS.len() * 6) as u8 {
            let look = Look { made: 1, cut: k / 6, build: k % 3, woman: k % 6 > 2, hair: 13, gear: 3, ..Default::default() };
            let f = build(&look, &Suit([[200; 3]; 3]), Stance::Stands(0));
            let at = |i: u32| Vec3::from(f.clay.points[f.clay.idx[i as usize] as usize].pos);
            let base = f.neck.y - 0.030;
            for step in 0..10 {
                let y = base - 0.022 - 0.0045 * step as f32;
                let mut round = [false; 12];
                for t in (f.body[0]..f.body[0] + f.body[1]).step_by(3) {
                    let p = [at(t), at(t + 1), at(t + 2)];
                    let cut: Vec<Vec3> = [(0, 1), (1, 2), (2, 0)].iter().filter(|(a, b)| (p[*a].y > y) != (p[*b].y > y)).map(|(a, b)| p[*a].lerp(p[*b], (y - p[*a].y) / (p[*b].y - p[*a].y))).collect();
                    if let [a, b] = cut[..] {
                        for i in 0..=4 {
                            let q = a.lerp(b, i as f32 / 4.0) - f.neck;
                            // (Not the neck itself, nor an arm.)
                            if (0.036..0.150).contains(&q.x.hypot(q.z)) {
                                round[((q.z.atan2(q.x) / TAU + 0.5) * 12.0) as usize % 12] = true;
                            }
                        }
                    }
                }
                if round.contains(&false) {
                    bad.push(format!("{} build {} woman {}: open {:.0} mm below the neck", CUTS[look.cut as usize], look.build, look.woman, (base - y) * 1000.0));
                }
            }
        }
        assert!(bad.is_empty(), "{} gaps:\n{}", bad.len(), bad.join("\n"));
    }

    #[test]
    fn no_hair_goes_through_a_face() {
        let bad: Vec<String> = std::thread::scope(|s| {
            let all: Vec<_> = (0..HAIR.len() as u8).map(|hair| s.spawn(move || {
                let mut bad = Vec::new();
                for k in 0..64u8 {
                    let (face, woman, wear, dip) = (k % 4, k / 4 % 2 == 1, [0, 1, 2, 3][k as usize / 8 % 4], k / 32 * 2);
                    let look = Look { made: 1, hair, face, woman, wear, dip, gear: 3, ..Default::default() };
                    let f = build(&look, &Suit([[200; 3]; 3]), Stance::Sits);
                    // (Whatever they wear before their eyes, their hair is the same.)
                    if wear != 0 {
                        let bare = build(&Look { wear: 0, ..look }, &Suit([[200; 3]; 3]), Stance::Sits);
                        let of = |f: &Figure| -> Vec<[f32; 3]> { f.locks.iter().flat_map(|[a, n]| (*a..a + n).map(|i| f.clay.points[f.clay.idx[i as usize] as usize].pos)).collect() };
                        assert!(of(&f) == of(&bare), "{} is moved by {}", HAIR[hair as usize], WEAR[wear as usize]);
                    }
                    if let Some((d, at)) = pierced(&f, &look) {
                        bad.push(format!("{} {} woman {woman} {} dip {dip}: {:.1} mm at {at}", HAIR[hair as usize], FACES[face as usize], WEAR[wear as usize], d * 1000.0));
                    }
                }
                bad
            })).collect();
            all.into_iter().flat_map(|t| t.join().unwrap()).collect()
        });
        assert!(bad.is_empty(), "{} looks clip:\n{}", bad.len(), bad.join("\n"));
    }

    /// Where two surfaces of different colours lie in one another, both seen from the same side: which of them shows there
    /// changes with every step of the camera. How large that is all in all (m2), and where most of it is.
    fn fights(f: &Figure) -> (f32, Vec3, [[u8; 4]; 2]) {
        const CELL: f32 = 0.02;
        let near: f32 = 0.0004;
        let tris: Vec<([Vec3; 3], Vec3, [[u8; 4]; 3], f32)> = f.clay.idx.as_chunks::<3>().0.iter().filter_map(|t| {
            let p = t.map(|i| Vec3::from(f.clay.points[i as usize].pos));
            let n = (p[1] - p[0]).cross(p[2] - p[0]);
            (n.length() > 1e-8).then(|| (p, n.normalize(), t.map(|i| f.clay.points[i as usize].rgba), 0.5 * n.length()))
        }).collect();
        let cell = |p: Vec3| (p / CELL).floor().as_ivec3();
        let mut grid: std::collections::HashMap<glam::IVec3, Vec<u32>> = Default::default();
        for (k, (p, ..)) in tris.iter().enumerate() {
            let (a, b) = (cell(p[0].min(p[1]).min(p[2]) - near), cell(p[0].max(p[1]).max(p[2]) + near));
            for x in a.x..=b.x { for y in a.y..=b.y { for z in a.z..=b.z { grid.entry(glam::IVec3::new(x, y, z)).or_default().push(k as u32); } } }
        }
        // (Whether anything is right before it: then nobody sees it.)
        let hidden = |q: Vec3, n: Vec3| (1..40).any(|i| {
            let (a, b) = (q + n * (0.001 + (i - 1) as f32 * 0.005), q + n * (0.001 + i as f32 * 0.005));
            [cell(a), cell(b)].iter().any(|c| grid.get(c).is_some_and(|l| l.iter().any(|&j| {
                let (r, m, ..) = &tris[j as usize];
                let (x, y) = (m.dot(a - r[0]), m.dot(b - r[0]));
                x * y < 0.0 && { let h = a.lerp(b, x / (x - y)); (0..3).all(|i| (r[(i + 1) % 3] - r[i]).cross(h - r[i]).dot(*m) > 0.0) }
            })))
        });
        let (mut sum, mut worst) = (0.0f32, (0.0f32, Vec3::ZERO, [[0; 4]; 2]));
        for (k, (p, n, c, area)) in tris.iter().enumerate() {
            let mut pair = [[0u8; 4]; 2];
            const AT: [[f32; 3]; 4] = [[0.334, 0.333, 0.333], [0.8, 0.1, 0.1], [0.1, 0.8, 0.1], [0.1, 0.1, 0.8]];
            #[allow(clippy::blocks_in_conditions)]
            let hit = AT.iter().filter(|w| {
                let q = p[0] * w[0] + p[1] * w[1] + p[2] * w[2];
                grid.get(&cell(q)).is_some_and(|l| l.iter().any(|&j| {
                    let (r, m, d, _) = &tris[j as usize];
                    j as usize != k && m.dot(*n) > 0.995 && m.dot(q - r[0]).abs() < near && (0..3).all(|i| (r[(i + 1) % 3] - r[i]).cross(q - r[i]).dot(*m) > 1e-9) && {
                        // (The two shades just there: hair is dyed along its length.)
                        let all = m.dot((r[1] - r[0]).cross(r[2] - r[0]));
                        let x: [f32; 3] = std::array::from_fn(|i| (r[(i + 2) % 3] - r[(i + 1) % 3]).cross(q - r[(i + 1) % 3]).dot(*m) / all);
                        let mix = |c: &[[u8; 4]; 3], w: [f32; 3]| std::array::from_fn::<u8, 4, _>(|h| (0..3).map(|i| c[i][h] as f32 * w[i]).sum::<f32>() as u8);
                        pair = [mix(c, *w.first_chunk().unwrap()), mix(d, x)];
                        pair[0].iter().zip(&pair[1]).any(|(a, b)| a.abs_diff(*b) > 20)
                    }
                })) && !hidden(q, *n)
            }).count() as f32 / AT.len() as f32 * area;
            sum += hit;
            if hit > worst.0 {
                worst = (hit, (p[0] + p[1] + p[2]) / 3.0, pair);
            }
        }
        (sum, worst.1, worst.2)
    }

    /// No two colours lie in one plane on anybody, whatever they wear: it would flicker. (Spots smaller than a thumbnail,
    /// where one thing goes slantwise into another, are let be.)
    #[test]
    fn nothing_flickers() {
        let suit = Suit([[70, 120, 220], [240, 240, 240], [230, 140, 40]]);
        let of = |look: &Look| build(look, &suit, Stance::Stands(0));
        let mut all: Vec<(String, Look)> = Vec::new();
        for hair in 0..HAIR.len() as u8 {
            for gear in 0..3u8 {
                all.push((format!("{} with {}", HAIR[hair as usize], GEAR[gear as usize]), Look { made: 1, hair, gear, tint: 3, dip: 1, second: 5, ..Default::default() }));
            }
        }
        for k in 0..(CUTS.len() * 6) as u8 {
            all.push((format!("{} on build {}", CUTS[k as usize / 6], k % 6), Look { made: 1, hair: 13, gear: 3, cut: k / 6, build: k % 3, woman: k % 6 > 2, bare: k % 2 == 0, ..Default::default() }));
        }
        for k in 1..BEARDS.len().max(WEAR.len()).max(EARS.len()) as u8 {
            all.push((format!("beard {k}, glasses, ears"), Look { made: 1, hair: 13, gear: 3, beard: k % BEARDS.len() as u8, wear: k % WEAR.len() as u8, ears: k % EARS.len() as u8, face: k % 4, ..Default::default() }));
        }
        let bad: Vec<String> = std::thread::scope(|s| {
            let t: Vec<_> = all.chunks(all.len().div_ceil(4)).map(|c| s.spawn(move || c.iter().filter_map(|(n, l)| { let f = of(l); let (a, at, c) = fights(&f); (a > 8e-5).then(|| format!("{n}: {:.1} mm2, at {:.3} from the neck, {c:?}", a * 1e6, at - f.neck)) }).collect::<Vec<_>>())).collect();
            t.into_iter().flat_map(|t| t.join().unwrap()).collect()
        });
        assert!(bad.is_empty(), "{} flicker:\n{}", bad.len(), bad.join("\n"));
    }
}
