//! A play that was only worked out, to be seen: it is played again on the field, by the same people from the same spot,
//! as often as it takes until one of these ends the same way. What can be seen of that one is kept: where every limb
//! was, and the ball.
//!
//! So that it doesn't take for ever everybody is a little more, or less, themselves than usual: whoever is to catch it
//! catches well, and whoever is to miss a tackle misses. Who did what in the end is whoever did it in the books.

use super::book::Book;
use super::fixture::Fixture;
use super::people::Uid;
use super::record::{End, Kick, Snap};
use super::sim::From;
use crate::cast::Cast;
use crate::eleven::Kind;
use crate::play::{FRESH, LIVE, MATCH, OVER, Play, SET, robot, squad};
use crate::seven::YARD;
use crate::traits::*;
use crate::{Athlete, ahead, books, wear};
use glam::{Quat, Vec3};
use russet_core::App;
use russet_core::components::{Rng, Time, Transform};
use russet_core::rigid::Shape;
use russet_core::snapshot::Snapshot;
use russet_ecs::{Entity, World};
use std::path::Path;
use std::sync::atomic::{AtomicBool, AtomicU32, Ordering::Relaxed};
use std::sync::Mutex;

/// How long after the whistle it ends (s).
pub const AFTER: f32 = 1.9;

/// Somebody who looks on and keeps what there is to see.
pub trait Tape: Default + Send {
    /// The field is this far.
    fn sees(&mut self, w: &mut World, p: &Play);
    /// It was somebody else: each limb of this one is elsewhere.
    fn moves(&mut self, of: crate::Id, w: &World, to: &dyn Fn(usize, Vec3, Quat) -> (Vec3, Quat));
}
impl Tape for () {
    fn sees(&mut self, _: &mut World, _: &Play) {}
    fn moves(&mut self, _: crate::Id, _: &World, _: &dyn Fn(usize, Vec3, Quat) -> (Vec3, Quat)) {}
}

/// It is there to be seen: the field it was played on, as it lay a moment after the whistle, and what somebody kept of it.
pub struct Found<T> {
    pub app: App,
    pub play: Play,
    pub tape: T,
    /// How many yards it is off from what it should have been, and how often it was tried.
    pub off: i32,
    pub tries: u32,
}

/// How the match stood before the play with this number.
pub fn before(snaps: &[Snap], k: usize) -> Option<From> {
    let s = snaps.get(k)?;
    let score = if k == 0 { [0; 2] } else { snaps[k - 1].score };
    let next = match s.kick { Kick::Off | Kick::Onside => Kick::Off, Kick::Two | Kick::Point => Kick::Two, _ => Kick::No };
    Some(From { score, quarter: s.quarter.clamp(1, 4) as u32, left: 200.0, side: s.side.min(1) as usize, at: s.at.clamp(1, 99), down: s.down.clamp(1, 4) as u32, togo: s.togo.max(1), opened: 0, next })
}

/// What comes to the same for whoever looks on.
fn sort(e: End) -> u32 {
    match e {
        End::Tackled | End::Out | End::Kept => 1,
        End::Incomplete | End::Dropped | End::Wide => 2,
        e => 10 + e as u32,
    }
}

/// How far what happened is from what should have (yards, more or less; from a hundred on it is something else).
fn apart(got: &Snap, want: &Snap) -> f32 {
    let mut c = 0.0;
    if sort(got.end) != sort(want.end) || got.kick != want.kick {
        return 999.0;
    }
    if got.pass != want.pass && want.kick == Kick::No && !matches!(want.end, End::Lost) {
        c += 60.0;
    }
    if got.end != want.end {
        c += 1.0;
    }
    let far = matches!(want.end, End::Tackled | End::Out | End::Kept | End::Sack | End::Back | End::Downed) as u32 as f32;
    c += far * (got.yards - want.yards).abs() as f32;
    if matches!(want.kick, Kick::Goal | Kick::Punt) {
        c += 0.25 * (got.far - want.far).abs() as f32;
    }
    c
}

/// Everybody as they are in this try: `by` (0 to 1) says how much of that is made up.
fn leans(c: &Cast, want: &Snap, by: f32) -> Cast {
    let mut c = *c;
    let side = want.side.min(1) as usize;
    let mut set = |of: usize, list: &[(usize, f32)]| {
        for o in &mut c.club[of] {
            for (t, v) in list {
                o.top[*t] += (v - o.top[*t]) * by;
                o.gap[*t] *= 1.0 - by;
            }
        }
    };
    let (ours, theirs): (&[_], &[_]) = match want.end {
        End::Picked => (&[(ACCURACY, 25.0), (VISION, 20.0), (HANDS, 30.0), (TUP, 20.0), (BLOCKING, 90.0)], &[(COVERAGE, 97.0), (HANDS, 99.0), (AWARENESS, 97.0), (SPEED, 95.0)]),
        End::PickSix => (&[(ACCURACY, 25.0), (VISION, 20.0), (HANDS, 30.0), (TACKLING, 5.0), (SPEED, 40.0), (STRENGTH, 20.0)], &[(COVERAGE, 97.0), (HANDS, 99.0), (AWARENESS, 97.0), (SPEED, 99.0), (AGILITY, 99.0)]),
        End::Lost | End::Kept => (&[(SECURITY, 2.0), (STRENGTH, 20.0)], &[(TACKLING, 99.0), (STRENGTH, 99.0)]),
        End::Sack | End::Safety => (&[(BLOCKING, 15.0), (VISION, 20.0), (RELEASE, 20.0)], &[(RUSH, 99.0), (STRENGTH, 99.0), (COVERAGE, 97.0), (TACKLING, 97.0)]),
        End::Incomplete | End::Dropped | End::Wide => (&[(HANDS, 15.0), (ACCURACY, 35.0), (BLOCKING, 90.0)], &[(COVERAGE, 95.0)]),
        _ if want.kick != Kick::No => match want.end {
            End::House => (&[(TACKLING, 1.0), (SPEED, 32.0), (STRENGTH, 10.0), (AGILITY, 10.0), (AWARENESS, 5.0), (INTELLIGENCE, 5.0)], &[(SPEED, 99.0), (AGILITY, 99.0), (STRENGTH, 99.0), (BLOCKING, 99.0), (HANDS, 99.0), (SECURITY, 99.0), (VISION, 99.0)]),
            End::Good => (&[(KICK_POWER, 99.0), (KICK_ACCURACY, 99.0), (BLOCKING, 99.0)], &[]),
            End::Missed | End::Astray => (&[(KICK_ACCURACY, 5.0), (KICK_POWER, 60.0)], &[]),
            End::Blocked => (&[(BLOCKING, 2.0), (STRENGTH, 5.0)], &[(RUSH, 99.0), (SPEED, 99.0), (STRENGTH, 99.0)]),
            _ => (&[], &[]),
        },
        End::Touchdown | End::Tackled | End::Out if want.yards >= 12 || want.end == End::Touchdown && want.yards >= 6 => (
            &[(SPEED, 97.0), (AGILITY, 97.0), (STRENGTH, 97.0), (HANDS, 97.0), (ROUTES, 97.0), (SECURITY, 99.0), (BLOCKING, 99.0), (ACCURACY, 97.0), (POWER, 97.0), (VISION, 97.0), (RELEASE, 97.0)],
            &[(TACKLING, 4.0), (COVERAGE, 10.0), (SPEED, 50.0), (AWARENESS, 10.0), (RUSH, 15.0), (STRENGTH, 25.0), (INTELLIGENCE, 10.0)],
        ),
        End::Touchdown => (&[(STRENGTH, 97.0), (BLOCKING, 97.0), (HANDS, 97.0), (ACCURACY, 97.0), (SECURITY, 99.0)], &[(TACKLING, 15.0), (STRENGTH, 30.0), (COVERAGE, 20.0)]),
        End::Tackled | End::Out if want.yards <= 1 => (&[(BLOCKING, 20.0), (SECURITY, 99.0), (HANDS, 90.0)], &[(TACKLING, 99.0), (RUSH, 99.0), (STRENGTH, 97.0), (AWARENESS, 97.0)]),
        _ => (&[(HANDS, 95.0), (SECURITY, 99.0), (ACCURACY, 90.0)], &[(TACKLING, 85.0)]),
    };
    set(side, ours);
    set(1 - side, theirs);
    c
}

/// The plays of a book that come into question, by what to ask for ([`Play::wants`]).
fn asks(p: &Play, want: &Snap) -> Vec<u32> {
    let n = books::book(p.books[want.side.min(1) as usize]).plays.len() as u32;
    match want.kick {
        Kick::Punt => vec![n + 1],
        Kick::Goal => vec![n + 2],
        Kick::Point => vec![n + 1],
        Kick::Off => vec![0],
        Kick::Onside => vec![u32::MAX],
        _ => {
            let b = books::book(p.books[want.side.min(1) as usize]);
            let fits = |k: Kind| if matches!(want.end, End::Lost) { true } else if want.pass || matches!(want.end, End::Sack) { !matches!(k, Kind::Run | Kind::Read) } else { matches!(k, Kind::Run | Kind::Read) };
            let l: Vec<u32> = (0..n).filter(|i| fits(books::play(b.plays[*i as usize]).kind)).map(|i| i + 1).collect();
            if l.is_empty() { (1..=n.max(1)).collect() } else { l }
        }
    }
}

fn stage(f: &Fixture, scenes: &Path, seed: u64) -> Result<App, String> {
    let mut s = russet_core::scene::Scene::load_text("scenes/field.ron", &f.text(scenes)?)?;
    s.seed = seed;
    let mut app = App::from_scene(s)?;
    let (e, mut p) = app.world.query_ref::<(Entity, &Play)>().next().map(|x| (x.0, *x.1)).ok_or("no match on it")?;
    (p.auto, p.drill, p.clubs, p.eleven, p.books, p.long) = (1, MATCH, f.clubs, 1, f.books, 300.0);
    app.world.insert(e, p);
    app.world.insert(e, f.cast);
    app.frame(app.cfg.frame_ns);
    Ok(app)
}

/// One try: what came of it. None: it was never lined up.
#[allow(clippy::too_many_arguments)]
fn once<T: Tape>(app: &mut App, f: &Fixture, from: &From, want: &Snap, ask: u32, by: f32, stop: &dyn Fn() -> bool) -> Option<(Snap, T)> {
    let (e, mut p) = app.world.query_ref::<(Entity, &Play)>().next().map(|x| (x.0, *x.1))?;
    app.world.insert(e, leans(&f.cast, want, by));
    ahead::then(&mut p, from);
    (p.phase, p.left, p.quarter, p.over, p.runs, p.wants, p.asks, p.picks, p.flag, p.news) = (FRESH, 200.0, from.quarter, 0, 0, ask, 0, 0, 0, 0);
    p.outs = [0; 2];
    app.world.insert(e, p);
    let who = f.uids();
    let (mut book, mut tape) = (Book::new(), T::default());
    let count = p.count;
    let (mut got, mut tired, mut ends) = (None, false, 0.0);
    let stops = want.kick == Kick::No && matches!(want.end, End::Tackled | End::Out | End::Kept) && want.yards >= 2;
    for n in 0..120 * 45u32 {
        app.frame(app.cfg.frame_ns);
        let p = *app.world.query_ref::<&Play>().next()?;
        if n > 2 && p.count == count && p.phase == FRESH || stop() {
            return None;
        }
        // (Nearly there: from here on they are to be brought down. And too far is too far.)
        if p.phase == LIVE && stops && let Some((e, x)) = app.world.query_ref::<(Entity, &Athlete, &Transform)>().find(|a| a.1.carries != 0 && a.1.team == 0 && a.1.throws < 0.0).map(|a| (a.0, (a.2.pos.x - p.line) / YARD)) {
            let left = want.yards as f32 - x;
            if left < -5.0 && x > 0.0 {
                return Some((Snap { yards: 99, ..*want }, tape));
            }
            // (As far as they got: their legs are taken from under them.)
            if left < 0.9 && x > 0.0 && let Some(a) = app.world.get_mut::<Athlete>(e) && a.mode == crate::UP {
                (a.mode, a.clock, a.met, a.felled, a.footing) = (crate::FALL, 0.0, 0.0, 1, 0.0);
            }
            if left < 7.0 && !tired && x > 0.5 {
                tired = true;
                let all: Vec<Entity> = app.world.query_ref::<(Entity, &Athlete)>().map(|a| a.0).collect();
                for o in all {
                    let Some(a) = app.world.get_mut::<Athlete>(o) else { continue };
                    let list: &[(usize, f32)] = if o == e { &[(SPEED, 30.0), (STRENGTH, 5.0), (AGILITY, 10.0)] } else if a.team == 1 { &[(SPEED, 99.0), (TACKLING, 99.0), (STRENGTH, 99.0), (AWARENESS, 99.0), (AGILITY, 99.0)] } else { &[(BLOCKING, 20.0), (SPEED, 50.0)] };
                    for (t, v) in list {
                        (a.top[*t], a.gap[*t], a.live[*t]) = (*v, 0.0, *v);
                    }
                }
            }
        }
        let t = app.world.resource::<Time>().sim_seconds() as f32;
        if book.look(&app.world, &p, &who) {
            got = book.snaps.last().copied();
            ends = t + AFTER;
            // (No need to see the end of what isn't wanted.)
            if got.is_none_or(|g| apart(&g, want) >= 60.0) {
                return Some((got?, tape));
            }
        }
        if matches!(p.phase, SET | LIVE) || p.phase == OVER && got.is_some() {
            tape.sees(&mut app.world, &p);
        }
        if got.is_some() && (t > ends || p.phase == FRESH) {
            break;
        }
    }
    Some((got?, tape))
}

/// Whoever did it there is whoever did it in the books from now on: they have that one's unit, number and name.
fn names<T: Tape>(app: &mut App, f: &Fixture, tape: &mut T, got: &Snap, want: &Snap) {
    let Some(p) = app.world.query_ref::<&Play>().next().copied() else { return };
    let who = f.uids();
    let parts = app.world.resource::<russet_core::grunge::Parts>().0.clone();
    let size = wear::Size::of(true, [0, 1].map(|c| squad(&parts, c).count()).into_iter().min().unwrap_or(0));
    let of = |app: &App, u: Uid| app.world.query_ref::<(Entity, &Athlete)>().map(|(e, a)| (e, *a)).find(|(_, a)| u != 0 && who[wear::club(&p, a)].get(a.which as usize) == Some(&u));
    let mut done: Vec<Uid> = Vec::new();
    for (a, b) in [(got.ball, want.ball), (got.passer, want.passer), (got.other, want.other), (got.stop, want.stop)] {
        if a == b || b == 0 || done.contains(&b) {
            continue;
        }
        done.push(b);
        let Some((e, me)) = of(app, a) else { continue };
        let side = wear::club(&p, &me);
        // (Nobody takes somebody's place in the other club, or that of somebody who isn't there any more.)
        let Some(k) = who[side].iter().position(|u| *u == b) else { continue };
        let Some(is) = app.world.get::<Shape>(e).map(|s| s.hull_index()) else { continue };
        let Some(new) = robot(&parts, true, side as u32, k, size) else { continue };
        let other = of(app, b).map(|x| x.0);
        for (e, from, to, which) in [Some((e, is, new, k as u32)), other.map(|o| (o, new, is, me.which))].into_iter().flatten() {
            let (Some(x), Some(y)) = (parts[from].doll.as_ref(), parts[to].doll.as_ref()) else { continue };
            // (The joints stay where they were, whatever hangs between them.)
            tape.moves([e.index, e.generation], &app.world, &|l, pos, rot| {
                let (x, y) = (&x.limbs[l], &y.limbs[l]);
                let r = (rot * x.turn.inverse()).normalize();
                (pos + r * (x.at - x.mid) - r * (y.at - y.mid), (r * y.turn).normalize())
            });
            app.world.insert(e, Shape::part(to as u32));
            if let Some(a) = app.world.get_mut::<Athlete>(e) {
                a.which = which;
            }
        }
    }
}

/// Tries it until it comes to the same, on so many threads at once. Nothing: it never did in so many tries.
pub fn find<T: Tape>(f: &Fixture, scenes: &Path, from: &From, want: &Snap, tries: u32, threads: usize, gone: &AtomicBool) -> Option<Found<T>> {
    let (n, done) = (AtomicU32::new(0), AtomicBool::new(false));
    // (How far off it is, what came of it, what was seen, how the field lay then, on which one that was, and how many tries.)
    type Best<T> = Option<(f32, Snap, T, Snapshot, usize, u32)>;
    let best: Mutex<Best<T>> = Mutex::new(None);
    let fields: Mutex<Vec<(usize, App)>> = Mutex::new(Vec::new());
    // (Hands of their own: a game that is on meanwhile never waits for them.)
    let pool = rayon::ThreadPoolBuilder::new().num_threads(threads.max(1)).thread_name(|i| format!("again{i}")).build().ok()?;
    pool.scope(|s| {
        for t in 0..threads.max(1) as u64 {
            let (n, done, best, fields) = (&n, &done, &best, &fields);
            s.spawn(move |_| {
                if gone.load(Relaxed) {
                    return;
                }
                let seed = ((f.game as u64) << 20) ^ ((want.quarter as u64) << 12) ^ ((want.left * 8.0) as u64) ^ (t << 40);
                let mut app = match stage(f, scenes, seed) { Ok(a) => a, Err(e) => return eprintln!("[margins] {e}") };
                let Some(p) = app.world.query_ref::<&Play>().next().copied() else { return };
                let list = asks(&p, want);
                let mut rng = Rng::stream(seed, "again");
                // (What came near is asked for more often.)
                let mut near: Vec<(u32, f32)> = Vec::new();
                loop {
                    let k = n.fetch_add(1, Relaxed);
                    if k >= tries || done.load(Relaxed) || gone.load(Relaxed) {
                        break;
                    }
                    let ask = near.iter().min_by(|a, b| a.1.total_cmp(&b.1)).filter(|x| x.1 < 60.0 && rng.f32() < 0.6).map_or_else(|| list[(rng.next_u64() % list.len() as u64) as usize], |x| x.0);
                    let by = (0.45 + 0.55 * k as f32 / (0.4 * tries as f32).max(1.0)).min(1.0);
                    let stop = || done.load(Relaxed) || gone.load(Relaxed);
                    let Some((got, tape)) = once::<T>(&mut app, f, from, want, ask, by, &stop) else { continue };
                    let c = apart(&got, want);
                    if std::env::var_os("MARGINS_TRIES").is_some() {
                        println!("  {k}: play {ask} leaning {by:.2}: {:?} {:?} {} yards, pass {}: {c}", got.kick, got.end, got.yards, got.pass);
                    }
                    near.push((ask, c));
                    if c < 60.0 {
                        let mut b = best.lock().unwrap();
                        if b.as_ref().is_none_or(|b| c < b.0) && let Ok(lies) = app.snapshot() {
                            *b = Some((c, got, tape, lies, t as usize, k + 1));
                        }
                        // (The longer it takes the less it has to fit.)
                        if c <= 1.5 + 6.0 * k as f32 / tries as f32 {
                            done.store(true, Relaxed);
                        }
                    }
                }
                // (One of these fields is where it was.)
                fields.lock().unwrap().push((t as usize, app));
            });
        }
    });
    let (c, got, mut tape, lies, on, tries) = best.into_inner().unwrap()?;
    let mut app = fields.into_inner().unwrap().into_iter().find(|x| x.0 == on)?.1;
    app.restore(&lies).ok()?;
    names(&mut app, f, &mut tape, &got, want);
    let play = app.world.query_ref::<&Play>().next().copied()?;
    Some(Found { app, play, tape, off: c.round() as i32, tries })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::league::League;

    /// How many moments, over how long.
    #[derive(Default)]
    struct Seen(u32, f32, f32);
    impl Tape for Seen {
        fn sees(&mut self, w: &mut World, _: &Play) {
            let t = w.resource::<Time>().sim_seconds() as f32;
            (self.0, self.1, self.2) = if self.0 == 0 { (1, 0.0, t) } else { (self.0 + 1, t - self.2, self.2) };
        }
        fn moves(&mut self, _: crate::Id, _: &World, _: &dyn Fn(usize, Vec3, Quat) -> (Vec3, Quat)) {}
    }

    #[test]
    fn a_play_is_staged_again() {
        crate::plug_in();
        let many: usize = std::env::var("MANY").ok().and_then(|v| v.parse().ok()).unwrap_or(2);
        let mut l = League::found(5);
        (0..3).for_each(|_| drop(l.advance_week()));
        let scenes = Path::new(env!("CARGO_MANIFEST_DIR")).join("scenes");
        let id = l.games.iter().find(|g| g.week == l.week).unwrap().id;
        l.lines_up(id);
        let f = Fixture::new(&l, id).unwrap();
        l.simulate(id, None);
        let g = l.game(id).unwrap();
        let snaps = &g.played.as_ref().unwrap().snaps;
        let t = std::time::Instant::now();
        drop(stage(&f, &scenes, 1).unwrap());
        println!("a field in {:?}", t.elapsed());
        let all: Vec<usize> = (0..snaps.len()).filter(|k| ahead::big(&snaps[*k])).take(many).collect();
        for k in all {
            let (s, t) = (snaps[k], std::time::Instant::now());
            println!("{:?} {:?} {} yards from {}, pass {}", s.kick, s.end, s.yards, s.at, s.pass);
            let r = find::<Seen>(&f, &scenes, &before(snaps, k).unwrap(), &s, 90, 4, &AtomicBool::new(false));
            println!("{:?} {:?} {} yards, pass {}: {} in {:?}", s.kick, s.end, s.yards, s.pass, r.as_ref().map_or("never".into(), |r| format!("off {} after {} tries, {:.1} s long", r.off, r.tries, r.tape.1)), t.elapsed());
            if let Some(r) = r {
                // (Two a hundredth and twentieth of a second apart: as long as it really was.)
                assert!(r.tape.0 as f32 > 55.0 * r.tape.1 && r.tape.1 > 2.0 && r.play.phase == OVER);
                let who = f.uids();
                let men: Vec<Uid> = r.app.world.query_ref::<&Athlete>().map(|a| who[wear::club(&r.play, a)][a.which as usize]).collect();
                assert!(men.len() == 22 && men.contains(&s.ball), "whoever had it in the books has it");
                let parts = &r.app.world.resource::<russet_core::grunge::Parts>().0;
                for (a, x) in r.app.world.query_ref::<(&Athlete, &Shape)>() {
                    let d = f.who[wear::club(&r.play, a)].iter().find(|d| d.uid == who[wear::club(&r.play, a)][a.which as usize]).unwrap();
                    assert!(parts[x.hull_index()].name.ends_with(&d.robot()), "in their own unit");
                }
            }
        }
    }
}
