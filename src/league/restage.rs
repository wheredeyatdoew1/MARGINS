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
use crate::flight::Ball;
use crate::play::{FRESH, LIVE, MATCH, OVER, Play, SET};
use crate::seven::YARD;
use crate::traits::*;
use crate::{Athlete, ahead, books, wear};
use glam::{Quat, Vec3};
use russet_core::App;
use russet_core::components::{Rng, Transform};
use russet_core::doll::Limb;
use russet_ecs::Entity;
use std::collections::HashMap;
use std::path::Path;
use std::sync::atomic::{AtomicBool, AtomicU32, Ordering::Relaxed};
use std::sync::{Arc, Mutex};

/// So many moments of a second are kept.
pub const RATE: f32 = 30.0;
/// How long before the snap it begins, and how long after the whistle it ends (s).
pub const BEFORE: f32 = 1.2;
pub const AFTER: f32 = 1.9;
/// Which limb ([`crate::body`]) each bone of a [`crate::unit::Unit`] is.
const LIMB: [usize; 15] = [0, 1, 2, 3, 4, 5, 9, 10, 11, 6, 7, 8, 12, 13, 14];

pub type Places = [(Vec3, Quat); 15];

#[derive(Clone)]
pub struct Moment {
    /// Where each joint is and how it is turned, for everybody in the order of [`Staged::men`].
    pub men: Vec<Places>,
    pub ball: (Vec3, Quat),
    /// Who has it.
    pub has: Option<u8>,
}

/// It is there to be seen.
#[derive(Clone)]
pub struct Staged {
    /// Which club (0 home, 1 away) and who.
    pub men: Vec<(u8, Uid)>,
    pub all: Vec<Moment>,
    /// When it is snapped, when it is thrown or kicked, and when it is over (s).
    pub snap: f32,
    pub thrown: Option<f32>,
    pub over: f32,
    /// Where it begins (x, as on the field), and which way whoever has the ball goes.
    pub line: f32,
    /// How many yards it is off from what it should have been, and how often it was tried.
    pub off: i32,
    pub tries: u32,
}

impl Staged {
    pub fn long(&self) -> f32 {
        self.all.len() as f32 / RATE
    }
    /// How it is `t` seconds after it begins.
    pub fn at(&self, t: f32) -> Option<Moment> {
        let k = (t * RATE).clamp(0.0, self.all.len().saturating_sub(1) as f32);
        let (a, u) = (self.all.get(k as usize)?, k.fract());
        let Some(b) = self.all.get(k as usize + 1) else { return Some(a.clone()) };
        let mid = |a: &(Vec3, Quat), b: &(Vec3, Quat)| (a.0.lerp(b.0, u), a.1.slerp(b.1, u));
        Some(Moment { men: a.men.iter().zip(&b.men).map(|(a, b)| std::array::from_fn(|i| mid(&a[i], &b[i]))).collect(), ball: mid(&a.ball, &b.ball), has: if u < 0.5 { a.has } else { b.has } })
    }
    /// Where whoever did it in the books is among them.
    pub fn who(&self, u: Uid) -> Option<usize> {
        self.men.iter().position(|m| m.1 == u && u != 0)
    }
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

/// Where everybody's limbs are.
fn now(app: &App, men: &[(Entity, Uid, usize)], shapes: &HashMap<u32, Arc<Vec<(Quat, Vec3, Vec3)>>>) -> Option<Moment> {
    let w = &app.world;
    let slot: HashMap<[u32; 2], usize> = men.iter().enumerate().map(|(i, m)| ([m.0.index, m.0.generation], i)).collect();
    let mut out = vec![[(Vec3::ZERO, Quat::IDENTITY); 15]; men.len()];
    for (l, x) in w.query_ref::<(&Limb, &Transform)>() {
        let Some(i) = slot.get(&l.of) else { continue };
        let Some((turn, mid, at)) = shapes.get(&(*i as u32)).and_then(|s| s.get(l.limb as usize)) else { continue };
        let Some(b) = LIMB.iter().position(|k| *k == l.limb as usize) else { continue };
        let r = (x.rot * turn.inverse()).normalize();
        out[*i][b] = (x.pos + r * (*at - *mid), r);
    }
    let ball = w.query_ref::<(&Ball, &Transform)>().next().map(|(_, t)| (t.pos, t.rot))?;
    let has = men.iter().position(|m| w.get::<Athlete>(m.0).is_some_and(|a| a.carries != 0)).map(|k| k as u8);
    Some(Moment { men: out, ball, has })
}

/// One try: what came of it, and what there was to see.
fn once(app: &mut App, f: &Fixture, from: &From, want: &Snap, ask: u32, by: f32, stop: &dyn Fn() -> bool) -> Option<(Snap, Staged)> {
    let (e, mut p) = app.world.query_ref::<(Entity, &Play)>().next().map(|x| (x.0, *x.1))?;
    app.world.insert(e, leans(&f.cast, want, by));
    ahead::then(&mut p, from);
    (p.phase, p.left, p.quarter, p.over, p.runs, p.wants, p.asks, p.picks, p.flag, p.news) = (FRESH, 200.0, from.quarter, 0, 0, ask, 0, 0, 0, 0);
    p.outs = [0; 2];
    app.world.insert(e, p);
    let who = f.uids();
    let mut book = Book::new();
    let count = p.count;
    let (mut men, mut shapes): (Vec<(Entity, Uid, usize)>, HashMap<u32, _>) = (Vec::new(), HashMap::new());
    let mut out = Staged { men: Vec::new(), all: Vec::new(), snap: 0.0, thrown: None, over: 0.0, line: 0.0, off: 0, tries: 0 };
    let (mut got, mut tired) = (None, false);
    let stops = want.kick == Kick::No && matches!(want.end, End::Tackled | End::Out | End::Kept) && want.yards >= 2;
    for n in 0..120 * 45u32 {
        app.frame(app.cfg.frame_ns);
        let p = *app.world.query_ref::<&Play>().next()?;
        if n > 2 && p.count == count && p.phase == FRESH {
            return None;
        }
        let was = out.snap > 0.0;
        if p.phase == LIVE && !was {
            out.snap = out.all.len().max(1) as f32 / RATE;
            out.line = p.line;
        }
        // (Nearly there: from here on they are to be brought down. And too far is too far.)
        if p.phase == LIVE && stops && let Some((e, x)) = app.world.query_ref::<(Entity, &Athlete, &Transform)>().find(|a| a.1.carries != 0 && a.1.team == 0 && a.1.throws < 0.0).map(|a| (a.0, (a.2.pos.x - p.line) / YARD)) {
            let left = want.yards as f32 - x;
            if left < -5.0 && x > 0.0 {
                return Some((Snap { yards: 99, ..*want }, out));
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
        if book.look(&app.world, &p, &who) {
            got = book.snaps.last().copied();
            out.over = out.all.len() as f32 / RATE;
            // (No need to see the end of what isn't wanted.)
            if got.is_none_or(|g| apart(&g, want) >= 60.0) {
                return Some((got?, out));
            }
        }
        if p.phase == LIVE && out.thrown.is_none() && (p.passed != 0 || p.struck != 0) {
            out.thrown = Some(out.all.len() as f32 / RATE);
        }
        if n % 4 != 0 || !(p.phase == SET || p.phase == LIVE || p.phase == OVER && got.is_some()) {
            continue;
        }
        if stop() {
            return None;
        }
        if men.len() != 22 {
            let parts = &app.world.resource::<russet_core::grunge::Parts>().0;
            men.clear();
            for (e, a, m) in app.world.query_ref::<(Entity, &Athlete, &russet_core::rigid::Shape)>() {
                let side = wear::club(&p, a);
                let Some(d) = parts.get(m.hull_index()).and_then(|p| p.doll.as_ref()) else { continue };
                shapes.insert(men.len() as u32, Arc::new(d.limbs.iter().map(|l| (l.turn, l.mid, l.at)).collect()));
                men.push((e, who[side].get(a.which as usize).copied().unwrap_or(0), side));
            }
            if men.len() != 22 {
                continue;
            }
        }
        out.all.push(now(app, &men, &shapes)?);
        if p.phase == SET && out.all.len() as f32 > BEFORE * RATE {
            out.all.remove(0);
        }
        if got.is_some() && out.all.len() as f32 / RATE > out.over + AFTER {
            break;
        }
    }
    out.men = men.iter().map(|m| (m.2 as u8, m.1)).collect();
    Some((got?, out))
}

/// Whoever did it there takes the name of whoever did it in the books.
fn names(s: &mut Staged, got: &Snap, want: &Snap) {
    let mut done: Vec<Uid> = Vec::new();
    for (a, b) in [(got.ball, want.ball), (got.passer, want.passer), (got.other, want.other), (got.stop, want.stop)] {
        if b == 0 || done.contains(&b) {
            continue;
        }
        let Some(i) = s.who(a) else { continue };
        match s.who(b) {
            Some(j) if s.men[i].0 == s.men[j].0 => (s.men[i].1, s.men[j].1) = (b, a),
            Some(_) => continue,
            None => s.men[i].1 = b,
        }
        done.push(b);
    }
}

/// Tries it until it comes to the same, on so many threads at once. Nothing: it never did in so many tries.
pub fn find(f: &Fixture, scenes: &Path, from: &From, want: &Snap, tries: u32, threads: usize, gone: &AtomicBool) -> Option<Staged> {
    let (n, done) = (AtomicU32::new(0), AtomicBool::new(false));
    let best: Mutex<Option<(f32, Snap, Staged)>> = Mutex::new(None);
    // (Hands of their own: a game that is on meanwhile never waits for them.)
    let pool = rayon::ThreadPoolBuilder::new().num_threads(threads.max(1)).thread_name(|i| format!("again{i}")).build().ok()?;
    pool.scope(|s| {
        for t in 0..threads.max(1) as u64 {
            let (n, done, best) = (&n, &done, &best);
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
                        return;
                    }
                    let ask = near.iter().min_by(|a, b| a.1.total_cmp(&b.1)).filter(|x| x.1 < 60.0 && rng.f32() < 0.6).map_or_else(|| list[(rng.next_u64() % list.len() as u64) as usize], |x| x.0);
                    let by = (0.45 + 0.55 * k as f32 / (0.4 * tries as f32).max(1.0)).min(1.0);
                    let stop = || done.load(Relaxed) || gone.load(Relaxed);
                    let Some((got, mut out)) = once(&mut app, f, from, want, ask, by, &stop) else { continue };
                    let c = apart(&got, want);
                    if std::env::var_os("MARGINS_TRIES").is_some() {
                        println!("  {k}: play {ask} leaning {by:.2}: {:?} {:?} {} yards, pass {}: {c}", got.kick, got.end, got.yards, got.pass);
                    }
                    near.push((ask, c));
                    if c < 60.0 {
                        (out.off, out.tries) = (c.round() as i32, k + 1);
                        let mut b = best.lock().unwrap();
                        if b.as_ref().is_none_or(|b| c < b.0) {
                            *b = Some((c, got, out));
                        }
                        // (The longer it takes the less it has to fit.)
                        if c <= 1.5 + 6.0 * k as f32 / tries as f32 {
                            done.store(true, Relaxed);
                        }
                    }
                }
            });
        }
    });
    let (_, got, mut out) = best.into_inner().unwrap()?;
    names(&mut out, &got, want);
    Some(out)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::league::League;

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
            let r = find(&f, &scenes, &before(snaps, k).unwrap(), &s, 90, 4, &AtomicBool::new(false));
            println!("{:?} {:?} {} yards, pass {}: {} in {:?}", s.kick, s.end, s.yards, s.pass, r.as_ref().map_or("never".into(), |r| format!("off {} after {} tries, {:.1} s long", r.off, r.tries, r.long())), t.elapsed());
            if let Some(r) = r {
                assert!(r.men.len() == 22 && r.all.iter().all(|m| m.men.len() == 22) && r.snap > 0.3 && r.over > r.snap);
                assert!(r.who(s.ball).is_some());
            }
        }
    }
}
