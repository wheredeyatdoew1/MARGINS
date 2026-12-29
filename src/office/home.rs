//! The first page of a franchise, laid out as the first MARGINS had it: the pages in a list on the left, the game one
//! looks at with today's others below it, and on the right when it is and who has gone where. And a game that is only
//! worked out, as it goes by in a few seconds.

use super::pages::{EDGE, P, TOP, color, name, short};
use super::{AGENCY, CLASS, Do, FRANCHISES, HOME, MEDIA, Office, PICTURE, Page, TABS};
use crate::kit::{BONE, C, DIM, Face, INK, LIME, LINE, PANEL, ROW, mix, on};
use margins::league::record::Snap;
use margins::league::{DAYS, DRAFT, FINAL, FREE, Game, Kind, League, OPENING, QUARTERS, SEMIS, week_name};
use margins::league::founding::Step;
use margins::stage::{CLUBS, FILED};

/// How wide the list on the left is, and where the pages beside it begin.
const LIST: f32 = 264.0;
const SIDE: f32 = EDGE + LIST;
const GAP: f32 = 20.0;
/// How far up a page ends (the keys are below it).
const FOOT: f32 = 72.0;

/// A game that goes by.
pub struct Quick {
    pub game: u32,
    clubs: [u8; 2],
    snaps: Vec<Snap>,
    score: [u32; 2],
    t: f32,
    /// Where the ball is, as a share of the way from the home side's goal to the other.
    ball: f32,
}
/// How long all of it takes, and how long the end is looked at (s).
const GOES: f32 = 6.5;
const ENDS: f32 = 1.1;

impl Quick {
    pub fn new(g: &Game) -> Option<Quick> {
        let q = g.played.as_ref()?;
        Some(Quick { game: g.id, clubs: g.clubs(), snaps: q.snaps.clone(), score: q.score, t: 0.0, ball: 0.5 })
    }
    fn at(&self) -> Option<&Snap> {
        let n = self.snaps.len();
        self.snaps.get(((self.t / GOES * n as f32) as usize).min(n.max(1) - 1))
    }
    /// True: it is over, and has been seen.
    pub fn step(&mut self, dt: f32) -> bool {
        self.t += dt.min(0.1);
        let to = self.at().map_or(0.5, |s| {
            let u = (s.at + s.yards).clamp(0, 100) as f32 / 100.0;
            if s.side == 0 { u } else { 1.0 - u }
        });
        self.ball += (to - self.ball) * (1.0 - (-14.0 * dt).exp());
        self.t > GOES + ENDS
    }
    /// Straight to the end of it.
    pub fn ends(mut self) -> Quick {
        self.t = if self.t < GOES { GOES } else { GOES + ENDS };
        self
    }
}

/// What people say of a chance: near enough to even, or how much of one.
fn odds(u: f32) -> String {
    if (0.46..0.54).contains(&u) { "TOSS UP".into() } else { format!("{:.0}%", u * 100.0) }
}

/// What a page is called just now, if it isn't its usual name.
fn title(tab: usize, l: &League) -> Option<&'static str> {
    (Page::Tab(tab as u8) == CLASS && (l.week == DRAFT || l.draft_goes_on())).then_some("DRAFT ROOM")
}

impl Office {
    /// The list on the left.
    pub(super) fn list_of_pages(&self, p: &mut P, l: &League) {
        let (y, h) = (EDGE, p.h - FOOT - EDGE);
        p.panel(EDGE, y, LIST, h);
        let n = TABS.len() - 2;
        let (x, w, one) = (EDGE + 12.0, LIST - 24.0, (h - 14.0) / n as f32);
        for (i, word) in ["RETURN"].iter().chain(&TABS[1..n]).enumerate() {
            let d = if i == 0 { Do::Back } else { Do::Open(Page::Tab(i as u8)) };
            let by = y + 12.0 + i as f32 * one;
            let lit = p.place(d, x, by, w, one - 10.0);
            let own = i > 0 && (self.at == Page::Tab(i as u8) || matches!(self.at, Page::Team(_) | Page::About(_)) && FRANCHISES == Page::Tab(i as u8));
            p.rect(x, by, w, one - 10.0, if lit { LIME } else if own { BONE } else { ROW }, 1.0);
            // (Free agency is only a week of its own; those left over can be signed all year.)
            let shut = Page::Tab(i as u8) == AGENCY && l.week != FREE && l.pool().next().is_none();
            let word = &title(i, l).unwrap_or(word);
            p.center(Face::Bold, 16.0, word, x + w * 0.5, by + (one - 10.0) * 0.5, if lit || own { INK } else if shut { DIM } else { BONE });
            // Something waits there.
            let waits = l.draft_goes_on() && Page::Tab(i as u8) == CLASS || l.week == FREE && Page::Tab(i as u8) == AGENCY || l.week == DRAFT && Page::Tab(i as u8) == CLASS || l.you.is_some() && !l.offers.is_empty() && Page::Tab(i as u8) == FRANCHISES;
            if waits {
                p.rect(x + w - 24.0, by + (one - 10.0) * 0.5 - 5.0, 10.0, 10.0, if lit || own { INK } else { LIME }, 1.0);
            }
        }
    }

    /// A page beside that list: it is drawn as if it were alone, and then moved over.
    pub(super) fn beside(&mut self, p: &mut P, draw: impl FnOnce(&mut Office, &mut P)) {
        let (out, places, faces) = (p.out.len(), p.places.len(), self.faces.len());
        p.w -= SIDE;
        draw(self, p);
        p.w += SIDE;
        let by = (SIDE * p.k).round();
        p.out[out..].iter_mut().for_each(|s| s.at[0] += by);
        p.places[places..].iter_mut().for_each(|x| x.0[0] += by);
        self.faces[faces..].iter_mut().for_each(|f| f.0[0] += by);
    }

    /// What the page is, and when that is.
    pub(super) fn header(&self, p: &mut P, l: &League) {
        let what = match self.at {
            Page::Tab(t) if self.at == PICTURE => { let _ = t; if l.week > FINAL { "THE CHAMPION" } else { "PLAYOFF PICTURE" } }
            Page::Tab(t) => title(t as usize, l).unwrap_or(TABS[t as usize % TABS.len()]),
            Page::Team(_) => "FRANCHISE",
            Page::About(_) => "ABOUT",
            Page::Game(_) => "GAME",
            _ => "",
        };
        p.t(Face::Big, 46.0, what, EDGE, 54.0, BONE);
        let x = p.w - EDGE;
        p.right(Face::Big, 24.0, &when(l), x, 42.0, LIME);
        p.right(Face::Mono, 11.0, &format!("SEASON {} / {}", l.year, DAYS[l.day as usize % 7]), x, 68.0, DIM);
        if let Some(c) = l.you {
            let w = p.wide(Face::Big, 24.0, &when(l)).max(p.wide(Face::Mono, 11.0, &format!("SEASON {} / {}", l.year, DAYS[l.day as usize % 7])));
            let bx = x - w - 84.0;
            let lit = p.place(Do::Open(Page::Team(c)), bx, 26.0, 58.0, 58.0);
            if lit {
                p.rect(bx, 26.0, 58.0, 58.0, ROW, 1.0);
            }
            p.logo(c, bx + 29.0, 55.0, 50.0);
        }
    }

    /// Whose game is looked at: the one that was chosen if it is still this week's, else one's own or the largest of today,
    /// else the week's.
    fn watched(&self, l: &League) -> Option<u32> {
        let today = l.today();
        let own = |id: &&u32| l.you.is_some_and(|c| l.game(**id).is_some_and(|g| g.has(c)));
        self.look.filter(|id| l.game(*id).is_some_and(|g| g.week == l.week)).filter(|id| today.is_empty() || today.contains(id) || l.game(*id).is_some_and(|g| g.day == l.day))
            .or_else(|| today.iter().find(own).or(today.first()).copied()).or(self.known.big)
    }

    // ---- Home ----
    pub(super) fn home(&mut self, p: &mut P, l: &League) {
        let bottom = p.h - FOOT;
        let x = SIDE + GAP;
        let right = ((p.w - x) * 0.27).clamp(330.0, 460.0);
        let w = p.w - EDGE - right - GAP - x;
        let high = 326.0;
        let from = p.out.len();
        if l.founding.is_some() { self.building(p, l, x, EDGE, w, high) } else { self.watch_(p, l, x, EDGE, w, high) }
        p.comes(from, x, EDGE, w, high, 0.0, LIME);
        let y = EDGE + high + GAP;
        let from = p.out.len();
        self.today_(p, l, x, y, w, bottom - y);
        p.comes(from, x, y, w, bottom - y, 0.05, LIME);
        // When it is.
        let rx = p.w - EDGE - right;
        let from = p.out.len();
        p.panel(rx, EDGE, right, high);
        for (i, (d, word)) in [(Do::Open(PICTURE), if l.week > FINAL { "CHAMPION" } else { "PICTURE" }), (Do::Open(MEDIA), "MEDIA")].into_iter().enumerate() {
            let (bx, by, bw) = (rx + 14.0, EDGE + 14.0 + 80.0 * i as f32, right - 28.0);
            let lit = p.place(d, bx, by, bw, 70.0);
            p.rect(bx, by, bw, 70.0, if lit { LIME } else { ROW }, 1.0);
            p.center(Face::Wide, 21.0, word, bx + bw * 0.5, by + 35.0, if lit { INK } else { BONE });
        }
        let mid = rx + right * 0.5;
        let t = when(l);
        let size = (58.0 * (right - 40.0) / p.wide(Face::Big, 58.0, &t).max(1.0)).min(58.0);
        p.center(Face::Big, size, &t, mid, EDGE + 218.0, BONE);
        p.center(Face::Bold, 17.0, DAYS[l.day as usize % 7], mid, EDGE + 270.0, LIME);
        p.center(Face::Mono, 11.0, &format!("SEASON {}", l.year), mid, EDGE + 298.0, DIM);
        p.comes(from, rx, EDGE, right, high, 0.08, LIME);
        let from = p.out.len();
        self.moved(p, l, rx, y, right, bottom - y);
        p.comes(from, rx, y, right, bottom - y, 0.12, LIME);
    }

    /// The game that is looked at.
    fn watch_(&mut self, p: &mut P, l: &League, x: f32, y: f32, w: f32, h: f32) {
        let Some(g) = self.watched(l).and_then(|id| l.game(id)).filter(|_| l.week <= FINAL) else { return self.quiet(p, l, x, y, w, h) };
        p.panel(x, y, w, h);
        let yours = l.you.is_some_and(|c| g.has(c));
        let o = l.odds(g.home, g.away).home;
        let mid = x + w * 0.5;
        let what = if g.week == FINAL { "THE FINAL" } else if g.week == SEMIS { "HALF FINAL" } else if g.week == QUARTERS { "QUARTER FINAL" } else if g.week == OPENING { "FIRST ROUND" } else if yours { "YOUR GAME" } else { "WATCH" };
        p.center(Face::Wide, 14.0, what, mid, y + 26.0, LIME);
        let n = p.t(Face::Mono, 11.0, "ODDS", x + 24.0, y + 26.0, DIM);
        p.t(Face::Bold, 12.0, &odds(o), x + 34.0 + n, y + 26.0, BONE);
        let n = p.right(Face::Mono, 11.0, "ODDS", x + w - 24.0, y + 26.0, DIM);
        p.right(Face::Bold, 12.0, &odds(1.0 - o), x + w - 34.0 - n, y + 26.0, BONE);
        // The two, from outside in: whose colours, their sign, their name.
        let (bx, by, bw, bh) = (x + 14.0, y + 50.0, w - 28.0, h - 50.0 - 86.0);
        p.rect(bx, by, bw, bh, INK, 1.0);
        let block = (bw * 0.20).min(230.0);
        for (i, c) in g.clubs().into_iter().enumerate() {
            let (k, sign) = (p.k, if i == 0 { 1.0 } else { -1.0 });
            let edge = if i == 0 { bx } else { bx + bw };
            let cx = if i == 0 { bx } else { bx + bw - block };
            p.rect(cx, by, block, bh, color(c), 1.0);
            let from = p.out.len();
            crate::kit::logo(p.out, c, (cx + block * 0.5) * k, (by + bh * 0.5) * k, (if c < FILED as u8 { (bh * 1.36).min(block * 1.25) } else { bh.min(block * 0.94) }) * k, 1.0);
            crate::kit::clip(p.out, from, [cx * k, by * k, (cx + block) * k, (by + bh) * k]);
            let tx = edge + sign * (block + 24.0);
            let room = bw * 0.5 - block - 100.0;
            // (At home, or away.)
            let sx = if i == 0 { tx } else { tx - 30.0 };
            p.frame(sx, by + 18.0, 30.0, 30.0, 2.0, BONE);
            p.center(Face::Bold, 14.0, if i == 0 { "H" } else { "A" }, sx + 15.0, by + 33.0, BONE);
            let town = &CLUBS[c as usize].town;
            let r = l.record(c).text();
            let size = (52.0 * room / p.wide(Face::Big, 52.0, name(c)).max(1.0)).min(52.0);
            let long = p.wide(Face::Big, size, name(c)).max(120.0);
            if i == 0 {
                p.fit(Face::Mono, 11.0, town, tx + 42.0, by + 33.0, room - 42.0, DIM);
                p.t(Face::Big, size, name(c), tx, by + bh * 0.56, BONE);
                p.t(Face::Bold, 13.0, &r, tx, by + bh - 20.0, DIM);
            } else {
                p.right(Face::Mono, 11.0, town, tx - 42.0, by + 33.0, DIM);
                p.right(Face::Big, size, name(c), tx, by + bh * 0.56, BONE);
                p.right(Face::Bold, 13.0, &r, tx, by + bh - 20.0, DIM);
            }
            p.rect(if i == 0 { tx } else { tx - long }, by + bh * 0.56 + size * 0.60, long, 6.0, color(c), 1.0);
        }
        p.center(Face::Big, 56.0, "VS", mid, by + bh * 0.54, LIME);
        // What can be done about it, or how it went.
        let yy = y + h - 72.0;
        if let Some(q) = &g.played {
            p.right(Face::Big, 48.0, &q.score[0].to_string(), mid - 26.0, yy + 29.0, BONE);
            p.center(Face::Big, 34.0, "-", mid, yy + 29.0, DIM);
            p.t(Face::Big, 48.0, &q.score[1].to_string(), mid + 26.0, yy + 29.0, BONE);
            p.button(Do::Open(Page::Game(g.id)), "HOW IT WENT", x + w - 14.0 - 210.0, yy, 210.0, 58.0, false);
            return;
        }
        let list: &[(Do, &str)] = if yours { &[(Do::Play(g.id), "PLAY IT"), (Do::Sim(g.id), "QUICK SIM"), (Do::Watch(g.id), "SPECTATE")] } else { &[(Do::Sim(g.id), "QUICK SIM"), (Do::Watch(g.id), "SPECTATE")] };
        let one = ((bw - 24.0) / list.len() as f32).min(360.0);
        let gap = (bw - one * list.len() as f32) / (list.len() as f32 + 1.0);
        for (i, (d, word)) in list.iter().enumerate() {
            p.button(*d, word, bx + gap + i as f32 * (one + gap), yy, one, 58.0, matches!(d, Do::Play(_)) || !yours && matches!(d, Do::Watch(_)));
        }
    }

    /// Today's games, the way on, and whoever has none this week.
    fn today_(&mut self, p: &mut P, l: &League, x: f32, y: f32, w: f32, h: f32) {
        p.panel(x, y, w, h);
        p.t(Face::Wide, 20.0, "TODAY'S GAMES", x + 22.0, y + 40.0, BONE);
        let side = (w * 0.27).clamp(230.0, 320.0);
        let sx = x + w - 14.0 - side;
        if l.founding.is_some() {
            p.para(Face::Mono, 14.0, "NO FOOTBALL YET. SEASON 1 BEGINS ONCE EVERY SQUAD IS FULL.", x + 22.0, y + 98.0, w - 60.0, 2, DIM);
            return;
        }
        if self.runs {
            p.button(Do::Run, "STOP", sx, y + 14.0, side, 60.0, true);
        } else {
            let one = (side - 10.0) * 0.5;
            for (i, (words, sure)) in [(["ADVANCE", "DAY"], ["NEXT", "DAY?"]), (["ADVANCE", "WEEK"], ["NEXT", "WEEK?"])].into_iter().enumerate() {
                let d = Do::Ask(i == 1);
                let asked = self.sure == Some(d);
                let bx = sx + i as f32 * (one + 10.0);
                let lit = p.place(d, bx, y + 14.0, one, 60.0);
                p.rect(bx, y + 14.0, one, 60.0, if asked { BONE } else if lit { LIME } else { ROW }, 1.0);
                for (j, t) in if asked { sure } else { words }.into_iter().enumerate() {
                    p.center(Face::Bold, 14.0, t, bx + one * 0.5, y + 34.0 + 20.0 * j as f32, if asked || lit { INK } else { BONE });
                }
            }
        }
        if l.week > FINAL {
            p.para(Face::Mono, 14.0, "NO FOOTBALL UNTIL THE NEXT SEASON.", x + 22.0, y + 98.0, w - side - 60.0, 2, DIM);
            return;
        }
        // Who doesn't play.
        let (by, bh) = (y + 86.0, h - 100.0);
        p.rect(sx, by, side, bh, INK, 1.0);
        p.center(Face::Wide, 14.0, "ON BYE", sx + side * 0.5, by + 30.0, BONE);
        // (After the season: of those who are still in it, where there are many.)
        let still = |c: &u8| l.clubs.len() <= 8 || l.week <= l.rules.weeks() || self.known.seeds.iter().flatten().any(|s| s == c) && l.games.iter().filter(|g| g.week > l.rules.weeks() && g.has(*c)).all(|g| g.winner().is_none_or(|w| w == *c));
        let idle: Vec<u8> = (0..l.clubs.len() as u8).filter(|c| !l.games.iter().any(|g| g.week == l.week && g.has(*c))).filter(still).collect();
        if idle.is_empty() {
            p.center(Face::Mono, 12.0, "NOBODY", sx + side * 0.5, by + 76.0, DIM);
        }
        let one = ((bh - 62.0) / idle.len().max(8) as f32).min(54.0);
        for (i, c) in idle.iter().enumerate() {
            let yy = by + 56.0 + i as f32 * one;
            let lit = p.row(Do::Open(Page::Team(*c)), sx + 8.0, yy, side - 16.0, one - 6.0, false);
            p.logo(*c, sx + 36.0, yy + (one - 6.0) * 0.5, one * 0.70);
            p.fit(Face::Bold, 13.0, name(*c), sx + 66.0, yy + (one - 6.0) * 0.5, side - 90.0, if lit { INK } else { BONE });
        }
        // The games.
        let games: Vec<&Game> = l.games.iter().filter(|g| g.week == l.week && g.day == l.day).collect();
        let (gx, gw) = (x + 14.0, w - side - 42.0);
        if games.is_empty() {
            p.center(Face::Mono, 14.0, "NO FOOTBALL TODAY.", gx + gw * 0.5, y + 130.0, DIM);
        }
        let own = self.watched(l);
        // (As large as they can be with all of them on the page.)
        let least = if gw > 560.0 { 2 } else { 1 };
        let cols = (least..5).find(|c| games.len().div_ceil(*c) as f32 * 74.0 <= h - 96.0 && games.len().div_ceil(*c) <= 6).unwrap_or(4);
        let high = ((h - 96.0) / games.len().div_ceil(cols).max(1) as f32).min(104.0);
        let cw = (gw - 12.0 * (cols - 1) as f32) / cols as f32;
        for (i, g) in games.iter().enumerate() {
            let (cx, cy) = (gx + (i % cols) as f32 * (cw + 12.0), y + 86.0 + (i / cols) as f32 * high);
            self.ticket(p, g, own == Some(g.id), cx, cy, cw, high - 12.0);
        }
    }

    /// One of today's games.
    #[allow(clippy::too_many_arguments)]
    fn ticket(&self, p: &mut P, g: &Game, own: bool, x: f32, y: f32, w: f32, h: f32) {
        let lit = p.place(Do::Look(g.id), x, y, w, h);
        p.rect(x, y, w, h, if own { BONE } else if lit { LIME } else { ROW }, 1.0);
        let ink = if own || lit { INK } else { BONE };
        let m = y + h * 0.5;
        for (i, c) in g.clubs().into_iter().enumerate() {
            let edge = if i == 0 { x + 14.0 } else { x + w - 14.0 };
            let sx = if i == 0 { edge } else { edge - 24.0 };
            p.frame(sx, m - 26.0, 24.0, 24.0, 2.0, ink);
            p.center(Face::Bold, 12.0, if i == 0 { "H" } else { "A" }, sx + 12.0, m - 14.0, ink);
            let long = w * 0.30;
            if i == 0 {
                p.t(Face::Big, (w * 0.10).min(26.0), short(c), edge + 34.0, m - 13.0, ink);
                p.rect(edge, m + 10.0, long, 6.0, color(c), 1.0);
            } else {
                p.right(Face::Big, (w * 0.10).min(26.0), short(c), edge - 34.0, m - 13.0, ink);
                p.rect(edge - long, m + 10.0, long, 6.0, color(c), 1.0);
            }
        }
        match &g.played {
            Some(q) => {
                p.center(Face::Big, (w * 0.10).min(26.0), &format!("{} - {}", q.score[0], q.score[1]), x + w * 0.5, m - 4.0, ink);
                p.center(Face::Mono, 10.0, "FINAL", x + w * 0.5, m + 26.0, if own || lit { INK } else { DIM });
            }
            None => p.center(Face::Big, (w * 0.10).min(30.0), "VS", x + w * 0.5, m, ink),
        }
    }

    /// Who has gone from where to where, the last one first.
    fn moved(&mut self, p: &mut P, l: &League, x: f32, y: f32, w: f32, h: f32) {
        p.panel(x, y, w, h);
        p.t(Face::Wide, 20.0, "PLAYER MOVES", x + 22.0, y + 40.0, BONE);
        let one = 88.0;
        let shown = ((h - 84.0) / one) as usize;
        for (i, m) in l.moves.iter().rev().take(shown).enumerate() {
            let q = l.p(m.uid);
            let yy = y + 78.0 + i as f32 * one;
            let (bx, bw, bh) = (x + 14.0, w - 28.0, one - 10.0);
            let lit = p.place(Do::Open(Page::Person(m.uid)), bx, yy, bw, bh);
            p.rect(bx, yy, bw, bh, if lit { LIME } else { ROW }, 1.0);
            let (ink, dim) = if lit { (INK, INK) } else { (BONE, DIM) };
            p.fit(Face::Bold, 14.0, &q.name(), bx + 14.0, yy + 20.0, bw - 74.0, ink);
            p.right(Face::Mono, 11.0, q.pos.short(), bx + bw - 14.0, yy + 20.0, dim);
            for (j, c) in [m.from, m.to].into_iter().enumerate() {
                let (cx, cy) = (bx + 34.0 + j as f32 * 84.0, yy + 52.0);
                match c {
                    Some(c) => p.logo(c, cx, cy, 38.0),
                    // (Nobody's.)
                    None => {
                        p.rect(cx - 17.0, cy - 13.0, 34.0, 26.0, if lit { INK } else { LINE }, 1.0);
                        p.center(Face::Bold, 12.0, "FA", cx, cy, BONE);
                    }
                }
            }
            let k = p.k;
            crate::kit::chevron(p.out, (bx + 76.0) * k, (yy + 52.0) * k, 16.0 * k, 1.0, crate::kit::see(dim, 1.0));
            let word = match m.kind {
                Kind::Cut => "CUT",
                Kind::Trade => "TRADED",
                Kind::Drafted => "DRAFTED",
                _ if m.from.is_some() && m.from == m.to => "STAYS",
                _ => "SIGNED",
            };
            p.right(Face::Bold, 11.0, word, bx + bw - 14.0, yy + 52.0, dim);
        }
        if l.moves.is_empty() {
            p.t(Face::Mono, 12.0, "NOBODY HAS MOVED YET.", x + 22.0, y + 92.0, DIM);
        }
    }

    // ---- Who is still in it ----
    pub(super) fn chances(&mut self, p: &mut P, l: &League) {
        let (x, w, h) = (EDGE, p.w - 2.0 * EDGE, p.h - FOOT - TOP);
        let side = (w * 0.27).clamp(290.0, 400.0);
        self.hunt(p, l, 0, x, TOP, side, h);
        self.hunt(p, l, 1, x + w - side, TOP, side, h);
        // Between them, how it would go on: a round below the other, the last one the largest.
        let (mx, mw) = (x + side + 28.0, w - 2.0 * side - 56.0);
        let begun = l.week > l.rules.weeks();
        p.head(if begun { "THE PLAYOFFS" } else { "IF THE SEASON ENDED TODAY" }, mx, TOP + 10.0, mw);
        let mut y = TOP + 34.0;
        let mut high = h - 34.0;
        // Who has won it.
        if let Some(c) = l.past.last().filter(|_| l.week > FINAL).map(|q| q.champion) {
            let ink = crate::kit::on(color(c));
            p.rect(mx, y, mw, 250.0, color(c), 1.0);
            p.logo(c, mx + 130.0, y + 125.0, 190.0);
            p.t(Face::Mono, 13.0, &format!("CHAMPIONS OF SEASON {}", l.year), mx + 250.0, y + 66.0, ink);
            p.fit(Face::Big, 72.0, name(c), mx + 250.0, y + 124.0, mw - 280.0, ink);
            p.t(Face::Bold, 15.0, &l.record(c).text(), mx + 250.0, y + 180.0, ink);
            y += 264.0;
            high -= 264.0;
        }
        let rounds: Vec<u32> = (l.rules.opener()..=FINAL).collect();
        let part = |w: u32| if w == FINAL { 1.35 } else if w == OPENING { 1.5 } else { 1.0 };
        let all: f32 = rounds.iter().map(|w| part(*w)).sum();
        for week in rounds {
            let one = ((high - 14.0) * part(week) / all - 14.0).min(420.0);
            let there: Vec<&Game> = l.games.iter().filter(|g| g.week == week).collect();
            let what = ["FIRST ROUND", "QUARTER FINAL", "HALF FINAL", "THE FINAL"][(week - OPENING) as usize];
            let list: Vec<([Option<u8>; 2], Option<&Game>)> = if !there.is_empty() {
                there.into_iter().map(|g| (g.clubs().map(Some), Some(g))).collect()
            } else if week == l.rules.opener() {
                l.meets(week).into_iter().map(|g| (g.map(Some), None)).collect()
            } else {
                vec![([None; 2], None); 1 << (FINAL - week)]
            };
            // (More than four in two rows, a table above the other.)
            let lines = if list.len() > 4 { 2 } else { 1 };
            let cols = list.len().div_ceil(lines);
            let cw = (mw - 12.0 * (cols - 1) as f32) / cols as f32;
            let ch = (one - 10.0 * (lines - 1) as f32) / lines as f32;
            for (i, (who, g)) in list.into_iter().enumerate() {
                self.tie(p, what, Some(who), g, mx + (i % cols) as f32 * (cw + 12.0), y + (i / cols) as f32 * (ch + 10.0), cw, ch);
            }
            y += one + 14.0;
        }
    }

    #[allow(clippy::too_many_arguments)]
    fn tie(&self, p: &mut P, what: &str, who: Option<[Option<u8>; 2]>, g: Option<&Game>, x: f32, y: f32, w: f32, h: f32) {
        let lit = g.is_some_and(|g| p.place(Do::Open(Page::Game(g.id)), x, y, w, h));
        p.rect(x, y, w, h, if lit { ROW } else { PANEL }, 1.0);
        p.frame(x, y, w, h, 1.4, if what == "THE FINAL" { LIME } else { LINE });
        let small = h < 120.0 || w < 330.0;
        if h >= 100.0 {
            p.center(Face::Wide, if small { 11.0 } else { 13.0 }, what, x + w * 0.5, y + if small { 18.0 } else { 26.0 }, if what == "THE FINAL" { LIME } else { DIM });
        }
        let m = if h >= 100.0 { y + h * 0.56 } else { y + h * 0.5 };
        for (i, c) in who.unwrap_or([None; 2]).into_iter().enumerate() {
            let cx = x + w * if small { [0.18, 0.82] } else { [0.25, 0.75] }[i];
            let Some(c) = c else {
                p.center(Face::Mono, if small { 10.0 } else { 13.0 }, if w < 260.0 { "OPEN" } else { "STILL OPEN" }, cx, m, DIM);
                continue;
            };
            let size = (h * 0.46).min(w * 0.22);
            p.logo(c, cx, m - 10.0, size);
            p.center(Face::Bold, if small { 11.0 } else { 13.0 }, if small { short(c) } else { name(c) }, cx, m + size * 0.5 + if small { 0.0 } else { 10.0 }, BONE);
        }
        match g.and_then(|g| g.played.as_ref()) {
            Some(q) => p.center(Face::Big, if small { (w * 0.10).min(20.0) } else { 38.0 }, &format!("{} - {}", q.score[0], q.score[1]), x + w * 0.5, m - 6.0, BONE),
            None => p.center(Face::Big, if small { 20.0 } else { 34.0 }, "VS", x + w * 0.5, m - 6.0, LIME),
        }
    }

    // ---- A game that goes by ----
    pub(super) fn quickly(&mut self, p: &mut P, l: &League, keys: bool) {
        let Some(q) = &self.quick else { return };
        // (Anywhere: the rest of it need not be watched.)
        p.place(Do::Skip, 0.0, 0.0, p.w, p.h);
        p.rect(0.0, 0.0, p.w, p.h, INK, 1.0);
        let over = q.t >= GOES;
        let s = q.at();
        let score = if over { q.score } else { s.map_or([0; 2], |s| s.score) };
        let (x, w) = (p.w * 0.11, p.w * 0.78);
        let y = p.h * 0.36;
        p.center(Face::Wide, 15.0, "QUICK SIM", p.w * 0.5, y - 84.0, DIM);
        for (i, c) in q.clubs.into_iter().enumerate() {
            let (tx, lx) = if i == 0 { (x, x + 56.0) } else { (x + w, x + w - 56.0) };
            p.logo(c, lx, y - 74.0, 116.0);
            let win = over && score[i] > score[1 - i];
            if i == 0 {
                p.t(Face::Big, 54.0, name(c), tx, y + 28.0, BONE);
                p.t(Face::Big, 110.0, &score[0].to_string(), tx, y + 122.0, if win { LIME } else { BONE });
            } else {
                p.right(Face::Big, 54.0, name(c), tx, y + 28.0, BONE);
                p.right(Face::Big, 110.0, &score[1].to_string(), tx, y + 122.0, if win { LIME } else { BONE });
            }
        }
        // The field between their goals: each one's colour as far as the ball is from it.
        let (by, bh) = (y + 206.0, 46.0);
        let [a, b] = q.clubs.map(color);
        // (Two of much the same colour can still be told apart.)
        let near = a.iter().zip(b).map(|(a, b)| (*a as i32 - b as i32).abs()).sum::<i32>() < 90;
        let b: C = if near { mix(b, INK, 0.45) } else { b };
        let ball = x + w * q.ball.clamp(0.012, 0.988);
        p.rect(x, by, ball - x, bh, a, 1.0);
        p.rect(ball, by, x + w - ball, bh, b, 1.0);
        for i in 1..10 {
            let lx = x + w * i as f32 / 10.0;
            p.rect(lx - 1.0, by, 2.0, if i == 5 { bh } else { 12.0 }, INK, 0.45);
        }
        p.rect(ball - 13.0, by - 8.0, 26.0, bh + 16.0, INK, 1.0);
        p.rect(ball - 9.0, by - 4.0, 18.0, bh + 8.0, [0x9a, 0x50, 0x2b], 1.0);
        p.rect(ball - 1.5, by + 8.0, 3.0, bh - 16.0, [0xf6, 0xf1, 0xe6], 1.0);
        let t = if over { "FINAL".to_string() } else { s.map_or(String::new(), |s| format!("Q{} / {}:{:02}", s.quarter, s.left as u32 / 60, s.left as u32 % 60)) };
        p.center(Face::Bold, 18.0, &t, p.w * 0.5, by + bh + 44.0, if over { LIME } else { DIM });
        // What just happened, if it was something.
        if let Some(s) = q.snaps[..q.snaps.len().min(((q.t / GOES) * q.snaps.len() as f32) as usize + 1)].iter().rev().take(4).find(|s| s.weight() > 2).filter(|_| !over) {
            let c = q.clubs[s.side as usize & 1];
            let t = super::pages::tells(l, s);
            let tw = p.wide(Face::Bold, 17.0, &t) + 56.0;
            p.rect((p.w - tw) * 0.5, by + bh + 84.0, tw, 48.0, color(c), 1.0);
            p.center(Face::Bold, 17.0, &t, p.w * 0.5, by + bh + 108.0, on(color(c)));
        }
        let k = p.k;
        let key = if keys { "SPACE" } else { "A" };
        let wide = crate::kit::does_wide(key, "SKIP", 30.0 * k);
        crate::kit::does(p.out, key, "SKIP", p.w * k * 0.5 - wide * 0.5, (p.h - 60.0) * k, 30.0 * k, 1.0);
    }
}

fn when(l: &League) -> String {
    match l.founding.as_ref().map(|f| f.step) {
        Some(Step::Setup) => "SETUP".into(),
        Some(Step::Hirings) => "THE HIRINGS".into(),
        Some(Step::Draft) => "THE FIRST DRAFT".into(),
        None => week_name(l.week),
    }
}
const _: () = assert!(matches!(HOME, Page::Tab(0)));
