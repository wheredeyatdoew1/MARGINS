//! How a player moves with nobody in the way: `margins lane`. A script holds the stick, and what comes of it is measured
//! the way a hand on it feels it: how long until it goes, stops and turns, and what the feet do meanwhile.

use crate::game;
use glam::Vec3;
use margins::body::{self, foot, shin, top_speed};
use margins::play::{LANE, LIVE};
use margins::traits::{AGILITY, SPEED, STRENGTH};
use margins::{Athlete, Pad};
use russet_core::App;
use russet_core::components::{Rng, Transform, Velocity};
use russet_core::doll::{DollShape, Limb};
use russet_core::muscle::{Body, level, lowest};
use serde_json::json;

/// Seconds, stick, trigger: sprint, let go, sprint, across, back across.
const SCRIPT: [(f32, [f32; 2]); 6] = [(3.0, [1.0, 0.0]), (1.4, [0.0, 0.0]), (2.6, [1.0, 0.0]), (1.4, [0.0, 1.0]), (1.8, [0.0, -1.0]), (0.6, [0.0, 0.0])];

struct Frame {
    part: usize,
    t: f32,
    v: Vec3,
    top: f32,
    hips: f32,
    /// Per foot: how high its sole is, how fast it goes over the ground, and how high its shin's middle is.
    feet: [(f32, f32, f32); 2],
    /// Whether each carries, by the game's own reckoning, and how far the hips lean from upright.
    stands: [bool; 2],
    tips: f32,
    /// Where each foot is ahead of the hips (m).
    out: [f32; 2],
    up: bool,
}

/// The trait values it runs with: a good one, the same all the time.
pub fn settle(app: &mut App) {
    settled(app, 80.0);
}

pub fn settled(app: &mut App, agility: f32) {
    for a in app.world.query::<&mut Athlete>() {
        for (k, v) in [(SPEED, 80.0), (AGILITY, agility), (STRENGTH, 78.0)] {
            (a.top[k], a.gap[k]) = (v, 0.0);
        }
        a.form = 0.0;
    }
}

/// Holds the stick as the script has it at `t` seconds; false once it is over.
pub fn hold(app: &mut App, t: f32) -> Option<usize> {
    let mut left = t;
    for (k, (long, go)) in SCRIPT.iter().enumerate() {
        if left < *long {
            let e = game(app).0;
            app.world.insert(e, Pad { go: *go, run: if *go == [0.0; 2] { 0.0 } else { 1.0 }, ..Default::default() });
            return Some(k);
        }
        left -= long;
    }
    None
}

/// What a film of one robot shows: the measured run (0), turns (1), or jukes (2).
/// In the open field: straight at whoever is there, and `buttons` once they are near; whoever has the ball goes on
/// past them.
pub fn meets(app: &mut App, buttons: u32, near: f32) {
    let (e, p) = game(app);
    let at = |who: margins::Id| crate::eye::limb(&app.world, who, body::PELVIS);
    let them = app.world.query_ref::<(russet_ecs::Entity, &Athlete)>().map(|(e, _)| [e.index, e.generation]).find(|i| *i != p.human);
    let (Some(me), Some(them)) = (at(p.human), them.and_then(at)) else { return };
    let d = level(them.0 - me.0);
    let to = (d + level(them.1) * 0.12).normalize_or_zero();
    let past = p.side == 0 && (p.tally[margins::play::HITS] > 0 || buttons == margins::ARM);
    let go = if past { [1.0, if buttons == margins::ARM { (d.z - 0.9) * 0.4 } else { 0.0 }] } else { [to.x, to.z] };
    app.world.insert(e, Pad { go, look: go, run: 1.0, buttons: if d.length() < near { buttons } else { 0 }, ..Default::default() });
}

pub fn show(app: &mut App, moves: u32, t: f32) {
    let e = game(app).0;
    let pad = match moves {
        0 => {
            hold(app, t);
            return;
        }
        1 => Pad { go: if t < 1.6 { [1.0, 0.0] } else if t < 3.2 { [0.0, -1.0] } else if t < 4.8 { [0.0, 1.0] } else { [-1.0, 0.0] }, ..Default::default() },
        3 => Pad { go: [1.0, 0.0], buttons: if (t - 1.2).rem_euclid(1.7) < 0.08 { margins::JUMP } else { 0 }, ..Default::default() },
        _ => {
            let k = ((t - 1.5) / 1.3).floor();
            let on = t >= 1.5 && t - 1.5 - 1.3 * k < 0.08;
            Pad { go: [1.0, 0.0], aim: if on { [[0.0, 1.0], [0.0, -1.0], [-1.0, 0.0]][k as usize % 3] } else { [0.0; 2] }, ..Default::default() }
        }
    };
    app.world.insert(e, Pad { run: 1.0, ..pad });
}

/// Flat out, then over nobody: how high its lower foot is while it is over them, how long it flies, what is left of
/// its speed, and how often it doesn't come down on its feet. All seven robots, `n` times.
pub fn hurdle(agility: f32, n: u64) -> Result<serde_json::Value, String> {
    use rayon::prelude::*;
    let one = |seed: u64| -> Result<[f32; 5], String> {
        let mut app = crate::alone(500 + seed, LANE, [(seed % 7) as u32 + 1, 0], margins::stage::FIRST)?;
        let (e, mut p) = game(&app);
        p.auto = 0;
        app.world.insert(e, p);
        while game(&app).1.phase != LIVE {
            app.frame(app.cfg.frame_ns);
        }
        settled(&mut app, agility);
        app.world.insert(e, Pad { go: [1.0, 0.0], run: 1.0, ..Default::default() });
        (0..90 + (seed % 17) as u32).for_each(|_| app.frame(app.cfg.frame_ns));
        let feet = |app: &App| [0, 1].map(|k| crate::eye::limb(&app.world, game(app).1.human, foot(k)).map_or(0.0, |x| x.0.y)).into_iter().fold(f32::MAX, f32::min);
        let speed = |app: &App| crate::eye::limb(&app.world, game(app).1.human, body::PELVIS).map_or(0.0, |x| level(x.1).length());
        // (Three of them: the later ones begin wherever in its stride the one before left it.)
        let (mut high, mut air, mut low, mut fell) = (0.0f32, 0, 1.0f32, 0);
        for nth in 0..3 {
            let (v0, mut fall) = (speed(&app), false);
            app.world.insert(e, Pad { go: [1.0, 0.0], run: 1.0, buttons: margins::JUMP, ..Default::default() });
            for k in 0..80 + (seed * 5 + nth * 7) % 23 {
                app.frame(app.cfg.frame_ns);
                if k == 3 {
                    app.world.insert(e, Pad { go: [1.0, 0.0], run: 1.0, ..Default::default() });
                }
                high = high.max(feet(&app));
                let mode = app.world.query_ref::<&Athlete>().next().map_or(0, |a| a.mode);
                air += (mode == margins::LEAP) as u32;
                fall |= mode == margins::FALL || mode == margins::DOWN;
                if !fall {
                    low = low.min(speed(&app) / v0.max(0.1));
                }
            }
            if fall {
                fell += 1;
                break;
            }
        }
        let over = game(&app).1.tally[margins::play::HURDLES].max(1) as f32;
        Ok([high, air as f32 / 60.0 / over, low, fell as f32 / over, over])
    };
    let all = (0..n * 7).into_par_iter().map(one).collect::<Result<Vec<_>, _>>()?;
    let mean = |k: usize| (all.iter().map(|x| x[k]).sum::<f32>() / all.len() as f32 * 100.0).round() / 100.0;
    Ok(json!({"agility": agility, "foot_m": mean(0), "air_s": mean(1), "slowest_of_speed": mean(2), "falls": mean(3), "hurdles": mean(4)}))
}

fn look(app: &App, s: &DollShape, part: usize, t: f32) -> Option<Frame> {
    let a = app.world.query_ref::<&Athlete>().next()?;
    let mut b = Vec::new();
    for (e, l, x, v) in app.world.query_ref::<(russet_ecs::Entity, &Limb, &Transform, &Velocity)>() {
        b.push((l.limb as usize, Body { e, x: *x, v: *v, r: (x.rot * s.limbs[l.limb as usize].turn.inverse()).normalize(), hurt: 0.0 }));
    }
    b.sort_by_key(|x| x.0);
    let b: Vec<Body> = b.into_iter().map(|x| x.1).collect();
    let (_, vel) = body::weight(s, &b);
    let hips = b[body::PELVIS].x.pos;
    let way = level(vel).normalize_or(Vec3::X);
    let feet = [0, 1].map(|k| (lowest(&s.limbs[foot(k)], &b[foot(k)]), level(b[foot(k)].v.lin).length(), b[shin(k)].x.pos.y));
    Some(Frame { part, t, v: level(vel), top: top_speed(a), hips: hips.y, feet, stands: a.stands.map(|x| x == 1), tips: (b[body::PELVIS].r * Vec3::Y).angle_between(Vec3::Y).to_degrees(), out: [0, 1].map(|k| (b[foot(k)].x.pos - hips).dot(way)), up: a.mode == margins::UP })
}

pub fn lane(robot: u32) -> Result<serde_json::Value, String> {
    let mut app = crate::alone(5, LANE, [robot, 0], margins::stage::FIRST)?;
    let (e, mut p) = game(&app);
    p.auto = 0;
    app.world.insert(e, p);
    let dt = app.cfg.frame_ns as f32 * 1e-9;
    while game(&app).1.phase != LIVE {
        app.frame(app.cfg.frame_ns);
    }
    settle(&mut app);
    let (name, shape, mass) = {
        let parts = app.world.resource::<russet_core::grunge::Parts>().0.clone();
        let (k, a) = app.world.query_ref::<(&russet_core::rigid::Shape, &Athlete)>().next().map(|(s, a)| (s.hull_index(), *a)).ok_or("nobody there")?;
        (parts[k].name.clone(), parts[k].doll.clone().ok_or("no body")?, a.mass)
    };
    let mut f = Vec::new();
    let (mut t, mut part, mut from) = (0.0f32, 0, 0.0);
    while let Some(k) = hold(&mut app, t) {
        if k != part {
            (part, from) = (k, t);
        }
        app.frame(app.cfg.frame_ns);
        f.extend(look(&app, &shape, k, t - from + dt));
        t += dt;
    }
    let of = |k: usize| f.iter().filter(move |x| x.part == k);
    let when = |k: usize, is: &dyn Fn(&Frame) -> bool| of(k).find(|x| is(x)).map(|x| (x.t * 100.0).round() / 100.0);
    let round = |x: f32| (x * 100.0).round() / 100.0;
    // Flat out: the last second and a half of the first sprint.
    let run: Vec<&Frame> = of(0).filter(|x| x.t > 1.5).collect();
    let n = run.len() as f32;
    let down = |x: &(f32, f32, f32)| x.0 < 0.03;
    let mut lands = 0;
    for w in run.windows(2) {
        lands += (0..2).filter(|k| !down(&w[0].feet[*k]) && down(&w[1].feet[*k])).count();
    }
    let on: Vec<f32> = run.iter().flat_map(|x| (0..2).filter(|k| x.stands[*k]).map(|k| x.feet[k].1)).collect();
    let span = |v: &mut dyn Iterator<Item = f32>| { let (a, b) = v.fold((f32::MAX, f32::MIN), |m, x| (m.0.min(x), m.1.max(x))); b - a };
    let most = |v: &mut dyn Iterator<Item = f32>| v.fold(f32::MIN, f32::max);
    let stop: f32 = of(1).map(|x| x.v.length() * dt).sum();
    Ok(json!({
        "robot": name, "kg": mass.round(),
        "start": {"half_s": when(0, &|x| x.v.x > 0.5 * x.top), "nine_tenths_s": when(0, &|x| x.v.x > 0.9 * x.top), "flat_out": round(run.iter().map(|x| x.v.length()).sum::<f32>() / n), "asked": round(run[0].top)},
        "stop": {"s": when(1, &|x| x.v.length() < 0.6), "m": round(stop)},
        "cut": {"old_way_gone_s": when(3, &|x| x.v.x < 0.2 * x.top), "new_way_s": when(3, &|x| x.v.z > 0.7 * x.top)},
        "back": {"turned_s": when(4, &|x| x.v.z < 0.0), "new_way_s": when(4, &|x| x.v.z < -0.7 * x.top)},
        "steps": {"a_second": round(lands as f32 / (n * dt)), "on_ground": round(run.iter().filter(|x| x.feet.iter().any(down)).count() as f32 / n), "slide_m_s": round(on.iter().sum::<f32>() / on.len().max(1) as f32),
            "heel_up": round(most(&mut run.iter().flat_map(|x| x.feet.map(|y| y.0)))), "shin_up": round(most(&mut run.iter().flat_map(|x| x.feet.map(|y| y.2)))),
            "reach": [round(-span(&mut run.iter().map(|x| x.out[0].min(0.0)))), round(span(&mut run.iter().map(|x| x.out[0].max(0.0))))], "bob": round(span(&mut run.iter().map(|x| x.hips))), "hips_tip": [round(run.iter().map(|x| x.tips).fold(90.0, f32::min)), round(run.iter().map(|x| x.tips).fold(0.0, f32::max))], "surge": round(span(&mut run.iter().map(|x| x.v.length())))},
        "stayed_up": f.iter().all(|x| x.up),
    }))
}

/// Twenty seconds of a stick thrown about by somebody in a hurry, whatever the traits are that day: how often they
/// fall over with nobody near.
pub fn thrown_about(seed: u64) -> Result<serde_json::Value, String> {
    let robot = (seed % 7) as u32 + 1;
    let mut app = crate::alone(1000 + seed, LANE, [robot, 0], margins::stage::FIRST)?;
    let (e, mut p) = game(&app);
    p.auto = 0;
    app.world.insert(e, p);
    while game(&app).1.phase != LIVE {
        app.frame(app.cfg.frame_ns);
    }
    let mut r = Rng::stream(seed, "stick");
    let (mut left, mut go, mut falls, mut was, mut up, mut first) = (0, [0.0f32; 2], 0, margins::UP, 0, None);
    for n in 0..1200 {
        if left == 0 {
            left = 12 + (r.f32() * 60.0) as i32;
            let a = r.f32() * std::f32::consts::TAU;
            go = if r.f32() < 0.15 { [0.0; 2] } else { [a.cos(), a.sin()] };
        }
        left -= 1;
        // (Back towards the middle before the turf ends.)
        if let Some((at, _)) = crate::eye::limb(&app.world, game(&app).1.human, body::PELVIS).filter(|x| level(x.0).length() > 22.0) {
            let d = -level(at).normalize();
            go = [d.x, d.z];
        }
        app.world.insert(e, Pad { go, run: 1.0, ..Default::default() });
        app.frame(app.cfg.frame_ns);
        let mode = app.world.query_ref::<&Athlete>().next().map_or(0, |a| a.mode);
        if mode == margins::FALL && was == margins::UP {
            falls += 1;
            first = first.or(Some(n));
        }
        up += (mode == margins::UP) as u32;
        was = mode;
    }
    Ok(json!({"seed": seed, "robot": robot, "falls": falls, "first": first, "up_s": up as f32 / 60.0}))
}

/// Flat out, then `turn` degrees to the side, at one agility: how long until they go the new way, how far the old
/// way took them, and what became of their feet. Over all robots and `n` tries each. (Turn 0: a juke.)
pub fn turn(agility: f32, turn: f32, n: u64) -> Result<serde_json::Value, String> {
    use rayon::prelude::*;
    let one = |seed: u64| -> Result<(Option<f32>, f32, f32, bool, bool), String> {
        let mut app = crate::alone(300 + seed, LANE, [(seed % 7) as u32 + 1, 0], margins::stage::FIRST)?;
        let (e, mut p) = game(&app);
        p.auto = 0;
        app.world.insert(e, p);
        while game(&app).1.phase != LIVE {
            app.frame(app.cfg.frame_ns);
        }
        settled(&mut app, agility);
        let (sin, cos) = turn.to_radians().sin_cos();
        app.world.insert(e, Pad { go: [1.0, 0.0], run: 1.0, ..Default::default() });
        (0..100 + (seed % 13) as u32).for_each(|_| app.frame(app.cfg.frame_ns));
        let go = if turn == 0.0 { [1.0, 0.0] } else { [cos, sin] };
        let hips = |app: &App| crate::eye::limb(&app.world, game(app).1.human, body::PELVIS).map(|x| (level(x.0), level(x.1))).unwrap_or_default();
        let (from, v0) = hips(&app);
        let (mut when, mut slowest, mut wide, mut fell) = (None, f32::MAX, 0.0f32, false);
        for k in 0..110 {
            app.world.insert(e, Pad { go, aim: if turn == 0.0 && k < 6 { [0.0, 1.0] } else { [0.0; 2] }, run: 1.0, ..Default::default() });
            app.frame(app.cfg.frame_ns);
            let (at, v) = hips(&app);
            let (side, on) = ((at - from).z, (at - from).x);
            slowest = slowest.min(v.length());
            wide = wide.max(if turn == 0.0 { v.z } else { on });
            let new = if turn == 0.0 { side > 1.0 } else { v.length() > 0.55 * v0.length() && v.angle_between(Vec3::new(go[0], 0.0, go[1])) < 0.30 };
            if new && when.is_none() {
                when = Some(k as f32 / 60.0);
            }
            fell |= app.world.query_ref::<&Athlete>().any(|a| a.mode != margins::UP);
        }
        Ok((when, slowest, wide, game(&app).1.tally[margins::play::STUMBLES] > 0, fell))
    };
    let all = (0..n * 7).into_par_iter().map(one).collect::<Result<Vec<_>, _>>()?;
    let count = all.len() as f32;
    let mut t: Vec<f32> = all.iter().map(|x| x.0.unwrap_or(9.0)).collect();
    t.sort_by(f32::total_cmp);
    #[allow(clippy::type_complexity)]
    let mean = |f: &dyn Fn(&(Option<f32>, f32, f32, bool, bool)) -> f32| (all.iter().map(f).sum::<f32>() / count * 100.0).round() / 100.0;
    let at = |x: f32| (t[(x * (count - 1.0)) as usize] * 100.0).round() / 100.0;
    Ok(json!({"agility": agility, "turn": turn, "new_way_s": [at(0.1), at(0.5), at(0.9)], "slowest_m_s": mean(&|x| x.1), if turn == 0.0 { "side_m_s" } else { "old_way_m" }: mean(&|x| x.2), "stumbles": mean(&|x| x.3 as u32 as f32), "falls": mean(&|x| x.4 as u32 as f32)}))
}
