//! A game of a league while it is really played: who is on the field, the book somebody keeps of it, and what everybody
//! writes on their phones meanwhile.

use crate::kit::{BONE, DIM, Face, INK, LIT, Out, fine, fit, mid, rect, right, see, wrap};
use margins::league::League;
use margins::league::book::Book;
use margins::league::crowd::{self, APART, Post};
use margins::league::fixture::Fixture;
use margins::kicks;
use margins::league::people::Uid;
use margins::league::record::Kick;
use margins::league::sim;
use margins::play::Play;
use margins::seven::YARD;
use russet_ecs::World;
use std::collections::{HashMap, VecDeque};

/// How long a post stays, and how many are there at once.
const STAYS: f32 = 7.0;
const SHOWN: usize = 6;

/// What people write, one after the other: a quiet play brings nothing, a touchdown everybody.
#[derive(Default)]
pub struct Phones {
    waiting: VecDeque<Post>,
    shown: VecDeque<(Post, f32)>,
    next: f32,
}

impl Phones {
    pub fn hear(&mut self, all: Vec<Post>) {
        if self.waiting.is_empty() {
            // (Somebody has to type it first.)
            self.next = self.next.max(0.5);
        }
        self.waiting.extend(all);
    }

    pub fn step(&mut self, dt: f32) {
        self.shown.iter_mut().for_each(|s| s.1 += dt);
        while self.shown.front().is_some_and(|s| s.1 > STAYS) {
            self.shown.pop_front();
        }
        self.next = (self.next - dt).max(0.0);
        if self.next <= 0.0 && let Some(p) = self.waiting.pop_front() {
            self.shown.push_back((p, 0.0));
            if self.shown.len() > SHOWN {
                self.shown.pop_front();
            }
            self.next = APART;
        }
    }

    /// Down the right edge (`end`) from `top` on (pixels), the newest first.
    pub fn draw(&self, out: &mut Out, end: f32, top: f32, k: f32) {
        let w = 372.0 * k;
        let x = end - 28.0 * k - w;
        let mut y = top;
        if !self.shown.is_empty() {
            let a = (self.shown.back().map_or(9.0, |s| STAYS - s.1) / 0.6).clamp(0.0, 1.0);
            right(out, Face::Mono.at(10.0 * k), "LIVE", x + w, y + 6.0 * k, see(DIM, a));
            rect(out, x, y + 14.0 * k, w, fine(k), see(DIM, 0.6 * a));
            y += 20.0 * k;
        }
        for (p, age) in self.shown.iter().rev() {
            let t = Face::Mono.at(12.0 * k);
            let lines = wrap(t, &p.text, w - 34.0 * k);
            let h = (32.0 + 18.0 * lines.len() as f32) * k;
            // (The newest pushes the others down.)
            let come = (age / 0.16).min(1.0);
            let a = come * ((STAYS - age) / 0.6).clamp(0.0, 1.0);
            let x = x + (1.0 - come) * 40.0 * k;
            rect(out, x, y, w, h, see(INK, 0.80 * a));
            rect(out, x + w - 4.0 * k, y, 4.0 * k, h, see(if *age < 0.4 { LIT } else { DIM }, a));
            mid(out, fit(Face::Bold.at(11.0 * k), p.handle, w), p.handle, x + 16.0 * k, y + 14.0 * k, see(LIT, a));
            for (i, l) in lines.iter().enumerate() {
                mid(out, t, l, x + 16.0 * k, y + (32.0 + 18.0 * i as f32) * k, see(BONE, a));
            }
            y += (h + 5.0 * k) * come;
        }
    }
}

pub struct Night {
    pub f: Fixture,
    pub book: Book,
    pub phones: Phones,
    /// Where it stood when somebody left it; nothing, if it was over.
    pub rest: Option<sim::From>,
    who: [Vec<Uid>; 2],
    paused: u32,
}

impl Night {
    pub fn new(f: Fixture) -> Night {
        Night { who: f.uids(), f, book: Book::new(), phones: Phones::default(), rest: None, paused: 0 }
    }

    pub fn who(&self) -> &[Vec<Uid>; 2] {
        &self.who
    }

    /// The names on the cards, by robot.
    pub fn names(&self) -> HashMap<String, String> {
        self.f.who.iter().flatten().map(|d| (d.robot(), d.name.clone())).collect()
    }

    /// The same with their first names too.
    pub fn full(&self) -> HashMap<String, String> {
        self.f.who.iter().flatten().map(|d| (d.robot(), d.full.clone())).collect()
    }

    /// Looks at it once a frame.
    pub fn look(&mut self, w: &World, p: &Play, l: Option<&League>) {
        let wrote = self.book.look(w, p, &self.who);
        self.writes(wrote, p, l);
    }

    /// A play that nobody saw ([`margins::ahead`]).
    pub fn adds(&mut self, s: margins::league::record::Snap, p: &Play, l: Option<&League>) {
        self.book.adds(s);
        self.writes(true, p, l);
    }

    fn writes(&mut self, wrote: bool, p: &Play, l: Option<&League>) {
        let Some(l) = l else { return };
        let clubs = self.f.clubs.map(|c| c as u8);
        if wrote && let Some(s) = self.book.snaps.last() {
            self.phones.hear(crowd::heard(l, self.f.game, clubs, self.book.snaps.len() - 1, s));
        }
        // At the half, and when it is over.
        let now = if p.over != 0 { 2 } else { (p.quarter >= 3) as u32 };
        if now > self.paused && !self.book.snaps.is_empty() {
            self.paused = now;
            self.phones.hear(crowd::rests(self.f.game, clubs, p.score, now == 2));
        }
    }

    /// Nobody looks at it any longer: where it stands, for whoever has to work out the rest.
    pub fn ends(&mut self, p: &Play) {
        let yards = |x: f32| (x / YARD).round() as i32;
        let next = p.phase == margins::play::OVER;
        let (club, line, down, first) = if next { (p.then_club, p.then_spot, p.then_down, p.then_first) } else { (p.club, p.line, p.down, p.first) };
        self.rest = (p.over == 0).then(|| sim::From { score: p.score, quarter: p.quarter.clamp(1, 4), left: p.left.max(0.0), side: club.min(1) as usize, at: (yards(line) + 50).clamp(1, 99), down: down.clamp(1, 4), togo: yards(first - line).clamp(1, 30), opened: p.opened.min(1) as usize, next: if (next, p.then_kick, p.then_try) == (true, 0, 0) || !next && !kicks::off(p) && p.tries == 0 { Kick::No } else if next && p.then_kick != 0 || !next && kicks::off(p) { Kick::Off } else { Kick::Two } });
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use margins::play::MATCH;
    use russet_core::App;
    use russet_core::scene::Scene;
    use russet_ecs::Entity;

    /// Somebody watches the first plays of a game and leaves: the rest is worked out from there, and what they saw is in
    /// the books.
    #[test]
    fn who_leaves_early_reads_the_rest_in_the_papers() {
        margins::plug_in();
        let scenes = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("scenes");
        let mut l = League::found(9);
        let id = l.games[0].id;
        l.lines_up(id);
        let mut n = Night::new(Fixture::new(&l, id).unwrap());
        let mut scene = Scene::load_text(&scenes.join("field.ron").to_string_lossy(), &n.f.text(&scenes).unwrap()).unwrap();
        scene.seed = 3;
        let mut app = App::from_scene(scene).unwrap();
        let (e, p) = app.world.query_ref::<(Entity, &Play)>().next().map(|(e, p)| (e, *p)).unwrap();
        app.world.insert(e, Play { auto: 1, drill: MATCH, clubs: n.f.clubs, eleven: 1, ..p });
        app.world.insert(e, n.f.cast);
        let mut posts = 0;
        let look = |app: &App| *app.world.get::<Play>(e).unwrap();
        for _ in 0..60 * 150 {
            app.frame(app.cfg.frame_ns);
            n.look(&app.world, &look(&app), Some(&l));
            let was = n.phones.shown.len() + n.phones.waiting.len();
            posts = posts.max(was);
            n.phones.step(1.0 / 60.0);
            if n.book.snaps.len() > 6 {
                break;
            }
        }
        let p = look(&app);
        assert!(n.book.snaps.len() > 6, "{} plays, {} s on the clock, phase {} {}, {:?}", n.book.snaps.len(), p.left, p.phase, p.clock, n.book.snaps);
        n.ends(&p);
        let (seen, rest) = (n.book.snaps.clone(), n.rest.take().unwrap());
        assert!((1..100).contains(&rest.at) && rest.score == p.score && rest.quarter == 1);
        l.simulate(id, Some((rest, seen.clone())));
        let r = l.game(id).unwrap().played.as_ref().unwrap();
        assert!(r.real && r.snaps[..seen.len()] == seen[..] && r.snaps.len() > 60, "{} plays", r.snaps.len());
        assert_eq!(r.snaps.last().unwrap().score, r.score);
        // (Nobody on the field is a stranger.)
        for s in &seen {
            assert!([s.passer, s.ball, s.stop, s.other].into_iter().all(|u| u == 0 || n.who.iter().flatten().any(|w| *w == u)));
        }
        let _ = posts;
    }
}
