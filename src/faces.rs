//! What a pilot's face can do, and when: numbers only ([`crate::mien`] draws them).

use serde::Deserialize;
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

const REST: Face = Face { name: "", top: 1.0, bot: 0.0, tilt: 0.0, arc: 0.0, squeeze: 0.0, spiral: 0.0, wink: 0.0, pupil: 1.0, x: 0.0, y: 0.0, brow: 0.0, slant: 0.0, bend: 0.25, lift: 0.0, blush: 0.0, sweat: 0.0, tear: 0.0, nod: 0.0, turn: 0.0, roll: 0.0, shake: 0.0 };


pub const LIBRARY: [Face; 16] = [
    Face { name: "calm", top: 0.86, bot: 0.02, ..REST },
    Face { name: "bored", top: 0.46, y: -0.10, brow: -0.04, bend: 0.05, roll: 5.0, nod: 3.0, ..REST },
    Face { name: "smirk", top: 0.72, bot: 0.14, tilt: 0.16, lift: 0.13, x: 0.10, roll: -5.0, turn: -6.0, ..REST },
    Face { name: "focus", top: 0.70, bot: 0.20, tilt: 0.24, slant: 0.20, brow: -0.09, bend: 0.06, pupil: 0.94, nod: 4.0, ..REST },
    Face { name: "glare", top: 0.58, bot: 0.26, tilt: 0.50, slant: 0.46, brow: -0.15, bend: 0.0, pupil: 0.80, nod: 8.0, ..REST },
    Face { name: "grit", top: 0.62, bot: 0.30, tilt: 0.44, slant: 0.42, brow: -0.13, bend: 0.02, pupil: 0.84, sweat: 0.6, shake: 0.5, nod: 6.0, ..REST },
    Face { name: "squeeze", squeeze: 1.0, slant: 0.36, brow: -0.16, sweat: 1.0, shake: 1.0, nod: 7.0, roll: 4.0, ..REST },
    Face { name: "worry", top: 0.96, tilt: -0.24, slant: -0.34, brow: 0.06, bend: 0.10, pupil: 0.80, sweat: 1.0, x: 0.12, turn: 5.0, ..REST },
    Face { name: "gasp", top: 1.18, slant: -0.10, brow: 0.24, bend: 0.34, pupil: 0.62, nod: -6.0, ..REST },
    Face { name: "wince", top: 0.60, bot: 0.30, wink: 1.0, tilt: 0.20, slant: 0.26, brow: -0.10, roll: 9.0, turn: 8.0, nod: 5.0, ..REST },
    Face { name: "dazed", spiral: 1.0, slant: -0.16, brow: 0.10, roll: -10.0, nod: 6.0, ..REST },
    Face { name: "grin", top: 0.92, bot: 0.40, brow: 0.12, bend: 0.40, blush: 0.5, nod: -3.0, ..REST },
    Face { name: "laugh", top: 0.02, arc: 1.0, brow: 0.16, bend: 0.42, blush: 1.0, nod: -9.0, roll: 4.0, ..REST },
    Face { name: "sulk", top: 0.62, tilt: 0.10, slant: 0.18, brow: -0.06, x: 0.42, y: 0.06, blush: 0.6, turn: 14.0, roll: 4.0, ..REST },
    Face { name: "sad", top: 0.70, tilt: -0.42, slant: -0.44, brow: 0.02, bend: 0.08, y: -0.20, tear: 1.0, nod: 9.0, ..REST },
    Face { name: "shout", top: 0.98, bot: 0.06, tilt: 0.52, slant: 0.50, brow: -0.03, bend: 0.02, pupil: 0.74, shake: 0.6, nod: -2.0, ..REST },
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
