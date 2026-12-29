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
    /// Their number in the league.
    pub uid: u32,
}

#[derive(Debug, Clone, Copy, PartialEq, Pod, Zeroable, Serialize, Deserialize)]
#[repr(C)]
pub struct Cast {
    pub game: u32,
    pub pad: u32,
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

const _: () = assert!(std::mem::size_of::<One>() == 4 * (2 * COUNT + ZONES + 4));
