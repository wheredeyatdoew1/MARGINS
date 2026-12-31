//! Eleven against eleven: everybody has a place, the ball goes from one pair of hands into another, and what the person
//! with it presses is what happens. And what only comes up in whole matches: covers under a ball that comes down short.

use margins::play::{self, HANDED, MATCH, Play, THROWS};
use margins::{A, Athlete, B, Id, JUKE_RIGHT, JUMP, LB, NOBODY, Pad, SNAP, UP, ahead, body, eleven, pace, seven, stage};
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
    let mut app = field(1, 0);
    frames(&mut app, 1);
    let (e, mut p) = seat(&app);
    let yard = margins::seven::YARD;
    (p.mine, p.then_kick, p.then_down, p.then_spot, p.then_first, p.wants, p.phase) = (p.then_club, 0, 1, -25.0 * yard, -15.0 * yard, 1, play::FRESH);
    app.world.insert(e, p);
    frames(&mut app, 30);
    assert_eq!(seat(&app).1.side, 0);
    for _ in 0..eleven::PLAYS.len() {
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
                    while n < 6 {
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
    use margins::flight::{Ball, THROWN, throw};
    let flat = |v: glam::Vec3| v.with_y(0.0);
    let all: Vec<f32> = std::thread::scope(|s| {
        let runs: Vec<_> = (0..6u64)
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
    // within two metres, over 450 throws; so many as here can be a few off that.)
    assert!(d.len() >= 40 && d.iter().filter(|x| **x < 2.0).count() * 3 >= d.len(), "{d:?}");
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
