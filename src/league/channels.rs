//! The channels that show the games: what each is called and looks like, how it talks, who sits at its desk, how its
//! scoreboard is put together and what is on it, and which games it carries. All of it can be changed, and up to
//! [`MOST`] of them can stand beside each other.

use super::names;
use super::{Game, League};
use crate::clay::Rgb;
use crate::crew::Look;
use crate::marks::{Ink, Inks, Mark, Piece, What};
use russet_core::components::Rng;
use serde::{Deserialize, Serialize};

/// The most there can be, and how many a new league comes with.
pub const MOST: usize = 8;
pub const FIRST: usize = 4;
/// How long a name, the letters, a slogan, the name of a show and somebody's name may be.
pub const LONG: [usize; 5] = [20, 4, 40, 22, 18];

/// How somebody puts things.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Voice {
    Calm,
    Loud,
    Harsh,
    Funny,
    Numbers,
}
pub const VOICES: [Voice; 5] = [Voice::Calm, Voice::Loud, Voice::Harsh, Voice::Funny, Voice::Numbers];
pub const VOICE_NAMES: [&str; 6] = ["LIKE THE CHANNEL", "CALM", "LOUD", "CRITICAL", "JOKING", "ANALYTICAL"];

/// What a channel is like (each from 0 to 4), and whose side it is on, if anybody's.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct Persona {
    pub energy: u8,
    pub critic: u8,
    pub humor: u8,
    pub stats: u8,
    #[serde(default)]
    pub loves: Option<u8>,
}
/// The four dials, and what the ends of each are called.
pub const DIALS: [(&str, &str, &str); 4] = [("ENERGY", "QUIET", "LOUD"), ("CRITICISM", "KIND", "HARSH"), ("HUMOR", "SERIOUS", "JOKING"), ("STATISTICS", "STORIES", "NUMBERS")];
impl Persona {
    pub fn dial(&mut self, k: usize) -> &mut u8 {
        [&mut self.energy, &mut self.critic, &mut self.humor, &mut self.stats].into_iter().nth(k.min(3)).unwrap_or_else(|| unreachable!())
    }
    /// How they put the next thing.
    pub fn voice(&self, rng: &mut Rng) -> Voice {
        // (The far end of a dial counts for much more than its middle.)
        let m = |x: u8| (x * x) as f32 * 0.45;
        let much = [1.2, m(self.energy), m(self.critic), m(self.humor), m(self.stats)];
        let mut u = rng.f32() * much.iter().sum::<f32>();
        for (v, m) in VOICES.into_iter().zip(much) {
            if u < m {
                return v;
            }
            u -= m;
        }
        Voice::Calm
    }
    /// In two words, for a card.
    pub fn says(&self) -> String {
        let mut all: Vec<(u8, &str)> = vec![(self.energy, if self.energy > 2 { "LOUD" } else { "ENERGETIC" }), (self.critic, if self.critic > 2 { "HARSH" } else { "CRITICAL" }), (self.humor, if self.humor > 2 { "JOKING" } else { "PLAYFUL" }), (self.stats, if self.stats > 2 { "NUMBERS" } else { "INFORMED" })];
        all.sort_by_key(|x| std::cmp::Reverse(x.0));
        let top: Vec<&str> = all.into_iter().filter(|x| x.0 > 1).take(2).map(|x| x.1).collect();
        if top.is_empty() { "CALM".into() } else { top.join(" / ") }
    }
}
/// Somebody at the desk.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Anchor {
    pub name: String,
    pub look: Look,
    /// Into [`VOICE_NAMES`].
    pub voice: u8,
}
impl Anchor {
    pub fn new(seed: u64) -> Anchor {
        let mut rng = Rng::stream(seed, "anchor");
        let woman = rng.f32() < 0.5;
        let (first, last) = names::person(&mut rng, woman);
        // (Nothing in the way of a face that is looked at all the time.)
        let look = Look { gear: 0, ..Look::fresh(rng.next_u64(), woman, (rng.next_u64() % 3) as u8, (rng.next_u64() % 6) as u8) };
        Anchor { name: format!("{first} {last}").chars().take(LONG[4]).collect(), look, voice: 0 }
    }
}

// ---- The scoreboard ----
/// Where it lies, how it is built, what shape its parts are, how the clubs stand on it and what colours it has; how large it
/// is, and what else is on it ([`ON`]).
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct Board {
    pub place: u8,
    pub build: u8,
    pub shape: u8,
    pub teams: u8,
    pub paint: u8,
    pub size: u8,
    pub on: u16,
}
pub const PLACES: [&str; 3] = ["TOP LEFT", "TOP CENTER", "BOTTOM CENTER"];
pub const BUILDS: [&str; 3] = ["BLOCKS", "STACKED", "ONE BAR"];
pub const SHAPES: [&str; 3] = ["SQUARE", "SLANTED", "CUT CORNERS"];
pub const TEAMS: [&str; 4] = ["LETTERS", "LOGOS", "LOGOS AND LETTERS", "FULL NAMES"];
pub const PAINTS: [&str; 4] = ["DARK", "LIGHT", "CHANNEL COLORS", "TEAM COLORS"];
pub const SIZES: [&str; 3] = ["SMALL", "MEDIUM", "LARGE"];
pub const ON: [(&str, u16); 8] = [("CHANNEL LOGO", LOGO), ("TIMEOUTS", OUTS), ("PLAY CLOCK", SNAP), ("DOWN AND DISTANCE", DOWN), ("FIELD POSITION", FIELD), ("TEAM RECORDS", RECORD), ("PLAY NAME", CALL), ("WHO HAS THE BALL", BALL)];
pub const LOGO: u16 = 1;
pub const OUTS: u16 = 2;
pub const SNAP: u16 = 4;
pub const DOWN: u16 = 8;
pub const FIELD: u16 = 16;
pub const RECORD: u16 = 32;
pub const CALL: u16 = 64;
pub const BALL: u16 = 128;
impl Default for Board {
    /// As it is where no channel carries the game.
    fn default() -> Board {
        Board { place: 0, build: 0, shape: 0, teams: 0, paint: 0, size: 1, on: OUTS | SNAP | DOWN | FIELD | CALL | BALL }
    }
}
impl Board {
    pub fn has(&self, what: u16) -> bool {
        self.on & what != 0
    }
    /// The next of what there is for one of its parts.
    pub fn turns(&mut self, k: usize, by: i32) {
        let n = [PLACES.len(), BUILDS.len(), SHAPES.len(), TEAMS.len(), PAINTS.len(), SIZES.len()];
        let Some(x) = [&mut self.place, &mut self.build, &mut self.shape, &mut self.teams, &mut self.paint, &mut self.size].into_iter().nth(k) else { return };
        *x = (*x as i32 + by).rem_euclid(n[k] as i32) as u8;
    }
    pub fn part(&self, k: usize) -> (&'static str, &'static str) {
        let of = |l: &[&'static str], x: u8| l[x as usize % l.len()];
        match k {
            0 => ("POSITION", of(&PLACES, self.place)),
            1 => ("LAYOUT", of(&BUILDS, self.build)),
            2 => ("SHAPE", of(&SHAPES, self.shape)),
            3 => ("TEAMS SHOWN AS", of(&TEAMS, self.teams)),
            4 => ("COLORS", of(&PAINTS, self.paint)),
            _ => ("SIZE", of(&SIZES, self.size)),
        }
    }
}
pub const PARTS: usize = 6;

/// How often its show is on.
pub const OFTEN: [(&str, f32); 4] = [("RARELY", 0.22), ("SOME WEEKS", 0.45), ("MOST WEEKS", 0.72), ("EVERY WEEK", 1.0)];
/// What its studio is built like.
pub const STUDIOS: [&str; 4] = ["NEWS DESK", "NEON", "WAREHOUSE", "ROOFTOP"];

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Channel {
    pub name: String,
    pub short: String,
    pub motto: String,
    pub mark: Mark,
    /// Its first colour and its second.
    pub colors: [Rgb; 2],
    pub persona: Persona,
    pub anchors: [Anchor; 2],
    pub board: Board,
    /// What its show is called, how often it is on ([`OFTEN`]) and where ([`STUDIOS`]).
    pub show: String,
    pub often: u8,
    pub studio: u8,
}

fn shape(k: u8, ink: Ink, at: [f32; 2], size: [f32; 2]) -> Piece {
    Piece { at, size, ..Piece::new(What::Shape(k), ink) }
}
fn word(cut: u8, t: &str, ink: Ink, at: [f32; 2], high: f32) -> Piece {
    Piece { at, size: [high; 2], ..Piece::new(What::Word(cut, t.into()), ink) }
}

/// What a channel is before anybody has changed it.
struct Came {
    name: &'static str,
    short: &'static str,
    motto: &'static str,
    show: &'static str,
    colors: [Rgb; 2],
    persona: [u8; 4],
    board: Board,
    often: u8,
    studio: u8,
}
const fn b(place: u8, build: u8, shape: u8, teams: u8, paint: u8, on: u16) -> Board {
    Board { place, build, shape, teams, paint, size: 1, on }
}
const USUAL: u16 = OUTS | SNAP | DOWN | FIELD | CALL | BALL;
const CAME: [Came; MOST] = [
    Came { name: "IRONWIRE SPORTS", short: "IWS", motto: "Every yard, on the record.", show: "THE WIRE ROOM", colors: [[0xe8, 0xea, 0xee], [0xd8, 0x26, 0x2e]], persona: [1, 1, 0, 4], board: b(0, 0, 0, 2, 0, USUAL | LOGO), often: 2, studio: 0 },
    Came { name: "LOUDMOUTH TV", short: "LMTV", motto: "We said it first. We said it louder.", show: "SHOUTING MATCH", colors: [[0xff, 0xc6, 0x29], [0x2e, 0x10, 0x5c]], persona: [4, 4, 1, 0], board: b(2, 0, 1, 1, 2, OUTS | SNAP | DOWN | BALL | LOGO), often: 2, studio: 1 },
    Came { name: "NIGHT SHIFT", short: "NSN", motto: "Football for people who can't sleep.", show: "THE LATE WHISTLE", colors: [[0x7c, 0x5c, 0xff], [0x2c, 0xe0, 0xc8]], persona: [1, 1, 4, 1], board: b(0, 1, 2, 2, 0, OUTS | SNAP | DOWN | RECORD | BALL | LOGO), often: 1, studio: 3 },
    Came { name: "SCRAPYARD SPORTS", short: "SYS", motto: "Somebody has to say it.", show: "PULLED APART", colors: [[0xe0, 0x6a, 0x2c], [0xd9, 0xcf, 0xbc]], persona: [2, 4, 2, 2], board: b(1, 2, 2, 0, 1, OUTS | SNAP | DOWN | FIELD | BALL | LOGO), often: 1, studio: 2 },
    Came { name: "DEEP BALL NETWORK", short: "DBN", motto: "Throw it. Throw it again.", show: "GOING LONG", colors: [[0xe6, 0x2e, 0x7a], [0xf4, 0xf4, 0xf0]], persona: [4, 0, 2, 1], board: b(1, 0, 1, 2, 3, OUTS | SNAP | DOWN | FIELD | BALL | LOGO), often: 2, studio: 1 },
    Came { name: "PUBLIC FIELD", short: "PFB", motto: "Made possible by people like you.", show: "AFTER THE GAME", colors: [[0x2f, 0x8f, 0x6b], [0xf3, 0xe6, 0xc4]], persona: [0, 0, 1, 2], board: b(0, 2, 0, 3, 1, OUTS | DOWN | FIELD | RECORD | BALL | LOGO), often: 3, studio: 0 },
    Came { name: "STATIC", short: "STC", motto: "Do not adjust your set.", show: "SIGNAL LOST", colors: [[0xf2, 0xf2, 0xf2], [0x55, 0x58, 0x62]], persona: [2, 2, 4, 0], board: b(2, 2, 2, 0, 0, SNAP | DOWN | BALL | LOGO), often: 0, studio: 2 },
    Came { name: "THIRD AND LONG", short: "3AL", motto: "The down that matters.", show: "THE STICKS", colors: [[0x2f, 0x9b, 0xe6], [0xff, 0x7a, 0x3c]], persona: [2, 1, 1, 3], board: b(2, 1, 0, 2, 3, USUAL | LOGO | RECORD), often: 2, studio: 3 },
];

/// The sign each of those has: shapes, the letters, both in the channel's own colours.
fn sign(k: usize, short: &str) -> Mark {
    let (f, s, l, d) = (Ink::First, Ink::Second, Ink::Light, Ink::Dark);
    let pieces = match k % MOST {
        // A card with a wire across it.
        0 => vec![shape(6, d, [0.0; 2], [0.98, 0.72]), shape(16, s, [0.0, 0.50], [1.0, 0.42]), word(2, short, f, [0.0, -0.10], 0.34), shape(22, l, [0.74, -0.52], [0.10; 2])],
        // A mouth that shouts.
        1 => vec![shape(7, f, [0.0; 2], [1.0, 1.02]), shape(40, s, [0.0, 0.46], [0.62, 0.36]), word(1, short, s, [0.02, -0.16], 0.215)],
        // The moon over a screen.
        2 => vec![shape(11, f, [0.0, -0.02], [1.02; 2]), shape(11, d, [0.30, -0.24], [0.84; 2]), word(4, short, s, [0.20, 0.20], 0.36), shape(24, l, [0.40, -0.52], [0.16; 2])],
        // A gear with a bite out of it.
        3 => vec![shape(52, f, [0.0; 2], [1.0; 2]), shape(16, d, [0.0; 2], [1.06, 1.15]), word(0, short, s, [0.0, 0.0], 0.31)],
        // A ball that leaves lines behind it.
        4 => vec![shape(18, f, [-0.22, 0.0], [0.78, 0.72]), shape(25, s, [0.40, 0.0], [0.62, 0.64]), word(1, short, d, [0.40, 0.0], 0.185)],
        // Three hills and the sun.
        5 => vec![shape(25, f, [0.0; 2], [1.0; 2]), shape(46, s, [0.0, 0.20], [0.66, 0.44]), word(2, short, l, [0.0, -0.34], 0.20)],
        // Dots that fall apart.
        6 => vec![shape(28, f, [0.0, -0.08], [0.98, 0.98]), shape(16, d, [0.0, 0.36], [1.04, 1.0]), word(0, short, l, [0.0, 0.36], 0.28)],
        // The sticks.
        _ => vec![shape(0, d, [0.0; 2], [0.98; 2]), shape(20, f, [0.0, 0.30], [0.66, 0.60]), word(3, short, s, [0.0, -0.36], 0.30)],
    };
    Mark { pieces, halo: false, groups: Vec::new() }
}

impl Channel {
    /// One of those there are to begin with.
    pub fn came(k: usize, seed: u64) -> Channel {
        let c = &CAME[k % MOST];
        let [energy, critic, humor, stats] = c.persona;
        Channel {
            name: c.name.into(), short: c.short.into(), motto: c.motto.into(), mark: sign(k, c.short), colors: c.colors, persona: Persona { energy, critic, humor, stats, loves: None },
            anchors: [Anchor::new(seed ^ ((k as u64) << 8)), Anchor::new(seed ^ ((k as u64) << 8) ^ 1)], board: c.board, show: c.show.into(), often: c.often, studio: c.studio,
        }
    }
    /// The colours its sign is drawn in: its two, a light one and a dark one.
    pub fn inks(&self) -> Inks {
        let dark = self.colors.iter().min_by_key(|c| bright(**c)).copied().unwrap_or([0; 3]);
        [self.colors[0], self.colors[1], [0xfb, 0xfa, 0xf5], if bright(dark) < 210 { crate::clay::mix(dark, [0; 3], 0.55) } else { [0x14, 0x15, 0x1b] }]
    }
    /// The logo it came with, in its own letters; of one that was made from nothing the letters on a card.
    pub fn came_as(&self) -> Mark {
        let k = CAME.iter().position(|c| c.show == self.show || c.name == self.name).unwrap_or_else(|| self.short.bytes().map(usize::from).sum::<usize>() % MOST);
        sign(k, &self.short)
    }
    /// What its sign is known by: another number whenever something about it has changed.
    pub fn stamp(&self) -> u64 {
        use std::hash::{Hash, Hasher};
        let mut h = std::hash::DefaultHasher::new();
        (format!("{:?}", self.mark), self.inks()).hash(&mut h);
        h.finish()
    }
    /// How one of its two puts the next thing.
    pub fn voice(&self, who: usize, rng: &mut Rng) -> Voice {
        match self.anchors[who & 1].voice {
            0 => self.persona.voice(rng),
            k => VOICES[(k as usize - 1) % 5],
        }
    }
}
fn bright(c: Rgb) -> u32 {
    c[0] as u32 * 2 + c[1] as u32 * 5 + c[2] as u32
}

/// Those a league comes with.
pub fn deal(seed: u64) -> Vec<Channel> {
    (0..FIRST).map(|k| Channel::came(k, seed ^ 0x6368)).collect()
}

impl League {
    /// Which channel carries a game (none: there aren't any). They take turns through the week; the last games of a year go
    /// round from year to year.
    pub fn carried(&self, g: &Game) -> Option<usize> {
        let n = self.channels.len();
        if n == 0 {
            return None;
        }
        let at = self.games.iter().filter(|o| o.year == g.year && o.week == g.week && o.id < g.id).count();
        // (Every week begins with another one, so that nobody is on the same one all year.)
        let from = Rng::stream(self.seed ^ ((g.year as u64) << 16) ^ g.week as u64, "carries").next_u64() as usize % n;
        Some((at + from) % n)
    }
    pub fn channel_of(&self, g: &Game) -> Option<&Channel> {
        self.channels.get(self.carried(g)?)
    }
    /// One more, of those that aren't there yet. False: there is no room.
    pub fn new_channel(&mut self) -> bool {
        if self.channels.len() >= MOST {
            return false;
        }
        let k = (0..MOST).find(|k| !self.channels.iter().any(|c| c.short == CAME[*k].short || c.name == CAME[*k].name)).unwrap_or(self.channels.len());
        self.channels.push(Channel::came(k, self.seed ^ 0x6368));
        true
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_channel_is_its_own() {
        let mut l = League::found(5);
        assert_eq!(l.channels.len(), FIRST);
        while l.new_channel() {}
        assert_eq!(l.channels.len(), MOST);
        for (i, a) in l.channels.iter().enumerate() {
            assert!(a.name.len() <= LONG[0] && a.short.len() <= LONG[1] && a.motto.len() <= LONG[2] && a.show.len() <= LONG[3] && a.anchors.iter().all(|x| x.name.len() <= LONG[4] && !x.name.is_empty()));
            assert!(a.mark.pieces.len() >= 3 && !a.mark.drawn(&a.inks()).flat(64).is_empty());
            for c in &l.channels[..i] {
                assert!(a.name != c.name && a.stamp() != c.stamp() && a.board != c.board && a.colors != c.colors, "{} and {}", a.name, c.name);
            }
        }
        // Everybody carries something, and as much as the others.
        let mut n = [0; MOST];
        l.games.iter().filter(|g| g.week <= 8).for_each(|g| n[l.carried(g).unwrap()] += 1);
        assert!(n.iter().all(|x| *x > 0), "{n:?}");
        // (A harsh one is harsh more often than not.)
        let mut rng = Rng(7);
        let p = Persona { energy: 0, critic: 4, humor: 0, stats: 0, loves: None };
        assert!((0..100).filter(|_| p.voice(&mut rng) == Voice::Harsh).count() > 70);
        let mut b = Board::default();
        (0..PARTS).for_each(|k| b.turns(k, -1));
        assert!((0..PARTS).all(|k| !b.part(k).1.is_empty()) && b != Board::default());
    }
}
