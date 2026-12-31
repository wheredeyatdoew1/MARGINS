//! The pilots in their windows: in their cockpit ([`margins::dash`]), hands on the sticks, seen from over the dashboard. What they feel comes in slots
//! (robots/minds.json): the game calls a slot, never a face, and each pilot has a face of their own for it. Only looks:
//! nothing here gets back into the game.

use glam::{Quat, Vec3};
use crate::seat::{self, ROOT, Seat};
use crate::stand::Slot;
use margins::actor::{Act, Actor};
use margins::crew::{self, Look, Stance, Suit};
use margins::dash::{self, Dash, Moves, NECK};
use margins::faces::{self, Face};
use margins::league::{fixture::Dressed, names};
use margins::stage::{CLUBS, who};
use margins::play::{LIVE, OVER, Play, SET};
use margins::traits::COUNT;
use russet_core::components::Rng;
use margins::{Athlete, DOWN, FALL, NOBODY, forge, temper};
use russet_render::inset::{Inset, Model, Piece, Point, Real};
use russet_render::{Renderer, View};
use std::cell::RefCell;
use std::collections::{HashMap, HashSet};
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::mpsc::{Receiver, channel};

/// The slots, as robots/minds.json lists them.
pub const WAITING: usize = 0;
pub const LOCKED: usize = 1;
pub const STRAINING: usize = 2;
pub const DANGER: usize = 3;
const HIT: usize = 4;
pub const GOOD: usize = 5;
pub const BAD: usize = 6;
pub const RILED: usize = 7;

/// How long a face takes to turn into another (s).
const TURN: f32 = 0.09;
/// One of the faces' cells in a pilot's image: four across, five down (the last row has the club's sign).
const CELL: [f32; 2] = [0.25, 0.2];

struct Head {
    /// By slot: its rank, and how long it holds.
    slots: Vec<[f32; 2]>,
    neck: Vec3,
    /// How high they are, hair and all.
    top: f32,
    a: [u8; 3],
    /// How the head is held with each slot's face: nod, turn, roll (degrees), and how much it trembles.
    faces: Vec<[f32; 4]>,
}

/// A pilot ready to be drawn.
struct Ready {
    head: Head,
    model: Model,
    parts: Parts,
    looks: (Look, Suit),
}

/// Which indices are what: (first, how many).
#[derive(Clone, Default)]
struct Parts {
    body: [u32; 2],
    skull: [u32; 2],
    face: [u32; 2],
}

struct Pilot {
    model: u32,
    head: Head,
    parts: Parts,
    looks: (Look, Suit),
}

/// Somebody whose body moves: those in the windows of a game. The others are as they were made, but for their head.
#[derive(Default)]
struct Body {
    who: String,
    actor: Slot<Actor>,
    /// Their pose in the picture that comes, and when they were last looked at.
    act: Option<Act>,
    seen: u64,
    made: Model,
}
/// So many at once: three in the corner, one in a replay.
const BODIES: usize = 4;

/// Everybody's, by club and number. They come in while the game already runs.
pub struct Crew {
    ready: HashMap<String, Pilot>,
    coming: Option<Receiver<(String, Ready)>>,
    drawn: HashSet<String>,
    /// In a match of a league: who sits in which robot (`kites_72`), and what they are called ("B. MARLOWE").
    seats: HashMap<String, String>,
    /// Everybody of this match, with what they look like.
    pub who: Vec<Sitter>,
    pub names: HashMap<String, String>,
    /// All of a name, by robot: also of those who only have one for a quick match ([`Crew::called`]).
    pub full: HashMap<String, String>,
    /// They have a place each, which goes to somebody else once nobody has looked at them for longest: their
    /// numbers for the renderer, who has them, and when they were last seen.
    places: Vec<(u32, String, u64)>,
    now: u64,
    /// The cockpit they all sit in, and whose bodies move.
    cabin: Slot<Dash>,
    /// Whose seat one looks out of, and what is done there: their own picture shows the same hands do the same.
    pub rides: RefCell<Option<(String, Seat)>>,
    bodies: RefCell<[Body; BODIES]>,
    /// What their units see.
    pub outlook: crate::outlook::Outlook,
}

/// How many of those drawn here are kept at once.
const KEPT: usize = 100;

impl Crew {
    /// Nobody yet.
    pub fn new() -> Crew {
        Crew { ready: HashMap::new(), coming: None, drawn: HashSet::new(), seats: HashMap::new(), who: Vec::new(), names: HashMap::new(), full: HashMap::new(), places: Vec::new(), now: 0, cabin: Slot::default(), bodies: RefCell::default(), rides: RefCell::default(), outlook: Default::default() }
    }

    /// Begins to draw those these clubs began with.
    pub fn bring(&mut self, clubs: [u32; 2]) {
        self.names.clear();
        let all: Vec<Sitter> = clubs.into_iter().flat_map(|c| Sitter::regulars(c as usize)).collect();
        // (No league has named them: each has a name of its own all the same, the same every time.)
        self.full = all.iter().map(|s| {
            let (first, last) = names::person(&mut Rng::stream(crate::stand::key(&s.id), "names"), s.look.woman);
            (s.robot.clone(), format!("{first} {last}").to_uppercase())
        }).collect();
        self.seat(all);
    }

    /// Begins to draw these, and has them sit where they belong from now on.
    pub fn seat(&mut self, all: Vec<Sitter>) {
        self.seats = all.iter().map(|s| (s.robot.clone(), s.id.clone())).collect();
        self.who = all.clone();
        self.draws(all);
    }

    /// Somebody who is only looked at: what to call them here. They are drawn if they weren't yet.
    pub fn guest(&mut self, d: &Dressed) -> String {
        let s = Sitter::of(d);
        let id = s.id.clone();
        if let Some(p) = self.places.iter_mut().find(|p| p.1 == id) {
            p.2 = self.now;
        }
        if !self.drawn.contains(&id) {
            self.draws(vec![s]);
        }
        id
    }

    fn draws(&mut self, all: Vec<Sitter>) {
        let new: Vec<Sitter> = all.into_iter().filter(|s| self.drawn.insert(s.id.clone())).collect();
        if new.is_empty() {
            return;
        }
        let before = self.coming.take();
        let (to, coming) = channel();
        std::thread::spawn(move || {
            for x in before.into_iter().flatten() {
                if to.send(x).is_err() {
                    return;
                }
            }
            // (A few at a time: one core is left to the game.)
            let next = AtomicUsize::new(0);
            let hands = std::thread::available_parallelism().map_or(2, |n| n.get().saturating_sub(1)).clamp(1, 6).min(new.len());
            std::thread::scope(|s| {
                for _ in 0..hands {
                    s.spawn(|| {
                        while let Some(x) = new.get(next.fetch_add(1, Ordering::Relaxed)) {
                            if to.send((x.id.clone(), drawn(x))).is_err() {
                                return;
                            }
                        }
                    });
                }
            });
        });
        self.coming = Some(coming);
    }

    /// What whoever sits in this robot is called: "B. MARLOWE".
    pub fn called(&self, robot: &str) -> Option<String> {
        let robot = who(robot);
        self.names.get(robot).cloned().or_else(|| self.full.get(robot).map(|n| n.split_once(' ').map_or(n.clone(), |(first, last)| format!("{}. {last}", first.chars().next().unwrap_or(' ')))))
    }

    fn of(&self, robot: &str) -> Option<&Pilot> {
        let robot = who(robot);
        self.ready.get(self.seats.get(robot).map_or(robot, |s| s.as_str()))
    }

    /// Whether some are still on their way.
    pub fn waits(&self) -> bool {
        self.coming.is_some()
    }

    /// Where somebody new goes: a place of their own, or that of whoever wasn't looked at for longest.
    fn place(&mut self, r: &mut Renderer, name: &str, m: &Model) -> Option<u32> {
        if self.places.len() < KEPT {
            let model = r.add_model(m)?;
            self.places.push((model, name.into(), self.now));
            return Some(model);
        }
        let sits = |id: &str| self.seats.values().any(|v| v == id);
        let k = (0..self.places.len()).filter(|k| !sits(&self.places[*k].1)).min_by_key(|k| self.places[*k].2)?;
        if !r.swap_model(self.places[k].0, m) {
            return None;
        }
        let new = (self.places[k].0, name.into(), self.now);
        let old = std::mem::replace(&mut self.places[k], new);
        self.ready.remove(&old.1);
        self.drawn.remove(&old.1);
        Some(old.0)
    }

    /// Hands those that are there to the graphics card: one a frame, or `all` of them, waited for.
    pub fn take(&mut self, r: &mut Renderer, all: bool) {
        self.now += 1;
        self.cabin.ask(1, || { let (d, m) = dash::dash(); (m, d) });
        self.cabin.take(r, all);
        for b in self.bodies.get_mut() {
            b.actor.take(r, all);
            // (Bent for the picture that is drawn now.)
            let (Some(act), Some((model, actor))) = (b.act.take(), b.actor.get()) else { continue };
            b.made.points.resize(actor.len(), Point::default());
            actor.bend(&act, &mut b.made.points);
            if b.made.idx.len() != actor.idx.len() {
                b.made.idx = actor.idx.clone();
            }
            r.swap_model(model, &b.made);
        }
        while let Some(c) = &self.coming {
            let next = if all { c.recv().map_err(|_| true) } else { c.try_recv().map_err(|e| e == std::sync::mpsc::TryRecvError::Disconnected) };
            match next {
                Ok((name, x)) => {
                    if let Some(model) = self.place(r, &name, &x.model) {
                        self.ready.insert(name, Pilot { model, head: x.head, parts: x.parts, looks: x.looks });
                    } else {
                        // (Another time.)
                        self.drawn.remove(&name);
                    }
                    if !all {
                        return;
                    }
                }
                Err(over) => {
                    if over {
                        self.coming = None;
                    }
                    return;
                }
            }
        }
    }
}

fn hex(c: u32) -> [u8; 3] {
    [(c >> 16) as u8, (c >> 8) as u8, c as u8]
}

/// Somebody to be drawn: who they are and what they wear.
#[derive(Clone)]
pub struct Sitter {
    /// Which robot they sit in (`kites_72`), and what tells them from everybody else.
    pub robot: String,
    pub id: String,
    pub look: Look,
    pub suit: Suit,
    pub temper: u32,
    pub club: usize,
}

impl Sitter {
    /// Those a club began with, in its own colours: `kites_72` is what they are called, and where they sit.
    pub fn regulars(club: usize) -> Vec<Sitter> {
        let p = forge::Paint::club(club, false);
        let c = &CLUBS[club % CLUBS.len()];
        forge::SQUADS[club % CLUBS.len()].iter().map(|(number, _)| {
            let (look, temper) = Look::regular(club, *number);
            let robot = format!("{}_{number}", c.id);
            Sitter { id: robot.clone(), robot, look, suit: Suit([p.base, p.second, p.third]), temper: temper.unwrap_or(0), club }
        }).collect()
    }

    pub fn of(d: &Dressed) -> Sitter {
        // (Whoever is made to look otherwise is somebody else here.)
        let key = format!("{:?}{:?}{}{}", d.look, d.suit, d.temper, d.club).bytes().fold(0xcbf2_9ce4_8422_2325u64, |h, b| (h ^ b as u64).wrapping_mul(0x100_0000_01b3));
        Sitter { robot: d.robot(), id: format!("p{}#{key:x}", d.uid), look: d.look, suit: d.suit, temper: d.temper, club: d.club as usize }
    }
}

/// How large a face is in the picture of somebody (dots).
const FINE: usize = 224;

/// A pilot in their cockpit.
fn drawn(s: &Sitter) -> Ready {
    let mut f = crew::build(&s.look, &s.suit, Stance::Sits);
    let own = faces::theirs(&s.look.faces, s.temper);
    let top = f.clay.idx[f.skull[0] as usize..(f.skull[0] + f.skull[1]) as usize].iter().map(|i| f.clay.points[*i as usize].pos[1]).fold(0.0, f32::max);
    let head = Head { slots: faces::SLOTS.iter().map(|x| [x.rank, x.hold]).collect(), neck: f.neck, top, a: s.suit.0[0], faces: own.iter().map(|f| [f.nod, f.turn, f.roll, f.shake]).collect() };
    let list: Vec<(Face, bool)> = [false, true].iter().flat_map(|shut| own.map(|f| (f, *shut))).collect();
    let m = std::mem::take(&mut f.clay).model(Some(crew::picture(&s.look, &list, s.club, FINE)));
    Ready { head, model: m, parts: Parts { body: f.body, skull: f.skull, face: f.face }, looks: (s.look, s.suit) }
}

/// How somebody feels: the slot that shows, since when, and how long it stays without another call.
#[derive(Clone, Copy, Default)]
pub struct Mood {
    slot: usize,
    before: usize,
    since: f32,
    left: f32,
    /// The head's way (nod, turn, roll, tremble), and what still shakes from a blow.
    held: [f32; 4],
    shaken: f32,
    alarm: f32,
    clock: f32,
    /// How hard they were hit, a frame ago.
    jolt: f32,
    /// What their hands and their back do.
    seat: Option<Seat>,
}

impl Mood {
    /// What the play makes of them just now: slots, any number of them.
    fn calls(&mut self, a: &Athlete, p: &Play, near: f32, out: &mut Vec<usize>) {
        // (Something is asked for in full, and there is nearly all of it.)
        let flat_out = (0..COUNT).any(|k| a.effort[k] > 0.60 && a.at[k] < 0.25);
        match p.phase {
            SET => out.push(LOCKED),
            LIVE => {
                out.push(LOCKED);
                if flat_out {
                    out.push(STRAINING);
                }
                if a.footing < 0.45 || a.carries != 0 && near < 2.2 {
                    out.push(DANGER);
                }
            }
            OVER if p.clock < 2.6 || a.party != 0 => match margins::react::for_side(p, a.team) {
                g if g > 0.1 => out.push(GOOD),
                g if g < -0.1 => out.push(BAD),
                _ => {}
            },
            _ => {}
        }
        if a.jolt > self.jolt + 0.9 || a.mode == FALL && a.jolt > 1.5 || a.mode == DOWN && a.clock < 0.25 && a.slam > 2.0 {
            out.push(HIT);
        }
        if a.shove > 0.0 || p.phase == OVER && a.foe != NOBODY && a.heat > temper::ENOUGH && p.clock > 2.0 {
            out.push(RILED);
        }
        self.jolt = a.jolt;
    }

    /// Shows this slot's face and nothing else (in a replay).
    pub fn feel(&mut self, crew: &Crew, name: &str, slot: usize, dt: f32) {
        self.left = self.left.min(0.0);
        self.go(crew, name, dt, |_, out| out.push(slot));
        // (In the middle of it their hands are busy, before and after they aren't.)
        let (busy, t) = (slot == STRAINING, self.clock);
        let to = if busy { [[0.7 + 0.3 * (t * 1.3).sin(), 0.8 * (t * 2.1).sin()], [0.5 * (t * 1.7).sin(), 0.4 * (t * 2.9).cos()]] } else { [[0.0; 2]; 2] };
        let shaken = self.shaken;
        self.seat.get_or_insert_with(|| Seat::of(name)).step(to, !busy, shaken, dt);
    }

    /// Goes on by `dt`; `near`: how far off the nearest of the others is (m).
    pub fn step(&mut self, crew: &Crew, name: &str, a: &Athlete, p: &Play, near: f32, dt: f32) {
        self.go(crew, name, dt, |m, out| m.calls(a, p, near, out));
        let shaken = self.shaken;
        self.seat.get_or_insert_with(|| Seat::of(name)).step(seat::steers(a), p.phase != LIVE, shaken, dt);
    }

    fn go(&mut self, crew: &Crew, name: &str, dt: f32, asks: impl FnOnce(&mut Mood, &mut Vec<usize>)) {
        let Some(who) = crew.of(name) else { return };
        if dt <= 0.0 {
            return;
        }
        self.clock += dt;
        self.since += dt;
        self.left -= dt;
        let mut calls = Vec::new();
        asks(self, &mut calls);
        let rank = |s: usize| who.head.slots[s][0];
        let call = calls.into_iter().max_by(|a, b| rank(*a).total_cmp(&rank(*b)));
        let next = match call {
            Some(c) if self.left <= 0.0 || rank(c) >= rank(self.slot) => Some(c),
            None if self.left <= 0.0 => Some(WAITING),
            _ => None,
        };
        if let Some(n) = next {
            if n != self.slot {
                // (In the middle of turning, the new one takes over from the one it was turning to.)
                (self.before, self.slot, self.since) = (self.slot, n, 0.0);
                self.shaken = self.shaken.max(if n == HIT { 1.0 } else { 0.25 });
            }
            self.left = who.head.slots[n][1];
        }
        let to = who.head.faces[self.slot];
        let k = 1.0 - (-16.0 * dt).exp();
        for (h, t) in self.held.iter_mut().zip(to) {
            *h += (t - *h) * k;
        }
        self.shaken *= (-4.5 * dt).exp();
        let alarm = match self.slot { HIT => 1.0, DANGER => 0.6, _ => 0.0 };
        self.alarm += (alarm - self.alarm) * k;
    }

    /// The same, with a body that moves: for whoever is in a game.
    pub fn alive(&self, crew: &Crew, name: &str, size: [f32; 2]) -> Option<Inset> {
        let (who, seat) = (crew.of(name)?, self.sits(crew, name));
        let act = seat.act();
        let mut all = crew.bodies.borrow_mut();
        let k = all.iter().position(|b| b.who == name).unwrap_or_else(|| {
            let k = (0..BODIES).min_by_key(|k| all[*k].seen).unwrap();
            all[k].who = name.into();
            k
        });
        let b = &mut all[k];
        (b.seen, b.act) = (crew.now + 1, Some(act));
        let (look, suit) = who.looks;
        b.actor.ask(crate::stand::key((look, suit)), move || {
            let k = Actor::new(&look, &suit);
            (Model { points: k.points().to_vec(), idx: k.idx.clone(), image: None }, k)
        });
        let body = b.actor.there().then(|| b.actor.get()).flatten();
        self.drawn(crew, who, name, size, body.map(|(m, k)| (m, k, act)), seat)
    }

    /// How they sit: as in the cockpit one looks out of, if that is theirs.
    fn sits(&self, crew: &Crew, name: &str) -> Seat {
        crew.rides.borrow().as_ref().filter(|r| r.0 == name).map_or(self.seat.unwrap_or_default(), |r| r.1)
    }

    /// The window's picture, `size` pixels.
    pub fn picture(&self, crew: &Crew, name: &str, size: [f32; 2]) -> Option<Inset> {
        self.drawn(crew, crew.of(name)?, name, size, None, self.seat.unwrap_or_default())
    }

    #[allow(clippy::too_many_arguments)]
    fn drawn(&self, crew: &Crew, who: &Pilot, name: &str, size: [f32; 2], body: Option<(u32, &Actor, Act)>, seat: Seat) -> Option<Inset> {
        let (cabin, dash) = crew.cabin.get()?;
        let (t, jolt) = (self.clock, self.shaken);
        let [nod, turn, roll, shake] = self.held;
        let tremble = shake * 0.8;
        let sin = f32::sin;
        let head = Quat::from_rotation_y((12.0 - turn + 1.5 * sin(t * 0.6)).to_radians())
            * Quat::from_rotation_z((17.0 - nod + sin(t * 1.5) + tremble * sin(t * 39.0)).to_radians())
            * Quat::from_rotation_x((roll + 1.2 * sin(t * 0.9) + tremble * sin(t * 47.0) + jolt * 9.0 * sin(t * 26.0)).to_radians());
        let lean = Quat::from_rotation_x((roll * 0.25 + jolt * 3.0 * sin(t * 21.0)).to_radians());
        let glow = margins::clay::mix(who.head.a, [255; 3], 0.30);
        let blinks = |k: usize| 0.6 + 0.4 * (t * [0.9, 1.7, 0.6][k] + k as f32 * 2.0).sin().signum();
        let mut pieces = dash.pieces(cabin, &Moves { dials: [0.5; 4], switches: 0b1011010110, sticks: if body.is_some() { seat.sticks } else { [[0.0; 2]; 2] }, alarm: self.alarm, keys: std::array::from_fn(blinks) }, glow);
        let own = Piece { model: who.model, ..Default::default() };
        // Where their neck is, and how what is on it is turned.
        let (neck, head) = match body {
            Some((model, k, act)) => {
                let n = *ROOT + crew::joints(&who.looks.0, &act.pose()).neck + crate::stand::shivers(shake, t);
                pieces.extend(k.pieces(&act, 0, Piece { model, at: *ROOT, shine: crate::stand::CLOTH, ..own }));
                // (The head keeps to the camera more than the chest does.)
                (n, Quat::from_rotation_y(act.head.y.to_radians()) * Quat::from_rotation_z(act.head.z.to_radians()) * Quat::from_rotation_x((-0.6 * act.head.x).to_radians()) * head)
            }
            None => {
                let at = NECK + Vec3::Y * (0.004 * sin(t * 1.9) - 0.02 * jolt) + crate::stand::shivers(shake, t);
                pieces.push(Piece { part: who.parts.body, at: at - lean * who.head.neck, turn: lean, shine: crate::stand::CLOTH, ..own });
                (at, lean * head)
            }
        };
        let on_neck = Piece { at: neck - head * who.head.neck, turn: head, ..own };
        // (Every few seconds they blink.)
        let shut = if t % 3.7 < 0.11 { 8 } else { 0 };
        let cell = |slot: usize| [((slot + shut) % 4) as f32 * CELL[0], ((slot + shut) / 4) as f32 * CELL[1]];
        let p = &who.parts;
        pieces.push(Piece { part: p.skull, shine: crate::stand::HAIR, ..on_neck });
        pieces.push(Piece { part: p.face, cells: [cell(self.before), cell(self.slot)], mix: (self.since / TURN).clamp(0.0, 1.0), facing: 0.12, shine: crate::stand::CLOTH, ..on_neck });
        let alarm = self.alarm * (0.6 + 0.4 * sin(t * 9.0));
        // (Tall hair and narrow windows: a little higher, and a little more of it.)
        let tall = (who.head.top - who.head.neck.y - 0.37).clamp(0.0, 0.16);
        let narrow = (size[1] / size[0].max(1.0)).clamp(1.0, 1.45);
        let fov = 2.0 * ((15.25f32.to_radians().tan() * narrow) * (1.26 + 1.1 * tall)).atan().to_degrees();
        let eye = NECK + Vec3::new(1.02 + jolt * 0.02 * sin(t * 31.0), 0.42 + jolt * 0.03 * sin(t * 37.0), -0.27);
        let view = View { eye, target: NECK + Vec3::new(0.0, 0.42 * tall, -0.01), fov_y_deg: fov, near: 0.1, far: 9.0 };
        // The dome behind them: what their unit sees there.
        let out = crew.outlook.pane(name, &view, size[0] / size[1].max(1.0));
        pieces.push(Piece { window: out.unwrap_or_default(), tint: if out.is_some() { [0.92; 3] } else { [0.79; 3] }, ..dash.behind(cabin, 0.4) });
        Some(Inset {
            size,
            view,
            back: hex(0x0b0912).map(|c| c as f32 / 255.0),
            key: Vec3::new(0.78, 0.22, -0.58).normalize(),
            rim: Vec3::new(-0.55, 0.55, 0.62),
            ink_wide: 0.0,
            // (The light of their screens, red when it gets dangerous; the lamps of the cabin are in their colour.)
            real: Some(Real {
                key: [1.28 + 0.6 * alarm, 1.32 - 0.80 * alarm, 1.34 - 1.00 * alarm],
                soft: 0.02,
                sky: [0.34, 0.33, 0.45],
                ground: [0.29, 0.27, 0.31],
                rim: who.head.a.map(|c| (c as f32 / 255.0).powf(2.2) * 1.1 + 0.12),
                mid: Vec3::new(0.05, -0.35, 0.0),
                reach: 1.1,
                lamps: [crate::stand::lamp(Vec3::new(0.52, -0.16, -0.16), 1.3, glow, 0.20), crate::stand::lamp(Vec3::new(-0.62, -0.10, 0.30), 0.9, glow, 0.16), Default::default(), Default::default()],
                contrast: 1.0,
                deep: crate::stand::DEEP,
                saturation: 1.15,
                ..Default::default()
            }),
            pieces,
            ..Default::default()
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_robot_has_a_pilot() {
        let all: Vec<Sitter> = (0..CLUBS.len()).flat_map(Sitter::regulars).collect();
        assert_eq!(all.len(), margins::wear::MOST * CLUBS.len());
        let mut looks = HashSet::new();
        for s in &all {
            assert!(looks.insert(s.look), "two look the same");
        }
        assert!((288..864).contains(&all.iter().filter(|s| s.look.woman).count()));
        for s in all.iter().step_by(41) {
            let r = drawn(s);
            assert!(r.model.idx.iter().all(|i| (*i as usize) < r.model.points.len()));
            assert!(r.parts.face[1] > 0 && r.parts.body[1] > 0);
        }
    }
}
