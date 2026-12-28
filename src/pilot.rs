//! The pilots in their windows: close up in a dark cockpit, looking up into the camera. What they feel comes in slots
//! (robots/minds.json): the game calls a slot, never a face, and each pilot has a face of their own for it. Only looks:
//! nothing here gets back into the game.

use glam::{Quat, Vec3};
use margins::crew::{self, Look, Stance, Suit};
use margins::faces::{self, Face};
use margins::league::fixture::Dressed;
use margins::stage::{CLUBS, who};
use margins::play::{AWAY_CLEAN, LIVE, OUT, OVER, Play, SET, TACKLED, passes};
use margins::traits::COUNT;
use margins::{Athlete, DOWN, FALL, NOBODY, forge, temper};
use russet_render::inset::{Inset, Model, Piece, Point};
use russet_render::{Renderer, View};
use std::collections::{HashMap, HashSet};
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::mpsc::{Receiver, channel};

/// The slots, as robots/minds.json lists them.
const WAITING: usize = 0;
pub const LOCKED: usize = 1;
pub const STRAINING: usize = 2;
const DANGER: usize = 3;
const HIT: usize = 4;
pub const GOOD: usize = 5;
pub const BAD: usize = 6;
const RILED: usize = 7;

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
}

/// Which indices are what: (first, how many).
#[derive(Clone, Default)]
struct Parts {
    body: [u32; 2],
    skull: [u32; 2],
    face: [u32; 2],
    room: [u32; 2],
    lamps: Vec<[u32; 2]>,
}

struct Pilot {
    model: u32,
    head: Head,
    parts: Parts,
}

/// Everybody's, by club and number. They come in while the game already runs.
pub struct Crew {
    ready: HashMap<String, Pilot>,
    coming: Option<Receiver<(String, Ready)>>,
    drawn: HashSet<String>,
    /// In a match of a league: who sits in which robot (`kites_72`), and what they are called ("B. MARLOWE").
    seats: HashMap<String, String>,
    pub names: HashMap<String, String>,
    /// They have a place each, which goes to somebody else once nobody has looked at them for longest: their
    /// numbers for the renderer, who has them, and when they were last seen.
    places: Vec<(u32, String, u64)>,
    now: u64,
}

/// How many of those drawn here are kept at once.
const KEPT: usize = 100;

impl Crew {
    /// Nobody yet.
    pub fn new() -> Crew {
        Crew { ready: HashMap::new(), coming: None, drawn: HashSet::new(), seats: HashMap::new(), names: HashMap::new(), places: Vec::new(), now: 0 }
    }

    /// Begins to draw those these clubs began with.
    pub fn bring(&mut self, clubs: [u32; 2]) {
        self.names.clear();
        self.seat(clubs.into_iter().flat_map(|c| Sitter::regulars(c as usize)).collect());
    }

    /// Begins to draw these, and has them sit where they belong from now on.
    pub fn seat(&mut self, all: Vec<Sitter>) {
        self.seats = all.iter().map(|s| (s.robot.clone(), s.id.clone())).collect();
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

    /// Somebody who is there already, of one of these clubs: the `k`th of them, all round.
    pub fn someone(&self, clubs: [u32; 2], k: usize) -> Option<String> {
        let mut all: Vec<&String> = clubs.iter().filter_map(|c| CLUBS.get(*c as usize)).flat_map(|c| self.ready.keys().filter(move |n| n.strip_prefix(c.id.as_str()).is_some_and(|n| n.starts_with('_')))).collect();
        all.sort();
        (!all.is_empty()).then(|| all[k * 7 % all.len()].clone())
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
        while let Some(c) = &self.coming {
            let next = if all { c.recv().map_err(|_| true) } else { c.try_recv().map_err(|e| e == std::sync::mpsc::TryRecvError::Disconnected) };
            match next {
                Ok((name, x)) => {
                    if let Some(model) = self.place(r, &name, &x.model) {
                        self.ready.insert(name, Pilot { model, head: x.head, parts: x.parts });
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

/// A box that shines by itself: its middle, its size, its colour, and how it leans (about z).
fn slab(m: &mut Model, at: [f32; 3], size: [f32; 3], c: [u8; 3], lean: f32) {
    let q = Quat::from_rotation_z(lean);
    for axis in 0..3 {
        for s in [1.0f32, -1.0] {
            let (u, v) = ((axis + 1) % 3, (axis + 2) % 3);
            let first = m.points.len() as u32;
            for (a, b) in [(-1.0, -1.0), (1.0, -1.0), (1.0, 1.0), (-1.0, 1.0)] {
                let mut p = Vec3::ZERO;
                (p[axis], p[u], p[v]) = (s, a * s, b);
                let p = Vec3::from(at) + q * (p * Vec3::from(size) * 0.5);
                m.points.push(Point { pos: p.to_array(), normal: [0, 127, 0, 0], rgba: [c[0], c[1], c[2], 0], ..Default::default() });
            }
            m.idx.extend([0, 1, 2, 0, 2, 3].map(|i| first + i));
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
    let own = faces::set(s.temper);
    let top = f.clay.idx[f.skull[0] as usize..(f.skull[0] + f.skull[1]) as usize].iter().map(|i| f.clay.points[*i as usize].pos[1]).fold(0.0, f32::max);
    let head = Head { slots: faces::SLOTS.iter().map(|x| [x.rank, x.hold]).collect(), neck: f.neck, top, a: s.suit.0[0], faces: own.iter().map(|f| [f.nod, f.turn, f.roll, f.shake]).collect() };
    let list: Vec<(Face, bool)> = [false, true].iter().flat_map(|shut| own.map(|f| (f, *shut))).collect();
    let mut m = std::mem::take(&mut f.clay).model(Some(crew::picture(&s.look, &list, s.club, FINE)));
    let mut parts = Parts { body: f.body, skull: f.skull, face: f.face, ..Default::default() };
    // The cockpit: a seat, posts, rails and small lights.
    parts.room[0] = m.idx.len() as u32;
    slab(&mut m, [-0.42, 1.26, 0.0], [0.10, 0.50, 0.46], hex(0x1b1728), 0.0);
    slab(&mut m, [-0.42, 0.82, 0.0], [0.12, 0.52, 0.62], hex(0x15121f), 0.0);
    for s in [1.0, -1.0] {
        slab(&mut m, [-0.40, 1.26, 0.20 * s], [0.10, 0.40, 0.05], hex(0x262038), 0.0);
        slab(&mut m, [-0.9, 1.2, 0.62 * s], [0.05, 2.4, 0.05], hex(0x181425), 0.0);
        slab(&mut m, [-0.30, 0.80, 0.52 * s], [1.5, 0.07, 0.16], hex(0x1d192b), 0.0);
        slab(&mut m, [-0.9, 1.60, 0.30 * s], [0.05, 0.04, 0.7], hex(0x181425), 0.0);
        slab(&mut m, [0.29, 0.86, 0.17 * s], [0.04, 0.13, 0.04], hex(0x2a2540), -0.2);
    }
    parts.room[1] = m.idx.len() as u32 - parts.room[0];
    for side in [1.0, -1.0] {
        for i in 0..9 {
            let first = m.idx.len() as u32;
            let k = i as f32;
            if i < 5 {
                slab(&mut m, [-0.46 + k * 0.16, 0.84, side * (0.50 + 0.05 * (i % 2) as f32)], [0.05, 0.014, 0.035], if i % 3 != 0 { hex(0x4d4668) } else { s.suit.0[0] }, 0.0);
            } else {
                slab(&mut m, [-0.86, 1.05 + (k - 5.0) * 0.13, side * 0.62], [0.02, 0.05, 0.022], if i == 7 { s.suit.0[2] } else { hex(0x3b3553) }, 0.0);
            }
            parts.lamps.push([first, m.idx.len() as u32 - first]);
        }
    }
    Ready { head, model: m, parts }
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
}

/// Whose way the play went: the team's number.
fn went(p: &Play) -> u32 {
    let far = p.result == AWAY_CLEAN || passes(p) && matches!(p.result, TACKLED | OUT);
    !far as u32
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
            OVER if p.clock < 2.6 => out.push(if went(p) == a.team { GOOD } else { BAD }),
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
    }

    /// Goes on by `dt`; `near`: how far off the nearest of the others is (m).
    pub fn step(&mut self, crew: &Crew, name: &str, a: &Athlete, p: &Play, near: f32, dt: f32) {
        self.go(crew, name, dt, |m, out| m.calls(a, p, near, out));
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

    /// The window's picture, `size` pixels.
    pub fn picture(&self, crew: &Crew, name: &str, size: [f32; 2]) -> Option<Inset> {
        let who = crew.of(name)?;
        let (t, jolt) = (self.clock, self.shaken);
        let [nod, turn, roll, shake] = self.held;
        let tremble = shake * 0.8;
        let sin = f32::sin;
        let head = Quat::from_rotation_y((12.0 - turn + 1.5 * sin(t * 0.6)).to_radians())
            * Quat::from_rotation_z((17.0 - nod + sin(t * 1.5) + tremble * sin(t * 39.0)).to_radians())
            * Quat::from_rotation_x((roll + 1.2 * sin(t * 0.9) + tremble * sin(t * 47.0) + jolt * 9.0 * sin(t * 26.0)).to_radians());
        let body = Quat::from_rotation_x((roll * 0.25 + jolt * 3.0 * sin(t * 21.0)).to_radians());
        let at = Vec3::Y * (0.004 * sin(t * 1.9) - 0.02 * jolt);
        let neck = who.head.neck;
        let base = Piece { model: who.model, ..Default::default() };
        let on_neck = Piece { at: at + body * (neck - head * neck), turn: body * head, ..base };
        // (Every few seconds they blink.)
        let shut = if t % 3.7 < 0.11 { 8 } else { 0 };
        let cell = |slot: usize| [((slot + shut) % 4) as f32 * CELL[0], ((slot + shut) / 4) as f32 * CELL[1]];
        let p = &who.parts;
        let mut pieces = vec![
            Piece { part: p.room, ..base },
            Piece { part: p.body, at, turn: body, ..base },
            Piece { part: p.skull, ..on_neck },
            Piece { part: p.face, cells: [cell(self.before), cell(self.slot)], mix: (self.since / TURN).clamp(0.0, 1.0), facing: 0.12, ..on_neck },
        ];
        pieces.extend(p.lamps.iter().enumerate().filter(|(i, _)| sin(t * (1 + i % 4) as f32 + *i as f32 * 2.1) > -0.75).map(|(_, l)| Piece { part: *l, ..base }));
        let alarm = self.alarm * (0.6 + 0.4 * sin(t * 9.0));
        // (Tall hair and narrow windows: a little higher, and a little more of it.)
        let tall = (who.head.top - neck.y - 0.37).clamp(0.0, 0.16);
        let narrow = (size[1] / size[0].max(1.0)).clamp(1.0, 1.45);
        let fov = 2.0 * ((15.25f32.to_radians().tan() * narrow) * (1.05 + 1.1 * tall)).atan().to_degrees();
        let eye = Vec3::new(1.02 + jolt * 0.02 * sin(t * 31.0), 1.565 + jolt * 0.03 * sin(t * 37.0), -0.27);
        Some(Inset {
            size,
            view: View { eye, target: Vec3::new(0.0, 1.195 + 0.42 * tall, -0.01), fov_y_deg: fov, near: 0.1, far: 9.0 },
            back: hex(0x0b0912).map(|c| c as f32 / 255.0),
            key: Vec3::new(0.62, -0.06, -0.78),
            from: 0.30,
            // (The screens' light goes red when it gets dangerous.)
            lit: [0.95 + 0.05 * alarm, 1.0 - 0.20 * alarm, 0.96 - 0.20 * alarm],
            dark: [0.70, 0.66, 0.80],
            rim: Vec3::new(-0.55, 0.55, 0.75),
            rim_color: who.head.a.map(|c| c as f32 / 255.0 * 0.65 + 0.35),
            rim_by: 0.45,
            ink: [0.09, 0.06, 0.14],
            ink_wide: 0.0045,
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
        let scenes = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("scenes");
        let all: Vec<Sitter> = (0..CLUBS.len()).flat_map(Sitter::regulars).collect();
        assert_eq!(all.len(), 120);
        let mut looks = HashSet::new();
        for s in &all {
            // (Seven for every kind of match, four who only come for eleven a side, and four on the bench.)
            let club: String = ["", "_more", "_bench"].map(|x| std::fs::read_to_string(scenes.join("clubs").join(format!("{}{x}.ron", CLUBS[s.club].id))).unwrap()).concat();
            assert!(club.contains(&format!("(name: \"SIDE_{}\"", s.id)), "{} has no robot", s.id);
            assert!(looks.insert(s.look), "two look the same");
        }
        assert!((30..90).contains(&all.iter().filter(|s| s.look.woman).count()));
        for s in all.iter().step_by(17) {
            let r = drawn(s);
            assert!(r.model.idx.iter().all(|i| (*i as usize) < r.model.points.len()));
            assert!(r.parts.face[1] > 0 && r.parts.body[1] > 0 && r.parts.lamps.len() == 18);
        }
    }
}
