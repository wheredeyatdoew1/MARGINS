//! Eleven against eleven: everybody has a place, the ball goes from one pair of hands into another, and what the person
//! with it presses is what happens. And what only comes up in whole matches: covers under a ball that comes down short.

use margins::flight::{Ball, LOOSE, THROWN};
use margins::play::{self, HANDED, MATCH, Play, THROWS};
use margins::{A, AIMS, Athlete, B, Id, JUKE_RIGHT, JUMP, LATERAL, LB, NOBODY, Pad, SNAP, UP, ahead, body, eleven, pace, seven, stage};
use russet_core::App;
use russet_core::components::{Transform, Velocity};
use russet_core::doll::Limb;
use russet_core::scene::Scene;
use russet_ecs::Entity;
use std::path::Path;

/// A match of eleven a side; `call`: the play the offence comes out in.
fn field(seed: u64, auto: u32) -> App {
    margins::plug_in();
    let scenes = Path::new(env!("CARGO_MANIFEST_DIR")).join("scenes");
    let mut s = Scene::load_text(&scenes.join("field.ron").to_string_lossy(), &stage::field(&scenes, stage::FIRST).unwrap()).unwrap();
    s.seed = seed;
    let mut app = App::from_scene(s).unwrap();
    let (e, mut p) = seat(&app);
    (p.drill, p.auto, p.eleven) = (MATCH, auto, 1);
    app.world.insert(e, p);
    app
}

fn seat(app: &App) -> (Entity, Play) {
    app.world.query_ref::<(Entity, &Play)>().next().map(|(e, p)| (e, *p)).unwrap()
}

fn frames(app: &mut App, n: u32) {
    (0..n).for_each(|_| app.frame(app.cfg.frame_ns));
}

/// These buttons for so many frames, then none.
fn press(app: &mut App, buttons: u32, n: u32) {
    let e = seat(app).0;
    app.world.insert(e, Pad { buttons, ..Default::default() });
    frames(app, n);
    app.world.insert(e, Pad::default());
    frames(app, 1);
}

fn hips(app: &App) -> Vec<(Id, glam::Vec3)> {
    app.world.query_ref::<(&Limb, &Transform)>().filter(|x| x.0.limb == body::PELVIS as u32).map(|x| (x.0.of, x.1.pos)).collect()
}

fn men(app: &App) -> Vec<(Id, Athlete)> {
    app.world.query_ref::<(Entity, &Athlete)>().map(|(e, a)| ([e.index, e.generation], *a)).collect()
}

/// Up to the line in that play, everybody in place, and the ball snapped: the person's club on its own 25.
fn snapped(name: &str) -> App {
    snapped_from(0, name)
}
fn snapped_from(book: u32, name: &str) -> App {
    let mut app = field(1, 0);
    frames(&mut app, 1);
    let (e, mut p) = seat(&app);
    let yard = margins::seven::YARD;
    p.books = [book; 2];
    (p.mine, p.then_kick, p.then_down, p.then_spot, p.then_first, p.wants, p.phase) = (p.then_club, 0, 1, -25.0 * yard, -15.0 * yard, 1, play::FRESH);
    app.world.insert(e, p);
    frames(&mut app, 30);
    assert_eq!(seat(&app).1.side, 0);
    for _ in 0..margins::books::many(&seat(&app).1) {
        if eleven::called(&seat(&app).1).name == name {
            break;
        }
        press(&mut app, JUKE_RIGHT, 2);
    }
    assert_eq!(eleven::called(&seat(&app).1).name, name);
    let mut n = 0;
    // (Once is enough: he gets it as soon as everybody is where they belong.)
    frames(&mut app, 30);
    press(&mut app, SNAP, 2);
    while seat(&app).1.phase == play::SET {
        frames(&mut app, 1);
        n += 1;
        assert!(n < 600, "they never get there: {:?}", { let h = hips(&app); men(&app).iter().map(|(w, a)| { let q = h.iter().find(|x| x.0 == *w).unwrap().1; (a.slot, a.mode, ((q.x - a.post[0]) * 10.0) as i32, ((q.z - a.post[1]) * 10.0) as i32) }).filter(|x| x.2.abs().max(x.3.abs()) > 3).collect::<Vec<_>>() });
    }
    app
}

/// In a play that is picked while they stand there the ball goes to whoever it says, the person is them from the start, and
/// they toss it back to the passer, who throws it, or keep it.
#[test]
fn whoever_the_play_says_gets_the_snap() {
    for keeps in [false, true] {
        let mut app = snapped_from(margins::books::find("MAD SCIENCE").unwrap(), "REVERSE RPO");
        let you = |app: &App| { let p = seat(app).1; men(app).iter().find(|m| m.0 == p.human).unwrap().1 };
        let has = |app: &App| men(app).iter().find(|m| m.1.carries != 0).map(|m| (m.1.team, m.1.slot));
        let p = seat(&app).1;
        assert_eq!((p.snapper, p.taker, you(&app).slot), (eleven::CENTER, seven::RUNNER, seven::RUNNER));
        frames(&mut app, 24);
        assert_eq!((has(&app), you(&app).slot), (Some((0, seven::RUNNER)), seven::RUNNER));
        if keeps {
            frames(&mut app, 40);
            assert_eq!((has(&app), you(&app).slot), (Some((0, seven::RUNNER)), seven::RUNNER));
            continue;
        }
        press(&mut app, LATERAL, 2);
        frames(&mut app, 60);
        assert_eq!((has(&app), you(&app).slot), (Some((0, 0)), 0));
        press(&mut app, A, 4);
        frames(&mut app, 60);
        assert_eq!(seat(&app).1.tally[THROWS], 1);
    }
}

#[test]
fn eleven_against_eleven_line_up() {
    let mut app = field(1, 0);
    frames(&mut app, 30);
    for _ in 0..4 {
        let p = seat(&app).1;
        let all = men(&app);
        assert_eq!([0, 1].map(|t| all.iter().filter(|a| a.1.team == t).count()), [11, 11]);
        let mut slots: Vec<u32> = all.iter().map(|a| a.1.slot).collect();
        slots.sort();
        assert_eq!(slots, (0..22).collect::<Vec<_>>());
        // Another play from another formation: they walk over to it.
        while eleven::called(&seat(&app).1).from == eleven::called(&p).from {
            press(&mut app, JUKE_RIGHT, 2);
        }
        frames(&mut app, 300);
        let p = seat(&app).1;
        assert_eq!(p.phase, play::SET);
        let at = hips(&app);
        let mut late = Vec::new();
        for (who, a) in men(&app) {
            let q = at.iter().find(|h| h.0 == who).unwrap().1;
            if a.mode != UP || glam::Vec2::new(q.x - a.post[0], q.z - a.post[1]).length() > 0.6 {
                late.push(a.slot);
            } else {
                assert!(if a.team == 0 { q.x < p.line } else { q.x > p.line });
            }
        }
        // (Now and then two of them trip over each other on the way.)
        assert!(late.len() < 3, "{late:?} aren't in their places in {}", eleven::called(&p).name);
    }
}

/// On a run the passer hands it over by himself and the person goes with the ball; LB (or Space) keeps it; and where it
/// may be thrown, a receiver's button throws it.
#[test]
fn what_happens_to_the_ball_is_up_to_the_person() {
    let slot = |app: &App, who: Id| men(app).iter().find(|m| m.0 == who).map(|m| m.1.slot);
    let has = |app: &App| men(app).iter().find(|m| m.1.carries != 0).map(|m| m.1.slot);
    let mut handed = 0;
    let runs = ["INSIDE ZONE", "OUTSIDE ZONE", "POWER", "COUNTER"];
    for name in runs {
        let mut app = snapped(name);
        for _ in 0..130 {
            frames(&mut app, 1);
            let p = seat(&app).1;
            if p.phase == play::LIVE && p.given != 0 {
                assert_eq!(slot(&app, p.human), Some(4), "the person goes on as the runner from the moment it is handed over");
            }
            if p.phase == play::LIVE && has(&app) == Some(4) {
                handed += 1;
                assert_eq!(p.tally[HANDED], 1);
                frames(&mut app, 1);
                assert_eq!(slot(&app, seat(&app).1.human), Some(4), "the person goes with it");
                break;
            }
        }
    }
    assert!(handed >= 3, "{handed} of {}", runs.len());
    for keep in [LB, JUMP] {
        let mut app = snapped("ZONE READ");
        frames(&mut app, 22);
        press(&mut app, keep, 3);
        frames(&mut app, 40);
        assert_eq!((has(&app), seat(&app).1.tally[HANDED]), (Some(0), 0));
        assert_eq!(slot(&app, seat(&app).1.human), Some(0));
    }
    for button in [A, B] {
        let mut app = snapped("RPO SLANT");
        frames(&mut app, 25);
        press(&mut app, button, 5);
        frames(&mut app, 60);
        assert_eq!((seat(&app).1.tally[THROWS], seat(&app).1.tally[HANDED]), (1, 0));
    }
}

/// Every play ends, handoffs come off, and somebody gets somewhere on the ground.
#[test]
fn a_match_of_eleven_plays_on() {
    let all: Vec<([u32; play::COUNTS], u32, Vec<f32>)> = std::thread::scope(|s| {
        let runs: Vec<_> = (0..4u64)
            .map(|k| {
                s.spawn(move || {
                    let mut app = field(40 + k, 1);
                    let (mut n, mut last, mut gains) = (0u32, 0, Vec::new());
                    while n < 9 {
                        frames(&mut app, 1);
                        let (e, mut p) = seat(&app);
                        if p.phase == play::LIVE {
                            assert!(p.clock < 40.0, "it never ends");
                        }
                        if p.phase == play::OVER && last == play::LIVE {
                            // (Kicks are plays of their own.)
                            n += (p.kick == 0) as u32;
                            if p.given != 0 {
                                gains.push(p.gain);
                            }
                        } else if p.phase == play::OVER && p.clock < 50.0 {
                            // (Not all of what comes after.)
                            p.clock = 90.0;
                            app.world.insert(e, p);
                        }
                        last = p.phase;
                    }
                    (seat(&app).1.tally, n, gains)
                })
            })
            .collect();
        runs.into_iter().map(|t| t.join().unwrap()).collect()
    });
    let handed: u32 = all.iter().map(|x| x.0[HANDED]).sum();
    let gains: Vec<f32> = all.iter().flat_map(|x| x.2.clone()).collect();
    println!("{handed} handed over, {gains:?}");
    assert!(handed >= 5 && gains.iter().any(|g| *g > 2.0), "{handed} {gains:?}");
}

/// A pass comes down four metres short of where it was meant to: whoever covers goes to where it really comes down.
#[test]
fn covers_go_where_the_ball_goes() {
    use margins::flight::throw;
    let flat = |v: glam::Vec3| v.with_y(0.0);
    let all: Vec<f32> = std::thread::scope(|s| {
        let runs: Vec<_> = (0..9u64)
            .map(|k| {
                s.spawn(move || {
                    margins::plug_in();
                    let mut s = Scene::load_text(concat!(env!("CARGO_MANIFEST_DIR"), "/scenes/field.ron"), include_str!("../scenes/field.ron")).unwrap();
                    s.seed = 60 + k;
                    let mut app = App::from_scene(s).unwrap();
                    let (e, mut p) = seat(&app);
                    (p.drill, p.auto) = (MATCH, 1);
                    app.world.insert(e, p);
                    let (mut out, mut now) = (Vec::new(), None::<f32>);
                    while seat(&app).1.count < 16 {
                        frames(&mut app, 1);
                        let (e, mut p) = seat(&app);
                        if p.phase == play::OVER && p.clock > 0.1 && p.clock < 50.0 {
                            p.clock = 90.0;
                            app.world.insert(e, p);
                        }
                        // (Nobody gets tired or worn here: it is about what they see and do.)
                        app.world.query::<&mut Athlete>().for_each(|a| (a.wind, a.worn) = (1.0, [0.0; 6]));
                        let (ball, b, at, v) = app.world.query_ref::<(Entity, &Ball, &Transform, &Velocity)>().next().map(|x| (x.0, *x.1, x.2.pos, x.3.lin)).unwrap();
                        let aim = glam::Vec3::from_array(b.aim);
                        let long = flat(aim - at).length();
                        if p.phase == play::LIVE && b.state == THROWN && b.dead == 0 && now.is_none() && b.clock < 0.03 && b.to != NOBODY && long > 12.0 {
                            let q = aim - flat(aim - at).normalize() * 4.0;
                            app.world.get_mut::<Velocity>(ball).unwrap().lin = throw(at, q, b.after * (1.0 - 2.4 / long), 1.0 / 120.0);
                            now = Some(99.0);
                        }
                        if let Some(d) = &mut now {
                            if b.state == THROWN && b.touched == 0 && at.y < 2.0 && v.y < 0.0 {
                                let h = hips(&app);
                                let near = men(&app).iter().filter(|m| m.1.team == 1 && m.1.mode == UP).map(|m| flat(h.iter().find(|x| x.0 == m.0).unwrap().1 - at).length()).fold(99.0f32, f32::min);
                                *d = d.min(near);
                            }
                            if b.touched != 0 || p.phase != play::LIVE || b.state != THROWN {
                                out.extend(now.take().filter(|d| *d < 90.0));
                            }
                        }
                    }
                    out
                })
            })
            .collect();
        runs.into_iter().flat_map(|t| t.join().unwrap()).collect()
    });
    let mut d = all;
    d.sort_by(f32::total_cmp);
    println!("{} throws, the nearest cover {d:.1?} m away", d.len());
    // (Before they did, one in twelve was within a metre, and half of them more than three away. Now it is about 42 of 100
    // within two metres, over 450 throws; with half as many as here one in four can come out.)
    assert!(d.len() >= 60 && d.iter().filter(|x| **x < 2.0).count() * 3 >= d.len(), "{d:?}");
}

/// So many go down between two plays, and how long it takes until the ball is snapped (s); `n` times to the line with this clock.
fn to_the_line(pace: u32, seed: u64, n: u32) -> (u32, f32, f32) {
    let mut app = field(seed, 1);
    frames(&mut app, 1);
    let (mut falls, mut frames_, mut last) = (0, 0, 0.0f32);
    for k in 0..n {
        let (e, mut p) = seat(&app);
        let yard = margins::seven::YARD;
        let spot = (-30.0 + 9.0 * (k % 7) as f32) * yard;
        (p.then_kick, p.then_down, p.then_spot, p.then_first, p.phase, p.over, p.left) = (0, 1 + k % 3, spot, spot + 9.144, play::FRESH, 0, 200.0);
        p.winds(pace, if pace == margins::pace::FULL { 33.0 } else { 14.0 });
        app.world.insert(e, p);
        frames(&mut app, 1);
        let mut was: Vec<Id> = Vec::new();
        let from = frames_;
        let mut there: Vec<Id> = Vec::new();
        while seat(&app).1.phase == play::SET {
            frames(&mut app, 1);
            frames_ += 1;
            let (h, all) = (hips(&app), men(&app));
            for (who, a) in &all {
                let q = h.iter().find(|x| x.0 == *who).unwrap().1;
                if !there.contains(who) && (q.x - a.post[0]).hypot(q.z - a.post[1]) < 0.7 {
                    there.push(*who);
                }
            }
            let down: Vec<Id> = men(&app).iter().filter(|x| x.1.mode != UP).map(|x| x.0).collect();
            falls += down.iter().filter(|d| !was.contains(d)).count() as u32;
            was = down;
        }
        if pace == margins::pace::FULL {
            // (Whoever the ball goes to first is the last of those in front of him to get there.)
            let (all, own) = (men(&app), |a: &Athlete| a.team == 0);
            let at = |f: &dyn Fn(&Athlete) -> bool| all.iter().filter(|x| own(&x.1) && f(&x.1)).filter_map(|x| there.iter().position(|w| *w == x.0)).max();
            let line = at(&|a| a.job == margins::traits::Job::Blocker as u32);
            assert!(at(&|a| a.slot == 0) > line, "play {k}: the passer is there before his line");
        }
        last = last.max((frames_ - from) as f32 * app.cfg.frame_ns as f32 / 1e9);
    }
    (falls, frames_ as f32 * app.cfg.frame_ns as f32 / 1e9 / n as f32, last)
}

#[test]
fn nobody_falls_before_the_snap() {
    let mut all = 0;
    for (pace, seed) in [(margins::pace::BROADCAST, 3), (margins::pace::FULL, 4)] {
        let (falls, takes, last) = to_the_line(pace, seed, 8);
        eprintln!("{pace}: {falls} falls, {takes:.1} s, at most {last:.1}");
        all += falls;
    }
    assert_eq!(all, 0);
}

/// Through whole matches: whoever has just been scored on doesn't celebrate that, whoever shows something means it, there
/// is a lot of it to be seen; and whoever gets up does it with their arms under them, not in the air.
#[test]
fn everybody_makes_of_a_play_what_it_was() {
    use margins::react::{self, BASE};
    // (What only somebody glad does.)
    let glad = [react::FIRST, react::WAGS, react::WAVED_OFF, react::BEATS, react::BECKONS, react::DRUMS, react::PUMPS, react::FLEXES, react::ROARS, react::HOPPING, react::TO_SKY, react::DUSTS, react::LISTENS, react::STANDS_TALL];
    let sorry = [react::SHRUGS, react::SLAPS, react::SHAKES_HEAD, react::BENDS, react::SINKS, react::SWIPES, react::HIS_HANDS, react::STARES_UP, react::BLAMES, react::WALKS_OFF, react::THROWS_UP, react::SULKS, react::HELMET];
    let one = move |seed: u64| {
        let mut app = field(seed, 1);
        let (mut seen, mut plays, mut shown, mut count) = (std::collections::BTreeMap::new(), 0, 0, u32::MAX);
        let (mut rises, mut high, mut up) = (0u32, Vec::new(), std::collections::HashMap::<Id, u32>::new());
        for f in 0..60 * 200 {
            app.frame(app.cfg.frame_ns);
            let p = seat(&app).1;
            let all = men(&app);
            if p.phase == play::OVER && p.count != count && p.clock > 0.1 {
                (count, plays) = (p.count, plays + 1);
                for (_, a) in all.iter().filter(|x| x.1.party >= BASE) {
                    let kind = a.party - BASE;
                    let good = react::for_side(&p, a.team);
                    assert!(!glad.contains(&kind) || good > 0.0, "seed {seed}, play {}: {} after {} on side {}", p.count, react::NAMES[kind as usize], p.result, a.team);
                    assert!(!sorry.contains(&kind) || good < 0.0, "seed {seed}, play {}: {} after {} on side {}", p.count, react::NAMES[kind as usize], p.result, a.team);
                    *seen.entry(kind).or_insert(0u32) += 1;
                    shown += 1;
                }
            }
            if f % 3 == 0 {
                let mut at = std::collections::HashMap::<Id, [f32; 3]>::new();
                for (l, t) in app.world.query_ref::<(&Limb, &Transform)>() {
                    let k = [body::CHEST, body::hand(0), body::hand(1)].iter().position(|k| *k as u32 == l.limb);
                    if let Some(k) = k {
                        at.entry(l.of).or_default()[k] = t.pos.y;
                    }
                }
                for (id, a) in &all {
                    if a.mode == margins::RISE && a.rises > 0.3 {
                        let y = at[id];
                        let n = up.entry(*id).or_insert_with(|| { rises += 1; 0 });
                        *n += (y[1].min(y[2]) > y[0] + 0.18) as u32;
                    } else if let Some(n) = up.remove(id) && n > 6 {
                        high.push(n);
                    }
                }
            }
        }
        (seen, plays, shown, rises, high)
    };
    let all: Vec<_> = std::thread::scope(|s| {
        let runs: Vec<_> = (31..34).map(|seed| s.spawn(move || one(seed))).collect();
        runs.into_iter().map(|h| h.join().unwrap()).collect()
    });
    let mut seen = std::collections::BTreeMap::new();
    all.iter().flat_map(|r| &r.0).for_each(|(k, n)| *seen.entry(react::NAMES[*k as usize]).or_insert(0) += n);
    let (plays, shown, rises) = all.iter().fold((0, 0, 0), |a, r| (a.0 + r.1, a.1 + r.2, a.2 + r.3));
    let high: Vec<_> = all.iter().flat_map(|r| &r.4).collect();
    println!("{plays} plays, {shown} reactions: {seen:?}; {rises} getups, both hands in the air: {high:?}");
    assert!(plays > 12 && seen.len() >= 16 && (2..=12).contains(&(shown / plays)), "{plays} plays, {shown} shown, {} kinds", seen.len());
    assert!(rises > 60 && high.len() * 100 <= rises as usize * 2, "{rises} getups, {} with both arms up", high.len());
}

/// A whole match, one play forward at a time: it ends, the clock and the score only go one way, and it has about as many
/// plays in it as one that is played.
#[test]
fn a_match_goes_by_one_play_at_a_time() {
    for (seed, clock) in [(3, pace::FAST), (4, pace::BROADCAST), (5, pace::FULL)] {
        let mut app = field(seed, 1);
        let (e, mut p) = seat(&app);
        p.long = pace::fits(clock, 5) as f32 * 60.0;
        p.winds(clock, 0.0);
        app.world.insert(e, p);
        let who = ahead::strangers();
        let (mut plays, mut was, mut ended) = (0, ([0; 2], 1, f32::MAX), Vec::new());
        for _ in 0..600 {
            for _ in 0..6 {
                frames(&mut app, 1);
                if seat(&app).1.phase == play::SET {
                    break;
                }
            }
            let Some((p, snap)) = ahead::plays(&app.world, &who, None) else { break };
            assert!(p.quarter > was.1 || p.left <= was.2 || p.over != 0, "{} s left after {}", p.left, was.2);
            assert!((0..2).all(|c| p.score[c] >= was.0[c]) && p.then_spot.abs() < seven::GOAL && (1..=4).contains(&p.then_down) && p.then_first > p.then_spot - 0.01);
            was = (p.score, p.quarter, p.left);
            if let Some(s) = snap {
                assert_eq!(s.score, p.score);
                plays += 1;
                ended.push(s);
            }
            app.world.insert(e, p);
            if p.over != 0 {
                break;
            }
        }
        let p = seat(&app).1;
        let kicks = ended.iter().filter(|s| s.kicked()).count();
        println!("{}: {plays} plays, {kicks} kicks, {:?}", pace::NAMES[clock as usize], p.score);
        assert!(p.over != 0 && (95..195).contains(&plays) && kicks > 6, "{plays} plays, {kicks} kicks, quarter {}, {} s left", p.quarter, p.left);
    }
}

/// So many plays forward at once, to wherever that was asked to go: the same rules, and it stops there.
#[test]
fn plays_go_by_until_something_happens() {
    for seed in 0..6u64 {
        let mut app = field(30 + seed, 1);
        let (e, mut p) = seat(&app);
        p.long = 300.0;
        p.winds(seed as u32 % 3, 0.0);
        app.world.insert(e, p);
        frames(&mut app, 8);
        let who = ahead::strangers();
        let mut told = Vec::new();
        for to in [ahead::To::Drive, ahead::To::Drive, ahead::To::Big, ahead::To::Ball(1), ahead::To::Ball(1), ahead::To::Ball(0), ahead::To::Big, ahead::To::End] {
            let t = std::time::Instant::now();
            let all = ahead::far(&app.world, &who, to);
            let (last, s) = all.last().expect("nothing happens");
            let (over, begins) = (last.over != 0, last.then_kick == 0 && last.then_try == 0);
            assert!(match to {
                ahead::To::Drive => over || begins,
                ahead::To::Ball(c) => over || begins && last.then_club == c,
                ahead::To::Big => over || s.as_ref().is_some_and(ahead::big),
                ahead::To::End => over,
            }, "{to:?}");
            assert!(all.windows(2).all(|w| w[1].0.score[0] >= w[0].0.score[0] && w[1].0.count > w[0].0.count && (w[1].0.quarter > w[0].0.quarter || w[1].0.left <= w[0].0.left)));
            told.push(format!("{to:?} {} ({:.0} ms)", all.len(), t.elapsed().as_secs_f32() * 1e3));
            app.world.insert(e, *last);
            if over {
                break;
            }
            // (And the game goes on from there.)
            frames(&mut app, 8);
            assert!(seat(&app).1.phase == play::SET && seat(&app).1.club == last.then_club, "{to:?}");
        }
        println!("{}: {:?}", told.join(", "), seat(&app).1.score);
    }
}

fn has(app: &App) -> Option<(Id, Athlete)> {
    men(app).into_iter().find(|m| m.1.carries != 0)
}

/// Pressed with the ball, it goes to the nearest of theirs at once, underarm, and the person goes with it. It is a ball
/// in the air like any: mostly it is caught, and nobody has it before it is in their hands.
#[test]
fn a_lateral_goes_to_the_nearest() {
    let (mut went, mut got, mut free) = (0, 0, 0);
    for (name, wait) in [("INSIDE ZONE", 95), ("OUTSIDE ZONE", 80), ("FOUR VERTS", 60), ("SLANTS", 45), ("LEAD TOSS", 110), ("DIVE", 90), ("CURLS", 70), ("FOUR VERTS", 95), ("SLANTS", 70), ("OUTSIDE ZONE", 100)] {
        let mut app = snapped(name);
        frames(&mut app, wait);
        let p = seat(&app).1;
        let Some((by, a)) = has(&app).filter(|_| p.phase == play::LIVE) else { println!("{name}: {:?} {} {} {}", has(&app).map(|x| x.1.slot), p.phase, p.clock, p.result); continue };
        press(&mut app, LATERAL, 3);
        let mut to = None;
        for n in 0..180 {
            frames(&mut app, 1);
            let p = seat(&app).1;
            let ball = app.world.query_ref::<&Ball>().next().copied().unwrap();
            if p.laterals == 0 {
                continue;
            }
            if to.is_none() {
                to = Some((p.human, n));
                went += 1;
                free += (ball.state == THROWN && ball.live == 1 && has(&app).is_none()) as u32;
                assert!(p.human != by, "the person goes with it");
                // (Nobody of theirs who could have had it was much nearer.)
                let at = |who: Id| hips(&app).iter().find(|h| h.0 == who).unwrap().1;
                println!("{name}: from {} to {:?}, {:.1} m", a.slot, men(&app).iter().find(|m| m.0 == p.human).map(|m| m.1.slot), at(by).distance(at(p.human)));
            }
            let has = has(&app).filter(|_| p.toss <= 0.0);
            if has.is_some() || ball.state == LOOSE || p.phase != play::LIVE {
                let mine = has.is_some_and(|h| Some(h.0) == to.map(|t| t.0));
                println!("   after {n} frames: {} lost {}", if mine { "caught" } else { "not caught" }, p.lost);
                got += mine as u32;
                break;
            }
        }
    }
    println!("{went} went, {free} of them free in the air, {got} caught");
    assert!(went >= 7 && free + 3 >= went && got * 3 >= went * 2, "{went} went, {free} free, {got} caught");
}

/// Right up at the line his feet stay behind it, and he goes down after the throw; past it there is a flag.
#[test]
fn a_passer_knows_where_the_line_is() {
    let run = |press_at: f32| {
        let mut app = snapped("FOUR VERTS");
        // (Nobody comes for him.)
        app.world.query::<&mut Athlete>().filter(|a| a.team == 1).for_each(|a| a.fits = 0.0);
        let e = seat(&app).0;
        let (mut thrown, mut far, mut fell, mut flag, mut pressed) = (None, f32::MIN, false, 0, 0);
        for n in 0..420 {
            let p = seat(&app).1;
            let me = men(&app).into_iter().find(|m| m.1.slot == 0).unwrap();
            let at = hips(&app).iter().find(|h| h.0 == me.0).unwrap().1;
            let x = at.x - p.line;
            // (Out round the others first.)
            let go = if at.z.abs() < 5.0 && x < -2.5 { [0.1, 0.99] } else { [1.0, 0.0] };
            if n % 12 == 0 {
                print!("({:.1} {:.1}) ", x, at.z);
            }
            if thrown.is_none() {
                let now = x > press_at;
                pressed += now as u32;
                app.world.insert(e, Pad { go, run: if x > -4.0 && press_at < 0.0 { 0.0 } else { 1.0 }, buttons: if (1..5).contains(&pressed) { A | AIMS } else { 0 }, ..Default::default() });
                if p.passed > 0 {
                    thrown = Some(n);
                    app.world.insert(e, Pad::default());
                }
                if now {
                    far = far.max(x);
                }
            } else {
                if n % 3 == 0 {
                    print!("[{} {:.2}] ", me.1.mode, me.1.footing);
                }
                fell |= me.1.mode == margins::FALL || me.1.mode == margins::DOWN;
            }
            flag = flag.max(p.flag);
            if p.phase == play::OVER {
                break;
            }
            frames(&mut app, 1);
        }
        println!("{:?}, pressed at {press_at}: thrown {thrown:?}, hips as far as {far:.2} m, fell {fell}, flag {flag}", { let p = seat(&app).1; (p.phase, p.result, p.clock, p.passed) });
        (thrown.is_some(), far, fell, flag)
    };
    let (thrown, far, fell, flag) = run(-1.4);
    assert!(thrown && far < 0.2 && fell && flag == 0);
    let (thrown, _, _, flag) = run(0.8);
    assert!(!thrown || flag == margins::craft::FORWARD);
}

/// A kick is picked from the cards: others come on the field for it, once; whoever picks it again changes nothing.
#[test]
fn a_kick_picked_twice_stays_the_same() {
    let mut app = snapped("SLANTS");
    let (e, mut p) = seat(&app);
    (p.then_down, p.then_spot, p.then_kick, p.phase) = (1, 18.0 * margins::seven::YARD, 0, play::FRESH);
    app.world.insert(e, p);
    frames(&mut app, 20);
    let n = margins::kicks::calls(&seat(&app).1);
    let count = seat(&app).1.count;
    for k in 0..3 {
        let p = Play { asks: seven::asks(n - 1, false, false), ..seat(&app).1 };
        app.world.insert(e, p);
        frames(&mut app, 10);
        let p = seat(&app).1;
        assert_eq!((p.phase, p.kick, p.count), (play::SET, margins::kicks::GOAL, count + 1), "{k}");
    }
}

/// On an option he lets go of the ball by himself, in plays from either kind of book. Space keeps it, also if it is pressed
/// before he has it (half a second after the snap it is gone), and doesn't make him jump, however often it comes; after two seconds it does.
#[test]
fn space_keeps_the_ball_and_both_feet_down() {
    let one = |from: &str, name: &str| {
        let mut gone = 0;
        for first in [None, Some(6u32), Some(14), Some(22)] {
            let mut app = snapped_from(margins::books::find(from).unwrap(), name);
            let e = seat(&app).0;
            let him = men(&app).iter().find(|m| m.1.slot == 0).unwrap().0;
            let (mut lost, mut up, mut later) = (false, false, false);
            for n in 0..200u32 {
                // (Again and again, a third of a second apart.)
                let down = first.is_some_and(|f| n >= f && (n - f) % 20 < 4);
                app.world.insert(e, Pad { buttons: if down { JUMP } else { 0 }, ..Default::default() });
                frames(&mut app, 1);
                let p = seat(&app).1;
                if p.phase != play::LIVE {
                    break;
                }
                let all = men(&app);
                lost |= all.iter().any(|m| m.1.carries != 0 && m.0 != him);
                let air = all.iter().any(|m| m.0 == him && m.1.mode == margins::LEAP && m.1.dove == 0);
                if p.clock < 1.95 { up |= air } else { later |= air }
            }
            if first.is_none() {
                gone += lost as u32;
            } else {
                assert!(!lost && !up, "{name}, pressed after {first:?}: gone {lost}, in the air {up}");
            }
            println!("{name} {first:?}: gone {lost}, early {up}, later {later}");
        }
        assert_eq!(gone, 1, "{name}: he gives it away by himself");
    };
    std::thread::scope(|s| {
        for (from, name) in [("CLASSIC", "RPO SLANT"), ("CLASSIC", "ZONE READ"), ("QUICK GAME", "RPO GLANCE"), ("SPREAD AIR", "RPO SEAM")] {
            s.spawn(move || one(from, name));
        }
    });
}

/// A man in motion goes once along his way and the ball is snapped: he doesn't turn back and forth till the clock is out.
#[test]
fn a_motion_goes_one_way_and_the_ball_is_snapped() {
    let given: Vec<u32> = (0..margins::books::given()).filter(|c| margins::books::play(*c).design.as_ref().is_some_and(|d| d.men.iter().any(|m| m.moves.is_some()))).collect();
    assert!(given.len() > 8);
    for call in given.into_iter().step_by(3) {
        let name = margins::books::play(call).name.to_string();
        let mut app = field(1, 1);
        frames(&mut app, 1);
        let (e, mut p) = seat(&app);
        let y = seven::YARD;
        p.books = [(0..40).find(|b| margins::books::book(*b).plays.contains(&call)).unwrap(); 2];
        (p.mine, p.then_kick, p.then_down, p.then_spot, p.then_first, p.wants, p.phase) = (p.then_club, 0, 1, -25.0 * y, -15.0 * y, 1, play::FRESH);
        app.world.insert(e, p);
        let (mut since, mut turns, mut last, mut who) = (0, 0, 0.0f32, None);
        for _ in 0..60 * 30 {
            frames(&mut app, 1);
            let (e, mut p) = seat(&app);
            if p.phase == play::FRESH {
                continue;
            }
            if p.phase == play::SET && p.call != call {
                let k = (0..margins::books::many(&p)).find(|k| margins::books::nth(&p, *k) == call).unwrap();
                p.asks = seven::asks(k, false, false);
                app.world.insert(e, p);
                continue;
            }
            if p.phase != play::SET {
                break;
            }
            if p.moved != 0 {
                since += 1;
                let who = *who.get_or_insert_with(|| men(&app).iter().find(|m| m.1.team == 0 && margins::design::motion(&p, m.1.slot).is_some()).unwrap().0);
                let v = app.world.query_ref::<(&Limb, &russet_core::components::Velocity)>().find(|x| x.0.of == who && x.0.limb == body::PELVIS as u32).unwrap().1.lin.z;
                if v.abs() > 0.6 {
                    turns += (v * last < 0.0) as u32;
                    last = v;
                }
            }
        }
        assert_eq!(seat(&app).1.phase, play::LIVE, "{name}: never snapped");
        assert!(since > 20 && since < 60 * 4 && turns < 3, "{name}: {since} frames in motion, turned round {turns} times");
    }
}

/// One play after the other picked at the line: they all go to their new places, and nobody through a teammate.
#[test]
fn a_new_play_at_the_line_bumps_nobody() {
    let mut app = field(1, 0);
    frames(&mut app, 1);
    let (e, mut p) = seat(&app);
    let y = seven::YARD;
    let book = (0..40).max_by_key(|b| margins::books::book(*b).plays.len()).unwrap();
    p.books = [book; 2];
    (p.mine, p.then_kick, p.then_down, p.then_spot, p.then_first, p.wants, p.phase) = (p.then_club, 0, 1, -25.0 * y, -15.0 * y, 1, play::FRESH);
    app.world.insert(e, p);
    let (mut bumps, mut down) = (0, 0);
    for k in 0..12u32 {
        let (e, mut p) = seat(&app);
        p.asks = seven::asks((k * 37 + 11) % margins::books::many(&p), k % 2 == 1, false);
        p.picks = 1;
        app.world.insert(e, p);
        let mut met = std::collections::HashSet::new();
        for t in 0..600 {
            frames(&mut app, 1);
            let m = men(&app);
            let at: Vec<(u32, u32, glam::Vec2, glam::Vec2)> = {
                let h: std::collections::HashMap<Id, (glam::Vec3, glam::Vec3)> = app.world.query_ref::<(&Limb, &Transform, &russet_core::components::Velocity)>().filter(|x| x.0.limb == body::PELVIS as u32).map(|x| (x.0.of, (x.1.pos, x.2.lin))).collect();
                m.iter().filter_map(|m| h.get(&m.0).map(|q| (m.1.team, m.1.slot, glam::Vec2::new(q.0.x, q.0.z), glam::Vec2::new(q.1.x, q.1.z)))).collect()
            };
            down += m.iter().filter(|m| m.1.mode == margins::DOWN).count();
            for (i, a) in at.iter().enumerate() {
                for b in &at[i + 1..] {
                    let (d, v) = (a.2 - b.2, a.3 - b.3);
                    if a.0 == b.0 && d.length() < 0.62 && v.length() > 1.2 && v.dot(d) < 0.0 && met.insert((a.0, a.1, b.1)) {
                        bumps += 1;
                    }
                }
            }
            if t > 6 && !eleven::unready_now(&app) {
                break;
            }
            assert!(t < 480, "play {k}: somebody never got there");
        }
    }
    println!("{bumps} bumps, {down} frames on the ground");
    assert!(bumps <= 3 && down < 30, "{bumps} bumps, {down} frames on the ground");
}

/// Whoever calls their own plays finds everybody in the huddle before each of them, with any clock: nothing is called for
/// them, nobody lines up and no time goes by, until they have. Then it takes as long as it takes to get to the line.
#[test]
fn nothing_is_called_for_whoever_calls_their_own() {
    let y = seven::YARD;
    std::thread::scope(|s| {
        for (clock, side, down) in [(pace::FAST, 0, 1), (pace::BROADCAST, 0, 1), (pace::FULL, 0, 1), (pace::BROADCAST, 0, 4), (pace::FAST, 1, 1), (pace::BROADCAST, 1, 1)] {
            s.spawn(move || {
                let mut app = field(1, 0);
                frames(&mut app, 1);
                let (e, mut p) = seat(&app);
                (p.mine, p.then_kick, p.then_down, p.then_spot, p.then_first, p.phase, p.chooses, p.runs) = (p.then_club ^ side, 0, down, -25.0 * y, -15.0 * y, play::FRESH, 3, 1);
                p.winds(clock, 20.0);
                app.world.insert(e, p);
                frames(&mut app, 2);
                let (left, n) = (seat(&app).1.left, seat(&app).1.count);
                // (Whatever is pressed.)
                for t in 0..60 * 12 {
                    let e = seat(&app).0;
                    app.world.insert(e, Pad { buttons: if t % 40 < 6 { margins::SNAP } else if t % 40 > 30 { margins::JUKE_RIGHT } else { 0 }, ..Default::default() });
                    frames(&mut app, 1);
                    let p = seat(&app).1;
                    assert_eq!((p.phase, p.talks, p.kick, p.count, p.hint), (play::SET, 1, 0, n, if down == 4 { margins::kicks::PUNT } else { 0 }), "clock {clock}, side {side}, {t}");
                }
                app.world.insert(seat(&app).0, Pad::default());
                let (e, p) = seat(&app);
                assert!((p.left - left).abs() < 0.1 || clock == pace::FULL, "{} s went by", left - p.left);
                let h: Vec<glam::Vec3> = app.world.query_ref::<(&Limb, &Transform)>().filter(|x| x.0.limb == body::PELVIS as u32 && men(&app).iter().any(|m| m.0 == x.0.of && m.1.team == 0)).map(|x| x.1.pos).collect();
                let mid = h.iter().sum::<glam::Vec3>() / h.len() as f32;
                let far = h.iter().map(|x| x.distance(mid)).fold(0.0f32, f32::max);
                assert!(h.len() == 11 && far < 3.4, "{} of them, {far} m apart", h.len());
                // One is picked: they go, and it is snapped as soon as whoever plays asks for it.
                let k = if down == 4 { margins::kicks::number(&p, margins::kicks::PUNT) } else if side == 1 { 3 } else { 9 };
                app.world.insert(e, Play { asks: seven::asks(k, false, side == 1), ..p });
                let mut t = 0;
                while seat(&app).1.phase != play::LIVE {
                    let (e, p) = seat(&app);
                    assert!(p.phase != play::SET || t < 3 || p.talks == 0);
                    app.world.insert(e, Pad { buttons: if t % 30 < 6 && t > 10 && side == 0 { margins::SNAP } else { 0 }, ..Default::default() });
                    frames(&mut app, 1);
                    t += 1;
                    assert!(t < 60 * 25, "never snapped");
                }
                let p = seat(&app).1;
                println!("clock {clock} side {side} down {down}: {far:.1} m, snapped after {:.1} s, kick {}", t as f32 / 60.0, p.kick);
                assert_eq!(p.kick, if down == 4 { margins::kicks::PUNT } else { 0 });
            });
        }
    });
}
