//! Somebody's own page: who they are, what they can do, how they feel, their notebook; and how they and their agon unit
//! look. Behind it stands the garage ([`super::bay`]).

use super::pages::{P, color, name, short, tint, worth};
use super::shown::Choice;
use super::{Do, Event, Office, Page};
use crate::shelf::{Want, YAW};
use margins::crew::Suit;
use margins::league::fixture::Dressed;
use crate::kit::{BONE, C, DIM, Face, INK, LIT, LINE, PANEL, RED, ROW, see};
use russet_render::UiShape;
use margins::crew::{BEARDS, BROWS, BUILDS, CUTS, DIPS, DYE, EARS, EYE, EYES, FACES, FRECKLES, GEAR, HAIR, LASHES, LIPS, Look, MARKS, SHADOW, SKIN, TINT, WEAR};
use margins::crew::STANCES;
use margins::faces::{self, Own};
use margins::forge::{SLOTS, Spec};
use super::bay::Shows;
use margins::league::notebook;
use margins::league::people::{GROWTH, Line, MOODS, Person, TIERS, WIRED, rating, sure, tier};
use margins::league::{FREE, League, STEP};
use margins::traits::{self, *};
use margins::wear;

const TOP: f32 = 158.0;
const EDGE: f32 = 28.0;
const MENU: f32 = 252.0;
const SUBS: [&str; 7] = ["OVERVIEW", "RATINGS", "HEALTH", "PROGRESSION", "MOTIVATIONS", "NOTEBOOK", "STATS & CONTRACT"];

/// What of somebody is their robot's: these move the page over to it.
const BODY: [usize; 11] = [STRENGTH, SPEED, AGILITY, POWER, BLOCKING, RUSH, TACKLING, STAMINA, ARM_STAMINA, TOUGHNESS, KICK_POWER];

/// The tabs for a robot's parts, and for a pilot's looks. What colours they wear is their club's (`wardrobe`).
const UNIT: [&str; 9] = ["HEAD", "CORE", "SHOULDERS", "ARMS", "HIPS", "LEGS", "FEET", "SKELETON", "CELEBRATION"];
/// Which bones show each of its parts.
const BONES: [&[usize]; 7] = [&[2], &[0, 1], &[1, 3, 6], &[3, 4, 5], &[0, 9, 12], &[9, 10], &[11]];
const PILOT: [&str; 9] = ["IDENTITY", "BODY", "FACE", "HAIR", "EYES", "MAKEUP", "OUTFIT", "EXPRESSIONS", "SIGNATURE POSE"];
/// The last of each, which have pages of their own.
const PARTY: usize = 8;
const SKELETON: usize = 7;
pub(super) const MOODS_: usize = 7;
const POSE: usize = 8;
/// What of a face is changed there ([`Do::Slot`] from [`PIECE`] on), and what of it is chosen ([`Do::Part`] of these).
const PIECES: [&str; 5] = ["WHOLE FACE", "EYES", "BROWS", "MOUTH", "BLUSH & EFFECTS"];
const PIECE: u8 = 8;
const WHOLE: u8 = 64;
const LOOKS_: u8 = 65;
const FROWNS_: u8 = 66;
const MOUTHS_: u8 = 67;
const FLUSH_: u8 = 68;
const EXTRA_: u8 = 69;
const HELD_: u8 = 70;
const SHAKES_: u8 = 71;
const STANCE_: u8 = 72;
const PARTY_: u8 = 73;
const BONES_: u8 = 74;
/// Which of a tab's groups is open ([`Do::Slot`] from here on).
const GROUP: u8 = 16;

/// A choice about a pilot: what it is called, its names (or colours), and where it is kept.
struct Kind {
    what: &'static str,
    names: &'static [&'static str],
    inks: &'static [C],
    get: fn(&Look) -> u8,
    set: fn(&mut Look, u8),
}
const CHOICES: [Kind; 24] = [
    Kind { what: "BODY", names: &["type 1", "type 2"], inks: &[], get: |l| l.woman as u8, set: |l, v| l.woman = v == 1 },
    Kind { what: "BUILD", names: &BUILDS, inks: &[], get: |l| l.build, set: |l, v| l.build = v },
    Kind { what: "SKIN", names: &[], inks: &SKIN, get: |l| l.skin, set: |l, v| l.skin = v },
    Kind { what: "SHAPE", names: &FACES, inks: &[], get: |l| l.face, set: |l, v| l.face = v },
    Kind { what: "BROWS", names: &BROWS, inks: &[], get: |l| l.brow, set: |l, v| l.brow = v },
    Kind { what: "FRECKLES", names: &FRECKLES, inks: &[], get: |l| l.freckles, set: |l, v| l.freckles = v },
    Kind { what: "MARK", names: &MARKS, inks: &[], get: |l| l.mark, set: |l, v| l.mark = v },
    Kind { what: "CUT", names: &HAIR, inks: &[], get: |l| l.hair, set: |l, v| l.hair = v },
    Kind { what: "COLOR", names: &[], inks: &TINT, get: |l| l.tint, set: |l, v| l.tint = v },
    Kind { what: "DYED", names: &DIPS, inks: &[], get: |l| l.dip, set: |l, v| l.dip = v },
    Kind { what: "SECOND COLOR", names: &[], inks: &TINT, get: |l| l.second, set: |l, v| l.second = v },
    Kind { what: "SHAPE", names: &EYES, inks: &[], get: |l| l.eyes, set: |l, v| l.eyes = v },
    Kind { what: "COLOR", names: &[], inks: &EYE, get: |l| l.eye, set: |l, v| l.eye = v },
    Kind { what: "LASHES", names: &LASHES, inks: &[], get: |l| l.lash, set: |l, v| l.lash = v },
    Kind { what: "SHADOW", names: &SHADOW, inks: &[], get: |l| l.shadow, set: |l, v| l.shadow = v },
    Kind { what: "LIPS", names: &LIPS, inks: &[], get: |l| l.lips, set: |l, v| l.lips = v },
    Kind { what: "CUT", names: &CUTS, inks: &[], get: |l| l.cut, set: |l, v| l.cut = v },
    Kind { what: "ON THE HEAD", names: &GEAR, inks: &[], get: |l| l.gear, set: |l, v| l.gear = v },
    Kind { what: "GLASSES", names: &WEAR, inks: &[], get: |l| l.wear, set: |l, v| l.wear = v },
    Kind { what: "IN THE EARS", names: &EARS, inks: &[], get: |l| l.ears, set: |l, v| l.ears = v },
    Kind { what: "GLOVES", names: &["on", "off"], inks: &[], get: |l| l.bare as u8, set: |l, v| l.bare = v == 1 },
    // (These two belong to the ones above, and begin with what they come in.)
    Kind { what: "", names: &[], inks: &DYE, get: |l| l.metal, set: |l, v| l.metal = v },
    Kind { what: "", names: &[], inks: &DYE, get: |l| l.glove, set: |l, v| l.glove = v },
    Kind { what: "BEARD", names: &BEARDS, inks: &[], get: |l| l.beard, set: |l, v| l.beard = v },
];
/// Which of them each of the pilot's tabs has, in groups that are open one at a time; and what those are called.
const ON: [&[(&str, &[usize])]; 7] = [
    &[],
    &[("BODY", &[0, 1, 2])],
    &[("SHAPE & BROWS", &[3, 4]), ("BEARD", &[23]), ("FRECKLES & MARKS", &[5, 6])],
    &[("HAIR", &[7, 8, 9, 10])],
    &[("EYES", &[11, 12, 13])],
    &[("MAKEUP", &[14, 15])],
    &[("CLOTHES", &[16]), ("HEAD & GLASSES", &[17, 18]), ("EARS", &[19, 21]), ("GLOVES", &[20, 22])],
];
/// Those that can only be seen on all of somebody.
const WHOLE_BODY: [usize; 5] = [0, 1, 16, 20, 22];
/// Those that hair could hide: shown with theirs combed back.
const FACE_ONLY: [usize; 10] = [3, 4, 5, 6, 11, 13, 14, 15, 19, 23];
const OPEN: u8 = 16;

/// A face for a feeling, changed in one thing: from what they have by their temper, one thing after the other.
fn faced(look: &mut Look, temper: u32, mood: usize, s: u8, k: i8) {
    let f = &mut look.faces[mood];
    if s == WHOLE {
        *f = if k == 0 { Own::default() } else { Own::like(&faces::LIBRARY[k as usize - 1]) };
        return;
    }
    if f.on == 0 {
        *f = Own::like(&faces::set(temper)[mood]);
    }
    let k = k as u8;
    match s {
        LOOKS_ => f.eyes = k,
        FROWNS_ => f.brows = k,
        MOUTHS_ => f.mouth = k,
        FLUSH_ => f.flush = k,
        EXTRA_ => f.extra ^= 1 << (k & 7),
        HELD_ => f.held = k,
        _ => f.shake = k,
    }
}

/// Something of how anybody looks is chosen, a pilot or one of the staff: whether it was that.
pub(super) fn chosen(look: &mut Look, temper: u32, mood: usize, d: Do) -> bool {
    match d {
        Do::Reset => look.faces[mood] = Own::default(),
        Do::Part(s, k) if (WHOLE..=SHAKES_).contains(&s) => faced(look, temper, mood, s, k),
        Do::Part(s, k) if (32..32 + CHOICES.len() as u8).contains(&s) => (CHOICES[s as usize - 32].set)(look, k as u8),
        _ => return false,
    }
    true
}

fn height(inches: u32) -> String {
    format!("{}'{}\"", inches / 12, inches % 12)
}

/// What somebody is after this season: what, how far they are, and how far it is.
fn goals(q: &Person) -> Vec<(String, f32, f32)> {
    let s = &q.season;
    let k = 0.75 + 0.5 * ((q.overall() - 66.0) / 24.0).clamp(0.0, 1.0);
    let n = |x: f32| (x * k / 5.0).round().max(1.0) * 5.0;
    use margins::league::people::Pos::*;
    let starts = || ("GAMES FROM THE START".to_string(), q.days.iter().filter(|d| d.started && q.days.last().is_some_and(|l| l.year == d.year)).count() as f32, 10.0);
    let few = |x: f32| (x * k).round().max(1.0);
    match q.pos {
        Passer => vec![("PASSING YARDS".into(), s.pass as f32, n(2800.0)), ("THROWN FOR A SCORE".into(), s.pass_td as f32, n(30.0)), ("RATING OF 90 OR MORE".into(), rating(s), 90.0)],
        Runner => vec![("RUSHING YARDS".into(), s.rush as f32, n(650.0)), ("TOUCHDOWNS".into(), s.touchdowns() as f32, n(8.0)), ("CARRIES".into(), s.car as f32, n(150.0))],
        Receiver => vec![("RECEIVING YARDS".into(), s.recv as f32, n(800.0)), ("TOUCHDOWNS".into(), s.touchdowns() as f32, n(8.0)), ("CATCHES".into(), s.rec as f32, n(50.0))],
        Tight => vec![("RECEIVING YARDS".into(), s.recv as f32, n(500.0)), ("CATCHES".into(), s.rec as f32, n(35.0)), ("TOUCHDOWNS".into(), s.touchdowns() as f32, few(4.0))],
        Full | Tackle | Guard | Center => vec![starts(), ("NO FUMBLES".into(), if s.fum == 0 { 1.0 } else { 0.0 }, 1.0)],
        End | Nose | Outside => vec![("SACKS".into(), s.sacks as f32, few(if q.pos == Outside { 5.0 } else { 9.0 })), ("TACKLES".into(), s.tackles as f32, n(45.0)), starts()],
        Middle | Strong => vec![("TACKLES".into(), s.tackles as f32, n(80.0)), ("FORCED FUMBLES".into(), s.forced as f32, few(2.0)), starts()],
        Corner | Free => vec![("INTERCEPTIONS".into(), s.ints as f32, few(4.0)), ("BROKEN UP".into(), s.broke_up as f32, few(10.0)), ("TACKLES".into(), s.tackles as f32, n(35.0))],
        Kicker => vec![("FIELD GOALS".into(), s.goals[0] as f32, few(18.0)), ("LONGEST".into(), s.far as f32, 50.0), ("EXTRA POINTS".into(), s.points[0] as f32, n(30.0))],
        Punter => vec![("YARDS A PUNT".into(), s.punted as f32 / s.punts.max(1) as f32, 44.0), ("PUNTS".into(), s.punts as f32, n(30.0))],
    }
}

/// How well the scouts know somebody they may be off by so much about.
fn knows(off: f32) -> &'static str {
    match off {
        x if x < 2.2 => "THE SCOUTS KNOW THEM INSIDE OUT",
        x if x < 3.6 => "THE SCOUTS KNOW THEM WELL",
        x if x < 5.0 => "THE SCOUTS HAVE A GOOD IDEA",
        x if x < 6.5 => "THE SCOUTS HAVE A ROUGH IDEA",
        _ => "THE SCOUTS ARE GUESSING",
    }
}

impl Office {
    pub(super) fn person(&mut self, p: &mut P, l: &League, u: u32, keys: bool) {
        let q = l.p(u);
        let club = q.club;
        let c = club.map_or(LIT, color);
        // The panels lie on the left: it is darker there.
        let left = (p.w * 0.52).min(1040.0);
        // (One soft edge, so wide that nobody sees where it begins.)
        let (k, w, h) = (p.k, p.w, p.h);
        p.out.push(UiShape { soft: 560.0 * k, ..UiShape::panel(-2.0 * w * k, -2.0 * h * k, (2.0 * w + left - 40.0) * k, 5.0 * h * k, 0.0, see(INK, 0.93)) });
        // Who it is.
        p.rect(0.0, 0.0, 10.0, 92.0, c, 1.0);
        if let Some(k) = club {
            p.logo(k, 68.0, 48.0, 84.0);
        }
        let tx = 128.0;
        p.t(Face::Bold, 13.0, &format!("{} #{} / {}", q.pos.name(), q.number, club.map_or(if q.retired { "RETIRED" } else if q.prospect { "IN THE DRAFT" } else { "WITHOUT A CLUB" }, name)), tx, 22.0, DIM);
        p.fit(Face::Big, 50.0, &q.name(), tx, 62.0, left - tx - 190.0, BONE);
        // All in all, in a ring: how good they are taken for, and how far they are to the next step.
        let o = worth(l, q);
        let (rx, ry) = (left - 66.0, 64.0);
        p.ring(rx, ry, 54.0, 9.0, 48, q.xp as f32 / STEP as f32, LIT);
        p.center(Face::Big, 38.0, &o.to_string(), rx, ry, tint(o as f32));
        if self.bay.shapes {
            self.looks(p, l, q, left);
        } else {
            let sub = (self.sub() as usize).min(SUBS.len() - 1);
            // Whom it is about just now.
            self.bay.unit = match sub {
                1 => matches!(self.on, Some(Do::Next(k)) if BODY.contains(&(k as usize))),
                2 => true,
                _ => false,
            };
            let list: Vec<(&str, Do)> = SUBS.iter().enumerate().map(|(i, s)| (*s, Do::Sub(i as u8))).collect();
            let need: f32 = SUBS.iter().map(|s| p.wide(Face::Bold, 12.0, s) + 28.0).sum();
            p.tabs(&list, sub, EDGE, 108.0, 36.0, (12.0 * (left - EDGE) / need).clamp(8.0, 12.0).floor());
            p.rule(EDGE, 144.0, left - EDGE);
            self.menu(p, l, q);
            let (x, w) = (EDGE + MENU + 24.0, left - EDGE - MENU - 24.0);
            let h = p.h - 72.0 - TOP;
            match sub {
                0 => self.overview(p, l, q, x, TOP, w, h),
                1 => self.ratings(p, l, q, x, TOP, w, h),
                2 => self.health(p, l, q, x, TOP, w, h),
                3 => self.progress(p, l, q, x, TOP, w, h),
                4 => self.minds(p, l, q, x, TOP, w, h),
                5 => self.notes(p, l, q, x, TOP, w, h),
                _ => self.numbers(p, l, q, x, TOP, w, h),
            }
        }
        self.foot(p, keys, if self.bay.shapes { &[("MOUSE", "TURN THEM")] } else { &[] });
        if let Some(t) = self.bay.loads {
            let what = format!("{} #{} / {}", q.pos.name(), q.number, club.map_or("WITHOUT A CLUB", name));
            self.card(p, club.unwrap_or(0), &q.name(), &what, &["GARAGE", "AGON UNIT", "PILOT"], self.bay.done, t);
        }
    }

    /// What can be done with somebody.
    fn menu(&mut self, p: &mut P, l: &League, q: &Person) {
        let u = q.uid;
        let yours = q.club.is_some() && q.club == l.you;
        let mut list: Vec<(Do, String)> = vec![(Do::Shape, "CUSTOMIZE".into())];
        if let Some(c) = q.club {
            list.push((Do::Open(Page::Team(c)), "VIEW THE CLUB".into()));
        }
        let sure = |d: Do, a: &str| if self.sure == Some(d) { "SURE?".to_string() } else { a.to_string() };
        if yours {
            if l.trains(u) {
                let up = q.club.is_some_and(|c| l.club(c).called.contains(&u));
                list.push((Do::Call(u), if up { "SEND BACK TO PRACTICE" } else { "CALL UP FOR THE NEXT GAME" }.into()));
                list.push((Do::Promote(u), "PUT ON THE ROSTER".into()));
                list.push((Do::Release(u), sure(Do::Release(u), "RELEASE")));
            }
        }
        if yours && !l.trains(u) {
            list.push((Do::Captain(u), if q.captain { "IS THE CAPTAIN" } else { "SET AS CAPTAIN" }.into()));
            list.push((Do::Block(u), if q.block { "OFF THE TRADE BLOCK" } else { "ON THE TRADE BLOCK" }.into()));
            list.push((Do::Shop(u), "TRADE AWAY".into()));
            if q.deal.years <= 1 {
                list.push((Do::Longer(u, 1), format!("1 YEAR AT {:.1}M", l.asks(u, q.club.unwrap_or(0)))));
                list.push((Do::Longer(u, 3), format!("3 YEARS AT {:.1}M", l.asks(u, q.club.unwrap_or(0)))));
            }
            let on = q.club.is_some_and(|c| l.club(c).staff[2 + q.pos.unit()].projects.iter().any(|g| g.uid == u));
            list.push((Do::Project(u), if on { "NO LONGER A PROJECT" } else { "MAKE A PROJECT OF THEM" }.into()));
            list.push((Do::Trains(u), "TO THE PRACTICE SQUAD".into()));
            list.push((Do::Release(u), sure(Do::Release(u), "RELEASE")));
        } else if yours {
        } else if q.club.is_some() && l.you.is_some() {
            list.push((Do::Shop(u), "TRY TO GET THEM".into()));
        } else if let (Some(c), false, false, false) = (l.you, q.prospect, q.retired, l.founding.is_some()) {
            let out = l.bids.iter().any(|b| b.0 == u);
            list.push((Do::Sign(u), if out { "TAKE THE OFFER BACK".into() } else { format!("{} {:.1}M", if l.week == FREE { "OFFER" } else { "SIGN FOR" }, l.asks(u, c)) }));
            list.push((Do::Trains(u), "TO THE PRACTICE SQUAD".into()));
        }
        let mut y = TOP;
        for (i, (d, word)) in list.iter().enumerate() {
            let h = if i == 0 { 56.0 } else { 44.0 };
            let lit = p.place(*d, EDGE, y, MENU, h);
            p.rect(EDGE, y, MENU, h, if lit { LIT } else if i == 0 { BONE } else { PANEL }, 1.0);
            let ink = if lit || i == 0 { INK } else { BONE };
            p.fit(Face::Bold, if i == 0 { 16.0 } else { 13.0 }, word, EDGE + 20.0, y + h * 0.5, MENU - 32.0, ink);
            y += h + 6.0;
        }
        // What somebody would give, or want.
        if self.shopped == u && !self.swaps.is_empty() {
            y += 18.0;
            p.head(if yours { "THEY WOULD GIVE" } else { "THEY WOULD TAKE" }, EDGE, y, MENU);
            y += 20.0;
            for (i, s) in self.swaps.iter().enumerate() {
                if y + 60.0 > p.h - 80.0 {
                    break;
                }
                let lit = p.place(Do::Deal(i as u8), EDGE, y, MENU, 58.0);
                p.rect(EDGE, y, MENU, 58.0, if lit { LIT } else { PANEL }, 1.0);
                p.rect(EDGE, y, 5.0, 58.0, color(s.with), 1.0);
                let r = l.p(if yours { s.gets[0] } else { s.gives[0] });
                let (ink, dim) = if lit { (INK, INK) } else { (BONE, DIM) };
                p.fit(Face::Bold, 13.0, &format!("{} {} / {}", r.pos.short(), r.brief(), worth(l, r)), EDGE + 16.0, y + 18.0, MENU - 28.0, ink);
                let more = s.picks.first().map_or(String::new(), |k| format!(" + ROUND {} PICK", k.round));
                p.fit(Face::Mono, 11.0, &format!("{}{more} / {:.1}M", short(s.with), r.deal.pay), EDGE + 16.0, y + 40.0, MENU - 28.0, dim);
                y += 64.0;
            }
        }
    }

    #[allow(clippy::too_many_arguments)]
    fn overview(&mut self, p: &mut P, l: &League, q: &Person, x: f32, y: f32, w: f32, h: f32) {
        // Who they are in figures.
        let facts = [("HEIGHT", height(q.tall)), ("WEIGHT", format!("{} LB", q.heavy)), ("AGE", q.age.to_string()), ("HAND", if q.lefty() { "LEFT" } else { "RIGHT" }.into()), ("YEARS IN", if q.exp == 0 { "ROOKIE".into() } else { q.exp.to_string() })];
        let one = w / 5.0;
        for (i, (word, v)) in facts.iter().enumerate() {
            p.t(Face::Mono, 11.0, word, x + i as f32 * one, y + 6.0, DIM);
            p.fit(Face::Big, 28.0, v, x + i as f32 * one, y + 36.0, one - 14.0, BONE);
        }
        p.fit(Face::Mono, 12.0, &{
            // (Some leave it empty.)
            let from = match (q.town.is_empty(), q.school.is_empty()) { (false, false) => format!("FROM {} / {}", q.town, q.school), (false, true) => format!("FROM {} / NO COLLEGE", q.town), (true, false) => format!("OUT OF {}", q.school), _ => "NOBODY KNOWS FROM WHERE".into() };
            format!("BORN {} / {from}{}", margins::league::names::day(q.born_on()), if q.own.says.is_empty() { String::new() } else { format!(" / {}", q.own.says) }).to_uppercase()
        }, x, y + 74.0, w, DIM);
        p.t(Face::Mono, 12.0, &if q.drafted[0] > 0 { format!("DRAFTED IN SEASON {}, ROUND {}, PICK {}", q.drafted[0], q.drafted[1], q.drafted[2]) } else { "HERE SINCE BEFORE THERE WAS A DRAFT".into() }, x, y + 96.0, DIM);
        // The kinds they could be.
        let mut yy = y + 136.0;
        p.head("ARCHETYPES", x, yy, w);
        yy += 22.0;
        let own = q.seen_kinds(l.eyes(q)).into_iter().max_by(|a, b| a.1.total_cmp(&b.1)).map_or("", |k| k.0);
        for (i, (kind, v)) in q.seen_kinds(l.eyes(q)).into_iter().enumerate() {
            let cx = x + i as f32 * (w + 10.0) / 3.0;
            let cw = (w + 10.0) / 3.0 - 10.0;
            let it = kind == own;
            p.rect(cx, yy, cw, 84.0, if it { BONE } else { PANEL }, 1.0);
            p.fit(Face::Bold, 12.0, kind, cx + 14.0, yy + 22.0, cw - 28.0, if it { INK } else { DIM });
            p.fit(Face::Big, 26.0, TIERS[tier(v)], cx + 14.0, yy + 56.0, cw - 28.0, if it { INK } else { BONE });
        }
        yy += 116.0;
        // How they grow and feel.
        let half = w * 0.5 - 12.0;
        p.head("DEVELOPMENT", x, yy, half);
        p.head("MORALE", x + half + 24.0, yy, half);
        p.t(Face::Big, 30.0, GROWTH[q.growth as usize % 4], x, yy + 38.0, if q.growth > 1 { LIT } else { BONE });
        p.t(Face::Mono, 11.0, &format!("{} OF {STEP} TO THE NEXT STEP", q.xp.min(STEP)), x, yy + 70.0, DIM);
        p.cells(x, yy + 82.0, half, 9.0, 26, q.xp as f32 / STEP as f32, LIT);
        let mood = q.mood.iter().sum::<f32>() / 3.0;
        p.t(Face::Big, 30.0, &format!("{mood:.0}"), x + half + 24.0, yy + 38.0, tint(40.0 + mood * 0.6));
        for (i, word) in MOODS.iter().enumerate() {
            let my = yy + 30.0 + i as f32 * 24.0;
            p.t(Face::Mono, 10.0, word, x + half + 90.0, my, DIM);
            p.cells(x + half + 90.0, my + 9.0, half - 66.0, 6.0, 18, q.mood[i] / 100.0, BONE);
        }
        yy += 126.0;
        // What they are after.
        p.head("GOALS THIS SEASON", x, yy, w);
        yy += 24.0;
        for (what, now, to) in goals(q) {
            if yy + 40.0 > y + h {
                return;
            }
            p.t(Face::Mono, 12.0, &what, x, yy + 6.0, BONE);
            p.right(Face::Bold, 13.0, &format!("{now:.0} / {to:.0}"), x + w, yy + 6.0, if now >= to { LIT } else { BONE });
            p.bar(x, yy + 20.0, w, 8.0, now / to, if now >= to { LIT } else { BONE });
            yy += 44.0;
        }
        yy += 14.0;
        if yy + 60.0 > y + h {
            return;
        }
        p.head("LATELY", x, yy, w);
        yy += 24.0;
        for d in q.days.iter().rev().take(5) {
            if yy + 24.0 > y + h {
                break;
            }
            p.t(Face::Bold, 12.0, &notebook::result(d), x, yy, if d.score[0] > d.score[1] { LIT } else { BONE });
            p.fit(Face::Mono, 11.0, &if d.line.games == 0 { "DIDN'T PLAY".into() } else { margins::league::press::did(&d.line).to_uppercase() }, x + 256.0, yy, w - 256.0, DIM);
            yy += 24.0;
        }
        yy += 16.0;
        if yy + 70.0 < y + h {
            p.head("BIOGRAPHY", x, yy, w);
            p.para(Face::Mono, 12.0, &q.bio(), x, yy + 26.0, w, (((y + h - yy - 20.0) / 21.0) as usize).min(6), DIM);
        }
        let _ = l;
    }

    /// What scouts have seen of them: for each trait everything between their worst day and their best, and an ordinary one.
    /// The numbers are the lowest and the highest it can possibly be; where in between it is, nobody knows.
    #[allow(clippy::too_many_arguments)]
    fn ratings(&mut self, p: &mut P, l: &League, q: &Person, x: f32, y: f32, w: f32, h: f32) {
        let sets = l.step_is(margins::league::founding::Step::Setup);
        let b = l.eyes(q);
        p.fit(Face::Mono, 11.0, "LOWEST TO HIGHEST POSSIBLE", x, y + 6.0, w * 0.52, DIM);
        p.right(Face::Bold, 11.0, knows(b), x + w, y + 6.0, if b < 3.6 { LIT } else if b > 6.5 { RED } else { BONE });
        let weights = q.pos.weights();
        let mut main: Vec<(usize, f32)> = weights.to_vec();
        main.sort_by(|a, b| b.1.total_cmp(&a.1).then(a.0.cmp(&b.0)));
        let others: Vec<usize> = (0..COUNT).filter(|k| !weights.iter().any(|w| w.0 == *k)).collect();
        // Who works with them, at the bottom.
        let coach = q.club.and_then(|c| l.club(c).staff.iter().find_map(|s| s.projects.iter().find(|g| g.uid == q.uid).map(|g| (s, g.weeks))));
        let foot = 112.0;
        let open = self.rest || sets;
        let (small, fold) = (25.0, 38.0);
        let room = h - 26.0 - foot - fold - if open { others.len() as f32 * small + 6.0 } else { 0.0 };
        let one = (room / main.len() as f32).clamp(30.0, 64.0);
        let mut yy = y + 26.0;
        for (k, _) in &main {
            self.trait_row(p, q, *k, b, [x, yy, w, one - 4.0], coach.map(|c| c.0), sets);
            yy += one;
        }
        if !sets {
            let lit = p.place(Do::Rest, x, yy + 2.0, w, fold - 8.0);
            p.rect(x, yy + 2.0, w, fold - 8.0, if lit { LIT } else { PANEL }, 1.0);
            p.t(Face::Bold, 12.0, "THE REST OF THEM", x + 14.0, yy + fold * 0.5 - 2.0, if lit { INK } else { DIM });
            p.right(Face::Bold, 12.0, if open { "FOLD AWAY" } else { "SHOW" }, x + w - 14.0, yy + fold * 0.5 - 2.0, if lit { INK } else { BONE });
        }
        yy += fold;
        if open {
            for k in others {
                if yy + small > y + h - foot + 4.0 {
                    break;
                }
                self.trait_row(p, q, k, b, [x, yy, w, small - 3.0], coach.map(|c| c.0), sets);
                yy += small;
            }
        }
        let yy = y + h - foot + 16.0;
        p.head("WHO WORKS WITH THEM", x, yy, w);
        match coach {
            Some((s, weeks)) => {
                p.fit(Face::Wide, 16.0, &s.name(), x, yy + 28.0, w * 0.5, BONE);
                p.right(Face::Bold, 12.0, &if weeks == 0 { "FROM THIS WEEK ON".to_string() } else { format!("{weeks} WEEK{} NOW", if weeks == 1 { "" } else { "S" }) }, x + w, yy + 28.0, LIT);
                let list: Vec<&str> = s.works.iter().map(|t| traits::NAMES[*t as usize % COUNT]).collect();
                p.fit(Face::Mono, 11.0, &format!("PUTS {} FIRST", list.join(", ")), x, yy + 52.0, w, DIM);
                p.fit(Face::Mono, 11.0, &format!("{}. NOBODY GETS STEADIER THAN: {}", s.role.name(), sure(s.least())), x, yy + 74.0, w, DIM);
            }
            None => drop(p.para(Face::Mono, 12.0, if q.club.is_some() { "Nobody just now. How they play makes them a little surer of themselves some weeks, or less so." } else { "Nobody. They have no club." }, x, yy + 28.0, w, 3, DIM)),
        }
    }

    /// One trait of somebody, as far as anybody knows.
    #[allow(clippy::too_many_arguments)]
    fn trait_row(&mut self, p: &mut P, q: &Person, k: usize, blur: f32, [x, y, w, h]: [f32; 4], coach: Option<&margins::league::staff::Coach>, sets: bool) {
        // (Looked at, it shows whose it is: the pilot's or the unit's.)
        let lit = p.place(Do::Next(k as i8), x, y, w, h);
        let big = h > 34.0;
        p.rect(x, y, w, h, if lit { LIT } else { ROW }, if lit { 1.0 } else if big { 0.75 } else { 0.40 });
        let (ink, dim) = if lit { (INK, INK) } else { (BONE, DIM) };
        let first = coach.is_some_and(|c| c.works.contains(&(k as u8)));
        p.rect(x, y, 4.0, h, if first { LIT } else { LINE }, 1.0);
        let (v, g) = (q.seen(k, blur), q.seen_gap(k, blur));
        let top = (v + g * 0.42).min(99.0);
        let moods = h > 46.0;
        let m = y + if moods { h * 0.34 } else { h * 0.5 };
        p.fit(Face::Bold, if big { 14.0 } else { 11.0 }, traits::NAMES[k], x + 14.0, m, w * 0.30, ink);
        if moods {
            // What steadies it and what shakes it, and which of the two they have more of.
            let (less, more) = WIRED[k];
            let up = |i: usize| q.mood[i] > 56.0;
            let short = |i: usize| MOODS[i].split(' ').next().unwrap_or("");
            let plus = format!("+{}", short(less));
            p.t(Face::Mono, 9.0, &plus, x + 14.0, y + h * 0.74, if lit { INK } else if up(less) { LIT } else { DIM });
            p.t(Face::Mono, 9.0, &format!("-{}", short(more)), x + 22.0 + p.wide(Face::Mono, 9.0, &plus), y + h * 0.74, if lit { INK } else if up(more) { RED } else { DIM });
        }
        // The picture.
        let (bx, bw) = (x + w * 0.34, w * 0.285);
        let at = |v: f32| bx + bw * ((v - 15.0) / 84.0).clamp(0.0, 1.0);
        let (mid, high) = (y + h * 0.5, if big { h * 0.44 } else { h * 0.42 });
        p.rect(bx, mid - 1.0, bw, 2.0, if lit { INK } else { LINE }, 1.0);
        for i in 1..6 {
            // (Where one word ends and the next one begins.)
            p.rect(at(margins::league::people::STEPS[i]), mid - high * 0.5, 1.0, high, if lit { INK } else { LINE }, 0.7);
        }
        let how = crate::kit::mix(crate::kit::mix(LIT, [255, 176, 46], ((g - 9.0) / 9.0).clamp(0.0, 1.0)), RED, ((g - 20.0) / 12.0).clamp(0.0, 1.0));
        let c = if lit { INK } else { how };
        let (a, e) = (at(top - g), at(top));
        // (The less they have been seen, the less there is an edge to it.)
        let soft = bw * blur / 84.0;
        for i in 0..5 {
            let (u, one) = (i as f32 / 5.0, soft / 5.0);
            p.rect((a - soft + u * soft).max(bx), mid - high * 0.5, one, high, c, 0.42 * (u + 0.1));
            p.rect((e + u * soft).min(bx + bw - one), mid - high * 0.5, one, high, c, 0.42 * (0.9 - u));
        }
        p.rect(a, mid - high * 0.5, (e - a).max(3.0), high, c, 0.42);
        // Their days: most of them near the best, some of them far from it.
        let days = 18;
        for i in 0..days {
            let u = (i as f32 + 0.5) / days as f32;
            p.rect(e - (e - a) * u * u - 1.0, mid - high * 0.5, 2.0, high, c, 0.55);
        }
        let usual = at(v);
        let wide = (soft * 0.8).max(4.0);
        p.rect(usual - wide * 0.5, mid - high * 0.5 - 4.0, wide, high + 8.0, if lit { BONE } else { BONE }, 1.0);
        // In figures, the least and the most it could be, and in words.
        let [lo, hi] = q.bounds(k, blur);
        p.center(Face::Bold, if big { 14.0 } else { 11.0 }, &format!("{lo}-{hi}"), x + w * 0.685, if big { mid } else { m }, ink);
        let tx = x + w * 0.745;
        let right = w * 0.247 - if sets { 62.0 } else { 0.0 };
        if big {
            p.fit(Face::Bold, 13.0, TIERS[tier(v)], tx, y + h * 0.34, right, ink);
            p.fit(Face::Mono, 9.0, sure(g), tx, y + h * 0.68, right + 8.0, dim);
        } else {
            p.fit(Face::Mono, 10.0, TIERS[tier(v)], tx, m, right, dim);
        }
        if sets {
            // (Whoever makes them up does know.)
            for (j, by) in [-1i8, 1].into_iter().enumerate() {
                let bx = x + w - 60.0 + j as f32 * 30.0;
                let on = p.place(Do::Trait(k as u8, by), bx, y + 2.0, 26.0, h - 4.0);
                p.rect(bx, y + 2.0, 26.0, h - 4.0, if on { LIT } else { LINE }, 1.0);
                p.center(Face::Bold, 13.0, if j == 0 { "-" } else { "+" }, bx + 13.0, y + h * 0.5, if on { INK } else { BONE });
            }
        }
    }

    #[allow(clippy::too_many_arguments)]
    fn health(&mut self, p: &mut P, l: &League, q: &Person, x: f32, y: f32, w: f32, h: f32) {
        let days = q.days_out();
        p.t(Face::Big, 40.0, &if days == 0 { "CAN PLAY".to_string() } else { format!("OUT FOR {days} DAY{}", if days == 1 { "" } else { "S" }) }, x, y + 30.0, if days == 0 { LIT } else { RED });
        p.para(Face::Mono, 12.0, "What a game leaves on a unit stays there until it is mended, a little each day, faster for tough ones.", x, y + 74.0, w, 3, DIM);
        let mut yy = y + 130.0;
        for z in 0..wear::ZONES {
            let v = q.worn[z];
            p.rect(x, yy, w, 62.0, PANEL, 1.0);
            p.rect(x, yy, 6.0, 62.0, crate::figure::color(v), 1.0);
            p.t(Face::Bold, 14.0, &wear::SAID[z].to_uppercase(), x + 22.0, yy + 22.0, BONE);
            p.right(Face::Bold, 12.0, crate::figure::word(v), x + w - 18.0, yy + 22.0, crate::figure::color(v));
            p.cells(x + 22.0, yy + 40.0, w - 40.0, 10.0, 40, 1.0 - v, crate::figure::color(v));
            yy += 70.0;
        }
        yy += 14.0;
        if yy + 80.0 < y + h {
            let b = l.eyes(q);
            let k = q.seen(TOUGHNESS, b);
            p.head("WHAT THEY TAKE", x, yy, w);
            p.t(Face::Mono, 12.0, &format!("TOUGHNESS: {}. STAMINA: {}.", TIERS[tier(k)], TIERS[tier(q.seen(STAMINA, b))]), x, yy + 30.0, BONE);
            let hurt: Vec<&margins::league::people::Note> = q.notes.iter().rev().filter(|n| n.text.starts_with("HURT")).take(6).collect();
            for (i, n) in hurt.iter().enumerate() {
                p.t(Face::Mono, 11.0, &format!("SEASON {}, {}: {}", n.year, margins::league::week_name(n.week), n.text), x, yy + 62.0 + i as f32 * 24.0, DIM);
            }
        }
    }

    #[allow(clippy::too_many_arguments)]
    fn progress(&mut self, p: &mut P, l: &League, q: &Person, x: f32, y: f32, w: f32, h: f32) {
        let gh = ((h - 260.0) / 2.0).clamp(120.0, 210.0);
        let by_eye = q.seen_overall(l.eyes(q)) - q.overall();
        let mut yy = y;
        for (i, (word, lo, hi, about)) in [("HOW GOOD THEY ARE", 60.0, 95.0, "WEEK BY WEEK, THIS SEASON"), ("THE GAP", 5.0, 35.0, "HOW FAR A BAD DAY IS FROM A GOOD ONE: LOWER IS BETTER")].into_iter().enumerate() {
            p.head(word, x, yy + 6.0, w);
            p.t(Face::Mono, 11.0, about, x, yy + 30.0, DIM);
            p.panel(x, yy + 44.0, w, gh);
            // (As the scouts have it: they are off by the same all year.)
            let v: Vec<f32> = q.trace.iter().map(|t| t[i] + if i == 0 { by_eye } else { 0.0 }).collect();
            for j in 1..4 {
                p.rect(x, yy + 44.0 + gh * j as f32 / 4.0, w, 1.0, LINE, 0.5);
            }
            if v.len() > 1 {
                p.graph(&v, lo, hi, x + 14.0, yy + 56.0, w - 28.0, gh - 24.0, if i == 0 { LIT } else { BONE });
                let by = v[v.len() - 1] - v[0];
                let good = (by > 0.0) == (i == 0);
                p.right(Face::Big, 24.0, if by.abs() < 0.6 { "ABOUT THE SAME" } else if good { "BETTER" } else { "WORSE" }, x + w - 16.0, yy + 70.0, if by.abs() < 0.6 { BONE } else if good { LIT } else { RED });
            } else {
                p.t(Face::Mono, 12.0, "NOT ENOUGH WEEKS YET.", x + 20.0, yy + 80.0, DIM);
            }
            yy += gh + 66.0;
        }
        p.head("SEASON BY SEASON", x, yy + 6.0, w);
        yy += 32.0;
        for c in q.career.iter().rev() {
            if yy + 24.0 > y + h {
                break;
            }
            p.logo(c.club, x + 14.0, yy, 24.0);
            p.t(Face::Bold, 12.0, &format!("SEASON {}", c.year), x + 38.0, yy, BONE);
            p.t(Face::Big, 18.0, &format!("{:.0}", c.overall + by_eye), x + 140.0, yy, tint(c.overall + by_eye));
            p.fit(Face::Mono, 11.0, &margins::league::press::did(&c.line).to_uppercase(), x + 184.0, yy, w - 184.0, DIM);
            yy += 28.0;
        }
        if q.career.is_empty() {
            p.t(Face::Mono, 12.0, "THIS IS THEIR FIRST.", x, yy, DIM);
        }
        let k = q.club.map(|c| l.club(c).worked.iter().filter(|w| w.uid == q.uid).map(|w| traits::NAMES[w.trait_ as usize]).collect::<Vec<_>>()).unwrap_or_default();
        if !k.is_empty() && yy + 40.0 < y + h {
            p.fit(Face::Mono, 12.0, &format!("LAST WEEK THE COACHES WORKED ON THEIR {}.", k.join(" AND ")), x, y + h - 8.0, w, LIT);
        }
    }

    #[allow(clippy::too_many_arguments)]
    fn minds(&mut self, p: &mut P, l: &League, q: &Person, x: f32, y: f32, w: f32, h: f32) {
        let n = q.nature();
        p.t(Face::Big, 40.0, n.name, x, y + 28.0, BONE);
        p.t(Face::Mono, 13.0, n.about, x, y + 66.0, DIM);
        p.right(Face::Mono, 11.0, notebook::sounds(q.voice()), x + w, y + 66.0, DIM);
        let mut yy = y + 108.0;
        for (i, word) in MOODS.iter().enumerate() {
            p.rect(x, yy, w, 92.0, PANEL, 1.0);
            p.t(Face::Bold, 14.0, word, x + 20.0, yy + 22.0, BONE);
            p.right(Face::Big, 30.0, &format!("{:.0}", q.mood[i]), x + w - 18.0, yy + 30.0, tint(40.0 + q.mood[i] * 0.6));
            p.cells(x + 20.0, yy + 40.0, w - 110.0, 10.0, 40, q.mood[i] / 100.0, if q.mood[i] < 30.0 { RED } else { LIT });
            // What hangs on it.
            let good: Vec<&str> = (0..COUNT).filter(|k| WIRED[*k].0 == i).take(7).map(|k| traits::NAMES[k]).collect();
            let bad: Vec<&str> = (0..COUNT).filter(|k| WIRED[*k].1 == i).take(7).map(|k| traits::NAMES[k]).collect();
            p.fit(Face::Mono, 10.0, &format!("STEADIES {}", good.join(", ")), x + 20.0, yy + 62.0, w - 40.0, DIM);
            p.fit(Face::Mono, 10.0, &format!("SHAKES {}", bad.join(", ")), x + 20.0, yy + 78.0, w - 40.0, DIM);
            yy += 100.0;
        }
        // What moves it.
        yy += 14.0;
        p.head("WHAT MOVES THEM", x, yy, w);
        yy += 28.0;
        let on = q.club.is_some_and(|c| l.club(c).sheet.iter().take(margins::league::STARTS).any(|u| *u == q.uid));
        let fair = q.deal.pay / q.value().max(0.7);
        let mut tags: Vec<(String, bool)> = Vec::new();
        if let Some(c) = q.club {
            tags.push((if on { "STARTS".into() } else { "ON THE BENCH".into() }, on));
            tags.push((if fair > 1.15 { "PAID MORE THAN THEIR WORTH".into() } else if fair < 0.85 { "PAID LESS THAN THEIR WORTH".into() } else { "PAID FAIRLY".into() }, fair >= 0.85));
            let r = l.record(c);
            tags.push((format!("THE CLUB IS {}", r.text()), r.rate() >= 0.5));
            if r.streak.abs() >= 2 {
                tags.push((format!("{} {} IN A ROW", if r.streak > 0 { "WON" } else { "LOST" }, r.streak.abs()), r.streak > 0));
            }
        }
        if q.captain {
            tags.push(("WEARS THE C".into(), true));
        }
        if q.block {
            tags.push(("ON THE TRADE BLOCK, AND KNOWS IT".into(), false));
        }
        tags.push((if q.form > 0.3 { "HOT".into() } else if q.form < -0.3 { "COLD".into() } else { "IN NORMAL FORM".into() }, q.form > -0.3));
        let mut at = x;
        for (t, good) in tags {
            let tw = p.wide(Face::Bold, 12.0, &t) + 34.0;
            if at + tw > x + w {
                (at, yy) = (x, yy + 42.0);
            }
            p.rect(at, yy, tw, 34.0, ROW, 1.0);
            p.rect(at, yy, 5.0, 34.0, if good { LIT } else { RED }, 1.0);
            p.t(Face::Bold, 12.0, &t, at + 18.0, yy + 17.0, BONE);
            at += tw + 8.0;
        }
        let v: Vec<f32> = q.trace.iter().map(|t| t[2]).collect();
        yy += 66.0;
        if v.len() > 1 && yy + 90.0 < y + h {
            p.head("THE SEASON SO FAR", x, yy, w);
            let high = (y + h - yy - 110.0).min(170.0);
            p.graph(&v, 20.0, 90.0, x, yy + 24.0, w, high, BONE);
            yy += high + 54.0;
        }
        // What the crowd sees of it.
        if yy + 40.0 < y + h {
            p.head("WHEN THEY SCORE", x, yy, w);
            let list: Vec<&str> = margins::party::likes(q.character as u32).into_iter().map(|k| margins::party::NAMES[k as usize]).collect();
            p.para(Face::Mono, 11.0, &if q.party > 0 { format!("{}, EVERY TIME", margins::party::NAMES[q.party as usize % margins::party::NAMES.len()]) } else { list.join(" / ") }, x, yy + 26.0, w, 2, BONE);
            yy += 66.0;
        }
        if yy + 40.0 < y + h {
            p.head("SIGNATURE POSE", x, yy, w);
            p.t(Face::Mono, 11.0, &STANCES[margins::crew::stands(&q.look, q.temper)].to_uppercase(), x, yy + 26.0, BONE);
        }
    }

    /// A page of somebody's notebook.
    #[allow(clippy::too_many_arguments)]
    pub(super) fn leaf(&self, p: &mut P, g: &notebook::Page, px: f32, y: f32, pw: f32, h: f32) {
        p.rect(px, y, pw, h, [236, 232, 218], 0.97);
        // (Paper: lines, a margin, holes.)
        for i in 0..((h - 90.0) / 30.0) as i32 {
            p.rect(px + 18.0, y + 98.0 + i as f32 * 30.0, pw - 36.0, 1.0, [120, 140, 170], 0.45);
        }
        p.rect(px + 46.0, y, 2.0, h, [214, 90, 80], 0.6);
        for i in 0..3 {
            p.rect(px + 14.0, y + h * (0.2 + 0.3 * i as f32), 14.0, 14.0, INK, 1.0);
        }
        p.t(Face::Bold, 13.0, &g.when, px + 62.0, y + 28.0, [40, 44, 58]);
        p.t(Face::Big, 26.0, &g.what, px + 62.0, y + 60.0, INK);
        let mut yy = y + 89.0;
        for t in &g.text {
            for line in crate::kit::wrap(Face::Mono.at(13.0 * p.k), t, (pw - 90.0) * p.k) {
                if yy + 14.0 > y + h {
                    break;
                }
                p.t(Face::Mono, 13.0, &line, px + 62.0, yy, [38, 48, 92]);
                yy += 30.0;
            }
        }
    }

    #[allow(clippy::too_many_arguments)]
    fn notes(&mut self, p: &mut P, l: &League, q: &Person, x: f32, y: f32, w: f32, h: f32) {
        let side = self.side() as usize;
        p.tabs(&[("WEEK BY WEEK", Do::Side(0)), ("HISTORY", Do::Side(1))], side, x, y, 32.0, 11.0);
        let (y, h) = (y + 46.0, h - 46.0);
        if side == 1 {
            let list = notebook::history(q);
            let one = 34.0;
            let shown = (h / one) as usize;
            let first = self.from(list.len(), shown);
            for (i, (year, week, t)) in list.iter().enumerate().skip(first).take(shown) {
                let yy = y + (i - first) as f32 * one;
                p.rect(x, yy, 3.0, one, LINE, 1.0);
                p.rect(x - 4.0, yy + 11.0, 11.0, 11.0, LIT, 1.0);
                p.t(Face::Mono, 11.0, &if *week == 0 { "BEFORE".to_string() } else { format!("S{year} {}", margins::league::week_short(*week)) }, x + 24.0, yy + 17.0, DIM);
                p.fit(Face::Bold, 13.0, t, x + 110.0, yy + 17.0, w - 120.0, BONE);
            }
            self.more_(p, list.len(), first, shown, x + w, y, h);
            return;
        }
        let n = q.days.len();
        if n == 0 {
            p.t(Face::Mono, 13.0, "NOTHING IS WRITTEN IN IT YET.", x, y + 20.0, DIM);
            return;
        }
        self.old = self.old.min(n - 1);
        // The pages along the side, the open one large.
        let sw = 176.0;
        let one = 34.0;
        let shown = (h / one) as usize;
        let first = self.from(n, shown);
        for i in 0..shown.min(n - first.min(n)) {
            let k = n - 1 - first - i;
            let d = &q.days[k];
            let yy = y + i as f32 * one;
            let own = k == self.old;
            let lit = p.place(Do::Old(k as u16), x, yy, sw, one - 4.0);
            p.rect(x, yy, sw, one - 4.0, if lit { LIT } else if own { BONE } else { PANEL }, 1.0);
            let ink = if lit || own { INK } else { BONE };
            p.t(Face::Mono, 10.0, &format!("S{} W{}", d.year, d.week), x + 12.0, yy + 15.0, ink);
            p.right(Face::Bold, 11.0, &format!("{}-{} {}", d.score[0], d.score[1], short(d.foe)), x + sw - 10.0, yy + 15.0, ink);
        }
        self.more_(p, n, first, shown, x + sw + 8.0, y, h);
        let (px, pw) = (x + sw + 24.0, w - sw - 24.0);
        if let Some(g) = notebook::page(q, self.old) {
            self.leaf(p, &g, px, y, pw, h);
            p.right(Face::Mono, 11.0, &q.brief(), px + pw - 20.0, y + h - 18.0, [120, 116, 110]);
        }
        let _ = l;
    }

    #[allow(clippy::too_many_arguments)]
    fn numbers(&mut self, p: &mut P, l: &League, q: &Person, x: f32, y: f32, w: f32, h: f32) {
        p.head("CONTRACT", x, y + 6.0, w);
        let pay = if q.club.is_some() { q.deal.pay } else { l.you.map_or(q.value(), |c| l.asks(q.uid, c)) };
        for (i, (word, v)) in [(if q.club.is_some() { "A YEAR" } else { "WANTS A YEAR" }, format!("{pay:.1}M")), ("YEARS LEFT", if q.club.is_some() { q.deal.years.to_string() } else { "-".into() }), ("WORTH", format!("{:.1}M", q.value())), ("STATUS", if q.block { "ON THE BLOCK".into() } else if q.captain { "CAPTAIN".into() } else if q.club.is_none() { "FREE".into() } else { "UNDER CONTRACT".into() })].into_iter().enumerate() {
            let cx = x + i as f32 * w / 4.0;
            p.t(Face::Mono, 10.0, word, cx, y + 36.0, DIM);
            p.fit(Face::Big, 26.0, &v, cx, y + 62.0, w / 4.0 - 12.0, BONE);
        }
        let mut all = Line::default();
        q.career.iter().for_each(|c| all.add(&c.line));
        if q.career.last().is_none_or(|c| c.year != l.year) {
            all.add(&q.season);
        }
        let s = &q.season;
        let mut rows: Vec<(&str, fn(&Line) -> String)> = vec![
            ("GAMES", |a| a.games.to_string()), ("PASSES", |a| format!("{}/{}", a.cmp, a.att)), ("PASSING YARDS", |a| a.pass.to_string()), ("THROWN FOR A SCORE", |a| a.pass_td.to_string()), ("THROWN AWAY", |a| a.picked.to_string()),
            ("CARRIES", |a| a.car.to_string()), ("RUSHING YARDS", |a| a.rush.to_string()), ("CATCHES", |a| format!("{}/{}", a.rec, a.tgt)), ("RECEIVING YARDS", |a| a.recv.to_string()), ("TOUCHDOWNS", |a| a.touchdowns().to_string()),
            ("TACKLES", |a| a.tackles.to_string()), ("SACKS", |a| a.sacks.to_string()), ("INTERCEPTIONS", |a| a.ints.to_string()), ("FUMBLES", |a| a.fum.to_string()),
        ];
        // (Only for those who kick.)
        if all.goals[1] + all.punts + all.points[1] > 0 {
            rows.push(("FIELD GOALS", |a| format!("{}/{}", a.goals[0], a.goals[1])));
            rows.push(("PUNTS", |a| if a.punts > 0 { format!("{} / {:.1} YD", a.punts, a.punted as f32 / a.punts as f32) } else { "0".into() }));
        }
        let y0 = y + 108.0;
        p.head("STATS", x, y0, w);
        p.right(Face::Mono, 11.0, "THIS SEASON", x + w * 0.66, y0 + 26.0, DIM);
        p.right(Face::Mono, 11.0, "ALL TIME", x + w - 12.0, y0 + 26.0, DIM);
        let one = 33.0;
        for (i, (word, f)) in rows.iter().enumerate() {
            let yy = y0 + 40.0 + i as f32 * one;
            if yy + one > y + h {
                break;
            }
            if i % 2 == 0 {
                p.rect(x, yy, w, one - 3.0, ROW, 0.45);
            }
            p.t(Face::Mono, 12.0, word, x + 12.0, yy + 15.0, DIM);
            p.right(Face::Bold, 15.0, &f(s), x + w * 0.66, yy + 15.0, BONE);
            p.right(Face::Mono, 14.0, &f(&all), x + w - 12.0, yy + 15.0, BONE);
        }
        let yy = y0 + 40.0 + 14.0 * one + 26.0;
        if yy + 60.0 < y + h && !q.honors.is_empty() {
            p.head("HONORS", x, yy, w);
            for (i, n) in q.honors.iter().rev().take(((y + h - yy - 20.0) / 24.0) as usize).enumerate() {
                p.t(Face::Mono, 12.0, &format!("SEASON {}: {}", n.year, n.text), x, yy + 26.0 + i as f32 * 24.0, BONE);
            }
        }
    }

    // ---- How they look ----
    fn looks(&mut self, p: &mut P, l: &League, q: &Person, left: f32) {
        let unit = self.bay.unit;
        // Whose turn it is.
        let one = 210.0;
        for (i, (word, d)) in [("PILOT", Do::Who(false)), ("AGON UNIT", Do::Who(true))].into_iter().enumerate() {
            let own = unit == (i == 1);
            let bx = EDGE + i as f32 * (one + 8.0);
            let lit = p.place(d, bx, 104.0, one, 48.0);
            p.rect(bx, 104.0, one, 48.0, if own { LIT } else if lit { BONE } else { ROW }, 1.0);
            p.center(Face::Wide, 16.0, word, bx + one * 0.5, 128.0, if own || lit { INK } else { BONE });
        }
        if let Some(c) = q.club {
            p.button(Do::Open(Page::Kit(c)), "TEAM UNIFORM", EDGE + 2.0 * (one + 8.0) + 12.0, 104.0, 200.0, 48.0, false);
        }
        let tabs: &[&str] = if unit { &UNIT } else { &PILOT };
        let sub = (self.sub() as usize).min(tabs.len() - 1);
        let list: Vec<(&str, Do)> = tabs.iter().enumerate().map(|(i, s)| (*s, Do::Sub(i as u8))).collect();
        let need: f32 = tabs.iter().map(|s| p.wide(Face::Bold, 12.0, s) + 28.0).sum();
        p.tabs(&list, sub, EDGE, 168.0, 38.0, (11.0 * (left - EDGE) / need).clamp(8.0, 12.0).floor());
        self.bay.shows_off(match (unit, sub) {
            (false, MOODS_) => Shows::Face,
            (true, PARTY) => Shows::Party(if q.party > 0 { q.party as u32 } else { margins::party::likes(q.character as u32)[0] }),
            _ => Shows::Nothing,
        });
        p.rule(EDGE, 206.0, left - EDGE);
        let (x, w) = (EDGE, left - EDGE - 40.0);
        let mut y = 232.0;
        let low = p.h - 78.0;
        let Some((d, _)) = self.who_of(l, q.uid) else { return };
        if unit && sub == PARTY {
            self.celebration(p, q, &d, x, y, w, low);
        } else if unit && sub == SKELETON {
            p.head("WHAT IS UNDER THE PAINT", x, y, w);
            let list: Vec<Choice> = margins::coats::BONES.iter().enumerate().map(|(k, n)| {
                (Do::Part(BONES_, k as i8), *n, q.skeleton() == k as u8, Some(Want::Unit { spec: q.spec, paint: d.paint.on(k as u8), tag: d.tag.clone(), bones: &[], dot: 0.004, yaw: YAW }))
            }).collect();
            y = self.shown(p, BONES_, &list, x, y + 20.0, w, 540.0, 3) + 14.0;
            p.para(Face::Mono, 12.0, "Joints, frame and soles: whatever isn't painted. It belongs to them and goes with them from club to club.", x, y, w, 3, DIM);
        } else if unit {
            let slot = sub;
            p.head(SLOTS[slot].to_uppercase().as_str(), x, y, w);
            let names = Spec::choices(slot);
            let list: Vec<Choice> = names.iter().enumerate().map(|(k, n)| {
                let mut spec = q.spec;
                spec.0[slot] = k as u8;
                (Do::Part(slot as u8, k as i8), *n, q.spec.0[slot] as usize % names.len() == k, Some(Want::Unit { spec, paint: d.paint, tag: d.tag.clone(), bones: BONES[slot], dot: 0.0028, yaw: YAW }))
            }).collect();
            y = self.shown(p, slot as u8, &list, x, y + 20.0, w, low - y - 210.0, 4) + 18.0;
            let kit = margins::forge::build(q.spec);
            let s = margins::forge::size(&kit);
            p.head("WHAT IT COMES TO", x, y, w);
            for (i, (word, v)) in [("TALL", format!("{:.2} M", s.tall)), ("WIDE", format!("{:.2} M", s.wide)), ("REACH", format!("{:.2} M", s.reach)), ("WEIGHT", format!("{:.0} KG", s.mass))].into_iter().enumerate() {
                let cx = x + i as f32 * w / 4.0;
                p.t(Face::Mono, 11.0, word, cx, y + 34.0, DIM);
                p.t(Face::Big, 30.0, &v, cx, y + 64.0, BONE);
            }
            p.para(Face::Mono, 12.0, "Heavy parts push and stand their ground; light ones turn and get away. What is bolted on is what plays. The paint is the club's: TEAM UNIFORM.", x, y + 110.0, w, 3, DIM);
        } else if sub == 0 {
            self.who_page(p, q, x, y, w, low);
        } else if sub == MOODS_ {
            self.expressions(p, &q.look, Suit(d.suit.0), q.temper, d.club as usize, x, y, w, low);
        } else if sub == POSE {
            p.head("HOW THEY STAND WHEN SOMEBODY LOOKS", x, y, w);
            let list: Vec<Choice> = std::iter::once("by temper").chain(STANCES).enumerate().map(|(k, n)| {
                let mut look = q.look;
                look.stance = k as u8;
                (Do::Part(STANCE_, k as i8), n, q.look.stance as usize == k, Some(Want::Body { stance: margins::crew::stands(&look, q.temper), look, suit: Suit(d.suit.0), temper: q.temper, club: d.club as usize }))
            }).collect();
            y = self.shown(p, STANCE_, &list, x, y + 20.0, w, low - y - 70.0, 6) + 10.0;
            p.para(Face::Mono, 12.0, &format!("In the garage, before a game, and wherever else the two of them are shown. By temper it is: {}.", STANCES[q.temper as usize % 4]), x, y, w, 2, DIM);
        } else {
            self.dresses(p, sub, &q.look, Suit(d.suit.0), q.temper, d.club as usize, x, y, w, low);
        }
        // Round and round.
        for (i, (word, by)) in [("<", -1i8), ("FRONT", 0), (">", 1)].into_iter().enumerate() {
            p.button(Do::Next(by), word, p.w - 300.0 + i as f32 * 92.0, p.h - 120.0, 84.0, 42.0, false);
        }
        let _ = l;
    }

    /// One of the tabs of what somebody looks like, with everything there is to choose from: a pilot, or one of the staff.
    #[allow(clippy::too_many_arguments)]
    pub(super) fn dresses(&mut self, p: &mut P, sub: usize, look: &Look, suit: Suit, temper: u32, club: usize, x: f32, mut y: f32, w: f32, low: f32) {
        let groups = ON[sub];
        let open = (self.bay.group as usize).min(groups.len() - 1);
        if groups.len() > 1 {
            let list: Vec<(&str, Do)> = groups.iter().enumerate().map(|(i, g)| (g.0, Do::Slot(GROUP + i as u8))).collect();
            p.tabs(&list, open, x, y - 12.0, 34.0, 11.0);
            y += 44.0;
        }
        // (Nothing to dye.)
        let list: Vec<usize> = groups[open].1.iter().copied().filter(|i| !(*i == 21 && look.ears == 0 || *i == 22 && look.bare)).collect();
        // What the colours need, and what is left for each row of pictures.
        let cols = |n: usize| match n { 0..=4 | 7 | 8 => 4, 5 => 5, 6 => 3, _ => 8 };
        let need: f32 = list.iter().map(|i| { let c = &CHOICES[*i]; if c.names.is_empty() { if c.what.is_empty() { 60.0 } else { 102.0 } } else { 46.0 } }).sum();
        let rows: usize = list.iter().map(|i| CHOICES[*i].names.len()).filter(|n| *n > 0).map(|n| n.div_ceil(cols(n))).sum();
        let one = ((low - y - need) / rows.max(1) as f32).clamp(104.0, if rows == 1 { 290.0 } else { 240.0 });
        for i in list {
            let c = &CHOICES[i];
            let more = c.what.is_empty();
            if more {
                y -= 22.0;
            } else {
                p.head(c.what, x, y, w);
                y += 20.0;
            }
            let own = (c.get)(look);
            if !c.names.is_empty() {
                let shows: Vec<Choice> = c.names.iter().enumerate().map(|(k, n)| {
                    let mut look = *look;
                    if FACE_ONLY.contains(&i) {
                        look.hair = OPEN;
                    }
                    (c.set)(&mut look, k as u8);
                    let want = if WHOLE_BODY.contains(&i) { Want::Body { stance: margins::crew::stands(&look, temper), look, suit, temper, club } } else { Want::Head { look, suit, temper, club, mood: 0 } };
                    (Do::Part(32 + i as u8, k as i8), *n, own as usize == k, Some(want))
                }).collect();
                let n = cols(c.names.len());
                y = self.shown(p, 32 + i as u8, &shows, x, y, w, c.names.len().div_ceil(n) as f32 * one - 8.0, n) + 26.0;
            } else {
                let high = if more { 38.0 } else { 54.0 };
                let from = if more { 90.0 } else { 0.0 };
                let cell = ((w - from) / c.inks.len() as f32 - 8.0).min(74.0);
                if more {
                    let lit = p.place(Do::Part(32 + i as u8, 0), x, y, from - 8.0, high);
                    p.rect(x, y, from - 8.0, high, if lit { LIT } else if own == 0 { BONE } else { PANEL }, 1.0);
                    p.center(Face::Bold, 11.0, "STOCK", x + from * 0.5 - 4.0, y + high * 0.5, if lit || own == 0 { INK } else { BONE });
                }
                for (k, ink) in c.inks.iter().enumerate() {
                    let (cx, k) = (x + from + k as f32 * (cell + 8.0), k + more as usize);
                    let lit = p.place(Do::Part(32 + i as u8, k as i8), cx, y, cell, high);
                    p.rect(cx, y, cell, high, *ink, 1.0);
                    if k == own as usize || lit {
                        p.frame(cx - 4.0, y - 4.0, cell + 8.0, high + 8.0, 3.0, if lit { LIT } else { BONE });
                    }
                }
                y += high + 28.0;
            }
        }
    }

    /// What they feel, and the face they make at it: one of those there are, or put together out of parts.
    #[allow(clippy::too_many_arguments)]
    pub(super) fn expressions(&mut self, p: &mut P, look: &Look, suit: Suit, temper: u32, club: usize, x: f32, y: f32, w: f32, low: f32) {
        let mood = self.bay.mood as usize % 8;
        let own = look.faces[mood];
        let usual = faces::set(temper);
        p.head("WHAT THEY FEEL", x, y, w);
        let mut y = y + 20.0;
        let cw = (w + 8.0) / 4.0 - 8.0;
        for (i, s) in faces::SLOTS.iter().enumerate() {
            let (cx, cy) = (x + (i % 4) as f32 * (cw + 8.0), y + (i / 4) as f32 * 54.0);
            let lit = p.place(Do::Slot(i as u8), cx, cy, cw, 46.0);
            let it = i == mood;
            p.rect(cx, cy, cw, 46.0, if lit { LIT } else if it { BONE } else { PANEL }, 1.0);
            p.fit(Face::Bold, 13.0, &s.name.to_uppercase(), cx + 14.0, cy + 23.0, cw - 34.0, if lit || it { INK } else { BONE });
            if look.faces[i].on > 0 {
                // (This one is their own.)
                p.rect(cx + cw - 16.0, cy + 19.0, 8.0, 8.0, if lit || it { INK } else { LIT }, 1.0);
            }
        }
        y += 108.0;
        p.fit(Face::Mono, 11.0, &faces::SLOTS[mood].when, x, y + 8.0, w - 90.0, DIM);
        p.reset(Do::Reset, x + w - 60.0, y - 4.0, 60.0, self.sure == Some(Do::Reset), own.on > 0);
        y += 34.0;
        let piece = self.bay.piece as usize % PIECES.len();
        let list: Vec<(&str, Do)> = PIECES.iter().enumerate().map(|(i, s)| (*s, Do::Slot(PIECE + i as u8))).collect();
        p.tabs(&list, piece, x, y, 34.0, 11.0);
        y += 50.0;
        // (What shows now, whoever it is from.)
        let now = if own.on > 0 { own } else { Own::like(&usual[mood]) };
        // (Each on their own head, changed in just that.)
        let heads = |s: u8, names: Vec<&'static str>, it: usize| -> Vec<Choice<'static>> {
            names.into_iter().enumerate().map(|(k, n)| {
                let mut look = *look;
                faced(&mut look, temper, mood, s, k as i8);
                (look.wear, look.gear, look.hair) = (0, 3, OPEN);
                let own = if s == EXTRA_ { now.extra >> k & 1 == 1 } else { k == it };
                (Do::Part(s, k as i8), n, own, Some(Want::Head { look, suit, temper, club, mood }))
            }).collect()
        };
        let names = |l: &[(&'static str, faces::Face)]| l.iter().map(|x| x.0).collect::<Vec<_>>();
        let room = low - y;
        match piece {
            0 => {
                let mut names = vec!["by temper"];
                names.extend(faces::LIBRARY.iter().map(|f| f.name));
                let it = if own.on == 0 { 0 } else { faces::LIBRARY.iter().position(|f| Own::like(f) == own).map_or(99, |k| k + 1) };
                y = self.shown(p, WHOLE, &heads(WHOLE, names, it), x, y, w, room - 80.0, 6) + 12.0;
                p.para(Face::Mono, 12.0, &if it == 99 { "This one is put together by hand.".to_string() } else { format!("By temper it is: {}. Any of them can be changed further: eyes, brows, mouth and all the rest, one by one. The shape of their eyes stays theirs.", usual[mood].name) }, x, y, w, 3, DIM);
            }
            1 => { self.shown(p, LOOKS_, &heads(LOOKS_, names(&faces::LOOKS), now.eyes as usize), x, y, w, room, 7); }
            2 => { self.shown(p, FROWNS_, &heads(FROWNS_, names(&faces::FROWNS), now.brows as usize), x, y, w, room, 5); }
            3 => { self.shown(p, MOUTHS_, &heads(MOUTHS_, faces::MOUTHS.map(|m| m.0).to_vec(), now.mouth as usize), x, y, w, room, 7); }
            _ => {
                y += 8.0;
                let one = ((room - 8.0 - 4.0 * 34.0) / 4.0).clamp(100.0, 150.0);
                for (s, what, names, it, cols) in [
                    (FLUSH_, "BLUSH", faces::FLUSH.to_vec(), now.flush, 8),
                    (EXTRA_, "EFFECTS, AS MANY AS YOU LIKE", faces::EXTRA.to_vec(), 0, 8),
                    (HELD_, "HOW THE HEAD IS HELD", faces::HELD.map(|h| h.0).to_vec(), now.held, 8),
                    (SHAKES_, "SHAKING", faces::SHAKES.map(|h| h.0).to_vec(), now.shake, 8),
                ] {
                    p.head(what, x, y, w);
                    y = self.shown(p, s, &heads(s, names, it as usize), x, y + 16.0, w, one, cols) + 14.0;
                }
            }
        }
    }

    /// What their unit does when it has scored.
    #[allow(clippy::too_many_arguments)]
    fn celebration(&mut self, p: &mut P, q: &Person, d: &Dressed, x: f32, y: f32, w: f32, low: f32) {
        p.head("WHEN THEY SCORE", x, y, w);
        let likes = margins::party::likes(q.character as u32);
        let names = std::iter::once("by character").chain(margins::party::NAMES[1..].iter().copied());
        let list: Vec<Choice> = names.enumerate().map(|(k, n)| {
            let kind = if k == 0 { likes[0] } else { k as u32 };
            (Do::Part(PARTY_, k as i8), n, q.party as usize == k, Some(Want::Party { spec: q.spec, paint: d.paint, tag: d.tag.clone(), kind }))
        }).collect();
        let y = self.shown(p, PARTY_, &list, x, y + 20.0, w, low - y - 86.0, 6) + 12.0;
        let list: Vec<&str> = likes.into_iter().map(|k| margins::party::NAMES[k as usize]).collect();
        let what = if q.party > 0 { "Always this one, whoever is watching. The others still come over.".to_string() } else { format!("One of these each time, the first ones more often: {}.", list.join(", ").to_lowercase()) };
        p.para(Face::Mono, 12.0, &what, x, y, w, 3, DIM);
    }

    /// Names to choose from, side by side; where they end.
    #[allow(clippy::too_many_arguments)]
    pub(super) fn options(&self, p: &mut P, slot: u8, names: &[&str], own: u8, x: f32, y: f32, w: f32, cols: usize, one: f32) -> f32 {
        let cw = (w + 8.0) / cols as f32 - 8.0;
        for (i, n) in names.iter().enumerate() {
            let (cx, cy) = (x + (i % cols) as f32 * (cw + 8.0), y + (i / cols) as f32 * one);
            let ch = one - 8.0;
            let lit = p.place(Do::Part(slot, i as i8), cx, cy, cw, ch);
            let it = i == own as usize;
            p.rect(cx, cy, cw, ch, if lit { LIT } else if it { BONE } else { PANEL }, 1.0);
            p.fit(Face::Bold, 13.0, &n.to_uppercase(), cx + 14.0, cy + ch * 0.5, cw - 26.0, if lit || it { INK } else { BONE });
        }
        y + names.len().div_ceil(cols) as f32 * one
    }

    /// Which feeling's face, what of it, or which of a tab's groups.
    pub(super) fn opens_slot(&mut self, k: u8) {
        if k < PIECE { self.bay.mood = k } else if k < GROUP { self.bay.piece = k - PIECE } else { self.bay.group = k - GROUP }
    }

    /// What is chosen there.
    pub(super) fn shapes(&mut self, d: Do) -> Event {
        let Page::Person(u) = self.at else { return Event::Nothing };
        match d {
            Do::Shape => {
                self.bay.shapes = true;
                self.bay.unit = false;
                self.sub.insert(Page::Person(0), 0);
                self.on = None;
                return Event::Nothing;
            }
            Do::Who(unit) => {
                self.bay.unit = unit;
                self.sub.insert(Page::Person(0), 0);
                return Event::Nothing;
            }
            Do::Next(by) => {
                if self.bay.shapes {
                    if by == 0 { self.bay.faces_front() } else { self.bay.turns(by as f32 * std::f32::consts::FRAC_PI_4) }
                }
                return Event::Nothing;
            }
            _ => {}
        }
        if let Do::Slot(k) = d {
            self.opens_slot(k);
            return Event::Nothing;
        }
        if d == Do::Reset && !self.asked(d) {
            return Event::Nothing;
        }
        let mood = self.bay.mood as usize % 8;
        let Some(l) = &mut self.l else { return Event::Nothing };
        let q = l.p_mut(u);
        match d {
            Do::Part(STANCE_, k) => q.look.stance = k as u8,
            Do::Part(PARTY_, k) => q.party = k as u8,
            Do::Part(BONES_, k) => q.bones = Some(k as u8),
            Do::Part(super::who::HOW, k) => {
                self.spoken_of(u, k as usize);
                return Event::Nothing;
            }
            Do::Part(s, k) if s < 7 => q.spec.0[s as usize] = k as u8,
            d if chosen(&mut q.look, q.temper, mood, d) => {}
            _ => return Event::Nothing,
        }
        self.touched();
        Event::Nothing
    }

    /// Who is to stand in the garage.
    pub fn who(&self) -> Option<(Dressed, Option<u8>)> {
        let Page::Person(u) = self.at else { return None };
        self.who_of(self.l.as_ref()?, u)
    }
    fn who_of(&self, l: &League, u: u32) -> Option<(Dressed, Option<u8>)> {
        Some((Dressed::of(l, u), l.p(u).club))
    }
}
