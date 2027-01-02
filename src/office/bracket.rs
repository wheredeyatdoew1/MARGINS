//! Everybody who plays on after the season, as a tournament is always drawn: each table's rounds from one side of the
//! page, the final in the middle, and a line from every pairing to where its winner goes. A pairing can be chosen: a game
//! that is over opens, one that is still to come asks what is to be done about it.

use super::pages::{EDGE, P, TOP, color, name, short};
use super::{Do, Office, Page};
use crate::kit::{BONE, C, DIM, Face, INK, LIT, LINE, PANEL, ROW, on};
use margins::league::shape::{Spot, Tie};
use margins::league::{DAYS, FINAL, HALVES, League, OPENING, week_name};

/// What is asked about on top of everything else.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Asks {
    /// A game that hasn't been played.
    Game(u32),
    /// Every game of this round that is left.
    Round,
}

/// How far up a page ends (the keys are below it).
const FOOT: f32 = 72.0;

/// The games of this round that are left.
pub(super) fn left(l: &League) -> Vec<u32> {
    if !(OPENING..=FINAL).contains(&l.week) {
        return Vec::new();
    }
    let mut v: Vec<(u32, u32)> = l.games.iter().filter(|g| g.week == l.week && g.played.is_none()).map(|g| (g.day, g.id)).collect();
    v.sort_unstable();
    v.into_iter().map(|g| g.1).collect()
}

impl Office {
    pub(super) fn chances(&mut self, p: &mut P, l: &League) {
        let (x, w) = (EDGE, p.w - 2.0 * EDGE);
        let sub = self.sub().min(1);
        p.tabs(&[("BRACKET", Do::Sub(0)), ("THE HUNT", Do::Sub(1))], sub as usize, x, TOP, 38.0, 13.0);
        let (y, h) = (TOP + 58.0, p.h - FOOT - TOP - 58.0);
        if sub == 1 {
            // (Every place in the tables, and who is sure of one.)
            let n = l.rules.halves as usize;
            let one = ((w - 40.0 * (n - 1) as f32) / n as f32).min(820.0);
            for k in 0..n {
                self.hunt(p, l, k, x + k as f32 * (one + 40.0), y, one, h);
            }
            return;
        }
        // What can be done about this round.
        let still = left(l);
        let says = if l.week <= l.rules.weeks() {
            "PLAYOFFS IF THE SEASON ENDED TODAY".to_string()
        } else if l.week > FINAL {
            format!("SEASON {} / FINISHED", l.year)
        } else {
            match still.len() {
                0 => format!("{} / ALL GAMES PLAYED", week_name(l.week)),
                1 => format!("{} / 1 GAME LEFT", week_name(l.week)),
                n => format!("{} / {n} GAMES LEFT", week_name(l.week)),
            }
        };
        p.t(Face::Mono, 12.0, &says, x + 260.0, TOP + 19.0, DIM);
        if !still.is_empty() {
            p.button(Do::Round, &format!("SIM THE ROUND ({})", still.len()), x + w - 250.0, TOP, 250.0, 38.0, true);
        } else if (OPENING..=FINAL).contains(&l.week) {
            p.button(Do::Week, if l.week == FINAL { "END THE SEASON" } else { "NEXT ROUND" }, x + w - 250.0, TOP, 250.0, 38.0, true);
        }
        self.bracket(p, l, x, y, w, h);
    }

    fn bracket(&mut self, p: &mut P, l: &League, x: f32, y: f32, w: f32, h: f32) {
        let all = l.bracket();
        let n = all.len() - 1;
        // (The lines need room between the columns, and the final is the largest.)
        let cols = 2.0 * n as f32;
        let cw = ((w - 270.0) / cols.max(1.0) - 34.0).min(360.0);
        let mid = (w - cols * (cw + 34.0)).min(440.0);
        let gap = if n == 0 { 0.0 } else { (w - mid) / cols - cw };
        let x = if n == 0 { x + (w - mid) * 0.5 } else { x };
        let w = if n == 0 { mid } else { w };
        // (Whole names if there is room for the longest one beside a score; else letters, for everybody.)
        let whole = all.iter().flatten().flat_map(|t| t.two).filter_map(|s| s.club).all(|c| p.wide(Face::Bold, 13.0, name(c)) <= cw - 80.0 - 40.0);
        let head = 30.0;
        let (ty, th) = (y + head, h - head);
        let most = all[0].len() / 2;
        let bh = if most == 0 { 0.0 } else { (th / most as f32 - 18.0).min(132.0) };
        let cy = ty + th * 0.5;
        let own = |t: &Tie| l.you.is_some_and(|c| t.two.iter().any(|s| s.club == Some(c)));
        for (r, ties) in all[..n].iter().enumerate() {
            let half = ties.len() / 2;
            for (i, t) in ties.iter().enumerate() {
                let (left, k) = (i < half, i % half);
                let at = |r: usize, k: usize, of: usize| -> [f32; 2] {
                    let bx = if left { x + r as f32 * (cw + gap) } else { x + w - cw - r as f32 * (cw + gap) };
                    [bx, ty + th * (k as f32 + 0.5) / of as f32]
                };
                let [bx, by] = at(r, k, half);
                if k == 0 {
                    let word = week_name(t.week);
                    if left { p.t(Face::Wide, 11.0, &word, bx, y + 8.0, DIM) } else { p.right(Face::Wide, 11.0, &word, bx + cw, y + 8.0, DIM) };
                }
                // To where its winner goes: in the colour of whoever that is.
                let won = if t.off() { t.two.iter().find(|s| !s.nobody).and_then(|s| s.club) } else { t.game.and_then(|g| l.game(g)).and_then(|g| g.winner()) };
                let c: C = won.map_or(LINE, color);
                let thick = if won.is_some() { 3.0 } else { 1.6 };
                let from = if left { bx + cw } else { bx };
                let way = if left { 1.0 } else { -1.0 };
                let turn = from + way * gap * 0.5;
                if r + 1 < n {
                    let [_, ny] = at(r + 1, k / 2, half / 2);
                    p.line([from, by], [turn, by], thick, c, 1.0);
                    p.line([turn, by], [turn, ny], thick, c, 1.0);
                    p.line([turn, ny], [from + way * gap, ny], thick, c, 1.0);
                } else {
                    p.line([from, by], [from + way * gap, by], thick, c, 1.0);
                }
                self.pairing(p, l, t, [bx, by - bh * 0.5, cw, bh], own(t), whole);
            }
        }
        // Where the two sides meet.
        let fx = x + n as f32 * (cw + gap);
        let last = all[n][0];
        let fh = 236.0;
        let champion = l.past.last().filter(|_| l.week > FINAL).map(|q| q.champion).or_else(|| last.game.and_then(|g| l.game(g)).and_then(|g| g.winner()));
        self.the_final(p, l, &last, fx, cy - fh * 0.5, mid, fh);
        if l.rules.halves == 2 {
            for (k, word) in HALVES.iter().enumerate() {
                let tx = if k == 0 { fx } else { fx + mid };
                if k == 0 { p.t(Face::Big, 30.0, word, tx, y + 12.0, BONE) } else { p.right(Face::Big, 30.0, word, tx, y + 12.0, BONE) };
            }
        }
        if let Some(c) = champion {
            // (Above the final, as large as there is room for.)
            let (ch, top) = (((th - fh) * 0.5 - 52.0).min(300.0), cy - fh * 0.5 - 20.0);
            let k = color(c);
            p.rect(fx, top - ch, mid, ch, k, 1.0);
            p.logo(c, fx + mid * 0.5, top - ch * 0.58, (ch * 0.62).min(mid * 0.7));
            p.center(Face::Wide, 11.0, if l.week > FINAL { "CHAMPIONS" } else { "CHAMPIONS" }, fx + mid * 0.5, top - ch + 18.0, on(k));
            let word = p.wide(Face::Big, 32.0, name(c)).min(mid - 24.0);
            p.fit(Face::Big, 32.0, name(c), fx + (mid - word) * 0.5, top - 26.0, mid - 24.0, on(k));
        }
    }

    /// One pairing: what is known of it in a line, and the two below each other.
    fn pairing(&self, p: &mut P, l: &League, t: &Tie, [x, y, w, h]: [f32; 4], own: bool, whole: bool) {
        if t.off() {
            // (Nobody to play: a round off.)
            let rh = (h * 0.5 - 4.0).min(50.0);
            let ry = y + (h - rh) * 0.5;
            let s = t.two.iter().find(|s| !s.nobody).copied().unwrap_or_default();
            let lit = s.club.is_some_and(|c| p.place(Do::Open(Page::Team(c)), x, ry, w, rh));
            p.rect(x, ry, w, rh, if lit { LIT } else { PANEL }, 1.0);
            self.side_of(p, &s, [x, ry, w, rh], Some("BYE"), lit, false, whole);
            return;
        }
        let g = t.game.and_then(|g| l.game(g));
        let lit = g.is_some_and(|g| p.place(if g.played.is_some() { Do::Open(Page::Game(g.id)) } else { Do::Tie(g.id) }, x, y, w, h));
        let now = g.is_some_and(|g| g.played.is_none() && g.day == l.day);
        let strip = 24.0;
        let rh = (h - strip) * 0.5;
        p.rect(x, y, w, h, if lit { ROW } else { PANEL }, 1.0);
        let what = g.map_or("OPEN", |g| if g.played.is_some() { "FINAL" } else if now { "TODAY" } else { DAYS[g.day as usize % 7] });
        p.t(Face::Mono, 10.0, what, x + 12.0, y + strip * 0.5, if now { LIT } else { DIM });
        if own {
            p.right(Face::Bold, 10.0, "YOU", x + w - 12.0, y + strip * 0.5, LIT);
        }
        let win = g.and_then(|g| g.winner());
        for (i, s) in t.two.iter().enumerate() {
            let score = g.and_then(|g| g.played.as_ref().map(|q| q.score[g.side(s.club.unwrap_or(0))].to_string()));
            let out = win.is_some() && win != s.club;
            // (Before there is a game, each of them leads to its club.)
            let lit = g.is_none() && s.club.is_some_and(|c| p.place(Do::Open(Page::Team(c)), x, y + strip + i as f32 * rh, w, rh));
            if lit {
                p.rect(x, y + strip + i as f32 * rh, w, rh, LIT, 1.0);
            }
            self.side_of(p, s, [x, y + strip + i as f32 * rh, w, rh], score.as_deref(), lit, out, whole);
        }
        p.rule(x, y + strip + rh, w);
        p.frame(x, y, w, h, if lit || now { 2.0 } else { 1.2 }, if lit || now { LIT } else { LINE });
    }

    /// One of the two: its colour, how it came in, who it is, and how many points or that it has nobody to play.
    #[allow(clippy::too_many_arguments)]
    fn side_of(&self, p: &mut P, s: &Spot, [x, y, w, h]: [f32; 4], end: Option<&str>, lit: bool, out: bool, whole: bool) {
        let m = y + h * 0.5;
        let Some(c) = s.club else {
            p.rect(x, y + 5.0, 6.0, h - 10.0, LINE, 1.0);
            p.t(Face::Bold, 14.0, "-", x + 22.0, m, DIM);
            return;
        };
        p.rect(x, y + 5.0, 6.0, h - 10.0, color(c), 1.0);
        let ink = if lit { INK } else if out { DIM } else { BONE };
        p.t(Face::Mono, 11.0, &s.seed.to_string(), x + 14.0, m, if lit { INK } else { DIM });
        let size = (h * 0.8).min(38.0);
        p.logo(c, x + 34.0 + size * 0.5, m, size);
        let tx = x + 42.0 + size;
        let end_w = end.map_or(0.0, |e| p.wide(if e == "BYE" { Face::Mono } else { Face::Big }, if e == "BYE" { 11.0 } else { 22.0 }, e) + 12.0);
        let room = w - (tx - x) - end_w - 10.0;
        p.fit(Face::Bold, 15.0, if whole { name(c) } else { short(c) }, tx, m, room, ink);
        match end {
            Some("BYE") => drop(p.right(Face::Mono, 11.0, "BYE", x + w - 12.0, m, if lit { INK } else { DIM })),
            Some(e) => drop(p.right(Face::Big, 22.0, e, x + w - 12.0, m, ink)),
            None => {}
        }
    }

    #[allow(clippy::too_many_arguments)]
    fn the_final(&self, p: &mut P, l: &League, t: &Tie, x: f32, y: f32, w: f32, h: f32) {
        let g = t.game.and_then(|g| l.game(g));
        let lit = g.is_some_and(|g| p.place(if g.played.is_some() { Do::Open(Page::Game(g.id)) } else { Do::Tie(g.id) }, x, y, w, h));
        p.rect(x, y, w, h, if lit { ROW } else { PANEL }, 1.0);
        p.frame(x, y, w, h, 2.4, LIT);
        p.center(Face::Wide, 13.0, "FINAL", x + w * 0.5, y + 24.0, LIT);
        let win = g.and_then(|g| g.winner());
        let size = (w * 0.34).min(104.0);
        for (i, s) in t.two.iter().enumerate() {
            let cx = x + w * [0.26, 0.74][i];
            let m = y + 96.0;
            let Some(c) = s.club else {
                p.frame(cx - size * 0.42, m - size * 0.42, size * 0.84, size * 0.84, 1.4, LINE);
                p.center(Face::Big, 26.0, "?", cx, m, DIM);
                continue;
            };
            p.logo(c, cx, m, size);
            let word = p.wide(Face::Bold, 13.0, name(c)).min(w * 0.46);
            p.fit(Face::Bold, 13.0, name(c), cx - word * 0.5, y + 164.0, w * 0.46, if win.is_some_and(|k| k != c) { DIM } else { BONE });
            if let Some(q) = g.and_then(|g| g.played.as_ref().map(|q| q.score[g.side(c)])) {
                p.center(Face::Big, 38.0, &q.to_string(), cx, y + 202.0, if win == Some(c) { LIT } else { DIM });
            }
        }
        if g.is_none_or(|g| g.played.is_none()) {
            let what = g.map_or("NOT DECIDED", |g| if g.day == l.day { "TODAY" } else { DAYS[g.day as usize % 7] });
            p.center(Face::Mono, 12.0, what, x + w * 0.5, y + 204.0, if g.is_some_and(|g| g.day == l.day) { LIT } else { DIM });
        }
    }

    /// The question on top of a page. Nothing else can be chosen while it is there.
    pub(super) fn question(&self, p: &mut P, l: &League) {
        let Some(ask) = self.asking else { return };
        let w = 760.0f32.min(p.w - 80.0);
        let x = (p.w - w) * 0.5;
        let list = match ask { Asks::Game(id) => vec![id], Asks::Round => left(l) };
        let games: Vec<_> = list.iter().filter_map(|id| l.game(*id)).filter(|g| g.played.is_none()).collect();
        let Some(first) = games.first() else { return };
        p.places.clear();
        p.rect(0.0, 0.0, p.w, p.h, INK, 0.72);
        let one = 44.0;
        let h = 226.0 + games.len() as f32 * one;
        let y = ((p.h - h) * 0.5).max(20.0);
        p.rect(x, y, w, h, PANEL, 1.0);
        p.frame(x, y, w, h, 2.0, LIT);
        let title = match ask {
            Asks::Game(_) => "SKIP TO THIS GAME".to_string(),
            Asks::Round => format!("SIM {}", match games.len() { 1 => "THIS GAME".into(), n => format!("THESE {n} GAMES") }),
        };
        p.fit(Face::Big, 36.0, &title, x + 32.0, y + 46.0, w - 64.0, BONE);
        let mut yy = y + 84.0;
        for g in &games {
            let m = yy + one * 0.5;
            p.rule(x + 32.0, yy, w - 64.0);
            for (i, c) in [g.away, g.home].into_iter().enumerate() {
                let cx = x + 32.0 + i as f32 * (w - 64.0 - 110.0) * 0.5;
                p.logo(c, cx + 17.0, m, 32.0);
                p.fit(Face::Bold, 14.0, name(c), cx + 44.0, m, (w - 64.0 - 110.0) * 0.5 - 76.0, BONE);
            }
            p.center(Face::Mono, 11.0, "AT", x + 32.0 + (w - 174.0) * 0.5 - 18.0, m, DIM);
            let when = if g.day == l.day && g.week == l.week { "TODAY".to_string() } else if g.week == l.week { DAYS[g.day as usize % 7].into() } else { format!("{} {}", margins::league::week_name(g.week), &DAYS[g.day as usize % 7][..3]) };
            p.right(Face::Mono, 11.0, &when, x + w - 32.0, m, if g.day == l.day { LIT } else { DIM });
            yy += one;
        }
        p.rule(x + 32.0, yy, w - 64.0);
        // What it does to everything else.
        let before = l.games.iter().filter(|g| g.played.is_none() && (g.week, g.day) < (first.week, first.day)).count();
        let says = match ask {
            Asks::Round => "THE NEXT ROUND STARTS WHEN YOU CONTINUE.".to_string(),
            Asks::Game(_) if first.day == l.day && first.week == l.week => "THIS GAME IS TODAY.".into(),
            Asks::Game(_) if before == 0 => "SKIPS AHEAD TO GAME DAY.".into(),
            Asks::Game(_) => format!("SKIPS AHEAD TO GAME DAY. {before} EARLIER {} SIMULATED.", if before == 1 { "GAME" } else { "GAMES" }),
        }.replace("GAMES ARE", "GAMES ARE");
        p.t(Face::Mono, 12.0, &says, x + 32.0, yy + 30.0, DIM);
        let yours = l.you.is_some_and(|c| first.has(c));
        let list: Vec<(Do, &str)> = match ask {
            Asks::Round => vec![(Do::Rounds, if games.len() == 1 { "SIM IT" } else { "SIM THEM" }), (Do::NotYet, "NOT YET")],
            Asks::Game(id) => [(Do::Play(id), "PLAY IT")].into_iter().filter(|_| yours).chain([(Do::Watch(id), "SPECTATE"), (Do::Sim(id), "QUICK SIM"), (Do::NotYet, "NOT YET")]).collect(),
        };
        let n = list.len() as f32;
        let bw = (w - 64.0 - 12.0 * (n - 1.0)) / n;
        for (i, (d, word)) in list.into_iter().enumerate() {
            p.button(d, word, x + 32.0 + i as f32 * (bw + 12.0), y + h - 78.0, bw, 50.0, i == 0);
        }
    }

    /// Every game of this round, day by day, and no further.
    pub(super) fn rounds(&mut self, l: &mut League) {
        let round = l.week;
        for _ in 0..8 {
            // (With its last game the next week may begin.)
            if l.week != round || left(l).is_empty() {
                break;
            }
            self.days(l, 1);
        }
        self.say(if l.week > FINAL { "THE SEASON HAS A CHAMPION" } else { "ALL GAMES OF THIS ROUND ARE PLAYED" });
    }
}
