//! The interface: glass that floats where it is needed, and as little of it as will do. Beside the
//! player hangs the one trait that is being asked for most, joined to them by a white line, and
//! teeters as it wanders between its ceiling and the bottom of its gap: its number is made of dots,
//! and the less there is to rely on, the worse they hold their places. Between the two floats a window:
//! the robot's pilot, live ([`crate::pilot`]).

use crate::eye::{Eye, limb};
use crate::pilot::{Crew, Mood};
use crate::replay::Replay;
use crate::letters::{dot, scatter, width, write};
use glam::Vec3;
use margins::flight::{Ball, THROWN};
use margins::play::{self, MATCH, OPEN_FIELD, Play};
use margins::{eleven, seven};
use margins::stage::CLUBS;
use margins::traits::{self, Job};
use margins::{Athlete, Id, NOBODY, body, temper, wear};
use russet_core::components::{Name, Transform};
use russet_ecs::{Entity, World};
use russet_render::{Inset, UiShape};
use std::path::PathBuf;

pub const WHITE: [u8; 3] = [255, 255, 255];
/// Near the ceiling, in the middle, far down.
const MINT: [f32; 3] = [150.0, 245.0, 205.0];
const CREAM: [f32; 3] = [255.0, 244.0, 200.0];
const ROSE: [f32; 3] = [255.0, 168.0, 160.0];

pub fn see(c: [u8; 3], a: f32) -> [u8; 4] {
    [c[0], c[1], c[2], (a.clamp(0.0, 1.0) * 255.0) as u8]
}

fn blend(u: f32) -> [u8; 3] {
    let (a, b, k) = if u < 0.5 { (ROSE, CREAM, u * 2.0) } else { (CREAM, MINT, u * 2.0 - 1.0) };
    [0, 1, 2].map(|i| (a[i] + (b[i] - a[i]) * k.clamp(0.0, 1.0)) as u8)
}

/// What stands on the grass, or on nothing: dark enough to read white against.
pub const INK: [u8; 3] = [6, 7, 9];
pub const AMBER: [u8; 3] = [255, 224, 150];

/// Which club side `i` of a match is: what it is called for short, and its color.
pub fn club_of(p: &Play, i: u32) -> (&'static str, [u8; 3]) {
    CLUBS.get(p.clubs[i.min(1) as usize] as usize).map_or(("", WHITE), |c| (c.short.as_str(), c.color))
}

/// A pane of black glass: a soft shadow, dark clear glass, a thin bright rim, and the light of the sky
/// along its upper edge.
pub fn glass(out: &mut Vec<UiShape>, x: f32, y: f32, w: f32, h: f32, k: f32, show: f32) {
    let round = (h * 0.30).min(16.0 * k);
    out.push(UiShape { soft: 16.0 * k, ..UiShape::panel(x + 2.0 * k, y + 6.0 * k, w - 4.0 * k, h - 4.0 * k, round, see([0, 0, 0], 0.30 * show)) });
    out.push(UiShape::panel(x, y, w, h, round, see(INK, 0.94 * show)));
    out.push(UiShape::panel(x + 1.5 * k, y + 1.5 * k, w - 3.0 * k, h * 0.42, round * 0.9, see(WHITE, 0.022 * show)));
    out.push(UiShape { rim: 1.2 * k, ..UiShape::panel(x, y, w, h, round, see(WHITE, 0.34 * show)) });
    out.push(UiShape::line([x + round, y + 0.8 * k], [x + w - round, y + 0.8 * k], 1.4 * k, see(WHITE, 0.40 * show)));
}

/// (Not one of the nineteen.)
const TEMPER: usize = traits::COUNT;

/// A tag is this wide and high.
const PANE: [f32; 2] = [236.0, 86.0];
/// The pilot's window, and how far apart it and the tag hang.
const PORT: [f32; 2] = [156.0, 172.0];
const APART: f32 = 10.0;
/// So much of a route is drawn (m).
const REACH: f32 = 26.0;

/// The floating tag: it swings after its place like something on a thread.
#[derive(Default)]
struct Tag {
    at: [f32; 2],
    goes: [f32; 2],
    /// 0 to 1: there.
    show: f32,
    trait_: usize,
    /// Flashes when it turns to another trait.
    turned: f32,
    /// How far it is out of balance, and how fast that changes.
    beam: f32,
    beam_goes: f32,
    /// How long its dots have been on their way.
    drift: f32,
    seen: bool,
    /// Whose it is (it fades out before it goes to somebody else, or over to the other side).
    whose: Id,
    left: bool,
    /// The window: where it hangs, how fast it goes, whether it is there, and what its pilot feels.
    port: [f32; 2],
    port_goes: [f32; 2],
    open: f32,
    mood: Mood,
}

pub struct Ui {
    pub crew: Crew,
    /// The pictures in the windows, for the renderer.
    pub insets: Vec<Inset>,
    /// Whoever the person plays, whoever has the ball, and the nearest of the others to that one.
    tags: [Tag; 3],
    /// Of the last two the one with the ball hangs to the left of them, the other to the right.
    left: bool,
    /// How long it has been the wrong way round.
    wrong: f32,
    /// The mouse, if it is over the window (pixels).
    pub mouse: Option<[f32; 2]>,
    /// Where the AI button is just now: x, y, wide, high.
    button: [f32; 4],
    /// It lights up under the mouse and when it is pressed.
    lit: f32,
    auto: u32,
    /// The last result, and how long it has been there.
    pub keys: bool,
    pub hints: bool,
    clock: f32,
    /// Something to say for a moment, and how long ago it was said.
    said: (f32, String),
    /// How the pilot of whoever caught it feels in a replay, and in which play that was.
    caught: (u32, Mood),
    /// Which play it is, what broke last and who came in: as it was a frame ago.
    known: (u32, [u32; 3], [[u32; 2]; 2]),
}

impl Ui {
    pub fn new(crew: PathBuf) -> Ui {
        Ui { crew: Crew::new(crew), insets: Vec::new(), tags: [Tag::default(), Tag::default(), Tag::default()], left: false, wrong: 0.0, mouse: None, button: [0.0; 4], lit: 0.0, auto: 0, keys: true, hints: true, clock: 0.0, said: (9.0, String::new()), caught: (0, Mood::default()), known: Default::default() }
    }

    /// Says who broke what, and who came in.
    fn tidings(&mut self, w: &World, p: &Play) {
        let Some(s) = w.query_ref::<&wear::Shop>().next() else { return };
        let now = (p.count, s.broke, s.news);
        let was = std::mem::replace(&mut self.known, now);
        let places = if p.eleven != 0 { 11 } else { 7 };
        let number = |club: u32, k: u32| {
            let parts = &w.resource::<russet_core::grunge::Parts>().0;
            play::robot(parts, club, k as usize, places).and_then(|i| parts[i].name.rsplit('_').next()).unwrap_or("").to_string()
        };
        if s.broke != was.1 && s.broke[0] != 0 {
            let [club, k, z] = s.broke;
            self.say(format!("{} {} LOST THE {}", club_of(p, club - 1).0, number(club - 1, k), wear::NAMES[z as usize % wear::ZONES]));
        } else if p.count != was.0 && let Some((club, [out, come])) = [p.mine.min(1), 1 - p.mine.min(1)].map(|c| (c, s.news[c as usize])).into_iter().find(|n| n.1[0] != 0) {
            self.say(format!("{} {} IN FOR {}", club_of(p, club).0, number(club, come - 1), number(club, out - 1)));
        }
    }

    pub fn say(&mut self, s: impl Into<String>) {
        self.said = (0.0, s.into());
    }

    /// What was said, for a moment.
    fn saying(&mut self, out: &mut Vec<UiShape>, size: (f32, f32), k: f32, dt: f32) {
        self.said.0 += dt;
        let show = ((1.4 - self.said.0) * 5.0).clamp(0.0, 1.0) * (self.said.0 * 10.0).min(1.0);
        if show > 0.01 {
            let s = 17.0 * k;
            let long = width(&self.said.1, s) + 48.0 * k;
            let (x, y) = ((size.0 - long) * 0.5, size.1 - 150.0 * k);
            glass(out, x, y, long, 50.0 * k, k, show);
            write(out, &self.said.1, x + 24.0 * k, y + (50.0 * k - s) * 0.5, s, see(AMBER, show));
        }
    }

    pub fn draw(&mut self, w: &World, p: &Play, eye: &Eye, size: (f32, f32), dt: f32, paused: bool) -> Vec<UiShape> {
        let mut out = Vec::new();
        self.insets.clear();
        let k = (size.1 / 1080.0).max(0.45);
        self.clock += dt;
        let me = w.get::<Athlete>(Entity { index: p.human[0], generation: p.human[1] }).copied();
        if p.drill == MATCH {
            self.routes(&mut out, w, p, eye, size, k);
        }
        if let Some(a) = &me {
            self.places(&mut out, w, p, a, eye, size, k);
        }
        self.cards(&mut out, w, p, eye, size, k, dt);
        self.button = [0.0; 4];
        if !paused {
            self.switch(&mut out, p, size, k, dt);
        }
        if p.drill == MATCH {
            self.board(&mut out, p, k);
            if let Some(a) = me.as_ref().filter(|_| p.auto == 0) {
                crate::bench::corner(&mut out, a, p, size, k);
            }
            self.tidings(w, p);
        }
        self.ending(&mut out, p, size, k);
        if self.hints && let Some(a) = &me {
            self.help(&mut out, p, a, size, k);
        }
        if paused {
            self.pause(&mut out, size, k);
            // (The mouse is free while it stands still.)
            self.switch(&mut out, p, size, k, 1.0 / 60.0);
        }
        self.saying(&mut out, size, k, dt.max(1.0 / 240.0));
        out
    }

    /// A play once more: dark bars, whom it is about with their pilot, which camera, and how to get on.
    pub fn replay(&mut self, w: &World, p: &Play, r: &Replay, size: (f32, f32), dt: f32) -> Vec<UiShape> {
        let mut out = Vec::new();
        self.insets.clear();
        let k = (size.1 / 1080.0).max(0.45);
        self.clock += dt;
        let come = (r.clock * 5.0).min(1.0);
        let come = come * come * (3.0 - 2.0 * come);
        let bar = 72.0 * k * come;
        out.push(UiShape::panel(0.0, 0.0, size.0, bar, 0.0, see(INK, 0.96)));
        out.push(UiShape::panel(0.0, size.1 - bar, size.0, bar, 0.0, see(INK, 0.96)));
        let s = 22.0 * k;
        let y = bar - 47.0 * k;
        let m = [54.0 * k, y + s * 0.5];
        out.push(UiShape::line(m, m, 18.0 * k, see([255, 96, 86], come * (0.55 + 0.45 * (self.clock * 5.0).sin()))));
        scatter(&mut out, "REPLAY", 78.0 * k, y, s, see(WHITE, come), (1.0 - come) * 40.0 * k, self.clock);
        let small = 15.0 * k;
        let name = r.angle.name();
        write(&mut out, name, size.0 - 54.0 * k - width(name, small), y + 3.5 * k, small, see(WHITE, 0.9 * come));
        // How far it is, along the edge of the lower bar.
        let u = ((r.at() - r.from) / (r.to - r.from).max(0.1)).clamp(0.0, 1.0);
        out.push(UiShape::line([0.0, size.1 - bar], [size.0 * u, size.1 - bar], 3.0 * k, see(AMBER, come)));
        let list = if self.keys { [("C", "CAMERA"), ("V", "THEATER"), ("SPACE", "GO ON")] } else { [("RS", "CAMERA"), ("Y", "THEATER"), ("A", "GO ON")] };
        let y = size.1 - bar + 29.0 * k;
        let mut x = size.0 - 54.0 * k;
        for (key, does) in list.into_iter().rev() {
            x -= width(does, small);
            write(&mut out, does, x, y, small, see(WHITE, 0.9 * come));
            x -= 10.0 * k + width(key, small);
            write(&mut out, key, x, y, small, see(AMBER, come));
            x -= 34.0 * k;
        }
        let who = Entity { index: r.who[0], generation: r.who[1] };
        let (Some(a), Some(name)) = (w.get::<Athlete>(who), w.get::<Name>(who).map(|n| n.0.clone())) else { return out };
        // Whom it is about: their pilot, glad once they have it.
        if self.caught.0 != p.count {
            self.caught = (p.count, Mood::default());
        }
        let slot = match r.since() {
            Some(t) if t < -0.35 => crate::pilot::LOCKED,
            Some(t) if t >= 0.15 => crate::pilot::GOOD,
            _ => crate::pilot::STRAINING,
        };
        self.caught.1.feel(&self.crew, &name, slot, dt);
        let [ww, wh] = PORT.map(|x| x * k * 1.15);
        let (x, y) = (54.0 * k - (1.0 - come) * 300.0 * k, size.1 - 48.0 * k - wh);
        glass(&mut out, x, y, ww, wh, k, 1.0);
        let b = 5.0 * k;
        if let Some(i) = self.caught.1.picture(&self.crew, &name, [ww - 2.0 * b, wh - 2.0 * b]) {
            self.insets.push(i);
            out.push(UiShape { picture: 1, ..UiShape::panel(x + b, y + b, ww - 2.0 * b, wh - 2.0 * b, 11.0 * k, see(WHITE, 1.0)) });
        }
        let club = club_of(p, if a.team == 0 { p.club } else { 1 - p.club.min(1) });
        let number = name.rsplit('_').next().unwrap_or("").to_string();
        // (The one trait that counted: hands for whoever caught it, strength for whoever only ran.)
        let trait_ = if r.since().is_some() { traits::HANDS } else { traits::STRENGTH };
        let (word, worth) = (traits::NAMES[trait_], format!("{:.0}", a.live[trait_]));
        let s = 15.0 * k;
        let (x, h) = (x + ww + 12.0 * k, 46.0 * k);
        let y = size.1 - bar - 12.0 * k - h;
        let long = 18.0 * k + 12.0 * k + 10.0 * k + width(club.0, s) + 10.0 * k + width(&number, s) + 26.0 * k + width(word, s) + 10.0 * k + width(&worth, s) + 18.0 * k;
        glass(&mut out, x, y, long, h, k, 1.0);
        let ty = y + (h - s) * 0.5;
        let m = [x + 24.0 * k, y + h * 0.5];
        out.push(UiShape::line(m, m, 12.0 * k, see(club.1, 1.0)));
        let mut at = x + 40.0 * k;
        for (word, c, gap) in [(club.0, WHITE, 10.0), (number.as_str(), WHITE, 26.0), (word, WHITE, 10.0), (worth.as_str(), AMBER, 0.0)] {
            write(&mut out, word, at, ty, s, see(c, 1.0));
            at += width(word, s) + gap * k;
        }
        out
    }

    /// The windows: only for whoever the person plays, whoever has the ball, and the nearest of the others to them.
    #[allow(clippy::too_many_arguments)]
    fn cards(&mut self, out: &mut Vec<UiShape>, w: &World, p: &Play, eye: &Eye, size: (f32, f32), k: f32, dt: f32) {
        let men: Vec<(Id, Athlete, Vec3)> = w.query_ref::<(Entity, &Athlete)>().filter_map(|(e, a)| { let i = [e.index, e.generation]; Some((i, *a, limb(w, i, body::PELVIS)?.0)) }).collect();
        let mine = if p.auto == 0 { p.human } else { NOBODY };
        let has = men.iter().find(|m| m.1.carries != 0);
        // (Before the snap nobody is after the ball yet, and whoever looks for somebody to throw to needs the view: then
        // only one who is really close.)
        let waits = p.drill == MATCH && p.phase == play::SET;
        let old = self.tags[2].whose;
        let foe = has.filter(|_| !waits).and_then(|h| {
            let close = if p.drill == MATCH && h.1.job == Job::Passer as u32 && p.phase == play::LIVE { 4.0 } else { 8.0 };
            let far = |m: &(Id, Athlete, Vec3)| m.2.distance(h.2) - if m.0 == old { 0.6 } else { 0.0 };
            men.iter().filter(|m| m.1.team != h.1.team && far(m) < close).min_by(|a, b| far(a).total_cmp(&far(b)))
        });
        let has = has.map_or(NOBODY, |h| h.0);
        let foe = foe.map_or(NOBODY, |f| f.0);
        let own = |i: Id| if i == mine { NOBODY } else { i };
        let wants = [mine, own(has), own(foe)];
        // (They hang on the far sides, out of each other's way; side by side they stay where they are, however often one
        // passes in front of the other.)
        let on = |i: Id| limb(w, i, body::CHEST).and_then(|c| eye.on_screen(c.0, size)).map_or(0.0, |c| c[0]);
        let pair = if foe != NOBODY { Some((has, foe)) } else if has != NOBODY && mine != NOBODY && has != mine { Some((has, mine)) } else { None };
        if let Some((a, b)) = pair {
            let apart = on(b) - on(a);
            let to = if apart.abs() > 70.0 * k { apart > 0.0 } else { self.left };
            self.wrong = if to == self.left { 0.0 } else { self.wrong + dt };
            if self.wrong > 0.45 {
                (self.left, self.wrong) = (to, 0.0);
            }
        }
        let scene = Scene { w, p, eye, size, k, dt, crew: &self.crew };
        let mut hang: Vec<([f32; 2], bool)> = Vec::with_capacity(3);
        for (i, t) in self.tags.iter_mut().enumerate() {
            if t.whose != wants[i] && t.show.max(t.open) < 0.05 {
                *t = Tag { whose: wants[i], ..Default::default() };
            }
            let Some(a) = men.iter().find(|m| m.0 == t.whose).map(|m| m.1) else {
                *t = Tag { whose: NOBODY, ..Default::default() };
                continue;
            };
            let left = if t.whose == has { self.left } else if t.whose == foe || has == NOBODY { !self.left } else { on(t.whose) < on(has) };
            card(t, out, &mut self.insets, &scene, &a, left, &hang, t.whose == wants[i]);
            if t.open > 0.02 {
                hang.push((t.port, t.left));
            }
        }
    }

    /// The switch in the corner: whether the computer plays the person's player.
    fn switch(&mut self, out: &mut Vec<UiShape>, p: &Play, size: (f32, f32), k: f32, dt: f32) {
        let (w, h) = (196.0 * k, 46.0 * k);
        let (x, y) = (size.0 - w - 28.0 * k, 28.0 * k);
        self.button = [x, y, w, h];
        if self.auto != p.auto {
            (self.auto, self.lit) = (p.auto, 1.6);
        }
        let to = if self.over() { 0.6 } else { 0.0 };
        self.lit += (to - self.lit) * (1.0 - (-9.0 * dt).exp());
        glass(out, x, y, w, h, k, 1.0);
        out.push(UiShape::panel(x, y, w, h, 14.0 * k, see(WHITE, 0.20 * self.lit)));
        let (on, s) = (p.auto != 0, 15.0 * k);
        let ty = y + (h - s) * 0.5;
        write(out, "AI", x + 18.0 * k, ty, s, see(WHITE, 1.0));
        // A small slide with a knob: to the right and lit when it plays.
        let (a, b, mid) = (x + 64.0 * k, x + 86.0 * k, y + h * 0.5);
        let c = if on { blend(1.0) } else { WHITE };
        out.push(UiShape::line([a, mid], [b, mid], 16.0 * k, see(c, if on { 0.45 } else { 0.16 })));
        let knob = if on { [b, mid] } else { [a, mid] };
        out.push(UiShape::line(knob, knob, 12.0 * k, see(c, if on { 1.0 } else { 0.85 })));
        write(out, if on { "ON" } else { "OFF" }, x + 108.0 * k, ty, s, see(c, if on { 1.0 } else { 0.75 }));
        if self.keys {
            write(out, "I", x + w - 28.0 * k, ty, s, see(WHITE, 0.45));
        }
    }

    /// Whether the mouse is on the switch.
    pub fn over(&self) -> bool {
        let [x, y, w, h] = self.button;
        self.mouse.is_some_and(|m| (x..x + w).contains(&m[0]) && (y..y + h).contains(&m[1]))
    }

    /// What hangs in the field itself: whom a button throws to, and where a pass comes down.
    #[allow(clippy::too_many_arguments)]
    fn places(&self, out: &mut Vec<UiShape>, w: &World, p: &Play, a: &Athlete, eye: &Eye, size: (f32, f32), k: f32) {
        if a.job == Job::Passer as u32 && a.carries != 0 && play::passes(p) && p.phase != play::OVER && !eleven::only_runs(p) {
            for (i, (button, slot)) in play::TO.into_iter().enumerate() {
                let who = w.query_ref::<(Entity, &Athlete)>().find(|(_, x)| x.slot == slot).map(|(e, _)| [e.index, e.generation]);
                let Some(at) = who.and_then(|i| limb(w, i, body::HEAD)).and_then(|(h, _)| eye.on_screen(h + Vec3::Y * 0.62, size)) else { continue };
                let name = if self.keys { ["1", "2", "3", "4", "5"][i] } else { ["A", "X", "Y", "B", "RB"][i] };
                let lit = p.button == button && p.held > 0.0;
                let d = 34.0 * k;
                out.push(UiShape { soft: 10.0 * k, ..UiShape::line(at, at, d, see([0, 0, 0], 0.30)) });
                out.push(UiShape::line(at, at, d, see(if lit { WHITE } else { INK }, if lit { 0.90 } else { 0.92 })));
                // (The rim fills as the throw goes from a bullet to a lob.)
                let hard = if lit { (p.held / 0.40).clamp(0.0, 1.0) } else { 0.0 };
                out.push(UiShape { rim: (2.0 + 4.0 * hard) * k, ..UiShape::line(at, at, d + 8.0 * hard * k, see(if lit { [255, 214, 130] } else { WHITE }, 0.9)) });
                write(out, name, at[0] - width(name, 15.0 * k) * 0.5, at[1] - 7.5 * k, 15.0 * k, see(if lit { INK } else { WHITE }, 1.0));
            }
        }
        if let Some((b, t)) = w.query_ref::<(&Ball, &Transform)>().next().filter(|x| x.0.state == THROWN && x.0.dead == 0) {
            // A ring on the grass that closes as the ball comes.
            let aim = Vec3::new(b.aim[0], 0.02, b.aim[2]);
            let left = (1.0 - b.clock / b.after.max(0.1)).clamp(0.0, 1.0);
            let ring = |r: f32, thick: f32, c: [u8; 4], out: &mut Vec<UiShape>| {
                let p: Vec<Option<[f32; 2]>> = (0..=28).map(|i| { let (s, c) = (i as f32 / 28.0 * std::f32::consts::TAU).sin_cos(); eye.on_screen(aim + Vec3::new(c * r, 0.0, s * r), size) }).collect();
                for q in p.windows(2) {
                    if let [Some(a), Some(b)] = q {
                        out.push(UiShape::line(*a, *b, thick, c));
                    }
                }
            };
            ring(0.55, 2.4 * k, see(WHITE, 0.85), out);
            ring(0.55 + 1.5 * left, 1.8 * k, see([255, 224, 150], 0.8), out);
            let _ = t;
        }
    }

    /// The routes of the play that is called, dotted on the grass until the ball is on its way: only for whose play it is.
    fn routes(&self, out: &mut Vec<UiShape>, w: &World, p: &Play, eye: &Eye, size: (f32, f32), k: f32) {
        let show = match p.phase {
            play::SET => (p.clock * 4.0).min(1.0),
            play::LIVE => 1.0 - p.clock / 0.8,
            _ => 0.0,
        };
        if show <= 0.0 || p.side != 0 {
            return;
        }
        // (On a run only the way the runner goes.)
        for (_, slot) in play::TO.into_iter().filter(|x| x.1 == seven::RUNNER || !eleven::only_runs(p)) {
            let Some((e, a)) = w.query_ref::<(Entity, &Athlete)>().find(|x| x.1.slot == slot && x.1.team == 0) else { continue };
            let Some((hips, _)) = limb(w, [e.index, e.generation], body::PELVIS) else { continue };
            let mut at = Vec3::new(hips.x, 0.02, hips.z);
            let n = (a.places as usize).min(a.path.len());
            // Off their own feet first, then a point for every so far, as much of it as is drawn.
            let (mut along, mut next) = (0.0f32, 0.9);
            let mut way: Vec<(f32, [f32; 2], f32)> = Vec::new();
            for q in &a.path[..n] {
                let to = Vec3::new(q[0], 0.02, q[1]);
                let d = at.distance(to).max(1e-3);
                while next < along + d && next < REACH {
                    let here = at.lerp(to, (next - along) / d);
                    if let Some(s) = eye.on_screen(here, size) {
                        way.push((next, s, (15.0 / (here - eye.view.eye).length().max(5.0)).clamp(0.55, 1.4) * k));
                    }
                    next += 0.5;
                }
                along += d;
                at = to;
            }
            let fade = |u: f32| show * (1.0 - 0.45 * u / REACH);
            for q in way.windows(2) {
                out.push(UiShape::line(q[0].1, q[1].1, 8.0 * q[0].2, see([16, 52, 40], 0.42 * fade(q[0].0))));
            }
            for q in way.windows(2) {
                // (A light runs along it, the way it goes.)
                let run = 1.0 - (q[0].0 - self.clock * 12.0).rem_euclid(18.0) / 4.0;
                out.push(UiShape::line(q[0].1, q[1].1, 3.6 * q[0].2, see(if run > 0.0 { AMBER } else { WHITE }, fade(q[0].0))));
            }
            if let Some(q) = way.last() {
                dot(out, q.1, 17.0 * q.2, see([16, 52, 40], 0.5 * fade(q.0)));
                dot(out, q.1, 12.0 * q.2, see(WHITE, fade(q.0)));
            }
        }
    }

    /// The board in the corner: who has how much, who has the ball, the clock, and how far there is to go; and the
    /// name of the play while there is a choice.
    fn board(&self, out: &mut Vec<UiShape>, p: &Play, k: f32) {
        let (x, y, h, s) = (28.0 * k, 28.0 * k, 46.0 * k, 15.0 * k);
        let ty = y + (h - s) * 0.5;
        let to_go = ((p.first - p.line) / seven::YARD).round().max(1.0) as i32;
        let nth = ["1ST", "2ND", "3RD", "4TH"][(p.down.max(1) - 1).min(3) as usize];
        // (While the ball is dead: what comes next is not known to everyone yet, so it stays as it was.)
        let down = if p.first >= seven::GOAL - 0.1 { format!("{nth} AND GOAL") } else { format!("{nth} AND {to_go}") };
        let left = p.left.ceil() as u32;
        let time = format!("Q{} {}:{:02}", p.quarter, left / 60, left % 60);
        let scores = p.score.map(|n| n.to_string());
        let (pill, gap, wide) = (12.0 * k, 9.0 * k, 26.0 * k);
        // (A dot for each time out left, after the points.)
        let outs = seven::OUTS as f32 * 9.0 * k;
        let club = |i: usize| pill + 2.4 * gap + width(club_of(p, i as u32).0, s) + width(&scores[i], s) + gap + outs;
        // (The clock keeps its place while its digits change.)
        let clock = width("Q4 0:00", s);
        let long = wide * 0.7 + club(0) + wide + club(1) + wide + clock + wide + width(&down, s) + wide * 0.7;
        glass(out, x, y, long, h, k, 1.0);
        let mut at = x + wide * 0.7;
        for i in 0..2 {
            let c = club_of(p, i as u32).1;
            let has = p.club.min(1) as usize == i;
            // (Whoever has the ball: a full one, the other a ring.)
            let m = [at + 0.5 * pill, y + 0.5 * h];
            let spot = UiShape::line(m, m, pill, see(c, 1.0));
            out.push(if has { spot } else { UiShape { rim: 2.4 * k, ..spot } });
            write(out, club_of(p, i as u32).0, at + pill + gap, ty, s, see(WHITE, if has { 1.0 } else { 0.7 }));
            write(out, &scores[i], at + pill + 2.4 * gap + width(club_of(p, i as u32).0, s), ty, s, see(AMBER, 1.0));
            for j in 0..seven::OUTS {
                let at = [at + club(i) - outs + (j as f32 + 0.8) * 9.0 * k, y + 0.5 * h];
                dot(out, at, 5.0 * k, see(WHITE, if j < p.outs[i] { 0.95 } else { 0.22 }));
            }
            at += club(i) + wide;
        }
        write(out, &time, at, ty, s, see(if p.left < 15.0 { [255, 168, 160] } else { WHITE }, 0.9));
        at += clock + wide;
        write(out, &down, at, ty, s, see(WHITE, 1.0));
        // Under it: who has called time, or that it is about to be snapped for them.
        let left = seven::SNAPS - p.clock;
        let word = if p.flag != 0 && p.phase != play::SET {
            Some("FLAG".to_string())
        } else if p.called != 0 && p.phase == play::OVER {
            Some(format!("TIME OUT {}", club_of(p, p.called - 1).0))
        } else if p.phase == play::SET && p.auto == 0 && p.side == 0 && left < 9.0 {
            Some(format!("SNAP IN {}", left.ceil().max(0.0)))
        } else {
            None
        };
        if let Some(word) = word {
            let x = x + long + 10.0 * k;
            glass(out, x, y, width(&word, s) + 1.4 * wide, h, k, 1.0);
            write(out, &word, x + wide * 0.7, ty, s, see(AMBER, 1.0));
        }
        if p.phase == play::SET && p.side == 0 {
            let name = seven::name(p);
            let show = (p.clock * 5.0).min(1.0);
            let y = y + h + 10.0 * k;
            let from = if p.eleven != 0 { eleven::formation(p) } else { "" };
            let gap = if from.is_empty() { 0.0 } else { 14.0 * k };
            glass(out, x, y, width(name, s) + gap + width(from, s) + 2.0 * wide * 0.7, h, k, show);
            write(out, name, x + wide * 0.7, y + (h - s) * 0.5, s, see(AMBER, show));
            write(out, from, x + wide * 0.7 + width(name, s) + gap, y + (h - s) * 0.5, s, see(WHITE, 0.70 * show));
        }
    }

    fn ending(&self, out: &mut Vec<UiShape>, p: &Play, size: (f32, f32), k: f32) {
        if p.phase != play::OVER {
            return;
        }
        let word = match p.result {
            _ if p.over != 0 => "FULL TIME",
            seven::TOUCHDOWN | seven::RETURNED => "TOUCHDOWN",
            seven::SAFETY => "SAFETY",
            _ if p.news == seven::FLAGGED && p.drill == MATCH => "PASS INTERFERENCE",
            _ if p.news == seven::STOPPED && p.drill == MATCH => "TURNOVER ON DOWNS",
            _ if p.news == seven::NEW_SET && p.drill == MATCH => "FIRST DOWN",
            play::TACKLED => "TACKLED",
            play::AWAY_CLEAN => "CLEAN AWAY",
            play::OUT => "OUT OF BOUNDS",
            play::INCOMPLETE => "INCOMPLETE",
            play::FUMBLE => "FUMBLE",
            play::INTERCEPTED => "INTERCEPTED",
            _ => "TIME",
        };
        let show = (p.clock * 6.0).min(1.0) * ((3.4 - p.clock) * 5.0).clamp(0.0, 1.0);
        let yards = (p.gain / 0.9144).round() as i32;
        // (Points: whose they are.)
        let them = club_of(p, 1 - p.club.min(1)).0;
        let far = if p.over != 0 {
            format!("{} {} - {} {}", club_of(p, 0).0, p.score[0], club_of(p, 1).0, p.score[1])
        } else if p.news == seven::FLAGGED && p.drill == MATCH && !matches!(p.result, seven::TOUCHDOWN | seven::RETURNED | seven::SAFETY) {
            // (Whose it was.)
            if p.flag == 1 { club_of(p, p.club).0.into() } else { them.into() }
        } else if matches!(p.result, seven::TOUCHDOWN) {
            club_of(p, p.club).0.into()
        } else if matches!(p.result, seven::RETURNED | seven::SAFETY) {
            them.into()
        } else if matches!(p.result, play::TACKLED | play::AWAY_CLEAN | play::OUT) { format!("{}{} YD", if yards >= 0 { "+" } else { "" }, yards) } else { String::new() };
        let (big, small) = (30.0 * k, 30.0 * k);
        let gap = if far.is_empty() { 0.0 } else { 34.0 * k };
        let long = width(word, big) + gap + if far.is_empty() { 0.0 } else { width(&far, small) };
        let (w, h) = (long + 64.0 * k, 74.0 * k);
        let (x, y) = ((size.0 - w) * 0.5, 74.0 * k - (1.0 - show) * 14.0 * k);
        glass(out, x, y, w, h, k, show);
        // The dots come together into the word, and fly apart again.
        let loose = (1.0 - (p.clock * 3.2).min(1.0) * ((3.4 - p.clock) * 5.0).clamp(0.0, 1.0)).powi(2) * 90.0 * k;
        scatter(out, word, x + 32.0 * k, y + 22.0 * k, big, see(WHITE, show), loose, 1.0);
        if !far.is_empty() {
            scatter(out, &far, x + 32.0 * k + width(word, big) + gap, y + 22.0 * k, small, see([255, 224, 150], show), loose, 2.0);
        }
    }

    /// What the buttons do just now, in one quiet line.
    fn help(&self, out: &mut Vec<UiShape>, p: &Play, a: &Athlete, size: (f32, f32), k: f32) {
        let pocket = a.job == Job::Passer as u32 && play::passes(p);
        let seven = p.drill == MATCH;
        let list: &[(&str, &str, &str)] = if p.auto != 0 {
            &[]
        } else if p.phase == play::OVER {
            if seven && p.runs != 0 && p.outs[p.mine.min(1) as usize] > 0 { &[("LS", "WASD", "WALK"), ("PAD UP", "ENTER", "NEXT PLAY"), ("PAD LEFT", "O", "TIME OUT")] } else { &[("LS", "WASD", "WALK"), ("PAD UP", "ENTER", "NEXT PLAY")] }
        } else if pocket && p.phase == play::SET && seven {
            &[("A", "SPACE", "SNAP"), ("LB RB", "Q E", "CHANGE THE PLAY")]
        } else if pocket && a.carries != 0 && eleven::meets(p) {
            if eleven::only_runs(p) { &[("LB", "SPACE", "KEEP IT")] } else { &[("LB", "SPACE", "KEEP IT"), ("A X Y B RB", "1 2 3 4 5", "THROW IT")] }
        } else if pocket && a.carries != 0 && p.eleven != 0 {
            &[("A X Y B RB", "1 2 3 4 5", "TAP BULLET, HOLD LOB"), ("RT", "SHIFT", "RUN")]
        } else if pocket && a.carries != 0 && seven {
            &[("A X Y B", "1 2 3 4", "TAP BULLET, HOLD LOB"), ("RT", "SHIFT", "RUN")]
        } else if a.team == 1 && seven && a.carries == 0 {
            &[("LB", "TAB", "SWITCH"), ("RT", "SHIFT", "SPRINT"), ("LT RS", "CLICK", "HIT, RIGHT LOW"), ("B", "CLICK", "HANDS UP"), ("RB", "F", "WRAP, SWAT"), ("X", "T", "DIVE"), ("Y", "SPACE", "JUMP")]
        } else if pocket && p.phase == play::SET {
            &[("A", "SPACE", "SNAP")]
        } else if pocket && a.carries != 0 {
            &[("A X", "1 2", "TAP BULLET, HOLD LOB"), ("RT", "SHIFT", "RUN")]
        } else if a.carries != 0 {
            &[("RT", "SHIFT", "SPRINT"), ("LT RS", "Q E", "JUKE"), ("LT RS UP", "CLICK", "TRUCK"), ("X", "RIGHT CLICK", "STIFF ARM"), ("Y", "SPACE", "HURDLE"), ("RB", "F", "TUCK"), ("A", "T", "DIVE")]
        } else if a.team == 1 && p.drill == OPEN_FIELD || a.team == 1 && p.phase == play::LIVE {
            &[("RT", "SHIFT", "SPRINT"), ("LT RS", "CLICK", "HIT, RIGHT LOW"), ("RB", "F", "WRAP UP"), ("X", "T", "DIVE"), ("Y", "SPACE", "JUMP FOR IT")]
        } else {
            &[("LS", "WASD", "RUN UNDER IT"), ("B", "CLICK", "HANDS UP"), ("Y", "SPACE", "JUMP FOR IT")]
        };
        if list.is_empty() {
            return;
        }
        let size_ = 14.0 * k;
        let name = |x: &(&'static str, &'static str, &'static str)| if self.keys { x.1 } else { x.0 };
        let (edge, gap, apart) = (12.0 * k, 12.0 * k, 12.0 * k);
        let long = |l: &(&'static str, &'static str, &'static str)| width(name(l), size_) + gap + width(l.2, size_) + 2.0 * edge;
        let total: f32 = list.iter().map(|l| long(l) + apart).sum::<f32>() - apart;
        let (mut x, y) = ((size.0 - total) * 0.5, size.1 - 58.0 * k);
        for l in list {
            // (Button and what it does in one pane: dots want something dark behind them.)
            glass(out, x, y - 11.0 * k, long(l), size_ + 22.0 * k, k * 0.8, 1.0);
            write(out, name(l), x + edge, y, size_, see([255, 224, 150], 1.0));
            write(out, l.2, x + edge + width(name(l), size_) + gap, y, size_, see(WHITE, 0.95));
            x += long(l) + apart;
        }
    }

    fn pause(&self, out: &mut Vec<UiShape>, size: (f32, f32), k: f32) {
        out.push(UiShape::panel(0.0, 0.0, size.0, size.1, 0.0, see([0, 0, 0], 0.45)));
        let rows: &[(&str, &str, &str)] = &[
            ("MENU", "ESC", "GO ON"),
            ("RS CLICK", "C", "CAMERA"),
            ("LS CLICK", "B", "WEAR AND TEAR, SUBSTITUTES"),
            ("VIEW", "P", "PRACTICE DRILLS"),
            ("LB", "G", "OTHER SIDE, IN A DRILL"),
            ("PAD UP", "ENTER", "PLAY AGAIN"),
            ("PAD RIGHT", "I", "AI PLAYS YOUR PLAYER"),
            ("PAD DOWN", "H", "HELP LINE ON OR OFF"),
            ("", "[ ]", "MOUSE SLOWER OR FASTER"),
            ("", "M", "SOUND ON OR OFF"),
            ("", "F8", "A REPORT OF WHAT WENT WRONG"),
            ("", "BACKSPACE", "QUIT TO THE MENU"),
        ];
        let (w, h) = (780.0 * k, (120.0 + 46.0 * rows.len() as f32) * k);
        let (x, y) = ((size.0 - w) * 0.5, (size.1 - h) * 0.5);
        glass(out, x, y, w, h, k * 1.4, 1.0);
        scatter(out, "MARGINS", x + 40.0 * k, y + 38.0 * k, 36.0 * k, see(WHITE, 1.0), 2.4 * k, self.clock);
        for (i, r) in rows.iter().enumerate() {
            let y = y + (112.0 + 46.0 * i as f32) * k;
            write(out, r.0, x + 40.0 * k, y, 15.0 * k, see(blend(1.0), 1.0));
            write(out, r.1, x + 210.0 * k, y, 15.0 * k, see([255, 224, 150], 1.0));
            write(out, r.2, x + 385.0 * k, y, 15.0 * k, see(WHITE, 1.0));
        }
    }
}

/// What a card is drawn from.
struct Scene<'a> {
    w: &'a World,
    p: &'a Play,
    eye: &'a Eye,
    size: (f32, f32),
    k: f32,
    dt: f32,
    crew: &'a Crew,
}

/// A spring with a little slack, in small steps so that it can't run away.
fn swing(at: &mut [f32; 2], goes: &mut [f32; 2], goal: [f32; 2], stiff: f32, slack: f32, dt: f32) {
    for _ in 0..4 {
        let h = dt.min(0.05) / 4.0;
        for i in 0..2 {
            goes[i] += ((goal[i] - at[i]) * stiff - goes[i] * slack) * h;
            at[i] += goes[i] * h;
        }
    }
}

/// One player's pilot and trait, hung to the left of them or to the right. `others`: where windows hang
/// already, which it keeps clear of; `wanted`: whether it stays or fades out.
#[allow(clippy::too_many_arguments)]
fn card(t: &mut Tag, out: &mut Vec<UiShape>, insets: &mut Vec<Inset>, s: &Scene, a: &Athlete, left: bool, others: &[([f32; 2], bool)], wanted: bool) {
    let Scene { w, p, eye, size, k, dt, crew } = *s;
    let now = a.shows as usize % traits::COUNT;
    // (After the play it is what they are like that shows.)
    let after = p.phase == play::OVER && p.clock > 0.8;
    let now = if after { TEMPER } else { now };
    let (Some((chest, _)), Some((head, _))) = (limb(w, t.whose, body::CHEST), limb(w, t.whose, body::HEAD)) else { return };
    // How far off the nearest of the others is.
    let far = w.query_ref::<(Entity, &Athlete)>().filter(|(_, x)| x.team != a.team).filter_map(|(e, _)| limb(w, [e.index, e.generation], body::CHEST)).map(|c| c.0.distance(chest)).fold(99.0, f32::min);
    let name = w.get::<Name>(Entity { index: t.whose[0], generation: t.whose[1] }).map_or(String::new(), |n| n.0.clone());
    t.mood.step(crew, &name, a, p, far, dt);
    // (To the other side of its player it doesn't fly past them: it goes, and comes back there.)
    let stays = wanted && (t.left == left || !t.seen);
    let asked = stays && (after || a.effort[now] > if t.show > 0.5 { 0.18 } else { 0.30 } && !matches!(p.phase, play::SET | play::OVER));
    t.show += ((asked as u32 as f32) - t.show) * (1.0 - (-dt * if asked || !stays { 18.0 } else { 3.0 }).exp());
    let open = stays;
    t.open += ((open as u32 as f32) - t.open) * (1.0 - (-dt * if open { 16.0 } else { 20.0 }).exp());
    if t.left != left && t.open < 0.05 {
        (t.left, t.seen, t.show) = (left, false, 0.0);
    }
    let left = t.left;
    if now != t.trait_ {
        (t.trait_, t.turned) = (now, 1.0);
    }
    t.turned *= (-5.0 * dt).exp();
    let right = (eye.view.target - eye.view.eye).cross(Vec3::Y).normalize_or(Vec3::Z) * if left { -1.0 } else { 1.0 };
    let (Some(from), Some(top)) = (eye.on_screen(chest + right * 0.24 + Vec3::Y * 0.12, size), eye.on_screen(head + right * 0.30, size)) else { return };
    let ([pw, ph], [ww, wh]) = (PANE.map(|x| x * k), PORT.map(|x| x * k));
    let (edge, apart) = (20.0 * k, APART * k);
    // The window next to the player, the tag on its far side; both of them stay in the picture.
    let over = if p.phase == play::OVER { 180.0 } else { 134.0 } * k;
    let out_ = 84.0 * k;
    let mut goal = if left { [(top[0] - out_ - ww).max(edge + pw + apart), 0.0] } else { [(top[0] + out_).min(size.0 - edge - pw - apart - ww), 0.0] };
    // (Below the switch in the corner.)
    goal[1] = (top[1] - over).max(90.0 * k).min(size.1 - wh - 90.0 * k);
    // (A passer in a match looks over it, not through it.)
    if p.drill == MATCH && p.phase != play::OVER && a.job == Job::Passer as u32 && a.carries != 0 {
        goal[1] = (top[1] + 46.0 * k).min(size.1 - wh - 90.0 * k);
    }
    for (f, side) in others {
        // (The whole of each: from the window's outer edge to the tag's.)
        let long = ww + apart + pw;
        let start = |x: f32, left: bool| if left { x - apart - pw } else { x };
        if (start(goal[0], left) - start(f[0], *side)).abs() < long + 14.0 * k && (goal[1] - f[1]).abs() < wh + 14.0 * k {
            // Above it, or below where there is no room.
            goal[1] = if f[1] - wh - 16.0 * k > 90.0 * k { f[1] - wh - 16.0 * k } else { f[1] + wh + 16.0 * k };
        }
    }
    let beside = |port: [f32; 2]| [if left { port[0] - apart - pw } else { port[0] + ww + apart }, port[1] + wh - ph];
    if !t.seen || t.open < 0.02 {
        (t.port, t.port_goes, t.at, t.goes, t.seen) = (goal, [0.0; 2], beside(goal), [0.0; 2], true);
    }
    swing(&mut t.port, &mut t.port_goes, goal, 95.0, 16.0, dt);
    // (The tag hangs on the window, looser.)
    let place = beside(t.port);
    swing(&mut t.at, &mut t.goes, place, 260.0, 20.0, dt);
    // (Never over the face.)
    t.at[0] = if left { t.at[0].min(place[0] + 0.6 * apart) } else { t.at[0].max(place[0] - 0.6 * apart) };
    // How far up its gap it is, and how wide that gap is: the wider, the further it tips.
    let (up, wide, goes) = if after { (1.0 - a.heat, 0.4 + a.heat, 0.0) } else { (1.0 - a.at[now].clamp(0.0, 1.0), (a.gap[now] * traits::widen(a.form) / 36.0).clamp(0.15, 1.2), a.goes[now]) };
    let lean = ((0.5 - up) * 0.55 - goes * 0.05) * (0.35 + wide) - t.goes[0] * 0.00035;
    for _ in 0..4 {
        let h = dt.min(0.05) / 4.0;
        t.beam_goes += ((lean - t.beam) * 160.0 - t.beam_goes * 9.0) * h;
        t.beam += t.beam_goes * h;
    }
    if t.open > 0.02 {
        window(t, out, insets, crew, &name, from, k);
    }
    let s = (t.show * 2.2).min(1.0) * t.open;
    if s < 0.02 {
        return;
    }
    let (x, y) = (t.at[0], t.at[1] + (1.0 - s) * 10.0 * k);
    glass(out, x, y, pw, ph, k, s);
    if t.turned > 0.02 {
        out.push(UiShape::panel(x, y, pw, ph, 16.0 * k, see(WHITE, 0.16 * t.turned * s)));
    }
    let c = blend(up);
    let name = if after { "TEMPER" } else { traits::NAMES[now] };
    let (word, big) = if after { (temper::NAMES[a.temper as usize % 4].to_string(), 18.0 * k) } else { (format!("{:.0}", a.live[now]), 32.0 * k) };
    let edge = 16.0 * k;
    let left = pw - 2.0 * edge - width(&word, big) - 14.0 * k;
    // (A long name is written smaller.)
    let small = (14.0 * k).min(14.0 * k * left / width(name, 14.0 * k));
    write(out, name, x + edge, y + 17.0 * k, small, see(WHITE, 0.95 * s));
    // The wider the gap, the further down it is and the more it sways, the less its number holds together.
    let shaky = if after { 0.4 } else { 0.8 } + if after { 0.9 } else { 5.0 } * wide * wide.sqrt() * (0.25 + 0.75 * (1.0 - up)) + t.beam.abs() * if after { 3.0 } else { 14.0 };
    t.drift += dt * (0.7 + 0.8 * wide);
    scatter(out, &word, x + pw - edge - width(&word, big), y + 17.0 * k, big, see(c, s), shaky * k, t.drift);
    // The range: a dot for every so many points up to the ceiling, bright as far as it is now.
    let n = 24;
    for i in 0..n {
        let u = i as f32 / (n - 1) as f32;
        let on = up >= u;
        let at = [x + edge + u * (pw - 2.0 * edge), y + ph - 17.0 * k];
        let last = i == n - 1;
        dot(out, at, if last { 7.0 } else if on { 5.2 } else { 2.6 } * k, if last { see(WHITE, 0.95 * s) } else if on { see(c, 0.95 * s) } else { see(WHITE, 0.45 * s) });
    }
}

/// The pilot's window, and the line from their robot to it.
fn window(t: &Tag, out: &mut Vec<UiShape>, insets: &mut Vec<Inset>, crew: &Crew, name: &str, from: [f32; 2], k: f32) {
    let s = t.open;
    let [ww, wh] = PORT.map(|x| x * k);
    // (It comes up like a screen: from a slit.)
    let high = wh * (0.12 + 0.88 * s);
    let (x, y) = (t.port[0], t.port[1] + (wh - high) * 0.5);
    let way = if x + 0.5 * ww < from[0] { 1.0 } else { -1.0 };
    let end = [if way > 0.0 { x + ww } else { x }, y + high * 0.72];
    let hook = [end[0] + way * 26.0 * k, end[1]];
    out.push(UiShape::line(from, hook, 2.0 * k, see(WHITE, 0.92 * s)));
    out.push(UiShape::line(hook, end, 2.0 * k, see(WHITE, 0.92 * s)));
    out.push(UiShape { rim: 2.0 * k, ..UiShape::line(from, from, 11.0 * k, see(WHITE, 0.95 * s)) });
    glass(out, x, y, ww, high, k, s);
    let b = 5.0 * k;
    let Some(i) = t.mood.picture(crew, name, [ww - 2.0 * b, wh - 2.0 * b]) else { return };
    insets.push(i);
    let round = ((high * 0.30).min(16.0 * k) - b).max(2.0 * k);
    let inner = UiShape::panel(x + b, y + b, ww - 2.0 * b, high - 2.0 * b, round, see(WHITE, s));
    out.push(UiShape { picture: insets.len() as u32, ..inner });
    out.push(UiShape { rim: 1.0 * k, ..UiShape { rgba: see(WHITE, 0.14 * s), ..inner } });
}
