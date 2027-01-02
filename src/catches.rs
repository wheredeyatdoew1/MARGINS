//! Catches and nothing else: one receiver with nobody near, who stands there or runs, is thrown every kind of ball there
//! is: from in front, from the side, from behind, at the face, off the shoes, over the head and wide. What it was taken
//! with, whether it was theirs in the end, and what became of it if not; and a picture of any one of them.

use crate::{alone, game};
use glam::{Quat, Vec3};
use margins::flight::{Ball, HELD, THROWN, throw};
use margins::play::{self, Play};
use margins::{Athlete, Id, body, grip, traits};
use russet_core::App;
use russet_core::components::{Transform, Velocity};
use russet_core::doll::Limb;
use russet_ecs::Entity;
use serde_json::{Value, json};
use std::collections::BTreeMap;

pub const NAMES: [&str; margins::catch::KINDS + 1] = ["none", "triangle", "body", "one hand", "high", "back", "shoe", "layout", "side", "clap", "basket"];
/// Which way they run, off straight away from whoever throws (degrees).
const WAYS: [f32; 5] = [0.0, 45.0, 90.0, 135.0, 180.0];
const DT: f32 = 1.0 / 120.0;
/// The first of those that are thrown too far out for legs.
pub const FAR: u64 = 100_000;

/// One of them: how fast they are (0: they stand), which way they go, where it comes by from the chest (ahead, up, to the
/// right), how hard it is thrown (m/s), from how far (m), and how good their hands are.
#[derive(Clone, Copy, Debug)]
pub struct Case {
    pub seed: u64,
    pub pace: f32,
    pub way: f32,
    pub at: [f32; 3],
    pub fast: f32,
    pub far: f32,
    pub hands: f32,
    /// Next to a line: how far inside of it the ball comes by (m), and how well they know where it is ([`traits::AWARENESS`]).
    pub line: Option<[f32; 2]>,
}

/// The first of those next to a line.
pub const LINE: u64 = 200_000;

/// The `n`th of them; from [`FAR`] on those nobody gets to on their feet.
pub fn case(n: u64) -> Case {
    let mut r = russet_core::components::Rng::stream(n * 977 + 5, "catches");
    let mut u = |a: f32, b: f32| a + (b - a) * r.f32();
    let pace = [0.0, 0.0, 0.6, 1.0, 1.0][u(0.0, 4.999) as usize];
    let way = WAYS[u(0.0, 4.999) as usize] * if u(0.0, 1.0) < 0.5 { -1.0 } else { 1.0 };
    if n >= LINE {
        // (Along it, towards it at an angle, straight at it, or standing by it.)
        let pace = [0.0, 0.6, 1.0, 1.0, 1.0][u(0.0, 4.999) as usize];
        let way = [0.0, 25.0, 45.0, 90.0, 90.0, 135.0][u(0.0, 5.999) as usize] * if n % 2 == 0 { -1.0 } else { 1.0 };
        let line = Some([u(-0.7, 1.9), [55.0, 65.0, 75.0, 88.0][u(0.0, 3.999) as usize]]);
        return Case { seed: n, pace, way, at: [u(0.0, 0.5), u(-0.35, 0.55), u(-0.4, 0.4)], fast: u(13.0, 22.0), far: u(8.0, 24.0), hands: [74.0, 88.0][u(0.0, 1.999) as usize], line };
    }
    if n >= FAR {
        let (pace, out) = ([0.0, 0.6, 1.0, 1.0][u(0.0, 3.999) as usize], u(0.95, 1.75));
        let turn = if pace > 0.0 { u(-0.7, 0.7) } else { u(-3.1, 3.1) };
        return Case { seed: n, pace, way, at: [out * turn.cos(), u(-0.95, 0.15), out * turn.sin()], fast: u(12.0, 23.0), far: u(6.0, 24.0), hands: [60.0, 74.0, 88.0][u(0.0, 2.999) as usize], line: None };
    }
    Case { seed: n, pace, way, at: [u(-0.15, 0.75), u(-1.0, 1.05), u(-0.85, 0.85)], fast: u(12.0, 23.0), far: u(6.0, 24.0), hands: [60.0, 74.0, 88.0][u(0.0, 2.999) as usize], line: None }
}

fn all(app: &App, who: Id) -> Vec<(usize, Vec3)> {
    app.world.query_ref::<(&Limb, &Transform)>().filter(|(l, _)| l.of == who).map(|(l, t)| (l.limb as usize, t.pos)).collect()
}
fn limb(app: &App, who: Id, k: usize) -> Vec3 {
    all(app, who).iter().find(|x| x.0 == k).map_or(Vec3::ZERO, |x| x.1)
}
fn of(app: &App, e: Entity) -> Athlete {
    app.world.get::<Athlete>(e).copied().unwrap_or_default()
}

/// What became of it. `each`: after every picture, with how long it still is (s, below 0: since then).
pub fn one(c: &Case, mut each: impl FnMut(&mut App, Id, f32)) -> Result<Value, String> {
    let mut app = alone(900 + c.seed, play::PASSING, [0; 2], margins::stage::FIRST)?;
    app.frame(app.cfg.frame_ns);
    while game(&app).1.phase != play::SET {
        app.frame(app.cfg.frame_ns);
    }
    let who: Vec<(Id, u32)> = app.world.query_ref::<(Entity, &Athlete)>().map(|(e, a)| (grip::id(e), a.slot)).collect();
    let id = |s: u32| who.iter().find(|x| x.1 == s).map(|x| x.0).ok_or("nobody there");
    let (me, from) = (id(1)?, id(0)?);
    let e = Entity { index: me[0], generation: me[1] };
    let grips: Vec<Entity> = app.world.query_ref::<(Entity, &grip::Grip)>().map(|x| x.0).collect();
    for g in grips {
        app.world.despawn(g);
    }
    // Everybody else is out of the way, and they have all the field.
    let here = limb(&app, me, body::PELVIS);
    let way = Quat::from_rotation_y(-c.way.to_radians()) * Vec3::X;
    // (Whoever goes across starts out by the one line, so as not to be over the other before it is there.)
    let from_side = if c.pace > 0.0 { -19.0 * way.z } else { 0.0 };
    for (l, t) in app.world.query::<(&Limb, &mut Transform)>() {
        if l.of != me { t.pos.x -= 30.0 } else { t.pos.z += from_side - here.z }
    }
    let here = Vec3::new(here.x, 0.0, from_side);
    for a in app.world.query::<&mut Athlete>() {
        if a.slot == 1 {
            (a.places, a.next, a.path[0]) = ((c.pace > 0.0) as u32, 0, [here.x + 70.0 * way.x, here.z + 70.0 * way.z]);
            a.pace *= if c.pace > 0.0 { c.pace } else { 1.0 };
            if let Some(l) = c.line { let k = traits::AWARENESS; (a.top[k], a.gap[k], a.live[k]) = (l[1], 0.0, l[1]) }
            for (k, v) in [(traits::HANDS, c.hands), (traits::SPEED, 82.0)] { (a.top[k], a.gap[k], a.live[k]) = (v, 0.0, v) }
        } else {
            (a.pace, a.places, a.carries, a.throws) = (0.01, 0, 0, -1.0);
        }
    }
    let (seat, p) = game(&app);
    let ball = Entity { index: p.ball[0], generation: p.ball[1] };
    let fly = |app: &mut App, at: Vec3, v: Vec3, b: Ball| {
        let p = game(app).1;
        app.world.insert(seat, Play { phase: play::LIVE, clock: 0.6, ..p });
        if let Some(t) = app.world.get_mut::<Transform>(ball) { t.pos = at }
        app.world.insert(ball, Velocity { lin: v, ang: Vec3::ZERO });
        app.world.insert(ball, b);
    };
    // Until they are at full speed it waits high up.
    for _ in 0..if c.pace > 0.0 { 96 } else { 24 } {
        fly(&mut app, Vec3::new(here.x - 40.0, 60.0, 30.0), Vec3::ZERO, Ball { state: THROWN, from, after: 9.0, ..Default::default() });
        app.frame(app.cfg.frame_ns);
    }
    let hips = |app: &App| limb(app, me, body::PELVIS);
    let was = hips(&app);
    for _ in 0..6 {
        fly(&mut app, Vec3::new(here.x - 40.0, 60.0, 30.0), Vec3::ZERO, Ball { state: THROWN, from, after: 9.0, ..Default::default() });
        app.frame(app.cfg.frame_ns);
    }
    let now = hips(&app);
    let v = (now - was).with_y(0.0) / 0.1;
    let chest = limb(&app, me, body::CHEST);
    // From behind where they came from, as a passer would: the line of it is the field's own x.
    let hand = Vec3::new(now.x - c.far, 2.0, now.z);
    let face = if c.pace > 0.0 { v.normalize_or(way) } else { Vec3::NEG_X };
    let right = Vec3::new(-face.z, 0.0, face.x);
    let off = face * c.at[0] + right * c.at[2] + Vec3::Y * c.at[1];
    let (mut q, mut t) = (chest, 0.8f32);
    for _ in 0..5 {
        q = chest + v * t + off;
        t = ((q - hand).with_y(0.0).length() / c.fast).max(0.34 + 0.022 * c.far);
    }
    let mut q = q.with_y(q.y.max(0.25));
    let mut hand = hand;
    if let Some([off, _]) = c.line {
        // Everything is as it is, only so much further over. (From somewhere between the middle and the other hash.)
        let side = if c.way < 0.0 { -1.0 } else { 1.0 };
        let by = side * (play::WIDE - off) - q.z;
        for (l, t) in app.world.query::<(&Limb, &mut Transform)>() {
            if l.of == me { t.pos.z += by }
        }
        if let Some(a) = app.world.get_mut::<Athlete>(e) {
            a.spot.iter_mut().for_each(|s| s[1] += by);
            a.path.iter_mut().for_each(|s| s[1] += by);
        }
        q.z += by;
        let back = (q - hand.with_z(now.z)).with_y(0.0).length();
        hand = q.with_y(0.0) + Vec3::new(-0.86, 0.0, -0.51 * side) * back + Vec3::Y * 2.0;
    }
    fly(&mut app, hand, throw(hand, q, t, DT), Ball { state: THROWN, from, to: me, aim: q.to_array(), after: t, tight: 0.8, ..Default::default() });
    // As much out about it as they would be.
    let mut r = russet_core::components::Rng::stream(c.seed * 31 + 7, "luck");
    let much = (0.035 + 0.16 * (1.0 - c.hands / 99.0)) * (1.45 - 0.45 * 0.8);
    if let Some(a) = app.world.get_mut::<Athlete>(e) {
        (a.miss, a.reads_it, a.catch) = ([0; 3].map(|_| (r.f32() + r.f32() - 1.0) * much), [0; 3].map(|_| r.f32() + r.f32() - 1.0), 0);
    }
    let (mut how, mut kinds, mut near, mut gap, mut held, mut end, mut at, mut there) = (0, Vec::new(), 99.0f32, 99.0f32, 0.0f32, "past", 0.0, [0.0f32; 3]);
    let mut last: Option<[Vec3; 4]> = None;
    let (mut flew, mut bounced) = (None::<Vec3>, 0.0f32);
    let (mut before, mut went) = (hips(&app).z, Value::Null);
    let (start, mut behind) = (hips(&app), 0.0f32);
    // (How far round it has turned since just before the ball was there: in degrees.)
    let (mut faced, mut turned) = (None::<Vec3>, 0.0f32);
    for n in 0..((t + 1.1) * 60.0) as u32 {
        app.frame(app.cfg.frame_ns);
        let left = t - n as f32 / 60.0;
        each(&mut app, me, left);
        let a = of(&app, e);
        let f = Vec3::new(a.ahead[0], 0.0, a.ahead[1]);
        if left < 0.12 {
            turned = turned.max(faced.get_or_insert(f).angle_between(f).to_degrees());
        }
        // (Something got in its way that wasn't a hand that took it.)
        let flies = app.world.get::<Velocity>(ball).map_or(Vec3::ZERO, |v| v.lin);
        if let Some(was) = flew.replace(flies).filter(|_| bounced == 0.0 && held == 0.0 && app.world.get::<Ball>(ball).is_some_and(|b| b.touched == 0 && b.dead == 0)) && was.distance(flies) > 3.0 {
            bounced = near;
        }
        let (Some(b), Some(x)) = (app.world.get::<Ball>(ball).copied(), app.world.get::<Transform>(ball).copied()) else { break };
        if a.catch != 0 && a.carries == 0 && held == 0.0 {
            how = a.catch;
            if kinds.last() != Some(&how) { kinds.push(how) }
        }
        let mine = app.world.query_ref::<&grip::Grip>().filter(|g| g.kind == grip::ON_BALL && g.by == me).count();
        let now = [x.pos, limb(&app, me, body::hand(0)), limb(&app, me, body::hand(1)), limb(&app, me, body::CHEST)];
        if let Some(l) = last.filter(|_| b.touched == 0 && b.dead == 0) {
            for k in 0..=6 {
                let u = k as f32 / 6.0;
                let m: [Vec3; 4] = std::array::from_fn(|i| l[i].lerp(now[i], u));
                gap = gap.min(m[0].distance(m[1])).min(m[0].distance(m[2]));
                let d = m[0] - m[3];
                if d.length() < near {
                    let f = Vec3::new(a.ahead[0], 0.0, a.ahead[1]);
                    behind = (start + v * (t - left) - hips(&app)).with_y(0.0).dot(face);
                    (near, at, there) = (d.length(), left, [d.dot(f), d.y, d.dot(Vec3::new(-f.z, 0.0, f.x))]);
                }
            }
        }
        last = Some(now);
        held += (mine > 0) as u32 as f32 / 60.0;
        let was_z = std::mem::replace(&mut before, hips(&app).z);
        if c.line.is_some() {
            // (Only with both feet down in bounds, or a knee.)
            if a.tread & margins::lines::OUT != 0 {
                end = "out";
                let way = if c.way < 0.0 { -1.0 } else { 1.0 };
                let z = |k| way * limb(&app, me, k).z - play::WIDE;
                let v = (hips(&app).z - was_z) * way * 60.0;
                let feet = [0, 1].map(|k| (z(body::foot(k)) as f64 * 100.0).round() / 100.0);
                went = json!({ "hips": (z(body::PELVIS) as f64 * 100.0).round() / 100.0, "feet": feet, "v": (v as f64 * 10.0).round() / 10.0, "tread": a.tread, "mode": a.mode, "has": a.carries });
                break;
            }
            if a.carries != 0 && margins::lines::complete(a.tread) {
                end = "caught";
                // (MARGINS_ON: on for the pictures, to see what becomes of them.)
                if std::env::var_os("MARGINS_ON").is_some() { continue }
                break;
            }
            if a.carries != 0 || held > 0.0 && b.dead == 0 {
                end = "never down";
                continue;
            }
        }
        if a.carries != 0 && b.state == HELD {
            end = "caught";
            if a.secure > 0.30 { break }
        } else if end == "caught" {
            end = "dropped";
            break;
        } else if b.dead != 0 || b.state != THROWN {
            end = if held > 0.0 { "lost" } else if b.touched > 0 { "off the hands" } else { "past" };
            break;
        } else if held > 0.0 {
            end = "lost";
        }
    }
    let r = |x: f32| (x as f64 * 100.0).round() / 100.0;
    Ok(json!({ "n": c.seed, "end": end, "how": how, "kinds": kinds, "pace": c.pace, "way": c.way.abs(), "up": r(c.at[1]), "ahead": r(c.at[0]), "aside": r(c.at[2]), "fast": r(c.fast), "far": r(c.far), "line": c.line, "went": went, "turned": turned.round(), "air": r(t), "hands": c.hands,
        "near": r(near), "gap": r(gap), "left": r(at), "there": there.map(r), "held": r(held), "behind": r(behind), "bounced": r(bounced), "run": r(v.length()), "mode": of(&app, e).mode, "dove": of(&app, e).dove }))
}

/// So many of them, side by side.
pub fn many(from: u64, n: u64, tell: bool) -> Result<Value, String> {
    use rayon::prelude::*;
    let all = (from..from + n).into_par_iter().map(|k| one(&case(k), |_, _, _| ())).collect::<Result<Vec<_>, _>>()?;
    if tell {
        all.iter().for_each(|v| eprintln!("{v}"));
    }
    let share = |key: &dyn Fn(&Value) -> String| {
        let mut out: BTreeMap<String, (u32, u32)> = BTreeMap::new();
        for v in &all {
            let x = out.entry(key(v)).or_default();
            x.0 += 1;
            x.1 += (v["end"] == "caught") as u32;
        }
        out.into_iter().map(|(k, (n, c))| (k, json!([(c as f64 * 100.0 / n as f64).round(), n]))).collect::<serde_json::Map<_, _>>()
    };
    Ok(json!({ "caught_percent_and_how_many": share(&|_| "all".into()), "by_end": share(&|v| v["end"].as_str().unwrap_or("").into()), "by_kind": share(&|v| NAMES[v["how"].as_u64().unwrap_or(0) as usize].into()), "by_line": share(&|v| v["line"].as_array().map_or("".into(), |l| format!("{:.1} m in", (l[0].as_f64().unwrap() * 2.0).floor() / 2.0))), "by_aware": share(&|v| v["line"].as_array().map_or("".into(), |l| l[1].to_string())), "by_hands": share(&|v| v["hands"].to_string()),
        "by_way": share(&|v| if v["pace"] == 0.0 { "stands".into() } else { format!("{:>3}", v["way"]) }) }))
}

#[cfg(test)]
mod tests {
    /// Next to a line, half a metre outside of it to two inside: they look for it in time, and most of what can be had is
    /// had with both feet in.
    #[test]
    fn feet_stay_in_by_the_sideline() {
        let v = super::many(super::LINE, 240, false).unwrap();
        let share = |k: &str, e: &str| v[k][e][0].as_f64().unwrap_or(0.0);
        let n = |e: &str| v["by_end"][e][1].as_f64().unwrap_or(0.0) / 2.4;
        println!("caught {:.0} of 100, out {:.0}; {}", n("caught"), n("out"), v["by_line"]);
        assert!(n("caught") > 58.0 && n("out") < 20.0, "caught {:.0} of 100, out {:.0}", n("caught"), n("out"));
        assert!(share("by_line", "1.5 m in") > 75.0 && share("by_line", "1.0 m in") > 70.0, "{}", v["by_line"]);
    }
}
