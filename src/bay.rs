//! The bay under the stands, as somebody with a camera sees it: pilots in their pods, others who walk about or talk, one
//! who climbs out, and in the corner somebody with a microphone who asks whoever has something to tell. Everybody is made
//! beside the game while it runs, and only bent anew while they are looked at.

use crate::acting::{self, Beat, CALM, FIRM, GRIN, LAUGH, SAD, SHOUT, SMIRK};
use crate::draft::{Player, Said, players, says};
use crate::kit::{self, BONE, Face, INK, LIT, Out, rect, see};
use crate::pilot::{Crew, Sitter};
use crate::stand::{self, Slot, key, lamp, spot};
use glam::{Quat, Vec3};
use margins::actor::{Act, OPEN, Posed, ROUND};
use margins::clay::{Rgb, mix};
use margins::crew::{Look, Suit};
use margins::forge::Paint;
use crate::seat::{ROOT, Seat};
use crate::outlook::Round;
use margins::dash::{self, Dash, Moves};
use margins::pod::{self, FLOOR, PLACES, Pod};
use margins::sets::{self, Props, Set};
use margins::stage::CLUBS;
use margins::talk::{Topic, Words, talks};
use margins::Athlete;
use margins::play::Play;
use russet_core::rigid::Shape;
use russet_ecs::World;
use russet_render::inset::{Inset, Model, Piece, Point, Real};
use russet_render::{Renderer, View};

const fn v(x: f32, y: f32, z: f32) -> Vec3 {
    Vec3::new(x, y, z)
}
const QUARTER: f32 = std::f32::consts::FRAC_PI_2;

/// Who is there: whoever is asked, and those round them.
const STAR: usize = 0;
const ASKS: usize = 1;
const FILMS: usize = 2;
const WALKS: [usize; 2] = [3, 4];
const LEAVES: usize = 5;
const CHATS: [usize; 2] = [6, 7];
/// Those who sit in open pods, and in which.
const SITS: [(usize, usize); 5] = [(8, 1), (9, 0), (10, 2), (11, 4), (12, 5)];
const ALL: usize = 13;
/// Whose pod somebody climbs out of.
const LEFT: usize = 0;

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Shot {
    /// Along the rows.
    Rows,
    /// Somebody opens their pod and leaves it.
    Leaves,
    /// The nth thing that is said.
    Talk(usize),
    /// Whoever it is about in their pod, and whether they like it.
    Close(bool),
}
use Shot::*;

/// What there is to be shown.
#[derive(Clone, Default)]
pub struct Visit {
    pub star: Option<Sitter>,
    /// What they are called, and what they are ("QUARTERBACK, KITES").
    pub name: String,
    pub what: String,
    pub words: Vec<Words>,
    /// Their club's and the other one's.
    pub clubs: [u32; 2],
    pub squads: Vec<Sitter>,
    pub paints: Option<[Paint; 2]>,
    /// What the units of both sides see just now.
    pub round: Option<Round>,
}

/// What somebody did that is worth a word: which robot, what they are called, on which side, their best number.
pub struct Told {
    pub robot: String,
    pub name: String,
    pub side: usize,
    pub line: Option<(String, String)>,
}

impl Visit {
    /// The bay of whoever that is (or of those at home), in this match. `long`: how much they are asked; None: nothing.
    pub fn of(w: &World, crew: &Crew, p: &Play, told: Option<Told>, long: Option<bool>, said: &[String]) -> Visit {
        let side = told.as_ref().map_or(0, |t| t.side.min(1));
        let clubs = [p.clubs[side], p.clubs[1 - side]];
        let club = |c: u32| &CLUBS[c as usize % CLUBS.len()];
        // (What they wear tonight says which colours they play in.)
        let paints = clubs.map(|c| {
            let own = Paint::club(c as usize, false);
            crew.who.iter().find(|s| s.club == c as usize).map_or(own, |s| Paint { base: s.suit.0[0], second: s.suit.0[1], ..own })
        });
        let mut out = Visit { clubs, squads: crew.who.clone(), paints: Some(paints), round: Round::of(w, p, told.as_ref().map(|t| t.robot.as_str()), side as u32), ..Default::default() };
        let Some(t) = told else { return out };
        let robot = margins::stage::who(&t.robot);
        let Some(star) = crew.who.iter().find(|s| s.robot == robot).cloned() else { return out };
        let number = robot.rsplit('_').next().unwrap_or("");
        (out.name, out.what) = (t.name, format!("NO. {number}, {}", club(clubs[0]).name.to_uppercase()));
        if let Some(long) = long {
            // (How their unit is doing, if it is on the field.)
            let parts = &w.resource::<russet_core::grunge::Parts>().0;
            let worn = w.query_ref::<(&Athlete, &Shape)>().find(|(_, s)| parts.get(s.hull_index()).is_some_and(|x| x.name == t.robot)).map(|(a, _)| a.worn);
            let (part, worn) = worn.and_then(|w| w.into_iter().enumerate().max_by(|a, b| a.1.total_cmp(&b.1))).unwrap_or((0, 0.0));
            let quarter = if p.over != 0 { 4 } else { (p.quarter - 1).min(3) };
            out.words = talks(&Topic {
                quarter, ahead: p.score[side] as i32 - p.score[1 - side] as i32, line: t.line, worn, part: margins::wear::SAID[part].into(),
                other: club(clubs[1]).name.clone(), temper: star.temper, seed: key((&star.id, p.seed, p.quarter, p.count)), said: said.to_vec(),
            }, long);
        }
        out.star = Some(star);
        out
    }
}

/// One pose that is kept: whose, where, and where it lies in the model of all that keep still.
struct Kept {
    who: usize,
    act: Act,
    at: Vec3,
    yaw: f32,
    neck: Vec3,
    from: u32,
}

#[derive(Default)]
pub struct Bay {
    room: Slot<Set>,
    props: Slot<Props>,
    pods: [Slot<Pod>; 2],
    dash: Slot<Dash>,
    people: [Slot<Player>; ALL],
    visit: Visit,
    /// Those who sit, once and for all, and the ones who move, in every picture anew.
    still: Option<u32>,
    kept: Vec<Kept>,
    kept_of: u64,
    live: Option<u32>,
    made: Model,
    shots: Vec<(Shot, f32)>,
    at: usize,
    t: f32,
    clock: f32,
    pieces: Vec<Piece>,
    view: Option<View>,
    said: Option<Said>,
    ready: bool,
    /// The domes show what they are to.
    seen: bool,
    asked_out: bool,
    waits: f32,
    /// Whoever belongs to this visit has been asked for.
    asked: bool,
    pub over: bool,
}

fn ease(a: f32, b: f32, x: f32) -> f32 {
    let u = ((x - a) / (b - a)).clamp(0.0, 1.0);
    u * u * (3.0 - 2.0 * u)
}
fn turned(yaw: f32) -> Quat {
    Quat::from_rotation_y(yaw)
}
/// How long it takes to read something (s).
fn reads(t: &str) -> f32 {
    (1.2 + 0.28 * t.split(' ').count() as f32).max(2.4)
}

/// Where the sticks are for somebody who plays: never quite still.
fn steers(clock: f32, much: f32) -> [[f32; 2]; 2] {
    let f = |a: f32, b: f32| (1.5 * (clock * a).sin() * (clock * b + 1.0).sin() * much).clamp(-1.0, 1.0);
    [[f(1.9, 0.7), f(2.6, 1.1)], [f(3.1, 0.9), f(2.2, 1.7)]]
}
/// Both hands on them, their eyes on the screen.
fn plays(clock: f32, much: f32) -> Act {
    let f = |a: f32, b: f32| ((clock * a).sin() * (clock * b + 1.0).sin()) * much;
    let a = Seat::at(clock, steers(clock, much)).act();
    Act { head: a.head + v(0.0, 13.0 * f(0.6, 1.1), 2.0 + 4.0 * f(0.7, 1.3)), ..a }
}

/// How somebody leaves their pod, in it: where they are, and how far it is open. They look the way they go.
fn leaves(t: f32) -> (Beat, f32) {
    let open = 0.10 + 0.90 * ease(0.4, 2.1, t);
    // (Up on their feet before the seat, not in it.)
    let up = v(0.37, FLOOR, 0.0);
    let from = 3.1;
    let b = |at: Vec3, act: Act, yaw: f32| Beat { t, act, at, yaw, face: CALM };
    if t < 1.5 {
        // (A hand lets go of the stick and presses what opens it.)
        let mut a = plays(t, 0.4);
        let u = ease(0.0, 0.35, t) * ease(1.4, 0.9, t);
        a.hands[0][0] += v(0.10, 0.05, -0.12) * u;
        a.head.y -= 24.0 * ease(0.5, 1.3, t);
        return (b(v(0.0, FLOOR, 0.0), a, 0.0), open);
    }
    if t < from {
        // (First to the edge of it, the feet where they are.)
        let mut edge = acting::SIT;
        edge.feet.iter_mut().for_each(|f| f.0.x -= 0.09);
        edge.chest.z -= 14.0;
        let list = [Beat { t: 1.5, ..b(v(0.0, FLOOR, 0.0), acting::SIT, 0.0) }, Beat { t: 1.8, ..b(v(0.09, FLOOR, 0.0), edge, 0.0) }, Beat { t: 2.1, ..b(v(0.13, FLOOR, 0.0), acting::rising(), 0.0) }, Beat { t: 2.6, ..b(up, acting::STAND, -0.35) }, Beat { t: from, ..b(up, acting::STAND, -QUARTER) }];
        return (Beat { t, ..acting::plays(&list, t) }, open);
    }
    let stride = 0.50;
    let far = (t - from) * stride / 0.60 * 0.95;
    // (Over the edge, onto the step, and down.)
    let high = FLOOR - (FLOOR - 0.115) * ease(0.86, 1.16, far) - 0.115 * ease(1.42, 1.72, far);
    let act = acting::STAND.mix(&acting::walking(far / (stride / 0.60), stride), ease(from, from + 0.35, t));
    (b(v(up.x - 0.22 * ease(0.30, 0.95, far), high, far), act, -QUARTER), open)
}

impl Bay {
    /// Has everybody of this match made: not yet looked at, but soon.
    pub fn set(&mut self, visit: Visit) {
        (self.visit, self.asked) = (visit, false);
    }
    /// Whether everybody is there already.
    pub fn made(&self) -> bool {
        self.asked && self.there()
    }
    pub fn has(&self) -> bool {
        self.visit.paints.is_some()
    }
    /// Begins: these pictures, so long each. What is said brings its own.
    pub fn begins(&mut self, visit: Visit, first: &[(Shot, f32)]) {
        (self.visit, self.asked) = (visit, false);
        self.shots = first.to_vec();
        self.shots.extend(self.visit.words.iter().enumerate().map(|(k, w)| (Talk(k), reads(&w.text) + if w.asks { 0.2 } else { 0.7 })));
        (self.at, self.t, self.over, self.ready, self.waits, self.said) = (0, 0.0, self.shots.is_empty(), false, 0.0, None);
        (self.seen, self.asked_out) = (self.visit.round.is_none(), false);
    }
    /// Straight to a moment of one of them (for pictures).
    pub fn jump(&mut self, at: usize, u: f32) {
        self.at = at.min(self.shots.len() - 1);
        self.t = u * self.shots[self.at].1;
        self.clock = 5.0 + self.t + 9.0 * at as f32;
    }
    pub fn many(&self) -> usize {
        self.shots.len()
    }
    /// Who is asked something, if anybody is.
    pub fn asked(&self) -> Option<&str> {
        self.visit.star.as_ref().filter(|_| !self.visit.words.is_empty()).map(|s| s.robot.as_str())
    }
    /// Whether they are being asked just now.
    pub fn talks(&self) -> bool {
        self.shows() && matches!(self.shots.get(self.at), Some((Talk(_), _)))
    }
    /// On to the next one.
    pub fn cut(&mut self) {
        (self.at, self.t) = (self.at + 1, 0.0);
        if self.at >= self.shots.len() {
            (self.at, self.over) = (self.shots.len().saturating_sub(1), true);
        }
    }
    pub fn step(&mut self, dt: f32) {
        self.clock += dt;
        if self.ready {
            self.t += dt;
            if self.shots.get(self.at).is_some_and(|s| self.t > s.1) {
                self.cut();
            }
        } else {
            // (Nobody waits for it for long.)
            self.waits += dt;
            self.over |= self.waits > 4.0;
        }
    }
    pub fn shows(&self) -> bool {
        self.ready && self.view.is_some()
    }

    /// What the renderer has to draw of the field for the domes, and until when.
    pub fn round(&self) -> Option<&Round> {
        self.visit.round.as_ref()
    }
    /// Whether they have been told of it already; from now on they have.
    pub fn told(&mut self) -> bool {
        std::mem::replace(&mut self.asked_out, true)
    }
    pub fn sees(&self) -> bool {
        self.seen
    }
    pub fn has_seen(&mut self) {
        self.seen = true;
    }

    /// Who is who: whoever is asked, those of the bay, and a few of both clubs who aren't asked.
    fn asks(&mut self) {
        let vis = &self.visit;
        let Some([own, others]) = vis.paints else { return };
        self.room.ask(1, || { let (s, m) = pod::bay(); (m, s) });
        self.dash.ask(1, || { let (d, m) = dash::dash(); (m, d) });
        self.props.ask(1, || { let (s, m) = sets::props(); (m, s) });
        for (k, (a, b)) in [(own, others), (others, own)].into_iter().enumerate() {
            self.pods[k].ask(key((a.base, a.second, b.base, b.second)), move || { let (p, m) = pod::pod(&a, &b); (m, p) });
        }
        let star = vis.star.as_ref();
        let rest = |c: u32| vis.squads.iter().filter(move |s| s.club == c as usize && star.is_none_or(|x| x.id != s.id));
        let (mut ours, mut theirs) = (rest(vis.clubs[0]), rest(vis.clubs[1]));
        for (k, slot) in self.people.iter_mut().enumerate() {
            let who = match k {
                STAR => star.or_else(|| vis.squads.first()),
                ASKS | FILMS => None,
                7 | 11 | 12 => theirs.next(),
                _ => ours.next(),
            };
            let (look, suit, club, fine) = match (who, k) {
                (Some(s), _) => (s.look, s.suit, s.club, if k == STAR { 320 } else { 128 }),
                (None, ASKS) => (Look { gear: 0, cut: 5, ..Look::fresh(43, false, 1, 4) }, Suit([[58, 62, 84], [208, 204, 196], [150, 60, 62]]), 0, 256),
                (None, _) => (Look { gear: 0, cut: 4, ..Look::fresh(91 + k as u64, k % 2 == 1, 1, 3) }, Suit([[40, 42, 54], [92, 96, 112], [210, 214, 222]]), 0, 128),
            };
            slot.ask(key((look, suit, fine)), move || players(look, suit, club, fine));
        }
    }
    fn there(&self) -> bool {
        self.room.there() && self.props.there() && self.dash.there() && self.pods.iter().all(|p| p.there()) && self.people.iter().all(|p| p.there())
    }

    /// Whatever has been made is handed over; `looks`: and somebody looks, `wide` over high. `all`: waits for the rest.
    pub fn take(&mut self, r: &mut Renderer, all: bool, looks: Option<f32>) {
        if !self.has() {
            return;
        }
        if self.asked && self.there() {
            // (Nothing new has to come.)
        } else {
            self.asks();
            self.asked = true;
        }
        self.room.take(r, all);
        self.props.take(r, all);
        self.dash.take(r, all);
        self.pods.iter_mut().for_each(|p| { p.take(r, all); });
        // (One of them at a time, or a game that goes on meanwhile would stop short.)
        for p in &mut self.people {
            if p.take(r, all) && !all && looks.is_none() {
                break;
            }
        }
        if !self.there() {
            return;
        }
        let Some(wide) = looks else { return };
        self.sit(r);
        self.ready |= self.still.is_some() && self.seen;
        if self.ready {
            self.scene(r, wide);
        }
    }

    /// Those who only sit there are bent once.
    fn sit(&mut self, r: &mut Renderer) {
        let of = key((&self.visit.clubs, self.visit.star.as_ref().map(|s| &s.id)));
        if self.kept_of == of && self.still.is_some() {
            return;
        }
        let mut m = Model::default();
        let mut kept = Vec::new();
        for (n, (who, place)) in SITS.into_iter().enumerate() {
            let Some((_, p)) = self.people[who].get() else { return };
            let (at, yaw, _) = PLACES[place];
            let act = plays(3.0 * n as f32, 1.0);
            let first = m.points.len();
            m.points.resize(first + p.actor.len(), Point::default());
            let done = p.actor.bend(&act, &mut m.points[first..]);
            let from = m.idx.len() as u32;
            m.idx.extend(p.actor.idx.iter().map(|i| i + first as u32));
            kept.push(Kept { who, act, at: at + Vec3::Y * FLOOR, yaw, neck: done.neck, from });
        }
        let there = match self.still {
            None => { self.still = r.add_model(&m); self.still.is_some() }
            Some(old) => r.swap_model(old, &m),
        };
        if there {
            (self.kept, self.kept_of) = (kept, of);
        }
    }

    fn scene(&mut self, r: &mut Renderer, wide: f32) {
        let (t, clock) = (self.t, self.clock);
        let Some(&(shot, long)) = self.shots.get(self.at) else { return };
        let Some([own, others]) = self.visit.paints else { return };
        let u = (t / long).clamp(0.0, 1.0);
        let colors = [own.base, others.base];
        let mut pieces = Vec::new();
        if let Some((m, s)) = self.room.get() {
            pieces.extend(s.pieces(m, mix(own.base, [255; 3], 0.12)));
        }
        // ---- The pods: most of them stand open a little, those of whoever sits there wide enough to be seen. ----
        let close = matches!(shot, Close(_));
        let gone = matches!(shot, Leaves);
        let (leaver, leaver_open) = leaves(if gone { t + 0.35 } else { 0.0 });
        for (k, (at, yaw, row)) in PLACES.into_iter().enumerate() {
            if let Some((m, p)) = self.pods[row].get() {
                let sits = SITS.iter().any(|s| s.1 == k);
                let open = if k == LEFT && gone { leaver_open } else if sits { [0.88, 0.80, 0.94][k % 3] } else { 0.0 };
                let mut own = p.pieces(m, at, yaw, open, 1.0, colors[row]);
                if let Some(r) = self.visit.round.as_ref().filter(|_| self.seen) {
                    let dome = r.dome(row, k, k == LEFT && gone || close && k == 1);
                    own.iter_mut().filter(|x| p.is_screen(x)).for_each(|x| (x.window, x.tint) = (dome, [0.95; 3]));
                }
                pieces.extend(own);
                if let Some((m, d)) = self.dash.get().filter(|_| open > 0.0) {
                    // (The same cockpit as everywhere, its sticks where the hands of whoever sits there are.)
                    let own = k == LEFT && gone;
                    let sticks = if own {
                        steers(leaver.t, 0.4 * ease(1.5, 1.1, leaver.t))
                    } else if close && k == 1 {
                        steers(clock, ease(1.1, 0.8, t).max(ease(4.0, 4.4, t)))
                    } else {
                        SITS.iter().position(|s| s.1 == k).map_or([[0.0; 2]; 2], |n| steers(3.0 * n as f32, 1.0))
                    };
                    let beat = |j: usize| 0.6 + 0.4 * (clock * [0.9, 1.7, 0.6][j] + (j + k) as f32 * 2.0).sin().signum();
                    let moves = Moves { dials: [0.6, 0.8, 0.4, 0.3], switches: 0b1011010110 >> (k % 3), sticks, alarm: 0.0, keys: std::array::from_fn(beat) };
                    let q = turned(yaw);
                    pieces.extend(d.stands(m, &moves, mix(colors[row], [255; 3], 0.30), at + q * (Vec3::Y * FLOOR - *ROOT), q, if own { ease(1.0, 1.9, leaver.t) } else { 0.0 }));
                }
            }
        }
        // ---- Who moves ----
        let mut acts: Vec<(usize, Beat)> = Vec::new();
        let mut hides: Vec<usize> = Vec::new();
        let step = |k: usize, back: bool, x: f32, from: f32| {
            let stride = 0.56;
            let speed = stride / 0.60;
            let z = from + if back { -1.0 } else { 1.0 } * speed * t;
            (WALKS[k], Beat { t, act: acting::walking(speed * t / speed + 0.3 * k as f32, stride), at: v(x, 0.0, z), yaw: if back { QUARTER } else { -QUARTER }, face: CALM })
        };
        // Two who talk, by the cart.
        let chat = |acts: &mut Vec<(usize, Beat)>, at: Vec3| {
            for (i, who) in CHATS.into_iter().enumerate() {
                let s = if i == 0 { 1.0 } else { -1.0 };
                // (One talks, then the other.)
                let turn = 0.5 + 0.5 * (clock * 0.55 + i as f32 * std::f32::consts::PI).sin();
                let act = acting::talking(&acting::STAND, clock + 7.0 * i as f32, ease(0.35, 0.8, turn));
                acts.push((who, Beat { t, act, at: at + v(0.05, 0.0, s * 0.42), yaw: s * QUARTER + 0.25, face: if turn > 0.6 { [GRIN, CALM][i] } else { [CALM, GRIN][i] } }));
            }
        };
        let mut mic: Option<(Vec3, Quat)> = None;
        let mut speaks: Option<(usize, &Words)> = None;
        let ask_at = (v(0.60, 0.0, 0.56), 2.38f32);
        let (eye, target, fov) = match shot {
            Rows => {
                acts.push(step(0, false, -1.75, -3.6));
                acts.push(step(1, true, -6.35, 3.2));
                chat(&mut acts, v(-2.35, 0.0, 2.75));
                let k = u * u * (3.0 - 2.0 * u);
                (v(1.7 - 0.7 * k, 1.75 - 0.1 * k, 7.2 - 2.4 * k), v(-5.0, 1.15, -1.2 - 0.6 * k), 48.0)
            }
            Leaves => {
                let (at, yaw, _) = PLACES[LEFT];
                let q = turned(yaw);
                acts.push((LEAVES, Beat { at: at + q * leaver.at, yaw: yaw + leaver.yaw, ..leaver }));
                hides.push(9);
                acts.push(step(1, true, -6.35, 1.0));
                chat(&mut acts, v(-2.35, 0.0, 2.75));
                (v(-0.75 - 0.15 * u, 1.50, -0.55 + 0.25 * u), v(-3.75, 1.06, -3.10), 46.0)
            }
            Talk(k) => {
                let w = self.visit.words.get(k);
                let asks = w.is_some_and(|w| w.asks);
                if let Some(w) = w {
                    speaks = Some((if asks { ASKS } else { STAR }, w));
                }
                let ahead = self.visit.words.first().is_some();
                let mood = |a: usize, b: usize| if asks { a } else { b };
                let mut a = acting::talking(&acting::STAND, clock, if asks { 0.0 } else { 0.85 });
                a.head += v(0.0, 9.0, 0.0) * if asks { 1.0 } else { 0.35 };
                let face = if !ahead { CALM } else { mood(CALM, [GRIN, CALM, SMIRK][k / 2 % 3]) };
                acts.push((STAR, Beat { t, act: a, at: Vec3::ZERO, yaw: -0.22, face }));
                // The one with the microphone holds it before whoever speaks.
                let (at, yaw) = ask_at;
                let q = turned(yaw);
                // (Its head near a mouth, the rest of it in their fist.)
                let (tip, along, out) = if asks { (at + q * v(0.215, 1.150, 0.02), q * v(-0.45, 0.89, 0.0), q * v(0.89, 0.45, -0.10)) } else { (v(0.330, 1.110, 0.150), v(-0.62, 0.76, -0.20).normalize(), v(-0.76, -0.62, -0.42)) };
                let mid = tip - along * 0.115;
                let wrist = q.inverse() * (mid - along * 0.035 - out.normalize() * 0.075 - at);
                let fingers = (q.inverse() * out).normalize();
                let back = (q.inverse() * along).cross(fingers).normalize();
                let act = Act { hands: [[wrist, v(-0.4, -0.9, 0.5), fingers, back], acting::STAND.hands[1]], grip: [ROUND, OPEN], ..acting::STAND };
                acts.push((ASKS, Beat { t, act: acting::talking(&act, clock, 0.0), at, yaw, face: mood(GRIN, CALM) }));
                mic = Some((mid, Quat::from_rotation_arc(Vec3::Y, along)));
                acts.push(step(0, false, -1.75, -3.4 + 1.1 * (k % 3) as f32));
                acts.push(step(1, true, -6.35, 4.0 - 1.3 * (k % 2) as f32));
                if k % 2 == 1 {
                    chat(&mut acts, v(-2.75, 0.0, 1.55));
                }
                if asks {
                    (v(2.75 - 0.10 * u, 1.24, -0.55), v(0.10, 1.08, -0.32), 38.0)
                } else if k % 4 == 1 {
                    (v(2.45 - 0.18 * u, 1.16, 0.42), v(0.0, 1.13, -0.34), 34.0)
                } else {
                    (v(1.95 - 0.12 * u, 1.10, 0.14), v(0.0, 1.16, -0.33), 34.0)
                }
            }
            Close(good) => {
                let (at, yaw, _) = PLACES[1];
                let q = turned(yaw);
                hides.push(8);
                // They play, then it is settled, and they are glad of it, or not.
                let on = plays(clock, 1.0);
                let list = if good {
                    [(0.0, on, FIRM), (0.8, on, FIRM), (1.15, acting::seated(&acting::HIGH), SHOUT), (1.7, acting::seated(&acting::FIST), LAUGH), (2.1, acting::seated(&acting::HIGH), LAUGH), (3.0, acting::seated(&acting::FIST), GRIN), (4.4, on, GRIN)]
                } else {
                    [(0.0, on, FIRM), (0.8, on, FIRM), (1.3, acting::seated(&acting::HEAD), acting::GASP), (2.2, acting::seated(&acting::HEAD), SAD), (2.9, acting::seated(&acting::HIDE), SAD), (3.9, on, SAD), (4.6, on, FIRM)]
                };
                let list = list.map(|(t, act, face)| Beat { t, act, at: Vec3::Y * FLOOR, yaw: 0.0, face });
                let b = acting::plays(&list, t);
                acts.push((STAR, Beat { at: at + q * b.at, yaw, ..b }));
                acts.push(step(1, true, -6.35, 2.0));
                (at + q * v(1.02 - 0.10 * u, 1.52, 2.05 - 0.12 * u), at + q * v(0.06, 1.24, 0.02), 40.0)
            }
        };
        for (_, b) in &mut acts {
            b.act = acting::alive(&b.act, clock + b.at.z);
        }
        // ---- Bodies ----
        let mut m = std::mem::take(&mut self.made);
        let all: Vec<(&Player, u32, Beat, usize)> = acts.iter().filter_map(|(k, b)| self.people[*k].get().map(|(m, p)| (p, m, *b, *k))).collect();
        m.points.resize(all.iter().map(|a| a.0.actor.len()).sum(), Point::default());
        m.idx.clear();
        let (mut starts, mut from, mut jobs) = (Vec::new(), 0u32, Vec::new());
        let mut rest = &mut m.points[..];
        for (p, _, b, _) in &all {
            starts.push(m.idx.len() as u32);
            m.idx.extend(p.actor.idx.iter().map(|i| i + from));
            from += p.actor.len() as u32;
            let (mine, more) = rest.split_at_mut(p.actor.len());
            jobs.push((&p.actor, b.act, mine));
            rest = more;
        }
        use rayon::prelude::*;
        let done: Vec<Posed> = stand::hands().install(|| jobs.into_par_iter().map(|(a, act, own)| a.bend(&act, own)).collect());
        let there = !m.idx.is_empty() && match self.live {
            None => { self.live = r.add_model(&m); self.live.is_some() }
            Some(old) => r.swap_model(old, &m),
        };
        let mut speaker = None;
        {
            let mut puts = |p: &Player, own: u32, model: u32, act: &Act, face: usize, at: Vec3, yaw: f32, neck: Vec3, start: u32| {
                let q = turned(yaw);
                pieces.extend(p.actor.pieces(act, start, Piece { model, at, turn: q, shine: stand::CLOTH, ..Default::default() }));
                let neck = at + q * neck;
                let h = act.head;
                let turn = q * Quat::from_rotation_y(h.y.to_radians()) * Quat::from_rotation_z(h.z.to_radians()) * Quat::from_rotation_x(h.x.to_radians());
                pieces.extend(p.man.on(own, neck, turn, face, ((clock + at.z * 3.1 + at.x) % 3.9) < 0.12));
                neck
            };
            for (((p, own, b, k), done), start) in all.iter().zip(&done).zip(&starts) {
                let neck = puts(p, *own, self.live.unwrap_or(0), &b.act, b.face, b.at, b.yaw, done.neck, *start);
                // (What is asked stands beside whoever is asked: there is nothing on that side.)
                if speaks.is_some() && *k == STAR {
                    speaker = Some(neck + v(0.0, 0.17, 0.0));
                }
            }
            for (n, k) in self.kept.iter().enumerate().filter(|k| !hides.contains(&k.1.who) && !(close && k.1.who == 8)) {
                if let Some((own, p)) = self.people[k.who].get() {
                    // (Their head still follows what goes on.)
                    let act = Act { head: plays(clock + 5.0 * n as f32, 1.0).head, ..k.act };
                    puts(p, own, self.still.unwrap_or(0), &act, if n % 2 == 0 { FIRM } else { CALM }, k.at, k.yaw, k.neck, k.from);
                }
            }
        }
        if let (Some((at, turn)), Some((m, p))) = (mic, self.props.get()) {
            pieces.push(Piece { model: m, part: p.mic, at, turn, ..Default::default() });
        }
        let sway = v(0.0, 0.006 * (clock * 0.7).sin(), 0.008 * (clock * 0.43).cos());
        let view = View { eye: eye + sway, target, fov_y_deg: fov, near: 0.05, far: 60.0 };
        let said = speaks.and_then(|(k, w)| {
            let p = speaker?;
            let f = (view.target - view.eye).normalize();
            let side = f.cross(Vec3::Y).normalize();
            let (up, d) = (side.cross(f), p - view.eye);
            let half = (fov * 0.5).to_radians().tan() * d.dot(f);
            let (name, what) = if k == ASKS { ("REPORTER".to_string(), "IN THE PILOT BAY".to_string()) } else { (self.visit.name.clone(), self.visit.what.clone()) };
            Some(Said { name, what, text: w.text.clone(), color: if k == ASKS { [236, 236, 240] } else { own.base }, since: t, head: [0.5 + 0.5 * d.dot(side) / (half * wide), 0.5 - 0.5 * d.dot(up) / half], size: 0.5 * 0.40 / half })
        });
        self.made = m;
        if there {
            (self.pieces, self.view, self.said) = (pieces, Some(view), said);
        }
    }

    /// The picture of it.
    pub fn picture(&self, size: (f32, f32)) -> Option<Inset> {
        let view = self.view.filter(|_| self.ready)?;
        let [own, others] = self.visit.paints?;
        let shot = self.shots.get(self.at)?.0;
        let mut i = stand::lit([size.0, size.1], view, [8, 9, 14], self.pieces.clone());
        let (a, b) = (mix(own.base, [255; 3], 0.20), mix(others.base, [255; 3], 0.20));
        let dim = |c: Rgb, by: f32| c.map(|c| (c as f32 / 255.0).powf(2.2) * by);
        i.key = v(0.66, 0.60, 0.40).normalize();
        i.rim = v(-0.80, 0.42, -0.42).normalize();
        // (A pod's screen throws its own light on whoever sits there.)
        let glow = |k: usize, by: f32| { let (at, yaw, _) = PLACES[k]; lamp(at + turned(yaw) * v(0.45, 1.55, -0.25), 3.0, [176, 214, 236], by) };
        let (mid, reach, lamps, light) = match shot {
            Talk(_) => (v(-0.2, 1.0, 0.0), 2.8, [spot(v(1.6, 3.6, 1.4), v(0.0, 1.0, 0.0), 26.0, 6.5, [255, 236, 206], 11.0), glow(1, 1.5), glow(2, 1.5), spot(v(-1.6, 3.4, -1.8), v(0.1, 1.2, 0.0), 24.0, 6.0, a, 10.0)], 0.60),
            Close(_) => { let (at, yaw, _) = PLACES[1]; (at + v(0.0, 1.1, 0.0), 2.6, [glow(1, 0.75), lamp(at + turned(yaw) * v(0.9, 1.9, 1.5), 3.0, mix(a, [255; 3], 0.45), 0.60), glow(2, 1.2), lamp(v(-8.6, 3.0, 0.0), 5.0, b, 2.0)], 0.62) }
            Rows => (v(-3.6, 0.8, 0.8), 7.5, [glow(0, 1.6), glow(1, 1.6), glow(2, 1.6), lamp(v(-8.2, 3.2, 0.0), 7.0, b, 3.0)], 0.95),
            Leaves => (v(-3.4, 0.9, -2.8), 5.0, [glow(0, 2.2), glow(1, 1.4), lamp(v(-2.2, 3.4, -2.6), 5.5, [255, 232, 200], 2.6), lamp(v(-8.2, 3.2, -4.0), 7.0, b, 3.0)], 0.95),
        };
        i.real = Some(Real {
            key: [1.20 * light, 1.12 * light, 1.02 * light],
            sky: if matches!(shot, Rows | Leaves) { [0.225, 0.250, 0.365] } else { [0.170, 0.195, 0.300] },
            ground: [0.095, 0.092, 0.120],
            rim: dim(a, 0.55),
            haze: dim(mix(a, [120, 140, 190], 0.5), 0.050).map(|x| x + 0.010),
            thick: 0.045,
            beams: 0.40,
            soft: 0.05,
            lamps,
            ..stand::real(mid, reach)
        });
        Some(i)
    }

    /// What lies over it: what is said, and what one looks at.
    pub fn over_it(&self, size: (f32, f32), k: f32, out: &mut Out) {
        if !self.shows() {
            rect(out, 0.0, 0.0, size.0, size.1, see(INK, 1.0));
            return;
        }
        match self.shots.get(self.at).map(|s| s.0) {
            Some(Close(_)) => {
                let t = Face::Big.at(58.0 * k);
                let (x, y) = (64.0 * k, size.1 - 178.0 * k);
                let wide = kit::wide(t, &self.visit.name).max(kit::wide(Face::Mono.at(18.0 * k), &self.visit.what)) + 60.0 * k;
                let come = ease(0.1, 0.45, self.t);
                rect(out, x, y, wide * come, 104.0 * k, see(INK, 0.88));
                rect(out, x, y, 8.0 * k, 104.0 * k * come, see(self.visit.paints.map_or(LIT, |p| p[0].base), 1.0));
                if self.t > 0.25 {
                    kit::mid(out, t, &kit::decode(&self.visit.name, self.t - 0.25), x + 30.0 * k, y + 38.0 * k, see(LIT, 1.0));
                    kit::mid(out, Face::Mono.at(18.0 * k), &self.visit.what, x + 30.0 * k, y + 80.0 * k, see(BONE, 0.8));
                }
            }
            Some(Rows | Leaves) if self.at == 0 => {
                let t = Face::Wide.at(22.0 * k);
                let word = "THE PILOT BAY";
                let (x, y) = (64.0 * k, size.1 - 124.0 * k);
                let come = ease(0.2, 0.55, self.t);
                rect(out, x, y, (kit::wide(t, word) + 48.0 * k) * come, 48.0 * k, see(LIT, 1.0));
                if self.t > 0.35 {
                    kit::mid(out, t, &kit::decode(word, self.t - 0.35), x + 24.0 * k, y + 24.0 * k, see(INK, 1.0));
                }
            }
            _ => {}
        }
        if let Some(s) = &self.said {
            says(s, size, k, out);
        }
    }
}
