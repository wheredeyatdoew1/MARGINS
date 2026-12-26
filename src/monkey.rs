//! Somebody who presses anything: matches with a person in them who throws, runs, jukes, dives, grabs and looks about at
//! random, in pictures that take now longer and now less, with everything the window does but the drawing. Whatever
//! takes long is told, with what took it.

use crate::chime::Chime;
use crate::eye::{Cam, Eye};
use crate::replay::Replay;
use crate::steps::Steps;
use crate::ui::Ui;
use margins::play::{self, Play};
use margins::*;
use russet_audio::{Listener, Scape};
use russet_core::App;
use russet_core::components::Rng;
use serde_json::{Value, json};
use std::time::Instant;

/// A picture that takes longer is told (ms).
const LONG: f32 = 50.0;

/// `minutes` of a match of its own.
pub fn plays(seed: u64, minutes: f32) -> Result<Value, String> {
    let mut app: App = crate::alone(seed, play::MATCH, [0; 2], margins::stage::FIRST)?;
    let (seat, p) = crate::game(&app);
    app.world.insert(seat, Play { auto: 0, ..p });
    let mut rng = Rng(seed.wrapping_mul(0x9e37_79b9) | 1);
    let scenes = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("scenes");
    let (mut eye, mut ui, mut replay, mut steps) = (Eye::new(), Ui::new(scenes.join("crew")), Replay::default(), Steps::new());
    let (mut scape, mut chime) = (Scape::new(&scenes), Chime::new());
    let (mut hands, mut until) = (Pad::default(), 0.0f32);
    let (mut clock, mut frames, mut told, mut worst, mut throws, mut plays) = (0.0f32, 0u64, Vec::new(), [0.0f32; 5], 0, 0);
    let mut held: Vec<(u32, f32)> = Vec::new();
    while clock < minutes * 60.0 {
        // (Mostly smooth, now and then a jerk.)
        let dt = if rng.f32() < 0.01 { 0.1 } else { 0.004 + 0.022 * rng.f32() };
        (clock, frames) = (clock + dt, frames + 1);
        let p = crate::game(&app).1;
        let mut took = [0.0f32; 5];
        let t = Instant::now();
        let shows = replay.begins(&app.world, &p) || replay.on();
        if shows {
            replay.show(&mut app.world, dt, rng.f32() < 0.004);
            took[0] = t.elapsed().as_secs_f32() * 1e3;
        } else {
            if clock > until {
                until = clock + 0.15 + 0.7 * rng.f32();
                let turn = rng.f32() * std::f32::consts::TAU;
                let far = (rng.f32() * 1.6).min(1.0);
                (hands.go, hands.run) = ([turn.cos() * far, turn.sin() * far], (rng.f32() < 0.6) as u32 as f32);
                let all = [SNAP | JUMP, A, X, Y, B, A, X, Y, B, ARM, DIVE, JUKE_LEFT, JUKE_RIGHT, RB, SWITCH, BOOM, BOOM, BOOM, LOW | ARM];
                held.push((all[(rng.f32() * all.len() as f32) as usize % all.len()], clock + 0.03 + 0.5 * rng.f32()));
                if rng.f32() < 0.004 {
                    held.push(([TIME_OUT, SIDES, AUTO][(rng.f32() * 3.0) as usize % 3], clock + 0.05));
                }
                if rng.f32() < 0.03 {
                    eye.swap([Cam::Behind, Cam::First, Cam::Broadcast, Cam::Sideline][(rng.f32() * 4.0) as usize % 4]);
                }
            }
            if p.phase == play::SET && p.clock > 1.2 && rng.f32() < 0.05 {
                held.push((SNAP | JUMP, clock + 0.1));
            }
            held.retain(|h| h.1 > clock);
            hands.buttons = held.iter().fold(0, |m, h| m | h.0);
            eye.turn((rng.f32() - 0.5) * 0.12, (rng.f32() - 0.5) * 0.04);
            hands.look = eye.looks();
            app.world.insert(seat, hands);
            app.frame((dt * 1e9) as u64);
            took[0] = t.elapsed().as_secs_f32() * 1e3;
            let p = crate::game(&app).1;
            let t = Instant::now();
            eye.follow(&app.world, &p, dt);
            replay.watch(&app.world, &p);
            took[1] = t.elapsed().as_secs_f32() * 1e3;
            let t = Instant::now();
            let s = steps.look(&mut app.world);
            let v = &eye.view;
            drop(scape.hear(&app.world, Listener::looking(v.eye, v.target)));
            drop((chime.hear(&app.world, &p, dt), chime.steps(&s, p.human)));
            took[2] = t.elapsed().as_secs_f32() * 1e3;
            let t = Instant::now();
            drop(ui.draw(&app.world, &p, &eye, (1920.0, 1080.0), dt, false));
            took[3] = t.elapsed().as_secs_f32() * 1e3;
            (throws, plays) = (p.tally[play::THROWS], p.count);
        }
        (0..5).for_each(|k| worst[k] = worst[k].max(took[k]));
        let all: f32 = took.iter().sum();
        if all > LONG && told.len() < 12 && frames > 5 {
            let r = &app.recorder;
            let mut parts: Vec<(&str, f32)> = r.system_names.iter().zip(r.system_ns.iter().rev().take(r.n_systems()).rev()).map(|(n, ns)| (n.0.as_str(), *ns as f32 / 1e6)).filter(|x| x.1 > 4.0).collect();
            parts.sort_by(|a, b| b.1.total_cmp(&a.1));
            told.push(format!("{all:.0} ms at {clock:.1} s, play {} ({} {:.1} s){}: {took:.0?} {parts:.0?}", p.count, p.phase, p.clock, if shows { ", in the replay" } else { "" }));
        }
        if app.world.query_ref::<&russet_core::components::Transform>().any(|t| !t.pos.is_finite()) {
            return Err(format!("seed {seed}: something is nowhere at {clock:.1} s"));
        }
    }
    Ok(json!({"seed": seed, "pictures": frames, "plays": plays, "throws": throws, "worst_ms": {"game": worst[0], "camera": worst[1], "sound": worst[2], "signs": worst[3]}, "long": told}))
}
