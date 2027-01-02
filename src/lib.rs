//! MARGINS: football where a player is a range, not a number. This is the game without its window:
//! players that are bodies all the time ([`body`]), hands that hold what they touch and nothing
//! else ([`grip`]), with fingers that close by themselves ([`fingers`]), traits that wander below their ceilings ([`traits`]), a ball that flies as it
//! was thrown ([`flight`]), minds for whoever nobody plays ([`mind`]) and the drills ([`play`]).
//!
//! Everything runs in one system, `margins`, before the engine's `rigid`. What a person does comes in
//! through the component [`Pad`] on the entity `game`, so tapes and replays know it, and the
//! same inputs give the same game, bit for bit.

#![allow(clippy::type_complexity, clippy::needless_range_loop)]

pub mod actor;
pub mod ahead;
pub mod body;
pub mod brink;
pub mod cast;
pub mod brand;
pub mod canvas;
pub mod catch;
pub mod cover;
pub mod clay;
pub mod coats;
pub mod craft;
pub mod crew;
pub mod hands;
#[allow(clippy::approx_constant)]
pub mod faces;
pub mod fingers;
pub mod fight;
pub mod flight;
pub mod forge;
pub mod dash;
pub mod decor;
pub mod grip;
pub mod ground;
pub mod idle;
pub mod kicks;
pub mod books;
pub mod bring;
pub mod design;
pub mod eleven;
pub mod league;
pub mod lines;
pub mod logos;
pub mod marks;
pub mod compose;
pub mod low;
#[allow(clippy::approx_constant)]
pub mod unit;
pub mod mien;
pub mod mind;
pub mod moves;
pub mod play;
pub mod refs;
pub mod rise;
pub mod runner;
pub mod seats;
pub mod seven;
pub mod offices;
pub mod sets;
pub mod snap;
pub mod stage;
pub mod studios;
pub mod pace;
pub mod pod;
pub mod party;
pub mod punch;
pub mod react;
pub mod talk;
pub mod temper;
pub mod trace;
pub mod traffic;
pub mod toss;
pub mod traits;
pub mod wear;

use bytemuck::{Pod, Zeroable};
use russet_core::App;
use russet_core::scene::Scene;
use russet_core::schedule::Run;
use russet_core::systems::{Added, SystemDef};
use russet_ecs::World;
use serde::{Deserialize, Serialize};
use traits::Row;

/// An entity as components keep it.
pub type Id = [u32; 2];
pub const NOBODY: Id = [0, u32::MAX];

/// What a body does ([`Athlete::mode`]).
pub const UP: u32 = 0;
pub const LEAP: u32 = 1;
pub const FALL: u32 = 2;
pub const DOWN: u32 = 3;
pub const RISE: u32 = 4;

/// Someone who plays.
#[derive(Debug, Clone, Copy, PartialEq, Pod, Zeroable, Serialize, Deserialize)]
#[repr(C)]
#[serde(default)]
pub struct Athlete {
    pub team: u32,
    /// Which one on the field (no two the same).
    pub slot: u32,
    pub job: u32,
    pub woman: u32,
    /// Their left hand (and foot) is the better one.
    pub left: u32,
    pub mass: f32,
    /// What its body makes of its strength ([`body::heft`]): flat out, pushing off, against somebody.
    pub pace: f32,
    pub spring: f32,
    pub drive: f32,
    // The range: ceilings, gaps, and where in the gap each trait is, goes and is headed.
    pub top: Row,
    pub gap: Row,
    pub at: Row,
    pub goes: Row,
    pub to: Row,
    /// What there is of each trait now.
    pub live: Row,
    /// -1 cold, 1 hot.
    pub form: f32,
    /// How much each trait is being asked for, and which one the most.
    pub effort: Row,
    pub shows: u32,
    pub shown_for: f32,
    // The body.
    pub mode: u32,
    pub clock: f32,
    pub ahead: [f32; 2],
    pub gait: f32,
    /// How well it stands (0 to 1), how hard it was hit lately, and the speed it expects to have.
    pub footing: f32,
    pub jolt: f32,
    pub expect: [f32; 3],
    /// What its feet have of the ground (0 to 1): no more than they touch, and gone soon after both
    /// have left it. How long they have been off it (s).
    pub plant: f32,
    pub air: f32,
    /// Where each sole stands, and whether it does.
    pub spot: [[f32; 2]; 2],
    pub stands: [u32; 2],
    /// Which way it pushes off and how hard (m/s^2), evened out over a step.
    pub drives: [f32; 2],
    /// How hard it came down (m/s, all it was stopped by); below 0: it has tried to get up since.
    pub slam: f32,
    /// Getting up: which way ([`rise`]), how far it is (0 to 1), and seconds it still shakes itself off.
    pub route: u32,
    pub rises: f32,
    /// What of it has touched the ground since it has had hold of the ball ([`lines`]).
    pub tread: u32,
    /// How much of a hurry it gets up in (0 to 1).
    pub hurries: f32,
    /// How its hips are to be turned just now, on the way there.
    pub aim: [f32; 4],
    pub shook: f32,
    /// How much of its speed the weight of whoever holds on to it takes (0 to 0.9).
    pub drag: f32,
    /// Seconds since one of the other team touched it, and 1 once it goes down, or lies there, with one of them on it.
    pub met: f32,
    pub felled: u32,
    /// Seconds on its feet since the play was over.
    pub stood: f32,
    /// What it is like ([`temper`]), how worked up it is (0 to 1), and over whom.
    pub temper: u32,
    /// And more closely ([`league::people::CHARACTERS`]); what it does because of the last play, and for how long ([`party`],
    /// [`react`]); and what it did after the one before (one more than that, 0: nothing).
    pub nature: u32,
    pub party: u32,
    pub partied: f32,
    pub reacted: u32,
    pub heat: f32,
    pub foe: Id,
    /// A shove: seconds since it began (below 0: until the next one), and how many there were.
    pub shove: f32,
    pub shoves: u32,
    /// What becomes of the ball it still has when the play is over ([`temper`]).
    pub gives: u32,
    /// Seconds until each hand may take hold again, and how much of its fingers is round what it has (0 to 1).
    pub sore: [f32; 2],
    pub grasp: [f32; 2],
    /// Seconds its hands have been up for a ball that comes.
    pub ready: f32,
    /// It has the ball, on this side.
    pub carries: u32,
    pub side: u32,
    /// Seconds its hands have had the ball.
    pub secure: f32,
    /// A throw: seconds since it was called (below 0: none), to whom, how hard, where beside him.
    pub throws: f32,
    pub target: Id,
    pub zip: f32,
    pub lead: [f32; 2],
    /// By how much this one is off (across, up and in pace, before it is unsettled); what has shoved him since the arm
    /// went back (m/s) and he hasn't made up for; and whether the arm comes through.
    pub wild: [f32; 3],
    pub shoved: [f32; 3],
    pub whip: f32,
    /// The speed the arm last gave the ball.
    pub sent: [f32; 3],
    /// By how much its hands miss where the ball will be, and by how much it is out when it judges where that is.
    pub miss: [f32; 3],
    pub reads_it: [f32; 3],
    /// How it goes along, without what each stride adds to it and takes away (m/s).
    pub runs: [f32; 2],
    /// How it means to catch it ([`catch`]; 0: nothing yet), and with which hand if only one.
    pub catch: u32,
    pub catch_side: u32,
    /// Seconds until it can cut, spin or shed again, and how long a spin still goes.
    pub wait: f32,
    pub spin: f32,
    /// A juke ([`moves`]): seconds since it began (below 0: none), what kind, and where the step goes.
    pub juke: f32,
    pub jukes: u32,
    pub juked: [f32; 2],
    pub juke_v: f32,
    /// Catching itself after a turn its feet weren't good for: seconds left, of how many, how, and the way it went.
    pub reel: f32,
    pub reels: f32,
    pub reel_how: u32,
    pub reeled: [f32; 2],
    pub turned: u32,
    /// Going with somebody's lie: seconds left, which way, and seconds its feet still pay for it.
    pub fooled: f32,
    pub fake: [f32; 2],
    pub bitten: f32,
    /// A shoulder thrown into somebody ([`moves::boom`]): seconds since (below 0: none), how low, and whom it met.
    pub boom: f32,
    pub boom_low: f32,
    /// Which way it goes, or the dive.
    pub boom_way: [f32; 2],
    pub boomed: u32,
    /// Seconds a dive has been asked for and not yet begun; and from a dive or a slide until it is back on its feet, which kind ([`low`]).
    pub dive_for: f32,
    pub dove: u32,
    /// The ball goes over into the other hand: seconds since it began (below 0: it doesn't).
    pub swaps: f32,
    /// How well a throw is stood behind (0 to 1), summed up while the arm comes round; how much it was stepped into.
    pub stance: f32,
    pub steps: f32,
    /// Off its route: seconds until it looks for room again; hands out against whoever covers it (s, below 0: rests).
    pub roams: f32,
    pub parts: f32,
    /// What it makes of a pass that comes ([`seven`]): 0 undecided, then the ball or the hands.
    pub reads: u32,
    /// Over somebody ([`moves::over`]): seconds since it left the ground (below 0: not), and how many it takes.
    pub hurdle: f32,
    pub flight: f32,
    /// Seconds its legs still take up the landing.
    pub lands: f32,
    /// The way it runs: places, how many, and which one is next.
    pub path: [[f32; 2]; 4],
    pub places: u32,
    pub next: u32,
    /// What it is there for while the others may pass ([`cover`]): a man, a zone, a deep one; and that zone: how deep
    /// behind the line, where across the field, how far to each side (m).
    pub duty: u32,
    pub zone: [f32; 3],
    /// A mind's own notes: whom it covers, when it does something, which way it goes round.
    pub mark: Id,
    pub plan: f32,
    pub bend: f32,
    /// Where it belongs before the snap (x, z; [`eleven`]).
    pub post: [f32; 2],
    /// How far its back is bent down to a ball (0 to 1, [`low`]).
    pub dips: f32,
    /// What kind of runner it is ([`runner`]).
    pub style: u32,
    /// What a receiver gives away before he breaks: for how long yet (s); for which break that is settled, and how far
    /// before it (m).
    pub leaks: f32,
    pub told: u32,
    pub early: f32,
    /// Which way whoever covers takes his man to break, and until when it goes by that (s of the play).
    pub hint: [f32; 2],
    pub hinted: f32,
    /// How worn each part of it is (0 to 1: broken; [`wear`]), and how hard it was knocked there just now.
    pub worn: [f32; wear::ZONES],
    pub zaps: [f32; wear::ZONES],
    /// What it has left to run on, and its arm to throw with (0 to 1), and how often it has thrown in this half.
    pub wind: f32,
    pub arm: f32,
    pub threw: u32,
    /// Seconds since its head broke (below 0: it hasn't).
    pub fits: f32,
    /// Which one of its club it is.
    pub which: u32,
    /// A fist at the ball ([`punch`]): seconds since it began (below 0: none), and which one.
    pub punch: f32,
    pub punch_side: u32,
    /// How far a passer leans over the line with a throw (0 to 1; [`brink`]).
    pub brink: f32,
    /// How long ago it gave up staying on its feet next to a line, to get them down in bounds (s; 0: it has not; [`lines`]).
    pub rooted: f32,
}

impl Default for Athlete {
    fn default() -> Self {
        Athlete { met: 99.0, mass: 90.0, pace: 1.0, spring: 1.0, drive: 1.0, footing: 1.0, plant: 1.0, ahead: [1.0, 0.0], throws: -1.0, juke: -1.0, hurdle: -1.0, boom: -1.0, swaps: -1.0, fits: -1.0, punch: -1.0, wind: 1.0, arm: 1.0, target: NOBODY, mark: NOBODY, foe: NOBODY, ..Zeroable::zeroed() }
    }
}

/// A controller, as the game reads it. Ways are on the field (x, z).
#[derive(Debug, Clone, Copy, PartialEq, Default, Pod, Zeroable, Serialize, Deserialize)]
#[repr(C)]
#[serde(default)]
pub struct Pad {
    pub go: [f32; 2],
    pub aim: [f32; 2],
    /// Which way the person looks, if they do ([`Athlete::ahead`] tries to follow); zero: wherever they run.
    pub look: [f32; 2],
    /// How far the trigger is down.
    pub run: f32,
    pub buttons: u32,
}

pub const A: u32 = 1;
pub const B: u32 = 2;
pub const X: u32 = 4;
pub const Y: u32 = 8;
pub const LB: u32 = 16;
pub const RB: u32 = 32;
/// Practice (the next drill, and then the match again), the other side of the ball, and the play again.
pub const DRILL: u32 = 64;
pub const SIDES: u32 = 128;
pub const AGAIN: u32 = 256;
/// The computer plays the person's player too, or no longer.
pub const AUTO: u32 = 512;
/// What a keyboard has a key of its own for: a dive, a juke to each side, the snap alone, an arm held out.
pub const DIVE: u32 = 1024;
pub const JUKE_LEFT: u32 = 2048;
pub const JUKE_RIGHT: u32 = 4096;
pub const SNAP: u32 = 8192;
pub const ARM: u32 = 16384;
pub const JUMP: u32 = 32768;
/// Another player of theirs, and a time out.
pub const SWITCH: u32 = 65536;
pub const TIME_OUT: u32 = 131072;
/// A shoulder into whoever is in front: to bring them down, or to run them over; and the same at their knees.
pub const BOOM: u32 = 262144;
pub const LOW: u32 = 524288;
/// A throw to a fifth one.
pub const FIFTH: u32 = 1048576;
/// The ball to whoever of theirs is nearest, underarm; or, for those who go after it, a fist at it.
pub const LATERAL: u32 = 2097152;
/// One of the keys that only throw: past the line, too, where a controller's buttons are for something else.
pub const AIMS: u32 = 4194304;

pub fn register(w: &mut World) {
    w.register_pod::<Athlete>();
    w.register_pod::<Pad>();
    w.register_pod::<play::Play>();
    w.register_pod::<wear::Shop>();
    w.register_pod::<cast::Cast>();
    w.register_pod::<grip::Grip>();
    w.register_pod::<flight::Ball>();
    w.register_pod::<fingers::Fingers>();
    w.register_pod::<refs::Crew>();
    w.register_pod::<refs::Bit>();
}

static GAME: Added = Added {
    systems: &[SystemDef {
        name: "margins",
        doc: "MARGINS: minds, hands, muscles, the ball and the rules (before `rigid`)",
        make: || {
            let mut field = play::Field::default();
            Run::Plain(Box::new(move |w| play::step(w, &mut field)))
        },
    }],
    register,
};

/// Tells the engine about the game. Before any world is made.
pub fn plug_in() {
    russet_core::systems::add(&GAME);
}

/// The field, from its text (a path beside which its pictures lie).
pub fn field(path: &str) -> Result<App, String> {
    plug_in();
    App::from_scene(Scene::load(path)?)
}

/// The field as this program was built with it, wherever it runs (no pictures: for tests).
pub fn field_built_in() -> Result<App, String> {
    plug_in();
    App::from_scene(Scene::load_text(concat!(env!("CARGO_MANIFEST_DIR"), "/scenes/field.ron"), include_str!("../scenes/field.ron"))?)
}
