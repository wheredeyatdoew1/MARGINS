//! Somebody of a club's staff at their desk: how they stand before it when their page is open, and the day they are taken
//! on, as somebody with a camera sees it: over the edge of the desk while they sign, and then what they have to say.
//! Whoever comes next is made while this one is still talking.

use crate::acting::{self, Beat, CALM, FIRM, GRIN, SMIRK};
use crate::draft::{self, Player, Said, reads, seen, turned};
use crate::kit::{Out, rect, see};
use crate::stand::{self, Slot, key, lamp, spot};
use glam::{Quat, Vec3};
use margins::actor::{self, Act, Actor, EASY, GRIPS, OPEN, ROUND};
use margins::clay::{Rgb, mix};
use margins::crew::{self, Look, Stance, Suit};
use margins::faces::{self, Face};
use margins::league::staff::{ROLES, Role};
use margins::league::{League, coaches};
use margins::offices::{self, DESK, LINE, SEAT, SHEET, STROKES, TOP, Things, stroke};
use margins::sets::Set;
use russet_render::inset::{Inset, Lamp, Model, Piece, Real};
use russet_render::{Renderer, View};
use std::sync::Arc;

const fn v(x: f32, y: f32, z: f32) -> Vec3 {
    Vec3::new(x, y, z)
}

/// Whoever it is about, as far as a picture needs to know.
#[derive(Clone, PartialEq)]
pub struct Sitter {
    pub club: u8,
    pub role: usize,
    pub name: String,
    pub what: String,
    look: Look,
    suit: Suit,
    temper: u32,
    nature: usize,
    /// Which office ([`offices::office`]), and whose things lie in it.
    kind: usize,
    seed: u64,
    pose: usize,
    color: Rgb,
    lines: Vec<String>,
}

impl Sitter {
    pub fn of(l: &League, club: u8, role: usize) -> Sitter {
        let (c, kit) = (&l.club(club).staff[role], l.kit(Some(club)));
        let p = kit.paint;
        Sitter {
            club, role, name: c.name(), what: format!("{}, {}", ROLES[role].name(), l.nick(club)), look: c.looks(), suit: suit(&p), temper: c.temper(), nature: c.nature as usize % 8,
            kind: c.sits_in(), seed: c.number(), pose: c.stands_like(), color: p.base, lines: coaches::speech(l, club, role),
        }
    }
    fn same(&self, o: &Sitter) -> bool {
        (self.club, self.role, self.seed) == (o.club, o.role, o.seed)
    }
}
/// What the staff of a club wear: its colours, darker than on the field.
pub fn suit(p: &margins::forge::Paint) -> Suit {
    Suit([mix(p.base, p.dark, 0.45), p.second, p.third])
}

#[derive(Clone, Copy, PartialEq, Debug)]
enum Shot {
    /// Over the desk, while they write.
    Signs,
    /// One of the things they say.
    Says(usize),
    /// Before the desk, for as long as anybody looks.
    Stands,
}
use Shot::*;

/// What is being changed about them, and so how near one is.
#[derive(Clone, Copy, PartialEq, Debug, Default)]
pub enum Edit {
    /// Nothing: as they stand at their desk.
    #[default]
    Desk,
    /// All of them, a step before it.
    Whole,
    /// Their face, with that for this feeling (8: none).
    Head(usize),
}

/// With which faces they are made: those everybody has who moves, the last one worn out.
const TIRED: usize = 8;
fn faces_of(look: &Look, temper: u32, mood: Option<usize>) -> [Face; 9] {
    let mut all = acting::mine(look);
    all[TIRED] = faces::named("bored");
    if let Some(m) = mood {
        all[0] = faces::theirs(&look.faces, temper)[m % 8];
    }
    all
}

// ---- How they stand ----
/// What they have in their hands.
#[derive(Clone, Copy, PartialEq)]
enum Has {
    Nothing,
    Mug,
    Board,
}
fn of(p: &crew::Pose) -> Act {
    let grip = |g: &crew::Grip| GRIPS.iter().position(|x| x == g).map_or(EASY, |k| k as u8);
    Act {
        hip: p.hip, pelvis: Vec3::from(p.pelvis), chest: Vec3::from(p.chest), head: Vec3::from(p.head), feet: p.feet.map(|f| (f.0, f.1, 0.0)), knees: p.knees,
        hands: p.hands.each_ref().map(|h| [h.0, h.1, h.2, h.3]), grip: p.hands.each_ref().map(|h| grip(&h.4)),
    }
}
/// The hands of a pose that somebody holds who stands lower by so much.
fn lower(h: [[Vec3; 4]; 2], by: f32) -> [[Vec3; 4]; 2] {
    h.map(|h| [h[0] - Vec3::Y * by, h[1], h[2], h[3]])
}

/// [`margins::league::staff::POSES`], one after the other: how, how far before the middle of the desk, how far they are
/// turned, with which face, and what they hold.
fn stance(k: usize, clock: f32) -> (Act, f32, f32, usize, Has) {
    let edge = DESK[0];
    // Leaning on it: the legs out before them, the back straight.
    let lean = Act {
        hip: v(0.0, 0.705, 0.0), pelvis: v(0.0, 0.0, 10.0), chest: v(0.0, 0.0, -3.0), feet: [(v(0.235, 0.085, 0.105), 16.0, 0.0), (v(0.285, 0.085, -0.080), 10.0, 0.0)], knees: [0.2; 2],
        ..acting::STAND
    };
    let stands = |n: usize| of(&crew::pose(Stance::Stands(n)));
    // (A hand laid on the desk beside them, its fingers over the edge.)
    let on_desk = |s: f32| [v(-0.125, TOP + 0.050, s * 0.265), v(-0.8, 0.3, s * 0.8), v(0.15, -0.10, s), v(0.0, 1.0, s * 0.10)];
    let before = edge + 0.070;
    match k {
        0 => (Act { hands: lower(stands(5).hands, 0.080).map(|h| [h[0] - Vec3::X * 0.052, h[1], h[2], h[3]]), grip: [ROUND, EASY], head: v(-3.0, -4.0, 3.0), ..lean }, before, 0.0, FIRM, Has::Nothing),
        1 => {
            // (One foot on the ground, the other one swings.)
            let s = 0.030 * (clock * 1.7).sin();
            let a = Act {
                hip: v(0.0, TOP + 0.090, 0.0), pelvis: v(0.0, 10.0, 4.0), chest: v(0.0, 6.0, -6.0), head: v(0.0, -6.0, 0.0), feet: [(v(0.315 + s, 0.310 + 0.3 * s.abs(), 0.130), 14.0, 24.0), (v(0.330, 0.085, -0.090), 10.0, 0.0)],
                knees: [0.35, 0.1], hands: [[v(0.215, 0.800, 0.120), v(-0.5, -0.1, 1.0), v(0.80, -0.35, -0.40), v(0.45, 0.85, 0.15)], [v(-0.040, TOP + 0.055, -0.285), v(-0.6, 0.2, -1.0), v(0.35, -0.12, -0.9), v(0.0, 1.0, -0.1)]], grip: [EASY, OPEN], ..acting::STAND
            };
            (a, edge - 0.075, -0.10, SMIRK, Has::Nothing)
        }
        2 => (Act { hands: [on_desk(1.0), on_desk(-1.0)], grip: [OPEN; 2], pelvis: v(0.0, 0.0, 14.0), chest: v(0.0, 0.0, 4.0), head: v(3.0, 4.0, -2.0), ..lean }, before, 0.0, CALM, Has::Nothing),
        3 => {
            // (Everything a little lower than it should be; now and then a breath that shows.)
            let sigh = ((clock * 0.55).sin() - 0.6).max(0.0) * 9.0;
            let a = Act {
                chest: v(3.0, 0.0, -24.0 + sigh), head: v(5.0, 5.0, -26.0 + sigh * 0.5), hands: [[v(0.215, 1.040, 0.060), v(0.0, -1.0, 0.7), v(-0.10, 0.80, -0.40), v(0.85, 0.35, 0.40)], on_desk(-1.0)], grip: [EASY, OPEN], ..lean
            };
            (a, before, 0.06, TIRED, Has::Nothing)
        }
        4 => (stands(1), edge + 0.30, 0.0, FIRM, Has::Nothing),
        5 => (stands(11), edge + 0.26, 0.10, CALM, Has::Nothing),
        6 => (stands(9), edge + 0.26, -0.08, CALM, Has::Nothing),
        7 => {
            // (A mouthful now and then.)
            let up = ((clock * 0.42).sin() * 3.0 - 2.0).clamp(0.0, 1.0);
            let up = up * up * (3.0 - 2.0 * up);
            let at = v(0.235, 0.905, 0.055).lerp(v(0.185, 1.135, 0.030), up);
            let mug = [at, v(0.0, -1.0, 0.75), v(0.60, 0.05, -0.85), v(0.75, 0.10, 0.62)];
            (Act { hands: [mug, on_desk(-1.0)], grip: [ROUND, OPEN], head: v(0.0, 0.0, -3.0 + 8.0 * up), ..lean }, before, 0.0, CALM, Has::Mug)
        }
        8 => {
            let a = acting::holding(&acting::STAND, v(0.270, 0.935, 0.0), 0.100);
            (Act { head: v(2.0, 5.0 * (clock * 0.6).sin(), -20.0), chest: v(0.0, 0.0, -5.0), ..a }, edge + 0.24, 0.12, CALM, Has::Board)
        }
        9 => (stands(3), edge + 0.32, 0.0, SMIRK, Has::Nothing),
        10 => (stands(14), edge + 0.28, 0.0, GRIN, Has::Nothing),
        _ => {
            let rub = 0.012 * (clock * 3.1).sin();
            let neck = [v(-0.060, 1.130 + rub, 0.085), v(0.25, 0.55, 1.0), v(-0.55, 0.30, -0.80), v(-0.80, 0.55, 0.30)];
            (Act { hands: [neck, stands(11).hands[1]], grip: [EASY; 2], head: v(9.0, -8.0, -8.0), chest: v(4.0, 0.0, -5.0), ..acting::STAND }, edge + 0.25, 0.10, TIRED, Has::Nothing)
        }
    }
}
/// Whether that is done with the desk's help.
fn leans(k: usize) -> bool {
    matches!(k, 0..=3 | 7)
}

/// Sitting there and writing: so far through it.
fn writes(u: f32, clock: f32) -> (Act, Vec3) {
    let tip = SHEET + LINE + stroke(u).0 - SEAT;
    let pen = v(-0.42, 0.82, 0.40).normalize();
    let hold = tip + pen * 0.052;
    let way = v(0.62, -0.30, -0.70).normalize();
    let wrist = hold - way * 0.108 + v(-0.006, 0.030, 0.0);
    let right = [wrist, v(-0.5, -0.1, 1.0), way, v(0.10, 0.92, 0.42)];
    let left = [v(0.270, TOP + 0.040, -0.115), v(-0.5, 0.0, -1.0), v(0.80, -0.08, 0.60), v(0.0, 1.0, 0.0)];
    let look = Act {
        chest: v(0.0, 0.0, -15.0), head: v(2.0 * (clock * 0.8).sin(), -3.0, -26.0 + 2.0 * (clock * 1.1).sin()), hands: [right, left], grip: [ROUND, OPEN], ..acting::SIT
    };
    (look, SEAT + tip)
}

// ---- The two of them there are at a time ----
#[derive(Default)]
struct Chair {
    who: Option<Arc<Sitter>>,
    room: Slot<Set>,
    sign: Slot<()>,
    person: Slot<Player>,
}
impl Chair {
    fn asks(&mut self, edit: Edit) {
        let Some(w) = self.who.clone() else { return };
        let (kind, seed) = (w.kind, w.seed);
        self.room.ask(key((kind, seed)), move || { let (s, m) = offices::office(kind, seed); (m, s) });
        let (club, c) = (w.club as usize, w.color);
        self.sign.ask(key((club, c, margins::brand::turn())), move || (offices::plate(club, c), ()));
        let mood = if let Edit::Head(m) = edit { Some(m).filter(|m| *m < 8) } else { None };
        let (mut look, suit, temper) = (w.look, w.suit, w.temper);
        if mood.is_some() {
            // (Nothing before their eyes while they are looked at.)
            look.wear = 0;
        }
        self.person.ask(key((look, suit, temper, mood)), move || {
            let (a, (m, man)) = rayon::join(|| Actor::new(&look, &suit), || stand::head(&look, &suit, club, &faces_of(&look, temper, mood), 320));
            (m, Player { man, actor: a })
        });
    }
    fn there(&self) -> bool {
        self.who.is_some() && self.room.there() && self.sign.there() && self.person.there()
    }
    fn take(&mut self, r: &mut Renderer, all: bool) {
        self.room.take(r, all);
        self.sign.take(r, all);
        self.person.take(r, all);
    }
}

#[derive(Default)]
pub struct Desk {
    chairs: [Chair; 2],
    n: usize,
    things: Slot<Things>,
    shots: Vec<(Shot, f32)>,
    at: usize,
    t: f32,
    clock: f32,
    bodies: Option<u32>,
    made: Model,
    pieces: Vec<Piece>,
    view: Option<View>,
    said: Option<Said>,
    ready: bool,
    waits: f32,
    pub over: bool,
    pub edit: Edit,
    /// How near one is to all of them and to their face (0 to 1), and how far they, or one's own place, are turned.
    near: [f32; 2],
    turn: f32,
    goal: f32,
    pub drags: Option<f32>,
    /// Since when the card before their page has been there (s), and how much of it there is.
    pub loads: Option<f32>,
    pub done: f32,
}

impl Desk {
    // ---- Their page ----
    /// This one's page is open.
    pub fn about(&mut self, w: Sitter) {
        let new = self.shots.first().is_none_or(|s| s.0 != Stands) || !self.who().is_some_and(|x| x.same(&w));
        if new {
            (self.shots, self.at, self.t, self.over, self.ready, self.said) = (vec![(Stands, f32::MAX)], 0, 0.0, false, false, None);
            (self.turn, self.goal, self.near, self.edit) = (0.0, 0.0, [0.0; 2], Edit::Desk);
            (self.loads, self.done) = (Some(0.0), 0.0);
        }
        let c = &mut self.chairs[self.n];
        if c.who.as_deref() != Some(&w) {
            c.who = Some(Arc::new(w));
        }
    }
    pub fn turns(&mut self, by: f32) {
        self.goal += by;
    }
    pub fn dragged(&mut self, x: f32) {
        if let Some(was) = self.drags {
            self.turns((x - was) * 0.008);
            self.drags = Some(x);
        }
    }
    pub fn faces_front(&mut self) {
        self.goal = (self.goal / std::f32::consts::TAU).round() * std::f32::consts::TAU;
    }
    /// How much of the card is still there (1: all of it).
    pub fn card(&self) -> f32 {
        use crate::office::bay::{GOES, LEAST};
        self.loads.map_or(0.0, |t| 1.0 - ((t - LEAST) / GOES).clamp(0.0, 1.0))
    }

    // ---- The day they are taken on ----
    /// This one is next; `now`: at once, else as soon as nobody is there any longer.
    pub fn shows(&mut self, w: Sitter, short: bool, now: bool) {
        let k = if now { self.n } else { 1 - self.n };
        if now && self.chairs[1 - self.n].who.as_ref().is_some_and(|x| x.same(&w)) {
            // (Somebody saw them coming.)
            self.n = 1 - self.n;
        } else if !self.chairs[k].who.as_ref().is_some_and(|x| x.same(&w)) {
            self.chairs[k].who = Some(Arc::new(w.clone()));
        }
        if now {
            let lines = &w.lines[..if short { 1 } else { w.lines.len() }];
            self.shots = std::iter::once((Signs, if short { 3.0 } else { 4.4 })).chain(lines.iter().enumerate().map(|(k, t)| (Says(k), reads(t) + if short { 0.2 } else { 0.7 }))).collect();
            (self.at, self.t, self.over, self.ready, self.waits, self.edit, self.near, self.loads) = (0, 0.0, false, false, 0.0, Edit::Desk, [0.0; 2], None);
        }
    }
    /// This one has this to say, in an interview; once they are there they begin, and nothing else of them is shown.
    pub fn speaks(&mut self, w: Sitter, text: String) {
        let w = Sitter { lines: vec![text], ..w };
        if self.chairs[self.n].who.as_deref() == Some(&w) {
            return;
        }
        self.chairs[self.n].who = Some(Arc::new(w));
        (self.shots, self.at, self.t) = (vec![(Says(0), f32::MAX)], 0, 0.0);
        (self.over, self.ready, self.waits, self.edit, self.near, self.loads) = (false, false, 0.0, Edit::Desk, [0.0; 2], None);
    }
    pub fn who(&self) -> Option<&Sitter> {
        self.chairs[self.n].who.as_deref()
    }
    pub fn started(&self) -> bool {
        self.ready
    }
    pub fn forgets(&mut self) {
        self.chairs.iter_mut().for_each(|c| c.who = None);
        (self.ready, self.said, self.over, self.loads, self.edit) = (false, None, false, None, Edit::Desk);
        self.shots.clear();
    }
    /// Straight to a moment of a shot (for pictures).
    pub fn jump(&mut self, at: usize, u: f32) {
        self.at = at.min(self.shots.len().max(1) - 1);
        self.t = u * self.shots[self.at].1;
        self.clock = 3.0 + self.t + 7.0 * at as f32;
    }
    pub fn cut(&mut self) {
        if self.ready {
            self.on_with();
        }
    }
    fn on_with(&mut self) {
        (self.at, self.t) = (self.at + 1, 0.0);
        if self.at >= self.shots.len() {
            (self.at, self.over) = (self.shots.len().saturating_sub(1), true);
        }
    }

    pub fn step(&mut self, dt: f32) {
        self.clock += dt;
        let ease = |a: &mut f32, to: f32, k: f32| *a += (to - *a) * (1.0 - (-k * dt).exp());
        ease(&mut self.near[0], (self.edit != Edit::Desk) as u32 as f32, 6.0);
        ease(&mut self.near[1], matches!(self.edit, Edit::Head(_)) as u32 as f32, 6.0);
        // (At the desk it is one's own place that moves, and there are walls.)
        if self.edit == Edit::Desk {
            self.goal = self.goal.clamp(-0.95, 0.75);
        }
        ease(&mut self.turn, self.goal, 9.0);
        if self.ready || self.waits > 12.0 {
            self.t += dt;
            if self.shots.get(self.at).is_some_and(|s| self.t > s.1) && !self.over {
                self.on_with();
            }
        } else {
            self.waits += dt;
        }
        if let Some(t) = &mut self.loads {
            use crate::office::bay::{GOES, LEAST};
            let c = &self.chairs[self.n];
            let to = 0.08 + 0.92 / 3.0 * [c.room.there(), c.sign.there(), c.person.there()].iter().filter(|x| **x).count() as f32;
            self.done += (to - self.done) * (1.0 - (-16.0 * dt).exp());
            let all = to > 0.99 && self.ready;
            *t = if all { *t + dt } else { (*t + dt).min(LEAST) };
            if all && *t > LEAST + GOES {
                self.loads = None;
            }
        }
    }

    /// Has everything made, and the body bent for this picture (`all`: waits for whatever is missing).
    pub fn take(&mut self, r: &mut Renderer, all: bool, wide: f32) {
        if self.who().is_none() {
            return;
        }
        loop {
            self.things.ask(1, offices::things);
            self.things.take(r, all);
            self.chairs[self.n].asks(self.edit);
            if self.chairs[self.n].there() {
                self.chairs[1 - self.n].asks(Edit::Desk);
            }
            self.chairs.iter_mut().for_each(|c| c.take(r, all));
            let c = &self.chairs[self.n];
            let there = self.things.there() && c.there();
            // (Somebody who is only changed stays until the new one is there.)
            self.ready |= there;
            if there || !all {
                break;
            }
        }
        if self.ready {
            self.scene(r, wide);
        }
    }

    fn scene(&mut self, r: &mut Renderer, wide: f32) {
        let (t, clock) = (self.t, self.clock);
        let Some(&(shot, long)) = self.shots.get(self.at) else { return };
        let (mut m, mut bodies) = (std::mem::take(&mut self.made), self.bodies);
        let c = &self.chairs[self.n];
        let Some(w) = c.who.clone() else { return };
        let u = (t / long).clamp(0.0, 1.0);
        let soft = |x: f32| { let x = x.clamp(0.0, 1.0); x * x * (3.0 - 2.0 * x) };
        let mut pieces = Vec::new();
        if let Some((model, s)) = c.room.get() {
            pieces.extend(s.pieces(model, mix(w.color, [255; 3], 0.10)));
        }
        if let Some((model, _)) = c.sign.get() {
            pieces.push(Piece { model, part: [0, 6], at: offices::sign(w.kind), ..Default::default() });
        }
        let prop = |part: fn(&Things) -> [u32; 2], at: Vec3, turn: Quat| self.things.get().map(|(model, p)| Piece { model, part: part(p), at, turn, ..Default::default() });
        let mut said = None;
        let (beat, eye, at, fov): (Beat, Vec3, Vec3, f32) = match shot {
            Signs => {
                // (They look up at the end.)
                let much = ((t - 0.35) / (long - 1.05)).clamp(0.0, 1.0);
                let (act, tip) = writes(much, clock);
                let up = soft((t - long + 0.75) / 0.6);
                let act = Act { head: act.head.lerp(v(0.0, 4.0, 0.0), up), ..act };
                pieces.extend(prop(|p| p.sheet, SHEET, Quat::IDENTITY));
                pieces.extend(prop(|p| p.pen, tip + v(0.0, 0.0008 + 0.02 * up, 0.0), Quat::from_rotation_arc(Vec3::Y, v(-0.42, 0.82, 0.40).normalize())));
                if let Some((model, p)) = self.things.get() {
                    let n = (much * STROKES as f32) as u32 * 6;
                    if n > 0 {
                        pieces.push(Piece { model, part: [p.ink[0], n.min(p.ink[1])], at: SHEET + LINE, ..Default::default() });
                    }
                }
                // Up from behind the desk, and over it.
                let k = soft(u * 1.02);
                let eye = v(0.98, 0.56, -0.34).lerp(v(0.46, 0.985, -0.20), k);
                let at = v(-0.12, 0.70, 0.02).lerp(v(-0.34, 0.80, 0.04), k);
                (Beat { t, act: acting::alive(&act, clock * 0.6), at: SEAT, yaw: 0.0, face: if up > 0.5 { CALM } else { FIRM } }, eye, at, 44.0 - 4.0 * k)
            }
            Says(k) => {
                said = w.lines.get(k).cloned();
                let last = k + 1 == w.lines.len();
                let face = match w.nature { 0 | 5 => [FIRM, SMIRK][last as usize], 3 => GRIN, 6 => [CALM, GRIN][last as usize], 2 => CALM, _ => [CALM, GRIN][last as usize] };
                pieces.extend(prop(|p| p.sheet, SHEET + v(0.12, 0.0, -0.10), turned(0.25)));
                if let Some((model, p)) = self.things.get() {
                    let q = turned(0.25);
                    pieces.push(Piece { model, part: p.ink, at: SHEET + v(0.12, 0.0, -0.10) + q * LINE, turn: q, ..Default::default() });
                }
                pieces.extend(prop(|p| p.pen, SHEET + v(0.15, 0.007, 0.13), Quat::from_rotation_arc(Vec3::Y, v(0.5, 0.0, 0.86).normalize())));
                if matches!(w.nature, 3 | 5 | 1) && k > 0 || w.pose == 10 {
                    // (Some don't stay seated for long.)
                    let (act, x, yaw, _, has) = stance(w.pose, clock);
                    let act = if has == Has::Nothing && !leans(w.pose) { acting::talking(&act, clock, 0.7) } else { talks(&act, clock) };
                    self.holds(&mut pieces, &act, has, x, yaw);
                    let b = Beat { t, act: acting::alive(&act, clock), at: v(x, 0.0, 0.0), yaw, face };
                    (b, v(2.15 - 0.16 * u, 1.22, -0.95), v(0.40, 1.08, 0.18), 34.0)
                } else {
                    let reach = c.person.get().map_or(0.17, |(_, p)| p.actor.reach());
                    let up = actor::UPRIGHT.hip.y - acting::SIT.hip.y;
                    let mut act = acting::seated(&acting::speaking(clock, TOP + up, reach));
                    // (A hand that comes up stays out of their face.)
                    let much = (act.hands[0][0].y - act.hands[1][0].y).max(0.0);
                    act.hands[0][0] += v(0.10 * much, -0.42 * much, 0.42 * much);
                    let b = Beat { t, act: acting::alive(&act, clock * 0.0 + 0.001), at: SEAT, yaw: 0.0, face };
                    if k % 2 == 0 { (b, v(0.86 - 0.12 * u, 1.06, 1.02), v(-0.46, 0.93, -0.10), 34.0) } else { (b, v(1.02 - 0.10 * u, 0.98, -0.82), v(-0.44, 0.95, 0.16), 32.0) }
                }
            }
            Stands => {
                let (act, x, yaw, face, has) = stance(w.pose, clock);
                // (Whoever stands free of it has turned towards whoever comes in.)
                let yaw = if leans(w.pose) { yaw } else { yaw - 0.42 };
                let near = [soft(self.near[0]), soft(self.near[1])];
                let own = act;
                // (While they are changed they stand a step before the desk, by themselves.)
                let act = if self.edit == Edit::Desk { own } else if leans(w.pose) || has != Has::Nothing { acting::STAND } else { own };
                if self.edit == Edit::Desk {
                    self.holds(&mut pieces, &act, has, x, yaw);
                }
                // (They have noticed that somebody is there.)
                let act = if self.edit == Edit::Desk && w.pose != 8 { Act { head: act.head - Vec3::Y * if leans(w.pose) { if w.pose == 3 { 12.0 } else { 30.0 } } else { 14.0 }, ..act } } else { act };
                let out = 0.92;
                let b = Beat { t, act: acting::alive(&act, clock), at: v(if self.edit == Edit::Desk { x } else { out }, 0.0, 0.0), yaw: if self.edit == Edit::Desk { yaw } else { self.turn + 0.16 }, face: if self.edit == Edit::Desk { face } else { CALM } };
                // From the corner of the room, down at them.
                let a = 0.72 - if self.edit == Edit::Desk { self.turn } else { 0.0 };
                let far = 2.75f32;
                let mid = v(x + 0.02, 0.86, 0.0);
                let e0 = mid + v(far * a.cos(), 1.16, far * a.sin());
                let (e1, t1) = (v(out + 3.1, 1.02, 0.50), v(out, 0.84, 0.0));
                let (e2, t2) = (v(out + 1.45, 1.36, 0.16), v(out + 0.02, 1.31, 0.0));
                let (e, at) = (e0.lerp(e1, near[0]).lerp(e2, near[1]), mid.lerp(t1, near[0]).lerp(t2, near[1]));
                let fov = 34.0 + (33.0 - 34.0) * near[0] + (28.0 - 33.0) * near[1];
                // (The panels are on the left: they stand right of the middle.)
                let f = (at - e).normalize();
                let side = f.cross(Vec3::Y).normalize() * (at - e).length() * (fov * 0.5f32).to_radians().tan() * wide * 0.44;
                (b, e - side, at - side, fov)
            }
        };
        let mut acts = Vec::new();
        if let Some((own, p)) = c.person.get() {
            acts.push((p, own, beat));
        }
        let (own, heads, there) = draft::bodies_of(r, &mut m, &mut bodies, &acts, clock);
        pieces.extend(own);
        let sway = v(0.0, 0.004 * (clock * 0.7).sin(), 0.006 * (clock * 0.43).cos());
        let view = View { eye: eye + sway, target: at, fov_y_deg: fov, near: 0.04, far: 40.0 };
        let said = said.zip(heads.first()).map(|(text, h)| {
            let (head, size) = seen(&view, *h, wide);
            Said { name: w.name.clone(), what: w.what.clone(), text, color: w.color, since: t, head, size }
        });
        (self.made, self.bodies) = (m, bodies);
        if there {
            (self.pieces, self.view, self.said) = (pieces, Some(view), said);
        }
    }

    /// What is in their hands.
    fn holds(&self, pieces: &mut Vec<Piece>, act: &Act, has: Has, x: f32, yaw: f32) {
        let Some((model, p)) = self.things.get() else { return };
        let q = turned(yaw);
        let at = |p: Vec3| v(x, 0.0, 0.0) + q * p;
        match has {
            Has::Nothing => {}
            Has::Mug => {
                let h = act.hands[0];
                pieces.push(Piece { model, part: p.mug, at: at(h[0] + h[2].normalize() * 0.082 - h[3].normalize() * 0.036), turn: q, ..Default::default() });
            }
            Has::Board => pieces.push(Piece { model, part: p.board, at: at(v(0.285, 0.945, 0.0)), turn: q * Quat::from_rotation_z(-0.52), ..Default::default() }),
        }
    }

    pub fn picture(&self, size: (f32, f32)) -> Option<Inset> {
        let view = self.view.filter(|_| self.ready)?;
        let w = self.who()?;
        let l = offices::light(w.kind);
        let mut i = stand::lit([size.0, size.1], view, l.back, self.pieces.clone());
        i.key = v(0.62, 0.70, 0.36).normalize();
        i.rim = v(-0.70, 0.45, -0.55).normalize();
        let own = l.lamps.map(|(at, far, c, by)| lamp(at, far, c, by));
        // (A lamp over whoever it is about, so that they are never the darkest thing in it.)
        let over = if l.cone { spot(v(0.9, 3.1, 0.7), v(0.35, 0.7, 0.0), 26.0, 5.0, [255, 238, 214], 9.0) } else { Lamp::default() };
        let c = mix(w.color, [255; 3], 0.15).map(|c| (c as f32 / 255.0).powf(2.2) * 0.45);
        i.real = Some(Real {
            key: l.key, sky: l.sky, ground: l.ground, haze: l.haze, thick: l.thick, beams: if l.cone { 0.30 } else { 0.0 }, rim: c,
            lamps: [own[0], own[1], over, Lamp::default()], soft: 0.045, ..stand::real(v(0.1, 0.9, 0.0), 2.9)
        });
        Some(i)
    }

    /// What lies over it: they come out of the colour of their club, and what they say.
    pub fn over_it(&self, size: (f32, f32), k: f32, out: &mut Out) {
        let Some(w) = self.who().filter(|_| self.ready) else { return };
        let gone = ((self.at == 0 && self.loads.is_none() && !matches!(self.shots.first(), Some((Stands, _)))) as u32 as f32 * (1.0 - self.t / 0.35)).max(0.0);
        if gone > 0.0 {
            let n = 14;
            for i in 0..n {
                let h = size.1 / n as f32;
                let long = size.0 * (gone * 1.5 - 0.5 * ((i * 5) % n) as f32 / n as f32).clamp(0.0, 1.0);
                rect(out, size.0 - long, i as f32 * h, long, h + 1.0, see(w.color, 1.0));
            }
        }
        if let Some(s) = &self.said {
            draft::says(s, size, k, out);
        }
    }
}

/// Talking while the hands have something else to do: only the head goes along.
fn talks(a: &Act, clock: f32) -> Act {
    let mut a = *a;
    a.head += v(2.0 * (clock * 0.9).sin(), 6.0 * (clock * 0.5).sin(), 3.0 * (clock * 2.6).sin());
    a.chest += v(0.0, 2.0 * (clock * 1.3).sin(), 1.0 * (clock * 2.1).sin());
    a
}

const _: fn(&League, u8, usize) -> Vec<String> = coaches::speech;
const _: [u8; 2] = [actor::SHUT, Role::Head as u8];
