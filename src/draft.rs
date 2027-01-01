//! The night of the draft, as somebody with a camera sees it: a club's speaker at the desk, then whoever was chosen as
//! they hear it, in the building or at home, the walk to the stage, their unit's head in its new paint, and what they
//! have to say, in large letters beside their head. Whoever comes next is made while this one is still talking.

use crate::acting::{self, Beat, CALM, FIRM, GRIN, SMIRK, UP, plays};
use crate::kit::{self, BONE, Face, INK, LIT, Out, rect, see};
use crate::stand::{self, Bot, Man, Slot, key, lamp, spot};
use glam::{Quat, Vec3};
use margins::actor::{Act, Actor, Posed};
use margins::clay::{Rgb, mix};
use margins::coats::Tag;
use margins::crew::{Look, Suit};
use margins::forge::{Paint, Spec};
use margins::league::people::BARE;
use margins::league::speech::{Feel, Night};
use margins::league::{League, people};
use margins::sets::{self, Props, SOFA, Set, Shows};
use margins::stage::CLUBS;
use margins::unit::Bent;
use russet_render::inset::{Inset, Lamp, Model, Piece, Point, Real};
use russet_render::{Renderer, UiShape, View};
use std::sync::Arc;

const fn v(x: f32, y: f32, z: f32) -> Vec3 {
    Vec3::new(x, y, z)
}

/// Whoever is chosen, as far as a picture needs to know.
#[derive(Clone)]
pub struct Who {
    pub night: Night,
    pub name: String,
    pub what: String,
    look: Look,
    spec: Spec,
    tag: Tag,
    paint: Paint,
    suit: Suit,
    year: u32,
    /// Left-handed.
    left: bool,
    /// Everybody wants to see all of it: an early one, one of one's own, or one that nobody saw coming (and why).
    pub special: bool,
    pub why: &'static str,
    /// Only the announcement.
    pub brief: bool,
}

impl Who {
    pub fn of(l: &League, night: Night) -> Who {
        let (p, kit) = (l.p(night.uid), l.kit(Some(night.club)));
        // (What they came in is their own, not a club's yet.)
        let c = |k: u64| { const OWN: [Rgb; 10] = [[36, 38, 58], [196, 60, 78], [232, 224, 206], [58, 112, 156], [226, 166, 70], [92, 70, 130], [66, 130, 110], [214, 118, 150], [120, 124, 146], [44, 78, 70]]; OWN[((night.seed ^ night.uid as u64 * 2654435761) >> k) as usize % 10] };
        Who { name: p.name(), what: p.pos.name().into(), look: p.look, spec: p.spec, tag: Tag { number: p.number.max(1), team: CLUBS[night.club as usize % CLUBS.len()].name.to_uppercase(), ..p.tag() }, paint: kit.paint.on(p.skeleton()), suit: Suit([c(3), c(11), c(19)]), year: night.pick.year, special: false, why: "", brief: false, left: p.lefty(), night }
    }
    fn color(&self) -> Rgb {
        self.paint.base
    }
}

#[derive(Clone, Copy, PartialEq, Debug)]
enum Shot {
    /// The hall, and the screen that turns.
    Hall,
    /// The speaker, with one of the things they say.
    Call(usize),
    /// How they hear it: where they wait, or at home.
    Hears,
    Walk,
    /// They are handed its head.
    Head,
    /// One of the things they say, on the stage or at home.
    Says(usize),
}
use Shot::*;

/// How long it takes to read something (s).
pub fn reads(t: &str) -> f32 {
    (1.1 + 0.29 * t.split(' ').count() as f32).max(2.4)
}

fn list(n: &Night) -> Vec<(Shot, f32)> {
    let mut out = Vec::new();
    if !n.short {
        out.push((Hall, 2.8));
    }
    out.extend(n.calls.iter().enumerate().map(|(k, t)| (Call(k), reads(t) + 0.3)));
    let long = match n.feel { Feel::Tears | Feel::Shock => 6.4, Feel::Still | Feel::Cool => 5.2, _ => 4.8 };
    out.push((Hears, if n.short { long - 0.9 } else { long }));
    if !n.home {
        if !n.short {
            out.push((Walk, 3.9));
        }
        out.push((Head, 4.6));
    }
    out.extend(n.says.iter().enumerate().map(|(k, t)| (Says(k), reads(t) + 0.8)));
    out
}

/// Somebody who can move.
pub struct Player {
    pub man: Man,
    pub actor: Actor,
}
fn player(look: Look, suit: Suit) -> (Model, Player) {
    players(look, suit, 0, 320)
}
/// The same, their face so fine (dots).
pub fn players(look: Look, suit: Suit, club: usize, fine: usize) -> (Model, Player) {
    let (a, (m, man)) = rayon::join(|| Actor::new(&look, &suit), || stand::head(&look, &suit, club, &acting::mine(&look), fine));
    (m, Player { man, actor: a })
}

/// Everybody and everything of one night.
#[derive(Default)]
struct Cast {
    who: Option<Arc<Who>>,
    speaker: Slot<Player>,
    chosen: Slot<Player>,
    friends: [Slot<Player>; 3],
    screens: [Slot<()>; 2],
    home: Slot<Set>,
    /// Their unit in its paint, and as it was.
    unit: Slot<Bot>,
    bare: Slot<Bot>,
}

impl Cast {
    fn asks(&mut self) {
        let Some(w) = self.who.clone() else { return };
        let n = &w.night;
        let id = |k: u32| key((n.uid, n.club, n.n, k, n.seed));
        let (look, own) = (n.voice.2, Suit([mix(w.paint.base, w.paint.dark, 0.45), w.paint.second, w.paint.third]));
        self.speaker.ask(key((look, own)), move || player(look, own));
        let (look, own) = (w.look, w.suit);
        self.chosen.ask(id(1), move || player(look, own));
        for (k, s) in self.friends.iter_mut().enumerate() {
            if let Some(f) = n.friends.get(k) {
                let (look, own) = (f.look, f.suit);
                s.ask(id(10 + k as u32), move || player(look, own));
            }
        }
        let c = [w.paint.base, w.paint.second, w.paint.dark];
        let at = format!("ROUND {}, PICK {}", n.pick.round, n.n);
        let (a, b, club) = (w.clone(), w.clone(), n.club);
        self.screens[0].ask(key((n.club, c, &at)), move || (sets::screen(Shows::In(club), c, "", &at), ()));
        self.screens[1].ask(id(3), move || {
            let k = &CLUBS[b.night.club as usize % CLUBS.len()];
            (sets::screen(Shows::Whom(b.night.club), c, &b.name, &format!("{} / {}", b.what, k.name)), ())
        });
        // (Of the one in its paint only the head is seen, but from up close.)
        self.unit.ask(id(4), move || stand::bot_with(a.spec, &a.paint, a.tag.clone(), [0.03, 0.0010]));
        if n.home {
            let (seed, spec) = (n.seed, w.spec);
            self.home.ask(id(5), move || { let (s, m) = sets::home(seed); (m, s) });
            self.bare.ask(id(6), move || stand::bot(spec, &Paint { number: BARE.base, edge: BARE.base, ..BARE }, 0, 0.0018));
        }
    }
    fn there(&self) -> bool {
        let Some(w) = &self.who else { return false };
        let n = &w.night;
        self.speaker.there() && self.chosen.there() && self.friends.iter().take(n.friends.len()).all(|f| f.there()) && self.screens.iter().all(|s| s.there()) && self.unit.there() && (!n.home || self.home.there() && self.bare.there())
    }
    fn take(&mut self, r: &mut Renderer, all: bool) {
        self.speaker.take(r, all);
        self.chosen.take(r, all);
        self.friends.iter_mut().for_each(|f| { f.take(r, all); });
        self.screens.iter_mut().for_each(|s| { s.take(r, all); });
        self.home.take(r, all);
        self.unit.take(r, all);
        self.bare.take(r, all);
    }
}

/// Something that is said: by whom, what they are, the words, whose colour, how long ago it began, and where their head
/// is (a share of the picture).
pub struct Said {
    pub name: String,
    pub what: String,
    pub text: String,
    pub color: Rgb,
    pub since: f32,
    pub head: [f32; 2],
    /// How large that is (a share of the picture's height).
    pub size: f32,
}

#[derive(Default)]
pub struct Draft {
    hall: Slot<Set>,
    lounge: Slot<Set>,
    props: Slot<Props>,
    /// Those who come along with a camera, a lamp and a microphone.
    crew: [Slot<Player>; 2],
    casts: [Cast; 2],
    /// Which of the two it is.
    n: usize,
    shots: Vec<(Shot, f32)>,
    at: usize,
    t: f32,
    clock: f32,
    /// All bodies there are in this picture, in one model.
    bodies: Option<u32>,
    made: Model,
    pieces: Vec<Piece>,
    view: Option<View>,
    said: Option<Said>,
    ready: bool,
    /// How long it has been waiting for somebody to be made.
    waits: f32,
    pub over: bool,
}

/// What is drawn of a scene, before the bodies are bent.
struct Stage<'a> {
    acts: Vec<(&'a Player, u32, Beat)>,
    pieces: Vec<Piece>,
}
impl<'a> Stage<'a> {
    fn put(&mut self, s: &'a Slot<Player>, b: Beat) {
        if let Some((m, p)) = s.get() {
            self.acts.push((p, m, b));
        }
    }
}

pub fn turned(yaw: f32) -> Quat {
    Quat::from_rotation_y(yaw)
}

/// Where the middle of a head is in a picture (a share of it), and how large it is there.
pub fn seen(view: &View, p: Vec3, wide: f32) -> ([f32; 2], f32) {
    let f = (view.target - view.eye).normalize();
    let side = f.cross(Vec3::Y).normalize();
    let (up, d) = (side.cross(f), p - view.eye);
    let half = (view.fov_y_deg * 0.5).to_radians().tan() * d.dot(f);
    ([0.5 + 0.5 * d.dot(side) / (half * wide), 0.5 - 0.5 * d.dot(up) / half], 0.5 * 0.40 / half)
}

/// Bends all of these, together in one model, and puts their heads on: what there is to draw, where the middle of each
/// head is, and whether the graphics card had room for it (if not, the picture before this one is good enough).
pub fn bodies_of(r: &mut Renderer, m: &mut Model, bodies: &mut Option<u32>, acts: &[(&Player, u32, Beat)], clock: f32) -> (Vec<Piece>, Vec<Vec3>, bool) {
    m.points.resize(acts.iter().map(|a| a.0.actor.len()).sum(), Point::default());
    m.idx.clear();
    let mut starts = Vec::new();
    let mut from = 0u32;
    for (p, _, _) in acts {
        starts.push(m.idx.len() as u32);
        m.idx.extend(p.actor.idx.iter().map(|i| i + from));
        from += p.actor.len() as u32;
    }
    let mut rest = &mut m.points[..];
    let mut jobs = Vec::new();
    for (p, _, b) in acts {
        let (own, more) = rest.split_at_mut(p.actor.len());
        jobs.push((&p.actor, &b.act, own));
        rest = more;
    }
    use rayon::prelude::*;
    let done: Vec<Posed> = stand::hands().install(|| jobs.into_par_iter().map(|(a, act, own)| a.bend(act, own)).collect());
    let there = !m.idx.is_empty() && match *bodies {
        None => {
            *bodies = r.add_model(m);
            bodies.is_some()
        }
        Some(old) => r.swap_model(old, m),
    };
    let model = bodies.unwrap_or(0);
    let (mut pieces, mut heads) = (Vec::new(), Vec::new());
    for (((p, own, b), done), start) in acts.iter().zip(&done).zip(&starts) {
        let q = turned(b.yaw);
        pieces.extend(p.actor.pieces(&b.act, *start, Piece { model, at: b.at, turn: q, shine: stand::CLOTH, ..Default::default() }));
        let neck = b.at + q * done.neck;
        let h = b.act.head;
        let turn = q * Quat::from_rotation_y(h.y.to_radians()) * Quat::from_rotation_z(h.z.to_radians()) * Quat::from_rotation_x(h.x.to_radians());
        let blink = ((clock + b.at.z * 3.1 + b.at.x) % 3.9) < 0.12;
        pieces.extend(p.man.on(*own, neck, turn, b.face, blink));
        heads.push(neck + v(0.0, 0.17, 0.0));
    }
    (pieces, heads, there)
}
/// So much larger is a unit's head in somebody's hands: it has to hold its own beside theirs.
const GROWN: f32 = 1.45;
const QUARTER: f32 = std::f32::consts::FRAC_PI_2;

impl Draft {
    /// This one is next; `now`: at once.
    pub fn shows(&mut self, w: Who, now: bool) {
        let k = if now { self.n } else { 1 - self.n };
        let same = |c: &Cast, w: &Who| c.who.as_ref().is_some_and(|x| (x.night.uid, x.night.n) == (w.night.uid, w.night.n));
        if now && same(&self.casts[1 - self.n], &w) {
            // (Somebody saw them coming.)
            self.n = 1 - self.n;
            self.casts[self.n].who = Some(Arc::new(w.clone()));
        } else if !same(&self.casts[k], &w) {
            self.casts[k].who = Some(Arc::new(w.clone()));
        }
        if now {
            self.shots = if w.brief { vec![(Call(w.night.calls.len() - 1), reads(&w.night.calls[w.night.calls.len() - 1]) * 0.8)] } else { list(&w.night) };
            (self.at, self.t, self.over, self.ready, self.waits) = (0, 0.0, false, false, 0.0);
        }
    }
    /// It has begun: everybody is there.
    pub fn started(&self) -> bool {
        self.ready
    }
    pub fn has(&self) -> bool {
        self.casts[self.n].who.is_some()
    }
    /// Their name has been called.
    pub fn named(&self) -> bool {
        let Some(w) = self.who() else { return false };
        self.over || (self.at > 0 || self.t > 0.0) && self.shots.get(self.at).is_some_and(|s| match s.0 {
            Hall => false,
            Call(k) => k + 1 >= w.night.calls.len(),
            _ => true,
        })
    }
    pub fn forgets(&mut self) {
        self.casts.iter_mut().for_each(|c| c.who = None);
        (self.over, self.ready, self.said) = (false, false, None);
        self.shots.clear();
    }
    pub fn who(&self) -> Option<&Who> {
        self.casts[self.n].who.as_deref()
    }
    /// How many shots there are; and straight to a moment of one of them (for pictures).
    pub fn many(&self) -> usize {
        self.shots.len()
    }
    pub fn jump(&mut self, at: usize, u: f32) {
        self.at = at.min(self.shots.len() - 1);
        self.t = u * self.shots[self.at].1;
        self.clock = 3.0 + self.t + at as f32 * 7.0;
        (self.ready, self.waits, self.over) = (false, 9.0, false);
    }
    /// On to the next shot.
    pub fn cut(&mut self) {
        if self.ready {
            self.on_with();
        }
    }
    fn on_with(&mut self) {
        (self.at, self.t) = (self.at + 1, 0.0);
        if self.at >= self.shots.len() {
            (self.at, self.over) = (self.shots.len().saturating_sub(1), true);
        }
    }
    /// (For tests, where nothing is drawn: as if everybody had been made.)
    #[cfg(test)]
    pub fn are_there(&mut self) {
        self.ready = true;
    }
    /// The rest of this one isn't watched.
    pub fn ends(&mut self) {
        self.over = true;
    }

    fn asks(&mut self) {
        self.hall.ask(1, || { let (s, m) = sets::hall(); (m, s) });
        self.lounge.ask(1, || { let (s, m) = sets::lounge(); (m, s) });
        self.props.ask(1, || { let (s, m) = sets::props(); (m, s) });
        for (k, s) in self.crew.iter_mut().enumerate() {
            let look = Look { gear: 0, cut: 4, ..Look::fresh(91 + k as u64, k == 1, 1, 3 + 2 * k as u8) };
            s.ask(1, move || player(look, Suit([[40, 42, 54], [92, 96, 112], [210, 214, 222]])));
        }
        self.casts[self.n].asks();
        if self.casts[self.n].there() {
            self.casts[1 - self.n].asks();
        }
    }

    /// `seen`: somebody has a window with it on their page; else it goes by without anybody being made for it.
    pub fn step(&mut self, dt: f32, seen: bool) {
        self.clock += dt;
        // (Nor does it stand still because somebody can't be made.)
        if self.ready || !seen || self.waits > 15.0 {
            self.t += dt;
            while self.shots.get(self.at).is_some_and(|s| self.t > s.1) && !self.over {
                let more = self.t - self.shots[self.at].1;
                self.on_with();
                self.t = more;
            }
        } else {
            self.waits += dt;
        }
    }

    /// Has everything made, and the bodies bent for this picture (`all`: waits for whatever is still missing).
    pub fn take(&mut self, r: &mut Renderer, all: bool, wide: f32) {
        if !self.has() {
            return;
        }
        loop {
            self.asks();
            self.hall.take(r, all);
            self.lounge.take(r, all);
            self.props.take(r, all);
            self.crew.iter_mut().for_each(|c| { c.take(r, all); });
            self.casts.iter_mut().for_each(|c| c.take(r, all));
            let there = self.hall.there() && self.lounge.there() && self.props.there() && self.crew.iter().all(|c| c.there()) && self.casts[self.n].there();
            // (The card before it stays for a moment, however quick everything was.)
            self.ready |= there && (self.waits > 0.7 || self.at > 0);
            if there || !all {
                break;
            }
        }
        if self.ready {
            self.scene(r, wide);
        }
    }

    /// Who is where in this picture, who looks, and what is said.
    fn scene(&mut self, r: &mut Renderer, wide: f32) {
        let (t, clock) = (self.t, self.clock);
        let Some(&(shot, long)) = self.shots.get(self.at) else { return };
        let (mut m, mut bodies) = (std::mem::take(&mut self.made), self.bodies);
        let cast = &self.casts[self.n];
        let Some(w) = cast.who.clone() else { return };
        let n = &w.night;
        let color = w.color();
        // (Whoever is left-handed does it all the other way round.)
        let left = w.left;
        let own_way = |a: Act| if left { a.mirrored() } else { a };
        let u = (t / long).clamp(0.0, 1.0);
        let mut s = Stage { acts: Vec::new(), pieces: Vec::new() };
        let mut said: Option<(usize, String, String, String)> = None;
        let prop = |part: fn(&Props) -> [u32; 2], at: Vec3, turn: Quat| self.props.get().map(|(m, p)| Piece { model: m, part: part(p), at, turn, ..Default::default() });
        let stand_ = |act: Act, at: Vec3, yaw: f32, face: usize| Beat { t, act: acting::alive(&act, clock), at, yaw, face };
        // The middle of a unit's head, held somewhere.
        let mut head: Option<(Vec3, Quat)> = None;
        // (While somebody speaks, the screen behind them goes dark.)
        let first = self.at == 0 || !matches!(self.shots[self.at - 1].0, Call(_) | Says(_));
        let quiet = match shot { Call(_) | Says(_) if first => (t / 0.7).clamp(0.0, 1.0), Call(_) | Says(_) => 1.0, _ => 0.0 };
        let hall = |s: &mut Stage, k: usize| {
            if let Some((m, h)) = self.hall.get() {
                s.pieces.extend(h.pieces(m, color));
            }
            if let Some((m, _)) = cast.screens[k].get() {
                s.pieces.push(Piece { model: m, part: [0, 6], cells: [[0.0; 2], [0.0, 0.5]], mix: quiet, ..Default::default() });
            }
        };
        // (Speakers stand on something: a desk is made for somebody taller.)
        let desk = v(0.05, 0.16, 0.0);
        let top = sets::DESK_HIGH + 0.022 - desk.y;
        let reach = cast.speaker.get().map_or(0.2, |(_, p)| p.actor.reach());
        let calls = |k: usize| (0usize, n.voice.0.clone(), format!("{}, {}", n.voice.1, CLUBS[n.club as usize % CLUBS.len()].name), n.calls[k].clone());
        let (eye, at, fov): (Vec3, Vec3, f32) = match shot {
            Hall => {
                hall(&mut s, 0);
                s.put(&cast.speaker, stand_(acting::speaking(0.0, top, reach), desk, 0.0, CALM));
                let k = u * u * (3.0 - 2.0 * u);
                (v(10.6 - 3.4 * k, 1.75 - 0.15 * k, 2.6 - 1.6 * k), v(-1.0, 1.55, 0.35), 36.0)
            }
            Call(k) => {
                hall(&mut s, if k > 0 || n.calls.len() == 1 && u > 0.55 { 1 } else { 0 });
                let ends = k + 1 == n.calls.len();
                s.put(&cast.speaker, stand_(acting::speaking(clock, top, reach), desk, 0.0, if ends && u > 0.5 { GRIN } else { CALM }));
                if let Some(p) = prop(|p| p.card, v(0.42, sets::DESK_HIGH + 0.026, 0.0), turned(0.06)) {
                    s.pieces.push(p);
                }
                said = Some(calls(k));
                if ends && n.calls.len() > 1 { (v(3.15 - 0.25 * u, 1.20, 0.55), v(0.0, 1.20, -0.42), 32.0) } else { (v(3.7 - 0.3 * u, 1.05, -0.95), v(0.0, 1.22, -0.50), 34.0) }
            }
            Hears if !n.home => {
                if let Some((m, h)) = self.lounge.get() {
                    s.pieces.extend(h.pieces(m, color));
                }
                let list = acting::reacts(n.feel, if n.feel == Feel::Cool { &acting::LOUNGE } else { &acting::WAIT });
                let b = plays(&list, t);
                s.put(&cast.chosen, Beat { act: acting::alive(&own_way(b.act), clock), at: b.at + v(SOFA, 0.0, 0.0), ..b });
                for (k, f) in cast.friends.iter().take(n.friends.len()).enumerate() {
                    // (Two beside them, one behind the sofa.)
                    let b = acting::cheers(k, if k < 2 { &acting::SIT } else { &acting::STAND }, t, clock);
                    let far = if n.feel == Feel::Cool { 1.24 } else { 1.0 };
                    let z = [0.70f32 * far, -0.70 * far, 0.32][k];
                    let x = if k < 2 { SOFA } else { -0.86 };
                    let toward = [0.55f32, -0.55, -0.15][k] * ((t - 1.6) / 0.6).clamp(0.0, 1.0);
                    s.put(f, Beat { act: acting::alive(&b.act, clock + k as f32), at: b.at + v(x, 0.0, z), yaw: toward, ..b });
                }
                let up = ((t - 1.2) / 2.2).clamp(0.0, 1.0);
                let up = up * up * (3.0 - 2.0 * up);
                (v(3.7 - 0.2 * u, 1.25 + 0.15 * up, 0.75 - 0.25 * u), v(0.1, 0.80 + 0.28 * up, 0.0), 36.0)
            }
            Hears => {
                let b = self.at_home(&mut s, cast, n, t, clock, None, &mut None);
                let lens = prop(|p| p.camera, Vec3::ZERO, Quat::IDENTITY).is_some();
                self.follows(&mut s, clock, lens, b.at.z);
                let up = ((t - 1.0) / 2.2).clamp(0.0, 1.0);
                (v(4.15 - 0.25 * u, 1.22 + 0.14 * up, -0.95 + 0.20 * u), v(0.2, 0.78 + 0.18 * up, 0.02), 40.0)
            }
            Walk => {
                hall(&mut s, 1);
                let stride = 0.56;
                let speed = stride / 0.60 * 1.0;
                let z = (1.32 + speed * (long - 0.45 - t)).max(1.32);
                let gone = ((long - 0.45 - t) / 0.35).clamp(0.0, 1.0);
                let phase = -(z - 1.32) / (stride / 0.60);
                let mut act = acting::walking(phase, stride).mix(&acting::STAND, 1.0 - gone);
                if n.feel == Feel::Show || n.feel == Feel::Burst {
                    // (For everybody who has come.)
                    let up = ((t - 0.8) / 0.4).clamp(0.0, 1.0) * ((3.0 - t) / 0.4).clamp(0.0, 1.0);
                    let wave = acting::HIGH.hands[0];
                    act.hands[0] = std::array::from_fn(|k| act.hands[0][k].lerp(wave[k] + if k == 0 { v(0.0, 0.0, 0.05 * (clock * 9.0).sin()) } else { Vec3::ZERO }, up));
                }
                let act = own_way(act);
                let face = match n.feel { Feel::Fist | Feel::Still => FIRM, Feel::Cool => SMIRK, _ => GRIN };
                s.put(&cast.chosen, Beat { t, act: acting::alive(&act, clock), at: v(-0.02, 0.0, z), yaw: QUARTER, face });
                let mid = v(0.30, 0.985, 0.0);
                let place = v(-0.02, 0.0, 0.52);
                s.put(&cast.speaker, stand_(acting::holding(&acting::STAND, mid, 0.165), place, -QUARTER, GRIN));
                head = Some((place + turned(-QUARTER) * mid, turned(0.0)));
                (v(3.7, 1.12, 0.15 + 0.10 * (z - 1.32)), v(0.0, 0.92, 0.95 + 0.80 * (z - 1.32)), 36.0)
            }
            Head => {
                hall(&mut s, 1);
                // From one's hands into the other's, and then up for everybody to see.
                let (a, b) = (v(-0.02, 0.0, 0.52), v(-0.02, 0.0, 1.32));
                let given = ((t - 0.35) / 1.1).clamp(0.0, 1.0);
                let given = given * given * (3.0 - 2.0 * given);
                let front = ((t - 1.7) / 0.7).clamp(0.0, 1.0);
                let front = front * front * (3.0 - 2.0 * front);
                let lift = ((t - 2.5) / 0.6).clamp(0.0, 1.0) * if matches!(n.feel, Feel::Still | Feel::Tears) { 0.0 } else { 1.0 };
                let lift = lift * lift * (3.0 - 2.0 * lift);
                let yaw = QUARTER * (1.0 - front);
                let own = v(0.300, 0.985, 0.0).lerp(v(0.200, 1.335, if left { -0.375 } else { 0.375 }), lift);
                let from = a + turned(-QUARTER) * v(0.300, 0.985, 0.0);
                let to = b + turned(yaw) * own;
                let p = from.lerp(to, given) + v(0.0, 0.03 * (given * std::f32::consts::PI).sin(), 0.0);
                let q = turned(0.0);
                // (Both have a hand on it for a moment.)
                let reach = |root: Vec3, yaw: f32, much: f32, base: &Act| {
                    let mid = turned(-yaw) * (p - root);
                    let held = acting::holding(base, mid, 0.165);
                    base.mix(&held, much)
                };
                let mut there = reach(b, yaw, (t / 0.45).clamp(0.0, 1.0), &acting::STAND);
                // (Up on one hand, the other one in the air.)
                let mid = turned(-yaw) * (p - b);
                let mid = if left { v(mid.x, mid.y, -mid.z) } else { mid };
                let shown = Act { hands: [[mid + v(-0.02, -0.165, -0.02), v(-0.5, -0.8, 0.6), v(0.45, 0.15, 0.85), v(0.15, -1.0, 0.0)], acting::FIST.hands[0].map(|h| v(h.x, h.y, -h.z))], grip: [margins::actor::OPEN, margins::actor::SHUT], chest: v(5.0, 6.0, 4.0), ..there };
                there = there.mix(&own_way(shown), lift);
                there.head = v(0.0, 0.0, -14.0 * (1.0 - front) - 6.0 * (1.0 - lift) + 8.0 * lift);
                let face = if t < 1.7 { CALM } else { match n.feel { Feel::Still => CALM, Feel::Cool => SMIRK, Feel::Tears | Feel::Shock => acting::SAD, Feel::Fist => FIRM, _ => acting::LAUGH } };
                s.put(&cast.chosen, Beat { t, act: acting::alive(&there, clock), at: b, yaw, face });
                let gives = reach(a, -QUARTER, (1.0 - (given - 0.75) / 0.25).clamp(0.0, 1.0), &acting::STAND);
                let claps = ((t - 1.9) / 0.4).clamp(0.0, 1.0);
                s.put(&cast.speaker, stand_(gives.mix(&acting::clapping(&acting::STAND, clock), claps), a, -QUARTER * (1.0 - 0.45 * front), GRIN));
                head = Some((p, q));
                (v(3.0 - 0.25 * u, 1.18 + 0.10 * lift, 0.95 + 0.30 * front), v(0.0, 1.05 + 0.10 * lift, 0.90 + 0.25 * front), 34.0)
            }
            // About their unit: from below its head, and they look down at it.
            Says(k) if k == n.unit && !n.home => {
                hall(&mut s, 1);
                let (root, yaw) = (v(0.10, 0.0, 1.32), -0.06);
                let mid = v(0.315, 0.760 + 0.008 * (clock * 0.9).sin(), 0.0);
                let mut act = acting::holding(&acting::STAND, mid, 0.165);
                act.chest += v(0.0, 0.0, -7.0);
                act.head = v(2.0 * (clock * 0.7).sin(), 3.0 * (clock * 0.5).sin(), -25.0 + 2.5 * (clock * 1.3).sin());
                s.put(&cast.chosen, stand_(act, root, yaw, acting::FOND));
                head = Some((root + turned(yaw) * mid, turned(yaw + 0.10) * Quat::from_rotation_z(0.16)));
                said = Some((0, w.name.clone(), w.what.clone(), n.says[k].clone()));
                (v(1.50 - 0.10 * u, 0.56 + 0.03 * u, 0.86), v(0.10, 1.02, 1.08), 46.0)
            }
            Says(k) if k == n.unit => {
                let mut looks = None;
                self.at_home(&mut s, cast, n, 9.0 + t, clock, Some(k), &mut looks);
                said = Some((0, w.name.clone(), w.what.clone(), n.says[k].clone()));
                let h = looks.unwrap_or(v(0.3, 1.0, 0.8));
                (h + v(1.02 - 0.08 * u, -0.20 + 0.02 * u, 0.10), h + v(-0.02, 0.24, -0.36), 56.0)
            }
            Says(k) if !n.home => {
                hall(&mut s, 1);
                let root = v(0.10, 0.0, 1.32);
                let side = if left { -1.0 } else { 1.0 };
                let mid = v(0.275, 0.900, 0.050);
                let mut act = acting::talking(&acting::STAND, clock, 0.0);
                // (Its head under one arm; the other hand talks.)
                act = acting::holding(&act, mid, 0.16);
                act.hands[0] = [mid + v(-0.02, 0.055, 0.175), v(-0.4, -0.7, 1.0), v(0.80, -0.35, -0.35), v(0.20, 0.55, 0.9)];
                act.hands[1] = [mid + v(-0.02, -0.150, -0.070), v(-0.5, -0.6, -1.0), v(0.85, 0.05, 0.35), v(0.05, -1.0, -0.2)];
                act = own_way(act);
                let looks = ((clock * 0.35).sin() - 0.55).max(0.0) * 2.2;
                act.head += v(0.0, 0.0, -16.0 * looks);
                s.put(&cast.chosen, stand_(act, root, -0.10, says_face(n.feel, k, n.says.len())));
                head = Some((root + turned(-0.10) * v(mid.x, mid.y, side * (mid.z + 0.03)), turned(-0.10 + 0.22)));
                said = Some((0, w.name.clone(), w.what.clone(), n.says[k].clone()));
                if k % 2 == 0 { (v(2.75 - 0.2 * u, 1.18, 1.00), v(0.0, 1.13, 0.83), 32.0) } else { (v(2.35 - 0.12 * u, 1.06, 1.75), v(0.0, 1.17, 0.88), 32.0) }
            }
            Says(k) => {
                self.at_home(&mut s, cast, n, 9.0 + t, clock, Some(k), &mut None);
                said = Some((0, w.name.clone(), w.what.clone(), n.says[k].clone()));
                if k % 2 == 0 { (v(2.55 - 0.2 * u, 0.98, -0.42), v(0.0, 0.80, -0.50), 34.0) } else { (v(2.30 - 0.12 * u, 0.88, 0.62), v(0.0, 0.78, -0.42), 34.0) }
            }
        };
        if let (Some((m, b)), Some((p, q))) = (cast.unit.get(), head) {
            // (Its middle there.)
            let mid = (b.unit.at[2] + v(0.0, 0.10, 0.0)) * GROWN;
            s.pieces.push(Piece { model: m, part: b.unit.part[2], at: p - q * mid, turn: q, scale: GROWN, ..Default::default() });
        }
        let Stage { acts, mut pieces } = s;
        let (own, heads, there) = bodies_of(r, &mut m, &mut bodies, &acts, clock);
        pieces.extend(own);
        let sway = v(0.0, 0.006 * (clock * 0.7).sin(), 0.008 * (clock * 0.43).cos());
        let view = View { eye: eye + sway, target: at, fov_y_deg: fov, near: 0.05, far: 40.0 };
        let said = said.and_then(|(k, name, what, text)| {
            let (head, size) = seen(&view, *heads.get(k)?, wide);
            Some(Said { name, what, text, color, since: t, head, size })
        });
        (self.made, self.bodies) = (m, bodies);
        if there {
            (self.pieces, self.view, self.said) = (pieces, Some(view), said);
        }
    }

    /// Whoever carries the camera, the lamp that came with them, and whoever holds the microphone.
    fn follows<'a>(&'a self, s: &mut Stage<'a>, clock: f32, _there: bool, z: f32) {
        let Some((m, p)) = self.props.get() else { return };
        let put = |part: [u32; 2], at: Vec3, turn: Quat| Piece { model: m, part, at, turn, ..Default::default() };
        let half = std::f32::consts::PI;
        // The camera: before their face, held by both hands.
        let (at, yaw) = (v(2.15, 0.0, 1.18), half - 0.42);
        let mid = v(0.345, 1.085 + 0.006 * (clock * 1.1).sin(), 0.02);
        let act = acting::holding(&acting::STAND, mid, 0.075);
        s.put(&self.crew[0], Beat { t: 0.0, act: acting::alive(&act, clock), at, yaw, face: FIRM });
        s.pieces.push(put(p.camera, at + turned(yaw) * (mid - v(0.0, 0.075, 0.0)), turned(yaw + 0.02 * (clock * 0.5).sin())));
        s.pieces.push(put(p.lamp, v(1.75, 0.0, -1.72), turned(half + 0.72)));
        // The microphone, over everybody.
        let (at, yaw) = (v(1.55, 0.0, 1.95), half - 0.75);
        let (a, b) = (v(0.10, 1.400, 0.16), v(0.30, 1.375, -0.10));
        let act = Act { hands: [[a, v(-0.4, 0.0, 1.0), v(0.6, 0.6, -0.4), v(-0.5, 0.6, 0.5)], [b, v(0.0, 0.0, -1.0), v(0.3, 0.8, 0.5), v(0.4, 0.5, -0.7)]], grip: [margins::actor::ROUND; 2], ..acting::STAND };
        s.put(&self.crew[1], Beat { t: 0.0, act: acting::alive(&act, clock), at, yaw, face: CALM });
        let from = at + turned(yaw) * (a + v(0.02, 0.05, -0.05));
        let to = v(0.35, 1.72 + 0.01 * (clock * 0.8).sin(), z);
        s.pieces.push(put(p.boom, from, Quat::from_rotation_arc(Vec3::X, (to - from).normalize())));
    }

    /// Their home with everybody in it. `says`: they talk, and it is long over; `unit`: where its head is comes there.
    #[allow(clippy::too_many_arguments)]
    fn at_home<'a>(&'a self, s: &mut Stage<'a>, cast: &'a Cast, n: &Night, t: f32, clock: f32, says: Option<usize>, unit: &mut Option<Vec3>) -> Beat {
        if let Some((m, h)) = cast.home.get() {
            s.pieces.extend(h.pieces(m, [255; 3]));
        }
        // The unit sits on the floor beside them, against the sofa.
        if let Some((m, b)) = cast.bare.get() {
            let bent: Bent = acting::slumped(true, clock);
            let hips = b.unit.at[0].y;
            let (at, yaw) = (v(0.50, 0.145 - hips, 0.86), 0.10);
            let places = b.unit.places(&bent, at, turned(yaw));
            s.pieces.extend(b.unit.pieces(m, &places));
            *unit = Some(places[2].0 + places[2].1 * v(0.0, 0.10, 0.0));
        }
        let own = v(SOFA, 0.0, -0.22);
        let left = cast.who.as_ref().is_some_and(|w| w.left);
        let own_way = |a: Act| if left { a.mirrored() } else { a };
        let sits = if n.feel == Feel::Cool { acting::LOUNGE } else if n.seed >> 13 & 1 == 1 { acting::PHONES } else { acting::WAIT };
        let b = match (says, *unit) {
            // (They have got up to stand beside it and look down at it.)
            (Some(k), Some(h)) if k == n.unit => {
                let yaw = -0.62;
                let at = v(0.52, 0.0, h.z - 0.47);
                let mut act = acting::STAND;
                // (One hand on its shoulder, the other one on the hip.)
                act.hands[0] = [turned(-yaw) * (h + v(0.0, -0.09, -0.21) - at), v(-0.3, -0.5, 1.0), v(0.55, -0.45, 0.70), v(0.1, 1.0, 0.2)];
                act.grip[0] = margins::actor::OPEN;
                act.chest += v(4.0, -6.0, -9.0);
                // Their eyes on its head, as far as a neck goes.
                let d = turned(-yaw) * (h - at - v(0.0, 1.36, 0.0));
                let (round, down) = ((-d.z).atan2(d.x).to_degrees() + 6.0, (d.y).atan2(d.x.hypot(d.z)).to_degrees());
                act.head = v(5.0 + 2.0 * (clock * 0.7).sin(), round.clamp(-34.0, 34.0) + 2.5 * (clock * 0.5).sin(), (down + 9.0).clamp(-34.0, 0.0) + 2.0 * (clock * 1.3).sin());
                Beat { t, act: acting::alive(&act, clock), at, yaw, face: acting::FOND }
            }
            (None, _) => {
                let b = plays(&acting::reacts(n.feel, &sits), t);
                let act = if sits == acting::PHONES { b.act } else { own_way(b.act) };
                Beat { act: acting::alive(&act, clock), at: b.at + own, ..b }
            }
            (Some(k), _) => Beat { t, act: acting::alive(&own_way(acting::talking(&acting::SIT, clock, 0.85)), clock), at: own, yaw: if k % 2 == 1 { -0.10 } else { -0.02 }, face: says_face(n.feel, k, n.says.len()) },
        };
        s.put(&cast.chosen, b);
        if says.is_none() && sits == acting::PHONES && t < 1.0 && let Some((m, p)) = self.props.get() {
            let h = b.act.hands[0][0];
            s.pieces.push(Piece { model: m, part: p.phone, at: b.at + h + v(0.0, 0.085, -0.035), turn: Quat::from_rotation_y(QUARTER) * Quat::from_rotation_z(0.18), ..Default::default() });
        }
        for (k, f) in cast.friends.iter().take(n.friends.len()).enumerate() {
            let c = match says {
                None => acting::cheers(k, if k == 0 { &acting::FLOOR } else { &acting::STAND }, t, clock),
                // (By now they have sat down again, or lean on the back of it.)
                Some(_) => Beat { t, act: if k == 0 { acting::FLOOR } else { Act { hands: [[v(0.27, 0.86, 0.15), v(-0.3, -0.4, 1.0), v(0.8, -0.3, -0.4), v(0.3, 0.9, 0.2)], [v(0.27, 0.86, -0.15), v(-0.3, -0.4, -1.0), v(0.8, -0.3, 0.4), v(0.3, 0.9, -0.2)]], chest: v(0.0, 0.0, -9.0), ..acting::STAND } }, at: Vec3::ZERO, yaw: 0.0, face: [GRIN, SMIRK, CALM][k % 3] },
            };
            let (x, z) = [(0.36f32, -0.80f32), (-0.76, 0.98), (-0.76, 0.24)][k];
            let yaw = [-0.55f32, 0.45, 0.10][k] * if says.is_some() { 1.0 } else { ((t - 1.4) / 0.6).clamp(0.0, 1.0) };
            s.put(f, Beat { act: acting::alive(&c.act, clock + k as f32 * 2.3), at: c.at + v(x, 0.0, z), yaw, ..c });
        }
        b
    }

    /// The picture of it.
    pub fn picture(&self, size: (f32, f32)) -> Option<Inset> {
        let view = self.view.filter(|_| self.ready)?;
        let w = self.who()?;
        let home = w.night.home && matches!(self.shots.get(self.at), Some((Hears | Says(_), _)));
        let mut i = stand::lit([size.0, size.1], view, [9, 9, 14], self.pieces.clone());
        let own = mix(w.color(), [255; 3], 0.15);
        if home {
            // (A bulb, the lamp in the corner, a screen somewhere that flickers, and the light of whoever films it.)
            let f = 1.0 + 0.05 * ((self.clock * 7.3).sin() + (self.clock * 11.9).sin());
            let [bulb, corner] = self.casts[self.n].home.get().map_or([Vec3::Y * 2.5; 2], |(_, s)| s.bulbs);
            i.key = v(0.78, 0.50, -0.40).normalize();
            i.rim = v(-0.45, 0.65, 0.61).normalize();
            i.real = Some(Real {
                key: [0.72, 0.64, 0.55],
                sky: [0.10, 0.11, 0.21],
                ground: [0.070, 0.055, 0.060],
                haze: [0.020, 0.018, 0.026],
                thick: 0.05,
                beams: 0.35,
                rim: [0.34, 0.22, 0.12],
                lamps: [lamp(bulb, 5.0, [255, 210, 150], 1.6), lamp(corner, 3.4, [255, 176, 96], 0.85), lamp(v(1.9, 0.7, 1.5), 3.6, [110, 150, 255], 0.55 * f), Lamp::default()],
                soft: 0.05,
                ..stand::real(v(0.0, 0.9, 0.0), 2.8)
            });
        } else {
            // (The lamps of the stage from above, the screen behind them, and white beams from the sides.)
            i.key = v(0.55, 0.74, 0.40).normalize();
            i.rim = v(-0.72, 0.40, -0.56).normalize();
            let (back, beam) = (stand::tinted(own, 0.45).map(|c| (c as f32 / 255.0).powf(2.2) * 0.6), stand::tinted(own, 0.18));
            let at = view.target;
            i.real = Some(Real {
                key: [1.75, 1.64, 1.52],
                sky: [0.18, 0.21, 0.38],
                ground: [0.11, 0.10, 0.15],
                rim: back,
                lamps: [spot(v(at.x - 1.9, 3.4, at.z - 2.2), v(at.x + 0.3, 0.6, at.z), 21.0, 7.5, beam, 7.0), spot(v(at.x - 1.9, 3.4, at.z + 2.2), v(at.x + 0.3, 0.6, at.z), 21.0, 7.5, beam, 7.0), Lamp::default(), Lamp::default()],
                haze: [0.024, 0.026, 0.040],
                thick: 0.055,
                beams: 0.42,
                soft: 0.05,
                ..stand::real(v(at.x, 1.1, at.z), 3.2)
            });
        }
        Some(i)
    }

    // ---- What lies over it ----
    pub fn over_it(&self, size: (f32, f32), k: f32, out: &mut Out) {
        let Some(w) = self.who() else { return };
        if !self.ready {
            return self.card(w, size, k, out);
        }
        // (It opens out of the club's colour.)
        let gone = ((self.at == 0) as u32 as f32 * (1.0 - self.t / 0.4)).max(0.0);
        if gone > 0.0 {
            let n = 14;
            for i in 0..n {
                let h = size.1 / n as f32;
                let long = size.0 * (gone * 1.5 - 0.5 * ((i * 5) % n) as f32 / n as f32).clamp(0.0, 1.0);
                rect(out, size.0 - long, i as f32 * h, long, h + 1.0, see(w.color(), 1.0));
            }
        }
        if let Some(s) = &self.said {
            says(s, size, k, out);
        }
    }

    /// Before it: whose pick is in.
    fn card(&self, w: &Who, size: (f32, f32), k: f32, out: &mut Out) {
        let c = w.color();
        let ink = kit::on(c);
        rect(out, 0.0, 0.0, size.0, size.1, see(c, 1.0));
        // (Bands that run.)
        kit::slants(out, size, c, 0.10, self.clock * 60.0 * k);
        let (mx, my) = (size.0 * 0.5, size.1 * 0.5);
        kit::logo(out, w.night.club, mx - 330.0 * k, my, 340.0 * k, 1.0);
        let x = mx - 120.0 * k;
        kit::mid(out, Face::Mono.at(18.0 * k), &format!("SEASON {} / ROUND {}, PICK {}", w.year, w.night.pick.round, w.night.n), x, my - 104.0 * k, see(ink, 1.0));
        kit::mid(out, Face::Big.at(124.0 * k), "THE PICK IS IN", x, my - 10.0 * k, see(ink, 1.0));
        kit::mid(out, Face::Wide.at(26.0 * k), &CLUBS[w.night.club as usize % CLUBS.len()].name, x, my + 96.0 * k, see(ink, 1.0));
        let n = ((self.clock * 9.0) as i32).rem_euclid(24);
        for i in 0..24 {
            rect(out, x + i as f32 * 22.0 * k, my + 136.0 * k, 16.0 * k, 10.0 * k, see(ink, if (i - n).rem_euclid(24) < 7 { 1.0 } else { 0.22 }));
        }
    }
}

fn says_face(f: Feel, k: usize, all: usize) -> usize {
    let list: [usize; 3] = match f {
        Feel::Still => [CALM, CALM, GRIN],
        Feel::Cool => [SMIRK, SMIRK, GRIN],
        Feel::Burst => [acting::LAUGH, GRIN, acting::SHOUT],
        Feel::Tears => [acting::SAD, GRIN, acting::LAUGH],
        Feel::Fist => [FIRM, CALM, FIRM],
        Feel::Show => [GRIN, SMIRK, acting::LAUGH],
        Feel::Shock => [acting::SAD, CALM, GRIN],
    };
    list[if k + 1 == all { 2 } else { k.min(1) }]
}

/// Large letters beside whoever speaks: a bar in the colour of the club, their name, what they are, and the words.
pub fn says(s: &Said, size: (f32, f32), k: f32, out: &mut Out) {
    let [w, h] = [size.0, size.1];
    let r = s.size * h * 0.78;
    let (hx, hy) = (s.head[0] * w, s.head[1] * h);
    let edge = 46.0 * k;
    // On the side with more room, and always inside the picture.
    let right = hx < w * 0.58;
    let room = if right { w - edge - (hx + r) } else { hx - r - edge };
    let wide = room.min(940.0 * k).max(420.0 * k);
    let gap = 26.0 * k;
    let x = if right { (hx + r + gap).min(w - edge - wide) } else { (hx - r - gap - wide).max(edge) };
    let words = Face::Bold.at(39.0 * k);
    let inner = wide - 26.0 * k;
    let lines = kit::wrap(words, &s.text, inner);
    let step = 56.0 * k;
    let high = 122.0 * k + lines.len() as f32 * step;
    let y = (hy - (120.0 + 22.0 * (lines.len() as f32 - 2.0).max(0.0)) * k).min(h - (120.0 * k).min(h * 0.06) - high).max((110.0 * k).min(h * 0.10));
    let come = (s.since / 0.22).clamp(0.0, 1.0);
    let come = 1.0 - (1.0 - come).powi(3);
    // (Dark behind them, soft, so that they can be read before anything.)
    let soft = 90.0 * k;
    out.push(UiShape { soft, ..UiShape::panel(x - 34.0 * k, y - 26.0 * k, wide + 60.0 * k, high + 44.0 * k, 0.0, see(INK, 0.74 * come)) });
    rect(out, x, y, 7.0 * k, high * come, see(mix(s.color, [255; 3], 0.12), 1.0));
    let tx = x + 26.0 * k;
    let name = kit::fit(Face::Big.at(62.0 * k), &s.name, inner);
    kit::mid(out, name, &kit::decode(&s.name, s.since - 0.05), tx, y + 32.0 * k, see(LIT, come));
    kit::mid(out, kit::fit(Face::Mono.at(21.0 * k), &s.what, inner), &s.what, tx, y + 83.0 * k, see(BONE, 0.78 * come));
    // Word after word, as fast as somebody speaks.
    let mut left = ((s.since - 0.15).max(0.0) * 34.0) as usize;
    for (i, l) in lines.iter().enumerate() {
        let n = left.min(l.chars().count());
        let t: String = l.chars().take(n).collect();
        kit::mid(out, words, &t, tx, y + 140.0 * k + i as f32 * step, see(BONE, 1.0));
        left -= n;
        if left == 0 {
            break;
        }
    }
}

const _: fn(&people::Person) -> Feel = margins::league::speech::feel;
const _: f32 = UP;
