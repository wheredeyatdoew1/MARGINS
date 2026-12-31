//! What is behind the menu: units and pilots in the dark, from very near or from far below, one shot after the other.
//! Whoever is in the next one is made while this one goes on.

use crate::kit::{self, BONE, DIM, Face, INK, LIT, Out, rect, see};
use crate::stand::{self, Bot, Man, Slot, key};
use glam::{Quat, Vec3};
use margins::crew::{Look, Suit};
use margins::forge::{HIP, LOOM, Paint, Pose, SQUADS};
use margins::stage::CLUBS;
use margins::clay::mix;
use margins::unit::Bent;
use russet_render::inset::{Inset, Real};
use russet_render::{Renderer, UiShape, View};

/// How long a shot is, and how long it takes to come out of the dark and to go back into it (s).
const LONG: f32 = 7.5;
const DARK: f32 = 0.7;

/// What there is to see.
#[derive(Clone, Copy, PartialEq, Debug)]
enum Shot {
    /// A unit's head, low, that comes up slowly.
    Head,
    /// A pilot's face, half of it in the light.
    Eyes,
    /// A pilot, and the unit that stands over them.
    Pair,
    /// From the ground up along a unit.
    Tower,
    /// Five units side by side, only their edges lit.
    Rank,
    /// A unit from behind, that looks round.
    Back,
    /// Along an arm, from the hand to the shoulder.
    Arm,
    /// Two heads from the side, the pilot's before the unit's.
    Side,
}
use Shot::*;
const ORDER: [Shot; 8] = [Head, Pair, Eyes, Tower, Rank, Side, Arm, Back];

impl Shot {
    fn units(self) -> usize {
        match self { Eyes => 0, Rank => 5, _ => 1 }
    }
    fn pilot(self) -> bool {
        matches!(self, Eyes | Pair | Side)
    }
}

/// One shot, with whoever is in it.
#[derive(Default)]
struct Set {
    bots: [Slot<Bot>; 5],
    man: Slot<Man>,
}

pub struct Aura {
    sets: [Set; 2],
    /// Which shot it is, counted from the first, and how long it has been on.
    n: usize,
    t: f32,
    /// How much of the picture is there (it stays dark until its people are).
    show: f32,
    dice: usize,
    clock: f32,
}

fn ease(u: f32) -> f32 {
    let u = u.clamp(0.0, 1.0);
    u * u * (3.0 - 2.0 * u)
}

impl Aura {
    pub fn new(dice: usize) -> Aura {
        Aura { sets: Default::default(), n: 0, t: 0.0, show: 0.0, dice, clock: 0.0 }
    }

    fn shot(n: usize) -> Shot {
        ORDER[n % ORDER.len()]
    }
    /// Whose it is: every shot another club's.
    fn club(&self, n: usize) -> usize {
        (self.dice + n * 3) % CLUBS.len()
    }
    fn number(&self, n: usize, k: usize) -> usize {
        let squad = &SQUADS[self.club(n)];
        (self.dice / 8 + n * 5 + k * 4) % squad.len()
    }

    fn asks(&mut self, n: usize) {
        let (shot, club) = (Self::shot(n), self.club(n));
        let paint = Paint::club(club, false);
        let who: Vec<_> = (0..5).map(|k| SQUADS[club][self.number(n, k)]).collect();
        let set = &mut self.sets[n % 2];
        for (k, s) in set.bots.iter_mut().enumerate().take(shot.units()) {
            let (number, spec) = who[k];
            // (From very near its paint has to be fine.)
            let dot = match shot { Rank => 0.0042, Head | Eyes | Arm => 0.0013, _ => 0.0018 };
            s.ask(key((club, number, shot == Rank)), move || stand::bot(spec, &paint, number, dot));
        }
        if shot.pilot() {
            let number = who[0].0;
            set.man.ask(key((club, number)), move || {
                let (look, temper) = Look::regular(club, number);
                stand::posed(&look, &Suit([paint.base, paint.second, paint.third]), temper.unwrap_or(0), club, &[crate::pilot::LOCKED], 1)
            });
        }
    }
    fn there(&self, n: usize) -> bool {
        let (s, shot) = (&self.sets[n % 2], Self::shot(n));
        s.bots.iter().take(shot.units()).all(|b| b.there()) && (!shot.pilot() || s.man.there())
    }

    pub fn take(&mut self, r: &mut Renderer, all: bool) {
        for s in &mut self.sets {
            s.bots.iter_mut().for_each(|b| { b.take(r, all); });
            s.man.take(r, all);
        }
    }

    pub fn step(&mut self, dt: f32) {
        let dt = dt.min(0.1);
        self.clock += dt;
        self.asks(self.n);
        if !self.there(self.n) {
            return;
        }
        self.t += dt;
        self.asks(self.n + 1);
        // (It goes on until the next one can come.)
        let ends = self.t > LONG - DARK && self.there(self.n + 1);
        self.show = (self.show + if ends { -dt } else { dt } / DARK).clamp(0.0, 1.0);
        if ends && self.show == 0.0 {
            (self.n, self.t) = (self.n + 1, 0.0);
        }
    }

    /// Who is seen: their club and number.
    fn who(&self) -> (usize, u32) {
        let c = self.club(self.n);
        (c, SQUADS[c][self.number(self.n, 0)].0)
    }

    /// The picture, whoever is in it right of the middle; and the light behind them.
    fn picture(&self, size: (f32, f32), out: &mut Out) -> Option<Inset> {
        let (set, shot, t) = (&self.sets[self.n % 2], Self::shot(self.n), self.t);
        if !self.there(self.n) {
            return None;
        }
        let u = (t / LONG).min(1.3);
        let color = margins::brand::hues(self.club(self.n))[0];
        let mut pieces = Vec::new();
        let mut unit = |k: usize, at: Vec3, yaw: f32, pose: Pose| {
            if let Some((m, b)) = set.bots[k].get() {
                let places = b.unit.places(&Bent::posed(&b.kit, &pose, self.clock + k as f32 * 1.7), at, Quat::from_rotation_y(yaw));
                pieces.extend(b.unit.pieces(m, &places));
            }
        };
        // (Eye, what it looks at, how wide.)
        let low = |by: f32, turn: f32| Pose { head: [0.0, turn as f64, by as f64], ..LOOM };
        let (eye, at, fov) = match shot {
            Head => {
                unit(0, Vec3::ZERO, 0.34, low(-24.0 + 22.0 * ease((t - 1.6) / 2.2), 0.0));
                (Vec3::new(1.70 - 0.32 * u, 1.36, -0.12), Vec3::new(0.08, 1.56, 0.0), 30.0)
            }
            Tower => {
                unit(0, Vec3::ZERO, -0.35, low(-26.0, 0.0));
                let up = ease(u * 1.15);
                (Vec3::new(1.75, 0.14, 0.55), Vec3::new(0.0, 0.40 + 0.98 * up, 0.0), 44.0)
            }
            Rank => {
                for k in 0..5 {
                    unit(k, Vec3::new(-0.55 * k as f32, 0.0, 0.72 - 0.86 * k as f32), 0.25, low(-14.0, 0.0));
                }
                (Vec3::new(3.3, 0.60, 1.20 - 0.8 * u), Vec3::new(0.0, 1.06, 0.02 - 0.55 * u), 38.0)
            }
            Back => {
                unit(0, Vec3::ZERO, std::f32::consts::PI - 0.25, Pose { head: [0.0, 62.0 * ease((t - 2.0) / 1.9) as f64, -4.0], ..HIP });
                (Vec3::new(2.3 - 0.35 * u, 1.10, 0.35), Vec3::new(0.0, 1.46, 0.0), 32.0)
            }
            Arm => {
                unit(0, Vec3::ZERO, 1.05, low(-12.0, 0.0));
                let up = ease(u * 1.1);
                (Vec3::new(1.55, 0.75 + 0.50 * up, 0.20), Vec3::new(0.0, 0.80 + 0.74 * up, 0.05), 32.0)
            }
            Pair => {
                // (It stands on something, so that it is the larger one by far.)
                unit(0, Vec3::new(-0.60, 0.62, -0.16), 0.06, low(-24.0 + 6.0 * u, 4.0));
                (Vec3::new(2.9 - 0.34 * u, 0.62, 0.22), Vec3::new(0.0, 1.38, -0.02), 36.0)
            }
            Side => {
                unit(0, Vec3::new(-0.62, 0.0, -0.30), 0.95, low(-10.0, 0.0));
                (Vec3::new(2.2, 1.12, -0.30 + 0.35 * u), Vec3::new(0.0, 1.40, -0.04), 30.0)
            }
            Eyes => (Vec3::new(1.95 - 0.28 * u, 1.19, 0.42 - 0.34 * u), Vec3::new(0.0, 1.24, 0.0), 24.0),
        };
        if let Some((m, p)) = set.man.get().filter(|_| shot.pilot()) {
            let (at, yaw, more) = match shot {
                Eyes => (Vec3::ZERO, 0.25, Vec3::new(0.0, 0.0, -13.0 + 11.0 * ease((t - 1.2) / 1.8))),
                Side => (Vec3::new(0.0, 0.0, 0.20), 1.02, Vec3::new(0.0, 4.0, -3.0)),
                _ => (Vec3::new(0.35, 0.0, 0.18), 0.05, Vec3::new(0.0, 0.0, -6.0)),
            };
            pieces.extend(p.held(m, at, yaw, 0, self.clock, more));
        }
        // (In the middle of what the menu leaves free. It never quite stands still.)
        let right = 2.0 * crate::menu::Menu::reach(size).1 / size.0 - 1.0;
        let right = 0.5 + 0.5 * right - 0.02;
        let sway = Vec3::new(0.0, 0.010 * (self.clock * 0.7).sin(), 0.014 * (self.clock * 0.43).cos());
        let far = (at - eye).length();
        let wide = size.0 / size.1.max(1.0);
        let side = (at - eye).normalize().cross(Vec3::Y).normalize();
        let half = far * (fov * 0.5f32).to_radians().tan();
        let off = side * -(half * wide * right);
        let view = View { eye: eye + off + sway, target: at + off, fov_y_deg: fov, near: 0.05, far: 40.0 };
        // The light behind them: their colour, as if through smoke.
        let (w, h) = size;
        let x = w * (0.5 + 0.5 * right);
        let breath = 0.85 + 0.15 * (self.clock * 0.6).sin();
        for (dx, dy, r, a) in [(0.01, 0.44, 0.44, 0.40), (0.10, 0.28, 0.26, 0.26), (-0.08, 0.68, 0.30, 0.22)] {
            let r = r * h;
            let dx = dx + 0.03 * (self.clock * 0.21 + dy * 9.0).sin();
            out.push(UiShape { soft: r * 1.1, ..UiShape::panel(x + dx * w - r * 0.6, dy * h - r * 0.6, r * 1.2, r * 1.2, r * 0.6, see(mix(color, [0; 3], 0.58), a * breath)) });
        }
        let mut i = stand::lit([w, h], view, [0; 3], pieces);
        i.through = true;
        // (Hard light from one side, their colour from behind; the rest is hardly there.)
        let front = matches!(shot, Eyes | Head);
        let edge = shot == Rank || shot == Back;
        i.key = Vec3::new(0.12, 0.35, if front { 0.93 } else { -0.93 }).normalize();
        i.rim = Vec3::new(-0.55, 0.55, if front { -0.63 } else { 0.63 }).normalize();
        let own = mix(color, [255; 3], 0.12).map(|c| (c as f32 / 255.0).powf(2.2));
        i.real = Some(Real {
            key: if edge { [0.80, 0.86, 1.05] } else { [1.30, 1.28, 1.36] },
            soft: 0.02,
            sky: [0.075, 0.095, 0.190],
            ground: [0.035, 0.032, 0.060],
            rim: own.map(|c| c * 2.4 * breath),
            shine: 0.35,
            contrast: 1.02,
            saturation: 1.18,
            ..stand::real(at, if shot == Rank { 3.4 } else { 1.9 })
        });
        Some(i)
    }

    /// What lies over the picture: dust, the dark between two shots, and on the left so much of it that the menu is easy to
    /// read (`till`: how far that goes).
    fn over(&self, size: (f32, f32), till: f32, k: f32, out: &mut Out) {
        let (w, h) = size;
        for i in 0..44u32 {
            // (Each its own way up, over and over.)
            let of = |n: u32| ((i * 7919 + n * 104729) % 9973) as f32 / 9973.0;
            let life = (self.clock * (0.030 + 0.045 * of(1)) + of(2)).fract();
            let x = w * (0.42 + 0.60 * of(3)) + 40.0 * k * (self.clock * (0.2 + 0.3 * of(4)) + of(5) * 6.3).sin();
            let y = h * (1.05 - 1.12 * life);
            let d = (2.0 + 4.0 * of(6)).round() * k.max(0.5);
            let a = (life * std::f32::consts::PI).sin() * (0.15 + 0.45 * of(7));
            rect(out, x.round(), y.round(), d, d, see(if i % 7 == 0 { LIT } else { BONE }, a));
        }
        // (Darker towards the upper and the lower edge.)
        for y in [-h, h] {
            out.push(UiShape { soft: h * 0.5, ..UiShape::panel(-w, y - h * 0.02, w * 3.0, h * 1.04, 0.0, see(INK, 0.85)) });
        }
        let dark = 1.0 - ease(self.show);
        if dark > 0.0 {
            rect(out, 0.0, 0.0, w, h, see(INK, dark));
        }
        let soft = (w - till) * 0.75;
        out.push(UiShape { soft, ..UiShape::panel(-w, -h, w + till, 3.0 * h, 0.0, see(INK, 1.0)) });
        rect(out, 0.0, 0.0, till * 0.80, h, see(INK, 0.55));
    }

    /// All of it: what goes before the menu's own shapes.
    pub fn draw(&self, size: (f32, f32), out: &mut Out, insets: &mut Vec<Inset>) {
        rect(out, 0.0, 0.0, size.0, size.1, see(INK, 1.0));
        if let Some(i) = self.picture(size, out) {
            insets.push(i);
            out.push(UiShape { picture: insets.len() as u32, ..UiShape::panel(0.0, 0.0, size.0, size.1, 0.0, [255; 4]) });
        }
        let (k, till) = crate::menu::Menu::reach(size);
        self.over(size, till, k, out);
        self.names(size, k, out);
    }

    /// Who that is, small in a corner.
    fn names(&self, size: (f32, f32), k: f32, out: &mut Out) {
        let (c, number) = self.who();
        let a = ease(self.show * 1.4 - 0.4) * ease((self.t - 0.6) / 0.5);
        let (x, y) = (size.0 - 58.0 * k, size.1 - 128.0 * k);
        let name = Face::Wide.at(16.0 * k);
        let long = kit::wide(name, &CLUBS[c].name).max(150.0 * k) + 40.0 * k;
        rect(out, x - long, y - 26.0 * k, long, 58.0 * k, see(INK, 0.72 * a));
        rect(out, x - 5.0 * k, y - 18.0 * k, 5.0 * k, 42.0 * k, see(margins::brand::hues(c)[0], a));
        kit::right(out, name, &CLUBS[c].name, x - 18.0 * k, y - 8.0 * k, see(BONE, a));
        kit::right(out, Face::Mono.at(12.0 * k), &format!("{} / {number:02}", if Self::shot(self.n) == Eyes { "PILOT" } else { "AGON UNIT" }), x - 18.0 * k, y + 15.0 * k, see(DIM, a));
    }
}
