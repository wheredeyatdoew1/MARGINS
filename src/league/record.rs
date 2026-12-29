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
    /// Caught, but not in bounds.
    Wide,
    // The rest only after a kick. Between the posts, not between them, and into somebody right in front of the foot.
    Good,
    Missed,
    Blocked,
    /// Brought back as far as it went (or down where it came down), waved for, dead where those who kicked it touched it.
    Back,
    Fair,
    Downed,
    Touchback,
    /// Kicked off over a sideline.
    Astray,
    /// Those who kicked it have it again.
    Ours,
    /// Brought all the way back.
    House,
}

/// What kind of kick a play was, or the try after a touchdown that was run or thrown.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
pub enum Kick {
    #[default]
    No,
    Punt,
    Goal,
    Point,
    Off,
    Onside,
    Two,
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
    /// A kick: `ball` is whoever kicked it, `other` whoever brought it back or got in its way, `yards` how far it came
    /// back, and `far` how far it was kicked, or how far from the posts. `off`: what it went off, or past ([`crate::kicks`]).
    #[serde(default)]
    pub kick: Kick,
    #[serde(default)]
    pub far: i32,
    #[serde(default)]
    pub off: u8,
    /// Who called it: the coordinator (0), the head coach as the coordinator would have (1), or over their head (2).
    #[serde(default, skip_serializing_if = "nobody")]
    pub caller: u8,
}
fn nobody(x: &u8) -> bool {
    *x == 0
}

/// Nobody.
pub const NONE: Uid = 0;

impl Snap {
    /// It counts for the books like any run or pass (not a flag, a kick or a try).
    pub fn counts(&self) -> bool {
        self.end != End::Flag && self.kick == Kick::No
    }
    /// The ball was really kicked.
    pub fn kicked(&self) -> bool {
        !matches!(self.kick, Kick::No | Kick::Two)
    }
    /// How far ahead those who had the ball are after it.
    pub fn lead(&self) -> i32 {
        let us = self.side as usize & 1;
        self.score[us] as i32 - self.score[1 - us] as i32
    }
    /// Three points with nothing left on the clock, that turned it round or drew it level.
    pub fn at_the_end(&self) -> bool {
        self.kick == Kick::Goal && self.quarter >= 4 && self.left < 20.0 && if self.end == End::Good { (0..=3).contains(&self.lead()) } else { (-3..=0).contains(&self.lead()) }
    }
    pub fn turnover(&self) -> bool {
        matches!(self.end, End::Picked | End::PickSix | End::Lost)
    }
    pub fn caught(&self) -> bool {
        self.pass && !matches!(self.end, End::Incomplete | End::Dropped | End::Wide | End::Sack | End::Picked | End::PickSix | End::Flag)
    }
    /// How much of a moment it was (0: nothing, 1: a good play, 2: a big one, 3: everybody is on their feet).
    pub fn weight(&self) -> u32 {
        match self.end {
            End::Touchdown | End::PickSix | End::House | End::Blocked | End::Ours => 3,
            _ if self.kick == Kick::Two || self.at_the_end() => 3,
            End::Missed => 2,
            End::Good if self.kick == Kick::Goal => 1 + (self.far >= 45) as u32,
            End::Back if self.kicked() => (self.yards >= 18) as u32 + (self.yards >= 30) as u32,
            End::Good | End::Fair | End::Touchback => 0,
            End::Downed => (self.at + self.far >= 90) as u32,
            End::Astray => 1,
            End::Picked | End::Lost | End::Safety => 3,
            _ if self.yards >= 25 && self.end != End::Flag => 2,
            _ if self.stopped => 2,
            End::Sack => 1,
            _ if self.yards >= 11 && self.end != End::Flag => 1,
            End::Dropped | End::Kept => 1,
            End::Wide => (self.at < 100 && self.togo > 0) as u32,
            _ => 0,
        }
    }
}

/// What the plays add up to, by person. `who`: the fifteen of each side, those who began first.
pub fn sums(snaps: &[Snap], who: &[Vec<Uid>; 2]) -> BTreeMap<Uid, Line> {
    let mut all: BTreeMap<Uid, Line> = BTreeMap::new();
    // (Those who attack are there for their own side's plays, those who defend for the others'.)
    let on = |side: usize| snaps.iter().filter(|s| s.counts() && s.side as usize & 1 == side).count() as u32;
    let n = [on(0), on(1)];
    for (i, side) in who.iter().enumerate() {
        for (k, u) in side.iter().enumerate() {
            let l = all.entry(*u).or_default();
            l.snaps = match k { 0..11 => n[i], 11..22 => n[1 - i], _ => 0 };
            l.games = (k < 22) as u32;
        }
    }
    let mut to = |u: Uid, f: &mut dyn FnMut(&mut Line)| {
        if u != NONE {
            let l = all.entry(u).or_default();
            l.games = 1;
            f(l);
        }
    };
    for s in snaps.iter().filter(|s| s.kicked()) {
        let good = s.end == End::Good;
        match s.kick {
            Kick::Goal => to(s.ball, &mut |l| {
                l.goals[1] += 1;
                if good {
                    l.goals[0] += 1;
                    l.far = l.far.max(s.far);
                }
            }),
            Kick::Point => to(s.ball, &mut |l| { l.points[1] += 1; l.points[0] += good as u32; }),
            Kick::Punt => to(s.ball, &mut |l| { l.punts += 1; l.punted += s.far; }),
            _ => {}
        }
        match s.end {
            End::Blocked => to(s.other, &mut |l| l.blocks += 1),
            End::Back | End::House => {
                to(s.other, &mut |l| { l.backs += 1; l.brought += s.yards; l.back_td += (s.end == End::House) as u32; });
                to(s.stop, &mut |l| l.tackles += 1);
            }
            _ => {}
        }
    }
    for s in snaps.iter().filter(|s| s.kick == Kick::Two && s.end == End::Touchdown) {
        to(s.ball, &mut |l| l.twos += 1);
    }
    for s in snaps.iter().filter(|s| s.counts()) {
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
    /// Kicks at the posts: made and tried; and punts.
    #[serde(default)]
    pub goals: [u32; 2],
    #[serde(default)]
    pub punts: u32,
}

pub fn totals(snaps: &[Snap]) -> [Totals; 2] {
    let mut t = [Totals::default(); 2];
    for s in snaps {
        let q = &mut t[s.side as usize & 1];
        q.goals[1] += (s.kick == Kick::Goal) as u32;
        q.goals[0] += (s.kick == Kick::Goal && s.end == End::Good) as u32;
        q.punts += (s.kick == Kick::Punt) as u32;
    }
    for s in snaps.iter().filter(|s| s.counts()) {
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
