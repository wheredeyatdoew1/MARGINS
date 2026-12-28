//! The pilots in their windows: close up in a dark cockpit, looking up into the camera. What they feel comes in slots
//! (robots/minds.json): the game calls a slot, never a face, and each pilot has a face of their own for it. Only looks:
//! nothing here gets back into the game.

use glam::{Affine2, Quat, Vec2, Vec3};
use margins::canvas::Canvas;
use margins::faces::{self, Face};
use margins::league::fixture::Dressed;
use margins::mannequin::{self, Look, Print, Suit, Way};
use margins::logos;
use margins::stage::{CLUBS, who};
use margins::play::{AWAY_CLEAN, LIVE, OUT, OVER, Play, SET, TACKLED, passes};
use margins::traits::COUNT;
use margins::{Athlete, DOWN, FALL, NOBODY, temper};
use russet_render::inset::{Inset, Model, Piece, Point};
use russet_render::{Renderer, View, read_png};
use serde::Deserialize;
use std::collections::{HashMap, HashSet};
use std::path::{Path, PathBuf};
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
/// One of the faces' cells in a pilot's image: four across, six down (the last two rows are the suit's front).
const CELL: [f32; 2] = [0.25, 1.0 / 6.0];

#[derive(Deserialize)]
struct Cage {
    head: bool,
    color: [u8; 3],
    /// 1: the face, 2: the suit's front.
    paint: u32,
    steps: u32,
    points: usize,
    faces: usize,
}

/// What stands before a pilot's cages (tools/gen_crew.js).
#[derive(Deserialize)]
struct Head {
    slots: Vec<[f32; 2]>,
    neck: [f32; 3],
    a: [u8; 3],
    c: [u8; 3],
    half: f32,
    mid: f32,
    /// How the head is held with each slot's face: nod, turn, roll (degrees), and how much it trembles.
    faces: Vec<[f32; 4]>,
    pieces: Vec<Cage>,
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
    dir: PathBuf,
    /// Whose have been asked for.
    asked: Vec<u32>,
    drawn: HashSet<String>,
    /// In a match of a league: who sits in which robot (`kites_72`), and what they are called ("B. MARLOWE").
    seats: HashMap<String, String>,
    pub names: HashMap<String, String>,
    /// Those drawn here have a place each, which goes to somebody else once nobody has looked at them for longest: their
    /// numbers for the renderer, who has them, and when they were last seen.
    places: Vec<(u32, String, u64)>,
    now: u64,
}

/// How many of those drawn here are kept at once.
const KEPT: usize = 110;

impl Crew {
    /// Nobody yet; they lie in `dir` (scenes/crew).
    pub fn new(dir: PathBuf) -> Crew {
        Crew { ready: HashMap::new(), coming: None, dir, asked: Vec::new(), drawn: HashSet::new(), seats: HashMap::new(), names: HashMap::new(), places: Vec::new(), now: 0 }
    }

    /// Begins to read the pilots of these clubs.
    pub fn bring(&mut self, clubs: [u32; 2]) {
        self.seats.clear();
        self.names.clear();
        let new: Vec<u32> = clubs.into_iter().filter(|c| !self.asked.contains(c)).collect();
        if new.is_empty() {
            return;
        }
        self.asked.extend(&new);
        let before = self.coming.take();
        let ids: Vec<String> = new.iter().filter_map(|c| CLUBS.get(*c as usize)).map(|c| format!("{}_", c.id)).collect();
        let dir = self.dir.clone();
        let (to, coming) = channel();
        std::thread::spawn(move || {
            // (Those that were still on their way first.)
            for x in before.into_iter().flatten() {
                if to.send(x).is_err() {
                    return;
                }
            }
            let mut names: Vec<PathBuf> = std::fs::read_dir(&dir).map(|d| d.flatten().map(|e| e.path()).filter(|p| p.extension().is_some_and(|x| x == "bin") && ids.iter().any(|i| p.file_name().is_some_and(|n| n.to_string_lossy().starts_with(i.as_str())))).collect()).unwrap_or_default();
            names.sort();
            for p in names {
                match read(&p) {
                    Ok(r) => {
                        let name = p.file_stem().unwrap_or_default().to_string_lossy().into_owned();
                        if to.send((name, r)).is_err() {
                            return;
                        }
                    }
                    Err(e) => eprintln!("[margins] {}: {e}", p.display()),
                }
            }
        });
        self.coming = Some(coming);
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
            for s in &new {
                if to.send((s.id.clone(), drawn(s))).is_err() {
                    return;
                }
            }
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
        if !name.starts_with('p') || name.contains('_') {
            return r.add_model(m);
        }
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

/// A net of faces: how many corners each has, and which.
struct Net {
    points: Vec<Vec3>,
    faces: Vec<Vec<u32>>,
}

/// One step of Catmull and Clark's rule.
fn finer(n: &Net) -> Net {
    let mean = |f: &[u32]| f.iter().map(|i| n.points[*i as usize]).sum::<Vec3>() / f.len() as f32;
    let middles: Vec<Vec3> = n.faces.iter().map(|f| mean(f)).collect();
    // Per edge: its ends, and the middles of the faces on it. Per corner: middles of faces and edges on it.
    let mut edges: HashMap<(u32, u32), (u32, Vec3, u32)> = HashMap::new();
    let mut list: Vec<(u32, u32)> = Vec::new();
    let mut by_face = vec![(Vec3::ZERO, 0u32); n.points.len()];
    let mut by_edge = vec![(Vec3::ZERO, 0u32); n.points.len()];
    for (f, m) in n.faces.iter().zip(&middles) {
        for (k, &a) in f.iter().enumerate() {
            let b = f[(k + 1) % f.len()];
            let q = &mut by_face[a as usize];
            *q = (q.0 + *m, q.1 + 1);
            let e = edges.entry((a.min(b), a.max(b))).or_insert_with(|| {
                list.push((a.min(b), a.max(b)));
                (list.len() as u32 - 1, Vec3::ZERO, 0)
            });
            *e = (e.0, e.1 + *m, e.2 + 1);
        }
    }
    for &(a, b) in &list {
        let m = (n.points[a as usize] + n.points[b as usize]) * 0.5;
        for i in [a, b] {
            let q = &mut by_edge[i as usize];
            *q = (q.0 + m, q.1 + 1);
        }
    }
    let mut points: Vec<Vec3> = n.points.iter().zip(by_face.iter().zip(&by_edge)).map(|(p, (f, e))| {
        let k = f.1.max(1) as f32;
        (f.0 / k + 2.0 * e.0 / e.1.max(1) as f32 + (k - 3.0) * *p) / k
    }).collect();
    let at_face = points.len() as u32;
    points.extend(&middles);
    let at_edge = points.len() as u32;
    points.extend(list.iter().map(|k| {
        let e = &edges[k];
        (n.points[k.0 as usize] + n.points[k.1 as usize] + e.1) / (2 + e.2) as f32
    }));
    let edge = |a: u32, b: u32| at_edge + edges[&(a.min(b), a.max(b))].0;
    let faces = n.faces.iter().enumerate().flat_map(|(k, f)| (0..f.len()).map(move |i| (k, f, i))).map(|(k, f, i)| {
        let (a, next, last) = (f[i], f[(i + 1) % f.len()], f[(i + f.len() - 1) % f.len()]);
        vec![a, edge(a, next), at_face + k as u32, edge(last, a)]
    }).collect();
    Net { points, faces }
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

fn read(path: &Path) -> Result<Ready, String> {
    let all = std::fs::read(path).map_err(|e| e.to_string())?;
    let size = all.get(..4).map(|b| u32::from_le_bytes([b[0], b[1], b[2], b[3]]) as usize).ok_or("empty")?;
    let head: Head = serde_json::from_slice(all.get(4..4 + size).ok_or("cut short")?).map_err(|e| e.to_string())?;
    if head.slots.len() != 8 || head.faces.len() != 8 {
        return Err("not eight slots".into());
    }
    let mut rest = all[4 + size..].iter().copied();
    let mut nets = Vec::new();
    for c in &head.pieces {
        let mut byte = || rest.next().ok_or("cut short");
        let mut word = || Ok::<_, &str>(u16::from_le_bytes([byte()?, byte()?]));
        let points = (0..c.points).map(|_| Ok(Vec3::new(word()? as i16 as f32, word()? as i16 as f32, word()? as i16 as f32) / 16000.0)).collect::<Result<Vec<_>, &str>>()?;
        let mut faces = Vec::with_capacity(c.faces);
        for _ in 0..c.faces {
            let n = rest.next().ok_or("cut short")?;
            let f = (0..n).map(|_| Ok(u16::from_le_bytes([rest.next().ok_or("cut short")?, rest.next().ok_or("cut short")?]) as u32)).collect::<Result<Vec<_>, &str>>()?;
            if f.iter().any(|i| *i as usize >= c.points) {
                return Err("a corner that isn't there".into());
            }
            faces.push(f);
        }
        nets.push(Net { points, faces });
    }
    Ok(assemble(head, nets, read_png(&path.with_extension("png"))?))
}

/// Somebody who isn't in a file: who they are and what they wear.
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
    pub fn of(d: &Dressed) -> Sitter {
        // (Whoever is made to look otherwise is somebody else here.)
        let key = format!("{:?}{:?}{}{}", d.look, d.suit, d.temper, d.club).bytes().fold(0xcbf2_9ce4_8422_2325u64, |h, b| (h ^ b as u64).wrapping_mul(0x100_0000_01b3));
        Sitter { robot: d.robot(), id: format!("p{}#{key:x}", d.uid), look: d.look, suit: d.suit, temper: d.temper, club: d.club as usize }
    }
}

/// How large a face is in the picture of somebody who is drawn here (the files have 256).
const FINE: usize = 192;

/// A pilot drawn on the spot, as `tools/gen_crew.js` draws those in the files.
fn drawn(s: &Sitter) -> Ready {
    let body = mannequin::build(&s.look, &s.suit, Way::Sits);
    let faces = faces::set(s.temper);
    let vec = |p: &[f64; 3]| Vec3::new(p[0] as f32, p[1] as f32, p[2] as f32);
    let head = Head {
        slots: faces::SLOTS.iter().map(|x| [x.rank, x.hold]).collect(),
        neck: mannequin::NECK.map(|x| x as f32),
        a: s.suit.0[0],
        c: s.suit.0[2],
        half: mannequin::HALF as f32,
        mid: mannequin::MID as f32,
        faces: faces.iter().map(|f| [f.nod, f.turn, f.roll, f.shake]).collect(),
        pieces: body.pieces.iter().map(|p| Cage { head: p.head, color: p.color, paint: match p.print { Print::Plain => 0, Print::Face => 1, Print::Suit => 2 }, steps: p.steps, points: p.net.pts.len(), faces: p.net.faces.len() }).collect(),
    };
    let nets = body.pieces.iter().map(|p| Net { points: p.net.pts.iter().map(vec).collect(), faces: p.net.faces.iter().map(|f| f.iter().map(|i| *i as u32).collect()).collect() }).collect();
    let n = FINE;
    let mut c = Canvas::new(4 * n, 6 * n);
    let list: Vec<(Face, bool)> = [false, true].iter().flat_map(|shut| faces.map(|f| (f, *shut))).collect();
    faces::sheet(&mut c, &s.look, &list, n);
    chest(&mut c, [0, 4 * n], 2 * n, &s.suit, body.wide as f32, s.club);
    assemble(head, nets, ((4 * n) as u32, (6 * n) as u32, c.rgba()))
}

/// The front of a suit, half a metre each way: white sides, a seam, and the logo on the left of the chest.
pub fn chest(c: &mut Canvas, at: [usize; 2], m: usize, suit: &Suit, wide: f32, club: usize) {
    let to = |c: [f32; 3]| [c[0] / 255.0, c[1] / 255.0, c[2] / 255.0, 1.0];
    for y in 0..m {
        for x in 0..m {
            let z = ((x as f32 + 0.5) / m as f32 * 0.5 - 0.25).abs();
            let h = 1.06 - (y as f32 + 0.5) / m as f32 * 0.5;
            if (z > wide || h < 0.74) && z > wide * 0.56 + 0.55 * (h - 0.70).max(0.0) && h < 0.84 {
                c.set(at[0] + x, at[1] + y, to([246.0, 242.0, 234.0]));
            } else if z < 0.0028 {
                let a = suit.0[0];
                c.set(at[0] + x, at[1] + y, to([a[0] as f32 * 0.80, a[1] as f32 * 0.78, a[2] as f32 * 0.86]));
            }
        }
    }
    // (Seen from in front, +z is on the left.)
    let mid = Vec2::new(at[0] as f32 + (-0.066 + 0.25) / 0.5 * m as f32, at[1] as f32 + (1.06 - 0.880) / 0.5 * m as f32);
    let was = c.to;
    c.to = Affine2::from_translation(mid) * Affine2::from_scale(Vec2::new(-1.0, 1.0));
    logos::draw(c, club, Vec2::ZERO, 0.084 / 0.5 * m as f32);
    c.to = was;
}

/// The figure and the picture of somebody, ready for the graphics card.
fn assemble(head: Head, nets: Vec<Net>, image: (u32, u32, Vec<u8>)) -> Ready {
    let mut m = Model { image: Some(image), ..Default::default() };
    let mut parts = Parts::default();
    // The body, then the head without its face, then the face.
    for (which, part) in [&mut parts.body, &mut parts.skull, &mut parts.face].into_iter().enumerate() {
        part[0] = m.idx.len() as u32;
        for (c, net) in head.pieces.iter().zip(&nets).filter(|(c, _)| which == if !c.head { 0 } else if c.paint == 1 { 2 } else { 1 }) {
            let mut n = Net { points: net.points.clone(), faces: net.faces.clone() };
            for _ in 0..c.steps {
                n = finer(&n);
            }
            let mut normals = vec![Vec3::ZERO; n.points.len()];
            let first = m.points.len() as u32;
            for f in &n.faces {
                for k in 1..f.len() - 1 {
                    let t = [f[0], f[k], f[k + 1]];
                    let [a, b, d] = t.map(|i| n.points[i as usize]);
                    let up = (b - a).cross(d - a);
                    t.iter().for_each(|i| normals[*i as usize] += up);
                    m.idx.extend(t.map(|i| first + i));
                }
            }
            // (Spectacles are only their lines.)
            let line = c.color == hex(0x17131f);
            m.points.extend(n.points.iter().zip(&normals).map(|(p, n)| {
                let n = n.normalize_or(Vec3::X) * 127.0;
                let uv = match c.paint {
                    1 => [(0.5 + p.z / (2.0 * head.half)) * CELL[0], (0.5 - (p.y - head.mid) / (2.0 * head.half)) * CELL[1]],
                    2 => [(0.5 + p.z / 0.5).clamp(0.0, 1.0) * 0.5, 2.0 / 3.0 + ((1.06 - p.y) / 0.5).clamp(0.0, 1.0) / 3.0],
                    _ => [-1.0; 2],
                };
                Point { pos: p.to_array(), normal: [n.x as i8, n.y as i8, n.z as i8, 0], rgba: [c.color[0], c.color[1], c.color[2], if line { 0 } else { 255 }], uv, ..Default::default() }
            }));
        }
        part[1] = m.idx.len() as u32 - part[0];
    }
    // The cockpit: a seat, posts, rails and small lights.
    parts.room[0] = m.idx.len() as u32;
    slab(&mut m, [-0.42, 1.26, 0.0], [0.10, 0.50, 0.46], hex(0x1b1728), 0.0);
    slab(&mut m, [-0.42, 0.82, 0.0], [0.12, 0.52, 0.62], hex(0x15121f), 0.0);
    for s in [1.0, -1.0] {
        slab(&mut m, [-0.40, 1.26, 0.20 * s], [0.10, 0.40, 0.05], hex(0x262038), 0.0);
        slab(&mut m, [-0.9, 1.2, 0.62 * s], [0.05, 2.4, 0.05], hex(0x181425), 0.0);
        slab(&mut m, [-0.30, 0.80, 0.52 * s], [1.5, 0.07, 0.16], hex(0x1d192b), 0.0);
        slab(&mut m, [-0.9, 1.60, 0.30 * s], [0.05, 0.04, 0.7], hex(0x181425), 0.0);
        slab(&mut m, [0.205, 0.69, 0.165 * s], [0.04, 0.13, 0.04], hex(0x2a2540), -0.2);
    }
    parts.room[1] = m.idx.len() as u32 - parts.room[0];
    for s in [1.0, -1.0] {
        for i in 0..9 {
            let first = m.idx.len() as u32;
            let k = i as f32;
            if i < 5 {
                slab(&mut m, [-0.46 + k * 0.16, 0.84, s * (0.50 + 0.05 * (i % 2) as f32)], [0.05, 0.014, 0.035], if i % 3 != 0 { hex(0x4d4668) } else { head.a }, 0.0);
            } else {
                slab(&mut m, [-0.86, 1.05 + (k - 5.0) * 0.13, s * 0.62], [0.02, 0.05, 0.022], if i == 7 { head.c } else { hex(0x3b3553) }, 0.0);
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
        let neck = Vec3::from(who.head.neck);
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
        let eye = Vec3::new(1.02 + jolt * 0.02 * sin(t * 31.0), 1.565 + jolt * 0.03 * sin(t * 37.0), -0.27);
        Some(Inset {
            size,
            view: View { eye, target: Vec3::new(0.0, 1.185, -0.01), fov_y_deg: 30.5, near: 0.1, far: 9.0 },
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
    fn every_robot_has_a_pilot_that_can_be_read() {
        let scenes = Path::new(env!("CARGO_MANIFEST_DIR")).join("scenes");
        let mut n = 0;
        for f in std::fs::read_dir(scenes.join("crew")).unwrap().flatten().map(|e| e.path()).filter(|p| p.extension().is_some_and(|x| x == "bin")) {
            let r = read(&f).unwrap_or_else(|e| panic!("{}: {e}", f.display()));
            let name = f.file_stem().unwrap().to_string_lossy().into_owned();
            // (Seven for every kind of match, four who only come for eleven a side, and four on the bench.)
            let club: String = ["", "_more", "_bench"].map(|x| std::fs::read_to_string(scenes.join("clubs").join(format!("{}{x}.ron", name.split('_').next().unwrap()))).unwrap()).concat();
            assert!(club.contains(&format!("(name: \"SIDE_{name}\"")), "{name} has no robot");
            assert!(r.model.idx.iter().all(|i| (*i as usize) < r.model.points.len()));
            assert!(r.parts.face[1] > 0 && r.parts.body[1] > 0);
            n += 1;
        }
        assert_eq!(n, 120);
    }

    #[test]
    fn whoever_is_drawn_here_looks_like_the_files() {
        let crew: serde_json::Value = serde_json::from_str(include_str!("../robots/crew.json")).unwrap();
        let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("scenes/crew");
        for (c, club) in CLUBS.iter().enumerate().take(4) {
            let (number, m) = crew[&club.id]["men"].as_object().unwrap().iter().find(|(_, m)| m["faces"].is_null()).unwrap();
            let temper = temper::NAMES.iter().position(|t| m["temper"] == **t).unwrap() as u32;
            let paint = margins::forge::Paint::club(c, false);
            let t = std::time::Instant::now();
            let own = drawn(&Sitter { robot: String::new(), id: String::new(), look: Look::read(&m["look"]), suit: Suit([paint.base, paint.second, paint.third]), temper, club: c });
            assert!(t.elapsed().as_secs() < 3);
            let file = read(&dir.join(format!("{}_{number}.bin", club.id))).unwrap();
            assert_eq!(own.model.idx, file.model.idx);
            assert_eq!(own.head.faces, file.head.faces);
            let far = own.model.points.iter().zip(&file.model.points).filter(|(a, b)| a.rgba != b.rgba || Vec3::from(a.pos).distance(Vec3::from(b.pos)) > 2e-4 || (a.uv[0] - b.uv[0]).abs() > 1e-3).count();
            assert_eq!(far, 0, "{} {number}", club.id);
            // (The suit's front, dot by dot, on the coarser one's grid.)
            let (a, b) = (own.model.image.unwrap(), file.model.image.unwrap());
            let at = |i: &(u32, u32, Vec<u8>), u: f32, v: f32| { let k = ((v * i.1 as f32) as usize * i.0 as usize + (u * i.0 as f32) as usize) * 4; [i.2[k], i.2[k + 1], i.2[k + 2], i.2[k + 3]] };
            let off = (0..4000).filter(|k| { let (u, v) = (((k % 50) as f32 + 0.5) / 100.0, 2.0 / 3.0 + ((k / 50) as f32 + 0.5) / 240.0); at(&a, u, v).iter().zip(at(&b, u, v)).any(|(x, y)| x.abs_diff(y) > 60) }).count();
            assert!(off < 160, "{off}");
        }
    }

    #[test]
    fn a_cube_gets_rounder_and_no_bigger() {
        let points = (0..8).map(|i| Vec3::new((i & 1) as f32, (i >> 1 & 1) as f32, (i >> 2) as f32)).collect();
        let faces = [[0, 2, 3, 1], [4, 5, 7, 6], [0, 1, 5, 4], [2, 6, 7, 3], [0, 4, 6, 2], [1, 3, 7, 5]].map(|f| f.to_vec()).to_vec();
        let n = finer(&finer(&Net { points, faces }));
        assert_eq!((n.points.len(), n.faces.len()), (98, 96));
        assert!(n.points.iter().all(|p| p.min_element() > 0.0 && p.max_element() < 1.0));
    }
}
