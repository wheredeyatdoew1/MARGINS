//! A play that was only worked out, on the screen: while a few threads look for a try that ends the same way
//! ([`margins::league::restage`]), everybody who was in it is made; then it is shown from the stands, and its end once more
//! from near by.

use crate::kit::{self, BONE, DIM, Face, INK, LIT, Out, RED, center, mid, plate, rect, see, wide};
use crate::stand::{self, Bot, Slot, key, lamp, spot};
use glam::Vec3;
use margins::arena::{self, Arena};
use margins::league::League;
use margins::league::fixture::{Dressed, Fixture};
use margins::league::people::Uid;
use margins::league::record::{End, Kick, Snap};
use margins::league::restage::{self, Moment, RATE, Staged};
use margins::league::sim::From;
use margins::play::WIDE;
use margins::stage::CLUBS;
use russet_render::inset::{Piece, Real};
use russet_render::{Inset, Renderer, View};
use std::path::PathBuf;
use std::sync::atomic::{AtomicBool, Ordering::Relaxed};
use std::sync::mpsc::{Receiver, TryRecvError, channel};
use std::sync::Arc;

/// Which play, and everything that is needed for it.
#[derive(Clone)]
pub struct Ask {
    f: Arc<Fixture>,
    from: From,
    pub want: Snap,
    /// What it was, in words.
    pub says: String,
    /// Whoever isn't with them any longer.
    gone: Vec<Dressed>,
}

impl Ask {
    /// The play with this number of a game, if that is anything to look at.
    pub fn of(l: &League, game: u32, number: usize, says: String) -> Option<Ask> {
        let snaps: &[Snap] = match l.on_air(game) { Some(a) => a.told(), None => &l.game(game)?.played.as_ref()?.snaps };
        let want = *snaps.get(number)?;
        if !seen(&want) {
            return None;
        }
        let f = Fixture::new(l, game)?;
        let gone = [(want.ball, want.side), (want.passer, want.side), (want.stop, 1 - want.side.min(1)), (want.other, 1 - want.side.min(1))].into_iter().filter(|(u, _)| *u != 0 && !f.who.iter().flatten().any(|d| d.uid == *u)).map(|(u, side)| {
            Dressed { club: f.clubs[side.min(1) as usize] as u8, ..Dressed::of(l, u) }
        }).collect();
        Some(Ask { from: restage::before(snaps, number)?, want, says, gone, f: Arc::new(f) })
    }
    /// One that has just been heard of.
    pub fn about(l: &League, game: u32, s: &Snap) -> Option<Ask> {
        let plays = match l.on_air(game) { Some(a) => a.told(), None => &l.game(game)?.played.as_ref()?.snaps };
        let k = plays.iter().rposition(|x| (x.quarter, x.left, x.end, x.ball) == (s.quarter, s.left, s.end, s.ball))?;
        Ask::of(l, game, k, crate::office::tells(l, s))
    }
    fn who(&self, u: Uid) -> Option<&Dressed> {
        self.f.who.iter().flatten().chain(&self.gone).find(|d| d.uid == u)
    }
}

/// Whether a play can be staged again: a flag stops it before it is anything.
pub fn seen(s: &Snap) -> bool {
    s.end != End::Flag
}

/// How often it is tried at the most, and on how many threads: all there are while nothing else goes on, a few during a game.
const TRIES: u32 = 220;
fn threads(alone: bool) -> usize {
    let n = std::thread::available_parallelism().map_or(4, |n| n.get());
    if alone { n.saturating_sub(2).clamp(2, 10) } else { (n / 4).clamp(1, 3) }
}

/// What is on the screen of it: all of it from the stands; its end from near by.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Shot {
    Stands,
    Near,
}

type Coming = Receiver<Option<Staged>>;

#[derive(Default)]
pub struct Recap {
    pub ask: Option<Ask>,
    coming: Option<(Arc<AtomicBool>, Coming)>,
    staged: Option<Staged>,
    /// It couldn't be done.
    pub fails: bool,
    units: Vec<Slot<Bot>>,
    field: Slot<Arena>,
    /// Since it was asked for, and how far it has come on the screen (s).
    waits: f32,
    t: f32,
    /// From where the eye looks at each moment: made once.
    way: Vec<(Vec3, Vec3, f32)>,
    /// And whom it goes with from near by.
    path: Vec<Vec3>,
    near: (f32, f32),
    pub runs: bool,
}

impl Recap {
    /// Looks for this one. `alone`: nothing else goes on that needs the computer.
    pub fn asks(&mut self, a: Ask, scenes: PathBuf, alone: bool) {
        self.ends();
        let (stop, (to, coming)) = (Arc::new(AtomicBool::new(false)), channel());
        let (b, s) = (a.clone(), stop.clone());
        std::thread::spawn(move || {
            // (One at a time: whoever goes from one to the next waits until the last one has let go of its fields.)
            static ONE: std::sync::Mutex<()> = std::sync::Mutex::new(());
            let _one = ONE.lock().unwrap_or_else(|e| e.into_inner());
            if !s.load(Relaxed) {
                let _ = to.send(restage::find(&b.f, &scenes, &b.from, &b.want, TRIES, threads(alone), &s));
            }
        });
        self.coming = Some((stop, coming));
        (self.ask, self.fails, self.waits, self.t, self.runs) = (Some(a), false, 0.0, 0.0, false);
    }
    /// Nobody wants it any longer.
    pub fn ends(&mut self) {
        if let Some((s, _)) = self.coming.take() {
            s.store(true, Relaxed);
        }
        (self.ask, self.staged, self.runs, self.fails) = (None, None, false, false);
    }
    pub fn there(&self) -> bool {
        self.staged.is_some() && self.field.there() && self.units.len() == 22 && self.units.iter().all(|u| u.settled())
    }
    pub fn long(&self) -> f32 {
        self.staged.as_ref().map_or(0.0, |s| s.long() + (self.near.1 - self.near.0) * 2.2)
    }
    /// How much of it is done (0 to 1), as far as anybody can tell.
    pub fn done(&self) -> f32 {
        let units = self.units.iter().filter(|u| u.asked() != 0 && u.there()).count() as f32 / 22.0;
        if self.staged.is_some() { 0.75 + 0.25 * units } else { 0.75 * (1.0 - (-self.waits / 9.0).exp()) }
    }

    /// Takes in what is there, no more than one thing at a time: a game that is on meanwhile goes on evenly.
    pub fn take_one(&mut self, r: &mut Renderer) {
        self.hears(false);
        if !self.field.take(r, false) {
            let _ = self.units.iter_mut().any(|u| u.take(r, false));
        }
    }
    /// The same at once. `all`: waits for it.
    pub fn take(&mut self, r: &mut Renderer, all: bool) {
        self.hears(all);
        self.field.take(r, all);
        for u in &mut self.units {
            u.take(r, all);
        }
    }
    /// Whether a try has come to it by now.
    fn hears(&mut self, all: bool) {
        if let Some((_, c)) = &self.coming {
            let got = if all { c.recv().map_err(|_| TryRecvError::Disconnected) } else { c.try_recv() };
            match got {
                Ok(s) => {
                    (self.fails, self.coming) = (s.is_none(), None);
                    self.staged = s;
                    self.stands();
                }
                Err(TryRecvError::Disconnected) => (self.fails, self.coming) = (true, None),
                Err(TryRecvError::Empty) => {}
            }
        }
    }

    /// It is known who was there: they are made, and the eye finds its way.
    fn stands(&mut self) {
        let (Some(s), Some(a)) = (&self.staged, &self.ask) else { return };
        self.units.resize_with(22, Slot::default);
        for (slot, (side, u)) in self.units.iter_mut().zip(&s.men) {
            let Some(d) = a.who(*u) else { continue };
            let (spec, paint, tag, worn) = (d.spec, d.paint.clone(), d.tag.clone(), stand::steps(&d.worn));
            slot.ask(key((&spec, &paint, &tag, side)), move || stand::bot_worn(spec, &paint, tag, 0.006, worn));
        }
        let [home, away] = a.f.clubs.map(|c| c as usize);
        self.field.ask(key((home, away, CLUBS[home].color, CLUBS[home].second, &CLUBS[home].name, CLUBS[away].color)), move || { let (s, m) = arena::build(home, away); (m, s) });
        // What it is about at each moment: whoever has the ball, or the ball.
        let about: Vec<Vec3> = s.all.iter().map(|m| m.has.and_then(|k| m.men.get(k as usize)).map_or(m.ball.0, |p| p[0].0)).collect();
        let soft = |v: &[Vec3], by: f32| {
            let mut out = v.to_vec();
            (1..out.len()).for_each(|i| out[i] = out[i - 1].lerp(out[i], by));
            (0..out.len().saturating_sub(1)).rev().for_each(|i| out[i] = out[i + 1].lerp(out[i], by));
            out
        };
        let (mid, wide) = (soft(&about, 0.055), soft(&s.all.iter().map(|m| {
            // (How far apart everybody is, lengthwise.)
            let c = m.ball.0;
            let d = m.men.iter().map(|p| (p[0].0 - c).length()).fold(0.0f32, |a, d| a.max(d.min(17.0)));
            Vec3::new(d, 0.0, 0.0)
        }).collect::<Vec<_>>(), 0.03));
        // (From near by it goes with whoever has it in the end, or was to have it.)
        let ends = ((s.over * RATE) as usize).min(s.all.len().saturating_sub(1));
        let who = (0..=ends).rev().find_map(|k| s.all[k].has.map(|h| h as usize)).filter(|k| !matches!(a.want.end, End::Incomplete | End::Dropped | End::Wide) || Some(*k) != s.who(a.want.passer)).or_else(|| s.who(a.want.ball));
        let theirs: Vec<Vec3> = s.all.iter().zip(&about).map(|(m, b)| who.and_then(|k| m.men.get(k)).map_or(*b, |p| p[0].0)).collect();
        self.path = soft(&theirs, 0.20);
        self.way = mid.iter().zip(&wide).map(|(p, w)| {
            let to = Vec3::new(p.x + 1.5, 1.1, p.z * 0.75);
            let eye = Vec3::new((p.x * 0.90).clamp(-48.0, 48.0), 15.0, WIDE + 19.0);
            (eye, to, 15.5 + 0.75 * w.x)
        }).collect();
        // Once more: from a moment before it is thrown or whoever it was gets through, to the end.
        let last = s.over;
        let from = match s.thrown { Some(t) => (t + 0.25).max(last - 2.8), None => last - 2.4 };
        self.near = (from.clamp(s.snap, last), (last + 0.45).min(s.long()));
    }

    pub fn begins(&mut self) {
        (self.t, self.runs) = (0.0, true);
    }
    /// As a cutaway: straight to the snap, and its end once more only if it is worth it.
    pub fn cuts_in(&mut self) {
        let from = self.staged.as_ref().map_or(0.0, |s| (s.snap - 0.8).max(0.0));
        if self.ask.as_ref().is_some_and(|a| a.want.weight() < 3) {
            self.near.1 = self.near.0;
        }
        self.jump(from);
    }
    /// How long ago it was asked for (s).
    pub fn waited(&self) -> f32 {
        self.waits
    }
    pub fn jump(&mut self, t: f32) {
        (self.t, self.runs) = (t, true);
    }
    pub fn step(&mut self, dt: f32) {
        self.waits += dt;
        if self.runs {
            self.t += dt;
        }
    }
    pub fn over(&self) -> bool {
        self.runs && self.t >= self.long()
    }

    /// Which moment that is, seen how.
    fn now(&self) -> Option<(Moment, Shot, f32)> {
        let s = self.staged.as_ref()?;
        let long = s.long();
        if self.t < long {
            return Some((s.at(self.t)?, Shot::Stands, self.t));
        }
        let t = (self.near.0 + (self.t - long) / 2.2).min(self.near.1);
        Some((s.at(t)?, Shot::Near, t))
    }

    fn eye(&self, m: &Moment, shot: Shot, t: f32) -> View {
        match shot {
            Shot::Stands => {
                let (eye, target, fov_y_deg) = self.way.get((t * RATE) as usize).or(self.way.last()).copied().unwrap_or((Vec3::new(0.0, 15.0, WIDE + 19.0), Vec3::ZERO, 24.0));
                View { eye, target, fov_y_deg, near: 1.0, far: 260.0 }
            }
            Shot::Near => {
                let at = m.has.and_then(|k| m.men.get(k as usize)).map_or(m.ball.0, |p| p[0].0);
                // (Somebody with a camera who runs along, ahead of them and on the nearer side.)
                let u = ((t - self.near.0) / (self.near.1 - self.near.0).max(0.1)).clamp(0.0, 1.0);
                let k = (t * RATE).min(self.path.len().saturating_sub(1) as f32);
                let to = self.path.get(k as usize).zip(self.path.get(k as usize + 1).or(self.path.last())).map_or(at, |(a, b)| a.lerp(*b, k.fract()));
                let side = if to.z > 12.0 { -1.0 } else { 1.0 };
                let eye = Vec3::new(to.x + 4.6 - 2.0 * u, 1.35, to.z + side * (6.6 - 1.2 * u));
                View { eye, target: Vec3::new(to.x, (0.55 + 0.5 * to.y).clamp(0.7, 1.9), to.z), fov_y_deg: 31.0, near: 0.2, far: 260.0 }
            }
        }
    }

    pub fn picture(&self, size: (f32, f32)) -> Option<Inset> {
        if !self.there() {
            return None;
        }
        let (m, shot, t) = self.now()?;
        let view = self.eye(&m, shot, t);
        let (model, a) = self.field.get()?;
        let mut pieces: Vec<Piece> = a.pieces(model, m.ball).to_vec();
        for (u, p) in self.units.iter().zip(&m.men) {
            if let Some((k, b)) = u.get() {
                pieces.extend(b.unit.pieces(k, p));
            }
        }
        let mut i = stand::lit([size.0, size.1], view, [10, 12, 22], pieces);
        i.fine = if shot == Shot::Stands { 1.5 } else { i.fine };
        i.key = Vec3::new(0.30, 0.86, 0.42).normalize();
        i.rim = Vec3::new(-0.45, 0.70, -0.56).normalize();
        let about = Vec3::new(view.target.x, 0.6, view.target.z);
        let high = |x: f32, z: f32| spot(Vec3::new(x, 27.0, z), about, 50.0, 95.0, [226, 236, 255], 330.0);
        i.real = Some(Real {
            key: [1.25, 1.30, 1.42],
            sky: [0.25, 0.29, 0.46],
            ground: [0.08, 0.11, 0.10],
            rim: [0.50, 0.55, 0.70],
            soft: 0.05,
            haze: [0.030, 0.038, 0.066],
            thick: 0.0038,
            beams: 0.0,
            lamps: [high(-44.0, -42.0), high(44.0, -42.0), lamp(Vec3::new(0.0, 10.0, -33.0), 30.0, a.color, 9.0), Default::default()],
            ..stand::real(about, if shot == Shot::Stands { 21.0 } else { 9.0 })
        });
        Some(i)
    }

    /// Whose game that is, how it stands, and what this is. `here`: in the middle of another one.
    pub fn over_it(&self, size: (f32, f32), k: f32, here: bool, out: &mut Out) {
        let Some(a) = &self.ask else { return };
        let (w, h) = size;
        let show = if here { 1.0 } else { (self.t / 0.35).clamp(0.0, 1.0) };
        let s = &a.want;
        let (x, y, high) = (w * 0.5, 34.0 * k, 46.0 * k);
        let names = a.f.clubs.map(|c| &CLUBS[c as usize]);
        // (As it stands until it is over, then as it stands after it.)
        let score = if self.staged.as_ref().is_some_and(|g| self.t < g.over) { a.from.score } else { s.score };
        let one = 250.0 * k;
        for (side, sign) in [(1usize, -1.0f32), (0, 1.0)] {
            let c = names[side];
            let left = if sign < 0.0 { x - 70.0 * k - one } else { x + 70.0 * k };
            rect(out, left, y, one, high, see(c.color, show));
            let ink = if c.color.iter().zip([0.30, 0.59, 0.11]).map(|(c, w)| *c as f32 * w).sum::<f32>() > 140.0 { INK } else { [255; 3] };
            let t = kit::fit(Face::Big.at(22.0 * k), &c.name.to_uppercase(), one - 120.0 * k);
            kit::logo(out, a.f.clubs[side] as u8, left + 30.0 * k, y + high * 0.5, 38.0 * k, show);
            mid(out, t, &c.name.to_uppercase(), left + 58.0 * k, y + high * 0.5, see(ink, show));
            let n = score[side].to_string();
            kit::right(out, Face::Big.at(28.0 * k), &n, left + one - 14.0 * k, y + high * 0.5, see(ink, show));
        }
        rect(out, x - 70.0 * k, y, 140.0 * k, high, see(INK, 0.94 * show));
        center(out, Face::Bold.at(13.0 * k), &format!("Q{} {}:{:02}", s.quarter, s.left.max(0.0) as u32 / 60, s.left.max(0.0) as u32 % 60), x, y + 15.0 * k, see(LIT, show));
        let down = match s.kick { Kick::No => format!("{} & {}", ["1ST", "2ND", "3RD", "4TH"][(s.down.clamp(1, 4) - 1) as usize], s.togo.max(1)), Kick::Punt => "PUNT".into(), Kick::Goal => "FIELD GOAL".into(), Kick::Point | Kick::Two => "EXTRA POINT".into(), _ => "KICKOFF".into() };
        center(out, Face::Mono.at(11.0 * k), &down, x, y + 32.0 * k, see(DIM, show));
        if here {
            let word = "HIGHLIGHT FROM ANOTHER GAME";
            let t = Face::Bold.at(12.0 * k);
            let long = wide(t, word) + 44.0 * k;
            rect(out, x - long * 0.5, y + high + 8.0 * k, long, 26.0 * k, see(RED, show));
            center(out, t, word, x, y + high + 21.0 * k, see([255; 3], show));
        }
        // What it was, once it is clear.
        if self.staged.as_ref().is_some_and(|g| self.t > g.over - 0.3) {
            let t = kit::fit(Face::Bold.at(19.0 * k), &a.says, w * 0.72);
            let long = wide(t, &a.says) + 60.0 * k;
            let y = h - if here { 128.0 } else { 190.0 } * k;
            plate(out, x - long * 0.5, y, long, 54.0 * k, k, 1.0);
            center(out, t, &a.says, x, y + 27.0 * k, see(BONE, 1.0));
        }
        if self.t >= self.staged.as_ref().map_or(f32::MAX, |g| g.long()) {
            mid(out, Face::Bold.at(13.0 * k), "REPLAY", 40.0 * k, 46.0 * k, see(LIT, 1.0));
        }
    }
}
