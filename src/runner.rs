//! What kind of runner somebody is, and what they make of the holes they see. Seeing them is up to VISION: how soon, how
//! many, and how big they really are. What is done about one is up to the kind of runner, and to how clever they are.

use crate::play::Man;
use crate::traits::{AGILITY, INTELLIGENCE, SPEED, STRENGTH, VISION};
use crate::Athlete;

/// Waits behind the others until something opens.
pub const PATIENT: u32 = 0;
/// Hits it where it was drawn up, at once and flat out.
pub const DOWNHILL: u32 = 1;
/// Takes it outside as soon as it looks closed.
pub const BOUNCER: u32 = 2;
pub const STYLES: [&str; 3] = ["PATIENT", "DOWNHILL", "BOUNCER"];

/// The kind that goes with what somebody is best at.
pub fn style(a: &Athlete) -> u32 {
    let t = |k: usize| a.top[k];
    let all = [0.5 * (t(VISION) + t(INTELLIGENCE)), t(STRENGTH) + (a.mass - 92.0) * 0.25, 0.5 * (t(SPEED) + t(AGILITY))];
    // (What stands out by its own measure, not by the others'.)
    let mean = [81.5, 88.5, 87.5];
    (0..3).max_by(|x, y| (all[*x] - mean[*x]).total_cmp(&(all[*y] - mean[*y]))).unwrap_or(0) as u32
}

/// How they weigh one hole against another.
pub struct Taste {
    /// What a metre away from where it was drawn up costs, and what each metre further outside is worth.
    pub strays: f32,
    pub wide: f32,
    /// What it costs them to go across instead of ahead.
    pub across: f32,
    /// With no more room than this they wait for it, until then (s), at this share of their speed.
    pub waits: f32,
    pub until: f32,
    pub slow: f32,
    /// By how much they take room for more or less than it is (m), and how far to each side they look for it (m).
    pub errs: f32,
    pub looks: f32,
}

pub fn taste(m: &Man) -> Taste {
    let of = |k: usize| m.a.live[k] / 99.0;
    let (sees, smart) = (of(VISION), ((of(INTELLIGENCE) - 0.45) / 0.45).clamp(0.0, 1.0));
    let errs = 0.9 * (1.0 - sees);
    let looks = 2.0 + 6.5 * ((sees - 0.45) / 0.45).clamp(0.0, 1.0);
    match m.a.style {
        // (Too patient, if it isn't up to much.)
        PATIENT => Taste { strays: 0.20, wide: 0.0, across: 0.30, waits: 1.05 + 0.45 * (1.0 - smart), until: 3.2 + 0.5 * (1.0 - smart), slow: 0.48, errs, looks },
        // (Straight into them, unless it knows better.)
        DOWNHILL => Taste { strays: 0.46 - 0.22 * smart, wide: 0.0, across: 0.36, waits: 0.02, until: 1.6, slow: 0.85, errs, looks: looks * (0.55 + 0.45 * smart) },
        // (Outside, whether there is anything or not; the clever ones only if there is.)
        _ => Taste { strays: 0.03, wide: 0.40 - 0.20 * smart, across: 0.12, waits: 0.0, until: 0.0, slow: 1.0, errs, looks: looks + 3.0 },
    }
}
