//! The garage behind a person's page: whoever is looked at with their unit, and from where that is seen. Whoever the page
//! is about just now stands in the middle of it, the pilot or the unit.

use crate::stand::{self, Bot, Man, Slot, key, spot};
use glam::{Quat, Vec3};
use margins::decor::{self, Garage, PILOT, STAND, UNIT};
use margins::forge::SHOWN;
use margins::league::fixture::Dressed;
use russet_render::inset::{Inset, Real};
use russet_render::{Renderer, View};

#[derive(Default)]
pub struct Bay {
    room: Slot<Garage>,
    unit_: Slot<Bot>,
    pilot: Slot<Man>,
    /// Whose page it is, and since when the card before it has been there (s); it goes once everything is.
    whose: Option<u32>,
    pub loads: Option<f32>,
    /// How much of it is there, as the card shows it.
    pub done: f32,
    /// Somebody is made to look otherwise: the panels are those for that.
    pub shapes: bool,
    /// The page is about the unit (else the pilot), and how far the view has gone over to it.
    pub unit: bool,
    lean: f32,
    /// How far each is turned round (radians): the pilot, the unit; and where that is going.
    turn: [f32; 2],
    goal: [f32; 2],
    clock: f32,
    /// The mouse holds them.
    pub drags: Option<f32>,
    /// What is shown off just now, since when (s), and how near one is to a face for it.
    off: Shows,
    since: f32,
    near: f32,
    /// Which feeling's face is changed ([`margins::faces::SLOTS`]), and what of it.
    pub mood: u8,
    pub piece: u8,
    /// Which of a tab's groups of choices is open.
    pub group: u8,
}

/// Something about somebody that has to be seen to be chosen.
#[derive(Default, Clone, Copy, PartialEq, Debug)]
pub enum Shows {
    #[default]
    Nothing,
    /// The face for a feeling, from near by.
    Face,
    /// A celebration ([`margins::party`]), over and over.
    Party(u32),
}
/// So long nothing happens between two of them (s).
const REST: f32 = 1.1;

/// How long the card stays at least (s), and how long it takes to go.
pub const LEAST: f32 = 0.30;
pub const GOES: f32 = 0.22;
/// How fine a unit's paint is there (m).
const DOT: f32 = 0.0022;

impl Bay {
    /// This one is to stand there.
    pub fn shows(&mut self, d: &Dressed, club: Option<u8>) {
        if self.whose != Some(d.uid) {
            (self.whose, self.loads, self.done) = (Some(d.uid), Some(0.0), 0.0);
            (self.turn, self.goal) = ([0.0; 2], [0.0; 2]);
        }
        let (paint, spec) = (d.paint, d.spec);
        // (What lies about are spares of a stock unit: the room stays as it is when somebody's own is changed.)
        self.room.ask(key((club, paint, club.map(|c| margins::brand::rooms(c as usize)))), move || {
            let (g, m) = decor::garage(club, &paint, margins::forge::Spec::whole(0, 0));
            (m, g)
        });
        let (tag, worn) = (d.tag.clone(), stand::steps(&d.worn));
        self.unit_.ask(key((spec, paint, &tag, worn)), move || stand::bot_worn(spec, &paint, tag, DOT, worn));
        let (mut look, suit, temper, at) = (d.look, d.suit, d.temper, d.club as usize);
        let mut slot = 0;
        if self.shapes && self.off == Shows::Face {
            // (Nothing before their eyes while they are looked at.)
            (slot, look.wear) = (self.mood as usize % 8, 0);
        }
        // (Their club's sign is on their back.)
        self.pilot.ask(key((look, suit, temper, at, slot, margins::brand::turn())), move || stand::man(&look, &suit, temper, at, &[slot]));
    }

    /// The page is about this now.
    pub fn shows_off(&mut self, what: Shows) {
        if self.off != what {
            (self.off, self.since) = (what, 0.0);
        }
    }

    /// Nobody is looked at any longer: the next one has the card before them again.
    pub fn leaves(&mut self) {
        self.whose = None;
        self.loads = None;
    }

    /// Hands over what has come in.
    pub fn take(&mut self, r: &mut Renderer, all: bool) {
        self.room.take(r, all);
        self.unit_.take(r, all);
        self.pilot.take(r, all);
    }

    pub fn step(&mut self, dt: f32) {
        self.clock += dt;
        self.since += dt;
        let to = (self.shapes && !self.unit && self.off == Shows::Face) as u32 as f32;
        self.near += (to - self.near) * (1.0 - (-7.0 * dt).exp());
        self.lean += ((self.unit as u32 as f32) - self.lean) * (1.0 - (-7.0 * dt).exp());
        for (t, g) in self.turn.iter_mut().zip(self.goal) {
            *t += (g - *t) * (1.0 - (-9.0 * dt).exp());
        }
        if let Some(t) = &mut self.loads {
            let to = 0.08 + 0.92 / 3.0 * [self.room.there(), self.unit_.there(), self.pilot.there()].iter().filter(|x| **x).count() as f32;
            self.done += (to - self.done) * (1.0 - (-16.0 * dt).exp());
            // (It stops short of the end until everything is there.)
            let all = to > 0.99;
            *t = if all { *t + dt } else { (*t + dt).min(LEAST) };
            if all && *t > LEAST + GOES {
                self.loads = None;
            }
        }
    }

    /// How much of the card is still there (1: all of it).
    pub fn card(&self) -> f32 {
        self.loads.map_or(0.0, |t| 1.0 - ((t - LEAST) / GOES).clamp(0.0, 1.0))
    }

    /// Whoever is in the middle turns by so much (radians).
    pub fn turns(&mut self, by: f32) {
        self.goal[self.unit as usize] += by;
    }
    /// The mouse goes on to `x`, and holds them.
    pub fn dragged(&mut self, x: f32) {
        if let Some(was) = self.drags {
            self.turns((x - was) * 0.008);
            self.drags = Some(x);
        }
    }
    pub fn faces_front(&mut self) {
        self.goal = self.goal.map(|g| (g / std::f32::consts::TAU).round() * std::f32::consts::TAU);
    }

    /// The garage with both of them, as it is just now.
    pub fn picture(&self, size: (f32, f32)) -> Option<Inset> {
        let (room, g) = self.room.get()?;
        let mut pieces = g.pieces(room, self.clock);
        if let Some((m, b)) = self.unit_.get() {
            let (at, turn) = (UNIT + Vec3::Y * STAND, Quat::from_rotation_y(0.14 + 0.16 * self.lean + self.turn[1]));
            let places = match self.off {
                Shows::Party(k) if self.shapes && self.unit => b.unit.celebrates(k, self.since % (margins::party::lasts(k) + REST), at, turn),
                _ => b.stands(&SHOWN, self.clock, at, turn),
            };
            pieces.extend(b.unit.pieces(m, &places));
        }
        if let Some((m, p)) = self.pilot.get() {
            pieces.extend(p.pieces(m, PILOT, -0.10 + self.turn[0], 0, self.clock));
        }
        let mut i = stand::lit([size.0, size.1], self.view(size.0 / size.1), [16, 17, 26], pieces);
        // (A lamp over the stand and one over whoever stands before it; their colour comes in long beams from the wall.
        // There is smoke in the air, so all of it shows on its way.)
        let own = g.color;
        i.real = Some(Real {
            key: [0.98, 0.94, 0.90],
            sky: [0.15, 0.19, 0.36],
            ground: [0.085, 0.080, 0.115],
            lamps: [
                spot(decor::SPOTS[0], UNIT + Vec3::Y * 0.6, 24.0, 7.0, [255, 240, 218], 17.0),
                spot(decor::SPOTS[1], PILOT + Vec3::Y * 0.8, 15.0, 7.0, [255, 240, 218], 8.0),
                spot(decor::SPOTS[2], Vec3::new(2.4, 0.3, -1.2), 17.0, 9.0, own, 30.0),
                spot(decor::SPOTS[3], Vec3::new(2.4, 0.3, 1.6), 17.0, 9.0, own, 30.0),
            ],
            haze: own.map(|c| (c as f32 / 255.0).powf(2.2) * 0.030).into_iter().zip([0.010, 0.017, 0.042]).map(|(a, b)| a + b).collect::<Vec<_>>().try_into().unwrap_or([0.03; 3]),
            thick: 0.080,
            beams: 0.33,
            ..stand::real(Vec3::new(0.5, 1.2, 0.3), 3.4)
        });
        Some(i)
    }

    /// Where it is seen from. The panels are on the left, so whoever it is about stands right of the middle.
    fn view(&self, wide: f32) -> View {
        let u = self.lean * self.lean * (3.0 - 2.0 * self.lean);
        let (a, b) = ((self.clock * 0.33).sin() * 0.05, (self.clock * 0.24).cos() * 0.03);
        let fov = 27.0 + (25.0 - 27.0) * u;
        // (So far to the right of the middle, as a share of half the picture.)
        let place = |at: Vec3, far: f32, x: f32, eye: f32, high: f32, side: f32| {
            let half = far * (fov * 0.5f32).to_radians().tan() * wide;
            let z = at.z + x * half;
            (Vec3::new(at.x + far, eye, z + side), Vec3::new(at.x, high, z))
        };
        let (e0, t0) = place(PILOT, 4.25, if self.shapes { 0.36 } else { 0.42 }, 0.92, 1.00, 0.42);
        let (e1, t1) = place(UNIT, 6.3, if self.shapes { 0.46 } else { 0.56 }, 1.15, 1.24, -2.1);
        // (And right before a face.)
        let k = self.near * self.near * (3.0 - 2.0 * self.near);
        let (e2, t2) = place(PILOT, 2.15, 0.40, 1.42, 1.335, 0.10);
        let (e0, t0) = (e0.lerp(e2, k), t0.lerp(t2, k));
        View { eye: e0.lerp(e1, u) + Vec3::new(0.0, b, a) * (1.0 - 0.8 * k), target: t0.lerp(t1, u), fov_y_deg: fov, near: 0.1, far: 80.0 }
    }
}
