//! Eleven against eleven: the four who are more on each side, formations and the plays from them, who takes whom when it
//! is a run, how the ball gets from one pair of hands into another's, and how those who defend against it fill the gaps.
//!
//! Slots 0 to 13 are whoever they are in seven on seven ([`seven`]); the others come on top.

use crate::body::top_speed;
use crate::cast;
use crate::cover::{self, DEEP, MAN, ZONE};
use crate::design::{self, Design};
use crate::flight::{LOOSE, THROWN};
use crate::grip::id;
use crate::mind::{self, Order, ahead_of};
use crate::play::{self, LIVE, Man, Pig, Play, SET, WIDE};
use crate::seven::{self, BACKER, COVERS, END, GOAL, Place, RUNNER, RUSHERS, YARD};
use crate::traits::{TACKLING, AGILITY, AWARENESS, BLOCKING, INTELLIGENCE, Job, RUSH, VISION};
use crate::wear::{HOLDS, LEADS, SAM};
use crate::{Athlete, DOWN, NOBODY, UP, runner};
use glam::Vec3;
use russet_core::components::Rng;
use russet_core::muscle::level;

pub const GUARDS: [u32; 2] = [5, 6];
pub const CENTER: u32 = 14;
pub const TACKLES: [u32; 2] = [15, 16];
pub const TIGHT: u32 = 17;
pub const ENDS: [u32; 2] = [18, 19];
pub const WILL: u32 = 20;
pub const STRONG: u32 = 21;

// Where they stand.
const SPREAD: u32 = 0;
const TRIPS: u32 = 1;
const PISTOL: u32 = 2;
const ACE: u32 = 3;
/// Both of them behind him: the fullback in front of the halfback.
const HEAVY: u32 = 4;
/// Everybody where the play itself says ([`design`]).
pub const DRAWN: u32 = 5;
pub const FORMATIONS: [&str; 5] = ["GUN SPREAD", "GUN TRIPS", "PISTOL", "ACE", "I FORM"];

/// What a play is: the ball goes to the runner; it may, or to a receiver, or he keeps it; he throws; he throws after it
/// looked as if the runner had it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Kind {
    Run,
    Rpo,
    Read,
    Pass,
    Fake,
}

/// How the line blocks a run.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Block {
    /// Everybody one step the way it goes, and whoever is there; wider; those at the hole inwards while a guard comes
    /// round; the same after a step the other way.
    Inside,
    Outside,
    Power,
    Counter,
}

type Route = &'static [[f32; 2]];

pub struct Call {
    pub name: &'static str,
    pub from: u32,
    pub kind: Kind,
    /// Of a run: how it is blocked, and whether it goes to the side of the tight end (1) or away from him (-1).
    pub block: Block,
    pub to: f32,
    /// Where they run: the wide one on the side of the slot, the other wide one, the slot, the runner, the tight end.
    pub routes: [Route; 5],
    /// Who snaps it, and who gets it (slots).
    pub snap: [u32; 2],
    /// Whose route the passer looks at first: the number of it in [`Call::routes`] (none: nobody's, the ball stays down).
    pub first: Option<usize>,
    /// The whole of it, if it is drawn ([`design`]); then nothing else counts but how a run is blocked.
    pub design: Option<&'static Design>,
}

/// Out of the middle of the line, to the passer.
const USUAL: [u32; 2] = [CENTER, 0];

const STAYS: Route = &[];
const UP_FIELD: Route = &[[6.0, 0.0]];

const fn run(name: &'static str, from: u32, block: Block, to: f32) -> Call {
    Call { design: None, first: None, snap: USUAL, name, from, kind: Kind::Run, block, to, routes: [UP_FIELD, UP_FIELD, UP_FIELD, STAYS, UP_FIELD] }
}
const fn pass(name: &'static str, from: u32, first: usize, routes: [Route; 5]) -> Call {
    Call { design: None, first: Some(first), snap: USUAL, name, from, kind: Kind::Pass, block: Block::Inside, to: 1.0, routes }
}

pub static PLAYS: [Call; 23] = [
    run("INSIDE ZONE", PISTOL, Block::Inside, 1.0),
    run("OUTSIDE ZONE", ACE, Block::Outside, 1.0),
    run("POWER", PISTOL, Block::Power, 1.0),
    run("COUNTER", SPREAD, Block::Counter, 1.0),
    run("STRETCH WEAK", ACE, Block::Outside, -1.0),
    run("DIVE", ACE, Block::Inside, -1.0),
    Call { design: None, first: Some(2), snap: USUAL, name: "RPO SLANT", from: SPREAD, kind: Kind::Rpo, block: Block::Inside, to: 1.0, routes: [&[[2.5, 0.0], [12.0, 9.0]], &[[2.5, 0.0], [12.0, 9.0]], &[[2.0, 0.0], [9.0, 8.0]], STAYS, STAYS] },
    Call { design: None, first: Some(2), snap: USUAL, name: "RPO BUBBLE", from: TRIPS, kind: Kind::Rpo, block: Block::Inside, to: -1.0, routes: [&[[4.0, 0.5]], &[[2.5, 0.0], [12.0, 9.0]], &[[-0.6, -4.5], [3.5, -7.5]], STAYS, STAYS] },
    Call { design: None, first: None, snap: USUAL, name: "ZONE READ", from: SPREAD, kind: Kind::Read, block: Block::Inside, to: 1.0, routes: [UP_FIELD, UP_FIELD, UP_FIELD, STAYS, UP_FIELD] },
    pass("FOUR VERTS", SPREAD, 2, [&[[42.0, 0.0]], &[[42.0, 0.0]], &[[42.0, 1.5]], &[[3.0, -5.0], [4.0, -6.0]], &[[42.0, -1.5]]]),
    pass("SLANTS", SPREAD, 0, [&[[3.0, 0.0], [15.0, 10.0]], &[[3.0, 0.0], [15.0, 10.0]], &[[2.5, 0.0], [3.5, -8.0]], &[[-0.4, -4.4], [4.4, -4.0]], &[[3.0, 0.0], [4.0, -9.0]]]),
    pass("CURLS", TRIPS, 0, [&[[11.5, 0.0], [9.0, 1.2]], &[[11.5, 0.0], [9.0, 1.2]], &[[7.0, 0.0], [5.4, 0.8]], &[[1.5, -7.0]], &[[6.0, 0.0], [4.8, 1.2]]]),
    pass("FLOOD", TRIPS, 2, [&[[42.0, 0.0]], &[[12.0, 0.0], [32.0, 12.0]], &[[9.0, 0.0], [10.5, -11.0]], &[[2.0, -9.0], [3.0, -12.0]], &[[1.5, 0.0], [3.0, -12.0]]]),
    pass("MESH", SPREAD, 2, [&[[13.0, 0.0], [28.0, 10.0]], &[[2.5, 1.0], [4.0, 24.0]], &[[4.0, 1.0], [5.5, 19.0]], &[[1.0, -7.0]], &[[8.0, 0.0], [6.6, 0.8]]]),
    pass("CORNERS", TRIPS, 2, [&[[6.0, 0.0], [4.8, 0.8]], &[[13.0, 0.0], [13.8, 14.0]], &[[11.0, 0.0], [27.0, -11.0]], &[[-0.4, -4.4], [3.6, -3.6]], &[[9.0, 1.0], [30.0, 6.0]]]),
    pass("SCREEN", SPREAD, 3, [&[[24.0, 3.0]], &[[24.0, 0.0]], &[[9.0, 4.0]], &[[-1.6, -6.0], [-1.0, -9.0]], &[[12.0, 3.0]]]),
    Call { design: None, first: Some(0), snap: USUAL, name: "ACTION POST", from: ACE, kind: Kind::Fake, block: Block::Outside, to: 1.0, routes: [&[[13.0, 0.0], [34.0, 11.0]], &[[42.0, 0.0]], &[[4.0, 2.0], [7.0, 16.0]], &[[2.0, -6.0]], &[[8.0, 0.0], [9.0, -9.0]]] },
    Call { design: None, first: Some(2), snap: USUAL, name: "ACTION CROSS", from: PISTOL, kind: Kind::Fake, block: Block::Inside, to: 1.0, routes: [&[[42.0, 0.0]], &[[14.0, 0.0], [12.0, 1.4]], &[[7.0, 2.0], [11.0, 20.0]], &[[1.5, -6.0]], &[[2.0, -2.0], [3.5, -9.0]]] },
    // (With a fullback: in front of the runner, or out into the flat where nobody looks for him.)
    run("LEAD", HEAVY, Block::Inside, 1.0),
    run("LEAD WEAK", HEAVY, Block::Inside, -1.0),
    run("POWER I", HEAVY, Block::Power, 1.0),
    run("LEAD TOSS", HEAVY, Block::Outside, 1.0),
    Call { design: None, first: Some(2), snap: USUAL, name: "ACTION FLAT", from: HEAVY, kind: Kind::Fake, block: Block::Inside, to: 1.0, routes: [&[[13.0, 0.0], [34.0, 11.0]], &[[42.0, 0.0]], &[[1.5, -5.0], [3.0, -11.0]], &[[2.0, -4.0]], &[[8.0, 0.0], [9.5, 9.0]]] },
];

/// A play that is thrown, whatever else (for those that are none: [`crate::kicks`]).
pub const THROWS: u32 = 9;

pub fn called(p: &Play) -> &'static Call {
    crate::books::play(p.call)
}

/// What the formation of it is called.
pub fn formation(p: &Play) -> &'static str {
    called(p).formation()
}
impl Call {
    pub fn formation(&self) -> &'static str {
        self.design.map_or_else(|| FORMATIONS[self.from as usize], |d| &d.from)
    }
    /// For when it is a yard or two: most of them near the ball.
    fn close(&self) -> bool {
        self.design.map_or(self.from == HEAVY, |d| design::heavy(d) || d.men.iter().filter(|m| m.at[1].abs() > 9.0).count() < 2)
    }
    /// Something nobody expects: it works because it isn't seen often.
    pub fn odd(&self) -> bool {
        self.design.is_some_and(|d| d.steps.len() > 2 || d.snap != [8, 0] || d.steps.iter().any(|s| s.throws && s.who != 0))
    }
}

/// A run and nothing else: nobody goes out for a pass.
pub fn only_runs(p: &Play) -> bool {
    p.eleven != 0 && called(p).design.map_or(matches!(called(p).kind, Kind::Run | Kind::Read) && p.keeps != PULLS, design::only_runs)
}

/// Whether a fullback is there ([`leads`]).
pub fn heavy(p: &Play) -> bool {
    p.eleven != 0 && p.kick == 0 && called(p).design.map_or(called(p).from == HEAVY, design::heavy)
}
/// He stands where the third receiver would.
fn leads(p: &Play, slot: u32) -> bool {
    called(p).design.map_or(slot == 3 && heavy(p), |d| design::leads(d, slot))
}

/// Is somebody in this slot one a pass may go to?
pub fn eligible(slot: u32) -> bool {
    (1..=RUNNER).contains(&slot) || slot == TIGHT
}

/// Is it one of the five in the middle?
pub fn lineman(slot: u32) -> bool {
    slot == CENTER || GUARDS.contains(&slot) || TACKLES.contains(&slot)
}

/// Somebody gave the ball away underarm ([`crate::toss`]), from `a` to `b`: what that makes of the play that is called.
pub fn gone(men: &mut [Man], p: &mut Play, _a: usize, b: usize) {
    if p.eleven == 0 || p.kick != 0 || men[b].a.team != 0 || p.given != 0 || called(p).design.is_some() {
        return;
    }
    if men[b].a.slot == RUNNER {
        p.given = 1;
    } else if p.keeps == 0 && called(p).kind != Kind::Pass {
        p.keeps = KEEPS;
    }
}

/// Which play the computer calls. The one for the attack has one in mind and so has the head coach, by what each of them
/// likes; whose it is depends on how much the head coach leaves to others. [`Play::caller`] says so.
pub fn choose(p: &mut Play, rng: &mut Rng) -> u32 {
    let l = p.likes(p.club);
    let seed = rng.next_u64();
    let need = (p.first - p.line) / YARD;
    let close = p.quarter == 4 && (p.score[0] as i32 - p.score[1] as i32).abs() <= 8;
    let head = cast::head_calls(&l, p.down >= 3 && need > 2.5 || close, rng.f32());
    let theirs = calls(p, [l[cast::PASS], l[cast::DEEP], l[cast::BOLD]], &mut Rng(seed));
    if !head {
        p.caller = 0;
        return theirs;
    }
    let call = calls(p, [l[cast::HEAD_PASS], l[cast::HEAD_DEEP], l[cast::HEAD_BOLD]], &mut Rng(seed));
    // (The same play is no quarrel.)
    p.caller = 1 + (call != theirs) as u32;
    call
}

/// How much of a play goes deep (0 to 1).
fn deep(c: &Call) -> f32 {
    let far = match c.design {
        Some(d) => (0..11).filter(|k| d.catches(*k) && d.men[*k].way.last().is_some_and(|q| q[0] >= 20.0)).count(),
        None => c.routes.iter().filter(|r| r.iter().any(|q| q[0] >= 26.0)).count(),
    };
    (far as f32 / 2.0).min(1.0)
}

/// What somebody calls who likes to throw, to throw far and to take a risk so much (0 to 1 each): more often a run the
/// less there is to go.
fn calls(p: &Play, [pass, far, bold]: [f32; 3], rng: &mut Rng) -> u32 {
    let need = (p.first - p.line) / YARD;
    let runs = match p.down {
        1 => 0.50,
        2 if need < 4.0 => 0.60,
        2 => if need < 8.0 { 0.42 } else { 0.28 },
        _ if need < 2.5 => 0.62,
        _ if need < 5.5 => 0.28,
        _ => 0.10,
    };
    let runs = (runs - 0.40 * (pass - 0.5) - if need < 2.5 { 0.20 * (bold - 0.5) } else { 0.0 }).clamp(0.04, 0.85);
    let u = rng.f32();
    let kinds: &[Kind] = if u < runs { &[Kind::Run, Kind::Run, Kind::Read] } else if u < runs + 0.18 && need < 9.0 { &[Kind::Rpo] } else if need < 9.0 && p.down < 4 { &[Kind::Pass, Kind::Pass, Kind::Fake] } else { &[Kind::Pass] };
    let kind = kinds[(rng.next_u64() % kinds.len() as u64) as usize];
    // (For the last yard or two with a fullback, mostly.)
    let heavy = need < 2.5 && matches!(kind, Kind::Run | Kind::Fake) && rng.f32() < 0.65;
    let book = &crate::books::of(p, p.club).plays;
    let some = |f: &dyn Fn(&Call) -> bool| -> Vec<u32> { book.iter().copied().filter(|k| f(crate::books::play(*k))).collect() };
    let runs = |k: Kind| matches!(k, Kind::Run | Kind::Read | Kind::Rpo);
    let mut all = some(&|c| c.kind == kind && (!heavy || c.close()));
    // (Not every book has everything: then what is most like it.)
    if all.is_empty() { all = some(&|c| c.kind == kind) }
    if all.is_empty() { all = some(&|c| runs(c.kind) == runs(kind)) }
    if all.is_empty() { all = book.clone() }
    // (Far ones as often as they like them.)
    let odds: Vec<f32> = all.iter().map(|k| (1.0 + 2.6 * (far - 0.5) * (2.0 * deep(crate::books::play(*k)) - 1.0)).max(0.12) * if crate::books::play(*k).odd() { 0.12 + 0.36 * bold } else { 1.0 }).collect();
    let mut u = rng.f32() * odds.iter().sum::<f32>();
    for (k, o) in all.iter().zip(&odds) {
        u -= o;
        if u < 0.0 {
            return *k;
        }
    }
    all[0]
}

/// The side the slot is on (1: to the right), the one the tight end is on, and the one a run goes to.
fn sides(p: &Play) -> (f32, f32, f32) {
    let c = called(p);
    if let Some(d) = c.design {
        return design::sides(p, d);
    }
    let s = if p.flip == 0 { 1.0 } else { -1.0 };
    let t = if matches!(c.from, SPREAD | PISTOL) { -s } else { s };
    (s, t, t * c.to)
}

/// Where a run is meant to go through (z).
fn hole(p: &Play) -> f32 {
    if let Some(d) = called(p).design {
        return design::hole(p, d);
    }
    let d = sides(p).2;
    d * match called(p).block {
        Block::Inside => 1.1,
        Block::Outside => 4.4,
        Block::Power => 2.7,
        Block::Counter => 2.5,
    }
}

/// Everybody's place in the play that is called. The same play is lined up the same way however often it is asked for.
pub fn line_up(p: &Play) -> Vec<Place> {
    let mut rng = Rng::stream(((p.seed as u64) << 16) ^ p.count as u64, "eleven");
    let c = called(p);
    let (s, t, d) = sides(p);
    let x = p.line;
    if let Some(g) = c.design {
        let (mut out, marks) = design::line_up(p, g);
        let at = |k: u32| out.iter().find(|l| l.slot == k).map_or([0.0; 2], |l| [l.at.x - x, l.at.z]);
        let zs = [at(marks[0])[1].min(-4.4), at(marks[1])[1].max(4.4)];
        // (Nobody covers from inside the line.)
        let out_of = |z: f32| if z.abs() < 4.2 { 4.6 * if z.abs() > 0.4 { z.signum() } else { s } } else { z };
        let slot = out_of(at(marks[2])[1]);
        let tight = out_of(at(marks[3])[1]).abs().min(9.0);
        defends(p, &mut rng, &mut out, (s, t), zs, slot, tight, marks);
        apart(p, &mut out);
        covers(p, &mut out, s, t);
        return out;
    }
    let mut out: Vec<Place> = Vec::new();
    let mut add = |slot: u32, team: u32, job: Job, which: usize, at: [f32; 2], marks: Option<u32>| out.push(Place { slot, team, job, which, at: Vec3::new((x + at[0]).clamp(-END + 1.0, END - 1.5), 0.0, at[1]), path: Vec::new(), marks, duty: MAN, zone: [0.0; 3] });
    let wide = [rng.range(13.5, 17.0), rng.range(13.5, 17.0)];
    // The wide ones are always on the left (1) and on the right (2).
    let (near, far) = if s > 0.0 { (2, 1) } else { (1, 2) };
    let (quarter, runner, slot, tight) = match c.from {
        SPREAD => ([-5.0, 0.0], [-5.2, -d * 1.9], [-1.4, s * rng.range(6.5, 7.8)], [-0.9, t * 3.55]),
        TRIPS => ([-5.0, 0.0], [-5.2, -d * 1.9], [-1.4, s * rng.range(8.6, 9.6)], [-1.0, t * 5.2]),
        PISTOL => ([-3.7, 0.0], [-6.7, 0.0], [-1.4, s * rng.range(6.5, 7.8)], [-0.9, t * 3.55]),
        HEAVY => ([-1.55, 0.0], [-6.6, 0.0], [-4.1, s * 0.12], [-0.9, t * 3.55]),
        _ => ([-1.55, 0.0], [-6.4, 0.0], [-1.6, s * 5.0], [-0.9, t * 3.55]),
    };
    add(0, 0, Job::Passer, 3, quarter, None);
    let mut zs = [0.0; 2];
    for (k, side) in [(near, s), (far, -s)] {
        zs[k as usize - 1] = side * wide[k as usize - 1];
        add(k, 0, Job::Receiver, 7 - k as usize, [-0.7, side * wide[k as usize - 1]], None);
    }
    let heavy = c.from == HEAVY;
    add(3, 0, Job::Receiver, if heavy { LEADS } else { 4 }, slot, None);
    add(RUNNER, 0, Job::Runner, 2, runner, None);
    for (slot, which, x, z) in [(GUARDS[0], 0, -0.75, -1.15), (GUARDS[1], 1, -0.75, 1.15), (CENTER, 7, -0.55, 0.0), (TACKLES[0], 8, -0.95, -2.35), (TACKLES[1], 9, -0.95, 2.35)] {
        add(slot, 0, Job::Blocker, which, [x, z], None);
    }
    add(TIGHT, 0, Job::Receiver, 10, tight, None);
    defends(p, &mut rng, &mut out, (s, t), zs, slot[1], tight[1].abs(), [1, 2, 3, TIGHT, RUNNER]);
    covers(p, &mut out, s, t);
    let (_, by) = mesh(p);
    for l in out.iter_mut().filter(|l| eligible(l.slot)) {
        l.path = path(p, l.slot, l.at);
        if l.slot == RUNNER && c.kind != Kind::Pass && c.kind != Kind::Fake {
            // (By the passer, through the hole and on.)
            l.path = vec![[by.x, by.z], [p.line + 0.8, hole(p)], [p.line + 7.0, hole(p) * 1.15]];
        }
    }
    out
}

/// Those who defend, against wide ones at `zs`, somebody between them at `slot`, and a tight end so far out. `marks`: whom
/// they have, by slot: those two, the one between, the tight end, and whoever comes out of the backfield.
#[allow(clippy::too_many_arguments)]
fn defends(p: &Play, rng: &mut Rng, out: &mut Vec<Place>, (s, t): (f32, f32), zs: [f32; 2], slot: f32, tight: f32, marks: [u32; 5]) {
    let (x, heavy) = (p.line, heavy(p));
    let mut add = |slot: u32, team: u32, job: Job, which: usize, at: [f32; 2], marks: Option<u32>| out.push(Place { slot, team, job, which, at: Vec3::new((x + at[0]).clamp(-END + 1.0, END - 1.5), 0.0, at[1]), path: Vec::new(), marks, duty: MAN, zone: [0.0; 3] });
    // Those who defend: four on the line, each with a gap of its own, two behind them, and five who cover.
    let blitz = p.cover == cover::BLITZ;
    let near_goal = GOAL - p.line < 6.0;
    let press = rng.f32() < if cover::presses(p.cover) { 0.10 + 0.50 * p.likes(1 - p.club.min(1))[cast::PRESS] } else { 0.0 };
    for (k, z) in zs.into_iter().enumerate() {
        let off = if press || near_goal { rng.range(1.6, 2.2) } else { rng.range(4.5, 6.5) };
        add(COVERS[k], 1, Job::Cover, HOLDS + 6 - k, [off, z * 0.96], Some(marks[k]));
    }
    // (Against a fullback a third linebacker comes on for the third corner, and stands where the tight end isn't.)
    if heavy {
        add(COVERS[2], 1, Job::Cover, SAM, [rng.range(3.4, 4.2), -t * 4.0], Some(marks[2]));
    } else {
        add(COVERS[2], 1, Job::Cover, HOLDS + 4, [rng.range(3.5, 5.0), slot * 0.95], Some(marks[2]));
    }
    add(seven::DEEP, 1, Job::Deep, HOLDS + 3, [rng.range(12.0, 14.5), -s * 1.5], None);
    add(RUSHERS[0], 1, Job::Rusher, HOLDS, [0.85, t * 1.75], None);
    add(RUSHERS[1], 1, Job::Rusher, HOLDS + 1, [0.85, -t * 0.50], None);
    add(ENDS[0], 1, Job::Rusher, HOLDS + 7, [0.90, t * 2.95], None);
    add(ENDS[1], 1, Job::Rusher, HOLDS + 8, [0.90, -t * 3.05], None);
    let up = if blitz { 3.0 } else { rng.range(4.2, 5.0) };
    add(BACKER, 1, if blitz { Job::Rusher } else { Job::Backer }, HOLDS + 2, [up, t * 1.0], None);
    add(WILL, 1, if blitz { Job::Rusher } else { Job::Backer }, HOLDS + 9, [up, -t * 2.2], (!blitz).then_some(marks[4]));
    add(STRONG, 1, Job::Deep, HOLDS + 10, [if near_goal { 4.0 } else { rng.range(6.0, 7.5) }, (tight + 0.9) * t], Some(marks[3]));
}

/// Whoever stands in somebody else after all of that makes room: those behind the line, a step at a time.
fn apart(p: &Play, out: &mut [Place]) {
    for _ in 0..6 {
        let mut all_right = true;
        for i in 0..out.len() {
            if out[i].team != 1 || matches!(out[i].slot, k if RUSHERS.contains(&k) || ENDS.contains(&k)) {
                continue;
            }
            let near = (0..out.len()).find(|j| *j != i && out[*j].team == 1 && out[i].at.distance(out[*j].at) < 1.0);
            if let Some(j) = near {
                all_right = false;
                let (a, b) = (out[i].at, out[j].at);
                out[i].at.x = (a.x + if a.x >= b.x { 0.8 } else { -0.4 }).max(p.line + 1.6).min(END - 1.0);
                out[i].at.z = (a.z + if a.z > b.z || a.z == b.z && i > j { 0.7 } else { -0.7 }).clamp(-WIDE + 1.0, WIDE - 1.0);
            }
        }
        if all_right {
            return;
        }
    }
}

/// Who comes that one wouldn't think of, who from the line doesn't, and who has whom instead.
fn others(p: &Play, out: &mut [Place], s: f32, t: f32) {
    let of = |out: &[Place], k: u32| out.iter().find(|l| l.slot == k).map_or((None, Vec3::ZERO), |l| (l.marks, l.at));
    // (Those who came on for the tight end and for whoever comes out of the backfield.)
    let (tight, runner) = (of(out, STRONG).0, of(out, WILL).0);
    let between = of(out, COVERS[2]);
    fn comes(p: &Play, out: &mut [Place], k: u32, x: f32, z: f32) {
        for l in out.iter_mut().filter(|l| l.slot == k) {
            (l.job, l.marks, l.at.x, l.at.z) = (Job::Rusher, None, p.line + x, z);
        }
    }
    fn has(out: &mut [Place], k: u32, whom: Option<u32>) {
        out.iter_mut().filter(|l| l.slot == k).for_each(|l| (l.marks, l.duty) = (whom, MAN));
    }
    let drops = |out: &mut [Place]| out.iter_mut().filter(|l| l.slot == ENDS[1]).for_each(|l| l.job = Job::Backer);
    match p.cover {
        cover::COVER_0 => {
            comes(p, out, BACKER, 2.6, t * 0.6);
            comes(p, out, WILL, 2.6, -t * 1.8);
            has(out, seven::DEEP, runner);
            out.iter_mut().filter(|l| l.slot == seven::DEEP).for_each(|l| l.at.x = l.at.x.min(p.line + 6.5));
        }
        cover::TWO_MAN => has(out, BACKER, tight),
        cover::ROBBER => has(out, BACKER, tight),
        cover::SPY => {
            // (Whoever means to throw it, if nobody has him already.)
            let who = called(p).design.and_then(|d| d.steps.iter().rfind(|s| s.throws)).map_or(0, |s| design::SLOTS[s.who as usize]);
            if out.iter().any(|l| l.team == 1 && l.slot != WILL && l.marks == Some(who)) || runner == Some(who) {
                has(out, BACKER, None);
                out.iter_mut().filter(|l| l.slot == BACKER).for_each(|l| (l.duty, l.zone) = (ZONE, [6.0, 0.0, 6.0]));
            } else {
                has(out, BACKER, runner);
                has(out, WILL, Some(who));
            }
        }
        cover::DROP_EIGHT | cover::PREVENT => drops(out),
        cover::FIRE_ZONE => {
            comes(p, out, BACKER, 3.0, -t * 1.1);
            comes(p, out, WILL, 2.4, -t * 3.6);
            drops(out);
        }
        cover::NICKEL => {
            let side = if between.1.z.abs() > 0.5 { between.1.z.signum() } else { s };
            comes(p, out, COVERS[2], 1.8, side * between.1.z.abs().clamp(4.6, 6.0));
            has(out, STRONG, between.0);
            has(out, BACKER, tight);
        }
        cover::CORNER => comes(p, out, if t > 0.0 { COVERS[1] } else { COVERS[0] }, 2.0, t * 8.5),
        cover::SAFETY => {
            comes(p, out, STRONG, 2.6, t * 5.0);
            has(out, BACKER, tight);
        }
        cover::HOUSE => {
            comes(p, out, BACKER, 2.4, t * 0.6);
            comes(p, out, WILL, 2.4, -t * 1.8);
            comes(p, out, STRONG, 2.4, t * 4.6);
            has(out, seven::DEEP, tight);
            out.iter_mut().filter(|l| l.slot == seven::DEEP).for_each(|l| l.at = Vec3::new(l.at.x.min(p.line + 6.5), 0.0, t * 2.5));
        }
        cover::GOAL_LINE => {
            for (k, x, z) in [(BACKER, 2.2, t * 0.7), (WILL, 2.2, -t * 2.0), (STRONG, 2.0, t * 5.0), (seven::DEEP, 4.6, -t * 1.0)] {
                out.iter_mut().filter(|l| l.slot == k).for_each(|l| l.at = Vec3::new(p.line + x, 0.0, z));
            }
            has(out, seven::DEEP, None);
        }
        _ => return,
    }
    apart(p, out);
}

/// What everybody who covers has to do in what is called against the pass.
fn covers(p: &Play, out: &mut [Place], s: f32, t: f32) {
    let [left, right, slot] = COVERS;
    let has = |k: u32, duty: u32, zone: [f32; 3]| (k, duty, zone);
    others(p, out, s, t);
    let four = |mid: [f32; 3]| vec![
        has(left, ZONE, [4.5, -15.0, 4.5]), has(right, ZONE, [4.5, 15.0, 4.5]), has(slot, ZONE, [6.0, s * 8.0, 4.5]), has(WILL, ZONE, [6.0, -s * 7.0, 4.5]),
        has(seven::DEEP, DEEP, [13.0, -t * 10.5, 12.0]), has(STRONG, DEEP, [13.0, t * 10.5, 12.0]), (BACKER, if mid[0] > 10.0 { DEEP } else { ZONE }, mid),
    ];
    let all: Vec<(u32, u32, [f32; 3])> = match p.cover {
        cover::TAMPA_2 => four([12.0, 0.0, 5.0]),
        cover::TWO_MAN => vec![has(seven::DEEP, DEEP, [13.5, -t * 10.5, 12.0]), has(STRONG, DEEP, [13.5, t * 10.5, 12.0])],
        cover::ROBBER => vec![has(seven::DEEP, DEEP, [14.0, 0.0, 30.0]), has(STRONG, ZONE, [8.5, 0.0, 8.0])],
        cover::SPY | cover::SAFETY | cover::NICKEL => vec![has(seven::DEEP, DEEP, [13.0, 0.0, 30.0])],
        cover::COVER_6 => vec![
            has(if t > 0.0 { right } else { left }, DEEP, [12.0, t * 17.0, 5.5]), has(STRONG, DEEP, [11.5, t * 6.0, 6.0]),
            has(if t > 0.0 { left } else { right }, ZONE, [4.5, -t * 15.0, 4.5]), has(seven::DEEP, DEEP, [13.0, -t * 10.5, 9.5]),
            has(slot, ZONE, [5.5, s * 9.0, 6.0]), has(BACKER, ZONE, [6.5, t * 1.0, 5.5]), has(WILL, ZONE, [5.5, -s * 7.5, 5.5]),
        ],
        cover::DROP_EIGHT => vec![
            has(left, DEEP, [13.0, -15.5, 7.5]), has(right, DEEP, [13.0, 15.5, 7.5]), has(seven::DEEP, DEEP, [14.0, 0.0, 8.5]),
            has(slot, ZONE, [5.5, s * 12.0, 5.0]), has(STRONG, ZONE, if s == t { [5.5, -s * 12.0, 5.0] } else { [5.5, t * 12.0, 5.0] }),
            has(BACKER, ZONE, [8.0, t * 4.0, 4.5]), has(WILL, ZONE, [8.0, -t * 4.5, 4.5]), has(ENDS[1], ZONE, [5.0, 0.0, 4.5]),
        ],
        cover::PREVENT => vec![
            has(left, DEEP, [18.0, -17.0, 6.0]), has(right, DEEP, [18.0, 17.0, 6.0]), has(seven::DEEP, DEEP, [19.0, -t * 5.8, 6.5]), has(STRONG, DEEP, [19.0, t * 5.8, 6.5]),
            has(slot, ZONE, [10.0, s * 11.0, 7.0]), has(BACKER, ZONE, [10.0, 0.0, 6.0]), has(WILL, ZONE, [10.0, -s * 11.0, 7.0]), has(ENDS[1], ZONE, [6.0, 0.0, 6.0]),
        ],
        cover::FIRE_ZONE => vec![
            has(left, DEEP, [13.0, -15.5, 7.5]), has(right, DEEP, [13.0, 15.5, 7.5]), has(seven::DEEP, DEEP, [14.0, 0.0, 8.5]),
            has(slot, ZONE, [5.5, s * 9.0, 6.0]), has(STRONG, ZONE, if s == t { [6.0, 0.0, 6.0] } else { [5.5, t * 9.0, 6.0] }), has(ENDS[1], ZONE, [5.0, -t * 6.5, 5.5]),
        ],
        cover::CORNER => vec![
            has(if t > 0.0 { left } else { right }, DEEP, [13.0, -t * 15.5, 7.5]), has(seven::DEEP, DEEP, [14.0, 0.0, 8.5]), has(STRONG, DEEP, [12.5, t * 15.0, 7.5]),
            has(slot, ZONE, [5.5, s * 9.5, 6.0]), has(BACKER, ZONE, [6.0, t * 7.0, 6.0]), has(WILL, ZONE, [6.0, -t * 5.0, 6.0]),
        ],
        cover::GOAL_LINE => vec![has(seven::DEEP, ZONE, [5.0, -t * 1.0, 10.0]), has(BACKER, ZONE, [3.0, t * 1.0, 6.0])],
        cover::COVER_0 | cover::HOUSE => Vec::new(),
        cover::COVER_2 => vec![
            has(left, ZONE, [4.5, -15.0, 4.5]),
            has(right, ZONE, [4.5, 15.0, 4.5]),
            has(slot, ZONE, [6.0, s * 8.0, 4.5]),
            has(BACKER, ZONE, [8.0, 0.0, 5.0]),
            has(WILL, ZONE, [6.0, -s * 7.0, 4.5]),
            has(seven::DEEP, DEEP, [13.0, -t * 10.5, 12.0]),
            has(STRONG, DEEP, [13.0, t * 10.5, 12.0]),
        ],
        cover::COVER_3 => vec![
            has(left, DEEP, [13.0, -15.5, 7.5]),
            has(right, DEEP, [13.0, 15.5, 7.5]),
            has(seven::DEEP, DEEP, [14.0, 0.0, 8.5]),
            has(slot, ZONE, [5.0, s * 11.0, 5.5]),
            has(STRONG, ZONE, if s == t { [6.0, -s * 9.5, 5.5] } else { [6.0, t * 9.5, 5.5] }),
            has(BACKER, ZONE, [6.5, t * 3.2, 4.5]),
            has(WILL, ZONE, [6.5, -t * 3.2, 4.5]),
        ],
        cover::QUARTERS => vec![
            has(left, DEEP, [12.0, -17.0, 5.5]),
            has(right, DEEP, [12.0, 17.0, 5.5]),
            has(seven::DEEP, DEEP, [11.0, -t * 5.8, 6.0]),
            has(STRONG, DEEP, [11.0, t * 5.8, 6.0]),
            has(slot, ZONE, [5.5, s * 9.0, 7.0]),
            has(BACKER, ZONE, [6.0, 0.0, 6.0]),
            has(WILL, ZONE, [5.5, -s * 8.0, 7.0]),
        ],
        // (Man to man: somebody deep in the middle, and one who looks for whatever crosses.)
        cover::MAN_FREE => vec![has(seven::DEEP, DEEP, [13.0, 0.0, 30.0]), has(BACKER, ZONE, [6.0, 0.0, 6.0])],
        _ => vec![has(seven::DEEP, DEEP, [11.0, 0.0, 30.0])],
    };
    for (k, duty, zone) in all {
        for l in out.iter_mut().filter(|l| l.slot == k && l.job != Job::Rusher) {
            (l.duty, l.zone) = (duty, zone);
            l.marks = None;
            if duty == DEEP {
                let deep = k == seven::DEEP || k == STRONG && p.cover != cover::QUARTERS;
                l.at.x = l.at.x.max(p.line + if deep { 11.0 } else { 6.0 }).min(END - 1.5);
                l.at.z += (zone[1] - l.at.z) * if k == seven::DEEP || k == STRONG { 0.7 } else { 0.35 };
            }
        }
    }
}

/// Which of the routes of a play whoever is in `slot` runs.
fn goes(p: &Play, slot: u32) -> usize {
    let near = if p.flip == 0 { 2 } else { 1 };
    match slot {
        RUNNER => 3,
        TIGHT => 4,
        3 => 2,
        s if s == near => 0,
        _ => 1,
    }
}

/// Whether whoever is in `slot` is the first one the passer looks at in the play that is called.
pub fn first(p: &Play, slot: u32) -> bool {
    if let Some(d) = design::of(p) { return design::first(p, d, slot) }
    p.kick == 0 && eligible(slot) && if p.eleven != 0 { called(p).first == Some(goes(p, slot)) } else { slot != TIGHT && seven::FIRST[p.call as usize % seven::PLAYS.len()] == goes(p, slot) }
}

/// Where the one in `slot`, who starts at `from`, runs.
fn path(p: &Play, slot: u32, from: Vec3) -> Vec<[f32; 2]> {
    let k = goes(p, slot);
    let to = called(p).routes[k];
    if to.is_empty() { Vec::new() } else { seven::path(p, to, from, slot == RUNNER) }
}

/// The next play or the one before, while they stand there: everybody goes to where they belong in it.
pub fn call(men: &mut [Man], p: &mut Play, by: i32) {
    p.hike = 0;
    p.call = crate::books::on(p, by);
    // (Whatever somebody did about the one before.)
    (p.moved, p.stage, p.staged) = (0, 0, 0.0);
    let all = line_up(p);
    let who: Vec<(u32, crate::Id)> = men.iter().map(|m| (m.a.slot, id(m.e))).collect();
    for m in men.iter_mut() {
        let Some(l) = all.iter().find(|l| l.slot == m.a.slot) else { continue };
        m.a.post = [l.at.x, l.at.z];
        m.a.places = l.path.len() as u32;
        m.a.path[..l.path.len()].copy_from_slice(&l.path);
        (m.a.duty, m.a.zone, m.a.job) = (l.duty, l.zone, l.job as u32);
        m.a.mark = l.marks.and_then(|k| who.iter().find(|x| x.0 == k)).map_or(NOBODY, |x| x.1);
    }
    snaps_to(men, p, called(p).snap);
}

/// It goes from and to whoever this play says, and the person who was to get it goes on as whoever gets it now.
fn snaps_to(men: &mut [Man], p: &mut Play, [from, to]: [u32; 2]) {
    if p.kick != 0 || p.snaps == 0.0 || [p.snapper, p.taker] == [from, to] {
        return;
    }
    let find = |men: &[Man], slot: u32| men.iter().position(|m| m.a.team == 0 && m.a.slot == slot);
    let (Some(was), Some(now), Some(_)) = (find(men, p.taker), find(men, to), find(men, from)) else { return };
    (p.snapper, p.taker) = (from, to);
    men[was].a.carries = 0;
    let a = &mut men[now].a;
    (a.carries, a.side, a.secure) = (1, play::own_hand(a), 0.0);
    if p.human == id(men[was].e) {
        p.human = id(men[now].e);
    }
}

/// How far somebody still is from where they belong before the snap.
pub fn off(m: &Man) -> f32 {
    (Vec3::new(m.a.post[0], 0.0, m.a.post[1]) - level(m.com)).length()
}

/// To their place, round whoever is in the way, looking at the others; or along the line, right before the snap.
pub fn sets(men: &[Man], i: usize, p: &Play) -> [Vec3; 2] {
    let m = &men[i];
    if let Some(o) = design::trots(men, i, p) {
        return o;
    }
    let d = Vec3::new(m.a.post[0], 0.0, m.a.post[1]) - level(m.com);
    let face = if m.a.team == 0 { Vec3::X } else { Vec3::NEG_X };
    if d.length() > 0.30 {
        // (Along the line only behind the others: straight through them they trip over each other. Those who go the other
        // way a little further back.)
        let behind = face.x * (if m.a.team == 0 { 1.7 } else { 1.4 } + if d.z > 0.0 { 1.0 } else { 0.0 });
        let back = d.x - behind;
        let to = if d.z.abs() < 0.9 { d } else { Vec3::new(back, 0.0, if back * face.x < -0.5 { 0.25 * d.z.clamp(-3.0, 3.0) } else { d.z }) };
        let way = to.normalize_or(d);
        // (From one end of the line to the other they run.)
        let pace = 3.8 + (0.28 * (d.length() - 6.0)).clamp(0.0, 2.4);
        // (Near their place only as far from the others as there is room for both.)
        let room = 0.60 + 0.30 * ((d.length() - 0.5) / 1.5).clamp(0.0, 1.0);
        // (Nobody squeezes through between the others on the line: on its far side there is no way back.)
        let line = p.line - 1.55 * face.x;
        let go = crate::traffic::within(men, i, way * (2.2 * d.length()).min(pace), room, |x| x.a.mode == UP, |v| d.z.abs() > 0.9 && v.x * face.x > 0.0 && (m.com.x + 0.45 * v.x - line) * face.x > 0.0);
        [go, if d.length() > 3.0 { Vec3::ZERO } else { face }]
    } else {
        [d * 2.0, face]
    }
}

// ---- What they have in mind.

/// Does it look like a run, and has nobody made something else of it yet?
pub fn runs(p: &Play) -> bool {
    if let Some(d) = design::of(p) {
        return design::runs(p, d);
    }
    p.eleven != 0 && !matches!(called(p).kind, Kind::Pass | Kind::Fake) && p.keeps != PULLS
}

/// [`Play::keeps`]: he hasn't said yet; he pulled the ball out to throw it; or to run with it.
pub const PULLS: u32 = 1;
pub const KEEPS: u32 = 2;

/// The ball is still the passer's, and he is on his way to where he gives it away, or pretends to.
pub fn meets(p: &Play) -> bool {
    p.eleven != 0 && p.phase == LIVE && p.given == 0 && p.keeps == 0 && called(p).kind != Kind::Pass && called(p).design.is_none()
}

/// Where the ball changes hands: where he stands for it, and where the runner goes by.
fn mesh(p: &Play) -> (Vec3, Vec3) {
    let (_, _, d) = sides(p);
    let c = called(p);
    match c.from {
        SPREAD | TRIPS => (Vec3::new(p.line - 5.0, 0.0, 0.0), Vec3::new(p.line - 4.45, 0.0, -d * 0.10)),
        PISTOL => (Vec3::new(p.line - 3.9, 0.0, -d * 0.45), Vec3::new(p.line - 3.9, 0.0, d * 0.22)),
        _ => (Vec3::new(p.line - 3.5, 0.0, -d * 0.30), Vec3::new(p.line - 3.5, 0.0, d * 0.24)),
    }
}

/// The passer on a run: to the meeting place, the ball out to where the runner's arms will be. `None`: that is over.
pub fn gives(men: &[Man], i: usize, p: &mut Play, person: bool) -> Option<Order> {
    let m = &men[i];
    let c = called(p);
    let r = men.iter().position(|x| x.a.slot == RUNNER)?;
    let run = &men[r];
    let (stand, _) = mesh(p);
    let d = level(run.com - m.com);
    let far = d.length();
    let mut o = Order { holds: true, face: if far < 3.4 { d } else { Vec3::X }, ..Default::default() };
    let go = stand - level(m.com);
    o.go = (go * 3.5).clamp_length_max(3.6);
    if far < 1.3 && level(run.vel).length() > 1.0 {
        // (Along with him while it changes hands.)
        o.go = (o.go * 0.5 + level(run.vel) * 0.45).clamp_length_max(3.0);
    }
    // (By him and gone, or never there.)
    let by = p.clock > 0.9 && far > 1.35 && level(run.vel).dot(d) > 0.0 && run.com.x > m.com.x + 0.5;
    if run.a.mode != UP || by || p.clock > 2.6 || m.n.held > 0.4 {
        // Nothing comes of it: he makes the best of it himself.
        p.keeps = if c.kind == Kind::Fake || c.kind == Kind::Rpo { PULLS } else { KEEPS };
        return None;
    }
    let near = far < 1.25;
    if near && !person || c.kind == Kind::Fake && far < 0.85 {
        match c.kind {
            Kind::Fake => p.keeps = PULLS,
            Kind::Rpo => {
                // Somebody open, and those who should have him look at the runner: out with it.
                let good = seven::best(men, i, p).map_or(-9.0, |x| x.1);
                let wits = m.a.live[INTELLIGENCE] / 99.0;
                p.keeps = if good > 3.1 - 0.5 * wits { PULLS } else { p.keeps };
            }
            Kind::Read => {
                // The one nobody blocks: if he goes for the runner, round him.
                let (_, _, d) = sides(p);
                let end = men.iter().filter(|x| x.a.team == 1 && x.a.job == Job::Rusher as u32 && x.com.z * d < 0.0).max_by(|a, b| a.com.z.abs().total_cmp(&b.com.z.abs()));
                if end.is_some_and(|e| e.a.mode != UP || e.com.z.abs() < 2.9 && e.vel.z * d > 0.5) {
                    p.keeps = KEEPS;
                }
            }
            _ => {}
        }
        if p.keeps != 0 {
            return None;
        }
    }
    if far < 1.7 && c.kind != Kind::Fake {
        o.gives = Some(r);
    }
    Some(o)
}

/// The runner until he has it: past the passer with his arms open, then for the hole.
fn track(men: &[Man], i: usize, p: &Play) -> Order {
    let m = &men[i];
    let c = called(p);
    let q = &men[0];
    let (_, by) = mesh(p);
    let pace = top_speed(&m.a);
    let d = sides(p).2;
    // (After the first step the other way.)
    let wait = if c.block == Block::Counter { 0.42 } else { 0.0 };
    if p.clock < wait {
        return Order { go: Vec3::new(0.4, 0.0, -d * 2.6), face: Vec3::X, ..Default::default() };
    }
    let passed = (level(m.com) - by).dot(Vec3::new(p.line + 1.0, 0.0, hole(p)) - by) > 0.0;
    let to = if passed { Vec3::new(p.line + 1.0, 0.0, hole(p)) } else { by };
    let way = to - level(m.com);
    let far = level(q.com - m.com).length();
    // (He doesn't wait for it: the ball comes with him the last steps.)
    let speed = if p.given == 0 && p.keeps == 0 { if passed { 2.4 } else if far < 0.95 { 2.9 } else { (2.8 + 1.8 * (far - 0.6).max(0.0)).min(6.2) } } else { 0.75 * pace };
    // (Half turned to him, or the arm on the other side doesn't get there.)
    let at = if far < 1.5 { level(q.com - m.com).normalize_or_zero() * 0.55 } else { Vec3::ZERO };
    let face = if way.length() > 0.4 { way.normalize_or(Vec3::X) } else { Vec3::X } + at;
    Order { go: way.normalize_or(Vec3::X) * speed, sprint: false, takes: (far < 2.6 && p.given == 0 && p.keeps == 0 && c.kind != Kind::Fake).then_some(0), face, ..Default::default() }
}

/// With the ball behind the line: patient until there is a gap, then through it.
pub(crate) fn carry(men: &mut [Man], i: usize, p: &Play, rng: &mut Rng, aim: f32) -> Order {
    let m = &men[i];
    let pace = top_speed(&m.a);
    let sees = m.a.live[VISION] / 99.0;
    let near = seven::foes(men, 0, m.com).map_or(9.0, |x| x.0);
    let gate = p.line + 0.9;
    let left = (gate - m.com.x).max(0.0);
    let likes = runner::taste(m);
    let side = if aim.abs() > 0.3 { aim.signum() } else { m.a.bend };
    let mut best = (f32::MIN, aim, 0.0);
    for k in -14..=14 {
        let z = m.com.z + (aim - m.com.z) * 0.5 + k as f32 * 0.5;
        if z.abs() > WIDE - 1.0 {
            continue;
        }
        let q = Vec3::new(gate, 0.0, z);
        let t = (q - level(m.com)).length() / (0.85 * pace);
        // Room between those who would stop him there and those who block.
        let mut room = 2.4f32;
        for x in men.iter().filter(|x| x.a.slot != m.a.slot && x.a.mode != DOWN) {
            let there = level(x.com + x.vel * (0.6 * t).min(0.5));
            let d = there - q;
            let off = Vec3::new(d.x * 0.55, 0.0, d.z).length();
            let taken = x.a.team == 1 && men.iter().any(|b| b.a.team == 0 && b.a.slot != m.a.slot && b.a.mode == UP && level(b.com - x.com).length() < 1.15);
            // (Whoever is free gets a step nearer.)
            let own = if x.a.team == 0 { 0.10 } else if taken { 0.60 } else { 0.55 + 1.6 * (0.4 + 0.6 * sees) * t.min(0.8) };
            room = room.min(off - own);
        }
        // (By how much they are out about it: the same for as long as they look at that hole.)
        room += likes.errs * libm::sinf(m.a.plan * 37.0 + k as f32 * 1.9 + (p.clock * 2.0) * (1.0 - sees));
        let beyond = ((z - m.com.z).abs() - likes.looks).max(0.0);
        let worth = 1.6 * room - likes.strays * (z - aim).abs() + likes.wide * (z * side).max(0.0) - 2.0 * beyond - likes.across * (z - m.com.z).abs() / (0.6 + 0.5 * left);
        if worth > best.0 {
            best = (worth, z, room);
        }
    }
    let (_, z, room) = best;
    let way = Vec3::new(gate + 0.8, 0.0, z) - level(m.com);
    // (Not into the backs of his own.)
    let go = if room < likes.waits && near > if likes.waits > 0.5 { 1.15 } else { 1.6 } && left > 0.8 && p.clock < likes.until { likes.slow } else { 1.0 };
    let mut o = mind::run(men, i, rng);
    let own = o.go.normalize_or(Vec3::X);
    o.go = (way.normalize_or(Vec3::X) * if near < 1.6 { 1.4 } else { 4.0 } + own).normalize_or(Vec3::X) * pace * go;
    o.sprint = go > 0.9;
    // (Both hands on it where many are close.)
    if men.iter().filter(|x| x.a.team == 1 && x.a.mode != DOWN && level(x.com - men[i].com).length() < 1.9).count() > 1 {
        o.protect = true;
    }
    if left > 1.0 {
        o.stiff = Vec3::ZERO;
    }
    o
}

/// Who blocks whom: worked out at the snap, and again for whoever has nobody any more.
pub fn marks(men: &mut [Man], p: &Play) {
    let run = runs(p);
    let c = called(p);
    let blocks = |m: &Man| m.a.team == 0 && (m.a.job == Job::Blocker as u32 || run && (m.a.slot == TIGHT && c.design.is_none() || leads(p, m.a.slot)));
    let fresh = p.clock < 0.02;
    let gone = |men: &[Man], m: &Man| men.iter().find(|x| x.is(m.a.mark)).is_none_or(|x| x.a.mode == DOWN || level(x.com - m.com).length() > 6.5 || x.com.x < m.com.x - 1.6 && run);
    if !fresh && !men.iter().any(|m| blocks(m) && m.a.mode == UP && gone(men, m)) {
        return;
    }
    let (_, _, d) = sides(p);
    let mut us: Vec<usize> = (0..men.len()).filter(|k| blocks(&men[*k]) && men[*k].a.mode == UP && (fresh || gone(men, &men[*k]))).collect();
    let taken: Vec<crate::Id> = men.iter().filter(|m| blocks(m) && !fresh && !gone(men, m)).map(|m| m.a.mark).collect();
    for k in &us {
        men[*k].a.mark = NOBODY;
    }
    let z = |k: usize| men[k].com.z;
    us.sort_by(|a, b| z(*a).total_cmp(&z(*b)));
    let mut give: Vec<(usize, usize)> = Vec::new();
    let mut them: Vec<usize> = (0..men.len()).filter(|k| men[*k].a.team == 1 && men[*k].a.mode != DOWN && men[*k].a.job == Job::Rusher as u32 && !taken.contains(&id(men[*k].e)) && men[*k].com.x > p.line - if run { 1.5 } else { 9.0 }).collect();
    let mut shift = 0.0;
    if run {
        let pulls = matches!(c.block, Block::Power | Block::Counter);
        shift = match c.block {
            Block::Inside => d * 0.45,
            Block::Outside => d * 0.80,
            _ => -d * 0.55,
        };
        if pulls && fresh && let Some(at) = us.iter().position(|k| GUARDS.contains(&men[*k].a.slot) && z(*k) * d < 0.0) {
            // The guard from the other side comes round and kicks out whoever is last on the line there; so the others
            // can all block inwards, and the ball goes through between.
            let g = us.remove(at);
            if let Some(k) = (0..them.len()).filter(|k| z(them[*k]) * d > 2.0).max_by(|a, b| (z(them[*a]) * d).total_cmp(&(z(them[*b]) * d))) {
                give.push((g, them.remove(k)));
            }
        }
        if c.kind == Kind::Read && fresh {
            // The one at the end of the other side is left alone: he is who gets read.
            if let Some(k) = them.iter().position(|k| z(*k) * d < -2.0) {
                them.remove(k);
            }
        }
    }
    them.sort_by(|a, b| z(*a).total_cmp(&z(*b)));
    // Side by side, nobody across anybody else's way: those on the line first.
    let cost = |a: usize, b: usize| {
        let e = level(men[b].com - men[a].com) - Vec3::Z * shift;
        // (The heavy ones take the heavy ones.)
        e.z * e.z + 0.15 * e.x * e.x + if men[a].a.slot == TIGHT { 2.5 } else { 0.0 }
    };
    let (n, m) = (us.len(), them.len());
    if n > 0 && m > 0 {
        let (few, many) = (n.min(m), n.max(m));
        let at = |i: usize, j: usize| if n <= m { cost(us[i], them[j]) } else { cost(us[j], them[i]) };
        // best[i][j]: the first i of the few with some of the first j of the many.
        let mut best = vec![vec![f32::MAX; many + 1]; few + 1];
        best[0] = vec![0.0; many + 1];
        for i in 1..=few {
            for j in i..=many {
                best[i][j] = (best[i - 1][j - 1] + at(i - 1, j - 1)).min(best[i][j - 1]);
            }
        }
        let (mut i, mut j) = (few, many);
        while i > 0 {
            if j > i && best[i][j] == best[i][j - 1] {
                j -= 1;
                continue;
            }
            give.push(if n <= m { (us[i - 1], them[j - 1]) } else { (us[j - 1], them[i - 1]) });
            (i, j) = (i - 1, j - 1);
        }
    }
    if run {
        // Whoever is left goes on to those behind them, the nearest to where the run goes first.
        let mut rest: Vec<usize> = us.iter().copied().filter(|k| !give.iter().any(|g| g.0 == *k)).collect();
        let mut second: Vec<usize> = (0..men.len()).filter(|k| men[*k].a.team == 1 && men[*k].a.mode != DOWN && matches!(men[*k].a.slot, BACKER | WILL | STRONG) && !give.iter().any(|g| g.1 == *k) && !taken.contains(&id(men[*k].e)) && men[*k].com.x < p.line + 8.5).collect();
        second.sort_by(|a, b| (z(*a) - hole(p)).abs().total_cmp(&(z(*b) - hole(p)).abs()));
        for k in second {
            let Some(at) = (0..rest.len()).min_by(|a, b| (z(rest[*a]) + shift - z(k)).abs().total_cmp(&(z(rest[*b]) + shift - z(k)).abs())) else { break };
            give.push((rest.remove(at), k));
        }
    }
    for (a, b) in give {
        men[a].a.mark = id(men[b].e);
    }
}

/// Moves somebody out of the way of a run: gets in front of them on the side it goes by, and drives.
pub(crate) fn digs(men: &[Man], i: usize, p: &Play, by: f32) -> Order {
    let m = &men[i];
    let pace = top_speed(&m.a);
    let d = sides(p).2;
    let c = called(p);
    let back = men.iter().find(|x| x.a.carries != 0).is_none_or(|x| x.com.x < p.line + 0.3);
    let ends = if back { p.line + 1.4 } else { f32::MAX };
    let Some(k) = men.iter().position(|x| x.is(m.a.mark)) else {
        // Nobody: the same way as everybody, to help.
        let near = (0..men.len()).filter(|k| men[*k].a.team == 1 && men[*k].a.mode == UP && men[*k].com.x > m.com.x - 0.8).min_by(|a, b| level(men[*a].com - m.com).length().total_cmp(&level(men[*b].com - m.com).length()));
        return near.map_or(Order { go: Vec3::new(2.0, 0.0, d * 1.5), face: Vec3::X, ..Default::default() }, |k| drives(men, i, k, by, ends));
    };
    let pulls = matches!(c.block, Block::Power | Block::Counter) && GUARDS.contains(&m.a.slot) && m.a.post[1] * d < 0.0;
    if pulls && m.com.z * d < 1.7 && m.com.x < p.line + 0.4 {
        // Along behind the others, then up through the hole.
        let to = Vec3::new(p.line - 1.9, 0.0, hole(p) - d * 0.1) - level(m.com);
        return Order { go: to.normalize_or(Vec3::Z * d) * 0.85 * pace, sprint: true, face: Vec3::new(0.35, 0.0, d), ..Default::default() };
    }
    if matches!(c.block, Block::Power | Block::Counter) && GUARDS.contains(&m.a.slot) && m.a.post[1] * d < 0.0 {
        return kicks(men, i, k, d);
    }
    // Whoever has nobody right in front of them (the center, mostly) goes in together with whoever is next to them first,
    // against somebody on the line. Only when the one behind comes up, or the ball is past, do they take that one on; and
    // they never walk out there alone before.
    if back && men[k].com.x - p.line > 1.0 && level(men[k].com - m.com).length() > if p.clock < 0.8 { 1.9 } else { 2.8 } && p.clock < 2.6 {
        let near = (0..men.len()).filter(|f| men[*f].a.team == 1 && men[*f].a.mode == UP && men[*f].a.job == Job::Rusher as u32).map(|f| (level(men[f].com - m.com).length() + 0.5 * (men[f].com.x - p.line).max(0.0), f)).filter(|x| x.0 < 2.3).min_by(|a, b| a.0.total_cmp(&b.0));
        if let Some(f) = near {
            return drives(men, i, f.1, by, ends);
        }
        // (Nobody there: up to the line and no further, across from him.)
        let to = Vec3::new(p.line + 0.25, 0.0, men[k].com.z.clamp(m.a.post[1] - 2.0, m.a.post[1] + 2.0)) - level(m.com);
        return Order { go: (to * 2.4).clamp_length_max(2.4), face: level(men[k].com - m.com), low: 0.25, ..Default::default() };
    }
    drives(men, i, k, by, ends)
}

/// Out to the side with him, from the inside: first between him and the way the ball comes, then through him.
fn kicks(men: &[Man], i: usize, k: usize, d: f32) -> Order {
    let (m, f) = (&men[i], &men[k]);
    let pace = top_speed(&m.a);
    let e = level(f.com - m.com);
    let skill = m.a.live[BLOCKING] / 99.0;
    let t = (e.length() / (0.7 * pace)).min(0.6);
    let to = level(f.com + f.vel * t - m.com) + Vec3::new(-0.40, 0.0, -d * 0.50);
    let inside = e.z * d > 0.25;
    if e.length() < 1.3 && inside {
        let way = Vec3::new(0.55, 0.0, d).normalize();
        return Order { go: way * (1.6 + 2.4 * skill) + to * 1.6 + level(f.vel) * 0.6, face: e, low: 0.38, churn: true, block: Some(k), sprint: true, ..Default::default() };
    }
    Order { go: (to * 5.0 + level(f.vel) * 0.7).clamp_length_max(0.9 * pace), face: e, sprint: e.length() > 1.6, low: 0.25, block: (e.length() < 1.15).then_some(k), ..Default::default() }
}

/// How much harder than on a pass they push on a run, and those they push back: the ones know where it goes and fire out.
pub const FIRES: [f32; 2] = [2.8, 0.9];

/// `ends`: how far up the field they go with it (x).
fn drives(men: &[Man], i: usize, k: usize, by: f32, ends: f32) -> Order {
    let (m, f) = (&men[i], &men[k]);
    let pace = top_speed(&m.a);
    let d = level(f.com + f.vel * 0.15 - m.com);
    let far = d.length();
    // On the side the run goes by.
    let side = if (by - f.com.z).abs() < 0.25 { 0.0 } else { (by - f.com.z).signum() };
    if far < 1.35 {
        let way = Vec3::new(1.0, 0.0, -0.55 * side).normalize();
        let to = d + Vec3::new(-0.35, 0.0, 0.22 * side);
        let skill = m.a.live[BLOCKING] / 99.0;
        let mut go = to * 2.6 + way * (0.8 + 2.0 * skill) + Vec3::new(f.vel.x * 0.40, 0.0, f.vel.z * 0.95);
        // (A step or two over the line, and they stand there: whoever runs on with it leaves the hole behind them, and ends
        // up on the ground on top of the other one.)
        go.x = go.x.min((ends - m.com.x).max(-0.4) * 3.0);
        return Order { go, face: d, low: 0.38, churn: true, block: Some(k), sprint: far > 0.9, ..Default::default() };
    }
    // (To where he will be, not to where he is, and between him and the way the ball comes.)
    let t = (far / (0.8 * pace)).min(0.7);
    let there = level(f.com + f.vel * t);
    let lane = men.iter().find(|x| x.a.slot == RUNNER).map_or(there - Vec3::X, |r| level(r.com).lerp(Vec3::new(f.com.x, 0.0, by), 0.45));
    let to = there + (lane - there).normalize_or(Vec3::NEG_X) * 0.55 - level(m.com);
    Order { go: to.normalize_or(Vec3::X) * pace * if far > 2.2 { 0.92 } else { 0.75 }, face: if far < 3.0 { d } else { Vec3::ZERO }, sprint: far > 2.2, low: 0.15, ..Default::default() }
}

/// Between a man of theirs and the passer.
pub(crate) fn protects(men: &[Man], i: usize, p: &Play) -> Order {
    let m = &men[i];
    let at = men.iter().find(|x| x.a.carries != 0).map_or(Vec3::new(p.line - 6.0, 0.0, 0.0), |x| level(x.com));
    // (He stands where he does in a moment, and never in front of them.)
    let at = Vec3::new(at.x.min(p.line - 5.0), 0.0, at.z);
    let mine = men.iter().position(|x| x.is(m.a.mark)).filter(|k| men[*k].a.mode != DOWN);
    let mut o = match mine {
        Some(k) => seven::wall(men, i, k, at, 0.80),
        None => {
            // To help: whoever of theirs is nearest to being through.
            let k = (0..men.len()).filter(|k| men[*k].a.team == 1 && men[*k].a.mode == UP && men[*k].com.x < p.line + 1.2 && level(men[*k].com - m.com).length() < 3.0).min_by(|a, b| level(men[*a].com - at).length().total_cmp(&level(men[*b].com - at).length()));
            match k {
                Some(k) => seven::wall(men, i, k, at, 0.84),
                None => Order { go: (Vec3::new(p.line - 2.2, 0.0, m.a.post[1] * 1.1) - level(m.com)).clamp_length_max(2.0), face: Vec3::X, ..Default::default() },
            }
        }
    };
    if m.com.x > p.line - 0.2 {
        o.go.x = o.go.x.min(-0.5);
    }
    o
}

/// A receiver on a run: in the way of whoever covers him, as long as it lasts.
pub(crate) fn stalks(men: &[Man], i: usize, p: &Play, by: f32) -> Order {
    let m = &men[i];
    let k = (0..men.len()).filter(|k| men[*k].a.team == 1 && men[*k].a.mode != DOWN && !matches!(men[*k].a.slot, BACKER | WILL) && men[*k].a.job != Job::Rusher as u32).min_by(|a, b| {
        let far = |k: usize| level(men[k].com - m.com).length() + 0.35 * (men[k].com.z - by).abs();
        far(*a).total_cmp(&far(*b))
    });
    match k {
        Some(k) => {
            let f = &men[k];
            if level(f.com - m.com).length() < 1.4 { drives(men, i, k, by, f32::MAX) } else { seven::wall(men, i, k, Vec3::new(p.line, 0.0, by), 0.72) }
        }
        None => Order { go: Vec3::X * 3.0, ..Default::default() },
    }
}

/// How soon, and how well, somebody sees what a play is (0 to 1).
fn reader(a: &Athlete) -> f32 {
    ((0.6 * a.live[AWARENESS] + 0.4 * a.live[INTELLIGENCE]) / 99.0 - 0.42).clamp(0.0, 0.5) * 2.0
}

/// Whether somebody who defends takes it for a run just now.
pub fn believes(m: &Man, p: &Play) -> bool {
    let wits = reader(&m.a);
    let far = (m.com.x - p.line).max(0.0);
    // (Those who cover look at their men first.)
    let own = if matches!(m.a.slot, BACKER | WILL) { 0.0 } else { 0.35 };
    if let Some(d) = design::of(p) {
        let late = 0.50 + own + 0.55 * (1.0 - wits) + 0.02 * far;
        // (What looks like a run is one until somebody has the ball who means to throw it; and for a moment after that.)
        if !design::sells(p, d) {
            let was = p.stage > 0 || p.faked != 0;
            return was && m.a.job != Job::Rusher as u32 && p.clock - p.staged < 0.25 + 0.85 * (1.0 - wits) && far < 9.0;
        }
        return p.clock > if m.a.job == Job::Rusher as u32 { 0.20 + 0.25 * (1.0 - wits) } else { late };
    }
    if m.a.job == Job::Rusher as u32 {
        // (On the line it is plain at once: who comes at him, and who drops back.)
        return match called(p).kind {
            Kind::Pass => false,
            Kind::Fake => p.clock < 0.7,
            _ => p.clock > 0.20 + 0.25 * (1.0 - wits),
        };
    }
    let late = 0.50 + own + 0.55 * (1.0 - wits) + 0.02 * far;
    match called(p).kind {
        Kind::Pass => false,
        // (The lie holds a while, longer with those who don't look closely; the deep ones are told to wait.)
        Kind::Fake => p.clock > late && p.clock < 1.15 + 0.9 * (1.0 - wits) && far < 9.0,
        _ if p.keeps == PULLS => p.clock < 1.2 + 0.6 * (1.0 - wits),
        _ => p.clock > late,
    }
}

/// Where the ball is about to cross the line, as somebody sees it.
fn heads_for(men: &[Man], p: &Play) -> f32 {
    let r = if p.keeps == KEEPS || design::of(p).is_some() { men.iter().find(|x| x.a.carries != 0) } else { men.iter().find(|x| x.a.slot == RUNNER) };
    let Some(r) = r else { return hole(p) };
    let left = (p.line + 0.5 - r.com.x).max(0.0);
    if r.vel.x > 1.2 { (r.com.z + r.vel.z / r.vel.x * left).clamp(-WIDE, WIDE).clamp(r.com.z - 6.0, r.com.z + 6.0) } else { r.com.z + r.vel.z.clamp(-3.0, 3.0) * 0.6 }
}

/// Which gap is somebody's (z).
fn gap(p: &Play, slot: u32) -> f32 {
    let (_, t, _) = sides(p);
    t * match slot {
        x if x == RUSHERS[0] => 1.75,
        x if x == RUSHERS[1] => -0.55,
        x if x == ENDS[0] => 3.0,
        x if x == ENDS[1] => -3.1,
        BACKER => 0.55,
        WILL => -1.75,
        _ => 4.8,
    }
}

/// With somebody of theirs in the way of him and the ball: his hands are full. He works across to the side it goes by,
/// and those who know how get off the block and are free.
fn fights(men: &[Man], i: usize, c: usize, rng: &mut Rng, dt: f32) -> Option<Order> {
    let m = &men[i];
    if m.a.mode != UP || m.a.juke >= 0.0 || m.a.wait > 0.0 {
        return None;
    }
    let d = level(men[c].com - m.com);
    let way = d.normalize_or_zero();
    let (e, k) = men.iter().enumerate().filter(|(_, x)| x.a.team == 0 && x.a.carries == 0 && x.a.mode == UP).map(|(k, x)| (level(x.com - m.com), k)).filter(|(e, _)| e.length() < 1.05 && e.normalize_or_zero().dot(way) > 0.1).min_by(|a, b| a.0.length().total_cmp(&b.0.length()))?;
    // (Right past him, he only has to reach out.)
    if d.length() < 0.62 || d.length() < e.length() {
        return None;
    }
    let skill = m.a.live[if m.a.job == Job::Rusher as u32 { RUSH } else { TACKLING }] / 99.0;
    let pace = top_speed(&m.a);
    let face = e.normalize_or(Vec3::NEG_X);
    let across = way - face * way.dot(face);
    let mut o = Order { go: (across * 1.5 + way * 0.5) * 0.55 * pace, face: e, low: 0.32, churn: true, block: Some(k), ..Default::default() };
    if d.length() < 3.2 && rng.f32() < dt * (0.25 + 2.2 * skill * skill) {
        o.cut = (across.normalize_or(way) + way * 0.4).normalize_or(way);
    }
    Some(o)
}

/// Whether the one at the end away from a run goes right after the runner this time, or stays where he is. (That is what
/// a passer reads.)
fn crashes(p: &Play) -> bool {
    Rng::stream(((p.seed as u64) << 16) ^ p.count as u64, "crash").f32() < 0.45
}

/// On the line, against a run: into its own gap, and off whoever blocks it to the side the ball goes by.
fn fits(men: &mut [Man], i: usize, c: usize, p: &Play, rng: &mut Rng, dt: f32) -> Order {
    let far = level(men[c].com - men[i].com).length();
    if far < 2.3 {
        return mind::chase(men, i, c, rng, dt);
    }
    let m = &men[i];
    let pace = top_speed(&m.a);
    // (Whoever comes from further out goes round the end he stands at.)
    let z = if RUSHERS.contains(&m.a.slot) || ENDS.contains(&m.a.slot) || matches!(m.a.slot, BACKER | WILL) { gap(p, m.a.slot) } else { m.com.z.clamp(-4.4, 4.4) };
    let ball = heads_for(men, p);
    let skill = m.a.live[RUSH] / 99.0;
    // Stays home until the ball is past it, then along the line after it.
    // (The ones at the ends see to it that nobody gets round them: they go with it only once it goes the other way.)
    let past = if ENDS.contains(&m.a.slot) { ball * z.signum() < -0.4 || z * sides(p).2 < 0.0 && crashes(p) } else { (ball - z).abs() > 1.3 };
    let seen = p.clock > 0.45 + 0.5 * (1.0 - reader(&m.a));
    let to = if past && seen { z + (ball - z).clamp(-2.2, 2.2) * (0.5 + 0.5 * skill) } else { z };
    let deep = if m.a.slot == ENDS[1] || m.a.slot == ENDS[0] { p.line - 0.7 } else { p.line - 0.4 };
    let d = Vec3::new(deep, 0.0, to) - level(m.com);
    let mut o = Order { go: d.normalize_or(Vec3::NEG_X) * (3.0 + 4.0 * d.length()).min(0.45 * pace), face: Vec3::NEG_X, low: 0.32, churn: true, ..Default::default() };
    let block = men.iter().enumerate().filter(|(_, x)| x.a.team == 0 && x.a.carries == 0 && x.a.mode != DOWN).map(|(k, x)| (level(x.com - m.com), k)).filter(|(e, _)| e.length() < 1.25).min_by(|a, b| a.0.length().total_cmp(&b.0.length()));
    if let Some((e, k)) = block {
        o.block = Some(k);
        o.face = e;
        // Off him, now and then, by those who know how.
        let side = (ball - m.com.z).signum();
        if past && seen && m.a.wait <= 0.0 && m.a.juke < 0.0 && rng.f32() < dt * (0.15 + 1.5 * skill * skill) {
            o.cut = Vec3::new(-0.35, 0.0, side).normalize();
        }
    }
    o
}

/// Behind the line, against a run: downhill to where the ball comes through, a little inside of it, round those who
/// come out to block.
fn fills(men: &mut [Man], i: usize, c: usize, p: &Play, rng: &mut Rng, dt: f32) -> Order {
    let (m, r) = (&men[i], &men[c]);
    let d = level(r.com - m.com);
    if d.length() < 2.6 || r.com.x > p.line - 0.4 {
        return mind::chase(men, i, c, rng, dt);
    }
    let pace = top_speed(&m.a);
    let ball = heads_for(men, p);
    let (deep, own) = match m.a.slot {
        BACKER | WILL => (0.9, gap(p, m.a.slot)),
        STRONG if m.a.duty != DEEP => (1.6, gap(p, STRONG)),
        s if s == COVERS[2] && heavy(p) => (1.2, -sides(p).1 * 3.9),
        // (The others only so far that nobody gets round them.)
        _ if m.a.duty == DEEP => (5.5, m.com.z),
        _ => (3.0, m.com.z),
    };
    // Its own gap first; the further the ball gets from that, the more it goes with the ball, and stays behind it.
    let over = ball - own;
    let to = if m.a.slot == BACKER || m.a.slot == WILL || m.a.slot == STRONG { own + over * (over.abs() / 2.4).min(1.0) - over.signum() * 0.35 * (over.abs() / 2.4).min(1.0) } else { m.com.z + (ball - m.com.z).clamp(-4.0, 4.0) * 0.7 };
    let mut go = Vec3::new(p.line + deep, 0.0, to) - level(m.com);
    let quick = m.a.live[AGILITY] / 99.0;
    let block = men.iter().enumerate().filter(|(_, x)| x.a.team == 0 && x.a.carries == 0 && x.a.mode == UP && x.is(m.a.foe) | true).map(|(k, x)| (level(x.com + x.vel * 0.1 - m.com), k)).filter(|(e, _)| e.length() < 1.9 && e.dot(go) > 0.0).min_by(|a, b| a.0.length().total_cmp(&b.0.length()));
    let mut o = Order { face: if d.length() < 9.0 { d } else { Vec3::ZERO }, ..Default::default() };
    if let Some((e, k)) = block {
        // Round him on the side of the ball.
        let side = (ball - m.com.z).signum();
        go = go.normalize_or(Vec3::NEG_X) * (1.0 + quick) + Vec3::new(0.0, 0.0, side) * (1.9 - e.length()) * (0.6 + 1.2 * quick);
        o.block = (e.length() < 1.15).then_some(k);
        o.low = 0.25;
    }
    o.go = (go * 3.0).clamp_length_max(pace * if m.a.slot == BACKER || m.a.slot == WILL { 0.85 } else { 0.75 });
    o.sprint = o.go.length() > 0.7 * pace;
    o
}

/// What somebody does of their own accord as long as it is about what only eleven do; `None`: the same as in seven.
pub fn think(men: &mut [Man], i: usize, pig: &Pig, p: &mut Play, rng: &mut Rng, dt: f32) -> Option<Order> {
    if pig.b.dead != 0 || matches!(pig.b.state, THROWN) || pig.b.state == LOOSE && p.lost != 0 {
        return None;
    }
    let (team, job, slot) = (men[i].a.team, men[i].a.job, men[i].a.slot);
    let c = men.iter().position(|m| m.a.carries != 0);
    if c.is_some_and(|c| men[c].a.team == 1) || c.is_none() && p.given == 0 {
        return None;
    }
    // (From one pair of hands into the other: whoever it is for.)
    let c = c.unwrap_or_else(|| men.iter().position(|m| m.a.slot == RUNNER).unwrap_or(0));
    if team == 0 && men[c].com.x < p.line + if c == i { 1.0 } else { 0.3 } && let Some(d) = design::of(p) {
        return design::think(men, i, c, p, d, rng);
    }
    if team == 1 && runs(p) && p.given != 0 && men[c].com.x < p.line + 6.0 && let Some(o) = fights(men, i, c, rng, dt) {
        return Some(o);
    }
    if men[c].com.x > p.line + if c == i { 1.0 } else { 0.3 } {
        if c == i && slot == RUNNER && men[c].a.carries == 0 && p.given != 0 {
            return Some(crate::mind::run(men, i, rng));
        }
        return None;
    }
    let by = match p.keeps {
        KEEPS => -sides(p).2 * 4.6,
        _ => hole(p),
    };
    let run = runs(p);
    if team == 0 {
        if men[i].a.carries != 0 {
            // (Who keeps it, and the runner.)
            return (slot != 0 || p.keeps == KEEPS).then(|| carry(men, i, p, rng, by));
        }
        return match slot {
            0 => (p.given != 0).then(|| Order { go: Vec3::new(-0.6, 0.0, -sides(p).2 * 2.2), ..Default::default() }),
            // (In his arms, if not quite his yet: he runs with it all the same.)
            RUNNER if p.given != 0 && p.lost == 0 => Some(carry(men, i, p, rng, by)),
            RUNNER if meets(p) || run => {
                if p.given == 0 { Some(track(men, i, p)) } else { Some(Order { go: (Vec3::new(p.line, 0.0, by) - level(men[i].com)).normalize_or(Vec3::X) * 4.0, takes: Some(0), ..Default::default() }) }
            }
            _ if job == Job::Blocker as u32 => Some(if run { digs(men, i, p, by) } else { protects(men, i, p) }),
            TIGHT if run => Some(digs(men, i, p, by)),
            _ if run && leads(p, slot) => Some(digs(men, i, p, by)),
            _ if run && called(p).kind != Kind::Rpo && eligible(slot) => Some(stalks(men, i, p, by)),
            // (Five come and only four are there: he stays.)
            RUNNER if called(p).kind == Kind::Pass || p.keeps == PULLS => stays_in(men, i, p),
            _ => None,
        };
    }
    let sees = believes(&men[i], p);
    if job == Job::Rusher as u32 {
        // (Those in front of him know when the ball goes, he sees it go.)
        if p.clock < 0.10 + 0.14 * (1.0 - reader(&men[i].a)) {
            return Some(Order { face: Vec3::NEG_X, low: 0.32, ..Default::default() });
        }
        // (At first everybody on the line does the same: into the gap.)
        return (sees || p.clock < 0.32).then(|| fits(men, i, c, p, rng, dt));
    }
    if !sees {
        return None;
    }
    // Whoever has a man in a play that may be thrown stays with him, if he goes somewhere.
    let m = &men[i];
    if m.a.duty == MAN && !matches!(slot, BACKER | WILL) && let Some(r) = men.iter().find(|x| x.is(m.a.mark)) {
        let blocks = level(r.vel).length() < 2.5 || p.clock > 1.0 && p.given != 0;
        if !blocks {
            return None;
        }
    }
    if m.a.duty == DEEP && p.given == 0 && p.keeps != KEEPS {
        return None;
    }
    Some(fills(men, i, c, p, rng, dt))
}

/// The runner on a pass: takes whoever gets by the others, before he goes anywhere.
pub(crate) fn stays_in(men: &[Man], i: usize, p: &Play) -> Option<Order> {
    let q = men.iter().find(|x| x.a.carries != 0)?;
    let free = (0..men.len()).filter(|k| {
        let x = &men[*k];
        x.a.team == 1 && x.a.job == Job::Rusher as u32 && x.a.mode == UP && !men.iter().any(|b| b.a.team == 0 && b.a.job == Job::Blocker as u32 && b.is(id(b.e)) && b.a.mark == id(x.e)) && level(x.com - q.com).length() < 9.0
    }).min_by(|a, b| level(men[*a].com - q.com).length().total_cmp(&level(men[*b].com - q.com).length()))?;
    (men[i].com.x < p.line + 0.5 && p.clock < 3.5).then(|| seven::wall(men, i, free, level(q.com), 0.72))
}

/// The arms of whoever is about to get the ball: one over it and one under it, or open for it while it isn't there yet.
pub fn arms(m: &Man, ball: Vec3, v: Vec3, own: f32) -> [crate::catch::Goes; 2] {
    let r = m.b[crate::body::CHEST].r;
    let ahead = Vec3::new(m.a.ahead[0], 0.0, m.a.ahead[1]);
    let right = Vec3::new(-ahead.z, 0.0, ahead.x);
    let near = (m.chest() - Vec3::Y * 0.20).distance(ball) < 0.60;
    let c = if near { ball + (v - m.vel) * 0.07 } else { m.chest() + r * Vec3::new(own + 0.16, -0.24, 0.0) };
    let open = if near { 0.095 } else { 0.19 };
    [0, 1].map(|k| {
        // (The arm on the ball's side is the upper one.)
        let up = (level(ball - m.com).dot(right) >= 0.0) == (k == 0);
        let z = crate::body::sign(k);
        let side = if up { Vec3::Y } else { Vec3::NEG_Y };
        Goes { at: c + side * open, palm: -side, along: (ahead * 0.35 - right * z * 0.95).normalize_or(ahead) }
    })
}
use crate::catch::Goes;

/// Is anybody still on the way to their place?
pub fn unready(men: &[Man], p: &Play) -> bool {
    // (Whoever goes in motion has left his place on purpose.)
    let goes = |m: &Man| p.moved != 0 && m.a.team == 0 && design::motion(p, m.a.slot).is_some();
    p.eleven != 0 && p.phase == SET && p.kick == 0 && men.iter().any(|m| off(m) > 0.55 && m.a.mode == UP && !goes(m))
}

/// The same from outside.
pub fn unready_now(app: &russet_core::App) -> bool {
    let Some(p) = app.world.query_ref::<&Play>().next().copied() else { return false };
    let hips: Vec<(crate::Id, Vec3)> = app.world.query_ref::<(&russet_core::doll::Limb, &russet_core::components::Transform)>().filter(|x| x.0.limb == crate::body::PELVIS as u32).map(|x| (x.0.of, x.1.pos)).collect();
    p.phase == SET && app.world.query_ref::<(russet_ecs::Entity, &crate::Athlete)>().any(|(e, a)| {
        let at = hips.iter().find(|h| h.0 == id(e)).map_or(Vec3::ZERO, |h| h.1);
        a.mode == UP && (Vec3::new(a.post[0], 0.0, a.post[1]) - level(at)).length() > 0.55
    })
}

/// Where whoever throws may look, a moment from now.
pub fn soon(m: &Man) -> Vec3 {
    ahead_of(m, 0.5)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn eleven_a_side_and_seven_on_the_line() {
        for call in 0..crate::books::given() {
            for flip in 0..2 {
                for cover in 0..cover::CALLS.len() as u32 {
                    let p = Play { eleven: 1, call, flip, cover, line: -10.0, first: 0.0, down: 1, ..Default::default() };
                    let all = line_up(&p);
                    let what = crate::books::play(call).name;
                    for team in 0..2 {
                        assert_eq!(all.iter().filter(|l| l.team == team).count(), 11, "{what}");
                        let mut who: Vec<usize> = all.iter().filter(|l| l.team == team).map(|l| l.which).collect();
                        who.sort();
                        // (A fullback for the third receiver, and a third linebacker for the third corner.)
                        let first = if team == 0 { 0 } else { HOLDS };
                        let mut asks: Vec<usize> = (first..first + 11).collect();
                        if heavy(&p) {
                            asks.remove(4);
                            asks.push(if team == 0 { LEADS } else { SAM });
                        }
                        assert_eq!(who, asks, "{what}: nobody twice, and nobody on both sides");
                    }
                    // Whoever is there to cover has somebody or some place, nobody has two on them, and nobody is left alone
                    // but for whoever they come for with everybody.
                    for l in all.iter().filter(|l| l.team == 1 && l.job != Job::Rusher) {
                        assert!(l.duty != MAN || l.marks.is_some(), "{what} {cover}: {} has nothing to do", l.slot);
                    }
                    let had: Vec<u32> = all.iter().filter(|l| l.team == 1 && l.duty == MAN).filter_map(|l| l.marks).collect();
                    assert!((1..had.len()).all(|k| !had[..k].contains(&had[k])), "{what} {cover}: two on one: {had:?}");
                    let (rush, deep) = (all.iter().filter(|l| l.job == Job::Rusher).count(), all.iter().filter(|l| l.duty == DEEP).count());
                    assert!((3..=7).contains(&rush) && deep <= 4, "{what} {cover}: {rush} come");
                    let mut slots: Vec<u32> = all.iter().map(|l| l.slot).collect();
                    slots.sort();
                    assert_eq!(slots, (0..22).collect::<Vec<_>>());
                    // Nobody stands in anybody, everybody on their own side.
                    for (n, a) in all.iter().enumerate() {
                        assert!(a.team == 0 && a.at.x < p.line - 0.3 || a.team == 1 && a.at.x > p.line + 0.3, "{what}: {} off side", a.slot);
                        assert!(a.at.z.abs() < WIDE - 0.5);
                        for b in &all[n + 1..] {
                            assert!(a.at.distance(b.at) > 0.85, "{what} {flip} {cover}: {} on {}", a.slot, b.slot);
                        }
                    }
                }
            }
        }
    }
}
