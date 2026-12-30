//! Whoever came to see it: pilots in wide jerseys of their club. They are made once, in a few sorts and all of their
//! poses, for the engine to draw by the thousand ([`russet_core::throng`]); here is what they feel, and what they do then.

use crate::acting::{FIST, HEAD, HIGH, SIT, STAND, WAIT, WIDE};
use glam::{Quat, Vec2, Vec3};
use margins::actor::{Act, Actor, OPEN, SHUT};
use margins::clay::Rgb;
use margins::crew::{self, FAN, Look, Stance, Suit};
use margins::flight::Ball;
use margins::play::{INTERCEPTED, FUMBLE, LIVE, OVER, Play, SET};
use margins::seats::{self, SEATING, SORTS, Stands};
use margins::stage::CLUBS;
use russet_core::components::Transform;
use russet_core::throng::{FIRST, Figure, LEVELS, OWN, One, SECOND, Throng, fewer, seen};
use russet_ecs::World;
use std::sync::{Arc, LazyLock};

// ---- What they can do ----
const SITS: u8 = 0;
const LEANS: u8 = 1;
const PALMS: u8 = 2;
const CLAPS: u8 = 3;
const RISES: u8 = 4;
const STANDS: u8 = 5;
const PALMS_UP: u8 = 6;
const CLAPS_UP: u8 = 7;
const PUMPS: u8 = 8;
const CHEERS: u8 = 9;
const SPREADS: u8 = 10;
const HOLDS_HEAD: u8 = 11;
const SLUMPS: u8 = 12;
const POINTS: u8 = 13;
const POSES: usize = 14;

const fn v(x: f32, y: f32, z: f32) -> Vec3 {
    Vec3::new(x, y, z)
}

/// The same with both hands at the same place, mirrored.
fn hands(a: Act, at: Vec3, elbow: Vec3, along: Vec3, back: Vec3, grip: u8) -> Act {
    let m = |p: Vec3| v(p.x, p.y, -p.z);
    Act { hands: [[at, elbow, along, back], [m(at), m(elbow), m(along), m(back)]], grip: [grip; 2], ..a }
}

fn act(pose: u8) -> Act {
    let clap = |a: Act, open: f32| hands(a, v(0.265, a.hip.y + 0.27, open), v(-0.3, -0.8, 1.0), v(0.55, 0.80, -0.10), v(0.1, -0.1, 1.0), OPEN);
    match pose {
        LEANS => WAIT,
        PALMS => clap(SIT, 0.125),
        CLAPS => clap(SIT, 0.040),
        RISES => { let mut a = SIT.mix(&STAND, 0.40); a.hip = v(0.10, 0.60, 0.0); a.chest = v(0.0, 0.0, -30.0); a.feet = [(v(0.24, 0.085, 0.105), 14.0, 0.0), (v(0.24, 0.085, -0.105), 14.0, 0.0)]; hands(a, v(0.24, 0.70, 0.17), v(-0.6, 0.1, 0.8), v(0.7, -0.6, 0.0), v(0.5, 0.7, 0.3), OPEN) }
        STANDS => STAND,
        PALMS_UP => clap(STAND, 0.130),
        CLAPS_UP => clap(STAND, 0.040),
        PUMPS => FIST,
        CHEERS => HIGH,
        SPREADS => { let mut a = hands(WIDE, v(0.10, 1.270, 0.400), v(-0.2, -0.7, 0.8), v(0.10, 0.85, 0.50), v(-1.0, 0.1, 0.2), OPEN); a.head = v(0.0, 0.0, 10.0); a }
        HOLDS_HEAD => HEAD,
        SLUMPS => Act { head: v(0.0, 0.0, -18.0), chest: v(0.0, 0.0, -20.0), ..WAIT },
        POINTS => Act { hands: [[v(0.330, 1.170, 0.130), v(-0.3, -0.8, 0.8), v(0.95, 0.25, -0.05), v(-0.1, 0.9, 0.3)], STAND.hands[1]], grip: [margins::actor::FINGER, SHUT], ..STAND },
        _ => SIT,
    }
}
/// So far ahead of their seat they are on their feet (m).
fn ahead(pose: u8) -> f32 {
    match pose { SITS | LEANS | PALMS | CLAPS | SLUMPS => 0.0, RISES => 0.10, _ => 0.24 }
}
/// Up or not, and where the hands are (0 low, 1 before the chest, 2 high).
fn up(pose: u8) -> bool {
    !matches!(pose, SITS | LEANS | PALMS | CLAPS | SLUMPS)
}
fn high(pose: u8) -> u8 {
    match pose { SITS | LEANS | STANDS | RISES | SLUMPS => 0, PALMS | CLAPS | PALMS_UP | CLAPS_UP | PUMPS | POINTS => 1, _ => 2 }
}
/// What comes next on the way from one to the other: nobody's arms go through their own chest.
fn next(from: u8, to: u8) -> u8 {
    if from == to {
        to
    } else if up(from) != up(to) && from != RISES && to != RISES {
        if high(from) == 2 { STANDS } else { RISES }
    } else if high(from).abs_diff(high(to)) == 2 {
        PUMPS
    } else {
        to
    }
}

// ---- How they are made ----
/// Most triangles at each distance.
const MOST: [usize; LEVELS] = [8000, 1100, 260, 64];
/// Three dyes nobody wears: the jersey, its trim.
const JERSEY: Rgb = [255, 0, 254];
const TRIM: Rgb = [0, 254, 255];
const FACES: [&str; 7] = ["grin", "laugh", "shout", "calm", "grin", "smirk", "laugh"];

/// Where a corner of a face is, which way it looks, where on the picture it is, and what is under that.
type Corner = (Vec3, Vec3, Vec2, Rgb);

/// Cuts triangles up until no edge is longer than `most`. An edge is cut in the same place from both of its sides, so it
/// stays one skin.
fn cut_up(at: &mut Vec<Corner>, tris: &mut Vec<[u32; 3]>, most: f32) {
    loop {
        let mut mids: std::collections::HashMap<[u32; 2], u32> = Default::default();
        let mut out = Vec::with_capacity(tris.len() * 2);
        for t in tris.iter() {
            let m = [0, 1, 2].map(|k| {
                let e = [t[k], t[(k + 1) % 3]];
                let (a, b) = (at[e[0] as usize], at[e[1] as usize]);
                (a.0.distance(b.0) > most).then(|| {
                    *mids.entry([e[0].min(e[1]), e[0].max(e[1])]).or_insert_with(|| {
                        at.push(((a.0 + b.0) * 0.5, (a.1 + b.1).normalize_or(a.1), (a.2 + b.2) * 0.5, a.3));
                        at.len() as u32 - 1
                    })
                })
            });
            match m {
                [None, None, None] => out.push(*t),
                [Some(a), Some(b), Some(c)] => out.extend([[t[0], a, c], [a, t[1], b], [c, b, t[2]], [a, b, c]]),
                _ => {
                    // (Turned so that the first edge is cut and the last one isn't.)
                    let k = (0..3).find(|k| m[*k].is_some() && m[(k + 2) % 3].is_none()).unwrap_or(0);
                    let (p, q, r) = (t[k], t[(k + 1) % 3], t[(k + 2) % 3]);
                    let a = m[k].unwrap_or(p);
                    match m[(k + 1) % 3] {
                        Some(b) => out.extend([[a, q, b], [a, b, r], [p, a, r]]),
                        None => out.extend([[p, a, r], [a, q, r]]),
                    }
                }
            }
        }
        *tris = out;
        if mids.is_empty() {
            return;
        }
    }
}

fn figure(sort: usize) -> Figure {
    let look = Look { cut: FAN, bare: true, gear: if sort % 5 == 0 { 2 } else { 3 }, mark: (sort * 37 % 89) as u8, ..Look::fresh(0xFA_5000 + sort as u64 * 7, sort % 2 == 0, [1, 0, 1, 2, 1][sort % 5], (sort * 3 % 7) as u8) };
    let suit = Suit([JERSEY, TRIM, TRIM]);
    let body = Actor::new(&look, &suit);
    let f = crew::build(&look, &suit, Stance::Stands(0));
    let face = margins::faces::named(FACES[sort % FACES.len()]);
    let (w, h, px) = crew::picture(&look, &[(face, matches!(face.name, "grin" | "laugh" | "shout"))], 0, 160);
    let see = |uv: Vec2, under: Rgb, front: f32| {
        if uv.x < 0.0 || front <= 0.10 {
            return under;
        }
        let (x, y) = (((uv.x * w as f32) as usize).min(w as usize - 1), ((uv.y * h as f32) as usize).min(h as usize - 1));
        let p = &px[(y * w as usize + x) * 4..][..4];
        margins::clay::mix(under, [p[0], p[1], p[2]], p[3] as f32 / 255.0)
    };
    // The points in every pose: what always shows of the body, and both hands closed as they are (each of them a run of its
    // own, so all of them are there, and only those of the pose are drawn; here every pose has to have the same, so the
    // open ones do for all).
    let grips = [OPEN, OPEN];
    let mut poses: Vec<Vec<(Vec3, Vec3)>> = Vec::with_capacity(POSES);
    let mut paint: Vec<[u8; 4]> = body.points().iter().map(|p| dyed([p.rgba[0], p.rgba[1], p.rgba[2]])).collect();
    let mut tris: Vec<[u32; 3]> = body.pieces(&Act { grip: grips, ..STAND }, 0, Default::default()).flat_map(|p| body.idx[p.part[0] as usize..(p.part[0] + p.part[1]) as usize].as_chunks::<3>().0.to_vec()).collect();
    // The head at rest, its face in colours.
    let far = body.points().len();
    let mut head: Vec<(Vec3, Vec3)> = Vec::new();
    let mut more: Vec<[u32; 3]> = Vec::new();
    let mut hues = Vec::new();
    let c = &f.clay;
    let corner = |i: u32| { let p = &c.points[i as usize]; (Vec3::from(p.pos) - f.neck, Vec3::new(p.normal[0] as f32, p.normal[1] as f32, p.normal[2] as f32).normalize_or(Vec3::Y), Vec2::from(p.uv), [p.rgba[0], p.rgba[1], p.rgba[2]]) };
    let of = |r: [u32; 2]| c.idx[r[0] as usize..(r[0] + r[1]) as usize].as_chunks::<3>().0.to_vec();
    let mut known = std::collections::HashMap::new();
    for t in of(f.skull) {
        more.push(t.map(|i| *known.entry(i).or_insert_with(|| {
            let p = corner(i);
            head.push((p.0, p.1));
            hues.push(dyed(p.3));
            head.len() as u32 - 1
        })));
    }
    // (Its corners, once each: they are cut up fine enough for the picture, which is then not needed.)
    let mut one = std::collections::HashMap::new();
    let mut spots: Vec<Corner> = Vec::new();
    let mut skin: Vec<[u32; 3]> = of(f.face).into_iter().map(|t| t.map(|i| {
        let p = corner(i);
        let key = (p.0 * 2e4).round().as_ivec3().extend((p.2.x * 4096.0) as i32 ^ ((p.2.y * 4096.0) as i32) << 14);
        *one.entry(key).or_insert_with(|| { spots.push(p); spots.len() as u32 - 1 })
    })).collect();
    cut_up(&mut spots, &mut skin, 0.0058);
    let first = head.len() as u32;
    more.extend(skin.iter().map(|t| t.map(|i| i + first)));
    for p in &spots {
        head.push((p.0, p.1));
        let x = see(p.2, p.3, p.1.x);
        hues.push([x[0], x[1], x[2], OWN]);
    }
    paint.extend(hues);
    tris.extend(more.iter().map(|t| t.map(|i| i + far as u32)));
    let mut out = body.points().to_vec();
    for k in 0..POSES as u8 {
        let a = Act { grip: grips, ..act(k) };
        let p = body.bend(&a, &mut out);
        let chest = Quat::from_rotation_y((a.chest.y * 0.6).to_radians()) * Quat::from_rotation_z((a.chest.z * 0.55).to_radians());
        let turn = chest * Quat::from_rotation_y(a.head.y.to_radians()) * Quat::from_rotation_z(a.head.z.to_radians()) * Quat::from_rotation_x(a.head.x.to_radians());
        let by = Vec3::X * ahead(k);
        let mut pts: Vec<(Vec3, Vec3)> = out.iter().map(|q| (Vec3::from(q.pos) + by, Vec3::new(q.normal[0] as f32, q.normal[1] as f32, q.normal[2] as f32).normalize_or(Vec3::Y))).collect();
        pts.extend(head.iter().map(|(at, o)| (p.neck + turn * *at + by, turn * *o)));
        poses.push(pts);
    }
    // Only what shows, in as few triangles as each distance needs, and only the points those have.
    let tris = seen(&[&poses[SITS as usize], &poses[CHEERS as usize]], &tris);
    let rest = &poses[SPREADS as usize];
    let mut levels: [Vec<[u32; 3]>; LEVELS] = Default::default();
    let mut from = tris;
    for (k, most) in MOST.into_iter().enumerate() {
        from = fewer(rest, &paint, &from, most);
        levels[k] = from.clone();
    }
    let mut to = vec![u32::MAX; paint.len()];
    let mut keep = Vec::new();
    for t in levels.iter_mut().flatten().flatten() {
        let n = &mut to[*t as usize];
        if *n == u32::MAX {
            *n = keep.len() as u32;
            keep.push(*t as usize);
        }
        *t = *n;
    }
    // (It is darker down between the rows.)
    let stand = &poses[STANDS as usize];
    let low = |i: usize| { let y = stand[i].0.y; 0.52 + 0.48 * ((y - 0.10) / 0.75).clamp(0.0, 1.0) };
    let paint = keep.iter().map(|i| { let (c, k) = (paint[*i], low(*i)); [(c[0] as f32 * k) as u8, (c[1] as f32 * k) as u8, (c[2] as f32 * k) as u8, c[3]] }).collect();
    Figure { paint, poses: poses.into_iter().map(|p| keep.iter().map(|i| p[*i]).collect()).collect(), levels }
}

/// Its own colour, or whose it is.
fn dyed(c: Rgb) -> [u8; 4] {
    if c == JERSEY { [128, 128, 128, FIRST] } else if c == TRIM { [128, 128, 128, SECOND] } else { [c[0], c[1], c[2], OWN] }
}

static FIGURES: LazyLock<Arc<Vec<Figure>>> = LazyLock::new(|| {
    use rayon::prelude::*;
    let t = std::time::Instant::now();
    let all: Vec<Figure> = crate::stand::hands().install(|| (0..SORTS).into_par_iter().map(figure).collect());
    eprintln!("[margins] the people in the stands: {:?}", t.elapsed());
    Arc::new(all)
});

/// Has all of them made (the first match waits for it otherwise).
pub fn ready() {
    let _ = (FIGURES.len(), SEATING.all.len());
}

// ---- What they feel ----
/// What one of them does just now: from which pose to which, since when, how long that takes, and where they want to get to.
#[derive(Clone, Copy)]
struct Own {
    from: u8,
    to: u8,
    goal: u8,
    since: f32,
    long: f32,
    /// How high they jump on the way.
    hop: f32,
}

/// The crowd of a match (a resource).
pub struct Fans {
    own: Vec<Own>,
    clock: f32,
    dice: u32,
    /// How each club's people feel, -1 to 1, and how long that lasts.
    mood: [f32; 2],
    left: [f32; 2],
    /// What was seen last: points, phase and how the play ended, how often the ball met somebody.
    score: [u32; 2],
    phase: u32,
    met: u32,
    side: f32,
}

fn roll(s: &mut u32) -> f32 {
    *s = s.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
    let x = *s ^ (*s >> 15);
    (x.wrapping_mul(0x2c1b_3c6d) >> 8) as f32 / (1u32 << 24) as f32
}

/// They take their seats, in the colours of whom they are for.
pub fn come(w: &mut World, clubs: [u32; 2], cloth: u32) {
    let color = |k: usize| { let c = &CLUBS[clubs[k] as usize % CLUBS.len()]; (c.color, c.second, c.dark) };
    let mut dice = 0x51ED;
    let mut all = Vec::with_capacity(SEATING.all.len());
    let mut own = Vec::with_capacity(SEATING.all.len());
    for p in &SEATING.all {
        let (a, b, d) = color(p.club as usize);
        let kind = roll(&mut dice);
        // (Most have it in the first colour, some in white or in the dark one.)
        let dyes = if kind < 0.70 { [a, b] } else if kind < 0.86 { [[226, 229, 236], a] } else if kind < 0.94 { [b, a] } else { [d, a] };
        all.push(One { at: p.at, yaw: p.yaw, size: p.size, figure: p.sort as u16, poses: [SITS; 2], mix: 0.0, dyes });
        let sits = if roll(&mut dice) < 0.3 { LEANS } else { SITS };
        own.push(Own { from: sits, to: sits, goal: sits, since: 0.0, long: 6.0 * roll(&mut dice), hop: 0.0 });
    }
    w.insert_resource(Throng { figures: FIGURES.clone(), all, material: cloth, reach: 1.75 });
    // (MARGINS_MOOD=1,-1: how both sides feel from the start, to look at.)
    let mood: Vec<f32> = std::env::var("MARGINS_MOOD").map(|t| t.split(',').filter_map(|x| x.trim().parse().ok()).collect()).unwrap_or_default();
    let mood = if let [a, b] = mood[..] { [a, b] } else { [0.0; 2] };
    w.insert_resource(Fans { own, clock: 0.0, dice, mood, left: mood.map(|m| if m == 0.0 { 0.0 } else { 1e3 }), score: [0; 2], phase: 0, met: 0, side: 1.0 });
}

impl Fans {
    fn feels(&mut self, club: usize, how: f32, long: f32) {
        // (Something small doesn't end a feast.)
        if how.abs() >= self.mood[club].abs() * 0.8 || self.left[club] <= 0.0 {
            (self.mood[club], self.left[club]) = (how, long);
        }
    }

    /// What has happened since the last time.
    fn sees(&mut self, p: &Play, ball: Option<(Vec3, bool)>) {
        let with = (p.club & 1) as usize;
        for k in 0..2 {
            if p.score[k] > self.score[k] {
                let big = p.score[k] - self.score[k] >= 3;
                self.feels(k, if big { 1.0 } else { 0.6 }, if big { 11.0 } else { 4.0 });
                self.feels(1 - k, if big { -1.0 } else { -0.4 }, 7.0);
            }
        }
        if p.phase == OVER && self.phase != OVER {
            match p.result {
                INTERCEPTED | FUMBLE => { self.feels(1 - with, 0.95, 7.0); self.feels(with, -0.9, 6.0); }
                _ if p.gain > 13.0 => { self.feels(with, 0.85, 5.5); self.feels(1 - with, -0.5, 4.0); }
                _ if p.gain > 5.5 => { self.feels(with, 0.45, 3.2); }
                _ if p.gain < -0.5 => { self.feels(1 - with, 0.7, 4.0); self.feels(with, -0.4, 3.5); }
                _ if p.down >= 3 && p.kick == 0 => { self.feels(1 - with, 0.55, 3.0); }
                _ => {}
            }
        }
        if p.phase == LIVE {
            // Somebody is getting away, or a ball is on its way to somebody far off.
            if let Some((at, flies)) = ball {
                let far = at.x - p.line;
                if far > 9.0 && p.kick == 0 {
                    self.feels(with, (0.40 + 0.02 * far).min(0.8), 1.2);
                } else if flies && far > 3.0 {
                    self.feels(with, 0.30, 0.6);
                    self.feels(1 - with, 0.20, 0.6);
                }
            }
        }
        if p.phase == SET && p.down >= 3 && p.kick == 0 {
            // (It matters now: whoever wants them stopped gets loud.)
            self.feels(1 - with, 0.5, 1.0);
        }
        (self.score, self.phase) = (p.score, p.phase);
    }

    /// What somebody who feels like that does next, and how long it takes to get there.
    fn does(&mut self, i: usize, mood: f32) {
        let q = &SEATING.all[i];
        let (a, b) = (roll(&mut self.dice), roll(&mut self.dice));
        let o = self.own[i];
        // (Some are loud and some never get up.)
        let m = mood * (0.55 + 0.75 * q.own);
        let at = o.to;
        let quick = 0.75 + 0.5 * b;
        let (goal, long, hop) = if at != o.goal {
            (o.goal, 0.26 * quick, 0.0)
        } else if m > 0.62 {
            match at {
                CHEERS if a < 0.78 => (SPREADS, 0.22 * quick, 0.17 * q.own),
                SPREADS if a < 0.80 => (CHEERS, 0.24 * quick, 0.0),
                PUMPS if a < 0.4 => (CHEERS, 0.18 * quick, 0.10),
                PALMS_UP => (CLAPS_UP, 0.10 * quick, 0.0),
                CLAPS_UP if a < 0.75 => (PALMS_UP, 0.12 * quick, 0.0),
                _ => (if a < 0.55 { CHEERS } else if a < 0.72 { PUMPS } else if a < 0.92 { PALMS_UP } else { POINTS }, 0.28 * quick, 0.0),
            }
        } else if m > 0.24 {
            let stands = up(at) || q.own > 0.62;
            match at {
                PALMS => (CLAPS, 0.11 * quick, 0.0),
                CLAPS if a < 0.82 => (PALMS, 0.13 * quick, 0.0),
                PALMS_UP => (CLAPS_UP, 0.11 * quick, 0.0),
                CLAPS_UP if a < 0.80 => (PALMS_UP, 0.13 * quick, 0.0),
                _ if stands => (if a < 0.70 { PALMS_UP } else if a < 0.85 { PUMPS } else { STANDS }, 0.36 * quick, 0.0),
                _ => (if a < 0.8 { PALMS } else { LEANS }, 0.36 * quick, 0.0),
            }
        } else if m < -0.30 {
            if up(at) && a < 0.72 { (HOLDS_HEAD, 0.55 * quick + b, 0.0) } else { (if a < 0.6 { SLUMPS } else { LEANS }, 0.8 * quick + 1.6 * b, 0.0) }
        } else {
            // Nothing much: they shift in their seats now and then.
            (if a < 0.55 { SITS } else if a < 0.92 { LEANS } else { STANDS }, 0.9 * quick, 0.0)
        };
        let to = next(at, goal);
        // (Whoever is where they want to be stays a while.)
        let stays = to == at;
        self.own[i] = Own { from: at, to, goal, since: self.clock, long: if stays { 1.4 + 4.5 * b } else if to != goal { long.min(0.30) } else { long }, hop: if stays { 0.0 } else { hop } };
    }

    fn step(&mut self, w: &mut World, dt: f32) {
        let Some(p) = w.query_ref::<&Play>().next().copied() else { return };
        let ball = w.query_ref::<(&Ball, &Transform)>().next().map(|(b, t)| (t.pos, b.state == margins::flight::THROWN));
        self.clock += dt;
        self.sees(&p, ball);
        for k in 0..2 {
            self.left[k] -= dt;
            if self.left[k] <= 0.0 {
                self.mood[k] *= (-1.6 * dt).exp();
            }
        }
        let side = crate::lens::side(w);
        let turned = side != self.side;
        self.side = side;
        // Whoever the ball comes down on, and whoever is close enough to think it's theirs.
        let mut reach = Vec::new();
        if let Some((at, _)) = ball {
            let (far, _) = seats::out(Vec2::new(at.x, at.z));
            if far > -2.0 {
                let here = Vec3::new(at.x * side, at.y, at.z * side);
                reach.extend(SEATING.about(here).filter(|i| (SEATING.all[*i as usize].at + Vec3::Y).distance(here) < 2.6));
            }
        }
        let met = w.try_resource::<Stands>().copied().unwrap_or_default();
        for i in reach {
            let o = &mut self.own[i as usize];
            if o.goal != CHEERS && o.goal != HOLDS_HEAD {
                o.goal = CHEERS;
                o.long = o.long.min(self.clock - o.since + 0.12);
            }
        }
        if let Some(i) = met.met.filter(|_| met.times != self.met) {
            self.own[i as usize] = Own { goal: HOLDS_HEAD, ..self.own[i as usize] };
        }
        self.met = met.times;
        for i in 0..self.own.len() {
            let o = self.own[i];
            let q = &SEATING.all[i];
            let mood = self.mood[q.club as usize & 1];
            // (Something big gets everybody out of what they were at, one after the other.)
            let wakes = mood.abs() > 0.5 && o.from == o.to && self.clock - o.since > 0.1 + 0.7 * q.own.fract() * 0.5 && !matches!(o.to, HOLDS_HEAD | SLUMPS);
            if self.clock - o.since >= o.long || wakes {
                self.does(i, mood);
            }
        }
        let Some(t) = w.try_resource_mut::<Throng>() else { return };
        for ((one, o), q) in t.all.iter_mut().zip(&self.own).zip(&SEATING.all) {
            let u = ((self.clock - o.since) / o.long.max(1e-3)).clamp(0.0, 1.0);
            one.poses = [o.from, o.to];
            one.mix = u * u * (3.0 - 2.0 * u);
            let y = if o.hop > 0.0 { o.hop * 4.0 * u * (1.0 - u) } else { 0.0 };
            if turned {
                (one.at.x, one.at.z) = (q.at.x * side, q.at.z * side);
                one.yaw = q.yaw + if side < 0.0 { std::f32::consts::PI } else { 0.0 };
            }
            one.at.y = q.at.y + y;
        }
    }
}

/// Lets them live on for so long (s).
pub fn step(w: &mut World, dt: f32) {
    // (Taken out while it looks at the rest of the world.)
    let Some(mut f) = w.remove_resource::<Fans>() else { return };
    f.step(w, dt);
    w.insert_resource(f);
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Every sort has its shape at every distance, in every pose, in the colours of a club and its own.
    #[test]
    fn they_are_all_of_a_piece() {
        ready();
        let words: usize = FIGURES.iter().map(|f| f.paint.len() * (1 + 2 * f.poses.len())).sum();
        eprintln!("{} KB", words * 4 / 1024);
        for (i, f) in FIGURES.iter().enumerate() {
            assert_eq!(f.poses.len(), POSES);
            assert!(f.poses.iter().all(|p| p.len() == f.paint.len()));
            for (k, l) in f.levels.iter().enumerate() {
                assert!(l.len() <= MOST[k] && l.len() * 3 > MOST[k], "{i} {k}: {}", l.len());
            }
            let of = |w: u8| f.paint.iter().filter(|p| p[3] == w).count();
            assert!(of(FIRST) > 40 && of(SECOND) > 20 && of(OWN) > 100, "{i}: {} {} {}", of(FIRST), of(SECOND), of(OWN));
            for (k, p) in f.poses.iter().enumerate() {
                let top = p.iter().map(|q| q.0.y).fold(0.0, f32::max);
                let low = p.iter().map(|q| q.0.y).fold(9.0, f32::min);
                assert!(low > -0.05 && (if up(k as u8) && k as u8 != RISES { 1.3..2.1 } else { 0.95..1.7 }).contains(&top), "{i} {k}: {low} to {top}");
                assert!(p.iter().all(|q| q.0.x.abs() < 1.0 && q.0.z.abs() < 0.9));
            }
        }
    }

    /// From anywhere they get to anywhere, in a few steps.
    #[test]
    fn they_get_to_every_pose() {
        for a in 0..POSES as u8 {
            for b in 0..POSES as u8 {
                let (mut at, mut n) = (a, 0);
                while at != b {
                    at = next(at, b);
                    n += 1;
                    assert!(n < 6, "{a} to {b}");
                }
            }
        }
    }

    /// They take what happens as they should, without the match noticing, and it costs next to nothing.
    #[test]
    fn they_live_through_a_match() {
        let mut app = crate::alone(77, crate::ELEVEN, [0; 2], margins::stage::FIRST).unwrap();
        crate::bowl::rise(&mut app, margins::stage::FIRST);
        let game = app.world.query_ref::<(russet_ecs::Entity, &Play)>().next().unwrap().0;
        let share = |w: &World, club: u8, f: &dyn Fn(u8) -> bool| {
            let t = w.resource::<Fans>();
            let all: Vec<_> = t.own.iter().zip(&SEATING.all).filter(|x| x.1.club == club).map(|x| x.0.to).collect();
            all.iter().filter(|p| f(**p)).count() as f32 / all.len() as f32
        };
        let mut took = std::time::Duration::ZERO;
        let mut go = |w: &mut World, s: f32| {
            for _ in 0..(s * 60.0) as u32 {
                let t = std::time::Instant::now();
                step(w, 1.0 / 60.0);
                took += t.elapsed();
            }
        };
        go(&mut app.world, 6.0);
        assert!(share(&app.world, 0, &|p| !up(p)) > 0.85);
        let mut p = *app.world.get::<Play>(game).unwrap();
        p.score[0] += 6;
        app.world.insert(game, p);
        go(&mut app.world, 3.0);
        let (glad, sad) = (share(&app.world, 0, &up), share(&app.world, 1, &|p| matches!(p, SLUMPS | LEANS | HOLDS_HEAD | STANDS | SITS | RISES)));
        go(&mut app.world, 25.0);
        let calm = share(&app.world, 0, &|p| !up(p));
        eprintln!("glad {glad:.2}, sad {sad:.2}, calm again {calm:.2}; {:?} a frame", took / (34 * 60));
        assert!(glad > 0.75 && sad > 0.85 && calm > 0.85, "{glad} {sad} {calm}");
    }
}
