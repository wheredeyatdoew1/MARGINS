//! Who really plays in a match that is part of a league: everybody who is dressed, as they are that week. It lies beside
//! the [`crate::play::Play`]; a match without one draws everybody from its own seed.

use crate::traits::{COUNT, Row};
use crate::wear::{MOST, ZONES};
use bytemuck::{Pod, Zeroable};
use russet_ecs::World;
use serde::{Deserialize, Serialize};

/// One of them. Their order in a club is that of the sheet ([`crate::league::SHEET`]).
#[derive(Debug, Clone, Copy, PartialEq, Pod, Zeroable, Serialize, Deserialize)]
#[repr(C)]
pub struct One {
    pub top: Row,
    pub gap: Row,
    /// What is still wrong with them from before.
    pub worn: [f32; ZONES],
    /// Hot or cold (-1 to 1), how they take things ([`crate::temper`]), and whether she is a woman.
    pub form: f32,
    pub temper: u32,
    pub woman: u32,
    /// Left-handed ([`lefty`]).
    pub left: u32,
    /// Their number in the league.
    pub uid: u32,
    /// What they are like more closely, from 1 ([`crate::league::people::CHARACTERS`]).
    #[serde(default)]
    pub nature: u32,
}

/// About one in nine is left-handed: whether whoever has this number is.
pub fn lefty(n: u32) -> bool {
    let n = (n ^ n >> 15).wrapping_mul(0x85eb_ca6b);
    (n ^ n >> 13).wrapping_mul(0xc2b2_ae35) >> 8 & 0xffff < 7300
}

/// What the coaches of a club like to do (0 to 1): whether the head coach lets the others call the plays, and what they
/// would call; what the one for the attack would; how often the defense comes and how close it covers; and what is tried
/// with kicks. The last one says that there is somebody at all.
pub type Likes = [f32; 14];
pub const LETS: usize = 0;
pub const HEAD_PASS: usize = 1;
pub const HEAD_DEEP: usize = 2;
pub const HEAD_BOLD: usize = 3;
pub const BOLD: usize = 4;
pub const PASS: usize = 5;
pub const DEEP: usize = 6;
pub const BLITZ: usize = 7;
pub const PRESS: usize = 8;
pub const FAKE: usize = 9;
pub const ONSIDE: usize = 10;
pub const TWO: usize = 11;
pub const OUT: usize = 12;
pub const KNOWN: usize = 13;
/// Nobody in particular.
pub const ANYBODY: Likes = [0.5, 0.5, 0.5, 0.5, 0.5, 0.5, 0.5, 0.5, 0.5, 0.0, 0.0, 0.0, 0.5, 1.0];

/// Who calls the next play of the attack, and what they want: the head coach (`true`) as often as they don't leave it to
/// the others, more so when it is close. `u`: a die.
pub fn head_calls(l: &Likes, matters: bool, u: f32) -> bool {
    u < (1.0 - l[LETS]) * if matters { 1.15 } else { 0.85 }
}

#[derive(Debug, Clone, Copy, PartialEq, Pod, Zeroable, Serialize, Deserialize)]
#[repr(C)]
pub struct Cast {
    pub game: u32,
    pub pad: u32,
    #[serde(default)]
    pub likes: [Likes; 2],
    #[serde(with = "crate::wear::long")]
    pub club: [[One; MOST]; 2],
}

impl Default for Cast {
    fn default() -> Self {
        Zeroable::zeroed()
    }
}

impl Cast {
    pub fn one(&self, club: usize, k: usize) -> &One {
        &self.club[club & 1][k % MOST]
    }
}

/// The one of this world, if it has any.
pub fn of(w: &World) -> Option<Cast> {
    w.query_ref::<&Cast>().next().copied()
}

const _: () = assert!(std::mem::size_of::<One>() == 4 * (2 * COUNT + ZONES + 6));
