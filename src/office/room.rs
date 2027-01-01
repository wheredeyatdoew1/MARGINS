//! The draft, live. Once somebody opens the room it goes on by itself, whatever page they are on: the club on the clock
//! has its time, the pick is made, and whoever was chosen is seen in the window of the room, over the whole screen, or in
//! a small one that lies over every other page, can be pushed about and closed.

use super::pages::{EDGE, P, TOP, color, name, short, tint};
use super::setup::SPEEDS;
use super::{CLASS, Do, HOME, Office, Page};
use crate::draft::Who;
use crate::kit::{self, BONE, DIM, Face, INK, LIT, LINE, Out, PANEL, ROW, on, rect, see};
use margins::league::{DRAFT, League, speech};
use russet_render::UiShape;
use std::collections::VecDeque;

/// The shape on a page that the live picture goes into.
pub const LIVE_: u32 = 998;
/// What every club has on the clock, in the first round and after it (s). Whoever runs one themselves has the same, by a
/// clock no speed hurries.
const TIME: [f32; 2] = [120.0, 60.0];
/// So long THE PICK IS IN stands in place of the clock, before the next club's begins (s).
const STANDS: f32 = 3.5;
/// So many picks may wait for the show before it keeps itself short.
const BEHIND: usize = 2;
/// Somebody from further down than this on everybody's list is a surprise; and so is whoever was first on it this long.
const REACH: usize = 14;
const FELL: u32 = 6;
/// How high the line below the show is.
pub const TICKER: f32 = 46.0;
/// The small window (without its strip), and the strip.
const MINI: [f32; 2] = [448.0, 252.0];
const STRIP: f32 = 48.0;

#[derive(Default)]
pub struct Air {
    /// It has begun, and nothing but its end stops it.
    pub on: bool,
    /// What the club on the clock has left (s), and what will be left when its card goes in. (Nobody is shown that.)
    left: f32,
    card: f32,
    /// The pick that has just stopped the clock: whose, which one, and how long that still stands there (s).
    inn: (u8, u32),
    stands: f32,
    /// Picks that have been made and that the show hasn't told of yet; when the last one came in.
    queue: VecDeque<Who>,
    news: f32,
    /// Who everybody thinks is the best of those left, and for how many picks they have been.
    best: (u32, u32),
    /// Where the live picture is on this page (pixels).
    pub box_: Option<[f32; 4]>,
    /// The small window: how far across and down the room there is for it, and whether it was closed.
    at: Option<[f32; 2]>,
    pub shut: bool,
    /// Its whole box, and the room it has (pixels); somebody holds it: where the mouse took it, where it was, and whether it was moved.
    small: Option<([f32; 4], [f32; 2])>,
    holds: Option<([f32; 2], [f32; 2], bool)>,
}

/// A time as a clock shows it: it is at nothing only once there is nothing left.
pub fn clock(s: f32) -> String {
    let s = s.max(0.0).ceil() as u32;
    format!("{}:{:02}", s / 60, s % 60)
}

impl Office {
    /// Whether the draft is on, and it is somebody's own pick.
    fn yours(l: &League) -> bool {
        l.draft_goes_on() && l.you.is_some() && l.on_the_clock().map(|p| p.owner) == l.you
    }
    /// It is their own turn: the clock runs for them.
    pub(super) fn turn(&self, l: &League) -> bool {
        self.air.stands <= 0.0 && Self::yours(l)
    }
    /// The pick that has just stopped the clock: whose, and which one.
    fn came(&self) -> Option<(u8, u32)> {
        (self.air.on && self.air.stands > 0.0).then_some(self.air.inn)
    }
    /// How many picks are in that the show has yet to come to.
    pub fn waiting(&self) -> usize {
        self.air.queue.len()
    }
    /// It is in, but nobody has heard yet who it is.
    fn untold(&self, n: u32) -> bool {
        self.air.on && (self.air.queue.iter().any(|w| w.night.n == n) || self.shows() && !self.night.named() && self.night.who().is_some_and(|w| w.night.n == n))
    }
    /// The small window is there.
    fn small(&self) -> bool {
        self.air.on && !self.air.shut && self.quick.is_none() && !matches!(self.at, CLASS | Page::Night | Page::Start | Page::Found | Page::Hirings)
    }

    /// Time goes by in the hall.
    pub(super) fn airs(&mut self, dt: f32) {
        // (However long a picture took.)
        let dt = dt.min(0.1);
        let Some(mut l) = self.l.take() else { return };
        if !self.air.on && matches!(self.at, CLASS | Page::Night) && l.draft_goes_on() {
            self.begins(&l);
        }
        if self.air.on {
            self.goes_on(&mut l, dt);
        }
        self.l = Some(l);
    }

    pub(super) fn begins(&mut self, l: &League) {
        self.air = Air { on: true, at: self.air.at, ..Default::default() };
        self.night.forgets();
        self.brings(l);
    }

    /// The next club is on the clock, and has all of its time.
    fn brings(&mut self, l: &League) {
        let all = TIME[l.on_the_clock().is_some_and(|k| k.round > 1) as usize];
        (self.air.left, self.air.card, self.air.stands, self.air.news) = (all, all * (1.0 - l.ponders()), 0.0, self.clock);
        self.calls(l);
    }

    /// Two clocks go side by side: the clubs choose, each in its own time, and the show tells it, one after the other. It
    /// may fall behind, and nobody waits for it.
    fn goes_on(&mut self, l: &mut League, dt: f32) {
        let fast = dt * SPEEDS[self.hire.speed as usize % SPEEDS.len()];
        let seen = matches!(self.at, CLASS | Page::Night) || self.small();
        if self.shows() {
            self.night.step(fast, seen);
        }
        if !self.shows() {
            self.presents();
        }
        let stood = self.air.stands > 0.0;
        self.air.stands -= fast;
        if !l.draft_goes_on() {
            // (The last ones are seen to the end, unless the week is over.)
            if !self.shows() || l.week != DRAFT && l.founding.is_none() && self.at != Page::Night {
                self.closes(l);
            }
            return;
        }
        if stood {
            if self.air.stands <= 0.0 {
                self.brings(l);
            }
        } else if Self::yours(l) {
            // (Whoever is on the stage goes on there, in the window of the room; the board counts now.)
            self.air.left -= dt;
            if self.at == Page::Night {
                self.show(CLASS);
                self.say("YOUR PICK: CHOOSE SOMEBODY");
            }
            if self.air.left <= 0.0 {
                self.picks(l, None);
                self.say("TIME IS UP: YOUR ROOM HAS CHOSEN");
            }
        } else {
            self.air.left -= fast;
            if self.air.left <= self.air.card {
                self.picks(l, None);
            }
        }
        if self.shows() && self.sent != self.changed && self.night.started() {
            self.sends_for(l);
            self.sent = self.changed;
        }
    }

    fn shows(&self) -> bool {
        self.night.has() && !self.night.over
    }

    /// The next one the show has to tell of, if there is any.
    fn presents(&mut self) -> bool {
        let Some(mut w) = self.air.queue.pop_front() else { return false };
        // (Too far behind: of those nobody waited for only the announcement.)
        w.brief = !w.special && self.air.queue.len() > BEHIND;
        self.night.shows(w, true);
        self.sent = u64::MAX;
        true
    }

    /// The club on the clock has chosen (`who`: somebody has for it). It is so from now on, and the show hears of it.
    pub(super) fn picks(&mut self, l: &mut League, who: Option<u32>) {
        let n = l.draft.taken.len() as u32 + 1;
        // (What everybody expected.)
        let board: Vec<u32> = l.board(None).into_iter().take(REACH).map(|b| b.0).collect();
        let first = l.founding.is_some();
        match board.first() {
            Some(b) if *b == self.air.best.0 => self.air.best.1 += 1,
            Some(b) => self.air.best = (*b, 0),
            None => {}
        }
        if let Some((pick, u)) = l.draft_pick(who) {
            let mut w = Who::of(l, speech::night(l, u, pick, n));
            w.why = if l.you == Some(pick.owner) { "YOUR PICK" } else if first { "" } else if !board.contains(&u) { "NOBODY SAW THIS ONE COMING" } else if self.air.best.0 == u && self.air.best.1 >= FELL { "THE LONG WAIT IS OVER" } else { "" };
            w.special = !w.why.is_empty() || pick.round == 1;
            self.air.queue.push_back(w);
            // (That stops the clock; the next one begins when everybody has seen it.)
            (self.air.inn, self.air.stands) = ((pick.owner, n), STANDS);
            self.sure = None;
        }
        self.touched();
        if !self.shows() {
            self.presents();
        }
    }

    /// Whoever comes next runs their club themselves: they are told, wherever they are.
    fn calls(&mut self, l: &League) {
        if Self::yours(l) {
            self.air.shut = false;
            // (Whoever watches the show over the whole screen is taken to the board; it goes on in the window there.)
            if self.at == Page::Night {
                self.show(CLASS);
            }
            self.say(if self.at == CLASS { "YOUR PICK: CHOOSE SOMEBODY" } else { "YOU ARE ON THE CLOCK" });
        }
    }

    /// On to the next one: the next the show has to tell of, and if there is none the next pick is made.
    pub(super) fn hurries(&mut self, l: &mut League) {
        if !self.air.on {
            self.begins(l);
        }
        self.night.ends();
        if self.presents() || !l.draft_goes_on() {
            return;
        }
        if Self::yours(l) {
            if self.at != CLASS {
                self.show(CLASS);
            }
            if self.turn(l) {
                self.say("YOUR PICK: CHOOSE SOMEBODY");
            } else {
                self.brings(l);
            }
        } else {
            self.picks(l, None);
        }
    }

    /// As far as one's own next pick.
    pub(super) fn hurries_to_yours(&mut self, l: &mut League) {
        while l.draft_goes_on() && !Self::yours(l) {
            l.draft_pick(None);
        }
        self.night.forgets();
        self.air.queue.clear();
        self.air.on = true;
        self.brings(l);
    }

    /// That was the last one.
    pub(super) fn closes(&mut self, l: &League) {
        self.air.on = false;
        self.air.queue.clear();
        self.night.forgets();
        self.save_of(l);
        if l.week == DRAFT {
            if self.at == Page::Night {
                self.show(CLASS);
            }
            self.say("THAT WAS THE LAST PICK OF THE NIGHT");
        } else if matches!(self.at, CLASS | Page::Night) {
            // (That was a league's first one: it begins.)
            self.before.clear();
            self.show(HOME);
            self.say("EVERY SQUAD IS FULL");
        }
    }

    /// Whoever comes after this one is sent for while everybody still looks at this one.
    fn sends_for(&mut self, l: &League) {
        if let Some(w) = self.air.queue.front() {
            return self.night.shows(w.clone(), false);
        }
        if !l.draft_goes_on() || Self::yours(l) {
            return;
        }
        // (The same dice, so the same pick.)
        let mut then = l.clone();
        let n = then.draft.taken.len() as u32 + 1;
        if let Some((pick, u)) = then.draft_pick(None) {
            self.night.shows(Who::of(&then, speech::night(&then, u, pick, n)), false);
        }
    }

    /// Along the lower edge of the show: who is on the clock while it goes on, and whose picks are in and still to be told
    /// of. (Whom they have chosen is on the board of the room, and nowhere else before the show is there.)
    pub(super) fn ticker(&self, p: &mut P, l: &League, x: f32, y: f32, w: f32) {
        let h = TICKER;
        if !self.shows() {
            return;
        }
        p.rect(x, y, w, h, INK, 0.90);
        p.rule(x, y, w);
        let mut at = x;
        if let Some((c, n)) = self.came() {
            p.rect(at, y, 236.0, h, LIT, 1.0);
            p.logo(c, at + 32.0, y + h * 0.5, 34.0);
            p.t(Face::Mono, 10.0, &format!("PICK {n}, {}", short(c)), at + 58.0, y + 13.0, INK);
            p.fit(Face::Bold, 17.0, "THE PICK IS IN", at + 58.0, y + 31.0, 170.0, INK);
            at += 240.0;
        } else if let Some(k) = l.on_the_clock().filter(|_| l.draft_goes_on()) {
            let c = k.owner;
            let yours = Self::yours(l);
            let word = if yours { "YOU" } else { short(c) };
            let time = clock(self.air.left);
            p.rect(at, y, 6.0, h, color(c), 1.0);
            p.logo(c, at + 32.0, y + h * 0.5, 34.0);
            p.t(Face::Mono, 10.0, &format!("PICK {} NOW", l.draft.taken.len() + 1), at + 58.0, y + 13.0, DIM);
            p.t(Face::Bold, 15.0, word, at + 58.0, y + 31.0, if yours { LIT } else { BONE });
            p.right(Face::Big, 24.0, &time, at + 224.0, y + h * 0.5, if self.air.left < 10.0 { LIT } else { BONE });
            at += 240.0;
        }
        let fresh = self.clock - self.air.news < 2.4;
        // (The one that has just come in joins them when the clock runs again.)
        let last = self.came().map(|c| c.1);
        let n = self.air.queue.iter().filter(|q| last != Some(q.night.n)).count();
        for (i, q) in self.air.queue.iter().take(n).enumerate() {
            let one = 118.0;
            if at + one + if i + 1 < n { 74.0 } else { 0.0 } > x + w {
                p.t(Face::Bold, 13.0, &format!("+{}", n - i), at + 10.0, y + h * 0.5, DIM);
                break;
            }
            // (It lights up as it comes in.)
            let lit = fresh && i + 1 == n && (self.clock * 5.0) as u32 % 2 == 0;
            p.rect(at, y + 1.0, one - 4.0, h - 1.0, if lit { LIT } else { PANEL }, 1.0);
            let c = q.night.club;
            p.logo(c, at + 24.0, y + h * 0.5, 30.0);
            p.t(Face::Mono, 10.0, &format!("PICK {}", q.night.n), at + 46.0, y + 13.0, if lit { INK } else { DIM });
            p.t(Face::Bold, 13.0, "IS IN", at + 46.0, y + 31.0, if lit { INK } else { BONE });
            at += one;
        }
    }

    // ---- The small window in the hand ----
    /// The mouse takes hold of it there: nothing else does anything with that press.
    pub fn grabs(&mut self, m: Option<[f32; 2]>) -> bool {
        if m.is_some_and(|m| self.turns_wheel(m) || self.takes(m)) {
            return true;
        }
        let (Some(m), Some((b, _))) = (m, self.air.small) else { return false };
        let inside = (b[0]..b[0] + b[2]).contains(&m[0]) && (b[1]..b[1] + b[3]).contains(&m[1]);
        if !inside || self.under(Some(m)) != Some(Do::Room) {
            return false;
        }
        self.air.holds = Some((m, [b[0], b[1]], false));
        true
    }
    /// Whether the small window of the draft lies there.
    pub(super) fn small_over(&self, m: [f32; 2]) -> bool {
        self.air.small.is_some_and(|(b, _)| (b[0]..b[0] + b[2]).contains(&m[0]) && (b[1]..b[1] + b[3]).contains(&m[1]))
    }
    /// It goes along.
    pub(super) fn pulled(&mut self, m: [f32; 2]) -> bool {
        let (Some((from, was, moved)), Some((_, room))) = (&mut self.air.holds, self.air.small) else { return false };
        let by = [m[0] - from[0], m[1] - from[1]];
        *moved |= by[0].abs().max(by[1].abs()) > 5.0;
        if *moved {
            self.air.at = Some(std::array::from_fn(|i| ((was[i] + by[i]) / room[i].max(1.0)).clamp(0.0, 1.0)));
        }
        true
    }
    /// It is let go of. True: it was only pressed, so somebody wants to go there.
    pub fn lets_go(&mut self) -> bool {
        self.lets_wheel_go();
        self.puts_down();
        self.air.holds.take().is_some_and(|h| !h.2)
    }

    pub(super) fn small_window(&mut self, p: &mut P, l: &League) {
        self.air.small = None;
        if !self.small() {
            return;
        }
        let k = p.k;
        let [w, h] = [MINI[0], MINI[1] + STRIP];
        let room = [p.w - w, p.h - h];
        let at = self.air.at.unwrap_or([1.0 - 22.0 / room[0].max(1.0), 1.0 - 74.0 / room[1].max(1.0)]);
        let (x, y) = ((at[0] * room[0]).max(0.0), (at[1] * room[1]).max(0.0));
        let yours = self.turn(l);
        // (Dark round it, so that it lies over the page.)
        p.out.push(UiShape { soft: 26.0 * k, ..UiShape::panel((x - 10.0) * k, (y - 6.0) * k, (w + 20.0) * k, (h + 22.0) * k, 0.0, see(INK, 0.80)) });
        let lit = p.place(Do::Room, x, y, w, h);
        self.window(p, l, [x, y, MINI[0], MINI[1]], 1.75);
        let c = l.on_the_clock().filter(|_| l.draft_goes_on()).map(|q| q.owner);
        let sy = y + MINI[1];
        let ground = if yours { LIT } else { PANEL };
        p.rect(x, sy, w, STRIP, ground, 1.0);
        let ink = if yours { INK } else { BONE };
        match c {
            _ if self.came().is_some() => {
                let (c, n) = self.air.inn;
                p.rect(x, sy, w, STRIP, LIT, 1.0);
                p.logo(c, x + 34.0, sy + STRIP * 0.5, 36.0);
                p.fit(Face::Bold, 14.0, name(c), x + 62.0, sy + 16.0, w - 260.0, INK);
                p.t(Face::Mono, 11.0, &format!("PICK {n} OF {}", l.draft.order.len()), x + 62.0, sy + 34.0, INK);
                p.right(Face::Big, 26.0, "THE PICK IS IN", x + w - 14.0, sy + STRIP * 0.5, INK);
            }
            Some(c) => {
                p.rect(x, sy, 6.0, STRIP, color(c), 1.0);
                p.logo(c, x + 34.0, sy + STRIP * 0.5, 36.0);
                p.fit(Face::Bold, 14.0, if yours { "YOUR PICK" } else { name(c) }, x + 62.0, sy + 16.0, w - 190.0, ink);
                p.t(Face::Mono, 11.0, &format!("PICK {} OF {}", l.draft.taken.len() + 1, l.draft.order.len()), x + 62.0, sy + 34.0, if yours { INK } else { DIM });
                p.right(Face::Big, 30.0, &clock(self.air.left), x + w - 14.0, sy + STRIP * 0.5, ink);
            }
            None => drop(p.t(Face::Bold, 14.0, "THE LAST PICK", x + 18.0, sy + STRIP * 0.5, ink)),
        }
        let edge = if lit || yours { LIT } else { LINE };
        kit::frame(p.out, x * k, y * k, w * k, h * k, kit::fine(k) * 2.0, see(edge, 1.0));
        // Closed by its corner.
        let s = 34.0;
        let (cx, cy) = (x + w - s, y);
        let lit = p.place(Do::Shut, cx, cy, s, s);
        p.rect(cx, cy, s, s, if lit { LIT } else { INK }, if lit { 1.0 } else { 0.86 });
        let (mx, my, r, t) = ((cx + s * 0.5) * k, (cy + s * 0.5) * k, 6.5 * k, (2.4 * k).max(1.5));
        for q in [1.0f32, -1.0] {
            p.out.push(UiShape::line([mx - r, my - r * q], [mx + r, my + r * q], t, see(if lit { INK } else { BONE }, 1.0)));
        }
        self.air.small = Some(([x * k, y * k, w * k, h * k], [room[0] * k, room[1] * k]));
    }

    /// The live picture in a box of a page: whoever was chosen last, or who is on the clock. `more`: how much larger the
    /// words are than they would be if the whole screen were made smaller.
    fn window(&mut self, p: &mut P, l: &League, [x, y, w, h]: [f32; 4], more: f32) {
        let b = [x * p.k, y * p.k, w * p.k, h * p.k].map(f32::round);
        let size = (b[2], b[3]);
        let k = (size.1 / 1080.0).min(size.0 / 1900.0) * more;
        self.air.box_ = Some(b);
        rect(p.out, b[0], b[1], b[2], b[3], see([9, 9, 14], 1.0));
        let shows = self.night.has() && !self.night.over;
        if shows {
            p.out.push(UiShape { picture: LIVE_, ..UiShape::panel(b[0], b[1], b[2], b[3], 0.0, [255; 4]) });
        }
        let from = p.out.len();
        if shows {
            self.night.over_it(size, k, p.out);
        } else if let Some(c) = l.on_the_clock().filter(|_| l.draft_goes_on()).map(|q| q.owner) {
            waits(p.out, size, k, c, self.turn(l), self.air.left, self.clock);
        }
        p.out[from..].iter_mut().for_each(|s| s.at = [s.at[0] + b[0], s.at[1] + b[1]]);
        kit::clip(p.out, from, [b[0], b[1], b[0] + b[2], b[1] + b[3]]);
    }

    /// While nobody is on the stage, over the whole screen.
    pub(super) fn nobody_yet(&self, p: &mut P, l: &League) {
        if !(self.night.has() && !self.night.over)
            && let Some(q) = l.on_the_clock().filter(|_| l.draft_goes_on())
        {
            waits(p.out, (p.w * p.k, p.h * p.k), p.k, q.owner, self.turn(l), self.air.left, self.clock);
        }
    }

    // ---- The room ----
    pub(super) fn draft(&mut self, p: &mut P, l: &League) {
        let (x, w) = (EDGE, p.w - 2.0 * EDGE);
        let bottom = p.h - 72.0;
        let r = &l.draft;
        let left = w * 0.28;
        let live = self.air.on;
        // Who is on the clock, and for how long.
        let h = 210.0;
        let now = l.on_the_clock().filter(|_| l.draft_goes_on());
        let yours = self.turn(l);
        match now {
            _ if self.came().is_some() => {
                let (c, n) = self.air.inn;
                p.rect(x, TOP, left, h, LIT, 1.0);
                p.t(Face::Mono, 12.0, &format!("ROUND {}, PICK {n}", r.order.get(n as usize - 1).map_or(1, |k| k.round)), x + 22.0, TOP + 28.0, INK);
                p.logo(c, x + 72.0, TOP + 100.0, 96.0);
                p.fit(Face::Big, 60.0, "THE PICK IS IN", x + 128.0, TOP + 88.0, left - 148.0, INK);
                p.fit(Face::Bold, 15.0, name(c), x + 128.0, TOP + 132.0, left - 148.0, INK);
            }
            Some(k) => {
                let c = k.owner;
                let ink = on(color(c));
                p.rect(x, TOP, left, h, color(c), 1.0);
                p.t(Face::Mono, 12.0, &format!("ROUND {}, PICK {}", k.round, r.taken.len() + 1), x + 22.0, TOP + 28.0, ink);
                p.logo(c, x + 72.0, TOP + 100.0, 96.0);
                let time = clock(self.air.left);
                // (As wide as it ever gets, so that nothing beside it jumps about.)
                let tw = p.wide(Face::Big, 76.0, "8:88");
                let end = x + left - 20.0;
                p.right(Face::Big, 76.0, &time, end, TOP + 100.0, ink);
                let room = left - 128.0 - tw - 36.0;
                p.fit(Face::Big, 34.0, name(c), x + 128.0, TOP + 88.0, room, ink);
                p.fit(Face::Bold, 13.0, if yours { "YOUR PICK" } else { "ON THE CLOCK" }, x + 128.0, TOP + 124.0, room, ink);
                if k.from != c {
                    p.t(Face::Mono, 11.0, &format!("CAME FROM THE {}", name(k.from)), x + 22.0, TOP + 176.0, ink);
                }
                // (How much of it is gone.)
                let all = TIME[(k.round > 1) as usize];
                p.rect(x + 22.0, TOP + h - 18.0, left - 44.0, 6.0, ink, 0.20);
                p.rect(x + 22.0, TOP + h - 18.0, (left - 44.0) * (self.air.left / all).clamp(0.0, 1.0), 8.0, ink, 1.0);
            }
            None => {
                p.panel(x, TOP, left, h);
                p.t(Face::Big, 40.0, if l.founding.is_some() { "SOON" } else if l.week == DRAFT { "IT IS DONE" } else { "NOT YET" }, x + 24.0, TOP + 70.0, BONE);
                p.para(Face::Mono, 13.0, if l.founding.is_some() { "First the jobs are handed out. Then every club chooses its whole squad." } else if l.week == DRAFT { "Whoever wasn't chosen goes into the pool when camp begins." } else { "The draft is held after free agency. Here are those who will be in it." }, x + 24.0, TOP + 124.0, left - 48.0, 3, DIM);
            }
        }
        let mut y = TOP + h + 12.0;
        if live {
            // How fast it goes, and how to get past some of it.
            let gap = 8.0;
            let one = (left - 5.0 * gap) / 6.0;
            for (i, s) in SPEEDS.iter().enumerate() {
                p.button(Do::Speed(i as u8), &format!("{s}X"), x + i as f32 * (one + gap), y, one, 42.0, self.hire.speed as usize == i);
            }
            p.button(Do::See, "FULL SCREEN", x + 3.0 * (one + gap), y, 3.0 * one + 2.0 * gap, 42.0, false);
            y += 50.0;
            let mut list = Vec::new();
            if !yours {
                list.push((Do::After, "NEXT PICK"));
                if l.you.is_some() {
                    list.push((Do::Mine, "MY PICK"));
                }
            }
            list.push((Do::All, "SIM THE REST"));
            let one = (left - gap * (list.len() - 1) as f32) / list.len() as f32;
            for (i, (d, word)) in list.into_iter().enumerate() {
                p.button(d, word, x + i as f32 * (one + gap), y, one, 42.0, false);
            }
            y += 42.0;
        }
        // What the rooms say.
        let y = y + 30.0;
        p.head("FROM THE ROOMS", x, y, left);
        let mut yy = y + 30.0;
        for (c, t) in r.talk.iter().rev() {
            if yy + 40.0 > bottom {
                break;
            }
            p.rect(x, yy - 10.0, 5.0, 34.0, color(*c), 1.0);
            p.t(Face::Bold, 11.0, short(*c), x + 16.0, yy, DIM);
            yy = p.para(Face::Mono, 12.0, t, x + 16.0, yy + 18.0, left - 30.0, 2, BONE) + 12.0;
        }
        // The hall, live.
        let bx = x + left + 28.0;
        let bw = w * 0.45;
        let mut y1 = TOP;
        if live {
            let wh = (bw * 9.0 / 16.0).min((bottom - TOP) * 0.52).round();
            p.place(Do::See, bx, TOP, bw, wh);
            self.window(p, l, [bx, TOP, bw, wh], 1.35);
            self.ticker(p, l, bx, TOP + wh, bw);
            y1 += wh + 20.0 + if self.shows() { TICKER } else { 0.0 };
        }
        // Everybody who can be chosen, as this club (or yours) sees them.
        let eyes = l.you.or(now.map(|k| k.owner));
        p.head(if yours { "YOUR PICK: PRESS SOMEBODY TWICE" } else { "THE BOARD: WHAT THEY COULD BECOME" }, bx, y1 + 10.0, bw);
        let board = l.board(eyes);
        let one = if live { 38.0 } else { 44.0 };
        let y0 = y1 + 32.0;
        let shown = ((bottom - y0) / one) as usize;
        let first = self.from(board.len(), shown);
        let looks = if yours { 74.0 } else { 0.0 };
        for (i, (u, v)) in board.iter().enumerate().skip(first).take(shown) {
            let yy = y0 + (i - first) as f32 * one;
            let q = l.p(*u);
            let rw = bw - 14.0 - looks;
            let sure = self.sure == Some(Do::Choose(*u));
            let lit = p.row(Do::Choose(*u), bx, yy, rw, one - 4.0, i % 2 == 0) || sure;
            if sure {
                p.rect(bx, yy, rw, one - 4.0, LIT, 1.0);
            }
            let (ink, dim) = if lit { (INK, INK) } else { (BONE, DIM) };
            let m = yy + (one - 4.0) * 0.5;
            p.right(Face::Mono, 12.0, &(i + 1).to_string(), bx + 32.0, m, dim);
            p.t(Face::Bold, 12.0, q.pos.short(), bx + 46.0, m, dim);
            p.fit(Face::Bold, 14.0, &q.name(), bx + 84.0, m, rw * 0.34, ink);
            p.fit(Face::Mono, 11.0, &if sure { "PRESS AGAIN".into() } else { q.school.to_uppercase() }, bx + 84.0 + rw * 0.36, m, rw * 0.24, dim);
            p.t(Face::Mono, 12.0, &q.age.to_string(), bx + rw * 0.82, m, dim);
            p.right(Face::Big, 22.0, &format!("{v:.0}"), bx + rw - 14.0, m, if lit { INK } else { tint(*v) });
            if yours {
                p.button(Do::Open(Page::Person(*u)), "LOOK", bx + rw + 4.0, yy, looks - 4.0, one - 4.0, false);
            }
        }
        self.more_(p, board.len(), first, shown, bx + bw, y0, bottom - y0);
        if board.is_empty() {
            p.t(Face::Mono, 13.0, "NOBODY IS LEFT.", bx, y0 + 20.0, DIM);
        }
        // What has been chosen, and what is to come.
        let (cx, cw) = (bx + bw + 28.0, w - left - bw - 56.0);
        p.head("PICKS", cx, TOP + 10.0, cw);
        let y0 = TOP + 32.0;
        let n = r.order.len();
        let one = 40.0;
        let shown = ((bottom - y0) / one) as usize;
        let first = r.taken.len().saturating_sub(shown / 2).min(n.saturating_sub(shown));
        for (i, k) in r.order.iter().enumerate().skip(first).take(shown) {
            let yy = y0 + (i - first) as f32 * one;
            let m = yy + (one - 4.0) * 0.5;
            p.rect(cx, yy, cw, one - 4.0, if i == r.taken.len() { ROW } else { PANEL }, 1.0);
            p.rect(cx, yy, 5.0, one - 4.0, color(k.owner), 1.0);
            p.t(Face::Mono, 11.0, &format!("{}.{}", k.round, i % l.clubs.len() + 1), cx + 14.0, m, DIM);
            p.logo(k.owner, cx + 70.0, m, 28.0);
            match r.taken.get(i) {
                // (Nobody reads it here before it has been called.)
                Some(_) if self.untold(i as u32 + 1) => drop(p.fit(Face::Bold, 13.0, "THE PICK IS IN", cx + 96.0, m, cw - 106.0, LIT)),
                Some(u) => {
                    let q = l.p(*u);
                    let lit = p.place(Do::Open(Page::Person(*u)), cx, yy, cw, one - 4.0);
                    p.fit(Face::Bold, 13.0, &format!("{} {}", q.pos.short(), q.brief()), cx + 96.0, m, cw - 106.0, if lit { LIT } else { BONE });
                }
                None => drop(p.t(Face::Mono, 12.0, if i == r.taken.len() && self.air.stands <= 0.0 { "ON THE CLOCK" } else { short(k.owner) }, cx + 96.0, m, if i == r.taken.len() && self.air.stands <= 0.0 { LIT } else { LINE })),
            }
        }
    }
}

/// A club that still thinks: its colours, and its time.
fn waits(out: &mut Out, size: (f32, f32), k: f32, club: u8, yours: bool, left: f32, clock_: f32) {
    let c = color(club);
    let ink = on(c);
    rect(out, 0.0, 0.0, size.0, size.1, see(c, 1.0));
    kit::slants(out, size, c, 0.08, clock_ * 40.0 * k);
    let (mx, my) = (size.0 * 0.5, size.1 * 0.5);
    let logo = (300.0 * k).min(size.0 * 0.34);
    kit::logo(out, club, mx - logo * 0.72, my, logo, 1.0);
    let x = mx + logo * 0.02;
    let room = size.0 - x - 24.0 * k;
    let line = |out: &mut Out, face: Face, high: f32, t: &str, y: f32| kit::mid(out, kit::fit(face.at(high * k), t, room), t, x, my + y * k, see(ink, 1.0));
    line(out, Face::Wide, 30.0, name(club), -92.0);
    line(out, Face::Big, 130.0, &clock(left), 0.0);
    line(out, Face::Bold, 24.0, if yours { "YOUR PICK" } else { "ON THE CLOCK" }, 92.0);
}

#[cfg(test)]
mod tests {
    use super::*;

    /// It goes on whatever page somebody is on, their own time runs out like anybody's, and it ends by itself.
    #[test]
    fn the_draft_never_stops() {
        margins::plug_in();
        let mut l = League::found(61);
        while l.week < DRAFT {
            l.advance();
        }
        let mine = l.draft.order[2].owner;
        l.you = Some(mine);
        let all = l.draft.order.len();
        let mut o = Office::new();
        (o.slot, o.l) = (super::super::SLOTS, Some(l));
        let taken = |o: &Office| o.l.as_ref().unwrap().draft.taken.len();
        // (Nothing begins before somebody goes there.)
        (0..100).for_each(|_| o.step(0.5));
        assert_eq!(taken(&o), 0);
        o.act(Do::Open(CLASS));
        o.step(0.1);
        assert!(o.air.on && o.air.left > TIME[0] - 1.0);
        // Away from there it goes on, in the small window; closed, it goes on too, until it is their turn.
        o.act(Do::Open(Page::Tab(3)));
        assert!(o.small());
        o.act(Do::Shut);
        assert!(!o.small());
        let mut t = 0.0;
        while !o.turn(o.l.as_ref().unwrap()) && t < 260.0 {
            o.step(0.1);
            t += 0.1;
        }
        assert!(taken(&o) == 2 && o.small() && Office::yours(o.l.as_ref().unwrap()), "after {t} s: {}", taken(&o));
        // Whoever only looks on has somebody chosen for them.
        (0..1210).for_each(|_| o.step(0.1));
        assert!(taken(&o) >= 3);
        let theirs = o.l.as_ref().unwrap().draft.taken[2];
        assert_eq!(o.l.as_ref().unwrap().p(theirs).club, Some(mine));
        // The quicker, the sooner.
        o.act(Do::Speed(2));
        let mut t = 0.0;
        while o.air.on && t < 70.0 * all as f32 {
            o.step(0.1);
            t += 0.1;
        }
        assert!(taken(&o) == all && !o.air.on, "{} of {all}", taken(&o));
        assert_eq!(o.at, Page::Tab(3));
    }

    /// The clubs don't wait for the show, and neither does whoever has to choose themselves: it follows, keeps itself short
    /// when it is far behind, leaves nobody out, and ends after the last pick.
    #[test]
    fn the_show_follows_behind() {
        margins::plug_in();
        let mut l = League::found(62);
        while l.week < DRAFT {
            l.advance();
        }
        l.you = Some(l.draft.order[10].owner);
        let all = l.draft.order.len();
        let mut o = Office::new();
        (o.slot, o.l) = (super::super::SLOTS, Some(l));
        o.act(Do::Open(CLASS));
        o.act(Do::See);
        let taken = |o: &Office| o.l.as_ref().unwrap().draft.taken.len();
        let told = |o: &Office| o.night.who().map_or(0, |w| w.night.n as usize);
        let (mut list, mut far, mut short, mut full, mut meanwhile) = (Vec::new(), 0, 0, 0, 0);
        let mut t = 0.0;
        while o.air.on && t < 100.0 * all as f32 {
            let was = (taken(&o), o.shows());
            // (Nobody draws anything here: whoever is on the stage is taken to be there.)
            o.night.are_there();
            o.step(0.1);
            t += 0.1;
            meanwhile += (was.1 && taken(&o) > was.0) as u32;
            if told(&o) > 0 && list.last() != Some(&told(&o)) {
                list.push(told(&o));
                let w = o.night.who().unwrap();
                assert!(!w.brief || w.night.pick.round > 1 && w.why.is_empty());
                (short, full) = (short + w.brief as u32, full + !w.brief as u32);
            }
            far = far.max(if told(&o) > 0 { taken(&o).saturating_sub(told(&o)) } else { 0 });
            let l = o.l.as_ref().unwrap();
            // (Whoever has to choose is taken to the board, whatever is on.)
            assert!(!o.turn(l) || o.at != Page::Night);
            if o.turn(l) && o.air.left < TIME[(l.on_the_clock().unwrap().round > 1) as usize] - 5.0 {
                let u = l.board(l.you)[0].0;
                o.act(Do::Choose(u));
                o.act(Do::Choose(u));
                assert!(o.l.as_ref().unwrap().draft.taken.contains(&u));
            }
        }
        println!("{all} picks in {t:.0} s, {meanwhile} of them while somebody was on, {far} behind at most; {full} shown, {short} only announced");
        assert_eq!(list, (1..=all).collect::<Vec<_>>());
        assert!(!o.air.on && o.air.queue.is_empty() && meanwhile > all as u32 / 3);
        assert!(full + short == all as u32 && far <= 7, "{far} behind");
        // Five cards at once, late in the night: whoever comes first after that is only announced, until it has caught up.
        let mut l = League::found(62);
        while l.week < DRAFT {
            l.advance();
        }
        while l.on_the_clock().is_some_and(|k| k.round == 1) {
            l.draft_pick(None);
        }
        o.begins(&l);
        (0..5).for_each(|_| o.picks(&mut l, None));
        let mut told = Vec::new();
        while o.night.who().is_some_and(|w| w.night.n as usize > 0) {
            let w = o.night.who().unwrap();
            told.push((w.brief, w.special));
            o.night.ends();
            if !o.presents() {
                break;
            }
        }
        assert!(told.len() == 5 && told.iter().enumerate().all(|(i, t)| t.0 == (i == 1 && !t.1)), "{told:?}");
    }

    /// Every club has the same time on the clock. A card stops it whenever that club is done, THE PICK IS IN stands there,
    /// and the next one begins from the top; nobody reads a name before it has been called.
    #[test]
    fn a_card_cuts_the_clock_off() {
        margins::plug_in();
        let mut l = League::found(63);
        while l.week < DRAFT {
            l.advance();
        }
        let mut o = Office::new();
        (o.slot, o.l) = (super::super::SLOTS, Some(l));
        o.act(Do::Open(CLASS));
        let (mut left, mut stood, mut hidden, mut was) = (Vec::new(), 0, 0, None::<(f32, bool)>);
        while o.air.on || was.is_none() {
            o.night.are_there();
            o.step(0.1);
            let l = o.l.as_ref().unwrap();
            let Some(k) = l.on_the_clock().filter(|_| l.draft_goes_on()) else { break };
            let all = TIME[(k.round > 1) as usize];
            let stands = o.came().is_some();
            match was {
                // (It begins at the top, every time.)
                None => assert!(o.air.left > all - 0.2),
                Some((_, true)) if !stands => assert_eq!(o.air.left, all),
                Some((x, false)) if stands => left.push((l.draft.order[l.draft.taken.len() - 1].round, x)),
                Some((x, false)) => assert!((x - o.air.left - 0.1).abs() < 0.01),
                _ => {}
            }
            stood += stands as u32;
            hidden += (1..=l.draft.taken.len() as u32).any(|n| o.untold(n)) as u32;
            was = Some((o.air.left, stands));
        }
        let of = |r: bool| left.iter().filter(|x| (x.0 > 1) == r).map(|x| TIME[r as usize] - x.1).collect::<Vec<f32>>();
        for (r, v) in [(1, of(false)), (2, of(true))] {
            let mean = v.iter().sum::<f32>() / v.len() as f32;
            let (least, most) = v.iter().fold((999.0f32, 0.0f32), |a, x| (a.0.min(*x), a.1.max(*x)));
            println!("round {r}: a card after {least:.0} to {most:.0} s, {mean:.0} s on average: {:?}", v.iter().map(|x| x.round() as u32).collect::<Vec<_>>());
            assert!(most - least > TIME[r - 1] * 0.35);
        }
        assert!(stood as f32 * 0.1 > STANDS * 0.9 * left.len() as f32 && hidden > 0);
    }

    /// The small window goes where it is pulled, and never off the screen; pressed, it leads back.
    #[test]
    fn the_small_window_can_be_moved() {
        margins::plug_in();
        let mut l = League::found(61);
        while l.week < DRAFT {
            l.advance();
        }
        let mut o = Office::new();
        (o.slot, o.l) = (super::super::SLOTS, Some(l));
        o.act(Do::Open(CLASS));
        o.step(0.1);
        o.act(Do::Open(Page::Tab(3)));
        let size = (1600.0, 900.0);
        o.draw(size, true);
        let b = o.air.small.unwrap().0;
        let at = [b[0] + 60.0, b[1] + 60.0];
        assert!(o.grabs(Some(at)));
        o.drags(Some([at[0] - 300.0, at[1] - 200.0]));
        assert!(!o.lets_go());
        o.draw(size, true);
        let c = o.air.small.unwrap().0;
        assert!((b[0] - c[0] - 300.0).abs() < 1.5 && (b[1] - c[1] - 200.0).abs() < 1.5, "{b:?} {c:?}");
        assert!(o.grabs(Some([c[0] + 20.0, c[1] + 60.0])));
        o.drags(Some([-4000.0, -4000.0]));
        o.lets_go();
        o.draw(size, true);
        assert_eq!(o.air.small.unwrap().0[..2], [0.0, 0.0]);
        assert!(o.grabs(Some([20.0, 60.0])) && o.lets_go());
        // (Its corner closes it, and isn't a place to take it by.)
        let c = o.air.small.unwrap().0;
        let x = [c[0] + c[2] - 8.0, c[1] + 8.0];
        assert!(!o.grabs(Some(x)) && o.under(Some(x)) == Some(Do::Shut));
    }
}
