//! A play that was only worked out, on the screen: while a few threads look for a try that ends the same way
//! ([`margins::league::restage`]), the field it happened on gets its stadium, its light and its crowd; then it is shown as any
//! replay of a game is that somebody watched.

use crate::kit::{self, BONE, DIM, Face, INK, LIT, Out, RED, center, mid, plate, rect, see, wide};
use crate::replay::Replay;
use crate::steps::Steps;
use margins::league::League;
use margins::league::fixture::Fixture;
use margins::league::record::{End, Kick, Snap};
use margins::league::restage;
use margins::league::sim::From;
use margins::play::Play;
use margins::stage::CLUBS;
use russet_core::App;
use russet_ecs::Entity;
use russet_render::{Kept, Renderer, View};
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
    /// What time it was there (hours).
    clock: f32,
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
        let clock = crate::light::during(crate::light::kickoff(l, game), want.quarter as u32, want.left, l.rules.minutes as f32 * 60.0);
        Some(Ask { from: restage::before(snaps, number)?, want, says, clock, f: Arc::new(f) })
    }
    /// One that has just been heard of.
    pub fn about(l: &League, game: u32, s: &Snap) -> Option<Ask> {
        let plays = match l.on_air(game) { Some(a) => a.told(), None => &l.game(game)?.played.as_ref()?.snaps };
        let k = plays.iter().rposition(|x| (x.quarter, x.left, x.end, x.ball) == (s.quarter, s.left, s.end, s.ball))?;
        Ask::of(l, game, k, crate::office::tells(l, s))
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

/// The play as it lies on a field of its own, with everything that stands round a real one.
pub struct Ready {
    pub app: App,
    pub seat: Entity,
    play: Play,
    /// All of it, and how much of that has been shown.
    tape: Replay,
    pub replay: Replay,
    pub steps: Steps,
}

type Coming = Receiver<Option<Box<Ready>>>;

#[derive(Default)]
pub struct Recap {
    pub ask: Option<Ask>,
    coming: Option<(Arc<AtomicBool>, Coming)>,
    pub ready: Option<Box<Ready>>,
    /// What the renderer keeps of that field, and how much of it is still missing.
    pub kept: Option<Kept>,
    left: Option<usize>,
    /// It couldn't be done.
    pub fails: bool,
    /// Since it was asked for, and since it came on the screen (s).
    waits: f32,
    t: f32,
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
            if s.load(Relaxed) {
                return;
            }
            let _ = to.send(restage::find::<crate::replay::Kept>(&b.f, &scenes, &b.from, &b.want, TRIES, threads(alone), &s).and_then(|f| {
                let (mut app, play) = (f.app, f.play);
                let seat = app.world.query_ref::<(Entity, &Play)>().next()?.0;
                // (Everything that stands round a match that somebody plays.)
                margins::unit::reads(&scenes);
                crate::bowl::rise(&mut app, b.f.clubs);
                crate::light::falls(&mut app.world, b.clock);
                crate::sideline::come(&mut app.world, Some(&b.f));
                Some(Box::new(Ready { app, seat, play, tape: f.tape.replay, replay: Replay::default(), steps: Steps::new() }))
            }));
        });
        self.coming = Some((stop, coming));
        (self.ask, self.fails, self.waits, self.t, self.runs, self.left) = (Some(a), false, 0.0, 0.0, false, None);
    }
    /// Nobody wants it any longer.
    pub fn ends(&mut self) {
        if let Some((s, _)) = self.coming.take() {
            s.store(true, Relaxed);
        }
        // (A whole field takes a moment to be taken down.)
        if let Some(r) = self.ready.take() {
            std::thread::spawn(move || drop(r));
        }
        (self.ask, self.kept, self.left, self.runs, self.fails) = (None, None, None, false, false);
    }
    pub fn there(&self) -> bool {
        self.left == Some(0)
    }
    /// How long it takes to be shown (s): its last moments go slowly.
    pub fn long(&self) -> f32 {
        if self.runs { self.ready.as_ref().map_or(0.0, |r| r.replay.lasts()) } else { 10.0 }
    }
    /// How much of it is done (0 to 1), as far as anybody can tell.
    pub fn done(&self) -> f32 {
        match (&self.ready, self.left) {
            (Some(_), Some(n)) => 0.80 + 0.20 / (1.0 + n as f32 / 40.0),
            (Some(_), None) => 0.80,
            _ => 0.80 * (1.0 - (-self.waits / 9.0).exp()),
        }
    }

    /// Takes in what is there by now, and has the renderer make some more of it beside what is on the screen. `all`: waits for
    /// all of it.
    pub fn take(&mut self, r: &mut Renderer, all: bool) {
        if let Some((_, c)) = &self.coming {
            let got = if all { c.recv().map_err(|_| TryRecvError::Disconnected) } else { c.try_recv() };
            match got {
                Ok(s) => (self.fails, self.coming, self.ready) = (s.is_none(), None, s),
                Err(TryRecvError::Disconnected) => (self.fails, self.coming) = (true, None),
                Err(TryRecvError::Empty) => {}
            }
        }
        let Some(f) = self.ready.as_ref().filter(|_| !self.runs) else { return };
        let k = self.kept.get_or_insert_with(|| r.keep());
        let room = r.memory().limit / 5;
        if all {
            r.prepare_all(k, &f.app.world, room);
        }
        self.left = Some(r.prepare(k, &f.app.world, room));
    }

    pub fn begins(&mut self) {
        let Some(r) = &mut self.ready else { return };
        r.replay = r.tape.kept_so();
        self.runs = r.replay.starts(&r.app.world, &r.play);
        (self.t, self.fails) = (0.0, !self.runs);
    }
    /// How long ago it was asked for (s).
    pub fn waited(&self) -> f32 {
        self.waits
    }
    /// So far into it (s of the play; for pictures).
    pub fn jump(&mut self, t: f32) {
        if !self.runs {
            self.begins();
        }
        if let Some(r) = &mut self.ready {
            let from = r.replay.from;
            r.replay.seek((from + t).min(r.replay.to - 0.1));
        }
    }
    pub fn step(&mut self, dt: f32) {
        self.waits += dt;
        if self.runs {
            self.t += dt;
        }
    }
    /// How much of `dt` it goes on by: none at its end, where its last picture stays.
    pub fn goes(&self, dt: f32) -> f32 {
        if self.over() { 0.0 } else { dt }
    }
    pub fn over(&self) -> bool {
        self.runs && self.ready.as_ref().is_none_or(|r| r.replay.at() >= r.replay.to - 0.15)
    }
    /// How long it is until the whistle (s of the play; below 0: since).
    fn whistle(&self) -> f32 {
        self.ready.as_ref().and_then(|r| Some(r.replay.marks.last()?.t - r.replay.at())).unwrap_or(0.0)
    }
    /// A picture of it with `draws`, which gets the renderer with this field on it.
    pub fn draw<T>(&mut self, r: &mut Renderer, dt: f32, draws: impl FnOnce(&mut Renderer, &mut App, &View) -> T) -> Option<T> {
        let dt = self.goes(dt);
        let (f, k) = (self.ready.as_mut().filter(|_| self.runs)?, self.kept.as_mut()?);
        let view = f.replay.show(&mut f.app.world, dt, false)?;
        r.trade(k);
        let out = draws(r, &mut f.app, &view);
        r.trade(k);
        Some(out)
    }

    /// Whose game that is, how it stands, and what this is. `here`: in the middle of another one.
    pub fn over_it(&self, size: (f32, f32), k: f32, here: bool, out: &mut Out) {
        let Some(a) = &self.ask else { return };
        let (w, h) = size;
        let show = if here { 1.0 } else { (self.t / 0.35).clamp(0.0, 1.0) };
        let left = self.whistle();
        let s = &a.want;
        let (x, y, high) = (w * 0.5, 34.0 * k, 46.0 * k);
        let names = a.f.clubs.map(|c| &CLUBS[c as usize]);
        // (As it stands until it is over, then as it stands after it.)
        let score = if left > 0.0 { a.from.score } else { s.score };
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
        if left < 0.3 {
            let t = kit::fit(Face::Bold.at(19.0 * k), &a.says, w * 0.72);
            let long = wide(t, &a.says) + 60.0 * k;
            let y = h - if here { 128.0 } else { 190.0 } * k;
            plate(out, x - long * 0.5, y, long, 54.0 * k, k, 1.0);
            center(out, t, &a.says, x, y + 27.0 * k, see(BONE, 1.0));
        }
    }
}
