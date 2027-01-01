//! All the plays there are, side by side, to scroll through and pick from: with the routes of each, where everybody
//! stands, and which one the coach would take. They come up on their own before the snap, and X brings them back.

use crate::kit::{BONE, DIM, Face, INK, LINE, LIT, Out, PANEL, PLATE, ROW, Watch, center, clip, comes, fine, fit, frame, keys, mid, mix, rect, right, see, wide};
use crate::chalk::{self, Art, art, line};
use crate::settings::{self, Is};
use margins::{books, bring};
use margins::cover;
use margins::design;
use margins::eleven::{self, Kind};
use margins::play::{MATCH, Play, SET};
use margins::seven::{self, YARD};
use margins::kicks;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Does {
    /// This one of the list is looked at, and taken.
    Row(usize),
    Take,
    /// So many to the side; this group, or the next one.
    By(i32),
    Tab(usize),
    Next(i32),
    /// The other way round.
    Flip,
    /// In groups by formation, or by whom the play is for.
    Who,
    Leave,
}

#[derive(Clone)]
struct Item {
    k: u32,
    name: &'static str,
    small: &'static str,
    kind: &'static str,
    tab: &'static str,
    /// Whose play it is: the first one the passer looks at, or whoever runs with it (a slot).
    who: u32,
    art: Art,
}

#[derive(Default)]
pub struct Calls {
    pub open: bool,
    /// Which play of the match they last came up for, and what the coach said then.
    count: u32,
    coach: u32,
    defends: bool,
    flip: bool,
    made: Option<(u32, u32, bool, bool)>,
    items: Vec<Item>,
    tabs: Vec<String>,
    /// By whom they are for, and what those are called who play now (by slot).
    people: bool,
    pub names: Vec<(u32, String)>,
    tab: usize,
    /// Which one is looked at (of those the group has), and how far the row has moved.
    row: usize,
    slid: f32,
    /// Which play of the match they last were there for ([`stands`]): others on the field for it make no other play of it.
    at: Option<[u32; 5]>,
    was: crate::pads::Hands,
    places: Vec<([f32; 4], Does)>,
    since: f32,
    watch: Watch,
}

const KICKS: &str = "KICKS";
/// How wide a card is, next to its height; and how much of the screen all of it takes.
const CARD: f32 = 1.02;
const HIGH: f32 = 372.0;

/// Whose play the `k`th of them is.
fn whose(p: &Play, k: u32, flip: bool) -> u32 {
    let mut q = Play { kick: 0, tries: 0, call: books::nth(p, k), ..*p };
    q.flip = (q.flip ^ flip as u32) & 1;
    if q.eleven != 0 && eleven::only_runs(&q) {
        return design::of(&q).and_then(|d| d.steps.last()).map_or(seven::RUNNER, |s| design::SLOTS[s.who as usize]);
    }
    design::SLOTS.into_iter().find(|s| eleven::first(&q, *s)).unwrap_or(design::NONE)
}
/// What somebody in a slot is called, if nobody knows their name.
fn place(slot: u32) -> &'static str {
    design::who(slot).map_or("", |k| design::SHORT[k])
}

/// Where a match stands: the same for all there is to call for one play.
fn stands(p: &Play) -> Option<[u32; 5]> {
    Some([p.then_club << 8 | p.then_kick << 4 | p.then_try, p.then_spot.to_bits(), p.then_down, p.quarter, p.score[0] << 16 | p.score[1]])
}

/// What they would do by themselves.
fn coach(p: &Play, defends: bool) -> u32 {
    if defends && p.kick != 0 { p.unit[1] } else if defends { p.cover } else if p.then_kick != 0 && p.kick != kicks::ONSIDE { bring::KICKED.iter().position(|k| *k == p.unit[0]).unwrap_or(0) as u32 } else { if p.hint != 0 { kicks::number(p, p.hint) } else { kicks::call(p) } }
}

fn items(p: &Play, flip: bool, defends: bool) -> Vec<Item> {
    if p.then_kick != 0 || defends && p.kick != 0 {
        let item = |k: u32, name, small, kind, art| Item { k, name, small, kind, tab: "", who: design::NONE, art };
        if defends {
            return bring::backs(p.kick).iter().map(|k| { let (name, small) = bring::BACK[*k as usize]; item(*k, name, small, "", chalk::back(*k)) }).collect();
        }
        return bring::KICKED.iter().enumerate().map(|(k, u)| {
            let (name, small) = if *u == u32::MAX { ("ONSIDE KICK", "SHORT KICK YOU TRY TO RECOVER") } else { bring::AWAY[*u as usize] };
            item(k as u32, name, small, "", chalk::away(*u))
        }).collect();
    }
    if defends {
        return cover::CALLS.iter().zip(cover::ABOUT).enumerate().map(|(k, (name, (small, kind)))| Item { k: k as u32, name, small, kind, tab: kind, who: design::NONE, art: art(p, k as u32, false, true) }).collect();
    }
    let n = books::many(p);
    let mut out: Vec<Item> = (0..n).map(|k| {
        let art = art(p, k, flip, false);
        if p.eleven == 0 {
            return Item { k, name: seven::PLAYS[k as usize].0, small: "SPREAD", kind: "PASS", tab: "", who: whose(p, k, flip), art };
        }
        let c = books::play(books::nth(p, k));
        let kind = match c.kind { Kind::Run => "RUN", Kind::Read => "OPTION", Kind::Rpo => "RPO", Kind::Pass => "PASS", Kind::Fake => "PLAY ACTION" };
        let from = c.formation();
        Item { k, name: c.name, small: from, kind, tab: from, who: whose(p, k, flip), art }
    }).collect();
    let kick = |k, name, small| Item { k, name, small, kind: "KICK", tab: KICKS, who: design::NONE, art: Art::default() };
    if p.tries != 0 {
        out.push(kick(n, "EXTRA POINT", "FOR ONE"));
    } else {
        out.extend([kick(n, "PUNT", "FOURTH DOWN"), kick(n + 1, "FIELD GOAL", "FOR THREE")]);
    }
    out
}

impl Calls {
    /// Whether whoever plays has something to choose just now, and for which side of the ball.
    fn can(p: &Play) -> Option<bool> {
        let set = p.drill == MATCH && p.phase == SET && p.auto == 0 && p.over == 0;
        (set && (p.side == 0 || p.eleven != 0 && p.kick != kicks::GOAL && p.kick != kicks::ONSIDE)).then_some(p.side != 0)
    }

    pub fn shut(&mut self) {
        self.open = false;
        self.places.clear();
    }

    /// Whether it is another play than the one they last came up for.
    pub fn fresh(&self, p: &Play) -> bool {
        p.count != self.count
    }

    /// Which call somebody looks at just now, of those for the attack.
    pub fn looks(&self) -> Option<u32> {
        let k = *self.list().get(self.row)?;
        self.items.get(k).filter(|_| self.open && !self.defends).map(|i| i.k)
    }

    /// Opens them, or puts them away.
    pub fn turn(&mut self, p: &Play, h: crate::pads::Hands) {
        if self.open {
            return self.shut();
        }
        let Some(defends) = Calls::can(p) else { return };
        let coach = coach(p, defends);
        *self = Calls { open: true, count: p.count, at: stands(p), coach: if p.count == self.count { self.coach } else { coach }, defends, was: h, people: self.people, names: std::mem::take(&mut self.names), ..Default::default() };
        self.makes(p);
        self.row = self.list().iter().position(|k| self.items[*k].k == coach).unwrap_or(0);
        self.slid = self.row as f32;
    }

    /// Goes on by `dt`: up they come with a new play, and away once the ball is snapped.
    pub fn step(&mut self, p: &Play, h: crate::pads::Hands, dt: f32) {
        self.since += dt;
        self.watch.step(dt);
        self.slid += (self.row as f32 - self.slid) * (1.0 - (-13.0 * dt).exp());
        let can = Calls::can(p);
        if p.phase == margins::play::LIVE {
            self.at = None;
        }
        if self.open && (can.is_none() || p.count != self.count) {
            self.shut();
        }
        if let Some(defends) = can.filter(|_| p.count != self.count) {
            self.count = p.count;
            // (A kick, or none after all: they line up anew, but nobody is asked a second time.)
            if std::mem::replace(&mut self.at, stands(p)) == stands(p) {
                return;
            }
            self.coach = coach(p, defends);
            let when = settings::of(Is::Calls);
            if !self.open && (when == 2 || when == 1 && !defends && p.then_kick == 0) {
                self.turn(p, h);
            }
        }
    }

    fn makes(&mut self, p: &Play) {
        let now = (p.count, p.flip, self.flip, self.defends);
        if self.made == Some(now) {
            return;
        }
        self.made = Some(now);
        self.items = items(p, self.flip, self.defends);
        self.groups();
    }
    fn groups(&mut self) {
        let mut all: Vec<String> = self.items.iter().map(|i| self.group(i)).filter(|t| !t.is_empty()).collect();
        if self.people {
            // (In the order they always stand in.)
            let at = |t: &String| design::SLOTS.iter().position(|s| self.of(*s) == *t).unwrap_or(99);
            all.sort_by_key(at);
        }
        self.tabs = vec!["ALL".into()];
        for t in all {
            if !self.tabs.contains(&t) {
                self.tabs.push(t);
            }
        }
        self.tab = self.tab.min(self.tabs.len() - 1);
    }
    /// Who plays in this slot.
    fn of(&self, slot: u32) -> String {
        match self.names.iter().find(|n| n.0 == slot) {
            _ if slot == design::NONE => String::new(),
            Some(n) => format!("{} {}", place(slot), n.1),
            None => place(slot).into(),
        }
    }
    /// Which group something belongs to.
    fn group(&self, i: &Item) -> String {
        if self.people && i.tab != KICKS { self.of(i.who) } else { i.tab.into() }
    }

    /// Those the group has.
    fn list(&self) -> Vec<usize> {
        let tab = self.tabs.get(self.tab).map_or("ALL", |t| t.as_str());
        (0..self.items.len()).filter(|i| self.tab == 0 || self.group(&self.items[*i]) == tab).collect()
    }

    pub fn under(&self, m: Option<[f32; 2]>) -> Option<Does> {
        let m = m?;
        self.places.iter().rev().find(|(r, _)| (r[0]..r[0] + r[2]).contains(&m[0]) && (r[1]..r[1] + r[3]).contains(&m[1])).map(|x| x.1)
    }

    /// What is new in the hands.
    pub fn asks(&mut self, h: crate::pads::Hands) -> Vec<Does> {
        use margins::{A, B, JUKE_LEFT, JUKE_RIGHT, LB, RB, SNAP, SWITCH, Y};
        let was = std::mem::replace(&mut self.was, h);
        let step = |now: f32, was: f32| if now.abs() > 0.5 && (was.abs() <= 0.5 || was * now < 0.0) { now.signum() as i32 } else { 0 };
        let fresh = h.buttons & !was.buttons;
        let mut out = Vec::new();
        let by = step(h.left[0], was.left[0]) + step(h.right[0], was.right[0]) + (fresh & JUKE_RIGHT != 0) as i32 - (fresh & JUKE_LEFT != 0) as i32;
        if by != 0 {
            out.push(Does::By(by.signum()));
        }
        let to = -step(h.left[1], was.left[1]) - step(h.right[1], was.right[1]) + (fresh & LB != 0) as i32;
        if to != 0 {
            out.push(Does::Next(to.signum()));
        }
        // (The left shoulder of a controller is both: there it goes on by one group.)
        if fresh & SWITCH != 0 && fresh & LB == 0 || fresh & Y != 0 {
            out.push(Does::Who);
        }
        if fresh & RB != 0 {
            out.push(Does::Flip);
        }
        if fresh & (SNAP | A) != 0 {
            out.push(Does::Take);
        }
        if fresh & B != 0 {
            out.push(Does::Leave);
        }
        out
    }

    /// Does it. What is to be played, if one is taken ([`Play::asks`]).
    pub fn act(&mut self, d: Does, p: &Play) -> Option<u32> {
        let n = self.list().len();
        match d {
            Does::Row(k) => {
                self.row = k.min(n.saturating_sub(1));
                return self.act(Does::Take, p);
            }
            Does::By(by) => self.row = (self.row as i32 + by).clamp(0, n as i32 - 1) as usize,
            Does::Tab(t) => {
                let on = self.list().get(self.row).copied();
                self.tab = t.min(self.tabs.len() - 1);
                self.row = self.list().iter().position(|k| Some(*k) == on).unwrap_or(0);
                self.slid = self.row as f32;
            }
            Does::Next(by) => return self.act(Does::Tab((self.tab as i32 + by).rem_euclid(self.tabs.len() as i32) as usize), p),
            Does::Flip => {
                if !self.defends && p.eleven != 0 {
                    self.flip = !self.flip;
                    self.makes(p);
                }
            }
            Does::Who => {
                if !self.defends {
                    self.people = !self.people;
                    self.groups();
                    // (The group of the one that is looked at.)
                    return self.act(Does::Tab(0), p);
                }
            }
            Does::Take => {
                let k = *self.list().get(self.row)?;
                self.shut();
                return Some(seven::asks(self.items[k].k, self.flip, self.defends));
            }
            Does::Leave => self.shut(),
        }
        None
    }

    /// All of it, along the lower edge. `hot`: what the mouse is on.
    pub fn draw(&mut self, out: &mut Out, p: &Play, size: (f32, f32), hot: Option<Does>, typed: bool) {
        if !self.open {
            return;
        }
        let k = crate::ui::scale(size);
        let list = self.list();
        let h = HIGH * k;
        let y = size.1 - h;
        // (It lets the field through, but not what else stands down there.)
        out.retain(|s| s.at[1] < y);
        let from = out.len();
        self.places.clear();
        rect(out, 0.0, y, size.0, h, see(INK, 0.66));
        rect(out, 0.0, y, size.0, 3.0 * k, see(LIT, 1.0));
        // ---- What it is for, and the groups.
        let (edge, top) = (28.0 * k, y + 32.0 * k);
        let small = Face::Mono.at(12.0 * k);
        let mut x = edge + mid(out, Face::Big.at(24.0 * k), if p.then_kick != 0 && !self.defends { "CHOOSE A KICK" } else if self.defends && p.kick != 0 { "CHOOSE A RETURN" } else if self.defends { "CHOOSE A DEFENSE" } else { "CHOOSE A PLAY" }, edge, top, see(LIT, 1.0)) + 26.0 * k;
        if !self.defends && p.then_kick == 0 {
            for (word, on) in [("FORMATIONS", !self.people), ("PLAYERS", self.people)] {
                let long = wide(small, word) + 26.0 * k;
                let b = [x, top - 14.0 * k, long, 28.0 * k];
                let over = hot == Some(Does::Who) && !on;
                rect(out, b[0], b[1], b[2], b[3], see(if over { LINE } else { PANEL }, 1.0));
                frame(out, b[0], b[1], b[2], b[3], if on { 2.0 * k } else { fine(k) }, see(if on { LIT } else { LINE }, 1.0));
                center(out, small, word, x + long * 0.5, top, see(if on { LIT } else { DIM }, 1.0));
                if !on {
                    self.places.push((b, Does::Who));
                }
                x += long;
            }
            x += 20.0 * k;
        }
        // (If they don't all fit: from the chosen one on as many as do.)
        let end = size.0 - edge - 330.0 * k;
        let long = |t: &str| wide(small, t) + 31.0 * k;
        let mut start = 0;
        while start < self.tab && x + self.tabs[start..=self.tab].iter().map(|t| long(t)).sum::<f32>() > end {
            start += 1;
        }
        for (i, t) in self.tabs.iter().enumerate().skip(start).filter(|_| self.tabs.len() > 1) {
            let long = wide(small, t) + 26.0 * k;
            if x + long > end {
                break;
            }
            let (on, over) = (i == self.tab, hot == Some(Does::Tab(i)));
            let b = [x, top - 14.0 * k, long, 28.0 * k];
            rect(out, b[0], b[1], b[2], b[3], see(if on { LIT } else if over { LINE } else { ROW }, 1.0));
            center(out, small, t, x + long * 0.5, top, see(if on { INK } else { BONE }, 1.0));
            self.places.push((b, Does::Tab(i)));
            x += long + 5.0 * k;
        }
        right(out, small, &format!("{} / {}", self.row + 1, list.len()), size.0 - edge, top, see(DIM, 1.0));
        let down = if p.tries != 0 { "TRY".to_string() } else { crate::ui::down(p) };
        right(out, Face::Bold.at(15.0 * k), &down, size.0 - edge - 92.0 * k, top, see(BONE, 1.0));
        // ---- The cards: the one that is looked at stays in the middle, but for the ends of the row.
        let (cy, ch) = (y + 60.0 * k, 254.0 * k);
        let (cw, gap) = (CARD * ch, 10.0 * k);
        let room = size.0 - 2.0 * edge;
        let all = list.len() as f32 * (cw + gap) - gap;
        let off = (self.slid * (cw + gap) + cw * 0.5 - room * 0.5).clamp(0.0, (all - room).max(0.0));
        // (A few of them stand in the middle.)
        let off = if all < room { (all - room) * 0.5 } else { off };
        let first = out.len();
        for (i, n) in list.iter().enumerate() {
            let x = edge + i as f32 * (cw + gap) - off;
            if x + cw < 0.0 || x > size.0 {
                continue;
            }
            let on = i == self.row;
            let over = hot == Some(Does::Row(i));
            card(out, &self.items[*n], [x, cy, cw, ch], k, on, over, self.items[*n].k == self.coach);
            self.places.push(([x, cy, cw, ch], Does::Row(i)));
        }
        clip(out, first, [0.0, cy - 4.0 * k, size.0, cy + ch + 4.0 * k]);
        // ---- How far along it is, and what there is to press.
        let bar = cy + ch + 12.0 * k;
        if all > room {
            rect(out, edge, bar, room, 3.0 * k, see(ROW, 1.0));
            rect(out, edge + room * off / all, bar, room * room / all, 3.0 * k, see(LIT, 1.0));
        }
        let mut list: Vec<(&str, &str)> = if typed { vec![("WHEEL", "SCROLL"), ("CLICK", "PICK"), ("X", "CLOSE")] } else { vec![("LS", "SCROLL"), ("A", "PICK"), ("B", "CLOSE")] };
        if self.tabs.len() > 1 {
            list.insert(1, (if typed { "W S" } else { "LB" }, if self.defends { "KIND" } else if self.people { "PLAYER" } else { "FORMATION" }));
        }
        if !self.defends && p.then_kick == 0 {
            list.insert(list.len() - 1, (if typed { "TAB" } else { "Y" }, if self.people { "FORMATIONS" } else { "PLAYERS" }));
        }
        if !self.defends && p.eleven != 0 && p.then_kick == 0 {
            list.insert(list.len() - 1, (if typed { "F" } else { "RB" }, "FLIP"));
        }
        for (b, l) in keys(out, &list, size.0 * 0.5, bar + 24.0 * k, 24.0 * k, k, 1.0).into_iter().zip(&list) {
            match l.1 { "PLAYERS" | "FORMATIONS" => self.places.push((b, Does::Who)), "FLIP" => self.places.push((b, Does::Flip)), "CLOSE" => self.places.push((b, Does::Leave)), "PICK" => self.places.push((b, Does::Take)), _ => {} }
        }
        comes(out, from, [0.0, y, size.0, h], self.since, 9.0, k, LIT);
    }
}

/// One of them: its picture, what it is called and where it is played from.
fn card(out: &mut Out, it: &Item, [x, y, w, h]: [f32; 4], k: f32, on: bool, over: bool, coach: bool) {
    let foot = 58.0 * k;
    rect(out, x, y, w, h, see(if over && !on { mix(PANEL, ROW, 0.7) } else { PANEL }, PLATE));
    let pic = h - foot;
    // (Eighteen metres to each side; the ball lies a third of the way up.)
    let s = w / 37.0;
    let (cx, cy) = (x + w * 0.5, y + pic * 0.68);
    let from = out.len();
    let to = |p: [f32; 2]| [cx + p[0] * s, cy - p[1] * s];
    for n in -1..=3 {
        rect(out, x, cy - n as f32 * 5.0 * YARD * s, w, fine(k * 0.7), see(LINE, if n == 0 { 0.0 } else { 0.45 }));
    }
    rect(out, x, cy, w, fine(k * 1.6), see(BONE, 0.65));
    if it.tab == KICKS {
        // The posts, or the foot: no routes.
        let (a, b) = (to([0.0, -3.0]), to([0.0, 9.0]));
        line(out, a, b, 3.0 * k, see(LIT, 1.0));
        if it.name != "PUNT" {
            let (l, r) = (to([-3.0, 9.0]), to([3.0, 9.0]));
            line(out, l, r, 3.0 * k, see(LIT, 1.0));
            line(out, l, [l[0], l[1] - 34.0 * k], 3.0 * k, see(LIT, 1.0));
            line(out, r, [r[0], r[1] - 34.0 * k], 3.0 * k, see(LIT, 1.0));
        } else {
            for d in [-1.0f32, 1.0] {
                line(out, b, [b[0] + d * 10.0 * k, b[1] + 13.0 * k], 3.0 * k, see(LIT, 1.0));
            }
        }
    }
    chalk::ways(out, &it.art, [x, y, w, pic], [cx, cy], s, k);
    clip(out, from, [x, y, x + w, y + pic]);
    // ---- What it is called.
    let fy = y + pic;
    let (back, ink, faint) = if on { (LIT, INK, mix(INK, LIT, 0.35)) } else { (ROW, LIT, DIM) };
    rect(out, x, fy, w, foot, see(back, 1.0));
    let name = fit(Face::Big.at(20.0 * k), it.name, w - 24.0 * k);
    mid(out, name, it.name, x + 12.0 * k, fy + 21.0 * k, see(ink, 1.0));
    let small = fit(Face::Mono.at(11.0 * k), it.small, w - 34.0 * k - wide(Face::Mono.at(11.0 * k), it.kind));
    mid(out, small, it.small, x + 12.0 * k, fy + 43.0 * k, see(faint, 1.0));
    right(out, Face::Mono.at(11.0 * k), it.kind, x + w - 12.0 * k, fy + 43.0 * k, see(faint, 1.0));
    if coach {
        let t = Face::Mono.at(11.0 * k);
        let long = wide(t, "COACH'S PICK") + 16.0 * k;
        rect(out, x, y, long, 22.0 * k, see(LIT, 1.0));
        mid(out, t, "COACH'S PICK", x + 8.0 * k, y + 11.0 * k, see(INK, 1.0));
    }
    frame(out, x, y, w, h, if on { 3.0 * k } else { fine(k) }, see(if on { LIT } else { LINE }, if on { 1.0 } else { 0.8 }));
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Every play has a card with its own picture, one of them is the coach's, and whatever is taken is what is asked for.
    #[test]
    fn every_play_is_there_to_be_picked() {
        let app = crate::alone(3, crate::ELEVEN, [0; 2], margins::stage::FIRST).unwrap();
        let mut p = crate::game(&app).1;
        (p.phase, p.auto, p.over, p.kick, p.then_kick, p.tries, p.side, p.count) = (SET, 0, 0, 0, 0, 0, 0, 7);
        let mut c = Calls::default();
        c.step(&p, Default::default(), 0.1);
        assert!(c.open && c.items.len() == eleven::PLAYS.len() + 2 && c.items[c.list()[c.row]].k == kicks::call(&p));
        for i in &c.items[..eleven::PLAYS.len()] {
            assert!(i.art.men.len() == 11 && !i.art.ways.is_empty(), "{}", i.name);
            let runs = matches!(eleven::PLAYS[i.k as usize].kind, Kind::Run);
            assert_eq!(i.art.ways.iter().filter(|w| w.1).count(), 1, "{}: one of them is the first to look at", i.name);
            assert!(!runs || i.art.ways.len() == 1);
        }
        // Drawn on a large screen and on a small one, all of it stays inside; every card is reached by going on.
        for size in [(2560.0, 1440.0), (1280.0, 720.0), (640.0, 360.0)] {
            c.act(Does::Tab(0), &p);
            c.act(Does::By(-99), &p);
            for n in 0..c.items.len() {
                (c.row, c.slid) = (n, n as f32);
                let mut out = Vec::new();
                c.draw(&mut out, &p, size, None, true);
                let r = c.places.iter().find(|x| x.1 == Does::Row(n)).unwrap().0;
                assert!(r[0] >= 0.0 && r[0] + r[2] <= size.0 + 1.0 && r[1] + r[3] <= size.1, "{n} at {size:?}: {r:?}");
            }
        }
        // A kick is taken: others come on the field for it, and the cards stay away until there has been a play.
        let (k, was) = (c.items.iter().position(|i| i.name == "FIELD GOAL").unwrap(), c.count);
        c.act(Does::Tab(0), &p);
        assert!(c.act(Does::Row(k), &p).is_some() && !c.open);
        for (phase, comes) in [(SET, false), (margins::play::LIVE, false), (SET, true)] {
            (p.phase, p.count) = (phase, p.count + 1);
            c.step(&p, Default::default(), 0.1);
            assert_eq!(c.open, comes);
        }
        (p.count, c.count) = (was, was);
        // By player: whoever has plays of their own has a group, and every play in it is for them.
        c.act(Does::Tab(0), &p);
        c.act(Does::Who, &p);
        assert!(c.tabs.len() >= 5 && c.tabs.iter().any(|t| t == "RB"), "{:?}", c.tabs);
        for t in 1..c.tabs.len() {
            c.act(Does::Tab(t), &p);
            assert!(!c.list().is_empty() && c.list().iter().all(|i| c.group(&c.items[*i]) == c.tabs[t]));
        }
        // And out of every book, each card with a picture and somebody it is for.
        for b in 0..books::usual() {
            p.books = [b; 2];
            (c.made, c.names) = (None, vec![(1, "VANCE".into())]);
            c.makes(&p);
            let plays = c.items.iter().filter(|i| i.tab != KICKS);
            plays.for_each(|i| assert!(i.art.men.len() == 11 && !i.art.ways.is_empty() && i.who != design::NONE, "{}", i.name));
        }
        (p.books, c.made) = ([0; 2], None);
        c.makes(&p);
        c.act(Does::Who, &p);
        c.act(Does::Tab(0), &p);
        // Round the other way the picture is the other way round.
        let was: f32 = c.items[0].art.ways.iter().flat_map(|w| &w.0).map(|q| q[0]).sum();
        c.act(Does::Flip, &p);
        let now: f32 = c.items[0].art.ways.iter().flat_map(|w| &w.0).map(|q| q[0]).sum();
        assert!((was - now).abs() > 0.5);
        assert_eq!(c.act(Does::Row(4), &p), Some(seven::asks(4, true, false)));
        assert!(!c.open);
        // The next play is somebody else's ball.
        (p.side, p.count, p.then_club) = (1, 8, 1 - p.then_club.min(1));
        c.step(&p, Default::default(), 0.1);
        assert!(c.open && c.defends && c.items.len() == cover::CALLS.len() && c.items.iter().all(|i| i.art.men.len() == 22));
        // A kick comes: how it is to be brought back. And one's own: where it goes.
        for (side, kick, then, n, asks) in [(1, kicks::OFF, kicks::OFF, 5, bring::REVERSE), (1, kicks::PUNT, 0, 5, bring::BLOCK), (0, kicks::OFF, kicks::OFF, 4, 2)] {
            let p = Play { side, kick, then_kick: then, count: 9 + side + kick, phase: SET, ..p };
            let mut c = Calls::default();
            c.step(&p, Default::default(), 0.1);
            if !c.open {
                c.turn(&p, Default::default());
            }
            assert!(c.open && c.items.len() == n && c.items.iter().all(|i| !i.art.men.is_empty()), "{side} {kick}");
            assert_eq!(c.act(Does::Row(c.items.iter().position(|i| i.k == asks).unwrap()), &p), Some(seven::asks(asks, false, side == 1)));
        }
        p.phase = margins::play::LIVE;
        c.step(&p, Default::default(), 0.1);
        assert!(!c.open, "the ball is snapped");
    }
}
