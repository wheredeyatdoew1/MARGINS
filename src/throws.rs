//! Passes and nothing else: one play after another from the same place, each only until the ball is somebody's or on the
//! ground, and what became of it by how far it went. How soon the one it was for had got ready, how near it came, and
//! whose hands were on it first.

use crate::{ELEVEN, alone, asks, game};
use glam::Vec3;
use margins::flight::{Ball, HELD, LOOSE, THROWN};
use margins::play::{self, Play};
use margins::{Athlete, Id, NOBODY, Pad, body, grip};
use russet_core::App;
use russet_core::components::{Transform, Velocity};
use russet_core::doll::Limb;
use serde_json::{Value, json};
use std::collections::BTreeMap;

/// Which button throws to whom.
const TAPS: [u32; 4] = [margins::A, margins::X, margins::Y, margins::B];
/// After so long without a throw it is the next play's turn (s).
const WAITS: f32 = 6.0;

#[derive(Clone, Copy, Default)]
struct Air {
    to: Id,
    team: u32,
    /// How far it was to go (m), in how long, and how fast it left (m/s).
    far: f32,
    after: f32,
    fast: f32,
    /// How near the chest it came, how near a hand, when, and how high over the chest.
    near: f32,
    hand: f32,
    at: f32,
    high: f32,
    chest: f32,
    aside: f32,
    /// Which way they looked then (1: at it, -1: away from it).
    face: f32,
    /// Since when hands were on their way to it (s after the throw, below 0: before).
    ready: Option<f32>,
    how: u32,
    mate: f32,
    foe: f32,
    good: f32,
    long: f32,
    /// Whose hands were on it first: theirs (1), one of ours (2), one of the others (3), knocked away (4).
    first: u32,
    held: f32,
    both: bool,
    /// What it glanced off before anybody had a hand on it: 0 nothing, 1 to 15 a limb of theirs, 21 and on one of somebody else.
    off: u32,
    then: Option<Vec3>,
    was: Option<(Vec3, Vec3, [Vec3; 2])>,
}

fn part(app: &App, who: Id, limb: usize) -> Option<Transform> {
    app.world.query_ref::<(&Limb, &Transform)>().find(|(l, _)| l.of == who && l.limb == limb as u32).map(|(_, t)| *t)
}

/// `tap`: a person throws, so long after the snap, to one after the other (`short`: to whoever is nearest); else whoever
/// plays by themselves.
pub fn passes(seed: u64, drill: u32, clubs: [u32; 2], plays: u32, tap: Option<f32>, short: bool, tell: bool) -> Result<Vec<Value>, String> {
    let mut app = alone(seed, if drill == play::MATCH { play::MATCH } else { ELEVEN }, [0; 2], clubs)?;
    let mut out = Vec::new();
    app.frame(app.cfg.frame_ns);
    for n in 0..plays {
        asks(&mut app, 0, 30 + 7 * (n % 4));
        let (seat, p) = game(&app);
        // (Any play they throw from, one after the other.)
        let k = seed as u32 * 7 + n;
        let call = if p.eleven != 0 { margins::eleven::THROWS + k % 9 } else { k % margins::seven::PLAYS.len() as u32 };
        app.world.insert(seat, Play { wants: 1 + call, then_down: 1, auto: tap.is_none() as u32, ..p });
        let mut air: Option<Air> = None;
        let mut ready: BTreeMap<u32, f32> = BTreeMap::new();
        let (mut frames, mut quiet) = (0, 0.0f32);
        loop {
            if let Some(tap) = tap {
                let p = game(&app).1;
                let mut pad = Pad::default();
                if p.phase == play::SET && frames % 20 < 3 {
                    pad.buttons = margins::SNAP;
                }
                if p.phase == play::LIVE && (tap..tap + 0.06).contains(&p.clock) {
                    // (Whoever is out for a pass, at least a few steps away.)
                    let at = |a: &Athlete, i: Id| part(&app, i, body::PELVIS).map(|t| (a.slot, t.pos));
                    let men: Vec<(u32, Vec3)> = app.world.query_ref::<(russet_ecs::Entity, &Athlete)>().filter_map(|(e, a)| at(a, grip::id(e))).collect();
                    let from = men.iter().find(|m| m.0 == 0).map_or(Vec3::ZERO, |m| m.1);
                    let near = (1..=4u32).filter_map(|s| men.iter().find(|m| m.0 == s)).map(|m| (m.0, m.1.distance(from))).filter(|m| m.1 > 4.0).min_by(|a, b| a.1.total_cmp(&b.1));
                    pad.buttons = TAPS[if short { near.map_or(0, |x| x.0 as usize - 1) } else { (n % 4) as usize }];
                }
                app.world.insert(seat, pad);
            }
            app.frame(app.cfg.frame_ns);
            frames += 1;
            let p = game(&app).1;
            let Some((b, at, v)) = app.world.query_ref::<(&Ball, &Transform, &Velocity)>().next().map(|x| (*x.0, x.1.pos, x.2.lin)) else { break };
            let men: Vec<(Id, Athlete)> = app.world.query_ref::<(russet_ecs::Entity, &Athlete)>().map(|(e, a)| (grip::id(e), *a)).collect();
            let flies = b.state == THROWN && b.dead == 0 && b.to != NOBODY && p.phase == play::LIVE;
            if air.is_none() && flies && b.touched == 0 && let Some((_, a)) = men.iter().find(|m| m.0 == b.to) {
                let early = ready.get(&a.slot).map(|t| t - p.clock);
                air = Some(Air {
                    to: b.to, team: a.team, far: Vec3::new(b.aim[0] - at.x, 0.0, b.aim[2] - at.z).length(), after: b.after, fast: v.length(), near: 99.0, hand: 99.0, mate: 99.0, foe: 99.0, ready: early,
                    good: a.live[margins::traits::HANDS], ..Default::default()
                });
            }
            for (_, a) in &men {
                if a.ready <= 0.0 { ready.remove(&a.slot); } else { ready.entry(a.slot).or_insert(p.clock); }
            }
            if let Some(x) = &mut air {
                let grips: Vec<grip::Grip> = app.world.query_ref::<&grip::Grip>().filter(|g| g.kind == grip::ON_BALL).copied().collect();
                let own = grips.iter().filter(|g| g.by == x.to).count();
                let me = men.iter().find(|m| m.0 == x.to).map(|m| m.1).unwrap_or_default();
                if flies && b.touched == 0 {
                    let [Some(c), Some(h), Some(g), Some(hips)] = [body::CHEST, body::hand(0), body::hand(1), body::PELVIS].map(|k| part(&app, x.to, k).map(|t| t.pos)) else { break };
                    if x.ready.is_none() && me.catch != 0 {
                        x.ready = Some(b.clock);
                    }
                    if me.catch != 0 {
                        x.how = me.catch;
                    }
                    if let Some((q, d, w)) = x.was {
                        for k in 0..=8 {
                            let u = k as f32 / 8.0;
                            let ball = q.lerp(at, u);
                            let to = ball - d.lerp(c, u) - Vec3::Y * 0.1;
                            if to.length() < x.near {
                                let ahead = Vec3::new(me.ahead[0], 0.0, me.ahead[1]);
                                (x.near, x.at, x.high, x.chest) = (to.length(), b.clock, to.y, c.y);
                                x.aside = to.dot(Vec3::new(-ahead.z, 0.0, ahead.x));
                                x.face = -ahead.dot(Vec3::new(v.x, 0.0, v.z).normalize_or_zero());
                            }
                            x.hand = x.hand.min(ball.distance(w[0].lerp(h, u))).min(ball.distance(w[1].lerp(g, u)));
                        }
                    }
                    if let Some(o) = x.then && x.off == 0 && (v - o + Vec3::Y * 9.81 / 60.0).length() > 1.0 {
                        let limb = app.world.query_ref::<(&Limb, &Transform)>().min_by(|a, b| a.1.pos.distance(at).total_cmp(&b.1.pos.distance(at))).map(|l| (l.0.of, l.0.limb));
                        x.off = limb.map_or(99, |l| l.1 + if l.0 == x.to { 1 } else { 21 });
                    }
                    x.then = Some(v);
                    x.was = Some((at, c, [h, g]));
                    for (i, a) in men.iter().filter(|m| m.0 != x.to) {
                        let far = part(&app, *i, body::PELVIS).map_or(99.0, |t| Vec3::new(t.pos.x - hips.x, 0.0, t.pos.z - hips.z).length());
                        if a.team == x.team { x.mate = x.mate.min(far) } else { x.foe = x.foe.min(far) }
                    }
                } else if x.first == 0 && b.touched > 0 {
                    let by = grips.first().and_then(|g| men.iter().find(|m| m.0 == g.by));
                    x.first = if own > 0 { 1 } else { by.map_or(4, |m| if m.1.team == x.team { 2 } else { 3 }) };
                }
                x.held += (own > 0) as u32 as f32 / 60.0;
                x.both |= own > 1;
                let has = men.iter().find(|m| m.1.carries != 0);
                quiet += if has.is_some_and(|m| m.0 == x.to) { 1.0 / 60.0 } else { 0.0 };
                if b.state == HELD && quiet > 0.35 || has.is_some_and(|m| m.0 != x.to) || b.state == LOOSE || b.dead != 0 || p.phase != play::LIVE {
                    let end = match has {
                        Some(m) if m.0 == x.to => "caught",
                        Some(m) if m.1.team == x.team => "by another",
                        Some(_) => "picked",
                        None if p.wide != 0 => "out",
                        None if x.first == 1 => "lost",
                        None if x.first == 2 => "in the way",
                        None if x.first > 2 => "broken up",
                        None if x.near > 1.15 => "astray",
                        None => "past the hands",
                    };
                    x.long = grip::takes(&me, 0.0);
                    let r = |v: f32| (v * 100.0).round() / 100.0;
                    let v = json!({ "end": end, "far": r(x.far), "air": r(x.after), "fast": r(x.fast), "near": r(x.near), "hand": r(x.hand), "at": r(x.at), "high": r(x.high), "aside": r(x.aside), "face": r(x.face),
                        "ready": x.ready.map(|t| r(x.at - t)), "how": x.how, "mate": r(x.mate), "foe": r(x.foe), "hands": r(x.good), "held": r(x.held), "both": x.both, "takes": r(x.long), "off": x.off, "chest": r(x.chest), "slot": me.slot, "call": p.call, "seed": seed, "play": n });
                    if tell {
                        eprintln!("{v}");
                    }
                    out.push(v);
                    break;
                }
            } else if p.phase == play::OVER || p.phase == play::LIVE && p.clock > WAITS || frames > 60 * 25 {
                break;
            }
        }
    }
    Ok(out)
}

/// All of them, by how far they went.
pub fn sums(all: &[Value]) -> Value {
    let yards = |v: &Value| v["far"].as_f64().unwrap_or(0.0) / 0.9144;
    let one = |l: Vec<&Value>| {
        let mut ends: BTreeMap<&str, u32> = BTreeMap::new();
        l.iter().for_each(|v| *ends.entry(v["end"].as_str().unwrap_or("")).or_default() += 1);
        let mid = |k: &str| {
            let mut x: Vec<f64> = l.iter().filter_map(|v| v[k].as_f64()).collect();
            x.sort_by(f64::total_cmp);
            x.get(x.len() / 2).copied().unwrap_or(0.0)
        };
        let share = |n: usize, of: usize| (n as f64 * 100.0 / of.max(1) as f64).round();
        let got = |f: &dyn Fn(&Value) -> bool| { let q: Vec<_> = l.iter().filter(|v| f(v)).collect(); json!([share(q.iter().filter(|v| v["end"] == "caught").count(), q.len()), q.len()]) };
        json!({ "throws": l.len(), "caught_percent": share(l.iter().filter(|v| v["end"] == "caught").count(), l.len()), "ends": ends, "air": mid("air"), "ready": mid("ready"), "near": mid("near"), "hand": mid("hand"),
            "looks_away": share(l.iter().filter(|v| v["face"].as_f64().unwrap_or(0.0) < -0.3).count(), l.len()), "mate_within_1m": got(&|v| v["mate"].as_f64().unwrap_or(9.0) < 1.0),
            "down": share(l.iter().filter(|v| v["chest"].as_f64().unwrap_or(9.0) < 0.8).count(), l.len()), "alone": got(&|v| v["foe"].as_f64().unwrap_or(9.0) > 2.0), "hands_to_70": got(&|v| v["hands"].as_f64().unwrap_or(0.0) < 70.0), "hands_from_85": got(&|v| v["hands"].as_f64().unwrap_or(0.0) >= 85.0) })
    };
    let list = |lo: f64, hi: f64| one(all.iter().filter(|v| (lo..hi).contains(&yards(v))).collect());
    json!({ "to_10": list(0.0, 10.0), "to_20": list(10.0, 20.0), "further": list(20.0, 99.0) })
}
