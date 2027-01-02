//! The game as a person plays it, and what has to hold whoever plays: the same game for the same
//! hands, and no hand that holds what it doesn't touch.

use margins::play::{self, CATCHES, GRABS, MATCH, OPEN_FIELD, PASSING, Play, SWATS, THROWS};
use margins::seven;
use margins::traits::Job;
use margins::{kicks, runner, traits};
use margins::{A, ARM, Athlete, BOOM, DIVE, JUKE_RIGHT, JUMP, LATERAL, LOW, Pad, RB, SNAP, SWITCH, X, body, grip};
use russet_core::App;
use russet_core::components::{Transform, Velocity};
use russet_core::doll::Limb;
use russet_core::hold::Hold;
use russet_core::scene::Scene;
use russet_ecs::Entity;

fn field(seed: u64, drill: u32, side: u32, auto: u32) -> App {
    margins::plug_in();
    let mut s = Scene::load_text(concat!(env!("CARGO_MANIFEST_DIR"), "/scenes/field.ron"), include_str!("../scenes/field.ron")).unwrap();
    s.seed = seed;
    let mut app = App::from_scene(s).unwrap();
    let (e, mut p) = seat(&app);
    (p.drill, p.side, p.auto) = (drill, side, auto);
    app.world.insert(e, p);
    app
}

/// Past the kick a match begins with: somebody's first down on their own 25, or a kick of this kind from this yard line.
fn from(app: &mut App, kick: u32, at: f32) {
    frames(app, 1);
    let (e, mut p) = seat(app);
    let plays = margins::seven::PLAYS.len() as u32;
    p.then_spot = (at - 50.0) * margins::seven::YARD;
    p.mine = p.then_club;
    (p.then_down, p.then_first, p.then_try, p.phase) = (if kick == 0 { 1 } else { 4 }, p.then_spot + 10.0 * margins::seven::YARD, 0, play::FRESH);
    (p.then_kick, p.wants) = match kick { 0 => (0, 1), 1 | 2 => (0, plays + kick), _ => (kicks::OFF, kick - 2) };
    app.world.insert(e, p);
}

fn seat(app: &App) -> (Entity, Play) {
    app.world.query_ref::<(Entity, &Play)>().next().map(|(e, p)| (e, *p)).unwrap()
}

fn hold(app: &mut App, pad: Pad) {
    let e = seat(app).0;
    app.world.insert(e, pad);
}

fn frames(app: &mut App, n: u32) {
    (0..n).for_each(|_| app.frame(app.cfg.frame_ns));
}

/// Where a player's hips are, and how fast they go.
fn hips(app: &App, who: margins::Id) -> (glam::Vec3, glam::Vec3) {
    app.world.query_ref::<(&Limb, &Transform, &Velocity)>().find(|(l, _, _)| l.of == who && l.limb == body::PELVIS as u32).map(|(_, t, v)| (t.pos, v.lin)).unwrap()
}

#[test]
fn a_person_runs_where_the_stick_points() {
    let mut app = field(3, OPEN_FIELD, 0, 0);
    frames(&mut app, 50);
    let me = seat(&app).1.human;
    let from = hips(&app, me).0;
    // Straight across, flat out: away from the tackler, over the sideline in the end.
    hold(&mut app, Pad { go: [0.0, 1.0], run: 1.0, ..Default::default() });
    let mut fastest = 0.0f32;
    for _ in 0..110 {
        frames(&mut app, 1);
        fastest = fastest.max(hips(&app, me).1.length());
    }
    let to = hips(&app, me).0;
    assert!(to.z - from.z > 6.0 && (to.x - from.x).abs() < 3.0, "{from} to {to}");
    assert!(fastest > 6.5, "{fastest} m/s");
    // Let go, they stand.
    if seat(&app).1.phase == play::LIVE {
        hold(&mut app, Pad::default());
    }
}

/// Gives everyone just this much agility.
fn nimble(app: &mut App, agility: f32) {
    for a in app.world.query::<&mut Athlete>() {
        (a.top[margins::traits::AGILITY], a.gap[margins::traits::AGILITY]) = (agility, 0.0);
    }
}

/// Agility decides how a turn goes: the nimble cut, the others go round, and some have to catch themselves first.
#[test]
fn agility_decides_how_somebody_turns() {
    let turns = |agility: f32| {
        let (mut wide, mut stumbles) = (0.0, 0);
        for seed in 0..14u64 {
            let mut app = field(40 + seed, play::LANE, 0, 0);
            let (e, mut p) = seat(&app);
            p.robots = [seed as u32 % 7 + 1, 0];
            app.world.insert(e, p);
            while seat(&app).1.phase != play::LIVE {
                frames(&mut app, 1);
            }
            nimble(&mut app, agility);
            hold(&mut app, Pad { go: [1.0, 0.0], run: 1.0, ..Default::default() });
            frames(&mut app, 90);
            let me = seat(&app).1.human;
            let from = hips(&app, me).0.x;
            hold(&mut app, Pad { go: [0.0, 1.0], run: 1.0, ..Default::default() });
            frames(&mut app, 90);
            wide += (hips(&app, me).0.x - from) / 14.0;
            stumbles += seat(&app).1.tally[play::STUMBLES];
        }
        (wide, stumbles)
    };
    let (low, middle, high) = (turns(45.0), turns(68.0), turns(92.0));
    assert!(low.0 > middle.0 + 1.0 && middle.0 > high.0 + 0.3 && high.0 < 2.0, "{low:?} {middle:?} {high:?}");
    assert!(low.1 >= 3 && high.1 == 0, "{low:?} {high:?}");
}

/// A juke takes a nimble runner a lane over, and more of those who come for them go with the lie.
#[test]
fn agility_decides_what_a_juke_is_worth() {
    let jukes = |agility: f32| {
        let (mut side, mut fooled) = (0.0, 0);
        for seed in 0..24u64 {
            let mut app = field(60 + seed, OPEN_FIELD, 0, 0);
            while seat(&app).1.phase != play::LIVE {
                frames(&mut app, 1);
            }
            let me = seat(&app).1.human;
            for a in app.world.query::<&mut Athlete>().filter(|a| a.slot == 0) {
                (a.top[margins::traits::AGILITY], a.gap[margins::traits::AGILITY]) = (agility, 0.0);
            }
            hold(&mut app, Pad { go: [1.0, 0.0], run: 1.0, ..Default::default() });
            let foe = app.world.query_ref::<(Entity, &Athlete)>().find(|x| x.1.slot == 1).map(|x| [x.0.index, x.0.generation]).unwrap();
            for _ in 0..90 {
                frames(&mut app, 1);
                if hips(&app, me).0.distance(hips(&app, foe).0) < 4.0 {
                    break;
                }
            }
            let from = hips(&app, me).0.z;
            hold(&mut app, Pad { go: [1.0, 0.0], run: 1.0, buttons: margins::JUKE_RIGHT, ..Default::default() });
            frames(&mut app, 32);
            side += (hips(&app, me).0.z - from) / 24.0;
            fooled += seat(&app).1.tally[play::FOOLED];
        }
        (side, fooled)
    };
    let (low, high) = (jukes(48.0), jukes(92.0));
    assert!(high.0 > low.0 + 0.6 && high.1 >= low.1 + 5, "{low:?} {high:?}");
}

/// Every robot is off at once, stops in a few steps and cuts without falling over, on feet that hold the ground.
#[test]
fn running_answers_at_once() {
    for robot in 1..=7 {
        let mut app = field(5, play::LANE, 0, 0);
        let (e, mut p) = seat(&app);
        p.robots = [robot, 0];
        app.world.insert(e, p);
        while seat(&app).1.phase != play::LIVE {
            frames(&mut app, 1);
        }
        let me = seat(&app).1.human;
        nimble(&mut app, 85.0);
        let mut go = |go: [f32; 2], n: u32| {
            hold(&mut app, Pad { go, run: 1.0, ..Default::default() });
            frames(&mut app, n);
            let a = app.world.query_ref::<&Athlete>().find(|a| a.team == 0).copied().unwrap();
            assert_eq!(a.mode, margins::UP, "robot {robot} fell");
            (hips(&app, me).1, body::top_speed(&a))
        };
        let (v, top) = go([1.0, 0.0], 60);
        assert!(v.x > 0.85 * top, "robot {robot}: {:.1} of {top:.1} m/s after a second", v.x);
        let (v, _) = go([0.0, 0.0], 40);
        assert!(v.length() < 1.0, "robot {robot}: still {:.1} m/s", v.length());
        go([1.0, 0.0], 60);
        let (v, _) = go([0.0, 1.0], 50);
        assert!(v.z > 0.6 * top && v.x < 0.3 * top, "robot {robot}: cuts to {v}");
        let (v, _) = go([0.0, -1.0], 65);
        assert!(v.z < -0.6 * top, "robot {robot}: turns to {v}");
        go([0.0, 0.0], 60);
    }
}

#[test]
fn a_person_throws_with_a_button() {
    let mut caught = 0;
    for seed in 1..=8 {
        let mut app = field(seed, PASSING, 0, 0);
        frames(&mut app, 60);
        assert_eq!(seat(&app).1.phase, play::SET, "waits for the snap");
        hold(&mut app, Pad { buttons: A, ..Default::default() });
        frames(&mut app, 3);
        assert_eq!(seat(&app).1.phase, play::LIVE);
        hold(&mut app, Pad::default());
        frames(&mut app, 80);
        assert_eq!(seat(&app).1.tally[THROWS], 0, "the snap throws nothing");
        hold(&mut app, Pad { buttons: X, ..Default::default() });
        frames(&mut app, 8);
        hold(&mut app, Pad::default());
        frames(&mut app, 60);
        let p = seat(&app).1;
        assert_eq!(p.tally[THROWS], 1, "seed {seed}");
        frames(&mut app, 100);
        caught += seat(&app).1.tally[CATCHES].min(1);
    }
    assert!(caught >= 1, "nobody ever catches one");
}

#[test]
fn a_person_brings_a_runner_down() {
    let (mut grabs, mut downs) = (0, 0);
    for seed in 1..=8 {
        let mut app = field(seed, OPEN_FIELD, 1, 0);
        for _ in 0..300 {
            frames(&mut app, 1);
            let p = seat(&app).1;
            if p.phase == play::OVER {
                downs += (p.result == play::TACKLED) as u32;
                break;
            }
            let Some((him, _)) = app.world.query_ref::<(Entity, &Athlete)>().find(|x| x.1.carries != 0).map(|(e, a)| ([e.index, e.generation], a.job)) else { continue };
            // Towards where he will be, arms out when near.
            let ((at, v), (me, _)) = (hips(&app, him), hips(&app, p.human));
            let d = at + v * ((at - me).length() / 12.0) - me;
            let d = glam::Vec2::new(d.x, d.z).normalize_or_zero();
            let near = (at - me).length() < 2.5;
            hold(&mut app, Pad { go: d.to_array(), run: 1.0, buttons: if near { RB } else { 0 }, ..Default::default() });
        }
        grabs += seat(&app).1.tally[GRABS];
    }
    assert!(grabs >= 4 && downs >= 2, "{grabs} grabs, {downs} tackles in 8 plays");
}

/// No magnetism: at the moment a hand takes hold, it is where the thing it takes is.
#[test]
fn hands_hold_only_what_they_touch() {
    let (mut on_men, mut on_ball) = (0, 0);
    for (drill, seeds) in [(OPEN_FIELD, 1..=6), (PASSING, 1..=8)] {
        for seed in seeds {
            let mut app = field(seed, drill, 0, 1);
            // One step of the game at a time, so that a hold is seen as it was made.
            let step = 1_000_000_000 / 120;
            for _ in 0..720 {
                app.frame(step);
                for (g, h) in app.world.query_ref::<(&grip::Grip, &Hold)>() {
                    let new = g.since < 0.004 && g.kind != grip::CRADLE;
                    if !new {
                        continue;
                    }
                    let place = |i: [u32; 2], at: glam::Vec3| app.world.get::<Transform>(Entity { index: i[0], generation: i[1] }).map(|t| t.pos + t.rot * at);
                    let (Some(a), Some(b)) = (place(h.a, h.at_a), place(h.b, h.at_b)) else { continue };
                    // (The step it was made in has moved both on: two who meet at 12 m/s by 10 cm.)
                    assert!(a.distance(b) < 0.12, "seed {seed}: a hand holds what is {:.2} m away", a.distance(b));
                    if g.kind == grip::ON_PLAYER { on_men += 1 } else { on_ball += 1 }
                }
            }
        }
    }
    assert!(on_men > 4 && on_ball > 4, "{on_men} on players, {on_ball} on the ball");
}

/// The ground carries whoever stands on it, and nobody whose feet have both left it.
#[test]
fn nobody_hangs_in_the_air() {
    let (mut longest, mut stood) = (0u32, 0u32);
    for seed in 1..=10 {
        let mut app = field(seed, OPEN_FIELD, 0, 1);
        let mut off = [0u32; 2];
        for _ in 0..400 {
            frames(&mut app, 1);
            let parts = app.world.resource::<russet_core::grunge::Parts>();
            for (e, a, s) in app.world.query_ref::<(Entity, &Athlete, &russet_core::rigid::Shape)>() {
                let (d, mut b) = (parts.0[s.hull_index()].doll.as_ref().unwrap(), Vec::new());
                let up = a.mode == margins::UP && body::gather(&app.world, d, e, &mut b);
                let high = |k| russet_core::muscle::lowest(&d.limbs[body::foot(k)], &b[body::foot(k)]);
                let off = &mut off[a.slot as usize % 2];
                *off = if up && high(0).min(high(1)) > 0.06 { *off + 1 } else { 0 };
                stood += up as u32;
                longest = longest.max(*off);
            }
        }
    }
    assert!(stood > 1000, "{stood} frames on their feet");
    assert!(longest <= 32, "{:.2} s upright with both feet off the ground", longest as f32 / 60.0);
}

/// After a tackle they lie there two to three seconds, get up by themselves, and are given the time.
#[test]
fn who_is_brought_down_gets_up_again() {
    let (mut fell, mut stood, mut shoves, mut waited) = (0, 0, 0, 0);
    for seed in 1..=32 {
        let mut app = field(seed, OPEN_FIELD, 0, 1);
        let mut lay = std::collections::BTreeMap::new();
        let mut last = Vec::new();
        for _ in 0..60 * 26 {
            frames(&mut app, 1);
            let p = seat(&app).1;
            if p.count > 1 {
                break;
            }
            let men: Vec<Athlete> = app.world.query_ref::<&Athlete>().copied().collect();
            if p.phase == play::OVER {
                // (In one go: whoever is shoved over again lies there twice.)
                for a in &men {
                    let (now, most) = lay.entry(a.slot).or_insert((0u32, 0u32));
                    *now = if a.mode == margins::DOWN && a.slam >= 0.0 { *now + 1 } else { 0 };
                    *most = (*most).max(*now);
                }
                last = men;
            }
        }
        shoves += last.iter().map(|a| a.shoves).sum::<u32>();
        for (slot, (_, n)) in lay.into_iter().filter(|x| x.1.1 > 0) {
            let a = last.iter().find(|a| a.slot == slot).unwrap();
            fell += 1;
            stood += (a.mode == margins::UP) as u32;
            // (Longer under somebody, who gets up first: up to six seconds.)
            assert!(n as f32 / 60.0 < 6.2 || a.mode == margins::DOWN, "seed {seed}: {n} frames");
            waited += (n as f32 / 60.0 > 4.7) as u32;
            println!("seed {seed} slot {slot}: lay {:.1} s, now {}, {} shoves, robot {}", n as f32 / 60.0, a.mode, a.shoves, a.which);
        }
    }
    assert!(fell >= 20 && stood * 10 >= fell * 8, "{stood} of {fell} got up");
    assert!(waited * 4 <= fell, "{waited} of {fell} lay there for long");
    assert!(shoves > 0, "nobody minds");
}

/// The computer takes over the person's player at the press of a button, and gives them back.
#[test]
fn the_computer_can_play_for_a_person() {
    let mut app = field(3, OPEN_FIELD, 0, 0);
    frames(&mut app, 60);
    let me = seat(&app).1.human;
    let from = hips(&app, me).0;
    hold(&mut app, Pad { buttons: margins::AUTO, ..Default::default() });
    frames(&mut app, 2);
    hold(&mut app, Pad::default());
    frames(&mut app, 60);
    assert_eq!(seat(&app).1.auto, 1);
    assert!(hips(&app, me).0.x - from.x > 1.5, "runs without a hand on the stick");
    hold(&mut app, Pad { buttons: margins::AUTO, ..Default::default() });
    frames(&mut app, 2);
    assert_eq!(seat(&app).1.auto, 0);
}

/// The same hands make the same game, bit for bit, however many threads it runs on.
#[test]
fn the_same_hands_the_same_game() {
    let run = |threads: usize| {
        rayon::ThreadPoolBuilder::new().num_threads(threads).build().unwrap().install(|| {
            let mut out = Vec::new();
            for drill in [OPEN_FIELD, PASSING] {
                let mut app = field(9, drill, 0, 0);
                for k in 0..12u32 {
                    let way = libm::sincosf(k as f32);
                    hold(&mut app, Pad { look: [0.0; 2], go: [0.8, way.0 * 0.6], aim: [0.0, if k % 4 == 3 { way.1.signum() } else { 0.0 }], run: 1.0, buttons: [0, A, 0, X, RB, 0][k as usize % 6] });
                    frames(&mut app, 30);
                    out.push(app.world.state_hash());
                }
            }
            out
        })
    };
    let one = run(1);
    assert_eq!(one, run(1));
    assert_eq!(one, run(3));
}

/// Both reach the same peaks; only where they start leans a little.
#[test]
fn someone_of_each_job_can_be_anyone() {
    let app = field(4, PASSING, 0, 1);
    let jobs: Vec<u32> = app.world.query_ref::<&Athlete>().map(|a| a.job).collect();
    assert!(jobs.is_empty(), "nobody is there before the first step");
    let mut app = app;
    frames(&mut app, 2);
    let mut jobs: Vec<u32> = app.world.query_ref::<&Athlete>().map(|a| a.job).collect();
    jobs.sort();
    let mut meant = vec![Job::Passer as u32, Job::Receiver as u32, Job::Receiver as u32, Job::Cover as u32, Job::Cover as u32];
    meant.sort();
    assert_eq!(jobs, meant);
}

/// Whoever still has the ball when the play is over gets rid of it: mostly the hands just open, and now
/// and then, by their temper, it is thrown.
#[test]
fn nobody_keeps_the_ball() {
    let (mut had, mut thrown, mut late) = (0, 0, 0);
    for seed in 1..=44 {
        let mut app = field(seed, OPEN_FIELD, 0, 1);
        let (mut has, mut flew, mut before) = (false, false, None::<Athlete>);
        for _ in 0..60 * 26 {
            frames(&mut app, 1);
            let p = seat(&app).1;
            if p.count > 1 {
                break;
            }
            if p.phase == play::OVER {
                let holder = app.world.query_ref::<&Athlete>().find(|a| a.carries != 0).copied();
                // (Not while they lie there or get up, and not at once when they stand.)
                if holder.is_none() && let Some(b) = before {
                    assert!(b.mode == margins::UP && b.stood > 0.6, "seed {seed}: let go in mode {} after {:.2} s", b.mode, b.stood);
                }
                (before, has) = (holder, holder.is_some());
                had += (has && p.clock < 0.02) as u32;
                flew |= app.world.query_ref::<&margins::flight::Ball>().any(|b| b.state == margins::flight::THROWN);
            }
        }
        thrown += flew as u32;
        // (Whoever still lies there by then, or has only just got up again, hasn't had the time.)
        let up = before.is_some_and(|b| b.mode == margins::UP && b.stood > 1.2);
        assert!(!has || !up, "seed {seed}: still has it");
        late += has as u32;
    }
    assert!(late <= 3, "{late} of 44 never got rid of it");
    assert!(had >= 12 && thrown > 0 && thrown * 2 < had, "{thrown} of {had} thrown");
}

/// Getting up bends no back like a hinge and whips no trunk round.
#[test]
fn getting_up_is_smooth() {
    use russet_core::components::{Transform, Velocity};
    use russet_core::doll::Limb;
    let (mut rises, mut bends, mut whips) = (std::collections::BTreeSet::new(), 0.0f32, 0.0f32);
    // (Whoever lies there bent, over an arm or somebody's leg, may still be for a moment: no more than a little further.)
    let mut lay = std::collections::BTreeMap::new();
    for seed in 20..28 {
        let mut app = field(seed, OPEN_FIELD, 0, 1);
        while seat(&app).1.count <= 1 && app.world.resource::<russet_core::components::Time>().tick < 120 * 26 {
            frames(&mut app, 1);
            let who: Vec<([u32; 2], u32, f32)> = app.world.query_ref::<(russet_ecs::Entity, &Athlete)>().filter(|(_, a)| a.mode == margins::RISE).map(|(e, a)| ([e.index, e.generation], a.slot, a.clock)).collect();
            for (e, slot, clock) in who {
                let of = |k: usize| app.world.query_ref::<(&Limb, &Transform, &Velocity)>().find(|(l, _, _)| l.of == e && l.limb as usize == k).map(|(_, t, v)| (t.rot * glam::Vec3::Y, v.ang.length())).unwrap();
                let (hips, chest) = (of(margins::body::PELVIS), of(margins::body::CHEST));
                let bend = hips.0.angle_between(chest.0).to_degrees();
                if clock <= 0.1 {
                    lay.insert((seed, e), bend);
                    continue;
                }
                rises.insert((seed, slot));
                let was = lay.get(&(seed, e)).copied().unwrap_or(0.0);
                bends = bends.max(if clock < 0.4 { bend - (was - 20.0).max(0.0) } else { bend });
                whips = whips.max(hips.1);
            }
        }
    }
    assert!(rises.len() >= 6 && bends < 28.0 && whips < 10.0, "{} rises, {bends:.0} degrees, {whips:.1} rad/s", rises.len());
}

/// Once a hand has hold of them, the heaviest robot stays up against the lightest more often than the other way round.
/// (Whether a hand gets there at all is a matter of quickness.)
#[test]
fn weight_decides_who_goes_down() {
    // Of the plays with a grab in them: how many, and how many ended on the ground.
    let caught = |robots: [u32; 2], seeds: std::ops::Range<u64>| {
        let mut out = (0, 0);
        for seed in seeds {
            let mut app = field(100 + seed, OPEN_FIELD, 0, 1);
            let (e, mut p) = seat(&app);
            p.robots = robots;
            app.world.insert(e, p);
            while seat(&app).1.phase != play::OVER {
                frames(&mut app, 1);
            }
            let p = seat(&app).1;
            if p.tally[GRABS] > 0 {
                out = (out.0 + 1, out.1 + (p.result == play::TACKLED) as u32);
            }
        }
        out
    };
    let share = |robots: [u32; 2]| {
        let (n, down) = std::thread::scope(|s| [0..45, 45..90, 90..135, 135..180].map(|r| s.spawn(move || caught(robots, r))).map(|t| t.join().unwrap()).into_iter().fold((0, 0), |a, b| (a.0 + b.0, a.1 + b.1)));
        assert!(n >= 25, "only {n} plays with a grab");
        down as f32 / n as f32
    };
    let (heavy, light) = (share([1, 2]), share([2, 1]));
    println!("{heavy} {light}");
    assert!(heavy + 0.08 <= light, "caught, a Slab goes down {heavy:.2} of the time, a Blade {light:.2}");
}

/// A hand meets a robot's armour where it is drawn: at the face of the box, not at a bone inside it.
#[test]
fn a_hand_touches_the_face_of_a_box() {
    use glam::{Quat, Vec3};
    let app = field(1, OPEN_FIELD, 0, 1);
    let parts = app.world.resource::<russet_core::grunge::Parts>().0.clone();
    let slab = parts.iter().find(|p| p.name == "home_kites_72").unwrap().doll.clone().unwrap();
    let chest = &slab.limbs[body::CHEST];
    let half = chest.block.expect("a robot's chest is a box");
    for turn in [Quat::IDENTITY, Quat::from_rotation_y(0.7), Quat::from_rotation_x(1.1)] {
        let at = Vec3::new(3.0, 1.5, -2.0);
        let b = russet_core::muscle::Body { e: Entity { index: 0, generation: 0 }, x: Transform { pos: at, rot: turn, scale: 1.0 }, v: Velocity::default(), r: Quat::IDENTITY, hurt: 0.0 };
        let hand = |gap: f32| {
            let x = half.x + 0.05 + gap;
            (at + turn * Vec3::new(x, -0.04, 0.02), at + turn * Vec3::new(x, 0.04, 0.02), 0.05)
        };
        for gap in [0.20, 0.02, -0.03] {
            let (_, on, d) = grip::touch(hand(gap), chest, &b);
            assert!((d - gap).abs() < 2e-3, "{d} m, not {gap}");
            assert!((turn.inverse() * (on - at)).x > half.x - 2e-3, "it touches the front");
        }
    }
}

/// Fourteen on the field, each on their side of the ball; a person changes the play and snaps it.
#[test]
fn seven_against_seven_line_up() {
    let mut app = field(1, MATCH, 0, 0);
    frames(&mut app, 30);
    let (_, p) = seat(&app);
    assert_eq!((p.phase, p.kick, p.quarter), (play::SET, kicks::OFF, 1), "a match begins with a kick");
    from(&mut app, 0, 25.0);
    frames(&mut app, 30);
    let (_, p) = seat(&app);
    assert_eq!((p.phase, p.side, p.down, p.quarter, p.kick), (play::SET, 0, 1, 1, 0));
    let men: Vec<Athlete> = app.world.query_ref::<&Athlete>().copied().collect();
    assert_eq!([0, 1].map(|t| men.iter().filter(|a| a.team == t).count()), [7, 7]);
    for (e, a) in app.world.query_ref::<(Entity, &Athlete)>() {
        let x = hips(&app, [e.index, e.generation]).0.x;
        assert!(if a.team == 0 { x < p.line } else { x > p.line }, "{} at {x}, the ball at {}", a.slot, p.line);
    }
    let way = |app: &App| app.world.query_ref::<&Athlete>().find(|a| a.slot == 1).unwrap().path;
    let before = way(&app);
    hold(&mut app, Pad { buttons: JUKE_RIGHT, ..Default::default() });
    frames(&mut app, 2);
    assert_eq!(seat(&app).1.call, (p.call + 1) % seven::PLAYS.len() as u32);
    assert_ne!(before, way(&app), "they know of it");
    hold(&mut app, Pad::default());
    frames(&mut app, 120);
    assert_eq!(seat(&app).1.phase, play::SET, "nobody snaps it but the person");
    hold(&mut app, Pad { buttons: SNAP, ..Default::default() });
    frames(&mut app, 2);
    assert_eq!(seat(&app).1.phase, play::LIVE);
}

/// Each of the four can be thrown to, with a button of their own.
#[test]
fn a_person_throws_to_any_of_four() {
    for (button, slot) in play::TO.into_iter().take(4) {
        let mut app = field(1, MATCH, 0, 0);
        from(&mut app, 0, 25.0);
        frames(&mut app, 60);
        hold(&mut app, Pad { buttons: SNAP, ..Default::default() });
        frames(&mut app, 2);
        hold(&mut app, Pad::default());
        frames(&mut app, 45);
        hold(&mut app, Pad { buttons: button, ..Default::default() });
        frames(&mut app, 8);
        hold(&mut app, Pad::default());
        frames(&mut app, 50);
        let to = app.world.query_ref::<&margins::flight::Ball>().next().unwrap().to;
        let who = app.world.get::<Athlete>(Entity { index: to[0], generation: to[1] }).map(|a| a.slot);
        assert_eq!((seat(&app).1.tally[THROWS], who), (1, Some(slot)));
    }
}

/// A match goes on by itself: every play ends, passes are caught, and knocked away, by hands.
#[test]
fn a_match_plays_on() {
    // (Kicks have rules of their own: the plays that are left are counted, and what was caught in them.)
    let all: Vec<([u32; 3], u32, f32)> = std::thread::scope(|s| {
        let runs: Vec<_> = (0..4u64)
            .map(|k| {
                s.spawn(move || {
                    let mut app = field(70 + k, MATCH, 0, 1);
                    let mut longest = 0.0f32;
                    let (mut sum, mut plays, mut was) = ([0; 3], 0, seat(&app).1);
                    while seat(&app).1.count < 16 {
                        frames(&mut app, 1);
                        // (Whatever happens to it, no arm whips about like a string.)
                        let spin = app.world.query_ref::<(&russet_core::doll::Limb, &Velocity)>().fold(0.0f32, |m, x| m.max(x.1.ang.length()));
                        assert!(spin < 250.0, "seed {}: a limb turns at {spin} rad/s", 70 + k);
                        let (_, p) = seat(&app);
                        if p.phase == play::LIVE {
                            longest = longest.max(p.clock);
                        }
                        if p.kick == 0 && p.count == was.count {
                            for (n, k) in [THROWS, CATCHES, SWATS].into_iter().enumerate() {
                                sum[n] += p.tally[k].saturating_sub(was.tally[k]);
                            }
                            plays += (p.phase == play::OVER && was.phase == play::LIVE) as u32;
                        }
                        was = p;
                    }
                    (sum, plays, longest)
                })
            })
            .collect();
        runs.into_iter().map(|r| r.join().unwrap()).collect()
    });
    let sum = |k: usize| all.iter().map(|x| x.0[k]).sum::<u32>();
    let plays: u32 = all.iter().map(|x| x.1).sum();
    assert!(all.iter().all(|x| x.2 < 20.5), "{all:?}");
    let (thrown, caught, away) = (sum(0), sum(1), sum(2));
    println!("{plays} plays: {thrown} thrown, {caught} caught, {away} knocked away");
    assert!(thrown * 10 > plays * 7 && caught * 10 > thrown * 4 && caught < thrown + 4 && away > 0, "{plays} plays: {all:?}");
}

/// The last whistle, and then another match.
#[test]
fn a_match_is_over_and_another_begins() {
    let mut app = field(4, MATCH, 0, 1);
    frames(&mut app, 10);
    let (e, mut p) = seat(&app);
    (p.quarter, p.left, p.score) = (4, 0.1, [7, 14]);
    app.world.insert(e, p);
    let mut over = false;
    for _ in 0..60 * 60 {
        frames(&mut app, 1);
        over |= seat(&app).1.over != 0;
        if seat(&app).1.matches == 2 {
            break;
        }
    }
    let p = seat(&app).1;
    assert!(over && p.matches == 2 && p.score == [0, 0] && p.quarter == 1, "{p:?}");
}

/// Whoever has the ball goes over what is low in front of them, the nimble ones higher, and runs on.
#[test]
fn a_carrier_hurdles() {
    let over = |agility: f32| {
        let mut high = 0.0f32;
        for robot in [2, 4, 6] {
            let mut app = field(90, play::LANE, 0, 0);
            let (e, mut p) = seat(&app);
            p.robots = [robot, 0];
            app.world.insert(e, p);
            while seat(&app).1.phase != play::LIVE {
                frames(&mut app, 1);
            }
            nimble(&mut app, agility);
            hold(&mut app, Pad { go: [1.0, 0.0], run: 1.0, ..Default::default() });
            frames(&mut app, 80);
            let me = seat(&app).1.human;
            hold(&mut app, Pad { go: [1.0, 0.0], run: 1.0, buttons: JUMP, ..Default::default() });
            frames(&mut app, 2);
            hold(&mut app, Pad { go: [1.0, 0.0], run: 1.0, ..Default::default() });
            let mut top = 0.0f32;
            for _ in 0..70 {
                frames(&mut app, 1);
                let feet = app.world.query_ref::<(&Limb, &Transform)>().filter(|(l, _)| l.of == me && [body::foot(0) as u32, body::foot(1) as u32].contains(&l.limb)).map(|x| x.1.pos.y).fold(f32::MAX, f32::min);
                top = top.max(feet);
            }
            let a = app.world.query_ref::<&Athlete>().next().copied().unwrap();
            assert!(a.mode == margins::UP && a.carries != 0 && hips(&app, me).1.length() > 4.0, "robot {robot} runs on: mode {} at {}", a.mode, hips(&app, me).1.length());
            assert_eq!(seat(&app).1.tally[play::HURDLES], 1);
            high += top / 3.0;
        }
        high
    };
    let (low, high) = (over(50.0), over(92.0));
    assert!(low > 0.4 && high > low + 0.25, "{low} and {high} m");
}

/// On defence they jump whenever they like, a throw or not.
#[test]
fn a_person_jumps_before_the_throw() {
    let mut jumped = 0;
    for (seed, runs) in [(3, false), (4, true), (5, true)] {
        let mut app = field(seed, PASSING, 1, 0);
        while seat(&app).1.phase != play::LIVE || seat(&app).1.clock < 0.3 {
            frames(&mut app, 1);
        }
        let me = seat(&app).1.human;
        assert_eq!(of(&app, me).team, 1);
        let pad = Pad { go: [if runs { -1.0 } else { 0.0 }, 0.0], run: 1.0, ..Default::default() };
        hold(&mut app, pad);
        frames(&mut app, 25);
        let stood = hips(&app, me).0.y;
        hold(&mut app, Pad { buttons: JUMP, ..pad });
        frames(&mut app, 8);
        hold(&mut app, pad);
        let (mut high, mut thrown) = (0.0f32, false);
        for _ in 0..24 {
            frames(&mut app, 1);
            thrown |= app.world.query_ref::<&margins::flight::Ball>().any(|b| b.state == margins::flight::THROWN);
            high = high.max(hips(&app, me).0.y);
        }
        println!("seed {seed}: {:.2} m up, thrown {thrown}", high - stood);
        jumped += (high > stood + 0.25 && !thrown) as u32;
    }
    assert!(jumped >= 2, "{jumped}");
}

/// Behind the line a passer jukes to either side, jumps where he stands (not in the first two seconds: there the button
/// keeps the ball), and can throw from up there.
#[test]
fn a_passer_jukes_and_jumps() {
    let start = |seed, from: f32| {
        let mut app = field(seed, PASSING, 0, 0);
        frames(&mut app, 60);
        hold(&mut app, Pad { buttons: SNAP, ..Default::default() });
        frames(&mut app, 4);
        hold(&mut app, Pad::default());
        while seat(&app).1.phase != play::LIVE || seat(&app).1.clock < from {
            frames(&mut app, 1);
        }
        let me = seat(&app).1.human;
        assert!(of(&app, me).team == 0 && of(&app, me).carries != 0);
        (app, me)
    };
    for (seed, button, way) in [(3, margins::JUKE_LEFT, -1.0f32), (4, margins::JUKE_RIGHT, 1.0)] {
        let (mut app, me) = start(seed, 0.35);
        let from = hips(&app, me).0;
        hold(&mut app, Pad { buttons: button, ..Default::default() });
        frames(&mut app, 2);
        hold(&mut app, Pad::default());
        frames(&mut app, 40);
        let z = (hips(&app, me).0.z - from.z) * way;
        assert!(z > 0.5 && of(&app, me).carries != 0 && seat(&app).1.tally[play::JUKES] >= 1, "{z} m to the side");
    }
    let mut thrown = 0;
    for seed in [3, 4, 5] {
        let (mut app, me) = start(seed, margins::mind::STAYS + 0.02);
        let stood = hips(&app, me).0.y;
        hold(&mut app, Pad { buttons: JUMP, ..Default::default() });
        frames(&mut app, 4);
        hold(&mut app, Pad { buttons: margins::A, ..Default::default() });
        frames(&mut app, 4);
        hold(&mut app, Pad::default());
        let (mut high, mut up) = (0.0f32, false);
        for _ in 0..40 {
            frames(&mut app, 1);
            high = high.max(hips(&app, me).0.y - stood);
            up |= of(&app, me).mode == margins::LEAP && app.world.query_ref::<&margins::flight::Ball>().any(|b| b.state == margins::flight::THROWN);
        }
        println!("seed {seed}: {high:.2} m up, thrown up there: {up}");
        assert!(high > 0.25, "{high}");
        thrown += up as u32;
    }
    assert!(thrown >= 2, "{thrown}");
}

/// On defence the person is whom they choose, and the computer goes on with the one they leave.
#[test]
fn a_person_switches_players() {
    let mut app = field(3, MATCH, 0, 0);
    let mut seed = 3;
    frames(&mut app, 20);
    while seat(&app).1.side != 1 || seat(&app).1.kick != 0 {
        seed += 1;
        app = field(seed, MATCH, 0, 0);
        from(&mut app, 0, 25.0);
        let (e, p) = seat(&app);
        app.world.insert(e, Play { mine: 1 - p.then_club, ..p });
        frames(&mut app, 20);
    }
    let slot = |app: &App| { let h = seat(app).1.human; app.world.get::<Athlete>(Entity { index: h[0], generation: h[1] }).map(|a| (a.team, a.slot)).unwrap() };
    let mut seen = vec![slot(&app)];
    for _ in 0..7 {
        hold(&mut app, Pad { buttons: SWITCH, ..Default::default() });
        frames(&mut app, 2);
        hold(&mut app, Pad::default());
        frames(&mut app, 2);
        if seat(&app).1.phase != play::SET {
            break;
        }
        seen.push(slot(&app));
    }
    assert!(seen.len() > 2 && seen.windows(2).all(|x| x[0] != x[1]) && seen.iter().all(|x| x.0 == 1), "{seen:?}");
    // They stand still where nobody holds a stick; whoever they were runs again once they are somebody else.
    while seat(&app).1.phase != play::LIVE {
        frames(&mut app, 1);
    }
    frames(&mut app, 30);
    let me = seat(&app).1.human;
    assert!(hips(&app, me).1.length() < 1.5);
    hold(&mut app, Pad { buttons: SWITCH, ..Default::default() });
    frames(&mut app, 2);
    hold(&mut app, Pad::default());
    assert_ne!(seat(&app).1.human, me);
    let mut fastest = 0.0f32;
    for _ in 0..60 {
        frames(&mut app, 1);
        fastest = fastest.max(hips(&app, me).1.length());
    }
    assert!(fastest > 2.0, "{fastest}");
}

fn of(app: &App, who: margins::Id) -> Athlete {
    app.world.get::<Athlete>(Entity { index: who[0], generation: who[1] }).copied().unwrap()
}

/// The other one in the open field.
fn foe(app: &App) -> margins::Id {
    let me = seat(app).1.human;
    app.world.query_ref::<(Entity, &Athlete)>().map(|(e, _)| [e.index, e.generation]).find(|i| *i != me).unwrap()
}

fn set(app: &mut App, who: margins::Id, traits: &[(usize, f32)]) {
    let a = app.world.get_mut::<Athlete>(Entity { index: who[0], generation: who[1] }).unwrap();
    for (k, v) in traits {
        (a.top[*k], a.gap[*k]) = (*v, 0.0);
    }
}

/// Straight at each other in the open field with these buttons once they are `near` (m): how often somebody was met, and
/// whether the runner was down soon after.
fn meet(side: u32, buttons: u32, near: f32, mine: f32, theirs: f32) -> (u32, u32) {
    use margins::traits::{STRENGTH, TACKLING};
    let some = |seeds: std::ops::Range<u64>| {
    let (mut met, mut down) = (0, 0);
    for seed in seeds {
        let mut app = field(200 + seed, OPEN_FIELD, side, 0);
        while seat(&app).1.phase != play::LIVE {
            frames(&mut app, 1);
        }
        let (me, them) = (seat(&app).1.human, foe(&app));
        set(&mut app, me, &[(STRENGTH, mine), (TACKLING, mine)]);
        set(&mut app, them, &[(STRENGTH, theirs), (TACKLING, theirs)]);
        for _ in 0..150 {
            let d = hips(&app, them).0 - hips(&app, me).0;
            let to = d + hips(&app, them).1 * 0.12;
            let after = side == 0 && seat(&app).1.tally[play::HITS] > 0;
            let go = if after { glam::Vec2::X } else { glam::Vec2::new(to.x, to.z).normalize_or_zero() };
            let on = d.length() < near;
            hold(&mut app, Pad { go: go.to_array(), look: go.to_array(), run: 1.0, buttons: if on { buttons } else { 0 }, ..Default::default() });
            frames(&mut app, 1);
            if seat(&app).1.phase != play::LIVE {
                break;
            }
        }
        met += (seat(&app).1.tally[play::HITS] > 0) as u32;
        down += (seat(&app).1.result == play::TACKLED) as u32;
    }
    (met, down)
    };
    std::thread::scope(|s| [0..18, 18..36, 36..54, 54..72].map(|r| s.spawn(move || some(r))).map(|t| t.join().unwrap())).into_iter().fold((0, 0), |a, b| (a.0 + b.0, a.1 + b.1))
}

/// A shoulder brings down more of those it meets the stronger it is, high or low, and a runner's own goes through a weak
/// tackler.
#[test]
fn shoulders_count_for_what_is_behind_them() {
    let near = 1.8;
    let (strong, weak, low) = (meet(1, BOOM, near, 92.0, 60.0), meet(1, BOOM, near, 50.0, 92.0), meet(1, LOW, near, 88.0, 65.0));
    eprintln!("hit strong {strong:?} weak {weak:?} low {low:?}");
    let (run, held) = (meet(0, BOOM, 1.7, 94.0, 55.0), meet(0, 0, 1.7, 94.0, 55.0));
    eprintln!("boom {run:?} without {held:?}");
    assert!(strong.0 >= 28 && strong.1 > weak.1 && low.1 >= 17, "{strong:?} {weak:?} {low:?}");
    assert!(run.0 >= 40, "{run:?} {held:?}");
}

/// A dive goes where it is asked to, whoever is there, every time; and it costs time on the ground.
#[test]
fn a_dive_goes_where_it_is_pointed() {
    for seed in 0..12u64 {
        let mut app = field(300 + seed, OPEN_FIELD, 1, 0);
        while seat(&app).1.phase != play::LIVE {
            frames(&mut app, 1);
        }
        let me = seat(&app).1.human;
        let side = if seed % 2 == 0 { 1.0 } else { -1.0 };
        hold(&mut app, Pad { go: [0.0, side], run: 1.0, ..Default::default() });
        frames(&mut app, 25 + seed as u32);
        let from = hips(&app, me).0;
        hold(&mut app, Pad { go: [0.0, side], run: 1.0, buttons: DIVE, ..Default::default() });
        frames(&mut app, 2);
        hold(&mut app, Pad { go: [0.0, side], run: 1.0, ..Default::default() });
        let mut flew = false;
        for _ in 0..40 {
            frames(&mut app, 1);
            flew |= of(&app, me).mode == margins::LEAP;
        }
        let d = hips(&app, me).0 - from;
        assert!(flew && d.z * side > 2.0 && d.x.abs() < 0.6 * d.z.abs(), "seed {seed}: {d}, flew {flew}");
        if seat(&app).1.phase == play::LIVE {
            assert_ne!(of(&app, me).mode, margins::UP, "seed {seed}: down for it");
        }
    }
}

/// An arm held out goes for whoever is nearest by itself, with the hand that is free: the ball changes hands for it.
#[test]
fn a_stiff_arm_changes_hands() {
    let (mut swapped, mut met, mut lost) = (0, 0, 0);
    for seed in 0..24u64 {
        let mut app = field(400 + seed, OPEN_FIELD, 0, 0);
        while seat(&app).1.phase != play::LIVE {
            frames(&mut app, 1);
        }
        let (me, them) = (seat(&app).1.human, foe(&app));
        let was = of(&app, me).side;
        let mut other = false;
        for _ in 0..110 {
            // (Past him on the side of the ball, so that he comes from there.)
            let z = hips(&app, them).0.z - hips(&app, me).0.z;
            hold(&mut app, Pad { go: [1.0, (z - 1.1) * 0.5], run: 1.0, buttons: ARM, ..Default::default() });
            frames(&mut app, 1);
            let a = of(&app, me);
            other |= a.carries != 0 && a.side != was;
        }
        swapped += other as u32;
        let p = seat(&app).1;
        (met, lost) = (met + (p.tally[play::ARMS] > 0) as u32, lost + p.tally[play::FUMBLES]);
    }
    eprintln!("swapped {swapped} met {met} lost {lost}");
    assert!(swapped >= 8 && met >= 6 && lost <= 4, "swapped {swapped}, met {met}, lost {lost}");
}

/// A pass is over the moment it touches the ground, and nobody has it after that.
#[test]
fn the_ground_kills_a_pass() {
    use margins::flight::{Ball, THROWN};
    let mut seen = 0;
    for seed in 0..3u64 {
        let mut app = field(500 + seed, MATCH, 0, 1);
        let mut lay = 0;
        for _ in 0..60 * 100 {
            frames(&mut app, 1);
            let p = seat(&app).1;
            let (b, t) = app.world.query_ref::<(&Ball, &Transform)>().next().map(|(b, t)| (*b, *t)).unwrap();
            // (Pressed down by hands it can get there at the very end of a frame: then the next one ends it.)
            lay = if b.state == THROWN && b.live == 0 && margins::flight::low(&t) < 0.01 && p.clock > 0.0 { lay + 1 } else { 0 };
            if lay > 1 || lay == 1 && p.phase == play::OVER {
                assert!(p.phase == play::OVER && b.dead == 1, "seed {seed}: {} {:?}", p.phase, b);
                seen += 1;
            }
            if b.dead == 1 && b.state == THROWN {
                assert!(app.world.query_ref::<&Athlete>().all(|a| a.carries == 0));
            }
        }
    }
    assert!(seen > 0);
}

/// Hit while the arm goes back, a passer who throws well under pressure gets off about the throw he meant to; one who
/// doesn't throws something else. And on the run less gets lost.
#[test]
fn pressure_is_a_matter_of_tup() {
    use margins::flight::{Ball, THROWN};
    use margins::traits::{ACCURACY, POWER, RELEASE, TUP};
    // The speed the ball leaves with, if it does.
    let throw = |seed: u64, tup: f32, hit: f32, run: f32| -> Option<(glam::Vec3, f32)> {
        let mut app = field(600 + seed, PASSING, 0, 0);
        frames(&mut app, 60);
        hold(&mut app, Pad { buttons: A, ..Default::default() });
        frames(&mut app, 3);
        let me = seat(&app).1.human;
        set(&mut app, me, &[(ACCURACY, 88.0), (POWER, 85.0), (RELEASE, 80.0), (TUP, tup)]);
        hold(&mut app, Pad { go: [0.0, run], ..Default::default() });
        frames(&mut app, 70);
        hold(&mut app, Pad { go: [0.0, run], buttons: X, ..Default::default() });
        frames(&mut app, 3);
        hold(&mut app, Pad { go: [0.0, run], ..Default::default() });
        let mut done = hit == 0.0;
        for _ in 0..90 {
            frames(&mut app, 1);
            if !done && of(&app, me).throws > 0.14 {
                done = true;
                let own: Vec<Entity> = app.world.query_ref::<(Entity, &Limb)>().filter(|(_, l)| l.of == me).map(|(e, _)| e).collect();
                own.into_iter().for_each(|e| app.world.get_mut::<Velocity>(e).unwrap().lin += glam::Vec3::new(-0.6, 0.0, 1.0) * hit);
            }
            let (b, v) = app.world.query_ref::<(&Ball, &Velocity)>().next().map(|(b, v)| (*b, *v)).unwrap();
            if b.state == THROWN {
                return Some((v.lin, of(&app, me).stance));
            }
        }
        None
    };
    // How far off the throw nobody bothers it goes (m/s), on the whole; one that never leaves counts for a lot.
    let off = |tup: f32, hit: f32| (0..10).filter_map(|s| Some((throw(s, tup, 0.0, 0.0)?, throw(s, tup, hit, 0.0)))).map(|(a, b)| b.map_or(12.0, |b| a.0.distance(b.0).min(12.0))).sum::<f32>() / 10.0;
    let (good, bad) = std::thread::scope(|s| {
        let a = s.spawn(|| off(97.0, 2.2));
        (a.join().unwrap(), off(52.0, 2.2))
    });
    println!("hit: {good} {bad}");
    let runs = |tup: f32| (0..6).filter_map(|s| throw(s, tup, 0.0, 1.0)).map(|x| x.1).sum::<f32>() / 6.0;
    let (cool, wild) = (runs(97.0), runs(52.0));
    println!("on the run {cool} {wild}");
    assert!(cool > wild + 0.12, "on the run {cool} {wild}");
    assert!(good < 4.0 && bad > good + 1.5, "hit, a good one is off by {good}, a bad one by {bad}");
}

/// With the button held somebody turns their head to the ball and has both hands up towards it, palms first; without it
/// they hang.
#[test]
fn hands_go_up_for_the_ball_when_asked() {
    let up = |buttons: u32| {
        let mut app = field(7, PASSING, 1, 0);
        while seat(&app).1.phase != play::LIVE {
            frames(&mut app, 1);
        }
        let me = seat(&app).1.human;
        hold(&mut app, Pad { buttons, ..Default::default() });
        frames(&mut app, 30);
        let ball = seat(&app).1.ball;
        let ball = app.world.get::<Transform>(Entity { index: ball[0], generation: ball[1] }).unwrap().pos;
        let limb = |k: usize| app.world.query_ref::<(&Limb, &Transform)>().find(|(l, _)| l.of == me && l.limb == k as u32).map(|(_, t)| *t).unwrap();
        let chest = limb(body::CHEST).pos;
        let to = (ball - chest).normalize();
        ([0, 1].map(|k| (limb(body::hand(k)).pos - chest).dot(to)), [0, 1].map(|k| limb(body::hand(k)).pos.y - chest.y), (limb(body::HEAD).rot * glam::Vec3::X).dot(to))
    };
    let (asked, not) = (up(BOOM), up(0));
    println!("{asked:?} {not:?}");
    assert!(asked.0.iter().all(|x| *x > 0.25) && asked.1.iter().all(|y| *y > 0.0) && asked.2 > 0.85, "{asked:?}");
    assert!(not.1.iter().all(|y| *y < 0.0), "{not:?}");
}

/// Somebody with the ball who falls with nobody near gets up and runs on; the play goes on all the while.
#[test]
fn who_falls_alone_runs_on() {
    let (mut again, mut took) = (0, Vec::new());
    for seed in 0..6u64 {
        let mut app = field(700 + seed, OPEN_FIELD, 0, 1);
        while seat(&app).1.phase != play::LIVE {
            frames(&mut app, 1);
        }
        let (me, them) = (seat(&app).1.human, foe(&app));
        app.world.get_mut::<Athlete>(Entity { index: them[0], generation: them[1] }).unwrap().pace = 0.01;
        frames(&mut app, 40);
        // His feet go from under him.
        let legs: Vec<Entity> = app.world.query_ref::<(Entity, &russet_core::doll::Limb)>().filter(|(_, l)| l.of == me && l.limb >= 6 && !(9..12).contains(&l.limb)).map(|x| x.0).collect();
        for e in legs {
            app.world.get_mut::<Velocity>(e).unwrap().lin = glam::Vec3::new(-3.0, 2.5, 0.0);
        }
        app.world.get_mut::<Athlete>(Entity { index: me[0], generation: me[1] }).unwrap().footing = 0.0;
        let (mut lay, mut from) = (false, 0.0);
        let mut since = 0;
        for f in 0..60 * 5 {
            frames(&mut app, 1);
            let a = of(&app, me);
            if a.mode == margins::DOWN && !lay {
                since = f;
                (lay, from) = (true, hips(&app, me).0.x);
                assert_eq!(seat(&app).1.phase, play::LIVE, "seed {seed}: over, though nobody touched him");
            }
            if lay && a.mode == margins::UP && a.carries != 0 && hips(&app, me).0.x > from + 3.0 {
                again += 1;
                took.push((f - since) as f32 / 60.0);
                break;
            }
        }
        assert!(lay, "seed {seed}: never fell");
    }
    assert!(again >= 5, "{again} of 6 ran on");
    // (With the ball and the play on he is in a hurry: up and three metres on.)
    took.sort_by(f32::total_cmp);
    println!("{took:.2?} s");
    assert!(took[took.len() / 2] < 2.6, "{took:?}");
}

/// The weight of whoever hangs on slows a runner: half of it for a hand, all of it for two, never by more than nine
/// tenths; and those who tackle badly don't hang on for long.
#[test]
fn hands_that_hold_weigh() {
    use margins::grip::{Grip, Held, ON_PLAYER, drag, on_player, wrench};
    let hand = |by: u32, side| Held { e: Entity { index: 9, generation: 0 }, g: Grip { by: [by, 0], side, kind: ON_PLAYER, on: [0, 0], ..Default::default() }, h: Default::default() };
    let by = |all: &[Held], mass: f32| drag(all, [0, 0], mass, |who| [0.0, 70.0, 130.0][who[0] as usize]);
    let (light, light2, heavy2) = (by(&[hand(1, 0)], 100.0), by(&[hand(1, 0), hand(1, 1)], 100.0), by(&[hand(2, 0), hand(2, 1)], 100.0));
    assert!((light2 - 2.0 * light).abs() < 1e-5 && heavy2 > 1.8 * light2 && light > 0.15, "{light} {light2} {heavy2}");
    assert_eq!(by(&[hand(1, 0), hand(1, 1), hand(2, 0), hand(2, 1)], 80.0), 0.9);
    let one = |t: f32| Athlete { live: [t; margins::traits::COUNT], ..Default::default() };
    let (good, bad, me) = (one(95.0), one(50.0), one(75.0));
    assert!(on_player(&good, 0) > 1.6 * on_player(&bad, 0) && wrench(&me, &bad) > 1.8 * wrench(&me, &good));
}

/// Someone who stands there is thrown a ball that comes by there (up and to the right, from their chest): how they went
/// for it at the last, and whether they have it.
fn thrown_at(seed: u64, up: f32, right: f32, good: f32) -> (u32, bool) {
    use margins::flight::{Ball, HELD, THROWN, throw};
    let mut app = field(800 + seed, PASSING, 0, 0);
    while seat(&app).1.phase != play::SET {
        frames(&mut app, 1);
    }
    let who: Vec<(margins::Id, u32)> = app.world.query_ref::<(Entity, &Athlete)>().map(|(e, a)| ([e.index, e.generation], a.slot)).collect();
    let me = who.iter().find(|x| x.1 == 1).unwrap().0;
    let from = who.iter().find(|x| x.1 == 0).unwrap().0;
    for a in app.world.query::<&mut Athlete>() {
        (a.places, a.pace, a.throws) = (0, if a.slot == 1 { a.pace } else { 0.01 }, -1.0);
    }
    let e = Entity { index: me[0], generation: me[1] };
    set(&mut app, me, &[(margins::traits::HANDS, good)]);
    let grips: Vec<Entity> = app.world.query_ref::<(Entity, &grip::Grip)>().map(|x| x.0).collect();
    grips.into_iter().for_each(|g| {
        app.world.despawn(g);
    });
    app.world.get_mut::<Athlete>(Entity { index: from[0], generation: from[1] }).unwrap().carries = 0;
    let (game, mut p) = seat(&app);
    (p.phase, p.clock, p.human) = (play::LIVE, 0.5, me);
    app.world.insert(game, p);
    let chest = app.world.query_ref::<(&Limb, &Transform)>().find(|(l, _)| l.of == me && l.limb == body::CHEST as u32).map(|x| x.1.pos).unwrap();
    let ball = Entity { index: p.ball[0], generation: p.ball[1] };
    let at = chest + glam::Vec3::new(-12.0, 0.8, 0.0);
    // (It looks to where the ball comes from: its right is towards -z.)
    let v = throw(at, chest + glam::Vec3::new(-0.35, up, -right), 0.8, 1.0 / 120.0);
    let x = app.world.get_mut::<Athlete>(e).unwrap();
    // (As everybody is a little out about it, the less the better their hands.)
    let bell = |k: u64| ((seed * 7 + 3 * k + 1) % 13) as f32 / 6.5 - ((seed * 5 + k) % 7) as f32 / 7.0 - 0.5;
    x.ahead = [-1.0, 0.0];
    x.miss = [0, 1, 2].map(|k| bell(k) * (0.035 + 0.16 * (1.0 - good / 99.0)));
    x.reads_it = [3, 4, 5].map(bell);
    app.world.get_mut::<Transform>(ball).unwrap().pos = at;
    *app.world.get_mut::<Velocity>(ball).unwrap() = Velocity { lin: v, ang: glam::Vec3::ZERO };
    *app.world.get_mut::<Ball>(ball).unwrap() = Ball { state: THROWN, from, clock: 1.0, after: 0.8, ..Default::default() };
    let mut how = 0;
    for _ in 0..75 {
        frames(&mut app, 1);
        let a = of(&app, me);
        if a.catch != 0 && a.carries == 0 {
            how = a.catch;
        }
    }
    let b = *app.world.get::<Ball>(ball).unwrap();
    (how, b.state == HELD && of(&app, me).carries != 0)
}

/// A ball that comes in at the knees or lower is caught too: they bend for it, or go down for it, and good hands get more.
#[test]
fn they_go_down_for_a_low_one() {
    // (Enough of them that it isn't up to the luck of a few.)
    let mut sum = 0;
    for up in [-0.60, -0.80] {
        let all: Vec<bool> = std::thread::scope(|s| (0..4u64).map(|k| s.spawn(move || (0..24).map(|n| thrown_at(4 * n + k, up, 0.0, 92.0).1).collect::<Vec<_>>())).collect::<Vec<_>>().into_iter().flat_map(|t| t.join().unwrap()).collect());
        let n = all.iter().filter(|x| **x).count();
        println!("{up} m off the chest: {n} of 96 caught");
        assert!(n >= 44, "{up}: {n} of 96");
        sum += n;
    }
    assert!(sum >= 100, "{sum} of 192");
}

/// Where a ball comes by decides how it is taken: in front of the face with both hands, low against the body, wide with
/// both and the shoulders round to it, or with one if that is all that gets there. Everybody knows which; good hands hold on to
/// more of them.
#[test]
fn the_way_it_flies_decides_the_catch() {
    use margins::catch::{BODY, ONE_HAND, SIDE, TRIANGLE};
    let mut held = [0; 2];
    for (what, up, right, how) in [("high", 0.42, 0.0, TRIANGLE), ("belt", -0.25, 0.0, BODY), ("right", 0.15, 0.72, ONE_HAND), ("left", 0.15, -0.72, ONE_HAND)] {
        let all: Vec<(u32, bool)> = std::thread::scope(|s| (0..4u64).map(|k| s.spawn(move || (0..4).flat_map(|n| [92.0, 58.0].map(|g| thrown_at(4 * n + k, up, right, g))).collect::<Vec<_>>())).collect::<Vec<_>>().into_iter().flat_map(|t| t.join().unwrap()).collect());
        let of = |good: usize| all.iter().skip(good).step_by(2).copied().collect::<Vec<_>>();
        let share = |v: &[(u32, bool)], f: &dyn Fn(&(u32, bool)) -> bool| v.iter().filter(|x| f(x)).count();
        let (good, bad) = (of(0), of(1));
        let right_one = |x: &(u32, bool)| x.0 == how || how == ONE_HAND && x.0 == SIDE;
        let has = |x: &(u32, bool)| x.1;
        println!("{what}: good hands {} of 16 the right way, {} caught; bad ones {} and {}", share(&good, &right_one), share(&good, &has), share(&bad, &right_one), share(&bad, &has));
        assert!(share(&good, &right_one) >= 13, "{what} {good:?}");
        assert!(share(&good, &has) >= if how == ONE_HAND { 6 } else { 12 }, "{what} {good:?}");
        assert!(share(&bad, &right_one) >= 13, "{what}: bad hands don't know how {bad:?}");
        (held[0], held[1]) = (held[0] + share(&good, &has), held[1] + share(&bad, &has));
    }
    assert!(held[0] > held[1], "{held:?}: hands make no difference");
}

/// Somebody at a full run (`angle` off straight away from the passer, in degrees) is thrown a ball a little in front of
/// them, not quite where it should be: how fast they go when they have it (m/s), if they get it.
/// How fast they are once it is theirs, and how long that takes from the first hand on it (steps of a 60th).
fn thrown_on_the_run(seed: u64, angle: f32, hands: f32) -> Option<(f32, u32)> {
    use margins::flight::{Ball, THROWN, throw};
    let level = |v: glam::Vec3| glam::Vec3::new(v.x, 0.0, v.z);
    let mut app = field(900 + seed, PASSING, 0, 1);
    while seat(&app).1.phase != play::SET {
        frames(&mut app, 1);
    }
    let who: Vec<(margins::Id, u32)> = app.world.query_ref::<(Entity, &Athlete)>().map(|(e, a)| ([e.index, e.generation], a.slot)).collect();
    let (me, from) = (who.iter().find(|x| x.1 == 1).unwrap().0, who.iter().find(|x| x.1 == 0).unwrap().0);
    let grips: Vec<Entity> = app.world.query_ref::<(Entity, &grip::Grip)>().map(|x| x.0).collect();
    grips.into_iter().for_each(|g| {
        app.world.despawn(g);
    });
    // Everybody else is out of the way.
    for (l, t) in app.world.query::<(&Limb, &mut Transform)>() {
        if l.of != me {
            t.pos.x -= 25.0;
        }
    }
    // (From far over on one side: across the whole field there is no line that they would slow down for.)
    let z = hips(&app, me).0.z;
    for (l, t) in app.world.query::<(&Limb, &mut Transform)>() {
        if l.of == me {
            t.pos.z += 19.0 * z.signum() - z;
        }
    }
    let at = hips(&app, me).0;
    let angle = if at.z * angle > 0.0 { -angle } else { angle };
    let way = glam::Vec3::new(angle.to_radians().cos(), 0.0, angle.to_radians().sin());
    for a in app.world.query::<&mut Athlete>() {
        if a.slot == 1 {
            (a.places, a.next, a.path[0]) = (1, 0, [at.x + 60.0 * way.x, at.z + 60.0 * way.z]);
        } else {
            (a.pace, a.places, a.carries, a.throws) = (0.01, 0, 0, -1.0);
        }
    }
    set(&mut app, me, &[(margins::traits::HANDS, hands), (margins::traits::SPEED, 85.0)]);
    let ball = Entity { index: seat(&app).1.ball[0], generation: seat(&app).1.ball[1] };
    // The ball waits high up until they are at full speed.
    let wait = |app: &mut App| {
        let (game, mut p) = seat(app);
        (p.phase, p.clock) = (play::LIVE, 0.6);
        app.world.insert(game, p);
        app.world.get_mut::<Transform>(ball).unwrap().pos = glam::Vec3::new(-30.0, 60.0, 30.0);
        *app.world.get_mut::<Velocity>(ball).unwrap() = Velocity { lin: glam::Vec3::ZERO, ang: glam::Vec3::ZERO };
        *app.world.get_mut::<Ball>(ball).unwrap() = Ball { state: THROWN, from, after: 9.0, ..Default::default() };
        frames(app, 1);
    };
    (0..84).for_each(|_| wait(&mut app));
    let was = hips(&app, me).0;
    (0..12).for_each(|_| wait(&mut app));
    let now = hips(&app, me).0;
    let v = level(now - was) / 0.2;
    let bell = |k: u64| ((seed * 7 + 3 * k + 1) % 13) as f32 / 13.0 + ((seed * 5 + k) % 7) as f32 / 7.0 - 0.9;
    let hand = glam::Vec3::new(at.x - 14.0, 1.9, at.z + 4.0 * bell(5));
    let (mut q, mut t) = (now, 0.9);
    for _ in 0..4 {
        q = level(now) + v * t + way * 0.45 + glam::Vec3::new(0.6 * bell(0), 1.32 + 0.3 * bell(1), 0.6 * bell(2));
        t = 0.25 + level(q - hand).length() / 16.0;
    }
    app.world.get_mut::<Transform>(ball).unwrap().pos = hand;
    *app.world.get_mut::<Velocity>(ball).unwrap() = Velocity { lin: throw(hand, q, t, 1.0 / 120.0), ang: glam::Vec3::ZERO };
    *app.world.get_mut::<Ball>(ball).unwrap() = Ball { state: THROWN, from, to: me, aim: q.to_array(), after: t, ..Default::default() };
    let (mut path, mut window) = (vec![], 0);
    for _ in 0..(t * 60.0) as u32 + 80 {
        path.push(level(hips(&app, me).0));
        frames(&mut app, 1);
        if of(&app, me).carries != 0 {
            let n = path.len();
            return Some(((path[n - 1] - path[n - 13]).length() / 0.2, window));
        }
        window += (window > 0 || app.world.query_ref::<&grip::Grip>().any(|g| g.kind == grip::ON_BALL)) as u32;
    }
    None
}

/// Receivers don't stand and wait for a pass: they have it on the run, over the shoulder as well.
#[test]
fn receivers_run_through_it() {
    for (what, angle) in [("over the shoulder", 0.0), ("away and across", 40.0), ("across", 80.0)] {
        let all: Vec<Option<f32>> = std::thread::scope(|s| (0..4u64).map(|k| s.spawn(move || (0..8).map(|n| thrown_on_the_run(4 * n + k, if n % 2 == 0 { angle } else { -angle }, 85.0).map(|x| x.0)).collect::<Vec<_>>())).collect::<Vec<_>>().into_iter().flat_map(|t| t.join().unwrap()).collect());
        let got: Vec<f32> = all.iter().flatten().copied().collect();
        let mean = got.iter().sum::<f32>() / got.len().max(1) as f32;
        println!("{what}: {} of {} caught, at {mean:.1} m/s", got.len(), all.len());
        assert!(got.len() * 10 >= all.len() * 8 && mean > 5.6, "{what}: {all:?}");
    }
}

/// Those who cover go after whoever has it with a shoulder or through the air.
#[test]
fn covers_dive_and_hit() {
    let all: Vec<(u32, u32)> = std::thread::scope(|s| {
        let runs: Vec<_> = (0..4u64)
            .map(|k| {
                s.spawn(move || {
                    let mut app = field(120 + k, MATCH, 0, 1);
                    let (mut hits, mut was) = (0, std::collections::HashMap::new());
                    while seat(&app).1.count < 14 {
                        frames(&mut app, 1);
                        for (e, a) in app.world.query_ref::<(Entity, &Athlete)>().filter(|x| [Job::Cover as u32, Job::Deep as u32].contains(&x.1.job)) {
                            let now = (a.dove != 0, a.boom >= 0.0);
                            let old = was.insert(e.index, now).unwrap_or_default();
                            hits += (now.0 && !old.0) as u32 + (now.1 && !old.1) as u32;
                        }
                    }
                    (hits, seat(&app).1.count - 1)
                })
            })
            .collect();
        runs.into_iter().map(|r| r.join().unwrap()).collect()
    });
    let (hits, plays) = all.iter().fold((0, 0), |a, x| (a.0 + x.0, a.1 + x.1));
    println!("covers went in {hits} times in {plays} plays");
    assert!(hits * 3 > plays, "covers went in {hits} times in {plays} plays");
}

/// The lamps on a pair of hands are on exactly while the ball is theirs.
#[test]
fn hands_light_up_with_the_ball() {
    let mut app = field(5, MATCH, 0, 1);
    let (mut on, mut off) = (0, 0);
    for _ in 0..60 * 40 {
        frames(&mut app, 1);
        let p = seat(&app).1;
        for (a, s) in app.world.query_ref::<(&Athlete, &russet_core::anim::Animator)>() {
            // (Before anything has gone by they are as they came on.)
            if p.clock < 0.05 {
                continue;
            }
            // (Not yet while it is on its way back from the line.)
            let has = a.carries != 0 && p.snaps == 0.0;
            on += has as u32;
            off += !has as u32;
            assert_eq!(s.clip, 1 + has as u32, "slot {}", a.slot);
        }
    }
    assert!(on > 600 && off > 6000, "{on} on, {off} off");
}

/// Both sides go up for a pass that is fought for, not only those who defend it.
#[test]
fn everybody_goes_up_for_the_ball() {
    use margins::flight::{Ball, THROWN};
    let one = |seed: u64| {
        let mut leaps = [0; 2];
        let mut app = field(seed, MATCH, 0, 1);
        let mut up: Vec<margins::Id> = Vec::new();
        while seat(&app).1.count < 9 {
            frames(&mut app, 1);
            let flies = app.world.query_ref::<&Ball>().next().is_some_and(|b| b.state == THROWN && b.dead == 0);
            let now: Vec<(margins::Id, u32)> = app.world.query_ref::<(Entity, &Athlete)>().filter(|(_, a)| a.mode == margins::LEAP && a.dove == 0).map(|(e, a)| ([e.index, e.generation], a.team)).collect();
            for (i, team) in &now {
                leaps[*team as usize] += (flies && !up.contains(i)) as u32;
            }
            up = now.into_iter().map(|x| x.0).collect();
        }
        leaps
    };
    // (A match has between none and six of them for each side: a few matches, so that luck doesn't decide.)
    let all: Vec<[u32; 2]> = std::thread::scope(|s| (1..=6).map(|k| s.spawn(move || one(k))).collect::<Vec<_>>().into_iter().map(|t| t.join().unwrap()).collect());
    let leaps = [0, 1].map(|k| all.iter().map(|l| l[k]).sum::<u32>());
    println!("{all:?}");
    assert!(leaps[0] >= 3 && leaps[1] >= 3, "the offence went up {} times, the defence {}", leaps[0], leaps[1]);
}

/// How soon a ball in the hands is really theirs is up to these: at once for the best, and never for all of the others.
#[test]
fn good_hands_have_it_at_once() {
    let of = |hands: f32| -> (usize, f32) {
        let mut all: Vec<u32> = std::thread::scope(|s| (0..4u64).map(|k| s.spawn(move || (0..5).filter_map(|n| thrown_on_the_run(4 * n + k, [0.0, 40.0, -40.0][n as usize % 3], hands)).map(|x| x.1).collect::<Vec<_>>())).collect::<Vec<_>>().into_iter().flat_map(|t| t.join().unwrap()).collect());
        all.sort();
        (all.len(), all.get(all.len() / 2).map_or(9.9, |x| *x as f32 / 60.0))
    };
    let [best, good, poor] = [98.0, 80.0, 58.0].map(of);
    println!("98: {best:?}, 80: {good:?}, 58: {poor:?}");
    assert!(best.1 < 0.06 && good.1 > best.1 + 0.05 && poor.1 > good.1 + 0.15, "98: {best:?}, 80: {good:?}, 58: {poor:?}");
    assert!(best.0 > 17 && best.0 >= poor.0, "98: {best:?}, 80: {good:?}, 58: {poor:?}");
}

/// A ball that is in somebody's hands but not quite theirs doesn't stay there once it meets the ground.
#[test]
fn the_ground_takes_what_is_not_theirs_yet() {
    let one = |seed: u64| {
        let mut app = field(610 + seed, MATCH, 0, 1);
        let (mut lay, mut most, mut all) = (0, 0, 0);
        while seat(&app).1.count < 9 {
            frames(&mut app, 1);
            let p = seat(&app).1;
            let hands = app.world.query_ref::<&grip::Grip>().filter(|g| g.kind == grip::ON_BALL).count();
            let has = app.world.query_ref::<&Athlete>().any(|a| a.carries != 0);
            let down = app.world.query_ref::<(&margins::flight::Ball, &Transform)>().next().is_some_and(|(b, t)| b.state != margins::flight::LOOSE && margins::flight::low(t) < 0.004);
            lay = if p.phase == play::LIVE && hands > 0 && !has && down { lay + 1 } else { 0 };
            all += (lay == 1) as u32;
            most = most.max(lay);
        }
        (most, all)
    };
    let all = std::thread::scope(|s| [0, 1, 2].map(|k| s.spawn(move || one(k))).map(|t| t.join().unwrap()));
    println!("{all:?}");
    assert!(all.iter().all(|x| x.0 <= 2), "{all:?}");
}

/// Feet count from when the ball is theirs: two that come down before that and go out make no catch, for hands that take
/// their time; and whoever loses it before then has dropped a pass, not fumbled.
#[test]
fn feet_count_once_it_is_theirs() {
    let one = |seed: u64| {
        let (mut early, mut fumbles, mut drops) = (0, 0, 0);
        let mut app = field(330 + seed, MATCH, 0, 1);
        for a in app.world.query::<&mut Athlete>() {
            a.gap[margins::traits::HANDS] = 0.0;
        }
        let mut was = (seat(&app).1, false);
        let (mut had, mut marks) = ([false; 32], [false; 32]);
        while seat(&app).1.count < 9 {
            frames(&mut app, 1);
            let p = seat(&app).1;
            let mut hands = false;
            for (e, a) in app.world.query_ref::<(Entity, &Athlete)>() {
                let has = app.world.query_ref::<&grip::Grip>().any(|g| g.kind == grip::ON_BALL && g.by == [e.index, e.generation]);
                hands |= has && a.carries == 0;
                // (Who lost it in this very step still has the marks from the start of it, even if he had it for that long
                // only.)
                let before = std::mem::replace(&mut had[a.slot as usize], a.carries != 0);
                let now = a.carries == 0 && !before && a.tread & 7 != 0;
                early += (now && marks[a.slot as usize]) as u32;
                marks[a.slot as usize] = now;
            }
            let flies = app.world.query_ref::<&margins::flight::Ball>().next().is_some_and(|b| b.state == margins::flight::THROWN && b.live == 0);
            if was.1 && !hands && flies && p.count == was.0.count {
                drops += 1;
                fumbles += p.tally[play::FUMBLES] - was.0.tally[play::FUMBLES];
            }
            was = (p, hands && flies);
        }
        (early, fumbles, drops)
    };
    let all = std::thread::scope(|s| [0, 1, 2, 3, 4, 5].map(|k| s.spawn(move || one(k))).map(|t| t.join().unwrap()));
    let (early, fumbles, drops) = all.into_iter().fold((0, 0, 0), |a, b| (a.0 + b.0, a.1 + b.1, a.2 + b.2));
    println!("{drops} popped out");
    assert_eq!((early, fumbles), (0, 0));
    assert!(drops > 0);
}

/// Everybody by their place in the lineup.
fn lined_up(app: &App) -> Vec<Athlete> {
    let mut v: Vec<Athlete> = app.world.query_ref::<&Athlete>().copied().collect();
    v.sort_by_key(|a| a.slot);
    v
}

/// Good route runners keep to themselves where they are about to go.
#[test]
fn routes_are_given_away_by_those_who_run_them_badly() {
    let gives = |much: f32, seed: u64| {
        let mut n = 0;
        let mut app = field(seed, MATCH, 0, 1);
        let mut was: Vec<bool> = Vec::new();
        while seat(&app).1.count < 6 {
            // (For each play they come on anew.)
            for a in app.world.query::<&mut Athlete>() {
                (a.top[traits::ROUTES], a.gap[traits::ROUTES]) = (much, 0.0);
            }
            frames(&mut app, 1);
            let now: Vec<bool> = lined_up(&app).iter().map(|a| a.leaks > 0.0).collect();
            n += now.iter().zip(&was).filter(|x| *x.0 && !x.1).count();
            was = now;
        }
        n
    };
    // (A handful of plays says little about something that rare: 16 matches of them. It is 7 to 9 times a match for the poor
    // ones, give or take: eight matches came to 55 to 72 by the seeds alone, in build 37 as in build 38.)
    let gives = &gives;
    let all = |much: f32| std::thread::scope(|s| (0..4).map(|k| s.spawn(move || (0..4).map(|i| gives(much, 11 + 4 * k + i)).collect::<Vec<_>>())).collect::<Vec<_>>().into_iter().flat_map(|t| t.join().unwrap()).collect::<Vec<usize>>());
    let (poor, good) = (all(55.0), all(96.0));
    println!("poor ones {poor:?} times, good ones {good:?}");
    let (poor, good) = (poor.iter().sum::<usize>(), good.iter().sum::<usize>());
    assert!(poor > 100 && poor > 4 * good, "poor ones {poor} times, good ones {good}");
}

/// What somebody is best at makes the runner they are.
#[test]
fn runners_differ() {
    let mut app = field(1, MATCH, 0, 1);
    frames(&mut app, 2);
    let mut a = lined_up(&app)[0];
    let mut kind = |sees: f32, smart: f32, strong: f32, quick: f32| {
        a.mass = 95.0;
        for (k, v) in [(traits::VISION, sees), (traits::INTELLIGENCE, smart), (traits::STRENGTH, strong), (traits::SPEED, quick), (traits::AGILITY, quick)] {
            a.top[k] = v;
        }
        runner::style(&a)
    };
    assert_eq!([kind(95.0, 92.0, 75.0, 80.0), kind(75.0, 70.0, 97.0, 80.0), kind(75.0, 70.0, 75.0, 96.0)], [runner::PATIENT, runner::DOWNHILL, runner::BOUNCER]);
}

/// Holds the button until the leg has all there is in it, lets go, and looks where the ball goes: how close the foot came
/// to it, how fast that was, and how the play ended.
fn kicked(seed: u64, kick: u32, at: f32) -> (f32, f32, Play) {
    let mut app = field(seed, MATCH, 0, 0);
    from(&mut app, kick, at);
    frames(&mut app, 2);
    let (e, mut p) = seat(&app);
    p.side = 0;
    p.mine = p.club;
    app.world.insert(e, p);
    let (mut near, mut fast) = (9.0f32, 0.0f32);
    for _ in 0..60 * 24 {
        let (e, mut p) = seat(&app);
        if p.phase == play::OVER {
            break;
        }
        // (From there the person goes with whoever is near where it falls: not standing still, they play on.)
        if p.struck != 0 && p.auto == 0 {
            p.auto = 1;
            app.world.insert(e, p);
        }
        let holds = p.struck == 0 && p.loaded == 0 && p.load < 0.95 && (p.phase == play::LIVE || p.clock > 1.2);
        hold(&mut app, Pad { look: [1.0, 0.0], buttons: if holds { SNAP } else { 0 }, ..Default::default() });
        if p.swing > 0.05 && p.struck == 0 {
            let ball = app.world.query_ref::<(&margins::flight::Ball, &Transform)>().next().unwrap().1.pos;
            // (The better one of the two.)
            let (who, own) = app.world.query_ref::<(Entity, &Athlete)>().find(|x| x.1.team == 0 && x.1.slot == 0).map(|x| ([x.0.index, x.0.generation], x.1.left as usize)).unwrap();
            let foot = app.world.query_ref::<(&russet_core::doll::Limb, &Transform, &Velocity)>().find(|x| x.0.of == who && x.0.limb == margins::body::foot(own) as u32).map(|x| (x.1.pos, x.2.lin)).unwrap();
            (near, fast) = (near.min(foot.0.distance(ball)), fast.max(foot.1.length()));
        }
        frames(&mut app, 1);
    }
    (near, fast, seat(&app).1)
}

/// A person's foot really meets the ball, and a kick from near enough that is loaded right mostly goes between the posts.
#[test]
fn a_person_kicks_at_the_posts() {
    let all: Vec<_> = std::thread::scope(|s| (0..4u64).map(|k| s.spawn(move || kicked(20 + k, kicks::GOAL, 82.0))).collect::<Vec<_>>().into_iter().map(|t| t.join().unwrap()).collect());
    let mut good = 0;
    for (near, fast, p) in &all {
        assert_eq!((p.struck, p.phase, p.kick), (1, play::OVER, kicks::GOAL));
        assert!(*near < 0.34 && *fast > 7.0, "the foot is {near} m from it, at {fast} m/s");
        assert!(matches!(p.result, kicks::GOOD | kicks::MISSED) || p.blocked != 0, "{}", p.result);
        good += (p.result == kicks::GOOD) as u32;
    }
    assert!(good >= 2, "{good} of 4 good");
}

/// Kicked off and punted, it comes down far away, and the others have it from there.
#[test]
fn the_others_have_it_after_a_kick() {
    let all: Vec<_> = std::thread::scope(|s| [(30u64, kicks::OFF, 35.0), (31, kicks::OFF, 35.0), (32, kicks::PUNT, 30.0), (33, kicks::PUNT, 30.0)].map(|(k, kind, at)| s.spawn(move || kicked(k, kind, at))).into_iter().map(|t| t.join().unwrap()).collect());
    let mut far = 0;
    for (_, _, p) in &all {
        assert_eq!((p.struck, p.phase), (1, play::OVER));
        // (Unless somebody let it slip, or ran it all the way back.)
        if matches!(p.result, kicks::RETURN | kicks::TOUCHBACK) {
            assert_eq!((p.then_club, p.then_down, p.then_kick), (1 - p.club, 1, 0));
            far += (p.gain > 18.0) as u32;
        }
    }
    assert!(far >= 3, "{far} of 4 went anywhere");
}

/// However little somebody puts into a kick, and even if they put nothing in it at all, the play goes on and comes to an end.
#[test]
fn no_kick_leaves_anybody_waiting() {
    // (How long the button is down, in pictures; none: they don't touch it.)
    let all: Vec<_> = [(kicks::OFF, 35.0), (kicks::ONSIDE, 35.0), (kicks::GOAL, 82.0), (kicks::PUNT, 30.0)].into_iter().flat_map(|(kind, at)| [0u32, 3, 9, 14, 19, 30, 80].map(|n| (kind, at, n))).collect();
    let next = std::sync::atomic::AtomicUsize::new(0);
    std::thread::scope(|s| {
        for _ in 0..4 {
            s.spawn(|| while let Some(&(kind, at, n)) = all.get(next.fetch_add(1, std::sync::atomic::Ordering::Relaxed)) {
                let mut app = field(40 + n as u64, MATCH, 0, 0);
                from(&mut app, kind, at);
                frames(&mut app, 2);
                let (e, mut p) = seat(&app);
                (p.side, p.mine) = (0, p.club);
                app.world.insert(e, p);
                let (mut live, mut held) = (0, 0);
                let p = loop {
                    let p = seat(&app).1;
                    if p.phase == play::OVER { break p }
                    let on = p.phase == play::LIVE;
                    live += on as u32;
                    // (A tap for the ball; and the kick itself half a second later.)
                    let down = if !on { p.clock > 1.2 && live == 0 && p.clock < 1.25 } else { live > 45 && held < n && p.struck == 0 };
                    held += (on && down) as u32;
                    hold(&mut app, Pad { look: [1.0, 0.0], buttons: if down { SNAP } else { 0 }, ..Default::default() });
                    frames(&mut app, 1);
                    assert!(live < 60 * 32, "kick {kind}, {n} pictures: still on after {live}, struck {}, load {}, loaded {}, swing {}, spoilt {}", p.struck, p.load, p.loaded, p.swing, p.spoilt);
                };
                println!("kick {kind} n {n}: {:.1} s, struck {} spoilt {} result {} gain {:.1} m", live as f32 / 60.0, p.struck, p.spoilt, p.result, p.gain);
                assert!(p.kick == kicks::PUNT || p.struck != 0 || p.spoilt != 0, "{kind} {n}");
            });
        }
    });
}

/// Whoever scores shows what they are like: with their own muscles, on their feet, and no longer than there is time for.
#[test]
fn a_touchdown_is_celebrated() {
    use margins::party::{self, COUNT, FLOP, HOPS, HOIST, KNEE, NAMES, ROCK, SKY, SLIDE};
    let bad: Vec<String> = std::thread::scope(|s| {
        let runs: Vec<_> = (0..4).map(|t| s.spawn(move || {
            let mut bad = Vec::new();
            for kind in (1..=COUNT).filter(|k| k % 4 == t) {
                let mut app = field(40 + kind as u64, MATCH, 0, 1);
                from(&mut app, 0, 40.0);
                let dt = app.world.resource::<russet_core::components::Time>().fixed_dt;
                // (Somebody has it, on their feet, and for one of them at a run. Nobody of the others is about to run into them:
                // a hit as they score can still bring them down.)
                let free = |app: &App, e: Entity, team: u32| { let at = hips(app, [e.index, e.generation]).0; app.world.query_ref::<(Entity, &Athlete)>().filter(|(_, m)| m.team != team).all(|(o, _)| hips(app, [o.index, o.generation]).0.distance(at) > 2.0) };
                let who = (0..14400).find_map(|_| {
                    frames(&mut app, 1);
                    let p = seat(&app).1;
                    app.world.query_ref::<(Entity, &Athlete)>().find(|(_, a)| p.phase == play::LIVE && p.clock > 0.5 && a.carries != 0 && a.mode == margins::UP && a.footing > 0.8 && (kind != SLIDE || a.runs[0].hypot(a.runs[1]) > 5.0)).map(|(e, a)| (e, a.team)).filter(|(e, t)| free(&app, *e, *t)).map(|(e, _)| e)
                });
                let Some(who) = who else { bad.push(format!("{}: nobody has it", NAMES[kind as usize])); continue };
                app.world.query::<(Entity, &mut Athlete)>().find(|(e, _)| *e == who).unwrap().1.nature = party::JUST * kind;
                let (e, p) = seat(&app);
                app.world.insert(e, Play { phase: play::OVER, clock: -dt, result: seven::TOUCHDOWN, ..p });
                let me = [who.index, who.generation];
                let (mut fell, mut high, mut low, mut near, mut took, mut kept) = (0, 0.0f32, 9.0f32, 0, 0.0, 0);
                let (mut way, mut last, mut out) = (0.0f32, None, 0.0f32);
                let mut shin = 9.0f32;
                for n in 0..720 {
                    frames(&mut app, 1);
                    let p = seat(&app).1;
                    if p.phase != play::OVER {
                        took = n as f32 / 60.0;
                        break;
                    }
                    let a = of(&app, me);
                    if party::goes_on(&a) && a.partied > 0.4 {
                        fell += (!matches!(a.mode, margins::UP | margins::LEAP)) as u32;
                        let hand = app.world.query_ref::<(&Limb, &Transform)>().filter(|(l, _)| l.of == me && [body::hand(0), body::hand(1)].contains(&(l.limb as usize))).map(|(_, t)| t.pos.y).fold(0.0, f32::max);
                        high = high.max(hand);
                        low = low.min(hips(&app, me).0.y);
                        shin = app.world.query_ref::<(&Limb, &Transform)>().filter(|(l, _)| l.of == me && [body::shin(0), body::shin(1)].contains(&(l.limb as usize))).map(|(_, t)| t.pos.y).fold(shin, f32::min);
                        kept += (a.carries != 0) as u32;
                        let at = hips(&app, me).0 * glam::Vec3::new(1.0, 0.0, 1.0);
                        way += last.map_or(0.0, |b: glam::Vec3| b.distance(at));
                        out = out.max((at.x.abs() - 59.0).max(at.z.abs() - 27.5));
                        last = Some(at);
                    }
                    let at = hips(&app, me).0;
                    near = near.max(app.world.query_ref::<(Entity, &Athlete)>().filter(|(e, m)| *e != who && m.team == a.team && hips(&app, [e.index, e.generation]).0.distance(at) < 2.6).count());
                }
                println!("{:22} shin {shin:.2} fell {fell:3} hand {high:.2} hips {low:.2} mates {near} took {took:.1} s, had it {kept}, went {way:.1} m, out {out:.1}", NAMES[kind as usize]);
                let up = high > if matches!(kind, SKY | HOPS | HOIST) { 1.9 } else { 0.7 };
                // (Nobody is knocked over by those who come to join in; a knee goes down where it is meant to: a shin lies on the ground then.)
                let knee = matches!(kind, KNEE | SLIDE | FLOP);
                let goes = way > if party::roams(kind) { if matches!(kind, FLOP | party::TWIRL) { 2.5 } else { 5.0 } } else { 0.0 } && out <= 0.0;
                if (fell > 0) != (kind == FLOP) || !goes || !up || took == 0.0 || took > 10.0 || knee != (shin < 0.20) || (kept > 60) != matches!(kind, ROCK | HOIST) {
                    bad.push(format!("{}: fell {fell}, hand {high:.2}, hips {low:.2}, shins {shin:.2}, {took:.1} s, had it {kept}, {way:.1} m, out {out:.1}", NAMES[kind as usize]));
                }
            }
            bad
        })).collect();
        runs.into_iter().flat_map(|r| r.join().unwrap()).collect()
    });
    assert!(bad.is_empty(), "{}", bad.join("\n"));
}

/// Where the hands of whoever gets up again after a dive are: never held out ahead of them.
#[test]
fn nobody_gets_up_with_arms_held_out() {
    let (mut all, mut out) = (0, 0);
    let one = |seed: u64| {
        let mut app = field(seed, MATCH, 0, 1);
        let (mut all, mut out) = (0, 0);
        for n in 0..60 * 90 {
            app.frame(app.cfg.frame_ns);
            for (e, a) in app.world.query_ref::<(Entity, &Athlete)>().filter(|x| x.1.mode == margins::RISE && x.1.dove == margins::low::DIVE) {
                let at = |l: usize| app.world.query_ref::<(&Limb, &Transform)>().find(|(x, _)| x.of == [e.index, e.generation] && x.limb == l as u32).map_or(glam::Vec3::ZERO, |x| x.1.pos);
                let chest = at(body::CHEST);
                let ahead = glam::Vec3::new(a.ahead[0], 0.0, a.ahead[1]);
                if n % 6 == 0 && std::env::var_os("SAY").is_some() {
                    println!("seed {seed} frame {n} slot {} rises {:.2} hurries {:.2}: {:?}", a.slot, a.rises, a.hurries, [0, 1].map(|k| { let d = at(body::hand(k)) - chest; format!("{:.2} ahead {:.2} up", d.dot(ahead), at(body::hand(k)).y) }));
                }
                if a.rises > 0.35 && a.rises < 0.95 {
                    all += 1;
                    out += [0, 1].iter().all(|k| { let h = at(body::hand(*k)); (h - chest).dot(ahead) > 0.42 && h.y > 0.45 }) as i32;
                }
            }
        }
        (all, out)
    };
    std::thread::scope(|s| {
        let t: Vec<_> = (1..5).map(|k| s.spawn(move || one(k))).collect();
        for x in t.into_iter().map(|t| t.join().unwrap()) {
            (all, out) = (all + x.0, out + x.1);
        }
    });
    println!("{out} of {all}");
    assert!(all > 60 && out * 25 < all, "{out} of {all} frames with both arms held out");
}

/// A fist at the ball: one on one it gets there every few times, and now and then the ball is out.
#[test]
fn a_punch_goes_for_the_ball() {
    let (mut met, mut out, mut threw) = (0, 0, 0);
    for seed in 0..40 {
        let mut app = field(200 + seed, OPEN_FIELD, 1, 0);
        frames(&mut app, 2);
        let mut was = -1.0;
        for n in 0..900 {
            let p = seat(&app).1;
            let Some(c) = app.world.query_ref::<(Entity, &Athlete)>().find(|x| x.1.carries != 0).map(|x| [x.0.index, x.0.generation]) else { break };
            if p.phase == play::OVER {
                break;
            }
            let (me, him) = (hips(&app, p.human).0, hips(&app, c));
            let d = him.0 + him.1 * 0.15 - me;
            let near = d.length() < 1.7;
            let d = glam::Vec3::new(d.x, 0.0, d.z).normalize_or_zero();
            hold(&mut app, Pad { go: [d.x, d.z], run: 1.0, buttons: if near && n % 8 == 0 { LATERAL } else { 0 }, ..Default::default() });
            frames(&mut app, 1);
            let now = app.world.query_ref::<(Entity, &Athlete)>().find(|x| [x.0.index, x.0.generation] == p.human).map_or(-1.0, |x| x.1.punch);
            threw += (now >= 0.0 && was < 0.0) as u32;
            was = now;
            if seat(&app).1.tally[play::PUNCHES] > p.tally[play::PUNCHES] {
                met += 1;
                frames(&mut app, 12);
                out += !app.world.query_ref::<&Athlete>().any(|a| a.carries != 0) as u32;
                break;
            }
        }
    }
    println!("{threw} fists, {met} met it, {out} out");
    assert!(met >= 6 && met * 3 >= threw && out >= 1, "{threw} {met} {out}");
}

/// A dive goes where the person looks, whichever way they run; a low one goes for whoever has the ball, wherever they look.
#[test]
fn a_dive_is_aimed_and_a_low_one_finds_the_ball() {
    let first = |buttons: u32| {
        let mut app = field(7, OPEN_FIELD, 1, 0);
        frames(&mut app, 2);
        for _ in 0..600 {
            let p = seat(&app).1;
            let c = app.world.query_ref::<(Entity, &Athlete)>().find(|x| x.1.carries != 0).map(|x| [x.0.index, x.0.generation]).unwrap();
            let (me, him) = (hips(&app, p.human).0, hips(&app, c).0);
            let d = him - me;
            let to = glam::Vec3::new(d.x, 0.0, d.z).normalize();
            let aside = [-to.z, to.x];
            let near = d.length() < 3.0;
            // (It runs at him and looks to the side.)
            hold(&mut app, Pad { go: [to.x, to.z], run: 1.0, look: if near { aside } else { [to.x, to.z] }, buttons: if near { buttons } else { 0 }, ..Default::default() });
            frames(&mut app, if near { 3 } else { 1 });
            if near {
                let a = *app.world.query_ref::<(Entity, &Athlete)>().find(|x| [x.0.index, x.0.generation] == p.human).unwrap().1;
                let way = glam::Vec2::from(a.boom_way).normalize_or_zero();
                return (way.dot(glam::Vec2::from(aside)), way.dot(glam::Vec2::new(to.x, to.z)), a.dove, a.boom);
            }
        }
        unreachable!()
    };
    let (dive, low) = (first(DIVE), first(LOW | ARM));
    println!("{dive:?} {low:?}");
    assert!(dive.0 > 0.97 && dive.2 != 0, "{dive:?}");
    assert!(low.1 > 0.85 && low.3 >= 0.0, "{low:?}");
}

/// Somebody who runs with the ball next to a sideline, with a tackler on the inside: along it, and seldom over it.
#[test]
fn a_runner_knows_where_the_sideline_is() {
    use rayon::prelude::*;
    let all: Vec<(bool, f32, f32)> = (1..=48u64).into_par_iter().map(|seed| {
        let mut app = field(seed, OPEN_FIELD, 0, 1);
        while seat(&app).1.phase != play::LIVE || seat(&app).1.clock < 0.5 { frames(&mut app, 1); }
        let me = app.world.query_ref::<(Entity, &Athlete)>().find(|x| x.1.carries != 0).map(|x| [x.0.index, x.0.generation]).unwrap();
        let side = if seed % 2 == 0 { 1.0 } else { -1.0 };
        let by = side * (play::WIDE - 1.2 - 0.05 * seed as f32) - hips(&app, me).0.z;
        let fast = (seed % 4) as f32 * 1.5;
        for (_, t, v) in app.world.query::<(&Limb, &mut Transform, &mut Velocity)>().filter(|x| x.0.of == me || seed % 3 == 0) {
            (t.pos.z, v.lin.z) = (t.pos.z + by, v.lin.z + side * fast);
        }
        for a in app.world.query::<&mut Athlete>() {
            a.spot.iter_mut().for_each(|s| s[1] += by);
            (a.top[margins::traits::AWARENESS], a.gap[margins::traits::AWARENESS]) = (55.0 + (seed % 3) as f32 * 15.0, 0.0);
        }
        let from = hips(&app, me).0.x;
        let mut most = -9.0f32;
        for _ in 0..240 {
            frames(&mut app, 1);
            if seat(&app).1.phase != play::LIVE {
                break;
            }
            most = most.max(hips(&app, me).0.z * side - play::WIDE);
        }
        (most > 0.0, hips(&app, me).0.x - from, most)
    }).collect();
    let (out, far) = (all.iter().filter(|a| a.0).count(), all.iter().map(|a| a.1).sum::<f32>() / 48.0);
    println!("{out} of 48 went out, {far:.1} m on average");
    assert!(out <= 9 && far > 8.0, "{out} of 48 went out, {far:.1} m on average");
}

/// How near each other the two legs are, from hip to ankle (m), and how far apart the feet, seen along the way it looks (below
/// nothing: the left one is on the right).
fn legs(app: &App, e: Entity, a: &Athlete) -> (f32, f32) {
    let at = |l: usize| app.world.query_ref::<(&Limb, &Transform)>().find(|(x, _)| x.of == [e.index, e.generation] && x.limb == l as u32).map_or((glam::Vec3::ZERO, glam::Vec3::Y), |x| (x.1.pos, x.1.rot * glam::Vec3::Y));
    let bones = [0, 1].map(|k| [body::thigh(k), body::shin(k)].map(|l| { let (p, y) = at(l); [-0.18f32, -0.09, 0.0, 0.09, 0.18].map(|d| p + y * d) }));
    let mut near = f32::MAX;
    for (i, x) in bones[0].iter().flatten().enumerate() {
        for (j, y) in bones[1].iter().flatten().enumerate() {
            // (The tops of the thighs are always side by side.)
            if i >= 3 && i < 5 && j >= 3 && j < 5 { continue }
            near = near.min(x.distance(*y));
        }
    }
    // (Lying down, seen from its hips.)
    let side = if a.mode == margins::RISE { glam::Vec3::new(-a.ahead[1], 0.0, a.ahead[0]) } else { app.world.query_ref::<(&Limb, &Transform)>().find(|(x, _)| x.of == [e.index, e.generation] && x.limb == body::PELVIS as u32).unwrap().1.rot * glam::Vec3::Z };
    (near, (at(body::foot(1)).0 - at(body::foot(0)).0).dot(side) * body::sign(1))
}

/// Whoever gets up keeps one leg beside the other.
#[test]
fn legs_keep_apart_getting_up() {
    let one = |seed: u64| {
        let mut app = field(seed, MATCH, 0, 1);
        // By route and stage: pictures, those with legs through each other, those with feet on the wrong side.
        let mut n = [[[0u32; 3]; 6]; 4];
        for f in 0..60 * 100 {
            app.frame(app.cfg.frame_ns);
            if f % 4 != 0 { continue }
            for (e, a) in app.world.query_ref::<(Entity, &Athlete)>().filter(|x| matches!(x.1.mode, margins::RISE | margins::DOWN | margins::FALL)) {
                let (near, apart) = legs(&app, e, a);
                if std::env::var_os("SAY").is_some() && a.mode == margins::RISE && a.clock < 0.08 {
                    println!("seed {seed} frame {f} slot {} route {} over {} {near:.2} {apart:.2}", a.slot, a.route, seat(&app).1.phase);
                }
                let n = &mut n[if a.mode == margins::RISE { a.route.min(1) as usize } else { 2 + (a.mode == margins::FALL) as usize }][((a.rises * 5.0) as usize).min(5)];
                (n[0], n[1], n[2]) = (n[0] + 1, n[1] + (near < 0.11) as u32, n[2] + (apart < 0.0) as u32);
            }
        }
        n
    };
    let mut all = [[[0u32; 3]; 6]; 4];
    std::thread::scope(|s| {
        let t: Vec<_> = (1..5).map(|k| s.spawn(move || one(k))).collect();
        for x in t.into_iter().map(|t| t.join().unwrap()) {
            (0..72).for_each(|k| all[k / 18][k / 3 % 6][k % 3] += x[k / 18][k / 3 % 6][k % 3]);
        }
    });
    for (r, n) in all.iter().enumerate() {
        println!("{}: {}", ["knees", "sits", "lies", "falls"][r], n.map(|x| format!("{}/{}/{}", x[1], x[2], x[0])).join("  "));
    }
    let sum = |k: usize| all[..2].iter().flatten().map(|x| x[k]).sum::<u32>();
    assert!(sum(0) > 2000 && sum(1) * 16 < sum(0) && sum(2) * 20 < sum(0), "of {} pictures {} with legs through each other, {} with crossed feet", sum(0), sum(1), sum(2));
}
