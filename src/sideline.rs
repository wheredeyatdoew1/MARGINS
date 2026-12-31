//! Beside the field: everybody who is dressed and not on it. Agon units stand along their sideline, look where the ball is
//! and take what happens as their people do; whoever is worn goes to the tent of their club between plays and during them,
//! one after the other, and light and sparks come out of it while they are in there. Only looks: the match knows nothing
//! of it. Each unit is made once a match, in a few poses, and drawn as part of the throng ([`russet_core::throng`]).

use crate::bowl::Dice;
use crate::fans::moods;
use crate::stand;
use glam::{Quat, Vec2, Vec3};
use margins::forge::{Paint, Pose, SQUADS, Spec, STAND};
use margins::league::fixture::Fixture;
use margins::play::{self, Play, WIDE};
use margins::stage::CLUBS;
use margins::wear::{self, Shop, ZONES};
use margins::{Athlete, flight::Ball, unit};
use russet_core::components::{Material, Transform, Velocity};
use russet_core::doll::Limb;
use russet_core::fx::Fx;
use russet_core::grunge::Parts;
use russet_core::look::{LightDef, Look};
use russet_core::material::Materials;
use russet_core::throng::{self, Figure, One, Throng};
use russet_ecs::{Entity, World};
use std::sync::{Arc, LazyLock, Mutex};

// ---- Where ----
/// They stand between these two lines, and walk along the third (m from the middle of the field).
const FRONT: f32 = WIDE + 3.3;
const BACK: f32 = WIDE + 4.7;
const AISLE: f32 = WIDE + 5.45;
/// The tent: its middle along the sideline, how wide, deep and high it is, and where its front stands.
const TENT: f32 = -12.6;
pub const TENT_SIZE: [f32; 4] = [4.4, 3.0, 2.75, 3.75];
const DOOR: f32 = 4.6;
const TENT_FRONT: f32 = WIDE + 6.25;
/// How far to both sides they stand (m).
const ALONG: f32 = 23.0;
/// So near nobody gets to anybody (m).
const APART: f32 = 1.25;
/// How far the light of a tent goes: only its lamps have just this (m).
const GLOWS: f32 = 7.07;

// ---- What they can do ----
const SORTS: usize = 4;
/// Ways to stand, two poses each, between which they shift now and then.
const PALMS: u8 = 8;
const CLAPS: u8 = 9;
const FISTS: u8 = 10;
const HIGH: u8 = 11;
const SPREAD: u8 = 12;
const HEAD: u8 = 13;
const DROOPS: u8 = 14;
const POINTS: u8 = 15;
/// Two steps, from the right heel on.
const WALK: u8 = 16;
const STEPS: u8 = 8;
const POSES: u8 = WALK + STEPS;

/// So long is a step of theirs, of how long their legs are.
const STRIDE: f64 = 0.30;

fn pose(k: u8) -> Pose {
    let both = |h: [f64; 3]| [h, h];
    let wide = [([0.03, 0.0, 0.14], 0.0, -14.0), ([-0.04, 0.0, 0.14], 0.0, 15.0)];
    let on = Pose { feet: wide, breath: 0.0, ..STAND };
    let look = |yaw: f64, lean: f64, p: Pose| Pose { head: [p.head[0], p.head[1] + yaw, p.head[2]], body: [lean, p.body[1], p.body[2]], chest: [-lean, p.chest[1] + yaw * 0.25, p.chest[2]], ..p };
    match k {
        // (As they are; arms crossed; hands on the hips; hands on the knees.)
        0 => look(-9.0, 2.0, on),
        1 => look(13.0, -2.5, Pose { hands: [[0.14, -0.88, 0.24], [0.02, -0.90, 0.26]], ..on }),
        2 => look(8.0, 1.5, Pose { hands: [[0.36, -0.40, -0.24], [0.42, -0.36, -0.26]], chest: [0.0, 0.0, 3.0], ..on }),
        3 => look(-12.0, -2.0, Pose { hands: [[0.38, -0.36, -0.24], [0.43, -0.32, -0.26]], chest: [0.0, 0.0, 1.0], ..on }),
        4 => look(-6.0, -2.5, Pose { hands: both([-0.02, -0.60, 0.30]), ..on }),
        5 => look(14.0, 2.0, Pose { hands: both([0.00, -0.62, 0.30]), chest: [0.0, 0.0, -3.0], ..on }),
        6 | 7 => {
            let more = (k == 7) as u32 as f64;
            Pose { drop: 0.13, chest: [0.0, 8.0 * more, -44.0 + 5.0 * more], body: [0.0, 0.0, -12.0], head: [0.0, 14.0 * more, 4.0], hands: both([0.42, -0.72, 0.10]), feet: [([-0.02, 0.0, 0.24], 0.0, -18.0), ([-0.02, 0.0, 0.24], 0.0, 18.0)], ..on }
        }
        PALMS => Pose { hands: both([0.56, -0.20, -0.02]), ..on },
        CLAPS => Pose { hands: both([0.60, -0.18, -0.27]), chest: [0.0, 0.0, -2.0], ..on },
        FISTS => Pose { hands: [[0.34, 0.42, 0.16], [0.24, -0.62, 0.20]], chest: [0.0, 10.0, 3.0], head: [0.0, 0.0, 8.0], ..on },
        HIGH => Pose { hands: both([0.10, 0.92, 0.26]), chest: [0.0, 0.0, 6.0], head: [0.0, 0.0, 14.0], ..on },
        SPREAD => Pose { hands: both([0.22, 0.46, 0.78]), chest: [0.0, 0.0, 6.0], head: [0.0, 0.0, 10.0], ..on },
        HEAD => Pose { hands: both([0.18, 0.46, -0.10]), chest: [0.0, 0.0, -8.0], head: [0.0, 0.0, -12.0], ..on },
        DROOPS => Pose { hands: both([0.12, -0.90, 0.10]), chest: [0.0, 0.0, -13.0], head: [0.0, 0.0, -24.0], ..on },
        POINTS => Pose { hands: [[0.90, 0.10, 0.10], [0.05, -0.62, 0.28]], chest: [0.0, 12.0, 0.0], ..on },
        _ => {
            let u = (k - WALK) as f64 / STEPS as f64;
            // A foot is on the ground for a little more than half of it, and goes back as they go on.
            let foot = |u: f64| {
                let u = u.rem_euclid(1.0);
                if u < 0.5 {
                    ([STRIDE * (1.0 - 4.0 * u), 0.0, 0.05], if u < 0.10 { 16.0 * (1.0 - u / 0.10) } else if u > 0.38 { -26.0 * (u - 0.38) / 0.12 } else { 0.0 })
                } else {
                    let t = (u - 0.5) * 2.0;
                    let s = t * t * (3.0 - 2.0 * t);
                    ([STRIDE * (2.0 * s - 1.0), 0.15 * (std::f64::consts::PI * t).sin(), 0.05], -26.0 + 42.0 * t)
                }
            };
            let ((r, tr), (l, tl)) = (foot(u), foot(u + 0.5));
            let swing = (u * std::f64::consts::TAU).cos();
            Pose { drop: 0.045 + 0.018 * (2.0 * u * std::f64::consts::TAU).cos(), body: [0.0, -7.0 * swing, -3.0], chest: [0.0, 6.0 * swing, -5.0], head: [0.0; 3], feet: [(r, tr, -4.0), (l, tl, 4.0)], hands: [[0.10 - 0.26 * swing, -0.86, 0.20], [0.10 + 0.26 * swing, -0.86, 0.20]], ..on }
        }
    }
}

// ---- How they are made ----
/// Somebody's unit, as it is this week.
#[derive(Clone, PartialEq)]
struct Dressed {
    spec: Spec,
    paint: Paint,
    number: u32,
    worn: [f32; ZONES],
}

/// Their blocks in all of the poses. They have no picture: they are of the same material as whoever is on the field, which
/// is as sharp as one looks ([`russet_core::throng::Figure::rest`]).
fn figure(d: &Dressed) -> Figure {
    let kit = margins::forge::build(d.spec);
    let shape = unit::shape_in(&kit, [0.03; 2], 256);
    let m = shape.painted(&d.paint, d.number, &d.worn);
    let of = shape.of();
    let paint: Vec<[u8; 4]> = m.points.iter().zip(&of).map(|(_, o)| {
        // (What it is of, which material further on it has, whether it is on an arm: what `forge::material` reads.)
        let battered = (d.worn[o.zone].clamp(0.0, 1.0) * 15.0 + 0.5) as u8;
        [((o.what as f32 + 0.5) * 25.5) as u8, d.paint.coat(o.part), if o.arm { 255 } else { 0 }, throng::OWN + if o.bone == 2 { throng::HEAD } else { 0 } + throng::BATTERED * battered]
    }).collect();
    let half = kit.tall as f32 * 0.5;
    let bot = stand::Bot::made(shape.unit.clone(), Arc::new(kit), d.worn, &m);
    let mut poses = Vec::with_capacity(POSES as usize + 1);
    let mut necks = Vec::with_capacity(POSES as usize + 1);
    for k in 0..POSES {
        let at = bot.stands(&pose(k), 0.0, Vec3::ZERO, Quat::IDENTITY);
        let mut pts = vec![(Vec3::ZERO, Vec3::Y); m.points.len()];
        for i in 0..15 {
            let ([from, n], (p, q), rest) = (bot.unit.part[i], at[i], bot.unit.at[i]);
            for v in &m.idx[from as usize..(from + n) as usize] {
                let v = *v as usize;
                let (a, b) = (Vec3::from(m.points[v].pos), m.points[v].normal);
                pts[v] = (p + q * (a - rest), q * Vec3::new(b[0] as f32, b[1] as f32, b[2] as f32).normalize_or(Vec3::Y));
            }
        }
        // (With nothing in the grass and nothing over it.)
        let low = pts.iter().map(|p| p.0.y).fold(9.0f32, f32::min);
        let low = if !(WALK..POSES).contains(&k) || low < 0.0 { low } else { 0.0 };
        pts.iter_mut().for_each(|p| p.0.y -= low);
        poses.push(pts);
        necks.push(at[2].0 - Vec3::Y * low);
    }
    // Last of all as it was made, about its middle: that is where its material looks.
    poses.push(m.points.iter().map(|p| (Vec3::from(p.pos) - Vec3::Y * half, Vec3::new(p.normal[0] as f32, p.normal[1] as f32, p.normal[2] as f32).normalize_or(Vec3::Y))).collect());
    let tris: Vec<[u32; 3]> = m.idx.as_chunks::<3>().0.to_vec();
    Figure { paint, poses, levels: [tris.clone(), tris.clone(), tris.clone(), tris], face: (0, Vec::new()), casts: true, reach: 2.9, necks, rest: POSES }
}

/// Those that were made lately.
static MADE: Mutex<Vec<(Dressed, Arc<Figure>)>> = Mutex::new(Vec::new());

fn made(all: &[Dressed]) -> Vec<Arc<Figure>> {
    use rayon::prelude::*;
    let had = |d: &Dressed| MADE.lock().unwrap().iter().find(|x| x.0 == *d).map(|x| x.1.clone());
    let out: Vec<Arc<Figure>> = stand::hands().install(|| all.par_iter().map(|d| had(d).unwrap_or_else(|| Arc::new(figure(d)))).collect());
    *MADE.lock().unwrap() = all.iter().cloned().zip(out.iter().cloned()).collect();
    out
}

// ---- Those who film ----
/// So many along each sideline, on which line they stand, how fast they go, and how many poses of theirs are steps.
const FILMS: usize = 2;
const FILM: f32 = WIDE + 2.45;
const FILM_FAST: f32 = 2.6;
const FILM_STEPS: u8 = 8;
/// How far a step of theirs takes them (m, for all of the poses once round).
const FILM_STRIDE: f32 = 0.50 / 0.60;

/// Two people with a camera on their shoulder: standing in two ways, and walking.
static FILMERS: LazyLock<Vec<Arc<Figure>>> = LazyLock::new(|| {
    use crate::acting;
    use margins::crew::{Look as Face, Suit};
    let (p, m) = margins::sets::props();
    // (On the right shoulder; one hand at the lens, the other one under it.)
    let on = Vec3::new(0.055, 1.075, 0.215);
    let v = Vec3::new;
    let hold = |a: &margins::actor::Act| (margins::actor::Act { hands: [[v(0.250, 1.110, 0.320), v(-0.2, -1.0, 0.5), v(0.55, 0.60, -0.45), v(0.4, 0.2, 1.0)], [v(0.290, 1.050, 0.120), v(-0.3, -1.0, -0.2), v(0.60, 0.55, 0.40), v(0.3, -0.6, -0.4)]], ..*a }, 0.0);
    let mut acts = vec![hold(&acting::STAND), hold(&margins::actor::Act { chest: Vec3::new(2.0, 5.0, -5.0), ..acting::STAND })];
    acts.extend((0..FILM_STEPS).map(|k| hold(&acting::walking(k as f32 / FILM_STEPS as f32, 0.50))));
    (0..2u64).map(|k| {
        let look = Face { gear: 0, cut: 4, ..Face::fresh(91 + 7 * k, k == 0, 1, 2 + 4 * k as u8) };
        Arc::new(crate::fans::person(&look, &Suit([[36, 38, 50], [92, 96, 112], [226, 190, 70]]), "calm", &acts, [0, 4, 0, 0], false, Some((&m, p.shoulder, on))))
    }).collect()
});

/// Somebody with a camera: where they are along their sideline and away from the middle, which way they look.
struct Filmer {
    club: usize,
    figure: u16,
    /// How far from the ball they like to be.
    off: f32,
    at: Vec2,
    yaw: f32,
    gait: f32,
    pace: f32,
}

// ---- What they do ----
/// Where somebody is on their way through the tent.
#[derive(Clone, Copy, PartialEq, Debug)]
enum Trip {
    No,
    /// To the aisle, along it to the tent, and in.
    There(u8),
    /// In there, until then.
    In(f32),
    Back(u8),
}

struct Man {
    /// Which one of their club, and which figure.
    k: usize,
    figure: u16,
    /// Where they stand (along the sideline, away from the middle of the field), and where they are just now.
    spot: Vec2,
    at: Vec2,
    yaw: f32,
    trip: Trip,
    idle: u8,
    /// From which pose to which, since when, and how long that takes.
    from: u8,
    to: u8,
    since: f32,
    long: f32,
    /// How far through two steps they are, and how fast they go.
    gait: f32,
    pace: f32,
    /// How easily something gets to them (0 to 1).
    own: f32,
    leg: f32,
    /// The material of their unit, and how far its head is turned.
    material: u32,
    look: [f32; 2],
    out: bool,
}

/// Everybody beside the field (a resource).
pub struct Sideline {
    men: [Vec<Man>; 2],
    films: Vec<Filmer>,
    first: usize,
    clock: f32,
    dice: Dice,
    /// Who goes to the tent next, not before then.
    next: [f32; 2],
    glow: [f32; 2],
    /// The light in each tent, and what shines there.
    lamps: [Option<Entity>; 2],
    play: u32,
    begun: bool,
}

/// Puts everybody there who isn't on the field, beside those in the stands.
pub fn come(w: &mut World, fixture: Option<&Fixture>) {
    let Some(p) = w.query_ref::<&Play>().next().copied() else { return };
    let Some(parts) = w.try_resource::<Parts>().map(|p| p.0.clone()) else { return };
    if w.try_resource::<Throng>().is_none() || p.drill != play::MATCH {
        return;
    }
    let has = [0, 1].map(|c| play::squad(&parts, c).count()).into_iter().min().unwrap_or(0);
    let size = wear::Size::of(p.eleven != 0, has);
    let shop = w.query_ref::<&Shop>().next().copied();
    let cast = margins::cast::of(w).is_some();
    // (The same material as on the field.)
    let of = |name: &str| w.try_resource::<Materials>().and_then(|m| m.0.iter().position(|m| m.name == name)).map_or(0, |k| k as u32 + 1);
    let mut dice = Dice(0x7A1E ^ p.clubs[0] << 8 ^ p.clubs[1]);
    let (mut all, mut men): (Vec<Dressed>, [Vec<Man>; 2]) = Default::default();
    for side in 0..2 {
        let club = p.clubs[side] as usize;
        for k in size.all() {
            let Some(part) = play::robot(&parts, cast || fixture.is_some(), side as u32, k, size) else { continue };
            let name = &parts[part].name;
            let number: u32 = name.rsplit('_').next().and_then(|n| n.parse().ok()).unwrap_or(0);
            let d = match fixture.and_then(|f| f.who[side].iter().find(|d| name.ends_with(&d.robot()))) {
                Some(d) => Dressed { spec: d.spec, paint: d.paint.clone(), number, worn: stand::steps(&d.worn) },
                None => {
                    let Some((_, spec)) = SQUADS[club % SQUADS.len()].iter().find(|x| x.0 == number) else { continue };
                    Dressed { spec: *spec, paint: Paint::club(club, false), number, worn: shop.map_or([0.0; ZONES], |s| stand::steps(&s.worn[side][k])) }
                }
            };
            men[side].push(Man { k, figure: all.len() as u16, spot: Vec2::ZERO, at: Vec2::ZERO, yaw: 0.0, trip: Trip::No, idle: (dice.roll() * SORTS as f32) as u8 % SORTS as u8, from: 0, to: 0, since: 0.0, long: 0.5 + 4.0 * dice.roll(), gait: dice.roll(), pace: 0.0, own: dice.roll(), leg: 1.0, material: of(name), look: [0.0; 2], out: true });
            all.push(d);
        }
    }
    let t = std::time::Instant::now();
    let figures = made(&all);
    for m in men.iter_mut().flatten() {
        // (How far its feet go apart when it walks says how long its legs are.)
        let f = &figures[m.figure as usize];
        let far = |k: u8| { let p = &f.poses[(WALK + k) as usize]; let low = |s: f32| p.iter().filter(|q| q.0.y < 0.12 && q.0.z * s > 0.0).map(|q| q.0.x).fold(-9.0f32, f32::max); (low(1.0) - low(-1.0)).abs() };
        m.leg = (far(0) / (2.0 * STRIDE as f32)).clamp(0.6, 1.8);
        (m.from, m.to) = (2 * m.idle, 2 * m.idle + 1);
    }
    eprintln!("[margins] {} units beside the field: {:?}, {} points", all.len(), t.elapsed(), figures.iter().map(|f| f.paint.len()).sum::<usize>());
    // Room for as many as are ever there at once: spread unevenly, in one loose row, with a gap before the tent.
    for m in men.iter_mut() {
        let n = m.len();
        let mut order: Vec<usize> = (0..n).collect();
        for i in (1..n).rev() {
            order.swap(i, (dice.roll() * (i + 1) as f32) as usize % (i + 1));
        }
        let gaps: Vec<f32> = (0..n).map(|_| 0.6 + 1.2 * dice.roll()).collect();
        let sum: f32 = gaps.iter().sum();
        let mut x = 0.0;
        for (i, g) in order.into_iter().zip(gaps) {
            x += g / sum;
            // (Nobody stands before the tent.)
            let along = -ALONG + (2.0 * ALONG - DOOR) * (x - 0.5 * g / sum);
            let along = if along > TENT - 0.5 * DOOR { along + DOOR } else { along };
            m[i].spot = Vec2::new(along, FRONT + (BACK - FRONT) * dice.roll());
            m[i].at = m[i].spot;
        }
    }
    let lamps = [0, 1].map(|c| tent(w, &p, c));
    let Some(t) = w.try_resource_mut::<Throng>() else { return };
    let crowd = margins::seats::SORTS;
    let units = figures.len();
    t.figures = Arc::new(t.figures.iter().take(crowd).cloned().chain(figures).chain(FILMERS.iter().cloned()).collect());
    let films: Vec<Filmer> = (0..2 * FILMS).map(|i| Filmer { club: i / FILMS, figure: (crowd + units + (i + i / FILMS) % 2) as u16, off: [-7.5, 5.0][i % FILMS] + 3.0 * dice.roll(), at: Vec2::new([-9.0, 9.0][i % FILMS], FILM), yaw: -0.5 * std::f32::consts::PI, gait: 0.0, pace: 0.0 }).collect();
    men.iter_mut().flatten().for_each(|m| m.figure += crowd as u16);
    let first = margins::seats::SEATING.all.len();
    t.all.truncate(first);
    t.all.extend(men.iter().flatten().map(|m| One { figure: m.figure, size: 0.0, material: m.material, ..Default::default() }));
    t.all.extend(films.iter().map(|m| One { figure: m.figure, size: 0.0, ..Default::default() }));
    w.insert_resource(Sideline { men, films, first, clock: 0.0, dice, next: if std::env::var_os("MARGINS_TENT").is_some() { [0.0; 2] } else { [6.0, 9.0] }, glow: [0.0; 2], lamps, play: u32::MAX, begun: false });
}

/// A club's tent; what comes back is what shines in it.
fn tent(w: &mut World, p: &Play, club: usize) -> Option<Entity> {
    let s = if club == 0 { 1.0f32 } else { -1.0 };
    let c = &CLUBS[p.clubs[club] as usize % CLUBS.len()];
    // (Seen from the field its front is at the origin; it goes away from there.)
    let turn = if s > 0.0 { Quat::IDENTITY } else { Quat::from_rotation_y(std::f32::consts::PI) };
    crate::bowl::tent(w, turn * Vec3::new(TENT, 0.0, TENT_FRONT), turn, TENT_SIZE, [c.color, c.second, c.dark])
}

impl Sideline {
    /// Which of them go to the tent, and who stands where; `still`: something is shown again, and nobody walks for that.
    fn step(&mut self, w: &mut World, dt: f32, eye: Option<Vec3>, still: bool) {
        let Some(p) = w.query_ref::<&Play>().next().copied() else { return };
        let side = crate::lens::side(w);
        self.clock += dt;
        let ball = w.query_ref::<(&Ball, &Transform)>().next().map_or(Vec3::ZERO, |x| x.1.pos) * Vec3::new(side, 1.0, side);
        // Whoever is on the field, and where.
        let mut on: [Vec<usize>; 2] = Default::default();
        let mut near = Vec::new();
        for (_, a) in w.query_ref::<(Entity, &Athlete)>() {
            on[wear::club(&p, a)].push(a.which as usize);
        }
        // (Where they are and where they will be in a moment: whoever comes running has room by the time they are there.)
        for (l, t, v) in w.query_ref::<(&Limb, &Transform, &Velocity)>() {
            if l.limb == margins::body::PELVIS as u32 {
                let (at, goes) = (Vec2::new(t.pos.x, t.pos.z) * side, Vec2::new(v.lin.x, v.lin.z) * side);
                for ahead in [0.0, 0.35, 0.7] {
                    let q = at + goes * ahead;
                    if q.y.abs() > WIDE + 0.5 && q.y.abs() < WIDE + 9.0 {
                        near.push(q);
                    }
                }
            }
        }
        // (And whoever films from there: nobody stands before the camera, and nobody in it.)
        let seen_from = eye.filter(|e| e.y < 3.0 && e.z.abs() > WIDE && e.z.abs() < WIDE + 12.0 && ball.is_finite()).map(|e| Vec2::new(e.x, e.z) * side);
        let shop = w.query_ref::<&Shop>().next().copied();
        let moods = moods(w);
        let anew = self.play != p.count;
        self.play = p.count;
        for club in 0..2 {
            let s = if club == 0 { 1.0f32 } else { -1.0 };
            let men = &mut self.men[club];
            // Who comes off and who goes on.
            let come = men.iter().filter(|m| m.out && !on[club].contains(&m.k)).count();
            for m in men.iter_mut() {
                let out = on[club].contains(&m.k);
                if out && !m.out {
                    m.trip = Trip::No;
                } else if !out && m.out {
                    // (From the field, unless all of this is only shown again or has just begun.)
                    let walks = self.begun && !still && anew && come < 12;
                    m.at = if walks { Vec2::new(m.spot.x * 0.6 + ball.x * 0.4, WIDE + 0.4 + 1.6 * m.own) } else { m.spot };
                    m.yaw = if walks { 0.5 * std::f32::consts::PI } else { -0.5 * std::f32::consts::PI };
                    (m.from, m.to, m.since, m.long) = (2 * m.idle, 2 * m.idle + 1, self.clock, 1.0 + 3.0 * m.own);
                }
                m.out = out;
            }
            // Whoever has it worst goes in, one at a time.
            // (MARGINS_TENT: everybody needs it, to look at.)
            let all = std::env::var_os("MARGINS_TENT").is_some() as u32 as f32;
            let worn = |k: usize| all + shop.map_or(0.0, |s| s.worn[club][k].iter().map(|w| if *w >= 1.0 { 0.0 } else { *w }).sum::<f32>());
            let busy = men.iter().any(|m| m.trip != Trip::No);
            if !busy && !still && self.clock > self.next[club] {
                let who = men.iter().enumerate().filter(|m| !m.1.out && worn(m.1.k) > 0.03).max_by(|a, b| worn(a.1.k).total_cmp(&worn(b.1.k))).map(|x| x.0);
                match who {
                    Some(i) if self.dice.roll() < 0.8 => men[i].trip = Trip::There(0),
                    // (Not always the same one.)
                    Some(_) => {
                        let all: Vec<usize> = (0..men.len()).filter(|i| !men[*i].out && worn(men[*i].k) > 0.03).collect();
                        men[all[(self.dice.roll() * all.len() as f32) as usize % all.len()]].trip = Trip::There(0);
                    }
                    None => {}
                }
                self.next[club] = self.clock + 3.0;
            }
            let ats: Vec<Vec2> = men.iter().map(|m| if m.out { Vec2::splat(1e6) } else { m.at }).collect();
            let mut inside = all > 0.0 && std::env::var("MARGINS_TENT").is_ok_and(|x| x == "2");
            for (i, m) in men.iter_mut().enumerate() {
                if m.out {
                    continue;
                }
                // Where to.
                let x = TENT;
                let (to, fast) = match m.trip {
                    Trip::No => (m.spot, 3.2),
                    Trip::There(0) | Trip::Back(2) => (Vec2::new(m.spot.x, AISLE), 1.7),
                    Trip::There(1) | Trip::Back(1) => (Vec2::new(x, AISLE), 1.7),
                    Trip::There(_) | Trip::In(_) => (Vec2::new(x, TENT_FRONT + 1.35), 1.4),
                    Trip::Back(_) => (Vec2::new(x, AISLE), 1.4),
                };
                let d = to - m.at;
                match m.trip {
                    Trip::There(n) if d.length() < 0.15 => m.trip = if n >= 2 { Trip::In(self.clock + 7.0 + 6.0 * self.dice.roll()) } else { Trip::There(n + 1) },
                    Trip::In(until) if self.clock > until => m.trip = Trip::Back(0),
                    Trip::Back(n) if d.length() < 0.15 => {
                        m.trip = if n >= 2 { Trip::No } else { Trip::Back(n + 1) };
                        if n >= 2 {
                            self.next[club] = self.clock + 2.0 + 7.0 * self.dice.roll();
                        }
                    }
                    _ => {}
                }
                inside |= matches!(m.trip, Trip::In(_));
                let walks = m.trip != Trip::No;
                let mut v = (d * 2.4).clamp_length_max(fast);
                if walks {
                    v = d.normalize_or_zero() * fast * (d.length() * 3.0).min(1.0);
                }
                // Out of each other's way, and out of the way of whoever comes flying.
                let mut away = Vec2::ZERO;
                for (j, o) in ats.iter().enumerate() {
                    let e = m.at - *o;
                    let l = e.length();
                    if j != i && l < APART {
                        away += if l > 1e-3 { e / l } else { Vec2::X } * (APART - l) * if walks { 1.2 } else { 4.5 };
                    }
                }
                // (Whoever films looks at the ball, and may be on their way out of somebody's.)
                for f in self.films.iter().filter(|f| f.club == club) {
                    let e = m.at - f.at;
                    let l = e.length();
                    if l < 0.9 {
                        away += e.normalize_or(Vec2::X) * (0.9 - l) * 9.0;
                    }
                }
                for o in &near {
                    let e = m.at - Vec2::new(o.x * s, o.y * s);
                    let l = e.length();
                    if l < 2.4 {
                        away += e.normalize_or(Vec2::Y) * (2.4 - l) * 5.0;
                    }
                }
                if let Some(e) = seen_from.map(|e| e * s).filter(|e| e.y > 0.0) {
                    let to = (Vec2::new(ball.x * s, ball.z * s) - e).normalize_or(Vec2::NEG_Y);
                    let d = m.at - e;
                    let (ahead, off) = (d.dot(to), to.perp_dot(d));
                    // (Out of the picture to whichever side is nearer; what is behind the camera stays.)
                    let room = 0.9 + 0.42 * ahead.max(0.0);
                    if (-0.7..7.0).contains(&ahead) && off.abs() < room {
                        away += to.perp() * off.signum() * (room - off.abs()) * 6.0;
                    }
                }
                let hurries = away.length() > 1.5;
                v += away;
                if !walks && d.length() < 0.25 && away.length() < 0.25 {
                    v = Vec2::ZERO;
                }
                let v = v.clamp_length_max(if hurries { 6.5 } else { 4.5 });
                m.at += v * dt;
                if !walks {
                    // (The bench and the tent stay clear.)
                    m.at.y = m.at.y.min(AISLE + 0.25);
                }
                m.pace += (v.length() - m.pace) * (1.0 - (-9.0 * dt).exp());
                // Which way they look: where they go, or at the ball.
                let b = Vec2::new(ball.x * s, ball.z * s) - m.at;
                let look = if m.pace > 0.9 && v.length() > 0.5 { v } else if inside && matches!(m.trip, Trip::In(_)) { Vec2::NEG_Y } else { Vec2::new(b.x.clamp(-1.6 * b.y.abs() - 2.0, 1.6 * b.y.abs() + 2.0), b.y.min(-1.0)) };
                let want = (-look.y).atan2(look.x);
                let turn = crate::lens::around(0.0, want - m.yaw);
                // (Not for every step of the ball.)
                if turn.abs() > 0.22 || m.pace > 0.6 {
                    m.yaw = crate::lens::around(0.0, m.yaw + turn * (1.0 - (-if m.pace > 0.6 { 7.0 } else { 2.2 } * dt).exp()));
                }
                // Its head goes after the ball by itself, as far as a neck does.
                let to = Vec3::new(b.x, ball.y - 1.75, b.y);
                let side_ = crate::lens::around(0.0, (-to.z).atan2(to.x) - m.yaw);
                let sees = matches!(m.trip, Trip::No) && side_.abs() < 2.0 && m.own * 7.0 % 1.0 > 0.12;
                let want = if sees { [side_.clamp(-1.1, 1.1), to.y.atan2(b.length().max(1.0)).clamp(-0.35, 0.6)] } else { [0.0; 2] };
                let ease = 1.0 - (-(3.0 + 4.0 * m.own) * dt).exp();
                (0..2).for_each(|k| m.look[k] += (want[k] - m.look[k]) * ease);
                m.gait = (m.gait + m.pace * dt / (4.0 * STRIDE as f32 * m.leg)).fract();
                if self.clock - m.since >= m.long {
                    m.does(self.clock, moods[club], &mut self.dice);
                }
            }
            // Its light: it works in there.
            let now = if inside { 1.0f32 } else { 0.0 };
            self.glow[club] += (now - self.glow[club]) * (1.0 - (-3.0 * dt).exp());
        }
        self.shines(w, dt, side, still);
        self.films(dt, &ball, &near);
        self.begun = true;
        let Some(t) = w.try_resource_mut::<Throng>() else { return };
        let half = if side < 0.0 { std::f32::consts::PI } else { 0.0 };
        // (They are the last ones, however many sit in the stands.)
        let first = self.first.min(t.all.len().saturating_sub(self.men.iter().map(|l| l.len()).sum::<usize>() + self.films.len()));
        for (club, (one, m)) in t.all[first..].iter_mut().zip(self.men.iter().enumerate().flat_map(|(c, l)| l.iter().map(move |m| (c, m)))).map(|(o, (c, m))| (c, (o, m))) {
            let s = if club == 0 { 1.0f32 } else { -1.0 };
            let at = Vec3::new(m.at.x * s * side, 0.0, m.at.y * s * side);
            one.size = if m.out { 0.0 } else { 1.0 };
            one.look = m.look;
            one.at = at;
            one.yaw = m.yaw + half + if s < 0.0 { std::f32::consts::PI } else { 0.0 };
            if m.pace > 0.35 {
                let g = m.gait * STEPS as f32;
                let i = g as u8 % STEPS;
                (one.poses, one.mix) = ([WALK + i, WALK + (i + 1) % STEPS], g.fract());
            } else {
                let u = ((self.clock - m.since) / m.long.max(1e-3)).clamp(0.0, 1.0);
                (one.poses, one.mix) = ([m.from, m.to], u * u * (3.0 - 2.0 * u));
            }
        }
        let last = t.all.len().saturating_sub(self.films.len());
        for (one, m) in t.all[last..].iter_mut().zip(&self.films) {
            let s = if m.club == 0 { 1.0f32 } else { -1.0 };
            let at = Vec3::new(m.at.x * s * side, 0.0, m.at.y * s * side);
            one.size = 1.0;
            one.at = at;
            one.yaw = m.yaw + half + if s < 0.0 { std::f32::consts::PI } else { 0.0 };
            (one.poses, one.mix) = if m.pace > 0.3 {
                let g = m.gait * FILM_STEPS as f32;
                let i = g as u8 % FILM_STEPS;
                ([2 + i, 2 + (i + 1) % FILM_STEPS], g.fract())
            } else {
                ([0, 1], 0.5 + 0.5 * (self.clock * 0.7 + m.off).sin())
            };
        }
    }

    /// Whoever films goes along with the ball, and out of the way of everybody who comes near.
    fn films(&mut self, dt: f32, ball: &Vec3, near: &[Vec2]) {
        let ats: Vec<(usize, Vec2)> = self.films.iter().map(|f| (f.club, f.at)).collect();
        let men = &self.men;
        for (i, f) in self.films.iter_mut().enumerate() {
            let s = if f.club == 0 { 1.0f32 } else { -1.0 };
            let b = Vec2::new(ball.x * s, ball.z * s);
            // (In no hurry: only once it is some way off.)
            let to = Vec2::new((b.x + f.off * s).clamp(-ALONG - 6.0, ALONG + 6.0), FILM);
            let d = to - f.at;
            let goes = d.x.abs() > if f.pace > 0.5 { 0.4 } else { 3.0 } || d.y.abs() > 0.15;
            let mut v = if goes { Vec2::new(d.x * 1.2, d.y * 2.5).clamp_length_max(FILM_FAST) } else { Vec2::ZERO };
            for o in near {
                let e = f.at - Vec2::new(o.x * s, o.y * s);
                if e.length() < 2.8 {
                    v += Vec2::new(e.x * 0.6, e.y.abs().max(0.5)).normalize() * (2.8 - e.length()) * 3.5;
                }
            }
            for (j, (club, o)) in ats.iter().enumerate() {
                let e = f.at - *o;
                if j != i && *club == f.club && e.length() < 1.6 {
                    v.x += if e.x >= 0.0 { 1.0 } else { -1.0 } * (1.6 - e.length()) * 3.0;
                }
            }
            // (Somebody jogs in from the field: they wait, or step aside.)
            for m in men[f.club].iter().filter(|m| !m.out) {
                let e = f.at - m.at;
                if e.length() < 1.15 {
                    v += e.normalize_or(Vec2::X) * (1.15 - e.length()) * 9.0;
                }
            }
            let v = v.clamp_length_max(4.5);
            f.at += v * dt;
            // (Never in among those who stand behind them.)
            f.at.y = f.at.y.min(FRONT - 0.55);
            f.pace += (v.length() - f.pace) * (1.0 - (-8.0 * dt).exp());
            let look = if f.pace > 0.6 && v.length() > 0.4 { v } else { b - f.at };
            let turn = crate::lens::around(0.0, (-look.y).atan2(look.x) - f.yaw);
            f.yaw = crate::lens::around(0.0, f.yaw + turn * (1.0 - (-5.0 * dt).exp()));
            f.gait = (f.gait + f.pace * dt / FILM_STRIDE).fract();
        }
    }

    /// What comes out of the tents.
    fn shines(&mut self, w: &mut World, dt: f32, side: f32, still: bool) {
        for club in 0..2 {
            let s = if club == 0 { side } else { -side };
            // (An arc: it burns, and goes out for a moment.)
            let t = self.clock * 1.0 + 17.0 * club as f32;
            let beat = 0.62 + 0.38 * (t * 23.0).sin() * (t * 37.7).sin();
            let burns = (t * 0.9).sin() + 0.6 * (t * 2.3).sin() > -0.35;
            let up = self.glow[club] * if burns { beat } else { 0.22 };
            if let Some(m) = self.lamps[club].and_then(|e| w.get_mut::<Material>(e)) {
                m.color = Vec3::new(1.0, 0.50, 0.18).lerp(Vec3::new(0.72, 0.80, 0.95), if burns { beat * beat * 0.8 } else { 0.0 }) * up.max(0.02);
            }
            let at = Vec3::new(TENT * s, 1.5, (TENT_FRONT + 0.2) * s);
            if let Some(l) = w.try_resource_mut::<Look>() {
                let color = Vec3::new(1.0, 0.72, 0.42).lerp(Vec3::new(0.70, 0.85, 1.0), if burns { beat * 0.7 } else { 0.0 });
                let mark = GLOWS + 0.01 * club as f32;
                let own = LightDef { at, color, intensity: 55.0 * up, range: mark, dusk: false };
                match l.0.lights.iter_mut().find(|x| x.range == mark) {
                    Some(x) => *x = own,
                    None => l.0.lights.push(own),
                }
            }
            if self.glow[club] > 0.5 && burns && !still && self.dice.roll() < 40.0 * dt {
                let (x, y) = (self.dice.roll() - 0.5, self.dice.roll());
                if let Some(f) = w.try_resource_mut::<Fx>() {
                    let from = Vec3::new((TENT + 1.3 * x) * s, 0.7 + 1.3 * y, (TENT_FRONT + 0.25) * s);
                    f.spark(from, Vec3::new(1.4 * x, 1.0 + 1.2 * y, -2.6 * s), 4 + (9.0 * self.dice.roll()) as u32, if beat > 0.7 { Vec3::new(0.75, 0.88, 1.0) } else { wear::GOLD }, 0.0);
                }
            }
        }
    }
}

impl Man {
    /// What comes after what they have just done.
    fn does(&mut self, clock: f32, mood: f32, dice: &mut Dice) {
        let (a, b) = (dice.roll(), dice.roll());
        let quick = 0.8 + 0.5 * b;
        let m = mood * (0.6 + 0.7 * self.own);
        let at = self.to;
        let rest = 2 * self.idle + (at == 2 * self.idle) as u8;
        let (to, long) = if m > 0.55 {
            match at {
                PALMS => (CLAPS, 0.13 * quick),
                CLAPS if a < 0.75 => (PALMS, 0.16 * quick),
                HIGH if a < 0.6 => (SPREAD, 0.30 * quick),
                SPREAD | FISTS if a < 0.6 => (HIGH, 0.26 * quick),
                _ => (if a < 0.35 { HIGH } else if a < 0.6 { FISTS } else if a < 0.9 { PALMS } else { POINTS }, 0.34 * quick),
            }
        } else if m > 0.22 {
            match at {
                PALMS => (CLAPS, 0.14 * quick),
                CLAPS if a < 0.80 => (PALMS, 0.17 * quick),
                _ if a < 0.55 => (PALMS, 0.45 * quick),
                _ => (rest, 1.4 * quick),
            }
        } else if m < -0.30 {
            (if a < 0.45 { HEAD } else { DROOPS }, 0.7 * quick + 1.2 * b)
        } else if at >= PALMS {
            (2 * self.idle, 0.6 * quick)
        } else if at / 2 != self.idle || a < 0.12 {
            // (Now and then they stand some other way.)
            self.idle = (b * SORTS as f32) as u8 % SORTS as u8;
            (2 * self.idle, 0.8 * quick)
        } else {
            (rest, 1.8 + 3.0 * b)
        };
        (self.from, self.to, self.since, self.long) = (at, to, clock, long);
    }
}

/// The marks of the light around the referees (see [`GLOWS`]).
const TORN: f32 = 4.2;

/// What shines out of a referee who has come apart: cyan and pink, onto the grass and whoever ran through it. It goes by what
/// is there to be seen of them, so it is gone with it, also while a play is shown again.
fn flickers(w: &mut World) {
    let mut all = [(Vec3::ZERO, Vec3::ZERO, 0.0f32); margins::refs::REFS];
    for (b, t) in w.query_ref::<(&margins::refs::Bit, &russet_core::components::Transform)>() {
        // (Two halves of each colour, where nobody sees them unless they show.)
        if (2..6).contains(&b.kind) && t.pos.y > -10.0 {
            let x = &mut all[b.of as usize % margins::refs::REFS];
            x.0 += t.pos;
            x.1 += if b.kind < 4 { Vec3::new(0.10, 0.85, 1.0) } else { Vec3::new(1.0, 0.16, 0.62) };
            x.2 += 1.0;
        }
    }
    let Some(l) = w.try_resource_mut::<Look>() else { return };
    // (Whoever is whole gives no light at all.)
    l.0.lights.retain(|x| !(TORN..TORN + 0.1).contains(&x.range));
    for (k, (at, color, n)) in all.into_iter().enumerate().filter(|(_, x)| x.2 > 0.0) {
        l.0.lights.push(LightDef { at: Vec3::new(at.x / n, 1.25, at.z / n), color: color / n, intensity: 4.5 * n, range: TORN + 0.01 * k as f32, dusk: false });
    }
}

/// Lets them live on for so long (s). `eye`: from where it is seen; `still`: a play is shown again.
pub fn step(w: &mut World, dt: f32, eye: Option<Vec3>, still: bool) {
    let Some(mut s) = w.remove_resource::<Sideline>() else { return };
    s.step(w, dt, eye, still);
    w.insert_resource(s);
    flickers(w);
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Through a few plays nobody beside the field stands in anybody else, they keep off it, and whoever is worn gets to
    /// the tent and back out of it.
    #[test]
    fn nobody_stands_in_anybody() {
        let mut app = crate::alone(77, crate::ELEVEN, [0; 2], margins::stage::FIRST).unwrap();
        crate::bowl::rise(&mut app, margins::stage::FIRST);
        // (Some have had a hard week.)
        (0..4).for_each(|_| app.frame(app.cfg.fixed_ns));
        let e = app.world.query_ref::<(Entity, &Shop)>().next().map(|x| x.0).unwrap();
        if let Some(s) = app.world.get_mut::<Shop>(e) {
            s.worn.iter_mut().for_each(|c| c.iter_mut().skip(22).for_each(|w| w[1] = 0.5));
        }
        come(&mut app.world, None);
        let (mut least, mut film, mut nearest, mut trips, mut spent) = (9.0f32, 9.0f32, 99.0f32, 0, std::time::Duration::ZERO);
        let mut close = 0;
        for n in 0..5400 {
            app.frame(app.cfg.fixed_ns);
            if n % 2 != 0 {
                continue;
            }
            let t = std::time::Instant::now();
            step(&mut app.world, 1.0 / 60.0, None, false);
            spent += t.elapsed();
            let s = app.world.resource::<Sideline>();
            for club in 0..2 {
                let men: Vec<&Man> = s.men[club].iter().filter(|m| !m.out).collect();
                trips += men.iter().filter(|m| matches!(m.trip, Trip::In(_))).count();
                for (i, a) in men.iter().enumerate() {
                    nearest = nearest.min(a.at.y);
                    for b in &men[i + 1..] {
                        let d = a.at.distance(b.at);
                        least = least.min(d);
                        close += (d < 0.75) as u32;
                    }
                    for f in s.films.iter().filter(|f| f.club == club) {
                        film = film.min(f.at.distance(a.at));
                    }
                }
            }
        }
        println!("nearest two {least:.2} m ({close} times under 0.75), to a camera {film:.2} m, {:.2} m off the line, in the tent for {} s, {:?} a frame", nearest - WIDE, trips / 60, spent / 2700);
        assert!(least > 0.55 && close < 60 && film > 0.45 && nearest > WIDE + 0.2 && trips > 300);
    }
}
