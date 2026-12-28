//! What is written down of a game, play by play, whether it was really played ([`super::book`]) or only worked out
//! ([`super::sim`]): the box score, the papers, the crowd and the interviews all come from this and nothing else.

use super::people::{Line, Uid};
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

/// How a play ended.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum End {
    Tackled,
    Out,
    Incomplete,
    Dropped,
    Sack,
    Picked,
    /// Picked and taken all the way back.
    PickSix,
    /// The ball came out: the others have it, or they fell on it themselves.
    Lost,
    Kept,
    Touchdown,
    Safety,
    Flag,
}

#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct Snap {
    pub quarter: u8,
    pub left: f32,
    /// Who has the ball (0: home, 1: away).
    pub side: u8,
    pub down: u8,
    pub togo: i32,
    /// Yards from their own goal line, and how far it went.
    pub at: i32,
    pub yards: i32,
    pub pass: bool,
    /// Who threw it; who ran with it or was thrown to; who brought them down; who picked it, knocked it away or out.
    pub passer: Uid,
    pub ball: Uid,
    pub stop: Uid,
    pub other: Uid,
    pub end: End,
    /// Points after it, home and away.
    pub score: [u32; 2],
    /// It was enough for a new set of downs; it was the fourth and wasn't.
    pub first: bool,
    pub stopped: bool,
}

/// Nobody.
pub const NONE: Uid = 0;

impl Snap {
    pub fn turnover(&self) -> bool {
        matches!(self.end, End::Picked | End::PickSix | End::Lost)
    }
    pub fn caught(&self) -> bool {
        self.pass && !matches!(self.end, End::Incomplete | End::Dropped | End::Sack | End::Picked | End::PickSix | End::Flag)
    }
    /// How much of a moment it was (0: nothing, 1: a good play, 2: a big one, 3: everybody is on their feet).
    pub fn weight(&self) -> u32 {
        match self.end {
            End::Touchdown | End::PickSix => 3,
            End::Picked | End::Lost | End::Safety => 3,
            _ if self.yards >= 25 && self.end != End::Flag => 2,
            _ if self.stopped => 2,
            End::Sack => 1,
            _ if self.yards >= 11 && self.end != End::Flag => 1,
            End::Dropped | End::Kept => 1,
            _ => 0,
        }
    }
}

/// What the plays add up to, by person. `who`: the fifteen of each side, those who began first.
pub fn sums(snaps: &[Snap], who: &[Vec<Uid>; 2]) -> BTreeMap<Uid, Line> {
    let mut all: BTreeMap<Uid, Line> = BTreeMap::new();
    let n = snaps.len() as u32;
    for side in who {
        for (k, u) in side.iter().enumerate() {
            let l = all.entry(*u).or_default();
            l.snaps = if k < 11 { n } else { 0 };
            l.games = (k < 11) as u32;
        }
    }
    let mut to = |u: Uid, f: &mut dyn FnMut(&mut Line)| {
        if u != NONE {
            let l = all.entry(u).or_default();
            l.games = 1;
            f(l);
        }
    };
    for s in snaps.iter().filter(|s| s.end != End::Flag) {
        let td = s.end == End::Touchdown;
        if s.pass {
            if s.end == End::Sack {
                to(s.passer, &mut |l| l.sacked += 1);
                to(s.stop, &mut |l| { l.sacks += 1; l.tackles += 1; });
                continue;
            }
            let caught = s.caught();
            to(s.passer, &mut |l| {
                l.att += 1;
                if caught {
                    l.cmp += 1;
                    l.pass += s.yards;
                    l.pass_td += td as u32;
                    l.long[2] = l.long[2].max(s.yards);
                }
                l.picked += matches!(s.end, End::Picked | End::PickSix) as u32;
            });
            to(s.ball, &mut |l| {
                l.tgt += 1;
                l.drops += (s.end == End::Dropped) as u32;
                if caught {
                    l.rec += 1;
                    l.recv += s.yards;
                    l.recv_td += td as u32;
                    l.long[1] = l.long[1].max(s.yards);
                }
            });
            match s.end {
                End::Picked | End::PickSix => to(s.other, &mut |l| l.ints += 1),
                End::Incomplete => to(s.other, &mut |l| l.broke_up += 1),
                _ => {}
            }
        } else {
            to(s.ball, &mut |l| {
                l.car += 1;
                l.rush += s.yards;
                l.rush_td += td as u32;
                l.long[0] = l.long[0].max(s.yards);
            });
        }
        if matches!(s.end, End::Lost | End::Kept) {
            to(s.ball, &mut |l| l.fum += 1);
            to(s.other, &mut |l| l.forced += 1);
            if s.end == End::Lost {
                to(s.stop, &mut |l| l.fell_on += 1);
            }
        } else if matches!(s.end, End::Tackled | End::Safety) {
            to(s.stop, &mut |l| l.tackles += 1);
        }
    }
    all
}

/// What a team did in all: yards, passing, running, first downs, turnovers, sacks taken, thirds made and tried.
#[derive(Debug, Clone, Copy, Default, PartialEq, Serialize, Deserialize)]
pub struct Totals {
    pub yards: i32,
    pub pass: i32,
    pub rush: i32,
    pub firsts: u32,
    pub away: u32,
    pub sacked: u32,
    pub thirds: [u32; 2],
    pub plays: u32,
}

pub fn totals(snaps: &[Snap]) -> [Totals; 2] {
    let mut t = [Totals::default(); 2];
    for s in snaps.iter().filter(|s| s.end != End::Flag) {
        let q = &mut t[s.side as usize & 1];
        q.plays += 1;
        if s.pass && (s.caught() || s.end == End::Sack) {
            q.pass += s.yards;
        } else if !s.pass {
            q.rush += s.yards;
        }
        q.yards = q.pass + q.rush;
        q.firsts += s.first as u32;
        q.away += s.turnover() as u32;
        q.sacked += (s.end == End::Sack) as u32;
        if s.down == 3 {
            q.thirds[1] += 1;
            q.thirds[0] += s.first as u32;
        }
    }
    t
}

/// Points at the end of each quarter, home and away.
pub fn quarters(snaps: &[Snap]) -> [[u32; 2]; 4] {
    let mut out = [[0; 2]; 4];
    for s in snaps {
        for q in out.iter_mut().skip(s.quarter.clamp(1, 4) as usize - 1) {
            *q = s.score;
        }
    }
    out
}

/// The field as people say it: "OWN 35", "MIDFIELD", "THEIR 12".
pub fn spot(at: i32) -> String {
    match at {
        50 => "MIDFIELD".into(),
        a if a < 50 => format!("OWN {}", a.max(1)),
        a => format!("THEIR {}", (100 - a).max(1)),
    }
}
