//! `margins`: opens the game. `margins trials`: plays it by itself without a window and says how
//! it went.

#![allow(clippy::type_complexity, clippy::needless_range_loop)]

mod acting;
mod aura;
mod bay;
mod calls;
mod chalk;
mod cockpit;
mod bench;
mod draft;
mod desk;
mod dlss;
mod duel;
mod eye;
mod fans;
mod figure;
mod film;
mod finder;
mod lineup;
mod lane;
mod lens;
mod light;
mod scoreboard;
mod screens;
mod show;
mod sideline;
mod bowl;
mod kit;
mod load;
mod logbook;
mod menu;
mod monkey;
mod newsroom;
mod night;
mod office;
mod outlook;
mod pads;
mod pen;
mod pilot;
mod recap;
mod replay;
mod seat;
mod settings;
mod palette;
mod pause;
mod shelf;
mod stand;
mod sounds;
mod steps;
mod theater;
mod catches;
mod throws;
mod studio;
mod trying;
mod ticker;
mod ui;
mod versus;
mod window;
mod yard;

use margins::flight::{Ball, THROWN};
use margins::play::{self, Play};
use margins::{Athlete, body, grip};
use russet_core::App;
use russet_core::doll::Limb;
use russet_core::components::{Transform, Velocity};
use russet_ecs::Entity;
use serde_json::json;
use std::process::ExitCode;

const HELP: &str = "margins [--drill 4|0|1] [--side 0|1] [--seed S] [--fault 1|2|3]
                                           the game (run it beside `scenes`, or anywhere inside the checkout)
                                           (--drill 9: a match of eleven a side; --fault: a panic, a bad address or a freeze after ten seconds, to try the log)
margins trials [--drill 0|1|4|9] [--plays N] [--seed S] [--threads T] [--runner STRENGTH] [--tackler TACKLING] [--robots R,T]
                                           N plays by themselves: how they end, and whether bodies stay whole
                                           (--robots: which runs and which tackles, counted from 1 in its squad: 1 the
                                           heaviest, 2 the lightest, 0 whoever it falls to)
margins catches [--plays N] [--seed S] [--tell 1]   every kind of ball there is to one receiver with nobody near: with what, and whether it is theirs
margins throws [--drill 4|9] [--plays N] [--tap 8 [--side 1]] [--tell 1]
                                           N passes, one after the other: how many are caught, by how far they went, and why not
                                           (--tap 8: by a person who throws eight tenths of a second after the snap; --side 1: always to the nearest)
margins pile [--plays N] [--threads T]     fourteen players in one heap: milliseconds a frame
margins lane [--robots R,0]                how a robot starts, stops, cuts and steps (0: all seven)
margins stick [--plays N]                  twenty seconds of a stick thrown about, N times: who falls over by themselves
margins turns [--plays N]                  what agility makes of a juke and of turns by 45, 90 and 170 degrees
margins hurdles [--plays N]                and of a hurdle: how high, how long, and whether it comes down on its feet
margins monkey [--plays N] [--seed S]      N times four minutes of a match with somebody who presses anything: what took long
margins tries [--name TEXT] [--plays N]     drawn plays, each so many times: whether they go as they are drawn (@: the usual ones)
margins studio [--size W,H]                pictures of the playbooks, a play drawn by hand, and how it goes
margins again TAPE                         plays a match again from what the log kept of it, and says where it was slow
margins trace [--drill 0|1] [--seed S]     one play, told ten times a second
margins teams [--seed S] [--size W,H]       the clubs of a new league, twelve to a picture: a unit, a crest, a name
margins front [--at 60,...] [--size W,H]   pictures of the menu (its first four seconds) and of the versus screen, where
                                           clubs are changed at 6 s and 8 s, and it begins at 11 s
margins shows [--plays N] [--at 60,...]    N plays of a match, then pictures of all that is shown between the quarters, so many
                                           hundredths of a second into each page
margins crew [--size 2400x1350] [--out D]  pictures of pilots side by side, from before and behind, and of their faces
margins heads [--clubs C,0] [--on NUMBER] [--size 2400x900] [--out D]
                                           the heads of units from near by, all kinds from three sides
margins film [--drill 0|1] [--side 0|1] [--seed S] --at 100,120,... [--beside 1] [--hand 1] [--menu 1]
                                           [--size 1280x720] [--out shots]
                                           pictures of those frames, as the window shows them (--beside 1: from the sideline; --on 0: only the one in that slot, 50 to 52 a referee;
                                           --hand 1: as if a person played, who does nothing; --menu 1: paused, 2: wear and tear, 3 to 10: a page of the settings, 20 and 21: the cards before a snap; --cam 1 broadcast, 2 sideline, 3 first person; --theater 1: the replay as a theater; with --drill 3 one robot alone: --agility 45, --moves 1 turns, 2 jukes, 3 hurdles; with --drill 0 --moves 10 a shoulder high, 11 low, 12 a stiff arm, 13 a dive); --worn 0,0,100,0,0,0: that much gone of head, body, arms and legs once the play is on)";

struct Args {
    what: String,
    drill: u32,
    /// The drill was given (else the window opens with the menu).
    asked: bool,
    plays: u32,
    seed: u64,
    /// The seed was given (else the clock gives one to the window).
    seeded: bool,
    threads: usize,
    side: u32,
    at: Vec<u64>,
    size: (u32, u32),
    out: String,
    /// Strength of the runner and tackling of the tackler, if they are to be so.
    runner: Option<f32>,
    tackler: Option<f32>,
    robots: [u32; 2],
    /// Who plays, by number (`clubs/clubs.json`).
    clubs: [u32; 2],
    beside: bool,
    on: Option<u32>,
    hand: bool,
    menu: bool,
    bench: bool,
    sets: Option<usize>,
    cam: u32,
    theater: bool,
    /// For a film of one robot alone: its agility, and a run with turns (1) or jukes (2) in place of the measured one.
    agility: f32,
    moves: u32,
    /// How worn everybody's parts are for a film (percent, in the order of `wear::NAMES`).
    worn: Vec<u64>,
    /// Every play of a match in a line.
    tell: bool,
    /// When a person throws (s after the snap).
    tap: Option<f32>,
    /// A kick to film: which kind, and from which yard line.
    kick: [u32; 2],
    /// What went into a match, from the log.
    tape: String,
    /// Only plays with this in their name.
    name: Option<String>,
    /// To see that the log tells of it: ten seconds in, 1 a panic, 2 a bad address, 3 a freeze.
    fault: u32,
}

fn args() -> Result<Args, String> {
    let mut a = Args { what: String::new(), drill: u32::MAX, asked: false, plays: 100, seed: 1, seeded: false, threads: 0, side: 0, at: vec![120], size: (1280, 720), out: "shots".into(), runner: None, tackler: None, tap: None, robots: [0; 2], clubs: margins::stage::FIRST, beside: false, on: None, hand: false, menu: false, bench: false, sets: None, cam: 0, theater: false, agility: 80.0, moves: 0, worn: Vec::new(), tell: false, kick: [0; 2], tape: String::new(), name: None, fault: 0 };
    let mut it = std::env::args().skip(1);
    while let Some(x) = it.next() {
        if x == "--name" {
            a.name = it.next();
            continue;
        }
        if let "--at" | "--worn" | "--size" | "--out" | "--robots" | "--clubs" | "--kick" = x.as_str() {
            let v = it.next().ok_or(format!("{x}: something has to follow"))?;
            let numbers = |by: char| v.split(by).map(|n| n.parse().map_err(|_| format!("{x}: {v}?"))).collect::<Result<Vec<u64>, String>>();
            match x.as_str() {
                "--robots" => a.robots = numbers(',').and_then(|n| if let [r, t] = n[..] { Ok([r as u32, t as u32]) } else { Err(format!("{x}: {v}?")) })?,
                "--clubs" => a.clubs = numbers(',').and_then(|n| if let [r, t] = n[..] && (r as usize) < margins::stage::CLUBS.len() && (t as usize) < margins::stage::CLUBS.len() && r != t { Ok([r as u32, t as u32]) } else { Err(format!("{x}: {v}?")) })?,
                "--kick" => a.kick = numbers(',').and_then(|n| if let [k @ 1..=4, at @ 1..=99] = n[..] { Ok([k as u32, at as u32]) } else { Err(format!("{x}: {v}?")) })?,
                "--at" => a.at = numbers(',')?,
                "--worn" => a.worn = numbers(',')?,
                "--size" => a.size = numbers('x').and_then(|n| if let [w, h] = n[..] { Ok((w as u32, h as u32)) } else { Err(format!("{x}: {v}?")) })?,
                _ => a.out = v,
            }
            continue;
        }
        let mut number = |a: &mut u64| it.next().and_then(|v| v.parse().ok()).map(|v| *a = v).ok_or(format!("{x}: a number has to follow"));
        let mut v = 0;
        match x.as_str() {
            "--drill" => number(&mut v).map(|_| (a.drill, a.asked) = (v as u32, true))?,
            "--beside" => number(&mut v).map(|_| a.beside = v != 0)?,
            "--on" => number(&mut v).map(|_| (a.on, a.beside) = (Some(v as u32), true))?,
            "--hand" => number(&mut v).map(|_| a.hand = v != 0)?,
            "--menu" => number(&mut v).map(|_| (a.menu, a.bench, a.sets) = (v == 1, v == 2, v.checked_sub(3).map(|t| t as usize)))?,
            "--cam" => number(&mut v).map(|_| a.cam = v as u32)?,
            "--theater" => number(&mut v).map(|_| a.theater = v != 0)?,
            "--agility" => number(&mut v).map(|_| a.agility = v as f32)?,
            "--tell" => number(&mut v).map(|_| a.tell = v != 0)?,
            "--moves" => number(&mut v).map(|_| a.moves = v as u32)?,
            "--fault" => number(&mut v).map(|_| a.fault = v as u32)?,
            "--side" => number(&mut v).map(|_| a.side = v as u32)?,
            "--runner" => number(&mut v).map(|_| a.runner = Some(v as f32))?,
            "--tackler" => number(&mut v).map(|_| a.tackler = Some(v as f32))?,
            "--tap" => number(&mut v).map(|_| a.tap = Some(v as f32 * 0.1))?,
            "--plays" => number(&mut v).map(|_| a.plays = v as u32)?,
            "--seed" => number(&mut a.seed).map(|_| a.seeded = true)?,
            "--threads" => number(&mut v).map(|_| a.threads = v as usize)?,
            s if a.what.is_empty() && !s.starts_with('-') => a.what = x,
            _ if a.what == "again" && a.tape.is_empty() => a.tape = x,
            _ => return Err(format!("{x}: no such option\n{HELP}")),
        }
    }
    if !a.asked {
        a.drill = play::OPEN_FIELD;
    }
    Ok(a)
}

fn game(app: &App) -> (Entity, Play) {
    app.world.query_ref::<(Entity, &Play)>().next().map(|(e, p)| (e, *p)).unwrap_or((Entity { index: 0, generation: u32::MAX }, Play::default()))
}

/// What `--drill` says for eleven on eleven.
const ELEVEN: u32 = 9;

/// What a play can come to, by number.
const ENDED: [&str; 17] = ["", "tackled", "away", "out", "incomplete", "fumble", "INTERCEPTED", "time", "TOUCHDOWN", "SAFETY", "RETURNED", "GOOD", "missed", "return", "touchback", "KEPT", "astray"];

/// The next play is a kick of this kind from their own `at` yard line, whatever there was before.
fn asks(app: &mut App, kind: u32, at: u32) {
    let (e, mut p) = game(app);
    p.then_spot = (at as f32 - 50.0) * margins::seven::YARD;
    (p.then_down, p.then_first, p.then_try, p.phase, p.left, p.quarter) = (4, p.then_spot + 9.0, 0, play::FRESH, 200.0, 1);
    let plays = margins::books::many(&p);
    (p.then_kick, p.wants) = if kind >= 3 { (margins::kicks::OFF, kind - 2) } else { (0, plays + kind) };
    app.world.insert(e, p);
}

/// Kicks and nothing else: `--side` says which kind (1 punts, 2 at the posts, 3 off, 4 off and short), `--at` from which
/// yard line (from their own goal), each `--plays` times.
fn kicks(a: &Args) -> Result<serde_json::Value, String> {
    use margins::kicks;
    use rayon::prelude::*;
    let runs: Vec<u64> = (0..a.plays.div_ceil(6) as u64).collect();
    let unit: Option<Vec<u32>> = std::env::var("MARGINS_UNIT").ok().map(|s| s.split(',').filter_map(|x| x.parse().ok()).collect()).filter(|u: &Vec<u32>| u.len() == 2);
    let all: Vec<Vec<serde_json::Value>> = runs.par_iter().map(|r| -> Result<Vec<_>, String> {
        let mut app = alone(a.seed + r, if a.drill == play::MATCH { play::MATCH } else { ELEVEN }, [0; 2], a.clubs)?;
        let mut out = Vec::new();
        app.frame(app.cfg.frame_ns);
        for _ in 0..6 {
            asks(&mut app, a.side, if a.at == [120] { [0, 35, 65, 35, 35][a.side as usize % 5] } else { a.at[0] as u32 });
            let (mut struck, mut top, mut landed, mut foot, mut near) = (0.0f32, 0.0f32, None, 0.0f32, 9.0f32);
            let mut frames = 0;
            let (mut was, mut bent) = (None::<glam::Vec3>, serde_json::Value::Null);
            let (dots, mut seen) = (std::env::var("MARGINS_DOTS").ok(), Vec::new());
            loop {
                app.frame(app.cfg.frame_ns);
                frames += 1;
                // (MARGINS_UNIT=A,B: what both sides call, where it isn't up to them.)
                if let (4, Some(u)) = (frames, &unit) {
                    let (e, mut p) = game(&app);
                    p.unit = [u[0], u[1]];
                    app.world.insert(e, p);
                }
                let (_, p) = game(&app);
                if dots.is_some() && frames % 4 == 0 && (p.phase == play::LIVE && p.struck != 0) {
                    seen.push(trying::seen(&app, &p));
                }
                let ball = app.world.query_ref::<(&Ball, &Transform)>().next().map(|b| (*b.0, b.1.pos)).unwrap_or_default();
                let limb = |slot: u32, k: usize| app.world.query_ref::<(&russet_core::doll::Limb, &Transform, &russet_core::components::Velocity)>().find(|(l, _, _)| l.limb == k as u32 && app.world.get::<Athlete>(Entity { index: l.of[0], generation: l.of[1] }).is_some_and(|a| a.slot == slot)).map(|(_, t, v)| (t.pos, v.lin));
                if p.struck == 0 && p.swing > 0.05 && let Some((x, v)) = limb(0, body::foot(app.world.query_ref::<&Athlete>().any(|m| m.team == 0 && m.slot == 0 && m.left != 0) as usize)) {
                    foot = foot.max(v.length());
                    near = near.min(x.distance(ball.1));
                }
                if p.struck != 0 && struck == 0.0 {
                    struck = p.clock;
                }
                if p.struck != 0 && p.phase == play::LIVE && let Some(v) = app.world.query_ref::<(&Ball, &russet_core::components::Velocity)>().next().map(|b| b.1.lin) {
                    // Where something first got in its way, and who.
                    if let Some(o) = was && bent.is_null() && (v - o + glam::Vec3::Y * 9.81 / 60.0).length() > 1.0 {
                        let who = app.world.query_ref::<(&russet_core::doll::Limb, &Transform)>().min_by(|a, b| a.1.pos.distance(ball.1).total_cmp(&b.1.pos.distance(ball.1))).map(|(l, t)| (app.world.get::<Athlete>(Entity { index: l.of[0], generation: l.of[1] }).map(|a| (a.team, a.slot)), l.limb, t.pos.distance(ball.1)));
                        bent = json!([format!("{:.1}", ball.1.x - p.spot[0]), format!("{:.1}", ball.1.y), format!("{who:?}")]);
                    }
                    was = Some(v);
                }
                if p.struck != 0 && p.phase == play::LIVE {
                    top = top.max(ball.1.y);
                    if landed.is_none() && (ball.1.y < 0.25 || p.fielded != 0) {
                        landed = Some((p.clock - struck, (ball.1.x - p.line) / margins::seven::YARD, ball.1.z));
                    }
                }
                if p.phase == play::OVER || frames > 60 * 40 {
                    let (t, x, z) = landed.unwrap_or_default();
                    let (end, how) = (ENDED[p.result.min(16) as usize], ["", "downed", "fair", "BLOCKED", "post", "short", "wide"][p.how.min(6) as usize]);
                    let v = json!({ "unit": p.unit, "ran": p.ran, "end": end, "how": how, "struck_at": struck, "foot_speed": foot, "foot_gap": near, "clean": p.clean, "top": top, "hang": t, "landed": x, "z": z, "back": kicks::back(&p), "at": (p.start + p.gain) / margins::seven::YARD + 50.0, "power": p.legs[p.club as usize & 1], "hands": p.hands_on, "clock": p.clock, "spoilt": p.spoilt, "bent": bent });
                    if a.tell {
                        eprintln!("{r} {v}");
                    }
                    if let Some(d) = &dots {
                        let _ = std::fs::write(format!("{d}/kick_{r}_{}.json", p.count), json!({ "what": v, "frames": seen }).to_string());
                    }
                    out.push(v);
                    break;
                }
            }
        }
        Ok(out)
    }).collect::<Result<Vec<_>, _>>()?;
    let all: Vec<_> = all.into_iter().flatten().collect();
    let mut ends = std::collections::BTreeMap::new();
    for v in &all {
        *ends.entry(format!("{} {}", v["end"].as_str().unwrap_or(""), v["how"].as_str().unwrap_or(""))).or_insert(0) += 1;
    }
    let mean = |k: &str| { let l: Vec<f64> = all.iter().filter_map(|v| v[k].as_f64()).collect(); l.iter().sum::<f64>() / l.len().max(1) as f64 };
    Ok(json!({ "ends": ends, "struck_at": mean("struck_at"), "foot_speed": mean("foot_speed"), "foot_gap": mean("foot_gap"), "clean": mean("clean"), "hang": mean("hang"), "landed": mean("landed"), "back": mean("back"), "at": mean("at") }))
}

/// Passes and nothing else, `--plays` of them; `--tap S`: a person throws, S seconds after the snap.
fn throws(a: &Args) -> Result<serde_json::Value, String> {
    use rayon::prelude::*;
    let runs: Vec<u64> = (0..a.plays.div_ceil(12) as u64).collect();
    let all = runs.par_iter().map(|r| throws::passes(a.seed + r, a.drill, a.clubs, 12, a.tap, a.side == 1, a.tell)).collect::<Result<Vec<_>, _>>()?;
    Ok(throws::sums(&all.concat()))
}

/// A field on which nobody but the players themselves plays.
fn alone(seed: u64, drill: u32, robots: [u32; 2], clubs: [u32; 2]) -> Result<App, String> {
    margins::plug_in();
    let scenes = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("scenes");
    // (A match with eleven on each side. For one everybody is there who is dressed, and two are enough for anything else.)
    let eleven = drill == ELEVEN;
    let drill = if eleven { play::MATCH } else { drill };
    let text = if clubs == margins::stage::FIRST && drill != play::MATCH { include_str!("../scenes/field.ron").into() } else { margins::stage::field(&scenes, clubs)? };
    let mut s = russet_core::scene::Scene::load_text("scenes/field.ron", &text)?;
    s.seed = seed;
    let mut app = App::from_scene(s)?;
    let (e, mut p) = game(&app);
    (p.auto, p.drill, p.robots, p.clubs, p.eleven) = (1, drill, robots, clubs, eleven as u32);
    // (MARGINS_PACE: 0 the fast clock, 1 a broadcast's, 2 the full one; the quarters are as long as goes with it.)
    if let Some(k) = std::env::var("MARGINS_PACE").ok().and_then(|s| s.parse::<u32>().ok()).filter(|k| *k > 0) {
        p.winds(k, 0.0);
        p.long = 60.0 * margins::pace::fits(k, 5) as f32;
    }
    app.world.insert(e, p);
    Ok(app)
}

/// What so many games come to, play by play: to hold those that were worked out against those that were played.
fn numbers(snaps: &[margins::league::record::Snap], n: f64) -> serde_json::Map<String, serde_json::Value> {
    use margins::league::record;
    let mut out = serde_json::Map::new();
    let mut say = |k: &str, v: f64| drop(out.insert(k.into(), json!((v * 100.0).round() / 100.0)));
    let count = |f: &dyn Fn(&record::Snap) -> bool| snaps.iter().filter(|s| f(s)).count() as f64;
    let sum = |f: &dyn Fn(&record::Snap) -> bool| snaps.iter().filter(|s| f(s)).map(|s| s.yards as f64).sum::<f64>();
    let kicks = snaps;
    let snaps = &snaps.iter().filter(|s| s.kick == record::Kick::No).copied().collect::<Vec<_>>()[..];
    say("plays", snaps.len() as f64 / n);
    let (tries, caught) = (count(&|s| s.pass && s.end != record::End::Sack && s.end != record::End::Flag), count(&|s| s.caught()));
    say("passes", tries / n);
    say("caught", caught / tries);
    say("yards_a_catch", sum(&|s| s.caught()) / caught);
    let runs = count(&|s| !s.pass && s.end != record::End::Flag);
    say("runs", runs / n);
    say("yards_a_run", sum(&|s| !s.pass && s.end != record::End::Flag) / runs);
    use record::End::*;
    for (k, e) in [("tackled", Tackled), ("out", Out), ("incomplete", Incomplete), ("dropped", Dropped), ("wide", Wide), ("sacks", Sack), ("picked", Picked), ("picksix", PickSix), ("lost", Lost), ("kept", Kept), ("touchdowns", Touchdown), ("safeties", Safety), ("flags", Flag)] {
        say(k, count(&|s| s.end == e) / n);
    }
    // And everything a foot has to do with.
    use record::Kick;
    let of = |f: &dyn Fn(&record::Snap) -> bool| kicks.iter().filter(|s| f(s)).count() as f64;
    let mean = |f: &dyn Fn(&record::Snap) -> bool, v: &dyn Fn(&record::Snap) -> i32| kicks.iter().filter(|s| f(s)).map(|s| v(s) as f64).sum::<f64>() / of(f).max(1.0);
    for (k, what) in [("goals", Kick::Goal), ("points", Kick::Point), ("twos", Kick::Two)] {
        say(&format!("kick_{k}"), of(&|s| s.kick == what) / n);
        say(&format!("kick_{k}_good"), of(&|s| s.kick == what && matches!(s.end, Good | Touchdown)) / of(&|s| s.kick == what).max(1.0));
    }
    say("kick_goals_far", mean(&|s| s.kick == Kick::Goal, &|s| s.far));
    for (k, what) in [("punts", Kick::Punt), ("offs", Kick::Off), ("onsides", Kick::Onside)] {
        let all = of(&|s| s.kick == what).max(1.0);
        say(&format!("kick_{k}"), of(&|s| s.kick == what) / n);
        say(&format!("kick_{k}_far"), mean(&|s| s.kick == what && s.end != Blocked, &|s| s.far));
        say(&format!("kick_{k}_back"), mean(&|s| s.kick == what && s.end == Back, &|s| s.yards));
        for (word, e) in [("back", Back), ("fair", Fair), ("downed", Downed), ("touchback", Touchback), ("astray", Astray), ("ours", Ours), ("house", House)] {
            say(&format!("kick_{k}_{word}s"), of(&|s| s.kick == what && s.end == e) / all);
        }
    }
    say("kick_blocked", of(&|s| s.end == Blocked) / n);
    say("no_tackler", count(&|s| s.end == Tackled && s.stop == 0) / count(&|s| s.end == Tackled));
    for w in [5, 10, 20, 40] {
        say(&format!("runs_over_{w}"), count(&|s| !s.pass && s.yards >= w) / runs);
        say(&format!("catches_over_{w}"), count(&|s| s.caught() && s.yards >= w) / caught);
    }
    out
}

/// So many years of a league that nobody touches.
fn years(a: &Args) -> Result<serde_json::Value, String> {
    use margins::league::League;
    let t = std::time::Instant::now();
    // (MARGINS_SHAPE: which of the shapes to start from it is.)
    let mut l = League::with(a.seed, margins::league::shape::shaped(std::env::var("MARGINS_SHAPE").ok().and_then(|s| s.parse().ok()).unwrap_or(0)), false);
    let mut list = Vec::new();
    let (mut snaps, mut games, mut home, mut points) = (Vec::new(), 0.0, 0.0, 0.0);
    for _ in 0..a.plays {
        while l.week <= margins::league::FINAL {
            l.advance();
        }
        for g in &l.games {
            let Some(p) = &g.played else { continue };
            snaps.extend(p.snaps.iter().copied());
            games += 1.0;
            home += (p.score[0] > p.score[1]) as u32 as f64;
            points += (p.score[0] + p.score[1]) as f64;
        }
        let on: Vec<_> = l.people.iter().filter(|p| p.club.is_some()).collect();
        let mean = |f: &dyn Fn(&margins::league::people::Person) -> f32| on.iter().map(|p| f(p)).sum::<f32>() / on.len() as f32;
        let of = |k: margins::league::Kind| l.wire.iter().filter(|w| w.year == l.year && w.kind == k).count();
        use margins::league::Kind::*;
        let best = on.iter().map(|p| p.overall()).fold(0.0, f32::max);
        list.push(json!({"year": l.year, "champion": margins::stage::CLUBS[l.past.last().map_or(0, |p| p.champion) as usize].name, "table": l.table().iter().map(|r| format!("{} {}", margins::stage::CLUBS[r.club as usize].short, r.text())).collect::<Vec<_>>().join(", "),
            "overall": mean(&|p| p.overall()), "best": best, "age": mean(&|p| p.age as f32), "gap": mean(&|p| p.gap.iter().sum::<f32>() / 22.0), "mood": mean(&|p| p.mood.iter().sum::<f32>() / 3.0), "out": on.iter().filter(|p| !p.can_play()).count(),
            "pay": (0..l.clubs.len() as u8).map(|c| format!("{:.0}", l.payroll(c))).collect::<Vec<_>>().join(" "), "cap": l.rules.cap, "men": (0..l.clubs.len() as u8).map(|c| l.club(c).men.len().to_string()).collect::<Vec<_>>().join(" "),
            "stands": (1..5).map(|k| (l.clubs.iter().map(|c| c.staff[k].stands).sum::<f32>() / l.clubs.len() as f32 * 100.0).round() / 100.0).collect::<Vec<_>>(), "worst": l.clubs.iter().flat_map(|c| c.staff[1..].iter().map(|s| s.stands)).fold(1.0, f32::min), "gap_own": mean(&|p| p.pos.weights().iter().map(|w| p.gap[w.0]).sum::<f32>() / p.pos.weights().len() as f32), "off": mean(&|p| l.off(Some(0), p)), "office": of(Office),
            "signed": of(Signed), "cut": of(Cut), "trades": of(Trade), "hurt": of(Hurt), "fired": l.wire.iter().filter(|w| w.year == l.year && w.kind == Fired).count(), "honors": l.past.last().map(|p| p.honors.iter().map(|(w, u)| format!("{w}: {} {} {:.0}", l.p(*u).pos.short(), l.p(*u).name(), l.p(*u).overall())).collect::<Vec<_>>())}));
        while l.week > margins::league::FINAL {
            l.advance();
        }
    }
    let mut out = numbers(&snaps, games);
    out.insert("points".into(), json!(points / games));
    out.insert("home_wins".into(), json!(home / games));
    out.insert("seconds_a_year".into(), json!(t.elapsed().as_secs_f64() / a.plays as f64));
    out.insert("people".into(), json!(l.people.len()));
    out.insert("saved_kb".into(), json!(serde_json::to_vec(&l).map_or(0, |v| v.len() / 1024)));
    Ok(json!({"years": list, "games": out}))
}

/// Whole matches of eleven a side, `plays` of them, and what is written down of each ([`margins::league::book`]).
fn books(a: &Args) -> Result<serde_json::Value, String> {
    use margins::league::book::Book;
    use rayon::prelude::*;
    let all: Vec<_> = (0..a.plays as u64).collect::<Vec<_>>().par_iter().map(|r| -> Result<_, String> {
        let mut app = alone(a.seed + r, ELEVEN, [0; 2], [(r % 8) as u32, ((r + 3) % 8) as u32])?;
        let (mut book, who) = (Book::new(), Book::strangers());
        let mut frames = 0u64;
        loop {
            app.frame(app.cfg.frame_ns);
            frames += 1;
            let (_, p) = game(&app);
            if book.look(&app.world, &p, &who) && a.tell {
                eprintln!("{r} {:?}", book.snaps[book.snaps.len() - 1]);
            }
            if p.over != 0 || frames > 60 * 60 * 90 {
                let shop = app.world.query_ref::<&margins::wear::Shop>().next().copied().unwrap_or_default();
                return Ok((book.snaps, p.score, frames, shop.worn));
            }
        }
    }).collect::<Result<_, _>>()?;
    let mut out = numbers(&all.iter().flat_map(|x| x.0.iter().copied()).collect::<Vec<_>>(), all.len() as f64);
    out.insert("points".into(), json!(all.iter().map(|x| (x.1[0] + x.1[1]) as f64).sum::<f64>() / all.len() as f64));
    out.insert("minutes".into(), json!(all.iter().map(|x| x.2 as f64).sum::<f64>() / all.len() as f64 / 3600.0));
    let worn: Vec<f32> = all.iter().flat_map(|x| x.3.iter().flat_map(|c| c.iter().take(11).flatten().copied())).collect();
    for w in [0.12f32, 0.42, 0.72, 0.999] {
        out.insert(format!("worn_over_{w}"), json!(worn.iter().filter(|x| **x >= w).count() as f64 / worn.len() as f64));
    }
    Ok(serde_json::Value::Object(out))
}

/// What is wrong with a body: not a number, too fast, or a joint come apart.
fn broken(app: &App) -> Option<String> {
    for (_, l, t, v) in app.world.query_ref::<(Entity, &Limb, &Transform, &Velocity)>() {
        if !t.pos.is_finite() || !t.rot.is_finite() || !v.lin.is_finite() {
            return Some(format!("limb {} is nowhere", l.limb));
        }
        if v.lin.length() > 45.0 || t.pos.y < -0.4 {
            return Some(format!("limb {} at {} goes {}", l.limb, t.pos, v.lin));
        }
    }
    let worst = app.world.query_ref::<(&russet_core::joints::Joint, &Transform)>().fold(0.0f32, |m, (j, t)| {
        let p = app.world.get::<Transform>(Entity { index: j.parent[0], generation: j.parent[1] });
        p.map_or(m, |p| m.max((p.pos + p.rot * j.anchor).distance(t.pos + t.rot * j.anchor_b)))
    });
    (worst > 0.12).then(|| format!("a joint is {worst:.3} m apart"))
}

fn trials(a: &Args) -> Result<serde_json::Value, String> {
    use rayon::prelude::*;
    let chunk = 10;
    let runs: Vec<u64> = (0..a.plays.div_ceil(chunk) as u64).collect();
    let all: Vec<_> = runs
        .par_iter()
        .map(|r| -> Result<_, String> {
            let mut app = alone(a.seed + r, a.drill, a.robots, a.clubs)?;
            let mut ends = [0u32; ENDED.len()];
            let (mut gain, mut long, mut bad, mut worst_ms) = (0.0f64, 0.0f32, Vec::new(), 0.0f64);
            let mut last = play::FRESH;
            let mut left = chunk;
            let mut held = 0u32;
            let mut ran = 0.0;
            // Of the throw: when, where it came down (yd past the line), who else was near then (m), and when it was caught.
            let (mut thrown, mut air, mut room, mut tallied) = (0.0f32, 0.0f32, 9.0f32, [0u32; 2]);
            let mut pair = [Athlete::default(); 2];
            let mut odds = Vec::new();
            let mut frames = 0u64;
            let mut soles = Soles::default();
            let mut ups = Ups::default();
            let mut pigs = Pigs::default();
            // (Until the last one has been got up from.)
            while (left > 0 || last == play::OVER) && frames < 60 * 30 * chunk as u64 {
                app.frame(app.cfg.frame_ns);
                frames += 1;
                let (_, p) = game(&app);
                held += app.world.query_ref::<&grip::Grip>().any(|g| g.kind == grip::ON_PLAYER) as u32;
                worst_ms = worst_ms.max(app.recorder.samples.last().map_or(0.0, |s| s.total_ns as f64 / 1e6));
                soles.look(&app);
                ups.look(&app, &p);
                pigs.look(&app, &p);
                if let Some(b) = broken(&app)
                    && bad.last().is_none_or(|x: &(u64, u32, String)| x.1 != p.count)
                {
                    bad.push((a.seed + r, p.count, b));
                }
                if p.phase == play::SET && (a.runner.is_some() || a.tackler.is_some()) {
                    use margins::traits::*;
                    for m in app.world.query::<&mut Athlete>() {
                        let (k, v) = if m.slot == 0 { (STRENGTH, a.runner) } else { (TACKLING, a.tackler) };
                        if let Some(v) = v {
                            (m.top[k], m.gap[k]) = (v, 0.0);
                        }
                    }
                }
                if p.phase == play::LIVE && last != play::LIVE {
                    pair = [0u32, 1].map(|slot| app.world.query_ref::<&Athlete>().find(|a| a.slot == slot).copied().unwrap_or_default());
                }
                if p.phase == play::OVER && last != play::OVER {
                    use margins::traits::*;
                    let (r, t) = (&pair[0].live, &pair[1].live);
                    odds.push(([r[STRENGTH] - t[TACKLING], r[AGILITY] - t[AWARENESS], r[SPEED] - t[SPEED]], p.result == play::AWAY_CLEAN));
                    ends[p.result.min(ENDED.len() as u32 - 1) as usize] += 1;
                    gain += p.gain as f64;
                    long = long.max(p.gain);
                    left -= 1;
                }
                if matches!(a.drill, play::MATCH | ELEVEN) && a.tell && p.phase == play::OVER && last != play::OVER {
                    eprintln!("{} Q{} {:3.0} {}-{} {}&{:.0} at {:.0} {:11} {} {:+.1} in {:.1} | thrown {:.1} air {:+.0} room {:.1} | {}", r, p.quarter, p.left, p.score[0], p.score[1], p.down, (p.first - p.line) / 0.9144, p.line / 0.9144, margins::seven::name(&p), ENDED[p.result as usize], p.gain / 0.9144, ran, thrown, air, room, ["", "PI by the offence", "PI by the defence"][p.flag.min(2) as usize].to_string() + if p.flag != 0 && p.stands == 0 { ", declined" } else { "" });
                    (thrown, air, room) = (0.0, 0.0, 9.0);
                }
                if p.tally[play::THROWS] > tallied[0] {
                    (thrown, tallied[0]) = (p.clock, p.tally[play::THROWS]);
                }
                if let Some(b) = app.world.query_ref::<&Ball>().next().filter(|b| b.state == THROWN && b.dead == 0) {
                    let aim = glam::Vec3::from_array(b.aim);
                    air = (aim.x - p.line) / 0.9144;
                    let at = app.world.query_ref::<(&russet_core::doll::Limb, &Transform)>().filter(|(l, _)| l.limb == body::PELVIS as u32).filter(|(l, _)| app.world.get::<Athlete>(Entity { index: l.of[0], generation: l.of[1] }).is_some_and(|a| a.team == 1)).map(|(_, t)| eye::level(t.pos - aim).length()).fold(9.0f32, f32::min);
                    room = at;
                }
                if p.phase == play::LIVE {
                    ran = p.clock;
                }
                last = p.phase;
            }
            Ok((ends, gain, long, bad, game(&app).1.tally, held, frames, worst_ms, app.world.state_hash(), odds, soles, ups, pigs))
        })
        .collect::<Result<_, _>>()?;
    let mut ends = [0u32; ENDED.len()];
    let mut tally = [0u32; play::COUNTS];
    let mut hash = 0u64;
    all.iter().for_each(|x| {
        (0..11).for_each(|k| ends[k] += x.0[k]);
        (0..play::COUNTS).for_each(|k| tally[k] += x.4[k]);
        hash = hash.rotate_left(7) ^ x.8;
    });
    let n: u32 = ends.iter().sum();
    let bad: Vec<String> = all.iter().flat_map(|x| x.3.iter().map(|b| format!("seed {} play {}: {}", b.0, b.1, b.2))).collect();
    let names = ["", "tackled", "away", "out", "incomplete", "fumble", "intercepted", "no_time", "touchdown", "safety", "returned"];
    let per: serde_json::Map<_, _> = ["grabs", "shed", "torn", "touches", "catches", "throws", "jukes", "fooled", "stumbles", "swats", "hurdles", "fumbles", "hits", "arms", "flags", "c_side", "c_clap", "c_basket", "slides", "scoops", "handed", "toes", "breaks", "c_triangle", "c_body", "c_one_hand", "c_high", "c_back", "c_shoe", "c_layout", "laterals", "punches"].iter().zip(tally).map(|(k, v)| (k.to_string(), json!(v as f64 / n.max(1) as f64))).collect();
    let ended: serde_json::Map<_, _> = names.iter().zip(ends).skip(1).map(|(k, v)| (k.to_string(), json!(v))).collect();
    // How often a runner gets away with less, and with more, than the tackler has.
    let odds: Vec<([f32; 3], bool)> = all.iter().flat_map(|x| x.9.iter().copied()).collect();
    let by = |k: usize| {
        let mut o = odds.clone();
        o.sort_by(|a, b| a.0[k].total_cmp(&b.0[k]));
        let rate = |o: &[([f32; 3], bool)]| (o.iter().filter(|x| x.1).count() as f64 / o.len().max(1) as f64 * 100.0).round() / 100.0;
        json!([rate(&o[..o.len() / 3]), rate(&o[o.len() / 3..2 * o.len() / 3]), rate(&o[2 * o.len() / 3..])])
    };
    // The middle one and the one in twenty worst.
    let worst = |near: bool| {
        let r: Vec<[f32; 3]> = all.iter().flat_map(|x| x.11.rises.iter().filter(|r| r.1 == near).map(|r| r.0)).collect();
        let at = |k: usize, u: f32| {
            let mut v: Vec<f32> = r.iter().map(|x| x[k]).collect();
            v.sort_by(f32::total_cmp);
            v.get((v.len() as f32 * u) as usize).map_or(0.0, |x| (x * 10.0).round() / 10.0)
        };
        json!({"rises": r.len(), "middle": [at(0, 0.5), at(1, 0.5), at(2, 0.5)], "worst_5_percent": [at(0, 0.95), at(1, 0.95), at(2, 0.95)]})
    };
    let sum = |f: &dyn Fn(&Ups) -> u32| all.iter().map(|x| f(&x.11)).sum::<u32>();
    // (How fast it moves against the arm that carries it: just after a catch, and later.)
    let over = |f: &dyn Fn(&Pigs) -> f64| all.iter().map(|x| f(&x.12)).sum::<f64>();
    let frames = [0, 1].map(|k| over(&|q| q.moves[k].1 as f64).max(1.0));
    let pigs = json!({
        "wobbles_m_per_s": [over(&|q| q.moves[0].0) / frames[0], over(&|q| q.moves[1].0) / frames[1]],
        "turns_rad_per_s": [over(&|q| q.turns[0]) / frames[0], over(&|q| q.turns[1]) / frames[1]],
        "caught_off_the_ground": over(&|q| q.off_ground as f64),
        "picked_up": over(&|q| q.picked_up as f64),
    });
    Ok(json!({
        "plays": n,
        "away_by": {"strength_over_tackling": by(0), "agility_over_awareness": by(1), "speed_over_speed": by(2)},
        "ends": ended,
        "gain_m": all.iter().map(|x| x.1).sum::<f64>() / n.max(1) as f64,
        "longest_m": all.iter().map(|x| x.2).fold(0.0, f32::max),
        "per_play": per,
        "seconds_held_per_play": all.iter().map(|x| x.5).sum::<u32>() as f64 / 60.0 / n.max(1) as f64,
        "feet": {
            "floating_percent": all.iter().map(|x| x.10.floats).sum::<u32>() as f64 * 100.0 / all.iter().map(|x| x.10.up).sum::<u32>().max(1) as f64,
            "longest_float_s": all.iter().map(|x| x.10.longest).max().unwrap_or(0) as f64 / 60.0,
            "longest_in_a_tackle_s": all.iter().map(|x| x.10.tangled).max().unwrap_or(0) as f64 / 60.0,
            "trips_per_play": all.iter().map(|x| x.10.trips).sum::<u32>() as f64 / n.max(1) as f64,
            "slide_m_per_s": all.iter().map(|x| x.10.slid).sum::<f64>() * 60.0 / all.iter().map(|x| x.10.on).sum::<u32>().max(1) as f64,
        },
        "after": {
            "went_down": sum(&|u| u.down), "got_up": sum(&|u| u.up), "tries_failed": sum(&|u| u.failed),
            "lay_s": sum(&|u| u.lay) as f64 / 60.0 / sum(&|u| u.rose).max(1) as f64,
            "lay_least_and_most_s": [all.iter().map(|x| x.11.least).min().unwrap_or(0) as f64 / 60.0, all.iter().map(|x| x.11.most).max().unwrap_or(0) as f64 / 60.0],
            "rising_s": sum(&|u| u.took) as f64 / 60.0 / sum(&|u| u.rose).max(1) as f64,
            "bend_trunk_limb": {"alone": worst(false), "beside_somebody": worst(true)},
            "ball": {"kept": sum(&|u| u.balls[0]), "let_go": sum(&|u| u.balls[1]), "to_the_crowd": sum(&|u| u.balls[2]), "at_a_head_missed": sum(&|u| u.balls[3]), "at_a_head_hit": sum(&|u| u.balls[4])},
            "shoves": sum(&|u| u.shoves), "off_the_ground": sum(&|u| u.pushed_off), "knocked_down": sum(&|u| u.felled),
        },
        "ball": pigs,
        "seconds_per_play": all.iter().map(|x| x.6).sum::<u64>() as f64 / 60.0 / n.max(1) as f64,
        "worst_frame_ms": all.iter().map(|x| x.7).fold(0.0, f64::max),
        "broken": bad.len(),
        "broken_first": bad.iter().take(6).collect::<Vec<_>>(),
        "hash": format!("{hash:016x}"),
    }))
}

/// What the ball does: how it lies in an arm, and whether anybody has it who mustn't.
#[derive(Default)]
struct Pigs {
    /// Against the forearm that carries it, in the first 0.8 s and later: how far it moved, and in how many frames.
    moves: [(f64, u32); 2],
    turns: [f64; 2],
    was: Option<(glam::Vec3, u32)>,
    grounded: bool,
    off_ground: u32,
    loose: bool,
    picked_up: u32,
}

impl Pigs {
    fn look(&mut self, app: &App, p: &Play) {
        let Some((b, t, v)) = app.world.query_ref::<(&Ball, &Transform, &Velocity)>().next().map(|(b, t, v)| (*b, *t, *v)) else { return };
        if p.phase == play::SET {
            (self.grounded, self.loose, self.was) = (false, false, None);
        }
        self.grounded |= b.state == THROWN && b.live == 0 && margins::flight::low(&t) < 0.012;
        let has = app.world.query_ref::<(Entity, &Athlete)>().find(|x| x.1.carries != 0).map(|(e, a)| ([e.index, e.generation], *a));
        if p.phase == play::LIVE && has.is_some() {
            self.off_ground += std::mem::take(&mut self.grounded) as u32;
            self.picked_up += std::mem::take(&mut self.loose) as u32;
        }
        self.loose |= b.state == margins::flight::LOOSE && p.phase == play::LIVE;
        let Some((who, a)) = has.filter(|_| b.from != margins::NOBODY && p.phase == play::LIVE) else {
            self.was = None;
            return;
        };
        let k = body::fore(a.side as usize) as u32;
        let Some((x, w)) = app.world.query_ref::<(&russet_core::doll::Limb, &Transform, &Velocity)>().find(|(l, _, _)| l.of == who && l.limb == k).map(|(_, t, v)| (*t, *v)) else { return };
        let at = x.rot.inverse() * (t.pos - x.pos);
        let late = (b.clock > 0.8) as usize;
        if let Some((was, _)) = self.was.filter(|w| w.1 == a.side) {
            self.moves[late].0 += (at - was).length() as f64 * 60.0;
            self.moves[late].1 += 1;
            self.turns[late] += (v.ang - w.ang).length() as f64;
        }
        self.was = Some((at, a.side));
    }
}

/// What happens once a play is over: who lies there how long, gets up, shoves (frames, and how many).
/// (No ball that anybody had.)
const NOBODYS: usize = usize::MAX;

struct Ups {
    down: u32,
    up: u32,
    rose: u32,
    failed: u32,
    lay: u32,
    least: u32,
    most: u32,
    took: u32,
    shoves: u32,
    pushed_off: u32,
    felled: u32,
    /// Every rise: the worst bend of the back against the hips (degrees), how fast the trunk and any limb
    /// against it turned at worst (rad/s), and whether somebody else was in the way.
    rises: Vec<([f32; 3], bool)>,
    now: std::collections::BTreeMap<u32, ([f32; 3], bool)>,
    /// Slot: mode, frames in it, whether it was down in this play, shoves so far.
    who: std::collections::BTreeMap<u32, (u32, u32, bool, u32)>,
    play: u32,
    /// What became of a ball somebody still had at the end: kept, let go, to the crowd, at a head, and it hit.
    ball: usize,
    balls: [u32; 5],
}

impl Default for Ups {
    fn default() -> Self {
        Ups { down: 0, up: 0, rose: 0, failed: 0, lay: 0, least: u32::MAX, most: 0, took: 0, shoves: 0, pushed_off: 0, felled: 0, rises: Vec::new(), now: Default::default(), who: Default::default(), play: 0, ball: NOBODYS, balls: [0; 5] }
    }
}

impl Ups {
    fn bends(&mut self, app: &App) {
        let all: Vec<(u32, u32, [u32; 2])> = app.world.query_ref::<(Entity, &Athlete)>().map(|(e, a)| (a.slot, a.mode, [e.index, e.generation])).collect();
        let hips: Vec<(u32, glam::Vec3)> = all.iter().filter_map(|x| eye::limb(&app.world, x.2, body::PELVIS).map(|p| (x.0, p.0))).collect();
        for (slot, mode, e) in all {
            if mode != margins::RISE {
                self.rises.extend(self.now.remove(&slot));
                continue;
            }
            let mut limbs = [(glam::Quat::IDENTITY, glam::Vec3::ZERO); body::LIMBS];
            for (l, t, v) in app.world.query_ref::<(&Limb, &Transform, &Velocity)>().filter(|x| x.0.of == e) {
                limbs[l.limb as usize % body::LIMBS] = (t.rot, v.ang);
            }
            let (p, c) = (limbs[body::PELVIS], limbs[body::CHEST]);
            let bend = (p.0 * glam::Vec3::Y).angle_between(c.0 * glam::Vec3::Y).to_degrees();
            let trunk = p.1.length().max(c.1.length());
            let limb = (3..body::LIMBS).map(|k| (limbs[k].1 - if k < 6 || (9..12).contains(&k) { c.1 } else { p.1 }).length()).fold(0.0, f32::max);
            let at = hips.iter().find(|x| x.0 == slot).map_or(glam::Vec3::ZERO, |x| x.1);
            let near = hips.iter().any(|x| x.0 != slot && x.1.distance(at) < 0.9);
            let r = self.now.entry(slot).or_default();
            r.0 = [r.0[0].max(bend), r.0[1].max(trunk), r.0[2].max(limb)];
            r.1 |= near;
        }
    }

    fn look(&mut self, app: &App, p: &Play) {
        use margins::{DOWN, FALL, RISE, UP};
        if self.play != p.count {
            let who = std::mem::take(&mut self.who);
            self.down += who.values().filter(|x| x.2).count() as u32;
            self.up += who.values().filter(|x| x.2 && x.0 == UP).count() as u32;
            self.play = p.count;
            if let Some(n) = self.balls.get_mut(std::mem::replace(&mut self.ball, NOBODYS)) {
                *n += 1;
            }
        }
        if p.phase != play::OVER {
            return;
        }
        self.bends(app);
        if app.world.query_ref::<&Athlete>().any(|a| a.carries != 0) {
            self.ball = 0;
        } else if self.ball == 0 && let Some(b) = app.world.query_ref::<&Ball>().next() {
            self.ball = if b.state != THROWN { 1 } else if b.to == margins::NOBODY { 2 } else { 3 };
        } else if self.ball == 3 && app.world.query_ref::<&Ball>().any(|b| b.touched != 0) {
            self.ball = 4;
        }
        for a in app.world.query_ref::<&Athlete>() {
            let x = self.who.entry(a.slot).or_insert((a.mode, 0, a.mode != UP, a.shoves));
            x.1 += 1;
            if a.shoves > x.3 {
                self.shoves += 1;
                self.pushed_off += (a.mode == DOWN) as u32;
                x.3 = a.shoves;
            }
            if a.mode == x.0 {
                continue;
            }
            match (x.0, a.mode) {
                (DOWN, RISE) => {
                    self.lay += x.1;
                    (self.least, self.most) = (self.least.min(x.1), self.most.max(x.1));
                }
                (RISE, UP) => (self.rose, self.took) = (self.rose + 1, self.took + x.1),
                (RISE, DOWN) => self.failed += 1,
                (UP, FALL) => self.felled += 1,
                _ => {}
            }
            (x.0, x.1) = (a.mode, 0);
            x.2 |= a.mode != UP;
        }
    }
}

/// Both feet of everyone who is held up by them: seconds since the lower one was on the ground.
#[derive(Default)]
struct Soles {
    off: std::collections::BTreeMap<u32, u32>,
    /// Frames somebody was up in all, and those with both feet long off the ground; the longest stretch.
    up: u32,
    floats: u32,
    longest: u32,
    /// How far soles on the ground slide under somebody slower than 3 m/s (m), and how long they did (frames).
    slid: f64,
    on: u32,
    was: std::collections::BTreeMap<(u32, usize), glam::Vec3>,
    /// Falls with nobody within reach.
    trips: u32,
    /// The longest with both feet off the ground beside somebody else.
    tangled: u32,
    stood: Vec<(u32, u32, glam::Vec3)>,
}

impl Soles {
    /// A foot this high is off the ground (m), and a step in a run is off it no longer than this (frames).
    const HIGH: f32 = 0.06;
    const STEP: u32 = 8;

    fn look(&mut self, app: &App) {
        let Some(parts) = app.world.try_resource::<russet_core::grunge::Parts>() else { return };
        let now: Vec<_> = app.world.query_ref::<(&Athlete, &russet_core::components::Transform)>().map(|(a, x)| (a.slot, a.mode, x.pos)).collect();
        for &(slot, mode, at) in now.iter().filter(|x| x.1 == margins::FALL) {
            let fell = self.stood.iter().any(|x| x.0 == slot && x.1 == margins::UP) && mode != margins::UP;
            self.trips += (fell && now.iter().all(|x| x.0 == slot || eye::level(x.2 - at).length() > 1.5)) as u32;
        }

        for (e, a, s) in app.world.query_ref::<(Entity, &Athlete, &russet_core::rigid::Shape)>() {
            let Some(d) = parts.0.get(s.hull_index()).and_then(|p| p.doll.as_ref()) else { continue };
            let mut b = Vec::new();
            if a.mode != margins::UP || !body::gather(&app.world, d, e, &mut b) {
                self.off.remove(&a.slot);
                self.was.retain(|k, _| k.0 != a.slot);
                continue;
            }
            let high = [0, 1].map(|k| russet_core::muscle::lowest(&d.limbs[body::foot(k)], &b[body::foot(k)]));
            for (k, h) in high.into_iter().enumerate() {
                let at = b[body::foot(k)].x.pos;
                if a.stands[k] == 1 && h < 0.03 && eye::level(russet_core::muscle::weight(d, &b).1).length() < 3.0 {
                    if let Some(w) = self.was.insert((a.slot, k), at) {
                        // (Further than that in a frame is the next play being set up.)
                        let d = eye::level(at - w).length() as f64;
                        if d < 0.3 {
                            (self.slid, self.on) = (self.slid + d, self.on + 1);
                        }
                    }
                } else {
                    self.was.remove(&(a.slot, k));
                }
            }
            let off = self.off.entry(a.slot).or_default();
            *off = if high[0].min(high[1]) > Soles::HIGH { *off + 1 } else { 0 };
            self.up += 1;
            self.floats += (*off > Soles::STEP) as u32;
            self.longest = self.longest.max(*off);
            if now.iter().any(|x| x.0 != a.slot && x.2.distance(b[0].x.pos) < 1.2) {
                self.tangled = self.tangled.max(*off);
            }
        }
        self.stood = now;
    }
}

/// Fourteen players in one heap: what a frame costs from the first touch until they lie still.
fn pile(a: &Args) -> Result<serde_json::Value, String> {
    let (mut ms, mut touching, mut bad) = (Vec::new(), 0usize, Vec::new());
    let mut parts = std::collections::BTreeMap::<String, f64>::new();
    for k in 0..a.plays.min(20) as u64 {
        let mut app = alone(a.seed + k, play::PILE, a.robots, a.clubs)?;
        for f in 0..240 {
            app.frame(app.cfg.frame_ns);
            touching = touching.max(app.world.query_ref::<&grip::Grip>().filter(|g| g.kind == grip::ON_PLAYER).count());
            bad.extend(broken(&app).filter(|_| bad.len() < 6).map(|b| format!("seed {} frame {f}: {b}", a.seed + k)));
            if f >= 60 {
                let r = &app.recorder;
                ms.push(r.samples.last().map_or(0.0, |s| s.total_ns as f64 / 1e6));
                let names = &r.system_names;
                for ((name, _), ns) in names.iter().zip(&r.system_ns[r.system_ns.len().saturating_sub(names.len())..]) {
                    *parts.entry(name.clone()).or_insert(0.0) += *ns as f64 / 1e6;
                }
            }
        }
    }
    ms.sort_by(f64::total_cmp);
    let mut parts: Vec<(String, f64)> = parts.into_iter().map(|(k, v)| (k, (v / ms.len().max(1) as f64 * 100.0).round() / 100.0)).collect();
    parts.sort_by(|a, b| b.1.total_cmp(&a.1));
    parts.truncate(12);
    let at = |q: f64| (ms[((ms.len() - 1) as f64 * q) as usize] * 100.0).round() / 100.0;
    let mean = (ms.iter().sum::<f64>() / ms.len().max(1) as f64 * 100.0).round() / 100.0;
    Ok(json!({"threads": rayon::current_num_threads(), "frames": ms.len(), "mean_ms": mean, "half_ms": at(0.5), "p95_ms": at(0.95), "worst_ms": at(1.0), "most_grips": touching, "mean_ms_by_part": parts, "broken": bad}))
}

fn trace(a: &Args) -> Result<(), String> {
    let mut app = alone(a.seed, a.drill, a.robots, a.clubs)?;
    let modes = ["up", "leap", "fall", "down", "rise"];
    for f in 0..60 * if a.plays < 60 { 30 * a.plays as usize } else { 14 } {
        app.frame(app.cfg.frame_ns);
        let (_, p) = game(&app);
        if f % 6 == 0 && (a.plays == 100 || p.count == a.plays) {
            println!("t {:5.2} phase {} result {} tally {:?}", f as f32 / 60.0, p.phase, p.result, p.tally);
            let mut men: Vec<(Entity, Athlete)> = app.world.query_ref::<(Entity, &Athlete)>().map(|(e, a)| (e, *a)).collect();
            men.sort_by_key(|m| m.1.slot);
            for (e, m) in men {
                let limb = |k: usize| app.world.query_ref::<(&Limb, &Transform, &Velocity)>().find(|(l, _, _)| l.of == [e.index, e.generation] && l.limb == k as u32).map(|x| (*x.1, *x.2)).unwrap_or_default();
                let (h, c) = (limb(body::PELVIS), limb(body::CHEST));
                let hands = [0, 1].map(|s| limb(body::hand(s)).0.pos);
                println!("   {} {:5} hips {:6.2} {:5.2} {:6.2} v {:4.1} up {:5.2} foot {:4.2} jolt {:3.1} carries {} sec {:4.2} shows {:9} hands {:5.2} {:5.2}", m.slot, modes[m.mode as usize % 5], h.0.pos.x, h.0.pos.y, h.0.pos.z, h.1.lin.length(), (c.0.rot * glam::Vec3::Y).y, m.footing, m.jolt, m.carries, m.secure, margins::traits::NAMES[m.shows as usize % 16], hands[0].y, hands[1].y);
            }
            if let Some((b, t, v)) = app.world.query_ref::<(&margins::flight::Ball, &Transform, &Velocity)>().next() {
                let holds: Vec<String> = app.world.query_ref::<(&grip::Grip, &russet_core::hold::Hold)>().map(|(g, h)| format!("k{} s{} l{} {:.0}/{:.0}N gap {:.3} left {:.2}", g.kind, g.side, g.limb, h.load, h.most, h.gap, g.left)).collect();
                println!("   ball {} {:6.2} {:5.2} {:6.2} v {:4.1}  {}", b.state, t.pos.x, t.pos.y, t.pos.z, v.lin.length(), holds.join(" | "));
            }
        }
        if p.count > if a.plays < 60 { a.plays } else { 1 } {
            break;
        }
    }
    Ok(())
}

fn filmed(a: &Args) -> Result<(), String> {
    let mut app = alone(a.seed, a.drill, a.robots, a.clubs)?;
    let (e, mut p) = game(&app);
    (p.side, p.auto) = (a.side, !a.hand as u32);
    app.world.insert(e, p);
    if a.kick[0] > 0 {
        app.frame(app.cfg.frame_ns);
        asks(&mut app, a.kick[0], a.kick[1]);
        let (e, mut p) = game(&app);
        if a.side == 1 {
            p.mine = 1 - p.then_club.min(1);
        } else {
            p.mine = p.then_club;
        }
        app.world.insert(e, p);
    }
    let f = film::Film { frames: a.at.iter().copied().max().unwrap_or(1), shots: a.at.clone(), size: a.size, out: a.out.clone(), beside: a.beside, on: a.on, menu: a.menu, bench: a.bench, sets: a.sets, cam: a.cam as usize, theater: a.theater };
    if a.tap.is_some() {
        // A pass and nothing else: the `--plays`th play, to the one `--side` says (from 0).
        app.frame(app.cfg.frame_ns);
        asks(&mut app, 0, 40);
        let (e, p) = game(&app);
        app.world.insert(e, Play { wants: 1 + a.plays, then_down: 1, auto: 0, side: 0, ..p });
    }
    let mut told = 0;
    let lane = a.drill == play::LANE;
    if a.moves > 9 && !lane {
        let (e, p) = game(&app);
        app.world.insert(e, Play { auto: 0, ..p });
    }
    if lane {
        let (e, mut p) = game(&app);
        p.auto = 0;
        app.world.insert(e, p);
    }
    let mut since = None;
    // (MARGINS_PARTY: whoever has the ball has scored with it, a moment after the snap, and does this one.)
    let mut party = std::env::var("MARGINS_PARTY").ok().and_then(|s| s.parse::<u32>().ok());
    // (MARGINS_REACT: the play is over a moment after it began, and everybody does this one ([`margins::react`]).)
    let mut react = std::env::var("MARGINS_REACT").ok().and_then(|s| s.parse::<u32>().ok());
    film::film(&mut app, &f, |app, n, eye| {
        let now = game(app).1;
        // (MARGINS_TORN: the referees are in pieces all the time.)
        if std::env::var("MARGINS_TORN").is_ok() {
            for (_, c) in app.world.query::<(Entity, &mut margins::refs::Crew)>() {
                c.refs.iter_mut().for_each(|r| r.torn = 1.0);
            }
        }
        if let Some(k) = react && now.phase == play::LIVE && now.clock > 0.6 {
            let e = game(app).0;
            app.world.insert(e, Play { phase: play::OVER, clock: 0.01, result: play::TACKLED, ..now });
            for (_, m) in app.world.query::<(Entity, &mut Athlete)>() {
                (m.party, m.partied) = (margins::react::BASE + k, 0.0);
            }
            println!("{n}: {}", margins::react::NAMES[k as usize % margins::react::NAMES.len()]);
            react = None;
        }
        if let Some(k) = party && game(app).1.phase == play::LIVE && game(app).1.clock > 0.5 {
            let dt = app.world.resource::<russet_core::components::Time>().fixed_dt;
            if let Some((_, m)) = app.world.query::<(Entity, &mut Athlete)>().find(|m| m.1.carries != 0 && (!matches!(k, margins::party::SLIDE) || m.1.runs[0].hypot(m.1.runs[1]) > 5.0)) {
                m.nature = m.nature % margins::party::JUST + margins::party::JUST * k;
                party = None;
                println!("{n}: {}, slot {}", margins::party::NAMES[k as usize % margins::party::NAMES.len()], m.slot);
                let (e, p) = game(app);
                app.world.insert(e, Play { phase: play::OVER, clock: -dt, result: margins::seven::TOUCHDOWN, ..p });
            }
        }
        // (A person looks where their view points, and has the ball snapped after a moment.)
        let p = game(app).1;
        let snap = p.phase == play::SET && p.clock > 0.8 && n % 2 == 0;
        if let Some(tap) = a.tap
            && let Some(pad) = app.world.query::<&mut margins::Pad>().next()
        {
            pad.buttons = if snap { margins::SNAP } else if p.phase == play::LIVE && (tap..tap + 0.06).contains(&p.clock) { play::TO[a.side as usize % 4].0 } else { 0 };
            let now = p.tally[play::THROWS] + 10 * p.tally[play::CATCHES] + if p.phase == play::OVER { 100 } else { 0 };
            if now != std::mem::replace(&mut told, now) {
                let left = app.world.query_ref::<&Athlete>().any(|m| m.team == 0 && m.slot == 0 && m.left != 0);
                println!("{n}: thrown {}, caught {}{}{}", p.tally[play::THROWS], p.tally[play::CATCHES], if p.phase == play::OVER { ", over" } else { "" }, if left { " (with the left)" } else { "" });
            }
        }
        if a.hand && !lane && a.moves < 10 && let Some(pad) = app.world.query::<&mut margins::Pad>().next() {
            (pad.look, pad.buttons) = (eye.looks(), if snap || a.kick[0] > 0 && (p.phase == play::SET && p.clock > 1.2 || p.phase == play::LIVE) && p.side == 0 && p.load < 0.95 && p.loaded == 0 { margins::SNAP } else { 0 });
        }
        if a.moves > 9 && !lane && game(app).1.phase == play::LIVE {
            let (buttons, near) = [(margins::BOOM, 2.0), (margins::LOW, 2.0), (margins::ARM, 3.4), (margins::DIVE, 2.4)][(a.moves as usize - 10) % 4];
            lane::meets(app, buttons, near);
        }
        if a.bench && n == 2 && let Some(s) = app.world.query::<&mut margins::wear::Shop>().next() {
            // (Everybody worn some way or other, to see it.)
            let mut r = russet_core::components::Rng(a.seed);
            s.worn.iter_mut().flatten().flatten().for_each(|w| *w = (r.f32() * 1.25 - 0.1).clamp(0.0, 1.0).powi(2));
            s.wind.iter_mut().flatten().for_each(|w| *w = 0.3 + 0.7 * r.f32());
        }
        if !a.worn.is_empty() && game(app).1.phase == play::LIVE && since.is_none() {
            since = Some(n);
            margins::wear::make(&mut app.world, std::array::from_fn(|k| a.worn.get(k).map_or(0.0, |x| *x as f32 / 100.0)));
        }
        if lane && game(app).1.phase == play::LIVE {
            let from = *since.get_or_insert(n);
            lane::settled(app, a.agility);
            lane::show(app, a.moves, (n - from) as f32 / 60.0);
        }
    })?.iter().for_each(|p| println!("{p}"));
    Ok(())
}

/// Draws `scenes/tex/robots_more.png` again: after a club from the ninth on has got another name or other colours.
fn sheet() -> Result<(), String> {
    let dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("scenes");
    let (w, h, px) = russet_render::read_png(&dir.join(margins::forge::SHEETS[0]))?;
    let to = dir.join(margins::forge::SHEETS[1]);
    russet_render::write_png(&to, w, h, &margins::logos::sheet(&px, w as usize)).map_err(|e| e.to_string())?;
    println!("{}", to.display());
    Ok(())
}

fn main() -> ExitCode {
    // (MARGINS_DEAL=N: with clubs nobody has seen before, as the game starts with them.)
    if let Some(n) = std::env::var("MARGINS_DEAL").ok().and_then(|s| s.parse().ok()) {
        margins::brand::deals(n);
    }
    settings::once();
    let done = args().and_then(|a| {
        if a.threads > 0 {
            let _ = rayon::ThreadPoolBuilder::new().num_threads(a.threads).build_global();
        }
        match a.what.as_str() {
            "trials" => trials(&a).map(|v| println!("{v:#}")),
            "kicks" => kicks(&a).map(|v| println!("{v:#}")),
            "tries" => trying::tries(&a).map(|v| println!("{v:#}")),
            "throws" => throws(&a).map(|v| println!("{v:#}")),
            "catches" if a.beside => film::catches(&a.at, a.size, &a.out).map(|w| w.iter().for_each(|p| println!("{p}"))),
            "catches" => catches::many(a.seed, a.plays as u64, a.tell).map(|v| println!("{v:#}")),
            "league" => years(&a).map(|v| println!("{v:#}")),
            "books" => books(&a).map(|v| println!("{v:#}")),
            "pile" => pile(&a).map(|v| println!("{v:#}")),
            "lane" => {
                use rayon::prelude::*;
                let who: Vec<u32> = if a.robots[0] > 0 { vec![a.robots[0]] } else { (1..=7).collect() };
                who.into_par_iter().map(lane::lane).collect::<Vec<_>>().into_iter().try_for_each(|r| r.map(|v| println!("{v}")))
            }
            "turns" => [0.0, 45.0, 90.0, 170.0].into_iter().try_for_each(|t| [45.0, 58.0, 70.0, 82.0, 95.0].into_iter().try_for_each(|a2| lane::turn(a2, t, a.plays.min(6) as u64).map(|v| println!("{v}")))),
            "hurdles" => [45.0, 58.0, 70.0, 82.0, 95.0].into_iter().try_for_each(|x| lane::hurdle(x, a.plays.min(6) as u64).map(|v| println!("{v}"))),
            "stick" => {
                use rayon::prelude::*;
                let all = (0..a.plays as u64).into_par_iter().map(lane::thrown_about).collect::<Result<Vec<_>, _>>()?;
                let falls: u64 = all.iter().filter_map(|x| x["falls"].as_u64()).sum();
                all.iter().filter(|x| x["falls"] != 0).for_each(|x| println!("{x}"));
                println!("{falls} falls in {} runs of 20 s", all.len());
                Ok(())
            }
            "again" => logbook::again(&a.tape).map(|v| println!("{v:#}")),
            "monkey" => (0..a.plays as u64).try_for_each(|k| monkey::plays(a.seed + k, 4.0).map(|v| println!("{v:#}"))),
            "trace" => trace(&a),
            "film" => filmed(&a),
            "shows" => alone(a.seed, ELEVEN, a.robots, a.clubs).and_then(|mut app| {
                let f = film::Film { frames: 0, shots: if a.at == [120] { vec![200] } else { a.at.clone() }, size: a.size, out: a.out.clone(), beside: false, on: None, menu: false, bench: false, sets: None, cam: 0, theater: false };
                film::shows(&mut app, &f, a.plays)
            }).map(|w| w.iter().for_each(|p| println!("{p}"))),
            "crew" => lineup::film(a.size, &a.out, if a.at == [120] { &[] } else { &a.at }).map(|w| w.iter().for_each(|p| println!("{p}"))),
            "teams" => lineup::teams(a.size, &a.out, a.seed).map(|w| w.iter().for_each(|p| println!("{p}"))),
            "parties" => lineup::parties(a.size, &a.out).map(|w| w.iter().for_each(|p| println!("{p}"))),
            "sets" => lineup::sets(a.size, &a.out, a.clubs[0] as usize, a.cam as usize).map(|w| w.iter().for_each(|p| println!("{p}"))),
            "heads" => lineup::heads(a.size, &a.out, a.clubs[0] as usize, a.on).map(|w| w.iter().for_each(|p| println!("{p}"))),
            "pages" => film::pages(a.plays, a.seed, a.size, &a.out, if a.at == [120] { &[] } else { &a.at }).map(|w| w.iter().for_each(|p| println!("{p}"))),
            "night" => film::night(a.seed, a.size, &a.out, &a.at).map(|w| w.iter().for_each(|p| println!("{p}"))),
            "sheet" => sheet(),
            "studio" => film::studio(a.seed, a.size, &a.out).map(|w| w.iter().for_each(|p| println!("{p}"))),
            "desks" => film::desks(a.seed, a.size, &a.out, &a.at).map(|w| w.iter().for_each(|p| println!("{p}"))),
            "draft" => film::draft(a.seed, a.side == 1, a.size, &a.out, &a.at).map(|w| w.iter().for_each(|p| println!("{p}"))),
            "bay" => film::bay(a.seed, a.size, &a.out, &a.at).map(|w| w.iter().for_each(|p| println!("{p}"))),
            "newsroom" => film::newsroom(a.seed, a.plays as usize, a.size, &a.out, &a.at).map(|w| w.iter().for_each(|p| println!("{p}"))),
            "recap" => film::recap(a.seed, a.plays as usize, a.size, &a.out, &a.at).map(|w| w.iter().for_each(|p| println!("{p}"))),
            "front" => film::front(&a.at, a.size, &a.out).map(|w| w.iter().for_each(|p| println!("{p}"))),
            "" => window::open(a.asked.then_some((a.drill, a.side)), a.seeded.then_some(a.seed), a.fault),
            _ => Err(HELP.into()),
        }
    });
    match done {
        Ok(()) => ExitCode::SUCCESS,
        Err(e) => {
            eprintln!("{e}");
            ExitCode::FAILURE
        }
    }
}
