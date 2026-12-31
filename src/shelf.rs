//! What there is to choose from, as it would look: small live pictures of heads, bodies and units on the panels of a page.
//! All of them are one picture with everything in it side by side; what stands there is made beside the window's own thread
//! and kept for a while, so that going back to a page needs nothing new.

use crate::stand::{self, Bot, Man, Slot, key};
use glam::{Quat, Vec3};
use margins::coats::Tag;
use margins::crew::{Look, Suit};
use margins::forge::{Paint, SHOWN, Spec};
use russet_render::inset::{Inset, Piece};
use russet_render::{Renderer, View};
use std::collections::HashMap;

/// Marks the shape of the picture with all of them, until it has a number.
pub const SHELF_: u32 = 994;
/// So many are kept.
const KEEPS: usize = 96;
/// How high the place of one is in the picture (m), and how far whoever looks at them is away: so far that everything is
/// seen from straight ahead.
const HIGH: f32 = 0.5;
const FAR: f32 = 120.0;
/// How far everything is turned: a little to one side.
pub const YAW: f32 = 0.30;
/// So many are handed over in one frame.
const AT_ONCE: usize = 6;

/// What stands in one of the places.
#[derive(Clone, Debug)]
pub enum Want {
    /// Somebody's head, with the face for this feeling.
    Head { look: Look, suit: Suit, temper: u32, club: usize, mood: usize },
    /// All of somebody, standing like this.
    Body { look: Look, suit: Suit, temper: u32, club: usize, stance: usize },
    /// These bones of a unit (none: all of it), how fine its paint is (m), and how far it is turned.
    Unit { spec: Spec, paint: Paint, tag: Tag, bones: &'static [usize], dot: f32, yaw: f32 },
    /// A unit that celebrates like this.
    Party { spec: Spec, paint: Paint, tag: Tag, kind: u32 },
}

enum Made {
    Man(Man),
    Bot(Bot),
}

#[derive(Default)]
struct Bin {
    slot: Slot<Made>,
    used: u64,
}

struct Cell {
    /// Where it is on the screen (pixels).
    at: [f32; 4],
    want: Want,
    id: (u8, u16),
    lit: bool,
}

#[derive(Default)]
pub struct Shelf {
    bins: Vec<Bin>,
    cells: Vec<Cell>,
    /// What stood last in each place: it stays until there is something newer.
    old: HashMap<(u8, u16), usize>,
    frame: u64,
    clock: f32,
}

impl Want {
    /// What has to be made for it: some of them show the same thing in another way.
    fn key(&self) -> u64 {
        match self {
            Want::Party { spec, paint, tag, .. } => key((spec, paint, tag)),
            Want::Unit { spec, paint, tag, dot, .. } => key((spec, paint, tag, dot.to_bits())),
            w => key(w),
        }
    }
    fn make(self) -> (russet_render::inset::Model, Made) {
        match self {
            Want::Head { look, suit, temper, club, mood } => {
                let face = margins::faces::theirs(&look.faces, temper)[mood % 8];
                let (m, h) = stand::head(&look, &suit, club, &[face], 128);
                (m, Made::Man(h))
            }
            Want::Body { look, suit, temper, club, stance } => {
                let (m, h) = stand::posed(&look, &suit, temper, club, &[0], stance);
                (m, Made::Man(h))
            }
            Want::Unit { spec, paint, tag, dot, .. } => {
                let (m, b) = stand::bot(spec, &paint, tag, dot);
                (m, Made::Bot(b))
            }
            Want::Party { spec, paint, tag, .. } => {
                let (m, b) = stand::bot(spec, &paint, tag, 0.006);
                (m, Made::Bot(b))
            }
        }
    }
}

impl Shelf {
    /// A new page begins: nothing is on it yet.
    pub fn clears(&mut self) {
        self.cells.clear();
    }
    /// This is to be seen here (pixels). `id`: which choice of which list it is.
    pub fn shows(&mut self, at: [f32; 4], id: (u8, u16), want: Want, lit: bool) {
        self.cells.push(Cell { at, want, id, lit });
    }
    /// All the places together (pixels): that is how large the picture is.
    pub fn all(&self) -> Option<[f32; 4]> {
        let mut c = self.cells.iter().map(|c| c.at);
        let f = c.next()?;
        let b = c.fold([f[0], f[1], f[0] + f[2], f[1] + f[3]], |b, a| [b[0].min(a[0]), b[1].min(a[1]), b[2].max(a[0] + a[2]), b[3].max(a[1] + a[3])]);
        Some([b[0].floor(), b[1].floor(), (b[2] - b[0]).ceil(), (b[3] - b[1]).ceil()])
    }

    pub fn step(&mut self, dt: f32) {
        self.clock += dt;
    }

    /// Has made whatever isn't there yet, and hands over what has come in.
    pub fn take(&mut self, r: &mut Renderer, all: bool) {
        self.frame += 1;
        let keys: Vec<u64> = self.cells.iter().map(|c| c.want.key()).collect();
        // (What stands there now isn't given to anything else.)
        for (c, k) in self.cells.iter().zip(&keys) {
            if let Some(b) = self.bins.iter_mut().find(|b| b.slot.asked() == *k) {
                b.used = self.frame;
            }
            if let Some(b) = self.old.get(&c.id).and_then(|i| self.bins.get_mut(*i)) {
                b.used = self.frame;
            }
        }
        for (c, k) in self.cells.iter().zip(&keys) {
            if self.bins.iter().any(|b| b.slot.asked() == *k) {
                continue;
            }
            let free = self.bins.iter().enumerate().filter(|(_, b)| b.used < self.frame && !b.slot.busy()).min_by_key(|(_, b)| b.used).map(|x| x.0);
            let i = if self.bins.len() < KEEPS {
                self.bins.push(Bin::default());
                self.bins.len() - 1
            } else if let Some(i) = free {
                self.old.retain(|_, b| *b != i);
                i
            } else {
                continue;
            };
            let want = c.want.clone();
            self.bins[i].used = self.frame;
            self.bins[i].slot.ask(*k, move || want.make());
        }
        let mut n = 0;
        for b in &mut self.bins {
            if b.slot.busy() && (all || n < AT_ONCE) {
                n += b.slot.take(r, all) as usize;
            }
        }
        for (c, k) in self.cells.iter().zip(&keys) {
            if let Some(i) = self.bins.iter().position(|b| b.slot.asked() == *k && b.slot.there()) {
                self.old.insert(c.id, i);
            }
        }
    }

    /// The picture with all of them.
    pub fn picture(&self) -> Option<Inset> {
        let all = self.all()?;
        // (One of them says how large a pixel is; whatever stands in a place of another size is so much larger or smaller.)
        let u = HIGH / self.cells[0].at[3].max(1.0);
        let rows = { let mut y: Vec<i32> = self.cells.iter().map(|c| c.at[1] as i32).collect(); y.sort(); y.dedup(); y };
        let mut pieces = Vec::new();
        for c in &self.cells {
            let Some((m, made)) = self.old.get(&c.id).and_then(|i| self.bins[*i].slot.get()) else { continue };
            // (Each row stands a little before the one above it, so that nobody is in anybody's light.)
            let row = rows.iter().position(|y| *y == c.at[1] as i32).unwrap_or(0) as f32;
            let x = (row - 0.5 * rows.len() as f32) * 1.3;
            let k = (FAR - x) / FAR;
            let at = Vec3::new(x, (all[1] + all[3] * 0.5 - c.at[1] - c.at[3]) * u * k, (all[0] + all[2] * 0.5 - c.at[0] - c.at[2] * 0.5) * u * k);
            let high = c.at[3] * u * k;
            let t = self.clock;
            let yaw = if let Want::Unit { yaw, .. } = c.want { yaw } else { YAW } + if c.lit { 0.55 * (t * 1.7).sin() } else { 0.0 };
            // (So high is what is to be seen, from so far up, and so wide at the most.)
            let mut put = |list: Vec<Piece>, low: f32, tall: f32, wide: f32| {
                let s = (high * 0.94 / tall).min(c.at[2] * u * k * 0.94 / wide);
                let foot = high * 0.03 + 0.5 * (high * 0.94 - tall * s);
                pieces.extend(list.into_iter().map(|p| Piece { at: at + Vec3::new(p.at.x * s, foot + (p.at.y - low) * s, p.at.z * s), scale: p.scale * s, ..p }));
            };
            match (&c.want, made) {
                (Want::Head { .. }, Made::Man(p)) => {
                    let (low, tall) = p.reach();
                    put(p.shown(m, yaw, t).to_vec(), low, tall, 0.62);
                }
                (Want::Body { .. }, Made::Man(p)) => put(p.pieces(m, Vec3::ZERO, yaw, 0, t).to_vec(), 0.0, 1.62, 0.95),
                (Want::Unit { bones, .. }, Made::Bot(b)) => {
                    let places = b.stands(&SHOWN, 0.0, Vec3::ZERO, Quat::from_rotation_y(yaw));
                    let on = |i: usize| bones.is_empty() || bones.contains(&i);
                    let (lo, hi) = b.reach(&places, on);
                    let mid = (lo + hi) * 0.5;
                    let list = b.unit.pieces(m, &places).zip((0..15).filter(|i| b.unit.part[*i][1] > 0)).filter(|(_, i)| on(*i)).map(|(p, _)| Piece { at: p.at - Vec3::new(mid.x, 0.0, mid.z), ..p }).collect();
                    put(list, lo.y, hi.y - lo.y, hi.z - lo.z);
                }
                (Want::Party { kind, .. }, Made::Bot(b)) => {
                    // (Everybody at another moment, or it would be a ballet.)
                    let long = margins::party::lasts(*kind);
                    let places = b.unit.celebrates(*kind, (t + *kind as f32 * 0.83) % (long + 0.7), Vec3::ZERO, Quat::from_rotation_y(yaw));
                    put(b.unit.pieces(m, &places).collect(), 0.0, 2.35, 1.5);
                }
                _ => {}
            }
        }
        let half = 0.5 * all[3] * u;
        let view = View { eye: Vec3::X * FAR, target: Vec3::ZERO, fov_y_deg: 2.0 * (half / FAR).atan().to_degrees(), near: FAR - 9.0, far: FAR + 9.0 };
        let mut i = stand::lit([all[2], all[3]], view, [20, 21, 26], pieces);
        i.through = true;
        i.fine = 2.0;
        i.key = Vec3::new(0.90, 0.36, 0.34);
        if let Some(r) = &mut i.real {
            (r.mid, r.reach) = (Vec3::ZERO, Vec3::new(0.65 * rows.len() as f32, half, 0.5 * all[2] * u).length().max(0.4));
            (r.sky, r.ground) = ([0.46, 0.50, 0.66], [0.26, 0.23, 0.25]);
        }
        Some(i)
    }
}
