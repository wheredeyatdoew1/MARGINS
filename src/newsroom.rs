//! A channel's show on the screen ([`margins::league::report`] has written it): its opening, the two at their desk in the
//! channel's own studio with a screen behind them, the plays they talk about on the field again, and whoever they talk to:
//! players before the channel's wall, coaches at their own desk. Whatever comes next is made while somebody still talks.

use crate::acting::{self, Beat, CALM, FIRM, GRIN, LAUGH, SAD, SHOUT, SMIRK};
use crate::desk::{Desk, Sitter};
use crate::draft::{Player, bodies_of, players};
use crate::kit::{self, BONE, C, DIM, Face, INK, LIT, Out, RED, mix, not_ours, on, rect, see};
use crate::recap::{Ask, Recap};
use crate::scoreboard::block;
use crate::stand::{self, Slot, key, lamp, spot};
use glam::{Quat, Vec3};
use margins::actor::{self, Act};
use margins::crew::{Look, Suit};
use margins::league::channels::{Channel, Voice};
use margins::league::people::Uid;
use margins::league::report::{Card, Item, Scene, Show};
use margins::league::{League, week_name};
use margins::offices::TOP;
use margins::sets::{self, Props};
use margins::stage::CLUBS;
use margins::studios::{self, DESK, SEATS, Shows};
use russet_render::inset::{Inset, Lamp, Model, Piece, Real};
use russet_render::{Renderer, View};
use std::path::PathBuf;
use std::sync::Arc;

const fn v(x: f32, y: f32, z: f32) -> Vec3 {
    Vec3::new(x, y, z)
}

/// How long the opening and the end are (s), and how long a picture is covered when the place changes.
const OPENS: f32 = 4.4;
const ENDS: f32 = 4.6;
const WIPE: f32 = 0.42;
/// How long somebody waits at the most for a play that is still being looked for, and for anything else.
const PLAY_WAITS: f32 = 16.0;
const WAITS: f32 = 10.0;

/// What is known about a part of the show before it is on.
struct Part {
    item: Item,
    shows: Shows,
    /// The play, or whoever sits at their desk.
    ask: Option<Ask>,
    coach: Option<Sitter>,
}

/// Somebody who is asked something.
#[derive(Clone)]
struct Guest {
    uid: Uid,
    look: Look,
    suit: Suit,
    club: usize,
}

#[derive(Default)]
pub struct Newsroom {
    parts: Vec<Part>,
    c: Option<Arc<Channel>>,
    about: String,
    guest: Option<Guest>,
    scenes: PathBuf,
    at: usize,
    t: f32,
    clock: f32,
    /// How long the next one has been waited for, and how long nothing at all has been there.
    holds: f32,
    waits: f32,
    pub over: bool,
    ready: bool,
    /// (Each knows how much there is of it.)
    studio: Slot<u32>,
    front: Slot<u32>,
    wall: Slot<u32>,
    screens: [Slot<()>; 2],
    anchors: [Slot<Player>; 2],
    talks: Slot<Player>,
    props: Slot<Props>,
    desk: Desk,
    tapes: [Recap; 2],
    /// Which play each of them is for (its place among the parts).
    tape_of: [Option<usize>; 2],
    bodies: Option<u32>,
    made: Model,
    pieces: Vec<Piece>,
    view: Option<View>,
}

/// What a card shows on the large screen.
fn shows(l: &League, c: &Card) -> Shows {
    match c {
        Card::Sign => Shows::Sign,
        Card::Score(g) => l.game(*g).and_then(|g| Some(Shows::Score { clubs: g.clubs(), score: g.played.as_ref()?.score })).unwrap_or(Shows::Sign),
        Card::Person(u, lines) => { let p = l.p(*u); Shows::Person { name: p.name(), club: p.club, lines: lines.clone() } }
        Card::Table(t) => Shows::Table(t.clone()),
        Card::Next(g) => l.game(*g).map_or(Shows::Sign, |g| Shows::Next { clubs: g.clubs(), text: week_name(g.week) }),
    }
}

/// A model, and how much there is of it.
fn whole(m: Model) -> (Model, u32) {
    let n = m.idx.len() as u32;
    (m, n)
}

/// With which faces somebody says something like that.
fn faces(v: Voice) -> [usize; 3] {
    match v {
        Voice::Calm => [CALM, GRIN, CALM],
        Voice::Loud => [SHOUT, LAUGH, SHOUT],
        Voice::Harsh => [FIRM, SMIRK, FIRM],
        Voice::Funny => [GRIN, SMIRK, LAUGH],
        Voice::Numbers => [CALM, CALM, SMIRK],
    }
}

impl Newsroom {
    /// This show begins.
    pub fn begins(&mut self, l: &League, s: &Show, scenes: PathBuf) {
        self.ends();
        let Some(c) = l.channels.get(s.channel) else { return };
        self.c = Some(Arc::new(c.clone()));
        self.about = format!("{} / SEASON {}", week_name(s.week), s.year);
        self.scenes = scenes;
        self.parts = s.items.iter().filter_map(|i| {
            let (mut ask, mut coach) = (None, None);
            match i.scene {
                // (A play nobody can show again isn't in it.)
                Scene::Play(g, n) => ask = Some(Ask::of(l, g, n, crate::office::tells(l, l.game(g)?.played.as_ref()?.snaps.get(n)?))?),
                Scene::Coach(t, k) => coach = Some(Sitter::of(l, t, k as usize)),
                _ => {}
            }
            Some(Part { item: i.clone(), shows: shows(l, &i.card), ask, coach })
        }).collect();
        self.guest = s.items.iter().find_map(|i| if let Scene::Player(u, _) = i.scene { Some(u) } else { None }).map(|u| {
            let p = l.p(u);
            Guest { uid: u, look: p.look, suit: l.kit(p.club).suit(), club: p.club.unwrap_or(0) as usize }
        });
        (self.at, self.t, self.holds, self.waits, self.over, self.ready) = (0, 0.0, 0.0, 0.0, false, false);
    }
    /// Nobody watches it any longer.
    pub fn ends(&mut self) {
        self.tapes.iter_mut().for_each(|t| t.ends());
        self.desk.forgets();
        (self.parts, self.guest, self.tape_of, self.ready, self.view) = (Vec::new(), None, [None; 2], false, None);
    }
    pub fn on(&self) -> bool {
        !self.parts.is_empty()
    }
    /// How long the next part has been waited for (s).
    pub fn waited(&self) -> f32 {
        self.holds
    }
    pub fn channel(&self) -> Option<&Channel> {
        self.c.as_deref()
    }
    /// How many parts it has, and which one it is.
    pub fn stands(&self) -> (usize, usize) {
        (self.at, self.parts.len())
    }
    fn part(&self) -> Option<&Part> {
        self.parts.get(self.at)
    }
    fn scene_of(&self, k: usize) -> Option<&Scene> {
        self.parts.get(k).map(|p| &p.item.scene)
    }
    /// How long a part is there (s).
    fn long(&self, k: usize) -> f32 {
        let Some(p) = self.parts.get(k) else { return 1.0 };
        let reads = crate::draft::reads(&p.item.text);
        match p.item.scene {
            Scene::Title => OPENS,
            Scene::End => ENDS,
            Scene::Desk(_) | Scene::Close(_) => reads + 0.5,
            Scene::Player(_, true) => reads + 0.2,
            Scene::Player(_, false) => reads + 0.9,
            Scene::Coach(..) => reads + 1.2,
            Scene::Play(..) => self.tape(k).map_or(4.0, |t| t.long()) + 0.5,
        }
    }
    fn tape(&self, k: usize) -> Option<&Recap> {
        self.tape_of.iter().position(|t| *t == Some(k)).map(|i| &self.tapes[i])
    }

    /// The play that is on, on its field.
    pub fn field(&mut self) -> Option<&mut Recap> {
        let (at, play) = (self.at, matches!(self.scene_of(self.at), Some(Scene::Play(..))));
        self.tape_of.iter().position(|t| play && *t == Some(at)).map(|i| &mut self.tapes[i])
    }

    /// Whether everything of a part is there.
    fn there(&self, k: usize) -> bool {
        match self.scene_of(k) {
            Some(Scene::Play(..)) => self.tape(k).is_some_and(|t| t.there()),
            Some(Scene::Player(..)) => self.talks.there() && self.wall.there() && self.props.there(),
            Some(Scene::Coach(..)) => self.desk.started() && self.desk.who().is_some(),
            Some(_) => self.studio.there() && self.front.there() && self.anchors.iter().all(|a| a.there()) && self.screens[k % 2].there(),
            None => true,
        }
    }
    fn fails(&self, k: usize) -> bool {
        self.tape(k).is_some_and(|t| t.fails)
    }

    /// Straight on.
    pub fn cut(&mut self) {
        if self.ready {
            self.on_with(true);
        }
    }
    fn on_with(&mut self, now: bool) {
        let next = self.at + 1;
        if next >= self.parts.len() {
            self.over = true;
            return;
        }
        if !self.there(next) {
            // (A play that never comes is left out, and nobody waits for it for ever.)
            let play = matches!(self.scene_of(next), Some(Scene::Play(..)));
            if self.fails(next) || play && (now || self.holds > PLAY_WAITS) {
                (self.at, self.holds) = (next, 0.0);
                return self.on_with(now);
            }
            if !now && self.holds < WAITS || play {
                return;
            }
        }
        (self.at, self.t, self.holds) = (next, 0.0, 0.0);
        if let Some(i) = self.tape_of.iter().position(|t| *t == Some(next)) {
            self.tapes[i].begins();
        }
    }
    /// Straight to a moment of a part (for pictures).
    pub fn jump(&mut self, k: usize, u: f32) {
        self.at = k.min(self.parts.len().saturating_sub(1));
        self.t = u * self.long(self.at);
        self.clock = 4.0 + self.t + 5.0 * k as f32;
    }

    pub fn step(&mut self, dt: f32) {
        if !self.on() {
            return;
        }
        self.clock += dt;
        self.desk.step(dt);
        for (t, k) in self.tapes.iter_mut().zip(self.tape_of) {
            // (It waits for its turn.)
            if k == Some(self.at) || !t.runs {
                t.step(dt);
            }
        }
        if !self.ready {
            self.waits += dt;
            return;
        }
        self.t += dt;
        if self.t > self.long(self.at) && !self.over {
            self.holds += dt;
            self.on_with(false);
        }
    }

    /// Has everything made that is on now or soon, and the bodies bent for this picture (`all`: waits for whatever is missing).
    pub fn take(&mut self, r: &mut Renderer, all: bool, wide: f32) {
        let Some(c) = self.c.clone().filter(|_| self.on()) else { return };
        loop {
            let id = key((&c.mark, c.inks(), c.colors, c.studio, &c.show));
            let own = c.clone();
            self.studio.ask(key((id, 1)), move || whole(studios::studio(own.studio as usize, &own)));
            let own = c.clone();
            self.front.ask(key((id, 2)), move || whole(studios::front(&own)));
            for (k, a) in c.anchors.iter().enumerate() {
                let (look, suit) = (a.look, crate::office::channels::suit(&c));
                self.anchors[k].ask(key((look, suit)), move || players(look, suit, 0, 320));
            }
            self.props.ask(1, || { let (s, m) = sets::props(); (m, s) });
            // (Of the screens one is on, the other one is the next that is needed.)
            for k in [self.at, self.at + 1] {
                // (Where it isn't seen it stays as it was.)
                if let Some(p) = self.parts.get(k).filter(|p| matches!(p.item.scene, Scene::Title | Scene::Desk(_) | Scene::Close(_) | Scene::End)) {
                    // (What is large beside somebody from near by isn't behind them as well.)
                    let (own, s) = (c.clone(), if matches!(p.item.scene, Scene::Close(_)) { Shows::Sign } else { p.shows.clone() });
                    self.screens[k % 2].ask(key((id, &s)), move || (studios::screen(&s, &own), ()));
                }
            }
            if let Some(g) = self.guest.clone() {
                let own = c.clone();
                self.wall.ask(key((id, 3)), move || whole(studios::wall(&own)));
                self.talks.ask(key((g.uid, g.look, g.suit)), move || players(g.look, g.suit, g.club, 320));
            }
            // Whoever sits at their desk next.
            if let Some(w) = self.parts.iter().skip(self.at).find_map(|p| p.coach.clone().map(|w| (w, p.item.text.clone()))) {
                self.desk.speaks(w.0, w.1);
            }
            // The next plays: one after the other, two at the most.
            let next: Vec<usize> = (self.at..self.parts.len()).filter(|k| self.parts[*k].ask.is_some()).take(2).collect();
            for k in &next {
                if self.tape_of.contains(&Some(*k)) {
                    continue;
                }
                if let Some(i) = self.tape_of.iter().position(|t| t.is_none_or(|t| !next.contains(&t))) {
                    self.tapes[i].asks(self.parts[*k].ask.clone().unwrap_or_else(|| unreachable!()), self.scenes.clone(), true);
                    self.tape_of[i] = Some(*k);
                }
            }
            self.studio.take(r, all);
            self.front.take(r, all);
            self.wall.take(r, all);
            self.props.take(r, all);
            self.talks.take(r, all);
            self.screens.iter_mut().for_each(|s| { s.take(r, all); });
            self.anchors.iter_mut().for_each(|s| { s.take(r, all); });
            let play = matches!(self.scene_of(self.at), Some(Scene::Play(..)));
            for (t, k) in self.tapes.iter_mut().zip(self.tape_of) {
                // (While somebody still talks, one thing in a picture: it goes on evenly.)
                if k.is_some() && !t.there() { t.take(r, all && play && k == Some(self.at)) }
            }
            if matches!(self.scene_of(self.at), Some(Scene::Coach(..))) || !all {
                self.desk.take(r, all, wide);
            }
            if all && play {
                if let Some(i) = self.tape_of.iter().position(|t| *t == Some(self.at)) {
                    self.tapes[i].jump(self.t);
                }
            }
            self.ready |= self.there(self.at);
            if !all || self.there(self.at) || self.fails(self.at) {
                break;
            }
        }
        if matches!(self.scene_of(self.at), Some(Scene::Title | Scene::Desk(_) | Scene::Close(_) | Scene::End | Scene::Player(..))) {
            self.scene(r, wide);
        }
    }

    /// Who sits or stands where, and from where one looks.
    fn scene(&mut self, r: &mut Renderer, wide: f32) {
        let Some(part) = self.parts.get(self.at) else { return };
        let (t, clock, long) = (self.t, self.clock, self.long(self.at));
        let u = (t / long).clamp(0.0, 1.0);
        let soft = |x: f32| { let x = x.clamp(0.0, 1.0); x * x * (3.0 - 2.0 * x) };
        let (mut m, mut bodies) = (std::mem::take(&mut self.made), self.bodies);
        let mut pieces: Vec<Piece> = Vec::new();
        let mut acts: Vec<(&Player, u32, Beat)> = Vec::new();
        let loud = |v: Voice| match v { Voice::Loud => 1.0, Voice::Funny => 0.75, Voice::Harsh => 0.6, Voice::Calm => 0.35, Voice::Numbers => 0.45 };
        let (eye, at, fov) = if let Scene::Player(_, asked) = part.item.scene {
            if let Some((model, n)) = self.wall.get() {
                pieces.push(Piece { model, part: [0, *n], ..Default::default() });
            }
            let mic = v(0.315, 1.005 + 0.008 * (clock * 1.3).sin(), -0.055);
            if let Some((model, p)) = self.props.get() {
                // (Held out to them by whoever asks, from below the picture.)
                let turn = Quat::from_rotation_arc(Vec3::Y, v(-0.42, 0.86, 0.16).normalize());
                pieces.push(Piece { model, part: p.mic, at: mic, turn, ..Default::default() });
            }
            if let Some((model, p)) = self.talks.get() {
                let act = if asked {
                    Act { head: v(4.0, 7.0, -3.0 + 2.0 * (clock * 1.9).sin()), ..acting::STAND }
                } else {
                    acting::talking(&acting::STAND, clock, 0.55)
                };
                let feel = match part.item.voice { Voice::Loud => [GRIN, LAUGH], Voice::Harsh => [SAD, FIRM], _ => [CALM, GRIN] };
                let face = if asked { CALM } else { feel[(u > 0.55) as usize] };
                acts.push((p, model, Beat { t, act: acting::alive(&act, clock), at: Vec3::ZERO, yaw: -0.10, face }));
            }
            (v(2.25 - 0.18 * u, 1.24, if asked { 0.62 } else { -0.42 }), v(0.0, 1.13, if asked { 0.10 } else { -0.16 }), 32.0)
        } else {
            if let Some((model, n)) = self.studio.get() {
                pieces.push(Piece { model, part: [0, *n], ..Default::default() });
            }
            if let Some((model, n)) = self.front.get() {
                pieces.push(Piece { model, part: [0, *n], at: v(DESK[0] + 0.012, 0.345, 0.0), ..Default::default() });
            }
            if let Some((model, _)) = self.screens[self.at % 2].get() {
                pieces.push(Piece { model, part: [0, 6], ..Default::default() });
            }
            let who = match part.item.scene { Scene::Desk(k) | Scene::Close(k) => Some(k & 1), _ => None };
            for (k, a) in self.anchors.iter().enumerate() {
                let Some((model, p)) = a.get() else { continue };
                let s = [1.0f32, -1.0][k];
                let up = actor::UPRIGHT.hip.y - acting::SIT.hip.y;
                let speaks = who == Some(k);
                let much = loud(part.item.voice);
                let pace = if speaks { clock * (0.75 + 0.7 * much) } else { 0.0 };
                let mut act = acting::seated(&acting::speaking(pace, TOP + up, p.actor.reach()));
                if speaks {
                    // (A hand that comes up stays out of their face, and somebody loud throws it about.)
                    let high = (act.hands[0][0].y - act.hands[1][0].y).max(0.0);
                    act.hands[0][0] += v(0.10 * high, -0.42 * high, 0.42 * high);
                    act.head += v(0.0, 5.0 * s, 3.0 * much * (clock * 4.3).sin());
                    act.chest += v(0.0, 3.0 * much * (clock * 1.7).sin(), -4.0 * much);
                } else if who.is_some() {
                    // (Whoever listens looks at the other one, and nods now and then.)
                    act.head = v(2.0 * s, s * 30.0 + 3.0 * (clock * 0.6).sin(), -2.0 + 5.0 * ((clock * 0.9 + k as f32).sin() - 0.5).max(0.0) * (clock * 6.0).sin());
                    act.chest.y += s * 7.0;
                } else {
                    act.head += v(0.0, s * 6.0 * (clock * 0.5).sin(), 0.0);
                }
                let list = faces(part.item.voice);
                let face = if speaks { list[((u * 2.99) as usize).min(2)] } else if who.is_some() { [CALM, SMIRK, FIRM, GRIN, CALM][part.item.voice as usize] } else { GRIN };
                acts.push((p, model, Beat { t, act: acting::alive(&act, clock * 0.9 + k as f32), at: SEATS[k], yaw: s * 0.10, face }));
            }
            match part.item.scene {
                Scene::Title => {
                    // In from above and the side, down to the two of them.
                    let k = soft((t - 0.9) / (OPENS - 1.0));
                    (v(8.4, 3.3, 4.6).lerp(v(4.9, 1.42, 0.0), k), v(-1.2, 1.1, -0.5).lerp(v(-0.8, 1.20, 0.0), k), 38.0 - 3.0 * k)
                }
                Scene::End => {
                    let k = soft(t / ENDS);
                    (v(4.6, 1.42, 0.0).lerp(v(8.0, 2.7, -3.4), k), v(-0.8, 1.20, 0.0).lerp(v(-1.0, 1.1, 0.3), k), 35.0)
                }
                Scene::Close(k) => {
                    let s = [1.0f32, -1.0][k & 1];
                    // (They are on one side; what it is about stands on the other.)
                    (v(1.66 - 0.14 * u, 1.17, s * 0.34), v(-0.52, 1.05, s * 0.30), 37.0)
                }
                _ => {
                    let s = if self.at % 4 < 2 { 1.0 } else { -1.0 };
                    (v(4.35 - 0.30 * u, 1.38, s * (0.55 - 0.25 * u)), v(-0.7, 1.16, s * 0.04), 36.0)
                }
            }
        };
        let (own, _, there) = bodies_of(r, &mut m, &mut bodies, &acts, clock);
        pieces.extend(own);
        // (On a very wide window one sees as much from side to side as is made.)
        let fov = if wide > 2.0 { fov * (2.0 / wide).max(0.8) } else { fov };
        let sway = v(0.0, 0.004 * (clock * 0.7).sin(), 0.006 * (clock * 0.43).cos());
        let view = View { eye: eye + sway, target: at, fov_y_deg: fov, near: 0.05, far: 60.0 };
        (self.made, self.bodies) = (m, bodies);
        if there {
            (self.pieces, self.view) = (pieces, Some(view));
        }
    }

    pub fn picture(&self, size: (f32, f32)) -> Option<Inset> {
        if !self.ready {
            return None;
        }
        let c = self.c.as_deref()?;
        match self.part()?.item.scene {
            // (It has a field of its own.)
            Scene::Play(..) => return None,
            Scene::Coach(..) => {
                // (Somebody with a camera of their own: no smoke in the light.)
                let mut i = self.desk.picture(size)?;
                if let Some(r) = &mut i.real {
                    (r.thick, r.beams) = (r.thick * 0.35, r.beams * 0.25);
                }
                return Some(i);
            }
            _ => {}
        }
        let view = self.view?;
        let guest = matches!(self.part()?.item.scene, Scene::Player(..));
        let l = if guest { studios::light(0, c) } else { studios::light(c.studio as usize, c) };
        let mut i = stand::lit([size.0, size.1], view, l.back, self.pieces.clone());
        i.key = v(0.66, 0.66, if guest { -0.36 } else { 0.22 }).normalize();
        i.rim = v(-0.70, 0.50, -0.50).normalize();
        let own = l.lamps.map(|(at, far, c, by)| lamp(at, far, c, by));
        let over = if guest { spot(v(1.7, 2.9, 0.9), v(0.0, 1.0, 0.0), 24.0, 5.0, stand::PLAIN, 6.0) } else if l.cone { spot(v(1.9, 3.5, 0.0), v(-0.3, 0.8, 0.0), 34.0, 6.5, [255, 238, 214], 10.0) } else { Lamp::default() };
        let rim = mix(c.colors[0], [255; 3], 0.35).map(|c| (c as f32 / 255.0).powf(2.2) * 0.40);
        i.real = Some(Real {
            key: l.key, sky: l.sky, ground: l.ground, haze: l.haze, thick: l.thick, beams: if l.cone { 0.12 } else { 0.0 }, rim,
            lamps: [own[0], own[1], over, Lamp::default()], soft: 0.05,
            ..stand::real(v(-0.3, 1.0, 0.0), if guest { 2.6 } else { 3.4 })
        });
        Some(i)
    }

    // ---- What lies over it ----
    /// Everything the channel writes over its picture; `low`: how much of the lower edge is taken (pixels).
    pub fn over_it(&self, size: (f32, f32), k: f32, low: f32, out: &mut Out) {
        let Some(c) = self.channel() else { return };
        if !self.ready {
            return self.card(c, size, k, out);
        }
        let Some(p) = self.part() else { return };
        let (w, h) = (size.0, size.1 - low);
        let t = self.t;
        let plays = matches!(p.item.scene, Scene::Play(..));
        if plays && let Some(r) = self.tape(self.at) {
            r.over_it(size, k, false, out);
        }
        let [a, b] = c.colors;
        let deep = studios::deep(c);
        let shape = c.board.shape;
        let see = |c: C, a: f32| see(not_ours(c), a);
        let open = matches!(p.item.scene, Scene::Title | Scene::End);
        if !open {
            // Whose show it is, in the corner.
            let s = 76.0 * k;
            kit::drawn(out, c.stamp(), w - 34.0 * k - s * 0.5, 34.0 * k + s * 0.5, s, |n| c.mark.drawn(&c.inks()).flat(n));
            // Which part of it this is.
            let (f, g) = (Face::Bold.at(15.0 * k), Face::Wide.at(17.0 * k));
            let (one, two) = (kit::wide(f, &c.show) + 54.0 * k, kit::wide(g, p.item.part) + 60.0 * k);
            let (x, y, high) = (34.0 * k, 34.0 * k, 46.0 * k);
            let from = out.len();
            if !p.item.part.is_empty() && !plays {
                block(out, shape, [x + one - high * 0.26, y, two, high], deep);
                kit::mid(out, g, p.item.part, x + one + 14.0 * k, y + high * 0.5, see(BONE, 1.0));
            }
            block(out, shape, [x, y, one, high], a);
            kit::center(out, f, &c.show, x + one * 0.5, y + high * 0.5, see(on(a), 1.0));
            let new = self.at == 0 || self.parts[self.at - 1].item.part != p.item.part;
            if new {
                kit::comes(out, from, [x, y, one + two, high], t - WIPE * 0.5, 99.0, k, a);
            }
        }
        if let Scene::Close(who) = p.item.scene {
            self.beside(p, who & 1 == 0, c, (w, h), k, out);
        }
        if !p.item.text.is_empty() && !open {
            self.says(p, c, (w, h), k, out);
        }
        if open {
            self.opens(c, p, (w, h), k, out);
        }
        if self.holds > 0.3 {
            let word = "LOADING THE REPLAY";
            let f = Face::Bold.at(13.0 * k);
            let long = kit::wide(f, word) + 50.0 * k;
            let (x, y) = (w - 34.0 * k - long, 124.0 * k);
            rect(out, x, y, long, 34.0 * k, see(INK, 0.9));
            if (self.clock * 2.5).fract() < 0.6 {
                rect(out, x + 14.0 * k, y + 12.0 * k, 10.0 * k, 10.0 * k, see(RED, 1.0));
            }
            kit::mid(out, f, word, x + 34.0 * k, y + 17.0 * k, see(BONE, 1.0));
        }
        // From one place to the next: bars in the channel's colours that close over it, and open again.
        let place = |s: Option<&Scene>| match s { Some(Scene::Desk(_) | Scene::Close(_)) => 0, Some(Scene::Play(..)) => 1, Some(Scene::Player(..)) => 2, Some(Scene::Coach(..)) => 3, _ => 4 };
        let now = place(self.scene_of(self.at));
        let came = if self.at > 0 && place(self.scene_of(self.at - 1)) != now { 1.0 - t / WIPE } else { 0.0 };
        let goes = if place(self.scene_of(self.at + 1)) != now && self.at + 1 < self.parts.len() && self.there(self.at + 1) { 1.0 - (self.long(self.at) - t) / WIPE } else { 0.0 };
        let (much, from) = if came > goes { (came, true) } else { (goes, false) };
        let much = much.clamp(0.0, 1.0);
        if much > 0.0 && !(self.at <= 1 && came > 0.0) {
            let n = 9;
            let hh = size.1 / n as f32;
            for i in 0..n {
                let u = (much * 1.7 - 0.7 * ((i * 4) % n) as f32 / (n - 1) as f32).clamp(0.0, 1.0);
                let long = size.0 * u;
                rect(out, if from { size.0 - long } else { 0.0 }, i as f32 * hh, long, hh + 1.0, see([a, deep, b][i * 2 % 3], 1.0));
            }
            if much > 0.75 {
                kit::drawn(out, c.stamp(), size.0 * 0.5, size.1 * 0.5, 300.0 * k, |n| c.mark.drawn(&c.inks()).flat(n));
            }
        }
    }

    /// Before anything is there: whose show it is, and of which week.
    fn card(&self, c: &Channel, size: (f32, f32), k: f32, out: &mut Out) {
        let [a, b] = c.colors;
        let see = |c: C, a: f32| see(not_ours(c), a);
        rect(out, 0.0, 0.0, size.0, size.1, see(a, 1.0));
        kit::slants(out, size, a, 0.08, self.clock * 60.0 * k);
        let (x, y) = (size.0 * 0.5, size.1 * 0.5);
        let ink = on(a);
        let big = kit::fit(Face::Big.at(120.0 * k), &c.show, size.0 * 0.50);
        let long = kit::wide(big, &c.show).max(420.0 * k);
        let left = x - (long + 330.0 * k) * 0.5;
        block(out, c.board.shape, [left - 20.0 * k, y - 160.0 * k, 320.0 * k, 320.0 * k], studios::deep(c));
        kit::drawn(out, c.stamp(), left + 140.0 * k, y, 270.0 * k, |n| c.mark.drawn(&c.inks()).flat(n));
        let tx = left + 340.0 * k;
        kit::mid(out, Face::Mono.at(18.0 * k), &self.about, tx, y - 104.0 * k, see(ink, 1.0));
        kit::mid(out, big, &c.show, tx, y - 10.0 * k, see(ink, 1.0));
        kit::mid(out, Face::Wide.at(22.0 * k), &c.name, tx, y + 84.0 * k, see(ink, 1.0));
        let n = ((self.clock * 9.0) as i32).rem_euclid(20);
        for i in 0..20 {
            rect(out, tx + i as f32 * 22.0 * k, y + 124.0 * k, 16.0 * k, 10.0 * k, see(if (i - n).rem_euclid(20) < 6 { b } else { ink }, if (i - n).rem_euclid(20) < 6 { 1.0 } else { 0.22 }));
        }
    }

    /// The opening: the channel's card tears open, and its name goes to the side; and the same at the end, closing.
    fn opens(&self, c: &Channel, p: &Part, (w, h): (f32, f32), k: f32, out: &mut Out) {
        let [a, b] = c.colors;
        let deep = studios::deep(c);
        let see = |c: C, a: f32| see(not_ours(c), a);
        let ends = p.item.scene == Scene::End;
        let t = self.t;
        // (1: all of it is covered.)
        let shut = if ends { ((t - (ENDS - 1.9)) / 0.55).clamp(0.0, 1.0) } else { 1.0 - ((t - 1.15) / 0.55).clamp(0.0, 1.0) };
        if shut > 0.0 {
            let n = 12;
            let full = h / n as f32 + 1.0;
            for i in 0..n {
                let u = (shut * 1.6 - 0.6 * ((i * 5) % n) as f32 / (n - 1) as f32).clamp(0.0, 1.0);
                let long = (w * u).round();
                rect(out, if i % 2 == 0 { 0.0 } else { w - long }, i as f32 * h / n as f32, long, full, see([deep, a, deep, b][i % 4], 1.0));
            }
        }
        if shut > 0.85 {
            let since = if ends { t - (ENDS - 1.4) } else { t };
            let s = 330.0 * k * (1.0 + 0.25 * (1.0 - since / 0.16).clamp(0.0, 1.0)) * (1.0 + 0.02 * since);
            block(out, c.board.shape, [w * 0.5 - 250.0 * k, h * 0.5 - 250.0 * k, 500.0 * k, 410.0 * k], deep);
            kit::drawn(out, c.stamp(), w * 0.5, h * 0.5 - 50.0 * k, (s / 6.0).round() * 6.0, |n| c.mark.drawn(&c.inks()).flat(n));
            let word = if ends { &c.motto } else { &c.name };
            let f = if ends { Face::Bold.at(26.0 * k) } else { Face::Wide.at(30.0 * k) };
            let long = kit::wide(f, word) + 70.0 * k;
            block(out, c.board.shape, [w * 0.5 - long * 0.5, h * 0.5 + 176.0 * k, long, 62.0 * k], if ends { b } else { a });
            kit::center(out, f, &kit::decode(word, since - 0.1), w * 0.5, h * 0.5 + 207.0 * k, see(on(if ends { b } else { a }), 1.0));
        } else if !ends && shut <= 0.0 {
            // What it is called, and which week it is about.
            let since = t - 1.75;
            let f = kit::fit(Face::Big.at(104.0 * k), &c.show, w * 0.55);
            let long = kit::wide(f, &c.show) + 110.0 * k;
            let (x, y, high) = (60.0 * k, h - 250.0 * k, 138.0 * k);
            let from = out.len();
            block(out, c.board.shape, [x, y, long, high], a);
            kit::mid(out, f, &c.show, x + 55.0 * k, y + high * 0.5, see(on(a), 1.0));
            kit::comes(out, from, [x, y, long, high], since, 9.0, k, b);
            let g = Face::Bold.at(21.0 * k);
            let two = kit::wide(g, &self.about) + 70.0 * k;
            let from = out.len();
            block(out, c.board.shape, [x + 24.0 * k, y + high + 6.0 * k, two, 48.0 * k], deep);
            kit::mid(out, g, &self.about, x + 59.0 * k, y + high + 30.0 * k, see(BONE, 1.0));
            kit::comes(out, from, [x + 24.0 * k, y + high + 6.0 * k, two, 48.0 * k], since - 0.16, 9.0, k, LIT);
        }
    }

    /// Who talks and what they say, along the lower edge: every channel's own shape and colours.
    fn says(&self, p: &Part, c: &Channel, (w, h): (f32, f32), k: f32, out: &mut Out) {
        let [a, b] = c.colors;
        let deep = studios::deep(c);
        let see = |c: C, a: f32| see(not_ours(c), a);
        let shape = c.board.shape;
        let t = self.t;
        let wide = (w - 220.0 * k).min(1480.0 * k);
        let x = ((w - wide) * 0.5).round();
        let words = Face::Bold.at(34.0 * k);
        let lines = kit::wrap(words, &p.item.text, wide - 110.0 * k);
        let step = 48.0 * k;
        let high = lines.len() as f32 * step + 46.0 * k;
        let strap = 54.0 * k;
        let y = h - 46.0 * k - high;
        let asked = matches!(p.item.scene, Scene::Player(_, true));
        let same = self.at > 0 && self.parts[self.at - 1].item.who == p.item.who;
        let since = if same { 9.0 } else { t - 0.05 };
        let from = out.len();
        rect(out, x, y, wide, high, see(mix(deep, INK, 0.25), 0.93));
        rect(out, x, y, 10.0 * k, high, see(a, 1.0));
        rect(out, x, y + high - 5.0 * k, wide, 5.0 * k, see(b, 1.0));
        kit::comes(out, from, [x, y, wide, high], since, 99.0, k, a);
        // Their name on a block of its own, and what they are beside it.
        let (f, g) = (Face::Wide.at(20.0 * k), Face::Bold.at(15.0 * k));
        let (who, what) = (p.item.who.to_uppercase(), p.item.what.to_uppercase());
        let (one, two) = (kit::wide(f, &who) + 64.0 * k, kit::wide(g, &what) + 58.0 * k);
        let from = out.len();
        block(out, shape, [x + one - strap * 0.26, y - strap, two, strap], deep);
        kit::mid(out, g, &what, x + one + 14.0 * k, y - strap * 0.5, see(BONE, 1.0));
        block(out, shape, [x, y - strap, one, strap], if asked { b } else { a });
        kit::center(out, f, &who, x + one * 0.5, y - strap * 0.5, see(on(if asked { b } else { a }), 1.0));
        kit::comes(out, from, [x, y - strap, one + two, strap], since - 0.06, 99.0, k, b);
        // Word after word, as fast as somebody speaks.
        let mut left = ((t - 0.22).max(0.0) * 36.0) as usize;
        for (i, l) in lines.iter().enumerate() {
            let n = left.min(l.chars().count());
            let t: String = l.chars().take(n).collect();
            kit::mid(out, words, &t, x + 46.0 * k, y + 22.0 * k + step * (i as f32 + 0.5), see(if asked { DIM } else { LIT }, 1.0));
            left -= n;
            if left == 0 {
                break;
            }
        }
    }

    /// What it is about, large, beside whoever is seen from near by. `right`: on that side.
    fn beside(&self, p: &Part, right: bool, c: &Channel, (w, h): (f32, f32), k: f32, out: &mut Out) {
        let [a, b] = c.colors;
        let deep = studios::deep(c);
        let see = |c: C, a: f32| see(not_ours(c), a);
        let shape = c.board.shape;
        let wide = (620.0 * k).min(w * 0.38);
        // (Beside the channel's sign in the corner, or below its name on the other side, and over whoever listens.)
        let x = if right { w - 130.0 * k - wide } else { 60.0 * k };
        let (y, room) = (if right { h * 0.085 } else { 96.0 * k }, h * 0.33);
        let from = out.len();
        let club = |t: u8| &CLUBS[t as usize % CLUBS.len()];
        let hue = |t: u8| margins::brand::hues(t as usize);
        let high;
        match &p.shows {
            Shows::Sign => return,
            Shows::Score { clubs, score } => {
                high = (290.0 * k).min(room);
                let one = (high - 10.0 * k) * 0.5;
                for (i, t) in clubs.iter().enumerate() {
                    let yy = y + i as f32 * (one + 10.0 * k);
                    let [c1, c2] = hue(*t);
                    let won = score[i] > score[1 - i];
                    block(out, shape, [x, yy, wide, one], c1);
                    let num = 150.0 * k;
                    block(out, shape, [x + wide - num, yy, num, one], if won { LIT } else { INK });
                    rect(out, x + one * 0.30, yy + one - 7.0 * k, wide - num - one * 0.30, 7.0 * k, see(c2, 1.0));
                    kit::logo(out, *t, x + 84.0 * k, yy + one * 0.5, 104.0 * k, 1.0);
                    let f = kit::fit(Face::Big.at(48.0 * k), &club(*t).name, wide - num - 170.0 * k);
                    kit::mid(out, f, &club(*t).name, x + 146.0 * k, yy + one * 0.5, see(on(c1), 1.0));
                    kit::center(out, Face::Big.at(78.0 * k), &score[i].to_string(), x + wide - num * 0.5, yy + one * 0.5, see(if won { INK } else { BONE }, 1.0));
                }
            }
            Shows::Person { name, club: t, lines } => {
                let [c1, c2] = t.map_or([a, b], hue);
                let top = 116.0 * k;
                let one = 64.0 * k;
                high = top + 8.0 * k + one * lines.len() as f32;
                block(out, shape, [x, y, wide, top], c1);
                let mut tx = x + 40.0 * k;
                if let Some(t) = t {
                    kit::logo(out, *t, x + 84.0 * k, y + top * 0.5, 92.0 * k, 1.0);
                    tx = x + 146.0 * k;
                }
                let name = name.to_uppercase();
                let f = kit::fit(Face::Big.at(46.0 * k), &name, x + wide - 40.0 * k - tx);
                kit::mid(out, f, &name, tx, y + top * 0.5, see(on(c1), 1.0));
                rect(out, x, y + top, wide - if shape > 1 { top * 0.24 } else { 0.0 }, 6.0 * k, see(c2, 1.0));
                for (i, (word, val)) in lines.iter().enumerate() {
                    let yy = y + top + 8.0 * k + i as f32 * one;
                    rect(out, x, yy, wide, one - 4.0 * k, see(mix(deep, INK, 0.3), 0.95));
                    let l = kit::mid(out, Face::Mono.at(15.0 * k), word, x + 28.0 * k, yy + one * 0.5 - 2.0 * k, see(mix(BONE, deep, 0.25), 1.0));
                    let f = kit::fit(Face::Bold.at(23.0 * k), val, wide - l - 90.0 * k);
                    kit::right(out, f, val, x + wide - 28.0 * k, yy + one * 0.5 - 2.0 * k, see(LIT, 1.0));
                }
            }
            Shows::Table(list) => {
                let one = (50.0 * k).min(room / 7.0);
                high = one * (list.len() + 1) as f32;
                block(out, shape, [x, y, wide, one], a);
                kit::mid(out, Face::Wide.at(18.0 * k), "STANDINGS", x + 34.0 * k, y + one * 0.5, see(on(a), 1.0));
                for (i, (t, row)) in list.iter().enumerate() {
                    let yy = y + (i + 1) as f32 * one;
                    rect(out, x, yy + 3.0 * k, wide, one - 3.0 * k, see(mix(deep, INK, if i % 2 == 0 { 0.2 } else { 0.45 }), 0.95));
                    rect(out, x, yy + 3.0 * k, 8.0 * k, one - 3.0 * k, see(hue(*t)[0], 1.0));
                    kit::center(out, Face::Big.at(24.0 * k), &(i + 1).to_string(), x + 36.0 * k, yy + one * 0.5, see(BONE, 1.0));
                    kit::logo(out, *t, x + 84.0 * k, yy + one * 0.5, one * 0.82, 1.0);
                    kit::mid(out, Face::Wide.at(17.0 * k), &club(*t).name, x + 124.0 * k, yy + one * 0.5, see(BONE, 1.0));
                    kit::right(out, Face::Big.at(24.0 * k), row, x + wide - 24.0 * k, yy + one * 0.5, see(LIT, 1.0));
                }
            }
            Shows::Next { clubs, text } => {
                high = (290.0 * k).min(room);
                let one = (high - 54.0 * k) * 0.5;
                for (i, t) in clubs.iter().enumerate() {
                    let yy = y + i as f32 * (one + 54.0 * k);
                    block(out, shape, [x, yy, wide, one], hue(*t)[0]);
                    kit::logo(out, *t, x + 84.0 * k, yy + one * 0.5, one * 0.86, 1.0);
                    kit::mid(out, Face::Big.at(44.0 * k), &club(*t).name, x + 146.0 * k, yy + one * 0.5, see(on(hue(*t)[0]), 1.0));
                }
                rect(out, x, y + one + 4.0 * k, wide, 46.0 * k, see(deep, 0.95));
                kit::center(out, Face::Bold.at(18.0 * k), &format!("{text} / UP NEXT"), x + wide * 0.5, y + one + 27.0 * k, see(BONE, 1.0));
            }
        }
        let same = self.at > 0 && self.parts[self.at - 1].shows == p.shows && matches!(self.parts[self.at - 1].item.scene, Scene::Close(_));
        kit::comes(out, from, [x, y, wide, high], if same { 9.0 } else { self.t - 0.30 }, 99.0, k, a);
    }
}
