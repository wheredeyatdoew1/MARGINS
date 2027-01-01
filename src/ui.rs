//! What lies over the field, in the language of [`crate::kit`], and as little of it as will do. Beside the player hangs
//! the one trait that is being asked for most, joined to them by a line: its number stands still as long as there is
//! something to rely on, and slips to pieces the less there is. Between the two hangs a window: the robot's pilot, live
//! ([`crate::pilot`]).

use crate::settings::{self, Is};
use crate::eye::{Eye, limb};
use crate::figure;
use crate::kit::{BONE, C, DIM, Face, INK, LIT, LINE, Out, PANEL, PLATE, RED, ROW, Watch, barcode, cells, center, comes, corners, dashes, decode, fine, fit, frame, keys, logo, mid, mix, on, plate, plus, rect, right, ruler, see, slips, up, wide, write};
use crate::pilot::{Crew, Mood};
use crate::replay::Replay;
use glam::Vec3;
use margins::flight::{Ball, THROWN};
use margins::play::{self, MATCH, OPEN_FIELD, Play};
use margins::{eleven, kicks, seven};
use margins::stage::CLUBS;
use margins::traits::{self, Job};
use margins::{Athlete, Id, NOBODY, body, temper, wear};
use russet_core::components::{Name, Transform};
use russet_core::grunge::Parts;
use russet_core::hull::Hulls;
use russet_core::rigid::Shape;
use russet_ecs::{Entity, World};
use russet_render::{Inset, UiShape};

/// Near the bottom of what it has, in the middle, near its ceiling.
fn level(u: f32) -> C {
    if u < 0.5 { mix(RED, BONE, u * 2.0) } else { mix(BONE, LIT, u * 2.0 - 1.0) }
}

/// Which club side `i` of a match is: what it is called for short, and its color.
pub fn club_of(p: &Play, i: u32) -> (&'static str, C) {
    CLUBS.get(p.clubs[i.min(1) as usize] as usize).map_or(("", BONE), |c| (c.short.as_str(), margins::brand::hues(p.clubs[i.min(1) as usize] as usize)[0]))
}

/// How many yards there are to go.
fn goes(p: &Play) -> i32 {
    ((p.first - p.line) / seven::YARD).round().max(1.0) as i32
}

/// Who has scored: their robot, all of their name, their number, and how they did it.
#[derive(Clone, Debug, Default)]
struct Scorer {
    robot: String,
    name: String,
    number: String,
    how: String,
}

fn ease(u: f32) -> f32 {
    1.0 - (1.0 - u.clamp(0.0, 1.0)).powi(3)
}

/// In from the left, and out to the right: from where to where something as wide as the screen shows.
fn sweeps(wide: f32, since: f32, stays: f32) -> Option<[f32; 2]> {
    let (l, r) = (wide * (1.0 - ease(stays / 0.30)), wide * ease(since / 0.42));
    (r - l >= 2.0).then_some([l, r])
}

/// Right across the picture in a club's colours.
fn band(out: &mut Out, y: f32, wide: f32, h: f32, c: C, two: C, k: f32) {
    rect(out, 0.0, y, wide, h, see(c, 1.0));
    for i in 0..4 {
        rect(out, wide * (0.30 + 0.20 * i as f32), y, wide * 0.07, h, see(mix(c, [255; 3], 0.06), 1.0));
    }
    rect(out, 0.0, y + h, wide, 8.0 * k, see(two, 1.0));
}

/// A full name in so much room. As large as asked for if it fits; else a little smaller; then the second half of a first
/// name goes (ANNA-MARIE HART JR.: ANNA HART JR.), then all of it but its first letter; and what is still too long is as
/// large as it can be.
fn called(t: crate::kit::Type, name: &str, room: f32) -> (String, crate::kit::Type) {
    let least = t.high * 0.62;
    let words: Vec<&str> = name.split(' ').collect();
    let mut ways = vec![name.to_string()];
    if let [first, rest @ ..] = &words[..] && !rest.is_empty() {
        if let Some((one, _)) = first.split_once('-') {
            ways.push(format!("{one} {}", rest.join(" ")));
        }
        ways.push(format!("{}. {}", first.chars().next().unwrap_or(' '), rest.join(" ")));
        // (Two last names are one too many now.)
        if let Some((_, own)) = rest[0].split_once('-') {
            ways.push(format!("{}. {}", first.chars().next().unwrap_or(' '), std::iter::once(own).chain(rest[1..].iter().copied()).collect::<Vec<_>>().join(" ")));
        }
    }
    ways.iter().map(|w| (w.clone(), fit(t, w, room))).find(|w| w.1.high >= least).unwrap_or_else(|| { let w = ways.pop().unwrap(); let t = fit(t, &w, room); (w, t) })
}

/// Which try it is, and how far there is to go. (While the ball is dead: what comes next is not known to everyone yet, so
/// it stays as it was.)
pub fn down(p: &Play) -> String {
    let nth = ["1ST", "2ND", "3RD", "4TH"][(p.down.max(1) - 1).min(3) as usize];
    if kicks::off(p) { "KICKOFF".into() } else if p.tries != 0 { "TRY".into() } else if p.first >= seven::GOAL - 0.1 { format!("{nth} & GOAL") } else { format!("{nth} & {}", goes(p)) }
}

/// So large is everything on a screen this high.
pub fn scale(size: (f32, f32)) -> f32 {
    (size.1 / 1080.0).max(0.45)
}

/// From one corner to the next, `n` of them round a square on the ground, `half` as wide: its corners only.
fn corners_on(aim: Vec3, half: f32, turn: f32) -> [[Vec3; 3]; 4] {
    std::array::from_fn(|i| {
        let at = |a: f32, r: f32| { let (s, c) = (turn + a).sin_cos(); aim + Vec3::new(c * r, 0.0, s * r) };
        let a = (i as f32 + 0.5) * std::f32::consts::FRAC_PI_2;
        let c = at(a, half * std::f32::consts::SQRT_2);
        let (b, d) = (at(a - std::f32::consts::FRAC_PI_2, half * std::f32::consts::SQRT_2), at(a + std::f32::consts::FRAC_PI_2, half * std::f32::consts::SQRT_2));
        [c.lerp(b, 0.28), c, c.lerp(d, 0.28)]
    })
}

/// (Not one of the nineteen.)
const TEMPER: usize = traits::COUNT;

/// A tag is this wide and high.
const PANE: [f32; 2] = [184.0, 104.0];
/// The pilot's window below it. The cards stand side by side in the lower right corner, so far from its edges and from
/// each other.
fn port() -> [f32; 2] {
    [184.0, if settings::on(Is::Pilots) { 192.0 } else { STRIP }]
}
const EDGE: f32 = 28.0;
const GAP: f32 = 10.0;
/// How wide the picture of what is worn is, in the lower left corner.
const WORN: f32 = 168.0;
/// Its lower edge has their club and number.
const STRIP: f32 = 30.0;
const APART: f32 = 6.0;
/// So much of a route is drawn (m).
const REACH: f32 = 26.0;

/// The floating tag: it swings after its place like something on a thread.
#[derive(Default)]
struct Tag {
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
    /// Whose it is (it fades out before it goes to somebody else).
    whose: Id,
    /// The window: where it hangs, how fast it goes, whether it is there, and what its pilot feels.
    port: [f32; 2],
    port_goes: [f32; 2],
    open: f32,
    /// Seconds since it opened, and since the tag came up.
    born: f32,
    came: f32,
    mood: Mood,
}

pub struct Ui {
    pub crew: Crew,
    /// Nobody plays: it is a game somebody only watches.
    pub watches: bool,
    /// The pictures in the windows, for the renderer.
    pub insets: Vec<Inset>,
    /// Whoever the person plays, whoever has the ball, and the nearest of the others to that one.
    tags: [Tag; 3],
    /// How far in from the right the cards reach, and from the left what is worn (pixels).
    reach: f32,
    left: f32,
    /// From where down there is room for what people write, along the right edge (pixels).
    pub posts: f32,
    /// The mouse, if it is over the window (pixels).
    pub mouse: Option<[f32; 2]>,
    /// Where the AI button is just now: x, y, wide, high.
    button: [f32; 4],
    /// How long ago what changed.
    watch: Watch,
    pub keys: bool,
    clock: f32,
    /// How far the play art has come up.
    art: f32,
    /// How the other games stand, and how much of the lower edge that takes (pixels).
    pub ticker: crate::ticker::Ticker,
    low: f32,
    /// Something to say for a moment, and how long ago it was said.
    said: (f32, String),
    /// How the pilot of whoever caught it feels in a replay, and in which play that was.
    caught: (u32, Mood),
    /// In which play somebody scored, and what there is to say of them.
    scored: (u32, Scorer),
    proud: Mood,
    /// Whose wear shows in the corner.
    bearer: Id,
    /// Which play it is, what broke last and who came in: as it was a frame ago.
    known: (u32, [u32; 3], [[u32; 2]; 2]),
    /// The play somebody has walked out with (which one of the match, and what it is), and for how long.
    called: ([u32; 3], f32),
}

/// How long it says what kind of play that is (s).
const TOLD: f32 = 2.3;

impl Ui {
    pub fn new() -> Ui {
        Ui { crew: Crew::new(), called: ([0; 3], 99.0), watches: false, insets: Vec::new(), tags: [Tag::default(), Tag::default(), Tag::default()], reach: 0.0, left: 0.0, posts: 0.0, mouse: None, button: [0.0; 4], watch: Watch::default(), keys: true, clock: 0.0, art: 0.0, ticker: Default::default(), low: 0.0, said: (9.0, String::new()), caught: (0, Mood::default()), known: Default::default(), bearer: NOBODY, scored: Default::default(), proud: Mood::default() }
    }

    /// Says who broke what, and who came in.
    fn tidings(&mut self, w: &World, p: &Play) {
        let Some(s) = w.query_ref::<&wear::Shop>().next() else { return };
        let now = (p.count, s.broke, s.news);
        let was = std::mem::replace(&mut self.known, now);
        let number = |club: u32, k: u32| {
            let parts = &w.resource::<russet_core::grunge::Parts>().0;
            let size = wear::Size::of(p.eleven != 0, play::squad(parts, club).count());
            play::robot(parts, margins::cast::of(w).is_some(), club, k as usize, size).and_then(|i| parts[i].name.rsplit('_').next()).map_or(String::new(), |n| last(&self.crew, &format!("{}_{n}", margins::stage::CLUBS[p.clubs[club as usize & 1] as usize].id)).unwrap_or(n.to_string()))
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
    fn saying(&mut self, out: &mut Out, size: (f32, f32), k: f32, dt: f32) {
        self.said.0 += dt;
        let stays = 1.9 - self.said.0;
        if stays > 0.0 && !self.said.1.is_empty() {
            let t = Face::Bold.at(15.0 * k);
            let (w, h) = (wide(t, &self.said.1) + 74.0 * k, 46.0 * k);
            let (x, y) = ((size.0 - w) * 0.5, size.1 - self.low - 158.0 * k);
            let from = out.len();
            plate(out, x, y, w, h, k, 1.0);
            rect(out, x, y, 6.0 * k, h, see(LIT, 1.0));
            rect(out, x + 24.0 * k, y + h * 0.5 - 5.0 * k, 10.0 * k, 10.0 * k, see(LIT, 1.0));
            mid(out, t, &decode(&self.said.1, self.said.0 - 0.12), x + 50.0 * k, y + h * 0.5, see(BONE, 1.0));
            comes(out, from, [x, y, w, h], self.said.0, stays, k, LIT);
        }
    }

    pub fn draw(&mut self, w: &World, p: &Play, eye: &Eye, size: (f32, f32), dt: f32, paused: bool) -> Out {
        let mut out = Vec::new();
        self.crew.outlook.looks(w, p);
        self.insets.clear();
        let k = scale(size) * settings::part(Is::Size);
        // (What comes in or goes takes its time in a paused game too.)
        let real = dt.max(1.0 / 240.0);
        self.watch.step(real);
        let dt = if paused { 0.0 } else { dt };
        self.clock += dt;
        let me = w.get::<Athlete>(Entity { index: p.human[0], generation: p.human[1] }).copied();
        // What everybody is about to do, and who they are, for as long as the person asks.
        self.art += (eye.reads as u32 as f32 - self.art) * (1.0 - (-14.0 * dt).exp());
        if p.drill == MATCH && !paused && self.art > 0.02 && p.phase == play::SET && p.talks == 0 {
            if settings::on(Is::Routes) {
                if p.side == 0 || self.watches {
                    self.routes(&mut out, w, p, eye, size, k);
                }
                if p.side != 0 || self.watches {
                    self.duties(&mut out, w, p, eye, size, k);
                }
            }
            if settings::on(Is::Named) {
                self.named(&mut out, w, p, eye, size, k);
            }
        }
        let runs = settings::on(Is::Ticker) && self.ticker.there();
        self.low = if runs { crate::ticker::HIGH * k } else { 0.0 };
        // (While it is paused there is only what the pause says.)
        if !paused {
            if runs {
                self.ticker.draw(&mut out, size, k);
            }
            if let Some(a) = &me {
                self.places(&mut out, w, p, a, eye, size, k);
            }
            if settings::on(Is::Cards) {
                self.cards(&mut out, w, p, eye, size, k, dt);
            } else {
                self.reach = 0.0;
            }
            if let Some(a) = me.as_ref().filter(|a| p.auto == 0 && p.side == 0 && kicks::ready(p) && a.slot == 0 && a.team == 0) {
                self.leg(&mut out, w, p, a, eye, size, k);
            }
        }
        self.button = [0.0; 4];
        (self.left, self.posts) = (0.0, EDGE * k);
        if !paused && !self.watches {
            self.switch(&mut out, p, size, k);
            self.posts = self.button[1] + self.button[3] + 14.0 * k;
        }
        if p.drill == MATCH && !paused {
            self.board(&mut out, w, p, k);
            // Whoever the person plays; with nobody playing, whoever has the ball, or had it last while it flies.
            if p.auto != 0 {
                if let Some((e, _)) = w.query_ref::<(Entity, &Athlete)>().find(|x| x.1.carries != 0) {
                    self.bearer = [e.index, e.generation];
                }
                if w.get::<Athlete>(Entity { index: self.bearer[0], generation: self.bearer[1] }).is_none() {
                    self.bearer = w.query_ref::<(Entity, &Athlete)>().find(|x| x.1.slot == 0).map_or(NOBODY, |x| [x.0.index, x.0.generation]);
                }
            } else {
                self.bearer = p.human;
            }
            let e = Entity { index: self.bearer[0], generation: self.bearer[1] };
            // (Out of a pilot's seat the dashboard says all of that.)
            if let Some(a) = w.get::<Athlete>(e).copied().filter(|_| eye.cam != crate::eye::Cam::First && settings::on(Is::Worn)) {
                self.corner(&mut out, w, e, &a, p, size, k);
            }
            self.tidings(w, p);
        }
        self.scorer(w, p);
        if !paused {
            self.tells(&mut out, p, size, k, dt);
            self.ending(&mut out, p, size, k, dt);
        }
        if settings::on(Is::Hints) && !paused && let Some(a) = &me {
            self.help(&mut out, p, a, size, k);
        }
        self.saying(&mut out, size, k, real);
        out
    }

    /// A play once more: dark bars, whom it is about with their pilot, which camera, and how to get on.
    pub fn replay(&mut self, w: &World, p: &Play, r: &Replay, size: (f32, f32), dt: f32) -> Out {
        let mut out = Vec::new();
        self.crew.outlook.looks(w, p);
        self.insets.clear();
        let k = scale(size) * settings::part(Is::Size);
        self.clock += dt;
        self.watch.step(dt);
        let bar = 66.0 * k;
        rect(&mut out, 0.0, 0.0, size.0, bar, see(INK, 1.0));
        rect(&mut out, 0.0, size.1 - bar, size.0, bar, see(INK, 1.0));
        self.posts = bar + 18.0 * k;
        let y = bar * 0.5;
        // What it is, on a block of its own.
        let t = Face::Wide.at(18.0 * k);
        let long = wide(t, "REPLAY") + 78.0 * k;
        rect(&mut out, 0.0, 0.0, long + 28.0 * k, bar, see(LIT, 1.0));
        if (self.clock * 2.5).fract() < 0.6 {
            rect(&mut out, 28.0 * k, y - 7.0 * k, 14.0 * k, 14.0 * k, see(INK, 1.0));
        }
        mid(&mut out, t, "REPLAY", 58.0 * k, y, see(INK, 1.0));
        barcode(&mut out, long + 44.0 * k, y - 10.0 * k, 120.0 * k, 20.0 * k, p.count, see(LINE, 1.0));
        let name = r.angle.name();
        let since = self.watch.since("angle", name.len() as u64 * 31 + name.as_bytes().first().copied().unwrap_or(0) as u64);
        let wrote = right(&mut out, Face::Bold.at(14.0 * k), &decode(name, since), size.0 - 34.0 * k, y, see(BONE, 1.0));
        right(&mut out, Face::Mono.at(12.0 * k), "CAMERA /", size.0 - 48.0 * k - wrote, y, see(DIM, 1.0));
        // How far it is, along the edge of the lower bar.
        let u = ((r.at() - r.from) / (r.to - r.from).max(0.1)).clamp(0.0, 1.0);
        ruler(&mut out, 0.0, size.1 - bar - 9.0 * k, size.0, 9.0 * k, 60, fine(k), see(BONE, 0.45));
        rect(&mut out, 0.0, size.1 - bar, size.0 * u, 4.0 * k, see(LIT, 1.0));
        let list = if self.keys { [("C", "CAMERA"), ("V", "THEATER"), ("SPACE", "CONTINUE")] } else { [("RS", "CAMERA"), ("Y", "THEATER"), ("A", "CONTINUE")] };
        let (y, high) = (size.1 - bar * 0.5 + 2.0 * k, 30.0 * k);
        let mut x = 34.0 * k;
        for (key, does) in list {
            crate::kit::does(&mut out, key, does, x, y, high, 1.0);
            x += crate::kit::does_wide(key, does, high) + 30.0 * k;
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
        let [ww, wh] = [170.0 * k, 186.0 * k];
        let (x, y) = (size.0 - 34.0 * k - ww, size.1 - 18.0 * k - wh);
        rect(&mut out, x, y, ww, wh, see(INK, 1.0));
        let b = 5.0 * k;
        if let Some(i) = self.caught.1.alive(&self.crew, &name, [ww - 2.0 * b, wh - 2.0 * b]) {
            self.insets.push(i);
            out.push(UiShape { picture: 1, ..UiShape::panel(x + b, y + b, ww - 2.0 * b, wh - 2.0 * b, 0.0, see(BONE, 1.0)) });
        }
        corners(&mut out, x, y, ww, wh, 18.0 * k, 3.0 * k, see(LIT, 1.0));
        let club = club_of(p, if a.team == 0 { p.club } else { 1 - p.club.min(1) });
        let number = name.rsplit('_').next().unwrap_or("").to_string();
        // (The one trait that counted: hands for whoever caught it, strength for whoever only ran.)
        let trait_ = if r.since().is_some() { traits::HANDS } else { traits::STRENGTH };
        let (word, worth) = (traits::NAMES[trait_], format!("{:.0}", a.live[trait_]));
        let h = 50.0 * k;
        let y = size.1 - bar - 14.0 * k - h;
        let since = r.clock - 0.35;
        let from = out.len();
        let who = self.crew.called(&name).unwrap_or_else(|| format!("{} {}", club.0, number));
        let (t, s, n) = (Face::Wide.at(16.0 * k), Face::Mono.at(12.0 * k), Face::Big.at(30.0 * k));
        let one = wide(t, &who) + 44.0 * k;
        let two = wide(s, word) + wide(n, &worth) + 52.0 * k;
        let x = x - 8.0 * k - one - two;
        rect(&mut out, x, y, one, h, see(BONE, 1.0));
        rect(&mut out, x, y, 8.0 * k, h, see(club.1, 1.0));
        mid(&mut out, t, &who, x + 26.0 * k, y + h * 0.5, see(INK, 1.0));
        plate(&mut out, x + one, y, two, h, k, 1.0);
        let at = x + one + 18.0 * k;
        let l = mid(&mut out, s, word, at, y + h * 0.5, see(DIM, 1.0));
        mid(&mut out, n, &worth, at + l + 16.0 * k, y + h * 0.5, see(LIT, 1.0));
        comes(&mut out, from, [x, y, one + two, h], since, 9.0, k, LIT);
        out
    }

    /// The windows: only for whoever the person plays, whoever has the ball, and the nearest of the others to them.
    #[allow(clippy::too_many_arguments)]
    fn cards(&mut self, out: &mut Out, w: &World, p: &Play, eye: &Eye, size: (f32, f32), k: f32, dt: f32) {
        let men: Vec<(Id, Athlete, Vec3)> = w.query_ref::<(Entity, &Athlete)>().filter_map(|(e, a)| { let i = [e.index, e.generation]; Some((i, *a, limb(w, i, body::PELVIS)?.0)) }).collect();
        // (Whom somebody only looks after, or out of whose head they look, is theirs as well.)
        let mine = if p.auto == 0 || eye.cam.free() { p.human } else { NOBODY };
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
        let scene = Scene { w, p, eye, size, k, dt, low: self.low, crew: &self.crew };
        // Each line in a colour of their club: the first one its first, the next one another.
        let whose = self.tags.each_ref().map(|t| men.iter().find(|m| m.0 == t.whose).map(|m| if m.1.team == 0 { p.club.min(1) } else { 1 - p.club.min(1) }));
        let hues = lines(whose, [0, 1].map(|c| {
            let club = p.clubs[c] as usize;
            let [a, b] = margins::brand::hues(club);
            [a, b, self.crew.who.iter().find(|s| s.club == club).map_or_else(|| margins::forge::Paint::club(club, false).third, |s| s.suit.0[2])]
        }));
        // Side by side from the corner on: the person's own, whoever has the ball, the other one.
        let mut x = size.0 - EDGE * k;
        self.reach = size.0 - x;
        for (i, t) in self.tags.iter_mut().enumerate() {
            if t.whose != wants[i] && t.show.max(t.open) < 0.05 {
                *t = Tag { whose: wants[i], ..Default::default() };
            }
            let Some(a) = men.iter().find(|m| m.0 == t.whose).map(|m| m.1) else {
                *t = Tag { whose: NOBODY, ..Default::default() };
                continue;
            };
            x -= port()[0] * k;
            card(t, out, &mut self.insets, &scene, &a, x, t.whose == wants[i], hues[i]);
            self.reach = size.0 - x;
            x -= GAP * k;
        }
    }

    /// The switch in the corner: whether the computer plays the person's player.
    fn switch(&mut self, out: &mut Out, p: &Play, size: (f32, f32), k: f32) {
        let (h, one) = (40.0 * k, 62.0 * k);
        let head = 58.0 * k;
        let lead = if self.keys { 40.0 * k } else { 0.0 };
        let w = lead + head + 2.0 * one;
        let (x, y) = (size.0 - w - 28.0 * k, 28.0 * k);
        self.button = [x, y, w, h];
        let since = self.watch.since("auto", p.auto as u64);
        let hot = self.over();
        plate(out, x, y, w, h, k, 1.0);
        let t = Face::Bold.at(13.0 * k);
        mid(out, t, "AI", x + lead + 18.0 * k, y + h * 0.5, see(DIM, 1.0));
        for (i, word) in ["OFF", "ON"].into_iter().enumerate() {
            let own = (p.auto != 0) == (i == 1);
            let (bx, by, bw, bh) = (x + lead + head + i as f32 * one, y + 4.0 * k, one - 4.0 * k, h - 8.0 * k);
            let from = out.len();
            if own {
                rect(out, bx, by, bw, bh, see(if i == 1 { LIT } else { BONE }, 1.0));
            } else if hot {
                rect(out, bx, by, bw, bh, see(ROW, 1.0));
            }
            center(out, t, word, bx + bw * 0.5, y + h * 0.5, see(if own { INK } else { DIM }, 1.0));
            if own && since < 0.3 {
                comes(out, from, [bx, by, bw, bh], since, 9.0, k, LIT);
            }
        }
        if hot {
            frame(out, x, y, w, h, 2.0 * k, see(LIT, 1.0));
        }
        if self.keys {
            crate::kit::key(out, "I", x + 7.0 * k, y + h * 0.5, 28.0 * k, see(BONE, 1.0));
        }
    }

    /// What those who attack are called, by slot: for whoever picks a play.
    pub fn called(&self, w: &World) -> Vec<(u32, String)> {
        let Some(parts) = w.try_resource::<Parts>() else { return Vec::new() };
        w.query_ref::<(Entity, &Athlete, &Shape)>().filter(|x| x.1.team == 0).filter_map(|(_, a, s)| {
            let name = self.crew.called(&parts.0.get(s.hull_index())?.name)?.to_uppercase();
            Some((a.slot, name.split_once(". ").map_or(name.clone(), |n| n.1.to_string())))
        }).collect()
    }

    /// Whether the mouse is on the switch.
    pub fn over(&self) -> bool {
        let [x, y, w, h] = self.button;
        self.mouse.is_some_and(|m| (x..x + w).contains(&m[0]) && (y..y + h).contains(&m[1]))
    }

    /// What hangs in the field itself: whom a button throws to, and where a pass comes down.
    #[allow(clippy::too_many_arguments)]
    fn places(&self, out: &mut Out, w: &World, p: &Play, a: &Athlete, eye: &Eye, size: (f32, f32), k: f32) {
        if a.job == Job::Passer as u32 && a.carries != 0 && p.kick == 0 && play::passes(p) && p.phase != play::OVER && !eleven::only_runs(p) {
            for (i, (button, slot)) in margins::design::to(p).into_iter().enumerate() {
                let who = w.query_ref::<(Entity, &Athlete)>().find(|(_, x)| x.slot == slot).map(|(e, _)| [e.index, e.generation]);
                let Some(at) = who.and_then(|i| limb(w, i, body::HEAD)).and_then(|(h, _)| eye.on_screen(h + Vec3::Y * 0.62, size)) else { continue };
                let name = self.key_of(i);
                let lit = p.button == button && p.held > 0.0;
                let d = 36.0 * k;
                let (x, y) = (at[0] - d * 0.5, at[1] - d * 0.5);
                rect(out, x, y, d, d, see(PANEL, 0.94));
                // (It fills as the throw goes from a bullet to a lob.)
                let hard = if lit { (p.held / 0.40).clamp(0.0, 1.0) } else { 0.0 };
                rect(out, x, y + d * (1.0 - hard), d, d * hard, see(LIT, 1.0));
                frame(out, x, y, d, d, 2.0 * k, see(if lit { LIT } else { BONE }, 1.0));
                rect(out, at[0] - k, y + d, 2.0 * k, 9.0 * k, see(if lit { LIT } else { BONE }, 1.0));
                center(out, Face::Bold.at(17.0 * k), name, at[0], at[1], see(if hard > 0.5 { INK } else { BONE }, 1.0));
                if lit {
                    corners(out, x - 7.0 * k, y - 7.0 * k, d + 14.0 * k, d + 14.0 * k, 9.0 * k, 2.0 * k, see(LIT, 1.0));
                }
            }
        }
        if let Some((b, _)) = w.query_ref::<(&Ball, &Transform)>().next().filter(|x| x.0.state == THROWN && x.0.dead == 0) {
            // A mark on the grass, and corners that close round it as the ball comes.
            let aim = Vec3::new(b.aim[0], 0.02, b.aim[2]);
            let left = (1.0 - b.clock / b.after.max(0.1)).clamp(0.0, 1.0);
            let line = |a: Vec3, b: Vec3, thick: f32, c: [u8; 4], out: &mut Out| {
                if let (Some(a), Some(b)) = (eye.on_screen(a, size), eye.on_screen(b, size)) {
                    out.push(UiShape { round: 0.0, ..UiShape::line(a, b, thick, c) });
                }
            };
            for [a, b] in [[Vec3::X, -Vec3::X], [Vec3::Z, -Vec3::Z]] {
                line(aim + a * 0.22, aim + b * 0.22, 2.0 * k, see(BONE, 0.9), out);
            }
            for (half, turn, thick, c) in [(0.50, 0.0, 2.2, see(BONE, 0.9)), (0.50 + 1.6 * left, left * 0.9, 3.4, see(LIT, 1.0))] {
                for [a, b, c_] in corners_on(aim, half, turn) {
                    line(a, b, thick * k, c, out);
                    line(b, c_, thick * k, c, out);
                }
            }
        }
    }

    /// What is pressed to throw to number `i` of them.
    fn key_of(&self, i: usize) -> &'static str {
        if self.keys { ["1", "2", "3", "4", "5"][i] } else { ["A", "X", "Y", "B", "RB"][i] }
    }
    /// The same for whoever is in this slot, if this play may throw to them at all.
    fn throws_to(&self, p: &Play, slot: u32) -> Option<&'static str> {
        if p.kick != 0 || !play::passes(p) || eleven::only_runs(p) || slot == margins::design::NONE {
            return None;
        }
        margins::design::to(p).iter().position(|t| t.1 == slot).map(|i| self.key_of(i))
    }

    /// Everybody's name below their feet, the person's own first; one that would cover another waits.
    fn named(&self, out: &mut Out, w: &World, p: &Play, eye: &Eye, size: (f32, f32), k: f32) {
        let Some(parts) = w.try_resource::<Parts>() else { return };
        let mine = if p.auto == 0 { p.human } else { NOBODY };
        let mut all: Vec<(f32, [f32; 2], bool, String, C)> = w.query_ref::<(Entity, &Athlete, &Shape)>().filter_map(|(e, a, s)| {
            let i = [e.index, e.generation];
            if i == mine && eye.cam == crate::eye::Cam::First {
                return None;
            }
            let hips = limb(w, i, body::PELVIS)?.0;
            let at = eye.on_screen(Vec3::new(hips.x, 0.0, hips.z), size)?;
            let name = self.crew.called(&parts.0.get(s.hull_index())?.name)?.to_uppercase();
            Some((if i == mine { -1.0 } else { hips.distance(eye.view.eye) }, at, i == mine, name, club_of(p, wear::club(p, a) as u32).1))
        }).collect();
        all.sort_by(|a, b| a.0.total_cmp(&b.0));
        let show = self.art;
        let mut taken: Vec<[f32; 4]> = Vec::new();
        for (_, at, main, name, hue) in all {
            // (The last name alone: there are twenty two of them.)
            let name = name.rsplit(' ').next().unwrap_or(&name);
            let t = Face::Bold.at(if main { 14.0 } else { 12.0 } * k);
            let (tw, h) = (wide(t, name), (if main { 22.0 } else { 18.0 } * k).max(t.high * 1.35));
            let full = tw + 18.0 * k;
            let x = at[0] - full * 0.5;
            // (Below the feet, or a line or two further down where somebody else has that place.)
            let free = |y: f32| x >= 0.0 && x + full <= size.0 && y + h <= size.1 && !taken.iter().any(|q| x < q[0] + q[2] && q[0] < x + full && y < q[1] + q[3] && q[1] < y + h);
            let Some(y) = (0..4).map(|n| at[1] + 9.0 * k + (h + 3.0 * k) * n as f32).find(|y| free(*y)) else { continue };
            taken.push([x - 2.0 * k, y - 1.0 * k, full + 4.0 * k, h + 2.0 * k]);
            rect(out, x, y, full, h, see(if main { BONE } else { PANEL }, 0.92 * show));
            rect(out, x, y, 5.0 * k, h, see(hue, show));
            mid(out, t, name, x + 11.0 * k, y + h * 0.5, see(if main { INK } else { BONE }, show));
        }
    }

    /// What a leg has in it, and where that would take the ball: the bar fills while the button is down, and the margin
    /// where it is met clean lies just below all there is, wider for those who kick true. On the field the way it goes
    /// sways with the leg.
    #[allow(clippy::too_many_arguments)]
    fn leg(&self, out: &mut Out, w: &World, p: &Play, a: &Athlete, eye: &Eye, size: (f32, f32), k: f32) {
        let Some((_, ball)) = w.query_ref::<(&Ball, &Transform)>().next() else { return };
        let load = if p.load > 0.0 { p.load } else { 1.0 };
        let (to, v) = kicks::aimed(a, p, ball.pos, load);
        let line = |a: Vec3, b: Vec3, thick: f32, c: [u8; 4], out: &mut Out| {
            if let (Some(a), Some(b)) = (eye.on_screen(a, size), eye.on_screen(b, size)) {
                out.push(UiShape { round: 0.0, ..UiShape::line(a, b, thick, c) });
            }
        };
        let hot = p.load > 0.0;
        // Along the way it would fly, a dash at a time.
        let from = ball.pos;
        let t = if v.x > 0.1 { (to.x - from.x) / v.x } else { 0.0 };
        let at = |u: f32| margins::flight::at(from, v, t * u, 1.0 / 120.0).max(Vec3::new(f32::MIN, 0.03, f32::MIN));
        let n = 22;
        for i in 1..n {
            let (u, q) = (i as f32 / n as f32, (i as f32 + 0.5) / n as f32);
            line(at(u), at(q), (3.4 - 2.0 * u) * k, see(if hot { LIT } else { BONE }, 0.30 + 0.55 * (1.0 - u)), out);
        }
        if p.kick == kicks::GOAL {
            // Between the posts: a frame that hangs where it would come through.
            let good = to.z.abs() < kicks::APART && to.y > kicks::BAR;
            if let Some(s) = eye.on_screen(to, size) {
                let d = 15.0 * k;
                corners(out, s[0] - d, s[1] - d, 2.0 * d, 2.0 * d, 9.0 * k, 3.0 * k, see(if good { LIT } else { RED }, 1.0));
                rect(out, s[0] - 2.0 * k, s[1] - 2.0 * k, 4.0 * k, 4.0 * k, see(BONE, 1.0));
            }
        } else {
            for (half, turn, thick) in [(0.9, self.clock * 0.6, 3.0), (0.35, 0.0, 2.0)] {
                for [a, b, c_] in corners_on(Vec3::new(to.x, 0.02, to.z), half, turn) {
                    line(a, b, thick * k, see(if hot { LIT } else { BONE }, 1.0), out);
                    line(b, c_, thick * k, see(if hot { LIT } else { BONE }, 1.0), out);
                }
            }
        }
        // The bar.
        let (w_, h) = (520.0 * k, 26.0 * k);
        let (x, y) = ((size.0 - w_) * 0.5, size.1 - self.low - 128.0 * k);
        let small = Face::Mono.at(11.0 * k);
        plate(out, x - 14.0 * k, y - 26.0 * k, w_ + 28.0 * k, h + 40.0 * k, k, 1.0);
        mid(out, small, "LEG", x, y - 12.0 * k, see(DIM, 1.0));
        let yards = if p.kick == kicks::GOAL { format!("{} YD TO GO, {} IN IT", kicks::yards(p), kicks::longest(a.live[traits::KICK_POWER])) } else { format!("{:.0} YD", (to.x - p.line) / seven::YARD) };
        right(out, small, &yards, x + w_, y - 12.0 * k, see(BONE, 1.0));
        let all = 1.15;
        let on = |v: f32| x + w_ * (v / all).clamp(0.0, 1.0);
        let clean = kicks::margin(a.live[traits::KICK_ACCURACY]);
        rect(out, x, y, w_, h, see(ROW, 1.0));
        rect(out, on(1.0 - clean), y, on(1.02) - on(1.0 - clean), h, see(LIT, 0.38));
        rect(out, on(1.02), y, x + w_ - on(1.02), h, see(RED, 0.45));
        let c = if p.load > 1.02 { RED } else if p.load > 1.0 - clean { LIT } else { BONE };
        rect(out, x, y + 6.0 * k, on(p.load) - x, h - 12.0 * k, see(c, 1.0));
        ruler(out, x, y, w_, h, 23, fine(k), see(INK, 0.55));
        rect(out, on(1.0) - k, y - 5.0 * k, 3.0 * k, h + 10.0 * k, see(BONE, 1.0));
    }

    /// The routes of the play that is called, dotted on the grass until the ball is on its way: only for whose play it is.
    fn routes(&self, out: &mut Out, w: &World, p: &Play, eye: &Eye, size: (f32, f32), k: f32) {
        let show = self.art;
        // Over everybody a pass may go to: the key that throws to them, as it stands there once the ball is snapped.
        for (_, slot) in margins::design::to(p) {
            let Some(name) = self.throws_to(p, slot) else { continue };
            let who = w.query_ref::<(Entity, &Athlete)>().find(|(_, x)| x.slot == slot && x.team == 0).map(|(e, _)| [e.index, e.generation]);
            let Some(at) = who.and_then(|i| limb(w, i, body::HEAD)).and_then(|(h, _)| eye.on_screen(h + Vec3::Y * 0.62, size)) else { continue };
            let (d, first) = (34.0 * k, eleven::first(p, slot));
            let (x, y) = (at[0] - d * 0.5, at[1] - d * 0.5);
            rect(out, x, y, d, d, see(if first { RED } else { PANEL }, 0.94 * show));
            frame(out, x, y, d, d, 2.0 * k, see(BONE, show));
            rect(out, at[0] - k, y + d, 2.0 * k, 9.0 * k, see(BONE, show));
            center(out, Face::Bold.at(17.0 * k), name, at[0], at[1], see(BONE, show));
        }
        // (On a run only the way the runner goes; of a drawn play everybody who runs a route or gets the ball.)
        let ways: Vec<u32> = match margins::design::of(p) {
            Some(d) => (0..11).filter(|k| !d.men[*k].way.is_empty() && (d.catches(*k) || d.steps.iter().any(|s| s.who as usize == *k))).map(|k| margins::design::SLOTS[k]).collect(),
            None => play::TO.into_iter().map(|x| x.1).filter(|s| *s == seven::RUNNER || !eleven::only_runs(p)).collect(),
        };
        for slot in ways {
            let Some((e, a)) = w.query_ref::<(Entity, &Athlete)>().find(|x| x.1.slot == slot && x.1.team == 0) else { continue };
            let Some((hips, _)) = limb(w, [e.index, e.generation], body::PELVIS) else { continue };
            // (From where they will stand, if they are still on their way there.)
            let mut at = if a.post == [0.0; 2] { Vec3::new(hips.x, 0.02, hips.z) } else { Vec3::new(a.post[0], 0.02, a.post[1]) };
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
                        way.push((next, s, (15.0 / (here - eye.view.eye).length().max(5.0)).clamp(0.85, 1.5) * k));
                    }
                    next += 0.5;
                }
                along += d;
                at = to;
            }
            // (Where the passer is meant to look first is red.)
            let first = eleven::first(p, slot);
            let c = if first { RED } else { BONE };
            let fade = |u: f32| show * (1.0 - 0.45 * u / REACH);
            for q in way.windows(2) {
                out.push(UiShape { round: 0.0, ..UiShape::line(q[0].1, q[1].1, 8.0 * q[0].2, see(INK, 0.40 * fade(q[0].0))) });
            }
            for q in way.windows(2) {
                // (A light runs along it, the way it goes.)
                let run = 1.0 - (q[0].0 - self.clock * 12.0).rem_euclid(18.0) / 4.0;
                out.push(UiShape { round: 0.0, ..UiShape::line(q[0].1, q[1].1, if run > 0.0 { 5.0 } else if first { 3.4 } else { 2.6 } * q[0].2, see(if run > 0.0 { mix(c, LIT, if first { 0.45 } else { 1.0 }) } else { c }, fade(q[0].0))) });
            }
            if let Some(q) = way.last() {
                // (Its end says which key throws there.)
                let key = self.throws_to(p, slot);
                let d = if key.is_some() { 24.0 } else { 13.0 } * q.2;
                rect(out, q.1[0] - d * 0.5 - 2.0, q.1[1] - d * 0.5 - 2.0, d + 4.0, d + 4.0, see(INK, 0.6 * fade(q.0)));
                rect(out, q.1[0] - d * 0.5, q.1[1] - d * 0.5, d, d, see(if first { RED } else { LIT }, fade(q.0)));
                if let Some(key) = key {
                    center(out, Face::Bold.at(d * 0.55), key, q.1[0], q.1[1], see(if first { LIT } else { INK }, fade(q.0)));
                }
            }
        }
    }

    /// What the defense is about to do, on the grass: red for whoever comes, a broken line to the man somebody has, and
    /// the patch of field somebody keeps.
    fn duties(&self, out: &mut Out, w: &World, p: &Play, eye: &Eye, size: (f32, f32), k: f32) {
        use margins::cover::{DEEP, MAN, ZONE};
        let show = self.art;
        let near = |at: Vec3| (15.0 / (at - eye.view.eye).length().max(5.0)).clamp(0.75, 1.4) * k;
        let line = |out: &mut Out, a: Vec3, b: Vec3, thick: f32, c: [u8; 4]| {
            if let (Some(x), Some(y)) = (eye.on_screen(a, size), eye.on_screen(b, size)) {
                out.push(UiShape { round: 0.0, ..UiShape::line(x, y, thick * near((a + b) * 0.5), c) });
            }
        };
        let from = |a: &Athlete, hips: Vec3| if a.post == [0.0; 2] { Vec3::new(hips.x, 0.02, hips.z) } else { Vec3::new(a.post[0], 0.02, a.post[1]) };
        for (e, a) in w.query_ref::<(Entity, &Athlete)>().filter(|x| x.1.team == 1) {
            let Some((hips, _)) = limb(w, [e.index, e.generation], body::PELVIS) else { continue };
            let me = from(a, hips);
            let marked = w.get::<Athlete>(Entity { index: a.mark[0], generation: a.mark[1] }).and_then(|m| Some(from(m, limb(w, a.mark, body::PELVIS)?.0)));
            if a.job == Job::Rusher as u32 {
                // (To where the passer stands, or as far as there is to see it.)
                let to = me.lerp(Vec3::new(p.line - 4.6, 0.02, me.z * 0.35), 0.8);
                let way = (to - me).normalize_or(Vec3::NEG_X);
                let side = Vec3::new(-way.z, 0.0, way.x);
                line(out, me, to, 8.0, see(INK, 0.40 * show));
                for (a, b) in [(me, to), (to, to - way * 0.7 + side * 0.45), (to, to - way * 0.7 - side * 0.45)] {
                    line(out, a, b, 3.4, see(RED, show));
                }
            } else if a.duty == ZONE || a.duty == DEEP {
                let mid = Vec3::new(p.line + a.zone[0], 0.02, a.zone[1]);
                let (r, deep) = (a.zone[2].min(9.0), a.duty == DEEP);
                let c = if deep { LIT } else { BONE };
                let ring = |n: usize| { let u = n as f32 / 40.0 * std::f32::consts::TAU; mid + Vec3::new(u.sin() * r.min(4.0) * if deep { 0.8 } else { 0.7 }, 0.0, u.cos() * r) };
                for n in 0..40 {
                    // (A dark edge under it: it has to show on bright grass.)
                    line(out, ring(n), ring(n + 1), 7.0, see(INK, 0.35 * show));
                }
                (0..40).for_each(|n| line(out, ring(n), ring(n + 1), if deep { 4.2 } else { 2.8 }, see(c, 0.95 * show)));
                for n in 1..6 {
                    // Lines across, thin: whose it is even where two of them meet.
                    let z = r * (n as f32 / 3.0 - 1.0);
                    let half = r.min(4.0) * if deep { 0.8 } else { 0.7 } * (1.0 - (z / r) * (z / r)).max(0.0).sqrt();
                    line(out, mid + Vec3::new(-half, 0.0, z), mid + Vec3::new(half, 0.0, z), 1.6, see(c, 0.35 * show));
                }
                line(out, me, mid, 2.4, see(c, 0.75 * show));
            } else if let Some(to) = marked.filter(|_| a.duty == MAN || a.duty == 0) {
                let n = (me.distance(to) / 0.8).ceil().max(1.0) as usize;
                for i in (0..n).step_by(2) {
                    let (a, b) = (me.lerp(to, i as f32 / n as f32), me.lerp(to, ((i + 1) as f32 / n as f32).min(1.0)));
                    line(out, a, b, 6.0, see(INK, 0.40 * show));
                    line(out, a, b, 2.8, see(BONE, show));
                }
            }
        }
    }

    /// The board in the corner: who has how much, who has the ball, the clock, and how far there is to go; under it the
    /// field from one goal line to the other with the ball on it, and the name of the play while there is a choice.
    fn board(&mut self, out: &mut Out, w: &World, p: &Play, k: f32) {
        let (x, y, h) = (28.0 * k, 28.0 * k, 60.0 * k);
        let cy = y + h * 0.5;
        let (small, name, big) = (Face::Mono.at(11.0 * k), Face::Wide.at(15.0 * k), Face::Big.at(36.0 * k));
        let to_go = goes(p);
        let down = down(p);
        let mut at = x;
        for i in 0..2 {
            let (short, c) = club_of(p, i as u32);
            let has = p.club.min(1) as usize == i;
            let long = 172.0 * k;
            let from = out.len();
            // (Whoever has the ball stands on a light tile.)
            if has { rect(out, at, y, long, h, see(BONE, 1.0)) } else { plate(out, at, y, long, h, k, 1.0) }
            rect(out, at, y, 9.0 * k, h, see(c, 1.0));
            rect(out, at + 9.0 * k, y, 4.0 * k, h, see(margins::brand::hues(p.clubs[i] as usize)[1], 1.0));
            let ink = if has { INK } else { BONE };
            mid(out, name, short, at + 24.0 * k, y + 22.0 * k, see(ink, 1.0));
            // (A mark for each time out left.)
            for j in 0..seven::OUTS {
                let (sx, sy, d) = (at + 24.0 * k + j as f32 * 16.0 * k, y + 39.0 * k, 9.0 * k);
                if j < p.outs[i] { rect(out, sx, sy, d, d, see(ink, 1.0)) } else { frame(out, sx, sy, d, d, fine(k), see(ink, 0.45)) }
            }
            let since = self.watch.since(["score 0", "score 1"][i], p.score[i] as u64);
            let n = out.len();
            right(out, big, &p.score[i].to_string(), at + long - 16.0 * k, cy, see(if since < 1.5 && (since * 8.0).fract() < 0.5 { LIT } else { ink }, 1.0));
            slips(out, n, [at, cy - big.high * 0.5, long, big.high], (1.0 - since / 0.8).max(0.0) * 22.0 * k, (since * 24.0) as u32);
            // (The ball changes hands.)
            let turned = self.watch.since(["has 0", "has 1"][i], has as u64);
            if turned < 0.3 && has {
                comes(out, from, [at, y, long, h], turned, 9.0, k, LIT);
            }
            at += long + 4.0 * k;
        }
        // The clock.
        let left = p.left.ceil() as u32;
        let long = 118.0 * k;
        plate(out, at, y, long, h, k, 1.0);
        mid(out, small, &format!("QTR {}", p.quarter), at + 18.0 * k, y + 19.0 * k, see(DIM, 1.0));
        let late = p.left < 15.0;
        let own = Face::Bold.at(18.0 * k);
        mid(out, own, &format!("{}:{:02}", left / 60, left % 60), at + 18.0 * k, y + 41.0 * k, see(if late { RED } else { BONE }, 1.0));
        at += long + 4.0 * k;
        // What is left until it has to be snapped.
        if margins::pace::on(p) && matches!(p.phase, play::SET | play::OVER) && p.over == 0 && p.waits() > 0.0 {
            let s = p.waits().ceil();
            rect(out, at, y, 62.0 * k, h, see(PANEL, PLATE));
            center(out, own, &format!("{s:02.0}"), at + 31.0 * k, cy, see(if s <= 5.0 && p.phase == play::SET { RED } else { DIM }, 1.0));
            at += 66.0 * k;
        }
        // How far there is to go.
        let long = wide(name, &down) + 40.0 * k;
        let since = self.watch.since("down", p.down as u64 * 1000 + to_go as u64 + 100_000 * p.club as u64);
        let from = out.len();
        rect(out, at, y, long, h, see(LIT, 1.0));
        mid(out, name, &down, at + 20.0 * k, cy, see(INK, 1.0));
        comes(out, from, [at, y, long, h], since, 9.0, k, BONE);
        at += long;
        // From one goal line to the other: where it was snapped, where they have to get, and the ball.
        let (fw, fy) = (at - x, y + h + 8.0 * k);
        // (As from the stands: one club goes to the right, the other to the left.)
        let way = if p.club == 1 { -1.0 } else { 1.0 };
        let on = |v: f32| x + fw * ((way * v / seven::GOAL).clamp(-1.0, 1.0) * 0.5 + 0.5);
        rect(out, x, fy, fw, 20.0 * k, see(PANEL, PLATE));
        let (a, b) = (on(p.line), on(p.first));
        let goes = !kicks::off(p) && p.tries == 0;
        if goes {
            rect(out, a.min(b), fy, (b - a).abs(), 20.0 * k, see(LIT, 0.26));
        }
        ruler(out, x, fy + 4.0 * k, fw, 12.0 * k, 20, fine(k), see(BONE, 0.40));
        rect(out, if goes { b } else { a } - k, fy, 3.0 * k, 20.0 * k, see(LIT, 1.0));
        if let Some((_, t)) = w.query_ref::<(&Ball, &Transform)>().next() {
            rect(out, on(t.pos.x) - 5.0 * k, fy + 4.0 * k, 10.0 * k, 12.0 * k, see(BONE, 1.0));
        }
        // Beside it: who has called time, or that it is about to be snapped for them.
        // (With a clock for the next play, that one.)
        let paced = margins::pace::on(p);
        let left = if paced { p.waits() } else { seven::SNAPS - p.clock };
        let word = if p.flag != 0 && p.phase != play::SET {
            Some(("FLAG".to_string(), RED, 1))
        } else if p.called != 0 && p.phase == play::OVER {
            Some((format!("TIME OUT {}", club_of(p, p.called - 1).0), BONE, 2))
        } else if p.phase == play::SET && p.auto == 0 && p.side == 0 && left < 9.0 && p.kick == 0 && p.talks == 0 {
            Some((format!("SNAP IN {}", left.ceil().max(0.0)), if left < 4.0 { RED } else { BONE }, 3))
        } else {
            None
        };
        let since = self.watch.since("word", word.as_ref().map_or(0, |w| w.2));
        if let Some((word, c, _)) = word {
            let (x, long) = (at + 4.0 * k, wide(name, &word) + 40.0 * k);
            let from = out.len();
            rect(out, x, y, long, h, see(c, 1.0));
            mid(out, name, &word, x + 20.0 * k, cy, see(INK, 1.0));
            comes(out, from, [x, y, long, h], since, 9.0, k, LIT);
        }
        if p.phase == play::SET && p.side == 0 {
            let call = if p.talks != 0 { "CHOOSE A PLAY" } else { seven::name(p) };
            let from = match p.kick {
                0 if p.talks != 0 => String::new(),
                0 if p.eleven != 0 => eleven::formation(p).to_string(),
                kicks::GOAL => format!("{} YD, LEG {}", kicks::yards(p), kicks::longest(p.legs[p.club as usize & 1][0])),
                0 if p.tries != 0 => "FOR TWO".into(),
                _ => String::new(),
            };
            let from = from.as_str();
            let since = self.watch.since("call", call.bytes().fold(p.count as u64, |h, b| h.wrapping_mul(31) + b as u64)).min(p.clock);
            let (y, h) = (fy + 28.0 * k, 44.0 * k);
            let gap = if from.is_empty() { 0.0 } else { 18.0 * k };
            let long = wide(name, call) + gap + wide(small, from) + 48.0 * k;
            let n = out.len();
            plate(out, x, y, long, h, k, 1.0);
            rect(out, x, y, 9.0 * k, h, see(LIT, 1.0));
            let l = mid(out, name, call, x + 26.0 * k, y + h * 0.5, see(LIT, 1.0));
            mid(out, small, from, x + 26.0 * k + l + gap, y + h * 0.5, see(DIM, 1.0));
            comes(out, n, [x, y, long, h], since, 9.0, k, LIT);
        }
    }

    /// In the corner during a play: how whoever the person is, or whoever has the ball, holds together, and what there
    /// is to run on.
    #[allow(clippy::too_many_arguments)]
    fn corner(&mut self, out: &mut Out, w: &World, me: Entity, a: &Athlete, p: &Play, size: (f32, f32), k: f32) {
        let (Some(s), Some(parts), Some(hulls)) = (w.get::<Shape>(me), w.try_resource::<Parts>(), w.try_resource::<Hulls>()) else { return };
        let Some(part) = parts.0.get(s.hull_index()) else { return };
        let throws = a.team == 0 && a.job == Job::Passer as u32;
        // (Dots of whole pixels: as many as go into the height there is.)
        let one = (2.6 * k).round().max(1.0);
        let f = figure::of(part, &hulls.0, (164.0 * k / one) as usize);
        let (w_, h) = (WORN * k, if throws { 270.0 } else { 238.0 } * k);
        let (x, y) = (EDGE * k, size.1 - self.low - h - EDGE * k);
        self.left = w_ + GAP * k;
        let since = self.watch.since("who", me.to_bits());
        let from = out.len();
        plate(out, x, y, w_, h, k, 1.0);
        let small = Face::Mono.at(10.0 * k);
        f.draw(out, x + w_ * 0.5, y + 18.0 * k, one, &a.worn, &a.zaps, self.clock, 1.0);
        let club = club_of(p, wear::club(p, a) as u32);
        let number = format!("{} {}", club.0, part.name.rsplit('_').next().unwrap_or(""));
        rect(out, x, y, 5.0 * k, h, see(club.1, 1.0));
        let up_ = out.len();
        write(out, Face::Bold.at(12.0 * k), &number, 0.0, 0.0, see(BONE, 1.0));
        up(out, up_, x + 11.0 * k, y + 12.0 * k + wide(Face::Bold.at(12.0 * k), &number));
        for (i, (word, full)) in [("STA", a.wind), ("ARM", a.arm)].into_iter().take(1 + throws as usize).enumerate() {
            let y = y + (206.0 + 32.0 * i as f32) * k;
            mid(out, small, word, x + 14.0 * k, y, see(DIM, 1.0));
            cells(out, x + 50.0 * k, y - 6.0 * k, w_ - 64.0 * k, 12.0 * k, 12, full, if full < 0.25 { RED } else if full < 0.5 { BONE } else { LIT }, 1.0);
        }
        if since < 0.3 {
            comes(out, from, [x, y, w_, h], since, 9.0, k, LIT);
        }
    }

    fn ending(&mut self, out: &mut Out, p: &Play, size: (f32, f32), k: f32, dt: f32) {
        if p.phase != play::OVER {
            return;
        }
        let (word, big) = match p.result {
            _ if p.over != 0 => ("FULL TIME", true),
            seven::TOUCHDOWN if p.tries != 0 => ("TWO POINTS", true),
            seven::TOUCHDOWN | seven::RETURNED => ("TOUCHDOWN", true),
            _ if p.tries != 0 && !matches!(p.result, kicks::GOOD | kicks::MISSED) => ("NO GOOD", false),
            seven::SAFETY => ("SAFETY", true),
            _ if p.news == seven::FLAGGED && p.drill == MATCH => (if p.flag == margins::craft::FORWARD { "ILLEGAL FORWARD PASS" } else { "PASS INTERFERENCE" }, false),
            _ if p.news == seven::STOPPED && p.drill == MATCH => ("TURNOVER ON DOWNS", true),
            kicks::GOOD => (if p.tries != 0 { "EXTRA POINT" } else { "GOOD" }, p.tries == 0),
            kicks::MISSED => (match p.how { kicks::BLOCKED => "BLOCKED", kicks::POST => "OFF THE POST", kicks::SHORT => "SHORT", _ => "WIDE" }, p.tries == 0),
            kicks::KEPT => (if kicks::off(p) { "THEY GOT IT BACK" } else { "MUFFED" }, true),
            kicks::TOUCHBACK => ("TOUCHBACK", false),
            kicks::ASTRAY => ("KICKED OUT OF BOUNDS", false),
            kicks::RETURN => (match p.how { kicks::FAIR => "FAIR CATCH", kicks::DEAD_THERE => "DOWNED", _ if p.fielded != 0 => "RETURNED", _ => "DOWNED" }, false),
            _ if p.how == kicks::BLOCKED => ("BLOCKED", true),
            _ if p.news == seven::NEW_SET && p.drill == MATCH => ("FIRST DOWN", false),
            play::TACKLED => ("TACKLED", false),
            play::AWAY_CLEAN => ("NOT TOUCHED", false),
            play::OUT => ("OUT OF BOUNDS", false),
            play::INCOMPLETE => ("INCOMPLETE", false),
            play::FUMBLE => ("FUMBLE", true),
            play::INTERCEPTED => ("INTERCEPTED", true),
            _ => ("TIME", false),
        };
        let yards = (p.gain / 0.9144).round() as i32;
        // (Points: whose they are.)
        let them = club_of(p, 1 - p.club.min(1)).0;
        let far = if p.over != 0 {
            format!("{} {} - {} {}", club_of(p, 0).0, p.score[0], club_of(p, 1).0, p.score[1])
        } else if p.news == seven::FLAGGED && p.drill == MATCH && !matches!(p.result, seven::TOUCHDOWN | seven::RETURNED | seven::SAFETY) {
            // (Whose it was.)
            if p.flag != 2 { club_of(p, p.club).0.into() } else { them.into() }
        } else if matches!(p.result, kicks::GOOD | kicks::MISSED) && p.tries == 0 {
            format!("{} YD", kicks::yards(p))
        } else if let Some(y) = kicks::back(p).filter(|_| p.result == kicks::RETURN && p.how == 0) {
            format!("{}{y} YD", if y >= 0 { "+" } else { "" })
        } else if matches!(p.result, seven::TOUCHDOWN | kicks::KEPT) {
            club_of(p, p.club).0.into()
        } else if matches!(p.result, seven::RETURNED | seven::SAFETY) {
            them.into()
        } else if matches!(p.result, play::TACKLED | play::AWAY_CLEAN | play::OUT) { format!("{}{} YD", if yards >= 0 { "+" } else { "" }, yards) } else { String::new() };
        let (since, stays) = (p.clock, 3.4 - p.clock);
        let from = out.len();
        if big {
            // Right across the picture, in the colours of whoever it is good for.
            let us = p.club.min(1);
            let whose = match p.result {
                _ if p.over != 0 => (p.score[1] > p.score[0]) as u32,
                seven::RETURNED | seven::SAFETY | play::INTERCEPTED | kicks::MISSED => 1 - us,
                play::FUMBLE => p.then_club.min(1),
                _ if p.news == seven::STOPPED => 1 - us,
                _ if p.how == kicks::BLOCKED => p.then_club.min(1),
                _ => us,
            };
            let points = p.tries == 0 && matches!(p.result, seven::TOUCHDOWN | seven::RETURNED) && p.over == 0;
            // (After points it waits for them to know it themselves, and stays until it is shown once more.)
            let (since, stays) = if points { (since - 0.9, 9.0) } else { (since - 0.25, 3.8 - since) };
            if since > 0.0 && stays > 0.0 {
                if points {
                    self.touchdown(out, p, whose, word, since, stays, size, k, dt);
                } else {
                    self.strip(out, p, whose, word, &far, since, stays, size, k);
                }
            }
            return;
        }
        let (t, n) = (Face::Wide.at(26.0 * k), Face::Big.at(40.0 * k));
        let h = 74.0 * k;
        let one = wide(t, word) + 60.0 * k;
        let two = if far.is_empty() { 0.0 } else { wide(n, &far) + 48.0 * k };
        let (x, y) = ((size.0 - one - two) * 0.5, 116.0 * k);
        rect(out, x, y, one, h, see(BONE, 1.0));
        mid(out, t, word, x + 30.0 * k, y + h * 0.5, see(INK, 1.0));
        if two > 0.0 {
            let c = if yards < 0 && far.ends_with("YD") { RED } else { LIT };
            rect(out, x + one, y, two, h, see(c, 1.0));
            mid(out, n, &far, x + one + 24.0 * k, y + h * 0.5, see(INK, 1.0));
        }
        comes(out, from, [x, y, one + two, h], since, stays, k, LIT);
    }

    /// What kind of play it is that the person has just called, for a moment: a block that slams in under the scoreboard, with
    /// arrows that run through it, and what there is to do with it.
    fn tells(&mut self, out: &mut Out, p: &Play, size: (f32, f32), k: f32, dt: f32) {
        let now = if p.drill == MATCH && p.phase == play::SET && p.auto == 0 && p.side == 0 && p.talks == 0 && !kicks::off(p) { [p.count, p.kick, p.call] } else { [0; 3] };
        self.called.1 += dt;
        if now[0] == 0 || p.chooses == 0 {
            self.called = ([0; 3], 99.0);
            return;
        }
        if now != self.called.0 {
            self.called = (now, 0.0);
        }
        let (since, stays) = (self.called.1, TOLD - self.called.1);
        let (word, about) = match p.kick {
            kicks::PUNT => ("PUNT", "KICK IT AWAY"),
            kicks::GOAL => (if p.tries != 0 { "EXTRA POINT" } else { "FIELD GOAL" }, "KICK IT THROUGH THE POSTS"),
            _ if p.eleven == 0 => return,
            _ => match margins::books::play(p.call).kind {
                eleven::Kind::Run => ("RUN", "HAND IT OFF"),
                eleven::Kind::Read => ("OPTION", "HAND IT OFF, OR KEEP IT AND RUN"),
                eleven::Kind::Rpo => ("RPO", "HAND IT OFF, OR KEEP IT AND THROW"),
                eleven::Kind::Fake => ("PLAY ACTION", "FAKE THE RUN, THEN THROW"),
                eleven::Kind::Pass => return,
            },
        };
        if stays <= 0.0 {
            return;
        }
        let (big, small) = (Face::Big.at(74.0 * k), Face::Bold.at(15.0 * k));
        let (arrows, high, low) = (96.0 * k, 96.0 * k, 38.0 * k);
        let long = (wide(big, word) + 2.0 * arrows + 40.0 * k).max(wide(small, about) + 48.0 * k);
        let (x, y) = ((size.0 - long) * 0.5, size.1 * 0.15);
        let from = out.len();
        rect(out, x, y, long, high, see(LIT, 1.0));
        center(out, big, word, size.0 * 0.5, y + high * 0.5, see(INK, 1.0));
        // (They run outwards from the word, one after the other.)
        for side in [-1.0f32, 1.0] {
            for i in 0..3 {
                let u = (since * 2.2 - 0.33 * i as f32).rem_euclid(1.0);
                let at = size.0 * 0.5 + side * (long * 0.5 - arrows + (10.0 + 26.0 * i as f32) * k);
                let (mid, c) = (y + high * 0.5, see(INK, if u < 0.45 { 1.0 } else { 0.16 }));
                for up in [-1.0f32, 1.0] {
                    crate::chalk::line(out, [at, mid + up * 20.0 * k], [at + side * 16.0 * k, mid], 7.0 * k, c);
                }
            }
        }
        comes(out, from, [x, y, long, high], since, stays, k, LIT);
        let from = out.len();
        plate(out, x, y + high, long, low, k, 1.0);
        center(out, small, about, size.0 * 0.5, y + high + low * 0.5, see(BONE, 1.0));
        comes(out, from, [x, y + high, long, low], since - 0.12, stays - 0.05, k, LIT);
    }

    /// A strip in a club's colours: its sign, what happened, and something about it.
    #[allow(clippy::too_many_arguments)]
    fn strip(&self, out: &mut Out, p: &Play, club: u32, word: &str, about: &str, since: f32, stays: f32, size: (f32, f32), k: f32) {
        let (c, two) = (club_of(p, club).1, margins::brand::hues(p.clubs[club.min(1) as usize] as usize)[1]);
        let h = 132.0 * k;
        let y = size.1 * 0.14;
        let Some([l, r]) = sweeps(size.0, since, stays) else { return };
        let ink = see(on(c), 1.0);
        let from = out.len();
        band(out, y, size.0, h, c, two, k);
        logo(out, p.clubs[club.min(1) as usize] as u8, 150.0 * k, y + h * 0.5, crate::kit::CALL_SIGN * k, 1.0);
        let x = 280.0 * k + 60.0 * k * (1.0 - ease((since - 0.12) / 0.5));
        let long = mid(out, Face::Big.at(88.0 * k), word, x, y + h * 0.5, ink);
        if !about.is_empty() {
            let left = size.0 - x - long - 110.0 * k;
            right(out, fit(Face::Wide.at(26.0 * k), about, left.max(120.0 * k)), about, size.0 - 52.0 * k, y + h * 0.5, ink);
        }
        crate::kit::clip(out, from, [l, 0.0, r - l, size.1]);
    }

    /// The card for a touchdown: the club with its sign and all of its name, the word as large as it gets, and under it
    /// who it was, by their full name, how, and how it stands now. Their pilot is beside it, as glad as they get.
    #[allow(clippy::too_many_arguments)]
    fn touchdown(&mut self, out: &mut Out, p: &Play, club: u32, word: &str, since: f32, stays: f32, size: (f32, f32), k: f32, dt: f32) {
        let who = p.clubs[club.min(1) as usize] as usize;
        let (c, two) = (club_of(p, club).1, margins::brand::hues(who)[1]);
        let Some([l, r]) = sweeps(size.0, since, stays) else { return };
        // (The large part only for as long as it takes to read: what they do about it is to be seen.)
        let large = if since < CARD { sweeps(size.0, since, stays.min(CARD - since)) } else { None };
        let (y, h, foot, edge) = (size.1 * 0.125, 296.0 * k, 104.0 * k, 8.0 * k);
        let ink = see(on(c), 1.0);
        let from = out.len();
        band(out, y, size.0, h, c, two, k);
        // The sign: once large, half out of the picture, and once as it is.
        logo(out, who as u8, size.0 * 0.70, y + h * 0.5, crate::kit::TD_LARGE * k, 0.13);
        let at = 212.0 * k;
        logo(out, who as u8, at, y + h * 0.5, crate::kit::TD_SIGN * k, 1.0);
        let x = 2.0 * at + 30.0 * k + 80.0 * k * (1.0 - ease((since - 0.10) / 0.5));
        // Their pilot on the right.
        let s = &self.scored.1;
        let (wide_, high) = (250.0 * k, h - 32.0 * k);
        let end = size.0 - 52.0 * k - wide_;
        let mut room = size.0 - 52.0 * k - x;
        self.proud.feel(&self.crew, &s.robot, crate::pilot::GOOD, dt);
        if large.is_some() && settings::on(Is::Pilots) && !s.robot.is_empty() && let Some(i) = self.proud.alive(&self.crew, &s.robot, [wide_ - 8.0 * k, high - 8.0 * k]) {
            room = end - 40.0 * k - x;
            rect(out, end, y + 16.0 * k, wide_, high, see(INK, 1.0));
            self.insets.push(i);
            out.push(UiShape { picture: self.insets.len() as u32, ..UiShape::panel(end + 4.0 * k, y + 20.0 * k, wide_ - 8.0 * k, high - 8.0 * k, 0.0, see(BONE, 1.0)) });
        }
        let team = &margins::stage::CLUBS[who % margins::stage::CLUBS.len()];
        let team = format!("{} {}", team.town, team.name).to_uppercase();
        mid(out, fit(Face::Wide.at(34.0 * k), &team, room), &team, x + 6.0 * k, y + 44.0 * k, ink);
        let t = fit(Face::Big.at(228.0 * k), word, room);
        mid(out, t, word, x, y + 44.0 * k + (h - 44.0 * k) * 0.5 + 6.0 * k, ink);
        match large {
            Some([l, r]) => crate::kit::clip(out, from, [l, 0.0, r - l, size.1]),
            None => out.truncate(from),
        }
        let from = out.len();
        // ---- Who, how, and how it stands: that stays, and goes up to where the rest was.
        let fy = y + (h + edge) * (1.0 - ease((since - CARD + 0.15) / 0.5));
        rect(out, 0.0, fy, size.0, foot, see(INK, 0.97));
        rect(out, 0.0, fy, 14.0 * k, foot, see(c, 1.0));
        let score = 480.0 * k;
        let sx = size.0 - score - 52.0 * k;
        let come = 40.0 * k * (1.0 - ease((since - 0.28) / 0.5));
        let mut nx = 52.0 * k + come;
        if !s.number.is_empty() {
            nx += mid(out, Face::Big.at(76.0 * k), &s.number, nx, fy + foot * 0.5, see(mix(c, LIT, 0.35), 1.0)) + 26.0 * k;
        }
        let how = Face::Wide.at(24.0 * k);
        let hw = if s.how.is_empty() { 0.0 } else { wide(how, &s.how) + 40.0 * k };
        let (name, t) = called(Face::Big.at(76.0 * k), &s.name, sx - nx - hw - 40.0 * k);
        let long = mid(out, t, &name, nx, fy + foot * 0.5, see(LIT, 1.0));
        if hw > 0.0 {
            mid(out, how, &s.how, nx + long + 40.0 * k, fy + foot * 0.5, see(BONE, 1.0));
        }
        for i in 0..2 {
            let (name, c) = club_of(p, i);
            let x = sx + i as f32 * score * 0.5;
            let own = i == club;
            rect(out, x, fy, score * 0.5 - 4.0 * k, foot, see(if own { c } else { ROW }, 1.0));
            let ink = if own { on(c) } else { DIM };
            mid(out, Face::Wide.at(22.0 * k), name, x + 22.0 * k, fy + foot * 0.5, see(ink, 1.0));
            right(out, Face::Big.at(72.0 * k), &p.score[i as usize].to_string(), x + score * 0.5 - 26.0 * k, fy + foot * 0.5, see(ink, 1.0));
        }
        crate::kit::clip(out, from, [l, 0.0, r - l, size.1]);
    }

    /// Who has scored, for as long as it is talked about.
    fn scorer(&mut self, w: &World, p: &Play) {
        if self.scored.0 == p.count || p.phase != play::OVER || !matches!(p.result, seven::TOUCHDOWN | seven::RETURNED) {
            return;
        }
        let Some((e, a)) = w.query_ref::<(Entity, &Athlete)>().find(|x| x.1.carries != 0).map(|(e, a)| (e, *a)) else { return };
        let Some(robot) = w.get::<Name>(e).map(|n| n.0.clone()) else { return };
        let club = if a.team == 0 { p.club } else { 1 - p.club.min(1) };
        let number = robot.rsplit('_').next().unwrap_or("").to_string();
        let name = self.crew.full.get(margins::stage::who(&robot)).cloned().or_else(|| self.crew.called(&robot)).unwrap_or_else(|| format!("{} {number}", club_of(p, club).0));
        let yards = (p.gain / 0.9144).round() as i32;
        let how = if a.team != 0 || p.kick != 0 { "RETURN" } else if p.given != 0 || a.slot == 0 { "RUN" } else { "CATCH" };
        let how = if a.team == 0 && yards > 0 { format!("{yards} YARD {how}") } else { how.into() };
        self.proud = Mood::default();
        self.scored = (p.count, Scorer { robot, name: name.to_uppercase(), number, how });
    }

    /// What the buttons do just now, in one quiet line.
    fn help(&self, out: &mut Out, p: &Play, a: &Athlete, size: (f32, f32), k: f32) {
        let pocket = a.job == Job::Passer as u32 && play::passes(p);
        let seven = p.drill == MATCH;
        let list: &[(&str, &str, &str)] = if p.auto != 0 {
            &[]
        } else if kicks::ready(p) && p.side == 0 && a.slot == 0 && p.kick == kicks::PUNT && p.load == 0.0 && p.phase == play::LIVE {
            &[("A", "SPACE", "HOLD TO LOAD, LET GO TO PUNT"), ("RT", "SHIFT", "RUN WITH IT")]
        } else if kicks::ready(p) && p.side == 0 && a.slot == 0 {
            &[("A", "SPACE", "HOLD TO LOAD, LET GO TO KICK"), ("RS", "MOUSE", "AIM"), ("LB RB", "Q E", "ANOTHER CALL")]
        } else if p.kick != 0 && p.struck != 0 && a.team == 1 && p.phase == play::LIVE && p.hands_on == 0 && p.kick != kicks::GOAL {
            &[("LS", "WASD", "RUN UNDER IT"), ("RB", "F", "FAIR CATCH")]
        } else if p.kick == kicks::GOAL && p.struck != 0 && p.phase == play::LIVE {
            &[]
        } else if p.phase == play::OVER {
            if seven && p.runs != 0 && p.outs[p.mine.min(1) as usize] > 0 { &[("LS", "WASD", "WALK"), ("PAD UP", "ENTER", "SIMULATE A PLAY"), ("PAD LEFT", "O", "TIME OUT")] } else { &[("LS", "WASD", "WALK"), ("PAD UP", "ENTER", "SIMULATE A PLAY")] }
        } else if p.talks != 0 {
            &[("A", "SPACE", "CHOOSE A PLAY"), ("PAD UP", "ENTER", "SIMULATE IT")]
        } else if (pocket || p.eleven != 0 && a.team == 0 && p.kick == 0) && p.phase == play::SET && seven {
            &[("A", "SPACE", "SNAP"), ("LB RB", "Q E", "CHANGE THE PLAY"), ("RT", "HOLD SHIFT", "PLAY ART"), ("PAD UP", "ENTER", "SIMULATE IT")]
        } else if !pocket && a.carries != 0 && a.team == 0 && margins::design::tosses(p) {
            &[("LB", "X", "TOSS IT ON"), ("RT", "SHIFT", "KEEP IT AND RUN"), ("LT RS", "Q E", "JUKE")]
        } else if pocket && a.carries != 0 && (eleven::meets(p) || margins::design::offers(p)) {
            if eleven::only_runs(p) { &[("LB", "SPACE", "KEEP IT")] } else { &[("LB", "SPACE", "KEEP IT"), ("A X Y B RB", "1 2 3 4 5", "THROW IT")] }
        } else if pocket && a.carries != 0 && p.eleven != 0 {
            &[("A X Y B RB", "1 2 3 4 5", "TAP BULLET, HOLD LOB"), ("RT", "SHIFT", "RUN")]
        } else if pocket && a.carries != 0 && seven {
            &[("A X Y B", "1 2 3 4", "TAP BULLET, HOLD LOB"), ("RT", "SHIFT", "RUN")]
        } else if a.team == 1 && seven && a.carries == 0 {
            &[("LB", "TAB", "SWITCH"), ("RT", "SHIFT", "SPRINT"), ("LT RS", "CLICK", "HIT, RIGHT LOW"), ("B", "CLICK", "HANDS UP"), ("RB", "F", "WRAP, SWAT"), ("B", "X", "PUNCH"), ("X", "T", "DIVE"), ("Y", "SPACE", "JUMP")]
        } else if pocket && p.phase == play::SET {
            &[("A", "SPACE", "SNAP")]
        } else if pocket && a.carries != 0 {
            &[("A X", "1 2", "TAP BULLET, HOLD LOB"), ("RT", "SHIFT", "RUN")]
        } else if a.carries != 0 {
            &[("RT", "SHIFT", "SPRINT"), ("LT RS", "Q E", "JUKE"), ("LT RS UP", "CLICK", "TRUCK"), ("X", "RIGHT CLICK", "STIFF ARM"), ("Y", "SPACE", "HURDLE"), ("RB", "F", "TUCK"), ("LB", "X", "TOSS IT"), ("A", "T", "DIVE")]
        } else if a.team == 1 && p.drill == OPEN_FIELD || a.team == 1 && p.phase == play::LIVE {
            &[("RT", "SHIFT", "SPRINT"), ("LT RS", "CLICK", "HIT, RIGHT LOW"), ("RB", "F", "WRAP UP"), ("X", "T", "DIVE"), ("Y", "SPACE", "JUMP FOR IT")]
        } else {
            &[("LS", "WASD", "RUN UNDER IT"), ("B", "CLICK", "HANDS UP"), ("Y", "SPACE", "JUMP FOR IT")]
        };
        if list.is_empty() {
            return;
        }
        let list: Vec<(&str, &str)> = list.iter().map(|l| (if self.keys { l.1 } else { l.0 }, l.2)).collect();
        // (From what is worn on, as far as the cards leave room.)
        let long = |high: f32| list.iter().map(|l| crate::kit::does_wide(l.0, l.1, high) + 0.9 * high).sum::<f32>() + 0.3 * high;
        let room = size.0 - 2.0 * EDGE * k - self.reach - self.left;
        let high = 30.0 * k * (room / long(30.0 * k)).clamp(0.6, 1.0);
        keys(out, &list, EDGE * k + self.left + long(high) * 0.5, size.1 - self.low - 52.0 * k, high, k, 1.0);
    }
}

/// How long the large card of a touchdown stands (s).
const CARD: f32 = 2.9;

/// A band of colour down the left edge with a word that reads upwards, as on the hub.
pub fn banner(out: &mut Out, band: f32, word: &str, small: &str, size: (f32, f32), k: f32, since: f32) {
    let from = out.len();
    rect(out, 0.0, 0.0, band, size.1, see(LIT, 1.0));
    plus(out, band * 0.5, 44.0 * k, 11.0 * k, 2.4 * k, see(INK, 1.0));
    let n = out.len();
    let t = fit(Face::Big.at(band * 0.68), word, size.1 * 0.66);
    write(out, t, word, 0.0, 0.0, see(INK, 1.0));
    let long = wide(t, word);
    up(out, n, (band - t.high) * 0.5, 84.0 * k + long);
    let n = out.len();
    let s = Face::Bold.at(11.0 * k);
    write(out, s, small, 0.0, 0.0, see(INK, 1.0));
    up(out, n, (band - t.high) * 0.5, 84.0 * k + long + 26.0 * k + wide(s, small));
    barcode(out, (band - t.high) * 0.5, size.1 - 66.0 * k, t.high, 30.0 * k, word.len() as u32 * 5 + 2, see(INK, 1.0));
    comes(out, from, [0.0, 0.0, band, size.1], since, 9.0, k * 2.0, LIT);
}

/// A small line over a list: what it is, and how many.
pub fn heading(out: &mut Out, what: &str, n: usize, x: f32, y: f32, w: f32, k: f32) {
    let t = Face::Mono.at(12.0 * k);
    mid(out, t, what, x, y, see(BONE, 0.85));
    right(out, t, &format!("[{n:02}]"), x + w, y, see(BONE, 0.85));
    rect(out, x, y + 18.0 * k, w, fine(k), see(BONE, 0.30));
}

/// What a card is drawn from.
struct Scene<'a> {
    low: f32,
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

/// What colour each line has: of whoever's club `whose` says, the first of its `colors` that no line before it has, and
/// none that looks like one of those.
fn lines(whose: [Option<u32>; 3], colors: [[C; 3]; 2]) -> [C; 3] {
    let mut out = [LIT; 3];
    for i in 0..3 {
        let Some(c) = whose[i] else { continue };
        let own = colors[c.min(1) as usize].map(seen);
        let far = |x: C| (0..i).filter(|j| whose[*j] == whose[i]).map(|j| x.iter().zip(out[j]).map(|(a, b)| a.abs_diff(b) as u32).sum()).min().unwrap_or(999u32);
        out[i] = own.into_iter().find(|x| far(*x) > 90).unwrap_or_else(|| own.into_iter().max_by_key(|x| far(*x)).unwrap_or(LIT));
    }
    out
}

/// A dark colour as light as it has to be to stand out from the grass, thin as a line is.
fn seen(c: C) -> C {
    let light = 0.30 * c[0] as f32 + 0.59 * c[1] as f32 + 0.11 * c[2] as f32;
    // (As much more of itself as there is room for, and white for the rest.)
    let most = c.iter().copied().max().unwrap_or(0).max(1) as f32;
    let more = (72.0 / light.max(1.0)).clamp(1.0, 255.0 / most);
    let c = c.map(|x| (x as f32 * more) as u8);
    mix(c, LIT, ((72.0 - light * more) / 255.0).clamp(0.0, 0.5))
}

/// One player's card: their pilot, and above that the trait that is asked for. `x`: where it stands; `wanted`: whether
/// it stays or fades out.
fn card(t: &mut Tag, out: &mut Out, insets: &mut Vec<Inset>, s: &Scene, a: &Athlete, x: f32, wanted: bool, hue: C) {
    let Scene { w, p, eye, size, k, dt, crew, .. } = *s;
    let now = a.shows as usize % traits::COUNT;
    // (After the play it is what they are like that shows.)
    let after = p.phase == play::OVER && p.clock > 0.8;
    let now = if after { TEMPER } else { now };
    let (Some((chest, _)), Some((head, _))) = (limb(w, t.whose, body::CHEST), limb(w, t.whose, body::HEAD)) else { return };
    // How far off the nearest of the others is.
    let far = w.query_ref::<(Entity, &Athlete)>().filter(|(_, x)| x.team != a.team).filter_map(|(e, _)| limb(w, [e.index, e.generation], body::CHEST)).map(|c| c.0.distance(chest)).fold(99.0, f32::min);
    let name = w.get::<Name>(Entity { index: t.whose[0], generation: t.whose[1] }).map_or(String::new(), |n| n.0.clone());
    t.mood.step(crew, &name, a, p, far, dt);
    let stays = wanted;
    t.born += dt;
    t.came += dt;
    let was = t.show;
    let asked = stays && (after || a.effort[now] > if t.show > 0.5 { 0.18 } else { 0.30 } && !matches!(p.phase, play::SET | play::OVER));
    t.show += ((asked as u32 as f32) - t.show) * (1.0 - (-dt * if asked || !stays { 18.0 } else { 3.0 }).exp());
    if was < 0.05 && t.show >= 0.05 {
        t.came = 0.0;
    }
    let open = stays;
    t.open += ((open as u32 as f32) - t.open) * (1.0 - (-dt * if open { 16.0 } else { 20.0 }).exp());
    if now != t.trait_ {
        (t.trait_, t.turned) = (now, 1.0);
    }
    t.turned *= (-5.0 * dt).exp();
    let from = eye.on_screen(chest + Vec3::Y * 0.12, size).filter(|_| eye.on_screen(head, size).is_some());
    let ([pw, ph], [_, wh]) = (PANE.map(|x| x * k), port().map(|x| x * k));
    let goal = [x, size.1 - s.low - EDGE * k - wh];
    if !t.seen || t.open < 0.02 {
        (t.port, t.port_goes, t.seen, t.born) = (goal, [0.0; 2], true, 0.0);
    }
    // (They close up when one of them goes.)
    swing(&mut t.port, &mut t.port_goes, goal, 160.0, 24.0, dt);
    // How far up its gap it is, and how wide that gap is: the wider, the further it tips.
    let (up, wide_, goes) = if after { (1.0 - a.heat, 0.4 + a.heat, 0.0) } else { (1.0 - a.at[now].clamp(0.0, 1.0), (a.gap[now] * traits::widen(a.form) / 36.0).clamp(0.15, 1.2), a.goes[now]) };
    let lean = ((0.5 - up) * 0.55 - goes * 0.05) * (0.35 + wide_) - t.port_goes[0] * 0.00035;
    for _ in 0..4 {
        let h = dt.min(0.05) / 4.0;
        t.beam_goes += ((lean - t.beam) * 160.0 - t.beam_goes * 9.0) * h;
        t.beam += t.beam_goes * h;
    }
    let team = club_of(p, if a.team == 0 { p.club } else { 1 - p.club.min(1) });
    let s = (t.show * 2.2).min(1.0) * t.open;
    let tall = if s < 0.02 { 0.0 } else { ph + APART * k };
    if t.open > 0.02 {
        window(t, out, insets, crew, &name, team, hue, from, tall, k);
    }
    if s < 0.02 {
        return;
    }
    let (x, y) = (t.port[0].round(), (t.port[1] - tall).round());
    let first = out.len();
    plate(out, x, y, pw, ph, k, 1.0);
    let c = if after { mix(LIT, RED, a.heat) } else { level(up) };
    let name = if after { "TEMPER" } else { traits::NAMES[now] };
    let (word, big) = if after { (temper::NAMES[a.temper as usize % 4].to_string(), Face::Wide.at(17.0 * k)) } else { (format!("{:.0}", a.live[now]), Face::Big.at(36.0 * k)) };
    let edge = 14.0 * k;
    let room = pw - 2.0 * edge;
    // (A long name is written smaller.)
    mid(out, fit(Face::Bold.at(12.0 * k), name, room), &decode(name, (1.0 - t.turned) * 0.5), x + edge, y + 22.0 * k, see(BONE, 1.0));
    // The wider the gap, the further down it is and the more it sways, the less its number holds together.
    let shaky = if after { 0.4 } else { 0.0 } + if after { 0.9 } else { 5.0 } * wide_ * wide_.sqrt() * (0.25 + 0.75 * (1.0 - up)) + t.beam.abs() * if after { 3.0 } else { 14.0 };
    t.drift += dt * (0.7 + 0.8 * wide_);
    let n = out.len();
    let ty = if after { y + 50.0 * k } else { y + 51.0 * k };
    right(out, big, &word, x + pw - edge, ty, see(c, 1.0));
    slips(out, n, [x, ty - big.high * 0.5, pw, big.high], (shaky - 1.6).clamp(0.0, 6.0) * 0.9 * k, (t.drift * 11.0) as u32);
    // The range: a mark for every so many points up to the ceiling, full ones as far as it is now.
    let n = 24;
    let (rx, rw, ry) = (x + edge, pw - 2.0 * edge, y + ph - 14.0 * k);
    for i in 0..n {
        let u = i as f32 / (n - 1) as f32;
        let on = up >= u;
        let h = if i == n - 1 { 20.0 } else if on { 14.0 } else { 6.0 } * k;
        rect(out, rx + u * (rw - 3.0 * k), ry - h, 3.0 * k, h, if i == n - 1 { see(BONE, 1.0) } else if on { see(c, 1.0) } else { see(BONE, 0.35) });
    }
    if t.turned > 0.55 {
        rect(out, x, y, pw, ph, see(LIT, 0.75 * t.turned));
    }
    comes(out, first, [x, y, pw, ph], t.came, if asked && t.open > 0.9 { 9.0 } else { ((t.show - 0.30) * 0.8).min(if t.open > 0.9 { 9.0 } else { t.open * crate::kit::GOES }) }, k, LIT);
}

/// The last name of whoever sits in that robot.
fn last(crew: &Crew, robot: &str) -> Option<String> {
    crew.called(robot).map(|n| n.split_once(". ").map_or(n.clone(), |x| x.1.into()))
}

/// The pilot's window, and the line from their robot to it (to the tag, if there is one: `tall`, how much that adds).
#[allow(clippy::too_many_arguments)]
fn window(t: &Tag, out: &mut Out, insets: &mut Vec<Inset>, crew: &Crew, name: &str, team: (&str, C), hue: C, from: Option<[f32; 2]>, tall: f32, k: f32) {
    let [ww, wh] = port().map(|x| x * k);
    let (x, y) = (t.port[0].round(), t.port[1].round());
    if let Some(from) = from {
        let top = y - tall;
        let end = [(x + ww * 0.5).round(), top];
        // (Down into the card from above; to somebody behind the cards it only goes up.)
        let hook = [end[0], top - 26.0 * k];
        let line = |a, b, w: f32, c, out: &mut Out| out.push(UiShape { round: 0.0, ..UiShape::line(a, b, w, c) });
        line(from, hook, 5.0 * k, see(INK, 0.35 * t.open), out);
        line(hook, end, 5.0 * k, see(INK, 0.35 * t.open), out);
        line(from, hook, 2.6 * k, see(hue, t.open), out);
        line(hook, end, 2.6 * k, see(hue, t.open), out);
        let d = 10.0 * k;
        rect(out, from[0] - d * 0.5, from[1] - d * 0.5, d, d, see(INK, t.open));
        frame(out, from[0] - d * 0.5, from[1] - d * 0.5, d, d, 2.6 * k, see(hue, t.open));
    }
    // (It comes as a block, and out of dashes; it goes the same way.)
    let first = out.len();
    let stays = if t.open > 0.98 || t.born < 0.4 { 9.0 } else { t.open * crate::kit::GOES };
    let b = [x, y, ww, wh];
    if t.born < 0.10 || stays < 0.05 {
        rect(out, x, y, ww, wh, see(LIT, 1.0));
        comes(out, first, b, t.born, stays, k, LIT);
        return;
    }
    rect(out, x, y, ww, wh, see(INK, 1.0));
    let (m, strip) = (4.0 * k, STRIP * k);
    if settings::on(Is::Pilots) && let Some(i) = t.mood.alive(crew, name, [ww - 2.0 * m, wh - strip - m]) {
        insets.push(i);
        out.push(UiShape { picture: insets.len() as u32, ..UiShape::panel(x + m, y + m, ww - 2.0 * m, wh - strip - m, 0.0, see(BONE, 1.0)) });
    }
    // Whose it is, on the club's colour.
    rect(out, x, y + wh - strip, ww, strip, see(team.1, 1.0));
    let ink = on(team.1);
    let ty = y + wh - strip * 0.5;
    let own = last(crew, name).unwrap_or(team.0.into());
    let own = own.as_str();
    mid(out, fit(Face::Bold.at(12.0 * k), own, ww - 48.0 * k), own, x + 10.0 * k, ty, see(ink, 1.0));
    right(out, Face::Big.at(18.0 * k), name.rsplit('_').next().unwrap_or(""), x + ww - 10.0 * k, ty, see(ink, 1.0));
    frame(out, x, y, ww, wh, fine(k), see(LINE, 1.0));
    corners(out, x, y, ww, wh, 14.0 * k, 3.0 * k, see(hue, 1.0));
    rect(out, x, y, ww, 3.0 * k, see(hue, 1.0));
    let u = if stays < 1.0 { (stays - 0.05) / (crate::kit::GOES - 0.05) } else { (t.born - 0.10) / (crate::kit::COMES - 0.10) };
    let veil = out.len();
    dashes(out, veil, b, u, 9.0 * k, LIT);
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Two lines of one club never look the same, a dark one can be told from the grass, and another club has its own.
    #[test]
    fn lines_are_in_the_clubs_colors() {
        let (blue, gold) = ([[20, 60, 200], [240, 190, 60], [250, 250, 250]], [[220, 170, 30], [12, 12, 20], [120, 20, 30]]);
        let l = lines([Some(0), Some(0), Some(1)], [blue, gold]);
        assert_eq!((l[1], l[2]), ([240, 190, 60], gold[0]));
        assert!(l[0][2] > 200 && l[0][2] > 2 * l[0][1].max(l[0][0]) - 40, "{:?}", l[0]);
        assert_eq!(lines([Some(1), None, Some(0)], [blue, gold])[0], gold[0]);
        // (All three of one club, two of whose colours are the same.)
        let l = lines([Some(0); 3], [[[200, 30, 30], [200, 30, 30], [245, 245, 245]], gold]);
        assert_eq!(l[..2], [[200, 30, 30], [245, 245, 245]]);
        for c in [[0, 0, 0], [8, 12, 40], [40, 0, 0]] {
            let c = seen(c);
            assert!(c.iter().map(|x| *x as u32).sum::<u32>() > 180, "{c:?}");
        }
    }

    /// All of a name while there is room for it; of a long one as much as can be read, and never more than there is room for.
    #[test]
    fn long_names_fit() {
        let t = Face::Big.at(76.0);
        assert_eq!(called(t, "MARY ANN", 900.0).0, "MARY ANN");
        for name in ["BO LEE", "BENJAMIN MARLOWE", "ANNA-MARIE HART JR.", "CHRISTOPHER-ALEXANDER MONTGOMERY-WELLINGTON III", "WOLFESCHLEGELSTEINHAUSENBERGERDORFF X", "CHER"] {
            for room in [1100.0, 700.0, 420.0, 260.0] {
                let (n, f) = called(t, name, room);
                assert!(wide(f, &n) <= room + 1.0, "{n} in {room}: {}", wide(f, &n));
                assert!(n.len() <= name.len());
            }
        }
        assert_eq!(called(t, "ANNA-MARIE HART JR.", 1100.0).0, "ANNA-MARIE HART JR.");
        assert_eq!(called(t, "CHRISTOPHER-ALEXANDER MONTGOMERY-WELLINGTON III", 420.0).0, "C. WELLINGTON III");
    }
}
