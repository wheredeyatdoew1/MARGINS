//! What knocks do to a robot, and what it still can with what is left of it.

use margins::play::{self, LANE, MATCH, Play};
use margins::wear::{self, Shop, ZONES};
use margins::{Athlete, DOWN, Pad, UP, stage};
use russet_core::App;
use russet_core::components::Transform;
use russet_core::scene::Scene;
use russet_ecs::Entity;
use std::path::Path;

/// Two clubs with their benches.
fn field(seed: u64, drill: u32, eleven: bool) -> App {
    margins::plug_in();
    let scenes = Path::new(env!("CARGO_MANIFEST_DIR")).join("scenes");
    let mut s = Scene::load_text(&scenes.join("field.ron").to_string_lossy(), &stage::field(&scenes, stage::FIRST).unwrap()).unwrap();
    s.seed = seed;
    let mut app = App::from_scene(s).unwrap();
    let (e, mut p) = seat(&app);
    (p.drill, p.auto, p.opens, p.eleven) = (drill, 1, 0, eleven as u32);
    app.world.insert(e, p);
    app
}

fn seat(app: &App) -> (Entity, Play) {
    app.world.query_ref::<(Entity, &Play)>().next().map(|(e, p)| (e, *p)).unwrap()
}

fn frames(app: &mut App, n: u32) {
    (0..n).for_each(|_| app.frame(app.cfg.frame_ns));
}

fn shop(app: &App) -> Shop {
    *app.world.query_ref::<&Shop>().next().unwrap()
}

/// How far somebody alone gets in five seconds with these parts broken (m), and how often they fall.
fn runs(robot: u32, worn: [f32; ZONES]) -> (f32, u32) {
    runs_as(3 + robot as u64, robot, worn)
}
fn runs_as(seed: u64, robot: u32, worn: [f32; ZONES]) -> (f32, u32) {
    let mut app = field(seed, LANE, false);
    let (e, p) = seat(&app);
    app.world.insert(e, Play { auto: 0, robots: [robot, 0], ..p });
    frames(&mut app, 60);
    wear::make(&mut app.world, worn);
    let (mut from, mut falls, mut was) = (0.0, 0, UP);
    for n in 0..360 {
        app.world.insert(e, Pad { go: [1.0, 0.0], run: 1.0, ..Default::default() });
        frames(&mut app, 1);
        let (a, t) = app.world.query_ref::<(&Athlete, &Transform)>().next().map(|x| (*x.0, *x.1)).unwrap();
        falls += (a.mode != UP && was == UP) as u32;
        was = a.mode;
        if n == 60 {
            from = t.pos.x;
        }
        if n == 359 {
            return (t.pos.x - from, falls);
        }
    }
    unreachable!()
}

#[test]
fn one_leg_hops() {
    let (mut sound, mut left, mut right, mut falls) = (0.0, 0.0, 0.0, 0);
    for robot in 1..=7 {
        sound += runs(robot, [0.0; ZONES]).0;
        let (r, l) = (runs(robot, [0.0, 0.0, 0.0, 0.0, 1.0, 0.0]), runs(robot, [0.0, 0.0, 0.0, 0.0, 0.0, 1.0]));
        (right, left, falls) = (right + r.0, left + l.0, falls + r.1 + l.1);
    }
    println!("sound {:.1} m, on the left leg {:.1}, on the right {:.1}; {falls} falls in 14 runs", sound / 7.0, right / 7.0, left / 7.0);
    assert!(sound / 7.0 > 32.0 && falls <= 6, "{sound} {falls}");
    for hop in [left, right] {
        assert!(hop / 7.0 > 9.0 && hop < 0.60 * sound, "{hop} of {sound}");
    }
}

#[test]
fn arms_and_a_body_gone_still_run() {
    for robot in 1..=7 {
        let (far, falls) = runs(robot, [0.0, 0.0, 1.0, 1.0, 0.0, 0.0]);
        assert!(far > 28.0 && falls == 0, "robot {robot} without arms: {far} m, {falls} falls");
        // (Somebody may go down once: what counts is how it goes most of the time.)
        let all: Vec<(f32, u32)> = (0..4).map(|k| runs_as(3 + robot as u64 + 100 * k, robot, [0.0, 1.0, 0.0, 0.0, 0.0, 0.0])).collect();
        let (far, falls) = (all.iter().map(|r| r.0).sum::<f32>() / 4.0, all.iter().map(|r| r.1).sum::<u32>());
        println!("robot {robot} without a back: {all:?}");
        assert!(far > 20.0 && falls <= 2, "robot {robot} without a back: {far} m, {falls} falls in 4 runs");
    }
}

/// Whoever's head goes is thrown about, goes down, lets go of everything, and somebody else has the place from the next
/// play on; and the others are as worn then as they were.
#[test]
fn a_head_is_the_end_of_the_match() {
    let mut app = field(5, MATCH, false);
    while seat(&app).1.phase != play::LIVE || seat(&app).1.clock < 0.4 {
        frames(&mut app, 1);
    }
    let p = seat(&app).1;
    let (e, a) = app.world.query_ref::<(Entity, &Athlete)>().find(|x| x.1.team == 0 && x.1.slot == 5).map(|x| (x.0, *x.1)).unwrap();
    // (Everybody of that club has a bad left arm, and one of them no head.)
    let (club, k) = (wear::club(&p, &a), a.which as usize);
    let mut bad = Vec::new();
    for a in app.world.query::<&mut Athlete>().filter(|a| a.team == 0) {
        a.worn[3] = 0.6;
        bad.push(a.which);
    }
    let one = app.world.get_mut::<Athlete>(e).unwrap();
    one.worn[0] = 1.0;
    wear::seizes(one);
    let mut down = None;
    for n in 0..240 {
        frames(&mut app, 1);
        let Some(a) = app.world.get::<Athlete>(e).copied() else { break };
        assert!(a.fits >= 0.0 && a.carries == 0);
        if a.mode == DOWN {
            down.get_or_insert(n);
        } else {
            assert!(down.is_none(), "it doesn't get up again");
        }
    }
    assert!(down.is_some_and(|n| n > 40), "{down:?}");
    let count = seat(&app).1.count;
    while seat(&app).1.count == count {
        frames(&mut app, 1);
    }
    let s = shop(&app);
    assert_eq!(s.worn[club][k][0], 1.0);
    assert!(!s.plays(club, k, wear::Size::of(false, wear::MOST)), "{:?}", s.fills[club]);
    assert_ne!(s.news[club], [0; 2]);
    let p = seat(&app).1;
    // (Nothing mends much in one play; and one of them may have had another knock on it in there.)
    let arms: Vec<f32> = bad.iter().map(|k| s.worn[club][*k as usize][3]).collect();
    assert!(arms.iter().all(|x| *x > 0.5) && arms.iter().filter(|x| **x > 0.7).count() <= 1, "{arms:?}");
    for a in app.world.query_ref::<&Athlete>().filter(|a| wear::club(&p, a) == club) {
        assert_eq!(a.worn, s.worn[club][a.which as usize]);
    }
}

/// A hand whose arm has gone holds nothing: whoever runs with the ball in it loses it.
#[test]
fn a_dead_arm_drops_the_ball() {
    let mut lost = 0;
    for seed in 0..6 {
        let mut app = field(20 + seed, play::OPEN_FIELD, false);
        frames(&mut app, 100);
        let Some((e, a)) = app.world.query_ref::<(Entity, &Athlete)>().find(|x| x.1.carries != 0).map(|x| (x.0, *x.1)) else { continue };
        if seat(&app).1.phase != play::LIVE {
            continue;
        }
        app.world.get_mut::<Athlete>(e).unwrap().worn[wear::an_arm(a.side as usize)] = 1.0;
        frames(&mut app, 12);
        let a = *app.world.get::<Athlete>(e).unwrap();
        assert!(a.carries == 0 || a.side == 1, "seed {seed}: it still holds it there");
        lost += 1;
    }
    assert!(lost >= 4, "{lost}");
}

/// What an arm has in it is rolled for a half and goes with every throw; legs get some of it back between two plays;
/// and whom somebody puts in plays.
#[test]
fn plays_cost_and_breaks_give_back() {
    // (A match in which nobody knocks the ball forward out of his hand: that counts as a throw, too, but costs no arm.)
    let mut app = field(10, MATCH, false);
    frames(&mut app, 2);
    let first = shop(&app);
    let (e, p) = seat(&app);
    // Somebody from the bench for one of the person's receivers.
    let mut s = first;
    assert!(s.swap(p.mine as usize, 5, 28) && s.swap(p.mine as usize, 5, 28));
    app.world.insert(e, s);
    let (mut lowest, mut throws) = (1.0f32, 0);
    let mut plays = p.count;
    while seat(&app).1.count < 7 {
        frames(&mut app, 1);
        let p = seat(&app).1;
        // (Kept sound: here the computer looks after both clubs, and would take out whoever isn't.)
        for a in app.world.query::<&mut Athlete>().filter(|a| wear::club(&p, a) == p.mine as usize && a.which == 28) {
            (a.wind, a.worn) = (1.0, [0.0; wear::ZONES]);
        }
        for a in app.world.query_ref::<&Athlete>() {
            lowest = lowest.min(a.wind);
        }
        if p.count != plays {
            plays = p.count;
            let men: Vec<Athlete> = app.world.query_ref::<&Athlete>().copied().collect();
            // (He plays whenever they have the ball, unless it is kicked.)
            assert!(p.kick != 0 || men.iter().filter(|a| wear::club(&p, a) == p.mine as usize && a.which == 28).count() == (p.club == p.mine) as usize, "play {plays}");
            assert!(men.iter().all(|a| a.wind > 0.35), "{:?}", men.iter().map(|a| a.wind).collect::<Vec<_>>());
            throws = p.tally[play::THROWS];
        }
    }
    let s = shop(&app);
    let (thrown, spent): (u32, f32) = (s.throws.iter().flatten().sum(), s.arm.iter().flatten().map(|a| 1.0 - a).sum());
    assert!(lowest < 0.75 && thrown == throws && spent > 0.010 * thrown as f32 && spent < 0.08 * thrown as f32, "{lowest} {thrown} {throws} {spent}");
    assert_eq!(s.roll, first.roll, "the same half");
    // The second half: another roll, and everybody rested.
    let (e, p) = seat(&app);
    app.world.insert(e, Play { left: 0.0, quarter: 2, phase: play::OVER, clock: 90.0, runs: 1, ..p });
    while seat(&app).1.quarter != 3 || seat(&app).1.phase != play::SET {
        frames(&mut app, 1);
    }
    let s = shop(&app);
    assert!(s.roll != first.roll && s.arm.iter().flatten().all(|a| *a == 1.0) && s.throws.iter().flatten().all(|t| *t == 0));
    assert!(s.wind.iter().flatten().all(|w| *w == 1.0));
}

/// An arm that only hangs is pulled along by its shoulder, and nothing else turns it.
#[test]
fn what_is_broken_hangs_and_does_not_spin() {
    use margins::body;
    use russet_core::components::Velocity;
    use russet_core::doll::Limb;
    let one = |z: usize| {
        let mut app = field(50, MATCH, false);
        let (mut n, mut fast, mut sum) = (0u32, 0u32, 0.0f32);
        let mut done = 99;
        while seat(&app).1.count < 3 {
            frames(&mut app, 1);
            let p = seat(&app).1;
            if p.phase == play::SET && done != p.count {
                let mut worn = [0.0; ZONES];
                worn[z] = 1.0;
                wear::make(&mut app.world, worn);
                done = p.count;
            }
            if p.phase != play::LIVE {
                continue;
            }
            let up: Vec<Entity> = app.world.query_ref::<(Entity, &Athlete)>().filter(|x| x.1.mode == UP).map(|x| x.0).collect();
            for e in up {
                let turns = |k: usize| app.world.query_ref::<(&Limb, &Velocity)>().find(|x| x.0.of == [e.index, e.generation] && x.0.limb as usize == k).unwrap().1.ang;
                let v = (turns(body::arm(z - 2)) - turns(body::CHEST)).length();
                (n, fast, sum) = (n + 1, fast + (v > 20.0) as u32, sum + v);
            }
        }
        (sum / n as f32, 100.0 * fast as f32 / n as f32)
    };
    let all = std::thread::scope(|s| [2, 3].map(|z| s.spawn(move || one(z))).map(|t| t.join().unwrap()));
    println!("{all:?}");
    assert!(all.iter().all(|(mean, fast)| *mean < 8.0 && *fast < 4.0), "{all:?}");
}
