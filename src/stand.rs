//! What stands in the large live pictures behind some screens: models made beside the window's own thread and handed to the
//! graphics card once they are there, each in a place of its own that the next one takes over. Nothing has to be compiled
//! for them, and only what has changed is made anew.

use glam::{Quat, Vec3};
use margins::crew::{self, Figure, Look, Stance, Suit};
use margins::faces::{self, Face};
use margins::forge::{self, Kit, Paint, Spec};
use margins::unit::{self, Shape, Unit};
use russet_render::inset::{Inset, Model, Piece};
use russet_render::{Renderer, UiShape, View};
use std::sync::mpsc::{Receiver, TryRecvError, channel};
use std::sync::{Arc, LazyLock, Mutex};

/// Hands of their own, so that a game that plays meanwhile never waits for them.
static HANDS: LazyLock<rayon::ThreadPool> = LazyLock::new(|| {
    let n = std::thread::available_parallelism().map_or(2, |n| n.get().saturating_sub(1)).clamp(1, 8);
    rayon::ThreadPoolBuilder::new().num_threads(n).thread_name(|i| format!("stand{i}")).build().expect("threads")
});

/// Those hands, for whoever has something for them at once.
pub fn hands() -> &'static rayon::ThreadPool {
    &HANDS
}

/// A number for whatever tells two things apart.
pub fn key(t: impl std::fmt::Debug) -> u64 {
    format!("{t:?}").bytes().fold(0xcbf2_9ce4_8422_2325u64, |h, b| (h ^ b as u64).wrapping_mul(0x100_0000_01b3)).max(1)
}

/// A place for one model at a time.
pub struct Slot<T> {
    model: Option<u32>,
    has: u64,
    asked: u64,
    pub what: Option<T>,
    coming: Option<(u64, Receiver<(Model, T)>)>,
    /// Made, but the graphics card hasn't room for it yet.
    waits: Option<(u64, Model, T)>,
}

impl<T> Default for Slot<T> {
    fn default() -> Self {
        Slot { model: None, has: 0, asked: 0, what: None, coming: None, waits: None }
    }
}

impl<T: Send + 'static> Slot<T> {
    /// This is to stand here. What is there already stays until the new one is.
    pub fn ask(&mut self, key: u64, make: impl FnOnce() -> (Model, T) + Send + 'static) {
        self.asked = key;
        if self.has == key || self.coming.is_some() || self.waits.is_some() {
            return;
        }
        let (to, r) = channel();
        HANDS.spawn(move || drop(to.send(make())));
        self.coming = Some((key, r));
    }

    /// Hands it over once it is there (`all`: waits for it). Whether something new is there.
    pub fn take(&mut self, r: &mut Renderer, all: bool) -> bool {
        if let Some((k, c)) = &self.coming {
            let got = if all { c.recv().map_err(|_| TryRecvError::Disconnected) } else { c.try_recv() };
            match got {
                Ok((m, t)) => (self.waits, self.coming) = (Some((*k, m, t)), None),
                Err(TryRecvError::Disconnected) => {
                    eprintln!("[margins] something could not be made");
                    (self.has, self.coming) = (*k, None);
                }
                Err(TryRecvError::Empty) => {}
            }
        }
        let Some((k, m, t)) = self.waits.take() else { return false };
        let there = match self.model {
            None => {
                self.model = r.add_model(&m);
                self.model.is_some()
            }
            Some(old) => r.swap_model(old, &m),
        };
        if there {
            (self.has, self.what) = (k, Some(t));
        } else {
            self.waits = Some((k, m, t));
        }
        there
    }

    /// What was asked for last is what stands here.
    pub fn there(&self) -> bool {
        self.has == self.asked && self.model.is_some()
    }
    pub fn get(&self) -> Option<(u32, &T)> {
        self.model.zip(self.what.as_ref())
    }
}

// ---- Robots ----
/// A robot that stands or runs somewhere: its joints, its parts, and what a pose is worked out from.
pub struct Bot {
    pub unit: Unit,
    pub kit: Arc<Kit>,
}

/// Those shapes that were made lately: another colour needs no new one.
static SHAPES: Mutex<Vec<(Spec, [u32; 2], Arc<(Arc<Kit>, Shape)>)>> = Mutex::new(Vec::new());

fn shape(spec: Spec, dots: [f32; 2]) -> Arc<(Arc<Kit>, Shape)> {
    let fine = dots.map(|d| (d * 1e5) as u32);
    if let Some(x) = SHAPES.lock().unwrap().iter().find(|x| (x.0, x.1) == (spec, fine)) {
        return x.2.clone();
    }
    let kit = forge::build(spec);
    let s = unit::shape(&kit, dots);
    let new = Arc::new((Arc::new(kit), s));
    let mut all = SHAPES.lock().unwrap();
    if all.len() > 80 {
        all.remove(0);
    }
    all.push((spec, fine, new.clone()));
    new
}

/// A robot in its paint. `dot`: how fine (m).
pub fn bot(spec: Spec, paint: &Paint, number: u32, dot: f32) -> (Model, Bot) {
    bot_with(spec, paint, number, [dot; 2])
}
/// The same, its head as fine as the second.
pub fn bot_with(spec: Spec, paint: &Paint, number: u32, dots: [f32; 2]) -> (Model, Bot) {
    let s = shape(spec, dots);
    (s.1.painted(paint, number), Bot { unit: s.1.unit.clone(), kit: s.0.clone() })
}

// ---- Pilots ----
/// Which triangles of a pilot are what.
pub struct Man {
    f: Figure,
}

/// A pilot who stands as their temper has them, with the face for each of these slots (eight at most), and the same with
/// their eyes shut.
pub fn man(look: &Look, suit: &Suit, temper: u32, club: usize, slots: &[usize]) -> (Model, Man) {
    posed(look, suit, temper, club, slots, temper as usize % 4)
}

/// The same, standing in another way.
pub fn posed(look: &Look, suit: &Suit, temper: u32, club: usize, slots: &[usize], stance: usize) -> (Model, Man) {
    let own = faces::set(temper);
    let list: Vec<(Face, bool)> = slots.iter().flat_map(|s| [(own[*s % own.len()], false), (own[*s % own.len()], true)]).collect();
    let (mut f, image) = rayon::join(|| crew::build(look, suit, Stance::Stands(stance)), || crew::picture(look, &list, club, 320));
    let m = std::mem::take(&mut f.clay).model(Some(image));
    (m, Man { f })
}

/// Only the head of somebody who moves ([`margins::actor`]), with these faces (eight at most), each with their eyes shut too.
pub fn head(look: &Look, suit: &Suit, club: usize, own: &[Face]) -> (Model, Man) {
    let list: Vec<(Face, bool)> = own.iter().flat_map(|f| [(*f, false), (*f, true)]).collect();
    let (mut f, image) = rayon::join(|| crew::build(look, suit, Stance::Stands(0)), || crew::picture(look, &list, club, 320));
    let m = std::mem::take(&mut f.clay).model(Some(image));
    (m, Man { f })
}

impl Man {
    /// Their head alone: where the neck is, how it is turned, and which face; `shut`: their eyes are.
    pub fn on(&self, model: u32, neck: Vec3, turn: Quat, face: usize, shut: bool) -> [Piece; 2] {
        let base = Piece { model, at: neck - turn * self.f.neck, turn, ..Default::default() };
        let cell = if face < 8 { face * 2 } else { 17 } + shut as usize;
        let c = [(cell % 4) as f32 * 0.25, (cell / 4) as f32 * 0.2];
        [Piece { part: self.f.skull, ..base }, Piece { part: self.f.face, cells: [c, c], facing: 0.10, ..base }]
    }
    /// Standing at `at`, turned by `yaw` (radians), alive: they breathe, look about a little and blink. `face`: which of
    /// those they were made with.
    pub fn pieces(&self, model: u32, at: Vec3, yaw: f32, face: usize, clock: f32) -> [Piece; 3] {
        self.held(model, at, yaw, face, clock, Vec3::ZERO)
    }
    /// The same, the head turned further by so much (degrees: leans, turns, tips back).
    pub fn held(&self, model: u32, at: Vec3, yaw: f32, face: usize, clock: f32, more: Vec3) -> [Piece; 3] {
        let (f, t) = (&self.f, clock);
        let q = Quat::from_rotation_y(yaw);
        let base = Piece { model, at, turn: q, ..Default::default() };
        let h = f.held + more;
        let sin = f32::sin;
        let head = Quat::from_rotation_y((h.y + 2.4 * sin(t * 0.47) + 1.2 * sin(t * 1.13)).to_radians()) * Quat::from_rotation_z((h.z + 1.0 * sin(t * 1.5)).to_radians()) * Quat::from_rotation_x((h.x + 0.9 * sin(t * 0.73)).to_radians());
        let on = Piece { at: at + q * (f.neck - head * f.neck), turn: q * head, ..base };
        let cell = face % 8 * 2 + (t % 4.1 < 0.12) as usize;
        let c = [(cell % 4) as f32 * 0.25, (cell / 4) as f32 * 0.2];
        [Piece { part: f.body, ..base }, Piece { part: f.skull, ..on }, Piece { part: f.face, cells: [c, c], facing: 0.10, ..on }]
    }
}

// ---- The picture ----
/// So many times as fine as it shows: enough for clean edges, and no more dots than a large screen has by itself.
fn fine(size: [f32; 2]) -> f32 {
    (3400.0 / size[1].max(1.0)).clamp(1.0, 2.0)
}

/// A large picture in even light; `back` is behind everything.
pub fn lit(size: [f32; 2], view: View, back: [u8; 3], pieces: Vec<Piece>) -> Inset {
    Inset {
        size, view, pieces,
        fine: fine(size),
        back: back.map(|c| c as f32 / 255.0),
        key: Vec3::new(0.72, 0.52, 0.46),
        from: 0.02,
        dark: [0.74, 0.69, 0.84],
        rim_by: 0.0,
        ink: [0.075, 0.055, 0.11],
        ink_wide: 0.0026,
        ..Default::default()
    }
}

/// Puts a picture behind everything there is.
pub fn behind(shapes: &mut Vec<UiShape>, insets: &mut Vec<Inset>, i: Inset) {
    let size = i.size;
    insets.push(i);
    shapes.insert(0, UiShape { picture: insets.len() as u32, ..UiShape::panel(0.0, 0.0, size[0], size[1], 0.0, [255; 4]) });
}
