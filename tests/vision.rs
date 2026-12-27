//! What everybody sees, and that nobody knows more than that.

use margins::flight::{Ball, THROWN};
use margins::play::{self, LIVE, MATCH, Play, THROWS};
use margins::sight::{self, Eyes};
use margins::traits::{self, AWARENESS, ROUTES};
use margins::{Athlete, Id, Pad, SNAP, runner};
use russet_core::App;
use russet_core::components::Transform;
use russet_core::scene::Scene;
use russet_ecs::Entity;

fn field(seed: u64, auto: u32) -> App {
    margins::plug_in();
    let mut s = Scene::load_text(concat!(env!("CARGO_MANIFEST_DIR"), "/scenes/field.ron"), include_str!("../scenes/field.ron")).unwrap();
    s.seed = seed;
    let mut app = App::from_scene(s).unwrap();
    let (e, mut p) = seat(&app);
    (p.drill, p.auto) = (MATCH, auto);
    app.world.insert(e, p);
    app
}

fn seat(app: &App) -> (Entity, Play) {
    app.world.query_ref::<(Entity, &Play)>().next().map(|(e, p)| (e, *p)).unwrap()
}

fn frames(app: &mut App, n: u32) {
    (0..n).for_each(|_| app.frame(app.cfg.frame_ns));
}

fn all(app: &App) -> Vec<(Id, Athlete, Eyes, glam::Vec3)> {
    let mut v: Vec<_> = app.world.query_ref::<(Entity, &Athlete, &Eyes, &Transform)>().map(|(e, a, s, t)| ([e.index, e.generation], *a, *s, t.pos)).collect();
    v.sort_by_key(|x| x.1.slot);
    v
}

/// Everybody has just this much of it.
fn have(app: &mut App, of: usize, much: f32) {
    for a in app.world.query::<&mut Athlete>() {
        (a.top[of], a.gap[of]) = (much, 0.0);
    }
}

/// The cone is as wide as somebody's awareness is, also when that changes during a play.
#[test]
fn the_cone_is_as_wide_as_they_are_aware() {
    let mut app = field(5, 1);
    have(&mut app, AWARENESS, 95.0);
    while seat(&app).1.phase != LIVE || seat(&app).1.clock < 0.4 {
        frames(&mut app, 1);
    }
    let mean = |app: &App| {
        let v: Vec<f32> = all(app).iter().filter(|x| x.1.carries == 0).map(|x| x.2.half).collect();
        v.iter().sum::<f32>() / v.len() as f32
    };
    let wide = mean(&app);
    have(&mut app, AWARENESS, 45.0);
    frames(&mut app, 50);
    let narrow = mean(&app);
    assert_eq!(seat(&app).1.phase, LIVE);
    assert!(wide > 0.85 && narrow < 0.70, "{wide} rad to each side, then {narrow}");
}

/// Whoever knows that the ball is up has seen it, or somebody who looks up for it; and some don't know for a while.
#[test]
fn nobody_is_told_of_a_throw() {
    let (mut throws, mut told, mut late) = (0, 0, 0);
    for seed in 1..=3 {
        let mut app = field(seed, 1);
        let mut was = all(&app);
        let mut up = false;
        while seat(&app).1.count < 7 {
            frames(&mut app, 1);
            let now = all(&app);
            let b = *app.world.query_ref::<&Ball>().next().unwrap();
            let flies = b.state == THROWN && b.live == 0 && b.touched == 0 && b.dead == 0 && seat(&app).1.phase == LIVE;
            throws += (flies && !up) as u32;
            up = flies;
            if flies {
                for (k, x) in now.iter().enumerate().filter(|x| x.1.1.carries == 0 && x.1.0 != b.from) {
                    late += (x.2.loose == 0 && b.clock > 0.25) as u32;
                    if x.2.loose != 0 && was[k].2.loose == 0 {
                        told += 1;
                        let sign = now.iter().enumerate().any(|(q, z)| q != k && x.2.sees(q) && z.2.loose != 0);
                        assert!(x.2.ball <= 0.0 || was[k].2.ball <= 0.0 || sign, "slot {} knows it without having seen anything", x.1.slot);
                    }
                }
            }
            was = now;
        }
    }
    println!("{throws} throws, noticed {told} times, not known for {late} frames");
    assert!(throws > 8 && told > 40 && late > 200, "{throws} throws, noticed {told} times, not known for {late} frames");
}

/// A person throws only to whom their player sees: with the back to him nothing happens until they have turned to him.
#[test]
fn a_person_throws_only_to_whom_they_see() {
    let one = |at_him: f32| {
        let mut app = field(1, 0);
        frames(&mut app, 60);
        let (e, p) = seat(&app);
        let men = all(&app);
        let at = |f: &dyn Fn(&Athlete, Id) -> bool| men.iter().find(|x| f(&x.1, x.0)).unwrap().3;
        let to = (at(&|a, _| a.slot == play::TO[0].1) + glam::Vec3::X * 3.0 - at(&|_, i| i == p.human)) * at_him;
        let look = [to.x, to.z];
        app.world.insert(e, Pad { buttons: SNAP, look, ..Default::default() });
        frames(&mut app, 2);
        app.world.insert(e, Pad { look, ..Default::default() });
        frames(&mut app, 40);
        app.world.insert(e, Pad { buttons: play::TO[0].0, look, ..Default::default() });
        frames(&mut app, 8);
        app.world.insert(e, Pad { look, ..Default::default() });
        frames(&mut app, 25);
        seat(&app).1.tally[THROWS]
    };
    assert_eq!((one(1.0), one(-1.0)), (1, 0));
}

/// Good route runners keep to themselves where they are about to go.
#[test]
fn routes_are_given_away_by_those_who_run_them_badly() {
    let gives = |much: f32| {
        let mut n = 0;
        for seed in 11..=12 {
            let mut app = field(seed, 1);
            let mut was: Vec<bool> = Vec::new();
            while seat(&app).1.count < 6 {
                // (For each play they come on anew.)
                have(&mut app, ROUTES, much);
                frames(&mut app, 1);
                let now: Vec<bool> = all(&app).iter().map(|x| x.1.leaks > 0.0).collect();
                n += now.iter().zip(&was).filter(|x| *x.0 && !x.1).count();
                was = now;
            }
        }
        n
    };
    let (poor, good) = (gives(55.0), gives(96.0));
    println!("poor ones {poor} times, good ones {good}");
    assert!(poor > 15 && poor > 4 * good, "poor ones {poor} times, good ones {good}");
}

/// What somebody is best at makes the runner they are.
#[test]
fn runners_differ() {
    let mut app = field(1, 1);
    frames(&mut app, 2);
    let mut a = all(&app)[0].1;
    let mut kind = |sees: f32, smart: f32, strong: f32, quick: f32| {
        a.mass = 95.0;
        for (k, v) in [(traits::VISION, sees), (traits::INTELLIGENCE, smart), (traits::STRENGTH, strong), (traits::SPEED, quick), (traits::AGILITY, quick)] {
            a.top[k] = v;
        }
        runner::style(&a)
    };
    assert_eq!([kind(95.0, 92.0, 75.0, 80.0), kind(75.0, 70.0, 97.0, 80.0), kind(75.0, 70.0, 75.0, 96.0)], [runner::PATIENT, runner::DOWNHILL, runner::BOUNCER]);
}

/// The picture is through somebody's eyes only while a person plays them: then everybody but them is broken up outside of
/// their cone. Whoever has the ball shows theirs in any case.
#[test]
fn only_a_person_sees_through_eyes() {
    for auto in [0, 1] {
        let mut app = field(5, auto);
        frames(&mut app, 40);
        let e = seat(&app).0;
        app.world.insert(e, Pad { buttons: SNAP, ..Default::default() });
        while seat(&app).1.phase != LIVE {
            frames(&mut app, 1);
        }
        frames(&mut app, 10);
        let p = seat(&app).1;
        let s = sight::sights(&app.world, &p);
        assert_eq!((s.own.is_some(), s.veiled.is_empty()), (auto == 0, auto != 0));
        let mine = Entity { index: p.human[0], generation: p.human[1] };
        assert!(!s.veiled.contains(&mine) && (auto == 1 || s.veiled.len() == all(&app).len()));
        let hidden = all(&app).iter().filter(|x| !sight::shows(&app.world, &p, x.3)).count();
        assert_eq!(hidden > 0, auto == 0);
        assert!(auto == 0 || s.other.is_some());
        // Nothing of that once the play is over.
        let over = Play { phase: play::OVER, ..p };
        assert_eq!(sight::sights(&app.world, &over).veiled.len(), 0);
    }
}
