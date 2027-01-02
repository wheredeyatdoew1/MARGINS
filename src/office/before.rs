//! Before a game: the two teams against each other, what they wear, by which rules it is played, and who starts. From here
//! it kicks off.

use crate::light::Hour;
use super::pages::{EDGE, P, color, name, second, short, worth};
use super::{Do, Office, Page};
use crate::kit::{BONE, C, DIM, Face, INK, LIT, LINE, PANEL, RED, ROW, on};
use crate::stand::{self, Bot, Man, Slot, key};
use crate::kit::Out;
use crate::versus::{self, Hero, Side};
use margins::crew::Suit;
use margins::decor;
use margins::forge::{HIP, PROUD, Pose, STAND};
use margins::league::closet::{self, ANYTIME, APART, EVERY, LARGE, NEVER, NONE, PLAYS, Rule, WEARS, YOURS};
use russet_render::inset::Inset;
use russet_render::{Renderer, UiShape};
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

/// Marks the shape of the picture with the first of the two teams, until it has a number; the second's is one less.
pub const BOTH_: u32 = 997;
/// How high the bar with the keys is.
const FOOT: f32 = 52.0;

#[derive(Default)]
struct Rival {
    hero: Hero,
    color: C,
    wall: Slot<()>,
    bot: Slot<Bot>,
    man: Slot<(Man, Pose)>,
}

/// The two teams of a game, each with its best player, in what they wear that day ([`crate::versus`]).
#[derive(Default)]
pub struct Rivals {
    sides: [Rival; 2],
    of: Option<u32>,
    clock: f32,
    /// Since both of them are there.
    since: f32,
    loads: Option<f32>,
    done: f32,
    /// The pictures of this frame ([`BOTH_`]).
    pub made: [Option<Inset>; 2],
}

impl Rivals {
    pub fn leaves(&mut self) {
        (self.of, self.loads, self.since) = (None, None, 0.0);
    }

    pub fn shows(&mut self, l: &League, id: u32) {
        let Some(g) = l.game(id) else { return };
        if self.of != Some(id) {
            (self.of, self.loads, self.done, self.since) = (Some(id), Some(0.0), 0.0, 0.0);
        }
        for (i, ((s, c), set)) in self.sides.iter_mut().zip(g.clubs()).zip(l.worn(g)).enumerate() {
            // (The colours their pages have, too.)
            let own = color(c);
            s.color = own;
            s.wall.ask(key((c, i, own, short(c), &l.club(c).brand.sign)), move || (decor::fade(c as usize, own, i == 0), ()));
            let Some(q) = best(l, c) else { continue };
            s.hero = Hero::of(q, l.eyes(q));
            let kit = l.wears(c, set);
            let (paint, suit, spec, tag, look, temper) = (kit.paint.on(q.skeleton()), kit.suit(), q.spec, q.tag(), q.look, q.temper);
            let worn = stand::steps(&q.worn);
            s.bot.ask(key((spec, &tag, paint, worn)), move || stand::bot_worn(spec, &paint, tag, 0.0022, worn));
            s.man.ask(key((look, suit, temper, c, margins::brand::turn())), move || {
                let (m, man) = stand::man(&look, &Suit(suit.0), temper, c as usize, &[0]);
                (m, (man, [HIP, STAND, PROUD, PROUD][temper as usize % 4]))
            });
        }
    }

    pub fn take(&mut self, r: &mut Renderer, all: bool) {
        for s in &mut self.sides {
            s.wall.take(r, all);
            s.bot.take(r, all);
            s.man.take(r, all);
        }
    }

    pub fn step(&mut self, dt: f32) {
        self.clock += dt;
        let n = self.sides.iter().flat_map(|s| [s.wall.there(), s.bot.there(), s.man.there()]).filter(|x| *x).count();
        match &mut self.loads {
            Some(t) => {
                let to = 0.06 + 0.94 * n as f32 / 6.0;
                self.done += (to - self.done) * (1.0 - (-16.0 * dt).exp());
                *t = if n == 6 { *t + dt } else { (*t + dt).min(super::bay::LEAST) };
                if n == 6 && *t > super::bay::LEAST + super::bay::GOES {
                    self.loads = None;
                }
            }
            None => self.since += dt,
        }
    }

    /// Both halves of a page this large; what is said of the two goes over them.
    fn draw(&mut self, out: &mut Out, w: f32, h: f32, u: f32) -> Out {
        let half = (w * 0.5).round();
        let mut over = Vec::new();
        for (k, s) in self.sides.iter().enumerate() {
            let side = Side { k, since: self.since, out: 0.0, clock: self.clock };
            let (x, wide) = if k == 0 { (0.0, half) } else { (half, w - half) };
            let man = s.man.get();
            let (i, spot) = versus::half(side, [wide, h], s.color, s.wall.get().map(|x| x.0), s.bot.get().zip(man).map(|((m, b), (_, p))| (m, b, &p.1)), man.map(|(m, p)| (m, &p.0)));
            self.made[k] = Some(i);
            out.push(UiShape { picture: BOTH_ - k as u32, ..UiShape::panel(x, 0.0, wide, h, 0.0, [255; 4]) });
            versus::tag(&mut over, side, &s.hero, s.color, spot.map(|p| [p[0] + x, p[1]]), versus::corner(k, (w, h), u), u);
        }
        versus::floor(out, w, h);
        over
    }
}

/// The best a club has who can go out: whoever is worth the most where they play.
fn best(l: &League, c: u8) -> Option<&Person> {
    l.men(c).filter(|q| !matches!(q.pos, Pos::Kicker | Pos::Punter)).max_by_key(|q| (q.can_play(), worth(l, q), q.uid))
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
fn lines(r: &Rule, league: u32, plays: bool, hour: Hour) -> [Vec<Line>; 2] {
    let line = |what, says, k, list: &[(&str, u8)], own| Line { what, says, k, list: list.iter().map(|x| (x.0.to_string(), x.1)).collect(), own };
    let long = r.long(league);
    let mut all: Vec<u32> = LONG.to_vec();
    if !all.contains(&long) {
        all.push(long);
        all.sort();
    }
    let view = if r.view > 0 { r.view } else if plays { 1 } else { 2 };
    [
        vec![
            line("CLOCK", ["THE NEXT PLAY STARTS RIGHT AWAY", "THE CLOCK SKIPS AHEAD BETWEEN PLAYS", "A REAL 40 SECOND PLAY CLOCK"][r.pace as usize % 3], 7, &[("FAST", 0), ("BROADCAST", 1), ("FULL", 2)], r.pace),
            Line { what: "QUARTERS", says: "MINUTES PER QUARTER", k: 0, list: all.iter().map(|m| (m.to_string(), *m as u8)).collect(), own: long as u8 },
            line("REPLAYS", "WHICH PLAYS GET A REPLAY", 1, &[("EVERY PLAY", EVERY), ("BIG PLAYS", LARGE), ("NONE", NONE)], r.replays),
            line("CAMERA", "PRESS C TO CHANGE IT DURING THE GAME", 2, &[("BROADCAST", 2), ("SIDELINE", 3), ("BEHIND", 1), ("FIRST PERSON", 4)], view),
            line("KICKOFF", "DAY, DUSK OR NIGHT GAME", 6, &[("DAY", 1), ("DUSK", 2), ("NIGHT", 3)], hour as u8 + 1),
        ],
        vec![
            line("WHO CONTROLS THE TEAM", "PRESS I TO SWITCH DURING THE GAME", 3, &[("YOU", PLAYS), ("AI OR YOU", ANYTIME), ("ONLY AI", NEVER)], r.hands),
            line("SUBSTITUTIONS", "INJURED PLAYERS ALWAYS COME OUT", 4, &[("COACHES", closet::COACHES), ("YOU", YOURS)], if r.hands == NEVER { closet::COACHES } else { r.subs }),
            line("TIME OUTS", "COACHES SAVE THEM FOR THE END OF A HALF", 5, &[("COACHES", closet::COACHES), ("YOU", YOURS)], if r.hands == NEVER { closet::COACHES } else { r.outs }),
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
                // (When it is on by itself.)
                let own = if l.is_live() { Hour::at((l.kicks_at(id) / 3600.0) as f32) } else { Hour::of(id) };
                let (plays, r) = (l.rule.hands == PLAYS && l.you.is_some_and(|c| l.game(id).is_some_and(|g| g.has(c))), &mut l.rule);
                match k {
                    0 => r.minutes = if v as u32 == margins::pace::fits(r.pace as u32, l.rules.minutes) { 0 } else { v as u32 },
                    // (The quarters are as long as goes with it.)
                    7 => (r.pace, r.minutes) = (v, 0),
                    1 => r.replays = v,
                    2 => r.view = if v == if plays { 1 } else { 2 } { 0 } else { v },
                    3 => r.hands = v,
                    4 => r.subs = v,
                    6 => r.time = if v == own as u8 + 1 { 0 } else { v },
                    _ => r.outs = v,
                }
            }
            _ => {}
        }
        self.touched();
    }

    pub(super) fn before_it(&mut self, p: &mut P, l: &League, id: u32, keys: bool) {
        if l.game(id).is_none_or(|g| g.played.is_some()) {
            p.t(Face::Mono, 14.0, "THIS GAME IS OVER.", EDGE, 80.0, DIM);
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

    /// The two teams against each other, and between them what there is to do about it.
    fn the_two(&mut self, p: &mut P, l: &League, id: u32, keys: bool) {
        let Some(g) = l.game(id) else { return };
        let (two, sub) = (g.clubs(), self.sub());
        let worn = l.worn(g);
        let high = p.h - FOOT;
        let k = p.k;
        let (w, h) = ((p.w * k).round(), (high * k).round());
        let over = self.rivals.draw(p.out, w, h, k);
        let since = self.rivals.since;
        let mid = p.w * 0.5;
        let ours = l.you.filter(|c| g.has(*c));
        // Whose they are, and how they have done.
        let o = l.odds(two[0], two[1]);
        for (i, c) in two.into_iter().enumerate() {
            let much = (100.0 * if i == 0 { o.home } else { 1.0 - o.home }).round();
            let yours = if ours == Some(c) { " / YOURS" } else { "" };
            versus::title(p.out, i, w, k, name(c), &format!("{} / {}{yours}", CLUBS[c as usize].town, ["HOME", "AWAY"][i]), &format!("{} / {} / {much:.0}% TO WIN", l.record(c).text(), stands(l, c)), since);
        }
        // The middle, from below: the way back, what there is to look at, and on with it.
        let cw = 344.0;
        let x = mid - cw * 0.5;
        let half = (cw - 8.0) * 0.5;
        let y = high - 30.0;
        let top = y - 46.0 - 8.0 - 3.0 * 50.0 - 84.0;
        let hour = Hour::at(crate::light::kickoff(l, id));
        if sub == 0 {
            p.out.extend(over);
        }
        let vs = high * 0.33;
        if sub != 2 {
            versus::between(p.out, w, (top - 92.0) * k, vs * k, k, since);
            p.center(Face::Bold, 17.0, &week_name(g.week), mid, top - 62.0, LIT);
            p.center(Face::Mono, 14.0, &format!("{} / {}{}", DAYS[g.day as usize % 7], hour.name(), l.channel_of(g).map_or(String::new(), |c| format!(" / ON {}", c.name))), mid, top - 36.0, BONE);
        } else {
            self.rules(p, l, ours.is_some(), hour, top - 10.0);
        }
        if sub == 1 {
            // (Whether they can be told apart.)
            let d = closet::apart(&l.wears(two[0], worn[0]).paint, &l.wears(two[1], worn[1]).paint);
            let (word, says, c) = if d < APART { ("CLASH", "COLORS ARE TOO SIMILAR", RED) } else { ("CLEAR", "COLORS ARE EASY TO TELL APART", LIT) };
            p.rect(mid - 110.0, 36.0, 220.0, 84.0, INK, 1.0);
            p.frame(mid - 110.0, 36.0, 220.0, 84.0, 2.0, c);
            p.center(Face::Big, 40.0, word, mid, 68.0, c);
            p.center(Face::Bold, 11.0, says, mid, 102.0, BONE);
            let ph = 176.0;
            let pw = (p.w - cw - 40.0) * 0.5 - EDGE;
            for (i, c) in two.into_iter().enumerate() {
                self.closet(p, l, i as u8, c, worn[i], [if i == 0 { EDGE } else { p.w - EDGE - pw }, y - ph, pw, ph]);
            }
        }
        p.button(Do::Watch(id), "", x, top, cw, 76.0, true);
        let word = if !l.is_live() { "KICK OFF".into() } else if l.on_air(id).is_some() { "WATCH LIVE".into() } else { format!("KICKOFF IN {}", super::live::until(l.begins_in(id).unwrap_or(0.0))) };
        p.center(Face::Big, (46.0 * (cw - 40.0) / p.wide(Face::Big, 46.0, &word)).min(46.0), &word, mid, top + 38.0, INK);
        for (i, word) in ["UNIFORMS", "GAME RULES", "LINEUPS"].into_iter().enumerate() {
            let own = sub as usize == i + 1;
            let y = top + 84.0 + i as f32 * 50.0;
            p.button(Do::Sub(if own { 0 } else { i as u8 + 1 }), if own { "DONE" } else { word }, x, y, cw, 44.0, false);
            if own {
                p.frame(x, y, cw, 44.0, 2.0, LIT);
            }
        }
        if l.is_live() {
            p.button(Do::Back, "BACK", x, y - 46.0, cw, 46.0, false);
        } else {
            p.button(Do::Sim(id), "QUICK SIM", x, y - 46.0, half, 46.0, false);
            p.button(Do::Back, "BACK", x + half + 8.0, y - 46.0, half, 46.0, false);
        }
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
            p.rect(cx, y, one, h, if lit { LIT } else if it { BONE } else { PANEL }, 1.0);
            // A chest in it: the base, its stripes, the number.
            let (sx, sy, sw, sh) = (cx + 8.0, y + 8.0, one - 16.0, h - 50.0);
            p.rect(sx, sy, sw, sh, q.base, 1.0);
            p.rect(sx, sy, sw, 14.0, q.second, 1.0);
            p.rect(sx, sy + sh - 18.0, sw, 12.0, q.second, 1.0);
            p.rect(sx, sy + sh - 6.0, sw, 6.0, q.third, 1.0);
            let number = best(l, c).map_or(1, |m| m.number).to_string();
            for (dx, dy) in [(-2.5, 0.0), (2.5, 0.0), (0.0, -2.5), (0.0, 2.5)] {
                p.center(Face::Big, 58.0, &number, sx + sw * 0.5 + dx, sy + sh * 0.5 + dy, q.edge);
            }
            p.center(Face::Big, 58.0, &number, sx + sw * 0.5, sy + sh * 0.5, q.number);
            let ink: C = if lit || it { INK } else { BONE };
            p.center(Face::Bold, 12.0f32.min(one / 9.0), word, cx + one * 0.5, y + h - 21.0, ink);
        }
    }

    /// By which rules it is played: those for everybody, and those for the team somebody runs, if it is one of them.
    fn rules(&mut self, p: &mut P, l: &League, ours: bool, hour: Hour, bottom: f32) {
        let w = 1240.0f32.min(p.w - 2.0 * EDGE);
        let (x, one) = ((p.w - w) * 0.5, 56.0);
        let both = lines(&l.rule, l.rules.minutes, ours && l.rule.hands == PLAYS, hour);
        let h = 96.0 + 2.0 * 44.0 + 8.0 * one;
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
                    p.t(Face::Bold, 15.0, "YOU DON'T CONTROL EITHER TEAM.", x + 28.0, m - 9.0, BONE);
                    p.t(Face::Mono, 12.0, "THE COACHES HANDLE PLAYS, SUBSTITUTIONS AND TIME OUTS.", x + 28.0, m + 13.0, DIM);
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
                        p.rect(cx, at, cw, one - 12.0, if lit { LIT } else if it { BONE } else { PANEL }, if held && !it { 0.4 } else { 1.0 });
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
            p.t(Face::Mono, 14.0, "THIS GAME IS OVER.", x, 80.0, DIM);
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
        p.center(Face::Big, 44.0, "VS", mid, top + 78.0, LIT);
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
        p.button(Do::Watch(id), if l.is_live() { "WATCH LIVE" } else { "KICK OFF" }, mx, bottom - 54.0, 2.0 * one, 54.0, true);
        if !l.is_live() {
            p.button(Do::Sim(id), "QUICK SIM", mx + 2.0 * one + 12.0, bottom - 54.0, one, 54.0, false);
        }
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
            p.rect(fx, y, fw, fh + 44.0, if lit { LIT } else { PANEL }, 1.0);
            self.face(p, l, u, crate::pilot::GOOD, [fx, y, fw, fh]);
            p.rect(fx, y + fh, fw, 4.0, color(c), 1.0);
            let ink = if lit { INK } else { BONE };
            p.fit(Face::Bold, 12.0, &q.brief(), fx + 8.0, y + fh + 17.0, fw - 16.0, ink);
            p.t(Face::Mono, 10.0, q.pos.short(), fx + 8.0, y + fh + 34.0, if lit { INK } else { DIM });
            p.right(Face::Big, 18.0, &worth(l, q).to_string(), fx + fw - 8.0, y + fh + 32.0, ink);
        }
        let y = y + fh + 74.0;
        p.head("STARTERS", x, y, w);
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
        p.t(Face::Big, 40.0, &format!("{:.0}%", o.home * 100.0), x, y + 50.0, if o.home >= 0.5 { LIT } else { BONE });
        p.right(Face::Big, 40.0, &format!("{:.0}%", 100.0 - (o.home * 100.0).round()), x + w, y + 50.0, if o.home < 0.5 { LIT } else { BONE });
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
            let better = |a: f32, b: f32| if (a < b) == less && a != b { LIT } else { BONE };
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
        p.head("PREVIOUS GAMES", x, y, w);
        y += 18.0;
        let mut met: Vec<(String, [u8; 2], [u32; 2])> = l.games.iter().rev().filter(|g| g.has(two[0]) && g.has(two[1])).filter_map(|g| g.played.as_ref().map(|q| (week_name(g.week), g.clubs(), q.score))).collect();
        met.extend(l.past.iter().rev().filter(|s| s.year < l.year).flat_map(|s| s.games.iter().rev().filter(|g| g.0.contains(&two[0]) && g.0.contains(&two[1])).map(|g| (format!("SEASON {} / {}", s.year, week_short(g.2)), g.0, g.1))));
        let none = met.is_empty();
        if none {
            p.t(Face::Mono, 12.0, "THEY HAVE NEVER PLAYED EACH OTHER.", x, y + 14.0, DIM);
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
