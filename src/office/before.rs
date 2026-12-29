//! Before a game: the two teams against each other, what they wear, by which rules it is played, and who starts. From here
//! it kicks off.

use super::pages::{EDGE, P, color, name, second, short, worth};
use super::{Do, Office, Page};
use crate::kit::{BONE, C, DIM, Face, INK, LIME, LINE, PANEL, RED, ROW, on};
use crate::stand::{self, Bot, Man, Slot, key};
use glam::{Mat4, Quat, Vec3};
use margins::crew::Suit;
use margins::decor;
use margins::forge::{HIP, PROUD, Pose, STAND};
use margins::league::closet::{self, ANYTIME, APART, EVERY, LARGE, NEVER, NONE, PLAYS, Rule, WEARS, YOURS};
use margins::unit::Bent;
use russet_render::inset::{Inset, Model, Piece};
use russet_render::{Renderer, UiShape, View};
use margins::league::people::{Person, Pos, Uid};
use margins::league::{DAYS, HALVES, League, STARTS, week_name, week_short};
use margins::stage::CLUBS;

/// How a club has done so far, in a game: points for and against, yards by passing and by running, and balls lost.
fn means(l: &League, c: u8) -> [f32; 5] {
    let mut sum = [0.0f32; 5];
    let mut n = 0.0;
    for g in l.games.iter().filter(|g| g.has(c)) {
        let Some(q) = &g.played else { continue };
        let k = g.side(c);
        let t = &q.totals[k];
        for (s, v) in sum.iter_mut().zip([q.score[k] as f32, q.score[1 - k] as f32, t.pass as f32, t.rush as f32, t.away as f32]) {
            *s += v;
        }
        n += 1.0;
    }
    sum.map(|s| if n > 0.0 { s / n } else { 0.0 })
}

/// "3RD IN TIDE".
fn stands(l: &League, c: u8) -> String {
    let h = l.half(c);
    let n = l.table_of(h).iter().position(|r| r.club == c).unwrap_or(0) + 1;
    let nth = match n { 1 => "1ST".into(), 2 => "2ND".into(), 3 => "3RD".into(), n => format!("{n}TH") };
    if l.rules.halves == 1 { format!("{nth} OF {}", l.rules.clubs) } else { format!("{nth} IN {}", HALVES[h]) }
}

/// Marks the shape of the picture with the two teams, until it has a number.
pub const BOTH_: u32 = 997;
/// How high the bar with the keys is.
const FOOT: f32 = 52.0;
/// Where a robot and its pilot stand on either side (m), and how far they turn to the middle.
const PLACES: [([f32; 2], f32); 2] = [([-0.15, 1.02], 0.40), ([1.35, 2.02], 0.32)];

#[derive(Default)]
struct Rival {
    wall: Slot<()>,
    bot: Slot<Bot>,
    man: Slot<(Man, Pose)>,
}

/// The two teams of a game, each before its wall, in what they wear that day.
#[derive(Default)]
pub struct Rivals {
    ground: Slot<()>,
    shade: Slot<()>,
    sides: [Rival; 2],
    of: Option<u32>,
    clock: f32,
    loads: Option<f32>,
    done: f32,
    pub box_: Option<[f32; 4]>,
}

fn whole(m: Model) -> (Model, ()) {
    (m, ())
}

fn view(clock: f32, wide: f32) -> View {
    let (a, b) = ((clock * 0.45).sin(), (clock * 0.31).cos());
    // (As much from side to side however narrow or wide the window is: the walls end there.)
    let fov = 2.0 * (11.0f32.to_radians().tan() * 1.78 / wide).atan();
    View { eye: Vec3::new(9.0, 1.22 + 0.05 * b, 0.16 * a), target: Vec3::new(0.0, 0.98, 0.0), fov_y_deg: fov.to_degrees(), near: 0.12, far: 120.0 }
}

impl Rivals {
    pub fn leaves(&mut self) {
        (self.of, self.loads) = (None, None);
    }

    pub fn shows(&mut self, l: &League, id: u32) {
        let Some(g) = l.game(id) else { return };
        if self.of != Some(id) {
            (self.of, self.loads, self.done) = (Some(id), Some(0.0), 0.0);
        }
        self.ground.ask(1, || whole(decor::ground()));
        self.shade.ask(1, || whole(decor::shade([0x06, 0x07, 0x07])));
        for ((s, c), set) in self.sides.iter_mut().zip(g.clubs()).zip(l.worn(g)) {
            // (The colours their pages have, too.)
            let (own, dark) = ([color(c), second(c)], l.kit(Some(c)).paint.dark);
            s.wall.ask(key((c, own, dark, short(c), &l.club(c).brand.sign)), move || whole(decor::wall_in(c as usize, own[0], own[1], dark)));
            // Whoever leads them, or is their best.
            let Some(q) = l.men(c).max_by_key(|q| (q.captain, worth(l, q), q.uid)) else { continue };
            let kit = l.wears(c, set);
            let (paint, suit, spec, number, look, temper) = (kit.paint, kit.suit(), q.spec, q.number, q.look, q.temper);
            let worn = stand::steps(&q.worn);
            s.bot.ask(key((spec, number, paint, worn)), move || stand::bot_worn(spec, &paint, number, 0.0036, worn));
            s.man.ask(key((look, suit, temper, c)), move || {
                let (m, man) = stand::man(&look, &Suit(suit.0), temper, c as usize, &[0]);
                (m, (man, [HIP, STAND, PROUD, PROUD][temper as usize % 4]))
            });
        }
    }

    pub fn take(&mut self, r: &mut Renderer, all: bool) {
        self.ground.take(r, all);
        self.shade.take(r, all);
        for s in &mut self.sides {
            s.wall.take(r, all);
            s.bot.take(r, all);
            s.man.take(r, all);
        }
    }

    pub fn step(&mut self, dt: f32) {
        self.clock += dt;
        let n = self.sides.iter().flat_map(|s| [s.wall.there(), s.bot.there(), s.man.there()]).filter(|x| *x).count();
        if let Some(t) = &mut self.loads {
            let to = 0.06 + 0.94 * n as f32 / 6.0;
            self.done += (to - self.done) * (1.0 - (-16.0 * dt).exp());
            *t = if n == 6 { *t + dt } else { (*t + dt).min(super::bay::LEAST) };
            if n == 6 && *t > super::bay::LEAST + super::bay::GOES {
                self.loads = None;
            }
        }
    }

    pub fn picture(&self) -> Option<Inset> {
        let size = self.box_.map(|b| [b[2], b[3]])?;
        let mut pieces: Vec<Piece> = self.ground.get().map(|(model, _)| Piece { model, part: [0, u32::MAX], ..Default::default() }).into_iter().collect();
        let shade = |at: Vec3, scale: f32| self.shade.get().map(|(model, _)| Piece { model, part: [0, u32::MAX], at: at + Vec3::Y * 0.004, scale, ..Default::default() });
        for (k, s) in self.sides.iter().enumerate() {
            // (Left on the screen is +z.)
            let to = if k == 0 { 1.0 } else { -1.0 };
            let t = self.clock + k as f32 * 1.7;
            pieces.extend(s.wall.get().map(|(model, _)| Piece { model, part: [0, u32::MAX], at: Vec3::new(-1.90, 0.0, to * decor::WALL[0] * 0.5), ..Default::default() }));
            let at = |k: usize| Vec3::new(PLACES[k].0[0], 0.0, to * PLACES[k].0[1]);
            if let (Some((m, b)), Some((_, (_, pose)))) = (s.bot.get(), s.man.get()) {
                let places = b.unit.places(&Bent::posed(&b.kit, pose, t), at(0), Quat::from_rotation_y(to * PLACES[0].1));
                pieces.extend(b.unit.pieces(m, &places));
                pieces.extend(shade(at(0), 1.0));
            }
            if let Some((m, (p, _))) = s.man.get() {
                pieces.extend(p.pieces(m, at(1), to * PLACES[1].1, 0, t));
                pieces.extend(shade(at(1), 0.62));
            }
        }
        let mut i = stand::lit(size, view(self.clock, size[0] / size[1].max(1.0)), [10, 12, 11], pieces);
        i.key = Vec3::new(0.80, 0.52, 0.30);
        i.ink_wide = 0.0030;
        Some(i)
    }

    /// Where the two walls meet on a picture this large, at its upper and lower edge (how far across).
    fn seam(&self, w: f32, h: f32) -> [f32; 2] {
        let v = view(self.clock, w / h);
        let m = Mat4::perspective_rh(v.fov_y_deg.to_radians(), w / h, v.near, v.far) * Mat4::look_at_rh(v.eye, v.target, Vec3::Y);
        let on = |y: f32| {
            // (The walls lean about their middle.)
            let c = m * Vec3::new(-1.90, y, decor::LEAN * (y - 1.7)).extend(1.0);
            [(0.5 + 0.5 * c.x / c.w) * w, (0.5 - 0.5 * c.y / c.w) * h]
        };
        let (a, b) = (on(0.2), on(3.0));
        let at = |y: f32| a[0] + (b[0] - a[0]) * (y - a[1]) / (b[1] - a[1]);
        [at(0.0), at(h)]
    }
}

/// Something that is settled before a game: what it is called and means, its number, and what there is to choose from.
struct Line {
    what: &'static str,
    says: &'static str,
    k: u8,
    list: Vec<(String, u8)>,
    own: u8,
}

/// The quarters there are to choose from (minutes).
const LONG: [u32; 8] = [1, 2, 3, 5, 8, 10, 12, 15];

/// The rules of any game, and those that are about a team somebody runs. `plays`: they play from the start.
fn lines(r: &Rule, league: u32, plays: bool) -> [Vec<Line>; 2] {
    let line = |what, says, k, list: &[(&str, u8)], own| Line { what, says, k, list: list.iter().map(|x| (x.0.to_string(), x.1)).collect(), own };
    let long = if r.minutes > 0 { r.minutes } else { league };
    let mut all: Vec<u32> = LONG.to_vec();
    if !all.contains(&long) {
        all.push(long);
        all.sort();
    }
    let view = if r.view > 0 { r.view } else if plays { 1 } else { 2 };
    [
        vec![
            Line { what: "QUARTERS", says: "MINUTES, FOUR TIMES", k: 0, list: all.iter().map(|m| (m.to_string(), *m as u8)).collect(), own: long as u8 },
            line("REPLAYS", "WHAT IS SHOWN ONCE MORE", 1, &[("EVERY PLAY", EVERY), ("BIG PLAYS", LARGE), ("NONE", NONE)], r.replays),
            line("CAMERA", "C CHANGES IT DURING THE GAME", 2, &[("BROADCAST", 2), ("SIDELINE", 3), ("BEHIND", 1), ("FIRST PERSON", 4)], view),
        ],
        vec![
            line("WHO CONTROLS THEM", "I SWITCHES BETWEEN YOU AND AI DURING THE GAME", 3, &[("YOU", PLAYS), ("AI OR YOU", ANYTIME), ("ONLY AI", NEVER)], r.hands),
            line("SUBSTITUTIONS", "WHOEVER CAN'T GO ON COMES OUT EITHER WAY", 4, &[("COACHES", closet::COACHES), ("YOU", YOURS)], if r.hands == NEVER { closet::COACHES } else { r.subs }),
            line("TIME OUTS", "THE COACHES KEEP THEM FOR THE END OF A HALF", 5, &[("COACHES", closet::COACHES), ("YOU", YOURS)], if r.hands == NEVER { closet::COACHES } else { r.outs }),
        ],
    ]
}

impl Office {
    /// Something new about the game that is about to begin.
    pub(super) fn settles(&mut self, d: Do) {
        let Page::Before(id) = self.at else { return };
        let Some(l) = &mut self.l else { return };
        match d {
            Do::Wear(side, set) => {
                let now = l.game(id).map(|g| l.worn(g));
                if let (Some(now), Some(g)) = (now, l.games.iter_mut().find(|g| g.id == id)) {
                    // (What the other side wears stays as it is.)
                    g.wears = now.map(Some);
                    g.wears[side as usize & 1] = Some(set % WEARS.len() as u8);
                }
            }
            Do::Rule(k, v) => {
                let (plays, r) = (l.rule.hands == PLAYS && l.you.is_some_and(|c| l.game(id).is_some_and(|g| g.has(c))), &mut l.rule);
                match k {
                    0 => r.minutes = if v as u32 == l.rules.minutes { 0 } else { v as u32 },
                    1 => r.replays = v,
                    2 => r.view = if v == if plays { 1 } else { 2 } { 0 } else { v },
                    3 => r.hands = v,
                    4 => r.subs = v,
                    _ => r.outs = v,
                }
            }
            _ => {}
        }
        self.touched();
    }

    pub(super) fn before_it(&mut self, p: &mut P, l: &League, id: u32, keys: bool) {
        if l.game(id).is_none_or(|g| g.played.is_some()) {
            p.t(Face::Mono, 14.0, "THAT ONE IS OVER.", EDGE, 80.0, DIM);
            return self.foot(p, keys, &[]);
        }
        if self.sub() == 3 {
            return self.lineups(p, l, id, keys);
        }
        self.the_two(p, l, id, keys);
        if let Some(t) = self.rivals.loads {
            let c = l.game(id).map_or(0, |g| g.home);
            self.card(p, c, "NEXT GAME", &l.game(id).map_or(String::new(), |g| format!("{} VS {}", name(g.home), name(g.away))), &["THE STANDS", "THE UNITS", "THE PILOTS"], self.rivals.done, t);
        }
        self.small_window(p, l);
    }

    /// The two teams against each other, and below them what there is to do about it.
    fn the_two(&mut self, p: &mut P, l: &League, id: u32, keys: bool) {
        let Some(g) = l.game(id) else { return };
        let (two, sub) = (g.clubs(), self.sub());
        let worn = l.worn(g);
        let high = p.h - FOOT;
        let k = p.k;
        let r = [0.0, 0.0, (p.w * k).round(), (high * k).round()];
        p.out.push(UiShape { picture: BOTH_, ..UiShape::panel(r[0], r[1], r[2], r[3], 0.0, [255; 4]) });
        self.rivals.box_ = Some(r);
        let [a, b] = self.rivals.seam(p.w, high);
        p.line([a, -10.0], [b, high], 26.0, INK, 1.0);
        p.line([a, -10.0], [b, high], 10.0, LIME, 1.0);
        let mid = p.w * 0.5;
        let ours = l.you.filter(|c| g.has(*c));
        let (ph, py) = (176.0, high - 176.0 - 28.0);
        let cw = 560.0f32.min(p.w * 0.31);
        let pw = (p.w - cw - 40.0) * 0.5 - EDGE;
        // In the middle: how far apart they are, or when it is.
        let (bw, bh) = (212.0, 212.0);
        let (bx, by) = (mid - bw * 0.5, high * 0.33 - bh * 0.5);
        if sub != 2 {
            p.rect(bx, by, bw, bh, LIME, 1.0);
            let d = closet::apart(&l.wears(two[0], worn[0]).paint, &l.wears(two[1], worn[1]).paint);
            if sub == 1 && d < APART {
                p.rect(bx, by, bw, bh, RED, 1.0);
                p.center(Face::Big, 62.0, "CLASH", mid, by + 78.0, INK);
                p.center(Face::Bold, 12.0, "THEY LOOK ALIKE", mid, by + 146.0, INK);
            } else if sub == 1 {
                p.center(Face::Big, 62.0, "CLEAR", mid, by + 78.0, INK);
                p.center(Face::Bold, 12.0, "EASY TO TELL APART", mid, by + 146.0, INK);
            } else {
                p.center(Face::Big, 104.0, "VS", mid, by + 80.0, INK);
                p.center(Face::Bold, 14.0, &week_name(g.week), mid, by + 154.0, INK);
                p.center(Face::Mono, 13.0, DAYS[g.day as usize % 7], mid, by + 178.0, INK);
            }
        } else {
            self.rules(p, l, ours.is_some(), py - 30.0);
        }
        // Either team: its plate, or what it can wear.
        let o = l.odds(two[0], two[1]);
        for (i, c) in two.into_iter().enumerate() {
            let x = if i == 0 { EDGE } else { p.w - EDGE - pw };
            if sub == 1 {
                self.closet(p, l, i as u8, c, worn[i], [x, py, pw, ph]);
                continue;
            }
            p.panel(x, py, pw, ph);
            p.rect(if i == 0 { x } else { x + pw - 16.0 }, py, 16.0, ph, color(c), 1.0);
            let (tx, room) = (x + if i == 0 { 44.0 } else { 28.0 }, pw - 72.0);
            let r = l.record(c);
            p.t(Face::Mono, 13.0, &format!("{} / {}", CLUBS[c as usize].town, ["HOME", "AWAY"][i]), tx, py + 28.0, DIM);
            p.fit(Face::Big, 66.0, name(c), tx, py + 84.0, room - 130.0, BONE);
            p.t(Face::Bold, 14.0, &format!("{} / {}", r.text(), stands(l, c)), tx, py + 144.0, BONE);
            let much = (100.0 * if i == 0 { o.home } else { 1.0 - o.home }).round();
            p.right(Face::Big, 54.0, &format!("{much:.0}%"), tx + room, py + 86.0, if much >= 50.0 { LIME } else { DIM });
            p.right(Face::Mono, 12.0, "ODDS", tx + room, py + 28.0, DIM);
            p.right(Face::Mono, 12.0, &format!("WEARS {}", WEARS[worn[i] as usize]), tx + room, py + 144.0, DIM);
            if ours == Some(c) {
                let (w, h) = (110.0, 34.0);
                p.rect(if i == 0 { x } else { x + pw - w }, py - h, w, h, LIME, 1.0);
                p.center(Face::Wide, 13.0, "YOURS", if i == 0 { x + w * 0.5 } else { x + pw - w * 0.5 }, py - h * 0.5, INK);
            }
        }
        // And what to do next.
        let x = mid - cw * 0.5;
        p.button(Do::Watch(id), "KICK OFF", x, py, cw, 68.0, true);
        let one = (cw - 16.0) / 3.0;
        for (i, word) in ["UNIFORMS", "GAME RULES", "LINEUPS"].into_iter().enumerate() {
            let own = sub as usize == i + 1;
            p.button(Do::Sub(if own { 0 } else { i as u8 + 1 }), if own { "DONE" } else { word }, x + i as f32 * (one + 8.0), py + 76.0, one, 46.0, false);
            if own {
                p.frame(x + i as f32 * (one + 8.0), py + 76.0, one, 46.0, 2.0, LIME);
            }
        }
        let half = (cw - 8.0) * 0.5;
        p.button(Do::Sim(id), "QUICK SIM", x, py + 130.0, half, 46.0, false);
        p.button(Do::Back, "BACK", x + half + 8.0, py + 130.0, half, 46.0, false);
        self.foot(p, keys, &[]);
    }

    /// The four uniforms of a side, side by side.
    fn closet(&mut self, p: &mut P, l: &League, side: u8, c: u8, own: u8, [x, y, w, h]: [f32; 4]) {
        p.rect(x, y - 36.0, w, 36.0, INK, 1.0);
        p.rect(x, y - 36.0, 6.0, 36.0, color(c), 1.0);
        p.fit(Face::Wide, 14.0, name(c), x + 20.0, y - 18.0, w - 40.0, BONE);
        let n = WEARS.len();
        let one = (w + 8.0) / n as f32 - 8.0;
        for (i, word) in WEARS.iter().enumerate() {
            let kit = l.wears(c, i as u8);
            let (q, cx) = (kit.paint, x + i as f32 * (one + 8.0));
            let lit = p.place(Do::Wear(side, i as u8), cx, y, one, h);
            let it = own as usize == i;
            p.rect(cx, y, one, h, if lit { LIME } else if it { BONE } else { PANEL }, 1.0);
            // A chest in it: the base, its stripes, the number.
            let (sx, sy, sw, sh) = (cx + 8.0, y + 8.0, one - 16.0, h - 50.0);
            p.rect(sx, sy, sw, sh, q.base, 1.0);
            p.rect(sx, sy, sw, 14.0, q.second, 1.0);
            p.rect(sx, sy + sh - 18.0, sw, 12.0, q.second, 1.0);
            p.rect(sx, sy + sh - 6.0, sw, 6.0, q.third, 1.0);
            let number = l.men(c).max_by_key(|m| (m.captain, worth(l, m), m.uid)).map_or(1, |m| m.number).to_string();
            for (dx, dy) in [(-2.5, 0.0), (2.5, 0.0), (0.0, -2.5), (0.0, 2.5)] {
                p.center(Face::Big, 58.0, &number, sx + sw * 0.5 + dx, sy + sh * 0.5 + dy, q.edge);
            }
            p.center(Face::Big, 58.0, &number, sx + sw * 0.5, sy + sh * 0.5, q.number);
            let ink: C = if lit || it { INK } else { BONE };
            p.center(Face::Bold, 12.0f32.min(one / 9.0), word, cx + one * 0.5, y + h - 21.0, ink);
        }
    }

    /// By which rules it is played: those for everybody, and those for the team somebody runs, if it is one of them.
    fn rules(&mut self, p: &mut P, l: &League, ours: bool, bottom: f32) {
        let w = 1240.0f32.min(p.w - 2.0 * EDGE);
        let (x, one) = ((p.w - w) * 0.5, 62.0);
        let both = lines(&l.rule, l.rules.minutes, ours && l.rule.hands == PLAYS);
        let h = 96.0 + 2.0 * 44.0 + 6.0 * one;
        let y = ((bottom - h) * 0.5).max(16.0);
        p.rect(x, y, w, h, INK, 1.0);
        p.frame(x, y, w, h, 1.4, LINE);
        p.t(Face::Big, 40.0, "GAME RULES", x + 28.0, y + 42.0, BONE);
        let mut at = y + 84.0;
        for (i, list) in both.into_iter().enumerate() {
            p.head(["THE GAME", "YOUR TEAM"][i], x + 28.0, at + 14.0, w - 56.0);
            at += 40.0;
            // (Nobody controls a team they don't run.)
            let shut = i == 1 && !ours;
            for (j, r) in list.into_iter().enumerate() {
                let m = at + one * 0.5 - 4.0;
                if shut && j == 0 {
                    p.t(Face::Bold, 15.0, "YOU RUN NEITHER OF THESE TWO.", x + 28.0, m - 9.0, BONE);
                    p.t(Face::Mono, 12.0, "THEIR COACHES CALL THE PLAYS, CHANGE THE PLAYERS AND TAKE THE TIME OUTS.", x + 28.0, m + 13.0, DIM);
                }
                if !shut {
                    p.t(Face::Bold, 15.0, r.what, x + 28.0, m - 9.0, BONE);
                    p.t(Face::Mono, 11.0, r.says, x + 28.0, m + 12.0, DIM);
                    // (What only a person could do isn't there to choose where nobody does.)
                    let held = i == 1 && j > 0 && l.rule.hands == NEVER;
                    let (rx, rw) = (x + w * 0.44, w * 0.56 - 28.0);
                    let n = r.list.len() as f32;
                    let cw = (rw + 6.0) / n - 6.0;
                    for (q, (word, v)) in r.list.iter().enumerate() {
                        let cx = rx + q as f32 * (cw + 6.0);
                        let it = *v == r.own;
                        let lit = !held && p.place(Do::Rule(r.k, *v), cx, at, cw, one - 12.0);
                        p.rect(cx, at, cw, one - 12.0, if lit { LIME } else if it { BONE } else { PANEL }, if held && !it { 0.4 } else { 1.0 });
                        p.fit(Face::Bold, 13.0, word, cx + (cw - p.wide(Face::Bold, 13.0, word).min(cw - 12.0)) * 0.5, at + one * 0.5 - 6.0, cw - 12.0, if lit || it { INK } else if held { DIM } else { BONE });
                    }
                }
                at += one;
            }
        }
    }

    /// Who the two are, how they have done, who starts for them and who is worth an eye.
    fn lineups(&mut self, p: &mut P, l: &League, id: u32, keys: bool) {
        let (x, w) = (EDGE, p.w - 2.0 * EDGE);
        let Some(g) = l.game(id).filter(|g| g.played.is_none()) else {
            p.t(Face::Mono, 14.0, "THAT ONE IS OVER.", x, 80.0, DIM);
            return self.foot(p, keys, &[]);
        };
        let two = g.clubs();
        let (top, h) = (26.0, 196.0);
        let mid = x + w * 0.5;
        // The two of them.
        for (i, c) in two.into_iter().enumerate() {
            let cx = if i == 0 { x } else { mid };
            p.rect(cx, top, w * 0.5, h, color(c), 1.0);
            p.rect(cx, top + h - 8.0, w * 0.5, 8.0, second(c), 1.0);
            let ink = on(color(c));
            p.logo(c, if i == 0 { x + 112.0 } else { x + w - 112.0 }, top + h * 0.48, 168.0);
            let r = l.record(c);
            let run = if r.streak.abs() > 1 { format!(" / {} {}", if r.streak > 0 { "WON" } else { "LOST" }, r.streak.abs()) } else { String::new() };
            let say = format!("{} / {}{run}", r.text(), stands(l, c));
            let what = format!("{} / {}", CLUBS[c as usize].town, if i == 0 { "HOME" } else { "AWAY" });
            if i == 0 {
                p.t(Face::Mono, 13.0, &what, x + 222.0, top + 46.0, ink);
                p.t(Face::Big, 60.0, name(c), x + 222.0, top + 96.0, ink);
                p.t(Face::Bold, 14.0, &say, x + 222.0, top + 148.0, ink);
            } else {
                p.right(Face::Mono, 13.0, &what, x + w - 222.0, top + 46.0, ink);
                p.right(Face::Big, 60.0, name(c), x + w - 222.0, top + 96.0, ink);
                p.right(Face::Bold, 14.0, &say, x + w - 222.0, top + 148.0, ink);
            }
        }
        p.rect(mid - 92.0, top + 38.0, 184.0, h - 84.0, INK, 1.0);
        p.center(Face::Big, 44.0, "VS", mid, top + 78.0, LIME);
        p.center(Face::Mono, 11.0, &format!("{} / {}", week_name(g.week), &DAYS[g.day as usize % 7][..3]), mid, top + 122.0, BONE);
        // Who starts, on either side; in the middle what there is to compare.
        let y = top + h + 26.0;
        let bottom = p.h - 76.0;
        let cw = (w * 0.27).min(520.0);
        let side = (w - 2.0 * cw - 56.0).max(300.0);
        for (i, c) in two.into_iter().enumerate() {
            self.starters(p, l, c, if i == 0 { x } else { x + w - cw }, y, cw, bottom);
        }
        let mx = x + cw + 28.0;
        self.compares(p, l, two, mx, y, side, bottom - 74.0);
        let one = (side - 24.0) / 4.0;
        p.button(Do::Watch(id), "KICK OFF", mx, bottom - 54.0, 2.0 * one, 54.0, true);
        p.button(Do::Sim(id), "QUICK SIM", mx + 2.0 * one + 12.0, bottom - 54.0, one, 54.0, false);
        p.button(Do::Sub(0), "BACK", mx + 3.0 * one + 24.0, bottom - 54.0, one, 54.0, false);
        self.foot(p, keys, &[]);
        self.small_window(p, l);
    }

    #[allow(clippy::too_many_arguments)]
    fn starters(&mut self, p: &mut P, l: &League, c: u8, x: f32, y: f32, w: f32, bottom: f32) {
        // Three to watch, as they are.
        let sheet: Vec<Uid> = l.club(c).sheet.iter().take(STARTS).copied().collect();
        let best = |ours: &dyn Fn(Pos) -> bool| sheet.iter().copied().filter(|u| ours(l.p(*u).pos)).max_by_key(|u| worth(l, l.p(*u)));
        let three = [best(&|q| q == Pos::Passer), best(&|q| q.attacks() && q != Pos::Passer), best(&|q| !q.attacks() && !matches!(q, Pos::Kicker | Pos::Punter))];
        let fw = (w - 20.0) / 3.0;
        let fh = (fw * 0.92).min((bottom - y) * 0.24);
        for (i, u) in three.into_iter().flatten().enumerate() {
            let fx = x + i as f32 * (fw + 10.0);
            let q = l.p(u);
            let lit = p.place(Do::Open(Page::Person(u)), fx, y, fw, fh + 44.0);
            p.rect(fx, y, fw, fh + 44.0, if lit { LIME } else { PANEL }, 1.0);
            self.face(p, l, u, crate::pilot::GOOD, [fx, y, fw, fh]);
            p.rect(fx, y + fh, fw, 4.0, color(c), 1.0);
            let ink = if lit { INK } else { BONE };
            p.fit(Face::Bold, 12.0, &q.brief(), fx + 8.0, y + fh + 17.0, fw - 16.0, ink);
            p.t(Face::Mono, 10.0, q.pos.short(), fx + 8.0, y + fh + 34.0, if lit { INK } else { DIM });
            p.right(Face::Big, 18.0, &worth(l, q).to_string(), fx + fw - 8.0, y + fh + 32.0, ink);
        }
        let y = y + fh + 74.0;
        p.head("THEY START", x, y, w);
        // The attack on the left, the defense on the right, the kickers below.
        let (mut a, d): (Vec<Uid>, Vec<Uid>) = sheet.iter().copied().filter(|u| !matches!(l.p(*u).pos, Pos::Kicker | Pos::Punter)).partition(|u| l.p(*u).pos.attacks());
        let mut d = d;
        for list in [&mut a, &mut d] {
            list.sort_by_key(|u| l.p(*u).pos as u32);
        }
        a.extend(sheet.iter().copied().filter(|u| l.p(*u).pos == Pos::Kicker));
        d.extend(sheet.iter().copied().filter(|u| l.p(*u).pos == Pos::Punter));
        let most = a.len().max(d.len()).max(1);
        let one = ((bottom - y - 22.0) / most as f32).min(34.0);
        let hw = (w - 12.0) * 0.5;
        for (k, list) in [a, d].into_iter().enumerate() {
            let lx = x + k as f32 * (hw + 12.0);
            for (i, u) in list.into_iter().enumerate() {
                let q = l.p(u);
                let yy = y + 20.0 + i as f32 * one;
                let lit = p.row(Do::Open(Page::Person(u)), lx, yy, hw, one - 3.0, i % 2 == 0);
                let m = yy + (one - 3.0) * 0.5;
                let (ink, dim) = if lit { (INK, INK) } else { (BONE, DIM) };
                p.t(Face::Mono, 10.0, q.pos.short(), lx + 8.0, m, dim);
                p.fit(Face::Bold, 12.0, &q.brief(), lx + 46.0, m, hw - 82.0, if q.hurt().is_some_and(|h| h.1 > margins::wear::SEVERE) && !lit { RED } else { ink });
                p.right(Face::Bold, 12.0, &worth(l, q).to_string(), lx + hw - 8.0, m, dim);
            }
        }
    }

    #[allow(clippy::too_many_arguments)]
    fn compares(&self, p: &mut P, l: &League, two: [u8; 2], x: f32, y: f32, w: f32, bottom: f32) {
        let o = l.odds(two[0], two[1]);
        p.head("ODDS", x, y + 6.0, w);
        p.t(Face::Big, 40.0, &format!("{:.0}%", o.home * 100.0), x, y + 50.0, if o.home >= 0.5 { LIME } else { BONE });
        p.right(Face::Big, 40.0, &format!("{:.0}%", 100.0 - (o.home * 100.0).round()), x + w, y + 50.0, if o.home < 0.5 { LIME } else { BONE });
        p.rect(x, y + 80.0, w * o.home - 2.0, 12.0, color(two[0]), 1.0);
        p.rect(x + w * o.home + 2.0, y + 80.0, w * (1.0 - o.home) - 2.0, 12.0, color(two[1]), 1.0);
        // The season in numbers. (The less, the better: against, and lost.)
        let mut y = y + 128.0;
        p.head("PER GAME", x, y, w);
        y += 24.0;
        let m = two.map(|c| means(l, c));
        for (k, word) in ["POINTS", "POINTS AGAINST", "PASSING YARDS", "RUSHING YARDS", "TURNOVERS"].into_iter().enumerate() {
            if y + 44.0 > bottom {
                return;
            }
            let (a, b) = (m[0][k], m[1][k]);
            let less = k == 1 || k == 4;
            let digits = if k >= 4 { 1 } else { 0 };
            let better = |a: f32, b: f32| if (a < b) == less && a != b { LIME } else { BONE };
            p.t(Face::Big, 22.0, &format!("{a:.digits$}"), x, y + 12.0, better(a, b));
            p.right(Face::Big, 22.0, &format!("{b:.digits$}"), x + w, y + 12.0, better(b, a));
            p.center(Face::Mono, 11.0, word, x + w * 0.5, y + 12.0, DIM);
            let s = if a + b > 0.0 { (a / (a + b)).clamp(0.03, 0.97) } else { 0.5 };
            p.rect(x, y + 28.0, w * s - 2.0, 6.0, color(two[0]), 1.0);
            p.rect(x + w * s + 2.0, y + 28.0, w * (1.0 - s) - 2.0, 6.0, color(two[1]), 1.0);
            y += 48.0;
        }
        // When they met before.
        if y + 70.0 > bottom {
            return;
        }
        y += 12.0;
        p.head("WHEN THEY MET", x, y, w);
        y += 18.0;
        let mut met: Vec<(String, [u8; 2], [u32; 2])> = l.games.iter().rev().filter(|g| g.has(two[0]) && g.has(two[1])).filter_map(|g| g.played.as_ref().map(|q| (week_name(g.week), g.clubs(), q.score))).collect();
        met.extend(l.past.iter().rev().filter(|s| s.year < l.year).flat_map(|s| s.games.iter().rev().filter(|g| g.0.contains(&two[0]) && g.0.contains(&two[1])).map(|g| (format!("SEASON {} / {}", s.year, week_short(g.2)), g.0, g.1))));
        let none = met.is_empty();
        if none {
            p.t(Face::Mono, 12.0, "NEVER BEFORE.", x, y + 14.0, DIM);
        }
        // (Room is left for whoever is out.)
        for (when, c, s) in met.into_iter().take(3) {
            if y + 32.0 > bottom {
                break;
            }
            p.rect(x, y, w, 28.0, ROW, 0.5);
            p.t(Face::Mono, 11.0, &when, x + 10.0, y + 14.0, DIM);
            let won = (s[1] > s[0]) as usize;
            p.right(Face::Bold, 13.0, &format!("{} {} - {} {}", short(c[0]), s[0], s[1], short(c[1])), x + w - 26.0, y + 14.0, BONE);
            p.rect(x + w - 14.0, y + 6.0, 6.0, 16.0, color(c[won]), 1.0);
            y += 32.0;
        }
        y = if none { y + 28.0 } else { y } + 24.0;
        if y + 60.0 > bottom {
            return;
        }
        // Who can't: what is wrong with them.
        p.head("OUT HURT", x, y, w);
        y += 18.0;
        let half = (w - 12.0) * 0.5;
        for (i, c) in two.into_iter().enumerate() {
            let lx = x + i as f32 * (half + 12.0);
            let mut out: Vec<&Person> = l.club(c).men.iter().map(|u| l.p(*u)).filter(|q| !q.can_play()).collect();
            out.sort_by_cached_key(|q| std::cmp::Reverse(worth(l, q)));
            if out.is_empty() {
                p.t(Face::Mono, 12.0, "NOBODY", lx, y + 14.0, DIM);
            }
            for (j, q) in out.iter().enumerate() {
                let y = y + j as f32 * 30.0;
                if y + 28.0 > bottom {
                    break;
                }
                p.rect(lx, y, half, 27.0, ROW, 0.5);
                p.rect(lx, y, 4.0, 27.0, color(c), 1.0);
                p.t(Face::Mono, 10.0, q.pos.short(), lx + 14.0, y + 14.0, DIM);
                p.fit(Face::Bold, 12.0, &q.brief(), lx + 48.0, y + 14.0, half - 130.0, BONE);
                p.right(Face::Mono, 10.0, q.hurt().map_or("", |h| margins::wear::NAMES[h.0]), lx + half - 8.0, y + 14.0, RED);
            }
        }
    }
}
