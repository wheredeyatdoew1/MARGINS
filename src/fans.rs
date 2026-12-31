//! Whoever came to see it: pilots in wide jerseys of their club. They are made once, in a few sorts and all of their
//! poses, for the engine to draw by the thousand ([`russet_core::throng`]); here is what they feel, and what they do then.

use crate::acting::{FIST, HEAD as GRIEF, HIGH, SIT, STAND, WAIT, WIDE};
use glam::{Quat, Vec2, Vec3};
use margins::actor::{Act, Actor, OPEN, SHUT};
use margins::clay::Rgb;
use margins::crew::{self, FAN, Look, Stance, Suit};
use margins::flight::Ball;
use margins::play::{INTERCEPTED, FUMBLE, LIVE, OVER, Play};
use margins::seats::{self, SEATING, SORTS, Stands};
use margins::stage::CLUBS;
use russet_core::components::Transform;
use russet_core::throng::{FACE, FIRST, Figure, HEAD, LEVELS, OWN, One, SECOND, Throng, fewer, on_face, seen};
use russet_ecs::World;
use russet_render::inset::Model;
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
        HOLDS_HEAD => GRIEF,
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
/// How fine the picture of a face is (a power of two).
const FACE_DOTS: usize = 128;
const FACES: [&str; 7] = ["grin", "laugh", "shout", "calm", "gasp", "smirk", "grin"];

fn figure(sort: usize) -> Figure {
    let look = Look { cut: FAN, bare: true, gear: if sort % 5 == 0 { 2 } else { 3 }, mark: (sort * 37 % 89) as u8, ..Look::fresh(0xFA_5000 + sort as u64 * 7, sort % 2 == 0, [1, 0, 1, 2, 1][sort % 5], (sort * 3 % 7) as u8) };
    let acts: Vec<(Act, f32)> = (0..POSES as u8).map(|k| (act(k), ahead(k))).collect();
    person(&look, &Suit([JERSEY, TRIM, TRIM]), FACES[sort % FACES.len()], &acts, [SITS, CHEERS, SPREADS, STANDS].map(|k| k as usize), true, None)
}

/// Somebody in each of these poses (so far ahead of where they are), as light as it goes. `picks`: two poses that show most
/// of them, one with everything apart, one upright. `dark`: down between rows. `holds`: some of a model, and where it is.
pub fn person(look: &Look, suit: &Suit, face: &str, acts: &[(Act, f32)], picks: [usize; 4], dark: bool, holds: Option<(&Model, [u32; 2], Vec3)>) -> Figure {
    let body = Actor::new(look, suit);
    let f = crew::build(look, suit, Stance::Stands(0));
    let face = margins::faces::named(face);
    let (w, _, px) = crew::picture(look, &[(face, matches!(face.name, "grin" | "laugh" | "shout"))], 0, FACE_DOTS);
    // The points in every pose: what always shows of the body, and both hands closed as they are (each of them a run of its
    // own, so all of them are there, and only those of the pose are drawn; here every pose has to have the same, so the
    // open ones do for all).
    let grips = [OPEN, OPEN];
    let mut poses: Vec<Vec<(Vec3, Vec3)>> = Vec::with_capacity(POSES);
    let mut necks = Vec::with_capacity(POSES);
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
    // The skin under the hair has the hair's colour: from afar both are a few triangles, and it would come through.
    let hair: Vec<(Vec3, Rgb)> = f.locks.iter().flat_map(|l| of(*l)).flatten().collect::<std::collections::HashSet<u32>>().into_iter().map(|i| { let p = corner(i); (p.0, p.3) }).collect();
    let under = |p: Vec3, n: Vec3| {
        let near = |q: &Vec3| { let d = *q - p; (d.length(), d.dot(n)) };
        hair.iter().filter(|h| { let (l, up) = near(&h.0); l < 0.055 && up > 0.3 * l }).min_by(|a, b| near(&a.0).0.total_cmp(&near(&b.0).0).then(a.1.cmp(&b.1))).map(|h| h.1)
    };
    // Its face: a picture on the skin, wherever that looks ahead; the rest of it is plain.
    let mut skin: Rgb = [200; 3];
    for t in of(f.face) {
        let c = t.map(corner);
        let ahead = c.iter().any(|p| p.1.x > 0.10) && c.iter().all(|p| p.2.x >= 0.0);
        skin = c[0].3;
        more.push([0, 1, 2].map(|k| *known.entry(t[k] | (ahead as u32) << 31).or_insert_with(|| {
            let p = &c[k];
            head.push((p.0, p.1));
            // (A sheet of four by five of them, of which this is the first.)
            hues.push(if ahead { on_face(p.2.x * 4.0, p.2.y * 5.0) } else { dyed(under(p.0, p.1).unwrap_or(p.3)) });
            head.len() as u32 - 1
        })));
    }
    let face = (FACE_DOTS as u32, (0..FACE_DOTS * FACE_DOTS).map(|i| {
        let p = &px[(i / FACE_DOTS * w as usize + i % FACE_DOTS) * 4..][..4];
        let [r, g, b] = margins::clay::mix(skin, [p[0], p[1], p[2]], p[3] as f32 / 255.0);
        [r, g, b, 255]
    }).collect());
    paint.extend(hues);
    let heads = head.len();
    tris.extend(more.iter().map(|t| t.map(|i| i + far as u32)));
    // What they hold.
    let had = holds.map(|(m, [from, n], at)| {
        let first = paint.len() as u32;
        let mut known = std::collections::HashMap::new();
        let mut pts = Vec::new();
        let idx: Vec<u32> = m.idx[from as usize..(from + n) as usize].iter().map(|i| *known.entry(*i).or_insert_with(|| {
            let p = &m.points[*i as usize];
            pts.push((Vec3::from(p.pos) + at, Vec3::new(p.normal[0] as f32, p.normal[1] as f32, p.normal[2] as f32).normalize_or(Vec3::Y)));
            paint.push(dyed([p.rgba[0], p.rgba[1], p.rgba[2]]));
            first + pts.len() as u32 - 1
        })).collect();
        tris.extend(idx.as_chunks::<3>().0);
        pts
    }).unwrap_or_default();
    let mut out = body.points().to_vec();
    for (a, by) in acts {
        let a = Act { grip: grips, ..*a };
        let p = body.bend(&a, &mut out);
        let chest = Quat::from_rotation_y((a.chest.y * 0.6).to_radians()) * Quat::from_rotation_z((a.chest.z * 0.55).to_radians());
        let turn = chest * Quat::from_rotation_y(a.head.y.to_radians()) * Quat::from_rotation_z(a.head.z.to_radians()) * Quat::from_rotation_x(a.head.x.to_radians());
        let by = Vec3::X * *by;
        let mut pts: Vec<(Vec3, Vec3)> = out.iter().map(|q| (Vec3::from(q.pos) + by, Vec3::new(q.normal[0] as f32, q.normal[1] as f32, q.normal[2] as f32).normalize_or(Vec3::Y))).collect();
        pts.extend(head.iter().map(|(at, o)| (p.neck + turn * *at + by, turn * *o)));
        pts.extend(had.iter().copied());
        poses.push(pts);
        necks.push(p.neck + by);
    }
    // Only what shows, in as few triangles as each distance needs, and only the points those have.
    let tris = seen(&[&poses[picks[0]], &poses[picks[1]]], &tris);
    let rest = &poses[picks[2]];
    let mut levels: [Vec<[u32; 3]>; LEVELS] = Default::default();
    // (A head is what one looks at, and it has a share of its own.)
    let (mut top, mut from): (Vec<_>, Vec<_>) = tris.into_iter().partition(|t| (far as u32..(far + heads) as u32).contains(&t[0]));
    for (k, most) in MOST.into_iter().enumerate() {
        if from.len() + top.len() > most {
            top = fewer(rest, &paint, &top, (most * 5 / 8).max(most.saturating_sub(from.len())));
            from = fewer(rest, &paint, &from, most - top.len());
        }
        levels[k] = from.iter().chain(&top).copied().collect();
        if std::env::var_os("SAY").is_some() {
            println!("{k}: {} of {}", top.len(), levels[k].len());
        }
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
    let stand = &poses[picks[3]];
    let low = |i: usize| { let y = stand[i].0.y; 0.52 + 0.48 * ((y - 0.10) / 0.75).clamp(0.0, 1.0) };
    let paint = keep.iter().map(|i| { let (c, k) = (paint[*i], if dark { low(*i) } else { 1.0 }); let c = [c[0], c[1], c[2], c[3] + if (far..far + heads).contains(i) { HEAD } else { 0 }]; if c[3] & 3 == FACE { return c; } [(c[0] as f32 * k) as u8, (c[1] as f32 * k) as u8, (c[2] as f32 * k) as u8, c[3]] }).collect();
    Figure { paint, poses: poses.into_iter().map(|p| keep.iter().map(|i| p[*i]).collect()).collect(), levels, face, casts: false, reach: 0.0, necks, rest: 0 }
}

/// Its own colour, or whose it is.
fn dyed(c: Rgb) -> [u8; 4] {
    if c == JERSEY { [128, 128, 128, FIRST] } else if c == TRIM { [128, 128, 128, SECOND] } else { [c[0], c[1], c[2], OWN] }
}

static FIGURES: LazyLock<Arc<Vec<Arc<Figure>>>> = LazyLock::new(|| {
    use rayon::prelude::*;
    let t = std::time::Instant::now();
    let all: Vec<Arc<Figure>> = crate::stand::hands().install(|| (0..SORTS).into_par_iter().map(|k| Arc::new(figure(k))).collect());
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
    /// The last thing that happened that they took notice of ([`Fans::news`]).
    heard: u16,
}

/// The crowd of a match (a resource).
pub struct Fans {
    own: Vec<Own>,
    clock: f32,
    dice: u32,
    /// How each club's people feel, -1 to 1, and how long that lasts.
    mood: [f32; 2],
    left: [f32; 2],
    /// How often something has happened that means something to them, and when and where the last of it was.
    news: [u16; 2],
    when: [f32; 2],
    spot: Vec3,
    /// What was seen last: points, phase and how the play ended, how often the ball met somebody.
    score: [u32; 2],
    phase: u32,
    met: u32,
    side: f32,
    /// Every other one of them looks where the ball is in this frame.
    odd: usize,
}

fn roll(s: &mut u32) -> f32 {
    *s = s.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
    let x = *s ^ (*s >> 15);
    (x.wrapping_mul(0x2c1b_3c6d) >> 8) as f32 / (1u32 << 24) as f32
}

/// They take their seats, in the colours of whom they are for.
pub fn come(w: &mut World, clubs: [u32; 2]) {
    let color = |k: usize| { let c = &CLUBS[clubs[k] as usize % CLUBS.len()]; (c.color, c.second, c.dark) };
    let mut dice = 0x51ED;
    let mut all = Vec::with_capacity(SEATING.all.len());
    let mut own = Vec::with_capacity(SEATING.all.len());
    for p in &SEATING.all {
        let (a, b, d) = color(p.club as usize);
        let kind = roll(&mut dice);
        // (Most have it in the first colour, some in white or in the dark one.)
        let dyes = if kind < 0.70 { [a, b] } else if kind < 0.86 { [[226, 229, 236], a] } else if kind < 0.94 { [b, a] } else { [d, a] };
        all.push(One { at: p.at, yaw: p.yaw, size: p.size, figure: p.sort as u16, poses: [SITS; 2], mix: 0.0, dyes, ..Default::default() });
        let sits = if roll(&mut dice) < 0.3 { LEANS } else { SITS };
        own.push(Own { from: sits, to: sits, goal: sits, since: 0.0, long: 20.0 * roll(&mut dice), hop: 0.0, heard: 0 });
    }
    w.insert_resource(Throng { figures: FIGURES.clone(), all, reach: 1.75 });
    // (MARGINS_MOOD=1,-1: how both sides feel from the start, to look at.)
    let mood: Vec<f32> = std::env::var("MARGINS_MOOD").map(|t| t.split(',').filter_map(|x| x.trim().parse().ok()).collect()).unwrap_or_default();
    let mood = if let [a, b] = mood[..] { [a, b] } else { [0.0; 2] };
    w.insert_resource(Fans { own, clock: 0.0, dice, mood, left: mood.map(|m| if m == 0.0 { 0.0 } else { 1e3 }), news: mood.map(|m| (m != 0.0) as u16), when: [0.0; 2], spot: Vec3::ZERO, score: [0; 2], phase: 0, met: 0, side: 1.0, odd: 0 });
}

/// How both clubs' people feel just now (-1 to 1).
pub fn moods(w: &World) -> [f32; 2] {
    w.try_resource::<Fans>().map_or([0.0; 2], |f| f.mood)
}

impl Fans {
    fn feels(&mut self, club: usize, how: f32, long: f32) {
        // (Something small doesn't end a feast.)
        if how.abs() >= self.mood[club].abs() * 0.8 || self.left[club] <= 0.0 {
            (self.mood[club], self.left[club]) = (how, long);
            (self.news[club], self.when[club]) = (self.news[club].wrapping_add(1), self.clock);
        }
    }

    /// What has happened since the last time. Between two plays, and while nothing comes of one, nobody gets excited.
    fn sees(&mut self, p: &Play, ball: Option<(Vec3, bool)>) {
        let with = (p.club & 1) as usize;
        if let Some((at, _)) = ball {
            self.spot = at;
        }
        let mut scored = false;
        for k in 0..2 {
            if p.score[k] > self.score[k] {
                let big = p.score[k] - self.score[k] >= 3;
                self.feels(k, if big { 1.0 } else { 0.6 }, if big { 11.0 } else { 4.0 });
                self.feels(1 - k, if big { -1.0 } else { -0.5 }, if big { 9.0 } else { 4.0 });
                scored = true;
            }
        }
        if p.phase == OVER && self.phase != OVER && !scored {
            let yards = p.gain / 0.9144;
            match p.result {
                INTERCEPTED | FUMBLE => { self.feels(1 - with, 0.95, 7.0); self.feels(with, -0.9, 6.0); }
                _ if p.kick != 0 => {}
                _ if yards > 14.0 => { self.feels(with, 0.80, 5.0); self.feels(1 - with, -0.65, 5.0); }
                _ if yards > 7.0 => { self.feels(with, 0.48, 3.2); self.feels(1 - with, -0.42, 3.5); }
                _ if yards < -1.5 => { self.feels(1 - with, 0.70, 4.0); self.feels(with, -0.45, 3.5); }
                _ if p.down >= 3 && p.line + p.gain < p.first => { self.feels(1 - with, 0.55, 3.0); self.feels(with, -0.40, 3.0); }
                _ => {}
            }
        }
        if p.phase == LIVE && self.phase == LIVE && p.kick == 0 && self.when[with] < self.clock - p.clock {
            // Somebody is getting away: once for a play.
            if ball.is_some_and(|b| !b.1 && b.0.x - p.line > 13.0) {
                self.feels(with, 0.55, 2.0);
            }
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
        // (So long they stay with it once they are there.)
        let mut rests = 1.4 + 4.5 * b;
        let (goal, long, hop) = if at != o.goal {
            (o.goal, 0.26 * quick, 0.0)
        } else if m > 0.62 {
            match at {
                CHEERS if a < 0.78 => (SPREADS, 0.22 * quick, 0.17 * q.own),
                SPREADS if a < 0.80 => (CHEERS, 0.24 * quick, 0.0),
                PUMPS if a < 0.4 => (CHEERS, 0.18 * quick, 0.10),
                PALMS_UP => (CLAPS_UP, 0.10 * quick, 0.0),
                CLAPS_UP if a < 0.60 => (PALMS_UP, 0.12 * quick, 0.0),
                _ => (if a < 0.66 { CHEERS } else if a < 0.82 { PUMPS } else if a < 0.96 { PALMS_UP } else { POINTS }, 0.28 * quick, 0.0),
            }
        } else if m > 0.24 {
            // They clap: those who are up already, or always are the first to be, on their feet.
            let stands = up(at) || q.own > 0.80;
            match at {
                PALMS => (CLAPS, 0.11 * quick, 0.0),
                CLAPS => (PALMS, 0.13 * quick, 0.0),
                PALMS_UP => (CLAPS_UP, 0.11 * quick, 0.0),
                CLAPS_UP => (PALMS_UP, 0.13 * quick, 0.0),
                _ => (if stands { PALMS_UP } else { PALMS }, 0.36 * quick, 0.0),
            }
        } else if m < -0.62 {
            // Hands on the head, and then down into their seats with it.
            match at {
                HOLDS_HEAD | SLUMPS => (SLUMPS, 0.9 * quick, 0.0),
                _ if q.own > 0.45 || up(at) => { rests = 1.6 + 2.6 * b; (HOLDS_HEAD, 0.40 * quick, 0.0) }
                _ => (SLUMPS, 0.7 * quick, 0.0),
            }
        } else if m < -0.24 {
            (SLUMPS, 0.8 * quick + 0.5 * b, 0.0)
        } else {
            // Nothing much: they watch, and shift in their seats once in a long while.
            rests = 7.0 + 16.0 * b;
            (if !up(at) && at == LEANS && a < 0.6 || at == SITS && a > 0.72 { LEANS } else { SITS }, 0.9 * quick, 0.0)
        };
        let to = next(at, goal);
        // (Whoever is where they want to be stays a while.)
        let stays = to == at;
        self.own[i] = Own { from: at, to, goal, since: self.clock, long: if stays { rests } else if to != goal { long.min(0.30) } else { long }, hop: if stays { 0.0 } else { hop }, heard: o.heard };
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
            // Something has happened: it goes through the stands from where it was, and each of them is as quick as they are.
            let club = q.club as usize & 1;
            let wakes = o.heard != self.news[club] && {
                let far = (Vec3::new(q.at.x * side, 0.0, q.at.z * side) - self.spot).length();
                self.clock - self.when[club] > 0.12 + far / 110.0 + 0.55 * (i as f32 * 0.618_034).fract()
            };
            if wakes {
                self.own[i].heard = self.news[club];
            }
            if self.clock - o.since >= o.long || wakes && o.from == o.to {
                self.does(i, mood);
            }
        }
        let odd = self.odd;
        self.odd = 1 - odd;
        let Some(t) = w.try_resource_mut::<Throng>() else { return };
        let taken = [0.0, 0.25, 0.55, 1.0][crate::settings::of(crate::settings::Is::Crowd) as usize & 3];
        for (k, ((one, o), q)) in t.all.iter_mut().zip(&self.own).zip(&SEATING.all).enumerate() {
            let u = ((self.clock - o.since) / o.long.max(1e-3)).clamp(0.0, 1.0);
            one.poses = [o.from, o.to];
            one.mix = u * u * (3.0 - 2.0 * u);
            let y = if o.hop > 0.0 { o.hop * 4.0 * u * (1.0 - u) } else { 0.0 };
            if turned {
                (one.at.x, one.at.z) = (q.at.x * side, q.at.z * side);
                one.yaw = q.yaw + if side < 0.0 { std::f32::consts::PI } else { 0.0 };
            }
            // Their heads go after the ball: nearly all of them, each a little late, and some look at something else for a while.
            if k % 2 == odd {
                let own = (k as f32 * 0.618_034).fract();
                let turn = self.clock * (0.11 + 0.09 * own) + 40.0 * own;
                let other = (turn.floor() * 0.754_878 + own * 7.0).fract();
                let to = if other < 0.13 { None } else { ball.map(|b| b.0 - (one.at + Vec3::Y * 1.15)) };
                let bows = if matches!(o.to, HOLDS_HEAD | SLUMPS) { 0.45 } else { 1.0 };
                let want = match to {
                    Some(d) => {
                        let round = crate::lens::around(0.0, (-d.z).atan2(d.x) - one.yaw);
                        // (What is behind them they don't see.)
                        if round.abs() < 2.2 { [round.clamp(-1.15, 1.15) * bows, d.y.atan2(d.x.hypot(d.z)).clamp(-0.55, 0.75) * bows] } else { [0.0; 2] }
                    }
                    // (Whoever sits beside them, the screens, their feet.)
                    None => [(other * 61.0).sin() * 0.95, (other * 97.0).sin() * 0.30],
                };
                let ease = 1.0 - (-(3.5 + 5.0 * own) * 2.0 * dt).exp();
                (0..2).for_each(|i| one.look[i] += (want[i] - one.look[i]) * ease);
            }
            // (A seat that is to stay empty: below the ground nobody is drawn.)
            one.at.y = if taken < 1.0 && (k as f32 * 0.618_034 + 0.31).fract() >= taken { -400.0 } else { q.at.y + y };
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
            let of = |w: u8| f.paint.iter().filter(|p| p[3] & 3 == w).count();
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
        // (Nothing has happened yet: nobody is up, and nobody claps.)
        for _ in 0..6 {
            go(&mut app.world, 3.0);
            assert!(share(&app.world, 0, &|p| matches!(p, SITS | LEANS)) > 0.999);
        }
        let mut p = *app.world.get::<Play>(game).unwrap();
        p.score[0] += 6;
        app.world.insert(game, p);
        go(&mut app.world, 3.0);
        let (glad, sad) = (share(&app.world, 0, &up), share(&app.world, 1, &|p| matches!(p, SLUMPS | HOLDS_HEAD | RISES | SITS)));
        go(&mut app.world, 25.0);
        let calm = share(&app.world, 0, &|p| !up(p));
        eprintln!("glad {glad:.2}, sad {sad:.2}, calm again {calm:.2}; {:?} a frame", took / (46 * 60));
        assert!(glad > 0.75 && sad > 0.95 && calm > 0.95, "{glad} {sad} {calm}");
    }
}
