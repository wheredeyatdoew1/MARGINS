//! What a club can wear: four uniforms, each either as it comes or as somebody has made it; which ones two clubs wear in
//! a game, so that nobody mistakes one for the other; and what was settled about a game before it begins.

use super::{Game, Kit, League};
use crate::coats::{Coat, TORSO};
use crate::forge::Paint;
use serde::{Deserialize, Serialize};

pub const WEARS: [&str; 4] = ["HOME", "AWAY", "ALTERNATE", "BLACKOUT"];
const HOME: u8 = 0;
const AWAY: u8 = 1;
/// So far apart two uniforms have to be, to be told apart from the stands (0: the same).
pub const APART: f32 = 0.38;

type Rgb = [u8; 3];
const WHITE: Rgb = [0xf4, 0xf4, 0xea];
const BLACK: Rgb = [0x17, 0x19, 0x1b];

fn light(c: Rgb) -> f32 {
    (0.30 * c[0] as f32 + 0.59 * c[1] as f32 + 0.11 * c[2] as f32) / 255.0
}

/// How unlike two colours are, as one sees them (0 to about 1).
pub fn unlike(a: Rgb, b: Rgb) -> f32 {
    // (By how light they are, and by their hue, which counts less.)
    let hue = |c: Rgb| { let l = light(c) * 255.0; [c[0] as f32 - l, c[2] as f32 - l] };
    let (p, q) = (hue(a), hue(b));
    let by = ((p[0] - q[0]).powi(2) * 0.55 + (p[1] - q[1]).powi(2) * 0.35).sqrt() / 255.0;
    (by * by + 1.15 * (light(a) - light(b)).powi(2)).sqrt()
}

/// How unlike two uniforms are: most of a unit is its base, some of it the second colour.
pub fn apart(a: &Paint, b: &Paint) -> f32 {
    // (What one sees most of is the chest: somebody may have given that a colour of its own.)
    let (a, b) = (a.over(TORSO), b.over(TORSO));
    let over = unlike(a.base, b.second).min(unlike(a.second, b.base));
    unlike(a.base, b.base) * 0.80 + over * 0.20
}

/// Whichever of these stands out most from `from`.
fn stands_out(from: Rgb, list: &[Rgb]) -> Rgb {
    list.iter().copied().max_by(|a, b| unlike(*a, from).total_cmp(&unlike(*b, from))).unwrap_or(WHITE)
}

/// One of the four as it comes, made out of what they wear at home.
pub(crate) fn made(club: u8, set: u8, home: &Paint) -> Paint {
    let first = Kit::first(club).paint;
    // (What is written on each part and its pattern stay. Colours of its own were chosen for what they wear at home.)
    let home = &Paint { parts: home.parts.map(|c| Coat { pattern: c.pattern, text: c.text, ..Coat::NONE }), ..*home };
    let mut p = match set {
        // (What was drawn for them, as long as nobody has given them other colours.)
        1 if *home == first => Paint::filed(club as usize, true),
        1 => Paint { base: WHITE, second: home.base, third: home.second, edge: home.second, ..*home },
        2 => {
            // The second colour first; whoever has two that are nearly the same turns to the third.
            let base = if unlike(home.second, home.base) > 0.16 { home.second } else { home.third };
            Paint { base, second: home.base, third: if base == home.third { home.second } else { home.third }, ..*home }
        }
        3 => Paint { base: BLACK, second: home.base, third: home.second, number: stands_out(BLACK, &[home.base, home.second, home.third, WHITE]), edge: BLACK, dark: [0x2c, 0x2f, 0x33], ..*home },
        _ => *home,
    };
    if set != HOME && unlike(p.number, p.base) < 0.34 {
        p.number = stands_out(p.base, &[home.number, home.dark, home.edge, home.base, WHITE]);
        p.edge = stands_out(p.number, &[home.edge, home.second, WHITE]);
    }
    p
}

/// What was settled before a game; kept for the next one.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct Rule {
    /// Minutes in a quarter (0: as the league has it, and as long as goes with the clock).
    pub minutes: u32,
    /// What is shown again: every play, only the large ones, none.
    pub replays: u8,
    /// Where one watches from, counted from 1 (0: broadcast, or behind the player for whoever plays).
    pub view: u8,
    /// For whoever runs one of the two clubs: whether they play from the start, may take over at any time, or never.
    pub hands: u8,
    /// Whether the coaches change the players, or only the person does; and the same for time outs.
    pub subs: u8,
    pub outs: u8,
    /// When it is played, counted from 1: by day, at dusk, at night (0: as it is on the schedule).
    pub time: u8,
    /// Which clock it is played with ([`crate::pace`]).
    pub pace: u8,
}

impl Rule {
    /// How long a quarter is (minutes), where it is `usual` with the fast clock.
    pub fn long(&self, usual: u32) -> u32 {
        if self.minutes > 0 { self.minutes } else { crate::pace::fits(self.pace as u32, usual) }
    }
}

impl Default for Rule {
    fn default() -> Self {
        Rule { minutes: 0, replays: EVERY, view: 0, hands: PLAYS, subs: YOURS, outs: YOURS, time: 0, pace: crate::pace::BROADCAST as u8 }
    }
}

pub const EVERY: u8 = 0;
pub const LARGE: u8 = 1;
pub const NONE: u8 = 2;
pub const PLAYS: u8 = 0;
pub const ANYTIME: u8 = 1;
pub const NEVER: u8 = 2;
pub const COACHES: u8 = 0;
pub const YOURS: u8 = 1;

impl League {
    /// One of a club's uniforms.
    pub fn wears(&self, club: u8, set: u8) -> Kit {
        let home = self.kit(Some(club));
        if set == HOME {
            return home;
        }
        let own = self.club(club).more.get(set as usize - 1).copied().flatten();
        own.unwrap_or_else(|| Kit { paint: made(club, set, &home.paint), suit: None })
    }
    /// How it comes, before anybody has changed anything about it.
    pub fn plain(&self, club: u8, set: u8) -> Kit {
        if set == HOME { self.first_kit(club) } else { Kit { paint: made(club, set, &self.kit(Some(club)).paint), suit: None } }
    }
    /// From now on it looks like this.
    pub fn sews(&mut self, club: u8, set: u8, kit: Kit) {
        let own = (kit != self.plain(club, set)).then_some(kit);
        let c = &mut self.clubs[club as usize];
        if set == HOME {
            c.kit = own;
        } else {
            c.more.resize(WEARS.len() - 1, None);
            c.more[set as usize - 1] = own;
        }
    }

    /// What the two of a game wear: as somebody has chosen, or home at home, and away whatever can be told from that.
    pub fn worn(&self, g: &Game) -> [u8; 2] {
        let [a, b] = g.clubs();
        let home = g.wears[0].unwrap_or(HOME);
        let there = self.wears(a, home).paint;
        let far = |set: u8| apart(&self.wears(b, set).paint, &there);
        let away = g.wears[1].unwrap_or_else(|| {
            [AWAY, HOME, 2, 3].into_iter().find(|s| far(*s) >= APART).or_else(|| (0..WEARS.len() as u8).max_by(|x, y| far(*x).total_cmp(&far(*y)))).unwrap_or(AWAY)
        });
        [home, away]
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::stage::CLUBS;

    #[test]
    fn nobody_is_mistaken_for_the_others() {
        for (seed, own) in [(3, false), (3, true), (11, true), (12, true)] {
            told_apart(seed, own);
        }
    }
    fn told_apart(seed: u64, own: bool) {
        let mut l = League::found(seed);
        if own {
            l.deals_clubs();
        }
        let mut least = (9.0f32, 0, 0);
        for a in 0..l.clubs.len() as u8 {
            for s in 0..4 {
                let k = l.wears(a, s).paint;
                assert!(unlike(k.number, k.base) > 0.2, "{} {}: a number nobody can read, {k:?}", CLUBS[a as usize].name, WEARS[s as usize]);
                assert!((0..s).all(|t| l.wears(a, t).paint != k), "{} has the same twice", CLUBS[a as usize].name);
            }
            for b in (0..l.clubs.len() as u8).filter(|b| *b != a) {
                let mut g = l.games[0].clone();
                (g.home, g.away) = (a, b);
                let [x, y] = l.worn(&g);
                let d = apart(&l.wears(a, x).paint, &l.wears(b, y).paint);
                if d < least.0 {
                    least = (d, a, b);
                }
                // (Whoever wants something else gets it.)
                g.wears = [Some(3), Some(3)];
                assert_eq!(l.worn(&g), [3, 3]);
            }
        }
        println!("nearest: {:.2}, {} against {}", least.0, CLUBS[least.1 as usize].name, CLUBS[least.2 as usize].name);
        assert!(least.0 >= APART);
        // What somebody makes stays, and what they put back is as it was.
        let was = l.wears(2, 1);
        let mut own = was;
        own.paint.base = [1, 2, 3];
        l.sews(2, 1, own);
        assert_eq!((l.wears(2, 1), l.wears(2, 0)), (own, l.first_kit(2)));
        l.sews(2, 1, was);
        assert!(l.club(2).more.iter().all(|k| k.is_none()));
        // Other colours at home lead to others away.
        let mut home = l.wears(2, 0);
        home.paint.base = [200, 30, 30];
        l.sews(2, 0, home);
        assert!(l.wears(2, 1).paint.second == [200, 30, 30] && l.wears(2, 1).paint.base == WHITE);
    }
}
