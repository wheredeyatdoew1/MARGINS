//! A club's uniform, in a studio: nothing round them but the dark, the best player's pilot on the left, their unit on the
//! right, the club's sign between them. Whoever is pressed is gone up to; on the unit every part can be pressed, and has
//! paint, a pattern and letters of its own ([`margins::coats`]).

use super::pages::{P, name, worth};
use super::{Do, Office, Page};
use crate::kit::{BONE, C, DIM, Face, INK, LIT, LINE, PANEL, ROW, on, see};
use crate::shelf::{Want, YAW};
use crate::stand::{self, Bot, Man, Slot, key};
use glam::{Mat4, Quat, Vec3};
use margins::coats::{self, Coat, PARTS, TEXTS};
use margins::crew::Suit;
use margins::decor::{self, PAIR, VOID};
use margins::forge::{FIGURES, PATTERNS, POISE, Paint, SHOWN};
use margins::league::League;
use margins::league::closet::WEARS;
use margins::league::people::Person;
use russet_render::inset::{Inset, Piece, Real};
use russet_render::{Renderer, UiShape, View};

/// The colours of a unit, of one of its parts, and of a suit.
const SLOT: [&str; 5] = ["BASE", "SECOND", "THIRD", "NUMBER", "OUTLINE"];
const OWN: [&str; 4] = ["BASE", "SECOND", "THIRD", "LETTERS"];
const SUIT: [&str; 3] = ["BASE", "SECOND", "THIRD"];
/// How fine the paint is there (m): somebody goes right up to it. And which of a pilot's stances goes with [`POISE`].
const DOT: f32 = 0.0012;
const STANCE: usize = 4;
/// Marks the shape of the picture with the two of them, until it has a number.
pub const PAIR_: u32 = 999;
/// The panel's width, and which choice on it is which.
const PANEL_: f32 = 560.0;
const PATTERN: u8 = 32;
const FIGURE: u8 = 33;
const PLAIN: u8 = 34;
const TEXT: u8 = 35;
const SIGN: u8 = 36;
const MOVE: u8 = 37;
/// Where a crest can go on a uniform at a press: what it is called, which part that is, and on which of its two sides.
const PLACES: [(&str, usize, [bool; 2]); 9] = [
    ("HEAD", coats::HEAD, [true; 2]), ("CHEST", coats::TORSO, [true, false]), ("BACK", coats::TORSO, [false, true]), ("WAIST", coats::WAIST, [true, false]), ("SHOULDERS", 3, [true; 2]), ("UPPER ARMS", 4, [true; 2]),
    ("FOREARMS", 5, [true; 2]), ("THIGHS", 7, [true; 2]), ("SHINS", coats::SHINS, [true; 2]),
];
/// On which sides of one part, by the number it has in the list there.
const SIDES: [[bool; 2]; 4] = [[false; 2], [true; 2], [true, false], [false, true]];
fn sides_of(part: usize) -> [&'static str; 4] {
    if matches!(part, coats::TORSO | coats::WAIST) { ["NO CREST", "FRONT AND BACK", "FRONT", "BACK"] } else { ["NO CREST", "BOTH SIDES", "LEFT", "RIGHT"] }
}
/// Which bones a part's picture shows.
const SHOWS: [&[usize]; PARTS.len()] = [&[2], &[1], &[0], &[3], &[3], &[4], &[5], &[9], &[10], &[10], &[11]];

/// Those whose letters are on the outer side: one looks at these from there.
const ASIDE: [bool; PARTS.len()] = [true, false, false, true, true, true, true, false, false, true, true];

/// What the page is about: both, or one of them, or one part of the unit.
#[derive(Clone, Copy, PartialEq, Debug, Default)]
pub enum About {
    #[default]
    Both,
    Pilot,
    Unit,
    Part(u8),
}

/// Who looks from where.
#[derive(Clone, Copy)]
struct Cam {
    eye: Vec3,
    to: Vec3,
    /// How high the picture is where they look (m).
    high: f32,
}
const FOV: f32 = 24.0;

#[derive(Default)]
pub struct Wardrobe {
    back: Slot<()>,
    bot: Slot<Bot>,
    man: Slot<Man>,
    club: Option<u8>,
    /// The club's first colour: it comes in from both sides.
    color: C,
    pub about: About,
    /// Which colour is chosen.
    pub slot: u8,
    /// Which of its uniforms ([`WEARS`]).
    pub set: u8,
    /// How large the picture is (pixels; none: there is none on this page).
    pub box_: Option<[f32; 4]>,
    pub loads: Option<f32>,
    pub done: f32,
    /// How far each is turned round, and where that is going.
    turn: [f32; 2],
    goal: [f32; 2],
    pub drags: Option<f32>,
    clock: f32,
    cam: Option<Cam>,
    /// How far the unit has gone from its pose to standing there to be looked at, and how far it is about one of them only.
    lean: f32,
    near: f32,
    places: Option<[(Vec3, Quat); 15]>,
    /// The part under the mouse and the bone that is on, and the bone somebody has gone up to.
    over: Option<(u8, usize)>,
    bone: Option<usize>,
    /// Since the panel changed (s).
    since: f32,
}

fn smooth(u: f32) -> f32 {
    let u = u.clamp(0.0, 1.0);
    u * u * (3.0 - 2.0 * u)
}

impl Wardrobe {
    pub fn leaves(&mut self) {
        (self.club, self.loads, self.drags, self.about, self.cam, self.over) = (None, None, None, About::Both, None, None);
    }

    /// Whose uniform it is seen on: whoever is their best. A club that has nobody yet (before the first draft of a league)
    /// has it shown by one of those who are still free.
    pub fn hero(l: &League, club: u8) -> Option<&Person> {
        let any = || l.people.iter().filter(|q| q.club.is_none()).chain(l.people.iter()).take(l.people.len()).max_by_key(|q| ((q.uid ^ club as u32).wrapping_mul(0x9e37_79b1) >> 7, q.uid));
        l.men(club).max_by_key(|q| (worth(l, q), q.uid)).or_else(any)
    }

    /// This club's uniform is to be seen.
    pub fn shows(&mut self, l: &League, club: u8) {
        if self.club != Some(club) {
            (self.club, self.loads, self.done) = (Some(club), Some(0.0), 0.0);
            (self.turn, self.goal, self.set) = ([0.0; 2], [0.0; 2], 0);
        }
        let Some(q) = Self::hero(l, club) else { return };
        let kit = l.wears(club, self.set);
        let (paint, suit) = (kit.paint.on(q.skeleton()), kit.suit());
        let main = l.wears(club, 0).paint;
        self.color = main.base;
        // (As many dots as it has on the screen: it stays sharp, and it goes with the window.)
        if let Some(b) = self.box_ {
            let k = (1440.0 / b[3].max(1.0)).min(1.0);
            let size = [b[2] * k, b[3] * k].map(|v| v.max(16.0) as u32);
            self.back.ask(key((club, &l.club(club).brand.sign, main, size)), move || decor::studio(club as usize, main.base, size));
        }
        let (spec, tag, look, temper) = (q.spec, q.tag(), q.look, q.temper);
        self.bot.ask(key((spec, &tag, paint)), move || stand::bot(spec, &paint, tag, DOT));
        self.man.ask(key((look, suit, temper, club, margins::brand::turn())), move || stand::posed(&look, &Suit(suit.0), temper, club as usize, &[0], STANCE));
    }

    pub fn take(&mut self, r: &mut Renderer, all: bool) {
        self.back.take(r, all);
        self.bot.take(r, all);
        self.man.take(r, all);
    }

    pub fn step(&mut self, dt: f32) {
        self.clock += dt;
        self.since += dt;
        for (t, g) in self.turn.iter_mut().zip(self.goal) {
            *t += (g - *t) * (1.0 - (-9.0 * dt).exp());
        }
        let near = matches!(self.about, About::Unit | About::Part(_)) as u32 as f32;
        self.lean += (near - self.lean) * (1.0 - (-6.0 * dt).exp());
        self.near += ((self.about != About::Both) as u32 as f32 - self.near) * (1.0 - (-6.0 * dt).exp());
        let turn = Quat::from_rotation_y(self.turn[1] - 0.12 * (1.0 - self.lean));
        self.places = self.bot.get().map(|(_, b)| {
            let (a, z) = (b.stands(&POISE, self.clock, PAIR[1], turn), b.stands(&SHOWN, self.clock, PAIR[1], turn));
            let u = smooth(self.lean);
            std::array::from_fn(|i| (a[i].0.lerp(z[i].0, u), a[i].1.slerp(z[i].1, u)))
        });
        let to = self.aims();
        let u = 1.0 - (-7.0 * dt).exp();
        self.cam = Some(match self.cam {
            Some(c) => Cam { eye: c.eye.lerp(to.eye, u), to: c.to.lerp(to.to, u), high: c.high + (to.high - c.high) * u },
            None => to,
        });
        let n = [self.back.settled(), self.bot.settled(), self.man.settled()].iter().filter(|x| **x).count();
        if let Some(t) = &mut self.loads {
            let to = 0.06 + 0.94 * n as f32 / 3.0;
            self.done += (to - self.done) * (1.0 - (-16.0 * dt).exp());
            *t = if n == 3 { *t + dt } else { (*t + dt).min(super::bay::LEAST) };
            if n == 3 && *t > super::bay::LEAST + super::bay::GOES {
                self.loads = None;
            }
        }
    }

    fn wide(&self) -> f32 {
        self.box_.map_or(16.0 / 9.0, |b| b[2] / b[3].max(1.0))
    }

    /// A part's box: the bone it is on, its middle and half of what it measures, as it stands there now.
    fn part(&self, k: usize) -> Option<(usize, Vec3, f32)> {
        let (places, (_, b)) = (self.places?, self.bot.get()?);
        // (Of two, the one that was pressed, or the one nearer to whoever looks and to the panel.)
        let all = b.boxes.iter().filter(|x| x.0 == k).map(|(_, i, lo, hi)| {
            let (p, q) = places[*i];
            (*i, p + q * ((*lo + *hi) * 0.5 - b.unit.at[*i]), (*hi - *lo).length() * 0.5)
        });
        all.max_by(|a, b| { let v = |x: &(usize, Vec3, f32)| if self.bone == Some(x.0) { 99.0 } else { 0.6 * x.1.x - x.1.z }; v(a).total_cmp(&v(b)) })
    }

    /// Where somebody looks from who looks at this.
    fn aims(&self) -> Cam {
        let wide = self.wide();
        // (Whatever it is about stands so far left of the middle that the panel has room beside it.)
        let side = |at: Vec3, high: f32, turn: f32| {
            let far = high * 0.5 / (FOV * 0.5).to_radians().tan();
            let to = at - Vec3::Z * (0.30 * high * wide * 0.5);
            Cam { eye: to + Quat::from_rotation_y(turn) * Vec3::new(far, 0.06 * high, 0.0), to, high }
        };
        match self.about {
            About::Both => {
                let high = 3.55f32.max(5.6 / wide);
                let far = high * 0.5 / (FOV * 0.5).to_radians().tan();
                let t = self.clock;
                Cam { eye: Vec3::new(far, 1.10 + 0.03 * (t * 0.31).cos(), 0.10 * (t * 0.23).sin()), to: Vec3::new(0.0, 0.86, 0.0), high }
            }
            About::Pilot => side(PAIR[0] + Vec3::Y * 0.80, 1.86, 0.05),
            About::Unit => side(PAIR[1] + Vec3::Y * 0.98, 2.24, -0.05),
            About::Part(k) => match self.part(k as usize) {
                Some((_, mid, half)) => side(mid, (half * 3.1).clamp(0.55, 1.5), -0.05),
                None => side(PAIR[1] + Vec3::Y * 0.98, 2.24, -0.05),
            },
        }
    }

    fn view(&self) -> View {
        let c = self.cam.unwrap_or_else(|| self.aims());
        View { eye: c.eye, target: c.to, fov_y_deg: FOV, near: 0.2, far: 40.0 }
    }
    fn matrix(&self) -> Mat4 {
        let v = self.view();
        Mat4::perspective_rh(v.fov_y_deg.to_radians(), self.wide(), v.near, v.far) * Mat4::look_at_rh(v.eye, v.target, Vec3::Y)
    }
    /// Where something is on the screen (pixels).
    fn on_screen(&self, p: Vec3) -> Option<[f32; 2]> {
        let (b, c) = (self.box_?, self.matrix() * p.extend(1.0));
        (c.w > 0.05).then(|| [b[0] + (0.5 + 0.5 * c.x / c.w) * b[2], b[1] + (0.5 - 0.5 * c.y / c.w) * b[3]])
    }
    /// The box round these points there.
    fn round(&self, all: impl Iterator<Item = Vec3>) -> Option<[f32; 4]> {
        let (mut a, mut b) = ([f32::MAX; 2], [f32::MIN; 2]);
        for p in all {
            let s = self.on_screen(p)?;
            (a, b) = ([a[0].min(s[0]), a[1].min(s[1])], [b[0].max(s[0]), b[1].max(s[1])]);
        }
        (a[0] < b[0]).then_some([a[0], a[1], b[0] - a[0], b[1] - a[1]])
    }
    fn corners(places: &[(Vec3, Quat); 15], b: &Bot, i: usize, lo: Vec3, hi: Vec3) -> impl Iterator<Item = Vec3> {
        let ((p, q), at) = (places[i], b.unit.at[i]);
        (0..8).map(move |k| p + q * (Vec3::new(if k & 1 == 0 { lo.x } else { hi.x }, if k & 2 == 0 { lo.y } else { hi.y }, if k & 4 == 0 { lo.z } else { hi.z }) - at))
    }
    /// Where one of its parts is on the screen: on this bone, or on the one that is nearer.
    fn part_box(&self, k: usize, bone: Option<usize>) -> Option<[f32; 4]> {
        let (places, (_, b)) = (self.places?, self.bot.get()?);
        let bone = bone.or_else(|| self.part(k).map(|x| x.0))?;
        let (_, i, lo, hi) = b.boxes.iter().find(|x| (x.0, x.1) == (k, bone))?;
        self.round(Self::corners(&places, b, *i, *lo, *hi))
    }
    fn unit_box(&self) -> Option<[f32; 4]> {
        let (places, (_, b)) = (self.places?, self.bot.get()?);
        self.round(b.boxes.iter().flat_map(|(_, i, lo, hi)| Self::corners(&places, b, *i, *lo, *hi)))
    }
    fn pilot_box(&self) -> Option<[f32; 4]> {
        self.round((0..8).map(|k| PAIR[0] + Vec3::new(if k & 1 == 0 { -0.15 } else { 0.2 }, if k & 2 == 0 { 0.0 } else { 1.60 }, if k & 4 == 0 { -0.36 } else { 0.36 })))
    }

    /// Which part is under the mouse, and on which bone: the first one on the way from there into the picture.
    fn picks(&self, m: [f32; 2]) -> Option<(u8, usize)> {
        let (r, places, (_, b)) = (self.box_?, self.places?, self.bot.get()?);
        let back = self.matrix().inverse();
        let to = |z: f32| back.project_point3(Vec3::new((m[0] - r[0]) / r[2] * 2.0 - 1.0, 1.0 - (m[1] - r[1]) / r[3] * 2.0, z));
        let (from, to) = (to(0.0), to(0.9));
        let way = (to - from).normalize_or(Vec3::NEG_X);
        b.boxes.iter().filter_map(|(k, i, lo, hi)| {
            let (p, q) = places[*i];
            let (o, d) = (q.inverse() * (from - p) + b.unit.at[*i], q.inverse() * way);
            let (a, z) = ((*lo - o) / d, (*hi - o) / d);
            let (near, far) = (a.min(z).max_element(), a.max(z).min_element());
            (near < far && far > 0.0).then_some((near, (*k as u8, *i)))
        }).min_by(|a, b| a.0.total_cmp(&b.0)).map(|x| x.1)
    }
    /// The mouse is there now, with nothing else under it.
    pub fn under(&mut self, m: Option<[f32; 2]>) -> Option<Do> {
        self.over = m.filter(|_| matches!(self.about, About::Unit | About::Part(_)) && self.loads.is_none()).and_then(|m| self.picks(m));
        self.over.map(|o| Do::Limb(o.0))
    }

    /// One step back; whether there was one.
    pub fn backs(&mut self) -> bool {
        let to = match self.about {
            About::Both => return false,
            About::Part(_) => About::Unit,
            _ => About::Both,
        };
        self.goes(to);
        true
    }
    fn goes(&mut self, to: About) {
        if self.about != to {
            (self.about, self.since, self.over) = (to, 0.0, None);
            if let About::Part(k) = to {
                self.goal[1] = if ASIDE[k as usize] { -0.72 } else { 0.0 };
            }
            if to == About::Unit {
                self.goal[1] = 0.0;
            }
            if to == About::Both {
                self.goal = self.goal.map(|g| (g / std::f32::consts::TAU).round() * std::f32::consts::TAU);
            }
        }
    }
    /// How many colours whatever it is about has.
    fn wells(&self) -> usize {
        match self.about { About::Pilot => SUIT.len(), About::Part(_) => OWN.len(), _ => SLOT.len() }
    }

    pub fn turns(&mut self, by: f32) {
        self.goal[(self.about != About::Pilot) as usize] += by;
    }
    pub fn dragged(&mut self, x: f32) {
        if let Some(was) = self.drags {
            // (From here both turn, unless it is about one of them.)
            let by = (x - was) * 0.008;
            if self.about == About::Both { self.goal[0] += by }
            self.turns(by);
            self.drags = Some(x);
        }
    }

    /// The two of them before their club's colour and sign, as they are just now.
    pub fn picture(&self, size: [f32; 2]) -> Inset {
        // (Whoever it isn't about stands in the dark.)
        let on = |it: bool| 1.0 - 0.94 * smooth(self.near) * it as u32 as f32;
        let (lp, lu) = (on(self.about != About::Pilot), on(self.about == About::Pilot));
        let dim = |all: &mut Vec<Piece>, by: f32| all.iter_mut().for_each(|p| p.tint = p.tint.map(|t| t * by));
        let view = self.view();
        let mut pieces = Vec::new();
        if let Some((model, _)) = self.back.get() {
            // Behind everything, as wide and high as the picture wherever one looks from.
            const FAR: f32 = 30.0;
            let back = (view.eye - view.target).normalize_or(Vec3::X);
            let side = Vec3::Y.cross(back).normalize_or(Vec3::NEG_Z);
            let turn = Quat::from_mat3(&glam::Mat3::from_cols(back, (-side).cross(back), -side));
            let scale = 2.0 * FAR * (FOV * 0.5).to_radians().tan();
            // (Close by, nobody needs the sign.)
            pieces.push(Piece { model, part: [0, 6], at: view.eye - back * FAR, turn, scale, cells: [[0.0; 2], [0.0, 0.5]], mix: smooth(self.near * 1.5), shine: 0.0, ..Default::default() });
        }
        if let (Some((m, b)), Some(places)) = (self.bot.get(), &self.places) {
            let mut all: Vec<Piece> = b.unit.pieces(m, places).into_iter().collect();
            dim(&mut all, lu);
            pieces.extend(all);
        }
        if let Some((m, p)) = self.man.get() {
            let mut all = p.pieces(m, PAIR[0], self.turn[0] + 0.10, 0, self.clock).to_vec();
            dim(&mut all, lp);
            pieces.extend(all);
        }
        let mut i = stand::lit(size, view, VOID, pieces);
        // The lamp is up in the left corner, on their side of the glass.
        i.key = Vec3::new(0.62, 0.74, 0.62);
        i.rim = Vec3::new(-0.75, 0.55, -0.10);
        let c = stand::tinted(decor::shines(self.color).map(|v| v as u8), 0.16);
        let near = 1.0 - 0.72 * smooth(self.near);
        // White light along their edges, from both sides and a little behind them: what they wear shows in its own colours,
        // and the club's is behind them.
        let edge = |z: f32, up: f32, by: f32| stand::lamp(Vec3::new(-1.5, up, z), 9.0, c, by * near);
        i.real = Some(Real {
            key: [2.05, 1.98, 1.86],
            soft: 0.05,
            sky: [0.16, 0.165, 0.18],
            ground: [0.07, 0.07, 0.075],
            rim: [0.10, 0.10, 0.12],
            lamps: [edge(3.6, 1.5, 22.0), edge(-3.6, 1.5, 22.0), edge(1.0, 3.2, 6.0), edge(-1.0, 3.2, 6.0)],
            thick: 0.0,
            deep: [0.0; 3],
            ..stand::real(Vec3::new(0.2, 0.9, 0.0), 2.7)
        });
        i
    }
}

/// As much of a box as is on a page this wide and high.
fn within(b: [f32; 4], page: [f32; 2]) -> [f32; 4] {
    let (x, y) = (b[0].clamp(0.0, page[0] - 2.0), b[1].clamp(0.0, page[1] - 2.0));
    [x, y, (b[0] + b[2]).clamp(x + 1.0, page[0]) - x, (b[1] + b[3]).clamp(y + 1.0, page[1]) - y]
}

impl Office {
    /// The page of a club's uniform.
    pub(super) fn uniform(&mut self, p: &mut P, l: &League, club: u8, keys: bool) {
        let set = self.wardrobe.set;
        let kit = l.wears(club, set);
        let k = p.k;
        p.rect(0.0, 0.0, p.w, p.h, VOID, 1.0);
        let r = [0.0, 0.0, (p.w * k).round(), (p.h * k).round()];
        p.out.push(UiShape { picture: PAIR_, ..UiShape::panel(r[0], r[1], r[2], r[3], 0.0, [255; 4]) });
        self.wardrobe.box_ = Some(r);
        // What little there is round them.
        for (x, y) in [(56.0, 56.0), (p.w - 56.0, 56.0), (56.0, p.h - 110.0), (p.w - 56.0, p.h - 110.0)] {
            p.plus(x, y);
        }
        let about = self.wardrobe.about;
        // (What goes over the edge of the window ends there.)
        let edge = [p.w, p.h];
        let from = move |b: [f32; 4]| within(b.map(|v| v / k), edge);
        if about == About::Both {
            self.pair(p, club, set, l);
        } else {
            let what = match about { About::Pilot => "PILOT".to_string(), About::Unit => "AGON UNIT".into(), About::Part(i) => format!("AGON UNIT / {}", PARTS[i as usize % PARTS.len()]), _ => String::new() };
            let what = format!("{} / {} / {what}", name(club), WEARS[set as usize % 4]);
            let long = p.wide(Face::Mono, 12.0, &what);
            p.rect(76.0, 42.0, long + 16.0, 28.0, INK, 0.8);
            p.t(Face::Mono, 12.0, &what, 84.0, 56.0, BONE);
            // Its parts, for whoever goes over them with the keys, and the one that is meant.
            if matches!(about, About::Unit | About::Part(_)) {
                let over = self.wardrobe.over;
                for i in 0..PARTS.len() {
                    let bone = over.filter(|o| o.0 as usize == i).map(|o| o.1);
                    let Some(b) = self.wardrobe.part_box(i, bone).map(from) else { continue };
                    let lit = p.place(Do::Limb(i as u8), b[0], b[1], b[2], b[3]);
                    if lit && about != About::Part(i as u8) {
                        self.brackets(p, b, PARTS[i]);
                    }
                }
            }
            self.paint_box(p, l, club, &kit, from);
        }
        self.foot(p, keys, if about == About::Unit { &[("CLICK", "A PART"), ("DRAG", "ROTATE")] } else { &[("DRAG", "ROTATE")] });
        if let Some(t) = self.wardrobe.loads {
            self.card(p, club, name(club), "UNIFORM", &["COLORS", "AGON UNIT", "PILOT"], self.wardrobe.done, t);
        }
    }

    /// Corners round something, and what it is.
    fn brackets(&self, p: &mut P, b: [f32; 4], word: &str) {
        let k = p.k;
        let q = [b[0] - 8.0, b[1] - 8.0, b[2] + 16.0, b[3] + 16.0].map(|v| v * k);
        crate::kit::corners(p.out, q[0], q[1], q[2], q[3], 16.0 * k, 2.4 * k, see(LIT, 1.0));
        let w = p.wide(Face::Bold, 12.0, word) + 22.0;
        let (x, y) = (b[0] - 8.0, (b[1] - 38.0).max(8.0));
        p.rect(x, y, w, 24.0, LIT, 1.0);
        p.t(Face::Bold, 12.0, word, x + 11.0, y + 12.0, INK);
    }

    /// Both of them, and which of the club's uniforms it is.
    fn pair(&mut self, p: &mut P, club: u8, set: u8, l: &League) {
        let k = p.k;
        p.t(Face::Mono, 12.0, "UNIFORMS", 84.0, 56.0, BONE);
        p.fit(Face::Big, 46.0, name(club), 84.0, 96.0, p.w * 0.3, BONE);
        for (d, b, word) in [(Do::Who(false), self.wardrobe.pilot_box(), "PAINT THE PILOT"), (Do::Who(true), self.wardrobe.unit_box(), "PAINT THE UNIT")] {
            let Some(b) = b.map(|b| within(b.map(|v| v / k), [p.w, p.h])) else { continue };
            if p.place(d, b[0], b[1], b[2], b[3]) {
                self.brackets(p, b, word);
            }
        }
        // In the middle, below the sign: one after the other.
        let (cx, y) = (p.w * 0.5, p.h - 182.0);
        let w = 236.0;
        for (by, x) in [(-1i8, cx - w * 0.5 - 58.0), (1, cx + w * 0.5 + 10.0)] {
            let lit = p.place(Do::Side(100 + (by > 0) as u8), x, y, 48.0, 48.0);
            p.rect(x, y, 48.0, 48.0, if lit { LIT } else { ROW }, 1.0);
            p.center(Face::Big, 22.0, if by < 0 { "<" } else { ">" }, x + 24.0, y + 24.0, if lit { INK } else { BONE });
        }
        p.rect(cx - w * 0.5, y, w, 48.0, PANEL, 1.0);
        p.center(Face::Wide, 18.0, WEARS[set as usize % 4], cx, y + 24.0, LIT);
        let one = (w + 6.0) / 4.0 - 6.0;
        for i in 0..4u8 {
            let c = l.wears(club, i).paint;
            let x = cx - w * 0.5 + i as f32 * (one + 6.0);
            let lit = p.place(Do::Side(i), x, y + 54.0, one, 26.0);
            for (j, c) in [c.base, c.second, c.third].into_iter().enumerate() {
                p.rect(x + one * [0.0, 0.6, 0.82][j], y + 58.0, one * [0.6, 0.22, 0.18][j], 14.0, c, 1.0);
            }
            if lit || i == set {
                p.rect(x, y + 75.0, one, 3.0, if i == set { LIT } else { DIM }, 1.0);
            }
        }
        let kit = l.wears(club, set);
        p.reset(Do::Reset, p.w - 56.0 - 72.0, 40.0, 56.0, self.sure == Some(Do::Reset), kit != l.plain(club, set));
    }

    /// The window beside whatever it is about, and the line from there.
    fn paint_box(&mut self, p: &mut P, l: &League, club: u8, kit: &margins::league::Kit, from: impl Fn([f32; 4]) -> [f32; 4]) {
        let (about, paint, suit) = (self.wardrobe.about, kit.paint, kit.suit());
        let set = self.wardrobe.set;
        let tab = if about == About::Pilot { 0 } else { (self.sub() as usize).min(3) };
        let w = PANEL_;
        let tall = match (about, tab) {
            (About::Pilot, _) => 560.0,
            (_, 0) => 640.0,
            (_, 1) => 880.0,
            (About::Unit, 2) => 330.0,
            (About::Unit, _) => 750.0,
            (_, 3) => 620.0,
            _ => 470.0,
        };
        let x = p.w - w - (p.w * 0.055).clamp(40.0, 150.0);
        let y = ((p.h - 60.0 - tall) * 0.5).max(24.0);
        // The line: out of the middle of it, level, and into the window's edge.
        let b = match about { About::Pilot => self.wardrobe.pilot_box(), About::Unit => self.wardrobe.unit_box(), About::Part(i) => self.wardrobe.part_box(i as usize, self.wardrobe.bone), _ => None };
        let grow = smooth(self.wardrobe.since / 0.45);
        if let Some(b) = b.map(&from) {
            let a = if matches!(about, About::Part(_)) { [b[0] + b[2] + 10.0, b[1] + b[3] * 0.5] } else { [b[0] + b[2] * 0.72, b[1] + b[3] * 0.26] };
            let end = [x, y + 46.0];
            let knee = [end[0] - 54.0, end[1]];
            let part = |a: [f32; 2], b: [f32; 2], u: f32| [a[0] + (b[0] - a[0]) * u, a[1] + (b[1] - a[1]) * u];
            let tip = part(a, knee, (grow * 1.4).min(1.0));
            for (t, c) in [(5.0, INK), (1.8, LIT)] {
                p.line(a, tip, t, c, if t > 3.0 { 0.5 } else { 1.0 });
                if grow > 0.71 {
                    p.line(knee, part(knee, end, (grow - 0.71) / 0.29), t, c, if t > 3.0 { 0.5 } else { 1.0 });
                }
            }
            p.rect(a[0] - 5.0, a[1] - 5.0, 10.0, 10.0, LIT, 1.0);
            if matches!(about, About::Part(_)) {
                let k = p.k;
                let q = [b[0] - 10.0, b[1] - 10.0, b[2] + 20.0, b[3] + 20.0].map(|v| v * k);
                crate::kit::corners(p.out, q[0], q[1], q[2], q[3], 18.0 * k, 2.0 * k, see(LIT, 0.9));
            }
        }
        if grow < 0.55 {
            return;
        }
        let first = p.out.len();
        p.place(Do::Idle, x, y, w, tall);
        p.rect(x, y, w, tall, INK, 0.93);
        p.frame(x, y, w, tall, 1.4, LINE);
        p.rect(x, y, 5.0, 92.0, LIT, 1.0);
        let (ix, iw) = (x + 26.0, w - 52.0);
        let (title, small) = match about {
            About::Pilot => ("PILOT".to_string(), "CLOTHES FOR THE WHOLE TEAM".to_string()),
            About::Part(i) => (PARTS[i as usize % PARTS.len()].to_string(), format!("PART {} OF {}", i + 1, PARTS.len())),
            _ => ("WHOLE UNIT".into(), "CLICK A PART TO PAINT ONLY THAT PART".into()),
        };
        p.t(Face::Mono, 11.0, &small, ix, y + 26.0, DIM);
        p.fit(Face::Big, 34.0, &title, ix, y + 58.0, iw - 70.0, BONE);
        let some = match about {
            About::Pilot => kit.suit.is_some(),
            About::Part(i) => paint.own(i as usize),
            _ => paint != l.plain(club, set).paint,
        };
        p.reset(Do::Reset, x + w - 74.0, y + 20.0, 48.0, self.sure == Some(Do::Reset), some);
        let mut at = y + 104.0;
        let part = if let About::Part(i) = about { Some(i as usize % PARTS.len()) } else { None };
        if about != About::Pilot {
            let words = ["COLORS", "PATTERN", if part.is_some() { "TEXT" } else { "NUMBERS" }, "CREST"];
            let one = (iw + 6.0) / 4.0 - 6.0;
            for (i, word) in words.into_iter().enumerate() {
                let bx = ix + i as f32 * (one + 6.0);
                let (lit, own) = (p.place(Do::Sub(i as u8), bx, at, one, 40.0), tab == i);
                p.rect(bx, at, one, 40.0, if own { LIT } else if lit { BONE } else { ROW }, 1.0);
                p.center(Face::Bold, 13.0, word, bx + one * 0.5, at + 20.0, if own || lit { INK } else { BONE });
            }
            at += 58.0;
        }
        let hero = Wardrobe::hero(l, club);
        // (What would be on it, on the part itself.)
        let want = |paint: Paint| hero.map(|q| Want::Unit { spec: q.spec, paint: paint.on(q.skeleton()), tag: q.tag(), bones: part.map_or(&[1, 3, 6][..], |i| SHOWS[i]), dot: 0.0035, yaw: part.filter(|_| tab >= 2).map_or(YAW, |i| if ASIDE[i] { 0.85 } else { YAW }) });
        match tab {
            0 => {
                let own: Coat = part.map_or(Coat::NONE, |i| paint.parts[i]);
                let slots: Vec<(&str, C, bool)> = match part {
                    _ if about == About::Pilot => SUIT.iter().zip(suit.0).map(|(a, c)| (*a, c, false)).collect(),
                    Some(i) => { let o = paint.over(i); OWN.iter().zip([(o.base, own.base), (o.second, own.second), (o.third, own.third), (o.number, own.ink)]).map(|(a, (c, own))| (*a, c, own.is_some())).collect() }
                    None => SLOT.iter().zip([paint.base, paint.second, paint.third, paint.number, paint.edge]).map(|(a, c)| (*a, c, false)).collect(),
                };
                let it = (self.wardrobe.slot as usize).min(slots.len() - 1);
                let one = (iw + 10.0) / slots.len() as f32 - 10.0;
                for (i, (word, c, mine)) in slots.iter().enumerate() {
                    let cx = ix + i as f32 * (one + 10.0);
                    let lit = p.place(Do::Slot(i as u8), cx, at, one, 92.0);
                    p.rect(cx, at, one, 64.0, *c, 1.0);
                    p.frame(cx, at, one, 64.0, 1.4, LINE);
                    if *mine {
                        // (A colour of its own.)
                        p.rect(cx + 8.0, at + 8.0, 9.0, 9.0, on(*c), 1.0);
                    }
                    p.fit(Face::Bold, 11.0, word, cx, at + 80.0, one, if i == it { LIT } else if lit { BONE } else { DIM });
                    if i == it || lit {
                        p.frame(cx - 4.0, at - 4.0, one + 8.0, 72.0, 2.6, if i == it { LIT } else { BONE });
                    }
                }
                at += 106.0;
                if part.is_some() {
                    let can = slots[it].2;
                    let lit = can && p.place(Do::Part(PLAIN, 0), ix, at, iw, 32.0);
                    p.rect(ix, at, iw, 32.0, if lit { LIT } else { ROW }, if can { 1.0 } else { 0.45 });
                    p.center(Face::Bold, 11.0, if can { "USE THE WHOLE UNIT'S COLORS" } else { "ALREADY THE SAME AS THE WHOLE UNIT" }, ix + iw * 0.5, at + 16.0, if lit { INK } else if can { BONE } else { DIM });
                    at += 46.0;
                }
                self.inks(p, slots[it].1, ix, at, iw, y + tall - 22.0 - at);
            }
            1 => {
                let now = part.map_or(Some(paint.pattern), |i| paint.parts[i].pattern);
                let mut list: Vec<(Do, &str, bool, Option<Want>)> = Vec::new();
                if let Some(i) = part {
                    let mut q = paint;
                    q.parts[i].pattern = None;
                    list.push((Do::Part(PATTERN, -1), "SAME AS UNIT", now.is_none(), want(q)));
                }
                list.extend(PATTERNS.iter().enumerate().map(|(k, n)| {
                    let mut q = paint;
                    match part { Some(i) => q.parts[i].pattern = Some(k as u8), None => q.pattern = k as u8 }
                    (Do::Part(PATTERN, k as i8), *n, now == Some(k as u8), want(q))
                }));
                self.shown(p, PATTERN, &list, ix, at, iw, y + tall - 22.0 - at, 4);
            }
            3 => {
                let bottom = y + tall - 22.0;
                let Some(i) = part else {
                    // All of them at once, each on or off.
                    let list: Vec<(Do, &str, bool, Option<Want>)> = PLACES.iter().enumerate().map(|(k, (n, i, s))| {
                        let mut q = paint;
                        let has = (0..2).all(|j| !s[j] || paint.parts[*i].crests(*i)[j]);
                        q.parts[*i] = q.parts[*i].crested(*i, *s);
                        // (Each from where it is seen.)
                        let yaw = if *n == "BACK" { std::f32::consts::PI - YAW } else if ASIDE[*i] { 0.85 } else { YAW };
                        let bones: &[usize] = if *n == "SHOULDERS" { &[1, 3] } else { SHOWS[*i] };
                        (Do::Part(SIGN, k as i8), *n, has, want(q).map(|w| match w { Want::Unit { spec, paint, tag, .. } => Want::Unit { spec, paint, tag, bones, dot: 0.0035, yaw }, w => w }))
                    }).collect();
                    let end = self.shown(p, SIGN, &list, ix, at, iw, bottom - 66.0 - at, 3);
                    p.para(Face::Mono, 12.0, "CLICK A SPOT TO ADD OR REMOVE THE CREST. CLICK A PART OF THE UNIT TO MOVE OR RESIZE ITS CREST.", ix, end + 16.0, iw, 3, DIM);
                    self.comes_in(p, first, [x, y, w, tall]);
                    return;
                };
                let now = paint.parts[i].crests(i);
                let names = sides_of(i);
                let list: Vec<(Do, &str, bool, Option<Want>)> = SIDES.iter().enumerate().map(|(k, s)| {
                    let mut q = paint;
                    q.parts[i] = q.parts[i].crested(i, *s);
                    (Do::Part(SIGN, k as i8), names[k], now == *s, want(q))
                }).collect();
                at = self.shown(p, SIGN, &list, ix, at, iw, 300.0, 2) + 10.0;
                if now != [false; 2] {
                    let m = paint.parts[i].moved;
                    let across = if matches!(i, coats::TORSO | coats::WAIST) { ["LEFT", "RIGHT"] } else if coats::in_front(i) { ["INWARD", "OUTWARD"] } else { ["BACK", "FORWARD"] };
                    let one = (iw + 8.0) / 3.0 - 8.0;
                    for (k, word) in [across[0], "UP", "SMALLER", across[1], "DOWN", "LARGER"].into_iter().enumerate() {
                        p.button(Do::Part(MOVE, k as i8), word, ix + (k % 3) as f32 * (one + 8.0), at + (k / 3) as f32 * 44.0, one, 36.0, false);
                    }
                    if m != [0; 3] {
                        p.button(Do::Part(MOVE, 6), "RESET POSITION", ix, at + 88.0, iw, 32.0, false);
                    }
                }
            }
            _ => {
                let list: Vec<(Do, &str, bool, Option<Want>)> = match part {
                    Some(i) => TEXTS.iter().enumerate().map(|(k, n)| {
                        let mut q = paint;
                        q.parts[i].text = k as u8;
                        (Do::Part(TEXT, k as i8), *n, paint.parts[i].text == k as u8, want(q))
                    }).collect(),
                    None => FIGURES.iter().enumerate().map(|(k, n)| (Do::Part(FIGURE, k as i8), *n, paint.figures == k as u8, want(Paint { figures: k as u8, ..paint }))).collect(),
                };
                self.shown(p, TEXT, &list, ix, at, iw, y + tall - 22.0 - at, 3);
            }
        }
        self.comes_in(p, first, [x, y, w, tall]);
    }

    /// It comes as everything else does.
    fn comes_in(&self, p: &mut P, first: usize, b: [f32; 4]) {
        let late = self.wardrobe.since - 0.28;
        if late < 0.4 {
            let k = p.k;
            crate::kit::comes(p.out, first, b.map(|v| v * k), late, 9.0, k, LIT);
        }
    }

    /// Which colour whatever is painted has now.
    pub(super) fn dyed_in(&self) -> C {
        match (self.at, &self.l) {
            (Page::Kit(club), Some(l)) => {
                let kit = l.wears(club, self.wardrobe.set);
                let slot = (self.wardrobe.slot as usize).min(self.wardrobe.wells() - 1);
                let p = match self.wardrobe.about {
                    About::Pilot => return kit.suit().0[slot],
                    About::Part(i) => { let o = kit.paint.over(i as usize % PARTS.len()); return [o.base, o.second, o.third, o.number][slot] }
                    _ => kit.paint,
                };
                [p.base, p.second, p.third, p.number, p.edge][slot]
            }
            (Page::Maker(c), _) => self.dyed_it(c),
            (Page::Stadium(_), _) => self.painted_in(),
            (Page::Channel(k), _) => self.aired_in(k),
            (Page::About(c), _) => margins::brand::hues(c as usize)[(self.wardrobe.slot as usize).min(1)],
            _ => LIT,
        }
    }

    /// Whatever it is about has this colour now.
    pub(super) fn paints(&mut self, club: u8, c: C) {
        let (about, set, slot) = (self.wardrobe.about, self.wardrobe.set, (self.wardrobe.slot as usize).min(self.wardrobe.wells() - 1));
        let Some(l) = &mut self.l else { return };
        let mut kit = l.wears(club, set);
        let p = &mut kit.paint;
        match about {
            About::Both => return,
            About::Pilot => {
                let mut s = kit.suit();
                s.0[slot] = c;
                kit.suit = Some(s);
            }
            About::Unit => *[&mut p.base, &mut p.second, &mut p.third, &mut p.number, &mut p.edge][slot] = c,
            About::Part(i) => {
                let o = &mut p.parts[i as usize % PARTS.len()];
                *[&mut o.base, &mut o.second, &mut o.third, &mut o.ink][slot] = Some(c);
            }
        }
        l.sews(club, set, kit);
        self.touched();
    }

    /// Something new about it.
    pub(super) fn wears(&mut self, club: u8, d: Do) -> super::Event {
        let nothing = super::Event::Nothing;
        let about = self.wardrobe.about;
        match d {
            Do::Who(unit) => {
                self.wardrobe.slot = 0;
                self.wardrobe.goes(if unit { About::Unit } else { About::Pilot });
                return nothing;
            }
            Do::Limb(k) => {
                self.wardrobe.bone = self.wardrobe.over.filter(|o| o.0 == k).map(|o| o.1);
                self.wardrobe.slot = self.wardrobe.slot.min(OWN.len() as u8 - 1);
                self.wardrobe.goes(About::Part(k % PARTS.len() as u8));
                return nothing;
            }
            Do::Side(k) => {
                let n = WEARS.len() as u8;
                self.wardrobe.set = match k { 100 => (self.wardrobe.set + n - 1) % n, 101 => (self.wardrobe.set + 1) % n, k => k % n };
                return nothing;
            }
            Do::Slot(k) => {
                self.wardrobe.slot = k;
                return nothing;
            }
            Do::Next(by) => {
                self.wardrobe.turns(by as f32 * std::f32::consts::FRAC_PI_4);
                return nothing;
            }
            _ => {}
        }
        if d == Do::Reset && !self.asked(d) {
            return nothing;
        }
        let (set, slot) = (self.wardrobe.set, self.wardrobe.slot as usize);
        let Some(l) = &mut self.l else { return nothing };
        let plain = l.plain(club, set);
        let mut kit = l.wears(club, set);
        let p = &mut kit.paint;
        match (d, about) {
            (Do::Part(PATTERN, k), About::Part(i)) => p.parts[i as usize % PARTS.len()].pattern = (k >= 0).then_some(k as u8),
            (Do::Part(PATTERN, k), _) if k >= 0 => p.pattern = k as u8,
            (Do::Part(FIGURE, k), _) => p.figures = k as u8,
            (Do::Part(TEXT, k), About::Part(i)) => p.parts[i as usize % PARTS.len()].text = k as u8 % TEXTS.len() as u8,
            (Do::Part(SIGN, k), About::Unit) => {
                let (_, i, s) = PLACES[k as usize % PLACES.len()];
                let (o, mut now) = (p.parts[i], p.parts[i].crests(i));
                let has = (0..2).all(|j| !s[j] || now[j]);
                (0..2).filter(|j| s[*j]).for_each(|j| now[j] = !has);
                p.parts[i] = o.crested(i, now);
            }
            (Do::Part(SIGN, k), About::Part(i)) => {
                let i = i as usize % PARTS.len();
                let s = SIDES[k as usize % SIDES.len()];
                p.parts[i] = p.parts[i].crested(i, s);
                // (Turned round for whoever wants it behind.)
                if !ASIDE[i] {
                    self.wardrobe.goal[1] = if s == [false, true] && !coats::pair(i) { std::f32::consts::PI } else { 0.0 };
                }
            }
            (Do::Part(MOVE, k), About::Part(i)) => {
                let m = &mut p.parts[i as usize % PARTS.len()].moved;
                match k {
                    6 => *m = [0; 3],
                    k => {
                        let (axis, by) = [(0, -1), (1, 1), (2, -1), (0, 1), (1, -1), (2, 1)][k as usize % 6];
                        m[axis] = (m[axis] + by).clamp(-coats::STEPS, coats::STEPS);
                    }
                }
            }
            (Do::Part(PLAIN, _), About::Part(i)) => {
                let o = &mut p.parts[i as usize % PARTS.len()];
                *[&mut o.base, &mut o.second, &mut o.third, &mut o.ink][slot.min(3)] = None;
            }
            (Do::Reset, About::Pilot) => kit.suit = plain.suit,
            (Do::Reset, About::Part(i)) => p.parts[i as usize % PARTS.len()] = coats::Coat::NONE,
            (Do::Reset, About::Unit) => *p = plain.paint,
            (Do::Reset, About::Both) => kit = plain,
            _ => return nothing,
        }
        l.sews(club, set, kit);
        self.touched();
        nothing
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use margins::league::fixture::Fixture;

    const SIZE: (f32, f32) = (1920.0, 1080.0);

    fn studio() -> Office {
        margins::plug_in();
        margins::unit::reads(&std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("scenes"));
        let mut o = Office::new();
        let l = League::found(5);
        let q = Wardrobe::hero(&l, 3).unwrap();
        o.wardrobe.bot = Slot::with(stand::bot(q.spec, &l.wears(3, 0).paint, q.tag(), 0.02).1);
        o.l = Some(l);
        o.slot = usize::MAX;
        o
    }
    fn waits(o: &mut Office) {
        for _ in 0..90 {
            o.step(1.0 / 60.0);
            o.draw(SIZE, true);
        }
    }

    /// A club nobody plays for yet has a uniform to look at as well: somebody who is free wears it, always the same one.
    #[test]
    fn an_empty_club_has_somebody_to_wear_it() {
        let mut l = League::found(5);
        for c in 0..l.clubs.len() as u8 {
            assert_eq!(Wardrobe::hero(&l, c).unwrap().club, Some(c));
        }
        for p in &mut l.people {
            p.club = None;
        }
        l.clubs.iter_mut().for_each(|c| c.men.clear());
        let all: Vec<u32> = (0..l.clubs.len() as u8).map(|c| Wardrobe::hero(&l, c).expect("nobody wears it").uid).collect();
        assert_eq!(all, (0..l.clubs.len() as u8).map(|c| Wardrobe::hero(&l, c).unwrap().uid).collect::<Vec<_>>());
        let mut w = Wardrobe { box_: Some([0.0, 0.0, 320.0, 180.0]), ..Default::default() };
        w.shows(&l, 2);
        assert!([w.back.asked(), w.bot.asked(), w.man.asked()].iter().all(|k| *k != 0) && w.loads.is_some());
    }

    /// Every part can be pressed where it is seen, each has paint of its own that nothing else gets, and one gets out the way
    /// one came in.
    #[test]
    fn every_part_can_be_pressed_and_painted() {
        let mut o = studio();
        let _ = o.act(Do::Open(Page::Kit(3)));
        waits(&mut o);
        // Both of them are where they are said to be: the pilot on the left, the unit on the right, the four uniforms between.
        let at = |o: &Office, d: Do| o.places.iter().find(|p| p.1 == d).unwrap_or_else(|| panic!("{d:?}")).0;
        let (a, b) = (at(&o, Do::Who(false)), at(&o, Do::Who(true)));
        assert!(a[0] > SIZE.0 * 0.08 && a[0] + a[2] < SIZE.0 * 0.45 && b[0] > SIZE.0 * 0.55 && b[0] + b[2] < SIZE.0 * 0.97, "{a:?} {b:?}");
        for (d, set) in [(Do::Side(101), 1), (Do::Side(101), 2), (Do::Side(101), 3), (Do::Side(101), 0), (Do::Side(100), 3), (Do::Side(0), 0)] {
            assert!(o.places.iter().any(|p| p.1 == d));
            let _ = o.act(d);
            assert_eq!(o.wardrobe.set, set);
        }
        let _ = o.act(Do::Who(true));
        waits(&mut o);
        let plain = o.l.as_ref().unwrap().wears(3, 0);
        let ink = [12, 200, 90];
        for k in 0..PARTS.len() {
            // (Pressed right in the middle of where it is, unless something else is in front of that.)
            let [x, y, w, h] = at(&o, Do::Limb(k as u8));
            let hit = (0..81).filter_map(|i| o.under(Some([x + w * (0.1 + 0.1 * (i % 9) as f32), y + h * (0.1 + 0.1 * (i / 9) as f32)]))).any(|d| d == Do::Limb(k as u8));
            assert!(hit, "{} can't be pressed", PARTS[k]);
            let _ = o.act(Do::Limb(k as u8));
            waits(&mut o);
            assert_eq!(o.wardrobe.about, About::Part(k as u8));
            // (All of it is on the screen, left of the window.)
            let b = o.wardrobe.part_box(k, None).unwrap();
            assert!(b[0] > 0.0 && b[1] > -40.0 && b[0] + b[2] < SIZE.0 * 0.70 && b[1] + b[3] < SIZE.1 + 40.0, "{} is at {b:?}", PARTS[k]);
            for (slot, d) in [(0, None), (3, Some(Do::Part(PATTERN, 20))), (1, Some(Do::Part(TEXT, 2)))] {
                let _ = o.act(Do::Slot(slot));
                o.dyes(ink);
                d.map(|d| o.act(d));
            }
            let now = o.l.as_ref().unwrap().wears(3, 0).paint;
            assert_eq!(now.parts[k], Coat { base: Some(ink), second: Some(ink), third: None, ink: Some(ink), pattern: Some(20), text: 2, moved: [0; 3] });
            assert_eq!((now.base, now.pattern), (plain.paint.base, plain.paint.pattern));
            assert!((k + 1..PARTS.len()).all(|j| !now.own(j)));
            for t in 0..4 {
                let _ = o.act(Do::Sub(t));
                waits(&mut o);
                for (r, d) in o.places.iter().filter(|p| !matches!(p.1, Do::Limb(_))) {
                    assert!(r[0] > -1.0 && r[1] > -1.0 && r[0] + r[2] < SIZE.0 + 2.0 && r[1] + r[3] < SIZE.1 + 2.0, "{d:?} at {r:?}");
                }
            }
            let _ = o.act(Do::Back);
            assert_eq!(o.wardrobe.about, About::Unit);
            waits(&mut o);
        }
        // It is what they play in, with names and numbers of their own; and what is kept of the league holds it.
        let l = o.l.as_ref().unwrap();
        let text = serde_json::to_string(l).unwrap();
        let back: League = serde_json::from_str(&text).unwrap();
        assert_eq!(back.wears(3, 0), l.wears(3, 0));
        let g = l.games.iter().find(|g| g.home == 3 && g.wears[0].is_none()).unwrap();
        let f = Fixture::new(l, g.id).unwrap();
        assert!(f.who[0].iter().all(|d| d.paint.parts == l.wears(3, 0).paint.parts && d.paint.bones.is_some() && !d.tag.name.is_empty()));
        // One part as it was, then one colour of it, then all of it.
        let _ = o.act(Do::Limb(1));
        for _ in 0..2 { let _ = o.act(Do::Reset); }
        assert!(!o.l.as_ref().unwrap().wears(3, 0).paint.own(1) && o.l.as_ref().unwrap().wears(3, 0).paint.own(2));
        let _ = o.act(Do::Limb(2));
        let _ = o.act(Do::Slot(0));
        let _ = o.act(Do::Part(PLAIN, 0));
        assert_eq!(o.l.as_ref().unwrap().wears(3, 0).paint.parts[2].base, None);
        let _ = o.act(Do::Back);
        for _ in 0..2 { let _ = o.act(Do::Reset); }
        assert_eq!(o.l.as_ref().unwrap().wears(3, 0), plain);
        let _ = o.act(Do::Back);
        assert_eq!((o.wardrobe.about, o.at), (About::Both, Page::Kit(3)));
        let _ = o.act(Do::Back);
        assert_ne!(o.at, Page::Kit(3));
    }

    /// A crest goes wherever it is put, on either side, moved and sized, and off again; what was there comes back.
    #[test]
    fn a_crest_goes_where_it_is_put() {
        let mut o = studio();
        let _ = o.act(Do::Open(Page::Kit(3)));
        waits(&mut o);
        let _ = o.act(Do::Who(true));
        let _ = o.act(Do::Sub(3));
        waits(&mut o);
        let plain = o.l.as_ref().unwrap().wears(3, 0).paint;
        let on = |o: &Office, i: usize| o.l.as_ref().unwrap().wears(3, 0).paint.parts[i].crests(i);
        assert!(on(&o, coats::HEAD) == [true; 2] && (1..PARTS.len()).all(|i| on(&o, i) == [false; 2]));
        for (k, (n, i, s)) in PLACES.iter().enumerate() {
            let d = Do::Part(SIGN, k as i8);
            assert!(o.places.iter().any(|p| p.1 == d), "{n}");
            let was = on(&o, *i);
            let _ = o.act(d);
            let now = on(&o, *i);
            assert!((0..2).all(|j| now[j] == if s[j] { *i != coats::HEAD } else { was[j] }), "{n}: {was:?} {now:?}");
        }
        assert_eq!(on(&o, coats::TORSO), [true; 2]);
        (0..PLACES.len()).for_each(|k| drop(o.act(Do::Part(SIGN, k as i8))));
        assert_eq!(o.l.as_ref().unwrap().wears(3, 0).paint, plain);
        // One part by itself: on one side only, higher and larger, never further than it goes, and back.
        for i in 0..PARTS.len() {
            let _ = o.act(Do::Limb(i as u8));
            let _ = o.act(Do::Part(SIGN, 2));
            waits(&mut o);
            assert_eq!(on(&o, i), [true, false]);
            for k in [1, 5, 0] {
                assert!(o.places.iter().any(|p| p.1 == Do::Part(MOVE, k)), "{k} on {}", PARTS[i]);
                (0..30).for_each(|_| drop(o.act(Do::Part(MOVE, k))));
            }
            assert_eq!(o.l.as_ref().unwrap().wears(3, 0).paint.parts[i].moved, [-coats::STEPS, coats::STEPS, coats::STEPS]);
            let _ = o.act(Do::Part(MOVE, 6));
            assert_eq!(o.l.as_ref().unwrap().wears(3, 0).paint.parts[i].moved, [0; 3]);
            let _ = o.act(Do::Part(SIGN, if i == coats::HEAD { 1 } else { 0 }));
            let _ = o.act(Do::Back);
        }
        assert_eq!(o.l.as_ref().unwrap().wears(3, 0).paint, plain);
    }

    /// The wheel: what is turned to is on the uniform, goes into the palette when somebody wants it there, and a right click
    /// deletes it. Nothing below what lies over the page can be pressed.
    #[test]
    fn a_color_is_mixed_kept_and_deleted() {
        let _alone = crate::palette::ALONE.lock();
        let mut o = studio();
        let _ = o.act(Do::Open(Page::Kit(3)));
        let _ = o.act(Do::Who(false));
        waits(&mut o);
        let n = crate::palette::all().len();
        let at = |o: &Office, d: Do| o.places.iter().rev().find(|p| p.1 == d).map(|p| [p.0[0] + p.0[2] * 0.5, p.0[1] + p.0[3] * 0.5]);
        let _ = o.act(Do::Wheel);
        waits(&mut o);
        assert!(at(&o, Do::Add).is_some() && (0..16).all(|k| at(&o, Do::Hue(k)).is_some()));
        // (With the mouse, held and pulled; then with its number.)
        let from = at(&o, Do::Hue(33)).unwrap();
        assert!(o.grabs(Some(from)));
        o.drags(Some([from[0] + 9.0, from[1] - 14.0]));
        o.lets_go();
        waits(&mut o);
        let c = o.mixer.color();
        let suit = |o: &Office| o.l.as_ref().unwrap().wears(3, 0).suit().0[0];
        assert_eq!(suit(&o), c);
        let _ = o.act(Do::Named(crate::office::mixer::HEX));
        o.typed(&format!("{}#0a7bC3\r", "\u{8}".repeat(9)));
        assert_eq!(suit(&o), [0x0a, 0x7b, 0xc3]);
        let _ = o.act(Do::Add);
        waits(&mut o);
        assert_eq!(crate::palette::all().len(), n + 1);
        assert_eq!(crate::palette::all()[n], [0x0a, 0x7b, 0xc3]);
        let _ = o.act(Do::Wheel);
        waits(&mut o);
        let new = at(&o, Do::Tint(n as u8)).expect("the new one is on the page");
        o.right(Some(new));
        waits(&mut o);
        let gone = at(&o, Do::Drop(n as u8)).expect("it asks");
        assert_eq!(o.under(Some(gone)), Some(Do::Drop(n as u8)));
        let _ = o.act(Do::Drop(n as u8));
        assert_eq!(crate::palette::all().len(), n);
        assert_eq!(suit(&o), [0x0a, 0x7b, 0xc3], "what is painted stays");
    }
}
