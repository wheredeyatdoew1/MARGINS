//! What a pilot's face can do, and when: numbers only ([`crate::mien`] draws them).

use serde::{Deserialize, Serialize};
use std::sync::LazyLock;

/// One face: lids and pupils, brows, what else shows, and how the head is held (degrees, and how much it trembles).
#[derive(Clone, Copy)]
pub struct Face {
    pub name: &'static str,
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
    /// Eyes that are none ([`STARS`] and so on; 0: they are), a mouth by name, how far the red goes ([`FLUSH`]), and what
    /// else shows ([`EXTRA`], a bit each).
    odd: u8,
    mouth: &'static str,
    flush: u8,
    extra: u8,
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
    pub fn odd(&self) -> u8 { self.odd }
    pub fn mouth(&self) -> &'static str { self.mouth }
    pub fn flush(&self) -> u8 { self.flush }
    pub fn has(&self, extra: usize) -> bool { self.extra >> extra & 1 == 1 }
}

const REST: Face = Face { name: "", top: 1.0, bot: 0.0, tilt: 0.0, arc: 0.0, squeeze: 0.0, spiral: 0.0, wink: 0.0, pupil: 1.0, x: 0.0, y: 0.0, brow: 0.0, slant: 0.0, bend: 0.25, lift: 0.0, blush: 0.0, sweat: 0.0, tear: 0.0, odd: 0, mouth: "", flush: 0, extra: 0, nod: 0.0, turn: 0.0, roll: 0.0, shake: 0.0 };


pub const LIBRARY: [Face; 16] = [
    Face { name: "calm", mouth: "calm", top: 0.86, bot: 0.02, ..REST },
    Face { name: "bored", mouth: "bored", top: 0.46, y: -0.10, brow: -0.04, bend: 0.05, roll: 5.0, nod: 3.0, ..REST },
    Face { name: "smirk", mouth: "smirk", top: 0.72, bot: 0.14, tilt: 0.16, lift: 0.13, x: 0.10, roll: -5.0, turn: -6.0, ..REST },
    Face { name: "focus", mouth: "focus", top: 0.70, bot: 0.20, tilt: 0.24, slant: 0.20, brow: -0.09, bend: 0.06, pupil: 0.94, nod: 4.0, ..REST },
    Face { name: "glare", mouth: "glare", top: 0.58, bot: 0.26, tilt: 0.50, slant: 0.46, brow: -0.15, bend: 0.0, pupil: 0.80, nod: 8.0, ..REST },
    Face { name: "grit", mouth: "grit", top: 0.62, bot: 0.30, tilt: 0.44, slant: 0.42, brow: -0.13, bend: 0.02, pupil: 0.84, sweat: 0.6, shake: 0.5, nod: 6.0, ..REST },
    Face { name: "squeeze", mouth: "squeeze", squeeze: 1.0, slant: 0.36, brow: -0.16, sweat: 1.0, shake: 1.0, nod: 7.0, roll: 4.0, ..REST },
    Face { name: "worry", mouth: "worry", top: 0.96, tilt: -0.24, slant: -0.34, brow: 0.06, bend: 0.10, pupil: 0.80, sweat: 1.0, x: 0.12, turn: 5.0, ..REST },
    Face { name: "gasp", mouth: "gasp", top: 1.18, slant: -0.10, brow: 0.24, bend: 0.34, pupil: 0.62, nod: -6.0, ..REST },
    Face { name: "wince", mouth: "wince", top: 0.60, bot: 0.30, wink: 1.0, tilt: 0.20, slant: 0.26, brow: -0.10, roll: 9.0, turn: 8.0, nod: 5.0, ..REST },
    Face { name: "dazed", mouth: "dazed", spiral: 1.0, slant: -0.16, brow: 0.10, roll: -10.0, nod: 6.0, ..REST },
    Face { name: "grin", mouth: "grin", top: 0.92, bot: 0.40, brow: 0.12, bend: 0.40, blush: 0.5, nod: -3.0, ..REST },
    Face { name: "laugh", mouth: "laugh", top: 0.02, arc: 1.0, brow: 0.16, bend: 0.42, blush: 1.0, nod: -9.0, roll: 4.0, ..REST },
    Face { name: "sulk", mouth: "sulk", top: 0.62, tilt: 0.10, slant: 0.18, brow: -0.06, x: 0.42, y: 0.06, blush: 0.6, turn: 14.0, roll: 4.0, ..REST },
    Face { name: "sad", mouth: "sad", top: 0.70, tilt: -0.42, slant: -0.44, brow: 0.02, bend: 0.08, y: -0.20, tear: 1.0, nod: 9.0, ..REST },
    Face { name: "shout", mouth: "shout", top: 0.98, bot: 0.06, tilt: 0.52, slant: 0.50, brow: -0.03, bend: 0.02, pupil: 0.74, shake: 0.6, nod: -2.0, ..REST },
];

/// Looking down at something they are fond of.
pub const FOND: Face = Face { name: "fond", top: 0.66, bot: 0.10, x: 0.05, y: -0.46, brow: 0.05, bend: 0.32, blush: 0.3, ..REST };

pub fn named(n: &str) -> Face {
    LIBRARY.iter().find(|f| f.name == n).copied().unwrap_or(LIBRARY[0])
}

/// What a pilot's face does when (robots/minds.json).
#[derive(Deserialize)]
pub struct Slot {
    pub id: String,
    /// What it is called where it can be changed, and when it is.
    pub name: String,
    pub when: String,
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

// ---- Put together by hand ----
/// Eyes that are something else.
pub const STARS: u8 = 1;
pub const HEARTS: u8 = 2;
pub const CROSSES: u8 = 3;
pub const DOTS: u8 = 4;
pub const BLANK: u8 = 5;
pub const LINES: u8 = 6;
pub const STREAMS: u8 = 7;
pub const SHINY: u8 = 8;
pub const TINY: u8 = 9;

/// What eyes can do, whatever shape they have: what it is called, and a face that has it.
pub const LOOKS: [(&str, Face); 25] = [
    ("open", LIBRARY[0]), ("half shut", LIBRARY[1]), ("sly", LIBRARY[2]), ("narrow", LIBRARY[3]), ("fierce", LIBRARY[4]),
    ("strained", LIBRARY[5]), ("worried", LIBRARY[7]), ("wide", LIBRARY[8]), ("happy", LIBRARY[11]), ("aside", LIBRARY[13]),
    ("downcast", LIBRARY[14]), ("raging", LIBRARY[15]), ("wink", Face { top: 0.86, bot: 0.10, wink: 1.0, ..REST }), ("laughing", LIBRARY[12]), ("squeezed", LIBRARY[6]),
    ("dizzy", LIBRARY[10]), ("stars", Face { odd: STARS, ..REST }), ("hearts", Face { odd: HEARTS, ..REST }), ("crosses", Face { odd: CROSSES, ..REST }), ("dots", Face { odd: DOTS, ..REST }),
    ("blank", Face { odd: BLANK, top: 1.0, ..REST }), ("lines", Face { odd: LINES, ..REST }), ("in tears", Face { odd: STREAMS, ..REST }), ("sparkling", Face { odd: SHINY, top: 1.12, ..REST }), ("pinpoints", Face { odd: TINY, top: 1.16, pupil: 0.20, ..REST }),
];
/// The same of brows.
pub const FROWNS: [(&str, Face); 10] = [
    ("flat", LIBRARY[0]), ("low", LIBRARY[1]), ("one up", LIBRARY[2]), ("drawn in", LIBRARY[3]), ("angry", LIBRARY[4]),
    ("furious", LIBRARY[15]), ("worried", LIBRARY[7]), ("raised", LIBRARY[8]), ("sad", LIBRARY[14]), ("happy", LIBRARY[12]),
];
/// Mouths: what each is called, and by which name [`crate::mien`] knows it.
pub const MOUTHS: [(&str, &str); 25] = [
    ("small smile", "calm"), ("flat", "bored"), ("smirk", "smirk"), ("set", "focus"), ("scowl", "glare"),
    ("frown", "sad"), ("pout", "sulk"), ("wavy", "worry"), ("zigzag", "squeeze"), ("clenched", "grit"),
    ("crooked", "wince"), ("loose", "dazed"), ("small o", "gasp"), ("big o", "wow"), ("grin", "grin"),
    ("laugh", "laugh"), ("shout", "shout"), ("cat", "cat"), ("tongue out", "tongue"), ("fangs", "fangs"),
    ("triangle", "triangle"), ("drool", "drool"), ("whistle", "whistle"), ("bitten lip", "bite"), ("beaming", "beam"),
];
pub const FLUSH: [&str; 5] = ["none", "a little", "strong", "all across", "round"];
pub const EXTRA: [&str; 8] = ["sweat", "tears", "vein", "steam", "sparkles", "gloom", "question", "shock"];
pub const SWEAT: usize = 0;
pub const TEARS: usize = 1;
pub const VEIN: usize = 2;
pub const STEAM: usize = 3;
pub const SPARKLES: usize = 4;
pub const GLOOM: usize = 5;
pub const QUESTION: usize = 6;
pub const SHOCK: usize = 7;
/// How a head is held: nod, turn, roll (degrees).
pub const HELD: [(&str, [f32; 3]); 5] = [("straight", [0.0; 3]), ("chin up", [-8.0, 0.0, 0.0]), ("chin down", [8.0, 0.0, 0.0]), ("tilted", [2.0, 4.0, 10.0]), ("turned away", [2.0, 14.0, 4.0])];
/// How much it trembles.
pub const SHAKES: [(&str, f32); 5] = [("still", 0.0), ("a little", 0.5), ("some", 1.0), ("a lot", 2.2), ("like mad", 4.2)];

/// A face somebody was given for a slot in place of the one their temper has: each part of it by its number in the lists
/// above. (`on`: 0, they have none of their own.)
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default, Serialize, Deserialize)]
#[serde(from = "[u8; 8]", into = "[u8; 8]")]
pub struct Own {
    pub on: u8,
    pub eyes: u8,
    pub brows: u8,
    pub mouth: u8,
    pub flush: u8,
    pub extra: u8,
    pub held: u8,
    pub shake: u8,
}
impl From<[u8; 8]> for Own {
    fn from([on, eyes, brows, mouth, flush, extra, held, shake]: [u8; 8]) -> Own {
        Own { on, eyes, brows, mouth, flush, extra, held, shake }
    }
}
impl From<Own> for [u8; 8] {
    fn from(o: Own) -> [u8; 8] {
        [o.on, o.eyes, o.brows, o.mouth, o.flush, o.extra, o.held, o.shake]
    }
}

impl Own {
    /// The one of these that comes nearest to a face of the library: where somebody begins who wants to change it.
    pub fn like(f: &Face) -> Own {
        // (Some of them share eyes, or brows.)
        let own = |list: &[(&str, Face)], others: &[(&str, &str)]| -> u8 {
            let n = others.iter().find(|o| o.0 == f.name).map_or(f.name, |o| o.1);
            list.iter().position(|x| x.1.name == n).unwrap_or(0) as u8
        };
        let near = |of: f32, list: &[f32]| (0..list.len()).min_by(|a, b| (list[*a] - of).abs().total_cmp(&(list[*b] - of).abs())).unwrap_or(0) as u8;
        let held = (0..HELD.len()).min_by(|a, b| {
            let far = |k: &usize| { let h = HELD[*k].1; (h[0] - f.nod).abs() + (h[1] - f.turn).abs() + (h[2].abs() - f.roll.abs()).abs() };
            far(a).total_cmp(&far(b))
        }).unwrap_or(0) as u8;
        Own {
            on: 1,
            eyes: if f.name == "wince" { 12 } else { own(&LOOKS, &[]) },
            brows: own(&FROWNS, &[("grit", "glare"), ("squeeze", "glare"), ("wince", "focus"), ("dazed", "gasp"), ("grin", "laugh"), ("sulk", "bored")]),
            mouth: MOUTHS.iter().position(|m| m.1 == f.mouth).unwrap_or(0) as u8,
            flush: if f.blush > 0.8 { 2 } else { (f.blush > 0.2) as u8 },
            extra: (f.sweat > 0.05) as u8 | ((f.tear > 0.05) as u8) << TEARS,
            held,
            shake: near(f.shake, &SHAKES.map(|s| s.1)),
        }
    }

    pub fn face(&self) -> Face {
        let e = LOOKS[self.eyes as usize % LOOKS.len()].1;
        let b = FROWNS[self.brows as usize % FROWNS.len()].1;
        let [nod, turn, roll] = HELD[self.held as usize % HELD.len()].1;
        Face {
            name: "own", brow: b.brow, slant: b.slant, bend: b.bend, lift: b.lift,
            mouth: MOUTHS[self.mouth as usize % MOUTHS.len()].1, blush: 0.0, flush: self.flush % FLUSH.len() as u8, sweat: 0.0, tear: 0.0, extra: self.extra,
            nod, turn, roll, shake: SHAKES[self.shake as usize % SHAKES.len()].1, ..e
        }
    }
}

/// The faces of somebody with this temper who may have some of their own.
pub fn theirs(own: &[Own; 8], temper: u32) -> [Face; 8] {
    let all = set(temper);
    std::array::from_fn(|k| if own[k].on > 0 { own[k].face() } else { all[k] })
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Every face there is can be taken apart and comes out much the same, and what is kept of one is short.
    #[test]
    fn a_face_is_made_of_parts() {
        for f in &LIBRARY {
            let o = Own::like(f);
            let g = o.face();
            assert_eq!(g.mouth, f.mouth, "{}", f.name);
            assert!((g.top - f.top).abs() < 0.3 && (g.slant - f.slant).abs() < 0.20 && (g.shake - f.shake).abs() < 0.2, "{}: {o:?}", f.name);
            assert_eq!((g.spiral, g.squeeze, g.arc), (f.spiral, f.squeeze, f.arc), "{}", f.name);
        }
        let o = Own { on: 1, eyes: 16, brows: 7, mouth: 18, flush: 4, extra: 17, held: 3, shake: 4 };
        let text = serde_json::to_string(&o).unwrap();
        assert_eq!(text, "[1,16,7,18,4,17,3,4]");
        assert_eq!(serde_json::from_str::<Own>(&text).unwrap(), o);
        let mut own = [Own::default(); 8];
        assert!(theirs(&own, 2).iter().zip(&set(2)).all(|(a, b)| a.name == b.name));
        own[5] = o;
        assert!(theirs(&own, 2)[5].shake > 4.0 && theirs(&own, 2)[4].name == set(2)[4].name);
    }
}
