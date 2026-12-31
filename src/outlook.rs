//! What a pilot's dome shows: the field as it is just now, seen by their own unit. For the small pictures of pilots it is
//! one more eye in the unit's head that looks where the picture looks ([`Outlook::pane`]); for the pilot bay five of them,
//! which see all round ([`Round`]).

use crate::eye::limb;
use glam::Vec3;
use margins::play::Play;
use margins::{Athlete, body};
use russet_core::components::{Name, Transform};
use russet_core::doll::Limb;
use russet_ecs::{Entity, World};
use russet_render::inset::Window;
use russet_render::{Board, View};
use std::cell::RefCell;

/// How many small pictures at a time look out, and how many pixels each has.
pub const PANES: usize = 3;
const PANE: [u32; 2] = [416, 368];
/// Which of the renderer's boards theirs begin with: after what the stadium shows itself.
const FIRST: u32 = crate::bowl::BOARDS.len() as u32;
/// Pixels across a quarter of the way round.
const QUARTER: u32 = 440;
const FAR: f32 = crate::lens::FAR;

/// Where a unit's eyes are, and which way it is turned (radians, from +x towards +z).
#[derive(Clone, Copy, Debug)]
pub struct Eyes {
    pub at: Vec3,
    pub yaw: f32,
    /// Whose they are: which of the two clubs.
    pub club: u32,
}

#[derive(Default)]
pub struct Outlook {
    there: Vec<(String, Eyes)>,
    panes: RefCell<Vec<Board>>,
}

/// Where everybody on the field has their eyes, by name.
pub fn all(w: &World, p: &Play) -> Vec<(String, Eyes)> {
    w.query_ref::<(Entity, &Athlete, &Name)>().filter_map(|(e, a, n)| {
        let who = [e.index, e.generation];
        let (at, _) = limb(w, who, body::HEAD)?;
        let q = w.query_ref::<(&Limb, &Transform)>().find(|(l, _)| l.of == who && l.limb == body::HEAD as u32)?.1.rot;
        Some((n.0.clone(), Eyes { at, yaw: crate::lens::yaw_of(q * Vec3::X), club: margins::wear::club(p, a) as u32 }))
    }).collect()
}

impl Outlook {
    /// Everybody is where they are now; nobody looks out yet.
    pub fn looks(&mut self, w: &World, p: &Play) {
        self.there = if w.query_ref::<&crate::bowl::Bowl>().next().is_some() && crate::settings::on(crate::settings::Is::Cameras) { all(w, p) } else { Vec::new() };
        self.panes.borrow_mut().clear();
    }

    /// The dome behind whoever sits in this unit, for a picture of so wide over high. (None: it isn't on the field.)
    pub fn pane(&self, name: &str, view: &View, aspect: f32) -> Option<Window> {
        let e = self.there.iter().find(|x| x.0 == name)?.1;
        let mut panes = self.panes.borrow_mut();
        if panes.len() >= PANES {
            return None;
        }
        let d = (view.target - view.eye).normalize_or(Vec3::NEG_X);
        let (s, c) = e.yaw.sin_cos();
        // (The picture looks down at them a little; out there it is the stands that are worth seeing.)
        let way = Vec3::new(d.x * c - d.z * s, d.y * 0.25 + 0.03, d.x * s + d.z * c);
        let flat = Vec3::new(way.x, 0.0, way.z).normalize_or_zero();
        let shape = PANE[0] as f32 / PANE[1] as f32;
        // (A little more than shows, for a frame that comes late.)
        let fov = 2.0 * ((view.fov_y_deg.to_radians() * 0.5).tan() * (aspect / shape).max(1.0) * 1.04).atan().to_degrees();
        // (Out of the head, past its own shoulders.)
        let eye = e.at + flat * 0.50 + Vec3::Y * 0.12;
        panes.push(Board { size: PANE, view: Some(View { eye, target: eye + way, fov_y_deg: fov, near: 0.25, far: FAR }), shapes: Vec::new() });
        Some(Window::out(FIRST + panes.len() as u32 - 1, view, aspect, fov, shape))
    }

    /// The boards all of that needs: always as many, so that they keep their places.
    pub fn boards(&self) -> Vec<Board> {
        let mut out = std::mem::take(&mut *self.panes.borrow_mut());
        out.resize_with(PANES, || Board { size: PANE, ..Default::default() });
        out
    }
}

/// All round two of them, one of each side, and which way the others of these sides are turned.
#[derive(Clone, Debug)]
pub struct Round {
    eyes: [Eyes; 2],
    yaws: [Vec<f32>; 2],
}

impl Round {
    /// `star`: whose eyes the first ones are, if they are on the field; else somebody's of that side.
    pub fn of(w: &World, p: &Play, star: Option<&str>, side: u32) -> Option<Round> {
        w.query_ref::<&crate::bowl::Bowl>().next()?;
        let all = all(w, p);
        let one = |club: u32| all.iter().find(|x| x.1.club == club).map(|x| x.1);
        let first = star.and_then(|s| all.iter().find(|x| x.0 == s)).map(|x| x.1);
        let club = first.map_or(side, |f| f.club);
        let eyes = [first.or(one(club))?, one(1 - club.min(1))?];
        let yaws = eyes.map(|e| all.iter().filter(|x| x.1.club == e.club).map(|x| x.1.yaw - e.yaw).collect());
        Some(Round { eyes, yaws })
    }

    /// The ten eyes, one after the other.
    pub fn boards(&self) -> Vec<Board> {
        self.eyes.iter().flat_map(|e| Window::round(e.at + Vec3::Y * 0.15, e.yaw, 0.5, FAR, QUARTER)).map(|(v, size)| Board { size, view: Some(v), shapes: Vec::new() }).collect()
    }

    /// Any view of the field there: the light is worked out round it.
    pub fn view(&self) -> View {
        let e = self.eyes[0].at + Vec3::new(-6.0, 4.0, 0.0);
        View { eye: e, target: self.eyes[0].at, fov_y_deg: 60.0, near: 0.3, far: FAR }
    }

    /// The dome of whoever sits in number `k` of the pods of their row (0: the first one's own club). `own`: it is the
    /// first one's.
    pub fn dome(&self, row: usize, k: usize, own: bool) -> Window {
        let y = &self.yaws[row];
        let turned = if own || y.is_empty() { 0.0 } else { y[k % y.len()] };
        // (As the dome's places lie in its image: `margins::pod::place`.)
        Window::Round { board: FIRST + 5 * row as u32, ways: [turned.to_degrees(), 360.0, 90.3, 283.2] }
    }
}
