//! Where leagues are kept, how a new one is set up, and the weeks before there is one: everybody in one room, and the
//! jobs handed out one after the other.

use super::pages::{EDGE, P, TOP, color, name};
use super::{AGENCY, about, CLASS, Do, Office, Page, SLOTS};
use crate::kit::{BONE, C, DIM, Face, INK, LIT, LINE, PANEL, RED, ROW, on};
use margins::brand::Sign;
use margins::league::founding::Step;
use margins::league::shape::{DIALS, Dial, SET, SHAPES, When, shaped};
use margins::league::staff::{Coach, ROLES};
use margins::league::{League, Rules, week_name};

/// What is known of a league that isn't open.
pub struct Slot {
    pub year: u32,
    pub week: u32,
    pub games: usize,
    pub you: Option<u8>,
    /// What the club is called there that somebody runs, and its sign: which, in which two colours, with which letters.
    pub club: Option<(String, Sign, [C; 2], String)>,
    pub name: String,
    pub says: String,
    pub step: Option<Step>,
    pub past: Vec<String>,
    pub when: Option<std::time::SystemTime>,
}

impl Slot {
    pub fn of(k: usize) -> Option<Slot> {
        let l = League::load(k)?;
        Some(Slot {
            club: l.you.map(|c| {
                let (b, first) = (l.shows(c), margins::stage::first(c as usize));
                let paint = l.kit(Some(c)).paint;
                // (One that came with a drawn sign keeps it, whatever it wears.)
                (if b.name.is_empty() { first.name.clone() } else { b.name.clone() }, b.sign.clone(), [paint.base, paint.second], if b.short.is_empty() { first.short.clone() } else { b.short.clone() })
            }),
            year: l.year, week: l.week, you: l.you, says: l.rules.says(),
            games: l.past.iter().map(|y| y.games.len()).sum::<usize>() + if l.week > margins::league::FINAL { 0 } else { l.games.iter().filter(|g| g.played.is_some()).count() },
            name: called(&l.name, k),
            step: l.founding.as_ref().map(|f| f.step),
            past: l.past.iter().rev().take(3).map(|y| format!("SEASON {}: {}", y.year, l.nick(y.champion))).collect(),
            when: League::kept(k),
        })
    }
}

/// What a league is called if nobody has said.
pub fn called(n: &str, k: usize) -> String {
    if n.trim().is_empty() { format!("LEAGUE {}", k + 1) } else { n.to_string() }
}

/// How long ago that was.
fn ago(t: Option<std::time::SystemTime>) -> String {
    let Some(s) = t.and_then(|t| t.elapsed().ok()).map(|d| d.as_secs()) else { return "JUST NOW".into() };
    let (n, what) = match s {
        0..=89 => return "JUST NOW".into(),
        90..=5399 => ((s + 30) / 60, "MINUTE"),
        5400..=129599 => ((s + 1800) / 3600, "HOUR"),
        _ => ((s + 43200) / 86400, "DAY"),
    };
    format!("{n} {what}{} AGO", if n == 1 { "" } else { "S" })
}

/// A league that is being thought up.
#[derive(Clone)]
pub struct Plan {
    pub slot: usize,
    pub name: String,
    pub shape: Option<u8>,
    pub rules: Rules,
    pub build: bool,
}
impl Plan {
    pub fn new(slot: usize) -> Plan {
        Plan { slot, name: String::new(), shape: Some(0), rules: shaped(0), build: false }
    }
}

/// How the jobs go by while somebody watches.
pub struct Hire {
    pub t: f32,
    pub speed: u8,
    /// Those handed out while it was watched, the last one at the end.
    pub given: Vec<(u8, u8)>,
    /// Whoever has the job after that one already, and isn't seen yet.
    pub ahead: Option<(u8, u8)>,
}
impl Default for Hire {
    fn default() -> Hire {
        Hire { t: 0.0, speed: 0, given: Vec::new(), ahead: None }
    }
}
pub const SPEEDS: [f32; 3] = [1.0, 2.0, 4.0];
/// The most letters in a name.
pub const LONG: usize = 20;

impl Office {
    /// Somebody writes a name just now.
    pub fn types(&self) -> bool {
        self.typing.is_some()
    }
    /// What they type: letters, one back (`\u{8}`), or the end of it (`\r`; `\u{1b}`: as it was).
    pub fn typed(&mut self, text: &str) {
        let Some((k, mut t)) = self.typing.take() else { return };
        for c in text.chars() {
            match c {
                '\u{1b}' => return,
                '\r' | '\n' | '\t' => return self.named(k, t.trim().to_string()),
                '\u{8}' => drop(t.pop()),
                c if (c.is_ascii_alphanumeric() || " '-.&!#".contains(c)) && t.len() < about::long(k).0 && about::long(k).1 => t.push(c.to_ascii_uppercase()),
                c if c.is_ascii() && !c.is_ascii_control() && !about::long(k).1 && t.len() < about::long(k).0 => t.push(c),
                _ => {}
            }
        }
        self.typing = Some((k, t));
    }
    /// It is called that now.
    pub(super) fn named(&mut self, k: u8, t: String) {
        self.typing = None;
        if k == super::mixer::HEX {
            self.hexed(&t);
        } else if k == super::maker::WORD {
            self.words_it(t);
        } else if k == super::grounds::WORDS {
            self.words_go_there(t);
        } else if k == super::maker::NAME {
            self.names_it(t);
        } else if super::channels::long(k).is_some() {
            self.airs_as(k, t);
        } else if k >= super::who::WHO {
            self.who_is(k, t);
        } else if k >= about::WRITES {
            self.rewritten(k, t);
        } else if self.at == Page::Found {
            self.plan.name = t;
        } else if let Some(mut l) = League::load(k as usize) {
            l.name = t;
            let _ = l.save(k as usize);
            if let Some(s) = self.slots.get_mut(k as usize).and_then(|s| s.as_mut()) {
                s.name = called(&l.name, k as usize);
            }
        }
    }

    /// A line somebody can write in.
    #[allow(clippy::too_many_arguments)]
    pub(super) fn field(&self, p: &mut P, k: u8, what: &str, x: f32, y: f32, w: f32, h: f32) {
        let d = Do::Named(k);
        let lit = p.place(d, x, y, w, h);
        let writes = self.typing.as_ref().filter(|t| t.0 == k);
        p.rect(x, y, w, h, INK, 1.0);
        p.frame(x, y, w, h, 1.6, if lit || writes.is_some() { LIT } else { LINE });
        let t = writes.map_or(what, |t| t.1.as_str());
        let long = p.fit(Face::Bold, 15.0, t, x + 16.0, y + h * 0.5, w - 110.0, BONE);
        if writes.is_some() && (self.clock * 2.0) as u32 % 2 == 0 {
            p.rect(x + 20.0 + long, y + 9.0, 3.0, h - 18.0, LIT, 1.0);
        }
        p.right(Face::Mono, 10.0, if writes.is_some() { "ENTER" } else if k == super::mixer::HEX || k == super::maker::WORD || k == super::grounds::WORDS { "WRITE" } else { "RENAME" }, x + w - 14.0, y + h * 0.5, if lit { LIT } else { DIM });
    }

    // ---- Which league ----
    pub(super) fn start(&mut self, p: &mut P, keys: bool) {
        let k = p.k;
        crate::ui::banner(p.out, 216.0 * k, "FRANCHISE", "MARGINS / RUSSET", (p.w * k, p.h * k), k, p.since);
        let x = 280.0;
        let w = (p.w - x - 64.0).min(1560.0);
        p.t(Face::Big, 64.0, "FRANCHISE MODE", x, 120.0, BONE);
        p.para(Face::Mono, 14.0, "Each slot holds a separate league with its own teams, players and records. The computer runs every team. You can watch or play any game, simulate seasons, or take control of a team at any time.", x, 186.0, w.min(980.0), 4, DIM);
        p.head("YOUR LEAGUES", x, 292.0, w);
        let (cw, h) = ((w - 40.0) / SLOTS as f32, 520.0);
        for i in 0..SLOTS {
            let from = p.out.len();
            let (cx, y) = (x + i as f32 * (cw + 20.0), 322.0);
            let there = self.slots.get(i).and_then(|s| s.as_ref());
            let Some(s) = there else {
                let lit = p.place(Do::New(i as u8), cx, y, cw, h);
                p.rect(cx, y, cw, h, if lit { LIT } else { PANEL }, 1.0);
                if !lit {
                    p.frame(cx, y, cw, h, 1.4, LINE);
                }
                let (ink, dim) = if lit { (INK, INK) } else { (BONE, DIM) };
                p.t(Face::Mono, 12.0, &format!("SLOT {}", i + 1), cx + 28.0, y + 34.0, dim);
                p.t(Face::Big, 58.0, "NEW LEAGUE", cx + 28.0, y + 100.0, ink);
                p.para(Face::Mono, 13.0, "Empty slot. Create a league: choose its size and rules, then generate the rosters or draft them yourself.", cx + 28.0, y + 160.0, cw - 56.0, 5, dim);
                p.rect(cx + cw * 0.5 - 4.0, y + h - 150.0, 8.0, 84.0, if lit { INK } else { LIT }, 1.0);
                p.rect(cx + cw * 0.5 - 42.0, y + h - 112.0, 84.0, 8.0, if lit { INK } else { LIT }, 1.0);
                p.comes(from, cx, y, cw, h, 0.10 + 0.07 * i as f32, LIT);
                continue;
            };
            p.panel(cx, y, cw, h);
            p.t(Face::Mono, 12.0, &format!("SLOT {}", i + 1), cx + 28.0, y + 34.0, DIM);
            p.right(Face::Mono, 12.0, &ago(s.when), cx + cw - 28.0, y + 34.0, DIM);
            p.fit(Face::Big, 54.0, &s.name, cx + 28.0, y + 90.0, cw - 56.0 - if s.you.is_some() { 90.0 } else { 0.0 }, BONE);
            if let (Some(c), Some((_, sign, two, short))) = (s.you, &s.club) {
                let z = p.k;
                crate::kit::sign(p.out, sign, c, *two, short, (cx + cw - 72.0) * z, (y + 104.0) * z, 84.0 * z);
            }
            let step = s.step.map(|s| ["SETUP NOT FINISHED", "STAFF HIRING", "THE FIRST DRAFT"][s as usize].to_string());
            let at = step.unwrap_or_else(|| format!("SEASON {}, {}", s.year, week_name(s.week)));
            p.t(Face::Bold, 14.0, &at, cx + 28.0, y + 144.0, LIT);
            p.fit(Face::Mono, 12.0, &format!("{} GAME{} PLAYED / {}", s.games, if s.games == 1 { "" } else { "S" }, s.club.as_ref().map_or("SPECTATING".into(), |c| format!("YOU CONTROL THE {}", c.0))), cx + 28.0, y + 172.0, cw - 56.0, DIM);
            p.para(Face::Mono, 12.0, &s.says, cx + 28.0, y + 206.0, cw - 56.0, 3, DIM);
            for (j, t) in s.past.iter().enumerate() {
                p.t(Face::Mono, 12.0, t, cx + 28.0, y + 286.0 + 24.0 * j as f32, BONE);
            }
            let name = s.name.clone();
            self.field(p, i as u8, &name, cx + 28.0, y + h - 158.0, cw - 56.0, 46.0);
            let d = Do::Erase(i as u8);
            let sure = self.sure == Some(d);
            let one = cw - 56.0 - 12.0;
            p.button(Do::Load(i as u8), "OPEN", cx + 28.0, y + h - 96.0, one * 0.6, 62.0, true);
            let bx = cx + 40.0 + one * 0.6;
            let lit = p.place(d, bx, y + h - 96.0, one * 0.4, 62.0);
            p.rect(bx, y + h - 96.0, one * 0.4, 62.0, if sure { RED } else if lit { LIT } else { ROW }, 1.0);
            p.center(Face::Bold, 12.0, if sure { "CONFIRM" } else { "DELETE" }, bx + one * 0.2, y + h - if sure { 74.0 } else { 65.0 }, if lit && !sure { INK } else { BONE });
            if sure {
                p.center(Face::Bold, 12.0, "DELETE", bx + one * 0.2, y + h - 56.0, BONE);
            }
            p.comes(from, cx, y, cw, h, 0.10 + 0.07 * i as f32, LIT);
        }
        self.foot(p, keys, &[]);
    }

    // ---- A new one ----
    pub(super) fn found(&mut self, p: &mut P, keys: bool) {
        let plan = self.plan.clone();
        p.t(Face::Big, 46.0, "NEW LEAGUE", EDGE, 54.0, BONE);
        let tw = p.wide(Face::Big, 46.0, "NEW LEAGUE");
        p.t(Face::Mono, 13.0, "RULES MARKED PERMANENT CAN'T BE CHANGED LATER.", EDGE + tw + 34.0, 58.0, DIM);
        p.button(Do::Back, "CANCEL", p.w - EDGE - 220.0, 30.0, 220.0, 48.0, false);
        let bar = 92.0;
        let bottom = p.h - 72.0 - bar;
        // Where it begins, and with whom.
        let left = 470.0f32.min(p.w * 0.27);
        let from = p.out.len();
        p.head("LEAGUE NAME", EDGE, TOP + 10.0, left);
        let what = called(&plan.name, plan.slot);
        self.field(p, plan.slot as u8, &what, EDGE, TOP + 32.0, left, 50.0);
        let mut y = TOP + 118.0;
        p.head("LEAGUE PRESET", EDGE, y, left);
        y += 22.0;
        let one = ((bottom - 14.0 - y - 44.0) / (SHAPES.len() + 2) as f32).min(114.0);
        for (i, (word, about)) in SHAPES.into_iter().enumerate() {
            self.choice(p, Do::Shaped(i as u8), plan.shape == Some(i as u8), word, about, EDGE, y, left, one - 9.0);
            y += one;
        }
        y += 22.0;
        p.head("HOW ROSTERS ARE CREATED", EDGE, y, left);
        y += 22.0;
        for (b, word, about) in [(false, "GENERATE ROSTERS", "Every team gets a full roster and staff. The season starts right away."), (true, "DRAFT FROM SCRATCH", "Edit players, assign the staff and draft every roster.")] {
            self.choice(p, Do::Build(b), plan.build == b, word, about, EDGE, y, left, one - 9.0);
            y += one;
        }
        p.comes(from, EDGE, TOP, left, bottom - TOP, 0.0, LIT);
        let x = EDGE + left + 32.0;
        let from = p.out.len();
        self.dials(p, &plan.rules, None, x, TOP, p.w - EDGE - x, bottom - TOP - 12.0);
        p.comes(from, x, TOP, p.w - EDGE - x, bottom - TOP, 0.06, LIT);
        // What it comes to.
        p.panel(EDGE, bottom, p.w - 2.0 * EDGE, bar - 10.0);
        let bw = 330.0;
        p.para(Face::Bold, 14.0, &plan.rules.says().to_uppercase(), EDGE + 24.0, bottom + 41.0, p.w - 2.0 * EDGE - bw - 60.0, 1, BONE);
        p.button(Do::Begin, if plan.build { "CONTINUE" } else { "START THE SEASON" }, p.w - EDGE - bw - 10.0, bottom + 10.0, bw, bar - 30.0, true);
        self.foot(p, keys, &[]);
    }

    /// One of a few that can be chosen, and what it is.
    #[allow(clippy::too_many_arguments)]
    fn choice(&self, p: &mut P, d: Do, own: bool, word: &str, about: &str, x: f32, y: f32, w: f32, h: f32) {
        let lit = p.place(d, x, y, w, h);
        p.rect(x, y, w, h, if lit { LIT } else if own { BONE } else { PANEL }, 1.0);
        if !lit && !own {
            p.frame(x, y, w, h, 1.4, LINE);
        }
        let (ink, dim) = if lit || own { (INK, INK) } else { (BONE, DIM) };
        p.fit(Face::Wide, 15.0, word, x + 20.0, y + 26.0, w - 70.0, ink);
        p.frame(x + w - 38.0, y + 17.0, 18.0, 18.0, 2.0, ink);
        if own {
            p.rect(x + w - 33.0, y + 22.0, 8.0, 8.0, ink, 1.0);
        }
        p.para(Face::Mono, 11.0, about, x + 20.0, y + 52.0, w - 40.0, 3, dim);
    }

    /// Everything about a league that can be set; `l`: it is this one's, and some of it is settled.
    #[allow(clippy::too_many_arguments)]
    pub(super) fn dials(&self, p: &mut P, r: &Rules, l: Option<&League>, x: f32, y: f32, w: f32, h: f32) {
        // (Two columns: what is played, and what it costs.)
        let split = margins::league::shape::PLAYS;
        let cw = (w - 28.0) * 0.5;
        let heads = |r: std::ops::Range<usize>| DIALS[r].iter().filter(|d| d.head.is_some()).count() as f32;
        let one = [(0..split), (split..SET)].into_iter().map(|c| (h - 40.0 * heads(c.clone())) / c.len() as f32).fold(92.0, f32::min);
        let mut at = [y; 2];
        for (i, d) in DIALS[..SET].iter().enumerate() {
            let c = (i >= split) as usize;
            let cx = x + c as f32 * (cw + 28.0);
            if let Some((head, about)) = d.head {
                p.head(head, cx, at[c] + 10.0, cw);
                let hw = p.wide(Face::Wide, 13.0, head) + 40.0;
                let aw = p.wide(Face::Mono, 11.0, about);
                if hw + aw + 40.0 < cw {
                    p.rect(cx + cw - aw - 14.0, at[c], aw + 14.0, 20.0, INK, 1.0);
                    p.right(Face::Mono, 11.0, about, cx + cw, at[c] + 10.0, DIM);
                }
                at[c] += 30.0;
            }
            self.dial(p, d, i as u8, r, l, cx, at[c], cw, one - 8.0);
            at[c] += one;
            if DIALS.get(i + 1).is_some_and(|d| d.head.is_some()) {
                at[c] += 10.0;
            }
        }
    }

    #[allow(clippy::too_many_arguments)]
    fn dial(&self, p: &mut P, d: &Dial, k: u8, r: &Rules, l: Option<&League>, x: f32, y: f32, w: f32, h: f32) {
        p.panel(x, y, w, h);
        let can = can(d.when, l) && (r.money || !matches!(d.name, "SALARY CAP" | "MINIMUM SALARY" | "LONGEST CONTRACT"));
        let side = 236.0;
        let ink = if can || l.is_some() { BONE } else { DIM };
        p.t(Face::Bold, 14.0, d.name, x + 18.0, y + 22.0, ink);
        let nw = p.wide(Face::Bold, 14.0, d.name);
        let tag = match (l, d.when) {
            (_, When::Never) => RED,
            (Some(_), _) if can => LIT,
            _ => DIM,
        };
        if nw + 50.0 + p.wide(Face::Mono, 10.0, d.when.name()) < w - side {
            p.t(Face::Mono, 10.0, d.when.name(), x + 34.0 + nw, y + 22.0, tag);
        }
        p.para(Face::Mono, 11.0, d.about, x + 18.0, y + 45.0, w - side - 30.0, if h > 74.0 { 2 } else { 1 }, DIM);
        let v = (d.get)(r);
        let bh = (h - 20.0).min(48.0);
        let (bx, by) = (x + w - side, y + (h - bh) * 0.5);
        if d.yes {
            let on_ = v == "YES";
            let dd = Do::Dial(k, 1);
            let lit = can && p.place(dd, bx, by, side - 14.0, bh);
            p.rect(bx, by, side - 14.0, bh, if lit { LIT } else if on_ { BONE } else { ROW }, 1.0);
            p.center(Face::Bold, 15.0, &v, bx + (side - 14.0) * 0.5, by + bh * 0.5, if lit || on_ { INK } else { BONE });
            return;
        }
        let vw = side - 14.0 - 2.0 * bh - 12.0;
        for (i, by_) in [(0, -1i8), (1, 1)] {
            if !can {
                continue;
            }
            let qx = bx + i as f32 * (bh + vw + 12.0);
            let lit = p.place(Do::Dial(k, by_), qx, by, bh, bh);
            p.rect(qx, by, bh, bh, if lit { LIT } else { ROW }, 1.0);
            let (mx, my, c) = (qx + bh * 0.5, by + bh * 0.5, if lit { INK } else { BONE });
            p.rect(mx - 8.0, my - 1.5, 16.0, 3.0, c, 1.0);
            if i == 1 {
                p.rect(mx - 1.5, my - 8.0, 3.0, 16.0, c, 1.0);
            }
        }
        p.rect(bx + bh + 6.0, by, vw, bh, INK, 1.0);
        let size = (22.0 * (vw - 12.0) / p.wide(Face::Big, 22.0, &v).max(1.0)).min(22.0);
        p.center(Face::Big, size, &v, bx + bh + 6.0 + vw * 0.5, by + bh * 0.5, ink);
    }

    // ---- Before there is a league ----
    /// The large card of the first page, while the league is only being built.
    pub(super) fn building(&mut self, p: &mut P, l: &League, x: f32, y: f32, w: f32, h: f32) {
        let Some(f) = &l.founding else { return };
        p.panel(x, y, w, h);
        p.rect(x, y, 10.0, h, LIT, 1.0);
        let (what, text): (&str, &str) = match f.step {
            Step::Setup => ("SETUP", "All players and coaches before they join a team. Open anyone to change their looks, clothes or ratings."),
            Step::Hirings => ("STAFF HIRING", "Every team hires a manager first, then the rest of its staff."),
            Step::Draft => ("THE FIRST DRAFT", "Teams take turns picking players until every roster is full. The pick order reverses every round."),
        };
        p.t(Face::Big, 58.0, what, x + 40.0, y + 62.0, BONE);
        p.para(Face::Mono, 14.0, text, x + 40.0, y + 122.0, w * 0.66, 5, DIM);
        let list: &[(Do, &str)] = match f.step {
            Step::Setup => &[(Do::ToHirings, "CONTINUE TO STAFF HIRING"), (Do::Open(AGENCY), "VIEW ALL PLAYERS AND STAFF")],
            Step::Hirings => &[(Do::Open(Page::Hirings), "WATCH THE HIRINGS"), (Do::HandOut, "FILL ALL JOBS")],
            Step::Draft => &[(Do::Open(CLASS), "OPEN THE DRAFT ROOM"), (Do::See, "FULL SCREEN"), (Do::All, "SIM THE DRAFT")],
        };
        let one = ((w - 54.0 - 12.0 * list.len() as f32) / list.len() as f32).min(360.0);
        for (i, (d, word)) in list.iter().enumerate() {
            p.button(*d, word, x + 40.0 + i as f32 * (one + 12.0), y + h - 82.0, one, 58.0, i == 0);
        }
        // How far it has come.
        let mx = x + w - 40.0;
        for (i, word) in ["SETUP", "STAFF HIRING", "DRAFT"].into_iter().enumerate() {
            let yy = y + 50.0 + i as f32 * 40.0;
            let now = f.step as usize;
            p.rect(mx - 14.0, yy - 7.0, 14.0, 14.0, if i <= now { LIT } else { LINE }, 1.0);
            if i == now {
                p.rect(mx - 10.0, yy - 3.0, 6.0, 6.0, INK, 1.0);
            }
            p.right(Face::Bold, 13.0, word, mx - 28.0, yy, if i == now { BONE } else { DIM });
        }
    }

    /// The jobs are handed out, one after the other.
    pub(super) fn hirings(&mut self, p: &mut P, l: &League, keys: bool) {
        let all = l.clubs.len() * ROLES.len();
        let n = l.founding.as_ref().filter(|f| f.step == Step::Hirings).map_or(all, |f| f.given) - self.hire.ahead.is_some() as usize;
        let mid = p.w * 0.5;
        let seen = self.signing(p, l, n, all);
        if !seen {
            p.rect(0.0, 0.0, p.w, p.h, INK, 1.0);
            p.t(Face::Mono, 14.0, &format!("{n} OF {all}"), EDGE, 54.0, DIM);
            p.cells(EDGE, 74.0, 320.0, 10.0, all, n as f32 / all as f32, LIT);
        }
        if n < all {
            p.button(Do::After, "NEXT", p.w - EDGE - 290.0 - 358.0, 30.0, 122.0, 48.0, false);
            for i in 0..SPEEDS.len() {
                p.button(Do::Speed(i as u8), &format!("{}X", SPEEDS[i]), p.w - EDGE - 290.0 - 226.0 + 72.0 * i as f32, 30.0, 64.0, 48.0, self.hire.speed as usize == i);
            }
            p.button(Do::HandOut, "SKIP TO THE END", p.w - EDGE - 290.0, 30.0, 290.0, 48.0, false);
        }
        if seen {
            if n >= all {
                p.button(Do::Open(super::HOME), "ALL JOBS FILLED. CONTINUE TO THE DRAFT.", p.w - EDGE - 520.0, 30.0, 520.0, 48.0, true);
            }
            return self.foot(p, keys, &[(if keys { "SPACE" } else { "A" }, "NEXT SHOT")]);
        }
        let Some((c, k)) = self.hire.given.last().copied() else {
            p.center(Face::Big, 60.0, "STAFF HIRING", mid, p.h * 0.42, BONE);
            return self.foot(p, keys, &[]);
        };
        let s: &Coach = &l.club(c).staff[k as usize];
        let t = self.hire.t;
        let from = p.out.len();
        // Whose job it is, then who has it.
        let r = 92.0;
        let y = p.h * 0.30;
        p.rect(mid - r, y - r, 2.0 * r, 2.0 * r, color(c), 1.0);
        p.logo(c, mid, y, r * 1.7);
        p.center(Face::Wide, 17.0, &format!("{} OF THE {}", ROLES[k as usize].name(), name(c)), mid, y + r + 40.0, DIM);
        let shown = ((t - 0.18) / 0.35).clamp(0.0, 1.0);
        let name_ = s.name();
        let long: String = name_.chars().take((name_.chars().count() as f32 * shown).ceil() as usize).collect();
        let size = (104.0 * (p.w - 2.0 * EDGE - 80.0) / p.wide(Face::Big, 104.0, &name_).max(1.0)).min(104.0);
        let x0 = mid - p.wide(Face::Big, size, &name_) * 0.5;
        p.t(Face::Big, size, &long, x0, y + r + 116.0, BONE);
        p.center(Face::Mono, 15.0, &format!("{} / {} / {}", if s.woman { "TYPE 2" } else { "TYPE 1" }, s.age, s.town.to_uppercase()), mid, y + r + 190.0, DIM);
        let chips = [s.belief().name.to_string(), format!("{} YEARS OF EXPERIENCE", s.years), format!("WAS {}", s.before.to_uppercase())];
        let ws = chips.each_ref().map(|t| p.wide(Face::Bold, 13.0, t) + 36.0);
        let mut x = mid - (ws.iter().sum::<f32>() + 24.0) * 0.5;
        for (i, (t_, w)) in chips.iter().zip(ws).enumerate() {
            if t > 0.45 + 0.10 * i as f32 {
                p.rect(x, y + r + 220.0, w, 38.0, if i == 0 { color(c) } else { ROW }, 1.0);
                p.t(Face::Bold, 13.0, t_, x + 18.0, y + r + 239.0, if i == 0 { on(color(c)) } else { BONE });
            }
            x += w + 12.0;
        }
        let k_ = p.k;
        crate::kit::comes(p.out, from, [0.0, (y - r) * k_, p.w * k_, (2.0 * r + 300.0) * k_], t, 9.0, k_, color(c));
        // Those before.
        let one = 236.0;
        let y = p.h - 72.0 - 108.0;
        let many = ((p.w - 2.0 * EDGE) / (one + 10.0)) as usize;
        for (i, (c, k)) in self.hire.given.iter().rev().take(many).enumerate() {
            let slide = if i == 0 { (1.0 - t / 0.25).max(0.0) * one } else { 0.0 };
            let x = EDGE + i as f32 * (one + 10.0) - slide;
            p.rect(x, y, one, 92.0, PANEL, 1.0);
            p.rect(x, y, 5.0, 92.0, color(*c), 1.0);
            p.logo(*c, x + 38.0, y + 46.0, 44.0);
            p.fit(Face::Mono, 10.0, ROLES[*k as usize].name(), x + 70.0, y + 32.0, one - 82.0, DIM);
            p.fit(Face::Bold, 13.0, &l.club(*c).staff[*k as usize].name(), x + 70.0, y + 56.0, one - 82.0, BONE);
        }
        if n >= all {
            p.button(Do::Open(super::HOME), "ALL JOBS FILLED. CONTINUE TO THE DRAFT.", p.w - EDGE - 520.0, 30.0, 520.0, 48.0, true);
        }
        self.foot(p, keys, &[]);
    }

    /// The night of the draft: what lies over the picture, and how to get on.
    pub(super) fn night_page(&mut self, p: &mut P, l: &League, keys: bool) {
        let k = p.k;
        // (Anywhere: on to the next shot.)
        p.place(Do::Cut, 0.0, 0.0, p.w, p.h);
        self.nobody_yet(p, l);
        let shows = self.night.has() && !self.night.over;
        if shows {
            self.night.over_it((p.w * k, p.h * k), k, p.out);
        }
        if let Some(w) = self.night.who().filter(|_| shows) {
            // Whose pick it is, in a corner.
            let c = w.night.club;
            let t = format!("ROUND {} / PICK {} OF {}", w.night.pick.round, w.night.n, l.draft.order.len().max(w.night.n as usize));
            let long = p.wide(Face::Mono, 12.0, &t).max(p.wide(Face::Wide, 17.0, name(c))) + 104.0;
            p.rect(EDGE, 26.0, long, 66.0, INK, 0.86);
            p.rect(EDGE, 26.0, 7.0, 66.0, color(c), 1.0);
            p.logo(c, EDGE + 44.0, 59.0, 50.0);
            p.t(Face::Wide, 17.0, name(c), EDGE + 82.0, 47.0, BONE);
            p.t(Face::Mono, 12.0, &t, EDGE + 82.0, 73.0, DIM);
        }
        let mut x = p.w - EDGE;
        for (d, word, w) in [(Do::All, "SIM THE REST", 190.0), (Do::After, "NEXT PICK", 160.0)] {
            x -= w;
            p.button(d, word, x, 26.0, w, 46.0, false);
            x -= 8.0;
        }
        for i in (0..SPEEDS.len()).rev() {
            x -= 56.0;
            p.button(Do::Speed(i as u8), &format!("{}X", SPEEDS[i]), x, 26.0, 56.0, 46.0, self.hire.speed as usize == i);
            x -= 6.0;
        }
        if let Some(w) = self.night.who().filter(|w| shows && !w.why.is_empty()) {
            p.rect(EDGE, 100.0, p.wide(Face::Bold, 12.0, w.why) + 28.0, 30.0, LIT, 1.0);
            p.t(Face::Bold, 12.0, w.why, EDGE + 14.0, 115.0, INK);
        }
        // Who chooses meanwhile, and whose picks are in.
        self.ticker(p, l, 500.0, p.h - super::room::TICKER, p.w - 500.0);
        let y = p.h - 26.0;
        p.rect(0.0, y - 26.0, 500.0, 52.0, INK, 0.72);
        let list = if keys { [("SPACE", "NEXT SHOT"), ("ESC", "OPEN THE DRAFT ROOM")] } else { [("A", "NEXT SHOT"), ("B", "OPEN THE DRAFT ROOM")] };
        let mut x = EDGE;
        for (key, does) in list {
            x += crate::kit::does(p.out, key, does, x * k, y * k, 28.0 * k, 1.0) / k + 26.0;
        }
    }
}

/// Whether something can be changed just now.
pub fn can(w: When, l: Option<&League>) -> bool {
    match (w, l) {
        (_, None) | (When::Always, _) => true,
        (When::Between, Some(l)) => l.between(),
        (When::Never, _) => false,
    }
}
