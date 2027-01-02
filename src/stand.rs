//! What stands in the large live pictures behind some screens: models made beside the window's own thread and handed to the
//! graphics card once they are there, each in a place of its own that the next one takes over. Nothing has to be compiled
//! for them, and only what has changed is made anew.

use glam::{Quat, Vec3};
use margins::coats::Tag;
use margins::crew::{self, Figure, Look, Stance, Suit};
use margins::faces::{self, Face};
use margins::forge::{self, Kit, Paint, Pose, Spec};
use margins::unit::{self, Bent, Shape, Unit};
use margins::wear::{ZONES, a_leg, an_arm};
use russet_render::inset::{Inset, Lamp, Model, Piece, Real};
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

/// And two or three more for whatever this very picture needs: they never stand behind something that is being made.
static QUICK: LazyLock<rayon::ThreadPool> = LazyLock::new(|| {
    let n = std::thread::available_parallelism().map_or(2, |n| n.get() / 3).clamp(2, 4);
    rayon::ThreadPoolBuilder::new().num_threads(n).thread_name(|i| format!("bends{i}")).build().expect("threads")
});
pub fn quick() -> &'static rayon::ThreadPool {
    &QUICK
}

/// A number for whatever tells two things apart.
pub fn key(t: impl std::fmt::Debug) -> u64 {
    format!("{t:?}").bytes().fold(0xcbf2_9ce4_8422_2325u64, |h, b| (h ^ b as u64).wrapping_mul(0x100_0000_01b3)).max(1)
}

/// How often something is tried that doesn't come.
const TRIES: u32 = 3;

/// A place for one model at a time.
pub struct Slot<T> {
    model: Option<u32>,
    has: u64,
    asked: u64,
    pub what: Option<T>,
    coming: Option<(u64, Receiver<(Model, T)>)>,
    /// Made, but the graphics card hasn't room for it yet.
    waits: Option<(u64, Model, T)>,
    /// What couldn't be made, and how often that was tried.
    fails: (u64, u32),
}

impl<T> Default for Slot<T> {
    fn default() -> Self {
        Slot { model: None, has: 0, asked: 0, what: None, coming: None, waits: None, fails: (0, 0) }
    }
}

impl<T: Send + 'static> Slot<T> {
    /// This is to stand here. What is there already stays until the new one is.
    pub fn ask(&mut self, key: u64, make: impl FnOnce() -> (Model, T) + Send + 'static) {
        self.asked = key;
        if self.has == key || self.coming.is_some() || self.waits.is_some() || self.fails.0 == key && self.fails.1 >= TRIES {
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
                    (self.fails, self.coming) = ((*k, if self.fails.0 == *k { self.fails.1 + 1 } else { 1 }), None);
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

    /// One that has this already, without any graphics card.
    #[cfg(test)]
    pub fn with(what: T) -> Slot<T> {
        Slot { model: Some(0), has: 0, asked: 0, what: Some(what), coming: None, waits: None, fails: (0, 0) }
    }
    /// What was asked for last (0: nothing yet), and whether that is still on its way.
    pub fn asked(&self) -> u64 {
        self.asked
    }
    pub fn busy(&self) -> bool {
        self.coming.is_some() || self.waits.is_some()
    }

    /// What was asked for last is what stands here.
    pub fn there(&self) -> bool {
        (self.has == self.asked || self.given_up()) && self.model.is_some()
    }
    fn given_up(&self) -> bool {
        self.fails.0 == self.asked && self.fails.1 >= TRIES
    }
    /// Nothing more comes: it stands here, or it can't be made, or nobody has asked for anything.
    pub fn settled(&self) -> bool {
        self.asked == 0 || self.there() || self.given_up()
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
    pub worn: [f32; ZONES],
    /// How high its hips are when it sits on the ground.
    sits: f32,
    /// Where its parts ([`margins::coats::PARTS`]) are: which, on which bone, its lowest and its highest corner at rest.
    pub boxes: Vec<(usize, usize, Vec3, Vec3)>,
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

/// How worn somebody's unit is as it shows: in steps, so that a day of repairs isn't another picture.
pub fn steps(worn: &[f32; ZONES]) -> [f32; ZONES] {
    worn.map(|w| if w >= 1.0 { 1.0 } else { (w * 16.0).floor() / 16.0 })
}

/// A robot in its paint. `dot`: how fine (m).
pub fn bot(spec: Spec, paint: &Paint, tag: impl Into<Tag>, dot: f32) -> (Model, Bot) {
    bot_with(spec, paint, tag, [dot; 2])
}
/// The same as it came back from its last game: what is worn shows it, and what is broken hangs ([`Bot::stands`]).
pub fn bot_worn(spec: Spec, paint: &Paint, tag: impl Into<Tag>, dot: f32, worn: [f32; ZONES]) -> (Model, Bot) {
    let s = shape(spec, [dot; 2]);
    let m = s.1.painted(paint, tag, &worn);
    let sits = if margins::wear::done_for(&worn) { sits(&s.1.unit, &m) } else { 0.0 };
    (m, Bot { unit: s.1.unit.clone(), kit: s.0.clone(), worn, sits, boxes: s.1.boxes() })
}
/// How high the hips of a unit are that sits, with nothing of it below the ground.
fn sits(u: &Unit, m: &Model) -> f32 {
    let p = u.places(&crate::acting::slumped(true, 0.0), Vec3::ZERO, Quat::IDENTITY);
    let low = (0..15).flat_map(|i| {
        let ([from, n], at, (p, q)) = (u.part[i], u.at[i], p[i]);
        (from..from + n).map(move |k| (p + q * (Vec3::from(m.points[m.idx[k as usize] as usize].pos) - at)).y)
    }).fold(9.0f32, f32::min);
    u.at[0].y - low
}
impl Bot {
    /// One whose shape and picture somebody else has made.
    pub fn made(unit: Unit, kit: Arc<Kit>, worn: [f32; ZONES], m: &Model) -> Bot {
        let sits = if margins::wear::done_for(&worn) { sits(&unit, m) } else { 0.0 };
        Bot { unit, kit, worn, sits, boxes: Vec::new() }
    }

    /// The lowest and the highest corner of those of its bones, about, when they are at these places.
    pub fn reach(&self, places: &[(Vec3, Quat); 15], on: impl Fn(usize) -> bool) -> (Vec3, Vec3) {
        self.boxes.iter().filter(|b| on(b.1)).fold((Vec3::MAX, Vec3::MIN), |(lo, hi), (_, i, a, b)| {
            let (p, q) = places[*i];
            (0..8).fold((lo, hi), |(lo, hi), k| {
                let c = Vec3::new(if k & 1 == 0 { a.x } else { b.x }, if k & 2 == 0 { a.y } else { b.y }, if k & 4 == 0 { a.z } else { b.z });
                let c = p + q * (c - self.unit.at[*i]);
                (lo.min(c), hi.max(c))
            })
        })
    }

    /// Where its parts are when it stands like this at `root`, turned by `turn`, as far as it still can: a broken arm hangs,
    /// a broken leg doesn't carry, and whoever has no head left or no leg to stand on sits there.
    pub fn stands(&self, pose: &Pose, clock: f32, root: Vec3, turn: Quat) -> [(Vec3, Quat); 15] {
        let broken = |z: usize| self.worn[z] >= 1.0;
        let (b, root) = if margins::wear::done_for(&self.worn) {
            let mut b = crate::acting::slumped(true, clock);
            // (Now and then something still goes through it.)
            let jolt = if (clock * 0.23).fract() < 0.035 { (clock * 61.0).sin() * 5.0 } else { 0.0 };
            b.turn[2] = b.turn[2] * Quat::from_rotation_z((jolt - 6.0).to_radians()) * Quat::from_rotation_y((jolt * 1.4).to_radians());
            (b, root + Vec3::Y * (self.sits - self.unit.at[0].y))
        } else {
            (Bent::posed(&self.kit, pose, clock), root)
        };
        let mut b = b;
        for side in 0..2 {
            let s = [1.0f32, -1.0][side];
            // (Each swings a little after the one it hangs on.)
            let sways = |hz: f32, late: f32| ((clock * hz - late).sin() * 2.6).to_radians();
            if broken(an_arm(side)) {
                let (arm, fore) = (3 + side * 3, 4 + side * 3);
                let along = |a: usize, b: usize| (self.unit.at[b] - self.unit.at[a]).normalize_or(Vec3::NEG_Y);
                let hangs = |late: f32, out: f32| Vec3::new(sways(1.3, late), -1.0, s * (out + sways(0.9, late))).normalize();
                let above = b.turn[0] * b.turn[1];
                let q = Quat::from_rotation_arc(along(arm, fore), hangs(0.0, 0.10));
                b.turn[arm] = above.inverse() * q;
                let r = Quat::from_rotation_arc(along(fore, fore + 1), hangs(0.7, 0.02));
                b.turn[fore] = q.inverse() * r;
                b.turn[fore + 1] = Quat::from_rotation_z((14.0f32).to_radians());
            }
            if broken(a_leg(side)) && !margins::wear::done_for(&self.worn) {
                // (Its knee gives way, and its foot hangs.)
                let hip = 9 + side * 3;
                b.turn[hip] = Quat::from_rotation_z((24.0f32).to_radians() + sways(0.8, 0.0) * 0.5) * Quat::from_rotation_x((-s * 4.0).to_radians());
                b.turn[hip + 1] = Quat::from_rotation_z((-57.0f32).to_radians() + sways(1.1, 0.5));
                b.turn[hip + 2] = Quat::from_rotation_z((-24.0f32).to_radians()) * Quat::from_rotation_x((s * 10.0).to_radians());
                // (All of it leans over the one that still holds.)
                b.turn[1] = b.turn[1] * Quat::from_rotation_x((s * 5.0).to_radians());
            }
        }
        self.unit.places(&b, root, turn)
    }
}
/// The same, its head as fine as the second.
pub fn bot_with(spec: Spec, paint: &Paint, tag: impl Into<Tag>, dots: [f32; 2]) -> (Model, Bot) {
    let s = shape(spec, dots);
    (s.1.painted(paint, tag, &[0.0; ZONES]), Bot { unit: s.1.unit.clone(), kit: s.0.clone(), worn: [0.0; ZONES], sits: 0.0, boxes: s.1.boxes() })
}

// ---- Pilots ----
/// Which triangles of a pilot are what.
pub struct Man {
    f: Figure,
    /// How much it trembles with each of its faces.
    shakes: Vec<f32>,
    /// Where its head begins with all that hangs down from it, and how high that is; how its (first) face has it held.
    high: (f32, f32),
    own: [f32; 4],
}

/// From where to where a head goes with its hair, but no further down than to the chest.
fn high(f: &Figure, m: &Model) -> (f32, f32) {
    let y = |k: u32| m.points[m.idx[k as usize] as usize].pos[1];
    let (lo, hi) = (f.skull[0]..f.skull[0] + f.skull[1]).step_by(3).fold((9.0f32, -9.0f32), |(a, b), k| (a.min(y(k)), b.max(y(k))));
    let lo = lo.max(f.neck.y - 0.46);
    (lo, (hi - lo).max(0.1))
}

/// Where somebody's head goes who trembles so much ([`Face::shake`]): only from where it really shows.
pub fn shivers(shake: f32, t: f32) -> Vec3 {
    let k = (shake - 1.0).max(0.0) * 0.0022;
    Vec3::new(0.0, (t * 71.0).sin() * k, (t * 53.0).sin() * k * 1.4)
}

/// A pilot who stands as their temper has them, with the face for each of these slots (eight at most), and the same with
/// their eyes shut.
pub fn man(look: &Look, suit: &Suit, temper: u32, club: usize, slots: &[usize]) -> (Model, Man) {
    posed(look, suit, temper, club, slots, crew::stands(look, temper))
}

/// The same, standing in another way.
pub fn posed(look: &Look, suit: &Suit, temper: u32, club: usize, slots: &[usize], stance: usize) -> (Model, Man) {
    let own = faces::theirs(&look.faces, temper);
    let list: Vec<(Face, bool)> = slots.iter().flat_map(|s| [(own[*s % own.len()], false), (own[*s % own.len()], true)]).collect();
    let shakes = slots.iter().map(|s| own[*s % own.len()].shake).collect();
    let (mut f, image) = rayon::join(|| crew::build(look, suit, Stance::Stands(stance)), || crew::picture(look, &list, club, 320));
    let m = std::mem::take(&mut f.clay).model(Some(image));
    let high = high(&f, &m);
    (m, Man { f, shakes, high, own: [0.0; 4] })
}

/// Only the head of somebody who moves ([`margins::actor`]), with these faces (eight at most), each with their eyes shut too.
pub fn head(look: &Look, suit: &Suit, club: usize, own: &[Face], fine: usize) -> (Model, Man) {
    let list: Vec<(Face, bool)> = own.iter().flat_map(|f| [(*f, false), (*f, true)]).collect();
    let (mut f, image) = rayon::join(|| crew::build(look, suit, Stance::Stands(0)), || crew::picture(look, &list, club, fine));
    let m = std::mem::take(&mut f.clay).model(Some(image));
    let high = high(&f, &m);
    (m, Man { f, shakes: Vec::new(), high, own: own.first().map_or([0.0; 4], |f| [f.nod, f.turn, f.roll, f.shake]) })
}

impl Man {
    /// Their head alone: where the neck is, how it is turned, and which face; `shut`: their eyes are.
    pub fn on(&self, model: u32, neck: Vec3, turn: Quat, face: usize, shut: bool) -> [Piece; 2] {
        let base = Piece { model, at: neck - turn * self.f.neck, turn, ..Default::default() };
        let cell = if face < 8 { face * 2 } else { 17 } + shut as usize;
        let c = [(cell % 4) as f32 * 0.25, (cell / 4) as f32 * 0.2];
        [Piece { part: self.f.skull, shine: HAIR, ..base }, Piece { part: self.f.face, cells: [c, c], facing: 0.10, shine: CLOTH, ..base }]
    }
    /// How far down its hair hangs (at the most to the chest), and how high the head is from there.
    pub fn reach(&self) -> (f32, f32) {
        self.high
    }
    /// The head by itself, held as its face has it, turned by `yaw`.
    pub fn shown(&self, model: u32, yaw: f32, t: f32) -> [Piece; 2] {
        let h = self.own;
        let much = h[3] * 0.8;
        let turn = Quat::from_rotation_y(yaw + h[1].to_radians()) * Quat::from_rotation_z((much * (t * 39.0).sin() - h[0]).to_radians()) * Quat::from_rotation_x((h[2] + much * (t * 47.0).sin()).to_radians());
        self.on(model, Vec3::new(0.0, self.f.neck.y, 0.0) + shivers(h[3], t), turn, 0, false)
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
        let shake = self.shakes.get(face % 8).copied().unwrap_or(0.0);
        let much = shake * 0.8;
        let head = Quat::from_rotation_y((h.y + 2.4 * sin(t * 0.47) + 1.2 * sin(t * 1.13)).to_radians()) * Quat::from_rotation_z((h.z + 1.0 * sin(t * 1.5) + much * sin(t * 39.0)).to_radians()) * Quat::from_rotation_x((h.x + 0.9 * sin(t * 0.73) + much * sin(t * 47.0)).to_radians());
        let on = Piece { at: at + q * (f.neck - head * f.neck + shivers(shake, t)), turn: q * head, ..base };
        let cell = face % 8 * 2 + (t % 4.1 < 0.12) as usize;
        let c = [(cell % 4) as f32 * 0.25, (cell / 4) as f32 * 0.2];
        [Piece { part: f.body, shine: CLOTH, ..base }, Piece { part: f.skull, shine: HAIR, ..on }, Piece { part: f.face, cells: [c, c], facing: 0.10, shine: CLOTH, ..on }]
    }
}

// ---- The picture ----
/// So many times as fine as it shows: enough for clean edges, and no more dots than a large screen has by itself.
fn fine(size: [f32; 2]) -> f32 {
    (3400.0 / size[1].max(1.0)).clamp(1.0, 2.0)
}

/// The light of a large picture: a warm lamp from the right with soft shadows, the cool of the room round it. Its shadows
/// go so far round `mid`.
pub fn real(mid: Vec3, reach: f32) -> Real {
    Real {
        key: [1.55, 1.42, 1.24],
        soft: 0.035,
        sky: [0.36, 0.41, 0.62],
        ground: [0.18, 0.15, 0.17],
        rim: [0.55, 0.62, 0.85],
        mid, reach,
        contrast: 1.0,
        saturation: 1.16,
        deep: DEEP,
        ..Default::default()
    }
}

/// What is left in the dark: a deep blue, as outside ([`crate::light`]).
pub const DEEP: [f32; 3] = [0.014, 0.016, 0.022];
/// How much cloth, skin and hair shine, of what metal does.
pub const CLOTH: f32 = 0.10;
pub const HAIR: f32 = 0.45;

/// The same, but only so far round one way (degrees): its light shows in the air.
pub fn spot(at: Vec3, to: Vec3, wide: f32, reach: f32, c: [u8; 3], by: f32) -> Lamp {
    Lamp { to: (to - at).normalize_or(Vec3::NEG_Y), cone: wide.to_radians().cos(), ..lamp(at, reach, c, by) }
}

/// What lights a scene, whoever's it is: plain light, a touch of white. A club's own colour is only ever an accent in it.
pub const PLAIN: [u8; 3] = [244, 246, 250];
/// That light with so much (0 to 1) of somebody's colour in it.
pub fn tinted(c: [u8; 3], by: f32) -> [u8; 3] {
    margins::clay::mix(PLAIN, c, by)
}

/// A lamp of this colour, so strong.
pub fn lamp(at: Vec3, reach: f32, c: [u8; 3], by: f32) -> Lamp {
    Lamp { at, reach, color: c.map(|c| (c as f32 / 255.0).powf(2.2) * by), ..Default::default() }
}

/// A large picture in the light of [`real`]; `back` is behind everything.
pub fn lit(size: [f32; 2], view: View, back: [u8; 3], pieces: Vec<Piece>) -> Inset {
    Inset {
        size, view, pieces,
        fine: fine(size),
        back: back.map(|c| c as f32 / 255.0),
        key: Vec3::new(0.72, 0.52, 0.46),
        rim: Vec3::new(-0.62, 0.50, -0.60),
        ink_wide: 0.0,
        real: Some(real(Vec3::new(0.0, 1.0, 0.0), 2.6)),
        ..Default::default()
    }
}

/// Puts a picture behind everything there is.
pub fn behind(shapes: &mut Vec<UiShape>, insets: &mut Vec<Inset>, i: Inset) {
    let size = i.size;
    insets.push(i);
    shapes.insert(0, UiShape { picture: insets.len() as u32, ..UiShape::panel(0.0, 0.0, size[0], size[1], 0.0, [255; 4]) });
}

#[cfg(test)]
mod tests {
    use super::*;
    use margins::forge::{POISE, SHOWN};

    /// What is broken hangs or gives way, what isn't stays as it was, and nothing goes through the floor.
    #[test]
    fn a_broken_unit_shows_it() {
        for make in 0..forge::MAKES.len() as u8 {
            let spec = Spec::whole(make, make);
            let kit = forge::build(spec);
            let s = unit::shape(&kit, [0.03; 2]);
            let whole = s.painted(&Paint::club(3, false), 12, &[0.0; ZONES]);
            let mut worn = [0.0; ZONES];
            worn[an_arm(0)] = 1.0;
            worn[a_leg(1)] = 1.0;
            let m = s.painted(&Paint::club(3, false), 12, &worn);
            assert!(whole.image.as_ref().unwrap().2 != m.image.as_ref().unwrap().2 && whole.points.len() == m.points.len());
            let [sound, bot, gone] = [[0.0; ZONES], worn, [0.0, 0.0, 0.0, 0.0, 1.0, 1.0]].map(|w| bot_worn(spec, &Paint::club(3, false), 12, 0.03, w).1);
            for pose in [&SHOWN, &POISE] {
                for t in [0.0, 1.1, 2.9] {
                    let [a, b, c] = [&sound, &bot, &gone].map(|b| b.stands(pose, t, Vec3::ZERO, Quat::IDENTITY));
                    // (The upper arm, the lower one and the hand, one under the other.)
                    let down = |p: &[(Vec3, Quat); 15], i: usize| (p[i + 1].0 - p[i].0).normalize().y;
                    assert!(down(&b, 3) < -0.97 && down(&b, 4) < -0.97, "{make}: {} {}", down(&b, 3), down(&b, 4));
                    assert!((9..12).all(|i| a[i].0.distance(b[i].0) < 1e-4) && b[14].0.y > a[14].0.y + 0.02);
                    assert!(c[0].0.y < 0.36 && c[2].0.y < a[2].0.y * 0.62);
                    for p in [&b, &c] {
                        let low = (0..15).flat_map(|i| {
                            let [from, n] = s.unit.part[i];
                            let (m, at, (p, q)) = (&m, s.unit.at[i], p[i]);
                            (from..from + n).map(move |k| (p + q * (Vec3::from(m.points[m.idx[k as usize] as usize].pos) - at)).y)
                        }).fold(9.0f32, f32::min);
                        assert!(low > -0.05, "{make}: its lowest point is at {low}");
                    }
                }
            }
        }
        assert!(steps(&[0.999, 1.0, 0.0, 0.01, 0.5, 0.2]) == [0.9375, 1.0, 0.0, 0.0, 0.5, 0.1875]);
    }
}
