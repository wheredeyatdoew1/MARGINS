//! The page of somebody of a club's staff: at their desk behind it ([`crate::desk`]), and on it who they are, what they
//! have won, what they write down and whom they work with; and how they look, which can be changed like a pilot's. And
//! the day all of them are taken on, one after the other.

use super::pages::{P, color, name};
use super::person::MOODS_;
use super::{Do, Event, Office, Page, setup};
use crate::desk::{self, Desk, Edit, Sitter};
use crate::kit::{BONE, C, DIM, Face, INK, LIT, LINE, PANEL, RED, ROW, see};
use margins::league::founding::Step;
use margins::league::people::{self, UNITS};
use margins::league::staff::{BREAKING_POINT, Coach, DEVELOPS, GROUPS, JUDGE, MANAGER, OFFICES, POSES, ROLES, Role, SPINE, bond, dials};
use margins::league::{League, coaches, names};
use margins::traits;
use russet_render::UiShape;

const TOP: f32 = 158.0;
const EDGE: f32 = 28.0;
const SUBS: [&str; 4] = ["OVERVIEW", "ACHIEVEMENTS", "NOTEBOOK", "WORKING ON"];
/// What can be changed: the same as of a pilot, and how they stand and where.
const LOOKS: [&str; 10] = ["IDENTITY", "BODY", "FACE", "HAIR", "EYES", "MAKEUP", "OUTFIT", "EXPRESSIONS", "SIGNATURE POSE", "OFFICE"];
const POSE: usize = 8;
const OFFICE: usize = 9;
/// Which of these are chosen ([`Do::Part`] of these).
const POSE_: u8 = 80;
const OFFICE_: u8 = 81;

impl Office {
    pub(super) fn coach(&mut self, p: &mut P, l: &League, club: u8, k: u8, keys: bool) {
        let s = l.club(club).staff[k as usize % ROLES.len()].clone();
        let role = s.role;
        let left = (p.w * 0.52).min(1040.0);
        let (z, w, h) = (p.k, p.w, p.h);
        p.out.push(UiShape { soft: 560.0 * z, ..UiShape::panel(-2.0 * w * z, -2.0 * h * z, (2.0 * w + left - 40.0) * z, 5.0 * h * z, 0.0, see(INK, 0.93)) });
        p.rect(0.0, 0.0, 10.0, 92.0, color(club), 1.0);
        p.logo(club, 68.0, 48.0, 84.0);
        let tx = 128.0;
        p.t(Face::Bold, 13.0, &format!("{} / {}", role.name(), name(club)), tx, 22.0, DIM);
        p.fit(Face::Big, 50.0, &s.name(), tx, 62.0, left - tx - 40.0, BONE);
        if s.is_nobody() {
            return self.foot(p, keys, &[]);
        }
        let changes = self.bay.shapes;
        let tabs: &[&str] = if changes { &LOOKS } else { &SUBS };
        let sub = (self.sub() as usize).min(tabs.len() - 1);
        let list: Vec<(&str, Do)> = tabs.iter().enumerate().map(|(i, t)| (*t, Do::Sub(i as u8))).collect();
        let need: f32 = tabs.iter().map(|t| p.wide(Face::Bold, 12.0, t) + 28.0).sum();
        p.tabs(&list, sub, EDGE, 108.0, 36.0, (12.0 * (left - EDGE) / need).clamp(8.0, 12.0).floor());
        p.rule(EDGE, 144.0, left - EDGE);
        if changes {
            self.recasts(p, l, club, &s, sub, EDGE, TOP + 12.0, left - EDGE - 40.0, p.h - 78.0);
            for (i, (word, by)) in [("<", -1i8), ("FRONT", 0), (">", 1)].into_iter().enumerate() {
                p.button(Do::Next(by), word, p.w - 300.0 + i as f32 * 92.0, p.h - 120.0, 84.0, 42.0, false);
            }
        } else {
            // What can be done with them, and who else there is.
            let menu = 252.0;
            let mut y = TOP;
            p.button(Do::Shape, "CUSTOMIZE", EDGE, y, menu, 56.0, true);
            y += 62.0;
            p.button(Do::Open(Page::Team(club)), "VIEW THE CLUB", EDGE, y, menu, 44.0, false);
            y += 50.0;
            if l.you == Some(club) && k > 0 {
                p.button(Do::Fire(k), if self.sure == Some(Do::Fire(k)) { "SURE?" } else { "LET THEM GO" }, EDGE, y, menu, 44.0, false);
                y += 50.0;
            }
            y += 26.0;
            p.head("THE STAFF", EDGE, y, menu);
            y += 18.0;
            for (i, r) in ROLES.into_iter().enumerate() {
                let own = i == k as usize;
                let lit = p.place(Do::Open(Page::Coach(club, i as u8)), EDGE, y, menu, 52.0);
                p.rect(EDGE, y, menu, 52.0, if lit { LIT } else if own { BONE } else { PANEL }, 1.0);
                let (ink, dim) = if lit || own { (INK, INK) } else { (BONE, DIM) };
                p.fit(Face::Mono, 10.0, r.name(), EDGE + 16.0, y + 16.0, menu - 26.0, dim);
                p.fit(Face::Bold, 13.0, &l.club(club).staff[i].name(), EDGE + 16.0, y + 35.0, menu - 26.0, ink);
                y += 57.0;
            }
            let (x, w) = (EDGE + menu + 24.0, left - EDGE - menu - 24.0);
            let h = p.h - 72.0 - TOP;
            match sub {
                0 => self.coach_is(p, l, club, &s, x, TOP, w, h),
                1 => self.coach_won(p, l, club, k, x, TOP, w, h),
                2 => self.coach_writes(p, l, club, k, x, TOP, w, h),
                _ => self.coach_works(p, l, &s, x, TOP, w, h),
            }
        }
        self.foot(p, keys, &[("MOUSE", if changes { "TURN THEM" } else { "LOOK ROUND" })]);
        if let Some(t) = self.desk.loads {
            self.card(p, club, &s.name(), &format!("{} / {}", role.name(), name(club)), &["OFFICE", "SIGN", "COACH"], self.desk.done, t);
        }
    }

    /// Who they are.
    #[allow(clippy::too_many_arguments)]
    fn coach_is(&mut self, p: &mut P, l: &League, club: u8, s: &Coach, x: f32, y: f32, w: f32, h: f32) {
        let facts = [("AGE", s.age.to_string()), ("IN THE GAME", format!("{} YEARS", s.years)), ("HERE SINCE", format!("SEASON {}", s.since)), ("BEFORE", s.before.clone())];
        let one = w / 4.0;
        for (i, (word, v)) in facts.iter().enumerate() {
            p.t(Face::Mono, 11.0, word, x + i as f32 * one, y + 6.0, DIM);
            p.fit(Face::Big, 26.0, v, x + i as f32 * one, y + 36.0, one - 14.0, BONE);
        }
        p.fit(Face::Mono, 12.0, &format!("{}{}", if s.town.is_empty() { String::new() } else { format!("FROM {} / ", s.town) }, s.said()).to_uppercase(), x, y + 74.0, w, DIM);
        let mut yy = p.para(Face::Mono, 13.0, &coaches::bio(s), x, y + 104.0, w, 7, BONE) + 22.0;
        // What they believe in, and what they are like.
        let half = (w - 12.0) * 0.5;
        for (i, (word, v)) in [("BELIEVES IN", s.belief().name), ("TEMPERAMENT", s.temperament().name)].into_iter().enumerate() {
            let cx = x + i as f32 * (half + 12.0);
            p.rect(cx, yy, half, 74.0, if i == 0 { BONE } else { PANEL }, 1.0);
            p.t(Face::Mono, 11.0, word, cx + 16.0, yy + 20.0, if i == 0 { INK } else { DIM });
            p.fit(Face::Big, 26.0, v, cx + 16.0, yy + 49.0, half - 30.0, if i == 0 { INK } else { BONE });
        }
        yy += 100.0;
        let end = y + h;
        let bars = |p: &mut P, x: f32, yy: f32, w: f32, list: &[(&str, f32)]| {
            for (i, (word, v)) in list.iter().enumerate() {
                let y = yy + i as f32 * 34.0;
                if y + 18.0 < end {
                    p.fit(Face::Mono, 11.0, word, x, y, w, DIM);
                    p.cells(x, y + 10.0, w, 7.0, 24, *v, BONE);
                }
            }
        };
        let (a, b): (Vec<(&str, f32)>, Vec<(&str, f32)>) = match s.role {
            Role::Manager => (MANAGER.iter().copied().zip(s.is).collect(), GROUPS.iter().copied().zip(s.values).collect()),
            r => (SPINE.iter().copied().zip(s.is).collect(), dials(r).iter().copied().zip(s.dials).chain(if r == Role::Head { UNITS.iter().copied().zip(s.hands_on).collect::<Vec<_>>() } else { Vec::new() }).collect()),
        };
        p.head(if s.role == Role::Manager { "AS A MANAGER" } else { "AS A COACH" }, x, yy, half);
        p.head(match s.role { Role::Manager => "WHAT A POSITION IS WORTH TO THEM", _ => "HOW THEY CALL A GAME" }, x + half + 12.0, yy, half);
        bars(p, x, yy + 28.0, half, &a);
        bars(p, x + half + 12.0, yy + 28.0, half, &b);
        if s.role != Role::Manager {
            let my = yy + 28.0 + 34.0 * a.len() as f32 + 14.0;
            if my + 40.0 < end {
                p.head("WITH THE MANAGER", x, my, half);
                p.t(Face::Big, 28.0, bond(s.stands), x, my + 36.0, if s.stands < BREAKING_POINT || s.at_risk() { RED } else if s.stands > 0.68 { LIT } else { BONE });
            }
        }
        let _ = (l, club, JUDGE, DEVELOPS);
    }

    /// What they have won, and how it went since they came.
    #[allow(clippy::too_many_arguments)]
    fn coach_won(&mut self, p: &mut P, l: &League, club: u8, k: u8, x: f32, y: f32, w: f32, h: f32) {
        let all = coaches::feats(l, club, k as usize);
        let s = &l.club(club).staff[k as usize];
        let count = |t: &str| s.honors.iter().filter(|n| n.text == t).count();
        let r = l.times(club).iter().filter(|t| t.year >= s.since).fold([0u32; 3], |a, t| [a[0] + t.row.won, a[1] + t.row.lost, a[2] + t.row.tied]);
        let facts = [("CHAMPIONS", count("CHAMPION").to_string()), ("COACH OF THE YEAR", count("COACH OF THE YEAR").to_string()), ("RECORD HERE", format!("{}-{}{}", r[0], r[1], if r[2] > 0 { format!("-{}", r[2]) } else { String::new() }))];
        let one = (w - 24.0) / 3.0;
        for (i, (word, v)) in facts.iter().enumerate() {
            let cx = x + i as f32 * (one + 12.0);
            let some = i < 2 && v != "0";
            p.rect(cx, y, one, 96.0, if some { LIT } else { PANEL }, 1.0);
            p.fit(Face::Mono, 11.0, word, cx + 16.0, y + 22.0, one - 28.0, if some { INK } else { DIM });
            p.fit(Face::Big, 44.0, v, cx + 16.0, y + 62.0, one - 28.0, if some { INK } else { BONE });
        }
        let (y, h) = (y + 126.0, h - 126.0);
        p.head("ON THE WALL", x, y, w);
        let (y, h) = (y + 20.0, h - 20.0);
        let one = 42.0;
        let shown = (h / one) as usize;
        let first = self.from(all.len(), shown);
        for (i, f) in all.iter().skip(first).take(shown).enumerate() {
            let yy = y + i as f32 * one;
            p.rect(x, yy, w - 14.0, one - 5.0, if f.large { LIT } else { PANEL }, 1.0);
            let (ink, dim) = if f.large { (INK, INK) } else { (BONE, DIM) };
            p.t(Face::Mono, 11.0, &f.when, x + 16.0, yy + 18.5, dim);
            p.fit(Face::Bold, 13.0, &f.what, x + 116.0, yy + 18.5, w - 146.0, ink);
        }
        self.more_(p, all.len(), first, shown, x + w, y, h);
    }

    /// What they write down after a game.
    #[allow(clippy::too_many_arguments)]
    fn coach_writes(&mut self, p: &mut P, l: &League, club: u8, k: u8, x: f32, y: f32, w: f32, h: f32) {
        let all = coaches::notes(l, club, k as usize);
        if all.is_empty() {
            p.t(Face::Mono, 13.0, "NOTHING IS WRITTEN IN IT YET.", x, y + 20.0, DIM);
            return;
        }
        // (The last page is open first.)
        let open = if self.old < all.len() { self.old } else { 0 };
        let (sw, one) = (176.0, 34.0);
        let shown = (h / one) as usize;
        let first = self.from(all.len(), shown);
        for (i, g) in all.iter().enumerate().skip(first).take(shown) {
            let yy = y + (i - first) as f32 * one;
            let own = i == open;
            let lit = p.place(Do::Old(i as u16), x, yy, sw, one - 4.0);
            p.rect(x, yy, sw, one - 4.0, if lit { LIT } else if own { BONE } else { PANEL }, 1.0);
            p.fit(Face::Bold, 11.0, g.what.split(" AGAINST").next().unwrap_or(""), x + 12.0, yy + 15.0, 62.0, if lit || own { INK } else { BONE });
            p.fit(Face::Mono, 10.0, g.what.split("AGAINST ").nth(1).unwrap_or(""), x + 78.0, yy + 15.0, sw - 88.0, if lit || own { INK } else { DIM });
        }
        self.more_(p, all.len(), first, shown, x + sw + 8.0, y, h);
        self.leaf(p, &all[open], x + sw + 24.0, y, w - sw - 24.0, h);
    }

    /// Whom they work with, and on what.
    #[allow(clippy::too_many_arguments)]
    fn coach_works(&mut self, p: &mut P, l: &League, s: &Coach, x: f32, y: f32, w: f32, h: f32) {
        let what = match s.role { Role::Manager => "PAYS FOR FIRST", Role::Head => "BUILDS AROUND", _ => "PUTS FIRST" };
        p.head(what, x, y, w);
        let mut yy = p.para(Face::Big, 26.0, &coaches::puts_first(s), x, y + 34.0, w, 3, BONE) + 24.0;
        let Some(club) = l.clubs.iter().position(|c| c.staff.iter().any(|x| x.number() == s.number())) else { return };
        let staff = &l.club(club as u8).staff;
        // (A manager and a head coach have the coordinators do it: everybody those work with.)
        let theirs: Vec<(&Coach, margins::league::staff::Project)> = staff.iter().skip(2).filter(|c| matches!(s.role, Role::Manager | Role::Head) || c.role == s.role).flat_map(|c| c.projects.iter().map(move |q| (c, *q))).collect();
        let own = !matches!(s.role, Role::Manager | Role::Head);
        p.head(&if own { format!("WORKS WITH {} OF {}", s.projects.len(), s.at_once) } else { format!("THE COORDINATORS WORK WITH {}", theirs.len()) }, x, yy, w);
        yy += 22.0;
        if theirs.is_empty() {
            p.para(Face::Mono, 13.0, if l.founding.is_some() { "Nobody yet: there is nobody on the roster." } else { "Nobody just now. They look for somebody at the end of every week." }, x, yy + 8.0, w, 2, DIM);
            return;
        }
        let one = 62.0;
        let shown = (((y + h - yy) / one) as usize).max(1);
        let first = self.from(theirs.len(), shown);
        for (i, (c, q)) in theirs.iter().skip(first).take(shown).enumerate() {
            let (yy, m) = (yy + i as f32 * one, l.p(q.uid));
            let lit = p.place(Do::Open(Page::Person(q.uid)), x, yy, w - 14.0, one - 6.0);
            p.rect(x, yy, w - 14.0, one - 6.0, if lit { LIT } else { PANEL }, 1.0);
            let (ink, dim) = if lit { (INK, INK) } else { (BONE, DIM) };
            p.t(Face::Big, 22.0, m.pos.short(), x + 16.0, yy + 28.0, dim);
            p.fit(Face::Bold, 15.0, &m.name(), x + 76.0, yy + 19.0, w * 0.44, ink);
            p.fit(Face::Mono, 11.0, &format!("{} WEEK{}{}", q.weeks, if q.weeks == 1 { "" } else { "S" }, if own { String::new() } else { format!(" WITH {}", c.short().to_uppercase()) }), x + 76.0, yy + 39.0, w * 0.44, dim);
            // (Which of the traits that matter to them has the furthest to go.)
            let list: Vec<usize> = c.works.iter().map(|t| *t as usize % traits::COUNT).collect();
            if let Some(t) = m.pos.weights().iter().map(|k| k.0).filter(|t| list.contains(t)).max_by(|a, b| m.gap[*a].total_cmp(&m.gap[*b])) {
                p.fit(Face::Mono, 11.0, traits::NAMES[t], x + w * 0.62, yy + 19.0, w * 0.34, dim);
                p.fit(Face::Bold, 12.0, people::sure(m.gap[t]), x + w * 0.62, yy + 39.0, w * 0.34, ink);
            }
        }
        self.more_(p, theirs.len(), first, shown, x + w, yy, y + h - yy);
    }

    // ---- How they look ----
    #[allow(clippy::too_many_arguments)]
    fn recasts(&mut self, p: &mut P, l: &League, club: u8, s: &Coach, sub: usize, x: f32, y: f32, w: f32, low: f32) {
        let suit = desk::suit(&l.kit(Some(club)).paint);
        let look = s.looks();
        match sub {
            0 => self.coach_who(p, s, x, y, w, low),
            MOODS_ => self.expressions(p, &look, suit, s.temper(), club as usize, x, y, w, low),
            POSE | OFFICE => {
                let (what, names, own, slot, text): (&str, &[&str], usize, u8, String) = if sub == POSE {
                    ("HOW THEY STAND AT THEIR DESK", &POSES, s.pose as usize, POSE_, format!("By temperament it is: {}. Whoever has nearly lost the manager looks it, unless you say otherwise.", POSES[Coach { pose: 0, ..s.clone() }.stands_like()]))
                } else {
                    ("WHERE THEY WORK", &OFFICES, s.office as usize, OFFICE_, format!("By temperament it is: {}. The club's sign and colors are in all of them.", OFFICES[Coach { office: 0, ..s.clone() }.sits_in()]))
                };
                p.head(what, x, y, w);
                let mut list = vec!["by temperament"];
                list.extend(names);
                let y = self.options(p, slot, &list, own as u8, x, y + 22.0, w, 3, 62.0) + 14.0;
                p.para(Face::Mono, 12.0, &text, x, y, w, 3, DIM);
            }
            _ => self.dresses(p, sub, &look, suit, s.temper(), club as usize, x, y, w, low),
        }
    }

    /// Something about how they look has been chosen.
    pub(super) fn recast(&mut self, d: Do) -> Event {
        let Page::Coach(c, k) = self.at else { return Event::Nothing };
        match d {
            Do::Shape => {
                self.bay.shapes = true;
                self.sub.insert(Page::Coach(0, 0), 1);
                self.on = None;
                return Event::Nothing;
            }
            Do::Next(by) => {
                if by == 0 { self.desk.faces_front() } else { self.desk.turns(by as f32 * std::f32::consts::FRAC_PI_4) }
                return Event::Nothing;
            }
            Do::Slot(k) => {
                self.opens_slot(k);
                return Event::Nothing;
            }
            Do::Reset if !self.asked(d) => return Event::Nothing,
            _ => {}
        }
        let mood = self.bay.mood as usize % 8;
        let Some(l) = &mut self.l else { return Event::Nothing };
        let s = &mut l.clubs[c as usize].staff[k as usize];
        match d {
            Do::Part(POSE_, k) => s.pose = k as u8,
            Do::Part(OFFICE_, k) => s.office = k as u8,
            Do::Part(super::who::HOW, k) => s.says = super::who::USUAL[k as usize % 3].into(),
            _ => {
                let (mut look, temper) = (s.looks(), s.temper());
                if !super::person::chosen(&mut look, temper, mood, d) {
                    return Event::Nothing;
                }
                s.look = margins::crew::Look { made: 1, ..look };
            }
        }
        self.touched();
        Event::Nothing
    }

    /// How near one is to them, by what of them is being changed.
    fn nears(&self) -> Edit {
        if !self.bay.shapes {
            return Edit::Desk;
        }
        match self.sub() as usize {
            2..=5 => Edit::Head(8),
            6 if matches!(self.bay.group, 1 | 2) => Edit::Head(8),
            MOODS_ => Edit::Head(self.bay.mood as usize % 8),
            POSE | OFFICE => Edit::Desk,
            _ => Edit::Whole,
        }
    }
    /// Has whoever the page is about made.
    pub(super) fn seats(&mut self) {
        let (Page::Coach(c, k), Some(l)) = (self.at, &self.l) else { return };
        if !l.club(c).staff[k as usize].is_nobody() {
            self.desk.about(Sitter::of(l, c, k as usize));
            self.desk.edit = self.nears();
        }
    }

    // ---- The day they are taken on ----
    /// The next job goes to somebody, once the one before has had their say. (Whoever comes after them already has theirs:
    /// so they can be made while nobody has to wait for it.)
    pub(super) fn hires(&mut self, dt: f32) {
        let fast = dt.min(0.1) * setup::SPEEDS[self.hire.speed as usize % 3];
        self.hire.t += fast;
        self.desk.step(fast);
        if !self.hire.given.is_empty() && !self.desk.over {
            return;
        }
        if self.hire.given.is_empty() && self.hire.t < 0.4 {
            return;
        }
        let next = |o: &mut Office| o.l.as_mut().filter(|l| l.step_is(Step::Hirings)).and_then(|l| l.hires()).map(|(c, k)| (c, k as u8));
        let Some(now) = self.hire.ahead.take().or_else(|| next(self)) else { return };
        self.hire.given.push(now);
        self.hire.ahead = next(self);
        self.hire.t = 0.0;
        self.touched();
        let Some(l) = &self.l else { return };
        // (Everybody's manager and head coach have the time to say all of it, and so has all of one's own staff.)
        let short = |(c, k): (u8, u8)| k > 1 && l.you != Some(c);
        self.desk.shows(Sitter::of(l, now.0, now.1 as usize), short(now), true);
        if let Some(a) = self.hire.ahead {
            self.desk.shows(Sitter::of(l, a.0, a.1 as usize), short(a), false);
        }
        if l.step_is(Step::Draft) {
            self.save();
        }
    }
    /// The rest of them, all at once.
    pub(super) fn hired(&mut self) {
        self.desk.forgets();
        self.hire.ahead = None;
    }

    /// What lies over the picture of it; false: there is none yet.
    pub(super) fn signing(&mut self, p: &mut P, l: &League, n: usize, all: usize) -> bool {
        if !self.desk.started() {
            return false;
        }
        let Some((c, k)) = self.hire.given.last().copied() else { return false };
        // (Anywhere: on to the next shot.)
        p.place(Do::Cut, 0.0, 0.0, p.w, p.h);
        let z = p.k;
        self.desk.over_it((p.w * z, p.h * z), z, p.out);
        let s = &l.club(c).staff[k as usize];
        let t = format!("{} / {n} OF {all}", ROLES[k as usize].name());
        let long = p.wide(Face::Mono, 12.0, &t).max(p.wide(Face::Wide, 17.0, name(c))) + 104.0;
        p.rect(EDGE, 26.0, long, 66.0, INK, 0.86);
        p.rect(EDGE, 26.0, 7.0, 66.0, color(c), 1.0);
        p.logo(c, EDGE + 44.0, 59.0, 50.0);
        p.t(Face::Wide, 17.0, name(c), EDGE + 82.0, 47.0, BONE);
        p.t(Face::Mono, 12.0, &t, EDGE + 82.0, 73.0, DIM);
        // Who they are, along the lower edge.
        let y = p.h - 72.0 - 74.0;
        let facts = [("BELIEVES IN", s.belief().name.to_string()), ("TEMPERAMENT", s.temperament().name.into()), ("IN THE GAME", format!("{} YEARS", s.years)), ("BEFORE", s.before.clone())];
        let mut x = EDGE;
        for (i, (word, v)) in facts.iter().enumerate() {
            let w = p.wide(Face::Bold, 14.0, v).max(p.wide(Face::Mono, 10.0, word)) + 32.0;
            if self.hire.t > 0.35 + 0.12 * i as f32 {
                p.rect(x, y, w, 58.0, if i == 0 { color(c) } else { INK }, if i == 0 { 1.0 } else { 0.84 });
                let ink: C = if i == 0 { crate::kit::on(color(c)) } else { BONE };
                p.t(Face::Mono, 10.0, word, x + 16.0, y + 18.0, if i == 0 { ink } else { DIM });
                p.t(Face::Bold, 14.0, v, x + 16.0, y + 38.0, ink);
            }
            x += w + 8.0;
        }
        true
    }
    const _DESK: fn(&Desk) -> bool = Desk::started;
}

const _: (C, C, f32) = (LINE, ROW, 0.0);
const _: &str = names::THEY;
